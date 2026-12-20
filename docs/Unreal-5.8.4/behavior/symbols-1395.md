# Записи 1394001–1395000

[По модулям](README.md) · [Предыдущий том](symbols-1394.md) · [Следующий том](symbols-1396.md)

<a id="sym-1394001"></a>

## UE::Private::ShouldPreEvaluateChild

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 32 · function

```
bool UE::Private::ShouldPreEvaluateChild()
```

AST · строки 32–35

```
34 Возвращает !TransformableHandleUtils::SkipTicking()
```

<a id="sym-1394002"></a>

## UE::Private::ShouldPreEvaluateParent

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 37 · function

```
bool UE::Private::ShouldPreEvaluateParent()
```

Возвращает результат TransformableHandleUtils::SkipTicking без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает TransformableHandleUtils::SkipTicking()
```

<a id="sym-1394003"></a>

## UE::Private::PreEvaluateChild

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 42 · function

```
void UE::Private::PreEvaluateChild(const TObjectPtr<UTransformableHandle> & InHandle)
```

AST · строки 42–49

```
44 Если (ShouldPreEvaluateChild() && ::IsValid(InHandle))
46   Объявляет — constexpr bool bTickChild = false;
47   Вызывает InHandle->PreEvaluate(bTickChild)
```

<a id="sym-1394004"></a>

## UE::Private::PreEvaluateParent

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 51 · function

```
void UE::Private::PreEvaluateParent(const TObjectPtr<UTransformableHandle> & InHandle)
```

AST · строки 51–58

```
53 Если (ShouldPreEvaluateParent() && ::IsValid(InHandle))
55   Объявляет — constexpr bool bTickParent = false;
56   Вызывает InHandle->PreEvaluate(bTickParent)
```

<a id="sym-1394005"></a>

## UE::Private::GetHandleTarget

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 60 · function

```
UObject * UE::Private::GetHandleTarget(const TObjectPtr<UTransformableHandle> & InHandle)
```

AST · строки 60–63

```
62 Возвращает IsValid(InHandle) ? InHandle->GetTarget().Get() : nullptr
```

<a id="sym-1394006"></a>

## UE::Private::GetHandle

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 65 · function

```
UTransformableHandle * UE::Private::GetHandle(UObject * InObject,const FName & InSocketName)
```

AST · строки 65–75

```
68 Объявляет — const FTransformableRegistry& Registry = FTransformableRegistry::Get();
69 Если (const FTransformableRegistry::CreateHandleFuncT CreateFunction = Registry.GetCreateFunction(InObject->GetClass()))
71   Возвращает CreateFunction(InObject, InSocketName)
74 Возвращает nullptr
```

<a id="sym-1394007"></a>

## UE::Private::GetConstrainableHash

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 77 · function

```
uint32 UE::Private::GetConstrainableHash(const UObject * InObject)
```

AST · строки 77–87

```
80 Объявляет — const FTransformableRegistry& Registry = FTransformableRegistry::Get();
81 Если (const FTransformableRegistry::GetHashFuncT HashFunction = Registry.GetHashFunction(InObject->GetClass()))
83   Возвращает HashFunction(InObject, NAME_None)
86 Возвращает 0
```

<a id="sym-1394008"></a>

## UE::Private::GetConstraintLabel

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 89 · function

```
FString UE::Private::GetConstraintLabel(const UTickableConstraint * InConstraint)
```

AST · строки 89–96

```
91 Ветка препроцессора — #if WITH_EDITOR
92   Возвращает InConstraint->GetFullLabel()
93   Ветка препроцессора — #else
94     Возвращает InConstraint->GetName()
```

<a id="sym-1394009"></a>

## UTickableTransformConstraint::GetType

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 108 · function

```
int64 UTickableTransformConstraint::GetType() const
```

AST · строки 108–111

```
110 Возвращает static_cast<int64>(Type)
```

<a id="sym-1394010"></a>

## UTickableTransformConstraint::GetChannelsToKey

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 112 · function

```
EMovieSceneTransformChannel UTickableTransformConstraint::GetChannelsToKey() const
```

AST · строки 112–129

```
114 Объявляет — static const TMap< ETransformConstraintType, EMovieSceneTransformChannel > ConstraintToChannels({ {ETransformConstraintType::Translation, EMovieSceneTransformChannel::Translation}, {ETransformConstraintType::Rotation, EMovieSceneTransformChannel::Rotation}, {ETransformConstraintType::Scale, EMovieSceneTransformChannel::Scale}, {ETransformConstraintType::Parent, EMovieSceneTransformChannel::AllTransform}, {ETransformConstraintType::LookAt, EMovieSceneTransformChannel::Rotation} });
122 Объявляет — const ETransformConstraintType ConstType = static_cast<ETransformConstraintType>(GetType());
123 Если (const EMovieSceneTransformChannel* Channel = ConstraintToChannels.Find(ConstType))
125   Возвращает *Channel
128 Возвращает EMovieSceneTransformChannel::AllTransform
```

<a id="sym-1394011"></a>

## UTickableTransformConstraint::Duplicate

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 131 · function

```
UTickableConstraint * UTickableTransformConstraint::Duplicate(UObject * NewOuter) const
```

AST · строки 131–145

```
133 Объявляет — UTickableTransformConstraint* Dup = DuplicateObject<UTickableTransformConstraint>(this, NewOuter);
134 Если (ChildTRSHandle)
136   Объявляет — UTransformableHandle* HandleCopy = ChildTRSHandle->Duplicate(Dup);
137   Записывает в Dup->ChildTRSHandle значение HandleCopy
139 Если (ParentTRSHandle)
141   Объявляет — UTransformableHandle* HandleCopy = ParentTRSHandle->Duplicate(Dup);
142   Записывает в Dup->ParentTRSHandle значение HandleCopy
144 Возвращает Dup
```

<a id="sym-1394012"></a>

## UTickableTransformConstraint::GetLabel

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 149 · function

```
FString UTickableTransformConstraint::GetLabel() const
```

AST · строки 149–158

```
151 Если (::IsValid(ChildTRSHandle) && ::IsValid(ParentTRSHandle))
153   Возвращает FString::Printf(TEXT("%s|%s"), *ParentTRSHandle->GetLabel(), *ChildTRSHandle->GetLabel())
156 Объявляет — static const FString DummyLabel;
157 Возвращает DummyLabel
```

<a id="sym-1394013"></a>

## UTickableTransformConstraint::GetFullLabel

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 160 · function

```
FString UTickableTransformConstraint::GetFullLabel() const
```

AST · строки 160–169

```
162 Если (::IsValid(ChildTRSHandle) && ::IsValid(ParentTRSHandle))
164   Возвращает FString::Printf(TEXT("%s|%s"), *ParentTRSHandle->GetFullLabel(), *ChildTRSHandle->GetFullLabel())
167 Объявляет — static const FString DummyLabel;
168 Возвращает DummyLabel
```

<a id="sym-1394014"></a>

## UTickableTransformConstraint::GetTypeLabel

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 171 · function

```
FString UTickableTransformConstraint::GetTypeLabel() const
```

AST · строки 171–180

```
173 Объявляет — static const UEnum* TypeEnum = StaticEnum<ETransformConstraintType>();
174 Если (TypeEnum->IsValidEnumValue(GetType()))
176   Возвращает TypeEnum->GetNameStringByValue(GetType())
179 Возвращает Super::GetTypeLabel()
```

<a id="sym-1394015"></a>

## UTickableTransformConstraint::CanEditChange

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 182 · function

```
bool UTickableTransformConstraint::CanEditChange(const FProperty * InProperty) const
```

AST · строки 182–200

```
184 Если (InProperty)
186   Объявляет — const FName MemberPropertyName = InProperty->GetFName();
187   Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UTickableTranslationConstraint, OffsetTranslation) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UTickableRotationConstraint, OffsetRotation) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UTickableScaleConstraint, OffsetScale) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UTickableParentConstraint, OffsetTransform))
192     Если (GetOuter() == GetTransientPackage())
194       Возвращает bMaintainOffset && !bUseCurrentOffset
199 Возвращает Super::CanEditChange(InProperty)
```

<a id="sym-1394016"></a>

## UTickableTransformConstraint::PostEditChangeProperty

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 202 · function

```
void UTickableTransformConstraint::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 202–230

```
204 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
206 Если (HasAnyFlags(RF_ClassDefaultObject))
208   Завершает вызов без значения
211 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
212 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTickableTransformConstraint, bMaintainOffset))
214   Вызывает Evaluate()
215   Завершает вызов без значения
218 Если (const FProperty* MemberProperty = PropertyChangedEvent.MemberProperty)
220   Объявляет — const FName MemberPropertyName = MemberProperty->GetFName();
221   Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UTickableTranslationConstraint, OffsetTranslation) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UTickableRotationConstraint, OffsetRotation) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UTickableScaleConstraint, OffsetScale) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UTickableParentConstraint, OffsetTransform))
226     Вызывает OnConstraintChanged.Broadcast(this, PropertyChangedEvent)
227     Вызывает Evaluate()
```

<a id="sym-1394017"></a>

## UTickableTransformConstraint::PostEditUndo

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 232 · function

```
void UTickableTransformConstraint::PostEditUndo()
```

Передаёт управление Super::PostEditUndo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает Super::PostEditUndo()
```

<a id="sym-1394018"></a>

## UTickableTransformConstraint::GetOnConstraintChanged

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 237 · function

```
UTickableTransformConstraint::FOnConstraintChanged & UTickableTransformConstraint::GetOnConstraintChanged()
```

Границы Ctags · строки 237–240

```
239 Возвращает OnConstraintChanged
```

<a id="sym-1394019"></a>

## UTickableTransformConstraint::UnregisterDelegates

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 244 · function

```
void UTickableTransformConstraint::UnregisterDelegates() const
```

AST · строки 244–254

```
246 Если (ChildTRSHandle)
248   Вызывает ChildTRSHandle->HandleModified().RemoveAll(this)
250 Если (ParentTRSHandle)
252   Вызывает ParentTRSHandle->HandleModified().RemoveAll(this)
```

<a id="sym-1394020"></a>

## UTickableTransformConstraint::RegisterDelegates

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 256 · function

```
void UTickableTransformConstraint::RegisterDelegates()
```

AST · строки 256–268

```
258 Вызывает UnregisterDelegates()
260 Если (ChildTRSHandle)
262   Вызывает ChildTRSHandle->HandleModified().AddUObject(this, &UTickableTransformConstraint::OnHandleModified)
264 Если (ParentTRSHandle)
266   Вызывает ParentTRSHandle->HandleModified().AddUObject(this, &UTickableTransformConstraint::OnHandleModified)
```

<a id="sym-1394021"></a>

## UTickableTransformConstraint::Setup

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 270 · function

```
void UTickableTransformConstraint::Setup()
```

AST · строки 270–280

```
272 Если (!ParentTRSHandle || !ChildTRSHandle || !ParentTRSHandle->IsValid() || !ChildTRSHandle->IsValid())
275   Завершает вызов без значения
278 Вызывает ComputeOffset()
```

<a id="sym-1394022"></a>

## UTickableTransformConstraint::SetupDependencies

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 282 · function

```
void UTickableTransformConstraint::SetupDependencies(const UWorld * InWorld)
```

AST · строки 282–332

```
285 Если (ParentTRSHandle)
287   Объявляет — UTickableTransformConstraint* PTRS = ParentTRSHandle->GetTypedOuter<UTickableTransformConstraint>();
288   Если (PTRS != this)
290     Вызывает ParentTRSHandle->Rename(nullptr, this, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
293 Если (ChildTRSHandle)
295   Объявляет — UTickableTransformConstraint* CTRS = ChildTRSHandle->GetTypedOuter<UTickableTransformConstraint>();
296   Если (CTRS != this)
298     Вызывает ChildTRSHandle->Rename(nullptr, this, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
302 Если (!ensure(InWorld && InWorld->GetCurrentLevel()))
304   Завершает вызов без значения
307 Объявляет — FTickFunction* ParentTickFunction = GetParentHandleTickFunction();
308 Объявляет — FTickFunction* ChildTickFunction = GetChildHandleTickFunction();
310 Если (UE::Private::ShouldForceParentDependency() && ParentTickFunction && (ChildTickFunction != ParentTickFunction))
315   Объявляет — FConstraintTickFunction& ConstraintTick = GetTickFunction(InWorld);
316   Вызывает ConstraintTick.AddPrerequisite(ParentTRSHandle->GetPrerequisiteObject(), *ParentTickFunction)
320 Если (ChildTickFunction)
322   Объявляет — USkeletalMeshComponent* ChildOwner = Cast<USkeletalMeshComponent>(ChildTRSHandle->GetTarget().Get());
323   Если (ChildOwner == nullptr || UE::Private::ShouldForceChildDependency())
328     Объявляет — FConstraintTickFunction& ConstraintTick = GetTickFunction(InWorld);
329     Вызывает ChildTickFunction->AddPrerequisite(this, ConstraintTick)
```

<a id="sym-1394023"></a>

## UTickableTransformConstraint::EnsurePrimaryDependency

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 334 · function

```
void UTickableTransformConstraint::EnsurePrimaryDependency(const UWorld * InWorld)
```

AST · строки 334–371

```
336 Если (!ensure(InWorld && InWorld->GetCurrentLevel()))
338   Завершает вызов без значения
341 Объявляет — const FTickFunction* ParentTickFunction = GetParentHandleTickFunction();
342 Объявляет — const FTickFunction* ChildTickFunction = GetChildHandleTickFunction();
343 Если (ParentTickFunction && (ChildTickFunction != ParentTickFunction))
345   Объявляет — FConstraintTickFunction& ConstraintTick = GetTickFunction(InWorld);
346   Объявляет — const TArray<FTickPrerequisite>& ParentPrerequisites = ConstraintTick.GetPrerequisites();
347   Если (ParentPrerequisites.IsEmpty())
352     Объявляет — FTickPrerequisite PrimaryPrerex = ParentTRSHandle->GetPrimaryPrerequisite(UE::Private::ShouldForceParentDependency());
353     Если (FTickFunction* PotentialFunction = PrimaryPrerex.Get())
355       Объявляет — TSet<const FTickFunction*> VisitedFunctions;
356       Если (!FConstraintCycleChecker::HasPrerequisiteDependencyWith(&ConstraintTick, PotentialFunction, VisitedFunctions))
358         Если (FDependencyBuilder::LogDependencies())
360           Вызывает UE_LOGF(LogTemp, Warning, "EnsurePrimaryDependency: '%ls' must tick before '%ls'", *PotentialFunction->DiagnosticMessage(), *ConstraintTick.DiagnosticMessage() )
365         Объявляет — UObject* Target = PrimaryPrerex.PrerequisiteObject.Get();
366         Вызывает ConstraintTick.AddPrerequisite(Target, *PotentialFunction)
```

<a id="sym-1394024"></a>

## UTickableTransformConstraint::PostLoad

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 373 · function

```
void UTickableTransformConstraint::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 373–376

```
375 Вызывает Super::PostLoad()
```

<a id="sym-1394025"></a>

## UTickableTransformConstraint::PostDuplicate

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 378 · function

```
void UTickableTransformConstraint::PostDuplicate(bool bDuplicateForPIE)
```

Передаёт управление Super::PostDuplicate с аргументами bDuplicateForPIE. Сам вызов записан как отдельная инструкция.

AST · строки 378–382

```
380 Вызывает Super::PostDuplicate(bDuplicateForPIE)
```

<a id="sym-1394026"></a>

## UTickableTransformConstraint::GetTargetHash

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 384 · function

```
uint32 UTickableTransformConstraint::GetTargetHash() const
```

AST · строки 384–387

```
386 Возвращает (ChildTRSHandle && ChildTRSHandle->IsValid()) ? ChildTRSHandle->GetHash() : 0
```

<a id="sym-1394027"></a>

## UTickableTransformConstraint::ReferencesObject

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 389 · function

```
bool UTickableTransformConstraint::ReferencesObject(TWeakObjectPtr<UObject> InObject) const
```

AST · строки 389–404

```
391 Объявляет — const TWeakObjectPtr<UObject> ChildTarget = (ChildTRSHandle && ChildTRSHandle->IsValid())? ChildTRSHandle->GetTarget() : nullptr;
392 Если (ChildTarget == InObject)
394   Возвращает true
397 Объявляет — const TWeakObjectPtr<UObject> ParentTarget = (ParentTRSHandle && ParentTRSHandle->IsValid()) ? ParentTRSHandle->GetTarget() : nullptr;
398 Если (ParentTarget == InObject)
400   Возвращает true
403 Возвращает false
```

<a id="sym-1394028"></a>

## UTickableTransformConstraint::HasBoundObjects

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 406 · function

```
bool UTickableTransformConstraint::HasBoundObjects() const
```

AST · строки 406–417

```
408 Если (ChildTRSHandle && ChildTRSHandle->HasBoundObjects())
410   Возвращает true
412 Если (ParentTRSHandle && ParentTRSHandle->HasBoundObjects())
414   Возвращает true
416 Возвращает false
```

<a id="sym-1394029"></a>

## UTickableTransformConstraint::ResolveBoundObjects

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 419 · function

```
void UTickableTransformConstraint::ResolveBoundObjects(FMovieSceneSequenceID LocalSequenceID,TSharedRef<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,UObject * SubObject)
```

AST · строки 419–432

```
422 Объявляет — FConstraintDependencyScope Scope(this);
424 Если (ChildTRSHandle && ChildTRSHandle->HasBoundObjects())
426   Вызывает ChildTRSHandle->ResolveBoundObjects(LocalSequenceID, SharedPlaybackState, SubObject)
428 Если (ParentTRSHandle && ParentTRSHandle->HasBoundObjects())
430   Вызывает ParentTRSHandle->ResolveBoundObjects(LocalSequenceID, SharedPlaybackState, SubObject)
```

<a id="sym-1394030"></a>

## UTickableTransformConstraint::Evaluate

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 434 · function

```
void UTickableTransformConstraint::Evaluate(bool bTickHandlesAlso) const
```

AST · строки 434–454

```
436 Если (IsFullyActive())
438   Если (bTickHandlesAlso)
440     Если (TransformableHandleUtils::SkipTicking())
442       Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(ParentTRSHandle->GetTarget()))
444         Вызывает TransformableHandleUtils::MarkComponentForEvaluation(SkeletalMeshComponent)
447     Иначе
449       Вызывает ParentTRSHandle->TickTarget()
452   Вызывает Super::Evaluate()
```

<a id="sym-1394031"></a>

## UTickableTransformConstraint::SetActive

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 456 · function

```
void UTickableTransformConstraint::SetActive(const bool bIsActive)
```

Передаёт управление Super::SetActive с аргументами bIsActive. Сам вызов записан как отдельная инструкция.

AST · строки 456–459

```
458 Вызывает Super::SetActive(bIsActive)
```

<a id="sym-1394032"></a>

## UTickableTransformConstraint::SetChildGlobalTransform

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 461 · function

```
void UTickableTransformConstraint::SetChildGlobalTransform(const FTransform & InGlobal) const
```

AST · строки 461–467

```
463 Если (ChildTRSHandle && ChildTRSHandle->IsValid())
465   Вызывает ChildTRSHandle->SetGlobalTransform(InGlobal)
```

<a id="sym-1394033"></a>

## UTickableTransformConstraint::SetChildLocalTransform

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 469 · function

```
void UTickableTransformConstraint::SetChildLocalTransform(const FTransform & InLocal) const
```

AST · строки 469–475

```
471 Если (ChildTRSHandle && ChildTRSHandle->IsValid())
473   Вызывает ChildTRSHandle->SetLocalTransform(InLocal)
```

<a id="sym-1394034"></a>

## UTickableTransformConstraint::GetChildGlobalTransform

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 477 · function

```
FTransform UTickableTransformConstraint::GetChildGlobalTransform() const
```

AST · строки 477–480

```
479 Возвращает (ChildTRSHandle && ChildTRSHandle->IsValid()) ? ChildTRSHandle->GetGlobalTransform() : FTransform::Identity
```

<a id="sym-1394035"></a>

## UTickableTransformConstraint::GetChildLocalTransform

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 482 · function

```
FTransform UTickableTransformConstraint::GetChildLocalTransform() const
```

AST · строки 482–485

```
484 Возвращает (ChildTRSHandle && ChildTRSHandle->IsValid()) ? ChildTRSHandle->GetLocalTransform() : FTransform::Identity
```

<a id="sym-1394036"></a>

## UTickableTransformConstraint::GetParentGlobalTransform

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 487 · function

```
FTransform UTickableTransformConstraint::GetParentGlobalTransform() const
```

AST · строки 487–490

```
489 Возвращает (ParentTRSHandle && ParentTRSHandle->IsValid()) ? ParentTRSHandle->GetGlobalTransform() : FTransform::Identity
```

<a id="sym-1394037"></a>

## UTickableTransformConstraint::GetParentLocalTransform

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 492 · function

```
FTransform UTickableTransformConstraint::GetParentLocalTransform() const
```

AST · строки 492–495

```
494 Возвращает (ParentTRSHandle && ParentTRSHandle->IsValid()) ? ParentTRSHandle->GetLocalTransform() : FTransform::Identity
```

<a id="sym-1394038"></a>

## UTickableTransformConstraint::OnHandleModified

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 497 · function

```
void UTickableTransformConstraint::OnHandleModified(UTransformableHandle * InHandle,EHandleEvent InNotification)
```

AST · строки 497–558

```
499 Если (!InHandle)
501   Завершает вызов без значения
504 Объявляет — const UObject* Target = InHandle->GetTarget().Get();
505 Объявляет — UWorld* World = Target != nullptr ? Target->GetWorld() : nullptr;
506 Если (!World)
508   Завершает вызов без значения
511 Объявляет — const bool bIsThisChildHandle = InHandle == ChildTRSHandle;
512 Объявляет — const bool bIsThisParentHandle = InHandle == ParentTRSHandle;
515 Если (!bIsThisChildHandle && !bIsThisParentHandle)
517   Завершает вызов без значения
521 Если (InNotification == EHandleEvent::ComponentUpdated)
523   Вызывает SetupDependencies(World)
524   Вызывает FDependencyBuilder::BuildDependencies(World, this)
525   Завершает вызов без значения
528 Объявляет — auto MarkForEvaluation = [this, World]() { const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World); Controller.MarkConstraintForEvaluation(this); };
534 Если (bIsThisChildHandle)
536   Если (InNotification == EHandleEvent::UpperDependencyUpdated)
538     Объявляет — const UObject* ParentTarget = UE::Private::GetHandleTarget(ParentTRSHandle);
539     Если (ParentTarget && ParentTarget != Target)
541       Возвращает MarkForEvaluation()
545   Если (InNotification == EHandleEvent::GlobalTransformUpdated)
547     Возвращает MarkForEvaluation()
551 Если (bIsThisParentHandle)
553   Если (InNotification == EHandleEvent::GlobalTransformUpdated || InNotification == EHandleEvent::UpperDependencyUpdated)
555     Возвращает MarkForEvaluation()
```

<a id="sym-1394039"></a>

## UTickableTransformConstraint::OnHandleModified::__anone5d8aff20102

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 529 · function

```
UTickableTransformConstraint::OnHandleModified::__anone5d8aff20102()
```

Лямбда AST · строки 529–532

```
528 Захват лямбды — [this, World]
530 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World);
531 Вызывает Controller.MarkConstraintForEvaluation(this)
```

<a id="sym-1394040"></a>

## UTickableTransformConstraint::IsValid

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 560 · function

```
bool UTickableTransformConstraint::IsValid(const bool bDeepCheck) const
```

AST · строки 560–567

```
562 Объявляет — const bool bAreHandlesValid = ::IsValid(ChildTRSHandle) && ChildTRSHandle->IsValid(bDeepCheck) && ::IsValid(ParentTRSHandle) && ParentTRSHandle->IsValid(bDeepCheck);
566 Возвращает bDeepCheck ? bAreHandlesValid && bValid : bAreHandlesValid
```

<a id="sym-1394041"></a>

## UTickableTransformConstraint::IsFullyActive

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 569 · function

```
bool UTickableTransformConstraint::IsFullyActive() const
```

AST · строки 569–572

```
571 Возвращает (Active && IsValid())
```

<a id="sym-1394042"></a>

## UTickableTransformConstraint::NeedsCompensation

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 574 · function

```
bool UTickableTransformConstraint::NeedsCompensation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 574–578

```
577 Возвращает true
```

<a id="sym-1394043"></a>

## UTickableTransformConstraint::GetChildHandleTickFunction

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 580 · function

```
FTickFunction * UTickableTransformConstraint::GetChildHandleTickFunction() const
```

Возвращает результат GetHandleTickFunction с аргументами ChildTRSHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 580–583

```
582 Возвращает GetHandleTickFunction(ChildTRSHandle)
```

<a id="sym-1394044"></a>

## UTickableTransformConstraint::GetParentHandleTickFunction

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 585 · function

```
FTickFunction * UTickableTransformConstraint::GetParentHandleTickFunction() const
```

Возвращает результат GetHandleTickFunction с аргументами ParentTRSHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 585–588

```
587 Возвращает GetHandleTickFunction(ParentTRSHandle)
```

<a id="sym-1394045"></a>

## UTickableTransformConstraint::GetHandleTickFunction

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 590 · function

```
FTickFunction * UTickableTransformConstraint::GetHandleTickFunction(const TObjectPtr<UTransformableHandle> & InHandle) const
```

AST · строки 590–598

```
592 Если (!::IsValid(InHandle) || !InHandle->IsValid())
594   Возвращает nullptr
597 Возвращает InHandle->GetTickFunction()
```

<a id="sym-1394046"></a>

## UTickableTransformConstraint::PreEvaluate

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 600 · function

```
void UTickableTransformConstraint::PreEvaluate() const
```

AST · строки 600–604

```
602 Вызывает UE::Private::PreEvaluateParent(ParentTRSHandle)
603 Вызывает UE::Private::PreEvaluateChild(ChildTRSHandle)
```

<a id="sym-1394047"></a>

## UTickableTransformConstraint::PostEvaluate

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 606 · function

```
void UTickableTransformConstraint::PostEvaluate() const
```

AST · строки 606–617

```
608 Если (TransformableHandleUtils::SkipTicking())
610   Завершает вызов без значения
613 Если (ChildTRSHandle)
615   Вызывает ChildTRSHandle->TickTarget()
```

<a id="sym-1394048"></a>

## UTickableTransformConstraint::InitConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 619 · function

```
void UTickableTransformConstraint::InitConstraint(UWorld * InWorld)
```

AST · строки 619–647

```
621 Объявляет — ULevel* Level = InWorld ? InWorld->GetCurrentLevel() : nullptr;
622 Если (!ensure(Level))
624   Завершает вызов без значения
628 Объявляет — FConstraintTickFunction& ConstraintTick = GetTickFunction(InWorld);
630 Если (ConstraintTick.ConstraintFunctions.IsEmpty())
632   Вызывает ConstraintTick.RegisterFunction(GetFunction())
633   Вызывает ConstraintTick.SetTickFunctionEnable(true)
636 Если (!ConstraintTick.IsTickFunctionRegistered())
638   Вызывает ConstraintTick.RegisterTickFunction(Level)
641 Записывает в ConstraintTick.Constraint значение this
643 Вызывает SetupDependencies(InWorld)
644 Вызывает RegisterDelegates()
646 Записывает в bValid значение true
```

<a id="sym-1394049"></a>

## UTickableTransformConstraint::TeardownConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 649 · function

```
void UTickableTransformConstraint::TeardownConstraint(UWorld * InWorld)
```

AST · строки 649–729

```
651 Если (!ensure(InWorld))
653   Завершает вызов без значения
656 Объявляет — const ULevel* Level = InWorld ? InWorld->GetCurrentLevel() : nullptr;
659 Объявляет — TUniquePtr<FConstraintTickFunction>* Found = Level ? ConstraintTicks.Find(Level) : nullptr;
660 Если (Found && Found->IsValid())
662   Объявляет — TUniquePtr<FConstraintTickFunction>& ConstraintTick = *Found;
664   Вызывает ConstraintTick->UnRegisterTickFunction()
665   Вызывает ConstraintTick->SetTickFunctionEnable(false)
671   Вызывает ConstraintTick->ConstraintFunctions.Reset()
672   Вызывает ConstraintTick->GetPrerequisites().Reset()
674   Если (FTickFunction* ChildTickFunction = GetChildHandleTickFunction())
676     Вызывает ChildTickFunction->RemovePrerequisite(this, *ConstraintTick)
678   Иначе
682     Объявляет — FConstraintTickFunction* ConstraintTickPtr = ConstraintTick.Get();
684     Объявляет — static constexpr bool bEvenIfPendingKill = true;
685     Перебор — for (const TObjectPtr<AActor>& Actor: Level->Actors)
687       Если (Actor)
689         Перебор — for (UActorComponent* Component: Actor->GetComponents())
691           Если (Component)
693             Объявляет — TArray<FTickPrerequisite>& Prerequisites = Component->PrimaryComponentTick.GetPrerequisites();
694             Цикл — for (int32 PrereqIndex = 0; PrereqIndex < Prerequisites.Num(); PrereqIndex++)
696               Объявляет — FTickPrerequisite& Prerequisite = Prerequisites[PrereqIndex];
697               Объявляет — UObject* PrereqObject = Prerequisite.PrerequisiteObject.Get(bEvenIfPendingKill);
698               Если (PrereqObject == this && Prerequisite.Get() == ConstraintTickPtr)
700                 Вызывает Prerequisites.RemoveAtSwap(PrereqIndex--)
709   Объявляет — auto HasRegisteredTickFunction = [&ConstraintTicksRef = ConstraintTicks]() { for (const auto& [WeakLevel, UniqueFunction] : ConstraintTicksRef) { if (UniqueFunction.IsValid() && UniqueFunction->IsTickFunctionRegistered()) { return true; } } return false; };
721   Если (!HasRegisteredTickFunction())
723     Записывает в Active значение false
728 Вызывает UnregisterDelegates()
```

<a id="sym-1394050"></a>

## UTickableTransformConstraint::TeardownConstraint::__anone5d8aff20202

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 710 · function

```
UTickableTransformConstraint::TeardownConstraint::__anone5d8aff20202()
```

Лямбда AST · строки 710–719

```
709 Захват лямбды — [&ConstraintTicksRef = ConstraintTicks]
711 Перебор — for (const auto& [WeakLevel, UniqueFunction] : ConstraintTicksRef)
713   Если (UniqueFunction.IsValid() && UniqueFunction->IsTickFunctionRegistered())
715     Возвращает true
718 Возвращает false
```

<a id="sym-1394051"></a>

## UTickableTransformConstraint::AddedToWorld

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 731 · function

```
void UTickableTransformConstraint::AddedToWorld(UWorld * InWorld)
```

AST · строки 731–738

```
733 Если (InWorld)
736   Вызывает FDependencyBuilder::BuildDependencies(InWorld, this)
```

<a id="sym-1394052"></a>

## UTickableTranslationConstraint::UTickableTranslationConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 744 · function

```
UTickableTranslationConstraint::UTickableTranslationConstraint()
```

Выполняет присваивание Type из ETransformConstraintType::Translation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 744–747

```
746 Записывает в Type значение ETransformConstraintType::Translation
```

<a id="sym-1394053"></a>

## UTickableTranslationConstraint::PostEditChangeProperty

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 751 · function

```
void UTickableTranslationConstraint::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 751–775

```
753 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
755 Если (HasAnyFlags(RF_ClassDefaultObject))
757   Завершает вызов без значения
760 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
761 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTickableTransformConstraint, bDynamicOffset))
763   Если (bDynamicOffset)
765     Записывает в Cache.CachedInputHash значение CalculateInputHash()
767     Объявляет — const FTransform ChildGlobalTransform = GetChildGlobalTransform();
768     Объявляет — const FTransform ParentWorldTransform = GetParentGlobalTransform();
769     Записывает в OffsetTranslation значение ChildGlobalTransform.GetLocation() - ParentWorldTransform.GetLocation()
771     Вызывает Evaluate()
773   Завершает вызов без значения
```

<a id="sym-1394054"></a>

## UTickableTranslationConstraint::ComputeOffset

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 779 · function

```
void UTickableTranslationConstraint::ComputeOffset()
```

AST · строки 779–789

```
781 Объявляет — const FTransform InitParentTransform = GetParentGlobalTransform();
782 Объявляет — const FTransform InitChildTransform = GetChildGlobalTransform();
784 Записывает в OffsetTranslation значение FVector::ZeroVector
785 Если (bMaintainOffset || bDynamicOffset)
787   Записывает в OffsetTranslation значение InitChildTransform.GetLocation() - InitParentTransform.GetLocation()
```

<a id="sym-1394055"></a>

## UTickableTranslationConstraint::GetFunction

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 791 · function

```
FConstraintTickFunction::ConstraintFunction UTickableTranslationConstraint::GetFunction() const
```

AST · строки 791–826

```
793 Возвращает [this]() { if (!IsFullyActive()) { return; } const float ClampedWeight = FMath::Clamp<float>(Weight, 0.f, 1.f); if (ClampedWeight < KINDA_SMALL_NUMBER) { return; } PreEvaluate(); const FVector ParentTranslation = GetParentGlobalTransform().GetLocation(); FTransform Transform = GetChildGlobalTransform(); const FVector ChildTranslation = Transform.GetLocation(); FVector NewTranslation = (!bMaintainOffset) ? ParentTranslation : ParentTranslation + OffsetTranslation; if (ClampedWeight < 1.0f - KINDA_SMALL_NUMBER) { NewTranslation = FMath::Lerp<FVector>(ChildTranslation, NewTranslation, ClampedWeight); } AxisFilter.FilterVector(NewTranslation, ChildTranslation); Transform.SetLocation(NewTranslation); SetChildGlobalTransform(Transform); PostEvaluate(); }
```

<a id="sym-1394056"></a>

## UTickableTranslationConstraint::GetFunction::__anone5d8aff20302

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 794 · function

```
UTickableTranslationConstraint::GetFunction::__anone5d8aff20302()
```

Лямбда AST · строки 794–825

```
793 Захват лямбды — [this]
795 Если (!IsFullyActive())
797   Завершает вызов без значения
800 Объявляет — const float ClampedWeight = FMath::Clamp<float>(Weight, 0.f, 1.f);
801 Если (ClampedWeight < KINDA_SMALL_NUMBER)
803   Завершает вызов без значения
806 Вызывает PreEvaluate()
808 Объявляет — const FVector ParentTranslation = GetParentGlobalTransform().GetLocation();
809 Объявляет — FTransform Transform = GetChildGlobalTransform();
810 Объявляет — const FVector ChildTranslation = Transform.GetLocation();
812 Объявляет — FVector NewTranslation = (!bMaintainOffset) ? ParentTranslation : ParentTranslation + OffsetTranslation;
813 Если (ClampedWeight < 1.0f - KINDA_SMALL_NUMBER)
815   Записывает в NewTranslation значение FMath::Lerp<FVector>(ChildTranslation, NewTranslation, ClampedWeight)
818 Вызывает AxisFilter.FilterVector(NewTranslation, ChildTranslation)
820 Вызывает Transform.SetLocation(NewTranslation)
822 Вызывает SetChildGlobalTransform(Transform)
824 Вызывает PostEvaluate()
```

<a id="sym-1394057"></a>

## UTickableTranslationConstraint::OnHandleModified

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 828 · function

```
void UTickableTranslationConstraint::OnHandleModified(UTransformableHandle * InHandle,EHandleEvent InEvent)
```

AST · строки 828–868

```
830 Вызывает Super::OnHandleModified(InHandle, InEvent)
832 Если (!IsFullyActive() || !bDynamicOffset)
834   Завершает вызов без значения
837 Если (!InHandle || InHandle != ChildTRSHandle)
839   Завершает вызов без значения
842 Объявляет — const bool bUpdateFromGlobal = (InEvent == EHandleEvent::GlobalTransformUpdated);
843 Объявляет — const bool bUpdateTransform = InEvent == EHandleEvent::LocalTransformUpdated || bUpdateFromGlobal;
844 Если (!bUpdateTransform)
846   Завершает вызов без значения
849 Объявляет — const uint32 InputHash = CalculateInputHash();
852 Если (InputHash != Cache.CachedInputHash)
854   Записывает в Cache.CachedInputHash значение InputHash
856   Если (bUpdateFromGlobal)
858     Объявляет — const FTransform ParentWorldTransform = GetParentGlobalTransform();
859     Объявляет — const FTransform ChildGlobalTransform = GetChildGlobalTransform();
860     Записывает в OffsetTranslation значение ChildGlobalTransform.GetLocation() - ParentWorldTransform.GetLocation()
862   Иначе
864     Объявляет — const FTransform ChildLocalTransform = GetChildLocalTransform();
865     Записывает в OffsetTranslation значение ChildLocalTransform.GetTranslation()
```

<a id="sym-1394058"></a>

## UTickableTranslationConstraint::CalculateInputHash

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 870 · function

```
uint32 UTickableTranslationConstraint::CalculateInputHash() const
```

AST · строки 870–883

```
872 Объявляет — uint32 Hash = 0;
875 Объявляет — const FTransform ChildLocalTransform = GetChildLocalTransform();
876 Записывает в Hash значение HashCombine(Hash, GetTypeHash(ChildLocalTransform.GetTranslation() ))
879 Объявляет — const FTransform ChildGlobalTransform = GetChildGlobalTransform();
880 Записывает в Hash значение HashCombine(Hash, GetTypeHash(ChildGlobalTransform.GetTranslation() ))
882 Возвращает Hash
```

<a id="sym-1394059"></a>

## UTickableRotationConstraint::UTickableRotationConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 889 · function

```
UTickableRotationConstraint::UTickableRotationConstraint()
```

Выполняет присваивание Type из ETransformConstraintType::Rotation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 889–892

```
891 Записывает в Type значение ETransformConstraintType::Rotation
```

<a id="sym-1394060"></a>

## UTickableRotationConstraint::PostEditChangeProperty

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 896 · function

```
void UTickableRotationConstraint::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 896–920

```
898 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
900 Если (HasAnyFlags(RF_ClassDefaultObject))
902   Завершает вызов без значения
905 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
906 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTickableTransformConstraint, bDynamicOffset))
908   Если (bDynamicOffset)
910     Записывает в Cache.CachedInputHash значение CalculateInputHash()
912     Объявляет — const FTransform ChildGlobalTransform = GetChildGlobalTransform();
913     Объявляет — const FTransform ParentWorldTransform = GetParentGlobalTransform();
914     Записывает в OffsetRotation значение ParentWorldTransform.GetRotation().Inverse() * ChildGlobalTransform.GetRotation()
916     Вызывает Evaluate()
918   Завершает вызов без значения
```

<a id="sym-1394061"></a>

## UTickableRotationConstraint::ComputeOffset

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 924 · function

```
void UTickableRotationConstraint::ComputeOffset()
```

AST · строки 924–935

```
926 Объявляет — const FTransform InitParentTransform = GetParentGlobalTransform();
927 Объявляет — const FTransform InitChildTransform = GetChildGlobalTransform();
929 Записывает в OffsetRotation значение FQuat::Identity
930 Если (bMaintainOffset || bDynamicOffset)
932   Записывает в OffsetRotation значение InitParentTransform.GetRotation().Inverse() * InitChildTransform.GetRotation()
933   Вызывает OffsetRotation.Normalize()
```

<a id="sym-1394062"></a>

## UTickableRotationConstraint::GetFunction

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 937 · function

```
FConstraintTickFunction::ConstraintFunction UTickableRotationConstraint::GetFunction() const
```

AST · строки 937–973

```
939 Возвращает [this]() { if (!IsFullyActive()) { return; } const float ClampedWeight = FMath::Clamp<float>(Weight, 0.f, 1.f); if (ClampedWeight < KINDA_SMALL_NUMBER) { return; } PreEvaluate(); const FQuat ParentRotation = GetParentGlobalTransform().GetRotation(); FTransform Transform = GetChildGlobalTransform(); const FQuat ChildRotation = Transform.GetRotation(); FQuat NewRotation = (!bMaintainOffset) ? ParentRotation : ParentRotation * OffsetRotation; if (ClampedWeight < 1.0f - KINDA_SMALL_NUMBER) { NewRotation = FQuat::Slerp(ChildRotation, NewRotation, ClampedWeight); } AxisFilter.FilterQuat(NewRotation, ChildRotation); Transform.SetRotation(NewRotation); SetChildGlobalTransform(Transform); PostEvaluate(); }
```

<a id="sym-1394063"></a>

## UTickableRotationConstraint::GetFunction::__anone5d8aff20402

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 940 · function

```
UTickableRotationConstraint::GetFunction::__anone5d8aff20402()
```

Лямбда AST · строки 940–972

```
939 Захват лямбды — [this]
941 Если (!IsFullyActive())
943   Завершает вызов без значения
946 Объявляет — const float ClampedWeight = FMath::Clamp<float>(Weight, 0.f, 1.f);
947 Если (ClampedWeight < KINDA_SMALL_NUMBER)
949   Завершает вызов без значения
952 Вызывает PreEvaluate()
954 Объявляет — const FQuat ParentRotation = GetParentGlobalTransform().GetRotation();
955 Объявляет — FTransform Transform = GetChildGlobalTransform();
956 Объявляет — const FQuat ChildRotation = Transform.GetRotation();
958 Объявляет — FQuat NewRotation = (!bMaintainOffset) ? ParentRotation : ParentRotation * OffsetRotation;
959 Если (ClampedWeight < 1.0f - KINDA_SMALL_NUMBER)
961   Записывает в NewRotation значение FQuat::Slerp(ChildRotation, NewRotation, ClampedWeight)
964 Вызывает AxisFilter.FilterQuat(NewRotation, ChildRotation)
967 Вызывает Transform.SetRotation(NewRotation)
969 Вызывает SetChildGlobalTransform(Transform)
971 Вызывает PostEvaluate()
```

<a id="sym-1394064"></a>

## UTickableRotationConstraint::OnHandleModified

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 975 · function

```
void UTickableRotationConstraint::OnHandleModified(UTransformableHandle * InHandle,EHandleEvent InEvent)
```

AST · строки 975–1014

```
977 Вызывает Super::OnHandleModified(InHandle, InEvent)
979 Если (!IsFullyActive() || !bDynamicOffset)
981   Завершает вызов без значения
984 Если (!InHandle || InHandle != ChildTRSHandle)
986   Завершает вызов без значения
989 Объявляет — const bool bUpdateFromGlobal = (InEvent == EHandleEvent::GlobalTransformUpdated);
990 Объявляет — const bool bUpdateTransform = (InEvent == EHandleEvent::LocalTransformUpdated) || bUpdateFromGlobal;
991 Если (!bUpdateTransform)
993   Завершает вызов без значения
996 Объявляет — const uint32 InputHash = CalculateInputHash();
999 Если (InputHash != Cache.CachedInputHash)
1001   Записывает в Cache.CachedInputHash значение InputHash
1003   Если (bUpdateFromGlobal)
1005     Объявляет — const FTransform ParentWorldTransform = GetParentGlobalTransform();
1006     Объявляет — const FTransform ChildGlobalTransform = GetChildGlobalTransform();
1007     Записывает в OffsetRotation значение ParentWorldTransform.GetRotation().Inverse() * ChildGlobalTransform.GetRotation()
1009   Иначе
1011     Записывает в OffsetRotation значение GetChildLocalTransform().GetRotation()
```

<a id="sym-1394065"></a>

## UTickableRotationConstraint::CalculateInputHash

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1016 · function

```
uint32 UTickableRotationConstraint::CalculateInputHash() const
```

AST · строки 1016–1029

```
1018 Объявляет — uint32 Hash = 0;
1021 Объявляет — const FTransform ChildLocalTransform = GetChildLocalTransform();
1022 Записывает в Hash значение HashCombine(Hash, GetTypeHash(ChildLocalTransform.GetRotation().Euler() ))
1025 Объявляет — const FTransform ChildGlobalTransform = GetChildGlobalTransform();
1026 Записывает в Hash значение HashCombine(Hash, GetTypeHash(ChildGlobalTransform.GetRotation().Euler() ))
1028 Возвращает Hash
```

<a id="sym-1394066"></a>

## UTickableScaleConstraint::UTickableScaleConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1035 · function

```
UTickableScaleConstraint::UTickableScaleConstraint()
```

Выполняет присваивание Type из ETransformConstraintType::Scale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1035–1038

```
1037 Записывает в Type значение ETransformConstraintType::Scale
```

<a id="sym-1394067"></a>

## UTickableScaleConstraint::PostEditChangeProperty

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1042 · function

```
void UTickableScaleConstraint::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1042–1068

```
1044 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1046 Если (HasAnyFlags(RF_ClassDefaultObject))
1048   Завершает вызов без значения
1051 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
1052 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTickableTransformConstraint, bDynamicOffset))
1054   Если (bDynamicOffset)
1056     Записывает в Cache.CachedInputHash значение CalculateInputHash()
1058     Объявляет — const FVector ParentScale = GetParentGlobalTransform().GetScale3D();
1059     Записывает в OffsetScale значение GetChildGlobalTransform().GetScale3D()
1060     Записывает в OffsetScale[0] значение FMath::Abs(ParentScale[0]) > KINDA_SMALL_NUMBER ? OffsetScale[0] / ParentScale[0] : 0.f
1061     Записывает в OffsetScale[1] значение FMath::Abs(ParentScale[1]) > KINDA_SMALL_NUMBER ? OffsetScale[1] / ParentScale[1] : 0.f
1062     Записывает в OffsetScale[2] значение FMath::Abs(ParentScale[2]) > KINDA_SMALL_NUMBER ? OffsetScale[2] / ParentScale[2] : 0.f
1064     Вызывает Evaluate()
1066   Завершает вызов без значения
```

<a id="sym-1394068"></a>

## UTickableScaleConstraint::ComputeOffset

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1072 · function

```
void UTickableScaleConstraint::ComputeOffset()
```

AST · строки 1072–1086

```
1074 Объявляет — const FTransform InitParentTransform = GetParentGlobalTransform();
1075 Объявляет — const FTransform InitChildTransform = GetChildGlobalTransform();
1077 Записывает в OffsetScale значение FVector::OneVector
1078 Если (bMaintainOffset)
1080   Объявляет — const FVector InitParentScale = InitParentTransform.GetScale3D();
1081   Записывает в OffsetScale значение InitChildTransform.GetScale3D()
1082   Записывает в OffsetScale[0] значение FMath::Abs(InitParentScale[0]) > KINDA_SMALL_NUMBER ? OffsetScale[0] / InitParentScale[0] : 0.f
1083   Записывает в OffsetScale[1] значение FMath::Abs(InitParentScale[1]) > KINDA_SMALL_NUMBER ? OffsetScale[1] / InitParentScale[1] : 0.f
1084   Записывает в OffsetScale[2] значение FMath::Abs(InitParentScale[2]) > KINDA_SMALL_NUMBER ? OffsetScale[2] / InitParentScale[2] : 0.f
```

<a id="sym-1394069"></a>

## UTickableScaleConstraint::GetFunction

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1088 · function

```
FConstraintTickFunction::ConstraintFunction UTickableScaleConstraint::GetFunction() const
```

AST · строки 1088–1123

```
1090 Возвращает [this]() { if (!IsFullyActive()) { return; } const float ClampedWeight = FMath::Clamp<float>(Weight, 0.f, 1.f); if (ClampedWeight < KINDA_SMALL_NUMBER) { return; } PreEvaluate(); const FVector ParentScale = GetParentGlobalTransform().GetScale3D(); FTransform Transform = GetChildGlobalTransform(); const FVector ChildScale = Transform.GetScale3D(); FVector NewScale = (!bMaintainOffset) ? ParentScale : ParentScale * OffsetScale; if (ClampedWeight < 1.0f - KINDA_SMALL_NUMBER) { NewScale = FMath::Lerp<FVector>(ChildScale, NewScale, ClampedWeight); } AxisFilter.FilterVector(NewScale, ChildScale); Transform.SetScale3D(NewScale); SetChildGlobalTransform(Transform); PostEvaluate(); }
```

<a id="sym-1394070"></a>

## UTickableScaleConstraint::GetFunction::__anone5d8aff20502

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1091 · function

```
UTickableScaleConstraint::GetFunction::__anone5d8aff20502()
```

Лямбда AST · строки 1091–1122

```
1090 Захват лямбды — [this]
1092 Если (!IsFullyActive())
1094   Завершает вызов без значения
1097 Объявляет — const float ClampedWeight = FMath::Clamp<float>(Weight, 0.f, 1.f);
1098 Если (ClampedWeight < KINDA_SMALL_NUMBER)
1100   Завершает вызов без значения
1103 Вызывает PreEvaluate()
1105 Объявляет — const FVector ParentScale = GetParentGlobalTransform().GetScale3D();
1106 Объявляет — FTransform Transform = GetChildGlobalTransform();
1107 Объявляет — const FVector ChildScale = Transform.GetScale3D();
1109 Объявляет — FVector NewScale = (!bMaintainOffset) ? ParentScale : ParentScale * OffsetScale;
1110 Если (ClampedWeight < 1.0f - KINDA_SMALL_NUMBER)
1112   Записывает в NewScale значение FMath::Lerp<FVector>(ChildScale, NewScale, ClampedWeight)
1115 Вызывает AxisFilter.FilterVector(NewScale, ChildScale)
1117 Вызывает Transform.SetScale3D(NewScale)
1119 Вызывает SetChildGlobalTransform(Transform)
1121 Вызывает PostEvaluate()
```

<a id="sym-1394071"></a>

## UTickableScaleConstraint::OnHandleModified

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1125 · function

```
void UTickableScaleConstraint::OnHandleModified(UTransformableHandle * InHandle,EHandleEvent InEvent)
```

AST · строки 1125–1167

```
1127 Вызывает Super::OnHandleModified(InHandle, InEvent)
1129 Если (!IsFullyActive() || !bDynamicOffset)
1131   Завершает вызов без значения
1134 Если (!InHandle || InHandle != ChildTRSHandle)
1136   Завершает вызов без значения
1139 Объявляет — const bool bUpdateFromGlobal = (InEvent == EHandleEvent::GlobalTransformUpdated);
1140 Объявляет — const bool bUpdateTransform = InEvent == EHandleEvent::LocalTransformUpdated || bUpdateFromGlobal;
1141 Если (!bUpdateTransform)
1143   Завершает вызов без значения
1146 Объявляет — const uint32 InputHash = CalculateInputHash();
1149 Если (InputHash != Cache.CachedInputHash)
1151   Записывает в Cache.CachedInputHash значение InputHash
1153   Если (bUpdateFromGlobal)
1155     Объявляет — const FVector ParentScale = GetParentGlobalTransform().GetScale3D();
1156     Записывает в OffsetScale значение GetChildGlobalTransform().GetScale3D()
1157     Записывает в OffsetScale[0] значение FMath::Abs(ParentScale[0]) > KINDA_SMALL_NUMBER ? OffsetScale[0] / ParentScale[0] : 0.f
1158     Записывает в OffsetScale[1] значение FMath::Abs(ParentScale[1]) > KINDA_SMALL_NUMBER ? OffsetScale[1] / ParentScale[1] : 0.f
1159     Записывает в OffsetScale[2] значение FMath::Abs(ParentScale[2]) > KINDA_SMALL_NUMBER ? OffsetScale[2] / ParentScale[2] : 0.f
1161   Иначе
1163     Объявляет — const FTransform ChildLocalTransform = GetChildLocalTransform();
1164     Записывает в OffsetScale значение ChildLocalTransform.GetScale3D()
```

<a id="sym-1394072"></a>

## UTickableScaleConstraint::CalculateInputHash

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1169 · function

```
uint32 UTickableScaleConstraint::CalculateInputHash() const
```

AST · строки 1169–1182

```
1171 Объявляет — uint32 Hash = 0;
1174 Объявляет — const FTransform ChildLocalTransform = GetChildLocalTransform();
1175 Записывает в Hash значение HashCombine(Hash, GetTypeHash(ChildLocalTransform.GetScale3D() ))
1178 Объявляет — const FTransform ChildGlobalTransform = GetChildGlobalTransform();
1179 Записывает в Hash значение HashCombine(Hash, GetTypeHash(ChildGlobalTransform.GetScale3D() ))
1181 Возвращает Hash
```

<a id="sym-1394073"></a>

## UTickableParentConstraint::UTickableParentConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1188 · function

```
UTickableParentConstraint::UTickableParentConstraint()
```

Выполняет присваивание Type из ETransformConstraintType::Parent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1188–1191

```
1190 Записывает в Type значение ETransformConstraintType::Parent
```

<a id="sym-1394074"></a>

## UTickableParentConstraint::ComputeOffset

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1193 · function

```
void UTickableParentConstraint::ComputeOffset()
```

AST · строки 1193–1207

```
1195 Объявляет — const FTransform InitParentTransform = GetParentGlobalTransform();
1196 Объявляет — FTransform InitChildTransform = GetChildGlobalTransform();
1198 Записывает в OffsetTransform значение FTransform::Identity
1199 Если (bMaintainOffset || bDynamicOffset)
1201   Если (!bScaling)
1203     Вызывает InitChildTransform.RemoveScaling()
1205   Записывает в OffsetTransform значение InitChildTransform.GetRelativeTransform(InitParentTransform)
```

<a id="sym-1394075"></a>

## UTickableParentConstraint::CalculateInputHash

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1209 · function

```
uint32 UTickableParentConstraint::CalculateInputHash() const
```

AST · строки 1209–1224

```
1211 Объявляет — uint32 Hash = 0;
1213 Объявляет — const FTransform ChildLocalTransform = GetChildLocalTransform();
1214 Записывает в Hash значение HashCombine(Hash, GetTypeHash(ChildLocalTransform.GetTranslation()))
1215 Записывает в Hash значение HashCombine(Hash, GetTypeHash(ChildLocalTransform.GetRotation().Euler() ))
1216 Записывает в Hash значение HashCombine(Hash, GetTypeHash(ChildLocalTransform.GetScale3D()))
1218 Объявляет — const FTransform ChildGlobalTransform = GetChildGlobalTransform();
1219 Записывает в Hash значение HashCombine(Hash, GetTypeHash(ChildGlobalTransform.GetTranslation()))
1220 Записывает в Hash значение HashCombine(Hash, GetTypeHash(ChildGlobalTransform.GetRotation().Euler() ))
1221 Записывает в Hash значение HashCombine(Hash, GetTypeHash(ChildGlobalTransform.GetScale3D()))
1223 Возвращает Hash
```

<a id="sym-1394076"></a>

## UTickableParentConstraint::GetFunction

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1226 · function

```
FConstraintTickFunction::ConstraintFunction UTickableParentConstraint::GetFunction() const
```

AST · строки 1226–1287

```
1228 Возвращает [this]() { if (!IsFullyActive()) { return; } const float ClampedWeight = FMath::Clamp<float>(Weight, 0.f, 1.f); if (ClampedWeight < KINDA_SMALL_NUMBER) { return; } auto LerpAndFilterTransform = [ClampedWeight]( const FTransform& InTransform, FTransform& OutTransform, const FTransformFilter& InFilter) { const FVector Location = InTransform.GetLocation(); const FQuat Rotation = InTransform.GetRotation(); const FVector Scale = InTransform.GetScale3D(); FVector NewLocation = OutTransform.GetLocation(); FQuat NewRotation = OutTransform.GetRotation(); FVector NewScale = OutTransform.GetScale3D(); if (ClampedWeight < 1.0f - KINDA_SMALL_NUMBER) { NewLocation = FMath::Lerp<FVector>(Location, NewLocation, ClampedWeight); NewRotation = FQuat::Slerp(Rotation, NewRotation, ClampedWeight); NewScale = FMath::Lerp<FVector>(Scale, NewScale, ClampedWeight); } InFilter.TranslationFilter.FilterVector(NewLocation, Location); InFilter.RotationFilter.FilterQuat(NewRotation, Rotation); InFilter.ScaleFilter.FilterVector(NewScale, Scale); OutTransform.SetLocation(NewLocation); OutTransform.SetRotation(NewRotation); OutTransform.SetScale3D(NewScale); }; PreEvaluate(); const FTransform ParentTransform = GetParentGlobalTransform(); FTransform TargetTransform = (!bMaintainOffset) ? ParentTransform : OffsetTransform * ParentTransform; //apply weight if needed const FTransform ChildGlobalTransform = GetChildGlobalTransform(); LerpAndFilterTransform(ChildGlobalTransform, TargetTransform, TransformFilter); //remove scale? if (!bScaling) { TargetTransform.SetScale3D(ChildGlobalTransform.GetScale3D()); } SetChildGlobalTransform(TargetTransform); PostEvaluate(); }
```

<a id="sym-1394077"></a>

## UTickableParentConstraint::GetFunction::__anone5d8aff20602

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1229 · function

```
UTickableParentConstraint::GetFunction::__anone5d8aff20602()
```

Лямбда AST · строки 1229–1286

```
1228 Захват лямбды — [this]
1230 Если (!IsFullyActive())
1232   Завершает вызов без значения
1235 Объявляет — const float ClampedWeight = FMath::Clamp<float>(Weight, 0.f, 1.f);
1236 Если (ClampedWeight < KINDA_SMALL_NUMBER)
1238   Завершает вызов без значения
1241 Объявляет — auto LerpAndFilterTransform = [ClampedWeight]( const FTransform& InTransform, FTransform& OutTransform, const FTransformFilter& InFilter) { const FVector Location = InTransform.GetLocation(); const FQuat Rotation = InTransform.GetRotation(); const FVector Scale = InTransform.GetScale3D(); FVector NewLocation = OutTransform.GetLocation(); FQuat NewRotation = OutTransform.GetRotation(); FVector NewScale = OutTransform.GetScale3D(); if (ClampedWeight < 1.0f - KINDA_SMALL_NUMBER) { NewLocation = FMath::Lerp<FVector>(Location, NewLocation, ClampedWeight); NewRotation = FQuat::Slerp(Rotation, NewRotation, ClampedWeight); NewScale = FMath::Lerp<FVector>(Scale, NewScale, ClampedWeight); } InFilter.TranslationFilter.FilterVector(NewLocation, Location); InFilter.RotationFilter.FilterQuat(NewRotation, Rotation); InFilter.ScaleFilter.FilterVector(NewScale, Scale); OutTransform.SetLocation(NewLocation); OutTransform.SetRotation(NewRotation); OutTransform.SetScale3D(NewScale); };
1268 Вызывает PreEvaluate()
1270 Объявляет — const FTransform ParentTransform = GetParentGlobalTransform();
1272 Объявляет — FTransform TargetTransform = (!bMaintainOffset) ? ParentTransform : OffsetTransform * ParentTransform;
1274 Объявляет — const FTransform ChildGlobalTransform = GetChildGlobalTransform();
1275 Вызывает LerpAndFilterTransform(ChildGlobalTransform, TargetTransform, TransformFilter)
1278 Если (!bScaling)
1280   Вызывает TargetTransform.SetScale3D(ChildGlobalTransform.GetScale3D())
1283 Вызывает SetChildGlobalTransform(TargetTransform)
1285 Вызывает PostEvaluate()
```

<a id="sym-1394078"></a>

## UTickableParentConstraint::GetFunction::__anone5d8aff20602::__anone5d8aff20702

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1243 · function

```
UTickableParentConstraint::GetFunction::__anone5d8aff20602::__anone5d8aff20702( const FTransform& InTransform, FTransform& OutTransform, const FTransformFilter& InFilter)
```

Лямбда AST · строки 1243–1266

```
1241 Захват лямбды — [ClampedWeight]
1244 Объявляет — const FVector Location = InTransform.GetLocation();
1245 Объявляет — const FQuat Rotation = InTransform.GetRotation();
1246 Объявляет — const FVector Scale = InTransform.GetScale3D();
1248 Объявляет — FVector NewLocation = OutTransform.GetLocation();
1249 Объявляет — FQuat NewRotation = OutTransform.GetRotation();
1250 Объявляет — FVector NewScale = OutTransform.GetScale3D();
1252 Если (ClampedWeight < 1.0f - KINDA_SMALL_NUMBER)
1254   Записывает в NewLocation значение FMath::Lerp<FVector>(Location, NewLocation, ClampedWeight)
1255   Записывает в NewRotation значение FQuat::Slerp(Rotation, NewRotation, ClampedWeight)
1256   Записывает в NewScale значение FMath::Lerp<FVector>(Scale, NewScale, ClampedWeight)
1259 Вызывает InFilter.TranslationFilter.FilterVector(NewLocation, Location)
1260 Вызывает InFilter.RotationFilter.FilterQuat(NewRotation, Rotation)
1261 Вызывает InFilter.ScaleFilter.FilterVector(NewScale, Scale)
1263 Вызывает OutTransform.SetLocation(NewLocation)
1264 Вызывает OutTransform.SetRotation(NewRotation)
1265 Вызывает OutTransform.SetScale3D(NewScale)
```

<a id="sym-1394079"></a>

## UTickableParentConstraint::OnHandleModified

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1289 · function

```
void UTickableParentConstraint::OnHandleModified(UTransformableHandle * InHandle,EHandleEvent InEvent)
```

AST · строки 1289–1332

```
1291 Вызывает Super::OnHandleModified(InHandle, InEvent)
1293 Если (!IsFullyActive() || !bDynamicOffset)
1295   Завершает вызов без значения
1298 Если (!InHandle || InHandle != ChildTRSHandle)
1300   Завершает вызов без значения
1303 Объявляет — const bool bUpdateFromGlobal = (InEvent == EHandleEvent::GlobalTransformUpdated);
1304 Объявляет — const bool bUpdateTransform = (InEvent == EHandleEvent::LocalTransformUpdated) || bUpdateFromGlobal;
1305 Если (!bUpdateTransform)
1307   Завершает вызов без значения
1310 Объявляет — const uint32 InputHash = CalculateInputHash();
1313 Если (InputHash != Cache.CachedInputHash)
1315   Записывает в Cache.CachedInputHash значение InputHash
1317   Если (bUpdateFromGlobal)
1319     Объявляет — const FTransform ParentWorldTransform = GetParentGlobalTransform();
1320     Объявляет — FTransform ChildGlobalTransform = GetChildGlobalTransform();
1321     Если (!bScaling)
1323       Вызывает ChildGlobalTransform.RemoveScaling()
1325     Записывает в OffsetTransform значение ChildGlobalTransform.GetRelativeTransform(ParentWorldTransform)
1327   Иначе
1329     Записывает в OffsetTransform значение GetChildLocalTransform()
```

<a id="sym-1394080"></a>

## UTickableParentConstraint::PostEditChangeProperty

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1336 · function

```
void UTickableParentConstraint::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1336–1382

```
1338 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1340 Если (HasAnyFlags(RF_ClassDefaultObject))
1342   Завершает вызов без значения
1345 Объявляет — auto UpdateOffset = [&]() { FTransform ChildGlobalTransform = GetChildGlobalTransform(); if (!bScaling) { ChildGlobalTransform.RemoveScaling(); } const FTransform ParentWorldTransform = GetParentGlobalTransform(); OffsetTransform = ChildGlobalTransform.GetRelativeTransform(ParentWorldTransform); };
1356 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
1357 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTickableTransformConstraint, bDynamicOffset))
1359   Если (bDynamicOffset)
1361     Записывает в Cache.CachedInputHash значение CalculateInputHash()
1362     Вызывает UpdateOffset()
1363     Вызывает Evaluate()
1365   Завершает вызов без значения
1368 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTickableParentConstraint, bScaling))
1372   Вызывает OnConstraintChanged.Broadcast(this, PropertyChangedEvent)
1374   Если (bMaintainOffset || bDynamicOffset)
1376     Записывает в Cache.CachedInputHash значение CalculateInputHash()
1377     Вызывает UpdateOffset()
1378     Вызывает Evaluate()
1379     Завершает вызов без значения
```

<a id="sym-1394081"></a>

## UTickableParentConstraint::PostEditChangeProperty::__anone5d8aff20802

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1346 · function

```
UTickableParentConstraint::PostEditChangeProperty::__anone5d8aff20802()
```

Лямбда AST · строки 1346–1354

```
1345 Захват лямбды — [&]
1347 Объявляет — FTransform ChildGlobalTransform = GetChildGlobalTransform();
1348 Если (!bScaling)
1350   Вызывает ChildGlobalTransform.RemoveScaling()
1352 Объявляет — const FTransform ParentWorldTransform = GetParentGlobalTransform();
1353 Записывает в OffsetTransform значение ChildGlobalTransform.GetRelativeTransform(ParentWorldTransform)
```

<a id="sym-1394082"></a>

## UTickableLookAtConstraint::UTickableLookAtConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1390 · function

```
UTickableLookAtConstraint::UTickableLookAtConstraint()
```

AST · строки 1390–1395

```
1392 Записывает в bMaintainOffset значение false
1393 Записывает в bDynamicOffset значение false
1394 Записывает в Type значение ETransformConstraintType::LookAt
```

<a id="sym-1394083"></a>

## UTickableLookAtConstraint::ComputeOffset

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1397 · function

```
void UTickableLookAtConstraint::ComputeOffset()
```

AST · строки 1397–1410

```
1399 Записывает в bMaintainOffset значение false
1400 Записывает в bDynamicOffset значение false
1402 Объявляет — const FVector InitParentLocation = GetParentGlobalTransform().GetLocation();
1403 Объявляет — const FTransform InitChildTransform = GetChildGlobalTransform();
1404 Объявляет — const FVector InitLookAtDir = (InitParentLocation - InitChildTransform.GetLocation()).GetSafeNormal();
1406 Если (!InitLookAtDir.IsNearlyZero())
1408   Записывает в Axis значение InitChildTransform.InverseTransformVectorNoScale(InitLookAtDir).GetSafeNormal()
```

<a id="sym-1394084"></a>

## UTickableLookAtConstraint::GetFunction

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1412 · function

```
FConstraintTickFunction::ConstraintFunction UTickableLookAtConstraint::GetFunction() const
```

AST · строки 1412–1446

```
1414 Возвращает [this]() { if (!IsFullyActive()) { return; } PreEvaluate(); const FTransform ParentTransform = GetParentGlobalTransform(); const FTransform ChildTransform = GetChildGlobalTransform(); const FVector LookAtDir = (ParentTransform.GetLocation() - ChildTransform.GetLocation()).GetSafeNormal(); if (!LookAtDir.IsNearlyZero() && !Axis.IsNearlyZero()) { const FVector AxisToOrient = ChildTransform.TransformVectorNoScale(Axis).GetSafeNormal(); FQuat Rotation = FindQuatBetweenNormals(AxisToOrient, LookAtDir); const bool bNeedsToBeRotated = !Rotation.IsIdentity(); if (bNeedsToBeRotated) { Rotation = Rotation * ChildTransform.GetRotation(); FTransform Transform = ChildTransform; Transform.SetRotation(Rotation.GetNormalized()); SetChildGlobalTransform(Transform); PostEvaluate(); } } }
```

<a id="sym-1394085"></a>

## UTickableLookAtConstraint::GetFunction::__anone5d8aff20902

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1415 · function

```
UTickableLookAtConstraint::GetFunction::__anone5d8aff20902()
```

Лямбда AST · строки 1415–1445

```
1414 Захват лямбды — [this]
1416 Если (!IsFullyActive())
1418   Завершает вызов без значения
1421 Вызывает PreEvaluate()
1423 Объявляет — const FTransform ParentTransform = GetParentGlobalTransform();
1424 Объявляет — const FTransform ChildTransform = GetChildGlobalTransform();
1426 Объявляет — const FVector LookAtDir = (ParentTransform.GetLocation() - ChildTransform.GetLocation()).GetSafeNormal();
1428 Если (!LookAtDir.IsNearlyZero() && !Axis.IsNearlyZero())
1430   Объявляет — const FVector AxisToOrient = ChildTransform.TransformVectorNoScale(Axis).GetSafeNormal();
1432   Объявляет — FQuat Rotation = FindQuatBetweenNormals(AxisToOrient, LookAtDir);
1433   Объявляет — const bool bNeedsToBeRotated = !Rotation.IsIdentity();
1434   Если (bNeedsToBeRotated)
1436     Записывает в Rotation значение Rotation * ChildTransform.GetRotation()
1438     Объявляет — FTransform Transform = ChildTransform;
1439     Вызывает Transform.SetRotation(Rotation.GetNormalized())
1440     Вызывает SetChildGlobalTransform(Transform)
1442     Вызывает PostEvaluate()
```

<a id="sym-1394086"></a>

## UTickableLookAtConstraint::NeedsCompensation

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1448 · function

```
bool UTickableLookAtConstraint::NeedsCompensation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1448–1451

```
1450 Возвращает false
```

<a id="sym-1394087"></a>

## UTickableLookAtConstraint::FindQuatBetweenNormals

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1453 · function

```
FQuat UTickableLookAtConstraint::FindQuatBetweenNormals(const FVector & A,const FVector & B)
```

AST · строки 1453–1478

```
1455 Объявляет — const FQuat::FReal Dot = FVector::DotProduct(A, B);
1456 Объявляет — FQuat::FReal W = 1 + Dot;
1457 Объявляет — FQuat Result;
1459 Если (W < SMALL_NUMBER)
1462   Записывает в W значение 2 - W
1463   Записывает в Result значение FQuat( -A.Y * B.Z + A.Z * B.Y, -A.Z * B.X + A.X * B.Z, -A.X * B.Y + A.Y * B.X, W).GetNormalized()
1465   Объявляет — const FVector Normal = FMath::Abs(A.X) > FMath::Abs(A.Y) ? FVector::YAxisVector : FVector::XAxisVector;
1466   Объявляет — const FVector BiNormal = FVector::CrossProduct(A, Normal);
1467   Объявляет — const FVector TauNormal = FVector::CrossProduct(A, BiNormal);
1468   Записывает в Result значение Result * FQuat(TauNormal, PI)
1470 Иначе
1473   Записывает в Result значение FQuat( A.Y * B.Z - A.Z * B.Y, A.Z * B.X - A.X * B.Z, A.X * B.Y - A.Y * B.X, W)
1476 Вызывает Result.Normalize()
1477 Возвращает Result
```

<a id="sym-1394088"></a>

## UTickableLookAtConstraint::PostEditChangeProperty

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1482 · function

```
void UTickableLookAtConstraint::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1482–1497

```
1484 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1486 Если (HasAnyFlags(RF_ClassDefaultObject))
1488   Завершает вызов без значения
1491 Объявляет — const FName PropertyName = PropertyChangedEvent.GetMemberPropertyName();
1492 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTickableLookAtConstraint, Axis))
1494   Вызывает Evaluate()
1495   Завершает вызов без значения
```

<a id="sym-1394089"></a>

## FTransformConstraintUtils::CreateHandleForSceneComponent

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1505 · function

```
UTransformableComponentHandle * FTransformConstraintUtils::CreateHandleForSceneComponent(USceneComponent * InSceneComponent,const FName & InSocketName)
```

Возвращает результат UE::TransformConstraintUtil::CreateHandleForSceneComponent с аргументами InSceneComponent, InSocketName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1505–1510

```
1509 Возвращает UE::TransformConstraintUtil::CreateHandleForSceneComponent(InSceneComponent, InSocketName)
```

<a id="sym-1394090"></a>

## FTransformConstraintUtils::GetParentConstraints

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1512 · function

```
void FTransformConstraintUtils::GetParentConstraints(UWorld * InWorld,const AActor * InChild,TArray<TWeakObjectPtr<UTickableConstraint>> & OutConstraints)
```

Возвращает результат UE::TransformConstraintUtil::GetParentConstraints с аргументами InWorld, InChild, OutConstraints. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1512–1518

```
1517 Возвращает UE::TransformConstraintUtil::GetParentConstraints(InWorld, InChild, OutConstraints)
```

<a id="sym-1394091"></a>

## FTransformConstraintUtils::CreateFromType

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1520 · function

```
UTickableTransformConstraint * FTransformConstraintUtils::CreateFromType(UWorld * InWorld,const ETransformConstraintType InType,const bool bUseDefault)
```

Возвращает результат UE::TransformConstraintUtil::CreateFromType с аргументами InWorld, InType, bUseDefault. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1520–1526

```
1525 Возвращает UE::TransformConstraintUtil::CreateFromType(InWorld, InType, bUseDefault)
```

<a id="sym-1394092"></a>

## FTransformConstraintUtils::CreateAndAddFromObjects

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1528 · function

```
UTickableTransformConstraint * FTransformConstraintUtils::CreateAndAddFromObjects(UWorld * InWorld,UObject * InParent,const FName & InParentSocketName,UObject * InChild,const FName & InChildSocketName,const ETransformConstraintType InType,const bool bMaintainOffset,const bool bUseDefault)
```

Возвращает результат UE::TransformConstraintUtil::CreateAndAddFromObjects с аргументами  InWorld, InParent, InParentSocketName, InChild, InChildSocketName, InType, bMaintainOffset, bUseDefault. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1528–1538

```
1536 Возвращает UE::TransformConstraintUtil::CreateAndAddFromObjects( InWorld, InParent, InParentSocketName, InChild, InChildSocketName, InType, bMaintainOffset, bUseDefault)
```

<a id="sym-1394093"></a>

## FTransformConstraintUtils::AddConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1540 · function

```
bool FTransformConstraintUtils::AddConstraint(UWorld * InWorld,UTransformableHandle * InParentHandle,UTransformableHandle * InChildHandle,UTickableTransformConstraint * InNewConstraint,const bool bMaintainOffset,const bool bUseDefault)
```

Возвращает результат UE::TransformConstraintUtil::AddConstraint с аргументами InWorld, InParentHandle, InChildHandle, InNewConstraint, bMaintainOffset, bUseDefault. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1540–1549

```
1548 Возвращает UE::TransformConstraintUtil::AddConstraint(InWorld, InParentHandle, InChildHandle, InNewConstraint, bMaintainOffset, bUseDefault)
```

<a id="sym-1394094"></a>

## FTransformConstraintUtils::UpdateTransformBasedOnConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1551 · function

```
void FTransformConstraintUtils::UpdateTransformBasedOnConstraint(FTransform & CurrentTransform,USceneComponent * SceneComponent)
```

Возвращает результат UE::TransformConstraintUtil::UpdateTransformBasedOnConstraint с аргументами CurrentTransform, SceneComponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1551–1554

```
1553 Возвращает UE::TransformConstraintUtil::UpdateTransformBasedOnConstraint(CurrentTransform, SceneComponent)
```

<a id="sym-1394095"></a>

## FTransformConstraintUtils::ComputeRelativeTransform

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1556 · function

```
FTransform FTransformConstraintUtils::ComputeRelativeTransform(const FTransform & InChildLocal,const FTransform & InChildWorld,const FTransform & InSpaceWorld,const UTickableTransformConstraint * InConstraint)
```

Возвращает результат UE::TransformConstraintUtil::ComputeRelativeTransform с аргументами InChildLocal, InChildWorld, InSpaceWorld, InConstraint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1556–1563

```
1562 Возвращает UE::TransformConstraintUtil::ComputeRelativeTransform(InChildLocal, InChildWorld, InSpaceWorld, InConstraint)
```

<a id="sym-1394096"></a>

## FTransformConstraintUtils::GetRelativeTransform

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1565 · function

```
TOptional<FTransform> FTransformConstraintUtils::GetRelativeTransform(UWorld * InWorld,const uint32 InHandleHash)
```

Возвращает результат UE::TransformConstraintUtil::GetRelativeTransform с аргументами InWorld, InHandleHash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1565–1568

```
1567 Возвращает UE::TransformConstraintUtil::GetRelativeTransform(InWorld, InHandleHash)
```

<a id="sym-1394097"></a>

## FTransformConstraintUtils::GetConstraintsRelativeTransform

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1570 · function

```
TOptional<FTransform> FTransformConstraintUtils::GetConstraintsRelativeTransform(const TArray<TWeakObjectPtr<UTickableConstraint>> & InConstraints,const FTransform & InChildLocal,const FTransform & InChildWorld)
```

Возвращает результат UE::TransformConstraintUtil::GetConstraintsRelativeTransform с аргументами InConstraints, InChildLocal, InChildWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1570–1575

```
1574 Возвращает UE::TransformConstraintUtil::GetConstraintsRelativeTransform(InConstraints, InChildLocal, InChildWorld)
```

<a id="sym-1394098"></a>

## FTransformConstraintUtils::GetLastActiveConstraintIndex

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1577 · function

```
int32 FTransformConstraintUtils::GetLastActiveConstraintIndex(const TArray<TWeakObjectPtr<UTickableConstraint>> & InConstraints)
```

Возвращает результат UE::TransformConstraintUtil::GetLastActiveConstraintIndex с аргументами InConstraints. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1577–1580

```
1579 Возвращает UE::TransformConstraintUtil::GetLastActiveConstraintIndex(InConstraints)
```

<a id="sym-1394099"></a>

## FTransformConstraintUtils::GetChildrenConstraints

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraint.cpp, строка 1582 · function

```
void FTransformConstraintUtils::GetChildrenConstraints(UWorld * World,const UTickableTransformConstraint * InConstraint,TArray<TWeakObjectPtr<UTickableConstraint>> & OutConstraints,const bool bIncludeTarget)
```

Возвращает результат UE::TransformConstraintUtil::GetChildrenConstraints с аргументами World, InConstraint, OutConstraints, bIncludeTarget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1582–1589

```
1588 Возвращает UE::TransformConstraintUtil::GetChildrenConstraints(World, InConstraint, OutConstraints, bIncludeTarget)
```

<a id="sym-1394100"></a>

## UE::TransformConstraintUtil::Private::GetHandleHash

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 24 · function

```
uint32 UE::TransformConstraintUtil::Private::GetHandleHash(const UObject * InObject,const FName & InAttachmentName=NAME_None)
```

AST · строки 24–36

```
26 Если (InObject)
28   Объявляет — const FTransformableRegistry& Registry = FTransformableRegistry::Get();
29   Если (const FTransformableRegistry::GetHashFuncT HashFunction = Registry.GetHashFunction(InObject->GetClass()))
31     Возвращает HashFunction(InObject, InAttachmentName)
35 Возвращает 0
```

<a id="sym-1394101"></a>

## UE::TransformConstraintUtil::Private::GetHandle

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 38 · function

```
UTransformableHandle * UE::TransformConstraintUtil::Private::GetHandle(UObject * InObject,const FName & InSocketName)
```

AST · строки 38–48

```
41 Объявляет — const FTransformableRegistry& Registry = FTransformableRegistry::Get();
42 Если (const FTransformableRegistry::CreateHandleFuncT CreateFunction = Registry.GetCreateFunction(InObject->GetClass()))
44   Возвращает CreateFunction(InObject, InSocketName)
47 Возвращает nullptr
```

<a id="sym-1394102"></a>

## UE::TransformConstraintUtil::Private::GetTarget

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 50 · function

```
UObject * UE::TransformConstraintUtil::Private::GetTarget(const TObjectPtr<UTransformableHandle> & InHandle)
```

AST · строки 50–53

```
52 Возвращает IsValid(InHandle) ? InHandle->GetTarget().Get() : nullptr
```

<a id="sym-1394103"></a>

## UE::TransformConstraintUtil::Private::NotifyError

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 55 · function

```
void UE::TransformConstraintUtil::Private::NotifyError(const FText & InNotification)
```

AST · строки 55–68

```
58 Вызывает UE_LOGF(LogAnimation, Error, "%ls", *InNotification.ToString())
60 Ветка препроцессора — #if WITH_EDITOR
62   Объявляет — FNotificationInfo Info(InNotification);
63   Записывает в Info.Image значение FAppStyle::GetBrush(TEXT("MessageLog.Error"))
64   Записывает в Info.ExpireDuration значение 5.0f
66   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-1394104"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::Get

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 72 · function

```
const TArray<TWeakObjectPtr<UTickableConstraint>> & UE::TransformConstraintUtil::FConstraintsInteractionCache::Get(const UObject * InObject,const FName & InAttachmentName)
```

Границы Ctags · строки 72–82

```
74 Объявляет — const uint32 HandleHash = Private::GetHandleHash(InObject, InAttachmentName);
75 Если (HandleHash == 0)
77   Объявляет — static const TArray< TWeakObjectPtr<UTickableConstraint> > Empty;
78   Возвращает Empty
81 Возвращает Get(HandleHash, InObject->GetWorld())
```

<a id="sym-1394105"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::HasAnyActiveConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 84 · function

```
bool UE::TransformConstraintUtil::FConstraintsInteractionCache::HasAnyActiveConstraint(const UObject * InObject,const FName & InAttachmentName)
```

AST · строки 84–93

```
86 Объявляет — const uint32 HandleHash = Private::GetHandleHash(InObject, InAttachmentName);
87 Если (HandleHash == 0)
89   Возвращает false
92 Возвращает HasAnyActiveConstraint(HandleHash, InObject->GetWorld())
```

<a id="sym-1394106"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::GetParentTransform

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 95 · function

```
TOptional<FTransform> UE::TransformConstraintUtil::FConstraintsInteractionCache::GetParentTransform(const UObject * InObject,const FName & InAttachmentName)
```

AST · строки 95–105

```
97 Объявляет — const uint32 HandleHash = Private::GetHandleHash(InObject, InAttachmentName);
98 Если (HandleHash == 0)
100   Объявляет — static const TOptional<FTransform> Invalid;
101   Возвращает Invalid
104 Возвращает GetParentTransform(HandleHash, InObject->GetWorld())
```

<a id="sym-1394107"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::Get

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 107 · function

```
const TArray<TWeakObjectPtr<UTickableConstraint>> & UE::TransformConstraintUtil::FConstraintsInteractionCache::Get(const uint32 InHandleHash,UWorld * InWorld)
```

Границы Ctags · строки 107–130

```
109 Объявляет — static const TArray< TWeakObjectPtr<UTickableConstraint> > Empty;
110 Если (!InWorld || InHandleHash == 0)
112   Возвращает Empty
115 Если (TArray< TWeakObjectPtr<UTickableConstraint> >* FoundConstraints = PerHandleConstraints.Find(InHandleHash))
117   Возвращает *FoundConstraints
120 Объявляет — static constexpr bool bSorted = true;
121 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(InWorld);
122 Объявляет — const TArray< TWeakObjectPtr<UTickableConstraint> > Constraints = Controller.GetParentConstraints(InHandleHash, bSorted);
124 Объявляет — TArray< TWeakObjectPtr<UTickableConstraint> >& TransformConstraints = PerHandleConstraints.Add(InHandleHash);
125 Записывает в TransformConstraints значение Constraints.FilterByPredicate([](const TWeakObjectPtr<UTickableConstraint>& WeakConstraint) { return Cast<UTickableTransformConstraint>(WeakConstraint.Get()) != nullptr; })
129 Возвращает TransformConstraints
```

<a id="sym-1394108"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::Get::__anon8bd73f100102

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 126 · function

```
UE::TransformConstraintUtil::FConstraintsInteractionCache::Get::__anon8bd73f100102(const TWeakObjectPtr<UTickableConstraint>& WeakConstraint)
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — []
127 Возвращает Cast<UTickableTransformConstraint>(WeakConstraint.Get()) != nullptr
```

<a id="sym-1394109"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::HasAnyActiveConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 132 · function

```
bool UE::TransformConstraintUtil::FConstraintsInteractionCache::HasAnyActiveConstraint(const uint32 InHandleHash,UWorld * InWorld)
```

AST · строки 132–136

```
134 Объявляет — const TArray< TWeakObjectPtr<UTickableConstraint> >& TransformConstraints = Get(InHandleHash, InWorld);
135 Возвращает GetLastActiveConstraintIndex(TransformConstraints) != INDEX_NONE
```

<a id="sym-1394110"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::GetParentTransform

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 138 · function

```
TOptional<FTransform> UE::TransformConstraintUtil::FConstraintsInteractionCache::GetParentTransform(const uint32 InHandleHash,UWorld * InWorld)
```

AST · строки 138–153

```
140 Объявляет — const TArray< TWeakObjectPtr<UTickableConstraint> >& TransformConstraints = Get(InHandleHash, InWorld);
141 Объявляет — const int32 ConstraintsIndex = GetLastActiveConstraintIndex(TransformConstraints);
142 Если (ConstraintsIndex != INDEX_NONE)
144   Объявляет — UTickableTransformConstraint* Constraint = Cast<UTickableTransformConstraint>(TransformConstraints[ConstraintsIndex].Get());
145   Если (Constraint && IsValid(Constraint->ParentTRSHandle))
147     Возвращает Constraint->ParentTRSHandle->GetGlobalTransform()
151 Объявляет — static const TOptional<FTransform> Invalid;
152 Возвращает Invalid
```

<a id="sym-1394111"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::Get

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 155 · function

```
const TArray<TWeakObjectPtr<UTickableConstraint>> & UE::TransformConstraintUtil::FConstraintsInteractionCache::Get(UObject * InTarget,UWorld * InWorld)
```

Границы Ctags · строки 155–190

```
157 Объявляет — static const TArray< TWeakObjectPtr<UTickableConstraint> > Empty;
158 Если (!InTarget)
160   Возвращает Empty
163 Объявляет — UWorld* World = InWorld ? InWorld : InTarget->GetWorld();
164 Если (!World)
166   Возвращает Empty
169 Если (TArray< TWeakObjectPtr<UTickableConstraint> >* FoundConstraints = PerTargetConstraints.Find(InTarget))
171   Возвращает *FoundConstraints
174 Объявляет — TArray< TWeakObjectPtr<UTickableConstraint> >& TransformConstraints = PerTargetConstraints.Add(InTarget);
176 Объявляет — static constexpr bool bSorted = true;
177 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World);
178 Объявляет — auto SameTargetPredicate = [InTarget](const TWeakObjectPtr<UTickableConstraint>& WeakConstraint) { if (const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(WeakConstraint.Get())) { const UObject* Target = Private::GetTarget(TransformConstraint->ChildTRSHandle); return Target && Target == InTarget; } return false; };
187 Записывает в TransformConstraints значение Controller.GetConstraintsByPredicate(SameTargetPredicate, bSorted)
189 Возвращает TransformConstraints
```

<a id="sym-1394112"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::Get::__anon8bd73f100202

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 179 · function

```
UE::TransformConstraintUtil::FConstraintsInteractionCache::Get::__anon8bd73f100202(const TWeakObjectPtr<UTickableConstraint>& WeakConstraint)
```

Лямбда AST · строки 179–186

```
178 Захват лямбды — [InTarget]
180 Если (const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(WeakConstraint.Get()))
182   Объявляет — const UObject* Target = Private::GetTarget(TransformConstraint->ChildTRSHandle);
183   Возвращает Target && Target == InTarget
185 Возвращает false
```

<a id="sym-1394113"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::HasAnyActiveConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 192 · function

```
bool UE::TransformConstraintUtil::FConstraintsInteractionCache::HasAnyActiveConstraint(UObject * InTarget,UWorld * InWorld)
```

AST · строки 192–203

```
194 Объявляет — const TArray< TWeakObjectPtr<UTickableConstraint> >& TransformConstraints = Get(InTarget, InWorld);
195 Возвращает TransformConstraints.ContainsByPredicate([](const TWeakObjectPtr<UTickableConstraint>& InConstraint) { if (const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(InConstraint.Get())) { return TransformConstraint->Active; } return false; })
```

<a id="sym-1394114"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::HasAnyActiveConstraint::__anon8bd73f100302

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 196 · function

```
UE::TransformConstraintUtil::FConstraintsInteractionCache::HasAnyActiveConstraint::__anon8bd73f100302(const TWeakObjectPtr<UTickableConstraint>& InConstraint)
```

Лямбда AST · строки 196–202

```
195 Захват лямбды — []
197 Если (const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(InConstraint.Get()))
199   Возвращает TransformConstraint->Active
201 Возвращает false
```

<a id="sym-1394115"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::HasAnyDependency

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 205 · function

```
bool UE::TransformConstraintUtil::FConstraintsInteractionCache::HasAnyDependency(UObject * InChild,UObject * InParent,UWorld * InWorld)
```

AST · строки 205–209

```
207 Объявляет — TSet< UObject* > Visited;
208 Возвращает HasAnyDependencyInternal(InChild, InParent, InWorld, Visited)
```

<a id="sym-1394116"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::HasAnyDependencyInternal

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 211 · function

```
bool UE::TransformConstraintUtil::FConstraintsInteractionCache::HasAnyDependencyInternal(UObject * InChild,UObject * InParent,UWorld * InWorld,TSet<UObject * > & Visited)
```

AST · строки 211–262

```
213 Если (!InChild || !InParent || !InWorld || InChild == InParent)
215   Возвращает false
218 Если (!HasAnyActiveConstraint(InChild, InWorld))
220   Возвращает false
223 Объявляет — const TArray< TWeakObjectPtr<UTickableConstraint> >& Constraints = Get(InChild, InWorld);
224 Объявляет — TSet< UObject* > Parents;
225 Вызывает Parents.Reserve(Constraints.Num())
226 Объявляет — const bool bIsInParentAnActualParent = Constraints.ContainsByPredicate([InParent, &Parents](const TWeakObjectPtr<UTickableConstraint>& InConstraint) { if (const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(InConstraint.Get())) { if (UObject* Parent = Private::GetTarget(TransformConstraint->ParentTRSHandle)) { Parents.Add(Parent); if (Parent == InParent && InConstraint->Active) { return true; } } } return false; });
242 Если (bIsInParentAnActualParent)
244   Возвращает true
247 Если (Visited.Contains(InChild))
249   Возвращает false
251 Вызывает Visited.Add(InChild)
253 Перебор — for (UObject* Parent: Parents)
255   Если (HasAnyDependencyInternal(Parent, InParent, InWorld, Visited))
257     Возвращает true
261 Возвращает false
```

<a id="sym-1394117"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::HasAnyDependencyInternal::__anon8bd73f100402

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 227 · function

```
UE::TransformConstraintUtil::FConstraintsInteractionCache::HasAnyDependencyInternal::__anon8bd73f100402(const TWeakObjectPtr<UTickableConstraint>& InConstraint)
```

Лямбда AST · строки 227–240

```
226 Захват лямбды — [InParent, &Parents]
228 Если (const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(InConstraint.Get()))
230   Если (UObject* Parent = Private::GetTarget(TransformConstraint->ParentTRSHandle))
232     Вызывает Parents.Add(Parent)
233     Если (Parent == InParent && InConstraint->Active)
235       Возвращает true
239 Возвращает false
```

<a id="sym-1394118"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::~FConstraintsInteractionCache

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 264 · function

```
UE::TransformConstraintUtil::FConstraintsInteractionCache::~FConstraintsInteractionCache()
```

AST · строки 264–268

```
266 Вызывает Reset()
267 Вызывает UnregisterNotifications()
```

<a id="sym-1394119"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::Reset

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 270 · function

```
void UE::TransformConstraintUtil::FConstraintsInteractionCache::Reset()
```

AST · строки 270–274

```
272 Вызывает PerHandleConstraints.Reset()
273 Вызывает PerTargetConstraints.Reset()
```

<a id="sym-1394120"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::RegisterNotifications

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 276 · function

```
void UE::TransformConstraintUtil::FConstraintsInteractionCache::RegisterNotifications()
```

AST · строки 276–289

```
278 Если (!ConstraintsNotificationHandle.IsValid())
280   Записывает в ConstraintsNotificationHandle значение FConstraintsManagerController::GetNotifyDelegate().AddLambda([this](EConstraintsManagerNotifyType InNotifyType, UObject* InObject) { if (InNotifyType == EConstraintsManagerNotifyType::GraphUpdated) { Reset(); } })
```

<a id="sym-1394121"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::RegisterNotifications::__anon8bd73f100502

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 282 · function

```
UE::TransformConstraintUtil::FConstraintsInteractionCache::RegisterNotifications::__anon8bd73f100502(EConstraintsManagerNotifyType InNotifyType, UObject* InObject)
```

Лямбда AST · строки 282–287

```
281 Захват лямбды — [this]
283 Если (InNotifyType == EConstraintsManagerNotifyType::GraphUpdated)
285   Вызывает Reset()
```

<a id="sym-1394122"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::UnregisterNotifications

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 291 · function

```
void UE::TransformConstraintUtil::FConstraintsInteractionCache::UnregisterNotifications()
```

AST · строки 291–298

```
293 Если (ConstraintsNotificationHandle.IsValid())
295   Вызывает FConstraintsManagerController::GetNotifyDelegate().Remove(ConstraintsNotificationHandle)
296   Вызывает ConstraintsNotificationHandle.Reset()
```

<a id="sym-1394123"></a>

## UE::TransformConstraintUtil::CreateHandleForSceneComponent

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 300 · function

```
UTransformableComponentHandle * UE::TransformConstraintUtil::CreateHandleForSceneComponent(USceneComponent * InSceneComponent,const FName & InSocketName)
```

AST · строки 300–312

```
302 Объявляет — UTransformableComponentHandle* ComponentHandle = nullptr;
303 Если (InSceneComponent)
305   Записывает в ComponentHandle значение NewObject<UTransformableComponentHandle>(GetTransientPackage(), NAME_None, RF_Transactional)
306   Записывает в ComponentHandle->Component значение InSceneComponent
307   Записывает в ComponentHandle->SocketName значение InSocketName
308   Вызывает InSceneComponent->SetMobility(EComponentMobility::Movable)
309   Вызывает ComponentHandle->RegisterDelegates()
311 Возвращает ComponentHandle
```

<a id="sym-1394124"></a>

## UE::TransformConstraintUtil::GetParentConstraints

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 314 · function

```
void UE::TransformConstraintUtil::GetParentConstraints(UWorld * InWorld,const AActor * InChild,TArray<TWeakObjectPtr<UTickableConstraint>> & OutConstraints)
```

AST · строки 314–330

```
316 Если (!InWorld || !InChild)
318   Завершает вызов без значения
321 Объявляет — const uint32 ChildHash = Private::GetHandleHash(InChild);
322 Если (ChildHash == 0)
324   Завершает вызов без значения
327 Объявляет — static constexpr bool bSorted = true;
328 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(InWorld);
329 Вызывает OutConstraints.Append(Controller.GetParentConstraints(ChildHash, bSorted))
```

<a id="sym-1394125"></a>

## UE::TransformConstraintUtil::CreateFromType

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 332 · function

```
UTickableTransformConstraint * UE::TransformConstraintUtil::CreateFromType(UWorld * InWorld,const ETransformConstraintType InType,const bool bUseDefault)
```

AST · строки 332–382

```
334 Если (!InWorld)
336   Объявляет — const FText Notification = NSLOCTEXT("TransformConstraintUtil", "CreateFromType_NoWorld", "Cannot create a new constraint in a null world.");
338   Вызывает Private::NotifyError(Notification)
339   Возвращает nullptr
342 Объявляет — const UEnum* ETransformConstraintTypeEnum = StaticEnum<ETransformConstraintType>();
343 Если (!ETransformConstraintTypeEnum->IsValidEnumValue(static_cast<int64>(InType)))
345   Объявляет — const FText Notification = FText::Format( NSLOCTEXT("TransformConstraintUtil", "CreateFromType_UnknownType", "Cannot create a new constraint with unknown type '{0}'."), FText::AsNumber(static_cast<int32>(InType)));
348   Вызывает Private::NotifyError(Notification)
349   Возвращает nullptr
354 Объявляет — const FString ConstraintTypeStr = ETransformConstraintTypeEnum->GetNameStringByValue((uint8)InType);
355 Объявляет — const FName BaseName(*FString::Printf(TEXT("%sConstraint"), *ConstraintTypeStr));
357 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(InWorld);
358 Объявляет — UTickableTransformConstraint* Constraint = nullptr;
360 Выбор ветви — switch (InType)
362   Ветка ETransformConstraintType::Translation
363     Записывает в Constraint значение Controller.AllocateConstraintT<UTickableTranslationConstraint>(BaseName, bUseDefault)
364     Выходит из ближайшего цикла или switch — break;
365   Ветка ETransformConstraintType::Rotation
366     Записывает в Constraint значение Controller.AllocateConstraintT<UTickableRotationConstraint>(BaseName, bUseDefault)
367     Выходит из ближайшего цикла или switch — break;
368   Ветка ETransformConstraintType::Scale
369     Записывает в Constraint значение Controller.AllocateConstraintT<UTickableScaleConstraint>(BaseName, bUseDefault)
370     Выходит из ближайшего цикла или switch — break;
371   Ветка ETransformConstraintType::Parent
372     Записывает в Constraint значение Controller.AllocateConstraintT<UTickableParentConstraint>(BaseName, bUseDefault)
373     Выходит из ближайшего цикла или switch — break;
374   Ветка ETransformConstraintType::LookAt
375     Записывает в Constraint значение Controller.AllocateConstraintT<UTickableLookAtConstraint>(BaseName, bUseDefault)
376     Выходит из ближайшего цикла или switch — break;
377   Ветка default
378     Вызывает ensure(false)
379     Выходит из ближайшего цикла или switch — break;
381 Возвращает Constraint
```

<a id="sym-1394126"></a>

## UE::TransformConstraintUtil::Private::HasConstraintDependencyWith

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 388 · function

```
bool UE::TransformConstraintUtil::Private::HasConstraintDependencyWith(UWorld * InWorld,const UTransformableHandle * InParentHandle,const UTransformableHandle * InChildHandle)
```

AST · строки 388–437

```
390 Если (!InWorld || !InParentHandle || !InChildHandle)
392   Возвращает false
395 Операция — using ConstraintPtr = TWeakObjectPtr<UTickableConstraint>;
396 Операция — using HandlePtr = TObjectPtr<UTransformableHandle>;
398 Объявляет — static constexpr bool bSorted = false;
399 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(InWorld);
400 Объявляет — const TArray<ConstraintPtr> Constraints = Controller.GetParentConstraints(InParentHandle->GetHash(), bSorted);
403 Объявляет — TArray< HandlePtr > ParentHandles;
404 Перебор — for (const ConstraintPtr& Constraint: Constraints)
406   Если (const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(Constraint.Get()))
408     Если (IsValid(TransformConstraint->ParentTRSHandle))
410       Вызывает ParentHandles.Add(TransformConstraint->ParentTRSHandle)
416 Объявляет — const uint32 ChildHash = InChildHandle->GetHash();
417 Объявляет — const bool bIsParentADependency = ParentHandles.ContainsByPredicate([ChildHash](const HandlePtr& InHandle) { return InHandle->GetHash() == ChildHash; });
422 Если (bIsParentADependency)
424   Возвращает true
428 Перебор — for (const HandlePtr& ParentHandle: ParentHandles)
430   Если (HasConstraintDependencyWith(InWorld, ParentHandle, InChildHandle))
432     Возвращает true
436 Возвращает false
```

<a id="sym-1394127"></a>

## UE::TransformConstraintUtil::Private::HasConstraintDependencyWith::__anon8bd73f100602

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 418 · function

```
UE::TransformConstraintUtil::Private::HasConstraintDependencyWith::__anon8bd73f100602(const HandlePtr& InHandle)
```

Лямбда AST · строки 418–420

```
417 Захват лямбды — [ChildHash]
419 Возвращает InHandle->GetHash() == ChildHash
```

<a id="sym-1394128"></a>

## UE::TransformConstraintUtil::Private::AreHandlesConstrainable

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 439 · function

```
bool UE::TransformConstraintUtil::Private::AreHandlesConstrainable(UWorld * InWorld,const UTransformableHandle * InParentHandle,const UTransformableHandle * InChildHandle)
```

AST · строки 439–480

```
441 Если (InChildHandle->GetHash() == InParentHandle->GetHash())
443   Объявляет — const FText Notification = NSLOCTEXT("TransformConstraintUtil", "AreHandlesConstrainable_SameObject", "Cannot create a constraint on itself.");
445   Вызывает NotifyError(Notification)
447   Возвращает false
451 Если (InParentHandle->HasDirectDependencyWith(*InChildHandle))
453   Ветка препроцессора — #if WITH_EDITOR
454     Объявляет — FFormatNamedArguments Args;
455     Вызывает Args.Add(TEXT("Parent"), FText::FromString(InParentHandle->GetLabel()))
456     Вызывает Args.Add(TEXT("Child"), FText::FromString(InChildHandle->GetLabel()))
457     Объявляет — const FText Notification = FText::Format(NSLOCTEXT("TransformConstraintUtil", "AreHandlesConstrainable_DirectDependency", "Cannot create a new constraint between '{Parent}' and '{Child}' as there is a direct dependency between them."), Args);
459     Вызывает NotifyError(Notification)
461   Возвращает false
465 Если (HasConstraintDependencyWith(InWorld, InParentHandle, InChildHandle))
467   Ветка препроцессора — #if WITH_EDITOR
468     Объявляет — FFormatNamedArguments Args;
469     Вызывает Args.Add(TEXT("Parent"), FText::FromString(InParentHandle->GetLabel()))
470     Вызывает Args.Add(TEXT("Child"), FText::FromString(InChildHandle->GetLabel()))
472     Объявляет — const FText Notification = FText::Format(NSLOCTEXT("TransformConstraintUtil", "AreHandlesConstrainable_IndirectDependency", "Cannot create a new constraint between '{Parent}' and '{Child}' as there is an indirect dependency between them."), Args);
474     Вызывает NotifyError(Notification)
476   Возвращает false
479 Возвращает true
```

<a id="sym-1394129"></a>

## UE::TransformConstraintUtil::CreateAndAddFromObjects

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 484 · function

```
UTickableTransformConstraint * UE::TransformConstraintUtil::CreateAndAddFromObjects(UWorld * InWorld,UObject * InParent,const FName & InParentSocketName,UObject * InChild,const FName & InChildSocketName,const ETransformConstraintType InType,const bool bMaintainOffset,const bool bUseDefault,const TFunction<void ()> & InValidDependencyFunction)
```

AST · строки 484–537

```
494 Если (!InWorld || !InParent || !InChild)
496   Объявляет — const FText Notification = NSLOCTEXT("TransformConstraintUtil", "CreateAndAddFromObjects_SanityCheck", "Cannot create a new constraint with invalid world on handles.");
498   Вызывает Private::NotifyError(Notification)
499   Возвращает nullptr
502 Объявляет — UTransformableHandle* ParentHandle = Private::GetHandle(InParent, InParentSocketName);
503 Если (!ParentHandle)
505   Возвращает nullptr
508 Объявляет — UTransformableHandle* ChildHandle = Private::GetHandle(InChild, InChildSocketName);
509 Если (!ChildHandle)
511   Возвращает nullptr
514 Объявляет — const bool bCanConstrain = Private::AreHandlesConstrainable(InWorld, ParentHandle, ChildHandle);
515 Если (!bCanConstrain)
517   Вызывает ChildHandle->MarkAsGarbage()
518   Вызывает ParentHandle->MarkAsGarbage()
519   Возвращает nullptr
522 Если (InValidDependencyFunction)
524   Вызывает InValidDependencyFunction()
527 Объявляет — UTickableTransformConstraint* Constraint = CreateFromType(InWorld, InType, bUseDefault);
528 Если (Constraint && (ParentHandle->IsValid() && ChildHandle->IsValid()))
530   Если (AddConstraint(InWorld, ParentHandle, ChildHandle, Constraint, bMaintainOffset, bUseDefault) == false)
532     Вызывает Constraint->MarkAsGarbage()
533     Записывает в Constraint значение nullptr
536 Возвращает Constraint
```

<a id="sym-1394130"></a>

## UE::TransformConstraintUtil::AddConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 539 · function

```
bool UE::TransformConstraintUtil::AddConstraint(UWorld * InWorld,UTransformableHandle * InParentHandle,UTransformableHandle * InChildHandle,UTickableTransformConstraint * InNewConstraint,const bool bMaintainOffset,const bool bUseDefault)
```

AST · строки 539–598

```
542 Объявляет — const bool bIsValidParent = InParentHandle && InParentHandle->IsValid();
543 Объявляет — const bool bIsValidChild = InChildHandle && InChildHandle->IsValid();
545 Если (!bIsValidParent || !bIsValidChild)
547   Объявляет — const FText Notification = NSLOCTEXT("TransformConstraintUtil", "AreHandlesConstrainable_InvalidHandles", "Cannot create a new constraint between invalid handle(s).");
549   Вызывает Private::NotifyError(Notification)
551   Возвращает false
554 Если (InNewConstraint == nullptr)
556   Объявляет — const FText Notification = NSLOCTEXT("TransformConstraintUtil", "AreHandlesConstrainable_InvalidConstraint", "Cannot add a null constraint.");
558   Вызывает Private::NotifyError(Notification)
560   Возвращает false
564 Записывает в InNewConstraint->ParentTRSHandle значение InParentHandle
565 Записывает в InNewConstraint->ChildTRSHandle значение InChildHandle
568 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(InWorld);
569 Объявляет — const bool bConstraintAdded = Controller.AddConstraint(InNewConstraint);
571 Если (!bConstraintAdded)
573   Записывает в InNewConstraint->ParentTRSHandle значение nullptr
574   Записывает в InNewConstraint->ChildTRSHandle значение nullptr
575   Возвращает false
578 Объявляет — bool bSetup = !bUseDefault;
579 Если (bUseDefault)
581   Если (UTickableTransformConstraint* CDO = InNewConstraint->GetClass()->GetDefaultObject<UTickableTransformConstraint>())
583     Записывает в bSetup значение CDO->bUseCurrentOffset
586 Иначе
588   Записывает в InNewConstraint->bMaintainOffset значение bMaintainOffset
591 Если (bSetup)
593   Вызывает InNewConstraint->Setup()
595 Вызывает InNewConstraint->InitConstraint(InWorld)
597 Возвращает true
```

<a id="sym-1394131"></a>

## UE::TransformConstraintUtil::UpdateTransformBasedOnConstraint

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 600 · function

```
void UE::TransformConstraintUtil::UpdateTransformBasedOnConstraint(FTransform & InOutCurrentTransform,const USceneComponent * InSceneComponent)
```

AST · строки 600–619

```
602 Если (AActor* Actor = InSceneComponent->GetTypedOuter<AActor>())
604   Объявляет — TArray< TWeakObjectPtr<UTickableConstraint> > Constraints;
605   Вызывает GetParentConstraints(InSceneComponent->GetWorld(), Actor, Constraints)
607   Объявляет — const int32 LastActiveIndex = GetLastActiveConstraintIndex(Constraints);
608   Если (Constraints.IsValidIndex(LastActiveIndex))
611     Объявляет — const FTransform WorldTransform = InSceneComponent->GetSocketTransform(InSceneComponent->GetAttachSocketName());
612     Объявляет — const TOptional<FTransform> RelativeTransform = GetConstraintsRelativeTransform(Constraints, InOutCurrentTransform, WorldTransform);
613     Если (RelativeTransform)
615       Записывает в InOutCurrentTransform значение *RelativeTransform
```

<a id="sym-1394132"></a>

## UE::TransformConstraintUtil::ComputeRelativeTransform

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 621 · function

```
FTransform UE::TransformConstraintUtil::ComputeRelativeTransform(const FTransform & InChildLocal,const FTransform & InChildWorld,const FTransform & InSpaceWorld,const UTickableTransformConstraint * InConstraint)
```

AST · строки 621–717

```
624 Если (!InConstraint)
626   Возвращает InChildWorld.GetRelativeTransform(InSpaceWorld)
629 Объявляет — const ETransformConstraintType ConstraintType = static_cast<ETransformConstraintType>(InConstraint->GetType());
630 Выбор ветви — switch (ConstraintType)
632   Ветка ETransformConstraintType::Translation
634     Объявляет — FTransform RelativeTransform = InChildLocal;
635     Объявляет — FVector RelativeTranslation = InChildWorld.GetLocation() - InSpaceWorld.GetLocation();
636     Если (const UTickableTranslationConstraint* TranslationConstraint = Cast<UTickableTranslationConstraint>(InConstraint))
638       Вызывает TranslationConstraint->AxisFilter.FilterVector(RelativeTranslation, InChildLocal.GetTranslation())
640     Вызывает RelativeTransform.SetLocation(RelativeTranslation)
641     Возвращает RelativeTransform
643   Ветка ETransformConstraintType::Rotation
645     Объявляет — FTransform RelativeTransform = InChildLocal;
646     Объявляет — FQuat RelativeRotation = InSpaceWorld.GetRotation().Inverse() * InChildWorld.GetRotation();
647     Вызывает RelativeRotation.Normalize()
648     Если (const UTickableRotationConstraint* RotationConstraint = Cast<UTickableRotationConstraint>(InConstraint))
650       Вызывает RotationConstraint->AxisFilter.FilterQuat(RelativeRotation, InChildLocal.GetRotation())
652     Вызывает RelativeTransform.SetRotation(RelativeRotation)
653     Возвращает RelativeTransform
655   Ветка ETransformConstraintType::Scale
657     Объявляет — FTransform RelativeTransform = InChildLocal;
658     Объявляет — const FVector SpaceScale = InSpaceWorld.GetScale3D();
659     Объявляет — FVector RelativeScale = InChildWorld.GetScale3D();
660     Записывает в RelativeScale[0] значение FMath::Abs(SpaceScale[0]) > KINDA_SMALL_NUMBER ? RelativeScale[0] / SpaceScale[0] : 0.f
661     Записывает в RelativeScale[1] значение FMath::Abs(SpaceScale[1]) > KINDA_SMALL_NUMBER ? RelativeScale[1] / SpaceScale[1] : 0.f
662     Записывает в RelativeScale[2] значение FMath::Abs(SpaceScale[2]) > KINDA_SMALL_NUMBER ? RelativeScale[2] / SpaceScale[2] : 0.f
663     Если (const UTickableScaleConstraint* ScaleConstraint = Cast<UTickableScaleConstraint>(InConstraint))
665       Вызывает ScaleConstraint->AxisFilter.FilterVector(RelativeScale, InChildLocal.GetScale3D())
667     Вызывает RelativeTransform.SetScale3D(RelativeScale)
668     Возвращает RelativeTransform
670   Ветка ETransformConstraintType::Parent
672     Объявляет — const UTickableParentConstraint* ParentConstraint = Cast<UTickableParentConstraint>(InConstraint);
673     Объявляет — const bool bScale = ParentConstraint ? ParentConstraint->IsScalingEnabled() : true;
675     Объявляет — FTransform ChildTransform = InChildWorld;
676     Если (!bScale)
678       Вызывает ChildTransform.RemoveScaling()
681     Объявляет — FTransform RelativeTransform = ChildTransform.GetRelativeTransform(InSpaceWorld);
683     Если (ParentConstraint && !ParentConstraint->TransformFilter.TranslationFilter.HasNoEffect())
685       Объявляет — FVector RelativeLocation = RelativeTransform.GetLocation();
686       Вызывает ParentConstraint->TransformFilter.TranslationFilter.FilterVector(RelativeLocation, InChildLocal.GetLocation())
687       Вызывает RelativeTransform.SetLocation(RelativeLocation)
690     Если (ParentConstraint && !ParentConstraint->TransformFilter.RotationFilter.HasNoEffect())
692       Объявляет — FQuat RelativeRotation = RelativeTransform.GetRotation();
693       Вызывает ParentConstraint->TransformFilter.RotationFilter.FilterQuat(RelativeRotation, InChildLocal.GetRotation())
694       Вызывает RelativeTransform.SetRotation(RelativeRotation)
697     Если (ParentConstraint && !ParentConstraint->TransformFilter.ScaleFilter.HasNoEffect())
699       Объявляет — FVector RelativeScale = RelativeTransform.GetScale3D();
700       Вызывает ParentConstraint->TransformFilter.ScaleFilter.FilterVector(RelativeScale, InChildLocal.GetScale3D())
701       Вызывает RelativeTransform.SetScale3D(RelativeScale)
704     Если (!bScale)
706       Вызывает RelativeTransform.SetScale3D(InChildLocal.GetScale3D())
708     Возвращает RelativeTransform
710   Ветка ETransformConstraintType::LookAt
711     Возвращает InChildLocal
712   Ветка default
713     Выходит из ближайшего цикла или switch — break;
716 Возвращает InChildWorld.GetRelativeTransform(InSpaceWorld)
```

<a id="sym-1394133"></a>

## UE::TransformConstraintUtil::GetRelativeTransform

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 719 · function

```
TOptional<FTransform> UE::TransformConstraintUtil::GetRelativeTransform(UWorld * InWorld,const uint32 InHandleHash)
```

AST · строки 719–748

```
721 Если (!InWorld || InHandleHash <= 0)
723   Возвращает TOptional<FTransform>()
726 Объявляет — static constexpr bool bSorted = true;
727 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(InWorld);
729 Объявляет — const TArray< TWeakObjectPtr<UTickableConstraint> > Constraints = Controller.GetParentConstraints(InHandleHash, bSorted);
730 Если (Constraints.IsEmpty())
732   Возвращает TOptional<FTransform>()
736 Объявляет — const int32 LastActiveIndex = GetLastActiveConstraintIndex(Constraints);
737 Если (!Constraints.IsValidIndex(LastActiveIndex))
739   Возвращает TOptional<FTransform>()
743 Объявляет — const UTickableTransformConstraint* Constraint = Cast<UTickableTransformConstraint>(Constraints[LastActiveIndex].Get());
744 Объявляет — const FTransform ChildLocal = Constraint->GetChildLocalTransform();
745 Объявляет — const FTransform ChildGlobal = Constraint->GetChildGlobalTransform();
747 Возвращает GetConstraintsRelativeTransform(Constraints, ChildLocal, ChildGlobal)
```

<a id="sym-1394134"></a>

## UE::TransformConstraintUtil::GetConstraintsRelativeTransform

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 750 · function

```
TOptional<FTransform> UE::TransformConstraintUtil::GetConstraintsRelativeTransform(const TArray<TWeakObjectPtr<UTickableConstraint>> & InConstraints,const FTransform & InChildLocal,const FTransform & InChildWorld)
```

AST · строки 750–820

```
754 Если (InConstraints.IsEmpty())
756   Возвращает TOptional<FTransform>()
760 Объявляет — const int32 LastActiveIndex = GetLastActiveConstraintIndex(InConstraints);
761 Если (!InConstraints.IsValidIndex(LastActiveIndex))
763   Возвращает TOptional<FTransform>()
768 Объявляет — const UTickableTransformConstraint* Constraint = Cast<UTickableTransformConstraint>(InConstraints[LastActiveIndex].Get());
769 Если (EnumHasAllFlags(Constraint->GetChannelsToKey(), EMovieSceneTransformChannel::AllTransform))
771   Объявляет — const FTransform ParentGlobal = Constraint->GetParentGlobalTransform();
772   Возвращает ComputeRelativeTransform(InChildLocal, InChildWorld, ParentGlobal, Constraint)
776 Операция — using ConstraintPtr = TWeakObjectPtr<UTickableConstraint>;
777 Объявляет — auto GetLastSubTransformIndex = [InConstraints](const EMovieSceneTransformChannel& InChannel) { return InConstraints.FindLastByPredicate([InChannel](const ConstraintPtr& InConstraint) { if (const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(InConstraint.Get())) { const bool bHasChannelFlag = EnumHasAllFlags(TransformConstraint->GetChannelsToKey(), InChannel); return InConstraint->IsFullyActive() && TransformConstraint->bDynamicOffset && bHasChannelFlag; } return false; }); };
791 Объявляет — static constexpr EMovieSceneTransformChannel SubChannels[3] = { EMovieSceneTransformChannel::Translation, EMovieSceneTransformChannel::Rotation, EMovieSceneTransformChannel::Scale };
794 Объявляет — TArray<int32> SubTransformIndices;
795 Цикл — for (int32 Index = 0; Index < 3; Index++)
797   Объявляет — const int32 LastSubIndex = GetLastSubTransformIndex(SubChannels[Index]);
798   Если (InConstraints.IsValidIndex(LastSubIndex))
800     Вызывает SubTransformIndices.AddUnique(LastSubIndex)
803 Вызывает SubTransformIndices.Sort()
806 Если (SubTransformIndices.IsEmpty())
808   Возвращает TOptional<FTransform>()
812 Объявляет — FTransform ChildLocal = InChildLocal;
813 Перебор — for (const int32 SubConstraintIndex: SubTransformIndices)
815   Объявляет — const UTickableTransformConstraint* SubConstraint = Cast<UTickableTransformConstraint>(InConstraints[SubConstraintIndex].Get());
816   Объявляет — const FTransform ParentGlobal = SubConstraint->GetParentGlobalTransform();
817   Записывает в ChildLocal значение ComputeRelativeTransform(ChildLocal, InChildWorld, ParentGlobal, SubConstraint)
819 Возвращает ChildLocal
```

<a id="sym-1394135"></a>

## UE::TransformConstraintUtil::GetConstraintsRelativeTransform::__anon8bd73f100702

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 778 · function

```
UE::TransformConstraintUtil::GetConstraintsRelativeTransform::__anon8bd73f100702(const EMovieSceneTransformChannel& InChannel)
```

Лямбда AST · строки 778–788

```
777 Захват лямбды — [InConstraints]
779 Возвращает InConstraints.FindLastByPredicate([InChannel](const ConstraintPtr& InConstraint) { if (const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(InConstraint.Get())) { const bool bHasChannelFlag = EnumHasAllFlags(TransformConstraint->GetChannelsToKey(), InChannel); return InConstraint->IsFullyActive() && TransformConstraint->bDynamicOffset && bHasChannelFlag; } return false; })
```

<a id="sym-1394136"></a>

## UE::TransformConstraintUtil::GetConstraintsRelativeTransform::__anon8bd73f100702::__anon8bd73f100802

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 780 · function

```
UE::TransformConstraintUtil::GetConstraintsRelativeTransform::__anon8bd73f100702::__anon8bd73f100802(const ConstraintPtr& InConstraint)
```

Лямбда AST · строки 780–787

```
779 Захват лямбды — [InChannel]
781 Если (const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(InConstraint.Get()))
783   Объявляет — const bool bHasChannelFlag = EnumHasAllFlags(TransformConstraint->GetChannelsToKey(), InChannel);
784   Возвращает InConstraint->IsFullyActive() && TransformConstraint->bDynamicOffset && bHasChannelFlag
786 Возвращает false
```

<a id="sym-1394137"></a>

## UE::TransformConstraintUtil::GetLastActiveConstraintIndex

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 822 · function

```
int32 UE::TransformConstraintUtil::GetLastActiveConstraintIndex(const TArray<TWeakObjectPtr<UTickableConstraint>> & InConstraints)
```

AST · строки 822–832

```
824 Возвращает InConstraints.FindLastByPredicate([](const TWeakObjectPtr<UTickableConstraint>& InConstraint) { if (const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(InConstraint.Get())) { return InConstraint->Active && TransformConstraint->bDynamicOffset; } return false; })
```

<a id="sym-1394138"></a>

## UE::TransformConstraintUtil::GetLastActiveConstraintIndex::__anon8bd73f100902

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 825 · function

```
UE::TransformConstraintUtil::GetLastActiveConstraintIndex::__anon8bd73f100902(const TWeakObjectPtr<UTickableConstraint>& InConstraint)
```

Лямбда AST · строки 825–831

```
824 Захват лямбды — []
826 Если (const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(InConstraint.Get()))
828   Возвращает InConstraint->Active && TransformConstraint->bDynamicOffset
830 Возвращает false
```

<a id="sym-1394139"></a>

## UE::TransformConstraintUtil::GetChildrenConstraints

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 834 · function

```
void UE::TransformConstraintUtil::GetChildrenConstraints(UWorld * World,const UTickableTransformConstraint * InConstraint,TArray<TWeakObjectPtr<UTickableConstraint>> & OutConstraints,const bool bIncludeTarget)
```

AST · строки 834–921

```
838 Если (!InConstraint || !InConstraint->IsValid())
841   Завершает вызов без значения
844 Объявляет — const UTransformableHandle* Handle = InConstraint->ChildTRSHandle.Get();
846 Операция — using ConstraintPtr = TWeakObjectPtr<UTickableConstraint>;
850 Объявляет — const uint32 ParentHash = Handle->GetHash();
851 Объявляет — const UObject* ParentTarget = Handle->GetTarget().Get();
852 Объявляет — auto Predicate = [InConstraint, Handle, ParentHash, bIncludeTarget, ParentTarget, World](const ConstraintPtr& Constraint) { const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(Constraint.Get()); if (!TransformConstraint || TransformConstraint == InConstraint) { return false; } if (TransformConstraint->ParentTRSHandle) { const UTransformableHandle* OtherParentHandle = TransformConstraint->ParentTRSHandle; if (OtherParentHandle->GetHash() == ParentHash) { return true; } if (bIncludeTarget && ParentTarget) { const UObject* Target = OtherParentHandle->GetTarget().Get(); if (Target == ParentTarget) { // check direct dependencies to avoid evaluation order issues if (Handle->HasDirectDependencyWith(*OtherParentHandle)) { return false; } // check constraints dependencies to avoid cycles if (Private::HasConstraintDependencyWith(World, OtherParentHandle, Handle)) { return false; } // check TransformConstraint's ChildHandle
					if (const UTransformableHandle* OtherChildHandle = TransformConstraint->ChildTRSHandle)
					{
						const UTransformableHandle* ParentHandle = InConstraint->ParentTRSHandle.Get();
						
						// if TransformConstraint's child is InConstraint's parent then avoid cycles if (OtherChildHandle->GetHash() == ParentHandle->GetHash()) { return false; } // check dependencies with OtherChildHandle to avoid cycles const FHandleDependencyChecker Checker(World); if (Checker.HasDependency(*ParentHandle, *OtherChildHandle)) { return false; } // check dependencies with OtherParentHandle to avoid cycles if (Checker.HasDependency(*ParentHandle, *OtherParentHandle)) { return false; } } return true; } } } return false; };
918 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World);
919 Объявляет — const TArray<ConstraintPtr> FilteredConstraints = Controller.GetConstraintsByPredicate(Predicate);
920 Вызывает OutConstraints.Append(FilteredConstraints)
```

<a id="sym-1394140"></a>

## UE::TransformConstraintUtil::GetChildrenConstraints::__anon8bd73f100a02

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 853 · function

```
UE::TransformConstraintUtil::GetChildrenConstraints::__anon8bd73f100a02(const ConstraintPtr& Constraint)
```

Лямбда AST · строки 853–916

```
852 Захват лямбды — [InConstraint, Handle, ParentHash, bIncludeTarget, ParentTarget, World]
854 Объявляет — const UTickableTransformConstraint* TransformConstraint = Cast<UTickableTransformConstraint>(Constraint.Get());
855 Если (!TransformConstraint || TransformConstraint == InConstraint)
857   Возвращает false
860 Если (TransformConstraint->ParentTRSHandle)
862   Объявляет — const UTransformableHandle* OtherParentHandle = TransformConstraint->ParentTRSHandle;
863   Если (OtherParentHandle->GetHash() == ParentHash)
865     Возвращает true
868   Если (bIncludeTarget && ParentTarget)
870     Объявляет — const UObject* Target = OtherParentHandle->GetTarget().Get();
871     Если (Target == ParentTarget)
874       Если (Handle->HasDirectDependencyWith(*OtherParentHandle))
876         Возвращает false
880       Если (Private::HasConstraintDependencyWith(World, OtherParentHandle, Handle))
882         Возвращает false
886       Если (const UTransformableHandle* OtherChildHandle = TransformConstraint->ChildTRSHandle)
888         Объявляет — const UTransformableHandle* ParentHandle = InConstraint->ParentTRSHandle.Get();
891         Если (OtherChildHandle->GetHash() == ParentHandle->GetHash())
893           Возвращает false
897         Объявляет — const FHandleDependencyChecker Checker(World);
898         Если (Checker.HasDependency(*ParentHandle, *OtherChildHandle))
900           Возвращает false
904         Если (Checker.HasDependency(*ParentHandle, *OtherParentHandle))
906           Возвращает false
910       Возвращает true
915 Возвращает false
```

<a id="sym-1394141"></a>

## UE::TransformConstraintUtil::GetConfig

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformConstraintUtil.cpp, строка 923 · function

```
UTickableTransformConstraint * UE::TransformConstraintUtil::GetConfig(const UClass * InConstraintClass)
```

AST · строки 923–927

```
925 Объявляет — UConstraintSubsystem* Subsystem = UConstraintSubsystem::Get();
926 Возвращает Subsystem && InConstraintClass ? Cast<UTickableTransformConstraint>(Subsystem->GetConfig(InConstraintClass)) : nullptr
```

<a id="sym-1394142"></a>

## UTransformableHandle::~UTransformableHandle

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 23 · function

```
UTransformableHandle::~UTransformableHandle()
```

Передаёт управление OnHandleModified.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает OnHandleModified.Clear()
```

<a id="sym-1394143"></a>

## UTransformableHandle::HandleModified

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 28 · function

```
UTransformableHandle::FHandleModifiedEvent & UTransformableHandle::HandleModified()
```

Границы Ctags · строки 28–31

```
30 Возвращает OnHandleModified
```

<a id="sym-1394144"></a>

## UTransformableHandle::Notify

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 33 · function

```
void UTransformableHandle::Notify(EHandleEvent InEvent,const bool bPreTickTarget) const
```

AST · строки 33–45

```
35 Если (!bNotifying && OnHandleModified.IsBound())
37   Объявляет — TGuardValue<bool> ReentrantGuardSelf(bNotifying, true);
38   Если (bPreTickTarget)
40     Вызывает TickTarget()
43   Вызывает OnHandleModified.Broadcast(const_cast<UTransformableHandle*>(this), InEvent)
```

<a id="sym-1394145"></a>

## UTransformableHandle::HasBoundObjects

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 47 · function

```
bool UTransformableHandle::HasBoundObjects() const
```

Возвращает результат ConstraintBindingID.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает ConstraintBindingID.IsValid()
```

<a id="sym-1394146"></a>

## UTransformableHandle::OnBindingIDsUpdated

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 52 · function

```
void UTransformableHandle::OnBindingIDsUpdated(const TMap<UE::MovieScene::FFixedObjectBindingID,UE::MovieScene::FFixedObjectBindingID> & OldFixedToNewFixedMap,FMovieSceneSequenceID LocalSequenceID,TSharedRef<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 52–65

```
54 Если (ConstraintBindingID.IsValid())
56   Объявляет — UE::MovieScene::FFixedObjectBindingID FixedBindingID = ConstraintBindingID.ResolveToFixed(LocalSequenceID, SharedPlaybackState);
57   Если (OldFixedToNewFixedMap.Contains(FixedBindingID))
59     Вызывает Modify()
61     Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = SharedPlaybackState->GetHierarchy();
62     Записывает в ConstraintBindingID значение OldFixedToNewFixedMap[FixedBindingID].ConvertToRelative(LocalSequenceID, Hierarchy)
```

<a id="sym-1394147"></a>

## UTransformableHandle::PreEvaluate

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 67 · function

```
void UTransformableHandle::PreEvaluate(const bool bTick) const
```

AST · строки 67–73

```
69 Если (bTick)
71   Вызывает TickTarget()
```

<a id="sym-1394148"></a>

## UTransformableComponentHandle::~UTransformableComponentHandle

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 79 · function

```
UTransformableComponentHandle::~UTransformableComponentHandle()
```

Передаёт управление UnregisterDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает UnregisterDelegates()
```

<a id="sym-1394149"></a>

## UTransformableComponentHandle::PostLoad

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 84 · function

```
void UTransformableComponentHandle::PostLoad()
```

AST · строки 84–88

```
86 Вызывает Super::PostLoad()
87 Вызывает RegisterDelegates()
```

<a id="sym-1394150"></a>

## UTransformableComponentHandle::IsValid

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 90 · function

```
bool UTransformableComponentHandle::IsValid(const bool bDeepCheck) const
```

Возвращает результат Component.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает Component.IsValid()
```

<a id="sym-1394151"></a>

## UTransformableComponentHandle::TickTarget

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 96 · function

```
void UTransformableComponentHandle::TickTarget() const
```

AST · строки 96–114

```
98 Если (!Component.IsValid())
100   Завершает вызов без значения
103 Если (TransformableHandleUtils::SkipTicking())
105   Если (SocketName != NAME_None)
107     Вызывает TransformableHandleUtils::EvaluateComponent(Component.Get())
110 Иначе
112   Вызывает TransformableHandleUtils::TickDependantComponents(Component.Get())
```

<a id="sym-1394152"></a>

## UTransformableComponentHandle::PreEvaluate

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 116 · function

```
void UTransformableComponentHandle::PreEvaluate(const bool bTickSkeletalMeshes) const
```

AST · строки 116–130

```
118 Если (!Component.IsValid())
120   Завершает вызов без значения
123 Если (TransformableHandleUtils::SkipTicking())
125   Если (SocketName != NAME_None)
127     Вызывает TransformableHandleUtils::EvaluateComponent(Component.Get())
```

<a id="sym-1394153"></a>

## UTransformableComponentHandle::SetGlobalTransform

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 132 · function

```
void UTransformableComponentHandle::SetGlobalTransform(const FTransform & InGlobal) const
```

AST · строки 132–155

```
134 Если (Component.IsValid())
136   Объявляет — const FVector OldScale = GetGlobalTransform().GetScale3D();
137   Объявляет — const FVector NewScale = InGlobal.GetScale3D();
138   Объявляет — const bool bMarkRenderDirty = FMath::Sign(OldScale[0]) != FMath::Sign(NewScale[0]) || FMath::Sign(OldScale[1]) != FMath::Sign(NewScale[1]) || FMath::Sign(OldScale[2]) != FMath::Sign(NewScale[2]);
143   Вызывает Component->SetWorldTransform(InGlobal)
145   Если (Component->GetWorld())
147     Вызывает FConstraintsManagerController::OnSceneComponentConstrained().Broadcast(Component.Get())
150   Если (bMarkRenderDirty)
152     Вызывает Component->MarkRenderStateDirty()
```

<a id="sym-1394154"></a>

## UTransformableComponentHandle::SetLocalTransform

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 157 · function

```
void UTransformableComponentHandle::SetLocalTransform(const FTransform & InLocal) const
```

AST · строки 157–167

```
159 Если (Component.IsValid())
161   Вызывает Component->SetRelativeTransform(InLocal)
162   Если (Component->GetWorld())
164     Вызывает FConstraintsManagerController::OnSceneComponentConstrained().Broadcast(Component.Get())
```

<a id="sym-1394155"></a>

## UTransformableComponentHandle::GetLocalTransform

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 169 · function

```
FTransform UTransformableComponentHandle::GetLocalTransform() const
```

AST · строки 169–172

```
171 Возвращает Component.IsValid() ? Component->GetRelativeTransform() : FTransform::Identity
```

<a id="sym-1394156"></a>

## UTransformableComponentHandle::GetGlobalTransform

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 174 · function

```
FTransform UTransformableComponentHandle::GetGlobalTransform() const
```

AST · строки 174–195

```
176 Объявляет — USceneComponent* SceneComponent = Component.Get();
177 Если (!SceneComponent)
179   Возвращает FTransform::Identity
182 Если (TransformableHandleUtils::SkipTicking())
184   Объявляет — constexpr bool bValidForTransforms = true;
185   Объявляет — const UE::Anim::FAnimationEvaluator& AnimationEvaluator = TransformableHandleUtils::EvaluateComponent(SceneComponent);
186   Если (AnimationEvaluator.IsValid(bValidForTransforms))
188     Возвращает AnimationEvaluator.GetGlobalTransform(SocketName)
191   Возвращает TransformableHandleUtils::EvaluateGlobalTransform(SceneComponent, SocketName)
194 Возвращает Component.IsValid() ? Component->GetSocketTransform(SocketName) : FTransform::Identity
```

<a id="sym-1394157"></a>

## UTransformableComponentHandle::GetPrerequisiteObject

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 197 · function

```
UObject * UTransformableComponentHandle::GetPrerequisiteObject() const
```

Возвращает результат Component.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает Component.Get()
```

<a id="sym-1394158"></a>

## UTransformableComponentHandle::GetTickFunction

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 202 · function

```
FTickFunction * UTransformableComponentHandle::GetTickFunction() const
```

AST · строки 202–205

```
204 Возвращает Component.IsValid() ? &Component->PrimaryComponentTick : nullptr
```

<a id="sym-1394159"></a>

## UTransformableComponentHandle::GetHash

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 207 · function

```
uint32 UTransformableComponentHandle::GetHash() const
```

AST · строки 207–210

```
209 Возвращает Component.IsValid() ? GetTypeHash(Component.Get()) : 0
```

<a id="sym-1394160"></a>

## UTransformableComponentHandle::GetTarget

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 212 · function

```
TWeakObjectPtr<UObject> UTransformableComponentHandle::GetTarget() const
```

AST · строки 212–215

```
214 Возвращает Component
```

<a id="sym-1394161"></a>

## UTransformableComponentHandle::HasDirectDependencyWith

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 217 · function

```
bool UTransformableComponentHandle::HasDirectDependencyWith(const UTransformableHandle & InOther) const
```

AST · строки 217–239

```
219 Объявляет — const uint32 OtherHash = InOther.GetHash();
220 Если (OtherHash == 0)
222   Возвращает false
225 Если (Component.IsValid())
228   Цикл — for (const USceneComponent* Comp=Component->GetAttachParent(); Comp!=nullptr; Comp=Comp->GetAttachParent() )
230     Объявляет — const uint32 AttachParentHash = GetTypeHash(Comp);
231     Если (AttachParentHash == OtherHash)
233       Возвращает true
238 Возвращает false
```

<a id="sym-1394162"></a>

## __anon2d39bd0d0111::LookForPrimaryPrerequisite

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 244 · function

```
FTickPrerequisite __anon2d39bd0d0111::LookForPrimaryPrerequisite(USceneComponent * Component,const bool bAllowThis)
```

AST · строки 244–305

```
246 Объявляет — static const FTickPrerequisite DummyPrerex;
248 Если (!Component)
250   Возвращает DummyPrerex
253 Объявляет — auto IsValidTickFunction = [](const FTickFunction* InTickFunction) { if (InTickFunction) { return (InTickFunction->bCanEverTick || InTickFunction->IsTickFunctionRegistered()); }; return false; };
264 Если (IsValidTickFunction(&Component->PrimaryComponentTick) && bAllowThis)
266   Возвращает FTickPrerequisite(Component, Component->PrimaryComponentTick)
270 Если (UWorld* World = Component->GetWorld())
272   Объявляет — static constexpr bool bSorted = true;
274   Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World);
275   Объявляет — const TArray<TWeakObjectPtr<UTickableConstraint>> ParentConstraints = Controller.GetParentConstraints(GetTypeHash(Component), bSorted);
278   Цикл — for (int Index = ParentConstraints.Num()-1; Index >= 0; Index--)
280     Если (UTickableConstraint* Constraint = ParentConstraints[Index].Get())
282       Если (IsValidTickFunction(&Constraint->GetTickFunction(World)))
284         Возвращает FTickPrerequisite(Constraint, Constraint->GetTickFunction(World))
291 Если (USceneComponent* Parent = Component->GetAttachParent())
293   Объявляет — FTickFunction& ParentTickFunction = Parent->PrimaryComponentTick;
294   Если (IsValidTickFunction(&ParentTickFunction))
296     Возвращает FTickPrerequisite(Parent, ParentTickFunction)
300   Объявляет — constexpr bool bAllowTickFromParent = true;
301   Возвращает LookForPrimaryPrerequisite(Parent, bAllowTickFromParent)
304 Возвращает DummyPrerex
```

<a id="sym-1394163"></a>

## __anon2d39bd0d0111::LookForPrimaryPrerequisite::__anon2d39bd0d0202

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 254 · function

```
__anon2d39bd0d0111::LookForPrimaryPrerequisite::__anon2d39bd0d0202(const FTickFunction* InTickFunction)
```

Лямбда AST · строки 254–261

```
253 Захват лямбды — []
255 Если (InTickFunction)
257   Возвращает (InTickFunction->bCanEverTick || InTickFunction->IsTickFunctionRegistered())
258 Операция — ;
260 Возвращает false
```

<a id="sym-1394164"></a>

## UTransformableComponentHandle::GetPrimaryPrerequisite

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 309 · function

```
FTickPrerequisite UTransformableComponentHandle::GetPrimaryPrerequisite(const bool bAllowThis) const
```

AST · строки 309–318

```
311 Если (Component.IsValid())
313   Возвращает LookForPrimaryPrerequisite(Component.Get(), bAllowThis)
316 Объявляет — static const FTickPrerequisite DummyPrerex;
317 Возвращает DummyPrerex
```

<a id="sym-1394165"></a>

## UTransformableComponentHandle::UnregisterDelegates

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 320 · function

```
void UTransformableComponentHandle::UnregisterDelegates() const
```

AST · строки 320–331

```
322 Ветка препроцессора — #if WITH_EDITOR
323   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
324   Если (GEngine)
326     Вызывает GEngine->OnActorMoving().RemoveAll(this)
329   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
```

<a id="sym-1394166"></a>

## UTransformableComponentHandle::RegisterDelegates

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 333 · function

```
void UTransformableComponentHandle::RegisterDelegates()
```

AST · строки 333–351

```
335 Вызывает UnregisterDelegates()
337 Ветка препроцессора — #if WITH_EDITOR
338   Если (GEngine)
341     Если (!GEngine->OnActorMoving().IsBoundToObject(&GetEvaluationBinding()))
343       Вызывает GEngine->OnActorMoving().AddRaw(&GetEvaluationBinding(), &FComponentEvaluationGraphBinding::OnActorMoving)
346     Вызывает GEngine->OnActorMoving().AddUObject(this, &UTransformableComponentHandle::OnActorMoving)
348   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddUObject(this, &UTransformableComponentHandle::OnPostPropertyChanged)
349   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddUObject(this, &UTransformableComponentHandle::OnObjectsReplaced)
```

<a id="sym-1394167"></a>

## UTransformableComponentHandle::OnActorMoving

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 354 · function

```
void UTransformableComponentHandle::OnActorMoving(AActor * InActor)
```

AST · строки 354–370

```
356 Если (!Component.IsValid())
358   Завершает вызов без значения
361 Объявляет — const TInlineComponentArray<USceneComponent*> Components(InActor);
362 Если (!Components.Contains(Component))
364   Завершает вызов без значения
367 Записывает в GetEvaluationBinding().bPendingFlush значение true
369 Вызывает Notify(EHandleEvent::GlobalTransformUpdated)
```

<a id="sym-1394168"></a>

## UTransformableComponentHandle::OnPostPropertyChanged

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 372 · function

```
void UTransformableComponentHandle::OnPostPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 372–417

```
376 Если (!Component.IsValid())
378   Завершает вызов без значения
381 Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(InObject);
382 Если (!SceneComponent)
384   Если (const AActor* Actor = Cast<AActor>(InObject))
386     Объявляет — const TInlineComponentArray<USceneComponent*> Components(Actor);
387     Объявляет — const int32 Index = Components.IndexOfByKey(Component.Get());
388     Если (Index != INDEX_NONE)
390       Записывает в SceneComponent значение Components[Index]
395 Если (SceneComponent != Component)
397   Завершает вызов без значения
400 Объявляет — const FProperty* MemberProperty = InPropertyChangedEvent.MemberProperty;
401 Если (!MemberProperty)
403   Завершает вызов без значения
406 Объявляет — const FName MemberPropertyName = MemberProperty->GetFName();
407 Объявляет — const bool bTransformationChanged = (MemberPropertyName == USceneComponent::GetRelativeLocationPropertyName() || MemberPropertyName == USceneComponent::GetRelativeRotationPropertyName() || MemberPropertyName == USceneComponent::GetRelativeScale3DPropertyName());
411 Если (!bTransformationChanged)
413   Завершает вызов без значения
416 Вызывает Notify(EHandleEvent::GlobalTransformUpdated)
```

<a id="sym-1394169"></a>

## UTransformableComponentHandle::OnObjectsReplaced

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 419 · function

```
void UTransformableComponentHandle::OnObjectsReplaced(const TMap<UObject *,UObject * > & InOldToNewInstances)
```

AST · строки 419–433

```
424 Объявляет — static constexpr bool bEvenIfPendingKill = true;
425 Если (UObject* NewObject = InOldToNewInstances.FindRef(Component.Get(bEvenIfPendingKill)))
427   Если (USceneComponent* NewSceneComponent= Cast<USceneComponent>(NewObject))
429     Записывает в Component значение NewSceneComponent
430     Вызывает RegisterDelegates()
```

<a id="sym-1394170"></a>

## UTransformableComponentHandle::GetFloatChannels

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 436 · function

```
TArrayView<FMovieSceneFloatChannel * > UTransformableComponentHandle::GetFloatChannels(const UMovieSceneSection * InSection) const
```

AST · строки 436–441

```
439 Объявляет — static const TArrayView<FMovieSceneFloatChannel*> EmptyChannelsView;
440 Возвращает EmptyChannelsView
```

<a id="sym-1394171"></a>

## UTransformableComponentHandle::GetDoubleChannels

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 443 · function

```
TArrayView<FMovieSceneDoubleChannel * > UTransformableComponentHandle::GetDoubleChannels(const UMovieSceneSection * InSection) const
```

AST · строки 443–451

```
445 Объявляет — static const TArrayView<FMovieSceneDoubleChannel*> EmptyChannelsView;
446 Если (InSection)
448   Возвращает InSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>()
450 Возвращает EmptyChannelsView
```

<a id="sym-1394172"></a>

## UTransformableComponentHandle::AddTransformKeys

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 453 · function

```
bool UTransformableComponentHandle::AddTransformKeys(const TArray<FFrameNumber> & Frames,const TArray<FTransform> & InLocalTransforms,const EMovieSceneTransformChannel & InChannels,const FFrameRate & InTickResolution,UMovieSceneSection * InTransformSection,const bool bLocal) const
```

AST · строки 453–605

```
462 Если (!InTransformSection)
464   Возвращает false
467 Объявляет — const int32 NumFrames = Frames.Num();
468 Объявляет — const int32 NumTransforms = InLocalTransforms.Num();
470 Объявляет — const bool bUpdateDefault = NumFrames == 0 && NumTransforms == 1;
471 Если (NumFrames == 0)
473   Если (!bUpdateDefault)
475     Возвращает false
478 Иначе
478   Если (NumTransforms != NumFrames)
480     Возвращает false
483 Объявляет — auto GetValue = [](const uint32 Index, const FVector& InLocation, const FRotator& InRotation, const FVector& InScale) { switch (Index) { case 0: return InLocation.X; case 1: return InLocation.Y; case 2: return InLocation.Z; case 3: return InRotation.Roll; case 4: return InRotation.Pitch; case 5: return InRotation.Yaw; case 6: return InScale.X; case 7: return InScale.Y; case 8: return InScale.Z; default: ensure(false); break; } return 0.0; };
512 Объявляет — const bool bKeyTranslation = EnumHasAllFlags(InChannels, EMovieSceneTransformChannel::Translation);
513 Объявляет — const bool bKeyRotation = EnumHasAllFlags(InChannels, EMovieSceneTransformChannel::Rotation);
514 Объявляет — const bool bKeyScale = EnumHasAllFlags(InChannels, EMovieSceneTransformChannel::Scale);
516 Объявляет — TArray<uint32> ChannelsIndexToKey;
517 Если (bKeyTranslation)
519   Вызывает ChannelsIndexToKey.Append({ 0,1,2 })
521 Если (bKeyRotation)
523   Вызывает ChannelsIndexToKey.Append({ 3,4,5 })
525 Если (bKeyScale)
527   Вызывает ChannelsIndexToKey.Append({ 6,7,8 })
530 Объявляет — const TArrayView<FMovieSceneDoubleChannel*> Channels = InTransformSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
534 Объявляет — const FTransform& LocalTransform0 = InLocalTransforms[0];
535 Объявляет — const FVector Location0 = LocalTransform0.GetLocation();
536 Объявляет — const FRotator Rotation0 = LocalTransform0.GetRotation().Rotator();
537 Объявляет — const FVector Scale3D0 = LocalTransform0.GetScale3D();
539 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < 9; ChannelIndex++)
541   Если (Channels.IsValidIndex(ChannelIndex))
543     Объявляет — FMovieSceneDoubleChannel* Channel = Channels[ChannelIndex];
544     Если (!Channel->GetDefault().IsSet() || (bUpdateDefault && Channel->GetNumKeys() == 0))
546       Объявляет — const double Value = GetValue(ChannelIndex, Location0, Rotation0, Scale3D0);
547       Вызывает Channel->SetDefault(Value)
552 Если (NumFrames > 0)
555   Цикл — for (int32 Index = 0; Index < Frames.Num(); ++Index)
557     Объявляет — const FFrameNumber& Frame = Frames[Index];
558     Объявляет — const FTransform& LocalTransform = InLocalTransforms[Index];
560     Объявляет — const FVector Location = LocalTransform.GetLocation();
561     Объявляет — const FRotator Rotation = LocalTransform.GetRotation().Rotator();
562     Объявляет — const FVector Scale3D = LocalTransform.GetScale3D();
564     Перебор — for (const int32 ChannelIndex : ChannelsIndexToKey)
566       Если (Channels.IsValidIndex(ChannelIndex))
568         Объявляет — const double Value = GetValue(ChannelIndex, Location, Rotation, Scale3D);
569         Объявляет — TMovieSceneChannelData<FMovieSceneDoubleValue> ChannelData = Channels[ChannelIndex]->GetData();
571         Объявляет — int32 ExistingIndex = ChannelData.FindKey(Frame);
572         Если (ExistingIndex != INDEX_NONE)
574           Объявляет — FMovieSceneDoubleValue& DoubleValue = ChannelData.GetValues()[ExistingIndex];
575           Записывает в DoubleValue.Value значение Value
577         Иначе
579           Объявляет — FMovieSceneDoubleValue NewKey(Value);
580           Объявляет — ERichCurveTangentWeightMode WeightedMode = RCTWM_WeightedNone;
581           Записывает в NewKey.InterpMode значение ERichCurveInterpMode::RCIM_Cubic
582           Записывает в NewKey.TangentMode значение ERichCurveTangentMode::RCTM_Auto
583           Записывает в NewKey.Tangent.ArriveTangent значение 0.0f
584           Записывает в NewKey.Tangent.LeaveTangent значение 0.0f
585           Записывает в NewKey.Tangent.TangentWeightMode значение WeightedMode
586           Записывает в NewKey.Tangent.ArriveTangentWeight значение 0.0f
587           Записывает в NewKey.Tangent.LeaveTangentWeight значение 0.0f
588           Вызывает ChannelData.AddKey(Frame, NewKey)
596   Перебор — for (const int32 ChannelIndex : ChannelsIndexToKey)
598     Если (Channels.IsValidIndex(ChannelIndex))
600       Вызывает Channels[ChannelIndex]->AutoSetTangents()
604 Возвращает true
```

<a id="sym-1394173"></a>

## UTransformableComponentHandle::AddTransformKeys::__anon2d39bd0d0302

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 484 · function

```
UTransformableComponentHandle::AddTransformKeys::__anon2d39bd0d0302(const uint32 Index, const FVector& InLocation, const FRotator& InRotation, const FVector& InScale)
```

Лямбда AST · строки 484–510

```
483 Захват лямбды — []
485 Выбор ветви — switch (Index)
487   Ветка 0
488     Возвращает InLocation.X
489   Ветка 1
490     Возвращает InLocation.Y
491   Ветка 2
492     Возвращает InLocation.Z
493   Ветка 3
494     Возвращает InRotation.Roll
495   Ветка 4
496     Возвращает InRotation.Pitch
497   Ветка 5
498     Возвращает InRotation.Yaw
499   Ветка 6
500     Возвращает InScale.X
501   Ветка 7
502     Возвращает InScale.Y
503   Ветка 8
504     Возвращает InScale.Z
505   Ветка default
506     Вызывает ensure(false)
507     Выходит из ближайшего цикла или switch — break;
509 Возвращает 0.0
```

<a id="sym-1394174"></a>

## UTransformableComponentHandle::ResolveBoundObjects

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 607 · function

```
void UTransformableComponentHandle::ResolveBoundObjects(FMovieSceneSequenceID LocalSequenceID,TSharedRef<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,UObject * SubObject)
```

AST · строки 607–642

```
611 Объявляет — static constexpr bool bEvenIfPendingKill = true;
612 Объявляет — const USceneComponent* ComponentEvenIfPendingKill = Component.Get(bEvenIfPendingKill);
614 Объявляет — auto ReplaceComponent = [this](USceneComponent* InNewComponent) { if (InNewComponent != Component) { Component = InNewComponent; RegisterDelegates(); } };
624 Если (auto BoundObjectsView = ConstraintBindingID.ResolveBoundObjects(LocalSequenceID, SharedPlaybackState); BoundObjectsView.Num() > 0)
626   Объявляет — const TWeakObjectPtr<>& ParentObject = BoundObjectsView[0];
627   Если (const AActor* Actor = Cast<AActor>(ParentObject.Get()))
629     Объявляет — const TInlineComponentArray<USceneComponent*> Components(Actor);
630     Объявляет — const int32 Index = Components.IndexOfByPredicate([this, ComponentEvenIfPendingKill](const USceneComponent* SubComponent) { return ComponentEvenIfPendingKill && (SubComponent->GetFName() == ComponentEvenIfPendingKill->GetFName()); });
635     Вызывает ReplaceComponent(Index != INDEX_NONE ? Components[Index] : Actor->GetRootComponent())
637   Иначе
637     Если (USceneComponent* Comp = Cast<USceneComponent>(ParentObject.Get()))
639       Вызывает ReplaceComponent(Comp)
```

<a id="sym-1394175"></a>

## UTransformableComponentHandle::ResolveBoundObjects::__anon2d39bd0d0402

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 615 · function

```
UTransformableComponentHandle::ResolveBoundObjects::__anon2d39bd0d0402(USceneComponent* InNewComponent)
```

Лямбда AST · строки 615–621

```
614 Захват лямбды — [this]
616 Если (InNewComponent != Component)
618   Записывает в Component значение InNewComponent
619   Вызывает RegisterDelegates()
```

<a id="sym-1394176"></a>

## UTransformableComponentHandle::ResolveBoundObjects::__anon2d39bd0d0502

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 631 · function

```
UTransformableComponentHandle::ResolveBoundObjects::__anon2d39bd0d0502(const USceneComponent* SubComponent)
```

Лямбда AST · строки 631–633

```
630 Захват лямбды — [this, ComponentEvenIfPendingKill]
632 Возвращает ComponentEvenIfPendingKill && (SubComponent->GetFName() == ComponentEvenIfPendingKill->GetFName())
```

<a id="sym-1394177"></a>

## UTransformableComponentHandle::Duplicate

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 644 · function

```
UTransformableHandle * UTransformableComponentHandle::Duplicate(UObject * NewOuter) const
```

AST · строки 644–650

```
646 Объявляет — UTransformableComponentHandle* HandleCopy = DuplicateObject<UTransformableComponentHandle>(this, NewOuter);
647 Записывает в HandleCopy->Component значение Component
648 Записывает в HandleCopy->SocketName значение SocketName
649 Возвращает HandleCopy
```

<a id="sym-1394178"></a>

## UTransformableComponentHandle::GetLabel

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 653 · function

```
FString UTransformableComponentHandle::GetLabel() const
```

AST · строки 653–671

```
655 Если (!Component.IsValid())
657   Если (SocketName != NAME_None)
659     Возвращает FString::Printf(TEXT("(invalid-component)/%s"), *SocketName.ToString())
661   Возвращает TEXT("(invalid-component)")
664 Если (SocketName != NAME_None)
666   Возвращает SocketName.ToString()
669 Объявляет — const AActor* Actor = Component->GetOwner();
670 Возвращает Actor ? Actor->GetActorLabel() : Component->GetName()
```

<a id="sym-1394179"></a>

## UTransformableComponentHandle::GetFullLabel

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 673 · function

```
FString UTransformableComponentHandle::GetFullLabel() const
```

AST · строки 673–693

```
675 Если (!Component.IsValid())
677   Если (SocketName != NAME_None)
679     Возвращает FString::Printf(TEXT("(invalid-component)/%s"), *SocketName.ToString())
681   Возвращает TEXT("(invalid-component)")
684 Объявляет — const AActor* Actor = Component->GetOwner();
685 Объявляет — const FString ComponentLabel = Actor ? Actor->GetActorLabel() : Component->GetName();
687 Если (SocketName == NAME_None)
689   Возвращает ComponentLabel
692 Возвращает FString::Printf(TEXT("%s/%s"), *ComponentLabel, *SocketName.ToString() )
```

<a id="sym-1394180"></a>

## UTransformableComponentHandle::GetEvaluationBinding

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 697 · function

```
FComponentEvaluationGraphBinding & UTransformableComponentHandle::GetEvaluationBinding()
```

Границы Ctags · строки 697–701

```
699 Объявляет — static FComponentEvaluationGraphBinding EvaluationBinding;
700 Возвращает EvaluationBinding
```

<a id="sym-1394181"></a>

## FComponentEvaluationGraphBinding::OnActorMoving

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandle.cpp, строка 703 · function

```
void FComponentEvaluationGraphBinding::OnActorMoving(AActor * InActor)
```

AST · строки 703–717

```
705 Если (!bPendingFlush)
707   Завершает вызов без значения
710 Если (UWorld* World = InActor ? InActor->GetWorld() : nullptr)
713   Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World);
714   Вызывает Controller.FlushEvaluationGraph()
716 Записывает в bPendingFlush значение false
```

<a id="sym-1394182"></a>

## TransformableHandleUtils::__anona98eeade0102

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandleUtils.cpp, строка 23 · function

```
TransformableHandleUtils::__anona98eeade0102(IConsoleVariable*)
```

Лямбда AST · строки 23–25

```
22 Захват лямбды — []
24 Записывает в SkeletalMeshTickingMode значение FMath::Clamp(SkeletalMeshTickingMode, 0, 2)
```

<a id="sym-1394183"></a>

## TransformableHandleUtils::__anona98eeade0202

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandleUtils.cpp, строка 33 · function

```
TransformableHandleUtils::__anona98eeade0202(IConsoleVariable*)
```

Лямбда AST · строки 33–36

```
32 Захват лямбды — []
34 Вызывает UE_LOGF(LogTemp, Warning, "Constraints' new evaluation scheme %ls", bNewEvaluation ? TEXT("enabled.") : TEXT("disabled."))
35 Записывает в SkeletalMeshTickingMode значение bNewEvaluation ? 0 : 2
```

<a id="sym-1394184"></a>

## TransformableHandleUtils::SkipTicking

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandleUtils.cpp, строка 39 · function

```
bool TransformableHandleUtils::SkipTicking()
```

AST · строки 39–42

```
41 Возвращает bNewEvaluation
```

<a id="sym-1394185"></a>

## TransformableHandleUtils::TickDependantComponents

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandleUtils.cpp, строка 44 · function

```
void TransformableHandleUtils::TickDependantComponents(USceneComponent * InComponent)
```

AST · строки 44–69

```
46 Если (SkeletalMeshTickingMode <= 0 || bNewEvaluation)
48   Завершает вызов без значения
51 Если (!InComponent)
53   Завершает вызов без значения
56 Если (SkeletalMeshTickingMode == 1)
58   Возвращает TickSkeletalMeshComponent(Cast<USkeletalMeshComponent>(InComponent))
61 Объявляет — static constexpr bool bIncludeFromChildActors = true;
63 Объявляет — const AActor* Parent = InComponent->GetOwner();
64 Цикл с условием — while (Parent)
66   Вызывает Parent->ForEachComponent<USkeletalMeshComponent>(bIncludeFromChildActors, &TickSkeletalMeshComponent)
67   Записывает в Parent значение Parent->GetAttachParentActor()
```

<a id="sym-1394186"></a>

## TransformableHandleUtils::TickSkeletalMeshComponent

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandleUtils.cpp, строка 71 · function

```
void TransformableHandleUtils::TickSkeletalMeshComponent(USkeletalMeshComponent * InSkeletalMeshComponent)
```

AST · строки 71–94

```
73 Если (!InSkeletalMeshComponent || bNewEvaluation)
75   Завершает вызов без значения
79 Если (InSkeletalMeshComponent->IsPostEvaluatingAnimation())
81   Завершает вызов без значения
84 Объявляет — static constexpr float DeltaTime = 0.03f;
85 Объявляет — static constexpr bool bNeedsValidRootMotion = false;
87 Вызывает InSkeletalMeshComponent->TickAnimation(DeltaTime, bNeedsValidRootMotion)
88 Вызывает InSkeletalMeshComponent->RefreshBoneTransforms()
89 Вызывает InSkeletalMeshComponent->RefreshFollowerComponents()
90 Вызывает InSkeletalMeshComponent->UpdateComponentToWorld()
91 Вызывает InSkeletalMeshComponent->FinalizeBoneTransform()
92 Вызывает InSkeletalMeshComponent->MarkRenderTransformDirty()
93 Вызывает InSkeletalMeshComponent->MarkRenderDynamicDataDirty()
```

<a id="sym-1394187"></a>

## TransformableHandleUtils::MarkComponentForEvaluation

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandleUtils.cpp, строка 96 · function

```
void TransformableHandleUtils::MarkComponentForEvaluation(const USceneComponent * InSceneComponent,const bool bRecursive)
```

AST · строки 96–115

```
98 Если (InSceneComponent)
100   Если (const USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(InSceneComponent))
102     Вызывает UE::Anim::FAnimationEvaluationCache::Get().MarkForEvaluation(SkeletalMeshComponent)
105   Если (bRecursive)
107     Объявляет — USceneComponent* Parent = InSceneComponent->GetAttachParent();
108     Цикл с условием — while (Parent)
110       Вызывает MarkComponentForEvaluation(Parent)
111       Записывает в Parent значение Parent->GetAttachParent()
```

<a id="sym-1394188"></a>

## TransformableHandleUtils::GetGlobalTransform

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandleUtils.cpp, строка 117 · function

```
FTransform TransformableHandleUtils::GetGlobalTransform(USceneComponent * InSceneComponent,const FName InSocketName)
```

Возвращает результат EvaluateGlobalTransform с аргументами InSceneComponent, InSocketName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает EvaluateGlobalTransform(InSceneComponent, InSocketName)
```

<a id="sym-1394189"></a>

## TransformableHandleUtils::EvaluateGlobalTransform

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandleUtils.cpp, строка 122 · function

```
FTransform TransformableHandleUtils::EvaluateGlobalTransform(USceneComponent * InSceneComponent,const FName InSocketName)
```

AST · строки 122–189

```
124 Если (!InSceneComponent)
126   Возвращает FTransform::Identity
129 Объявляет — constexpr bool bValidForTransforms = true;
130 Объявляет — const UE::Anim::FAnimationEvaluator& AnimationEvaluator = EvaluateComponent(InSceneComponent);
131 Если (AnimationEvaluator.IsValid(bValidForTransforms))
133   Возвращает AnimationEvaluator.GetGlobalTransform(InSocketName)
136 Если (!InSceneComponent->GetAttachParent())
138   Возвращает InSceneComponent->GetSocketTransform(InSocketName)
141 Объявляет — const bool bHasSkeletalMeshInHierarchy = [](const USceneComponent* Component) { while (Component) { if (Component->IsA<USkeletalMeshComponent>()) { return true; } Component = Component->GetAttachParent(); } return false; }(InSceneComponent);
154 Если (!bHasSkeletalMeshInHierarchy)
156   Возвращает InSceneComponent->GetSocketTransform(InSocketName)
159 Объявляет — FTransform Global = InSceneComponent->GetSocketTransform(InSocketName, RTS_Component) * InSceneComponent->GetRelativeTransform();
161 Объявляет — USceneComponent* Parent = InSceneComponent->GetAttachParent();
162 Объявляет — FName AttachSocket = InSceneComponent->GetAttachSocketName();
163 Цикл с условием — while (Parent)
165   Объявляет — USkeletalMeshComponent* ParentSkeletalMeshComponent = Cast<USkeletalMeshComponent>(Parent);
167   Объявляет — bool bFromEvaluator = false;
168   Если (ParentSkeletalMeshComponent && AttachSocket != NAME_None)
170     Объявляет — const UE::Anim::FAnimationEvaluator& ParentEvaluator = EvaluateComponent(ParentSkeletalMeshComponent);
171     Если (ParentEvaluator.IsValid(bValidForTransforms))
173       Записывает в Global значение Global * ParentEvaluator.GetRelativeTransform(AttachSocket)
174       Записывает в bFromEvaluator значение true
178   Если (!bFromEvaluator)
180     Объявляет — FTransform Socket = Parent->GetSocketTransform(AttachSocket, RTS_Component) * Parent->GetRelativeTransform();
181     Записывает в Global значение Global * Socket
184   Записывает в AttachSocket значение Parent->GetAttachSocketName()
185   Записывает в Parent значение Parent->GetAttachParent()
188 Возвращает Global
```

<a id="sym-1394190"></a>

## TransformableHandleUtils::EvaluateGlobalTransform::__anona98eeade0302

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandleUtils.cpp, строка 142 · function

```
TransformableHandleUtils::EvaluateGlobalTransform::__anona98eeade0302(const USceneComponent* Component)
```

Лямбда AST · строки 142–152

```
141 Захват лямбды — []
143 Цикл с условием — while (Component)
145   Если (Component->IsA<USkeletalMeshComponent>())
147     Возвращает true
149   Записывает в Component значение Component->GetAttachParent()
151 Возвращает false
```

<a id="sym-1394191"></a>

## TransformableHandleUtils::GetGlobalTransform

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandleUtils.cpp, строка 191 · function

```
FTransform TransformableHandleUtils::GetGlobalTransform(const USceneComponent * InSceneComponent,const FName InSocketName)
```

AST · строки 191–276

```
193 Объявляет — using namespace UE::Anim;
195 Если (!InSceneComponent)
197   Возвращает FTransform::Identity
200 Объявляет — const USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(InSceneComponent);
202 Объявляет — constexpr bool bValidForTransforms = true;
203 Объявляет — FAnimationEvaluationCache& EvaluationCache = FAnimationEvaluationCache::Get();
204 Объявляет — const FAnimationEvaluator& Evaluator = EvaluationCache.FindEvaluator(SkeletalMeshComponent);
205 Если (SkeletalMeshComponent && !Evaluator.IsValid(bValidForTransforms))
207   Возвращает InSceneComponent->GetSocketTransform(InSocketName)
210 Объявляет — const bool bShouldUseEvaluators = [&EvaluationCache, InSceneComponent]() { bool bUseEvaluators = false; const USceneComponent* Parent = InSceneComponent->GetAttachParent(); FName AttachSocket = InSceneComponent->GetAttachSocketName(); while (Parent) { const USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(Parent); if (SkeletalMeshComponent && AttachSocket != NAME_None) { constexpr bool bValidForTransforms = true; const FAnimationEvaluator& Evaluator = EvaluationCache.FindEvaluator(SkeletalMeshComponent); bUseEvaluators |= Evaluator.IsValid(bValidForTransforms); if (!bUseEvaluators) { return false; } } AttachSocket = Parent->GetAttachSocketName(); Parent = Parent->GetAttachParent(); } return bUseEvaluators; }();
238 Если (!bShouldUseEvaluators)
240   Возвращает InSceneComponent->GetSocketTransform(InSocketName)
243 Объявляет — FTransform Global = SkeletalMeshComponent && Evaluator.IsValid(bValidForTransforms) ? Evaluator.GetRelativeTransform(InSocketName) : InSceneComponent->GetSocketTransform(InSocketName, RTS_Component) * InSceneComponent->GetRelativeTransform();
247 Объявляет — const USceneComponent* Parent = InSceneComponent->GetAttachParent();
248 Объявляет — FName AttachSocket = InSceneComponent->GetAttachSocketName();
249 Цикл с условием — while (Parent)
251   Объявляет — const USkeletalMeshComponent* ParentSkeletalMeshComponent = Cast<USkeletalMeshComponent>(Parent);
253   Объявляет — bool bFromEvaluator = false;
254   Если (ParentSkeletalMeshComponent && AttachSocket != NAME_None)
256     Объявляет — const FAnimationEvaluator& ParentEvaluator = EvaluationCache.FindEvaluator(ParentSkeletalMeshComponent);
257     Если (!ParentEvaluator.IsValid(bValidForTransforms))
259       Возвращает InSceneComponent->GetSocketTransform(InSocketName)
261     Записывает в Global значение Global * ParentEvaluator.GetRelativeTransform(AttachSocket)
262     Записывает в bFromEvaluator значение true
265   Если (!bFromEvaluator)
267     Объявляет — FTransform Socket = Parent->GetSocketTransform(AttachSocket, RTS_Component) * Parent->GetRelativeTransform();
268     Записывает в Global значение Global * Socket
271   Записывает в AttachSocket значение Parent->GetAttachSocketName()
272   Записывает в Parent значение Parent->GetAttachParent()
275 Возвращает Global
```

<a id="sym-1394192"></a>

## TransformableHandleUtils::GetGlobalTransform::__anona98eeade0402

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandleUtils.cpp, строка 211 · function

```
TransformableHandleUtils::GetGlobalTransform::__anona98eeade0402()
```

Лямбда AST · строки 211–236

```
210 Захват лямбды — [&EvaluationCache, InSceneComponent]
212 Объявляет — bool bUseEvaluators = false;
214 Объявляет — const USceneComponent* Parent = InSceneComponent->GetAttachParent();
215 Объявляет — FName AttachSocket = InSceneComponent->GetAttachSocketName();
217 Цикл с условием — while (Parent)
219   Объявляет — const USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(Parent);
220   Если (SkeletalMeshComponent && AttachSocket != NAME_None)
222     Объявляет — constexpr bool bValidForTransforms = true;
223     Объявляет — const FAnimationEvaluator& Evaluator = EvaluationCache.FindEvaluator(SkeletalMeshComponent);
224     Обновляет bUseEvaluators операцией |= с Evaluator.IsValid(bValidForTransforms)
225     Если (!bUseEvaluators)
227       Возвращает false
231   Записывает в AttachSocket значение Parent->GetAttachSocketName()
232   Записывает в Parent значение Parent->GetAttachParent()
235 Возвращает bUseEvaluators
```

<a id="sym-1394193"></a>

## TransformableHandleUtils::EvaluateComponent

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandleUtils.cpp, строка 278 · function

```
const UE::Anim::FAnimationEvaluator & TransformableHandleUtils::EvaluateComponent(USceneComponent * InSceneComponent)
```

Границы Ctags · строки 278–287

```
280 Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(InSceneComponent))
282   Возвращает UE::Anim::FAnimationEvaluationCache::Get().GetEvaluator(SkeletalMeshComponent)
285 Объявляет — static const UE::Anim::FAnimationEvaluator Invalid(nullptr);
286 Возвращает Invalid
```

<a id="sym-1394194"></a>

## TransformableHandleUtils::EvaluateComponent

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableHandleUtils.cpp, строка 289 · function

```
const UE::Anim::FAnimationEvaluator & TransformableHandleUtils::EvaluateComponent(USceneComponent * InSceneComponent,const UE::Anim::FAnimationEvaluationTask & InTask)
```

Границы Ctags · строки 289–298

```
291 Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(InSceneComponent))
293   Возвращает UE::Anim::FAnimationEvaluationCache::Get().GetEvaluator(SkeletalMeshComponent, InTask)
296 Объявляет — static const UE::Anim::FAnimationEvaluator Invalid(nullptr);
297 Возвращает Invalid
```

<a id="sym-1394195"></a>

## FTransformableRegistry::~FTransformableRegistry

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableRegistry.cpp, строка 11 · prototype

```
FTransformableRegistry::~FTransformableRegistry()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1394196"></a>

## FTransformableRegistry::Get

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableRegistry.cpp, строка 13 · function

```
FTransformableRegistry & FTransformableRegistry::Get()
```

Границы Ctags · строки 13–17

```
15 Объявляет — static FTransformableRegistry Singleton;
16 Возвращает Singleton
```

<a id="sym-1394197"></a>

## FTransformableRegistry::Register

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableRegistry.cpp, строка 19 · function

```
void FTransformableRegistry::Register(UClass * InClass,CreateHandleFuncT InHandleFunc,GetHashFuncT InHashFunc)
```

AST · строки 19–23

```
21 Объявляет — const FTransformableInfo Info { InHandleFunc, InHashFunc};
22 Вызывает Transformables.Emplace(InClass, Info)
```

<a id="sym-1394198"></a>

## FTransformableRegistry::GetHashFunction

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableRegistry.cpp, строка 25 · function

```
FTransformableRegistry::GetHashFuncT FTransformableRegistry::GetHashFunction(const UClass * InClass) const
```

AST · строки 25–35

```
27 Если (InClass)
29   Если (const FTransformableInfo* Info = FindInfo(InClass))
31     Возвращает Info->GetHashFunc
34 Возвращает {}
```

<a id="sym-1394199"></a>

## FTransformableRegistry::GetCreateFunction

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableRegistry.cpp, строка 37 · function

```
FTransformableRegistry::CreateHandleFuncT FTransformableRegistry::GetCreateFunction(const UClass * InClass) const
```

AST · строки 37–47

```
39 Если (InClass)
41   Если (const FTransformableInfo* Info = FindInfo(InClass))
43     Возвращает Info->CreateHandleFunc
46 Возвращает {}
```

<a id="sym-1394200"></a>

## FTransformableRegistry::FindInfo

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableRegistry.cpp, строка 49 · function

```
const FTransformableRegistry::FTransformableInfo * FTransformableRegistry::FindInfo(const UClass * InClass) const
```

AST · строки 49–64

```
51 Если (!InClass)
53   Возвращает nullptr
57 Если (const FTransformableInfo* Info = Transformables.Find(InClass))
59   Возвращает Info
63 Возвращает FindInfo(InClass->GetSuperClass())
```

<a id="sym-1394201"></a>

## FTransformableRegistry::RegisterBaseObjects

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableRegistry.cpp, строка 66 · function

```
void FTransformableRegistry::RegisterBaseObjects()
```

AST · строки 66–108

```
69 Объявляет — auto CreateComponentHandle = [](UObject* InObject, const FName& InSocketName)->UTransformableHandle* { if (USceneComponent* Component = Cast<USceneComponent>(InObject)) { return UE::TransformConstraintUtil::CreateHandleForSceneComponent(Component, InSocketName); } return nullptr; };
78 Объявляет — auto GetComponentHash = [](const UObject* InObject, const FName&)->uint32 { if (const USceneComponent* Component = Cast<USceneComponent>(InObject)) { return GetTypeHash(Component); } return 0; };
87 Объявляет — auto CreateComponentHandleFromActor = [CreateComponentHandle](UObject* InObject, const FName& InSocketName)->UTransformableHandle* { if (const AActor* Actor = Cast<AActor>(InObject)) { return CreateComponentHandle(Actor->GetRootComponent(), InSocketName); } return nullptr; };
96 Объявляет — auto GetComponentHashFromActor = [GetComponentHash](const UObject* InObject, const FName& InSocketName)->uint32 { if (const AActor* Actor = Cast<AActor>(InObject)) { return GetComponentHash(Actor->GetRootComponent(), InSocketName); } return 0; };
105 Объявляет — FTransformableRegistry& Registry = Get();
106 Вызывает Registry.Register(USceneComponent::StaticClass(), CreateComponentHandle, GetComponentHash)
107 Вызывает Registry.Register(AActor::StaticClass(), CreateComponentHandleFromActor, GetComponentHashFromActor)
```

<a id="sym-1394202"></a>

## FTransformableRegistry::RegisterBaseObjects::__anon2434da1a0102

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableRegistry.cpp, строка 70 · function

```
UTransformableHandle * FTransformableRegistry::RegisterBaseObjects::__anon2434da1a0102(UObject* InObject, const FName& InSocketName)
```

Лямбда AST · строки 70–76

```
69 Захват лямбды — []
71 Если (USceneComponent* Component = Cast<USceneComponent>(InObject))
73   Возвращает UE::TransformConstraintUtil::CreateHandleForSceneComponent(Component, InSocketName)
75 Возвращает nullptr
```

<a id="sym-1394203"></a>

## FTransformableRegistry::RegisterBaseObjects::__anon2434da1a0202

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableRegistry.cpp, строка 79 · function

```
uint32 FTransformableRegistry::RegisterBaseObjects::__anon2434da1a0202(const UObject* InObject, const FName&)
```

Лямбда AST · строки 79–85

```
78 Захват лямбды — []
80 Если (const USceneComponent* Component = Cast<USceneComponent>(InObject))
82   Возвращает GetTypeHash(Component)
84 Возвращает 0
```

<a id="sym-1394204"></a>

## FTransformableRegistry::RegisterBaseObjects::__anon2434da1a0302

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableRegistry.cpp, строка 88 · function

```
UTransformableHandle * FTransformableRegistry::RegisterBaseObjects::__anon2434da1a0302(UObject* InObject, const FName& InSocketName)
```

Лямбда AST · строки 88–94

```
87 Захват лямбды — [CreateComponentHandle]
89 Если (const AActor* Actor = Cast<AActor>(InObject))
91   Возвращает CreateComponentHandle(Actor->GetRootComponent(), InSocketName)
93 Возвращает nullptr
```

<a id="sym-1394205"></a>

## FTransformableRegistry::RegisterBaseObjects::__anon2434da1a0402

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableRegistry.cpp, строка 97 · function

```
uint32 FTransformableRegistry::RegisterBaseObjects::__anon2434da1a0402(const UObject* InObject, const FName& InSocketName)
```

Лямбда AST · строки 97–103

```
96 Захват лямбды — [GetComponentHash]
98 Если (const AActor* Actor = Cast<AActor>(InObject))
100   Возвращает GetComponentHash(Actor->GetRootComponent(), InSocketName)
102 Возвращает 0
```

<a id="sym-1394206"></a>

## FTransformableRegistry::UnregisterAllObjects

Source/Runtime/Experimental/Animation/Constraints/Private/Transform/TransformableRegistry.cpp, строка 110 · function

```
void FTransformableRegistry::UnregisterAllObjects()
```

AST · строки 110–114

```
112 Объявляет — FTransformableRegistry& Registry = Get();
113 Вызывает Registry.Transformables.Reset()
```

<a id="sym-1394207"></a>

## FMovieSceneConstraintChannel::FMovieSceneConstraintChannel

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintChannel.h, строка 26 · function

```
FMovieSceneConstraintChannel::FMovieSceneConstraintChannel()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1394208"></a>

## FMovieSceneConstraintChannel::GetData

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintChannel.h, строка 33 · function

```
TMovieSceneChannelData<bool> FMovieSceneConstraintChannel::GetData()
```

AST · строки 33–36

```
35 Возвращает TMovieSceneChannelData<bool>(&Times, &Values, this, &KeyHandles)
```

<a id="sym-1394209"></a>

## FMovieSceneConstraintChannel::GetData

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintChannel.h, строка 43 · function

```
TMovieSceneChannelData<const bool> FMovieSceneConstraintChannel::GetData() const
```

Возвращает результат FMovieSceneBoolChannel::GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FMovieSceneBoolChannel::GetData()
```

<a id="sym-1394210"></a>

## FMovieSceneConstraintChannel::Evaluate

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintChannel.h, строка 55 · prototype

```
bool FMovieSceneConstraintChannel::Evaluate(FFrameTime InTime,bool & OutValue) const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393732)

Комментарий исходника

```
Evaluate this channel

@param InTime     The time to evaluate at
@param OutValue   A value to receive the result
@return true if the channel was evaluated successfully, false otherwise
```

<a id="sym-1394211"></a>

## FMovieSceneConstraintChannel::IsInfinite

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintChannel.h, строка 61 · prototype

```
bool FMovieSceneConstraintChannel::IsInfinite() const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393733)

Комментарий исходника

```
Checks whether this constraint channel is infinite
@return true if there are no keys and the default value is set to true.
```

<a id="sym-1394212"></a>

## FConstraintAndActiveChannel::FConstraintAndActiveChannel

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintChannel.h, строка 106 · function

```
GENERATED_USTRUCT_BODY () FConstraintAndActiveChannel::FConstraintAndActiveChannel()
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-1394213"></a>

## FConstraintAndActiveChannel::FConstraintAndActiveChannel

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintChannel.h, строка 107 · function

```
FConstraintAndActiveChannel::FConstraintAndActiveChannel(const TObjectPtr<UTickableConstraint> & InConstraint)
```

AST · строки 107–109

```
108 Инициализирует — : ConstraintCopyToSpawn(InConstraint)
109 Пустое тело функции.
```

<a id="sym-1394214"></a>

## FConstraintAndActiveChannel::GetConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintChannel.h, строка 110 · function

```
TObjectPtr<UTickableConstraint> FConstraintAndActiveChannel::GetConstraint() const
```

AST · строки 110–110

```
110 Возвращает ConstraintCopyToSpawn
```

<a id="sym-1394215"></a>

## FConstraintAndActiveChannel::SetConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintChannel.h, строка 111 · function

```
void FConstraintAndActiveChannel::SetConstraint(UTickableConstraint * InConstraint)
```

Выполняет присваивание ConstraintCopyToSpawn из InConstraint. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–111

```
111 Записывает в ConstraintCopyToSpawn значение InConstraint
```

<a id="sym-1394216"></a>

## AConstraintsActor::AConstraintsActor

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsActor.h, строка 22 · prototype

```
AConstraintsActor::AConstraintsActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393795)

Комментарий исходника

```
Sets default values for this actor's properties
```

<a id="sym-1394217"></a>

## AConstraintsActor::~AConstraintsActor

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsActor.h, строка 23 · prototype

```
AConstraintsActor::~AConstraintsActor()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393796)

<a id="sym-1394218"></a>

## AConstraintsActor::BeginDestroy

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsActor.h, строка 25 · prototype

```
void AConstraintsActor::BeginDestroy()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393797)

<a id="sym-1394219"></a>

## AConstraintsActor::Destroyed

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsActor.h, строка 26 · prototype

```
void AConstraintsActor::Destroyed()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393798)

<a id="sym-1394220"></a>

## AConstraintsActor::PostRegisterAllComponents

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsActor.h, строка 28 · prototype

```
void AConstraintsActor::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393801)

<a id="sym-1394221"></a>

## AConstraintsActor::PostEditUndo

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsActor.h, строка 31 · prototype

```
void AConstraintsActor::PostEditUndo()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393804)

<a id="sym-1394222"></a>

## AConstraintsActor::BeginPlay

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsActor.h, строка 36 · prototype

```
void AConstraintsActor::BeginPlay()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393799)

Комментарий исходника

```
Called when the game starts or when spawned
```

<a id="sym-1394223"></a>

## AConstraintsActor::Tick

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsActor.h, строка 40 · prototype

```
void AConstraintsActor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393800)

Комментарий исходника

```
Called every frame
```

<a id="sym-1394224"></a>

## AConstraintsActor::RegisterConstraintsTickFunctions

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsActor.h, строка 46 · prototype

```
void AConstraintsActor::RegisterConstraintsTickFunctions() const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393802)

<a id="sym-1394225"></a>

## FSequentialConstraintsEvaluator::FSequentialConstraintsEvaluator

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsEvaluation.h, строка 21 · prototype

```
FSequentialConstraintsEvaluator::FSequentialConstraintsEvaluator(USceneComponent * InInitialComponent=nullptr)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393807)

<a id="sym-1394226"></a>

## FSequentialConstraintsEvaluator::DoEvaluate

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsEvaluation.h, строка 22 · prototype

```
void FSequentialConstraintsEvaluator::DoEvaluate(UTickableConstraint * InConstraint,const FConstraintTickFunction * InConstraintTickFunction=nullptr)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393808)

<a id="sym-1394227"></a>

## UE::Anim::Constraints::UseFastEvaluation

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsEvaluation.h, строка 31 · prototype

```
bool UE::Anim::Constraints::UseFastEvaluation()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393805)

Комментарий исходника

```
Whether the fast sequential evaluation is enabled.
```

<a id="sym-1394228"></a>

## UE::Anim::Constraints::EvaluateConstraints

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsEvaluation.h, строка 34 · prototype

```
void UE_API UE::Anim::Constraints::EvaluateConstraints(TConstArrayView<TWeakObjectPtr<UTickableConstraint>> InConstraints)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393806)

Комментарий исходника

```
Evaluate all the constraints sequentially. this will use a faster evaluation scheme UseFastEvaluation() is true.
```

<a id="sym-1394229"></a>

## FConstraintsEvaluationGraph::FConstraintsEvaluationGraph

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsEvaluationGraph.h, строка 47 · function

```
FConstraintsEvaluationGraph::FConstraintsEvaluationGraph(const FConstraintsInWorld * InConstraintsInWorld)
```

AST · строки 47–49

```
48 Инициализирует — : ConstraintsInWorld(*InConstraintsInWorld)
49 Пустое тело функции.
```

<a id="sym-1394230"></a>

## FConstraintsEvaluationGraph::MarkForEvaluation

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsEvaluationGraph.h, строка 55 · prototype

```
void FConstraintsEvaluationGraph::MarkForEvaluation(const TWeakObjectPtr<UTickableConstraint> & InConstraint)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393820)

Комментарий исходника

```
Marks the constraint for evaluation. Note that it will only be evaluated after FlushPendingEvaluations has been called.
This makes it possible to tag several constraints and evaluate the graph only once.
```

<a id="sym-1394231"></a>

## FConstraintsEvaluationGraph::FlushPendingEvaluations

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsEvaluationGraph.h, строка 58 · prototype

```
void FConstraintsEvaluationGraph::FlushPendingEvaluations()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393813)

Комментарий исходника

```
Evaluates constraints marked for evaluation + their dependencies.
```

<a id="sym-1394232"></a>

## FConstraintsEvaluationGraph::InvalidateData

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsEvaluationGraph.h, строка 61 · prototype

```
void FConstraintsEvaluationGraph::InvalidateData()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393819)

Комментарий исходника

```
Invalidates internal data so that the graph will be rebuilt on request.
```

<a id="sym-1394233"></a>

## FConstraintsEvaluationGraph::Rebuild

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsEvaluationGraph.h, строка 64 · prototype

```
void FConstraintsEvaluationGraph::Rebuild()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393815)

Комментарий исходника

```
Rebuilds the full graph taking constraints tick dependencies into account.
```

<a id="sym-1394234"></a>

## FConstraintsEvaluationGraph::IsPendingEvaluation

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsEvaluationGraph.h, строка 67 · prototype

```
bool FConstraintsEvaluationGraph::IsPendingEvaluation() const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393817)

Комментарий исходника

```
Should the graph be evaluated ?
```

<a id="sym-1394235"></a>

## FConstraintsEvaluationGraph::GetSortedConstraints

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsEvaluationGraph.h, строка 70 · prototype

```
bool FConstraintsEvaluationGraph::GetSortedConstraints(TArray<TWeakObjectPtr<UTickableConstraint>> & OutConstraints)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393816)

Комментарий исходника

```
Get Sorted Constraints
```

<a id="sym-1394236"></a>

## FConstraintsEvaluationGraph::FConstraintsEvaluationGraph

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsEvaluationGraph.h, строка 82 · prototype

```
FConstraintsEvaluationGraph::FConstraintsEvaluationGraph(FConstraintsEvaluationGraph && InOther)
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1394237"></a>

## FConstraintsEvaluationGraph::FConstraintsEvaluationGraph

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsEvaluationGraph.h, строка 83 · prototype

```
FConstraintsEvaluationGraph::FConstraintsEvaluationGraph(const FConstraintsEvaluationGraph & InOther)
```

Явное объявление · строки 83–83

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1394238"></a>

## FConstraintsEvaluationGraph::operator =

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsEvaluationGraph.h, строка 84 · prototype

```
FConstraintsEvaluationGraph & FConstraintsEvaluationGraph::operator =(const FConstraintsEvaluationGraph & InOther)
```

Явное объявление · строки 84–84

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1394239"></a>

## FConstraintsEvaluationGraph::GetNode

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsEvaluationGraph.h, строка 87 · prototype

```
FConstraintNode & FConstraintsEvaluationGraph::GetNode(const TWeakObjectPtr<UTickableConstraint> & InConstraint)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393809)

Комментарий исходника

```
Get or create a new node in the graph that wraps that constraint.
```

<a id="sym-1394240"></a>

## FConstraintsEvaluationGraph::FindNode

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsEvaluationGraph.h, строка 90 · prototype

```
FConstraintNode * FConstraintsEvaluationGraph::FindNode(const TWeakObjectPtr<UTickableConstraint> & InConstraint)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393811)

Комментарий исходника

```
Returns the node wrapping that constraint if any.
```

<a id="sym-1394241"></a>

## FConstraintsEvaluationGraph::Evaluate

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsEvaluationGraph.h, строка 93 · prototype

```
void FConstraintsEvaluationGraph::Evaluate(FConstraintNode * InNode)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393818)

Комментарий исходника

```
Evaluates InNode if its tick function is enabled + evaluates its children recursively.
```

<a id="sym-1394242"></a>

## FConstraintsEvaluationGraph::Dump

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsEvaluationGraph.h, строка 96 · prototype

```
void FConstraintsEvaluationGraph::Dump() const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393822)

Комментарий исходника

```
Dumps the current state of the graph.
```

<a id="sym-1394243"></a>

## UE::Constraints::Graph::BuildGraph

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsEvaluationGraph.h, строка 121 · prototype

```
void UE::Constraints::Graph::BuildGraph(UWorld * InWorld,const TArrayView<const ConstraintPtr> & InConstraints,TArray<FConstraintNode> & OutNodes)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393838)

Комментарий исходника

```
Builds a directed graph from a constraints array using the tick prerequisites to define dependencies.
@param InWorld - The UWorld in which tick functions are registered.
@param InConstraints - An array of constraints.
@param OutNodes - A ordered data structure storing constraints' dependencies.
```

<a id="sym-1394244"></a>

## UE::Constraints::Graph::SortConstraints

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsEvaluationGraph.h, строка 127 · prototype

```
void UE::Constraints::Graph::SortConstraints(UWorld * InWorld,TArray<ConstraintPtr> & InOutConstraints)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393839)

Комментарий исходника

```
Sorts the constraint array by building a directed graph from it, using the tick prerequisites to define dependencies.
@param InWorld - The UWorld in which tick functions are registered.
@param InOutConstraints - An array of constraints that will be re-ordered from the constraints' dependencies.
```

<a id="sym-1394245"></a>

## FConstraintTickFunction::FConstraintTickFunction

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 28 · prototype

```
FConstraintTickFunction::FConstraintTickFunction()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393840)

<a id="sym-1394246"></a>

## FConstraintTickFunction::~FConstraintTickFunction

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 29 · prototype

```
FConstraintTickFunction::~FConstraintTickFunction()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393841)

<a id="sym-1394247"></a>

## FConstraintTickFunction::FConstraintTickFunction

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 31 · prototype

```
FConstraintTickFunction::FConstraintTickFunction(const FConstraintTickFunction & In)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393842)

<a id="sym-1394248"></a>

## FConstraintTickFunction::ExecuteTick

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 33 · prototype

```
void FConstraintTickFunction::ExecuteTick(float DeltaTime,ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393843)

Комментарий исходника

```
Begin FTickFunction Interface
```

<a id="sym-1394249"></a>

## FConstraintTickFunction::DiagnosticMessage

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 39 · prototype

```
FString FConstraintTickFunction::DiagnosticMessage()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393846)

<a id="sym-1394250"></a>

## FConstraintTickFunction::RegisterFunction

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 46 · prototype

```
void FConstraintTickFunction::RegisterFunction(ConstraintFunction InConstraint)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393844)

Комментарий исходника

```
Register a callable function. *
```

<a id="sym-1394251"></a>

## FConstraintTickFunction::EvaluateFunctions

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 49 · prototype

```
void FConstraintTickFunction::EvaluateFunctions() const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393845)

Комментарий исходника

```
Register a callable function. *
```

<a id="sym-1394252"></a>

## UTickableConstraint::UTickableConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 78 · function

```
UTickableConstraint::UTickableConstraint()
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1394253"></a>

## UTickableConstraint::~UTickableConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 79 · prototype

```
UTickableConstraint::~UTickableConstraint()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1394254"></a>

## UTickableConstraint::GetFunction

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 82 · prototype

```
FConstraintTickFunction::ConstraintFunction UTickableConstraint::GetFunction() const
```

Явное объявление · строки 82–82

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394255"></a>

## UTickableConstraint::Evaluate

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 85 · prototype

```
void UTickableConstraint::Evaluate(bool bTickHandlesAlso=false) const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393852)

Комментарий исходника

```
Evaluates the constraint in a context where it's mot done thru the ConstraintTick's tick function.
```

<a id="sym-1394256"></a>

## UTickableConstraint::IsValid

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 88 · prototype

```
bool UTickableConstraint::IsValid(const bool bDeepCheck=true) const
```

Явное объявление · строки 88–88

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394257"></a>

## UTickableConstraint::SetActive

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 90 · prototype

```
void UTickableConstraint::SetActive(const bool bIsActive)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393850)

Комментарий исходника

```
Sets the Active value and enable/disable the tick function.
```

<a id="sym-1394258"></a>

## UTickableConstraint::IsFullyActive

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 93 · prototype

```
bool UTickableConstraint::IsFullyActive() const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393851)

Комментарий исходника

```
Get whether or not it's fully active, it's set to active and all pieces are set up,e.g. objects really exist that are being constrainted
```

<a id="sym-1394259"></a>

## UTickableConstraint::HasBoundObjects

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 95 · prototype

```
bool UTickableConstraint::HasBoundObjects() const
```

Явное объявление · строки 95–95

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394260"></a>

## UTickableConstraint::ResolveBoundObjects

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 97 · prototype

```
void UTickableConstraint::ResolveBoundObjects(FMovieSceneSequenceID LocalSequenceID,TSharedRef<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,UObject * SubObject=nullptr)
```

Явное объявление · строки 97–97

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394261"></a>

## UTickableConstraint::GetTargetHash

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 100 · prototype

```
uint32 UTickableConstraint::GetTargetHash() const
```

Явное объявление · строки 100–100

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394262"></a>

## UTickableConstraint::ReferencesObject

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 102 · prototype

```
bool UTickableConstraint::ReferencesObject(TWeakObjectPtr<UObject> InObject) const
```

Явное объявление · строки 102–102

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394263"></a>

## UTickableConstraint::Duplicate

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 104 · prototype

```
UTickableConstraint * UTickableConstraint::Duplicate(UObject * NewOuter) const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393853)

Комментарий исходника

```
Create duplicate with new Outer
```

<a id="sym-1394264"></a>

## UTickableConstraint::InitConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 106 · prototype

```
void UTickableConstraint::InitConstraint(UWorld * InWorld)
```

Явное объявление · строки 106–106

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394265"></a>

## UTickableConstraint::TeardownConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 108 · prototype

```
void UTickableConstraint::TeardownConstraint(UWorld * InWorld)
```

Явное объявление · строки 108–108

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394266"></a>

## UTickableConstraint::AddedToWorld

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 110 · prototype

```
void UTickableConstraint::AddedToWorld(UWorld * InWorld)
```

Явное объявление · строки 110–110

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394267"></a>

## UTickableConstraint::GetTickFunction

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 113 · prototype

```
FConstraintTickFunction & UTickableConstraint::GetTickFunction(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393847)

Комментарий исходника

```
Get Tick function in that world
```

<a id="sym-1394268"></a>

## UTickableConstraint::GetTickFunction

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 114 · prototype

```
const FConstraintTickFunction & UTickableConstraint::GetTickFunction(const UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393848)

<a id="sym-1394269"></a>

## UTickableConstraint::FindTickFunction

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 117 · prototype

```
FConstraintTickFunction * UTickableConstraint::FindTickFunction(const UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393849)

Комментарий исходника

```
Returns the tick function registrered in the world's current level if any (assuming both world and current leve are valid)
```

<a id="sym-1394270"></a>

## UTickableConstraint::PostLoad

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 120 · prototype

```
void UTickableConstraint::PostLoad()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393855)

Комментарий исходника

```
UObject interface
```

<a id="sym-1394271"></a>

## UTickableConstraint::PostDuplicate

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 121 · prototype

```
void UTickableConstraint::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393854)

<a id="sym-1394272"></a>

## UTickableConstraint::PostInitProperties

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 122 · prototype

```
void UTickableConstraint::PostInitProperties()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393856)

<a id="sym-1394273"></a>

## UTickableConstraint::GetLabel

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 127 · prototype

```
FString UTickableConstraint::GetLabel() const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393857)

Комментарий исходника

```
Returns the constraint's label used for UI.
```

<a id="sym-1394274"></a>

## UTickableConstraint::GetFullLabel

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 128 · prototype

```
FString UTickableConstraint::GetFullLabel() const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393858)

<a id="sym-1394275"></a>

## UTickableConstraint::GetTypeLabel

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 131 · prototype

```
FString UTickableConstraint::GetTypeLabel() const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393859)

Комментарий исходника

```
Returns the constraint's type label used for UI.
```

<a id="sym-1394276"></a>

## UTickableConstraint::PostEditChangeProperty

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 134 · prototype

```
void UTickableConstraint::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393860)

Комментарий исходника

```
UObject editor only interface
```

<a id="sym-1394277"></a>

## UTickableConstraint::PostEditUndo

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 135 · prototype

```
void UTickableConstraint::PostEditUndo()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393861)

<a id="sym-1394278"></a>

## UConstraintsManager::DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 172 · prototype

```
UConstraintsManager::DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_TwoParams(FOnConstraintAdded,UConstraintsManager,OnConstraintAdded_BP,UConstraintsManager *,Mananger,UTickableConstraint *,Constraint)
```

[Одноимённые определения макроса](macros.md#macro-300)

Комментарий исходника

```
Dynamic blueprintable delegates for knowing when a constraints are added or deleted
```

<a id="sym-1394279"></a>

## UConstraintsManager::DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_ThreeParams

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 173 · prototype

```
UConstraintsManager::DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE_ThreeParams(FOnConstraintRemoved,UConstraintsManager,OnConstraintRemoved_BP,UConstraintsManager *,Mananger,UTickableConstraint *,Constraint,bool,bDoNotCompensate)
```

[Одноимённые определения макроса](macros.md#macro-299)

<a id="sym-1394280"></a>

## UConstraintsManager::UConstraintsManager

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 176 · prototype

```
UConstraintsManager::UConstraintsManager()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393862)

<a id="sym-1394281"></a>

## UConstraintsManager::~UConstraintsManager

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 177 · prototype

```
UConstraintsManager::~UConstraintsManager()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393863)

<a id="sym-1394282"></a>

## UConstraintsManager::PostLoad

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 180 · prototype

```
void UConstraintsManager::PostLoad()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393864)

Комментарий исходника

```
UObjects
```

<a id="sym-1394283"></a>

## UConstraintsManager::Init

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 182 · prototype

```
void UConstraintsManager::Init(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393868)

<a id="sym-1394284"></a>

## UConstraintsManager::Clear

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 183 · prototype

```
void UConstraintsManager::Clear(UWorld * World)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393873)

<a id="sym-1394285"></a>

## UConstraintsManager::RemoveStaticConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 185 · function

```
void UConstraintsManager::RemoveStaticConstraint(UTickableConstraint * InConstraint)
```

Передаёт управление Constraints.Remove с аргументами InConstraint. Сам вызов записан как отдельная инструкция.

AST · строки 185–185

```
185 Вызывает Constraints.Remove(InConstraint)
```

<a id="sym-1394286"></a>

## UConstraintsManager::IsStaticConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 186 · function

```
bool UConstraintsManager::IsStaticConstraint(UTickableConstraint * InConstraint) const
```

Возвращает результат Constraints.Contains с аргументами InConstraint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–186

```
186 Возвращает Constraints.Contains(InConstraint)
```

<a id="sym-1394287"></a>

## UConstraintsManager::Find

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 189 · prototype

```
UConstraintsManager * UConstraintsManager::Find(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393870)

Комментарий исходника

```
Find the existing Constraints Manager.
```

<a id="sym-1394288"></a>

## UConstraintsManager::Get

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 193 · prototype

```
UConstraintsManager * UConstraintsManager::Get(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393869)

Комментарий исходника

```
Get the existing Constraints Manager if existing or create a new one.
```

<a id="sym-1394289"></a>

## UConstraintsManager::OnActorDestroyed

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 210 · prototype

```
void UConstraintsManager::OnActorDestroyed(AActor * InActor)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393865)

<a id="sym-1394290"></a>

## UConstraintsManager::RegisterDelegates

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 212 · prototype

```
void UConstraintsManager::RegisterDelegates(UWorld * World)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393866)

<a id="sym-1394291"></a>

## UConstraintsManager::UnregisterDelegates

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 213 · prototype

```
void UConstraintsManager::UnregisterDelegates(UWorld * World)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393867)

<a id="sym-1394292"></a>

## UConstraintsManager::Dump

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 217 · prototype

```
void UConstraintsManager::Dump() const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393874)

Комментарий исходника

```
@todo document
```

<a id="sym-1394293"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 242 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FConstraintsManagerNotifyDelegate,EConstraintsManagerNotifyType,UObject *)
```

Явное объявление · строки 242–242

```
Объявляет многоадресный делегат. Аргументы объявления — (FConstraintsManagerNotifyDelegate,EConstraintsManagerNotifyType,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1394294"></a>

## FConstraintsManagerController::Get

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 251 · prototype

```
FConstraintsManagerController & FConstraintsManagerController::Get(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393878)

Комментарий исходника

```
Get and Set Controller acive in this world
```

<a id="sym-1394295"></a>

## FConstraintsManagerController::AllocateConstraintT

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 255 · prototype

```
TConstraint * FConstraintsManagerController::AllocateConstraintT(const FName & InBaseName,const bool bUseDefault=false) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394327)

Комментарий исходника

```
Allocates a new constraint with the constraints manager as the owner.
```

<a id="sym-1394296"></a>

## FConstraintsManagerController::AddConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 258 · prototype

```
bool FConstraintsManagerController::AddConstraint(UTickableConstraint * InConstraint) const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393887)

Комментарий исходника

```
Add this constraint to the manager
```

<a id="sym-1394297"></a>

## FConstraintsManagerController::AddConstraintFromCopy

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 261 · prototype

```
UTickableConstraint * FConstraintsManagerController::AddConstraintFromCopy(UTickableConstraint * CopyOfConstraint) const
```

Комментарий исходника

```
Make a copy of this constraint and add it to the manager, returns the copy mode if it was added
```

<a id="sym-1394298"></a>

## FConstraintsManagerController::GetConstraintIndex

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 264 · prototype

```
int32 FConstraintsManagerController::GetConstraintIndex(const FGuid & InGuid) const
```

Комментарий исходника

```
Get the index of the given constraint's ID.
```

<a id="sym-1394299"></a>

## FConstraintsManagerController::RemoveConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 267 · prototype

```
bool FConstraintsManagerController::RemoveConstraint(const int32 InConstraintIndex,bool bDoNotCompensate=false)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393893)

Комментарий исходника

```
Remove the constraint at the given index.
```

<a id="sym-1394300"></a>

## FConstraintsManagerController::RemoveConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 270 · prototype

```
bool FConstraintsManagerController::RemoveConstraint(UTickableConstraint * InConstraint,bool bDoNotCompensate=false)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393890)

Комментарий исходника

```
Remove constraint by ptr
```

<a id="sym-1394301"></a>

## FConstraintsManagerController::UnregisterConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 273 · prototype

```
bool FConstraintsManagerController::UnregisterConstraint(UTickableConstraint * InConstraint)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393892)

Комментарий исходника

```
Disable a constraint and remove it from the subsystem.
```

<a id="sym-1394302"></a>

## FConstraintsManagerController::RemoveAllConstraints

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 276 · prototype

```
bool FConstraintsManagerController::RemoveAllConstraints(bool bDoNotCompensate=false)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393910)

Комментарий исходника

```
Remove All Constraints
```

<a id="sym-1394303"></a>

## FConstraintsManagerController::GetConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 279 · prototype

```
UTickableConstraint * FConstraintsManagerController::GetConstraint(const FGuid & InGuid) const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393895)

Комментарий исходника

```
Returns the constraint based on it's ID within the manager's constraints array.
```

<a id="sym-1394304"></a>

## FConstraintsManagerController::GetConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 282 · prototype

```
UTickableConstraint * FConstraintsManagerController::GetConstraint(const int32 InConstraintIndex) const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393897)

Комментарий исходника

```
Returns the constraint based on it's index within the manager's constraints array.
```

<a id="sym-1394305"></a>

## FConstraintsManagerController::GetConstraintsArray

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 285 · prototype

```
const TArray<TWeakObjectPtr<UTickableConstraint>> & FConstraintsManagerController::GetConstraintsArray() const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393909)

Комментарий исходника

```
Get read-only access to the array of constraints.
```

<a id="sym-1394306"></a>

## FConstraintsManagerController::GetAllConstraints

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 288 · prototype

```
TArray<TWeakObjectPtr<UTickableConstraint>> FConstraintsManagerController::GetAllConstraints(const bool bSorted=false) const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393913)

Комментарий исходника

```
Returns systems' constraints array (sorted if needed).
```

<a id="sym-1394307"></a>

## FConstraintsManagerController::GetStaticConstraints

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 291 · prototype

```
TArray<TWeakObjectPtr<UTickableConstraint>> FConstraintsManagerController::GetStaticConstraints(const bool bSorted=false) const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393911)

Комментарий исходника

```
Returns the static/non-animated constraints
```

<a id="sym-1394308"></a>

## FConstraintsManagerController::GetConstraintsByPredicate

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 295 · prototype

```
TArray<TWeakObjectPtr<UTickableConstraint>> FConstraintsManagerController::GetConstraintsByPredicate(Predicate Pred,const bool bSorted=false) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394329)

Комментарий исходника

```
Returns a filtered constraints array checking if the predicate for each element is true.
```

<a id="sym-1394309"></a>

## FConstraintsManagerController::GetParentConstraints

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 298 · prototype

```
TArray<TWeakObjectPtr<UTickableConstraint>> FConstraintsManagerController::GetParentConstraints(const uint32 InTargetHash,const bool bSorted=false) const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393898)

Комментарий исходника

```
Get parent constraints of the specified child. If bSorted is true, then the constraints will be sorted by dependency.
```

<a id="sym-1394310"></a>

## FConstraintsManagerController::SetConstraintsDependencies

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 303 · prototype

```
void FConstraintsManagerController::SetConstraintsDependencies(const FName & InNameToTickBefore,const FName & InNameToTickAfter) const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393903)

Комментарий исходника

```
Set dependencies between two constraints.
```

<a id="sym-1394311"></a>

## FConstraintsManagerController::SetConstraintsDependencies

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 307 · prototype

```
void FConstraintsManagerController::SetConstraintsDependencies(const FGuid & InGuidToTickBefore,const FGuid & InGuidToTickAfter) const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393906)

<a id="sym-1394312"></a>

## FConstraintsManagerController::EvaluateAllConstraints

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 312 · prototype

```
void FConstraintsManagerController::EvaluateAllConstraints() const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393915)

Комментарий исходника

```
Go through each constraint in order and evaluate and tick them
```

<a id="sym-1394313"></a>

## FConstraintsManagerController::DoesExistInAnyWorld

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 316 · prototype

```
bool FConstraintsManagerController::DoesExistInAnyWorld(UTickableConstraint * InConstraint)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393922)

Комментарий исходника

```
when PIEing/Simulating it's possible that the constraint isn't in the active manager but still lives
```

<a id="sym-1394314"></a>

## FConstraintsManagerController::StaticConstraintCreated

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 319 · prototype

```
void FConstraintsManagerController::StaticConstraintCreated(UWorld * InWorld,UTickableConstraint * InConstraint)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393885)

<a id="sym-1394315"></a>

## FConstraintsManagerController::StaticConstraintCreated

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 322 · prototype

```
void FConstraintsManagerController::StaticConstraintCreated(UTickableConstraint * InConstraint)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393886)

Комментарий исходника

```
If a static constraint is created, we call this, which stores it to the manager/actor
```

<a id="sym-1394316"></a>

## FConstraintsManagerController::GetConstraintIndex

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 326 · prototype

```
int32 FConstraintsManagerController::GetConstraintIndex(const FName & InConstraintName) const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393888)

Комментарий исходника

```
Get the index of the given constraint's name.
```

<a id="sym-1394317"></a>

## FConstraintsManagerController::GetManager

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 329 · prototype

```
UConstraintsManager * FConstraintsManagerController::GetManager()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393879)

Комментарий исходника

```
Find the existing Constraints Manager in World or create a new one.
```

<a id="sym-1394318"></a>

## FConstraintsManagerController::FindManager

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 332 · prototype

```
UConstraintsManager * FConstraintsManagerController::FindManager() const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393880)

Комментарий исходника

```
Find the existing Constraints Manager in World.
```

<a id="sym-1394319"></a>

## FConstraintsManagerController::DestroyManager

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 335 · prototype

```
void FConstraintsManagerController::DestroyManager() const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393883)

Комментарий исходника

```
Destroy the ConstraintsManager from the World.
```

<a id="sym-1394320"></a>

## FConstraintsManagerController::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 342 · prototype

```
FConstraintsManagerController::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSceneComponentConstrained,USceneComponent *)
```

Явное объявление · строки 342–342

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSceneComponentConstrained,USceneComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1394321"></a>

## FConstraintsManagerController::OnSceneComponentConstrained

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 343 · prototype

```
FOnSceneComponentConstrained & FConstraintsManagerController::OnSceneComponentConstrained()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393916)

<a id="sym-1394322"></a>

## FConstraintsManagerController::GetNotifyDelegate

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 346 · prototype

```
FConstraintsManagerNotifyDelegate & FConstraintsManagerController::GetNotifyDelegate()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393917)

Комментарий исходника

```
Delegate to trigger changes in the constraints manager.
```

<a id="sym-1394323"></a>

## FConstraintsManagerController::Notify

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 349 · prototype

```
void FConstraintsManagerController::Notify(EConstraintsManagerNotifyType InNotifyType,UObject * InObject)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393918)

Комментарий исходника

```
Notify from changes in the constraints manager.
```

<a id="sym-1394324"></a>

## FConstraintsManagerController::MarkConstraintForEvaluation

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 352 · prototype

```
void FConstraintsManagerController::MarkConstraintForEvaluation(UTickableConstraint * InConstraint) const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393919)

Комментарий исходника

```
Evaluation graph API.
```

<a id="sym-1394325"></a>

## FConstraintsManagerController::InvalidateEvaluationGraph

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 353 · prototype

```
void FConstraintsManagerController::InvalidateEvaluationGraph() const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393920)

<a id="sym-1394326"></a>

## FConstraintsManagerController::FlushEvaluationGraph

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.h, строка 354 · prototype

```
void FConstraintsManagerController::FlushEvaluationGraph() const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393921)

<a id="sym-1394327"></a>

## FConstraintsManagerController::AllocateConstraintT

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.inl, строка 10 · function

```
TConstraint * FConstraintsManagerController::AllocateConstraintT(const FName & InBaseName,const bool bUseDefault) const
```

AST · строки 10–35

```
12 Объявляет — UConstraintSubsystem* Subsystem = UConstraintSubsystem::Get();
13 Если (!Subsystem)
15   Возвращает nullptr
18 Объявляет — FName Name = MakeUniqueObjectName(Subsystem, TConstraint::StaticClass(), InBaseName);
21 Объявляет — const TArray<TWeakObjectPtr<UTickableConstraint>>& Constraints = Subsystem->GetConstraints(World);
22 Объявляет — const bool bNameFound = Constraints.ContainsByPredicate([Name](const TWeakObjectPtr<UTickableConstraint>& Constraint) { return Constraint.IsValid() && Constraint->GetFName() == Name; });
26 Если (bNameFound)
28   Записывает в Name значение MakeUniqueObjectName(Subsystem, TConstraint::StaticClass(), InBaseName, EUniqueObjectNameOptions::GloballyUnique)
31 Объявляет — UObject* Template = bUseDefault ? Subsystem->GetConfig(TConstraint::StaticClass()) : nullptr;
32 Объявляет — TConstraint* NewConstraint = NewObject<TConstraint>(Subsystem, Name, RF_Transactional, Template, Template != nullptr);
33 Вызывает NewConstraint->Modify()
34 Возвращает NewConstraint
```

<a id="sym-1394328"></a>

## FConstraintsManagerController::AllocateConstraintT::__anone1519ebd0102

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.inl, строка 23 · function

```
FConstraintsManagerController::AllocateConstraintT::__anone1519ebd0102(const TWeakObjectPtr<UTickableConstraint>& Constraint)
```

Лямбда AST · строки 23–25

```
22 Захват лямбды — [Name]
24 Возвращает Constraint.IsValid() && Constraint->GetFName() == Name
```

<a id="sym-1394329"></a>

## FConstraintsManagerController::GetConstraintsByPredicate

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.inl, строка 38 · function

```
TArray<TWeakObjectPtr<UTickableConstraint>> FConstraintsManagerController::GetConstraintsByPredicate(Predicate Pred,const bool bSorted) const
```

AST · строки 38–74

```
41 Операция — using ConstraintPtr = TWeakObjectPtr<UTickableConstraint>;
42 Объявляет — UConstraintSubsystem* Subsystem = UConstraintSubsystem::Get();
44 Если (!Subsystem)
46   Объявляет — static const TArray< TWeakObjectPtr<UTickableConstraint> > Empty;
47   Возвращает Empty
50 Объявляет — TArray< ConstraintPtr > Constraints = Subsystem->GetConstraints(World).FilterByPredicate(Pred);
51 Если (!bSorted)
53   Возвращает Constraints
57 Объявляет — auto TicksBefore = [this](const UTickableConstraint& LHS, const UTickableConstraint& RHS) { const TArray<FTickPrerequisite>& RHSPrerex = RHS.GetTickFunction(World).GetPrerequisites(); const FConstraintTickFunction& LHSTickFunction = LHS.GetTickFunction(World); const bool bIsLHSAPrerexOfRHS = RHSPrerex.ContainsByPredicate([&LHSTickFunction](const FTickPrerequisite& Prerex) { return Prerex.PrerequisiteTickFunction == &LHSTickFunction; }); return bIsLHSAPrerexOfRHS; };
68 Вызывает Algo::StableSort(Constraints, [TicksBefore](const ConstraintPtr& LHS, const ConstraintPtr& RHS) { return (LHS.IsValid() && RHS.IsValid()) ? TicksBefore(*LHS, *RHS) : false; })
73 Возвращает Constraints
```

<a id="sym-1394330"></a>

## FConstraintsManagerController::GetConstraintsByPredicate::__anone1519ebd0202

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.inl, строка 58 · function

```
FConstraintsManagerController::GetConstraintsByPredicate::__anone1519ebd0202(const UTickableConstraint& LHS, const UTickableConstraint& RHS)
```

Лямбда AST · строки 58–66

```
57 Захват лямбды — [this]
59 Объявляет — const TArray<FTickPrerequisite>& RHSPrerex = RHS.GetTickFunction(World).GetPrerequisites();
60 Объявляет — const FConstraintTickFunction& LHSTickFunction = LHS.GetTickFunction(World);
61 Объявляет — const bool bIsLHSAPrerexOfRHS = RHSPrerex.ContainsByPredicate([&LHSTickFunction](const FTickPrerequisite& Prerex) { return Prerex.PrerequisiteTickFunction == &LHSTickFunction; });
65 Возвращает bIsLHSAPrerexOfRHS
```

<a id="sym-1394331"></a>

## FConstraintsManagerController::GetConstraintsByPredicate::__anone1519ebd0202::__anone1519ebd0302

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.inl, строка 62 · function

```
FConstraintsManagerController::GetConstraintsByPredicate::__anone1519ebd0202::__anone1519ebd0302(const FTickPrerequisite& Prerex)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — [&LHSTickFunction]
63 Возвращает Prerex.PrerequisiteTickFunction == &LHSTickFunction
```

<a id="sym-1394332"></a>

## FConstraintsManagerController::GetConstraintsByPredicate::__anone1519ebd0402

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsManager.inl, строка 69 · function

```
FConstraintsManagerController::GetConstraintsByPredicate::__anone1519ebd0402(const ConstraintPtr& LHS, const ConstraintPtr& RHS)
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [TicksBefore]
70 Возвращает (LHS.IsValid() && RHS.IsValid()) ? TicksBefore(*LHS, *RHS) : false
```

<a id="sym-1394333"></a>

## UConstraintsScriptingLibrary::GetManager

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsScripting.h, строка 34 · prototype

```
UConstraintsManager * UConstraintsScriptingLibrary::GetManager(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393928)

Комментарий исходника

```
No longer used, the system will internally set up the outers for the handles and see UConstraintSubsystem
for the delegates.
```

<a id="sym-1394334"></a>

## UConstraintsScriptingLibrary::CreateTransformableComponentHandle

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsScripting.h, строка 44 · prototype

```
UTransformableComponentHandle * UConstraintsScriptingLibrary::CreateTransformableComponentHandle(UWorld * InWorld,USceneComponent * InSceneComponent,const FName & InSocketName)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393929)

Комментарий исходника

```
Create the transformable handle that deals with getting and setting transforms on this scene component
@param InWorld, the world you are in
@param InSceneComponent World to create the constraint
@param InSocketName Optional name of the socket to get the transform 
@return returns the handle for this scene component
```

<a id="sym-1394335"></a>

## UConstraintsScriptingLibrary::CreateTransformableHandle

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsScripting.h, строка 54 · prototype

```
UTransformableHandle * UConstraintsScriptingLibrary::CreateTransformableHandle(UWorld * InWorld,UObject * InObject,const FName & InAttachmentName=NAME_None)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393930)

Комментарий исходника

```
Create the transformable handle that deals with getting and setting transforms on this object
@param InWorld, the world you are in
@param InObject World to create the constraint
@param InAttachmentName Optional name of the attachment to get the transform. Not that this can represent a scene component's socket name or a control rig control for example. 
@return returns the handle for this scene component
```

<a id="sym-1394336"></a>

## UConstraintsScriptingLibrary::CreateFromType

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsScripting.h, строка 63 · prototype

```
UTickableTransformConstraint * UConstraintsScriptingLibrary::CreateFromType(UWorld * InWorld,const ETransformConstraintType InType)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393931)

Комментарий исходника

```
Create Constraint based on the specified type.
@param InWorld World to create the constraint
@param InType The type of constraint
@return return The constraint object
```

<a id="sym-1394337"></a>

## UConstraintsScriptingLibrary::AddConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsScripting.h, строка 75 · prototype

```
bool UConstraintsScriptingLibrary::AddConstraint(UWorld * InWorld,UTransformableHandle * InParentHandle,UTransformableHandle * InChildHandle,UTickableTransformConstraint * InConstraint,const bool bMaintainOffset)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393932)

Комментарий исходника

```
Add Constraint to the system using the incoming parent and child handles with the specified type.
@param InWorld World to create the constraint
@param InParentHandle The parent handle
@param InChildHandle The child handle
@param InConsrtaint The constraint
@return return If constraint added correctly
```

<a id="sym-1394338"></a>

## UConstraintsScriptingLibrary::GetConstraintsArray

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsScripting.h, строка 84 · prototype

```
TArray<UTickableConstraint * > UConstraintsScriptingLibrary::GetConstraintsArray(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393933)

Комментарий исходника

```
Get a copy of the constraints in the current world
@param InWorld World we are in
@return Copy of the constraints in the level
```

<a id="sym-1394339"></a>

## UConstraintsScriptingLibrary::RemoveThisConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsScripting.h, строка 94 · prototype

```
bool UConstraintsScriptingLibrary::RemoveThisConstraint(UWorld * InWorld,UTickableConstraint * InTickableConstraint)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393935)

Комментарий исходника

```
Remove specified constraint 
@param InWorld World to remove the constraint
@param InTickableConstraint Constraint to remove
@return return If constraint removed correctly
```

<a id="sym-1394340"></a>

## UConstraintsScriptingLibrary::RemoveConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/ConstraintsScripting.h, строка 103 · prototype

```
bool UConstraintsScriptingLibrary::RemoveConstraint(UWorld * InWorld,int32 InIndex)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393934)

Комментарий исходника

```
Remove constraint at specified index
@param InWorld World to remove the constraint
@param InIndex Index to remove from
@return return If constraint removed correctly
```

<a id="sym-1394341"></a>

## UE::Anim::FAnimationEvaluationTask::IsValid

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/AnimationEvaluation.h, строка 21 · function

```
bool UE::Anim::FAnimationEvaluationTask::IsValid(const USkeletalMeshComponent * InSkeletalMeshComponent) const
```

AST · строки 21–24

```
23 Возвращает Guid.IsValid() && PostEvaluationFunction.IsSet() && InSkeletalMeshComponent && InSkeletalMeshComponent == SkeletalMeshComponent
```

<a id="sym-1394342"></a>

## UE::Anim::FAnimationEvaluator::FAnimationEvaluator

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/AnimationEvaluation.h, строка 42 · prototype

```
UE::Anim::FAnimationEvaluator::FAnimationEvaluator(USkeletalMeshComponent * InSkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393937)

<a id="sym-1394343"></a>

## UE::Anim::FAnimationEvaluator::~FAnimationEvaluator

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/AnimationEvaluation.h, строка 43 · prototype

```
UE::Anim::FAnimationEvaluator::~FAnimationEvaluator()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393941)

<a id="sym-1394344"></a>

## UE::Anim::FAnimationEvaluator::Update

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/AnimationEvaluation.h, строка 46 · prototype

```
void UE::Anim::FAnimationEvaluator::Update(const bool bRefreshBoneTransforms)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393942)

Комментарий исходника

```
Clears the context and refresh the bones transforms if bRefreshBoneTransforms is true.
```

<a id="sym-1394345"></a>

## UE::Anim::FAnimationEvaluator::IsValid

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/AnimationEvaluation.h, строка 51 · prototype

```
bool UE::Anim::FAnimationEvaluator::IsValid(const bool bForTransform=false) const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393943)

Комментарий исходника

```
Returns true if the skeletal mesh component, its skeletal mesh and the transforms are valid for use.
If bForTransform is true, the sizes of the component space transforms from the skeletal mesh component and those of the context are tested.
```

<a id="sym-1394346"></a>

## UE::Anim::FAnimationEvaluator::GetGlobalTransform

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/AnimationEvaluation.h, строка 54 · prototype

```
FTransform UE::Anim::FAnimationEvaluator::GetGlobalTransform(const FName InSocketName) const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393944)

Комментарий исходника

```
Returns InSocketName component space transform composed with the skeletal mesh component's global transform.
```

<a id="sym-1394347"></a>

## UE::Anim::FAnimationEvaluator::GetRelativeTransform

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/AnimationEvaluation.h, строка 57 · prototype

```
FTransform UE::Anim::FAnimationEvaluator::GetRelativeTransform(const FName InSocketName) const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393945)

Комментарий исходника

```
Returns InSocketName component space transform composed with the skeletal mesh component's relative transform.
```

<a id="sym-1394348"></a>

## UE::Anim::FAnimationEvaluator::AddPostEvaluationTask

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/AnimationEvaluation.h, строка 60 · prototype

```
bool UE::Anim::FAnimationEvaluator::AddPostEvaluationTask(const FAnimationEvaluationTask & InTask)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393947)

Комментарий исходника

```
Adds a post-evaluation task to this evaluator if it has not already been added (returns true if added).
```

<a id="sym-1394349"></a>

## UE::Anim::FAnimationEvaluator::FAnimationEvaluator

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/AnimationEvaluation.h, строка 64 · prototype

```
UE::Anim::FAnimationEvaluator::FAnimationEvaluator()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1394350"></a>

## UE::Anim::FAnimationEvaluator::BindDelegates

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/AnimationEvaluation.h, строка 67 · prototype

```
void UE::Anim::FAnimationEvaluator::BindDelegates()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393948)

Комментарий исходника

```
Bind/Unbind this to the SkeletalMeshComponent's OnBoneTransformsFinalizedMC delegate.
```

<a id="sym-1394351"></a>

## UE::Anim::FAnimationEvaluator::UnbindDelegates

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/AnimationEvaluation.h, строка 68 · prototype

```
void UE::Anim::FAnimationEvaluator::UnbindDelegates()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393949)

<a id="sym-1394352"></a>

## UE::Anim::FAnimationEvaluator::UpdateContext

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/AnimationEvaluation.h, строка 71 · prototype

```
void UE::Anim::FAnimationEvaluator::UpdateContext()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393950)

Комментарий исходника

```
Prepares the animation context for evaluation.
```

<a id="sym-1394353"></a>

## UE::Anim::FAnimationEvaluator::EvaluateAnimation

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/AnimationEvaluation.h, строка 74 · prototype

```
void UE::Anim::FAnimationEvaluator::EvaluateAnimation()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393953)

Комментарий исходника

```
Evaluates the animation using the Context.
```

<a id="sym-1394354"></a>

## UE::Anim::FAnimationEvaluator::RefreshBoneTransforms

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/AnimationEvaluation.h, строка 77 · prototype

```
void UE::Anim::FAnimationEvaluator::RefreshBoneTransforms()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393951)

Комментарий исходника

```
Evaluates the animation and store the bones transforms.
```

<a id="sym-1394355"></a>

## UE::Anim::FAnimationEvaluator::BoneTransformsFinalized

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/AnimationEvaluation.h, строка 80 · prototype

```
void UE::Anim::FAnimationEvaluator::BoneTransformsFinalized()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393955)

Комментарий исходника

```
Updates the bones transforms once the skeletal mesh is finally up to date.
```

<a id="sym-1394356"></a>

## UE::Anim::FAnimationEvaluationCache::Get

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/AnimationEvaluation.h, строка 97 · prototype

```
FAnimationEvaluationCache & UE::Anim::FAnimationEvaluationCache::Get()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393956)

<a id="sym-1394357"></a>

## UE::Anim::FAnimationEvaluationCache::~FAnimationEvaluationCache

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/AnimationEvaluation.h, строка 98 · prototype

```
UE::Anim::FAnimationEvaluationCache::~FAnimationEvaluationCache()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393957)

<a id="sym-1394358"></a>

## UE::Anim::FAnimationEvaluationCache::MarkForEvaluation

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/AnimationEvaluation.h, строка 101 · prototype

```
void UE::Anim::FAnimationEvaluationCache::MarkForEvaluation(const USkeletalMeshComponent * InSkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393958)

Комментарий исходника

```
Marks the evaluator related to InSkeletalMeshComponent for evaluation.
```

<a id="sym-1394359"></a>

## UE::Anim::FAnimationEvaluationCache::GetEvaluator

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/AnimationEvaluation.h, строка 107 · prototype

```
const FAnimationEvaluator & UE::Anim::FAnimationEvaluationCache::GetEvaluator(USkeletalMeshComponent * InSkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393959)

Комментарий исходника

```
Returns and up-to-date evaluator to be queried.
Note that calling this function will actually evaluate the animation if the evaluator has been previously dirtied.
```

<a id="sym-1394360"></a>

## UE::Anim::FAnimationEvaluationCache::GetEvaluator

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/AnimationEvaluation.h, строка 113 · prototype

```
const FAnimationEvaluator & UE::Anim::FAnimationEvaluationCache::GetEvaluator(USkeletalMeshComponent * InSkeletalMeshComponent,const FAnimationEvaluationTask & InTask)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393960)

Комментарий исходника

```
Returns and up-to-date evaluator to be queried and adds the post-evaluation task if it has not already been added.
Note that calling this function will actually evaluate the animation and the post-evaluation tasks if the evaluator has been previously dirtied.
```

<a id="sym-1394361"></a>

## UE::Anim::FAnimationEvaluationCache::FindEvaluator

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/AnimationEvaluation.h, строка 119 · prototype

```
const FAnimationEvaluator & UE::Anim::FAnimationEvaluationCache::FindEvaluator(const USkeletalMeshComponent * InSkeletalMeshComponent) const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393961)

Комментарий исходника

```
Returns the evaluator related to InSkeletalMeshComponent if any or an invalid one otherwise.
Note that calling this function won't update the evaluator so make sure to use FAnimationEvaluator::IsValid after calling that function.
```

<a id="sym-1394362"></a>

## UE::Anim::FAnimationEvaluationCache::FAnimationEvaluationCache

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/AnimationEvaluation.h, строка 122 · prototype

```
UE::Anim::FAnimationEvaluationCache::FAnimationEvaluationCache()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1394363"></a>

## UE::Anim::FAnimationEvaluationCache::RegisterNotifications

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/AnimationEvaluation.h, строка 125 · prototype

```
void UE::Anim::FAnimationEvaluationCache::RegisterNotifications()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393962)

Комментарий исходника

```
Listen to the constraint manager notification to avoid keeping useless or invalid data.
```

<a id="sym-1394364"></a>

## UE::Anim::FAnimationEvaluationCache::UnregisterNotifications

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/AnimationEvaluation.h, строка 128 · prototype

```
void UE::Anim::FAnimationEvaluationCache::UnregisterNotifications()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393964)

Комментарий исходника

```
Stop listening to the constraint manager notification system.
```

<a id="sym-1394365"></a>

## UE::Anim::FEvaluationForCachingScope::FEvaluationForCachingScope

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/AnimationEvaluation.h, строка 143 · prototype

```
UE::Anim::FEvaluationForCachingScope::FEvaluationForCachingScope(const float InDeltaTime=1.f/30.f)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393939)

<a id="sym-1394366"></a>

## UE::Anim::FEvaluationForCachingScope::~FEvaluationForCachingScope

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/AnimationEvaluation.h, строка 144 · prototype

```
UE::Anim::FEvaluationForCachingScope::~FEvaluationForCachingScope()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393940)

<a id="sym-1394367"></a>

## UE::Anim::IsCaching

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/AnimationEvaluation.h, строка 147 · prototype

```
bool UE::Anim::IsCaching()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393938)

<a id="sym-1394368"></a>

## FDependencyBuilder::BuildDependencies

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/DependencyBuilder.h, строка 24 · prototype

```
bool FDependencyBuilder::BuildDependencies(UWorld * InWorld,UTickableTransformConstraint * Constraint)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393984)

Комментарий исходника

```
Ensure default dependencies between constraints.
```

<a id="sym-1394369"></a>

## FDependencyBuilder::LogDependencies

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/DependencyBuilder.h, строка 27 · prototype

```
bool FDependencyBuilder::LogDependencies()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393976)

Комментарий исходника

```
Returns true if dependencies should be logged.
```

<a id="sym-1394370"></a>

## FDependencyBuilder::BuildAttachmentsDependencies

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/DependencyBuilder.h, строка 32 · prototype

```
void FDependencyBuilder::BuildAttachmentsDependencies(UWorld * InWorld,const UTickableTransformConstraint * InConstraint)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393985)

Комментарий исходника

```
Ensures that attachment dependencies are reflected at the constraints level.
```

<a id="sym-1394371"></a>

## FDependencyBuilder::BuildSelfDependencies

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/DependencyBuilder.h, строка 35 · prototype

```
void FDependencyBuilder::BuildSelfDependencies(UWorld * InWorld,UTickableTransformConstraint * InConstraint)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393977)

Комментарий исходника

```
Ensures that internal dependencies (control rig only at this point) are addressed at the constraints level.
```

<a id="sym-1394372"></a>

## FDependencyBuilder::BuildExternalDependencies

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/DependencyBuilder.h, строка 38 · prototype

```
void FDependencyBuilder::BuildExternalDependencies(UWorld * InWorld,UTickableTransformConstraint * InConstraint)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393980)

Комментарий исходника

```
Ensures that external dependencies are addressed at the constraints level.
```

<a id="sym-1394373"></a>

## FConstraintDependencyScope::FConstraintDependencyScope

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/DependencyBuilder.h, строка 49 · prototype

```
UE_API FConstraintDependencyScope::FConstraintDependencyScope(UTickableTransformConstraint * InConstraint,UWorld * InWorld=nullptr)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393987)

<a id="sym-1394374"></a>

## FConstraintDependencyScope::~FConstraintDependencyScope

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/DependencyBuilder.h, строка 50 · prototype

```
UE_API FConstraintDependencyScope::~FConstraintDependencyScope()
```

[Разбор связанной реализации](symbols-1394.md#sym-1393988)

<a id="sym-1394375"></a>

## FHandleDependencyChecker::FHandleDependencyChecker

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/DependencyBuilder.h, строка 64 · prototype

```
FHandleDependencyChecker::FHandleDependencyChecker(UWorld * InWorld=nullptr)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393989)

<a id="sym-1394376"></a>

## FHandleDependencyChecker::HasDependency

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/DependencyBuilder.h, строка 65 · prototype

```
bool FHandleDependencyChecker::HasDependency(const UTransformableHandle & InHandle,const UTransformableHandle & InParentToCheck) const
```

[Разбор связанной реализации](symbols-1394.md#sym-1393990)

<a id="sym-1394377"></a>

## FConstraintCycleChecker::IsCycling

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/DependencyBuilder.h, строка 78 · prototype

```
bool FConstraintCycleChecker::IsCycling(const TWeakObjectPtr<UTransformableHandle> & InHandle)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393991)

Комментарий исходника

```
Checks if this handle is cycle from a tick dependencies perspective.
```

<a id="sym-1394378"></a>

## FConstraintCycleChecker::CheckAndFixCycles

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/DependencyBuilder.h, строка 81 · prototype

```
void FConstraintCycleChecker::CheckAndFixCycles(const UTickableTransformConstraint * InConstraint)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393992)

Комментарий исходника

```
Checks for cycling constraints and manage tick dependencies if needed to avoid cycles from a tick dependency pov.
```

<a id="sym-1394379"></a>

## FConstraintCycleChecker::HasPrerequisiteDependencyWith

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/DependencyBuilder.h, строка 84 · prototype

```
bool FConstraintCycleChecker::HasPrerequisiteDependencyWith(const FTickFunction * InSecondary,const FTickFunction * InPrimary,TSet<const FTickFunction * > & InOutVisitedFunctions)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393994)

Комментарий исходника

```
ensure that InPossiblePrimary is not depending on InPossibleSecondary to avoid creating cycles
```

<a id="sym-1394380"></a>

## FConstraintCycleChecker::UpdateCyclingDependency

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/DependencyBuilder.h, строка 91 · prototype

```
void FConstraintCycleChecker::UpdateCyclingDependency(UWorld * InWorld,UTickableTransformConstraint * InConstraintToUpdate)
```

[Разбор связанной реализации](symbols-1394.md#sym-1393996)

Комментарий исходника

```
Manage tick dependencies if needed to avoid cycles from a tick dependency pov.
Both InConstraintToUpdate and its parent handle are supposed valid at this point
```

<a id="sym-1394381"></a>

## UTickableTransformConstraint::Setup

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 33 · prototype

```
void UTickableTransformConstraint::Setup()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394021)

Комментарий исходника

```
Sets up the constraint so that the initial offset is set and dependencies and handles managed.
```

<a id="sym-1394382"></a>

## UTickableTransformConstraint::PostLoad

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 36 · prototype

```
void UTickableTransformConstraint::PostLoad()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394024)

Комментарий исходника

```
UObjects overrides.
```

<a id="sym-1394383"></a>

## UTickableTransformConstraint::PostDuplicate

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 37 · prototype

```
void UTickableTransformConstraint::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394025)

<a id="sym-1394384"></a>

## UTickableTransformConstraint::GetTargetHash

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 40 · prototype

```
uint32 UTickableTransformConstraint::GetTargetHash() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394026)

Комментарий исходника

```
Returns the target hash value (i.e. the child handle's hash).
```

<a id="sym-1394385"></a>

## UTickableTransformConstraint::ReferencesObject

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 43 · prototype

```
bool UTickableTransformConstraint::ReferencesObject(TWeakObjectPtr<UObject> InObject) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394027)

Комментарий исходника

```
Test whether an InObject is referenced by that constraint. (i.e. is it's parent or child).
```

<a id="sym-1394386"></a>

## UTickableTransformConstraint::HasBoundObjects

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 45 · prototype

```
bool UTickableTransformConstraint::HasBoundObjects() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394028)

Комментарий исходника

```
If true it contains objects bound to an external system, like sequencer so we don't do certain things, like remove constraints when they don't resolve
```

<a id="sym-1394387"></a>

## UTickableTransformConstraint::ResolveBoundObjects

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 48 · prototype

```
void UTickableTransformConstraint::ResolveBoundObjects(FMovieSceneSequenceID LocalSequenceID,TSharedRef<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,UObject * SubObject=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394029)

Комментарий исходника

```
Resolve the bound objects so that any object it references are resovled and correctly set up
```

<a id="sym-1394388"></a>

## UTickableTransformConstraint::IsValid

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 51 · prototype

```
bool UTickableTransformConstraint::IsValid(const bool bDeepCheck=true) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394040)

Комментарий исходника

```
Whether or not it's valid for example it may not be fully loaded
```

<a id="sym-1394389"></a>

## UTickableTransformConstraint::IsFullyActive

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 54 · prototype

```
bool UTickableTransformConstraint::IsFullyActive() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394041)

Комментарий исходника

```
If Active and the handles and targets are valid, and tick function is registered
```

<a id="sym-1394390"></a>

## UTickableTransformConstraint::NeedsCompensation

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 57 · prototype

```
bool UTickableTransformConstraint::NeedsCompensation() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394042)

Комментарий исходника

```
If that constraint needs to be handled by the compensation system.
```

<a id="sym-1394391"></a>

## UTickableTransformConstraint::Duplicate

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 60 · prototype

```
UTickableConstraint * UTickableTransformConstraint::Duplicate(UObject * NewOuter) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394011)

Комментарий исходника

```
Create duplicate with new Outer
```

<a id="sym-1394392"></a>

## UTickableTransformConstraint::Evaluate

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 63 · prototype

```
void UTickableTransformConstraint::Evaluate(bool bTickHandlesAlso=false) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394030)

Комментарий исходника

```
Override the evaluate so we can tick our handles
```

<a id="sym-1394393"></a>

## UTickableTransformConstraint::SetActive

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 66 · prototype

```
void UTickableTransformConstraint::SetActive(const bool bIsActive)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394031)

Комментарий исходника

```
Sets the Active value and enable/disable the tick function.
```

<a id="sym-1394394"></a>

## UTickableTransformConstraint::GetType

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 91 · prototype

```
int64 UTickableTransformConstraint::GetType() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394009)

Комментарий исходника

```
Returns the constraint type (Position, Parent, Aim...).
```

<a id="sym-1394395"></a>

## UTickableTransformConstraint::GetChildGlobalTransform

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 94 · prototype

```
FTransform UTickableTransformConstraint::GetChildGlobalTransform() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394034)

Комментарий исходника

```
Get the current child's global transform.
```

<a id="sym-1394396"></a>

## UTickableTransformConstraint::GetChildLocalTransform

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 97 · prototype

```
FTransform UTickableTransformConstraint::GetChildLocalTransform() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394035)

Комментарий исходника

```
Get the current child's local transform.
```

<a id="sym-1394397"></a>

## UTickableTransformConstraint::GetParentGlobalTransform

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 100 · prototype

```
FTransform UTickableTransformConstraint::GetParentGlobalTransform() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394036)

Комментарий исходника

```
Get the current parent's global transform.
```

<a id="sym-1394398"></a>

## UTickableTransformConstraint::GetParentLocalTransform

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 103 · prototype

```
FTransform UTickableTransformConstraint::GetParentLocalTransform() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394037)

Комментарий исходника

```
Get the current parent's local transform.
```

<a id="sym-1394399"></a>

## UTickableTransformConstraint::GetChannelsToKey

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 106 · prototype

```
EMovieSceneTransformChannel UTickableTransformConstraint::GetChannelsToKey() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394010)

Комментарий исходника

```
Returns the channels to key based on the constraint's type.
```

<a id="sym-1394400"></a>

## UTickableTransformConstraint::OnHandleModified

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 112 · prototype

```
void UTickableTransformConstraint::OnHandleModified(UTransformableHandle * InHandle,EHandleEvent InEvent)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394038)

Комментарий исходника

```
Manages changes on the child/parent transformable handle. This can be used to update internal data (i.e. offset)
when transform changes outside of that system and need to trigger changes within the constraint itself.
```

<a id="sym-1394401"></a>

## UTickableTransformConstraint::GetChildHandleTickFunction

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 115 · prototype

```
FTickFunction * UTickableTransformConstraint::GetChildHandleTickFunction() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394043)

Комментарий исходника

```
Returns the handles tick function (ensuring it lives in the same world).
```

<a id="sym-1394402"></a>

## UTickableTransformConstraint::GetParentHandleTickFunction

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 116 · prototype

```
FTickFunction * UTickableTransformConstraint::GetParentHandleTickFunction() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394044)

<a id="sym-1394403"></a>

## UTickableTransformConstraint::EnsurePrimaryDependency

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 121 · prototype

```
void UTickableTransformConstraint::EnsurePrimaryDependency(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394023)

Комментарий исходника

```
Sets up dependencies with the first primary prerequisite available if the parent does not tick.
```

<a id="sym-1394404"></a>

## UTickableTransformConstraint::UnregisterDelegates

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 126 · prototype

```
void UTickableTransformConstraint::UnregisterDelegates() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394019)

Комментарий исходника

```
Registers/Unregisters useful delegates for both child and parent handles.
```

<a id="sym-1394405"></a>

## UTickableTransformConstraint::RegisterDelegates

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 127 · prototype

```
void UTickableTransformConstraint::RegisterDelegates()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394020)

<a id="sym-1394406"></a>

## UTickableTransformConstraint::ComputeOffset

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 134 · prototype

```
void UTickableTransformConstraint::ComputeOffset()
```

Явное объявление · строки 134–134

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394407"></a>

## UTickableTransformConstraint::SetupDependencies

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 140 · prototype

```
void UTickableTransformConstraint::SetupDependencies(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394022)

Комментарий исходника

```
Sets up dependencies between the parent, the constraint and the child using their respective tick functions.
It creates a dependency graph between them so that they tick in the right order when evaluated.
```

<a id="sym-1394408"></a>

## UTickableTransformConstraint::SetChildGlobalTransform

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 143 · prototype

```
void UTickableTransformConstraint::SetChildGlobalTransform(const FTransform & InGlobal) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394032)

Комментарий исходника

```
Set the current child's global transform.
```

<a id="sym-1394409"></a>

## UTickableTransformConstraint::SetChildLocalTransform

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 146 · prototype

```
void UTickableTransformConstraint::SetChildLocalTransform(const FTransform & InLocal) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394033)

Комментарий исходника

```
Set the current child's local transform.
```

<a id="sym-1394410"></a>

## UTickableTransformConstraint::OnActiveStateChanged

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 154 · function

```
void UTickableTransformConstraint::OnActiveStateChanged() const
```

Границы Ctags · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-1394411"></a>

## UTickableTransformConstraint::GetHandleTickFunction

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 157 · prototype

```
FTickFunction * UTickableTransformConstraint::GetHandleTickFunction(const TObjectPtr<UTransformableHandle> & InHandle) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394045)

Комментарий исходника

```
Returns the handle's tick function (ensuring it lives in the same world).
```

<a id="sym-1394412"></a>

## UTickableTransformConstraint::PreEvaluate

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 160 · prototype

```
void UTickableTransformConstraint::PreEvaluate() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394046)

Комментарий исходника

```
Perform necessary pre-evaluation steps before calculating the constraint's result.
```

<a id="sym-1394413"></a>

## UTickableTransformConstraint::PostEvaluate

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 163 · prototype

```
void UTickableTransformConstraint::PostEvaluate() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394047)

Комментарий исходника

```
Perform necessary post-evaluation steps after calculating the constraint's result.
```

<a id="sym-1394414"></a>

## UTickableTransformConstraint::InitConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 167 · prototype

```
void UTickableTransformConstraint::InitConstraint(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394048)

Комментарий исходника

```
(Re-)Registers the constraint function and (re-)binds the required delegates
```

<a id="sym-1394415"></a>

## UTickableTransformConstraint::TeardownConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 168 · prototype

```
void UTickableTransformConstraint::TeardownConstraint(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394049)

<a id="sym-1394416"></a>

## UTickableTransformConstraint::AddedToWorld

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 169 · prototype

```
void UTickableTransformConstraint::AddedToWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394051)

<a id="sym-1394417"></a>

## UTickableTransformConstraint::GetLabel

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 178 · prototype

```
FString UTickableTransformConstraint::GetLabel() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394012)

Комментарий исходника

```
Returns the constraint's label used for UI.
```

<a id="sym-1394418"></a>

## UTickableTransformConstraint::GetFullLabel

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 179 · prototype

```
FString UTickableTransformConstraint::GetFullLabel() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394013)

<a id="sym-1394419"></a>

## UTickableTransformConstraint::GetTypeLabel

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 182 · prototype

```
FString UTickableTransformConstraint::GetTypeLabel() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394014)

Комментарий исходника

```
Returns the constraint's type label used for UI.
```

<a id="sym-1394420"></a>

## UTickableTransformConstraint::CanEditChange

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 185 · prototype

```
bool UTickableTransformConstraint::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394015)

Комментарий исходника

```
UObject interface
```

<a id="sym-1394421"></a>

## UTickableTransformConstraint::PostEditChangeProperty

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 186 · prototype

```
void UTickableTransformConstraint::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394016)

<a id="sym-1394422"></a>

## UTickableTransformConstraint::PostEditUndo

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 187 · prototype

```
void UTickableTransformConstraint::PostEditUndo()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394017)

<a id="sym-1394423"></a>

## UTickableTransformConstraint::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 194 · prototype

```
UTickableTransformConstraint::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnConstraintChanged,UTickableTransformConstraint *,const FPropertyChangedEvent &)
```

Явное объявление · строки 194–194

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConstraintChanged,UTickableTransformConstraint *,const FPropertyChangedEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1394424"></a>

## UTickableTransformConstraint::GetOnConstraintChanged

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 195 · prototype

```
FOnConstraintChanged & UTickableTransformConstraint::GetOnConstraintChanged()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394018)

<a id="sym-1394425"></a>

## UTickableTranslationConstraint::UTickableTranslationConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 212 · prototype

```
UTickableTranslationConstraint::UTickableTranslationConstraint()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394052)

<a id="sym-1394426"></a>

## UTickableTranslationConstraint::GetFunction

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 215 · prototype

```
FConstraintTickFunction::ConstraintFunction UTickableTranslationConstraint::GetFunction() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394055)

Комментарий исходника

```
Returns the position constraint function that the tick function will evaluate.
```

<a id="sym-1394427"></a>

## UTickableTranslationConstraint::OnHandleModified

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 218 · prototype

```
void UTickableTranslationConstraint::OnHandleModified(UTransformableHandle * InHandle,EHandleEvent InEvent)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394057)

Комментарий исходника

```
Updates the dynamic offset based on external child's transform changes.
```

<a id="sym-1394428"></a>

## UTickableTranslationConstraint::CalculateInputHash

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 228 · prototype

```
uint32 UTickableTranslationConstraint::CalculateInputHash() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394058)

<a id="sym-1394429"></a>

## UTickableTranslationConstraint::ComputeOffset

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 231 · prototype

```
void UTickableTranslationConstraint::ComputeOffset()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394054)

Комментарий исходника

```
Computes the child's local translation offset in the parent space.
```

<a id="sym-1394430"></a>

## UTickableTranslationConstraint::PostEditChangeProperty

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 245 · prototype

```
void UTickableTranslationConstraint::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394053)

Комментарий исходника

```
UObject interface
```

<a id="sym-1394431"></a>

## UTickableRotationConstraint::UTickableRotationConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 260 · prototype

```
UTickableRotationConstraint::UTickableRotationConstraint()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394059)

<a id="sym-1394432"></a>

## UTickableRotationConstraint::GetFunction

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 263 · prototype

```
FConstraintTickFunction::ConstraintFunction UTickableRotationConstraint::GetFunction() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394062)

Комментарий исходника

```
Returns the rotation constraint function that the tick function will evaluate.
```

<a id="sym-1394433"></a>

## UTickableRotationConstraint::OnHandleModified

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 266 · prototype

```
void UTickableRotationConstraint::OnHandleModified(UTransformableHandle * InHandle,EHandleEvent InEvent)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394064)

Комментарий исходника

```
Updates the dynamic offset based on external child's transform changes.
```

<a id="sym-1394434"></a>

## UTickableRotationConstraint::CalculateInputHash

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 276 · prototype

```
uint32 UTickableRotationConstraint::CalculateInputHash() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394065)

<a id="sym-1394435"></a>

## UTickableRotationConstraint::ComputeOffset

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 279 · prototype

```
void UTickableRotationConstraint::ComputeOffset()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394061)

Комментарий исходника

```
Computes the child's local rotation offset in the parent space.
```

<a id="sym-1394436"></a>

## UTickableRotationConstraint::PostEditChangeProperty

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 293 · prototype

```
void UTickableRotationConstraint::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394060)

Комментарий исходника

```
UObject interface
```

<a id="sym-1394437"></a>

## UTickableScaleConstraint::UTickableScaleConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 308 · prototype

```
UTickableScaleConstraint::UTickableScaleConstraint()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394066)

<a id="sym-1394438"></a>

## UTickableScaleConstraint::GetFunction

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 311 · prototype

```
FConstraintTickFunction::ConstraintFunction UTickableScaleConstraint::GetFunction() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394069)

Комментарий исходника

```
Returns the scale constraint function that the tick function will evaluate.
```

<a id="sym-1394439"></a>

## UTickableScaleConstraint::OnHandleModified

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 314 · prototype

```
void UTickableScaleConstraint::OnHandleModified(UTransformableHandle * InHandle,EHandleEvent InEvent)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394071)

Комментарий исходника

```
Updates the dynamic offset based on external child's transform changes.
```

<a id="sym-1394440"></a>

## UTickableScaleConstraint::ComputeOffset

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 318 · prototype

```
void UTickableScaleConstraint::ComputeOffset()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394068)

Комментарий исходника

```
Computes the child's local scale offset in the parent space.
```

<a id="sym-1394441"></a>

## UTickableScaleConstraint::CalculateInputHash

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 326 · prototype

```
uint32 UTickableScaleConstraint::CalculateInputHash() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394072)

<a id="sym-1394442"></a>

## UTickableScaleConstraint::PostEditChangeProperty

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 340 · prototype

```
void UTickableScaleConstraint::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394067)

Комментарий исходника

```
UObject interface
```

<a id="sym-1394443"></a>

## UTickableParentConstraint::UTickableParentConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 355 · prototype

```
UTickableParentConstraint::UTickableParentConstraint()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394073)

<a id="sym-1394444"></a>

## UTickableParentConstraint::GetFunction

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 358 · prototype

```
FConstraintTickFunction::ConstraintFunction UTickableParentConstraint::GetFunction() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394076)

Комментарий исходника

```
Returns the transform constraint function that the tick function will evaluate.
```

<a id="sym-1394445"></a>

## UTickableParentConstraint::IsScalingEnabled

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 360 · function

```
bool UTickableParentConstraint::IsScalingEnabled() const
```

AST · строки 360–363

```
362 Возвращает bScaling
```

<a id="sym-1394446"></a>

## UTickableParentConstraint::SetScaling

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 365 · function

```
void UTickableParentConstraint::SetScaling(const bool bInScale)
```

Выполняет присваивание bScaling из bInScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 365–368

```
367 Записывает в bScaling значение bInScale
```

<a id="sym-1394447"></a>

## UTickableParentConstraint::GetScalingPropertyName

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 370 · function

```
FName UTickableParentConstraint::GetScalingPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UTickableParentConstraint, bScaling. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–370

```
370 Возвращает GET_MEMBER_NAME_CHECKED(UTickableParentConstraint, bScaling)
```

<a id="sym-1394448"></a>

## UTickableParentConstraint::OnHandleModified

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 373 · prototype

```
void UTickableParentConstraint::OnHandleModified(UTransformableHandle * InHandle,EHandleEvent InEvent)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394079)

Комментарий исходника

```
Updates the dynamic offset based on external child's transform changes.
```

<a id="sym-1394449"></a>

## UTickableParentConstraint::CalculateInputHash

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 382 · prototype

```
uint32 UTickableParentConstraint::CalculateInputHash() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394075)

<a id="sym-1394450"></a>

## UTickableParentConstraint::ComputeOffset

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 385 · prototype

```
void UTickableParentConstraint::ComputeOffset()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394074)

Комментарий исходника

```
Computes the child's local transform offset in the parent space.
```

<a id="sym-1394451"></a>

## UTickableParentConstraint::PostEditChangeProperty

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 403 · prototype

```
void UTickableParentConstraint::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394080)

Комментарий исходника

```
UObject interface
```

<a id="sym-1394452"></a>

## UTickableLookAtConstraint::UTickableLookAtConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 418 · prototype

```
UTickableLookAtConstraint::UTickableLookAtConstraint()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394082)

<a id="sym-1394453"></a>

## UTickableLookAtConstraint::GetFunction

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 421 · prototype

```
FConstraintTickFunction::ConstraintFunction UTickableLookAtConstraint::GetFunction() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394084)

Комментарий исходника

```
Returns the look at constraint function that the tick function will evaluate.
```

<a id="sym-1394454"></a>

## UTickableLookAtConstraint::NeedsCompensation

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 424 · prototype

```
bool UTickableLookAtConstraint::NeedsCompensation() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394086)

Комментарий исходника

```
If that constraint needs to be handled by the compensation system.
```

<a id="sym-1394455"></a>

## UTickableLookAtConstraint::ComputeOffset

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 430 · prototype

```
void UTickableLookAtConstraint::ComputeOffset()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394083)

Комментарий исходника

```
Computes the initial axis that is needed to keep the child's orientation unchanged when creating the constraint.
```

<a id="sym-1394456"></a>

## UTickableLookAtConstraint::FindQuatBetweenNormals

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 439 · prototype

```
FQuat UTickableLookAtConstraint::FindQuatBetweenNormals(const FVector & A,const FVector & B)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394087)

Комментарий исходника

```
Computes the shortest quaternion between A and B.
```

<a id="sym-1394457"></a>

## UTickableLookAtConstraint::PostEditChangeProperty

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 444 · prototype

```
void UTickableLookAtConstraint::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394088)

Комментарий исходника

```
UObject interface
```

<a id="sym-1394458"></a>

## FTransformConstraintUtils::GetParentConstraints

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 452 · prototype

```
void FTransformConstraintUtils::GetParentConstraints(UWorld * World,const AActor * InChild,TArray<TWeakObjectPtr<UTickableConstraint>> & OutConstraints)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394090)

<a id="sym-1394459"></a>

## FTransformConstraintUtils::CreateHandleForSceneComponent

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 458 · prototype

```
UTransformableComponentHandle * FTransformConstraintUtils::CreateHandleForSceneComponent(USceneComponent * InSceneComponent,const FName & InSocketName)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394089)

<a id="sym-1394460"></a>

## FTransformConstraintUtils::CreateFromType

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 463 · prototype

```
UTickableTransformConstraint * FTransformConstraintUtils::CreateFromType(UWorld * InWorld,const ETransformConstraintType InType,const bool bUseDefault=false)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394091)

<a id="sym-1394461"></a>

## FTransformConstraintUtils::CreateAndAddFromObjects

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 469 · prototype

```
UTickableTransformConstraint * FTransformConstraintUtils::CreateAndAddFromObjects(UWorld * InWorld,UObject * InParent,const FName & InParentSocketName,UObject * InChild,const FName & InChildSocketName,const ETransformConstraintType InType,const bool bMaintainOffset=true,const bool bUseDefault=false)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394092)

<a id="sym-1394462"></a>

## FTransformConstraintUtils::AddConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 478 · prototype

```
bool FTransformConstraintUtils::AddConstraint(UWorld * InWorld,UTransformableHandle * InParentHandle,UTransformableHandle * InChildHandle,UTickableTransformConstraint * Constraint,const bool bMaintainOffset=true,const bool bUseDefault=false)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394093)

<a id="sym-1394463"></a>

## FTransformConstraintUtils::ComputeRelativeTransform

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 487 · prototype

```
FTransform FTransformConstraintUtils::ComputeRelativeTransform(const FTransform & InChildLocal,const FTransform & InChildWorld,const FTransform & InSpaceWorld,const UTickableTransformConstraint * InConstraint)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394095)

<a id="sym-1394464"></a>

## FTransformConstraintUtils::GetRelativeTransform

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 494 · prototype

```
TOptional<FTransform> FTransformConstraintUtils::GetRelativeTransform(UWorld * InWorld,const uint32 InHandleHash)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394096)

<a id="sym-1394465"></a>

## FTransformConstraintUtils::GetConstraintsRelativeTransform

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 495 · prototype

```
TOptional<FTransform> FTransformConstraintUtils::GetConstraintsRelativeTransform(const TArray<TWeakObjectPtr<UTickableConstraint>> & InConstraints,const FTransform & InChildLocal,const FTransform & InChildWorld)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394097)

<a id="sym-1394466"></a>

## FTransformConstraintUtils::GetLastActiveConstraintIndex

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 500 · prototype

```
int32 FTransformConstraintUtils::GetLastActiveConstraintIndex(const TArray<TWeakObjectPtr<UTickableConstraint>> & InConstraints)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394098)

<a id="sym-1394467"></a>

## FTransformConstraintUtils::GetChildrenConstraints

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 503 · prototype

```
void FTransformConstraintUtils::GetChildrenConstraints(UWorld * World,const UTickableTransformConstraint * InConstraint,TArray<TWeakObjectPtr<UTickableConstraint>> & OutConstraints,const bool bIncludeTarget=false)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394099)

<a id="sym-1394468"></a>

## FTransformConstraintUtils::UpdateTransformBasedOnConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraint.h, строка 510 · prototype

```
void FTransformConstraintUtils::UpdateTransformBasedOnConstraint(FTransform & CurrentTransform,USceneComponent * SceneComponent)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394094)

<a id="sym-1394469"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::~FConstraintsInteractionCache

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraintUtil.h, строка 33 · prototype

```
UE_API UE::TransformConstraintUtil::FConstraintsInteractionCache::~FConstraintsInteractionCache()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394118)

<a id="sym-1394470"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::Reset

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraintUtil.h, строка 35 · prototype

```
UE_API void UE::TransformConstraintUtil::FConstraintsInteractionCache::Reset()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394119)

<a id="sym-1394471"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::Get

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraintUtil.h, строка 37 · prototype

```
UE_API const TArray<TWeakObjectPtr<UTickableConstraint>> & UE::TransformConstraintUtil::FConstraintsInteractionCache::Get(const UObject * InObject,const FName & InAttachmentName)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394104)

<a id="sym-1394472"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::HasAnyActiveConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraintUtil.h, строка 38 · prototype

```
UE_API bool UE::TransformConstraintUtil::FConstraintsInteractionCache::HasAnyActiveConstraint(const UObject * InObject,const FName & InAttachmentName)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394105)

<a id="sym-1394473"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::GetParentTransform

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraintUtil.h, строка 39 · prototype

```
UE_API TOptional<FTransform> UE::TransformConstraintUtil::FConstraintsInteractionCache::GetParentTransform(const UObject * InObject,const FName & InAttachmentName)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394106)

<a id="sym-1394474"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::Get

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraintUtil.h, строка 41 · prototype

```
UE_API const TArray<TWeakObjectPtr<UTickableConstraint>> & UE::TransformConstraintUtil::FConstraintsInteractionCache::Get(const uint32 InHandleHash,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394107)

<a id="sym-1394475"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::HasAnyActiveConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraintUtil.h, строка 42 · prototype

```
UE_API bool UE::TransformConstraintUtil::FConstraintsInteractionCache::HasAnyActiveConstraint(const uint32 InHandleHash,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394109)

<a id="sym-1394476"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::GetParentTransform

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraintUtil.h, строка 43 · prototype

```
UE_API TOptional<FTransform> UE::TransformConstraintUtil::FConstraintsInteractionCache::GetParentTransform(const uint32 InHandleHash,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394110)

<a id="sym-1394477"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::Get

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraintUtil.h, строка 45 · prototype

```
UE_API const TArray<TWeakObjectPtr<UTickableConstraint>> & UE::TransformConstraintUtil::FConstraintsInteractionCache::Get(UObject * InTarget,UWorld * InWorld=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394111)

<a id="sym-1394478"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::HasAnyActiveConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraintUtil.h, строка 46 · prototype

```
UE_API bool UE::TransformConstraintUtil::FConstraintsInteractionCache::HasAnyActiveConstraint(UObject * InTarget,UWorld * InWorld=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394113)

<a id="sym-1394479"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::HasAnyDependency

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraintUtil.h, строка 48 · prototype

```
UE_API bool UE::TransformConstraintUtil::FConstraintsInteractionCache::HasAnyDependency(UObject * InChild,UObject * InParent,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394115)

<a id="sym-1394480"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::RegisterNotifications

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraintUtil.h, строка 50 · prototype

```
UE_API void UE::TransformConstraintUtil::FConstraintsInteractionCache::RegisterNotifications()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394120)

<a id="sym-1394481"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::UnregisterNotifications

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraintUtil.h, строка 51 · prototype

```
UE_API void UE::TransformConstraintUtil::FConstraintsInteractionCache::UnregisterNotifications()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394122)

<a id="sym-1394482"></a>

## UE::TransformConstraintUtil::FConstraintsInteractionCache::HasAnyDependencyInternal

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraintUtil.h, строка 55 · prototype

```
bool UE::TransformConstraintUtil::FConstraintsInteractionCache::HasAnyDependencyInternal(UObject * InChild,UObject * InParent,UWorld * InWorld,TSet<UObject * > & Visited)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394116)

<a id="sym-1394483"></a>

## UE::TransformConstraintUtil::GetParentConstraints

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraintUtil.h, строка 69 · prototype

```
void UE::TransformConstraintUtil::GetParentConstraints(UWorld * World,const AActor * InChild,TArray<TWeakObjectPtr<UTickableConstraint>> & OutConstraints)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394124)

Комментарий исходника

```
Fills a sorted constraint array that InChild actor is the child of.
```

<a id="sym-1394484"></a>

## UE::TransformConstraintUtil::CreateHandleForSceneComponent

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraintUtil.h, строка 75 · prototype

```
UTransformableComponentHandle * UE::TransformConstraintUtil::CreateHandleForSceneComponent(USceneComponent * InSceneComponent,const FName & InSocketName)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394123)

Комментарий исходника

```
Create a handle for the scene component.
```

<a id="sym-1394485"></a>

## UE::TransformConstraintUtil::CreateFromType

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraintUtil.h, строка 80 · prototype

```
UTickableTransformConstraint * UE::TransformConstraintUtil::CreateFromType(UWorld * InWorld,const ETransformConstraintType InType,const bool bUseDefault=false)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394125)

Комментарий исходника

```
Creates a new transform constraint based on the InType.
```

<a id="sym-1394486"></a>

## UE::TransformConstraintUtil::CreateAndAddFromObjects

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraintUtil.h, строка 86 · prototype

```
UTickableTransformConstraint * UE::TransformConstraintUtil::CreateAndAddFromObjects(UWorld * InWorld,UObject * InParent,const FName & InParentSocketName,UObject * InChild,const FName & InChildSocketName,const ETransformConstraintType InType,const bool bMaintainOffset=true,const bool bUseDefault=false,const TFunction<void ()> & InValidDependencyFunction=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394129)

Комментарий исходника

```
Creates respective handles and creates a new InType transform constraint.
```

<a id="sym-1394487"></a>

## UE::TransformConstraintUtil::AddConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraintUtil.h, строка 96 · prototype

```
bool UE::TransformConstraintUtil::AddConstraint(UWorld * InWorld,UTransformableHandle * InParentHandle,UTransformableHandle * InChildHandle,UTickableTransformConstraint * Constraint,const bool bMaintainOffset=true,const bool bUseDefault=false)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394130)

Комментарий исходника

```
Registers a new transform constraint within the constraints manager.
```

<a id="sym-1394488"></a>

## UE::TransformConstraintUtil::ComputeRelativeTransform

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraintUtil.h, строка 105 · prototype

```
FTransform UE::TransformConstraintUtil::ComputeRelativeTransform(const FTransform & InChildLocal,const FTransform & InChildWorld,const FTransform & InSpaceWorld,const UTickableTransformConstraint * InConstraint)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394132)

Комментарий исходника

```
Computes the relative transform between both transform based on the constraint's InType.
```

<a id="sym-1394489"></a>

## UE::TransformConstraintUtil::GetRelativeTransform

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraintUtil.h, строка 112 · prototype

```
TOptional<FTransform> UE::TransformConstraintUtil::GetRelativeTransform(UWorld * InWorld,const uint32 InHandleHash)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394133)

Комментарий исходника

```
Computes the current constraint space local transform.
```

<a id="sym-1394490"></a>

## UE::TransformConstraintUtil::GetConstraintsRelativeTransform

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraintUtil.h, строка 113 · prototype

```
TOptional<FTransform> UE::TransformConstraintUtil::GetConstraintsRelativeTransform(const TArray<TWeakObjectPtr<UTickableConstraint>> & InConstraints,const FTransform & InChildLocal,const FTransform & InChildWorld)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394134)

<a id="sym-1394491"></a>

## UE::TransformConstraintUtil::GetLastActiveConstraintIndex

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraintUtil.h, строка 118 · prototype

```
int32 UE::TransformConstraintUtil::GetLastActiveConstraintIndex(const TArray<TWeakObjectPtr<UTickableConstraint>> & InConstraints)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394137)

Комментарий исходника

```
Get the last active constraint that has dynamic offset.
```

<a id="sym-1394492"></a>

## UE::TransformConstraintUtil::GetChildrenConstraints

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraintUtil.h, строка 124 · prototype

```
void UE::TransformConstraintUtil::GetChildrenConstraints(UWorld * World,const UTickableTransformConstraint * InConstraint,TArray<TWeakObjectPtr<UTickableConstraint>> & OutConstraints,const bool bIncludeTarget=false)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394139)

Комментарий исходника

```
Fills a constraint array that InConstraint->ChildHandle is the parent of.
If bIncludeTarget is true, we also get the other constraints that act on the same target.
```

<a id="sym-1394493"></a>

## UE::TransformConstraintUtil::UpdateTransformBasedOnConstraint

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraintUtil.h, строка 131 · prototype

```
void UE::TransformConstraintUtil::UpdateTransformBasedOnConstraint(FTransform & InOutCurrentTransform,const USceneComponent * InSceneComponent)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394131)

Комментарий исходника

```
Adjust the transform on a scene component so it's effected by the constraint
```

<a id="sym-1394494"></a>

## UE::TransformConstraintUtil::GetConfig

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformConstraintUtil.h, строка 134 · prototype

```
UTickableTransformConstraint * UE::TransformConstraintUtil::GetConfig(const UClass * InConstraintClass)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394141)

Комментарий исходника

```
Returns the configuration constraint instance for a specific constraint class if it exists
```

<a id="sym-1394495"></a>

## UTransformableHandle::DECLARE_EVENT_TwoParams

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 50 · prototype

```
UTransformableHandle::DECLARE_EVENT_TwoParams(UTransformableHandle,FHandleModifiedEvent,UTransformableHandle *,EHandleEvent)
```

Явное объявление · строки 50–50

```
Объявляет событие. Аргументы объявления — (UTransformableHandle,FHandleModifiedEvent,UTransformableHandle *,EHandleEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1394496"></a>

## UTransformableHandle::~UTransformableHandle

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 52 · prototype

```
UTransformableHandle::~UTransformableHandle()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394142)

<a id="sym-1394497"></a>

## UTransformableHandle::IsValid

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 60 · prototype

```
bool UTransformableHandle::IsValid(const bool bDeepCheck=true) const
```

Явное объявление · строки 60–60

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394498"></a>

## UTransformableHandle::SetGlobalTransform

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 63 · prototype

```
void UTransformableHandle::SetGlobalTransform(const FTransform & InGlobal) const
```

Явное объявление · строки 63–63

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394499"></a>

## UTransformableHandle::SetLocalTransform

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 65 · prototype

```
void UTransformableHandle::SetLocalTransform(const FTransform & InLocal) const
```

Явное объявление · строки 65–65

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394500"></a>

## UTransformableHandle::GetGlobalTransform

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 67 · prototype

```
FTransform UTransformableHandle::GetGlobalTransform() const
```

Явное объявление · строки 67–67

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394501"></a>

## UTransformableHandle::GetLocalTransform

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 69 · prototype

```
FTransform UTransformableHandle::GetLocalTransform() const
```

Явное объявление · строки 69–69

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394502"></a>

## UTransformableHandle::HasBoundObjects

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 72 · prototype

```
bool UTransformableHandle::HasBoundObjects() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394145)

Комментарий исходника

```
If true it contains objects bound to an external system, like sequencer so we don't do certain things, like remove constraints when they don't resolve
```

<a id="sym-1394503"></a>

## UTransformableHandle::ResolveBoundObjects

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 75 · prototype

```
void UTransformableHandle::ResolveBoundObjects(FMovieSceneSequenceID LocalSequenceID,TSharedRef<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,UObject * SubObject=nullptr)
```

Явное объявление · строки 75–75

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394504"></a>

## UTransformableHandle::Duplicate

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 78 · prototype

```
UTransformableHandle * UTransformableHandle::Duplicate(UObject * NewOuter) const
```

Явное объявление · строки 78–78

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394505"></a>

## UTransformableHandle::OnBindingIDsUpdated

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 82 · prototype

```
void UTransformableHandle::OnBindingIDsUpdated(const TMap<UE::MovieScene::FFixedObjectBindingID,UE::MovieScene::FFixedObjectBindingID> & OldFixedToNewFixedMap,FMovieSceneSequenceID LocalSequenceID,TSharedRef<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394146)

Комментарий исходника

```
Fix up Binding in case it has changed
```

<a id="sym-1394506"></a>

## UTransformableHandle::TickTarget

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 85 · function

```
void UTransformableHandle::TickTarget() const
```

Границы Ctags · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-1394507"></a>

## UTransformableHandle::PreEvaluate

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 91 · prototype

```
void UTransformableHandle::PreEvaluate(const bool bTick=false) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394147)

Комментарий исходника

```
Perform any pre-evaluation of the handle to ensure that the transform data are up to date.
@param bTick to force any pre-evaluation ticking. Default is false.
```

<a id="sym-1394508"></a>

## UTransformableHandle::GetFloatChannels

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 94 · prototype

```
TArrayView<FMovieSceneFloatChannel * > UTransformableHandle::GetFloatChannels(const UMovieSceneSection * InSection) const
```

Явное объявление · строки 94–94

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394509"></a>

## UTransformableHandle::GetDoubleChannels

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 96 · prototype

```
TArrayView<FMovieSceneDoubleChannel * > UTransformableHandle::GetDoubleChannels(const UMovieSceneSection * InSection) const
```

Явное объявление · строки 96–96

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394510"></a>

## UTransformableHandle::AddTransformKeys

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 98 · prototype

```
bool UTransformableHandle::AddTransformKeys(const TArray<FFrameNumber> & InFrames,const TArray<FTransform> & InTransforms,const EMovieSceneTransformChannel & InChannels,const FFrameRate & InTickResolution,UMovieSceneSection * InSection,const bool bLocal=true) const
```

Явное объявление · строки 98–98

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394511"></a>

## UTransformableHandle::GetPrerequisiteObject

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 109 · prototype

```
UObject * UTransformableHandle::GetPrerequisiteObject() const
```

Явное объявление · строки 109–109

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394512"></a>

## UTransformableHandle::GetTickFunction

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 114 · prototype

```
FTickFunction * UTransformableHandle::GetTickFunction() const
```

Явное объявление · строки 114–114

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394513"></a>

## UTransformableHandle::GetHash

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 117 · prototype

```
uint32 UTransformableHandle::GetHash() const
```

Явное объявление · строки 117–117

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394514"></a>

## UTransformableHandle::GetTarget

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 120 · prototype

```
TWeakObjectPtr<UObject> UTransformableHandle::GetTarget() const
```

Явное объявление · строки 120–120

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394515"></a>

## UTransformableHandle::HasDirectDependencyWith

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 123 · prototype

```
bool UTransformableHandle::HasDirectDependencyWith(const UTransformableHandle & InOther) const
```

Явное объявление · строки 123–123

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394516"></a>

## UTransformableHandle::HasIndirectDependencyWith

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 126 · function

```
bool UTransformableHandle::HasIndirectDependencyWith(const UTransformableHandle & InOther) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 126–126

```
126 Возвращает false
```

<a id="sym-1394517"></a>

## UTransformableHandle::GetPrimaryPrerequisite

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 129 · prototype

```
FTickPrerequisite UTransformableHandle::GetPrimaryPrerequisite(const bool bAllowThis=true) const
```

Явное объявление · строки 129–129

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394518"></a>

## UTransformableHandle::HandleModified

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 131 · prototype

```
FHandleModifiedEvent & UTransformableHandle::HandleModified()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394143)

<a id="sym-1394519"></a>

## UTransformableHandle::Notify

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 132 · prototype

```
void UTransformableHandle::Notify(EHandleEvent InEvent,const bool bPreTickTarget=false) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394144)

<a id="sym-1394520"></a>

## UTransformableHandle::GetLabel

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 136 · prototype

```
FString UTransformableHandle::GetLabel() const
```

Явное объявление · строки 136–136

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394521"></a>

## UTransformableHandle::GetFullLabel

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 137 · prototype

```
FString UTransformableHandle::GetFullLabel() const
```

Явное объявление · строки 137–137

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1394522"></a>

## FComponentEvaluationGraphBinding::OnActorMoving

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 154 · prototype

```
void FComponentEvaluationGraphBinding::OnActorMoving(AActor * InActor)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394181)

<a id="sym-1394523"></a>

## UTransformableComponentHandle::~UTransformableComponentHandle

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 165 · prototype

```
UTransformableComponentHandle::~UTransformableComponentHandle()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394148)

<a id="sym-1394524"></a>

## UTransformableComponentHandle::PostLoad

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 167 · prototype

```
void UTransformableComponentHandle::PostLoad()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394149)

<a id="sym-1394525"></a>

## UTransformableComponentHandle::IsValid

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 170 · prototype

```
bool UTransformableComponentHandle::IsValid(const bool bDeepCheck=true) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394150)

Комментарий исходника

```
Sanity check to ensure that Component.
```

<a id="sym-1394526"></a>

## UTransformableComponentHandle::SetGlobalTransform

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 173 · prototype

```
void UTransformableComponentHandle::SetGlobalTransform(const FTransform & InGlobal) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394153)

Комментарий исходника

```
Sets the global transform of Component.
```

<a id="sym-1394527"></a>

## UTransformableComponentHandle::SetLocalTransform

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 175 · prototype

```
void UTransformableComponentHandle::SetLocalTransform(const FTransform & InLocal) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394154)

Комментарий исходника

```
Sets the local transform of Component in it's attachment.
```

<a id="sym-1394528"></a>

## UTransformableComponentHandle::GetGlobalTransform

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 177 · prototype

```
FTransform UTransformableComponentHandle::GetGlobalTransform() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394156)

Комментарий исходника

```
Gets the global transform of Component.
```

<a id="sym-1394529"></a>

## UTransformableComponentHandle::GetLocalTransform

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 179 · prototype

```
FTransform UTransformableComponentHandle::GetLocalTransform() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394155)

Комментарий исходника

```
Gets the local transform of Component in it's attachment.
```

<a id="sym-1394530"></a>

## UTransformableComponentHandle::TickTarget

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 181 · prototype

```
void UTransformableComponentHandle::TickTarget() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394151)

Комментарий исходника

```
Tick any skeletal mesh related to the component.
```

<a id="sym-1394531"></a>

## UTransformableComponentHandle::PreEvaluate

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 188 · prototype

```
void UTransformableComponentHandle::PreEvaluate(const bool bTickSkeletalMeshes=false) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394152)

Комментарий исходника

```
Perform any pre-evaluation of the handle to ensure that the transform data is up to date.
@param bTickSkeletalMeshes to force any pre-evaluation ticking. The rig will still be pre-evaluated even
if bTick is false (it just won't tick the bound skeletal meshes) Default is false.
```

<a id="sym-1394532"></a>

## UTransformableComponentHandle::GetPrerequisiteObject

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 191 · prototype

```
UObject * UTransformableComponentHandle::GetPrerequisiteObject() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394157)

Комментарий исходника

```
Returns the target object containing the tick function (e.i. Component).
```

<a id="sym-1394533"></a>

## UTransformableComponentHandle::GetTickFunction

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 193 · prototype

```
FTickFunction * UTransformableComponentHandle::GetTickFunction() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394158)

Комментарий исходника

```
Returns Component's tick function.
```

<a id="sym-1394534"></a>

## UTransformableComponentHandle::GetHash

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 196 · prototype

```
uint32 UTransformableComponentHandle::GetHash() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394159)

Комментарий исходника

```
Generates a hash value of Component.
```

<a id="sym-1394535"></a>

## UTransformableComponentHandle::GetTarget

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 199 · prototype

```
TWeakObjectPtr<UObject> UTransformableComponentHandle::GetTarget() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394160)

Комментарий исходника

```
Returns the underlying targeted object.
```

<a id="sym-1394536"></a>

## UTransformableComponentHandle::HasDirectDependencyWith

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 202 · prototype

```
bool UTransformableComponentHandle::HasDirectDependencyWith(const UTransformableHandle & InOther) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394161)

Комментарий исходника

```
Check for direct dependencies (ie hierarchy) with InOther.
```

<a id="sym-1394537"></a>

## UTransformableComponentHandle::GetPrimaryPrerequisite

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 208 · prototype

```
FTickPrerequisite UTransformableComponentHandle::GetPrimaryPrerequisite(const bool bAllowThis=true) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394164)

Комментарий исходника

```
Look for a possible tick function that can be used as a prerequisite.
If bAllowThis is false then the component's tick function is not allowed as a primary prerequisite.
```

<a id="sym-1394538"></a>

## UTransformableComponentHandle::GetFloatChannels

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 211 · prototype

```
TArrayView<FMovieSceneFloatChannel * > UTransformableComponentHandle::GetFloatChannels(const UMovieSceneSection * InSection) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394170)

Комментарий исходника

```
Get the array of float channels for the specified section
```

<a id="sym-1394539"></a>

## UTransformableComponentHandle::GetDoubleChannels

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 213 · prototype

```
TArrayView<FMovieSceneDoubleChannel * > UTransformableComponentHandle::GetDoubleChannels(const UMovieSceneSection * InSection) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394171)

Комментарий исходника

```
Get the array of double channels for the specified section
```

<a id="sym-1394540"></a>

## UTransformableComponentHandle::AddTransformKeys

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 215 · prototype

```
bool UTransformableComponentHandle::AddTransformKeys(const TArray<FFrameNumber> & InFrames,const TArray<FTransform> & InTransforms,const EMovieSceneTransformChannel & InChannels,const FFrameRate & InTickResolution,UMovieSceneSection * InSection,const bool bLocal=true) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394172)

Комментарий исходника

```
Add Transform Keys at the specified times
```

<a id="sym-1394541"></a>

## UTransformableComponentHandle::ResolveBoundObjects

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 223 · prototype

```
void UTransformableComponentHandle::ResolveBoundObjects(FMovieSceneSequenceID LocalSequenceID,TSharedRef<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,UObject * SubObject=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394174)

Комментарий исходника

```
Resolve the bound objects so that any object it references are resovled and correctly set up
```

<a id="sym-1394542"></a>

## UTransformableComponentHandle::Duplicate

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 226 · prototype

```
UTransformableHandle * UTransformableComponentHandle::Duplicate(UObject * NewOuter) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394177)

Комментарий исходника

```
Make a duplicate of myself with this outer
```

<a id="sym-1394543"></a>

## UTransformableComponentHandle::GetLabel

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 230 · prototype

```
FString UTransformableComponentHandle::GetLabel() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394178)

Комментарий исходника

```
Returns labels used for UI.
```

<a id="sym-1394544"></a>

## UTransformableComponentHandle::GetFullLabel

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 231 · prototype

```
FString UTransformableComponentHandle::GetFullLabel() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394179)

<a id="sym-1394545"></a>

## UTransformableComponentHandle::UnregisterDelegates

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 243 · prototype

```
void UTransformableComponentHandle::UnregisterDelegates() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394165)

Комментарий исходника

```
Registers/Unregisters useful delegates to track changes in the Component's transform.
```

<a id="sym-1394546"></a>

## UTransformableComponentHandle::RegisterDelegates

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 244 · prototype

```
void UTransformableComponentHandle::RegisterDelegates()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394166)

<a id="sym-1394547"></a>

## UTransformableComponentHandle::OnActorMoving

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 247 · prototype

```
void UTransformableComponentHandle::OnActorMoving(AActor * InActor)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394167)

<a id="sym-1394548"></a>

## UTransformableComponentHandle::OnPostPropertyChanged

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 248 · prototype

```
void UTransformableComponentHandle::OnPostPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394168)

<a id="sym-1394549"></a>

## UTransformableComponentHandle::OnObjectsReplaced

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 249 · prototype

```
void UTransformableComponentHandle::OnObjectsReplaced(const TMap<UObject *,UObject * > & InOldToNewInstances)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394169)

<a id="sym-1394550"></a>

## UTransformableComponentHandle::GetEvaluationBinding

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandle.h, строка 254 · prototype

```
FComponentEvaluationGraphBinding & UTransformableComponentHandle::GetEvaluationBinding()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394180)

<a id="sym-1394551"></a>

## TransformableHandleUtils::SkipTicking

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandleUtils.h, строка 16 · prototype

```
bool TransformableHandleUtils::SkipTicking()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394184)

Комментарий исходника

```
Returns true if the constraints' evaluation scheme should skip ticking skeletal meshes.
```

<a id="sym-1394552"></a>

## TransformableHandleUtils::TickDependantComponents

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandleUtils.h, строка 19 · prototype

```
void TransformableHandleUtils::TickDependantComponents(USceneComponent * InComponent)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394185)

Комментарий исходника

```
Force ticking all the skeletal meshes related to this component.
```

<a id="sym-1394553"></a>

## TransformableHandleUtils::TickSkeletalMeshComponent

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandleUtils.h, строка 22 · prototype

```
void TransformableHandleUtils::TickSkeletalMeshComponent(USkeletalMeshComponent * InSkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394186)

Комментарий исходника

```
Force ticking InSkeletalMeshComponent.
```

<a id="sym-1394554"></a>

## TransformableHandleUtils::MarkComponentForEvaluation

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandleUtils.h, строка 28 · prototype

```
void TransformableHandleUtils::MarkComponentForEvaluation(const USceneComponent * InSceneComponent,const bool bRecursive=false)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394187)

Комментарий исходника

```
Mark InSceneComponent for animation evaluation.
If bRecursive is true, then all skeletal mesh components up the hierarchy will be marked for evaluation.
```

<a id="sym-1394555"></a>

## TransformableHandleUtils::GetGlobalTransform

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandleUtils.h, строка 31 · prototype

```
FTransform TransformableHandleUtils::GetGlobalTransform(USceneComponent * InSceneComponent,const FName InSocketName)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394188)

<a id="sym-1394556"></a>

## TransformableHandleUtils::EvaluateGlobalTransform

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandleUtils.h, строка 38 · prototype

```
FTransform TransformableHandleUtils::EvaluateGlobalTransform(USceneComponent * InSceneComponent,const FName InSocketName)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394189)

Комментарий исходника

```
Evaluates the global transform of the scene component (composed with a socket component transform if InSocketName is not none).
If any of the component's parent is a skeletal mesh and has a valid evaluator, then it will be used to compose the final transform.
Note that this function will update invalid evaluators if needed.
```

<a id="sym-1394557"></a>

## TransformableHandleUtils::GetGlobalTransform

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandleUtils.h, строка 45 · prototype

```
FTransform TransformableHandleUtils::GetGlobalTransform(const USceneComponent * InSceneComponent,const FName InSocketName)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394191)

Комментарий исходника

```
Returns the global transform of the scene component (composed with a socket component transform if InSocketName is not none).
If the component or one of its parents is a skeletal mesh component and has an invalid evaluator, this function will return the equivalent
of USceneComponent::GetSocketTransform. Otherwise, the evaluators will be used to compose the final transform.
```

<a id="sym-1394558"></a>

## TransformableHandleUtils::EvaluateComponent

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandleUtils.h, строка 48 · prototype

```
const UE::Anim::FAnimationEvaluator & TransformableHandleUtils::EvaluateComponent(USceneComponent * InSceneComponent)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394193)

Комментарий исходника

```
Returns an updated version of InSceneComponent's animation evaluator.
```

<a id="sym-1394559"></a>

## TransformableHandleUtils::EvaluateComponent

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandleUtils.h, строка 51 · prototype

```
const UE::Anim::FAnimationEvaluator & TransformableHandleUtils::EvaluateComponent(USceneComponent * InSceneComponent,const UE::Anim::FAnimationEvaluationTask & InTask)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394194)

Комментарий исходника

```
Returns an updated version of InSceneComponent's animation evaluator and adds the input post-evaluation task if not already added.
```

<a id="sym-1394560"></a>

## TransformableHandleUtils::GetTarget

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableHandleUtils.h, строка 59 · function

```
T * TransformableHandleUtils::GetTarget(const TObjectPtr<UTransformableHandle> & InHandle)
```

AST · строки 59–62

```
61 Возвращает IsValid(InHandle) && InHandle->IsValid() ? Cast<T>(InHandle->GetTarget().Get()) : nullptr
```

<a id="sym-1394561"></a>

## FTransformableRegistry::~FTransformableRegistry

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableRegistry.h, строка 27 · prototype

```
FTransformableRegistry::~FTransformableRegistry()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394195)

<a id="sym-1394562"></a>

## FTransformableRegistry::Get

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableRegistry.h, строка 30 · prototype

```
FTransformableRegistry & FTransformableRegistry::Get()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394196)

Комментарий исходника

```
Get registry singleton
```

<a id="sym-1394563"></a>

## FTransformableRegistry::Register

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableRegistry.h, строка 33 · prototype

```
void FTransformableRegistry::Register(UClass * InClass,CreateHandleFuncT InHandleFunc,GetHashFuncT InHashFunc)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394197)

Комментарий исходника

```
Registers a InClass as transformable object.
```

<a id="sym-1394564"></a>

## FTransformableRegistry::GetHashFunction

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableRegistry.h, строка 36 · prototype

```
GetHashFuncT FTransformableRegistry::GetHashFunction(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394198)

Комментарий исходника

```
Get the associated hash function for that specific class.
```

<a id="sym-1394565"></a>

## FTransformableRegistry::GetCreateFunction

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableRegistry.h, строка 38 · prototype

```
CreateHandleFuncT FTransformableRegistry::GetCreateFunction(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394199)

Комментарий исходника

```
Get the associated handle creation function for that specific class.
```

<a id="sym-1394566"></a>

## FTransformableRegistry::RegisterBaseObjects

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableRegistry.h, строка 44 · prototype

```
void FTransformableRegistry::RegisterBaseObjects()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394201)

Комментарий исходника

```
Registers the basic transformable objects. (called when starting the constraints module).
```

<a id="sym-1394567"></a>

## FTransformableRegistry::UnregisterAllObjects

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableRegistry.h, строка 46 · prototype

```
void FTransformableRegistry::UnregisterAllObjects()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394206)

Комментарий исходника

```
Registers the basic transformable objects. (called when shutting down the constraints module).
```

<a id="sym-1394568"></a>

## FTransformableRegistry::FTransformableRegistry

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableRegistry.h, строка 49 · prototype

```
FTransformableRegistry::FTransformableRegistry()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1394569"></a>

## FTransformableRegistry::FindInfo

Source/Runtime/Experimental/Animation/Constraints/Public/Transform/TransformableRegistry.h, строка 59 · prototype

```
const FTransformableInfo * FTransformableRegistry::FindInfo(const UClass * InClass) const
```

Комментарий исходника

```
Find the associated info for that specific class.
```

<a id="sym-1394570"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Experimental/Chaos/Private/BoneHierarchy.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(USkeletalMeshSimulationComponentLogging)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1394571"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Experimental/Chaos/Private/Chaos/AABBTree.cpp, строка 20 · prototype

```
CSV_DEFINE_CATEGORY(ChaosPhysicsTimers,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1394572"></a>

## Chaos::FBVHParticles::FBVHParticles

Source/Runtime/Experimental/Chaos/Private/Chaos/BVHParticles.cpp, строка 8 · function

```
Chaos::FBVHParticles::FBVHParticles()
```

AST · строки 8–11

```
9 Инициализирует — : FParticles() , MBVH(new TBoundingVolumeHierarchy<FParticles, TArray<int32>>(*this, CollisionParticlesBVHDepth))
11 Пустое тело функции.
```

<a id="sym-1394573"></a>

## Chaos::FBVHParticles::FBVHParticles

Source/Runtime/Experimental/Chaos/Private/Chaos/BVHParticles.cpp, строка 13 · function

```
Chaos::FBVHParticles::FBVHParticles(FBVHParticles && Other)
```

AST · строки 13–16

```
14 Инициализирует — : FParticles(MoveTemp(Other)) , MBVH(new TBoundingVolumeHierarchy<FParticles, TArray<int32>>(MoveTemp(*Other.MBVH)))
16 Пустое тело функции.
```

<a id="sym-1394574"></a>

## Chaos::FBVHParticles::FBVHParticles

Source/Runtime/Experimental/Chaos/Private/Chaos/BVHParticles.cpp, строка 18 · function

```
Chaos::FBVHParticles::FBVHParticles(FParticles && Other)
```

AST · строки 18–21

```
19 Инициализирует — : FParticles(MoveTemp(Other)) , MBVH(new TBoundingVolumeHierarchy<FParticles, TArray<int32>>(*this, CollisionParticlesBVHDepth))
21 Пустое тело функции.
```

<a id="sym-1394575"></a>

## Chaos::FBVHParticles::~FBVHParticles

Source/Runtime/Experimental/Chaos/Private/Chaos/BVHParticles.cpp, строка 23 · function

```
Chaos::FBVHParticles::~FBVHParticles()
```

AST · строки 23–26

```
25 Операция — delete MBVH
```

<a id="sym-1394576"></a>

## Chaos::FBVHParticles::operator =

Source/Runtime/Experimental/Chaos/Private/Chaos/BVHParticles.cpp, строка 28 · function

```
FBVHParticles & Chaos::FBVHParticles::operator =(const FBVHParticles & Other)
```

Границы Ctags · строки 28–32

```
30 Записывает в *this значение FBVHParticles(Other)
31 Возвращает *this
```

<a id="sym-1394577"></a>

## Chaos::FBVHParticles::operator =

Source/Runtime/Experimental/Chaos/Private/Chaos/BVHParticles.cpp, строка 34 · function

```
FBVHParticles & Chaos::FBVHParticles::operator =(FBVHParticles && Other)
```

Границы Ctags · строки 34–39

```
36 Записывает в *MBVH значение MoveTemp(*Other.MBVH)
37 Вызывает FParticles::operator=(static_cast<FParticles&&>(Other))
38 Возвращает *this
```

<a id="sym-1394578"></a>

## Chaos::FBVHParticles::FBVHParticles

Source/Runtime/Experimental/Chaos/Private/Chaos/BVHParticles.cpp, строка 41 · function

```
Chaos::FBVHParticles::FBVHParticles(const FBVHParticles & Other)
```

AST · строки 41–50

```
42 Инициализирует — : FParticles()
44 Вызывает AddParticles(Other.Size())
45 Цикл — for(int32 i = Other.Size() - 1; 0 <= i; i--)
47   Вызывает SetX(i, Other.GetX(i))
49 Записывает в MBVH значение new TBoundingVolumeHierarchy<FParticles, TArray<int32>>(*this, CollisionParticlesBVHDepth)
```

<a id="sym-1394579"></a>

## Chaos::FBVHParticles::UpdateAccelerationStructures

Source/Runtime/Experimental/Chaos/Private/Chaos/BVHParticles.cpp, строка 52 · function

```
void Chaos::FBVHParticles::UpdateAccelerationStructures()
```

Передаёт управление MBVH->UpdateHierarchy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает MBVH->UpdateHierarchy()
```

<a id="sym-1394580"></a>

## Chaos::FBVHParticles::FindAllIntersections

Source/Runtime/Experimental/Chaos/Private/Chaos/BVHParticles.cpp, строка 57 · function

```
const TArray<int32> Chaos::FBVHParticles::FindAllIntersections(const FAABB3 & Object) const
```

Возвращает результат MBVH->FindAllIntersections с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает MBVH->FindAllIntersections(Object)
```

<a id="sym-1394581"></a>

## Chaos::FBVHParticles::Serialize

Source/Runtime/Experimental/Chaos/Private/Chaos/BVHParticles.cpp, строка 62 · function

```
void Chaos::FBVHParticles::Serialize(FChaosArchive & Ar)
```

AST · строки 62–66

```
64 Вызывает FParticles::Serialize(Ar)
65 Операция — Ar << *MBVH
```

<a id="sym-1394582"></a>

## Chaos::TBoundingVolumeHierarchy::TBoundingVolumeHierarchy

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 23 · function

```
Chaos::TBoundingVolumeHierarchy::TBoundingVolumeHierarchy(const OBJECT_ARRAY & Objects,const int32 MaxLevels,const bool bUseVelocity,const T Dt)
```

AST · строки 23–30

```
24 Инициализирует — : MObjects(&Objects), MMaxLevels(MaxLevels)
26 Если (GetObjectCount(Objects) > 0)
28   Вызывает UpdateHierarchy(DefaultAllowMultipleSplitting, bUseVelocity, DefaultDt)
```

<a id="sym-1394583"></a>

## Chaos::TBoundingVolumeHierarchy::TBoundingVolumeHierarchy

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 33 · function

```
Chaos::TBoundingVolumeHierarchy::TBoundingVolumeHierarchy(const OBJECT_ARRAY & Objects,const TArray<uint32> & ActiveIndices,const int32 MaxLevels,const bool bUseVelocity,const T Dt)
```

AST · строки 33–40

```
34 Инициализирует — : MObjects(&Objects), MMaxLevels(MaxLevels)
36 Если (GetObjectCount(Objects) > 0)
38   Вызывает UpdateHierarchy(ActiveIndices, DefaultAllowMultipleSplitting, bUseVelocity, DefaultDt)
```

<a id="sym-1394584"></a>

## Chaos::TBoundingVolumeHierarchy::GetWorldSpaceBoundingBox

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 43 · function

```
const TAABB<T,d> & Chaos::TBoundingVolumeHierarchy::GetWorldSpaceBoundingBox(const TGeometryParticles<T,d> & InParticles,const int32 Index)
```

Возвращает результат Chaos::GetWorldSpaceBoundingBox с аргументами InParticles, Index, MWorldSpaceBoxes. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 43–46

```
45 Возвращает Chaos::GetWorldSpaceBoundingBox(InParticles, Index, MWorldSpaceBoxes)
```

<a id="sym-1394585"></a>

## Chaos::DrawNodeRecursive

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 50 · function

```
void Chaos::DrawNodeRecursive(ISpacialDebugDrawInterface<T> * InInterface,const TBVHNode<T,d> & InNode,const TArray<TBVHNode<T,d>> & InAllNodes)
```

AST · строки 50–60

```
52 Объявляет — TAABB<T, d> Box(InNode.MMin, InNode.MMax);
54 Вызывает InInterface->Box(Box, { 1.0f, 1.0f, 1.0f }, 1.0f)
56 Перебор — for(const int32 Child : InNode.MChildren)
58   Вызывает DrawNodeRecursive(InInterface, InAllNodes[Child], InAllNodes)
```

<a id="sym-1394586"></a>

## Chaos::Chaos::TBoundingVolumeHierarchy::DebugDraw

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 63 · function

```
void Chaos::Chaos::TBoundingVolumeHierarchy::DebugDraw(ISpacialDebugDrawInterface<T> * InInterface) const
```

Границы Ctags · строки 63–69

```
65 Если (Elements.Num() > 0)
67   Вызывает DrawNodeRecursive(InInterface, Elements[0], Elements)
```

<a id="sym-1394587"></a>

## Chaos::MakeNewLeaf

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 73 · function

```
TArray<int32> Chaos::MakeNewLeaf(const OBJECT_ARRAY & Objects,const TArray<int32> & AllObjects,const TArray<int32> *)
```

AST · строки 73–76

```
75 Возвращает TArray<int32>(AllObjects)
```

<a id="sym-1394588"></a>

## Chaos::MakeNewLeaf

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 79 · function

```
TBoundingVolume<TPayloadType,T,d> Chaos::MakeNewLeaf(const OBJECT_ARRAY & Objects,const TArray<int32> & AllObjects,const TBoundingVolume<TPayloadType,T,d> *)
```

AST · строки 79–90

```
81 Ветка препроцессора — #if CHAOS_PARTICLEHANDLE_TODO
83   Возвращает TBoundingVolume<OBJECT_ARRAY, TPayloadType, T, d>(Objects, reinterpret_cast<const TArray<uint32>&>(AllObjects))
84   Ветка препроцессора — #else
85     Объявляет — TArray<TSOAView<OBJECT_ARRAY>> SOAs;
86     Вызывает SOAs.Add(TSOAView<OBJECT_ARRAY>(const_cast<OBJECT_ARRAY*>(&Objects)))
88     Возвращает TBoundingVolume<TPayloadType, T, d>(MakeParticleView<OBJECT_ARRAY>(MoveTemp(SOAs)))
```

<a id="sym-1394589"></a>

## Chaos::TBoundingVolumeHierarchy::UpdateHierarchy

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 93 · function

```
void Chaos::TBoundingVolumeHierarchy::UpdateHierarchy(const bool bAllowMultipleSplitting,const bool bUseVelocity,const T Dt)
```

AST · строки 93–119

```
95 Объявляет — const int32 NumObjects = GetObjectCount(*MObjects);
97 Вызывает MScratchAllObjects.Reset()
98 Вызывает Leafs.Reset()
100 Вызывает MGlobalObjects.Reset()
101 Цикл — for(int32 Idx = 0; Idx < NumObjects; ++Idx) //todo: check for disabled objects if possible? (this is what BV does)
103   Если (IsDisabled(*MObjects, Idx))
105     Переходит к следующей итерации — continue;
108   Если (HasBoundingBox(*MObjects, Idx))
110     Вызывает MScratchAllObjects.Add(Idx)
112   Иначе
114     Вызывает MGlobalObjects.Add(Idx)
118 Вызывает UpdateHierarchyImp(MScratchAllObjects, bAllowMultipleSplitting, bUseVelocity, Dt)
```

<a id="sym-1394590"></a>

## Chaos::TBoundingVolumeHierarchy::UpdateHierarchy

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 122 · function

```
void Chaos::TBoundingVolumeHierarchy::UpdateHierarchy(const TArray<uint32> & ActiveIndices,const bool bAllowMultipleSplitting,const bool bUseVelocity,const T Dt)
```

AST · строки 122–144

```
124 Объявляет — const int32 NumObjects = ActiveIndices.Num();
126 Вызывает MScratchAllObjects.Reset()
127 Вызывает MScratchAllObjects.Reserve(NumObjects)
129 Вызывает MGlobalObjects.Reset()
130 Перебор — for(uint32 Idx : ActiveIndices)
132   Вызывает check(!IsDisabled(*MObjects, Idx))
133   Если (HasBoundingBox(*MObjects, Idx))
135     Вызывает MScratchAllObjects.Add(Idx)
137   Иначе
139     Вызывает MGlobalObjects.Add(Idx)
143 Вызывает UpdateHierarchyImp(MScratchAllObjects, bAllowMultipleSplitting, bUseVelocity, Dt)
```

<a id="sym-1394591"></a>

## Chaos::TBoundingVolumeHierarchy::UpdateHierarchyImp

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 147 · function

```
void Chaos::TBoundingVolumeHierarchy::UpdateHierarchyImp(const TArray<int32> & AllObjects,const bool bAllowMultipleSplitting,const bool bUseVelocity,const T Dt)
```

AST · строки 147–183

```
149 Вызывает Elements.Reset()
150 Вызывает MWorldSpaceBoxes.Reset()
152 Если (!AllObjects.Num())
154   Завершает вызов без значения
156 Вызывает ComputeAllWorldSpaceBoundingBoxes(*MObjects, AllObjects, bUseVelocity, Dt, MWorldSpaceBoxes)
158 Объявляет — int32 Axis;
159 Объявляет — const TAABB<T, d> GlobalBox = ComputeGlobalBoxAndSplitAxis(*MObjects, AllObjects, MWorldSpaceBoxes, bAllowMultipleSplitting, Axis);
161 Объявляет — TBVHNode<T, d> RootNode;
162 Записывает в RootNode.MMin значение GlobalBox.Min()
163 Записывает в RootNode.MMax значение GlobalBox.Max()
164 Записывает в RootNode.MAxis значение Axis
165 Записывает в RootNode.LeafIndex значение INDEX_NONE
166 Вызывает Elements.Add(RootNode)
167 Если (AllObjects.Num() > MIN_NUM_OBJECTS)
169   Объявляет — int32 StartIndex = GenerateNextLevel(GlobalBox.Min(), GlobalBox.Max(), AllObjects, Axis, 1, bAllowMultipleSplitting, Elements, Leafs);
170   Цикл — for(int32 i = 0; i < (Axis == -1 ? 8 : 2); i++)
172     Вызывает Elements[0].MChildren.Add(StartIndex + i)
175 Иначе
177   Записывает в Elements[0].LeafIndex значение Leafs.Num()
178   Вызывает Leafs.Add(MakeNewLeaf<OBJECT_ARRAY, T, d, TPayloadType>(*MObjects, AllObjects, static_cast<LEAF_TYPE*>(nullptr)))
180 Вызывает check(Elements[0].LeafIndex < Leafs.Num() || Elements[0].MChildren.Num() > 0)
181 Вызывает UE_LOGF(LogChaos, Verbose, "Generated Tree with %d Nodes", Elements.Num())
```

<a id="sym-1394592"></a>

## Chaos::FindAllIntersectionsLeafHelper

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 186 · function

```
TArray<int32> Chaos::FindAllIntersectionsLeafHelper(const TArray<int32> & Leaf,const TVector<T,d> & Point)
```

AST · строки 186–189

```
188 Возвращает Leaf
```

<a id="sym-1394593"></a>

## Chaos::FindAllIntersectionsLeafHelper

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 192 · function

```
TArray<int32> Chaos::FindAllIntersectionsLeafHelper(const TBoundingVolume<TPayloadType,T,d> & Leaf,const TVector<T,d> & Point)
```

AST · строки 192–200

```
194 Ветка препроцессора — #if CHAOS_PARTICLEHANDLE_TODO
195   Возвращает Leaf.FindAllIntersections(Point)
196   Ветка препроцессора — #else
197     Вызывает check(false)
198     Возвращает TArray<int32>()
```

<a id="sym-1394594"></a>

## Chaos::TBoundingVolumeHierarchy::FindAllIntersectionsHelper

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 203 · function

```
TArray<int32> Chaos::TBoundingVolumeHierarchy::FindAllIntersectionsHelper(const TBVHNode<T,d> & MyNode,const TVector<T,d> & Point) const
```

AST · строки 203–231

```
205 Объявляет — TAABB<T, d> MBox(MyNode.MMin, MyNode.MMax);
206 Если (MBox.SignedDistance(Point) > 0)
208   Возвращает TArray<int32>()
210 Если (MyNode.MChildren.Num() == 0)
212   Возвращает FindAllIntersectionsLeafHelper<OBJECT_ARRAY, TPayloadType, T, d>(Leafs[MyNode.LeafIndex], Point)
214 Объявляет — const TVector<T, d> ObjectCenter = MBox.Center();
215 Объявляет — int32 Child = 0;
216 Если (MyNode.MAxis >= 0)
218   Если (Point[MyNode.MAxis] > ObjectCenter[MyNode.MAxis])
219     Обновляет Child операцией += с 1
221 Иначе
223   Если (Point[0] > ObjectCenter[0])
224     Обновляет Child операцией += с 1
225   Если (Point[1] > ObjectCenter[1])
226     Обновляет Child операцией += с 2
227   Если (Point[2] > ObjectCenter[2])
228     Обновляет Child операцией += с 4
230 Возвращает FindAllIntersectionsHelper(Elements[MyNode.MChildren[Child]], Point)
```

<a id="sym-1394595"></a>

## Chaos::IntersectsHelper

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 234 · function

```
bool Chaos::IntersectsHelper(const TAABB<T,d> & WorldSpaceBox,const TAABB<T,d> & LocalBox)
```

Возвращает результат WorldSpaceBox.Intersects с аргументами LocalBox. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает WorldSpaceBox.Intersects(LocalBox)
```

<a id="sym-1394596"></a>

## Chaos::IntersectsHelper

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 240 · function

```
bool Chaos::IntersectsHelper(const TAABB<T,d> & WorldSpaceBox,const TSpatialRay<T,d> & Ray)
```

AST · строки 240–250

```
243 Объявляет — const FBox VolumeBox(WorldSpaceBox.Min(), WorldSpaceBox.Max());
244 Объявляет — FVector Hit;
245 Объявляет — FVector Normal;
246 Объявляет — FRealSingle Time;
247 Возвращает FMath::LineExtentBoxIntersection(VolumeBox, Ray.Start, Ray.End, FVector::ZeroVector, Hit, Normal, Time)
```

<a id="sym-1394597"></a>

## Chaos::TSpecializeParticlesHelper::AccumulateChildrenResults

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 256 · function

```
void Chaos::TSpecializeParticlesHelper::AccumulateChildrenResults(TArray<int32> & AccumIntersectionList,const TArray<int32> & PotentialChildren,const QUERY_OBJECT & QueryObject,const TMap<int32,TAABB<T,d>> & WorldSpaceBoxes)
```

AST · строки 256–265

```
258 Перебор — for(int32 ChildIndex : PotentialChildren)
260   Если (IntersectsHelper(WorldSpaceBoxes[ChildIndex], QueryObject))
262     Вызывает AccumIntersectionList.Add(ChildIndex)
```

<a id="sym-1394598"></a>

## Chaos::TSpecializeParticlesHelper::AccumulateChildrenResults

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 275 · function

```
void Chaos::TSpecializeParticlesHelper::AccumulateChildrenResults(TArray<int32> & AccumIntersectionList,const TArray<int32> & PotentialChildren,const QUERY_OBJECT & QueryObject,const TMap<int32,TAABB<T,d>> & WorldSpaceBoxes)
```

AST · строки 275–291

```
277 Если (CheckBox)
279   Перебор — for(int32 ChildIndex : PotentialChildren)
281     Если (IntersectsHelper(WorldSpaceBoxes[ChildIndex], QueryObject))
283       Вызывает AccumIntersectionList.Add(ChildIndex)
287 Иначе
289   Вызывает AccumIntersectionList.Append(PotentialChildren)
```

<a id="sym-1394599"></a>

## Chaos::FindAllIntersectionsLeafHelper

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 295 · function

```
TArray<int32> Chaos::FindAllIntersectionsLeafHelper(const TArray<int32> & Leaf,const QUERY_OBJECT & QueryObject)
```

AST · строки 295–298

```
297 Возвращает Leaf
```

<a id="sym-1394600"></a>

## Chaos::FindAllIntersectionsLeafHelper

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 301 · function

```
TArray<int32> Chaos::FindAllIntersectionsLeafHelper(const TBoundingVolume<TPayloadType,T,d> & Leaf,const QUERY_OBJECT & QueryObject)
```

AST · строки 301–308

```
303 Ветка препроцессора — #if CHAOS_PARTICLEHANDLE_TODO
304   Возвращает Leaf.FindAllIntersectionsImp(QueryObject)
305   Ветка препроцессора — #else
306     Возвращает TArray<int32>()
```

<a id="sym-1394601"></a>

## Chaos::TBoundingVolumeHierarchy::FindAllIntersectionsHelperRecursive

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 315 · function

```
void Chaos::TBoundingVolumeHierarchy::FindAllIntersectionsHelperRecursive(const TBVHNode<T,d> & MyNode,const QUERY_OBJECT & QueryObject,TArray<int32> & AccumulateElements) const
```

AST · строки 315–333

```
317 Объявляет — TAABB<T, d> MBox(MyNode.MMin, MyNode.MMax);
318 Если (!IntersectsHelper(MBox, QueryObject))
320   Завершает вызов без значения
322 Если (MyNode.MChildren.Num() == 0)
324   Вызывает TSpecializeParticlesHelper<OBJECT_ARRAY>::AccumulateChildrenResults(AccumulateElements, FindAllIntersectionsLeafHelper<OBJECT_ARRAY, TPayloadType, T, d>(Leafs[MyNode.LeafIndex], QueryObject), QueryObject, MWorldSpaceBoxes)
325   Завершает вызов без значения
328 Объявляет — int32 NumChildren = MyNode.MChildren.Num();
329 Цикл — for(int32 Child = 0; Child < NumChildren; ++Child)
331   Вызывает FindAllIntersectionsHelperRecursive(Elements[MyNode.MChildren[Child]], QueryObject, AccumulateElements)
```

<a id="sym-1394602"></a>

## Chaos::TBoundingVolumeHierarchy::FindAllIntersectionsHelper

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 339 · function

```
TArray<int32> Chaos::TBoundingVolumeHierarchy::FindAllIntersectionsHelper(const TBVHNode<T,d> & MyNode,const TAABB<T,d> & ObjectBox) const
```

AST · строки 339–355

```
341 Объявляет — TArray<int32> IntersectionList;
342 Вызывает FindAllIntersectionsHelperRecursive(MyNode, ObjectBox, IntersectionList)
344 Вызывает IntersectionList.Sort()
346 Цикл — for(int32 i = IntersectionList.Num() - 1; i > 0; i--)
348   Если (IntersectionList[i] == IntersectionList[i - 1])
350     Вызывает IntersectionList.RemoveAtSwap(i, EAllowShrinking::No)
354 Возвращает IntersectionList
```

<a id="sym-1394603"></a>

## Chaos::TBoundingVolumeHierarchy::FindAllIntersectionsHelper

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 358 · function

```
TArray<int32> Chaos::TBoundingVolumeHierarchy::FindAllIntersectionsHelper(const TBVHNode<T,d> & MyNode,const TSpatialRay<T,d> & Ray) const
```

AST · строки 358–374

```
360 Объявляет — TArray<int32> IntersectionList;
361 Вызывает FindAllIntersectionsHelperRecursive(MyNode, Ray, IntersectionList)
363 Вызывает IntersectionList.Sort()
365 Цикл — for(int32 i = IntersectionList.Num() - 1; i > 0; i--)
367   Если (IntersectionList[i] == IntersectionList[i - 1])
369     Вызывает IntersectionList.RemoveAtSwap(i, EAllowShrinking::No)
373 Возвращает IntersectionList
```

<a id="sym-1394604"></a>

## Chaos::TBoundingVolumeHierarchy::FindAllIntersections

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 377 · function

```
TArray<int32> Chaos::TBoundingVolumeHierarchy::FindAllIntersections(const TGeometryParticles<T,d> & InParticles,const int32 i) const
```

AST · строки 377–380

```
379 Возвращает FindAllIntersections(Chaos::GetWorldSpaceBoundingBox(InParticles, i, MWorldSpaceBoxes))
```

<a id="sym-1394605"></a>

## Chaos::FSplitCount::FSplitCount

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 385 · function

```
Chaos::FSplitCount::FSplitCount()
```

AST · строки 385–392

```
387 Цикл — for(int i = 0; i < d; ++i)
389   Записывает в Neg[i] значение 0
390   Записывает в Pos[i] значение 0
```

<a id="sym-1394606"></a>

## Chaos::AccumulateNextLevelCount

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 399 · function

```
void Chaos::AccumulateNextLevelCount(const TAABB<T,d> & Box,const TVector<T,d> & MidPoint,FSplitCount<d> & Counts)
```

AST · строки 399–407

```
402 Цикл — for(int32 i = 0; i < d; ++i)
404   Обновляет Counts.Neg[i] операцией += с (Box.Max()[i] < MidPoint[i] || Box.Min()[i] < MidPoint[i]) ? 1 : 0
405   Обновляет Counts.Pos[i] операцией += с (Box.Min()[i] > MidPoint[i] || Box.Max()[i] > MidPoint[i]) ? 1 : 0
```

<a id="sym-1394607"></a>

## Chaos::TBoundingVolumeHierarchy::GenerateNextLevel

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 410 · function

```
int32 Chaos::TBoundingVolumeHierarchy::GenerateNextLevel(const TVector<T,d> & GlobalMin,const TVector<T,d> & GlobalMax,const TArray<int32> & Objects,const int32 Axis,const int32 Level,const bool AllowMultipleSplitting,TArray<TBVHNode<T,d>> & OutElements,TArray<LEAF_TYPE> & OutLeafs)
```

AST · строки 410–573

```
412 Если (Axis == -1)
414   Возвращает GenerateNextLevel(GlobalMin, GlobalMax, Objects, Level, OutElements, OutLeafs)
417 Объявляет — TBVHNode<T, d> LocalElements[2];
418 Объявляет — TArray<int32> LocalObjects[2];
419 Объявляет — LEAF_TYPE LocalLeafs[2];
421 Объявляет — TAABB<T, d> GlobalBox(GlobalMin, GlobalMax);
422 Объявляет — const TVector<T, d> WorldCenter = GlobalBox.Center();
426 Объявляет — TAABB<T, d> NextLevelBounds[2];
427 Объявляет — TVector<T, d> NextLevelCenters[2];
428 Объявляет — FSplitCount<d> NextLevelCounts[2];
429 Цикл — for (int32 i = 0; i < 2; ++i)
431   Объявляет — TVector<T, d> Min = GlobalBox.Min();
432   Объявляет — TVector<T, d> Max = GlobalBox.Max();
433   Если (i == 0)
435     Записывает в Max[Axis] значение WorldCenter[Axis]
437   Иначе
439     Записывает в Min[Axis] значение WorldCenter[Axis]
442   Записывает в NextLevelBounds[i] значение TAABB<T, d>(Min, Max)
443   Записывает в NextLevelCenters[i] значение T(0.5) * (Min + Max)
448 Цикл — for(int32 i = 0; i < Objects.Num(); ++i)
450   Вызывает check(Objects[i] >= 0 && Objects[i] < GetObjectCount(*MObjects))
451   Объявляет — const TAABB<T, d>& ObjectBox = Chaos::GetWorldSpaceBoundingBox(*MObjects, Objects[i], MWorldSpaceBoxes);
454   Объявляет — bool MinA = false;
455   Объявляет — bool MaxA = false;
456   Если (ObjectBox.Min()[Axis] < WorldCenter[Axis])
458     Записывает в MinA значение true
460   Если (ObjectBox.Max()[Axis] >= WorldCenter[Axis])
462     Записывает в MaxA значение true
466   Вызывает ensure(MinA || MaxA)
470   Если (MinA)
472     Вызывает LocalObjects[0].Add(Objects[i])
473     Вызывает AccumulateNextLevelCount(ObjectBox, NextLevelCenters[0], NextLevelCounts[0])
475   Если (MaxA)
477     Вызывает LocalObjects[1].Add(Objects[i])
478     Вызывает AccumulateNextLevelCount(ObjectBox, NextLevelCenters[1], NextLevelCounts[1])
484 Объявляет — TArray<TBVHNode<T, d>> ChildElements[2];
485 Объявляет — TArray<LEAF_TYPE> ChildLeafs[2];
486 Объявляет — int32 ChildStartIndex[2] = { INDEX_NONE, INDEX_NONE };
487 Вызывает PhysicsParallelFor(2, [this, &LocalElements, &LocalObjects, &LocalLeafs, &ChildStartIndex, &ChildElements, &ChildLeafs, &Objects, Level, &NextLevelBounds, &NextLevelCounts, &AllowMultipleSplitting] (int32 GroupIndex) { LocalElements[GroupIndex].MMin = NextLevelBounds[GroupIndex].Min(); LocalElements[GroupIndex].MMax = NextLevelBounds[GroupIndex].Max(); LocalElements[GroupIndex].MAxis = -1; LocalElements[GroupIndex].LeafIndex = INDEX_NONE; if(LocalObjects[GroupIndex].Num() > MIN_NUM_OBJECTS && Level < MMaxLevels && LocalObjects[GroupIndex].Num() < Objects.Num()) { //we pick the axis that gives us the most culled even in the case when it goes in the wrong direction (GroupIndex.e the biggest min) int32 BestAxis = 0; int32 MaxCulled = 0; for(int32 LocalAxis = 0; LocalAxis < d; ++LocalAxis) { int32 CulledWorstCase = FMath::Min(NextLevelCounts[GroupIndex].Neg[LocalAxis], NextLevelCounts[GroupIndex].Pos[LocalAxis]); if(CulledWorstCase > MaxCulled) { MaxCulled = CulledWorstCase; BestAxis = LocalAxis; } } //todo(ocohen): use multi split when counts are very close int32 NextAxis = BestAxis; LocalElements[GroupIndex].MAxis = NextAxis; ChildStartIndex[GroupIndex] = GenerateNextLevel( LocalElements[GroupIndex].MMin, LocalElements[GroupIndex].MMax, LocalObjects[GroupIndex], NextAxis, Level + 1, AllowMultipleSplitting, ChildElements[GroupIndex], ChildLeafs[GroupIndex]); } else { LocalLeafs[GroupIndex] = MakeNewLeaf<OBJECT_ARRAY, T, d, TPayloadType>( *MObjects, LocalObjects[GroupIndex], static_cast<LEAF_TYPE*>(nullptr)); } })
533 Цикл — for(int32 GroupIndex = 0; GroupIndex < 2; ++GroupIndex)
535   Если (ChildStartIndex[GroupIndex] != INDEX_NONE)
537     Объявляет — const int32 ElemOffset = OutElements.Num();
538     Объявляет — const int32 LeafOffset = OutLeafs.Num();
539     Перебор — for(TBVHNode<T, d>& ChildNode : ChildElements[GroupIndex])
541       Если (ChildNode.MChildren.Num() > 0)
543         Перебор — for(int32& GrandChildIndex : ChildNode.MChildren)
545           Обновляет GrandChildIndex операцией += с ElemOffset
548       Иначе
550         Обновляет ChildNode.LeafIndex операцией += с LeafOffset
553     Вызывает OutElements.Append(MoveTemp(ChildElements[GroupIndex]))
554     Вызывает OutLeafs.Append(MoveTemp(ChildLeafs[GroupIndex]))
556     Объявляет — const int32 ChildRoot = ChildStartIndex[GroupIndex] + ElemOffset;
557     Цикл — for(int32 j = 0; j < (LocalElements[GroupIndex].MAxis == -1 ? 8 : 2); j++)
559       Вызывает LocalElements[GroupIndex].MChildren.Add(ChildRoot + j)
562   Иначе
564     Записывает в LocalElements[GroupIndex].LeafIndex значение OutLeafs.Num()
565     Вызывает OutLeafs.Add(MoveTemp(LocalLeafs[GroupIndex]))
567   Вызывает check(LocalElements[GroupIndex].LeafIndex < OutLeafs.Num() || LocalElements[GroupIndex].MChildren.Num() > 0)
569 Объявляет — const int32 MinElem = OutElements.Num();
570 Вызывает OutElements.Add(MoveTemp(LocalElements[0]))
571 Вызывает OutElements.Add(MoveTemp(LocalElements[1]))
572 Возвращает MinElem
```

<a id="sym-1394608"></a>

## Chaos::TBoundingVolumeHierarchy::GenerateNextLevel::__anon065746f70102

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 490 · function

```
Chaos::TBoundingVolumeHierarchy::GenerateNextLevel::__anon065746f70102(int32 GroupIndex)
```

Лямбда AST · строки 490–529

```
488 Захват лямбды — [this, &LocalElements, &LocalObjects, &LocalLeafs, &ChildStartIndex, &ChildElements, &ChildLeafs, &Objects, Level, &NextLevelBounds, &NextLevelCounts, &AllowMultipleSplitting]
491 Записывает в LocalElements[GroupIndex].MMin значение NextLevelBounds[GroupIndex].Min()
492 Записывает в LocalElements[GroupIndex].MMax значение NextLevelBounds[GroupIndex].Max()
493 Записывает в LocalElements[GroupIndex].MAxis значение -1
494 Записывает в LocalElements[GroupIndex].LeafIndex значение INDEX_NONE
495 Если (LocalObjects[GroupIndex].Num() > MIN_NUM_OBJECTS && Level < MMaxLevels && LocalObjects[GroupIndex].Num() < Objects.Num())
498   Объявляет — int32 BestAxis = 0;
499   Объявляет — int32 MaxCulled = 0;
500   Цикл — for(int32 LocalAxis = 0; LocalAxis < d; ++LocalAxis)
502     Объявляет — int32 CulledWorstCase = FMath::Min(NextLevelCounts[GroupIndex].Neg[LocalAxis], NextLevelCounts[GroupIndex].Pos[LocalAxis]);
503     Если (CulledWorstCase > MaxCulled)
505       Записывает в MaxCulled значение CulledWorstCase
506       Записывает в BestAxis значение LocalAxis
511   Объявляет — int32 NextAxis = BestAxis;
512   Записывает в LocalElements[GroupIndex].MAxis значение NextAxis
513   Записывает в ChildStartIndex[GroupIndex] значение GenerateNextLevel( LocalElements[GroupIndex].MMin, LocalElements[GroupIndex].MMax, LocalObjects[GroupIndex], NextAxis, Level + 1, AllowMultipleSplitting, ChildElements[GroupIndex], ChildLeafs[GroupIndex])
522 Иначе
524   Записывает в LocalLeafs[GroupIndex] значение MakeNewLeaf<OBJECT_ARRAY, T, d, TPayloadType>( *MObjects, LocalObjects[GroupIndex], static_cast<LEAF_TYPE*>(nullptr))
```

<a id="sym-1394609"></a>

## Chaos::TBoundingVolumeHierarchy::GenerateNextLevel

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 576 · function

```
int32 Chaos::TBoundingVolumeHierarchy::GenerateNextLevel(const TVector<T,d> & GlobalMin,const TVector<T,d> & GlobalMax,const TArray<int32> & Objects,const int32 Level,TArray<TBVHNode<T,d>> & OutElements,TArray<LEAF_TYPE> & OutLeafs)
```

AST · строки 576–771

```
578 Объявляет — TArray<TBVHNode<T, d>> LocalElements;
579 Объявляет — TArray<TArray<int32>> LocalObjects;
580 Объявляет — TArray<LEAF_TYPE> LocalLeafs;
581 Вызывает LocalElements.SetNum(8)
582 Вызывает LocalObjects.SetNum(8)
583 Вызывает LocalLeafs.SetNum(8)
584 Объявляет — TAABB<T, d> GlobalBox(GlobalMin, GlobalMax);
585 Объявляет — const TVector<T, d> WorldCenter = GlobalBox.Center();
586 Цикл — for(int32 i = 0; i < Objects.Num(); ++i)
588   Вызывает check(Objects[i] >= 0 && Objects[i] < GetObjectCount(*MObjects))
589   Объявляет — const TAABB<T, d>& ObjectBox = Chaos::GetWorldSpaceBoundingBox(*MObjects, Objects[i], MWorldSpaceBoxes);
590   Объявляет — const TVector<T, d> ObjectCenter = ObjectBox.Center();
591   Объявляет — bool MinX = false, MaxX = false, MinY = false, MaxY = false, MinZ = false, MaxZ = false;
592   Если (ObjectBox.Min()[0] < WorldCenter[0])
594     Записывает в MinX значение true
596   Если (ObjectBox.Max()[0] >= WorldCenter[0])
598     Записывает в MaxX значение true
600   Если (ObjectBox.Min()[1] < WorldCenter[1])
602     Записывает в MinY значение true
604   Если (ObjectBox.Max()[1] >= WorldCenter[1])
606     Записывает в MaxY значение true
608   Если (ObjectBox.Min()[2] < WorldCenter[2])
610     Записывает в MinZ значение true
612   Если (ObjectBox.Max()[2] >= WorldCenter[2])
614     Записывает в MaxZ значение true
616   Вызывает check(MinX || MaxX)
617   Вызывает check(MinY || MaxY)
618   Вызывает check(MinZ || MaxZ)
619   Если (MinX && MinY && MinZ)
621     Вызывает LocalObjects[0].Add(Objects[i])
623   Если (MaxX && MinY && MinZ)
625     Вызывает LocalObjects[1].Add(Objects[i])
627   Если (MinX && MaxY && MinZ)
629     Вызывает LocalObjects[2].Add(Objects[i])
631   Если (MaxX && MaxY && MinZ)
633     Вызывает LocalObjects[3].Add(Objects[i])
635   Если (MinX && MinY && MaxZ)
637     Вызывает LocalObjects[4].Add(Objects[i])
639   Если (MaxX && MinY && MaxZ)
641     Вызывает LocalObjects[5].Add(Objects[i])
643   Если (MinX && MaxY && MaxZ)
645     Вызывает LocalObjects[6].Add(Objects[i])
647   Если (MaxX && MaxY && MaxZ)
649     Вызывает LocalObjects[7].Add(Objects[i])
655 Объявляет — TArray<TBVHNode<T, d>> ChildElements[8];
656 Объявляет — TArray<LEAF_TYPE> ChildLeafs[8];
657 Объявляет — int32 ChildStartIndex[8] = { INDEX_NONE, INDEX_NONE, INDEX_NONE, INDEX_NONE, INDEX_NONE, INDEX_NONE, INDEX_NONE, INDEX_NONE };
658 Вызывает PhysicsParallelFor(8, [this, &LocalElements, &LocalObjects, &LocalLeafs, &ChildStartIndex, &ChildElements, &ChildLeafs, &Objects, Level, &GlobalBox, &WorldCenter] (int32 GroupIndex) { TVector<T, d> Min = GlobalBox.Min(); TVector<T, d> Max = GlobalBox.Max(); if(GroupIndex % 2 == 0) { Max[0] = WorldCenter[0]; } else { Min[0] = WorldCenter[0]; } if((GroupIndex / 2) % 2 == 0) { Max[1] = WorldCenter[1]; } else { Min[1] = WorldCenter[1]; } if(GroupIndex < 4) { Max[2] = WorldCenter[2]; } else { Min[2] = WorldCenter[2]; } LocalElements[GroupIndex].MMin = Min; LocalElements[GroupIndex].MMax = Max; LocalElements[GroupIndex].MAxis = -1; LocalElements[GroupIndex].LeafIndex = INDEX_NONE; if(LocalObjects[GroupIndex].Num() > MIN_NUM_OBJECTS && Level < MMaxLevels && LocalObjects[GroupIndex].Num() < Objects.Num()) { TAABB<T, d> LocalBox(Min, Max); int32 NextAxis = 0; TVector<T, d> LocalExtents = LocalBox.Extents(); if(LocalExtents[2] > LocalExtents[0] && LocalExtents[2] > LocalExtents[1]) { NextAxis = 2; } else if(LocalExtents[1] > LocalExtents[0]) { NextAxis = 1; } if(LocalExtents[NextAxis] < LocalExtents[(NextAxis + 1) % 3] * 1.25 && LocalExtents[NextAxis] < LocalExtents[(NextAxis + 2) % 3] * 1.25 && LocalObjects[GroupIndex].Num() > 4 * MIN_NUM_OBJECTS) { NextAxis = -1; } LocalElements[GroupIndex].MAxis = NextAxis; ChildStartIndex[GroupIndex] = GenerateNextLevel( LocalElements[GroupIndex].MMin, LocalElements[GroupIndex].MMax, LocalObjects[GroupIndex], NextAxis, Level + 1, true, ChildElements[GroupIndex], ChildLeafs[GroupIndex]); } else { LocalLeafs[GroupIndex] = MakeNewLeaf<OBJECT_ARRAY, T, d, TPayloadType>( *MObjects, LocalObjects[GroupIndex], static_cast<LEAF_TYPE*>(nullptr)); } })
733 Цикл — for(int32 GroupIndex = 0; GroupIndex < 8; ++GroupIndex)
735   Если (ChildStartIndex[GroupIndex] != INDEX_NONE)
737     Объявляет — const int32 ElemOffset = OutElements.Num();
738     Объявляет — const int32 LeafOffset = OutLeafs.Num();
739     Перебор — for(TBVHNode<T, d>& ChildNode : ChildElements[GroupIndex])
741       Если (ChildNode.MChildren.Num() > 0)
743         Перебор — for(int32& GrandChildIndex : ChildNode.MChildren)
745           Обновляет GrandChildIndex операцией += с ElemOffset
748       Иначе
750         Обновляет ChildNode.LeafIndex операцией += с LeafOffset
753     Вызывает OutElements.Append(MoveTemp(ChildElements[GroupIndex]))
754     Вызывает OutLeafs.Append(MoveTemp(ChildLeafs[GroupIndex]))
755     Объявляет — const int32 ChildRoot = ChildStartIndex[GroupIndex] + ElemOffset;
756     Цикл — for(int32 j = 0; j < (LocalElements[GroupIndex].MAxis == -1 ? 8 : 2); j++)
758       Вызывает LocalElements[GroupIndex].MChildren.Add(ChildRoot + j)
761   Иначе
763     Записывает в LocalElements[GroupIndex].LeafIndex значение OutLeafs.Num()
764     Вызывает OutLeafs.Add(MoveTemp(LocalLeafs[GroupIndex]))
766   Вызывает check(LocalElements[GroupIndex].LeafIndex < OutLeafs.Num() || LocalElements[GroupIndex].MChildren.Num() > 0)
768 Объявляет — const int32 MinElem = OutElements.Num();
769 Вызывает OutElements.Append(MoveTemp(LocalElements))
770 Возвращает MinElem
```

<a id="sym-1394610"></a>

## Chaos::TBoundingVolumeHierarchy::GenerateNextLevel::__anon065746f70202

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 661 · function

```
Chaos::TBoundingVolumeHierarchy::GenerateNextLevel::__anon065746f70202(int32 GroupIndex)
```

Лямбда AST · строки 661–731

```
659 Захват лямбды — [this, &LocalElements, &LocalObjects, &LocalLeafs, &ChildStartIndex, &ChildElements, &ChildLeafs, &Objects, Level, &GlobalBox, &WorldCenter]
662 Объявляет — TVector<T, d> Min = GlobalBox.Min();
663 Объявляет — TVector<T, d> Max = GlobalBox.Max();
664 Если (GroupIndex % 2 == 0)
666   Записывает в Max[0] значение WorldCenter[0]
668 Иначе
670   Записывает в Min[0] значение WorldCenter[0]
672 Если ((GroupIndex / 2) % 2 == 0)
674   Записывает в Max[1] значение WorldCenter[1]
676 Иначе
678   Записывает в Min[1] значение WorldCenter[1]
680 Если (GroupIndex < 4)
682   Записывает в Max[2] значение WorldCenter[2]
684 Иначе
686   Записывает в Min[2] значение WorldCenter[2]
688 Записывает в LocalElements[GroupIndex].MMin значение Min
689 Записывает в LocalElements[GroupIndex].MMax значение Max
690 Записывает в LocalElements[GroupIndex].MAxis значение -1
691 Записывает в LocalElements[GroupIndex].LeafIndex значение INDEX_NONE
692 Если (LocalObjects[GroupIndex].Num() > MIN_NUM_OBJECTS && Level < MMaxLevels && LocalObjects[GroupIndex].Num() < Objects.Num())
696   Объявляет — TAABB<T, d> LocalBox(Min, Max);
697   Объявляет — int32 NextAxis = 0;
698   Объявляет — TVector<T, d> LocalExtents = LocalBox.Extents();
699   Если (LocalExtents[2] > LocalExtents[0] && LocalExtents[2] > LocalExtents[1])
701     Записывает в NextAxis значение 2
703   Иначе
703     Если (LocalExtents[1] > LocalExtents[0])
705       Записывает в NextAxis значение 1
707   Если (LocalExtents[NextAxis] < LocalExtents[(NextAxis + 1) % 3] * 1.25 && LocalExtents[NextAxis] < LocalExtents[(NextAxis + 2) % 3] * 1.25 && LocalObjects[GroupIndex].Num() > 4 * MIN_NUM_OBJECTS)
711     Записывает в NextAxis значение -1
713   Записывает в LocalElements[GroupIndex].MAxis значение NextAxis
714   Записывает в ChildStartIndex[GroupIndex] значение GenerateNextLevel( LocalElements[GroupIndex].MMin, LocalElements[GroupIndex].MMax, LocalObjects[GroupIndex], NextAxis, Level + 1, true, ChildElements[GroupIndex], ChildLeafs[GroupIndex])
724 Иначе
726   Записывает в LocalLeafs[GroupIndex] значение MakeNewLeaf<OBJECT_ARRAY, T, d, TPayloadType>( *MObjects, LocalObjects[GroupIndex], static_cast<LEAF_TYPE*>(nullptr))
```

<a id="sym-1394611"></a>

## Chaos::FixupLeafObj

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 774 · function

```
void Chaos::FixupLeafObj(const OBJECT_ARRAY & Objects,TArray<TBoundingVolume<TPayloadType,T,d>> & Leafs)
```

AST · строки 774–782

```
776 Ветка препроцессора — #if CHAOS_PARTICLEHANDLE_TODO
777   Перебор — for(TBoundingVolume<OBJECT_ARRAY, TPayloadType, T, d>& Leaf : Leafs)
779     Вызывает Leaf.SetObjects(Objects)
```

<a id="sym-1394612"></a>

## Chaos::FixupLeafObj

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 785 · function

```
void Chaos::FixupLeafObj(const OBJECT_ARRAY & Objects,TArray<TArray<int32>> & Leafs)
```

AST · строки 785–786

```
786 Пустое тело функции.
```

<a id="sym-1394613"></a>

## Chaos::TBoundingVolumeHierarchy::Serialize

Source/Runtime/Experimental/Chaos/Private/Chaos/BoundingVolumeHierarchy.cpp, строка 789 · function

```
void Chaos::TBoundingVolumeHierarchy::Serialize(FArchive & Ar)
```

AST · строки 789–798

```
791 Операция — Ar << MGlobalObjects
792 Вызывает TBox<T, d>::SerializeAsAABBs(Ar, MWorldSpaceBoxes)
793 Операция — Ar << MMaxLevels << Elements << Leafs
794 Если (Ar.IsLoading())
796   Вызывает FixupLeafObj(*MObjects, Leafs)
```

<a id="sym-1394614"></a>

## Chaos::MakeBoxStructureData

Source/Runtime/Experimental/Chaos/Private/Chaos/Box.cpp, строка 31 · function

```
FConvexHalfEdgeStructureDataS16 Chaos::MakeBoxStructureData()
```

AST · строки 31–46

```
35 Объявляет — TArray<TArray<int32>> PlaneVertices { { 0, 4, 6, 2 }, // -X, { 0, 1, 5, 4 }, // -Y { 0, 2, 3, 1 }, // -Z { 1, 3, 7, 5 }, // X { 2, 6, 7, 3 }, // Y { 4, 5, 7, 6 }, // Z };
45 Возвращает FConvexHalfEdgeStructureDataS16::MakePlaneVertices(PlaneVertices, 8)
```

<a id="sym-1394615"></a>

## Chaos::FCCDModifier::IsSweepHit

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDModification.cpp, строка 12 · function

```
bool Chaos::FCCDModifier::IsSweepHit() const
```

AST · строки 12–19

```
14 Если (Constraint != nullptr)
16   Возвращает Constraint->GetCCDSweepEnabled() && (Constraint->NumManifoldPoints() > 0)
18 Возвращает false
```

<a id="sym-1394616"></a>

## Chaos::FCCDModifier::GetSweepHitTOI

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDModification.cpp, строка 21 · function

```
FReal Chaos::FCCDModifier::GetSweepHitTOI() const
```

AST · строки 21–28

```
23 Если (Constraint != nullptr)
25   Возвращает Constraint->GetCCDTimeOfImpact()
27 Возвращает FReal(1)
```

<a id="sym-1394617"></a>

## Chaos::FCCDModifier::GetWorldSweepHitLocation

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDModification.cpp, строка 30 · function

```
FVec3 Chaos::FCCDModifier::GetWorldSweepHitLocation(const int32 ParticleIndex) const
```

AST · строки 30–47

```
32 Вызывает check(ParticleIndex >= 0)
33 Вызывает check(ParticleIndex < 2)
35 Если (Constraint != nullptr)
38   Если (Constraint->NumManifoldPoints() > 0)
40     Объявляет — const FManifoldPoint& ManifoldPoint = Constraint->GetManifoldPoint(0);
41     Объявляет — const FRigidTransform3 ParticleWorldTransform = FCCDHelpers::GetParticleTransformAtTOI(GetParticle(ParticleIndex), GetSweepHitTOI(), Accessor->GetDt());
42     Объявляет — const FRigidTransform3 ShapeWorldTransform = Constraint->GetShapeRelativeTransform(ParticleIndex) * ParticleWorldTransform;
43     Возвращает ShapeWorldTransform.TransformPositionNoScale(FVec3(ManifoldPoint.ContactPoint.ShapeContactPoints[ParticleIndex]))
46 Возвращает FVec3(0)
```

<a id="sym-1394618"></a>

## Chaos::FCCDModifier::GetWorldSweepHitNormal

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDModification.cpp, строка 49 · function

```
FVec3 Chaos::FCCDModifier::GetWorldSweepHitNormal() const
```

AST · строки 49–62

```
51 Если (Constraint != nullptr)
54   Если (Constraint->NumManifoldPoints() > 0)
56     Объявляет — const FManifoldPoint& ManifoldPoint = Constraint->GetManifoldPoint(0);
57     Объявляет — const FRigidTransform3& ShapeWorldTransform = Constraint->GetShapeWorldTransform1();
58     Возвращает ShapeWorldTransform.TransformVectorNoScale(FVec3(ManifoldPoint.ContactPoint.ShapeContactNormal))
61 Возвращает FVec3(0,0,1)
```

<a id="sym-1394619"></a>

## Chaos::FCCDModifier::GetParticle

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDModification.cpp, строка 64 · function

```
const FGeometryParticleHandle * Chaos::FCCDModifier::GetParticle(const int32 ParticleIndex) const
```

AST · строки 64–81

```
66 Вызывает check(ParticleIndex >= 0)
67 Вызывает check(ParticleIndex < 2)
69 Если (Constraint != nullptr)
71   Если (ParticleIndex == 0)
73     Возвращает Constraint->GetParticle0()
75   Иначе
77     Возвращает Constraint->GetParticle1()
80 Возвращает nullptr
```

<a id="sym-1394620"></a>

## Chaos::FCCDModifier::GetOtherParticle

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDModification.cpp, строка 83 · function

```
const FGeometryParticleHandle * Chaos::FCCDModifier::GetOtherParticle(const FGeometryParticleHandle * InParticle) const
```

AST · строки 83–99

```
85 Если (Constraint != nullptr)
87   Объявляет — const FGeometryParticleHandle* Particle0 = Constraint->GetParticle0();
88   Объявляет — const FGeometryParticleHandle* Particle1 = Constraint->GetParticle1();
89   Если (InParticle == Particle0)
91     Возвращает Particle1
93   Иначе
93     Если (InParticle == Particle1)
95       Возвращает Particle0
98 Возвращает nullptr
```

<a id="sym-1394621"></a>

## Chaos::FCCDModifier::Enable

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDModification.cpp, строка 101 · function

```
void Chaos::FCCDModifier::Enable()
```

AST · строки 101–108

```
103 Если (Constraint != nullptr)
105   Вызывает Constraint->SetModifierApplied()
106   Вызывает Constraint->SetDisabled(false)
```

<a id="sym-1394622"></a>

## Chaos::FCCDModifier::Disable

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDModification.cpp, строка 110 · function

```
void Chaos::FCCDModifier::Disable()
```

AST · строки 110–117

```
112 Если (Constraint != nullptr)
114   Вызывает Constraint->SetModifierApplied()
115   Вызывает Constraint->SetDisabled(true)
```

<a id="sym-1394623"></a>

## Chaos::FCCDModifier::ConvertToProbe

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDModification.cpp, строка 119 · function

```
void Chaos::FCCDModifier::ConvertToProbe()
```

AST · строки 119–126

```
121 Если (Constraint != nullptr)
123   Вызывает Constraint->SetModifierApplied()
124   Вызывает Constraint->SetIsProbe(true)
```

<a id="sym-1394624"></a>

## Chaos::FCCDModifierParticleIterator::MoveToBegin

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDModification.cpp, строка 132 · function

```
FCCDModifierParticleIterator & Chaos::FCCDModifierParticleIterator::MoveToBegin()
```

Границы Ctags · строки 132–137

```
134 Записывает в ConstraintIndex значение -1
135 Вызывает MoveToNext()
136 Возвращает *this
```

<a id="sym-1394625"></a>

## Chaos::FCCDModifierParticleIterator::MoveToEnd

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDModification.cpp, строка 139 · function

```
FCCDModifierParticleIterator & Chaos::FCCDModifierParticleIterator::MoveToEnd()
```

Границы Ctags · строки 139–144

```
141 Записывает в ConstraintIndex значение Range->GetNumConstraints()
142 Вызывает PairModifier.Reset()
143 Возвращает *this
```

<a id="sym-1394626"></a>

## Chaos::FCCDModifierParticleIterator::MoveToNext

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDModification.cpp, строка 146 · function

```
FCCDModifierParticleIterator & Chaos::FCCDModifierParticleIterator::MoveToNext()
```

Границы Ctags · строки 146–160

```
148 Вызывает check(ConstraintIndex < Range->GetNumConstraints())
150 Операция — ++ConstraintIndex
151 Если (ConstraintIndex < Range->GetNumConstraints())
153   Записывает в PairModifier значение FCCDModifier(Range->GetAccessor(), Range->GetConstraint(ConstraintIndex))
155 Иначе
157   Вызывает PairModifier.Reset()
159 Возвращает *this
```

<a id="sym-1394627"></a>

## Chaos::FCCDModifierParticleRange::FCCDModifierParticleRange

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDModification.cpp, строка 166 · function

```
Chaos::FCCDModifierParticleRange::FCCDModifierParticleRange(FCCDModifierAccessor * InAccessor,FGeometryParticleHandle * InParticle)
```

AST · строки 166–173

```
169 Инициализирует — : Accessor(InAccessor) , Particle(InParticle)
172 Вызывает CollectConstraints()
```

<a id="sym-1394628"></a>

## Chaos::FCCDModifierParticleRange::begin

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDModification.cpp, строка 175 · function

```
FCCDModifierParticleIterator Chaos::FCCDModifierParticleRange::begin()
```

AST · строки 175–178

```
177 Возвращает FCCDModifierParticleIterator(this).MoveToBegin()
```

<a id="sym-1394629"></a>

## Chaos::FCCDModifierParticleRange::end

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDModification.cpp, строка 180 · function

```
FCCDModifierParticleIterator Chaos::FCCDModifierParticleRange::end()
```

AST · строки 180–183

```
182 Возвращает FCCDModifierParticleIterator(this).MoveToEnd()
```

<a id="sym-1394630"></a>

## Chaos::FCCDModifierParticleRange::CollectConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDModification.cpp, строка 185 · function

```
void Chaos::FCCDModifierParticleRange::CollectConstraints()
```

AST · строки 185–198

```
187 Вызывает Constraints.Reset()
189 Вызывает Particle->ParticleCollisions().VisitCollisions( [this](FPBDCollisionConstraint& Constraint) -> ECollisionVisitorResult { if (Constraint.GetCCDEnabled()) { Constraints.Add(&Constraint); } return ECollisionVisitorResult::Continue; })
```

<a id="sym-1394631"></a>

## Chaos::FCCDModifierParticleRange::CollectConstraints::__anon2e36f0aa0102

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDModification.cpp, строка 191 · function

```
ECollisionVisitorResult Chaos::FCCDModifierParticleRange::CollectConstraints::__anon2e36f0aa0102(FPBDCollisionConstraint& Constraint)
```

Лямбда AST · строки 191–197

```
190 Захват лямбды — [this]
192 Если (Constraint.GetCCDEnabled())
194   Вызывает Constraints.Add(&Constraint)
196 Возвращает ECollisionVisitorResult::Continue
```

<a id="sym-1394632"></a>

## Chaos::FCCDModifierAccessor::FCCDModifierAccessor

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDModification.cpp, строка 204 · function

```
Chaos::FCCDModifierAccessor::FCCDModifierAccessor(const FReal InDt)
```

AST · строки 204–207

```
205 Инициализирует — : Dt(InDt)
206 Пустое тело функции.
```

<a id="sym-1394633"></a>

## Chaos::FCCDModifierAccessor::GetModifiers

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDModification.cpp, строка 209 · function

```
FCCDModifierParticleRange Chaos::FCCDModifierAccessor::GetModifiers(FGeometryParticleHandle * Particle)
```

Возвращает результат FCCDModifierParticleRange с аргументами this, Particle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает FCCDModifierParticleRange(this, Particle)
```

<a id="sym-1394634"></a>

## Chaos::FCCDParticle::AddOverlappingDynamicParticle

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 74 · function

```
void Chaos::FCCDParticle::AddOverlappingDynamicParticle(FCCDParticle * const InParticle)
```

Передаёт управление OverlappingDynamicParticles.Add с аргументами InParticle. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает OverlappingDynamicParticles.Add(InParticle)
```

<a id="sym-1394635"></a>

## Chaos::FCCDParticle::AddConstraint

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 79 · function

```
void Chaos::FCCDParticle::AddConstraint(FCCDConstraint * const Constraint)
```

Передаёт управление AttachedCCDConstraints.Add с аргументами Constraint. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает AttachedCCDConstraints.Add(Constraint)
```

<a id="sym-1394636"></a>

## Chaos::FCCDConstraint::GetFastMovingKinematicIndex

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 84 · function

```
int32 Chaos::FCCDConstraint::GetFastMovingKinematicIndex(const FPBDCollisionConstraint * Constraint,const FVec3 Displacements[]) const
```

AST · строки 84–98

```
86 Цикл — for (int32 i = 0; i < 2; i++)
88   Объявляет — const TPBDRigidParticleHandle<FReal, 3>* Rigid = Constraint->GetParticle(i)->CastToRigidParticle();
89   Если (Rigid && Rigid->ObjectState() == EObjectStateType::Kinematic)
91     Если (FCCDHelpers::DeltaExceedsThreshold(Rigid->CCDAxisThreshold(), Displacements[i], Rigid->GetQ()))
93       Возвращает i
97 Возвращает INDEX_NONE
```

<a id="sym-1394637"></a>

## Chaos::FCCDManager::ApplyCCD

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 100 · function

```
void Chaos::FCCDManager::ApplyCCD(const FReal Dt,TArrayView<FPBDCollisionConstraint * const> SweptConstraints,const int32 NumDynamicParticles)
```

AST · строки 100–108

```
102 Если (SweptConstraints.Num() > 0)
104   Вызывает ApplySweptConstraints(Dt, SweptConstraints, NumDynamicParticles)
105   Вызывает UpdateSweptConstraints(Dt)
106   Вызывает OverwriteXUsingV(Dt)
```

<a id="sym-1394638"></a>

## Chaos::FCCDManager::ApplySweptConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 110 · function

```
void Chaos::FCCDManager::ApplySweptConstraints(const FReal Dt,TArrayView<FPBDCollisionConstraint * const> SweptConstraints,const int32 NumDynamicParticles)
```

AST · строки 110–136

```
112 Объявляет — const bool bNeedCCDSolve = Init(Dt, SweptConstraints, NumDynamicParticles);
113 Если (!bNeedCCDSolve)
115   Завершает вызов без значения
119 Объявляет — const bool bUseSimpleCCD = (CVars::ChaosCollisionCCDConstraintMaxProcessCount == 1);
121 Вызывает AssignParticleIslandsAndGroupParticles()
122 Вызывает AssignConstraintIslandsAndRecordConstraintNum()
123 Вызывает GroupConstraintsWithIslands()
124 Вызывает PhysicsParallelFor(IslandNum, [&](const int32 Island) { if (bUseSimpleCCD) { ApplyIslandSweptConstraints2(Island, Dt); } else { ApplyIslandSweptConstraints(Island, Dt); } })
```

<a id="sym-1394639"></a>

## Chaos::FCCDManager::ApplySweptConstraints::__anon912c64f00102

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 125 · function

```
Chaos::FCCDManager::ApplySweptConstraints::__anon912c64f00102(const int32 Island)
```

Лямбда AST · строки 125–135

```
124 Захват лямбды — [&]
126 Если (bUseSimpleCCD)
128   Вызывает ApplyIslandSweptConstraints2(Island, Dt)
131 Иначе
133   Вызывает ApplyIslandSweptConstraints(Island, Dt)
```

<a id="sym-1394640"></a>

## Chaos::FCCDManager::Init

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 138 · function

```
bool Chaos::FCCDManager::Init(const FReal Dt,TArrayView<FPBDCollisionConstraint * const> SweptConstraints,const int32 NumDynamicParticles)
```

AST · строки 138–236

```
144 Вызывает CCDParticles.Reset()
145 Вызывает CCDParticles.Reserve(FMath::Min(SweptConstraints.Num() * 2, NumDynamicParticles))
146 Вызывает ParticleToCCDParticle.Reset()
147 Вызывает CCDConstraints.Reset()
148 Вызывает CCDConstraints.Reserve(SweptConstraints.Num())
149 Объявляет — bool bNeedCCDSolve = false;
150 Перебор — for (FPBDCollisionConstraint* Constraint : SweptConstraints)
155   Если (!Constraint->IsEnabled())
157     Переходит к следующей итерации — continue;
161   Если (!Constraint->GetCCDSweepEnabled())
163     Переходит к следующей итерации — continue;
167   Если (Constraint->IsProbe())
169     Переходит к следующей итерации — continue;
174   Объявляет — FCCDParticle* CCDParticlePair[2] = {nullptr, nullptr};
175   Объявляет — bool IsDynamic[2] = {false, false};
176   Объявляет — FVec3 Displacements[2] = {FVec3(0.f), FVec3(0.f)};
177   Цикл — for (int i = 0; i < 2; i++)
179     Объявляет — TPBDRigidParticleHandle<FReal, 3>* RigidParticle = Constraint->GetParticle(i)->CastToRigidParticle();
180     Объявляет — FCCDParticle* CCDParticle = nullptr;
181     Объявляет — const bool IsParticleDynamic = RigidParticle && RigidParticle->ObjectState() == EObjectStateType::Dynamic;
182     Если (IsParticleDynamic)
184       Объявляет — FCCDParticle** FoundCCDParticle = ParticleToCCDParticle.Find(RigidParticle);
185       Если (!FoundCCDParticle)
189         Вызывает check(CCDParticles.Num() < CCDParticles.Max())
190         Вызывает CCDParticles.Add(FCCDParticle(RigidParticle))
191         Записывает в CCDParticle значение &CCDParticles.Last()
192         Вызывает ParticleToCCDParticle.Add(RigidParticle, CCDParticle)
194       Иначе
196         Записывает в CCDParticle значение *FoundCCDParticle
198       Записывает в IsDynamic[i] значение IsParticleDynamic
200     Записывает в CCDParticlePair[i] значение CCDParticle
201     Записывает в IsDynamic[i] значение IsParticleDynamic
203     Если (RigidParticle)
207       Записывает в Displacements[i] значение RigidParticle->GetV() * Dt
212   Объявляет — const auto Particle0 = Constraint->GetParticle(0);
213   Объявляет — const auto Particle1 = Constraint->GetParticle(1);
214   Записывает в bNeedCCDSolve значение FCCDHelpers::DeltaExceedsThreshold(*Particle0, *Particle1, Dt)
217   Если (CCDParticlePair[0] != nullptr || CCDParticlePair[1] != nullptr)
219     Вызывает CCDConstraints.Add(FCCDConstraint(Constraint, CCDParticlePair, Displacements))
220     Цикл — for (int32 i = 0; i < 2; i++)
222       Если (CCDParticlePair[i] != nullptr)
224         Вызывает CCDParticlePair[i]->AddConstraint(&CCDConstraints.Last())
228     Если (IsDynamic[0] && IsDynamic[1])
230       Вызывает CCDParticlePair[0]->AddOverlappingDynamicParticle(CCDParticlePair[1])
231       Вызывает CCDParticlePair[1]->AddOverlappingDynamicParticle(CCDParticlePair[0])
235 Возвращает bNeedCCDSolve
```

<a id="sym-1394641"></a>

## Chaos::FCCDManager::AssignParticleIslandsAndGroupParticles

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 238 · function

```
void Chaos::FCCDManager::AssignParticleIslandsAndGroupParticles()
```

AST · строки 238–276

```
243 Записывает в IslandNum значение 0
244 Вызывает IslandStack.Reset()
245 Вызывает GroupedCCDParticles.Reset()
246 Вызывает IslandParticleStart.Reset()
247 Вызывает IslandParticleNum.Reset()
248 Перебор — for (FCCDParticle &CCDParticle : CCDParticles)
250   Если (CCDParticle.Island != INDEX_NONE || CCDParticle.Particle->ObjectState() != EObjectStateType::Dynamic)
252     Переходит к следующей итерации — continue;
254   Объявляет — FCCDParticle* CurrentParticle = &CCDParticle;
255   Записывает в CurrentParticle->Island значение IslandNum
256   Вызывает IslandStack.Push(CurrentParticle)
257   Вызывает IslandParticleStart.Push(GroupedCCDParticles.Num())
258   Объявляет — int32 CurrentIslandParticleNum = 0;
259   Цикл с условием — while (IslandStack.Num() > 0)
261     Записывает в CurrentParticle значение IslandStack.Pop()
262     Вызывает GroupedCCDParticles.Push(CurrentParticle)
263     Операция — CurrentIslandParticleNum++
264     Перебор — for (FCCDParticle* OverlappingParticle : CurrentParticle->OverlappingDynamicParticles)
266       Если (OverlappingParticle->Island == INDEX_NONE)
268         Записывает в OverlappingParticle->Island значение IslandNum
269         Вызывает IslandStack.Push(OverlappingParticle)
273   Вызывает IslandParticleNum.Push(CurrentIslandParticleNum)
274   Операция — IslandNum++
```

<a id="sym-1394642"></a>

## Chaos::FCCDManager::AssignConstraintIslandsAndRecordConstraintNum

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 278 · function

```
void Chaos::FCCDManager::AssignConstraintIslandsAndRecordConstraintNum()
```

AST · строки 278–308

```
282 Вызывает IslandConstraintNum.SetNum(IslandNum)
283 Цикл — for (int32 i = 0; i < IslandNum; i++)
285   Записывает в IslandConstraintNum[i] значение 0
288 Перебор — for (FCCDConstraint &CCDConstraint : CCDConstraints)
290   Объявляет — int32 Island = INDEX_NONE;
291   Если (CCDConstraint.Particle[0])
293     Записывает в Island значение CCDConstraint.Particle[0]->Island
295   Если (Island == INDEX_NONE)
298     Вызывает ensure(CCDConstraint.Particle[1] != nullptr)
300     Если (CCDConstraint.Particle[1])
302       Записывает в Island значение CCDConstraint.Particle[1]->Island
305   Записывает в CCDConstraint.Island значение Island
306   Операция — IslandConstraintNum[Island]++
```

<a id="sym-1394643"></a>

## Chaos::FCCDManager::GroupConstraintsWithIslands

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 310 · function

```
void Chaos::FCCDManager::GroupConstraintsWithIslands()
```

AST · строки 310–330

```
314 Вызывает IslandConstraintStart.SetNum(IslandNum + 1)
315 Вызывает IslandConstraintEnd.SetNum(IslandNum)
316 Записывает в IslandConstraintStart[0] значение 0
317 Цикл — for (int32 i = 0; i < IslandNum; i++)
319   Записывает в IslandConstraintEnd[i] значение IslandConstraintStart[i]
320   Записывает в IslandConstraintStart[i + 1] значение IslandConstraintStart[i] + IslandConstraintNum[i]
323 Вызывает SortedCCDConstraints.SetNum(CCDConstraints.Num())
324 Перебор — for (FCCDConstraint &CCDConstraint : CCDConstraints)
326   Объявляет — const int32 Island = CCDConstraint.Island;
327   Записывает в SortedCCDConstraints[IslandConstraintEnd[Island]] значение &CCDConstraint
328   Операция — IslandConstraintEnd[Island]++
```

<a id="sym-1394644"></a>

## Chaos::CCDConstraintSortPredicate

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 332 · function

```
bool Chaos::CCDConstraintSortPredicate(const FCCDConstraint * Constraint0,const FCCDConstraint * Constraint1)
```

AST · строки 332–335

```
334 Возвращает Constraint0->SweptConstraint->GetCCDTimeOfImpact() < Constraint1->SweptConstraint->GetCCDTimeOfImpact()
```

<a id="sym-1394645"></a>

## Chaos::FCCDManager::ApplyIslandSweptConstraints2

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 342 · function

```
void Chaos::FCCDManager::ApplyIslandSweptConstraints2(const int32 Island,const FReal Dt)
```

AST · строки 342–512

```
344 Объявляет — const int32 ConstraintStart = IslandConstraintStart[Island];
345 Объявляет — const int32 ConstraintNum = IslandConstraintNum[Island];
346 Объявляет — const int32 ConstraintEnd = IslandConstraintEnd[Island];
347 Объявляет — const int32 ParticleStart = IslandParticleStart[Island];
348 Объявляет — const int32 ParticleNum = IslandParticleNum[Island];
350 Если (ConstraintNum == 0)
352   Завершает вызов без значения
361 Цикл — for (int32 i = ParticleStart; i < ParticleStart + ParticleNum; i++)
363   Вызывает GroupedCCDParticles[i]->Particle->SetX(GroupedCCDParticles[i]->Particle->GetP() - GroupedCCDParticles[i]->Particle->GetV() * Dt)
367 Объявляет — FReal IslandTOI = 0.f;
368 Вызывает ResetIslandParticles(Island)
369 Вызывает ResetIslandConstraints(Island)
371 Объявляет — bool bSortRequired = true;
372 Объявляет — int32 ConstraintIndex = ConstraintStart;
373 Цикл с условием — while (ConstraintIndex < ConstraintEnd)
376   Если (bSortRequired)
378     Вызывает std::sort(SortedCCDConstraints.GetData() + ConstraintIndex, SortedCCDConstraints.GetData() + ConstraintStart + ConstraintNum, CCDConstraintSortPredicate)
379     Записывает в bSortRequired значение false
382   Объявляет — FCCDConstraint* CCDConstraint = SortedCCDConstraints[ConstraintIndex];
383   Объявляет — FCCDParticle* CCDParticle0 = CCDConstraint->Particle[0];
384   Объявляет — FCCDParticle* CCDParticle1 = CCDConstraint->Particle[1];
386   Записывает в IslandTOI значение CCDConstraint->SweptConstraint->GetCCDTimeOfImpact()
391   Если (IslandTOI > 1)
393     Выходит из ближайшего цикла или switch — break;
397   Объявляет — const bool bParticle0Done = ((CCDParticle0 == nullptr) || CCDParticle0->Done);
398   Объявляет — const bool bParticle1Done = ((CCDParticle1 == nullptr) || CCDParticle1->Done);
399   Если (bParticle0Done && bParticle1Done)
401     Операция — ConstraintIndex++
402     Переходит к следующей итерации — continue;
405   Операция — CCDConstraint->ProcessedCount++
410   Если (CCDParticle0 && !CCDParticle0->Done)
412     Вызывает AdvanceParticleXToTOI(CCDParticle0, IslandTOI, Dt)
414   Если (CCDParticle1 && !CCDParticle1->Done)
416     Вызывает AdvanceParticleXToTOI(CCDParticle1, IslandTOI, Dt)
419   Ветка препроцессора — #if CHAOS_DEBUG_DRAW
421     Если (CVars::ChaosSolverDrawCCDInteractions)
423       Объявляет — const DebugDraw::FChaosDebugDrawSettings& DebugDrawSettings = CVars::ChaosSolverDebugDebugDrawSettings;
424       Цикл — for (int32 ManifoldPointIndex = 0; ManifoldPointIndex < CCDConstraint->SweptConstraint->NumManifoldPoints(); ++ManifoldPointIndex)
426         Объявляет — const FManifoldPoint& ManifoldPoint = CCDConstraint->SweptConstraint->GetManifoldPoint(ManifoldPointIndex);
427         Если (ManifoldPoint.Flags.bDisabled)
429           Переходит к следующей итерации — continue;
431         Объявляет — const FVec3 ContactPos = CCDConstraint->SweptConstraint->GetShapeWorldTransform1().TransformPositionNoScale(FVec3(ManifoldPoint.ContactPoint.ShapeContactPoints[1]));
432         Объявляет — const FVec3 ContactNormal = CCDConstraint->SweptConstraint->GetShapeWorldTransform1().TransformVectorNoScale(FVec3(ManifoldPoint.ContactPoint.ShapeContactNormal));
433         Вызывает FDebugDrawQueue::GetInstance().DrawDebugLine(ContactPos, ContactPos + DebugDrawSettings.DrawScale * 50 * ContactNormal, FColor::Red, false, UE_KINDA_SMALL_NUMBER, uint8(DebugDrawSettings.DrawPriority), DebugDrawSettings.LineThickness)
440   Объявляет — const bool bApplyImpulse = (CVars::CCDAllowedDepthBoundsScale <= 0);
441   Если (bApplyImpulse)
443     Вызывает ApplyImpulse(CCDConstraint)
446   Если (CCDParticle0)
448     Если (CCDConstraint->FastMovingKinematicIndex != INDEX_NONE)
451       Объявляет — const FConstGenericParticleHandle KinematicParticle = FGenericParticleHandle(CCDConstraint->SweptConstraint->GetParticle(CCDConstraint->FastMovingKinematicIndex));
452       Объявляет — const FVec3 Normal = CCDConstraint->SweptConstraint->CalculateWorldContactNormal();
453       Объявляет — const FVec3 Offset = FVec3::DotProduct(KinematicParticle->V() * ((1.f - IslandTOI) * Dt), Normal) * Normal;
454       Вызывает ClipParticleP(CCDParticle0, Offset)
456     Иначе
458       Вызывает ClipParticleP(CCDParticle0)
460     Записывает в CCDParticle0->Done значение true
462   Если (CCDParticle1)
464     Если (CCDConstraint->FastMovingKinematicIndex != INDEX_NONE)
467       Объявляет — const FConstGenericParticleHandle KinematicParticle = FGenericParticleHandle(CCDConstraint->SweptConstraint->GetParticle(CCDConstraint->FastMovingKinematicIndex));
468       Объявляет — const FVec3 Normal = CCDConstraint->SweptConstraint->CalculateWorldContactNormal();
469       Объявляет — const FVec3 Offset = FVec3::DotProduct(KinematicParticle->V() * ((1.f - IslandTOI) * Dt), Normal) * Normal;
470       Вызывает ClipParticleP(CCDParticle1, Offset)
472     Иначе
474       Вызывает ClipParticleP(CCDParticle1)
476     Записывает в CCDParticle1->Done значение true
480   Если (CCDParticle0)
482     Обновляет bSortRequired операцией |= с UpdateParticleSweptConstraints(CCDParticle0, IslandTOI, Dt)
484   Если (CCDParticle1)
486     Обновляет bSortRequired операцией |= с UpdateParticleSweptConstraints(CCDParticle1, IslandTOI, Dt)
489   Операция — ConstraintIndex++
492 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
494   Если (CVars::ChaosSolverDrawCCDInteractions)
496     Цикл — for (int32 ParticleIndex = ParticleStart; ParticleIndex < ParticleStart + ParticleNum; ParticleIndex++)
498       Объявляет — const FGeometryParticleHandle* Particle = GroupedCCDParticles[ParticleIndex]->Particle;
499       Вызывает DebugDraw::DrawParticleShapes(FRigidTransform3::Identity, Particle, FColor::Green, &CVars::ChaosSolverDebugDebugDrawSettings)
506 Цикл — for (int32 i = ParticleStart; i < ParticleStart + ParticleNum; i++)
508   Объявляет — const FVec3 CoMPrev = GroupedCCDParticles[i]->Particle->PCom() - GroupedCCDParticles[i]->Particle->GetV() * Dt;
509   Объявляет — const FVec3 CoMOffsetPrev = GroupedCCDParticles[i]->Particle->GetR() * GroupedCCDParticles[i]->Particle->CenterOfMass();
510   Вызывает GroupedCCDParticles[i]->Particle->SetX(CoMPrev - CoMOffsetPrev)
```

<a id="sym-1394646"></a>

## Chaos::FCCDManager::ApplyIslandSweptConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 514 · function

```
void Chaos::FCCDManager::ApplyIslandSweptConstraints(const int32 Island,const FReal Dt)
```

AST · строки 514–677

```
516 Объявляет — const int32 ConstraintStart = IslandConstraintStart[Island];
517 Объявляет — const int32 ConstraintNum = IslandConstraintNum[Island];
518 Объявляет — const int32 ConstraintEnd = IslandConstraintEnd[Island];
519 Вызывает check(ConstraintNum > 0)
522 Вызывает std::sort(SortedCCDConstraints.GetData() + ConstraintStart, SortedCCDConstraints.GetData() + ConstraintStart + ConstraintNum, CCDConstraintSortPredicate)
523 Объявляет — FReal IslandTOI = 0.f;
524 Вызывает ResetIslandParticles(Island)
525 Вызывает ResetIslandConstraints(Island)
526 Объявляет — int32 ConstraintIndex = ConstraintStart;
527 Цикл с условием — while (ConstraintIndex < ConstraintEnd)
529   Объявляет — FCCDConstraint *CCDConstraint = SortedCCDConstraints[ConstraintIndex];
530   Объявляет — FCCDParticle* CCDParticle0 = CCDConstraint->Particle[0];
531   Объявляет — FCCDParticle* CCDParticle1 = CCDConstraint->Particle[1];
533   Записывает в IslandTOI значение CCDConstraint->SweptConstraint->GetCCDTimeOfImpact()
538   Если (IslandTOI > 1)
540     Выходит из ближайшего цикла или switch — break;
544   Если (CVars::bChaosCollisionCCDAllowClipping && (!CCDParticle0 || CCDParticle0->Done) && (!CCDParticle1 || CCDParticle1->Done))
546     Операция — ConstraintIndex++
547     Переходит к следующей итерации — continue;
550   Вызывает ensure(CCDConstraint->ProcessedCount < CVars::ChaosCollisionCCDConstraintMaxProcessCount)
555   Если (CCDParticle0 && !CCDParticle0->Done)
557     Вызывает AdvanceParticleXToTOI(CCDParticle0, IslandTOI, Dt)
559   Если (CCDParticle1 && !CCDParticle1->Done)
561     Вызывает AdvanceParticleXToTOI(CCDParticle1, IslandTOI, Dt)
564   Вызывает ApplyImpulse(CCDConstraint)
565   Операция — CCDConstraint->ProcessedCount++
570   Вызывает CCDConstraint->SweptConstraint->ResetCCDTimeOfImpact()
572   Объявляет — bool bMovedParticle0 = false;
573   Объявляет — bool bMovedParticle1 = false;
574   Если (CCDConstraint->ProcessedCount >= CVars::ChaosCollisionCCDConstraintMaxProcessCount)
585     Если (CVars::bChaosCollisionCCDAllowClipping)
587       Если (CCDParticle0)
589         Если (CCDConstraint->FastMovingKinematicIndex != INDEX_NONE)
592           Объявляет — const FConstGenericParticleHandle KinematicParticle = FGenericParticleHandle(CCDConstraint->SweptConstraint->GetParticle(CCDConstraint->FastMovingKinematicIndex));
593           Объявляет — const FVec3 Normal = CCDConstraint->SweptConstraint->CalculateWorldContactNormal();
594           Объявляет — const FVec3 Offset = FVec3::DotProduct(KinematicParticle->V() * ((1.f - IslandTOI) * Dt), Normal) * Normal;
595           Вызывает ClipParticleP(CCDParticle0, Offset)
597         Иначе
599           Вызывает ClipParticleP(CCDParticle0)
601         Записывает в CCDParticle0->Done значение true
602         Записывает в bMovedParticle0 значение true
604       Если (CCDParticle1)
606         Если (CCDConstraint->FastMovingKinematicIndex != INDEX_NONE)
609           Объявляет — const FConstGenericParticleHandle KinematicParticle = FGenericParticleHandle(CCDConstraint->SweptConstraint->GetParticle(CCDConstraint->FastMovingKinematicIndex));
610           Объявляет — const FVec3 Normal = CCDConstraint->SweptConstraint->CalculateWorldContactNormal();
611           Объявляет — const FVec3 Offset = FVec3::DotProduct(KinematicParticle->V() * ((1.f - IslandTOI) * Dt), Normal) * Normal;
612           Вызывает ClipParticleP(CCDParticle1, Offset)
614         Иначе
616           Вызывает ClipParticleP(CCDParticle1)
618         Записывает в CCDParticle1->Done значение true
619         Записывает в bMovedParticle1 значение true
623     Иначе
625       Если (CCDParticle0)
627         Вызывает UpdateParticleP(CCDParticle0, Dt)
628         Записывает в bMovedParticle0 значение true
630       Если (CCDParticle1)
632         Вызывает UpdateParticleP(CCDParticle1, Dt)
633         Записывает в bMovedParticle1 значение true
637     Операция — ConstraintIndex ++
640   Иначе
642     Если (CCDParticle0 && !CCDParticle0->Done)
644       Вызывает UpdateParticleP(CCDParticle0, Dt)
645       Записывает в bMovedParticle0 значение true
647     Если (CCDParticle1 && !CCDParticle1->Done)
649       Вызывает UpdateParticleP(CCDParticle1, Dt)
650       Записывает в bMovedParticle1 значение true
655   Объявляет — bool bHasResweptConstraint = false;
656   Если (bMovedParticle0)
658     Обновляет bHasResweptConstraint операцией |= с UpdateParticleSweptConstraints(CCDParticle0, IslandTOI, Dt)
660   Если (bMovedParticle1)
662     Обновляет bHasResweptConstraint операцией |= с UpdateParticleSweptConstraints(CCDParticle1, IslandTOI, Dt)
666   Если (bHasResweptConstraint)
668     Вызывает std::sort(SortedCCDConstraints.GetData() + ConstraintIndex, SortedCCDConstraints.GetData() + ConstraintStart + ConstraintNum, CCDConstraintSortPredicate)
673 Перебор — for (FCCDConstraint* CCDConstraint : SortedCCDConstraints)
675   Вызывает CCDConstraint->SweptConstraint->SetCCDResults(CCDConstraint->NetImpulse)
```

<a id="sym-1394647"></a>

## Chaos::FCCDManager::UpdateParticleSweptConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 679 · function

```
bool Chaos::FCCDManager::UpdateParticleSweptConstraints(FCCDParticle * CCDParticle,const FReal IslandTOI,const FReal Dt)
```

AST · строки 679–778

```
681 Объявляет — const FReal RestDt = (1.f - IslandTOI) * Dt;
682 Объявляет — bool HasResweptConstraint = false;
683 Если (CCDParticle != nullptr)
685   Цикл — for (int32 AttachedCCDConstraintIndex = 0; AttachedCCDConstraintIndex < CCDParticle->AttachedCCDConstraints.Num(); AttachedCCDConstraintIndex++)
687     Объявляет — FCCDConstraint* AttachedCCDConstraint = CCDParticle->AttachedCCDConstraints[AttachedCCDConstraintIndex];
688     Если (AttachedCCDConstraint->ProcessedCount >= CVars::ChaosCollisionCCDConstraintMaxProcessCount)
690       Переходит к следующей итерации — continue;
693     Объявляет — const bool bParticle0Done = ((AttachedCCDConstraint->Particle[0] == nullptr) || AttachedCCDConstraint->Particle[0]->Done);
694     Объявляет — const bool bParticle1Done = ((AttachedCCDConstraint->Particle[1] == nullptr) || AttachedCCDConstraint->Particle[1]->Done);
695     Если (bParticle0Done && bParticle1Done)
697       Переходит к следующей итерации — continue;
701     Объявляет — FRigidTransform3 ParticleStartWorldTransforms[2];
702     Цикл — for (int32 j = 0; j < 2; j++)
704       Объявляет — FCCDParticle* AffectedCCDParticle = AttachedCCDConstraint->Particle[j];
705       Если (AffectedCCDParticle != nullptr)
707         Объявляет — TPBDRigidParticleHandle<FReal, 3>* AffectedParticle = AffectedCCDParticle->Particle;
708         Если (!AffectedCCDParticle->Done)
710           Вызывает AdvanceParticleXToTOI(AffectedCCDParticle, IslandTOI, Dt)
712         Записывает в ParticleStartWorldTransforms[j] значение FRigidTransform3(AffectedParticle->GetX(), AffectedParticle->GetR())
714       Иначе
716         Объявляет — FGenericParticleHandle AffectedParticle = FGenericParticleHandle(AttachedCCDConstraint->SweptConstraint->GetParticle(j));
717         Объявляет — const bool IsKinematic = AffectedParticle->ObjectState() == EObjectStateType::Kinematic;
718         Если (IsKinematic)
720           Записывает в ParticleStartWorldTransforms[j] значение FRigidTransform3(AffectedParticle->P() - AffectedParticle->V() * RestDt, AffectedParticle->Q())
722         Иначе
724           Записывает в ParticleStartWorldTransforms[j] значение FRigidTransform3(AffectedParticle->GetX(), AffectedParticle->GetR())
738     Объявляет — FPBDCollisionConstraint* SweptConstraint = AttachedCCDConstraint->SweptConstraint;
739     Объявляет — const FConstGenericParticleHandle Particle0 = SweptConstraint->GetParticle0();
740     Объявляет — const FConstGenericParticleHandle Particle1 = SweptConstraint->GetParticle1();
743     Объявляет — const FRigidTransform3 ShapeStartWorldTransform0 = SweptConstraint->GetShapeRelativeTransform0() * ParticleStartWorldTransforms[0];
744     Объявляет — const FRigidTransform3 ShapeStartWorldTransform1 = SweptConstraint->GetShapeRelativeTransform1() * ParticleStartWorldTransforms[1];
747     Объявляет — const FRigidTransform3 ParticleEndWorldTransform0 = FParticleUtilities::GetActorWorldTransform(Particle0);
748     Объявляет — const FRigidTransform3 ParticleEndWorldTransform1 = FParticleUtilities::GetActorWorldTransform(Particle1);
749     Объявляет — const FRigidTransform3 ShapeEndWorldTransform0 = SweptConstraint->GetShapeRelativeTransform0() * ParticleEndWorldTransform0;
750     Объявляет — const FRigidTransform3 ShapeEndWorldTransform1 = SweptConstraint->GetShapeRelativeTransform1() * ParticleEndWorldTransform1;
753     Вызывает SweptConstraint->SetShapeWorldTransforms(ShapeEndWorldTransform0, ShapeEndWorldTransform1)
756     Вызывает Collisions::UpdateConstraintSwept(*SweptConstraint, ShapeStartWorldTransform0, ShapeStartWorldTransform1, RestDt)
758     Объявляет — const FReal RestDtTOI = AttachedCCDConstraint->SweptConstraint->GetCCDTimeOfImpact();
759     Если ((RestDtTOI >= 0) && (RestDtTOI < FReal(1)))
761       Вызывает AttachedCCDConstraint->SweptConstraint->SetCCDTimeOfImpact(IslandTOI + (FReal(1) - IslandTOI) * RestDtTOI)
765     Записывает в HasResweptConstraint значение true
769 Перебор — for (FCCDConstraint* CCDConstraint : SortedCCDConstraints)
771   Если (CCDConstraint && CCDConstraint->SweptConstraint)
773     Вызывает CCDConstraint->SweptConstraint->SetCCDResults(CCDConstraint->NetImpulse)
777 Возвращает HasResweptConstraint
```

<a id="sym-1394648"></a>

## Chaos::FCCDManager::ResetIslandParticles

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 780 · function

```
void Chaos::FCCDManager::ResetIslandParticles(const int32 Island)
```

AST · строки 780–789

```
782 Объявляет — const int32 ParticleStart = IslandParticleStart[Island];
783 Объявляет — const int32 ParticleNum = IslandParticleNum[Island];
784 Цикл — for (int32 i = ParticleStart; i < ParticleStart + ParticleNum; i++)
786   Записывает в GroupedCCDParticles[i]->TOI значение 0.f
787   Записывает в GroupedCCDParticles[i]->Done значение false
```

<a id="sym-1394649"></a>

## Chaos::FCCDManager::ResetIslandConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 791 · function

```
void Chaos::FCCDManager::ResetIslandConstraints(const int32 Island)
```

AST · строки 791–799

```
793 Объявляет — const int32 ConstraintStart = IslandConstraintStart[Island];
794 Объявляет — const int32 ConstraintEnd = IslandConstraintEnd[Island];
795 Цикл — for (int32 i = ConstraintStart; i < ConstraintEnd; i++)
797   Записывает в SortedCCDConstraints[i]->ProcessedCount значение 0
```

<a id="sym-1394650"></a>

## Chaos::FCCDManager::AdvanceParticleXToTOI

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 801 · function

```
void Chaos::FCCDManager::AdvanceParticleXToTOI(FCCDParticle * CCDParticle,const FReal TOI,const FReal Dt) const
```

AST · строки 801–810

```
803 Если (TOI > CCDParticle->TOI)
805   Объявляет — TPBDRigidParticleHandle<FReal, 3>* Particle = CCDParticle->Particle;
806   Объявляет — const FReal RestDt = (TOI - CCDParticle->TOI) * Dt;
807   Вызывает Particle->SetX(Particle->GetX() + Particle->GetV() * RestDt)
808   Записывает в CCDParticle->TOI значение TOI
```

<a id="sym-1394651"></a>

## Chaos::FCCDManager::UpdateParticleP

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 812 · function

```
void Chaos::FCCDManager::UpdateParticleP(FCCDParticle * CCDParticle,const FReal Dt) const
```

AST · строки 812–817

```
814 Объявляет — TPBDRigidParticleHandle<FReal, 3>* Particle = CCDParticle->Particle;
815 Объявляет — const FReal RestDt = (1.f - CCDParticle->TOI) * Dt;
816 Вызывает Particle->SetP(Particle->GetX() + Particle->GetV() * RestDt)
```

<a id="sym-1394652"></a>

## Chaos::FCCDManager::ClipParticleP

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 819 · function

```
void Chaos::FCCDManager::ClipParticleP(FCCDParticle * CCDParticle) const
```

AST · строки 819–823

```
821 Объявляет — TPBDRigidParticleHandle<FReal, 3>* Particle = CCDParticle->Particle;
822 Вызывает Particle->SetP(Particle->GetX())
```

<a id="sym-1394653"></a>

## Chaos::FCCDManager::ClipParticleP

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 825 · function

```
void Chaos::FCCDManager::ClipParticleP(FCCDParticle * CCDParticle,const FVec3 Offset) const
```

AST · строки 825–830

```
827 Объявляет — TPBDRigidParticleHandle<FReal, 3>* Particle = CCDParticle->Particle;
828 Вызывает Particle->SetX(Particle->GetX() + Offset)
829 Вызывает Particle->SetP(Particle->GetX())
```

<a id="sym-1394654"></a>

## Chaos::FCCDManager::ApplyImpulse

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 832 · function

```
void Chaos::FCCDManager::ApplyImpulse(FCCDConstraint * CCDConstraint)
```

AST · строки 832–880

```
834 Объявляет — FPBDCollisionConstraint *Constraint = CCDConstraint->SweptConstraint;
835 Объявляет — TPBDRigidParticleHandle<FReal, 3> *Rigid0 = Constraint->GetParticle0()->CastToRigidParticle();
836 Объявляет — TPBDRigidParticleHandle<FReal, 3> *Rigid1 = Constraint->GetParticle1()->CastToRigidParticle();
837 Вызывает check(Rigid0 != nullptr || Rigid1 != nullptr)
838 Объявляет — const FReal Restitution = Constraint->GetRestitution();
839 Объявляет — const FRigidTransform3& ShapeWorldTransform1 = Constraint->GetShapeWorldTransform1();
840 Цикл — for (int32 ManifoldPointIndex = 0; ManifoldPointIndex < Constraint->NumManifoldPoints(); ++ManifoldPointIndex)
842   Объявляет — const FManifoldPoint& ManifoldPoint = Constraint->GetManifoldPoint(ManifoldPointIndex);
843   Если (ManifoldPoint.Flags.bDisabled)
845     Переходит к следующей итерации — continue;
848   Объявляет — const FVec3 Normal = ShapeWorldTransform1.TransformVectorNoScale(FVec3(ManifoldPoint.ContactPoint.ShapeContactNormal));
849   Объявляет — const FVec3 V0 = Rigid0 != nullptr ? Rigid0->GetV() : FVec3(0.f);
850   Объявляет — const FVec3 V1 = Rigid1 != nullptr ? Rigid1->GetV() : FVec3(0.f);
851   Объявляет — const FReal NormalV = FVec3::DotProduct(V0 - V1, Normal);
852   Если (NormalV < 0.f)
854     Объявляет — const FReal TargetNormalV = -Restitution * NormalV;
856     Объявляет — const bool bInfMass0 = Rigid0 == nullptr || (CVars::bChaosCollisionCCDAllowClipping && CCDConstraint->Particle[0] && CCDConstraint->Particle[0]->Done);
857     Объявляет — const bool bInfMass1 = Rigid1 == nullptr || (CVars::bChaosCollisionCCDAllowClipping && CCDConstraint->Particle[1] && CCDConstraint->Particle[1]->Done);
858     Объявляет — const FReal InvM0 = bInfMass0 ? 0.f : Rigid0->InvM();
859     Объявляет — const FReal InvM1 = bInfMass1 ? 0.f : Rigid1->InvM();
860     Объявляет — const FVec3 Impulse = (TargetNormalV - NormalV) * Normal / (InvM0 + InvM1);
861     Если (InvM0 > 0.f)
863       Вызывает Rigid0->SetV(Rigid0->GetV() + Impulse * InvM0)
865     Если (InvM1 > 0.f)
867       Вызывает Rigid1->SetV(Rigid1->GetV() - Impulse * InvM1)
870     Обновляет CCDConstraint->NetImpulse операцией += с Impulse
872     Ветка препроцессора — #if CHAOS_DEBUG_DRAW
873       Если (CVars::ChaosSolverDrawCCDInteractions)
875         Вызывает DebugDraw::DrawCCDCollisionImpulse(FRigidTransform3::Identity, *CCDConstraint, ManifoldPointIndex, Impulse, &CVars::ChaosSolverDebugDebugDrawSettings)
```

<a id="sym-1394655"></a>

## Chaos::FCCDManager::UpdateSweptConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 882 · function

```
void Chaos::FCCDManager::UpdateSweptConstraints(const FReal Dt)
```

AST · строки 882–916

```
889 Объявляет — TSet<FPBDCollisionConstraint*> Collisions;
890 Перебор — for (FCCDParticle& CCDParticle : CCDParticles)
892   Вызывает CCDParticle.Particle->ParticleCollisions().VisitCollisions( [&Collisions](FPBDCollisionConstraint& Collision) { Collisions.Add(&Collision); return ECollisionVisitorResult::Continue; })
902 Перебор — for (FPBDCollisionConstraint* Collision : Collisions)
904   Объявляет — const FConstGenericParticleHandle P0 = FConstGenericParticleHandle(Collision->GetParticle0());
905   Объявляет — const FConstGenericParticleHandle P1 = FConstGenericParticleHandle(Collision->GetParticle1());
907   Объявляет — const FRigidTransform3 ShapeWorldTransform0 = Collision->GetShapeRelativeTransform0() * P0->GetTransformPQ();
908   Объявляет — const FRigidTransform3 ShapeWorldTransform1 = Collision->GetShapeRelativeTransform1() * P1->GetTransformPQ();
909   Вызывает Collision->SetShapeWorldTransforms(ShapeWorldTransform0, ShapeWorldTransform1)
913   Вызывает Collision->ResetManifold()
914   Вызывает Collisions::UpdateConstraint(*Collision, ShapeWorldTransform0, ShapeWorldTransform1, Dt)
```

<a id="sym-1394656"></a>

## Chaos::FCCDManager::UpdateSweptConstraints::__anon912c64f00202

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 894 · function

```
Chaos::FCCDManager::UpdateSweptConstraints::__anon912c64f00202(FPBDCollisionConstraint& Collision)
```

Лямбда AST · строки 894–897

```
893 Захват лямбды — [&Collisions]
895 Вызывает Collisions.Add(&Collision)
896 Возвращает ECollisionVisitorResult::Continue
```

<a id="sym-1394657"></a>

## Chaos::FCCDManager::ProjectCCD

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 918 · function

```
void Chaos::FCCDManager::ProjectCCD(const FReal Dt,TArrayView<FPBDCollisionConstraint * const> SweptConstraints)
```

AST · строки 918–1082

```
924 Объявляет — TArray<FPBDCollisionConstraint*> Constraints = TArray<FPBDCollisionConstraint*>(SweptConstraints);
929 Если (Chaos::CVars::bClearNullCCDConstraintsOnApply)
931   Вызывает Constraints.RemoveAll( [](FPBDCollisionConstraint* C) { return (C == nullptr) || (C->GetParticle0() == nullptr) || (C->GetParticle1() == nullptr); } )
951 Вызывает Constraints.Sort([](const FPBDCollisionConstraint& L, const FPBDCollisionConstraint& R) { const FGenericParticleHandle LP0 = L.GetParticle0(); const FGenericParticleHandle LP1 = L.GetParticle1(); const FGenericParticleHandle RP0 = R.GetParticle0(); const FGenericParticleHandle RP1 = R.GetParticle1(); const bool bLCCD0 = LP0->CCDEnabled(); const bool bLCCD1 = LP1->CCDEnabled(); const bool bRCCD0 = RP0->CCDEnabled(); const bool bRCCD1 = RP1->CCDEnabled(); const bool bLDynamic0 = LP0->IsDynamic(); const bool bLDynamic1 = LP1->IsDynamic(); const bool bRDynamic0 = RP0->IsDynamic(); const bool bRDynamic1 = RP1->IsDynamic(); // If only one constraint has a non-ccd-dynamic it goes before the other const bool bLHasNonCCDDynamic = (!bLCCD0 && bLDynamic0) || (!bLCCD1 && bLDynamic1); const bool bRHasNonCCDDynamic = (!bRCCD0 && bRDynamic0) || (!bRCCD1 && bRDynamic1); if (bLHasNonCCDDynamic != bRHasNonCCDDynamic) { return bLHasNonCCDDynamic; } // If only one constraint has a non-ccd-kinematic it goes after the other const bool bLHasNonCCDKinematic = (!bLCCD0 && !bLDynamic0) || (!bLCCD1 && !bLDynamic1); const bool bRHasNonCCDKinematic = (!bRCCD0 && !bRDynamic0) || (!bRCCD1 && !bRDynamic1); if (bLHasNonCCDKinematic != bRHasNonCCDKinematic) { return bRHasNonCCDKinematic; } // Otherwise we don't care about the order return false; })
991 Объявляет — const FReal PhiToleranceScale = CVars::ChaosCollisionCCDCorrectionPhiToleranceScale;
992 Объявляет — const int32 MaxIterations = CVars::ChaosCollisionCCDCorrectionIterations;
993 Объявляет — int32 NumIterations = 0;
994 Объявляет — bool bSolved = false;
995 Цикл с условием — while (!bSolved && (NumIterations < MaxIterations))
997   Записывает в bSolved значение true
998   Операция — ++NumIterations
1000   Перебор — for (FPBDCollisionConstraint* Constraint : Constraints)
1002     Если (Constraint->IsProbe() || !Constraint->IsEnabled())
1004       Переходит к следующей итерации — continue;
1007     Объявляет — const FGenericParticleHandle P0 = Constraint->GetParticle0();
1008     Объявляет — const FGenericParticleHandle P1 = Constraint->GetParticle1();
1009     Объявляет — const bool bDynamic0 = P0->IsDynamic();
1010     Объявляет — const bool bDynamic1 = P1->IsDynamic();
1011     Объявляет — const bool bCCD0 = P0->CCDEnabled();
1012     Объявляет — const bool bCCD1 = P1->CCDEnabled();
1015     Если (!bCCD0 && !bCCD1)
1017       Переходит к следующей итерации — continue;
1021     Если (!bDynamic0 && !bDynamic1)
1023       Переходит к следующей итерации — continue;
1027     Объявляет — FReal Bias0 = FReal(0.5);
1028     Если (!bDynamic0)
1031       Записывает в Bias0 значение FReal(0)
1033     Иначе
1033       Если (!bDynamic1)
1036         Записывает в Bias0 значение FReal(1)
1038     Объявляет — const FReal Bias1 = FReal(1) - Bias0;
1041     Объявляет — const FRigidTransform3 ShapeWorldTransform0 = Constraint->GetShapeRelativeTransform0() * FRigidTransform3(P0->P(), P0->Q());
1042     Объявляет — const FRigidTransform3 ShapeWorldTransform1 = Constraint->GetShapeRelativeTransform1() * FRigidTransform3(P1->P(), P1->Q());
1043     Вызывает Constraint->SetShapeWorldTransforms(ShapeWorldTransform0, ShapeWorldTransform1)
1044     Вызывает Constraint->UpdateManifoldContacts()
1046     Объявляет — const FReal Phi = Constraint->GetPhi();
1047     Объявляет — const FReal PhiTolerance = PhiToleranceScale * Constraint->GetCCDTargetPenetration();
1049     Объявляет — FReal TargetSeparation = 0;
1050     Если (const FManifoldPoint* ManifoldPoint = Constraint->GetClosestManifoldPoint())
1052       Записывает в TargetSeparation значение ManifoldPoint->TargetPhi
1054     Объявляет — const FReal MinPhi = TargetSeparation - PhiTolerance;
1056     Если (Phi < MinPhi)
1058       Записывает в bSolved значение false
1063       Объявляет — const FVec3 WorldNormal = Constraint->CalculateWorldContactNormal();
1064       Объявляет — const FReal VelNormal = FMath::Min(FVec3::DotProduct(P0->V() - P1->V(), WorldNormal), FReal(0));
1066       Если (Bias0 > UE_SMALL_NUMBER)
1068         Объявляет — const FVec3 Correction0 = -Bias0 * Phi * WorldNormal;
1069         Вызывает P0->SetP(P0->P() + Correction0)
1070         Вызывает P0->SetV(P0->V() - Bias0 * VelNormal * WorldNormal)
1073       Если (Bias1 > UE_SMALL_NUMBER)
1075         Объявляет — const FVec3 Correction1 = Bias1 * Phi * WorldNormal;
1076         Вызывает P1->SetP(P1->P() + Correction1)
1077         Вызывает P1->SetV(P1->V() + Bias1 * VelNormal * WorldNormal)
```

<a id="sym-1394658"></a>

## Chaos::FCCDManager::ProjectCCD::__anon912c64f00302

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 933 · function

```
Chaos::FCCDManager::ProjectCCD::__anon912c64f00302(FPBDCollisionConstraint* C)
```

Лямбда AST · строки 933–937

```
932 Захват лямбды — []
934 Возвращает (C == nullptr) || (C->GetParticle0() == nullptr) || (C->GetParticle1() == nullptr)
```

<a id="sym-1394659"></a>

## Chaos::FCCDManager::ProjectCCD::__anon912c64f00402

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 952 · function

```
Chaos::FCCDManager::ProjectCCD::__anon912c64f00402(const FPBDCollisionConstraint& L, const FPBDCollisionConstraint& R)
```

Лямбда AST · строки 952–985

```
951 Захват лямбды — []
953 Объявляет — const FGenericParticleHandle LP0 = L.GetParticle0();
954 Объявляет — const FGenericParticleHandle LP1 = L.GetParticle1();
955 Объявляет — const FGenericParticleHandle RP0 = R.GetParticle0();
956 Объявляет — const FGenericParticleHandle RP1 = R.GetParticle1();
958 Объявляет — const bool bLCCD0 = LP0->CCDEnabled();
959 Объявляет — const bool bLCCD1 = LP1->CCDEnabled();
960 Объявляет — const bool bRCCD0 = RP0->CCDEnabled();
961 Объявляет — const bool bRCCD1 = RP1->CCDEnabled();
962 Объявляет — const bool bLDynamic0 = LP0->IsDynamic();
963 Объявляет — const bool bLDynamic1 = LP1->IsDynamic();
964 Объявляет — const bool bRDynamic0 = RP0->IsDynamic();
965 Объявляет — const bool bRDynamic1 = RP1->IsDynamic();
968 Объявляет — const bool bLHasNonCCDDynamic = (!bLCCD0 && bLDynamic0) || (!bLCCD1 && bLDynamic1);
969 Объявляет — const bool bRHasNonCCDDynamic = (!bRCCD0 && bRDynamic0) || (!bRCCD1 && bRDynamic1);
970 Если (bLHasNonCCDDynamic != bRHasNonCCDDynamic)
972   Возвращает bLHasNonCCDDynamic
976 Объявляет — const bool bLHasNonCCDKinematic = (!bLCCD0 && !bLDynamic0) || (!bLCCD1 && !bLDynamic1);
977 Объявляет — const bool bRHasNonCCDKinematic = (!bRCCD0 && !bRDynamic0) || (!bRCCD1 && !bRDynamic1);
978 Если (bLHasNonCCDKinematic != bRHasNonCCDKinematic)
980   Возвращает bRHasNonCCDKinematic
984 Возвращает false
```

<a id="sym-1394660"></a>

## Chaos::FCCDManager::OverwriteXUsingV

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 1085 · function

```
void Chaos::FCCDManager::OverwriteXUsingV(const FReal Dt)
```

AST · строки 1085–1093

```
1088 Перебор — for (FCCDParticle& CCDParticle : CCDParticles)
1090   Объявляет — TPBDRigidParticleHandle<FReal, 3>* Particle = CCDParticle.Particle;
1091   Вызывает Particle->SetX(Particle->GetP() - Particle->GetV() * Dt)
```

<a id="sym-1394661"></a>

## Chaos::FCCDHelpers::GetParticleTransformAtTOI

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 1101 · function

```
FRigidTransform3 Chaos::FCCDHelpers::GetParticleTransformAtTOI(const FGeometryParticleHandle * InParticle,const FReal TOI,const FReal Dt)
```

AST · строки 1101–1114

```
1105 Объявляет — const FConstGenericParticleHandle Particle = InParticle;
1106 Если (Particle->CCDEnabled())
1108   Объявляет — const FReal InvClampedTOI = FMath::Clamp(FReal(1) - TOI, FReal(0), FReal(1));
1109   Возвращает FRigidTransform3( Particle->P() - (InvClampedTOI * Dt) * Particle->V(), Particle->Q())
1113 Возвращает Particle->GetTransformXR()
```

<a id="sym-1394662"></a>

## Chaos::FCCDHelpers::DeltaExceedsThreshold

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 1116 · function

```
bool Chaos::FCCDHelpers::DeltaExceedsThreshold(const FVec3 & AxisThreshold,const FVec3 & DeltaX,const FQuat & R)
```

AST · строки 1116–1120

```
1118 Объявляет — FVec3 AbsLocalDelta, AxisThresholdScaled, AxisThresholdDiff;
1119 Возвращает DeltaExceedsThreshold(AxisThreshold, DeltaX, R, AbsLocalDelta, AxisThresholdScaled, AxisThresholdDiff)
```

<a id="sym-1394663"></a>

## Chaos::FCCDHelpers::DeltaExceedsThreshold

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 1122 · function

```
bool Chaos::FCCDHelpers::DeltaExceedsThreshold(const FVec3 & AxisThreshold,const FVec3 & DeltaX,const FQuat & R,FVec3 & OutAbsLocalDelta,FVec3 & OutAxisThresholdScaled,FVec3 & OutAxisThresholdDiff)
```

AST · строки 1122–1142

```
1124 Если (CVars::CCDEnableThresholdBoundsScale < 0.f)
1124   Возвращает false
1125 Если (CVars::CCDEnableThresholdBoundsScale == 0.f)
1125   Возвращает true
1130 Записывает в OutAbsLocalDelta значение R.UnrotateVector(DeltaX).GetAbs()
1136 Записывает в OutAxisThresholdScaled значение AxisThreshold * CVars::CCDEnableThresholdBoundsScale
1137 Записывает в OutAxisThresholdDiff значение OutAbsLocalDelta - OutAxisThresholdScaled
1141 Возвращает OutAxisThresholdDiff.GetMax() > 0.f
```

<a id="sym-1394664"></a>

## Chaos::FCCDHelpers::DeltaExceedsThreshold

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 1144 · function

```
bool Chaos::FCCDHelpers::DeltaExceedsThreshold(const FVec3 & AxisThreshold0,const FVec3 & DeltaX0,const FQuat & R0,const FVec3 & AxisThreshold1,const FVec3 & DeltaX1,const FQuat & R1)
```

AST · строки 1144–1172

```
1148 Возвращает FCCDHelpers::DeltaExceedsThreshold( // To combine axis thresholds: // * transform particle1's threshold into particle0's local space // * take the per-component minimum of each axis threshold // // To think about why we use component mininma to combine thresholds, // imagine what happens when a large object and a small object move // towards each other at the same speed. Say particle0 is the large // object, and then think about particle1's motion from particle0's // inertial frame of reference. In this case, clearly you should // choose particle1's threshold since it is the one that is moving.
			//
			// Since there's no preferred inertial frame, the correct choice // will always be to take the smaller object's threshold.
			AxisThreshold0.ComponentMin((R0 * R1.UnrotateVector(AxisThreshold1)).GetAbs()),

			// Taking the difference of the deltas gives the total delta - how
			// much the objects have moved towards each other. We choose to use
			// particle0 as the reference.
			DeltaX1 - DeltaX0,

			// Since we're doing this in particle0's space, we choose its rotation. R0)
```

<a id="sym-1394665"></a>

## Chaos::FCCDHelpers::DeltaExceedsThreshold

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 1174 · function

```
bool Chaos::FCCDHelpers::DeltaExceedsThreshold(const FGeometryParticleHandle & Particle0,const FGeometryParticleHandle & Particle1)
```

AST · строки 1174–1187

```
1178 Объявляет — const auto Rigid0 = Particle0.CastToRigidParticle();
1179 Объявляет — const auto Rigid1 = Particle1.CastToRigidParticle();
1180 Объявляет — const FVec3 DeltaX0 = Rigid0 ? Rigid0->GetP() - Rigid0->GetX() : FVec3::ZeroVector;
1181 Объявляет — const FVec3 DeltaX1 = Rigid1 ? Rigid1->GetP() - Rigid1->GetX() : FVec3::ZeroVector;
1182 Объявляет — const FQuat& R0 = Rigid0 ? Rigid0->GetQ() : Particle0.GetR();
1183 Объявляет — const FQuat& R1 = Rigid1 ? Rigid1->GetQ() : Particle1.GetR();
1184 Возвращает DeltaExceedsThreshold( Particle0.CCDAxisThreshold(), DeltaX0, R0, Particle1.CCDAxisThreshold(), DeltaX1, R1)
```

<a id="sym-1394666"></a>

## Chaos::FCCDHelpers::DeltaExceedsThreshold

Source/Runtime/Experimental/Chaos/Private/Chaos/CCDUtilities.cpp, строка 1189 · function

```
bool Chaos::FCCDHelpers::DeltaExceedsThreshold(const FGeometryParticleHandle & Particle0,const FGeometryParticleHandle & Particle1,const FReal Dt)
```

AST · строки 1189–1202

```
1193 Объявляет — const auto Rigid0 = Particle0.CastToRigidParticle();
1194 Объявляет — const auto Rigid1 = Particle1.CastToRigidParticle();
1195 Объявляет — const FVec3 DeltaX0 = Rigid0 ? Rigid0->GetV() * Dt : FVec3::ZeroVector;
1196 Объявляет — const FVec3 DeltaX1 = Rigid1 ? Rigid1->GetV() * Dt : FVec3::ZeroVector;
1197 Объявляет — const FQuat& R0 = Rigid0 ? Rigid0->GetQ() : Particle0.GetR();
1198 Объявляет — const FQuat& R1 = Rigid1 ? Rigid1->GetQ() : Particle1.GetR();
1199 Возвращает DeltaExceedsThreshold( Particle0.CCDAxisThreshold(), DeltaX0, R0, Particle1.CCDAxisThreshold(), DeltaX1, R1)
```

<a id="sym-1394667"></a>

## Chaos::FChaosArchiveContext::FChaosArchiveContext

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosArchive.cpp, строка 9 · function

```
Chaos::FChaosArchiveContext::FChaosArchiveContext()
```

AST · строки 9–11

```
9 Инициализирует — : TagCount(0)
10 Пустое тело функции.
```

<a id="sym-1394668"></a>

## Chaos::FChaosArchiveContext::~FChaosArchiveContext

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosArchive.cpp, строка 13 · function

```
Chaos::FChaosArchiveContext::~FChaosArchiveContext()
```

AST · строки 13–24

```
15 Перебор — for (auto Itr : ObjToSharedPtrHolder)
17   Операция — delete Itr.Value
20 Перебор — for (auto Itr : ObjToRefCountPtrHolder)
22   Операция — delete Itr.Value
```

<a id="sym-1394669"></a>

## Chaos::FChaosArchive::SerializeLegacy

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosArchive.cpp, строка 26 · function

```
void Chaos::FChaosArchive::SerializeLegacy(TUniquePtr<FImplicitObject> & Obj)
```

Передаёт управление FImplicitObject::SerializeLegacyHelper с аргументами InnerArchive, Obj. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает FImplicitObject::SerializeLegacyHelper(InnerArchive, Obj)
```

<a id="sym-1394670"></a>

## Chaos::FChaosArchiveMemoryTrackingContext::PushSection

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosArchive.cpp, строка 34 · function

```
void Chaos::FChaosArchiveMemoryTrackingContext::PushSection(const FName & SectionName,const int64 MemoryLocation,const bool bAbsorbChildren)
```

AST · строки 34–39

```
36 Вызывает check(SectionStack.Num() == 0 || SectionName != SectionStack.Top().Name)
37 Вызывает SectionStack.Push({ SectionName, MemoryLocation, 0, bAbsorbChildren })
38 Обновляет ChildAbsorbers операцией += с (int32)bAbsorbChildren
```

<a id="sym-1394671"></a>

## Chaos::FChaosArchiveMemoryTrackingContext::PopSection

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosArchive.cpp, строка 41 · function

```
void Chaos::FChaosArchiveMemoryTrackingContext::PopSection(const int64 MemoryLocation)
```

AST · строки 41–69

```
44 Объявляет — const FChaosArchiveSection Section = SectionStack.Pop(EAllowShrinking::No);
47 Обновляет ChildAbsorbers операцией -= с (int32)Section.bAbsorbChildren
50 Объявляет — const int64 SizeInclusive = MemoryLocation - Section.MemoryLocation;
51 Объявляет — const int64 SizeExclusive = SizeInclusive - Section.ChildMemory;
55 Если (ChildAbsorbers == 0)
58   Объявляет — FChaosArchiveSectionData& SectionData = SectionMap.FindOrAdd(Section.Name);
59   Обновляет SectionData.Count операцией += с 1
60   Обновляет SectionData.SizeInclusive операцией += с SizeInclusive
61   Обновляет SectionData.SizeExclusive операцией += с SizeExclusive
64   Перебор — for (FChaosArchiveSection& Parent : SectionStack)
66     Обновляет Parent.ChildMemory операцией += с SizeExclusive
```

<a id="sym-1394672"></a>

## Chaos::FChaosArchiveMemoryTrackingContext::BeginSerialize

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosArchive.cpp, строка 71 · function

```
void Chaos::FChaosArchiveMemoryTrackingContext::BeginSerialize(const int64 MemoryLocation)
```

AST · строки 71–77

```
73 Если (SectionStack.Num() == 0)
75   Вызывает PushSection(UntrackedName, MemoryLocation, false)
```

<a id="sym-1394673"></a>

## Chaos::FChaosArchiveMemoryTrackingContext::EndSerialize

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosArchive.cpp, строка 79 · function

```
void Chaos::FChaosArchiveMemoryTrackingContext::EndSerialize(const int64 MemoryLocation)
```

AST · строки 79–85

```
81 Если (SectionStack.Top().Name == UntrackedName)
83   Вызывает PopSection(MemoryLocation)
```

<a id="sym-1394674"></a>

## Chaos::DebugDraw::DrawDebugPoint

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 151 · function

```
void Chaos::DebugDraw::DrawDebugPoint(const FVector & Position,const FColor & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 151–161

```
153 Если (bChaosDebugDraw_UseNewQueue)
155   Вызывает FChaosDDPrimitives::DrawPoint(Position, Color, Thickness, LifeTime)
157 Иначе
159   Вызывает FDebugDrawQueue::GetInstance().DrawDebugPoint(Position, Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
```

<a id="sym-1394675"></a>

## Chaos::DebugDraw::DrawDebugLine

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 163 · function

```
void Chaos::DebugDraw::DrawDebugLine(const FVector & LineStart,const FVector & LineEnd,const FColor & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 163–173

```
165 Если (bChaosDebugDraw_UseNewQueue)
167   Вызывает FChaosDDPrimitives::DrawLine(LineStart, LineEnd, Color, Thickness, LifeTime)
169 Иначе
171   Вызывает FDebugDrawQueue::GetInstance().DrawDebugLine(LineStart, LineEnd, Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
```

<a id="sym-1394676"></a>

## Chaos::DebugDraw::DrawDebugSphere

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 175 · function

```
void Chaos::DebugDraw::DrawDebugSphere(FVector const & Center,FReal Radius,int32 Segments,const FColor & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 175–185

```
177 Если (bChaosDebugDraw_UseNewQueue)
179   Вызывает FChaosDDPrimitives::DrawSphere(Center, float(Radius), Color, Thickness, LifeTime)
181 Иначе
183   Вызывает FDebugDrawQueue::GetInstance().DrawDebugSphere(Center, Radius, Segments, Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
```

<a id="sym-1394677"></a>

## Chaos::DebugDraw::DrawDebugBox

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 187 · function

```
void Chaos::DebugDraw::DrawDebugBox(FVector const & Center,FVector const & Extent,const FQuat & Rotation,FColor const & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 187–197

```
189 Если (bChaosDebugDraw_UseNewQueue)
191   Вызывает FChaosDDPrimitives::DrawBox(Center, Rotation, Extent, Color, Thickness, LifeTime)
193 Иначе
195   Вызывает FDebugDrawQueue::GetInstance().DrawDebugBox(Center, Extent, Rotation, Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
```

<a id="sym-1394678"></a>

## Chaos::DebugDraw::DrawDebugString

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 199 · function

```
void Chaos::DebugDraw::DrawDebugString(FVector const & TextLocation,const FString & Text,class AActor * TestBaseActor,FColor const & Color,float LifeTime,bool bDrawShadow,float FontScale)
```

AST · строки 199–209

```
201 Если (bChaosDebugDraw_UseNewQueue)
203   Вызывает FChaosDDPrimitives::DrawString(TextLocation, Text, Color, FontScale, bDrawShadow, LifeTime)
205 Иначе
207   Вызывает FDebugDrawQueue::GetInstance().DrawDebugString(TextLocation, Text, TestBaseActor, Color, LifeTime, bDrawShadow, FontScale)
```

<a id="sym-1394679"></a>

## Chaos::DebugDraw::DrawDebugCircle

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 211 · function

```
void Chaos::DebugDraw::DrawDebugCircle(const FVector & Center,FReal Radius,int32 Segments,const FColor & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness,const FMatrix & Axes,bool bDrawAxis)
```

AST · строки 211–221

```
213 Если (bChaosDebugDraw_UseNewQueue)
215   Вызывает FChaosDDPrimitives::DrawCircle(Center, Axes, float(Radius), Color, Thickness, LifeTime)
217 Иначе
219   Вызывает FDebugDrawQueue::GetInstance().DrawDebugCircle(Center, Radius, Segments, Color, bPersistentLines, LifeTime, DepthPriority, Thickness, Axes.GetUnitAxis(EAxis::Y), Axes.GetUnitAxis(EAxis::Z), bDrawAxis)
```

<a id="sym-1394680"></a>

## Chaos::DebugDraw::DrawDebugCapsule

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 223 · function

```
void Chaos::DebugDraw::DrawDebugCapsule(const FVector & Center,FReal HalfHeight,FReal Radius,const FQuat & Rotation,const FColor & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 223–233

```
225 Если (bChaosDebugDraw_UseNewQueue)
227   Вызывает FChaosDDPrimitives::DrawCapsule(Center, Rotation, float(HalfHeight), float(Radius), Color, Thickness, LifeTime)
229 Иначе
231   Вызывает FDebugDrawQueue::GetInstance().DrawDebugCapsule(Center, HalfHeight, Radius, Rotation, Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
```

<a id="sym-1394681"></a>

## Chaos::DebugDraw::DrawDebugDirectionalArrow

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 235 · function

```
void Chaos::DebugDraw::DrawDebugDirectionalArrow(const FVector & LineStart,const FVector & LineEnd,float ArrowSize,const FColor & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 235–245

```
237 Если (bChaosDebugDraw_UseNewQueue)
239   Вызывает FChaosDDPrimitives::DrawArrow(LineStart, LineEnd, ArrowSize, Color, Thickness, LifeTime)
241 Иначе
243   Вызывает FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(LineStart, LineEnd, ArrowSize, Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
```

<a id="sym-1394682"></a>

## Chaos::DebugDraw::GetCenterOfInterest

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 247 · function

```
FVector Chaos::DebugDraw::GetCenterOfInterest()
```

AST · строки 247–257

```
249 Если (bChaosDebugDraw_UseNewQueue)
251   Возвращает ChaosDD::Private::FChaosDDContext::GetWriter().GetDrawRegion().Center
253 Иначе
255   Возвращает FDebugDrawQueue::GetInstance().GetCenterOfInterest()
```

<a id="sym-1394683"></a>

## Chaos::DebugDraw::GetRadiusOfInterest

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 259 · function

```
FReal Chaos::DebugDraw::GetRadiusOfInterest()
```

AST · строки 259–269

```
261 Если (bChaosDebugDraw_UseNewQueue)
263   Возвращает ChaosDD::Private::FChaosDDContext::GetWriter().GetDrawRegion().W
265 Иначе
267   Возвращает FDebugDrawQueue::GetInstance().GetRadiusOfInterest()
```

<a id="sym-1394684"></a>

## Chaos::DebugDraw::IsInRegionOfInterest

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 271 · function

```
bool Chaos::DebugDraw::IsInRegionOfInterest(FVector Pos)
```

AST · строки 271–281

```
273 Если (bChaosDebugDraw_UseNewQueue)
275   Возвращает ChaosDD::Private::FChaosDDContext::GetWriter().IsInDrawRegion(Pos)
277 Иначе
279   Возвращает FDebugDrawQueue::GetInstance().IsInRegionOfInterest(Pos)
```

<a id="sym-1394685"></a>

## Chaos::DebugDraw::IsInRegionOfInterest

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 283 · function

```
bool Chaos::DebugDraw::IsInRegionOfInterest(FVector Pos,FReal Radius)
```

AST · строки 283–293

```
285 Если (bChaosDebugDraw_UseNewQueue)
287   Возвращает ChaosDD::Private::FChaosDDContext::GetWriter().IsInDrawRegion(FSphere3d(Pos, Radius))
289 Иначе
291   Возвращает FDebugDrawQueue::GetInstance().IsInRegionOfInterest(Pos, Radius)
```

<a id="sym-1394686"></a>

## Chaos::DebugDraw::IsInRegionOfInterest

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 295 · function

```
bool Chaos::DebugDraw::IsInRegionOfInterest(FAABB3 Bounds)
```

AST · строки 295–305

```
297 Если (bChaosDebugDraw_UseNewQueue)
299   Возвращает ChaosDD::Private::FChaosDDContext::GetWriter().IsInDrawRegion(FBox3d(Bounds.Min(), Bounds.Max()))
301 Иначе
303   Возвращает FDebugDrawQueue::GetInstance().IsInRegionOfInterest(Bounds)
```

<a id="sym-1394687"></a>

## Chaos::DebugDraw::GetDefaultShapesColorsByState

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 335 · prototype

```
FChaosDebugDrawSettings ChaosDefaultDebugDebugDrawSettings (1.5f,4.0f,4.0f,2.0f,2.0f,0.0f,5.0f,2.0f,0.15f,1.0f,10.0f,1.5f,1.0f,2.0f,0.0f,0.0f,0.0f,0.0f,0.0f,10,true,false,false,,GetDefaultShapesColorsByShapeType (),GetDefaultBoundsColorsByState (),GetDefaultBoundsColorsByShapeType ()) Chaos::DebugDraw::GetDefaultShapesColorsByState()
```

Реализация для этой записи пока не установлена.

<a id="sym-1394688"></a>

## Chaos::DebugDraw::GetChaosDebugDrawSettings

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 341 · function

```
const FChaosDebugDrawSettings & Chaos::DebugDraw::GetChaosDebugDrawSettings(const FChaosDebugDrawSettings * InSettings)
```

Границы Ctags · строки 341–349

```
343 Если (InSettings != nullptr)
345   Возвращает *InSettings
348 Возвращает ChaosDefaultDebugDebugDrawSettings
```

<a id="sym-1394689"></a>

## Chaos::DebugDraw::FChaosDebugDrawColorsByState::FChaosDebugDrawColorsByState

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 353 · function

```
Chaos::DebugDraw::FChaosDebugDrawColorsByState::FChaosDebugDrawColorsByState(FColor InDynamicColor,FColor InSleepingColor,FColor InKinematicColor,FColor InStaticColor,FColor InDebrisColor)
```

AST · строки 353–365

```
360 Инициализирует — : DynamicColor(InDynamicColor) , SleepingColor(InSleepingColor) , KinematicColor(InKinematicColor) , StaticColor(InStaticColor) , DebrisColor(InDebrisColor)
365 Пустое тело функции.
```

<a id="sym-1394690"></a>

## Chaos::DebugDraw::FChaosDebugDrawColorsByState::GetColorFromState

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 367 · function

```
FColor Chaos::DebugDraw::FChaosDebugDrawColorsByState::GetColorFromState(EObjectStateType State,bool bIsDebris) const
```

AST · строки 367–382

```
369 Если (bIsDebris && (State != EObjectStateType::Sleeping))
371   Возвращает DebrisColor
374 Выбор ветви — switch (State)
376   Ветка EObjectStateType::Sleeping
376     Возвращает SleepingColor
377   Ветка EObjectStateType::Kinematic
377     Возвращает KinematicColor
378   Ветка EObjectStateType::Static
378     Возвращает StaticColor
379   Ветка EObjectStateType::Dynamic
379     Возвращает DynamicColor
380   Ветка default
380     Возвращает FColor::Purple
```

<a id="sym-1394691"></a>

## Chaos::DebugDraw::GetDefaultShapesColorsByState

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 384 · function

```
const FChaosDebugDrawColorsByState & Chaos::DebugDraw::GetDefaultShapesColorsByState()
```

Границы Ctags · строки 384–397

```
387 Объявляет — static FChaosDebugDrawColorsByState ChaosDefaultShapesColorsByState { /* InDynamicColor = */ FColor(255, 255, 0), /* InSleepingColor = */ FColor(128, 128, 128), /* InKinematicColor = */ FColor(0, 128, 255), /* InStaticColor = */ FColor(255, 0, 0), /* InDebrisColor = */ FColor(0, 255, 0), };
396 Возвращает ChaosDefaultShapesColorsByState
```

<a id="sym-1394692"></a>

## Chaos::DebugDraw::GetDefaultBoundsColorsByState

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 399 · function

```
const FChaosDebugDrawColorsByState & Chaos::DebugDraw::GetDefaultBoundsColorsByState()
```

Границы Ctags · строки 399–412

```
402 Объявляет — static FChaosDebugDrawColorsByState ChaosDefaultBoundsColorsByState { /* InDynamicColor = */ FColor(128, 128, 0), /* InSleepingColor = */ FColor(64, 64, 64), /* InKinematicColor = */ FColor(0, 64, 128), /* InStaticColor = */ FColor(128, 0, 0), /* InDebrisColor = */ FColor(0, 128, 0), };
411 Возвращает ChaosDefaultBoundsColorsByState
```

<a id="sym-1394693"></a>

## Chaos::DebugDraw::GetDefaultShapesColorsPreIntegrate

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 414 · function

```
const FChaosDebugDrawColorsByState & Chaos::DebugDraw::GetDefaultShapesColorsPreIntegrate()
```

Границы Ctags · строки 414–427

```
417 Объявляет — static FChaosDebugDrawColorsByState ChaosDefaultShapesColors { /* InDynamicColor = */ FColor(64, 64, 0), /* InSleepingColor = */ FColor(0, 0, 0), /* InKinematicColor = */ FColor(0, 32, 64), /* InStaticColor = */ FColor(64, 0, 0), /* InDebrisColor = */ FColor(0, 64, 0), };
426 Возвращает ChaosDefaultShapesColors
```

<a id="sym-1394694"></a>

## Chaos::DebugDraw::GetDefaultShapesColorsPostIntegrate

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 429 · function

```
const FChaosDebugDrawColorsByState & Chaos::DebugDraw::GetDefaultShapesColorsPostIntegrate()
```

Границы Ctags · строки 429–442

```
432 Объявляет — static FChaosDebugDrawColorsByState ChaosDefaultShapesColors { /* InDynamicColor = */ FColor(255, 255, 0), /* InSleepingColor = */ FColor(128, 128, 128), /* InKinematicColor = */ FColor(0, 128, 255), /* InStaticColor = */ FColor(255, 0, 0), /* InDebrisColor = */ FColor(0, 255, 0), };
441 Возвращает ChaosDefaultShapesColors
```

<a id="sym-1394695"></a>

## Chaos::DebugDraw::GetDefaultShapesColorsCollisionDetection

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 444 · function

```
const FChaosDebugDrawColorsByState & Chaos::DebugDraw::GetDefaultShapesColorsCollisionDetection()
```

Границы Ctags · строки 444–457

```
447 Объявляет — static FChaosDebugDrawColorsByState ChaosDefaultShapesColors { /* InDynamicColor = */ FColor(0, 255, 0), /* InSleepingColor = */ FColor(0, 255, 0), /* InKinematicColor = */ FColor(0, 0, 0), /* InStaticColor = */ FColor(0, 0, 0), /* InDebrisColor = */ FColor(0, 255, 0), };
456 Возвращает ChaosDefaultShapesColors
```

<a id="sym-1394696"></a>

## Chaos::DebugDraw::GetIndexColor

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 459 · function

```
FColor Chaos::DebugDraw::GetIndexColor(const int32 Index)
```

AST · строки 459–477

```
461 Объявляет — static const FColor Colors[] = { FColor::Red, FColor::Orange, FColor::Yellow, FColor::Green, FColor::Emerald, FColor::Cyan, FColor::Turquoise, FColor::Blue, FColor::Magenta, FColor::Purple, };
474 Объявляет — const int32 NumColors = UE_ARRAY_COUNT(Colors);
476 Возвращает Colors[Index % NumColors]
```

<a id="sym-1394697"></a>

## Chaos::DebugDraw::GetIslandColor

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 480 · function

```
FColor Chaos::DebugDraw::GetIslandColor(const int32 IslandIndex,const bool bIsAwake)
```

AST · строки 480–496

```
482 Объявляет — static const FColor SleepingColor = FColor::Black;
483 Объявляет — static const FColor NullColor = FColor::White;
485 Если (IslandIndex == INDEX_NONE)
487   Возвращает NullColor
490 Если (!bIsAwake)
492   Возвращает SleepingColor
495 Возвращает GetIndexColor(IslandIndex)
```

<a id="sym-1394698"></a>

## Chaos::DebugDraw::FChaosDebugDrawColorsByShapeType::FChaosDebugDrawColorsByShapeType

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 501 · function

```
Chaos::DebugDraw::FChaosDebugDrawColorsByShapeType::FChaosDebugDrawColorsByShapeType(FColor InSimpleTypeColor,FColor InConvexColor,FColor InHeightFieldColor,FColor InTriangleMeshColor,FColor InLevelSetColor)
```

AST · строки 501–513

```
508 Инициализирует — : SimpleTypeColor(InSimpleTypeColor) , ConvexColor(InConvexColor) , HeightFieldColor(InHeightFieldColor) , TriangleMeshColor(InTriangleMeshColor) , LevelSetColor(InLevelSetColor)
513 Пустое тело функции.
```

<a id="sym-1394699"></a>

## Chaos::DebugDraw::FChaosDebugDrawColorsByShapeType::GetColorFromShapeType

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 515 · function

```
FColor Chaos::DebugDraw::FChaosDebugDrawColorsByShapeType::GetColorFromShapeType(EImplicitObjectType ShapeType) const
```

AST · строки 515–531

```
517 Выбор ветви — switch(ShapeType)
519   Ветка ImplicitObjectType::Sphere
519     Возвращает SimpleTypeColor
520   Ветка ImplicitObjectType::Box
520     Возвращает SimpleTypeColor
521   Ветка ImplicitObjectType::Plane
521     Возвращает SimpleTypeColor
522   Ветка ImplicitObjectType::Capsule
522     Возвращает SimpleTypeColor
523   Ветка ImplicitObjectType::TaperedCylinder
523     Возвращает SimpleTypeColor
524   Ветка ImplicitObjectType::Cylinder
524     Возвращает SimpleTypeColor
525   Ветка ImplicitObjectType::Convex
525     Возвращает ConvexColor
526   Ветка ImplicitObjectType::HeightField
526     Возвращает HeightFieldColor
527   Ветка ImplicitObjectType::TriangleMesh
527     Возвращает TriangleMeshColor
528   Ветка ImplicitObjectType::LevelSet
528     Возвращает LevelSetColor
529   Ветка default
529     Возвращает FColor::Purple
530 Операция — ;
```

<a id="sym-1394700"></a>

## Chaos::DebugDraw::GetDefaultShapesColorsByShapeType

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 533 · function

```
const FChaosDebugDrawColorsByShapeType & Chaos::DebugDraw::GetDefaultShapesColorsByShapeType()
```

Границы Ctags · строки 533–545

```
536 Объявляет — static FChaosDebugDrawColorsByShapeType ChaosDefaultShapesColorsByShapeType( /* InSimpleTypeColor, */ FColor(0, 255, 0), /* InConvexColor, */ FColor(0, 255, 255), /* InHeightFieldColor, */ FColor(0, 0, 255), /* InTriangleMeshColor, */ FColor(255, 0, 0), /* InLevelSetColor */ FColor(255, 0, 128) );
544 Возвращает ChaosDefaultShapesColorsByShapeType
```

<a id="sym-1394701"></a>

## Chaos::DebugDraw::GetDefaultBoundsColorsByShapeType

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 547 · function

```
const FChaosDebugDrawColorsByShapeType & Chaos::DebugDraw::GetDefaultBoundsColorsByShapeType()
```

Границы Ctags · строки 547–559

```
550 Объявляет — static FChaosDebugDrawColorsByShapeType ChaosDefaultBoundsColorsByShapeType( /* InSimpleTypeColor, */ FColor(0, 128, 0), /* InConvexColor, */ FColor(0, 128, 128), /* InHeightFieldColor, */ FColor(0, 0, 128), /* InTriangleMeshColor, */ FColor(128, 0, 0), /* InLevelSetColor */ FColor(128, 0, 64) );
558 Возвращает ChaosDefaultBoundsColorsByShapeType
```

<a id="sym-1394702"></a>

## Chaos::DebugDraw::ParticleIsOneWayInteraction

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 565 · function

```
bool Chaos::DebugDraw::ParticleIsOneWayInteraction(const FGeometryParticleHandle * Particle)
```

AST · строки 565–572

```
567 Если (const FPBDRigidParticleHandle* Rigid = Particle->CastToRigidParticle())
569   Возвращает Rigid->OneWayInteraction()
571 Возвращает false
```

<a id="sym-1394703"></a>

## Chaos::DebugDraw::GetParticleShapeDefaultColor

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 574 · function

```
FColor Chaos::DebugDraw::GetParticleShapeDefaultColor(const FGeometryParticleHandle * Particle,const FChaosDebugDrawSettings & DebugDrawSettings)
```

AST · строки 574–577

```
576 Возвращает DebugDrawSettings.ShapesColorsPerState.GetColorFromState(Particle->ObjectState(), ParticleIsOneWayInteraction(Particle))
```

<a id="sym-1394704"></a>

## Chaos::DebugDraw::IsParticleQueryOnly

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 583 · function

```
bool Chaos::DebugDraw::IsParticleQueryOnly(const FGeometryParticleHandle * InParticle)
```

AST · строки 583–593

```
585 Перебор — for (const FShapeInstancePtr& ShapeInstance : InParticle->ShapeInstances())
587   Если (ShapeInstance->GetSimEnabled() || ShapeInstance->GetIsProbe())
589     Возвращает false
592 Возвращает true
```

<a id="sym-1394705"></a>

## Chaos::DebugDraw::IsParticleSimOnly

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 595 · function

```
bool Chaos::DebugDraw::IsParticleSimOnly(const FGeometryParticleHandle * InParticle)
```

AST · строки 595–605

```
597 Перебор — for (const FShapeInstancePtr& ShapeInstance : InParticle->ShapeInstances())
599   Если (ShapeInstance->GetQueryEnabled() || ShapeInstance->GetIsProbe())
601     Возвращает false
604 Возвращает true
```

<a id="sym-1394706"></a>

## Chaos::DebugDraw::IsParticleProbeOnly

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 607 · function

```
bool Chaos::DebugDraw::IsParticleProbeOnly(const FGeometryParticleHandle * InParticle)
```

AST · строки 607–617

```
609 Перебор — for (const FShapeInstancePtr& ShapeInstance : InParticle->ShapeInstances())
611   Если (ShapeInstance->GetQueryEnabled() || ShapeInstance->GetSimEnabled())
613     Возвращает false
616 Возвращает true
```

<a id="sym-1394707"></a>

## Chaos::DebugDraw::ShouldIgnoreParticle

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 619 · function

```
bool Chaos::DebugDraw::ShouldIgnoreParticle(const FGeometryParticleHandle * InParticle)
```

AST · строки 619–666

```
621 Если (!CVars::ChaosSolverDrawShapesShowStatic)
623   Если (FConstGenericParticleHandle(InParticle)->IsStatic())
625     Возвращает true
628 Если (!CVars::ChaosSolverDrawShapesShowKinematic)
630   Если (FConstGenericParticleHandle(InParticle)->IsKinematic())
632     Возвращает true
635 Если (!CVars::ChaosSolverDrawShapesShowDynamic)
637   Если (FConstGenericParticleHandle(InParticle)->IsDynamic())
639     Возвращает true
643 Если (!bChaosDebugDebugDrawShowQueryOnlyShapes)
645   Если (IsParticleQueryOnly(InParticle))
647     Возвращает true
650 Если (!bChaosDebugDebugDrawShowSimOnlyShapes)
652   Если (IsParticleSimOnly(InParticle))
654     Возвращает true
657 Если (!bChaosDebugDebugDrawShowProbeOnlyShapes)
659   Если (IsParticleProbeOnly(InParticle))
661     Возвращает true
665 Возвращает false
```

<a id="sym-1394708"></a>

## Chaos::DebugDraw::DrawShapesImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 671 · prototype

```
void Chaos::DebugDraw::DrawShapesImpl(const FGeometryParticleHandle * Particle,const FRigidTransform3 & ShapeTransform,const FImplicitObject * Implicit,const FPerShapeData * Shape,const FReal Margin,const FColor & Color,const FRealSingle Duration,const FChaosDebugDrawSettings & Settings)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394718)

Комментарий исходника

```

```

<a id="sym-1394709"></a>

## Chaos::DebugDraw::DrawShape

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 674 · function

```
void Chaos::DebugDraw::DrawShape(const FRigidTransform3 & ShapeTransform,const FImplicitObject * Implicit,const FPerShapeData * Shape,const FColor & Color,const float Duration,const FChaosDebugDrawSettings * Settings)
```

AST · строки 674–677

```
676 Вызывает DrawShapesImpl(nullptr, ShapeTransform, Implicit, Shape, 0.0f, Color, Duration, GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394710"></a>

## Chaos::DebugDraw::DrawShapesConvexImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 679 · function

```
void Chaos::DebugDraw::DrawShapesConvexImpl(const TGeometryParticleHandle<FReal,3> * Particle,const FRigidTransform3 & ShapeTransform,const FConvex * Shape,const FReal InMargin,const FColor & Color,const FRealSingle Duration,const FChaosDebugDrawSettings & Settings)
```

AST · строки 679–720

```
681 Если (Shape->HasStructureData())
683   Объявляет — const FReal Margin = InMargin + Shape->GetMargin();
685   Цикл — for (int32 PlaneIndex = 0; PlaneIndex < Shape->GetFaces().Num(); ++PlaneIndex)
687     Объявляет — const int32 PlaneVerticesNum = Shape->NumPlaneVertices(PlaneIndex);
688     Цикл — for (int32 PlaneVertexIndex = 0; PlaneVertexIndex < PlaneVerticesNum; ++PlaneVertexIndex)
690       Объявляет — const int32 VertexIndex0 = Shape->GetPlaneVertex(PlaneIndex, PlaneVertexIndex);
691       Объявляет — const int32 VertexIndex1 = Shape->GetPlaneVertex(PlaneIndex, Utilities::WrapIndex(PlaneVertexIndex + 1, 0, PlaneVerticesNum));
693       Объявляет — const FVec3 OuterP0 = ShapeTransform.TransformPosition(FVector(Shape->GetVertex(VertexIndex0)));
694       Объявляет — const FVec3 OuterP1 = ShapeTransform.TransformPosition(FVector(Shape->GetVertex(VertexIndex1)));
696       Объявляет — const FVec3 N0 = ShapeTransform.TransformVectorNoScale(Shape->GetPlane(PlaneIndex).Normal());
697       Объявляет — const FVec3 ExplodeDelta = ChaosDebugDrawConvexExplodeDistance * N0;
700       Вызывает DrawDebugLine(OuterP0 + ExplodeDelta, OuterP1 + ExplodeDelta, Color, false, Duration, uint8(Settings.DrawPriority), Settings.ShapeThicknesScale * Settings.LineThickness)
703       Если (Margin > 0.0f)
705         Объявляет — const FRealSingle LineThickness = 0.5f * Settings.ShapeThicknesScale * Settings.LineThickness;
706         Объявляет — const FVec3 InnerP0 = ShapeTransform.TransformPositionNoScale(Shape->GetMarginAdjustedVertexScaled(VertexIndex0, Margin, ShapeTransform.GetScale3D(), nullptr));
707         Объявляет — const FVec3 InnerP1 = ShapeTransform.TransformPositionNoScale(Shape->GetMarginAdjustedVertexScaled(VertexIndex1, Margin, ShapeTransform.GetScale3D(), nullptr));
708         Вызывает DrawDebugLine(InnerP0, InnerP1, FColor::Blue, false, Duration, uint8(Settings.DrawPriority), LineThickness)
709         Вызывает DrawDebugLine(InnerP0, OuterP0, FColor::Black, false, Duration, uint8(Settings.DrawPriority), LineThickness)
713       Если (bChaosDebugDebugDrawConvexVertices)
715         Вызывает DrawDebugLine(OuterP0 + ExplodeDelta, OuterP0 + ExplodeDelta + Settings.DrawScale * 20.0f * N0, FColor::Green, false, Duration, uint8(Settings.DrawPriority), Settings.LineThickness)
```

<a id="sym-1394711"></a>

## Chaos::DebugDraw::DrawShapesHeightFieldImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 722 · function

```
void Chaos::DebugDraw::DrawShapesHeightFieldImpl(const TGeometryParticleHandle<FReal,3> * Particle,const FRigidTransform3 & ShapeTransform,const FHeightField * Shape,const FColor & Color,const FRealSingle Duration,const FChaosDebugDrawSettings & Settings)
```

AST · строки 722–738

```
724 Объявляет — const FVec3& WorldQueryCenter = GetCenterOfInterest();
725 Объявляет — const FReal WorldQueryRadius = GetRadiusOfInterest();
726 Объявляет — const FAABB3 WorldQueryBounds = FAABB3(WorldQueryCenter - FVec3(WorldQueryRadius), WorldQueryCenter + FVec3(WorldQueryRadius));
727 Объявляет — const FAABB3 LocalQueryBounds = WorldQueryBounds.InverseTransformedAABB(ShapeTransform);
729 Вызывает Shape->VisitTriangles(LocalQueryBounds, ShapeTransform, [&](const FTriangle& Tri, const int32 TriangleIndex, const int32 VertexIndex0, const int32 VertexIndex1, const int32 VertexIndex2) { const FVec3& A = Tri[0]; const FVec3& B = Tri[1]; const FVec3& C = Tri[2]; DrawDebugLine(A, B, Color, false, Duration, 0, Settings.ShapeThicknesScale * Settings.LineThickness); DrawDebugLine(B, C, Color, false, Duration, 0, Settings.ShapeThicknesScale * Settings.LineThickness); DrawDebugLine(C, A, Color, false, Duration, 0, Settings.ShapeThicknesScale * Settings.LineThickness); })
```

<a id="sym-1394712"></a>

## Chaos::DebugDraw::DrawShapesHeightFieldImpl::__anone048098d0102

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 730 · function

```
Chaos::DebugDraw::DrawShapesHeightFieldImpl::__anone048098d0102(const FTriangle& Tri, const int32 TriangleIndex, const int32 VertexIndex0, const int32 VertexIndex1, const int32 VertexIndex2)
```

Лямбда AST · строки 730–737

```
729 Захват лямбды — [&]
731 Объявляет — const FVec3& A = Tri[0];
732 Объявляет — const FVec3& B = Tri[1];
733 Объявляет — const FVec3& C = Tri[2];
734 Вызывает DrawDebugLine(A, B, Color, false, Duration, 0, Settings.ShapeThicknesScale * Settings.LineThickness)
735 Вызывает DrawDebugLine(B, C, Color, false, Duration, 0, Settings.ShapeThicknesScale * Settings.LineThickness)
736 Вызывает DrawDebugLine(C, A, Color, false, Duration, 0, Settings.ShapeThicknesScale * Settings.LineThickness)
```

<a id="sym-1394713"></a>

## Chaos::DebugDraw::DrawShapesTriangleMeshImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 740 · function

```
void Chaos::DebugDraw::DrawShapesTriangleMeshImpl(const TGeometryParticleHandle<FReal,3> * Particle,const FRigidTransform3 & ShapeTransform,const FTriangleMeshImplicitObject * Shape,const FColor & Color,const FRealSingle Duration,const FChaosDebugDrawSettings & Settings)
```

AST · строки 740–756

```
742 Объявляет — const FVec3& WorldQueryCenter = GetCenterOfInterest();
743 Объявляет — const FReal WorldQueryRadius = GetRadiusOfInterest();
744 Объявляет — const FAABB3 WorldQueryBounds = FAABB3(WorldQueryCenter - FVec3(WorldQueryRadius), WorldQueryCenter + FVec3(WorldQueryRadius));
745 Объявляет — const FAABB3 LocalQueryBounds = WorldQueryBounds.InverseTransformedAABB(ShapeTransform);
747 Вызывает Shape->VisitTriangles(LocalQueryBounds, ShapeTransform, [&](const FTriangle& Tri, const int32 TriangleIndex, const int32 VertexIndex0, const int32 VertexIndex1, const int32 VertexIndex2) { const FVec3& A = Tri[0]; const FVec3& B = Tri[1]; const FVec3& C = Tri[2]; DrawDebugLine(A, B, Color, false, Duration, 0, Settings.ShapeThicknesScale * Settings.LineThickness); DrawDebugLine(B, C, Color, false, Duration, 0, Settings.ShapeThicknesScale * Settings.LineThickness); DrawDebugLine(C, A, Color, false, Duration, 0, Settings.ShapeThicknesScale * Settings.LineThickness); })
```

<a id="sym-1394714"></a>

## Chaos::DebugDraw::DrawShapesTriangleMeshImpl::__anone048098d0202

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 748 · function

```
Chaos::DebugDraw::DrawShapesTriangleMeshImpl::__anone048098d0202(const FTriangle& Tri, const int32 TriangleIndex, const int32 VertexIndex0, const int32 VertexIndex1, const int32 VertexIndex2)
```

Лямбда AST · строки 748–755

```
747 Захват лямбды — [&]
749 Объявляет — const FVec3& A = Tri[0];
750 Объявляет — const FVec3& B = Tri[1];
751 Объявляет — const FVec3& C = Tri[2];
752 Вызывает DrawDebugLine(A, B, Color, false, Duration, 0, Settings.ShapeThicknesScale * Settings.LineThickness)
753 Вызывает DrawDebugLine(B, C, Color, false, Duration, 0, Settings.ShapeThicknesScale * Settings.LineThickness)
754 Вызывает DrawDebugLine(C, A, Color, false, Duration, 0, Settings.ShapeThicknesScale * Settings.LineThickness)
```

<a id="sym-1394715"></a>

## Chaos::DebugDraw::DrawShapesLevelSetImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 758 · function

```
void Chaos::DebugDraw::DrawShapesLevelSetImpl(const TGeometryParticleHandle<FReal,3> * Particle,const FRigidTransform3 & ShapeTransform,const FLevelSet * Shape,const FColor & Color,const FRealSingle Duration,const FChaosDebugDrawSettings & Settings)
```

AST · строки 758–782

```
760 Если (!Settings.bShowLevelSetCollision)
762   Завершает вызов без значения
765 Если (Particle == nullptr)
767   Завершает вызов без значения
770 Если (const TPBDRigidParticleHandle<FReal, 3>* Rigid = Particle->CastToRigidParticle())
772   Объявляет — const TUniquePtr<TBVHParticles<FReal, 3>>& CollisionParticles = Rigid->CollisionParticles();
773   Если (CollisionParticles != nullptr)
775     Цикл — for (int32 ParticleIndex = 0; ParticleIndex < (int32)CollisionParticles->Size(); ++ParticleIndex)
777       Объявляет — const FVec3 P = ShapeTransform.TransformPosition(CollisionParticles->GetX(ParticleIndex));
778       Вызывает DrawDebugPoint(P, Color, false, Duration, 0, Settings.PointSize)
```

<a id="sym-1394716"></a>

## Chaos::DebugDraw::DrawShapesScaledImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 785 · function

```
void Chaos::DebugDraw::DrawShapesScaledImpl(const FGeometryParticleHandle * Particle,const FRigidTransform3 & ShapeTransform,const FImplicitObject * Implicit,const FPerShapeData * Shape,const FReal Margin,const FColor & Color,const FRealSingle Duration,const FChaosDebugDrawSettings & Settings)
```

AST · строки 785–845

```
787 Объявляет — const EImplicitObjectType PackedType = Implicit->GetType();
788 Объявляет — const EImplicitObjectType InnerType = GetInnerType(PackedType);
789 Вызывает CHAOS_CHECK(IsScaled(PackedType))
790 Вызывает CHAOS_CHECK(IsInstanced(PackedType) == bInstanced)
792 Объявляет — FRigidTransform3 ScaleTM = FRigidTransform3::Identity;
793 Выбор ветви — switch (InnerType)
795   Ветка ImplicitObjectType::Sphere
796     Выходит из ближайшего цикла или switch — break;
797   Ветка ImplicitObjectType::Box
798     Выходит из ближайшего цикла или switch — break;
799   Ветка ImplicitObjectType::Plane
800     Выходит из ближайшего цикла или switch — break;
801   Ветка ImplicitObjectType::Capsule
802     Выходит из ближайшего цикла или switch — break;
803   Ветка ImplicitObjectType::Transformed
804     Выходит из ближайшего цикла или switch — break;
805   Ветка ImplicitObjectType::Union
806     Выходит из ближайшего цикла или switch — break;
807   Ветка ImplicitObjectType::LevelSet
809     Объявляет — const TImplicitObjectScaled<FLevelSet, bInstanced>* Scaled = Implicit->template GetObject<TImplicitObjectScaled<FLevelSet, bInstanced>>();
812     Вызывает DrawShapesImpl(Particle, ShapeTransform, Scaled->GetUnscaledObject(), Shape, Scaled->GetMarginf(), Color, Duration, Settings)
813     Выходит из ближайшего цикла или switch — break;
815   Ветка ImplicitObjectType::Unknown
816     Выходит из ближайшего цикла или switch — break;
817   Ветка ImplicitObjectType::Convex
819     Объявляет — const TImplicitObjectScaled<FConvex, bInstanced>* Scaled = Implicit->template GetObject<TImplicitObjectScaled<FConvex, bInstanced>>();
820     Вызывает ScaleTM.SetScale3D(Scaled->GetScale())
821     Вызывает DrawShapesImpl(Particle, ScaleTM * ShapeTransform, Scaled->GetUnscaledObject(), Shape, Scaled->GetMarginf(), Color, Duration, Settings)
822     Выходит из ближайшего цикла или switch — break;
824   Ветка ImplicitObjectType::TaperedCylinder
825     Выходит из ближайшего цикла или switch — break;
826   Ветка ImplicitObjectType::Cylinder
827     Выходит из ближайшего цикла или switch — break;
828   Ветка ImplicitObjectType::TriangleMesh
830     Объявляет — const TImplicitObjectScaled<FTriangleMeshImplicitObject, bInstanced>* Scaled = Implicit->template GetObject<TImplicitObjectScaled<FTriangleMeshImplicitObject, bInstanced>>();
831     Вызывает ScaleTM.SetScale3D(Scaled->GetScale())
832     Вызывает DrawShapesImpl(Particle, ScaleTM * ShapeTransform, Scaled->GetUnscaledObject(), Shape, 0.0f, Color, Duration, Settings)
833     Выходит из ближайшего цикла или switch — break;
835   Ветка ImplicitObjectType::HeightField
837     Объявляет — const TImplicitObjectScaled<FHeightField, bInstanced>* Scaled = Implicit->template GetObject<TImplicitObjectScaled<FHeightField, bInstanced>>();
838     Вызывает ScaleTM.SetScale3D(Scaled->GetScale())
839     Вызывает DrawShapesImpl(Particle, ScaleTM * ShapeTransform, Scaled->GetUnscaledObject(), Shape, 0.0f, Color, Duration, Settings)
840     Выходит из ближайшего цикла или switch — break;
842   Ветка default
843     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1394717"></a>

## Chaos::DebugDraw::DrawShapesInstancedImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 847 · function

```
void Chaos::DebugDraw::DrawShapesInstancedImpl(const FGeometryParticleHandle * Particle,const FRigidTransform3 & ShapeTransform,const FImplicitObject * Implicit,const FPerShapeData * Shape,const FReal Margin,const FColor & Color,const FRealSingle Duration,const FChaosDebugDrawSettings & Settings)
```

AST · строки 847–897

```
849 Объявляет — const EImplicitObjectType PackedType = Implicit->GetType();
850 Объявляет — const EImplicitObjectType InnerType = GetInnerType(PackedType);
851 Вызывает CHAOS_CHECK(IsScaled(PackedType) == false)
852 Вызывает CHAOS_CHECK(IsInstanced(PackedType))
854 Выбор ветви — switch (InnerType)
856   Ветка ImplicitObjectType::Sphere
857     Выходит из ближайшего цикла или switch — break;
858   Ветка ImplicitObjectType::Box
859     Выходит из ближайшего цикла или switch — break;
860   Ветка ImplicitObjectType::Plane
861     Выходит из ближайшего цикла или switch — break;
862   Ветка ImplicitObjectType::Capsule
863     Выходит из ближайшего цикла или switch — break;
864   Ветка ImplicitObjectType::Transformed
865     Выходит из ближайшего цикла или switch — break;
866   Ветка ImplicitObjectType::Union
867     Выходит из ближайшего цикла или switch — break;
868   Ветка ImplicitObjectType::LevelSet
869     Выходит из ближайшего цикла или switch — break;
870   Ветка ImplicitObjectType::Unknown
871     Выходит из ближайшего цикла или switch — break;
872   Ветка ImplicitObjectType::Convex
874     Объявляет — const TImplicitObjectInstanced<FConvex>* Instanced = Implicit->template GetObject<TImplicitObjectInstanced<FConvex>>();
875     Вызывает DrawShapesImpl(Particle, ShapeTransform, Instanced->GetInstancedObject(), Shape, Instanced->GetMarginf(), Color, Duration, Settings)
876     Выходит из ближайшего цикла или switch — break;
878   Ветка ImplicitObjectType::TaperedCylinder
879     Выходит из ближайшего цикла или switch — break;
880   Ветка ImplicitObjectType::Cylinder
881     Выходит из ближайшего цикла или switch — break;
882   Ветка ImplicitObjectType::TriangleMesh
884     Объявляет — const TImplicitObjectInstanced<FTriangleMeshImplicitObject>* Scaled = Implicit->template GetObject<TImplicitObjectInstanced<FTriangleMeshImplicitObject>>();
885     Вызывает DrawShapesImpl(Particle, ShapeTransform, Scaled->GetInstancedObject(), Shape, 0.0f, Color, Duration, Settings)
886     Выходит из ближайшего цикла или switch — break;
888   Ветка ImplicitObjectType::HeightField
890     Объявляет — const TImplicitObjectInstanced<FHeightField>* Scaled = Implicit->template GetObject<TImplicitObjectInstanced<FHeightField>>();
891     Вызывает DrawShapesImpl(Particle, ShapeTransform, Scaled->GetInstancedObject(), Shape, 0.0f, Color, Duration, Settings)
892     Выходит из ближайшего цикла или switch — break;
894   Ветка default
895     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1394718"></a>

## Chaos::DebugDraw::DrawShapesImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 899 · function

```
void Chaos::DebugDraw::DrawShapesImpl(const FGeometryParticleHandle * Particle,const FRigidTransform3 & ShapeTransform,const FImplicitObject * Implicit,const FPerShapeData * Shape,const FReal Margin,const FColor & Color,const FRealSingle Duration,const FChaosDebugDrawSettings & Settings)
```

AST · строки 899–1168

```
901 Если (Implicit == nullptr)
903   Завершает вызов без значения
906 Объявляет — const EImplicitObjectType PackedType = Implicit->GetType();
907 Объявляет — const EImplicitObjectType InnerType = GetInnerType(Implicit->GetType());
910 Если (Implicit->HasBoundingBox() && !IsInRegionOfInterest(Implicit->BoundingBox().TransformedAABB(ShapeTransform)))
912   Завершает вызов без значения
916 Если (IsScaled(PackedType))
918   Если (IsInstanced(PackedType))
920     Вызывает DrawShapesScaledImpl<true>(Particle, ShapeTransform, Implicit, Shape, Margin, Color, Duration, Settings)
922   Иначе
924     Вызывает DrawShapesScaledImpl<false>(Particle, ShapeTransform, Implicit, Shape, Margin, Color, Duration, Settings)
926   Завершает вызов без значения
928 Иначе
928   Если (IsInstanced(PackedType))
930     Вызывает DrawShapesInstancedImpl(Particle, ShapeTransform, Implicit, Shape, Margin, Color, Duration, Settings)
931     Завершает вызов без значения
933   Иначе
933     Если (InnerType == ImplicitObjectType::Transformed)
935       Объявляет — const TImplicitObjectTransformed<FReal, 3>* Transformed = Implicit->template GetObject<TImplicitObjectTransformed<FReal, 3>>();
936       Объявляет — FRigidTransform3 TransformedTransform = FRigidTransform3(ShapeTransform.TransformPosition(Transformed->GetTransform().GetLocation()), ShapeTransform.GetRotation() * Transformed->GetTransform().GetRotation());
937       Вызывает DrawShapesImpl(Particle, TransformedTransform, Transformed->GetTransformedObject(), Shape, Margin, Color, Duration, Settings)
938       Завершает вызов без значения
940     Иначе
940       Если ((InnerType == ImplicitObjectType::Union) || (InnerType == ImplicitObjectType::UnionClustered))
942         Если (InnerType == ImplicitObjectType::Union)
944           Объявляет — const FImplicitObjectUnion* Union = Implicit->template GetObject<FImplicitObjectUnion>();
945           Цикл — for (int32 UnionIdx = 0; UnionIdx < Union->GetObjects().Num(); ++UnionIdx)
947             Вызывает DrawShapesImpl(Particle, ShapeTransform, Union->GetObjects()[UnionIdx].GetReference(), Shape, Margin, Color, Duration, Settings)
950         Иначе
954           Объявляет — const FImplicitObjectUnionClustered* Union = Implicit->template GetObject<FImplicitObjectUnionClustered>();
955           Перебор — for (auto& UnionImplicit : Union->GetObjects())
957             Объявляет — const TPBDRigidParticleHandle<FReal, 3>* OriginalParticle = Union->FindParticleForImplicitObject(UnionImplicit.GetReference());
958             Если (ensure(OriginalParticle))
960               Вызывает DrawShapesImpl(Particle, ShapeTransform, UnionImplicit.GetReference(), Shape, Margin, Color, Duration, Settings)
964         Завершает вызов без значения
968 Объявляет — bool bShowMeshes = Settings.bShowComplexCollision;
969 Объявляет — bool bShowNonMeshes = Settings.bShowSimpleCollision;
971 Если (Shape != nullptr)
973   Записывает в bShowMeshes значение (Settings.bShowComplexCollision && (Shape->GetCollisionTraceType() != EChaosCollisionTraceFlag::Chaos_CTF_UseSimpleAsComplex)) || (Settings.bShowSimpleCollision && (Shape->GetCollisionTraceType() == EChaosCollisionTraceFlag::Chaos_CTF_UseComplexAsSimple))
975   Записывает в bShowNonMeshes значение (Settings.bShowSimpleCollision && (Shape->GetCollisionTraceType() != EChaosCollisionTraceFlag::Chaos_CTF_UseComplexAsSimple)) || (Settings.bShowComplexCollision && (Shape->GetCollisionTraceType() == EChaosCollisionTraceFlag::Chaos_CTF_UseSimpleAsComplex))
980 Объявляет — const bool bIsMesh = (InnerType == ImplicitObjectType::TriangleMesh);
981 Если (bIsMesh && !bShowMeshes)
983   Завершает вызов без значения
985 Иначе
985   Если (!bIsMesh && !bShowNonMeshes)
987     Завершает вызов без значения
990 Объявляет — FColor ShapeColor = Color;
991 Если (Particle != nullptr)
993   Если (bChaosDebugDebugDrawColorShapesByShapeType)
995     Записывает в ShapeColor значение Settings.ShapesColorsPerShapeType.GetColorFromShapeType(InnerType)
997   Если (bChaosDebugDebugDrawColorShapesByIsland)
999     Объявляет — const int32 IslandId = (Particle->GetConstraintGraphNode() != nullptr) ? Particle->GetConstraintGraphNode()->GetIslandId() : INDEX_NONE;
1000     Записывает в ShapeColor значение GetIslandColor(IslandId, true)
1002   Если (bChaosDebugDebugDrawColorShapesByInternalCluster)
1004     Записывает в ShapeColor значение FColor::Black
1005     Если (const FPBDRigidClusteredParticleHandle* ClusteredParticle = Particle->CastToClustered())
1007       Если (bChaosDebugDebugDrawColorShapesByClusterUnion)
1009         Если (ClusteredParticle->PhysicsProxy()->GetType() == EPhysicsProxyType::ClusterUnionProxy)
1011           Записывает в ShapeColor значение GetIndexColor(FMath::Abs(ClusteredParticle->ClusterGroupIndex()))
1014       Иначе
1016         Если (ClusteredParticle->InternalCluster())
1018           Записывает в ShapeColor значение FColor::Purple
1023   Если (bChaosDebugDebugDrawColorShapesByConvexType)
1025     Если (InnerType == ImplicitObjectType::Convex)
1027       Записывает в ShapeColor значение FColor::Orange
1028       Если (const FPBDRigidClusteredParticleHandle* ClusteredParticle = Particle->CastToClustered())
1030         Если (ClusteredParticle->ConvexOptimizer() && ClusteredParticle->ConvexOptimizer()->IsValid())
1032           Записывает в ShapeColor значение FColor::Green
1036     Иначе
1038       Записывает в ShapeColor значение FColor::Yellow
1042 Если (Shape && !bChaosDebugDebugDrawShowQueryOnlyShapes)
1044   Если (!Shape->GetSimEnabled() && !Shape->GetIsProbe())
1046     Завершает вызов без значения
1049 Если (Shape && !bChaosDebugDebugDrawShowSimOnlyShapes)
1051   Если (!Shape->GetQueryEnabled() && !Shape->GetIsProbe())
1053     Завершает вызов без значения
1056 Если (Shape && !bChaosDebugDebugDrawShowProbeOnlyShapes)
1058   Если (!Shape->GetSimEnabled() && !Shape->GetQueryEnabled())
1060     Завершает вызов без значения
1065 Выбор ветви — switch (InnerType)
1067   Ветка ImplicitObjectType::Sphere
1069     Объявляет — const FSphere* Sphere = Implicit->template GetObject<FSphere>();
1070     Объявляет — const FVec3 P = ShapeTransform.TransformPosition(FVec3(Sphere->GetCenterf()));
1071     Объявляет — const FVec3 Scale = ShapeTransform.GetScale3D();
1072     Вызывает DrawDebugSphere(P, Sphere->GetRadiusf() * Scale.Z, 8, ShapeColor, false, Duration, uint8(Settings.DrawPriority), Settings.ShapeThicknesScale * Settings.LineThickness)
1073     Выходит из ближайшего цикла или switch — break;
1075   Ветка ImplicitObjectType::Box
1077     Объявляет — const TBox<FReal, 3>* Box = Implicit->template GetObject<TBox<FReal, 3>>();
1078     Объявляет — const FVec3 P = ShapeTransform.TransformPosition(Box->GetCenter());
1079     Объявляет — const FVec3 Scale = ShapeTransform.GetScale3D();
1080     Вызывает DrawDebugBox(P, (FReal)0.5 * Box->Extents() * Scale, ShapeTransform.GetRotation(), ShapeColor, false, Duration, uint8(Settings.DrawPriority), Settings.ShapeThicknesScale * Settings.LineThickness)
1081     Выходит из ближайшего цикла или switch — break;
1083   Ветка ImplicitObjectType::Plane
1084     Выходит из ближайшего цикла или switch — break;
1085   Ветка ImplicitObjectType::Capsule
1087     Объявляет — const FCapsule* Capsule = Implicit->template GetObject<FCapsule>();
1088     Объявляет — const FVec3 P = ShapeTransform.TransformPosition(FVec3(Capsule->GetCenterf()));
1089     Объявляет — const FRotation3 Q = ShapeTransform.GetRotation() * FRotationMatrix::MakeFromZ(Capsule->GetAxis());
1090     Объявляет — const FVec3 Scale = ShapeTransform.GetScale3D();
1091     Вызывает DrawDebugCapsule(P, ((FReal)0.5 * Capsule->GetHeightf() + Capsule->GetRadiusf()) * Scale.Z, Capsule->GetRadiusf() * Scale.X, Q, ShapeColor, false, Duration, uint8(Settings.DrawPriority), Settings.ShapeThicknesScale * Settings.LineThickness)
1092     Выходит из ближайшего цикла или switch — break;
1094   Ветка ImplicitObjectType::LevelSet
1096     Объявляет — const FLevelSet* LevelSet = Implicit->template GetObject<FLevelSet>();
1097     Вызывает DrawShapesLevelSetImpl(Particle, ShapeTransform, LevelSet, ShapeColor, Duration, Settings)
1098     Выходит из ближайшего цикла или switch — break;
1100   Ветка ImplicitObjectType::Convex
1102     Объявляет — const FConvex* Convex = Implicit->template GetObject<FConvex>();
1104     Объявляет — const FReal NetMargin = bChaosDebugDebugDrawCoreShapes ? Margin + Convex->GetMargin() : 0.0f;
1105     Вызывает DrawShapesConvexImpl(Particle, ShapeTransform, Convex, NetMargin, ShapeColor, Duration, Settings)
1109     Если (bChaosDebugDebugDrawExactCoreShapes)
1111       Объявляет — TArray<FConvex::FVec3Type> ScaledVerts(Convex->GetVertices());
1112       Объявляет — FConvex::FVec3Type Scale(ShapeTransform.GetScale3D());
1113       Перебор — for (FConvex::FVec3Type& Vert : ScaledVerts)
1115         Обновляет Vert операцией *= с Scale
1117       Объявляет — FConvex ShrunkScaledConvex(ScaledVerts, FReal(0));
1118       Вызывает ShrunkScaledConvex.MovePlanesAndRebuild(FConvex::FRealType(-Margin))
1120       Объявляет — const FRigidTransform3 ShrunkScaledTransform = FRigidTransform3(ShapeTransform.GetTranslation(), ShapeTransform.GetRotation());
1121       Вызывает DrawShapesConvexImpl(Particle, ShrunkScaledTransform, &ShrunkScaledConvex, 0.0f, FColor::Red, Duration, Settings)
1123     Выходит из ближайшего цикла или switch — break;
1125   Ветка ImplicitObjectType::TaperedCylinder
1126     Выходит из ближайшего цикла или switch — break;
1127   Ветка ImplicitObjectType::Cylinder
1128     Выходит из ближайшего цикла или switch — break;
1129   Ветка ImplicitObjectType::TriangleMesh
1131     Объявляет — const FTriangleMeshImplicitObject* TriangleMesh = Implicit->template GetObject<FTriangleMeshImplicitObject>();
1132     Вызывает DrawShapesTriangleMeshImpl(Particle, ShapeTransform, TriangleMesh, ShapeColor, Duration, Settings)
1133     Выходит из ближайшего цикла или switch — break;
1135   Ветка ImplicitObjectType::HeightField
1137     Объявляет — const FHeightField* HeightField = Implicit->template GetObject<FHeightField>();
1138     Вызывает DrawShapesHeightFieldImpl(Particle, ShapeTransform, HeightField, ShapeColor, Duration, Settings)
1139     Выходит из ближайшего цикла или switch — break;
1141   Ветка default
1142     Выходит из ближайшего цикла или switch — break;
1145 Если (bChaosDebugDebugDrawCollisionParticles && (Particle != nullptr))
1147   Если (const TPBDRigidParticleHandle<FReal, 3>* Rigid = Particle->CastToRigidParticle())
1149     Объявляет — const TUniquePtr<FBVHParticles>& Particles = Rigid->CollisionParticles();
1150     Если (Particles != nullptr)
1152       Цикл — for (int32 ParticleIndex = 0; ParticleIndex < (int32)Particles->Size(); ++ParticleIndex)
1154         Объявляет — FVec3 P = ShapeTransform.TransformPosition(Particles->GetX(ParticleIndex));
1155         Вызывает DrawDebugPoint(P, ShapeColor, false, Duration, uint8(Settings.DrawPriority), Settings.PointSize)
1161 Если (bChaosDebugDebugDrawShapeBounds)
1163   Объявляет — const FColor ShapeBoundsColor = FColor::Orange;
1164   Объявляет — const FAABB3& ShapeBounds = Implicit->BoundingBox();
1165   Объявляет — const FVec3 ShapeBoundsPos = ShapeTransform.TransformPosition(ShapeBounds.Center());
1166   Вызывает DrawDebugBox(ShapeBoundsPos, 0.5f * ShapeBounds.Extents(), ShapeTransform.GetRotation(), ShapeBoundsColor, false, Duration, uint8(Settings.DrawPriority), Settings.LineThickness)
```

<a id="sym-1394719"></a>

## Chaos::DebugDraw::DrawConvexOptimizerShapes

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 1170 · function

```
bool Chaos::DebugDraw::DrawConvexOptimizerShapes(const FVec3 & P,const FRotation3 & Q,const FGeometryParticleHandle * Particle,const FColor & InColor,const FChaosDebugDrawSettings & Settings)
```

AST · строки 1170–1198

```
1172 Если (!bChaosDebugDebugDrawShowOptimizedConvexes)
1174   Возвращает false
1177 Если (auto ClusteredParticle = Particle->CastToClustered())
1179   Объявляет — const TPimplPtr<Private::FConvexOptimizer>& ConvexOptimizer = ClusteredParticle->ConvexOptimizer();
1180   Если (ConvexOptimizer && ConvexOptimizer->IsValid())
1182     Вызывает ConvexOptimizer->VisitCollisionObjects([&Particle, &P, &Q, &ConvexOptimizer, &InColor, &Settings]( const FImplicitObject* ImplicitObject, const FRigidTransform3& RelativeTransform, const int32 RootObjectIndex, const int32 ObjectIndex, const int32 LeafObjectIndex)-> void { if(RootObjectIndex == INDEX_NONE && !ConvexOptimizer->GetShapeInstances().IsEmpty()) { DrawShapesImpl(Particle, RelativeTransform * FRigidTransform3(P, Q), ImplicitObject, ConvexOptimizer->GetShapeInstances()[0].Get(), 0.0f, InColor, 0.0f, Settings); } else if(Particle->ShapeInstances().IsValidIndex(RootObjectIndex)) { DrawShapesImpl(Particle, RelativeTransform * FRigidTransform3(P, Q), ImplicitObject, Particle->ShapeInstances()[RootObjectIndex].Get(), 0.0f, InColor, 0.0f, Settings); } })
1194     Возвращает true
1197 Возвращает false
```

<a id="sym-1394720"></a>

## Chaos::DebugDraw::DrawConvexOptimizerShapes::__anone048098d0302

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 1184 · function

```
void Chaos::DebugDraw::DrawConvexOptimizerShapes::__anone048098d0302( const FImplicitObject* ImplicitObject, const FRigidTransform3& RelativeTransform, const int32 RootObjectIndex, const int32 ObjectIndex, const int32 LeafObjectIndex)
```

Лямбда AST · строки 1184–1193

```
1182 Захват лямбды — [&Particle, &P, &Q, &ConvexOptimizer, &InColor, &Settings]
1185 Если (RootObjectIndex == INDEX_NONE && !ConvexOptimizer->GetShapeInstances().IsEmpty())
1187   Вызывает DrawShapesImpl(Particle, RelativeTransform * FRigidTransform3(P, Q), ImplicitObject, ConvexOptimizer->GetShapeInstances()[0].Get(), 0.0f, InColor, 0.0f, Settings)
1189 Иначе
1189   Если (Particle->ShapeInstances().IsValidIndex(RootObjectIndex))
1191     Вызывает DrawShapesImpl(Particle, RelativeTransform * FRigidTransform3(P, Q), ImplicitObject, Particle->ShapeInstances()[RootObjectIndex].Get(), 0.0f, InColor, 0.0f, Settings)
```

<a id="sym-1394721"></a>

## Chaos::DebugDraw::DrawParticleShapesImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 1200 · function

```
void Chaos::DebugDraw::DrawParticleShapesImpl(const FRigidTransform3 & SpaceTransform,const FGeometryParticleHandle * Particle,const FRigidTransform3 & ParticleTransform,const FColor & InColor,const FChaosDebugDrawSettings & Settings)
```

AST · строки 1200–1211

```
1202 Объявляет — const FRigidTransform3 ParticleSpaceTransform = ParticleTransform * SpaceTransform;
1204 Если (!DrawConvexOptimizerShapes(ParticleTransform.GetTranslation(), ParticleTransform.GetRotation(), Particle, InColor, Settings))
1206   Перебор — for (const FShapeInstancePtr& ShapeInstance : Particle->ShapeInstances())
1208     Вызывает DrawShapesImpl(Particle, ParticleSpaceTransform, ShapeInstance->GetGeometry(), ShapeInstance.Get(), 0.0f, InColor, 0.0f, Settings)
```

<a id="sym-1394722"></a>

## Chaos::DebugDraw::DrawBVHImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 1213 · function

```
void Chaos::DebugDraw::DrawBVHImpl(const FGeometryParticleHandle * Particle,const FRigidTransform3 & ShapeTransform,const Private::FImplicitBVH * BVH,const FColor & UnusedColor,const FRealSingle Duration,const FChaosDebugDrawSettings & Settings)
```

AST · строки 1213–1253

```
1215 Если (ShouldIgnoreParticle(Particle))
1217   Завершает вызов без значения
1220 Объявляет — const FReal BoundsDrawShrink = 1.0f;
1221 Объявляет — int32 LeafIndex = 0;
1223 Объявляет — const auto& NodeVisitor = [Particle, &ShapeTransform, BVH, &LeafIndex, BoundsDrawShrink, &Duration, &Settings](const FAABB3f& NodeBounds, const int32 NodeDepth, const int32 NodeIndex) -> bool { // Draw the node if it is at the level we are asked to draw, or it is a leaf and we want to draw leaves. if ((NodeDepth == ChaosDebugDebugDrawBVHLevel) || (BVH->NodeIsLeaf(NodeIndex) && ((ChaosDebugDebugDrawBVHLevel == INDEX_NONE) || (ChaosDebugDebugDrawBVHLevel > NodeDepth)))) { const FColor Color = GetIndexColor(LeafIndex++); if (bChaosDebugDebugDrawBVHBounds) { const FVec3 NodeBoundsPos = ShapeTransform.TransformPosition(FVec3(NodeBounds.Center())); const FVec3 NodeBoundsExtents = 0.5f * FVec3(NodeBounds.Extents()) - FVec3(BoundsDrawShrink); DrawDebugBox(NodeBoundsPos, NodeBoundsExtents, ShapeTransform.GetRotation(), Color, false, Duration, uint8(Settings.DrawPriority), Settings.LineThickness); } if (bChaosDebugDebugDrawBVHShapes) { BVH->VisitNodeObjects(NodeIndex, [Particle, &ShapeTransform, &Color, Duration, &Settings](const FImplicitObject * Implicit, const FRigidTransform3f& RelativeTransformf, const FAABB3f& RelativeBoundsf, const int32 RootObjectIndex, const int32 LeafObjectIndex) -> void { const int32 ShapeIndex = (RootObjectIndex != INDEX_NONE) ? RootObjectIndex : 0; const FShapeInstance* Shape = Particle->ShapeInstances()[ShapeIndex].Get(); DrawShapesImpl(Particle, FRigidTransform3(RelativeTransformf) * ShapeTransform, Implicit, Shape, 0, Color, Duration, Settings); }); } } return true; };
1252 Вызывает BVH->VisitNodes(NodeVisitor)
```

<a id="sym-1394723"></a>

## Chaos::DebugDraw::DrawBVHImpl::__anone048098d0402

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 1225 · function

```
bool Chaos::DebugDraw::DrawBVHImpl::__anone048098d0402(const FAABB3f& NodeBounds, const int32 NodeDepth, const int32 NodeIndex)
```

Лямбда AST · строки 1225–1250

```
1224 Захват лямбды — [Particle, &ShapeTransform, BVH, &LeafIndex, BoundsDrawShrink, &Duration, &Settings]
1227 Если ((NodeDepth == ChaosDebugDebugDrawBVHLevel) || (BVH->NodeIsLeaf(NodeIndex) && ((ChaosDebugDebugDrawBVHLevel == INDEX_NONE) || (ChaosDebugDebugDrawBVHLevel > NodeDepth))))
1229   Объявляет — const FColor Color = GetIndexColor(LeafIndex++);
1231   Если (bChaosDebugDebugDrawBVHBounds)
1233     Объявляет — const FVec3 NodeBoundsPos = ShapeTransform.TransformPosition(FVec3(NodeBounds.Center()));
1234     Объявляет — const FVec3 NodeBoundsExtents = 0.5f * FVec3(NodeBounds.Extents()) - FVec3(BoundsDrawShrink);
1235     Вызывает DrawDebugBox(NodeBoundsPos, NodeBoundsExtents, ShapeTransform.GetRotation(), Color, false, Duration, uint8(Settings.DrawPriority), Settings.LineThickness)
1238   Если (bChaosDebugDebugDrawBVHShapes)
1240     Вызывает BVH->VisitNodeObjects(NodeIndex, [Particle, &ShapeTransform, &Color, Duration, &Settings](const FImplicitObject * Implicit, const FRigidTransform3f& RelativeTransformf, const FAABB3f& RelativeBoundsf, const int32 RootObjectIndex, const int32 LeafObjectIndex) -> void { const int32 ShapeIndex = (RootObjectIndex != INDEX_NONE) ? RootObjectIndex : 0; const FShapeInstance* Shape = Particle->ShapeInstances()[ShapeIndex].Get(); DrawShapesImpl(Particle, FRigidTransform3(RelativeTransformf) * ShapeTransform, Implicit, Shape, 0, Color, Duration, Settings); })
1249 Возвращает true
```

<a id="sym-1394724"></a>

## Chaos::DebugDraw::DrawBVHImpl::__anone048098d0402::__anone048098d0502

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 1242 · function

```
void Chaos::DebugDraw::DrawBVHImpl::__anone048098d0402::__anone048098d0502(const FImplicitObject * Implicit, const FRigidTransform3f& RelativeTransformf, const FAABB3f& RelativeBoundsf, const int32 RootObjectIndex, const int32 LeafObjectIndex)
```

Лямбда AST · строки 1242–1246

```
1241 Захват лямбды — [Particle, &ShapeTransform, &Color, Duration, &Settings]
1243 Объявляет — const int32 ShapeIndex = (RootObjectIndex != INDEX_NONE) ? RootObjectIndex : 0;
1244 Объявляет — const FShapeInstance* Shape = Particle->ShapeInstances()[ShapeIndex].Get();
1245 Вызывает DrawShapesImpl(Particle, FRigidTransform3(RelativeTransformf) * ShapeTransform, Implicit, Shape, 0, Color, Duration, Settings)
```

<a id="sym-1394725"></a>

## Chaos::DebugDraw::DrawParticleBVHImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 1255 · function

```
void Chaos::DebugDraw::DrawParticleBVHImpl(const FRigidTransform3 & SpaceTransform,const FGeometryParticleHandle * Particle,const FColor & InColor,const FChaosDebugDrawSettings & Settings)
```

AST · строки 1255–1267

```
1257 Если (const FImplicitObjectUnion* Union = Particle->GetGeometry()->template AsA<FImplicitObjectUnion>())
1259   Если (Union->GetBVH() != nullptr)
1261     Объявляет — FVec3 P = SpaceTransform.TransformPosition(Particle->GetX());
1262     Объявляет — FRotation3 Q = SpaceTransform.GetRotation() * (Particle->GetR());
1264     Вызывает DrawBVHImpl(Particle->Handle(), FRigidTransform3(P, Q), Union->GetBVH(), InColor, 0.0f, Settings)
```

<a id="sym-1394726"></a>

## Chaos::DebugDraw::GetFirstConcreteShapeType

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 1269 · function

```
EImplicitObjectType Chaos::DebugDraw::GetFirstConcreteShapeType(const FImplicitObject * Shape)
```

AST · строки 1269–1296

```
1271 Объявляет — EImplicitObjectType InnerType = GetInnerType(Shape->GetType());
1272 Если (InnerType == ImplicitObjectType::Union)
1274   Объявляет — const FImplicitObjectUnion* Union = Shape->template GetObject<FImplicitObjectUnion>();
1275   Если (const TArray<Chaos::FImplicitObjectPtr>& UnionObjects = Union->GetObjects(); UnionObjects.Num() > 0)
1278     Возвращает GetFirstConcreteShapeType(UnionObjects[0].GetReference())
1281 Иначе
1281   Если (InnerType == ImplicitObjectType::Transformed)
1283     Объявляет — const TImplicitObjectTransformed<FReal, 3>* Transformed = Shape->template GetObject<TImplicitObjectTransformed<FReal, 3>>();
1284     Возвращает GetFirstConcreteShapeType(Transformed->GetTransformedObject())
1286   Иначе
1286     Если (InnerType == ImplicitObjectType::UnionClustered)
1288       Объявляет — const FImplicitObjectUnionClustered* Union = Shape->template GetObject<FImplicitObjectUnionClustered>();
1289       Если (const TArray<Chaos::FImplicitObjectPtr>& UnionObjects = Union->GetObjects(); UnionObjects.Num() > 0)
1292         Возвращает GetFirstConcreteShapeType(UnionObjects[0].GetReference())
1295 Возвращает InnerType
```

<a id="sym-1394727"></a>

## Chaos::DebugDraw::DrawParticleBoundsImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 1298 · function

```
void Chaos::DebugDraw::DrawParticleBoundsImpl(const FRigidTransform3 & SpaceTransform,const FGeometryParticleHandle * InParticle,const FReal Dt,const FChaosDebugDrawSettings & Settings)
```

AST · строки 1298–1336

```
1300 Если (ShouldIgnoreParticle(InParticle))
1302   Завершает вызов без значения
1305 Объявляет — FConstGenericParticleHandle Particle = InParticle;
1307 Объявляет — const FAABB3 Box = InParticle->WorldSpaceInflatedBounds();
1309 Объявляет — const FVec3 P = SpaceTransform.TransformPosition(Box.GetCenter());
1310 Объявляет — const FRotation3 Q = SpaceTransform.GetRotation();
1311 Объявляет — FColor Color = Settings.BoundsColorsPerState.GetColorFromState(InParticle->ObjectState(), ParticleIsOneWayInteraction(InParticle));
1312 Если (bChaosDebugDebugDrawColorBoundsByShapeType)
1314   Если (const FImplicitObject* Shape = Particle->GetGeometry())
1316     Записывает в Color значение Settings.BoundsColorsPerShapeType.GetColorFromShapeType(GetFirstConcreteShapeType(Shape))
1320 Вызывает DrawDebugBox(P, 0.5f * Box.Extents(), Q, Color, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness)
1322 Перебор — for (const auto& Shape : InParticle->ShapesArray())
1324   Объявляет — const EImplicitObjectType ShapeType = GetFirstConcreteShapeType(Shape->GetGeometry());
1325   Объявляет — const bool bIsComplex = (ShapeType == ImplicitObjectType::TriangleMesh) || (ShapeType == ImplicitObjectType::HeightField);
1326   Если (!bIsComplex)
1328     Объявляет — const FAABB3 ShapeBox = Shape->GetWorldSpaceShapeBounds();
1329     Объявляет — const FVec3 ShapeP = SpaceTransform.TransformPosition(ShapeBox.GetCenter());
1330     Объявляет — const FRotation3 ShapeQ = SpaceTransform.GetRotation();
1331     Объявляет — const FColor ShapeColor = (bChaosDebugDebugDrawColorBoundsByShapeType) ? Settings.BoundsColorsPerShapeType.GetColorFromShapeType(ShapeType) : Color;
1333     Вызывает DrawDebugBox(ShapeP, 0.5f * ShapeBox.Extents(), ShapeQ, ShapeColor, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness)
```

<a id="sym-1394728"></a>

## Chaos::DebugDraw::DrawParticleTransformImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 1338 · function

```
void Chaos::DebugDraw::DrawParticleTransformImpl(const FRigidTransform3 & SpaceTransform,const FGeometryParticleHandle * InParticle,int32 Index,FRealSingle ColorScale,const FChaosDebugDrawSettings & Settings)
```

AST · строки 1338–1421

```
1340 Если (ShouldIgnoreParticle(InParticle))
1342   Завершает вызов без значения
1345 Объявляет — const TPBDRigidParticleHandle<FReal, 3>* Rigid = InParticle->CastToRigidParticle();
1346 Если (Rigid && Rigid->Disabled())
1348   Завершает вызов без значения
1351 Объявляет — FColor Red = (ColorScale * FColor::Red).ToFColor(false);
1352 Объявляет — FColor Green = (ColorScale * FColor::Green).ToFColor(false);
1353 Объявляет — FColor Blue = (ColorScale * FColor::Blue).ToFColor(false);
1355 Объявляет — FConstGenericParticleHandle Particle(InParticle);
1357 Объявляет — FRigidTransform3 SpaceCOM;
1358 Если (Rigid != nullptr)
1360   Записывает в SpaceCOM значение Rigid->GetTransformPQCom() * SpaceTransform
1362 Иначе
1364   Записывает в SpaceCOM значение InParticle->GetTransformXR() * SpaceTransform
1366 Объявляет — FVec3 PCOM = SpaceCOM.GetLocation();
1367 Объявляет — FRotation3 QCOM = SpaceCOM.GetRotation();
1368 Объявляет — FMatrix33 QCOMm = QCOM.ToMatrix();
1369 Вызывает DrawDebugDirectionalArrow(PCOM, PCOM + Settings.DrawScale * Settings.BodyAxisLen * QCOMm.GetAxis(0), Settings.DrawScale * Settings.ArrowSize, Red, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness)
1370 Вызывает DrawDebugDirectionalArrow(PCOM, PCOM + Settings.DrawScale * Settings.BodyAxisLen * QCOMm.GetAxis(1), Settings.DrawScale * Settings.ArrowSize, Green, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness)
1371 Вызывает DrawDebugDirectionalArrow(PCOM, PCOM + Settings.DrawScale * Settings.BodyAxisLen * QCOMm.GetAxis(2), Settings.DrawScale * Settings.ArrowSize, Blue, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness)
1373 Объявляет — FColor Black = FColor::Black;
1374 Объявляет — FColor Grey = (ColorScale * FColor(64, 64, 64)).ToFColor(false);
1375 Объявляет — FVec3 PActor = SpaceTransform.TransformPosition(FParticleUtilities::GetActorWorldTransform(Particle).GetTranslation());
1376 Вызывает DrawDebugPoint(PActor, Black, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.DrawScale * Settings.PointSize)
1377 Вызывает DrawDebugLine(PCOM, PActor, Grey, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness)
1379 Если (Index >= 0)
1384 Если ((Settings.VelScale > 0.0f) && (Particle->V().Size() > UE_KINDA_SMALL_NUMBER))
1386   Вызывает DrawDebugLine(PCOM, PCOM + SpaceTransform.TransformVector(Particle->V()) * Settings.VelScale, Red, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness)
1389 Если ((Settings.AngVelScale > 0.0f) && (Particle->W().Size() > UE_KINDA_SMALL_NUMBER))
1391   Вызывает DrawDebugLine(PCOM, PCOM + SpaceTransform.TransformVector(Particle->W()) * Settings.AngVelScale, Green, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness)
1394 Если (Settings.InertiaScale > 0.0f)
1396   Если (Rigid)
1398     Если (Rigid->InvM() != 0)
1401       Если (!FVec3::IsNearlyEqual(Rigid->InvIConditioning(), TVec3<FRealSingle>(1), UE_SMALL_NUMBER))
1403         Объявляет — FVec3 EquivalentBoxSize, EquivalentBoxCenter;
1404         Если (Utilities::BoxFromInertia(Rigid->I(), Rigid->M(), EquivalentBoxCenter, EquivalentBoxSize))
1406           Объявляет — const FVec3 BoxCoM = SpaceTransform.TransformPositionNoScale(PCOM + QCOM * EquivalentBoxCenter);
1407           Вызывает DrawDebugBox(BoxCoM, 0.5f * Settings.InertiaScale * EquivalentBoxSize, QCOM, FColor::Black, false, 0.0f, 0, Settings.LineThickness)
1412       Объявляет — FVec3 EquivalentBoxConditionedSize, EquivalentBoxConditionedCenter;
1413       Если (Utilities::BoxFromInertia(Rigid->ConditionedI(), Rigid->M(), EquivalentBoxConditionedCenter, EquivalentBoxConditionedSize))
1415         Объявляет — const FVec3 BoxConditionedCoM = SpaceTransform.TransformPositionNoScale(PCOM + QCOM * EquivalentBoxConditionedCenter);
1416         Вызывает DrawDebugBox(BoxConditionedCoM, 0.5f * Settings.InertiaScale * EquivalentBoxConditionedSize, QCOM, FColor::Magenta, false, 0.0f, 0, Settings.LineThickness)
```

<a id="sym-1394729"></a>

## Chaos::DebugDraw::DrawCollisionImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 1423 · function

```
void Chaos::DebugDraw::DrawCollisionImpl(const FRigidTransform3 & SpaceTransform,const FPBDCollisionConstraint & Contact,FRealSingle ColorScale,const FRealSingle Duration,const FChaosDebugDrawSettings & Settings)
```

AST · строки 1423–1623

```
1425 Если (Contact.NumManifoldPoints() == 0)
1427   Завершает вызов без значения
1430 Если ((Settings.ContactWidth > 0) || (Settings.ContactLen > 0) || (Settings.ContactInfoWidth > 0) || (Settings.ImpulseScale > 0.0f))
1432   Объявляет — const FConstGenericParticleHandle Particle0 = Contact.GetParticle0();
1433   Объявляет — const FConstGenericParticleHandle Particle1 = Contact.GetParticle1();
1434   Объявляет — const FRigidTransform3 WorldActorTransform0 = FParticleUtilities::GetActorWorldTransform(Particle0);
1435   Объявляет — const FRigidTransform3 WorldActorTransform1 = FParticleUtilities::GetActorWorldTransform(Particle1);
1438   Если (Contact.GetParticle0()->HasBounds() && !IsInRegionOfInterest(Contact.GetParticle0()->WorldSpaceInflatedBounds().TransformedAABB(SpaceTransform)))
1440     Завершает вызов без значения
1442   Если (Contact.GetParticle1()->HasBounds() && !IsInRegionOfInterest(Contact.GetParticle1()->WorldSpaceInflatedBounds().TransformedAABB(SpaceTransform)))
1444     Завершает вызов без значения
1447   Цикл — for (int32 PointIndex = 0; PointIndex < Contact.NumManifoldPoints(); ++PointIndex)
1449     Объявляет — const FManifoldPoint& ManifoldPoint = Contact.GetManifoldPoint(PointIndex);
1450     Объявляет — const FManifoldPointResult& ManifoldPointResult = Contact.GetManifoldPointResult(PointIndex);
1452     Объявляет — const bool bIsProbe = Contact.GetIsProbe();
1453     Объявляет — const bool bIsActive = ManifoldPointResult.bIsValid && (!ManifoldPointResult.NetPushOut.IsNearlyZero() || !ManifoldPointResult.NetImpulse.IsNearlyZero() || (!Contact.GetUseManifold() && !Contact.AccumulatedImpulse.IsNearlyZero()));
1454     Объявляет — const bool bPruned = ManifoldPoint.Flags.bDisabled;
1455     Если ((bPruned || !bIsActive) && !bChaosDebugDebugDrawInactiveContacts)
1457       Переходит к следующей итерации — continue;
1460     Объявляет — const int32 ContactPlaneOwner = 1;
1461     Объявляет — const int32 ContactPointOwner = 1 - ContactPlaneOwner;
1462     Объявляет — const FRigidTransform3& PlaneTransform = (ContactPlaneOwner == 0) ? Contact.GetShapeRelativeTransform0() * WorldActorTransform0 : Contact.GetShapeRelativeTransform1() * WorldActorTransform1;
1463     Объявляет — const FRigidTransform3& PointTransform = (ContactPlaneOwner == 0) ? Contact.GetShapeRelativeTransform1() * WorldActorTransform1 : Contact.GetShapeRelativeTransform0() * WorldActorTransform0;
1464     Объявляет — const FConstGenericParticleHandle PlaneParticle = (ContactPlaneOwner == 0) ? Particle0 : Particle1;
1465     Объявляет — const FVec3 PlaneNormal = PlaneTransform.TransformVectorNoScale(FVec3(ManifoldPoint.ContactPoint.ShapeContactNormal));
1466     Объявляет — const FVec3 PointLocation = PointTransform.TransformPosition(FVec3(ManifoldPoint.ContactPoint.ShapeContactPoints[ContactPointOwner]));
1467     Объявляет — const FVec3 PlaneLocation = PlaneTransform.TransformPosition(FVec3(ManifoldPoint.ContactPoint.ShapeContactPoints[ContactPlaneOwner]));
1468     Объявляет — const FVec3 PointPlaneLocation = PointLocation - FVec3::DotProduct(PointLocation - PlaneLocation, PlaneNormal) * PlaneNormal;
1473     Объявляет — FColor DiscColor = FColor(250, 0, 0);
1474     Объявляет — FColor PhiDiscColor = FColor(128, 128, 0);
1475     Объявляет — FColor PlaneNormalColor = FColor(250, 0, 0);
1476     Объявляет — FColor EdgeNormalColor = FColor(250, 150, 0);
1477     Объявляет — FColor ImpulseColor = FColor(0, 0, 250);
1478     Объявляет — FColor PushOutColor = FColor(0, 250, 0);
1479     Объявляет — FColor PushOutImpusleColor = FColor(0, 250, 250);
1480     Объявляет — FReal ContactLenScale = FReal(1);
1481     Если (ManifoldPointResult.bInsideStaticFrictionCone)
1483       Записывает в DiscColor значение FColor(150, 200, 0)
1484       Записывает в PhiDiscColor значение FColor(150, 200, 0)
1486     Если (bIsProbe)
1488       Записывает в DiscColor значение FColor(50, 180, 180)
1489       Записывает в PhiDiscColor значение FColor(50, 180, 180)
1490       Записывает в PlaneNormalColor значение FColor(50, 180, 180)
1491       Записывает в EdgeNormalColor значение FColor(50, 220, 180)
1493     Иначе
1493       Если (!bIsActive)
1495         Записывает в DiscColor значение FColor(150, 150, 150)
1496         Записывает в PhiDiscColor значение FColor(150, 150, 150)
1497         Записывает в PlaneNormalColor значение FColor(150, 150, 150)
1498         Записывает в EdgeNormalColor значение FColor(150, 180, 150)
1499         Записывает в ContactLenScale значение 0.75
1501     Если (bPruned)
1503       Записывает в DiscColor значение FColor(50, 50, 50)
1504       Записывает в PhiDiscColor значение FColor(50, 50, 50)
1505       Записывает в PlaneNormalColor значение FColor(50, 50, 50)
1506       Записывает в EdgeNormalColor значение FColor(50, 80, 50)
1507       Записывает в ContactLenScale значение 0.5
1510     Объявляет — const FVec3 WorldPointLocation = SpaceTransform.TransformPosition(PointLocation);
1511     Объявляет — const FVec3 WorldPlaneLocation = SpaceTransform.TransformPosition(PlaneLocation);
1512     Объявляет — const FVec3 WorldPointPlaneLocation = SpaceTransform.TransformPosition(PointPlaneLocation);
1513     Объявляет — const FVec3 WorldPlaneNormal = SpaceTransform.TransformVectorNoScale(PlaneNormal);
1514     Объявляет — const FMatrix Axes = FRotationMatrix::MakeFromX(WorldPlaneNormal);
1517     Если ((Settings.PushOutScale > 0) && ManifoldPointResult.bIsValid && !ManifoldPointResult.NetPushOut.IsNearlyZero())
1519       Объявляет — FColor Color = PushOutImpusleColor;
1520       Вызывает DrawDebugLine(WorldPointPlaneLocation, WorldPointPlaneLocation + Settings.DrawScale * Settings.PushOutScale * SpaceTransform.TransformVectorNoScale(FVec3(ManifoldPointResult.NetPushOut)), Color, false, Duration, uint8(Settings.DrawPriority), Settings.LineThickness)
1522     Если ((Settings.ImpulseScale > 0) && ManifoldPointResult.bIsValid && !ManifoldPointResult.NetImpulse.IsNearlyZero())
1524       Объявляет — FColor Color = ImpulseColor;
1525       Вызывает DrawDebugLine(WorldPointPlaneLocation, WorldPointPlaneLocation + Settings.DrawScale * Settings.ImpulseScale * SpaceTransform.TransformVectorNoScale(FVec3(ManifoldPointResult.NetImpulse)), Color, false, Duration, uint8(Settings.DrawPriority), Settings.LineThickness)
1529     Если (Settings.ContactWidth > 0)
1531       Объявляет — FColor C0 = DiscColor;
1532       Вызывает DrawDebugCircle(WorldPlaneLocation, Settings.DrawScale * Settings.ContactWidth, 12, C0, false, Duration, uint8(Settings.DrawPriority), Settings.LineThickness, Axes, false)
1533       Вызывает DrawDebugCircle(WorldPointLocation, 0.5f * Settings.DrawScale * Settings.ContactWidth, 12, C0, false, Duration, uint8(Settings.DrawPriority), Settings.LineThickness, Axes, false)
1534       Если (ManifoldPoint.InitialPhi != 0)
1536         Объявляет — FColor C3 = FColor::Silver;
1537         Вызывает DrawDebugCircle(WorldPlaneLocation + ManifoldPoint.InitialPhi * WorldPlaneNormal, 0.25f * Settings.DrawScale * Settings.ContactWidth, 12, C3, false, Duration, uint8(Settings.DrawPriority), Settings.LineThickness, Axes, false)
1540     Если (Settings.ContactLen > 0)
1542       Объявляет — FColor NormalColor = ((ManifoldPoint.ContactPoint.ContactType != EContactPointType::EdgeEdge) ? PlaneNormalColor : EdgeNormalColor);
1543       Объявляет — FColor C1 = NormalColor;
1544       Вызывает DrawDebugLine(WorldPlaneLocation, WorldPlaneLocation + Settings.DrawScale * Settings.ContactLen * ContactLenScale * WorldPlaneNormal, C1, false, Duration, uint8(Settings.DrawPriority), Settings.LineThickness)
1548     Если (Settings.ContactInfoWidth > 0)
1550       Если (Contact.WasManifoldRestored())
1552         Объявляет — const FReal BoxScale = Settings.DrawScale * Settings.ContactInfoWidth;
1553         Вызывает DrawDebugBox(WorldPlaneLocation, FVec3(BoxScale, BoxScale, FReal(0.01)), FRotation3(FRotationMatrix::MakeFromZ(WorldPlaneNormal)), FColor::Blue, false, Duration, uint8(Settings.DrawPriority), 0.5f * Settings.LineThickness)
1555       Иначе
1555         Если (ManifoldPoint.Flags.bWasRestored)
1557           Объявляет — const FReal BoxScale = Settings.DrawScale * Settings.ContactInfoWidth;
1558           Вызывает DrawDebugBox(WorldPlaneLocation, FVec3(BoxScale, BoxScale, FReal(0.01)), FRotation3(FRotationMatrix::MakeFromZ(WorldPlaneNormal)), FColor::Purple, false, Duration, uint8(Settings.DrawPriority), 0.5f * Settings.LineThickness)
1560         Иначе
1560           Если (ManifoldPoint.Flags.bWasReplaced)
1562             Объявляет — const FReal BoxScale = Settings.DrawScale * Settings.ContactInfoWidth;
1563             Вызывает DrawDebugBox(WorldPlaneLocation, FVec3(BoxScale, BoxScale, FReal(0.01)), FRotation3(FRotationMatrix::MakeFromZ(WorldPlaneNormal)), FColor::Orange, false, Duration, uint8(Settings.DrawPriority), 0.5f * Settings.LineThickness)
1568     Если (Settings.ContactInfoWidth > 0)
1570       Если (Contact.IsSleeping())
1572         Объявляет — const FReal BoxScale = Settings.DrawScale * Settings.ContactInfoWidth * 1.1f;
1573         Вызывает DrawDebugBox(WorldPlaneLocation, FVec3(BoxScale, BoxScale, FReal(0.01)), FRotation3(FRotationMatrix::MakeFromZ(WorldPlaneNormal)), FColor::Black, false, Duration, uint8(Settings.DrawPriority), 0.5f * Settings.LineThickness)
1579   Если ((Settings.ImpulseScale > 0) && !Contact.GetAccumulatedImpulse().IsNearlyZero())
1581     Объявляет — FColor Color = FColor::White;
1582     Объявляет — const FVec3 ImpulsePos = SpaceTransform.TransformPosition(WorldActorTransform0.GetTranslation());
1583     Вызывает DrawDebugLine(ImpulsePos, ImpulsePos + Settings.DrawScale * Settings.ImpulseScale * SpaceTransform.TransformVectorNoScale(Contact.GetAccumulatedImpulse()), Color, false, Duration, uint8(Settings.DrawPriority), Settings.LineThickness)
1587   Если (bChaosDebugDrawCollisionAnchors)
1589     Цикл — for (int32 PointIndex = 0; PointIndex < Contact.NumSavedManifoldPoints(); ++PointIndex)
1591       Объявляет — const FSavedManifoldPoint& SavedManifoldPoint = Contact.GetSavedManifoldPoint(PointIndex);
1592       Объявляет — const int32 ContactPlaneOwner = 1;
1593       Объявляет — const int32 ContactPointOwner = 1 - ContactPlaneOwner;
1594       Объявляет — const FRigidTransform3& PlaneTransform = (ContactPlaneOwner == 0) ? Contact.GetShapeRelativeTransform0() * WorldActorTransform0 : Contact.GetShapeRelativeTransform1() * WorldActorTransform1;
1595       Объявляет — const FRigidTransform3& PointTransform = (ContactPlaneOwner == 0) ? Contact.GetShapeRelativeTransform1() * WorldActorTransform1 : Contact.GetShapeRelativeTransform0() * WorldActorTransform0;
1596       Объявляет — const FVec3 PointLocation = PointTransform.TransformPosition(FVec3(SavedManifoldPoint.ShapeContactPoints[ContactPointOwner]));
1597       Объявляет — const FVec3 PlaneLocation = PlaneTransform.TransformPosition(FVec3(SavedManifoldPoint.ShapeContactPoints[ContactPlaneOwner]));
1599       Объявляет — FColor Color = FColor::Black;
1600       Вызывает DrawDebugLine(PointLocation, PlaneLocation, Color, false, Duration, uint8(Settings.DrawPriority), Settings.LineThickness)
1611 Если (Settings.ContactOwnerWidth > 0)
1613   Объявляет — const FVec3 Location = SpaceTransform.TransformPosition(Contact.CalculateWorldContactLocation());
1614   Объявляет — const FVec3 Normal = SpaceTransform.TransformVector(Contact.CalculateWorldContactNormal());
1616   Объявляет — const FColor C3 = FColor::White;
1617   Объявляет — const FMatrix Axes = FRotationMatrix::MakeFromX(Normal);
1618   Объявляет — const FVec3 P0 = SpaceTransform.TransformPosition(Contact.GetShape0()->GetWorldSpaceShapeBounds().GetCenter());
1619   Объявляет — const FVec3 P1 = SpaceTransform.TransformPosition(Contact.GetShape1()->GetWorldSpaceShapeBounds().GetCenter());
1620   Вызывает DrawDebugLine(Location, P0, C3, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness * 0.5f)
1621   Вызывает DrawDebugLine(Location, P1, C3, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness * 0.5f)
```

<a id="sym-1394730"></a>

## Chaos::DebugDraw::DrawCollisionImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 1625 · function

```
void Chaos::DebugDraw::DrawCollisionImpl(const FRigidTransform3 & SpaceTransform,const FPBDCollisionConstraintHandle * ConstraintHandle,FRealSingle ColorScale,const FRealSingle Duration,const FChaosDebugDrawSettings & Settings)
```

AST · строки 1625–1628

```
1627 Вызывает DrawCollisionImpl(SpaceTransform, ConstraintHandle->GetContact(), ColorScale, Duration, Settings)
```

<a id="sym-1394731"></a>

## Chaos::DebugDraw::DrawParticleCCDCollisionImpulseImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 1630 · function

```
void Chaos::DebugDraw::DrawParticleCCDCollisionImpulseImpl(const FRigidTransform3 & SpaceTransform,const FCCDParticle * CCDParticle,const FCCDConstraint & CCDConstraint,const int32 ManifoldPointIndex,const FVec3 & Impulse,const FRealSingle Duration,const FChaosDebugDrawSettings & Settings)
```

AST · строки 1630–1644

```
1632 Если (CCDParticle != nullptr)
1634   Объявляет — FConstGenericParticleHandle P0 = CCDParticle->Particle;
1635   Если (P0->IsDynamic() && P0->CCDEnabled())
1637     Если (!Impulse.IsNearlyZero() && (Settings.ImpulseScale > 0))
1639       Объявляет — const FVec3 Pos0 = SpaceTransform.TransformPosition(P0->PCom());
1640       Вызывает DrawDebugLine(Pos0, Pos0 + Settings.ImpulseScale * Impulse, FColor::Red, false, Duration, uint8(Settings.DrawPriority), Settings.LineThickness * 0.5f)
```

<a id="sym-1394732"></a>

## Chaos::DebugDraw::DrawCCDCollisionImpulseImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 1646 · function

```
void Chaos::DebugDraw::DrawCCDCollisionImpulseImpl(const FRigidTransform3 & SpaceTransform,const FCCDConstraint & CCDConstraint,const int32 ManifoldPointIndex,const FVec3 & Impulse,const FChaosDebugDrawSettings & Settings)
```

AST · строки 1646–1654

```
1648 Объявляет — const FRealSingle Duration = ChaosDebugDrawCCDDuration;
1650 Вызывает DrawCollisionImpl(SpaceTransform, CCDConstraint.SweptConstraint, 1.0f, Duration, Settings)
1652 Вызывает DrawParticleCCDCollisionImpulseImpl(SpaceTransform, CCDConstraint.Particle[0], CCDConstraint, ManifoldPointIndex, Impulse, Duration, Settings)
1653 Вызывает DrawParticleCCDCollisionImpulseImpl(SpaceTransform, CCDConstraint.Particle[1], CCDConstraint, ManifoldPointIndex, Impulse, Duration, Settings)
```

<a id="sym-1394733"></a>

## Chaos::DebugDraw::DrawCollidingShapesImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 1656 · function

```
void Chaos::DebugDraw::DrawCollidingShapesImpl(const FRigidTransform3 & SpaceTransform,const FPBDCollisionConstraint & Collision,FRealSingle ColorScale,const FRealSingle Duration,const FChaosDebugDrawSettings & Settings)
```

AST · строки 1656–1684

```
1658 Если (!Collision.GetDisabled() && (Collision.GetPhi() < TNumericLimits<FReal>::Max()))
1660   Объявляет — const FImplicitObject* Implicit0 = Collision.GetImplicit0();
1661   Объявляет — const FImplicitObject* Implicit1 = Collision.GetImplicit1();
1662   Если ((Implicit0 != nullptr) && (Implicit1 != nullptr))
1664     Объявляет — FConstGenericParticleHandle Particle0 = Collision.GetParticle0();
1665     Объявляет — FConstGenericParticleHandle Particle1 = Collision.GetParticle1();
1666     Объявляет — const FPerShapeData* Shape0 = Collision.GetShape0();
1667     Объявляет — const FPerShapeData* Shape1 = Collision.GetShape1();
1668     Объявляет — const FRigidTransform3 WorldActorTransform0 = FParticleUtilities::GetActorWorldTransform(Particle0);
1669     Объявляет — const FRigidTransform3 WorldActorTransform1 = FParticleUtilities::GetActorWorldTransform(Particle1);
1670     Объявляет — const FRigidTransform3 ShapeWorldTransform0 = Collision.GetShapeRelativeTransform0() * WorldActorTransform0;
1671     Объявляет — const FRigidTransform3 ShapeWorldTransform1 = Collision.GetShapeRelativeTransform1() * WorldActorTransform1;
1672     Вызывает DrawShapesImpl( Particle0->Handle(), ShapeWorldTransform0, Implicit0, Shape0, 0.0f, Particle0->IsDynamic() ? FColor::Yellow : FColor::Red, Duration, Settings)
1677     Вызывает DrawShapesImpl( Particle1->Handle(), ShapeWorldTransform1, Implicit1, Shape1, 0.0f, Particle1->IsDynamic() ? FColor::Yellow : FColor::Red, Duration, Settings)
```

<a id="sym-1394734"></a>

## Chaos::DebugDraw::DrawCollidingShapesImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 1686 · function

```
void Chaos::DebugDraw::DrawCollidingShapesImpl(const FRigidTransform3 & SpaceTransform,const FPBDCollisionConstraints & Collisions,FRealSingle ColorScale,const FRealSingle Duration,const FChaosDebugDrawSettings & Settings)
```

AST · строки 1686–1742

```
1688 Объявляет — TArray<const FImplicitObject*> Implicits;
1689 Объявляет — TArray<const FPerShapeData*> Shapes;
1690 Объявляет — TArray<FConstGenericParticleHandle> ShapeParticles;
1691 Объявляет — TArray<FRigidTransform3> ShapeTransforms;
1693 Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < Collisions.NumConstraints(); ++ConstraintIndex)
1695   Объявляет — const FPBDCollisionConstraint* PointConstraint = &Collisions.GetConstraint(ConstraintIndex);
1696   Если (!PointConstraint->GetDisabled() && (PointConstraint->GetPhi() < TNumericLimits<FReal>::Max()))
1698     Объявляет — const FImplicitObject* Implicit0 = PointConstraint->GetImplicit0();
1699     Объявляет — const FImplicitObject* Implicit1 = PointConstraint->GetImplicit1();
1700     Если ((Implicit0 != nullptr) && (Implicit1 != nullptr))
1702       Объявляет — FConstGenericParticleHandle Particle0 = PointConstraint->GetParticle0();
1703       Объявляет — FConstGenericParticleHandle Particle1 = PointConstraint->GetParticle1();
1704       Объявляет — const FRigidTransform3 WorldActorTransform0 = FParticleUtilities::GetActorWorldTransform(Particle0);
1705       Объявляет — const FRigidTransform3 WorldActorTransform1 = FParticleUtilities::GetActorWorldTransform(Particle1);
1706       Объявляет — const FRigidTransform3 ShapeWorldTransform0 = PointConstraint->GetShapeRelativeTransform0() * WorldActorTransform0;
1707       Объявляет — const FRigidTransform3 ShapeWorldTransform1 = PointConstraint->GetShapeRelativeTransform1() * WorldActorTransform1;
1708       Объявляет — const FPerShapeData* Shape0 = PointConstraint->GetShape0();
1709       Объявляет — const FPerShapeData* Shape1 = PointConstraint->GetShape1();
1711       Если (!Implicits.Contains(Implicit0))
1713         Вызывает Implicits.Add(Implicit0)
1714         Вызывает Shapes.Add(Shape0)
1715         Вызывает ShapeParticles.Add(Particle0)
1716         Вызывает ShapeTransforms.Add(ShapeWorldTransform0)
1719       Если (!Implicits.Contains(Implicit1))
1721         Вызывает Implicits.Add(Implicit1)
1722         Вызывает Shapes.Add(Shape1)
1723         Вызывает ShapeParticles.Add(Particle1)
1724         Вызывает ShapeTransforms.Add(ShapeWorldTransform1)
1730 Цикл — for (int32 ShapeIndex = 0; ShapeIndex < Implicits.Num(); ++ShapeIndex)
1732   Вызывает DrawShapesImpl( ShapeParticles[ShapeIndex]->Handle(), ShapeTransforms[ShapeIndex], Implicits[ShapeIndex], Shapes[ShapeIndex], 0.0f, ShapeParticles[ShapeIndex]->IsDynamic() ? FColor::Yellow : FColor::Red, Duration, Settings)
```

<a id="sym-1394735"></a>

## Chaos::DebugDraw::DrawParticleMassImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 1744 · function

```
void Chaos::DebugDraw::DrawParticleMassImpl(const FRigidTransform3 & SpaceTransform,const FGeometryParticleHandle * InParticle,const FChaosDebugDrawSettings & Settings)
```

AST · строки 1744–1777

```
1746 Если (ShouldIgnoreParticle(InParticle))
1748   Завершает вызов без значения
1751 Если (const auto RigidParticle = InParticle->CastToRigidParticle())
1753   Объявляет — const FColor Color = RigidParticle->IsDynamic()? FColor::Yellow: FColor::Cyan;
1755   Объявляет — const FVec3 PCOM = SpaceTransform.TransformPosition(FParticleUtilities::GetCoMWorldPosition(RigidParticle));
1757   Объявляет — const FReal Mass = RigidParticle->M();
1758   Если (Mass > 0 && !RigidParticle->Disabled())
1760     Объявляет — auto FormatString = TEXT("{0} kg");
1761     Объявляет — FReal FormatMultiplier = 1.0;
1762     Если (Mass < 1.0)
1764       Записывает в FormatString значение TEXT("{0} g")
1765       Записывает в FormatMultiplier значение 1000.0
1767     Иначе
1767       Если (Mass > 1000.0)
1769         Записывает в FormatString значение TEXT("{0} t")
1770         Записывает в FormatMultiplier значение 0.001
1772     Объявляет — const FReal RoundedMass = 0.1 * FMath::RoundToDouble(Mass * FormatMultiplier * 10.0);
1773     Объявляет — const FString MassStr = FString::Format(FormatString, { FString::SanitizeFloat(RoundedMass, 1) });
1774     Вызывает DrawDebugString(PCOM, MassStr, nullptr, Color, UE_KINDA_SMALL_NUMBER, false, Settings.FontScale)
```

<a id="sym-1394736"></a>

## Chaos::DebugDraw::DrawParticleDensityImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 1779 · function

```
void Chaos::DebugDraw::DrawParticleDensityImpl(const FRigidTransform3 & SpaceTransform,const FGeometryParticleHandle * InParticle,const FChaosDebugDrawSettings & Settings)
```

AST · строки 1779–1814

```
1781 Если (ShouldIgnoreParticle(InParticle))
1783   Завершает вызов без значения
1786 Если (const auto RigidParticle = InParticle->CastToRigidParticle())
1788   Если (RigidParticle->Disabled())
1790     Завершает вызов без значения
1793   Объявляет — const FColor Color = RigidParticle->IsDynamic() ? FColor::Yellow : FColor::Cyan;
1795   Объявляет — const FVec3 PCOM = SpaceTransform.TransformPosition(FParticleUtilities::GetCoMWorldPosition(RigidParticle));
1798   Перебор — for (const TUniquePtr<FPerShapeData>& Shape: RigidParticle->ShapesArray())
1800     Если (Shape && Shape->NumMaterials() > 0)
1803       Если (const Chaos::FChaosPhysicsMaterial* ChaosMaterial = Shape->GetMaterial(0).Get())
1805         Объявляет — const double Density = ChaosMaterial->Density;
1806         Объявляет — auto FormatString = TEXT("{0}");
1807         Объявляет — const FString DensityStr = FString::Format(FormatString, { FString::SanitizeFloat(Density, 1) });
1808         Вызывает FDebugDrawQueue::GetInstance().DrawDebugString(PCOM, DensityStr, nullptr, Color, UE_KINDA_SMALL_NUMBER, false, Settings.FontScale)
```

<a id="sym-1394737"></a>

## Chaos::DebugDraw::DrawJointConstraintImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 1816 · function

```
void Chaos::DebugDraw::DrawJointConstraintImpl(const FRigidTransform3 & SpaceTransform,const FPBDJointConstraintHandle * ConstraintHandle,Chaos::FRealSingle ColorScale,const FChaosDebugDrawJointFeatures & FeatureMask,const FChaosDebugDrawSettings & Settings)
```

AST · строки 1816–1922

```
1818 Если (!ConstraintHandle->IsEnabled())
1820   Завершает вызов без значения
1823 Объявляет — TVec2<FGeometryParticleHandle*> ConstrainedParticles = ConstraintHandle->GetConstrainedParticles();
1824 Объявляет — auto RigidParticle0 = ConstrainedParticles[0]->CastToRigidParticle();
1825 Объявляет — auto RigidParticle1 = ConstrainedParticles[1]->CastToRigidParticle();
1826 Если ((RigidParticle0 == nullptr) && (RigidParticle1 == nullptr))
1828   Завершает вызов без значения
1830 Если (RigidParticle0->IsDynamic() || RigidParticle0->IsSleeping() || RigidParticle1->IsDynamic() || RigidParticle1->IsSleeping())
1832   Объявляет — FVec3 Pa = FParticleUtilities::GetActorWorldTransform(FConstGenericParticleHandle(ConstraintHandle->GetConstrainedParticles()[1])).GetTranslation();
1833   Объявляет — FVec3 Pb = FParticleUtilities::GetActorWorldTransform(FConstGenericParticleHandle(ConstraintHandle->GetConstrainedParticles()[0])).GetTranslation();
1834   Объявляет — FVec3 Ca = FParticleUtilities::GetCoMWorldPosition(FConstGenericParticleHandle(ConstraintHandle->GetConstrainedParticles()[1]));
1835   Объявляет — FVec3 Cb = FParticleUtilities::GetCoMWorldPosition(FConstGenericParticleHandle(ConstraintHandle->GetConstrainedParticles()[0]));
1836   Объявляет — FVec3 Xa, Xb;
1837   Объявляет — FMatrix33 Ra, Rb;
1838   Вызывает ConstraintHandle->CalculateConstraintSpace(Xa, Ra, Xb, Rb)
1840   Записывает в Pa значение SpaceTransform.TransformPosition(Pa)
1841   Записывает в Pb значение SpaceTransform.TransformPosition(Pb)
1842   Записывает в Ca значение SpaceTransform.TransformPosition(Ca)
1843   Записывает в Cb значение SpaceTransform.TransformPosition(Cb)
1844   Записывает в Xa значение SpaceTransform.TransformPosition(Xa)
1845   Записывает в Xb значение SpaceTransform.TransformPosition(Xb)
1847   Объявляет — FColor R = FColor::Red;
1848   Объявляет — FColor G = FColor::Green;
1849   Объявляет — FColor B = FColor::Blue;
1850   Объявляет — FColor C = FColor::Cyan;
1851   Объявляет — FColor M = FColor::Magenta;
1852   Объявляет — FColor Y = FColor::Yellow;
1854   Если (FeatureMask.bActorConnector)
1856     Объявляет — const FRealSingle ConnectorThickness = 1.5f * Settings.LineThickness;
1857     Объявляет — const FReal CoMSize = Settings.DrawScale * Settings.JointComSize;
1859     Объявляет — FVec3 Sa = Pa;
1860     Объявляет — const FReal Lena = (Xa - Pa).Size();
1861     Если (Lena > UE_KINDA_SMALL_NUMBER)
1863       Записывает в Sa значение FMath::Lerp(Pa, Xa, FMath::Clamp<FReal>(CoMSize / Lena, 0., 1.))
1865     Объявляет — FVec3 Sb = Pb;
1866     Объявляет — const FReal Lenb = (Xb - Pb).Size();
1867     Если (Lenb > UE_KINDA_SMALL_NUMBER)
1869       Записывает в Sb значение FMath::Lerp(Pb, Xb, FMath::Clamp<FReal>(CoMSize / Lena, 0., 1.))
1871     Вызывает DrawDebugLine(Pa, Sa, FColor::White, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), ConnectorThickness)
1872     Вызывает DrawDebugLine(Pb, Sb, FColor::White, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), ConnectorThickness)
1873     Вызывает DrawDebugLine(Sa, Xa, R, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), ConnectorThickness)
1874     Вызывает DrawDebugLine(Sb, Xb, C, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), ConnectorThickness)
1876   Если (FeatureMask.bCoMConnector)
1878     Объявляет — const FRealSingle ConnectorThickness = 1.5f * Settings.LineThickness;
1879     Объявляет — const FReal CoMSize = Settings.DrawScale * Settings.JointComSize;
1881     Объявляет — FVec3 Sa = Ca;
1882     Объявляет — const FReal Lena = (Xa - Ca).Size();
1883     Если (Lena > UE_KINDA_SMALL_NUMBER)
1885       Записывает в Sa значение FMath::Lerp(Ca, Xa, FMath::Clamp<FReal>(CoMSize / Lena, 0., 1.))
1887     Объявляет — FVec3 Sb = Cb;
1888     Объявляет — const FReal Lenb = (Xb - Cb).Size();
1889     Если (Lenb > UE_KINDA_SMALL_NUMBER)
1891       Записывает в Sb значение FMath::Lerp(Cb, Xb, FMath::Clamp<FReal>(CoMSize / Lena, 0., 1.))
1893     Вызывает DrawDebugLine(Ca, Sa, FColor::Black, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), ConnectorThickness)
1894     Вызывает DrawDebugLine(Cb, Sb, FColor::Black, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), ConnectorThickness)
1895     Вызывает DrawDebugLine(Sa, Xa, R, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), ConnectorThickness)
1896     Вызывает DrawDebugLine(Sb, Xb, C, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), ConnectorThickness)
1898   Если (FeatureMask.bStretch)
1900     Объявляет — const FRealSingle StretchThickness = 3.0f * Settings.LineThickness;
1901     Вызывает DrawDebugLine(Xa, Xb, M, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), StretchThickness)
1903   Если (FeatureMask.bAxes)
1905     Вызывает DrawDebugDirectionalArrow(Xa, Xa + Settings.DrawScale * Settings.ConstraintAxisLen * SpaceTransform.TransformVector(Ra.GetAxis(0)), Settings.DrawScale * Settings.ArrowSize, R, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness)
1906     Вызывает DrawDebugDirectionalArrow(Xa, Xa + Settings.DrawScale * Settings.ConstraintAxisLen * SpaceTransform.TransformVector(Ra.GetAxis(1)), Settings.DrawScale * Settings.ArrowSize, G, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness)
1907     Вызывает DrawDebugDirectionalArrow(Xa, Xa + Settings.DrawScale * Settings.ConstraintAxisLen * SpaceTransform.TransformVector(Ra.GetAxis(2)), Settings.DrawScale * Settings.ArrowSize, B, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness)
1908     Вызывает DrawDebugDirectionalArrow(Xb, Xb + Settings.DrawScale * Settings.ConstraintAxisLen * SpaceTransform.TransformVector(Rb.GetAxis(0)), Settings.DrawScale * Settings.ArrowSize, C, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness)
1909     Вызывает DrawDebugDirectionalArrow(Xb, Xb + Settings.DrawScale * Settings.ConstraintAxisLen * SpaceTransform.TransformVector(Rb.GetAxis(1)), Settings.DrawScale * Settings.ArrowSize, M, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness)
1910     Вызывает DrawDebugDirectionalArrow(Xb, Xb + Settings.DrawScale * Settings.ConstraintAxisLen * SpaceTransform.TransformVector(Rb.GetAxis(2)), Settings.DrawScale * Settings.ArrowSize, Y, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness)
1915   Если ((Settings.PushOutScale > 0) && !ConstraintHandle->GetLinearImpulse().IsNearlyZero())
1917     Объявляет — FColor PushOutImpusleColor = FColor(0, 250, 250);
1918     Объявляет — FColor Color = PushOutImpusleColor;
1919     Вызывает DrawDebugLine(Xa, Xa + Settings.DrawScale * Settings.PushOutScale * SpaceTransform.TransformVectorNoScale(FVec3(ConstraintHandle->GetLinearImpulse())), Color, false, 0, uint8(Settings.DrawPriority), Settings.LineThickness)
```

<a id="sym-1394738"></a>

## Chaos::DebugDraw::DrawCharacterGroundConstraintImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 1924 · function

```
void Chaos::DebugDraw::DrawCharacterGroundConstraintImpl(const FRigidTransform3 & SpaceTransform,const FCharacterGroundConstraintHandle * Constraint,const FChaosDebugDrawSettings & Settings)
```

AST · строки 1924–1948

```
1926 Если (!Constraint->IsEnabled())
1928   Завершает вызов без значения
1931 Объявляет — const FRealSingle GroundDistance = FRealSingle(Constraint->GetData().GroundDistance);
1932 Объявляет — const FRealSingle TargetHeight = FRealSingle(Constraint->GetSettings().TargetHeight);
1934 Если (GroundDistance < TargetHeight)
1936   Объявляет — const FVec3 Pa = FParticleUtilities::GetActorWorldTransform(FConstGenericParticleHandle(Constraint->GetCharacterParticle())).GetTranslation();
1937   Объявляет — const FVec3 Start = SpaceTransform.TransformPosition(Pa);
1938   Объявляет — const FVec3 Up = SpaceTransform.TransformVector(Constraint->GetSettings().VerticalAxis);
1940   Объявляет — const FRealSingle ArrowLength = Settings.DrawScale * Settings.BodyAxisLen;
1941   Объявляет — const FRealSingle ArrowSize = Settings.DrawScale * Settings.ArrowSize;
1943   Объявляет — Chaos::FDebugDrawQueue& DrawQueue = FDebugDrawQueue::GetInstance();
1944   Вызывает DrawQueue.DrawDebugLine(Pa, Pa - GroundDistance * Up, FColor::Emerald)
1945   Вызывает DrawQueue.DrawDebugLine(Pa - GroundDistance * Up, Pa - TargetHeight * Up, FColor::Red)
1946   Вызывает DrawQueue.DrawDebugDirectionalArrow(Pa - GroundDistance * Up, Pa - (GroundDistance - ArrowLength) * Up, ArrowSize, FColor::Cyan)
```

<a id="sym-1394739"></a>

## Chaos::DebugDraw::DrawSimulationSpaceImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 1950 · function

```
void Chaos::DebugDraw::DrawSimulationSpaceImpl(const FTransform & SpaceTransform,const FSimulationSpace & SimSpace,const FChaosDebugDrawSettings & Settings)
```

AST · строки 1950–1963

```
1952 Объявляет — const FVec3 Pos = SpaceTransform.GetLocation();
1953 Объявляет — const FRotation3& Rot = SpaceTransform.GetRotation();
1954 Объявляет — const FMatrix33 Rotm = Rot.ToMatrix();
1955 Вызывает DrawDebugDirectionalArrow(Pos, Pos + Settings.DrawScale * Settings.BodyAxisLen * Rotm.GetAxis(0), Settings.DrawScale * Settings.ArrowSize, FColor::Red, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness)
1956 Вызывает DrawDebugDirectionalArrow(Pos, Pos + Settings.DrawScale * Settings.BodyAxisLen * Rotm.GetAxis(1), Settings.DrawScale * Settings.ArrowSize, FColor::Green, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness)
1957 Вызывает DrawDebugDirectionalArrow(Pos, Pos + Settings.DrawScale * Settings.BodyAxisLen * Rotm.GetAxis(2), Settings.DrawScale * Settings.ArrowSize, FColor::Blue, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness)
1959 Вызывает DrawDebugLine(Pos, Pos + Settings.VelScale * SpaceTransform.TransformVector(SimSpace.LinearVelocity), FColor::Cyan, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness)
1960 Вызывает DrawDebugLine(Pos, Pos + Settings.AngVelScale * SpaceTransform.TransformVector(SimSpace.AngularVelocity), FColor::Cyan, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness)
1961 Вызывает DrawDebugLine(Pos, Pos + 0.01f * Settings.VelScale * SpaceTransform.TransformVector(SimSpace.LinearAcceleration), FColor::Yellow, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness)
1962 Вызывает DrawDebugLine(Pos, Pos + 0.01f * Settings.AngVelScale * SpaceTransform.TransformVector(SimSpace.AngularAcceleration), FColor::Orange, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness)
```

<a id="sym-1394740"></a>

## Chaos::DebugDraw::DrawConstraintGraphImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 1965 · function

```
void Chaos::DebugDraw::DrawConstraintGraphImpl(const FRigidTransform3 & SpaceTransform,const Private::FPBDIslandManager & Graph,const FChaosDebugDrawSettings & Settings)
```

AST · строки 1965–2056

```
1967 Объявляет — auto DrawGraphCollision = [&](const FRigidTransform3& SpaceTransform, const FPBDCollisionConstraint* Constraint, int32 IslandIndex, int32 LevelIndex, int32 ColorIndex, int32 OrderIndex, bool bIsUsed, const FChaosDebugDrawSettings& Settings) { const FRigidTransform3& ShapeTransform0 = Constraint->GetShapeWorldTransform0(); const FRigidTransform3& ShapeTransform1 = Constraint->GetShapeWorldTransform1(); FVec3 ContactPos = FReal(0.5) * (ShapeTransform0.GetLocation() + ShapeTransform1.GetLocation()); if (Constraint->GetManifoldPoints().Num() > 0) { ContactPos = FVec3(0); for (const FManifoldPoint& ManifoldPoint : Constraint->GetManifoldPoints()) { ContactPos += SpaceTransform.TransformPosition(ShapeTransform0.TransformPositionNoScale(FVec3(ManifoldPoint.ContactPoint.ShapeContactPoints[0]))); ContactPos += SpaceTransform.TransformPosition(ShapeTransform1.TransformPositionNoScale(FVec3(ManifoldPoint.ContactPoint.ShapeContactPoints[1]))); } ContactPos /= (FReal)(2 * Constraint->GetManifoldPoints().Num()); } const FRigidTransform3 Transform0 = FConstGenericParticleHandle(Constraint->GetConstrainedParticles()[0])->GetTransformPQCom() * SpaceTransform; const FRigidTransform3 Transform1 = FConstGenericParticleHandle(Constraint->GetConstrainedParticles()[1])->GetTransformPQCom() * SpaceTransform; if ((bChaosDebugDebugDrawContactGraphUsed && bIsUsed) || (bChaosDebugDebugDrawContactGraphUnused && !bIsUsed)) { FColor Color = bIsUsed ? FColor::Green : FColor::Red; DrawDebugLine(Transform0.GetLocation(), Transform1.GetLocation(), Color, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness); } if (bChaosDebugDebugDrawContactGraph) { if (FConstGenericParticleHandle(Constraint->GetParticle0())->IsDynamic()) { DrawDebugLine(Transform0.GetLocation(), ContactPos, FColor::Red, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness); } if (FConstGenericParticleHandle(Constraint->GetParticle1())->IsDynamic()) { DrawDebugLine(Transform1.GetLocation(), ContactPos, FColor::White, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness); } if (ColorIndex >= 0) { DrawDebugString(ContactPos, FString::Format(TEXT("{0} L{1} C{2}"), { OrderIndex, LevelIndex, ColorIndex }), nullptr, FColor::Yellow, UE_KINDA_SMALL_NUMBER, false, Settings.FontScale); } else if (LevelIndex >= 0) { DrawDebugString(ContactPos, FString::Format(TEXT("{0} L{1}"), { OrderIndex, LevelIndex }), nullptr, FColor::Yellow, UE_KINDA_SMALL_NUMBER, false, Settings.FontScale); } else { DrawDebugString(ContactPos, FString::Format(TEXT("{0}"), { OrderIndex }), nullptr, FColor::Yellow, UE_KINDA_SMALL_NUMBER, false, Settings.FontScale); } } };
2017 Если (bChaosDebugDebugDrawIslands)
2019   Цикл — for (int32 IslandIndex = 0; IslandIndex < Graph.GetNumIslands(); ++IslandIndex)
2021     Объявляет — const Private::FPBDIsland* Island = Graph.GetIsland(IslandIndex);
2022     Объявляет — FAABB3 IslandAABB = FAABB3::EmptyAABB();
2024     Цикл — for (int32 NodeIndex = 0; NodeIndex < Island->GetNumParticles(); ++NodeIndex)
2026       Объявляет — FConstGenericParticleHandle Particle = Island->GetNode(NodeIndex)->GetParticle();
2027       Вызывает IslandAABB.GrowToInclude(Particle->BoundingBox())
2030     Объявляет — const FColor IslandColor = GetIslandColor(IslandIndex, !Graph.GetIsland(IslandIndex)->IsSleeping());
2031     Объявляет — const FAABB3 Bounds = IslandAABB.TransformedAABB(SpaceTransform);
2032     Вызывает DrawDebugBox(Bounds.Center(), 0.5f * Bounds.Extents(), SpaceTransform.GetRotation(), IslandColor, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), 3.0f * Settings.LineThickness)
2036 Если (bChaosDebugDebugDrawContactGraph || bChaosDebugDebugDrawContactGraphUnused || bChaosDebugDebugDrawContactGraphUsed)
2038   Цикл — for (int32 ContainerIndex = 0; ContainerIndex < Graph.GetNumConstraintContainers(); ++ContainerIndex)
2040     Вызывает Graph.VisitConstConstraints(ContainerIndex, [&Graph, &SpaceTransform, &Settings, &DrawGraphCollision](const Private::FPBDIslandConstraint* IslandConstraint) { const FConstraintHandle* Constraint = IslandConstraint->GetConstraint(); if (const FPBDCollisionConstraintHandle* Collision = Constraint->As<FPBDCollisionConstraintHandle>()) { const int32 IslandIndex = Graph.GetIslandIndex(Graph.GetConstraintIsland(Collision)); const int32 LevelIndex = Graph.GetConstraintLevel(IslandConstraint); const int32 ColorIndex = Graph.GetConstraintColor(IslandConstraint); const int32 OrderIndex = Graph.GetIslandArrayIndex(IslandConstraint); const bool bIsUsed = !Collision->GetConstraint()->AccumulatedImpulse.IsNearlyZero(); DrawGraphCollision(SpaceTransform, Collision->GetConstraint(), IslandIndex, LevelIndex, ColorIndex, OrderIndex, bIsUsed, Settings); } })
```

<a id="sym-1394741"></a>

## Chaos::DebugDraw::DrawConstraintGraphImpl::__anone048098d0602

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 1968 · function

```
Chaos::DebugDraw::DrawConstraintGraphImpl::__anone048098d0602(const FRigidTransform3& SpaceTransform, const FPBDCollisionConstraint* Constraint, int32 IslandIndex, int32 LevelIndex, int32 ColorIndex, int32 OrderIndex, bool bIsUsed, const FChaosDebugDrawSettings& Settings)
```

Лямбда AST · строки 1968–2015

```
1967 Захват лямбды — [&]
1969 Объявляет — const FRigidTransform3& ShapeTransform0 = Constraint->GetShapeWorldTransform0();
1970 Объявляет — const FRigidTransform3& ShapeTransform1 = Constraint->GetShapeWorldTransform1();
1971 Объявляет — FVec3 ContactPos = FReal(0.5) * (ShapeTransform0.GetLocation() + ShapeTransform1.GetLocation());
1972 Если (Constraint->GetManifoldPoints().Num() > 0)
1974   Записывает в ContactPos значение FVec3(0)
1975   Перебор — for (const FManifoldPoint& ManifoldPoint : Constraint->GetManifoldPoints())
1977     Обновляет ContactPos операцией += с SpaceTransform.TransformPosition(ShapeTransform0.TransformPositionNoScale(FVec3(ManifoldPoint.ContactPoint.ShapeContactPoints[0])))
1978     Обновляет ContactPos операцией += с SpaceTransform.TransformPosition(ShapeTransform1.TransformPositionNoScale(FVec3(ManifoldPoint.ContactPoint.ShapeContactPoints[1])))
1980   Обновляет ContactPos операцией /= с (FReal)(2 * Constraint->GetManifoldPoints().Num())
1983 Объявляет — const FRigidTransform3 Transform0 = FConstGenericParticleHandle(Constraint->GetConstrainedParticles()[0])->GetTransformPQCom() * SpaceTransform;
1984 Объявляет — const FRigidTransform3 Transform1 = FConstGenericParticleHandle(Constraint->GetConstrainedParticles()[1])->GetTransformPQCom() * SpaceTransform;
1986 Если ((bChaosDebugDebugDrawContactGraphUsed && bIsUsed) || (bChaosDebugDebugDrawContactGraphUnused && !bIsUsed))
1988   Объявляет — FColor Color = bIsUsed ? FColor::Green : FColor::Red;
1989   Вызывает DrawDebugLine(Transform0.GetLocation(), Transform1.GetLocation(), Color, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness)
1992 Если (bChaosDebugDebugDrawContactGraph)
1994   Если (FConstGenericParticleHandle(Constraint->GetParticle0())->IsDynamic())
1996     Вызывает DrawDebugLine(Transform0.GetLocation(), ContactPos, FColor::Red, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness)
1998   Если (FConstGenericParticleHandle(Constraint->GetParticle1())->IsDynamic())
2000     Вызывает DrawDebugLine(Transform1.GetLocation(), ContactPos, FColor::White, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness)
2002   Если (ColorIndex >= 0)
2004     Вызывает DrawDebugString(ContactPos, FString::Format(TEXT("{0} L{1} C{2}"), { OrderIndex, LevelIndex, ColorIndex }), nullptr, FColor::Yellow, UE_KINDA_SMALL_NUMBER, false, Settings.FontScale)
2006   Иначе
2006     Если (LevelIndex >= 0)
2008       Вызывает DrawDebugString(ContactPos, FString::Format(TEXT("{0} L{1}"), { OrderIndex, LevelIndex }), nullptr, FColor::Yellow, UE_KINDA_SMALL_NUMBER, false, Settings.FontScale)
2010     Иначе
2012       Вызывает DrawDebugString(ContactPos, FString::Format(TEXT("{0}"), { OrderIndex }), nullptr, FColor::Yellow, UE_KINDA_SMALL_NUMBER, false, Settings.FontScale)
```

<a id="sym-1394742"></a>

## Chaos::DebugDraw::DrawConstraintGraphImpl::__anone048098d0702

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2042 · function

```
Chaos::DebugDraw::DrawConstraintGraphImpl::__anone048098d0702(const Private::FPBDIslandConstraint* IslandConstraint)
```

Лямбда AST · строки 2042–2053

```
2041 Захват лямбды — [&Graph, &SpaceTransform, &Settings, &DrawGraphCollision]
2043 Объявляет — const FConstraintHandle* Constraint = IslandConstraint->GetConstraint();
2044 Если (const FPBDCollisionConstraintHandle* Collision = Constraint->As<FPBDCollisionConstraintHandle>())
2046   Объявляет — const int32 IslandIndex = Graph.GetIslandIndex(Graph.GetConstraintIsland(Collision));
2047   Объявляет — const int32 LevelIndex = Graph.GetConstraintLevel(IslandConstraint);
2048   Объявляет — const int32 ColorIndex = Graph.GetConstraintColor(IslandConstraint);
2049   Объявляет — const int32 OrderIndex = Graph.GetIslandArrayIndex(IslandConstraint);
2050   Объявляет — const bool bIsUsed = !Collision->GetConstraint()->AccumulatedImpulse.IsNearlyZero();
2051   Вызывает DrawGraphCollision(SpaceTransform, Collision->GetConstraint(), IslandIndex, LevelIndex, ColorIndex, OrderIndex, bIsUsed, Settings)
```

<a id="sym-1394743"></a>

## Chaos::DebugDraw::FOrderedClusterConnection::FOrderedClusterConnection

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2063 · function

```
Chaos::DebugDraw::FOrderedClusterConnection::FOrderedClusterConnection()
```

AST · строки 2063–2067

```
2064 Инициализирует — : Handle0(nullptr) , Handle1(nullptr) , Strain(0)
2067 Пустое тело функции.
```

<a id="sym-1394744"></a>

## Chaos::DebugDraw::FOrderedClusterConnection::FOrderedClusterConnection

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2069 · function

```
Chaos::DebugDraw::FOrderedClusterConnection::FOrderedClusterConnection(const FRigidClustering::FClusterHandle In0,const FRigidClustering::FClusterHandle In1,FReal InStrain)
```

AST · строки 2069–2078

```
2073 Инициализирует — : Handle0(In0) , Handle1(In1) , Strain(InStrain)
2077 Вызывает check(In0 < In1)
```

<a id="sym-1394745"></a>

## Chaos::DebugDraw::FOrderedClusterConnection::operator ==

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2079 · function

```
bool Chaos::DebugDraw::FOrderedClusterConnection::operator ==(const FOrderedClusterConnection & R) const
```

Возвращает результат Equals с аргументами R. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2079–2082

```
2081 Возвращает Equals(R)
```

<a id="sym-1394746"></a>

## Chaos::DebugDraw::FOrderedClusterConnection::Equals

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2084 · function

```
bool Chaos::DebugDraw::FOrderedClusterConnection::Equals(const FOrderedClusterConnection & R) const
```

AST · строки 2084–2087

```
2086 Возвращает Handle0 == R.Handle0 && Handle1 == R.Handle1
```

<a id="sym-1394747"></a>

## Chaos::DebugDraw::GetTypeHash

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2090 · function

```
uint32 Chaos::DebugDraw::GetTypeHash(const FOrderedClusterConnection & Object)
```

AST · строки 2090–2094

```
2092 Объявляет — uint32 Hash = FCrc::MemCrc32(&Object, sizeof(FOrderedClusterConnection));
2093 Возвращает Hash
```

<a id="sym-1394748"></a>

## Chaos::DebugDraw::DrawConnectionGraphImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2096 · function

```
void Chaos::DebugDraw::DrawConnectionGraphImpl(const FRigidClustering & Clustering,const FChaosDebugDrawSettings & Settings)
```

AST · строки 2096–2250

```
2098 Объявляет — auto GetClusterTransform = [](FPBDRigidParticleHandle* Particle) -> FTransform { auto GetClusterTransformImpl = [](FPBDRigidParticleHandle* Particle, auto& Helper)->FTransform { if (!Particle) { return FTransform{}; } if (FPBDRigidClusteredParticleHandle* Cluster = Particle->CastToClustered()) { const ClusterId& Id = Cluster->ClusterIds(); if (Id.Id) { return Cluster->ChildToParent() * Helper(Id.Id, Helper); } } return FTransform{ Particle->GetR(), Particle->GetX() }; }; return GetClusterTransformImpl(Particle, GetClusterTransformImpl); };
2123 Объявляет — auto DrawConnections = [&GetClusterTransform](TSet<FOrderedClusterConnection>& Connections, FReal MaxStrain, const FChaosDebugDrawSettings& Settings) { if (FMath::IsNearlyZero(MaxStrain)) { MaxStrain = (FReal)1; } for (auto& Connection : Connections) { FVec3 Pos0 = GetClusterTransform(Connection.Handle0).GetLocation(); FVec3 Pos1 = GetClusterTransform(Connection.Handle1).GetLocation(); const FVec3 Normal = (Pos1 - Pos0).GetSafeNormal(); const FReal Length = (Pos1 - Pos0).Size(); constexpr FReal ShrinkPercentage = 0.05; const FVec3 SkrinkVector = Normal * ShrinkPercentage * Length; Pos0 += SkrinkVector; Pos1 -= SkrinkVector; FColor Color = (Connection.Handle0->Parent() == Connection.Handle1->Parent()) ? FColor::Green : FColor::Blue; // FMath::Lerp(FColor::Green, FColor::Red, Connection.Strain / MaxStrain); DrawDebugLine(Pos0, Pos1, Color, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness); if (bChaosDebugDrawConnectionGraphShowAreas) { const FReal Radius = FMath::Sqrt(FMath::Abs(Connection.Strain / UE_PI)); // represent area as a circle const FMatrix Axes = FRotationMatrix::MakeFromX(Normal); DrawDebugCircle((Pos0 + Pos1) * 0.5, Radius, 24, Color, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness, Axes, false); } } };
2156 Объявляет — auto FindChildParticlesWithLevelOffset = [&Clustering](const FRigidClustering::FClusterHandle& Cluster) { FRigidClustering::FRigidHandleArray Children; TQueue<TPair<FRigidClustering::FClusterHandle, int32>> Process; Process.Enqueue({ Cluster, 0 }); TPair<FRigidClustering::FClusterHandle, int32> Next; while (Process.Dequeue(Next)) { if (const FRigidClustering::FRigidHandleArray* CurrentChildren = Clustering.GetChildrenMap().Find(Next.Key)) { if (Next.Value == ChaosConnectionGraphDrawLevelOffset) { Children.Append(*CurrentChildren); } else { for (FPBDRigidParticleHandle* Child : *CurrentChildren) { if (FPBDRigidClusteredParticleHandle* ClusteredChild = Child->CastToClustered()) { Process.Enqueue({ClusteredChild, Next.Value + 1}); } } } } } return Children; };
2188 Объявляет — auto VisitEveryConnectionToDraw = [&Clustering, &FindChildParticlesWithLevelOffset](auto&& Lambda) { for (const TPair<FRigidClustering::FClusterHandle, FRigidClustering::FRigidHandleArray>& ActiveCluster : Clustering.GetChildrenMap()) { if (!ActiveCluster.Key->Disabled()) { for (const FRigidClustering::FRigidHandle& Rigid : FindChildParticlesWithLevelOffset(ActiveCluster.Key)) { if (const FRigidClustering::FClusterHandle& Child = Rigid->CastToClustered()) { Lambda(Child); } } } } };
2206 Объявляет — FRealSingle MaxStrain = TNumericLimits<FRealSingle>::Lowest();
2207 Объявляет — int32 NumConnections = 0;
2208 Объявляет — const TArrayCollectionArray<FRealSingle>& Strain = Clustering.GetStrainArray();
2210 Вызывает VisitEveryConnectionToDraw( [&MaxStrain, &NumConnections](const FRigidClustering::FClusterHandle& Child) { MaxStrain = FMath::Max(MaxStrain, Child->GetInternalStrains()); ++NumConnections; } )
2218 Если (NumConnections)
2220   Объявляет — TSet<FOrderedClusterConnection> Connections;
2221   Вызывает Connections.Reserve(NumConnections)
2223   Вызывает VisitEveryConnectionToDraw( [&Settings, &Connections, &GetClusterTransform](const FRigidClustering::FClusterHandle& Child) { FColor PointColor = Settings.ShapesColorsPerState.GetColorFromState(Child->ObjectState(), ParticleIsOneWayInteraction(Child)); if (Child->IsAnchored()) { PointColor = Settings.ShapesColorsPerState.KinematicColor; } DrawDebugPoint(GetClusterTransform(Child).GetLocation(), PointColor, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness * 10); if (bChaosDebugDrawConnectionGraphShowInternalStrains) { DrawDebugString(Child->GetX(), FString::Printf(TEXT("%.1f"), Child->GetInternalStrains()), nullptr, FColor::White, UE_KINDA_SMALL_NUMBER, false, 1.0); } const FConnectivityEdgeArray& Edges = Child->ConnectivityEdges(); for (const TConnectivityEdge<FReal>& Edge : Edges) { const FRigidClustering::FRigidHandle A = (Child < Edge.Sibling) ? Child : Edge.Sibling; const FRigidClustering::FRigidHandle B = (Child < Edge.Sibling) ? Edge.Sibling : Child; Connections.Add(FOrderedClusterConnection(A->CastToClustered(), B->CastToClustered(), Edge.Strain)); } } )
2248   Вызывает DrawConnections(Connections, MaxStrain, Settings)
```

<a id="sym-1394749"></a>

## Chaos::DebugDraw::DrawConnectionGraphImpl::__anone048098d0802

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2099 · function

```
FTransform Chaos::DebugDraw::DrawConnectionGraphImpl::__anone048098d0802(FPBDRigidParticleHandle* Particle)
```

Лямбда AST · строки 2099–2120

```
2098 Захват лямбды — []
2100 Объявляет — auto GetClusterTransformImpl = [](FPBDRigidParticleHandle* Particle, auto& Helper)->FTransform { if (!Particle) { return FTransform{}; } if (FPBDRigidClusteredParticleHandle* Cluster = Particle->CastToClustered()) { const ClusterId& Id = Cluster->ClusterIds(); if (Id.Id) { return Cluster->ChildToParent() * Helper(Id.Id, Helper); } } return FTransform{ Particle->GetR(), Particle->GetX() }; };
2119 Возвращает GetClusterTransformImpl(Particle, GetClusterTransformImpl)
```

<a id="sym-1394750"></a>

## Chaos::DebugDraw::DrawConnectionGraphImpl::__anone048098d0802::__anone048098d0902

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2101 · function

```
FTransform Chaos::DebugDraw::DrawConnectionGraphImpl::__anone048098d0802::__anone048098d0902(FPBDRigidParticleHandle* Particle, auto& Helper)
```

Лямбда AST · строки 2101–2117

```
2100 Захват лямбды — []
2102 Если (!Particle)
2104   Возвращает FTransform{}
2107 Если (FPBDRigidClusteredParticleHandle* Cluster = Particle->CastToClustered())
2109   Объявляет — const ClusterId& Id = Cluster->ClusterIds();
2110   Если (Id.Id)
2112     Возвращает Cluster->ChildToParent() * Helper(Id.Id, Helper)
2116 Возвращает FTransform{ Particle->GetR(), Particle->GetX() }
```

<a id="sym-1394751"></a>

## Chaos::DebugDraw::DrawConnectionGraphImpl::__anone048098d0a02

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2124 · function

```
Chaos::DebugDraw::DrawConnectionGraphImpl::__anone048098d0a02(TSet<FOrderedClusterConnection>& Connections, FReal MaxStrain, const FChaosDebugDrawSettings& Settings)
```

Лямбда AST · строки 2124–2154

```
2123 Захват лямбды — [&GetClusterTransform]
2125 Если (FMath::IsNearlyZero(MaxStrain))
2127   Записывает в MaxStrain значение (FReal)1
2130 Перебор — for (auto& Connection : Connections)
2132   Объявляет — FVec3 Pos0 = GetClusterTransform(Connection.Handle0).GetLocation();
2133   Объявляет — FVec3 Pos1 = GetClusterTransform(Connection.Handle1).GetLocation();
2134   Объявляет — const FVec3 Normal = (Pos1 - Pos0).GetSafeNormal();
2135   Объявляет — const FReal Length = (Pos1 - Pos0).Size();
2136   Объявляет — constexpr FReal ShrinkPercentage = 0.05;
2137   Объявляет — const FVec3 SkrinkVector = Normal * ShrinkPercentage * Length;
2138   Обновляет Pos0 операцией += с SkrinkVector
2139   Обновляет Pos1 операцией -= с SkrinkVector
2141   Объявляет — FColor Color = (Connection.Handle0->Parent() == Connection.Handle1->Parent()) ? FColor::Green : FColor::Blue;
2143   Вызывает DrawDebugLine(Pos0, Pos1, Color, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness)
2145   Если (bChaosDebugDrawConnectionGraphShowAreas)
2147     Объявляет — const FReal Radius = FMath::Sqrt(FMath::Abs(Connection.Strain / UE_PI));
2148     Объявляет — const FMatrix Axes = FRotationMatrix::MakeFromX(Normal);
2149     Вызывает DrawDebugCircle((Pos0 + Pos1) * 0.5, Radius, 24, Color, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness, Axes, false)
```

<a id="sym-1394752"></a>

## Chaos::DebugDraw::DrawConnectionGraphImpl::__anone048098d0b02

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2157 · function

```
Chaos::DebugDraw::DrawConnectionGraphImpl::__anone048098d0b02(const FRigidClustering::FClusterHandle& Cluster)
```

Лямбда AST · строки 2157–2186

```
2156 Захват лямбды — [&Clustering]
2158 Объявляет — FRigidClustering::FRigidHandleArray Children;
2160 Объявляет — TQueue<TPair<FRigidClustering::FClusterHandle, int32>> Process;
2161 Вызывает Process.Enqueue({ Cluster, 0 })
2163 Объявляет — TPair<FRigidClustering::FClusterHandle, int32> Next;
2164 Цикл с условием — while (Process.Dequeue(Next))
2166   Если (const FRigidClustering::FRigidHandleArray* CurrentChildren = Clustering.GetChildrenMap().Find(Next.Key))
2168     Если (Next.Value == ChaosConnectionGraphDrawLevelOffset)
2170       Вызывает Children.Append(*CurrentChildren)
2172     Иначе
2174       Перебор — for (FPBDRigidParticleHandle* Child : *CurrentChildren)
2176         Если (FPBDRigidClusteredParticleHandle* ClusteredChild = Child->CastToClustered())
2178           Вызывает Process.Enqueue({ClusteredChild, Next.Value + 1})
2185 Возвращает Children
```

<a id="sym-1394753"></a>

## Chaos::DebugDraw::DrawConnectionGraphImpl::__anone048098d0c02

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2189 · function

```
Chaos::DebugDraw::DrawConnectionGraphImpl::__anone048098d0c02(auto&& Lambda)
```

Лямбда AST · строки 2189–2203

```
2188 Захват лямбды — [&Clustering, &FindChildParticlesWithLevelOffset]
2190 Перебор — for (const TPair<FRigidClustering::FClusterHandle, FRigidClustering::FRigidHandleArray>& ActiveCluster : Clustering.GetChildrenMap())
2192   Если (!ActiveCluster.Key->Disabled())
2194     Перебор — for (const FRigidClustering::FRigidHandle& Rigid : FindChildParticlesWithLevelOffset(ActiveCluster.Key))
2196       Если (const FRigidClustering::FClusterHandle& Child = Rigid->CastToClustered())
2198         Вызывает Lambda(Child)
```

<a id="sym-1394754"></a>

## Chaos::DebugDraw::DrawConnectionGraphImpl::__anone048098d0d02

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2212 · function

```
Chaos::DebugDraw::DrawConnectionGraphImpl::__anone048098d0d02(const FRigidClustering::FClusterHandle& Child)
```

Лямбда AST · строки 2212–2215

```
2211 Захват лямбды — [&MaxStrain, &NumConnections]
2213 Записывает в MaxStrain значение FMath::Max(MaxStrain, Child->GetInternalStrains())
2214 Операция — ++NumConnections
```

<a id="sym-1394755"></a>

## Chaos::DebugDraw::DrawConnectionGraphImpl::__anone048098d0e02

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2225 · function

```
Chaos::DebugDraw::DrawConnectionGraphImpl::__anone048098d0e02(const FRigidClustering::FClusterHandle& Child)
```

Лямбда AST · строки 2225–2245

```
2224 Захват лямбды — [&Settings, &Connections, &GetClusterTransform]
2226 Объявляет — FColor PointColor = Settings.ShapesColorsPerState.GetColorFromState(Child->ObjectState(), ParticleIsOneWayInteraction(Child));
2227 Если (Child->IsAnchored())
2229   Записывает в PointColor значение Settings.ShapesColorsPerState.KinematicColor
2231 Вызывает DrawDebugPoint(GetClusterTransform(Child).GetLocation(), PointColor, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness * 10)
2233 Если (bChaosDebugDrawConnectionGraphShowInternalStrains)
2235   Вызывает DrawDebugString(Child->GetX(), FString::Printf(TEXT("%.1f"), Child->GetInternalStrains()), nullptr, FColor::White, UE_KINDA_SMALL_NUMBER, false, 1.0)
2238 Объявляет — const FConnectivityEdgeArray& Edges = Child->ConnectivityEdges();
2239 Перебор — for (const TConnectivityEdge<FReal>& Edge : Edges)
2241   Объявляет — const FRigidClustering::FRigidHandle A = (Child < Edge.Sibling) ? Child : Edge.Sibling;
2242   Объявляет — const FRigidClustering::FRigidHandle B = (Child < Edge.Sibling) ? Edge.Sibling : Child;
2243   Вызывает Connections.Add(FOrderedClusterConnection(A->CastToClustered(), B->CastToClustered(), Edge.Strain))
```

<a id="sym-1394756"></a>

## Chaos::DebugDraw::DrawSuspensionConstraintsImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2252 · function

```
void Chaos::DebugDraw::DrawSuspensionConstraintsImpl(const FRigidTransform3 & SpaceTransform,const FPBDSuspensionConstraints & Constraints,int32 ConstraintIndex,const FChaosDebugDrawSettings & Settings)
```

AST · строки 2252–2309

```
2254 Объявляет — FConstGenericParticleHandle Particle = Constraints.GetConstrainedParticles(ConstraintIndex)[0];
2255 Объявляет — const FPBDSuspensionSettings& ConstraintSettings = Constraints.GetSettings(ConstraintIndex);
2256 Объявляет — const FPBDSuspensionResults& ConstraintResults = Constraints.GetResults(ConstraintIndex);
2258 Если (!ConstraintSettings.Enabled)
2260   Завершает вызов без значения
2263 Объявляет — const FVec3& PLocal = Constraints.GetConstraintPosition(ConstraintIndex);
2264 Объявляет — const FRigidTransform3 ParticleTransform = Particle->GetTransformPQ();
2266 Объявляет — const FVec3 PWorld = ParticleTransform.TransformPosition(PLocal);
2267 Объявляет — const FVec3 AxisWorld = ParticleTransform.TransformVector(ConstraintSettings.Axis);
2268 Объявляет — const FReal AxisLen = ConstraintResults.Length;
2269 Объявляет — const FVec3 PushOutWorld = ConstraintResults.NetPushOut;
2270 Объявляет — const FVec3 HardStopPushOutWorld = ConstraintResults.HardStopNetPushOut;
2271 Объявляет — const FVec3 HardStopImpulseWorld = ConstraintResults.HardStopNetImpulse;
2273 Вызывает DrawDebugLine( SpaceTransform.TransformPosition(PWorld), SpaceTransform.TransformPosition(PWorld + AxisLen * AxisWorld), FColor::Green, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness)
2278 Если (Settings.PushOutScale > 0)
2281   Объявляет — const FReal SpringPushOutLen = PushOutWorld.Size();
2282   Объявляет — const FReal HardStopPushOutLen = HardStopPushOutWorld.Size();
2283   Объявляет — const FRealSingle SpringWidthScale = (SpringPushOutLen > HardStopPushOutLen) ? FRealSingle(1) : FRealSingle(2);
2284   Объявляет — const FRealSingle HardStopWidthScale = (SpringPushOutLen > HardStopPushOutLen) ? FRealSingle(2) : FRealSingle(1);
2286   Объявляет — const FColor HardStopPushOutColor = FColor(0, 200, 100);
2287   Объявляет — const FColor SpringPushOutColor = FColor(0, 200, 0);
2289   Вызывает DrawDebugLine( SpaceTransform.TransformPosition(PWorld), SpaceTransform.TransformPosition(PWorld + Settings.PushOutScale * PushOutWorld), SpringPushOutColor, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), SpringWidthScale * Settings.LineThickness)
2294   Вызывает DrawDebugLine( SpaceTransform.TransformPosition(PWorld), SpaceTransform.TransformPosition(PWorld + Settings.PushOutScale * HardStopPushOutWorld), HardStopPushOutColor, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), HardStopWidthScale * Settings.LineThickness)
2300 Если (Settings.ImpulseScale > 0)
2302   Объявляет — const FColor HardStopImpulseColor = FColor(200, 200, 0);
2304   Вызывает DrawDebugLine( SpaceTransform.TransformPosition(PWorld), SpaceTransform.TransformPosition(PWorld + Settings.PushOutScale * HardStopImpulseWorld), HardStopImpulseColor, false, UE_KINDA_SMALL_NUMBER, uint8(Settings.DrawPriority), Settings.LineThickness * FRealSingle(0.5))
```

<a id="sym-1394757"></a>

## Chaos::DebugDraw::DrawParticleShapes

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2311 · function

```
void Chaos::DebugDraw::DrawParticleShapes(const FRigidTransform3 & SpaceTransform,const TParticleView<FGeometryParticles> & ParticlesView,FReal ColorScale,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2311–2322

```
2313 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2315   Объявляет — const FChaosDebugDrawSettings& DebugDrawSettings = GetChaosDebugDrawSettings(Settings);
2316   Перебор — for (auto& Particle : ParticlesView)
2318     Объявляет — const FColor Color = GetParticleShapeDefaultColor(Particle.Handle(), DebugDrawSettings);
2319     Вызывает DrawParticleShapesImpl(SpaceTransform, GetHandleHelper(&Particle), FConstGenericParticleHandle(Particle.Handle())->GetTransformPQ(), Color, DebugDrawSettings)
```

<a id="sym-1394758"></a>

## Chaos::DebugDraw::DrawParticleShapes

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2324 · function

```
void Chaos::DebugDraw::DrawParticleShapes(const FRigidTransform3 & SpaceTransform,const TParticleView<FKinematicGeometryParticles> & ParticlesView,FReal ColorScale,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2324–2335

```
2326 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2328   Объявляет — const FChaosDebugDrawSettings& DebugDrawSettings = GetChaosDebugDrawSettings(Settings);
2329   Перебор — for (auto& Particle : ParticlesView)
2331     Объявляет — const FColor Color = GetParticleShapeDefaultColor(Particle.Handle(), DebugDrawSettings);
2332     Вызывает DrawParticleShapesImpl(SpaceTransform, GetHandleHelper(&Particle), FConstGenericParticleHandle(Particle.Handle())->GetTransformPQ(), Color, DebugDrawSettings)
```

<a id="sym-1394759"></a>

## Chaos::DebugDraw::DrawParticleShapes

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2337 · function

```
void Chaos::DebugDraw::DrawParticleShapes(const FRigidTransform3 & SpaceTransform,const TParticleView<FPBDRigidParticles> & ParticlesView,FReal ColorScale,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2337–2348

```
2339 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2341   Объявляет — const FChaosDebugDrawSettings& DebugDrawSettings = GetChaosDebugDrawSettings(Settings);
2342   Перебор — for (auto& Particle : ParticlesView)
2344     Объявляет — const FColor Color = GetParticleShapeDefaultColor(Particle.Handle(), DebugDrawSettings);
2345     Вызывает DrawParticleShapesImpl(SpaceTransform, GetHandleHelper(&Particle), FConstGenericParticleHandle(Particle.Handle())->GetTransformPQ(), Color, DebugDrawSettings)
```

<a id="sym-1394760"></a>

## Chaos::DebugDraw::DrawParticleShapes

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2350 · function

```
void Chaos::DebugDraw::DrawParticleShapes(const FRigidTransform3 & SpaceTransform,const FGeometryParticleHandle * Particle,const FRigidTransform3 & ParticleTransform,const FColor & Color,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2350–2356

```
2352 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2354   Вызывает DrawParticleShapesImpl(SpaceTransform, Particle, ParticleTransform, Color, GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394761"></a>

## Chaos::DebugDraw::DrawParticleShapes

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2358 · function

```
void Chaos::DebugDraw::DrawParticleShapes(const FRigidTransform3 & SpaceTransform,const FGeometryParticleHandle * Particle,const FColor & Color,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2358–2364

```
2360 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2362   Вызывает DrawParticleShapesImpl(SpaceTransform, Particle, FConstGenericParticleHandle(Particle)->GetTransformPQ(), Color, GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394762"></a>

## Chaos::DebugDraw::DrawParticleShapes

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2366 · function

```
void Chaos::DebugDraw::DrawParticleShapes(const FRigidTransform3 & SpaceTransform,const FGeometryParticle * Particle,const FColor & Color,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2366–2372

```
2368 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2370   Вызывает DrawParticleShapesImpl(SpaceTransform, Particle->Handle(), FConstGenericParticleHandle(Particle->Handle())->GetTransformPQ(), Color, GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394763"></a>

## Chaos::DebugDraw::DrawParticleBVH

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2374 · function

```
void Chaos::DebugDraw::DrawParticleBVH(const FRigidTransform3 & SpaceTransform,const FGeometryParticleHandle * Particle,const FColor & Color,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2374–2380

```
2376 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2378   Вызывает DrawParticleBVHImpl(SpaceTransform, Particle, Color, GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394764"></a>

## Chaos::DebugDraw::DrawParticleBounds

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2382 · function

```
void Chaos::DebugDraw::DrawParticleBounds(const FRigidTransform3 & SpaceTransform,const TParticleView<FGeometryParticles> & ParticlesView,const FReal Dt,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2382–2391

```
2384 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2386   Перебор — for (auto& Particle : ParticlesView)
2388     Вызывает DrawParticleBoundsImpl(SpaceTransform, GetHandleHelper(&Particle), Dt, GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394765"></a>

## Chaos::DebugDraw::DrawParticleBounds

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2393 · function

```
void Chaos::DebugDraw::DrawParticleBounds(const FRigidTransform3 & SpaceTransform,const TParticleView<FKinematicGeometryParticles> & ParticlesView,const FReal Dt,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2393–2402

```
2395 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2397   Перебор — for (auto& Particle : ParticlesView)
2399     Вызывает DrawParticleBoundsImpl(SpaceTransform, GetHandleHelper(&Particle), Dt, GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394766"></a>

## Chaos::DebugDraw::DrawParticleBounds

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2404 · function

```
void Chaos::DebugDraw::DrawParticleBounds(const FRigidTransform3 & SpaceTransform,const TParticleView<FPBDRigidParticles> & ParticlesView,const FReal Dt,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2404–2413

```
2406 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2408   Перебор — for (auto& Particle : ParticlesView)
2410     Вызывает DrawParticleBoundsImpl(SpaceTransform, GetHandleHelper(&Particle), Dt, GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394767"></a>

## Chaos::DebugDraw::DrawParticleTransforms

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2415 · function

```
void Chaos::DebugDraw::DrawParticleTransforms(const FRigidTransform3 & SpaceTransform,const TParticleView<FGeometryParticles> & ParticlesView,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2415–2425

```
2417 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2419   Объявляет — int32 Index = 0;
2420   Перебор — for (auto& Particle : ParticlesView)
2422     Вызывает DrawParticleTransformImpl(SpaceTransform, GetHandleHelper(&Particle), Index++, 1.0f, GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394768"></a>

## Chaos::DebugDraw::DrawParticleTransforms

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2427 · function

```
void Chaos::DebugDraw::DrawParticleTransforms(const FRigidTransform3 & SpaceTransform,const TParticleView<FKinematicGeometryParticles> & ParticlesView,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2427–2437

```
2429 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2431   Объявляет — int32 Index = 0;
2432   Перебор — for (auto& Particle : ParticlesView)
2434     Вызывает DrawParticleTransformImpl(SpaceTransform, GetHandleHelper(&Particle), Index++, 1.0f, GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394769"></a>

## Chaos::DebugDraw::DrawParticleTransforms

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2439 · function

```
void Chaos::DebugDraw::DrawParticleTransforms(const FRigidTransform3 & SpaceTransform,const TParticleView<FPBDRigidParticles> & ParticlesView,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2439–2449

```
2441 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2443   Объявляет — int32 Index = 0;
2444   Перебор — for (auto& Particle : ParticlesView)
2446     Вызывает DrawParticleTransformImpl(SpaceTransform, GetHandleHelper(&Particle), Index++, 1.0f, GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394770"></a>

## Chaos::DebugDraw::DrawParticleCollisions

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2451 · function

```
void Chaos::DebugDraw::DrawParticleCollisions(const FRigidTransform3 & SpaceTransform,const FGeometryParticleHandle * Particle,const FPBDCollisionConstraints & Collisions,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2451–2469

```
2453 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2455   Перебор — for (const Chaos::FPBDCollisionConstraintHandle * ConstraintHandle : Collisions.GetConstConstraintHandles())
2457     Если (ConstraintHandle == nullptr)
2459       Переходит к следующей итерации — continue;
2462     Объявляет — TVec2<const FGeometryParticleHandle*> ConstrainedParticles = ConstraintHandle->GetConstrainedParticles();
2463     Если ((ConstrainedParticles[0] == Particle) || (ConstrainedParticles[1] == Particle))
2465       Вызывает DrawCollisionImpl(SpaceTransform, ConstraintHandle, 1.0f, 0.0f, GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394771"></a>

## Chaos::DebugDraw::DrawCollision

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2471 · function

```
void Chaos::DebugDraw::DrawCollision(const FRigidTransform3 & SpaceTransform,const FPBDCollisionConstraint & Collision,FRealSingle ColorScale,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2471–2477

```
2473 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2475   Вызывает DrawCollisionImpl(SpaceTransform, Collision, ColorScale, ChaosDebugDrawCollisionDuration, GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394772"></a>

## Chaos::DebugDraw::DrawCollisions

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2479 · function

```
void Chaos::DebugDraw::DrawCollisions(const FRigidTransform3 & SpaceTransform,const FPBDCollisionConstraints & Collisions,FRealSingle ColorScale,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2479–2488

```
2481 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2483   Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < Collisions.NumConstraints(); ++ConstraintIndex)
2485     Вызывает DrawCollisionImpl(SpaceTransform, Collisions.GetConstraint(ConstraintIndex), ColorScale, ChaosDebugDrawCollisionDuration, GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394773"></a>

## Chaos::DebugDraw::DrawCollisions

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2490 · function

```
void Chaos::DebugDraw::DrawCollisions(const FRigidTransform3 & SpaceTransform,const Private::FCollisionConstraintAllocator & CollisionAllocator,FRealSingle ColorScale,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2490–2501

```
2492 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2494   Вызывает CollisionAllocator.VisitConstCollisions( [&](const FPBDCollisionConstraint& Collision) { DrawCollisionImpl(SpaceTransform, &Collision, ColorScale, ChaosDebugDrawCollisionDuration, GetChaosDebugDrawSettings(Settings)); return ECollisionVisitorResult::Continue; }, ECollisionVisitorFlags::VisitAllCurrent)
```

<a id="sym-1394774"></a>

## Chaos::DebugDraw::DrawCollisions::__anone048098d0f02

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2496 · function

```
Chaos::DebugDraw::DrawCollisions::__anone048098d0f02(const FPBDCollisionConstraint& Collision)
```

Лямбда AST · строки 2496–2499

```
2495 Захват лямбды — [&]
2497 Вызывает DrawCollisionImpl(SpaceTransform, &Collision, ColorScale, ChaosDebugDrawCollisionDuration, GetChaosDebugDrawSettings(Settings))
2498 Возвращает ECollisionVisitorResult::Continue
```

<a id="sym-1394775"></a>

## Chaos::DebugDraw::DrawParticleMass

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2503 · function

```
void Chaos::DebugDraw::DrawParticleMass(const FRigidTransform3 & SpaceTransform,const TParticleView<FKinematicGeometryParticles> & ParticlesView,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2503–2512

```
2505 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2507   Перебор — for (auto& Particle : ParticlesView)
2509     Вызывает DrawParticleMassImpl(SpaceTransform, GetHandleHelper(&Particle), GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394776"></a>

## Chaos::DebugDraw::DrawParticleMass

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2514 · function

```
void Chaos::DebugDraw::DrawParticleMass(const FRigidTransform3 & SpaceTransform,const TParticleView<FPBDRigidParticles> & ParticlesView,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2514–2523

```
2516 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2518   Перебор — for (auto& Particle : ParticlesView)
2520     Вызывает DrawParticleMassImpl(SpaceTransform, GetHandleHelper(&Particle), GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394777"></a>

## Chaos::DebugDraw::DrawParticleDensity

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2525 · function

```
void Chaos::DebugDraw::DrawParticleDensity(const FRigidTransform3 & SpaceTransform,const TParticleView<FKinematicGeometryParticles> & ParticlesView,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2525–2534

```
2527 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2529   Перебор — for (auto& Particle : ParticlesView)
2531     Вызывает DrawParticleDensityImpl(SpaceTransform, GetHandleHelper(&Particle), GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394778"></a>

## Chaos::DebugDraw::DrawParticleDensity

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2536 · function

```
void Chaos::DebugDraw::DrawParticleDensity(const FRigidTransform3 & SpaceTransform,const TParticleView<FPBDRigidParticles> & ParticlesView,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2536–2545

```
2538 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2540   Перебор — for (auto& Particle : ParticlesView)
2542     Вызывает DrawParticleDensityImpl(SpaceTransform, GetHandleHelper(&Particle), GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394779"></a>

## Chaos::DebugDraw::DrawJointConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2547 · function

```
void Chaos::DebugDraw::DrawJointConstraints(const FRigidTransform3 & SpaceTransform,const TArray<FPBDJointConstraintHandle * > & ConstraintHandles,Chaos::FRealSingle ColorScale,const FChaosDebugDrawJointFeatures & FeatureMask,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2547–2556

```
2549 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2551   Перебор — for (const FPBDJointConstraintHandle* ConstraintHandle : ConstraintHandles)
2553     Вызывает DrawJointConstraintImpl(SpaceTransform, ConstraintHandle, ColorScale, FeatureMask, GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394780"></a>

## Chaos::DebugDraw::DrawJointConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2558 · function

```
void Chaos::DebugDraw::DrawJointConstraints(const FRigidTransform3 & SpaceTransform,const FPBDJointConstraints & Constraints,Chaos::FRealSingle ColorScale,const FChaosDebugDrawJointFeatures & FeatureMask,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2558–2567

```
2560 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2562   Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < Constraints.NumConstraints(); ++ConstraintIndex)
2564     Вызывает DrawJointConstraintImpl(SpaceTransform, Constraints.GetConstraintHandle(ConstraintIndex), ColorScale, FeatureMask, GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394781"></a>

## Chaos::DebugDraw::DrawSimulationSpace

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2569 · function

```
void Chaos::DebugDraw::DrawSimulationSpace(const FTransform & SpaceTransform,const FSimulationSpace & SimSpace,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2569–2575

```
2571 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2573   Вызывает DrawSimulationSpaceImpl(SpaceTransform, SimSpace, GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394782"></a>

## Chaos::DebugDraw::DrawConstraintGraph

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2577 · function

```
void Chaos::DebugDraw::DrawConstraintGraph(const FRigidTransform3 & SpaceTransform,const Private::FPBDIslandManager & Graph,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2577–2583

```
2579 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2581   Вызывает DrawConstraintGraphImpl(SpaceTransform, Graph, GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394783"></a>

## Chaos::DebugDraw::DrawConnectionGraph

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2585 · function

```
void Chaos::DebugDraw::DrawConnectionGraph(const FRigidClustering & Clustering,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2585–2591

```
2587 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2589   Вызывает DrawConnectionGraphImpl(Clustering, GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394784"></a>

## Chaos::DebugDraw::DrawCollidingShapes

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2593 · function

```
void Chaos::DebugDraw::DrawCollidingShapes(const FRigidTransform3 & SpaceTransform,const FPBDCollisionConstraints & Collisions,FRealSingle ColorScale,const FRealSingle Duration,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2593–2599

```
2595 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2597   Вызывает DrawCollidingShapesImpl(SpaceTransform, Collisions, ColorScale, Duration, GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394785"></a>

## Chaos::DebugDraw::DrawCollidingShapes

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2601 · function

```
void Chaos::DebugDraw::DrawCollidingShapes(const FRigidTransform3 & SpaceTransform,const FPBDCollisionConstraint & Collision,FRealSingle ColorScale,const FRealSingle Duration,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2601–2607

```
2603 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2605   Вызывает DrawCollidingShapesImpl(SpaceTransform, Collision, ColorScale, Duration, GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394786"></a>

## Chaos::DebugDraw::FSpatialDebugDrawInterface::FSpatialDebugDrawInterface

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2612 · function

```
Chaos::DebugDraw::FSpatialDebugDrawInterface::FSpatialDebugDrawInterface(const FChaosDebugDrawSettings & InSettings)
```

AST · строки 2612–2614

```
2613 Инициализирует — : Settings(InSettings)
2614 Пустое тело функции.
```

<a id="sym-1394787"></a>

## Chaos::DebugDraw::FSpatialDebugDrawInterface::~FSpatialDebugDrawInterface

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2616 · prototype

```
Chaos::DebugDraw::FSpatialDebugDrawInterface::~FSpatialDebugDrawInterface()
```

Явное объявление · строки 2616–2616

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1394788"></a>

## Chaos::DebugDraw::FSpatialDebugDrawInterface::Box

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2618 · function

```
void Chaos::DebugDraw::FSpatialDebugDrawInterface::Box(const FAABB3 & InBox,const TVec3<FReal> & InLinearColor,float InThickness)
```

AST · строки 2618–2621

```
2620 Вызывает DrawDebugBox(InBox.Center(), InBox.Extents() * FReal(0.5), FQuat::Identity, FLinearColor(InLinearColor).ToFColor(false), false, -1.f, uint8(Settings.DrawPriority), InThickness)
```

<a id="sym-1394789"></a>

## Chaos::DebugDraw::FSpatialDebugDrawInterface::Line

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2623 · function

```
void Chaos::DebugDraw::FSpatialDebugDrawInterface::Line(const TVec3<FReal> & InBegin,const TVec3<FReal> & InEnd,const TVec3<FReal> & InLinearColor,float InThickness)
```

AST · строки 2623–2626

```
2625 Вызывает DrawDebugLine(InBegin, InEnd, FLinearColor(InLinearColor).ToFColor(false), false, -1.f, uint8(Settings.DrawPriority), InThickness)
```

<a id="sym-1394790"></a>

## Chaos::DebugDraw::DrawSpatialAccelerationStructure

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2631 · function

```
void Chaos::DebugDraw::DrawSpatialAccelerationStructure(const ISpatialAcceleration<FAccelerationStructureHandle,FReal,3> & InSpatialAccelerationStructure,const FChaosDebugDrawSettings * InSettings)
```

AST · строки 2631–2637

```
2633 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2634   Объявляет — FSpatialDebugDrawInterface DebugDrawInterface(GetChaosDebugDrawSettings(InSettings));
2635   Вызывает InSpatialAccelerationStructure.DebugDraw(&DebugDrawInterface)
```

<a id="sym-1394791"></a>

## Chaos::DebugDraw::DrawSuspensionConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2639 · function

```
void Chaos::DebugDraw::DrawSuspensionConstraints(const FRigidTransform3 & SpaceTransform,const FPBDSuspensionConstraints & Constraints,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2639–2648

```
2641 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2643   Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < Constraints.NumConstraints(); ++ConstraintIndex)
2645     Вызывает DrawSuspensionConstraintsImpl(SpaceTransform, Constraints, ConstraintIndex, GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394792"></a>

## Chaos::DebugDraw::DrawCharacterGroundConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2650 · function

```
void Chaos::DebugDraw::DrawCharacterGroundConstraints(const FRigidTransform3 & SpaceTransform,const FCharacterGroundConstraintContainer & Constraints,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2650–2659

```
2652 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2654   Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < Constraints.NumConstraints(); ++ConstraintIndex)
2656     Вызывает DrawCharacterGroundConstraintImpl(SpaceTransform, Constraints.GetConstraint(ConstraintIndex), GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394793"></a>

## Chaos::DebugDraw::DrawCCDCollisionImpulse

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2661 · function

```
void Chaos::DebugDraw::DrawCCDCollisionImpulse(const FRigidTransform3 & SpaceTransform,const FCCDConstraint & CCDConstraint,const int32 ManifoldPointIndex,const FVec3 & Impulse,const FChaosDebugDrawSettings * Settings)
```

AST · строки 2661–2667

```
2663 Если (FDebugDrawQueue::IsDebugDrawingEnabled())
2665   Вызывает DrawCCDCollisionImpulseImpl(SpaceTransform, CCDConstraint, ManifoldPointIndex, Impulse, GetChaosDebugDrawSettings(Settings))
```

<a id="sym-1394794"></a>

## Chaos::DebugDraw::DrawCCDAxisThreshold

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2669 · function

```
void Chaos::DebugDraw::DrawCCDAxisThreshold(const FVec3 & X,const FVec3 & AxisThreshold,const FVec3 & DeltaX,const FQuat & R)
```

AST · строки 2669–2733

```
2673 Объявляет — FVec3 AbsLocalDelta, AxisThresholdScaled, AxisThresholdDiff;
2674 Объявляет — const bool bEnableCCD = FCCDHelpers::DeltaExceedsThreshold( AxisThreshold, DeltaX, R, AbsLocalDelta, AxisThresholdScaled, AxisThresholdDiff);
2676 Объявляет — const FVector AxisPercents = AbsLocalDelta / AxisThresholdScaled;
2679 Объявляет — const FColor BoundsColor = bEnableCCD ? FColor::Orange : FColor::Cyan;
2680 Объявляет — const FColor DeltaColor = FColor::Red;
2681 Объявляет — const float ArrowSize = 20.f;
2682 Объявляет — const FString AxisStrings[] = { FString("X"), FString("Y"), FString("Z") };
2683 Объявляет — const float AxisThickness = 4.f;
2684 Объявляет — const float DeltaThickness = 2.f;
2685 Объявляет — const float BoundsThickness = 2.f;
2687 Объявляет — const auto DrawAxis = [&](const int32 AxisIndex) { const bool bAxisEnableCCD = AxisThresholdDiff[AxisIndex] > 0.f; const FColor AxisColor = bEnableCCD ? FColor::Orange : FColor::Cyan; FVector AxisLocalExtent = FVector::ZeroVector; FVector AxisLocalDelta = FVector::ZeroVector; AxisLocalExtent[AxisIndex] = AxisThresholdScaled[AxisIndex]; AxisLocalDelta[AxisIndex] = AbsLocalDelta[AxisIndex]; const FVector AxisExtent = R.RotateVector(AxisLocalExtent); const FVector AxisDelta = R.RotateVector(AxisLocalDelta); DrawDebugDirectionalArrow(X, X + AxisExtent, ArrowSize, AxisColor, false, -1.f, -1, AxisThickness); DrawDebugDirectionalArrow(X, X + AxisDelta, ArrowSize, DeltaColor, false, -1.f, -1, DeltaThickness); DrawDebugString(X + AxisExtent, FString::Printf(TEXT("%s: %.2f%%"), *AxisStrings[AxisIndex], AxisPercents[AxisIndex] * 100.f), nullptr, AxisColor, -1.f, true, 1.f); };
2703 Объявляет — const auto MaxIndex = [](const FVector& Vec) { return Vec[0] > Vec[1] ? (Vec[0] > Vec[2] ? (uint8)0 : (uint8)2) : (Vec[1] > Vec[2] ? (uint8)1 : (uint8)2); };
2711 Объявляет — const int32 AxisIndexMaxPercent = MaxIndex(AxisPercents);
2712 Вызывает DrawAxis(AxisIndexMaxPercent)
2717 Объявляет — const FVector HalfExtents = AxisThreshold * .5f;
2718 Вызывает DrawDebugBox(X, HalfExtents, R, BoundsColor, false, -1.f, -1, BoundsThickness)
2719 Вызывает DrawDebugBox(X + DeltaX, HalfExtents, R, BoundsColor, false, -1.f, -1, BoundsThickness)
2720 Объявляет — const float ScaleArray[] = { -1.f, 1.f };
2721 Цикл — for (uint8 IX = 0; IX < 2; ++IX)
2723   Цикл — for (uint8 IY = 0; IY < 2; ++IY)
2725     Цикл — for (uint8 IZ = 0; IZ < 2; ++IZ)
2727       Объявляет — const FVector LocalOffset = HalfExtents * FVector(ScaleArray[IX], ScaleArray[IY], ScaleArray[IZ]);
2728       Объявляет — const FVector Offset = R.RotateVector(LocalOffset);
2729       Вызывает DrawDebugLine(X + Offset, X + Offset + DeltaX, BoundsColor, false, -1.f, -1, BoundsThickness)
```

<a id="sym-1394795"></a>

## Chaos::DebugDraw::DrawCCDAxisThreshold::__anone048098d1002

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2688 · function

```
Chaos::DebugDraw::DrawCCDAxisThreshold::__anone048098d1002(const int32 AxisIndex)
```

Лямбда AST · строки 2688–2700

```
2687 Захват лямбды — [&]
2689 Объявляет — const bool bAxisEnableCCD = AxisThresholdDiff[AxisIndex] > 0.f;
2690 Объявляет — const FColor AxisColor = bEnableCCD ? FColor::Orange : FColor::Cyan;
2691 Объявляет — FVector AxisLocalExtent = FVector::ZeroVector;
2692 Объявляет — FVector AxisLocalDelta = FVector::ZeroVector;
2693 Записывает в AxisLocalExtent[AxisIndex] значение AxisThresholdScaled[AxisIndex]
2694 Записывает в AxisLocalDelta[AxisIndex] значение AbsLocalDelta[AxisIndex]
2695 Объявляет — const FVector AxisExtent = R.RotateVector(AxisLocalExtent);
2696 Объявляет — const FVector AxisDelta = R.RotateVector(AxisLocalDelta);
2697 Вызывает DrawDebugDirectionalArrow(X, X + AxisExtent, ArrowSize, AxisColor, false, -1.f, -1, AxisThickness)
2698 Вызывает DrawDebugDirectionalArrow(X, X + AxisDelta, ArrowSize, DeltaColor, false, -1.f, -1, DeltaThickness)
2699 Вызывает DrawDebugString(X + AxisExtent, FString::Printf(TEXT("%s: %.2f%%"), *AxisStrings[AxisIndex], AxisPercents[AxisIndex] * 100.f), nullptr, AxisColor, -1.f, true, 1.f)
```

<a id="sym-1394796"></a>

## Chaos::DebugDraw::DrawCCDAxisThreshold::__anone048098d1102

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosDebugDraw.cpp, строка 2704 · function

```
Chaos::DebugDraw::DrawCCDAxisThreshold::__anone048098d1102(const FVector& Vec)
```

Лямбда AST · строки 2704–2708

```
2703 Захват лямбды — []
2705 Возвращает Vec[0] > Vec[1] ? (Vec[0] > Vec[2] ? (uint8)0 : (uint8)2) : (Vec[1] > Vec[2] ? (uint8)1 : (uint8)2)
```

<a id="sym-1394797"></a>

## Chaos::ToString

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosLogUtil.cpp, строка 7 · function

```
FString Chaos::ToString(const EObjectStateType ObjectState)
```

AST · строки 7–25

```
9 Объявляет — static FString StateStrings[] = { TEXT("Uninitialized(0)"), TEXT("Sleeping(1)"), TEXT("Kinematic(2)"), TEXT("Static(3)"), TEXT("Dynamic(4)"), };
18 Объявляет — const bool bIsValid = ((int32)ObjectState >= 0) && ((int32)ObjectState < (int32)EObjectStateType::Count);
19 Если (ensure(bIsValid))
21   Возвращает StateStrings[(int32)ObjectState]
24 Возвращает FString::Printf(TEXT("Invalid(%d)"), (int32)ObjectState)
```

<a id="sym-1394798"></a>

## Chaos::FChaosMarshallingManager::FChaosMarshallingManager

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosMarshallingManager.cpp, строка 22 · function

```
Chaos::FChaosMarshallingManager::FChaosMarshallingManager()
```

AST · строки 22–35

```
23 Инициализирует — : ExternalTime_External(0) , ExternalTimestamp_External(0) , SimTime_External(0) , InternalStep_External(0) , ConsumerData(nullptr) , ProducerData(nullptr) , CurPullData(nullptr) , Delay(SimDelay) , HistoryLength(0)
33 Вызывает PrepareExternalQueue_External()
34 Вызывает PreparePullData()
```

<a id="sym-1394799"></a>

## Chaos::FChaosMarshallingManager::~FChaosMarshallingManager

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosMarshallingManager.cpp, строка 37 · function

```
Chaos::FChaosMarshallingManager::~FChaosMarshallingManager()
```

Передаёт управление SetHistoryLength_Internal с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает SetHistoryLength_Internal(0)
```

<a id="sym-1394800"></a>

## Chaos::FChaosMarshallingManager::FinalizePullData_Internal

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosMarshallingManager.cpp, строка 42 · function

```
void Chaos::FChaosMarshallingManager::FinalizePullData_Internal(int32 LastExternalTimestampConsumed,FReal SimStartTime,FReal DeltaTime)
```

AST · строки 42–49

```
44 Записывает в CurPullData->SolverTimestamp значение LastExternalTimestampConsumed
45 Записывает в CurPullData->ExternalStartTime значение SimStartTime
46 Записывает в CurPullData->ExternalEndTime значение SimStartTime + DeltaTime
47 Вызывает PullDataQueue.Enqueue(CurPullData)
48 Вызывает PreparePullData()
```

<a id="sym-1394801"></a>

## Chaos::FChaosMarshallingManager::PreparePullData

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosMarshallingManager.cpp, строка 51 · function

```
void Chaos::FChaosMarshallingManager::PreparePullData()
```

AST · строки 51–58

```
53 Если (!PullDataPool.Dequeue(CurPullData))
55   Объявляет — const int32 Idx = BackingPullBuffer.Add(MakeUnique<FPullPhysicsData>());
56   Записывает в CurPullData значение BackingPullBuffer[Idx].Get()
```

<a id="sym-1394802"></a>

## Chaos::FChaosMarshallingManager::PrepareExternalQueue_External

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosMarshallingManager.cpp, строка 60 · function

```
void Chaos::FChaosMarshallingManager::PrepareExternalQueue_External()
```

AST · строки 60–70

```
63 Если (!PushDataPool.Dequeue(ProducerData))
65   Вызывает BackingBuffer.Add(MakeUnique<FPushPhysicsData>())
66   Записывает в ProducerData значение BackingBuffer.Last().Get()
69 Записывает в ProducerData->StartTime значение ExternalTime_External
```

<a id="sym-1394803"></a>

## Chaos::FChaosMarshallingManager::Step_External

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosMarshallingManager.cpp, строка 72 · function

```
void Chaos::FChaosMarshallingManager::Step_External(FReal ExternalDT,const int32 NumSteps,bool bInSolverSubstepped)
```

AST · строки 72–118

```
75 Вызывает ensure(NumSteps > 0)
77 Объявляет — FPushPhysicsData* FirstStepData = nullptr;
78 Цикл — for(int32 Step = 0; Step < NumSteps; ++Step)
80   Цикл — for (int32 Idx = ProducerData->SimCallbackInputs.Num() -1; Idx >= 0; --Idx)
82     Объявляет — FSimCallbackInputAndObject& Pair = ProducerData->SimCallbackInputs[Idx];
83     Записывает в Pair.CallbackObject->CurrentExternalInput_External значение nullptr
84     Вызывает Pair.Input->SetNumSteps_External(NumSteps)
86     Если (Pair.CallbackObject->bPendingDelete_External)
88       Вызывает ProducerData->SimCallbackInputs.RemoveAtSwap(Idx)
94   Записывает в ProducerData->ExternalDt значение ExternalDT
95   Записывает в ProducerData->ExternalTimestamp значение ExternalTimestamp_External
96   Записывает в ProducerData->InternalStep значение InternalStep_External++
97   Записывает в ProducerData->IntervalStep значение Step
98   Записывает в ProducerData->IntervalNumSteps значение NumSteps
99   Записывает в ProducerData->bSolverSubstepped значение bInSolverSubstepped
101   Вызывает ExternalQueue.Insert(ProducerData, 0)
103   Если (Step == 0)
105     Записывает в FirstStepData значение ProducerData
107   Иначе
110     Вызывает ProducerData->CopySubstepData(*FirstStepData)
113   Вызывает ExternalTime_External.store(ExternalTime_External.load() + ExternalDT)
114   Вызывает PrepareExternalQueue_External()
117 Операция — ++ExternalTimestamp_External
```

<a id="sym-1394804"></a>

## Chaos::FChaosMarshallingManager::StepInternalTime_External

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosMarshallingManager.cpp, строка 120 · function

```
FPushPhysicsData * Chaos::FChaosMarshallingManager::StepInternalTime_External()
```

AST · строки 120–136

```
122 Вызывает UE_CHAOS_ASYNC_INITBODY_WRITESCOPELOCK(MarshallingManagerLock)
123 Если (Delay == 0)
125   Если (ExternalQueue.Num())
127     Возвращает ExternalQueue.Pop(EAllowShrinking::No)
130 Иначе
132   Операция — --Delay
135 Возвращает nullptr
```

<a id="sym-1394805"></a>

## Chaos::FChaosMarshallingManager::FreeData_Internal

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosMarshallingManager.cpp, строка 138 · function

```
void Chaos::FChaosMarshallingManager::FreeData_Internal(FPushPhysicsData * PushData)
```

AST · строки 138–148

```
140 Вызывает UE_CHAOS_ASYNC_INITBODY_WRITESCOPELOCK(MarshallingManagerLock)
141 Если (PushData == ConsumerData)
143   Записывает в ConsumerData значение nullptr
145 Вызывает PushData->ResetDirtyProxiesBuffer()
146 Вызывает PushData->Reset()
147 Вызывает PushDataPool.Enqueue(PushData)
```

<a id="sym-1394806"></a>

## Chaos::FChaosMarshallingManager::FreePullData_External

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosMarshallingManager.cpp, строка 150 · function

```
void Chaos::FChaosMarshallingManager::FreePullData_External(FPullPhysicsData * PullData)
```

AST · строки 150–154

```
152 Вызывает PullData->Reset()
153 Вызывает PullDataPool.Enqueue(PullData)
```

<a id="sym-1394807"></a>

## Chaos::FPushPhysicsData::Reset

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosMarshallingManager.cpp, строка 156 · function

```
void Chaos::FPushPhysicsData::Reset()
```

AST · строки 156–170

```
158 Вызывает ClearAsyncInputs()
160 Перебор — for(ISimCallbackObject* CallbackToRemove : SimCallbackObjectsToRemove)
162   Вызывает ensure(CallbackToRemove->bPendingDelete)
163   Операция — delete CallbackToRemove
166 Вызывает ClearSimCommands()
167 Вызывает DirtyProxiesDataBuffer.Reset()
168 Вызывает SimCallbackObjectsToAdd.Reset()
169 Вызывает SimCallbackObjectsToRemove.Reset()
```

<a id="sym-1394808"></a>

## Chaos::FPushPhysicsData::ResetForHistory

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosMarshallingManager.cpp, строка 172 · function

```
void Chaos::FPushPhysicsData::ResetForHistory()
```

AST · строки 172–194

```
175 Если (bCachePushDataDirtyProxies == false)
177   Вызывает ResetDirtyProxiesBuffer()
178   Вызывает DirtyProxiesDataBuffer.Reset()
182 Если (bCachePushDataAsyncInputs == false)
184   Вызывает ClearAsyncInputs()
188 Если (bCachePushDataSimCommands == false)
190   Вызывает ClearSimCommands()
193 Вызывает SimCallbackObjectsToAdd.Reset()
```

<a id="sym-1394809"></a>

## Chaos::FPushPhysicsData::ResetDirtyProxiesBuffer

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosMarshallingManager.cpp, строка 196 · function

```
void Chaos::FPushPhysicsData::ResetDirtyProxiesBuffer()
```

AST · строки 196–207

```
200 Объявляет — FDirtyPropertiesManager* Manager = &DirtyPropertiesManager;
201 Объявляет — FShapeDirtyData* ShapeDirtyData = DirtyProxiesDataBuffer.GetShapesDirtyData();
203 Вызывает DirtyProxiesDataBuffer.ForEachProxy([Manager, ShapeDirtyData](int32 DataIdx, FDirtyProxy& Dirty) { Dirty.Clear(*Manager, DataIdx, ShapeDirtyData); })
```

<a id="sym-1394810"></a>

## Chaos::FPushPhysicsData::ResetDirtyProxiesBuffer::__anon1f0165850102

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosMarshallingManager.cpp, строка 204 · function

```
Chaos::FPushPhysicsData::ResetDirtyProxiesBuffer::__anon1f0165850102(int32 DataIdx, FDirtyProxy& Dirty)
```

Лямбда AST · строки 204–206

```
203 Захват лямбды — [Manager, ShapeDirtyData]
205 Вызывает Dirty.Clear(*Manager, DataIdx, ShapeDirtyData)
```

<a id="sym-1394811"></a>

## Chaos::FPushPhysicsData::ClearAsyncInputs

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosMarshallingManager.cpp, строка 209 · function

```
void Chaos::FPushPhysicsData::ClearAsyncInputs()
```

AST · строки 209–219

```
211 Перебор — for (FSimCallbackInputAndObject& CallbackInputAndObject : SimCallbackInputs)
213   Если (CallbackInputAndObject.CallbackObject)
215     Вызывает CallbackInputAndObject.Input->Release_Internal(*CallbackInputAndObject.CallbackObject)
218 Вызывает SimCallbackInputs.Reset()
```

<a id="sym-1394812"></a>

## Chaos::FPushPhysicsData::ClearSimCommands

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosMarshallingManager.cpp, строка 221 · function

```
void Chaos::FPushPhysicsData::ClearSimCommands()
```

AST · строки 221–231

```
223 Перебор — for (FSimCallbackCommandObject* SimCallbackObject : SimCommands)
225   Если (SimCallbackObject)
227     Операция — delete SimCallbackObject
230 Вызывает SimCommands.Reset()
```

<a id="sym-1394813"></a>

## Chaos::FPushPhysicsData::ClearAsyncInputForCallback

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosMarshallingManager.cpp, строка 233 · function

```
void Chaos::FPushPhysicsData::ClearAsyncInputForCallback(ISimCallbackObject * Callback)
```

AST · строки 233–244

```
235 Цикл — for (TArray<FSimCallbackInputAndObject>::TIterator Itr = SimCallbackInputs.CreateIterator(); Itr; ++Itr)
237   Объявляет — FSimCallbackInputAndObject& CallbackInputAndObject = *Itr;
238   Если (CallbackInputAndObject.CallbackObject == Callback)
240     Вызывает CallbackInputAndObject.Input->Release_Internal(*CallbackInputAndObject.CallbackObject)
241     Вызывает Itr.RemoveCurrent()
```

<a id="sym-1394814"></a>

## Chaos::FChaosMarshallingManager::FreeDataToHistory_Internal

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosMarshallingManager.cpp, строка 246 · function

```
void Chaos::FChaosMarshallingManager::FreeDataToHistory_Internal(FPushPhysicsData * PushData)
```

AST · строки 246–278

```
248 Если (PushData == ConsumerData)
250   Записывает в ConsumerData значение nullptr
253 Если (HistoryLength == 0)
255   Вызывает FreeData_Internal(PushData)
257 Иначе
261   Перебор — for (ISimCallbackObject* CallbackToRemove : PushData->SimCallbackObjectsToRemove)
263     Вызывает ensure(CallbackToRemove->bPendingDelete)
266     Перебор — for (FPushPhysicsData* PushDataHistoryEntry : HistoryQueue_Internal)
268       Вызывает PushDataHistoryEntry->ClearAsyncInputForCallback(CallbackToRemove)
270     Операция — delete CallbackToRemove
272   Вызывает PushData->SimCallbackObjectsToRemove.Reset()
274   Вызывает PushData->ResetForHistory()
275   Вызывает HistoryQueue_Internal.Insert(PushData, 0)
276   Вызывает SetHistoryLength_Internal(HistoryLength)
```

<a id="sym-1394815"></a>

## Chaos::FChaosMarshallingManager::SetHistoryLength_Internal

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosMarshallingManager.cpp, строка 280 · function

```
void Chaos::FChaosMarshallingManager::SetHistoryLength_Internal(int32 InHistoryLength)
```

AST · строки 280–298

```
282 Если (!ensure(InHistoryLength >= 0))
284   Записывает в InHistoryLength значение 0
287 Записывает в HistoryLength значение InHistoryLength
289 Если (HistoryQueue_Internal.Num() > HistoryLength)
292   Цикл — for(int32 Idx = HistoryQueue_Internal.Num() - 1; Idx >= HistoryLength; --Idx)
294     Вызывает FreeData_Internal(HistoryQueue_Internal[Idx])
296   Вызывает HistoryQueue_Internal.SetNum(InHistoryLength, EAllowShrinking::No)
```

<a id="sym-1394816"></a>

## Chaos::FChaosMarshallingManager::DebugHistory_Internal

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosMarshallingManager.cpp, строка 300 · function

```
void Chaos::FChaosMarshallingManager::DebugHistory_Internal(int32 NumFrames)
```

AST · строки 300–307

```
302 Объявляет — const int32 UseNumFrames = FMath::Min(NumFrames, HistoryQueue_Internal.Num());
303 Цикл — for (int32 Idx = 0; Idx < UseNumFrames; ++Idx)
305   Вызывает UE_LOGF(LogChaos, Log, "					History internal[%d] at frame %d", Idx, HistoryQueue_Internal[Idx]->InternalStep)
```

<a id="sym-1394817"></a>

## Chaos::FChaosMarshallingManager::StealHistory_Internal

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosMarshallingManager.cpp, строка 309 · function

```
TArray<FPushPhysicsData * > Chaos::FChaosMarshallingManager::StealHistory_Internal(int32 NumFrames)
```

AST · строки 309–323

```
311 Вызывает ensure(NumFrames <= HistoryQueue_Internal.Num())
312 Объявляет — const int32 UseNumFrames = FMath::Min(NumFrames, HistoryQueue_Internal.Num());
314 Объявляет — TArray<FPushPhysicsData*> History;
315 Вызывает History.Reserve(UseNumFrames)
317 Цикл — for(int32 Idx = 0; Idx < UseNumFrames; ++Idx)
319   Вызывает History.Add(HistoryQueue_Internal[Idx])
321 Вызывает HistoryQueue_Internal.RemoveAt(0, UseNumFrames)
322 Возвращает History
```

<a id="sym-1394818"></a>

## Chaos::FPushPhysicsData::CopySubstepData

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosMarshallingManager.cpp, строка 325 · function

```
void Chaos::FPushPhysicsData::CopySubstepData(const FPushPhysicsData & FirstStepData)
```

AST · строки 325–361

```
327 Объявляет — const FDirtyPropertiesManager& FirstManager = FirstStepData.DirtyPropertiesManager;
328 Вызывает DirtyPropertiesManager.PrepareBuckets(FirstStepData.DirtyProxiesDataBuffer.GetDirtyProxyBucketInfo())
329 Вызывает FirstStepData.DirtyProxiesDataBuffer.ForEachProxy([this, &FirstManager](int32 FirstDataIdx, const FDirtyProxy& Dirty) { //todo: use bucket type directly instead of iterating over each proxy if (Dirty.Proxy->GetType() == EPhysicsProxyType::SingleParticleProxy && Dirty.PropertyData.GetParticleBufferType() == EParticleType::Rigid) { if (const FParticleDynamics* DynamicsData = Dirty.PropertyData.FindDynamics(FirstManager, FirstDataIdx)) { if (DynamicsData->Acceleration() != FVec3(0) || DynamicsData->AngularAcceleration() != FVec3(0)) //don't bother interpolating 0. This is important because the input dirtys rewind data
				{
					DirtyProxiesDataBuffer.Add(Dirty.Proxy);
					FParticleDynamics& SubsteppedDynamics = DirtyPropertiesManager.GetChaosPropertyPool<FParticleDynamics, EChaosProperty::Dynamics>().GetElement(Dirty.Proxy->GetDirtyIdx());
					SubsteppedDynamics = *DynamicsData;
					//we don't want to sub-step impulses so those are cleared in the sub-step SubsteppedDynamics.SetAngularImpulseVelocity(FVec3(0)); SubsteppedDynamics.SetLinearImpulseVelocity(FVec3(0)); FDirtyProxy& NewDirtyProxy = DirtyProxiesDataBuffer.GetDirtyProxyAt(Dirty.Proxy->GetType(), Dirty.Proxy->GetDirtyIdx()); NewDirtyProxy.PropertyData.DirtyFlag(EChaosPropertyFlags::Dynamics); NewDirtyProxy.PropertyData.SetParticleBufferType(EParticleType::Rigid); } } Dirty.Proxy->ResetDirtyIdx(); //dirty idx is only used temporarily } else if (Dirty.Proxy->GetType() == EPhysicsProxyType::ClusterUnionProxy) { DirtyProxiesDataBuffer.Add(Dirty.Proxy); Dirty.Proxy->ResetDirtyIdx(); } })
360 Записывает в SimCallbackInputs значение FirstStepData.SimCallbackInputs
```

<a id="sym-1394819"></a>

## Chaos::FPushPhysicsData::CopySubstepData::__anon1f0165850202

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosMarshallingManager.cpp, строка 330 · function

```
Chaos::FPushPhysicsData::CopySubstepData::__anon1f0165850202(int32 FirstDataIdx, const FDirtyProxy& Dirty)
```

Лямбда AST · строки 330–357

```
329 Захват лямбды — [this, &FirstManager]
332 Если (Dirty.Proxy->GetType() == EPhysicsProxyType::SingleParticleProxy && Dirty.PropertyData.GetParticleBufferType() == EParticleType::Rigid)
334   Если (const FParticleDynamics* DynamicsData = Dirty.PropertyData.FindDynamics(FirstManager, FirstDataIdx))
336     Если (DynamicsData->Acceleration() != FVec3(0) || DynamicsData->AngularAcceleration() != FVec3(0))
338       Вызывает DirtyProxiesDataBuffer.Add(Dirty.Proxy)
339       Объявляет — FParticleDynamics& SubsteppedDynamics = DirtyPropertiesManager.GetChaosPropertyPool<FParticleDynamics, EChaosProperty::Dynamics>().GetElement(Dirty.Proxy->GetDirtyIdx());
340       Записывает в SubsteppedDynamics значение *DynamicsData
342       Вызывает SubsteppedDynamics.SetAngularImpulseVelocity(FVec3(0))
343       Вызывает SubsteppedDynamics.SetLinearImpulseVelocity(FVec3(0))
344       Объявляет — FDirtyProxy& NewDirtyProxy = DirtyProxiesDataBuffer.GetDirtyProxyAt(Dirty.Proxy->GetType(), Dirty.Proxy->GetDirtyIdx());
345       Вызывает NewDirtyProxy.PropertyData.DirtyFlag(EChaosPropertyFlags::Dynamics)
346       Вызывает NewDirtyProxy.PropertyData.SetParticleBufferType(EParticleType::Rigid)
350   Вызывает Dirty.Proxy->ResetDirtyIdx()
352 Иначе
352   Если (Dirty.Proxy->GetType() == EPhysicsProxyType::ClusterUnionProxy)
354     Вызывает DirtyProxiesDataBuffer.Add(Dirty.Proxy)
355     Вызывает Dirty.Proxy->ResetDirtyIdx()
```

<a id="sym-1394820"></a>

## Chaos::ISimCallbackObject::GetProducerInputData_External

Source/Runtime/Experimental/Chaos/Private/Chaos/ChaosMarshallingManager.cpp, строка 363 · function

```
FSimCallbackInput * Chaos::ISimCallbackObject::GetProducerInputData_External()
```

AST · строки 363–373

```
365 Если (CurrentExternalInput_External == nullptr)
367   Объявляет — FChaosMarshallingManager& Manager = Solver->GetMarshallingManager();
368   Записывает в CurrentExternalInput_External значение AllocateInputData_External()
369   Вызывает Manager.AddSimCallbackInputData_External(this, CurrentExternalInput_External)
372 Возвращает CurrentExternalInput_External
```

<a id="sym-1394821"></a>

## Chaos::FCharacterGroundConstraint::FCharacterGroundConstraint

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraint.cpp, строка 7 · function

```
Chaos::FCharacterGroundConstraint::FCharacterGroundConstraint()
```

AST · строки 7–12

```
8 Инициализирует — : FConstraintBase(EConstraintType::CharacterGroundConstraintType) , SolverAppliedForce(FVector(0)) , SolverAppliedTorque(FVector(0))
11 Пустое тело функции.
```

<a id="sym-1394822"></a>

## Chaos::FCharacterGroundConstraint::Init

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraint.cpp, строка 14 · function

```
void Chaos::FCharacterGroundConstraint::Init(FSingleParticlePhysicsProxy * InCharacterProxy)
```

AST · строки 14–28

```
16 Вызывает ensure(InCharacterProxy)
18 Вызывает CharacterProxy.Modify(/*bInvalidate=*/true, DirtyFlags, Proxy, [InCharacterProxy](FParticleProxyProperty& Data) { Data.ParticleProxy = InCharacterProxy; })
26 Вызывает DirtyFlags.MarkDirty(EChaosPropertyFlags::CharacterGroundConstraintSettings)
27 Вызывает DirtyFlags.MarkDirty(EChaosPropertyFlags::CharacterGroundConstraintDynamicData)
```

<a id="sym-1394823"></a>

## Chaos::FCharacterGroundConstraint::Init::__anonef443ac70102

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraint.cpp, строка 19 · function

```
Chaos::FCharacterGroundConstraint::Init::__anonef443ac70102(FParticleProxyProperty& Data)
```

Лямбда AST · строки 19–21

```
18 Захват лямбды — [InCharacterProxy]
20 Записывает в Data.ParticleProxy значение InCharacterProxy
```

<a id="sym-1394824"></a>

## Chaos::FCharacterGroundConstraint::SyncRemoteDataImp

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraint.cpp, строка 30 · function

```
void Chaos::FCharacterGroundConstraint::SyncRemoteDataImp(FDirtyPropertiesManager & Manager,int32 DataIdx,FDirtyChaosProperties & RemoteData)
```

AST · строки 30–36

```
32 Вызывает CharacterProxy.SyncRemote(Manager, DataIdx, RemoteData)
33 Вызывает GroundProxy.SyncRemote(Manager, DataIdx, RemoteData)
34 Вызывает ConstraintSettings.SyncRemote(Manager, DataIdx, RemoteData)
35 Вызывает ConstraintData.SyncRemote(Manager, DataIdx, RemoteData)
```

<a id="sym-1394825"></a>

## Chaos::FCharacterGroundConstraintContainer::FCharacterGroundConstraintContainer

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainer.cpp, строка 19 · function

```
Chaos::FCharacterGroundConstraintContainer::FCharacterGroundConstraintContainer()
```

AST · строки 19–23

```
20 Инициализирует — : Base(FCharacterGroundConstraintHandle::StaticType()) , ConstraintPool(16, 0)
22 Пустое тело функции.
```

<a id="sym-1394826"></a>

## Chaos::FCharacterGroundConstraintContainer::~FCharacterGroundConstraintContainer

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainer.cpp, строка 25 · function

```
Chaos::FCharacterGroundConstraintContainer::~FCharacterGroundConstraintContainer()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-1394827"></a>

## Chaos::FCharacterGroundConstraintContainer::SetConstraintEnabled

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainer.cpp, строка 29 · function

```
void Chaos::FCharacterGroundConstraintContainer::SetConstraintEnabled(int32 ConstraintIndex,bool bEnabled)
```

AST · строки 29–48

```
31 Если (ConstraintIndex < Constraints.Num())
33   Объявляет — FCharacterGroundConstraintHandle* Constraint = Constraints[ConstraintIndex];
34   Объявляет — const FGenericParticleHandle CharacterParticle = FGenericParticleHandle(Constraint->GetCharacterParticle());
35   Если (bEnabled)
37     Если (CharacterParticle->Handle() != nullptr && !CharacterParticle->Disabled())
39       Вызывает Constraint->SetEnabled(true)
42   Иначе
45     Вызывает Constraint->SetEnabled(false)
```

<a id="sym-1394828"></a>

## Chaos::FCharacterGroundConstraintContainer::AddConstraint

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainer.cpp, строка 50 · function

```
FCharacterGroundConstraintHandle * Chaos::FCharacterGroundConstraintContainer::AddConstraint(const FCharacterGroundConstraintSettings & InConstraintSettings,const FCharacterGroundConstraintDynamicData & InConstraintData,FGeometryParticleHandle * CharacterParticle,FGeometryParticleHandle * GroundParticle)
```

AST · строки 50–77

```
56 Объявляет — FCharacterGroundConstraintHandle* Constraint = ConstraintPool.Alloc();
57 Вызывает Constraints.Add(Constraint)
59 Вызывает check(CharacterParticle)
60 Вызывает CharacterParticle->AddConstraintHandle(Constraint)
61 Если (GroundParticle != nullptr)
63   Вызывает GroundParticle->AddConstraintHandle(Constraint)
66 Записывает в Constraint->CharacterParticle значение CharacterParticle
67 Записывает в Constraint->GroundParticle значение GroundParticle
68 Записывает в Constraint->Settings значение InConstraintSettings
69 Записывает в Constraint->Data значение InConstraintData
70 Вызывает Constraint->SetContainer(this)
73 Объявляет — const bool bStartDisabled = FConstGenericParticleHandle(CharacterParticle)->Disabled();
74 Записывает в Constraint->bDisabled значение bStartDisabled
76 Возвращает Constraint
```

<a id="sym-1394829"></a>

## Chaos::FCharacterGroundConstraintContainer::RemoveConstraint

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainer.cpp, строка 79 · function

```
void Chaos::FCharacterGroundConstraintContainer::RemoveConstraint(FCharacterGroundConstraintHandle * Constraint)
```

AST · строки 79–95

```
81 Если (Constraint != nullptr)
83   Если (Constraint->CharacterParticle != nullptr)
85     Вызывает Constraint->CharacterParticle->RemoveConstraintHandle(Constraint)
87   Если (Constraint->GroundParticle != nullptr)
89     Вызывает Constraint->GroundParticle->RemoveConstraintHandle(Constraint)
92   Вызывает ConstraintPool.Free(Constraint)
93   Вызывает Constraints.Remove(Constraint)
```

<a id="sym-1394830"></a>

## Chaos::FCharacterGroundConstraintContainer::CreateSceneSolver

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainer.cpp, строка 97 · function

```
TUniquePtr<FConstraintContainerSolver> Chaos::FCharacterGroundConstraintContainer::CreateSceneSolver(const int32 Priority)
```

AST · строки 97–100

```
99 Возвращает MakeUnique<Private::FCharacterGroundConstraintContainerSolver>(*this, Priority)
```

<a id="sym-1394831"></a>

## Chaos::FCharacterGroundConstraintContainer::CreateGroupSolver

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainer.cpp, строка 102 · function

```
TUniquePtr<FConstraintContainerSolver> Chaos::FCharacterGroundConstraintContainer::CreateGroupSolver(const int32 Priority)
```

AST · строки 102–105

```
104 Возвращает MakeUnique<Private::FCharacterGroundConstraintContainerSolver>(*this, Priority)
```

<a id="sym-1394832"></a>

## Chaos::FCharacterGroundConstraintContainer::AddConstraintsToGraph

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainer.cpp, строка 107 · function

```
void Chaos::FCharacterGroundConstraintContainer::AddConstraintsToGraph(Private::FPBDIslandManager & IslandManager)
```

AST · строки 107–129

```
109 Перебор — for (FCharacterGroundConstraintHandle* Constraint : GetConstraints())
111   Объявляет — const bool bIsInGraph = Constraint->IsInConstraintGraph();
112   Объявляет — const bool bShouldBeInGraph = Constraint->IsEnabled() && CanEvaluate(Constraint);
113   Объявляет — const bool bShouldUpdateGraph = Constraint->GetGroundParticle() && Constraint->HasGroundParticleChanged();
115   Если (bShouldBeInGraph && !bIsInGraph)
117     Вызывает IslandManager.AddConstraint(ContainerId, Constraint, Constraint->GetConstrainedParticles())
119   Иначе
119     Если (bIsInGraph && !bShouldBeInGraph)
121       Вызывает IslandManager.RemoveConstraint(Constraint)
123     Иначе
123       Если (bIsInGraph && bShouldUpdateGraph)
125         Вызывает IslandManager.RemoveConstraint(Constraint)
126         Вызывает IslandManager.AddConstraint(ContainerId, Constraint, Constraint->GetConstrainedParticles())
```

<a id="sym-1394833"></a>

## Chaos::FCharacterGroundConstraintContainer::PrepareTick

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainer.cpp, строка 131 · function

```
void Chaos::FCharacterGroundConstraintContainer::PrepareTick()
```

AST · строки 131–133

```
132 Пустое тело функции.
```

<a id="sym-1394834"></a>

## Chaos::FCharacterGroundConstraintContainer::UnprepareTick

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainer.cpp, строка 135 · function

```
void Chaos::FCharacterGroundConstraintContainer::UnprepareTick()
```

AST · строки 135–137

```
136 Пустое тело функции.
```

<a id="sym-1394835"></a>

## Chaos::FCharacterGroundConstraintContainer::DisconnectConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainer.cpp, строка 139 · function

```
void Chaos::FCharacterGroundConstraintContainer::DisconnectConstraints(const TSet<TGeometryParticleHandle<FReal,3> * > & RemovedParticles)
```

AST · строки 139–174

```
141 Перебор — for (TGeometryParticleHandle<FReal, 3>*RemovedParticle : RemovedParticles)
143   Объявляет — TArray<FCharacterGroundConstraintHandle*> ConstraintsWithRemovedGroundBody;
144   Перебор — for (FConstraintHandle* ConstraintHandle : RemovedParticle->ParticleConstraints())
146     Если (FCharacterGroundConstraintHandle* Constraint = ConstraintHandle->As<FCharacterGroundConstraintHandle>())
148       Если (Constraint->IsValid())
152         Если (Constraint->CharacterParticle == RemovedParticle)
154           Вызывает Constraint->SetEnabled(false)
155           Записывает в Constraint->CharacterParticle значение nullptr
157         Иначе
157           Если (Constraint->GroundParticle == RemovedParticle)
159             Вызывает ConstraintsWithRemovedGroundBody.Add(Constraint)
162       Иначе
164         Вызывает Constraint->SetEnabled(false)
169   Перебор — for (FCharacterGroundConstraintHandle* Constraint : ConstraintsWithRemovedGroundBody)
171     Вызывает Constraint->SetGroundParticle(nullptr)
```

<a id="sym-1394836"></a>

## Chaos::FCharacterGroundConstraintContainer::OnDisableParticle

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainer.cpp, строка 176 · function

```
void Chaos::FCharacterGroundConstraintContainer::OnDisableParticle(FGeometryParticleHandle * DisabledParticle)
```

AST · строки 176–203

```
182 Перебор — for (FCharacterGroundConstraintHandle* Constraint : GetConstraints())
184   Если (Constraint->IsValid())
186     Если (Constraint->GetCharacterParticle() == DisabledParticle)
188       Если (Constraint->IsEnabled())
190         Вызывает Constraint->SetEnabled(false)
193     Иначе
193       Если (Constraint->GetGroundParticle() == DisabledParticle)
195         Вызывает Constraint->SetGroundParticle(nullptr)
198   Иначе
200     Вызывает Constraint->SetEnabled(false)
```

<a id="sym-1394837"></a>

## Chaos::FCharacterGroundConstraintContainer::OnEnableParticle

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainer.cpp, строка 205 · function

```
void Chaos::FCharacterGroundConstraintContainer::OnEnableParticle(FGeometryParticleHandle * EnabledParticle)
```

AST · строки 205–217

```
207 Перебор — for (FConstraintHandle* ConstraintHandle : EnabledParticle->ParticleConstraints())
209   Если (FCharacterGroundConstraintHandle* Constraint = ConstraintHandle->As<FCharacterGroundConstraintHandle>())
211     Если ((Constraint->GetCharacterParticle() == EnabledParticle) && !Constraint->IsEnabled())
213       Вызывает Constraint->SetEnabled(true)
```

<a id="sym-1394838"></a>

## Chaos::FCharacterGroundConstraintContainer::CanEvaluate

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainer.cpp, строка 219 · function

```
bool Chaos::FCharacterGroundConstraintContainer::CanEvaluate(const FCharacterGroundConstraintHandle * Constraint) const
```

AST · строки 219–235

```
221 Если (!Constraint->IsEnabled())
223   Возвращает false
226 Объявляет — const FGenericParticleHandle CharacterParticle = FGenericParticleHandle(Constraint->GetCharacterParticle());
229 Если (CharacterParticle->Handle() == nullptr || CharacterParticle->Disabled() || CharacterParticle->Sleeping() || !(CharacterParticle->InvM() > 0.0))
231   Возвращает false
234 Возвращает true
```

<a id="sym-1394839"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::FCharacterGroundConstraintContainerSolver

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.cpp, строка 10 · function

```
Chaos::Private::FCharacterGroundConstraintContainerSolver::FCharacterGroundConstraintContainerSolver(FCharacterGroundConstraintContainer & InConstraintContainer,const int32 InPriority)
```

AST · строки 10–14

```
11 Инициализирует — : FConstraintContainerSolver(InPriority) , ConstraintContainer(InConstraintContainer)
13 Пустое тело функции.
```

<a id="sym-1394840"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::~FCharacterGroundConstraintContainerSolver

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.cpp, строка 16 · function

```
Chaos::Private::FCharacterGroundConstraintContainerSolver::~FCharacterGroundConstraintContainerSolver()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1394841"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::ResetImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.cpp, строка 20 · function

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::ResetImpl(const int32 InMaxConstraints)
```

AST · строки 20–26

```
22 Вызывает SolvedConstraints.Reset(InMaxConstraints)
24 Вызывает Solvers.Empty()
25 Вызывает Solvers.SetNum(InMaxConstraints)
```

<a id="sym-1394842"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::AddConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.cpp, строка 28 · function

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::AddConstraints()
```

AST · строки 28–36

```
30 Вызывает Reset(ConstraintContainer.GetNumConstraints())
32 Перебор — for (FCharacterGroundConstraintHandle* Constraint : ConstraintContainer.GetConstraints())
34   Вызывает AddConstraint(Constraint)
```

<a id="sym-1394843"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::AddConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.cpp, строка 38 · function

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::AddConstraints(const TArrayView<Private::FPBDIslandConstraint * > & IslandConstraints)
```

AST · строки 38–53

```
40 Перебор — for (Private::FPBDIslandConstraint* IslandConstraint : IslandConstraints)
43   Если (!IslandConstraint->IsSleeping())
45     Объявляет — FConstraintHandle* Constraint = IslandConstraint->GetConstraint();
48     Объявляет — FCharacterGroundConstraintHandle* CharacterGroundConstraint = Constraint->AsUnsafe<FCharacterGroundConstraintHandle>();
50     Вызывает AddConstraint(CharacterGroundConstraint)
```

<a id="sym-1394844"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::AddConstraint

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.cpp, строка 55 · function

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::AddConstraint(FCharacterGroundConstraintHandle * Constraint)
```

AST · строки 55–61

```
58 Вызывает check(SolvedConstraints.Num() < SolvedConstraints.Max())
60 Вызывает SolvedConstraints.Add(Constraint)
```

<a id="sym-1394845"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::SortConstraintsByPartitionIndex

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.cpp, строка 63 · function

```
bool Chaos::Private::FCharacterGroundConstraintContainerSolver::SortConstraintsByPartitionIndex(const TArray<int32> & PartitionIndices,const TArray<int32> & PrefixSum)
```

AST · строки 63–67

```
65 Вызывает Private::SortArrayByPartitionIndex(SolvedConstraints, PartitionIndices, PrefixSum)
66 Возвращает true
```

<a id="sym-1394846"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::GetAllConstrainedParticles

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.cpp, строка 69 · function

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::GetAllConstrainedParticles(TArray<const FGeometryParticleHandle * > & ParticleHandles) const
```

AST · строки 69–79

```
71 Вызывает ParticleHandles.Reset()
72 Вызывает ParticleHandles.Reserve(SolvedConstraints.Num() * 2)
74 Перебор — for (const FCharacterGroundConstraintHandle* Constraint : SolvedConstraints)
76   Вызывает ParticleHandles.Add(Constraint->GetCharacterParticle())
77   Вызывает ParticleHandles.Add(Constraint->GetGroundParticle())
```

<a id="sym-1394847"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::AddBodies

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.cpp, строка 81 · function

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::AddBodies(FSolverBodyContainer & SolverBodyContainer)
```

AST · строки 81–102

```
83 Цикл — for (int32 SolverConstraintIndex = 0, SolverConstraintEndIndex = SolvedConstraints.Num(); SolverConstraintIndex < SolverConstraintEndIndex; ++SolverConstraintIndex)
85   Объявляет — FCharacterGroundConstraintHandle* Constraint = SolvedConstraints[SolverConstraintIndex];
87   Объявляет — FGenericParticleHandle CharacterParticle = FGenericParticleHandle(Constraint->GetCharacterParticle());
88   Объявляет — FGenericParticleHandle GroundParticle = FGenericParticleHandle(Constraint->GetGroundParticle());
90   Объявляет — FSolverBody* CharacterSolverBody = SolverBodyContainer.FindOrAdd(CharacterParticle);
92   Если (GroundParticle.IsValid())
94     Объявляет — FSolverBody* GroundSolverBody = SolverBodyContainer.FindOrAdd(GroundParticle);
95     Вызывает Solvers[SolverConstraintIndex].SetBodies(CharacterSolverBody, GroundSolverBody)
97   Иначе
99     Вызывает Solvers[SolverConstraintIndex].SetBodies(CharacterSolverBody)
```

<a id="sym-1394848"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::GatherInput

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.cpp, строка 104 · function

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::GatherInput(const FReal Dt)
```

AST · строки 104–107

```
106 Вызывает GatherInput(Dt, 0, SolvedConstraints.Num())
```

<a id="sym-1394849"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::GatherInput

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.cpp, строка 109 · function

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::GatherInput(const FReal Dt,const int32 BeginIndex,const int32 EndIndex)
```

AST · строки 109–124

```
112 Объявляет — const int32 NumConstraints = GetNumConstraints();
113 Вызывает check(Solvers.Num() >= NumConstraints)
114 Если (Solvers.Num() > NumConstraints)
116   Вызывает Solvers.SetNum(GetNumConstraints())
119 Цикл — for (int32 SolverConstraintIndex = BeginIndex; SolverConstraintIndex < EndIndex; ++SolverConstraintIndex)
121   Объявляет — FCharacterGroundConstraintHandle* Constraint = SolvedConstraints[SolverConstraintIndex];
122   Вызывает Solvers[SolverConstraintIndex].GatherInput(Dt, Constraint->GetSettings(), Constraint->GetData())
```

<a id="sym-1394850"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::ScatterOutput

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.cpp, строка 126 · function

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::ScatterOutput(const FReal Dt)
```

AST · строки 126–129

```
128 Вызывает ScatterOutput(Dt, 0, SolvedConstraints.Num())
```

<a id="sym-1394851"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::ScatterOutput

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.cpp, строка 131 · function

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::ScatterOutput(const FReal Dt,const int32 BeginIndex,const int32 EndIndex)
```

AST · строки 131–141

```
133 Цикл — for (int32 SolverConstraintIndex = BeginIndex; SolverConstraintIndex < EndIndex; ++SolverConstraintIndex)
135   Объявляет — FVec3 SolverAppliedForce, SolverAppliedTorque;
136   Вызывает Solvers[SolverConstraintIndex].ScatterOutput(Dt, SolverAppliedForce, SolverAppliedTorque)
137   Объявляет — FCharacterGroundConstraintHandle* Constraint = SolvedConstraints[SolverConstraintIndex];
138   Записывает в Constraint->SolverAppliedForce значение SolverAppliedForce
139   Записывает в Constraint->SolverAppliedTorque значение SolverAppliedTorque
```

<a id="sym-1394852"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.cpp, строка 143 · function

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::ApplyPositionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 143–147

```
145 Вызывает check(Solvers.Num() <= GetNumConstraints())
146 Вызывает ApplyPositionConstraints(Dt, It, NumIts, 0, Solvers.Num())
```

<a id="sym-1394853"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.cpp, строка 149 · function

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::ApplyPositionConstraints(const FReal Dt,const int32 It,const int32 NumIts,const int32 ConstraintBeginIndex,const int32 ConstraintEndIndex)
```

AST · строки 149–169

```
151 Если (ConstraintEndIndex <= ConstraintBeginIndex)
153   Завершает вызов без значения
156 Вызывает check(Solvers.Num() <= GetNumConstraints())
158 Вызывает check(ConstraintBeginIndex >= 0)
159 Вызывает check(ConstraintEndIndex <= GetNumConstraints())
162 Объявляет — const int32 BeginIndex = FMath::Min(ConstraintBeginIndex, Solvers.Num());
163 Объявляет — const int32 EndIndex = FMath::Min(ConstraintEndIndex, Solvers.Num());
165 Цикл — for (int32 SolverConstraintIndex = BeginIndex; SolverConstraintIndex < EndIndex; ++SolverConstraintIndex)
167   Вызывает Solvers[SolverConstraintIndex].SolvePosition()
```

<a id="sym-1394854"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.cpp, строка 171 · function

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::ApplyVelocityConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 171–173

```
172 Пустое тело функции.
```

<a id="sym-1394855"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.cpp, строка 175 · function

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::ApplyVelocityConstraints(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex)
```

AST · строки 175–177

```
176 Пустое тело функции.
```

<a id="sym-1394856"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.cpp, строка 179 · function

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::ApplyProjectionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 179–181

```
180 Пустое тело функции.
```

<a id="sym-1394857"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.cpp, строка 183 · function

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::ApplyProjectionConstraints(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex)
```

AST · строки 183–185

```
184 Пустое тело функции.
```

<a id="sym-1394858"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::FCharacterGroundConstraintContainerSolver

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.h, строка 15 · prototype

```
Chaos::Private::FCharacterGroundConstraintContainerSolver::FCharacterGroundConstraintContainerSolver(FCharacterGroundConstraintContainer & InConstraintContainer,const int32 InPriority)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394839)

<a id="sym-1394859"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::~FCharacterGroundConstraintContainerSolver

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.h, строка 16 · prototype

```
Chaos::Private::FCharacterGroundConstraintContainerSolver::~FCharacterGroundConstraintContainerSolver()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394840)

<a id="sym-1394860"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::GetNumConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.h, строка 21 · function

```
int32 Chaos::Private::FCharacterGroundConstraintContainerSolver::GetNumConstraints() const
```

Возвращает результат SolvedConstraints.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает SolvedConstraints.Num()
```

<a id="sym-1394861"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::AddConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.h, строка 24 · prototype

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::AddConstraints()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394842)

Комментарий исходника

```
Add all constraints from the constraint container in the order that they appear there
```

<a id="sym-1394862"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::AddConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.h, строка 27 · prototype

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::AddConstraints(const TArrayView<Private::FPBDIslandConstraint * > & IslandConstraints)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394843)

Комментарий исходника

```
Add all constraints from an island (guaranteed to be from the same constraint container)
```

<a id="sym-1394863"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::AddBodies

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.h, строка 30 · prototype

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::AddBodies(FSolverBodyContainer & SolverBodyContainer)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394847)

Комментарий исходника

```
Set the bodies on the constraint from the constraint data solver
```

<a id="sym-1394864"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::GatherInput

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.h, строка 33 · prototype

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::GatherInput(const FReal Dt)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394848)

Комментарий исходника

```
Initialize the solver from the constraint data
```

<a id="sym-1394865"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::GatherInput

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.h, строка 34 · prototype

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::GatherInput(const FReal Dt,const int32 BeginIndex,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394849)

<a id="sym-1394866"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::ScatterOutput

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.h, строка 37 · prototype

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::ScatterOutput(const FReal Dt)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394850)

Комментарий исходника

```
Get the solver output that will be stored per constraint - applied force and torque
```

<a id="sym-1394867"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::ScatterOutput

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.h, строка 38 · prototype

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::ScatterOutput(const FReal Dt,const int32 BeginIndex,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394851)

<a id="sym-1394868"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.h, строка 41 · prototype

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::ApplyPositionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394852)

Комментарий исходника

```
Apply a single position solve iteration for all constraints
```

<a id="sym-1394869"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.h, строка 42 · prototype

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::ApplyPositionConstraints(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394853)

<a id="sym-1394870"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.h, строка 46 · prototype

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::ApplyVelocityConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394854)

Комментарий исходника

```
Apply a single velocity solve iteration for all constraints
Note: Currently not used for character ground constraints
```

<a id="sym-1394871"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.h, строка 47 · prototype

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::ApplyVelocityConstraints(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394855)

<a id="sym-1394872"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.h, строка 51 · prototype

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::ApplyProjectionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394856)

Комментарий исходника

```
Apply a single projection solve iteration for all constraints
Note: Currently not used for character ground constraints
```

<a id="sym-1394873"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.h, строка 52 · prototype

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::ApplyProjectionConstraints(const FReal Dt,const int32 It,const int32 NumIts,const int32 BeginIndex,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394857)

<a id="sym-1394874"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::ResetImpl

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.h, строка 55 · prototype

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::ResetImpl(const int32 InMaxConstraints)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394841)

<a id="sym-1394875"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::SupportsPartitioning

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.h, строка 56 · function

```
bool Chaos::Private::FCharacterGroundConstraintContainerSolver::SupportsPartitioning() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-1394876"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::SortConstraintsByPartitionIndex

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.h, строка 57 · prototype

```
bool Chaos::Private::FCharacterGroundConstraintContainerSolver::SortConstraintsByPartitionIndex(const TArray<int32> & PartitionIndices,const TArray<int32> & PrefixSum)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394845)

<a id="sym-1394877"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::GetAllConstrainedParticles

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.h, строка 58 · prototype

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::GetAllConstrainedParticles(TArray<const FGeometryParticleHandle * > & ParticleHandles) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394846)

<a id="sym-1394878"></a>

## Chaos::Private::FCharacterGroundConstraintContainerSolver::AddConstraint

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintContainerSolver.h, строка 60 · prototype

```
void Chaos::Private::FCharacterGroundConstraintContainerSolver::AddConstraint(FCharacterGroundConstraintHandle * Constraint)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394844)

<a id="sym-1394879"></a>

## Chaos::Private::GetRelativeRotation

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.cpp, строка 9 · function

```
FRotation3 Chaos::Private::GetRelativeRotation(const FRotation3 & From,const FRotation3 & To)
```

AST · строки 9–14

```
11 Объявляет — FReal DP = FRotation3::DotProduct(From, To);
12 Объявляет — FRotation3 RelRot = To * From.Inverse();
13 Возвращает DP < FReal(0.0f) ? -RelRot : RelRot
```

<a id="sym-1394880"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::FBodyData::FBodyData

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.cpp, строка 19 · function

```
Chaos::Private::FCharacterGroundConstraintSolver::FBodyData::FBodyData()
```

Границы Ctags · строки 19–25

```
23 Вызывает CharacterBody.Init()
24 Вызывает GroundBody.Init()
```

<a id="sym-1394881"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::FBodyData::Init

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.cpp, строка 27 · function

```
void Chaos::Private::FCharacterGroundConstraintSolver::FBodyData::Init(FSolverBody * InCharacterBody,FSolverBody * InGroundBody)
```

Границы Ctags · строки 27–36

```
29 Вызывает check(InCharacterBody != nullptr)
30 Вызывает CharacterBody.SetSolverBody(*InCharacterBody)
32 Если (InGroundBody != nullptr)
34   Вызывает GroundBody.SetSolverBody(*InGroundBody)
```

<a id="sym-1394882"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::FBodyData::Reset

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.cpp, строка 38 · function

```
void Chaos::Private::FCharacterGroundConstraintSolver::FBodyData::Reset()
```

Границы Ctags · строки 38–42

```
40 Вызывает CharacterBody.Reset()
41 Вызывает GroundBody.Reset()
```

<a id="sym-1394883"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::FImpulseData::FImpulseData

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.cpp, строка 47 · function

```
Chaos::Private::FCharacterGroundConstraintSolver::FImpulseData::FImpulseData()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 47–50

```
49 Вызывает Reset()
```

<a id="sym-1394884"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::FImpulseData::Reset

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.cpp, строка 52 · function

```
void Chaos::Private::FCharacterGroundConstraintSolver::FImpulseData::Reset()
```

Границы Ctags · строки 52–58

```
54 Записывает в LinearPositionImpulse значение FSolverVec3::ZeroVector
55 Записывает в AngularSwingImpulse значение FSolverVec3::ZeroVector
56 Записывает в AngularImpulse значение FSolverReal(0.0f)
57 Записывает в LinearCorrectionImpulse значение FSolverReal(0.0f)
```

<a id="sym-1394885"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::FConstraintData::FConstraintData

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.cpp, строка 63 · function

```
Chaos::Private::FCharacterGroundConstraintSolver::FConstraintData::FConstraintData()
```

Границы Ctags · строки 63–68

```
67 Пустое тело функции.
```

<a id="sym-1394886"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::FConstraintData::IsValid

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.cpp, строка 70 · function

```
bool Chaos::Private::FCharacterGroundConstraintSolver::FConstraintData::IsValid()
```

Результат определяет оператор > для левого операнда CharacterInvM и правого операнда 0.0f.

Границы Ctags · строки 70–73

```
72 Возвращает CharacterInvM > 0.0f
```

<a id="sym-1394887"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::SetBodies

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.cpp, строка 78 · function

```
void Chaos::Private::FCharacterGroundConstraintSolver::SetBodies(FSolverBody * CharacterSolverBody,FSolverBody * GroundSolverBody)
```

Передаёт управление BodyData.Init с аргументами CharacterSolverBody, GroundSolverBody. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает BodyData.Init(CharacterSolverBody, GroundSolverBody)
```

<a id="sym-1394888"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::Reset

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.cpp, строка 83 · function

```
void Chaos::Private::FCharacterGroundConstraintSolver::Reset()
```

Передаёт управление BodyData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает BodyData.Reset()
```

<a id="sym-1394889"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::GatherInput

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.cpp, строка 88 · function

```
void Chaos::Private::FCharacterGroundConstraintSolver::GatherInput(FReal Dt,const FCharacterGroundConstraintSettings & Settings,const FCharacterGroundConstraintDynamicData & Data)
```

AST · строки 88–284

```
90 Вызывает ImpulseData.Reset()
95 Объявляет — FReal CharacterInvM = BodyData.CharacterBody.InvM();
96 Объявляет — FSolverVec3 CharacterInvILocal = BodyData.CharacterBody.InvILocal();
98 Объявляет — FReal GroundInvM = 0.0;
100 Объявляет — const bool bTwoBody = BodyData.GroundBody.IsValid();
101 Если (bTwoBody && Settings.MaxCharacterGroundMassRatio > 0.0f && BodyData.GroundBody.InvM() > 0.0f)
103   Записывает в GroundInvM значение BodyData.GroundBody.InvM()
104   Объявляет — const FReal Ratio = GroundInvM / CharacterInvM;
105   Если (Ratio > Settings.MaxCharacterGroundMassRatio)
107     Объявляет — const FReal OldInvM = CharacterInvM;
108     Записывает в CharacterInvM значение GroundInvM / Settings.MaxCharacterGroundMassRatio
109     Обновляет CharacterInvILocal операцией *= с FSolverReal(CharacterInvM / OldInvM)
116 Объявляет — const FVec3 Character_X = BodyData.CharacterBody.X();
117 Объявляет — const FVec3 Character_P = BodyData.CharacterBody.P();
118 Объявляет — const FRotation3 Character_R(BodyData.CharacterBody.R());
119 Объявляет — const FRotation3 Character_Q(BodyData.CharacterBody.Q());
121 Объявляет — const FVec3 PC_Init = Character_X - FVec3(Settings.TargetHeight * Settings.VerticalAxis);
122 Объявляет — const FVec3 PG_Init = Character_X - FVec3(Data.GroundDistance * Settings.VerticalAxis);
123 Объявляет — const FRotation3 RelQuatCharacter = GetRelativeRotation(Character_R, Character_Q);
124 Объявляет — const FReal CharacterAngularDisplacement = RelQuatCharacter.ToRotationVector().Dot(Settings.VerticalAxis);
125 Объявляет — const FVec3 CharacterLinearDisplacement = FVec3(Character_P - Character_X);
127 Объявляет — FVec3 InitialError = FVec3(PC_Init - PG_Init);
128 Объявляет — FVec3 ProjectedError = InitialError + CharacterLinearDisplacement;
130 Объявляет — FReal TwoBodyEffectiveMass = 1.0 / CharacterInvM;
132 Объявляет — FMatrix33 GroundInvI(0.0);
133 Объявляет — FVec3 GroundNormal = Data.GroundNormal;
134 Объявляет — FVec3 GroundOffset = FVec3(ForceInitToZero);
136 Объявляет — FRotation3 RelQuatGround = FRotation3::Identity;
137 Объявляет — FVec3 GroundLinearDisplacement(ForceInitToZero);
138 Объявляет — FVec3 Ground_X(ForceInitToZero);
139 Объявляет — FVec3 Ground_P(ForceInitToZero);
140 Объявляет — FRotation3 Ground_Q(FRotation3::Identity);
142 Если (bTwoBody)
144   Записывает в Ground_X значение BodyData.GroundBody.X()
145   Записывает в Ground_P значение BodyData.GroundBody.P()
146   Записывает в Ground_Q значение FRotation3(BodyData.GroundBody.Q())
147   Объявляет — const FRotation3 Ground_R(BodyData.GroundBody.R());
148   Записывает в RelQuatGround значение GetRelativeRotation(Ground_R, Ground_Q)
150   Объявляет — const FVec3 RC_Init = FVec3(PC_Init - Ground_X);
151   Объявляет — const FVec3 RG_Init = FVec3(PG_Init - Ground_X);
153   Записывает в GroundLinearDisplacement значение FVec3(Ground_P - Ground_X) + RelQuatGround * RG_Init - RG_Init
154   Записывает в GroundOffset значение PC_Init + CharacterLinearDisplacement - Ground_P
155   Записывает в GroundNormal значение RelQuatGround * GroundNormal
156   Обновляет ProjectedError операцией -= с GroundLinearDisplacement
158   Записывает в GroundInvM значение BodyData.GroundBody.InvM()
159   Записывает в GroundInvI значение Utilities::ComputeWorldSpaceInertia(Ground_Q, BodyData.GroundBody.InvILocal())
160   Объявляет — const FVec3 R_Cross_N = GroundOffset.Cross(GroundNormal);
161   Записывает в TwoBodyEffectiveMass значение 1.0f / (CharacterInvM + GroundInvM + R_Cross_N.Dot(GroundInvI * R_Cross_N))
165 Объявляет — const FReal ProjectedOverlap = -ProjectedError.Dot(GroundNormal);
166 Объявляет — const bool WillOverlap = ProjectedOverlap > 0.0;
168 Объявляет — const FReal InitialOverlap = -InitialError.Dot(GroundNormal);
169 Объявляет — const bool CurrentlyOverlapping = InitialOverlap > 0.0f;
171 Объявляет — const bool NeedsCorrection = CurrentlyOverlapping && WillOverlap;
172 Записывает в CorrectionSolveFunction значение NeedsCorrection ? &SolveCorrectionSingleBody : &NoSolve
174 Если (CurrentlyOverlapping)
176   Объявляет — FReal DampingFactor = FMath::Clamp(Settings.DampingFactor, 0.0, 1.0);
177   Объявляет — FVec3 Diff = DampingFactor * InitialOverlap * GroundNormal;
178   Обновляет InitialError операцией += с Diff
179   Обновляет ProjectedError операцией += с Diff
183 Записывает в ConstraintData.CharacterInvM значение FSolverReal(CharacterInvM)
184 Записывает в ConstraintData.GroundInvM значение FSolverReal(GroundInvM)
185 Записывает в ConstraintData.GroundInvI значение FSolverMatrix33(GroundInvI)
186 Записывает в ConstraintData.EffectiveMassN значение FSolverReal(TwoBodyEffectiveMass)
187 Записывает в ConstraintData.Normal значение FSolverVec3(GroundNormal)
188 Записывает в ConstraintData.GroundOffset значение FSolverVec3(GroundOffset)
189 Записывает в ConstraintData.InitialError значение FSolverReal(InitialError.Dot(GroundNormal))
190 Записывает в ConstraintData.InitialProjectedError значение FSolverReal(ProjectedError.Dot(GroundNormal))
194 Объявляет — const Chaos::FMatrix33 CharacterInvInertia = Utilities::ComputeWorldSpaceInertia(Character_Q, CharacterInvILocal);
195 Записывает в ConstraintData.CharacterInvI значение FSolverMatrix33(CharacterInvInertia)
196 Записывает в ConstraintData.VerticalAxis значение FSolverVec3(Settings.VerticalAxis)
197 Записывает в ConstraintData.CharacterVerticalAxis значение FSolverVec3(Character_Q.RotateVector(FVector::UpVector))
202 Объявляет — FVec3 TargetDeltaPos = Data.TargetDeltaPosition;
203 Объявляет — FReal TargetDeltaFacing = Data.TargetDeltaFacing;
205 Если (BodyData.GroundBody.IsValid())
207   Записывает в TargetDeltaPos значение GroundLinearDisplacement + RelQuatGround * TargetDeltaPos
208   Обновляет TargetDeltaFacing операцией += с RelQuatGround.ToRotationVector().Dot(Settings.VerticalAxis)
213 Объявляет — const FReal DtSq = Dt * Dt;
214 Объявляет — bool bSliding = false;
215 Объявляет — FReal DP = FVec3::DotProduct(Settings.VerticalAxis, GroundNormal);
216 Если (DP <= Data.CosMaxWalkableSlopeAngle)
218   Объявляет — FVec3 UpSlope = Settings.VerticalAxis - DP * GroundNormal;
219   Вызывает UpSlope.Normalize()
220   Объявляет — FReal UpMotion = TargetDeltaPos.Dot(UpSlope);
221   Если (UpMotion > FReal(0.0))
223     Обновляет TargetDeltaPos операцией -= с UpMotion * FVec3(UpSlope)
225   Записывает в ConstraintData.RadialImpulseLimit значение FSolverReal(Settings.FrictionForceLimit * DtSq)
226   Записывает в bSliding значение true
228 Иначе
230   Записывает в ConstraintData.RadialImpulseLimit значение FSolverReal(Settings.RadialForceLimit * DtSq)
233 Объявляет — const FVec3 MotionTarget = Character_X + TargetDeltaPos;
234 Объявляет — const FVec3 MotionTargetError = FVec3(Character_P - MotionTarget);
235 Объявляет — const FReal MotionTargetAngularError = CharacterAngularDisplacement - TargetDeltaFacing;
237 Объявляет — FReal MotionTargetErrorSq = MotionTargetError.SizeSquared();
238 Объявляет — FReal MotionTargetDirSizeSq = MotionTargetErrorSq;
239 Объявляет — FVec3 MotionTargetDir = FVec3::ForwardVector;
240 Если (MotionTargetDirSizeSq > UE_SMALL_NUMBER)
242   Записывает в MotionTargetDir значение MotionTargetError * FMath::InvSqrt(MotionTargetDirSizeSq)
244 Иначе
246   Записывает в MotionTargetDirSizeSq значение TargetDeltaPos.SizeSquared()
247   Если (MotionTargetDirSizeSq > UE_SMALL_NUMBER)
249     Записывает в MotionTargetDir значение TargetDeltaPos * FMath::InvSqrt(MotionTargetDirSizeSq)
253 Записывает в ConstraintData.MassBiasT значение FSolverReal(Settings.MotionTargetMassBias)
255 Объявляет — FReal EffectiveMassT = 1.0 / CharacterInvM;
256 Объявляет — FReal EffectiveInertiaT = 1.0 / Settings.VerticalAxis.Dot(CharacterInvInertia * Settings.VerticalAxis);
257 Если (bTwoBody)
259   Объявляет — const FVec3 R_Cross_T = GroundOffset.Cross(MotionTargetDir);
260   Записывает в EffectiveMassT значение 1.0 / (CharacterInvM + ConstraintData.MassBiasT * (GroundInvM + R_Cross_T.Dot(GroundInvI * R_Cross_T)))
264 Если (!bSliding && (MotionTargetErrorSq > UE_SMALL_NUMBER))
266   Объявляет — const FSolverReal MotionTargetImpulse = FSolverReal(EffectiveMassT * Settings.RadialForceMotionTargetScaling * FMath::Sqrt(MotionTargetErrorSq));
267   Записывает в ConstraintData.RadialImpulseLimit значение ConstraintData.RadialImpulseLimit < MotionTargetImpulse ? MotionTargetImpulse : ConstraintData.RadialImpulseLimit
271 Записывает в ConstraintData.AngularTwistImpulseLimit значение FSolverReal(Settings.TwistTorqueLimit * DtSq)
272 Записывает в ConstraintData.AngularSwingImpulseLimit значение FSolverReal(Settings.SwingTorqueLimit * DtSq)
273 Записывает в ConstraintData.AssumedOnGroundHeight значение FSolverReal(Settings.AssumedOnGroundHeight)
274 Записывает в ConstraintData.MotionTargetError значение FSolverVec3(MotionTargetError)
275 Записывает в ConstraintData.MotionTargetAngularError значение FSolverReal(MotionTargetAngularError)
276 Записывает в ConstraintData.EffectiveMassT значение FSolverReal(EffectiveMassT)
278 Объявляет — FSolverVec3 FacingConstraintRotationAxis = FSolverVec3(Settings.VerticalAxis);
279 Вызывает FacingConstraintRotationAxis.Normalize()
281 Записывает в ConstraintData.EffectiveInertiaT значение FSolverReal(EffectiveInertiaT)
283 Записывает в PositionSolveFunction значение bTwoBody ? &SolvePositionTwoBody : SolvePositionSingleBody
```

<a id="sym-1394890"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::ScatterOutput

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.cpp, строка 286 · function

```
void Chaos::Private::FCharacterGroundConstraintSolver::ScatterOutput(FReal Dt,FVec3 & OutSolverAppliedForce,FVec3 & OutSolverAppliedTorque)
```

AST · строки 286–301

```
288 Если (Dt > UE_SMALL_NUMBER)
290   Объявляет — FReal FreqSq = 1.0 / (Dt * Dt);
291   Записывает в OutSolverAppliedForce значение FVec3(ImpulseData.LinearPositionImpulse + ImpulseData.LinearCorrectionImpulse * ConstraintData.Normal) * FreqSq
292   Записывает в OutSolverAppliedTorque значение FVec3(ImpulseData.AngularImpulse * ConstraintData.VerticalAxis + ImpulseData.AngularSwingImpulse) * FreqSq
294 Иначе
296   Записывает в OutSolverAppliedForce значение FVec3::ZeroVector
297   Записывает в OutSolverAppliedTorque значение FVec3::ZeroVector
299 Вызывает Reset()
```

<a id="sym-1394891"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::SetBodies

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 23 · prototype

```
void Chaos::Private::FCharacterGroundConstraintSolver::SetBodies(FSolverBody * CharacterSolverBody,FSolverBody * GroundSolverBody=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394887)

Комментарий исходника

```
Must call SetBodies and GatherInput before solve
```

<a id="sym-1394892"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::GatherInput

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 24 · prototype

```
void Chaos::Private::FCharacterGroundConstraintSolver::GatherInput(FReal Dt,const FCharacterGroundConstraintSettings & Settings,const FCharacterGroundConstraintDynamicData & Data)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394889)

<a id="sym-1394893"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::SolvePosition

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 27 · prototype

```
void Chaos::Private::FCharacterGroundConstraintSolver::SolvePosition()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394919)

Комментарий исходника

```
Solve function performs one iteration of the solver
```

<a id="sym-1394894"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::ScatterOutput

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 31 · prototype

```
void Chaos::Private::FCharacterGroundConstraintSolver::ScatterOutput(const FReal Dt,FVec3 & OutSolverAppliedForce,FVec3 & OutSolverAppliedTorque)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394890)

Комментарий исходника

```
Gets the solver output as a force and torque in units ML/T^2 and ML^2/T^2 respectively
and resets the solver
```

<a id="sym-1394895"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::Reset

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 33 · prototype

```
void Chaos::Private::FCharacterGroundConstraintSolver::Reset()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394888)

<a id="sym-1394896"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::GetLinearImpulse

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 36 · prototype

```
FVec3 Chaos::Private::FCharacterGroundConstraintSolver::GetLinearImpulse(FReal Dt) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394913)

Комментарий исходника

```
Gets the solver linear displacement for this constraint and converts to an impulse in units of ML/T
```

<a id="sym-1394897"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::GetAngularImpulse

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 39 · prototype

```
FVec3 Chaos::Private::FCharacterGroundConstraintSolver::GetAngularImpulse(FReal Dt) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394914)

Комментарий исходника

```
Gets the solver angular displacement for this constraint and converts to an impulse in units of ML/T
```

<a id="sym-1394898"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::ProjectOntoPlane

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 44 · prototype

```
FSolverVec3 Chaos::Private::FCharacterGroundConstraintSolver::ProjectOntoPlane(const FSolverVec3 & Vector,const FSolverVec3 & PlaneNormal)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394915)

Комментарий исходника

```
Utility functions
```

<a id="sym-1394899"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::ClampMagnitude

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 45 · prototype

```
FSolverVec3 Chaos::Private::FCharacterGroundConstraintSolver::ClampMagnitude(const FSolverVec3 & Vector,const FSolverReal & Max)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394916)

<a id="sym-1394900"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::ClampAbs

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 46 · prototype

```
FSolverReal Chaos::Private::FCharacterGroundConstraintSolver::ClampAbs(const FSolverReal & Value,const FSolverReal & Max)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394917)

<a id="sym-1394901"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::FBodyData::FBodyData

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 51 · prototype

```
Chaos::Private::FCharacterGroundConstraintSolver::FBodyData::FBodyData()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394880)

<a id="sym-1394902"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::FBodyData::Init

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 52 · prototype

```
void Chaos::Private::FCharacterGroundConstraintSolver::FBodyData::Init(FSolverBody * InCharacterBody,FSolverBody * InGroundBody)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394881)

<a id="sym-1394903"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::FBodyData::IsTwoBody

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 53 · prototype

```
bool Chaos::Private::FCharacterGroundConstraintSolver::FBodyData::IsTwoBody()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394918)

<a id="sym-1394904"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::FBodyData::Reset

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 54 · prototype

```
void Chaos::Private::FCharacterGroundConstraintSolver::FBodyData::Reset()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394882)

<a id="sym-1394905"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::FImpulseData::FImpulseData

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 63 · prototype

```
Chaos::Private::FCharacterGroundConstraintSolver::FImpulseData::FImpulseData()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394883)

<a id="sym-1394906"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::FImpulseData::Reset

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 64 · prototype

```
void Chaos::Private::FCharacterGroundConstraintSolver::FImpulseData::Reset()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394884)

<a id="sym-1394907"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::FConstraintData::FConstraintData

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 75 · prototype

```
Chaos::Private::FCharacterGroundConstraintSolver::FConstraintData::FConstraintData()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394885)

<a id="sym-1394908"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::FConstraintData::IsValid

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 76 · prototype

```
bool Chaos::Private::FCharacterGroundConstraintSolver::FConstraintData::IsValid()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394886)

<a id="sym-1394909"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::SolveCorrectionSingleBody

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 112 · prototype

```
void Chaos::Private::FCharacterGroundConstraintSolver::SolveCorrectionSingleBody(const FConstraintData & ConstraintData,FBodyData & BodyData,FImpulseData & ImpulseData)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394920)

<a id="sym-1394910"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::SolvePositionSingleBody

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 113 · prototype

```
void Chaos::Private::FCharacterGroundConstraintSolver::SolvePositionSingleBody(const FConstraintData & ConstraintData,FBodyData & BodyData,FImpulseData & ImpulseData)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394921)

<a id="sym-1394911"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::SolvePositionTwoBody

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 114 · prototype

```
void Chaos::Private::FCharacterGroundConstraintSolver::SolvePositionTwoBody(const FConstraintData & ConstraintData,FBodyData & BodyData,FImpulseData & ImpulseData)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394922)

<a id="sym-1394912"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::NoSolve

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 115 · function

```
void Chaos::Private::FCharacterGroundConstraintSolver::NoSolve(const FConstraintData &,FBodyData &,FImpulseData &)
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-1394913"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::GetLinearImpulse

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 121 · function

```
FVec3 Chaos::Private::FCharacterGroundConstraintSolver::GetLinearImpulse(FReal Dt) const
```

AST · строки 121–124

```
123 Возвращает Dt > UE_SMALL_NUMBER ? FVec3(ImpulseData.LinearPositionImpulse + ImpulseData.LinearCorrectionImpulse * ConstraintData.Normal) / Dt : FVec3::ZeroVector
```

<a id="sym-1394914"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::GetAngularImpulse

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 126 · function

```
FVec3 Chaos::Private::FCharacterGroundConstraintSolver::GetAngularImpulse(FReal Dt) const
```

AST · строки 126–129

```
128 Возвращает Dt > UE_SMALL_NUMBER ? FVec3(ImpulseData.AngularImpulse * ConstraintData.VerticalAxis) / Dt : FVec3::ZeroVector
```

<a id="sym-1394915"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::ProjectOntoPlane

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 134 · function

```
FSolverVec3 Chaos::Private::FCharacterGroundConstraintSolver::ProjectOntoPlane(const FSolverVec3 & Vector,const FSolverVec3 & PlaneNormal)
```

Границы Ctags · строки 134–137

```
136 Возвращает Vector - FSolverVec3::DotProduct(Vector, PlaneNormal) * PlaneNormal
```

<a id="sym-1394916"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::ClampMagnitude

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 139 · function

```
FSolverVec3 Chaos::Private::FCharacterGroundConstraintSolver::ClampMagnitude(const FSolverVec3 & Vector,const FSolverReal & Max)
```

Границы Ctags · строки 139–159

```
141 Объявляет — const FSolverReal MagSq = Vector.SizeSquared();
142 Объявляет — const FSolverReal MaxSq = Max * Max;
143 Если (MagSq > MaxSq)
145   Если (MaxSq > UE_SMALL_NUMBER)
147     Возвращает Vector * FMath::InvSqrt(MagSq) * Max
150   Иначе
152     Возвращает FSolverVec3::ZeroVector
155 Иначе
157   Возвращает Vector
```

<a id="sym-1394917"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::ClampAbs

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 161 · function

```
FSolverReal Chaos::Private::FCharacterGroundConstraintSolver::ClampAbs(const FSolverReal & Value,const FSolverReal & Max)
```

Границы Ctags · строки 161–164

```
163 Возвращает Value > Max ? Max : (Value < -Max ? -Max : Value)
```

<a id="sym-1394918"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::FBodyData::IsTwoBody

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 169 · function

```
bool Chaos::Private::FCharacterGroundConstraintSolver::FBodyData::IsTwoBody()
```

Границы Ctags · строки 169–172

```
171 Возвращает GroundBody.IsValid() && GroundBody.IsDynamic()
```

<a id="sym-1394919"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::SolvePosition

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 177 · function

```
void Chaos::Private::FCharacterGroundConstraintSolver::SolvePosition()
```

AST · строки 177–186

```
179 Вызывает check(ConstraintData.IsValid())
184 Вызывает (*CorrectionSolveFunction)(ConstraintData, BodyData, ImpulseData)
185 Вызывает (*PositionSolveFunction)(ConstraintData, BodyData, ImpulseData)
```

<a id="sym-1394920"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::SolveCorrectionSingleBody

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 188 · function

```
void Chaos::Private::FCharacterGroundConstraintSolver::SolveCorrectionSingleBody(const FConstraintData & ConstraintData,FBodyData & BodyData,FImpulseData & ImpulseData)
```

AST · строки 188–198

```
190 Объявляет — constexpr FSolverReal Zero(0.0f);
191 Объявляет — const FSolverReal Error = ConstraintData.Normal.Dot(BodyData.CharacterBody.CP()) + ConstraintData.InitialError;
192 Если (Error < Zero)
194   Объявляет — const FSolverReal Delta = -Error / ConstraintData.CharacterInvM;
195   Обновляет ImpulseData.LinearCorrectionImpulse операцией += с Delta
196   Вызывает BodyData.CharacterBody.ApplyPositionCorrectionDelta(FSolverVec3(ConstraintData.CharacterInvM * Delta * ConstraintData.Normal))
```

<a id="sym-1394921"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::SolvePositionSingleBody

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 200 · function

```
void Chaos::Private::FCharacterGroundConstraintSolver::SolvePositionSingleBody(const FConstraintData & ConstraintData,FBodyData & BodyData,FImpulseData & ImpulseData)
```

AST · строки 200–248

```
202 Объявляет — constexpr FSolverReal Zero(0.0f);
203 Объявляет — constexpr FSolverReal SizeSqTolerance(UE_SMALL_NUMBER);
206 Объявляет — const FSolverReal Error = ConstraintData.Normal.Dot(BodyData.CharacterBody.DP()) + ConstraintData.InitialProjectedError;
207 Если (Error < Zero)
209   Объявляет — const FSolverVec3 Delta = -(Error / ConstraintData.CharacterInvM) * ConstraintData.Normal;
210   Обновляет ImpulseData.LinearPositionImpulse операцией += с Delta
211   Вызывает BodyData.CharacterBody.ApplyPositionDelta(FSolverVec3(ConstraintData.CharacterInvM * Delta))
215 Объявляет — FSolverVec3 NewCharacterVerticalAxis = ConstraintData.CharacterVerticalAxis + BodyData.CharacterBody.DQ().Cross(ConstraintData.CharacterVerticalAxis);
216 Вызывает NewCharacterVerticalAxis.Normalize()
217 Объявляет — const FSolverVec3 CrossProd = NewCharacterVerticalAxis.Cross(ConstraintData.VerticalAxis);
218 Объявляет — const FSolverReal SizeSq = CrossProd.SizeSquared();
219 Если (SizeSq > SizeSqTolerance)
221   Объявляет — const FSolverVec3 AngAxis = CrossProd * FMath::InvSqrt(SizeSq);
222   Объявляет — const FSolverReal AngResistance = FSolverReal(1.0f) / (ConstraintData.CharacterInvI * AngAxis).Dot(AngAxis);
223   Объявляет — const FSolverVec3 NewSwingImpulse = ClampMagnitude(ImpulseData.AngularSwingImpulse + AngResistance * FMath::Asin(FMath::Sqrt(SizeSq)) * AngAxis, ConstraintData.AngularSwingImpulseLimit);
224   Объявляет — const FSolverVec3 Delta = NewSwingImpulse - ImpulseData.AngularSwingImpulse;
225   Записывает в ImpulseData.AngularSwingImpulse значение NewSwingImpulse
226   Вызывает BodyData.CharacterBody.ApplyRotationDelta(FSolverVec3(ConstraintData.CharacterInvI * Delta))
229 Объявляет — const FSolverReal NormalImpulse = FSolverVec3::DotProduct(ImpulseData.LinearPositionImpulse, ConstraintData.Normal);
230 Объявляет — const FSolverReal MinNormalImpulse(0.0f);
231 Если (((NormalImpulse + ImpulseData.LinearCorrectionImpulse) > MinNormalImpulse) || Error < ConstraintData.AssumedOnGroundHeight)
234   Объявляет — const FSolverVec3 MotionTargetError = ProjectOntoPlane(BodyData.CharacterBody.DP() + ConstraintData.MotionTargetError, ConstraintData.Normal);
235   Объявляет — const FSolverVec3 InitialMotionTargetImpulse = ProjectOntoPlane(ImpulseData.LinearPositionImpulse, ConstraintData.Normal);
236   Объявляет — FSolverVec3 NewMotionTargetImpulse = ClampMagnitude(InitialMotionTargetImpulse - MotionTargetError / ConstraintData.CharacterInvM, ConstraintData.RadialImpulseLimit);
237   Объявляет — const FSolverVec3 Delta = NewMotionTargetImpulse - InitialMotionTargetImpulse;
238   Обновляет ImpulseData.LinearPositionImpulse операцией += с Delta
239   Вызывает BodyData.CharacterBody.ApplyPositionDelta(FSolverVec3(ConstraintData.CharacterInvM * Delta))
242   Объявляет — const FSolverReal MotionTargetAngularError = ConstraintData.MotionTargetAngularError + ConstraintData.VerticalAxis.Dot(BodyData.CharacterBody.DQ());
243   Объявляет — const FSolverReal NewAngularImpulse = ClampAbs(ImpulseData.AngularImpulse - ConstraintData.EffectiveInertiaT * MotionTargetAngularError, ConstraintData.AngularTwistImpulseLimit);
244   Объявляет — const FSolverReal AngularDelta = NewAngularImpulse - ImpulseData.AngularImpulse;
245   Обновляет ImpulseData.AngularImpulse операцией += с AngularDelta
246   Вызывает BodyData.CharacterBody.ApplyRotationDelta(FSolverVec3(ConstraintData.CharacterInvI * AngularDelta * ConstraintData.VerticalAxis))
```

<a id="sym-1394922"></a>

## Chaos::Private::FCharacterGroundConstraintSolver::SolvePositionTwoBody

Source/Runtime/Experimental/Chaos/Private/Chaos/Character/CharacterGroundConstraintSolver.h, строка 250 · function

```
void Chaos::Private::FCharacterGroundConstraintSolver::SolvePositionTwoBody(const FConstraintData & ConstraintData,FBodyData & BodyData,FImpulseData & ImpulseData)
```

AST · строки 250–306

```
252 Объявляет — constexpr FSolverReal Zero(0.0f);
253 Объявляет — constexpr FSolverReal SizeSqTolerance(UE_SMALL_NUMBER);
256 Объявляет — const FSolverReal Error = ConstraintData.Normal.Dot(BodyData.CharacterBody.DP() - BodyData.GroundBody.DP() - BodyData.GroundBody.DQ().Cross(ConstraintData.GroundOffset)) + ConstraintData.InitialProjectedError;
257 Если (Error < Zero)
259   Объявляет — const FSolverVec3 Delta = -ConstraintData.EffectiveMassN * Error * ConstraintData.Normal;
260   Обновляет ImpulseData.LinearPositionImpulse операцией += с Delta
261   Вызывает BodyData.CharacterBody.ApplyPositionDelta(FSolverVec3(ConstraintData.CharacterInvM * Delta))
262   Вызывает BodyData.GroundBody.ApplyPositionDelta(FSolverVec3(-ConstraintData.GroundInvM * Delta))
263   Вызывает BodyData.GroundBody.ApplyRotationDelta(FSolverVec3(-ConstraintData.GroundInvI * ConstraintData.GroundOffset.Cross(Delta)))
267 Объявляет — FSolverVec3 NewCharacterVerticalAxis = ConstraintData.CharacterVerticalAxis + BodyData.CharacterBody.DQ().Cross(ConstraintData.CharacterVerticalAxis);
268 Вызывает NewCharacterVerticalAxis.Normalize()
269 Объявляет — const FSolverVec3 CrossProd = NewCharacterVerticalAxis.Cross(ConstraintData.VerticalAxis);
270 Объявляет — const FSolverReal SizeSq = CrossProd.SizeSquared();
271 Если (SizeSq > SizeSqTolerance)
273   Объявляет — const FSolverVec3 AngAxis = CrossProd * FMath::InvSqrt(SizeSq);
274   Объявляет — const FSolverReal AngResistance = FSolverReal(1.0f) / (ConstraintData.CharacterInvI * AngAxis).Dot(AngAxis);
275   Объявляет — const FSolverVec3 NewSwingImpulse = ClampMagnitude(ImpulseData.AngularSwingImpulse + AngResistance * FMath::Asin(FMath::Sqrt(SizeSq)) * AngAxis, ConstraintData.AngularSwingImpulseLimit);
276   Объявляет — const FSolverVec3 Delta = NewSwingImpulse - ImpulseData.AngularSwingImpulse;
277   Записывает в ImpulseData.AngularSwingImpulse значение NewSwingImpulse
278   Вызывает BodyData.CharacterBody.ApplyRotationDelta(FSolverVec3(ConstraintData.CharacterInvI * Delta))
281 Объявляет — const FSolverReal NormalImpulse = FSolverVec3::DotProduct(ImpulseData.LinearPositionImpulse, ConstraintData.Normal);
282 Объявляет — const FSolverReal MinNormalImpulse(0.0f);
283 Если (((NormalImpulse + ImpulseData.LinearCorrectionImpulse) > MinNormalImpulse) || Error < ConstraintData.AssumedOnGroundHeight)
286   Объявляет — const FSolverVec3 MotionTargetError = ProjectOntoPlane(BodyData.CharacterBody.DP() - BodyData.GroundBody.DP() - BodyData.GroundBody.DQ().Cross(ConstraintData.GroundOffset) + ConstraintData.MotionTargetError, ConstraintData.Normal);
287   Объявляет — const FSolverVec3 InitialMotionTargetImpulse = ProjectOntoPlane(ImpulseData.LinearPositionImpulse, ConstraintData.Normal);
288   Объявляет — FSolverVec3 NewMotionTargetImpulse = ClampMagnitude(InitialMotionTargetImpulse - ConstraintData.EffectiveMassT * MotionTargetError, ConstraintData.RadialImpulseLimit);
289   Объявляет — const FSolverVec3 Delta = NewMotionTargetImpulse - InitialMotionTargetImpulse;
290   Обновляет ImpulseData.LinearPositionImpulse операцией += с Delta
291   Вызывает BodyData.CharacterBody.ApplyPositionDelta(FSolverVec3(ConstraintData.CharacterInvM * Delta))
292   Вызывает BodyData.GroundBody.ApplyPositionDelta(FSolverVec3(-ConstraintData.MassBiasT * ConstraintData.GroundInvM * Delta))
293   Вызывает BodyData.GroundBody.ApplyRotationDelta(FSolverVec3(-ConstraintData.MassBiasT * ConstraintData.GroundInvI * ConstraintData.GroundOffset.Cross(Delta)))
300   Объявляет — const FSolverReal MotionTargetAngularError = ConstraintData.MotionTargetAngularError + ConstraintData.VerticalAxis.Dot(BodyData.CharacterBody.DQ() - BodyData.GroundBody.DQ());
301   Объявляет — const FSolverReal NewAngularImpulse = ClampAbs(ImpulseData.AngularImpulse - ConstraintData.EffectiveInertiaT * MotionTargetAngularError, ConstraintData.AngularTwistImpulseLimit);
302   Объявляет — const FSolverReal AngularDelta = NewAngularImpulse - ImpulseData.AngularImpulse;
303   Обновляет ImpulseData.AngularImpulse операцией += с AngularDelta
304   Вызывает BodyData.CharacterBody.ApplyRotationDelta(FSolverVec3(ConstraintData.CharacterInvI * AngularDelta * ConstraintData.VerticalAxis))
```

<a id="sym-1394923"></a>

## Chaos::__anon69dd59d00111::GetParticleRigidFrameInClusterUnion

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 51 · function

```
FRigidTransform3 Chaos::__anon69dd59d00111::GetParticleRigidFrameInClusterUnion(FPBDRigidParticleHandle * Child,const FRigidTransform3 & ClusterWorldTM)
```

AST · строки 51–66

```
53 Объявляет — FRigidTransform3 Frame = FRigidTransform3::Identity;
55 Если (FPBDRigidClusteredParticleHandle* ClusterChild = Child->CastToClustered(); ClusterChild && ClusterChild->IsChildToParentLocked())
57   Записывает в Frame значение ClusterChild->ChildToParent()
59 Иначе
61   Объявляет — const FRigidTransform3 ChildWorldTM(Child->GetX(), Child->GetR());
62   Записывает в Frame значение ChildWorldTM.GetRelativeTransform(ClusterWorldTM)
65 Возвращает Frame
```

<a id="sym-1394924"></a>

## Chaos::__anon69dd59d00111::AddParticleToConnectionGraph

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 68 · function

```
void Chaos::__anon69dd59d00111::AddParticleToConnectionGraph(FRigidClustering & Clustering,FClusterUnion & ClusterUnion,FPBDRigidParticleHandle * Particle)
```

AST · строки 68–179

```
70 Если (!ClusterUnion.ChildParticles.IsEmpty() && ClusterUnion.Geometry->GetType() == ImplicitObjectType::Union)
72   Объявляет — constexpr FReal kAddThickness = 5.0;
73   Объявляет — const FRigidTransform3 ClusterWorldTM(ClusterUnion.InternalCluster->GetX(), ClusterUnion.InternalCluster->GetR());
76   Объявляет — const FImplicitObjectUnion& ShapeUnion = ClusterUnion.Geometry->GetObjectChecked<FImplicitObjectUnion>();
77   Объявляет — const FRigidTransform3 FromTransform = GetParticleRigidFrameInClusterUnion(Particle, ClusterWorldTM);
78   Объявляет — FAABB3 ParticleLocalBounds = Particle->GetGeometry()->BoundingBox().TransformedAABB(FromTransform);
79   Вызывает ParticleLocalBounds.Thicken(kAddThickness)
81   Вызывает ShapeUnion.VisitOverlappingLeafObjects( ParticleLocalBounds, [&Clustering, &ClusterUnion, &FromTransform, Particle, kAddThickness](const FImplicitObject* ToGeom, const FRigidTransform3& ToTransform, const int32 RootObjectIndex, const int32 ObjectIndex, const int32 LeafObjectIndex) { check(ToGeom != nullptr); // RootObjectIndex is the index in the cluster union. // NOTE: This will need to be re-thought if we ever decide to make the mapping between child shapes and child particles not 1-to-1 (e.g. if we ever attempt to simplify the cluster union shape). // Ignore intersections against the same particle since we just added the particle (potentially) into the geometry. if ((RootObjectIndex >= ClusterUnion.ChildParticles.Num()) || ((RootObjectIndex < ClusterUnion.ChildParticles.Num()) && (Particle == ClusterUnion.ChildParticles[RootObjectIndex]))) { return; } FAABB3 ToAABB = ToGeom->CalculateTransformedBounds(ToTransform); ToAABB.Thicken(kAddThickness); bool bOverlap = false; if (ToGeom->GetType() == ImplicitObjectType::LevelSet) { const FShapesArray& AllFromShapes = Particle->ShapesArray(); for (int32 FromIndex = 0; FromIndex < AllFromShapes.Num(); ++FromIndex) { if (AllFromShapes[FromIndex]) { const FPerShapeData& FromShape = *AllFromShapes[FromIndex]; if (const FImplicitObject* FromGeom = FromShape.GetGeometry()) { FAABB3 FromAABB = FromGeom->CalculateTransformedBounds(FromTransform); FromAABB.Thicken(kAddThickness); // First sanity check to see if the two shape AABB's intersect.
										if (FromAABB.Intersects(ToAABB))
										{
											// level set have missing implementation for some of the shapes at the moment 
											// for now we stop at the AABB test 
											bOverlap = true;
											break;
										}
									}
								}
							}
						}
						else
						{
							bOverlap = Utilities::CastHelper(*ToGeom, ToTransform,
								[Particle, &FromTransform, &ToAABB, kAddThickness](const auto& ToGeomDowncast, const FRigidTransform3& FinalToTransform)
								{
									const FShapesArray& AllFromShapes = Particle->ShapesArray();
									for (int32 FromIndex = 0; FromIndex < AllFromShapes.Num(); ++FromIndex)
									{
										if (!AllFromShapes[FromIndex])
										{
											continue;
										}

										const FPerShapeData& FromShape = *AllFromShapes[FromIndex];
										const FImplicitObject* FromGeom = FromShape.GetGeometry();

										if (!FromGeom)
										{
											continue;
										}

										FAABB3 FromAABB = FromGeom->CalculateTransformedBounds(FromTransform);
										FromAABB.Thicken(kAddThickness);

										// First sanity check to see if the two shape AABB's intersect. if (!FromAABB.Intersects(ToAABB)) { continue; } // Now do a more accurate overlap check between the two shapes. // Note that passing MTD here is critical as it gets us a more accurate check for some reason... FMTDInfo MTDInfo; if (OverlapQuery(*FromGeom, FromTransform, ToGeomDowncast, FinalToTransform, kAddThickness, &MTDInfo)) { return true; } else { continue; } } return false; }); } if (bOverlap) { FPBDRigidParticleHandle* OtherParticle = ClusterUnion.ChildParticles[RootObjectIndex]; Clustering.CreateNodeConnection(Particle, OtherParticle); } } )
```

<a id="sym-1394925"></a>

## Chaos::__anon69dd59d00111::AddParticleToConnectionGraph::__anon69dd59d00202

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 84 · function

```
Chaos::__anon69dd59d00111::AddParticleToConnectionGraph::__anon69dd59d00202(const FImplicitObject* ToGeom, const FRigidTransform3& ToTransform, const int32 RootObjectIndex, const int32 ObjectIndex, const int32 LeafObjectIndex)
```

Лямбда AST · строки 84–176

```
83 Захват лямбды — [&Clustering, &ClusterUnion, &FromTransform, Particle, kAddThickness]
85 Вызывает check(ToGeom != nullptr)
90 Если ((RootObjectIndex >= ClusterUnion.ChildParticles.Num()) || ((RootObjectIndex < ClusterUnion.ChildParticles.Num()) && (Particle == ClusterUnion.ChildParticles[RootObjectIndex])))
92   Завершает вызов без значения
95 Объявляет — FAABB3 ToAABB = ToGeom->CalculateTransformedBounds(ToTransform);
96 Вызывает ToAABB.Thicken(kAddThickness)
99 Объявляет — bool bOverlap = false;
100 Если (ToGeom->GetType() == ImplicitObjectType::LevelSet)
102   Объявляет — const FShapesArray& AllFromShapes = Particle->ShapesArray();
103   Цикл — for (int32 FromIndex = 0; FromIndex < AllFromShapes.Num(); ++FromIndex)
105     Если (AllFromShapes[FromIndex])
107       Объявляет — const FPerShapeData& FromShape = *AllFromShapes[FromIndex];
108       Если (const FImplicitObject* FromGeom = FromShape.GetGeometry())
110         Объявляет — FAABB3 FromAABB = FromGeom->CalculateTransformedBounds(FromTransform);
111         Вызывает FromAABB.Thicken(kAddThickness)
114         Если (FromAABB.Intersects(ToAABB))
118           Записывает в bOverlap значение true
119           Выходит из ближайшего цикла или switch — break;
125 Иначе
127   Записывает в bOverlap значение Utilities::CastHelper(*ToGeom, ToTransform, [Particle, &FromTransform, &ToAABB, kAddThickness](const auto& ToGeomDowncast, const FRigidTransform3& FinalToTransform) { const FShapesArray& AllFromShapes = Particle->ShapesArray(); for (int32 FromIndex = 0; FromIndex < AllFromShapes.Num(); ++FromIndex) { if (!AllFromShapes[FromIndex]) { continue; } const FPerShapeData& FromShape = *AllFromShapes[FromIndex]; const FImplicitObject* FromGeom = FromShape.GetGeometry(); if (!FromGeom) { continue; } FAABB3 FromAABB = FromGeom->CalculateTransformedBounds(FromTransform); FromAABB.Thicken(kAddThickness); // First sanity check to see if the two shape AABB's intersect. if (!FromAABB.Intersects(ToAABB)) { continue; } // Now do a more accurate overlap check between the two shapes. // Note that passing MTD here is critical as it gets us a more accurate check for some reason... FMTDInfo MTDInfo; if (OverlapQuery(*FromGeom, FromTransform, ToGeomDowncast, FinalToTransform, kAddThickness, &MTDInfo)) { return true; } else { continue; } } return false; })
171 Если (bOverlap)
173   Объявляет — FPBDRigidParticleHandle* OtherParticle = ClusterUnion.ChildParticles[RootObjectIndex];
174   Вызывает Clustering.CreateNodeConnection(Particle, OtherParticle)
```

<a id="sym-1394926"></a>

## Chaos::__anon69dd59d00111::AddParticleToConnectionGraph::__anon69dd59d00202::__anon69dd59d00302

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 129 · function

```
Chaos::__anon69dd59d00111::AddParticleToConnectionGraph::__anon69dd59d00202::__anon69dd59d00302(const auto& ToGeomDowncast, const FRigidTransform3& FinalToTransform)
```

Лямбда AST · строки 129–169

```
128 Захват лямбды — [Particle, &FromTransform, &ToAABB, kAddThickness]
130 Объявляет — const FShapesArray& AllFromShapes = Particle->ShapesArray();
131 Цикл — for (int32 FromIndex = 0; FromIndex < AllFromShapes.Num(); ++FromIndex)
133   Если (!AllFromShapes[FromIndex])
135     Переходит к следующей итерации — continue;
138   Объявляет — const FPerShapeData& FromShape = *AllFromShapes[FromIndex];
139   Объявляет — const FImplicitObject* FromGeom = FromShape.GetGeometry();
141   Если (!FromGeom)
143     Переходит к следующей итерации — continue;
146   Объявляет — FAABB3 FromAABB = FromGeom->CalculateTransformedBounds(FromTransform);
147   Вызывает FromAABB.Thicken(kAddThickness)
150   Если (!FromAABB.Intersects(ToAABB))
152     Переходит к следующей итерации — continue;
157   Объявляет — FMTDInfo MTDInfo;
158   Если (OverlapQuery(*FromGeom, FromTransform, ToGeomDowncast, FinalToTransform, kAddThickness, &MTDInfo))
160     Возвращает true
162   Иначе
164     Переходит к следующей итерации — continue;
168 Возвращает false
```

<a id="sym-1394927"></a>

## Chaos::__anon69dd59d00111::RemoveClusterUnionEdges

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 181 · function

```
void Chaos::__anon69dd59d00111::RemoveClusterUnionEdges(FRigidClustering & Clustering,FClusterUnion & ClusterUnion,FPBDRigidParticleHandle * ParticleHandle)
```

AST · строки 181–222

```
183 Если (!ParticleHandle)
185   Завершает вызов без значения
188 Вызывает Clustering.RemoveNodeConnections(ParticleHandle)
190 Если (FClusterUnionParticleProperties* Properties = ClusterUnion.ChildProperties.Find(ParticleHandle))
192   Записывает в Properties->bEdgesAreGenerated значение false
195 Если (bChaosClusterUnionGenerateInterclusterEdges)
197   Если (FPBDRigidClusteredParticleHandle* ClusterParticle = ParticleHandle->CastToClustered())
199     Если (TArray<FPBDRigidParticleHandle*>* AllChildren = Clustering.GetChildrenMap().Find(ClusterParticle))
201       Перебор — for (FPBDRigidParticleHandle* Child : *AllChildren)
203         Если (!Child)
205           Переходит к следующей итерации — continue;
208         Если (FPBDRigidClusteredParticleHandle* ClusterChild = Child->CastToClustered())
210           Вызывает Clustering.RemoveFilteredNodeConnections( ClusterChild, [Child](const FConnectivityEdge& Edge) { return IsInterclusterEdge(*Child, Edge); } )
```

<a id="sym-1394928"></a>

## Chaos::__anon69dd59d00111::RemoveClusterUnionEdges::__anon69dd59d00402

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 213 · function

```
Chaos::__anon69dd59d00111::RemoveClusterUnionEdges::__anon69dd59d00402(const FConnectivityEdge& Edge)
```

Лямбда AST · строки 213–215

```
212 Захват лямбды — [Child]
214 Возвращает IsInterclusterEdge(*Child, Edge)
```

<a id="sym-1394929"></a>

## Chaos::__anon69dd59d00111::GenerateConnectionGraph

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 224 · function

```
void Chaos::__anon69dd59d00111::GenerateConnectionGraph(FRigidClustering & Clustering,FClusterUnion & ClusterUnion)
```

AST · строки 224–231

```
226 Перебор — for (FPBDRigidParticleHandle* ChildParticle : ClusterUnion.ChildParticles)
228   Вызывает RemoveClusterUnionEdges(Clustering, ClusterUnion, ChildParticle)
229   Вызывает AddParticleToConnectionGraph(Clustering, ClusterUnion, ChildParticle)
```

<a id="sym-1394930"></a>

## Chaos::__anon69dd59d00111::GetParentParticleInClusterUnion

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 233 · function

```
FPBDRigidClusteredParticleHandle * Chaos::__anon69dd59d00111::GetParentParticleInClusterUnion(const FClusterUnion & ClusterUnion,FPBDRigidClusteredParticleHandle * Particle)
```

AST · строки 233–246

```
235 Если (!Particle)
237   Возвращает nullptr
240 Если (Particle->Parent() == ClusterUnion.InternalCluster)
242   Возвращает Particle
245 Возвращает GetParentParticleInClusterUnion(ClusterUnion, Particle->Parent())
```

<a id="sym-1394931"></a>

## Chaos::__anon69dd59d00111::GetGCProxy

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 248 · function

```
FGeometryCollectionPhysicsProxy * Chaos::__anon69dd59d00111::GetGCProxy(FPBDRigidParticleHandle * Particle)
```

AST · строки 248–258

```
250 Если (IPhysicsProxyBase* Proxy = Particle->PhysicsProxy())
252   Если (Proxy->GetType() == FGeometryCollectionPhysicsProxy::ConcreteType())
254     Возвращает static_cast<FGeometryCollectionPhysicsProxy*>(Proxy)
257 Возвращает nullptr
```

<a id="sym-1394932"></a>

## Chaos::FClusterUnion::GetPendingGeometryOperationParticles

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 261 · function

```
const TArray<FPBDRigidParticleHandle * > & Chaos::FClusterUnion::GetPendingGeometryOperationParticles(EClusterUnionGeometryOperation Op) const
```

Границы Ctags · строки 261–269

```
263 Объявляет — static TArray<FPBDRigidParticleHandle*> EmptyArray;
264 Если (const TArray<FPBDRigidParticleHandle*>* Results = PendingGeometryOperations.Find(Op))
266   Возвращает *Results
268 Возвращает EmptyArray
```

<a id="sym-1394933"></a>

## Chaos::FClusterUnion::AddPendingGeometryOperation

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 271 · function

```
void Chaos::FClusterUnion::AddPendingGeometryOperation(EClusterUnionGeometryOperation Op,FPBDRigidParticleHandle * Particle)
```

AST · строки 271–274

```
273 Вызывает PendingGeometryOperations.FindOrAdd(Op).AddUnique(Particle)
```

<a id="sym-1394934"></a>

## Chaos::FClusterUnion::ClearAllPendingGeometryOperations

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 276 · function

```
void Chaos::FClusterUnion::ClearAllPendingGeometryOperations()
```

AST · строки 276–280

```
278 Записывает в bGeometryModified значение true
279 Вызывает PendingGeometryOperations.Empty()
```

<a id="sym-1394935"></a>

## Chaos::FClusterUnion::ClearPendingGeometryOperations

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 282 · function

```
void Chaos::FClusterUnion::ClearPendingGeometryOperations(EClusterUnionGeometryOperation Op)
```

AST · строки 282–286

```
284 Записывает в bGeometryModified значение true
285 Вызывает PendingGeometryOperations.Remove(Op)
```

<a id="sym-1394936"></a>

## Chaos::FClusterUnionManager::FClusterUnionManager

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 288 · function

```
Chaos::FClusterUnionManager::FClusterUnionManager(FRigidClustering & InClustering,FPBDRigidsEvolutionGBF & InEvolution)
```

AST · строки 288–292

```
289 Инициализирует — : MClustering(InClustering) , MEvolution(InEvolution)
291 Пустое тело функции.
```

<a id="sym-1394937"></a>

## Chaos::FClusterUnionManager::CreateNewClusterUnion

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 295 · function

```
FClusterUnionIndex Chaos::FClusterUnionManager::CreateNewClusterUnion(const FClusterCreationParameters & Parameters,const FClusterUnionCreationParameters & ClusterUnionParameters)
```

AST · строки 295–336

```
297 Вызывает SCOPE_CYCLE_COUNTER(STAT_CreateNewClusterUnion)
298 Объявляет — FClusterUnionIndex NewIndex = ClaimNextUnionIndex();
299 Вызывает check(NewIndex > 0)
301 Объявляет — FClusterUnion NewUnion;
302 Записывает в NewUnion.InternalIndex значение NewIndex
303 Записывает в NewUnion.ExplicitIndex значение ClusterUnionParameters.ExplicitIndex
304 Записывает в NewUnion.Geometry значение MakeImplicitObjectPtr<FImplicitObjectUnionClustered>()
305 Записывает в NewUnion.InternalCluster значение MClustering.CreateClusterParticle(-NewIndex, {}, Parameters, NewUnion.Geometry, nullptr, ClusterUnionParameters.UniqueIndex)
306 Записывает в NewUnion.Parameters значение Parameters
307 Записывает в NewUnion.ClusterUnionParameters значение ClusterUnionParameters
310 Записывает в NewUnion.ClusterUnionParameters.UniqueIndex значение nullptr
312 Если (ensure(NewUnion.InternalCluster != nullptr))
314   Если (ClusterUnionParameters.GravityGroupOverride != INDEX_NONE)
316     Вызывает NewUnion.InternalCluster->SetGravityGroupIndex(ClusterUnionParameters.GravityGroupOverride)
319   Вызывает NewUnion.InternalCluster->SetInternalCluster(true)
320   Если (AccelerationStructureSplitStaticAndDynamic == 1)
322     Вызывает NewUnion.InternalCluster->SetSpatialIdx(FSpatialAccelerationIdx{ 0, 1 })
324   Иначе
326     Вызывает NewUnion.InternalCluster->SetSpatialIdx(FSpatialAccelerationIdx{ 0, 0 })
330   Вызывает NewUnion.InternalCluster->SetHasBounds(false)
332 Вызывает MEvolution.DisableParticle(NewUnion.InternalCluster)
334 Вызывает ClusterUnions.Add(NewIndex, NewUnion)
335 Возвращает NewIndex
```

<a id="sym-1394938"></a>

## Chaos::FClusterUnionManager::DestroyClusterUnion

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 339 · function

```
void Chaos::FClusterUnionManager::DestroyClusterUnion(FClusterUnionIndex Index)
```

AST · строки 339–365

```
341 Вызывает SCOPE_CYCLE_COUNTER(STAT_DestroyClusterUnion)
343 Если (FClusterUnion* ClusterUnion = FindClusterUnion(Index))
351   Объявляет — TArray<FPBDRigidParticleHandle*> ChildrenCopy = ClusterUnion->ChildParticles;
352   Вызывает HandleRemoveOperation(Index, ChildrenCopy, EClusterUnionOperationTiming::Never)
353   Вызывает ClusterUnion->ChildParticles.Empty()
354   Вызывает MClustering.DestroyClusterParticle(ClusterUnion->InternalCluster)
356   Если (ClusterUnion->ExplicitIndex != INDEX_NONE)
358     Вызывает ExplicitIndexMap.Remove(ClusterUnion->ExplicitIndex)
359     Вызывает PendingExplicitIndexOperations.Remove(ClusterUnion->ExplicitIndex)
361   Вызывает ReusableIndices.Add(Index)
362   Вызывает PendingClusterIndexOperations.Remove(Index)
363   Вызывает ClusterUnions.Remove(Index)
```

<a id="sym-1394939"></a>

## Chaos::FClusterUnionManager::ForceRecreateClusterUnionGeometry

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 368 · function

```
Chaos::FImplicitObjectPtr Chaos::FClusterUnionManager::ForceRecreateClusterUnionGeometry(const FClusterUnion & Union)
```

AST · строки 368–394

```
370 Вызывает SCOPE_CYCLE_COUNTER(STAT_ForceRecreateClusterUnionSharedGeometry)
371 Если (Union.ChildParticles.IsEmpty() || !Union.InternalCluster)
373   Возвращает MakeImplicitObjectPtr<FImplicitObjectUnionClustered>()
377 Объявляет — const FRigidTransform3 ClusterWorldTM(Union.InternalCluster->GetX(), Union.InternalCluster->GetR());
378 Объявляет — TArray<Chaos::FImplicitObjectPtr> Objects;
379 Вызывает Objects.Reserve(Union.ChildParticles.Num())
381 Перебор — for (FPBDRigidParticleHandle* Child : Union.ChildParticles)
383   Объявляет — const FRigidTransform3 Frame = GetParticleRigidFrameInClusterUnion(Child, ClusterWorldTM);
384   Если (Child->GetGeometry())
386     Вызывает Objects.Add(Chaos::FImplicitObjectPtr(CreateTransformGeometryForClusterUnion<EThreadContext::Internal>(Child, Frame)))
390 Объявляет — FImplicitObjectUnion* NewGeometry = new FImplicitObjectUnion(MoveTemp(Objects));
391 Вызывает NewGeometry->SetAllowBVH(true)
393 Возвращает FImplicitObjectPtr(NewGeometry)
```

<a id="sym-1394940"></a>

## Chaos::FClusterUnionManager::ClaimNextUnionIndex

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 397 · function

```
FClusterUnionIndex Chaos::FClusterUnionManager::ClaimNextUnionIndex()
```

AST · строки 397–408

```
399 Вызывает SCOPE_CYCLE_COUNTER(STAT_ClaimNextUnionIndex)
400 Если (ReusableIndices.IsEmpty())
402   Возвращает NextAvailableUnionIndex++
404 Иначе
406   Возвращает ReusableIndices.Pop(EAllowShrinking::No)
```

<a id="sym-1394941"></a>

## Chaos::FClusterUnionManager::AddPendingExplicitIndexOperation

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 411 · function

```
void Chaos::FClusterUnionManager::AddPendingExplicitIndexOperation(FClusterUnionExplicitIndex Index,EClusterUnionOperation Op,const TArray<FPBDRigidParticleHandle * > & Particles)
```

AST · строки 411–416

```
413 Вызывает check(Op != EClusterUnionOperation::UpdateChildToParent)
414 Вызывает SCOPE_CYCLE_COUNTER(STAT_AddPendingExplicitIndexOperation)
415 Вызывает AddPendingOperation(PendingExplicitIndexOperations, Index, Op, Particles)
```

<a id="sym-1394942"></a>

## Chaos::FClusterUnionManager::AddPendingClusterIndexOperation

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 419 · function

```
void Chaos::FClusterUnionManager::AddPendingClusterIndexOperation(FClusterUnionIndex Index,EClusterUnionOperation Op,const TArray<FPBDRigidParticleHandle * > & Particles)
```

AST · строки 419–424

```
421 Вызывает check(Op != EClusterUnionOperation::UpdateChildToParent)
422 Вызывает SCOPE_CYCLE_COUNTER(STAT_AddPendingClusterIndexOperation)
423 Вызывает AddPendingOperation(PendingClusterIndexOperations, Index, Op, Particles)
```

<a id="sym-1394943"></a>

## Chaos::FClusterUnionManager::FlushPendingOperations

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 427 · function

```
void Chaos::FClusterUnionManager::FlushPendingOperations()
```

AST · строки 427–498

```
429 Вызывает SCOPE_CYCLE_COUNTER(STAT_FlushPendingOperations)
430 Если (!PendingExplicitIndexOperations.IsEmpty())
434   Перебор — for (const TPair<FClusterUnionExplicitIndex, FClusterOpMap>& OpMap : PendingExplicitIndexOperations)
436     Объявляет — const FClusterUnionIndex UnionIndex = GetOrCreateClusterUnionIndexFromExplicitIndex(OpMap.Key);
437     Перебор — for (const TPair<EClusterUnionOperation, TArray<FPBDRigidParticleHandle*>>& Op : OpMap.Value)
439       Вызывает AddPendingClusterIndexOperation(UnionIndex, Op.Key, Op.Value)
442   Вызывает PendingExplicitIndexOperations.Empty()
445 Если (!PendingClusterIndexOperations.IsEmpty())
447   Перебор — for (TPair<FClusterUnionIndex, FClusterOpMap>& OpMap : PendingClusterIndexOperations)
450     Вызывает OpMap.Value.KeyStableSort( [](EClusterUnionOperation A, EClusterUnionOperation B) { // remove must be bubbled up to the top (for the case when remove and add are used at the same time) if (bFixRemoveDuringSort) { if (A == EClusterUnionOperation::Remove) { return true; } else if (B == EClusterUnionOperation::Remove) { return false; } } return static_cast<int32>(A) < static_cast<int32>(B); } )
471     Перебор — for (TPair<EClusterUnionOperation, TArray<FPBDRigidParticleHandle*>>& Op : OpMap.Value)
473       Выбор ветви — switch (Op.Key)
475         Ветка EClusterUnionOperation::Add
476         Ветка EClusterUnionOperation::AddReleased
477           Вызывает HandleAddOperation(OpMap.Key, Op.Value, Op.Key == EClusterUnionOperation::AddReleased)
478           Выходит из ближайшего цикла или switch — break;
479         Ветка EClusterUnionOperation::Remove
480           Вызывает HandleRemoveOperation(OpMap.Key, Op.Value, EClusterUnionOperationTiming::Defer)
481           Выходит из ближайшего цикла или switch — break;
482         Ветка EClusterUnionOperation::UpdateChildToParent
483           Вызывает HandleUpdateChildToParentOperation(OpMap.Key, Op.Value)
484           Выходит из ближайшего цикла или switch — break;
488   Вызывает PendingClusterIndexOperations.Empty()
490   Если (FRewindData* RewindData = MEvolution.GetRewindData())
493     Вызывает RewindData->BlockResim()
497 Вызывает HandleDeferredClusterUnionUpdateProperties()
```

<a id="sym-1394944"></a>

## Chaos::FClusterUnionManager::FlushPendingOperations::__anon69dd59d00502

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 452 · function

```
Chaos::FClusterUnionManager::FlushPendingOperations::__anon69dd59d00502(EClusterUnionOperation A, EClusterUnionOperation B)
```

Лямбда AST · строки 452–467

```
451 Захват лямбды — []
454 Если (bFixRemoveDuringSort)
456   Если (A == EClusterUnionOperation::Remove)
458     Возвращает true
460   Иначе
460     Если (B == EClusterUnionOperation::Remove)
462       Возвращает false
466 Возвращает static_cast<int32>(A) < static_cast<int32>(B)
```

<a id="sym-1394945"></a>

## Chaos::FClusterUnionManager::FindClusterUnionFromExplicitIndex

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 500 · function

```
FClusterUnion * Chaos::FClusterUnionManager::FindClusterUnionFromExplicitIndex(FClusterUnionExplicitIndex Index)
```

AST · строки 500–509

```
502 Объявляет — FClusterUnionIndex* ClusterIndex = ExplicitIndexMap.Find(Index);
503 Если (ClusterIndex == nullptr)
505   Возвращает nullptr
508 Возвращает FindClusterUnion(*ClusterIndex)
```

<a id="sym-1394946"></a>

## Chaos::FClusterUnionManager::FindClusterUnion

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 511 · function

```
FClusterUnion * Chaos::FClusterUnionManager::FindClusterUnion(FClusterUnionIndex Index)
```

Возвращает результат ClusterUnions.Find с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 511–514

```
513 Возвращает ClusterUnions.Find(Index)
```

<a id="sym-1394947"></a>

## Chaos::FClusterUnionManager::FindClusterUnion

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 516 · function

```
const FClusterUnion * Chaos::FClusterUnionManager::FindClusterUnion(FClusterUnionIndex Index) const
```

Возвращает результат ClusterUnions.Find с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–519

```
518 Возвращает ClusterUnions.Find(Index)
```

<a id="sym-1394948"></a>

## Chaos::FClusterUnionManager::FindClusterUnionFromParticle

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 521 · function

```
FClusterUnion * Chaos::FClusterUnionManager::FindClusterUnionFromParticle(FPBDRigidParticleHandle * Particle)
```

AST · строки 521–525

```
523 Объявляет — FClusterUnionIndex ClusterUnionIndex = FindClusterUnionIndexFromParticle(Particle);
524 Возвращает FindClusterUnion(ClusterUnionIndex)
```

<a id="sym-1394949"></a>

## Chaos::FClusterUnionManager::FindClusterUnionFromParticle

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 527 · function

```
const FClusterUnion * Chaos::FClusterUnionManager::FindClusterUnionFromParticle(const FPBDRigidParticleHandle * Particle) const
```

AST · строки 527–531

```
529 Объявляет — FClusterUnionIndex ClusterUnionIndex = FindClusterUnionIndexFromParticle(Particle);
530 Возвращает FindClusterUnion(ClusterUnionIndex)
```

<a id="sym-1394950"></a>

## Chaos::FClusterUnionManager::HandleAddOperation

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 534 · function

```
void Chaos::FClusterUnionManager::HandleAddOperation(FClusterUnionIndex ClusterIndex,const TArray<FPBDRigidParticleHandle * > & InParticles,bool bReleaseClustersFirst)
```

AST · строки 534–777

```
536 Вызывает SCOPE_CYCLE_COUNTER(STAT_HandleAddOperation)
537 Объявляет — FClusterUnion* Cluster = ClusterUnions.Find(ClusterIndex);
538 Если (!Cluster)
540   Завершает вызов без значения
545 Объявляет — TArray<FPBDRigidParticleHandle*> Particles = InParticles.FilterByPredicate( [this, Cluster](FPBDRigidParticleHandle* P) { if (!P) { return false; } if (FPBDRigidClusteredParticleHandle* ClusteredP = P->CastToClustered()) { return Cluster->InternalCluster != ClusteredP->Parent(); } return false; } );
564 Вызывает HandleRemoveOperationWithClusterLookup(Particles, EClusterUnionOperationTiming::Defer)
566 Объявляет — TGuardValue_Bitfield_Cleanup<TFunction<void()>> Cleanup( [this, OldGenerateClusterBreaking=MClustering.GetDoGenerateBreakingData()]() { MClustering.SetGenerateClusterBreaking(OldGenerateClusterBreaking); } );
571 Вызывает MClustering.SetGenerateClusterBreaking(false)
576 Объявляет — IPhysicsProxyBase* OldProxy = Cluster->InternalCluster->PhysicsProxy();
577 Объявляет — EPhysicsProxyType OldProxyType = OldProxy ? OldProxy->GetType() : EPhysicsProxyType::NoneType;
581 Объявляет — const bool bIsNewCluster = Cluster->ChildParticles.IsEmpty();
582 Объявляет — bool bIsSleeping = true;
583 Объявляет — bool bIsAnchored = false;
586 Объявляет — const TSet<FPBDRigidParticleHandle*> ParticleSet{ Particles };
588 Объявляет — TArray<FPBDRigidParticleHandle*> FinalParticlesToAdd;
589 Вызывает FinalParticlesToAdd.Reserve(ParticleSet.Num())
593 Объявляет — TMap<FPBDRigidParticleHandle*, FPBDRigidParticleHandle*> ChildToParentMap;
596 Перебор — for (FPBDRigidParticleHandle* Handle : ParticleSet)
598   Если (!Handle)
600     Переходит к следующей итерации — continue;
603   Если (FPBDRigidClusteredParticleHandle* ClusterHandle = Handle->CastToClustered())
608     Если (bChaosClusterUnionDoNotAddEmptyClusters)
610       Объявляет — const bool bIsClusterThatHadChildren = (ClusterHandle->GetParticleType() == EParticleType::Clustered);
611       Если (bIsClusterThatHadChildren && (ClusterHandle->Parent() == nullptr) && ClusterHandle->Disabled() && (ClusterHandle->ClusterIds().NumChildren == 0))
613         Вызывает UE_LOGF(LogChaos, Verbose, "FClusterUnionManager::HandleAddOperation rejecting particle because it is 'broken' %ls", *ClusterHandle->GetDebugName())
614         Переходит к следующей итерации — continue;
618     Если (bReleaseClustersFirst)
620       Объявляет — TSet<FPBDRigidParticleHandle*> Children = MClustering.ReleaseClusterParticles(ClusterHandle, true);
621       Вызывает FinalParticlesToAdd.Append(Children.Array())
623       Перебор — for (FPBDRigidParticleHandle* Child : Children)
625         Вызывает ChildToParentMap.Add(Child, ClusterHandle)
628     Иначе
630       Вызывает FinalParticlesToAdd.Add(Handle)
633     Обновляет bIsAnchored операцией |= с ClusterHandle->IsAnchored()
635   Иначе
637     Вызывает FinalParticlesToAdd.Add(Handle)
640   Обновляет bIsSleeping операцией &= с Handle->ObjectState() == EObjectStateType::Sleeping
643 Если (FinalParticlesToAdd.IsEmpty())
645   Завершает вызов без значения
648 Вызывает Cluster->ChildParticles.Append(FinalParticlesToAdd)
653 Вызывает MClustering.AddParticlesToCluster(Cluster->InternalCluster, FinalParticlesToAdd, ChildToParentMap)
656 Объявляет — bool bIsOneWayInteraction = (bIsNewCluster) || Cluster->InternalCluster->OneWayInteraction();
659 Объявляет — bool bIsMACD = Cluster->InternalCluster->MACDEnabled();
661 Объявляет — Private::FIterationSettings SolverIterationSettings = Cluster->InternalCluster->IterationSettings();
665 Объявляет — FRealSingle MinSleepThresholdMultiplier = TNumericLimits<FRealSingle>::Max();
667 Объявляет — Chaos::FReal MaxLinearEtherDrag = Cluster->InternalCluster->LinearEtherDrag();
668 Объявляет — Chaos::FReal MaxAngularEtherDrag = Cluster->InternalCluster->AngularEtherDrag();
669 Объявляет — bool bEnableGravity = Cluster->InternalCluster->GravityEnabled();
671 Перебор — for (FPBDRigidParticleHandle* Particle : FinalParticlesToAdd)
673   Если (Particle->GetGeometry() == nullptr)
675     Объявляет — FGeometryCollectionPhysicsProxy* GCPhysicsProxy = GetGCProxy(Particle);
676     Если (GCPhysicsProxy)
678       Вызывает GCPhysicsProxy->CreateChildrenGeometry_Internal()
682   Если (!bIsNewCluster)
684     Вызывает Cluster->PendingConnectivityOperations.Add({ Particle, EClusterUnionConnectivityOperation::Add })
685     Вызывает Cluster->AddPendingGeometryOperation(EClusterUnionGeometryOperation::Add, Particle)
688   Обновляет bIsOneWayInteraction операцией &= с Particle->OneWayInteraction()
689   Обновляет bIsMACD операцией |= с Particle->MACDEnabled()
690   Записывает в MinSleepThresholdMultiplier значение FMath::Min(MinSleepThresholdMultiplier, Particle->SleepThresholdMultiplier())
691   Записывает в MaxLinearEtherDrag значение FMath::Max(MaxLinearEtherDrag, Particle->LinearEtherDrag())
692   Записывает в MaxAngularEtherDrag значение FMath::Max(MaxAngularEtherDrag, Particle->AngularEtherDrag())
693   Обновляет bEnableGravity операцией &= с Particle->GravityEnabled()
695   Записывает в SolverIterationSettings значение Private::FIterationSettings::Merge(SolverIterationSettings, Particle->IterationSettings())
697   Если (!Cluster->ChildProperties.Contains(Particle))
699     Объявляет — FClusterUnionParticleProperties Properties;
700     Записывает в Properties.bIsAuxiliaryParticle значение false
701     Вызывает Cluster->ChildProperties.Add(Particle, Properties)
706   Если (FPBDRigidClusteredParticleHandle* ClusterParticle = Particle->CastToClustered())
708     Объявляет — const FRigidTransform3 ClusterWorldTM(Cluster->InternalCluster->GetX(), Cluster->InternalCluster->GetR());
709     Объявляет — const FRigidTransform3 Frame = GetParticleRigidFrameInClusterUnion(Particle, ClusterWorldTM);
710     Вызывает ClusterParticle->SetChildToParent(Frame)
713   Вызывает MEvolution.GetParticles().MarkTransientDirtyParticle(Particle)
719 Если (OldProxy && OldProxyType == EPhysicsProxyType::ClusterUnionProxy)
721   Перебор — for (FPBDRigidParticleHandle* Particle : FinalParticlesToAdd)
723     Если (Particle && Particle->PhysicsProxy())
725       Вызывает Particle->PhysicsProxy()->SetParentProxy(OldProxy)
730 Если (bIsNewCluster && bIsAnchored && !Cluster->bAnchorLock)
733   Вызывает Cluster->InternalCluster->SetIsAnchored(true)
736 Объявляет — constexpr EUpdateClusterUnionPropertiesFlags DefaultIncrementalFlags = EUpdateClusterUnionPropertiesFlags::IncrementalGenerateConnectionGraph | EUpdateClusterUnionPropertiesFlags::IncrementalGenerateGeometry;
738 Вызывает RequestDeferredClusterPropertiesUpdate(ClusterIndex, bIsNewCluster ? EUpdateClusterUnionPropertiesFlags::All : DefaultIncrementalFlags)
740 Если (OldProxy)
742   Вызывает Cluster->InternalCluster->SetPhysicsProxy(OldProxy)
745 Если (bIsNewCluster)
747   Если (bIsSleeping)
749     Вызывает MEvolution.SetParticleObjectState(Cluster->InternalCluster, Chaos::EObjectStateType::Sleeping)
752   Если (!FinalParticlesToAdd.IsEmpty())
754     Объявляет — FPBDRigidParticleHandle* ParticlePropertySource = FinalParticlesToAdd[0];
756     Если (!Cluster->IsGravityOverrideSet())
758       Вызывает Cluster->InternalCluster->SetGravityGroupIndex(ParticlePropertySource->GravityGroupIndex())
762     Вызывает Cluster->InternalCluster->SetInitialOverlapDepenetrationVelocity(ParticlePropertySource->InitialOverlapDepenetrationVelocity())
765 Вызывает Cluster->InternalCluster->SetLinearEtherDrag(MaxLinearEtherDrag)
766 Вызывает Cluster->InternalCluster->SetAngularEtherDrag(MaxAngularEtherDrag)
767 Вызывает Cluster->InternalCluster->SetGravityEnabled(bEnableGravity)
769 Вызывает Cluster->InternalCluster->SetOneWayInteraction(bIsOneWayInteraction)
770 Вызывает Cluster->InternalCluster->SetMACDEnabled(bIsMACD)
771 Вызывает Cluster->InternalCluster->SetIterationSettings(SolverIterationSettings)
773 Если (MinSleepThresholdMultiplier != TNumericLimits<FRealSingle>::Max())
775   Вызывает Cluster->InternalCluster->SetSleepThresholdMultiplier(MinSleepThresholdMultiplier)
```

<a id="sym-1394951"></a>

## Chaos::FClusterUnionManager::HandleAddOperation::__anon69dd59d00602

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 547 · function

```
Chaos::FClusterUnionManager::HandleAddOperation::__anon69dd59d00602(FPBDRigidParticleHandle* P)
```

Лямбда AST · строки 547–559

```
546 Захват лямбды — [this, Cluster]
548 Если (!P)
550   Возвращает false
553 Если (FPBDRigidClusteredParticleHandle* ClusteredP = P->CastToClustered())
555   Возвращает Cluster->InternalCluster != ClusteredP->Parent()
558 Возвращает false
```

<a id="sym-1394952"></a>

## Chaos::FClusterUnionManager::HandleAddOperation::__anon69dd59d00702

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 567 · function

```
Chaos::FClusterUnionManager::HandleAddOperation::__anon69dd59d00702()
```

Лямбда AST · строки 567–569

```
567 Захват лямбды — [this, OldGenerateClusterBreaking=MClustering.GetDoGenerateBreakingData()]
568 Вызывает MClustering.SetGenerateClusterBreaking(OldGenerateClusterBreaking)
```

<a id="sym-1394953"></a>

## Chaos::FClusterUnionManager::DeferredClusterUnionUpdate

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 780 · function

```
void Chaos::FClusterUnionManager::DeferredClusterUnionUpdate(FClusterUnion & Union,EUpdateClusterUnionPropertiesFlags Flags)
```

AST · строки 780–801

```
782 Вызывает SCOPE_CYCLE_COUNTER(STAT_DeferredClusterUnionUpdate)
784 Вызывает UpdateAllClusterUnionProperties(Union, Flags)
786 Если (!Union.ChildParticles.IsEmpty())
788   Если (Union.InternalCluster->Disabled())
790     Вызывает MEvolution.EnableParticle(Union.InternalCluster)
792   Вызывает MEvolution.DirtyParticle(*Union.InternalCluster)
794 Иначе
798   Вызывает MEvolution.DisableParticle(Union.InternalCluster)
800 Вызывает MEvolution.GetParticles().MarkTransientDirtyParticle(Union.InternalCluster)
```

<a id="sym-1394954"></a>

## Chaos::FClusterUnionManager::HandleDeferredClusterUnionUpdateProperties

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 804 · function

```
void Chaos::FClusterUnionManager::HandleDeferredClusterUnionUpdateProperties()
```

AST · строки 804–831

```
806 Вызывает SCOPE_CYCLE_COUNTER(STAT_HandleDeferredClusterUnionUpdateProperties)
807 Если (DeferredClusterUnionsForUpdateProperties.IsEmpty())
809   Завершает вызов без значения
812 Перебор — for (const TPair<FClusterUnionIndex, EUpdateClusterUnionPropertiesFlags>& Kvp : DeferredClusterUnionsForUpdateProperties)
814   Если (FClusterUnion* Union = FindClusterUnion(Kvp.Key))
816     Вызывает DeferredClusterUnionUpdate(*Union, Kvp.Value)
821 Перебор — for (FPBDRigidClusteredParticleHandle* ChildParticle : PendingParticlesToUndoChildToParentLock)
823   Если (ChildParticle)
825     Вызывает ChildParticle->SetChildToParentLocked(false)
828 Вызывает PendingParticlesToUndoChildToParentLock.Empty()
830 Вызывает DeferredClusterUnionsForUpdateProperties.Reset()
```

<a id="sym-1394955"></a>

## Chaos::FClusterUnionManager::HandleRemoveOperation

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 834 · function

```
void Chaos::FClusterUnionManager::HandleRemoveOperation(FClusterUnionIndex ClusterIndex,const TArray<FPBDRigidParticleHandle * > & Particles,EClusterUnionOperationTiming UpdateClusterPropertiesTiming)
```

AST · строки 834–956

```
836 Вызывает SCOPE_CYCLE_COUNTER(STAT_HandleRemoveOperation)
837 Объявляет — FClusterUnion* Cluster = ClusterUnions.Find(ClusterIndex);
838 Если (!Cluster || Particles.IsEmpty())
840   Завершает вызов без значения
843 Объявляет — TGuardValue_Bitfield_Cleanup<TFunction<void()>> Cleanup( [this, OldGenerateClusterBreaking = MClustering.GetDoGenerateBreakingData()]() { MClustering.SetGenerateClusterBreaking(OldGenerateClusterBreaking); } );
848 Вызывает MClustering.SetGenerateClusterBreaking(false)
851 Объявляет — const TSet<FPBDRigidParticleHandle*> ParticleSet{ Particles };
853 Объявляет — IPhysicsProxyBase* OldProxy = Cluster->InternalCluster->PhysicsProxy();
854 Объявляет — TArray<int32> ParticleIndicesToRemove;
855 Вызывает ParticleIndicesToRemove.Reserve(ParticleSet.Num())
857 Перебор — for (FPBDRigidParticleHandle* Handle : ParticleSet)
859   Объявляет — const int32 ParticleIndex = Cluster->ChildParticles.Find(Handle);
860   Если (ParticleIndex != INDEX_NONE)
862     Вызывает ParticleIndicesToRemove.Add(ParticleIndex)
865     Если (FPBDRigidClusteredParticleHandle* ClusterHandle = Handle->CastToClustered())
867       Вызывает ClusterHandle->SetChildToParentLocked(false)
871     Если (IPhysicsProxyBase* Proxy = Handle->PhysicsProxy(); Proxy && Proxy->GetParentProxy() && Proxy->GetParentProxy()->GetType() == EPhysicsProxyType::ClusterUnionProxy)
873       Вызывает Proxy->SetParentProxy(nullptr)
876     Вызывает Cluster->PendingConnectivityOperations.Add({ Handle, EClusterUnionConnectivityOperation::Remove })
877     Вызывает Cluster->AddPendingGeometryOperation(EClusterUnionGeometryOperation::Remove, Handle)
879     Вызывает MEvolution.GetParticles().MarkTransientDirtyParticle(Handle)
884 Если (ParticleIndicesToRemove.IsEmpty())
886   Завершает вызов без значения
889 Вызывает ParticleIndicesToRemove.Sort()
891 Объявляет — TArray<FPBDRigidParticleHandle*> NonMainReleasedParticles;
892 Вызывает NonMainReleasedParticles.Reserve(ParticleIndicesToRemove.Num())
894 Цикл — for (int32 Index = ParticleIndicesToRemove.Num() - 1; Index >= 0; --Index)
896   Объявляет — const int32 ParticleIndex = ParticleIndicesToRemove[Index];
897   Объявляет — FPBDRigidParticleHandle* Particle = Cluster->ChildParticles[ParticleIndex];
898   Если (const FClusterUnionParticleProperties* Properties = Cluster->ChildProperties.Find(Particle))
900     Если (Properties->bIsAuxiliaryParticle)
902       Вызывает NonMainReleasedParticles.Add(Particle)
904     Вызывает Cluster->ChildProperties.Remove(Particle)
910   Вызывает Cluster->ChildParticles.RemoveAt(ParticleIndex)
912   Если (FPBDRigidClusteredParticleHandle* ClusterParticle = Particle->CastToClustered())
915     Если (FClusterUnionChildToParentUpdate* Update = PendingChildToParentUpdates.Find(ClusterParticle))
918       Если (Update->ClusterUnionIndex == ClusterIndex)
920         Вызывает PendingChildToParentUpdates.Remove(ClusterParticle)
928     Вызывает PendingParticlesToUndoChildToParentLock.Remove(ClusterParticle)
932 Вызывает MClustering.RemoveParticlesFromCluster(Cluster->InternalCluster, ParticleSet.Array())
933 Если (MClustering.ShouldThrottleParticleRelease())
936   Вызывает MClustering.ThrottleReleasedParticlesIfNecessary(NonMainReleasedParticles)
941 Вызывает Cluster->InternalCluster->SetPhysicsProxy(OldProxy)
943 Объявляет — constexpr EUpdateClusterUnionPropertiesFlags RemoveUpdateFlags = EUpdateClusterUnionPropertiesFlags::IncrementalGenerateConnectionGraph | EUpdateClusterUnionPropertiesFlags::UpdateKinematicProperties | EUpdateClusterUnionPropertiesFlags::IncrementalGenerateGeometry | EUpdateClusterUnionPropertiesFlags::ConnectivityCheck;
947 Выбор ветви — switch (UpdateClusterPropertiesTiming)
949   Ветка EClusterUnionOperationTiming::Immediate
950     Вызывает DeferredClusterUnionUpdate(*Cluster, RemoveUpdateFlags)
951     Выходит из ближайшего цикла или switch — break;
952   Ветка EClusterUnionOperationTiming::Defer
953     Вызывает RequestDeferredClusterPropertiesUpdate(ClusterIndex, RemoveUpdateFlags)
954     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1394956"></a>

## Chaos::FClusterUnionManager::HandleRemoveOperation::__anon69dd59d00802

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 844 · function

```
Chaos::FClusterUnionManager::HandleRemoveOperation::__anon69dd59d00802()
```

Лямбда AST · строки 844–846

```
844 Захват лямбды — [this, OldGenerateClusterBreaking = MClustering.GetDoGenerateBreakingData()]
845 Вызывает MClustering.SetGenerateClusterBreaking(OldGenerateClusterBreaking)
```

<a id="sym-1394957"></a>

## Chaos::FClusterUnionManager::HandleRemoveOperationWithClusterLookup

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 959 · function

```
void Chaos::FClusterUnionManager::HandleRemoveOperationWithClusterLookup(const TArray<FPBDRigidParticleHandle * > & InParticles,EClusterUnionOperationTiming UpdateClusterPropertiesTiming)
```

AST · строки 959–975

```
961 Вызывает SCOPE_CYCLE_COUNTER(STAT_HandleRemoveOperationWithClusterLookup)
962 Объявляет — TMap<FClusterUnionIndex, TSet<FPBDRigidParticleHandle*>> ParticlesPerCluster;
963 Перебор — for (FPBDRigidParticleHandle* Particle : InParticles)
965   Если (const int32 Index = FindClusterUnionIndexFromParticle(Particle); Index != INDEX_NONE)
967     Вызывает ParticlesPerCluster.FindOrAdd(Index).Add(Particle)
971 Перебор — for (const TPair<FClusterUnionIndex, TSet<FPBDRigidParticleHandle*>>& Kvp : ParticlesPerCluster)
973   Вызывает HandleRemoveOperation(Kvp.Key, Kvp.Value.Array(), UpdateClusterPropertiesTiming)
```

<a id="sym-1394958"></a>

## Chaos::FClusterUnionManager::UpdateAllClusterUnionProperties

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 978 · function

```
void Chaos::FClusterUnionManager::UpdateAllClusterUnionProperties(FClusterUnion & ClusterUnion,EUpdateClusterUnionPropertiesFlags Flags)
```

AST · строки 978–1054

```
980 Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateClusterUnionProperties)
982 Объявляет — FMatrix33 ClusterInertia(0);
984 Объявляет — const bool bRecomputeMassOrientation = EnumHasAnyFlags(Flags, EUpdateClusterUnionPropertiesFlags::RecomputeMassOrientation) && ClusterUnion.bNeedsXRInitialization;
985 Объявляет — TSet<FPBDRigidParticleHandle*> FullChildrenSet(ClusterUnion.ChildParticles);
987 Вызывает UpdateClusterMassProperties(ClusterUnion.InternalCluster, FullChildrenSet)
990 Если (bRecomputeMassOrientation)
992   Вызывает MoveClusterToMassOffset(ClusterUnion.InternalCluster, EMassOffsetType::Position)
993   Записывает в ClusterUnion.bNeedsXRInitialization значение false
996 Если (EnumHasAnyFlags(Flags, EUpdateClusterUnionPropertiesFlags::UpdateKinematicProperties))
998   Если (ClusterUnion.bAnchorLock)
1001     Если (ClusterUnion.InternalCluster->IsAnchored())
1003       Вызывает MEvolution.SetParticleObjectState(ClusterUnion.InternalCluster, EObjectStateType::Kinematic)
1005     Иначе
1007       Объявляет — const EObjectStateType TransferedState = ClusterUnion.InternalCluster->IsSleeping() ? EObjectStateType::Sleeping : EObjectStateType::Dynamic;
1008       Вызывает MEvolution.SetParticleObjectState(ClusterUnion.InternalCluster, TransferedState)
1009       Вызывает MEvolution.SetParticleKinematicTarget(ClusterUnion.InternalCluster, FKinematicTarget())
1012   Иначе
1014     Вызывает UpdateKinematicProperties(ClusterUnion.InternalCluster, MClustering.GetChildrenMap(), MEvolution)
1019 Вызывает MEvolution.InvalidateParticle(ClusterUnion.InternalCluster)
1024 Если (EnumHasAnyFlags(Flags, EUpdateClusterUnionPropertiesFlags::ForceGenerateGeometry))
1026   Вызывает ForceRegenerateGeometry(ClusterUnion, FullChildrenSet)
1028 Иначе
1028   Если (EnumHasAnyFlags(Flags, EUpdateClusterUnionPropertiesFlags::IncrementalGenerateGeometry))
1030     Вызывает FlushIncrementalGeometryOperations(ClusterUnion)
1033 Если (ClusterUnion.bGenerateConnectivityEdges)
1035   Если (EnumHasAnyFlags(Flags, EUpdateClusterUnionPropertiesFlags::ForceGenerateConnectionGraph))
1037     Вызывает GenerateConnectionGraph(MClustering, ClusterUnion)
1038     Вызывает ClusterUnion.PendingConnectivityOperations.Empty()
1040   Иначе
1040     Если (EnumHasAnyFlags(Flags, EUpdateClusterUnionPropertiesFlags::IncrementalGenerateConnectionGraph))
1042       Вызывает FlushIncrementalConnectivityGraphOperations(ClusterUnion)
1045   Если (EnumHasAnyFlags(Flags, EUpdateClusterUnionPropertiesFlags::ConnectivityCheck))
1049     Вызывает MClustering.HandleConnectivityOnReleaseClusterParticle(ClusterUnion.InternalCluster, false)
1053 Вызывает MClustering.BuildConvexOptimizer(ClusterUnion.InternalCluster)
```

<a id="sym-1394959"></a>

## Chaos::FClusterUnionManager::AddParticleToConnectionGraphInCluster

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 1056 · function

```
void Chaos::FClusterUnionManager::AddParticleToConnectionGraphInCluster(FClusterUnion & ClusterUnion,FPBDRigidParticleHandle * Particle)
```

Передаёт управление AddParticleToConnectionGraph с аргументами MClustering, ClusterUnion, Particle. Сам вызов записан как отдельная инструкция.

AST · строки 1056–1059

```
1058 Вызывает AddParticleToConnectionGraph(MClustering, ClusterUnion, Particle)
```

<a id="sym-1394960"></a>

## Chaos::FClusterUnionManager::GenerateInterclusterEdgesForParticle

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 1062 · function

```
void Chaos::FClusterUnionManager::GenerateInterclusterEdgesForParticle(FClusterUnion & ClusterUnion,FPBDRigidParticleHandle * Particle)
```

AST · строки 1062–1112

```
1064 Вызывает SCOPE_CYCLE_COUNTER(STAT_GenerateInterclusterEdgesForParticle)
1065 Если (!Particle)
1067   Завершает вызов без значения
1071 Объявляет — FClusterUnionParticleProperties* Properties = ClusterUnion.ChildProperties.Find(Particle);
1072 Если (!Properties || Properties->bEdgesAreGenerated)
1074   Завершает вызов без значения
1077 Объявляет — auto PrepareParticleForInterclusterEdges = [](FPBDRigidParticleHandle& Particle) { IPhysicsProxyBase* Proxy = Particle.PhysicsProxy(); if (!Proxy) { return; } if (Proxy->GetType() == FGeometryCollectionPhysicsProxy::ConcreteType()) { FGeometryCollectionPhysicsProxy* GCProxy = static_cast<FGeometryCollectionPhysicsProxy*>(Proxy); check(GCProxy != nullptr); GCProxy->CreateChildrenGeometry_Internal(); } };
1093 Вызывает PrepareParticleForInterclusterEdges(*Particle)
1095 Объявляет — FPBDRigidClusteredParticleHandle* ClusteredParticle = Particle->CastToClustered();
1096 Если (!ClusteredParticle)
1098   Завершает вызов без значения
1101 Объявляет — const TArray<Chaos::FConnectivityEdge>& Edges = ClusteredParticle->ConnectivityEdges();
1102 Перебор — for (const Chaos::FConnectivityEdge& Edge : Edges)
1104   Если (Edge.Sibling != nullptr)
1106     Вызывает PrepareParticleForInterclusterEdges(*Edge.Sibling)
1107     Вызывает GenerateInterclusterEdgesBetweenParticles(ClusterUnion, Particle, Edge.Sibling)
1111 Записывает в Properties->bEdgesAreGenerated значение true
```

<a id="sym-1394961"></a>

## Chaos::FClusterUnionManager::GenerateInterclusterEdgesForParticle::__anon69dd59d00902

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 1078 · function

```
Chaos::FClusterUnionManager::GenerateInterclusterEdgesForParticle::__anon69dd59d00902(FPBDRigidParticleHandle& Particle)
```

Лямбда AST · строки 1078–1091

```
1077 Захват лямбды — []
1079 Объявляет — IPhysicsProxyBase* Proxy = Particle.PhysicsProxy();
1080 Если (!Proxy)
1082   Завершает вызов без значения
1085 Если (Proxy->GetType() == FGeometryCollectionPhysicsProxy::ConcreteType())
1087   Объявляет — FGeometryCollectionPhysicsProxy* GCProxy = static_cast<FGeometryCollectionPhysicsProxy*>(Proxy);
1088   Вызывает check(GCProxy != nullptr)
1089   Вызывает GCProxy->CreateChildrenGeometry_Internal()
```

<a id="sym-1394962"></a>

## Chaos::FClusterUnionManager::GenerateInterclusterEdgesBetweenParticles

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 1115 · function

```
void Chaos::FClusterUnionManager::GenerateInterclusterEdgesBetweenParticles(FClusterUnion & ClusterUnion,FPBDRigidParticleHandle * Particle,FPBDRigidParticleHandle * OtherParticle)
```

AST · строки 1115–1153

```
1117 Вызывает SCOPE_CYCLE_COUNTER(STAT_GenerateInterclusterEdgesBetweenParticles)
1118 Если (!Particle || !OtherParticle)
1120   Завершает вызов без значения
1123 Объявляет — FClusterUnionParticleProperties* Properties = ClusterUnion.ChildProperties.Find(Particle);
1124 Если (!Properties)
1126   Завершает вызов без значения
1129 Если (bChaosClusterUnionGenerateInterclusterEdges && Particle && OtherParticle)
1133   Если (bFixPartialDestruction || !Properties || !Properties->bIsAuxiliaryParticle)
1135     Объявляет — const TArray<FPBDRigidParticleHandle*>& ParticleChildren = MClustering.GetChildrenMap().FindRef(Particle->CastToClustered());
1136     Объявляет — const TArray<FPBDRigidParticleHandle*>& OtherChildren = MClustering.GetChildrenMap().FindRef(OtherParticle->CastToClustered());
1138     Объявляет — TSet<FPBDRigidParticleHandle*> FromSet{ ParticleChildren };
1139     Объявляет — TSet<FPBDRigidParticleHandle*> ToSet{ OtherChildren };
1141     Объявляет — TArray<FPBDRigidParticleHandle*> AllParticles;
1142     Вызывает AllParticles.Reserve(FromSet.Num() + ToSet.Num())
1143     Вызывает AllParticles.Append(ParticleChildren)
1144     Вызывает AllParticles.Append(OtherChildren)
1146     Объявляет — FClusterCreationParameters Parameters{ 0.3f, 100, false, false };
1147     Записывает в Parameters.ConnectionMethod значение FClusterCreationParameters::EConnectionMethod::BoundsOverlapFilteredDelaunayTriangulation
1148     Записывает в Parameters.ConnectionGraphBoundsFilteringMargin значение 1.0
1150     Вызывает MClustering.GenerateConnectionGraph(AllParticles, Parameters, &FromSet, &ToSet)
```

<a id="sym-1394963"></a>

## Chaos::FClusterUnionManager::FlushIncrementalConnectivityGraphOperations

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 1156 · function

```
void Chaos::FClusterUnionManager::FlushIncrementalConnectivityGraphOperations(FClusterUnion & ClusterUnion)
```

AST · строки 1156–1172

```
1158 Вызывает SCOPE_CYCLE_COUNTER(STAT_FlushIncrementalConnectivityGraphOperations)
1159 Перебор — for (const TPair<FPBDRigidParticleHandle*, EClusterUnionConnectivityOperation>& Op : ClusterUnion.PendingConnectivityOperations)
1161   Если (Op.Value == EClusterUnionConnectivityOperation::Add)
1163     Вызывает AddParticleToConnectionGraph(MClustering, ClusterUnion, Op.Key)
1165   Иначе
1165     Если (Op.Value == EClusterUnionConnectivityOperation::Remove)
1167       Вызывает RemoveClusterUnionEdges(MClustering, ClusterUnion, Op.Key)
1171 Вызывает ClusterUnion.PendingConnectivityOperations.Empty()
```

<a id="sym-1394964"></a>

## Chaos::FClusterUnionManager::ForceRegenerateGeometry

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 1175 · function

```
void Chaos::FClusterUnionManager::ForceRegenerateGeometry(FClusterUnion & ClusterUnion,const TSet<FPBDRigidParticleHandle * > & FullChildrenSet)
```

AST · строки 1175–1198

```
1177 Вызывает SCOPE_CYCLE_COUNTER(STAT_ForceRegenerateGeometry)
1180 Вызывает MEvolution.InvalidateParticle(ClusterUnion.InternalCluster)
1182 Вызывает ClusterUnion.InternalCluster->SetGeometry(MakeImplicitObjectPtr<FImplicitObjectUnionClustered>())
1184 Вызывает ModifyAdditionOfChildrenToClusterUnionGeometry( ClusterUnion.InternalCluster, ClusterUnion.ChildParticles, ClusterUnion.ClusterUnionParameters.ActorId, ClusterUnion.ClusterUnionParameters.ComponentId, [this, &ClusterUnion, &FullChildrenSet]() { ClusterUnion.Geometry = ForceRecreateClusterUnionGeometry(ClusterUnion); UpdateGeometry(ClusterUnion.InternalCluster, FullChildrenSet, MClustering.GetChildrenMap(), ClusterUnion.Geometry, ClusterUnion.Parameters); } )
1196 Записывает в ClusterUnion.GeometryChildParticles значение ClusterUnion.ChildParticles
1197 Вызывает ClusterUnion.ClearAllPendingGeometryOperations()
```

<a id="sym-1394965"></a>

## Chaos::FClusterUnionManager::ForceRegenerateGeometry::__anon69dd59d00a02

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 1190 · function

```
Chaos::FClusterUnionManager::ForceRegenerateGeometry::__anon69dd59d00a02()
```

Лямбда AST · строки 1190–1193

```
1189 Захват лямбды — [this, &ClusterUnion, &FullChildrenSet]
1191 Записывает в ClusterUnion.Geometry значение ForceRecreateClusterUnionGeometry(ClusterUnion)
1192 Вызывает UpdateGeometry(ClusterUnion.InternalCluster, FullChildrenSet, MClustering.GetChildrenMap(), ClusterUnion.Geometry, ClusterUnion.Parameters)
```

<a id="sym-1394966"></a>

## Chaos::FClusterUnionManager::FlushIncrementalGeometryOperations

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 1201 · function

```
void Chaos::FClusterUnionManager::FlushIncrementalGeometryOperations(FClusterUnion & ClusterUnion)
```

AST · строки 1201–1340

```
1203 Вызывает SCOPE_CYCLE_COUNTER(STAT_FlushIncrementalGeometryOperations)
1204 Вызывает check(ClusterUnion.Geometry != nullptr)
1206 Если (ClusterUnion.Geometry->template IsA<FImplicitObjectUnionClustered>())
1208   Вызывает ForceRegenerateGeometry(ClusterUnion, TSet<FPBDRigidParticleHandle*>{ClusterUnion.ChildParticles})
1209   Завершает вызов без значения
1212 Объявляет — FImplicitObjectUnion* ImplicitUnion = ClusterUnion.Geometry->template AsA<FImplicitObjectUnion>();
1213 Вызывает check(ImplicitUnion != nullptr)
1215 Объявляет — const TArray<FPBDRigidParticleHandle*>& PendingGeometryAdditions = ClusterUnion.GetPendingGeometryOperationParticles(EClusterUnionGeometryOperation::Add);
1216 Объявляет — const TArray<FPBDRigidParticleHandle*>& PendingGeometryRemovals = ClusterUnion.GetPendingGeometryOperationParticles(EClusterUnionGeometryOperation::Remove);
1217 Объявляет — const TArray<FPBDRigidParticleHandle*>& PendingGeometryRefresh = ClusterUnion.GetPendingGeometryOperationParticles(EClusterUnionGeometryOperation::Refresh);
1218 Если (PendingGeometryAdditions.IsEmpty() && PendingGeometryRemovals.IsEmpty() && PendingGeometryRefresh.IsEmpty())
1221   Завершает вызов без значения
1225 Вызывает MEvolution.InvalidateParticle(ClusterUnion.InternalCluster)
1226 Вызывает ImplicitUnion->SetAllowBVH(false)
1228 Объявляет — const FRigidTransform3 ClusterWorldTM(ClusterUnion.InternalCluster->GetX(), ClusterUnion.InternalCluster->GetR());
1229 Если (!PendingGeometryAdditions.IsEmpty())
1231   Вызывает ModifyAdditionOfChildrenToClusterUnionGeometry( ClusterUnion.InternalCluster, PendingGeometryAdditions, ClusterUnion.ClusterUnionParameters.ActorId, ClusterUnion.ClusterUnionParameters.ComponentId, [this, &ClusterUnion, &PendingGeometryAdditions, &ClusterWorldTM]() { TArray<Chaos::FImplicitObjectPtr> Objects; Objects.Reserve(PendingGeometryAdditions.Num()); ClusterUnion.GeometryChildParticles.Reserve(ClusterUnion.GeometryChildParticles.Num() + PendingGeometryAdditions.Num()); for (FPBDRigidParticleHandle* Child : PendingGeometryAdditions) { const FRigidTransform3 Frame = GetParticleRigidFrameInClusterUnion(Child, ClusterWorldTM); if (Child->GetGeometry()) { ClusterUnion.GeometryChildParticles.Add(Child); Objects.Add(Chaos::FImplicitObjectPtr(CreateTransformGeometryForClusterUnion<EThreadContext::Internal>(Child, Frame))); } } if (!Objects.IsEmpty()) { ClusterUnion.InternalCluster->MergeGeometry(MoveTemp(Objects)); } } )
1260   Вызывает ClusterUnion.ClearPendingGeometryOperations(EClusterUnionGeometryOperation::Add)
1263 Если (!PendingGeometryRemovals.IsEmpty())
1265   Вызывает RemoveParticlesFromClusterUnionGeometry(ClusterUnion.InternalCluster, PendingGeometryRemovals, ClusterUnion.GeometryChildParticles)
1266   Записывает в ClusterUnion.Geometry значение ClusterUnion.InternalCluster->GetGeometry()
1267   Вызывает ClusterUnion.ClearPendingGeometryOperations(EClusterUnionGeometryOperation::Remove)
1269   Записывает в ImplicitUnion значение ClusterUnion.Geometry->template AsA<FImplicitObjectUnion>()
1270   Вызывает check(ImplicitUnion != nullptr)
1273 Вызывает check(ClusterUnion.Geometry != nullptr)
1276 Объявляет — const bool bIsUnionClustered = ClusterUnion.Geometry->template IsA<FImplicitObjectUnionClustered>();
1278 Если (!PendingGeometryRefresh.IsEmpty() && !bIsUnionClustered)
1283   Объявляет — const FShapesArray& ShapesArray = ClusterUnion.InternalCluster->ShapesArray();
1284   Вызывает check(ClusterUnion.ChildParticles.Num() == ShapesArray.Num())
1286   Объявляет — bool bAnyTransformChanged = false;
1287   Перебор — for (FPBDRigidParticleHandle* Particle : PendingGeometryRefresh)
1289     Если (!Particle)
1291       Переходит к следующей итерации — continue;
1294     Объявляет — const int32 Index = ClusterUnion.ChildParticles.Find(Particle);
1295     Если (Index == INDEX_NONE || !ShapesArray.IsValidIndex(Index))
1297       Переходит к следующей итерации — continue;
1300     Объявляет — const TUniquePtr<Chaos::FPerShapeData>& TemplateShape = Particle->ShapesArray()[0];
1301     Если (!TemplateShape)
1303       Переходит к следующей итерации — continue;
1306     Если (FImplicitObjectRef ImplicitGeometry = ShapesArray[Index]->GetGeometry())
1308       Если (FImplicitObjectTransformed* Transformed = ImplicitGeometry->AsA<FImplicitObjectTransformed>())
1310         Объявляет — const FRigidTransform3 Frame = GetParticleRigidFrameInClusterUnion(Particle, ClusterWorldTM);
1311         Если (!Transformed->GetTransform().Equals(Frame))
1313           Вызывает Transformed->SetTransform(Frame)
1314           Записывает в bAnyTransformChanged значение true
1320     Вызывает TransferClusterUnionShapeData( ShapesArray[Index], Particle, TemplateShape, ClusterUnion.ClusterUnionParameters.ActorId, ClusterUnion.ClusterUnionParameters.ComponentId )
1329   Вызывает ClusterUnion.ClearPendingGeometryOperations(EClusterUnionGeometryOperation::Refresh)
1331   Если (bAnyTransformChanged)
1334     Вызывает ClusterUnion.InternalCluster->UpdateWorldSpaceState(ClusterUnion.InternalCluster->GetTransformPQ(), FVec3(0))
1339 Вызывает ImplicitUnion->SetAllowBVH(true)
```

<a id="sym-1394967"></a>

## Chaos::FClusterUnionManager::FlushIncrementalGeometryOperations::__anon69dd59d00b02

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 1237 · function

```
Chaos::FClusterUnionManager::FlushIncrementalGeometryOperations::__anon69dd59d00b02()
```

Лямбда AST · строки 1237–1257

```
1236 Захват лямбды — [this, &ClusterUnion, &PendingGeometryAdditions, &ClusterWorldTM]
1239 Объявляет — TArray<Chaos::FImplicitObjectPtr> Objects;
1240 Вызывает Objects.Reserve(PendingGeometryAdditions.Num())
1241 Вызывает ClusterUnion.GeometryChildParticles.Reserve(ClusterUnion.GeometryChildParticles.Num() + PendingGeometryAdditions.Num())
1243 Перебор — for (FPBDRigidParticleHandle* Child : PendingGeometryAdditions)
1245   Объявляет — const FRigidTransform3 Frame = GetParticleRigidFrameInClusterUnion(Child, ClusterWorldTM);
1246   Если (Child->GetGeometry())
1248     Вызывает ClusterUnion.GeometryChildParticles.Add(Child)
1249     Вызывает Objects.Add(Chaos::FImplicitObjectPtr(CreateTransformGeometryForClusterUnion<EThreadContext::Internal>(Child, Frame)))
1253 Если (!Objects.IsEmpty())
1255   Вызывает ClusterUnion.InternalCluster->MergeGeometry(MoveTemp(Objects))
```

<a id="sym-1394968"></a>

## Chaos::FClusterUnionManager::GetOrCreateClusterUnionIndexFromExplicitIndex

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 1343 · function

```
FClusterUnionIndex Chaos::FClusterUnionManager::GetOrCreateClusterUnionIndexFromExplicitIndex(FClusterUnionExplicitIndex InIndex)
```

AST · строки 1343–1358

```
1345 Вызывает SCOPE_CYCLE_COUNTER(STAT_GetOrCreateClusterUnionIndexFromExplicitIndex)
1346 Объявляет — FClusterUnionIndex* OutIndex = ExplicitIndexMap.Find(InIndex);
1347 Если (OutIndex != nullptr)
1349   Возвращает *OutIndex
1352 Объявляет — FClusterUnionCreationParameters OtherParams;
1353 Записывает в OtherParams.ExplicitIndex значение InIndex
1355 Объявляет — FClusterUnionIndex NewIndex = CreateNewClusterUnion(DefaultClusterCreationParameters(), OtherParams);
1356 Вызывает ExplicitIndexMap.Add(InIndex, NewIndex)
1357 Возвращает NewIndex
```

<a id="sym-1394969"></a>

## Chaos::FClusterUnionManager::DefaultClusterCreationParameters

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 1360 · function

```
FClusterCreationParameters Chaos::FClusterUnionManager::DefaultClusterCreationParameters() const
```

AST · строки 1360–1365

```
1362 Объявляет — FClusterCreationParameters Parameters{ 0.3f, 100, false, FRigidClustering::ShouldUnionsHaveCollisionParticles() };
1363 Записывает в Parameters.ConnectionMethod значение MClustering.GetClusterUnionConnectionType()
1364 Возвращает Parameters
```

<a id="sym-1394970"></a>

## Chaos::FClusterUnionManager::FindClusterUnionIndexFromParticle

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 1368 · function

```
FClusterUnionIndex Chaos::FClusterUnionManager::FindClusterUnionIndexFromParticle(const FPBDRigidParticleHandle * ChildParticle) const
```

AST · строки 1368–1398

```
1370 Вызывает SCOPE_CYCLE_COUNTER(STAT_FindClusterUnionIndexFromParticle)
1371 Если (!ChildParticle)
1373   Возвращает INDEX_NONE
1376 Если (const FPBDRigidClusteredParticleHandle* ChildClustered = ChildParticle->CastToClustered())
1378   Если (const FPBDRigidClusteredParticleHandle* Parent = ChildClustered->Parent())
1381     Возвращает FindClusterUnionIndexFromParticle(Parent)
1385   Объявляет — const int32 ClusterGroupIndex = ChildClustered->ClusterGroupIndex();
1386   Если (const FClusterUnion* ClusterUnion = FindClusterUnion(FMath::Abs(ClusterGroupIndex)))
1390     Если (ClusterUnion->InternalCluster == ChildClustered)
1392       Возвращает ClusterUnion->InternalIndex
1397 Возвращает INDEX_NONE
```

<a id="sym-1394971"></a>

## Chaos::FClusterUnionManager::IsClusterUnionParticle

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 1400 · function

```
bool Chaos::FClusterUnionManager::IsClusterUnionParticle(FPBDRigidClusteredParticleHandle * Particle)
```

AST · строки 1400–1408

```
1402 Объявляет — FClusterUnionIndex UnionIndex = FindClusterUnionIndexFromParticle(Particle);
1403 Если (FClusterUnion* Union = FindClusterUnion(UnionIndex))
1405   Возвращает Union->InternalCluster == Particle
1407 Возвращает false
```

<a id="sym-1394972"></a>

## Chaos::FClusterUnionManager::UpdateClusterUnionParticlesChildToParent

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 1411 · function

```
void Chaos::FClusterUnionManager::UpdateClusterUnionParticlesChildToParent(FClusterUnionIndex Index,const TArray<FPBDRigidParticleHandle * > & Particles,const TArray<FTransform> & ChildToParent,bool bLock)
```

AST · строки 1411–1436

```
1413 Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateClusterUnionParticlesChildToParent)
1414 Вызывает AddPendingOperation(PendingClusterIndexOperations, Index, EClusterUnionOperation::UpdateChildToParent, Particles)
1416 Цикл — for (int32 InputIndex = 0; InputIndex < Particles.Num() && InputIndex < ChildToParent.Num(); ++InputIndex)
1418   Если (!Particles[InputIndex])
1420     Переходит к следующей итерации — continue;
1423   Если (FPBDRigidClusteredParticleHandle* ClusterParticle = Particles[InputIndex]->CastToClustered())
1425     Объявляет — FClusterUnionChildToParentUpdate& Update = PendingChildToParentUpdates.FindOrAdd(ClusterParticle);
1427     Если (Update.bLock && !bLock)
1429       Переходит к следующей итерации — continue;
1431     Записывает в Update.ChildToParent значение ChildToParent[InputIndex]
1432     Записывает в Update.bLock значение bLock
1433     Записывает в Update.ClusterUnionIndex значение Index
```

<a id="sym-1394973"></a>

## Chaos::FClusterUnionManager::HandleUpdateChildToParentOperation

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 1439 · function

```
void Chaos::FClusterUnionManager::HandleUpdateChildToParentOperation(FClusterUnionIndex ClusterIndex,const TArray<FPBDRigidParticleHandle * > & Particles)
```

AST · строки 1439–1521

```
1441 Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateClusterUnionParticlesChildToParent)
1442 Объявляет — FClusterUnion* ClusterUnion = ClusterUnions.Find(ClusterIndex);
1443 Если (!ClusterUnion || Particles.IsEmpty())
1445   Завершает вызов без значения
1454 Объявляет — bool bMadeChanges = false;
1455 Перебор — for (FPBDRigidParticleHandle* Particle : Particles)
1457   Если (!Particle)
1459     Завершает вызов без значения
1462   Объявляет — FPBDRigidParticleHandle* RigidParticle = Particle->CastToRigidParticle();
1463   Объявляет — FPBDRigidClusteredParticleHandle* ClusteredParticle = Particle->CastToClustered();
1465   Объявляет — const int32 ChildIndex = ClusterUnion->ChildParticles.Find(RigidParticle);
1466   Если (ChildIndex != INDEX_NONE && ClusterUnion->InternalCluster)
1468     Если (ClusteredParticle)
1470       Если (const FClusterUnionChildToParentUpdate* Update = PendingChildToParentUpdates.Find(ClusteredParticle))
1472         Если (Update->ClusterUnionIndex != ClusterIndex)
1474           Переходит к следующей итерации — continue;
1477         Объявляет — const FRigidTransform3 ChildToParent = Update->ChildToParent;
1478         Вызывает ClusteredParticle->SetChildToParent(ChildToParent)
1480         Если (!Update->bLock && !ClusteredParticle->IsChildToParentLocked())
1482           Вызывает PendingParticlesToUndoChildToParentLock.Add(ClusteredParticle)
1484         Вызывает ClusteredParticle->SetChildToParentLocked(true)
1487         Объявляет — const FPBDRigidClusteredParticleHandle* ParentHandle = ClusterUnion->InternalCluster;
1488         Объявляет — const FRigidTransform3 ParticleToWorld = ChildToParent * FRigidTransform3(ParentHandle->GetX(), ParentHandle->GetR());
1489         Вызывает ClusteredParticle->SetX(ParticleToWorld.GetTranslation())
1490         Вызывает ClusteredParticle->SetP(ParticleToWorld.GetTranslation())
1491         Вызывает ClusteredParticle->SetR(ParticleToWorld.GetRotation())
1492         Вызывает ClusteredParticle->SetQ(ParticleToWorld.GetRotation())
1495         Вызывает MEvolution.GetParticles().MarkTransientDirtyParticle(ClusteredParticle)
1499         Вызывает ClusterUnion->PendingConnectivityOperations.Add({ Particle, EClusterUnionConnectivityOperation::Remove })
1500         Вызывает ClusterUnion->PendingConnectivityOperations.Add({ Particle, EClusterUnionConnectivityOperation::Add })
1503         Вызывает ClusterUnion->AddPendingGeometryOperation(EClusterUnionGeometryOperation::Refresh, Particle)
1505         Записывает в bMadeChanges значение true
1510   Вызывает PendingChildToParentUpdates.Remove(ClusteredParticle)
1513 Если (bMadeChanges)
1515   Вызывает MEvolution.GetParticles().MarkTransientDirtyParticle(ClusterUnion->InternalCluster, false)
1517   Объявляет — constexpr EUpdateClusterUnionPropertiesFlags Flags = EUpdateClusterUnionPropertiesFlags::IncrementalGenerateConnectionGraph | EUpdateClusterUnionPropertiesFlags::IncrementalGenerateGeometry;
1519   Вызывает RequestDeferredClusterPropertiesUpdate(ClusterIndex, Flags)
```

<a id="sym-1394974"></a>

## Chaos::FClusterUnionManager::IsDirectlyConnectedToMainParticleInClusterUnion

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 1523 · function

```
bool Chaos::FClusterUnionManager::IsDirectlyConnectedToMainParticleInClusterUnion(const FClusterUnion & ClusterUnion,FPBDRigidParticleHandle * Particle) const
```

AST · строки 1523–1561

```
1525 Объявляет — auto IsParticleMainParticle = [&ClusterUnion](const FPBDRigidClusteredParticleHandle* ClusterParticle) { if (!ClusterParticle) { return false; } if (const FClusterUnionParticleProperties* Props = ClusterUnion.ChildProperties.Find(ClusterParticle)) { return !Props->bIsAuxiliaryParticle; } return false; };
1540 Если (FPBDRigidClusteredParticleHandle* ClusterParticle = Particle->CastToClustered())
1542   Если (IsParticleMainParticle(ClusterParticle))
1544     Возвращает true
1547   Перебор — for (const FConnectivityEdge& Edge : ClusterParticle->ConnectivityEdges())
1549     Если (Edge.Sibling && IsInterclusterEdge(*ClusterParticle, Edge))
1552       Если (IsParticleMainParticle(GetParentParticleInClusterUnion(ClusterUnion, Edge.Sibling->CastToClustered())))
1554         Возвращает true
1560 Возвращает false
```

<a id="sym-1394975"></a>

## Chaos::FClusterUnionManager::IsDirectlyConnectedToMainParticleInClusterUnion::__anon69dd59d00c02

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 1526 · function

```
Chaos::FClusterUnionManager::IsDirectlyConnectedToMainParticleInClusterUnion::__anon69dd59d00c02(const FPBDRigidClusteredParticleHandle* ClusterParticle)
```

Лямбда AST · строки 1526–1538

```
1525 Захват лямбды — [&ClusterUnion]
1527 Если (!ClusterParticle)
1529   Возвращает false
1532 Если (const FClusterUnionParticleProperties* Props = ClusterUnion.ChildProperties.Find(ClusterParticle))
1534   Возвращает !Props->bIsAuxiliaryParticle
1537 Возвращает false
```

<a id="sym-1394976"></a>

## Chaos::FClusterUnionManager::RequestDeferredClusterPropertiesUpdate

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionManager.cpp, строка 1563 · function

```
void Chaos::FClusterUnionManager::RequestDeferredClusterPropertiesUpdate(FClusterUnionIndex ClusterIndex,EUpdateClusterUnionPropertiesFlags Flags)
```

AST · строки 1563–1567

```
1565 Объявляет — EUpdateClusterUnionPropertiesFlags& ExistingFlags = DeferredClusterUnionsForUpdateProperties.FindOrAdd(ClusterIndex);
1566 Вызывает EnumAddFlags(ExistingFlags, Flags)
```

<a id="sym-1394977"></a>

## __anone5d179b40111::ComputeAreaFromBoundingBoxOverlap

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionStressSolver.cpp, строка 16 · function

```
float __anone5d179b40111::ComputeAreaFromBoundingBoxOverlap(const Chaos::FAABB3 & BoxA,const Chaos::FAABB3 & BoxB)
```

AST · строки 16–35

```
20 Объявляет — const Chaos::FAABB3 OverlapBox = BoxA.GetIntersection(BoxB);
22 Объявляет — const Chaos::FVec3 Extents = OverlapBox.Extents();
23 Объявляет — const Chaos::FVec3 CenterToCenterNormal = (BoxA.GetCenter() - BoxB.GetCenter()).GetSafeNormal();
25 Объявляет — const Chaos::FVec3 AreaPerAxis{ FMath::Abs(Extents.Y * Extents.Z), FMath::Abs(Extents.X * Extents.Z), FMath::Abs(Extents.X * Extents.Y) };
32 Объявляет — const Chaos::FReal Area = FMath::Abs(AreaPerAxis.Dot(CenterToCenterNormal));
34 Возвращает static_cast<float>(Area)
```

<a id="sym-1394978"></a>

## Chaos::FClusterUnionStressSolver::FNode::IsRootNode

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionStressSolver.cpp, строка 40 · function

```
bool Chaos::FClusterUnionStressSolver::FNode::IsRootNode() const
```

Границы Ctags · строки 40–48

```
47 Возвращает (Particle->IsKinematic() && Particle->GetX().Z < 200.0)
```

<a id="sym-1394979"></a>

## Chaos::FClusterUnionStressSolver::FNode::AddMassContribution

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionStressSolver.cpp, строка 50 · function

```
void Chaos::FClusterUnionStressSolver::FNode::AddMassContribution(double MassRatio,const FVec3 & CenterOfMass)
```

Границы Ctags · строки 50–54

```
52 Обновляет SumOfMassRatios операцией += с MassRatio
53 Обновляет WeightedCenterOfMass операцией += с (CenterOfMass * MassRatio)
```

<a id="sym-1394980"></a>

## Chaos::FClusterUnionStressSolver::CreateNodeFromClusterUnion

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionStressSolver.cpp, строка 56 · function

```
void Chaos::FClusterUnionStressSolver::CreateNodeFromClusterUnion()
```

AST · строки 56–81

```
58 Объявляет — const int32 NumChildren = ClusterUnion.ChildParticles.Num();
60 Вызывает NodesById.Reset()
61 Вызывает NodesById.Reserve(NumChildren)
62 Вызывает RootNodeIds.Reset()
65 Перебор — for (FPBDRigidParticleHandle* ChildParticle : ClusterUnion.ChildParticles)
67   Если (ChildParticle)
69     Если (FPBDRigidClusteredParticleHandle* ClusteredChild = ChildParticle->CastToClustered())
71       Объявляет — FNodeId NodeId = ClusteredChild;
72       Объявляет — FNode& NewNode = NodesById.Add(NodeId);
73       Записывает в NewNode.Particle значение ClusteredChild
74       Если (NewNode.IsRootNode())
76         Вызывает RootNodeIds.Add(NodeId)
```

<a id="sym-1394981"></a>

## Chaos::FClusterUnionStressSolver::PrepareForSolve

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionStressSolver.cpp, строка 83 · function

```
void Chaos::FClusterUnionStressSolver::PrepareForSolve()
```

Передаёт управление CreateNodeFromClusterUnion без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает CreateNodeFromClusterUnion()
```

<a id="sym-1394982"></a>

## Chaos::FClusterUnionStressSolver::PropagateValue

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionStressSolver.cpp, строка 88 · function

```
void Chaos::FClusterUnionStressSolver::PropagateValue(const FNode & Node)
```

AST · строки 88–112

```
90 Вызывает check(Node.Particle)
92 Перебор — for (const TConnectivityEdge<FReal>& Connection : Node.Particle->ConnectivityEdges())
94   Если (Connection.Sibling)
96     Объявляет — const FNodeId OppositeNodeId = Connection.Sibling->CastToClustered();
97     Если (FNode* OppositeNode = NodesById.Find(OppositeNodeId))
103       Объявляет — const float NewValue = Node.Value + (float)Connection.Sibling->M();
104       Если (NewValue < OppositeNode->Value)
106         Записывает в OppositeNode->Value значение NewValue
107         Вызывает PropagateValue(*OppositeNode)
```

<a id="sym-1394983"></a>

## Chaos::FClusterUnionStressSolver::ComputeNodeValues

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionStressSolver.cpp, строка 114 · function

```
void Chaos::FClusterUnionStressSolver::ComputeNodeValues()
```

AST · строки 114–125

```
116 Перебор — for (const FNodeId RootNodeId: RootNodeIds)
119   Если (FNode* RootNode = NodesById.Find(RootNodeId))
121     Записывает в RootNode->Value значение (float)RootNode->Particle->M()
122     Вызывает PropagateValue(*RootNode)
```

<a id="sym-1394984"></a>

## Chaos::FClusterUnionStressSolver::EvaluateConnectionStress

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionStressSolver.cpp, строка 127 · function

```
FClusterUnionStressSolver::FConnectionEvalResult Chaos::FClusterUnionStressSolver::EvaluateConnectionStress(double Mass,const FVec3 & CenterOfMass,float ConnectionArea,const FVec3 & ConnectionCenter,const FVec3 & ConnectionNormal)
```

AST · строки 127–203

```
129 Объявляет — FConnectionEvalResult Result;
130 Если (ConnectionArea < UE_SMALL_NUMBER || Mass < UE_SMALL_NUMBER)
132   Возвращает Result
136 Объявляет — FChaosPhysicsMaterialStrength Material;
140 Объявляет — const float ConnectionRadius = FMath::Sqrt(FMath::Abs(ConnectionArea / UE_PI));
141 Объявляет — const float ConnectionRadiusPower4 = (ConnectionRadius * ConnectionRadius * ConnectionRadius * ConnectionRadius);
142 Объявляет — const float AreaMomentOfInertia = ConnectionRadiusPower4 * UE_PI / 4.0f;
143 Объявляет — const float PolarMomentOfInertia = ConnectionRadiusPower4 * UE_PI / 2.0f;
144 Объявляет — const float OneOverArea = (1.0f / ConnectionArea);
150 Объявляет — const FVec3 GravityForce = (FVec3::ZAxisVector * (-981 * Mass));
151 Объявляет — const FVec3 SumOfForces{ GravityForce };
153 Объявляет — const FVec3 ForceLever = CenterOfMass - ConnectionCenter;
154 Объявляет — const FVec3 SumOfMoments{ FVec3f::CrossProduct(ForceLever, SumOfForces) };
157 Объявляет — const double TensionLinearComponent = SumOfForces.Dot(ConnectionNormal);
158 Объявляет — double TensionLinearStress = TensionLinearComponent * OneOverArea;
161 Объявляет — const FVec3 NormalForce = ConnectionNormal * TensionLinearComponent;
162 Объявляет — const FVec3 ShearForce = (SumOfForces - NormalForce);
163 Объявляет — const double ShearLinearComponent = ShearForce.Size();
164 Объявляет — double ShearLinearStress = ShearLinearComponent * OneOverArea;
167 Объявляет — const double TorsionMoment = SumOfMoments.Dot(ConnectionNormal);
168 Объявляет — double ShearStressFromTorsion = (FMath::Abs(TorsionMoment) * ConnectionRadius) / PolarMomentOfInertia;
171 Объявляет — const double FlexionMoment = (SumOfMoments - (TorsionMoment * ConnectionNormal)).Size();
172 Объявляет — double TensionStressFromFlexion = (FlexionMoment * ConnectionRadius) / AreaMomentOfInertia;
174 Объявляет — const double TensileStress = TensionLinearStress + TensionStressFromFlexion;
175 Объявляет — const double ShearStress = ShearLinearStress + ShearStressFromTorsion;
177 Объявляет — const double CompressionStress = -TensileStress;
179 Записывает в Result.CompressionStressRatio значение (float)CompressionStress / (Material.CompressionStrength * ClusterUnionStressSolverStrengthScalar)
180 Записывает в Result.TensileStressRatio значение (float)TensileStress / (Material.TensileStrength * ClusterUnionStressSolverStrengthScalar)
181 Записывает в Result.ShearStressRatio значение (float)TensileStress / (Material.ShearStrength * ClusterUnionStressSolverStrengthScalar)
184 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
185   Если (bClusterUnionStressSolverEnableDebugDraw)
187     Объявляет — constexpr uint8 DepthPriority = 10;
188     Объявляет — constexpr float PointThickness = 5.f;
189     Объявляет — constexpr float LineThickness = 2.f;
191     Если (Result.HasFailed())
193       Вызывает FDebugDrawQueue::GetInstance().DrawDebugPoint(CenterOfMass, FColor::Purple, false, UE_KINDA_SMALL_NUMBER, DepthPriority, PointThickness)
194       Вызывает FDebugDrawQueue::GetInstance().DrawDebugLine(CenterOfMass, ConnectionCenter, FColor::Purple, false, UE_KINDA_SMALL_NUMBER, DepthPriority, LineThickness)
196       Объявляет — const FString MassStr = FString::FormatAsNumber((int32)Mass);
197       Вызывает FDebugDrawQueue::GetInstance().DrawDebugString(CenterOfMass, MassStr, nullptr, FColor::White, UE_KINDA_SMALL_NUMBER, false, 1.5f)
202 Возвращает Result
```

<a id="sym-1394985"></a>

## Chaos::FClusterUnionStressSolver::EvaluateNode

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionStressSolver.cpp, строка 206 · function

```
void Chaos::FClusterUnionStressSolver::EvaluateNode(FNode & Node)
```

AST · строки 206–296

```
208 Объявляет — constexpr uint8 DepthPriority = 10;
209 Объявляет — constexpr float PointThickness = 5.f;
210 Объявляет — constexpr float LineThickness = 2.f;
212 Объявляет — const double TotalMass = ClusterUnion.InternalCluster->M();
214 Объявляет — const double MassRatio = (TotalMass > SMALL_NUMBER) ? Node.Particle->M() / TotalMass : 0.f;
215 Объявляет — const FVec3 CenterOfMass = Node.Particle->XCom();
216 Вызывает Node.AddMassContribution(MassRatio, CenterOfMass)
218 Объявляет — const double EvaluationMass = Node.SumOfMassRatios * TotalMass;
219 Объявляет — const FVec3 EvaluationCenterOfMass = Node.GetCenterOfMass();
221 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
222   Если (bClusterUnionStressSolverEnableDebugDraw)
224     Вызывает FDebugDrawQueue::GetInstance().DrawDebugPoint(Node.Particle->XCom(), FColor::Yellow, false, UE_KINDA_SMALL_NUMBER, DepthPriority, PointThickness * 1.5f)
225     Объявляет — const FString ValueStr = FString::SanitizeFloat((float)Node.Value);
226     Вызывает FDebugDrawQueue::GetInstance().DrawDebugString(Node.Particle->XCom(), ValueStr, nullptr, FColor::Purple, UE_KINDA_SMALL_NUMBER, false, 1.0f)
233 Объявляет — TArray<TConnectivityEdge<FReal>> PropagatingConnections;
235 Объявляет — const int32 NumConnections = Node.Particle->ConnectivityEdges().Num();
236 Вызывает PropagatingConnections.Reserve(NumConnections)
239 Объявляет — float TotalPropagationArea = 0;
240 Перебор — for (const TConnectivityEdge<FReal>& Connection : Node.Particle->ConnectivityEdges())
242   Если (Connection.Sibling)
244     Объявляет — FNodeId OppositeNodeId = Connection.Sibling->CastToClustered();
245     Если (const FNode* OppositeNode = NodesById.Find(OppositeNodeId))
248       Если (OppositeNode->Value < Node.Value)
253         Объявляет — const float ConnectionArea = ComputeAreaFromBoundingBoxOverlap(Node.Particle->WorldSpaceInflatedBounds(), OppositeNode->Particle->WorldSpaceInflatedBounds());
254         Объявляет — TConnectivityEdge<FReal>& PropagatingConnection = PropagatingConnections.Add_GetRef(Connection);
255         Вызывает PropagatingConnection.SetArea(ConnectionArea)
256         Обновляет TotalPropagationArea операцией += с ConnectionArea
263 Перебор — for (const TConnectivityEdge<FReal>& Connection : PropagatingConnections)
265   Если (Connection.Sibling)
267     Объявляет — FNodeId OppositeNodeId = Connection.Sibling->CastToClustered();
268     Если (FNode* OppositeNode = NodesById.Find(OppositeNodeId))
270       Вызывает ensure(OppositeNode->Value < Node.Value)
273       Объявляет — const FVec3 ConnectionNormal = (Node.Particle->XCom() - OppositeNode->Particle->XCom()).GetSafeNormal();
274       Объявляет — const FVec3 ConnectionCenter = (Node.Particle->XCom() + OppositeNode->Particle->XCom()) * 0.5;
275       Объявляет — const float ConnectionArea = Connection.GetArea();
276       Объявляет — const double MassContributionRatio = (double)(ConnectionArea / TotalPropagationArea);
278       Объявляет — const FConnectionEvalResult ConnectionResult = EvaluateConnectionStress(EvaluationMass * MassContributionRatio, EvaluationCenterOfMass, ConnectionArea, ConnectionCenter, ConnectionNormal);
279       Если (ConnectionResult.HasFailed())
281         Объявляет — FNodeEvalResult& Result = Results.AddDefaulted_GetRef();
282         Записывает в Result.NodeA значение Node.GetId()
283         Записывает в Result.NodeB значение OppositeNode->GetId()
284         Записывает в Result.ConnectionResult значение ConnectionResult
290       Объявляет — const float ConnectionRatio = 1.f / (float)PropagatingConnections.Num();
291       Обновляет OppositeNode->SumOfMassRatios операцией += с Node.SumOfMassRatios * ConnectionRatio
292       Обновляет OppositeNode->WeightedCenterOfMass операцией += с Node.WeightedCenterOfMass * ConnectionRatio
```

<a id="sym-1394986"></a>

## Chaos::FClusterUnionStressSolver::EvaluateNodes

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionStressSolver.cpp, строка 298 · function

```
void Chaos::FClusterUnionStressSolver::EvaluateNodes()
```

AST · строки 298–309

```
302 Вызывает NodesById.ValueSort([](const FNode& A, const FNode& B) { return A.Value> B.Value; })
304 Вызывает Results.Reset()
305 Перебор — for (TPair<FNodeId, FNode>& NodeById : NodesById)
307   Вызывает EvaluateNode(NodeById.Value)
```

<a id="sym-1394987"></a>

## Chaos::FClusterUnionStressSolver::EvaluateNodes::__anone5d179b40202

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionStressSolver.cpp, строка 302 · function

```
Chaos::FClusterUnionStressSolver::EvaluateNodes::__anone5d179b40202(const FNode& A, const FNode& B)
```

Лямбда AST · строки 302–302

```
302 Захват лямбды — []
302 Возвращает A.Value> B.Value
```

<a id="sym-1394988"></a>

## Chaos::FClusterUnionStressSolver::Solve

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionStressSolver.cpp, строка 311 · function

```
const FClusterUnionStressSolver::FResults & Chaos::FClusterUnionStressSolver::Solve()
```

Границы Ctags · строки 311–320

```
313 Вызывает PrepareForSolve()
315 Вызывает ComputeNodeValues()
317 Вызывает EvaluateNodes()
319 Возвращает Results
```

<a id="sym-1394989"></a>

## Chaos::FClusterUnionStressSolver::FConnectionEvalResult::GetMaxStressRatio

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionStressSolver.h, строка 22 · function

```
float Chaos::FClusterUnionStressSolver::FConnectionEvalResult::GetMaxStressRatio() const
```

Возвращает результат FMath::Max3 с аргументами CompressionStressRatio, TensileStressRatio, ShearStressRatio. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает FMath::Max3(CompressionStressRatio, TensileStressRatio, ShearStressRatio)
```

<a id="sym-1394990"></a>

## Chaos::FClusterUnionStressSolver::FConnectionEvalResult::HasFailed

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionStressSolver.h, строка 23 · function

```
bool Chaos::FClusterUnionStressSolver::FConnectionEvalResult::HasFailed() const
```

AST · строки 23–23

```
23 Возвращает (CompressionStressRatio >= 1.f) || (TensileStressRatio >= 1.f) || (ShearStressRatio >= 1.f)
```

<a id="sym-1394991"></a>

## Chaos::FClusterUnionStressSolver::FConnectionEvalResult::IsGreaterThan

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionStressSolver.h, строка 24 · function

```
bool Chaos::FClusterUnionStressSolver::FConnectionEvalResult::IsGreaterThan(float StressRatio) const
```

AST · строки 24–24

```
24 Возвращает GetMaxStressRatio() > StressRatio
```

<a id="sym-1394992"></a>

## Chaos::FClusterUnionStressSolver::FClusterUnionStressSolver

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionStressSolver.h, строка 40 · function

```
Chaos::FClusterUnionStressSolver::FClusterUnionStressSolver(FClusterUnion & ClusterUnionIn)
```

AST · строки 40–42

```
41 Инициализирует — : ClusterUnion(ClusterUnionIn)
42 Пустое тело функции.
```

<a id="sym-1394993"></a>

## Chaos::FClusterUnionStressSolver::Solve

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionStressSolver.h, строка 44 · prototype

```
const FResults & Chaos::FClusterUnionStressSolver::Solve()
```

Реализация для этой записи пока не установлена.

<a id="sym-1394994"></a>

## Chaos::FClusterUnionStressSolver::FNode::FNode

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionStressSolver.h, строка 49 · function

```
Chaos::FClusterUnionStressSolver::FNode::FNode()
```

AST · строки 49–54

```
50 Инициализирует — : Particle(nullptr) , Value(TNumericLimits<float>::Max()) , SumOfMassRatios(0) , WeightedCenterOfMass(FVec3::ZeroVector)
54 Пустое тело функции.
```

<a id="sym-1394995"></a>

## Chaos::FClusterUnionStressSolver::FNode::FNode

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionStressSolver.h, строка 56 · function

```
Chaos::FClusterUnionStressSolver::FNode::FNode(FPBDRigidClusteredParticleHandle * ParticleIn)
```

AST · строки 56–61

```
57 Инициализирует — : Particle(ParticleIn) , Value(TNumericLimits<float>::Max()) , SumOfMassRatios(0) , WeightedCenterOfMass(FVec3::ZeroVector)
61 Пустое тело функции.
```

<a id="sym-1394996"></a>

## Chaos::FClusterUnionStressSolver::FNode::GetId

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionStressSolver.h, строка 63 · function

```
FNodeId Chaos::FClusterUnionStressSolver::FNode::GetId() const
```

AST · строки 63–63

```
63 Возвращает Particle
```

<a id="sym-1394997"></a>

## Chaos::FClusterUnionStressSolver::FNode::IsRootNode

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionStressSolver.h, строка 64 · prototype

```
bool Chaos::FClusterUnionStressSolver::FNode::IsRootNode() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394978)

<a id="sym-1394998"></a>

## Chaos::FClusterUnionStressSolver::FNode::GetCenterOfMass

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionStressSolver.h, строка 65 · function

```
FVec3 Chaos::FClusterUnionStressSolver::FNode::GetCenterOfMass() const
```

AST · строки 65–65

```
65 Возвращает WeightedCenterOfMass / SumOfMassRatios
```

<a id="sym-1394999"></a>

## Chaos::FClusterUnionStressSolver::FNode::AddMassContribution

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionStressSolver.h, строка 66 · prototype

```
void Chaos::FClusterUnionStressSolver::FNode::AddMassContribution(double MassRatio,const FVec3 & CenterOfMass)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394979)

<a id="sym-1395000"></a>

## Chaos::FClusterUnionStressSolver::PrepareForSolve

Source/Runtime/Experimental/Chaos/Private/Chaos/ClusterUnionStressSolver.h, строка 82 · prototype

```
void Chaos::FClusterUnionStressSolver::PrepareForSolve()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394981)

