# Записи 1472001–1473000

[По модулям](README.md) · [Предыдущий том](symbols-1472.md) · [Следующий том](symbols-1474.md)

<a id="sym-1472001"></a>

## UE::MovieScene::FAddConditional::Apply

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 487 · function

```
void UE::MovieScene::FAddConditional::Apply(FEntityAllocation * Allocation,int32 ComponentOffset)
```

AST · строки 487–489

```
488 Пустое тело функции.
```

<a id="sym-1472002"></a>

## UE::MovieScene::TAdd::TAdd

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 499 · function

```
UE::MovieScene::TAdd::TAdd(TComponentTypeID<T> InComponentTypeID,PayloadType && InPayload)
```

AST · строки 499–502

```
500 Инициализирует — : FAdd(InComponentTypeID) , Payload(Forward<PayloadType>(InPayload))
502 Пустое тело функции.
```

<a id="sym-1472003"></a>

## UE::MovieScene::TAdd::Apply

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 504 · function

```
void UE::MovieScene::TAdd::Apply(FEntityAllocation * Allocation,int32 ComponentOffset)
```

AST · строки 504–514

```
506 Объявляет — const FComponentHeader& Header = Allocation->GetComponentHeaderChecked(ComponentTypeID);
507 Вызывает check(!Header.IsTag())
509 Объявляет — FScopedHeaderWriteLock WriteLock(&Header, Allocation->GetCurrentLockMode(), FEntityAllocationWriteContext::NewAllocation());
511 Объявляет — T* ComponentPtr = static_cast<T*>(Header.GetValuePtr(ComponentOffset));
512 Записывает в *ComponentPtr значение MoveTemp(Payload.GetValue())
513 Вызывает Payload.Reset()
```

<a id="sym-1472004"></a>

## UE::MovieScene::TAddConditional::TAddConditional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 524 · function

```
UE::MovieScene::TAddConditional::TAddConditional(TComponentTypeID<T> ComponentTypeID,PayloadType && InPayload,bool bInCondition)
```

AST · строки 524–527

```
525 Инициализирует — : FAddConditional(ComponentTypeID, bInCondition) , Payload(Forward<PayloadType>(InPayload))
527 Пустое тело функции.
```

<a id="sym-1472005"></a>

## UE::MovieScene::TAddConditional::Apply

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 529 · function

```
void UE::MovieScene::TAddConditional::Apply(FEntityAllocation * Allocation,int32 ComponentOffset)
```

AST · строки 529–542

```
531 Если (bCondition)
533   Объявляет — const FComponentHeader& Header = Allocation->GetComponentHeaderChecked(ComponentTypeID);
534   Вызывает check(!Header.IsTag())
536   Объявляет — FScopedHeaderWriteLock WriteLock(&Header, Allocation->GetCurrentLockMode(), FEntityAllocationWriteContext::NewAllocation());
538   Объявляет — T* ComponentPtr = static_cast<T*>(Header.GetValuePtr(ComponentOffset));
539   Записывает в *ComponentPtr значение MoveTemp(Payload.GetValue())
540   Вызывает Payload.Reset()
```

<a id="sym-1472006"></a>

## UE::MovieScene::FTypelessMutation::MutateType

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 545 · function

```
FComponentMask UE::MovieScene::FTypelessMutation::MutateType(const FComponentMask & Current) const
```

AST · строки 545–566

```
547 Объявляет — FComponentMask NewMask;
548 Если (!bRemoveAll)
550   Записывает в NewMask значение Current
553 Если (RemoveMask.Num())
555   Объявляет — FComponentMask MaskOut = RemoveMask;
556   Вызывает MaskOut.BitwiseNOT()
558   Вызывает NewMask.CombineWithBitwiseAND(MaskOut, EBitwiseOperatorFlags::MaintainSize | EBitwiseOperatorFlags::OneFillMissingBits)
561 Если (AddMask.Num())
563   Вызывает NewMask.CombineWithBitwiseOR(AddMask, EBitwiseOperatorFlags::MaxSize)
565 Возвращает NewMask
```

<a id="sym-1472007"></a>

## UE::MovieScene::TEntityBuilderImpl::AddDefaulted

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 568 · function

```
TEntityBuilder<FAdd> UE::MovieScene::TEntityBuilderImpl::AddDefaulted(FComponentTypeID ComponentType)
```

AST · строки 568–571

```
570 Возвращает TEntityBuilder< FAdd >( FAdd(ComponentType), false )
```

<a id="sym-1472008"></a>

## UE::MovieScene::TEntityBuilderImpl::AddMany

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 573 · function

```
TEntityBuilder<FAddMany> UE::MovieScene::TEntityBuilderImpl::AddMany(const FComponentMask & InComponentsToAdd)
```

AST · строки 573–576

```
575 Возвращает TEntityBuilder< FAddMany >( FAddMany(InComponentsToAdd), false )
```

<a id="sym-1472009"></a>

## UE::MovieScene::TEntityBuilderImpl::AddTag

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 578 · function

```
TEntityBuilder<FAdd> UE::MovieScene::TEntityBuilderImpl::AddTag(FComponentTypeID TagType)
```

AST · строки 578–581

```
580 Возвращает TEntityBuilder< FAdd >( FAdd(TagType), false )
```

<a id="sym-1472010"></a>

## UE::MovieScene::TEntityBuilderImpl::AddDefaultedConditional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 583 · function

```
TEntityBuilder<FAddConditional> UE::MovieScene::TEntityBuilderImpl::AddDefaultedConditional(FComponentTypeID TagType,bool bCondition)
```

AST · строки 583–586

```
585 Возвращает TEntityBuilder< FAddConditional >( FAddConditional(TagType, bCondition), false )
```

<a id="sym-1472011"></a>

## UE::MovieScene::TEntityBuilderImpl::AddTagConditional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 588 · function

```
TEntityBuilder<FAddConditional> UE::MovieScene::TEntityBuilderImpl::AddTagConditional(FComponentTypeID TagType,bool bCondition)
```

AST · строки 588–591

```
590 Возвращает TEntityBuilder< FAddConditional >( FAddConditional(TagType, bCondition), false )
```

<a id="sym-1472012"></a>

## UE::MovieScene::TEntityBuilderImpl::Add

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 594 · function

```
TEntityBuilder<TAdd<U>> UE::MovieScene::TEntityBuilderImpl::Add(TComponentTypeID<U> ComponentType,PayloadType && InPayload)
```

AST · строки 594–597

```
596 Возвращает TEntityBuilder< TAdd<U> >( TAdd<U>(ComponentType, Forward<PayloadType>(InPayload)), false )
```

<a id="sym-1472013"></a>

## UE::MovieScene::TEntityBuilderImpl::AddConditional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 600 · function

```
TEntityBuilder<TAddConditional<U>> UE::MovieScene::TEntityBuilderImpl::AddConditional(TComponentTypeID<U> ComponentType,PayloadType && InPayload,bool bCondition)
```

AST · строки 600–603

```
602 Возвращает TEntityBuilder< TAddConditional<U> >( TAddConditional<U>(ComponentType, Forward<PayloadType>(InPayload), bCondition), false )
```

<a id="sym-1472014"></a>

## UE::MovieScene::TEntityBuilderImpl::Append

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 606 · function

```
TEntityBuilder<U> UE::MovieScene::TEntityBuilderImpl::Append(U && InOther)
```

AST · строки 606–609

```
608 Возвращает TEntityBuilder< U >( MoveTemp(InOther), false )
```

<a id="sym-1472015"></a>

## UE::MovieScene::TEntityBuilderImpl::AddDefaulted

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 614 · function

```
TEntityBuilder<T...,FAdd> UE::MovieScene::TEntityBuilderImpl::AddDefaulted(FComponentTypeID ComponentType)
```

AST · строки 614–617

```
616 Возвращает TEntityBuilder<T..., FAdd >(MoveTemp(Payload.template Get<Indices>())..., FAdd(ComponentType), bAddMutualComponents )
```

<a id="sym-1472016"></a>

## UE::MovieScene::TEntityBuilderImpl::AddMany

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 620 · function

```
TEntityBuilder<T...,FAddMany> UE::MovieScene::TEntityBuilderImpl::AddMany(const FComponentMask & InComponentsToAdd)
```

AST · строки 620–623

```
622 Возвращает TEntityBuilder<T..., FAddMany >( FAddMany(InComponentsToAdd), bAddMutualComponents )
```

<a id="sym-1472017"></a>

## UE::MovieScene::TEntityBuilderImpl::AddTag

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 626 · function

```
TEntityBuilder<T...,FAdd> UE::MovieScene::TEntityBuilderImpl::AddTag(FComponentTypeID TagType)
```

AST · строки 626–629

```
628 Возвращает TEntityBuilder<T..., FAdd >(MoveTemp(Payload.template Get<Indices>())..., FAdd(TagType), bAddMutualComponents )
```

<a id="sym-1472018"></a>

## UE::MovieScene::TEntityBuilderImpl::Add

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 633 · function

```
TEntityBuilder<T...,TAdd<U>> UE::MovieScene::TEntityBuilderImpl::Add(TComponentTypeID<U> ComponentType,PayloadType && InPayload)
```

AST · строки 633–636

```
635 Возвращает TEntityBuilder<T..., TAdd<U> >(MoveTemp(Payload.template Get<Indices>())..., TAdd<U>(ComponentType, Forward<PayloadType>(InPayload)), bAddMutualComponents )
```

<a id="sym-1472019"></a>

## UE::MovieScene::TEntityBuilderImpl::AddConditional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 640 · function

```
TEntityBuilder<T...,TAddConditional<U>> UE::MovieScene::TEntityBuilderImpl::AddConditional(TComponentTypeID<U> ComponentType,PayloadType && InPayload,bool bCondition)
```

AST · строки 640–643

```
642 Возвращает TEntityBuilder<T..., TAddConditional<U> >(MoveTemp(Payload.template Get<Indices>())..., TAddConditional<U>(ComponentType, Forward<PayloadType>(InPayload), bCondition), bAddMutualComponents )
```

<a id="sym-1472020"></a>

## UE::MovieScene::TEntityBuilderImpl::AddDefaultedConditional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 646 · function

```
TEntityBuilder<T...,FAddConditional> UE::MovieScene::TEntityBuilderImpl::AddDefaultedConditional(FComponentTypeID TagType,bool bCondition)
```

AST · строки 646–649

```
648 Возвращает TEntityBuilder<T..., FAddConditional >(MoveTemp(Payload.template Get<Indices>())..., FAddConditional(TagType, bCondition), bAddMutualComponents )
```

<a id="sym-1472021"></a>

## UE::MovieScene::TEntityBuilderImpl::AddTagConditional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 652 · function

```
TEntityBuilder<T...,FAddConditional> UE::MovieScene::TEntityBuilderImpl::AddTagConditional(FComponentTypeID TagType,bool bCondition)
```

AST · строки 652–655

```
654 Возвращает TEntityBuilder<T..., FAddConditional >(MoveTemp(Payload.template Get<Indices>())..., FAddConditional(TagType, bCondition), bAddMutualComponents )
```

<a id="sym-1472022"></a>

## UE::MovieScene::TEntityBuilderImpl::Append

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 659 · function

```
TEntityBuilder<T...,U> UE::MovieScene::TEntityBuilderImpl::Append(U && InOther)
```

AST · строки 659–662

```
661 Возвращает TEntityBuilder< T..., U >(MoveTemp(Payload.template Get<Indices>())..., MoveTemp(InOther), bAddMutualComponents )
```

<a id="sym-1472023"></a>

## UE::MovieScene::TEntityBuilderImpl::AddMutualComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityBuilder.h, строка 665 · function

```
TEntityBuilder<T...> UE::MovieScene::TEntityBuilderImpl::AddMutualComponents()
```

AST · строки 665–668

```
667 Возвращает TEntityBuilder<T... >(MoveTemp(Payload.template Get<Indices>())..., true )
```

<a id="sym-1472024"></a>

## UE::MovieScene::FEntityFactories::DefineChildComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactory.h, строка 44 · function

```
void UE::MovieScene::FEntityFactories::DefineChildComponent(FComponentTypeID InChildComponent)
```

AST · строки 44–47

```
46 Вызывает ParentToChildComponentTypes.AddUnique(FComponentTypeID::Invalid(), InChildComponent)
```

<a id="sym-1472025"></a>

## UE::MovieScene::FEntityFactories::DefineChildComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactory.h, строка 53 · function

```
void UE::MovieScene::FEntityFactories::DefineChildComponent(FComponentTypeID InParentComponent,FComponentTypeID InChildComponent)
```

Передаёт управление ParentToChildComponentTypes.AddUnique с аргументами InParentComponent, InChildComponent. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает ParentToChildComponentTypes.AddUnique(InParentComponent, InChildComponent)
```

<a id="sym-1472026"></a>

## UE::MovieScene::FEntityFactories::DuplicateChildComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactory.h, строка 63 · prototype

```
void UE::MovieScene::FEntityFactories::DuplicateChildComponent(TComponentTypeID<ComponentType> InComponent)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472058)

Комментарий исходника

```
Makes the given component automatically copied from a parent entity to all its children entities.
@note: include "EntitySystem/MovieSceneEntityFactoryTemplates.h" for definition
```

<a id="sym-1472027"></a>

## UE::MovieScene::FEntityFactories::ConditionallyDuplicateChildComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactory.h, строка 71 · prototype

```
void UE::MovieScene::FEntityFactories::ConditionallyDuplicateChildComponent(TComponentTypeID<ComponentType> InComponent,FComponentMask InParentComponentMask)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472059)

Комментарий исходника

```
Makes the given component automatically copied from a parent entity to all its children entities,
but only if the parent entity passes the given InParentComponentMask.
@note: include "EntitySystem/MovieSceneEntityFactoryTemplates.h" for definition
```

<a id="sym-1472028"></a>

## UE::MovieScene::FEntityFactories::DefineChildComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactory.h, строка 79 · prototype

```
void UE::MovieScene::FEntityFactories::DefineChildComponent(TComponentTypeID<ParentComponent> InParentType,TComponentTypeID<ChildComponent> InChildType,InitializerCallback && InInitializer)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472060)

Комментарий исходника

```
Specifies that if a component is present on a parent entity, the given child component should
be created on any child entity, and initialized with the given initializer.
@note: include "EntitySystem/MovieSceneEntityFactoryTemplates.h" for definition
```

<a id="sym-1472029"></a>

## UE::MovieScene::FEntityFactories::DefineChildComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactory.h, строка 84 · prototype

```
void UE::MovieScene::FEntityFactories::DefineChildComponent(TInlineValue<FChildEntityInitializer> && InInitializer)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467944)

Комментарий исходника

```
Adds the definition for a child component. The helper methods above are easier and preferrable.
```

<a id="sym-1472030"></a>

## UE::MovieScene::FEntityFactories::DefineMutuallyInclusiveComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactory.h, строка 92 · function

```
void UE::MovieScene::FEntityFactories::DefineMutuallyInclusiveComponent(FComponentTypeID InComponentA,FComponentTypeID InComponentB)
```

Передаёт управление DefineMutuallyInclusiveComponents с аргументами InComponentA, { InComponentB }. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает DefineMutuallyInclusiveComponents(InComponentA, { InComponentB })
```

<a id="sym-1472031"></a>

## UE::MovieScene::FEntityFactories::DefineMutuallyInclusiveComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactory.h, строка 103 · prototype

```
void UE::MovieScene::FEntityFactories::DefineMutuallyInclusiveComponents(FComponentTypeID InComponentA,std::initializer_list<FComponentTypeID> InMutualComponents)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467945)

Комментарий исходника

```
Indicates that if the first component exists on an entity, the specified components should be created on
that entity too.

@note: the inverse is not implied (ie B can still exist without A)
```

<a id="sym-1472032"></a>

## UE::MovieScene::FEntityFactories::DefineMutuallyInclusiveComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactory.h, строка 108 · prototype

```
void UE::MovieScene::FEntityFactories::DefineMutuallyInclusiveComponents(FComponentTypeID InComponentA,std::initializer_list<FComponentTypeID> InMutualComponents,FMutuallyInclusiveComponentParams && Params)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467946)

Комментарий исходника

```
Specifies a mutual inclusivity relationship along with a custom initializer for initializing the mutual component(s)
```

<a id="sym-1472033"></a>

## UE::MovieScene::FEntityFactories::DefineComplexInclusiveComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactory.h, строка 113 · prototype

```
void UE::MovieScene::FEntityFactories::DefineComplexInclusiveComponents(const FComplexInclusivityFilter & InFilter,FComponentTypeID InComponent)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467947)

Комментарий исходника

```
Specifies that if an entity matches the given filter, the specified component should be created on it.
```

<a id="sym-1472034"></a>

## UE::MovieScene::FEntityFactories::DefineComplexInclusiveComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactory.h, строка 118 · prototype

```
void UE::MovieScene::FEntityFactories::DefineComplexInclusiveComponents(const FComplexInclusivityFilter & InFilter,std::initializer_list<FComponentTypeID> InComponents,FMutuallyInclusiveComponentParams && Params)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467948)

Комментарий исходника

```
Specifies that if an entity matches the given filter, the specified components should be created on it.
```

<a id="sym-1472035"></a>

## UE::MovieScene::FEntityFactories::ComputeChildComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactory.h, строка 125 · prototype

```
int32 UE::MovieScene::FEntityFactories::ComputeChildComponents(const FComponentMask & ParentComponentMask,FComponentMask & ChildComponentMask)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467949)

Комментарий исходника

```
Given a set of components on a parent entity, compute what components should exist on a child entity.

This resolves all the parent-to-child relationships.
```

<a id="sym-1472036"></a>

## UE::MovieScene::FEntityFactories::ComputeMutuallyInclusiveComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactory.h, строка 132 · prototype

```
int32 UE::MovieScene::FEntityFactories::ComputeMutuallyInclusiveComponents(EMutuallyInclusiveComponentType MutualTypes,FComponentMask & ComponentMask,FMutualComponentInitializers & OutInitializers)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467950)

Комментарий исходника

```
Given a set of components on an entity, computes what other components should also exist on this entity.

This resolves all the mutual and complex inclusivity relationships.
```

<a id="sym-1472037"></a>

## UE::MovieScene::FEntityFactories::RunInitializers

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactory.h, строка 134 · prototype

```
void UE::MovieScene::FEntityFactories::RunInitializers(const FComponentMask & ParentType,const FComponentMask & ChildType,const FEntityAllocation * ParentAllocation,TArrayView<const int32> ParentAllocationOffsets,const FEntityRange & InChildEntityRange)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467951)

<a id="sym-1472038"></a>

## UE::MovieScene::TChildEntityInitializer::TChildEntityInitializer

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTemplates.h, строка 34 · function

```
UE::MovieScene::TChildEntityInitializer::TChildEntityInitializer(TComponentTypeID<ParentComponentType> InParentComponent,TComponentTypeID<ChildComponentType> InChildComponent)
```

AST · строки 34–36

```
35 Инициализирует — : FChildEntityInitializer(InParentComponent, InChildComponent)
36 Пустое тело функции.
```

<a id="sym-1472039"></a>

## UE::MovieScene::TChildEntityInitializer::GetParentComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTemplates.h, строка 38 · function

```
TComponentTypeID<ParentComponentType> UE::MovieScene::TChildEntityInitializer::GetParentComponent() const
```

AST · строки 38–41

```
40 Возвращает ParentComponent.ReinterpretCast<ParentComponentType>()
```

<a id="sym-1472040"></a>

## UE::MovieScene::TChildEntityInitializer::GetChildComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTemplates.h, строка 43 · function

```
TComponentTypeID<ChildComponentType> UE::MovieScene::TChildEntityInitializer::GetChildComponent() const
```

AST · строки 43–46

```
45 Возвращает ChildComponent.ReinterpretCast<ChildComponentType>()
```

<a id="sym-1472041"></a>

## UE::MovieScene::TChildEntityInitializer::GetParentComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTemplates.h, строка 48 · function

```
TComponentLock<TRead<ParentComponentType>> UE::MovieScene::TChildEntityInitializer::GetParentComponents(const FEntityAllocation * Allocation) const
```

AST · строки 48–51

```
50 Возвращает Allocation->ReadComponents(GetParentComponent())
```

<a id="sym-1472042"></a>

## UE::MovieScene::TChildEntityInitializer::GetChildComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTemplates.h, строка 53 · function

```
TComponentLock<TWrite<ChildComponentType>> UE::MovieScene::TChildEntityInitializer::GetChildComponents(const FEntityAllocation * Allocation) const
```

AST · строки 53–56

```
55 Возвращает Allocation->WriteComponents(GetChildComponent(), FEntityAllocationWriteContext::NewAllocation())
```

<a id="sym-1472043"></a>

## UE::MovieScene::TStaticChildEntityInitializer::TStaticChildEntityInitializer

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTemplates.h, строка 65 · function

```
UE::MovieScene::TStaticChildEntityInitializer::TStaticChildEntityInitializer(TComponentTypeID<ParentComponentType> InParentComponent,TComponentTypeID<ChildComponentType> InChildComponent,InitializerType InCallback)
```

AST · строки 65–68

```
66 Инициализирует — : TChildEntityInitializer<ParentComponentType, ChildComponentType>(InParentComponent, InChildComponent) , Callback(InCallback)
68 Пустое тело функции.
```

<a id="sym-1472044"></a>

## UE::MovieScene::TStaticChildEntityInitializer::Run

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTemplates.h, строка 70 · function

```
void UE::MovieScene::TStaticChildEntityInitializer::Run(const FEntityRange & ChildRange,const FEntityAllocation * ParentAllocation,TArrayView<const int32> ParentAllocationOffsets)
```

AST · строки 70–82

```
72 Объявляет — TComponentLock<TRead<ParentComponentType>> ParentComponents = ParentAllocation->ReadComponents(this->GetParentComponent());
73 Объявляет — TComponentLock<TWrite<ChildComponentType>> ChildComponents = ChildRange.Allocation->WriteComponents(this->GetChildComponent(), FEntityAllocationWriteContext::NewAllocation());
75 Цикл — for (int32 Index = 0; Index < ChildRange.Num; ++Index)
77   Объявляет — const int32 ParentIndex = ParentAllocationOffsets[Index];
78   Объявляет — const int32 ChildIndex = ChildRange.ComponentStartOffset + Index;
80   Вызывает Callback(ParentComponents[ParentIndex], ChildComponents[ChildIndex])
```

<a id="sym-1472045"></a>

## UE::MovieScene::TDuplicateChildEntityInitializer::TDuplicateChildEntityInitializer

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTemplates.h, строка 88 · function

```
UE::MovieScene::TDuplicateChildEntityInitializer::TDuplicateChildEntityInitializer(TComponentTypeID<ComponentType> InComponent)
```

AST · строки 88–90

```
89 Инициализирует — : FChildEntityInitializer(InComponent, InComponent)
90 Пустое тело функции.
```

<a id="sym-1472046"></a>

## UE::MovieScene::TDuplicateChildEntityInitializer::GetComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTemplates.h, строка 92 · function

```
TComponentTypeID<ComponentType> UE::MovieScene::TDuplicateChildEntityInitializer::GetComponent() const
```

AST · строки 92–95

```
94 Возвращает ParentComponent.ReinterpretCast<ComponentType>()
```

<a id="sym-1472047"></a>

## UE::MovieScene::TDuplicateChildEntityInitializer::Run

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTemplates.h, строка 97 · function

```
void UE::MovieScene::TDuplicateChildEntityInitializer::Run(const FEntityRange & ChildRange,const FEntityAllocation * ParentAllocation,TArrayView<const int32> ParentAllocationOffsets)
```

AST · строки 97–107

```
99 Объявляет — TComponentLock<TRead<ComponentType>> ParentComponents = ParentAllocation->ReadComponents(GetComponent());
100 Объявляет — TComponentLock<TWrite<ComponentType>> ChildComponents = ChildRange.Allocation->WriteComponents(GetComponent(), FEntityAllocationWriteContext::NewAllocation());
102 Объявляет — TArrayView<ComponentType> ChildComponentSlice = ChildComponents.Slice(ChildRange.ComponentStartOffset, ChildRange.Num);
103 Цикл — for (int32 Index = 0; Index < ParentAllocationOffsets.Num(); ++Index)
105   Записывает в ChildComponentSlice[Index] значение ParentComponents[ParentAllocationOffsets[Index]]
```

<a id="sym-1472048"></a>

## UE::MovieScene::TConditionalDuplicateChildEntityInitializer::TConditionalDuplicateChildEntityInitializer

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTemplates.h, строка 114 · function

```
UE::MovieScene::TConditionalDuplicateChildEntityInitializer::TConditionalDuplicateChildEntityInitializer(TComponentTypeID<ComponentType> InComponent,FComponentMask InParentComponentMask)
```

AST · строки 114–117

```
115 Инициализирует — : TDuplicateChildEntityInitializer<ComponentType>(InComponent) , ParentComponentMask(InParentComponentMask)
117 Пустое тело функции.
```

<a id="sym-1472049"></a>

## UE::MovieScene::TConditionalDuplicateChildEntityInitializer::IsRelevant

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTemplates.h, строка 119 · function

```
bool UE::MovieScene::TConditionalDuplicateChildEntityInitializer::IsRelevant(const FComponentMask & InParentType,const FComponentMask & InChildType) const
```

AST · строки 119–122

```
121 Возвращает TDuplicateChildEntityInitializer<ComponentType>::IsRelevant(InParentType, InChildType) && InParentType.ContainsAll(ParentComponentMask)
```

<a id="sym-1472050"></a>

## UE::MovieScene::FObjectFactoryBatch::Add

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTemplates.h, строка 129 · prototype

```
void UE::MovieScene::FObjectFactoryBatch::Add(int32 EntityIndex,UObject * BoundObject)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467936)

<a id="sym-1472051"></a>

## UE::MovieScene::FObjectFactoryBatch::GenerateDerivedType

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTemplates.h, строка 131 · prototype

```
void UE::MovieScene::FObjectFactoryBatch::GenerateDerivedType(FComponentMask & OutNewEntityType)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467937)

<a id="sym-1472052"></a>

## UE::MovieScene::FObjectFactoryBatch::InitializeAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTemplates.h, строка 133 · prototype

```
void UE::MovieScene::FObjectFactoryBatch::InitializeAllocation(UMovieSceneEntitySystemLinker * Linker,const FComponentMask & ParentType,const FComponentMask & ChildType,const FEntityAllocation * ParentAllocation,TArrayView<const int32> ParentAllocationOffsets,const FEntityRange & InChildEntityRange)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467938)

<a id="sym-1472053"></a>

## UE::MovieScene::FObjectFactoryBatch::PostInitialize

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTemplates.h, строка 135 · prototype

```
void UE::MovieScene::FObjectFactoryBatch::PostInitialize(UMovieSceneEntitySystemLinker * InLinker)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467939)

<a id="sym-1472054"></a>

## UE::MovieScene::FBoundObjectTask::FBoundObjectTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTemplates.h, строка 146 · prototype

```
UE::MovieScene::FBoundObjectTask::FBoundObjectTask(UMovieSceneEntitySystemLinker * InLinker)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467940)

<a id="sym-1472055"></a>

## UE::MovieScene::FBoundObjectTask::Apply

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTemplates.h, строка 148 · prototype

```
void UE::MovieScene::FBoundObjectTask::Apply()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467941)

<a id="sym-1472056"></a>

## UE::MovieScene::FBoundObjectTask::ForEachAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTemplates.h, строка 150 · prototype

```
void UE::MovieScene::FBoundObjectTask::ForEachAllocation(FEntityAllocationProxy AllocationProxy,FReadEntityIDs EntityIDs,TRead<FInstanceHandle> Instances,TRead<FGuid> ObjectBindings,TReadOptional<FBoundObjectResolver> Resolvers)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467942)

<a id="sym-1472057"></a>

## UE::MovieScene::FBoundObjectTask::PostTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTemplates.h, строка 152 · prototype

```
void UE::MovieScene::FBoundObjectTask::PostTask()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467943)

<a id="sym-1472058"></a>

## UE::MovieScene::FEntityFactories::DuplicateChildComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTemplates.h, строка 175 · function

```
void UE::MovieScene::FEntityFactories::DuplicateChildComponent(TComponentTypeID<ComponentType> InComponent)
```

AST · строки 175–178

```
177 Вызывает DefineChildComponent(TDuplicateChildEntityInitializer<ComponentType>(InComponent))
```

<a id="sym-1472059"></a>

## UE::MovieScene::FEntityFactories::ConditionallyDuplicateChildComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTemplates.h, строка 181 · function

```
void UE::MovieScene::FEntityFactories::ConditionallyDuplicateChildComponent(TComponentTypeID<ComponentType> InComponent,FComponentMask InParentComponentMask)
```

AST · строки 181–184

```
183 Вызывает DefineChildComponent(TConditionalDuplicateChildEntityInitializer<ComponentType>(InComponent, InParentComponentMask))
```

<a id="sym-1472060"></a>

## UE::MovieScene::FEntityFactories::DefineChildComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTemplates.h, строка 187 · function

```
void UE::MovieScene::FEntityFactories::DefineChildComponent(TComponentTypeID<ParentComponent> InParentType,TComponentTypeID<ChildComponent> InChildType,InitializerCallback && InInitializer)
```

AST · строки 187–193

```
189 Операция — using FInitializer = TStaticChildEntityInitializer<ParentComponent, ChildComponent, InitializerCallback>;
191 Вызывает DefineChildComponent(InParentType, InChildType)
192 Вызывает ChildInitializers.Add(FInitializer(InParentType, InChildType, Forward<InitializerCallback>(InInitializer)))
```

<a id="sym-1472061"></a>

## UE::MovieScene::FComponentRegistry::MakeComponentTypeInfoWithoutComponentOps

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTemplates.h, строка 196 · function

```
FComponentTypeInfo UE::MovieScene::FComponentRegistry::MakeComponentTypeInfoWithoutComponentOps(const TCHAR * const DebugName,const FNewComponentTypeParams & Params)
```

AST · строки 196–223

```
198 Объявляет — static const uint32 ComponentTypeSize = sizeof(T);
199 Операция — static_assert(ComponentTypeSize < TNumericLimits<decltype(FComponentTypeInfo::Sizeof)>::Max(), "Type too large to be used as component data");
201 Объявляет — static const uint32 Alignment = alignof(T);
202 Операция — static_assert(Alignment < TNumericLimits<decltype(FComponentTypeInfo::Alignment)>::Max(), "Type alignment too large to be used as component data");
204 Объявляет — FComponentTypeInfo NewTypeInfo;
206 Записывает в NewTypeInfo.Sizeof значение ComponentTypeSize
207 Записывает в NewTypeInfo.Alignment значение Alignment
208 Записывает в NewTypeInfo.bIsZeroConstructType значение TIsZeroConstructType<T>::Value
209 Записывает в NewTypeInfo.bIsTriviallyDestructable значение std::is_trivially_destructible_v<T>
210 Записывает в NewTypeInfo.bIsTriviallyCopyAssignable значение TIsTriviallyCopyAssignable<T>::Value
211 Записывает в NewTypeInfo.bIsPreserved значение EnumHasAnyFlags(Params.Flags, EComponentTypeFlags::Preserved)
212 Записывает в NewTypeInfo.bIsCopiedToOutput значение EnumHasAnyFlags(Params.Flags, EComponentTypeFlags::CopyToOutput)
213 Записывает в NewTypeInfo.bIsMigratedToOutput значение EnumHasAnyFlags(Params.Flags, EComponentTypeFlags::MigrateToOutput)
214 Записывает в NewTypeInfo.bHasReferencedObjects значение false
216 Ветка препроцессора — #if UE_MOVIESCENE_ENTITY_DEBUG
217   Записывает в NewTypeInfo.DebugInfo значение MakeUnique<TComponentTypeDebugInfo<T>>()
218   Записывает в NewTypeInfo.DebugInfo->DebugName значение DebugName
219   Записывает в NewTypeInfo.DebugInfo->DebugTypeName значение GetGeneratedTypeName<T>()
222 Возвращает NewTypeInfo
```

<a id="sym-1472062"></a>

## UE::MovieScene::FComponentRegistry::NewComponentType

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTemplates.h, строка 226 · function

```
TComponentTypeID<T> UE::MovieScene::FComponentRegistry::NewComponentType(const TCHAR * const DebugName,const FNewComponentTypeParams & Params)
```

AST · строки 226–250

```
228 Объявляет — FComponentTypeInfo NewTypeInfo = FComponentRegistry::MakeComponentTypeInfoWithoutComponentOps<T>(DebugName, Params);
230 Записывает в NewTypeInfo.bHasReferencedObjects значение Params.ReferenceCollectionCallback != nullptr || THasAddReferencedObjectForComponent<T>::Value
232 Если (Params.ReferenceCollectionCallback)
234   Вызывает NewTypeInfo.MakeComplexComponentOps<T>(Params.ReferenceCollectionCallback)
236 Иначе
236   Если (!NewTypeInfo.bIsZeroConstructType || !NewTypeInfo.bIsTriviallyDestructable || !NewTypeInfo.bIsTriviallyCopyAssignable || NewTypeInfo.bHasReferencedObjects)
238     Вызывает NewTypeInfo.MakeComplexComponentOps<T>()
241 Объявляет — FComponentTypeID NewTypeID = NewComponentTypeInternal(MoveTemp(NewTypeInfo));
242 Объявляет — TComponentTypeID<T> TypedTypeID = NewTypeID.ReinterpretCast<T>();
244 Если (EnumHasAnyFlags(Params.Flags, EComponentTypeFlags::CopyToChildren))
246   Вызывает Factories.DefineChildComponent(TDuplicateChildEntityInitializer<T>(TypedTypeID))
249 Возвращает TypedTypeID
```

<a id="sym-1472063"></a>

## UE::MovieScene::FComponentRegistry::NewComponentTypeNoAddReferencedObjects

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTemplates.h, строка 253 · function

```
TComponentTypeID<T> UE::MovieScene::FComponentRegistry::NewComponentTypeNoAddReferencedObjects(const TCHAR * const DebugName,const FNewComponentTypeParams & Params)
```

AST · строки 253–272

```
255 Объявляет — FComponentTypeInfo NewTypeInfo = FComponentRegistry::MakeComponentTypeInfoWithoutComponentOps<T>(DebugName, Params);
257 Записывает в NewTypeInfo.bHasReferencedObjects значение false
258 Если (!NewTypeInfo.bIsZeroConstructType || !NewTypeInfo.bIsTriviallyDestructable || !NewTypeInfo.bIsTriviallyCopyAssignable)
260   Вызывает NewTypeInfo.MakeComplexComponentOpsNoAddReferencedObjects<T>()
263 Объявляет — FComponentTypeID NewTypeID = NewComponentTypeInternal(MoveTemp(NewTypeInfo));
264 Объявляет — TComponentTypeID<T> TypedTypeID = NewTypeID.ReinterpretCast<T>();
266 Если (EnumHasAnyFlags(Params.Flags, EComponentTypeFlags::CopyToChildren))
268   Вызывает Factories.DefineChildComponent(TDuplicateChildEntityInitializer<T>(TypedTypeID))
271 Возвращает TypedTypeID
```

<a id="sym-1472064"></a>

## UE::MovieScene::FChildEntityFactory::~FChildEntityFactory

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTypes.h, строка 23 · prototype

```
UE::MovieScene::FChildEntityFactory::~FChildEntityFactory()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1472065"></a>

## UE::MovieScene::FChildEntityFactory::Num

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTypes.h, строка 25 · prototype

```
int32 UE::MovieScene::FChildEntityFactory::Num() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467933)

<a id="sym-1472066"></a>

## UE::MovieScene::FChildEntityFactory::GetCurrentIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTypes.h, строка 27 · prototype

```
int32 UE::MovieScene::FChildEntityFactory::GetCurrentIndex() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467934)

<a id="sym-1472067"></a>

## UE::MovieScene::FChildEntityFactory::Apply

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTypes.h, строка 29 · prototype

```
void UE::MovieScene::FChildEntityFactory::Apply(UMovieSceneEntitySystemLinker * Linker,FEntityAllocationProxy ParentAllocationProxy)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467935)

<a id="sym-1472068"></a>

## UE::MovieScene::FChildEntityFactory::Add

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTypes.h, строка 31 · function

```
void UE::MovieScene::FChildEntityFactory::Add(int32 EntityIndex)
```

Передаёт управление ParentEntityOffsets.Add с аргументами EntityIndex. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает ParentEntityOffsets.Add(EntityIndex)
```

<a id="sym-1472069"></a>

## UE::MovieScene::FChildEntityFactory::GenerateDerivedType

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTypes.h, строка 36 · function

```
void UE::MovieScene::FChildEntityFactory::GenerateDerivedType(FComponentMask & OutNewEntityType)
```

AST · строки 36–37

```
37 Пустое тело функции.
```

<a id="sym-1472070"></a>

## UE::MovieScene::FChildEntityFactory::PostInitialize

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTypes.h, строка 39 · function

```
void UE::MovieScene::FChildEntityFactory::PostInitialize(UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 39–40

```
40 Пустое тело функции.
```

<a id="sym-1472071"></a>

## UE::MovieScene::FChildEntityFactory::InitializeAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTypes.h, строка 42 · function

```
void UE::MovieScene::FChildEntityFactory::InitializeAllocation(UMovieSceneEntitySystemLinker * Linker,const FComponentMask & ParentType,const FComponentMask & ChildType,const FEntityAllocation * ParentAllocation,TArrayView<const int32> ParentAllocationOffsets,const FEntityRange & InChildEntityRange)
```

AST · строки 42–43

```
43 Пустое тело функции.
```

<a id="sym-1472072"></a>

## UE::MovieScene::FChildEntityInitializer::~FChildEntityInitializer

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTypes.h, строка 54 · prototype

```
UE::MovieScene::FChildEntityInitializer::~FChildEntityInitializer()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1472073"></a>

## UE::MovieScene::FChildEntityInitializer::IsRelevant

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTypes.h, строка 56 · function

```
bool UE::MovieScene::FChildEntityInitializer::IsRelevant(const FComponentMask & InParentType,const FComponentMask & InChildType) const
```

AST · строки 56–63

```
59 Объявляет — const bool bHasParentComponent = !ParentComponent || InParentType.Contains(ParentComponent);
60 Объявляет — const bool bHasChildComponent = ChildComponent && InChildType.Contains(ChildComponent);
62 Возвращает bHasParentComponent && bHasChildComponent
```

<a id="sym-1472074"></a>

## UE::MovieScene::FChildEntityInitializer::GetParentComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTypes.h, строка 65 · function

```
FComponentTypeID UE::MovieScene::FChildEntityInitializer::GetParentComponent() const
```

AST · строки 65–68

```
67 Возвращает ParentComponent
```

<a id="sym-1472075"></a>

## UE::MovieScene::FChildEntityInitializer::GetChildComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTypes.h, строка 70 · function

```
FComponentTypeID UE::MovieScene::FChildEntityInitializer::GetChildComponent() const
```

AST · строки 70–73

```
72 Возвращает ChildComponent
```

<a id="sym-1472076"></a>

## UE::MovieScene::FChildEntityInitializer::Run

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTypes.h, строка 75 · prototype

```
void UE::MovieScene::FChildEntityInitializer::Run(const FEntityRange &,const FEntityAllocation *,TArrayView<const int32>)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1472077"></a>

## UE::MovieScene::FChildEntityInitializer::FChildEntityInitializer

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityFactoryTypes.h, строка 81 · function

```
UE::MovieScene::FChildEntityInitializer::FChildEntityInitializer(FComponentTypeID InParentComponent,FComponentTypeID InChildComponent)
```

AST · строки 81–84

```
82 Инициализирует — : ParentComponent(InParentComponent) , ChildComponent(InChildComponent)
84 Пустое тело функции.
```

<a id="sym-1472078"></a>

## UE::MovieScene::CBatchGroupingPolicy::Requires

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 34 · prototype

```
decltype(& T::InitializeGroupKeys) UE::MovieScene::CBatchGroupingPolicy::Requires(T & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1472079"></a>

## UE::MovieScene::FEntityGroupBuilder::FEntityGroupBuilder

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 42 · prototype

```
UE_API UE::MovieScene::FEntityGroupBuilder::FEntityGroupBuilder(UMovieSceneEntityGroupingSystem * InOwner,FEntityGroupingPolicyKey InPolicyKey)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467952)

<a id="sym-1472080"></a>

## UE::MovieScene::FEntityGroupBuilder::MakeGroupID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 45 · function

```
FEntityGroupID UE::MovieScene::FEntityGroupBuilder::MakeGroupID(int32 GroupIndex) const
```

Возвращает результат FEntityGroupID с аргументами PolicyKey, GroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает FEntityGroupID(PolicyKey, GroupIndex)
```

<a id="sym-1472081"></a>

## UE::MovieScene::FEntityGroupBuilder::MakeInvalidGroupID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 47 · function

```
FEntityGroupID UE::MovieScene::FEntityGroupBuilder::MakeInvalidGroupID() const
```

Возвращает результат FEntityGroupID с аргументами PolicyKey, INDEX_NONE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает FEntityGroupID(PolicyKey, INDEX_NONE)
```

<a id="sym-1472082"></a>

## UE::MovieScene::FEntityGroupBuilder::AddEntityToGroup

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 49 · prototype

```
UE_API void UE::MovieScene::FEntityGroupBuilder::AddEntityToGroup(const FMovieSceneEntityID & InEntity,const FEntityGroupID & InNewGroupID)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467953)

Комментарий исходника

```
Add the entity to the given group. The entity must already have the group ID component.
```

<a id="sym-1472083"></a>

## UE::MovieScene::FEntityGroupBuilder::RemoveEntityFromGroup

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 51 · prototype

```
UE_API void UE::MovieScene::FEntityGroupBuilder::RemoveEntityFromGroup(const FMovieSceneEntityID & InEntity,const FEntityGroupID & InPreviousGroupID)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467954)

Комментарий исходника

```
Remove the entity from the given group. The entity must already have the group ID component.
```

<a id="sym-1472084"></a>

## UE::MovieScene::FEntityGroupBuilder::AllocateGroupIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 53 · prototype

```
UE_API int32 UE::MovieScene::FEntityGroupBuilder::AllocateGroupIndex()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467956)

<a id="sym-1472085"></a>

## UE::MovieScene::FEntityGroupBuilder::ReportUsedGroupIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 55 · prototype

```
UE_API void UE::MovieScene::FEntityGroupBuilder::ReportUsedGroupIndex(int32 GroupIndex)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467955)

<a id="sym-1472086"></a>

## UE::MovieScene::IEntityGroupingHandler::~IEntityGroupingHandler

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 67 · prototype

```
UE::MovieScene::IEntityGroupingHandler::~IEntityGroupingHandler()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1472087"></a>

## UE::MovieScene::IEntityGroupingHandler::ProcessAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 68 · prototype

```
void UE::MovieScene::IEntityGroupingHandler::ProcessAllocation(FEntityAllocationIteratorItem Item,FReadEntityIDs EntityIDs,TWrite<FEntityGroupID> GroupIDs,FEntityGroupBuilder * Builder)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1472088"></a>

## UE::MovieScene::IEntityGroupingHandler::OnGroupIndexFreed

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 69 · function

```
void UE::MovieScene::IEntityGroupingHandler::OnGroupIndexFreed(int32 InGroupIndex)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1472089"></a>

## UE::MovieScene::IEntityGroupingHandler::OnObjectsReplaced

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 72 · prototype

```
void UE::MovieScene::IEntityGroupingHandler::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1472090"></a>

## UE::MovieScene::TEntityGroupingHandler::TEntityGroupingHandler

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 87 · function

```
UE::MovieScene::TEntityGroupingHandler::TEntityGroupingHandler(GroupingPolicy && InPolicy,TComponentTypeID<ComponentTypes>...InComponents)
```

AST · строки 87–91

```
88 Инициализирует — : TEntityGroupingHandlerImpl<GroupingPolicy, TMakeIntegerSequence<int, sizeof...(ComponentTypes)>, ComponentTypes...>( MoveTemp(InPolicy), InComponents...)
90 Пустое тело функции.
```

<a id="sym-1472091"></a>

## UE::MovieScene::TEntityGroupingHandlerBase::GetOrAllocateGroupIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 101 · function

```
int32 UE::MovieScene::TEntityGroupingHandlerBase::GetOrAllocateGroupIndex(typename TCallTraits<GroupKeyType>::ParamType InGroupKey,FEntityGroupBuilder * Builder)
```

AST · строки 101–119

```
103 Объявляет — int32& GroupIndex = GroupKeyToIndex.FindOrAdd(InGroupKey, INDEX_NONE);
104 Если (GroupIndex == INDEX_NONE)
108   Записывает в GroupIndex значение Builder->AllocateGroupIndex()
109   Вызывает IndexToGroupKey.FindOrAdd(GroupIndex, InGroupKey)
111 Иначе
116   Вызывает Builder->ReportUsedGroupIndex(GroupIndex)
118 Возвращает GroupIndex
```

<a id="sym-1472092"></a>

## UE::MovieScene::TEntityGroupingHandlerImpl::TEntityGroupingHandlerImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 142 · function

```
UE::MovieScene::TEntityGroupingHandlerImpl::TEntityGroupingHandlerImpl(GroupingPolicy && InPolicy,TComponentTypeID<ComponentTypes>...InComponents)
```

AST · строки 142–146

```
143 Инициализирует — : Policy(MoveTemp(InPolicy)) , Components(InComponents...)
145 Пустое тело функции.
```

<a id="sym-1472093"></a>

## UE::MovieScene::TEntityGroupingHandlerImpl::ProcessAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 149 · function

```
void UE::MovieScene::TEntityGroupingHandlerImpl::ProcessAllocation(FEntityAllocationIteratorItem Item,FReadEntityIDs EntityIDs,TWrite<FEntityGroupID> GroupIDs,FEntityGroupBuilder * Builder)
```

AST · строки 149–165

```
151 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
152 Объявляет — const FComponentMask& AllocationType = Item.GetAllocationType();
153 Объявляет — const bool bNeedsLink = AllocationType.Contains(BuiltInComponents->Tags.NeedsLink);
154 Объявляет — const bool bNeedsUnlink = AllocationType.Contains(BuiltInComponents->Tags.NeedsUnlink);
155 Вызывает ensure(bNeedsLink || bNeedsUnlink)
157 Если (bNeedsLink)
159   Вызывает VisitLinkedEntities(Item, EntityIDs, GroupIDs, Builder)
161 Иначе
161   Если (bNeedsUnlink)
163     Вызывает VisitUnlinkedEntities(Item, EntityIDs, GroupIDs, Builder)
```

<a id="sym-1472094"></a>

## UE::MovieScene::TEntityGroupingHandlerImpl::VisitLinkedEntities

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 167 · function

```
void UE::MovieScene::TEntityGroupingHandlerImpl::VisitLinkedEntities(FEntityAllocationIteratorItem Item,FReadEntityIDs EntityIDs,TWrite<FEntityGroupID> GroupIDs,FEntityGroupBuilder * Builder)
```

AST · строки 167–209

```
169 Если (TModels_V<CBatchGroupingPolicy, GroupingPolicy>)
171   Объявляет — const FEntityAllocation* Allocation = Item.GetAllocation();
172   Вызывает Policy.InitializeGroupKeys(*this, Builder, Item, EntityIDs, GroupIDs, Allocation->ReadComponents(Components.template Get<ComponentIndices>())...)
174 Иначе
176   Объявляет — const FEntityAllocation* Allocation = Item.GetAllocation();
177   Объявляет — const int32 Num = Allocation->Num();
179   Объявляет — const FEntityGroupID InvalidGroupID = Builder->MakeInvalidGroupID();
181   Объявляет — TTuple<TComponentReader<ComponentTypes>...> ComponentReaders( Allocation->ReadComponents(Components.template Get<ComponentIndices>())...);
184   Цикл — for (int32 Index = 0; Index < Num; ++Index)
186     Объявляет — GroupKeyType GroupKey;
187     Объявляет — const bool bValidGroupKey = Policy.GetGroupKey(ComponentReaders.template Get<ComponentIndices>()[Index]..., GroupKey);
189     Объявляет — const FMovieSceneEntityID EntityID(EntityIDs[Index]);
190     Объявляет — FEntityGroupID& GroupID(GroupIDs[Index]);
192     Если (bValidGroupKey)
195       Объявляет — int32 NewGroupIndex = this->GetOrAllocateGroupIndex(GroupKey, Builder);
196       Объявляет — FEntityGroupID NewGroupID = Builder->MakeGroupID(NewGroupIndex);
197       Вызывает Builder->AddEntityToGroup(EntityID, NewGroupID)
198       Записывает в GroupID значение NewGroupID
200     Иначе
205       Записывает в GroupID значение InvalidGroupID
```

<a id="sym-1472095"></a>

## UE::MovieScene::TEntityGroupingHandlerImpl::VisitUnlinkedEntities

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 211 · function

```
void UE::MovieScene::TEntityGroupingHandlerImpl::VisitUnlinkedEntities(FEntityAllocationIteratorItem Item,FReadEntityIDs EntityIDs,TWrite<FEntityGroupID> GroupIDs,FEntityGroupBuilder * Builder)
```

AST · строки 211–230

```
213 Объявляет — const FEntityAllocation* Allocation = Item.GetAllocation();
214 Объявляет — const int32 Num = Allocation->Num();
216 Цикл — for (int32 Index = 0; Index < Num; ++Index)
218   Объявляет — const FMovieSceneEntityID EntityID(EntityIDs[Index]);
219   Объявляет — FEntityGroupID& GroupID(GroupIDs[Index]);
221   Если (GroupID.HasGroup())
223     Вызывает Builder->RemoveEntityFromGroup(EntityID, GroupID)
226     Вызывает ensure(!EnumHasAllFlags(GroupID.Flags , EEntityGroupFlags::RemovedFromGroup))
227     Обновляет GroupID.Flags операцией |= с EEntityGroupFlags::RemovedFromGroup
```

<a id="sym-1472096"></a>

## UE::MovieScene::TEntityGroupingHandlerImpl::OnGroupIndexFreed

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 232 · function

```
void UE::MovieScene::TEntityGroupingHandlerImpl::OnGroupIndexFreed(int32 GroupIndex)
```

AST · строки 232–237

```
234 Объявляет — GroupKeyType Key = this->IndexToGroupKey.FindChecked(GroupIndex);
235 Вызывает ensure(this->IndexToGroupKey.Remove(GroupIndex) == 1)
236 Вызывает ensure(this->GroupKeyToIndex.Remove(Key) == 1)
```

<a id="sym-1472097"></a>

## UE::MovieScene::TEntityGroupingHandlerImpl::OnObjectsReplaced

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 240 · function

```
void UE::MovieScene::TEntityGroupingHandlerImpl::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 240–263

```
243 Объявляет — TMap<GroupKeyType, GroupKeyType> ReplacedKeys;
244 Перебор — for (const TPair<GroupKeyType, int32>& Pair : this->GroupKeyToIndex)
246   Объявляет — GroupKeyType NewKey = Pair.Key;
247   Если (Policy.OnObjectsReplaced(NewKey, ReplacementMap))
249     Вызывает ReplacedKeys.Add(Pair.Key, NewKey)
253 Перебор — for (const TPair<GroupKeyType, GroupKeyType>& Pair : ReplacedKeys)
255   Объявляет — int32 GroupIndex;
256   Объявляет — const bool bRemoved = this->GroupKeyToIndex.RemoveAndCopyValue(Pair.Key, GroupIndex);
257   Если (ensure(bRemoved))
259     Вызывает this->GroupKeyToIndex.Add(Pair.Value, GroupIndex)
260     Вызывает this->IndexToGroupKey.Add(GroupIndex, Pair.Value)
```

<a id="sym-1472098"></a>

## UE::MovieScene::Private::ReplaceGroupKeyObjectElement

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 270 · function

```
bool UE::MovieScene::Private::ReplaceGroupKeyObjectElement(T && InElem,const TMap<UObject *,UObject * > & ReplacementMap)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 270–273

```
272 Возвращает false
```

<a id="sym-1472099"></a>

## UE::MovieScene::Private::ReplaceGroupKeyObjectElement

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 276 · function

```
TEnableIf<TPointerIsConvertibleFromTo<T,UObject>::Value,bool>::Type UE::MovieScene::Private::ReplaceGroupKeyObjectElement(T & InOutElem,const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 276–285

```
278 Объявляет — UObject* CurrentObject = InOutElem;
279 Если (UObject* const* NewObject = ReplacementMap.Find(CurrentObject))
281   Записывает в InOutElem значение NewObject
282   Возвращает true
284 Возвращает false
```

<a id="sym-1472100"></a>

## UE::MovieScene::TTupleGroupingPolicy::GetGroupKey

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 296 · function

```
bool UE::MovieScene::TTupleGroupingPolicy::GetGroupKey(ComponentTypes...InComponents,GroupKeyType & OutGroupKey)
```

AST · строки 296–300

```
298 Записывает в OutGroupKey значение MakeTuple(InComponents...)
299 Возвращает true
```

<a id="sym-1472101"></a>

## UE::MovieScene::TTupleGroupingPolicy::OnObjectsReplaced

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 302 · function

```
bool UE::MovieScene::TTupleGroupingPolicy::OnObjectsReplaced(GroupKeyType & InOutKey,const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 302–311

```
304 Объявляет — bool bReplaced = false;
305 Вызывает VisitTupleElements([&ReplacementMap, &bReplaced](auto& InElem) { bReplaced |= Private::ReplaceGroupKeyObjectElement(InElem, ReplacementMap); }, InOutKey)
310 Возвращает bReplaced
```

<a id="sym-1472102"></a>

## UE::MovieScene::TTupleGroupingPolicy::OnObjectsReplaced::__anon19f5f5850102

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 306 · function

```
UE::MovieScene::TTupleGroupingPolicy::OnObjectsReplaced::__anon19f5f5850102(auto& InElem)
```

Лямбда AST · строки 306–308

```
305 Захват лямбды — [&ReplacementMap, &bReplaced]
307 Обновляет bReplaced операцией |= с Private::ReplaceGroupKeyObjectElement(InElem, ReplacementMap)
```

<a id="sym-1472103"></a>

## UMovieSceneEntityGroupingSystem::UMovieSceneEntityGroupingSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 329 · prototype

```
UE_API UMovieSceneEntityGroupingSystem::UMovieSceneEntityGroupingSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467964)

<a id="sym-1472104"></a>

## UMovieSceneEntityGroupingSystem::AddGrouping

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 360 · function

```
FEntityGroupingPolicyKey UMovieSceneEntityGroupingSystem::AddGrouping(GroupingPolicy && InPolicy,TComponentTypeID<ComponentTypes>...InComponents)
```

AST · строки 360–363

```
362 Возвращает AddGrouping(Forward<GroupingPolicy>(InPolicy), UE::MovieScene::FEntityComponentFilter(), InComponents...)
```

<a id="sym-1472105"></a>

## UMovieSceneEntityGroupingSystem::AddGrouping

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 366 · function

```
FEntityGroupingPolicyKey UMovieSceneEntityGroupingSystem::AddGrouping(GroupingPolicy && InPolicy,UE::MovieScene::FEntityComponentFilter && InComponentFilter,TComponentTypeID<ComponentTypes>...InComponents)
```

AST · строки 366–382

```
368 Объявляет — using namespace UE::MovieScene;
370 Операция — using NewGroupHandlerType = TEntityGroupingHandler<GroupingPolicy, ComponentTypes...>;
372 Операция — static_assert(sizeof(NewGroupHandlerType) <= 256, "Handler type too big! Please increase the TInlineValue size.");
374 Объявляет — const int32 HandlerIndex = GroupHandlers.Emplace();
375 Объявляет — FEntityGroupingHandlerInfo& HandlerInfo = GroupHandlers[HandlerIndex];
376 Вызывает HandlerInfo.Handler.Emplace<NewGroupHandlerType>(MoveTemp(InPolicy), InComponents...)
377 Записывает в HandlerInfo.ComponentFilter значение MoveTemp(InComponentFilter)
378 Вызывает HandlerInfo.ComponentFilter.All({ InComponents... })
380 Объявляет — FEntityGroupingPolicyKey NewPolicyKey{ HandlerIndex };
381 Возвращает NewPolicyKey
```

<a id="sym-1472106"></a>

## UMovieSceneEntityGroupingSystem::AddGrouping

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 388 · function

```
FEntityGroupingPolicyKey UMovieSceneEntityGroupingSystem::AddGrouping(TComponentTypeID<ComponentTypes>...InComponents)
```

AST · строки 388–392

```
390 Объявляет — UE::MovieScene::TTupleGroupingPolicy<ComponentTypes...> TuplePolicy;
391 Возвращает AddGrouping(MoveTemp(TuplePolicy), InComponents...)
```

<a id="sym-1472107"></a>

## UMovieSceneEntityGroupingSystem::RemoveGrouping

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 397 · prototype

```
UE_API void UMovieSceneEntityGroupingSystem::RemoveGrouping(FEntityGroupingPolicyKey InPolicyKey)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467973)

Комментарий исходника

```
Remove a previously added grouping policy.
```

<a id="sym-1472108"></a>

## UMovieSceneEntityGroupingSystem::AllocateGroupIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 403 · prototype

```
UE_API int32 UMovieSceneEntityGroupingSystem::AllocateGroupIndex(FEntityGroupingPolicyKey InPolicy)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467966)

Комментарий исходника

```
Allocate a new group index used to uniquely identify a collection of entities that animate the same target.
Group indices are globally unique within this system, regardless of the 'type' of the target.
```

<a id="sym-1472109"></a>

## UMovieSceneEntityGroupingSystem::NumGroups

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 409 · function

```
int32 UMovieSceneEntityGroupingSystem::NumGroups() const
```

Возвращает результат AllocatedGroupIndices.GetMaxIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–412

```
411 Возвращает AllocatedGroupIndices.GetMaxIndex()
```

<a id="sym-1472110"></a>

## UMovieSceneEntityGroupingSystem::FreeEmptyGroups

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 414 · prototype

```
void UMovieSceneEntityGroupingSystem::FreeEmptyGroups()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467967)

<a id="sym-1472111"></a>

## UMovieSceneEntityGroupingSystem::IsRelevantImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 418 · prototype

```
bool UMovieSceneEntityGroupingSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467965)

<a id="sym-1472112"></a>

## UMovieSceneEntityGroupingSystem::OnRun

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 419 · prototype

```
void UMovieSceneEntityGroupingSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467968)

<a id="sym-1472113"></a>

## UMovieSceneEntityGroupingSystem::OnLink

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 420 · prototype

```
void UMovieSceneEntityGroupingSystem::OnLink()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467969)

<a id="sym-1472114"></a>

## UMovieSceneEntityGroupingSystem::OnUnlink

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 421 · prototype

```
void UMovieSceneEntityGroupingSystem::OnUnlink()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467970)

<a id="sym-1472115"></a>

## UMovieSceneEntityGroupingSystem::OnCleanTaggedGarbage

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 422 · prototype

```
void UMovieSceneEntityGroupingSystem::OnCleanTaggedGarbage()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467971)

<a id="sym-1472116"></a>

## UMovieSceneEntityGroupingSystem::ProcessModifiedGroups

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 424 · prototype

```
void UMovieSceneEntityGroupingSystem::ProcessModifiedGroups()
```

Реализация для этой записи пока не установлена.

<a id="sym-1472117"></a>

## UMovieSceneEntityGroupingSystem::OnObjectsReplaced

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityGroupingSystem.h, строка 427 · prototype

```
void UMovieSceneEntityGroupingSystem::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467972)

<a id="sym-1472118"></a>

## UE::MovieScene::FComponentMask::FComponentMask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 41 · function

```
UE::MovieScene::FComponentMask::FComponentMask()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1472119"></a>

## UE::MovieScene::FComponentMask::FComponentMask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 43 · function

```
UE::MovieScene::FComponentMask::FComponentMask(bool bValue,int32 InNum)
```

AST · строки 43–45

```
44 Инициализирует — : Bits(bValue, InNum)
45 Пустое тело функции.
```

<a id="sym-1472120"></a>

## UE::MovieScene::FComponentMask::FComponentMask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 47 · function

```
UE::MovieScene::FComponentMask::FComponentMask(std::initializer_list<FComponentTypeID> InComponentTypes)
```

Передаёт управление SetAll с аргументами InComponentTypes. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает SetAll(InComponentTypes)
```

<a id="sym-1472121"></a>

## UE::MovieScene::FComponentMask::operator []

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 52 · prototype

```
FBitReference UE::MovieScene::FComponentMask::operator [](FComponentTypeID ComponentType)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472188)

<a id="sym-1472122"></a>

## UE::MovieScene::FComponentMask::operator []

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 54 · prototype

```
FConstBitReference UE::MovieScene::FComponentMask::operator [](FComponentTypeID ComponentType) const
```

[Разбор связанной реализации](symbols-1473.md#sym-1472189)

<a id="sym-1472123"></a>

## UE::MovieScene::FComponentMask::Iterate

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 56 · function

```
FComponentMaskIterator UE::MovieScene::FComponentMask::Iterate() const
```

Возвращает результат FComponentMaskIterator с аргументами Bits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает FComponentMaskIterator(Bits)
```

<a id="sym-1472124"></a>

## UE::MovieScene::GetTypeHash

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 61 · function

```
uint32 UE::MovieScene::GetTypeHash(const FComponentMask & Mask)
```

Возвращает результат GetTypeHash с аргументами Mask.Bits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает GetTypeHash(Mask.Bits)
```

<a id="sym-1472125"></a>

## UE::MovieScene::operator ==

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 66 · function

```
bool UE::MovieScene::operator ==(const FComponentMask & A,const FComponentMask & B)
```

Результат определяет оператор == для левого операнда A.Bits и правого операнда B.Bits.

AST · строки 66–69

```
68 Возвращает A.Bits == B.Bits
```

<a id="sym-1472126"></a>

## UE::MovieScene::FComponentMask::CompareSetBits

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 71 · function

```
bool UE::MovieScene::FComponentMask::CompareSetBits(const FComponentMask & Other) const
```

Возвращает результат Bits.CompareSetBits с аргументами Other.Bits, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает Bits.CompareSetBits(Other.Bits, false)
```

<a id="sym-1472127"></a>

## UE::MovieScene::FComponentMask::CombineWithBitwiseOR

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 76 · function

```
FComponentMask & UE::MovieScene::FComponentMask::CombineWithBitwiseOR(const FComponentMask & Other,EBitwiseOperatorFlags InFlags)
```

Границы Ctags · строки 76–80

```
78 Вызывает Bits.CombineWithBitwiseOR(Other.Bits, InFlags)
79 Возвращает *this
```

<a id="sym-1472128"></a>

## UE::MovieScene::FComponentMask::CombineWithBitwiseXOR

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 82 · function

```
FComponentMask & UE::MovieScene::FComponentMask::CombineWithBitwiseXOR(const FComponentMask & Other,EBitwiseOperatorFlags InFlags)
```

Границы Ctags · строки 82–86

```
84 Вызывает Bits.CombineWithBitwiseXOR(Other.Bits, InFlags)
85 Возвращает *this
```

<a id="sym-1472129"></a>

## UE::MovieScene::FComponentMask::CombineWithBitwiseAND

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 88 · function

```
FComponentMask & UE::MovieScene::FComponentMask::CombineWithBitwiseAND(const FComponentMask & Other,EBitwiseOperatorFlags InFlags)
```

Границы Ctags · строки 88–92

```
90 Вызывает Bits.CombineWithBitwiseAND(Other.Bits, InFlags)
91 Возвращает *this
```

<a id="sym-1472130"></a>

## UE::MovieScene::FComponentMask::BitwiseAND

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 94 · function

```
FComponentMask UE::MovieScene::FComponentMask::BitwiseAND(const FComponentMask & A,const FComponentMask & B,EBitwiseOperatorFlags InFlags)
```

AST · строки 94–99

```
96 Объявляет — FComponentMask Result;
97 Записывает в Result.Bits значение TBitArray<FComponentMaskAllocator>::BitwiseAND(A.Bits, B.Bits, InFlags)
98 Возвращает Result
```

<a id="sym-1472131"></a>

## UE::MovieScene::FComponentMask::BitwiseOR

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 101 · function

```
FComponentMask UE::MovieScene::FComponentMask::BitwiseOR(const FComponentMask & A,const FComponentMask & B,EBitwiseOperatorFlags InFlags)
```

AST · строки 101–106

```
103 Объявляет — FComponentMask Result;
104 Записывает в Result.Bits значение TBitArray<FComponentMaskAllocator>::BitwiseOR(A.Bits, B.Bits, InFlags)
105 Возвращает Result
```

<a id="sym-1472132"></a>

## UE::MovieScene::FComponentMask::BitwiseXOR

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 108 · function

```
FComponentMask UE::MovieScene::FComponentMask::BitwiseXOR(const FComponentMask & A,const FComponentMask & B,EBitwiseOperatorFlags InFlags)
```

AST · строки 108–113

```
110 Объявляет — FComponentMask Result;
111 Записывает в Result.Bits значение TBitArray<FComponentMaskAllocator>::BitwiseXOR(A.Bits, B.Bits, InFlags)
112 Возвращает Result
```

<a id="sym-1472133"></a>

## UE::MovieScene::FComponentMask::BitwiseNOT

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 115 · function

```
FComponentMask UE::MovieScene::FComponentMask::BitwiseNOT(const FComponentMask & A)
```

AST · строки 115–120

```
117 Объявляет — FComponentMask Result = A;
118 Вызывает Result.Bits.BitwiseNOT()
119 Возвращает Result
```

<a id="sym-1472134"></a>

## UE::MovieScene::FComponentMask::BitwiseNOT

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 122 · function

```
void UE::MovieScene::FComponentMask::BitwiseNOT()
```

Передаёт управление Bits.BitwiseNOT без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает Bits.BitwiseNOT()
```

<a id="sym-1472135"></a>

## UE::MovieScene::FComponentMask::Contains

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 127 · prototype

```
bool UE::MovieScene::FComponentMask::Contains(FComponentTypeID InComponentType) const
```

[Разбор связанной реализации](symbols-1473.md#sym-1472190)

<a id="sym-1472136"></a>

## UE::MovieScene::FComponentMask::ContainsAll

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 128 · prototype

```
bool UE::MovieScene::FComponentMask::ContainsAll(const FComponentMask & InComponentMask) const
```

[Разбор связанной реализации](symbols-1473.md#sym-1472191)

<a id="sym-1472137"></a>

## UE::MovieScene::FComponentMask::ContainsAny

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 129 · prototype

```
bool UE::MovieScene::FComponentMask::ContainsAny(const FComponentMask & InComponentMask) const
```

[Разбор связанной реализации](symbols-1473.md#sym-1472192)

<a id="sym-1472138"></a>

## UE::MovieScene::FComponentMask::Set

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 131 · prototype

```
void UE::MovieScene::FComponentMask::Set(FComponentTypeID InComponentType)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472193)

<a id="sym-1472139"></a>

## UE::MovieScene::FComponentMask::SetAll

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 132 · prototype

```
void UE::MovieScene::FComponentMask::SetAll(std::initializer_list<FComponentTypeID> InComponentTypes)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472194)

<a id="sym-1472140"></a>

## UE::MovieScene::FComponentMask::SetAllLenient

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 133 · prototype

```
void UE::MovieScene::FComponentMask::SetAllLenient(std::initializer_list<FComponentTypeID> InComponentTypes)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472195)

<a id="sym-1472141"></a>

## UE::MovieScene::FComponentMask::Remove

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 135 · prototype

```
void UE::MovieScene::FComponentMask::Remove(FComponentTypeID InComponentType)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472196)

<a id="sym-1472142"></a>

## UE::MovieScene::FComponentMask::First

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 140 · prototype

```
FComponentTypeID UE::MovieScene::FComponentMask::First() const
```

[Разбор связанной реализации](symbols-1473.md#sym-1472197)

Комментарий исходника

```
Find the first component type ID in this mask, or Invalid if the mask is empty.
```

<a id="sym-1472143"></a>

## UE::MovieScene::FComponentMask::Reset

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 142 · function

```
void UE::MovieScene::FComponentMask::Reset()
```

Передаёт управление Bits.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает Bits.Reset()
```

<a id="sym-1472144"></a>

## UE::MovieScene::FComponentMask::Num

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 147 · function

```
int32 UE::MovieScene::FComponentMask::Num() const
```

Возвращает результат Bits.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает Bits.Num()
```

<a id="sym-1472145"></a>

## UE::MovieScene::FComponentMask::Find

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 152 · function

```
int32 UE::MovieScene::FComponentMask::Find(bool bValue) const
```

Возвращает результат Bits.Find с аргументами bValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает Bits.Find(bValue)
```

<a id="sym-1472146"></a>

## UE::MovieScene::FComponentMask::NumComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 157 · function

```
int32 UE::MovieScene::FComponentMask::NumComponents() const
```

Возвращает результат Bits.CountSetBits без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает Bits.CountSetBits()
```

<a id="sym-1472147"></a>

## UE::MovieScene::FComponentMask::PadToNum

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 162 · function

```
void UE::MovieScene::FComponentMask::PadToNum(int32 Num,bool bPadValue)
```

Передаёт управление Bits.PadToNum с аргументами Num, bPadValue. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает Bits.PadToNum(Num, bPadValue)
```

<a id="sym-1472148"></a>

## UE::MovieScene::FComponentTypeID::FComponentTypeID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 175 · function

```
UE::MovieScene::FComponentTypeID::FComponentTypeID()
```

AST · строки 175–177

```
176 Инициализирует — : Value(INVALID)
177 Пустое тело функции.
```

<a id="sym-1472149"></a>

## UE::MovieScene::FComponentTypeID::Invalid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 179 · function

```
FComponentTypeID UE::MovieScene::FComponentTypeID::Invalid()
```

Возвращает результат FComponentTypeID с аргументами INVALID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает FComponentTypeID(INVALID)
```

<a id="sym-1472150"></a>

## UE::MovieScene::FComponentTypeID::FromBitIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 184 · function

```
FComponentTypeID UE::MovieScene::FComponentTypeID::FromBitIndex(int32 BitIndex)
```

AST · строки 184–188

```
186 Вызывает check( (BitIndex & 0xFFFF0000) == 0 )
187 Возвращает FComponentTypeID((uint16)BitIndex)
```

<a id="sym-1472151"></a>

## UE::MovieScene::FComponentTypeID::ReinterpretCast

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 191 · prototype

```
TComponentTypeID<T> UE::MovieScene::FComponentTypeID::ReinterpretCast() const
```

[Разбор связанной реализации](symbols-1473.md#sym-1472198)

<a id="sym-1472152"></a>

## UE::MovieScene::FComponentTypeID::operator bool

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 193 · function

```
UE::MovieScene::FComponentTypeID::operator bool() const
```

Результат определяет оператор != для левого операнда Value и правого операнда INVALID.

Границы Ctags · строки 193–196

```
195 Возвращает Value != INVALID
```

<a id="sym-1472153"></a>

## UE::MovieScene::operator <

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 198 · function

```
bool UE::MovieScene::operator <(FComponentTypeID A,FComponentTypeID B)
```

Результат определяет оператор < для левого операнда A.Value и правого операнда B.Value.

AST · строки 198–201

```
200 Возвращает A.Value < B.Value
```

<a id="sym-1472154"></a>

## UE::MovieScene::operator ==

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 203 · function

```
bool UE::MovieScene::operator ==(FComponentTypeID A,FComponentTypeID B)
```

Результат определяет оператор == для левого операнда A.Value и правого операнда B.Value.

AST · строки 203–206

```
205 Возвращает A.Value == B.Value
```

<a id="sym-1472155"></a>

## UE::MovieScene::operator !=

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 208 · function

```
bool UE::MovieScene::operator !=(FComponentTypeID A,FComponentTypeID B)
```

Результат определяет оператор != для левого операнда A.Value и правого операнда B.Value.

AST · строки 208–211

```
210 Возвращает A.Value != B.Value
```

<a id="sym-1472156"></a>

## UE::MovieScene::GetTypeHash

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 213 · function

```
uint32 UE::MovieScene::GetTypeHash(FComponentTypeID In)
```

AST · строки 213–216

```
215 Возвращает ::GetTypeHash(In.Value)
```

<a id="sym-1472157"></a>

## UE::MovieScene::FComponentTypeID::BitIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 218 · function

```
int32 UE::MovieScene::FComponentTypeID::BitIndex() const
```

AST · строки 218–221

```
220 Возвращает Value
```

<a id="sym-1472158"></a>

## UE::MovieScene::operator |

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 223 · function

```
FComponentMask UE::MovieScene::operator |(FComponentTypeID A,FComponentTypeID B)
```

AST · строки 223–231

```
225 Вызывает check(A.Value != INVALID && B.Value != INVALID)
227 Объявляет — FComponentMask Mask;
228 Вызывает Mask.Set(A)
229 Вызывает Mask.Set(B)
230 Возвращает Mask
```

<a id="sym-1472159"></a>

## UE::MovieScene::operator |

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 233 · function

```
FComponentMask & UE::MovieScene::operator |(FComponentMask & A,FComponentTypeID B)
```

Границы Ctags · строки 233–238

```
235 Вызывает check(B.Value != INVALID)
236 Вызывает A.Set(B)
237 Возвращает A
```

<a id="sym-1472160"></a>

## UE::MovieScene::FComponentTypeID::FComponentTypeID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 242 · function

```
UE::MovieScene::FComponentTypeID::FComponentTypeID(uint16 InValue)
```

AST · строки 242–244

```
243 Инициализирует — : Value(InValue)
244 Пустое тело функции.
```

<a id="sym-1472161"></a>

## UE::MovieScene::FComponentTypeIDFilter::FComponentTypeIDFilter

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 252 · function

```
UE::MovieScene::FComponentTypeIDFilter::FComponentTypeIDFilter()
```

AST · строки 252–255

```
253 Инициализирует — : Value(INVALID) , PassFlag(false)
255 Пустое тело функции.
```

<a id="sym-1472162"></a>

## UE::MovieScene::FComponentTypeIDFilter::FComponentTypeIDFilter

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 257 · function

```
UE::MovieScene::FComponentTypeIDFilter::FComponentTypeIDFilter(FComponentTypeID InComponentType,bool bInPassFlag)
```

AST · строки 257–261

```
258 Инициализирует — : Value(InComponentType ? uint16(InComponentType.BitIndex()) : INVALID) , PassFlag(bInPassFlag)
260 Пустое тело функции.
```

<a id="sym-1472163"></a>

## UE::MovieScene::FComponentTypeIDFilter::Passes

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 263 · prototype

```
bool UE::MovieScene::FComponentTypeIDFilter::Passes(const FComponentMask & Type) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467975)

<a id="sym-1472164"></a>

## UE::MovieScene::FComponentTypeIDFilter::GetComponentType

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 265 · function

```
FComponentTypeID UE::MovieScene::FComponentTypeIDFilter::GetComponentType() const
```

AST · строки 265–272

```
267 Если (Value == INVALID)
269   Возвращает FComponentTypeID()
271 Возвращает FComponentTypeID::FromBitIndex(Value)
```

<a id="sym-1472165"></a>

## UE::MovieScene::TComponentTypeID::TComponentTypeID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 286 · function

```
UE::MovieScene::TComponentTypeID::TComponentTypeID()
```

AST · строки 286–287

```
287 Пустое тело функции.
```

<a id="sym-1472166"></a>

## UE::MovieScene::TComponentTypeID::FromBitIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 289 · function

```
TComponentTypeID UE::MovieScene::TComponentTypeID::FromBitIndex(int32 BitIndex)
```

AST · строки 289–293

```
291 Вызывает check( (BitIndex & 0xFFFF0000) == 0 )
292 Возвращает TComponentTypeID(static_cast<uint16>(BitIndex))
```

<a id="sym-1472167"></a>

## UE::MovieScene::TComponentTypeID::TComponentTypeID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 296 · function

```
UE::MovieScene::TComponentTypeID::TComponentTypeID(uint16 InValue)
```

AST · строки 296–298

```
297 Инициализирует — : FComponentTypeID(InValue)
298 Пустое тело функции.
```

<a id="sym-1472168"></a>

## UE::MovieScene::FMovieSceneEntityID::FMovieSceneEntityID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 303 · function

```
UE::MovieScene::FMovieSceneEntityID::FMovieSceneEntityID()
```

AST · строки 303–305

```
304 Инициализирует — : Value(INVALID)
305 Пустое тело функции.
```

<a id="sym-1472169"></a>

## UE::MovieScene::FMovieSceneEntityID::operator bool

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 307 · function

```
UE::MovieScene::FMovieSceneEntityID::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 307–310

```
309 Возвращает IsValid()
```

<a id="sym-1472170"></a>

## UE::MovieScene::operator ==

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 312 · function

```
bool UE::MovieScene::operator ==(FMovieSceneEntityID A,FMovieSceneEntityID B)
```

Результат определяет оператор == для левого операнда A.Value и правого операнда B.Value.

AST · строки 312–315

```
314 Возвращает A.Value == B.Value
```

<a id="sym-1472171"></a>

## UE::MovieScene::operator !=

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 317 · function

```
bool UE::MovieScene::operator !=(FMovieSceneEntityID A,FMovieSceneEntityID B)
```

Результат определяет оператор != для левого операнда A.Value и правого операнда B.Value.

AST · строки 317–320

```
319 Возвращает A.Value != B.Value
```

<a id="sym-1472172"></a>

## UE::MovieScene::operator <

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 322 · function

```
bool UE::MovieScene::operator <(FMovieSceneEntityID A,FMovieSceneEntityID B)
```

Результат определяет оператор < для левого операнда A.Value и правого операнда B.Value.

AST · строки 322–325

```
324 Возвращает A.Value < B.Value
```

<a id="sym-1472173"></a>

## UE::MovieScene::GetTypeHash

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 327 · function

```
uint32 UE::MovieScene::GetTypeHash(FMovieSceneEntityID In)
```

AST · строки 327–330

```
329 Возвращает ::GetTypeHash(In.Value)
```

<a id="sym-1472174"></a>

## UE::MovieScene::FMovieSceneEntityID::Max

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 332 · function

```
FMovieSceneEntityID UE::MovieScene::FMovieSceneEntityID::Max()
```

AST · строки 332–335

```
334 Возвращает FMovieSceneEntityID((uint16)-2)
```

<a id="sym-1472175"></a>

## UE::MovieScene::FMovieSceneEntityID::FromIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 337 · function

```
FMovieSceneEntityID UE::MovieScene::FMovieSceneEntityID::FromIndex(int32 Index)
```

AST · строки 337–341

```
339 Вызывает check( (Index & 0xFFFF0000) == 0 )
340 Возвращает FMovieSceneEntityID((uint16)Index)
```

<a id="sym-1472176"></a>

## UE::MovieScene::FMovieSceneEntityID::Invalid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 343 · function

```
FMovieSceneEntityID UE::MovieScene::FMovieSceneEntityID::Invalid()
```

Возвращает результат FMovieSceneEntityID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–346

```
345 Возвращает FMovieSceneEntityID()
```

<a id="sym-1472177"></a>

## UE::MovieScene::FMovieSceneEntityID::AsIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 348 · function

```
int32 UE::MovieScene::FMovieSceneEntityID::AsIndex() const
```

AST · строки 348–351

```
350 Возвращает Value
```

<a id="sym-1472178"></a>

## UE::MovieScene::FMovieSceneEntityID::IsValid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 353 · function

```
bool UE::MovieScene::FMovieSceneEntityID::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда INVALID.

AST · строки 353–356

```
355 Возвращает Value != INVALID
```

<a id="sym-1472179"></a>

## UE::MovieScene::FMovieSceneEntityID::FMovieSceneEntityID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 360 · function

```
UE::MovieScene::FMovieSceneEntityID::FMovieSceneEntityID(uint16 SpecifiedValue)
```

AST · строки 360–362

```
361 Инициализирует — : Value(SpecifiedValue)
362 Пустое тело функции.
```

<a id="sym-1472180"></a>

## UE::MovieScene::FEntityHandle::FEntityHandle

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 372 · function

```
UE::MovieScene::FEntityHandle::FEntityHandle()
```

AST · строки 372–374

```
373 Инициализирует — : HandleGeneration(0)
374 Пустое тело функции.
```

<a id="sym-1472181"></a>

## UE::MovieScene::FEntityHandle::IsEmpty

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 376 · function

```
bool UE::MovieScene::FEntityHandle::IsEmpty() const
```

AST · строки 376–379

```
378 Возвращает ID.IsValid() == false
```

<a id="sym-1472182"></a>

## UE::MovieScene::FEntityHandle::IsValid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 381 · prototype

```
bool UE::MovieScene::FEntityHandle::IsValid(const FEntityManager &) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467974)

<a id="sym-1472183"></a>

## UE::MovieScene::operator <

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 383 · function

```
bool UE::MovieScene::operator <(FEntityHandle A,FEntityHandle B)
```

AST · строки 383–390

```
385 Если (A.ID == B.ID)
387   Возвращает A.HandleGeneration < B.HandleGeneration
389 Возвращает A.ID < B.ID
```

<a id="sym-1472184"></a>

## UE::MovieScene::operator ==

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 392 · function

```
bool UE::MovieScene::operator ==(FEntityHandle A,FEntityHandle B)
```

AST · строки 392–395

```
394 Возвращает A.ID == B.ID && A.HandleGeneration == B.HandleGeneration
```

<a id="sym-1472185"></a>

## UE::MovieScene::GetTypeHash

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 397 · function

```
uint32 UE::MovieScene::GetTypeHash(FEntityHandle In)
```

Возвращает результат GetTypeHash с аргументами In.ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–400

```
399 Возвращает GetTypeHash(In.ID)
```

<a id="sym-1472186"></a>

## UE::MovieScene::FEntityHandle::GetEntityID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 402 · function

```
FMovieSceneEntityID UE::MovieScene::FEntityHandle::GetEntityID() const
```

AST · строки 402–405

```
404 Возвращает ID
```

<a id="sym-1472187"></a>

## UE::MovieScene::FEntityHandle::FEntityHandle

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 409 · function

```
UE::MovieScene::FEntityHandle::FEntityHandle(FMovieSceneEntityID InEntityID,uint32 InHandleGeneration)
```

AST · строки 409–411

```
410 Инициализирует — : HandleGeneration(InHandleGeneration), ID(InEntityID)
411 Пустое тело функции.
```

<a id="sym-1472188"></a>

## UE::MovieScene::FComponentMask::operator []

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 419 · function

```
FBitReference UE::MovieScene::FComponentMask::operator [](FComponentTypeID ComponentType)
```

AST · строки 419–422

```
421 Возвращает Bits[ComponentType.BitIndex()]
```

<a id="sym-1472189"></a>

## UE::MovieScene::FComponentMask::operator []

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 424 · function

```
FConstBitReference UE::MovieScene::FComponentMask::operator [](FComponentTypeID ComponentType) const
```

AST · строки 424–427

```
426 Возвращает Bits[ComponentType.BitIndex()]
```

<a id="sym-1472190"></a>

## UE::MovieScene::FComponentMask::Contains

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 429 · function

```
bool UE::MovieScene::FComponentMask::Contains(FComponentTypeID InComponentType) const
```

AST · строки 429–432

```
431 Возвращает InComponentType && Bits.IsValidIndex(InComponentType.BitIndex()) && Bits[InComponentType.BitIndex()] == true
```

<a id="sym-1472191"></a>

## UE::MovieScene::FComponentMask::ContainsAll

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 434 · function

```
bool UE::MovieScene::FComponentMask::ContainsAll(const FComponentMask & InComponentMask) const
```

AST · строки 434–437

```
436 Возвращает FComponentMask::BitwiseAND(*this, InComponentMask, EBitwiseOperatorFlags::MinSize).CompareSetBits(InComponentMask)
```

<a id="sym-1472192"></a>

## UE::MovieScene::FComponentMask::ContainsAny

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 439 · function

```
bool UE::MovieScene::FComponentMask::ContainsAny(const FComponentMask & InComponentMask) const
```

AST · строки 439–442

```
441 Возвращает FComponentMask::BitwiseAND(*this, InComponentMask, EBitwiseOperatorFlags::MinSize).Find(true) != INDEX_NONE
```

<a id="sym-1472193"></a>

## UE::MovieScene::FComponentMask::Set

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 444 · function

```
void UE::MovieScene::FComponentMask::Set(FComponentTypeID InComponentType)
```

AST · строки 444–452

```
446 Вызывает checkSlow(InComponentType)
448 Объявляет — const int32 BitIndex = InComponentType.BitIndex();
450 Вызывает Bits.PadToNum(BitIndex + 1, false)
451 Записывает в Bits[BitIndex] значение true
```

<a id="sym-1472194"></a>

## UE::MovieScene::FComponentMask::SetAll

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 454 · function

```
void UE::MovieScene::FComponentMask::SetAll(std::initializer_list<FComponentTypeID> InComponentTypes)
```

AST · строки 454–465

```
456 Перебор — for (FComponentTypeID ComponentType : InComponentTypes)
458   Вызывает checkSlow(ComponentType)
460   Объявляет — const int32 BitIndex = ComponentType.BitIndex();
462   Вызывает Bits.PadToNum(BitIndex + 1, false)
463   Записывает в Bits[BitIndex] значение true
```

<a id="sym-1472195"></a>

## UE::MovieScene::FComponentMask::SetAllLenient

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 467 · function

```
void UE::MovieScene::FComponentMask::SetAllLenient(std::initializer_list<FComponentTypeID> InComponentTypes)
```

AST · строки 467–479

```
469 Перебор — for (FComponentTypeID ComponentType : InComponentTypes)
471   Если (ComponentType)
473     Объявляет — const int32 BitIndex = ComponentType.BitIndex();
475     Вызывает Bits.PadToNum(BitIndex + 1, false)
476     Записывает в Bits[BitIndex] значение true
```

<a id="sym-1472196"></a>

## UE::MovieScene::FComponentMask::Remove

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 481 · function

```
void UE::MovieScene::FComponentMask::Remove(FComponentTypeID InComponentType)
```

AST · строки 481–488

```
483 Вызывает checkSlow(InComponentType)
484 Если (Bits.Num() > InComponentType.BitIndex())
486   Записывает в Bits[InComponentType.BitIndex()] значение false
```

<a id="sym-1472197"></a>

## UE::MovieScene::FComponentMask::First

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 490 · function

```
FComponentTypeID UE::MovieScene::FComponentMask::First() const
```

AST · строки 490–498

```
492 Объявляет — const int32 FirstBit = Bits.Find(true);
493 Если (FirstBit != INDEX_NONE)
495   Возвращает FComponentTypeID::FromBitIndex(FirstBit)
497 Возвращает FComponentTypeID::Invalid()
```

<a id="sym-1472198"></a>

## UE::MovieScene::FComponentTypeID::ReinterpretCast

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityIDs.h, строка 501 · function

```
TComponentTypeID<T> UE::MovieScene::FComponentTypeID::ReinterpretCast() const
```

AST · строки 501–504

```
503 Возвращает TComponentTypeID<T>::FromBitIndex(BitIndex())
```

<a id="sym-1472199"></a>

## UMovieSceneEntityInstantiatorSystem::UMovieSceneEntityInstantiatorSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityInstantiatorSystem.h, строка 26 · prototype

```
UMovieSceneEntityInstantiatorSystem::UMovieSceneEntityInstantiatorSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467976)

<a id="sym-1472200"></a>

## UMovieSceneEntityInstantiatorSystem::UnlinkStaleObjectBindings

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityInstantiatorSystem.h, строка 28 · prototype

```
void UMovieSceneEntityInstantiatorSystem::UnlinkStaleObjectBindings(UE::MovieScene::TComponentTypeID<FGuid> BindingType)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467977)

<a id="sym-1472201"></a>

## UMovieSceneEntityInstantiatorSystem::UnlinkStaleObjectBindings

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityInstantiatorSystem.h, строка 29 · prototype

```
void UMovieSceneEntityInstantiatorSystem::UnlinkStaleObjectBindings(UE::MovieScene::TComponentTypeID<FMovieSceneObjectBindingID> BindingType)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467979)

<a id="sym-1472202"></a>

## UE::MovieScene::FEntityLedger::UpdateEntities

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityLedger.h, строка 40 · prototype

```
void UE::MovieScene::FEntityLedger::UpdateEntities(UMovieSceneEntitySystemLinker * Linker,const FEntityImportSequenceParams & ImportParams,const FMovieSceneEntityComponentField * EntityField,const FMovieSceneEvaluationFieldEntitySet & NewEntities)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467981)

<a id="sym-1472203"></a>

## UE::MovieScene::FEntityLedger::UpdateEntities

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityLedger.h, строка 52 · prototype

```
void UE::MovieScene::FEntityLedger::UpdateEntities(UMovieSceneEntitySystemLinker * Linker,const FEntityImportSequenceParams & ImportParams,const FMovieSceneEntityComponentField * EntityField,const FMovieSceneEvaluationFieldEntitySet & NewEntities,FMovieSceneEvaluationFieldEntitySet & OutPerTickConditionalEntities,TMap<uint32,bool> & ConditionResultCache)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467982)

Комментарий исходника

```
To be called any time this ledger's instance is to be evaluated with a different set of entities - updates the set of entities that are required for the current evaluation environment

@param Linker					The linker that owns this ledger
@param ImportParams				Basis for import parameters
@param EntityField				Possibly null if NewEntities is empty- an entity field containing structural information about the sequence
@param NewEntities				A set specifying all the entities required for the next evaluation. Specifying an empty set will unlink all existing entities.
@param OutConditionalEntities    Output set returning conditional entities that require re-evaluating in between full updates.
@param ConditionResultCache      Cache of previous condition results, to be used and potentially modified during any condition checking in updating entities.
```

<a id="sym-1472204"></a>

## UE::MovieScene::FEntityLedger::UpdateOneShotEntities

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityLedger.h, строка 56 · prototype

```
void UE::MovieScene::FEntityLedger::UpdateOneShotEntities(UMovieSceneEntitySystemLinker * Linker,const FEntityImportSequenceParams & ImportParams,const FMovieSceneEntityComponentField * EntityField,const FMovieSceneEvaluationFieldEntitySet & NewEntities)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467983)

<a id="sym-1472205"></a>

## UE::MovieScene::FEntityLedger::UpdateOneShotEntities

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityLedger.h, строка 67 · prototype

```
void UE::MovieScene::FEntityLedger::UpdateOneShotEntities(UMovieSceneEntitySystemLinker * Linker,const FEntityImportSequenceParams & ImportParams,const FMovieSceneEntityComponentField * EntityField,const FMovieSceneEvaluationFieldEntitySet & NewEntities,TMap<uint32,bool> & ConditionResultCache)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467984)

Комментарий исходника

```
Update any one-shot entities for the current frame

@param Linker         The linker that owns this ledger
@param ImportParams   Basis for import parameters
@param EntityField    Possibly null if NewEntities is empty- an entity field containing structural information about the sequence
@param NewEntities    A set specifying all the entities required for the next evaluation. Specifying an empty set will unlink all existing entities.
@param ConditionResultCache      Cache of previous condition results, to be used and potentially modified during any condition checking in updating entities.
```

<a id="sym-1472206"></a>

## UE::MovieScene::FEntityLedger::UpdateConditionalEntities

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityLedger.h, строка 77 · prototype

```
void UE::MovieScene::FEntityLedger::UpdateConditionalEntities(UMovieSceneEntitySystemLinker * Linker,const FEntityImportSequenceParams & ImportParams,const FMovieSceneEntityComponentField * EntityField,const FMovieSceneEvaluationFieldEntitySet & ConditionalEntities)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467985)

Комментарий исходника

```
Update any conditional entities for the current frame

@param Linker				The linker that owns this ledger
@param ImportParams			Basis for import parameters
@param EntityField			Possibly null if NewEntities is empty- an entity field containing structural information about the sequence
@param ConditionalEntities   A set specifying any conditional entities that need to be checked again and possibly imported or removed.
```

<a id="sym-1472207"></a>

## UE::MovieScene::FEntityLedger::Invalidate

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityLedger.h, строка 82 · prototype

```
void UE::MovieScene::FEntityLedger::Invalidate()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467986)

Комментарий исходника

```
Invalidate any and all entities that are currently being tracked, causing new linker entities to be created on the next evaluation, and ones to become unlinked (preserving any components with the preserve flag)
```

<a id="sym-1472208"></a>

## UE::MovieScene::FEntityLedger::IsInvalidated

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityLedger.h, строка 87 · function

```
bool UE::MovieScene::FEntityLedger::IsInvalidated() const
```

AST · строки 87–87

```
87 Возвращает bInvalidated
```

<a id="sym-1472209"></a>

## UE::MovieScene::FEntityLedger::IsEmpty

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityLedger.h, строка 94 · prototype

```
bool UE::MovieScene::FEntityLedger::IsEmpty() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467987)

Комментарий исходника

```
Check whether this ledger contains any information at all (ie is tracking any global entities, even if it has not created any linker entities for them)
```

<a id="sym-1472210"></a>

## UE::MovieScene::FEntityLedger::HasImportedEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityLedger.h, строка 99 · prototype

```
bool UE::MovieScene::FEntityLedger::HasImportedEntity(const FMovieSceneEvaluationFieldEntityKey & EntityKey) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467988)

Комментарий исходника

```
Check whether the specified entity is being tracked by this ledger at all
```

<a id="sym-1472211"></a>

## UE::MovieScene::FEntityLedger::FindImportedEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityLedger.h, строка 104 · prototype

```
FMovieSceneEntityID UE::MovieScene::FEntityLedger::FindImportedEntity(const FMovieSceneEvaluationFieldEntityKey & EntityKey) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467989)

Комментарий исходника

```
Find an imported entity
```

<a id="sym-1472212"></a>

## UE::MovieScene::FEntityLedger::FindImportedEntities

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityLedger.h, строка 109 · prototype

```
void UE::MovieScene::FEntityLedger::FindImportedEntities(TWeakObjectPtr<UObject> EntityOwner,TArray<FMovieSceneEntityID> & OutEntityIDs) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467990)

Комментарий исходника

```
Find imported entities
```

<a id="sym-1472213"></a>

## UE::MovieScene::FEntityLedger::CanImportEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityLedger.h, строка 114 · prototype

```
bool UE::MovieScene::FEntityLedger::CanImportEntity(UMovieSceneEntitySystemLinker * Linker,const FEntityImportSequenceParams & ImportParams,const FMovieSceneEntityComponentField * EntityField,const FMovieSceneEvaluationFieldEntityQuery & Query,FMovieSceneEvaluationFieldEntitySet & OutPerTickConditionalEntities,TMap<uint32,bool> & ConditionResultCache,bool bUpdatingPerTickEntities=false)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467991)

Комментарий исходника

```
Checks to see whether we can currently import the requested entity, evaluating any conditions that may exist first.
```

<a id="sym-1472214"></a>

## UE::MovieScene::FEntityLedger::ImportEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityLedger.h, строка 118 · prototype

```
void UE::MovieScene::FEntityLedger::ImportEntity(UMovieSceneEntitySystemLinker * Linker,const FEntityImportSequenceParams & ImportParams,const FMovieSceneEntityComponentField * EntityField,const FMovieSceneEvaluationFieldEntityQuery & Query)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467992)

<a id="sym-1472215"></a>

## UE::MovieScene::FEntityLedger::ImportEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityLedger.h, строка 129 · prototype

```
void UE::MovieScene::FEntityLedger::ImportEntity(UMovieSceneEntitySystemLinker * Linker,const FEntityImportSequenceParams & ImportParams,const FMovieSceneEntityComponentField * EntityField,const FMovieSceneEvaluationFieldEntityQuery & Query,FMovieSceneEvaluationFieldEntitySet & OutPerTickConditionalEntities,TMap<uint32,bool> & ConditionResultCache)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467993)

Комментарий исходника

```
Indicate that the specified field entity is currently being evaluated

@param Linker         The linker To import into
@param InstanceHandle A handle to the sequence instance that the entity relates to (relating to Linker->GetInstanceRegistry())
@param Entity         The field entity that is being imported
@param OutConditionalEntities    Output set returning conditional entities that require re-evaluating in between full updates.
@param ConditionResultCache      Cache of previous condition results, to be used and potentially modified during any condition checking in updating entities.
```

<a id="sym-1472216"></a>

## UE::MovieScene::FEntityLedger::UnlinkEverything

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityLedger.h, строка 136 · prototype

```
void UE::MovieScene::FEntityLedger::UnlinkEverything(UMovieSceneEntitySystemLinker * Linker,EUnlinkEverythingMode Garbage=EUnlinkEverythingMode::Normal)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467994)

Комментарий исходника

```
Unlink all imported linker entities and their children, whilst maintaining the map of imported entities

@param Linker The linker that owns this ledger
```

<a id="sym-1472217"></a>

## UE::MovieScene::FEntityLedger::UnlinkOneShots

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityLedger.h, строка 144 · prototype

```
void UE::MovieScene::FEntityLedger::UnlinkOneShots(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467995)

Комментарий исходника

```
Unlink all imported one-shot linker entities and their children and clear the list of one shots

@param Linker The linker that owns this ledger
@return A mask representing the changes made to the environment
```

<a id="sym-1472218"></a>

## UE::MovieScene::FEntityLedger::Contains

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityLedger.h, строка 150 · prototype

```
bool UE::MovieScene::FEntityLedger::Contains(UMovieSceneEntitySystemLinker * Linker,const FEntityComponentFilter & Filter) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467998)

Комментарий исходника

```
Check whether any of the entities in this ledger or their children match the specified filter
```

<a id="sym-1472219"></a>

## UE::MovieScene::FEntityLedger::MutateAll

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityLedger.h, строка 155 · prototype

```
void UE::MovieScene::FEntityLedger::MutateAll(UMovieSceneEntitySystemLinker * Linker,const FEntityComponentFilter & Filter,const IMovieScenePerEntityMutation & Mutation) const
```

[Разбор связанной реализации](symbols-1468.md#sym-1468000)

Комментарий исходника

```
Mutate all the entities within this ledger by using the specified filter
```

<a id="sym-1472220"></a>

## UE::MovieScene::FEntityLedger::TagGarbage

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityLedger.h, строка 164 · prototype

```
void UE::MovieScene::FEntityLedger::TagGarbage(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467997)

Комментарий исходника

```
Called in order to tag garbage as NeedsUnlink

@param Linker         The linker that owns this ledger
```

<a id="sym-1472221"></a>

## UE::MovieScene::FEntityLedger::CleanupLinkerEntities

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityLedger.h, строка 171 · prototype

```
void UE::MovieScene::FEntityLedger::CleanupLinkerEntities(const TSet<FMovieSceneEntityID> & LinkerEntities)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467996)

Комментарий исходника

```
Remove linker entity IDs that exist in the specified set since they are no longer valid

@param LinkerEntities Set of entity IDs that have been destroyed
```

<a id="sym-1472222"></a>

## UE::MovieScene::ENUM_CLASS_FLAGS

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 68 · prototype

```
UE::MovieScene::ENUM_CLASS_FLAGS(EEntityRecursion)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1472223"></a>

## UE::MovieScene::FEntityManager::FEntityManager

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 84 · prototype

```
UE::MovieScene::FEntityManager::FEntityManager()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468015)

<a id="sym-1472224"></a>

## UE::MovieScene::FEntityManager::~FEntityManager

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 85 · prototype

```
UE::MovieScene::FEntityManager::~FEntityManager()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468016)

<a id="sym-1472225"></a>

## UE::MovieScene::FEntityManager::FEntityManager

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 87 · prototype

```
UE::MovieScene::FEntityManager::FEntityManager(const FEntityManager &)
```

Явное объявление · строки 87–87

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1472226"></a>

## UE::MovieScene::FEntityManager::operator =

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 88 · prototype

```
void UE::MovieScene::FEntityManager::operator =(const FEntityManager &)
```

Явное объявление · строки 88–88

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1472227"></a>

## UE::MovieScene::FEntityManager::FEntityManager

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 90 · prototype

```
UE::MovieScene::FEntityManager::FEntityManager(FEntityManager &&)
```

Явное объявление · строки 90–90

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1472228"></a>

## UE::MovieScene::FEntityManager::operator =

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 91 · prototype

```
void UE::MovieScene::FEntityManager::operator =(FEntityManager &&)
```

Явное объявление · строки 91–91

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1472229"></a>

## UE::MovieScene::FEntityManager::GetComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 94 · function

```
FComponentRegistry * UE::MovieScene::FEntityManager::GetComponents() const
```

AST · строки 94–97

```
96 Возвращает ComponentRegistry
```

<a id="sym-1472230"></a>

## UE::MovieScene::FEntityManager::SetComponentRegistry

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 99 · function

```
void UE::MovieScene::FEntityManager::SetComponentRegistry(FComponentRegistry * InComponents)
```

Выполняет присваивание ComponentRegistry из InComponents. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–102

```
101 Записывает в ComponentRegistry значение InComponents
```

<a id="sym-1472231"></a>

## UE::MovieScene::FEntityManager::Destroy

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 110 · prototype

```
void UE::MovieScene::FEntityManager::Destroy()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468018)

Комментарий исходника

```
Destroy this entity manager and all the entities and components contained within it, resetting it back to its default state
```

<a id="sym-1472232"></a>

## UE::MovieScene::FEntityManager::AllocateEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 118 · prototype

```
FMovieSceneEntityID UE::MovieScene::FEntityManager::AllocateEntity()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468019)

Комментарий исходника

```
Allocate a new entity with no components

@return A stable ID that relates to this entity. Will remain valid until the entity is freed
```

<a id="sym-1472233"></a>

## UE::MovieScene::FEntityManager::FreeEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 127 · prototype

```
void UE::MovieScene::FEntityManager::FreeEntity(FMovieSceneEntityID EntityID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468029)

Комментарий исходника

```
Free an entity and relinquish its entity ID

@param EntityID  A valid entity ID to free
@return The number of entities released
```

<a id="sym-1472234"></a>

## UE::MovieScene::FEntityManager::FreeEntities

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 137 · prototype

```
int32 UE::MovieScene::FEntityManager::FreeEntities(const FEntityComponentFilter & Filter,TSet<FMovieSceneEntityID> * OutFreedEntities=nullptr)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468030)

Комментарий исходника

```
Free all entities that match the specified filter

@param Filter            A filter that defines the entities to free. Any entity that passes the filter will be destroyed.
@param OutFreedEntities (Optional) A set to populate with all the entities that were freed (including any children)
@return The number of entities released
```

<a id="sym-1472235"></a>

## UE::MovieScene::FEntityManager::FreeEntities

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 147 · prototype

```
int32 UE::MovieScene::FEntityManager::FreeEntities(const FFreeEntityOperation & Operation,TSet<FMovieSceneEntityID> * OutFreedEntities=nullptr)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468031)

Комментарий исходника

```
Free all entities defined by the specified operation

@param Operation        A pre-populated free entity operation definition
@param OutFreedEntities (Optional) A set to populate with all the entities that were freed (including any children)
@return The number of entities released
```

<a id="sym-1472236"></a>

## UE::MovieScene::FEntityManager::AllocateContiguousEntities

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 158 · prototype

```
FEntityDataLocation UE::MovieScene::FEntityManager::AllocateContiguousEntities(const FComponentMask & EntityComponentMask,int32 * InOutNum)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468021)

Комментарий исходника

```
Attempt to allocate a number of entities of the same type contiguously in memory
@note May allocate fewer than the desired number due to allocation capacity constraints. As such, subsequent calls may be required.

@param EntityComponentMask    Defines the components that should exist on the allocated components. Set bits denote allocated components and tags.
@param InOutNum               A valid pointer to the desired number to allocate. Is overwritten with the number that were actually allocated.
@return A structure that points to the first entity that was allocated.
```

<a id="sym-1472237"></a>

## UE::MovieScene::FEntityManager::AllocateEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 167 · prototype

```
FEntityInfo UE::MovieScene::FEntityManager::AllocateEntity(const FComponentMask & EntityComponentMask)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468020)

Комментарий исходника

```
Allocate a single entity with the specified components

@param EntityComponentMask    Defines the components that should exist on the allocated components. Set bits denote allocated components and tags.
@return A structure that points to the allocated entity.
```

<a id="sym-1472238"></a>

## UE::MovieScene::FEntityManager::GetEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 175 · prototype

```
FEntityInfo UE::MovieScene::FEntityManager::GetEntity(FMovieSceneEntityID EntityID) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468022)

Комментарий исходника

```
Retrieve an entity's allocation and component offset from its ID

@return A structure that points to the allocated entity.
```

<a id="sym-1472239"></a>

## UE::MovieScene::FEntityManager::GetEntityHandle

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 183 · prototype

```
FEntityHandle UE::MovieScene::FEntityManager::GetEntityHandle(FMovieSceneEntityID EntityID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468023)

Комментарий исходника

```
Retrieve a handle to an entity

@return A handle that points to the allocated entity.
```

<a id="sym-1472240"></a>

## UE::MovieScene::FEntityManager::IsAllocated

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 192 · function

```
bool UE::MovieScene::FEntityManager::IsAllocated(FMovieSceneEntityID EntityID) const
```

AST · строки 192–195

```
194 Возвращает EntityID && EntityLocations.IsValidIndex(EntityID.AsIndex())
```

<a id="sym-1472241"></a>

## UE::MovieScene::FEntityManager::IsHandleValid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 203 · prototype

```
bool UE::MovieScene::FEntityManager::IsHandleValid(FEntityHandle EntityID) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468024)

Комментарий исходника

```
Check whether the specified entity handle is still valid

@return true if the entity ID is allocated, false otherwise
```

<a id="sym-1472242"></a>

## UE::MovieScene::FEntityManager::ComputeThreadingModel

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 209 · prototype

```
EEntityThreadingModel UE::MovieScene::FEntityManager::ComputeThreadingModel() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468025)

Комментарий исходника

```
Compute and return this entity manager's threading model. Does not change the current cached threading model.
```

<a id="sym-1472243"></a>

## UE::MovieScene::FEntityManager::UpdateThreadingModel

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 215 · prototype

```
void UE::MovieScene::FEntityManager::UpdateThreadingModel()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468027)

Комментарий исходника

```
Compute and store the current threading model.
```

<a id="sym-1472244"></a>

## UE::MovieScene::FEntityManager::GetThreadingModel

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 221 · prototype

```
EEntityThreadingModel UE::MovieScene::FEntityManager::GetThreadingModel() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468026)

Комментарий исходника

```
Get this entitiy manager's current threading model based on the last time UpdateThreadingModel was called.
```

<a id="sym-1472245"></a>

## UE::MovieScene::FEntityManager::AddComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 234 · function

```
void UE::MovieScene::FEntityManager::AddComponent(FMovieSceneEntityID EntityID,TComponentTypeID<T> ComponentTypeID,ValueType && InValue)
```

AST · строки 234–248

```
236 Вызывает AddComponent(EntityID, ComponentTypeID)
238 Объявляет — FEntityInfo Entry = GetEntity(EntityID);
239 Если (Entry.Data.Allocation != nullptr)
241   Объявляет — const FComponentHeader& Header = Entry.Data.Allocation->GetComponentHeaderChecked(ComponentTypeID);
243   Объявляет — FScopedHeaderWriteLock WriteLock(&Header, Entry.Data.Allocation->GetCurrentLockMode(), FEntityAllocationWriteContext::NewAllocation());
245   Объявляет — T* Component = reinterpret_cast<T*>(Header.GetValuePtr(Entry.Data.ComponentOffset));
246   Записывает в *Component значение Forward<ValueType>(InValue)
```

<a id="sym-1472246"></a>

## UE::MovieScene::FEntityManager::AddComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 257 · prototype

```
void UE::MovieScene::FEntityManager::AddComponent(FMovieSceneEntityID EntityID,FComponentTypeID ComponentTypeID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468046)

Комментарий исходника

```
Add the specified component type to an entity. The component value will be default-initialized.

@param EntityID         The ID of the entity to add the component to
@param ComponentTypeID  The ID of the component type to add to the entity
```

<a id="sym-1472247"></a>

## UE::MovieScene::FEntityManager::AddComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 258 · prototype

```
void UE::MovieScene::FEntityManager::AddComponent(FMovieSceneEntityID EntityID,FComponentTypeID ComponentTypeID,EEntityRecursion Recursion)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468048)

<a id="sym-1472248"></a>

## UE::MovieScene::FEntityManager::AddComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 267 · prototype

```
void UE::MovieScene::FEntityManager::AddComponents(FMovieSceneEntityID EntityID,const FComponentMask & EntityComponentMask)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468047)

Комментарий исходника

```
Add the specified components to an entity. Existing components will remain unchanged. New component values will be default-initialized.

@param EntityID             The ID of the entity to add the components to
@param EntityComponentMask  A mask constituting the components that should be added (set bits indicate components to add)
```

<a id="sym-1472249"></a>

## UE::MovieScene::FEntityManager::AddComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 268 · prototype

```
void UE::MovieScene::FEntityManager::AddComponents(FMovieSceneEntityID EntityID,const FComponentMask & EntityComponentMask,EEntityRecursion Recursion)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468050)

<a id="sym-1472250"></a>

## UE::MovieScene::FEntityManager::RemoveComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 277 · prototype

```
void UE::MovieScene::FEntityManager::RemoveComponent(FMovieSceneEntityID EntityID,FComponentTypeID ComponentTypeID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468055)

Комментарий исходника

```
Remove the specified component type from an entity if it exists.

@param EntityID         The ID of the entity to remove the component from
@param ComponentTypeID  The ID of the component type to remove from the entity
```

<a id="sym-1472251"></a>

## UE::MovieScene::FEntityManager::RemoveComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 278 · prototype

```
void UE::MovieScene::FEntityManager::RemoveComponent(FMovieSceneEntityID EntityID,FComponentTypeID ComponentTypeID,EEntityRecursion Recursion)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468057)

<a id="sym-1472252"></a>

## UE::MovieScene::FEntityManager::RemoveComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 287 · prototype

```
void UE::MovieScene::FEntityManager::RemoveComponents(FMovieSceneEntityID EntityID,const FComponentMask & ComponentsToRemove)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468056)

Комментарий исходника

```
Remove the specified components from an entity, if they exist.

@param EntityID             The ID of the entity to remove the components from
@param ComponentsToRemove   A mask constituting the components that should be removed (set bits indicate components to add)
```

<a id="sym-1472253"></a>

## UE::MovieScene::FEntityManager::RemoveComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 288 · prototype

```
void UE::MovieScene::FEntityManager::RemoveComponents(FMovieSceneEntityID EntityID,const FComponentMask & ComponentsToRemove,EEntityRecursion Recursion)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468059)

<a id="sym-1472254"></a>

## UE::MovieScene::FEntityManager::CopyComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 298 · prototype

```
bool UE::MovieScene::FEntityManager::CopyComponent(FMovieSceneEntityID SrcEntityID,FMovieSceneEntityID DstEntityID,FComponentTypeID ComponentTypeID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468061)

Комментарий исходника

```
Copy the specified component type from an entity if it exists.

@param SrcEntityID      The ID of the entity to copy from
@param DstEntityID      The ID of the entity to copy to
@param ComponentTypeID  The ID of the component type to copy. Must exist on SrcEntityID
```

<a id="sym-1472255"></a>

## UE::MovieScene::FEntityManager::CopyComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 308 · prototype

```
void UE::MovieScene::FEntityManager::CopyComponents(FMovieSceneEntityID SrcEntityID,FMovieSceneEntityID DstEntityID,const FComponentMask & ComponentsToCopy)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468062)

Комментарий исходника

```
Copy any and all the specified component types from one entity onto another. Missing components on the source entity are handled gracefully.

@param SrcEntityID      The ID of the entity to copy from
@param DstEntityID      The ID of the entity to copy to
@param ComponentsToCopy  A mask constituting the components that should be copied (set bits indicate components to copy)
```

<a id="sym-1472256"></a>

## UE::MovieScene::FEntityManager::HasComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 317 · prototype

```
bool UE::MovieScene::FEntityManager::HasComponent(FMovieSceneEntityID EntityID,FComponentTypeID ComponentTypeID) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468052)

Комментарий исходника

```
Check whether the specified component has a component of the specified type

@param EntityID             The ID of the entity to check
@param ComponentTypeID      The type of the component that is being tested for
```

<a id="sym-1472257"></a>

## UE::MovieScene::FEntityManager::GetEntityType

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 326 · prototype

```
const FComponentMask & UE::MovieScene::FEntityManager::GetEntityType(FMovieSceneEntityID InEntity) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468053)

Комментарий исходника

```
Retrieve the type mask for this component

@param InEntity  The ID of the entity
@return The type mask for this entity, or an empty mask if it has no components
```

<a id="sym-1472258"></a>

## UE::MovieScene::FEntityManager::ChangeEntityType

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 335 · prototype

```
void UE::MovieScene::FEntityManager::ChangeEntityType(FMovieSceneEntityID InEntity,const FComponentMask & InNewMask)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468054)

Комментарий исходника

```
Changes the components that exist on an entity to a new mask

@param InEntity   The ID of the entity
@param InNewMask  The new mask of the entity that defines which components it should have
```

<a id="sym-1472259"></a>

## UE::MovieScene::FEntityManager::FilterComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 344 · prototype

```
void UE::MovieScene::FEntityManager::FilterComponents(FMovieSceneEntityID EntityID,const FComponentMask & EntitiesToKeep)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468063)

Комментарий исходника

```
Remove all but the specified components from an entity.

@param EntityID             The ID of the entity to remove the components from
@param EntitiesToKeep       A mask constituting the components that should be kept on the entity
```

<a id="sym-1472260"></a>

## UE::MovieScene::FEntityManager::CombineComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 354 · prototype

```
void UE::MovieScene::FEntityManager::CombineComponents(FMovieSceneEntityID DestinationEntityID,FMovieSceneEntityID SourceEntityID,const FComponentMask * OptionalMask=nullptr)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468064)

Комментарий исходника

```
Combine the components from one entity into another, overwriting any pre-existing component values. Does not free any entities.

@param DestinationEntityID  The ID of the entity to add new components to
@param SourceEntityID       The ID of the entity to copy components from
@param OptionalMask         (Optional) A mask constituting the components that should be copied
```

<a id="sym-1472261"></a>

## UE::MovieScene::FEntityManager::DuplicateEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 363 · prototype

```
FMovieSceneEntityID UE::MovieScene::FEntityManager::DuplicateEntity(FMovieSceneEntityID InOther)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468035)

Комментарий исходника

```
Duplicate an entity, by creating an exact copy with a new ID

@param InOther  The ID of the entity to duplicate
@return An ID to a new entity that has exactly the same combination and value of components as InOther
```

<a id="sym-1472262"></a>

## UE::MovieScene::FEntityManager::OverwriteEntityWithDuplicate

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 372 · prototype

```
void UE::MovieScene::FEntityManager::OverwriteEntityWithDuplicate(FMovieSceneEntityID & InOutEntity,FMovieSceneEntityID InEntityToDuplicate)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468036)

Комментарий исходника

```
Duplicate an entity over the top of an existing entity ID

@param InOutEntity          The ID of the entity to overwrite. Doesn't have to be valid.
@param InEntityToDuplicate  The ID of the entity to duplicate
```

<a id="sym-1472263"></a>

## UE::MovieScene::FEntityManager::DefineInstancedChildInitializer

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 381 · function

```
int32 UE::MovieScene::FEntityManager::DefineInstancedChildInitializer(TInlineValue<FChildEntityInitializer> && InInitializer)
```

AST · строки 381–385

```
383 Вызывает check(InInitializer.IsValid())
384 Возвращает InstancedChildInitializers.Add(MoveTemp(InInitializer))
```

<a id="sym-1472264"></a>

## UE::MovieScene::FEntityManager::InitializeChildAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 390 · prototype

```
void UE::MovieScene::FEntityManager::InitializeChildAllocation(const FComponentMask & ParentType,const FComponentMask & ChildType,const FEntityAllocation * ParentAllocation,TArrayView<const int32> ParentAllocationOffsets,const FEntityRange & InChildEntityRange)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468071)

Комментарий исходника

```
Runs all initializers for the specified parent/child allocation
```

<a id="sym-1472265"></a>

## UE::MovieScene::FEntityManager::DestroyInstancedChildInitializer

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 395 · function

```
void UE::MovieScene::FEntityManager::DestroyInstancedChildInitializer(int32 Index)
```

Передаёт управление InstancedChildInitializers.RemoveAt с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 395–398

```
397 Вызывает InstancedChildInitializers.RemoveAt(Index)
```

<a id="sym-1472266"></a>

## UE::MovieScene::FEntityManager::AddMutualComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 403 · prototype

```
void UE::MovieScene::FEntityManager::AddMutualComponents()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468072)

Комментарий исходника

```
Run through all entities in this entity manager, ensuring that all mutual components exist
```

<a id="sym-1472267"></a>

## UE::MovieScene::FEntityManager::AddMutualComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 408 · prototype

```
void UE::MovieScene::FEntityManager::AddMutualComponents(const FEntityComponentFilter & InFilter)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468073)

Комментарий исходника

```
Run through all entities in this entity manager, ensuring that all mutual components exist for any component types that match the specified filter
```

<a id="sym-1472268"></a>

## UE::MovieScene::FEntityManager::ReadComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 422 · function

```
TComponentLock<TReadOptional<T>> UE::MovieScene::FEntityManager::ReadComponent(FMovieSceneEntityID Entity,TComponentTypeID<T> ComponentTypeID) const
```

AST · строки 422–453

```
424 Вызывает check(Entity)
426 Если (!ComponentTypeID)
428   Возвращает TComponentLock<TReadOptional<T>>()
431 Объявляет — FEntityLocation Location = EntityLocations[Entity.AsIndex()];
432 Если (!Location.IsValid() || !EntityAllocationMasks[Location.GetAllocationIndex()].Contains(ComponentTypeID))
434   Возвращает TComponentLock<TReadOptional<T>>()
437 Объявляет — FEntityAllocation* Allocation = EntityAllocations[Location.GetAllocationIndex()];
438 Объявляет — const int32 ComponentOffset = Location.GetEntryIndexWithinAllocation();
440 Объявляет — EComponentHeaderLockMode LockMode = GetThreadingModel() == EEntityThreadingModel::NoThreading ? EComponentHeaderLockMode::LockFree : EComponentHeaderLockMode::Mutex;
444 Перебор — for (FComponentHeader& Header : Allocation->GetComponentHeaders())
446   Если (Header.ComponentType == ComponentTypeID)
448     Возвращает TComponentLock<TReadOptional<T>>(&Header, LockMode, ComponentOffset)
452 Возвращает TComponentLock<TReadOptional<T>>()
```

<a id="sym-1472269"></a>

## UE::MovieScene::FEntityManager::ReadComponentChecked

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 465 · function

```
T UE::MovieScene::FEntityManager::ReadComponentChecked(FMovieSceneEntityID Entity,TComponentTypeID<T> ComponentTypeID) const
```

AST · строки 465–470

```
467 Объявляет — TComponentLock<TReadOptional<T>> Value = ReadComponent(Entity, ComponentTypeID);
468 Вызывает check(Value)
469 Возвращает *Value
```

<a id="sym-1472270"></a>

## UE::MovieScene::FEntityManager::WriteComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 482 · function

```
TComponentLock<TWriteOptional<T>> UE::MovieScene::FEntityManager::WriteComponent(FMovieSceneEntityID Entity,TComponentTypeID<T> ComponentTypeID)
```

AST · строки 482–513

```
484 Вызывает check(Entity)
486 Если (!ComponentTypeID)
488   Возвращает TComponentLock<TWriteOptional<T>>()
491 Объявляет — FEntityLocation Location = EntityLocations[Entity.AsIndex()];
492 Если (!Location.IsValid() || !EntityAllocationMasks[Location.GetAllocationIndex()].Contains(ComponentTypeID))
494   Возвращает TComponentLock<TWriteOptional<T>>()
497 Объявляет — FEntityAllocation* Allocation = EntityAllocations[Location.GetAllocationIndex()];
498 Объявляет — const int32 ComponentOffset = Location.GetEntryIndexWithinAllocation();
500 Объявляет — EComponentHeaderLockMode LockMode = GetThreadingModel() == EEntityThreadingModel::NoThreading ? EComponentHeaderLockMode::LockFree : EComponentHeaderLockMode::Mutex;
504 Перебор — for (FComponentHeader& Header : Allocation->GetComponentHeaders())
506   Если (Header.ComponentType == ComponentTypeID)
508     Возвращает TComponentLock<TWriteOptional<T>>(&Header, LockMode, FEntityAllocationWriteContext(*this), ComponentOffset)
512 Возвращает TComponentLock<TWriteOptional<T>>()
```

<a id="sym-1472271"></a>

## UE::MovieScene::FEntityManager::WriteComponentChecked

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 525 · function

```
void UE::MovieScene::FEntityManager::WriteComponentChecked(FMovieSceneEntityID Entity,TComponentTypeID<T> ComponentTypeID,ValueType && Value)
```

AST · строки 525–530

```
527 Объявляет — TComponentLock<TWriteOptional<T>> ComponentPtr = WriteComponent(Entity, ComponentTypeID);
528 Вызывает check(ComponentPtr)
529 Записывает в *ComponentPtr значение Forward<ValueType>(Value)
```

<a id="sym-1472272"></a>

## UE::MovieScene::FEntityManager::SetGatherThread

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 534 · function

```
void UE::MovieScene::FEntityManager::SetGatherThread(ENamedThreads::Type InGatherThread)
```

Выполняет присваивание GatherThread из InGatherThread. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 534–537

```
536 Записывает в GatherThread значение InGatherThread
```

<a id="sym-1472273"></a>

## UE::MovieScene::FEntityManager::GetGatherThread

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 539 · function

```
ENamedThreads::Type UE::MovieScene::FEntityManager::GetGatherThread() const
```

AST · строки 539–542

```
541 Возвращает GatherThread
```

<a id="sym-1472274"></a>

## UE::MovieScene::FEntityManager::SetDispatchThread

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 544 · function

```
void UE::MovieScene::FEntityManager::SetDispatchThread(ENamedThreads::Type InDispatchThread)
```

Выполняет присваивание DispatchThread из InDispatchThread. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 544–547

```
546 Записывает в DispatchThread значение InDispatchThread
```

<a id="sym-1472275"></a>

## UE::MovieScene::FEntityManager::GetDispatchThread

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 549 · function

```
ENamedThreads::Type UE::MovieScene::FEntityManager::GetDispatchThread() const
```

AST · строки 549–552

```
551 Возвращает DispatchThread
```

<a id="sym-1472276"></a>

## UE::MovieScene::FEntityManager::Compact

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 557 · prototype

```
void UE::MovieScene::FEntityManager::Compact()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468033)

Комментарий исходника

```
Goes through all entity data and compacts like-for-like allocations into as few allocations as possible, resulting in the optimal data layout
```

<a id="sym-1472277"></a>

## UE::MovieScene::FEntityManager::MutateAll

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 567 · prototype

```
int32 UE::MovieScene::FEntityManager::MutateAll(const FEntityComponentFilter & Filter,const IMovieSceneEntityMutation & Mutation,EMutuallyInclusiveComponentType MutualTypes=EMutuallyInclusiveComponentType::Mandatory)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468065)

Комментарий исходника

```
Efficiently mutate all entities that match a filter. Mutations can add or remove components from batches of entity data.

@param Filter      The filter to match entity allocations against. Only entities that match the filter will be mutated
@param Mutation    Implementation that defines how to mutate the entities that match the filter
@return The number of entities that were mutated, or 0 if none were matched
```

<a id="sym-1472278"></a>

## UE::MovieScene::FEntityManager::MutateConditional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 577 · prototype

```
int32 UE::MovieScene::FEntityManager::MutateConditional(const FEntityComponentFilter & Filter,const IMovieSceneConditionalEntityMutation & Mutation,EMutuallyInclusiveComponentType MutualTypes=EMutuallyInclusiveComponentType::Mandatory)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468066)

Комментарий исходника

```
Efficiently mutate all entities that match a filter. Mutations can add or remove components from batches of entity data.

@param Filter      The filter to match entity allocations against. Only entities that match the filter will be mutated
@param Mutation    Implementation that defines how to mutate the entities that match the filter
@return The number of entities that were mutated, or 0 if none were matched
```

<a id="sym-1472279"></a>

## UE::MovieScene::FEntityManager::TouchEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 587 · prototype

```
void UE::MovieScene::FEntityManager::TouchEntity(FMovieSceneEntityID EntityID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468067)

Комментарий исходника

```
Touch the specified entity, cause the allocation and component serial numbers to be incremented. Will invalidate any transient caches maintained for serial such numbers.
@note Allocation and component serial numbers relate to the entire allocation of entities that this entity resides within. As such, it will invalidate downstream caches
for any cache that relates to the entire allocation

@param EntityID    The ID of the entity to touch.
```

<a id="sym-1472280"></a>

## UE::MovieScene::FEntityManager::AddChild

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 596 · prototype

```
void UE::MovieScene::FEntityManager::AddChild(FMovieSceneEntityID ParentID,FMovieSceneEntityID ChildID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468068)

Комментарий исходника

```
Set up an entity to be a child of another. Child entities will only be cleaned up if their parents are marked Unlink, and TagOrphanedChildren is called

@param ParentID   The ID of the parent
@param ChildID    The ID of the child
```

<a id="sym-1472281"></a>

## UE::MovieScene::FEntityManager::GetImmediateChildren

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 606 · prototype

```
void UE::MovieScene::FEntityManager::GetImmediateChildren(FMovieSceneEntityID ParentID,TArray<FMovieSceneEntityID> & OutChildren) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468069)

Комментарий исходника

```
Retrieve the immediate children of the specified entity
@note: the array will not be emptied by this function - that is the responsibility of the callee, if desired.

@param ParentID    The ID of the parent
@param OutChildren (out) Array to populate with child entities.
```

<a id="sym-1472282"></a>

## UE::MovieScene::FEntityManager::GetChildren_ParentFirst

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 616 · prototype

```
void UE::MovieScene::FEntityManager::GetChildren_ParentFirst(FMovieSceneEntityID ParentID,TArray<FMovieSceneEntityID> & OutChildren) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468070)

Комментарий исходника

```
Retrieve all children, grandchildren etc of the specified entity using a parent first traversal
@note: the array will not be emptied by this function - that is the responsibility of the callee, if desired.

@param ParentID    The ID of the parent
@param OutChildren (out) Array to populate with child entities.
```

<a id="sym-1472283"></a>

## UE::MovieScene::FEntityManager::IterateImmediateChildren

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 627 · function

```
void UE::MovieScene::FEntityManager::IterateImmediateChildren(FMovieSceneEntityID ParentID,IteratorType && Iterator) const
```

AST · строки 627–633

```
629 Цикл — for (auto ChildIt = ParentToChild.CreateConstKeyIterator(ParentID); ChildIt; ++ChildIt)
631   Вызывает Iterator(ChildIt.Value())
```

<a id="sym-1472284"></a>

## UE::MovieScene::FEntityManager::IterateChildren_ParentFirst

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 643 · function

```
void UE::MovieScene::FEntityManager::IterateChildren_ParentFirst(FMovieSceneEntityID ParentID,IteratorType && Iterator) const
```

AST · строки 643–650

```
645 Цикл — for (auto ChildIt = ParentToChild.CreateConstKeyIterator(ParentID); ChildIt; ++ChildIt)
647   Вызывает Iterator(ChildIt.Value())
648   Вызывает IterateChildren_ParentFirst(ChildIt.Value(), Iterator)
```

<a id="sym-1472285"></a>

## UE::MovieScene::FEntityManager::CountMemory

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 662 · prototype

```
void UE::MovieScene::FEntityManager::CountMemory(FArchive & Ar,FMovieSceneEntityID EntityID)
```

Комментарий исходника

```
Run a serialization routine over the specified entity to approximate the memory it is using
@note Does not consider per-allocation overhead such as header sizes and other per-allocation meta-data

@param Ar          The archive to save to. Ar.IsCountingMemory() must be true.
@param EntityID    Identifier for the entity to replace object references within
```

<a id="sym-1472286"></a>

## UE::MovieScene::FEntityManager::FindComponentTypeHandler

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 668 · prototype

```
IComponentTypeHandler * UE::MovieScene::FEntityManager::FindComponentTypeHandler(const FGuid & ComponentGuid)
```

Комментарий исходника

```
Find a component type hander from its registered GUID
```

<a id="sym-1472287"></a>

## UE::MovieScene::FEntityManager::Iterate

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 678 · prototype

```
FEntityAllocationIteratorProxy UE::MovieScene::FEntityManager::Iterate(const FEntityComponentFilter * InFilter) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468037)

Комментарий исходника

```
Iterate through all the allocations that match the specified component filter

@param InFilter (required, non-null) The filter to match allocations against. Filter is copied into the iterator.
@return An iterator object that walks over all allocations matching the filter.
```

<a id="sym-1472288"></a>

## UE::MovieScene::FEntityManager::Contains

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 687 · prototype

```
bool UE::MovieScene::FEntityManager::Contains(const FEntityComponentFilter & InFilter) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468038)

Комментарий исходника

```
Efficiently test whether this entity manager contains any allocations that match the specified filter

@param InFilter The filter to match allocations against.
@return True if the entity manager contains any allocations that match the filter, false otherwise
```

<a id="sym-1472289"></a>

## UE::MovieScene::FEntityManager::ContainsComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 696 · function

```
bool UE::MovieScene::FEntityManager::ContainsComponent(FComponentTypeID ComponentTypeID) const
```

AST · строки 696–699

```
698 Возвращает GetAccumulatedMask().Contains(ComponentTypeID)
```

<a id="sym-1472290"></a>

## UE::MovieScene::FEntityManager::ContainsAnyComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 708 · function

```
bool UE::MovieScene::FEntityManager::ContainsAnyComponent(std::initializer_list<FComponentTypeID> ComponentTypeIDs) const
```

AST · строки 708–712

```
710 Объявляет — const FComponentMask& Mask = GetAccumulatedMask();
711 Возвращает Algo::AnyOf(ComponentTypeIDs, [&Mask](FComponentTypeID In){ return Mask.Contains(In); })
```

<a id="sym-1472291"></a>

## UE::MovieScene::FEntityManager::ContainsAnyComponent::__anon87599b500102

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 711 · function

```
UE::MovieScene::FEntityManager::ContainsAnyComponent::__anon87599b500102(FComponentTypeID In)
```

Лямбда AST · строки 711–711

```
711 Захват лямбды — [&Mask]
711 Возвращает Mask.Contains(In)
```

<a id="sym-1472292"></a>

## UE::MovieScene::FEntityManager::ContainsAnyComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 720 · function

```
bool UE::MovieScene::FEntityManager::ContainsAnyComponent(const FComponentMask & ComponentTypeIDs) const
```

AST · строки 720–724

```
722 Объявляет — const FComponentMask& Mask = GetAccumulatedMask();
723 Возвращает FComponentMask::BitwiseAND(Mask, ComponentTypeIDs, EBitwiseOperatorFlags::MinSize).First() != FComponentTypeID::Invalid()
```

<a id="sym-1472293"></a>

## UE::MovieScene::FEntityManager::ContainsAllComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 733 · function

```
bool UE::MovieScene::FEntityManager::ContainsAllComponents(std::initializer_list<FComponentTypeID> ComponentTypeIDs) const
```

AST · строки 733–737

```
735 Объявляет — const FComponentMask& Mask = GetAccumulatedMask();
736 Возвращает Algo::AllOf(ComponentTypeIDs, [&Mask](FComponentTypeID In){ return Mask.Contains(In); })
```

<a id="sym-1472294"></a>

## UE::MovieScene::FEntityManager::ContainsAllComponents::__anon87599b500202

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 736 · function

```
UE::MovieScene::FEntityManager::ContainsAllComponents::__anon87599b500202(FComponentTypeID In)
```

Лямбда AST · строки 736–736

```
736 Захват лямбды — [&Mask]
736 Возвращает Mask.Contains(In)
```

<a id="sym-1472295"></a>

## UE::MovieScene::FEntityManager::AccumulateMask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 746 · prototype

```
void UE::MovieScene::FEntityManager::AccumulateMask(const FEntityComponentFilter & InFilter,FComponentMask & OutMask) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468039)

Комментарий исходника

```
Accumulate a mask from all entity types that match the specified filter

@param InFilter The filter to match allocations against. Filter is copied into the iterator.
@param OutMask  The mask to receive the binary OR accumulation of all entities that pass the filter
```

<a id="sym-1472296"></a>

## UE::MovieScene::FEntityManager::GetAccumulatedMask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 752 · prototype

```
const FComponentMask & UE::MovieScene::FEntityManager::GetAccumulatedMask() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468028)

Комментарий исходника

```
Retrieve an up-to-date accumulation of all components present on entities in this manager
```

<a id="sym-1472297"></a>

## UE::MovieScene::FEntityManager::EnterIteration

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 761 · prototype

```
void UE::MovieScene::FEntityManager::EnterIteration() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468040)

Комментарий исходника

```
Efficiently test whether this entity manager contains any allocations that match the specified filter

@param InFilter The filter to match allocations against.
@return True if the entity manager contains any allocations that match the filter, false otherwise
```

<a id="sym-1472298"></a>

## UE::MovieScene::FEntityManager::ExitIteration

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 762 · prototype

```
void UE::MovieScene::FEntityManager::ExitIteration() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468041)

<a id="sym-1472299"></a>

## UE::MovieScene::FEntityManager::CheckCanChangeStructure

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 764 · function

```
void UE::MovieScene::FEntityManager::CheckCanChangeStructure() const
```

AST · строки 764–768

```
766 Вызывает checkf(IterationCount.Load(ThreadingModel) == 0, TEXT("Mutation of entities is not permissible while entities are being iterated"))
767 Вызывает checkf(LockdownState == ELockdownState::Unlocked, TEXT("Structural changes to the entity manager are not permitted while it is locked down"))
```

<a id="sym-1472300"></a>

## UE::MovieScene::FEntityManager::IsLockedDown

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 770 · function

```
bool UE::MovieScene::FEntityManager::IsLockedDown() const
```

Результат определяет оператор == для левого операнда LockdownState и правого операнда ELockdownState::Locked.

AST · строки 770–773

```
772 Возвращает LockdownState == ELockdownState::Locked
```

<a id="sym-1472301"></a>

## UE::MovieScene::FEntityManager::LockDown

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 775 · function

```
void UE::MovieScene::FEntityManager::LockDown()
```

Выполняет присваивание LockdownState из ELockdownState::Locked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 775–778

```
777 Записывает в LockdownState значение ELockdownState::Locked
```

<a id="sym-1472302"></a>

## UE::MovieScene::FEntityManager::ReleaseLockDown

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 780 · function

```
void UE::MovieScene::FEntityManager::ReleaseLockDown()
```

Выполняет присваивание LockdownState из ELockdownState::Unlocked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 780–783

```
782 Записывает в LockdownState значение ELockdownState::Unlocked
```

<a id="sym-1472303"></a>

## UE::MovieScene::FEntityManager::GetGlobalIterationFilter

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 788 · function

```
const FEntityComponentFilter & UE::MovieScene::FEntityManager::GetGlobalIterationFilter() const
```

Границы Ctags · строки 788–791

```
790 Возвращает GlobalIterationFilter
```

<a id="sym-1472304"></a>

## UE::MovieScene::FEntityManager::ModifyGlobalIterationFilter

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 799 · function

```
FEntityComponentFilter & UE::MovieScene::FEntityManager::ModifyGlobalIterationFilter()
```

Границы Ctags · строки 799–803

```
801 Вызывает ensureMsgf(!IsLockedDown() && IterationCount.Load(ThreadingModel) == 0, TEXT("Manipulating the global iteration filter while locked down or iterating is not recommended"))
802 Возвращает GlobalIterationFilter
```

<a id="sym-1472305"></a>

## UE::MovieScene::FEntityManager::IncrementSystemSerial

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 808 · function

```
void UE::MovieScene::FEntityManager::IncrementSystemSerial(uint64 IncAmount=1)
```

AST · строки 808–811

```
810 Обновляет SystemSerialNumber операцией += с IncAmount
```

<a id="sym-1472306"></a>

## UE::MovieScene::FEntityManager::GetSystemSerial

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 817 · function

```
uint64 UE::MovieScene::FEntityManager::GetSystemSerial() const
```

AST · строки 817–820

```
819 Возвращает SystemSerialNumber
```

<a id="sym-1472307"></a>

## UE::MovieScene::FEntityManager::HasStructureChangedSince

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 825 · function

```
bool UE::MovieScene::FEntityManager::HasStructureChangedSince(uint64 CachedSerial) const
```

AST · строки 825–828

```
827 Возвращает CachedSerial == 0 || StructureMutationSystemSerialNumber > CachedSerial
```

<a id="sym-1472308"></a>

## UE::MovieScene::FEntityManager::MimicStructureChanged

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 833 · function

```
void UE::MovieScene::FEntityManager::MimicStructureChanged()
```

Передаёт управление OnStructureChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 833–836

```
835 Вызывает OnStructureChanged()
```

<a id="sym-1472309"></a>

## UE::MovieScene::FEntityManager::SetDebugName

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 843 · function

```
void UE::MovieScene::FEntityManager::SetDebugName(FString && InNewDebugName)
```

AST · строки 843–846

```
845 Записывает в ManagerDebugName значение MoveTemp(InNewDebugName)
```

<a id="sym-1472310"></a>

## UE::MovieScene::FEntityManager::AddReferencedObjects

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 852 · prototype

```
void UE::MovieScene::FEntityManager::AddReferencedObjects(FReferenceCollector & ReferenceCollector)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468077)

Комментарий исходника

```
Explicitly add referenced objects from an external source. This is not called by default for the global entity manager because each entity owner should do so to avoid cyclic dependencies.
```

<a id="sym-1472311"></a>

## UE::MovieScene::FEntityManager::ReplaceEntityID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 861 · prototype

```
void UE::MovieScene::FEntityManager::ReplaceEntityID(FMovieSceneEntityID & InOutEntity,FMovieSceneEntityID EntityToDiscard)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468034)

Комментарий исходника

```
Replace an entity ID with the components from another, discarding the provided entity ID in the process

@param InOutEntity     The entity ID to be reassigned. If it is already valid, the existing entity will be freed
@param EntityToDiscard The entity containing the components to replace InOutEntity with. This Entity ID will be invalid after this function call.
```

<a id="sym-1472312"></a>

## UE::MovieScene::FEntityManager::GetHandleGeneration

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 863 · function

```
uint32 UE::MovieScene::FEntityManager::GetHandleGeneration() const
```

AST · строки 863–871

```
865 Если (bHandleGenerationStale)
867   Операция — ++CurrentHandleGeneration
869 Записывает в bHandleGenerationStale значение false
870 Возвращает CurrentHandleGeneration
```

<a id="sym-1472313"></a>

## UE::MovieScene::FEntityManager::OnStructureChanged

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 881 · prototype

```
void UE::MovieScene::FEntityManager::OnStructureChanged()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468088)

<a id="sym-1472314"></a>

## UE::MovieScene::FEntityManager::CreateEntityAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 883 · prototype

```
FEntityAllocation * UE::MovieScene::FEntityManager::CreateEntityAllocation(const FComponentMask & EntityComponentMask,uint16 InitialCapacity,uint16 MaxCapacity,FEntityAllocation * MigrateComponentDataFrom=nullptr)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468042)

<a id="sym-1472315"></a>

## UE::MovieScene::FEntityManager::CreateEntityAllocationEntry

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 884 · prototype

```
int32 UE::MovieScene::FEntityManager::CreateEntityAllocationEntry(const FComponentMask & EntityComponentMask,uint16 InitialCapacity,uint16 MaxCapacity)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468043)

<a id="sym-1472316"></a>

## UE::MovieScene::FEntityManager::GetOrCreateAllocationWithSlack

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 886 · prototype

```
int32 UE::MovieScene::FEntityManager::GetOrCreateAllocationWithSlack(const FComponentMask & EntityComponentMask,int32 * InOutDesiredSlack=nullptr)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468044)

<a id="sym-1472317"></a>

## UE::MovieScene::FEntityManager::CreateAllocationWithSlack

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 887 · prototype

```
int32 UE::MovieScene::FEntityManager::CreateAllocationWithSlack(const FComponentMask & EntityComponentMask,int32 * InOutDesiredSlack=nullptr)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468045)

<a id="sym-1472318"></a>

## UE::MovieScene::FEntityManager::MigrateEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 888 · prototype

```
int32 UE::MovieScene::FEntityManager::MigrateEntity(int32 DestIndex,int32 SourceIndex,int32 SourceEntryIndexWithinAllocation)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468081)

<a id="sym-1472319"></a>

## UE::MovieScene::FEntityManager::CopyComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 890 · prototype

```
void UE::MovieScene::FEntityManager::CopyComponents(int32 DestAllocationIndex,int32 DestEntityIndex,int32 SourceAllocationIndex,int32 SourceEntityIndex,const FComponentMask * OptionalMask=nullptr)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468083)

<a id="sym-1472320"></a>

## UE::MovieScene::FEntityManager::AddEntityToAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 892 · prototype

```
int32 UE::MovieScene::FEntityManager::AddEntityToAllocation(int32 AllocationIndex,FMovieSceneEntityID ID,EMemoryType MemoryType=EMemoryType::DefaultConstructed)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468086)

<a id="sym-1472321"></a>

## UE::MovieScene::FEntityManager::RemoveEntityFromAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 893 · prototype

```
void UE::MovieScene::FEntityManager::RemoveEntityFromAllocation(int32 AllocationIndex,int32 SourceEntryIndexWithinAllocation)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468087)

<a id="sym-1472322"></a>

## UE::MovieScene::FEntityManager::MigrateAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 895 · prototype

```
FEntityAllocation * UE::MovieScene::FEntityManager::MigrateAllocation(int32 AllocationIndex,const FComponentMask & NewComponentMask)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468075)

<a id="sym-1472323"></a>

## UE::MovieScene::FEntityManager::CombineAllocations

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 897 · prototype

```
void UE::MovieScene::FEntityManager::CombineAllocations(int32 DestinationIndex,int32 SourceIndex)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468076)

<a id="sym-1472324"></a>

## UE::MovieScene::FEntityManager::GetAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 899 · function

```
FEntityAllocation * UE::MovieScene::FEntityManager::GetAllocation(int32 AllocationIndex) const
```

Возвращает результат индексирования EntityAllocations значением AllocationIndex. Проверка допустимости индекса внутри оператора [] зависит от типа EntityAllocations.

AST · строки 899–902

```
901 Возвращает EntityAllocations[AllocationIndex]
```

<a id="sym-1472325"></a>

## UE::MovieScene::FEntityManager::ReserveAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 904 · prototype

```
int32 UE::MovieScene::FEntityManager::ReserveAllocation(int32 AllocationIndex,int32 NumToReserve)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468084)

<a id="sym-1472326"></a>

## UE::MovieScene::FEntityManager::GrowAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 905 · prototype

```
FEntityAllocation * UE::MovieScene::FEntityManager::GrowAllocation(int32 AllocationIndex,int32 MinNumToGrowBy=1)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468085)

<a id="sym-1472327"></a>

## UE::MovieScene::FEntityManager::DestroyAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 907 · prototype

```
void UE::MovieScene::FEntityManager::DestroyAllocation(FEntityAllocation * Allocation,bool bDestructComponentData=true)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468017)

<a id="sym-1472328"></a>

## UE::MovieScene::FEntityManager::NotifyUObjectDeleted

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 909 · prototype

```
void UE::MovieScene::FEntityManager::NotifyUObjectDeleted(const UObjectBase * Object,int32 Index)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468079)

<a id="sym-1472329"></a>

## UE::MovieScene::FEntityManager::OnUObjectArrayShutdown

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 910 · prototype

```
void UE::MovieScene::FEntityManager::OnUObjectArrayShutdown()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468080)

<a id="sym-1472330"></a>

## UE::MovieScene::FEntityManager::GetReferencerName

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 911 · prototype

```
FString UE::MovieScene::FEntityManager::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468078)

<a id="sym-1472331"></a>

## UE::MovieScene::FEntityManager::CheckInvariants

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 913 · prototype

```
void UE::MovieScene::FEntityManager::CheckInvariants()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468089)

<a id="sym-1472332"></a>

## UE::MovieScene::FEntityManager::GetAllocatedSize

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 915 · function

```
SIZE_T UE::MovieScene::FEntityManager::GetAllocatedSize() const
```

AST · строки 915–918

```
917 Возвращает 0
```

<a id="sym-1472333"></a>

## UE::MovieScene::FEntityManager::FEntityLocation::FEntityLocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 928 · function

```
UE::MovieScene::FEntityManager::FEntityLocation::FEntityLocation()
```

AST · строки 928–931

```
929 Инициализирует — : AllocationIndex(INVALID) , EntryIndexWithinAllocation(0)
931 Пустое тело функции.
```

<a id="sym-1472334"></a>

## UE::MovieScene::FEntityManager::FEntityLocation::Reset

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 933 · function

```
void UE::MovieScene::FEntityManager::FEntityLocation::Reset()
```

AST · строки 933–937

```
935 Записывает в AllocationIndex значение INVALID
936 Записывает в EntryIndexWithinAllocation значение 0
```

<a id="sym-1472335"></a>

## UE::MovieScene::FEntityManager::FEntityLocation::Set

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 939 · function

```
void UE::MovieScene::FEntityManager::FEntityLocation::Set(int32 InAllocationIndex,int32 InEntryIndexWithinAllocation)
```

AST · строки 939–944

```
941 Вызывает check((InAllocationIndex & 0xFFFF0000) == 0 && (InEntryIndexWithinAllocation & 0xFFFF0000) == 0)
942 Записывает в AllocationIndex значение (uint16)InAllocationIndex
943 Записывает в EntryIndexWithinAllocation значение (uint16)InEntryIndexWithinAllocation
```

<a id="sym-1472336"></a>

## UE::MovieScene::FEntityManager::FEntityLocation::GetAllocationIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 946 · function

```
int32 UE::MovieScene::FEntityManager::FEntityLocation::GetAllocationIndex() const
```

AST · строки 946–949

```
948 Возвращает AllocationIndex
```

<a id="sym-1472337"></a>

## UE::MovieScene::FEntityManager::FEntityLocation::GetEntryIndexWithinAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 951 · function

```
int32 UE::MovieScene::FEntityManager::FEntityLocation::GetEntryIndexWithinAllocation() const
```

AST · строки 951–954

```
953 Возвращает EntryIndexWithinAllocation
```

<a id="sym-1472338"></a>

## UE::MovieScene::FEntityManager::FEntityLocation::IsValid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 956 · function

```
bool UE::MovieScene::FEntityManager::FEntityLocation::IsValid() const
```

Результат определяет оператор != для левого операнда AllocationIndex и правого операнда INVALID.

AST · строки 956–959

```
958 Возвращает AllocationIndex != INVALID
```

<a id="sym-1472339"></a>

## UE::MovieScene::FEntityManager::FEntityLocation::SetParentID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 961 · function

```
void UE::MovieScene::FEntityManager::FEntityLocation::SetParentID(FMovieSceneEntityID InParentID)
```

Выполняет присваивание ParentID из InParentID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 961–964

```
963 Записывает в ParentID значение InParentID
```

<a id="sym-1472340"></a>

## UE::MovieScene::FEntityManager::FEntityLocation::GetParentID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 966 · function

```
FMovieSceneEntityID UE::MovieScene::FEntityManager::FEntityLocation::GetParentID() const
```

AST · строки 966–969

```
968 Возвращает ParentID
```

<a id="sym-1472341"></a>

## UE::MovieScene::FFreeEntityOperation::FFreeEntityOperation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 1045 · function

```
UE::MovieScene::FFreeEntityOperation::FFreeEntityOperation(FEntityManager * InEntityManager)
```

AST · строки 1045–1047

```
1046 Инициализирует — : EntityManager(InEntityManager)
1047 Пустое тело функции.
```

<a id="sym-1472342"></a>

## UE::MovieScene::FFreeEntityOperation::MarkAllocationForFree

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 1049 · prototype

```
void UE::MovieScene::FFreeEntityOperation::MarkAllocationForFree(int32 AllocationIndex)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468011)

<a id="sym-1472343"></a>

## UE::MovieScene::FFreeEntityOperation::MarkEntityForFree

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 1051 · prototype

```
void UE::MovieScene::FFreeEntityOperation::MarkEntityForFree(FMovieSceneEntityID EntityID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468012)

<a id="sym-1472344"></a>

## UE::MovieScene::FFreeEntityOperation::Commit

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityManager.h, строка 1070 · prototype

```
FCommitData UE::MovieScene::FFreeEntityOperation::Commit() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468013)

<a id="sym-1472345"></a>

## UE::MovieScene::IMovieSceneEntityMutation::~IMovieSceneEntityMutation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityMutations.h, строка 20 · prototype

```
UE::MovieScene::IMovieSceneEntityMutation::~IMovieSceneEntityMutation()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1472346"></a>

## UE::MovieScene::IMovieSceneEntityMutation::CreateMutation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityMutations.h, строка 21 · prototype

```
void UE::MovieScene::IMovieSceneEntityMutation::CreateMutation(FEntityManager * EntityManager,FComponentMask * InOutEntityComponentTypes) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1472347"></a>

## UE::MovieScene::IMovieSceneEntityMutation::InitializeAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityMutations.h, строка 22 · function

```
void UE::MovieScene::IMovieSceneEntityMutation::InitializeAllocation(FEntityAllocation * Allocation,const FComponentMask & AllocationType) const
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1472348"></a>

## UE::MovieScene::IMovieSceneEntityMutation::InitializeUnmodifiedAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityMutations.h, строка 23 · function

```
void UE::MovieScene::IMovieSceneEntityMutation::InitializeUnmodifiedAllocation(FEntityAllocation * Allocation,const FComponentMask & AllocationType) const
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1472349"></a>

## UE::MovieScene::IMovieScenePerEntityMutation::~IMovieScenePerEntityMutation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityMutations.h, строка 28 · prototype

```
UE::MovieScene::IMovieScenePerEntityMutation::~IMovieScenePerEntityMutation()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1472350"></a>

## UE::MovieScene::IMovieScenePerEntityMutation::CreateMutation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityMutations.h, строка 30 · prototype

```
void UE::MovieScene::IMovieScenePerEntityMutation::CreateMutation(FEntityManager * EntityManager,FComponentMask * InOutEntityComponentTypes) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1472351"></a>

## UE::MovieScene::IMovieScenePerEntityMutation::InitializeEntities

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityMutations.h, строка 31 · function

```
void UE::MovieScene::IMovieScenePerEntityMutation::InitializeEntities(const FEntityRange & EntityRange,const FComponentMask & AllocationType) const
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1472352"></a>

## UE::MovieScene::IMovieSceneConditionalEntityMutation::MarkAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityMutations.h, строка 36 · prototype

```
void UE::MovieScene::IMovieSceneConditionalEntityMutation::MarkAllocation(FEntityAllocation * Allocation,TBitArray<> & OutEntitiesToMutate) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1472353"></a>

## UE::MovieScene::FAddSingleMutation::FAddSingleMutation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityMutations.h, строка 42 · function

```
UE::MovieScene::FAddSingleMutation::FAddSingleMutation(FComponentTypeID InType)
```

AST · строки 42–44

```
43 Инициализирует — : ComponentToAdd(InType)
44 Пустое тело функции.
```

<a id="sym-1472354"></a>

## UE::MovieScene::FAddSingleMutation::CreateMutation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityMutations.h, строка 46 · prototype

```
void UE::MovieScene::FAddSingleMutation::CreateMutation(FEntityManager * EntityManager,FComponentMask * InOutEntityComponentTypes) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468090)

<a id="sym-1472355"></a>

## UE::MovieScene::FRemoveSingleMutation::FRemoveSingleMutation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityMutations.h, строка 53 · function

```
UE::MovieScene::FRemoveSingleMutation::FRemoveSingleMutation(FComponentTypeID InType)
```

AST · строки 53–55

```
54 Инициализирует — : ComponentToRemove(InType)
55 Пустое тело функции.
```

<a id="sym-1472356"></a>

## UE::MovieScene::FRemoveSingleMutation::CreateMutation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityMutations.h, строка 57 · prototype

```
void UE::MovieScene::FRemoveSingleMutation::CreateMutation(FEntityManager * EntityManager,FComponentMask * InOutEntityComponentTypes) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468091)

<a id="sym-1472357"></a>

## UE::MovieScene::FAddMultipleMutation::CreateMutation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityMutations.h, строка 64 · prototype

```
void UE::MovieScene::FAddMultipleMutation::CreateMutation(FEntityManager * EntityManager,FComponentMask * InOutEntityComponentTypes) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468092)

<a id="sym-1472358"></a>

## UE::MovieScene::FRemoveMultipleMutation::RemoveComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityMutations.h, строка 72 · prototype

```
void UE::MovieScene::FRemoveMultipleMutation::RemoveComponent(FComponentTypeID InComponentType)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468093)

<a id="sym-1472359"></a>

## UE::MovieScene::FRemoveMultipleMutation::CreateMutation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityMutations.h, строка 74 · prototype

```
void UE::MovieScene::FRemoveMultipleMutation::CreateMutation(FEntityManager * EntityManager,FComponentMask * InOutEntityComponentTypes) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468094)

<a id="sym-1472360"></a>

## UE::MovieScene::TEntityRange::TEntityRange

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 35 · function

```
UE::MovieScene::TEntityRange::TEntityRange()
```

AST · строки 35–37

```
36 Инициализирует — : Super(0)
37 Пустое тело функции.
```

<a id="sym-1472361"></a>

## UE::MovieScene::TEntityRange::TEntityRange

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 43 · function

```
UE::MovieScene::TEntityRange::TEntityRange(int32 InNum)
```

AST · строки 43–45

```
44 Инициализирует — : Super(InNum)
45 Пустое тело функции.
```

<a id="sym-1472362"></a>

## UE::MovieScene::TEntityRange::TEntityRange

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 51 · function

```
UE::MovieScene::TEntityRange::TEntityRange(int32 InNum,T * ...InComponentArrays)
```

AST · строки 51–53

```
52 Инициализирует — : Super(InNum, InComponentArrays...)
53 Пустое тело функции.
```

<a id="sym-1472363"></a>

## UE::MovieScene::TEntityRange::Num

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 60 · function

```
int32 UE::MovieScene::TEntityRange::Num() const
```

AST · строки 60–63

```
62 Возвращает this->NumEntities
```

<a id="sym-1472364"></a>

## UE::MovieScene::TEntityRange::operator []

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 72 · function

```
TEntityPtr<T...> UE::MovieScene::TEntityRange::operator [](int32 Index) const
```

AST · строки 72–76

```
74 Вызывает check(Index >= 0 && Index < this->NumEntities)
75 Возвращает TEntityPtr<T...>(Index, this)
```

<a id="sym-1472365"></a>

## UE::MovieScene::TEntityRange::GetComponentArrayReference

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 83 · function

```
auto * & UE::MovieScene::TEntityRange::GetComponentArrayReference()
```

Границы Ctags · строки 83–86

```
85 Возвращает this->ComponentArrays.template Get<ComponentTypeIndex>()
```

<a id="sym-1472366"></a>

## UE::MovieScene::TEntityRange::GetRawUnchecked

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 93 · function

```
auto * UE::MovieScene::TEntityRange::GetRawUnchecked() const
```

AST · строки 93–96

```
95 Возвращает this->ComponentArrays.template Get<ComponentTypeIndex>()
```

<a id="sym-1472367"></a>

## UE::MovieScene::TEntityRange::GetAll

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 105 · function

```
auto UE::MovieScene::TEntityRange::GetAll() const
```

AST · строки 105–109

```
107 Объявляет — auto* Ptr = this->ComponentArrays.template Get<ComponentTypeIndex>();
108 Возвращает MakeArrayView(Ptr, Ptr ? this->NumEntities : 0)
```

<a id="sym-1472368"></a>

## UE::MovieScene::TEntityRange::GetComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 120 · function

```
auto & UE::MovieScene::TEntityRange::GetComponent(int32 EntityIndex) const
```

Границы Ctags · строки 120–125

```
122 Объявляет — auto* Ptr = this->ComponentArrays.template Get<ComponentTypeIndex>();
123 Вызывает checkSlow(Ptr)
124 Возвращает *(Ptr + EntityIndex)
```

<a id="sym-1472369"></a>

## UE::MovieScene::TEntityRange::GetComponentOptional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 135 · function

```
auto * UE::MovieScene::TEntityRange::GetComponentOptional(int32 EntityIndex) const
```

AST · строки 135–139

```
137 Объявляет — auto* Ptr = this->ComponentArrays.template Get<ComponentTypeIndex>();
138 Возвращает Ptr ? (Ptr + EntityIndex) : nullptr
```

<a id="sym-1472370"></a>

## UE::MovieScene::TEntityRange::SetComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 149 · function

```
void UE::MovieScene::TEntityRange::SetComponent(int32 EntityIndex,ValueType && InValue) const
```

AST · строки 149–154

```
151 Объявляет — auto* Ptr = this->ComponentArrays.template Get<ComponentTypeIndex>();
152 Вызывает checkSlow(Ptr)
153 Записывает в *(Ptr + EntityIndex) значение Forward<ValueType>(InValue)
```

<a id="sym-1472371"></a>

## UE::MovieScene::TEntityRange::begin

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 158 · function

```
TEntityPtr<T...> UE::MovieScene::TEntityRange::begin() const
```

AST · строки 158–158

```
158 Возвращает TEntityPtr<T...>(0, this)
```

<a id="sym-1472372"></a>

## UE::MovieScene::TEntityRange::end

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 159 · function

```
TEntityPtr<T...> UE::MovieScene::TEntityRange::end() const
```

AST · строки 159–159

```
159 Возвращает TEntityPtr<T...>(Num(), this)
```

<a id="sym-1472373"></a>

## UE::MovieScene::TEntityRangeImpl::Slice

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 175 · function

```
void UE::MovieScene::TEntityRangeImpl::Slice(int32 Index,int32 NewNum)
```

AST с фрагментами · строки 175–185

```
177 Вызывает check(Index >= 0 && Index + NewNum <= NumEntities)
179 Объявляет — int Temp[] = { ( (ComponentArrays.template Get<Indices>() ? (ComponentArrays.template Get<Indices>() = ComponentArrays.template Get<Indices>() + Index, 0) : 0), 0)... };
182 Операция — (void)Temp
184 Записывает в NumEntities значение NewNum
```

<a id="sym-1472374"></a>

## UE::MovieScene::TEntityRangeImpl::TEntityRangeImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 191 · function

```
UE::MovieScene::TEntityRangeImpl::TEntityRangeImpl(int32 InNum)
```

AST · строки 191–193

```
192 Инициализирует — : NumEntities(InNum)
193 Пустое тело функции.
```

<a id="sym-1472375"></a>

## UE::MovieScene::TEntityRangeImpl::TEntityRangeImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 196 · function

```
UE::MovieScene::TEntityRangeImpl::TEntityRangeImpl(int32 InNum,T * ...InBasePtrs)
```

AST · строки 196–199

```
197 Инициализирует — : ComponentArrays(InBasePtrs...) , NumEntities(InNum)
199 Пустое тело функции.
```

<a id="sym-1472376"></a>

## UE::MovieScene::TEntityPtr::TEntityPtr

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 222 · function

```
UE::MovieScene::TEntityPtr::TEntityPtr(int32 InEntityIndex,const TEntityRange<T...> * InOwner)
```

AST · строки 222–227

```
223 Инициализирует — : Owner(InOwner) , EntityIndex(InEntityIndex)
226 Вызывает checkSlow(Owner != nullptr)
```

<a id="sym-1472377"></a>

## UE::MovieScene::TEntityPtr::operator ++

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 232 · function

```
TEntityPtr & UE::MovieScene::TEntityPtr::operator ++()
```

Границы Ctags · строки 232–236

```
234 Операция — ++EntityIndex
235 Возвращает *this
```

<a id="sym-1472378"></a>

## UE::MovieScene::TEntityPtr::operator --

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 242 · function

```
TEntityPtr & UE::MovieScene::TEntityPtr::operator --()
```

Границы Ctags · строки 242–246

```
244 Операция — --EntityIndex
245 Возвращает *this
```

<a id="sym-1472379"></a>

## UE::MovieScene::TEntityPtr::operator *

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 251 · function

```
TEntityPtr & UE::MovieScene::TEntityPtr::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 251–254

```
253 Возвращает *this
```

<a id="sym-1472380"></a>

## UE::MovieScene::operator !=

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 260 · function

```
bool UE::MovieScene::operator !=(const TEntityPtr & A,const TEntityPtr & B)
```

AST · строки 260–263

```
262 Возвращает A.EntityIndex != B.EntityIndex || A.Owner != B.Owner
```

<a id="sym-1472381"></a>

## UE::MovieScene::TEntityPtr::operator bool

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 269 · function

```
UE::MovieScene::TEntityPtr::operator bool() const
```

Границы Ctags · строки 269–272

```
271 Возвращает EntityIndex >= 0 && EntityIndex < Owner->Num
```

<a id="sym-1472382"></a>

## UE::MovieScene::TEntityPtr::Get

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 282 · function

```
auto & UE::MovieScene::TEntityPtr::Get() const
```

Границы Ctags · строки 282–285

```
284 Возвращает Owner->template GetComponent<ComponentTypeIndex>(EntityIndex)
```

<a id="sym-1472383"></a>

## UE::MovieScene::TEntityPtr::GetOptional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 295 · function

```
auto * UE::MovieScene::TEntityPtr::GetOptional() const
```

AST · строки 295–298

```
297 Возвращает Owner->template GetComponentOptional<ComponentTypeIndex>(EntityIndex)
```

<a id="sym-1472384"></a>

## UE::MovieScene::TEntityPtr::Set

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 307 · function

```
void UE::MovieScene::TEntityPtr::Set(ValueType && InValue) const
```

AST · строки 307–310

```
309 Вызывает Owner->SetComponent<ComponentTypeIndex>(EntityIndex, Forward<ValueType>(InValue))
```

<a id="sym-1472385"></a>

## UE::MovieScene::TEntityPtr::TEntityPtr

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 326 · function

```
UE::MovieScene::TEntityPtr::TEntityPtr(int32 InEntityIndex,const TEntityRange<T> * InOwner)
```

AST · строки 326–331

```
327 Инициализирует — : Owner(InOwner) , EntityIndex(InEntityIndex)
330 Вызывает checkSlow(Owner != nullptr)
```

<a id="sym-1472386"></a>

## UE::MovieScene::TEntityPtr::operator ++

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 336 · function

```
TEntityPtr & UE::MovieScene::TEntityPtr::operator ++()
```

Границы Ctags · строки 336–340

```
338 Операция — ++EntityIndex
339 Возвращает *this
```

<a id="sym-1472387"></a>

## UE::MovieScene::TEntityPtr::operator --

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 346 · function

```
TEntityPtr & UE::MovieScene::TEntityPtr::operator --()
```

Границы Ctags · строки 346–350

```
348 Операция — --EntityIndex
349 Возвращает *this
```

<a id="sym-1472388"></a>

## UE::MovieScene::TEntityPtr::operator *

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 355 · function

```
T & UE::MovieScene::TEntityPtr::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 355–358

```
357 Возвращает *this
```

<a id="sym-1472389"></a>

## UE::MovieScene::operator !=

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 364 · function

```
bool UE::MovieScene::operator !=(const TEntityPtr & A,const TEntityPtr & B)
```

AST · строки 364–367

```
366 Возвращает A.EntityIndex != B.EntityIndex || A.Owner != B.Owner
```

<a id="sym-1472390"></a>

## UE::MovieScene::TEntityPtr::operator bool

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 373 · function

```
UE::MovieScene::TEntityPtr::operator bool() const
```

Границы Ctags · строки 373–376

```
375 Возвращает EntityIndex >= 0 && EntityIndex < Owner->Num
```

<a id="sym-1472391"></a>

## UE::MovieScene::TEntityPtr::Get

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 386 · function

```
auto & UE::MovieScene::TEntityPtr::Get() const
```

Границы Ctags · строки 386–389

```
388 Возвращает Owner->GetComponent<ComponentTypeIndex>(EntityIndex)
```

<a id="sym-1472392"></a>

## UE::MovieScene::TEntityPtr::GetOptional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 399 · function

```
auto * UE::MovieScene::TEntityPtr::GetOptional() const
```

AST · строки 399–402

```
401 Возвращает Owner->GetComponentOptional<ComponentTypeIndex>(EntityIndex)
```

<a id="sym-1472393"></a>

## UE::MovieScene::TEntityPtr::Set

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntityRange.h, строка 411 · function

```
void UE::MovieScene::TEntityPtr::Set(ValueType && InValue) const
```

AST · строки 411–414

```
413 Вызывает Owner->SetComponent<ComponentTypeIndex>(EntityIndex, Forward<ValueType>(InValue))
```

<a id="sym-1472394"></a>

## UMovieSceneEntitySystem::UMovieSceneEntitySystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 75 · prototype

```
UMovieSceneEntitySystem::UMovieSceneEntitySystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468112)

<a id="sym-1472395"></a>

## UMovieSceneEntitySystem::~UMovieSceneEntitySystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 76 · prototype

```
UMovieSceneEntitySystem::~UMovieSceneEntitySystem()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468113)

<a id="sym-1472396"></a>

## UMovieSceneEntitySystem::StaticInitialize

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 79 · prototype

```
void UMovieSceneEntitySystem::StaticInitialize()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468114)

Комментарий исходника

```
Called after all the module loading phases are complete.
```

<a id="sym-1472397"></a>

## UMovieSceneEntitySystem::DefineImplicitPrerequisite

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 87 · prototype

```
void UMovieSceneEntitySystem::DefineImplicitPrerequisite(TSubclassOf<UMovieSceneEntitySystem> UpstreamSystemType,TSubclassOf<UMovieSceneEntitySystem> DownstreamSystemType)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468115)

Комментарий исходника

```
Creates a relationship between the two system types that ensures any systems of type UpstreamSystemType always execute before DownstreamSystemType if they are both present

@param UpstreamSystemType     The UClass of the system that should always be a prerequisite of DownstreamSystemType (ie, runs first)
@param DownstreamSystemType   The UClass of the system that should always run after UpstreamSystemType
```

<a id="sym-1472398"></a>

## UMovieSceneEntitySystem::DefineComponentProducer

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 96 · prototype

```
void UMovieSceneEntitySystem::DefineComponentProducer(TSubclassOf<UMovieSceneEntitySystem> ClassType,FComponentTypeID ComponentType)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468116)

Комментарий исходника

```
Informs the dependency graph that the specified class type produces components of the specified type.
Any systems set up as consumers of this component type will always be run after

@param ClassType         The UClass of the system that produces the component type
@param ComponentType     The type of the component produced by the system
```

<a id="sym-1472399"></a>

## UMovieSceneEntitySystem::DefineComponentConsumer

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 104 · prototype

```
void UMovieSceneEntitySystem::DefineComponentConsumer(TSubclassOf<UMovieSceneEntitySystem> ClassType,FComponentTypeID ComponentType)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468117)

Комментарий исходника

```
Informs the dependency graph that the specified class type consumes components of the specified type, and as such should always execute after any producers of that component type.

@param ClassType         The UClass of the system that consumes the component type
@param ComponentType     The type of the component consumed by the system
```

<a id="sym-1472400"></a>

## UMovieSceneEntitySystem::LinkRelevantSystems

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 109 · prototype

```
void UMovieSceneEntitySystem::LinkRelevantSystems(UMovieSceneEntitySystemLinker * InLinker)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468118)

Комментарий исходника

```
Ensure that any systems relevant to the specified linker's entity manager are linked
```

<a id="sym-1472401"></a>

## UMovieSceneEntitySystem::LinkCategorySystems

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 114 · prototype

```
void UMovieSceneEntitySystem::LinkCategorySystems(UMovieSceneEntitySystemLinker * InLinker,UE::MovieScene::EEntitySystemCategory InCategory)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468119)

Комментарий исходника

```
Link all systems in a given category
```

<a id="sym-1472402"></a>

## UMovieSceneEntitySystem::LinkAllSystems

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 119 · prototype

```
void UMovieSceneEntitySystem::LinkAllSystems(UMovieSceneEntitySystemLinker * InLinker)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468120)

Комментарий исходника

```
Link all systems that pass the given linker's filter
```

<a id="sym-1472403"></a>

## UMovieSceneEntitySystem::RegisterCustomSystemCategory

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 124 · prototype

```
UE::MovieScene::EEntitySystemCategory UMovieSceneEntitySystem::RegisterCustomSystemCategory()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468121)

Комментарий исходника

```
Create a new system category
```

<a id="sym-1472404"></a>

## UMovieSceneEntitySystem::SortByFlowOrder

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 129 · prototype

```
void UMovieSceneEntitySystem::SortByFlowOrder(TArray<uint16> & InOutGlobalNodeIDs)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468123)

Комментарий исходника

```
Sort the given systems by their flow order, suitable for execution
```

<a id="sym-1472405"></a>

## UMovieSceneEntitySystem::GetSubsequentSystems

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 134 · prototype

```
void UMovieSceneEntitySystem::GetSubsequentSystems(uint16 FromGlobalNodeID,TArray<uint16> & OutSubsequentGlobalNodeIDs)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468124)

Комментарий исходника

```
Get the global IDs of all subsequent systems of the given system
```

<a id="sym-1472406"></a>

## UMovieSceneEntitySystem::PrintFilteredFlowGraph

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 142 · prototype

```
void UMovieSceneEntitySystem::PrintFilteredFlowGraph(TArrayView<const TBitArray<>> GroupFilters,FStringBuilderBase & OutString)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468125)

Комментарий исходника

```
Print the global system graph in graphviz format filtered by the specified global system IDs, one filter per phase
*
@param GroupFilters  Array of bit filters, one per phase, defining which systems to include in the output string
@param OutString     String builder to add the output graph to
```

<a id="sym-1472407"></a>

## UMovieSceneEntitySystem::DebugPrintGlobalDependencyGraph

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 147 · prototype

```
void UMovieSceneEntitySystem::DebugPrintGlobalDependencyGraph(bool bUpdateCache=true)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468126)

Комментарий исходника

```
Prints a graphviz markup for the global system dependency graph
```

<a id="sym-1472408"></a>

## UMovieSceneEntitySystem::GetCategories

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 152 · function

```
UE::MovieScene::EEntitySystemCategory UMovieSceneEntitySystem::GetCategories() const
```

AST · строки 152–155

```
154 Возвращает SystemCategories
```

<a id="sym-1472409"></a>

## UMovieSceneEntitySystem::GetPhase

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 158 · function

```
UE::MovieScene::ESystemPhase UMovieSceneEntitySystem::GetPhase() const
```

AST · строки 158–161

```
160 Возвращает Phase
```

<a id="sym-1472410"></a>

## UMovieSceneEntitySystem::GetLinker

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 164 · function

```
UMovieSceneEntitySystemLinker * UMovieSceneEntitySystem::GetLinker() const
```

AST · строки 164–167

```
166 Возвращает Linker
```

<a id="sym-1472411"></a>

## UMovieSceneEntitySystem::GetGraphID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 170 · function

```
uint16 UMovieSceneEntitySystem::GetGraphID() const
```

AST · строки 170–173

```
172 Возвращает GraphID
```

<a id="sym-1472412"></a>

## UMovieSceneEntitySystem::SetGraphID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 175 · function

```
void UMovieSceneEntitySystem::SetGraphID(uint16 InGraphID)
```

Выполняет присваивание GraphID из InGraphID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–178

```
177 Записывает в GraphID значение InGraphID
```

<a id="sym-1472413"></a>

## UMovieSceneEntitySystem::GetGlobalDependencyGraphID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 181 · function

```
uint16 UMovieSceneEntitySystem::GetGlobalDependencyGraphID() const
```

AST · строки 181–184

```
183 Возвращает GlobalDependencyGraphID
```

<a id="sym-1472414"></a>

## UMovieSceneEntitySystem::Unlink

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 187 · prototype

```
void UMovieSceneEntitySystem::Unlink()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468141)

Комментарий исходника

```
Called when the system is removed from the linker
```

<a id="sym-1472415"></a>

## UMovieSceneEntitySystem::Abandon

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 190 · prototype

```
void UMovieSceneEntitySystem::Abandon()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468136)

Комментарий исходника

```
Called when the linker is being destroyed
```

<a id="sym-1472416"></a>

## UMovieSceneEntitySystem::Link

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 193 · prototype

```
void UMovieSceneEntitySystem::Link(UMovieSceneEntitySystemLinker * InLinker)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468140)

Комментарий исходника

```
Called when the system is added to a linker
```

<a id="sym-1472417"></a>

## UMovieSceneEntitySystem::SchedulePersistentTasks

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 196 · prototype

```
void UMovieSceneEntitySystem::SchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * Scheduler)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468138)

Комментарий исходника

```
Called to schedule work
```

<a id="sym-1472418"></a>

## UMovieSceneEntitySystem::Run

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 199 · prototype

```
void UMovieSceneEntitySystem::Run(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468139)

Комментарий исходника

```
Called when the system should run its logic
```

<a id="sym-1472419"></a>

## UMovieSceneEntitySystem::IsRelevant

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 202 · prototype

```
bool UMovieSceneEntitySystem::IsRelevant(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468127)

Комментарий исходника

```
Called to know if the system is still relevant and should be kept around
```

<a id="sym-1472420"></a>

## UMovieSceneEntitySystem::ConditionalLinkSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 204 · prototype

```
void UMovieSceneEntitySystem::ConditionalLinkSystem(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468129)

<a id="sym-1472421"></a>

## UMovieSceneEntitySystem::TagGarbage

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 206 · prototype

```
void UMovieSceneEntitySystem::TagGarbage()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468133)

<a id="sym-1472422"></a>

## UMovieSceneEntitySystem::CleanTaggedGarbage

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 208 · prototype

```
void UMovieSceneEntitySystem::CleanTaggedGarbage()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468134)

<a id="sym-1472423"></a>

## UMovieSceneEntitySystem::Enable

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 213 · prototype

```
void UMovieSceneEntitySystem::Enable()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468131)

Комментарий исходника

```
Enable this system if it is not already.
```

<a id="sym-1472424"></a>

## UMovieSceneEntitySystem::Disable

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 219 · prototype

```
void UMovieSceneEntitySystem::Disable()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468132)

Комментарий исходника

```
Disable this system if it is not already.
Disabled systems will remain in the system graph, and will stay alive as long as they are relevant, but will not be Run.
```

<a id="sym-1472425"></a>

## UMovieSceneEntitySystem::IsCustomSchedulingEnabled

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 226 · prototype

```
bool UMovieSceneEntitySystem::IsCustomSchedulingEnabled()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468122)

Комментарий исходника

```
Checks whether custom task sheduling is enabled or not
@see FEntitySystemScheduler
```

<a id="sym-1472426"></a>

## UMovieSceneEntitySystem::IsReadyForFinishDestroy

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 230 · prototype

```
bool UMovieSceneEntitySystem::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468135)

<a id="sym-1472427"></a>

## UMovieSceneEntitySystem::FinishDestroy

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 231 · prototype

```
void UMovieSceneEntitySystem::FinishDestroy()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468137)

<a id="sym-1472428"></a>

## UMovieSceneEntitySystem::OnLink

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 235 · function

```
void UMovieSceneEntitySystem::OnLink()
```

AST · строки 235–235

```
235 Пустое тело функции.
```

<a id="sym-1472429"></a>

## UMovieSceneEntitySystem::OnSchedulePersistentTasks

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 237 · function

```
void UMovieSceneEntitySystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

AST · строки 237–237

```
237 Пустое тело функции.
```

<a id="sym-1472430"></a>

## UMovieSceneEntitySystem::OnRun

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 239 · function

```
void UMovieSceneEntitySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 239–239

```
239 Пустое тело функции.
```

<a id="sym-1472431"></a>

## UMovieSceneEntitySystem::OnUnlink

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 241 · function

```
void UMovieSceneEntitySystem::OnUnlink()
```

AST · строки 241–241

```
241 Пустое тело функции.
```

<a id="sym-1472432"></a>

## UMovieSceneEntitySystem::IsRelevantImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 243 · prototype

```
bool UMovieSceneEntitySystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468128)

<a id="sym-1472433"></a>

## UMovieSceneEntitySystem::ConditionalLinkSystemImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 245 · prototype

```
void UMovieSceneEntitySystem::ConditionalLinkSystemImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468130)

<a id="sym-1472434"></a>

## UMovieSceneEntitySystem::OnTagGarbage

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 247 · function

```
void UMovieSceneEntitySystem::OnTagGarbage()
```

AST · строки 247–247

```
247 Пустое тело функции.
```

<a id="sym-1472435"></a>

## UMovieSceneEntitySystem::OnCleanTaggedGarbage

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystem.h, строка 249 · function

```
void UMovieSceneEntitySystem::OnCleanTaggedGarbage()
```

AST · строки 249–249

```
249 Пустое тело функции.
```

<a id="sym-1472436"></a>

## UE::MovieScene::FDirectedGraph::FDirectionalEdge::FDirectionalEdge

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 28 · function

```
UE::MovieScene::FDirectedGraph::FDirectionalEdge::FDirectionalEdge(uint16 InFromNode,uint16 InToNode)
```

AST · строки 28–31

```
29 Инициализирует — : FromNode(InFromNode) , ToNode(InToNode)
31 Пустое тело функции.
```

<a id="sym-1472437"></a>

## UE::MovieScene::FDirectedGraph::operator ==

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 33 · function

```
bool UE::MovieScene::FDirectedGraph::operator ==(const FDirectionalEdge & A,const FDirectionalEdge & B)
```

AST · строки 33–36

```
35 Возвращает A.FromNode == B.FromNode && A.ToNode == B.ToNode
```

<a id="sym-1472438"></a>

## UE::MovieScene::FDirectedGraph::operator !=

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 38 · function

```
bool UE::MovieScene::FDirectedGraph::operator !=(const FDirectionalEdge & A,const FDirectionalEdge & B)
```

AST · строки 38–41

```
40 Возвращает !(A == B)
```

<a id="sym-1472439"></a>

## UE::MovieScene::FDirectedGraph::operator <

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 43 · function

```
bool UE::MovieScene::FDirectedGraph::operator <(const FDirectionalEdge & A,const FDirectionalEdge & B)
```

AST · строки 43–50

```
45 Если (A.FromNode == B.FromNode)
47   Возвращает A.ToNode < B.ToNode
49 Возвращает A.FromNode < B.FromNode
```

<a id="sym-1472440"></a>

## UE::MovieScene::FDirectedGraph::FDepthFirstSearch::FDepthFirstSearch

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 63 · prototype

```
UE::MovieScene::FDirectedGraph::FDepthFirstSearch::FDepthFirstSearch(const FDirectedGraph * InGraph)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468142)

<a id="sym-1472441"></a>

## UE::MovieScene::FDirectedGraph::FDepthFirstSearch::Search

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 65 · prototype

```
void UE::MovieScene::FDirectedGraph::FDepthFirstSearch::Search(uint16 Node)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468143)

<a id="sym-1472442"></a>

## UE::MovieScene::FDirectedGraph::FDepthFirstSearch::GetVisited

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 67 · function

```
const TBitArray<> & UE::MovieScene::FDirectedGraph::FDepthFirstSearch::GetVisited() const
```

Границы Ctags · строки 67–70

```
69 Возвращает Visited
```

<a id="sym-1472443"></a>

## UE::MovieScene::FDirectedGraph::FBreadthFirstSearch::FBreadthFirstSearch

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 84 · prototype

```
UE::MovieScene::FDirectedGraph::FBreadthFirstSearch::FBreadthFirstSearch(const FDirectedGraph * InGraph)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468144)

<a id="sym-1472444"></a>

## UE::MovieScene::FDirectedGraph::FBreadthFirstSearch::Search

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 86 · prototype

```
void UE::MovieScene::FDirectedGraph::FBreadthFirstSearch::Search(uint16 Node)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468145)

<a id="sym-1472445"></a>

## UE::MovieScene::FDirectedGraph::FBreadthFirstSearch::GetVisited

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 88 · function

```
const TBitArray<> & UE::MovieScene::FDirectedGraph::FBreadthFirstSearch::GetVisited() const
```

Границы Ctags · строки 88–91

```
90 Возвращает Visited
```

<a id="sym-1472446"></a>

## UE::MovieScene::FDirectedGraph::FDiscoverCyclicEdges::FDiscoverCyclicEdges

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 102 · prototype

```
UE::MovieScene::FDirectedGraph::FDiscoverCyclicEdges::FDiscoverCyclicEdges(const FDirectedGraph * InGraph)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468146)

<a id="sym-1472447"></a>

## UE::MovieScene::FDirectedGraph::FDiscoverCyclicEdges::Search

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 104 · prototype

```
void UE::MovieScene::FDirectedGraph::FDiscoverCyclicEdges::Search(uint16 Node)
```

Реализация для этой записи пока не установлена.

<a id="sym-1472448"></a>

## UE::MovieScene::FDirectedGraph::FDiscoverCyclicEdges::IsCyclic

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 106 · function

```
bool UE::MovieScene::FDirectedGraph::FDiscoverCyclicEdges::IsCyclic(const uint16 EdgeIndex) const
```

AST · строки 106–109

```
108 Возвращает CyclicEdges.IsValidIndex(EdgeIndex) && CyclicEdges[EdgeIndex] == true
```

<a id="sym-1472449"></a>

## UE::MovieScene::FDirectedGraph::FDiscoverCyclicEdges::GetCyclicEdges

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 111 · function

```
const TBitArray<> & UE::MovieScene::FDirectedGraph::FDiscoverCyclicEdges::GetCyclicEdges() const
```

Границы Ctags · строки 111–114

```
113 Возвращает CyclicEdges
```

<a id="sym-1472450"></a>

## UE::MovieScene::FDirectedGraph::FDiscoverCyclicEdges::Search

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 116 · prototype

```
void UE::MovieScene::FDirectedGraph::FDiscoverCyclicEdges::Search()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468147)

<a id="sym-1472451"></a>

## UE::MovieScene::FDirectedGraph::FDiscoverCyclicEdges::SearchFrom

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 117 · prototype

```
void UE::MovieScene::FDirectedGraph::FDiscoverCyclicEdges::SearchFrom(uint16 NodeID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468148)

<a id="sym-1472452"></a>

## UE::MovieScene::FDirectedGraph::FDiscoverCyclicEdges::DiscoverCycles

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 121 · prototype

```
void UE::MovieScene::FDirectedGraph::FDiscoverCyclicEdges::DiscoverCycles(uint16 NodeID,TBitArray<> & VisitedNodes)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468149)

<a id="sym-1472453"></a>

## UE::MovieScene::FDirectedGraph::FDiscoverCyclicEdges::TagCyclicChain

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 122 · prototype

```
void UE::MovieScene::FDirectedGraph::FDiscoverCyclicEdges::TagCyclicChain(uint16 CyclicNodeID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468150)

<a id="sym-1472454"></a>

## UE::MovieScene::FDirectedGraph::FDirectedGraph

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 132 · function

```
UE::MovieScene::FDirectedGraph::FDirectedGraph()
```

AST · строки 132–134

```
133 Инициализирует — : bHasDanglingEdges(false)
134 Пустое тело функции.
```

<a id="sym-1472455"></a>

## UE::MovieScene::FDirectedGraph::AllocateNode

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 136 · prototype

```
void UE::MovieScene::FDirectedGraph::AllocateNode(uint16 NodeID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468151)

<a id="sym-1472456"></a>

## UE::MovieScene::FDirectedGraph::IsNodeAllocated

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 138 · prototype

```
bool UE::MovieScene::FDirectedGraph::IsNodeAllocated(uint16 NodeID) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468152)

<a id="sym-1472457"></a>

## UE::MovieScene::FDirectedGraph::CleanUpDanglingEdges

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 140 · prototype

```
void UE::MovieScene::FDirectedGraph::CleanUpDanglingEdges()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468154)

<a id="sym-1472458"></a>

## UE::MovieScene::FDirectedGraph::RemoveNode

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 142 · prototype

```
void UE::MovieScene::FDirectedGraph::RemoveNode(uint16 NodeID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468153)

<a id="sym-1472459"></a>

## UE::MovieScene::FDirectedGraph::GetNodeMask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 144 · function

```
const TBitArray<> & UE::MovieScene::FDirectedGraph::GetNodeMask() const
```

Границы Ctags · строки 144–147

```
146 Возвращает Nodes
```

<a id="sym-1472460"></a>

## UE::MovieScene::FDirectedGraph::IsCyclic

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 149 · prototype

```
bool UE::MovieScene::FDirectedGraph::IsCyclic() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468155)

<a id="sym-1472461"></a>

## UE::MovieScene::FDirectedGraph::MakeEdge

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 151 · prototype

```
bool UE::MovieScene::FDirectedGraph::MakeEdge(uint16 FromNode,uint16 ToNode)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468157)

<a id="sym-1472462"></a>

## UE::MovieScene::FDirectedGraph::DestroyEdge

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 153 · prototype

```
void UE::MovieScene::FDirectedGraph::DestroyEdge(uint16 FromNode,uint16 ToNode)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468158)

<a id="sym-1472463"></a>

## UE::MovieScene::FDirectedGraph::DestroyAllEdges

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 155 · prototype

```
void UE::MovieScene::FDirectedGraph::DestroyAllEdges()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468159)

<a id="sym-1472464"></a>

## UE::MovieScene::FDirectedGraph::FindEdgeUpstreamNodes

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 157 · prototype

```
TBitArray<> UE::MovieScene::FDirectedGraph::FindEdgeUpstreamNodes() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468165)

<a id="sym-1472465"></a>

## UE::MovieScene::FDirectedGraph::GetEdges

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 159 · prototype

```
TArrayView<const FDirectionalEdge> UE::MovieScene::FDirectedGraph::GetEdges() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1472466"></a>

## UE::MovieScene::FDirectedGraph::GetEdgesFrom

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 161 · prototype

```
TArrayView<const FDirectionalEdge> UE::MovieScene::FDirectedGraph::GetEdgesFrom(uint16 InNode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1472467"></a>

## UE::MovieScene::FDirectedGraph::HasEdgeFrom

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 163 · prototype

```
bool UE::MovieScene::FDirectedGraph::HasEdgeFrom(uint16 InNode) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468162)

<a id="sym-1472468"></a>

## UE::MovieScene::FDirectedGraph::HasEdgeTo

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 165 · prototype

```
bool UE::MovieScene::FDirectedGraph::HasEdgeTo(uint16 InNode) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468163)

<a id="sym-1472469"></a>

## UE::MovieScene::FDirectedGraph::ToString

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 167 · prototype

```
FString UE::MovieScene::FDirectedGraph::ToString(const UE::MovieScene::FDirectedGraphStringParameters & Parameters) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1472470"></a>

## UE::MovieScene::FDirectedGraph::ToString

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 169 · prototype

```
FString UE::MovieScene::FDirectedGraph::ToString(const UE::MovieScene::FDirectedGraphStringParameters & Parameters,TFunctionRef<void (uint16,FStringBuilderBase &)> EmitLabel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1472471"></a>

## UE::MovieScene::FDirectedGraph::FindEdgeStart

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 173 · prototype

```
int32 UE::MovieScene::FDirectedGraph::FindEdgeStart(uint16 FromNode) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468160)

<a id="sym-1472472"></a>

## UE::MovieScene::FDirectedGraph::FindEdgeIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 175 · prototype

```
int32 UE::MovieScene::FDirectedGraph::FindEdgeIndex(const FDirectionalEdge & Edge) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468166)

<a id="sym-1472473"></a>

## UE::MovieScene::FDirectedGraph::EdgeExists

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 177 · prototype

```
bool UE::MovieScene::FDirectedGraph::EdgeExists(const FDirectionalEdge & Edge) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468167)

<a id="sym-1472474"></a>

## UE::MovieScene::FDirectedGraph::IsCyclicImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemDirectedGraph.h, строка 179 · prototype

```
bool UE::MovieScene::FDirectedGraph::IsCyclicImpl(uint16 NodeID,TBitArray<> & Visiting) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468156)

<a id="sym-1472475"></a>

## FMovieSceneEntitySystemGraphNode::FMovieSceneEntitySystemGraphNode

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 55 · function

```
FMovieSceneEntitySystemGraphNode::FMovieSceneEntitySystemGraphNode()
```

AST · строки 55–57

```
56 Инициализирует — : System(nullptr)
57 Пустое тело функции.
```

<a id="sym-1472476"></a>

## FMovieSceneEntitySystemGraphNode::FMovieSceneEntitySystemGraphNode

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 59 · function

```
FMovieSceneEntitySystemGraphNode::FMovieSceneEntitySystemGraphNode(UMovieSceneEntitySystem * InSystem)
```

AST · строки 59–61

```
60 Инициализирует — : System(InSystem)
61 Пустое тело функции.
```

<a id="sym-1472477"></a>

## FMovieSceneEntitySystemGraphNodes::AddStructReferencedObjects

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 75 · prototype

```
void FMovieSceneEntitySystemGraphNodes::AddStructReferencedObjects(FReferenceCollector & Collector) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468171)

<a id="sym-1472478"></a>

## FMovieSceneEntitySystemGraph::FMovieSceneEntitySystemGraph

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 93 · prototype

```
FMovieSceneEntitySystemGraph::FMovieSceneEntitySystemGraph()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468172)

<a id="sym-1472479"></a>

## FMovieSceneEntitySystemGraph::~FMovieSceneEntitySystemGraph

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 94 · prototype

```
FMovieSceneEntitySystemGraph::~FMovieSceneEntitySystemGraph()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468173)

<a id="sym-1472480"></a>

## FMovieSceneEntitySystemGraph::FMovieSceneEntitySystemGraph

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 96 · prototype

```
FMovieSceneEntitySystemGraph::FMovieSceneEntitySystemGraph(const FMovieSceneEntitySystemGraph &)
```

Явное объявление · строки 96–96

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1472481"></a>

## FMovieSceneEntitySystemGraph::operator =

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 97 · prototype

```
void FMovieSceneEntitySystemGraph::operator =(const FMovieSceneEntitySystemGraph &)
```

Явное объявление · строки 97–97

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1472482"></a>

## FMovieSceneEntitySystemGraph::FMovieSceneEntitySystemGraph

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 99 · prototype

```
FMovieSceneEntitySystemGraph::FMovieSceneEntitySystemGraph(FMovieSceneEntitySystemGraph &&)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468174)

<a id="sym-1472483"></a>

## FMovieSceneEntitySystemGraph::operator =

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 100 · prototype

```
FMovieSceneEntitySystemGraph & FMovieSceneEntitySystemGraph::operator =(FMovieSceneEntitySystemGraph &&)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468175)

<a id="sym-1472484"></a>

## FMovieSceneEntitySystemGraph::AddReference

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 102 · prototype

```
void FMovieSceneEntitySystemGraph::AddReference(UMovieSceneEntitySystem * FromReference,UMovieSceneEntitySystem * ToReference)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468177)

<a id="sym-1472485"></a>

## FMovieSceneEntitySystemGraph::RemoveReference

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 104 · prototype

```
void FMovieSceneEntitySystemGraph::RemoveReference(UMovieSceneEntitySystem * FromReference,UMovieSceneEntitySystem * ToReference)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468178)

<a id="sym-1472486"></a>

## FMovieSceneEntitySystemGraph::GatherReferencesFrom

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 108 · function

```
void FMovieSceneEntitySystemGraph::GatherReferencesFrom(const UMovieSceneEntitySystem * FromReference,TArray<UMovieSceneEntitySystem *,Allocator> & OutReferences)
```

AST · строки 108–111

```
110 Вызывает IterateReferences(FromReference, [&OutReferences](UMovieSceneEntitySystem* System){ OutReferences.Add(System); })
```

<a id="sym-1472487"></a>

## FMovieSceneEntitySystemGraph::GatherReferencesFrom::__anon57450c1f0202

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 110 · function

```
FMovieSceneEntitySystemGraph::GatherReferencesFrom::__anon57450c1f0202(UMovieSceneEntitySystem* System)
```

Лямбда AST · строки 110–110

```
110 Захват лямбды — [&OutReferences]
110 Вызывает OutReferences.Add(System)
```

<a id="sym-1472488"></a>

## FMovieSceneEntitySystemGraph::IterateReferencesFrom

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 114 · function

```
void FMovieSceneEntitySystemGraph::IterateReferencesFrom(const UMovieSceneEntitySystem * FromReference,Iter && Iterator)
```

AST · строки 114–121

```
116 Вызывает check(GetGraphID(FromReference) != TNumericLimits<uint16>::Max())
117 Перебор — for (const FDirectionalEdge& Edge : ReferenceGraph.GetEdgesFrom(GetGraphID(FromReference)))
119   Вызывает Iterator(Nodes.Array[Edge.ToNode])
```

<a id="sym-1472489"></a>

## FMovieSceneEntitySystemGraph::GatherReferencesTo

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 125 · function

```
void FMovieSceneEntitySystemGraph::GatherReferencesTo(const UMovieSceneEntitySystem * ToReference,TArray<UMovieSceneEntitySystem *,Allocator> & OutReferences)
```

AST · строки 125–128

```
127 Вызывает IterateReferences(ToReference, [&OutReferences](UMovieSceneEntitySystem* System){ OutReferences.Add(System); })
```

<a id="sym-1472490"></a>

## FMovieSceneEntitySystemGraph::GatherReferencesTo::__anon57450c1f0302

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 127 · function

```
FMovieSceneEntitySystemGraph::GatherReferencesTo::__anon57450c1f0302(UMovieSceneEntitySystem* System)
```

Лямбда AST · строки 127–127

```
127 Захват лямбды — [&OutReferences]
127 Вызывает OutReferences.Add(System)
```

<a id="sym-1472491"></a>

## FMovieSceneEntitySystemGraph::IterateReferencesTo

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 130 · function

```
void FMovieSceneEntitySystemGraph::IterateReferencesTo(const UMovieSceneEntitySystem * ToReference,Iter && Iterator)
```

AST · строки 130–141

```
132 Объявляет — const uint16 ToNode = GetGraphID(ToReference);
133 Вызывает check(ToNode != TNumericLimits<uint16>::Max())
134 Перебор — for (const FDirectionalEdge& Edge : ReferenceGraph.GetEdges())
136   Если (Edge.ToNode == ToNode)
138     Вызывает Iterator(Nodes.Array[Edge.FromNode])
```

<a id="sym-1472492"></a>

## FMovieSceneEntitySystemGraph::IsEmpty

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 143 · function

```
bool FMovieSceneEntitySystemGraph::IsEmpty() const
```

AST · строки 143–146

```
145 Возвращает Nodes.Array.Num() == 0
```

<a id="sym-1472493"></a>

## FMovieSceneEntitySystemGraph::HasReferencesTo

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 148 · function

```
bool FMovieSceneEntitySystemGraph::HasReferencesTo(const UMovieSceneEntitySystem * ToReference) const
```

AST · строки 148–151

```
150 Возвращает ReferenceGraph.HasEdgeTo(GetGraphID(ToReference))
```

<a id="sym-1472494"></a>

## FMovieSceneEntitySystemGraph::HasReferencesFrom

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 153 · function

```
bool FMovieSceneEntitySystemGraph::HasReferencesFrom(const UMovieSceneEntitySystem * FromReference) const
```

AST · строки 153–156

```
155 Возвращает ReferenceGraph.HasEdgeFrom(GetGraphID(FromReference))
```

<a id="sym-1472495"></a>

## FMovieSceneEntitySystemGraph::AddSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 158 · prototype

```
void FMovieSceneEntitySystemGraph::AddSystem(UMovieSceneEntitySystem * InSystem)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468176)

<a id="sym-1472496"></a>

## FMovieSceneEntitySystemGraph::RemoveSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 160 · prototype

```
void FMovieSceneEntitySystemGraph::RemoveSystem(UMovieSceneEntitySystem * InSystem)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468179)

<a id="sym-1472497"></a>

## FMovieSceneEntitySystemGraph::RemoveIrrelevantSystems

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 162 · prototype

```
int32 FMovieSceneEntitySystemGraph::RemoveIrrelevantSystems(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468180)

<a id="sym-1472498"></a>

## FMovieSceneEntitySystemGraph::Shutdown

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 164 · prototype

```
void FMovieSceneEntitySystemGraph::Shutdown()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468192)

<a id="sym-1472499"></a>

## FMovieSceneEntitySystemGraph::NumInPhase

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 166 · prototype

```
int32 FMovieSceneEntitySystemGraph::NumInPhase(UE::MovieScene::ESystemPhase Phase) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468186)

<a id="sym-1472500"></a>

## FMovieSceneEntitySystemGraph::ExecutePhase

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 168 · prototype

```
void FMovieSceneEntitySystemGraph::ExecutePhase(UE::MovieScene::ESystemPhase Phase,UMovieSceneEntitySystemLinker * Linker,FGraphEventArray & OutTasks)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468187)

<a id="sym-1472501"></a>

## FMovieSceneEntitySystemGraph::IteratePhase

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 170 · prototype

```
void FMovieSceneEntitySystemGraph::IteratePhase(UE::MovieScene::ESystemPhase Phase,TFunctionRef<void (UMovieSceneEntitySystem *)> InIter)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468188)

<a id="sym-1472502"></a>

## FMovieSceneEntitySystemGraph::ReconstructTaskSchedule

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 172 · prototype

```
void FMovieSceneEntitySystemGraph::ReconstructTaskSchedule(UE::MovieScene::FEntityManager * EntityManager)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468190)

<a id="sym-1472503"></a>

## FMovieSceneEntitySystemGraph::ScheduleTasks

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 173 · prototype

```
void FMovieSceneEntitySystemGraph::ScheduleTasks(UE::MovieScene::FEntityManager * EntityManager)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468191)

<a id="sym-1472504"></a>

## FMovieSceneEntitySystemGraph::GetSystems

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 175 · prototype

```
TArray<UMovieSceneEntitySystem * > FMovieSceneEntitySystemGraph::GetSystems() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468184)

<a id="sym-1472505"></a>

## FMovieSceneEntitySystemGraph::FindSystemOfType

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 178 · function

```
SystemType * FMovieSceneEntitySystemGraph::FindSystemOfType() const
```

AST · строки 178–181

```
180 Возвращает CastChecked<SystemType>(FindSystemOfType(SystemType::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-1472506"></a>

## FMovieSceneEntitySystemGraph::FindSystemOfType

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 183 · prototype

```
UMovieSceneEntitySystem * FMovieSceneEntitySystemGraph::FindSystemOfType(TSubclassOf<UMovieSceneEntitySystem> InClassType) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468185)

<a id="sym-1472507"></a>

## FMovieSceneEntitySystemGraph::DebugPrint

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 185 · prototype

```
void FMovieSceneEntitySystemGraph::DebugPrint() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468182)

<a id="sym-1472508"></a>

## FMovieSceneEntitySystemGraph::ToString

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 187 · prototype

```
FString FMovieSceneEntitySystemGraph::ToString() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468183)

<a id="sym-1472509"></a>

## FMovieSceneEntitySystemGraph::GetGraphID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 192 · prototype

```
uint16 FMovieSceneEntitySystemGraph::GetGraphID(const UMovieSceneEntitySystem * InSystem)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468193)

Комментарий исходника

```
Implementation function that means we don't need to #include the entity system
```

<a id="sym-1472510"></a>

## FMovieSceneEntitySystemGraph::UpdateCache

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 194 · prototype

```
void FMovieSceneEntitySystemGraph::UpdateCache()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468181)

<a id="sym-1472511"></a>

## FMovieSceneEntitySystemGraph::ExecutePhase

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemGraphs.h, строка 197 · prototype

```
void FMovieSceneEntitySystemGraph::ExecutePhase(UE::MovieScene::ESystemPhase Phase,const ArrayType & RetrieveEntries,UMovieSceneEntitySystemLinker * Linker,FGraphEventArray & OutTasks)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468189)

<a id="sym-1472512"></a>

## UE::MovieScene::RegisterCustomEntitySystemLinkerRole

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 61 · prototype

```
EEntitySystemLinkerRole UE::MovieScene::RegisterCustomEntitySystemLinkerRole()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468195)

Комментарий исходника

```
Register a new custom linker role
```

<a id="sym-1472513"></a>

## UE::MovieScene::FSystemFilter::FSystemFilter

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 67 · prototype

```
UE::MovieScene::FSystemFilter::FSystemFilter()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468196)

Комментарий исходника

```
Constructs a default filter that allows all systems
```

<a id="sym-1472514"></a>

## UE::MovieScene::FSystemFilter::CheckSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 71 · function

```
bool UE::MovieScene::FSystemFilter::CheckSystem() const
```

AST · строки 71–74

```
73 Возвращает CheckSystem(SystemClass::StaticClass())
```

<a id="sym-1472515"></a>

## UE::MovieScene::FSystemFilter::CheckSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 77 · prototype

```
bool UE::MovieScene::FSystemFilter::CheckSystem(TSubclassOf<UMovieSceneEntitySystem> InClass) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468197)

Комментарий исходника

```
Checks whether the given system class passes all filters
```

<a id="sym-1472516"></a>

## UE::MovieScene::FSystemFilter::CheckSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 79 · prototype

```
bool UE::MovieScene::FSystemFilter::CheckSystem(const UMovieSceneEntitySystem * InSystem) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468198)

Комментарий исходника

```
Checks whether the given system passes all filters
```

<a id="sym-1472517"></a>

## UE::MovieScene::FSystemFilter::SetAllowedCategories

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 82 · prototype

```
void UE::MovieScene::FSystemFilter::SetAllowedCategories(EEntitySystemCategory InCategory)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468199)

Комментарий исходника

```
Sets system categories that are allowed
```

<a id="sym-1472518"></a>

## UE::MovieScene::FSystemFilter::AllowCategory

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 84 · prototype

```
void UE::MovieScene::FSystemFilter::AllowCategory(EEntitySystemCategory InCategory)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468200)

Комментарий исходника

```
Add system categories to be allowed
```

<a id="sym-1472519"></a>

## UE::MovieScene::FSystemFilter::SetDisallowedCategories

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 86 · prototype

```
void UE::MovieScene::FSystemFilter::SetDisallowedCategories(EEntitySystemCategory InCategory)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468201)

Комментарий исходника

```
Sets system categories that are disallowed
```

<a id="sym-1472520"></a>

## UE::MovieScene::FSystemFilter::DisallowCategory

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 88 · prototype

```
void UE::MovieScene::FSystemFilter::DisallowCategory(EEntitySystemCategory InCategory)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468202)

Комментарий исходника

```
Add system categories to be disallowed
```

<a id="sym-1472521"></a>

## UE::MovieScene::FSystemFilter::AllowSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 91 · prototype

```
void UE::MovieScene::FSystemFilter::AllowSystem(TSubclassOf<UMovieSceneEntitySystem> InClass)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468203)

Комментарий исходника

```
Specifically allow the given system type
```

<a id="sym-1472522"></a>

## UE::MovieScene::FSystemFilter::DisallowSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 93 · prototype

```
void UE::MovieScene::FSystemFilter::DisallowSystem(TSubclassOf<UMovieSceneEntitySystem> InClass)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468204)

Комментарий исходника

```
Specifically disallow the given system type
```

<a id="sym-1472523"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 105 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FMovieSceneEntitySystemLinkerEvent,UMovieSceneEntitySystemLinker *)
```

Явное объявление · строки 105–105

```
Объявляет многоадресный делегат. Аргументы объявления — (FMovieSceneEntitySystemLinkerEvent,UMovieSceneEntitySystemLinker *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1472524"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 106 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FMovieSceneEntitySystemLinkerAROEvent,UMovieSceneEntitySystemLinker *,FReferenceCollector &)
```

Явное объявление · строки 106–106

```
Объявляет многоадресный делегат. Аргументы объявления — (FMovieSceneEntitySystemLinkerAROEvent,UMovieSceneEntitySystemLinker *,FReferenceCollector &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1472525"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 107 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FMovieSceneEntitySystemLinkerWorldEvent,UMovieSceneEntitySystemLinker *,UWorld *)
```

Явное объявление · строки 107–107

```
Объявляет многоадресный делегат. Аргументы объявления — (FMovieSceneEntitySystemLinkerWorldEvent,UMovieSceneEntitySystemLinker *,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1472526"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 108 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FMovieSceneEntitySystemLinkerPostSpawnEvent,UMovieSceneEntitySystemLinker *)
```

Явное объявление · строки 108–108

```
Объявляет многоадресный делегат. Аргументы объявления — (FMovieSceneEntitySystemLinkerPostSpawnEvent,UMovieSceneEntitySystemLinker *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1472527"></a>

## UMovieSceneEntitySystemLinker::UMovieSceneEntitySystemLinker

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 137 · prototype

```
UMovieSceneEntitySystemLinker::UMovieSceneEntitySystemLinker(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468205)

Комментарий исходника

```
Constructs a new linker
```

<a id="sym-1472528"></a>

## UMovieSceneEntitySystemLinker::GetComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 140 · prototype

```
FComponentRegistry * UMovieSceneEntitySystemLinker::GetComponents()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468210)

Комментарий исходника

```
Gets the global component registry
```

<a id="sym-1472529"></a>

## UMovieSceneEntitySystemLinker::FindOrCreateLinker

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 143 · prototype

```
UMovieSceneEntitySystemLinker * UMovieSceneEntitySystemLinker::FindOrCreateLinker(UObject * PreferredOuter,UE::MovieScene::EEntitySystemLinkerRole LinkerRole,const TCHAR * Name=TEXT ("DefaultMovieSceneEntitySystemLinker"))
```

[Разбор связанной реализации](symbols-1469.md#sym-1468208)

Комментарий исходника

```
Finds or creates a named linker
```

<a id="sym-1472530"></a>

## UMovieSceneEntitySystemLinker::CreateLinker

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 145 · prototype

```
UMovieSceneEntitySystemLinker * UMovieSceneEntitySystemLinker::CreateLinker(UObject * PreferredOuter,UE::MovieScene::EEntitySystemLinkerRole LinkerRole)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468209)

Комментарий исходника

```
Creates a new linker
```

<a id="sym-1472531"></a>

## UMovieSceneEntitySystemLinker::GetInstanceRegistry

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 148 · function

```
FInstanceRegistry * UMovieSceneEntitySystemLinker::GetInstanceRegistry()
```

AST · строки 148–152

```
150 Вызывает check(InstanceRegistry.IsValid())
151 Возвращает InstanceRegistry.Get()
```

<a id="sym-1472532"></a>

## UMovieSceneEntitySystemLinker::GetInstanceRegistry

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 155 · function

```
const FInstanceRegistry * UMovieSceneEntitySystemLinker::GetInstanceRegistry() const
```

AST · строки 155–159

```
157 Вызывает check(InstanceRegistry.IsValid())
158 Возвращает InstanceRegistry.Get()
```

<a id="sym-1472533"></a>

## UMovieSceneEntitySystemLinker::LinkSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 162 · function

```
SystemType * UMovieSceneEntitySystemLinker::LinkSystem()
```

AST · строки 162–165

```
164 Возвращает CastChecked<SystemType>(LinkSystem(SystemType::StaticClass()))
```

<a id="sym-1472534"></a>

## UMovieSceneEntitySystemLinker::LinkSystemIfAllowed

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 169 · function

```
SystemType * UMovieSceneEntitySystemLinker::LinkSystemIfAllowed()
```

AST · строки 169–172

```
171 Возвращает Cast<SystemType>(LinkSystemIfAllowed(SystemType::StaticClass()))
```

<a id="sym-1472535"></a>

## UMovieSceneEntitySystemLinker::FindSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 175 · function

```
SystemType * UMovieSceneEntitySystemLinker::FindSystem() const
```

AST · строки 175–178

```
177 Возвращает CastChecked<SystemType>(FindSystem(SystemType::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-1472536"></a>

## UMovieSceneEntitySystemLinker::LinkSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 180 · prototype

```
UMovieSceneEntitySystem * UMovieSceneEntitySystemLinker::LinkSystem(TSubclassOf<UMovieSceneEntitySystem> InClassType)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468235)

<a id="sym-1472537"></a>

## UMovieSceneEntitySystemLinker::LinkSystemIfAllowed

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 181 · prototype

```
UMovieSceneEntitySystem * UMovieSceneEntitySystemLinker::LinkSystemIfAllowed(TSubclassOf<UMovieSceneEntitySystem> InClassType)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468236)

<a id="sym-1472538"></a>

## UMovieSceneEntitySystemLinker::FindSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 183 · prototype

```
UMovieSceneEntitySystem * UMovieSceneEntitySystemLinker::FindSystem(TSubclassOf<UMovieSceneEntitySystem> Class) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468238)

<a id="sym-1472539"></a>

## UMovieSceneEntitySystemLinker::AddReferencedObjects

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 185 · prototype

```
void UMovieSceneEntitySystemLinker::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468234)

<a id="sym-1472540"></a>

## UMovieSceneEntitySystemLinker::GetSystemFilter

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 190 · function

```
UE::MovieScene::FSystemFilter & UMovieSceneEntitySystemLinker::GetSystemFilter()
```

Границы Ctags · строки 190–193

```
192 Возвращает SystemFilter
```

<a id="sym-1472541"></a>

## UMovieSceneEntitySystemLinker::GetLinkerRole

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 198 · function

```
UE::MovieScene::EEntitySystemLinkerRole UMovieSceneEntitySystemLinker::GetLinkerRole() const
```

AST · строки 198–201

```
200 Возвращает Role
```

<a id="sym-1472542"></a>

## UMovieSceneEntitySystemLinker::SetLinkerRole

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 206 · function

```
void UMovieSceneEntitySystemLinker::SetLinkerRole(UE::MovieScene::EEntitySystemLinkerRole InRole)
```

Выполняет присваивание Role из InRole. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 206–209

```
208 Записывает в Role значение InRole
```

<a id="sym-1472543"></a>

## UMovieSceneEntitySystemLinker::Reset

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 214 · prototype

```
void UMovieSceneEntitySystemLinker::Reset()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468207)

Комментарий исходника

```
Completely reset this linker back to its default state, abandoning all systems and destroying all entities
```

<a id="sym-1472544"></a>

## UMovieSceneEntitySystemLinker::GetWorld

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 219 · function

```
UWorld * UMovieSceneEntitySystemLinker::GetWorld() const
```

AST · строки 219–219

```
219 Возвращает WeakWorld.IsValid() ? WeakWorld.Get() : Super::GetWorld()
```

<a id="sym-1472545"></a>

## UMovieSceneEntitySystemLinker::SetWorld

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 224 · function

```
void UMovieSceneEntitySystemLinker::SetWorld(UWorld * InWorld)
```

Выполняет присваивание WeakWorld из InWorld. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 224–224

```
224 Записывает в WeakWorld значение InWorld
```

<a id="sym-1472546"></a>

## UMovieSceneEntitySystemLinker::RegisterExtension

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 232 · function

```
UE::MovieScene::TEntitySystemLinkerExtensionID<ExtensionType> UMovieSceneEntitySystemLinker::RegisterExtension()
```

AST · строки 232–235

```
234 Возвращает UE::MovieScene::TEntitySystemLinkerExtensionID<ExtensionType>(RegisterExtension().ID)
```

<a id="sym-1472547"></a>

## UMovieSceneEntitySystemLinker::AddExtension

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 244 · function

```
void UMovieSceneEntitySystemLinker::AddExtension(UE::MovieScene::TEntitySystemLinkerExtensionID<ExtensionType> InID,ExtensionType * InExtension)
```

AST · строки 244–255

```
246 Объявляет — const int32 Index = InID.ID;
247 Если (!ExtensionsByID.IsValidIndex(Index))
249   Вызывает ExtensionsByID.Insert(Index, InExtension)
251 Иначе
253   Вызывает check(ExtensionsByID[Index] == InExtension)
```

<a id="sym-1472548"></a>

## UMovieSceneEntitySystemLinker::AddExtension

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 264 · function

```
void UMovieSceneEntitySystemLinker::AddExtension(ExtensionType * InExtension)
```

AST · строки 264–267

```
266 Вызывает AddExtension(ExtensionType::GetExtensionID(), InExtension)
```

<a id="sym-1472549"></a>

## UMovieSceneEntitySystemLinker::FindExtension

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 276 · function

```
ExtensionType * UMovieSceneEntitySystemLinker::FindExtension(UE::MovieScene::TEntitySystemLinkerExtensionID<ExtensionType> InID) const
```

AST · строки 276–285

```
278 Объявляет — const int32 Index = InID.ID;
279 Если (ExtensionsByID.IsValidIndex(Index))
281   Возвращает static_cast<ExtensionType*>(ExtensionsByID[Index])
284 Возвращает nullptr
```

<a id="sym-1472550"></a>

## UMovieSceneEntitySystemLinker::FindExtension

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 295 · function

```
ExtensionType * UMovieSceneEntitySystemLinker::FindExtension() const
```

AST · строки 295–304

```
297 Объявляет — const int32 Index = ExtensionType::GetExtensionID().ID;
298 Если (ExtensionsByID.IsValidIndex(Index))
300   Возвращает static_cast<ExtensionType*>(ExtensionsByID[Index])
303 Возвращает nullptr
```

<a id="sym-1472551"></a>

## UMovieSceneEntitySystemLinker::RemoveExtension

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 312 · function

```
void UMovieSceneEntitySystemLinker::RemoveExtension(UE::MovieScene::FEntitySystemLinkerExtensionID ExtensionID)
```

AST · строки 312–319

```
314 Объявляет — const int32 Index = ExtensionID.ID;
315 Если (ExtensionsByID.IsValidIndex(Index))
317   Вызывает ExtensionsByID.RemoveAt(Index)
```

<a id="sym-1472552"></a>

## UMovieSceneEntitySystemLinker::SystemLinked

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 325 · prototype

```
void UMovieSceneEntitySystemLinker::SystemLinked(UMovieSceneEntitySystem * InSystem)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468212)

<a id="sym-1472553"></a>

## UMovieSceneEntitySystemLinker::SystemUnlinked

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 326 · prototype

```
void UMovieSceneEntitySystemLinker::SystemUnlinked(UMovieSceneEntitySystem * InSystem)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468213)

<a id="sym-1472554"></a>

## UMovieSceneEntitySystemLinker::HasLinkedSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 328 · prototype

```
bool UMovieSceneEntitySystemLinker::HasLinkedSystem(const uint16 GlobalDependencyGraphID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468214)

<a id="sym-1472555"></a>

## UMovieSceneEntitySystemLinker::LinkRelevantSystems

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 330 · prototype

```
void UMovieSceneEntitySystemLinker::LinkRelevantSystems()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468239)

<a id="sym-1472556"></a>

## UMovieSceneEntitySystemLinker::UnlinkIrrelevantSystems

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 331 · prototype

```
void UMovieSceneEntitySystemLinker::UnlinkIrrelevantSystems()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468240)

<a id="sym-1472557"></a>

## UMovieSceneEntitySystemLinker::AutoLinkRelevantSystems

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 332 · prototype

```
void UMovieSceneEntitySystemLinker::AutoLinkRelevantSystems()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468241)

<a id="sym-1472558"></a>

## UMovieSceneEntitySystemLinker::AutoUnlinkIrrelevantSystems

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 333 · prototype

```
void UMovieSceneEntitySystemLinker::AutoUnlinkIrrelevantSystems()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468242)

<a id="sym-1472559"></a>

## UMovieSceneEntitySystemLinker::HasStructureChangedSinceLastRun

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 335 · prototype

```
bool UMovieSceneEntitySystemLinker::HasStructureChangedSinceLastRun() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468219)

<a id="sym-1472560"></a>

## UMovieSceneEntitySystemLinker::InvalidateObjectBinding

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 337 · prototype

```
void UMovieSceneEntitySystemLinker::InvalidateObjectBinding(const FGuid & ObjectBindingID,FInstanceHandle InstanceHandle)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468211)

<a id="sym-1472561"></a>

## UMovieSceneEntitySystemLinker::CleanupInvalidBoundObjects

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 338 · prototype

```
void UMovieSceneEntitySystemLinker::CleanupInvalidBoundObjects()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468216)

<a id="sym-1472562"></a>

## UMovieSceneEntitySystemLinker::StartEvaluation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 340 · prototype

```
bool UMovieSceneEntitySystemLinker::StartEvaluation()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468220)

<a id="sym-1472563"></a>

## UMovieSceneEntitySystemLinker::GetRunner

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 341 · prototype

```
TSharedRef<FMovieSceneEntitySystemRunner> UMovieSceneEntitySystemLinker::GetRunner() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468221)

<a id="sym-1472564"></a>

## UMovieSceneEntitySystemLinker::PostInstantation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 342 · prototype

```
void UMovieSceneEntitySystemLinker::PostInstantation()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468222)

<a id="sym-1472565"></a>

## UMovieSceneEntitySystemLinker::EndEvaluation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 343 · prototype

```
void UMovieSceneEntitySystemLinker::EndEvaluation()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468223)

<a id="sym-1472566"></a>

## UMovieSceneEntitySystemLinker::ResetRunner

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 345 · prototype

```
void UMovieSceneEntitySystemLinker::ResetRunner()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468230)

<a id="sym-1472567"></a>

## UMovieSceneEntitySystemLinker::DestroyInstanceImmediately

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 347 · prototype

```
void UMovieSceneEntitySystemLinker::DestroyInstanceImmediately(UE::MovieScene::FRootInstanceHandle Instance)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468231)

<a id="sym-1472568"></a>

## UMovieSceneEntitySystemLinker::GetActiveRunner

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 350 · function

```
FMovieSceneEntitySystemRunner * UMovieSceneEntitySystemLinker::GetActiveRunner() const
```

AST · строки 350–350

```
350 Возвращает &GetRunner().Get()
```

<a id="sym-1472569"></a>

## UMovieSceneEntitySystemLinker::LinkSystemImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 354 · prototype

```
UMovieSceneEntitySystem * UMovieSceneEntitySystemLinker::LinkSystemImpl(TSubclassOf<UMovieSceneEntitySystem> InClassType)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468237)

<a id="sym-1472570"></a>

## UMovieSceneEntitySystemLinker::HandlePreGarbageCollection

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 356 · prototype

```
void UMovieSceneEntitySystemLinker::HandlePreGarbageCollection()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468224)

<a id="sym-1472571"></a>

## UMovieSceneEntitySystemLinker::HandlePostGarbageCollection

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 357 · prototype

```
void UMovieSceneEntitySystemLinker::HandlePostGarbageCollection()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468225)

<a id="sym-1472572"></a>

## UMovieSceneEntitySystemLinker::TagInvalidBoundObjects

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 359 · prototype

```
void UMovieSceneEntitySystemLinker::TagInvalidBoundObjects()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468217)

<a id="sym-1472573"></a>

## UMovieSceneEntitySystemLinker::CleanGarbage

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 360 · prototype

```
void UMovieSceneEntitySystemLinker::CleanGarbage()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468227)

<a id="sym-1472574"></a>

## UMovieSceneEntitySystemLinker::OnWorldCleanup

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 362 · prototype

```
void UMovieSceneEntitySystemLinker::OnWorldCleanup(UWorld * InWorld,bool bSessionEnded,bool bCleanupResources)
```

Реализация для этой записи пока не установлена.

<a id="sym-1472575"></a>

## UMovieSceneEntitySystemLinker::OnObjectsReplaced

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 363 · prototype

```
void UMovieSceneEntitySystemLinker::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468232)

<a id="sym-1472576"></a>

## UMovieSceneEntitySystemLinker::BeginDestroy

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 365 · prototype

```
void UMovieSceneEntitySystemLinker::BeginDestroy()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468215)

<a id="sym-1472577"></a>

## UMovieSceneEntitySystemLinker::RegisterExtension

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinker.h, строка 367 · prototype

```
UE::MovieScene::FEntitySystemLinkerExtensionID UMovieSceneEntitySystemLinker::RegisterExtension()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468206)

<a id="sym-1472578"></a>

## UE::MovieScene::TEntitySystemLinkerExtensionID::TEntitySystemLinkerExtensionID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinkerExtension.h, строка 22 · function

```
UE::MovieScene::TEntitySystemLinkerExtensionID::TEntitySystemLinkerExtensionID(int32 InID)
```

AST · строки 22–24

```
23 Инициализирует — : FEntitySystemLinkerExtensionID{ InID }
24 Пустое тело функции.
```

<a id="sym-1472579"></a>

## UE::MovieScene::TSharedEntitySystemLinkerExtension::TSharedEntitySystemLinkerExtension

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinkerSharedExtension.h, строка 18 · function

```
UE::MovieScene::TSharedEntitySystemLinkerExtension::TSharedEntitySystemLinkerExtension(UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 18–22

```
19 Инициализирует — : WeakLinker(Linker)
21 Вызывает Linker->AddExtension(ExtensionType::GetExtensionID(), static_cast<ExtensionType*>(this))
```

<a id="sym-1472580"></a>

## UE::MovieScene::TSharedEntitySystemLinkerExtension::~TSharedEntitySystemLinkerExtension

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemLinkerSharedExtension.h, строка 24 · function

```
UE::MovieScene::TSharedEntitySystemLinkerExtension::~TSharedEntitySystemLinkerExtension()
```

AST · строки 24–30

```
26 Если (UMovieSceneEntitySystemLinker* Linker = WeakLinker.Get())
28   Вызывает Linker->RemoveExtension(ExtensionType::GetExtensionID())
```

<a id="sym-1472581"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 71 · prototype

```
DECLARE_MULTICAST_DELEGATE(FMovieSceneEntitySystemEventTriggers)
```

Явное объявление · строки 71–71

```
Объявляет многоадресный делегат. Аргументы объявления — (FMovieSceneEntitySystemEventTriggers). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1472582"></a>

## FMovieSceneEntitySystemRunner::~FMovieSceneEntitySystemRunner

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 84 · prototype

```
FMovieSceneEntitySystemRunner::~FMovieSceneEntitySystemRunner()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468247)

Комментарий исходника

```
Destructor
```

<a id="sym-1472583"></a>

## FMovieSceneEntitySystemRunner::GetQueuedUpdateCount

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 87 · prototype

```
int32 FMovieSceneEntitySystemRunner::GetQueuedUpdateCount() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468252)

Комментарий исходника

```
Gets how many instances are in the update queue.
```

<a id="sym-1472584"></a>

## FMovieSceneEntitySystemRunner::HasQueuedUpdates

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 89 · prototype

```
bool FMovieSceneEntitySystemRunner::HasQueuedUpdates() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468253)

Комментарий исходника

```
Returns whether this runner has any outstanding updates.
```

<a id="sym-1472585"></a>

## FMovieSceneEntitySystemRunner::HasQueuedUpdates

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 91 · prototype

```
bool FMovieSceneEntitySystemRunner::HasQueuedUpdates(FInstanceHandle Instance) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468254)

Комментарий исходника

```
Returns whether the given instance is queued for any updates.
```

<a id="sym-1472586"></a>

## FMovieSceneEntitySystemRunner::QueueUpdate

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 93 · prototype

```
void FMovieSceneEntitySystemRunner::QueueUpdate(const FMovieSceneContext & Context,FInstanceHandle Instance,UE::MovieScene::ERunnerUpdateFlags UpdateFlags=UE::MovieScene::ERunnerUpdateFlags::None)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468256)

Комментарий исходника

```
Queue the given instance for an update with the given context.
```

<a id="sym-1472587"></a>

## FMovieSceneEntitySystemRunner::QueueUpdate

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 94 · prototype

```
void FMovieSceneEntitySystemRunner::QueueUpdate(const FMovieSceneContext & Context,FInstanceHandle Instance,FSimpleDelegate && InOnFlushedDelegate,UE::MovieScene::ERunnerUpdateFlags UpdateFlags=UE::MovieScene::ERunnerUpdateFlags::None)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468257)

<a id="sym-1472588"></a>

## FMovieSceneEntitySystemRunner::QueueFinalUpdate

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 100 · prototype

```
bool FMovieSceneEntitySystemRunner::QueueFinalUpdate(FInstanceHandle Instance)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468258)

Комментарий исходника

```
Queue a final update for the specified instance, optionally destroying it after finishing it
@return true if the update requires a flush, or false if it was finished and/or destroyed immediately without requiring a flush
```

<a id="sym-1472589"></a>

## FMovieSceneEntitySystemRunner::QueueFinalUpdate

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 101 · prototype

```
bool FMovieSceneEntitySystemRunner::QueueFinalUpdate(FInstanceHandle Instance,FSimpleDelegate && InOnLastFlushDelegate)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468259)

<a id="sym-1472590"></a>

## FMovieSceneEntitySystemRunner::QueueFinalUpdateAndDestroy

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 102 · prototype

```
bool FMovieSceneEntitySystemRunner::QueueFinalUpdateAndDestroy(FInstanceHandle Instance)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468260)

<a id="sym-1472591"></a>

## FMovieSceneEntitySystemRunner::QueueFinalUpdateAndDestroy

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 103 · prototype

```
bool FMovieSceneEntitySystemRunner::QueueFinalUpdateAndDestroy(FInstanceHandle Instance,FSimpleDelegate && InOnLastFlushDelegate)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468261)

<a id="sym-1472592"></a>

## FMovieSceneEntitySystemRunner::AbandonAndDestroyInstance

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 108 · prototype

```
void FMovieSceneEntitySystemRunner::AbandonAndDestroyInstance(FInstanceHandle Instance)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468263)

Комментарий исходника

```
Abandon the specified instance handle and destroy it immediately. May flush this runner if necessary
```

<a id="sym-1472593"></a>

## FMovieSceneEntitySystemRunner::AbandonAndDestroyInstance

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 109 · prototype

```
void FMovieSceneEntitySystemRunner::AbandonAndDestroyInstance(FInstanceHandle Instance,FSimpleDelegate && InOnLastFlushDelegate)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468264)

<a id="sym-1472594"></a>

## FMovieSceneEntitySystemRunner::Flush

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 118 · prototype

```
void FMovieSceneEntitySystemRunner::Flush(double BudgetMs=0.f,UE::MovieScene::ERunnerFlushState TargetState=UE::MovieScene::ERunnerFlushState::None)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468268)

Комментарий исходника

```
Flushes the update queue and applies any outstanding evaluation logic

@param BudgetMs      A budget (in milliseconds) to use for evaluation. Evaluation will cease prematurely once this budget is spent
                     and will process the outstanding work on the next call to Flush. A value of 0.0 signifies no budget - the queue
                     will be fully processed without leaving any outstanding work
```

<a id="sym-1472595"></a>

## FMovieSceneEntitySystemRunner::FlushOutstanding

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 128 · prototype

```
void FMovieSceneEntitySystemRunner::FlushOutstanding(double BudgetMs=0.f,UE::MovieScene::ERunnerFlushState TargetState=UE::MovieScene::ERunnerFlushState::None)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468269)

Комментарий исходника

```
Flushes any outstanding update tasks in the current evaluation scope with a given budget. Only performs work if this runner is part-way through an evaluation

@param BudgetMs      A budget (in milliseconds) to use for evaluation. Evaluation will cease prematurely once this budget is spent
                     and will process the outstanding work on the next call to Flush. A value of 0.0 signifies no budget - the queue
                     will be fully processed without leaving any outstanding work
@param TargetState   The desired state to reach. The runner will stop flushing as soon as all the states specified in TargetState have been flushed.
```

<a id="sym-1472596"></a>

## FMovieSceneEntitySystemRunner::ResetFlushState

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 134 · prototype

```
void FMovieSceneEntitySystemRunner::ResetFlushState()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468270)

Комментарий исходника

```
Called in the event that the structure of the entity manager has been unexpectedly changed while this runner is active.
This allows the runner to be reset so it runs from the start of its evaluation loop next time it is evaluated, rather than half-way through
```

<a id="sym-1472597"></a>

## FMovieSceneEntitySystemRunner::DiscardQueuedUpdates

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 139 · prototype

```
void FMovieSceneEntitySystemRunner::DiscardQueuedUpdates(FInstanceHandle Instance)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468271)

Комментарий исходника

```
Discard any queued updates for the specified sequence instance.
```

<a id="sym-1472598"></a>

## FMovieSceneEntitySystemRunner::GetCurrentPhase

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 142 · function

```
UE::MovieScene::ESystemPhase FMovieSceneEntitySystemRunner::GetCurrentPhase() const
```

AST · строки 142–145

```
144 Возвращает CurrentPhase
```

<a id="sym-1472599"></a>

## FMovieSceneEntitySystemRunner::IsCurrentlyEvaluating

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 150 · prototype

```
bool FMovieSceneEntitySystemRunner::IsCurrentlyEvaluating() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468250)

Комментарий исходника

```
Check whether this runner is currently inside an active evaluation loop
```

<a id="sym-1472600"></a>

## FMovieSceneEntitySystemRunner::IsUpdatingSequence

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 155 · prototype

```
bool FMovieSceneEntitySystemRunner::IsUpdatingSequence() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468251)

Комментарий исходника

```
Check whether this runner is currently updating a sequence
```

<a id="sym-1472601"></a>

## FMovieSceneEntitySystemRunner::FlushSingleEvaluationPhase

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 162 · prototype

```
bool FMovieSceneEntitySystemRunner::FlushSingleEvaluationPhase()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468286)

Комментарий исходника

```
Run a single evaluation phase

@return Whether the phase was run
```

<a id="sym-1472602"></a>

## FMovieSceneEntitySystemRunner::GetLinker

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 166 · function

```
UMovieSceneEntitySystemLinker * FMovieSceneEntitySystemRunner::GetLinker() const
```

Возвращает результат WeakLinker.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает WeakLinker.Get()
```

<a id="sym-1472603"></a>

## FMovieSceneEntitySystemRunner::IsValid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 167 · function

```
bool FMovieSceneEntitySystemRunner::IsValid() const
```

Возвращает результат WeakLinker.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–167

```
167 Возвращает WeakLinker.IsValid()
```

<a id="sym-1472604"></a>

## FMovieSceneEntitySystemRunner::GetEntityManager

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 169 · prototype

```
FEntityManager * FMovieSceneEntitySystemRunner::GetEntityManager() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468248)

<a id="sym-1472605"></a>

## FMovieSceneEntitySystemRunner::GetInstanceRegistry

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 170 · prototype

```
FInstanceRegistry * FMovieSceneEntitySystemRunner::GetInstanceRegistry() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468249)

<a id="sym-1472606"></a>

## FMovieSceneEntitySystemRunner::AttachToLinker

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 175 · function

```
void FMovieSceneEntitySystemRunner::AttachToLinker(UMovieSceneEntitySystemLinker * InLinker)
```

AST · строки 175–175

```
175 Пустое тело функции.
```

<a id="sym-1472607"></a>

## FMovieSceneEntitySystemRunner::IsAttachedToLinker

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 177 · function

```
bool FMovieSceneEntitySystemRunner::IsAttachedToLinker() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–177

```
177 Возвращает IsValid()
```

<a id="sym-1472608"></a>

## FMovieSceneEntitySystemRunner::DetachFromLinker

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 179 · function

```
void FMovieSceneEntitySystemRunner::DetachFromLinker()
```

AST · строки 179–179

```
179 Пустое тело функции.
```

<a id="sym-1472609"></a>

## FMovieSceneEntitySystemRunner::MarkForUpdate

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 185 · prototype

```
void FMovieSceneEntitySystemRunner::MarkForUpdate(FInstanceHandle InInstanceHandle,UE::MovieScene::ERunnerUpdateFlags UpdateFlags)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468284)

<a id="sym-1472610"></a>

## FMovieSceneEntitySystemRunner::GetQueuedEventTriggers

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 186 · prototype

```
FMovieSceneEntitySystemEventTriggers & FMovieSceneEntitySystemRunner::GetQueuedEventTriggers()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468285)

<a id="sym-1472611"></a>

## FMovieSceneEntitySystemRunner::FMovieSceneEntitySystemRunner

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 189 · prototype

```
FMovieSceneEntitySystemRunner::FMovieSceneEntitySystemRunner()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468245)

Комментарий исходника

```
Creates an unbound runner
```

<a id="sym-1472612"></a>

## FMovieSceneEntitySystemRunner::FMovieSceneEntitySystemRunner

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 191 · prototype

```
FMovieSceneEntitySystemRunner::FMovieSceneEntitySystemRunner(UMovieSceneEntitySystemLinker * InLinker)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468246)

Комментарий исходника

```
Create a bound runner
```

<a id="sym-1472613"></a>

## FMovieSceneEntitySystemRunner::QueueFinalUpdateImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 198 · prototype

```
bool FMovieSceneEntitySystemRunner::QueueFinalUpdateImpl(FInstanceHandle Instance,FSimpleDelegate && InOnLastFlushDelegate,bool bDestroyInstance)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468262)

Комментарий исходника

```
Queue the final update of a given instance, optionally destroying it after is finishes
```

<a id="sym-1472614"></a>

## FMovieSceneEntitySystemRunner::FlushNext

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 206 · prototype

```
UE::MovieScene::ERunnerFlushResult FMovieSceneEntitySystemRunner::FlushNext(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468267)

Комментарий исходника

```
Flush the next item in our update loop based off the contents of FlushState

@param  Linker   The linker we are arrached to
@return True if the loop is allowed to continue, or false if we should not flush any more
```

<a id="sym-1472615"></a>

## FMovieSceneEntitySystemRunner::StartEvaluation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 212 · prototype

```
UE::MovieScene::ERunnerFlushResult FMovieSceneEntitySystemRunner::StartEvaluation(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468265)

Комментарий исходника

```
Set up initial state before any evaluation runs. Only called once regardless of the number of pending updates we have to process
Primarily used for setting up external 'is evaluating' flags for re-entrancy and async checks.
```

<a id="sym-1472616"></a>

## FMovieSceneEntitySystemRunner::GameThread_ConditionalRecompile

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 215 · prototype

```
UE::MovieScene::ERunnerFlushResult FMovieSceneEntitySystemRunner::GameThread_ConditionalRecompile(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468274)

Комментарий исходника

```
Execute any pending conditional recompiles on the currently queued update requests
```

<a id="sym-1472617"></a>

## FMovieSceneEntitySystemRunner::GameThread_UpdateSequenceInstances

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 217 · prototype

```
UE::MovieScene::ERunnerFlushResult FMovieSceneEntitySystemRunner::GameThread_UpdateSequenceInstances(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468275)

Комментарий исходника

```
Update sequence instances based on currently queued update requests, or outstanding dissected updates
```

<a id="sym-1472618"></a>

## FMovieSceneEntitySystemRunner::GameThread_ReimportSequenceInstances

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 219 · prototype

```
UE::MovieScene::ERunnerFlushResult FMovieSceneEntitySystemRunner::GameThread_ReimportSequenceInstances(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468276)

Комментарий исходника

```
Re-update sequence instances after a recompile on a partially evaluated sequence
```

<a id="sym-1472619"></a>

## FMovieSceneEntitySystemRunner::GameThread_SpawnPhase

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 221 · prototype

```
UE::MovieScene::ERunnerFlushResult FMovieSceneEntitySystemRunner::GameThread_SpawnPhase(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468277)

Комментарий исходника

```
Execute the spawn phase of the entity system graph, if there is anything to do
```

<a id="sym-1472620"></a>

## FMovieSceneEntitySystemRunner::GameThread_InstantiationPhase

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 223 · prototype

```
UE::MovieScene::ERunnerFlushResult FMovieSceneEntitySystemRunner::GameThread_InstantiationPhase(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468278)

Комментарий исходника

```
Execute the instantiation phase of the entity system graph, if there is anything to do
```

<a id="sym-1472621"></a>

## FMovieSceneEntitySystemRunner::GameThread_PostInstantiation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 225 · prototype

```
UE::MovieScene::ERunnerFlushResult FMovieSceneEntitySystemRunner::GameThread_PostInstantiation(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468279)

Комментарий исходника

```
Called immediately after instantiation to execute cleanup and bookkeeping tasks. Skipped if instantiation is skipped.
```

<a id="sym-1472622"></a>

## FMovieSceneEntitySystemRunner::GameThread_EvaluationPhase

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 227 · prototype

```
UE::MovieScene::ERunnerFlushResult FMovieSceneEntitySystemRunner::GameThread_EvaluationPhase(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468280)

Комментарий исходника

```
Main entity-system evaluation phase. Blocks this thread until completion.
```

<a id="sym-1472623"></a>

## FMovieSceneEntitySystemRunner::GameThread_EvaluationFinalizationPhase

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 229 · prototype

```
void FMovieSceneEntitySystemRunner::GameThread_EvaluationFinalizationPhase(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468281)

Комментарий исходника

```
Finalization phase for triggering external events and other behavior.
```

<a id="sym-1472624"></a>

## FMovieSceneEntitySystemRunner::GameThread_EventTriggerPhase

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 231 · prototype

```
void FMovieSceneEntitySystemRunner::GameThread_EventTriggerPhase(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468282)

Комментарий исходника

```
Post-evaluation phase for triggering events.
```

<a id="sym-1472625"></a>

## FMovieSceneEntitySystemRunner::GameThread_PostEvaluationPhase

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 233 · prototype

```
void FMovieSceneEntitySystemRunner::GameThread_PostEvaluationPhase(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468283)

Комментарий исходника

```
Post-evaluation phase for clean up.
```

<a id="sym-1472626"></a>

## FMovieSceneEntitySystemRunner::EndEvaluation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 239 · prototype

```
void FMovieSceneEntitySystemRunner::EndEvaluation(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468266)

Комментарий исходника

```
Counterpart for StartEvaluation.
Called only when our UpdateQueue and DissectedUpdates have been fully processed and there is nothing left to do.
```

<a id="sym-1472627"></a>

## FMovieSceneEntitySystemRunner::EnterFlushState

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 242 · prototype

```
void FMovieSceneEntitySystemRunner::EnterFlushState(UE::MovieScene::ERunnerFlushState EnteredFlushState)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468272)

Комментарий исходника

```
Called to set/unset the necessary flags to enter a new flush state and progress to the next
```

<a id="sym-1472628"></a>

## FMovieSceneEntitySystemRunner::SkipFlushState

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemRunner.h, строка 245 · prototype

```
void FMovieSceneEntitySystemRunner::SkipFlushState(UE::MovieScene::ERunnerFlushState FlushStateToSkip)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468273)

Комментарий исходника

```
Skip the specified flush states if they are currently pending
```

<a id="sym-1472629"></a>

## UE::MovieScene::FCommonEntityTaskParams::FCommonEntityTaskParams

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 63 · function

```
UE::MovieScene::FCommonEntityTaskParams::FCommonEntityTaskParams()
```

AST · строки 63–65

```
64 Инициализирует — : TaskParams(nullptr)
65 Пустое тело функции.
```

<a id="sym-1472630"></a>

## UE::MovieScene::operator ,

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 119 · function

```
FEntityIterationResult UE::MovieScene::operator ,(T,FEntityIterationResult)
```

AST · строки 119–122

```
121 Возвращает FEntityIterationResult { true }
```

<a id="sym-1472631"></a>

## UE::MovieScene::operator ,

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 124 · function

```
FEntityIterationResult UE::MovieScene::operator ,(bool In,FEntityIterationResult)
```

AST · строки 124–127

```
126 Возвращает FEntityIterationResult{ In }
```

<a id="sym-1472632"></a>

## UE::MovieScene::FEntityIterationResult::operator bool

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 129 · function

```
UE::MovieScene::FEntityIterationResult::operator bool() const
```

Границы Ctags · строки 129–132

```
131 Возвращает Value
```

<a id="sym-1472633"></a>

## UE::MovieScene::SchedulePreTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 138 · function

```
FTaskID UE::MovieScene::SchedulePreTask(IEntitySystemScheduler *,const FTaskParams &,const TSharedPtr<TaskType> &,void *)
```

Возвращает результат FTaskID::None без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает FTaskID::None()
```

<a id="sym-1472634"></a>

## UE::MovieScene::SchedulePostTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 143 · function

```
FTaskID UE::MovieScene::SchedulePostTask(IEntitySystemScheduler *,const FTaskParams &,const TSharedPtr<TaskType> &,void *)
```

Возвращает результат FTaskID::None без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает FTaskID::None()
```

<a id="sym-1472635"></a>

## UE::MovieScene::SchedulePreTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 149 · function

```
FTaskID UE::MovieScene::SchedulePreTask(IEntitySystemScheduler * InScheduler,const FTaskParams & Params,const TSharedPtr<TaskType> & Context,TaskImplType * Unused,decltype(& TaskImplType::PreTask) * =0)
```

AST · строки 149–161

```
151 Операция — struct FCallPreTask { static void Run(const ITaskContext* Context, FEntityAllocationWriteContext WriteContext) { static_cast<const TaskType*>(Context)->PreTask(); } }
159 Объявляет — TaskFunctionPtr Function(TInPlaceType<UnboundTaskFunctionPtr>(), &FCallPreTask::Run);
160 Возвращает InScheduler->AddTask(Params, Context, Function)
```

<a id="sym-1472636"></a>

## UE::MovieScene::SchedulePreTask::FCallPreTask::Run

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 153 · function

```
void UE::MovieScene::SchedulePreTask::FCallPreTask::Run(const ITaskContext * Context,FEntityAllocationWriteContext WriteContext)
```

AST · строки 153–156

```
155 Вызывает static_cast<const TaskType*>(Context)->PreTask()
```

<a id="sym-1472637"></a>

## UE::MovieScene::SchedulePostTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 163 · function

```
FTaskID UE::MovieScene::SchedulePostTask(IEntitySystemScheduler * InScheduler,const FTaskParams & Params,const TSharedPtr<TaskType> & Context,TaskImplType * Unused,decltype(& TaskImplType::PostTask) * =0)
```

AST · строки 163–175

```
165 Операция — struct FCallPostTask { static void Run(const ITaskContext* Context, FEntityAllocationWriteContext WriteContext) { static_cast<const TaskType*>(Context)->PostTask(); } }
173 Объявляет — TaskFunctionPtr Function(TInPlaceType<UnboundTaskFunctionPtr>(), &FCallPostTask::Run);
174 Возвращает InScheduler->AddTask(Params, Context, Function)
```

<a id="sym-1472638"></a>

## UE::MovieScene::SchedulePostTask::FCallPostTask::Run

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 167 · function

```
void UE::MovieScene::SchedulePostTask::FCallPostTask::Run(const ITaskContext * Context,FEntityAllocationWriteContext WriteContext)
```

AST · строки 167–170

```
169 Вызывает static_cast<const TaskType*>(Context)->PostTask()
```

<a id="sym-1472639"></a>

## UE::MovieScene::TEntityTaskComponents::FilterAll

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 189 · function

```
TFilteredEntityTask<T...> UE::MovieScene::TEntityTaskComponents::FilterAll(const FComponentMask & InComponentMask)
```

AST · строки 189–194

```
191 Объявляет — TFilteredEntityTask< T... > Filtered(*this);
192 Вызывает Filtered.FilterAll(InComponentMask)
193 Возвращает Filtered
```

<a id="sym-1472640"></a>

## UE::MovieScene::TEntityTaskComponents::FilterAll

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 199 · function

```
TFilteredEntityTask<T...> UE::MovieScene::TEntityTaskComponents::FilterAll(std::initializer_list<FComponentTypeID> InComponentTypes)
```

AST · строки 199–204

```
201 Объявляет — TFilteredEntityTask< T... > Filtered(*this);
202 Вызывает Filtered.FilterAll(InComponentTypes)
203 Возвращает Filtered
```

<a id="sym-1472641"></a>

## UE::MovieScene::TEntityTaskComponents::FilterNone

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 209 · function

```
TFilteredEntityTask<T...> UE::MovieScene::TEntityTaskComponents::FilterNone(const FComponentMask & InComponentMask)
```

AST · строки 209–214

```
211 Объявляет — TFilteredEntityTask< T... > Filtered(*this);
212 Вызывает Filtered.FilterNone(InComponentMask)
213 Возвращает Filtered
```

<a id="sym-1472642"></a>

## UE::MovieScene::TEntityTaskComponents::FilterNone

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 219 · function

```
TFilteredEntityTask<T...> UE::MovieScene::TEntityTaskComponents::FilterNone(std::initializer_list<FComponentTypeID> InComponentTypes)
```

AST · строки 219–224

```
221 Объявляет — TFilteredEntityTask< T... > Filtered(*this);
222 Вызывает Filtered.FilterNone(InComponentTypes)
223 Возвращает Filtered
```

<a id="sym-1472643"></a>

## UE::MovieScene::TEntityTaskComponents::FilterAny

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 229 · function

```
TFilteredEntityTask<T...> UE::MovieScene::TEntityTaskComponents::FilterAny(const FComponentMask & InComponentMask)
```

AST · строки 229–234

```
231 Объявляет — TFilteredEntityTask< T... > Filtered(*this);
232 Вызывает Filtered.FilterAny(InComponentMask)
233 Возвращает Filtered
```

<a id="sym-1472644"></a>

## UE::MovieScene::TEntityTaskComponents::FilterAny

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 239 · function

```
TFilteredEntityTask<T...> UE::MovieScene::TEntityTaskComponents::FilterAny(std::initializer_list<FComponentTypeID> InComponentTypes)
```

AST · строки 239–244

```
241 Объявляет — TFilteredEntityTask< T... > Filtered(*this);
242 Вызывает Filtered.FilterAny(InComponentTypes)
243 Возвращает Filtered
```

<a id="sym-1472645"></a>

## UE::MovieScene::TEntityTaskComponents::FilterOut

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 249 · function

```
TFilteredEntityTask<T...> UE::MovieScene::TEntityTaskComponents::FilterOut(const FComponentMask & InComponentMask)
```

AST · строки 249–254

```
251 Объявляет — TFilteredEntityTask< T... > Filtered(*this);
252 Вызывает Filtered.FilterOut(InComponentMask)
253 Возвращает Filtered
```

<a id="sym-1472646"></a>

## UE::MovieScene::TEntityTaskComponents::FilterOut

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 259 · function

```
TFilteredEntityTask<T...> UE::MovieScene::TEntityTaskComponents::FilterOut(std::initializer_list<FComponentTypeID> InComponentTypes)
```

AST · строки 259–264

```
261 Объявляет — TFilteredEntityTask< T... > Filtered(*this);
262 Вызывает Filtered.FilterOut(InComponentTypes)
263 Возвращает Filtered
```

<a id="sym-1472647"></a>

## UE::MovieScene::TEntityTaskComponents::CombineFilter

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 269 · function

```
TFilteredEntityTask<T...> UE::MovieScene::TEntityTaskComponents::CombineFilter(const FEntityComponentFilter & InFilter)
```

AST · строки 269–272

```
271 Возвращает TFilteredEntityTask< T... >(*this, InFilter)
```

<a id="sym-1472648"></a>

## UE::MovieScene::TEntityTaskComponents::SetDesiredThread

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 277 · function

```
TEntityTaskComponents<T...> & UE::MovieScene::TEntityTaskComponents::SetDesiredThread(ENamedThreads::Type InDesiredThread)
```

Границы Ctags · строки 277–282

```
279 Записывает в this->CommonParams.DesiredThread значение InDesiredThread
280 Записывает в this->CommonParams.TaskParams.bForceGameThread значение (InDesiredThread == ENamedThreads::GameThread || InDesiredThread == ENamedThreads::GameThread_Local)
281 Возвращает *this
```

<a id="sym-1472649"></a>

## UE::MovieScene::TEntityTaskComponents::SetStat

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 287 · function

```
TEntityTaskComponents<T...> & UE::MovieScene::TEntityTaskComponents::SetStat(TStatId InStatId)
```

Границы Ctags · строки 287–291

```
289 Записывает в this->CommonParams.TaskParams.StatId значение InStatId
290 Возвращает *this
```

<a id="sym-1472650"></a>

## UE::MovieScene::TEntityTaskComponents::SetParams

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 296 · function

```
TEntityTaskComponents<T...> & UE::MovieScene::TEntityTaskComponents::SetParams(const FTaskParams & InOtherParams)
```

Границы Ctags · строки 296–300

```
298 Записывает в this->CommonParams.TaskParams значение InOtherParams
299 Возвращает *this
```

<a id="sym-1472651"></a>

## UE::MovieScene::TEntityTaskComponents::Dispatch

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 313 · function

```
FGraphEventRef UE::MovieScene::TEntityTaskComponents::Dispatch(FEntityManager * EntityManager,const FSystemTaskPrerequisites & Prerequisites,FSystemSubsequentTasks * Subsequents,TaskConstructionArgs &&...InArgs) const
```

AST · строки 313–344

```
315 Операция — static_assert(sizeof...(T) == 0, "Dispatch() is only for non-structured logic, which means that any call to Read or Write (or their variants) won't do anything -- please remove them");
317 Вызывает checkfSlow(IsInGameThread(), TEXT("Tasks can only be dispatched from the game thread."))
319 Объявляет — const bool bRunInline = !ensure(EntityManager->IsLockedDown()) || EntityManager->GetThreadingModel() == EEntityThreadingModel::NoThreading;
320 Если (bRunInline)
322   Объявляет — TaskImpl Task{ Forward<TaskConstructionArgs>(InArgs)... };
323   Вызывает Task.Run()
324   Возвращает nullptr
326 Иначе
328   Объявляет — FGraphEventArray GatheredPrereqs;
329   Вызывает this->PopulatePrerequisites(Prerequisites, &GatheredPrereqs)
331   Объявляет — ENamedThreads::Type ThisThread = EntityManager->GetDispatchThread();
332   Вызывает checkSlow(ThisThread != ENamedThreads::AnyThread)
334   Объявляет — FGraphEventRef NewTask = TGraphTask< TUnstructuredTask<TaskImpl> >::CreateTask(GatheredPrereqs.Num() != 0 ? &GatheredPrereqs : nullptr, ThisThread) .ConstructAndDispatchWhenReady( this->CommonParams, Forward<TaskConstructionArgs>(InArgs)... );
337   Если (Subsequents)
339     Вызывает this->PopulateSubsequents(NewTask, *Subsequents)
342   Возвращает NewTask
```

<a id="sym-1472652"></a>

## UE::MovieScene::TEntityTaskComponents::Dispatch_PerAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 372 · function

```
FGraphEventRef UE::MovieScene::TEntityTaskComponents::Dispatch_PerAllocation(FEntityManager * EntityManager,const FSystemTaskPrerequisites & Prerequisites,FSystemSubsequentTasks * Subsequents,TaskConstructionArgs &&...InArgs) const
```

AST · строки 372–415

```
374 Вызывает checkfSlow(IsInGameThread(), TEXT("Tasks can only be dispatched from the game thread."))
376 Если (!this->IsValid())
378   Возвращает nullptr
384 Если (!this->HasAnyWork(EntityManager))
386   Возвращает nullptr
390 Объявляет — const bool bRunInline = !ensure(EntityManager->IsLockedDown()) || EntityManager->GetThreadingModel() == EEntityThreadingModel::NoThreading;
391 Если (bRunInline)
393   Объявляет — TaskImpl Task{ Forward<TaskConstructionArgs>(InArgs)... };
394   Вызывает TEntityAllocationTaskBase<TaskImpl, T...>(EntityManager, *this).Run(Task)
395   Возвращает nullptr
397 Иначе
399   Объявляет — FGraphEventArray GatheredPrereqs;
400   Вызывает this->PopulatePrerequisites(Prerequisites, &GatheredPrereqs)
402   Объявляет — ENamedThreads::Type ThisThread = EntityManager->GetDispatchThread();
403   Вызывает checkSlow(ThisThread != ENamedThreads::AnyThread)
405   Объявляет — FGraphEventRef NewTask = TGraphTask< TEntityAllocationTask<TaskImpl, T...> >::CreateTask(GatheredPrereqs.Num() != 0 ? &GatheredPrereqs : nullptr, ThisThread) .ConstructAndDispatchWhenReady( EntityManager, *this, Forward<TaskConstructionArgs>(InArgs)... );
408   Если (Subsequents)
410     Вызывает this->PopulateSubsequents(NewTask, *Subsequents)
413   Возвращает NewTask
```

<a id="sym-1472653"></a>

## UE::MovieScene::TEntityTaskComponents::RunInline_PerAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 418 · function

```
void UE::MovieScene::TEntityTaskComponents::RunInline_PerAllocation(FEntityManager * EntityManager,TaskImpl & Task) const
```

AST · строки 418–424

```
420 Если (this->IsValid())
422   Вызывает TEntityAllocationTaskBase<TaskImpl, T...>(EntityManager, *this).Run(Task)
```

<a id="sym-1472654"></a>

## UE::MovieScene::TEntityTaskComponents::Dispatch_PerEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 452 · function

```
FGraphEventRef UE::MovieScene::TEntityTaskComponents::Dispatch_PerEntity(FEntityManager * EntityManager,const FSystemTaskPrerequisites & Prerequisites,FSystemSubsequentTasks * Subsequents,TaskConstructionArgs &&...InArgs) const
```

AST · строки 452–494

```
454 Вызывает checkfSlow(IsInGameThread(), TEXT("Tasks can only be dispatched from the game thread."))
456 Если (!this->IsValid())
458   Возвращает nullptr
462 Если (!this->HasAnyWork(EntityManager))
464   Возвращает nullptr
468 Объявляет — const bool bRunInline = !ensure(EntityManager->IsLockedDown()) || EntityManager->GetThreadingModel() == EEntityThreadingModel::NoThreading;
469 Если (bRunInline)
471   Объявляет — TaskImpl Task{ Forward<TaskConstructionArgs>(InArgs)... };
472   Вызывает TEntityTaskBase<TaskImpl, T...>(EntityManager, *this).Run(Task)
473   Возвращает nullptr
475 Иначе
477   Объявляет — FGraphEventArray GatheredPrereqs;
478   Вызывает this->PopulatePrerequisites(Prerequisites, &GatheredPrereqs)
480   Объявляет — ENamedThreads::Type ThisThread = EntityManager->GetDispatchThread();
481   Вызывает checkSlow(ThisThread != ENamedThreads::AnyThread)
483   Объявляет — FGraphEventRef NewTask = TGraphTask< TEntityTask<TaskImpl, T...> >::CreateTask(GatheredPrereqs.Num() != 0 ? &GatheredPrereqs : nullptr, ThisThread) .ConstructAndDispatchWhenReady( EntityManager, *this, Forward<TaskConstructionArgs>(InArgs)... );
486   Если (Subsequents)
488     Вызывает this->PopulateSubsequents(NewTask, *Subsequents)
489     Вызывает Subsequents->AddRootTask(NewTask)
492   Возвращает NewTask
```

<a id="sym-1472655"></a>

## UE::MovieScene::TEntityTaskComponents::Fork_PerEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 497 · function

```
FTaskID UE::MovieScene::TEntityTaskComponents::Fork_PerEntity(FEntityManager * EntityManager,IEntitySystemScheduler * InScheduler,TaskConstructionArgs &&...InArgs) const
```

AST · строки 497–512

```
499 Объявляет — FTaskParams FinalParams = this->CommonParams.TaskParams;
500 Записывает в FinalParams.bSerialTasks значение false
502 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
503   Записывает в FinalParams.DebugName значение GetGeneratedTypeName<TaskImpl>()
506 Возвращает ScheduleImpl<TaskImpl>( EntityManager, InScheduler, FinalParams, TaskFunctionPtr(TInPlaceType<PreLockedAllocationItemFunctionPtr>(), TScheduledEntityTask<TaskImpl, T...>::ScheduledRun_PerEntity), Forward<TaskConstructionArgs>(InArgs)...)
```

<a id="sym-1472656"></a>

## UE::MovieScene::TEntityTaskComponents::Fork_PerAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 515 · function

```
FTaskID UE::MovieScene::TEntityTaskComponents::Fork_PerAllocation(FEntityManager * EntityManager,IEntitySystemScheduler * InScheduler,TaskConstructionArgs &&...InArgs) const
```

AST · строки 515–530

```
517 Объявляет — FTaskParams FinalParams = this->CommonParams.TaskParams;
518 Записывает в FinalParams.bSerialTasks значение false
520 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
521   Записывает в FinalParams.DebugName значение GetGeneratedTypeName<TaskImpl>()
524 Возвращает ScheduleImpl<TaskImpl>( EntityManager, InScheduler, FinalParams, TaskFunctionPtr(TInPlaceType<PreLockedAllocationItemFunctionPtr>(), TScheduledEntityTask<TaskImpl, T...>::ScheduledRun_PerAllocation), Forward<TaskConstructionArgs>(InArgs)...)
```

<a id="sym-1472657"></a>

## UE::MovieScene::TEntityTaskComponents::Schedule_PerEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 533 · function

```
FTaskID UE::MovieScene::TEntityTaskComponents::Schedule_PerEntity(FEntityManager * EntityManager,IEntitySystemScheduler * InScheduler,TaskConstructionArgs &&...InArgs) const
```

AST · строки 533–548

```
535 Объявляет — FTaskParams FinalParams = this->CommonParams.TaskParams;
536 Записывает в FinalParams.bSerialTasks значение true
538 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
539   Записывает в FinalParams.DebugName значение GetGeneratedTypeName<TaskImpl>()
542 Возвращает ScheduleImpl<TaskImpl>( EntityManager, InScheduler, FinalParams, TaskFunctionPtr(TInPlaceType<PreLockedAllocationItemFunctionPtr>(), TScheduledEntityTask<TaskImpl, T...>::ScheduledRun_PerEntity), Forward<TaskConstructionArgs>(InArgs)...)
```

<a id="sym-1472658"></a>

## UE::MovieScene::TEntityTaskComponents::Schedule_PerAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 551 · function

```
FTaskID UE::MovieScene::TEntityTaskComponents::Schedule_PerAllocation(FEntityManager * EntityManager,IEntitySystemScheduler * InScheduler,TaskConstructionArgs &&...InArgs) const
```

AST · строки 551–566

```
553 Объявляет — FTaskParams FinalParams = this->CommonParams.TaskParams;
554 Записывает в FinalParams.bSerialTasks значение true
556 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
557   Записывает в FinalParams.DebugName значение GetGeneratedTypeName<TaskImpl>()
560 Возвращает ScheduleImpl<TaskImpl>( EntityManager, InScheduler, FinalParams, TaskFunctionPtr(TInPlaceType<PreLockedAllocationItemFunctionPtr>(), TScheduledEntityTask<TaskImpl, T...>::ScheduledRun_PerAllocation), Forward<TaskConstructionArgs>(InArgs)...)
```

<a id="sym-1472659"></a>

## UE::MovieScene::TEntityTaskComponents::RunInline_PerEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 569 · function

```
void UE::MovieScene::TEntityTaskComponents::RunInline_PerEntity(FEntityManager * EntityManager,TaskImpl & Task) const
```

AST · строки 569–575

```
571 Если (this->IsValid())
573   Вызывает TEntityTaskBase<TaskImpl, T...>(EntityManager, *this).Run(Task)
```

<a id="sym-1472660"></a>

## UE::MovieScene::TEntityTaskComponents::TEntityTaskComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 579 · function

```
UE::MovieScene::TEntityTaskComponents::TEntityTaskComponents()
```

AST · строки 579–582

```
581 Операция — static_assert(sizeof...(T) == 0, "Default construction is only supported for TEntityTaskComponents<>");
```

<a id="sym-1472661"></a>

## UE::MovieScene::TEntityTaskComponents::TEntityTaskComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 585 · function

```
UE::MovieScene::TEntityTaskComponents::TEntityTaskComponents(const FCommonEntityTaskParams & InCommonParams,ConstructionTypes &&...InTypes)
```

AST · строки 585–587

```
586 Инициализирует — : Super(InCommonParams, Forward<ConstructionTypes>(InTypes)...)
587 Пустое тело функции.
```

<a id="sym-1472662"></a>

## UE::MovieScene::TEntityTaskComponents::ScheduleImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 592 · function

```
FTaskID UE::MovieScene::TEntityTaskComponents::ScheduleImpl(FEntityManager * EntityManager,IEntitySystemScheduler * InScheduler,const FTaskParams & TaskParams,TaskFunctionPtr InFunction,TaskConstructionArgs &&...InArgs) const
```

AST · строки 592–634

```
594 Если (!this->IsValid())
596   Возвращает FTaskID::None()
599 Если (!this->HasAnyWork(EntityManager))
601   Возвращает FTaskID::None()
604 Операция — using TaskType = TScheduledEntityTask<TaskImpl, T...>;
605 Объявляет — TSharedPtr<TaskType> SharedTask = MakeShared<TaskType>(*this, Forward<TaskConstructionArgs>(InArgs)...);
607 Объявляет — FComponentMask ReadDependencies, WriteDependencies;
608 Вызывает this->PopulateReadWriteDependencies(ReadDependencies, WriteDependencies)
610 Объявляет — FEntityComponentFilter Filter;
611 Вызывает this->PopulateFilter(&Filter)
613 Объявляет — auto PrelockComponentData = [this](FEntityAllocationIteratorItem Allocation, TArray<FPreLockedDataPtr>& OutComponentHeaders) { this->PreLockComponentHeaders(Allocation, OutComponentHeaders); };
617 Объявляет — FTaskID TaskID = InScheduler->CreateForkedAllocationTask(TaskParams, SharedTask, InFunction, PrelockComponentData, Filter, ReadDependencies, WriteDependencies);
619 Если (!TaskID && TaskParams.bForcePrePostTask)
621   Записывает в TaskID значение InScheduler->AddNullTask()
624 Если (TaskID)
626   Объявляет — FTaskID PreTask = SchedulePreTask(InScheduler, TaskParams, SharedTask, (TaskImpl*)0);
627   Вызывает InScheduler->AddChildFront(TaskID, PreTask)
629   Объявляет — FTaskID PostTask = SchedulePostTask(InScheduler, TaskParams, SharedTask, (TaskImpl*)0);
630   Вызывает InScheduler->AddChildBack(TaskID, PostTask)
633 Возвращает TaskID
```

<a id="sym-1472663"></a>

## UE::MovieScene::TEntityTaskComponents::ScheduleImpl::__anonf6b0312d0202

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 614 · function

```
UE::MovieScene::TEntityTaskComponents::ScheduleImpl::__anonf6b0312d0202(FEntityAllocationIteratorItem Allocation, TArray<FPreLockedDataPtr>& OutComponentHeaders)
```

Лямбда AST · строки 614–616

```
613 Захват лямбды — [this]
615 Вызывает this->PreLockComponentHeaders(Allocation, OutComponentHeaders)
```

<a id="sym-1472664"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::ReadEntityIDs

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 644 · function

```
TEntityTaskComponents<T...,FEntityIDAccess> UE::MovieScene::TEntityTaskComponentsImpl::ReadEntityIDs() const
```

AST · строки 644–647

```
646 Возвращает TEntityTaskComponents< T..., FEntityIDAccess >( CommonParams, Accessors.template Get<Indices>()..., FEntityIDAccess{} )
```

<a id="sym-1472665"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::Read

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 656 · function

```
TEntityTaskComponents<T...,TReadAccess<U>> UE::MovieScene::TEntityTaskComponentsImpl::Read(TComponentTypeID<U> ComponentType) const
```

AST · строки 656–659

```
658 Возвращает TEntityTaskComponents<T..., TReadAccess<U> >(CommonParams, Accessors.template Get<Indices>()..., TReadAccess<U>(ComponentType))
```

<a id="sym-1472666"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::ReadOneOf

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 668 · function

```
TEntityTaskComponents<T...,TReadOneOfAccessor<U...>> UE::MovieScene::TEntityTaskComponentsImpl::ReadOneOf(TComponentTypeID<U>...ComponentTypes) const
```

AST · строки 668–671

```
670 Возвращает TEntityTaskComponents<T..., TReadOneOfAccessor<U...> >( CommonParams, Accessors.template Get<Indices>()..., TReadOneOfAccessor<U...>(ComponentTypes...) )
```

<a id="sym-1472667"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::ReadOneOrMoreOf

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 679 · function

```
TEntityTaskComponents<T...,TReadOneOrMoreOfAccessor<U...>> UE::MovieScene::TEntityTaskComponentsImpl::ReadOneOrMoreOf(TComponentTypeID<U>...ComponentTypes) const
```

AST · строки 679–682

```
681 Возвращает TEntityTaskComponents<T..., TReadOneOrMoreOfAccessor<U...> >(CommonParams, Accessors.template Get<Indices>()..., TReadOneOrMoreOfAccessor<U...>(ComponentTypes...))
```

<a id="sym-1472668"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::ReadAllOf

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 690 · function

```
TEntityTaskComponents<T...,TReadAccess<U>...> UE::MovieScene::TEntityTaskComponentsImpl::ReadAllOf(TComponentTypeID<U>...ComponentTypes) const
```

AST · строки 690–693

```
692 Возвращает TEntityTaskComponents<T..., TReadAccess<U>... >( CommonParams, Accessors.template Get<Indices>()..., TReadAccess<U>(ComponentTypes)... )
```

<a id="sym-1472669"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::ReadAllOf

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 701 · function

```
TEntityTaskComponents<T...,TReadAccess<U>...> UE::MovieScene::TEntityTaskComponentsImpl::ReadAllOf(const TComponentTypeIDs<U...> & TypeIDs) const
```

AST · строки 701–704

```
703 Возвращает ReadAllOf(TypeIDs, TMakeIntegerSequence<int, sizeof...(U)>())
```

<a id="sym-1472670"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::ReadAllOf

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 706 · function

```
TEntityTaskComponents<T...,TReadAccess<U>...> UE::MovieScene::TEntityTaskComponentsImpl::ReadAllOf(const TComponentTypeIDs<U...> & TypeIDs,TIntegerSequence<int,ExtraIndices...> && In) const
```

AST · строки 706–709

```
708 Возвращает TEntityTaskComponents<T..., TReadAccess<U>... >( CommonParams, Accessors.template Get<Indices>()..., TReadAccess<U>(TypeIDs.GetType(ExtraIndices).template ReinterpretCast<U>())... )
```

<a id="sym-1472671"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::ReadAnyOf

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 717 · function

```
TEntityTaskComponents<T...,TOptionalReadAccess<U>...> UE::MovieScene::TEntityTaskComponentsImpl::ReadAnyOf(TComponentTypeID<U>...ComponentTypes) const
```

AST · строки 717–720

```
719 Возвращает TEntityTaskComponents<T..., TOptionalReadAccess<U>... >( CommonParams, Accessors.template Get<Indices>()..., TOptionalReadAccess<U>(ComponentTypes)... )
```

<a id="sym-1472672"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::ReadErased

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 728 · function

```
TEntityTaskComponents<T...,FErasedReadAccess> UE::MovieScene::TEntityTaskComponentsImpl::ReadErased(FComponentTypeID ComponentType) const
```

AST · строки 728–731

```
730 Возвращает TEntityTaskComponents<T..., FErasedReadAccess >(CommonParams, Accessors.template Get<Indices>()..., FErasedReadAccess(ComponentType))
```

<a id="sym-1472673"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::ReadErasedOptional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 739 · function

```
TEntityTaskComponents<T...,FErasedOptionalReadAccess> UE::MovieScene::TEntityTaskComponentsImpl::ReadErasedOptional(FComponentTypeID ComponentType,FComponentTypeIDFilter InConditionType=FComponentTypeIDFilter ()) const
```

AST · строки 739–742

```
741 Возвращает TEntityTaskComponents<T..., FErasedOptionalReadAccess >(CommonParams, Accessors.template Get<Indices>()..., FErasedOptionalReadAccess(ComponentType, InConditionType))
```

<a id="sym-1472674"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::ReadOptional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 749 · function

```
TEntityTaskComponents<T...,TOptionalReadAccess<U>> UE::MovieScene::TEntityTaskComponentsImpl::ReadOptional(TComponentTypeID<U> ComponentType,FComponentTypeIDFilter InConditionType=FComponentTypeIDFilter ()) const
```

AST · строки 749–752

```
751 Возвращает TEntityTaskComponents<T..., TOptionalReadAccess<U> >(CommonParams, Accessors.template Get<Indices>()..., TOptionalReadAccess<U>(ComponentType, InConditionType))
```

<a id="sym-1472675"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::Write

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 761 · function

```
TEntityTaskComponents<T...,TWriteAccess<U>> UE::MovieScene::TEntityTaskComponentsImpl::Write(TComponentTypeID<U> ComponentType) const
```

AST · строки 761–764

```
763 Возвращает TEntityTaskComponents<T..., TWriteAccess<U> >(CommonParams, Accessors.template Get<Indices>()..., TWriteAccess<U>(ComponentType))
```

<a id="sym-1472676"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::WriteAllOf

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 772 · function

```
TEntityTaskComponents<T...,TWriteAccess<U>...> UE::MovieScene::TEntityTaskComponentsImpl::WriteAllOf(TComponentTypeID<U>...ComponentTypes) const
```

AST · строки 772–775

```
774 Возвращает TEntityTaskComponents<T..., TWriteAccess<U>... >( CommonParams, Accessors.template Get<Indices>()..., TWriteAccess<U>(ComponentTypes)... )
```

<a id="sym-1472677"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::WriteErased

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 783 · function

```
TEntityTaskComponents<T...,FErasedWriteAccess> UE::MovieScene::TEntityTaskComponentsImpl::WriteErased(FComponentTypeID ComponentType) const
```

AST · строки 783–786

```
785 Возвращает TEntityTaskComponents<T..., FErasedWriteAccess >(CommonParams, Accessors.template Get<Indices>()..., FErasedWriteAccess(ComponentType))
```

<a id="sym-1472678"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::WriteOptional

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 794 · function

```
TEntityTaskComponents<T...,TOptionalWriteAccess<U>> UE::MovieScene::TEntityTaskComponentsImpl::WriteOptional(TComponentTypeID<U> ComponentType,FComponentTypeIDFilter InConditionType=FComponentTypeIDFilter ()) const
```

AST · строки 794–797

```
796 Возвращает TEntityTaskComponents<T..., TOptionalWriteAccess<U> >(CommonParams, Accessors.template Get<Indices>()..., TOptionalWriteAccess<U>(ComponentType, InConditionType))
```

<a id="sym-1472679"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::PassthroughFilter

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 799 · function

```
TEntityTaskComponents<T...,FFilterMatchPassthrough> UE::MovieScene::TEntityTaskComponentsImpl::PassthroughFilter(const FEntityComponentFilter & InFilter) const
```

AST · строки 799–802

```
801 Возвращает TEntityTaskComponents<T..., FFilterMatchPassthrough >(CommonParams, Accessors.template Get<Indices>()..., FFilterMatchPassthrough{ InFilter })
```

<a id="sym-1472680"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::HasBeenWrittenToSince

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 804 · function

```
bool UE::MovieScene::TEntityTaskComponentsImpl::HasBeenWrittenToSince(uint32 InSystemVersion)
```

AST с фрагментами · строки 804–812

```
806 Объявляет — bool bAnyWrittenTo = true;
808 Объявляет — int Temp[] = { ( bAnyWrittenTo |= HasBeenWrittenToSince(&Accessors.template Get<Indices>(), InSystemVersion), 0)... };
809 Операция — (void)Temp
811 Возвращает bAnyWrittenTo
```

<a id="sym-1472681"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::IsValid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 817 · function

```
bool UE::MovieScene::TEntityTaskComponentsImpl::IsValid() const
```

AST с фрагментами · строки 817–825

```
819 Объявляет — bool bAllValid = true;
821 Объявляет — int Temp[] = { ( bAllValid &= IsAccessorValid(&Accessors.template Get<Indices>()), 0)..., 0 };
822 Операция — (void)Temp
824 Возвращает bAllValid
```

<a id="sym-1472682"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::HasAnyWork

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 830 · function

```
bool UE::MovieScene::TEntityTaskComponentsImpl::HasAnyWork(const FEntityManager * EntityManager) const
```

AST с фрагментами · строки 830–838

```
832 Объявляет — bool bAllHaveWork = true;
834 Объявляет — int Temp[] = { ( bAllHaveWork &= HasAccessorWork(EntityManager, &Accessors.template Get<Indices>()), 0)..., 0 };
835 Операция — (void)Temp
837 Возвращает bAllHaveWork
```

<a id="sym-1472683"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::PopulateFilter

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 841 · function

```
void UE::MovieScene::TEntityTaskComponentsImpl::PopulateFilter(FEntityComponentFilter * OutFilter) const
```

AST · строки 841–845

```
843 Объявляет — int Temp[] = { (AddAccessorToFilter(&Accessors.template Get<Indices>(), OutFilter), 0)..., 0 };
844 Операция — (void)Temp
```

<a id="sym-1472684"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::PopulatePrerequisites

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 848 · function

```
void UE::MovieScene::TEntityTaskComponentsImpl::PopulatePrerequisites(const FSystemTaskPrerequisites & InPrerequisites,FGraphEventArray * OutGatheredPrereqs) const
```

AST · строки 848–855

```
851 Вызывает InPrerequisites.FilterByComponent(*OutGatheredPrereqs, FComponentTypeID::Invalid())
853 Объявляет — int Temp[] = { (UE::MovieScene::PopulatePrerequisites(&Accessors.template Get<Indices>(), InPrerequisites, OutGatheredPrereqs), 0)..., 0 };
854 Операция — (void)Temp
```

<a id="sym-1472685"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::PopulateSubsequents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 858 · function

```
void UE::MovieScene::TEntityTaskComponentsImpl::PopulateSubsequents(const FGraphEventRef & InEvent,FSystemSubsequentTasks & OutSubsequents) const
```

AST · строки 858–864

```
860 Вызывает OutSubsequents.AddRootTask(InEvent)
862 Объявляет — int Temp[] = { (UE::MovieScene::PopulateSubsequents(&Accessors.template Get<Indices>(), InEvent, OutSubsequents), 0)..., 0 };
863 Операция — (void)Temp
```

<a id="sym-1472686"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::PreLockComponentHeaders

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 866 · function

```
void UE::MovieScene::TEntityTaskComponentsImpl::PreLockComponentHeaders(FEntityAllocationIteratorItem Item,TArray<FPreLockedDataPtr> & OutComponentHeaders) const
```

AST · строки 866–872

```
868 Объявляет — constexpr TPrelockedDataOffsets<T...> PrelockedDataOffsets;
869 Объявляет — int32 StartIndex = OutComponentHeaders.Num();
870 Вызывает OutComponentHeaders.AddDefaulted(PrelockedDataOffsets.Num)
871 Операция — ( Accessors.template Get<Indices>().PreLockComponentData(Item, &OutComponentHeaders[StartIndex + PrelockedDataOffsets.StartOffset[Indices]]), ... )
```

<a id="sym-1472687"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::PopulateReadWriteDependencies

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 874 · function

```
void UE::MovieScene::TEntityTaskComponentsImpl::PopulateReadWriteDependencies(FComponentMask & OutReadDependencies,FComponentMask & OutWriteDependencies) const
```

AST · строки 874–878

```
876 Объявляет — int Temp[] = { (UE::MovieScene::PopulateReadWriteDependencies(&Accessors.template Get<Indices>(), OutReadDependencies, OutWriteDependencies), 0)..., 0 };
877 Операция — (void)Temp
```

<a id="sym-1472688"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::Iterate_PerAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 887 · function

```
void UE::MovieScene::TEntityTaskComponentsImpl::Iterate_PerAllocation(FEntityManager * EntityManager,Callback && InCallback) const
```

AST · строки 887–892

```
889 Объявляет — FEntityComponentFilter Filter;
890 Вызывает PopulateFilter(&Filter)
891 Вызывает Iterate_PerAllocationImpl(EntityManager, Filter, InCallback)
```

<a id="sym-1472689"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::Iterate_PerEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 901 · function

```
void UE::MovieScene::TEntityTaskComponentsImpl::Iterate_PerEntity(FEntityManager * EntityManager,Callback && InCallback) const
```

AST · строки 901–906

```
903 Объявляет — FEntityComponentFilter Filter;
904 Вызывает PopulateFilter(&Filter)
905 Вызывает Iterate_PerEntityImpl(EntityManager, Filter, InCallback)
```

<a id="sym-1472690"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::Iterate_PerEntityImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 916 · function

```
void UE::MovieScene::TEntityTaskComponentsImpl::Iterate_PerEntityImpl(FEntityManager * EntityManager,const FEntityComponentFilter & Filter,Callback && InCallback) const
```

AST · строки 916–945

```
918 Операция — using TupleType = TTuple< decltype(Accessors.template Get<Indices>().LockComponentData(DeclVal<FEntityAllocationIteratorItem>(), DeclVal<FEntityAllocationWriteContext>()))... >;
920 Если (IsValid())
922   Объявляет — FEntityAllocationWriteContext WriteContext(*EntityManager);
924   Объявляет — EComponentHeaderLockMode LockMode = EntityManager->GetThreadingModel() == EEntityThreadingModel::NoThreading ? EComponentHeaderLockMode::LockFree : EComponentHeaderLockMode::Mutex;
928   Перебор — for (FEntityAllocationIteratorItem Item : EntityManager->Iterate(&Filter))
930     Объявляет — FEntityIterationResult Result;
932     Объявляет — FEntityAllocation* Allocation = Item.GetAllocation();
933     Объявляет — FEntityAllocationMutexGuard LockGuard(Allocation, LockMode);
936     Объявляет — TupleType ComponentData( Accessors.template Get<Indices>().LockComponentData(Item, WriteContext)... );
938     Объявляет — const int32 Num = Allocation->Num();
939     Цикл — for (int32 ComponentOffset = 0; ComponentOffset < Num && Result.Value; ++ComponentOffset )
941       Записывает в Result значение (InCallback( GetComponentAtIndex(&ComponentData.template Get<Indices>(), ComponentOffset)... ), Result)
```

<a id="sym-1472691"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::Iterate_PerAllocationImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 955 · function

```
void UE::MovieScene::TEntityTaskComponentsImpl::Iterate_PerAllocationImpl(FEntityManager * EntityManager,const FEntityComponentFilter & Filter,Callback && InCallback) const
```

AST · строки 955–980

```
957 Если (IsValid())
959   Объявляет — FEntityAllocationWriteContext WriteContext(*EntityManager);
961   Объявляет — EComponentHeaderLockMode LockMode = EntityManager->GetThreadingModel() == EEntityThreadingModel::NoThreading ? EComponentHeaderLockMode::LockFree : EComponentHeaderLockMode::Mutex;
965   Перебор — for (FEntityAllocationIteratorItem Item : EntityManager->Iterate(&Filter))
967     Объявляет — FEntityAllocationMutexGuard LockGuard(Item.GetAllocation(), LockMode);
970     Объявляет — auto ComponentData = MakeTuple( Accessors.template Get<Indices>().LockComponentData(Item, WriteContext)... );
972     Объявляет — FEntityIterationResult Result = (InCallback(Item, ComponentData.template Get<Indices>()...), FEntityIterationResult{});
974     Если (!Result)
976       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1472692"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::GetAccessor

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 988 · function

```
auto UE::MovieScene::TEntityTaskComponentsImpl::GetAccessor() const
```

AST · строки 988–992

```
990 Операция — static_assert(Index < sizeof...(T), "Invalid component index specified");
991 Возвращает Accessors.template Get<Index>()
```

<a id="sym-1472693"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::ToString

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 994 · function

```
FString UE::MovieScene::TEntityTaskComponentsImpl::ToString(FEntityManager * EntityManager) const
```

AST · строки 994–1006

```
996 Ветка препроцессора — #if UE_MOVIESCENE_ENTITY_DEBUG
997   Объявляет — FString Result;
999   Объявляет — int Unused[] = { (AccessorToString(&Accessors.template Get<Indices>(), EntityManager, Result), 0)... };
1000   Операция — (void)Unused
1002   Возвращает Result
1003   Ветка препроцессора — #else
1004     Возвращает TEXT("<debug info compiled out> - enable UE_MOVIESCENE_ENTITY_DEBUG")
```

<a id="sym-1472694"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::TEntityTaskComponentsImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1010 · function

```
UE::MovieScene::TEntityTaskComponentsImpl::TEntityTaskComponentsImpl()
```

AST · строки 1010–1011

```
1011 Пустое тело функции.
```

<a id="sym-1472695"></a>

## UE::MovieScene::TEntityTaskComponentsImpl::TEntityTaskComponentsImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1014 · function

```
UE::MovieScene::TEntityTaskComponentsImpl::TEntityTaskComponentsImpl(const FCommonEntityTaskParams & InCommonParams,ConstructionTypes &&...InTypes)
```

AST · строки 1014–1017

```
1015 Инициализирует — : Accessors{ Forward<ConstructionTypes>(InTypes)... } , CommonParams(InCommonParams)
1017 Пустое тело функции.
```

<a id="sym-1472696"></a>

## UE::MovieScene::FNoopTask::ForEachAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1033 · function

```
void UE::MovieScene::FNoopTask::ForEachAllocation(T &&...)
```

AST · строки 1033–1034

```
1034 Пустое тело функции.
```

<a id="sym-1472697"></a>

## UE::MovieScene::FNoopTask::ForEachEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1037 · function

```
void UE::MovieScene::FNoopTask::ForEachEntity(T &&...)
```

AST · строки 1037–1038

```
1038 Пустое тело функции.
```

<a id="sym-1472698"></a>

## UE::MovieScene::FEntityTaskBuilder::FEntityTaskBuilder

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1047 · function

```
UE::MovieScene::FEntityTaskBuilder::FEntityTaskBuilder()
```

AST · строки 1047–1047

```
1047 Инициализирует — : TEntityTaskComponents<>()
1047 Пустое тело функции.
```

<a id="sym-1472699"></a>

## UE::MovieScene::TFilteredEntityTask::TFilteredEntityTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1054 · function

```
UE::MovieScene::TFilteredEntityTask::TFilteredEntityTask(const TEntityTaskComponents<T...> & InComponents)
```

AST · строки 1054–1058

```
1055 Инициализирует — : Components(InComponents)
1057 Вызывает Components.PopulateFilter(&Filter)
```

<a id="sym-1472700"></a>

## UE::MovieScene::TFilteredEntityTask::TFilteredEntityTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1059 · function

```
UE::MovieScene::TFilteredEntityTask::TFilteredEntityTask(const TEntityTaskComponents<T...> & InComponents,const FEntityComponentFilter & InFilter)
```

AST · строки 1059–1064

```
1060 Инициализирует — : Components(InComponents) , Filter(InFilter)
1063 Вызывает Components.PopulateFilter(&Filter)
```

<a id="sym-1472701"></a>

## UE::MovieScene::TFilteredEntityTask::FilterAll

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1070 · function

```
TFilteredEntityTask<T...> & UE::MovieScene::TFilteredEntityTask::FilterAll(const FComponentMask & InComponentMask)
```

Границы Ctags · строки 1070–1074

```
1072 Вызывает Filter.All(InComponentMask)
1073 Возвращает *this
```

<a id="sym-1472702"></a>

## UE::MovieScene::TFilteredEntityTask::FilterAll

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1079 · function

```
TFilteredEntityTask<T...> & UE::MovieScene::TFilteredEntityTask::FilterAll(std::initializer_list<FComponentTypeID> InComponentTypes)
```

Границы Ctags · строки 1079–1083

```
1081 Вызывает Filter.All(InComponentTypes)
1082 Возвращает *this
```

<a id="sym-1472703"></a>

## UE::MovieScene::TFilteredEntityTask::FilterNone

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1088 · function

```
TFilteredEntityTask<T...> & UE::MovieScene::TFilteredEntityTask::FilterNone(const FComponentMask & InComponentMask)
```

Границы Ctags · строки 1088–1092

```
1090 Вызывает Filter.None(InComponentMask)
1091 Возвращает *this
```

<a id="sym-1472704"></a>

## UE::MovieScene::TFilteredEntityTask::FilterNone

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1097 · function

```
TFilteredEntityTask<T...> & UE::MovieScene::TFilteredEntityTask::FilterNone(std::initializer_list<FComponentTypeID> InComponentTypes)
```

Границы Ctags · строки 1097–1101

```
1099 Вызывает Filter.None(InComponentTypes)
1100 Возвращает *this
```

<a id="sym-1472705"></a>

## UE::MovieScene::TFilteredEntityTask::FilterAny

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1106 · function

```
TFilteredEntityTask<T...> & UE::MovieScene::TFilteredEntityTask::FilterAny(const FComponentMask & InComponentMask)
```

Границы Ctags · строки 1106–1110

```
1108 Вызывает Filter.Any(InComponentMask)
1109 Возвращает *this
```

<a id="sym-1472706"></a>

## UE::MovieScene::TFilteredEntityTask::FilterAny

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1115 · function

```
TFilteredEntityTask<T...> & UE::MovieScene::TFilteredEntityTask::FilterAny(std::initializer_list<FComponentTypeID> InComponentTypes)
```

Границы Ctags · строки 1115–1119

```
1117 Вызывает Filter.Any(InComponentTypes)
1118 Возвращает *this
```

<a id="sym-1472707"></a>

## UE::MovieScene::TFilteredEntityTask::FilterOut

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1124 · function

```
TFilteredEntityTask<T...> & UE::MovieScene::TFilteredEntityTask::FilterOut(const FComponentMask & InComponentMask)
```

Границы Ctags · строки 1124–1128

```
1126 Вызывает Filter.Deny(InComponentMask)
1127 Возвращает *this
```

<a id="sym-1472708"></a>

## UE::MovieScene::TFilteredEntityTask::FilterOut

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1133 · function

```
TFilteredEntityTask<T...> & UE::MovieScene::TFilteredEntityTask::FilterOut(std::initializer_list<FComponentTypeID> InComponentTypes)
```

Границы Ctags · строки 1133–1137

```
1135 Вызывает Filter.Deny(InComponentTypes)
1136 Возвращает *this
```

<a id="sym-1472709"></a>

## UE::MovieScene::TFilteredEntityTask::CombineFilter

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1142 · function

```
TFilteredEntityTask<T...> & UE::MovieScene::TFilteredEntityTask::CombineFilter(const FEntityComponentFilter & InFilter)
```

Границы Ctags · строки 1142–1146

```
1144 Вызывает Filter.Combine(InFilter)
1145 Возвращает *this
```

<a id="sym-1472710"></a>

## UE::MovieScene::TFilteredEntityTask::SetDesiredThread

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1151 · function

```
TFilteredEntityTask<T...> & UE::MovieScene::TFilteredEntityTask::SetDesiredThread(ENamedThreads::Type InDesiredThread)
```

Границы Ctags · строки 1151–1156

```
1153 Записывает в Components.CommonParams.DesiredThread значение InDesiredThread
1154 Записывает в Components.CommonParams.TaskParams.bForceGameThread значение (InDesiredThread == ENamedThreads::GameThread || InDesiredThread == ENamedThreads::GameThread_Local)
1155 Возвращает *this
```

<a id="sym-1472711"></a>

## UE::MovieScene::TFilteredEntityTask::SetStat

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1161 · function

```
TFilteredEntityTask<T...> & UE::MovieScene::TFilteredEntityTask::SetStat(TStatId InStatId)
```

Границы Ctags · строки 1161–1165

```
1163 Записывает в Components.CommonParams.TaskParams.StatId значение InStatId
1164 Возвращает *this
```

<a id="sym-1472712"></a>

## UE::MovieScene::TFilteredEntityTask::SetParams

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1170 · function

```
TFilteredEntityTask<T...> & UE::MovieScene::TFilteredEntityTask::SetParams(const FTaskParams & InOtherParams)
```

Границы Ctags · строки 1170–1174

```
1172 Записывает в Components.CommonParams.TaskParams значение InOtherParams
1173 Возвращает *this
```

<a id="sym-1472713"></a>

## UE::MovieScene::TFilteredEntityTask::GetDesiredThread

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1179 · function

```
ENamedThreads::Type UE::MovieScene::TFilteredEntityTask::GetDesiredThread() const
```

AST · строки 1179–1182

```
1181 Возвращает Components.CommonParams.DesiredThread
```

<a id="sym-1472714"></a>

## UE::MovieScene::TFilteredEntityTask::GetStatId

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1187 · function

```
TStatId UE::MovieScene::TFilteredEntityTask::GetStatId() const
```

AST · строки 1187–1190

```
1189 Возвращает Components.CommonParams.TaskParams.StatId
```

<a id="sym-1472715"></a>

## UE::MovieScene::TFilteredEntityTask::ShouldBreakOnRun

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1195 · function

```
bool UE::MovieScene::TFilteredEntityTask::ShouldBreakOnRun() const
```

AST · строки 1195–1198

```
1197 Возвращает Components.CommonParams.bBreakOnRun
```

<a id="sym-1472716"></a>

## UE::MovieScene::TFilteredEntityTask::GetFilter

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1203 · function

```
const FEntityComponentFilter & UE::MovieScene::TFilteredEntityTask::GetFilter() const
```

Границы Ctags · строки 1203–1206

```
1205 Возвращает Filter
```

<a id="sym-1472717"></a>

## UE::MovieScene::TFilteredEntityTask::GetComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1211 · function

```
const TEntityTaskComponents<T...> & UE::MovieScene::TFilteredEntityTask::GetComponents() const
```

Границы Ctags · строки 1211–1214

```
1213 Возвращает Components
```

<a id="sym-1472718"></a>

## UE::MovieScene::TFilteredEntityTask::AddDynamicReadDependency

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1216 · function

```
TFilteredEntityTask<T...> & UE::MovieScene::TFilteredEntityTask::AddDynamicReadDependency(std::initializer_list<FComponentTypeID> InReadDependencies)
```

Границы Ctags · строки 1216–1220

```
1218 Вызывает DynamicReadMask.SetAll(InReadDependencies)
1219 Возвращает *this
```

<a id="sym-1472719"></a>

## UE::MovieScene::TFilteredEntityTask::AddDynamicReadDependency

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1222 · function

```
TFilteredEntityTask<T...> & UE::MovieScene::TFilteredEntityTask::AddDynamicReadDependency(TArrayView<ComponentType> InReadDependencies)
```

Границы Ctags · строки 1222–1229

```
1224 Перебор — for (FComponentTypeID Component : InReadDependencies)
1226   Вызывает DynamicReadMask.Set(Component)
1228 Возвращает *this
```

<a id="sym-1472720"></a>

## UE::MovieScene::TFilteredEntityTask::AddDynamicReadDependency

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1230 · function

```
TFilteredEntityTask<T...> & UE::MovieScene::TFilteredEntityTask::AddDynamicReadDependency(const FComponentMask & InDynamicReadDependency)
```

Границы Ctags · строки 1230–1234

```
1232 Вызывает DynamicReadMask.CombineWithBitwiseOR(InDynamicReadDependency, EBitwiseOperatorFlags::MaxSize)
1233 Возвращает *this
```

<a id="sym-1472721"></a>

## UE::MovieScene::TFilteredEntityTask::AddDynamicWriteDependency

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1236 · function

```
TFilteredEntityTask<T...> & UE::MovieScene::TFilteredEntityTask::AddDynamicWriteDependency(std::initializer_list<FComponentTypeID> InWriteDependencies)
```

Границы Ctags · строки 1236–1240

```
1238 Вызывает DynamicWriteMask.SetAll(InWriteDependencies)
1239 Возвращает *this
```

<a id="sym-1472722"></a>

## UE::MovieScene::TFilteredEntityTask::AddDynamicWriteDependency

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1242 · function

```
TFilteredEntityTask<T...> & UE::MovieScene::TFilteredEntityTask::AddDynamicWriteDependency(TArrayView<ComponentType> InWriteDependencies)
```

Границы Ctags · строки 1242–1249

```
1244 Перебор — for (FComponentTypeID Component : InWriteDependencies)
1246   Вызывает DynamicWriteMask.Set(Component)
1248 Возвращает *this
```

<a id="sym-1472723"></a>

## UE::MovieScene::TFilteredEntityTask::AddDynamicWriteDependency

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1250 · function

```
TFilteredEntityTask<T...> & UE::MovieScene::TFilteredEntityTask::AddDynamicWriteDependency(const FComponentMask & InDynamicWriteDependency)
```

Границы Ctags · строки 1250–1254

```
1252 Вызывает DynamicWriteMask.CombineWithBitwiseOR(InDynamicWriteDependency, EBitwiseOperatorFlags::MaxSize)
1253 Возвращает *this
```

<a id="sym-1472724"></a>

## UE::MovieScene::TFilteredEntityTask::Dispatch_PerAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1282 · function

```
FGraphEventRef UE::MovieScene::TFilteredEntityTask::Dispatch_PerAllocation(FEntityManager * EntityManager,const FSystemTaskPrerequisites & Prerequisites,FSystemSubsequentTasks * Subsequents,TaskConstructionArgs &&...InArgs) const
```

AST · строки 1282–1323

```
1284 Вызывает checkfSlow(IsInGameThread(), TEXT("Tasks can only be dispatched from the game thread."))
1286 Если (!Components.IsValid())
1288   Возвращает nullptr
1292 Если (!Components.HasAnyWork(EntityManager))
1294   Возвращает nullptr
1298 Объявляет — const bool bRunInline = !ensure(EntityManager->IsLockedDown()) || EntityManager->GetThreadingModel() == EEntityThreadingModel::NoThreading;
1299 Если (bRunInline)
1301   Объявляет — TaskImpl Task{ Forward<TaskConstructionArgs>(InArgs)... };
1302   Вызывает TEntityAllocationTaskBase<TaskImpl, T...>(EntityManager, *this).Run(Task)
1303   Возвращает nullptr
1305 Иначе
1307   Объявляет — FGraphEventArray GatheredPrereqs;
1308   Вызывает Components.PopulatePrerequisites(Prerequisites, &GatheredPrereqs)
1310   Объявляет — ENamedThreads::Type ThisThread = EntityManager->GetDispatchThread();
1311   Вызывает checkSlow(ThisThread != ENamedThreads::AnyThread)
1313   Объявляет — FGraphEventRef NewTask = TGraphTask< TEntityAllocationTask<TaskImpl, T...> >::CreateTask(GatheredPrereqs.Num() != 0 ? &GatheredPrereqs : nullptr, ThisThread) .ConstructAndDispatchWhenReady( EntityManager, *this, Forward<TaskConstructionArgs>(InArgs)... );
1316   Если (Subsequents)
1318     Вызывает Components.PopulateSubsequents(NewTask, *Subsequents)
1321   Возвращает NewTask
```

<a id="sym-1472725"></a>

## UE::MovieScene::TFilteredEntityTask::RunInline_PerAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1326 · function

```
void UE::MovieScene::TFilteredEntityTask::RunInline_PerAllocation(FEntityManager * EntityManager,TaskImpl & Task) const
```

AST · строки 1326–1332

```
1328 Если (Components.IsValid())
1330   Вызывает TEntityAllocationTaskBase<TaskImpl, T...>(EntityManager, *this).Run(Task)
```

<a id="sym-1472726"></a>

## UE::MovieScene::TFilteredEntityTask::Dispatch_PerEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1360 · function

```
FGraphEventRef UE::MovieScene::TFilteredEntityTask::Dispatch_PerEntity(FEntityManager * EntityManager,const FSystemTaskPrerequisites & Prerequisites,FSystemSubsequentTasks * Subsequents,TaskConstructionArgs &&...InArgs) const
```

AST · строки 1360–1401

```
1362 Вызывает checkfSlow(IsInGameThread(), TEXT("Tasks can only be dispatched from the game thread."))
1364 Если (!Components.IsValid())
1366   Возвращает nullptr
1370 Если (!Components.HasAnyWork(EntityManager))
1372   Возвращает nullptr
1376 Объявляет — const bool bRunInline = !ensure(EntityManager->IsLockedDown()) || EntityManager->GetThreadingModel() == EEntityThreadingModel::NoThreading;
1377 Если (bRunInline)
1379   Объявляет — TaskImpl Task{ Forward<TaskConstructionArgs>(InArgs)... };
1380   Вызывает TEntityTaskBase<TaskImpl, T...>(EntityManager, *this).Run(Task)
1381   Возвращает nullptr
1383 Иначе
1385   Объявляет — FGraphEventArray GatheredPrereqs;
1386   Вызывает Components.PopulatePrerequisites(Prerequisites, &GatheredPrereqs)
1388   Объявляет — ENamedThreads::Type ThisThread = EntityManager->GetDispatchThread();
1389   Вызывает checkSlow(ThisThread != ENamedThreads::AnyThread)
1391   Объявляет — FGraphEventRef NewTask = TGraphTask< TEntityTask<TaskImpl, T...> >::CreateTask(GatheredPrereqs.Num() != 0 ? &GatheredPrereqs : nullptr, ThisThread) .ConstructAndDispatchWhenReady( EntityManager, *this, Forward<TaskConstructionArgs>(InArgs)... );
1394   Если (Subsequents)
1396     Вызывает Components.PopulateSubsequents(NewTask, *Subsequents)
1399   Возвращает NewTask
```

<a id="sym-1472727"></a>

## UE::MovieScene::TFilteredEntityTask::Fork_PerEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1404 · function

```
FTaskID UE::MovieScene::TFilteredEntityTask::Fork_PerEntity(FEntityManager * EntityManager,IEntitySystemScheduler * InScheduler,TaskConstructionArgs &&...InArgs) const
```

AST · строки 1404–1419

```
1406 Объявляет — FTaskParams FinalParams = this->Components.CommonParams.TaskParams;
1407 Записывает в FinalParams.bSerialTasks значение false
1409 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1410   Записывает в FinalParams.DebugName значение GetGeneratedTypeName<TaskImpl>()
1413 Возвращает ScheduleImpl<TaskImpl>( EntityManager, InScheduler, FinalParams, TaskFunctionPtr(TInPlaceType<PreLockedAllocationItemFunctionPtr>(), TScheduledEntityTask<TaskImpl, T...>::ScheduledRun_PerEntity), Forward<TaskConstructionArgs>(InArgs)...)
```

<a id="sym-1472728"></a>

## UE::MovieScene::TFilteredEntityTask::Fork_PerAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1422 · function

```
FTaskID UE::MovieScene::TFilteredEntityTask::Fork_PerAllocation(FEntityManager * EntityManager,IEntitySystemScheduler * InScheduler,TaskConstructionArgs &&...InArgs) const
```

AST · строки 1422–1437

```
1424 Объявляет — FTaskParams FinalParams = this->Components.CommonParams.TaskParams;
1425 Записывает в FinalParams.bSerialTasks значение false
1427 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1428   Записывает в FinalParams.DebugName значение GetGeneratedTypeName<TaskImpl>()
1431 Возвращает ScheduleImpl<TaskImpl>( EntityManager, InScheduler, FinalParams, TaskFunctionPtr(TInPlaceType<PreLockedAllocationItemFunctionPtr>(), TScheduledEntityTask<TaskImpl, T...>::ScheduledRun_PerAllocation), Forward<TaskConstructionArgs>(InArgs)...)
```

<a id="sym-1472729"></a>

## UE::MovieScene::TFilteredEntityTask::Schedule_PerEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1440 · function

```
FTaskID UE::MovieScene::TFilteredEntityTask::Schedule_PerEntity(FEntityManager * EntityManager,IEntitySystemScheduler * InScheduler,TaskConstructionArgs &&...InArgs) const
```

AST · строки 1440–1455

```
1442 Объявляет — FTaskParams FinalParams = this->Components.CommonParams.TaskParams;
1443 Записывает в FinalParams.bSerialTasks значение true
1445 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1446   Записывает в FinalParams.DebugName значение GetGeneratedTypeName<TaskImpl>()
1449 Возвращает ScheduleImpl<TaskImpl>( EntityManager, InScheduler, FinalParams, TaskFunctionPtr(TInPlaceType<PreLockedAllocationItemFunctionPtr>(), TScheduledEntityTask<TaskImpl, T...>::ScheduledRun_PerEntity), Forward<TaskConstructionArgs>(InArgs)...)
```

<a id="sym-1472730"></a>

## UE::MovieScene::TFilteredEntityTask::Schedule_PerAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1458 · function

```
FTaskID UE::MovieScene::TFilteredEntityTask::Schedule_PerAllocation(FEntityManager * EntityManager,IEntitySystemScheduler * InScheduler,TaskConstructionArgs &&...InArgs) const
```

AST · строки 1458–1473

```
1460 Объявляет — FTaskParams FinalParams = this->Components.CommonParams.TaskParams;
1461 Записывает в FinalParams.bSerialTasks значение true
1463 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1464   Записывает в FinalParams.DebugName значение GetGeneratedTypeName<TaskImpl>()
1467 Возвращает ScheduleImpl<TaskImpl>( EntityManager, InScheduler, FinalParams, TaskFunctionPtr(TInPlaceType<PreLockedAllocationItemFunctionPtr>(), TScheduledEntityTask<TaskImpl, T...>::ScheduledRun_PerAllocation), Forward<TaskConstructionArgs>(InArgs)...)
```

<a id="sym-1472731"></a>

## UE::MovieScene::TFilteredEntityTask::RunInline_PerEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1476 · function

```
void UE::MovieScene::TFilteredEntityTask::RunInline_PerEntity(FEntityManager * EntityManager,TaskImpl Task) const
```

AST · строки 1476–1482

```
1478 Если (Components.IsValid())
1480   Вызывает TEntityTaskBase<TaskImpl, T...>(EntityManager, *this).Run(Task)
```

<a id="sym-1472732"></a>

## UE::MovieScene::TFilteredEntityTask::Iterate_PerEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1491 · function

```
void UE::MovieScene::TFilteredEntityTask::Iterate_PerEntity(FEntityManager * EntityManager,Callback && InCallback) const
```

AST · строки 1491–1494

```
1493 Вызывает Components.Iterate_PerEntityImpl(EntityManager, Filter, Forward<Callback>(InCallback))
```

<a id="sym-1472733"></a>

## UE::MovieScene::TFilteredEntityTask::Iterate_PerAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1503 · function

```
void UE::MovieScene::TFilteredEntityTask::Iterate_PerAllocation(FEntityManager * EntityManager,Callback && InCallback) const
```

AST · строки 1503–1506

```
1505 Вызывает Components.Iterate_PerAllocationImpl(EntityManager, Filter, Forward<Callback>(InCallback))
```

<a id="sym-1472734"></a>

## UE::MovieScene::TFilteredEntityTask::ScheduleImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1511 · function

```
FTaskID UE::MovieScene::TFilteredEntityTask::ScheduleImpl(FEntityManager * EntityManager,IEntitySystemScheduler * InScheduler,const FTaskParams & TaskParams,TaskFunctionPtr InFunction,TaskConstructionArgs &&...InArgs) const
```

AST · строки 1511–1551

```
1513 Если (!Components.IsValid())
1515   Возвращает FTaskID::None()
1518 Если (!Components.HasAnyWork(EntityManager))
1520   Возвращает FTaskID::None()
1523 Операция — using TaskType = TScheduledEntityTask<TaskImpl, T...>;
1524 Объявляет — TSharedPtr<TaskType> SharedTask = MakeShared<TaskType>(Components, Forward<TaskConstructionArgs>(InArgs)...);
1526 Объявляет — FComponentMask ReadDependencies = DynamicReadMask, WriteDependencies = DynamicWriteMask;
1527 Вызывает Components.PopulateReadWriteDependencies(ReadDependencies, WriteDependencies)
1529 Объявляет — auto PrelockComponentData = [this](FEntityAllocationIteratorItem Allocation, TArray<FPreLockedDataPtr>& OutComponentHeaders) { this->Components.PreLockComponentHeaders(Allocation, OutComponentHeaders); };
1534 Объявляет — FTaskID TaskID = InScheduler->CreateForkedAllocationTask(TaskParams, SharedTask, InFunction, PrelockComponentData, Filter, ReadDependencies, WriteDependencies);
1536 Если (!TaskID && TaskParams.bForcePrePostTask)
1538   Записывает в TaskID значение InScheduler->AddNullTask()
1541 Если (TaskID)
1543   Объявляет — FTaskID PreTask = SchedulePreTask(InScheduler, TaskParams, SharedTask, (TaskImpl*)0);
1544   Вызывает InScheduler->AddChildFront(TaskID, PreTask)
1546   Объявляет — FTaskID PostTask = SchedulePostTask(InScheduler, TaskParams, SharedTask, (TaskImpl*)0);
1547   Вызывает InScheduler->AddChildBack(TaskID, PostTask)
1550 Возвращает TaskID
```

<a id="sym-1472735"></a>

## UE::MovieScene::TFilteredEntityTask::ScheduleImpl::__anonf6b0312d0302

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1530 · function

```
UE::MovieScene::TFilteredEntityTask::ScheduleImpl::__anonf6b0312d0302(FEntityAllocationIteratorItem Allocation, TArray<FPreLockedDataPtr>& OutComponentHeaders)
```

Лямбда AST · строки 1530–1532

```
1529 Захват лямбды — [this]
1531 Вызывает this->Components.PreLockComponentHeaders(Allocation, OutComponentHeaders)
```

<a id="sym-1472736"></a>

## UE::MovieScene::TEntityTaskBase::TEntityTaskBase

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1565 · function

```
UE::MovieScene::TEntityTaskBase::TEntityTaskBase(FEntityManager * InEntityManager,const TEntityTaskComponents<ComponentTypes...> & InComponents)
```

AST · строки 1565–1569

```
1566 Инициализирует — : FilteredTask(InComponents) , EntityManager(InEntityManager) , WriteContext(*InEntityManager)
1569 Пустое тело функции.
```

<a id="sym-1472737"></a>

## UE::MovieScene::TEntityTaskBase::TEntityTaskBase

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1571 · function

```
UE::MovieScene::TEntityTaskBase::TEntityTaskBase(FEntityManager * InEntityManager,const TFilteredEntityTask<ComponentTypes...> & InFilteredTask)
```

AST · строки 1571–1575

```
1572 Инициализирует — : FilteredTask(InFilteredTask) , EntityManager(InEntityManager) , WriteContext(*InEntityManager)
1575 Пустое тело функции.
```

<a id="sym-1472738"></a>

## UE::MovieScene::TEntityTaskBase::GetStatId

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1577 · function

```
TStatId UE::MovieScene::TEntityTaskBase::GetStatId() const
```

Возвращает результат FilteredTask.GetStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1577–1580

```
1579 Возвращает FilteredTask.GetStatId()
```

<a id="sym-1472739"></a>

## UE::MovieScene::TEntityTaskBase::GetDesiredThread

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1582 · function

```
ENamedThreads::Type UE::MovieScene::TEntityTaskBase::GetDesiredThread() const
```

Возвращает результат FilteredTask.GetDesiredThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1582–1585

```
1584 Возвращает FilteredTask.GetDesiredThread()
```

<a id="sym-1472740"></a>

## UE::MovieScene::TEntityTaskBase::Run

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1587 · function

```
void UE::MovieScene::TEntityTaskBase::Run(TaskImpl & TaskImplInstance)
```

AST · строки 1587–1602

```
1589 Вызывает PreTask(&TaskImplInstance)
1591 Объявляет — EComponentHeaderLockMode LockMode = EntityManager->GetThreadingModel() == EEntityThreadingModel::NoThreading ? EComponentHeaderLockMode::LockFree : EComponentHeaderLockMode::Mutex;
1595 Перебор — for (FEntityAllocationIteratorItem Item : EntityManager->Iterate(&FilteredTask.GetFilter()))
1597   Объявляет — FEntityAllocationMutexGuard LockGuard(Item, LockMode);
1598   Вызывает Caller::ForEachEntityImpl(TaskImplInstance, Item, WriteContext, FilteredTask.GetComponents())
1601 Вызывает PostTask(&TaskImplInstance)
```

<a id="sym-1472741"></a>

## UE::MovieScene::TEntityTaskBase::PreTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1606 · function

```
void UE::MovieScene::TEntityTaskBase::PreTask(void *,...)
```

AST · строки 1606–1606

```
1606 Пустое тело функции.
```

<a id="sym-1472742"></a>

## UE::MovieScene::TEntityTaskBase::PreTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1607 · function

```
void UE::MovieScene::TEntityTaskBase::PreTask(T * InTask,decltype(& T::PreTask) * =0)
```

Передаёт управление InTask->PreTask без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1607–1610

```
1609 Вызывает InTask->PreTask()
```

<a id="sym-1472743"></a>

## UE::MovieScene::TEntityTaskBase::PostTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1612 · function

```
void UE::MovieScene::TEntityTaskBase::PostTask(void *,...)
```

AST · строки 1612–1612

```
1612 Пустое тело функции.
```

<a id="sym-1472744"></a>

## UE::MovieScene::TEntityTaskBase::PostTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1613 · function

```
void UE::MovieScene::TEntityTaskBase::PostTask(T * InTask,decltype(& T::PostTask) * =0)
```

Передаёт управление InTask->PostTask без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1613–1616

```
1615 Вызывает InTask->PostTask()
```

<a id="sym-1472745"></a>

## UE::MovieScene::TEntityTask::TEntityTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1629 · function

```
UE::MovieScene::TEntityTask::TEntityTask(FEntityManager * InEntityManager,const TEntityTaskComponents<ComponentTypes...> & InComponents,ArgTypes &&...InArgs)
```

AST · строки 1629–1632

```
1630 Инициализирует — : TEntityTaskBase<TaskImpl, ComponentTypes...>(InEntityManager, InComponents) , TaskImplInstance{ Forward<ArgTypes>(InArgs)... }
1632 Пустое тело функции.
```

<a id="sym-1472746"></a>

## UE::MovieScene::TEntityTask::TEntityTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1635 · function

```
UE::MovieScene::TEntityTask::TEntityTask(FEntityManager * InEntityManager,const TFilteredEntityTask<ComponentTypes...> & InFilteredTask,ArgTypes &&...InArgs)
```

AST · строки 1635–1638

```
1636 Инициализирует — : TEntityTaskBase<TaskImpl, ComponentTypes...>(InEntityManager, InFilteredTask) , TaskImplInstance{ Forward<ArgTypes>(InArgs)... }
1638 Пустое тело функции.
```

<a id="sym-1472747"></a>

## UE::MovieScene::TEntityTask::GetSubsequentsMode

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1640 · function

```
ESubsequentsMode::Type UE::MovieScene::TEntityTask::GetSubsequentsMode()
```

AST · строки 1640–1643

```
1642 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1472748"></a>

## UE::MovieScene::TEntityTask::DoTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1645 · function

```
void UE::MovieScene::TEntityTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & CompletionGraphEvent)
```

AST · строки 1645–1658

```
1647 Если (this->FilteredTask.ShouldBreakOnRun())
1649   Вызывает UE_DEBUG_BREAK()
1652 Если ((this->FilteredTask.GetDesiredThread() & ENamedThreads::AnyThread) == 0)
1654   Вызывает checkf(CurrentThread == this->FilteredTask.GetDesiredThread(), TEXT("MovieScene evaluation task is not being run on its desired thread"))
1657 Вызывает this->Run(TaskImplInstance)
```

<a id="sym-1472749"></a>

## UE::MovieScene::TScheduledEntityTask::TScheduledEntityTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1669 · function

```
UE::MovieScene::TScheduledEntityTask::TScheduledEntityTask(const TEntityTaskComponents<ComponentTypes...> & InComponents,ArgTypes &&...InArgs)
```

AST · строки 1669–1672

```
1670 Инициализирует — : TaskImplInstance{ Forward<ArgTypes>(InArgs)... } , Components(InComponents)
1672 Пустое тело функции.
```

<a id="sym-1472750"></a>

## UE::MovieScene::TScheduledEntityTask::PreTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1674 · function

```
void UE::MovieScene::TScheduledEntityTask::PreTask() const
```

AST · строки 1674–1678

```
1677 Вызывает PreTaskImpl(const_cast<TaskImpl*>(&TaskImplInstance))
```

<a id="sym-1472751"></a>

## UE::MovieScene::TScheduledEntityTask::PostTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1679 · function

```
void UE::MovieScene::TScheduledEntityTask::PostTask() const
```

AST · строки 1679–1683

```
1682 Вызывает PostTaskImpl(const_cast<TaskImpl*>(&TaskImplInstance))
```

<a id="sym-1472752"></a>

## UE::MovieScene::TScheduledEntityTask::ScheduledRun_PerEntity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1685 · function

```
AUTORTFM_INFER void UE::MovieScene::TScheduledEntityTask::ScheduledRun_PerEntity(FEntityAllocationIteratorItem Item,TArrayView<const FPreLockedDataPtr> PreLockedData,const ITaskContext * Context,FEntityAllocationWriteContext WriteContext)
```

AST · строки 1685–1689

```
1687 Объявляет — const TScheduledEntityTask<TaskImpl, ComponentTypes...>* This = static_cast<const TScheduledEntityTask<TaskImpl, ComponentTypes...>*>(Context);
1688 Вызывает Caller::ForEachEntityImpl(This->TaskImplInstance, Item, PreLockedData, WriteContext, This->Components)
```

<a id="sym-1472753"></a>

## UE::MovieScene::TScheduledEntityTask::ScheduledRun_PerAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1690 · function

```
AUTORTFM_INFER void UE::MovieScene::TScheduledEntityTask::ScheduledRun_PerAllocation(FEntityAllocationIteratorItem Item,TArrayView<const FPreLockedDataPtr> PreLockedData,const ITaskContext * Context,FEntityAllocationWriteContext WriteContext)
```

AST · строки 1690–1694

```
1692 Объявляет — const TScheduledEntityTask<TaskImpl, ComponentTypes...>* This = static_cast<const TScheduledEntityTask<TaskImpl, ComponentTypes...>*>(Context);
1693 Вызывает Caller::ForEachAllocationImpl(This->TaskImplInstance, Item, PreLockedData, WriteContext, This->Components)
```

<a id="sym-1472754"></a>

## UE::MovieScene::TScheduledEntityTask::PreTaskImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1697 · function

```
void UE::MovieScene::TScheduledEntityTask::PreTaskImpl(void *,...)
```

AST · строки 1697–1697

```
1697 Пустое тело функции.
```

<a id="sym-1472755"></a>

## UE::MovieScene::TScheduledEntityTask::PreTaskImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1698 · function

```
void UE::MovieScene::TScheduledEntityTask::PreTaskImpl(T * InTask,decltype(& T::PreTask) * =0)
```

Передаёт управление InTask->PreTask без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1698–1701

```
1700 Вызывает InTask->PreTask()
```

<a id="sym-1472756"></a>

## UE::MovieScene::TScheduledEntityTask::PostTaskImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1703 · function

```
void UE::MovieScene::TScheduledEntityTask::PostTaskImpl(void *,...)
```

AST · строки 1703–1703

```
1703 Пустое тело функции.
```

<a id="sym-1472757"></a>

## UE::MovieScene::TScheduledEntityTask::PostTaskImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1704 · function

```
void UE::MovieScene::TScheduledEntityTask::PostTaskImpl(T * InTask,decltype(& T::PostTask) * =0)
```

Передаёт управление InTask->PostTask без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1704–1707

```
1706 Вызывает InTask->PostTask()
```

<a id="sym-1472758"></a>

## UE::MovieScene::TEntityAllocationTaskBase::TEntityAllocationTaskBase

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1718 · function

```
UE::MovieScene::TEntityAllocationTaskBase::TEntityAllocationTaskBase(FEntityManager * InEntityManager,const TEntityTaskComponents<ComponentTypes...> & InComponents)
```

AST · строки 1718–1722

```
1719 Инициализирует — : ComponentFilter(InComponents) , EntityManager(InEntityManager) , WriteContext(*InEntityManager)
1722 Пустое тело функции.
```

<a id="sym-1472759"></a>

## UE::MovieScene::TEntityAllocationTaskBase::TEntityAllocationTaskBase

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1724 · function

```
UE::MovieScene::TEntityAllocationTaskBase::TEntityAllocationTaskBase(FEntityManager * InEntityManager,const TFilteredEntityTask<ComponentTypes...> & InComponentFilter)
```

AST · строки 1724–1728

```
1725 Инициализирует — : ComponentFilter(InComponentFilter) , EntityManager(InEntityManager) , WriteContext(*InEntityManager)
1728 Пустое тело функции.
```

<a id="sym-1472760"></a>

## UE::MovieScene::TEntityAllocationTaskBase::GetStatId

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1730 · function

```
TStatId UE::MovieScene::TEntityAllocationTaskBase::GetStatId() const
```

Возвращает результат ComponentFilter.GetStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1730–1733

```
1732 Возвращает ComponentFilter.GetStatId()
```

<a id="sym-1472761"></a>

## UE::MovieScene::TEntityAllocationTaskBase::GetDesiredThread

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1735 · function

```
ENamedThreads::Type UE::MovieScene::TEntityAllocationTaskBase::GetDesiredThread() const
```

Возвращает результат ComponentFilter.GetDesiredThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1735–1738

```
1737 Возвращает ComponentFilter.GetDesiredThread()
```

<a id="sym-1472762"></a>

## UE::MovieScene::TEntityAllocationTaskBase::Run

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1740 · function

```
void UE::MovieScene::TEntityAllocationTaskBase::Run(TaskImpl & TaskImplInstance)
```

AST · строки 1740–1755

```
1742 Вызывает PreTask(&TaskImplInstance)
1744 Объявляет — EComponentHeaderLockMode LockMode = EntityManager->GetThreadingModel() == EEntityThreadingModel::NoThreading ? EComponentHeaderLockMode::LockFree : EComponentHeaderLockMode::Mutex;
1748 Перебор — for (FEntityAllocationIteratorItem Item : EntityManager->Iterate(&ComponentFilter.GetFilter()))
1750   Объявляет — FEntityAllocationMutexGuard LockGuard(Item.GetAllocation(), LockMode);
1751   Вызывает Caller::ForEachAllocationImpl(TaskImplInstance, Item, WriteContext, ComponentFilter.GetComponents())
1754 Вызывает PostTask(&TaskImplInstance)
```

<a id="sym-1472763"></a>

## UE::MovieScene::TEntityAllocationTaskBase::PreTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1759 · function

```
void UE::MovieScene::TEntityAllocationTaskBase::PreTask(void *,...)
```

AST · строки 1759–1759

```
1759 Пустое тело функции.
```

<a id="sym-1472764"></a>

## UE::MovieScene::TEntityAllocationTaskBase::PreTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1760 · function

```
void UE::MovieScene::TEntityAllocationTaskBase::PreTask(T * InTask,decltype(& T::PreTask) * =0)
```

Передаёт управление InTask->PreTask без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1760–1763

```
1762 Вызывает InTask->PreTask()
```

<a id="sym-1472765"></a>

## UE::MovieScene::TEntityAllocationTaskBase::PostTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1765 · function

```
void UE::MovieScene::TEntityAllocationTaskBase::PostTask(void *,...)
```

AST · строки 1765–1765

```
1765 Пустое тело функции.
```

<a id="sym-1472766"></a>

## UE::MovieScene::TEntityAllocationTaskBase::PostTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1766 · function

```
void UE::MovieScene::TEntityAllocationTaskBase::PostTask(T * InTask,decltype(& T::PostTask) * =0)
```

Передаёт управление InTask->PostTask без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1766–1769

```
1768 Вызывает InTask->PostTask()
```

<a id="sym-1472767"></a>

## UE::MovieScene::TEntityAllocationTask::TEntityAllocationTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1784 · function

```
UE::MovieScene::TEntityAllocationTask::TEntityAllocationTask(FEntityManager * InEntityManager,const TEntityTaskComponents<ComponentTypes...> & InComponents,ArgTypes &&...InArgs)
```

AST · строки 1784–1787

```
1785 Инициализирует — : TEntityAllocationTaskBase<TaskImpl, ComponentTypes...>(InEntityManager, InComponents) , TaskImplInstance{ Forward<ArgTypes>(InArgs)... }
1787 Пустое тело функции.
```

<a id="sym-1472768"></a>

## UE::MovieScene::TEntityAllocationTask::TEntityAllocationTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1790 · function

```
UE::MovieScene::TEntityAllocationTask::TEntityAllocationTask(FEntityManager * InEntityManager,const TFilteredEntityTask<ComponentTypes...> & InComponentFilter,ArgTypes &&...InArgs)
```

AST · строки 1790–1793

```
1791 Инициализирует — : TEntityAllocationTaskBase<TaskImpl, ComponentTypes...>(InEntityManager, InComponentFilter) , TaskImplInstance{ Forward<ArgTypes>(InArgs)... }
1793 Пустое тело функции.
```

<a id="sym-1472769"></a>

## UE::MovieScene::TEntityAllocationTask::GetSubsequentsMode

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1795 · function

```
ESubsequentsMode::Type UE::MovieScene::TEntityAllocationTask::GetSubsequentsMode()
```

AST · строки 1795–1798

```
1797 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1472770"></a>

## UE::MovieScene::TEntityAllocationTask::DoTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1800 · function

```
void UE::MovieScene::TEntityAllocationTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & CompletionGraphEvent)
```

AST · строки 1800–1813

```
1802 Если (this->ComponentFilter.ShouldBreakOnRun())
1804   Вызывает UE_DEBUG_BREAK()
1807 Если ((this->ComponentFilter.GetDesiredThread() & ENamedThreads::AnyThread) == 0)
1809   Вызывает checkf(CurrentThread == this->ComponentFilter.GetDesiredThread(), TEXT("MovieScene evaluation task is not being run on its desired thread"))
1812 Вызывает this->Run(TaskImplInstance)
```

<a id="sym-1472771"></a>

## UE::MovieScene::TUnstructuredTask::TUnstructuredTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1824 · function

```
UE::MovieScene::TUnstructuredTask::TUnstructuredTask(const FCommonEntityTaskParams & InCommonParams,ArgTypes &&...InArgs)
```

AST · строки 1824–1827

```
1825 Инициализирует — : TaskImplInstance{ Forward<ArgTypes>(InArgs)... } , CommonParams(InCommonParams)
1827 Пустое тело функции.
```

<a id="sym-1472772"></a>

## UE::MovieScene::TUnstructuredTask::GetStatId

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1829 · function

```
TStatId UE::MovieScene::TUnstructuredTask::GetStatId() const
```

AST · строки 1829–1832

```
1831 Возвращает CommonParams.TaskParams.StatId
```

<a id="sym-1472773"></a>

## UE::MovieScene::TUnstructuredTask::GetDesiredThread

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1834 · function

```
ENamedThreads::Type UE::MovieScene::TUnstructuredTask::GetDesiredThread() const
```

AST · строки 1834–1837

```
1836 Возвращает CommonParams.DesiredThread
```

<a id="sym-1472774"></a>

## UE::MovieScene::TUnstructuredTask::GetSubsequentsMode

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1839 · function

```
ESubsequentsMode::Type UE::MovieScene::TUnstructuredTask::GetSubsequentsMode()
```

AST · строки 1839–1842

```
1841 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1472775"></a>

## UE::MovieScene::TUnstructuredTask::DoTask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1844 · function

```
void UE::MovieScene::TUnstructuredTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & CompletionGraphEvent)
```

AST · строки 1844–1857

```
1846 Если (CommonParams.bBreakOnRun)
1848   Вызывает UE_DEBUG_BREAK()
1851 Если ((CommonParams.DesiredThread & ENamedThreads::AnyThread) == 0)
1853   Вызывает checkf(CurrentThread == CommonParams.DesiredThread, TEXT("MovieScene evaluation task is not being run on its desired thread"))
1856 Вызывает TaskImplInstance.Run()
```

<a id="sym-1472776"></a>

## UE::MovieScene::TPrelockedDataOffsets::TPrelockedDataOffsets

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1876 · function

```
UE::MovieScene::TPrelockedDataOffsets::TPrelockedDataOffsets()
```

AST · строки 1876–1880

```
1878 Объявляет — int Index = 0, DataIndex = 0;
1879 Операция — (..., Assign(Index, DataIndex, AccessorTypes::PreLockedDataNum))
```

<a id="sym-1472777"></a>

## UE::MovieScene::TPrelockedDataOffsets::Assign

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1881 · function

```
void UE::MovieScene::TPrelockedDataOffsets::Assign(int & Index,int & DataIndex,int DataSize)
```

AST · строки 1881–1886

```
1883 Записывает в StartOffset[Index] значение DataIndex
1884 Обновляет DataIndex операцией += с DataSize
1885 Операция — ++Index
```

<a id="sym-1472778"></a>

## UE::MovieScene::TEntityTaskCaller_AutoExpansion::ForEachEntityImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1893 · function

```
void UE::MovieScene::TEntityTaskCaller_AutoExpansion::ForEachEntityImpl(TaskImpl & TaskImplInstance,FEntityAllocationIteratorItem Item,TArrayView<const FPreLockedDataPtr> PreLockedData,FEntityAllocationWriteContext WriteContext,const TEntityTaskComponents<AccessorTypes...> & Components)
```

AST · строки 1893–1905

```
1895 Объявляет — FEntityIterationResult Result;
1897 Объявляет — constexpr TPrelockedDataOffsets<AccessorTypes...> PrelockedDataOffsets;
1898 Объявляет — auto ResolvedComponentData = MakeTuple( Components.template GetAccessor<Indices>().ResolvePreLockedComponentData(Item, &PreLockedData[PrelockedDataOffsets.StartOffset[Indices]], WriteContext)... );
1900 Объявляет — const int32 Num = Item.GetAllocation()->Num();
1901 Цикл — for (int32 ComponentOffset = 0; ComponentOffset < Num && Result.Value; ++ComponentOffset )
1903   Записывает в Result значение (TaskImplInstance.ForEachEntity(GetComponentAtIndex(&ResolvedComponentData.template Get<Indices>(), ComponentOffset)... ), Result)
```

<a id="sym-1472779"></a>

## UE::MovieScene::TEntityTaskCaller_AutoExpansion::ForEachEntityImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1908 · function

```
void UE::MovieScene::TEntityTaskCaller_AutoExpansion::ForEachEntityImpl(TaskImpl & TaskImplInstance,FEntityAllocationIteratorItem Item,FEntityAllocationWriteContext WriteContext,const TEntityTaskComponents<AccessorTypes...> & Components)
```

AST · строки 1908–1920

```
1910 Объявляет — FEntityIterationResult Result;
1913 Объявляет — auto LockedComponentData = MakeTuple( Components.template GetAccessor<Indices>().LockComponentData(Item, WriteContext)... );
1915 Объявляет — const int32 Num = Item.GetAllocation()->Num();
1916 Цикл — for (int32 ComponentOffset = 0; ComponentOffset < Num && Result.Value; ++ComponentOffset )
1918   Записывает в Result значение (TaskImplInstance.ForEachEntity(GetComponentAtIndex(&LockedComponentData.template Get<Indices>(), ComponentOffset)... ), Result)
```

<a id="sym-1472780"></a>

## UE::MovieScene::TEntityTaskCaller_AutoExpansion::ForEachAllocationImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1923 · function

```
void UE::MovieScene::TEntityTaskCaller_AutoExpansion::ForEachAllocationImpl(TaskImpl & TaskImplInstance,FEntityAllocationIteratorItem Item,TArrayView<const FPreLockedDataPtr> PreLockedData,FEntityAllocationWriteContext WriteContext,const TEntityTaskComponents<AccessorTypes...> & Components)
```

AST · строки 1923–1928

```
1925 Объявляет — constexpr TPrelockedDataOffsets<AccessorTypes...> PrelockedDataOffsets;
1926 Объявляет — const FEntityAllocation* Allocation = Item.GetAllocation();
1927 Вызывает TaskImplInstance.ForEachAllocation(Item, Components.template GetAccessor<Indices>().ResolvePreLockedComponentData(Item, &PreLockedData[PrelockedDataOffsets.StartOffset[Indices]], WriteContext)...)
```

<a id="sym-1472781"></a>

## UE::MovieScene::TEntityTaskCaller_AutoExpansion::ForEachAllocationImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1931 · function

```
void UE::MovieScene::TEntityTaskCaller_AutoExpansion::ForEachAllocationImpl(TaskImpl & TaskImplInstance,FEntityAllocationIteratorItem Item,FEntityAllocationWriteContext WriteContext,const TEntityTaskComponents<AccessorTypes...> & Components)
```

AST · строки 1931–1935

```
1933 Объявляет — auto LockedComponentData = MakeTuple( Components.template GetAccessor<Indices>().LockComponentData(Item, WriteContext)... );
1934 Вызывает TaskImplInstance.ForEachAllocation(Item, LockedComponentData.template Get<Indices>()...)
```

<a id="sym-1472782"></a>

## UE::MovieScene::TEntityTaskCaller::ForEachEntityImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1947 · function

```
void UE::MovieScene::TEntityTaskCaller::ForEachEntityImpl(TaskImpl & TaskImplInstance,...)
```

AST · строки 1947–1950

```
1949 Операция — static_assert(!std::is_same_v<TaskImpl, TaskImpl>, "non-expanded entity iteration is not supported");
```

<a id="sym-1472783"></a>

## UE::MovieScene::TEntityTaskCaller::ForEachAllocationImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1953 · function

```
void UE::MovieScene::TEntityTaskCaller::ForEachAllocationImpl(TaskImpl & TaskImplInstance,FEntityAllocationIteratorItem Item,TArrayView<const FPreLockedDataPtr> PreLockedData,FEntityAllocationWriteContext WriteContext,const TEntityTaskComponents<AccessorTypes...> & Components)
```

Передаёт управление TaskImplInstance.ForEachAllocation с аргументами Item, Components, PreLockedData. Сам вызов записан как отдельная инструкция.

AST · строки 1953–1956

```
1955 Вызывает TaskImplInstance.ForEachAllocation(Item, Components, PreLockedData)
```

<a id="sym-1472784"></a>

## UE::MovieScene::TEntityTaskCaller::ForEachAllocationImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTask.h, строка 1959 · function

```
void UE::MovieScene::TEntityTaskCaller::ForEachAllocationImpl(TaskImpl & TaskImplInstance,FEntityAllocationIteratorItem Item,const TEntityTaskComponents<AccessorTypes...> & Components)
```

Передаёт управление TaskImplInstance.ForEachAllocation с аргументами Item, Components. Сам вызов записан как отдельная инструкция.

AST · строки 1959–1962

```
1961 Вызывает TaskImplInstance.ForEachAllocation(Item, Components)
```

<a id="sym-1472785"></a>

## UE::MovieScene::ENUM_CLASS_FLAGS

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 67 · prototype

```
UE::MovieScene::ENUM_CLASS_FLAGS(ESystemPhase)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1472786"></a>

## UE::MovieScene::ENUM_CLASS_FLAGS

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 85 · prototype

```
UE::MovieScene::ENUM_CLASS_FLAGS(EComponentTypeFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1472787"></a>

## UE::MovieScene::ENUM_CLASS_FLAGS

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 97 · prototype

```
UE::MovieScene::ENUM_CLASS_FLAGS(EComplexFilterMode)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1472788"></a>

## UE::MovieScene::FInterrogationChannel::FInterrogationChannel

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 127 · function

```
UE::MovieScene::FInterrogationChannel::FInterrogationChannel()
```

AST · строки 127–129

```
128 Инициализирует — : Value(INDEX_NONE)
129 Пустое тело функции.
```

<a id="sym-1472789"></a>

## UE::MovieScene::FInterrogationChannel::operator ++

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 134 · function

```
FInterrogationChannel UE::MovieScene::FInterrogationChannel::operator ++()
```

AST · строки 134–138

```
136 Вызывает check( Value != INDEX_NONE )
137 Возвращает FInterrogationChannel(++Value)
```

<a id="sym-1472790"></a>

## UE::MovieScene::FInterrogationChannel::operator bool

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 143 · function

```
UE::MovieScene::FInterrogationChannel::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 143–146

```
145 Возвращает IsValid()
```

<a id="sym-1472791"></a>

## UE::MovieScene::FInterrogationChannel::IsValid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 151 · function

```
bool UE::MovieScene::FInterrogationChannel::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда INDEX_NONE.

AST · строки 151–154

```
153 Возвращает Value != INDEX_NONE
```

<a id="sym-1472792"></a>

## UE::MovieScene::FInterrogationChannel::AsIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 159 · function

```
int32 UE::MovieScene::FInterrogationChannel::AsIndex() const
```

AST · строки 159–163

```
161 Вызывает check(Value != INDEX_NONE)
162 Возвращает Value
```

<a id="sym-1472793"></a>

## UE::MovieScene::FInterrogationChannel::Default

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 168 · function

```
FInterrogationChannel UE::MovieScene::FInterrogationChannel::Default()
```

Возвращает результат FInterrogationChannel с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает FInterrogationChannel(0)
```

<a id="sym-1472794"></a>

## UE::MovieScene::FInterrogationChannel::First

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 176 · function

```
FInterrogationChannel UE::MovieScene::FInterrogationChannel::First()
```

Возвращает результат FInterrogationChannel с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает FInterrogationChannel(1)
```

<a id="sym-1472795"></a>

## UE::MovieScene::FInterrogationChannel::FromIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 184 · function

```
FInterrogationChannel UE::MovieScene::FInterrogationChannel::FromIndex(int32 InIndex)
```

Возвращает результат FInterrogationChannel с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает FInterrogationChannel(InIndex)
```

<a id="sym-1472796"></a>

## UE::MovieScene::FInterrogationChannel::Last

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 192 · function

```
FInterrogationChannel UE::MovieScene::FInterrogationChannel::Last()
```

Возвращает результат FInterrogationChannel с аргументами MAX_int32. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает FInterrogationChannel(MAX_int32)
```

<a id="sym-1472797"></a>

## UE::MovieScene::FInterrogationChannel::Invalid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 200 · function

```
FInterrogationChannel UE::MovieScene::FInterrogationChannel::Invalid()
```

Возвращает результат FInterrogationChannel с аргументами INDEX_NONE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает FInterrogationChannel(INDEX_NONE)
```

<a id="sym-1472798"></a>

## UE::MovieScene::GetTypeHash

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 205 · function

```
uint32 UE::MovieScene::GetTypeHash(FInterrogationChannel In)
```

AST · строки 205–208

```
207 Возвращает In.Value
```

<a id="sym-1472799"></a>

## UE::MovieScene::operator ==

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 210 · function

```
bool UE::MovieScene::operator ==(FInterrogationChannel A,FInterrogationChannel B)
```

Результат определяет оператор == для левого операнда A.Value и правого операнда B.Value.

AST · строки 210–213

```
212 Возвращает A.Value == B.Value
```

<a id="sym-1472800"></a>

## UE::MovieScene::operator !=

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 215 · function

```
bool UE::MovieScene::operator !=(FInterrogationChannel A,FInterrogationChannel B)
```

Результат определяет оператор != для левого операнда A.Value и правого операнда B.Value.

AST · строки 215–218

```
217 Возвращает A.Value != B.Value
```

<a id="sym-1472801"></a>

## UE::MovieScene::operator <

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 220 · function

```
bool UE::MovieScene::operator <(FInterrogationChannel A,FInterrogationChannel B)
```

Результат определяет оператор < для левого операнда A.Value и правого операнда B.Value.

AST · строки 220–223

```
222 Возвращает A.Value < B.Value
```

<a id="sym-1472802"></a>

## UE::MovieScene::FInterrogationChannel::FInterrogationChannel

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 227 · function

```
UE::MovieScene::FInterrogationChannel::FInterrogationChannel(int32 InValue)
```

AST · строки 227–227

```
227 Инициализирует — : Value(InValue)
227 Пустое тело функции.
```

<a id="sym-1472803"></a>

## UE::MovieScene::FInterrogationKey::FInterrogationKey

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 244 · function

```
UE::MovieScene::FInterrogationKey::FInterrogationKey()
```

AST · строки 244–246

```
245 Инициализирует — : InterrogationIndex(-1)
246 Пустое тело функции.
```

<a id="sym-1472804"></a>

## UE::MovieScene::FInterrogationKey::FInterrogationKey

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 248 · function

```
UE::MovieScene::FInterrogationKey::FInterrogationKey(FInterrogationChannel InChannel,int32 InInterrogationIndex)
```

AST · строки 248–251

```
249 Инициализирует — : Channel(InChannel) , InterrogationIndex(InInterrogationIndex)
251 Пустое тело функции.
```

<a id="sym-1472805"></a>

## UE::MovieScene::FInterrogationKey::IsValid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 253 · function

```
bool UE::MovieScene::FInterrogationKey::IsValid() const
```

AST · строки 253–256

```
255 Возвращает Channel.IsValid() && InterrogationIndex != INDEX_NONE
```

<a id="sym-1472806"></a>

## UE::MovieScene::GetTypeHash

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 258 · function

```
uint32 UE::MovieScene::GetTypeHash(const FInterrogationKey & In)
```

AST · строки 258–261

```
260 Возвращает GetTypeHash(In.Channel) ^ In.InterrogationIndex
```

<a id="sym-1472807"></a>

## UE::MovieScene::operator ==

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 263 · function

```
bool UE::MovieScene::operator ==(const FInterrogationKey & A,const FInterrogationKey & B)
```

AST · строки 263–266

```
265 Возвращает A.Channel == B.Channel && A.InterrogationIndex == B.InterrogationIndex
```

<a id="sym-1472808"></a>

## UE::MovieScene::operator !=

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 268 · function

```
bool UE::MovieScene::operator !=(const FInterrogationKey & A,const FInterrogationKey & B)
```

AST · строки 268–271

```
270 Возвращает A.Channel != B.Channel || A.InterrogationIndex != B.InterrogationIndex
```

<a id="sym-1472809"></a>

## UE::MovieScene::FInterrogationKey::Default

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 273 · function

```
FInterrogationKey UE::MovieScene::FInterrogationKey::Default(int32 InInterrogationIndex=0)
```

AST · строки 273–276

```
275 Возвращает FInterrogationKey(FInterrogationChannel::Default(), InInterrogationIndex)
```

<a id="sym-1472810"></a>

## UE::MovieScene::FInterrogationInstance::IsValid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 287 · function

```
bool UE::MovieScene::FInterrogationInstance::IsValid() const
```

Результат определяет оператор != для левого операнда Sequence и правого операнда nullptr.

AST · строки 287–290

```
289 Возвращает Sequence != nullptr
```

<a id="sym-1472811"></a>

## UE::MovieScene::FEntityComponentFilter::Reset

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 297 · function

```
void UE::MovieScene::FEntityComponentFilter::Reset()
```

AST · строки 297–302

```
299 Вызывает AllMask.Reset()
300 Вызывает NoneMask.Reset()
301 Вызывает ComplexMasks.Reset()
```

<a id="sym-1472812"></a>

## UE::MovieScene::FEntityComponentFilter::Match

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 304 · prototype

```
bool UE::MovieScene::FEntityComponentFilter::Match(const FComponentMask & Input) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468290)

<a id="sym-1472813"></a>

## UE::MovieScene::FEntityComponentFilter::IsValid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 306 · prototype

```
bool UE::MovieScene::FEntityComponentFilter::IsValid() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468291)

<a id="sym-1472814"></a>

## UE::MovieScene::FEntityComponentFilter::All

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 308 · function

```
FEntityComponentFilter & UE::MovieScene::FEntityComponentFilter::All(const FComponentMask & InComponentMask)
```

Границы Ctags · строки 308–312

```
310 Вызывает AllMask.CombineWithBitwiseOR(InComponentMask, EBitwiseOperatorFlags::MaxSize)
311 Возвращает *this
```

<a id="sym-1472815"></a>

## UE::MovieScene::FEntityComponentFilter::All

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 313 · function

```
FEntityComponentFilter & UE::MovieScene::FEntityComponentFilter::All(std::initializer_list<FComponentTypeID> InComponentTypes)
```

Границы Ctags · строки 313–317

```
315 Вызывает AllMask.SetAll(InComponentTypes)
316 Возвращает *this
```

<a id="sym-1472816"></a>

## UE::MovieScene::FEntityComponentFilter::None

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 320 · function

```
FEntityComponentFilter & UE::MovieScene::FEntityComponentFilter::None(const FComponentMask & InComponentMask)
```

Границы Ctags · строки 320–324

```
322 Вызывает NoneMask.CombineWithBitwiseOR(InComponentMask, EBitwiseOperatorFlags::MaxSize)
323 Возвращает *this
```

<a id="sym-1472817"></a>

## UE::MovieScene::FEntityComponentFilter::None

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 325 · function

```
FEntityComponentFilter & UE::MovieScene::FEntityComponentFilter::None(std::initializer_list<FComponentTypeID> InComponentTypes)
```

Границы Ctags · строки 325–329

```
327 Вызывает NoneMask.SetAll(InComponentTypes)
328 Возвращает *this
```

<a id="sym-1472818"></a>

## UE::MovieScene::FEntityComponentFilter::Any

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 332 · function

```
FEntityComponentFilter & UE::MovieScene::FEntityComponentFilter::Any(const FComponentMask & InComponentMask)
```

Возвращает результат Complex с аргументами InComponentMask, EComplexFilterMode::OneOrMoreOf. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 332–335

```
334 Возвращает Complex(InComponentMask, EComplexFilterMode::OneOrMoreOf)
```

<a id="sym-1472819"></a>

## UE::MovieScene::FEntityComponentFilter::Any

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 336 · function

```
FEntityComponentFilter & UE::MovieScene::FEntityComponentFilter::Any(std::initializer_list<FComponentTypeID> InComponentTypes)
```

Возвращает результат Complex с аргументами InComponentTypes, EComplexFilterMode::OneOrMoreOf. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 336–339

```
338 Возвращает Complex(InComponentTypes, EComplexFilterMode::OneOrMoreOf)
```

<a id="sym-1472820"></a>

## UE::MovieScene::FEntityComponentFilter::AnyLenient

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 341 · function

```
FEntityComponentFilter & UE::MovieScene::FEntityComponentFilter::AnyLenient(std::initializer_list<FComponentTypeID> InComponentTypes)
```

Границы Ctags · строки 341–352

```
343 Объявляет — FComponentMask Mask;
344 Перебор — for (FComponentTypeID TypeID : InComponentTypes)
346   Если (TypeID)
348     Вызывает Mask.Set(TypeID)
351 Возвращает Any(Mask)
```

<a id="sym-1472821"></a>

## UE::MovieScene::FEntityComponentFilter::Deny

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 355 · function

```
FEntityComponentFilter & UE::MovieScene::FEntityComponentFilter::Deny(std::initializer_list<FComponentTypeID> InComponentTypes)
```

Возвращает результат Complex с аргументами InComponentTypes, EComplexFilterMode::AllOf | EComplexFilterMode::Negate. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 355–358

```
357 Возвращает Complex(InComponentTypes, EComplexFilterMode::AllOf | EComplexFilterMode::Negate)
```

<a id="sym-1472822"></a>

## UE::MovieScene::FEntityComponentFilter::Deny

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 360 · function

```
FEntityComponentFilter & UE::MovieScene::FEntityComponentFilter::Deny(const FComponentMask & InComponentMask)
```

Возвращает результат Complex с аргументами InComponentMask, EComplexFilterMode::AllOf | EComplexFilterMode::Negate. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 360–363

```
362 Возвращает Complex(InComponentMask, EComplexFilterMode::AllOf | EComplexFilterMode::Negate)
```

<a id="sym-1472823"></a>

## UE::MovieScene::FEntityComponentFilter::Complex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 366 · function

```
FEntityComponentFilter & UE::MovieScene::FEntityComponentFilter::Complex(std::initializer_list<FComponentTypeID> InComponentTypes,EComplexFilterMode ComplexMode)
```

Границы Ctags · строки 366–374

```
368 Если (InComponentTypes.size() > 0)
370   Объявляет — FComplexMask& ComplexMask = ComplexMasks.Emplace_GetRef(ComplexMode);
371   Вызывает ComplexMask.Mask.SetAll(InComponentTypes)
373 Возвращает *this
```

<a id="sym-1472824"></a>

## UE::MovieScene::FEntityComponentFilter::Complex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 376 · function

```
FEntityComponentFilter & UE::MovieScene::FEntityComponentFilter::Complex(const FComponentMask & InComponentMask,EComplexFilterMode ComplexMode)
```

Границы Ctags · строки 376–383

```
378 Если (InComponentMask.Num() > 0)
380   Вызывает ComplexMasks.Emplace(InComponentMask, ComplexMode)
382 Возвращает *this
```

<a id="sym-1472825"></a>

## UE::MovieScene::FEntityComponentFilter::Combine

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 385 · function

```
FEntityComponentFilter & UE::MovieScene::FEntityComponentFilter::Combine(const FEntityComponentFilter & CombineWith)
```

Границы Ctags · строки 385–402

```
387 Если (CombineWith.AllMask.Num() > 0)
389   Вызывает AllMask.CombineWithBitwiseOR(CombineWith.AllMask, EBitwiseOperatorFlags::MaxSize)
392 Если (CombineWith.NoneMask.Num() > 0)
394   Вызывает NoneMask.CombineWithBitwiseOR(CombineWith.NoneMask, EBitwiseOperatorFlags::MaxSize)
397 Если (CombineWith.ComplexMasks.Num() > 0)
399   Вызывает ComplexMasks.Append(CombineWith.ComplexMasks)
401 Возвращает *this
```

<a id="sym-1472826"></a>

## UE::MovieScene::FEntityComponentFilter::FComplexMask::FComplexMask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 408 · function

```
UE::MovieScene::FEntityComponentFilter::FComplexMask::FComplexMask(EComplexFilterMode InMode)
```

AST · строки 408–410

```
409 Инициализирует — : Mode(InMode)
410 Пустое тело функции.
```

<a id="sym-1472827"></a>

## UE::MovieScene::FEntityComponentFilter::FComplexMask::FComplexMask

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 411 · function

```
UE::MovieScene::FEntityComponentFilter::FComplexMask::FComplexMask(const FComponentMask & InMask,EComplexFilterMode InMode)
```

AST · строки 411–413

```
412 Инициализирует — : Mask(InMask), Mode(InMode)
413 Пустое тело функции.
```

<a id="sym-1472828"></a>

## UE::MovieScene::FEntityAllocationWriteContext::FEntityAllocationWriteContext

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 426 · prototype

```
UE::MovieScene::FEntityAllocationWriteContext::FEntityAllocationWriteContext(const FEntityManager & EntityManager)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468292)

<a id="sym-1472829"></a>

## UE::MovieScene::FEntityAllocationWriteContext::NewAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 428 · function

```
FEntityAllocationWriteContext UE::MovieScene::FEntityAllocationWriteContext::NewAllocation()
```

Возвращает результат FEntityAllocationWriteContext без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–431

```
430 Возвращает FEntityAllocationWriteContext()
```

<a id="sym-1472830"></a>

## UE::MovieScene::FEntityAllocationWriteContext::Add

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 433 · function

```
FEntityAllocationWriteContext UE::MovieScene::FEntityAllocationWriteContext::Add(FEntityAllocationWriteContext InOther) const
```

AST · строки 433–438

```
435 Объявляет — FEntityAllocationWriteContext Context;
436 Записывает в Context.SystemSerial значение SystemSerial + InOther.SystemSerial
437 Возвращает Context
```

<a id="sym-1472831"></a>

## UE::MovieScene::FEntityAllocationWriteContext::Subtract

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 439 · function

```
FEntityAllocationWriteContext UE::MovieScene::FEntityAllocationWriteContext::Subtract(FEntityAllocationWriteContext InOther) const
```

AST · строки 439–444

```
441 Объявляет — FEntityAllocationWriteContext Context;
442 Записывает в Context.SystemSerial значение SystemSerial - InOther.SystemSerial
443 Возвращает Context
```

<a id="sym-1472832"></a>

## UE::MovieScene::FEntityAllocationWriteContext::GetSystemSerial

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 445 · function

```
uint64 UE::MovieScene::FEntityAllocationWriteContext::GetSystemSerial() const
```

AST · строки 445–448

```
447 Возвращает SystemSerial
```

<a id="sym-1472833"></a>

## UE::MovieScene::FEntityAllocationWriteContext::FEntityAllocationWriteContext

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 452 · function

```
UE::MovieScene::FEntityAllocationWriteContext::FEntityAllocationWriteContext()
```

AST · строки 452–454

```
453 Инициализирует — : SystemSerial(0)
454 Пустое тело функции.
```

<a id="sym-1472834"></a>

## UE::MovieScene::FComponentHeader::FComponentHeader

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 461 · prototype

```
UE::MovieScene::FComponentHeader::FComponentHeader()
```

Явное объявление · строки 461–461

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1472835"></a>

## UE::MovieScene::FComponentHeader::FComponentHeader

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 463 · prototype

```
UE::MovieScene::FComponentHeader::FComponentHeader(FComponentHeader &&)
```

Явное объявление · строки 463–463

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1472836"></a>

## UE::MovieScene::FComponentHeader::operator =

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 464 · prototype

```
FComponentHeader & UE::MovieScene::FComponentHeader::operator =(FComponentHeader &&)
```

Явное объявление · строки 464–464

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1472837"></a>

## UE::MovieScene::FComponentHeader::FComponentHeader

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 466 · prototype

```
UE::MovieScene::FComponentHeader::FComponentHeader(const FComponentHeader &)
```

Явное объявление · строки 466–466

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1472838"></a>

## UE::MovieScene::FComponentHeader::operator =

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 467 · prototype

```
FComponentHeader & UE::MovieScene::FComponentHeader::operator =(const FComponentHeader &)
```

Явное объявление · строки 467–467

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1472839"></a>

## UE::MovieScene::FComponentHeader::~FComponentHeader

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 475 · prototype

```
UE::MovieScene::FComponentHeader::~FComponentHeader()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468300)

Комментарий исходника

```
This virtual destructor exists in order to create a vftable for this type
that is used by the debugger to locate and display the derived TComponentHeader<T> type
enabling visualization of the concrete type in the debugger. It is completely compiled
out when UE_MOVIESCENE_ENTITY_DEBUG is disabled ensuring this type is not polymorphic.
```

<a id="sym-1472840"></a>

## UE::MovieScene::FComponentHeader::FAutoRTFMCompiledOutAtomicInt32::fetch_add

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 500 · function

```
int32 UE::MovieScene::FComponentHeader::FAutoRTFMCompiledOutAtomicInt32::fetch_add(const int32 Value,const std::memory_order)
```

AST · строки 500–500

```
500 Возвращает 0
```

<a id="sym-1472841"></a>

## UE::MovieScene::FComponentHeader::FAutoRTFMCompiledOutAtomicInt32::fetch_sub

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 501 · function

```
int32 UE::MovieScene::FComponentHeader::FAutoRTFMCompiledOutAtomicInt32::fetch_sub(const int32 Value,const std::memory_order)
```

AST · строки 501–501

```
501 Возвращает 0
```

<a id="sym-1472842"></a>

## UE::MovieScene::FComponentHeader::FAutoRTFMCompiledOutAtomicInt32::exchange

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 502 · function

```
int32 UE::MovieScene::FComponentHeader::FAutoRTFMCompiledOutAtomicInt32::exchange(const int32 Value,const std::memory_order)
```

AST · строки 502–502

```
502 Возвращает 0
```

<a id="sym-1472843"></a>

## UE::MovieScene::FComponentHeader::IsTag

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 523 · function

```
bool UE::MovieScene::FComponentHeader::IsTag() const
```

Результат определяет оператор == для левого операнда Sizeof и правого операнда 0.

AST · строки 523–526

```
525 Возвращает Sizeof == 0
```

<a id="sym-1472844"></a>

## UE::MovieScene::FComponentHeader::HasData

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 535 · function

```
bool UE::MovieScene::FComponentHeader::HasData() const
```

Результат определяет оператор != для левого операнда Components и правого операнда nullptr.

AST · строки 535–538

```
537 Возвращает Components != nullptr
```

<a id="sym-1472845"></a>

## UE::MovieScene::FComponentHeader::GetValuePtr

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 543 · function

```
void * UE::MovieScene::FComponentHeader::GetValuePtr(int32 Offset) const
```

AST · строки 543–547

```
545 Вызывает check(!IsTag() && Components != nullptr)
546 Возвращает Components + Sizeof*Offset
```

<a id="sym-1472846"></a>

## UE::MovieScene::FComponentHeader::PostWriteComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 549 · function

```
void UE::MovieScene::FComponentHeader::PostWriteComponents(FEntityAllocationWriteContext InWriteContext) const
```

AST · строки 549–552

```
551 Записывает в SerialNumber значение FMath::Max(SerialNumber, InWriteContext.GetSystemSerial())
```

<a id="sym-1472847"></a>

## UE::MovieScene::FComponentHeader::HasBeenWrittenToSince

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 554 · function

```
bool UE::MovieScene::FComponentHeader::HasBeenWrittenToSince(uint64 InSystemSerial) const
```

Результат определяет оператор > для левого операнда SerialNumber и правого операнда InSystemSerial.

AST · строки 554–557

```
556 Возвращает SerialNumber > InSystemSerial
```

<a id="sym-1472848"></a>

## UE::MovieScene::FScopedHeaderReadLock::FScopedHeaderReadLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 566 · prototype

```
UE::MovieScene::FScopedHeaderReadLock::FScopedHeaderReadLock()
```

[Разбор связанной реализации](symbols-1473.md#sym-1472914)

<a id="sym-1472849"></a>

## UE::MovieScene::FScopedHeaderReadLock::FScopedHeaderReadLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 567 · prototype

```
UE::MovieScene::FScopedHeaderReadLock::FScopedHeaderReadLock(const FComponentHeader * InHeader,EComponentHeaderLockMode InLockMode)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472915)

<a id="sym-1472850"></a>

## UE::MovieScene::FScopedHeaderReadLock::FScopedHeaderReadLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 569 · prototype

```
UE::MovieScene::FScopedHeaderReadLock::FScopedHeaderReadLock(const FScopedHeaderReadLock & RHS)
```

Явное объявление · строки 569–569

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1472851"></a>

## UE::MovieScene::FScopedHeaderReadLock::operator =

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 570 · prototype

```
void UE::MovieScene::FScopedHeaderReadLock::operator =(const FScopedHeaderReadLock & RHS)
```

Явное объявление · строки 570–570

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1472852"></a>

## UE::MovieScene::FScopedHeaderReadLock::FScopedHeaderReadLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 572 · prototype

```
UE::MovieScene::FScopedHeaderReadLock::FScopedHeaderReadLock(FScopedHeaderReadLock && RHS)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472916)

<a id="sym-1472853"></a>

## UE::MovieScene::FScopedHeaderReadLock::operator =

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 573 · prototype

```
FScopedHeaderReadLock & UE::MovieScene::FScopedHeaderReadLock::operator =(FScopedHeaderReadLock && RHS)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472917)

<a id="sym-1472854"></a>

## UE::MovieScene::FScopedHeaderReadLock::~FScopedHeaderReadLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 575 · prototype

```
UE::MovieScene::FScopedHeaderReadLock::~FScopedHeaderReadLock()
```

[Разбор связанной реализации](symbols-1473.md#sym-1472918)

<a id="sym-1472855"></a>

## UE::MovieScene::FScopedHeaderWriteLock::FScopedHeaderWriteLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 588 · prototype

```
UE::MovieScene::FScopedHeaderWriteLock::FScopedHeaderWriteLock()
```

[Разбор связанной реализации](symbols-1473.md#sym-1472919)

<a id="sym-1472856"></a>

## UE::MovieScene::FScopedHeaderWriteLock::FScopedHeaderWriteLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 589 · prototype

```
UE::MovieScene::FScopedHeaderWriteLock::FScopedHeaderWriteLock(const FComponentHeader * InHeader,EComponentHeaderLockMode InLockMode,FEntityAllocationWriteContext InWriteContext)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472920)

<a id="sym-1472857"></a>

## UE::MovieScene::FScopedHeaderWriteLock::FScopedHeaderWriteLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 591 · prototype

```
UE::MovieScene::FScopedHeaderWriteLock::FScopedHeaderWriteLock(const FScopedHeaderWriteLock & RHS)
```

Явное объявление · строки 591–591

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1472858"></a>

## UE::MovieScene::FScopedHeaderWriteLock::operator =

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 592 · prototype

```
void UE::MovieScene::FScopedHeaderWriteLock::operator =(const FScopedHeaderWriteLock & RHS)
```

Явное объявление · строки 592–592

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1472859"></a>

## UE::MovieScene::FScopedHeaderWriteLock::FScopedHeaderWriteLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 594 · prototype

```
UE::MovieScene::FScopedHeaderWriteLock::FScopedHeaderWriteLock(FScopedHeaderWriteLock && RHS)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472921)

<a id="sym-1472860"></a>

## UE::MovieScene::FScopedHeaderWriteLock::operator =

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 595 · prototype

```
FScopedHeaderWriteLock & UE::MovieScene::FScopedHeaderWriteLock::operator =(FScopedHeaderWriteLock && RHS)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472922)

<a id="sym-1472861"></a>

## UE::MovieScene::FScopedHeaderWriteLock::~FScopedHeaderWriteLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 597 · prototype

```
UE::MovieScene::FScopedHeaderWriteLock::~FScopedHeaderWriteLock()
```

[Разбор связанной реализации](symbols-1473.md#sym-1472923)

<a id="sym-1472862"></a>

## UE::MovieScene::FEntityAllocation::FEntityAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 629 · function

```
UE::MovieScene::FEntityAllocation::FEntityAllocation()
```

AST · строки 629–636

```
630 Инициализирует — : SerialNumber(0) , NumComponents(0) , Size(0) , Capacity(0) , MaxCapacity(0) , LockMode(EComponentHeaderLockMode::Mutex)
636 Пустое тело функции.
```

<a id="sym-1472863"></a>

## UE::MovieScene::FEntityAllocation::~FEntityAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 641 · function

```
UE::MovieScene::FEntityAllocation::~FEntityAllocation()
```

AST · строки 641–647

```
643 Цикл — for (int32 Index = 0; Index < NumComponents; ++Index)
645   Вызывает ComponentHeaders[Index].~FComponentHeader()
```

<a id="sym-1472864"></a>

## UE::MovieScene::FEntityAllocation::FEntityAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 650 · prototype

```
UE::MovieScene::FEntityAllocation::FEntityAllocation(const FEntityAllocation &)
```

Явное объявление · строки 650–650

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1472865"></a>

## UE::MovieScene::FEntityAllocation::operator =

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 651 · prototype

```
FEntityAllocation & UE::MovieScene::FEntityAllocation::operator =(const FEntityAllocation &)
```

Явное объявление · строки 651–651

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1472866"></a>

## UE::MovieScene::FEntityAllocation::GetComponentHeaders

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 657 · function

```
TArrayView<const FComponentHeader> UE::MovieScene::FEntityAllocation::GetComponentHeaders() const
```

Возвращает результат MakeArrayView с аргументами ComponentHeaders, NumComponents. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 657–660

```
659 Возвращает MakeArrayView(ComponentHeaders, NumComponents)
```

<a id="sym-1472867"></a>

## UE::MovieScene::FEntityAllocation::GetComponentHeaders

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 666 · function

```
TArrayView<FComponentHeader> UE::MovieScene::FEntityAllocation::GetComponentHeaders()
```

Возвращает результат MakeArrayView с аргументами ComponentHeaders, NumComponents. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 666–669

```
668 Возвращает MakeArrayView(ComponentHeaders, NumComponents)
```

<a id="sym-1472868"></a>

## UE::MovieScene::FEntityAllocation::HasComponent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 678 · function

```
bool UE::MovieScene::FEntityAllocation::HasComponent(FComponentTypeID ComponentTypeID) const
```

AST · строки 678–681

```
680 Возвращает FindComponentHeader(ComponentTypeID) != nullptr
```

<a id="sym-1472869"></a>

## UE::MovieScene::FEntityAllocation::FindComponentHeader

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 690 · function

```
const FComponentHeader * UE::MovieScene::FEntityAllocation::FindComponentHeader(FComponentTypeID ComponentTypeID) const
```

AST · строки 690–693

```
692 Возвращает Algo::FindBy(GetComponentHeaders(), ComponentTypeID, &FComponentHeader::ComponentType)
```

<a id="sym-1472870"></a>

## UE::MovieScene::FEntityAllocation::FindComponentHeader

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 702 · function

```
FComponentHeader * UE::MovieScene::FEntityAllocation::FindComponentHeader(FComponentTypeID ComponentTypeID)
```

AST · строки 702–705

```
704 Возвращает Algo::FindBy(GetComponentHeaders(), ComponentTypeID, &FComponentHeader::ComponentType)
```

<a id="sym-1472871"></a>

## UE::MovieScene::FEntityAllocation::GetComponentHeaderChecked

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 714 · function

```
const FComponentHeader & UE::MovieScene::FEntityAllocation::GetComponentHeaderChecked(FComponentTypeID ComponentTypeID) const
```

Границы Ctags · строки 714–719

```
716 Объявляет — const FComponentHeader* Header = FindComponentHeader(ComponentTypeID);
717 Вызывает check(Header)
718 Возвращает *Header
```

<a id="sym-1472872"></a>

## UE::MovieScene::FEntityAllocation::GetComponentHeaderChecked

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 728 · function

```
FComponentHeader & UE::MovieScene::FEntityAllocation::GetComponentHeaderChecked(FComponentTypeID ComponentTypeID)
```

Границы Ctags · строки 728–733

```
730 Объявляет — FComponentHeader* Header = FindComponentHeader(ComponentTypeID);
731 Вызывает check(Header)
732 Возвращает *Header
```

<a id="sym-1472873"></a>

## UE::MovieScene::FEntityAllocation::GetEntityIDs

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 739 · function

```
TArrayView<const FMovieSceneEntityID> UE::MovieScene::FEntityAllocation::GetEntityIDs() const
```

Возвращает результат MakeArrayView с аргументами EntityIDs, Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 739–742

```
741 Возвращает MakeArrayView(EntityIDs, Size)
```

<a id="sym-1472874"></a>

## UE::MovieScene::FEntityAllocation::GetRawEntityIDs

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 748 · function

```
const FMovieSceneEntityID * UE::MovieScene::FEntityAllocation::GetRawEntityIDs() const
```

AST · строки 748–751

```
750 Возвращает EntityIDs
```

<a id="sym-1472875"></a>

## UE::MovieScene::FEntityAllocation::GetComponentDataAddress

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 757 · function

```
const void * UE::MovieScene::FEntityAllocation::GetComponentDataAddress() const
```

AST · строки 757–760

```
759 Возвращает ComponentData
```

<a id="sym-1472876"></a>

## UE::MovieScene::FEntityAllocation::GetUniqueID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 767 · function

```
uint32 UE::MovieScene::FEntityAllocation::GetUniqueID() const
```

AST · строки 767–770

```
769 Возвращает UniqueID
```

<a id="sym-1472877"></a>

## UE::MovieScene::FEntityAllocation::HasStructureChangedSince

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 777 · function

```
bool UE::MovieScene::FEntityAllocation::HasStructureChangedSince(uint64 InSystemVersion) const
```

Результат определяет оператор > для левого операнда SerialNumber и правого операнда InSystemVersion.

AST · строки 777–780

```
779 Возвращает SerialNumber > InSystemVersion
```

<a id="sym-1472878"></a>

## UE::MovieScene::FEntityAllocation::PostModifyStructureExcludingHeaders

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 786 · function

```
void UE::MovieScene::FEntityAllocation::PostModifyStructureExcludingHeaders(FEntityAllocationWriteContext InWriteContext)
```

AST · строки 786–789

```
788 Записывает в SerialNumber значение FMath::Max(SerialNumber, InWriteContext.GetSystemSerial())
```

<a id="sym-1472879"></a>

## UE::MovieScene::FEntityAllocation::PostModifyStructure

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 792 · function

```
void UE::MovieScene::FEntityAllocation::PostModifyStructure(FEntityAllocationWriteContext InWriteContext)
```

AST · строки 792–799

```
794 Записывает в SerialNumber значение FMath::Max(SerialNumber, InWriteContext.GetSystemSerial())
795 Перебор — for (FComponentHeader& Header : GetComponentHeaders())
797   Вызывает Header.PostWriteComponents(InWriteContext)
```

<a id="sym-1472880"></a>

## UE::MovieScene::FEntityAllocation::GetNumComponentTypes

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 804 · function

```
int32 UE::MovieScene::FEntityAllocation::GetNumComponentTypes() const
```

Возвращает результат int32 с аргументами NumComponents. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 804–807

```
806 Возвращает int32(NumComponents)
```

<a id="sym-1472881"></a>

## UE::MovieScene::FEntityAllocation::Num

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 813 · function

```
int32 UE::MovieScene::FEntityAllocation::Num() const
```

Возвращает результат int32 с аргументами Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 813–816

```
815 Возвращает int32(Size)
```

<a id="sym-1472882"></a>

## UE::MovieScene::FEntityAllocation::GetMaxCapacity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 822 · function

```
int32 UE::MovieScene::FEntityAllocation::GetMaxCapacity() const
```

Возвращает результат int32 с аргументами MaxCapacity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 822–825

```
824 Возвращает int32(MaxCapacity)
```

<a id="sym-1472883"></a>

## UE::MovieScene::FEntityAllocation::GetCapacity

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 831 · function

```
int32 UE::MovieScene::FEntityAllocation::GetCapacity() const
```

Возвращает результат int32 с аргументами Capacity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 831–834

```
833 Возвращает int32(Capacity)
```

<a id="sym-1472884"></a>

## UE::MovieScene::FEntityAllocation::GetSlack

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 840 · function

```
int32 UE::MovieScene::FEntityAllocation::GetSlack() const
```

AST · строки 840–843

```
842 Возвращает int32(Capacity) - int32(Size)
```

<a id="sym-1472885"></a>

## UE::MovieScene::FEntityAllocation::GetCurrentLockMode

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 848 · function

```
EComponentHeaderLockMode UE::MovieScene::FEntityAllocation::GetCurrentLockMode() const
```

AST · строки 848–851

```
850 Возвращает LockMode
```

<a id="sym-1472886"></a>

## UE::MovieScene::FEntityAllocation::ReadComponentsErased

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 856 · prototype

```
TComponentLock<FReadErased> UE::MovieScene::FEntityAllocation::ReadComponentsErased(FComponentTypeID ComponentType) const
```

Комментарий исходника

```
Read type-erased component data for the specified component type
```

<a id="sym-1472887"></a>

## UE::MovieScene::FEntityAllocation::WriteComponentsErased

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 861 · prototype

```
TComponentLock<FWriteErased> UE::MovieScene::FEntityAllocation::WriteComponentsErased(FComponentTypeID ComponentType,FEntityAllocationWriteContext InWriteContext) const
```

Комментарий исходника

```
Write type-erased component data for the specified component type
```

<a id="sym-1472888"></a>

## UE::MovieScene::FEntityAllocation::TryReadComponentsErased

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 866 · prototype

```
TComponentLock<FReadErasedOptional> UE::MovieScene::FEntityAllocation::TryReadComponentsErased(FComponentTypeID ComponentType) const
```

Комментарий исходника

```
Attempt to read type-erased component data for the specified component type
```

<a id="sym-1472889"></a>

## UE::MovieScene::FEntityAllocation::TryWriteComponentsErased

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 871 · prototype

```
TComponentLock<FWriteErasedOptional> UE::MovieScene::FEntityAllocation::TryWriteComponentsErased(FComponentTypeID ComponentType,FEntityAllocationWriteContext InWriteContext) const
```

Комментарий исходника

```
Attempt to write type-erased component data for the specified component type
```

<a id="sym-1472890"></a>

## UE::MovieScene::FEntityAllocation::ReadComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 877 · function

```
TComponentLock<TRead<T>> UE::MovieScene::FEntityAllocation::ReadComponents(TComponentTypeID<T> ComponentType) const
```

AST · строки 877–881

```
879 Объявляет — const FComponentHeader& Header = GetComponentHeaderChecked(ComponentType);
880 Возвращает TComponentLock<TRead<T>>(&Header, LockMode)
```

<a id="sym-1472891"></a>

## UE::MovieScene::FEntityAllocation::TryReadComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 887 · function

```
TComponentLock<TReadOptional<T>> UE::MovieScene::FEntityAllocation::TryReadComponents(TComponentTypeID<T> ComponentType) const
```

AST · строки 887–894

```
889 Если (const FComponentHeader* Header = FindComponentHeader(ComponentType))
891   Возвращает TComponentLock<TReadOptional<T>>(Header, LockMode)
893 Возвращает TComponentLock<TReadOptional<T>>()
```

<a id="sym-1472892"></a>

## UE::MovieScene::FEntityAllocation::WriteComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 900 · function

```
TComponentLock<TWrite<T>> UE::MovieScene::FEntityAllocation::WriteComponents(TComponentTypeID<T> ComponentType,FEntityAllocationWriteContext InWriteContext) const
```

AST · строки 900–904

```
902 Объявляет — const FComponentHeader& Header = GetComponentHeaderChecked(ComponentType);
903 Возвращает TComponentLock<TWrite<T>>(&Header, LockMode, InWriteContext)
```

<a id="sym-1472893"></a>

## UE::MovieScene::FEntityAllocation::TryWriteComponents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 910 · function

```
TComponentLock<TWriteOptional<T>> UE::MovieScene::FEntityAllocation::TryWriteComponents(TComponentTypeID<T> ComponentType,FEntityAllocationWriteContext InWriteContext) const
```

AST · строки 910–917

```
912 Если (const FComponentHeader* Header = FindComponentHeader(ComponentType))
914   Возвращает TComponentLock<TWriteOptional<T>>(Header, LockMode, InWriteContext)
916 Возвращает TComponentLock<TWriteOptional<T>>()
```

<a id="sym-1472894"></a>

## UE::MovieScene::FEntityAllocationMutexGuard::FEntityAllocationMutexGuard

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 958 · prototype

```
UE::MovieScene::FEntityAllocationMutexGuard::FEntityAllocationMutexGuard(FEntityAllocation * InAllocation,EComponentHeaderLockMode InLockMode)
```

[Разбор связанной реализации](symbols-1473.md#sym-1472912)

<a id="sym-1472895"></a>

## UE::MovieScene::FEntityAllocationMutexGuard::~FEntityAllocationMutexGuard

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 959 · prototype

```
UE::MovieScene::FEntityAllocationMutexGuard::~FEntityAllocationMutexGuard()
```

[Разбор связанной реализации](symbols-1473.md#sym-1472913)

<a id="sym-1472896"></a>

## UE::MovieScene::FEntityAllocationMutexGuard::FEntityAllocationMutexGuard

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 961 · prototype

```
UE::MovieScene::FEntityAllocationMutexGuard::FEntityAllocationMutexGuard(const FEntityAllocationMutexGuard &)
```

Явное объявление · строки 961–961

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1472897"></a>

## UE::MovieScene::FEntityAllocationMutexGuard::operator =

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 962 · prototype

```
void UE::MovieScene::FEntityAllocationMutexGuard::operator =(const FEntityAllocationMutexGuard &)
```

Явное объявление · строки 962–962

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1472898"></a>

## UE::MovieScene::FEntityAllocationMutexGuard::FEntityAllocationMutexGuard

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 964 · prototype

```
UE::MovieScene::FEntityAllocationMutexGuard::FEntityAllocationMutexGuard(const FEntityAllocationMutexGuard &&)
```

Явное объявление · строки 964–964

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1472899"></a>

## UE::MovieScene::FEntityAllocationMutexGuard::operator =

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 965 · prototype

```
void UE::MovieScene::FEntityAllocationMutexGuard::operator =(const FEntityAllocationMutexGuard &&)
```

Явное объявление · строки 965–965

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1472900"></a>

## UE::MovieScene::FEntityAllocationProxy::GetAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 979 · prototype

```
const FEntityAllocation * UE::MovieScene::FEntityAllocationProxy::GetAllocation() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468297)

Комментарий исходника

```
Gets the entity allocation
```

<a id="sym-1472901"></a>

## UE::MovieScene::FEntityAllocationProxy::GetAllocation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 982 · prototype

```
FEntityAllocation * UE::MovieScene::FEntityAllocationProxy::GetAllocation()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468298)

Комментарий исходника

```
Gets the entity allocation
```

<a id="sym-1472902"></a>

## UE::MovieScene::FEntityAllocationProxy::GetAllocationType

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 985 · prototype

```
const FComponentMask & UE::MovieScene::FEntityAllocationProxy::GetAllocationType() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468299)

Комментарий исходника

```
Gets the entity allocation component mask
```

<a id="sym-1472903"></a>

## UE::MovieScene::FEntityAllocationProxy::MakeInstance

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 987 · function

```
FEntityAllocationProxy UE::MovieScene::FEntityAllocationProxy::MakeInstance(const FEntityManager * InManager,int32 InAllocationIndex)
```

Возвращает результат FEntityAllocationProxy с аргументами InManager, InAllocationIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 987–990

```
989 Возвращает FEntityAllocationProxy(InManager, InAllocationIndex)
```

<a id="sym-1472904"></a>

## UE::MovieScene::FEntityAllocationProxy::GetAllocationIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 993 · function

```
int32 UE::MovieScene::FEntityAllocationProxy::GetAllocationIndex() const
```

AST · строки 993–996

```
995 Возвращает AllocationIndex
```

<a id="sym-1472905"></a>

## UE::MovieScene::FEntityAllocationProxy::operator const FEntityAllocation*

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 999 · function

```
UE::MovieScene::FEntityAllocationProxy::operator const FEntityAllocation*() const
```

Возвращает результат GetAllocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 999–1002

```
1001 Возвращает GetAllocation()
```

<a id="sym-1472906"></a>

## UE::MovieScene::FEntityAllocationProxy::operator FEntityAllocation*

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 1005 · function

```
UE::MovieScene::FEntityAllocationProxy::operator FEntityAllocation*()
```

Возвращает результат GetAllocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1005–1008

```
1007 Возвращает GetAllocation()
```

<a id="sym-1472907"></a>

## UE::MovieScene::FEntityAllocationProxy::operator const FComponentMask&

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 1011 · function

```
UE::MovieScene::FEntityAllocationProxy::operator const FComponentMask&() const
```

Возвращает результат GetAllocationType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1011–1014

```
1013 Возвращает GetAllocationType()
```

<a id="sym-1472908"></a>

## UE::MovieScene::operator ==

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 1016 · function

```
bool UE::MovieScene::operator ==(const FEntityAllocationProxy & A,const FEntityAllocationProxy & B)
```

AST · строки 1016–1019

```
1018 Возвращает A.Manager == B.Manager && A.AllocationIndex == B.AllocationIndex
```

<a id="sym-1472909"></a>

## UE::MovieScene::GetTypeHash

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 1022 · function

```
uint32 UE::MovieScene::GetTypeHash(FEntityAllocationProxy Proxy)
```

AST · строки 1022–1025

```
1024 Возвращает Proxy.AllocationIndex
```

<a id="sym-1472910"></a>

## UE::MovieScene::FEntityAllocationProxy::FEntityAllocationProxy

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 1030 · function

```
UE::MovieScene::FEntityAllocationProxy::FEntityAllocationProxy(const FEntityManager * InManager,int32 InAllocationIndex)
```

AST · строки 1030–1032

```
1031 Инициализирует — : Manager(InManager), AllocationIndex(InAllocationIndex)
1032 Пустое тело функции.
```

<a id="sym-1472911"></a>

## UE::MovieScene::FEntityDataLocation::AsRange

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 1057 · function

```
FEntityRange UE::MovieScene::FEntityDataLocation::AsRange() const
```

AST · строки 1057–1060

```
1059 Возвращает FEntityRange{ Allocation, ComponentOffset, 1 }
```

<a id="sym-1472912"></a>

## UE::MovieScene::FEntityAllocationMutexGuard::FEntityAllocationMutexGuard

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 1069 · function

```
UE::MovieScene::FEntityAllocationMutexGuard::FEntityAllocationMutexGuard(FEntityAllocation * InAllocation,EComponentHeaderLockMode InLockMode)
```

AST · строки 1069–1082

```
1073 Если (InLockMode == EComponentHeaderLockMode::LockFree)
1075   Записывает в Allocation значение InAllocation
1076   Записывает в InAllocation->LockMode значение EComponentHeaderLockMode::LockFree
1078 Иначе
1080   Записывает в Allocation значение nullptr
```

<a id="sym-1472913"></a>

## UE::MovieScene::FEntityAllocationMutexGuard::~FEntityAllocationMutexGuard

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 1084 · function

```
UE::MovieScene::FEntityAllocationMutexGuard::~FEntityAllocationMutexGuard()
```

AST · строки 1084–1091

```
1087 Если (Allocation)
1089   Записывает в Allocation->LockMode значение EComponentHeaderLockMode::Mutex
```

<a id="sym-1472914"></a>

## UE::MovieScene::FScopedHeaderReadLock::FScopedHeaderReadLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 1093 · function

```
UE::MovieScene::FScopedHeaderReadLock::FScopedHeaderReadLock()
```

AST · строки 1093–1095

```
1094 Инициализирует — : Header(nullptr)
1095 Пустое тело функции.
```

<a id="sym-1472915"></a>

## UE::MovieScene::FScopedHeaderReadLock::FScopedHeaderReadLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 1096 · function

```
UE::MovieScene::FScopedHeaderReadLock::FScopedHeaderReadLock(const FComponentHeader * InHeader,EComponentHeaderLockMode InLockMode)
```

AST · строки 1096–1106

```
1097 Инициализирует — : Header(InHeader) , LockMode(InLockMode)
1100 Если (InLockMode == EComponentHeaderLockMode::Mutex)
1102   Вызывает InHeader->ReadWriteLock.ReadLock()
1105 Вызывает InHeader->ScheduledAccessCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1472916"></a>

## UE::MovieScene::FScopedHeaderReadLock::FScopedHeaderReadLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 1107 · function

```
UE::MovieScene::FScopedHeaderReadLock::FScopedHeaderReadLock(FScopedHeaderReadLock && RHS)
```

AST · строки 1107–1112

```
1108 Инициализирует — : Header(RHS.Header) , LockMode(RHS.LockMode)
1111 Записывает в RHS.Header значение nullptr
```

<a id="sym-1472917"></a>

## UE::MovieScene::FScopedHeaderReadLock::operator =

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 1113 · function

```
FScopedHeaderReadLock & UE::MovieScene::FScopedHeaderReadLock::operator =(FScopedHeaderReadLock && RHS)
```

Границы Ctags · строки 1113–1128

```
1115 Если (Header)
1117   Вызывает Header->ScheduledAccessCount.fetch_add(1, std::memory_order_relaxed)
1118   Если (LockMode == EComponentHeaderLockMode::Mutex)
1120     Вызывает Header->ReadWriteLock.ReadUnlock()
1124 Записывает в Header значение RHS.Header
1125 Записывает в LockMode значение RHS.LockMode
1126 Записывает в RHS.Header значение nullptr
1127 Возвращает *this
```

<a id="sym-1472918"></a>

## UE::MovieScene::FScopedHeaderReadLock::~FScopedHeaderReadLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 1130 · function

```
UE::MovieScene::FScopedHeaderReadLock::~FScopedHeaderReadLock()
```

AST · строки 1130–1140

```
1132 Если (Header)
1134   Вызывает Header->ScheduledAccessCount.fetch_sub(1, std::memory_order_relaxed)
1135   Если (LockMode == EComponentHeaderLockMode::Mutex)
1137     Вызывает Header->ReadWriteLock.ReadUnlock()
```

<a id="sym-1472919"></a>

## UE::MovieScene::FScopedHeaderWriteLock::FScopedHeaderWriteLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 1142 · function

```
UE::MovieScene::FScopedHeaderWriteLock::FScopedHeaderWriteLock()
```

AST · строки 1142–1146

```
1143 Инициализирует — : Header(nullptr) , WriteContext(FEntityAllocationWriteContext::NewAllocation()) , LockMode(EComponentHeaderLockMode::Mutex)
1146 Пустое тело функции.
```

<a id="sym-1472920"></a>

## UE::MovieScene::FScopedHeaderWriteLock::FScopedHeaderWriteLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 1148 · function

```
UE::MovieScene::FScopedHeaderWriteLock::FScopedHeaderWriteLock(const FComponentHeader * InHeader,EComponentHeaderLockMode InLockMode,FEntityAllocationWriteContext InWriteContext)
```

AST · строки 1148–1160

```
1149 Инициализирует — : Header(InHeader) , WriteContext(InWriteContext) , LockMode(InLockMode)
1153 Если (InLockMode == EComponentHeaderLockMode::Mutex)
1155   Вызывает InHeader->ReadWriteLock.WriteLock()
1158 Объявляет — const int32 PreviousAccessCount = InHeader->ScheduledAccessCount.fetch_add(1, std::memory_order_relaxed);
1159 Вызывает checkf(PreviousAccessCount == 0, TEXT("Component header is still in use when it is being opened for write!"))
```

<a id="sym-1472921"></a>

## UE::MovieScene::FScopedHeaderWriteLock::FScopedHeaderWriteLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 1162 · function

```
UE::MovieScene::FScopedHeaderWriteLock::FScopedHeaderWriteLock(FScopedHeaderWriteLock && RHS)
```

AST · строки 1162–1168

```
1163 Инициализирует — : Header(RHS.Header) , WriteContext(RHS.WriteContext) , LockMode(RHS.LockMode)
1167 Записывает в RHS.Header значение nullptr
```

<a id="sym-1472922"></a>

## UE::MovieScene::FScopedHeaderWriteLock::operator =

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 1169 · function

```
FScopedHeaderWriteLock & UE::MovieScene::FScopedHeaderWriteLock::operator =(FScopedHeaderWriteLock && RHS)
```

Границы Ctags · строки 1169–1188

```
1171 Если (Header)
1173   Вызывает Header->PostWriteComponents(WriteContext)
1174   Вызывает Header->ScheduledAccessCount.fetch_sub(1, std::memory_order_relaxed)
1176   Если (LockMode == EComponentHeaderLockMode::Mutex)
1178     Вызывает Header->ReadWriteLock.WriteUnlock()
1182 Записывает в Header значение RHS.Header
1183 Записывает в WriteContext значение RHS.WriteContext
1184 Записывает в LockMode значение RHS.LockMode
1186 Записывает в RHS.Header значение nullptr
1187 Возвращает *this
```

<a id="sym-1472923"></a>

## UE::MovieScene::FScopedHeaderWriteLock::~FScopedHeaderWriteLock

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEntitySystemTypes.h, строка 1189 · function

```
UE::MovieScene::FScopedHeaderWriteLock::~FScopedHeaderWriteLock()
```

AST · строки 1189–1201

```
1191 Если (Header)
1193   Вызывает Header->PostWriteComponents(WriteContext)
1194   Вызывает Header->ScheduledAccessCount.fetch_sub(1, std::memory_order_relaxed)
1196   Если (LockMode == EComponentHeaderLockMode::Mutex)
1198     Вызывает Header->ReadWriteLock.WriteUnlock()
```

<a id="sym-1472924"></a>

## UMovieSceneEvalTimeSystem::UMovieSceneEvalTimeSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEvalTimeSystem.h, строка 35 · prototype

```
UMovieSceneEvalTimeSystem::UMovieSceneEvalTimeSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468311)

<a id="sym-1472925"></a>

## UMovieSceneEvalTimeSystem::IsRelevantImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEvalTimeSystem.h, строка 37 · prototype

```
bool UMovieSceneEvalTimeSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468312)

<a id="sym-1472926"></a>

## UMovieSceneEvalTimeSystem::OnSchedulePersistentTasks

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEvalTimeSystem.h, строка 38 · prototype

```
void UMovieSceneEvalTimeSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468313)

<a id="sym-1472927"></a>

## UMovieSceneEvalTimeSystem::OnRun

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEvalTimeSystem.h, строка 39 · prototype

```
void UMovieSceneEvalTimeSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468314)

<a id="sym-1472928"></a>

## FMovieSceneEvaluationInstanceKey::FMovieSceneEvaluationInstanceKey

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEvaluationHookSystem.h, строка 59 · function

```
FMovieSceneEvaluationInstanceKey::FMovieSceneEvaluationInstanceKey()
```

AST · строки 59–60

```
60 Пустое тело функции.
```

<a id="sym-1472929"></a>

## FMovieSceneEvaluationInstanceKey::FMovieSceneEvaluationInstanceKey

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEvaluationHookSystem.h, строка 62 · function

```
FMovieSceneEvaluationInstanceKey::FMovieSceneEvaluationInstanceKey(UE::MovieScene::FInstanceHandle InInstanceHandle)
```

AST · строки 62–64

```
63 Инициализирует — : InstanceHandle(InInstanceHandle)
64 Пустое тело функции.
```

<a id="sym-1472930"></a>

## GetTypeHash

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEvaluationHookSystem.h, строка 66 · function

```
uint32 GetTypeHash(FMovieSceneEvaluationInstanceKey InKey)
```

Возвращает результат GetTypeHash с аргументами InKey.InstanceHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает GetTypeHash(InKey.InstanceHandle)
```

<a id="sym-1472931"></a>

## operator ==

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEvaluationHookSystem.h, строка 70 · function

```
bool operator ==(FMovieSceneEvaluationInstanceKey A,FMovieSceneEvaluationInstanceKey B)
```

Результат определяет оператор == для левого операнда A.InstanceHandle и правого операнда B.InstanceHandle.

AST · строки 70–73

```
72 Возвращает A.InstanceHandle == B.InstanceHandle
```

<a id="sym-1472932"></a>

## UMovieSceneEvaluationHookSystem::UMovieSceneEvaluationHookSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEvaluationHookSystem.h, строка 85 · prototype

```
UMovieSceneEvaluationHookSystem::UMovieSceneEvaluationHookSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468318)

<a id="sym-1472933"></a>

## UMovieSceneEvaluationHookSystem::AddEvent

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEvaluationHookSystem.h, строка 87 · prototype

```
void UMovieSceneEvaluationHookSystem::AddEvent(UE::MovieScene::FInstanceHandle RootInstance,const FMovieSceneEvaluationHookEvent & InEvent)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468319)

<a id="sym-1472934"></a>

## UMovieSceneEvaluationHookSystem::SortEvents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEvaluationHookSystem.h, строка 89 · prototype

```
void UMovieSceneEvaluationHookSystem::SortEvents()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468327)

<a id="sym-1472935"></a>

## UMovieSceneEvaluationHookSystem::HasEvents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEvaluationHookSystem.h, строка 93 · prototype

```
bool UMovieSceneEvaluationHookSystem::HasEvents() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468320)

<a id="sym-1472936"></a>

## UMovieSceneEvaluationHookSystem::TriggerAllEvents

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEvaluationHookSystem.h, строка 94 · prototype

```
void UMovieSceneEvaluationHookSystem::TriggerAllEvents()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468328)

<a id="sym-1472937"></a>

## UMovieSceneEvaluationHookSystem::OnSchedulePersistentTasks

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEvaluationHookSystem.h, строка 98 · prototype

```
void UMovieSceneEvaluationHookSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468322)

<a id="sym-1472938"></a>

## UMovieSceneEvaluationHookSystem::OnRun

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEvaluationHookSystem.h, строка 99 · prototype

```
void UMovieSceneEvaluationHookSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468323)

<a id="sym-1472939"></a>

## UMovieSceneEvaluationHookSystem::IsRelevantImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEvaluationHookSystem.h, строка 100 · prototype

```
bool UMovieSceneEvaluationHookSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468321)

<a id="sym-1472940"></a>

## UMovieSceneEvaluationHookSystem::UpdateHooks

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneEvaluationHookSystem.h, строка 102 · prototype

```
void UMovieSceneEvaluationHookSystem::UpdateHooks()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468324)

<a id="sym-1472941"></a>

## UE::MovieScene::IPropertyValueStorage::~IPropertyValueStorage

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueCache.h, строка 43 · prototype

```
UE::MovieScene::IPropertyValueStorage::~IPropertyValueStorage()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1472942"></a>

## UE::MovieScene::IPropertyValueStorage::Reset

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueCache.h, строка 46 · prototype

```
void UE::MovieScene::IPropertyValueStorage::Reset(TArrayView<const FInitialValueIndex> Indices)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1472943"></a>

## UE::MovieScene::FInitialValueCache::GetExtensionID

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueCache.h, строка 60 · prototype

```
TEntitySystemLinkerExtensionID<FInitialValueCache> UE::MovieScene::FInitialValueCache::GetExtensionID()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468329)

Комментарий исходника

```
Retrieve the extension ID for this structure when added to a UMovieSceneEntitySystemLinker
```

<a id="sym-1472944"></a>

## UE::MovieScene::FInitialValueCache::GetGlobalInitialValues

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueCache.h, строка 68 · prototype

```
TSharedPtr<FInitialValueCache> UE::MovieScene::FInitialValueCache::GetGlobalInitialValues()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468330)

Комментарий исходника

```
Retrieve a container used for sharing initial values between linkers.
@note: The instance is not referenced internally, so will be destroyed when all
externally owned shared pointers are destroyed.
```

<a id="sym-1472945"></a>

## UE::MovieScene::FInitialValueCache::Reset

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueCache.h, строка 78 · function

```
void UE::MovieScene::FInitialValueCache::Reset(FComponentTypeID InitialValueType,TArrayView<const FInitialValueIndex> InitialValueIndices)
```

AST · строки 78–84

```
80 Если (TUniquePtr<IPropertyValueStorage>* Storage = StorageByComponent.Find(InitialValueType))
82   Вызывает Storage->Get()->Reset(InitialValueIndices)
```

<a id="sym-1472946"></a>

## UE::MovieScene::FInitialValueCache::GetStorage

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueCache.h, строка 95 · function

```
TPropertyValueStorage<PropertyTraits> * UE::MovieScene::FInitialValueCache::GetStorage(FComponentTypeID InitialValueType)
```

AST · строки 95–105

```
97 Если (TPropertyValueStorage<PropertyTraits>* Storage = FindStorage<PropertyTraits>(InitialValueType))
99   Возвращает Storage
102 Объявляет — TPropertyValueStorage<PropertyTraits>* NewStorage = new TPropertyValueStorage<PropertyTraits>();
103 Вызывает StorageByComponent.Add(InitialValueType, TUniquePtr<IPropertyValueStorage>(NewStorage))
104 Возвращает NewStorage
```

<a id="sym-1472947"></a>

## UE::MovieScene::FInitialValueCache::GetStorage

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueCache.h, строка 114 · function

```
TPropertyValueStorage<PropertyTraits> * UE::MovieScene::FInitialValueCache::GetStorage(const TPropertyComponents<PropertyTraits> & PropertyComponents)
```

AST · строки 114–117

```
116 Возвращает GetStorage<PropertyTraits>(PropertyComponents.InitialValueType)
```

<a id="sym-1472948"></a>

## UE::MovieScene::FInitialValueCache::FindStorage

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueCache.h, строка 129 · function

```
TPropertyValueStorage<PropertyTraits> * UE::MovieScene::FInitialValueCache::FindStorage(FComponentTypeID InitialValueType)
```

AST · строки 129–139

```
131 Если (TUniquePtr<IPropertyValueStorage>* Existing = StorageByComponent.Find(InitialValueType))
134   Вызывает check(Existing->IsValid())
135   Возвращает static_cast<TPropertyValueStorage<PropertyTraits>*>(Existing->Get())
138 Возвращает nullptr
```

<a id="sym-1472949"></a>

## UE::MovieScene::FInitialValueCache::FindStorage

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueCache.h, строка 149 · function

```
TPropertyValueStorage<PropertyTraits> * UE::MovieScene::FInitialValueCache::FindStorage(const TPropertyComponents<PropertyTraits> & PropertyComponents)
```

AST · строки 149–152

```
151 Возвращает FindStorage<PropertyTraits>(PropertyComponents.InitialValue)
```

<a id="sym-1472950"></a>

## UE::MovieScene::TPropertyValueStorage::Reset

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueCache.h, строка 174 · function

```
void UE::MovieScene::TPropertyValueStorage::Reset(TArrayView<const FInitialValueIndex> Indices)
```

AST · строки 174–184

```
176 Перебор — for (FInitialValueIndex Index : Indices)
178   Если (PropertyValues.IsValidIndex(Index.Index))
180     Вызывает PropertyValues.RemoveAt(Index.Index)
183 Записывает в bLUTContainsInvalidEntries значение true
```

<a id="sym-1472951"></a>

## UE::MovieScene::TPropertyValueStorage::AddInitialValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueCache.h, строка 196 · function

```
FInitialValueIndex UE::MovieScene::TPropertyValueStorage::AddInitialValue(UObject * BoundObject,const StorageType & InValue,uint16 ResolvedPropertyOffset)
```

AST · строки 196–201

```
198 Объявляет — FKeyType Key{ FObjectKey(BoundObject), FPropertyKey(TInPlaceType<uint16>(), ResolvedPropertyOffset) };
200 Возвращает AddInitialValue(Key, InValue)
```

<a id="sym-1472952"></a>

## UE::MovieScene::TPropertyValueStorage::AddInitialValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueCache.h, строка 213 · function

```
FInitialValueIndex UE::MovieScene::TPropertyValueStorage::AddInitialValue(UObject * BoundObject,const StorageType & InValue,FCustomPropertyIndex AccessorIndex)
```

AST · строки 213–218

```
215 Объявляет — FKeyType Key{ FObjectKey(BoundObject), FPropertyKey(TInPlaceType<FCustomPropertyIndex>(), AccessorIndex) };
217 Возвращает AddInitialValue(Key, InValue)
```

<a id="sym-1472953"></a>

## UE::MovieScene::TPropertyValueStorage::AddInitialValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueCache.h, строка 230 · function

```
FInitialValueIndex UE::MovieScene::TPropertyValueStorage::AddInitialValue(UObject * BoundObject,const StorageType & InValue,FTrackInstancePropertyBindings * SlowBindings)
```

AST · строки 230–235

```
232 Объявляет — FKeyType Key{ FObjectKey(BoundObject), FPropertyKey(TInPlaceType<FName>(), SlowBindings->GetPropertyPath())};
234 Возвращает AddInitialValue(Key, InValue)
```

<a id="sym-1472954"></a>

## UE::MovieScene::TPropertyValueStorage::AddInitialValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueCache.h, строка 247 · function

```
FInitialValueIndex UE::MovieScene::TPropertyValueStorage::AddInitialValue(UObject * BoundObject,const StorageType & InValue,const FName & PropertyPath)
```

AST · строки 247–252

```
249 Объявляет — FKeyType Key{ FObjectKey(BoundObject), FPropertyKey(TInPlaceType<FName>(), PropertyPath)};
251 Возвращает AddInitialValue(Key, InValue)
```

<a id="sym-1472955"></a>

## UE::MovieScene::TPropertyValueStorage::FindPropertyIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueCache.h, строка 258 · function

```
TOptional<FInitialValueIndex> UE::MovieScene::TPropertyValueStorage::FindPropertyIndex(UObject * BoundObject,uint16 ResolvedPropertyOffset)
```

AST · строки 258–262

```
260 Вызывает CleanupStaleEntries()
261 Возвращает FindPropertyIndex(FKeyType{ FObjectKey(BoundObject), FPropertyKey(TInPlaceType<uint16>(), ResolvedPropertyOffset) })
```

<a id="sym-1472956"></a>

## UE::MovieScene::TPropertyValueStorage::FindPropertyIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueCache.h, строка 268 · function

```
TOptional<FInitialValueIndex> UE::MovieScene::TPropertyValueStorage::FindPropertyIndex(UObject * BoundObject,FCustomPropertyIndex AccessorIndex)
```

AST · строки 268–272

```
270 Вызывает CleanupStaleEntries()
271 Возвращает FindPropertyIndex(FKeyType{ FObjectKey(BoundObject), FPropertyKey(TInPlaceType<FCustomPropertyIndex>(), AccessorIndex) })
```

<a id="sym-1472957"></a>

## UE::MovieScene::TPropertyValueStorage::FindPropertyIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueCache.h, строка 279 · function

```
TOptional<FInitialValueIndex> UE::MovieScene::TPropertyValueStorage::FindPropertyIndex(UObject * BoundObject,const FName & PropertyPath)
```

AST · строки 279–283

```
281 Вызывает CleanupStaleEntries()
282 Возвращает FindPropertyIndex(FKeyType{ FObjectKey(BoundObject), FPropertyKey(TInPlaceType<FName>(), PropertyPath) })
```

<a id="sym-1472958"></a>

## UE::MovieScene::TPropertyValueStorage::FindCachedValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueCache.h, строка 289 · function

```
const StorageType * UE::MovieScene::TPropertyValueStorage::FindCachedValue(UObject * BoundObject,uint16 ResolvedPropertyOffset)
```

AST · строки 289–293

```
291 Объявляет — TOptional<FInitialValueIndex> Index = FindPropertyIndex(BoundObject, ResolvedPropertyOffset);
292 Возвращает Index.IsSet() ? &PropertyValues[Index.GetValue().Index] : nullptr
```

<a id="sym-1472959"></a>

## UE::MovieScene::TPropertyValueStorage::FindCachedValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueCache.h, строка 299 · function

```
const StorageType * UE::MovieScene::TPropertyValueStorage::FindCachedValue(UObject * BoundObject,FCustomPropertyIndex CustomIndex)
```

AST · строки 299–303

```
301 Объявляет — TOptional<FInitialValueIndex> Index = FindPropertyIndex(BoundObject, CustomIndex);
302 Возвращает Index.IsSet() ? &PropertyValues[Index.GetValue().Index] : nullptr
```

<a id="sym-1472960"></a>

## UE::MovieScene::TPropertyValueStorage::FindCachedValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueCache.h, строка 310 · function

```
const StorageType * UE::MovieScene::TPropertyValueStorage::FindCachedValue(UObject * BoundObject,const FName & PropertyPath)
```

AST · строки 310–314

```
312 Объявляет — TOptional<FInitialValueIndex> Index = FindPropertyIndex(BoundObject, PropertyPath);
313 Возвращает Index.IsSet() ? &PropertyValues[Index.GetValue().Index] : nullptr
```

<a id="sym-1472961"></a>

## UE::MovieScene::TPropertyValueStorage::GetCachedValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueCache.h, строка 320 · function

```
const StorageType & UE::MovieScene::TPropertyValueStorage::GetCachedValue(FInitialValueIndex Index)
```

Возвращает результат индексирования PropertyValues значением Index.Index. Проверка допустимости индекса внутри оператора [] зависит от типа PropertyValues.

Границы Ctags · строки 320–323

```
322 Возвращает PropertyValues[Index.Index]
```

<a id="sym-1472962"></a>

## UE::MovieScene::TPropertyValueStorage::GetTypeHash

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueCache.h, строка 334 · function

```
uint32 UE::MovieScene::TPropertyValueStorage::GetTypeHash(const FKeyType & InKey)
```

AST · строки 334–341

```
338 Объявляет — uint32 Hash = GetTypeHash(InKey.Object);
339 Записывает в Hash значение HashCombine(Hash, static_cast<uint32>(InKey.Property.GetIndex()))
340 Возвращает Hash
```

<a id="sym-1472963"></a>

## UE::MovieScene::TPropertyValueStorage::operator ==

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueCache.h, строка 342 · function

```
bool UE::MovieScene::TPropertyValueStorage::operator ==(const FKeyType & A,const FKeyType & B)
```

AST · строки 342–355

```
344 Если (A.Object != B.Object || A.Property.GetIndex() != B.Property.GetIndex())
346   Возвращает false
348 Выбор ветви — switch (A.Property.GetIndex())
350   Ветка 0
350     Возвращает A.Property.template Get<uint16>() == B.Property.template Get<uint16>()
351   Ветка 1
351     Возвращает A.Property.template Get<FCustomPropertyIndex>().Value == B.Property.template Get<FCustomPropertyIndex>().Value
352   Ветка 2
352     Возвращает A.Property.template Get<FName>() == B.Property.template Get<FName>()
354 Возвращает true
```

<a id="sym-1472964"></a>

## UE::MovieScene::TPropertyValueStorage::CleanupStaleEntries

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueCache.h, строка 358 · function

```
void UE::MovieScene::TPropertyValueStorage::CleanupStaleEntries()
```

AST · строки 358–373

```
360 Если (!bLUTContainsInvalidEntries)
362   Завершает вызов без значения
364 Цикл — for (auto It = KeyToPropertyIndex.CreateIterator(); It; ++It)
366   Если (!PropertyValues.IsValidIndex(It.Value()))
368     Вызывает It.RemoveCurrent()
371 Вызывает PropertyValues.Shrink()
372 Записывает в bLUTContainsInvalidEntries значение false
```

<a id="sym-1472965"></a>

## UE::MovieScene::TPropertyValueStorage::FindPropertyIndex

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueCache.h, строка 375 · function

```
TOptional<FInitialValueIndex> UE::MovieScene::TPropertyValueStorage::FindPropertyIndex(const FKeyType & InKey)
```

AST · строки 375–381

```
377 Вызывает CleanupStaleEntries()
379 Объявляет — const uint16* Index = KeyToPropertyIndex.Find(InKey);
380 Возвращает Index ? TOptional<FInitialValueIndex>(FInitialValueIndex{*Index}) : TOptional<FInitialValueIndex>()
```

<a id="sym-1472966"></a>

## UE::MovieScene::TPropertyValueStorage::AddInitialValue

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueCache.h, строка 383 · function

```
FInitialValueIndex UE::MovieScene::TPropertyValueStorage::AddInitialValue(const FKeyType & InKey,const StorageType & InValue)
```

AST · строки 383–394

```
385 Вызывает checkSlow(!KeyToPropertyIndex.Contains(InKey))
387 Объявляет — const int32 NewIndex = PropertyValues.Add(InValue);
388 Вызывает check(NewIndex < int32(uint16(0xFFFF)))
390 Объявляет — const uint16 NarrowIndex = static_cast<uint16>(NewIndex);
391 Вызывает KeyToPropertyIndex.Add(InKey, NarrowIndex)
393 Возвращает FInitialValueIndex{NarrowIndex}
```

<a id="sym-1472967"></a>

## UMovieSceneInitialValueSystem::UMovieSceneInitialValueSystem

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueSystem.h, строка 28 · prototype

```
UMovieSceneInitialValueSystem::UMovieSceneInitialValueSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468336)

<a id="sym-1472968"></a>

## UMovieSceneInitialValueSystem::RegisterProcessor

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueSystem.h, строка 30 · prototype

```
void UMovieSceneInitialValueSystem::RegisterProcessor(UE::MovieScene::FComponentTypeID InitialValueComponent,TSharedPtr<UE::MovieScene::IInitialValueProcessor> Processor,UE::MovieScene::FEntityComponentFilter && OptionalFilter=UE::MovieScene::FEntityComponentFilter ())
```

[Разбор связанной реализации](symbols-1469.md#sym-1468337)

<a id="sym-1472969"></a>

## UMovieSceneInitialValueSystem::OnRun

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueSystem.h, строка 37 · prototype

```
void UMovieSceneInitialValueSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468341)

<a id="sym-1472970"></a>

## UMovieSceneInitialValueSystem::IsRelevantImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueSystem.h, строка 38 · prototype

```
bool UMovieSceneInitialValueSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468338)

<a id="sym-1472971"></a>

## UMovieSceneInitialValueSystem::OnLink

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueSystem.h, строка 39 · prototype

```
void UMovieSceneInitialValueSystem::OnLink()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468339)

<a id="sym-1472972"></a>

## UMovieSceneInitialValueSystem::OnUnlink

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInitialValueSystem.h, строка 40 · prototype

```
void UMovieSceneInitialValueSystem::OnUnlink()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468340)

<a id="sym-1472973"></a>

## UE::MovieScene::FInstanceRegistry::FInstanceRegistry

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInstanceRegistry.h, строка 40 · prototype

```
UE::MovieScene::FInstanceRegistry::FInstanceRegistry(UMovieSceneEntitySystemLinker * InLinker)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468342)

<a id="sym-1472974"></a>

## UE::MovieScene::FInstanceRegistry::~FInstanceRegistry

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInstanceRegistry.h, строка 42 · prototype

```
UE::MovieScene::FInstanceRegistry::~FInstanceRegistry()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468343)

<a id="sym-1472975"></a>

## UE::MovieScene::FInstanceRegistry::FInstanceRegistry

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInstanceRegistry.h, строка 44 · prototype

```
UE::MovieScene::FInstanceRegistry::FInstanceRegistry(const FInstanceRegistry &)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1472976"></a>

## UE::MovieScene::FInstanceRegistry::operator =

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInstanceRegistry.h, строка 45 · prototype

```
void UE::MovieScene::FInstanceRegistry::operator =(const FInstanceRegistry &)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1472977"></a>

## UE::MovieScene::FInstanceRegistry::GetSparseInstances

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInstanceRegistry.h, строка 47 · function

```
const TSparseArray<FSequenceInstance> & UE::MovieScene::FInstanceRegistry::GetSparseInstances() const
```

Границы Ctags · строки 47–50

```
49 Возвращает Instances
```

<a id="sym-1472978"></a>

## UE::MovieScene::FInstanceRegistry::GetLinker

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInstanceRegistry.h, строка 52 · function

```
UMovieSceneEntitySystemLinker * UE::MovieScene::FInstanceRegistry::GetLinker() const
```

AST · строки 52–55

```
54 Возвращает Linker
```

<a id="sym-1472979"></a>

## UE::MovieScene::FInstanceRegistry::IsHandleValid

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInstanceRegistry.h, строка 57 · function

```
bool UE::MovieScene::FInstanceRegistry::IsHandleValid(FInstanceHandle InstanceHandle) const
```

AST · строки 57–60

```
59 Возвращает Instances.IsValidIndex(InstanceHandle.InstanceID) && Instances[InstanceHandle.InstanceID].GetSerialNumber() == InstanceHandle.InstanceSerial
```

<a id="sym-1472980"></a>

## UE::MovieScene::FInstanceRegistry::GetInstance

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInstanceRegistry.h, строка 62 · function

```
const FSequenceInstance & UE::MovieScene::FInstanceRegistry::GetInstance(FInstanceHandle InstanceHandle) const
```

Границы Ctags · строки 62–66

```
64 Вызывает checkfSlow(IsHandleValid(InstanceHandle), TEXT("Attempting to access an invalid instance handle."))
65 Возвращает Instances[InstanceHandle.InstanceID]
```

<a id="sym-1472981"></a>

## UE::MovieScene::FInstanceRegistry::MutateInstance

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInstanceRegistry.h, строка 68 · function

```
FSequenceInstance & UE::MovieScene::FInstanceRegistry::MutateInstance(FInstanceHandle InstanceHandle)
```

Границы Ctags · строки 68–72

```
70 Вызывает checkfSlow(IsHandleValid(InstanceHandle), TEXT("Attempting to access an invalid instance handle."))
71 Возвращает Instances[InstanceHandle.InstanceID]
```

<a id="sym-1472982"></a>

## UE::MovieScene::FInstanceRegistry::FindRelatedInstanceHandle

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInstanceRegistry.h, строка 83 · prototype

```
FInstanceHandle UE::MovieScene::FInstanceRegistry::FindRelatedInstanceHandle(FInstanceHandle InstanceHandle,FMovieSceneSequenceID SequenceID) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468344)

Комментарий исходника

```
Finds a (sub)sequence with the given ID somewhere in the hierarchy of the given reference instance

This method will look up the hierarchy root from the given instance handle, and then look for the appropriate sub-instance with the
given sequence ID.

@param InstanceHandle  The reference instance handle used to locate the relevant sequence hierarchy to explore. Does not have to be a root instance.
@param SequenceID      An absolute (accumulated) sequence ID to look for in the hierarchy.
```

<a id="sym-1472983"></a>

## UE::MovieScene::FInstanceRegistry::GetContext

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInstanceRegistry.h, строка 85 · function

```
const FMovieSceneContext & UE::MovieScene::FInstanceRegistry::GetContext(FInstanceHandle InstanceHandle) const
```

Границы Ctags · строки 85–88

```
87 Возвращает GetInstance(InstanceHandle).GetContext()
```

<a id="sym-1472984"></a>

## UE::MovieScene::FInstanceRegistry::AllocateRootInstance

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInstanceRegistry.h, строка 90 · prototype

```
FRootInstanceHandle UE::MovieScene::FInstanceRegistry::AllocateRootInstance(UMovieSceneSequence & InRootSequence,UObject * InPlaybackContext=nullptr,UMovieSceneCompiledDataManager * InCompiledDataManager=nullptr)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468345)

<a id="sym-1472985"></a>

## UE::MovieScene::FInstanceRegistry::AllocateSubInstance

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInstanceRegistry.h, строка 95 · prototype

```
FInstanceHandle UE::MovieScene::FInstanceRegistry::AllocateSubInstance(FMovieSceneSequenceID SequenceID,FRootInstanceHandle RootInstance,FInstanceHandle ParentInstanceHandle)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468346)

<a id="sym-1472986"></a>

## UE::MovieScene::FInstanceRegistry::DestroyInstance

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInstanceRegistry.h, строка 98 · prototype

```
void UE::MovieScene::FInstanceRegistry::DestroyInstance(FInstanceHandle InstanceHandle)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468347)

<a id="sym-1472987"></a>

## UE::MovieScene::FInstanceRegistry::CleanupLinkerEntities

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInstanceRegistry.h, строка 100 · prototype

```
void UE::MovieScene::FInstanceRegistry::CleanupLinkerEntities(const TSet<FMovieSceneEntityID> & LinkerEntities)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468350)

<a id="sym-1472988"></a>

## UE::MovieScene::FInstanceRegistry::InvalidateObjectBinding

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInstanceRegistry.h, строка 102 · function

```
void UE::MovieScene::FInstanceRegistry::InvalidateObjectBinding(const FGuid & ObjectBindingID,FInstanceHandle InstanceHandle)
```

AST · строки 102–105

```
104 Вызывает InvalidatedObjectBindings.Add(MakeTuple(ObjectBindingID, InstanceHandle))
```

<a id="sym-1472989"></a>

## UE::MovieScene::FInstanceRegistry::IsBindingInvalidated

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInstanceRegistry.h, строка 107 · function

```
bool UE::MovieScene::FInstanceRegistry::IsBindingInvalidated(const FGuid & ObjectBindingID,FInstanceHandle InstanceHandle) const
```

AST · строки 107–111

```
110 Возвращает InvalidatedObjectBindings.Contains(MakeTuple(ObjectBindingID, InstanceHandle)) || InvalidatedObjectBindings.Contains(MakeTuple(FGuid(), InstanceHandle))
```

<a id="sym-1472990"></a>

## UE::MovieScene::FInstanceRegistry::HasInvalidatedBindings

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInstanceRegistry.h, строка 113 · function

```
bool UE::MovieScene::FInstanceRegistry::HasInvalidatedBindings() const
```

AST · строки 113–116

```
115 Возвращает InvalidatedObjectBindings.Num() != 0
```

<a id="sym-1472991"></a>

## UE::MovieScene::FInstanceRegistry::PostInstantation

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInstanceRegistry.h, строка 118 · prototype

```
void UE::MovieScene::FInstanceRegistry::PostInstantation()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468348)

<a id="sym-1472992"></a>

## UE::MovieScene::FInstanceRegistry::TagGarbage

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInstanceRegistry.h, строка 120 · prototype

```
void UE::MovieScene::FInstanceRegistry::TagGarbage()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468349)

<a id="sym-1472993"></a>

## UE::MovieScene::FScopedVolatilityManagerSuppression::FScopedVolatilityManagerSuppression

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInstanceRegistry.h, строка 141 · prototype

```
UE_API UE::MovieScene::FScopedVolatilityManagerSuppression::FScopedVolatilityManagerSuppression(TSharedPtr<FSharedPlaybackState> PlaybackState)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468351)

<a id="sym-1472994"></a>

## UE::MovieScene::FScopedVolatilityManagerSuppression::~FScopedVolatilityManagerSuppression

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneInstanceRegistry.h, строка 142 · prototype

```
UE_API UE::MovieScene::FScopedVolatilityManagerSuppression::~FScopedVolatilityManagerSuppression()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468352)

<a id="sym-1472995"></a>

## UE::MovieScene::Private::ITypeErasedPropertyConstValueImpl::~ITypeErasedPropertyConstValueImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 32 · prototype

```
UE::MovieScene::Private::ITypeErasedPropertyConstValueImpl::~ITypeErasedPropertyConstValueImpl()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1472996"></a>

## UE::MovieScene::Private::ITypeErasedPropertyConstValueImpl::Get

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 34 · prototype

```
const void * UE::MovieScene::Private::ITypeErasedPropertyConstValueImpl::Get() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1472997"></a>

## UE::MovieScene::Private::ITypeErasedPropertyValueImpl::~ITypeErasedPropertyValueImpl

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 43 · prototype

```
UE::MovieScene::Private::ITypeErasedPropertyValueImpl::~ITypeErasedPropertyValueImpl()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1472998"></a>

## UE::MovieScene::Private::ITypeErasedPropertyValueImpl::Copy

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 45 · prototype

```
TInlineValue<ITypeErasedPropertyValueImpl> UE::MovieScene::Private::ITypeErasedPropertyValueImpl::Copy() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1472999"></a>

## UE::MovieScene::Private::FTypeErasedConstPropertyPtrBase::FTypeErasedConstPropertyPtrBase

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 54 · function

```
UE::MovieScene::Private::FTypeErasedConstPropertyPtrBase::FTypeErasedConstPropertyPtrBase(const void * In,int32 InSize)
```

AST · строки 54–58

```
55 Инициализирует — : Value(In)
57 Записывает в this->SizeofT значение InSize
```

<a id="sym-1473000"></a>

## UE::MovieScene::Private::FTypeErasedConstPropertyPtrBase::Get

Source/Runtime/MovieScene/Public/EntitySystem/MovieSceneIntermediatePropertyValue.h, строка 59 · function

```
const void * UE::MovieScene::Private::FTypeErasedConstPropertyPtrBase::Get() const
```

AST · строки 59–62

```
61 Возвращает Value
```

