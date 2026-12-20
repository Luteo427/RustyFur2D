# Записи 1568001–1569000

[По модулям](README.md) · [Предыдущий том](symbols-1568.md) · [Следующий том](symbols-1570.md)

<a id="sym-1568001"></a>

## FSlateAttributeDescriptor::FInitializer::AddMemberAttribute

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 374 · function

```
FSlateAttributeDescriptor::FInitializer::FAttributeEntry FSlateAttributeDescriptor::FInitializer::AddMemberAttribute(FName AttributeName,OffsetType Offset,const FInvalidateWidgetReasonAttribute & Reason)
```

Возвращает результат Descriptor.AddMemberAttribute с аргументами AttributeName, Offset, Reason. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 374–377

```
376 Возвращает Descriptor.AddMemberAttribute(AttributeName, Offset, Reason)
```

<a id="sym-1568002"></a>

## FSlateAttributeDescriptor::FInitializer::AddMemberAttribute

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 380 · function

```
FSlateAttributeDescriptor::FInitializer::FAttributeEntry FSlateAttributeDescriptor::FInitializer::AddMemberAttribute(FName AttributeName,OffsetType Offset,FInvalidateWidgetReasonAttribute && Reason)
```

Границы Ctags · строки 380–383

```
382 Возвращает Descriptor.AddMemberAttribute(AttributeName, Offset, MoveTemp(Reason))
```

<a id="sym-1568003"></a>

## FSlateAttributeDescriptor::FInitializer::AddContainer

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 385 · function

```
FSlateAttributeDescriptor::FContainerInitializer FSlateAttributeDescriptor::FInitializer::AddContainer(FName ContainerName,OffsetType Offset)
```

Возвращает результат Descriptor.AddContainer с аргументами ContainerName, Offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 385–388

```
387 Возвращает Descriptor.AddContainer(ContainerName, Offset)
```

<a id="sym-1568004"></a>

## FSlateAttributeDescriptor::FInitializer::OverrideInvalidationReason

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 390 · function

```
void FSlateAttributeDescriptor::FInitializer::OverrideInvalidationReason(FName AttributeName,const FInvalidateWidgetReasonAttribute & Reason)
```

Границы Ctags · строки 390–393

```
392 Вызывает Descriptor.OverrideInvalidationReason(FName(), AttributeName, Reason)
```

<a id="sym-1568005"></a>

## FSlateAttributeDescriptor::FInitializer::OverrideInvalidationReason

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 396 · function

```
void FSlateAttributeDescriptor::FInitializer::OverrideInvalidationReason(FName AttributeName,FInvalidateWidgetReasonAttribute && Reason)
```

Границы Ctags · строки 396–399

```
398 Вызывает Descriptor.OverrideInvalidationReason(FName(), AttributeName, MoveTemp(Reason))
```

<a id="sym-1568006"></a>

## FSlateAttributeDescriptor::FInitializer::OverrideOnValueChanged

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 402 · function

```
void FSlateAttributeDescriptor::FInitializer::OverrideOnValueChanged(FName AttributeName,ECallbackOverrideType OverrideType,FAttributeValueChangedDelegate Callback)
```

Границы Ctags · строки 402–405

```
404 Вызывает Descriptor.OverrideOnValueChanged(FName(), AttributeName, OverrideType, MoveTemp(Callback))
```

<a id="sym-1568007"></a>

## FSlateAttributeDescriptor::FInitializer::SetAffectVisibility

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 408 · function

```
void FSlateAttributeDescriptor::FInitializer::SetAffectVisibility(FName AttributeName,bool bAffectVisibility)
```

Границы Ctags · строки 408–415

```
410 Объявляет — FAttribute* Attribute = Descriptor.FindAttribute(AttributeName);
411 Если (ensureAlwaysMsgf(Attribute, TEXT("The attribute named '%s' doesn't exist"), *AttributeName.ToString()))
413   Вызывает Descriptor.SetAffectVisibility(*Attribute, bAffectVisibility)
```

<a id="sym-1568008"></a>

## FSlateAttributeDescriptor::GetAttributeAtIndex

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 419 · function

```
FSlateAttributeDescriptor::FAttribute const & FSlateAttributeDescriptor::GetAttributeAtIndex(int32 Index) const
```

Границы Ctags · строки 419–424

```
421 Вызывает check(Attributes.IsValidIndex(Index))
422 Объявляет — FSlateAttributeDescriptor::FAttribute const& Result = Attributes[Index];
423 Возвращает Result
```

<a id="sym-1568009"></a>

## FSlateAttributeDescriptor::FindContainer

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 427 · function

```
const FSlateAttributeDescriptor::FContainer * FSlateAttributeDescriptor::FindContainer(FName ContainerName) const
```

AST · строки 427–430

```
429 Возвращает Containers.FindByPredicate([ContainerName](const FContainer& Other) { return Other.GetName() == ContainerName; })
```

<a id="sym-1568010"></a>

## FSlateAttributeDescriptor::FindContainer::__anonb02e61140602

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 429 · function

```
FSlateAttributeDescriptor::FindContainer::__anonb02e61140602(const FContainer& Other)
```

Лямбда AST · строки 429–429

```
429 Захват лямбды — [ContainerName]
429 Возвращает Other.GetName() == ContainerName
```

<a id="sym-1568011"></a>

## FSlateAttributeDescriptor::FindAttribute

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 433 · function

```
const FSlateAttributeDescriptor::FAttribute * FSlateAttributeDescriptor::FindAttribute(FName AttributeName) const
```

AST · строки 433–436

```
435 Возвращает Attributes.FindByPredicate([AttributeName](const FAttribute& Other) { return Other.Name == AttributeName; })
```

<a id="sym-1568012"></a>

## FSlateAttributeDescriptor::FindAttribute::__anonb02e61140702

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 435 · function

```
FSlateAttributeDescriptor::FindAttribute::__anonb02e61140702(const FAttribute& Other)
```

Лямбда AST · строки 435–435

```
435 Захват лямбды — [AttributeName]
435 Возвращает Other.Name == AttributeName
```

<a id="sym-1568013"></a>

## FSlateAttributeDescriptor::FindAttribute

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 439 · function

```
FSlateAttributeDescriptor::FAttribute * FSlateAttributeDescriptor::FindAttribute(FName AttributeName)
```

AST · строки 439–442

```
441 Возвращает Attributes.FindByPredicate([AttributeName](const FAttribute& Other) { return Other.Name == AttributeName; })
```

<a id="sym-1568014"></a>

## FSlateAttributeDescriptor::FindAttribute::__anonb02e61140802

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 441 · function

```
FSlateAttributeDescriptor::FindAttribute::__anonb02e61140802(const FAttribute& Other)
```

Лямбда AST · строки 441–441

```
441 Захват лямбды — [AttributeName]
441 Возвращает Other.Name == AttributeName
```

<a id="sym-1568015"></a>

## FSlateAttributeDescriptor::FindMemberAttribute

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 445 · function

```
const FSlateAttributeDescriptor::FAttribute * FSlateAttributeDescriptor::FindMemberAttribute(OffsetType AttributeOffset) const
```

AST · строки 445–454

```
447 Объявляет — const FSlateAttributeDescriptor::FAttribute* Result = Attributes.FindByPredicate( [AttributeOffset](const FAttribute& Other) { return Other.Offset == AttributeOffset && Other.AttributeType == SlateAttributePrivate::ESlateAttributeType::Member; });
453 Возвращает Result
```

<a id="sym-1568016"></a>

## FSlateAttributeDescriptor::FindMemberAttribute::__anonb02e61140902

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 449 · function

```
FSlateAttributeDescriptor::FindMemberAttribute::__anonb02e61140902(const FAttribute& Other)
```

Лямбда AST · строки 449–452

```
448 Захват лямбды — [AttributeOffset]
450 Возвращает Other.Offset == AttributeOffset && Other.AttributeType == SlateAttributePrivate::ESlateAttributeType::Member
```

<a id="sym-1568017"></a>

## FSlateAttributeDescriptor::FindContainedAttribute

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 457 · function

```
const FSlateAttributeDescriptor::FAttribute * FSlateAttributeDescriptor::FindContainedAttribute(FName ContainerName,OffsetType AttributeOffset) const
```

AST · строки 457–467

```
459 Объявляет — const FSlateAttributeDescriptor::FAttribute* Result = Attributes.FindByPredicate( [AttributeOffset, ContainerName](const FAttribute& Other) { return Other.Offset == AttributeOffset && Other.AttributeType == SlateAttributePrivate::ESlateAttributeType::Contained && Other.ContainerName == ContainerName; });
466 Возвращает Result
```

<a id="sym-1568018"></a>

## FSlateAttributeDescriptor::FindContainedAttribute::__anonb02e61140a02

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 461 · function

```
FSlateAttributeDescriptor::FindContainedAttribute::__anonb02e61140a02(const FAttribute& Other)
```

Лямбда AST · строки 461–465

```
460 Захват лямбды — [AttributeOffset, ContainerName]
462 Возвращает Other.Offset == AttributeOffset && Other.AttributeType == SlateAttributePrivate::ESlateAttributeType::Contained && Other.ContainerName == ContainerName
```

<a id="sym-1568019"></a>

## FSlateAttributeDescriptor::IndexOfContainer

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 470 · function

```
int32 FSlateAttributeDescriptor::IndexOfContainer(FName ContainerName) const
```

AST · строки 470–473

```
472 Возвращает Containers.IndexOfByPredicate([ContainerName](const FContainer& Other) { return Other.GetName() == ContainerName; })
```

<a id="sym-1568020"></a>

## FSlateAttributeDescriptor::IndexOfContainer::__anonb02e61140b02

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 472 · function

```
FSlateAttributeDescriptor::IndexOfContainer::__anonb02e61140b02(const FContainer& Other)
```

Лямбда AST · строки 472–472

```
472 Захват лямбды — [ContainerName]
472 Возвращает Other.GetName() == ContainerName
```

<a id="sym-1568021"></a>

## FSlateAttributeDescriptor::IndexOfAttribute

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 476 · function

```
int32 FSlateAttributeDescriptor::IndexOfAttribute(FName AttributeName) const
```

AST · строки 476–479

```
478 Возвращает Attributes.IndexOfByPredicate([AttributeName](const FAttribute& Other) { return Other.Name == AttributeName; })
```

<a id="sym-1568022"></a>

## FSlateAttributeDescriptor::IndexOfAttribute::__anonb02e61140c02

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 478 · function

```
FSlateAttributeDescriptor::IndexOfAttribute::__anonb02e61140c02(const FAttribute& Other)
```

Лямбда AST · строки 478–478

```
478 Захват лямбды — [AttributeName]
478 Возвращает Other.Name == AttributeName
```

<a id="sym-1568023"></a>

## FSlateAttributeDescriptor::IndexOfMemberAttribute

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 482 · function

```
int32 FSlateAttributeDescriptor::IndexOfMemberAttribute(OffsetType AttributeOffset) const
```

AST · строки 482–491

```
484 Объявляет — int32 FoundIndex = Attributes.IndexOfByPredicate( [AttributeOffset](const FAttribute& Other) { return Other.Offset == AttributeOffset && Other.AttributeType == SlateAttributePrivate::ESlateAttributeType::Member; });
490 Возвращает FoundIndex
```

<a id="sym-1568024"></a>

## FSlateAttributeDescriptor::IndexOfMemberAttribute::__anonb02e61140d02

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 486 · function

```
FSlateAttributeDescriptor::IndexOfMemberAttribute::__anonb02e61140d02(const FAttribute& Other)
```

Лямбда AST · строки 486–489

```
485 Захват лямбды — [AttributeOffset]
487 Возвращает Other.Offset == AttributeOffset && Other.AttributeType == SlateAttributePrivate::ESlateAttributeType::Member
```

<a id="sym-1568025"></a>

## FSlateAttributeDescriptor::IndexOfContainedAttribute

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 494 · function

```
int32 FSlateAttributeDescriptor::IndexOfContainedAttribute(FName ContainerName,OffsetType AttributeOffset) const
```

AST · строки 494–504

```
496 Объявляет — int32 FoundIndex = Attributes.IndexOfByPredicate( [AttributeOffset, ContainerName](const FAttribute& Other) { return Other.Offset == AttributeOffset && Other.AttributeType == SlateAttributePrivate::ESlateAttributeType::Contained && Other.ContainerName == ContainerName; });
503 Возвращает FoundIndex
```

<a id="sym-1568026"></a>

## FSlateAttributeDescriptor::IndexOfContainedAttribute::__anonb02e61140e02

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 498 · function

```
FSlateAttributeDescriptor::IndexOfContainedAttribute::__anonb02e61140e02(const FAttribute& Other)
```

Лямбда AST · строки 498–502

```
497 Захват лямбды — [AttributeOffset, ContainerName]
499 Возвращает Other.Offset == AttributeOffset && Other.AttributeType == SlateAttributePrivate::ESlateAttributeType::Contained && Other.ContainerName == ContainerName
```

<a id="sym-1568027"></a>

## FSlateAttributeDescriptor::AddContainer

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 507 · function

```
FSlateAttributeDescriptor::FContainerInitializer FSlateAttributeDescriptor::AddContainer(FName ContainerName,OffsetType Offset)
```

AST · строки 507–517

```
509 Вызывает check(!ContainerName.IsNone())
511 Объявляет — const FContainer* FoundAttribute = FindContainer(ContainerName);
512 Если (ensureAlwaysMsgf(FoundAttribute == nullptr, TEXT("The container '%s' already exist. (Do you have the correct parent class in SLATE_DECLARE_WIDGET)"), *ContainerName.ToString()))
514   Вызывает Containers.Emplace(ContainerName, Offset)
516 Возвращает FContainerInitializer(*this, ContainerName)
```

<a id="sym-1568028"></a>

## FSlateAttributeDescriptor::AddMemberAttribute

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 520 · function

```
FSlateAttributeDescriptor::FInitializer::FAttributeEntry FSlateAttributeDescriptor::AddMemberAttribute(FName AttributeName,OffsetType Offset,FInvalidateWidgetReasonAttribute Reason)
```

AST · строки 520–531

```
522 Вызывает check(!AttributeName.IsNone())
524 Объявляет — int32 NewIndex = INDEX_NONE;
525 Объявляет — FAttribute const* FoundAttribute = FindAttribute(AttributeName);
526 Если (ensureAlwaysMsgf(FoundAttribute == nullptr, TEXT("The attribute '%s' already exist. (Do you have the correct parent class in SLATE_DECLARE_WIDGET)"), *AttributeName.ToString()))
528   Записывает в NewIndex значение Attributes.Emplace(AttributeName, Offset, MoveTemp(Reason))
530 Возвращает FInitializer::FAttributeEntry(*this, NewIndex)
```

<a id="sym-1568029"></a>

## FSlateAttributeDescriptor::AddContainedAttribute

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 534 · function

```
FSlateAttributeDescriptor::FContainerInitializer::FAttributeEntry FSlateAttributeDescriptor::AddContainedAttribute(FName ContainerName,FName AttributeName,OffsetType Offset,FInvalidateWidgetReasonAttribute Reason)
```

AST · строки 534–546

```
536 Вызывает check(!AttributeName.IsNone())
537 Вызывает check(!ContainerName.IsNone())
539 Объявляет — int32 NewIndex = INDEX_NONE;
540 Объявляет — FAttribute const* FoundAttribute = FindAttribute(AttributeName);
541 Если (ensureAlwaysMsgf(FoundAttribute == nullptr, TEXT("The attribute '%s' already exist. (Do you have the correct parent class in SLATE_DECLARE_WIDGET)"), *AttributeName.ToString()))
543   Записывает в NewIndex значение Attributes.Emplace(ContainerName, AttributeName, Offset, MoveTemp(Reason))
545 Возвращает FContainerInitializer::FAttributeEntry(*this, ContainerName, NewIndex)
```

<a id="sym-1568030"></a>

## FSlateAttributeDescriptor::OverrideInvalidationReason

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 549 · function

```
void FSlateAttributeDescriptor::OverrideInvalidationReason(FName ContainerName,FName AttributeName,FInvalidateWidgetReasonAttribute Reason)
```

AST · строки 549–561

```
551 Вызывает check(!AttributeName.IsNone())
553 Объявляет — FAttribute* FoundAttribute = FindAttribute(AttributeName);
554 Если (ensureAlwaysMsgf(FoundAttribute != nullptr, TEXT("The attribute '%s' doesn't exist."), *AttributeName.ToString()))
556   Если (ensureAlwaysMsgf(FoundAttribute->ContainerName == ContainerName, TEXT("You are not allowed to modify an attribute from a different container.")))
558     Записывает в FoundAttribute->InvalidationReason значение MoveTemp(Reason)
```

<a id="sym-1568031"></a>

## FSlateAttributeDescriptor::OverrideOnValueChanged

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 564 · function

```
void FSlateAttributeDescriptor::OverrideOnValueChanged(FName ContainerName,FName AttributeName,ECallbackOverrideType OverrideType,FAttributeValueChangedDelegate Callback)
```

AST с фрагментами · строки 564–606

```
566 Вызывает check(!AttributeName.IsNone())
568 Объявляет — FAttribute* FoundAttribute = FindAttribute(AttributeName);
569 Если (ensureAlwaysMsgf(FoundAttribute != nullptr, TEXT("The attribute '%s' doesn't exist."), *AttributeName.ToString()))
571   Если (ensureAlwaysMsgf(FoundAttribute->ContainerName == ContainerName, TEXT("You are not allowed to modify an attribute from a different container.")))
573     Выбор ветви — switch(OverrideType)
575       Ветка ECallbackOverrideType::ReplacePrevious
576         Записывает в FoundAttribute->OnValueChanged значение MoveTemp(Callback)
577         Выходит из ближайшего цикла или switch — break;
578       Ветка ECallbackOverrideType::ExecuteAfterPrevious
579       Ветка ECallbackOverrideType::ExecuteBeforePrevious
580         Если (FoundAttribute->OnValueChanged.IsBound() && Callback.IsBound())
582           Объявляет — FAttributeValueChangedDelegate Previous = FoundAttribute->OnValueChanged;
583           Записывает в FoundAttribute->OnValueChanged значение FAttributeValueChangedDelegate::CreateLambda([Previous{MoveTemp(Previous)}, Callback{MoveTemp(Callback)}, OverrideType](SWidget& Widget)
585           Если (OverrideType == ECallbackOverrideType::ExecuteBeforePrevious)
587             Вызывает Previous.ExecuteIfBound(Widget)
589           Вызывает Callback.ExecuteIfBound(Widget)
590           Если (OverrideType == ECallbackOverrideType::ExecuteAfterPrevious)
592             Вызывает Previous.ExecuteIfBound(Widget)
594           Фрагмент с неоднозначным синтаксисом — )
594           Операция — ;
596         Иначе
596           Если (Callback.IsBound())
598             Записывает в FoundAttribute->OnValueChanged значение MoveTemp(Callback)
600         Выходит из ближайшего цикла или switch — break;
601       Ветка default
602         Вызывает check(false)
```

<a id="sym-1568032"></a>

## FSlateAttributeDescriptor::OverrideOnValueChanged::__anonb02e61140f02

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 584 · function

```
FSlateAttributeDescriptor::OverrideOnValueChanged::__anonb02e61140f02(SWidget& Widget)
```

Тело лямбды · строки 584–594

```
585 Если (OverrideType == ECallbackOverrideType::ExecuteBeforePrevious)
587   Вызывает Previous.ExecuteIfBound(Widget)
589 Вызывает Callback.ExecuteIfBound(Widget)
590 Если (OverrideType == ECallbackOverrideType::ExecuteAfterPrevious)
592   Вызывает Previous.ExecuteIfBound(Widget)
```

<a id="sym-1568033"></a>

## FSlateAttributeDescriptor::SetPrerequisite

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 609 · function

```
void FSlateAttributeDescriptor::SetPrerequisite(FName ContainerName,FSlateAttributeDescriptor::FAttribute & Attribute,FName Prerequisite)
```

AST · строки 609–649

```
611 Если (Prerequisite.IsNone())
613   Записывает в Attribute.Prerequisite значение FName()
615 Иначе
617   Объявляет — const FAttribute* FoundPrerequisite = FindAttribute(Prerequisite);
618   Если (ensureAlwaysMsgf(FoundPrerequisite, TEXT("The prerequisite '%s' doesn't exist for attribute '%s'"), *Prerequisite.ToString(), *Attribute.Name.ToString()))
620     Если (ensureAlwaysMsgf(FoundPrerequisite->ContainerName == ContainerName, TEXT("You are not allowed to set a prerequisite from a different container.")))
622       Записывает в Attribute.Prerequisite значение Prerequisite
626       Объявляет — TArray<FName, TInlineAllocator<16>> Recursion;
627       Вызывает Recursion.Reserve(Attributes.Num())
628       Объявляет — FAttribute const* CurrentAttribute = &Attribute;
629       Цикл с условием — while (!CurrentAttribute->Prerequisite.IsNone())
631         Если (Recursion.Contains(CurrentAttribute->Name))
633           Вызывает ensureAlwaysMsgf(false, TEXT("The prerequsite '%s' would introduce an infinit loop with attribute '%s'."), *Prerequisite.ToString(), *Attribute.Name.ToString())
634           Записывает в Attribute.Prerequisite значение FName()
635           Выходит из ближайшего цикла или switch — break;
637         Вызывает Recursion.Add(CurrentAttribute->Name)
638         Записывает в CurrentAttribute значение FindAttribute(CurrentAttribute->Prerequisite)
639         Вызывает check(CurrentAttribute)
644   Иначе
646     Записывает в Attribute.Prerequisite значение FName()
```

<a id="sym-1568034"></a>

## FSlateAttributeDescriptor::SetAffectVisibility

Source/Runtime/SlateCore/Private/Types/SlateAttributeDescriptor.cpp, строка 652 · function

```
void FSlateAttributeDescriptor::SetAffectVisibility(FAttribute & Attribute,bool bInAffectVisibility)
```

AST · строки 652–666

```
654 Если (Attribute.Name == "Visibility")
656   Вызывает checkf(bInAffectVisibility, TEXT("The Visibility attribute must be marked at 'Affect Visibility'"))
659 Если (bInAffectVisibility)
661   Вызывает ensureAlwaysMsgf(EnumHasAnyFlags(Attribute.InvalidationReason.Reason, EInvalidateWidgetReason::Visibility) || Attribute.InvalidationReason.IsBound() , TEXT("The attribute '%s' affect the visibility but doesn't have a Visibility as it's InvalidateWidgetReason"), *Attribute.Name.ToString())
665 Записывает в Attribute.bAffectVisibility значение bInAffectVisibility
```

<a id="sym-1568035"></a>

## UE::Private::FindMemberOffset

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 22 · function

```
FSlateAttributeDescriptor::OffsetType UE::Private::FindMemberOffset(const SWidget & OwningWidget,const FSlateAttributeBase & Attribute)
```

AST · строки 22–27

```
24 Объявляет — UPTRINT Offset = (UPTRINT)(&Attribute) - (UPTRINT)(&OwningWidget);
25 Вызывает ensure(Offset <= std::numeric_limits<FSlateAttributeDescriptor::OffsetType>::max())
26 Возвращает (FSlateAttributeDescriptor::OffsetType)(Offset)
```

<a id="sym-1568036"></a>

## UE::Private::FindContainOffset

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 29 · function

```
FSlateAttributeDescriptor::OffsetType UE::Private::FindContainOffset(const SlateAttributePrivate::ISlateAttributeContainer & OwningContainer,const FSlateAttributeBase & Attribute)
```

AST · строки 29–34

```
31 Объявляет — UPTRINT Offset = (UPTRINT)(&Attribute) - (UPTRINT)(&OwningContainer);
32 Вызывает ensure(Offset <= std::numeric_limits<FSlateAttributeDescriptor::OffsetType>::max())
33 Возвращает (FSlateAttributeDescriptor::OffsetType)(Offset)
```

<a id="sym-1568037"></a>

## UE::Private::InvalidateForMember

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 36 · function

```
EInvalidateWidgetReason UE::Private::InvalidateForMember(SWidget & OwningWidget,const FSlateAttributeBase & Attribute,EInvalidateWidgetReason Reason)
```

AST · строки 36–46

```
38 Объявляет — const FSlateAttributeDescriptor::OffsetType Offset = FindMemberOffset(OwningWidget, Attribute);
39 Если (const FSlateAttributeDescriptor::FAttribute* FoundAttribute = OwningWidget.GetWidgetClass().GetAttributeDescriptor().FindMemberAttribute(Offset))
41   Вызывает ensureMsgf(Reason == EInvalidateWidgetReason::None, TEXT("SWidget is using the AttributeDescriptor, the invalidation reason should only be defined in one place. See SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION"))
42   Вызывает FoundAttribute->ExecuteOnValueChangedIfBound(OwningWidget)
43   Возвращает FoundAttribute->GetInvalidationReason(OwningWidget)
45 Возвращает Reason
```

<a id="sym-1568038"></a>

## UE::Private::InvalidateForContained

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 48 · function

```
EInvalidateWidgetReason UE::Private::InvalidateForContained(const SlateAttributePrivate::ISlateAttributeContainer & OwningContainer,SWidget & OwningWidget,const FSlateAttributeBase & Attribute,EInvalidateWidgetReason Reason)
```

AST · строки 48–58

```
50 Объявляет — const FSlateAttributeDescriptor::OffsetType Offset = FindContainOffset(OwningContainer, Attribute);
51 Если (const FSlateAttributeDescriptor::FAttribute* FoundAttribute = OwningWidget.GetWidgetClass().GetAttributeDescriptor().FindContainedAttribute(OwningContainer.GetContainerName(), Offset))
53   Вызывает ensureMsgf(Reason == EInvalidateWidgetReason::None, TEXT("SWidget is using the AttributeDescriptor, the invalidation reason should only be defined in one place. See SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION"))
54   Вызывает FoundAttribute->ExecuteOnValueChangedIfBound(OwningWidget)
55   Возвращает FoundAttribute->GetInvalidationReason(OwningWidget)
57 Возвращает Reason
```

<a id="sym-1568039"></a>

## UE::Private::FindAttributeContainerOffset

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 60 · function

```
int32 UE::Private::FindAttributeContainerOffset(const SlateAttributePrivate::ISlateAttributeContainer * Container,FSlateAttributeBase * Attribute)
```

AST · строки 60–65

```
62 Объявляет — PTRINT AttributePtr = (PTRINT)Attribute;
63 Объявляет — PTRINT ContainerPtr = (PTRINT)Container;
64 Возвращает AttributePtr - ContainerPtr
```

<a id="sym-1568040"></a>

## FSlateAttributeMetaData::FGetterItem::GetAttributeContainer

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 70 · function

```
const SlateAttributePrivate::ISlateAttributeContainer * FSlateAttributeMetaData::FGetterItem::GetAttributeContainer() const
```

Границы Ctags · строки 70–78

```
72 Если (AttributeContainerOffset != 0)
74   Объявляет — PTRINT AttributePtr = (PTRINT)Attribute;
75   Возвращает reinterpret_cast<const SlateAttributePrivate::ISlateAttributeContainer*>(AttributePtr - AttributeContainerOffset)
77 Возвращает nullptr
```

<a id="sym-1568041"></a>

## FSlateAttributeMetaData::FindMetaData

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 81 · function

```
FSlateAttributeMetaData * FSlateAttributeMetaData::FindMetaData(const SWidget & OwningWidget)
```

AST с фрагментами · строки 81–102

```
83 Если (OwningWidget.HasRegisteredSlateAttribute())
85   Вызывает checkSlow(OwningWidget.MetaData.Num() > 0)
86   Объявляет — const TSharedRef<ISlateMetaData>& SlateMetaData = OwningWidget.MetaData[0];
87   Вызывает checkSlow(SlateMetaData->IsOfType<FSlateAttributeMetaData>())
88   Возвращает &(static_cast<FSlateAttributeMetaData&>(SlateMetaData.Get()))
90 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
91   Объявляет — else if (OwningWidget.MetaData.Num() > 0)
93   Объявляет — const TSharedRef<ISlateMetaData>& SlateMetaData = OwningWidget.MetaData[0];
94   Если (SlateMetaData->IsOfType<FSlateAttributeMetaData>())
96     Вызывает ensureMsgf(false, TEXT("bHasRegisteredSlateAttribute should be set on the SWidget '%s'"), *FReflectionMetaData::GetWidgetDebugInfo(OwningWidget))
97     Возвращает &(static_cast<FSlateAttributeMetaData&>(SlateMetaData.Get()))
101 Возвращает nullptr
```

<a id="sym-1568042"></a>

## FSlateAttributeMetaData::RegisterAttribute

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 105 · function

```
void FSlateAttributeMetaData::RegisterAttribute(SWidget & OwningWidget,FSlateAttributeBase & Attribute,ESlateAttributeType AttributeType,TUniquePtr<ISlateAttributeGetter> && Wrapper)
```

AST · строки 105–145

```
107 Объявляет — auto ExecuteRegister = [&](FSlateAttributeMetaData& AttributeMetaData) { if (AttributeType == ESlateAttributeType::Member) { AttributeMetaData.RegisterMemberAttributeImpl(OwningWidget, Attribute, MoveTemp(Wrapper)); } else { check(AttributeType == ESlateAttributeType::Managed); AttributeMetaData.RegisterManagedAttributeImpl(OwningWidget, Attribute, MoveTemp(Wrapper)); } };
120 Если (FSlateAttributeMetaData* AttributeMetaData = FSlateAttributeMetaData::FindMetaData(OwningWidget))
122   Если (int32 FoundIndex = AttributeMetaData->IndexOfAttribute(Attribute); FoundIndex != INDEX_NONE)
124     Записывает в AttributeMetaData->Attributes[FoundIndex].Getter значение MoveTemp(Wrapper)
126   Иначе
128     Вызывает ExecuteRegister(*AttributeMetaData)
131 Иначе
133   Объявляет — TSharedRef<FSlateAttributeMetaData> NewAttributeMetaData = MakeShared<FSlateAttributeMetaData>();
134   Вызывает ExecuteRegister(NewAttributeMetaData.Get())
135   Если (NewAttributeMetaData->GetRegisteredAttributeCount())
137     Записывает в OwningWidget.bHasRegisteredSlateAttribute значение true
138     Вызывает OwningWidget.MetaData.Insert(NewAttributeMetaData, 0)
139     Если (OwningWidget.IsConstructed() && OwningWidget.IsAttributesUpdatesEnabled())
141       Вызывает OwningWidget.Invalidate(EInvalidateWidgetReason::AttributeRegistration)
```

<a id="sym-1568043"></a>

## FSlateAttributeMetaData::RegisterAttribute::__anon6c1efb560102

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 108 · function

```
FSlateAttributeMetaData::RegisterAttribute::__anon6c1efb560102(FSlateAttributeMetaData& AttributeMetaData)
```

Лямбда AST · строки 108–118

```
107 Захват лямбды — [&]
109 Если (AttributeType == ESlateAttributeType::Member)
111   Вызывает AttributeMetaData.RegisterMemberAttributeImpl(OwningWidget, Attribute, MoveTemp(Wrapper))
113 Иначе
115   Вызывает check(AttributeType == ESlateAttributeType::Managed)
116   Вызывает AttributeMetaData.RegisterManagedAttributeImpl(OwningWidget, Attribute, MoveTemp(Wrapper))
```

<a id="sym-1568044"></a>

## FSlateAttributeMetaData::RegisterAttribute

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 148 · function

```
void FSlateAttributeMetaData::RegisterAttribute(ISlateAttributeContainer & OwningContainer,FSlateAttributeBase & Attribute,ESlateAttributeType AttributeType,TUniquePtr<ISlateAttributeGetter> && Wrapper)
```

AST · строки 148–176

```
150 Объявляет — SWidget& OwningWidget = OwningContainer.GetContainerWidget();
151 Если (FSlateAttributeMetaData* AttributeMetaData = FSlateAttributeMetaData::FindMetaData(OwningWidget))
153   Если (int32 FoundIndex = AttributeMetaData->IndexOfAttribute(Attribute); FoundIndex != INDEX_NONE)
155     Записывает в AttributeMetaData->Attributes[FoundIndex].Getter значение MoveTemp(Wrapper)
157   Иначе
159     Вызывает AttributeMetaData->RegisterContainAttributeImpl(OwningContainer, OwningWidget, Attribute, MoveTemp(Wrapper))
162 Иначе
164   Объявляет — TSharedRef<FSlateAttributeMetaData> NewAttributeMetaData = MakeShared<FSlateAttributeMetaData>();
165   Вызывает NewAttributeMetaData->RegisterContainAttributeImpl(OwningContainer, OwningWidget, Attribute, MoveTemp(Wrapper))
166   Если (NewAttributeMetaData->GetRegisteredAttributeCount())
168     Записывает в OwningWidget.bHasRegisteredSlateAttribute значение true
169     Вызывает OwningWidget.MetaData.Insert(NewAttributeMetaData, 0)
170     Если (OwningWidget.IsConstructed() && OwningWidget.IsAttributesUpdatesEnabled())
172       Вызывает OwningWidget.Invalidate(EInvalidateWidgetReason::AttributeRegistration)
```

<a id="sym-1568045"></a>

## FSlateAttributeMetaData::RegisterMemberAttributeImpl

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 179 · function

```
void FSlateAttributeMetaData::RegisterMemberAttributeImpl(SWidget & OwningWidget,FSlateAttributeBase & Attribute,TUniquePtr<ISlateAttributeGetter> && Getter)
```

AST · строки 179–199

```
182 Объявляет — const FSlateAttributeDescriptor::OffsetType AttributeOffset = UE::Private::FindMemberOffset(OwningWidget, Attribute);
183 Объявляет — const FSlateAttributeDescriptor::FAttribute* FoundMemberAttribute = OwningWidget.GetWidgetClass().GetAttributeDescriptor().FindMemberAttribute(AttributeOffset);
184 Если (FoundMemberAttribute)
186   Объявляет — const int32 InsertLocation = Algo::LowerBoundBy(Attributes, FoundMemberAttribute->GetSortOrder(), [](const FGetterItem& Item) { return Item.SortOrder; }, TLess<>());
187   Объявляет — FGetterItem& GetterItem = Attributes.Insert_GetRef({ &Attribute, FoundMemberAttribute->GetSortOrder(), MoveTemp(Getter), FoundMemberAttribute }, InsertLocation);
188   Если (FoundMemberAttribute->DoesAffectVisibility())
190     Операция — ++AffectVisibilityCounter
193 Иначе
195   Объявляет — const uint32 SortOrder = FSlateAttributeDescriptor::DefaultSortOrder(AttributeOffset);
196   Объявляет — const int32 InsertLocation = Algo::LowerBoundBy(Attributes, SortOrder, [](const FGetterItem& Item) { return Item.SortOrder; }, TLess<>());
197   Вызывает Attributes.Insert({ &Attribute, SortOrder, MoveTemp(Getter) }, InsertLocation)
```

<a id="sym-1568046"></a>

## FSlateAttributeMetaData::RegisterMemberAttributeImpl::__anon6c1efb560202

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 186 · function

```
FSlateAttributeMetaData::RegisterMemberAttributeImpl::__anon6c1efb560202(const FGetterItem& Item)
```

Лямбда AST · строки 186–186

```
186 Захват лямбды — []
186 Возвращает Item.SortOrder
```

<a id="sym-1568047"></a>

## FSlateAttributeMetaData::RegisterMemberAttributeImpl::__anon6c1efb560302

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 196 · function

```
FSlateAttributeMetaData::RegisterMemberAttributeImpl::__anon6c1efb560302(const FGetterItem& Item)
```

Лямбда AST · строки 196–196

```
196 Захват лямбды — []
196 Возвращает Item.SortOrder
```

<a id="sym-1568048"></a>

## FSlateAttributeMetaData::RegisterManagedAttributeImpl

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 202 · function

```
void FSlateAttributeMetaData::RegisterManagedAttributeImpl(SWidget & OwningWidget,FSlateAttributeBase & Attribute,TUniquePtr<ISlateAttributeGetter> && Getter)
```

AST · строки 202–206

```
204 Объявляет — const uint32 ManagedSortOrder = std::numeric_limits<uint32>::max();
205 Вызывает Attributes.Emplace(&Attribute, ManagedSortOrder, MoveTemp(Getter))
```

<a id="sym-1568049"></a>

## FSlateAttributeMetaData::RegisterContainAttributeImpl

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 209 · function

```
void FSlateAttributeMetaData::RegisterContainAttributeImpl(ISlateAttributeContainer & OwningContainer,SWidget & OwningWidget,FSlateAttributeBase & Attribute,TUniquePtr<ISlateAttributeGetter> && Getter)
```

AST · строки 209–228

```
211 Объявляет — const FSlateAttributeDescriptor& Descriptor = OwningWidget.GetWidgetClass().GetAttributeDescriptor();
212 Объявляет — const FName ContainerName = OwningContainer.GetContainerName();
213 Объявляет — const FSlateAttributeDescriptor::OffsetType AttributeOffset = UE::Private::FindContainOffset(OwningContainer, Attribute);
214 Объявляет — const FSlateAttributeDescriptor::FAttribute* FoundAttribute = Descriptor.FindContainedAttribute(ContainerName, AttributeOffset);
215 Вызывает ensureAlwaysMsgf(FoundAttribute, TEXT("Attribute with offset '%d' is not registered. All Slot Attributes needs to be registered."), AttributeOffset)
216 Если (FoundAttribute)
218   Объявляет — const FSlateAttributeDescriptor::FContainer* FoundCountainer = Descriptor.FindContainer(ContainerName);
219   Вызывает ensureAlwaysMsgf(FoundCountainer, TEXT("The container '%s' doesn't not exist."), *ContainerName.ToString())
220   Если (FoundCountainer)
222     Объявляет — FGetterItem NewItem{ &Attribute, FoundAttribute->GetSortOrder(), MoveTemp(Getter), FoundAttribute };
223     Записывает в NewItem.AttributeContainerOffset значение UE::Private::FindAttributeContainerOffset(&OwningContainer, &Attribute)
224     Объявляет — const int32 InsertLocation = Algo::LowerBound(Attributes, NewItem, TLess<>());
225     Вызывает Attributes.Insert(MoveTemp(NewItem), InsertLocation)
```

<a id="sym-1568050"></a>

## FSlateAttributeMetaData::UnregisterAttribute

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 231 · function

```
bool FSlateAttributeMetaData::UnregisterAttribute(SWidget & OwningWidget,const FSlateAttributeBase & Attribute)
```

AST · строки 231–241

```
233 Если (FSlateAttributeMetaData* AttributeMetaData = FSlateAttributeMetaData::FindMetaData(OwningWidget))
235   Вызывает check(AttributeMetaData->Attributes.Num() != 0)
236   Объявляет — const bool bResult = AttributeMetaData->UnregisterAttributeImpl(Attribute);
237   Вызывает AttributeMetaData->RemoveMetaDataIfNeeded(OwningWidget, bResult)
238   Возвращает bResult
240 Возвращает false
```

<a id="sym-1568051"></a>

## FSlateAttributeMetaData::RemoveMetaDataIfNeeded

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 244 · function

```
void FSlateAttributeMetaData::RemoveMetaDataIfNeeded(SWidget & OwningWidget,bool bRemoved) const
```

AST · строки 244–256

```
246 Если (Attributes.Num() == 0)
248   Вызывает check(bRemoved)
249   Записывает в OwningWidget.bHasRegisteredSlateAttribute значение false
250   Вызывает OwningWidget.MetaData.RemoveAtSwap(0)
251   Если (OwningWidget.IsConstructed() && OwningWidget.IsAttributesUpdatesEnabled())
253     Вызывает OwningWidget.Invalidate(EInvalidateWidgetReason::AttributeRegistration)
```

<a id="sym-1568052"></a>

## FSlateAttributeMetaData::UnregisterAttribute

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 259 · function

```
bool FSlateAttributeMetaData::UnregisterAttribute(ISlateAttributeContainer & OwningContainer,const FSlateAttributeBase & Attribute)
```

AST · строки 259–263

```
261 Объявляет — SWidget& OwningWidget = OwningContainer.GetContainerWidget();
262 Возвращает UnregisterAttribute(OwningWidget, Attribute)
```

<a id="sym-1568053"></a>

## FSlateAttributeMetaData::UnregisterAttributeImpl

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 266 · function

```
bool FSlateAttributeMetaData::UnregisterAttributeImpl(const FSlateAttributeBase & Attribute)
```

AST · строки 266–280

```
268 Объявляет — const int32 FoundIndex = IndexOfAttribute(Attribute);
269 Если (FoundIndex != INDEX_NONE)
271   Если (Attributes[FoundIndex].CachedAttributeDescriptor && Attributes[FoundIndex].CachedAttributeDescriptor->DoesAffectVisibility())
273     Вызывает check(AffectVisibilityCounter > 0)
274     Операция — --AffectVisibilityCounter
276   Вызывает Attributes.RemoveAt(FoundIndex)
277   Возвращает true
279 Возвращает false
```

<a id="sym-1568054"></a>

## FSlateAttributeMetaData::GetAttributeNames

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 283 · function

```
TArray<FName> FSlateAttributeMetaData::GetAttributeNames(const SWidget & OwningWidget)
```

AST · строки 283–299

```
285 Объявляет — TArray<FName> Names;
286 Если (FSlateAttributeMetaData* AttributeMetaData = FSlateAttributeMetaData::FindMetaData(OwningWidget))
288   Вызывает Names.Reserve(AttributeMetaData->Attributes.Num())
289   Перебор — for (const FGetterItem& Getter : AttributeMetaData->Attributes)
291     Объявляет — const FName Name = Getter.GetAttributeName(OwningWidget);
292     Если (Name.IsValid())
294       Вызывает Names.Add(Name)
298 Возвращает Names
```

<a id="sym-1568055"></a>

## DebugSlateAttribute

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 302 · function

```
const TCHAR * DebugSlateAttribute(const SWidget * Widget,int32 Index)
```

AST · строки 302–320

```
304 Если (Widget)
306   Если (const FSlateAttributeMetaData* MetaData = FSlateAttributeMetaData::FindMetaData(*Widget))
308     Если (MetaData->Attributes.IsValidIndex(Index))
310       Объявляет — FName AttributeName = MetaData->Attributes[Index].GetAttributeName(*Widget);
313       Объявляет — static TCHAR TempName[FName::StringBufferSize];
314       Вызывает FCString::Strcpy(TempName, *FName::SafeString(AttributeName.GetDisplayIndex(), AttributeName.GetNumber()))
315       Возвращает TempName
319 Возвращает nullptr
```

<a id="sym-1568056"></a>

## FSlateAttributeMetaData::FGetterItem::GetAttributeName

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 323 · function

```
FName FSlateAttributeMetaData::FGetterItem::GetAttributeName(const SWidget & OwningWidget) const
```

Границы Ctags · строки 323–326

```
325 Возвращает CachedAttributeDescriptor ? CachedAttributeDescriptor->GetName() : FName()
```

<a id="sym-1568057"></a>

## FSlateAttributeMetaData::InvalidateWidget

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 329 · function

```
void FSlateAttributeMetaData::InvalidateWidget(SWidget & OwningWidget,const FSlateAttributeBase & Attribute,ESlateAttributeType AttributeType,EInvalidateWidgetReason Reason)
```

AST · строки 329–375

```
336 Если (!OwningWidget.IsConstructed())
338   Завершает вызов без значения
341 Объявляет — const FSlateAttributeDescriptor::FAttributeValueChangedDelegate* OnValueChangedCallback = nullptr;
343 Если (FSlateAttributeMetaData* AttributeMetaData = FSlateAttributeMetaData::FindMetaData(OwningWidget))
345   Объявляет — const int32 FoundIndex = AttributeMetaData->IndexOfAttribute(Attribute);
346   Если (FoundIndex != INDEX_NONE)
348     Объявляет — const FGetterItem& GetterItem = AttributeMetaData->Attributes[FoundIndex];
349     Если (GetterItem.CachedAttributeDescriptor)
351       Вызывает ensureMsgf(Reason == EInvalidateWidgetReason::None, TEXT("SWidget is using the AttributeDescriptor, the invalidation reason should only be defined in one place. See SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION"))
352       Вызывает GetterItem.CachedAttributeDescriptor->ExecuteOnValueChangedIfBound(OwningWidget)
353       Записывает в Reason значение GetterItem.CachedAttributeDescriptor->GetInvalidationReason(OwningWidget)
357   Иначе
357     Если (AttributeType == ESlateAttributeType::Member)
359       Записывает в Reason значение UE::Private::InvalidateForMember(OwningWidget, Attribute, Reason)
362   Обновляет Reason операцией |= с AttributeMetaData->CachedInvalidationReason
363   Записывает в AttributeMetaData->CachedInvalidationReason значение EInvalidateWidgetReason::None
365 Иначе
365   Если (AttributeType == ESlateAttributeType::Member)
367     Записывает в Reason значение UE::Private::InvalidateForMember(OwningWidget, Attribute, Reason)
370 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
371   Вызывает ensureAlwaysMsgf(FSlateAttributeBase::IsInvalidateWidgetReasonSupported(Reason), TEXT("%s is not an EInvalidateWidgetReason supported by SlateAttribute."), *LexToString(Reason))
374 Вызывает OwningWidget.Invalidate(Reason)
```

<a id="sym-1568058"></a>

## FSlateAttributeMetaData::InvalidateWidget

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 378 · function

```
void FSlateAttributeMetaData::InvalidateWidget(ISlateAttributeContainer & OwningContainer,const FSlateAttributeBase & Attribute,ESlateAttributeType AttributeType,EInvalidateWidgetReason Reason)
```

AST · строки 378–423

```
380 Вызывает check(AttributeType == SlateAttributePrivate::ESlateAttributeType::Contained)
382 Объявляет — SWidget& Widget = OwningContainer.GetContainerWidget();
383 Если (!Widget.IsConstructed())
385   Завершает вызов без значения
388 Объявляет — const FSlateAttributeDescriptor::FAttributeValueChangedDelegate* OnValueChangedCallback = nullptr;
390 Если (FSlateAttributeMetaData* AttributeMetaData = FSlateAttributeMetaData::FindMetaData(Widget))
392   Объявляет — const int32 FoundIndex = AttributeMetaData->IndexOfAttribute(Attribute);
393   Если (FoundIndex != INDEX_NONE)
395     Объявляет — const FGetterItem& GetterItem = AttributeMetaData->Attributes[FoundIndex];
396     Если (GetterItem.CachedAttributeDescriptor)
398       Вызывает ensureMsgf(Reason == EInvalidateWidgetReason::None, TEXT("SWidget is using the AttributeDescriptor, the invalidation reason should only be defined in one place. See SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION"))
399       Вызывает GetterItem.CachedAttributeDescriptor->ExecuteOnValueChangedIfBound(Widget)
400       Записывает в Reason значение GetterItem.CachedAttributeDescriptor->GetInvalidationReason(Widget)
405   Иначе
407     Записывает в Reason значение UE::Private::InvalidateForContained(OwningContainer, Widget, Attribute, Reason)
410   Обновляет Reason операцией |= с AttributeMetaData->CachedInvalidationReason
411   Записывает в AttributeMetaData->CachedInvalidationReason значение EInvalidateWidgetReason::None
413 Иначе
415   Записывает в Reason значение UE::Private::InvalidateForContained(OwningContainer, Widget, Attribute, Reason)
418 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
419   Вызывает ensureAlwaysMsgf(FSlateAttributeBase::IsInvalidateWidgetReasonSupported(Reason), TEXT("%s is not an EInvalidateWidgetReason supported by SlateAttribute."), *LexToString(Reason))
422 Вызывает Widget.Invalidate(Reason)
```

<a id="sym-1568059"></a>

## FSlateAttributeMetaData::UpdateAllAttributes

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 426 · function

```
void FSlateAttributeMetaData::UpdateAllAttributes(SWidget & OwningWidget,EInvalidationPermission InvalidationStyle)
```

AST · строки 426–434

```
428 Вызывает SCOPE_CYCLE_COUNTER(STAT_Slate_UpdateAllAttributes)
430 Если (FSlateAttributeMetaData* AttributeMetaData = FSlateAttributeMetaData::FindMetaData(OwningWidget))
432   Вызывает AttributeMetaData->UpdateAttributesImpl(OwningWidget, InvalidationStyle, 0, AttributeMetaData->Attributes.Num())
```

<a id="sym-1568060"></a>

## FSlateAttributeMetaData::UpdateOnlyVisibilityAttributes

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 437 · function

```
void FSlateAttributeMetaData::UpdateOnlyVisibilityAttributes(SWidget & OwningWidget,EInvalidationPermission InvalidationStyle)
```

AST · строки 437–450

```
439 Вызывает SCOPE_CYCLE_COUNTER(STAT_Slate_UpdateVisibilityAttributes)
441 Если (FSlateAttributeMetaData* AttributeMetaData = FSlateAttributeMetaData::FindMetaData(OwningWidget))
443   Если (AttributeMetaData->AffectVisibilityCounter > 0)
445     Объявляет — const int32 StartIndex = 0;
446     Объявляет — const int32 EndIndex = AttributeMetaData->AffectVisibilityCounter;
447     Вызывает AttributeMetaData->UpdateAttributesImpl(OwningWidget, InvalidationStyle, StartIndex, EndIndex)
```

<a id="sym-1568061"></a>

## FSlateAttributeMetaData::UpdateExceptVisibilityAttributes

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 453 · function

```
void FSlateAttributeMetaData::UpdateExceptVisibilityAttributes(SWidget & OwningWidget,EInvalidationPermission InvalidationStyle)
```

AST · строки 453–466

```
455 Вызывает SCOPE_CYCLE_COUNTER(STAT_Slate_UpdateExceptVisibilityAttributes)
457 Если (FSlateAttributeMetaData* AttributeMetaData = FSlateAttributeMetaData::FindMetaData(OwningWidget))
459   Если (AttributeMetaData->AffectVisibilityCounter < AttributeMetaData->Attributes.Num())
461     Объявляет — const int32 StartIndex = AttributeMetaData->AffectVisibilityCounter;
462     Объявляет — const int32 EndIndex = AttributeMetaData->Attributes.Num();
463     Вызывает AttributeMetaData->UpdateAttributesImpl(OwningWidget, InvalidationStyle, StartIndex, EndIndex)
```

<a id="sym-1568062"></a>

## FSlateAttributeMetaData::UpdateChildrenOnlyVisibilityAttributes

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 469 · function

```
void FSlateAttributeMetaData::UpdateChildrenOnlyVisibilityAttributes(SWidget & OwningWidget,EInvalidationPermission InvalidationStyle,bool bRecursive)
```

AST · строки 469–481

```
471 Вызывает SCOPE_CYCLE_COUNTER(STAT_Slate_UpdateChildrenOnlyVisibilityAttributes)
473 Вызывает OwningWidget.GetChildren()->ForEachWidget([InvalidationStyle, bRecursive](SWidget& Child) { UpdateOnlyVisibilityAttributes(Child, InvalidationStyle); if (bRecursive) { UpdateChildrenOnlyVisibilityAttributes(Child, InvalidationStyle, bRecursive); } })
```

<a id="sym-1568063"></a>

## FSlateAttributeMetaData::UpdateChildrenOnlyVisibilityAttributes::__anon6c1efb560402

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 474 · function

```
FSlateAttributeMetaData::UpdateChildrenOnlyVisibilityAttributes::__anon6c1efb560402(SWidget& Child)
```

Лямбда AST · строки 474–480

```
473 Захват лямбды — [InvalidationStyle, bRecursive]
475 Вызывает UpdateOnlyVisibilityAttributes(Child, InvalidationStyle)
476 Если (bRecursive)
478   Вызывает UpdateChildrenOnlyVisibilityAttributes(Child, InvalidationStyle, bRecursive)
```

<a id="sym-1568064"></a>

## FSlateAttributeMetaData::ApplyDelayedInvalidation

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 484 · function

```
void FSlateAttributeMetaData::ApplyDelayedInvalidation(SWidget & OwningWidget)
```

AST · строки 484–493

```
486 Если (FSlateAttributeMetaData* AttributeMetaData = FSlateAttributeMetaData::FindMetaData(OwningWidget))
488   Если (AttributeMetaData->CachedInvalidationReason != EInvalidateWidgetReason::None)
490     Вызывает OwningWidget.Invalidate(AttributeMetaData->CachedInvalidationReason)
```

<a id="sym-1568065"></a>

## FSlateAttributeMetaData::UpdateAttributesImpl

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 496 · function

```
void FSlateAttributeMetaData::UpdateAttributesImpl(SWidget & OwningWidget,EInvalidationPermission InvalidationStyle,int32 StartIndex,int32 IndexNum)
```

AST · строки 496–540

```
498 Объявляет — bool bInvalidateIfNeeded = (InvalidationStyle == EInvalidationPermission::AllowInvalidation) || (InvalidationStyle == EInvalidationPermission::AllowInvalidationIfConstructed && OwningWidget.IsConstructed());
499 Объявляет — bool bAllowInvalidation = bInvalidateIfNeeded || InvalidationStyle == EInvalidationPermission::DelayInvalidation;
500 Объявляет — EInvalidateWidgetReason InvalidationReason = EInvalidateWidgetReason::None;
501 Цикл — for (int32 Index = StartIndex; Index < IndexNum; ++Index)
503   Объявляет — FGetterItem& GetterItem = Attributes[Index];
505   Объявляет — ISlateAttributeGetter::FUpdateAttributeResult Result = GetterItem.Getter->UpdateAttribute(OwningWidget);
506   Если (Result.bInvalidationRequested)
508     Если (GetterItem.CachedAttributeDescriptor)
510       Вызывает GetterItem.CachedAttributeDescriptor->ExecuteOnValueChangedIfBound(OwningWidget)
511       Если (bAllowInvalidation)
513         Обновляет InvalidationReason операцией |= с GetterItem.CachedAttributeDescriptor->GetInvalidationReason(OwningWidget)
516     Иначе
516       Если (bAllowInvalidation)
518         Обновляет InvalidationReason операцией |= с Result.InvalidationReason
523 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
524   Вызывает ensureAlwaysMsgf(FSlateAttributeBase::IsInvalidateWidgetReasonSupported(InvalidationReason), TEXT("'%s' is not an EInvalidateWidgetReason supported by SlateAttribute."), *LexToString(InvalidationReason))
527 Если (bInvalidateIfNeeded)
529   Вызывает OwningWidget.Invalidate(InvalidationReason | CachedInvalidationReason)
530   Записывает в CachedInvalidationReason значение EInvalidateWidgetReason::None
532 Иначе
532   Если (InvalidationStyle == EInvalidationPermission::DelayInvalidation)
534     Обновляет CachedInvalidationReason операцией |= с InvalidationReason
536   Иначе
536     Если (InvalidationStyle == EInvalidationPermission::DenyAndClearDelayedInvalidation)
538       Записывает в CachedInvalidationReason значение EInvalidateWidgetReason::None
```

<a id="sym-1568066"></a>

## FSlateAttributeMetaData::UpdateAttribute

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 543 · function

```
void FSlateAttributeMetaData::UpdateAttribute(SWidget & OwningWidget,FSlateAttributeBase & Attribute)
```

AST · строки 543–570

```
545 Если (FSlateAttributeMetaData* AttributeMetaData = FSlateAttributeMetaData::FindMetaData(OwningWidget))
547   Объявляет — const int32 FoundIndex = AttributeMetaData->IndexOfAttribute(Attribute);
548   Если (FoundIndex != INDEX_NONE)
550     Объявляет — FGetterItem& GetterItem = AttributeMetaData->Attributes[FoundIndex];
551     Вызывает checkSlow(GetterItem.Getter.Get())
552     Объявляет — ISlateAttributeGetter::FUpdateAttributeResult Result = GetterItem.Getter->UpdateAttribute(OwningWidget);
553     Если (Result.bInvalidationRequested && OwningWidget.IsConstructed())
555       Объявляет — EInvalidateWidgetReason InvalidationReason = Result.InvalidationReason;
556       Если (GetterItem.CachedAttributeDescriptor)
558         Вызывает GetterItem.CachedAttributeDescriptor->ExecuteOnValueChangedIfBound(OwningWidget)
559         Записывает в InvalidationReason значение GetterItem.CachedAttributeDescriptor->GetInvalidationReason(OwningWidget)
562       Ветка препроцессора — #if WITH_SLATE_DEBUGGING
563         Вызывает ensureAlwaysMsgf(FSlateAttributeBase::IsInvalidateWidgetReasonSupported(InvalidationReason), TEXT("%s is not an EInvalidateWidgetReason supported by SlateAttribute."), *LexToString(InvalidationReason))
565       Вызывает OwningWidget.Invalidate(InvalidationReason | AttributeMetaData->CachedInvalidationReason)
566       Записывает в AttributeMetaData->CachedInvalidationReason значение EInvalidateWidgetReason::None
```

<a id="sym-1568067"></a>

## FSlateAttributeMetaData::IsAttributeBound

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 573 · function

```
bool FSlateAttributeMetaData::IsAttributeBound(const SWidget & OwningWidget,const FSlateAttributeBase & Attribute)
```

AST · строки 573–580

```
575 Если (FSlateAttributeMetaData* AttributeMetaData = FSlateAttributeMetaData::FindMetaData(OwningWidget))
577   Возвращает AttributeMetaData->IndexOfAttribute(Attribute) != INDEX_NONE
579 Возвращает false
```

<a id="sym-1568068"></a>

## FSlateAttributeMetaData::GetAttributeGetter

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 583 · function

```
SlateAttributePrivate::ISlateAttributeGetter * FSlateAttributeMetaData::GetAttributeGetter(const SWidget & OwningWidget,const FSlateAttributeBase & Attribute)
```

AST · строки 583–594

```
585 Если (FSlateAttributeMetaData* AttributeMetaData = FSlateAttributeMetaData::FindMetaData(OwningWidget))
587   Объявляет — const int32 FoundIndex = AttributeMetaData->IndexOfAttribute(Attribute);
588   Если (FoundIndex != INDEX_NONE)
590     Возвращает AttributeMetaData->Attributes[FoundIndex].Getter.Get()
593 Возвращает nullptr
```

<a id="sym-1568069"></a>

## FSlateAttributeMetaData::GetAttributeGetterHandle

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 597 · function

```
FDelegateHandle FSlateAttributeMetaData::GetAttributeGetterHandle(const SWidget & OwningWidget,const FSlateAttributeBase & Attribute)
```

AST · строки 597–608

```
599 Если (FSlateAttributeMetaData* AttributeMetaData = FSlateAttributeMetaData::FindMetaData(OwningWidget))
601   Объявляет — const int32 FoundIndex = AttributeMetaData->IndexOfAttribute(Attribute);
602   Если (FoundIndex != INDEX_NONE)
604     Возвращает AttributeMetaData->Attributes[FoundIndex].Getter->GetDelegateHandle()
607 Возвращает FDelegateHandle()
```

<a id="sym-1568070"></a>

## FSlateAttributeMetaData::MoveAttribute

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 611 · function

```
void FSlateAttributeMetaData::MoveAttribute(const SWidget & OwningWidget,FSlateAttributeBase & NewAttribute,ESlateAttributeType AttributeType,const FSlateAttributeBase * PreviousAttribute)
```

AST · строки 611–624

```
613 Вызывает checkf(AttributeType == ESlateAttributeType::Managed, TEXT("TSlateAttribute cannot be moved. This should be already prevented in SlateAttribute.h"))
614 Если (FSlateAttributeMetaData* AttributeMetaData = FSlateAttributeMetaData::FindMetaData(OwningWidget))
616   Объявляет — const int32 FoundIndex = AttributeMetaData->Attributes.IndexOfByPredicate([PreviousAttribute](const FGetterItem& Item) { return Item.Attribute == PreviousAttribute; });
617   Если (FoundIndex != INDEX_NONE)
619     Записывает в AttributeMetaData->Attributes[FoundIndex].Attribute значение &NewAttribute
620     Вызывает AttributeMetaData->Attributes[FoundIndex].Getter->SetAttribute(NewAttribute)
```

<a id="sym-1568071"></a>

## FSlateAttributeMetaData::MoveAttribute::__anon6c1efb560502

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 616 · function

```
FSlateAttributeMetaData::MoveAttribute::__anon6c1efb560502(const FGetterItem& Item)
```

Лямбда AST · строки 616–616

```
616 Захват лямбды — [PreviousAttribute]
616 Возвращает Item.Attribute == PreviousAttribute
```

<a id="sym-1568072"></a>

## FSlateAttributeMetaData::RemoveContainerWidget

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 627 · function

```
void FSlateAttributeMetaData::RemoveContainerWidget(SWidget & OwningWidget,ISlateAttributeContainer & Container)
```

AST · строки 627–640

```
631 Если (FSlateAttributeMetaData* AttributeMetaData = FSlateAttributeMetaData::FindMetaData(OwningWidget))
633   Объявляет — int32 RemoveCount = AttributeMetaData->Attributes.RemoveAll([ContainerPtr = &Container](const FGetterItem& Item) { return Item.GetAttributeContainer() == ContainerPtr; });
638   Вызывает AttributeMetaData->RemoveMetaDataIfNeeded(OwningWidget, RemoveCount>0)
```

<a id="sym-1568073"></a>

## FSlateAttributeMetaData::RemoveContainerWidget::__anon6c1efb560602

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 634 · function

```
FSlateAttributeMetaData::RemoveContainerWidget::__anon6c1efb560602(const FGetterItem& Item)
```

Лямбда AST · строки 634–636

```
633 Захват лямбды — [ContainerPtr = &Container]
635 Возвращает Item.GetAttributeContainer() == ContainerPtr
```

<a id="sym-1568074"></a>

## FSlateAttributeMetaData::UpdateContainerSortOrder

Source/Runtime/SlateCore/Private/Types/SlateAttributeMetaData.cpp, строка 643 · function

```
void FSlateAttributeMetaData::UpdateContainerSortOrder(SWidget & OwningWidget,ISlateAttributeContainer & Container)
```

AST · строки 643–649

```
645 Если (FSlateAttributeMetaData* AttributeMetaData = FSlateAttributeMetaData::FindMetaData(OwningWidget))
647   Вызывает AttributeMetaData->Attributes.Sort(TLess<>())
```

<a id="sym-1568075"></a>

## FSlateCursorMetaData::SLATE_METADATA_TYPE

Source/Runtime/SlateCore/Private/Types/SlateCursorMetaData.h, строка 16 · prototype

```
FSlateCursorMetaData::SLATE_METADATA_TYPE(FSlateCursorMetaData,ISlateMetaData)
```

[Одноимённые определения макроса](macros.md#macro-1811)

<a id="sym-1568076"></a>

## FSlateMouseEventsMetaData::SLATE_METADATA_TYPE

Source/Runtime/SlateCore/Private/Types/SlateMouseEventsMetaData.h, строка 13 · prototype

```
FSlateMouseEventsMetaData::SLATE_METADATA_TYPE(FSlateMouseEventsMetaData,ISlateMetaData)
```

[Одноимённые определения макроса](macros.md#macro-1811)

<a id="sym-1568077"></a>

## FSlateToolTipForceFieldExpansionMetaData::SLATE_METADATA_TYPE

Source/Runtime/SlateCore/Private/Types/SlateToolTipForceFieldExpansionMetaData.h, строка 17 · prototype

```
FSlateToolTipForceFieldExpansionMetaData::SLATE_METADATA_TYPE(FSlateToolTipForceFieldExpansionMetaData,ISlateMetaData)
```

[Одноимённые определения макроса](macros.md#macro-1811)

<a id="sym-1568078"></a>

## FSlateToolTipMetaData::SLATE_METADATA_TYPE

Source/Runtime/SlateCore/Private/Types/SlateToolTipMetaData.h, строка 14 · prototype

```
FSlateToolTipMetaData::SLATE_METADATA_TYPE(FSlateToolTipMetaData,ISlateMetaData)
```

[Одноимённые определения макроса](macros.md#macro-1811)

<a id="sym-1568079"></a>

## UE::Slate::FDeprecateSlateVectorPtrVariant::FDeprecateSlateVectorPtrVariant

Source/Runtime/SlateCore/Private/Types/SlateVector2.cpp, строка 11 · function

```
UE::Slate::FDeprecateSlateVectorPtrVariant::FDeprecateSlateVectorPtrVariant(FDeprecateSlateVector2D * InInstance)
```

AST · строки 11–14

```
12 Инициализирует — : Instance(InInstance)
13 Пустое тело функции.
```

<a id="sym-1568080"></a>

## UE::Slate::FDeprecateSlateVectorPtrVariant::operator const FVector2D*

Source/Runtime/SlateCore/Private/Types/SlateVector2.cpp, строка 16 · function

```
UE::Slate::FDeprecateSlateVectorPtrVariant::operator const FVector2D*() const
```

Границы Ctags · строки 16–20

```
18 Записывает в DoubleVector значение FVector2D(Instance->X, Instance->Y)
19 Возвращает &DoubleVector
```

<a id="sym-1568081"></a>

## UE::Slate::FDeprecateSlateVectorPtrVariant::operator const FVector2f*

Source/Runtime/SlateCore/Private/Types/SlateVector2.cpp, строка 22 · function

```
UE::Slate::FDeprecateSlateVectorPtrVariant::operator const FVector2f*() const
```

Границы Ctags · строки 22–25

```
24 Возвращает Instance
```

<a id="sym-1568082"></a>

## UE::Slate::FDeprecateSlateVectorPtrVariant::operator FVector2f*

Source/Runtime/SlateCore/Private/Types/SlateVector2.cpp, строка 27 · function

```
UE::Slate::FDeprecateSlateVectorPtrVariant::operator FVector2f*()
```

Границы Ctags · строки 27–30

```
29 Возвращает Instance
```

<a id="sym-1568083"></a>

## FDeprecateSlateVector2D::Serialize

Source/Runtime/SlateCore/Private/Types/SlateVector2.cpp, строка 34 · function

```
bool FDeprecateSlateVector2D::Serialize(FStructuredArchive::FSlot Slot)
```

AST · строки 34–39

```
37 Операция — Slot << static_cast<FVector2f&>(*this)
38 Возвращает true
```

<a id="sym-1568084"></a>

## FDeprecateSlateVector2D::SerializeFromMismatchedTag

Source/Runtime/SlateCore/Private/Types/SlateVector2.cpp, строка 41 · function

```
bool FDeprecateSlateVector2D::SerializeFromMismatchedTag(const struct FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 41–76

```
43 Если (Tag.GetType().IsStruct(NAME_Vector2d))
45   Объявляет — FVector2d OldVector;
46   Операция — Slot << OldVector
47   Записывает в *this значение UE::Slate::CastToVector2f(OldVector)
48   Возвращает true
50 Иначе
50   Если (Tag.GetType().IsStruct(NAME_Vector2f))
52     Объявляет — FVector2f OldVector;
53     Операция — Slot << OldVector
54     Записывает в *this значение OldVector
55     Возвращает true
57   Иначе
57     Если (Tag.GetType().IsStruct(NAME_Vector2D))
59       Если (Slot.GetUnderlyingArchive().UEVer() < EUnrealEngineObjectUE5Version::LARGE_WORLD_COORDINATES)
61         Объявляет — FVector2f OldVector;
62         Операция — Slot << OldVector
63         Записывает в *this значение OldVector
64         Возвращает true
66       Иначе
68         Объявляет — FVector2d OldVector;
69         Операция — Slot << OldVector
70         Записывает в *this значение UE::Slate::CastToVector2f(OldVector)
71         Возвращает true
75 Возвращает false
```

<a id="sym-1568085"></a>

## FDeprecateSlateVector2D::ComponentwiseAllLessThan

Source/Runtime/SlateCore/Private/Types/SlateVector2.cpp, строка 78 · function

```
bool FDeprecateSlateVector2D::ComponentwiseAllLessThan(const UE::Slate::FDeprecateVector2DParameter & Other) const
```

Возвращает результат FVector2f::ComponentwiseAllLessThan с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает FVector2f::ComponentwiseAllLessThan(Other)
```

<a id="sym-1568086"></a>

## FDeprecateSlateVector2D::ComponentwiseAllGreaterThan

Source/Runtime/SlateCore/Private/Types/SlateVector2.cpp, строка 83 · function

```
bool FDeprecateSlateVector2D::ComponentwiseAllGreaterThan(const UE::Slate::FDeprecateVector2DParameter & Other) const
```

Возвращает результат FVector2f::ComponentwiseAllGreaterThan с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает FVector2f::ComponentwiseAllGreaterThan(Other)
```

<a id="sym-1568087"></a>

## FDeprecateSlateVector2D::ComponentwiseAllLessOrEqual

Source/Runtime/SlateCore/Private/Types/SlateVector2.cpp, строка 88 · function

```
bool FDeprecateSlateVector2D::ComponentwiseAllLessOrEqual(const UE::Slate::FDeprecateVector2DParameter & Other) const
```

Возвращает результат FVector2f::ComponentwiseAllLessOrEqual с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает FVector2f::ComponentwiseAllLessOrEqual(Other)
```

<a id="sym-1568088"></a>

## FDeprecateSlateVector2D::ComponentwiseAllGreaterOrEqual

Source/Runtime/SlateCore/Private/Types/SlateVector2.cpp, строка 93 · function

```
bool FDeprecateSlateVector2D::ComponentwiseAllGreaterOrEqual(const UE::Slate::FDeprecateVector2DParameter & Other) const
```

Возвращает результат FVector2f::ComponentwiseAllGreaterOrEqual с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает FVector2f::ComponentwiseAllGreaterOrEqual(Other)
```

<a id="sym-1568089"></a>

## FTrackedMetaData::FTrackedMetaData

Source/Runtime/SlateCore/Private/Types/TrackedMetaData.cpp, строка 6 · function

```
FTrackedMetaData::FTrackedMetaData(const SWidget * InTrackedWidget,TArray<FName> && InTags)
```

AST · строки 6–17

```
8 Если (FSlateWidgetTracker::Get().IsEnabled())
10   Если (ensure(InTrackedWidget != nullptr && InTags.Num() > 0))
12     Записывает в TrackedWidget значение InTrackedWidget
13     Записывает в Tags значение MoveTemp(InTags)
14     Вызывает FSlateWidgetTracker::Get().AddTrackedWidget(TrackedWidget, Tags)
```

<a id="sym-1568090"></a>

## FTrackedMetaData::FTrackedMetaData

Source/Runtime/SlateCore/Private/Types/TrackedMetaData.cpp, строка 19 · function

```
FTrackedMetaData::FTrackedMetaData(const SWidget * InTrackedWidget,FName InTags)
```

AST · строки 19–30

```
21 Если (FSlateWidgetTracker::Get().IsEnabled())
23   Если (ensure(InTrackedWidget != nullptr && !InTags.IsNone()))
25     Записывает в TrackedWidget значение InTrackedWidget
26     Вызывает Tags.Emplace(MoveTemp(InTags))
27     Вызывает FSlateWidgetTracker::Get().AddTrackedWidget(TrackedWidget, Tags)
```

<a id="sym-1568091"></a>

## FTrackedMetaData::~FTrackedMetaData

Source/Runtime/SlateCore/Private/Types/TrackedMetaData.cpp, строка 32 · function

```
FTrackedMetaData::~FTrackedMetaData()
```

AST · строки 32–38

```
34 Если (FSlateWidgetTracker::Get().IsEnabled())
36   Вызывает FSlateWidgetTracker::Get().RemoveTrackedWidget(TrackedWidget)
```

<a id="sym-1568092"></a>

## FWidgetStyle::SetForegroundColor

Source/Runtime/SlateCore/Private/Types/WidgetStyle.cpp, строка 17 · function

```
FWidgetStyle & FWidgetStyle::SetForegroundColor(const TAttribute<struct FSlateColor> & InForeground)
```

Границы Ctags · строки 17–25

```
19 Записывает в ForegroundColor значение InForeground.Get().GetColor(*this)
21 Записывает в SubduedForeground значение ForegroundColor
22 Обновляет SubduedForeground.A операцией *= с SubdueAmount
24 Возвращает *this
```

<a id="sym-1568093"></a>

## FSlateAccessibleMessageHandler::FSlateAccessibleMessageHandler

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateAccessibleMessageHandler.cpp, строка 22 · function

```
FSlateAccessibleMessageHandler::FSlateAccessibleMessageHandler()
```

AST · строки 22–30

```
23 Инициализирует — : FGenericAccessibleMessageHandler() #if ACCESSIBILITY_DEBUG_RESPONSIVENESS , EnqueueEvent(FGenericPlatformProcess::GetSynchEventFromPool(false)) #endif , bDirty(false)
29 Записывает в bApplicationIsAccessible значение true
```

<a id="sym-1568094"></a>

## FSlateAccessibleMessageHandler::OnActivate

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateAccessibleMessageHandler.cpp, строка 32 · function

```
void FSlateAccessibleMessageHandler::OnActivate()
```

Выполняет присваивание bDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в bDirty значение true
```

<a id="sym-1568095"></a>

## FSlateAccessibleMessageHandler::OnDeactivate

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateAccessibleMessageHandler.cpp, строка 37 · function

```
void FSlateAccessibleMessageHandler::OnDeactivate()
```

Передаёт управление FSlateAccessibleWidgetCache::ClearAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает FSlateAccessibleWidgetCache::ClearAll()
```

<a id="sym-1568096"></a>

## FSlateAccessibleMessageHandler::GetAccessibleWindow

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateAccessibleMessageHandler.cpp, строка 42 · function

```
TSharedPtr<IAccessibleWidget> FSlateAccessibleMessageHandler::GetAccessibleWindow(const TSharedRef<FGenericWindow> & InWindow) const
```

AST · строки 42–50

```
44 Если (IsActive())
46   Объявляет — TSharedPtr<SWindow> SlateWindow = FSlateWindowHelper::FindWindowByPlatformWindow(FSlateApplicationBase::Get().GetTopLevelWindows(), InWindow);
47   Возвращает FSlateAccessibleWidgetCache::GetAccessibleWidgetChecked(SlateWindow)
49 Возвращает nullptr
```

<a id="sym-1568097"></a>

## FSlateAccessibleMessageHandler::GetAccessibleWindowId

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateAccessibleMessageHandler.cpp, строка 52 · function

```
AccessibleWidgetId FSlateAccessibleMessageHandler::GetAccessibleWindowId(const TSharedRef<FGenericWindow> & InWindow) const
```

AST · строки 52–60

```
54 Объявляет — TSharedPtr<IAccessibleWidget> AccessibleWindow = GetAccessibleWindow(InWindow);
55 Если (AccessibleWindow.IsValid())
57   Возвращает AccessibleWindow->GetId()
59 Возвращает IAccessibleWidget::InvalidAccessibleWidgetId
```

<a id="sym-1568098"></a>

## FSlateAccessibleMessageHandler::GetAccessibleWidgetFromId

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateAccessibleMessageHandler.cpp, строка 62 · function

```
TSharedPtr<IAccessibleWidget> FSlateAccessibleMessageHandler::GetAccessibleWidgetFromId(AccessibleWidgetId Id) const
```

Возвращает результат FSlateAccessibleWidgetCache::GetAccessibleWidgetFromId с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает FSlateAccessibleWidgetCache::GetAccessibleWidgetFromId(Id)
```

<a id="sym-1568099"></a>

## FSlateAccessibleMessageHandler::RunInThread

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateAccessibleMessageHandler.cpp, строка 67 · function

```
void FSlateAccessibleMessageHandler::RunInThread(const TFunction<void ()> & InFunction,bool bWaitForCompletion,ENamedThreads::Type InThread)
```

AST · строки 67–100

```
69 Если (IsActive())
71   Вызывает SCOPE_CYCLE_COUNTER(STAT_AccessibilitySlateRunInThread)
73   Вызывает check(InThread == ENamedThreads::GameThread)
74   Вызывает check(InFunction)
76   Объявляет — ENamedThreads::Type CurrentThreadID = FTaskGraphInterface::Get().GetCurrentThreadIfKnown();
78   Если (CurrentThreadID == ENamedThreads::GameThread)
80     Вызывает InFunction()
82   Иначе
85     Если (bWaitForCompletion)
87       Объявляет — FEvent* CompletionEvent = FGenericPlatformProcess::GetSynchEventFromPool(false);
89       Вызывает check(CompletionEvent)
90       Вызывает EnqueueAccessibleTask(FSlateAccessibleTask(InFunction, CompletionEvent))
91       Вызывает CompletionEvent->Wait()
92       Вызывает FGenericPlatformProcess::ReturnSynchEventToPool(CompletionEvent)
94     Иначе
96       Вызывает EnqueueAccessibleTask(FSlateAccessibleTask(InFunction))
```

<a id="sym-1568100"></a>

## FSlateAccessibleMessageHandler::EnqueueAccessibleTask

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateAccessibleMessageHandler.cpp, строка 102 · function

```
void FSlateAccessibleMessageHandler::EnqueueAccessibleTask(const FSlateAccessibleTask & InAccessibleTask)
```

AST · строки 102–110

```
104 Вызывает SCOPE_CYCLE_COUNTER(STAT_AccessibilitySlateEnqueueAccessibleTask)
105 Объявляет — FScopeLock Lock(&QueueCriticalSection);
106 Вызывает AccessibleTaskStorageQueue.Push(InAccessibleTask)
107 Ветка препроцессора — #if ACCESSIBILITY_DEBUG_RESPONSIVENESS
108   Вызывает EnqueueEvent->Trigger()
```

<a id="sym-1568101"></a>

## FSlateAccessibleMessageHandler::ProcessAccessibleTasks

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateAccessibleMessageHandler.cpp, строка 112 · function

```
void FSlateAccessibleMessageHandler::ProcessAccessibleTasks()
```

AST · строки 112–168

```
114 Если (!IsActive())
116   Завершает вызов без значения
118 Вызывает SCOPE_CYCLE_COUNTER(STAT_AccessibilitySlateProcessAccessibleTasks)
119 Ветка препроцессора — #if !ACCESSIBILITY_DEBUG_RESPONSIVENESS
121   Вызывает check(AccessibleTaskProcessingQueue.Num() == 0)
124   Объявляет — FScopeLock Lock(&QueueCriticalSection);
125   Вызывает Swap(AccessibleTaskStorageQueue, AccessibleTaskProcessingQueue)
127   Цикл с условием — while (AccessibleTaskProcessingQueue.Num() > 0)
129     Объявляет — FSlateAccessibleTask TaskToRun = AccessibleTaskProcessingQueue.Pop();
130     Вызывает TaskToRun.DoTask()
132   Ветка препроцессора — #else
134     Вызывает check(AccessibleTaskProcessingQueue.Num() == 0)
136     Объявляет — FScopeLock Lock(&QueueCriticalSection);
137     Вызывает Swap(AccessibleTaskStorageQueue, AccessibleTaskProcessingQueue)
139     Если (AccessibleTaskProcessingQueue.Num() == 0)
141       Завершает вызов без значения
144     Объявляет — static const double TimeSliceMilliseconds = 0.5;
145     Объявляет — const double TimeSliceSeconds = TimeSliceMilliseconds * 0.001;
146     Объявляет — const double StartTime = FPlatformTime::Seconds();
147     Объявляет — double RemainingTime = TimeSliceSeconds;
148     Цикл с условием — while (RemainingTime > 0)
150       Цикл с условием — while (AccessibleTaskProcessingQueue.Num() > 0)
152         Объявляет — FSlateAccessibleTask TaskToRun = AccessibleTaskProcessingQueue.Pop();
153         Вызывает TaskToRun.DoTask()
155       Объявляет — double ElapsedTime = FPlatformTime::Seconds() - StartTime;
156       Записывает в RemainingTime значение TimeSliceSeconds - ElapsedTime
157       Если (RemainingTime > 0)
160         Ветка препроцессора — #if ACCESSIBILITY_DEBUG_RESPONSIVENESS
161           Вызывает EnqueueEvent->Wait(FTimespan::FromSeconds(RemainingTime))
163         Записывает в ElapsedTime значение FPlatformTime::Seconds() - StartTime
164         Записывает в RemainingTime значение TimeSliceSeconds - ElapsedTime
```

<a id="sym-1568102"></a>

## FSlateAccessibleMessageHandler::OnWidgetRemoved

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateAccessibleMessageHandler.cpp, строка 170 · function

```
void FSlateAccessibleMessageHandler::OnWidgetRemoved(SWidget * Widget)
```

AST · строки 170–182

```
172 Если (IsActive())
174   Объявляет — TSharedPtr<FSlateAccessibleWidget> RemovedWidget = FSlateAccessibleWidgetCache::RemoveWidget(Widget);
175   Если (RemovedWidget.IsValid())
177     Вызывает RaiseEvent(FAccessibleEventArgs(RemovedWidget.ToSharedRef(), EAccessibleEvent::WidgetRemoved))
179     Вызывает ensureMsgf(!Widget->GetParentWidget().IsValid(), TEXT("A widget was unexpectedly deleted before detaching from its parent."))
```

<a id="sym-1568103"></a>

## FSlateAccessibleMessageHandler::HandleAccessibleWidgetFocusChangeEvent

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateAccessibleMessageHandler.cpp, строка 184 · function

```
void FSlateAccessibleMessageHandler::HandleAccessibleWidgetFocusChangeEvent(const TSharedRef<IAccessibleWidget> & Widget,bool bIsWidgetGainingFocus,FAccessibleUserIndex UserIndex)
```

AST · строки 184–215

```
187 Вызывает check(GetAccessibleUserRegistry().IsUserRegistered(UserIndex))
188 Если (bIsWidgetGainingFocus)
190   Объявляет — TSharedPtr<FGenericAccessibleUser> AccessibleUser = GetAccessibleUserRegistry().GetUser(UserIndex);
195   Если (!Widget->SupportsFocus() && Widget->SupportsAccessibleFocus())
197     Объявляет — TSharedPtr<IAccessibleWidget> CurrentAccessibilityFocusedWidget = AccessibleUser->GetFocusedAccessibleWidget();
198     Если (CurrentAccessibilityFocusedWidget && (Widget != CurrentAccessibilityFocusedWidget))
201       Вызывает HandleAccessibleWidgetFocusChangeEvent(CurrentAccessibilityFocusedWidget.ToSharedRef(), false, UserIndex)
205   Вызывает AccessibleUser->SetFocusedAccessibleWidget(Widget)
208 Иначе
208   Если (!Widget->SupportsFocus())
213     Вызывает RaiseEvent(FAccessibleEventArgs(Widget, EAccessibleEvent::FocusChange, true, false, UserIndex))
```

<a id="sym-1568104"></a>

## FSlateAccessibleMessageHandler::OnWidgetEventRaised

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateAccessibleMessageHandler.cpp, строка 217 · function

```
void FSlateAccessibleMessageHandler::OnWidgetEventRaised(const FSlateWidgetAccessibleEventArgs & Args)
```

AST · строки 217–246

```
220 Если (IsActive() && GetAccessibleUserRegistry().IsUserRegistered(Args.SlateUserIndex))
222   Вызывает SCOPE_CYCLE_COUNTER(STAT_AccessibilitySlateEventRaised)
224   Если (Args.Widget->IsAccessible())
226     Объявляет — TSharedRef<FSlateAccessibleWidget> AccessibleWidget = FSlateAccessibleWidgetCache::GetAccessibleWidget(Args.Widget);
232     Если (Args.Event == EAccessibleEvent::FocusChange)
236       Вызывает ensure(Args.OldValue.GetValue<bool>() != Args.NewValue.GetValue<bool>())
238       Если (Args.NewValue.GetValue<bool>())
240         Вызывает HandleAccessibleWidgetFocusChangeEvent(AccessibleWidget, true, Args.SlateUserIndex)
243     Вызывает RaiseEvent(FAccessibleEventArgs(AccessibleWidget, Args.Event, Args.OldValue, Args.NewValue, Args.SlateUserIndex))
```

<a id="sym-1568105"></a>

## FSlateAccessibleMessageHandler::Tick

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateAccessibleMessageHandler.cpp, строка 255 · function

```
void FSlateAccessibleMessageHandler::Tick()
```

AST · строки 255–319

```
257 Если (IsActive())
259   Вызывает SCOPE_CYCLE_COUNTER(STAT_AccessibilitySlateTick)
260   Если (bDirty && ToProcess.Num() == 0)
262     Записывает в bDirty значение false
264     Объявляет — TArray<TSharedRef<SWindow>> SlateWindows = FSlateApplicationBase::Get().GetTopLevelWindows();
265     Цикл с условием — while (SlateWindows.Num() > 0)
267       Объявляет — const TSharedRef<SWindow> CurrentWindow = SlateWindows.Pop(EAllowShrinking::No);
268       Вызывает ToProcess.Emplace(CurrentWindow, FSlateAccessibleWidgetCache::GetAccessibleWidget(CurrentWindow))
269       Вызывает SlateWindows.Append(CurrentWindow->GetChildWindows())
273   Если (ToProcess.Num() > 0)
275     Цикл — for (int32 Counter = 0; ToProcess.Num() > 0 && Counter < GAccessibleWidgetsProcessedPerTick; ++Counter)
277       Объявляет — FWidgetAndParent WidgetAndParent = ToProcess.Pop(EAllowShrinking::No);
278       Если (WidgetAndParent.Widget.IsValid())
280         Объявляет — TSharedPtr<SWidget> SharedWidget = WidgetAndParent.Widget.Pin();
281         Если (SharedWidget->CanChildrenBeAccessible())
283           Объявляет — FChildren* SharedChildren = SharedWidget->GetChildren();
284           Цикл — for (int32 i = 0; i < SharedChildren->Num(); ++i)
286             Объявляет — TSharedRef<SWidget> Child = SharedChildren->GetChildAt(i);
287             Если (Child->GetAccessibleBehavior() != EAccessibleBehavior::NotAccessible)
289               Объявляет — TSharedRef<FSlateAccessibleWidget> AccessibleChild = FSlateAccessibleWidgetCache::GetAccessibleWidget(Child);
290               Записывает в AccessibleChild->SiblingIndex значение WidgetAndParent.Parent->ChildrenBuffer.Num()
291               Вызывает AccessibleChild->UpdateParent(WidgetAndParent.Parent)
295               Вызывает WidgetAndParent.Parent->ChildrenBuffer.Add(AccessibleChild)
296               Вызывает ToProcess.Emplace(Child, AccessibleChild)
298             Иначе
301               Вызывает ToProcess.Emplace(Child, WidgetAndParent.Parent)
309     Если (ToProcess.Num() == 0)
311       Цикл — for (auto WidgetIterator = FSlateAccessibleWidgetCache::GetAllWidgets(); WidgetIterator; ++WidgetIterator)
313         Объявляет — TSharedRef<FSlateAccessibleWidget> AccessibleWidget = WidgetIterator.Value();
314         Записывает в AccessibleWidget->Children значение MoveTemp(AccessibleWidget->ChildrenBuffer)
```

<a id="sym-1568106"></a>

## FSlateAccessibleMessageHandler::MakeAccessibleAnnouncement

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateAccessibleMessageHandler.cpp, строка 321 · function

```
void FSlateAccessibleMessageHandler::MakeAccessibleAnnouncement(const FString & AnnouncementString)
```

AST · строки 321–333

```
323 Если (IsActive())
327   Объявляет — TSharedPtr<SWidget> ActiveTopLevelWindow = FSlateApplicationBase::Get().GetActiveTopLevelWindow();
328   Если (ActiveTopLevelWindow.IsValid())
330     Вызывает RaiseEvent(FAccessibleEventArgs(FSlateAccessibleWidgetCache::GetAccessibleWidget(ActiveTopLevelWindow.ToSharedRef()), EAccessibleEvent::Notification, FString(), AnnouncementString))
```

<a id="sym-1568107"></a>

## FSlateAccessibleWidgetCache::ClearAll

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateAccessibleWidgetCache.cpp, строка 14 · function

```
void FSlateAccessibleWidgetCache::ClearAll()
```

AST · строки 14–18

```
16 Вызывает AccessibleWidgetMap.Empty()
17 Вызывает AccessibleIdMap.Empty()
```

<a id="sym-1568108"></a>

## FSlateAccessibleWidgetCache::RemoveWidget

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateAccessibleWidgetCache.cpp, строка 20 · function

```
TSharedPtr<FSlateAccessibleWidget> FSlateAccessibleWidgetCache::RemoveWidget(SWidget * Widget)
```

AST · строки 20–31

```
22 Объявляет — TSharedRef<FSlateAccessibleWidget>* AccessibleWidgetPtr = AccessibleWidgetMap.Find(Widget);
23 Если (AccessibleWidgetPtr)
25   Объявляет — TSharedRef<FSlateAccessibleWidget> AccessibleWidget = *AccessibleWidgetPtr;
26   Вызывает AccessibleWidgetMap.Remove(Widget)
27   Вызывает AccessibleIdMap.Remove(AccessibleWidget->GetId())
28   Возвращает AccessibleWidget
30 Возвращает nullptr
```

<a id="sym-1568109"></a>

## FSlateAccessibleWidgetCache::GetAccessibleWidgetChecked

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateAccessibleWidgetCache.cpp, строка 33 · function

```
TSharedPtr<FSlateAccessibleWidget> FSlateAccessibleWidgetCache::GetAccessibleWidgetChecked(const TSharedPtr<SWidget> & Widget)
```

AST · строки 33–41

```
35 Если (!Widget.IsValid() || !Widget->IsAccessible())
37   Возвращает nullptr
40 Возвращает GetAccessibleWidget(Widget.ToSharedRef())
```

<a id="sym-1568110"></a>

## FSlateAccessibleWidgetCache::GetAccessibleWidget

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateAccessibleWidgetCache.cpp, строка 43 · function

```
TSharedRef<FSlateAccessibleWidget> FSlateAccessibleWidgetCache::GetAccessibleWidget(const TSharedRef<SWidget> & Widget)
```

AST · строки 43–56

```
45 Объявляет — TSharedRef<FSlateAccessibleWidget>* AccessibleWidget = AccessibleWidgetMap.Find(&Widget.Get());
46 Если (AccessibleWidget)
48   Возвращает *AccessibleWidget
50 Иначе
52   Объявляет — TSharedRef<FSlateAccessibleWidget> NewWidget = AccessibleWidgetMap.Add(&Widget.Get(), Widget->CreateAccessibleWidget());
53   Вызывает AccessibleIdMap.Add(NewWidget->GetId(), NewWidget)
54   Возвращает NewWidget
```

<a id="sym-1568111"></a>

## FSlateAccessibleWidgetCache::GetAccessibleWidgetFromId

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateAccessibleWidgetCache.cpp, строка 58 · function

```
TSharedPtr<FSlateAccessibleWidget> FSlateAccessibleWidgetCache::GetAccessibleWidgetFromId(AccessibleWidgetId Id)
```

AST · строки 58–66

```
60 Объявляет — TSharedRef<FSlateAccessibleWidget>* AccessibleWidget = AccessibleIdMap.Find(Id);
61 Если (AccessibleWidget)
63   Возвращает *AccessibleWidget
65 Возвращает nullptr
```

<a id="sym-1568112"></a>

## FSlateAccessibleWidgetCache::GetAllWidgets

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateAccessibleWidgetCache.cpp, строка 68 · function

```
TMap<SWidget *,TSharedRef<FSlateAccessibleWidget>>::TConstIterator FSlateAccessibleWidgetCache::GetAllWidgets()
```

Возвращает результат AccessibleWidgetMap.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает AccessibleWidgetMap.CreateConstIterator()
```

<a id="sym-1568113"></a>

## FSlateAccessibleWidgetCache::DumpAccessibilityStats

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateAccessibleWidgetCache.cpp, строка 74 · function

```
void FSlateAccessibleWidgetCache::DumpAccessibilityStats()
```

AST · строки 74–88

```
76 Объявляет — const int32 NumWidgets = AccessibleWidgetMap.Num();
77 Объявляет — const int32 NumIds = AccessibleIdMap.Num();
78 Объявляет — const uint32 SizeOfWidget = sizeof(FSlateAccessibleWidget);
79 Объявляет — const uint32 SizeOfWidgetMap = AccessibleWidgetMap.GetAllocatedSize();
80 Объявляет — const uint32 SizeOfIdMap = AccessibleIdMap.GetAllocatedSize();
81 Объявляет — const uint32 CacheSize = NumWidgets * SizeOfWidget + SizeOfWidgetMap + SizeOfIdMap;
83 Вызывает UE_LOGF(LogAccessibility, Log, "Dumping Slate accessibility stats:")
84 Вызывает UE_LOGF(LogAccessibility, Log, "Number of cached widgets and Ids: %i, %i", NumWidgets, NumIds)
85 Вызывает UE_LOGF(LogAccessibility, Log, "Size of FSlateAccessibleWidget: %u", SizeOfWidget)
86 Вызывает UE_LOGF(LogAccessibility, Log, "Size of id map: %u", SizeOfIdMap)
87 Вызывает UE_LOGF(LogAccessibility, Log, "Approximate memory stored in cache: %u kb", CacheSize / 1000)
```

<a id="sym-1568114"></a>

## FSlateAccessibleWidget::FSlateAccessibleWidget

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 19 · function

```
FSlateAccessibleWidget::FSlateAccessibleWidget(TWeakPtr<SWidget> InWidget,EAccessibleWidgetType InWidgetType)
```

AST · строки 19–34

```
20 Инициализирует — : Widget(InWidget) , WidgetType(InWidgetType) , SiblingIndex(INDEX_NONE)
24 Объявляет — static AccessibleWidgetId RuntimeIdCounter = 0;
25 Если (RuntimeIdCounter == TNumericLimits<AccessibleWidgetId>::Max())
27   Записывает в RuntimeIdCounter значение TNumericLimits<AccessibleWidgetId>::Min()
29 Если (RuntimeIdCounter == InvalidAccessibleWidgetId)
31   Операция — ++RuntimeIdCounter
33 Записывает в Id значение RuntimeIdCounter++
```

<a id="sym-1568115"></a>

## FSlateAccessibleWidget::~FSlateAccessibleWidget

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 36 · function

```
FSlateAccessibleWidget::~FSlateAccessibleWidget()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-1568116"></a>

## FSlateAccessibleWidget::GetId

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 40 · function

```
AccessibleWidgetId FSlateAccessibleWidget::GetId() const
```

AST · строки 40–43

```
42 Возвращает Id
```

<a id="sym-1568117"></a>

## FSlateAccessibleWidget::IsValid

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 45 · function

```
bool FSlateAccessibleWidget::IsValid() const
```

Возвращает результат Widget.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает Widget.IsValid()
```

<a id="sym-1568118"></a>

## FSlateAccessibleWidget::GetSlateWindow

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 50 · function

```
TSharedPtr<SWindow> FSlateAccessibleWidget::GetSlateWindow() const
```

AST · строки 50–65

```
52 Если (Widget.IsValid())
54   Объявляет — TSharedPtr<SWidget> WindowWidget = Widget.Pin();
55   Цикл с условием — while (WindowWidget.IsValid())
57     Если (WindowWidget->Advanced_IsWindow())
59       Возвращает StaticCastSharedPtr<SWindow>(WindowWidget)
61     Записывает в WindowWidget значение WindowWidget->GetParentWidget()
64 Возвращает nullptr
```

<a id="sym-1568119"></a>

## FSlateAccessibleWidget::GetWindow

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 67 · function

```
TSharedPtr<IAccessibleWidget> FSlateAccessibleWidget::GetWindow() const
```

AST · строки 67–70

```
69 Возвращает FSlateAccessibleWidgetCache::GetAccessibleWidgetChecked(GetSlateWindow())
```

<a id="sym-1568120"></a>

## FSlateAccessibleWidget::GetBounds

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 72 · function

```
FBox2D FSlateAccessibleWidget::GetBounds() const
```

AST · строки 72–83

```
74 Если (Widget.IsValid())
76   Объявляет — const FGeometry& Geometry = Widget.Pin()->GetCachedGeometry();
77   Объявляет — const FVector2f Min = Geometry.GetAbsolutePosition();
78   Объявляет — const FVector2f Max = Min + Geometry.GetAbsoluteSize();
80   Возвращает FBox2D(FVector2d(Min), FVector2d(Max))
82 Возвращает FBox2D()
```

<a id="sym-1568121"></a>

## FSlateAccessibleWidget::GetClassName

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 85 · function

```
FString FSlateAccessibleWidget::GetClassName() const
```

AST · строки 85–93

```
87 Если (Widget.IsValid())
90   Возвращает Widget.Pin()->GetTypeAsString()
92 Возвращает FString()
```

<a id="sym-1568122"></a>

## FSlateAccessibleWidget::GetWidgetName

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 95 · function

```
FString FSlateAccessibleWidget::GetWidgetName() const
```

AST · строки 95–119

```
97 Если (Widget.IsValid())
99   Объявляет — TSharedPtr<SWidget> SharedWidget = Widget.Pin();
100   Объявляет — FText AccessibleText = SharedWidget->GetAccessibleText();
101   Если (AccessibleText.IsEmpty())
103     Объявляет — TSharedPtr<FTagMetaData> Tag = SharedWidget->GetMetaData<FTagMetaData>();
104     Если (Tag.IsValid())
106       Возвращает Tag->Tag.ToString()
108     Иначе
110       Возвращает GetClassName()
113   Иначе
115     Возвращает AccessibleText.ToString()
118 Возвращает FString()
```

<a id="sym-1568123"></a>

## FSlateAccessibleWidget::GetHelpText

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 121 · function

```
FString FSlateAccessibleWidget::GetHelpText() const
```

AST · строки 121–137

```
123 Если (Widget.IsValid())
125   Объявляет — TSharedPtr<SWidget> SharedWidget = Widget.Pin();
127   Если (SharedWidget->GetAccessibleBehavior() != EAccessibleBehavior::ToolTip)
129     Объявляет — TSharedPtr<IToolTip> ToolTip = SharedWidget->GetToolTip();
130     Если (ToolTip.IsValid())
132       Возвращает ToolTip->GetContentWidget()->GetAccessibleText().ToString()
136 Возвращает FString()
```

<a id="sym-1568124"></a>

## FSlateAccessibleWidget::IsEnabled

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 139 · function

```
bool FSlateAccessibleWidget::IsEnabled() const
```

AST · строки 139–146

```
141 Если (Widget.IsValid())
143   Возвращает Widget.Pin()->IsEnabled()
145 Возвращает false
```

<a id="sym-1568125"></a>

## FSlateAccessibleWidget::IsHidden

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 148 · function

```
bool FSlateAccessibleWidget::IsHidden() const
```

AST · строки 148–155

```
150 Если (Widget.IsValid())
152   Возвращает !Widget.Pin()->GetVisibility().IsVisible()
154 Возвращает true
```

<a id="sym-1568126"></a>

## FSlateAccessibleWidget::SupportsFocus

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 157 · function

```
bool FSlateAccessibleWidget::SupportsFocus() const
```

AST · строки 157–164

```
159 Если (Widget.IsValid())
161   Возвращает Widget.Pin()->SupportsKeyboardFocus()
163 Возвращает false
```

<a id="sym-1568127"></a>

## FSlateAccessibleWidget::SupportsAccessibleFocus

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 166 · function

```
bool FSlateAccessibleWidget::SupportsAccessibleFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 166–172

```
171 Возвращает true
```

<a id="sym-1568128"></a>

## FSlateAccessibleWidget::CanCurrentlyAcceptAccessibleFocus

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 174 · function

```
bool FSlateAccessibleWidget::CanCurrentlyAcceptAccessibleFocus() const
```

AST · строки 174–177

```
176 Возвращает IsEnabled() && !IsHidden()
```

<a id="sym-1568129"></a>

## FSlateAccessibleWidget::HasUserFocus

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 179 · function

```
bool FSlateAccessibleWidget::HasUserFocus(const FAccessibleUserIndex UserIndex) const
```

AST · строки 179–188

```
181 Объявляет — FGenericAccessibleUserRegistry& UserManager = FSlateApplicationBase::Get().GetAccessibleMessageHandler()->GetAccessibleUserRegistry();
182 Объявляет — TSharedPtr<FGenericAccessibleUser> User = UserManager.GetUser(UserIndex);
183 Если (User)
185   Возвращает (User->GetFocusedAccessibleWidget()) == AsShared()
187 Возвращает false
```

<a id="sym-1568130"></a>

## FSlateAccessibleWidget::SetUserFocus

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 190 · function

```
bool FSlateAccessibleWidget::SetUserFocus(const FAccessibleUserIndex UserIndex)
```

AST · строки 190–228

```
193 Если (!CanCurrentlyAcceptAccessibleFocus())
195   Вызывает UE_LOGF(LogAccessibility, Warning, "Accessible widget %ls cannot currently be focused. Focus not changed.", *ToString())
196   Возвращает false
198 Если (SupportsFocus())
200   Объявляет — TSharedPtr<SWindow> WidgetWindow = GetSlateWindow();
201   Если (WidgetWindow.IsValid())
203     Объявляет — TArray<TSharedRef<SWindow>> WindowArray;
204     Вызывает WindowArray.Add(WidgetWindow.ToSharedRef())
205     Объявляет — FWidgetPath WidgetPath;
206     Если (FSlateWindowHelper::FindPathToWidget(WindowArray, Widget.Pin().ToSharedRef(), WidgetPath))
208       Объявляет — FSlateApplicationBase& SlateApp = FSlateApplicationBase::Get();
210       Если (!SlateApp.SetUserFocus(UserIndex, WidgetPath, EFocusCause::SetDirectly))
214         Вызывает SlateApp.GetAccessibleMessageHandler()->OnWidgetEventRaised(FSlateAccessibleMessageHandler::FSlateWidgetAccessibleEventArgs(Widget.Pin().ToSharedRef(), EAccessibleEvent::FocusChange, false, true, UserIndex))
216       Возвращает true
221 Иначе
221   Если (SupportsAccessibleFocus())
224     Вызывает FSlateApplicationBase::Get().GetAccessibleMessageHandler()->OnWidgetEventRaised(FSlateAccessibleMessageHandler::FSlateWidgetAccessibleEventArgs(Widget.Pin().ToSharedRef(), EAccessibleEvent::FocusChange, false, true, UserIndex))
225     Возвращает true
227 Возвращает false
```

<a id="sym-1568131"></a>

## FSlateAccessibleWidget::UpdateParent

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 230 · function

```
void FSlateAccessibleWidget::UpdateParent(TSharedPtr<IAccessibleWidget> NewParent)
```

AST · строки 230–240

```
232 Если (Parent != NewParent)
234   Вызывает FSlateApplicationBase::Get().GetAccessibleMessageHandler()->RaiseEvent( FAccessibleEventArgs(AsShared(), EAccessibleEvent::ParentChanged, Parent.IsValid() ? Parent.Pin()->GetId() : IAccessibleWidget::InvalidAccessibleWidgetId, NewParent.IsValid() ? NewParent->GetId() : IAccessibleWidget::InvalidAccessibleWidgetId))
238   Записывает в Parent значение StaticCastSharedPtr<FSlateAccessibleWidget>(NewParent)
```

<a id="sym-1568132"></a>

## FSlateAccessibleWidget::GetParent

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 242 · function

```
TSharedPtr<IAccessibleWidget> FSlateAccessibleWidget::GetParent()
```

Возвращает результат Parent.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает Parent.Pin()
```

<a id="sym-1568133"></a>

## FSlateAccessibleWidget::GetNextSibling

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 247 · function

```
TSharedPtr<IAccessibleWidget> FSlateAccessibleWidget::GetNextSibling()
```

AST · строки 247–258

```
249 Если (Parent.IsValid())
251   Объявляет — TSharedPtr<FSlateAccessibleWidget> SharedParent = Parent.Pin();
252   Если (SiblingIndex >= 0 && SiblingIndex < SharedParent->Children.Num() - 1)
254     Возвращает SharedParent->Children[SiblingIndex + 1].Pin()
257 Возвращает nullptr
```

<a id="sym-1568134"></a>

## FSlateAccessibleWidget::GetPreviousSibling

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 260 · function

```
TSharedPtr<IAccessibleWidget> FSlateAccessibleWidget::GetPreviousSibling()
```

AST · строки 260–271

```
262 Если (Parent.IsValid())
264   Объявляет — TSharedPtr<FSlateAccessibleWidget> SharedParent = Parent.Pin();
265   Если (SiblingIndex >= 1 && SiblingIndex < SharedParent->Children.Num())
267     Возвращает SharedParent->Children[SiblingIndex - 1].Pin()
270 Возвращает nullptr
```

<a id="sym-1568135"></a>

## FSlateAccessibleWidget::GetNextWidgetInHierarchy

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 273 · function

```
TSharedPtr<IAccessibleWidget> FSlateAccessibleWidget::GetNextWidgetInHierarchy()
```

AST · строки 273–302

```
278 Если (GetNumberOfChildren() > 0)
280   Возвращает GetChildAt(0)
282 Иначе
282   Если (TSharedPtr<IAccessibleWidget> NextSibling = GetNextSibling())
284     Возвращает NextSibling
286   Иначе
286     Если (TSharedPtr<IAccessibleWidget> CurrentAncestor = GetParent())
288       Объявляет — TSharedPtr<IAccessibleWidget> FoundAncestorSibling;
289       Цикл с условием — while (CurrentAncestor)
291         Записывает в FoundAncestorSibling значение CurrentAncestor->GetNextSibling()
292         Если (FoundAncestorSibling)
294           Возвращает FoundAncestorSibling
297         Записывает в CurrentAncestor значение CurrentAncestor->GetParent()
301 Возвращает nullptr
```

<a id="sym-1568136"></a>

## FSlateAccessibleWidget::GetPreviousWidgetInHierarchy

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 304 · function

```
TSharedPtr<IAccessibleWidget> FSlateAccessibleWidget::GetPreviousWidgetInHierarchy()
```

AST · строки 304–334

```
310 Если (TSharedPtr<IAccessibleWidget> PreviousSibling = GetPreviousSibling())
312   Объявляет — TSharedPtr<IAccessibleWidget> ReturnWidget = PreviousSibling;
313   Цикл с условием — while (ReturnWidget)
315     Объявляет — int32 ReturnWidgetChildrenCount = ReturnWidget->GetNumberOfChildren();
316     Если (ReturnWidgetChildrenCount > 0)
319       Записывает в ReturnWidget значение ReturnWidget->GetChildAt(ReturnWidgetChildrenCount - 1)
321     Иначе
324       Возвращает ReturnWidget
328 Иначе
331   Возвращает GetParent()
333 Возвращает nullptr
```

<a id="sym-1568137"></a>

## FSlateAccessibleWidget::GetChildAt

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 336 · function

```
TSharedPtr<IAccessibleWidget> FSlateAccessibleWidget::GetChildAt(int32 Index)
```

AST · строки 336–344

```
338 Вызывает check(Index >= 0 && Index < Children.Num())
339 Если (Widget.IsValid())
341   Возвращает Children[Index].Pin()
343 Возвращает nullptr
```

<a id="sym-1568138"></a>

## FSlateAccessibleWidget::GetNumberOfChildren

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 346 · function

```
int32 FSlateAccessibleWidget::GetNumberOfChildren()
```

AST · строки 346–353

```
348 Если (Widget.IsValid())
350   Возвращает Children.Num()
352 Возвращает 0
```

<a id="sym-1568139"></a>

## FSlateAccessibleWindow::GetNativeWindow

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 356 · function

```
TSharedPtr<FGenericWindow> FSlateAccessibleWindow::GetNativeWindow() const
```

AST · строки 356–363

```
358 Если (Widget.IsValid())
360   Возвращает StaticCastSharedPtr<SWindow>(Widget.Pin())->GetNativeWindow()
362 Возвращает nullptr
```

<a id="sym-1568140"></a>

## FSlateAccessibleWindow::GetChildAtPosition

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 365 · function

```
TSharedPtr<IAccessibleWidget> FSlateAccessibleWindow::GetChildAtPosition(int32 X,int32 Y)
```

AST · строки 365–424

```
367 Объявляет — TSharedPtr<IAccessibleWidget> HitWidget;
368 Если (Widget.IsValid())
370   Объявляет — static const bool UseHitTestGrid = false;
372   Вызывает SCOPE_CYCLE_COUNTER(STAT_AccessibilitySlateGetChildAtPosition)
373   Если (UseHitTestGrid)
375     Объявляет — TSharedPtr<SWindow> SlateWindow = StaticCastSharedPtr<SWindow>(Widget.Pin());
376     Объявляет — TArray<FWidgetAndPointer> Hits = SlateWindow->GetHittestGrid().GetBubblePath(FVector2f((float)X, (float)Y), 0.0f, false, INDEX_NONE);
377     Объявляет — TSharedPtr<SWidget> LastAccessibleWidget = nullptr;
378     Цикл — for (int32 i = 0; i < Hits.Num(); ++i)
380       Если (Hits[i].Widget->GetAccessibleBehavior() != EAccessibleBehavior::NotAccessible)
382         Записывает в LastAccessibleWidget значение Hits[i].Widget
384       Если (!Hits[i].Widget->CanChildrenBeAccessible())
386         Выходит из ближайшего цикла или switch — break;
389     Если (LastAccessibleWidget.IsValid())
391       Записывает в HitWidget значение FSlateAccessibleWidgetCache::GetAccessibleWidget(LastAccessibleWidget.ToSharedRef())
394   Иначе
396     Объявляет — TArray<TSharedPtr<IAccessibleWidget>> ToProcess;
397     Вызывает ToProcess.Reserve(10)
398     Вызывает ToProcess.Add(AsShared())
400     Цикл с условием — while (ToProcess.Num() > 0)
402       Объявляет — const TSharedPtr<IAccessibleWidget> Current = ToProcess.Pop(EAllowShrinking::No);
405       Если (Current.IsValid() && !Current->IsHidden() && Current->GetBounds().IsInside(FVector2D((float)X, (float)Y)))
411         Вызывает ToProcess.Reset()
412         Записывает в HitWidget значение Current
413         Объявляет — const int32 NumChildren = Current->GetNumberOfChildren();
414         Цикл — for (int32 i = 0; i < NumChildren; ++i)
416           Вызывает ToProcess.Add(Current->GetChildAt(i))
423 Возвращает HitWidget
```

<a id="sym-1568141"></a>

## FSlateAccessibleWindow::GetUserFocusedWidget

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 426 · function

```
TSharedPtr<IAccessibleWidget> FSlateAccessibleWindow::GetUserFocusedWidget(const FAccessibleUserIndex UserIndex) const
```

AST · строки 426–430

```
428 Объявляет — TSharedPtr<FGenericAccessibleUser> User = FSlateApplicationBase::Get().GetAccessibleMessageHandler()->GetAccessibleUserRegistry().GetUser(UserIndex);
429 Возвращает User ? User->GetFocusedAccessibleWidget() : nullptr
```

<a id="sym-1568142"></a>

## FSlateAccessibleWindow::GetWidgetName

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 432 · function

```
FString FSlateAccessibleWindow::GetWidgetName() const
```

AST · строки 432–442

```
434 Если (Widget.IsValid())
436   Возвращает StaticCastSharedPtr<SWindow>(Widget.Pin())->GetTitle().ToString()
438 Иначе
440   Возвращает FSlateAccessibleWidget::GetWidgetName()
```

<a id="sym-1568143"></a>

## FSlateAccessibleWindow::Close

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 444 · function

```
void FSlateAccessibleWindow::Close()
```

AST · строки 444–450

```
446 Если (Widget.IsValid())
448   Вызывает StaticCastSharedPtr<SWindow>(Widget.Pin())->RequestDestroyWindow()
```

<a id="sym-1568144"></a>

## FSlateAccessibleWindow::SupportsDisplayState

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 452 · function

```
bool FSlateAccessibleWindow::SupportsDisplayState(EWindowDisplayState State) const
```

AST · строки 452–467

```
454 Если (Widget.IsValid())
456   Выбор ветви — switch (State)
458     Ветка IAccessibleWindow::EWindowDisplayState::Normal
459       Возвращает true
460     Ветка IAccessibleWindow::EWindowDisplayState::Minimize
461       Возвращает StaticCastSharedPtr<SWindow>(Widget.Pin())->HasMinimizeBox()
462     Ветка IAccessibleWindow::EWindowDisplayState::Maximize
463       Возвращает StaticCastSharedPtr<SWindow>(Widget.Pin())->HasMaximizeBox()
466 Возвращает false
```

<a id="sym-1568145"></a>

## FSlateAccessibleWindow::GetDisplayState

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 469 · function

```
IAccessibleWindow::EWindowDisplayState FSlateAccessibleWindow::GetDisplayState() const
```

AST · строки 469–488

```
471 Если (Widget.IsValid())
473   Объявляет — TSharedPtr<SWindow> Window = StaticCastSharedPtr<SWindow>(Widget.Pin());
474   Если (Window->IsWindowMaximized())
476     Возвращает IAccessibleWindow::EWindowDisplayState::Maximize
478   Иначе
478     Если (Window->IsWindowMinimized())
480       Возвращает IAccessibleWindow::EWindowDisplayState::Minimize
482     Иначе
484       Возвращает IAccessibleWindow::EWindowDisplayState::Normal
487 Возвращает IAccessibleWindow::EWindowDisplayState::Normal
```

<a id="sym-1568146"></a>

## FSlateAccessibleWindow::SetDisplayState

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 490 · function

```
void FSlateAccessibleWindow::SetDisplayState(EWindowDisplayState State)
```

AST · строки 490–507

```
492 Если (Widget.IsValid() && GetDisplayState() != State)
494   Выбор ветви — switch (State)
496     Ветка IAccessibleWindow::EWindowDisplayState::Normal
497       Вызывает StaticCastSharedPtr<SWindow>(Widget.Pin())->Restore()
498       Выходит из ближайшего цикла или switch — break;
499     Ветка IAccessibleWindow::EWindowDisplayState::Minimize
500       Вызывает StaticCastSharedPtr<SWindow>(Widget.Pin())->Minimize()
501       Выходит из ближайшего цикла или switch — break;
502     Ветка IAccessibleWindow::EWindowDisplayState::Maximize
503       Вызывает StaticCastSharedPtr<SWindow>(Widget.Pin())->Maximize()
504       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1568147"></a>

## FSlateAccessibleWindow::IsModal

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 509 · function

```
bool FSlateAccessibleWindow::IsModal() const
```

AST · строки 509–516

```
511 Если (Widget.IsValid())
513   Возвращает StaticCastSharedPtr<SWindow>(Widget.Pin())->IsModalWindow()
515 Возвращает false
```

<a id="sym-1568148"></a>

## FSlateAccessibleImage::GetHelpText

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateCoreAccessibleWidgets.cpp, строка 521 · function

```
FString FSlateAccessibleImage::GetHelpText() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 521–525

```
524 Возвращает FString()
```

<a id="sym-1568149"></a>

## FSlateWidgetTracker::Get

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateWidgetTracker.cpp, строка 15 · function

```
FSlateWidgetTracker & FSlateWidgetTracker::Get()
```

Границы Ctags · строки 15–19

```
17 Объявляет — static FSlateWidgetTracker Singleton;
18 Возвращает Singleton
```

<a id="sym-1568150"></a>

## FSlateWidgetTracker::IsEnabled

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateWidgetTracker.cpp, строка 21 · function

```
bool FSlateWidgetTracker::IsEnabled() const
```

AST · строки 21–24

```
23 Возвращает CVarEnableSlateWidgetTracker->GetInt() == 1
```

<a id="sym-1568151"></a>

## FSlateWidgetTracker::AddTrackedWidget

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateWidgetTracker.cpp, строка 26 · function

```
void FSlateWidgetTracker::AddTrackedWidget(const SWidget * WidgetToTrack,const TArray<FName> & Tags)
```

AST · строки 26–35

```
28 Если (IsEnabled() && WidgetToTrack != nullptr)
30   Перебор — for (const FName& Tag : Tags)
32     Вызывает AddTrackedWidget(WidgetToTrack, Tag)
```

<a id="sym-1568152"></a>

## FSlateWidgetTracker::AddTrackedWidget

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateWidgetTracker.cpp, строка 37 · function

```
void FSlateWidgetTracker::AddTrackedWidget(const SWidget * WidgetToTrack,FName Tag)
```

AST · строки 37–47

```
39 Если (IsEnabled() && WidgetToTrack != nullptr)
41   Вызывает TrackedWidgets.FindOrAdd(Tag).Add(WidgetToTrack)
42   Если (FTrackedWidgetsChangedEvent* TrackedWidgetsChangedEvent = TrackedWidgetsChangedEvents.Find(Tag))
44     Вызывает TrackedWidgetsChangedEvent->Broadcast(WidgetToTrack, Tag, ETrackedSlateWidgetOperations::AddedTrackedWidget)
```

<a id="sym-1568153"></a>

## FSlateWidgetTracker::RemoveTrackedWidget

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateWidgetTracker.cpp, строка 49 · function

```
void FSlateWidgetTracker::RemoveTrackedWidget(const SWidget * WidgetToStopTracking)
```

AST · строки 49–73

```
51 Если (IsEnabled() && WidgetToStopTracking != nullptr)
53   Объявляет — TArray<FName, FConcurrentLinearArrayAllocator> AllTags;
54   Вызывает TrackedWidgets.GenerateKeyArray(AllTags)
55   Перебор — for (const FName& Tag : AllTags)
57     Если (TArray<const SWidget*>* TrackedWidgetsOfTag = TrackedWidgets.Find(Tag))
59       Вызывает TrackedWidgetsOfTag->Remove(WidgetToStopTracking)
61       Если (TrackedWidgetsOfTag->Num() == 0)
63         Вызывает TrackedWidgets.Remove(Tag)
66       Если (FTrackedWidgetsChangedEvent* TrackedWidgetsChangedEvent = TrackedWidgetsChangedEvents.Find(Tag))
68         Вызывает TrackedWidgetsChangedEvent->Broadcast(WidgetToStopTracking, Tag, ETrackedSlateWidgetOperations::RemovedTrackedWidget)
```

<a id="sym-1568154"></a>

## FSlateWidgetTracker::OnTrackedWidgetsChanged

Source/Runtime/SlateCore/Private/Widgets/Accessibility/SlateWidgetTracker.cpp, строка 75 · function

```
FTrackedWidgetsChangedEvent & FSlateWidgetTracker::OnTrackedWidgetsChanged(const FName & Tag)
```

Возвращает результат TrackedWidgetsChangedEvents.FindOrAdd с аргументами Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 75–78

```
77 Возвращает TrackedWidgetsChangedEvents.FindOrAdd(Tag)
```

<a id="sym-1568155"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/SlateCore/Private/Widgets/Images/SImage.cpp, строка 11 · function

```
SLATE_IMPLEMENT_WIDGET(SImage)
```

Границы Ctags · строки 11–17

```
14 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "Image", ImageAttribute, EInvalidateWidgetReason::Layout)
15 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "ColorAndOpacity", ColorAndOpacityAttribute, EInvalidateWidgetReason::Paint)
16 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "DesiredSizeOverride", DesiredSizeOverrideAttribute, EInvalidateWidgetReason::Layout)
```

<a id="sym-1568156"></a>

## SImage::SImage

Source/Runtime/SlateCore/Private/Widgets/Images/SImage.cpp, строка 19 · function

```
SImage::SImage()
```

AST · строки 19–26

```
20 Инициализирует — : ImageAttribute(*this) , ColorAndOpacityAttribute(*this) , DesiredSizeOverrideAttribute(*this)
24 Вызывает SetCanTick(false)
25 Записывает в bCanSupportFocus значение false
```

<a id="sym-1568157"></a>

## SImage::~SImage

Source/Runtime/SlateCore/Private/Widgets/Images/SImage.cpp, строка 28 · prototype

```
SImage::~SImage()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1568158"></a>

## SImage::Construct

Source/Runtime/SlateCore/Private/Widgets/Images/SImage.cpp, строка 30 · function

```
void SImage::Construct(const FArguments & InArgs)
```

AST · строки 30–42

```
32 Вызывает ImageAttribute.Assign(*this, InArgs._Image)
33 Вызывает ColorAndOpacityAttribute.Assign(*this, InArgs._ColorAndOpacity)
34 Записывает в bFlipForRightToLeftFlowDirection значение InArgs._FlipForRightToLeftFlowDirection
36 Вызывает DesiredSizeOverrideAttribute.Assign(*this, InArgs._DesiredSizeOverride)
38 Если (InArgs._OnMouseButtonDown.IsBound())
40   Вызывает SetOnMouseButtonDown(InArgs._OnMouseButtonDown)
```

<a id="sym-1568159"></a>

## SImage::OnPaint

Source/Runtime/SlateCore/Private/Widgets/Images/SImage.cpp, строка 44 · function

```
int32 SImage::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 44–71

```
46 Ветка препроцессора — #if UE_WITH_SLATE_CRASHREPORTER
47   Вызывает UE_SLATE_CRASH_REPORTER_CONTEXT_SCOPE(*this, "ImagePaint")
50 Объявляет — const FSlateBrush* ImageBrush = ImageAttribute.Get();
52 Если ((ImageBrush != nullptr) && (ImageBrush->DrawAs != ESlateBrushDrawType::NoDrawType))
54   Объявляет — const bool bIsEnabled = ShouldBeEnabled(bParentEnabled);
55   Объявляет — const ESlateDrawEffect DrawEffects = bIsEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
57   Объявляет — const FLinearColor FinalColorAndOpacity( InWidgetStyle.GetColorAndOpacityTint() * ColorAndOpacityAttribute.Get().GetColor(InWidgetStyle) * ImageBrush->GetTint( InWidgetStyle ) );
59   Если (bFlipForRightToLeftFlowDirection && GSlateFlowDirection == EFlowDirection::RightToLeft)
61     Объявляет — const FGeometry FlippedGeometry = AllottedGeometry.MakeChild(FSlateRenderTransform(FScale2D(-1, 1)));
62     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, FlippedGeometry.ToPaintGeometry(), ImageBrush, DrawEffects, FinalColorAndOpacity)
64   Иначе
66     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), ImageBrush, DrawEffects, FinalColorAndOpacity)
70 Возвращает LayerId
```

<a id="sym-1568160"></a>

## SImage::ComputeDesiredSize

Source/Runtime/SlateCore/Private/Widgets/Images/SImage.cpp, строка 73 · function

```
FVector2D SImage::ComputeDesiredSize(float) const
```

AST · строки 73–83

```
75 Объявляет — const FSlateBrush* ImageBrush = ImageAttribute.Get();
76 Если (ImageBrush != nullptr)
78   Объявляет — const TOptional<FVector2D>& CurrentSizeOverride = DesiredSizeOverrideAttribute.Get();
80   Возвращает CurrentSizeOverride.IsSet() ? CurrentSizeOverride.GetValue() : FVector2D(ImageBrush->ImageSize.X, ImageBrush->ImageSize.Y)
82 Возвращает FVector2D::ZeroVector
```

<a id="sym-1568161"></a>

## SImage::SetColorAndOpacity

Source/Runtime/SlateCore/Private/Widgets/Images/SImage.cpp, строка 85 · function

```
void SImage::SetColorAndOpacity(TAttribute<FSlateColor> InColorAndOpacity)
```

AST · строки 85–88

```
87 Вызывает ColorAndOpacityAttribute.Assign(*this, MoveTemp(InColorAndOpacity))
```

<a id="sym-1568162"></a>

## SImage::SetColorAndOpacity

Source/Runtime/SlateCore/Private/Widgets/Images/SImage.cpp, строка 90 · function

```
void SImage::SetColorAndOpacity(FLinearColor InColorAndOpacity)
```

Передаёт управление ColorAndOpacityAttribute.Set с аргументами *this, InColorAndOpacity. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает ColorAndOpacityAttribute.Set(*this, InColorAndOpacity)
```

<a id="sym-1568163"></a>

## SImage::SetImage

Source/Runtime/SlateCore/Private/Widgets/Images/SImage.cpp, строка 95 · function

```
void SImage::SetImage(TAttribute<const FSlateBrush * > InImage)
```

AST · строки 95–98

```
97 Вызывает ImageAttribute.Assign(*this, MoveTemp(InImage))
```

<a id="sym-1568164"></a>

## SImage::InvalidateImage

Source/Runtime/SlateCore/Private/Widgets/Images/SImage.cpp, строка 101 · function

```
void SImage::InvalidateImage()
```

Передаёт управление Invalidate с аргументами EInvalidateWidgetReason::Layout. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1568165"></a>

## SImage::SetDesiredSizeOverride

Source/Runtime/SlateCore/Private/Widgets/Images/SImage.cpp, строка 106 · function

```
void SImage::SetDesiredSizeOverride(TAttribute<TOptional<FVector2D>> InDesiredSizeOverride)
```

AST · строки 106–109

```
108 Вызывает DesiredSizeOverrideAttribute.Assign(*this, MoveTemp(InDesiredSizeOverride))
```

<a id="sym-1568166"></a>

## SImage::FlipForRightToLeftFlowDirection

Source/Runtime/SlateCore/Private/Widgets/Images/SImage.cpp, строка 111 · function

```
void SImage::FlipForRightToLeftFlowDirection(bool InbFlipForRightToLeftFlowDirection)
```

AST · строки 111–118

```
113 Если (InbFlipForRightToLeftFlowDirection != bFlipForRightToLeftFlowDirection)
115   Записывает в bFlipForRightToLeftFlowDirection значение InbFlipForRightToLeftFlowDirection
116   Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1568167"></a>

## SImage::CreateAccessibleWidget

Source/Runtime/SlateCore/Private/Widgets/Images/SImage.cpp, строка 121 · function

```
TSharedRef<FSlateAccessibleWidget> SImage::CreateAccessibleWidget()
```

AST · строки 121–124

```
123 Возвращает MakeShareable<FSlateAccessibleWidget>(new FSlateAccessibleImage(SharedThis(this)))
```

<a id="sym-1568168"></a>

## SLayeredImage::Construct

Source/Runtime/SlateCore/Private/Widgets/Images/SLayeredImage.cpp, строка 6 · function

```
void SLayeredImage::Construct(const FArguments & InArgs,const TArray<ImageLayer> & InLayers)
```

AST · строки 6–16

```
8 Вызывает SImage::Construct(InArgs)
10 Вызывает Layers.Reserve(InLayers.Num())
12 Перебор — for(const ImageLayer& Layer : InLayers)
14   Вызывает AddLayer(Layer.Get<0>(), Layer.Get<1>())
```

<a id="sym-1568169"></a>

## SLayeredImage::Construct

Source/Runtime/SlateCore/Private/Widgets/Images/SLayeredImage.cpp, строка 18 · function

```
void SLayeredImage::Construct(const SLayeredImage::FArguments & InArgs,TArray<ImageLayer> && InLayers)
```

AST · строки 18–28

```
20 Вызывает Layers.Reserve(InLayers.Num())
22 Перебор — for(ImageLayer& Layer : InLayers)
24   Объявляет — BrushAttributeType TmpBrush = BrushAttributeType{ AsShared(), MoveTemp(Layer.Get<0>()), nullptr };
25   Объявляет — ColorAttributeType TmpColor = ColorAttributeType{ AsShared(), MoveTemp(Layer.Get<1>()), FLinearColor::White };
26   Вызывает Layers.Emplace(MoveTemp(TmpBrush), MoveTemp(TmpColor))
```

<a id="sym-1568170"></a>

## SLayeredImage::Construct

Source/Runtime/SlateCore/Private/Widgets/Images/SLayeredImage.cpp, строка 30 · function

```
void SLayeredImage::Construct(const FArguments & InArgs,TAttribute<const FSlateBrush * > Brush,TAttribute<FSlateColor> Color)
```

AST · строки 30–35

```
32 Вызывает SImage::Construct(InArgs)
34 Вызывает AddLayer(MoveTemp(Brush), MoveTemp(Color))
```

<a id="sym-1568171"></a>

## SLayeredImage::Construct

Source/Runtime/SlateCore/Private/Widgets/Images/SLayeredImage.cpp, строка 37 · function

```
void SLayeredImage::Construct(const FArguments & InArgs,int32 NumLayers)
```

AST · строки 37–51

```
39 Вызывает SImage::Construct(InArgs)
41 Если (NumLayers > 0)
43   Вызывает Layers.Reset(NumLayers)
44   Цикл — for (int32 Index = 0; Index < NumLayers; ++Index)
46     Объявляет — BrushAttributeType TmpBrush = BrushAttributeType(AsShared(), nullptr);
47     Объявляет — ColorAttributeType TmpColor = ColorAttributeType(AsShared(), FLinearColor::White);
48     Вызывает Layers.Emplace(MoveTemp(TmpBrush), MoveTemp(TmpColor))
```

<a id="sym-1568172"></a>

## SLayeredImage::Construct

Source/Runtime/SlateCore/Private/Widgets/Images/SLayeredImage.cpp, строка 53 · function

```
void SLayeredImage::Construct(const FArguments & InArgs,const FSlateIcon & InIcon)
```

AST · строки 53–58

```
55 Вызывает SImage::Construct(InArgs)
57 Вызывает SetFromSlateIcon(InIcon)
```

<a id="sym-1568173"></a>

## SLayeredImage::OnPaint

Source/Runtime/SlateCore/Private/Widgets/Images/SLayeredImage.cpp, строка 60 · function

```
int32 SLayeredImage::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 60–80

```
63 Вызывает SImage::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
65 Объявляет — const bool bIsEnabled = ShouldBeEnabled(bParentEnabled);
66 Объявляет — const ESlateDrawEffect DrawEffects = bIsEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
69 Перебор — for (const InnerImageLayerType& Layer : Layers)
71   Объявляет — const FSlateBrush* LayerImageResolved = Layer.Key.Get();
72   Если (LayerImageResolved && LayerImageResolved->DrawAs != ESlateBrushDrawType::NoDrawType)
74     Объявляет — const FLinearColor FinalColorAndOpacity(InWidgetStyle.GetColorAndOpacityTint() * Layer.Value.Get().GetColor(InWidgetStyle) * LayerImageResolved->GetTint(InWidgetStyle));
75     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LayerImageResolved, DrawEffects, FinalColorAndOpacity)
79 Возвращает LayerId
```

<a id="sym-1568174"></a>

## SLayeredImage::AddLayer

Source/Runtime/SlateCore/Private/Widgets/Images/SLayeredImage.cpp, строка 82 · function

```
void SLayeredImage::AddLayer(TAttribute<const FSlateBrush * > Brush)
```

AST · строки 82–89

```
84 Объявляет — BrushAttributeType TmpBrush = BrushAttributeType(AsShared(), MoveTemp(Brush), nullptr);
85 Объявляет — ColorAttributeType TmpColor = ColorAttributeType(AsShared(), FLinearColor::White);
86 Вызывает Layers.Emplace(MoveTemp(TmpBrush), MoveTemp(TmpColor))
88 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1568175"></a>

## SLayeredImage::AddLayer

Source/Runtime/SlateCore/Private/Widgets/Images/SLayeredImage.cpp, строка 91 · function

```
void SLayeredImage::AddLayer(TAttribute<const FSlateBrush * > Brush,TAttribute<FSlateColor> Color)
```

AST · строки 91–98

```
93 Объявляет — BrushAttributeType TmpBrush = BrushAttributeType(AsShared(), MoveTemp(Brush), nullptr);
94 Объявляет — ColorAttributeType TmpColor = ColorAttributeType(AsShared(), MoveTemp(Color), FLinearColor::White);
95 Вызывает Layers.Emplace(MoveTemp(TmpBrush), MoveTemp(TmpColor))
97 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1568176"></a>

## SLayeredImage::SetFromSlateIcon

Source/Runtime/SlateCore/Private/Widgets/Images/SLayeredImage.cpp, строка 100 · function

```
void SLayeredImage::SetFromSlateIcon(const FSlateIcon & InIcon)
```

AST · строки 100–113

```
102 Вызывает RemoveAllLayers()
104 Вызывает SetImage(InIcon.GetIcon())
106 Объявляет — const FSlateBrush* OverlayIcon = InIcon.GetOverlayIcon();
107 Если (OverlayIcon)
109   Вызывает AddLayer(OverlayIcon)
112 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1568177"></a>

## SLayeredImage::RemoveAllLayers

Source/Runtime/SlateCore/Private/Widgets/Images/SLayeredImage.cpp, строка 115 · function

```
void SLayeredImage::RemoveAllLayers()
```

AST · строки 115–120

```
117 Вызывает Layers.Empty()
119 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1568178"></a>

## SLayeredImage::GetNumLayers

Source/Runtime/SlateCore/Private/Widgets/Images/SLayeredImage.cpp, строка 122 · function

```
int32 SLayeredImage::GetNumLayers() const
```

AST · строки 122–125

```
124 Возвращает Layers.Num() + 1
```

<a id="sym-1568179"></a>

## SLayeredImage::IsValidIndex

Source/Runtime/SlateCore/Private/Widgets/Images/SLayeredImage.cpp, строка 127 · function

```
bool SLayeredImage::IsValidIndex(int32 Index) const
```

AST · строки 127–131

```
130 Возвращает Index == 0 || Layers.IsValidIndex(Index - 1)
```

<a id="sym-1568180"></a>

## SLayeredImage::SetLayerBrush

Source/Runtime/SlateCore/Private/Widgets/Images/SLayeredImage.cpp, строка 133 · function

```
void SLayeredImage::SetLayerBrush(int32 Index,TAttribute<const FSlateBrush * > Brush)
```

AST · строки 133–150

```
135 Если (Index == 0)
137   Вызывает SetImage(MoveTemp(Brush))
139 Иначе
139   Если (Layers.IsValidIndex(Index - 1))
141     Вызывает Layers[Index - 1].Key.Assign(MoveTemp(Brush))
143   Иначе
146     Завершает вызов без значения
149 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1568181"></a>

## SLayeredImage::SetLayerColor

Source/Runtime/SlateCore/Private/Widgets/Images/SLayeredImage.cpp, строка 152 · function

```
void SLayeredImage::SetLayerColor(int32 Index,TAttribute<FSlateColor> Color)
```

AST · строки 152–169

```
154 Если (Index == 0)
156   Вызывает SetColorAndOpacity(MoveTemp(Color))
158 Иначе
158   Если (Layers.IsValidIndex(Index - 1))
160     Вызывает Layers[Index - 1].Value.Assign(MoveTemp(Color))
162   Иначе
165     Завершает вызов без значения
168 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1568182"></a>

## LexTryParseString

Source/Runtime/SlateCore/Private/Widgets/InvalidateWidgetReason.cpp, строка 6 · function

```
bool LexTryParseString(EInvalidateWidgetReason & OutValue,const TCHAR * Buffer)
```

AST с фрагментами · строки 6–52

```
8 Объявляет — bool bResult = false;
9 Объявляет — EInvalidateWidgetReason Value = EInvalidateWidgetReason::None;
10 Объявляет — auto ParseResult = [&bResult, &Value](FStringView& SubString) { SubString.TrimStartAndEndInline(); if (SubString.Equals(TEXT("All"), ESearchCase::IgnoreCase)) { Value = (EInvalidateWidgetReason)0xFF; return; } if (SubString.Equals(TEXT("Any"), ESearchCase::IgnoreCase)) { Value = (EInvalidateWidgetReason)0xFF; return; } #define ENUM_CASE_FROM_STRING(Enum) if (SubString.Equals(TEXT(#Enum), ESearchCase::IgnoreCase)) { Value |= EInvalidateWidgetReason::Enum; return; } ENUM_CASE_FROM_STRING(None) ENUM_CASE_FROM_STRING(Layout) ENUM_CASE_FROM_STRING(Paint) ENUM_CASE_FROM_STRING(Volatility) ENUM_CASE_FROM_STRING(ChildOrder) ENUM_CASE_FROM_STRING(RenderTransform) ENUM_CASE_FROM_STRING(Visibility) ENUM_CASE_FROM_STRING(AttributeRegistration) ENUM_CASE_FROM_STRING(Prepass) bResult = false; #undef ENUM_CASE_FROM_STRING };
31 Если (Buffer && *Buffer)
33   Записывает в bResult значение true
34   Цикл с условием — while (const TCHAR* At = FCString::Strchr(Buffer, TEXT('|')))
36     Объявляет — FStringView SubString{ Buffer, UE_PTRDIFF_TO_INT32(At - Buffer) };
37     Вызывает ParseResult(SubString)
38     Записывает в Buffer значение At + 1
40   Если (*Buffer)
42     Объявляет — FStringView SubString{ Buffer };
43     Вызывает ParseResult(SubString)
47 Если (bResult)
49   Записывает в OutValue значение Value
51 Возвращает bResult
```

<a id="sym-1568183"></a>

## LexTryParseString::__anon22e21ad70102

Source/Runtime/SlateCore/Private/Widgets/InvalidateWidgetReason.cpp, строка 11 · function

```
LexTryParseString::__anon22e21ad70102(FStringView& SubString)
```

Лямбда AST с фрагментами · строки 11–29

```
10 Захват лямбды — [&bResult, &Value]
12 Вызывает SubString.TrimStartAndEndInline()
14 Если (SubString.Equals(TEXT("All"), ESearchCase::IgnoreCase))
14   Записывает в Value значение (EInvalidateWidgetReason)0xFF
14   Завершает вызов без значения
15 Если (SubString.Equals(TEXT("Any"), ESearchCase::IgnoreCase))
15   Записывает в Value значение (EInvalidateWidgetReason)0xFF
15   Завершает вызов без значения
17 Операция — #define ENUM_CASE_FROM_STRING(Enum) if (SubString.Equals(TEXT(#Enum), ESearchCase::IgnoreCase)) { Value |= EInvalidateWidgetReason::Enum; return; }
18 Вызывает ENUM_CASE_FROM_STRING(None)
19 Вызывает ENUM_CASE_FROM_STRING(Layout)
20 Вызывает ENUM_CASE_FROM_STRING(Paint)
21 Вызывает ENUM_CASE_FROM_STRING(Volatility)
22 Вызывает ENUM_CASE_FROM_STRING(ChildOrder)
23 Вызывает ENUM_CASE_FROM_STRING(RenderTransform)
24 Вызывает ENUM_CASE_FROM_STRING(Visibility)
25 Вызывает ENUM_CASE_FROM_STRING(AttributeRegistration)
26 Обновляет ENUM_CASE_FROM_STRING(Prepass) операцией bResult = с false
28 Операция — #undef ENUM_CASE_FROM_STRING
```

<a id="sym-1568184"></a>

## LexFromString

Source/Runtime/SlateCore/Private/Widgets/InvalidateWidgetReason.cpp, строка 54 · function

```
void LexFromString(EInvalidateWidgetReason & OutValue,const TCHAR * Buffer)
```

AST · строки 54–58

```
56 Записывает в OutValue значение EInvalidateWidgetReason::None
57 Вызывает LexTryParseString(OutValue, Buffer)
```

<a id="sym-1568185"></a>

## LexToString

Source/Runtime/SlateCore/Private/Widgets/InvalidateWidgetReason.cpp, строка 60 · function

```
FString LexToString(EInvalidateWidgetReason InValue)
```

AST · строки 60–84

```
62 Если (InValue == EInvalidateWidgetReason::None)
64   Возвращает TEXT("None")
66 Если (InValue == (EInvalidateWidgetReason)0xFF)
68   Возвращает TEXT("All")
71 Объявляет — TStringBuilder<512> Result;
72 Операция — #define ENUM_CASE_TO_STRING(Enum) if (EnumHasAnyFlags(InValue, EInvalidateWidgetReason::Enum)) { if (Result.Len() != 0) { Result.AppendChar(TEXT('|')); } Result.Append(TEXT(#Enum)); }
73 Вызывает ENUM_CASE_TO_STRING(Layout)
74 Вызывает ENUM_CASE_TO_STRING(Paint)
75 Вызывает ENUM_CASE_TO_STRING(Volatility)
76 Вызывает ENUM_CASE_TO_STRING(ChildOrder)
77 Вызывает ENUM_CASE_TO_STRING(RenderTransform)
78 Вызывает ENUM_CASE_TO_STRING(Visibility)
79 Вызывает ENUM_CASE_TO_STRING(AttributeRegistration)
80 Вызывает ENUM_CASE_TO_STRING(Prepass)
81 Операция — #undef ENUM_CASE_TO_STRING
83 Возвращает Result.ToString()
```

<a id="sym-1568186"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 6 · function

```
SLATE_IMPLEMENT_WIDGET(SBoxPanel)
```

Границы Ctags · строки 6–11

```
9 Объявляет — FSlateWidgetSlotAttributeInitializer Initializer = SLATE_ADD_PANELCHILDREN_DEFINITION(AttributeInitializer, Children);
10 Вызывает FSlot::RegisterAttributes(Initializer)
```

<a id="sym-1568187"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 13 · function

```
SLATE_IMPLEMENT_WIDGET(SHorizontalBox)
```

Границы Ctags · строки 13–16

```
15 Пустое тело функции.
```

<a id="sym-1568188"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 18 · function

```
SLATE_IMPLEMENT_WIDGET(SVerticalBox)
```

Границы Ctags · строки 18–21

```
20 Пустое тело функции.
```

<a id="sym-1568189"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 23 · function

```
SLATE_IMPLEMENT_WIDGET(SStackBox)
```

Границы Ctags · строки 23–26

```
25 Пустое тело функции.
```

<a id="sym-1568190"></a>

## SHorizontalBox::Construct

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 28 · function

```
void SHorizontalBox::Construct(const SHorizontalBox::FArguments & InArgs)
```

AST · строки 28–42

```
30 Вызывает Children.Reserve(InArgs._Slots.Num())
31 Перебор — for (const FSlot::FSlotArguments& Arg : InArgs._Slots)
35   Объявляет — const FSlotBase::FSlotArguments& ChilSlotArgument = static_cast<const FSlotBase::FSlotArguments&>(Arg);
36   Объявляет — const SBoxPanel::FSlot::FSlotArguments& BoxSlotArgument = static_cast<const SBoxPanel::FSlot::FSlotArguments&>(ChilSlotArgument);
40   Вызывает Children.AddSlot(MoveTemp(const_cast<SBoxPanel::FSlot::FSlotArguments&>(BoxSlotArgument)))
```

<a id="sym-1568191"></a>

## SVerticalBox::Construct

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 44 · function

```
void SVerticalBox::Construct(const SVerticalBox::FArguments & InArgs)
```

AST · строки 44–53

```
46 Вызывает Children.Reserve(InArgs._Slots.Num())
47 Перебор — for (const FSlot::FSlotArguments& Arg : InArgs._Slots)
49   Объявляет — const FSlotBase::FSlotArguments& ChilSlotArgument = static_cast<const FSlotBase::FSlotArguments&>(Arg);
50   Объявляет — const SBoxPanel::FSlot::FSlotArguments& BoxSlotArgument = static_cast<const SBoxPanel::FSlot::FSlotArguments&>(ChilSlotArgument);
51   Вызывает Children.AddSlot(MoveTemp(const_cast<SBoxPanel::FSlot::FSlotArguments&>(BoxSlotArgument)))
```

<a id="sym-1568192"></a>

## SStackBox::Construct

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 55 · function

```
void SStackBox::Construct(const SStackBox::FArguments & InArgs)
```

AST · строки 55–65

```
57 Вызывает SetOrientation(InArgs._Orientation)
58 Вызывает Children.Reserve(InArgs._Slots.Num())
59 Перебор — for (const FSlot::FSlotArguments& Arg : InArgs._Slots)
61   Объявляет — const FSlotBase::FSlotArguments& ChilSlotArgument = static_cast<const FSlotBase::FSlotArguments&>(Arg);
62   Объявляет — const SBoxPanel::FSlot::FSlotArguments& BoxSlotArgument = static_cast<const SBoxPanel::FSlot::FSlotArguments&>(ChilSlotArgument);
63   Вызывает Children.AddSlot(MoveTemp(const_cast<SBoxPanel::FSlot::FSlotArguments&>(BoxSlotArgument)))
```

<a id="sym-1568193"></a>

## SHorizontalBox::GetSlot

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 67 · function

```
SHorizontalBox::FSlot & SHorizontalBox::GetSlot(int32 SlotIndex)
```

Границы Ctags · строки 67–72

```
69 Вызывает check(this->IsValidSlotIndex(SlotIndex))
70 Объявляет — FSlotBase& BaseSlot = static_cast<FSlotBase&>(Children[SlotIndex]);
71 Возвращает static_cast<SHorizontalBox::FSlot&>(BaseSlot)
```

<a id="sym-1568194"></a>

## SHorizontalBox::GetSlot

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 74 · function

```
const SHorizontalBox::FSlot & SHorizontalBox::GetSlot(int32 SlotIndex) const
```

Границы Ctags · строки 74–79

```
76 Вызывает check(this->IsValidSlotIndex(SlotIndex))
77 Объявляет — const FSlotBase& BaseSlot = static_cast<const FSlotBase&>(Children[SlotIndex]);
78 Возвращает static_cast<const SHorizontalBox::FSlot&>(BaseSlot)
```

<a id="sym-1568195"></a>

## SVerticalBox::GetSlot

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 81 · function

```
SVerticalBox::FSlot & SVerticalBox::GetSlot(int32 SlotIndex)
```

Границы Ctags · строки 81–86

```
83 Вызывает check(this->IsValidSlotIndex(SlotIndex))
84 Объявляет — FSlotBase& BaseSlot = static_cast<FSlotBase&>(Children[SlotIndex]);
85 Возвращает static_cast<SVerticalBox::FSlot&>(BaseSlot)
```

<a id="sym-1568196"></a>

## SVerticalBox::GetSlot

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 88 · function

```
const SVerticalBox::FSlot & SVerticalBox::GetSlot(int32 SlotIndex) const
```

Границы Ctags · строки 88–93

```
90 Вызывает check(this->IsValidSlotIndex(SlotIndex))
91 Объявляет — const FSlotBase& BaseSlot = static_cast<const FSlotBase&>(Children[SlotIndex]);
92 Возвращает static_cast<const SVerticalBox::FSlot&>(BaseSlot)
```

<a id="sym-1568197"></a>

## SStackBox::GetSlot

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 95 · function

```
SStackBox::FSlot & SStackBox::GetSlot(int32 SlotIndex)
```

Границы Ctags · строки 95–100

```
97 Вызывает check(this->IsValidSlotIndex(SlotIndex))
98 Объявляет — FSlotBase& BaseSlot = static_cast<FSlotBase&>(Children[SlotIndex]);
99 Возвращает static_cast<SStackBox::FSlot&>(BaseSlot)
```

<a id="sym-1568198"></a>

## SStackBox::GetSlot

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 102 · function

```
const SStackBox::FSlot & SStackBox::GetSlot(int32 SlotIndex) const
```

Границы Ctags · строки 102–107

```
104 Вызывает check(this->IsValidSlotIndex(SlotIndex))
105 Объявляет — const FSlotBase& BaseSlot = static_cast<const FSlotBase&>(Children[SlotIndex]);
106 Возвращает static_cast<const SStackBox::FSlot&>(BaseSlot)
```

<a id="sym-1568199"></a>

## SBoxPanel::OnArrangeChildren

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 116 · function

```
void SBoxPanel::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 116–129

```
118 Объявляет — const float Offset = 0.0f;
119 Объявляет — const bool AllowShrink = true;
121 Если ( this->Orientation == EOrientation::Orient_Horizontal )
123   Вызывает ArrangeChildrenInStack<EOrientation::Orient_Horizontal>(GSlateFlowDirection, this->Children, AllottedGeometry, ArrangedChildren, Offset, AllowShrink )
125 Иначе
127   Вызывает ArrangeChildrenInStack<EOrientation::Orient_Vertical>(GSlateFlowDirection, this->Children, AllottedGeometry, ArrangedChildren, Offset, AllowShrink )
```

<a id="sym-1568200"></a>

## ComputeDesiredSizeForBox

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 140 · function

```
FVector2D ComputeDesiredSizeForBox(const TPanelChildren<SlotType> & Children)
```

AST · строки 140–197

```
145 Объявляет — FVector2D MyDesiredSize(0,0);
146 Цикл — for( int32 ChildIndex=0; ChildIndex < Children.Num(); ++ChildIndex )
148   Объявляет — const SlotType& CurChild = Children[ChildIndex];
150   Если ( CurChild.GetWidget()->GetVisibility() != EVisibility::Collapsed )
152     Объявляет — FVector2f CurChildDesiredSize = CurChild.GetWidget()->GetDesiredSize();
154     Объявляет — auto ClampMinMax = [&CurChild](float& DesiredSizeToClamp) { if (const float MinSize = CurChild.GetMinSize(); MinSize > 0) { DesiredSizeToClamp = FMath::Max(MinSize, DesiredSizeToClamp); } if (const float MaxSize = CurChild.GetMaxSize(); MaxSize > 0) { DesiredSizeToClamp = FMath::Min(MaxSize, DesiredSizeToClamp); } };
169     Если (Orientation == Orient_Vertical)
173       Записывает в MyDesiredSize.X значение FMath::Max(MyDesiredSize.X, CurChildDesiredSize.X + CurChild.GetPadding().template GetTotalSpaceAlong<Orient_Horizontal>())
176       Объявляет — float FinalChildDesiredSize = CurChildDesiredSize.Y;
177       Вызывает ClampMinMax(FinalChildDesiredSize)
179       Обновляет MyDesiredSize.Y операцией += с FinalChildDesiredSize + CurChild.GetPadding().template GetTotalSpaceAlong<Orient_Vertical>()
181     Иначе
185       Записывает в MyDesiredSize.Y значение FMath::Max(MyDesiredSize.Y, CurChildDesiredSize.Y + CurChild.GetPadding().template GetTotalSpaceAlong<Orient_Vertical>())
188       Объявляет — float FinalChildDesiredSize = CurChildDesiredSize.X;
189       Вызывает ClampMinMax(FinalChildDesiredSize)
191       Обновляет MyDesiredSize.X операцией += с FinalChildDesiredSize + CurChild.GetPadding().template GetTotalSpaceAlong<Orient_Horizontal>()
196 Возвращает MyDesiredSize
```

<a id="sym-1568201"></a>

## ComputeDesiredSizeForBox::__anon578fcb760102

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 155 · function

```
ComputeDesiredSizeForBox::__anon578fcb760102(float& DesiredSizeToClamp)
```

Лямбда AST · строки 155–167

```
154 Захват лямбды — [&CurChild]
156 Если (const float MinSize = CurChild.GetMinSize(); MinSize > 0)
159   Записывает в DesiredSizeToClamp значение FMath::Max(MinSize, DesiredSizeToClamp)
162 Если (const float MaxSize = CurChild.GetMaxSize(); MaxSize > 0)
165   Записывает в DesiredSizeToClamp значение FMath::Min(MaxSize, DesiredSizeToClamp)
```

<a id="sym-1568202"></a>

## SBoxPanel::ComputeDesiredSize

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 199 · function

```
FVector2D SBoxPanel::ComputeDesiredSize(float) const
```

AST · строки 199–204

```
201 Возвращает (Orientation == Orient_Horizontal) ? ComputeDesiredSizeForBox<Orient_Horizontal>(this->Children) : ComputeDesiredSizeForBox<Orient_Vertical>(this->Children)
```

<a id="sym-1568203"></a>

## SBoxPanel::GetChildren

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 206 · function

```
FChildren * SBoxPanel::GetChildren()
```

Применяет унарный оператор & к Children и возвращает результат.

AST · строки 206–209

```
208 Возвращает &Children
```

<a id="sym-1568204"></a>

## SBoxPanel::RemoveSlot

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 211 · function

```
int32 SBoxPanel::RemoveSlot(const TSharedRef<SWidget> & SlotWidget)
```

Возвращает результат Children.Remove с аргументами SlotWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает Children.Remove(SlotWidget)
```

<a id="sym-1568205"></a>

## SBoxPanel::ClearChildren

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 216 · function

```
void SBoxPanel::ClearChildren()
```

Передаёт управление Children.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает Children.Empty()
```

<a id="sym-1568206"></a>

## SBoxPanel::SetOrientation

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 221 · function

```
void SBoxPanel::SetOrientation(EOrientation InOrientation)
```

AST · строки 221–228

```
223 Если (Orientation != InOrientation)
225   Записывает в Orientation значение InOrientation
226   Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1568207"></a>

## SBoxPanel::SBoxPanel

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 230 · function

```
SBoxPanel::SBoxPanel()
```

AST · строки 230–235

```
231 Инициализирует — : Children(this, GET_MEMBER_NAME_CHECKED(SBoxPanel, Children)) , Orientation(EOrientation::Orient_Horizontal)
233 Пустое тело функции.
```

<a id="sym-1568208"></a>

## SBoxPanel::SBoxPanel

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 237 · function

```
SBoxPanel::SBoxPanel(EOrientation InOrientation)
```

AST · строки 237–242

```
238 Инициализирует — : Children(this, GET_MEMBER_NAME_CHECKED(SBoxPanel, Children)) , Orientation(InOrientation)
240 Пустое тело функции.
```

<a id="sym-1568209"></a>

## SBoxPanel::~SBoxPanel

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 244 · prototype

```
SBoxPanel::~SBoxPanel()
```

Явное объявление · строки 244–244

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1568210"></a>

## SDragAndDropVerticalBox::Construct

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 246 · function

```
void SDragAndDropVerticalBox::Construct(const FArguments & InArgs)
```

AST · строки 246–259

```
248 Вызывает SVerticalBox::Construct(SVerticalBox::FArguments())
250 Записывает в OnCanAcceptDropAdvanced значение InArgs._OnCanAcceptDropAdvanced
251 Записывает в OnAcceptDrop значение InArgs._OnAcceptDrop
252 Записывает в OnDragDetected_Handler значение InArgs._OnDragDetected
253 Записывает в OnDragEnter_Handler значение InArgs._OnDragEnter
254 Записывает в OnDragLeave_Handler значение InArgs._OnDragLeave
255 Записывает в OnDrop_Handler значение InArgs._OnDrop
257 Записывает в CurrentDragOperationScreenSpaceLocation значение FVector2f::ZeroVector
258 Записывает в CurrentDragOverSlotIndex значение INDEX_NONE
```

<a id="sym-1568211"></a>

## SDragAndDropVerticalBox::OnMouseButtonDown

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 261 · function

```
FReply SDragAndDropVerticalBox::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 261–269

```
263 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
265   Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
268 Возвращает FReply::Unhandled()
```

<a id="sym-1568212"></a>

## SDragAndDropVerticalBox::OnDragDetected

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 271 · function

```
FReply SDragAndDropVerticalBox::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 271–288

```
273 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
274 Вызывает ArrangeChildren(MyGeometry, ArrangedChildren)
276 Объявляет — int32 NodeUnderPositionIndex = SWidget::FindChildUnderMouse(ArrangedChildren, MouseEvent);
278 Если (Children.IsValidIndex(NodeUnderPositionIndex))
280   Объявляет — SVerticalBox::FSlot* Slot = static_cast<SVerticalBox::FSlot*>(&static_cast<FSlotBase&>(Children[NodeUnderPositionIndex]));
281   Если (OnDragDetected_Handler.IsBound())
283     Возвращает OnDragDetected_Handler.Execute(MyGeometry, MouseEvent, NodeUnderPositionIndex, Slot)
287 Возвращает FReply::Unhandled()
```

<a id="sym-1568213"></a>

## SDragAndDropVerticalBox::OnDragEnter

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 290 · function

```
void SDragAndDropVerticalBox::OnDragEnter(FGeometry const & MyGeometry,FDragDropEvent const & DragDropEvent)
```

AST · строки 290–296

```
292 Если (OnDragEnter_Handler.IsBound())
294   Вызывает OnDragEnter_Handler.Execute(DragDropEvent)
```

<a id="sym-1568214"></a>

## SDragAndDropVerticalBox::OnDragLeave

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 298 · function

```
void SDragAndDropVerticalBox::OnDragLeave(FDragDropEvent const & DragDropEvent)
```

AST · строки 298–308

```
300 Записывает в ItemDropZone значение TOptional<EItemDropZone>()
301 Записывает в CurrentDragOperationScreenSpaceLocation значение FVector2f::ZeroVector
302 Записывает в CurrentDragOverSlotIndex значение INDEX_NONE
304 Если (OnDragLeave_Handler.IsBound())
306   Вызывает OnDragLeave_Handler.Execute(DragDropEvent)
```

<a id="sym-1568215"></a>

## SDragAndDropVerticalBox::ZoneFromPointerPosition

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 310 · function

```
SDragAndDropVerticalBox::EItemDropZone SDragAndDropVerticalBox::ZoneFromPointerPosition(FVector2f LocalPointerPos,const FGeometry & CurrentGeometry,const FGeometry & StartGeometry) const
```

AST · строки 310–334

```
312 Объявляет — FSlateLayoutTransform StartGeometryLayoutTransform = StartGeometry.GetAccumulatedLayoutTransform();
313 Объявляет — FSlateLayoutTransform CurrentGeometryLayoutTransform = CurrentGeometry.GetAccumulatedLayoutTransform();
315 Если (StartGeometryLayoutTransform.GetTranslation().Y > CurrentGeometryLayoutTransform.GetTranslation().Y)
317   Возвращает EItemDropZone::AboveItem
319 Иначе
319   Если (StartGeometryLayoutTransform.GetTranslation().Y < CurrentGeometryLayoutTransform.GetTranslation().Y)
321     Возвращает EItemDropZone::BelowItem
323   Иначе
325     Если (LocalPointerPos.Y <= CurrentGeometry.GetLocalSize().Y / 2.0f)
327       Возвращает EItemDropZone::AboveItem
329     Иначе
331       Возвращает EItemDropZone::BelowItem
```

<a id="sym-1568216"></a>

## SDragAndDropVerticalBox::OnDragOver

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 336 · function

```
FReply SDragAndDropVerticalBox::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 336–369

```
338 Если (OnCanAcceptDropAdvanced.IsBound())
340   Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
341   Вызывает ArrangeChildren(MyGeometry, ArrangedChildren)
343   Объявляет — TSharedPtr<FDragAndDropVerticalBoxOp> DragOp = DragDropEvent.GetOperationAs<FDragAndDropVerticalBoxOp>();
345   Если (DragOp.IsValid() && ArrangedChildren.IsValidIndex(DragOp->SlotIndexBeingDragged))
347     Объявляет — int32 DragOverSlotIndex = SWidget::FindChildUnderPosition(ArrangedChildren, DragDropEvent.GetScreenSpacePosition());
349     Если (ArrangedChildren.IsValidIndex(DragOverSlotIndex))
351       Объявляет — FVector2f LocalPointerPos = ArrangedChildren[DragOverSlotIndex].Geometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition());
352       Объявляет — EItemDropZone ItemHoverZone = ZoneFromPointerPosition(LocalPointerPos, ArrangedChildren[DragOverSlotIndex].Geometry, ArrangedChildren[DragOp->SlotIndexBeingDragged].Geometry);
354       Если (Children.IsValidIndex(DragOverSlotIndex))
356         Объявляет — SVerticalBox::FSlot* Slot = static_cast<SVerticalBox::FSlot*>(&static_cast<FSlotBase&>(Children[DragOverSlotIndex]));
358         Записывает в ItemDropZone значение OnCanAcceptDropAdvanced.Execute(DragDropEvent, ItemHoverZone, DragOverSlotIndex, Slot)
359         Записывает в CurrentDragOperationScreenSpaceLocation значение DragDropEvent.GetScreenSpacePosition()
360         Записывает в CurrentDragOverSlotIndex значение DragOverSlotIndex
362         Возвращает FReply::Handled()
368 Возвращает FReply::Unhandled()
```

<a id="sym-1568217"></a>

## SDragAndDropVerticalBox::OnDrop

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 371 · function

```
FReply SDragAndDropVerticalBox::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 371–414

```
373 Объявляет — FReply DropReply = FReply::Unhandled();
375 Если (OnAcceptDrop.IsBound())
377   Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
378   Вызывает ArrangeChildren(MyGeometry, ArrangedChildren)
380   Если (DragDropEvent.GetOperationAs<FDragAndDropVerticalBoxOp>().IsValid())
382     Объявляет — int32 NodeUnderPositionIndex = SWidget::FindChildUnderPosition(ArrangedChildren, DragDropEvent.GetScreenSpacePosition());
383     Если (Children.IsValidIndex(NodeUnderPositionIndex))
385       Объявляет — SVerticalBox::FSlot* Slot = static_cast<SVerticalBox::FSlot*>(&static_cast<FSlotBase&>(Children[NodeUnderPositionIndex]));
386       Объявляет — TOptional<EItemDropZone> ReportedZone = ItemDropZone;
388       Если (OnCanAcceptDropAdvanced.IsBound() && ItemDropZone.IsSet())
390         Записывает в ReportedZone значение OnCanAcceptDropAdvanced.Execute(DragDropEvent, ItemDropZone.GetValue(), NodeUnderPositionIndex, Slot)
393       Если (ReportedZone.IsSet())
395         Записывает в DropReply значение OnAcceptDrop.Execute(DragDropEvent, ReportedZone.GetValue(), NodeUnderPositionIndex, Slot)
397         Если (DropReply.IsEventHandled())
399           Объявляет — TSharedPtr<FDragAndDropVerticalBoxOp> DragOp = DragDropEvent.GetOperationAs<FDragAndDropVerticalBoxOp>();
402           Вызывает Children.Move(DragOp->SlotIndexBeingDragged, NodeUnderPositionIndex)
407     Записывает в ItemDropZone значение TOptional<EItemDropZone>()
408     Записывает в CurrentDragOperationScreenSpaceLocation значение FVector2f::ZeroVector
409     Записывает в CurrentDragOverSlotIndex значение INDEX_NONE
413 Возвращает DropReply
```

<a id="sym-1568218"></a>

## SDragAndDropVerticalBox::OnPaint

Source/Runtime/SlateCore/Private/Widgets/SBoxPanel.cpp, строка 416 · function

```
int32 SDragAndDropVerticalBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 416–452

```
418 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
419 Вызывает ArrangeChildren(AllottedGeometry, ArrangedChildren)
421 Записывает в LayerId значение SPanel::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
423 Если (ItemDropZone.IsSet())
426   Объявляет — const FSlateBrush* DropIndicatorBrush = nullptr;
428   Выбор ветви — switch (ItemDropZone.GetValue())
430     Ветка default
431     Ветка EItemDropZone::AboveItem
431       Записывает в DropIndicatorBrush значение &DropIndicator_Above
431       Выходит из ближайшего цикла или switch — break;
432     Ветка EItemDropZone::BelowItem
432       Записывает в DropIndicatorBrush значение &DropIndicator_Below
432       Выходит из ближайшего цикла или switch — break;
433   Операция — ;
435   Если (ArrangedChildren.IsValidIndex(CurrentDragOverSlotIndex))
437     Объявляет — const FArrangedWidget& CurWidget = ArrangedChildren[CurrentDragOverSlotIndex];
439     Вызывает FSlateDrawElement::MakeBox ( OutDrawElements, LayerId++, CurWidget.Geometry.ToPaintGeometry(), DropIndicatorBrush, ESlateDrawEffect::None, DropIndicatorBrush->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
451 Возвращает LayerId
```

<a id="sym-1568219"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/SlateCore/Private/Widgets/SCompoundWidget.cpp, строка 11 · function

```
SLATE_IMPLEMENT_WIDGET(SCompoundWidget)
```

Границы Ctags · строки 11–18

```
14 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "SlotPadding", ChildSlot.SlotPaddingAttribute, EInvalidateWidgetReason::Layout)
15 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "ContentScale", ContentScaleAttribute, EInvalidateWidgetReason::Layout)
16 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "ColorAndOpacity", ColorAndOpacityAttribute, EInvalidateWidgetReason::Paint)
17 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "ForegroundColor", ForegroundColorAttribute, EInvalidateWidgetReason::Paint)
```

<a id="sym-1568220"></a>

## SCompoundWidget::OnPaint

Source/Runtime/SlateCore/Private/Widgets/SCompoundWidget.cpp, строка 20 · function

```
int32 SCompoundWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 20–51

```
24 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
26 Вызывает this->ArrangeChildren(AllottedGeometry, ArrangedChildren)
30 Если ( ArrangedChildren.Num() > 0 )
32   Объявляет — const bool bShouldBeEnabled = ShouldBeEnabled(bParentEnabled);
34   Вызывает check( ArrangedChildren.Num() == 1 )
35   Объявляет — FArrangedWidget& TheChild = ArrangedChildren[0];
37   Объявляет — FWidgetStyle CompoundedWidgetStyle = FWidgetStyle(InWidgetStyle) .BlendColorAndOpacityTint(GetColorAndOpacity()) .SetForegroundColor(bShouldBeEnabled ? GetForegroundColor() : GetDisabledForegroundColor() );
41   Объявляет — int32 Layer = 0;
43   Ветка препроцессора — #if WITH_VERY_VERBOSE_SLATE_STATS
44     Вызывает SCOPE_CYCLE_COUNTER(STAT_ChildPaint)
46   Записывает в Layer значение TheChild.Widget->Paint( Args.WithNewParent(this), TheChild.Geometry, MyCullingRect, OutDrawElements, LayerId + 1, CompoundedWidgetStyle, bShouldBeEnabled)
48   Возвращает Layer
50 Возвращает LayerId
```

<a id="sym-1568221"></a>

## SCompoundWidget::GetChildren

Source/Runtime/SlateCore/Private/Widgets/SCompoundWidget.cpp, строка 53 · function

```
FChildren * SCompoundWidget::GetChildren()
```

Применяет унарный оператор & к ChildSlot и возвращает результат.

AST · строки 53–56

```
55 Возвращает &ChildSlot
```

<a id="sym-1568222"></a>

## SCompoundWidget::ComputeDesiredSize

Source/Runtime/SlateCore/Private/Widgets/SCompoundWidget.cpp, строка 59 · function

```
FVector2D SCompoundWidget::ComputeDesiredSize(float) const
```

AST · строки 59–69

```
61 Объявляет — EVisibility ChildVisibility = ChildSlot.GetWidget()->GetVisibility();
62 Если ( ChildVisibility != EVisibility::Collapsed )
64   Объявляет — FVector2f LocalDesiredSize = ChildSlot.GetWidget()->GetDesiredSize() + ChildSlot.GetPadding().GetDesiredSize();
65   Возвращает FVector2D(LocalDesiredSize)
68 Возвращает FVector2D::ZeroVector
```

<a id="sym-1568223"></a>

## SCompoundWidget::OnArrangeChildren

Source/Runtime/SlateCore/Private/Widgets/SCompoundWidget.cpp, строка 71 · function

```
void SCompoundWidget::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 71–74

```
73 Вызывает ArrangeSingleChild(GSlateFlowDirection, AllottedGeometry, ArrangedChildren, ChildSlot, GetContentScale())
```

<a id="sym-1568224"></a>

## SCompoundWidget::GetForegroundColor

Source/Runtime/SlateCore/Private/Widgets/SCompoundWidget.cpp, строка 76 · function

```
FSlateColor SCompoundWidget::GetForegroundColor() const
```

Возвращает результат ForegroundColorAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает ForegroundColorAttribute.Get()
```

<a id="sym-1568225"></a>

## SCompoundWidget::SCompoundWidget

Source/Runtime/SlateCore/Private/Widgets/SCompoundWidget.cpp, строка 81 · function

```
SCompoundWidget::SCompoundWidget()
```

AST · строки 81–87

```
82 Инициализирует — : ChildSlot(this) , ContentScaleAttribute( *this, FVector2D(1.0f,1.0f) ) , ColorAndOpacityAttribute( *this, FLinearColor::White ) , ForegroundColorAttribute( *this, FSlateColor::UseForeground() )
86 Пустое тело функции.
```

<a id="sym-1568226"></a>

## SCompoundWidget::~SCompoundWidget

Source/Runtime/SlateCore/Private/Widgets/SCompoundWidget.cpp, строка 89 · prototype

```
SCompoundWidget::~SCompoundWidget()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1568227"></a>

## SCompoundWidget::SetVisibility

Source/Runtime/SlateCore/Private/Widgets/SCompoundWidget.cpp, строка 91 · function

```
void SCompoundWidget::SetVisibility(TAttribute<EVisibility> InVisibility)
```

AST · строки 91–94

```
93 Вызывает SWidget::SetVisibility(MoveTemp(InVisibility))
```

<a id="sym-1568228"></a>

## SLeafWidget::SLeafWidget

Source/Runtime/SlateCore/Private/Widgets/SLeafWidget.cpp, строка 9 · function

```
SLeafWidget::SLeafWidget()
```

Выполняет присваивание bCanHaveChildren из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 9–12

```
11 Записывает в bCanHaveChildren значение false
```

<a id="sym-1568229"></a>

## SLeafWidget::~SLeafWidget

Source/Runtime/SlateCore/Private/Widgets/SLeafWidget.cpp, строка 14 · prototype

```
SLeafWidget::~SLeafWidget()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1568230"></a>

## SLeafWidget::SetVisibility

Source/Runtime/SlateCore/Private/Widgets/SLeafWidget.cpp, строка 16 · function

```
void SLeafWidget::SetVisibility(TAttribute<EVisibility> InVisibility)
```

Передаёт управление SWidget::SetVisibility с аргументами  InVisibility . Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает SWidget::SetVisibility( InVisibility )
```

<a id="sym-1568231"></a>

## SLeafWidget::GetChildren

Source/Runtime/SlateCore/Private/Widgets/SLeafWidget.cpp, строка 21 · function

```
FChildren * SLeafWidget::GetChildren()
```

Применяет унарный оператор & к FNoChildren::NoChildrenInstance и возвращает результат.

AST · строки 21–24

```
23 Возвращает &FNoChildren::NoChildrenInstance
```

<a id="sym-1568232"></a>

## SLeafWidget::OnArrangeChildren

Source/Runtime/SlateCore/Private/Widgets/SLeafWidget.cpp, строка 27 · function

```
void SLeafWidget::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 27–30

```
28 Пустое тело функции.
```

<a id="sym-1568233"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/SlateCore/Private/Widgets/SNullWidget.cpp, строка 13 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 13–13

```
13 Возвращает true
```

<a id="sym-1568234"></a>

## SNullWidgetContent::SLATE_BEGIN_ARGS

Source/Runtime/SlateCore/Private/Widgets/SNullWidget.cpp, строка 21 · function

```
SNullWidgetContent::SLATE_BEGIN_ARGS(SNullWidgetContent)
```

Выполняет присваивание _Visibility из EVisibility::SelfHitTestInvisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–24

```
23 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1568235"></a>

## SNullWidgetContent::SLATE_END_ARGS

Source/Runtime/SlateCore/Private/Widgets/SNullWidget.cpp, строка 25 · function

```
SNullWidgetContent::SLATE_END_ARGS()
```

Границы Ctags · строки 25–29

```
28 Пустое тело функции.
```

<a id="sym-1568236"></a>

## SNullWidgetContent::SNullWidgetContent

Source/Runtime/SlateCore/Private/Widgets/SNullWidget.cpp, строка 31 · function

```
SNullWidgetContent::SNullWidgetContent()
```

AST · строки 31–36

```
33 Вызывает SetCanTick(false)
34 Записывает в bCanSupportFocus значение false
35 Записывает в bCanHaveChildren значение false
```

<a id="sym-1568237"></a>

## SNullWidgetContent::SetVisibility

Source/Runtime/SlateCore/Private/Widgets/SNullWidget.cpp, строка 39 · function

```
void SNullWidgetContent::SetVisibility(TAttribute<EVisibility> InVisibility)
```

AST · строки 39–42

```
41 Вызывает ensureMsgf(!IsConstructed(), TEXT("Attempting to SetVisibility() on SNullWidget. Mutating SNullWidget is not allowed.") )
```

<a id="sym-1568238"></a>

## SNullWidgetContent::OnPaint

Source/Runtime/SlateCore/Private/Widgets/SNullWidget.cpp, строка 47 · function

```
int32 SNullWidgetContent::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 47–50

```
49 Возвращает LayerId
```

<a id="sym-1568239"></a>

## SNullWidgetContent::GetChildren

Source/Runtime/SlateCore/Private/Widgets/SNullWidget.cpp, строка 52 · function

```
FChildren * SNullWidgetContent::GetChildren()
```

Применяет унарный оператор & к FNoChildren::NoChildrenInstance и возвращает результат.

AST · строки 52–55

```
54 Возвращает &FNoChildren::NoChildrenInstance
```

<a id="sym-1568240"></a>

## SNullWidgetContent::OnArrangeChildren

Source/Runtime/SlateCore/Private/Widgets/SNullWidget.cpp, строка 57 · function

```
void SNullWidgetContent::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 57–60

```
58 Пустое тело функции.
```

<a id="sym-1568241"></a>

## SNullWidgetContent::SupportsInvalidationRecursive

Source/Runtime/SlateCore/Private/Widgets/SNullWidget.cpp, строка 63 · function

```
bool SNullWidgetContent::SupportsInvalidationRecursive(EInvalidationStrategy InInvalidationStrategy) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–66

```
65 Возвращает true
```

<a id="sym-1568242"></a>

## SNullWidgetContent::ComputeDesiredSize

Source/Runtime/SlateCore/Private/Widgets/SNullWidget.cpp, строка 70 · function

```
FVector2D SNullWidgetContent::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 0.0f, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает FVector2D(0.0f, 0.0f)
```

<a id="sym-1568243"></a>

## SNullWidgetContent::ComputeVolatility

Source/Runtime/SlateCore/Private/Widgets/SNullWidget.cpp, строка 75 · function

```
bool SNullWidgetContent::ComputeVolatility() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–78

```
77 Возвращает false
```

<a id="sym-1568244"></a>

## NullWidgetPrivate::Construct

Source/Runtime/SlateCore/Private/Widgets/SNullWidget.cpp, строка 85 · function

```
TSharedRef<SWidget> NullWidgetPrivate::Construct()
```

AST · строки 85–89

```
87 Объявляет — static TSharedRef<SWidget> Result = SNew(SNullWidgetContent).Visibility(EVisibility::Hidden);
88 Возвращает Result
```

<a id="sym-1568245"></a>

## NullWidgetPrivate::Construct

Source/Runtime/SlateCore/Private/Widgets/SNullWidget.cpp, строка 93 · prototype

```
FNoChildren FNoChildren::NoChildrenInstance (&.Get ()) NullWidgetPrivate::Construct()
```

Реализация для этой записи пока не установлена.

<a id="sym-1568246"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/SlateCore/Private/Widgets/SOverlay.cpp, строка 9 · function

```
SLATE_IMPLEMENT_WIDGET(SOverlay)
```

Границы Ctags · строки 9–14

```
12 Объявляет — FSlateWidgetSlotAttributeInitializer Initializer = SLATE_ADD_PANELCHILDREN_DEFINITION(AttributeInitializer, Children);
13 Вызывает FOverlaySlot::RegisterAttributes(Initializer)
```

<a id="sym-1568247"></a>

## SOverlay::FOverlaySlot::Construct

Source/Runtime/SlateCore/Private/Widgets/SOverlay.cpp, строка 17 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void SOverlay::FOverlaySlot::Construct(const FChildren & SlotOwner,FSlotArguments && InArgs)
```

Границы Ctags · строки 17–21

```
19 Записывает в ZOrder значение InArgs._ZOrder.Get(ZOrder)
20 Вызывает TBasicLayoutWidgetSlot<FOverlaySlot>::Construct(SlotOwner, MoveTemp(InArgs))
```

<a id="sym-1568248"></a>

## SOverlay::FOverlaySlot::SetZOrder

Source/Runtime/SlateCore/Private/Widgets/SOverlay.cpp, строка 23 · function

```
void SOverlay::FOverlaySlot::SetZOrder(int32 InZOrder)
```

Границы Ctags · строки 23–108

```
25 Если (SWidget* OwnerWidget = FSlotBase::GetOwnerWidget())
27   Если (ZOrder != InZOrder)
29     Объявляет — TPanelChildren<FOverlaySlot>& OwnerChildren = static_cast<SOverlay*>(OwnerWidget)->Children;
32     Если (InZOrder <= INDEX_NONE)
35       Вызывает check(OwnerChildren.Num() != 0)
37       Объявляет — const FOverlaySlot& LastSlot = OwnerChildren[OwnerChildren.Num() - 1];
38       Если (&LastSlot == this)
40         Завершает вызов без значения
43       Записывает в InZOrder значение LastSlot.GetZOrder() + 1
44       Если (ZOrder == InZOrder)
46         Завершает вызов без значения
50     Объявляет — int32 ChildIndexToMove = 0;
52     Объявляет — bool bFound = false;
53     Объявляет — const int32 ChildrenNum = OwnerChildren.Num();
54     Цикл — for (; ChildIndexToMove < ChildrenNum; ++ChildIndexToMove)
56       Объявляет — const FOverlaySlot& CurSlot = OwnerChildren[ChildIndexToMove];
57       Если (&CurSlot == this)
59         Записывает в bFound значение true
60         Выходит из ближайшего цикла или switch — break;
64     Вызывает check(OwnerChildren.IsValidIndex(ChildIndexToMove) && bFound)
67     Объявляет — int32 ChildIndexDestination = 0;
69     Объявляет — const int32 ChildrenNum = OwnerChildren.Num();
70     Цикл — for (; ChildIndexDestination < ChildrenNum; ++ChildIndexDestination)
72       Объявляет — const FOverlaySlot& CurSlot = OwnerChildren[ChildIndexDestination];
73       Если (InZOrder < CurSlot.GetZOrder() && &CurSlot != this)
76         Выходит из ближайшего цикла или switch — break;
79     Если (ChildIndexDestination >= ChildrenNum)
81       Объявляет — const FOverlaySlot& CurSlot = OwnerChildren[ChildrenNum-1];
82       Если (&CurSlot == this)
85         Записывает в ChildIndexToMove значение ChildIndexDestination
90     Записывает в ZOrder значение InZOrder
92     Если (ChildIndexToMove != ChildIndexDestination)
95       Если (ChildIndexDestination > ChildIndexToMove)
97         Операция — --ChildIndexDestination
99       Вызывает OwnerChildren.Move(ChildIndexToMove, ChildIndexDestination)
103 Иначе
105   Записывает в ZOrder значение InZOrder
106   Вызывает ensureMsgf(false, TEXT("The order of the OverlaySlot could not be set because it's not added to an existing Widget."))
```

<a id="sym-1568249"></a>

## SOverlay::SOverlay

Source/Runtime/SlateCore/Private/Widgets/SOverlay.cpp, строка 111 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS SOverlay::SOverlay()
```

AST · строки 111–116

```
112 Инициализирует — : Children(this, GET_MEMBER_NAME_CHECKED(SOverlay, Children))
114 Вызывает SetCanTick(false)
115 Записывает в bCanSupportFocus значение false
```

<a id="sym-1568250"></a>

## SOverlay::~SOverlay

Source/Runtime/SlateCore/Private/Widgets/SOverlay.cpp, строка 118 · prototype

```
SOverlay::~SOverlay()
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1568251"></a>

## SOverlay::Slot

Source/Runtime/SlateCore/Private/Widgets/SOverlay.cpp, строка 120 · function

```
SOverlay::FOverlaySlot::FSlotArguments SOverlay::Slot(int32 ZOrder)
```

AST · строки 120–123

```
122 Возвращает FOverlaySlot::FSlotArguments(MakeUnique<FOverlaySlot>(ZOrder))
```

<a id="sym-1568252"></a>

## SOverlay::Construct

Source/Runtime/SlateCore/Private/Widgets/SOverlay.cpp, строка 125 · function

```
void SOverlay::Construct(const SOverlay::FArguments & InArgs)
```

AST · строки 125–138

```
131 Объявляет — TArray<FOverlaySlot::FSlotArguments>& SlotArguments = const_cast<TArray<FOverlaySlot::FSlotArguments>&>(InArgs._Slots);
132 Вызывает SlotArguments.StableSort([](const FOverlaySlot::FSlotArguments& A, const FOverlaySlot::FSlotArguments& B) { return A._ZOrder.Get(0) < B._ZOrder.Get(0); })
137 Вызывает Children.AddSlots(MoveTemp(SlotArguments))
```

<a id="sym-1568253"></a>

## SOverlay::Construct::__anonb2d6eb1f0102

Source/Runtime/SlateCore/Private/Widgets/SOverlay.cpp, строка 133 · function

```
SOverlay::Construct::__anonb2d6eb1f0102(const FOverlaySlot::FSlotArguments& A, const FOverlaySlot::FSlotArguments& B)
```

Лямбда AST · строки 133–135

```
132 Захват лямбды — []
134 Возвращает A._ZOrder.Get(0) < B._ZOrder.Get(0)
```

<a id="sym-1568254"></a>

## SOverlay::OnArrangeChildren

Source/Runtime/SlateCore/Private/Widgets/SOverlay.cpp, строка 140 · function

```
void SOverlay::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 140–159

```
142 Цикл — for ( int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex )
144   Объявляет — const FOverlaySlot& CurChild = Children[ChildIndex];
145   Объявляет — const EVisibility ChildVisibility = CurChild.GetWidget()->GetVisibility();
146   Если ( ArrangedChildren.Accepts(ChildVisibility) )
148     Объявляет — const FMargin SlotPadding(LayoutPaddingWithFlow(GSlateFlowDirection, CurChild.GetPadding()));
149     Объявляет — AlignmentArrangeResult XResult = AlignChild<Orient_Horizontal>(GSlateFlowDirection, AllottedGeometry.GetLocalSize().X, CurChild, SlotPadding);
150     Объявляет — AlignmentArrangeResult YResult = AlignChild<Orient_Vertical>(AllottedGeometry.GetLocalSize().Y, CurChild, SlotPadding);
152     Вызывает ArrangedChildren.AddWidget( ChildVisibility, AllottedGeometry.MakeChild( CurChild.GetWidget(), FVector2f(XResult.Size, YResult.Size), FSlateLayoutTransform(FVector2f(XResult.Offset, YResult.Offset)) ) )
```

<a id="sym-1568255"></a>

## SOverlay::ComputeDesiredSize

Source/Runtime/SlateCore/Private/Widgets/SOverlay.cpp, строка 161 · function

```
FVector2D SOverlay::ComputeDesiredSize(float) const
```

AST · строки 161–177

```
163 Объявляет — FVector2D MaxSize(0,0);
164 Цикл — for ( int32 ChildIndex=0; ChildIndex < Children.Num(); ++ChildIndex )
166   Объявляет — const FOverlaySlot& CurSlot = Children[ChildIndex];
167   Объявляет — const EVisibility ChildVisibilty = CurSlot.GetWidget()->GetVisibility();
168   Если ( ChildVisibilty != EVisibility::Collapsed )
170     Объявляет — FVector2f ChildDesiredSize = CurSlot.GetWidget()->GetDesiredSize() + CurSlot.GetPadding().GetDesiredSize();
171     Записывает в MaxSize.X значение FMath::Max( MaxSize.X, ChildDesiredSize.X )
172     Записывает в MaxSize.Y значение FMath::Max( MaxSize.Y, ChildDesiredSize.Y )
176 Возвращает MaxSize
```

<a id="sym-1568256"></a>

## SOverlay::GetChildren

Source/Runtime/SlateCore/Private/Widgets/SOverlay.cpp, строка 179 · function

```
FChildren * SOverlay::GetChildren()
```

Применяет унарный оператор & к Children и возвращает результат.

AST · строки 179–182

```
181 Возвращает &Children
```

<a id="sym-1568257"></a>

## SOverlay::OnPaint

Source/Runtime/SlateCore/Private/Widgets/SOverlay.cpp, строка 184 · function

```
int32 SOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 184–233

```
186 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
189 Вызывает ArrangeChildren(AllottedGeometry, ArrangedChildren)
194 Объявляет — int32 MaxLayerId = LayerId;
195 Объявляет — FPaintArgs NewArgs = Args.WithNewParent(this);
196 Объявляет — const bool bChildrenEnabled = ShouldBeEnabled(bParentEnabled);
199 Цикл — for (int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num(); ++ChildIndex)
201   Объявляет — FArrangedWidget& CurArrangedWidget = ArrangedChildren[ChildIndex];
204   Если (ChildIndex > 0)
206     Операция — MaxLayerId++
209   Объявляет — const int32 CurWidgetsMaxLayerId = CurArrangedWidget.Widget->Paint( NewArgs, CurArrangedWidget.Geometry, MyCullingRect, OutDrawElements, MaxLayerId, InWidgetStyle, bChildrenEnabled);
222   Объявляет — const int32 OverlaySlotPadding = 10;
223   Записывает в MaxLayerId значение CurWidgetsMaxLayerId + FMath::Min(FMath::Max((CurWidgetsMaxLayerId - MaxLayerId) / OverlaySlotPadding, 1) * OverlaySlotPadding,100)
232 Возвращает MaxLayerId
```

<a id="sym-1568258"></a>

## SOverlay::AddSlot

Source/Runtime/SlateCore/Private/Widgets/SOverlay.cpp, строка 235 · function

```
SOverlay::FScopedWidgetSlotArguments SOverlay::AddSlot(int32 ZOrder)
```

AST · строки 235–268

```
237 Объявляет — int32 Index = INDEX_NONE;
238 Если ( ZOrder == INDEX_NONE )
242   Записывает в ZOrder значение (Children.Num() == 0) ? 0 : ( Children[ Children.Num()-1 ].GetZOrder() + 1 )
246 Иначе
249   Объявляет — bool bFoundSlot = false;
250   Объявляет — int32 CurSlotIndex = 0;
251   Цикл — for( ; CurSlotIndex < Children.Num(); ++CurSlotIndex )
253     Объявляет — const FOverlaySlot& CurSlot = Children[ CurSlotIndex ];
254     Если ( ZOrder < CurSlot.GetZOrder() )
257       Записывает в bFoundSlot значение true
258       Выходит из ближайшего цикла или switch — break;
263   Записывает в Index значение CurSlotIndex
266 Объявляет — FScopedWidgetSlotArguments Result {MakeUnique<FOverlaySlot>(ZOrder), this->Children, Index};
267 Возвращает MoveTemp(Result)
```

<a id="sym-1568259"></a>

## SOverlay::HasSlotWithZOrder

Source/Runtime/SlateCore/Private/Widgets/SOverlay.cpp, строка 270 · function

```
bool SOverlay::HasSlotWithZOrder(int32 ZOrder) const
```

AST · строки 270–273

```
272 Возвращает GetChildIndexByZOrder( ZOrder ) != INDEX_NONE
```

<a id="sym-1568260"></a>

## SOverlay::GetChildIndexByZOrder

Source/Runtime/SlateCore/Private/Widgets/SOverlay.cpp, строка 275 · function

```
int32 SOverlay::GetChildIndexByZOrder(int32 ZOrder) const
```

AST · строки 275–286

```
277 Цикл — for( int32 ChildIndex=0; ChildIndex < Children.Num(); ++ChildIndex )
279   Если ( Children[ChildIndex].GetZOrder() == ZOrder )
281     Возвращает ChildIndex
285 Возвращает INDEX_NONE
```

<a id="sym-1568261"></a>

## SOverlay::RemoveSlot

Source/Runtime/SlateCore/Private/Widgets/SOverlay.cpp, строка 288 · function

```
void SOverlay::RemoveSlot(int32 ZOrder)
```

AST · строки 288–309

```
290 Если (ZOrder != INDEX_NONE)
292   Объявляет — const int32 ChildIndex = GetChildIndexByZOrder( ZOrder );
293   Если (ChildIndex != INDEX_NONE)
295     Вызывает Children.RemoveAt( ChildIndex )
296     Завершает вызов без значения
299   Вызывает ensureMsgf(false, TEXT("Could not remove slot. There are no children with ZOrder %d."), ZOrder)
301 Иначе
301   Если (Children.Num() > 0)
303     Вызывает Children.RemoveAt( Children.Num() - 1 )
305   Иначе
307     Вызывает ensureMsgf(false, TEXT("Could not remove slot. There are no slots left."))
```

<a id="sym-1568262"></a>

## SOverlay::ClearChildren

Source/Runtime/SlateCore/Private/Widgets/SOverlay.cpp, строка 311 · function

```
void SOverlay::ClearChildren()
```

Передаёт управление Children.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 311–314

```
313 Вызывает Children.Empty()
```

<a id="sym-1568263"></a>

## SOverlay::GetNumWidgets

Source/Runtime/SlateCore/Private/Widgets/SOverlay.cpp, строка 316 · function

```
int32 SOverlay::GetNumWidgets() const
```

Возвращает результат Children.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–319

```
318 Возвращает Children.Num()
```

<a id="sym-1568264"></a>

## SOverlay::RemoveSlot

Source/Runtime/SlateCore/Private/Widgets/SOverlay.cpp, строка 321 · function

```
bool SOverlay::RemoveSlot(TSharedRef<SWidget> SlotWidget)
```

AST · строки 321–324

```
323 Возвращает Children.Remove(SlotWidget) != INDEX_NONE
```

<a id="sym-1568265"></a>

## SPanel::SPanel

Source/Runtime/SlateCore/Private/Widgets/SPanel.cpp, строка 7 · prototype

```
SPanel::SPanel()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1568266"></a>

## SPanel::~SPanel

Source/Runtime/SlateCore/Private/Widgets/SPanel.cpp, строка 8 · prototype

```
SPanel::~SPanel()
```

Явное объявление · строки 8–8

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1568267"></a>

## SPanel::OnPaint

Source/Runtime/SlateCore/Private/Widgets/SPanel.cpp, строка 10 · function

```
int32 SPanel::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 10–16

```
12 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
13 Вызывает ArrangeChildren(AllottedGeometry, ArrangedChildren)
15 Возвращает PaintArrangedChildren(Args, ArrangedChildren, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-1568268"></a>

## SPanel::PaintArrangedChildren

Source/Runtime/SlateCore/Private/Widgets/SPanel.cpp, строка 18 · function

```
int32 SPanel::PaintArrangedChildren(const FPaintArgs & Args,const FArrangedChildren & ArrangedChildren,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 18–43

```
22 Объявляет — int32 MaxLayerId = LayerId;
24 Объявляет — const FPaintArgs NewArgs = Args.WithNewParent(this);
25 Объявляет — const bool bShouldBeEnabled = ShouldBeEnabled(bParentEnabled);
27 Цикл — for (int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num(); ++ChildIndex)
29   Объявляет — const FArrangedWidget& CurWidget = ArrangedChildren[ChildIndex];
31   Если (!IsChildWidgetCulled(MyCullingRect, CurWidget))
33     Объявляет — const int32 CurWidgetsMaxLayerId = CurWidget.Widget->Paint(NewArgs, CurWidget.Geometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bShouldBeEnabled);
34     Записывает в MaxLayerId значение FMath::Max(MaxLayerId, CurWidgetsMaxLayerId)
36   Иначе
42 Возвращает MaxLayerId
```

<a id="sym-1568269"></a>

## SPanel::SetVisibility

Source/Runtime/SlateCore/Private/Widgets/SPanel.cpp, строка 45 · function

```
void SPanel::SetVisibility(TAttribute<EVisibility> InVisibility)
```

Передаёт управление SWidget::SetVisibility с аргументами InVisibility. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает SWidget::SetVisibility(InVisibility)
```

<a id="sym-1568270"></a>

## DEFINE_STAT

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 63 · prototype

```
DEFINE_STAT(STAT_SlateTotalWidgetsPerFrame)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1568271"></a>

## DEFINE_STAT

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 64 · prototype

```
DEFINE_STAT(STAT_SlateNumPaintedWidgets)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1568272"></a>

## DEFINE_STAT

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 65 · prototype

```
DEFINE_STAT(STAT_SlateNumTickedWidgets)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1568273"></a>

## DEFINE_STAT

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 66 · prototype

```
DEFINE_STAT(STAT_SlateExecuteActiveTimers)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1568274"></a>

## DEFINE_STAT

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 67 · prototype

```
DEFINE_STAT(STAT_SlateTickWidgets)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1568275"></a>

## DEFINE_STAT

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 68 · prototype

```
DEFINE_STAT(STAT_SlatePrepass)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1568276"></a>

## DEFINE_STAT

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 69 · prototype

```
DEFINE_STAT(STAT_SlateTotalWidgets)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1568277"></a>

## DEFINE_STAT

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 70 · prototype

```
DEFINE_STAT(STAT_SlateSWidgetAllocSize)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1568278"></a>

## DEFINE_STAT

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 73 · prototype

```
DEFINE_STAT(STAT_SlateGetMetaData)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1568279"></a>

## TWidgetSparseAnnotation::Find

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 81 · function

```
const AnnotationType * TWidgetSparseAnnotation::Find(const SWidget * Widget)
```

AST · строки 81–85

```
83 Объявляет — FRWScopeLock Lock(RWLock, SLT_ReadOnly);
84 Возвращает AnnotationMap.Find(Widget)
```

<a id="sym-1568280"></a>

## TWidgetSparseAnnotation::FindOrAdd

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 87 · function

```
AnnotationType & TWidgetSparseAnnotation::FindOrAdd(const SWidget * Widget)
```

Границы Ctags · строки 87–91

```
89 Объявляет — FRWScopeLock Lock(RWLock, SLT_Write);
90 Возвращает AnnotationMap.FindOrAdd(Widget)
```

<a id="sym-1568281"></a>

## TWidgetSparseAnnotation::Add

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 93 · function

```
void TWidgetSparseAnnotation::Add(const SWidget * Widget,const AnnotationType & Type)
```

AST · строки 93–97

```
95 Объявляет — FRWScopeLock Lock(RWLock, SLT_Write);
96 Вызывает AnnotationMap.Add(Widget, Type)
```

<a id="sym-1568282"></a>

## TWidgetSparseAnnotation::Remove

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 99 · function

```
void TWidgetSparseAnnotation::Remove(const SWidget * Widget)
```

AST · строки 99–103

```
101 Объявляет — FRWScopeLock Lock(RWLock, SLT_Write);
102 Вызывает AnnotationMap.Remove(Widget)
```

<a id="sym-1568283"></a>

## ClearSparseAnnotationsForWidget

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 114 · function

```
void ClearSparseAnnotationsForWidget(const SWidget * Widget)
```

AST · строки 114–120

```
116 Ветка препроцессора — #if WITH_ACCESSIBILITY
117   Вызывает AccessibleText.Remove(Widget)
118   Вызывает AccessibleSummaryText.Remove(Widget)
```

<a id="sym-1568284"></a>

## SWidget::CreateStatID

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 147 · function

```
void SWidget::CreateStatID() const
```

AST · строки 147–171

```
149 Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST
150   Вызывает SCOPE_CYCLE_COUNTER(STAT_Slate_CreateStatID)
153 Объявляет — const FString LongName = FReflectionMetaData::GetWidgetDebugInfo(this);
155 Ветка препроцессора — #if STATS
156   Записывает в StatID значение FDynamicStats::CreateStatId<FStatGroup_STATGROUP_Slate>(LongName)
157   Ветка препроцессора — #else // ENABLE_STATNAMEDEVENTS
158     Объявляет — const auto& ConversionData = StringCast<PROFILER_CHAR>(*LongName);
159     Объявляет — const int32 NumStorageChars = (ConversionData.Length() + 1);
161     Объявляет — PROFILER_CHAR* StoragePtr = new PROFILER_CHAR[NumStorageChars];
162     Вызывает FMemory::Memcpy(StoragePtr, ConversionData.Get(), NumStorageChars * sizeof(PROFILER_CHAR))
164     Если (FPlatformAtomics::InterlockedCompareExchangePointer((void**)&StatIDStringStorage, StoragePtr, nullptr) != nullptr)
166       Операция — delete[] StoragePtr
169     Записывает в StatID значение TStatId(StatIDStringStorage)
```

<a id="sym-1568285"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 182 · function

```
SLATE_IMPLEMENT_WIDGET(SWidget)
```

Границы Ctags · строки 182–214

```
187 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "Visibility", VisibilityAttribute, EInvalidateWidgetReason::Visibility) .AffectVisibility()
189 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "EnabledState", EnabledStateAttribute, EInvalidateWidgetReason::None)
190 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "Hovered", HoveredAttribute, EInvalidateWidgetReason::None)
191 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "RenderTransform", RenderTransformAttribute, EInvalidateWidgetReason::Layout | EInvalidateWidgetReason::RenderTransform)
192 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "RenderTransformPivot", RenderTransformPivotAttribute, EInvalidateWidgetReason::Layout | EInvalidateWidgetReason::RenderTransform)
194 Ветка препроцессора — #if UE_SLATE_WITH_WIDGET_RENDERING_TRANSFORM_NAN_DIAGNOSTIC
195   Вызывает AttributeInitializer.OverrideOnValueChanged("RenderTransform", FSlateAttributeDescriptor::ECallbackOverrideType::ReplacePrevious , FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateLambda([](SWidget& Widget) { if (Widget.RenderTransformAttribute.Get().IsSet() && Widget.RenderTransformAttribute.Get().GetValue().ContainsNaN()) { logOrEnsureNanError(TEXT("RenderTransform contains NaN")); Widget.RenderTransformAttribute.Set(Widget, TOptional<FSlateRenderTransform>()); } }))
204   Вызывает AttributeInitializer.OverrideOnValueChanged("RenderTransformPivot", FSlateAttributeDescriptor::ECallbackOverrideType::ReplacePrevious , FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateLambda([](SWidget& Widget) { if (Widget.RenderTransformPivotAttribute.Get().ContainsNaN()) { logOrEnsureNanError(TEXT("RenderTransformPivot contains NaN")); Widget.RenderTransformPivotAttribute.Set(Widget, FVector2D::ZeroVector); } }))
```

<a id="sym-1568286"></a>

## SLATE_IMPLEMENT_WIDGET::__anon3718a3810102

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 197 · function

```
SLATE_IMPLEMENT_WIDGET::__anon3718a3810102(SWidget& Widget)
```

Лямбда AST · строки 197–203

```
196 Захват лямбды — []
198 Если (Widget.RenderTransformAttribute.Get().IsSet() && Widget.RenderTransformAttribute.Get().GetValue().ContainsNaN())
200   Вызывает logOrEnsureNanError(TEXT("RenderTransform contains NaN"))
201   Вызывает Widget.RenderTransformAttribute.Set(Widget, TOptional<FSlateRenderTransform>())
```

<a id="sym-1568287"></a>

## SLATE_IMPLEMENT_WIDGET::__anon3718a3810202

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 206 · function

```
SLATE_IMPLEMENT_WIDGET::__anon3718a3810202(SWidget& Widget)
```

Лямбда AST · строки 206–212

```
205 Захват лямбды — []
207 Если (Widget.RenderTransformPivotAttribute.Get().ContainsNaN())
209   Вызывает logOrEnsureNanError(TEXT("RenderTransformPivot contains NaN"))
210   Вызывает Widget.RenderTransformPivotAttribute.Set(Widget, FVector2D::ZeroVector)
```

<a id="sym-1568288"></a>

## SWidget::SWidget

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 216 · function

```
SWidget::SWidget()
```

AST · строки 216–274

```
217 Инициализирует — : bCanSupportFocus(true) , bCanHaveChildren(true) , bClippingProxy(false) , bToolTipForceFieldEnabled(false) , bForceVolatile(false) , bCachedVolatile(false) , bInheritedVolatility(false) , bNeedsPrepass(true) , bHasRegisteredSlateAttribute(false) , bEnabledAttributesUpdate(true) , bIsDeclarativeSyntaxConstructionCompleted(false) , bIsHoveredAttributeSet(false) , bHasActiveTimers(false) , bDesiredSizeSet(false) , bPrepassLayoutScaleMultiplierSet(false) , bIsProjectContent(false) , bIsProjectContentParent(false) , bHasCustomPrepass(false) , bHasRelativeLayoutScale(false) , bVolatilityAlwaysInvalidatesPrepass(false) #if WITH_ACCESSIBILITY , bCanChildrenBeAccessible(true) , AccessibleBehavior(EAccessibleBehavior::NotAccessible) , AccessibleSummaryBehavior(EAccessibleBehavior::Auto) #endif , Clipping(EWidgetClipping::Inherit) , PixelSnappingMethod(EWidgetPixelSnapping::Inherit) , FlowDirectionPreference(EFlowDirectionPreference::Inherit) // Note we are defaulting to tick for backwards compatibility , UpdateFlags(EWidgetUpdateFlags::NeedsTick) , VisibilityAttribute(*this, EVisibility::Visible) , EnabledStateAttribute(*this, true) , HoveredAttribute(*this, false) , PrepassLayoutScaleMultiplierValue(1.0f) , DesiredSize(FVector2f(0.0f, 0.0f)) , RenderTransformPivotAttribute(*this, FVector2D::ZeroVector) , RenderTransformAttribute(*this) , CullingBoundsExtension() , RenderOpacity(1.0f) #if UE_SLATE_WITH_WIDGET_UNIQUE_IDENTIFIER , UniqueIdentifier(++SlateTraceMetaData::UniqueIdGenerator) #endif #if STATS , AllocSize(0) #endif #if ENABLE_STATNAMEDEVENTS , StatIDStringStorage(nullptr)
266 Если (GIsRunning)
268   Вызывает INC_DWORD_STAT(STAT_SlateTotalWidgets)
269   Вызывает INC_DWORD_STAT(STAT_SlateTotalWidgetsPerFrame)
272 Вызывает UE_SLATE_DEBUG_WIDGETLIST_ADD_WIDGET(this)
273 Вызывает UE_TRACE_SLATE_WIDGET_ADDED(this)
```

<a id="sym-1568289"></a>

## SWidget::~SWidget

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 278 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS SWidget::~SWidget()
```

AST · строки 278–337

```
280 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
281   Вызывает UE_CLOGF(Debug_DestroyedTag != 0xDC, LogSlate, Fatal, "The widget is already destroyed.")
282   Записывает в Debug_DestroyedTag значение 0xA3
285 Ветка препроцессора — #if UE_WITH_SLATE_DEBUG_FIND_WIDGET_REFLECTION_METADATA
286   Если (FindWidgetMetaData::FoundWidget == this)
288     Записывает в FindWidgetMetaData::FoundWidget значение nullptr
292 Записывает в bHasRegisteredSlateAttribute значение false
295 Если (FSlateApplicationBase::IsInitialized())
297   Объявляет — FSlateApplicationBase& SlateApplication = FSlateApplicationBase::Get();
298   Если (bHasActiveTimers)
300     Объявляет — TSharedPtr<UE::Slate::FActiveTimersMetaData> ActiveTimersMetaData = GetMetaData<UE::Slate::FActiveTimersMetaData>();
301     Вызывает check(ActiveTimersMetaData)
302     Перебор — for (const TSharedRef<FActiveTimerHandle>& ActiveTimerHandle : ActiveTimersMetaData->ActiveTimers)
304       Вызывает SlateApplication.UnRegisterActiveTimer(ActiveTimerHandle)
308   Ветка препроцессора — #if WITH_ACCESSIBILITY
309     Вызывает SlateApplication.GetAccessibleMessageHandler()->OnWidgetRemoved(this)
312   Вызывает ClearSparseAnnotationsForWidget(this)
316 Если (FSlateInvalidationRoot* InvalidationRoot = FastPathProxyHandle.GetInvalidationRootHandle().GetInvalidationRoot())
318   Вызывает InvalidationRoot->OnWidgetDestroyed(this)
322 Записывает в FastPathProxyHandle значение FWidgetProxyHandle()
326 Вызывает PersistentState.CachedElementHandle.RemoveFromCache()
328 Ветка препроцессора — #if ENABLE_STATNAMEDEVENTS
329   Операция — delete[] StatIDStringStorage
330   Записывает в StatIDStringStorage значение nullptr
333 Вызывает UE_SLATE_DEBUG_WIDGETLIST_REMOVE_WIDGET(this)
334 Вызывает UE_TRACE_SLATE_WIDGET_REMOVED(this)
335 Вызывает DEC_DWORD_STAT(STAT_SlateTotalWidgets)
336 Вызывает DEC_MEMORY_STAT_BY(STAT_SlateSWidgetAllocSize, AllocSize)
```

<a id="sym-1568290"></a>

## SWidget::SWidgetConstruct

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 340 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void SWidget::SWidgetConstruct(const FSlateBaseNamedArgs & Args)
```

AST · строки 340–391

```
342 Вызывает SetEnabled(Args._IsEnabled)
343 Вызывает VisibilityAttribute.Assign(*this, Args._Visibility)
344 Записывает в RenderOpacity значение Args._RenderOpacity
345 Вызывает SetRenderTransform(Args._RenderTransform)
346 Вызывает SetRenderTransformPivot(Args._RenderTransformPivot)
347 Записывает в Tag значение Args._Tag
348 Записывает в bForceVolatile значение Args._ForceVolatile
349 Записывает в Clipping значение Args._Clipping
350 Записывает в FlowDirectionPreference значение Args._FlowDirectionPreference
351 Записывает в bEnabledAttributesUpdate значение Args._EnabledAttributesUpdate
352 Вызывает MetaData.Append(Args.MetaData)
354 Если (Args._ToolTip.IsSet())
357   Вызывает SetToolTip(Args._ToolTip)
359 Иначе
359   Если (Args._ToolTipText.IsSet())
362     Вызывает SetToolTipText(Args._ToolTipText)
365 Если (Args._Cursor.IsSet())
367   Вызывает SetCursor(Args._Cursor)
370 Ветка препроцессора — #if WITH_ACCESSIBILITY
372   Если (Args._AccessibleText.IsSet() || Args._AccessibleParams.IsSet())
374     Объявляет — auto SetAccessibleWidgetData = [this](const FAccessibleWidgetData& AccessibleParams) { SetCanChildrenBeAccessible(AccessibleParams.bCanChildrenBeAccessible); SetAccessibleBehavior(AccessibleParams.AccessibleText.IsSet() ? EAccessibleBehavior::Custom : AccessibleParams.AccessibleBehavior, AccessibleParams.AccessibleText, EAccessibleType::Main); SetAccessibleBehavior(AccessibleParams.AccessibleSummaryText.IsSet() ? EAccessibleBehavior::Custom : AccessibleParams.AccessibleSummaryBehavior, AccessibleParams.AccessibleSummaryText, EAccessibleType::Summary); };
380     Если (Args._AccessibleText.IsSet())
382       Вызывает SetAccessibleWidgetData(FAccessibleWidgetData{ Args._AccessibleText })
384     Иначе
386       Вызывает SetAccessibleWidgetData(Args._AccessibleParams.GetValue())
```

<a id="sym-1568291"></a>

## SWidget::SWidgetConstruct::__anon3718a3810302

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 375 · function

```
SWidget::SWidgetConstruct::__anon3718a3810302(const FAccessibleWidgetData& AccessibleParams)
```

Лямбда AST · строки 375–379

```
374 Захват лямбды — [this]
376 Вызывает SetCanChildrenBeAccessible(AccessibleParams.bCanChildrenBeAccessible)
377 Вызывает SetAccessibleBehavior(AccessibleParams.AccessibleText.IsSet() ? EAccessibleBehavior::Custom : AccessibleParams.AccessibleBehavior, AccessibleParams.AccessibleText, EAccessibleType::Main)
378 Вызывает SetAccessibleBehavior(AccessibleParams.AccessibleSummaryText.IsSet() ? EAccessibleBehavior::Custom : AccessibleParams.AccessibleSummaryBehavior, AccessibleParams.AccessibleSummaryText, EAccessibleType::Summary)
```

<a id="sym-1568292"></a>

## SWidget::OnFocusReceived

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 393 · function

```
FReply SWidget::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–396

```
395 Возвращает FReply::Unhandled()
```

<a id="sym-1568293"></a>

## SWidget::OnFocusLost

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 398 · function

```
void SWidget::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 398–400

```
399 Пустое тело функции.
```

<a id="sym-1568294"></a>

## SWidget::OnFocusChanging

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 402 · function

```
void SWidget::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

AST · строки 402–404

```
403 Пустое тело функции.
```

<a id="sym-1568295"></a>

## SWidget::OnKeyChar

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 406 · function

```
FReply SWidget::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–409

```
408 Возвращает FReply::Unhandled()
```

<a id="sym-1568296"></a>

## SWidget::OnPreviewKeyDown

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 411 · function

```
FReply SWidget::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–414

```
413 Возвращает FReply::Unhandled()
```

<a id="sym-1568297"></a>

## SWidget::OnKeyDown

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 416 · function

```
FReply SWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 416–429

```
418 Если (bCanSupportFocus && SupportsKeyboardFocus())
420   Объявляет — EUINavigation Direction = FSlateApplicationBase::Get().GetNavigationDirectionFromKey(InKeyEvent);
422   Если (Direction != EUINavigation::Invalid)
424     Объявляет — const ENavigationGenesis Genesis = InKeyEvent.GetKey().IsGamepadKey() ? ENavigationGenesis::Controller : ENavigationGenesis::Keyboard;
425     Возвращает FReply::Handled().SetNavigation(Direction, Genesis)
428 Возвращает FReply::Unhandled()
```

<a id="sym-1568298"></a>

## SWidget::OnKeyUp

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 431 · function

```
FReply SWidget::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–434

```
433 Возвращает FReply::Unhandled()
```

<a id="sym-1568299"></a>

## SWidget::OnAnalogValueChanged

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 436 · function

```
FReply SWidget::OnAnalogValueChanged(const FGeometry & MyGeometry,const FAnalogInputEvent & InAnalogInputEvent)
```

AST · строки 436–448

```
438 Если (bCanSupportFocus && SupportsKeyboardFocus())
440   Объявляет — EUINavigation Direction = FSlateApplicationBase::Get().GetNavigationDirectionFromAnalog(InAnalogInputEvent);
442   Если (Direction != EUINavigation::Invalid)
444     Возвращает FReply::Handled().SetNavigation(Direction, ENavigationGenesis::Controller)
447 Возвращает FReply::Unhandled()
```

<a id="sym-1568300"></a>

## SWidget::OnPreviewMouseButtonDown

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 450 · function

```
FReply SWidget::OnPreviewMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–453

```
452 Возвращает FReply::Unhandled()
```

<a id="sym-1568301"></a>

## SWidget::OnMouseButtonDown

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 455 · function

```
FReply SWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 455–465

```
457 Если (TSharedPtr<FSlateMouseEventsMetaData> Data = GetMetaData<FSlateMouseEventsMetaData>())
459   Если (Data->MouseButtonDownHandle.IsBound() )
461     Возвращает Data->MouseButtonDownHandle.Execute(MyGeometry, MouseEvent)
464 Возвращает FReply::Unhandled()
```

<a id="sym-1568302"></a>

## SWidget::OnMouseButtonUp

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 467 · function

```
FReply SWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 467–477

```
469 Если (TSharedPtr<FSlateMouseEventsMetaData> Data = GetMetaData<FSlateMouseEventsMetaData>())
471   Если (Data->MouseButtonUpHandle.IsBound())
473     Возвращает Data->MouseButtonUpHandle.Execute(MyGeometry, MouseEvent)
476 Возвращает FReply::Unhandled()
```

<a id="sym-1568303"></a>

## SWidget::OnMouseMove

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 479 · function

```
FReply SWidget::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 479–489

```
481 Если (TSharedPtr<FSlateMouseEventsMetaData> Data = GetMetaData<FSlateMouseEventsMetaData>())
483   Если (Data->MouseMoveHandle.IsBound())
485     Возвращает Data->MouseMoveHandle.Execute(MyGeometry, MouseEvent)
488 Возвращает FReply::Unhandled()
```

<a id="sym-1568304"></a>

## SWidget::OnMouseButtonDoubleClick

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 491 · function

```
FReply SWidget::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 491–501

```
493 Если (TSharedPtr<FSlateMouseEventsMetaData> Data = GetMetaData<FSlateMouseEventsMetaData>())
495   Если (Data->MouseDoubleClickHandle.IsBound())
497     Возвращает Data->MouseDoubleClickHandle.Execute(MyGeometry, MouseEvent)
500 Возвращает FReply::Unhandled()
```

<a id="sym-1568305"></a>

## SWidget::OnMouseEnter

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 503 · function

```
void SWidget::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 503–518

```
505 Если (!bIsHoveredAttributeSet)
507   Вызывает HoveredAttribute.Set(*this, true)
510 Если (TSharedPtr<FSlateMouseEventsMetaData> Data = GetMetaData<FSlateMouseEventsMetaData>())
512   Если (Data->MouseEnterHandler.IsBound())
515     Вызывает Data->MouseEnterHandler.Execute(MyGeometry, MouseEvent)
```

<a id="sym-1568306"></a>

## SWidget::OnMouseLeave

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 520 · function

```
void SWidget::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 520–535

```
522 Если (!bIsHoveredAttributeSet)
524   Вызывает HoveredAttribute.Set(*this, false)
527 Если (TSharedPtr<FSlateMouseEventsMetaData> Data = GetMetaData<FSlateMouseEventsMetaData>())
529   Если (Data->MouseLeaveHandler.IsBound())
532     Вызывает Data->MouseLeaveHandler.Execute(MouseEvent)
```

<a id="sym-1568307"></a>

## SWidget::OnMouseWheel

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 537 · function

```
FReply SWidget::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–540

```
539 Возвращает FReply::Unhandled()
```

<a id="sym-1568308"></a>

## SWidget::OnCursorQuery

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 542 · function

```
FCursorReply SWidget::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 542–548

```
544 Объявляет — TOptional<EMouseCursor::Type> TheCursor = GetCursor();
545 Возвращает ( TheCursor.IsSet() ) ? FCursorReply::Cursor( TheCursor.GetValue() ) : FCursorReply::Unhandled()
```

<a id="sym-1568309"></a>

## SWidget::OnMapCursor

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 550 · function

```
TOptional<TSharedRef<SWidget>> SWidget::OnMapCursor(const FCursorReply & CursorReply) const
```

AST · строки 550–553

```
552 Возвращает TOptional<TSharedRef<SWidget>>()
```

<a id="sym-1568310"></a>

## SWidget::OnVisualizeTooltip

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 555 · function

```
bool SWidget::OnVisualizeTooltip(const TSharedPtr<SWidget> & TooltipContent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 555–558

```
557 Возвращает false
```

<a id="sym-1568311"></a>

## SWidget::OnVisualizePopup

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 560 · function

```
TSharedPtr<FPopupLayer> SWidget::OnVisualizePopup(const TSharedRef<SWidget> & PopupContent)
```

AST · строки 560–563

```
562 Возвращает TSharedPtr<FPopupLayer>()
```

<a id="sym-1568312"></a>

## SWidget::OnDragDetected

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 565 · function

```
FReply SWidget::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 565–568

```
567 Возвращает FReply::Unhandled()
```

<a id="sym-1568313"></a>

## SWidget::OnDragEnter

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 570 · function

```
void SWidget::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 570–572

```
571 Пустое тело функции.
```

<a id="sym-1568314"></a>

## SWidget::OnDragLeave

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 574 · function

```
void SWidget::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 574–576

```
575 Пустое тело функции.
```

<a id="sym-1568315"></a>

## SWidget::OnDragOver

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 578 · function

```
FReply SWidget::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 578–581

```
580 Возвращает FReply::Unhandled()
```

<a id="sym-1568316"></a>

## SWidget::OnDrop

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 583 · function

```
FReply SWidget::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 583–586

```
585 Возвращает FReply::Unhandled()
```

<a id="sym-1568317"></a>

## SWidget::OnTouchGesture

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 588 · function

```
FReply SWidget::OnTouchGesture(const FGeometry & MyGeometry,const FPointerEvent & GestureEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 588–591

```
590 Возвращает FReply::Unhandled()
```

<a id="sym-1568318"></a>

## SWidget::OnTouchStarted

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 593 · function

```
FReply SWidget::OnTouchStarted(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 593–596

```
595 Возвращает FReply::Unhandled()
```

<a id="sym-1568319"></a>

## SWidget::OnTouchMoved

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 598 · function

```
FReply SWidget::OnTouchMoved(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 598–601

```
600 Возвращает FReply::Unhandled()
```

<a id="sym-1568320"></a>

## SWidget::OnTouchEnded

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 603 · function

```
FReply SWidget::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 603–606

```
605 Возвращает FReply::Unhandled()
```

<a id="sym-1568321"></a>

## SWidget::OnTouchForceChanged

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 608 · function

```
FReply SWidget::OnTouchForceChanged(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 608–611

```
610 Возвращает FReply::Unhandled()
```

<a id="sym-1568322"></a>

## SWidget::OnTouchFirstMove

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 613 · function

```
FReply SWidget::OnTouchFirstMove(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 613–616

```
615 Возвращает FReply::Unhandled()
```

<a id="sym-1568323"></a>

## SWidget::OnMotionDetected

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 618 · function

```
FReply SWidget::OnMotionDetected(const FGeometry & MyGeometry,const FMotionEvent & InMotionEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 618–621

```
620 Возвращает FReply::Unhandled()
```

<a id="sym-1568324"></a>

## SWidget::OnQueryShowFocus

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 623 · function

```
TOptional<bool> SWidget::OnQueryShowFocus(const EFocusCause InFocusCause) const
```

AST · строки 623–626

```
625 Возвращает TOptional<bool>()
```

<a id="sym-1568325"></a>

## SWidget::OnQueryPopupMethod

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 628 · function

```
FPopupMethodReply SWidget::OnQueryPopupMethod() const
```

Возвращает результат FPopupMethodReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 628–631

```
630 Возвращает FPopupMethodReply::Unhandled()
```

<a id="sym-1568326"></a>

## SWidget::TranslateMouseCoordinateForCustomHitTestChild

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 633 · function

```
TOptional<FVirtualPointerPosition> SWidget::TranslateMouseCoordinateForCustomHitTestChild(const SWidget & ChildWidget,const FGeometry & MyGeometry,const FVector2D ScreenSpaceMouseCoordinate,const FVector2D LastScreenSpaceMouseCoordinate) const
```

AST · строки 633–636

```
635 Возвращает TOptional<FVirtualPointerPosition>()
```

<a id="sym-1568327"></a>

## SWidget::OnFinishedPointerInput

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 638 · function

```
void SWidget::OnFinishedPointerInput()
```

AST · строки 638–641

```
639 Пустое тело функции.
```

<a id="sym-1568328"></a>

## SWidget::OnFinishedKeyInput

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 643 · function

```
void SWidget::OnFinishedKeyInput()
```

AST · строки 643–646

```
644 Пустое тело функции.
```

<a id="sym-1568329"></a>

## SWidget::OnNavigation

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 648 · function

```
FNavigationReply SWidget::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

AST · строки 648–651

```
650 Возвращает OnNavigation(MyGeometry, InNavigationEvent.GetNavigationType())
```

<a id="sym-1568330"></a>

## SWidget::OnNavigation

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 653 · function

```
FNavigationReply SWidget::OnNavigation(const FGeometry & MyGeometry,const EUINavigation Type)
```

AST · строки 653–662

```
655 Объявляет — TSharedPtr<FNavigationMetaData> NavigationMetaData = GetMetaData<FNavigationMetaData>();
656 Если (NavigationMetaData.IsValid())
658   Объявляет — TSharedPtr<SWidget> Widget = NavigationMetaData->GetFocusRecipient(Type).Pin();
659   Возвращает FNavigationReply(NavigationMetaData->GetBoundaryRule(Type), Widget, NavigationMetaData->GetFocusDelegate(Type))
661 Возвращает FNavigationReply::Escape()
```

<a id="sym-1568331"></a>

## SWidget::GetWindowZoneOverride

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 664 · function

```
EWindowZone::Type SWidget::GetWindowZoneOverride() const
```

AST · строки 664–668

```
667 Возвращает EWindowZone::Unspecified
```

<a id="sym-1568332"></a>

## SWidget::Tick

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 670 · function

```
void SWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 670–672

```
671 Пустое тело функции.
```

<a id="sym-1568333"></a>

## SWidget::SlatePrepass

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 674 · function

```
void SWidget::SlatePrepass()
```

AST · строки 674–677

```
676 Вызывает SlatePrepass(FSlateApplicationBase::Get().GetApplicationScale())
```

<a id="sym-1568334"></a>

## SWidget::SlatePrepass

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 679 · function

```
void SWidget::SlatePrepass(float InLayoutScaleMultiplier)
```

AST · строки 679–714

```
681 Вызывает UE_SLATE_CRASH_REPORTER_PREPASS_SCOPE(*this)
682 Вызывает SCOPE_CYCLE_COUNTER(STAT_SlatePrepass)
684 Если (!GSlateIsOnFastUpdatePath || bNeedsPrepass)
686   Вызывает LLM_SCOPE_BYNAME("UI/Slate/Prepass")
687   Ветка препроцессора — #if UE_TRACE_ASSET_METADATA_ENABLED
688     Объявляет — FName AssetName = NAME_None;
689     Объявляет — FName ClassName = NAME_None;
690     Объявляет — FName PackageName = NAME_None;
691     Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(AssetMetadataChannel))
693       Объявляет — TSharedPtr<FReflectionMetaData> AssetMetaData = FReflectionMetaData::GetWidgetOrParentMetaData(this);
694       Если (AssetMetaData.IsValid())
696         Если (const UObject* AssetPtr = AssetMetaData->Asset.Get())
698           Записывает в AssetName значение AssetMetaData->Name
699           Записывает в ClassName значение AssetMetaData->Class.Get()->GetFName()
700           Записывает в PackageName значение AssetPtr->GetPackage()->GetFName()
704     Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(PackageName, ELLMTagSet::Assets)
705     Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(ClassName, ELLMTagSet::AssetClasses)
706     Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(AssetName, ClassName, PackageName)
708   Если (HasRegisteredSlateAttribute() && IsAttributesUpdatesEnabled() && !GSlateIsOnFastProcessInvalidation)
710     Вызывает FSlateAttributeMetaData::UpdateAllAttributes(*this, FSlateAttributeMetaData::EInvalidationPermission::AllowInvalidationIfConstructed)
712   Вызывает Prepass_Internal(InLayoutScaleMultiplier)
```

<a id="sym-1568335"></a>

## SWidget::InvalidateChildRemovedFromTree

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 716 · function

```
void SWidget::InvalidateChildRemovedFromTree(SWidget & Child)
```

AST · строки 716–724

```
719 Если (FSlateInvalidationRoot* ChildInvalidationRoot = Child.FastPathProxyHandle.GetInvalidationRootHandle().GetInvalidationRoot())
721   Вызывает SCOPED_NAMED_EVENT(SWidget_InvalidateChildRemovedFromTree, FColor::Red)
722   Вызывает Child.UpdateFastPathWidgetRemoved(ChildInvalidationRoot->GetHittestGrid())
```

<a id="sym-1568336"></a>

## SWidget::GetDesiredSize

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 726 · function

```
UE::Slate::FDeprecateVector2DResult SWidget::GetDesiredSize() const
```

AST · строки 726–729

```
728 Возвращает bDesiredSizeSet ? UE::Slate::FDeprecateVector2DResult(DesiredSize) : FVector2f::ZeroVector
```

<a id="sym-1568337"></a>

## SWidget::AssignParentWidget

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 731 · function

```
void SWidget::AssignParentWidget(TSharedPtr<SWidget> InParent)
```

AST · строки 731–759

```
733 Ветка препроцессора — #if !UE_BUILD_SHIPPING
734   Вызывает ensureMsgf(InParent != SNullWidget::NullWidget, TEXT("The Null Widget can't be anyone's parent."))
735   Вызывает ensureMsgf(this != &SNullWidget::NullWidget.Get(), TEXT("The Null Widget can't have a parent, because a single instance is shared everywhere."))
736   Вызывает ensureMsgf(InParent.IsValid(), TEXT("Are you trying to detatch the parent of a widget?  Use ConditionallyDetatchParentWidget()."))
741 Объявляет — const TSharedPtr<SWidget> PreviousParent = ParentWidgetPtr.Pin();
742 Записывает в ParentWidgetPtr значение InParent
743 Ветка препроцессора — #if WITH_ACCESSIBILITY
744   Если (FSlateApplicationBase::IsInitialized())
746     Вызывает FSlateApplicationBase::Get().GetAccessibleMessageHandler()->MarkDirty()
749 Если (PreviousParent.IsValid())
753   Вызывает PreviousParent->Invalidate(EInvalidateWidgetReason::ChildOrder)
755 Если (InParent.IsValid())
757   Вызывает InParent->Invalidate(EInvalidateWidgetReason::ChildOrder)
```

<a id="sym-1568338"></a>

## SWidget::ConditionallyDetatchParentWidget

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 761 · function

```
bool SWidget::ConditionallyDetatchParentWidget(SWidget * InExpectedParent)
```

AST · строки 761–788

```
763 Ветка препроцессора — #if !UE_BUILD_SHIPPING
764   Вызывает ensureMsgf(this != &SNullWidget::NullWidget.Get(), TEXT("The Null Widget can't have a parent, because a single instance is shared everywhere."))
767 Объявляет — TSharedPtr<SWidget> Parent = ParentWidgetPtr.Pin();
768 Если (Parent.Get() == InExpectedParent)
770   Вызывает ParentWidgetPtr.Reset()
771   Ветка препроцессора — #if WITH_ACCESSIBILITY
772     Если (FSlateApplicationBase::IsInitialized())
774       Вызывает FSlateApplicationBase::Get().GetAccessibleMessageHandler()->MarkDirty()
778   Если (Parent.IsValid())
780     Вызывает Parent->Invalidate(EInvalidateWidgetReason::ChildOrder)
783   Вызывает InvalidateChildRemovedFromTree(*this)
784   Возвращает true
787 Возвращает false
```

<a id="sym-1568339"></a>

## SWidget::UpdateWidgetProxy

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 790 · function

```
void SWidget::UpdateWidgetProxy(int32 NewLayerId,FSlateCachedElementsHandle & CacheHandle)
```

AST · строки 790–832

```
792 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
793   Вызывает check(!CacheHandle.IsValid() || CacheHandle.IsOwnedByWidget(this))
797 Если (PersistentState.CachedElementHandle.IsValid() && PersistentState.CachedElementHandle != CacheHandle)
799   Вызывает ensureMsgf(!CacheHandle.IsValid() , TEXT("Widget '%s' was assigned a new cache handle. This is not expected to happen.") , *FReflectionMetaData::GetWidgetPath(this))
802   Вызывает PersistentState.CachedElementHandle.RemoveFromCache()
804 Записывает в PersistentState.CachedElementHandle значение CacheHandle
805 Записывает в PersistentState.OutgoingLayerId значение NewLayerId
807 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
808   Объявляет — const FSlateInvalidationRoot* InvalidationRoot = FastPathProxyHandle.GetInvalidationRootHandle().GetInvalidationRoot();
809   Если (FastPathProxyHandle.IsValid(this) && InvalidationRoot && !InvalidationRoot->NeedsSlowPath())
811     Объявляет — FWidgetProxy& MyProxy = FastPathProxyHandle.GetProxy();
812     Ветка препроцессора — #if UE_SLATE_WITH_INVALIDATIONWIDGETLIST_DEBUGGING
813       Записывает в MyProxy.bDebug_Updated значение true
815     Вызывает ensureMsgf(MyProxy.Visibility.IsVisibleDirectly() == GetVisibility().IsVisible() || EnumHasAnyFlags(MyProxy.CurrentInvalidateReason, EInvalidateWidgetReason::Visibility) , TEXT("The visibility of the widget '%s' changed during Paint") , *FReflectionMetaData::GetWidgetPath(this))
818     Если (IsVolatile() && !IsVolatileIndirectly())
820       Вызывает ensureMsgf(HasAnyUpdateFlags(EWidgetUpdateFlags::NeedsVolatilePaint) , TEXT("The volatility of the widget '%s' changed during Paint") , *FReflectionMetaData::GetWidgetPath(this))
824     Иначе
826       Вызывает ensureMsgf(!HasAnyUpdateFlags(EWidgetUpdateFlags::NeedsVolatilePaint) , TEXT("The volatility of the widget '%s' changed during Paint") , *FReflectionMetaData::GetWidgetPath(this))
```

<a id="sym-1568340"></a>

## SWidget::SetFastPathSortOrder

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 834 · function

```
void SWidget::SetFastPathSortOrder(const FSlateInvalidationWidgetSortOrder InSortOrder)
```

AST · строки 834–849

```
836 Если (InSortOrder != FastPathProxyHandle.GetWidgetSortOrder())
838   Записывает в FastPathProxyHandle.WidgetSortOrder значение InSortOrder
839   Если (FSlateInvalidationRoot* Root = FastPathProxyHandle.GetInvalidationRootHandle().GetInvalidationRoot())
841     Если (FHittestGrid* HittestGrid = Root->GetHittestGrid())
843       Вызывает HittestGrid->UpdateWidget(this, InSortOrder)
```

<a id="sym-1568341"></a>

## SWidget::SetFastPathProxyHandle

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 851 · function

```
void SWidget::SetFastPathProxyHandle(const FWidgetProxyHandle & Handle,FSlateInvalidationWidgetVisibility InvalidationVisibility,bool bParentVolatile)
```

AST · строки 851–890

```
853 Вызывает check(this != &SNullWidget::NullWidget.Get())
855 Записывает в FastPathProxyHandle значение Handle
856 Если (FSlateInvalidationRoot* Root = FastPathProxyHandle.GetInvalidationRootHandle().GetInvalidationRoot())
858   Если (FHittestGrid* HittestGrid = Root->GetHittestGrid())
860     Вызывает HittestGrid->UpdateWidget(this, Handle.GetWidgetSortOrder())
864 Записывает в bInheritedVolatility значение bParentVolatile
866 Если (!InvalidationVisibility.IsVisible())
868   Вызывает PersistentState.CachedElementHandle.RemoveFromCache()
870   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
871     Если (PersistentState.CachedElementHandle.IsValid())
873       Вызывает check(PersistentState.CachedElementHandle.IsOwnedByWidget(this))
878 Если (IsVolatile() && !IsVolatileIndirectly())
881   Вызывает AddUpdateFlags(EWidgetUpdateFlags::NeedsVolatilePaint)
883 Иначе
885   Если (HasAnyUpdateFlags(EWidgetUpdateFlags::NeedsVolatilePaint))
887     Вызывает RemoveUpdateFlags(EWidgetUpdateFlags::NeedsVolatilePaint)
```

<a id="sym-1568342"></a>

## SWidget::UpdateFastPathVisibility

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 892 · function

```
void SWidget::UpdateFastPathVisibility(FSlateInvalidationWidgetVisibility ParentVisibility,FHittestGrid * ParentHittestGrid)
```

AST · строки 892–918

```
894 Объявляет — const EVisibility CurrentVisibility = GetVisibility();
895 Объявляет — const FSlateInvalidationWidgetVisibility NewVisibility = FSlateInvalidationWidgetVisibility{ ParentVisibility, CurrentVisibility };
897 Объявляет — FHittestGrid* HittestGridToRemoveFrom = ParentHittestGrid;
898 Если (FastPathProxyHandle.IsValid(this))
901   Записывает в HittestGridToRemoveFrom значение FastPathProxyHandle.GetInvalidationRoot_NoCheck()->GetHittestGrid()
902   Объявляет — FWidgetProxy& Proxy = FastPathProxyHandle.GetProxy();
903   Записывает в Proxy.Visibility значение NewVisibility
906 Если (HittestGridToRemoveFrom)
908   Вызывает HittestGridToRemoveFrom->RemoveWidget(this)
911 Вызывает PersistentState.CachedElementHandle.ClearCachedElements()
914 Вызывает GetAllChildren()->ForEachWidget([NewVisibility, HittestGridToRemoveFrom](SWidget& Child) { Child.UpdateFastPathVisibility(NewVisibility, HittestGridToRemoveFrom); })
```

<a id="sym-1568343"></a>

## SWidget::UpdateFastPathVisibility::__anon3718a3810402

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 915 · function

```
SWidget::UpdateFastPathVisibility::__anon3718a3810402(SWidget& Child)
```

Лямбда AST · строки 915–917

```
914 Захват лямбды — [NewVisibility, HittestGridToRemoveFrom]
916 Вызывает Child.UpdateFastPathVisibility(NewVisibility, HittestGridToRemoveFrom)
```

<a id="sym-1568344"></a>

## SWidget::UpdateFastPathWidgetRemoved

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 920 · function

```
void SWidget::UpdateFastPathWidgetRemoved(FHittestGrid * ParentHittestGrid)
```

AST · строки 920–943

```
922 Объявляет — FHittestGrid* HittestGridToRemoveFrom = ParentHittestGrid;
924 Если (FSlateInvalidationRoot* InvalidationRoot = FastPathProxyHandle.GetInvalidationRootHandle().GetInvalidationRoot())
926   Записывает в HittestGridToRemoveFrom значение FastPathProxyHandle.GetInvalidationRoot_NoCheck()->GetHittestGrid()
927   Вызывает InvalidationRoot->OnWidgetDestroyed(this)
929 Записывает в FastPathProxyHandle значение FWidgetProxyHandle()
931 Если (HittestGridToRemoveFrom)
933   Вызывает HittestGridToRemoveFrom->RemoveWidget(this)
936 Вызывает PersistentState.CachedElementHandle.RemoveFromCache()
939 Вызывает GetAllChildren()->ForEachWidget([HittestGridToRemoveFrom](SWidget& Child) { Child.UpdateFastPathWidgetRemoved(HittestGridToRemoveFrom); })
```

<a id="sym-1568345"></a>

## SWidget::UpdateFastPathWidgetRemoved::__anon3718a3810502

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 940 · function

```
SWidget::UpdateFastPathWidgetRemoved::__anon3718a3810502(SWidget& Child)
```

Лямбда AST · строки 940–942

```
939 Захват лямбды — [HittestGridToRemoveFrom]
941 Вызывает Child.UpdateFastPathWidgetRemoved(HittestGridToRemoveFrom)
```

<a id="sym-1568346"></a>

## SWidget::UpdateFastPathVolatility

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 945 · function

```
void SWidget::UpdateFastPathVolatility(bool bParentVolatile)
```

AST · строки 945–964

```
947 Записывает в bInheritedVolatility значение bParentVolatile
949 Если (IsVolatile() && !IsVolatileIndirectly())
951   Вызывает AddUpdateFlags(EWidgetUpdateFlags::NeedsVolatilePaint)
953 Иначе
955   Вызывает AddUpdateFlags(EWidgetUpdateFlags::NeedsRepaint)
956   Вызывает RemoveUpdateFlags(EWidgetUpdateFlags::NeedsVolatilePaint)
959 Объявляет — const bool bNewParentVolatility = bParentVolatile || IsVolatile();
960 Вызывает GetAllChildren()->ForEachWidget([bNewParentVolatility](SWidget& Child) { Child.UpdateFastPathVolatility(bNewParentVolatility); })
```

<a id="sym-1568347"></a>

## SWidget::UpdateFastPathVolatility::__anon3718a3810602

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 961 · function

```
SWidget::UpdateFastPathVolatility::__anon3718a3810602(SWidget& Child)
```

Лямбда AST · строки 961–963

```
960 Захват лямбды — [bNewParentVolatility]
962 Вызывает Child.UpdateFastPathVolatility(bNewParentVolatility)
```

<a id="sym-1568348"></a>

## SWidget::CacheDesiredSize

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 966 · function

```
void SWidget::CacheDesiredSize(float InLayoutScaleMultiplier)
```

AST · строки 966–974

```
968 Ветка препроцессора — #if WITH_VERY_VERBOSE_SLATE_STATS
969   Вызывает SCOPED_NAMED_EVENT(SWidget_CacheDesiredSize, FColor::Red)
973 Вызывает SetDesiredSize(ComputeDesiredSize(InLayoutScaleMultiplier))
```

<a id="sym-1568349"></a>

## SWidget::SupportsKeyboardFocus

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 977 · function

```
bool SWidget::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 977–980

```
979 Возвращает false
```

<a id="sym-1568350"></a>

## SWidget::HasKeyboardFocus

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 982 · function

```
bool SWidget::HasKeyboardFocus() const
```

AST · строки 982–985

```
984 Возвращает (FSlateApplicationBase::Get().GetKeyboardFocusedWidget().Get() == this)
```

<a id="sym-1568351"></a>

## SWidget::HasUserFocus

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 987 · function

```
TOptional<EFocusCause> SWidget::HasUserFocus(int32 UserIndex) const
```

AST · строки 987–990

```
989 Возвращает FSlateApplicationBase::Get().HasUserFocus(SharedThis(this), UserIndex)
```

<a id="sym-1568352"></a>

## SWidget::HasAnyUserFocus

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 992 · function

```
TOptional<EFocusCause> SWidget::HasAnyUserFocus() const
```

AST · строки 992–995

```
994 Возвращает FSlateApplicationBase::Get().HasAnyUserFocus(SharedThis(this))
```

<a id="sym-1568353"></a>

## SWidget::HasUserFocusedDescendants

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 997 · function

```
bool SWidget::HasUserFocusedDescendants(int32 UserIndex) const
```

AST · строки 997–1000

```
999 Возвращает FSlateApplicationBase::Get().HasUserFocusedDescendants(SharedThis(this), UserIndex)
```

<a id="sym-1568354"></a>

## SWidget::HasFocusedDescendants

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1002 · function

```
bool SWidget::HasFocusedDescendants() const
```

AST · строки 1002–1005

```
1004 Возвращает FSlateApplicationBase::Get().HasFocusedDescendants(SharedThis(this))
```

<a id="sym-1568355"></a>

## SWidget::HasAnyUserFocusOrFocusedDescendants

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1007 · function

```
bool SWidget::HasAnyUserFocusOrFocusedDescendants() const
```

AST · строки 1007–1010

```
1009 Возвращает HasAnyUserFocus().IsSet() || HasFocusedDescendants()
```

<a id="sym-1568356"></a>

## SWidget::GetFocusBrush

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1012 · function

```
const FSlateBrush * SWidget::GetFocusBrush() const
```

AST · строки 1012–1015

```
1014 Возвращает FAppStyle::Get().GetBrush("FocusRectangle")
```

<a id="sym-1568357"></a>

## SWidget::HasMouseCapture

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1017 · function

```
bool SWidget::HasMouseCapture() const
```

AST · строки 1017–1020

```
1019 Возвращает FSlateApplicationBase::Get().DoesWidgetHaveMouseCapture(SharedThis(this))
```

<a id="sym-1568358"></a>

## SWidget::HasMouseCaptureByUser

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1022 · function

```
bool SWidget::HasMouseCaptureByUser(int32 UserIndex,TOptional<int32> PointerIndex) const
```

AST · строки 1022–1025

```
1024 Возвращает FSlateApplicationBase::Get().DoesWidgetHaveMouseCaptureByUser(SharedThis(this), UserIndex, PointerIndex)
```

<a id="sym-1568359"></a>

## SWidget::OnMouseCaptureLost

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1027 · function

```
void SWidget::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

AST · строки 1027–1029

```
1028 Пустое тело функции.
```

<a id="sym-1568360"></a>

## SWidget::FindChildGeometries

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1031 · function

```
bool SWidget::FindChildGeometries(const FGeometry & MyGeometry,const TSet<TSharedRef<SWidget>> & WidgetsToFind,TMap<TSharedRef<SWidget>,FArrangedWidget> & OutResult) const
```

AST · строки 1031–1035

```
1033 Вызывает FindChildGeometries_Helper(MyGeometry, WidgetsToFind, OutResult)
1034 Возвращает OutResult.Num() == WidgetsToFind.Num()
```

<a id="sym-1568361"></a>

## SWidget::FindChildGeometries_Helper

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1038 · function

```
void SWidget::FindChildGeometries_Helper(const FGeometry & MyGeometry,const TSet<TSharedRef<SWidget>> & WidgetsToFind,TMap<TSharedRef<SWidget>,FArrangedWidget> & OutResult) const
```

AST · строки 1038–1068

```
1042 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
1043 Вызывает this->ArrangeChildren(MyGeometry, ArrangedChildren)
1044 Объявляет — const int32 NumChildren = ArrangedChildren.Num();
1047 Цикл — for(int32 ChildIndex=0; ChildIndex < NumChildren; ++ChildIndex )
1049   Объявляет — const FArrangedWidget& CurChild = ArrangedChildren[ ChildIndex ];
1051   Если ( WidgetsToFind.Contains(CurChild.Widget) )
1054     Вызывает OutResult.Add( CurChild.Widget, CurChild )
1059 Если ( OutResult.Num() != WidgetsToFind.Num() )
1062   Цикл — for( int32 ChildIndex=0; ChildIndex < NumChildren; ++ChildIndex )
1064     Объявляет — const FArrangedWidget& CurChild = ArrangedChildren[ ChildIndex ];
1065     Вызывает CurChild.Widget->FindChildGeometries_Helper( CurChild.Geometry, WidgetsToFind, OutResult )
```

<a id="sym-1568362"></a>

## SWidget::FindChildGeometry

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1070 · function

```
FGeometry SWidget::FindChildGeometry(const FGeometry & MyGeometry,TSharedRef<SWidget> WidgetToFind) const
```

AST · строки 1070–1082

```
1073 Объявляет — TSet< TSharedRef<SWidget> > WidgetsToFind;
1075 Вызывает WidgetsToFind.Add( WidgetToFind )
1077 Объявляет — TMap<TSharedRef<SWidget>, FArrangedWidget> Result;
1079 Вызывает FindChildGeometries( MyGeometry, WidgetsToFind, Result )
1081 Возвращает Result.FindChecked( WidgetToFind ).Geometry
```

<a id="sym-1568363"></a>

## SWidget::FindChildUnderMouse

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1084 · function

```
int32 SWidget::FindChildUnderMouse(const FArrangedChildren & Children,const FPointerEvent & MouseEvent)
```

AST · строки 1084–1088

```
1086 Объявляет — FVector2f AbsoluteCursorLocation = MouseEvent.GetScreenSpacePosition();
1087 Возвращает SWidget::FindChildUnderPosition( Children, AbsoluteCursorLocation )
```

<a id="sym-1568364"></a>

## SWidget::FindChildUnderPosition

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1090 · function

```
int32 SWidget::FindChildUnderPosition(const FArrangedChildren & Children,const UE::Slate::FDeprecateVector2DParameter & ArrangedSpacePosition)
```

AST · строки 1090–1107

```
1092 Объявляет — const int32 NumChildren = Children.Num();
1093 Цикл — for( int32 ChildIndex=NumChildren-1; ChildIndex >= 0; --ChildIndex )
1095   Объявляет — const FArrangedWidget& Candidate = Children[ChildIndex];
1096   Объявляет — const bool bCandidateUnderCursor = // Candidate is physically under the cursor Candidate.Geometry.IsUnderLocation( ArrangedSpacePosition );
1100   Если (bCandidateUnderCursor)
1102     Возвращает ChildIndex
1106 Возвращает INDEX_NONE
```

<a id="sym-1568365"></a>

## SWidget::ToString

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1109 · function

```
FString SWidget::ToString() const
```

AST · строки 1109–1114

```
1111 Объявляет — TStringBuilder<256> StringBuilder;
1112 Операция — StringBuilder << this->TypeOfWidget << " [" << *this->GetReadableLocation() << "]"
1113 Возвращает FString(StringBuilder)
```

<a id="sym-1568366"></a>

## SWidget::GetTypeAsString

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1116 · function

```
FString SWidget::GetTypeAsString() const
```

Возвращает результат this->TypeOfWidget.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1116–1119

```
1118 Возвращает this->TypeOfWidget.ToString()
```

<a id="sym-1568367"></a>

## SWidget::GetType

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1121 · function

```
FName SWidget::GetType() const
```

AST · строки 1121–1124

```
1123 Возвращает TypeOfWidget
```

<a id="sym-1568368"></a>

## SWidget::GetReadableLocation

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1126 · function

```
FString SWidget::GetReadableLocation() const
```

AST · строки 1126–1135

```
1128 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1129   Объявляет — TStringBuilder<256> StringBuilder;
1130   Операция — StringBuilder << *FPaths::GetCleanFilename(this->CreatedInLocation.GetPlainNameString()) << "(" << this->CreatedInLocation.GetNumber() << ")"
1131   Возвращает FString(StringBuilder)
1132   Ветка препроцессора — #else
1133     Возвращает FString()
```

<a id="sym-1568369"></a>

## SWidget::GetCreatedInLocation

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1137 · function

```
FName SWidget::GetCreatedInLocation() const
```

AST · строки 1137–1144

```
1139 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1140   Возвращает CreatedInLocation
1141   Ветка препроцессора — #else
1142     Возвращает NAME_None
```

<a id="sym-1568370"></a>

## SWidget::GetTag

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1146 · function

```
FName SWidget::GetTag() const
```

AST · строки 1146–1149

```
1148 Возвращает Tag
```

<a id="sym-1568371"></a>

## SWidget::GetForegroundColor

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1151 · function

```
FSlateColor SWidget::GetForegroundColor() const
```

AST · строки 1151–1155

```
1153 Объявляет — static FSlateColor NoColor = FSlateColor::UseForeground();
1154 Возвращает NoColor
```

<a id="sym-1568372"></a>

## SWidget::GetDisabledForegroundColor

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1157 · function

```
FSlateColor SWidget::GetDisabledForegroundColor() const
```

Возвращает результат GetForegroundColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1157–1161

```
1160 Возвращает GetForegroundColor()
```

<a id="sym-1568373"></a>

## SWidget::GetCachedGeometry

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1163 · function

```
const FGeometry & SWidget::GetCachedGeometry() const
```

Возвращает результат GetTickSpaceGeometry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1163–1166

```
1165 Возвращает GetTickSpaceGeometry()
```

<a id="sym-1568374"></a>

## SWidget::GetTickSpaceGeometry

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1168 · function

```
const FGeometry & SWidget::GetTickSpaceGeometry() const
```

Границы Ctags · строки 1168–1171

```
1170 Возвращает PersistentState.DesktopGeometry
```

<a id="sym-1568375"></a>

## SWidget::GetPaintSpaceGeometry

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1173 · function

```
const FGeometry & SWidget::GetPaintSpaceGeometry() const
```

Границы Ctags · строки 1173–1176

```
1175 Возвращает PersistentState.AllottedGeometry
```

<a id="sym-1568376"></a>

## Private::FindOrAddToolTipMetaData

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1180 · function

```
TSharedPtr<FSlateToolTipMetaData> Private::FindOrAddToolTipMetaData(SWidget * Widget)
```

AST · строки 1180–1189

```
1182 Объявляет — TSharedPtr<FSlateToolTipMetaData> Data = Widget->GetMetaData<FSlateToolTipMetaData>();
1183 Если (!Data)
1185   Записывает в Data значение MakeShared<FSlateToolTipMetaData>()
1186   Вызывает Widget->AddMetadata(Data.ToSharedRef())
1188 Возвращает Data
```

<a id="sym-1568377"></a>

## SWidget::SetToolTipText

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1192 · function

```
void SWidget::SetToolTipText(const TAttribute<FText> & ToolTipText)
```

AST · строки 1192–1202

```
1194 Если (ToolTipText.IsSet())
1196   Записывает в Private::FindOrAddToolTipMetaData(this)->ToolTip значение FSlateApplicationBase::Get().MakeToolTip(ToolTipText)
1198 Иначе
1200   Вызывает RemoveMetaData<FSlateToolTipMetaData>()
```

<a id="sym-1568378"></a>

## SWidget::SetToolTipText

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1204 · function

```
void SWidget::SetToolTipText(const FText & ToolTipText)
```

AST · строки 1204–1214

```
1206 Если (!ToolTipText.IsEmptyOrWhitespace())
1208   Записывает в Private::FindOrAddToolTipMetaData(this)->ToolTip значение FSlateApplicationBase::Get().MakeToolTip(ToolTipText)
1210 Иначе
1212   Вызывает RemoveMetaData<FSlateToolTipMetaData>()
```

<a id="sym-1568379"></a>

## SWidget::SetToolTip

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1216 · function

```
void SWidget::SetToolTip(const TAttribute<TSharedPtr<IToolTip>> & InToolTip)
```

AST · строки 1216–1226

```
1218 Если (InToolTip.IsSet())
1220   Записывает в Private::FindOrAddToolTipMetaData(this)->ToolTip значение InToolTip
1222 Иначе
1224   Вызывает RemoveMetaData<FSlateToolTipMetaData>()
```

<a id="sym-1568380"></a>

## SWidget::GetToolTip

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1228 · function

```
TSharedPtr<IToolTip> SWidget::GetToolTip()
```

AST · строки 1228–1235

```
1230 Если (TSharedPtr<FSlateToolTipMetaData> Data = GetMetaData<FSlateToolTipMetaData>())
1232   Возвращает Data->ToolTip.Get()
1234 Возвращает TSharedPtr<IToolTip>()
```

<a id="sym-1568381"></a>

## SWidget::OnToolTipClosing

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1237 · function

```
void SWidget::OnToolTipClosing()
```

AST · строки 1237–1239

```
1238 Пустое тело функции.
```

<a id="sym-1568382"></a>

## SWidget::EnableToolTipForceField

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1241 · function

```
void SWidget::EnableToolTipForceField(const bool bEnableForceField)
```

Выполняет присваивание bToolTipForceFieldEnabled из bEnableForceField. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1241–1244

```
1243 Записывает в bToolTipForceFieldEnabled значение bEnableForceField
```

<a id="sym-1568383"></a>

## SWidget::SetToolTipForceFieldExpansion

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1246 · function

```
void SWidget::SetToolTipForceFieldExpansion(const TAttribute<TOptional<FSlateRect>> & InExpansionRect)
```

AST · строки 1246–1250

```
1248 Объявляет — const TSharedRef<FSlateToolTipForceFieldExpansionMetaData> DefaultMetaData = FindOrAddMetaData<FSlateToolTipForceFieldExpansionMetaData>();
1249 Записывает в DefaultMetaData->Attribute значение InExpansionRect
```

<a id="sym-1568384"></a>

## SWidget::GetToolTipForceFieldExpansion

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1252 · function

```
TOptional<FSlateRect> SWidget::GetToolTipForceFieldExpansion() const
```

AST · строки 1252–1274

```
1254 Объявляет — TOptional<FSlateRect> Result;
1255 Перебор — for (const TSharedRef<FSlateToolTipForceFieldExpansionMetaData>& ExpansionMetaData : GetAllMetaData<FSlateToolTipForceFieldExpansionMetaData>())
1257   Если (ExpansionMetaData->Attribute.IsSet())
1259     Объявляет — TOptional<FSlateRect> SlateRect = ExpansionMetaData->Attribute.Get();
1260     Если (SlateRect.IsSet())
1262       Если (!Result.IsSet())
1264         Записывает в Result значение SlateRect
1266       Иначе
1268         Записывает в Result значение Result->Expand(SlateRect.GetValue())
1273 Возвращает Result
```

<a id="sym-1568385"></a>

## SWidget::IsDirectlyHovered

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1276 · function

```
bool SWidget::IsDirectlyHovered() const
```

AST · строки 1276–1279

```
1278 Возвращает FSlateApplicationBase::Get().IsWidgetDirectlyHovered(SharedThis(this))
```

<a id="sym-1568386"></a>

## SWidget::SetVisibility

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1281 · function

```
void SWidget::SetVisibility(TAttribute<EVisibility> InVisibility)
```

AST · строки 1281–1284

```
1283 Вызывает VisibilityAttribute.Assign(*this, MoveTemp(InVisibility))
```

<a id="sym-1568387"></a>

## SWidget::SetClipping

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1286 · function

```
void SWidget::SetClipping(EWidgetClipping InClipping)
```

AST · строки 1286–1295

```
1288 Если (Clipping != InClipping)
1290   Записывает в Clipping значение InClipping
1291   Вызывает OnClippingChanged()
1293   Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1568388"></a>

## SWidget::SetPixelSnapping

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1297 · function

```
void SWidget::SetPixelSnapping(EWidgetPixelSnapping InPixelSnappingMethod)
```

AST · строки 1297–1304

```
1299 Если (PixelSnappingMethod != InPixelSnappingMethod)
1301   Записывает в PixelSnappingMethod значение InPixelSnappingMethod
1302   Вызывает Invalidate(EInvalidateWidget::Paint)
```

<a id="sym-1568389"></a>

## SWidget::Invalidate

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1306 · function

```
void SWidget::Invalidate(EInvalidateWidgetReason InvalidateReason)
```

AST · строки 1306–1368

```
1308 Вызывает SLATE_CROSS_THREAD_CHECK()
1310 Если (InvalidateReason == EInvalidateWidgetReason::None || !IsConstructed())
1312   Завершает вызов без значения
1315 Вызывает SCOPED_NAMED_EVENT_TEXT("SWidget::Invalidate", FColor::Orange)
1318 Если (EnumHasAnyFlags(InvalidateReason, EInvalidateWidgetReason::Volatility))
1320   Обновляет InvalidateReason операцией |= с EInvalidateWidgetReason::PaintAndVolatility
1323 Если (EnumHasAnyFlags(InvalidateReason, EInvalidateWidgetReason::Prepass))
1325   Вызывает MarkPrepassAsDirty()
1326   Обновляет InvalidateReason операцией |= с EInvalidateWidgetReason::Layout
1329 Если (EnumHasAnyFlags(InvalidateReason, EInvalidateWidgetReason::ChildOrder) || !bPrepassLayoutScaleMultiplierSet)
1331   Вызывает MarkPrepassAsDirty()
1332   Обновляет InvalidateReason операцией |= с EInvalidateWidgetReason::Prepass
1333   Обновляет InvalidateReason операцией |= с EInvalidateWidgetReason::Layout
1336 Ветка препроцессора — #if UE_SLATE_WITH_DYNAMIC_INVALIDATION
1337   Если (EnumHasAnyFlags(InvalidateReason, EInvalidateWidgetReason::ChildOrder))
1340     Вызывает InvalidateCachedSupportsInvalidation()
1345 Объявляет — const bool bVolatilityChanged = EnumHasAnyFlags(InvalidateReason, EInvalidateWidgetReason::Volatility) ? Advanced_InvalidateVolatility() : false;
1346 Если (FastPathProxyHandle.IsValid(this))
1348   Если (bVolatilityChanged)
1350     Вызывает SCOPED_NAMED_EVENT(SWidget_UpdateFastPathVolatility, FColor::Red)
1352     Объявляет — TSharedPtr<SWidget> ParentWidget = GetParentWidget();
1354     Вызывает UpdateFastPathVolatility(ParentWidget.IsValid() ? ParentWidget->IsVolatile() || ParentWidget->IsVolatileIndirectly() : false)
1356     Вызывает ensure(!IsVolatile() || IsVolatileIndirectly() || EnumHasAnyFlags(UpdateFlags, EWidgetUpdateFlags::NeedsVolatilePaint))
1359   Вызывает FastPathProxyHandle.MarkWidgetDirty_NoCheck(InvalidateReason)
1361 Иначе
1363   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1364     Вызывает FSlateDebugging::BroadcastWidgetInvalidate(this, nullptr, InvalidateReason)
1366   Вызывает UE_TRACE_SLATE_WIDGET_INVALIDATED(this, nullptr, InvalidateReason)
```

<a id="sym-1568390"></a>

## SWidget::SetCursor

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1370 · function

```
void SWidget::SetCursor(const TAttribute<TOptional<EMouseCursor::Type>> & InCursor)
```

AST · строки 1370–1387

```
1373 Если (InCursor.IsBound() || InCursor.Get().IsSet())
1375   Объявляет — TSharedPtr<FSlateCursorMetaData> Data = GetMetaData<FSlateCursorMetaData>();
1376   Если (!Data)
1378     Записывает в Data значение MakeShared<FSlateCursorMetaData>()
1379     Вызывает AddMetadata(Data.ToSharedRef())
1381   Записывает в Data->Cursor значение InCursor
1383 Иначе
1385   Вызывает RemoveMetaData<FSlateCursorMetaData>()
```

<a id="sym-1568391"></a>

## SWidget::GetCursor

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1389 · function

```
TOptional<EMouseCursor::Type> SWidget::GetCursor() const
```

AST · строки 1389–1396

```
1391 Если (TSharedPtr<FSlateCursorMetaData> Data = GetMetaData<FSlateCursorMetaData>())
1393   Возвращает Data->Cursor.Get()
1395 Возвращает TOptional<EMouseCursor::Type>()
```

<a id="sym-1568392"></a>

## SWidget::SetDebugInfo

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1398 · function

```
void SWidget::SetDebugInfo(const ANSICHAR * InType,const ANSICHAR * InFile,int32 OnLine,size_t InAllocSize)
```

AST · строки 1398–1413

```
1400 Записывает в TypeOfWidget значение InType
1402 Ветка препроцессора — #if STATS
1403   Записывает в AllocSize значение InAllocSize
1405 Вызывает INC_MEMORY_STAT_BY(STAT_SlateSWidgetAllocSize, AllocSize)
1407 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1408   Записывает в CreatedInLocation значение FName( InFile )
1409   Вызывает CreatedInLocation.SetNumber(OnLine)
1412 Вызывает UE_TRACE_SLATE_WIDGET_DEBUG_INFO(this)
```

<a id="sym-1568393"></a>

## SWidget::OnClippingChanged

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1415 · function

```
void SWidget::OnClippingChanged()
```

AST · строки 1415–1418

```
1416 Пустое тело функции.
```

<a id="sym-1568394"></a>

## SWidget::CalculateCullingAndClippingRules

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1420 · function

```
FSlateRect SWidget::CalculateCullingAndClippingRules(const FGeometry & AllottedGeometry,const FSlateRect & IncomingCullingRect,bool & bClipToBounds,bool & bAlwaysClip,bool & bIntersectClipBounds) const
```

AST · строки 1420–1466

```
1422 Записывает в bClipToBounds значение false
1423 Записывает в bIntersectClipBounds значение true
1424 Записывает в bAlwaysClip значение false
1426 Если (!bClippingProxy)
1428   Выбор ветви — switch (Clipping)
1430     Ветка EWidgetClipping::ClipToBounds
1431       Записывает в bClipToBounds значение true
1432       Выходит из ближайшего цикла или switch — break;
1433     Ветка EWidgetClipping::ClipToBoundsAlways
1434       Записывает в bClipToBounds значение true
1435       Записывает в bAlwaysClip значение true
1436       Выходит из ближайшего цикла или switch — break;
1437     Ветка EWidgetClipping::ClipToBoundsWithoutIntersecting
1438       Записывает в bClipToBounds значение true
1439       Записывает в bIntersectClipBounds значение false
1440       Выходит из ближайшего цикла или switch — break;
1441     Ветка EWidgetClipping::OnDemand
1442       Объявляет — const float OverflowEpsilon = 1.0f;
1443       Объявляет — const FVector2f& CurrentSize = GetDesiredSize();
1444       Объявляет — const FVector2f& LocalSize = AllottedGeometry.GetLocalSize();
1445       Записывает в bClipToBounds значение (CurrentSize.X - OverflowEpsilon) > LocalSize.X || (CurrentSize.Y - OverflowEpsilon) > LocalSize.Y
1448       Выходит из ближайшего цикла или switch — break;
1452 Если (bClipToBounds)
1454   Объявляет — FSlateRect MyCullingRect(AllottedGeometry.GetRenderBoundingRect(CullingBoundsExtension));
1456   Если (bIntersectClipBounds)
1458     Объявляет — bool bClipBoundsOverlapping;
1459     Возвращает IncomingCullingRect.IntersectionWith(MyCullingRect, bClipBoundsOverlapping)
1462   Возвращает MyCullingRect
1465 Возвращает IncomingCullingRect
```

<a id="sym-1568395"></a>

## SWidget::GetHitTestBoundingRect

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1468 · function

```
FSlateRect SWidget::GetHitTestBoundingRect() const
```

AST · строки 1468–1471

```
1470 Возвращает GetPaintSpaceGeometry().GetRenderBoundingRect()
```

<a id="sym-1568396"></a>

## SWidget::Paint

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1473 · function

```
int32 SWidget::Paint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 1473–1781

```
1475 Объявляет — const EWidgetUpdateFlags PreviousUpdateFlag = UpdateFlags;
1478 Объявляет — SWidget* MutableThis = const_cast<SWidget*>(this);
1480 Вызывает INC_DWORD_STAT(STAT_SlateNumPaintedWidgets)
1481 Вызывает UE_TRACE_SCOPED_SLATE_WIDGET_PAINT(this)
1485 Объявляет — bool bClipToBounds, bAlwaysClip, bIntersectClipBounds;
1487 Объявляет — FSlateRect CullingBounds = CalculateCullingAndClippingRules(AllottedGeometry, MyCullingRect, bClipToBounds, bAlwaysClip, bIntersectClipBounds);
1489 Объявляет — FWidgetStyle ContentWidgetStyle = FWidgetStyle(InWidgetStyle) .BlendOpacity(RenderOpacity);
1494 Объявляет — FGeometry DesktopSpaceGeometry = AllottedGeometry;
1495 Вызывает DesktopSpaceGeometry.AppendTransform(FSlateLayoutTransform(Args.GetWindowToDesktopTransform()))
1498 Вызывает UE_TRACE_SCOPED_SLATE_WIDGET_UPDATE(this)
1499 Если (HasAnyUpdateFlags(EWidgetUpdateFlags::NeedsActiveTimerUpdate))
1501   Вызывает SCOPE_CYCLE_COUNTER(STAT_SlateExecuteActiveTimers)
1502   Вызывает MutableThis->ExecuteActiveTimers(Args.GetCurrentTime(), Args.GetDeltaTime())
1505 Если (HasAnyUpdateFlags(EWidgetUpdateFlags::NeedsTick))
1507   Вызывает INC_DWORD_STAT(STAT_SlateNumTickedWidgets)
1509   Вызывает SCOPE_CYCLE_COUNTER(STAT_SlateTickWidgets)
1510   Вызывает SCOPE_CYCLE_SWIDGET(this)
1511   Вызывает MutableThis->Tick(DesktopSpaceGeometry, Args.GetCurrentTime(), Args.GetDeltaTime())
1516 Объявляет — const bool bInheritedHittestability = Args.GetInheritedHittestability();
1517 Объявляет — const bool bOutgoingHittestability = bInheritedHittestability && GetVisibility().AreChildrenHitTestVisible();
1519 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1520   Если (GDebugCulling)
1524     Записывает в bClipToBounds значение false
1528 Объявляет — SWidget* PaintParentPtr = const_cast<SWidget*>(Args.GetPaintParent());
1529 Вызывает ensure(PaintParentPtr != this)
1530 Если (PaintParentPtr)
1532   Записывает в PersistentState.PaintParent значение PaintParentPtr->AsShared()
1534 Иначе
1536   Записывает в PaintParentPtr значение nullptr
1540 Записывает в PersistentState.InitialClipState значение OutDrawElements.GetClippingState()
1541 Записывает в PersistentState.LayerId значение LayerId
1542 Записывает в PersistentState.bParentEnabled значение bParentEnabled
1543 Записывает в PersistentState.bInheritedHittestability значение bInheritedHittestability
1544 Записывает в PersistentState.bDeferredPainting значение Args.GetDeferredPaint()
1545 Записывает в PersistentState.AllottedGeometry значение AllottedGeometry
1546 Записывает в PersistentState.DesktopGeometry значение DesktopSpaceGeometry
1547 Записывает в PersistentState.WidgetStyle значение InWidgetStyle
1548 Записывает в PersistentState.CullingBounds значение MyCullingRect
1549 Записывает в PersistentState.InitialPixelSnappingMethod значение OutDrawElements.GetPixelSnappingMethod()
1551 Объявляет — const int32 IncomingUserIndex = Args.GetHittestGrid().GetUserIndex();
1552 Вызывает ensure(IncomingUserIndex <= std::numeric_limits<int8>::max())
1553 Записывает в PersistentState.IncomingUserIndex значение (int8)IncomingUserIndex
1555 Объявляет — const int32 IncomingSceneIndex = FSlateApplicationBase::Get().GetRenderer()->GetCurrentSceneIndex();
1556 Вызывает ensure(IncomingSceneIndex <= TNumericLimits<int8>::Max())
1557 Записывает в PersistentState.IncomingSceneIndex значение static_cast<int8>(IncomingSceneIndex)
1559 Записывает в PersistentState.IncomingFlowDirection значение GSlateFlowDirection
1560 Вызывает PersistentState.SetIsProjectContent(IsProjectContent())
1562 Объявляет — FPaintArgs UpdatedArgs = Args.WithNewParent(this);
1563 Вызывает UpdatedArgs.SetInheritedHittestability(bOutgoingHittestability)
1565 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1566   Если (FastPathProxyHandle.IsValid(this) && PersistentState.CachedElementHandle.HasCachedElements())
1568     Вызывает ensureMsgf(FastPathProxyHandle.GetProxy().Visibility.IsVisible() , TEXT("The widget '%s' is collapsed or not visible. It should not have Cached Element."), *FReflectionMetaData::GetWidgetDebugInfo(this))
1573 Вызывает OutDrawElements.PushPaintingWidget(*this, LayerId, PersistentState.CachedElementHandle)
1575 Если (bOutgoingHittestability)
1577   Вызывает Args.GetHittestGrid().AddWidget(MutableThis, 0, LayerId, FastPathProxyHandle.GetWidgetSortOrder())
1580 Если (bClipToBounds)
1583   Объявляет — FSlateClippingZone ClippingZone(AllottedGeometry);
1584   Вызывает ClippingZone.SetShouldIntersectParent(bIntersectClipBounds)
1585   Вызывает ClippingZone.SetAlwaysClip(bAlwaysClip)
1586   Вызывает OutDrawElements.PushClip(ClippingZone)
1589 Объявляет — const bool bNewPixelSnappingMethod = PixelSnappingMethod != EWidgetPixelSnapping::Inherit;
1591 Если (bNewPixelSnappingMethod)
1593   Вызывает OutDrawElements.PushPixelSnappingMethod(PixelSnappingMethod)
1596 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1597   Вызывает FSlateDebugging::BeginWidgetPaint.Broadcast(this, UpdatedArgs, AllottedGeometry, CullingBounds, OutDrawElements, LayerId)
1603 Объявляет — TGuardValue<EFlowDirection> FlowGuard(GSlateFlowDirection, ComputeFlowDirection());
1605 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1606   Объявляет — TArray<TWeakPtr<const SWidget>, TInlineAllocator<16>> DebugChildWidgetsToPaint;
1608   Если ((GSlateIsOnFastUpdatePath && GSlateEnsureAllVisibleWidgetsPaint) || GSlateEnsureOutgoingLayerId)
1611     Если (!Advanced_IsInvalidationRoot())
1613       Вызывает MutableThis->GetAllChildren()->ForEachWidget([&DebugChildWidgetsToPaint](const SWidget& Child) { if (Child.GetVisibility().IsVisible()) { DebugChildWidgetsToPaint.Add(Child.AsShared()); } })
1624 Объявляет — int32 NewLayerId = 0;
1626 Вызывает LLM_SCOPE_BYNAME("UI/Slate/OnPaint")
1627 Ветка препроцессора — #if UE_TRACE_ASSET_METADATA_ENABLED
1628   Объявляет — FName AssetName = NAME_None;
1629   Объявляет — FName ClassName = NAME_None;
1630   Объявляет — FName PackageName = NAME_None;
1631   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(AssetMetadataChannel))
1633     Объявляет — TSharedPtr<FReflectionMetaData> AssetMetaData = FReflectionMetaData::GetWidgetOrParentMetaData(this);
1634     Если (AssetMetaData.IsValid())
1636       Если (const UObject* AssetPtr = AssetMetaData->Asset.Get())
1638         Записывает в AssetName значение AssetMetaData->Name
1639         Записывает в ClassName значение AssetMetaData->Class.Get()->GetFName()
1640         Записывает в PackageName значение AssetPtr->GetPackage()->GetFName()
1644   Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(PackageName, ELLMTagSet::Assets)
1645   Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(ClassName, ELLMTagSet::AssetClasses)
1646   Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(AssetName, ClassName, PackageName)
1649 Вызывает OutDrawElements.SetIsInProjectContent(IsProjectContent())
1650 Записывает в NewLayerId значение OnPaint(UpdatedArgs, AllottedGeometry, CullingBounds, OutDrawElements, LayerId, ContentWidgetStyle, bParentEnabled)
1651 Вызывает OutDrawElements.SetIsInProjectContent(false)
1655 Вызывает MutableThis->RemoveUpdateFlags(EWidgetUpdateFlags::NeedsRepaint)
1656 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1657   Вызывает MutableThis->Debug_UpdateLastPaintFrame()
1662 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1663   Если (GSlateIsOnFastUpdatePath && GSlateEnsureAllVisibleWidgetsPaint && !GIntraFrameDebuggingGameThread)
1665     Перебор — for (TWeakPtr<const SWidget>& DebugChildThatShouldHaveBeenPaintedPtr : DebugChildWidgetsToPaint)
1667       Если (TSharedPtr<const SWidget> DebugChild = DebugChildThatShouldHaveBeenPaintedPtr.Pin())
1669         Если (DebugChild->GetVisibility().IsVisible())
1671           Если (DebugChild->Debug_GetLastPaintFrame() != GFrameNumber)
1673             Вызывает ensureAlwaysMsgf(false, TEXT("The widget '%s' was visible, but never painted. This means it was skipped during painting, without alerting the fast path."), *FReflectionMetaData::GetWidgetPath(DebugChild.Get()))
1674             Вызывает CVarSlateEnsureAllVisibleWidgetsPaint->Set(false, CVarSlateEnsureAllVisibleWidgetsPaint->GetFlags())
1678       Иначе
1680         Вызывает CVarSlateEnsureAllVisibleWidgetsPaint->Set(false, CVarSlateEnsureAllVisibleWidgetsPaint->GetFlags())
1681         Вызывает ensureAlwaysMsgf(false, TEXT("A widget was destroyed while painting it's parent. This is not supported by the Invalidation system."))
1686   Если (GSlateEnsureOutgoingLayerId && !GIntraFrameDebuggingGameThread)
1688     Перебор — for (TWeakPtr<const SWidget>& DebugChildWeakPtr : DebugChildWidgetsToPaint)
1690       Если (TSharedPtr<const SWidget> DebugChild = DebugChildWeakPtr.Pin())
1692         Объявляет — const bool bIsChildDeferredPaint = DebugChild->GetPersistentState().bDeferredPainting;
1693         Если (!bIsChildDeferredPaint && DebugChild->GetVisibility().IsVisible() && DebugChild->Debug_GetLastPaintFrame() == GFrameNumber)
1695           Если (NewLayerId < DebugChild->GetPersistentState().OutgoingLayerId)
1697             Вызывает ensureAlwaysMsgf(false, TEXT("The widget '%s' Outgoing Layer Id is bigger than its parent."), *FReflectionMetaData::GetWidgetPath(DebugChild.Get()))
1698             Вызывает CVarSlateEnsureOutgoingLayerId->Set(false, CVarSlateEnsureOutgoingLayerId->GetFlags())
1707 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1708   Вызывает FSlateDebugging::EndWidgetPaint.Broadcast(this, OutDrawElements, NewLayerId)
1710   Если (GShowClipping && bClipToBounds)
1712     Объявляет — FSlateClippingZone ClippingZone(AllottedGeometry);
1714     Объявляет — TArray<FVector2f> Points;
1715     Вызывает Points.Add(FVector2f(ClippingZone.TopLeft))
1716     Вызывает Points.Add(FVector2f(ClippingZone.TopRight))
1717     Вызывает Points.Add(FVector2f(ClippingZone.BottomRight))
1718     Вызывает Points.Add(FVector2f(ClippingZone.BottomLeft))
1719     Вызывает Points.Add(FVector2f(ClippingZone.TopLeft))
1721     Объявляет — const bool bAntiAlias = true;
1722     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, NewLayerId, FPaintGeometry(), MoveTemp(Points), ESlateDrawEffect::None, ClippingZone.IsAxisAligned() ? FLinearColor::Yellow : FLinearColor::Red, bAntiAlias, 2.0f)
1734 Если (bClipToBounds)
1736   Вызывает OutDrawElements.PopClip()
1739 Если (bNewPixelSnappingMethod)
1741   Вызывает OutDrawElements.PopPixelSnappingMethod()
1744 Ветка препроцессора — #if PLATFORM_UI_NEEDS_FOCUS_OUTLINES
1746   Если (bCanSupportFocus && SupportsKeyboardFocus())
1748     Объявляет — bool bShowUserFocus = FSlateApplicationBase::Get().ShowUserFocus(SharedThis(this));
1749     Если (bShowUserFocus)
1751       Объявляет — const FSlateBrush* BrushResource = GetFocusBrush();
1753       Если (BrushResource != nullptr)
1755         Вызывает FSlateDrawElement::MakeBox( OutDrawElements, NewLayerId, AllottedGeometry.ToPaintGeometry(), BrushResource, ESlateDrawEffect::None, BrushResource->GetTint(InWidgetStyle) )
1768 Объявляет — FSlateCachedElementsHandle NewCacheHandle = OutDrawElements.PopPaintingWidget(*this);
1769 Если (OutDrawElements.ShouldResolveDeferred())
1771   Записывает в NewLayerId значение OutDrawElements.PaintDeferred(NewLayerId, MyCullingRect)
1774 Вызывает MutableThis->UpdateWidgetProxy(NewLayerId, NewCacheHandle)
1776 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1777   Вызывает FSlateDebugging::BroadcastWidgetUpdatedByPaint(this, PreviousUpdateFlag)
1780 Возвращает NewLayerId
```

<a id="sym-1568397"></a>

## SWidget::Paint::__anon3718a3810702

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1614 · function

```
SWidget::Paint::__anon3718a3810702(const SWidget& Child)
```

Лямбда AST · строки 1614–1619

```
1613 Захват лямбды — [&DebugChildWidgetsToPaint]
1615 Если (Child.GetVisibility().IsVisible())
1617   Вызывает DebugChildWidgetsToPaint.Add(Child.AsShared())
```

<a id="sym-1568398"></a>

## SWidget::GetRelativeLayoutScale

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1783 · function

```
float SWidget::GetRelativeLayoutScale(int32 ChildIndex,float LayoutScaleMultiplier) const
```

AST · строки 1783–1786

```
1785 Возвращает 1.0f
```

<a id="sym-1568399"></a>

## SWidget::ArrangeChildren

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1788 · function

```
void SWidget::ArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren,bool bUpdateAttributes) const
```

AST · строки 1788–1802

```
1790 Ветка препроцессора — #if WITH_VERY_VERBOSE_SLATE_STATS
1791   Вызывает SCOPED_NAMED_EVENT(SWidget_ArrangeChildren, FColor::Black)
1794 Если (bUpdateAttributes)
1798   Вызывает FSlateAttributeMetaData::UpdateChildrenOnlyVisibilityAttributes(const_cast<SWidget&>(*this), FSlateAttributeMetaData::EInvalidationPermission::DelayInvalidation, false)
1801 Вызывает OnArrangeChildren(AllottedGeometry, ArrangedChildren)
```

<a id="sym-1568400"></a>

## SWidget::Prepass_Internal

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1804 · function

```
void SWidget::Prepass_Internal(float InLayoutScaleMultiplier)
```

AST · строки 1804–1838

```
1806 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1807   Вызывает FSlateDebugging::BeginWidgetPrepass.Broadcast(this)
1810 Записывает в PrepassLayoutScaleMultiplierValue значение InLayoutScaleMultiplier
1811 Записывает в bPrepassLayoutScaleMultiplierSet значение true
1813 Объявляет — bool bShouldPrepassChildren = true;
1814 Если (bHasCustomPrepass)
1816   Записывает в bShouldPrepassChildren значение CustomPrepass(InLayoutScaleMultiplier)
1819 Если (bCanHaveChildren && bShouldPrepassChildren)
1823   Объявляет — FChildren* MyChildren = this->GetChildren();
1824   Объявляет — const int32 NumChildren = MyChildren->Num();
1825   Вызывает Prepass_ChildLoop(InLayoutScaleMultiplier, MyChildren)
1826   Вызывает ensure(NumChildren == MyChildren->Num())
1831 Вызывает CacheDesiredSize(GetPrepassLayoutScaleMultiplier())
1832 Записывает в bNeedsPrepass значение false
1833 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1834   Вызывает Debug_UpdateLastPrepassFrame()
1835   Вызывает FSlateDebugging::EndWidgetPrepass.Broadcast(this)
```

<a id="sym-1568401"></a>

## SWidget::Prepass_ChildLoop

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1840 · function

```
void SWidget::Prepass_ChildLoop(float InLayoutScaleMultiplier,FChildren * MyChildren)
```

AST · строки 1840–1894

```
1842 Объявляет — int32 ChildIndex = 0;
1843 Объявляет — SWidget* Self = this;
1844 Объявляет — auto ForEachPred = [Self, &ChildIndex, InLayoutScaleMultiplier](SWidget& Child) { const bool bUpdateAttributes = Child.HasRegisteredSlateAttribute() && Child.IsAttributesUpdatesEnabled() && !GSlateIsOnFastProcessInvalidation; if (bUpdateAttributes) { FSlateAttributeMetaData::UpdateOnlyVisibilityAttributes(Child, FSlateAttributeMetaData::EInvalidationPermission::AllowInvalidationIfConstructed); } if (Child.GetVisibility() != EVisibility::Collapsed) { if (bUpdateAttributes) { #if WITH_SLATE_DEBUGGING EVisibility PreviousVisibility = Self->GetVisibility(); int32 PreviousAllChildrenNum = Child.GetAllChildren()->Num(); #endif FSlateAttributeMetaData::UpdateExceptVisibilityAttributes(Child, FSlateAttributeMetaData::EInvalidationPermission::AllowInvalidationIfConstructed); #if WITH_SLATE_DEBUGGING ensureMsgf(PreviousVisibility == Self->GetVisibility(), TEXT("The visibility of widget '%s' doesn't match the previous visibility after the attribute update."), *FReflectionMetaData::GetWidgetDebugInfo(Self)); ensureMsgf(PreviousAllChildrenNum == Child.GetAllChildren()->Num(), TEXT("The number of child of widget '%s' doesn't match the previous count after the attribute update."), *FReflectionMetaData::GetWidgetDebugInfo(Self)); #endif } const float ChildLayoutScaleMultiplier = Self->bHasRelativeLayoutScale ? InLayoutScaleMultiplier * Self->GetRelativeLayoutScale(ChildIndex, InLayoutScaleMultiplier) : InLayoutScaleMultiplier; // Inherit project-content status by default. Children can opt out (overwrite) in custom prepass. Child.bIsProjectContent = Self->bIsProjectContent || Self->bIsProjectContentParent; // Recur: Descend down the widget tree. Child.Prepass_Internal(ChildLayoutScaleMultiplier); } else { // If the child widget is collapsed, we need to store the new layout scale it will have when // it is finally visible and invalidate it's prepass so that it gets that when its visibility // is finally invalidated. Child.MarkPrepassAsDirty(); Child.PrepassLayoutScaleMultiplierValue = Self->bHasRelativeLayoutScale ? InLayoutScaleMultiplier * Self->GetRelativeLayoutScale(ChildIndex, InLayoutScaleMultiplier) : InLayoutScaleMultiplier; Child.bPrepassLayoutScaleMultiplierSet = true; } ++ChildIndex; };
1893 Вызывает MyChildren->ForEachWidget(ForEachPred)
```

<a id="sym-1568402"></a>

## SWidget::Prepass_ChildLoop::__anon3718a3810802

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1845 · function

```
SWidget::Prepass_ChildLoop::__anon3718a3810802(SWidget& Child)
```

Лямбда AST · строки 1845–1891

```
1844 Захват лямбды — [Self, &ChildIndex, InLayoutScaleMultiplier]
1846 Объявляет — const bool bUpdateAttributes = Child.HasRegisteredSlateAttribute() && Child.IsAttributesUpdatesEnabled() && !GSlateIsOnFastProcessInvalidation;
1847 Если (bUpdateAttributes)
1849   Вызывает FSlateAttributeMetaData::UpdateOnlyVisibilityAttributes(Child, FSlateAttributeMetaData::EInvalidationPermission::AllowInvalidationIfConstructed)
1852 Если (Child.GetVisibility() != EVisibility::Collapsed)
1854   Если (bUpdateAttributes)
1856     Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1857       Объявляет — EVisibility PreviousVisibility = Self->GetVisibility();
1858       Объявляет — int32 PreviousAllChildrenNum = Child.GetAllChildren()->Num();
1861     Вызывает FSlateAttributeMetaData::UpdateExceptVisibilityAttributes(Child, FSlateAttributeMetaData::EInvalidationPermission::AllowInvalidationIfConstructed)
1863     Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1864       Вызывает ensureMsgf(PreviousVisibility == Self->GetVisibility(), TEXT("The visibility of widget '%s' doesn't match the previous visibility after the attribute update."), *FReflectionMetaData::GetWidgetDebugInfo(Self))
1865       Вызывает ensureMsgf(PreviousAllChildrenNum == Child.GetAllChildren()->Num(), TEXT("The number of child of widget '%s' doesn't match the previous count after the attribute update."), *FReflectionMetaData::GetWidgetDebugInfo(Self))
1869   Объявляет — const float ChildLayoutScaleMultiplier = Self->bHasRelativeLayoutScale ? InLayoutScaleMultiplier * Self->GetRelativeLayoutScale(ChildIndex, InLayoutScaleMultiplier) : InLayoutScaleMultiplier;
1874   Записывает в Child.bIsProjectContent значение Self->bIsProjectContent || Self->bIsProjectContentParent
1877   Вызывает Child.Prepass_Internal(ChildLayoutScaleMultiplier)
1879 Иначе
1884   Вызывает Child.MarkPrepassAsDirty()
1885   Записывает в Child.PrepassLayoutScaleMultiplierValue значение Self->bHasRelativeLayoutScale ? InLayoutScaleMultiplier * Self->GetRelativeLayoutScale(ChildIndex, InLayoutScaleMultiplier) : InLayoutScaleMultiplier
1888   Записывает в Child.bPrepassLayoutScaleMultiplierSet значение true
1890 Операция — ++ChildIndex
```

<a id="sym-1568403"></a>

## SWidget::RegisterActiveTimer

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1896 · function

```
TSharedRef<FActiveTimerHandle> SWidget::RegisterActiveTimer(float TickPeriod,FWidgetActiveTimerDelegate TickFunction)
```

AST · строки 1896–1916

```
1898 Объявляет — TSharedRef<FActiveTimerHandle> ActiveTimerHandle = MakeShared<FActiveTimerHandle>(TickPeriod, TickFunction, FSlateApplicationBase::Get().GetCurrentTime() + TickPeriod);
1899 Вызывает FSlateApplicationBase::Get().RegisterActiveTimer(ActiveTimerHandle)
1901 Если (bHasActiveTimers)
1903   Вызывает GetMetaData<UE::Slate::FActiveTimersMetaData>()->ActiveTimers.Add(ActiveTimerHandle)
1905 Иначе
1907   Объявляет — TSharedRef<UE::Slate::FActiveTimersMetaData> NewActiveTimers = MakeShared<UE::Slate::FActiveTimersMetaData>();
1908   Вызывает NewActiveTimers->ActiveTimers.Add(ActiveTimerHandle)
1909   Вызывает AddMetadata(NewActiveTimers)
1910   Записывает в bHasActiveTimers значение true
1913 Вызывает AddUpdateFlags(EWidgetUpdateFlags::NeedsActiveTimerUpdate)
1915 Возвращает ActiveTimerHandle
```

<a id="sym-1568404"></a>

## SWidget::UnRegisterActiveTimer

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1918 · function

```
void SWidget::UnRegisterActiveTimer(const TSharedRef<FActiveTimerHandle> & ActiveTimerHandle)
```

AST · строки 1918–1936

```
1920 Если (bHasActiveTimers)
1922   Объявляет — TSharedRef<UE::Slate::FActiveTimersMetaData> ActiveTimersMetaData = GetMetaData<UE::Slate::FActiveTimersMetaData>().ToSharedRef();
1923   Вызывает ActiveTimersMetaData->ActiveTimers.RemoveSingle(ActiveTimerHandle)
1924   Если (ActiveTimersMetaData->ActiveTimers.Num() == 0)
1926     Вызывает RemoveMetaData(ActiveTimersMetaData)
1927     Записывает в bHasActiveTimers значение false
1928     Вызывает RemoveUpdateFlags(EWidgetUpdateFlags::NeedsActiveTimerUpdate)
1932 Если (FSlateApplicationBase::IsInitialized())
1934   Вызывает FSlateApplicationBase::Get().UnRegisterActiveTimer(ActiveTimerHandle)
```

<a id="sym-1568405"></a>

## SWidget::ExecuteActiveTimers

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1938 · function

```
void SWidget::ExecuteActiveTimers(double CurrentTime,float DeltaTime)
```

AST · строки 1938–1972

```
1940 Вызывает checkf(bHasActiveTimers, TEXT("The flag EWidgetUpdateFlags::NeedsActiveTimerUpdate should match with the bHasActiveTimers flag"))
1943 Объявляет — TSharedRef<UE::Slate::FActiveTimersMetaData> ActiveTimersMetaData = GetMetaData<UE::Slate::FActiveTimersMetaData>().ToSharedRef();
1944 Цикл — for (int32 Index = 0; Index < ActiveTimersMetaData->ActiveTimers.Num();)
1946   Объявляет — TWeakPtr<FActiveTimerHandle> WeakActiveTimerHandle = ActiveTimersMetaData->ActiveTimers[Index];
1947   Объявляет — EActiveTimerReturnType Result = ActiveTimersMetaData->ActiveTimers[Index]->ExecuteIfPending(CurrentTime, DeltaTime);
1948   Если (Result == EActiveTimerReturnType::Continue)
1950     Операция — ++Index
1952   Иначе
1955     Если (TSharedPtr<FActiveTimerHandle> ActiveTimerHandle = WeakActiveTimerHandle.Pin())
1957       Если (FSlateApplicationBase::IsInitialized())
1959         Вызывает FSlateApplicationBase::Get().UnRegisterActiveTimer(ActiveTimerHandle.ToSharedRef())
1961       Вызывает ActiveTimersMetaData->ActiveTimers.RemoveSingle(ActiveTimerHandle.ToSharedRef())
1966 Если (ActiveTimersMetaData->ActiveTimers.Num() == 0)
1968   Вызывает RemoveMetaData(ActiveTimersMetaData)
1969   Записывает в bHasActiveTimers значение false
1970   Вызывает RemoveUpdateFlags(EWidgetUpdateFlags::NeedsActiveTimerUpdate)
```

<a id="sym-1568406"></a>

## Private::FindOrAddMouseEventsMetaData

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1976 · function

```
TSharedPtr<FSlateMouseEventsMetaData> Private::FindOrAddMouseEventsMetaData(SWidget * Widget)
```

AST · строки 1976–1985

```
1978 Объявляет — TSharedPtr<FSlateMouseEventsMetaData> Data = Widget->GetMetaData<FSlateMouseEventsMetaData>();
1979 Если (!Data)
1981   Записывает в Data значение MakeShared<FSlateMouseEventsMetaData>()
1982   Вызывает Widget->AddMetadata(Data.ToSharedRef())
1984 Возвращает Data
```

<a id="sym-1568407"></a>

## SWidget::SetOnMouseButtonDown

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1988 · function

```
void SWidget::SetOnMouseButtonDown(FPointerEventHandler EventHandler)
```

AST · строки 1988–1991

```
1990 Записывает в Private::FindOrAddMouseEventsMetaData(this)->MouseButtonDownHandle значение EventHandler
```

<a id="sym-1568408"></a>

## SWidget::SetOnMouseButtonUp

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1993 · function

```
void SWidget::SetOnMouseButtonUp(FPointerEventHandler EventHandler)
```

AST · строки 1993–1996

```
1995 Записывает в Private::FindOrAddMouseEventsMetaData(this)->MouseButtonUpHandle значение EventHandler
```

<a id="sym-1568409"></a>

## SWidget::SetOnMouseMove

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 1998 · function

```
void SWidget::SetOnMouseMove(FPointerEventHandler EventHandler)
```

AST · строки 1998–2001

```
2000 Записывает в Private::FindOrAddMouseEventsMetaData(this)->MouseMoveHandle значение EventHandler
```

<a id="sym-1568410"></a>

## SWidget::SetOnMouseDoubleClick

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 2003 · function

```
void SWidget::SetOnMouseDoubleClick(FPointerEventHandler EventHandler)
```

AST · строки 2003–2006

```
2005 Записывает в Private::FindOrAddMouseEventsMetaData(this)->MouseDoubleClickHandle значение EventHandler
```

<a id="sym-1568411"></a>

## SWidget::SetOnMouseEnter

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 2008 · function

```
void SWidget::SetOnMouseEnter(FNoReplyPointerEventHandler EventHandler)
```

AST · строки 2008–2011

```
2010 Записывает в Private::FindOrAddMouseEventsMetaData(this)->MouseEnterHandler значение EventHandler
```

<a id="sym-1568412"></a>

## SWidget::SetOnMouseLeave

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 2013 · function

```
void SWidget::SetOnMouseLeave(FSimpleNoReplyPointerEventHandler EventHandler)
```

AST · строки 2013–2016

```
2015 Записывает в Private::FindOrAddMouseEventsMetaData(this)->MouseLeaveHandler значение EventHandler
```

<a id="sym-1568413"></a>

## SWidget::AddMetadataInternal

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 2018 · function

```
void SWidget::AddMetadataInternal(const TSharedRef<ISlateMetaData> & AddMe)
```

AST · строки 2018–2040

```
2020 Объявляет — int32 Index = MetaData.Add(AddMe);
2021 Вызывает checkf(Index != 0 || !HasRegisteredSlateAttribute(), TEXT("The first slot is reserved for SlateAttribute"))
2023 Ветка препроцессора — #if UE_WITH_SLATE_DEBUG_FIND_WIDGET_REFLECTION_METADATA || UE_SLATE_TRACE_ENABLED
2024   Если (AddMe->IsOfType<FReflectionMetaData>())
2026     Ветка препроцессора — #if UE_WITH_SLATE_DEBUG_FIND_WIDGET_REFLECTION_METADATA
2027       Объявляет — FReflectionMetaData& Reflection = static_cast<FReflectionMetaData&>(AddMe.Get());
2028       Если (Reflection.Name == FindWidgetMetaData::WidgeName && Reflection.Asset.Get() && Reflection.Asset.Get()->GetFName() == FindWidgetMetaData::AssetName)
2030         Записывает в FindWidgetMetaData::FoundWidget значение this
2033     Ветка препроцессора — #if UE_SLATE_TRACE_ENABLED
2034       Вызывает UE_TRACE_SLATE_WIDGET_DEBUG_INFO(this)
2039 Вызывает OnAddedMetadata(AddMe)
```

<a id="sym-1568414"></a>

## SWidget::SupportsInvalidation

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 2044 · function

```
bool SWidget::SupportsInvalidation() const
```

AST · строки 2044–2047

```
2046 Возвращает bSupportsInvalidation
```

<a id="sym-1568415"></a>

## SWidget::SupportsInvalidationRecursive

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 2049 · function

```
bool SWidget::SupportsInvalidationRecursive(EInvalidationStrategy InInvalidationStrategy) const
```

AST · строки 2049–2126

```
2051 Если ((InInvalidationStrategy == EInvalidationStrategy::UseCachedValue) & (CachedSupportsInvalidationRecursive != ECachedInvalidationResult::NeedsRefresh))
2054   Возвращает CachedSupportsInvalidationRecursive == ECachedInvalidationResult::SupportsInvalidation
2057 Если (!SupportsInvalidation())
2059   Вызывает check(CachedSupportsInvalidationRecursive == ECachedInvalidationResult::ClassNotSupportingInvalidation)
2060   Возвращает false
2062 Вызывает check(CachedSupportsInvalidationRecursive != ECachedInvalidationResult::ClassNotSupportingInvalidation)
2065 Объявляет — const ECachedInvalidationResult PreviousCachedValue = CachedSupportsInvalidationRecursive;
2067 Записывает в CachedSupportsInvalidationRecursive значение ECachedInvalidationResult::Refreshing
2069 Объявляет — FChildren* Children = const_cast<SWidget*>(this)->GetAllChildren();
2070 Цикл — for (int32 ChildIndex = 0; ChildIndex < Children->Num(); ++ChildIndex)
2072   Объявляет — const TSharedRef<SWidget> ChildWidget = Children->GetChildAt(ChildIndex);
2073   Если (ChildWidget == SNullWidget::NullWidget)
2075     Переходит к следующей итерации — continue;
2078   Если (!ChildWidget->ParentWidgetPtr.HasSameObject(this))
2081     Записывает в CachedSupportsInvalidationRecursive значение ECachedInvalidationResult::ChildrenNotSupportingInvalidation
2082     Если (ChildWidget->CachedSupportsInvalidationRecursive != ECachedInvalidationResult::ClassNotSupportingInvalidation)
2084       Записывает в ChildWidget->CachedSupportsInvalidationRecursive значение ECachedInvalidationResult::InvalidParent
2086     Выходит из ближайшего цикла или switch — break;
2090   Объявляет — const EInvalidationStrategy Strategy = ChildWidget->CachedSupportsInvalidationRecursive == ECachedInvalidationResult::InvalidParent ? EInvalidationStrategy::RecomputeSelf : EInvalidationStrategy::UseCachedValue;
2093   Если (!ChildWidget->SupportsInvalidationRecursive(Strategy))
2095     Записывает в CachedSupportsInvalidationRecursive значение ECachedInvalidationResult::ChildrenNotSupportingInvalidation
2096     Выходит из ближайшего цикла или switch — break;
2101 Если (CachedSupportsInvalidationRecursive == ECachedInvalidationResult::Refreshing)
2103   Записывает в CachedSupportsInvalidationRecursive значение ECachedInvalidationResult::SupportsInvalidation
2107 Если (CachedSupportsInvalidationRecursive != PreviousCachedValue)
2109   Объявляет — const TSharedPtr<SWidget> ParentWidget = GetParentWidget();
2110   Если (ParentWidget && ParentWidget->CachedSupportsInvalidationRecursive != ECachedInvalidationResult::Refreshing)
2112     Если (CachedSupportsInvalidationRecursive != ECachedInvalidationResult::SupportsInvalidation)
2115       Вызывает ParentWidget->SetSelfAndParentsAsNotSupportingInvalidation()
2117     Иначе
2120       Вызывает ParentWidget->SupportsInvalidationRecursive(EInvalidationStrategy::RecomputeSelf)
2125 Возвращает CachedSupportsInvalidationRecursive == ECachedInvalidationResult::SupportsInvalidation
```

<a id="sym-1568416"></a>

## SWidget::SetSelfAndParentsAsNotSupportingInvalidation

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 2128 · function

```
void SWidget::SetSelfAndParentsAsNotSupportingInvalidation()
```

AST · строки 2128–2145

```
2130 Объявляет — TSharedPtr<SWidget> Widget = (this == &SNullWidget::NullWidget.Get()) ? GetParentWidget() : AsShared();
2131 Цикл с условием — while (Widget)
2135   Если (Widget->CachedSupportsInvalidationRecursive == ECachedInvalidationResult::SupportsInvalidation)
2137     Записывает в Widget->CachedSupportsInvalidationRecursive значение ECachedInvalidationResult::ChildrenNotSupportingInvalidation
2138     Записывает в Widget значение Widget->GetParentWidget()
2140   Иначе
2142     Завершает вызов без значения
```

<a id="sym-1568417"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 2147 · function

```
UE_TRACE_EVENT_BEGIN(Cpu,SWidget_InvalidateCachedSupportsInvalidation,NoSync)
```

Границы Ctags · строки 2147–2186

```
2153 Если (!DoesSharedInstanceExist())
2155   Завершает вызов без значения
2158 Ветка препроцессора — #if UE_SLATE_TRACE_ENABLED
2159   Операция — UE_TRACE_LOG_SCOPED_T(Cpu, SWidget_InvalidateCachedSupportsInvalidation, SlateChannel) << SWidget_InvalidateCachedSupportsInvalidation.CreatedInLocation(*GetCreatedInLocation().ToString())
2163 Объявляет — TSharedPtr<SWidget> Widget = (this == &SNullWidget::NullWidget.Get()) ? GetParentWidget() : AsShared();
2164 Цикл с условием — while (Widget)
2166   Если ((Widget->CachedSupportsInvalidationRecursive == ECachedInvalidationResult::ClassNotSupportingInvalidation) | (Widget->CachedSupportsInvalidationRecursive == ECachedInvalidationResult::NeedsRefresh))
2169     Завершает вызов без значения
2172   Если (GSlateIsOnFastUpdatePath && Widget->Advanced_IsInvalidationRoot())
2174     Если (!Widget->SupportsInvalidationRecursive(EInvalidationStrategy::RecomputeSelf))
2177       Вызывает const_cast<FSlateInvalidationRoot*>(Widget->Advanced_AsInvalidationRoot())->InvalidateRootLayout(this)
2180     Завершает вызов без значения
2183   Записывает в Widget->CachedSupportsInvalidationRecursive значение ECachedInvalidationResult::NeedsRefresh
2184   Записывает в Widget значение Widget->GetParentWidget()
```

<a id="sym-1568418"></a>

## SWidget::SetClassSupportsInvalidation

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 2188 · function

```
void SWidget::SetClassSupportsInvalidation(bool bClassSupportsInvalidation)
```

AST · строки 2188–2193

```
2190 Записывает в bSupportsInvalidation значение bClassSupportsInvalidation
2191 Записывает в CachedSupportsInvalidationRecursive значение bSupportsInvalidation ? ECachedInvalidationResult::NeedsRefresh : ECachedInvalidationResult::ClassNotSupportingInvalidation
```

<a id="sym-1568419"></a>

## SWidget::CreateAccessibleWidget

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 2198 · function

```
TSharedRef<FSlateAccessibleWidget> SWidget::CreateAccessibleWidget()
```

AST · строки 2198–2201

```
2200 Возвращает MakeShareable<FSlateAccessibleWidget>(new FSlateAccessibleWidget(AsShared()))
```

<a id="sym-1568420"></a>

## SWidget::SetAccessibleBehavior

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 2203 · function

```
void SWidget::SetAccessibleBehavior(EAccessibleBehavior InBehavior,const TAttribute<FText> & InText,EAccessibleType AccessibleType)
```

AST · строки 2203–2227

```
2205 Объявляет — EAccessibleBehavior& Behavior = (AccessibleType == EAccessibleType::Main) ? AccessibleBehavior : AccessibleSummaryBehavior;
2207 Если (InBehavior == EAccessibleBehavior::Custom)
2209   Объявляет — TWidgetSparseAnnotation<TAttribute<FText>>& AccessibleTextAnnotation = (AccessibleType == EAccessibleType::Main) ? AccessibleText : AccessibleSummaryText;
2210   Записывает в AccessibleTextAnnotation.FindOrAdd(this) значение InText
2212 Иначе
2212   Если (Behavior == EAccessibleBehavior::Custom)
2214     Объявляет — TWidgetSparseAnnotation<TAttribute<FText>>& AccessibleTextAnnotation = (AccessibleType == EAccessibleType::Main) ? AccessibleText : AccessibleSummaryText;
2215     Вызывает AccessibleTextAnnotation.Remove(this)
2218 Если (Behavior != InBehavior)
2220   Объявляет — const bool bWasAccessible = Behavior != EAccessibleBehavior::NotAccessible;
2221   Записывает в Behavior значение InBehavior
2222   Если (AccessibleType == EAccessibleType::Main && bWasAccessible != (Behavior != EAccessibleBehavior::NotAccessible))
2224     Вызывает FSlateApplicationBase::Get().GetAccessibleMessageHandler()->MarkDirty()
```

<a id="sym-1568421"></a>

## SWidget::SetCanChildrenBeAccessible

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 2229 · function

```
void SWidget::SetCanChildrenBeAccessible(bool InCanChildrenBeAccessible)
```

AST · строки 2229–2236

```
2231 Если (bCanChildrenBeAccessible != InCanChildrenBeAccessible)
2233   Записывает в bCanChildrenBeAccessible значение InCanChildrenBeAccessible
2234   Вызывает FSlateApplicationBase::Get().GetAccessibleMessageHandler()->MarkDirty()
```

<a id="sym-1568422"></a>

## SWidget::GetAccessibleText

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 2238 · function

```
FText SWidget::GetAccessibleText(EAccessibleType AccessibleType) const
```

AST · строки 2238–2289

```
2240 Объявляет — const EAccessibleBehavior Behavior = (AccessibleType == EAccessibleType::Main) ? AccessibleBehavior : AccessibleSummaryBehavior;
2241 Объявляет — const EAccessibleBehavior OtherBehavior = (AccessibleType == EAccessibleType::Main) ? AccessibleSummaryBehavior : AccessibleBehavior;
2243 Выбор ветви — switch (Behavior)
2245   Ветка EAccessibleBehavior::Custom
2247     Объявляет — const TAttribute<FText>* Text = (AccessibleType == EAccessibleType::Main) ? AccessibleText.Find(this) : AccessibleSummaryText.Find(this);
2248     Возвращает Text->Get(FText::GetEmpty())
2250   Ветка EAccessibleBehavior::Summary
2251     Возвращает GetAccessibleSummary()
2252   Ветка EAccessibleBehavior::ToolTip
2255     Если (TSharedPtr<FSlateToolTipMetaData> Data = GetMetaData<FSlateToolTipMetaData>())
2257       Если (TSharedPtr<IToolTip> ToolTip = Data->ToolTip.Get())
2259         Если (ToolTip && !ToolTip->IsEmpty())
2261           Возвращает ToolTip->GetContentWidget()->GetAccessibleText(EAccessibleType::Main)
2265     Выходит из ближайшего цикла или switch — break;
2267   Ветка EAccessibleBehavior::Auto
2272     Объявляет — TOptional<FText> DefaultText = GetDefaultAccessibleText(AccessibleType);
2273     Если (DefaultText.IsSet())
2275       Возвращает DefaultText.GetValue()
2277     Выбор ветви — switch (OtherBehavior)
2279       Ветка EAccessibleBehavior::Custom
2280       Ветка EAccessibleBehavior::ToolTip
2281         Возвращает GetAccessibleText(AccessibleType == EAccessibleType::Main ? EAccessibleType::Summary : EAccessibleType::Main)
2282       Ветка EAccessibleBehavior::NotAccessible
2283       Ветка EAccessibleBehavior::Summary
2284         Возвращает GetAccessibleSummary()
2286     Выходит из ближайшего цикла или switch — break;
2288 Возвращает FText::GetEmpty()
```

<a id="sym-1568423"></a>

## SWidget::GetDefaultAccessibleText

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 2291 · function

```
TOptional<FText> SWidget::GetDefaultAccessibleText(EAccessibleType AccessibleType) const
```

AST · строки 2291–2294

```
2293 Возвращает TOptional<FText>()
```

<a id="sym-1568424"></a>

## SWidget::GetAccessibleSummary

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 2296 · function

```
FText SWidget::GetAccessibleSummary() const
```

AST · строки 2296–2312

```
2298 Объявляет — FTextBuilder Builder;
2299 Объявляет — FChildren* Children = const_cast<SWidget*>(this)->GetChildren();
2300 Если (Children)
2302   Цикл — for (int32 i = 0; i < Children->Num(); ++i)
2304     Объявляет — FText Text = Children->GetChildAt(i)->GetAccessibleText(EAccessibleType::Summary);
2305     Если (!Text.IsEmpty())
2307       Вызывает Builder.AppendLine(Text)
2311 Возвращает Builder.ToText()
```

<a id="sym-1568425"></a>

## SWidget::IsAccessible

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 2314 · function

```
bool SWidget::IsAccessible() const
```

AST · строки 2314–2331

```
2316 Если (AccessibleBehavior == EAccessibleBehavior::NotAccessible)
2318   Возвращает false
2321 Объявляет — TSharedPtr<SWidget> Parent = GetParentWidget();
2322 Цикл с условием — while (Parent.IsValid())
2324   Если (!Parent->CanChildrenBeAccessible())
2326     Возвращает false
2328   Записывает в Parent значение Parent->GetParentWidget()
2330 Возвращает true
```

<a id="sym-1568426"></a>

## SWidget::GetAccessibleBehavior

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 2333 · function

```
EAccessibleBehavior SWidget::GetAccessibleBehavior(EAccessibleType AccessibleType) const
```

AST · строки 2333–2336

```
2335 Возвращает AccessibleType == EAccessibleType::Main ? AccessibleBehavior : AccessibleSummaryBehavior
```

<a id="sym-1568427"></a>

## SWidget::CanChildrenBeAccessible

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 2338 · function

```
bool SWidget::CanChildrenBeAccessible() const
```

AST · строки 2338–2341

```
2340 Возвращает bCanChildrenBeAccessible
```

<a id="sym-1568428"></a>

## SWidget::IsChildWidgetCulled

Source/Runtime/SlateCore/Private/Widgets/SWidget.cpp, строка 2347 · function

```
bool SWidget::IsChildWidgetCulled(const FSlateRect & MyCullingRect,const FArrangedWidget & ArrangedChild) const
```

AST · строки 2347–2392

```
2352 Если (GSlateIsOnFastUpdatePath)
2354   Возвращает false
2364 Объявляет — const FSlateRect CullingRectWithSlack = MyCullingRect.ScaleBy(GCullingSlackFillPercent);
2368 Если (FSlateRect::DoRectanglesIntersect(CullingRectWithSlack, ArrangedChild.Geometry.GetRenderBoundingRect()))
2370   Возвращает false
2379 Если (FSlateRect::DoRectanglesIntersect(CullingRectWithSlack, ArrangedChild.Geometry.GetLayoutBoundingRect()))
2381   Возвращает false
2386 Если (ArrangedChild.Widget->GetClipping() == EWidgetClipping::ClipToBoundsWithoutIntersecting)
2388   Возвращает false
2391 Возвращает true
```

<a id="sym-1568429"></a>

## FOverlayPopupLayer::FOverlayPopupLayer

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 20 · function

```
FOverlayPopupLayer::FOverlayPopupLayer(const TSharedRef<SWindow> & InitHostWindow,const TSharedRef<SWidget> & InitPopupContent,TSharedPtr<SOverlay> InitOverlay)
```

AST · строки 20–29

```
21 Инициализирует — : FPopupLayer(InitHostWindow, InitPopupContent) , HostWindow(InitHostWindow) , Overlay(InitOverlay)
25 Операция — Overlay->AddSlot() [ InitPopupContent ]
```

<a id="sym-1568430"></a>

## FOverlayPopupLayer::Remove

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 31 · function

```
void FOverlayPopupLayer::Remove()
```

AST · строки 31–34

```
33 Вызывает Overlay->RemoveSlot(GetContent())
```

<a id="sym-1568431"></a>

## FOverlayPopupLayer::GetAbsoluteClientRect

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 36 · function

```
FSlateRect FOverlayPopupLayer::GetAbsoluteClientRect()
```

Возвращает результат HostWindow->GetClientRectInScreen без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает HostWindow->GetClientRectInScreen()
```

<a id="sym-1568432"></a>

## SPopupLayer::SLATE_BEGIN_ARGS

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 50 · function

```
SPopupLayer::SLATE_BEGIN_ARGS(SPopupLayer)
```

Выполняет присваивание _Visibility из EVisibility::SelfHitTestInvisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–53

```
52 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1568433"></a>

## SPopupLayer::SLATE_SLOT_ARGUMENT

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 54 · function

```
SPopupLayer::SLATE_SLOT_ARGUMENT(FPopupLayerSlot,Slots)
```

Границы Ctags · строки 54–59

```
59 Пустое тело функции.
```

<a id="sym-1568434"></a>

## SPopupLayer::Construct

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 61 · function

```
void SPopupLayer::Construct(const FArguments & InArgs,const TSharedRef<SWindow> & InWindow)
```

AST · строки 61–68

```
63 Вызывает SetCanTick(false)
65 Записывает в OwnerWindow значение InWindow
67 Вызывает Children.AddSlots(MoveTemp(const_cast<TArray<FPopupLayerSlot::FSlotArguments>&>(InArgs._Slots)))
```

<a id="sym-1568435"></a>

## SPopupLayer::Slot

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 71 · function

```
FPopupLayerSlot::FSlotArguments SPopupLayer::Slot()
```

AST · строки 71–74

```
73 Возвращает FPopupLayerSlot::FSlotArguments(MakeUnique<FPopupLayerSlot>())
```

<a id="sym-1568436"></a>

## SPopupLayer::AddSlot

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 78 · function

```
FScopedWidgetSlotArguments SPopupLayer::AddSlot(int32 InsertAtIndex=INDEX_NONE)
```

AST · строки 78–81

```
80 Возвращает { MakeUnique<FPopupLayerSlot>(), Children, InsertAtIndex }
```

<a id="sym-1568437"></a>

## SPopupLayer::RemoveSlot

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 83 · function

```
void SPopupLayer::RemoveSlot(const TSharedRef<SWidget> & WidgetToRemove)
```

AST · строки 83–94

```
85 Цикл — for( int32 CurSlotIndex = 0; CurSlotIndex < Children.Num(); ++CurSlotIndex )
87   Объявляет — const FPopupLayerSlot& CurSlot = Children[ CurSlotIndex ];
88   Если ( CurSlot.GetWidget() == WidgetToRemove )
90     Вызывает Children.RemoveAt( CurSlotIndex )
91     Завершает вызов без значения
```

<a id="sym-1568438"></a>

## SPopupLayer::OnArrangeChildren

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 112 · function

```
void SPopupLayer::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 112–169

```
115 Если (Children.Num() == 0)
115   Завершает вызов без значения
122 Объявляет — FSlateLayoutTransform ScreenToWindowLocal = (ensure(OwnerWindow.IsValid())) ? Inverse(OwnerWindow.Pin()->GetLocalToScreenTransform()) : FSlateLayoutTransform();
124 Цикл — for ( int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex )
126   Объявляет — const FPopupLayerSlot& CurChild = Children[ChildIndex];
127   Объявляет — const EVisibility ChildVisibility = CurChild.GetWidget()->GetVisibility();
128   Если ( ArrangedChildren.Accepts(ChildVisibility) )
133     Объявляет — const float ChildLocalToScreenScale = CurChild.Scale_Attribute.Get();
134     Объявляет — FVector2D ChildLocalToScreenOffset = CurChild.DesktopPosition_Attribute.Get();
136     Объявляет — const FVector2D ChildSizeChildLocal = FVector2D(UE::Slate::CastToVector2f(CurChild.GetWidget()->GetDesiredSize()));
139     Объявляет — FVector2D ChildSizeScreenspace = TransformVector(ChildLocalToScreenScale, ChildSizeChildLocal);
141     Записывает в ChildSizeScreenspace значение FVector2D( CurChild.WidthOverride_Attribute.IsSet() ? CurChild.WidthOverride_Attribute.Get() : ChildSizeScreenspace.X, CurChild.HeightOverride_Attribute.IsSet() ? CurChild.HeightOverride_Attribute.Get() : ChildSizeScreenspace.Y)
146     Если (CurChild.Clamp_Attribute.Get())
148       Объявляет — const FSlateRect WindowClientRectScreenspace = (ensure(OwnerWindow.IsValid())) ? OwnerWindow.Pin()->GetClientRectInScreen() : FSlateRect();
149       Объявляет — const FVector2D ClampBufferScreenspace = CurChild.ClampBuffer_Attribute.Get();
150       Объявляет — const FSlateRect ClampedWindowClientRectScreenspace = WindowClientRectScreenspace.InsetBy(FMargin(ClampBufferScreenspace.X, ClampBufferScreenspace.Y));
152       Записывает в ChildLocalToScreenOffset.X значение FMath::Max(WindowClientRectScreenspace.Left, ChildLocalToScreenOffset.X - FMath::Max(0.0f, (ChildLocalToScreenOffset.X + ChildSizeScreenspace.X ) - ClampedWindowClientRectScreenspace.Right))
153       Записывает в ChildLocalToScreenOffset.Y значение FMath::Max(WindowClientRectScreenspace.Top, ChildLocalToScreenOffset.Y - FMath::Max(0.0f, (ChildLocalToScreenOffset.Y + ChildSizeScreenspace.Y ) - ClampedWindowClientRectScreenspace.Bottom))
157     Объявляет — const FSlateLayoutTransform ChildLocalToScreen(ChildLocalToScreenScale, UE::Slate::CastToVector2f(ChildLocalToScreenOffset));
159     Объявляет — const FSlateLayoutTransform ChildLocalToWindowLocal = Concatenate(ChildLocalToScreen, ScreenToWindowLocal);
161     Объявляет — const FVector2f ChildSizeLocalspace = TransformVector(Inverse(ChildLocalToScreen), UE::Slate::CastToVector2f(ChildSizeScreenspace));
166     Вызывает ArrangedChildren.AddWidget(AllottedGeometry.MakeChild(CurChild.GetWidget(), ChildSizeLocalspace, ChildLocalToWindowLocal))
```

<a id="sym-1568439"></a>

## SPopupLayer::ComputeDesiredSize

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 171 · function

```
FVector2D SPopupLayer::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 100,100. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает FVector2D(100,100)
```

<a id="sym-1568440"></a>

## SPopupLayer::GetChildren

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 183 · function

```
FChildren * SPopupLayer::GetChildren()
```

Применяет унарный оператор & к Children и возвращает результат.

AST · строки 183–186

```
185 Возвращает &Children
```

<a id="sym-1568441"></a>

## SWindow::GetWindowSizeFromClientSize

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 193 · function

```
UE::Slate::FDeprecateVector2DResult SWindow::GetWindowSizeFromClientSize(UE::Slate::FDeprecateVector2DParameter InClientSize,TOptional<float> DPIScale)
```

AST · строки 193–233

```
197 Если (IsRegularWindow() && !HasOSWindowBorder() && !IsAutosized())
199   Объявляет — const FMargin BorderSize = GetWindowBorderSize();
202   Если (!DPIScale.IsSet())
204     Если (NativeWindow.IsValid())
206       Записывает в DPIScale значение FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(ScreenPosition.X, ScreenPosition.Y)
208     Иначе
210       Записывает в DPIScale значение FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(InitialDesiredScreenPosition.X, InitialDesiredScreenPosition.Y)
215   Если (!(NativeWindow.IsValid() && NativeWindow->IsMaximized()))
217     Обновляет InClientSize.X операцией += с ((BorderSize.Left + BorderSize.Right) * DPIScale.GetValue())
218     Обновляет InClientSize.Y операцией += с ((BorderSize.Bottom + BorderSize.Top) * DPIScale.GetValue())
220   Иначе
222     Обновляет InClientSize.X операцией += с BorderSize.Left + BorderSize.Right
223     Обновляет InClientSize.Y операцией += с BorderSize.Bottom + BorderSize.Top
226   Если (bCreateTitleBar)
228     Обновляет InClientSize.Y операцией += с (SWindowDefs::DefaultTitleBarSize * DPIScale.GetValue())
232 Возвращает InClientSize
```

<a id="sym-1568442"></a>

## SWindow::Construct

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 235 · function

```
void SWindow::Construct(const FArguments & InArgs)
```

AST · строки 235–417

```
237 Вызывает check(InArgs._Style)
238 Записывает в this->Type значение InArgs._Type
239 Записывает в this->Style значение InArgs._Style
240 Записывает в this->WindowBackground значение &InArgs._Style->BackgroundBrush
242 Записывает в this->Title значение InArgs._Title
243 Записывает в this->CloseButtonToolTipText значение InArgs._CloseButtonToolTipText
244 Записывает в this->bDragAnywhere значение InArgs._bDragAnywhere
245 Записывает в this->TransparencySupport значение InArgs._SupportsTransparency.Value
246 Записывает в this->Opacity значение InArgs._InitialOpacity
247 Записывает в this->bInitiallyMaximized значение InArgs._IsInitiallyMaximized
248 Записывает в this->bInitiallyMinimized значение InArgs._IsInitiallyMinimized
249 Записывает в this->SizingRule значение InArgs._SizingRule
250 Записывает в this->bIsPopupWindow значение InArgs._IsPopupWindow
251 Записывает в this->bIsTopmostWindow значение InArgs._IsTopmostWindow
252 Записывает в this->bFocusWhenFirstShown значение InArgs._FocusWhenFirstShown
253 Записывает в this->FocusUserIndex значение InArgs._FocusUserIndex
254 Записывает в this->bHasOSWindowBorder значение InArgs._UseOSWindowBorder
255 Записывает в this->bHasCloseButton значение InArgs._HasCloseButton
256 Записывает в this->bHasMinimizeButton значение InArgs._SupportsMinimize
257 Записывает в this->bHasMaximizeButton значение InArgs._SupportsMaximize
258 Записывает в this->bHasSizingFrame значение !InArgs._IsPopupWindow && InArgs._SizingRule == ESizingRule::UserSized
259 Записывает в this->bShouldPreserveAspectRatio значение InArgs._ShouldPreserveAspectRatio
260 Записывает в this->WindowActivationPolicy значение InArgs._ActivationPolicy
261 Записывает в this->LayoutBorder значение InArgs._LayoutBorder
262 Записывает в this->UserResizeBorder значение InArgs._UserResizeBorder
263 Записывает в this->bVirtualWindow значение false
264 Записывает в this->SizeLimits значение FWindowSizeLimits() .SetMinWidth(InArgs._MinWidth) .SetMinHeight(InArgs._MinHeight) .SetMaxWidth(InArgs._MaxWidth) .SetMaxHeight(InArgs._MaxHeight)
269 Записывает в this->bManualManageDPI значение InArgs._bManualManageDPI
271 Вызывает SetCanTick(false)
274 Записывает в bCreateTitleBar значение InArgs._CreateTitleBar && !bIsPopupWindow && Type != EWindowType::CursorDecorator && !bHasOSWindowBorder
277 Объявляет — FVector2f WindowPosition = InArgs._ScreenPosition;
279 Объявляет — const bool bAnchorWindowWindowPositionTopLeft = FPlatformApplicationMisc::AnchorWindowWindowPositionTopLeft();
280 Если (bAnchorWindowWindowPositionTopLeft)
282   Записывает в WindowPosition.X значение WindowPosition.Y = 0
284 Иначе
284   Если (InArgs._AdjustInitialSizeAndPositionForDPIScale && !WindowPosition.IsZero())
287     Объявляет — const float InitialDPIScale = FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(WindowPosition.X, WindowPosition.Y);
288     Обновляет WindowPosition операцией *= с InitialDPIScale
291 Записывает в AutoCenterRule значение InArgs._AutoCenter
294 Объявляет — FDisplayMetrics DisplayMetrics;
295 Вызывает FSlateApplicationBase::Get().GetCachedDisplayMetrics( DisplayMetrics )
296 Объявляет — const FPlatformRect& VirtualDisplayRect = DisplayMetrics.VirtualDisplayRect;
297 Объявляет — FPlatformRect PrimaryDisplayRect = AutoCenterRule == EAutoCenter::PrimaryWorkArea ? DisplayMetrics.PrimaryDisplayWorkAreaRect : DisplayMetrics.GetMonitorWorkAreaFromPoint(FVector2d(WindowPosition));
299 Если (PrimaryDisplayRect == FPlatformRect(0, 0, 0, 0))
302   Записывает в PrimaryDisplayRect значение VirtualDisplayRect
307 Если ( bIsPopupWindow )
309   Если ( !SizeLimits.GetMaxWidth().IsSet() )
311     Вызывает SizeLimits.SetMaxWidth(static_cast<float>(PrimaryDisplayRect.Right - PrimaryDisplayRect.Left))
313   Если ( !SizeLimits.GetMaxHeight().IsSet() )
315     Вызывает SizeLimits.SetMaxHeight(static_cast<float>(PrimaryDisplayRect.Bottom - PrimaryDisplayRect.Top))
321 Если ( AutoCenterRule == EAutoCenter::None && InArgs._SaneWindowPlacement )
325   Если (WindowPosition.X < VirtualDisplayRect.Left || WindowPosition.X >= VirtualDisplayRect.Right || WindowPosition.Y < VirtualDisplayRect.Top || WindowPosition.Y >= VirtualDisplayRect.Bottom)
330     Записывает в AutoCenterRule значение EAutoCenter::PreferredWorkArea
334 Объявляет — FSlateRect AutoCenterRect(0, 0, 0, 0);
335 Объявляет — float DPIScale = 1.0f;
336 Если (bAnchorWindowWindowPositionTopLeft)
338   Записывает в WindowPosition.X значение WindowPosition.Y = 0
339   Записывает в DPIScale значение FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(WindowPosition.X, WindowPosition.Y)
341 Иначе
341   Если (AutoCenterRule != EAutoCenter::None)
343     Выбор ветви — switch( AutoCenterRule )
345       Ветка default
346       Ветка EAutoCenter::PrimaryWorkArea
347         Записывает в AutoCenterRect значение FSlateRect( (float)PrimaryDisplayRect.Left, (float)PrimaryDisplayRect.Top, (float)PrimaryDisplayRect.Right, (float)PrimaryDisplayRect.Bottom )
352         Выходит из ближайшего цикла или switch — break;
353       Ветка EAutoCenter::PreferredWorkArea
354         Записывает в AutoCenterRect значение FSlateApplicationBase::Get().GetPreferredWorkArea()
355         Выходит из ближайшего цикла или switch — break;
357     Записывает в DPIScale значение FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(AutoCenterRect.Left, AutoCenterRect.Top)
359   Иначе
361     Записывает в DPIScale значение FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(WindowPosition.X, WindowPosition.Y)
365 Объявляет — const FVector2f DPIScaledClientSize = InArgs._AdjustInitialSizeAndPositionForDPIScale ? InArgs._ClientSize * DPIScale: FVector2f(InArgs._ClientSize);
366 Объявляет — FVector2f WindowSize = GetWindowSizeFromClientSize(DPIScaledClientSize, DPIScale);
370 Если (AutoCenterRule == EAutoCenter::None || bAnchorWindowWindowPositionTopLeft)
372   Если (InArgs._SaneWindowPlacement)
374     Объявляет — float PrimaryWidthPadding = static_cast<float>(DisplayMetrics.PrimaryDisplayWidth - (PrimaryDisplayRect.Right - PrimaryDisplayRect.Left));
376     Объявляет — float PrimaryHeightPadding = static_cast<float>(DisplayMetrics.PrimaryDisplayHeight - (PrimaryDisplayRect.Bottom - PrimaryDisplayRect.Top));
379     Объявляет — float VirtualWidth = static_cast<float>(VirtualDisplayRect.Right - VirtualDisplayRect.Left);
380     Объявляет — float VirtualHeight = static_cast<float>(VirtualDisplayRect.Bottom - VirtualDisplayRect.Top);
383     Записывает в WindowSize.X значение FMath::Clamp(WindowSize.X, 0.0f, VirtualWidth - PrimaryWidthPadding)
384     Записывает в WindowSize.Y значение FMath::Clamp(WindowSize.Y, 0.0f, VirtualHeight - PrimaryHeightPadding)
387 Иначе
389   Если (InArgs._SaneWindowPlacement)
392     Записывает в WindowSize.X значение FMath::Min(WindowSize.X, AutoCenterRect.GetSize().X)
393     Записывает в WindowSize.Y значение FMath::Min(WindowSize.Y, AutoCenterRect.GetSize().Y)
397   Объявляет — const FVector2f DisplayTopLeft( AutoCenterRect.Left, AutoCenterRect.Top );
398   Объявляет — const FVector2f DisplaySize( AutoCenterRect.Right - AutoCenterRect.Left, AutoCenterRect.Bottom - AutoCenterRect.Top );
400   Записывает в WindowPosition значение DisplayTopLeft + (DisplaySize - WindowSize) * 0.5f
403   Записывает в WindowPosition.X значение FMath::Max(WindowPosition.X, AutoCenterRect.Left)
404   Записывает в WindowPosition.Y значение FMath::Max(WindowPosition.Y, AutoCenterRect.Top)
407 Записывает в this->InitialDesiredScreenPosition значение WindowPosition
408 Записывает в this->InitialDesiredSize значение WindowSize
410 Вызывает FSlateApplicationBase::Get().OnGlobalInvalidationToggled().AddSP(this, &SWindow::OnGlobalInvalidationToggled)
413 Вызывает ResizeWindowSize(WindowSize)
415 Вызывает this->ConstructWindowInternals()
416 Вызывает this->SetContent( InArgs._Content.Widget )
```

<a id="sym-1568443"></a>

## SWindow::MakeNotificationWindow

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 420 · function

```
TSharedRef<SWindow> SWindow::MakeNotificationWindow()
```

AST · строки 420–442

```
422 Объявляет — TSharedRef<SWindow> NewWindow = SNew(SWindow) .Style(FAppStyle::Get(), "NotificationWindow") .Type( EWindowType::Notification ) .SupportsMaximize( false ) .SupportsMinimize( false ) .IsPopupWindow( true ) .CreateTitleBar( false ) .SizingRule( ESizingRule::Autosized ) .SupportsTransparency( EWindowTransparency::PerWindow ) .InitialOpacity( 0.0f ) .FocusWhenFirstShown( false ) .ActivationPolicy( EWindowActivationPolicy::Never );
437 Записывает в NewWindow->bSizeWillChangeOften значение true
438 Записывает в NewWindow->ExpectedMaxWidth значение 1024
439 Записывает в NewWindow->ExpectedMaxHeight значение 256
441 Возвращает NewWindow
```

<a id="sym-1568444"></a>

## SWindow::MakeToolTipWindow

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 445 · function

```
TSharedRef<SWindow> SWindow::MakeToolTipWindow()
```

AST · строки 445–464

```
447 Объявляет — TSharedRef<SWindow> NewWindow = SNew( SWindow ) .Type( EWindowType::ToolTip ) .IsPopupWindow( true ) .IsTopmostWindow(true) .AdjustInitialSizeAndPositionForDPIScale(false) .SizingRule(ESizingRule::Autosized) .SupportsTransparency( EWindowTransparency::PerWindow ) .FocusWhenFirstShown( false ) .ActivationPolicy( EWindowActivationPolicy::Never );
456 Записывает в NewWindow->Opacity значение 0.0f
459 Записывает в NewWindow->bSizeWillChangeOften значение true
460 Записывает в NewWindow->ExpectedMaxWidth значение 512
461 Записывает в NewWindow->ExpectedMaxHeight значение 256
463 Возвращает NewWindow
```

<a id="sym-1568445"></a>

## SWindow::MakeCursorDecorator

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 467 · function

```
TSharedRef<SWindow> SWindow::MakeCursorDecorator()
```

AST · строки 467–480

```
469 Объявляет — TSharedRef<SWindow> NewWindow = SNew( SWindow ) .Type( EWindowType::CursorDecorator ) .IsPopupWindow( true ) .IsTopmostWindow(true) .SizingRule(ESizingRule::Autosized) .SupportsTransparency( EWindowTransparency::PerWindow ) .FocusWhenFirstShown( false ) .ActivationPolicy( EWindowActivationPolicy::Never );
477 Записывает в NewWindow->Opacity значение 1.0f
479 Возвращает NewWindow
```

<a id="sym-1568446"></a>

## SWindow::MakeStyledCursorDecorator

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 482 · function

```
TSharedRef<SWindow> SWindow::MakeStyledCursorDecorator(const FWindowStyle & InStyle)
```

AST · строки 482–496

```
484 Объявляет — TSharedRef<SWindow> NewWindow = SNew(SWindow) .Style(&InStyle) .Type(EWindowType::CursorDecorator) .IsPopupWindow(true) .IsTopmostWindow(true) .SizingRule(ESizingRule::Autosized) .SupportsTransparency(EWindowTransparency::PerWindow) .FocusWhenFirstShown(false) .ActivationPolicy(EWindowActivationPolicy::Never);
493 Записывает в NewWindow->Opacity значение 1.0f
495 Возвращает NewWindow
```

<a id="sym-1568447"></a>

## SWindow::ComputeWindowSizeForContent

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 498 · function

```
UE::Slate::FDeprecateVector2DResult SWindow::ComputeWindowSizeForContent(UE::Slate::FDeprecateVector2DParameter ContentSize)
```

AST · строки 498–504

```
503 Возвращает UE::Slate::FDeprecateVector2DResult(ContentSize + FVector2f(0, SWindowDefs::DefaultTitleBarSize))
```

<a id="sym-1568448"></a>

## SWindow::MakeWindowTitleBar

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 506 · function

```
TSharedRef<SWidget> SWindow::MakeWindowTitleBar(const TSharedRef<SWindow> & Window,const TSharedPtr<SWidget> & CenterContent,EHorizontalAlignment TitleContentAlignment)
```

AST · строки 506–514

```
508 Объявляет — FWindowTitleBarArgs Args(Window);
509 Записывает в Args.CenterContent значение CenterContent
510 Записывает в Args.CenterContentAlignment значение TitleContentAlignment
511 Записывает в Args.CloseButtonToolTipText значение CloseButtonToolTipText
513 Возвращает FSlateApplicationBase::Get().MakeWindowTitleBar(Args, TitleBar)
```

<a id="sym-1568449"></a>

## SWindow::GetTitleAlignment

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 517 · function

```
EHorizontalAlignment SWindow::GetTitleAlignment()
```

AST · строки 517–535

```
519 Объявляет — EWindowTitleAlignment::Type TitleAlignment = FSlateApplicationBase::Get().GetPlatformApplication()->GetWindowTitleAlignment();
520 Объявляет — EHorizontalAlignment TitleContentAlignment;
522 Если (TitleAlignment == EWindowTitleAlignment::Left)
524   Записывает в TitleContentAlignment значение HAlign_Left
526 Иначе
526   Если (TitleAlignment == EWindowTitleAlignment::Center)
528     Записывает в TitleContentAlignment значение HAlign_Center
530   Иначе
532     Записывает в TitleContentAlignment значение HAlign_Right
534 Возвращает TitleContentAlignment
```

<a id="sym-1568450"></a>

## SWindow::ConstructWindowInternals

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 537 · function

```
void SWindow::ConstructWindowInternals()
```

AST с фрагментами · строки 537–670

```
539 Вызывает SetForegroundColor(FAppStyle::Get().GetSlateColor("DefaultForeground"))
542 Объявляет — TSharedRef< SVerticalBox > MainWindowArea = SNew( SVerticalBox ) .Visibility( EVisibility::SelfHitTestInvisible );
546 Объявляет — FWindowTitleBarArgs Args(SharedThis(this));
547 Записывает в Args.CenterContent значение nullptr
548 Записывает в Args.CenterContentAlignment значение GetTitleAlignment()
549 Записывает в Args.CloseButtonToolTipText значение CloseButtonToolTipText
551 Объявляет — TSharedRef<SWidget> TitleBarWidget = FSlateApplicationBase::Get().MakeWindowTitleBar(Args, TitleBar);
553 Если (bCreateTitleBar)
556   Записывает в TitleBarSize значение SWindowDefs::DefaultTitleBarSize
558   Операция — MainWindowArea->AddSlot() .AutoHeight() [ TitleBarWidget ]
564 Иначе
566   Записывает в TitleBarSize значение 0
569 Вызывает UpdateWindowContentVisibility()
572 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if ((Type == EWindowType::Normal || Type == EWindowType::GameWindow) && !bHasOSWindowBorder && !bVirtualWindow)
574 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS { // create window content slot MainWindowArea->AddSlot() .FillHeight(1.0f) .Expose(ContentSlot) [ SNullWidget::NullWidget ]
585 Записывает в WindowBackgroundImage значение FSlateApplicationBase::Get().MakeImage( WindowBackground, Style->BackgroundColor, WindowContentVisibility )
592 Записывает в WindowBorder значение FSlateApplicationBase::Get().MakeImage( &Style->BorderBrush, Style->BorderColor, WindowContentVisibility )
599 Записывает в WindowOutline значение FSlateApplicationBase::Get().MakeImage( &Style->OutlineBrush, Style->OutlineColor, WindowContentVisibility )
605 Операция — this->ChildSlot [ SAssignNew(WindowOverlay, SOverlay) // window background + SOverlay::Slot() [ WindowBackgroundImage.ToSharedRef() ] // window border + SOverlay::Slot() [ WindowBorder.ToSharedRef() ] // window outline + SOverlay::Slot() .Padding(2.0f) [ WindowOutline.ToSharedRef() ] // main area + SOverlay::Slot() .Padding(TAttribute<FMargin>::Create(TAttribute<FMargin>::FGetter::CreateSP(this, &SWindow::GetWindowBorderSize, false))) [ SAssignNew(ContentAreaVBox, SVerticalBox) .Visibility(WindowContentVisibility) + SVerticalBox::Slot() [ MainWindowArea ] ] // pop-up layer + SOverlay::Slot() [ SAssignNew(PopupLayer, SPopupLayer, SharedThis(this)) ] ]
```

<a id="sym-1568451"></a>

## SWindow::IsActive

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 674 · function

```
bool SWindow::IsActive() const
```

AST · строки 674–677

```
676 Возвращает FSlateApplicationBase::Get().GetActiveTopLevelWindow().Get() == this
```

<a id="sym-1568452"></a>

## SWindow::HasActiveChildren

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 679 · function

```
bool SWindow::HasActiveChildren() const
```

AST · строки 679–690

```
681 Цикл — for (int32 i = 0; i < ChildWindows.Num(); ++i)
683   Если ( ChildWindows[i]->IsActive() || ChildWindows[i]->HasActiveChildren() )
685     Возвращает true
689 Возвращает false
```

<a id="sym-1568453"></a>

## SWindow::HasActiveParent

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 692 · function

```
bool SWindow::HasActiveParent() const
```

AST · строки 692–706

```
694 Объявляет — TSharedPtr<SWindow> ParentWindow = ParentWindowPtr.Pin();
695 Если ( ParentWindow.IsValid() )
697   Если ( ParentWindow->IsActive() )
699     Возвращает true
702   Возвращает ParentWindow->HasActiveParent()
705 Возвращает false
```

<a id="sym-1568454"></a>

## SWindow::GetHittestGrid

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 708 · function

```
FHittestGrid & SWindow::GetHittestGrid()
```

Границы Ctags · строки 708–711

```
710 Возвращает *HittestGrid
```

<a id="sym-1568455"></a>

## SWindow::GetSizeLimits

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 713 · function

```
FWindowSizeLimits SWindow::GetSizeLimits() const
```

AST · строки 713–716

```
715 Возвращает SizeLimits
```

<a id="sym-1568456"></a>

## SWindow::SetSizeLimits

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 718 · function

```
void SWindow::SetSizeLimits(const FWindowSizeLimits & InSizeLimits)
```

Выполняет присваивание SizeLimits из InSizeLimits. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 718–721

```
720 Записывает в SizeLimits значение InSizeLimits
```

<a id="sym-1568457"></a>

## SWindow::SetAllowFastUpdate

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 723 · function

```
void SWindow::SetAllowFastUpdate(bool bInAllowFastUpdate)
```

AST · строки 723–733

```
725 Если (bAllowFastUpdate != bInAllowFastUpdate)
727   Записывает в bAllowFastUpdate значение bInAllowFastUpdate
728   Если (bAllowFastUpdate)
730     Вызывает InvalidateRootChildOrder()
```

<a id="sym-1568458"></a>

## SWindow::Tick

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 736 · function

```
void SWindow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 736–792

```
738 Если ( Morpher.bIsActive )
740   Если ( Morpher.Sequence.IsPlaying() )
742     Объявляет — const float InterpAlpha = Morpher.Sequence.GetLerp();
744     Если ( Morpher.bIsAnimatingWindowSize )
746       Объявляет — FSlateRect WindowRect = FMath::Lerp( Morpher.StartingMorphShape, Morpher.TargetMorphShape, InterpAlpha );
747       Если ( WindowRect != GetRectInScreen() )
749         Вызывает check( SizingRule != ESizingRule::Autosized )
750         Вызывает this->ReshapeWindow( WindowRect )
753     Иначе
755       Объявляет — const FVector2f StartPosition( Morpher.StartingMorphShape.Left, Morpher.StartingMorphShape.Top );
756       Объявляет — const FVector2f TargetPosition( Morpher.TargetMorphShape.Left, Morpher.TargetMorphShape.Top );
757       Объявляет — const FVector2f NewPosition( FMath::Lerp( StartPosition, TargetPosition, InterpAlpha ) );
758       Если ( NewPosition != this->GetPositionInScreen() )
760         Вызывает this->MoveWindowTo( NewPosition )
764     Объявляет — const float NewOpacity = FMath::Lerp( Morpher.StartingOpacity, Morpher.TargetOpacity, InterpAlpha );
765     Вызывает this->SetOpacity( NewOpacity )
767   Иначе
770     Если ( Morpher.bIsAnimatingWindowSize )
772       Если ( Morpher.TargetMorphShape != GetRectInScreen() )
774         Вызывает check( SizingRule != ESizingRule::Autosized )
775         Вызывает this->ReshapeWindow( Morpher.TargetMorphShape )
778     Иначе
780       Объявляет — const FVector2f TargetPosition( Morpher.TargetMorphShape.Left, Morpher.TargetMorphShape.Top );
781       Если ( TargetPosition != this->GetPositionInScreen() )
783         Вызывает this->MoveWindowTo( TargetPosition )
787     Вызывает this->SetOpacity( Morpher.TargetOpacity )
788     Записывает в Morpher.bIsActive значение false
789     Вызывает SetCanTick(false)
```

<a id="sym-1568459"></a>

## SWindow::GetInitialDesiredSizeInScreen

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 794 · function

```
UE::Slate::FDeprecateVector2DResult SWindow::GetInitialDesiredSizeInScreen() const
```

AST · строки 794–797

```
796 Возвращает InitialDesiredSize
```

<a id="sym-1568460"></a>

## SWindow::GetInitialDesiredPositionInScreen

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 799 · function

```
UE::Slate::FDeprecateVector2DResult SWindow::GetInitialDesiredPositionInScreen() const
```

AST · строки 799–802

```
801 Возвращает InitialDesiredScreenPosition
```

<a id="sym-1568461"></a>

## SWindow::GetWindowGeometryInScreen

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 804 · function

```
FGeometry SWindow::GetWindowGeometryInScreen() const
```

AST · строки 804–811

```
809 Объявляет — FSlateLayoutTransform LocalToScreen = GetLocalToScreenTransform();
810 Возвращает FGeometry::MakeRoot( TransformVector(Inverse(LocalToScreen), Size), LocalToScreen )
```

<a id="sym-1568462"></a>

## SWindow::GetWindowGeometryInWindow

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 813 · function

```
FGeometry SWindow::GetWindowGeometryInWindow() const
```

AST · строки 813–821

```
818 Объявляет — FSlateLayoutTransform LocalToWindow = GetLocalToWindowTransform();
819 Объявляет — FVector2f ViewSize = GetViewportSize();
820 Возвращает FGeometry::MakeRoot(TransformVector(Inverse(LocalToWindow), ViewSize), LocalToWindow )
```

<a id="sym-1568463"></a>

## SWindow::GetLocalToScreenTransform

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 823 · function

```
FSlateLayoutTransform SWindow::GetLocalToScreenTransform() const
```

AST · строки 823–826

```
825 Возвращает FSlateLayoutTransform(FSlateApplicationBase::Get().GetApplicationScale() * GetDPIScaleFactor(), ScreenPosition)
```

<a id="sym-1568464"></a>

## SWindow::GetLocalToWindowTransform

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 828 · function

```
FSlateLayoutTransform SWindow::GetLocalToWindowTransform() const
```

AST · строки 828–831

```
830 Возвращает FSlateLayoutTransform(FSlateApplicationBase::Get().GetApplicationScale() * GetDPIScaleFactor())
```

<a id="sym-1568465"></a>

## SWindow::GetPositionInScreen

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 834 · function

```
UE::Slate::FDeprecateVector2DResult SWindow::GetPositionInScreen() const
```

AST · строки 834–837

```
836 Возвращает ScreenPosition
```

<a id="sym-1568466"></a>

## SWindow::GetSizeInScreen

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 839 · function

```
UE::Slate::FDeprecateVector2DResult SWindow::GetSizeInScreen() const
```

AST · строки 839–842

```
841 Возвращает Size
```

<a id="sym-1568467"></a>

## SWindow::GetNonMaximizedRectInScreen

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 844 · function

```
FSlateRect SWindow::GetNonMaximizedRectInScreen() const
```

AST · строки 844–859

```
846 Объявляет — int32 X = 0;
847 Объявляет — int32 Y = 0;
848 Объявляет — int32 Width = 0;
849 Объявляет — int32 Height = 0;
851 Если ( NativeWindow.IsValid() && NativeWindow->GetRestoredDimensions(X, Y, Width, Height) )
853   Возвращает FSlateRect( (float)X, (float)Y, static_cast<float>(X+Width), static_cast<float>(Y+Height) )
855 Иначе
857   Возвращает GetRectInScreen()
```

<a id="sym-1568468"></a>

## SWindow::GetRectInScreen

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 861 · function

```
FSlateRect SWindow::GetRectInScreen() const
```

AST · строки 861–869

```
863 Если ( bVirtualWindow )
865   Возвращает FSlateRect(0, 0, Size.X, Size.Y)
868 Возвращает FSlateRect( ScreenPosition, ScreenPosition + Size )
```

<a id="sym-1568469"></a>

## SWindow::GetClientRectInScreen

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 871 · function

```
FSlateRect SWindow::GetClientRectInScreen() const
```

AST · строки 871–886

```
873 Если ( bVirtualWindow )
875   Возвращает FSlateRect(0, 0, Size.X, Size.Y)
878 Если (HasOSWindowBorder())
880   Возвращает GetRectInScreen()
883 Возвращает GetRectInScreen() .InsetBy(GetWindowBorderSize() * GetDPIScaleFactor()) .InsetBy(FMargin(0.0f, TitleBarSize * GetDPIScaleFactor(), 0.0f, 0.0f))
```

<a id="sym-1568470"></a>

## SWindow::GetClientSizeInScreen

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 888 · function

```
UE::Slate::FDeprecateVector2DResult SWindow::GetClientSizeInScreen() const
```

AST · строки 888–891

```
890 Возвращает GetClientRectInScreen().GetSize()
```

<a id="sym-1568471"></a>

## SWindow::GetClippingRectangleInWindow

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 893 · function

```
FSlateRect SWindow::GetClippingRectangleInWindow() const
```

AST · строки 893–897

```
895 Объявляет — FVector2f ViewSize = GetViewportSize();
896 Возвращает FSlateRect( 0, 0, ViewSize.X, ViewSize.Y )
```

<a id="sym-1568472"></a>

## SWindow::GetWindowBorderSize

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 900 · function

```
FMargin SWindow::GetWindowBorderSize(bool bIncTitleBar) const
```

AST · строки 900–921

```
907 Если (NativeWindow.IsValid() && NativeWindow->IsMaximized())
909   Объявляет — const float DesktopPixelsToSlateUnits = 1.0f / (FSlateApplicationBase::Get().GetApplicationScale() * GetDPIScaleFactor());
910   Объявляет — FMargin BorderSize(NativeWindow->GetWindowBorderSize() * DesktopPixelsToSlateUnits);
911   Если (bIncTitleBar)
914     Обновляет BorderSize.Top операцией += с NativeWindow->GetWindowTitleBarSize()*DesktopPixelsToSlateUnits
917   Возвращает BorderSize
920 Возвращает GetNonMaximizedWindowBorderSize()
```

<a id="sym-1568473"></a>

## SWindow::GetNonMaximizedWindowBorderSize

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 924 · function

```
FMargin SWindow::GetNonMaximizedWindowBorderSize() const
```

AST · строки 924–931

```
926 Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_LINUX
927   Возвращает LayoutBorder
928   Ветка препроцессора — #else
929     Возвращает FMargin()
```

<a id="sym-1568474"></a>

## SWindow::MoveWindowTo

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 934 · function

```
void SWindow::MoveWindowTo(UE::Slate::FDeprecateVector2DParameter NewPosition)
```

AST · строки 934–953

```
936 Если (NativeWindow.IsValid())
938   Ветка препроцессора — #if 1//PLATFORM_LINUX
943     Объявляет — FVector2f SpeculativeScreenPosition(FMath::TruncToFloat(NewPosition.X), FMath::TruncToFloat(NewPosition.Y));
944     Вызывает SetCachedScreenPosition(SpeculativeScreenPosition)
947   Вызывает NativeWindow->MoveWindowTo( FMath::TruncToInt(NewPosition.X), FMath::TruncToInt(NewPosition.Y) )
949 Иначе
951   Записывает в InitialDesiredScreenPosition значение NewPosition
```

<a id="sym-1568475"></a>

## SWindow::ReshapeWindow

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 955 · function

```
void SWindow::ReshapeWindow(UE::Slate::FDeprecateVector2DParameter NewPosition,UE::Slate::FDeprecateVector2DParameter NewSize)
```

AST · строки 955–990

```
957 Объявляет — const FVector2f CurrentPosition = GetPositionInScreen();
958 Объявляет — const FVector2f CurrentSize = GetSizeInScreen();
961 Объявляет — const FVector2f OldPositionTruncated = FVector2f(FMath::TruncToInt(CurrentPosition.X), FMath::TruncToInt(CurrentPosition.Y));
962 Объявляет — const FVector2f OldSizeRounded = FVector2f(FMath::CeilToInt(CurrentSize.X - KINDA_SMALL_NUMBER), FMath::CeilToInt(CurrentSize.Y - KINDA_SMALL_NUMBER));
963 Объявляет — const FVector2f NewPositionTruncated = FVector2f(FMath::TruncToInt(NewPosition.X), FMath::TruncToInt(NewPosition.Y));
964 Объявляет — const FVector2f NewSizeRounded = FVector2f(FMath::CeilToInt(NewSize.X - KINDA_SMALL_NUMBER), FMath::CeilToInt(NewSize.Y - KINDA_SMALL_NUMBER));
966 Если (OldPositionTruncated != NewPositionTruncated || OldSizeRounded != NewSizeRounded )
968   Если ( NativeWindow.IsValid() )
973     Ветка препроцессора — #if !PLATFORM_MAC
978       Вызывает SetCachedScreenPosition(NewPositionTruncated)
980     Вызывает NativeWindow->ReshapeWindow(NewPositionTruncated.X, NewPositionTruncated.Y, NewSizeRounded.X, NewSizeRounded.Y)
982   Иначе
984     Записывает в InitialDesiredScreenPosition значение NewPositionTruncated
985     Записывает в InitialDesiredSize значение NewSizeRounded
988   Вызывает SetCachedSize(NewSizeRounded)
```

<a id="sym-1568476"></a>

## SWindow::ReshapeWindow

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 992 · function

```
void SWindow::ReshapeWindow(const FSlateRect & InNewShape)
```

AST · строки 992–995

```
994 Вызывает ReshapeWindow(FVector2f(InNewShape.Left, InNewShape.Top), FVector2f(InNewShape.Right - InNewShape.Left, InNewShape.Bottom - InNewShape.Top))
```

<a id="sym-1568477"></a>

## SWindow::Resize

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 997 · function

```
void SWindow::Resize(UE::Slate::FDeprecateVector2DParameter NewClientSize)
```

AST · строки 997–1000

```
999 Вызывает ResizeWindowSize(GetWindowSizeFromClientSize(NewClientSize))
```

<a id="sym-1568478"></a>

## SWindow::ResizeWindowSize

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1002 · function

```
void SWindow::ResizeWindowSize(FVector2f NewWindowSize)
```

AST · строки 1002–1028

```
1004 Записывает в NewWindowSize.X значение FMath::Max(SizeLimits.GetMinWidth().Get(NewWindowSize.X), NewWindowSize.X)
1005 Записывает в NewWindowSize.X значение FMath::Min(SizeLimits.GetMaxWidth().Get(NewWindowSize.X), NewWindowSize.X)
1007 Записывает в NewWindowSize.Y значение FMath::Max(SizeLimits.GetMinHeight().Get(NewWindowSize.Y), NewWindowSize.Y)
1008 Записывает в NewWindowSize.Y значение FMath::Min(SizeLimits.GetMaxHeight().Get(NewWindowSize.Y), NewWindowSize.Y)
1011 Объявляет — FIntPoint CurrentIntSize = FIntPoint(FMath::CeilToInt(Size.X - KINDA_SMALL_NUMBER), FMath::CeilToInt(Size.Y - KINDA_SMALL_NUMBER));
1012 Объявляет — FIntPoint NewIntSize = FIntPoint(FMath::CeilToInt(NewWindowSize.X - KINDA_SMALL_NUMBER), FMath::CeilToInt(NewWindowSize.Y - KINDA_SMALL_NUMBER));
1014 Если (CurrentIntSize != NewIntSize)
1016   Вызывает Morpher.Sequence.JumpToEnd()
1018   Если (NativeWindow.IsValid())
1020     Вызывает NativeWindow->ReshapeWindow(FMath::TruncToInt(ScreenPosition.X), FMath::TruncToInt(ScreenPosition.Y), NewIntSize.X, NewIntSize.Y)
1022   Иначе
1024     Записывает в InitialDesiredSize значение FVector2f(NewIntSize)
1027 Вызывает SetCachedSize(FVector2f(NewIntSize))
```

<a id="sym-1568479"></a>

## SWindow::GetFullScreenInfo

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1030 · function

```
FSlateRect SWindow::GetFullScreenInfo() const
```

AST · строки 1030–1046

```
1032 Если (NativeWindow.IsValid())
1034   Объявляет — int32 X;
1035   Объявляет — int32 Y;
1036   Объявляет — int32 Width;
1037   Объявляет — int32 Height;
1039   Если ( NativeWindow->GetFullScreenInfo( X, Y, Width, Height ) )
1041     Возвращает FSlateRect( (float)X, (float)Y, (float)(X + Width), (float)(Y + Height) )
1045 Возвращает FSlateRect()
```

<a id="sym-1568480"></a>

## SWindow::SetCachedScreenPosition

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1048 · function

```
void SWindow::SetCachedScreenPosition(UE::Slate::FDeprecateVector2DParameter NewPosition)
```

AST · строки 1048–1055

```
1050 Записывает в ScreenPosition значение NewPosition
1052 Вызывает InvalidateScreenPosition()
1054 Вызывает OnWindowMoved.ExecuteIfBound( SharedThis( this ) )
```

<a id="sym-1568481"></a>

## SWindow::SetCachedSize

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1057 · function

```
void SWindow::SetCachedSize(UE::Slate::FDeprecateVector2DParameter NewSize)
```

AST · строки 1057–1071

```
1059 Если ( NativeWindow.IsValid() )
1061   Объявляет — FVector2d NewSize2d(NewSize);
1062   Вызывает NativeWindow->AdjustCachedSize( NewSize2d )
1063   Записывает в NewSize значение UE::Slate::CastToVector2f(NewSize2d)
1066 Если (Size != NewSize)
1068   Записывает в Size значение NewSize
1069   Вызывает InvalidateRootChildOrder()
```

<a id="sym-1568482"></a>

## SWindow::IsMorphing

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1073 · function

```
bool SWindow::IsMorphing() const
```

AST · строки 1073–1076

```
1075 Возвращает Morpher.bIsActive && Morpher.Sequence.IsPlaying()
```

<a id="sym-1568483"></a>

## SWindow::IsMorphingSize

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1078 · function

```
bool SWindow::IsMorphingSize() const
```

AST · строки 1078–1081

```
1080 Возвращает IsMorphing() && Morpher.bIsAnimatingWindowSize
```

<a id="sym-1568484"></a>

## SWindow::MorphToPosition

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1084 · function

```
void SWindow::MorphToPosition(const FCurveSequence & Sequence,const float TargetOpacity,const UE::Slate::FDeprecateVector2DParameter & TargetPosition)
```

AST · строки 1084–1091

```
1086 Записывает в Morpher.bIsAnimatingWindowSize значение false
1087 Записывает в Morpher.Sequence значение Sequence
1088 Записывает в Morpher.TargetOpacity значение TargetOpacity
1089 Вызывает UpdateMorphTargetPosition( TargetPosition )
1090 Вызывает StartMorph()
```

<a id="sym-1568485"></a>

## SWindow::MorphToShape

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1094 · function

```
void SWindow::MorphToShape(const FCurveSequence & Sequence,const float TargetOpacity,const FSlateRect & TargetShape)
```

AST · строки 1094–1101

```
1096 Записывает в Morpher.bIsAnimatingWindowSize значение true
1097 Записывает в Morpher.Sequence значение Sequence
1098 Записывает в Morpher.TargetOpacity значение TargetOpacity
1099 Вызывает UpdateMorphTargetShape(TargetShape)
1100 Вызывает StartMorph()
```

<a id="sym-1568486"></a>

## SWindow::StartMorph

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1103 · function

```
void SWindow::StartMorph()
```

AST · строки 1103–1114

```
1105 Записывает в Morpher.StartingOpacity значение GetOpacity()
1106 Записывает в Morpher.StartingMorphShape значение FSlateRect( this->ScreenPosition.X, this->ScreenPosition.Y, this->ScreenPosition.X + this->Size.X, this->ScreenPosition.Y + this->Size.Y )
1107 Записывает в Morpher.bIsActive значение true
1108 Вызывает Morpher.Sequence.JumpToStart()
1109 Вызывает SetCanTick(true)
1110 Если ( !ActiveTimerHandle.IsValid() )
1112   Записывает в ActiveTimerHandle значение RegisterActiveTimer( 0.f, FWidgetActiveTimerDelegate::CreateSP( this, &SWindow::TriggerPlayMorphSequence ) )
```

<a id="sym-1568487"></a>

## SWindow::Advanced_IsInvalidationRoot

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1116 · function

```
bool SWindow::Advanced_IsInvalidationRoot() const
```

AST · строки 1116–1119

```
1118 Возвращает bAllowFastUpdate && GSlateEnableGlobalInvalidation
```

<a id="sym-1568488"></a>

## SWindow::Advanced_AsInvalidationRoot

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1121 · function

```
const FSlateInvalidationRoot * SWindow::Advanced_AsInvalidationRoot() const
```

AST · строки 1121–1124

```
1123 Возвращает Advanced_IsInvalidationRoot() ? this : nullptr
```

<a id="sym-1568489"></a>

## SWindow::ProcessWindowInvalidation

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1126 · function

```
void SWindow::ProcessWindowInvalidation()
```

AST · строки 1126–1132

```
1128 Если (Advanced_IsInvalidationRoot())
1130   Вызывает ProcessInvalidation()
```

<a id="sym-1568490"></a>

## SWindow::CustomPrepass

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1134 · function

```
bool SWindow::CustomPrepass(float LayoutScaleMultiplier)
```

AST · строки 1134–1144

```
1136 Если (Advanced_IsInvalidationRoot())
1138   Возвращает NeedsPrepass()
1140 Иначе
1142   Возвращает true
```

<a id="sym-1568491"></a>

## SWindow::GetWindowVisibility

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1146 · function

```
EVisibility SWindow::GetWindowVisibility() const
```

AST · строки 1146–1151

```
1148 Возвращает ( AcceptsInput() || FSlateApplicationBase::Get().IsWindowHousingInteractiveTooltip(SharedThis(this)) ) ? EVisibility::Visible : EVisibility::HitTestInvisible
```

<a id="sym-1568492"></a>

## SWindow::GetWindowCloseButtonToolTipText

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1153 · function

```
TAttribute<FText> SWindow::GetWindowCloseButtonToolTipText() const
```

AST · строки 1153–1156

```
1155 Возвращает CloseButtonToolTipText
```

<a id="sym-1568493"></a>

## SWindow::UpdateMorphTargetShape

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1158 · function

```
void SWindow::UpdateMorphTargetShape(const FSlateRect & TargetShape)
```

Выполняет присваивание Morpher.TargetMorphShape из TargetShape. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1158–1161

```
1160 Записывает в Morpher.TargetMorphShape значение TargetShape
```

<a id="sym-1568494"></a>

## SWindow::UpdateMorphTargetPosition

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1163 · function

```
void SWindow::UpdateMorphTargetPosition(const UE::Slate::FDeprecateVector2DParameter & TargetPosition)
```

AST · строки 1163–1167

```
1165 Записывает в Morpher.TargetMorphShape.Left значение Morpher.TargetMorphShape.Right = TargetPosition.X
1166 Записывает в Morpher.TargetMorphShape.Top значение Morpher.TargetMorphShape.Bottom = TargetPosition.Y
```

<a id="sym-1568495"></a>

## SWindow::GetMorphTargetPosition

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1169 · function

```
UE::Slate::FDeprecateVector2DResult SWindow::GetMorphTargetPosition() const
```

AST · строки 1169–1172

```
1171 Возвращает UE::Slate::FDeprecateVector2DResult(FVector2f( Morpher.TargetMorphShape.Left, Morpher.TargetMorphShape.Top ))
```

<a id="sym-1568496"></a>

## SWindow::GetMorphTargetShape

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1175 · function

```
FSlateRect SWindow::GetMorphTargetShape() const
```

AST · строки 1175–1178

```
1177 Возвращает Morpher.TargetMorphShape
```

<a id="sym-1568497"></a>

## SWindow::FlashWindow

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1180 · function

```
void SWindow::FlashWindow()
```

AST · строки 1180–1186

```
1182 Если (TitleBar.IsValid())
1184   Вызывает TitleBar->Flash()
```

<a id="sym-1568498"></a>

## SWindow::DrawAttention

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1188 · function

```
void SWindow::DrawAttention(const FWindowDrawAttentionParameters & Parameters)
```

AST · строки 1188–1194

```
1190 Если (NativeWindow.IsValid())
1192   Вызывает NativeWindow->DrawAttention(Parameters)
```

<a id="sym-1568499"></a>

## SWindow::BringToFront

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1196 · function

```
void SWindow::BringToFront(bool bForce)
```

AST · строки 1196–1202

```
1198 Если (NativeWindow.IsValid())
1200   Вызывает NativeWindow->BringToFront( bForce )
```

<a id="sym-1568500"></a>

## SWindow::HACK_ForceToFront

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1204 · function

```
void SWindow::HACK_ForceToFront()
```

AST · строки 1204–1210

```
1206 Если (NativeWindow.IsValid())
1208   Вызывает NativeWindow->HACK_ForceToFront()
```

<a id="sym-1568501"></a>

## SWindow::GetNativeWindow

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1212 · function

```
TSharedPtr<FGenericWindow> SWindow::GetNativeWindow()
```

AST · строки 1212–1215

```
1214 Возвращает NativeWindow
```

<a id="sym-1568502"></a>

## SWindow::GetNativeWindow

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1217 · function

```
TSharedPtr<const FGenericWindow> SWindow::GetNativeWindow() const
```

AST · строки 1217–1220

```
1219 Возвращает NativeWindow
```

<a id="sym-1568503"></a>

## SWindow::GetDPIScaleFactor

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1222 · function

```
float SWindow::GetDPIScaleFactor() const
```

AST · строки 1222–1230

```
1224 Если (NativeWindow.IsValid())
1226   Возвращает NativeWindow->GetDPIScaleFactor()
1229 Возвращает 1.0f
```

<a id="sym-1568504"></a>

## SWindow::SetDPIScaleFactor

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1232 · function

```
void SWindow::SetDPIScaleFactor(const float Factor)
```

AST · строки 1232–1238

```
1234 Если (NativeWindow.IsValid())
1236   Вызывает NativeWindow->SetDPIScaleFactor(Factor)
```

<a id="sym-1568505"></a>

## SWindow::SetManualManageDPIChanges

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1240 · function

```
void SWindow::SetManualManageDPIChanges(const bool bManualDPI)
```

AST · строки 1240–1248

```
1242 Записывает в bManualManageDPI значение bManualDPI
1244 Если (NativeWindow.IsValid())
1246   Вызывает NativeWindow->SetManualManageDPIChanges(bManualManageDPI)
```

<a id="sym-1568506"></a>

## SWindow::IsDescendantOf

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1250 · function

```
bool SWindow::IsDescendantOf(const TSharedPtr<SWindow> & ParentWindow) const
```

AST · строки 1250–1268

```
1252 Объявляет — TSharedPtr<SWindow> CandidateToCheck = this->GetParentWindow();
1255 Цикл с условием — while (CandidateToCheck.IsValid())
1257   Если (CandidateToCheck == ParentWindow)
1260     Возвращает true
1264   Записывает в CandidateToCheck значение CandidateToCheck->GetParentWindow()
1267 Возвращает false
```

<a id="sym-1568507"></a>

## SWindow::SetNativeWindow

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1270 · function

```
void SWindow::SetNativeWindow(TSharedRef<FGenericWindow> InNativeWindow)
```

AST · строки 1270–1274

```
1272 Вызывает check( ! NativeWindow.IsValid() )
1273 Записывает в NativeWindow значение InNativeWindow
```

<a id="sym-1568508"></a>

## SWindow::SetContent

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1276 · function

```
void SWindow::SetContent(TSharedRef<SWidget> InContent)
```

AST с фрагментами · строки 1276–1293

```
1278 Если (ContentSlot)
1280   Вызывает ContentSlot->operator[](InContent)
1282 Иначе
1284   Вызывает ChildSlot.operator[](InContent)
1287 Если (Advanced_IsInvalidationRoot())
1289   Вызывает InvalidateRootChildOrder()
1292 Вызывает Invalidate(EInvalidateWidgetReason::ChildOrder)
```

<a id="sym-1568509"></a>

## SWindow::GetContent

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1295 · function

```
TSharedRef<SWidget> SWindow::GetContent()
```

AST · строки 1295–1305

```
1297 Если (ContentSlot)
1299   Возвращает ContentSlot->GetWidget()
1301 Иначе
1303   Возвращает ChildSlot.GetChildAt(0)
```

<a id="sym-1568510"></a>

## SWindow::HasOverlay

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1307 · function

```
bool SWindow::HasOverlay() const
```

Возвращает результат WindowOverlay.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1307–1310

```
1309 Возвращает WindowOverlay.IsValid()
```

<a id="sym-1568511"></a>

## SWindow::AddOverlaySlot

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1312 · function

```
SOverlay::FScopedWidgetSlotArguments SWindow::AddOverlaySlot(const int32 ZOrder)
```

AST · строки 1312–1321

```
1314 Если (!WindowOverlay.IsValid())
1316   Вызывает ensureMsgf( false, TEXT("This window does not support overlays. The added slot will not be visible!") )
1317   Записывает в WindowOverlay значение SNew(SOverlay).Visibility( EVisibility::HitTestInvisible )
1320 Возвращает WindowOverlay->AddSlot(ZOrder)
```

<a id="sym-1568512"></a>

## SWindow::RemoveOverlaySlot

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1323 · function

```
bool SWindow::RemoveOverlaySlot(const TSharedRef<SWidget> & InContent)
```

AST · строки 1323–1331

```
1325 Если (WindowOverlay.IsValid())
1327   Возвращает WindowOverlay->RemoveSlot(InContent)
1330 Возвращает false
```

<a id="sym-1568513"></a>

## SWindow::OnVisualizePopup

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1333 · function

```
TSharedPtr<FPopupLayer> SWindow::OnVisualizePopup(const TSharedRef<SWidget> & PopupContent)
```

AST · строки 1333–1341

```
1335 Если ( WindowOverlay.IsValid() )
1337   Возвращает MakeShareable(new FOverlayPopupLayer(SharedThis(this), PopupContent, WindowOverlay))
1340 Возвращает TSharedPtr<FPopupLayer>()
```

<a id="sym-1568514"></a>

## SWindow::AddPopupLayerSlot

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1344 · function

```
SWindow::FScopedWidgetSlotArguments SWindow::AddPopupLayerSlot()
```

AST · строки 1344–1348

```
1346 Вызывает ensure( PopupLayer.IsValid() )
1347 Возвращает PopupLayer->AddSlot()
```

<a id="sym-1568515"></a>

## SWindow::RemovePopupLayerSlot

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1351 · function

```
void SWindow::RemovePopupLayerSlot(const TSharedRef<SWidget> & WidgetToRemove)
```

Передаёт управление PopupLayer->RemoveSlot с аргументами  WidgetToRemove . Сам вызов записан как отдельная инструкция.

AST · строки 1351–1354

```
1353 Вызывает PopupLayer->RemoveSlot( WidgetToRemove )
```

<a id="sym-1568516"></a>

## SWindow::AppearsInTaskbar

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1357 · function

```
bool SWindow::AppearsInTaskbar() const
```

AST · строки 1357–1360

```
1359 Возвращает !bIsPopupWindow && Type != EWindowType::ToolTip && Type != EWindowType::CursorDecorator
```

<a id="sym-1568517"></a>

## SWindow::SetOnWindowClosed

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1363 · function

```
void SWindow::SetOnWindowClosed(const FOnWindowClosed & InDelegate)
```

Выполняет присваивание OnWindowClosed из InDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1363–1366

```
1365 Записывает в OnWindowClosed значение InDelegate
```

<a id="sym-1568518"></a>

## SWindow::SetOnWindowMoved

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1369 · function

```
void SWindow::SetOnWindowMoved(const FOnWindowMoved & InDelegate)
```

Выполняет присваивание OnWindowMoved из InDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1369–1372

```
1371 Записывает в OnWindowMoved значение InDelegate
```

<a id="sym-1568519"></a>

## SWindow::SetRequestDestroyWindowOverride

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1375 · function

```
void SWindow::SetRequestDestroyWindowOverride(const FRequestDestroyWindowOverride & InDelegate)
```

Выполняет присваивание RequestDestroyWindowOverride из InDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1375–1378

```
1377 Записывает в RequestDestroyWindowOverride значение InDelegate
```

<a id="sym-1568520"></a>

## SWindow::RequestDestroyWindow

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1381 · function

```
void SWindow::RequestDestroyWindow()
```

AST · строки 1381–1391

```
1383 Если ( RequestDestroyWindowOverride.IsBound() )
1385   Вызывает RequestDestroyWindowOverride.Execute( SharedThis(this) )
1387 Иначе
1389   Вызывает FSlateApplicationBase::Get().RequestDestroyWindow( SharedThis(this) )
```

<a id="sym-1568521"></a>

## SWindow::DestroyWindowImmediately

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1394 · function

```
void SWindow::DestroyWindowImmediately()
```

AST · строки 1394–1401

```
1396 Если ( NativeWindow.IsValid() )
1399   Вызывает NativeWindow->Destroy()
```

<a id="sym-1568522"></a>

## SWindow::NotifyWindowBeingDestroyed

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1404 · function

```
void SWindow::NotifyWindowBeingDestroyed()
```

AST с фрагментами · строки 1404–1424

```
1406 Вызывает OnWindowClosed.ExecuteIfBound( SharedThis( this ) )
1407 Вызывает WindowClosedEvent.Broadcast( SharedThis( this ) )
1409 Ветка препроцессора — #if WITH_EDITOR
1410   Если (bIsModalWindow)
1412     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FCoreDelegates::PostSlateModal.Broadcast();
1414     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FCoreDelegates::PostSlateModalWithContext.Broadcast({ .WindowIdentifier = (intptr_t)this });
1420 Если (IsRegularWindow())
1422   Вызывает UE_LOGF(LogSlate, Log, "Window '%ls' being destroyed", *GetTitle().ToString())
```

<a id="sym-1568523"></a>

## SWindow::ShowWindow

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1427 · function

```
void SWindow::ShowWindow()
```

AST · строки 1427–1470

```
1429 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SWindow::ShowWindow)
1432 Если ( !bHasEverBeenShown )
1434   Если ( ensure( NativeWindow.IsValid() ) )
1437     Вызывает FSlateApplicationBase::Get().GetRenderer()->CreateViewport( SharedThis( this ) )
1442   Если ( SizingRule == ESizingRule::Autosized && AutoCenterRule != EAutoCenter::None )
1444     Вызывает SlatePrepass( FSlateApplicationBase::Get().GetApplicationScale() * GetDPIScaleFactor() )
1445     Объявляет — const FVector2f WindowDesiredSizePixels = GetDesiredSizeDesktopPixels();
1446     Вызывает ReshapeWindow(InitialDesiredScreenPosition - (WindowDesiredSizePixels * 0.5f), WindowDesiredSizePixels)
1451   Вызывает InitialMaximize()
1455   Вызывает InitialMinimize()
1458 Записывает в bHasEverBeenShown значение true
1460 Если (NativeWindow.IsValid())
1462   Вызывает NativeWindow->Show()
1465   Если ( IsTopmostWindow() )
1467     Вызывает NativeWindow->BringToFront()
```

<a id="sym-1568524"></a>

## SWindow::HideWindow

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1473 · function

```
void SWindow::HideWindow()
```

AST · строки 1473–1479

```
1475 Если (NativeWindow.IsValid())
1477   Вызывает NativeWindow->Hide()
```

<a id="sym-1568525"></a>

## SWindow::EnableWindow

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1481 · function

```
void SWindow::EnableWindow(bool bEnable)
```

AST · строки 1481–1492

```
1483 Если (NativeWindow.IsValid())
1485   Вызывает NativeWindow->Enable( bEnable )
1488 Цикл — for( int32 ChildIndex = 0; ChildIndex < ChildWindows.Num(); ++ChildIndex )
1490   Вызывает ChildWindows[ChildIndex]->EnableWindow( bEnable )
```

<a id="sym-1568526"></a>

## SWindow::IsVisible

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1496 · function

```
bool SWindow::IsVisible() const
```

AST · строки 1496–1499

```
1498 Возвращает NativeWindow.IsValid() && NativeWindow->IsVisible()
```

<a id="sym-1568527"></a>

## SWindow::IsWindowMaximized

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1501 · function

```
bool SWindow::IsWindowMaximized() const
```

AST · строки 1501–1509

```
1503 Если ( NativeWindow.IsValid() )
1505   Возвращает NativeWindow->IsMaximized()
1508 Возвращает false
```

<a id="sym-1568528"></a>

## SWindow::IsWindowMinimized

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1511 · function

```
bool SWindow::IsWindowMinimized() const
```

AST · строки 1511–1519

```
1513 Если ( NativeWindow.IsValid() )
1515   Возвращает NativeWindow->IsMinimized()
1518 Возвращает false
```

<a id="sym-1568529"></a>

## SWindow::InitialMaximize

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1523 · function

```
void SWindow::InitialMaximize()
```

AST · строки 1523–1529

```
1525 Если (NativeWindow.IsValid() && bInitiallyMaximized)
1527   Вызывает NativeWindow->Maximize()
```

<a id="sym-1568530"></a>

## SWindow::InitialMinimize

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1531 · function

```
void SWindow::InitialMinimize()
```

AST · строки 1531–1537

```
1533 Если (NativeWindow.IsValid() && bInitiallyMinimized)
1535   Вызывает NativeWindow->Minimize()
```

<a id="sym-1568531"></a>

## SWindow::SetOpacity

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1544 · function

```
void SWindow::SetOpacity(const float InOpacity)
```

AST · строки 1544–1552

```
1546 Если ( Opacity != InOpacity )
1548   Вызывает check( NativeWindow.IsValid() )
1549   Записывает в Opacity значение InOpacity
1550   Вызывает NativeWindow->SetOpacity( Opacity )
```

<a id="sym-1568532"></a>

## SWindow::GetOpacity

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1556 · function

```
float SWindow::GetOpacity() const
```

AST · строки 1556–1559

```
1558 Возвращает Opacity
```

<a id="sym-1568533"></a>

## SWindow::GetTransparencySupport

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1561 · function

```
EWindowTransparency SWindow::GetTransparencySupport() const
```

AST · строки 1561–1564

```
1563 Возвращает TransparencySupport
```

<a id="sym-1568534"></a>

## SWindow::ToString

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1568 · function

```
FString SWindow::ToString() const
```

AST · строки 1568–1571

```
1570 Возвращает FText::Format(NSLOCTEXT("SWindow", "Window_TitleFmt", " Window : {0} "), GetTitle()).ToString()
```

<a id="sym-1568535"></a>

## SWindow::ActivationPolicy

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1574 · function

```
EWindowActivationPolicy SWindow::ActivationPolicy() const
```

AST · строки 1574–1577

```
1576 Возвращает WindowActivationPolicy
```

<a id="sym-1568536"></a>

## SWindow::AcceptsInput

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1580 · function

```
bool SWindow::AcceptsInput() const
```

AST · строки 1580–1584

```
1582 Возвращает bAcceptsInput && Type != EWindowType::CursorDecorator && (Type != EWindowType::ToolTip || !FSlateApplicationBase::Get().IsWindowHousingInteractiveTooltip(SharedThis(this)))
```

<a id="sym-1568537"></a>

## SWindow::IsUserSized

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1587 · function

```
bool SWindow::IsUserSized() const
```

Результат определяет оператор == для левого операнда SizingRule и правого операнда ESizingRule::UserSized.

AST · строки 1587–1590

```
1589 Возвращает SizingRule == ESizingRule::UserSized
```

<a id="sym-1568538"></a>

## SWindow::IsAutosized

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1592 · function

```
bool SWindow::IsAutosized() const
```

Результат определяет оператор == для левого операнда SizingRule и правого операнда ESizingRule::Autosized.

AST · строки 1592–1595

```
1594 Возвращает SizingRule == ESizingRule::Autosized
```

<a id="sym-1568539"></a>

## SWindow::SetSizingRule

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1597 · function

```
void SWindow::SetSizingRule(ESizingRule InSizingRule)
```

Выполняет присваивание SizingRule из InSizingRule. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1597–1600

```
1599 Записывает в SizingRule значение InSizingRule
```

<a id="sym-1568540"></a>

## SWindow::IsRegularWindow

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1603 · function

```
bool SWindow::IsRegularWindow() const
```

AST · строки 1603–1606

```
1605 Возвращает !bIsPopupWindow && Type != EWindowType::ToolTip && Type != EWindowType::CursorDecorator
```

<a id="sym-1568541"></a>

## SWindow::IsTopmostWindow

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1609 · function

```
bool SWindow::IsTopmostWindow() const
```

AST · строки 1609–1612

```
1611 Возвращает bIsTopmostWindow
```

<a id="sym-1568542"></a>

## SWindow::IsScreenspaceMouseWithin

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1615 · function

```
bool SWindow::IsScreenspaceMouseWithin(UE::Slate::FDeprecateVector2DParameter ScreenspaceMouseCoordinate) const
```

AST · строки 1615–1619

```
1617 Объявляет — const FVector2f LocalMouseCoordinate = ScreenspaceMouseCoordinate - ScreenPosition;
1618 Возвращает !LocalMouseCoordinate.ContainsNaN() && NativeWindow->IsPointInWindow(FMath::TruncToInt(LocalMouseCoordinate.X), FMath::TruncToInt(LocalMouseCoordinate.Y))
```

<a id="sym-1568543"></a>

## SWindow::HasSizingFrame

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1622 · function

```
bool SWindow::HasSizingFrame() const
```

AST · строки 1622–1625

```
1624 Возвращает bHasSizingFrame
```

<a id="sym-1568544"></a>

## SWindow::HasCloseBox

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1628 · function

```
bool SWindow::HasCloseBox() const
```

AST · строки 1628–1631

```
1630 Возвращает bHasCloseButton
```

<a id="sym-1568545"></a>

## SWindow::HasMaximizeBox

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1634 · function

```
bool SWindow::HasMaximizeBox() const
```

AST · строки 1634–1637

```
1636 Возвращает bHasMaximizeButton
```

<a id="sym-1568546"></a>

## SWindow::HasMinimizeBox

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1640 · function

```
bool SWindow::HasMinimizeBox() const
```

AST · строки 1640–1643

```
1642 Возвращает bHasMinimizeButton
```

<a id="sym-1568547"></a>

## SWindow::OnCursorQuery

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1645 · function

```
FCursorReply SWindow::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 1645–1673

```
1647 Объявляет — bool bUseOSSizingCursor = this->HasOSWindowBorder() && bHasSizingFrame;
1649 Ветка препроцессора — #if PLATFORM_MAC // On Mac we depend on system's window resizing
1650   Записывает в bUseOSSizingCursor значение true
1653 Если (!bUseOSSizingCursor && bHasSizingFrame)
1655   Если (WindowZone == EWindowZone::TopLeftBorder || WindowZone == EWindowZone::BottomRightBorder)
1657     Возвращает FCursorReply::Cursor(EMouseCursor::ResizeSouthEast)
1659   Иначе
1659     Если (WindowZone == EWindowZone::BottomLeftBorder || WindowZone == EWindowZone::TopRightBorder)
1661       Возвращает FCursorReply::Cursor(EMouseCursor::ResizeSouthWest)
1663     Иначе
1663       Если (WindowZone == EWindowZone::TopBorder || WindowZone == EWindowZone::BottomBorder)
1665         Возвращает FCursorReply::Cursor(EMouseCursor::ResizeUpDown)
1667       Иначе
1667         Если (WindowZone == EWindowZone::LeftBorder || WindowZone == EWindowZone::RightBorder)
1669           Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
1672 Возвращает FCursorReply::Unhandled()
```

<a id="sym-1568548"></a>

## SWindow::OnIsActiveChanged

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1675 · function

```
bool SWindow::OnIsActiveChanged(const FWindowActivateEvent & ActivateEvent)
```

AST · строки 1675–1752

```
1677 Объявляет — const bool bWasDeactivated = ActivateEvent.GetActivationType() == FWindowActivateEvent::EA_Deactivate;
1678 Если (bWasDeactivated)
1680   Вызывает OnWindowDeactivated.ExecuteIfBound()
1681   Вызывает WindowDeactivatedEvent.Broadcast()
1683   Вызывает WidgetFocusedOnDeactivate.Reset()
1685   Объявляет — const EWindowMode::Type WindowMode = GetWindowMode();
1687   Если (WindowMode != EWindowMode::Fullscreen && WidgetToFocusOnActivate.IsValid() && WidgetToFocusOnActivate.Pin()->HasMouseCapture() && !FSlateApplicationBase::Get().IsExternalUIOpened())
1689     Вызывает WidgetToFocusOnActivate.Reset()
1691   Иначе
1691     Если (SupportsKeyboardFocus())
1694       Записывает в WidgetFocusedOnDeactivate значение (FocusUserIndex == INDEX_NONE) ? FSlateApplicationBase::Get().GetKeyboardFocusedWidget() : FSlateApplicationBase::Get().GetUserFocusedWidget(FocusUserIndex)
1695       Если (!WidgetFocusedOnDeactivate.IsValid())
1697         Записывает в WidgetFocusedOnDeactivate значение FSlateApplicationBase::Get().GetUserFocusedWidget(0)
1701 Иначе
1703   Если (ActivateEvent.GetActivationType() == FWindowActivateEvent::EA_Activate)
1705     Объявляет — TArray< TSharedRef<SWindow> > JustThisWindow;
1706     Вызывает JustThisWindow.Add(SharedThis(this))
1710     Объявляет — TSharedPtr< SWidget > PinnedWidgetToFocus(WidgetToFocusOnActivate.Pin());
1711     Если (PinnedWidgetToFocus.IsValid())
1713       Объявляет — FWidgetPath WidgetToFocusPath;
1714       Если (FSlateWindowHelper::FindPathToWidget(JustThisWindow, PinnedWidgetToFocus.ToSharedRef(), WidgetToFocusPath))
1716         Если (FocusUserIndex == INDEX_NONE)
1718           Вызывает FSlateApplicationBase::Get().SetAllUserFocus(WidgetToFocusPath, EFocusCause::WindowActivate)
1720         Иначе
1722           Вызывает FSlateApplicationBase::Get().SetUserFocus(FocusUserIndex, WidgetToFocusPath, EFocusCause::WindowActivate)
1729     Иначе
1729       Если (SupportsKeyboardFocus())
1731         Объявляет — FWidgetPath WindowWidgetPath;
1732         Объявляет — TSharedRef<SWidget> WindowWidgetToFocus = WidgetFocusedOnDeactivate.IsValid() ? WidgetFocusedOnDeactivate.Pin().ToSharedRef() : AsShared();
1733         Если (FSlateWindowHelper::FindPathToWidget(JustThisWindow, WindowWidgetToFocus, WindowWidgetPath))
1735           Если (FocusUserIndex == INDEX_NONE)
1737             Вызывает FSlateApplicationBase::Get().SetAllUserFocusAllowingDescendantFocus(WindowWidgetPath, EFocusCause::WindowActivate)
1739           Иначе
1741             Вызывает FSlateApplicationBase::Get().SetUserFocusAllowingDescendantFocus(FocusUserIndex, WindowWidgetPath, EFocusCause::WindowActivate)
1747   Вызывает OnWindowActivated.ExecuteIfBound()
1748   Вызывает WindowActivatedEvent.Broadcast()
1751 Возвращает true
```

<a id="sym-1568549"></a>

## SWindow::Maximize

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1754 · function

```
void SWindow::Maximize()
```

AST · строки 1754–1760

```
1756 Если (NativeWindow.IsValid())
1758   Вызывает NativeWindow->Maximize()
```

<a id="sym-1568550"></a>

## SWindow::Restore

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1762 · function

```
void SWindow::Restore()
```

AST · строки 1762–1768

```
1764 Если (NativeWindow.IsValid())
1766   Вызывает NativeWindow->Restore()
```

<a id="sym-1568551"></a>

## SWindow::Minimize

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1770 · function

```
void SWindow::Minimize()
```

AST · строки 1770–1776

```
1772 Если (NativeWindow.IsValid())
1774   Вызывает NativeWindow->Minimize()
```

<a id="sym-1568552"></a>

## SWindow::GetCornerRadius

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1778 · function

```
int32 SWindow::GetCornerRadius()
```

AST · строки 1778–1781

```
1780 Возвращает Style->WindowCornerRadius
```

<a id="sym-1568553"></a>

## SWindow::SupportsKeyboardFocus

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1783 · function

```
bool SWindow::SupportsKeyboardFocus() const
```

AST · строки 1783–1786

```
1785 Возвращает Type != EWindowType::ToolTip && Type != EWindowType::CursorDecorator
```

<a id="sym-1568554"></a>

## SWindow::OnFocusReceived

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1791 · function

```
FReply SWindow::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1791–1794

```
1793 Возвращает FReply::Handled()
```

<a id="sym-1568555"></a>

## SWindow::OnMouseButtonDown

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1796 · function

```
FReply SWindow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1796–1807

```
1798 Если (bDragAnywhere && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
1800   Записывает в MoveResizeZone значение WindowZone
1801   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
1803 Иначе
1805   Возвращает FReply::Unhandled()
```

<a id="sym-1568556"></a>

## SWindow::OnMouseButtonUp

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1809 · function

```
FReply SWindow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1809–1820

```
1811 Если (bDragAnywhere && this->HasMouseCapture() && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
1813   Записывает в MoveResizeZone значение EWindowZone::Unspecified
1814   Возвращает FReply::Handled().ReleaseMouseCapture()
1816 Иначе
1818   Возвращает FReply::Unhandled()
```

<a id="sym-1568557"></a>

## SWindow::OnMouseMove

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1822 · function

```
FReply SWindow::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1822–1834

```
1824 Если ( bDragAnywhere && this->HasMouseCapture() && MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) && MoveResizeZone != EWindowZone::TitleBar )
1826   Вызывает this->MoveWindowTo( ScreenPosition + MouseEvent.GetCursorDelta() )
1827   Возвращает FReply::Handled()
1829 Иначе
1831   Возвращает FReply::Unhandled()
```

<a id="sym-1568558"></a>

## SWindow::ComputeDesiredSize

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1836 · function

```
FVector2D SWindow::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 1836–1839

```
1838 Возвращает SCompoundWidget::ComputeDesiredSize(LayoutScaleMultiplier) * LayoutScaleMultiplier
```

<a id="sym-1568559"></a>

## SWindow::ComputeVolatility

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1841 · function

```
bool SWindow::ComputeVolatility() const
```

AST · строки 1841–1845

```
1844 Возвращает Advanced_IsInvalidationRoot() ? false : SWidget::ComputeVolatility()
```

<a id="sym-1568560"></a>

## SWindow::OnGlobalInvalidationToggled

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1847 · function

```
void SWindow::OnGlobalInvalidationToggled(bool bGlobalInvalidationEnabled)
```

AST · строки 1847–1851

```
1849 Вызывает InvalidateRootChildOrder()
1850 Вызывает UE_LOGF(LogSlate, Log, "Toggling fast path.  New State: %d", bGlobalInvalidationEnabled)
```

<a id="sym-1568561"></a>

## SWindow::GetChildWindows

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1853 · function

```
const TArray<TSharedRef<SWindow>> & SWindow::GetChildWindows() const
```

Границы Ctags · строки 1853–1856

```
1855 Возвращает ChildWindows
```

<a id="sym-1568562"></a>

## SWindow::GetChildWindows

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1858 · function

```
TArray<TSharedRef<SWindow>> & SWindow::GetChildWindows()
```

Границы Ctags · строки 1858–1861

```
1860 Возвращает ChildWindows
```

<a id="sym-1568563"></a>

## SWindow::AddChildWindow

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1863 · function

```
void SWindow::AddChildWindow(const TSharedRef<SWindow> & ChildWindow)
```

AST · строки 1863–1877

```
1865 Объявляет — TSharedPtr<SWindow> PreviousParent = ChildWindow->ParentWindowPtr.Pin();
1866 Если (PreviousParent.IsValid())
1869   Объявляет — const bool bRemovedSuccessfully = PreviousParent->RemoveDescendantWindow(ChildWindow);
1870   Вызывает check(bRemovedSuccessfully)
1873 Записывает в ChildWindow->ParentWindowPtr значение SharedThis(this)
1874 Вызывает ChildWindow->SetWindowBackground(&Style->ChildBackgroundBrush)
1876 Вызывает FSlateApplicationBase::Get().ArrangeWindowToFrontVirtual( ChildWindows, ChildWindow )
```

<a id="sym-1568564"></a>

## SWindow::GetParentWindow

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1879 · function

```
TSharedPtr<SWindow> SWindow::GetParentWindow() const
```

Возвращает результат ParentWindowPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1879–1882

```
1881 Возвращает ParentWindowPtr.Pin()
```

<a id="sym-1568565"></a>

## SWindow::GetTopmostAncestor

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1885 · function

```
TSharedPtr<SWindow> SWindow::GetTopmostAncestor()
```

AST · строки 1885–1894

```
1887 Объявляет — TSharedPtr<SWindow> TopmostParentSoFar = SharedThis(this);
1888 Цикл с условием — while ( TopmostParentSoFar->ParentWindowPtr.IsValid() )
1890   Записывает в TopmostParentSoFar значение TopmostParentSoFar->ParentWindowPtr.Pin()
1893 Возвращает TopmostParentSoFar
```

<a id="sym-1568566"></a>

## SWindow::RemoveDescendantWindow

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1896 · function

```
bool SWindow::RemoveDescendantWindow(const TSharedRef<SWindow> & DescendantToRemove)
```

AST · строки 1896–1912

```
1898 Объявляет — const bool bRemoved = 0 != ChildWindows.Remove(DescendantToRemove);
1900 Цикл — for ( int32 ChildIndex=0; ChildIndex < ChildWindows.Num(); ++ChildIndex )
1902   Объявляет — TSharedRef<SWindow>& ChildWindow = ChildWindows[ChildIndex];
1903   Если ( ChildWindow->RemoveDescendantWindow( DescendantToRemove ))
1906     Вызывает ChildWindow->SetWindowBackground(&Style->BackgroundBrush)
1907     Возвращает true
1911 Возвращает false
```

<a id="sym-1568567"></a>

## SWindow::SetOnWorldSwitchHack

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1914 · function

```
void SWindow::SetOnWorldSwitchHack(FOnSwitchWorldHack & InOnSwitchWorldHack)
```

Выполняет присваивание OnWorldSwitchHack из InOnSwitchWorldHack. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1914–1917

```
1916 Записывает в OnWorldSwitchHack значение InOnSwitchWorldHack
```

<a id="sym-1568568"></a>

## SWindow::SwitchWorlds

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1919 · function

```
int32 SWindow::SwitchWorlds(int32 WorldId) const
```

AST · строки 1919–1922

```
1921 Возвращает OnWorldSwitchHack.IsBound() ? OnWorldSwitchHack.Execute( WorldId ) : false
```

<a id="sym-1568569"></a>

## PointWithinSlateRect

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1924 · function

```
bool PointWithinSlateRect(const FVector2f & Point,const FSlateRect & Rect)
```

AST · строки 1924–1928

```
1926 Возвращает Point.X >= Rect.Left && Point.X < Rect.Right && Point.Y >= Rect.Top && Point.Y < Rect.Bottom
```

<a id="sym-1568570"></a>

## SWindow::GetCurrentWindowZone

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 1930 · function

```
EWindowZone::Type SWindow::GetCurrentWindowZone(UE::Slate::FDeprecateVector2DParameter LocalMousePosition)
```

AST · строки 1930–2031

```
1932 Объявляет — const float WindowDPIScale = FSlateApplicationBase::Get().GetApplicationScale() * (NativeWindow.IsValid() ? GetDPIScaleFactor() : 1.0f);
1934 Объявляет — const FMargin DPIScaledResizeBorder = UserResizeBorder * WindowDPIScale;
1936 Если (FSlateApplicationBase::Get().GetPlatformCursor()->GetType() == EMouseCursor::None)
1938   Возвращает EWindowZone::ClientArea
1940 Если (LocalMousePosition.X >= 0 && LocalMousePosition.X < Size.X && LocalMousePosition.Y >= 0 && LocalMousePosition.Y < Size.Y)
1942   Объявляет — int32 Row = 1;
1943   Объявляет — int32 Col = 1;
1944   Объявляет — EWindowMode::Type Mode = GetWindowMode();
1945   Объявляет — const bool bFullscreen = Mode == EWindowMode::Fullscreen || Mode == EWindowMode::WindowedFullscreen;
1946   Объявляет — const bool bResizable = SizingRule == ESizingRule::UserSized && !bFullscreen && !NativeWindow->IsMaximized();
1947   Если (bResizable)
1949     Если (LocalMousePosition.X < (DPIScaledResizeBorder.Left + 5))
1951       Записывает в Col значение 0
1953     Иначе
1953       Если (LocalMousePosition.X >= Size.X - (DPIScaledResizeBorder.Right + 5))
1955         Записывает в Col значение 2
1958     Если (LocalMousePosition.Y < (DPIScaledResizeBorder.Top + 5))
1960       Записывает в Row значение 0
1962     Иначе
1962       Если (LocalMousePosition.Y >= Size.Y - (DPIScaledResizeBorder.Bottom + 5))
1964         Записывает в Row значение 2
1969     Объявляет — bool bInBorder = LocalMousePosition.X < DPIScaledResizeBorder.Left || LocalMousePosition.X >= Size.X - DPIScaledResizeBorder.Right || LocalMousePosition.Y < DPIScaledResizeBorder.Top || LocalMousePosition.Y >= Size.Y - DPIScaledResizeBorder.Bottom;
1974     Если (!bInBorder)
1976       Записывает в Row значение 1
1977       Записывает в Col значение 1
1981   Объявляет — static const EWindowZone::Type TypeZones[3][3] = { {EWindowZone::TopLeftBorder, EWindowZone::TopBorder, EWindowZone::TopRightBorder}, {EWindowZone::LeftBorder, EWindowZone::ClientArea, EWindowZone::RightBorder}, {EWindowZone::BottomLeftBorder, EWindowZone::BottomBorder, EWindowZone::BottomRightBorder}, };
1988   Объявляет — EWindowZone::Type InZone = TypeZones[Row][Col];
1989   Если (InZone == EWindowZone::ClientArea)
1992     Объявляет — constexpr bool bIgnoreEnabledStatus = false;
1993     Объявляет — FWidgetPath HitTestResults = FSlateApplicationBase::Get().GetHitTesting() .LocateWidgetInWindow(GetPositionInScreen() + LocalMousePosition, SharedThis(this), bIgnoreEnabledStatus, INDEX_NONE);
1995     Если ( HitTestResults.Widgets.Num() > 0 )
1997       Объявляет — const EWindowZone::Type ZoneOverride = HitTestResults.Widgets.Last().Widget->GetWindowZoneOverride();
1998       Если (ZoneOverride != EWindowZone::Unspecified && (bResizable || !EWindowZone::IsBorder(ZoneOverride)))
2001         Записывает в InZone значение ZoneOverride
2003       Иначе
2003         Если ( HitTestResults.Widgets.Last().Widget == AsShared() )
2006           Если ((LocalMousePosition.Y - DPIScaledResizeBorder.Top) < TitleBarSize*WindowDPIScale)
2008             Записывает в InZone значение EWindowZone::TitleBar
2013     Записывает в WindowZone значение InZone
2015   Иначе
2015     Если (FSlateApplicationBase::Get().AnyMenusVisible())
2019       Записывает в WindowZone значение EWindowZone::ClientArea
2021     Иначе
2023       Записывает в WindowZone значение InZone
2026 Иначе
2028   Записывает в WindowZone значение EWindowZone::NotInWindow
2030 Возвращает WindowZone
```

<a id="sym-1568571"></a>

## SWindow::SWindow

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 2036 · function

```
SWindow::SWindow()
```

AST · строки 2036–2087

```
2037 Инициализирует — : bDragAnywhere( false ) , Opacity( 1.0f ) , SizingRule( ESizingRule::UserSized ) , TransparencySupport( EWindowTransparency::None ) , bIsPopupWindow( false ) , bIsTopmostWindow( false ) , bSizeWillChangeOften( false ) , bInitiallyMaximized( false ) , bInitiallyMinimized(false) , bHasEverBeenShown( false ) , bFocusWhenFirstShown( true ) , bHasOSWindowBorder( false ) , bHasCloseButton( false ) , bHasMinimizeButton( false ) , bHasMaximizeButton( false ) , bHasSizingFrame( false ) , bIsModalWindow( false ) , bIsMirrorWindow( false ) , bShouldPreserveAspectRatio( false ) , bManualManageDPI( false ) , bAllowFastUpdate( false ) , bAcceptsInput( true ) , WindowActivationPolicy( EWindowActivationPolicy::Always ) , InitialDesiredScreenPosition( FVector2f::ZeroVector ) , InitialDesiredSize( FVector2f::ZeroVector ) , ScreenPosition( FVector2f::ZeroVector ) , PreFullscreenPosition( FVector2f::ZeroVector ) , Size( FVector2f::ZeroVector ) , ViewportSize( FVector2f::ZeroVector ) , ViewportScaleUIOverride( -1.f ) , TitleBarSize( SWindowDefs::DefaultTitleBarSize ) , ContentSlot(nullptr) , Style( &FCoreStyle::Get().GetWidgetStyle<FWindowStyle>("Window") ) , WindowBackground( &Style->BackgroundBrush ) , HittestGrid(MakeUnique<FHittestGrid>()) , bShouldShowWindowContentDuringOverlay( false ) , ExpectedMaxWidth( INDEX_NONE ) , ExpectedMaxHeight( INDEX_NONE ) , FocusUserIndex( INDEX_NONE ) , TitleBar() , bIsDrawingEnabled( true )
2080 Записывает в bHasCustomPrepass значение true
2081 Вызывает SetInvalidationRootWidget(*this)
2082 Вызывает SetInvalidationRootHittestGrid(*HittestGrid)
2084 Ветка препроцессора — #if WITH_ACCESSIBILITY
2085   Записывает в AccessibleBehavior значение EAccessibleBehavior::Auto
```

<a id="sym-1568572"></a>

## SWindow::~SWindow

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 2089 · function

```
SWindow::~SWindow()
```

AST · строки 2089–2092

```
2091 Вызывает check(IsInGameThread())
```

<a id="sym-1568573"></a>

## SWindow::GetRootWidget

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 2094 · function

```
TSharedRef<SWidget> SWindow::GetRootWidget()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2094–2097

```
2096 Возвращает AsShared()
```

<a id="sym-1568574"></a>

## SWindow::PaintSlowPath

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 2099 · function

```
int32 SWindow::PaintSlowPath(const FSlateInvalidationContext & Context)
```

AST · строки 2099–2120

```
2101 Вызывает HittestGrid->Clear()
2103 Объявляет — const FSlateRect WindowCullingBounds = GetClippingRectangleInWindow();
2104 Объявляет — const int32 LayerId = 0;
2105 Объявляет — const FGeometry WindowGeometry = GetWindowGeometryInWindow();
2107 Объявляет — int32 MaxLayerId = 0;
2112 Записывает в MaxLayerId значение Paint(*Context.PaintArgs, WindowGeometry, WindowCullingBounds, *Context.WindowElementList, LayerId, Context.WidgetStyle, Context.bParentEnabled)
2119 Возвращает MaxLayerId
```

<a id="sym-1568575"></a>

## SWindow::PaintWindow

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 2122 · function

```
int32 SWindow::PaintWindow(double CurrentTime,float DeltaTime,FSlateWindowElementList & OutDrawElements,const FWidgetStyle & InWidgetStyle,bool bParentEnabled)
```

AST · строки 2122–2189

```
2124 Вызывает UE_SLATE_CRASH_REPORTER_PAINT_SCOPE(*this)
2126 Вызывает OutDrawElements.BeginDeferredGroup()
2128 Объявляет — const bool HittestCleared = HittestGrid->SetHittestArea(GetPositionInScreen(), GetViewportSize());
2131 Объявляет — FPaintArgs PaintArgs(nullptr, GetHittestGrid(), GetPositionInScreen(), CurrentTime, DeltaTime);
2133 Объявляет — FSlateInvalidationContext Context(OutDrawElements, InWidgetStyle);
2134 Записывает в Context.bParentEnabled значение bParentEnabled
2136 Записывает в Context.bAllowFastPathUpdate значение Advanced_IsInvalidationRoot()
2137 Записывает в Context.LayoutScaleMultiplier значение FSlateApplicationBase::Get().GetApplicationScale() * GetDPIScaleFactor()
2138 Записывает в Context.PaintArgs значение &PaintArgs
2139 Записывает в Context.IncomingLayerId значение 0
2140 Записывает в Context.CullingRect значение GetClippingRectangleInWindow()
2143 Записывает в PersistentState.AllottedGeometry значение GetWindowGeometryInWindow()
2144 Записывает в PersistentState.CullingBounds значение GetClippingRectangleInWindow()
2145 Если (!GetVisibilityAttribute().IsBound())
2147   Вызывает SetVisibility(GetWindowVisibility())
2151 Объявляет — FSlateInvalidationResult Result = PaintInvalidationRoot(Context);
2153 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
2154   Если (GSlateHitTestGridDebugging)
2156     Объявляет — const FGeometry& WindowGeometry = GetWindowGeometryInWindow();
2157     Вызывает HittestGrid->DisplayGrid(INT_MAX, WindowGeometry, OutDrawElements)
2159   Если (GSlateNavigationDebugging)
2161     Объявляет — const FGeometry& WindowGeometry = GetWindowGeometryInWindow();
2162     Вызывает HittestGrid->DisplayNavigation(INT_MAX, WindowGeometry, OutDrawElements)
2166 Вызывает OutDrawElements.EndDeferredGroup()
2168 Если (Context.bAllowFastPathUpdate)
2170   Вызывает OutDrawElements.PushCachedElementData(GetCachedElements())
2173 Если (OutDrawElements.ShouldResolveDeferred())
2175   Записывает в Result.MaxLayerIdPainted значение OutDrawElements.PaintDeferred(Result.MaxLayerIdPainted, Context.CullingRect)
2178 Если (Context.bAllowFastPathUpdate)
2180   Вызывает OutDrawElements.PopCachedElementData()
2183 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
2184   Вызывает FSlateDebugging::PaintDebugElements.Broadcast(PaintArgs, GetWindowGeometryInWindow(), OutDrawElements, Result.MaxLayerIdPainted)
2187 Возвращает Result.MaxLayerIdPainted
```

<a id="sym-1568576"></a>

## SWindow::OnPaint

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 2191 · function

```
int32 SWindow::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 2191–2195

```
2193 Объявляет — int32 MaxLayer = SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
2194 Возвращает MaxLayer
```

<a id="sym-1568577"></a>

## SWindow::GetTitleBarSize

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 2197 · function

```
FOptionalSize SWindow::GetTitleBarSize() const
```

AST · строки 2197–2200

```
2199 Возвращает TitleBarSize
```

<a id="sym-1568578"></a>

## SWindow::GetDesiredSizeDesktopPixels

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 2203 · function

```
UE::Slate::FDeprecateVector2DResult SWindow::GetDesiredSizeDesktopPixels() const
```

Возвращает результат this->GetDesiredSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2203–2209

```
2208 Возвращает this->GetDesiredSize()
```

<a id="sym-1568579"></a>

## SWindow::SetFullWindowOverlayContent

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 2211 · function

```
void SWindow::SetFullWindowOverlayContent(TSharedPtr<SWidget> InContent)
```

AST · строки 2211–2232

```
2213 Если ( FullWindowOverlayWidget.IsValid() )
2216   Вызывает WindowOverlay->RemoveSlot( FullWindowOverlayWidget.ToSharedRef() )
2217   Вызывает FullWindowOverlayWidget.Reset()
2220 Если ( InContent.IsValid() )
2222   Записывает в FullWindowOverlayWidget значение InContent
2225   Операция — WindowOverlay->AddSlot( 1 ) [ InContent.ToSharedRef() ]
2231 Вызывает UpdateWindowContentVisibility()
```

<a id="sym-1568580"></a>

## SWindow::SetWindowMode

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 2235 · function

```
void SWindow::SetWindowMode(EWindowMode::Type NewWindowMode)
```

AST · строки 2235–2273

```
2237 Объявляет — EWindowMode::Type CurrentWindowMode = NativeWindow->GetWindowMode();
2239 Если ( CurrentWindowMode != NewWindowMode )
2241   Объявляет — bool bFullscreen = NewWindowMode != EWindowMode::Windowed;
2243   Объявляет — bool bWasFullscreen = CurrentWindowMode != EWindowMode::Windowed;
2246   Если ( bFullscreen )
2248     Записывает в PreFullscreenPosition значение ScreenPosition
2251   Записывает в bIsDrawingEnabled значение false
2253   Вызывает NativeWindow->SetWindowMode( NewWindowMode )
2255   Объявляет — const FVector2f vp = IsMirrorWindow() ? GetSizeInScreen() : GetViewportSize();
2256   Вызывает FSlateApplicationBase::Get().GetRenderer()->UpdateFullscreenState(SharedThis(this), (uint32)vp.X, (uint32)vp.Y)
2258   Если ( TitleArea.IsValid() )
2261     Вызывает TitleArea->SetVisibility( (NewWindowMode == EWindowMode::Fullscreen || NewWindowMode == EWindowMode::WindowedFullscreen ) ? EVisibility::Collapsed : EVisibility::Visible )
2264   Если ( bWasFullscreen )
2267     Вызывает MoveWindowTo(PreFullscreenPosition)
2270   Записывает в bIsDrawingEnabled значение true
```

<a id="sym-1568581"></a>

## SWindow::HasFullWindowOverlayContent

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 2275 · function

```
bool SWindow::HasFullWindowOverlayContent() const
```

Возвращает результат FullWindowOverlayWidget.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2275–2278

```
2277 Возвращает FullWindowOverlayWidget.IsValid()
```

<a id="sym-1568582"></a>

## SWindow::BeginFullWindowOverlayTransition

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 2280 · function

```
void SWindow::BeginFullWindowOverlayTransition()
```

AST · строки 2280–2284

```
2282 Записывает в bShouldShowWindowContentDuringOverlay значение true
2283 Вызывает UpdateWindowContentVisibility()
```

<a id="sym-1568583"></a>

## SWindow::EndFullWindowOverlayTransition

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 2286 · function

```
void SWindow::EndFullWindowOverlayTransition()
```

AST · строки 2286–2290

```
2288 Записывает в bShouldShowWindowContentDuringOverlay значение false
2289 Вызывает UpdateWindowContentVisibility()
```

<a id="sym-1568584"></a>

## SWindow::SetNativeWindowButtonsVisibility

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 2292 · function

```
void SWindow::SetNativeWindowButtonsVisibility(bool bVisible)
```

AST · строки 2292–2298

```
2294 Если (NativeWindow.IsValid())
2296   Вызывает NativeWindow->SetNativeWindowButtonsVisibility(bVisible)
```

<a id="sym-1568585"></a>

## SWindow::TriggerPlayMorphSequence

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 2300 · function

```
EActiveTimerReturnType SWindow::TriggerPlayMorphSequence(double InCurrentTime,float InDeltaTime)
```

AST · строки 2300–2304

```
2302 Вызывает Morpher.Sequence.Play( this->AsShared() )
2303 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1568586"></a>

## SWindow::SetWindowBackground

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 2306 · function

```
void SWindow::SetWindowBackground(const FSlateBrush * InWindowBackground)
```

AST · строки 2306–2313

```
2308 Записывает в WindowBackground значение InWindowBackground
2309 Если (WindowBackgroundImage)
2311   Вызывает WindowBackgroundImage->SetImage(WindowBackground)
```

<a id="sym-1568587"></a>

## SWindow::UpdateWindowContentVisibility

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 2315 · function

```
void SWindow::UpdateWindowContentVisibility()
```

AST · строки 2315–2340

```
2319 Записывает в WindowContentVisibility значение (bShouldShowWindowContentDuringOverlay == true || !FullWindowOverlayWidget.IsValid()) ? EVisibility::SelfHitTestInvisible : EVisibility::Hidden
2321 Если (WindowBackgroundImage.IsValid())
2323   Вызывает WindowBackgroundImage->SetVisibility(WindowContentVisibility)
2326 Если (WindowBorder.IsValid())
2328   Вызывает WindowBorder->SetVisibility(WindowContentVisibility)
2331 Если (WindowOutline.IsValid())
2333   Вызывает WindowOutline->SetVisibility(WindowContentVisibility)
2336 Если (ContentAreaVBox.IsValid())
2338   Вызывает ContentAreaVBox->SetVisibility(WindowContentVisibility)
```

<a id="sym-1568588"></a>

## FScopedSwitchWorldHack::FScopedSwitchWorldHack

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 2343 · function

```
FScopedSwitchWorldHack::FScopedSwitchWorldHack(const FWidgetPath & WidgetPath)
```

AST · строки 2343–2351

```
2344 Инициализирует — : Window( WidgetPath.TopLevelWindow ) , WorldId( -1 )
2347 Если ( Window.IsValid() )
2349   Записывает в WorldId значение Window->SwitchWorlds( WorldId )
```

<a id="sym-1568589"></a>

## SWindow::CreateAccessibleWidget

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 2355 · function

```
TSharedRef<FSlateAccessibleWidget> SWindow::CreateAccessibleWidget()
```

AST · строки 2355–2358

```
2357 Возвращает MakeShareable<FSlateAccessibleWidget>(new FSlateAccessibleWindow(SharedThis(this)))
```

<a id="sym-1568590"></a>

## SWindow::GetDefaultAccessibleText

Source/Runtime/SlateCore/Private/Widgets/SWindow.cpp, строка 2360 · function

```
TOptional<FText> SWindow::GetDefaultAccessibleText(EAccessibleType AccessibleType) const
```

Возвращает результат GetTitle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2360–2363

```
2362 Возвращает GetTitle()
```

<a id="sym-1568591"></a>

## FCurveHandle::FCurveHandle

Source/Runtime/SlateCore/Public/Animation/CurveHandle.h, строка 47 · prototype

```
FCurveHandle::FCurveHandle(const struct FCurveSequence * InOwnerSequence=nullptr,int32 InCurveIndex=0)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565354)

Комментарий исходника

```
Creates and initializes a curve handle.

@param InOwnerSequence The curve sequence that owns this handle.
@param InCurveIndex The index of this handle.
```

<a id="sym-1568592"></a>

## FCurveHandle::GetLerp

Source/Runtime/SlateCore/Public/Animation/CurveHandle.h, строка 57 · prototype

```
float FCurveHandle::GetLerp() const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565355)

Комментарий исходника

```
Gets the linearly interpolated value between 0 and 1 for this curve.

@return Lerp value.
@see GetLerpLooping
```

<a id="sym-1568593"></a>

## FCurveHandle::IsInitialized

Source/Runtime/SlateCore/Public/Animation/CurveHandle.h, строка 65 · function

```
bool FCurveHandle::IsInitialized() const
```

AST · строки 65–68

```
67 Возвращает (OwnerSequence != nullptr)
```

<a id="sym-1568594"></a>

## FCurveHandle::ApplyEasing

Source/Runtime/SlateCore/Public/Animation/CurveHandle.h, строка 73 · prototype

```
float FCurveHandle::ApplyEasing(float Time,ECurveEaseFunction EaseType)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565356)

Комментарий исходника

```
Applies animation easing to lerp value
```

<a id="sym-1568595"></a>

## FCurveSequence::FSlateCurve::FSlateCurve

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 33 · function

```
FCurveSequence::FSlateCurve::FSlateCurve(float InStartTime,float InDurationSeconds,const ECurveEaseFunction InEaseFunction)
```

AST · строки 33–38

```
34 Инициализирует — : DurationSeconds(InDurationSeconds) , StartTime(InStartTime) , EaseFunction(InEaseFunction)
37 Пустое тело функции.
```

<a id="sym-1568596"></a>

## FCurveSequence::FCurveSequence

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 54 · prototype

```
FCurveSequence::FCurveSequence()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565357)

Комментарий исходника

```
Default constructor
```

<a id="sym-1568597"></a>

## FCurveSequence::~FCurveSequence

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 57 · prototype

```
FCurveSequence::~FCurveSequence()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565359)

Комментарий исходника

```
Makes sure the active timer is unregistered
```

<a id="sym-1568598"></a>

## FCurveSequence::FCurveSequence

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 67 · prototype

```
FCurveSequence::FCurveSequence(const float InStartTimeSeconds,const float InDurationSeconds,const ECurveEaseFunction InEaseFunction=ECurveEaseFunction::Linear)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565358)

Комментарий исходника

```
Construct by adding a single animation curve to this sequence.  Does not provide access to the curve though.

@param InStartTimeSeconds   When to start this curve.
@param InDurationSeconds    How long this curve lasts.
@param InEaseFunction       Easing function to use for this curve.  Defaults to Linear.  Use this to smooth out your animation transitions.
@return A FCurveHandle that can be used to get the value of this curve after the animation starts playing.
```

<a id="sym-1568599"></a>

## FCurveSequence::AddCurve

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 77 · prototype

```
FCurveHandle FCurveSequence::AddCurve(const float InStartTimeSeconds,const float InDurationSeconds,const ECurveEaseFunction InEaseFunction=ECurveEaseFunction::Linear)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565360)

Комментарий исходника

```
Add a new curve at a given time and offset.

@param InStartTimeSeconds   When to start this curve.
@param InDurationSeconds    How long this curve lasts.
@param InEaseFunction       Easing function to use for this curve.  Defaults to Linear.  Use this to smooth out your animation transitions.
@return A FCurveHandle that can be used to get the value of this curve after the animation starts playing.
```

<a id="sym-1568600"></a>

## FCurveSequence::AddCurveRelative

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 92 · prototype

```
FCurveHandle FCurveSequence::AddCurveRelative(const float InOffset,const float InDurationSecond,const ECurveEaseFunction InEaseFunction=ECurveEaseFunction::Linear)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565361)

Комментарий исходника

```
Add a new curve relative to the current end of the sequence. Makes stacking easier.
e.g. doing 
    AddCurveRelative(0,5);
    AddCurveRelative(0,3);
Is equivalent to
    AddCurve(0,5);
    AddCurve(5,3)

@param InOffset             Offset from the last curve in the sequence.
@param InDurationSecond     How long this curve lasts.
@param InEaseFunction       Easing function to use for this curve.  Defaults to Linear.  Use this to smooth out your animation transitions.
```

<a id="sym-1568601"></a>

## FCurveSequence::Play

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 102 · prototype

```
void FCurveSequence::Play(const TSharedRef<SWidget> & InOwnerWidget,bool bPlayLooped=false,const float StartAtTime=0.0f,bool bRequiresActiveTimer=true)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565362)

Комментарий исходника

```
Start playing this curve sequence. Registers an active timer with the widget being animated.

@param InOwnerWidget The widget that is being animated by this sequence.
@param bPlayLooped True if the curve sequence should play continually on a loop. Note that the active timer will persist until this sequence is paused or jumped to the start/end.
@param StartAtTime The relative time within the animation at which to begin playing (i.e. 0.0f is the beginning).
@param bRequiresActiveTimer	Whether or not we need to register an active timer on the widget to keep slate ticking while the animation is playing.  If that is not necessary in your use case, you can set it to false for a small performance boost
```

<a id="sym-1568602"></a>

## FCurveSequence::Play

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 107 · prototype

```
void FCurveSequence::Play(const FTickerDelegate & InDelegate,bool bPlayLooped=false,const float StartAtTime=0.0f)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565363)

Комментарий исходника

```
Plays the curve sequence for a ticker, rather than a widget.
```

<a id="sym-1568603"></a>

## FCurveSequence::PlayReverse

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 117 · prototype

```
void FCurveSequence::PlayReverse(const TSharedRef<SWidget> & InOwnerWidget,bool bPlayLooped=false,const float StartAtTime=0.0f,bool bRequiresActiveTimer=true)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565365)

Комментарий исходника

```
Start playing this curve sequence in reverse. Registers an active timer for the widget using the sequence.

@param InOwnerWidget The widget that is being animated by this sequence.
@param bPlayLooped True if the curve sequence should play continually on a loop. Note that the active timer will persist until this sequence is paused or jumped to the start/end.
@param StartAtTime The relative time within the animation at which to begin playing (i.e. 0.0f is the beginning).
@param bRequiresActiveTimer	Whether or not we need to register an active timer on the widget to keep slate ticking while the animation is playing.  If that is not necessary in your use case, you can set it to false for a small performance boost
```

<a id="sym-1568604"></a>

## FCurveSequence::Reverse

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 120 · prototype

```
void FCurveSequence::Reverse()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565364)

Комментарий исходника

```
Reverse the direction of an in-progress animation
```

<a id="sym-1568605"></a>

## FCurveSequence::Pause

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 123 · prototype

```
void FCurveSequence::Pause()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565366)

Комментарий исходника

```
Pause this curve sequence.
```

<a id="sym-1568606"></a>

## FCurveSequence::Resume

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 126 · prototype

```
void FCurveSequence::Resume()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565367)

Комментарий исходника

```
Unpause this curve sequence to resume play.
```

<a id="sym-1568607"></a>

## FCurveSequence::PlayRelative

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 129 · prototype

```
void FCurveSequence::PlayRelative(const TSharedRef<SWidget> & InOwnerWidget,bool bForward)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565368)

Комментарий исходника

```
Plays forward if it can, otherwise holds it at the end of the animation, if we play in reverse it will reverse the animation if it can
```

<a id="sym-1568608"></a>

## FCurveSequence::IsPlaying

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 136 · prototype

```
bool FCurveSequence::IsPlaying() const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565369)

Комментарий исходника

```
Checks whether the sequence is currently playing.

@return true if playing, false otherwise.
```

<a id="sym-1568609"></a>

## FCurveSequence::GetSequenceTime

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 139 · prototype

```
float FCurveSequence::GetSequenceTime() const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565371)

Комментарий исходника

```
@return the current time relative to the beginning of the sequence.
```

<a id="sym-1568610"></a>

## FCurveSequence::IsInReverse

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 142 · prototype

```
bool FCurveSequence::IsInReverse() const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565372)

Комментарий исходника

```
@return true if the animation is in reverse
```

<a id="sym-1568611"></a>

## FCurveSequence::IsForward

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 145 · prototype

```
bool FCurveSequence::IsForward() const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565373)

Комментарий исходника

```
@return true if the animation is in forward gear
```

<a id="sym-1568612"></a>

## FCurveSequence::JumpToStart

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 148 · prototype

```
void FCurveSequence::JumpToStart()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565374)

Комментарий исходника

```
Jumps immediately to the beginning of the animation sequence
```

<a id="sym-1568613"></a>

## FCurveSequence::JumpToEnd

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 151 · prototype

```
void FCurveSequence::JumpToEnd()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565375)

Комментарий исходника

```
Jumps immediately to the end of the animation sequence
```

<a id="sym-1568614"></a>

## FCurveSequence::IsAtStart

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 154 · prototype

```
bool FCurveSequence::IsAtStart() const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565376)

Комментарий исходника

```
Is the sequence at the start?
```

<a id="sym-1568615"></a>

## FCurveSequence::IsAtEnd

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 157 · prototype

```
bool FCurveSequence::IsAtEnd() const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565377)

Комментарий исходника

```
Is the sequence at the end?
```

<a id="sym-1568616"></a>

## FCurveSequence::IsLooping

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 160 · prototype

```
bool FCurveSequence::IsLooping() const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565378)

Комментарий исходника

```
Is the sequence looping?
```

<a id="sym-1568617"></a>

## FCurveSequence::GetLerp

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 168 · prototype

```
float FCurveSequence::GetLerp() const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565379)

Комментарий исходника

```
For single-curve animations, returns the interpolation alpha for the animation.  If you call this function
on a sequence with multiple curves, an assertion will trigger.

@return A linearly interpolated value between 0 and 1 for this curve.
```

<a id="sym-1568618"></a>

## FCurveSequence::GetCurve

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 175 · prototype

```
const FCurveSequence::FSlateCurve & FCurveSequence::GetCurve(int32 CurveIndex) const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565380)

Комментарий исходника

```
@param CurveIndex  Index of a curve in the curves array.

@return A curve given the index into the curves array
```

<a id="sym-1568619"></a>

## FCurveSequence::SetStartTime

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 180 · prototype

```
void FCurveSequence::SetStartTime(double InStartTime)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565370)

Комментарий исходника

```
@param InStartTime  when this curve sequence started playing
```

<a id="sym-1568620"></a>

## FCurveSequence::RegisterActiveTimerIfNeeded

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 184 · prototype

```
void FCurveSequence::RegisterActiveTimerIfNeeded(TSharedRef<SWidget> InOwnerWidget)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565381)

Комментарий исходника

```
Helper to take care of registering the active timer
```

<a id="sym-1568621"></a>

## FCurveSequence::TickPlay

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 187 · prototype

```
bool FCurveSequence::TickPlay(float InDeltaTime,FTickerDelegate InUserDelegate)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565382)

Комментарий исходника

```
Tick callback from the Ticker based plays.
```

<a id="sym-1568622"></a>

## FCurveSequence::EnsureSlateTickDuringAnimation

Source/Runtime/SlateCore/Public/Animation/CurveSequence.h, строка 190 · prototype

```
EActiveTimerReturnType FCurveSequence::EnsureSlateTickDuringAnimation(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565383)

Комментарий исходника

```
Hollow active timer to ensure a Slate Tick/Paint pass while the sequence is playing
```

<a id="sym-1568623"></a>

## TSpring1D::FSpringConfig::FSpringConfig

Source/Runtime/SlateCore/Public/Animation/SlateSprings.h, строка 42 · function

```
TSpring1D::FSpringConfig::FSpringConfig()
```

AST · строки 42–49

```
43 Инициализирует — : SpringConstant( FloatType( 20.0 ) ), SpringLength( FloatType( 0.0 ) ), DampConstant( FloatType( 0.5 ) ), SnappingEpsilon( FloatType( 0.01 ) ), bSkipAnimationOnHitches( true )
48 Пустое тело функции.
```

<a id="sym-1568624"></a>

## TSpring1D::TSpring1D

Source/Runtime/SlateCore/Public/Animation/SlateSprings.h, строка 57 · function

```
TSpring1D::TSpring1D()
```

AST · строки 57–62

```
58 Инициализирует — : Position( 0.0 ), Target( 0.0 ), PreviousTarget( 0.0 )
61 Пустое тело функции.
```

<a id="sym-1568625"></a>

## TSpring1D::TSpring1D

Source/Runtime/SlateCore/Public/Animation/SlateSprings.h, строка 68 · function

```
TSpring1D::TSpring1D(FloatType InPosition)
```

AST · строки 68–73

```
69 Инициализирует — : Position( InPosition ), Target( InPosition ), PreviousTarget( InPosition )
72 Пустое тело функции.
```

<a id="sym-1568626"></a>

## TSpring1D::SetConfig

Source/Runtime/SlateCore/Public/Animation/SlateSprings.h, строка 81 · function

```
void TSpring1D::SetConfig(const FSpringConfig & InConfig)
```

Выполняет присваивание Config из InConfig. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–84

```
83 Записывает в Config значение InConfig
```

<a id="sym-1568627"></a>

## TSpring1D::SetPosition

Source/Runtime/SlateCore/Public/Animation/SlateSprings.h, строка 92 · function

```
void TSpring1D::SetPosition(FloatType InPosition)
```

AST · строки 92–97

```
94 Записывает в Position значение InPosition
95 Записывает в Target значение InPosition
96 Записывает в PreviousTarget значение InPosition
```

<a id="sym-1568628"></a>

## TSpring1D::GetPosition

Source/Runtime/SlateCore/Public/Animation/SlateSprings.h, строка 105 · function

```
FloatType TSpring1D::GetPosition() const
```

AST · строки 105–108

```
107 Возвращает Position
```

<a id="sym-1568629"></a>

## TSpring1D::SetTarget

Source/Runtime/SlateCore/Public/Animation/SlateSprings.h, строка 116 · function

```
void TSpring1D::SetTarget(FloatType InTarget)
```

Выполняет присваивание Target из InTarget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–119

```
118 Записывает в Target значение InTarget
```

<a id="sym-1568630"></a>

## TSpring1D::GetTarget

Source/Runtime/SlateCore/Public/Animation/SlateSprings.h, строка 127 · function

```
FloatType TSpring1D::GetTarget() const
```

AST · строки 127–130

```
129 Возвращает Target
```

<a id="sym-1568631"></a>

## TSpring1D::IsAtRest

Source/Runtime/SlateCore/Public/Animation/SlateSprings.h, строка 133 · function

```
bool TSpring1D::IsAtRest()
```

Результат определяет оператор == для левого операнда Target и правого операнда Position.

AST · строки 133–136

```
135 Возвращает Target == Position
```

<a id="sym-1568632"></a>

## TSpring1D::Tick

Source/Runtime/SlateCore/Public/Animation/SlateSprings.h, строка 143 · function

```
void TSpring1D::Tick(float InQuantum)
```

AST · строки 143–186

```
145 Объявляет — const float MaxQuantum = 1.0f / 8.0f;
146 Если ( InQuantum > MaxQuantum )
150   Если ( Config.bSkipAnimationOnHitches )
152     Записывает в Position значение PreviousTarget = Target
154   Иначе
158     Записывает в InQuantum значение MaxQuantum
162 Объявляет — const FloatType Disp = Target - Position;
163 Объявляет — const FloatType DispLength = FMath::Abs( Disp );
164 Если ( DispLength > Config.SnappingEpsilon )
166   Объявляет — const FloatType ForceDirection = Disp >= 0.0f ? 1.0f : -1.0f;
167   Объявляет — const FloatType TargetDisp = Target - PreviousTarget;
168   Объявляет — const FloatType VelocityOfTarget = TargetDisp * InQuantum;
169   Объявляет — const FloatType DistBetweenDisplacements = FMath::Abs( Disp - VelocityOfTarget );
171   Объявляет — const FloatType ForceAmount = Config.SpringConstant * FMath::Max< FloatType >( 0.0, DispLength - Config.SpringLength ) + Config.DampConstant * DistBetweenDisplacements;
176   Обновляет Position операцией += с ForceDirection * FMath::Min( DispLength, ForceAmount * InQuantum )
180 Если ( FMath::Abs( Position - Target ) < Config.SnappingEpsilon )
182   Записывает в Position значение Target
185 Записывает в PreviousTarget значение Target
```

<a id="sym-1568633"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 15 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnDebugSafeZoneChanged,const FMargin &,bool)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDebugSafeZoneChanged,const FMargin &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1568634"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 16 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnConstrainedAspectRatioChanged,const float &)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConstrainedAspectRatioChanged,const float &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1568635"></a>

## FWindowTitleBarArgs::FWindowTitleBarArgs

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 35 · function

```
FWindowTitleBarArgs::FWindowTitleBarArgs(const TSharedRef<SWindow> & InWindow)
```

AST · строки 35–38

```
36 Инициализирует — : Window(InWindow) , CenterContentAlignment(HAlign_Fill)
38 Пустое тело функции.
```

<a id="sym-1568636"></a>

## IWindowTitleBar::Flash

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 59 · prototype

```
void IWindowTitleBar::Flash()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568637"></a>

## IWindowTitleBar::UpdateWindowMenu

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 60 · prototype

```
void IWindowTitleBar::UpdateWindowMenu(TSharedPtr<SWidget> MenuContent)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568638"></a>

## IWindowTitleBar::UpdateBackgroundContent

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 61 · prototype

```
void IWindowTitleBar::UpdateBackgroundContent(TSharedPtr<SWidget> BackgroundContent)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568639"></a>

## IWindowTitleBar::SetAllowMenuBar

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 62 · prototype

```
void IWindowTitleBar::SetAllowMenuBar(bool bInAllowMenuBar)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568640"></a>

## FHitTesting::FHitTesting

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 74 · function

```
FHitTesting::FHitTesting(FSlateApplicationBase * InSlateApplication)
```

AST · строки 74–77

```
75 Инициализирует — : SlateApp(InSlateApplication)
76 Пустое тело функции.
```

<a id="sym-1568641"></a>

## FHitTesting::LocateWidgetInWindow

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 86 · prototype

```
FWidgetPath FHitTesting::LocateWidgetInWindow(FVector2f ScreenspaceMouseCoordinate,const TSharedRef<SWindow> & Window,bool bIgnoreEnabledStatus,int32 UserIndex) const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565394)

Комментарий исходника

```
@see FSlateApplicationBase::LocateWidgetInWindow
```

<a id="sym-1568642"></a>

## FSlateApplicationBase::FSlateApplicationBase

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 118 · prototype

```
FSlateApplicationBase::FSlateApplicationBase()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565395)

<a id="sym-1568643"></a>

## FSlateApplicationBase::~FSlateApplicationBase

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 119 · prototype

```
FSlateApplicationBase::~FSlateApplicationBase()
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1568644"></a>

## FSlateApplicationBase::IsActive

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 126 · prototype

```
bool FSlateApplicationBase::IsActive() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568645"></a>

## FSlateApplicationBase::GetRenderer

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 133 · function

```
FSlateRenderer * FSlateApplicationBase::GetRenderer() const
```

Возвращает результат Renderer.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает Renderer.Get()
```

<a id="sym-1568646"></a>

## FSlateApplicationBase::AddWindow

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 150 · prototype

```
TSharedRef<SWindow> FSlateApplicationBase::AddWindow(TSharedRef<SWindow> InSlateWindow,const bool bShowImmediately=true)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568647"></a>

## FSlateApplicationBase::ArrangeWindowToFrontVirtual

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 155 · prototype

```
void FSlateApplicationBase::ArrangeWindowToFrontVirtual(TArray<TSharedRef<SWindow>> & Windows,const TSharedRef<SWindow> & WindowToBringToFront)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568648"></a>

## FSlateApplicationBase::FindPathToWidget

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 167 · prototype

```
bool FSlateApplicationBase::FindPathToWidget(TSharedRef<const SWidget> InWidget,FWidgetPath & OutWidgetPath,EVisibility VisibilityFilter=EVisibility::Visible)
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568649"></a>

## FSlateApplicationBase::FindWidgetWindow

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 175 · prototype

```
TSharedPtr<SWindow> FSlateApplicationBase::FindWidgetWindow(TSharedRef<const SWidget> InWidget) const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568650"></a>

## FSlateApplicationBase::GetActiveTopLevelWindow

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 182 · prototype

```
TSharedPtr<SWindow> FSlateApplicationBase::GetActiveTopLevelWindow() const
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568651"></a>

## FSlateApplicationBase::GetActiveTopLevelRegularWindow

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 189 · prototype

```
TSharedPtr<SWindow> FSlateApplicationBase::GetActiveTopLevelRegularWindow() const
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568652"></a>

## FSlateApplicationBase::GetTopLevelWindows

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 196 · prototype

```
const TArray<TSharedRef<SWindow>> FSlateApplicationBase::GetTopLevelWindows() const
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568653"></a>

## FSlateApplicationBase::GetAppIcon

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 203 · prototype

```
const FSlateBrush * FSlateApplicationBase::GetAppIcon() const
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568654"></a>

## FSlateApplicationBase::GetAppIconSmall

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 204 · prototype

```
const FSlateBrush * FSlateApplicationBase::GetAppIconSmall() const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568655"></a>

## FSlateApplicationBase::GetApplicationScale

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 211 · prototype

```
float FSlateApplicationBase::GetApplicationScale() const
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568656"></a>

## FSlateApplicationBase::GetCurrentTime

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 221 · prototype

```
const double FSlateApplicationBase::GetCurrentTime() const
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568657"></a>

## FSlateApplicationBase::GetCursorPos

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 228 · prototype

```
UE::Slate::FDeprecateVector2DResult FSlateApplicationBase::GetCursorPos() const
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568658"></a>

## FSlateApplicationBase::GetLastCursorPos

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 235 · prototype

```
UE::Slate::FDeprecateVector2DResult FSlateApplicationBase::GetLastCursorPos() const
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568659"></a>

## FSlateApplicationBase::GetCursorSize

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 242 · prototype

```
UE::Slate::FDeprecateVector2DResult FSlateApplicationBase::GetCursorSize() const
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568660"></a>

## FSlateApplicationBase::GetSoftwareCursorAvailable

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 249 · prototype

```
bool FSlateApplicationBase::GetSoftwareCursorAvailable() const
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568661"></a>

## FSlateApplicationBase::GetSoftwareCursorVis

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 256 · prototype

```
EVisibility FSlateApplicationBase::GetSoftwareCursorVis() const
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568662"></a>

## FSlateApplicationBase::GetDisplayMetrics

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 263 · prototype

```
void FSlateApplicationBase::GetDisplayMetrics(FDisplayMetrics & OutDisplayMetrics)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565397)

Комментарий исходника

```
Gets the application's display metrics.

@param OutDisplayMetrics Will contain the display metrics.
```

<a id="sym-1568663"></a>

## FSlateApplicationBase::GetCachedDisplayMetrics

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 270 · prototype

```
void FSlateApplicationBase::GetCachedDisplayMetrics(FDisplayMetrics & OutDisplayMetrics) const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565398)

Комментарий исходника

```
Gets the application's cached display metrics.

@param OutDisplayMetrics Will contain the display metrics.
```

<a id="sym-1568664"></a>

## FSlateApplicationBase::GetCachedDisplayMetricsByRef

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 277 · function

```
const FDisplayMetrics & FSlateApplicationBase::GetCachedDisplayMetricsByRef() const
```

Границы Ctags · строки 277–277

```
277 Возвращает CachedDisplayMetrics
```

<a id="sym-1568665"></a>

## FSlateApplicationBase::GetSafeZoneSize

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 279 · prototype

```
void FSlateApplicationBase::GetSafeZoneSize(FMargin & SafeZone,const UE::Slate::FDeprecateVector2DParameter & OverrideSize)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565399)

<a id="sym-1568666"></a>

## FSlateApplicationBase::GetWindowTransparencySupport

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 286 · prototype

```
EWindowTransparency FSlateApplicationBase::GetWindowTransparencySupport() const
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568667"></a>

## FSlateApplicationBase::GetKeyboardFocusedWidget

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 293 · prototype

```
TSharedPtr<SWidget> FSlateApplicationBase::GetKeyboardFocusedWidget() const
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568668"></a>

## FSlateApplicationBase::GetNavigationDirectionFromKey

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 295 · prototype

```
EUINavigation FSlateApplicationBase::GetNavigationDirectionFromKey(const FKeyEvent & InKeyEvent) const
```

Явное объявление · строки 295–295

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568669"></a>

## FSlateApplicationBase::GetNavigationDirectionFromAnalog

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 296 · prototype

```
EUINavigation FSlateApplicationBase::GetNavigationDirectionFromAnalog(const FAnalogInputEvent & InAnalogEvent)
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568670"></a>

## FSlateApplicationBase::GetNavigationActionFromKey

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 297 · prototype

```
EUINavigationAction FSlateApplicationBase::GetNavigationActionFromKey(const FKeyEvent & InKeyEvent) const
```

Явное объявление · строки 297–297

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568671"></a>

## FSlateApplicationBase::GetNavigationActionForKey

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 298 · prototype

```
EUINavigationAction FSlateApplicationBase::GetNavigationActionForKey(const FKey & InKey) const
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568672"></a>

## FSlateApplicationBase::AnyMenusVisible

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 301 · prototype

```
bool FSlateApplicationBase::AnyMenusVisible() const
```

Явное объявление · строки 301–301

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568673"></a>

## FSlateApplicationBase::GetAccessibleMessageHandler

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 309 · function

```
TSharedRef<FSlateAccessibleMessageHandler> FSlateApplicationBase::GetAccessibleMessageHandler() const
```

AST · строки 309–309

```
309 Возвращает AccessibleMessageHandler
```

<a id="sym-1568674"></a>

## FSlateApplicationBase::GetMouseCaptorImpl

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 317 · prototype

```
TSharedPtr<SWidget> FSlateApplicationBase::GetMouseCaptorImpl() const
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568675"></a>

## FSlateApplicationBase::GetSafeZoneRatio

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 319 · prototype

```
void FSlateApplicationBase::GetSafeZoneRatio(FMargin & SafeZoneRatio)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565400)

<a id="sym-1568676"></a>

## FSlateApplicationBase::HasAnyMouseCaptor

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 327 · prototype

```
bool FSlateApplicationBase::HasAnyMouseCaptor() const
```

Явное объявление · строки 327–327

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568677"></a>

## FSlateApplicationBase::HasUserMouseCapture

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 334 · prototype

```
bool FSlateApplicationBase::HasUserMouseCapture(int32 UserIndex) const
```

Явное объявление · строки 334–334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568678"></a>

## FSlateApplicationBase::GetPlatformApplication

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 341 · function

```
const TSharedPtr<GenericApplication> FSlateApplicationBase::GetPlatformApplication() const
```

AST · строки 341–344

```
343 Возвращает PlatformApplication
```

<a id="sym-1568679"></a>

## FSlateApplicationBase::GetPreferredWorkArea

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 351 · prototype

```
FSlateRect FSlateApplicationBase::GetPreferredWorkArea() const
```

Явное объявление · строки 351–351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568680"></a>

## FSlateApplicationBase::HasUserFocusedDescendants

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 360 · prototype

```
bool FSlateApplicationBase::HasUserFocusedDescendants(const TSharedRef<const SWidget> & Widget,int32 UserIndex) const
```

Явное объявление · строки 360–360

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568681"></a>

## FSlateApplicationBase::HasFocusedDescendants

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 368 · prototype

```
bool FSlateApplicationBase::HasFocusedDescendants(const TSharedRef<const SWidget> & Widget) const
```

Явное объявление · строки 368–368

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568682"></a>

## FSlateApplicationBase::IsExternalUIOpened

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 375 · prototype

```
bool FSlateApplicationBase::IsExternalUIOpened()
```

Явное объявление · строки 375–375

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568683"></a>

## FSlateApplicationBase::GetHitTesting

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 379 · prototype

```
const FHitTesting & FSlateApplicationBase::GetHitTesting() const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565401)

<a id="sym-1568684"></a>

## FSlateApplicationBase::LocateWindowUnderMouse

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 389 · prototype

```
FWidgetPath FSlateApplicationBase::LocateWindowUnderMouse(UE::Slate::FDeprecateVector2DParameter ScreenspaceMouseCoordinate,const TArray<TSharedRef<SWindow>> & Windows,bool bIgnoreEnabledStatus=false,int32 UserIndex=INDEX_NONE)
```

Явное объявление · строки 389–389

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568685"></a>

## FSlateApplicationBase::CalculateTooltipWindowPosition

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 400 · prototype

```
UE::Slate::FDeprecateVector2DResult FSlateApplicationBase::CalculateTooltipWindowPosition(const FSlateRect & InAnchorRect,const UE::Slate::FDeprecateVector2DParameter & InSize,bool bAutoAdjustForDPIScale,EPopupCursorOverlapMode CursorOverlapMode=EPopupCursorOverlapMode::PreventOverlap) const
```

Явное объявление · строки 400–400

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568686"></a>

## FSlateApplicationBase::IsWindowHousingInteractiveTooltip

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 403 · prototype

```
bool FSlateApplicationBase::IsWindowHousingInteractiveTooltip(const TSharedRef<const SWindow> & WindowToTest) const
```

Явное объявление · строки 403–403

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568687"></a>

## FSlateApplicationBase::MakeImage

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 410 · prototype

```
TSharedRef<SImage> FSlateApplicationBase::MakeImage(const TAttribute<const FSlateBrush * > & Image,const TAttribute<FSlateColor> & Color,const TAttribute<EVisibility> & Visibility) const
```

Явное объявление · строки 410–410

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568688"></a>

## FSlateApplicationBase::MakeToolTip

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 419 · prototype

```
TSharedRef<IToolTip> FSlateApplicationBase::MakeToolTip(const TAttribute<FText> & ToolTipText)
```

Явное объявление · строки 419–419

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568689"></a>

## FSlateApplicationBase::MakeToolTip

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 427 · prototype

```
TSharedRef<IToolTip> FSlateApplicationBase::MakeToolTip(const FText & ToolTipText)
```

Явное объявление · строки 427–427

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568690"></a>

## FSlateApplicationBase::MakeWindowTitleBar

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 436 · prototype

```
TSharedRef<SWidget> FSlateApplicationBase::MakeWindowTitleBar(const FWindowTitleBarArgs & InArgs,TSharedPtr<IWindowTitleBar> & OutTitleBar) const
```

Явное объявление · строки 436–436

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568691"></a>

## FSlateApplicationBase::RequestDestroyWindow

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 445 · prototype

```
void FSlateApplicationBase::RequestDestroyWindow(TSharedRef<SWindow> WindowToDestroy)
```

Явное объявление · строки 445–445

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568692"></a>

## FSlateApplicationBase::SetKeyboardFocus

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 454 · prototype

```
bool FSlateApplicationBase::SetKeyboardFocus(const FWidgetPath & InFocusPath,const EFocusCause InCause)
```

Явное объявление · строки 454–454

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568693"></a>

## FSlateApplicationBase::SetUserFocus

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 464 · prototype

```
bool FSlateApplicationBase::SetUserFocus(const uint32 InUserIndex,const FWidgetPath & InFocusPath,const EFocusCause InCause)
```

Явное объявление · строки 464–464

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568694"></a>

## FSlateApplicationBase::SetUserFocusAllowingDescendantFocus

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 474 · prototype

```
bool FSlateApplicationBase::SetUserFocusAllowingDescendantFocus(const uint32 InUserIndex,const FWidgetPath & InFocusPath,const EFocusCause InCause)
```

Явное объявление · строки 474–474

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568695"></a>

## FSlateApplicationBase::SetAllUserFocus

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 482 · prototype

```
void FSlateApplicationBase::SetAllUserFocus(const FWidgetPath & InFocusPath,const EFocusCause InCause)
```

Явное объявление · строки 482–482

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568696"></a>

## FSlateApplicationBase::SetAllUserFocusAllowingDescendantFocus

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 490 · prototype

```
void FSlateApplicationBase::SetAllUserFocusAllowingDescendantFocus(const FWidgetPath & InFocusPath,const EFocusCause InCause)
```

Явное объявление · строки 490–490

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568697"></a>

## FSlateApplicationBase::GetUserFocusedWidget

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 495 · prototype

```
TSharedPtr<SWidget> FSlateApplicationBase::GetUserFocusedWidget(uint32 UserIndex) const
```

Явное объявление · строки 495–495

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568698"></a>

## FSlateApplicationBase::GetCurrentDebugContextWidget

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 500 · prototype

```
TSharedPtr<SWidget> FSlateApplicationBase::GetCurrentDebugContextWidget() const
```

Явное объявление · строки 500–500

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568699"></a>

## FSlateApplicationBase::DECLARE_EVENT_OneParam

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 505 · prototype

```
FSlateApplicationBase::DECLARE_EVENT_OneParam(FSlateApplicationBase,FOnInvalidateAllWidgets,bool)
```

Явное объявление · строки 505–505

```
Объявляет событие. Аргументы объявления — (FSlateApplicationBase,FOnInvalidateAllWidgets,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1568700"></a>

## FSlateApplicationBase::OnInvalidateAllWidgets

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 506 · function

```
FOnInvalidateAllWidgets & FSlateApplicationBase::OnInvalidateAllWidgets()
```

Границы Ctags · строки 506–506

```
506 Возвращает OnInvalidateAllWidgetsEvent
```

<a id="sym-1568701"></a>

## FSlateApplicationBase::DECLARE_EVENT_OneParam

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 508 · prototype

```
FSlateApplicationBase::DECLARE_EVENT_OneParam(FSlateApplicationBase,FOnGlobalInvalidationToggled,bool)
```

Явное объявление · строки 508–508

```
Объявляет событие. Аргументы объявления — (FSlateApplicationBase,FOnGlobalInvalidationToggled,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1568702"></a>

## FSlateApplicationBase::OnGlobalInvalidationToggled

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 509 · function

```
FOnGlobalInvalidationToggled & FSlateApplicationBase::OnGlobalInvalidationToggled()
```

Границы Ctags · строки 509–509

```
509 Возвращает OnGlobalInvalidationToggledEvent
```

<a id="sym-1568703"></a>

## FSlateApplicationBase::ToggleGlobalInvalidation

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 511 · prototype

```
void FSlateApplicationBase::ToggleGlobalInvalidation(bool bIsGlobalInvalidationEnabled)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565411)

<a id="sym-1568704"></a>

## FSlateApplicationBase::InvalidateAllWidgets

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 517 · prototype

```
void FSlateApplicationBase::InvalidateAllWidgets(bool bClearResourcesImmediately) const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565412)

Комментарий исходника

```
Notifies all invalidation panels that they should invalidate their contents
Note: this is a very expensive call and should only be done in non-performance critical situations
```

<a id="sym-1568705"></a>

## FSlateApplicationBase::RegisterActiveTimer

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 522 · prototype

```
void FSlateApplicationBase::RegisterActiveTimer(const TSharedRef<FActiveTimerHandle> & ActiveTimerHandle)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565402)

Комментарий исходника

```
Implementation for active timer registration. See SWidget::RegisterActiveTimer.
```

<a id="sym-1568706"></a>

## FSlateApplicationBase::UnRegisterActiveTimer

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 527 · prototype

```
void FSlateApplicationBase::UnRegisterActiveTimer(const TSharedRef<FActiveTimerHandle> & ActiveTimerHandle)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565403)

Комментарий исходника

```
Implementation for active timer registration. See SWidget::UnRegisterActiveTimer.
```

<a id="sym-1568707"></a>

## FSlateApplicationBase::UpdateAnyActiveTimersArePending

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 544 · prototype

```
void FSlateApplicationBase::UpdateAnyActiveTimersArePending()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565404)

Комментарий исходника

```
Used to determine if any active timer handles are ready to fire.
Means we need to tick slate even if no user interaction.
```

<a id="sym-1568708"></a>

## FSlateApplicationBase::Get

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 559 · function

```
FSlateApplicationBase & FSlateApplicationBase::Get()
```

Границы Ctags · строки 559–564

```
561 Вызывает check(CurrentBaseApplication.IsValid())
562 Вызывает checkSlow(IsThreadSafeForSlateRendering())
563 Возвращает *CurrentBaseApplication
```

<a id="sym-1568709"></a>

## FSlateApplicationBase::IsInitialized

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 571 · function

```
bool FSlateApplicationBase::IsInitialized()
```

Возвращает результат CurrentBaseApplication.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 571–574

```
573 Возвращает CurrentBaseApplication.IsValid()
```

<a id="sym-1568710"></a>

## FSlateApplicationBase::DoesWidgetHaveMouseCapture

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 583 · prototype

```
bool FSlateApplicationBase::DoesWidgetHaveMouseCapture(const TSharedPtr<const SWidget> Widget) const
```

Явное объявление · строки 583–583

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568711"></a>

## FSlateApplicationBase::DoesWidgetHaveMouseCaptureByUser

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 590 · prototype

```
bool FSlateApplicationBase::DoesWidgetHaveMouseCaptureByUser(const TSharedPtr<const SWidget> Widget,int32 UserIndex,TOptional<int32> PointerIndex) const
```

Явное объявление · строки 590–590

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568712"></a>

## FSlateApplicationBase::HasUserFocus

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 597 · prototype

```
TOptional<EFocusCause> FSlateApplicationBase::HasUserFocus(const TSharedPtr<const SWidget> Widget,int32 UserIndex) const
```

Явное объявление · строки 597–597

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568713"></a>

## FSlateApplicationBase::HasAnyUserFocus

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 604 · prototype

```
TOptional<EFocusCause> FSlateApplicationBase::HasAnyUserFocus(const TSharedPtr<const SWidget> Widget) const
```

Явное объявление · строки 604–604

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568714"></a>

## FSlateApplicationBase::IsWidgetDirectlyHovered

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 612 · prototype

```
bool FSlateApplicationBase::IsWidgetDirectlyHovered(const TSharedPtr<const SWidget> Widget) const
```

Явное объявление · строки 612–612

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568715"></a>

## FSlateApplicationBase::ShowUserFocus

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 619 · prototype

```
bool FSlateApplicationBase::ShowUserFocus(const TSharedPtr<const SWidget> Widget) const
```

Явное объявление · строки 619–619

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568716"></a>

## FSlateApplicationBase::LocateWidgetInWindow

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 622 · prototype

```
FWidgetPath FSlateApplicationBase::LocateWidgetInWindow(UE::Slate::FDeprecateVector2DParameter ScreenspaceMouseCoordinate,const TSharedRef<SWindow> & Window,bool bIgnoreEnabledStatus,int32 UserIndex) const
```

Явное объявление · строки 622–622

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568717"></a>

## FSlateApplicationBase::UpdateCustomSafeZone

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 624 · prototype

```
void FSlateApplicationBase::UpdateCustomSafeZone(const FMargin & NewSafeZoneRatio,bool bShouldRecacheMetrics)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565406)

<a id="sym-1568718"></a>

## FSlateApplicationBase::SwapSafeZoneTypes

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 626 · prototype

```
void FSlateApplicationBase::SwapSafeZoneTypes()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565407)

<a id="sym-1568719"></a>

## FSlateApplicationBase::IsSlateAsleep

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 657 · prototype

```
bool FSlateApplicationBase::IsSlateAsleep()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565405)

Комментарий исходника

```
Is Slate currently sleeping or not.

@return True if Slate is sleeping.
```

<a id="sym-1568720"></a>

## FSlateApplicationBase::GetPlatformCursor

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 659 · function

```
TSharedPtr<ICursor> FSlateApplicationBase::GetPlatformCursor()
```

AST · строки 659–662

```
661 Возвращает PlatformApplication->Cursor
```

<a id="sym-1568721"></a>

## FSlateApplicationBase::GetPlatformApplication

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 664 · function

```
TSharedPtr<class GenericApplication> FSlateApplicationBase::GetPlatformApplication()
```

AST · строки 664–667

```
666 Возвращает PlatformApplication
```

<a id="sym-1568722"></a>

## FSlateApplicationBase::ResetCustomSafeZone

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 669 · prototype

```
void FSlateApplicationBase::ResetCustomSafeZone()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565408)

<a id="sym-1568723"></a>

## FSlateApplicationBase::IsCustomSafeZoneSet

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 670 · prototype

```
bool FSlateApplicationBase::IsCustomSafeZoneSet() const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565409)

<a id="sym-1568724"></a>

## FSlateApplicationBase::SetCustomSafeZone

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 671 · prototype

```
void FSlateApplicationBase::SetCustomSafeZone(const FMargin & InSafeZone)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565410)

<a id="sym-1568725"></a>

## FSlateApplicationBase::GetCustomSafeZone

Source/Runtime/SlateCore/Public/Application/SlateApplicationBase.h, строка 672 · function

```
const FMargin & FSlateApplicationBase::GetCustomSafeZone() const
```

Границы Ctags · строки 672–672

```
672 Возвращает CustomSafeZoneRatio
```

<a id="sym-1568726"></a>

## FSlateWindowHelper::ArrangeWindowToFront

Source/Runtime/SlateCore/Public/Application/SlateWindowHelper.h, строка 26 · prototype

```
void FSlateWindowHelper::ArrangeWindowToFront(TArray<TSharedRef<SWindow>> & Windows,const TSharedRef<SWindow> & WindowToBringToFront)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565413)

Комментарий исходника

```
Reorders the given collection of windows so the specified window is brought to the front.

@param Windows The collection of windows to reorder.
@param WindowToBringToFront The window to bring to the front.
```

<a id="sym-1568727"></a>

## FSlateWindowHelper::BringWindowToFront

Source/Runtime/SlateCore/Public/Application/SlateWindowHelper.h, строка 36 · prototype

```
void FSlateWindowHelper::BringWindowToFront(TArray<TSharedRef<SWindow>> & Windows,const TSharedRef<SWindow> & BringMeToFront)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565414)

Комментарий исходника

```
Put 'BringMeToFront' at the font of the list of 'WindowsToReorder'.

The top-most (front-most) window is last in Z-order and therefore is added to the end of the list.

@param Windows An ordered list of windows.
@param BingMeToFront The window to bring to front.
```

<a id="sym-1568728"></a>

## FSlateWindowHelper::CheckWorkAreaForWindows

Source/Runtime/SlateCore/Public/Application/SlateWindowHelper.h, строка 45 · prototype

```
bool FSlateWindowHelper::CheckWorkAreaForWindows(const TArray<TSharedRef<SWindow>> & WindowsToSearch,const FSlateRect & WorkAreaRect)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565415)

Комментарий исходника

```
Checks whether any of the given windows overlap the specified work area.

@param WindowsToSearch The collection of windows to check.
@param WorkAreaRect The work area to check.
@return true if at least one window overlaps with the work area, false otherwise.
```

<a id="sym-1568729"></a>

## FSlateWindowHelper::ContainsWindow

Source/Runtime/SlateCore/Public/Application/SlateWindowHelper.h, строка 54 · prototype

```
bool FSlateWindowHelper::ContainsWindow(const TArray<TSharedRef<SWindow>> & WindowsToSearch,const TSharedRef<SWindow> & WindowToFind)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565416)

Комментарий исходника

```
Checks whether the given collection of windows contains the specified window.

@param WindowsToSearch The collection of windows to search.
@param WindowToFind The window to find.
@return true if the collection contains the window, false otherwise.
```

<a id="sym-1568730"></a>

## FSlateWindowHelper::FindPathToWidget

Source/Runtime/SlateCore/Public/Application/SlateWindowHelper.h, строка 66 · prototype

```
bool FSlateWindowHelper::FindPathToWidget(const TArray<TSharedRef<SWindow>> & WindowsToSearch,TSharedRef<const SWidget> InWidget,FWidgetPath & OutWidgetPath,EVisibility VisibilityFilter=EVisibility::Visible)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565417)

Комментарий исходника

```
Searches for the specified widget and generates a full path to it.

Note: this is a relatively slow operation!

@param InWidget Widget to generate a path to.
@param OutWidgetPath The generated widget path.
@param VisibilityFilter Widgets must have this type of visibility to be included the path.
@return True if the widget path was found.
```

<a id="sym-1568731"></a>

## FSlateWindowHelper::FindWindowByPlatformWindow

Source/Runtime/SlateCore/Public/Application/SlateWindowHelper.h, строка 75 · prototype

```
TSharedPtr<SWindow> FSlateWindowHelper::FindWindowByPlatformWindow(const TArray<TSharedRef<SWindow>> & WindowsToSearch,const TSharedRef<FGenericWindow> & PlatformWindow)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565418)

Комментарий исходника

```
Searches the given collection of windows to find the Slate window that corresponds to the specified platform window.

@param WindowsToSearch The collection of windows to search.
@param PlatformWindow The platform window to find the Slate window for.
@return The corresponding Slate window, or nullptr if it was not found.
```

<a id="sym-1568732"></a>

## FSlateWindowHelper::RemoveWindowFromList

Source/Runtime/SlateCore/Public/Application/SlateWindowHelper.h, строка 83 · prototype

```
void FSlateWindowHelper::RemoveWindowFromList(TArray<TSharedRef<SWindow>> & Windows,const TSharedRef<SWindow> & WindowToRemove)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565419)

Комментарий исходника

```
Removes the specified window from the given collection of windows.

@param Windows The collection of windows.
@param WindowToRemove The window to remove.
```

<a id="sym-1568733"></a>

## FSlateWindowHelper::BringToFrontInParent

Source/Runtime/SlateCore/Public/Application/SlateWindowHelper.h, строка 93 · prototype

```
TSharedRef<SWindow> FSlateWindowHelper::BringToFrontInParent(const TSharedRef<SWindow> & WindowToBringToFront)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565420)

Комментарий исходника

```
Make BringMeToFront first among its peers.
i.e. make it the last window in its parent's list of child windows.

@return The top-most window whose children were re-arranged
```

<a id="sym-1568734"></a>

## FThrottleRequest::FThrottleRequest

Source/Runtime/SlateCore/Public/Application/ThrottleManager.h, строка 20 · function

```
FThrottleRequest::FThrottleRequest()
```

AST · строки 20–22

```
21 Инициализирует — : Index(INDEX_NONE)
22 Пустое тело функции.
```

<a id="sym-1568735"></a>

## FThrottleRequest::IsValid

Source/Runtime/SlateCore/Public/Application/ThrottleManager.h, строка 31 · function

```
bool FThrottleRequest::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда INDEX_NONE.

AST · строки 31–34

```
33 Возвращает Index != INDEX_NONE
```

<a id="sym-1568736"></a>

## FSlateThrottleManager::FSlateThrottleManager

Source/Runtime/SlateCore/Public/Application/ThrottleManager.h, строка 52 · prototype

```
FSlateThrottleManager::FSlateThrottleManager()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565421)

Комментарий исходника

```
Constructor
```

<a id="sym-1568737"></a>

## FSlateThrottleManager::EnterResponsiveMode

Source/Runtime/SlateCore/Public/Application/ThrottleManager.h, строка 61 · prototype

```
FThrottleRequest FSlateThrottleManager::EnterResponsiveMode()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565422)

Комментарий исходника

```
Requests that we enter responsive mode.  I.E throttle slow parts of the engine   

@return A handle to the request to enter responsive mode.  Can only be ended with this request
```

<a id="sym-1568738"></a>

## FSlateThrottleManager::LeaveResponsiveMode

Source/Runtime/SlateCore/Public/Application/ThrottleManager.h, строка 69 · prototype

```
void FSlateThrottleManager::LeaveResponsiveMode(FThrottleRequest & InHandle)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565424)

Комментарий исходника

```
Request to leave responsive mode.  
Note that this may not end responsive mode in the case that multiple EnterResponsiveMode requests were made                    

@param InHandle	The handle that was created with EnterResponsiveMode
```

<a id="sym-1568739"></a>

## FSlateThrottleManager::IsAllowingExpensiveTasks

Source/Runtime/SlateCore/Public/Application/ThrottleManager.h, строка 76 · prototype

```
bool FSlateThrottleManager::IsAllowingExpensiveTasks() const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565423)

Комментарий исходника

```
Whether or not we allow expensive tasks which could hurt performance to occur

@return true if we allow expensive tasks, false otherwise
```

<a id="sym-1568740"></a>

## FSlateThrottleManager::DisableThrottle

Source/Runtime/SlateCore/Public/Application/ThrottleManager.h, строка 85 · prototype

```
void FSlateThrottleManager::DisableThrottle(bool bState)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565425)

Комментарий исходника

```
Explicitly disable Slate throttling. This is intended to be used for code-driven exemptions
to Slate throttling such as interactive actions that require multiple refreshes & world ticks.
For single refresh scenarios, consider FEditorViewportClient.Invalidate(false, false).

@param bState true if throttling should be disabled.
```

<a id="sym-1568741"></a>

## FSlateThrottleManager::Get

Source/Runtime/SlateCore/Public/Application/ThrottleManager.h, строка 92 · prototype

```
FSlateThrottleManager & FSlateThrottleManager::Get()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565426)

Комментарий исходника

```
Gets the instance of this manager
```

<a id="sym-1568742"></a>

## FSlateBorderBrush::FSlateBorderBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBorderBrush.h, строка 22 · function

```
FORCENOINLINE FSlateBorderBrush::FSlateBorderBrush(const FName & InImageName,const FMargin & InMargin,const FLinearColor & InColorAndOpacity=FLinearColor (1,1,1,1),ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 22–27

```
26 Вызывает check(InMargin.GetDesiredSize().SizeSquared() > 0)
```

<a id="sym-1568743"></a>

## FSlateBorderBrush::FSlateBorderBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBorderBrush.h, строка 29 · function

```
FORCENOINLINE FSlateBorderBrush::FSlateBorderBrush(const FString & InImageName,const FMargin & InMargin,const FLinearColor & InColorAndOpacity=FLinearColor (1,1,1,1),ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 29–34

```
33 Вызывает check(InMargin.GetDesiredSize().SizeSquared() > 0)
```

<a id="sym-1568744"></a>

## FSlateBorderBrush::FSlateBorderBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBorderBrush.h, строка 36 · function

```
FORCENOINLINE FSlateBorderBrush::FSlateBorderBrush(const ANSICHAR * InImageName,const FMargin & InMargin,const FLinearColor & InColorAndOpacity=FLinearColor (1,1,1,1),ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 36–41

```
40 Вызывает check(InMargin.GetDesiredSize().SizeSquared() > 0)
```

<a id="sym-1568745"></a>

## FSlateBorderBrush::FSlateBorderBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBorderBrush.h, строка 43 · function

```
FORCENOINLINE FSlateBorderBrush::FSlateBorderBrush(const WIDECHAR * InImageName,const FMargin & InMargin,const FLinearColor & InColorAndOpacity=FLinearColor (1,1,1,1),ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 43–48

```
47 Вызывает check(InMargin.GetDesiredSize().SizeSquared() > 0)
```

<a id="sym-1568746"></a>

## FSlateBorderBrush::FSlateBorderBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBorderBrush.h, строка 50 · function

```
FORCENOINLINE FSlateBorderBrush::FSlateBorderBrush(const FName & InImageName,const FMargin & InMargin,const TSharedRef<FLinearColor> & InColorAndOpacity,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 50–55

```
54 Вызывает check(InMargin.GetDesiredSize().SizeSquared() > 0)
```

<a id="sym-1568747"></a>

## FSlateBorderBrush::FSlateBorderBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBorderBrush.h, строка 57 · function

```
FORCENOINLINE FSlateBorderBrush::FSlateBorderBrush(const FString & InImageName,const FMargin & InMargin,const TSharedRef<FLinearColor> & InColorAndOpacity,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 57–62

```
61 Вызывает check(InMargin.GetDesiredSize().SizeSquared() > 0)
```

<a id="sym-1568748"></a>

## FSlateBorderBrush::FSlateBorderBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBorderBrush.h, строка 64 · function

```
FORCENOINLINE FSlateBorderBrush::FSlateBorderBrush(const ANSICHAR * InImageName,const FMargin & InMargin,const TSharedRef<FLinearColor> & InColorAndOpacity,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 64–69

```
68 Вызывает check(InMargin.GetDesiredSize().SizeSquared() > 0)
```

<a id="sym-1568749"></a>

## FSlateBorderBrush::FSlateBorderBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBorderBrush.h, строка 71 · function

```
FORCENOINLINE FSlateBorderBrush::FSlateBorderBrush(const TCHAR * InImageName,const FMargin & InMargin,const TSharedRef<FLinearColor> & InColorAndOpacity,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 71–76

```
75 Вызывает check(InMargin.GetDesiredSize().SizeSquared() > 0)
```

<a id="sym-1568750"></a>

## FSlateBorderBrush::FSlateBorderBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBorderBrush.h, строка 78 · function

```
FORCENOINLINE FSlateBorderBrush::FSlateBorderBrush(const FName & InImageName,const FMargin & InMargin,const FSlateColor & InColorAndOpacity,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 78–83

```
82 Вызывает check(InMargin.GetDesiredSize().SizeSquared() > 0)
```

<a id="sym-1568751"></a>

## FSlateBorderBrush::FSlateBorderBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBorderBrush.h, строка 85 · function

```
FORCENOINLINE FSlateBorderBrush::FSlateBorderBrush(const FString & InImageName,const FMargin & InMargin,const FSlateColor & InColorAndOpacity,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 85–90

```
89 Вызывает check(InMargin.GetDesiredSize().SizeSquared() > 0)
```

<a id="sym-1568752"></a>

## FSlateBorderBrush::FSlateBorderBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBorderBrush.h, строка 92 · function

```
FORCENOINLINE FSlateBorderBrush::FSlateBorderBrush(const ANSICHAR * InImageName,const FMargin & InMargin,const FSlateColor & InColorAndOpacity,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 92–97

```
96 Вызывает check(InMargin.GetDesiredSize().SizeSquared() > 0)
```

<a id="sym-1568753"></a>

## FSlateBorderBrush::FSlateBorderBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBorderBrush.h, строка 99 · function

```
FORCENOINLINE FSlateBorderBrush::FSlateBorderBrush(const TCHAR * InImageName,const FMargin & InMargin,const FSlateColor & InColorAndOpacity,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 99–104

```
103 Вызывает check(InMargin.GetDesiredSize().SizeSquared() > 0)
```

<a id="sym-1568754"></a>

## FSlateBorderBrush::FSlateBorderBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBorderBrush.h, строка 112 · function

```
FORCENOINLINE FSlateBorderBrush::FSlateBorderBrush(UObject * InResourceObject,const FMargin & InMargin,const FSlateColor & InColorAndOpacity=FSlateColor (FLinearColor (1,1,1,1)),ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 112–117

```
116 Вызывает check(InMargin.GetDesiredSize().SizeSquared() > 0)
```

<a id="sym-1568755"></a>

## FSlateVectorBorderBrush::FSlateVectorBorderBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBorderBrush.h, строка 124 · function

```
FSlateVectorBorderBrush::FSlateVectorBorderBrush(const FString & InImageName,const FMargin & InMargin,const FLinearColor & InColorAndOpacity=FLinearColor (1,1,1,1))
```

AST · строки 124–127

```
125 Инициализирует — : FSlateBorderBrush(InImageName, InMargin, InColorAndOpacity, ESlateBrushImageType::Vector)
126 Пустое тело функции.
```

<a id="sym-1568756"></a>

## FSlateBoxBrush::FSlateBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 34 · function

```
FORCENOINLINE FSlateBoxBrush::FSlateBoxBrush(const FName & InImageName,const FMargin & InMargin,const FLinearColor & InColorAndOpacity=FLinearColor (1,1,1,1),ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 34–36

```
36 Пустое тело функции.
```

<a id="sym-1568757"></a>

## FSlateBoxBrush::FSlateBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 38 · function

```
FORCENOINLINE FSlateBoxBrush::FSlateBoxBrush(const FString & InImageName,const FMargin & InMargin,const FLinearColor & InColorAndOpacity=FLinearColor (1,1,1,1),ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 38–40

```
40 Пустое тело функции.
```

<a id="sym-1568758"></a>

## FSlateBoxBrush::FSlateBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 42 · function

```
FORCENOINLINE FSlateBoxBrush::FSlateBoxBrush(const ANSICHAR * InImageName,const FMargin & InMargin,const FLinearColor & InColorAndOpacity=FLinearColor (1,1,1,1),ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 42–44

```
44 Пустое тело функции.
```

<a id="sym-1568759"></a>

## FSlateBoxBrush::FSlateBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 46 · function

```
FORCENOINLINE FSlateBoxBrush::FSlateBoxBrush(const WIDECHAR * InImageName,const FMargin & InMargin,const FLinearColor & InColorAndOpacity=FLinearColor (1,1,1,1),ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 46–48

```
48 Пустое тело функции.
```

<a id="sym-1568760"></a>

## FSlateBoxBrush::FSlateBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 50 · function

```
FORCENOINLINE FSlateBoxBrush::FSlateBoxBrush(const FName & InImageName,const FMargin & InMargin,const TSharedRef<FLinearColor> & InColorAndOpacity,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 50–52

```
52 Пустое тело функции.
```

<a id="sym-1568761"></a>

## FSlateBoxBrush::FSlateBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 54 · function

```
FORCENOINLINE FSlateBoxBrush::FSlateBoxBrush(const FString & InImageName,const FMargin & InMargin,const TSharedRef<FLinearColor> & InColorAndOpacity,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 54–56

```
56 Пустое тело функции.
```

<a id="sym-1568762"></a>

## FSlateBoxBrush::FSlateBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 58 · function

```
FORCENOINLINE FSlateBoxBrush::FSlateBoxBrush(const ANSICHAR * InImageName,const FMargin & InMargin,const TSharedRef<FLinearColor> & InColorAndOpacity,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 58–60

```
60 Пустое тело функции.
```

<a id="sym-1568763"></a>

## FSlateBoxBrush::FSlateBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 62 · function

```
FORCENOINLINE FSlateBoxBrush::FSlateBoxBrush(const TCHAR * InImageName,const FMargin & InMargin,const TSharedRef<FLinearColor> & InColorAndOpacity,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 62–64

```
64 Пустое тело функции.
```

<a id="sym-1568764"></a>

## FSlateBoxBrush::FSlateBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 66 · function

```
FORCENOINLINE FSlateBoxBrush::FSlateBoxBrush(const FName & InImageName,const FMargin & InMargin,const FSlateColor & InColorAndOpacity,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 66–68

```
68 Пустое тело функции.
```

<a id="sym-1568765"></a>

## FSlateBoxBrush::FSlateBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 70 · function

```
FORCENOINLINE FSlateBoxBrush::FSlateBoxBrush(const FString & InImageName,const FMargin & InMargin,const FSlateColor & InColorAndOpacity,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 70–72

```
72 Пустое тело функции.
```

<a id="sym-1568766"></a>

## FSlateBoxBrush::FSlateBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 74 · function

```
FORCENOINLINE FSlateBoxBrush::FSlateBoxBrush(const ANSICHAR * InImageName,const FMargin & InMargin,const FSlateColor & InColorAndOpacity,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 74–76

```
76 Пустое тело функции.
```

<a id="sym-1568767"></a>

## FSlateBoxBrush::FSlateBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 78 · function

```
FORCENOINLINE FSlateBoxBrush::FSlateBoxBrush(const TCHAR * InImageName,const FMargin & InMargin,const FSlateColor & InColorAndOpacity,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 78–80

```
80 Пустое тело функции.
```

<a id="sym-1568768"></a>

## FSlateBoxBrush::FSlateBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 90 · function

```
FORCENOINLINE FSlateBoxBrush::FSlateBoxBrush(const FName & InImageName,const UE::Slate::FDeprecateVector2DParameter & ImageSize,const FMargin & InMargin,const FLinearColor & InColorAndOpacity=FLinearColor (1,1,1,1),ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 90–92

```
92 Пустое тело функции.
```

<a id="sym-1568769"></a>

## FSlateBoxBrush::FSlateBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 94 · function

```
FORCENOINLINE FSlateBoxBrush::FSlateBoxBrush(const FString & InImageName,const UE::Slate::FDeprecateVector2DParameter & ImageSize,const FMargin & InMargin,const FLinearColor & InColorAndOpacity=FLinearColor (1,1,1,1),ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 94–96

```
96 Пустое тело функции.
```

<a id="sym-1568770"></a>

## FSlateBoxBrush::FSlateBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 98 · function

```
FORCENOINLINE FSlateBoxBrush::FSlateBoxBrush(const ANSICHAR * InImageName,const UE::Slate::FDeprecateVector2DParameter & ImageSize,const FMargin & InMargin,const FLinearColor & InColorAndOpacity=FLinearColor (1,1,1,1),ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 98–100

```
100 Пустое тело функции.
```

<a id="sym-1568771"></a>

## FSlateBoxBrush::FSlateBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 102 · function

```
FORCENOINLINE FSlateBoxBrush::FSlateBoxBrush(const WIDECHAR * InImageName,const UE::Slate::FDeprecateVector2DParameter & ImageSize,const FMargin & InMargin,const FLinearColor & InColorAndOpacity=FLinearColor (1,1,1,1),ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 102–104

```
104 Пустое тело функции.
```

<a id="sym-1568772"></a>

## FSlateBoxBrush::FSlateBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 106 · function

```
FORCENOINLINE FSlateBoxBrush::FSlateBoxBrush(const FName & InImageName,const UE::Slate::FDeprecateVector2DParameter & ImageSize,const FMargin & InMargin,const TSharedRef<FLinearColor> & InColorAndOpacity,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 106–108

```
108 Пустое тело функции.
```

<a id="sym-1568773"></a>

## FSlateBoxBrush::FSlateBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 110 · function

```
FORCENOINLINE FSlateBoxBrush::FSlateBoxBrush(const FString & InImageName,const UE::Slate::FDeprecateVector2DParameter & ImageSize,const FMargin & InMargin,const TSharedRef<FLinearColor> & InColorAndOpacity,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 110–112

```
112 Пустое тело функции.
```

<a id="sym-1568774"></a>

## FSlateBoxBrush::FSlateBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 114 · function

```
FORCENOINLINE FSlateBoxBrush::FSlateBoxBrush(const ANSICHAR * InImageName,const UE::Slate::FDeprecateVector2DParameter & ImageSize,const FMargin & InMargin,const TSharedRef<FLinearColor> & InColorAndOpacity,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 114–116

```
116 Пустое тело функции.
```

<a id="sym-1568775"></a>

## FSlateBoxBrush::FSlateBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 118 · function

```
FORCENOINLINE FSlateBoxBrush::FSlateBoxBrush(const TCHAR * InImageName,const UE::Slate::FDeprecateVector2DParameter & ImageSize,const FMargin & InMargin,const TSharedRef<FLinearColor> & InColorAndOpacity,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 118–120

```
120 Пустое тело функции.
```

<a id="sym-1568776"></a>

## FSlateBoxBrush::FSlateBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 122 · function

```
FORCENOINLINE FSlateBoxBrush::FSlateBoxBrush(const FName & InImageName,const UE::Slate::FDeprecateVector2DParameter & ImageSize,const FMargin & InMargin,const FSlateColor & InColorAndOpacity,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 122–124

```
124 Пустое тело функции.
```

<a id="sym-1568777"></a>

## FSlateBoxBrush::FSlateBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 126 · function

```
FORCENOINLINE FSlateBoxBrush::FSlateBoxBrush(const FString & InImageName,const UE::Slate::FDeprecateVector2DParameter & ImageSize,const FMargin & InMargin,const FSlateColor & InColorAndOpacity,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 126–128

```
128 Пустое тело функции.
```

<a id="sym-1568778"></a>

## FSlateBoxBrush::FSlateBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 130 · function

```
FORCENOINLINE FSlateBoxBrush::FSlateBoxBrush(const ANSICHAR * InImageName,const UE::Slate::FDeprecateVector2DParameter & ImageSize,const FMargin & InMargin,const FSlateColor & InColorAndOpacity,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 130–132

```
132 Пустое тело функции.
```

<a id="sym-1568779"></a>

## FSlateBoxBrush::FSlateBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 134 · function

```
FORCENOINLINE FSlateBoxBrush::FSlateBoxBrush(const TCHAR * InImageName,const UE::Slate::FDeprecateVector2DParameter & ImageSize,const FMargin & InMargin,const FSlateColor & InColorAndOpacity,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 134–136

```
136 Пустое тело функции.
```

<a id="sym-1568780"></a>

## FSlateBoxBrush::FSlateBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 146 · function

```
FORCENOINLINE FSlateBoxBrush::FSlateBoxBrush(UObject * InResourceObject,const FMargin & InMargin,const FSlateColor & InColorAndOpacity=FSlateColor (FLinearColor (1,1,1,1)),ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 146–148

```
148 Пустое тело функции.
```

<a id="sym-1568781"></a>

## FSlateBoxBrush::FSlateBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 159 · function

```
FORCENOINLINE FSlateBoxBrush::FSlateBoxBrush(UObject * InResourceObject,const UE::Slate::FDeprecateVector2DParameter & ImageSize,const FMargin & InMargin,const FSlateColor & InColorAndOpacity=FSlateColor (FLinearColor (1,1,1,1)),ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 159–161

```
161 Пустое тело функции.
```

<a id="sym-1568782"></a>

## FSlateVectorBoxBrush::FSlateVectorBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 168 · function

```
FSlateVectorBoxBrush::FSlateVectorBoxBrush(const FString & InImageName,const UE::Slate::FDeprecateVector2DParameter & ImageSize,const FMargin & InMargin,const FLinearColor & InColorAndOpacity=FLinearColor (1,1,1,1))
```

AST · строки 168–170

```
169 Инициализирует — : FSlateBoxBrush(InImageName, ImageSize, InMargin, InColorAndOpacity, ESlateBrushImageType::Vector)
170 Пустое тело функции.
```

<a id="sym-1568783"></a>

## FSlateVectorBoxBrush::FSlateVectorBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateBoxBrush.h, строка 173 · function

```
FSlateVectorBoxBrush::FSlateVectorBoxBrush(const FString & InImageName,const FMargin & InMargin,const FLinearColor & InColorAndOpacity=FLinearColor (1,1,1,1))
```

AST · строки 173–175

```
174 Инициализирует — : FSlateBoxBrush(InImageName, InMargin, InColorAndOpacity, ESlateBrushImageType::Vector)
175 Пустое тело функции.
```

<a id="sym-1568784"></a>

## FSlateColorBrush::FSlateColorBrush

Source/Runtime/SlateCore/Public/Brushes/SlateColorBrush.h, строка 20 · function

```
FSlateColorBrush::FSlateColorBrush(const FLinearColor & InColor)
```

Границы Ctags · строки 20–22

```
22 Пустое тело функции.
```

<a id="sym-1568785"></a>

## FSlateColorBrush::FSlateColorBrush

Source/Runtime/SlateCore/Public/Brushes/SlateColorBrush.h, строка 29 · function

```
FSlateColorBrush::FSlateColorBrush(const FColor & InColor)
```

Границы Ctags · строки 29–31

```
31 Пустое тело функции.
```

<a id="sym-1568786"></a>

## FSlateColorBrush::FSlateColorBrush

Source/Runtime/SlateCore/Public/Brushes/SlateColorBrush.h, строка 38 · function

```
FSlateColorBrush::FSlateColorBrush(const TSharedRef<FLinearColor> & InColor)
```

Границы Ctags · строки 38–40

```
40 Пустое тело функции.
```

<a id="sym-1568787"></a>

## FSlateColorBrush::FSlateColorBrush

Source/Runtime/SlateCore/Public/Brushes/SlateColorBrush.h, строка 47 · function

```
FSlateColorBrush::FSlateColorBrush(const FSlateColor & InColor)
```

Границы Ctags · строки 47–49

```
49 Пустое тело функции.
```

<a id="sym-1568788"></a>

## FSlateDynamicImageBrush::FSlateDynamicImageBrush

Source/Runtime/SlateCore/Public/Brushes/SlateDynamicImageBrush.h, строка 23 · function

```
FORCENOINLINE FSlateDynamicImageBrush::FSlateDynamicImageBrush(class UTexture2D * InTexture,const UE::Slate::FDeprecateVector2DParameter & InImageSize,const FName InTextureName,const FLinearColor & InTint=FLinearColor (1.0f,1.0f,1.0f,1.0f),ESlateBrushTileType::Type InTiling=ESlateBrushTileType::NoTile,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 23–37

```
35 Записывает в bIsDynamicallyLoaded значение true
36 Вызывает InitFromTextureObject(InTextureName)
```

<a id="sym-1568789"></a>

## FSlateDynamicImageBrush::FSlateDynamicImageBrush

Source/Runtime/SlateCore/Public/Brushes/SlateDynamicImageBrush.h, строка 46 · function

```
FORCENOINLINE FSlateDynamicImageBrush::FSlateDynamicImageBrush(class UTexture2DDynamic * InTexture,const UE::Slate::FDeprecateVector2DParameter & InImageSize,const FName InTextureName,const FLinearColor & InTint=FLinearColor (1.0f,1.0f,1.0f,1.0f),ESlateBrushTileType::Type InTiling=ESlateBrushTileType::NoTile,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 46–60

```
58 Записывает в bIsDynamicallyLoaded значение true
59 Вызывает InitFromTextureObject(InTextureName)
```

<a id="sym-1568790"></a>

## FSlateDynamicImageBrush::FSlateDynamicImageBrush

Source/Runtime/SlateCore/Public/Brushes/SlateDynamicImageBrush.h, строка 69 · function

```
FORCENOINLINE FSlateDynamicImageBrush::FSlateDynamicImageBrush(const FName InTextureName,const UE::Slate::FDeprecateVector2DParameter & InImageSize,const FLinearColor & InTint=FLinearColor (1.0f,1.0f,1.0f,1.0f),ESlateBrushTileType::Type InTiling=ESlateBrushTileType::NoTile,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Выполняет присваивание bIsDynamicallyLoaded из true. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 69–80

```
79 Записывает в bIsDynamicallyLoaded значение true
```

<a id="sym-1568791"></a>

## FSlateDynamicImageBrush::CreateWithImageData

Source/Runtime/SlateCore/Public/Brushes/SlateDynamicImageBrush.h, строка 90 · prototype

```
TSharedPtr<FSlateDynamicImageBrush> FSlateDynamicImageBrush::CreateWithImageData(const FName InTextureName,const UE::Slate::FDeprecateVector2DParameter & InImageSize,const TArray<uint8> & InImageData,const FLinearColor & InTint=FLinearColor (1.0f,1.0f,1.0f,1.0f),ESlateBrushTileType::Type InTiling=ESlateBrushTileType::NoTile,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565427)

Комментарий исходника

```
@param InTextureName		The name to use when registering the image data as a texture.
@param InImageSize		How large should the image be (not necessarily the image size on disk)
@param InImageData		The raw image data formatted as BGRA
@param InTint				The tint of the image.
@param InTiling			How do we tile if at all?
@param InImageType		The type of image this this is
```

<a id="sym-1568792"></a>

## FSlateDynamicImageBrush::ReleaseResource

Source/Runtime/SlateCore/Public/Brushes/SlateDynamicImageBrush.h, строка 101 · prototype

```
void FSlateDynamicImageBrush::ReleaseResource()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565428)

Комментарий исходника

```
Releases the resource when it is safe to do so
```

<a id="sym-1568793"></a>

## FSlateDynamicImageBrush::~FSlateDynamicImageBrush

Source/Runtime/SlateCore/Public/Brushes/SlateDynamicImageBrush.h, строка 104 · prototype

```
FSlateDynamicImageBrush::~FSlateDynamicImageBrush()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565430)

Комментарий исходника

```
Destructor.
```

<a id="sym-1568794"></a>

## FSlateDynamicImageBrush::ReleaseResourceInternal

Source/Runtime/SlateCore/Public/Brushes/SlateDynamicImageBrush.h, строка 107 · prototype

```
void FSlateDynamicImageBrush::ReleaseResourceInternal()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565429)

<a id="sym-1568795"></a>

## FSlateDynamicImageBrush::InitFromTextureObject

Source/Runtime/SlateCore/Public/Brushes/SlateDynamicImageBrush.h, строка 109 · function

```
void FSlateDynamicImageBrush::InitFromTextureObject(FName InTextureName)
```

AST · строки 109–128

```
111 Объявляет — UObject* Object = GetResourceObject();
113 Если (Object != nullptr)
118   Если (!Object->IsRooted())
120     Вызывает ensureMsgf(false, TEXT("This hack usually results in a crash during loading screens in slate.  Please change any code that arrives here to not use FSlateDynamicImageBrush.  In the case of loading screens, you can use FDeferredCleanupSlateBrush.  Which correctly accounts for both GC lifetime, and the lifetime of the object through the slate rendering pipeline which may be several frames after you stop using it."))
122     Вызывает Object->AddToRoot()
123     Записывает в bRemoveResourceFromRootSet значение true
126   Записывает в ResourceName значение InTextureName
```

<a id="sym-1568796"></a>

## FSlateImageBrush::FSlateImageBrush

Source/Runtime/SlateCore/Public/Brushes/SlateImageBrush.h, строка 23 · function

```
FORCENOINLINE FSlateImageBrush::FSlateImageBrush(const FName & InImageName,const UE::Slate::FDeprecateVector2DParameter & InImageSize,const FLinearColor & InTint=FLinearColor (1,1,1,1),ESlateBrushTileType::Type InTiling=ESlateBrushTileType::NoTile,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 23–25

```
25 Пустое тело функции.
```

<a id="sym-1568797"></a>

## FSlateImageBrush::FSlateImageBrush

Source/Runtime/SlateCore/Public/Brushes/SlateImageBrush.h, строка 27 · function

```
FORCENOINLINE FSlateImageBrush::FSlateImageBrush(const FString & InImageName,const UE::Slate::FDeprecateVector2DParameter & InImageSize,const FLinearColor & InTint=FLinearColor (1,1,1,1),ESlateBrushTileType::Type InTiling=ESlateBrushTileType::NoTile,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 27–29

```
29 Пустое тело функции.
```

<a id="sym-1568798"></a>

## FSlateImageBrush::FSlateImageBrush

Source/Runtime/SlateCore/Public/Brushes/SlateImageBrush.h, строка 31 · function

```
FORCENOINLINE FSlateImageBrush::FSlateImageBrush(const ANSICHAR * InImageName,const UE::Slate::FDeprecateVector2DParameter & InImageSize,const FLinearColor & InTint=FLinearColor (1,1,1,1),ESlateBrushTileType::Type InTiling=ESlateBrushTileType::NoTile,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 31–33

```
33 Пустое тело функции.
```

<a id="sym-1568799"></a>

## FSlateImageBrush::FSlateImageBrush

Source/Runtime/SlateCore/Public/Brushes/SlateImageBrush.h, строка 35 · function

```
FORCENOINLINE FSlateImageBrush::FSlateImageBrush(const WIDECHAR * InImageName,const UE::Slate::FDeprecateVector2DParameter & InImageSize,const FLinearColor & InTint=FLinearColor (1,1,1,1),ESlateBrushTileType::Type InTiling=ESlateBrushTileType::NoTile,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 35–37

```
37 Пустое тело функции.
```

<a id="sym-1568800"></a>

## FSlateImageBrush::FSlateImageBrush

Source/Runtime/SlateCore/Public/Brushes/SlateImageBrush.h, строка 39 · function

```
FORCENOINLINE FSlateImageBrush::FSlateImageBrush(const FName & InImageName,const UE::Slate::FDeprecateVector2DParameter & InImageSize,const TSharedRef<FLinearColor> & InTint,ESlateBrushTileType::Type InTiling=ESlateBrushTileType::NoTile,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 39–41

```
41 Пустое тело функции.
```

<a id="sym-1568801"></a>

## FSlateImageBrush::FSlateImageBrush

Source/Runtime/SlateCore/Public/Brushes/SlateImageBrush.h, строка 43 · function

```
FORCENOINLINE FSlateImageBrush::FSlateImageBrush(const FString & InImageName,const UE::Slate::FDeprecateVector2DParameter & InImageSize,const TSharedRef<FLinearColor> & InTint,ESlateBrushTileType::Type InTiling=ESlateBrushTileType::NoTile,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 43–45

```
45 Пустое тело функции.
```

<a id="sym-1568802"></a>

## FSlateImageBrush::FSlateImageBrush

Source/Runtime/SlateCore/Public/Brushes/SlateImageBrush.h, строка 47 · function

```
FORCENOINLINE FSlateImageBrush::FSlateImageBrush(const ANSICHAR * InImageName,const UE::Slate::FDeprecateVector2DParameter & InImageSize,const TSharedRef<FLinearColor> & InTint,ESlateBrushTileType::Type InTiling=ESlateBrushTileType::NoTile,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 47–49

```
49 Пустое тело функции.
```

<a id="sym-1568803"></a>

## FSlateImageBrush::FSlateImageBrush

Source/Runtime/SlateCore/Public/Brushes/SlateImageBrush.h, строка 51 · function

```
FORCENOINLINE FSlateImageBrush::FSlateImageBrush(const TCHAR * InImageName,const UE::Slate::FDeprecateVector2DParameter & InImageSize,const TSharedRef<FLinearColor> & InTint,ESlateBrushTileType::Type InTiling=ESlateBrushTileType::NoTile,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 51–53

```
53 Пустое тело функции.
```

<a id="sym-1568804"></a>

## FSlateImageBrush::FSlateImageBrush

Source/Runtime/SlateCore/Public/Brushes/SlateImageBrush.h, строка 55 · function

```
FORCENOINLINE FSlateImageBrush::FSlateImageBrush(const FName & InImageName,const UE::Slate::FDeprecateVector2DParameter & InImageSize,const FSlateColor & InTint,ESlateBrushTileType::Type InTiling=ESlateBrushTileType::NoTile,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 55–57

```
57 Пустое тело функции.
```

<a id="sym-1568805"></a>

## FSlateImageBrush::FSlateImageBrush

Source/Runtime/SlateCore/Public/Brushes/SlateImageBrush.h, строка 59 · function

```
FORCENOINLINE FSlateImageBrush::FSlateImageBrush(const FString & InImageName,const UE::Slate::FDeprecateVector2DParameter & InImageSize,const FSlateColor & InTint,ESlateBrushTileType::Type InTiling=ESlateBrushTileType::NoTile,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 59–61

```
61 Пустое тело функции.
```

<a id="sym-1568806"></a>

## FSlateImageBrush::FSlateImageBrush

Source/Runtime/SlateCore/Public/Brushes/SlateImageBrush.h, строка 63 · function

```
FORCENOINLINE FSlateImageBrush::FSlateImageBrush(const ANSICHAR * InImageName,const UE::Slate::FDeprecateVector2DParameter & InImageSize,const FSlateColor & InTint,ESlateBrushTileType::Type InTiling=ESlateBrushTileType::NoTile,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 63–65

```
65 Пустое тело функции.
```

<a id="sym-1568807"></a>

## FSlateImageBrush::FSlateImageBrush

Source/Runtime/SlateCore/Public/Brushes/SlateImageBrush.h, строка 67 · function

```
FORCENOINLINE FSlateImageBrush::FSlateImageBrush(const TCHAR * InImageName,const UE::Slate::FDeprecateVector2DParameter & InImageSize,const FSlateColor & InTint,ESlateBrushTileType::Type InTiling=ESlateBrushTileType::NoTile,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 67–69

```
69 Пустое тело функции.
```

<a id="sym-1568808"></a>

## FSlateImageBrush::FSlateImageBrush

Source/Runtime/SlateCore/Public/Brushes/SlateImageBrush.h, строка 79 · function

```
FORCENOINLINE FSlateImageBrush::FSlateImageBrush(UObject * InResourceObject,const UE::Slate::FDeprecateVector2DParameter & InImageSize,const FSlateColor & InTint=FSlateColor (FLinearColor (1,1,1,1)),ESlateBrushTileType::Type InTiling=ESlateBrushTileType::NoTile,ESlateBrushImageType::Type InImageType=ESlateBrushImageType::FullColor)
```

Границы Ctags · строки 79–81

```
81 Пустое тело функции.
```

<a id="sym-1568809"></a>

## FSlateVectorImageBrush::FSlateVectorImageBrush

Source/Runtime/SlateCore/Public/Brushes/SlateImageBrush.h, строка 88 · function

```
FSlateVectorImageBrush::FSlateVectorImageBrush(const FString & InImageName,const UE::Slate::FDeprecateVector2DParameter & InImageSize,const FSlateColor & InTint,ESlateBrushTileType::Type InTiling=ESlateBrushTileType::NoTile)
```

AST · строки 88–90

```
89 Инициализирует — : FSlateImageBrush(InImageName, InImageSize, InTint, InTiling, ESlateBrushImageType::Vector)
90 Пустое тело функции.
```

<a id="sym-1568810"></a>

## FSlateVectorImageBrush::FSlateVectorImageBrush

Source/Runtime/SlateCore/Public/Brushes/SlateImageBrush.h, строка 92 · function

```
FSlateVectorImageBrush::FSlateVectorImageBrush(const FString & InImageName,const UE::Slate::FDeprecateVector2DParameter & InImageSize,const FLinearColor & InTint=FLinearColor (1,1,1,1),ESlateBrushTileType::Type InTiling=ESlateBrushTileType::NoTile)
```

AST · строки 92–94

```
93 Инициализирует — : FSlateImageBrush(InImageName, InImageSize, InTint, InTiling, ESlateBrushImageType::Vector)
94 Пустое тело функции.
```

<a id="sym-1568811"></a>

## FSlateNoResource::FSlateNoResource

Source/Runtime/SlateCore/Public/Brushes/SlateNoResource.h, строка 21 · function

```
FORCENOINLINE FSlateNoResource::FSlateNoResource(const UE::Slate::FDeprecateVector2DParameter & InImageSize=FVector2f::ZeroVector)
```

Границы Ctags · строки 21–23

```
23 Пустое тело функции.
```

<a id="sym-1568812"></a>

## FSlateOptionalBrush::FSlateOptionalBrush

Source/Runtime/SlateCore/Public/Brushes/SlateNoResource.h, строка 33 · function

```
FSlateOptionalBrush::FSlateOptionalBrush(const UE::Slate::FDeprecateVector2DParameter & InImageSize=FVector2f::ZeroVector)
```

AST · строки 33–37

```
34 Инициализирует — : FSlateBrush(ESlateBrushDrawType::NoDrawType, FName(NAME_None), FMargin(0), ESlateBrushTileType::NoTile, ESlateBrushImageType::NoImage, InImageSize)
36 Записывает в bIsSet значение false
```

<a id="sym-1568813"></a>

## FSlateRoundedBoxBrush::FSlateRoundedBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateRoundedBoxBrush.h, строка 19 · function

```
FORCENOINLINE FSlateRoundedBoxBrush::FSlateRoundedBoxBrush(const FillColorType & InColor,const UE::Slate::FDeprecateVector2DParameter & InImageSize=FVector2f::ZeroVector)
```

Границы Ctags · строки 19–31

```
30 Пустое тело функции.
```

<a id="sym-1568814"></a>

## FSlateRoundedBoxBrush::FSlateRoundedBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateRoundedBoxBrush.h, строка 34 · function

```
FORCENOINLINE FSlateRoundedBoxBrush::FSlateRoundedBoxBrush(const FillColorType & InColor,const UE::Slate::FDeprecateVector2DResult & InImageSize)
```

AST · строки 34–37

```
36 Пустое тело функции.
```

<a id="sym-1568815"></a>

## FSlateRoundedBoxBrush::FSlateRoundedBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateRoundedBoxBrush.h, строка 41 · function

```
FORCENOINLINE FSlateRoundedBoxBrush::FSlateRoundedBoxBrush(const FillColorType & InColor,const FVector2D & InImageSize)
```

AST · строки 41–44

```
43 Пустое тело функции.
```

<a id="sym-1568816"></a>

## FSlateRoundedBoxBrush::FSlateRoundedBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateRoundedBoxBrush.h, строка 47 · function

```
FORCENOINLINE FSlateRoundedBoxBrush::FSlateRoundedBoxBrush(const FillColorType & InColor,const FVector2f & InImageSize)
```

AST · строки 47–50

```
49 Пустое тело функции.
```

<a id="sym-1568817"></a>

## FSlateRoundedBoxBrush::FSlateRoundedBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateRoundedBoxBrush.h, строка 53 · function

```
FORCENOINLINE FSlateRoundedBoxBrush::FSlateRoundedBoxBrush(const FName InFillResourceName,const FillColorType & FillColorTint,const UE::Slate::FDeprecateVector2DParameter & InImageSize=FVector2f::ZeroVector,ESlateBrushTileType::Type InTileType=ESlateBrushTileType::NoTile)
```

Границы Ctags · строки 53–65

```
64 Пустое тело функции.
```

<a id="sym-1568818"></a>

## FSlateRoundedBoxBrush::FSlateRoundedBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateRoundedBoxBrush.h, строка 75 · function

```
FORCENOINLINE FSlateRoundedBoxBrush::FSlateRoundedBoxBrush(const FillColorType & InColor,RadiusType InRadius,const UE::Slate::FDeprecateVector2DParameter & InImageSize=FVector2f::ZeroVector)
```

Границы Ctags · строки 75–88

```
87 Записывает в OutlineSettings значение FSlateBrushOutlineSettings(InRadius)
```

<a id="sym-1568819"></a>

## FSlateRoundedBoxBrush::FSlateRoundedBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateRoundedBoxBrush.h, строка 92 · function

```
FORCENOINLINE FSlateRoundedBoxBrush::FSlateRoundedBoxBrush(const FName InFillResourceName,const FillColorType & FillColorTint,RadiusType InRadius,const UE::Slate::FDeprecateVector2DParameter & InImageSize=FVector2f::ZeroVector,ESlateBrushTileType::Type InTileType=ESlateBrushTileType::NoTile)
```

Границы Ctags · строки 92–105

```
104 Записывает в OutlineSettings значение FSlateBrushOutlineSettings(InRadius)
```

<a id="sym-1568820"></a>

## FSlateRoundedBoxBrush::FSlateRoundedBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateRoundedBoxBrush.h, строка 116 · function

```
FORCENOINLINE FSlateRoundedBoxBrush::FSlateRoundedBoxBrush(const FillColorType & InColor,const OutlineColorType & InOutlineColor,float InOutlineWidth,const UE::Slate::FDeprecateVector2DParameter & InImageSize=FVector2f::ZeroVector)
```

Границы Ctags · строки 116–129

```
128 Записывает в OutlineSettings значение FSlateBrushOutlineSettings(InOutlineColor, InOutlineWidth)
```

<a id="sym-1568821"></a>

## FSlateRoundedBoxBrush::FSlateRoundedBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateRoundedBoxBrush.h, строка 139 · function

```
FORCENOINLINE FSlateRoundedBoxBrush::FSlateRoundedBoxBrush(const FName InFillResourceName,const FillColorType & FillColorTint,const OutlineColorType & InOutlineColor,float InOutlineWidth,const UE::Slate::FDeprecateVector2DParameter & InImageSize=FVector2f::ZeroVector,ESlateBrushTileType::Type InTileType=ESlateBrushTileType::NoTile)
```

Границы Ctags · строки 139–152

```
151 Записывает в OutlineSettings значение FSlateBrushOutlineSettings(InOutlineColor, InOutlineWidth)
```

<a id="sym-1568822"></a>

## FSlateRoundedBoxBrush::FSlateRoundedBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateRoundedBoxBrush.h, строка 165 · function

```
FORCENOINLINE FSlateRoundedBoxBrush::FSlateRoundedBoxBrush(const FillColorType & InColor,RadiusType InRadius,const OutlineColorType & InOutlineColor,float InOutlineWidth,const UE::Slate::FDeprecateVector2DParameter & InImageSize=FVector2f::ZeroVector)
```

Границы Ctags · строки 165–178

```
177 Записывает в OutlineSettings значение FSlateBrushOutlineSettings(InRadius, InOutlineColor, InOutlineWidth)
```

<a id="sym-1568823"></a>

## FSlateRoundedBoxBrush::FSlateRoundedBoxBrush

Source/Runtime/SlateCore/Public/Brushes/SlateRoundedBoxBrush.h, строка 189 · function

```
FORCENOINLINE FSlateRoundedBoxBrush::FSlateRoundedBoxBrush(const FName InFillResourceName,const FillColorType & FillColorTint,RadiusType InRadius,const OutlineColorType & InOutlineColor,float InOutlineWidth,const UE::Slate::FDeprecateVector2DParameter & InImageSize=FVector2f::ZeroVector,ESlateBrushTileType::Type InTileType=ESlateBrushTileType::NoTile)
```

Границы Ctags · строки 189–202

```
201 Записывает в OutlineSettings значение FSlateBrushOutlineSettings(InRadius, InOutlineColor, InOutlineWidth)
```

<a id="sym-1568824"></a>

## UE::Slate::Containers::TObservableArrayChangedArgs::MakeResetAction

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 48 · function

```
TObservableArrayChangedArgs UE::Slate::Containers::TObservableArrayChangedArgs::MakeResetAction()
```

AST · строки 48–53

```
50 Объявляет — TObservableArrayChangedArgs Result;
51 Записывает в Result.Action значение EObservableArrayChangedAction::Reset
52 Возвращает Result
```

<a id="sym-1568825"></a>

## UE::Slate::Containers::TObservableArrayChangedArgs::MakeAddAction

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 55 · function

```
TObservableArrayChangedArgs UE::Slate::Containers::TObservableArrayChangedArgs::MakeAddAction(const ArrayViewType InAddedItems,int32 InNewIndex)
```

AST · строки 55–63

```
57 Объявляет — TObservableArrayChangedArgs Result;
58 Записывает в Result.Array значение InAddedItems
59 Записывает в Result.StartIndex значение InNewIndex
60 Записывает в Result.Action значение EObservableArrayChangedAction::Add
61 Вызывает check(Result.Array.Num() > 0 && Result.StartIndex >= 0)
62 Возвращает Result
```

<a id="sym-1568826"></a>

## UE::Slate::Containers::TObservableArrayChangedArgs::MakeRemoveAction

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 65 · function

```
TObservableArrayChangedArgs UE::Slate::Containers::TObservableArrayChangedArgs::MakeRemoveAction(const ArrayViewType InRemovedItems,int32 InRemoveStartedIndex)
```

AST · строки 65–73

```
67 Объявляет — TObservableArrayChangedArgs Result;
68 Записывает в Result.Array значение InRemovedItems
69 Записывает в Result.StartIndex значение InRemoveStartedIndex
70 Записывает в Result.Action значение EObservableArrayChangedAction::Remove
71 Вызывает check(Result.Array.Num() > 0 && Result.StartIndex >= 0)
72 Возвращает Result
```

<a id="sym-1568827"></a>

## UE::Slate::Containers::TObservableArrayChangedArgs::MakeRemoveSwapAction

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 75 · function

```
TObservableArrayChangedArgs UE::Slate::Containers::TObservableArrayChangedArgs::MakeRemoveSwapAction(const ArrayViewType InRemovedItems,int32 InRemoveStartedIndex,int32 InPreviousMovedItemLocation)
```

AST · строки 75–85

```
77 Объявляет — TObservableArrayChangedArgs Result;
78 Записывает в Result.Array значение InRemovedItems
79 Записывает в Result.StartIndex значение InRemoveStartedIndex
80 Записывает в Result.MoveIndex значение InPreviousMovedItemLocation
81 Записывает в Result.Action значение EObservableArrayChangedAction::RemoveSwap
83 Вызывает check(Result.Array.Num() > 0 && (Result.MoveIndex > 0 || Result.MoveIndex == INDEX_NONE) && Result.StartIndex >= 0)
84 Возвращает Result
```

<a id="sym-1568828"></a>

## UE::Slate::Containers::TObservableArrayChangedArgs::MakeSwapAction

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 87 · function

```
TObservableArrayChangedArgs UE::Slate::Containers::TObservableArrayChangedArgs::MakeSwapAction(int32 InFirstIndex,int32 InSecondIndex)
```

AST · строки 87–95

```
89 Объявляет — TObservableArrayChangedArgs Result;
90 Записывает в Result.StartIndex значение InFirstIndex
91 Записывает в Result.MoveIndex значение InSecondIndex
92 Записывает в Result.Action значение EObservableArrayChangedAction::Swap
93 Вызывает check(Result.Array.Num() == 0 && Result.MoveIndex >= 0 && Result.StartIndex >= 0 && Result.MoveIndex != Result.StartIndex)
94 Возвращает Result
```

<a id="sym-1568829"></a>

## UE::Slate::Containers::TObservableArrayChangedArgs::GetAction

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 99 · function

```
EObservableArrayChangedAction UE::Slate::Containers::TObservableArrayChangedArgs::GetAction() const
```

AST · строки 99–102

```
101 Возвращает Action
```

<a id="sym-1568830"></a>

## UE::Slate::Containers::TObservableArrayChangedArgs::GetActionIndex

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 112 · function

```
SizeType UE::Slate::Containers::TObservableArrayChangedArgs::GetActionIndex() const
```

AST · строки 112–115

```
114 Возвращает StartIndex
```

<a id="sym-1568831"></a>

## UE::Slate::Containers::TObservableArrayChangedArgs::FRemoveSwapIndex::FRemoveSwapIndex

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 119 · function

```
UE::Slate::Containers::TObservableArrayChangedArgs::FRemoveSwapIndex::FRemoveSwapIndex(SizeType InRemoveIndex,SizeType InPreviousMovedElmenentIndex)
```

AST · строки 119–124

```
120 Инициализирует — : RemoveIndex(InRemoveIndex) , PreviousMovedElmenentIndex(InPreviousMovedElmenentIndex)
122 Пустое тело функции.
```

<a id="sym-1568832"></a>

## UE::Slate::Containers::TObservableArrayChangedArgs::GetRemovedSwapIndexes

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 143 · function

```
FRemoveSwapIndex UE::Slate::Containers::TObservableArrayChangedArgs::GetRemovedSwapIndexes() const
```

AST · строки 143–146

```
145 Возвращает (Action == EObservableArrayChangedAction::RemoveSwap) ? FRemoveSwapIndex(StartIndex, MoveIndex) : FRemoveSwapIndex(INDEX_NONE, INDEX_NONE)
```

<a id="sym-1568833"></a>

## UE::Slate::Containers::TObservableArrayChangedArgs::FSwapIndex::FSwapIndex

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 150 · function

```
UE::Slate::Containers::TObservableArrayChangedArgs::FSwapIndex::FSwapIndex(SizeType InFirstIndex,SizeType InSecondIndex)
```

AST · строки 150–155

```
151 Инициализирует — : FirstIndex(InFirstIndex) , SecondIndex(InSecondIndex)
153 Пустое тело функции.
```

<a id="sym-1568834"></a>

## UE::Slate::Containers::TObservableArrayChangedArgs::GetSwapIndex

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 163 · function

```
FSwapIndex UE::Slate::Containers::TObservableArrayChangedArgs::GetSwapIndex() const
```

AST · строки 163–166

```
165 Возвращает (Action == EObservableArrayChangedAction::Swap) ? FSwapIndex(MoveIndex, StartIndex): FSwapIndex(INDEX_NONE, INDEX_NONE)
```

<a id="sym-1568835"></a>

## UE::Slate::Containers::TObservableArrayChangedArgs::GetItems

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 169 · function

```
ArrayViewType UE::Slate::Containers::TObservableArrayChangedArgs::GetItems() const
```

AST · строки 169–172

```
171 Возвращает Array
```

<a id="sym-1568836"></a>

## UE::Slate::Containers::TObservableArray::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 197 · prototype

```
UE::Slate::Containers::TObservableArray::DECLARE_MULTICAST_DELEGATE_OneParam(FArrayChangedDelegate,ObservableArrayChangedArgsType)
```

Явное объявление · строки 197–197

```
Объявляет многоадресный делегат. Аргументы объявления — (FArrayChangedDelegate,ObservableArrayChangedArgsType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1568837"></a>

## UE::Slate::Containers::TObservableArray::TObservableArray

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 200 · prototype

```
UE::Slate::Containers::TObservableArray::TObservableArray()
```

Явное объявление · строки 200–200

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1568838"></a>

## UE::Slate::Containers::TObservableArray::TObservableArray

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 201 · function

```
UE::Slate::Containers::TObservableArray::TObservableArray(const ElementType * Ptr,SizeType Count)
```

AST · строки 201–205

```
202 Инициализирует — : Array(Ptr, Count)
203 Пустое тело функции.
```

<a id="sym-1568839"></a>

## UE::Slate::Containers::TObservableArray::TObservableArray

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 207 · function

```
UE::Slate::Containers::TObservableArray::TObservableArray(std::initializer_list<ElementType> InitList)
```

AST · строки 207–211

```
208 Инициализирует — : Array(InitList)
209 Пустое тело функции.
```

<a id="sym-1568840"></a>

## UE::Slate::Containers::TObservableArray::TObservableArray

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 214 · function

```
UE::Slate::Containers::TObservableArray::TObservableArray(const TArray<ElementType,InOtherAllocatorType> & Other)
```

AST · строки 214–218

```
215 Инициализирует — : Array(Other)
216 Пустое тело функции.
```

<a id="sym-1568841"></a>

## UE::Slate::Containers::TObservableArray::TObservableArray

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 221 · function

```
UE::Slate::Containers::TObservableArray::TObservableArray(TArray<ElementType,InOtherAllocatorType> && Other)
```

AST · строки 221–225

```
222 Инициализирует — : Array(MoveTemp(Other))
223 Пустое тело функции.
```

<a id="sym-1568842"></a>

## UE::Slate::Containers::TObservableArray::TObservableArray

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 228 · prototype

```
UE::Slate::Containers::TObservableArray::TObservableArray(const TObservableArray &)
```

Явное объявление · строки 228–228

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1568843"></a>

## UE::Slate::Containers::TObservableArray::operator =

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 229 · prototype

```
TObservableArray & UE::Slate::Containers::TObservableArray::operator =(const TObservableArray &)
```

Явное объявление · строки 229–229

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1568844"></a>

## UE::Slate::Containers::TObservableArray::TObservableArray

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 230 · prototype

```
UE::Slate::Containers::TObservableArray::TObservableArray(TObservableArray && Other)
```

Явное объявление · строки 230–230

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1568845"></a>

## UE::Slate::Containers::TObservableArray::operator =

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 231 · prototype

```
TObservableArray & UE::Slate::Containers::TObservableArray::operator =(TObservableArray && Other)
```

Явное объявление · строки 231–231

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1568846"></a>

## UE::Slate::Containers::TObservableArray::~TObservableArray

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 233 · prototype

```
UE::Slate::Containers::TObservableArray::~TObservableArray()
```

Явное объявление · строки 233–233

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1568847"></a>

## UE::Slate::Containers::TObservableArray::OnArrayChanged

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 236 · function

```
FArrayChangedDelegate & UE::Slate::Containers::TObservableArray::OnArrayChanged()
```

Границы Ctags · строки 236–239

```
238 Возвращает ArrayChangedDelegate
```

<a id="sym-1568848"></a>

## UE::Slate::Containers::TObservableArray::Add

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 242 · function

```
SizeType UE::Slate::Containers::TObservableArray::Add(const ElementType & Item)
```

AST · строки 242–247

```
244 Объявляет — SizeType NewIndex = Array.Add(Item);
245 Вызывает ArrayChangedDelegate.Broadcast(ObservableArrayChangedArgsType::MakeAddAction({ GetData() + NewIndex, 1 }, NewIndex))
246 Возвращает NewIndex
```

<a id="sym-1568849"></a>

## UE::Slate::Containers::TObservableArray::Add

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 249 · function

```
SizeType UE::Slate::Containers::TObservableArray::Add(ElementType && Item)
```

AST · строки 249–254

```
251 Объявляет — int32 NewIndex = Array.Add(MoveTempIfPossible(Item));
252 Вызывает ArrayChangedDelegate.Broadcast(ObservableArrayChangedArgsType::MakeAddAction({ GetData() + NewIndex, 1 }, NewIndex))
253 Возвращает NewIndex
```

<a id="sym-1568850"></a>

## UE::Slate::Containers::TObservableArray::Emplace

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 257 · function

```
SizeType UE::Slate::Containers::TObservableArray::Emplace(InArgTypes &&...Args)
```

AST · строки 257–262

```
259 Объявляет — SizeType NewIndex = Array.Emplace(Forward<InArgTypes>(Args)...);
260 Вызывает ArrayChangedDelegate.Broadcast(ObservableArrayChangedArgsType::MakeAddAction({ GetData() + NewIndex, 1 }, NewIndex))
261 Возвращает NewIndex
```

<a id="sym-1568851"></a>

## UE::Slate::Containers::TObservableArray::EmplaceAt

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 265 · function

```
void UE::Slate::Containers::TObservableArray::EmplaceAt(SizeType Index,InArgTypes &&...Args)
```

AST · строки 265–269

```
267 Вызывает Array.EmplaceAt(Index, Forward<InArgTypes>(Args)...)
268 Вызывает ArrayChangedDelegate.Broadcast(ObservableArrayChangedArgsType::MakeAddAction({ GetData() + Index, 1 }, Index))
```

<a id="sym-1568852"></a>

## UE::Slate::Containers::TObservableArray::Append

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 272 · function

```
void UE::Slate::Containers::TObservableArray::Append(const TObservableArray<OtherElementType> & Source)
```

Передаёт управление Append с аргументами Source.Array. Сам вызов записан как отдельная инструкция.

AST · строки 272–275

```
274 Вызывает Append(Source.Array)
```

<a id="sym-1568853"></a>

## UE::Slate::Containers::TObservableArray::Append

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 278 · function

```
void UE::Slate::Containers::TObservableArray::Append(const TArray<OtherElementType,OtherAllocatorType> & Source)
```

AST · строки 278–287

```
280 Если (Source.Num() > 0)
282   Объявляет — SizeType PreviousNum = Array.Num();
283   Вызывает Array.Append(Source)
284   Объявляет — SizeType NewNum = Array.Num();
285   Вызывает ArrayChangedDelegate.Broadcast(ObservableArrayChangedArgsType::MakeAddAction({ GetData() + PreviousNum, NewNum - PreviousNum }, PreviousNum))
```

<a id="sym-1568854"></a>

## UE::Slate::Containers::TObservableArray::Append

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 290 · function

```
void UE::Slate::Containers::TObservableArray::Append(TArray<OtherElementType,OtherAllocator> && Source)
```

AST · строки 290–299

```
292 Если (Source.Num() > 0)
294   Объявляет — SizeType PreviousNum = Array.Num();
295   Вызывает Array.Append(MoveTempIfPossible(Source))
296   Объявляет — SizeType NewNum = Array.Num();
297   Вызывает ArrayChangedDelegate.Broadcast(ObservableArrayChangedArgsType::MakeAddAction({ GetData() + PreviousNum, NewNum - PreviousNum }, PreviousNum))
```

<a id="sym-1568855"></a>

## UE::Slate::Containers::TObservableArray::RemoveSingle

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 301 · function

```
SizeType UE::Slate::Containers::TObservableArray::RemoveSingle(const ElementType & Item,EAllowShrinking AllowShrinking=EAllowShrinking::Default)
```

AST · строки 301–310

```
303 Объявляет — SizeType Index = Array.Find(Item);
304 Если (Index == INDEX_NONE)
306   Возвращает 0
308 Вызывает RemoveAt(Index, 1, AllowShrinking)
309 Возвращает 1
```

<a id="sym-1568856"></a>

## UE::Slate::Containers::TObservableArray::RemoveSingleSwap

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 312 · function

```
SizeType UE::Slate::Containers::TObservableArray::RemoveSingleSwap(const ElementType & Item,EAllowShrinking AllowShrinking=EAllowShrinking::Default)
```

AST · строки 312–321

```
314 Объявляет — SizeType Index = Array.Find(Item);
315 Если (Index == INDEX_NONE)
317   Возвращает 0
319 Вызывает RemoveAtSwap(Index, 1, AllowShrinking)
320 Возвращает 1
```

<a id="sym-1568857"></a>

## UE::Slate::Containers::TObservableArray::RemoveAt

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 323 · function

```
void UE::Slate::Containers::TObservableArray::RemoveAt(SizeType Index,EAllowShrinking AllowShrinking=EAllowShrinking::Default)
```

AST · строки 323–331

```
325 Вызывает check((Index >= 0) & (Index < Num()))
327 Объявляет — ElementType RemovedElement = MoveTemp(Array[Index]);
329 Вызывает Array.RemoveAt(Index, AllowShrinking)
330 Вызывает ArrayChangedDelegate.Broadcast(ObservableArrayChangedArgsType::MakeRemoveAction({ &RemovedElement, 1 }, Index))
```

<a id="sym-1568858"></a>

## UE::Slate::Containers::TObservableArray::RemoveAt

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 333 · function

```
void UE::Slate::Containers::TObservableArray::RemoveAt(SizeType Index,CountType NumToRemove,EAllowShrinking AllowShrinking=EAllowShrinking::Default)
```

AST · строки 333–360

```
335 Операция — static_assert(!std::is_same_v<CountType, bool>, "TObservableArray::RemoveAt: unexpected bool passed as the Count argument");
336 Вызывает check((NumToRemove > 0) & (Index >= 0) & (Index + NumToRemove <= Num()))
337 Если (NumToRemove > 0)
339   Если (NumToRemove == 1)
341     Объявляет — ElementType RemovedElement = MoveTemp(Array[Index]);
342     Вызывает Array.RemoveAt(Index, NumToRemove, AllowShrinking)
343     Вызывает ArrayChangedDelegate.Broadcast(ObservableArrayChangedArgsType::MakeRemoveAction({ &RemovedElement, 1 }, Index))
345   Иначе
348     Объявляет — FMemMark Mark(FMemStack::Get());
349     Объявляет — TArray<ElementType, TMemStackAllocator<>> RemovedElements;
350     Вызывает RemovedElements.Reserve(NumToRemove)
351     Цикл — for (SizeType RemoveIndex = 0; RemoveIndex < NumToRemove; ++RemoveIndex)
353       Вызывает RemovedElements.Add(MoveTemp(Array[RemoveIndex + Index]))
356     Вызывает Array.RemoveAt(Index, NumToRemove, AllowShrinking)
357     Вызывает ArrayChangedDelegate.Broadcast(ObservableArrayChangedArgsType::MakeRemoveAction({ RemovedElements.GetData(), NumToRemove }, Index))
```

<a id="sym-1568859"></a>

## UE::Slate::Containers::TObservableArray::RemoveAtSwap

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 362 · function

```
void UE::Slate::Containers::TObservableArray::RemoveAtSwap(SizeType Index,EAllowShrinking AllowShrinking=EAllowShrinking::Default)
```

AST · строки 362–371

```
364 Объявляет — SizeType PreviousNum = Array.Num();
365 Объявляет — SizeType SwapAmount = FPlatformMath::Min(1, PreviousNum - (Index + 1));
367 Объявляет — ElementType RemovedElement = MoveTemp(Array[Index]);
369 Вызывает Array.RemoveAtSwap(Index, AllowShrinking)
370 Вызывает ArrayChangedDelegate.Broadcast(ObservableArrayChangedArgsType::MakeRemoveSwapAction({ &RemovedElement, 1 }, Index, PreviousNum - SwapAmount))
```

<a id="sym-1568860"></a>

## UE::Slate::Containers::TObservableArray::RemoveAtSwap

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 373 · function

```
void UE::Slate::Containers::TObservableArray::RemoveAtSwap(SizeType Index,CountType NumToRemove,EAllowShrinking AllowShrinking=EAllowShrinking::Default)
```

AST · строки 373–403

```
375 Операция — static_assert(!std::is_same_v<CountType, bool>, "TObservableArray::RemoveAtSwap: unexpected bool passed as the Count argument");
376 Вызывает check((NumToRemove > 0) & (Index >= 0) & (Index + NumToRemove <= Num()))
377 Если (NumToRemove > 0)
379   Объявляет — SizeType PreviousNum = Array.Num();
380   Объявляет — SizeType SwapAmount = FPlatformMath::Min(NumToRemove, PreviousNum - (Index + NumToRemove));
381   Если (NumToRemove == 1)
383     Объявляет — ElementType RemovedElement = MoveTemp(Array[Index]);
385     Вызывает Array.RemoveAtSwap(Index, NumToRemove, AllowShrinking)
386     Вызывает ArrayChangedDelegate.Broadcast(ObservableArrayChangedArgsType::MakeRemoveSwapAction({ &RemovedElement, 1 }, Index, PreviousNum - SwapAmount))
388   Иначе
391     Объявляет — FMemMark Mark(FMemStack::Get());
392     Объявляет — TArray<ElementType, TMemStackAllocator<>> RemovedElements;
393     Вызывает RemovedElements.Reserve(NumToRemove)
394     Цикл — for (SizeType RemoveIndex = 0; RemoveIndex < NumToRemove; ++RemoveIndex)
396       Вызывает RemovedElements.Add(MoveTemp(Array[RemoveIndex + Index]))
399     Вызывает Array.RemoveAtSwap(Index, NumToRemove, AllowShrinking)
400     Вызывает ArrayChangedDelegate.Broadcast(ObservableArrayChangedArgsType::MakeRemoveSwapAction({ RemovedElements.GetData(), NumToRemove }, Index, PreviousNum - SwapAmount))
```

<a id="sym-1568861"></a>

## UE::Slate::Containers::TObservableArray::Swap

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 405 · function

```
void UE::Slate::Containers::TObservableArray::Swap(SizeType FirstIndexToSwap,SizeType SecondIndexToSwap)
```

AST · строки 405–413

```
407 Вызывает check(FirstIndexToSwap >= 0 && SecondIndexToSwap >= 0)
408 Если (FirstIndexToSwap != SecondIndexToSwap)
410   Вызывает Array.SwapMemory(FirstIndexToSwap, SecondIndexToSwap)
411   Вызывает ArrayChangedDelegate.Broadcast(ObservableArrayChangedArgsType::MakeSwapAction(FirstIndexToSwap, SecondIndexToSwap))
```

<a id="sym-1568862"></a>

## UE::Slate::Containers::TObservableArray::Reset

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 415 · function

```
void UE::Slate::Containers::TObservableArray::Reset(SizeType NewSize=0)
```

AST · строки 415–423

```
417 Объявляет — SizeType PreviousNum = Array.Num();
418 Вызывает Array.Reset(NewSize)
419 Если (PreviousNum > 0)
421   Вызывает ArrayChangedDelegate.Broadcast(ObservableArrayChangedArgsType::MakeResetAction())
```

<a id="sym-1568863"></a>

## UE::Slate::Containers::TObservableArray::Reserve

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 425 · function

```
void UE::Slate::Containers::TObservableArray::Reserve(SizeType Number)
```

Передаёт управление Array.Reserve с аргументами Number. Сам вызов записан как отдельная инструкция.

AST · строки 425–428

```
427 Вызывает Array.Reserve(Number)
```

<a id="sym-1568864"></a>

## UE::Slate::Containers::TObservableArray::IsEmpty

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 430 · function

```
bool UE::Slate::Containers::TObservableArray::IsEmpty() const
```

Возвращает результат Array.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–433

```
432 Возвращает Array.IsEmpty()
```

<a id="sym-1568865"></a>

## UE::Slate::Containers::TObservableArray::Num

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 435 · function

```
int32 UE::Slate::Containers::TObservableArray::Num() const
```

Возвращает результат Array.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–438

```
437 Возвращает Array.Num()
```

<a id="sym-1568866"></a>

## UE::Slate::Containers::TObservableArray::IsValidIndex

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 440 · function

```
bool UE::Slate::Containers::TObservableArray::IsValidIndex(SizeType Index) const
```

Возвращает результат Array.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–443

```
442 Возвращает Array.IsValidIndex(Index)
```

<a id="sym-1568867"></a>

## UE::Slate::Containers::TObservableArray::operator []

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 445 · function

```
ElementType & UE::Slate::Containers::TObservableArray::operator [](SizeType Index)
```

Границы Ctags · строки 445–448

```
447 Возвращает GetData()[Index]
```

<a id="sym-1568868"></a>

## UE::Slate::Containers::TObservableArray::operator []

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 450 · function

```
const ElementType & UE::Slate::Containers::TObservableArray::operator [](SizeType Index) const
```

Границы Ctags · строки 450–453

```
452 Возвращает GetData()[Index]
```

<a id="sym-1568869"></a>

## UE::Slate::Containers::TObservableArray::GetData

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 455 · function

```
ElementType * UE::Slate::Containers::TObservableArray::GetData()
```

Возвращает результат Array.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–458

```
457 Возвращает Array.GetData()
```

<a id="sym-1568870"></a>

## UE::Slate::Containers::TObservableArray::GetData

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 460 · function

```
const ElementType * UE::Slate::Containers::TObservableArray::GetData() const
```

Возвращает результат Array.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 460–463

```
462 Возвращает Array.GetData()
```

<a id="sym-1568871"></a>

## UE::Slate::Containers::TObservableArray::Contains

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 466 · function

```
bool UE::Slate::Containers::TObservableArray::Contains(const ComparisonType & Item) const
```

Возвращает результат Array.Contains с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–469

```
468 Возвращает Array.Contains(Item)
```

<a id="sym-1568872"></a>

## UE::Slate::Containers::TObservableArray::ContainsByPredicate

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 472 · function

```
SizeType UE::Slate::Containers::TObservableArray::ContainsByPredicate(InPredicate Pred) const
```

Возвращает результат Array.ContainsByPredicate с аргументами Pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 472–475

```
474 Возвращает Array.ContainsByPredicate(Pred)
```

<a id="sym-1568873"></a>

## UE::Slate::Containers::TObservableArray::Find

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 477 · function

```
SizeType UE::Slate::Containers::TObservableArray::Find(const ElementType & Item) const
```

Возвращает результат Array.Find с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–480

```
479 Возвращает Array.Find(Item)
```

<a id="sym-1568874"></a>

## UE::Slate::Containers::TObservableArray::FindByPredicate

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 483 · function

```
ElementType * UE::Slate::Containers::TObservableArray::FindByPredicate(InPredicate Pred)
```

Возвращает результат Array.FindByPredicate с аргументами Pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 483–486

```
485 Возвращает Array.FindByPredicate(Pred)
```

<a id="sym-1568875"></a>

## UE::Slate::Containers::TObservableArray::FindByPredicate

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 489 · function

```
const ElementType * UE::Slate::Containers::TObservableArray::FindByPredicate(InPredicate Pred) const
```

Возвращает результат Array.FindByPredicate с аргументами Pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 489–492

```
491 Возвращает Array.FindByPredicate(Pred)
```

<a id="sym-1568876"></a>

## UE::Slate::Containers::TObservableArray::IndexByPredicate

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 496 · function

```
SizeType UE::Slate::Containers::TObservableArray::IndexByPredicate(InPredicate Pred) const
```

Возвращает результат Array.IndexOfByPredicate с аргументами Pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–499

```
498 Возвращает Array.IndexOfByPredicate(Pred)
```

<a id="sym-1568877"></a>

## UE::Slate::Containers::TObservableArray::IndexOfByPredicate

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 502 · function

```
SizeType UE::Slate::Containers::TObservableArray::IndexOfByPredicate(InPredicate Pred) const
```

Возвращает результат Array.IndexOfByPredicate с аргументами Pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 502–505

```
504 Возвращает Array.IndexOfByPredicate(Pred)
```

<a id="sym-1568878"></a>

## UE::Slate::Containers::TObservableArray::operator ==

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 509 · function

```
bool UE::Slate::Containers::TObservableArray::operator ==(TArray<ElementType,InOtherAllocatorType> & OtherArray) const
```

AST с фрагментами · строки 509–512

```
511 Возвращает Array.operator==(OtherArray)
```

<a id="sym-1568879"></a>

## UE::Slate::Containers::TObservableArray::operator ==

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 514 · function

```
bool UE::Slate::Containers::TObservableArray::operator ==(const TObservableArray & OtherArray) const
```

AST с фрагментами · строки 514–517

```
516 Возвращает Array.operator==(OtherArray.Array)
```

<a id="sym-1568880"></a>

## UE::Slate::Containers::operator ==

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 520 · function

```
bool UE::Slate::Containers::operator ==(TArray<ElementType,InOtherAllocatorType> & OtherArray,const TObservableArray & Self)
```

AST с фрагментами · строки 520–523

```
522 Возвращает Self.Array.operator==(OtherArray)
```

<a id="sym-1568881"></a>

## UE::Slate::Containers::TObservableArray::begin

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 526 · function

```
RangedForIteratorType UE::Slate::Containers::TObservableArray::begin()
```

Возвращает результат Array.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 526–529

```
528 Возвращает Array.begin()
```

<a id="sym-1568882"></a>

## UE::Slate::Containers::TObservableArray::begin

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 531 · function

```
RangedForConstIteratorType UE::Slate::Containers::TObservableArray::begin() const
```

Возвращает результат Array.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 531–534

```
533 Возвращает Array.begin()
```

<a id="sym-1568883"></a>

## UE::Slate::Containers::TObservableArray::end

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 536 · function

```
RangedForIteratorType UE::Slate::Containers::TObservableArray::end()
```

Возвращает результат Array.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–539

```
538 Возвращает Array.end()
```

<a id="sym-1568884"></a>

## UE::Slate::Containers::TObservableArray::end

Source/Runtime/SlateCore/Public/Containers/ObservableArray.h, строка 541 · function

```
RangedForConstIteratorType UE::Slate::Containers::TObservableArray::end() const
```

Возвращает результат Array.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 541–544

```
543 Возвращает Array.end()
```

<a id="sym-1568885"></a>

## UE::Slate::FSlateCrashReporterScope::FSlateCrashReporterScope

Source/Runtime/SlateCore/Public/Debugging/SlateCrashReporterHandler.h, строка 26 · prototype

```
UE::Slate::FSlateCrashReporterScope::FSlateCrashReporterScope(const SWidget & Widget,FName Context)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565743)

<a id="sym-1568886"></a>

## UE::Slate::FSlateCrashReporterScope::~FSlateCrashReporterScope

Source/Runtime/SlateCore/Public/Debugging/SlateCrashReporterHandler.h, строка 27 · prototype

```
UE::Slate::FSlateCrashReporterScope::~FSlateCrashReporterScope()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565744)

<a id="sym-1568887"></a>

## FSlateDebuggingInputEventArgs::FSlateDebuggingInputEventArgs

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 98 · prototype

```
FSlateDebuggingInputEventArgs::FSlateDebuggingInputEventArgs(ESlateDebuggingInputEvent InInputEventType,const FInputEvent * InInputEvent,const FReply & InReply,const TSharedPtr<SWidget> & InHandlerWidget,const FString & InAdditionalContent)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565745)

<a id="sym-1568888"></a>

## FSlateDebuggingInputEventArgs::ToText

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 106 · prototype

```
FText FSlateDebuggingInputEventArgs::ToText() const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565746)

<a id="sym-1568889"></a>

## FSlateDebuggingCursorQueryEventArgs::FSlateDebuggingCursorQueryEventArgs

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 112 · prototype

```
FSlateDebuggingCursorQueryEventArgs::FSlateDebuggingCursorQueryEventArgs(const TSharedPtr<const SWidget> & InWidgetOverridingCursor,const FCursorReply & InReply)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565755)

<a id="sym-1568890"></a>

## FSlateDebuggingCursorQueryEventArgs::ToText

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 117 · prototype

```
FText FSlateDebuggingCursorQueryEventArgs::ToText() const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565756)

<a id="sym-1568891"></a>

## FSlateDebuggingElementTypeAddedEventArgs::FSlateDebuggingElementTypeAddedEventArgs

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 123 · prototype

```
FSlateDebuggingElementTypeAddedEventArgs::FSlateDebuggingElementTypeAddedEventArgs(const FSlateWindowElementList & InElementList,int32 InElementIndex,EElementType InElementType)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565764)

<a id="sym-1568892"></a>

## FSlateDebuggingFocusEventArgs::FSlateDebuggingFocusEventArgs

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 155 · prototype

```
FSlateDebuggingFocusEventArgs::FSlateDebuggingFocusEventArgs(ESlateDebuggingFocusEvent InFocusEventType,const FFocusEvent & InFocusEvent,const FWeakWidgetPath & InOldFocusedWidgetPath,const TSharedPtr<SWidget> & InOldFocusedWidget,const FWidgetPath & InNewFocusedWidgetPath,const TSharedPtr<SWidget> & InNewFocusedWidget)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565747)

<a id="sym-1568893"></a>

## FSlateDebuggingFocusEventArgs::ToText

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 171 · prototype

```
FText FSlateDebuggingFocusEventArgs::ToText() const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565748)

<a id="sym-1568894"></a>

## FSlateDebuggingNavigationEventArgs::FSlateDebuggingNavigationEventArgs

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 177 · prototype

```
FSlateDebuggingNavigationEventArgs::FSlateDebuggingNavigationEventArgs(const FNavigationEvent & InNavigationEvent,const FNavigationReply & InNavigationReply,const FWidgetPath & InNavigationSource,const TSharedPtr<SWidget> & InDestinationWidget,const ESlateDebuggingNavigationMethod InNavigationMethod)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565749)

<a id="sym-1568895"></a>

## FSlateDebuggingNavigationEventArgs::ToText

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 191 · prototype

```
FText FSlateDebuggingNavigationEventArgs::ToText() const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565750)

<a id="sym-1568896"></a>

## FSlateDebuggingWarningEventArgs::FSlateDebuggingWarningEventArgs

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 202 · prototype

```
FSlateDebuggingWarningEventArgs::FSlateDebuggingWarningEventArgs(const FText & InWarning,const TSharedPtr<SWidget> & InOptionalContextWidget)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565751)

<a id="sym-1568897"></a>

## FSlateDebuggingWarningEventArgs::ToText

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 210 · prototype

```
FText FSlateDebuggingWarningEventArgs::ToText() const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565752)

<a id="sym-1568898"></a>

## FSlateDebuggingMouseCaptureEventArgs::FSlateDebuggingMouseCaptureEventArgs

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 216 · prototype

```
FSlateDebuggingMouseCaptureEventArgs::FSlateDebuggingMouseCaptureEventArgs(bool InCaptured,uint32 InUserIndex,uint32 InPointerIndex,const TSharedPtr<const SWidget> & InCapturingWidget)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565753)

<a id="sym-1568899"></a>

## FSlateDebuggingMouseCaptureEventArgs::ToText

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 228 · prototype

```
FText FSlateDebuggingMouseCaptureEventArgs::ToText() const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565754)

<a id="sym-1568900"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 239 · prototype

```
ENUM_CLASS_FLAGS(ESlateDebuggingInvalidateRootReason)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1568901"></a>

## LexTryParseString

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 242 · prototype

```
bool LexTryParseString(ESlateDebuggingInvalidateRootReason & OutMode,const TCHAR * InBuffer)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565758)

<a id="sym-1568902"></a>

## LexFromString

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 243 · prototype

```
void LexFromString(ESlateDebuggingInvalidateRootReason & OutMode,const TCHAR * InBuffer)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565760)

<a id="sym-1568903"></a>

## FSlateDebuggingInvalidateArgs::FSlateDebuggingInvalidateArgs

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 247 · prototype

```
FSlateDebuggingInvalidateArgs::FSlateDebuggingInvalidateArgs(const SWidget * WidgetInvalidated,const SWidget * WidgetInvalidateInvestigator,EInvalidateWidgetReason InvalidateReason)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565761)

<a id="sym-1568904"></a>

## FSlateDebuggingInvalidateArgs::FSlateDebuggingInvalidateArgs

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 252 · prototype

```
FSlateDebuggingInvalidateArgs::FSlateDebuggingInvalidateArgs(const SWidget * WidgetInvalidated,const SWidget * WidgetInvalidateInvestigator,ESlateDebuggingInvalidateRootReason InvalidateReason)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565762)

<a id="sym-1568905"></a>

## FSlateDebuggingWidgetUpdatedEventArgs::FSlateDebuggingWidgetUpdatedEventArgs

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 266 · prototype

```
FSlateDebuggingWidgetUpdatedEventArgs::FSlateDebuggingWidgetUpdatedEventArgs(const SWidget * Widget,EWidgetUpdateFlags UpdateFlags,bool bFromPaint)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565763)

<a id="sym-1568906"></a>

## FSlateDebuggingWidgetUpdatedEventArgs::ToText

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 278 · prototype

```
FText FSlateDebuggingWidgetUpdatedEventArgs::ToText() const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565765)

<a id="sym-1568907"></a>

## FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 288 · prototype

```
FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam(FBeginWindow,const FSlateWindowElementList &)
```

Явное объявление · строки 288–288

```
Объявляет многоадресный делегат. Аргументы объявления — (FBeginWindow,const FSlateWindowElementList &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1568908"></a>

## FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 292 · prototype

```
FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam(FEndWindow,const FSlateWindowElementList &)
```

Явное объявление · строки 292–292

```
Объявляет многоадресный делегат. Аргументы объявления — (FEndWindow,const FSlateWindowElementList &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1568909"></a>

## FSlateDebugging::DECLARE_MULTICAST_DELEGATE_SixParams

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 296 · prototype

```
FSlateDebugging::DECLARE_MULTICAST_DELEGATE_SixParams(FBeginWidgetPaint,const SWidget *,const FPaintArgs &,const FGeometry &,const FSlateRect &,const FSlateWindowElementList &,int32)
```

Явное объявление · строки 296–296

```
Объявляет многоадресный делегат. Аргументы объявления — (FBeginWidgetPaint,const SWidget *,const FPaintArgs &,const FGeometry &,const FSlateRect &,const FSlateWindowElementList &,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:94  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type, Param6Type))
```

<a id="sym-1568910"></a>

## FSlateDebugging::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 300 · prototype

```
FSlateDebugging::DECLARE_MULTICAST_DELEGATE_ThreeParams(FEndWidgetPaint,const SWidget *,const FSlateWindowElementList &,int32)
```

Явное объявление · строки 300–300

```
Объявляет многоадресный делегат. Аргументы объявления — (FEndWidgetPaint,const SWidget *,const FSlateWindowElementList &,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1568911"></a>

## FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 304 · prototype

```
FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam(FBeginWidgetPrepass,const SWidget *)
```

Явное объявление · строки 304–304

```
Объявляет многоадресный делегат. Аргументы объявления — (FBeginWidgetPrepass,const SWidget *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1568912"></a>

## FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 308 · prototype

```
FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam(FEndWidgetPrepass,const SWidget *)
```

Явное объявление · строки 308–308

```
Объявляет многоадресный делегат. Аргументы объявления — (FEndWidgetPrepass,const SWidget *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1568913"></a>

## FSlateDebugging::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 312 · prototype

```
FSlateDebugging::DECLARE_MULTICAST_DELEGATE_FourParams(FPaintDebugElements,const FPaintArgs &,const FGeometry &,FSlateWindowElementList &,int32 &)
```

Явное объявление · строки 312–312

```
Объявляет многоадресный делегат. Аргументы объявления — (FPaintDebugElements,const FPaintArgs &,const FGeometry &,FSlateWindowElementList &,int32 &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1568914"></a>

## FSlateDebugging::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 320 · prototype

```
FSlateDebugging::DECLARE_MULTICAST_DELEGATE_TwoParams(FDrawElement,const FSlateWindowElementList &,int32)
```

Явное объявление · строки 320–320

```
Объявляет многоадресный делегат. Аргументы объявления — (FDrawElement,const FSlateWindowElementList &,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1568915"></a>

## FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 329 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam(FDrawElementType,const FSlateDebuggingElementTypeAddedEventArgs &)
```

Явное объявление · строки 329–329

```
Объявляет многоадресный делегат. Аргументы объявления — (FDrawElementType,const FSlateDebuggingElementTypeAddedEventArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1568916"></a>

## FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 334 · prototype

```
FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam(FWidgetWarningEvent,const FSlateDebuggingWarningEventArgs &)
```

Явное объявление · строки 334–334

```
Объявляет многоадресный делегат. Аргументы объявления — (FWidgetWarningEvent,const FSlateDebuggingWarningEventArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1568917"></a>

## FSlateDebugging::BroadcastWarning

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 336 · prototype

```
void FSlateDebugging::BroadcastWarning(const FText & WarningText,const TSharedPtr<SWidget> & OptionalContextWidget)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565767)

<a id="sym-1568918"></a>

## FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 340 · prototype

```
FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam(FWidgetInputEvent,const FSlateDebuggingInputEventArgs &)
```

Явное объявление · строки 340–340

```
Объявляет многоадресный делегат. Аргументы объявления — (FWidgetInputEvent,const FSlateDebuggingInputEventArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1568919"></a>

## FSlateDebugging::BroadcastInputEvent

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 343 · prototype

```
void FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent InputEventType,const FInputEvent * InInputEvent,const FReply & InReply)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565768)

<a id="sym-1568920"></a>

## FSlateDebugging::BroadcastInputEvent

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 344 · prototype

```
void FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent InputEventType,const FInputEvent * InInputEvent,const TSharedPtr<SWidget> & HandlerWidget)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565769)

<a id="sym-1568921"></a>

## FSlateDebugging::BroadcastInputEvent

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 345 · prototype

```
void FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent InputEventType,const FInputEvent * InInputEvent,const FReply & InReply,const TSharedPtr<SWidget> & HandlerWidget)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565770)

<a id="sym-1568922"></a>

## FSlateDebugging::BroadcastInputEvent

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 346 · prototype

```
void FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent InputEventType,const FInputEvent * InInputEvent,const FReply & InReply,const TSharedPtr<SWidget> & HandlerWidget,const FString & AdditionalContent)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565771)

<a id="sym-1568923"></a>

## FSlateDebugging::BroadcastInputEvent

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 347 · prototype

```
void FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent InputEventType,const FInputEvent * InInputEvent,const FReply & InReply,const TSharedPtr<SWidget> & HandlerWidget,const FName & AdditionalContent)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565772)

<a id="sym-1568924"></a>

## FSlateDebugging::BroadcastInputEvent

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 348 · prototype

```
void FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent InputEventType,const FInputEvent * InInputEvent,const FReply & InReply,const TSharedPtr<SWidget> & HandlerWidget,const TCHAR AdditionalContent)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565773)

<a id="sym-1568925"></a>

## FSlateDebugging::BroadcastNoReplyInputEvent

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 349 · prototype

```
void FSlateDebugging::BroadcastNoReplyInputEvent(ESlateDebuggingInputEvent InputEventType,const FInputEvent * InInputEvent,const TSharedPtr<SWidget> & HandlerWidget)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565774)

<a id="sym-1568926"></a>

## FSlateDebugging::FScopeProcessInputEvent::FScopeProcessInputEvent

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 356 · prototype

```
FSlateDebugging::FScopeProcessInputEvent::FScopeProcessInputEvent(ESlateDebuggingInputEvent InputEvent,const FInputEvent & Event)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565776)

<a id="sym-1568927"></a>

## FSlateDebugging::FScopeProcessInputEvent::~FScopeProcessInputEvent

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 357 · prototype

```
FSlateDebugging::FScopeProcessInputEvent::~FScopeProcessInputEvent()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565777)

<a id="sym-1568928"></a>

## FSlateDebugging::FScopeRouteInputEvent::FScopeRouteInputEvent

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 364 · prototype

```
FSlateDebugging::FScopeRouteInputEvent::FScopeRouteInputEvent(ESlateDebuggingInputEvent InputEvent,const FName & RoutingType)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565778)

<a id="sym-1568929"></a>

## FSlateDebugging::FScopeRouteInputEvent::~FScopeRouteInputEvent

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 365 · prototype

```
FSlateDebugging::FScopeRouteInputEvent::~FScopeRouteInputEvent()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565779)

<a id="sym-1568930"></a>

## FSlateDebugging::BroadcastPreProcessInputEvent

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 369 · prototype

```
void FSlateDebugging::BroadcastPreProcessInputEvent(ESlateDebuggingInputEvent InputEventType,const TCHAR * InputPrecessorName,bool bHandled)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565775)

<a id="sym-1568931"></a>

## FSlateDebugging::IWidgetInputRoutingEvent::OnProcessInput

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 374 · prototype

```
void FSlateDebugging::IWidgetInputRoutingEvent::OnProcessInput(ESlateDebuggingInputEvent InputEventType,const FInputEvent & Event)
```

Явное объявление · строки 374–374

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568932"></a>

## FSlateDebugging::IWidgetInputRoutingEvent::OnPreProcessInput

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 375 · prototype

```
void FSlateDebugging::IWidgetInputRoutingEvent::OnPreProcessInput(ESlateDebuggingInputEvent InputEventType,const TCHAR * InputPrecessorName,bool bHandled)
```

Явное объявление · строки 375–375

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568933"></a>

## FSlateDebugging::IWidgetInputRoutingEvent::OnRouteInput

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 376 · prototype

```
void FSlateDebugging::IWidgetInputRoutingEvent::OnRouteInput(ESlateDebuggingInputEvent InputEventType,const FName & RoutedType)
```

Явное объявление · строки 376–376

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568934"></a>

## FSlateDebugging::IWidgetInputRoutingEvent::OnInputEvent

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 377 · prototype

```
void FSlateDebugging::IWidgetInputRoutingEvent::OnInputEvent(ESlateDebuggingInputEvent InputEventType,const FReply & InReply,const TSharedPtr<SWidget> & HandlerWidget)
```

Явное объявление · строки 377–377

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568935"></a>

## FSlateDebugging::IWidgetInputRoutingEvent::OnInputRouted

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 378 · prototype

```
void FSlateDebugging::IWidgetInputRoutingEvent::OnInputRouted(ESlateDebuggingInputEvent InputEventType)
```

Явное объявление · строки 378–378

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568936"></a>

## FSlateDebugging::IWidgetInputRoutingEvent::OnInputProcessed

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 379 · prototype

```
void FSlateDebugging::IWidgetInputRoutingEvent::OnInputProcessed(ESlateDebuggingInputEvent InputEventType)
```

Явное объявление · строки 379–379

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568937"></a>

## FSlateDebugging::RegisterWidgetInputRoutingEvent

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 382 · prototype

```
void FSlateDebugging::RegisterWidgetInputRoutingEvent(IWidgetInputRoutingEvent * Event)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565780)

<a id="sym-1568938"></a>

## FSlateDebugging::UnregisterWidgetInputRoutingEvent

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 383 · prototype

```
void FSlateDebugging::UnregisterWidgetInputRoutingEvent(IWidgetInputRoutingEvent * Event)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565781)

<a id="sym-1568939"></a>

## FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 387 · prototype

```
FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam(FWidgetFocusEvent,const FSlateDebuggingFocusEventArgs &)
```

Явное объявление · строки 387–387

```
Объявляет многоадресный делегат. Аргументы объявления — (FWidgetFocusEvent,const FSlateDebuggingFocusEventArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1568940"></a>

## FSlateDebugging::BroadcastFocusChanging

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 390 · prototype

```
void FSlateDebugging::BroadcastFocusChanging(const FFocusEvent & InFocusEvent,const FWeakWidgetPath & InOldFocusedWidgetPath,const TSharedPtr<SWidget> & InOldFocusedWidget,const FWidgetPath & InNewFocusedWidgetPath,const TSharedPtr<SWidget> & InNewFocusedWidget)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565782)

<a id="sym-1568941"></a>

## FSlateDebugging::BroadcastFocusLost

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 391 · prototype

```
void FSlateDebugging::BroadcastFocusLost(const FFocusEvent & InFocusEvent,const FWeakWidgetPath & InOldFocusedWidgetPath,const TSharedPtr<SWidget> & InOldFocusedWidget,const FWidgetPath & InNewFocusedWidgetPath,const TSharedPtr<SWidget> & InNewFocusedWidget)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565783)

<a id="sym-1568942"></a>

## FSlateDebugging::BroadcastFocusReceived

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 392 · prototype

```
void FSlateDebugging::BroadcastFocusReceived(const FFocusEvent & InFocusEvent,const FWeakWidgetPath & InOldFocusedWidgetPath,const TSharedPtr<SWidget> & InOldFocusedWidget,const FWidgetPath & InNewFocusedWidgetPath,const TSharedPtr<SWidget> & InNewFocusedWidget)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565784)

<a id="sym-1568943"></a>

## FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 396 · prototype

```
FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam(FWidgetAttemptNavigationEvent,const FSlateDebuggingNavigationEventArgs &)
```

Явное объявление · строки 396–396

```
Объявляет многоадресный делегат. Аргументы объявления — (FWidgetAttemptNavigationEvent,const FSlateDebuggingNavigationEventArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1568944"></a>

## FSlateDebugging::BroadcastAttemptNavigation

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 399 · prototype

```
void FSlateDebugging::BroadcastAttemptNavigation(const FNavigationEvent & InNavigationEvent,const FNavigationReply & InNavigationReply,const FWidgetPath & InNavigationSource,const TSharedPtr<SWidget> & InDestinationWidget,ESlateDebuggingNavigationMethod InNavigationMethod)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565785)

<a id="sym-1568945"></a>

## FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 402 · prototype

```
FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam(FWidgetExecuteNavigationEvent,const FSlateDebuggingExecuteNavigationEventArgs &)
```

Явное объявление · строки 402–402

```
Объявляет многоадресный делегат. Аргументы объявления — (FWidgetExecuteNavigationEvent,const FSlateDebuggingExecuteNavigationEventArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1568946"></a>

## FSlateDebugging::BroadcastExecuteNavigation

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 405 · prototype

```
void FSlateDebugging::BroadcastExecuteNavigation()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565786)

<a id="sym-1568947"></a>

## FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 409 · prototype

```
FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam(FWidgetMouseCaptureEvent,const FSlateDebuggingMouseCaptureEventArgs &)
```

Явное объявление · строки 409–409

```
Объявляет многоадресный делегат. Аргументы объявления — (FWidgetMouseCaptureEvent,const FSlateDebuggingMouseCaptureEventArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1568948"></a>

## FSlateDebugging::BroadcastMouseCapture

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 412 · prototype

```
void FSlateDebugging::BroadcastMouseCapture(uint32 UserIndex,uint32 PointerIndex,TSharedPtr<const SWidget> InCapturingWidget)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565787)

<a id="sym-1568949"></a>

## FSlateDebugging::BroadcastMouseCaptureLost

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 413 · prototype

```
void FSlateDebugging::BroadcastMouseCaptureLost(uint32 UserIndex,uint32 PointerIndex,TSharedPtr<const SWidget> InWidgetLostCapture)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565788)

<a id="sym-1568950"></a>

## FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 416 · prototype

```
FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam(FWidgetCursorQuery,const FSlateDebuggingCursorQueryEventArgs &)
```

Явное объявление · строки 416–416

```
Объявляет многоадресный делегат. Аргументы объявления — (FWidgetCursorQuery,const FSlateDebuggingCursorQueryEventArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1568951"></a>

## FSlateDebugging::BroadcastCursorQuery

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 419 · prototype

```
void FSlateDebugging::BroadcastCursorQuery(TSharedPtr<const SWidget> InWidgetOverridingCursor,const FCursorReply & InReply)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565789)

<a id="sym-1568952"></a>

## FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 422 · prototype

```
FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam(FWidgetInvalidate,const FSlateDebuggingInvalidateArgs &)
```

Явное объявление · строки 422–422

```
Объявляет многоадресный делегат. Аргументы объявления — (FWidgetInvalidate,const FSlateDebuggingInvalidateArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1568953"></a>

## FSlateDebugging::BroadcastWidgetInvalidate

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 425 · prototype

```
void FSlateDebugging::BroadcastWidgetInvalidate(const SWidget * WidgetInvalidated,const SWidget * WidgetInvalidateInvestigator,EInvalidateWidgetReason InvalidateReason)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565790)

<a id="sym-1568954"></a>

## FSlateDebugging::BroadcastInvalidationRootInvalidate

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 426 · prototype

```
void FSlateDebugging::BroadcastInvalidationRootInvalidate(const SWidget * WidgetInvalidated,const SWidget * WidgetInvalidateInvestigator,ESlateDebuggingInvalidateRootReason InvalidateReason)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565791)

<a id="sym-1568955"></a>

## FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 429 · prototype

```
FSlateDebugging::DECLARE_MULTICAST_DELEGATE_OneParam(FWidgetUpdatedEvent,const FSlateDebuggingWidgetUpdatedEventArgs &)
```

Явное объявление · строки 429–429

```
Объявляет многоадресный делегат. Аргументы объявления — (FWidgetUpdatedEvent,const FSlateDebuggingWidgetUpdatedEventArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1568956"></a>

## FSlateDebugging::BroadcastWidgetUpdated

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 432 · prototype

```
void FSlateDebugging::BroadcastWidgetUpdated(const SWidget * Invalidated,EWidgetUpdateFlags UpdateFlags)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565792)

<a id="sym-1568957"></a>

## FSlateDebugging::BroadcastWidgetUpdatedByPaint

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 433 · prototype

```
void FSlateDebugging::BroadcastWidgetUpdatedByPaint(const SWidget * Invalidated,EWidgetUpdateFlags UpdateFlags)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565793)

<a id="sym-1568958"></a>

## FSlateDebugging::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 437 · prototype

```
FSlateDebugging::DECLARE_MULTICAST_DELEGATE_TwoParams(FUICommandRun,const FName &,const FText &)
```

Явное объявление · строки 437–437

```
Объявляет многоадресный делегат. Аргументы объявления — (FUICommandRun,const FName &,const FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1568959"></a>

## FSlateDebugging::GetAllWidgets

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 440 · prototype

```
const TArray<const SWidget * > & FSlateDebugging::GetAllWidgets()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565794)

<a id="sym-1568960"></a>

## FSlateDebugging::ExportWidgetList

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 441 · prototype

```
void FSlateDebugging::ExportWidgetList(FStringView Filename)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565795)

<a id="sym-1568961"></a>

## FSlateDebugging::IncrementInvalidationPanelCount

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 444 · prototype

```
void FSlateDebugging::IncrementInvalidationPanelCount(bool bCanCache,bool bCanUseDynamic,bool bSupportsInvalidation)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565796)

<a id="sym-1568962"></a>

## FSlateDebugging::ResetInvalidationPanelCount

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 445 · prototype

```
void FSlateDebugging::ResetInvalidationPanelCount()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565797)

<a id="sym-1568963"></a>

## FSlateDebugging::GetNoInvalidationPanels

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 446 · function

```
uint32 FSlateDebugging::GetNoInvalidationPanels()
```

AST · строки 446–446

```
446 Возвращает NoInvalidationPanels
```

<a id="sym-1568964"></a>

## FSlateDebugging::GetNoDynamicInvalidationPanels

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 447 · function

```
uint32 FSlateDebugging::GetNoDynamicInvalidationPanels()
```

AST · строки 447–447

```
447 Возвращает NoDynamicInvalidationPanels
```

<a id="sym-1568965"></a>

## FSlateDebugging::GetNoDynamicInvalidationPanelsSupportingInvalidation

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 448 · function

```
uint32 FSlateDebugging::GetNoDynamicInvalidationPanelsSupportingInvalidation()
```

AST · строки 448–448

```
448 Возвращает NoDynamicInvalidationPanelsSupportingInvalidation
```

<a id="sym-1568966"></a>

## FSlateDebugging::FSlateDebugging

Source/Runtime/SlateCore/Public/Debugging/SlateDebugging.h, строка 453 · prototype

```
FSlateDebugging::FSlateDebugging()
```

Явное объявление · строки 453–453

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1568967"></a>

## FSlateInvalidationContext::FSlateInvalidationContext

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 30 · function

```
FSlateInvalidationContext::FSlateInvalidationContext(FSlateWindowElementList & InWindowElementList,const FWidgetStyle & InWidgetStyle)
```

AST · строки 30–40

```
31 Инициализирует — : ViewOffset(0.0f, 0.0f) , PaintArgs(nullptr) , WidgetStyle(InWidgetStyle) , WindowElementList(&InWindowElementList) , LayoutScaleMultiplier(1.0f) , IncomingLayerId(0) , bParentEnabled(true) , bAllowFastPathUpdate(false)
39 Пустое тело функции.
```

<a id="sym-1568968"></a>

## FSlateInvalidationResult::FSlateInvalidationResult

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 62 · function

```
FSlateInvalidationResult::FSlateInvalidationResult()
```

AST · строки 62–66

```
63 Инициализирует — : ViewOffset(0.0f, 0.0f) , MaxLayerIdPainted(0) , bRepaintedWidgets(false)
66 Пустое тело функции.
```

<a id="sym-1568969"></a>

## FSlateInvalidationRoot::FSlateInvalidationRoot

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 83 · prototype

```
FSlateInvalidationRoot::FSlateInvalidationRoot()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565840)

<a id="sym-1568970"></a>

## FSlateInvalidationRoot::~FSlateInvalidationRoot

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 84 · prototype

```
FSlateInvalidationRoot::~FSlateInvalidationRoot()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565841)

<a id="sym-1568971"></a>

## FSlateInvalidationRoot::AddReferencedObjects

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 87 · prototype

```
void FSlateInvalidationRoot::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565842)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-1568972"></a>

## FSlateInvalidationRoot::GetReferencerName

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 88 · prototype

```
FString FSlateInvalidationRoot::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565843)

<a id="sym-1568973"></a>

## FSlateInvalidationRoot::InvalidateRootChildOrder

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 92 · prototype

```
void FSlateInvalidationRoot::InvalidateRootChildOrder(const SWidget * Investigator=nullptr)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565844)

Комментарий исходника

```
Rebuild the list and request a SlowPath.
```

<a id="sym-1568974"></a>

## FSlateInvalidationRoot::InvalidateRootLayout

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 94 · prototype

```
void FSlateInvalidationRoot::InvalidateRootLayout(const SWidget * Investigator=nullptr)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565845)

Комментарий исходника

```
Invalidate the layout, forcing the parent of the InvalidationRoot to be repainted.
```

<a id="sym-1568975"></a>

## FSlateInvalidationRoot::InvalidateScreenPosition

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 99 · prototype

```
void FSlateInvalidationRoot::InvalidateScreenPosition(const SWidget * Investigator=nullptr)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565847)

Комментарий исходника

```
Update the screen position of the SWidget owning the InvalidationRoot.
This is faster then doing a SlowPath when only the DesktopGeometry changed.
```

<a id="sym-1568976"></a>

## FSlateInvalidationRoot::NeedsSlowPath

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 102 · function

```
bool FSlateInvalidationRoot::NeedsSlowPath() const
```

AST · строки 102–102

```
102 Возвращает bNeedsSlowPath
```

<a id="sym-1568977"></a>

## FSlateInvalidationRoot::GetHittestGrid

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 105 · function

```
FHittestGrid * FSlateInvalidationRoot::GetHittestGrid() const
```

AST · строки 105–105

```
105 Возвращает RootHittestGrid
```

<a id="sym-1568978"></a>

## FSlateInvalidationRoot::GetCachedElements

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 107 · function

```
FSlateCachedElementData & FSlateInvalidationRoot::GetCachedElements()
```

Границы Ctags · строки 107–107

```
107 Возвращает *CachedElementData
```

<a id="sym-1568979"></a>

## FSlateInvalidationRoot::GetCachedElements

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 109 · function

```
const FSlateCachedElementData & FSlateInvalidationRoot::GetCachedElements() const
```

Границы Ctags · строки 109–109

```
109 Возвращает *CachedElementData
```

<a id="sym-1568980"></a>

## FSlateInvalidationRoot::GetInvalidationRootWidget

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 111 · function

```
const SWidget * FSlateInvalidationRoot::GetInvalidationRootWidget() const
```

AST · строки 111–111

```
111 Возвращает InvalidationRootWidget
```

<a id="sym-1568981"></a>

## FSlateInvalidationRoot::GetInvalidationRootHandle

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 113 · function

```
FSlateInvalidationRootHandle FSlateInvalidationRoot::GetInvalidationRootHandle() const
```

AST · строки 113–113

```
113 Возвращает InvalidationRootHandle
```

<a id="sym-1568982"></a>

## FSlateInvalidationRoot::GetFastPathWidgetList

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 115 · function

```
const FSlateInvalidationWidgetList & FSlateInvalidationRoot::GetFastPathWidgetList() const
```

Границы Ctags · строки 115–115

```
115 Возвращает *FastWidgetPathList
```

<a id="sym-1568983"></a>

## FSlateInvalidationRoot::GetFastPathWidgetListRoot

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 117 · prototype

```
const TSharedPtr<SWidget> FSlateInvalidationRoot::GetFastPathWidgetListRoot() const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565848)

Комментарий исходника

```
@return the widget that is the root of the InvalidationRoot.
```

<a id="sym-1568984"></a>

## FSlateInvalidationRoot::PaintInvalidationRoot

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 120 · prototype

```
FSlateInvalidationResult FSlateInvalidationRoot::PaintInvalidationRoot(const FSlateInvalidationContext & Context)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565849)

Комментарий исходника

```
@return the cached draw elements for this window and its widget hierarchy
```

<a id="sym-1568985"></a>

## FSlateInvalidationRoot::IsProcessingAttributeUpdate

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 123 · function

```
bool FSlateInvalidationRoot::IsProcessingAttributeUpdate() const
```

AST · строки 123–123

```
123 Возвращает bProcessingAttributeUpdate
```

<a id="sym-1568986"></a>

## FSlateInvalidationRoot::OnWidgetDestroyed

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 125 · prototype

```
void FSlateInvalidationRoot::OnWidgetDestroyed(const SWidget * Widget)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565850)

<a id="sym-1568987"></a>

## FSlateInvalidationRoot::Advanced_ResetInvalidation

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 127 · prototype

```
void FSlateInvalidationRoot::Advanced_ResetInvalidation(bool bClearResourcesImmediately)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565883)

<a id="sym-1568988"></a>

## FSlateInvalidationRoot::CanCacheThisFrame

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 133 · function

```
bool FSlateInvalidationRoot::CanCacheThisFrame() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 133–133

```
133 Возвращает true
```

<a id="sym-1568989"></a>

## FSlateInvalidationRoot::GetLastPaintType

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 137 · function

```
ESlateInvalidationPaintType FSlateInvalidationRoot::GetLastPaintType() const
```

AST · строки 137–137

```
137 Возвращает LastPaintType
```

<a id="sym-1568990"></a>

## FSlateInvalidationRoot::SetLastPaintType

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 138 · function

```
void FSlateInvalidationRoot::SetLastPaintType(ESlateInvalidationPaintType Value)
```

Выполняет присваивание LastPaintType из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–138

```
138 Записывает в LastPaintType значение Value
```

<a id="sym-1568991"></a>

## FSlateInvalidationRoot::GetPerformanceStat

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 149 · function

```
FPerformanceStat FSlateInvalidationRoot::GetPerformanceStat() const
```

AST · строки 149–149

```
149 Возвращает PerformanceStat
```

<a id="sym-1568992"></a>

## FSlateInvalidationRoot::GetRootWidget

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 154 · prototype

```
TSharedRef<SWidget> FSlateInvalidationRoot::GetRootWidget()
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568993"></a>

## FSlateInvalidationRoot::PaintSlowPath

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 155 · prototype

```
int32 FSlateInvalidationRoot::PaintSlowPath(const FSlateInvalidationContext & Context)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1568994"></a>

## FSlateInvalidationRoot::SetInvalidationRootWidget

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 157 · function

```
void FSlateInvalidationRoot::SetInvalidationRootWidget(SWidget & InInvalidationRootWidget)
```

AST · строки 157–157

```
157 Записывает в InvalidationRootWidget значение &InInvalidationRootWidget
```

<a id="sym-1568995"></a>

## FSlateInvalidationRoot::SetInvalidationRootHittestGrid

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 158 · function

```
void FSlateInvalidationRoot::SetInvalidationRootHittestGrid(FHittestGrid & InHittestGrid)
```

AST · строки 158–158

```
158 Записывает в RootHittestGrid значение &InHittestGrid
```

<a id="sym-1568996"></a>

## FSlateInvalidationRoot::GetCachedMaxLayerId

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 159 · function

```
int32 FSlateInvalidationRoot::GetCachedMaxLayerId() const
```

AST · строки 159–159

```
159 Возвращает CachedMaxLayerId
```

<a id="sym-1568997"></a>

## FSlateInvalidationRoot::ProcessInvalidation

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 161 · prototype

```
bool FSlateInvalidationRoot::ProcessInvalidation()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565878)

<a id="sym-1568998"></a>

## FSlateInvalidationRoot::ClearAllFastPathData

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 163 · prototype

```
void FSlateInvalidationRoot::ClearAllFastPathData(bool bClearResourcesImmediately)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565879)

<a id="sym-1568999"></a>

## FSlateInvalidationRoot::OnRootInvalidated

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 165 · function

```
void FSlateInvalidationRoot::OnRootInvalidated()
```

AST · строки 165–165

```
165 Пустое тело функции.
```

<a id="sym-1569000"></a>

## FSlateInvalidationRoot::SetNeedsSlowPath

Source/Runtime/SlateCore/Public/FastUpdate/SlateInvalidationRoot.h, строка 167 · prototype

```
void FSlateInvalidationRoot::SetNeedsSlowPath(bool InNeedsSlowPath)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565881)

