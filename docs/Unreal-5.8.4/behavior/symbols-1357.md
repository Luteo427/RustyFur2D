# Записи 1356001–1357000

[По модулям](README.md) · [Предыдущий том](symbols-1356.md) · [Следующий том](symbols-1358.md)

<a id="sym-1356001"></a>

## FSubsystemCollectionBase::FSubsystemCollectionBase

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 60 · function

```
FSubsystemCollectionBase::FSubsystemCollectionBase(UClass * InBaseType)
```

AST · строки 60–65

```
61 Инициализирует — : BaseType(InBaseType) , Outer(nullptr)
64 Вызывает check(BaseType)
```

<a id="sym-1356002"></a>

## FSubsystemCollectionBase::GetSubsystemInternal

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 67 · function

```
USubsystem * FSubsystemCollectionBase::GetSubsystemInternal(UClass * SubsystemClass) const
```

AST · строки 67–116

```
70 Если (!ensure(SubsystemClass))
72   Возвращает nullptr
75 Ветка препроцессора — #if WITH_EDITOR && UE_BUILD_SHIPPING
76   Объявляет — TStringBuilder<200> DebugSubsystemClassName;
77   Если (SubsystemClass && IsEngineExitRequested())
79     Вызывает SubsystemClass->GetFName().AppendString(DebugSubsystemClassName)
83 Объявляет — USubsystem* SystemPtr = SubsystemMap.FindRef(SubsystemClass);
85 Если (SystemPtr)
87   Возвращает SystemPtr
89 Иначе
89   Если (const FSubsystemCollectionBase::FSubsystemArray* SystemPtrs = FindAndPopulateSubsystemArray(SubsystemClass))
92     Если (SystemPtrs->Subsystems.Num() > 0)
94       Возвращает SystemPtrs->Subsystems[0]
98 Если (Initialization != nullptr)
102   Если (UClass* Class = Initialization->ClassMap.FindRef(SubsystemClass))
105     Объявляет — FSubsystemCollectionBase* MutableThis = const_cast<FSubsystemCollectionBase*>(this);
106     Возвращает MutableThis->AddAndInitializeValidatedSubsystem(Class)
108   Иначе
110     Вызывает ensureMsgf(false, TEXT("Failed a call to GetSubsystem from within Initialize of another subsystem as the requested type %s was not present in the set of classes we expected to initialize"), *SubsystemClass->GetPathName())
115 Возвращает nullptr
```

<a id="sym-1356003"></a>

## FSubsystemCollectionBase::ForEachSubsystem

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 118 · function

```
void FSubsystemCollectionBase::ForEachSubsystem(TFunctionRef<void (USubsystem *)> Operation) const
```

AST · строки 118–125

```
120 Объявляет — TGuardValue<bool> Guard{bIterating, true};
121 Цикл — for (auto It = SubsystemMap.CreateConstIterator(); It; ++It)
123   Вызывает Operation(It->Value)
```

<a id="sym-1356004"></a>

## FSubsystemCollectionBase::FindAndPopulateSubsystemArrayInternal

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 127 · function

```
FSubsystemCollectionBase::FSubsystemArray & FSubsystemCollectionBase::FindAndPopulateSubsystemArrayInternal(UClass * SubsystemClass) const
```

Границы Ctags с фрагментами · строки 127–137

```
129 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
134 Объявляет — static FSubsystemArray Empty;
135 Возвращает Empty
136 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1356005"></a>

## FSubsystemCollectionBase::FindAndPopulateSubsystemArray

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 139 · function

```
const FSubsystemCollectionBase::FSubsystemArray * FSubsystemCollectionBase::FindAndPopulateSubsystemArray(UClass * SubsystemClass) const
```

AST · строки 139–167

```
143 Объявляет — const bool bIsInterface = SubsystemClass->IsChildOf<UInterface>();
144 Если (!SubsystemArrayMap.Contains(SubsystemClass))
146   Объявляет — FSubsystemArray NewList;
147   Цикл — for (auto Iter = SubsystemMap.CreateConstIterator(); Iter; ++Iter)
149     Объявляет — UClass* KeyClass = Iter.Key();
150     Если ((!bIsInterface && KeyClass->IsChildOf(SubsystemClass)) || (bIsInterface && KeyClass->ImplementsInterface(SubsystemClass)))
153       Вызывает NewList.Subsystems.Add(Iter.Value())
156   Если (NewList.Subsystems.Num())
158     Возвращает SubsystemArrayMap.Add(SubsystemClass, MakeUnique<FSubsystemArray>(MoveTemp(NewList))).Get()
162   Возвращает nullptr
165 Объявляет — const TUniquePtr<FSubsystemArray>& List = SubsystemArrayMap.FindChecked(SubsystemClass);
166 Возвращает List.Get()
```

<a id="sym-1356006"></a>

## FSubsystemCollectionBase::ForEachSubsystemOfClass

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 169 · function

```
void FSubsystemCollectionBase::ForEachSubsystemOfClass(UClass * SubsystemClass,TFunctionRef<void (USubsystem *)> Operation) const
```

AST · строки 169–184

```
171 Если (SubsystemClass == nullptr)
173   Записывает в SubsystemClass значение USubsystem::StaticClass()
176 Если (const FSubsystemArray* List = FindAndPopulateSubsystemArray(SubsystemClass))
178   Объявляет — TGuardValue<bool> IterationGuard{List->bIsIterating, true};
179   Цикл — for (int32 i=0; i < List->Subsystems.Num(); ++i)
181     Вызывает Operation(List->Subsystems[i])
```

<a id="sym-1356007"></a>

## FSubsystemCollectionBase::RemoveSubsystemsInPackages

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 186 · function

```
void FSubsystemCollectionBase::RemoveSubsystemsInPackages(TConstArrayView<UPackage * > Packages)
```

AST · строки 186–214

```
189 Перебор — for (TPair<UClass*, TUniquePtr<FSubsystemArray>>& Pair : SubsystemArrayMap)
191   Вызывает UE_CLOGF(Pair.Value->bIsIterating, LogSubsystemCollection, Fatal, "FSubsystemCollectionBase::RemoveSubsystemsInPackages called while iterating subsystems of type %ls", *Pair.Key->GetPathName())
197 Объявляет — TArray<USubsystem*> SubsystemsToRemove;
198 Вызывает SubsystemsToRemove.Reserve(SubsystemMap.Num())
199 Перебор — for (const TPair<TObjectPtr<UClass>, TObjectPtr<USubsystem>>& Pair : SubsystemMap)
201   Если (Packages.Contains(Pair.Key->GetPackage()))
203     Вызывает SubsystemsToRemove.Add(Pair.Value)
208 Перебор — for (USubsystem* Subsystem : SubsystemsToRemove)
210   Вызывает UE_LOGF(LogSubsystemCollection, Verbose, "FSubsystemCollectionBase::RemoveSubsystemsInPackages: removing %ls", *Subsystem->GetFullName())
212   Вызывает RemoveAndDeinitializeSubsystem(Subsystem)
```

<a id="sym-1356008"></a>

## FSubsystemCollectionBase::Initialize

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 216 · function

```
void FSubsystemCollectionBase::Initialize(UObject * NewOuter)
```

AST · строки 216–267

```
218 Если (Outer != nullptr)
221   Завершает вызов без значения
224 Записывает в bDeinitComplete значение false
225 Записывает в Outer значение NewOuter
226 Вызывает check(Outer)
227 Если (ensure(BaseType) && ensureMsgf(SubsystemMap.Num() == 0, TEXT("Currently don't support repopulation of Subsystem Collections.")))
229   Вызывает check(!IsPopulating())
232   Вызывает check(IsInGameThread())
234   Если (GlobalSubsystemCollections.Num() == 0)
236     Вызывает FSubsystemModuleWatcher::InitializeModuleWatcher()
239   Вызывает UE_LOGF(LogSubsystemCollection, Verbose, "Initializing subsystem collection for %ls with type %ls", *GetNameSafe(NewOuter), *GetNameSafe(BaseType))
241   Объявляет — TArray<UClass*> SubsystemClasses;
242   Если (BaseType->IsChildOf(UDynamicSubsystem::StaticClass()))
244     Перебор — for (const TPair<FName, TArray<UClass*>>& ModuleClasses : GlobalDynamicSystemModuleMap)
246       Перебор — for (UClass* SubsystemClass : ModuleClasses.Value)
248         Если (SubsystemClass->IsChildOf(BaseType))
250           Вызывает SubsystemClasses.Add(SubsystemClass)
255   Иначе
257     Вызывает GetDerivedClasses(BaseType, SubsystemClasses, true)
260   Вызывает AddAndInitializeSubsystems(SubsystemClasses)
262   Записывает в ModulesUnloadedHandle значение FCoreUObjectDelegates::CompiledInUObjectsRemovedDelegate.AddRaw(this, &FSubsystemCollectionBase::RemoveSubsystemsInPackages)
265   Вызывает GlobalSubsystemCollections.Add(this)
```

<a id="sym-1356009"></a>

## FSubsystemCollectionBase::~FSubsystemCollectionBase

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 269 · function

```
FSubsystemCollectionBase::~FSubsystemCollectionBase()
```

AST · строки 269–310

```
281 Если (Outer != nullptr && GUObjectArray.ObjectToIndex(Outer) == INDEX_NONE)
284   Вызывает UE_LOGF(LogSubsystemCollection, Warning, "A %ls collection was garbage collected without being deinitialized, so its subsystems will not receive Deinitialize. Its owner needs to deinitialize the collection during its own shutdown.", *GetNameSafe(BaseType))
288   Если (ModulesUnloadedHandle.IsValid())
290     Вызывает FCoreUObjectDelegates::CompiledInUObjectsRemovedDelegate.Remove(ModulesUnloadedHandle)
291     Вызывает ModulesUnloadedHandle.Reset()
294   Вызывает GlobalSubsystemCollections.Remove(this)
295   Если (GlobalSubsystemCollections.IsEmpty())
297     Вызывает FSubsystemModuleWatcher::DeinitializeModuleWatcher()
300   Вызывает SubsystemArrayMap.Empty()
301   Вызывает SubsystemMap.Empty()
302   Записывает в Outer значение nullptr
303   Записывает в bDeinitComplete значение true
304   Завершает вызов без значения
309 Вызывает Deinitialize()
```

<a id="sym-1356010"></a>

## FSubsystemCollectionBase::IsPopulating

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 312 · function

```
bool FSubsystemCollectionBase::IsPopulating() const
```

Результат определяет оператор != для левого операнда Initialization и правого операнда nullptr.

AST · строки 312–315

```
314 Возвращает Initialization != nullptr
```

<a id="sym-1356011"></a>

## FSubsystemCollectionBase::Deinitialize

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 317 · function

```
void FSubsystemCollectionBase::Deinitialize()
```

AST · строки 317–364

```
320 Вызывает check(IsInGameThread())
321 Вызывает check(!bIterating)
324 Если (Outer == nullptr)
326   Завершает вызов без значения
329 Если (ModulesUnloadedHandle.IsValid())
331   Вызывает FCoreUObjectDelegates::CompiledInUObjectsRemovedDelegate.Remove(ModulesUnloadedHandle)
332   Вызывает ModulesUnloadedHandle.Reset()
336 Вызывает GlobalSubsystemCollections.Remove(this)
337 Если (GlobalSubsystemCollections.IsEmpty())
339   Вызывает FSubsystemModuleWatcher::DeinitializeModuleWatcher()
343 Перебор — for (TPair<UClass*, TUniquePtr<FSubsystemArray>>& Pair : SubsystemArrayMap)
345   Вызывает UE_CLOGF(Pair.Value->bIsIterating, LogSubsystemCollection, Fatal, "FSubsystemCollectionBase::Deinitialize called while iterating subsystems of type %ls", *Pair.Key->GetPathName())
349 Цикл — for (auto Iter = SubsystemMap.CreateIterator(); Iter; ++Iter)
351   Объявляет — UClass* KeyClass = Iter.Key();
352   Объявляет — USubsystem* Subsystem = Iter.Value();
353   Если (IsValid(Subsystem) && Subsystem->GetClass() == KeyClass)
355     Вызывает Subsystem->Deinitialize()
356     Записывает в Subsystem->InternalOwningSubsystem значение nullptr
360 Вызывает SubsystemArrayMap.Empty()
361 Вызывает SubsystemMap.Empty()
362 Записывает в Outer значение nullptr
363 Записывает в bDeinitComplete значение true
```

<a id="sym-1356012"></a>

## FSubsystemCollectionBase::InitializeDependency

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 366 · function

```
USubsystem * FSubsystemCollectionBase::InitializeDependency(TSubclassOf<USubsystem> SubsystemClass)
```

AST · строки 366–396

```
368 Объявляет — USubsystem* Subsystem = nullptr;
369 Если (ensureMsgf(SubsystemClass, TEXT("Attempting to add invalid subsystem as dependency.")) && ensureMsgf(SubsystemClass->IsChildOf(BaseType), TEXT("ClassType (%s) must be a subclass of BaseType(%s)."), *SubsystemClass->GetPathName(), *BaseType->GetPathName()))
372   Вызывает UE_LOGF(LogSubsystemCollection, VeryVerbose, "Attempting to initialize subsystem dependency (%ls)", *SubsystemClass->GetName())
374   Если (ensureMsgf(Initialization != nullptr, TEXT("InitializeDependency() should only be called from System USubsystem::Initialization() implementations.")))
376     Объявляет — UClass* ConcreteClass = Initialization->ClassMap.FindRef(SubsystemClass);
377     Если (!ConcreteClass)
379       Вызывает UE_LOGFMT(LogSubsystemCollection, Verbose, "InitializeDependency for subsystem class {RequestedClass} did not find an existing class which the subsytem intended to initialize, trying to initialize with the class given anyway.", FTopLevelAssetPath(SubsystemClass))
381       Записывает в ConcreteClass значение SubsystemClass
383     Иначе
383       Если (ConcreteClass != SubsystemClass)
385         Вызывает UE_LOGFMT(LogSubsystemCollection, Verbose, "InitializeDependency for subsystem class {RequestedClass} redirected this call to create class {ConcreteClass} based on inheritance hierarchy.", FTopLevelAssetPath(SubsystemClass), FTopLevelAssetPath(ConcreteClass))
389     Записывает в Subsystem значение AddAndInitializeSubsystem(ConcreteClass)
392   Вызывает UE_CLOGF(!Subsystem, LogSubsystemCollection, Log, "Failed to initialize subsystem dependency (%ls)", *SubsystemClass->GetName())
395 Возвращает Subsystem
```

<a id="sym-1356013"></a>

## FSubsystemCollectionBase::AddReferencedObjects

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 398 · function

```
void FSubsystemCollectionBase::AddReferencedObjects(UObject * Referencer,FReferenceCollector & Collector)
```

Передаёт управление Collector.AddStableReferenceMap с аргументами SubsystemMap. Сам вызов записан как отдельная инструкция.

AST · строки 398–401

```
400 Вызывает Collector.AddStableReferenceMap(SubsystemMap)
```

<a id="sym-1356014"></a>

## FSubsystemCollectionBase::AddAndInitializeSubsystems

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 403 · function

```
void FSubsystemCollectionBase::AddAndInitializeSubsystems(TConstArrayView<UClass * > SubsystemClasses)
```

AST · строки 403–476

```
405 Объявляет — FSubsystemCollectionInitialization LocalInitialization;
407 Перебор — for (UClass* Class : SubsystemClasses)
409   Если (Class->HasAllClassFlags(CLASS_Abstract) || Class->GetAuthoritativeClass() != Class)
411     Переходит к следующей итерации — continue;
413   Если (!Class->GetDefaultObject<USubsystem>()->ShouldCreateSubsystem(Outer))
415     Вызывает UE_LOGFMT(LogSubsystemCollection, Verbose, "Not creating subsystem of class {Class} as it returned false from ShouldCreateSubsystem", FTopLevelAssetPath(Class))
417     Переходит к следующей итерации — continue;
419   Вызывает LocalInitialization.ClassMap.Add(Class, Class)
420   Вызывает LocalInitialization.Queue.Add(Class)
424 Перебор — for (UClass* ConcreteClass : SubsystemClasses)
428   Если (LocalInitialization.ClassMap.FindRef(ConcreteClass) != ConcreteClass)
430     Переходит к следующей итерации — continue;
432   Цикл — for (UClass* Parent = ConcreteClass->GetSuperClass(); Parent != nullptr && Parent != BaseType && !LocalInitialization.ClassMap.Contains(Parent); Parent = Parent->GetSuperClass())
436     Вызывает LocalInitialization.ClassMap.Add(Parent, ConcreteClass)
439   Перебор — for (const FImplementedInterface& Interface : ConcreteClass->Interfaces)
441     Если (!LocalInitialization.ClassMap.Contains(Interface.Class))
443       Вызывает LocalInitialization.ClassMap.Add(Interface.Class, ConcreteClass)
450 Если (Initialization)
452   Перебор — for (const TPair<UClass*, UClass*>& Pair : LocalInitialization.ClassMap)
454     Если (!Initialization->ClassMap.Contains(Pair.Key))
456       Вызывает Initialization->ClassMap.Add(Pair.Key, Pair.Value)
459   Вызывает Initialization->Queue.Append(LocalInitialization.Queue)
461 Иначе
464   Объявляет — TGuardValue PopulatingGuard(Initialization, &LocalInitialization);
465   Перебор — for (TPair<UClass*, UClass*> Pair : LocalInitialization.ClassMap)
470     Если (Pair.Key == Pair.Value && !SubsystemMap.Contains(Pair.Key))
472       Вызывает AddAndInitializeValidatedSubsystem(Pair.Key)
```

<a id="sym-1356015"></a>

## FSubsystemCollectionBase::AddAndInitializeSubsystem

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 478 · function

```
USubsystem * FSubsystemCollectionBase::AddAndInitializeSubsystem(UClass * SubsystemClass)
```

AST · строки 478–512

```
480 Объявляет — FSubsystemCollectionInitialization TempInitialization;
481 Объявляет — TGuardValue PopulatingGuard(Initialization, Initialization ? Initialization : &TempInitialization);
483 Если (!SubsystemMap.Contains(SubsystemClass))
486   Если (SubsystemClass && !SubsystemClass->HasAllClassFlags(CLASS_Abstract))
489     Вызывает checkf(SubsystemClass->IsChildOf(BaseType), TEXT("ClassType (%s) must be a subclass of BaseType(%s)."), *SubsystemClass->GetName(), *BaseType->GetName())
492     Если (SubsystemClass->GetAuthoritativeClass() != SubsystemClass)
494       Возвращает nullptr
497     Вызывает UE_SCOPED_ENGINE_ACTIVITY(TEXT("Initializing Subsystem %s"), *SubsystemClass->GetName())
499     Объявляет — const USubsystem* CDO = SubsystemClass->GetDefaultObject<USubsystem>();
500     Если (CDO->ShouldCreateSubsystem(Outer))
502       Возвращает AddAndInitializeValidatedSubsystem(SubsystemClass)
505     Вызывает UE_LOGF(LogSubsystemCollection, VeryVerbose, "Subsystem does not exist, but CDO choose to not create (%ls)", *SubsystemClass->GetName())
507   Возвращает nullptr
510 Вызывает UE_LOGF(LogSubsystemCollection, VeryVerbose, "Subsystem already exists (%ls)", *SubsystemClass->GetName())
511 Возвращает SubsystemMap.FindRef(SubsystemClass)
```

<a id="sym-1356016"></a>

## FSubsystemCollectionBase::AddAndInitializeValidatedSubsystem

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 514 · function

```
USubsystem * FSubsystemCollectionBase::AddAndInitializeValidatedSubsystem(UClass * SubsystemClass)
```

AST · строки 514–543

```
516 Вызывает ensureMsgf(!bDeinitComplete, TEXT("FSubsystemCollectionBase::AddAndInitializeValidatedSubsystem was called on an already Deinitialized SubsystemCollection. Class: (%s)"), *GetPathNameSafe(SubsystemClass))
517 Вызывает checkf(Initialization, TEXT("AddAndInitializeValidatedSubsystem should only be called from an initialization context"))
518 Вызывает checkf(!SubsystemMap.Contains(SubsystemClass), TEXT("AddAndInitializeValidatedSubsystem called for a class which has already been added"))
520 Вызывает UE_SCOPED_ENGINE_ACTIVITY(TEXT("Initializing Subsystem %s"), *SubsystemClass->GetName())
521 Вызывает UE_LOG_CONTEXT("SubsystemBeingInitialized", FTopLevelAssetPath(SubsystemClass))
523 Объявляет — USubsystem* Subsystem = NewObject<USubsystem>(Outer, SubsystemClass);
524 Вызывает SubsystemMap.Add(SubsystemClass,Subsystem)
525 Записывает в Subsystem->InternalOwningSubsystem значение this
526 Вызывает Subsystem->Initialize(*this)
530 Перебор — for (TPair<UClass*, TUniquePtr<FSubsystemArray>>& Pair : SubsystemArrayMap)
532   Объявляет — const bool bIsInterface = Pair.Key->IsChildOf<UInterface>();
533   Если ((!bIsInterface && SubsystemClass->IsChildOf(Pair.Key)) || (bIsInterface && SubsystemClass->ImplementsInterface(Pair.Key)))
536     Вызывает Pair.Value->Subsystems.Add(Subsystem)
540 Вызывает OnSubsystemAdded(Subsystem)
542 Возвращает Subsystem
```

<a id="sym-1356017"></a>

## FSubsystemCollectionBase::RemoveAndDeinitializeSubsystem

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 545 · function

```
void FSubsystemCollectionBase::RemoveAndDeinitializeSubsystem(USubsystem * Subsystem)
```

AST · строки 545–584

```
547 Вызывает ensureMsgf(!bDeinitComplete, TEXT("FSubsystemCollectionBase::RemoveAndDeinitializeSubsystem was called on an already Deinitialized SubsystemCollection. Subsystem: (%s)"), *GetPathNameSafe(Subsystem))
548 Вызывает check(Subsystem)
549 Вызывает check(!bIterating)
550 Объявляет — USubsystem* SubsystemFound = SubsystemMap.FindAndRemoveChecked(Subsystem->GetClass());
551 Вызывает check(Subsystem == SubsystemFound)
553 Объявляет — const UClass* SubsystemClass = Subsystem->GetClass();
555 Вызывает OnPreRemoveSubsystem(Subsystem)
557 Объявляет — TArray<UClass*> ClassesToRemove;
559 Перебор — for (TPair<UClass*, TUniquePtr<FSubsystemArray>>& Pair : SubsystemArrayMap)
561   Объявляет — const bool bIsInterface = Pair.Key->IsChildOf<UInterface>();
562   Если ((!bIsInterface && SubsystemClass->IsChildOf(Pair.Key)) || (bIsInterface && SubsystemClass->ImplementsInterface(Pair.Key)))
565     Вызывает UE_CLOGF(Pair.Value->bIsIterating, LogSubsystemCollection, Fatal, "Attempted to deinitialize subsystem %ls while iterating subsystems of type %ls", *Subsystem->GetPathName(), *Pair.Key->GetPathName())
568     Вызывает Pair.Value->Subsystems.Remove(Subsystem)
570     Если (Pair.Value->Subsystems.Num() == 0)
572       Вызывает ClassesToRemove.Add(Pair.Key)
577 Вызывает Subsystem->Deinitialize()
578 Записывает в Subsystem->InternalOwningSubsystem значение nullptr
580 Перебор — for (UClass* ClassToRemove : ClassesToRemove)
582   Вызывает SubsystemArrayMap.Remove(ClassToRemove)
```

<a id="sym-1356018"></a>

## FSubsystemCollectionBase::ActivateExternalSubsystem

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 586 · function

```
void FSubsystemCollectionBase::ActivateExternalSubsystem(UClass * SubsystemClass)
```

AST · строки 586–589

```
588 Вызывает AddAllInstances(MakeConstArrayView(&SubsystemClass, 1))
```

<a id="sym-1356019"></a>

## FSubsystemCollectionBase::DeactivateExternalSubsystem

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 591 · function

```
void FSubsystemCollectionBase::DeactivateExternalSubsystem(UClass * SubsystemClass)
```

AST · строки 591–594

```
593 Вызывает RemoveAllInstances(MakeConstArrayView(&SubsystemClass, 1))
```

<a id="sym-1356020"></a>

## FSubsystemCollectionBase::AddAllInstances

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 596 · function

```
void FSubsystemCollectionBase::AddAllInstances(TConstArrayView<UClass * > SubsystemClasses)
```

AST · строки 596–615

```
599 Вызывает check(IsInGameThread())
601 Объявляет — TArray<UClass*> RelevantClasses;
602 Перебор — for (FSubsystemCollectionBase* SubsystemCollection : GlobalSubsystemCollections)
604   Вызывает RelevantClasses.Reset()
605   Перебор — for (UClass* Class : SubsystemClasses)
607     Если (Class->IsChildOf(SubsystemCollection->BaseType))
609       Вызывает RelevantClasses.Add(Class)
613   Вызывает SubsystemCollection->AddAndInitializeSubsystems(RelevantClasses)
```

<a id="sym-1356021"></a>

## FSubsystemCollectionBase::RemoveAllInstances

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 617 · function

```
void FSubsystemCollectionBase::RemoveAllInstances(TConstArrayView<UClass * > SubsystemClasses)
```

AST · строки 617–635

```
619 Объявляет — TArray<UObject*> SubsystemsToRemove;
620 Перебор — for (UClass* SubsystemClass : SubsystemClasses)
622   Вызывает SubsystemsToRemove.Reset()
623   Вызывает GetObjectsOfClass(SubsystemClass, SubsystemsToRemove)
625   Перебор — for(UObject* SubsystemObj : SubsystemsToRemove)
627     Объявляет — USubsystem* Subsystem = CastChecked<USubsystem>(SubsystemObj);
629     Если (Subsystem->InternalOwningSubsystem)
631       Вызывает Subsystem->InternalOwningSubsystem->RemoveAndDeinitializeSubsystem(Subsystem)
```

<a id="sym-1356022"></a>

## FSubsystemModuleWatcher::OnModulesChanged

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 641 · function

```
void FSubsystemModuleWatcher::OnModulesChanged(FName ModuleThatChanged,EModuleChangeReason ReasonForChange)
```

AST · строки 641–654

```
644 Выбор ветви — switch (ReasonForChange)
646   Ветка EModuleChangeReason::ModuleLoaded
647     Вызывает AddClassesForModule(ModuleThatChanged)
648     Выходит из ближайшего цикла или switch — break;
650   Ветка EModuleChangeReason::ModuleUnloaded
651     Вызывает RemoveClassesForModule(ModuleThatChanged)
652     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1356023"></a>

## FSubsystemModuleWatcher::InitializeModuleWatcher

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 657 · function

```
void FSubsystemModuleWatcher::InitializeModuleWatcher()
```

AST · строки 657–686

```
660 Вызывает check(IsInGameThread())
662 Вызывает check(!ModulesChangedHandle.IsValid())
665 Объявляет — TArray<UClass*> SubsystemClasses;
666 Вызывает GetDerivedClasses(UDynamicSubsystem::StaticClass(), SubsystemClasses, true)
668 Перебор — for (UClass* SubsystemClass : SubsystemClasses)
670   Если (!SubsystemClass->HasAllClassFlags(CLASS_Abstract))
672     Объявляет — UPackage* const ClassPackage = SubsystemClass->GetOuterUPackage();
673     Если (ClassPackage)
675       Объявляет — const FName ModuleName = FPackageName::GetShortFName(ClassPackage->GetFName());
676       Если (FModuleManager::Get().IsModuleLoaded(ModuleName))
678         Объявляет — TArray<UClass*>& ModuleSubsystemClasses = GlobalDynamicSystemModuleMap.FindOrAdd(ModuleName);
679         Вызывает ModuleSubsystemClasses.Add(SubsystemClass)
685 Записывает в ModulesChangedHandle значение FModuleManager::Get().OnModulesChanged().AddStatic(&FSubsystemModuleWatcher::OnModulesChanged)
```

<a id="sym-1356024"></a>

## FSubsystemModuleWatcher::DeinitializeModuleWatcher

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 688 · function

```
void FSubsystemModuleWatcher::DeinitializeModuleWatcher()
```

AST · строки 688–695

```
690 Если (ModulesChangedHandle.IsValid())
692   Вызывает FModuleManager::Get().OnModulesChanged().Remove(ModulesChangedHandle)
693   Вызывает ModulesChangedHandle.Reset()
```

<a id="sym-1356025"></a>

## FSubsystemModuleWatcher::AddClassesForModule

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 697 · function

```
void FSubsystemModuleWatcher::AddClassesForModule(const FName & InModuleName)
```

AST · строки 697–728

```
700 Вызывает check(IsInGameThread())
702 Вызывает check(! GlobalDynamicSystemModuleMap.Contains(InModuleName))
705 Объявляет — const UPackage* const ClassPackage = FindPackage(nullptr, *(FString("/Script/") + InModuleName.ToString()));
706 Если (!ClassPackage)
708   Завершает вызов без значения
711 Объявляет — TArray<UClass*> SubsystemClasses;
712 Объявляет — TArray<UObject*> PackageObjects;
713 Вызывает GetObjectsWithPackage(ClassPackage, PackageObjects, EGetObjectsFlags::None)
714 Перебор — for (UObject* Object : PackageObjects)
716   Объявляет — UClass* const CurrentClass = Cast<UClass>(Object);
717   Если (CurrentClass && !CurrentClass->HasAllClassFlags(CLASS_Abstract) && CurrentClass->IsChildOf(UDynamicSubsystem::StaticClass()))
719     Вызывает SubsystemClasses.Add(CurrentClass)
722 Вызывает FSubsystemCollectionBase::AddAllInstances(SubsystemClasses)
724 Если (SubsystemClasses.Num() > 0)
726   Вызывает GlobalDynamicSystemModuleMap.Add(InModuleName, MoveTemp(SubsystemClasses))
```

<a id="sym-1356026"></a>

## FSubsystemModuleWatcher::RemoveClassesForModule

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 730 · function

```
void FSubsystemModuleWatcher::RemoveClassesForModule(const FName & InModuleName)
```

AST · строки 730–744

```
733 Вызывает check(IsInGameThread())
735 Объявляет — TArray<UClass*>* SubsystemClasses = GlobalDynamicSystemModuleMap.Find(InModuleName);
736 Если (SubsystemClasses)
738   Перебор — for (UClass* SubsystemClass : *SubsystemClasses)
740     Вызывает FSubsystemCollectionBase::RemoveAllInstances(MakeArrayView(&SubsystemClass, 1))
742   Вызывает GlobalDynamicSystemModuleMap.Remove(InModuleName)
```

<a id="sym-1356027"></a>

## UWorldSubsystem::GetWorldRef

Source/Runtime/Engine/Private/Subsystems/WorldSubsystem.cpp, строка 8 · function

```
UWorld & UWorldSubsystem::GetWorldRef() const
```

Границы Ctags · строки 8–11

```
10 Возвращает *CastChecked<UWorld>(GetOuter(), ECastCheckedType::NullChecked)
```

<a id="sym-1356028"></a>

## UWorldSubsystem::GetWorld

Source/Runtime/Engine/Private/Subsystems/WorldSubsystem.cpp, строка 13 · function

```
UWorld * UWorldSubsystem::GetWorld() const
```

AST · строки 13–16

```
15 Возвращает Cast<UWorld>(GetOuter())
```

<a id="sym-1356029"></a>

## UWorldSubsystem::ShouldCreateSubsystem

Source/Runtime/Engine/Private/Subsystems/WorldSubsystem.cpp, строка 18 · function

```
bool UWorldSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 18–27

```
20 Если (!Super::ShouldCreateSubsystem(Outer))
22   Возвращает false
25 Объявляет — UWorld* World = CastChecked<UWorld>(Outer);
26 Возвращает DoesSupportWorldType(World->WorldType)
```

<a id="sym-1356030"></a>

## UWorldSubsystem::DoesSupportWorldType

Source/Runtime/Engine/Private/Subsystems/WorldSubsystem.cpp, строка 29 · function

```
bool UWorldSubsystem::DoesSupportWorldType(const EWorldType::Type WorldType) const
```

AST · строки 29–32

```
31 Возвращает WorldType == EWorldType::Game || WorldType == EWorldType::Editor || WorldType == EWorldType::PIE
```

<a id="sym-1356031"></a>

## UWorldSubsystem::PostInitialize

Source/Runtime/Engine/Private/Subsystems/WorldSubsystem.cpp, строка 34 · function

```
void UWorldSubsystem::PostInitialize()
```

AST · строки 34–38

```
36 Вызывает ensureAlwaysMsgf(!bHasCalledPostInitialize, TEXT("PostInitialize has already been called for subsystem %s"), *GetClass()->GetName())
37 Записывает в bHasCalledPostInitialize значение true
```

<a id="sym-1356032"></a>

## UWorldSubsystem::OnWorldBeginPlay

Source/Runtime/Engine/Private/Subsystems/WorldSubsystem.cpp, строка 40 · function

```
void UWorldSubsystem::OnWorldBeginPlay(UWorld & InWorld)
```

AST · строки 40–44

```
42 Вызывает ensureAlwaysMsgf(!bHasCalledBeginPlay, TEXT("OnWorldBeginPlay has already been called for subsystem %s"), *GetClass()->GetName())
43 Записывает в bHasCalledBeginPlay значение true
```

<a id="sym-1356033"></a>

## UWorldSubsystem::EnsureHasCalledPostInitialize

Source/Runtime/Engine/Private/Subsystems/WorldSubsystem.cpp, строка 46 · function

```
void UWorldSubsystem::EnsureHasCalledPostInitialize() const
```

AST · строки 46–49

```
48 Вызывает ensureAlwaysMsgf(bHasCalledPostInitialize, TEXT("PostInitialize has not been called for subsystem %s, check for missing Super::PostInitialize call."), *GetClass()->GetName())
```

<a id="sym-1356034"></a>

## UWorldSubsystem::EnsureHasCalledBeginPlay

Source/Runtime/Engine/Private/Subsystems/WorldSubsystem.cpp, строка 50 · function

```
void UWorldSubsystem::EnsureHasCalledBeginPlay() const
```

AST · строки 50–53

```
52 Вызывает ensureAlwaysMsgf(bHasCalledBeginPlay, TEXT("OnWorldBeginPlay has not been called for subsystem %s, check for missing Super::OnWorldBeginPlay call."), *GetClass()->GetName())
```

<a id="sym-1356035"></a>

## UTickableWorldSubsystem::UTickableWorldSubsystem

Source/Runtime/Engine/Private/Subsystems/WorldSubsystem.cpp, строка 57 · function

```
UTickableWorldSubsystem::UTickableWorldSubsystem()
```

AST · строки 57–61

```
58 Инициализирует — : FTickableGameObject(ETickableTickType::Never)
59 Пустое тело функции.
```

<a id="sym-1356036"></a>

## UTickableWorldSubsystem::GetTickableGameObjectWorld

Source/Runtime/Engine/Private/Subsystems/WorldSubsystem.cpp, строка 63 · function

```
UWorld * UTickableWorldSubsystem::GetTickableGameObjectWorld() const
```

Возвращает результат GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает GetWorld()
```

<a id="sym-1356037"></a>

## UTickableWorldSubsystem::GetTickableTickType

Source/Runtime/Engine/Private/Subsystems/WorldSubsystem.cpp, строка 68 · function

```
ETickableTickType UTickableWorldSubsystem::GetTickableTickType() const
```

AST · строки 68–78

```
71 Если (IsTemplate() || !bInitialized)
73   Возвращает ETickableTickType::Never
77 Возвращает ETickableTickType::Conditional
```

<a id="sym-1356038"></a>

## UTickableWorldSubsystem::IsAllowedToTick

Source/Runtime/Engine/Private/Subsystems/WorldSubsystem.cpp, строка 80 · function

```
bool UTickableWorldSubsystem::IsAllowedToTick() const
```

AST · строки 80–87

```
84 Вызывает ensureMsgf(bInitialized, TEXT("Tickable subsystem %s tried to tick when not initialized! Check for missing Super call"), *GetFullName())
86 Возвращает bInitialized
```

<a id="sym-1356039"></a>

## UTickableWorldSubsystem::Tick

Source/Runtime/Engine/Private/Subsystems/WorldSubsystem.cpp, строка 89 · function

```
void UTickableWorldSubsystem::Tick(float DeltaTime)
```

AST · строки 89–92

```
91 Вызывает checkf(IsInitialized(), TEXT("Ticking should have been disabled for an uninitialized subsystem!"))
```

<a id="sym-1356040"></a>

## UTickableWorldSubsystem::Initialize

Source/Runtime/Engine/Private/Subsystems/WorldSubsystem.cpp, строка 94 · function

```
void UTickableWorldSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 94–102

```
96 Вызывает Super::Initialize(Collection)
97 Вызывает check(!bInitialized)
98 Записывает в bInitialized значение true
101 Вызывает SetTickableTickType(GetTickableTickType())
```

<a id="sym-1356041"></a>

## UTickableWorldSubsystem::Deinitialize

Source/Runtime/Engine/Private/Subsystems/WorldSubsystem.cpp, строка 104 · function

```
void UTickableWorldSubsystem::Deinitialize()
```

AST · строки 104–112

```
106 Вызывает Super::Deinitialize()
107 Вызывает check(bInitialized)
108 Записывает в bInitialized значение false
111 Вызывает SetTickableTickType(ETickableTickType::Never)
```

<a id="sym-1356042"></a>

## UTickableWorldSubsystem::BeginDestroy

Source/Runtime/Engine/Private/Subsystems/WorldSubsystem.cpp, строка 114 · function

```
void UTickableWorldSubsystem::BeginDestroy()
```

AST · строки 114–119

```
116 Вызывает Super::BeginDestroy()
118 Вызывает ensureMsgf(!bInitialized, TEXT("Tickable subsystem %s was destroyed while still initialized! Check for missing Super::Deinitialize call"), *GetFullName())
```

<a id="sym-1356043"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/SubtitleManager.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogSubtitle)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1356044"></a>

## FSubtitleManager::KillAllSubtitles

Source/Runtime/Engine/Private/SubtitleManager.cpp, строка 22 · function

```
void FSubtitleManager::KillAllSubtitles()
```

Передаёт управление ActiveSubtitles.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает ActiveSubtitles.Empty()
```

<a id="sym-1356045"></a>

## FSubtitleManager::KillSubtitles

Source/Runtime/Engine/Private/SubtitleManager.cpp, строка 27 · function

```
void FSubtitleManager::KillSubtitles(PTRINT SubtitleID)
```

Передаёт управление ActiveSubtitles.Remove с аргументами SubtitleID. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает ActiveSubtitles.Remove(SubtitleID)
```

<a id="sym-1356046"></a>

## FSubtitleManager::QueueSubtitles

Source/Runtime/Engine/Private/SubtitleManager.cpp, строка 32 · function

```
void FSubtitleManager::QueueSubtitles(const FQueueSubtitleParams & QueueSubtitleParams)
```

AST · строки 32–62

```
34 Вызывает check(IsInAudioThread())
36 Вызывает DECLARE_CYCLE_STAT(TEXT("FGameThreadAudioTask.QueueSubtitles"), STAT_AudioQueueSubtitles, STATGROUP_TaskGraphTasks)
38 Вызывает FAudioThread::RunCommandOnGameThread([QueueSubtitleParams]() { UAudioComponent* AudioComponent = UAudioComponent::GetAudioComponentFromID(QueueSubtitleParams.AudioComponentID); if (AudioComponent && AudioComponent->OnQueueSubtitles.IsBound()) { // intercept the subtitles if the delegate is set AudioComponent->OnQueueSubtitles.ExecuteIfBound(QueueSubtitleParams.Subtitles, QueueSubtitleParams.Duration); } else if (UWorld* World = QueueSubtitleParams.WorldPtr.Get()) { // otherwise, pass them on to the subtitle manager for display // Subtitles are hashed based on the associated sound (wave instance). FSubtitleManager::GetSubtitleManager()->QueueSubtitles( QueueSubtitleParams.WaveInstance, QueueSubtitleParams.SubtitlePriority, QueueSubtitleParams.bManualWordWrap, QueueSubtitleParams.bSingleLine, QueueSubtitleParams.Duration, QueueSubtitleParams.Subtitles, QueueSubtitleParams.RequestedStartTime, World->GetAudioTimeSeconds() ); } }, GET_STATID(STAT_AudioQueueSubtitles))
```

<a id="sym-1356047"></a>

## FSubtitleManager::QueueSubtitles::__anon54807cbf0102

Source/Runtime/Engine/Private/SubtitleManager.cpp, строка 38 · function

```
FSubtitleManager::QueueSubtitles::__anon54807cbf0102()
```

Лямбда AST · строки 38–61

```
38 Захват лямбды — [QueueSubtitleParams]
39 Объявляет — UAudioComponent* AudioComponent = UAudioComponent::GetAudioComponentFromID(QueueSubtitleParams.AudioComponentID);
41 Если (AudioComponent && AudioComponent->OnQueueSubtitles.IsBound())
44   Вызывает AudioComponent->OnQueueSubtitles.ExecuteIfBound(QueueSubtitleParams.Subtitles, QueueSubtitleParams.Duration)
46 Иначе
46   Если (UWorld* World = QueueSubtitleParams.WorldPtr.Get())
50     Вызывает FSubtitleManager::GetSubtitleManager()->QueueSubtitles( QueueSubtitleParams.WaveInstance, QueueSubtitleParams.SubtitlePriority, QueueSubtitleParams.bManualWordWrap, QueueSubtitleParams.bSingleLine, QueueSubtitleParams.Duration, QueueSubtitleParams.Subtitles, QueueSubtitleParams.RequestedStartTime, World->GetAudioTimeSeconds() )
```

<a id="sym-1356048"></a>

## FSubtitleManager::QueueSubtitles

Source/Runtime/Engine/Private/SubtitleManager.cpp, строка 64 · function

```
void FSubtitleManager::QueueSubtitles(PTRINT SubtitleID,float Priority,bool bManualWordWrap,bool bSingleLine,float SoundDuration,const TArray<FSubtitleCue> & Subtitles,float InStartTime,float InCurrentTime)
```

AST · строки 64–122

```
66 Вызывает check(GEngine)
67 Вызывает check(IsInGameThread())
69 Если ((Subtitles.Num() == 0) || (Priority == 0.0f))
71   Завершает вызов без значения
74 Если (SoundDuration == 0.0f)
76   Вызывает UE_LOGF(LogSubtitle, Warning, "Received subtitle with no sound duration.")
77   Завершает вызов без значения
80 Если (SubtitleID == 0)
82   Вызывает UE_LOGF(LogSubtitle, Verbose, "Received subtitle with SubtitleID of 0, which likely means the sound associated with it is actually done.  Will not add this subtitle.")
83   Завершает вызов без значения
87 Объявляет — TArray<FSubtitleCue> SubtitlesToAdd;
89 Цикл — for (int32 SubtitleIndex = 1; SubtitleIndex < Subtitles.Num(); ++SubtitleIndex)
91   Если (Subtitles[SubtitleIndex].Time >= InStartTime)
93     Вызывает SubtitlesToAdd.Add(Subtitles[SubtitleIndex - 1])
97 Вызывает SubtitlesToAdd.Add(Subtitles.Last())
101 Перебор — for (FSubtitleCue& Subtitle : SubtitlesToAdd)
103   Если (Subtitle.Time > SoundDuration)
105     Записывает в Subtitle.Time значение SoundDuration
106     Вызывает UE_LOGF(LogSubtitle, Warning, "Subtitle has time offset greater than length of sound - clamping")
109   Обновляет Subtitle.Time операцией -= с InStartTime
110   Обновляет Subtitle.Time операцией += с InCurrentTime
114 Объявляет — FActiveSubtitle& NewSubtitle = ActiveSubtitles.Add(SubtitleID, FActiveSubtitle(0, Priority, bManualWordWrap, bSingleLine, SubtitlesToAdd));
117 Объявляет — FSubtitleCue& Temp = NewSubtitle.Subtitles[NewSubtitle.Subtitles.AddDefaulted()];
119 Записывает в Temp.Text значение FText::GetEmpty()
120 Записывает в Temp.Time значение InCurrentTime + (SoundDuration - InStartTime)
```

<a id="sym-1356049"></a>

## FSubtitleManager::DisplaySubtitle

Source/Runtime/Engine/Private/SubtitleManager.cpp, строка 124 · function

```
void FSubtitleManager::DisplaySubtitle(FCanvas * Canvas,FActiveSubtitle * Subtitle,FIntRect & Parms,const FLinearColor & Color)
```

AST · строки 124–202

```
126 Если (OnSetSubtitleTextDelegate.IsBound())
129   Вызывает DisplaySubtitle_ToDisplays(Subtitle)
130   Завершает вызов без значения
134 Вызывает check(GEngine)
135 Вызывает check(Canvas)
136 Вызывает check(Subtitle != nullptr)
138 Записывает в CurrentSubtitleHeight значение 0.0f
141 Если (!GEngine->GetSubtitleFont())
143   Вызывает UE_LOGF(LogSubtitle, Warning, "NULL GEngine->GetSubtitleFont() - subtitles not rendering!")
144   Завершает вызов без значения
147 Объявляет — float FontHeight = GEngine->GetSubtitleFont()->GetMaxCharHeight();
148 Объявляет — float HeightTest = Canvas->GetRenderTarget()->GetSizeXY().Y;
149 Объявляет — int32 SubtitleHeight = FMath::TruncToInt((FontHeight * MULTILINE_SPACING_SCALING));
150 Объявляет — FIntRect BackgroundBoxOffset = DrawStringOutlineBoxOffset;
153 Если (Subtitle->bSingleLine)
155   Объявляет — const FText& SubtitleText = Subtitle->Subtitles[Subtitle->Index].Text;
157   Если (!SubtitleText.IsEmpty())
161     Обновляет Parms.Max.Y операцией -= с SUBTITLE_CHAR_HEIGHT
163     Объявляет — FCanvasTextItem TextItem(FVector2D(Parms.Min.X + (Parms.Width() / 2), Parms.Max.Y), SubtitleText , GEngine->GetSubtitleFont(), Color);
165     Записывает в TextItem.Depth значение SUBTITLE_SCREEN_DEPTH_FOR_3D
166     Записывает в TextItem.bOutlined значение true
167     Записывает в TextItem.bCentreX значение true
168     Записывает в TextItem.OutlineColor значение FLinearColor::Black
171     Вызывает Canvas->DrawItem(TextItem)
172     Обновляет CurrentSubtitleHeight операцией += с SubtitleHeight
175 Иначе
177   Цикл — for (int32 Idx = Subtitle->Subtitles.Num() - 1; Idx >= 0; Idx--)
179     Объявляет — const FText& SubtitleText = Subtitle->Subtitles[Idx].Text;
182     Если (!SubtitleText.IsEmpty())
184       Объявляет — FCanvasTextItem TextItem(FVector2D(Parms.Min.X + (Parms.Width() / 2), Parms.Max.Y), SubtitleText, GEngine->GetSubtitleFont(), Color);
186       Записывает в TextItem.Depth значение SUBTITLE_SCREEN_DEPTH_FOR_3D
187       Записывает в TextItem.bOutlined значение true
188       Записывает в TextItem.bCentreX значение true
189       Записывает в TextItem.OutlineColor значение FLinearColor::Black
192       Вызывает Canvas->DrawItem(TextItem)
194       Обновляет Parms.Max.Y операцией -= с SubtitleHeight
195       Обновляет CurrentSubtitleHeight операцией += с SubtitleHeight
198       Записывает в BackgroundBoxOffset.Max.Y значение BackgroundBoxOffset.Min.Y
```

<a id="sym-1356050"></a>

## FSubtitleManager::SubtitleCuesToString

Source/Runtime/Engine/Private/SubtitleManager.cpp, строка 205 · function

```
FString FSubtitleManager::SubtitleCuesToString(FActiveSubtitle * Subtitle)
```

AST · строки 205–226

```
207 Объявляет — FString CuesString;
209 Если (Subtitle != nullptr)
211   Перебор — for (const FSubtitleCue& Cue : Subtitle->Subtitles)
213     Если (!Cue.Text.IsEmpty())
215       Если (!CuesString.IsEmpty())
217         Обновляет CuesString операцией += с TEXT('\n')
220       Обновляет CuesString операцией += с Cue.Text.ToString()
225 Возвращает CuesString
```

<a id="sym-1356051"></a>

## FSubtitleManager::DisplaySubtitle_ToDisplays

Source/Runtime/Engine/Private/SubtitleManager.cpp, строка 229 · function

```
void FSubtitleManager::DisplaySubtitle_ToDisplays(FActiveSubtitle * Subtitle)
```

AST · строки 229–267

```
231 Объявляет — FString SubtitleString;
234 Перебор — for (const auto& It : ActiveMovieSubtitles)
236   Если (It.Value.IsValid())
238     Если (!SubtitleString.IsEmpty())
240       Обновляет SubtitleString операцией += с TEXT('\n')
243     Обновляет SubtitleString операцией += с SubtitleCuesToString(It.Value.Get())
247 Если (Subtitle)
249   Если (Subtitle->bSingleLine)
252     Записывает в SubtitleString значение Subtitle->Subtitles[Subtitle->Index].Text.ToString()
254   Иначе
257     Если (!SubtitleString.IsEmpty())
259       Обновляет SubtitleString операцией += с TEXT('\n')
262     Обновляет SubtitleString операцией += с SubtitleCuesToString(Subtitle)
266 Вызывает OnSetSubtitleTextDelegate.Broadcast(SubtitleString.IsEmpty() ? FText::GetEmpty() : FText::FromString(SubtitleString))
```

<a id="sym-1356052"></a>

## FSubtitleManager::SplitLinesToSafeZone

Source/Runtime/Engine/Private/SubtitleManager.cpp, строка 270 · function

```
void FSubtitleManager::SplitLinesToSafeZone(FCanvas * Canvas,FIntRect & SubtitleRegion)
```

AST · строки 270–357

```
272 Объявляет — FString Concatenated;
273 Объявляет — float SoundDuration;
274 Объявляет — float StartTime, SecondsPerChar, Cumulative;
276 Цикл — for (TMap<PTRINT, FActiveSubtitle>::TIterator It(ActiveSubtitles); It; ++It)
278   Объявляет — FActiveSubtitle& Subtitle = It.Value();
279   Если (Subtitle.bSplit)
281     Переходит к следующей итерации — continue;
285   Вызывает Concatenated.Empty(256)
288   Объявляет — FSubtitleCue& Initial = Subtitle.Subtitles[0];
289   Записывает в Concatenated значение Initial.Text.ToString()
290   Записывает в StartTime значение Initial.Time
291   Записывает в SoundDuration значение 0.0f
293   Цикл — for (int32 SubtitleIndex = 1; SubtitleIndex < Subtitle.Subtitles.Num(); ++SubtitleIndex)
295     Объявляет — FSubtitleCue& Subsequent = Subtitle.Subtitles[SubtitleIndex];
296     Обновляет Concatenated операцией += с Subsequent.Text.ToString()
298     Записывает в SoundDuration значение Subsequent.Time - StartTime
302   Объявляет — int32 SubIdx = Concatenated.Find(TEXT("/n"));
303   Цикл с условием — while (SubIdx >= 0)
305     Записывает в Concatenated значение Concatenated.Left(SubIdx) + ((TCHAR)L'\n') + Concatenated.Right(Concatenated.Len() - (SubIdx + 2))
306     Записывает в SubIdx значение Concatenated.Find(TEXT("/n"))
309   Записывает в SubIdx значение Concatenated.Find(TEXT("\\n"))
310   Цикл с условием — while (SubIdx >= 0)
312     Записывает в Concatenated значение Concatenated.Left(SubIdx) + ((TCHAR)L'\n') + Concatenated.Right(Concatenated.Len() - (SubIdx + 2))
313     Записывает в SubIdx значение Concatenated.Find(TEXT("\\n"))
317   Записывает в SecondsPerChar значение SoundDuration / Concatenated.Len()
320   Объявляет — TArray<FWrappedStringElement> Lines;
321   Объявляет — FTextSizingParameters RenderParms(0.0f, 0.0f, SubtitleRegion.Width(), 0.0f, GEngine->GetSubtitleFont());
322   Вызывает Canvas->WrapString(RenderParms, 0, *Concatenated, Lines)
325   Вызывает Subtitle.Subtitles.Empty()
326   Записывает в Cumulative значение 0.0f
328   Цикл — for (int32 SubtitleIndex = 0; SubtitleIndex < Lines.Num(); ++SubtitleIndex)
330     Объявляет — FSubtitleCue& Line = Subtitle.Subtitles[Subtitle.Subtitles.AddDefaulted()];
331     Записывает в Line.Text значение FText::FromString(Lines[SubtitleIndex].Value)
332     Записывает в Line.Time значение StartTime + Cumulative
334     Обновляет Cumulative операцией += с SecondsPerChar * Line.Text.ToString().Len()
338   Объявляет — FSubtitleCue& Temp = Subtitle.Subtitles[Subtitle.Subtitles.AddDefaulted()];
340   Записывает в Temp.Text значение FText::GetEmpty()
341   Записывает в Temp.Time значение StartTime + SoundDuration
344   Вызывает UE_LOGF(LogAudio, Log, "Splitting subtitle:")
346   Цикл — for (int32 SubtitleIndex = 0; SubtitleIndex < Subtitle.Subtitles.Num() - 1; ++SubtitleIndex)
348     Объявляет — FSubtitleCue& Cue = Subtitle.Subtitles[SubtitleIndex];
349     Объявляет — FSubtitleCue& NextCue = Subtitle.Subtitles[SubtitleIndex + 1];
351     Вызывает UE_LOGF(LogAudio, Log, " ... '%ls' at %g to %g", *(Cue.Text.ToString()), Cue.Time, NextCue.Time)
355   Записывает в Subtitle.bSplit значение true
```

<a id="sym-1356053"></a>

## FSubtitleManager::TrimRegionToSafeZone

Source/Runtime/Engine/Private/SubtitleManager.cpp, строка 360 · function

```
void FSubtitleManager::TrimRegionToSafeZone(FCanvas * Canvas,FIntRect & InOutSubtitleRegion)
```

AST · строки 360–383

```
362 Объявляет — FIntRect SafeZone;
365 Записывает в SafeZone.Min.X значение (10 * Canvas->GetRenderTarget()->GetSizeXY().X) / 100
366 Записывает в SafeZone.Min.Y значение (10 * Canvas->GetRenderTarget()->GetSizeXY().Y) / 100
367 Записывает в SafeZone.Max.X значение Canvas->GetRenderTarget()->GetSizeXY().X - SafeZone.Min.X
368 Записывает в SafeZone.Max.Y значение Canvas->GetRenderTarget()->GetSizeXY().Y - SafeZone.Min.Y
372 Если ((InOutSubtitleRegion.Min.X < SafeZone.Min.X) || (InOutSubtitleRegion.Max.X > SafeZone.Max.X))
374   Объявляет — int32 Delta = FMath::Max(SafeZone.Min.X - InOutSubtitleRegion.Min.X, InOutSubtitleRegion.Max.X - SafeZone.Max.X);
375   Обновляет InOutSubtitleRegion.Min.X операцией += с Delta
376   Обновляет InOutSubtitleRegion.Max.X операцией -= с Delta
379 Если (InOutSubtitleRegion.Max.Y > SafeZone.Max.Y)
381   Записывает в InOutSubtitleRegion.Max.Y значение SafeZone.Max.Y
```

<a id="sym-1356054"></a>

## FSubtitleManager::FindHighestPrioritySubtitle

Source/Runtime/Engine/Private/SubtitleManager.cpp, строка 386 · function

```
PTRINT FSubtitleManager::FindHighestPrioritySubtitle(float CurrentTime)
```

AST · строки 386–418

```
389 Объявляет — float HighestPriority = -1.0f;
390 Объявляет — PTRINT HighestPriorityID = 0;
392 Цикл — for (TMap<PTRINT, FActiveSubtitle>::TIterator It(ActiveSubtitles); It; ++It)
394   Объявляет — FActiveSubtitle& Subtitle = It.Value();
397   Если (Subtitle.Index == Subtitle.Subtitles.Num() - 1)
399     Вызывает It.RemoveCurrent()
400     Переходит к следующей итерации — continue;
403   Объявляет — FSubtitleCue& SubtitleCue = Subtitle.Subtitles[Subtitle.Index];
405   Если (CurrentTime >= Subtitle.Subtitles[Subtitle.Index + 1].Time)
407     Операция — Subtitle.Index++
410   Если (Subtitle.Priority > HighestPriority)
412     Записывает в HighestPriority значение Subtitle.Priority
413     Записывает в HighestPriorityID значение It.Key()
417 Возвращает (HighestPriorityID)
```

<a id="sym-1356055"></a>

## FSubtitleManager::DisplaySubtitles

Source/Runtime/Engine/Private/SubtitleManager.cpp, строка 421 · function

```
void FSubtitleManager::DisplaySubtitles(FCanvas * InCanvas,FIntRect & InSubtitleRegion,float InAudioTimeSeconds)
```

AST · строки 421–480

```
423 Если (OnSetSubtitleTextDelegate.IsBound())
427   Объявляет — PTRINT HighestPriorityID = FindHighestPrioritySubtitle(InAudioTimeSeconds);
428   Объявляет — FActiveSubtitle* Subtitle = HighestPriorityID ? ActiveSubtitles.Find(HighestPriorityID) : nullptr;
429   Вызывает DisplaySubtitle_ToDisplays(Subtitle)
431 Иначе
433   Вызывает check(GEngine)
434   Вызывает check(InCanvas)
436   Если (GEngine->bSubtitlesForcedOff || !GEngine->bSubtitlesEnabled)
438     Завершает вызов без значения
441   Если (!GEngine->GetSubtitleFont())
443     Вызывает UE_LOGF(LogSubtitle, Warning, "NULL GEngine->GetSubtitleFont() - subtitles not rendering!")
444     Завершает вызов без значения
447   Если (InSubtitleRegion.Area() > 0)
450     Вызывает TrimRegionToSafeZone(InCanvas, InSubtitleRegion)
453     Вызывает SplitLinesToSafeZone(InCanvas, InSubtitleRegion)
456     Объявляет — PTRINT HighestPriorityID = FindHighestPrioritySubtitle(InAudioTimeSeconds);
459     Если (HighestPriorityID)
461       Объявляет — FActiveSubtitle* Subtitle = ActiveSubtitles.Find(HighestPriorityID);
462       Вызывает DisplaySubtitle(InCanvas, Subtitle, InSubtitleRegion, FLinearColor::White)
464     Иначе
464       Если (ActiveMovieSubtitles.Num() > 0)
466         Перебор — for (const auto& It : ActiveMovieSubtitles)
468           Если (It.Value.IsValid())
470             Вызывает DisplaySubtitle(InCanvas, It.Value.Get(), InSubtitleRegion, FLinearColor::White)
474       Иначе
476         Записывает в CurrentSubtitleHeight значение 0.0f
```

<a id="sym-1356056"></a>

## FSubtitleManager::GetSubtitleManager

Source/Runtime/Engine/Private/SubtitleManager.cpp, строка 483 · function

```
FSubtitleManager * FSubtitleManager::GetSubtitleManager()
```

AST · строки 483–487

```
485 Объявляет — static FSubtitleManager* SSubtitleManager = new FSubtitleManager();
486 Возвращает SSubtitleManager
```

<a id="sym-1356057"></a>

## FSubtitleManager::SetMovieSubtitle

Source/Runtime/Engine/Private/SubtitleManager.cpp, строка 489 · function

```
void FSubtitleManager::SetMovieSubtitle(UObject * SubtitleOwner,const TArray<FString> & Subtitles)
```

AST · строки 489–517

```
491 Если (SubtitleOwner != nullptr)
493   Объявляет — TSharedPtr<FActiveSubtitle>& MovieSubtitle = ActiveMovieSubtitles.FindOrAdd(SubtitleOwner);
495   Вызывает MovieSubtitle.Reset()
497   Если (Subtitles.Num() > 0)
499     Объявляет — TArray<FSubtitleCue> Cues;
501     Перебор — for (const FString& Subtitle : Subtitles)
503       Объявляет — FSubtitleCue Cue;
504       Записывает в Cue.Text значение FText::FromString(Subtitle)
506       Вызывает Cues.Add(Cue)
509     Объявляет — const int32 Index = 0;
510     Объявляет — const float Priority = 1.0f;
511     Объявляет — const bool bSplit = true;
512     Объявляет — const bool bSingleLine = false;
514     Записывает в MovieSubtitle значение MakeShared<FActiveSubtitle>(Index, Priority, bSplit, bSingleLine, Cues)
```

<a id="sym-1356058"></a>

## USubtitleAssetUserData::PostEditChangeProperty

Source/Runtime/Engine/Private/Subtitles/SubtitlesAndClosedCaptionsTypes.cpp, строка 8 · function

```
void USubtitleAssetUserData::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 8–17

```
10 Перебор — for (FSubtitleAssetData& Subtitle : Subtitles)
12   Записывает в Subtitle.bCanEditDuration значение (Subtitle.SubtitleDurationType == ESubtitleDurationType::UseDurationProperty)
16 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1356059"></a>

## USubtitleAssetUserData::PostInitProperties

Source/Runtime/Engine/Private/Subtitles/SubtitlesAndClosedCaptionsTypes.cpp, строка 19 · function

```
void USubtitleAssetUserData::PostInitProperties()
```

AST · строки 19–28

```
22 Вызывает Super::PostInitProperties()
24 Перебор — for (FSubtitleAssetData& Subtitle : Subtitles)
26   Записывает в Subtitle.bCanEditDuration значение (Subtitle.SubtitleDurationType == ESubtitleDurationType::UseDurationProperty)
```

<a id="sym-1356060"></a>

## USubtitleAssetUserData::PostLoad

Source/Runtime/Engine/Private/Subtitles/SubtitlesAndClosedCaptionsTypes.cpp, строка 30 · function

```
void USubtitleAssetUserData::PostLoad()
```

AST · строки 30–39

```
33 Вызывает Super::PostLoad()
35 Перебор — for (FSubtitleAssetData& Subtitle : Subtitles)
37   Записывает в Subtitle.bCanEditDuration значение (Subtitle.SubtitleDurationType == ESubtitleDurationType::UseDurationProperty)
```

<a id="sym-1356061"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/SystemSettings.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSystemSettings,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1356062"></a>

## GetSectionName

Source/Runtime/Engine/Private/SystemSettings.cpp, строка 34 · function

```
const TCHAR * GetSectionName(bool bIsEditor)
```

AST · строки 34–59

```
37 Объявляет — FString OverrideSubName;
38 Если (FParse::Value(FCommandLine::Get(), TEXT("-SystemSettings="), OverrideSubName))
41   Объявляет — static TCHAR ReturnedOverrideName[256] = TEXT("SystemSettings");
43   Объявляет — static int32 SystemSettingsStrLen = FCString::Strlen(ReturnedOverrideName);
44   Если (FCString::Strnicmp(*OverrideSubName, TEXT("SystemSettings"), SystemSettingsStrLen) == 0)
46     Вызывает FCString::Strncpy(ReturnedOverrideName + SystemSettingsStrLen, (*OverrideSubName + SystemSettingsStrLen), UE_ARRAY_COUNT(ReturnedOverrideName) - SystemSettingsStrLen)
49   Иначе
51     Вызывает FCString::Strncpy(ReturnedOverrideName + SystemSettingsStrLen, *OverrideSubName, UE_ARRAY_COUNT(ReturnedOverrideName) - SystemSettingsStrLen)
54   Возвращает ReturnedOverrideName
58 Возвращает bIsEditor ? GIniSectionEditor : GIniSectionGame
```

<a id="sym-1356063"></a>

## FSystemSettingsData::FSystemSettingsData

Source/Runtime/Engine/Private/SystemSettings.cpp, строка 64 · function

```
FSystemSettingsData::FSystemSettingsData()
```

AST · строки 64–66

```
65 Пустое тело функции.
```

<a id="sym-1356064"></a>

## FSetCVarFromIni::FSetCVarFromIni

Source/Runtime/Engine/Private/SystemSettings.cpp, строка 74 · function

```
FSetCVarFromIni::FSetCVarFromIni(const FString & InIniFilename)
```

AST · строки 74–76

```
75 Инициализирует — : IniFilename(InIniFilename)
76 Пустое тело функции.
```

<a id="sym-1356065"></a>

## FSetCVarFromIni::OnEntry

Source/Runtime/Engine/Private/SystemSettings.cpp, строка 78 · function

```
void FSetCVarFromIni::OnEntry(const TCHAR * Key,const TCHAR * Value)
```

Передаёт управление UE::ConfigUtilities::OnSetCVarFromIniEntry с аргументами *IniFilename, Key, Value, ECVF_SetBySystemSettingsIni. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает UE::ConfigUtilities::OnSetCVarFromIniEntry(*IniFilename, Key, Value, ECVF_SetBySystemSettingsIni)
```

<a id="sym-1356066"></a>

## FSystemSettingsData::LoadFromIni

Source/Runtime/Engine/Private/SystemSettings.cpp, строка 85 · function

```
void FSystemSettingsData::LoadFromIni(const TCHAR * IniSection,const FString & IniFilename,bool bAllowMissingValues,bool * FoundValues)
```

AST · строки 85–106

```
88 Объявляет — FString BasedOnSection;
89 Если (GConfig->GetString(IniSection, TEXT("BasedOn"), BasedOnSection, IniFilename))
92   Вызывает LoadFromIni(*BasedOnSection, IniFilename, true, FoundValues)
97 Объявляет — FSetCVarFromIni Delegate(IniFilename);
98 Объявляет — FKeyValueSink Visitor;
100 Вызывает Visitor.BindRaw(&Delegate, &FSetCVarFromIni::OnEntry)
102 Вызывает GConfig->ForEachEntry(Visitor, IniSection, IniFilename)
104 Вызывает IConsoleManager::Get().CallAllConsoleVariableSinks()
```

<a id="sym-1356067"></a>

## FSystemSettings::FSystemSettings

Source/Runtime/Engine/Private/SystemSettings.cpp, строка 111 · function

```
FSystemSettings::FSystemSettings()
```

AST · строки 111–120

```
111 Инициализирует — : bIsEditor( false ), Force0Mask(ESFIM_All0), Force1Mask(ESFIM_All0)
117 Объявляет — static int32 InstanceCount = 0;
118 Операция — ++InstanceCount
119 Вызывает check(InstanceCount == 1)
```

<a id="sym-1356068"></a>

## FSystemSettings::RegisterShowFlagConsoleVariables

Source/Runtime/Engine/Private/SystemSettings.cpp, строка 122 · function

```
void FSystemSettings::RegisterShowFlagConsoleVariables()
```

AST с фрагментами · строки 122–165

```
124 Операция — struct FIterSink { FIterSink(FSystemSettings& InThis) : This(InThis) { } bool OnEngineShowFlag(uint32 InIndex, const FString& InName) { uint32 ShowFlagIndex = FEngineShowFlags::FindIndexByName(*InName); // internal error check(ShowFlagIndex != -1); // Note: showflags cvars should not be used as options because they are considered as cheat cvars which cannot be altered by the user IConsoleManager::Get().RegisterConsoleVariableBitRef(*(FString("ShowFlag.") + InName), *InName, ShowFlagIndex, (uint8*)&This.Force0Mask, (uint8*)&This.Force1Mask, TEXT("Allows to override a specific showflag (works in editor and game, \"show\" only works in game and UI only in editor)\n") TEXT("Useful to run a build many time with the same showflags (when put in consolevariables.ini like \"showflag.abc=0\")\n") TEXT(" 0: force the showflag to be OFF\n") TEXT(" 1: force the showflag to be ON\n") TEXT(" 2: do not override this showflag (default)"), ECVF_Cheat); return true; } bool OnCustomShowFlag(uint32 InIndex, const FString& InName) { // FEngineShowFlags registers its own integer console variables for custom show flags as they are registered by modules loading return false; } FSystemSettings& This; }
162 Объявляет — FIterSink Sink(*this);
164 Вызывает FEngineShowFlags::IterateAllFlags(Sink)
```

<a id="sym-1356069"></a>

## FSystemSettings::RegisterShowFlagConsoleVariables::FIterSink::FIterSink

Source/Runtime/Engine/Private/SystemSettings.cpp, строка 126 · function

```
FSystemSettings::RegisterShowFlagConsoleVariables::FIterSink::FIterSink(FSystemSettings & InThis)
```

AST · строки 126–128

```
126 Инициализирует — : This(InThis)
127 Пустое тело функции.
```

<a id="sym-1356070"></a>

## FSystemSettings::RegisterShowFlagConsoleVariables::FIterSink::OnEngineShowFlag

Source/Runtime/Engine/Private/SystemSettings.cpp, строка 130 · function

```
bool FSystemSettings::RegisterShowFlagConsoleVariables::FIterSink::OnEngineShowFlag(uint32 InIndex,const FString & InName)
```

AST с фрагментами · строки 130–151

```
132 Объявляет — uint32 ShowFlagIndex = FEngineShowFlags::FindIndexByName(*InName);
135 Вызывает check(ShowFlagIndex != -1)
138 Вызывает IConsoleManager::Get().RegisterConsoleVariableBitRef(*(FString("ShowFlag.") + InName), *InName, ShowFlagIndex, (uint8*)&This.Force0Mask, (uint8*)&This.Force1Mask, TEXT("Allows to override a specific showflag (works in editor and game, \"show\" only works in game and UI only in editor)\n") TEXT("Useful to run a build many time with the same showflags (when put in consolevariables.ini like \"showflag.abc=0\")\n") TEXT(" 0: force the showflag to be OFF\n") TEXT(" 1: force the showflag to be ON\n") TEXT(" 2: do not override this showflag (default)"), ECVF_Cheat)
150 Возвращает true
```

<a id="sym-1356071"></a>

## FSystemSettings::RegisterShowFlagConsoleVariables::FIterSink::OnCustomShowFlag

Source/Runtime/Engine/Private/SystemSettings.cpp, строка 153 · function

```
bool FSystemSettings::RegisterShowFlagConsoleVariables::FIterSink::OnCustomShowFlag(uint32 InIndex,const FString & InName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 153–157

```
156 Возвращает false
```

<a id="sym-1356072"></a>

## TestBitFieldFunctions

Source/Runtime/Engine/Private/SystemSettings.cpp, строка 171 · function

```
void TestBitFieldFunctions()
```

AST · строки 171–208

```
173 Ветка препроцессора — #if DO_CHECK
174   Операция — struct FTestMask { // 48 bits should be enough for testing endianess uint32 B00:1; uint32 B01:1; uint32 B02:1; uint32 B03:1; uint32 B04:1; uint32 B05:1; uint32 B06:1; uint32 B07:1; uint32 B08:1; uint32 B09:1; uint32 B0a:1; uint32 B0b:1; uint32 B0c:1; uint32 B0d:1; uint32 B0e:1; uint32 B0f:1; uint32 B10:1; uint32 B11:1; uint32 B12:1; uint32 B13:1; uint32 B14:1; uint32 B15:1; uint32 B16:1; uint32 B17:1; uint32 B18:1; uint32 B19:1; uint32 B1a:1; uint32 B1b:1; uint32 B1c:1; uint32 B1d:1; uint32 B1e:1; uint32 B1f:1; uint32 B20:1; uint32 B21:1; uint32 B22:1; uint32 B23:1; uint32 B24:1; uint32 B25:1; uint32 B26:1; uint32 B27:1; uint32 B28:1; uint32 B29:1; uint32 B2a:1; uint32 B2b:1; uint32 B2c:1; uint32 B2d:1; uint32 B2e:1; uint32 B2f:1; }
182   Объявляет — FTestMask Mask;
183   Объявляет — uint8* Mem = (uint8*)&Mask;
187   Вызывает memset(&Mask, 0, sizeof(FTestMask))
188   Записывает в Mask.B00 значение 1
189   Вызывает check(FMath::ExtractBoolFromBitfield(Mem, 0x00) == true)
190   Вызывает FMath::SetBoolInBitField(Mem, 0x00, false)
191   Вызывает check(!Mask.B00)
194   Вызывает memset(&Mask, 0, sizeof(FTestMask))
195   Записывает в Mask.B11 значение 1
196   Вызывает check(FMath::ExtractBoolFromBitfield(Mem, 0x11) == true)
197   Вызывает FMath::SetBoolInBitField(Mem, 0x11, false)
198   Вызывает check(!Mask.B11)
201   Вызывает memset(&Mask, 0, sizeof(FTestMask))
202   Записывает в Mask.B22 значение 1
203   Вызывает check(FMath::ExtractBoolFromBitfield(Mem, 0x22) == true)
204   Вызывает FMath::SetBoolInBitField(Mem, 0x22, false)
205   Вызывает check(!Mask.B11)
```

<a id="sym-1356073"></a>

## FSystemSettings::Initialize

Source/Runtime/Engine/Private/SystemSettings.cpp, строка 215 · function

```
void FSystemSettings::Initialize(bool bSetupForEditor)
```

AST · строки 215–238

```
217 Вызывает TestBitFieldFunctions()
219 Вызывает RegisterShowFlagConsoleVariables()
222 Объявляет — FSystemSettingsData DefaultSettings;
223 Вызывает DefaultSettings.LoadFromIni(GetSectionName(false), GEngineIni, false)
225 Записывает в bIsEditor значение bSetupForEditor
227 Операция — (FSystemSettingsData&)(*this) = DefaultSettings
228 Вызывает LoadFromIni()
230 Вызывает ApplyOverrides()
232 Вызывает IConsoleManager::Get().RegisterConsoleVariableSink_Handle(FConsoleCommandDelegate::CreateRaw(this, &FSystemSettings::CVarSink))
235 Объявляет — int32 MinTextureResidentMipCount = 7;
236 Вызывает GConfig->GetInt(TEXT("TextureStreaming"), TEXT("MinTextureResidentMipCount"), MinTextureResidentMipCount, GEngineIni)
237 Вызывает UTexture2D::SetMinTextureResidentMipCount(MinTextureResidentMipCount)
```

<a id="sym-1356074"></a>

## FSystemSettings::CVarSink

Source/Runtime/Engine/Private/SystemSettings.cpp, строка 240 · function

```
void FSystemSettings::CVarSink()
```

Передаёт управление ApplyOverrides без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 240–243

```
242 Вызывает ApplyOverrides()
```

<a id="sym-1356075"></a>

## FSystemSettings::Exec

Source/Runtime/Engine/Private/SystemSettings.cpp, строка 246 · function

```
bool FSystemSettings::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 246–250

```
249 Возвращает false
```

<a id="sym-1356076"></a>

## FSystemSettings::LoadFromIni

Source/Runtime/Engine/Private/SystemSettings.cpp, строка 260 · function

```
void FSystemSettings::LoadFromIni()
```

AST · строки 260–263

```
262 Вызывает FSystemSettingsData::LoadFromIni(GetSectionName(bIsEditor))
```

<a id="sym-1356077"></a>

## FSystemSettings::ApplyOverrides

Source/Runtime/Engine/Private/SystemSettings.cpp, строка 265 · function

```
void FSystemSettings::ApplyOverrides()
```

AST · строки 265–320

```
267 Объявляет — EConsoleVariableFlags SetBy = ECVF_SetByMask;
269 Если (FPlatformProperties::SupportsWindowedMode())
271   Если (CVarUseMaxQualityMode.GetValueOnGameThread() != 0)
273     Записывает в SetBy значение (EConsoleVariableFlags)(CVarUseMaxQualityMode.AsVariable()->GetFlags() & ECVF_SetByMask)
276   Если (FParse::Param(FCommandLine::Get(),TEXT("MAXQUALITYMODE")))
278     Записывает в SetBy значение ECVF_SetByCommandline
282 Если (SetBy != ECVF_SetByMask)
286   Объявляет — static auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Shadow.MinResolution"));
287   Вызывает CVar->Set(16, SetBy)
292   Объявляет — static auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Shadow.FadeResolution"));
293   Вызывает CVar->Set(1, SetBy)
298   Объявляет — static auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Shadow.MinPreShadowResolution"));
299   Вызывает CVar->Set(16, SetBy)
304   Объявляет — static auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Shadow.PreShadowFadeResolution"));
305   Вызывает CVar->Set(1, SetBy)
310   Объявляет — static auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Shadow.TexelsPerPixel"));
311   Вызывает CVar->Set(4.0f, SetBy)
316   Объявляет — static auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Shadow.PreShadowResolutionFactor"));
317   Вызывает CVar->Set(1.0f, SetBy)
```

<a id="sym-1356078"></a>

## OnSetCVarFromIniEntry

Source/Runtime/Engine/Private/SystemSettings.cpp, строка 323 · function

```
void OnSetCVarFromIniEntry(const TCHAR * IniFile,const TCHAR * Key,const TCHAR * Value,uint32 SetBy,bool bAllowCheating)
```

Передаёт управление UE::ConfigUtilities::OnSetCVarFromIniEntry с аргументами IniFile, Key, Value, SetBy, bAllowCheating. Сам вызов записан как отдельная инструкция.

AST · строки 323–326

```
325 Вызывает UE::ConfigUtilities::OnSetCVarFromIniEntry(IniFile, Key, Value, SetBy, bAllowCheating)
```

<a id="sym-1356079"></a>

## ATargetPoint::ATargetPoint

Source/Runtime/Engine/Private/TargetPoint.cpp, строка 12 · function

```
ATargetPoint::ATargetPoint(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–75

```
13 Инициализирует — : Super(ObjectInitializer)
15 Объявляет — USceneComponent* SceneComponent = CreateDefaultSubobject<USceneComponent>(TEXT("SceneComp"));
17 Записывает в RootComponent значение SceneComponent
19 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20   Записывает в SpriteComponent значение CreateEditorOnlyDefaultSubobject<UBillboardComponent>(TEXT("Sprite"))
21   Записывает в ArrowComponent значение CreateEditorOnlyDefaultSubobject<UArrowComponent>(TEXT("Arrow"))
23   Если (!IsRunningCommandlet())
26     Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> TargetIconSpawnObject; ConstructorHelpers::FObjectFinderOptional<UTexture2D> TargetIconObject; FName ID_TargetPoint; FText NAME_TargetPoint; FConstructorStatics() : TargetIconSpawnObject(TEXT("/Engine/EditorMaterials/TargetIconSpawn")) , TargetIconObject(TEXT("/Engine/EditorResources/S_TargetPoint")) , ID_TargetPoint(TEXT("TargetPoint")) , NAME_TargetPoint(NSLOCTEXT("SpriteCategory", "TargetPoint", "Target Points")) { } }
40     Объявляет — static FConstructorStatics ConstructorStatics;
42     Если (SpriteComponent)
44       Записывает в SpriteComponent->Sprite значение ConstructorStatics.TargetIconObject.Get()
45       Вызывает SpriteComponent->SetRelativeScale3D_Direct(FVector(0.5f, 0.5f, 0.5f))
46       Записывает в SpriteComponent->SpriteInfo.Category значение ConstructorStatics.ID_TargetPoint
47       Записывает в SpriteComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_TargetPoint
48       Записывает в SpriteComponent->bIsScreenSizeScaled значение true
50       Вызывает SpriteComponent->SetupAttachment(SceneComponent)
53     Если (ArrowComponent)
55       Записывает в ArrowComponent->ArrowColor значение FColor(150, 200, 255)
57       Записывает в ArrowComponent->ArrowSize значение 0.5f
58       Записывает в ArrowComponent->bTreatAsASprite значение true
59       Записывает в ArrowComponent->SpriteInfo.Category значение ConstructorStatics.ID_TargetPoint
60       Записывает в ArrowComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_TargetPoint
61       Вызывает ArrowComponent->SetupAttachment(SpriteComponent)
62       Записывает в ArrowComponent->bIsScreenSizeScaled значение true
65       Если (SpriteComponent)
67         Вызывает ArrowComponent->SetRelativeScale3D((FVector::OneVector / SpriteComponent->GetRelativeScale3D()))
73 Вызывает SetHidden(true)
74 Вызывает SetCanBeDamaged(false)
```

<a id="sym-1356080"></a>

## ATargetPoint::ATargetPoint::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/TargetPoint.cpp, строка 32 · function

```
ATargetPoint::ATargetPoint::FConstructorStatics::FConstructorStatics()
```

AST · строки 32–38

```
33 Инициализирует — : TargetIconSpawnObject(TEXT("/Engine/EditorMaterials/TargetIconSpawn")) , TargetIconObject(TEXT("/Engine/EditorResources/S_TargetPoint")) , ID_TargetPoint(TEXT("TargetPoint")) , NAME_TargetPoint(NSLOCTEXT("SpriteCategory", "TargetPoint", "Target Points"))
37 Пустое тело функции.
```

<a id="sym-1356081"></a>

## ATargetPoint::GetSpriteComponent

Source/Runtime/Engine/Private/TargetPoint.cpp, строка 79 · function

```
UBillboardComponent * ATargetPoint::GetSpriteComponent() const
```

AST · строки 79–79

```
79 Возвращает SpriteComponent
```

<a id="sym-1356082"></a>

## ATargetPoint::GetArrowComponent

Source/Runtime/Engine/Private/TargetPoint.cpp, строка 81 · function

```
UArrowComponent * ATargetPoint::GetArrowComponent() const
```

AST · строки 81–81

```
81 Возвращает ArrowComponent
```

<a id="sym-1356083"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTaskSync,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1356084"></a>

## UTaskSyncManagerSettings::PostEditChangeProperty

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 27 · function

```
void UTaskSyncManagerSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 27–33

```
29 Если (FTaskSyncManager* Manager = FTaskSyncManager::Get())
31   Вызывает Manager->ReloadRegisteredData()
```

<a id="sym-1356085"></a>

## UTaskSyncManagerSettings::SupportsAutoRegistration

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 35 · function

```
bool UTaskSyncManagerSettings::SupportsAutoRegistration() const
```

AST · строки 35–38

```
37 Возвращает bCreateTaskSyncManager
```

<a id="sym-1356086"></a>

## FWorldContextId::GetContextIdForWorld

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 41 · function

```
FWorldContextId FWorldContextId::GetContextIdForWorld(const UWorld * World)
```

AST с фрагментами · строки 41–85

```
43 Если (World)
46   Объявляет — constexpr FInternalId PIEWorldStart = 1;
47   Объявляет — constexpr FInternalId TestWorldStart = 256;
48   Объявляет — uint32 CurrentWorldIndex = 0;
50   Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
52     Если (World == Context.World())
54       Если (CurrentWorldIndex == 0)
56         Вызывает ensure(Context.WorldType == EWorldType::Game || Context.WorldType == EWorldType::Editor)
58         Возвращает FWorldContextId(FWorldContextId::DefaultWorldContextId)
60       Ветка препроцессора — #if WITH_EDITOR
61         Объявляет — else if (Context.PIEInstance >= 0)
63         Вызывает check(Context.PIEInstance < TestWorldStart - 1)
64         Возвращает FWorldContextId(Context.PIEInstance + PIEWorldStart)
68       Объявляет — else if (Context.WorldType == EWorldType::Game || Context.WorldType == EWorldType::GamePreview || Context.WorldType == EWorldType::EditorPreview)
71       Возвращает FWorldContextId(TestWorldStart + Context.ContextHandle.GetNumber())
73       Операция — else { return FWorldContextId()
80   Операция — CurrentWorldIndex++
```

<a id="sym-1356087"></a>

## FActiveSyncWorkHandle::~FActiveSyncWorkHandle

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 87 · function

```
FActiveSyncWorkHandle::~FActiveSyncWorkHandle()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает Reset()
```

<a id="sym-1356088"></a>

## FActiveSyncWorkHandle::IsValid

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 92 · function

```
bool FActiveSyncWorkHandle::IsValid() const
```

Возвращает результат SyncPoint.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает SyncPoint.IsValid()
```

<a id="sym-1356089"></a>

## FActiveSyncWorkHandle::GetDependencyTickFunction

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 97 · function

```
FTickFunction * FActiveSyncWorkHandle::GetDependencyTickFunction()
```

AST · строки 97–109

```
99 Если (IsInGameThread())
101   Объявляет — FActiveSyncPoint* SyncPointFunction = SyncPoint.Get();
102   Если (SyncPointFunction && !SyncPointFunction->IsTickGroupWork())
105     Возвращает SyncPointFunction
108 Возвращает nullptr
```

<a id="sym-1356090"></a>

## FActiveSyncWorkHandle::HasReservedWork

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 111 · function

```
bool FActiveSyncWorkHandle::HasReservedWork() const
```

AST · строки 111–114

```
113 Возвращает bWorkReserved
```

<a id="sym-1356091"></a>

## FActiveSyncWorkHandle::HasRequestedWork

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 116 · function

```
bool FActiveSyncWorkHandle::HasRequestedWork() const
```

AST · строки 116–119

```
118 Возвращает bWorkRequested
```

<a id="sym-1356092"></a>

## FActiveSyncWorkHandle::HasWorkQueue

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 121 · function

```
bool FActiveSyncWorkHandle::HasWorkQueue() const
```

AST · строки 121–124

```
123 Возвращает bHasWorkQueue
```

<a id="sym-1356093"></a>

## FActiveSyncWorkHandle::AbandonWork

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 126 · function

```
bool FActiveSyncWorkHandle::AbandonWork()
```

AST · строки 126–133

```
128 Если (ensure(SyncPoint.IsValid()))
130   Возвращает SyncPoint->AbandonWork(*this)
132 Возвращает false
```

<a id="sym-1356094"></a>

## FActiveSyncWorkHandle::Reset

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 135 · function

```
bool FActiveSyncWorkHandle::Reset()
```

AST · строки 135–142

```
137 Если (SyncPoint.IsValid())
139   Вызывает SyncPoint->ResetWorkHandle(*this)
141 Возвращает false
```

<a id="sym-1356095"></a>

## FActiveSyncWorkHandle::ReserveFutureWork

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 144 · function

```
bool FActiveSyncWorkHandle::ReserveFutureWork(ESyncWorkRepetition Repeat)
```

AST · строки 144–151

```
146 Если (ensure(SyncPoint.IsValid()))
148   Возвращает SyncPoint->ReserveFutureWork(*this, Repeat)
150 Возвращает false
```

<a id="sym-1356096"></a>

## FActiveSyncWorkHandle::RequestWork

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 153 · function

```
bool FActiveSyncWorkHandle::RequestWork(FTickFunction * WorkFunction,ESyncWorkRepetition Repeat)
```

AST · строки 153–160

```
155 Если (ensure(SyncPoint.IsValid()))
157   Возвращает SyncPoint->RequestWork(*this, WorkFunction, Repeat)
159 Возвращает false
```

<a id="sym-1356097"></a>

## FActiveSyncWorkHandle::QueueWorkFunction

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 163 · function

```
bool FActiveSyncWorkHandle::QueueWorkFunction(FWorkFunction && WorkFunction)
```

AST · строки 163–170

```
165 Если (ensure(SyncPoint.IsValid()))
167   Возвращает SyncPoint->QueueWorkFunction(*this, MoveTemp(WorkFunction))
169 Возвращает false
```

<a id="sym-1356098"></a>

## FActiveSyncWorkHandle::SendQueuedWork

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 172 · function

```
bool FActiveSyncWorkHandle::SendQueuedWork(FGraphEventRef * TaskToExtend)
```

AST · строки 172–179

```
174 Если (ensure(SyncPoint.IsValid()))
176   Возвращает SyncPoint->SendQueuedWork(*this, TaskToExtend)
178 Возвращает false
```

<a id="sym-1356099"></a>

## FWorkQueueTickFunction::FWorkQueueTickFunction

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 181 · function

```
FWorkQueueTickFunction::FWorkQueueTickFunction()
```

AST · строки 181–194

```
183 Записывает в bCanEverTick значение true
184 Записывает в bDispatchManually значение true
185 Записывает в bStartWithTickEnabled значение true
187 Записывает в bSetAsOpen значение true
188 Записывает в bClearAfterExecute значение true
189 Записывает в bOpenAfterExecute значение true
190 Записывает в WorkExecutionIndex значение INDEX_NONE
192 Объявляет — static FName QueueWorkTickFunction("QueueWorkTickFunction");
193 Записывает в DebugName значение QueueWorkTickFunction
```

<a id="sym-1356100"></a>

## FWorkQueueTickFunction::~FWorkQueueTickFunction

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 196 · function

```
FWorkQueueTickFunction::~FWorkQueueTickFunction()
```

AST · строки 196–199

```
198 Вызывает check(!IsWorkExecuting())
```

<a id="sym-1356101"></a>

## FWorkQueueTickFunction::SetQueueOpen

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 201 · function

```
void FWorkQueueTickFunction::SetQueueOpen(bool bShouldBeOpen)
```

Выполняет присваивание bSetAsOpen из bShouldBeOpen. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 201–204

```
203 Записывает в bSetAsOpen значение bShouldBeOpen
```

<a id="sym-1356102"></a>

## FWorkQueueTickFunction::AddWork

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 206 · function

```
bool FWorkQueueTickFunction::AddWork(FWorkFunction && Work)
```

AST · строки 206–216

```
208 Вызывает check(!IsWorkExecuting())
210 Если (IsQueueOpen())
212   Вызывает QueuedWork.Add(MoveTemp(Work))
213   Возвращает true
215 Возвращает false
```

<a id="sym-1356103"></a>

## FWorkQueueTickFunction::ClearWork

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 218 · function

```
void FWorkQueueTickFunction::ClearWork()
```

AST · строки 218–222

```
220 Вызывает check(!IsWorkExecuting())
221 Вызывает QueuedWork.Reset()
```

<a id="sym-1356104"></a>

## FWorkQueueTickFunction::ExecuteWork

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 224 · function

```
void FWorkQueueTickFunction::ExecuteWork()
```

AST · строки 224–245

```
226 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WorkQueueTickFunction_ExecuteWork)
227 Вызывает check(!IsWorkExecuting())
229 Цикл — for (WorkExecutionIndex = 0; WorkExecutionIndex < QueuedWork.Num(); WorkExecutionIndex++)
231   Объявляет — QueuedWork[WorkExecutionIndex]();
234 Записывает в WorkExecutionIndex значение INDEX_NONE
236 Если (bClearAfterExecute)
238   Вызывает ClearWork()
241 Если (bOpenAfterExecute)
243   Вызывает SetQueueOpen(true)
```

<a id="sym-1356105"></a>

## FWorkQueueTickFunction::SetDebugName

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 247 · function

```
void FWorkQueueTickFunction::SetDebugName(FName InDebugName,const FString & InDetailString)
```

AST · строки 247–251

```
249 Записывает в DebugName значение InDebugName
250 Записывает в DebugDetailString значение InDetailString
```

<a id="sym-1356106"></a>

## FWorkQueueTickFunction::ExecuteTick

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 253 · function

```
void FWorkQueueTickFunction::ExecuteTick(float DeltaTime,ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

Передаёт управление ExecuteWork без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает ExecuteWork()
```

<a id="sym-1356107"></a>

## FWorkQueueTickFunction::DiagnosticMessage

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 258 · function

```
FString FWorkQueueTickFunction::DiagnosticMessage()
```

AST · строки 258–261

```
260 Возвращает FString::Printf(TEXT("%s:%s"), *DebugName.ToString(), *DebugDetailString)
```

<a id="sym-1356108"></a>

## FWorkQueueTickFunction::DiagnosticContext

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 263 · function

```
FName FWorkQueueTickFunction::DiagnosticContext(bool bDetailed)
```

AST · строки 263–271

```
265 Если (bDetailed && !DebugDetailString.IsEmpty())
267   Возвращает FName(*DiagnosticMessage())
270 Возвращает DebugName
```

<a id="sym-1356109"></a>

## FWorkQueueTickFunction::SetClearAfterExecute

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 273 · function

```
void FWorkQueueTickFunction::SetClearAfterExecute(bool bShouldClear)
```

AST · строки 273–277

```
275 Вызывает check(!IsWorkExecuting())
276 Записывает в bClearAfterExecute значение bShouldClear
```

<a id="sym-1356110"></a>

## FWorkQueueTickFunction::SetOpenAfterExecute

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 279 · function

```
void FWorkQueueTickFunction::SetOpenAfterExecute(bool bShouldClear)
```

AST · строки 279–283

```
281 Вызывает check(!IsWorkExecuting())
282 Записывает в bClearAfterExecute значение bShouldClear
```

<a id="sym-1356111"></a>

## FManualTickFunctionTask::FManualTickFunctionTask

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 295 · function

```
FManualTickFunctionTask::FManualTickFunctionTask(FTickFunction * InTarget,ENamedThreads::Type InDesiredThread,float InDeltaSeconds,TEnumAsByte<ELevelTick> InTickType)
```

AST · строки 295–301

```
296 Инициализирует — : Target(InTarget) , DesiredThread(InDesiredThread) , DeltaSeconds(InDeltaSeconds) , TickType(InTickType)
300 Пустое тело функции.
```

<a id="sym-1356112"></a>

## FManualTickFunctionTask::GetStatId

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 302 · function

```
TStatId FManualTickFunctionTask::GetStatId()
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FManualTickFunctionTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 302–305

```
304 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FManualTickFunctionTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-1356113"></a>

## FManualTickFunctionTask::GetDesiredThread

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 306 · function

```
ENamedThreads::Type FManualTickFunctionTask::GetDesiredThread()
```

AST · строки 306–309

```
308 Возвращает DesiredThread
```

<a id="sym-1356114"></a>

## FManualTickFunctionTask::GetSubsequentsMode

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 310 · function

```
ESubsequentsMode::Type FManualTickFunctionTask::GetSubsequentsMode()
```

AST · строки 310–313

```
312 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1356115"></a>

## FManualTickFunctionTask::DoTask

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 315 · function

```
void FManualTickFunctionTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 315–321

```
317 Если (Target && Target->IsTickFunctionEnabled())
319   Вызывает Target->ExecuteTick(DeltaSeconds, TickType, CurrentThread, MyCompletionGraphEvent)
```

<a id="sym-1356116"></a>

## FActiveSyncPoint::FActiveSyncPoint

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 324 · function

```
FActiveSyncPoint::FActiveSyncPoint()
```

AST · строки 324–330

```
326 Записывает в bCanEverTick значение true
327 Записывает в bDispatchManually значение true
328 Записывает в bStartWithTickEnabled значение true
329 Записывает в FrameStatus значение ESyncPointStatus::Unknown
```

<a id="sym-1356117"></a>

## FActiveSyncPoint::ResetWorkForFrame

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 332 · function

```
void FActiveSyncPoint::ResetWorkForFrame()
```

AST · строки 332–363

```
335 Вызывает check(IsInGameThread())
337 Цикл — for (int32 i = 0; i < ActiveWork.Num(); i++)
339   Объявляет — FActiveSyncWork& CurrentWork = ActiveWork[i];
341   Вызывает check(!CurrentWork.bCurrentlyExecuting)
343   Записывает в CurrentWork.bAlreadyExecuted значение false
344   Записывает в CurrentWork.bLateWorkRequested значение false
346   Если (CurrentWork.bRequestEveryFrame)
348     Записывает в CurrentWork.bWorkReserved значение false
349     Записывает в CurrentWork.bWorkRequested значение true
351   Иначе
351     Если (CurrentWork.bReserveEveryFrame)
353       Записывает в CurrentWork.bWorkReserved значение true
356   Если (!CurrentWork.bWorkRequested && !CurrentWork.bIsWorkQueueFunction && CurrentWork.TickFunction)
359     Вызывает CurrentWork.SetTickFunction(nullptr, false)
```

<a id="sym-1356118"></a>

## FActiveSyncPoint::HandleFirstTickGroup

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 365 · function

```
bool FActiveSyncPoint::HandleFirstTickGroup()
```

AST · строки 365–387

```
368 Вызывает check(IsInGameThread())
370 Вызывает ensure(FrameStatus == ESyncPointStatus::TaskNotCreated)
371 Выбор ветви — switch (SyncPointDescription.ActivationRules)
373   Ветка ESyncPointActivationRules::AlwaysActivate
375     Записывает в FrameStatus значение ESyncPointStatus::Dispatched
376     Выходит из ближайшего цикла или switch — break;
377   Ветка ESyncPointActivationRules::WaitForTrigger
378     Записывает в FrameStatus значение ESyncPointStatus::DispatchWaitingForTrigger
379     Выходит из ближайшего цикла или switch — break;
380   Ветка ESyncPointActivationRules::WaitForAllWork
381   Ветка ESyncPointActivationRules::ActivateForAnyWork
382     Записывает в FrameStatus значение ESyncPointStatus::DispatchWaitingForWork
384     Возвращает IsReadyToProcessWork()
386 Возвращает false
```

<a id="sym-1356119"></a>

## FActiveSyncPoint::IsReadyToProcessWork

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 389 · function

```
bool FActiveSyncPoint::IsReadyToProcessWork() const
```

AST · строки 389–431

```
391 Если (FrameStatus < ESyncPointStatus::DispatchWaitingForWork || FrameStatus == ESyncPointStatus::ExecutionComplete)
394   Возвращает false
397 Если (SyncPointDescription.ActivationRules == ESyncPointActivationRules::ActivateForAnyWork)
400   Перебор — for (const FActiveSyncWork& CurrentWork : ActiveWork)
402     Если (CurrentWork.bWorkRequested)
404       Возвращает true
407   Возвращает false
410 Объявляет — bool bHasRequest = false;
411 Объявляет — bool bHasReservation = false;
413 Перебор — for (const FActiveSyncWork& CurrentWork : ActiveWork)
415   Если (CurrentWork.bWorkRequested)
417     Записывает в bHasRequest значение true
419   Иначе
419     Если (CurrentWork.bWorkReserved)
421       Записывает в bHasReservation значение true
425 Если (bHasRequest && !bHasReservation)
428   Возвращает true
430 Возвращает false
```

<a id="sym-1356120"></a>

## FActiveSyncPoint::IsTooLateToAddWork

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 433 · function

```
bool FActiveSyncPoint::IsTooLateToAddWork(bool bWorkReserved) const
```

AST · строки 433–441

```
435 Если (FrameStatus == ESyncPointStatus::ExecutionComplete || (FrameStatus >= ESyncPointStatus::Executing && !bWorkReserved))
438   Возвращает !IsTickGroupWork()
440 Возвращает false
```

<a id="sym-1356121"></a>

## FActiveSyncPoint::GetWorkToExecute

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 443 · function

```
bool FActiveSyncPoint::GetWorkToExecute(float DeltaTime,ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 443–518

```
446 Объявляет — UE::TScopeLock WorkScope(WorkLock);
448 Если (FrameStatus != ESyncPointStatus::Executing)
450   Вызывает check(FrameStatus >= ESyncPointStatus::Dispatched && FrameStatus != ESyncPointStatus::ExecutionComplete)
451   Вызывает check(ExecutingWork.Num() == 0)
452   Записывает в FrameStatus значение ESyncPointStatus::Executing
455 Объявляет — const int32 NumActive = ActiveWork.Num();
456 Объявляет — int32 NumReserved = 0;
457 Объявляет — int32 NumExecuting = 0;
460 Вызывает ExecutingWork.SetNumUninitialized(NumActive, EAllowShrinking::No)
462 Цикл — for (int32 ActiveIndex = 0; ActiveIndex < NumActive; ActiveIndex++)
464   Объявляет — FActiveSyncWork& CurrentWork = ActiveWork[ActiveIndex];
465   Если (CurrentWork.bCurrentlyExecuting)
467     Записывает в CurrentWork.bCurrentlyExecuting значение false
468     Записывает в CurrentWork.bAlreadyExecuted значение true
469     Записывает в CurrentWork.bWorkRequested значение false
471   Иначе
471     Если (CurrentWork.bWorkReserved)
473       Операция — NumReserved++
475     Иначе
475       Если (CurrentWork.bWorkRequested && !CurrentWork.bAlreadyExecuted)
477         Записывает в CurrentWork.bCurrentlyExecuting значение true
479         Записывает в ExecutingWork[NumExecuting].ActiveWorkIndex значение ActiveIndex
480         Записывает в ExecutingWork[NumExecuting].TickFunction значение CurrentWork.TickFunction
481         Операция — NumExecuting++
486 Вызывает ExecutingWork.SetNumUninitialized(NumExecuting, EAllowShrinking::No)
488 Если (NumExecuting > 0)
490   Возвращает true
492 Иначе
492   Если (NumReserved > 0)
494     Записывает в FrameStatus значение ESyncPointStatus::WaitingForMoreWork
496     Вызывает check(SyncPointDescription.ActivationRules == ESyncPointActivationRules::ActivateForAnyWork)
497     Вызывает check(MyCompletionGraphEvent.IsValid() && !ReactivationEvent.IsValid())
501     Записывает в ReactivationEvent значение FTaskSyncManager::Get()->CreateManualTickTask(WorldContextId, this, DeltaTime, TickType)
503     Возвращает false
505   Иначе
507     Если (IsTickGroupWork())
510       Записывает в FrameStatus значение ESyncPointStatus::WaitingForManualTask
512     Иначе
514       Записывает в FrameStatus значение ESyncPointStatus::ExecutionComplete
516     Возвращает false
```

<a id="sym-1356122"></a>

## FActiveSyncPoint::CancelRequestedWork

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 520 · function

```
void FActiveSyncPoint::CancelRequestedWork(int32 ActiveWorkIndex,FActiveSyncWork & CurrentWork)
```

AST · строки 520–543

```
522 Если (CurrentWork.bLateWorkRequested)
525   Объявляет — FTaskSyncManager* Manager = FTaskSyncManager::Get();
526   Вызывает Manager->CancelTemporaryWorkRequest(this, ActiveWorkIndex)
529 Если (CurrentWork.bWorkRequested && CurrentWork.bCurrentlyExecuting)
532   Цикл — for (int32 ExecutingIndex = 0; ExecutingIndex < ExecutingWork.Num(); ExecutingIndex++)
534     Если (ExecutingWork[ExecutingIndex].ActiveWorkIndex == ActiveWorkIndex)
536       Вызывает ExecutingWork[ExecutingIndex].Invalidate()
541 Записывает в CurrentWork.bWorkRequested значение false
542 Записывает в CurrentWork.bRequestEveryFrame значение false
```

<a id="sym-1356123"></a>

## FActiveSyncPoint::ExecuteFromGameThread

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 545 · function

```
void FActiveSyncPoint::ExecuteFromGameThread(float DeltaTime,ELevelTick TickType)
```

AST · строки 545–550

```
548 Объявляет — FGraphEventRef EmptyRef;
549 Вызывает ExecuteTick(DeltaTime, TickType, ENamedThreads::GameThread, EmptyRef)
```

<a id="sym-1356124"></a>

## FActiveSyncPoint::ExecuteTick

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 552 · function

```
void FActiveSyncPoint::ExecuteTick(float DeltaTime,ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 552–577

```
557 Если (SyncPointDescription.EventType == ESyncPointEventType::SimpleEvent)
559   Записывает в FrameStatus значение ESyncPointStatus::ExecutionComplete
560   Завершает вызов без значения
564 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ActiveSyncPoint_ExecuteTick)
565 Цикл с условием — while (GetWorkToExecute(DeltaTime, TickType, CurrentThread, MyCompletionGraphEvent))
567   Цикл — for (int32 i = 0; i < ExecutingWork.Num(); i++)
570     Объявляет — FTickFunction* TickFunction = ExecutingWork[i].TickFunction;
571     Если (TickFunction && TickFunction->IsTickFunctionEnabled())
573       Вызывает TickFunction->ExecuteNestedTick(DeltaTime, TickType, CurrentThread, MyCompletionGraphEvent)
```

<a id="sym-1356125"></a>

## FActiveSyncPoint::DiagnosticMessage

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 579 · function

```
FString FActiveSyncPoint::DiagnosticMessage()
```

AST · строки 579–582

```
581 Возвращает FString::Printf(TEXT("TaskSyncTickFunction: %s"), *SyncPointDescription.RegisteredName.ToString())
```

<a id="sym-1356126"></a>

## FActiveSyncPoint::DiagnosticContext

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 584 · function

```
FName FActiveSyncPoint::DiagnosticContext(bool bDetailed)
```

AST · строки 584–587

```
586 Возвращает SyncPointDescription.RegisteredName
```

<a id="sym-1356127"></a>

## FActiveSyncPoint::DispatchManually

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 589 · function

```
bool FActiveSyncPoint::DispatchManually()
```

AST · строки 589–601

```
591 Объявляет — UE::TScopeLock WorkScope(WorkLock);
593 Если (CanDispatchManually())
595   Вызывает ensure(FrameStatus == ESyncPointStatus::DispatchWaitingForTrigger || FrameStatus == ESyncPointStatus::DispatchWaitingForWork)
597   Записывает в FrameStatus значение ESyncPointStatus::Dispatched
598   Возвращает FTickFunction::DispatchManually()
600 Возвращает false
```

<a id="sym-1356128"></a>

## FActiveSyncPoint::RegisterWorkHandle

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 603 · function

```
FActiveSyncWorkHandle FActiveSyncPoint::RegisterWorkHandle()
```

AST · строки 603–621

```
605 Объявляет — UE::TScopeLock WorkScope(WorkLock);
607 Объявляет — uint32 WorkIndex = AllocateActiveWork();
608 Объявляет — FActiveSyncWork& CurrentWork = ActiveWork[WorkIndex];
609 Вызывает check(!CurrentWork.bHasActiveHandle)
611 Записывает в CurrentWork.bHasActiveHandle значение true
613 Объявляет — FActiveSyncWorkHandle ReturnHandle;
614 Записывает в ReturnHandle.SyncPoint значение AsShared()
615 Записывает в ReturnHandle.WorkIndex значение WorkIndex
616 Записывает в ReturnHandle.bWorkReserved значение false
617 Записывает в ReturnHandle.bWorkRequested значение false
618 Записывает в ReturnHandle.bHasWorkQueue значение false
620 Возвращает MoveTemp(ReturnHandle)
```

<a id="sym-1356129"></a>

## FActiveSyncPoint::ReserveFutureWork

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 623 · function

```
bool FActiveSyncPoint::ReserveFutureWork(FActiveSyncWorkHandle & Handle,ESyncWorkRepetition Repeat)
```

AST · строки 623–663

```
625 Объявляет — UE::TScopeLock WorkScope(WorkLock);
626 Объявляет — int32 WorkIndex = Handle.GetIndex();
628 Если (ensure(Handle.IsValid() && ActiveWork.IsValidIndex(WorkIndex)))
630   Объявляет — FActiveSyncWork& CurrentWork = ActiveWork[WorkIndex];
632   Если (ensure(CurrentWork.bHasActiveHandle))
634     Если (CurrentWork.bIsWorkQueueFunction)
636       Возвращает false
639     Записывает в CurrentWork.bReserveEveryFrame значение (Repeat == ESyncWorkRepetition::EveryFrame)
641     Если (Repeat == ESyncWorkRepetition::Never)
643       Записывает в Handle.bWorkReserved значение false
645       Записывает в CurrentWork.bWorkReserved значение false
647     Иначе
649       Записывает в Handle.bWorkReserved значение true
651       Записывает в CurrentWork.bWorkReserved значение true
654     Если (IsReadyToProcessWork())
656       Вызывает DispatchWorkTask()
659     Возвращает true
662 Возвращает false
```

<a id="sym-1356130"></a>

## FActiveSyncPoint::RequestWork

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 665 · function

```
bool FActiveSyncPoint::RequestWork(FActiveSyncWorkHandle & Handle,FTickFunction * WorkFunction,ESyncWorkRepetition Repeat)
```

AST · строки 665–719

```
667 Объявляет — UE::TScopeLock WorkScope(WorkLock);
668 Объявляет — int32 WorkIndex = Handle.GetIndex();
670 Если (ensure(Handle.IsValid() && ActiveWork.IsValidIndex(WorkIndex)))
672   Объявляет — FActiveSyncWork& CurrentWork = ActiveWork[WorkIndex];
674   Если (ensure(CurrentWork.bHasActiveHandle))
676     Если (CurrentWork.bIsWorkQueueFunction)
678       Возвращает false
681     Если (Repeat == ESyncWorkRepetition::Never)
683       Записывает в Handle.bWorkRequested значение false
685       Вызывает CancelRequestedWork(WorkIndex, CurrentWork)
687     Иначе
689       Записывает в Handle.bWorkRequested значение true
692       Если (IsTooLateToAddWork(CurrentWork.bWorkReserved))
694         Объявляет — FTaskSyncManager* Manager = FTaskSyncManager::Get();
697         Записывает в CurrentWork.bLateWorkRequested значение Manager->HandleLateWorkRequest(this, WorkIndex, WorkFunction)
700       Записывает в CurrentWork.bWorkReserved значение false
701       Записывает в CurrentWork.bWorkRequested значение !CurrentWork.bLateWorkRequested
703       Записывает в CurrentWork.bRequestEveryFrame значение (Repeat == ESyncWorkRepetition::EveryFrame)
704       Если (CurrentWork.bRequestEveryFrame || CurrentWork.bWorkRequested)
707         Вызывает CurrentWork.SetTickFunction(WorkFunction, false)
711     Если (IsReadyToProcessWork())
713       Вызывает DispatchWorkTask()
715     Возвращает true
718 Возвращает false
```

<a id="sym-1356131"></a>

## FActiveSyncPoint::QueueWorkFunction

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 721 · function

```
bool FActiveSyncPoint::QueueWorkFunction(FActiveSyncWorkHandle & Handle,FWorkFunction && WorkFunction)
```

AST · строки 721–757

```
723 Объявляет — UE::TScopeLock WorkScope(WorkLock);
724 Объявляет — int32 WorkIndex = Handle.GetIndex();
726 Если (ensure(Handle.IsValid() && ActiveWork.IsValidIndex(WorkIndex)))
728   Объявляет — FActiveSyncWork& CurrentWork = ActiveWork[WorkIndex];
730   Если (ensure(CurrentWork.bHasActiveHandle))
732     Если (CurrentWork.bWorkRequested || CurrentWork.bRequestEveryFrame || CurrentWork.bReserveEveryFrame)
735       Возвращает false
739     Если (!CurrentWork.bIsWorkQueueFunction)
741       Вызывает CurrentWork.SetTickFunction(new FWorkQueueTickFunction(), true)
742       Записывает в CurrentWork.bIsWorkQueueFunction значение true
745     Записывает в Handle.bWorkReserved значение true
746     Записывает в Handle.bHasWorkQueue значение true
748     Записывает в CurrentWork.bWorkReserved значение true
749     Вызывает check(CurrentWork.TickFunction && CurrentWork.bIsWorkQueueFunction)
751     Объявляет — FWorkQueueTickFunction* QueueFunction = (FWorkQueueTickFunction*)CurrentWork.TickFunction;
753     Возвращает QueueFunction->AddWork(MoveTemp(WorkFunction))
756 Возвращает false
```

<a id="sym-1356132"></a>

## FActiveSyncPoint::SendQueuedWork

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 759 · function

```
bool FActiveSyncPoint::SendQueuedWork(FActiveSyncWorkHandle & Handle,FGraphEventRef * TaskToExtend)
```

AST · строки 759–814

```
761 Объявляет — UE::TScopeLock WorkScope(WorkLock);
762 Объявляет — int32 WorkIndex = Handle.GetIndex();
764 Если (ensure(Handle.IsValid() && ActiveWork.IsValidIndex(WorkIndex)))
766   Объявляет — FActiveSyncWork& CurrentWork = ActiveWork[WorkIndex];
768   Если (ensure(CurrentWork.bHasActiveHandle))
770     Если (!CurrentWork.bIsWorkQueueFunction || CurrentWork.bWorkRequested)
773       Возвращает false
776     Вызывает check(CurrentWork.TickFunction && CurrentWork.bIsWorkQueueFunction)
777     Объявляет — FWorkQueueTickFunction* QueueFunction = (FWorkQueueTickFunction*)CurrentWork.TickFunction;
779     Если (QueueFunction->HasQueuedWork())
782       Записывает в Handle.bWorkRequested значение true
785       Если (IsTooLateToAddWork(CurrentWork.bWorkReserved))
787         Объявляет — FTaskSyncManager* Manager = FTaskSyncManager::Get();
790         Записывает в CurrentWork.bLateWorkRequested значение Manager->HandleLateWorkRequest(this, WorkIndex, QueueFunction)
793       Записывает в CurrentWork.bWorkReserved значение false
794       Записывает в CurrentWork.bWorkRequested значение !CurrentWork.bLateWorkRequested
796       Если (IsReadyToProcessWork())
798         Вызывает DispatchWorkTask(TaskToExtend)
801     Иначе
803       Записывает в CurrentWork.bWorkReserved значение false
804       Записывает в CurrentWork.bWorkRequested значение false
806       Записывает в Handle.bWorkRequested значение false
807       Записывает в Handle.bWorkReserved значение false
810     Возвращает true
813 Возвращает false
```

<a id="sym-1356133"></a>

## FActiveSyncPoint::AbandonWork

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 816 · function

```
bool FActiveSyncPoint::AbandonWork(FActiveSyncWorkHandle & Handle)
```

AST · строки 816–846

```
818 Объявляет — UE::TScopeLock WorkScope(WorkLock);
819 Объявляет — int32 WorkIndex = Handle.GetIndex();
821 Если (ensure(Handle.IsValid() && ActiveWork.IsValidIndex(WorkIndex)))
823   Объявляет — FActiveSyncWork& CurrentWork = ActiveWork[WorkIndex];
825   Если (ensure(CurrentWork.bHasActiveHandle))
827     Если (CurrentWork.bWorkReserved || CurrentWork.bWorkRequested || CurrentWork.bReserveEveryFrame || CurrentWork.bRequestEveryFrame)
829       Вызывает CancelRequestedWork(WorkIndex, CurrentWork)
831       Записывает в CurrentWork.bWorkReserved значение false
832       Записывает в CurrentWork.bReserveEveryFrame значение false
834       Записывает в Handle.bWorkReserved значение false
835       Записывает в Handle.bWorkRequested значение false
837       Если (IsReadyToProcessWork())
839         Вызывает DispatchWorkTask()
842     Возвращает true
845 Возвращает false
```

<a id="sym-1356134"></a>

## FActiveSyncPoint::ResetWorkHandle

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 848 · function

```
bool FActiveSyncPoint::ResetWorkHandle(FActiveSyncWorkHandle & Handle)
```

AST · строки 848–879

```
850 Объявляет — UE::TScopeLock WorkScope(WorkLock);
851 Объявляет — int32 WorkIndex = Handle.GetIndex();
853 Если (ensure(Handle.IsValid() && ActiveWork.IsValidIndex(WorkIndex)))
855   Объявляет — FActiveSyncWork& CurrentWork = ActiveWork[WorkIndex];
857   Если (ensure(CurrentWork.bHasActiveHandle))
859     Объявляет — bool bShouldCheckWork = CurrentWork.bWorkReserved || CurrentWork.bWorkRequested;
861     Вызывает CancelRequestedWork(WorkIndex, CurrentWork)
863     Записывает в CurrentWork.bWorkReserved значение false
864     Записывает в CurrentWork.bReserveEveryFrame значение false
865     Записывает в CurrentWork.bHasActiveHandle значение false
869     Вызывает Handle.ResetInternal()
871     Если (bShouldCheckWork && IsReadyToProcessWork())
873       Вызывает DispatchWorkTask()
875     Возвращает true
878 Возвращает false
```

<a id="sym-1356135"></a>

## FActiveSyncPoint::AllocateActiveWork

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 881 · function

```
uint32 FActiveSyncPoint::AllocateActiveWork()
```

AST · строки 881–896

```
884 Цикл — for (int32 i = 0; i < ActiveWork.Num(); i++)
886   Если (!ActiveWork[i].IsInitialized())
888     Возвращает i
893 Вызывает check(ActiveWork.Num() < FActiveSyncWorkHandle::MaxWorkIndex - 1)
895 Возвращает ActiveWork.AddDefaulted()
```

<a id="sym-1356136"></a>

## FActiveSyncPoint::DispatchWorkTask

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 898 · function

```
void FActiveSyncPoint::DispatchWorkTask(FGraphEventRef * TaskToExtend)
```

AST · строки 898–943

```
900 Объявляет — FGraphEventRef ThisTask;
901 Если (FrameStatus < ESyncPointStatus::Dispatched)
903   Вызывает ensure(DispatchManually())
905 Иначе
905   Если (FrameStatus == ESyncPointStatus::WaitingForMoreWork)
907     Вызывает check(ReactivationEvent.IsValid())
909     Записывает в ThisTask значение MoveTemp(ReactivationEvent)
910     Вызывает ReactivationEvent.SafeRelease()
912     Записывает в FrameStatus значение ESyncPointStatus::Dispatched
913     Вызывает ThisTask->Unlock()
915   Иначе
915     Если (FrameStatus == ESyncPointStatus::WaitingForManualTask)
918       Вызывает check(!ReactivationEvent.IsValid())
920       Записывает в ThisTask значение FTaskSyncManager::Get()->CreateManualTickTask(WorldContextId, this)
922       Записывает в FrameStatus значение ESyncPointStatus::Dispatched
923       Вызывает ThisTask->Unlock()
925     Иначе
928       Вызывает check(FrameStatus == ESyncPointStatus::Dispatched || FrameStatus == ESyncPointStatus::Executing)
931 Если (TaskToExtend)
933   Если (!ThisTask && IsCompletionHandleValid())
935     Записывает в ThisTask значение GetCompletionHandle()
938   Если (ThisTask)
940     Вызывает (*TaskToExtend)->DontCompleteUntil(MoveTemp(ThisTask))
```

<a id="sym-1356137"></a>

## FTaskSyncManager::Get

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 945 · function

```
FTaskSyncManager * FTaskSyncManager::Get()
```

AST · строки 945–965

```
947 Объявляет — static TUniquePtr<FTaskSyncManager> SingletonInstance;
949 Если (SingletonInstance.IsValid())
952   Возвращает SingletonInstance.Get()
955 Если (!bCreateTaskSyncManager)
958   Возвращает nullptr
962 Вызывает check(IsInGameThread())
963 Записывает в SingletonInstance значение MakeUnique<FTaskSyncManager>()
964 Возвращает SingletonInstance.Get()
```

<a id="sym-1356138"></a>

## FTaskSyncManager::FTaskSyncManager

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 967 · function

```
FTaskSyncManager::FTaskSyncManager()
```

AST · строки 967–979

```
969 Вызывает ReloadRegisteredData()
971 Если (GEngine)
973   Вызывает GEngine->OnWorldContextDestroyed().AddRaw(this, &FTaskSyncManager::OnWorldContextRemove)
975 Вызывает FWorldDelegates::OnPostWorldInitialization.AddRaw(this, &FTaskSyncManager::OnPostWorldInitialization)
976 Ветка препроцессора — #if WITH_EDITOR
977   Вызывает FEditorDelegates::EndPIE.AddRaw(this, &FTaskSyncManager::EndPIE)
```

<a id="sym-1356139"></a>

## FTaskSyncManager::~FTaskSyncManager

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 981 · function

```
FTaskSyncManager::~FTaskSyncManager()
```

AST · строки 981–991

```
983 Если (GEngine)
985   Вызывает GEngine->OnWorldContextDestroyed().RemoveAll(this)
987 Вызывает FWorldDelegates::OnPostWorldInitialization.RemoveAll(this)
988 Ветка препроцессора — #if WITH_EDITOR
989   Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
```

<a id="sym-1356140"></a>

## FTaskSyncManager::RegisterSyncPointInternal

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 993 · function

```
void FTaskSyncManager::RegisterSyncPointInternal(const FSyncPointDescription & InDescription)
```

AST · строки 993–1003

```
995 Объявляет — FSyncPointId::FInternalId NewId = ++HighestSyncId;
996 Объявляет — FRegisteredSyncPointData& Data = RegisteredDataMap.FindOrAdd(NewId);
997 Записывает в Data.RegisteredId значение NewId
998 Записывает в Data.RegisteredPoint значение InDescription
1000 Вызывает RegisteredNameMap.Add(InDescription.RegisteredName, NewId)
```

<a id="sym-1356141"></a>

## FTaskSyncManager::ReloadRegisteredData

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1005 · function

```
void FTaskSyncManager::ReloadRegisteredData()
```

AST · строки 1005–1051

```
1007 Вызывает check(IsInGameThread() && !IsTicking())
1009 Объявляет — UE::TScopeLock Lock(ManagerLock);
1010 Объявляет — const UTaskSyncManagerSettings* Settings = GetDefault<UTaskSyncManagerSettings>();
1012 Объявляет — TArray<FSyncPointDescription> OtherSourceDescriptions;
1014 Перебор — for (TPair<FSyncPointId::FInternalId, FRegisteredSyncPointData>& DataPair : RegisteredDataMap)
1016   Объявляет — FSyncPointDescription& Description = DataPair.Value.RegisteredPoint;
1017   Если (!Description.WasLoadedFromSettings())
1019     Вызывает OtherSourceDescriptions.Add(Description)
1023 Вызывает RegisteredDataMap.Reset()
1024 Вызывает RegisteredNameMap.Reset()
1027 Перебор — for (FBatchData& BatchData : BatchList)
1029   Вызывает BatchData.SyncPointData.Reset()
1033 Записывает в HighestSyncId значение FSyncPointId::InvalidSyncPoint
1035 Перебор — for (const FSyncPointDescription& SyncPoint : Settings->RegisteredSyncPoints)
1037   Если (SyncPoint.EventType == ESyncPointEventType::Invalid || SyncPoint.ActivationRules == ESyncPointActivationRules::Invalid || !SyncPoint.IsValid())
1040     Вызывает UE_CLOGF(!GIsEditor, LogTaskSync, Error, "Cannot register invalid sync point %ls from project settings!", *SyncPoint.RegisteredName.ToString())
1042     Переходит к следующей итерации — continue;
1044   Вызывает RegisterSyncPointInternal(SyncPoint)
1047 Перебор — for (const FSyncPointDescription& SyncPoint : OtherSourceDescriptions)
1049   Вызывает RegisterSyncPointInternal(SyncPoint)
```

<a id="sym-1356142"></a>

## FTaskSyncManager::GetSyncPointDescription

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1053 · function

```
bool FTaskSyncManager::GetSyncPointDescription(FName RegisteredName,FSyncPointDescription & OutDescription) const
```

AST · строки 1053–1067

```
1055 Объявляет — UE::TScopeLock Lock(ManagerLock);
1057 Если (const FSyncPointId::FInternalId* FoundId = RegisteredNameMap.Find(RegisteredName))
1059   Если (const FRegisteredSyncPointData* FoundData = RegisteredDataMap.Find(*FoundId))
1061     Записывает в OutDescription значение FoundData->RegisteredPoint
1062     Возвращает true
1066 Возвращает false
```

<a id="sym-1356143"></a>

## FTaskSyncManager::RegisterNewSyncPoint

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1069 · function

```
bool FTaskSyncManager::RegisterNewSyncPoint(const FSyncPointDescription & NewDescription)
```

AST · строки 1069–1095

```
1071 Вызывает check(IsInGameThread())
1073 Если (ensure(NewDescription.IsValid() && !NewDescription.WasLoadedFromSettings()))
1075   Объявляет — UE::TScopeLock Lock(ManagerLock);
1077   Объявляет — const FSyncPointId::FInternalId* FoundId = RegisteredNameMap.Find(NewDescription.RegisteredName);
1079   Если (!FoundId)
1081     Вызывает RegisterSyncPointInternal(NewDescription)
1082     Возвращает true
1084   Иначе
1086     Вызывает UE_LOGF(LogTaskSync, Error, "Cannot register sync point %ls from source %ls as it already exists!", *NewDescription.RegisteredName.ToString(), *NewDescription.SourceName.ToString())
1089 Иначе
1091   Вызывает UE_LOGF(LogTaskSync, Error, "Cannot register invalid sync point description %ls from source %ls!", *NewDescription.RegisteredName.ToString(), *NewDescription.SourceName.ToString())
1094 Возвращает false
```

<a id="sym-1356144"></a>

## FTaskSyncManager::UnregisterSyncPoint

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1097 · function

```
bool FTaskSyncManager::UnregisterSyncPoint(FName RegisteredName,FName SourceName)
```

AST · строки 1097–1145

```
1099 Вызывает check(IsInGameThread())
1101 Если (ensure(!RegisteredName.IsNone() && !SourceName.IsNone()))
1103   Объявляет — const FSyncPointId::FInternalId* FoundId = RegisteredNameMap.Find(RegisteredName);
1105   Если (!FoundId)
1107     Вызывает UE_LOGF(LogTaskSync, Error, "Cannot unregister sync point %ls from source %ls as it does not exist!", *RegisteredName.ToString(), *SourceName.ToString())
1108     Возвращает false
1110   Иначе
1112     Если (const FRegisteredSyncPointData* FoundData = RegisteredDataMap.Find(*FoundId))
1114       Если (FoundData->RegisteredPoint.SourceName == SourceName)
1116         Перебор — for (FBatchData& BatchData : BatchList)
1118           Вызывает DestroySyncPointIfValid(BatchData, *FoundId)
1121         Вызывает RegisteredDataMap.Remove(*FoundId)
1122         Вызывает RegisteredNameMap.Remove(RegisteredName)
1124       Иначе
1126         Вызывает UE_LOGF(LogTaskSync, Error, "Cannot unregister sync point %ls from source %ls as it was added by source %ls!", *RegisteredName.ToString(), *SourceName.ToString(), *FoundData->RegisteredPoint.SourceName.ToString())
1128         Возвращает false
1131       Возвращает true
1133     Иначе
1135       Вызывает UE_LOGF(LogTaskSync, Error, "Cannot unregister sync point %ls from source %ls as it does not exist!", *RegisteredName.ToString(), *SourceName.ToString())
1139 Иначе
1141   Вызывает UE_LOGF(LogTaskSync, Error, "Cannot unregister invalid sync point %ls from source %ls!", *RegisteredName.ToString(), *SourceName.ToString())
1144 Возвращает false
```

<a id="sym-1356145"></a>

## FTaskSyncManager::StartFrame

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1147 · function

```
void FTaskSyncManager::StartFrame(const UWorld * InWorld,float InDeltaSeconds,ELevelTick InTickType)
```

AST · строки 1147–1177

```
1149 Вызывает check(InWorld)
1150 Вызывает check(IsInGameThread() && !IsTicking() && CurrentTickGroup == ETickingGroup::TG_MAX)
1152 Объявляет — UE::TScopeLock Lock(ManagerLock);
1153 Записывает в CurrentTickWorld значение InWorld
1154 Записывает в CurrentDeltaTime значение InDeltaSeconds
1155 Записывает в CurrentTickType значение InTickType
1156 Объявляет — ULevel* PersistentLevel = InWorld->PersistentLevel.Get();
1157 Объявляет — FWorldContextId WorldContext(InWorld);
1160 Объявляет — bool bFoundBatch = false;
1161 Перебор — for (FBatchData& BatchData : BatchList)
1163   Если (BatchData.WorldContext == WorldContext)
1165     Записывает в bFoundBatch значение true
1166     Вызывает InitializeBatchForFrame(BatchData, PersistentLevel)
1171 Если (!bFoundBatch)
1173   Объявляет — FBatchContextId BatchContext = CreateNewBatch(WorldContext);
1174   Вызывает check(BatchList.IsValidIndex(BatchContext.BatchId))
1175   Вызывает InitializeBatchForFrame(BatchList[BatchContext.BatchId], PersistentLevel)
```

<a id="sym-1356146"></a>

## FTaskSyncManager::InitializeBatchForFrame

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1179 · function

```
void FTaskSyncManager::InitializeBatchForFrame(FBatchData & BatchData,ULevel * PersistentLevel)
```

AST · строки 1179–1232

```
1181 Перебор — for (TPair<FSyncPointId::FInternalId, FRegisteredSyncPointData>& DataPair : RegisteredDataMap)
1183   Объявляет — FActiveSyncPoint* SyncPoint = GetOrCreateSyncPoint(BatchData, DataPair.Value);
1184   Если (SyncPoint)
1186     Если (!SyncPoint->IsTickFunctionRegistered())
1188       Объявляет — FSyncPointDescription& Description = DataPair.Value.RegisteredPoint;
1192       Перебор — for (FName Prerequisite : Description.PrerequisiteSyncGroups)
1194         Объявляет — FSyncPointId::FInternalId* FoundId = RegisteredNameMap.Find(Prerequisite);
1197         Если (FoundId)
1199           Объявляет — FRegisteredSyncPointData* FoundData = RegisteredDataMap.Find(*FoundId);
1200           Если (ensure(FoundData))
1202             Объявляет — FActiveSyncPoint* PrerequisiteSyncPoint = GetOrCreateSyncPoint(BatchData, *FoundData);
1204             Если (PrerequisiteSyncPoint)
1206               Вызывает SyncPoint->AddPrerequisite(PersistentLevel, *PrerequisiteSyncPoint)
1214       Вызывает ensure(SyncPoint->FrameStatus == ESyncPointStatus::TaskNotRegistered || SyncPoint->FrameStatus == ESyncPointStatus::ExecutionComplete)
1215       Вызывает SyncPoint->RegisterTickFunction(PersistentLevel)
1217     Записывает в SyncPoint->FrameStatus значение ESyncPointStatus::TaskNotCreated
1218     Вызывает SyncPoint->ResetWorkForFrame()
1222 Цикл — for (int32 Group = 0; Group < BatchData.TickGroupWork.Num(); Group++)
1225   Объявляет — FActiveSyncPoint* TickGroupWork = BatchData.TickGroupWork[Group].Get();
1226   Если (TickGroupWork)
1228     Записывает в TickGroupWork->FrameStatus значение ESyncPointStatus::TaskNotCreated
1229     Вызывает TickGroupWork->ResetWorkForFrame()
```

<a id="sym-1356147"></a>

## FTaskSyncManager::GetOrCreateSyncPoint

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1234 · function

```
FActiveSyncPoint * FTaskSyncManager::GetOrCreateSyncPoint(FBatchData & BatchData,FRegisteredSyncPointData & SyncData)
```

AST · строки 1234–1298

```
1236 Объявляет — FSyncPointDescription& Description = SyncData.RegisteredPoint;
1237 Объявляет — TSharedRef<FActiveSyncPoint>* FoundData = BatchData.SyncPointData.Find(SyncData.RegisteredId);
1239 Если (!FoundData)
1243   Объявляет — TSharedRef<FActiveSyncPoint> NewTickFunction = MakeShared<FActiveSyncPoint>();
1244   Записывает в NewTickFunction->TickGroup значение Description.FirstPossibleTickGroup
1245   Записывает в NewTickFunction->EndTickGroup значение Description.LastPossibleTickGroup
1246   Записывает в NewTickFunction->FrameStatus значение ESyncPointStatus::TaskNotRegistered
1248   Записывает в NewTickFunction->SyncPointDescription значение Description
1249   Записывает в NewTickFunction->SyncPointId.BatchContext значение BatchData.BatchContext
1250   Записывает в NewTickFunction->SyncPointId.SyncId значение SyncData.RegisteredId
1251   Записывает в NewTickFunction->WorldContextId значение BatchData.WorldContext
1253   Выбор ветви — switch (Description.EventType)
1255     Ветка ESyncPointEventType::SimpleEvent
1257       Записывает в NewTickFunction->bRunOnAnyThread значение true
1258       Записывает в NewTickFunction->bHighPriority значение true
1259       Выходит из ближайшего цикла или switch — break;
1260     Ветка ESyncPointEventType::GameThreadTask
1261       Записывает в NewTickFunction->bRunOnAnyThread значение false
1262       Записывает в NewTickFunction->bHighPriority значение false
1263       Выходит из ближайшего цикла или switch — break;
1264     Ветка ESyncPointEventType::GameThreadTask_HighPriority
1265       Записывает в NewTickFunction->bRunOnAnyThread значение false
1266       Записывает в NewTickFunction->bHighPriority значение true
1267       Выходит из ближайшего цикла или switch — break;
1268     Ветка ESyncPointEventType::WorkerThreadTask
1269       Записывает в NewTickFunction->bRunOnAnyThread значение true
1270       Записывает в NewTickFunction->bHighPriority значение false
1271       Выходит из ближайшего цикла или switch — break;
1272     Ветка ESyncPointEventType::WorkerThreadTask_HighPriority
1273       Записывает в NewTickFunction->bRunOnAnyThread значение true
1274       Записывает в NewTickFunction->bHighPriority значение false
1275       Выходит из ближайшего цикла или switch — break;
1276     Ветка default
1277       Вызывает ensureMsgf(0, TEXT("Invalid event type %d on sync point %s!"), EnumToUnderlyingType(Description.EventType), *Description.RegisteredName.ToString())
1280   Выбор ветви — switch (Description.ActivationRules)
1282     Ветка ESyncPointActivationRules::AlwaysActivate
1283       Записывает в NewTickFunction->bDispatchManually значение false
1284       Выходит из ближайшего цикла или switch — break;
1285     Ветка ESyncPointActivationRules::WaitForTrigger
1286     Ветка ESyncPointActivationRules::WaitForAllWork
1287     Ветка ESyncPointActivationRules::ActivateForAnyWork
1288       Записывает в NewTickFunction->bDispatchManually значение true
1289       Выходит из ближайшего цикла или switch — break;
1290     Ветка default
1291       Вызывает ensureMsgf(0, TEXT("Invalid activation rules %d on sync point %s!"), EnumToUnderlyingType(Description.ActivationRules), *Description.RegisteredName.ToString())
1294   Записывает в FoundData значение &BatchData.SyncPointData.Add(SyncData.RegisteredId, MoveTemp(NewTickFunction))
1297 Возвращает &FoundData->Get()
```

<a id="sym-1356148"></a>

## FTaskSyncManager::DestroySyncPointIfValid

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1300 · function

```
bool FTaskSyncManager::DestroySyncPointIfValid(FBatchData & BatchData,FSyncPointId::FInternalId SyncId)
```

AST · строки 1300–1321

```
1302 Объявляет — TSharedRef<FActiveSyncPoint>* FoundData = BatchData.SyncPointData.Find(SyncId);
1304 Если (FoundData)
1307   Вызывает (*FoundData)->UnRegisterTickFunction()
1309   Если (IsTicking() && FWorldContextId(CurrentTickWorld) == BatchData.WorldContext)
1312     Вызывает BatchData.SyncPointsToDelete.Add(FoundData->ToSharedPtr())
1316   Вызывает BatchData.SyncPointData.Remove(SyncId)
1318   Возвращает true
1320 Возвращает false
```

<a id="sym-1356149"></a>

## FTaskSyncManager::GetOrCreateTickGroupWork

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1323 · function

```
FActiveSyncPoint * FTaskSyncManager::GetOrCreateTickGroupWork(FBatchData & BatchData,ETickingGroup TickGroup)
```

AST · строки 1323–1359

```
1325 Вызывает check(TickGroup >= 0 && TickGroup < ETickingGroup::TG_MAX)
1326 Если (TickGroup >= BatchData.TickGroupWork.Num())
1328   Вызывает BatchData.TickGroupWork.SetNum(TickGroup + 1)
1331 Объявляет — FActiveSyncPoint* FoundPoint = BatchData.TickGroupWork[TickGroup].Get();
1332 Если (FoundPoint)
1334   Возвращает FoundPoint
1337 Объявляет — TSharedRef<FActiveSyncPoint> NewTickFunction = MakeShared<FActiveSyncPoint>();
1338 Записывает в NewTickFunction->TickGroup значение TickGroup
1339 Записывает в NewTickFunction->EndTickGroup значение TickGroup
1340 Записывает в NewTickFunction->WorldContextId значение BatchData.WorldContext
1341 Записывает в NewTickFunction->SyncPointDescription.EventType значение ESyncPointEventType::GameThreadTask
1342 Записывает в NewTickFunction->SyncPointDescription.ActivationRules значение ESyncPointActivationRules::ActivateForAnyWork
1344 Если (IsTicking() && TickGroup == CurrentTickGroup)
1347   Записывает в NewTickFunction->FrameStatus значение ESyncPointStatus::WaitingForManualTask
1349 Иначе
1351   Записывает в NewTickFunction->FrameStatus значение ESyncPointStatus::TaskNotCreated
1355 Вызывает check(NewTickFunction->IsTickGroupWork())
1357 Записывает в BatchData.TickGroupWork[TickGroup] значение NewTickFunction
1358 Возвращает &NewTickFunction.Get()
```

<a id="sym-1356150"></a>

## FTaskSyncManager::StartTickGroup

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1361 · function

```
void FTaskSyncManager::StartTickGroup(const UWorld * InWorld,ETickingGroup Group,TArray<FTickFunction * > & TicksToManualDispatch)
```

AST · строки 1361–1395

```
1363 Вызывает check(IsInGameThread() && CurrentTickWorld == InWorld && CurrentTickGroup == ETickingGroup::TG_MAX)
1365 Объявляет — UE::TScopeLock Lock(ManagerLock);
1366 Объявляет — FWorldContextId WorldContext(InWorld);
1368 Записывает в CurrentTickGroup значение Group
1371 Перебор — for (FBatchData& BatchData : BatchList)
1373   Если (BatchData.WorldContext == WorldContext)
1375     Перебор — for (TPair<FSyncPointId::FInternalId, TSharedRef<FActiveSyncPoint>>& PointPair : BatchData.SyncPointData)
1377       Объявляет — FActiveSyncPoint& SyncPoint = PointPair.Value.Get();
1378       Если (SyncPoint.GetDescription().FirstPossibleTickGroup == Group && SyncPoint.HandleFirstTickGroup())
1380         Вызывает TicksToManualDispatch.Add(&SyncPoint)
1384     Если (BatchData.TickGroupWork.IsValidIndex(Group))
1386       Объявляет — FActiveSyncPoint* TickGroupWork = BatchData.TickGroupWork[Group].Get();
1387       Если (TickGroupWork)
1390         Записывает в TickGroupWork->FrameStatus значение ESyncPointStatus::WaitingForManualTask
```

<a id="sym-1356151"></a>

## FTaskSyncManager::EndTickGroup

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1397 · function

```
void FTaskSyncManager::EndTickGroup(const UWorld * InWorld,ETickingGroup Group)
```

AST · строки 1397–1418

```
1399 Вызывает check(IsInGameThread() && CurrentTickWorld == InWorld && CurrentTickGroup != ETickingGroup::TG_MAX)
1402 Перебор — for (FBatchData& BatchData : BatchList)
1404   Если (BatchData.TickGroupWork.IsValidIndex(Group))
1406     Объявляет — FActiveSyncPoint* TickGroupWork = BatchData.TickGroupWork[Group].Get();
1407     Если (TickGroupWork)
1410       Вызывает TickGroupWork->ExecuteFromGameThread(CurrentDeltaTime, CurrentTickType)
1411       Записывает в TickGroupWork->FrameStatus значение ESyncPointStatus::ExecutionComplete
1417 Записывает в CurrentTickGroup значение ETickingGroup::TG_MAX
```

<a id="sym-1356152"></a>

## FTaskSyncManager::EndFrame

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1420 · function

```
void FTaskSyncManager::EndFrame(const UWorld * InWorld)
```

AST · строки 1420–1437

```
1422 Вызывает check(IsInGameThread() && CurrentTickWorld == InWorld && CurrentTickGroup == ETickingGroup::TG_MAX)
1423 Записывает в CurrentTickWorld значение nullptr
1424 Записывает в CurrentTickGroup значение ETickingGroup::TG_MAX
1426 Объявляет — FWorldContextId WorldContext(InWorld);
1429 Перебор — for (FBatchData& BatchData : BatchList)
1431   Если (BatchData.WorldContext == WorldContext)
1433     Вызывает BatchData.TemporaryWorkRequests.Reset()
1434     Вызывает BatchData.SyncPointsToDelete.Reset()
```

<a id="sym-1356153"></a>

## FTaskSyncManager::InitializeForWorld

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1439 · function

```
void FTaskSyncManager::InitializeForWorld(FWorldContextId WorldContext)
```

AST · строки 1439–1461

```
1441 Вызывает check(IsInGameThread() && WorldContext.IsValid())
1444 Объявляет — bool bFoundBatch = false;
1445 Перебор — for (FBatchData& BatchData : BatchList)
1447   Если (BatchData.WorldContext == WorldContext)
1449     Записывает в bFoundBatch значение true
1450     Вызывает InitializeBatchForNewWorld(BatchData)
1455 Если (!bFoundBatch)
1457   Объявляет — FBatchContextId BatchContext = CreateNewBatch(WorldContext);
1458   Вызывает check(BatchList.IsValidIndex(BatchContext.BatchId))
1459   Вызывает InitializeBatchForNewWorld(BatchList[BatchContext.BatchId])
```

<a id="sym-1356154"></a>

## FTaskSyncManager::InitializeBatchForNewWorld

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1463 · function

```
void FTaskSyncManager::InitializeBatchForNewWorld(FBatchData & BatchData)
```

AST · строки 1463–1470

```
1466 Перебор — for (TPair<FSyncPointId::FInternalId, FRegisteredSyncPointData>& DataPair : RegisteredDataMap)
1468   Вызывает GetOrCreateSyncPoint(BatchData, DataPair.Value)
```

<a id="sym-1356155"></a>

## FTaskSyncManager::OnPostWorldInitialization

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1472 · function

```
void FTaskSyncManager::OnPostWorldInitialization(UWorld * World,const UWorld::InitializationValues IVS)
```

AST · строки 1472–1481

```
1474 Вызывает check(World != nullptr)
1476 Объявляет — FWorldContextId WorldContext(World);
1477 Если (WorldContext.IsValid())
1479   Вызывает InitializeForWorld(World)
```

<a id="sym-1356156"></a>

## FTaskSyncManager::ReleaseWorldContext

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1483 · function

```
void FTaskSyncManager::ReleaseWorldContext(FWorldContextId WorldContext)
```

AST · строки 1483–1496

```
1486 Если (ensure(IsInGameThread() && !IsTicking()))
1488   Перебор — for (FBatchData& BatchData : BatchList)
1490     Если (BatchData.WorldContext == WorldContext)
1492       Вызывает BatchData.Reset()
```

<a id="sym-1356157"></a>

## FTaskSyncManager::OnWorldContextRemove

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1498 · function

```
void FTaskSyncManager::OnWorldContextRemove(FWorldContext & InWorldContext)
```

AST · строки 1498–1504

```
1500 Если (InWorldContext.WorldType != EWorldType::None && InWorldContext.WorldType != EWorldType::Inactive && InWorldContext.World())
1502   Вызывает ReleaseWorldContext(FWorldContextId(InWorldContext.World()))
```

<a id="sym-1356158"></a>

## FTaskSyncManager::EndPIE

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1507 · function

```
void FTaskSyncManager::EndPIE(bool bStartSimulate)
```

AST · строки 1507–1517

```
1510 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
1512   Если (Context.WorldType == EWorldType::PIE)
1514     Вызывает OnWorldContextRemove(const_cast<FWorldContext&>(Context))
```

<a id="sym-1356159"></a>

## FTaskSyncManager::GetCurrentWorldContext

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1520 · function

```
FWorldContextId FTaskSyncManager::GetCurrentWorldContext() const
```

AST · строки 1520–1529

```
1523 Если (ensure(IsInGameThread()))
1526   Возвращает FWorldContextId(FWorldContextId::DefaultWorldContextId)
1528 Возвращает FWorldContextId(FWorldContextId::InvalidWorldContextId)
```

<a id="sym-1356160"></a>

## FTaskSyncManager::FindDefaultBatch

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1531 · function

```
FBatchContextId FTaskSyncManager::FindDefaultBatch(FWorldContextId WorldContext) const
```

AST · строки 1531–1548

```
1533 Объявляет — UE::TScopeLock ManagerScope(ManagerLock);
1535 Если (WorldContext.IsValid())
1537   Перебор — for (const FBatchData& BatchData : BatchList)
1539     Если (BatchData.WorldContext == WorldContext)
1542       Возвращает BatchData.BatchContext
1547 Возвращает FBatchContextId()
```

<a id="sym-1356161"></a>

## FTaskSyncManager::CreateNewBatch

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1550 · function

```
FBatchContextId FTaskSyncManager::CreateNewBatch(FWorldContextId WorldContext)
```

AST · строки 1550–1575

```
1552 Если (!ensure(IsInGameThread() && WorldContext.IsValid()))
1554   Возвращает FBatchContextId()
1557 Объявляет — UE::TScopeLock ManagerScope(ManagerLock);
1560 Цикл — for (int32 InternalId = 0; InternalId < BatchList.Num(); InternalId++)
1562   Объявляет — FBatchData& ExistingData = BatchList[InternalId];
1563   Если (!ExistingData.BatchContext.IsValid())
1565     Записывает в ExistingData.BatchContext.BatchId значение InternalId
1566     Записывает в ExistingData.WorldContext значение WorldContext
1567     Возвращает ExistingData.BatchContext
1571 Объявляет — int32 NewId = BatchList.AddDefaulted();
1572 Записывает в BatchList[NewId].BatchContext.BatchId значение NewId
1573 Записывает в BatchList[NewId].WorldContext значение WorldContext
1574 Возвращает FBatchContextId(NewId)
```

<a id="sym-1356162"></a>

## FTaskSyncManager::FindSyncPoint

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1577 · function

```
FSyncPointId FTaskSyncManager::FindSyncPoint(FBatchContextId Batch,FName RegisteredName)
```

AST · строки 1577–1589

```
1579 Объявляет — UE::TScopeLock ManagerScope(ManagerLock);
1580 Объявляет — FSyncPointId ReturnSyncPoint;
1581 Объявляет — FSyncPointId::FInternalId* FoundId = RegisteredNameMap.Find(RegisteredName);
1582 Если (FoundId)
1584   Записывает в ReturnSyncPoint.SyncId значение *FoundId
1585   Записывает в ReturnSyncPoint.BatchContext значение Batch
1588 Возвращает ReturnSyncPoint
```

<a id="sym-1356163"></a>

## FTaskSyncManager::FindSyncPoint

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1591 · function

```
FSyncPointId FTaskSyncManager::FindSyncPoint(FWorldContextId WorldContext,FName RegisteredName)
```

AST · строки 1591–1595

```
1593 Объявляет — UE::TScopeLock ManagerScope(ManagerLock);
1594 Возвращает FindSyncPoint(FindDefaultBatch(WorldContext), RegisteredName)
```

<a id="sym-1356164"></a>

## FTaskSyncManager::GetTickFunctionForSyncPoint

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1597 · function

```
FTickFunction * FTaskSyncManager::GetTickFunctionForSyncPoint(FSyncPointId SyncPoint)
```

AST · строки 1597–1615

```
1599 Если (!ensure(IsInGameThread()))
1601   Возвращает nullptr
1604 Объявляет — UE::TScopeLock ManagerScope(ManagerLock);
1605 Объявляет — TSharedPtr<FActiveSyncPoint> ActiveData;
1606 Объявляет — FTaskSyncResult ReturnStatus = FindActiveSyncPoint(SyncPoint, ActiveData);
1608 Если (ReturnStatus)
1611   Возвращает ActiveData.Get()
1614 Возвращает nullptr
```

<a id="sym-1356165"></a>

## FTaskSyncManager::GetTaskGraphEvent

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1617 · function

```
FTaskSyncResult FTaskSyncManager::GetTaskGraphEvent(FSyncPointId SyncPoint,FGraphEventRef & OutEventRef)
```

AST · строки 1617–1643

```
1619 Объявляет — UE::TScopeLock ManagerScope(ManagerLock);
1620 Объявляет — TSharedPtr<FActiveSyncPoint> ActiveData;
1621 Объявляет — FTaskSyncResult ReturnStatus = FindActiveSyncPoint(SyncPoint, ActiveData);
1622 Если (!ReturnStatus)
1624   Возвращает ReturnStatus
1627 Если (ReturnStatus.WasTaskCreatedForFrame())
1630   Если (!ReturnStatus.WasActivatedForFrame())
1632     Вызывает check(ActiveData.IsValid() && ActiveData->IsCompletionHandleValid())
1633     Записывает в OutEventRef значение ActiveData->GetCompletionHandle()
1635     Вызывает check(!OutEventRef->IsCompleted())
1637     Возвращает ReturnStatus
1641 Записывает в ReturnStatus.OperationResult значение ESyncOperationResult::SyncPointStatusIncorrect
1642 Возвращает ReturnStatus
```

<a id="sym-1356166"></a>

## FTaskSyncManager::TriggerSyncPoint

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1645 · function

```
FTaskSyncResult FTaskSyncManager::TriggerSyncPoint(FSyncPointId SyncPoint)
```

AST · строки 1645–1680

```
1647 Объявляет — UE::TScopeLock ManagerScope(ManagerLock);
1648 Объявляет — TSharedPtr<FActiveSyncPoint> ActiveData;
1649 Объявляет — FTaskSyncResult ReturnStatus = FindActiveSyncPoint(SyncPoint, ActiveData);
1650 Если (!ReturnStatus)
1652   Возвращает ReturnStatus
1655 Если (ReturnStatus.WasTaskCreatedForFrame() && !ReturnStatus.WasActivatedForFrame())
1658   Вызывает check(ActiveData)
1659   Объявляет — FSyncPointDescription& Description = ActiveData->SyncPointDescription;
1660   Если (Description.ActivationRules != ESyncPointActivationRules::WaitForTrigger)
1662     Записывает в ReturnStatus.OperationResult значение ESyncOperationResult::ActivationRulesIncorrect
1663     Возвращает ReturnStatus
1666   Вызывает ManagerScope.Unlock()
1669   Объявляет — UE::TScopeLock WorkScope(ActiveData->WorkLock);
1671   Если (ActiveData->DispatchManually())
1674     Возвращает FTaskSyncResult(ESyncOperationResult::Success, ActiveData->GetFrameStatus())
1678 Записывает в ReturnStatus.OperationResult значение ESyncOperationResult::SyncPointStatusIncorrect
1679 Возвращает ReturnStatus
```

<a id="sym-1356167"></a>

## FTaskSyncManager::TriggerSyncPointAfterEvent

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1682 · function

```
FTaskSyncResult FTaskSyncManager::TriggerSyncPointAfterEvent(FSyncPointId SyncPoint,FGraphEventRef EventToWaitFor)
```

AST · строки 1682–1726

```
1684 Объявляет — UE::TScopeLock ManagerScope(ManagerLock);
1685 Объявляет — TSharedPtr<FActiveSyncPoint> ActiveData;
1686 Объявляет — FTaskSyncResult ReturnStatus = FindActiveSyncPoint(SyncPoint, ActiveData);
1687 Если (!ReturnStatus)
1689   Возвращает ReturnStatus
1692 Вызывает check(ActiveData.IsValid())
1693 Если (ReturnStatus.WasTaskCreatedForFrame() && !ReturnStatus.WasActivatedForFrame())
1696   Вызывает check(ActiveData)
1697   Объявляет — FSyncPointDescription& Description = ActiveData->SyncPointDescription;
1698   Если (Description.ActivationRules != ESyncPointActivationRules::WaitForTrigger)
1700     Записывает в ReturnStatus.OperationResult значение ESyncOperationResult::ActivationRulesIncorrect
1701     Возвращает ReturnStatus
1704   Если (ActiveData->CanDispatchManually())
1706     Вызывает ManagerScope.Unlock()
1709     Объявляет — UE::TScopeLock WorkScope(ActiveData->WorkLock);
1714     Вызывает ActiveData->GetCompletionHandle()->AddPrerequisites(*EventToWaitFor)
1716     Если (ActiveData->DispatchManually())
1719       Возвращает FTaskSyncResult(ESyncOperationResult::Success, ActiveData->GetFrameStatus())
1724 Записывает в ReturnStatus.OperationResult значение ESyncOperationResult::SyncPointStatusIncorrect
1725 Возвращает ReturnStatus
```

<a id="sym-1356168"></a>

## FTaskSyncManager::RegisterWorkHandle

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1728 · function

```
FTaskSyncResult FTaskSyncManager::RegisterWorkHandle(FSyncPointId SyncPoint,FActiveSyncWorkHandle & OutWorkHandle)
```

AST · строки 1728–1751

```
1730 Объявляет — UE::TScopeLock ManagerScope(ManagerLock);
1731 Объявляет — TSharedPtr<FActiveSyncPoint> ActiveData;
1732 Объявляет — FTaskSyncResult ReturnStatus = FindActiveSyncPoint(SyncPoint, ActiveData);
1733 Если (!ReturnStatus)
1735   Возвращает ReturnStatus
1738 Вызывает check(ActiveData.IsValid())
1739 Объявляет — FSyncPointDescription& Description = ActiveData->SyncPointDescription;
1740 Если (Description.EventType == ESyncPointEventType::SimpleEvent)
1742   Записывает в ReturnStatus.OperationResult значение ESyncOperationResult::EventTypeIncorrect
1743   Возвращает ReturnStatus
1748 Записывает в OutWorkHandle значение ActiveData->RegisterWorkHandle()
1750 Возвращает ReturnStatus
```

<a id="sym-1356169"></a>

## FTaskSyncManager::RegisterTickGroupWorkHandle

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1753 · function

```
FTaskSyncResult FTaskSyncManager::RegisterTickGroupWorkHandle(FWorldContextId WorldContext,ETickingGroup TickGroup,FActiveSyncWorkHandle & OutWorkHandle)
```

AST · строки 1753–1774

```
1755 Объявляет — UE::TScopeLock ManagerScope(ManagerLock);
1758 Перебор — for (FBatchData& BatchData : BatchList)
1760   Если (BatchData.WorldContext == WorldContext)
1762     Объявляет — FActiveSyncPoint* TickGroupWork = GetOrCreateTickGroupWork(BatchData, TickGroup);
1764     Если (TickGroupWork)
1766       Записывает в OutWorkHandle значение TickGroupWork->RegisterWorkHandle()
1767       Возвращает FTaskSyncResult(ESyncOperationResult::Success)
1769     Возвращает FTaskSyncResult(ESyncOperationResult::EventTypeIncorrect)
1773 Возвращает FTaskSyncResult(ESyncOperationResult::WorldNotFound)
```

<a id="sym-1356170"></a>

## FTaskSyncManager::FindActiveSyncPoint

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1776 · function

```
FTaskSyncResult FTaskSyncManager::FindActiveSyncPoint(FSyncPointId SyncPoint,TSharedPtr<FActiveSyncPoint> & OutData)
```

AST · строки 1776–1798

```
1779 Если (!SyncPoint.IsValid())
1781   Возвращает ESyncOperationResult::SyncPointInvalid
1783 Объявляет — int32 BatchIndex = SyncPoint.BatchContext.BatchId;
1784 Если (BatchList.IsValidIndex(BatchIndex))
1786   Объявляет — FBatchData& FoundBatch = BatchList[BatchIndex];
1787   Объявляет — TSharedRef<FActiveSyncPoint>* FoundData = FoundBatch.SyncPointData.Find(SyncPoint.SyncId);
1788   Если (FoundData)
1790     Записывает в OutData значение *FoundData
1792     Возвращает FTaskSyncResult(ESyncOperationResult::Success, (*FoundData)->GetFrameStatus())
1794   Возвращает ESyncOperationResult::SyncPointNotFound
1797 Возвращает ESyncOperationResult::BatchNotFound
```

<a id="sym-1356171"></a>

## FTaskSyncManager::HandleLateWorkRequest

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1800 · function

```
bool FTaskSyncManager::HandleLateWorkRequest(FActiveSyncPoint * RequestedSyncPoint,int32 RequestingHandle,FTickFunction * TickFunction)
```

AST · строки 1800–1839

```
1802 Вызывает check(RequestedSyncPoint && RequestedSyncPoint->FrameStatus >= ESyncPointStatus::Dispatched)
1803 Объявляет — ETickingGroup RequestedTickGroup = RequestedSyncPoint->TickGroup;
1804 Объявляет — FWorldContextId WorldContext = RequestedSyncPoint->GetWorldContextId();
1806 Объявляет — UE::TScopeLock ManagerScope(ManagerLock);
1808 Если (CurrentTickGroup == TG_MAX)
1811   Возвращает false
1814 Если (CurrentTickGroup < TG_MAX && CurrentTickGroup > RequestedTickGroup)
1818   Записывает в RequestedTickGroup значение CurrentTickGroup
1822 Перебор — for (FBatchData& BatchData : BatchList)
1824   Если (BatchData.WorldContext == WorldContext)
1826     Объявляет — FActiveSyncPoint* TickGroupWork = GetOrCreateTickGroupWork(BatchData, RequestedTickGroup);
1827     Если (ensure(TickGroupWork))
1829       Объявляет — FTemporaryWorkRequest& WorkRequest = BatchData.TemporaryWorkRequests.Emplace_GetRef(RequestedSyncPoint, RequestingHandle);
1830       Записывает в WorkRequest.WorkHandle значение TickGroupWork->RegisterWorkHandle()
1832       Вызывает ensure(WorkRequest.WorkHandle.RequestWork(TickFunction, ESyncWorkRepetition::Once))
1833       Возвращает true
1838 Возвращает false
```

<a id="sym-1356172"></a>

## FTaskSyncManager::CancelTemporaryWorkRequest

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1841 · function

```
void FTaskSyncManager::CancelTemporaryWorkRequest(FActiveSyncPoint * RequestedSyncPoint,int32 RequestingHandle)
```

AST · строки 1841–1856

```
1843 Объявляет — UE::TScopeLock ManagerScope(ManagerLock);
1846 Перебор — for (FBatchData& BatchData : BatchList)
1848   Перебор — for (FTemporaryWorkRequest& WorkRequest : BatchData.TemporaryWorkRequests)
1850     Если (RequestedSyncPoint == WorkRequest.RequestingSyncPoint && RequestingHandle == WorkRequest.RequestingHandle)
1852       Вызывает WorkRequest.WorkHandle.Reset()
```

<a id="sym-1356173"></a>

## FTaskSyncManager::CreateManualTickTask

Source/Runtime/Engine/Private/TaskSyncManager.cpp, строка 1858 · function

```
FGraphEventRef FTaskSyncManager::CreateManualTickTask(FWorldContextId WorldContext,FTickFunction * TickFunction,float DeltaTime,ELevelTick TickType)
```

AST · строки 1858–1874

```
1860 Вызывает check(TickFunction)
1862 Объявляет — ENamedThreads::Type TargetThread = ENamedThreads::SetTaskPriority(TickFunction->bRunOnAnyThread ? ENamedThreads::AnyThread : ENamedThreads::GameThread, TickFunction->bHighPriority ? ENamedThreads::HighTaskPriority : ENamedThreads::NormalTaskPriority);
1866 Если (DeltaTime < 0.0f && IsTicking())
1868   Записывает в DeltaTime значение CurrentDeltaTime
1869   Записывает в TickType значение CurrentTickType
1872 Объявляет — FBaseGraphTask* Task = TGraphTask<FManualTickFunctionTask>::CreateTask(nullptr, ENamedThreads::AnyThread).ConstructAndHold(TickFunction, TargetThread, DeltaTime, TickType);
1873 Возвращает Task->GetCompletionEvent()
```

<a id="sym-1356174"></a>

## FAnalyticStartUpSimTest::RunTest

Source/Runtime/Engine/Private/Tests/AnalyticsTest.cpp, строка 15 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAnalyticStartUpSimTest,"System.Engine.Analytic.Record Event - Simulate Program Start",EAutomationTestFlags_FeatureMask|EAutomationTestFlags::ClientContext|EAutomationTestFlags::EngineFilter)bool FAnalyticStartUpSimTest::RunTest(const FString & Parameters)
```

AST · строки 15–69

```
17 Если (FEngineAnalytics::IsAvailable())
20   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
21   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("LoginID"), FPlatformMisc::GetLoginId()))
22   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("OSID"), FPlatformMisc::GetOperatingSystemId()))
23   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("GameName"), FApp::GetProjectName()))
24   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("CommandLine"), FCommandLine::Get()))
27   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Engine.AutomationTest.Analytics.ProgramStartedEvent"), EventAttributes)
30   Объявляет — FString LoginIDTest = FPlatformMisc::GetLoginId();
31   Объявляет — FString OSID = FPlatformMisc::GetOperatingSystemId();
32   Объявляет — FString GameNameTest = FApp::GetProjectName();
33   Объявляет — FString CommandLineArgs = FCommandLine::Get();
36   Вызывает TestFalse(TEXT("'LoginID' is not expected to be empty!"), LoginIDTest.IsEmpty())
37   Вызывает TestFalse(TEXT("'OperatingSystemID' is not expected to be empty!"), OSID.IsEmpty())
38   Вызывает TestFalse(TEXT("'GameName' is expected."), GameNameTest.IsEmpty())
42   Если ( CommandLineArgs.Contains(TEXT("AnalyticsDisableCaching")) )
44     Объявляет — FString FullLoginIDTestEventName = FString::Printf(TEXT("LoginID\":\"%s"), *LoginIDTest);
45     Объявляет — FString FullOSIDTestEventName = FString::Printf(TEXT("OSID\":\"%s"), *OSID);
47     Перебор — for ( const FAutomationExecutionEntry& Entry : ExecutionInfo.GetEntries() )
49       Объявляет — const FAutomationEvent& Event = Entry.Event;
50       Если ( Event.Type == EAutomationEventType::Info && Event.Message.Contains(TEXT("Engine.AutomationTest.Analytics.ProgramStartedEvent")) )
52         Объявляет — const FString& Message = Event.Message;
54         Вызывает TestTrue(TEXT("Recorded event name is expected to be in the sent event."), Message.Contains(TEXT("Engine.AutomationTest.Analytics.ProgramStartedEvent")))
55         Вызывает TestTrue(TEXT("'LoginID' is expected to be in the sent event."), Message.Contains(*FullLoginIDTestEventName))
56         Вызывает TestTrue(TEXT("'OperatingSystemID' is expected to be in the sent event."), Message.Contains(*FullOSIDTestEventName))
57         Вызывает TestTrue(TEXT("'GameName' is expected to be in the sent event."), Message.Contains(*GameNameTest))
58         Вызывает TestTrue(TEXT("'CommandLine arguments' are expected to be in the sent event."), Message.Contains(TEXT("AnalyticsDisableCaching")))
63   Возвращает true
66 Вызывает ExecutionInfo.AddEvent(FAutomationEvent(EAutomationEventType::Info, TEXT("SKIPPED 'FAnalyticStartUpSimTest' test.  EngineAnalytics are not currently available.")))
68 Возвращает true
```

<a id="sym-1356175"></a>

## FAnalyticsEventAttributeUnitTest::RunTest

Source/Runtime/Engine/Private/Tests/AnalyticsTest.cpp, строка 77 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAnalyticsEventAttributeUnitTest,"System.Engine.Analytic.EventAttribute Struct Unit Test",EAutomationTestFlags_FeatureMask|EAutomationTestFlags::ClientContext|EAutomationTestFlags::EngineFilter)bool FAnalyticsEventAttributeUnitTest::RunTest(const FString & Parameters)
```

AST · строки 77–132

```
79 Если (FEngineAnalytics::IsAvailable())
81   Объявляет — FString AttributeName;
82   Объявляет — FString AttributeValue;
84   Записывает в AttributeName значение "Test of"
85   Записывает в AttributeValue значение "FAnalyticsEventAttribute '(const FString InName, const FString& InVaue)'"
88   Объявляет — FAnalyticsEventAttribute EventAttributesFStringTest(AttributeName, AttributeValue);
89   Вызывает TestTrue(TEXT("Expected to take in these type of values '(const FString&, const FString&)'"), (EventAttributesFStringTest.GetName() == TEXT("Test of") && EventAttributesFStringTest.GetValue() == "FAnalyticsEventAttribute '(const FString InName, const FString& InVaue)'"))
91   Объявляет — FAnalyticsEventAttribute EventAttributesTCHARTest(AttributeName, TEXT("FAnalyticsEventAttribute '(const FString InName, const TCHAR* InValue)'"));
92   Вызывает TestTrue(TEXT("Expected to take in these type of values '(const FString&, const TCHAR*')"), (EventAttributesTCHARTest.GetName() == TEXT("Test of") && EventAttributesTCHARTest.GetValue() == TEXT("FAnalyticsEventAttribute '(const FString InName, const TCHAR* InValue)'")))
94   Объявляет — bool bIsBoolTest = true;
95   Объявляет — FAnalyticsEventAttribute EventAttributesBoolTest(AttributeName, bIsBoolTest);
96   Вызывает TestTrue(TEXT("Expected to take in these types of values '(const FString&, bool)'"), (EventAttributesBoolTest.GetName() == TEXT("Test of") && EventAttributesBoolTest.GetValue() == AnalyticsConversionToString(bIsBoolTest)))
98   Объявляет — FGuid GuidTest(FGuid::NewGuid());
99   Объявляет — FAnalyticsEventAttribute EventAttributesGuidTest(AttributeName, GuidTest);
100   Вызывает TestTrue(TEXT("Expected to take in these type of values '(const FString&, FGuid)'"), (EventAttributesGuidTest.GetName() == TEXT("Test of") && EventAttributesGuidTest.GetValue() == AnalyticsConversionToString(GuidTest)))
102   Объявляет — int32 InNumericType = 42;
103   Объявляет — FAnalyticsEventAttribute EventAttributesTInValueTest(AttributeName, InNumericType);
104   Вызывает TestTrue(TEXT("Expected to take in a arithmetic type (example int32)"), (EventAttributesTInValueTest.GetName() == TEXT("Test of") && EventAttributesTInValueTest.GetValue() == AnalyticsConversionToString(InNumericType)))
106   Объявляет — TArray<int32> InNumericArray;
107   Вызывает InNumericArray.Add(0)
108   Вызывает InNumericArray.Add(1)
109   Вызывает InNumericArray.Add(2)
110   Объявляет — FAnalyticsEventAttribute EventAttributesTArray(AttributeName, InNumericArray);
111   Вызывает TestTrue(TEXT("Expected to take in am arithmetic TArray"), (EventAttributesTArray.GetName() == TEXT("Test of") && EventAttributesTArray.GetValue() == TEXT("0,1,2")))
113   Объявляет — FString TMapKey1 = "TestKey 1";
114   Объявляет — FString TMapKey2 = "TestKey 2";
115   Объявляет — FString TMapKey3 = "TestKey 3";
116   Объявляет — int32 NumericValue1 = 0;
117   Объявляет — int32 NumericValue2 = 1;
118   Объявляет — int32 NumericValue3 = 99;
119   Объявляет — TMap<FString, int32> InTMap;
120   Вызывает InTMap.Add(TMapKey1, NumericValue1)
121   Вызывает InTMap.Add(TMapKey2, NumericValue2)
122   Вызывает InTMap.Add(TMapKey3, NumericValue3)
123   Объявляет — FAnalyticsEventAttribute EventAttributesTMap(AttributeName, InTMap);
124   Вызывает TestTrue(TEXT("Expected to take in a TMap "), (EventAttributesTMap.GetName() == TEXT("Test of") && EventAttributesTMap.GetValue() == TEXT("TestKey 1:0,TestKey 2:1,TestKey 3:99")))
126   Возвращает true
129 Вызывает ExecutionInfo.AddEvent(FAutomationEvent(EAutomationEventType::Info, TEXT("SKIPPED 'FAnalyticsEventAttributeUnitTest' test.  EngineAnalytics are not currently available.")))
131 Возвращает true
```

<a id="sym-1356176"></a>

## __anon0cf9d88c0111::FAutoRTFMActorComponentTestBase::FAutoRTFMActorComponentTestBase

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 65 · function

```
__anon0cf9d88c0111::FAutoRTFMActorComponentTestBase::FAutoRTFMActorComponentTestBase(const TCHAR * InName,const TCHAR * File,int32 Line)
```

AST · строки 65–66

```
66 Инициализирует — : FAutomationTestBase(InName, /* bInComplexTask */ false), TestFile(File), TestLine(Line)
66 Пустое тело функции.
```

<a id="sym-1356177"></a>

## __anon0cf9d88c0111::FAutoRTFMActorComponentTestBase::Run

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 69 · prototype

```
void __anon0cf9d88c0111::FAutoRTFMActorComponentTestBase::Run(UWorld * World,UAutoRTFMTestLevel * Level,AAutoRTFMTestActor * Actor,UAutoRTFMTestPrimitiveComponent * Component)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1356178"></a>

## __anon0cf9d88c0111::FAutoRTFMActorComponentTestBase::GetTestFlags

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 77 · function

```
GetTestFlagsReturnType __anon0cf9d88c0111::FAutoRTFMActorComponentTestBase::GetTestFlags() const
```

AST · строки 77–83

```
79 Возвращает EAutomationTestFlags::EngineFilter | EAutomationTestFlags::ClientContext | EAutomationTestFlags::ServerContext | EAutomationTestFlags::CommandletContext
```

<a id="sym-1356179"></a>

## __anon0cf9d88c0111::FAutoRTFMActorComponentTestBase::IsStressTest

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 85 · function

```
bool __anon0cf9d88c0111::FAutoRTFMActorComponentTestBase::IsStressTest() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–85

```
85 Возвращает false
```

<a id="sym-1356180"></a>

## __anon0cf9d88c0111::FAutoRTFMActorComponentTestBase::GetRequiredDeviceNum

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 86 · function

```
uint32 __anon0cf9d88c0111::FAutoRTFMActorComponentTestBase::GetRequiredDeviceNum() const
```

AST · строки 86–86

```
86 Возвращает 1
```

<a id="sym-1356181"></a>

## __anon0cf9d88c0111::FAutoRTFMActorComponentTestBase::GetTestSourceFileName

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 87 · function

```
FString __anon0cf9d88c0111::FAutoRTFMActorComponentTestBase::GetTestSourceFileName() const
```

AST · строки 87–87

```
87 Возвращает TestFile
```

<a id="sym-1356182"></a>

## __anon0cf9d88c0111::FAutoRTFMActorComponentTestBase::GetTestSourceFileLine

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 88 · function

```
int32 __anon0cf9d88c0111::FAutoRTFMActorComponentTestBase::GetTestSourceFileLine() const
```

AST · строки 88–88

```
88 Возвращает TestLine
```

<a id="sym-1356183"></a>

## __anon0cf9d88c0111::FAutoRTFMActorComponentTestBase::GetTests

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 91 · function

```
void __anon0cf9d88c0111::FAutoRTFMActorComponentTestBase::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 91–95

```
93 Вызывает OutBeautifiedNames.Add("AutoRTFM.ActorComponent." + TestName)
94 Вызывает OutTestCommands.Add(FString())
```

<a id="sym-1356184"></a>

## __anon0cf9d88c0111::FAutoRTFMActorComponentTestBase::GetBeautifiedTestName

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 97 · function

```
FString __anon0cf9d88c0111::FAutoRTFMActorComponentTestBase::GetBeautifiedTestName() const
```

AST · строки 97–97

```
97 Возвращает "AutoRTFM.ActorComponent." + TestName
```

<a id="sym-1356185"></a>

## __anon0cf9d88c0111::FAutoRTFMActorComponentTestBase::RunTest

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 103 · function

```
bool __anon0cf9d88c0111::FAutoRTFMActorComponentTestBase::RunTest(const FString & Parameters)
```

AST · строки 103–132

```
105 Если (AutoRTFM::ForTheRuntime::IsAutoRTFMRuntimeEnabled())
107   Объявляет — UWorld* World = NewObject<UWorld>();
108   Вызывает World->CreatePhysicsScene(nullptr)
109   Вызывает World->InitializeNewWorld()
111   Объявляет — UAutoRTFMTestLevel* Level = NewObject<UAutoRTFMTestLevel>();
112   Записывает в Level->OwningWorld значение World
113   Объявляет — AAutoRTFMTestActor* Actor = NewObject<AAutoRTFMTestActor>(Level);
114   Объявляет — UAutoRTFMTestPrimitiveComponent* Component = NewObject<UAutoRTFMTestPrimitiveComponent>(Actor);
116   Вызывает Run(World, Level, Actor, Component)
118   Вызывает World->CleanupWorld()
120   Если (Component->IsRegistered())
122     Вызывает Component->UnregisterComponent()
125 Иначе
127   Объявляет — FString Desc = FString::Printf(TEXT("SKIPPED test '%s'. AutoRTFM disabled."), GetData(TestName));
128   Вызывает ExecutionInfo.AddEvent(FAutomationEvent(EAutomationEventType::Info, Desc))
131 Возвращает true
```

<a id="sym-1356186"></a>

## __anon0cf9d88c0111::FAutoRTFMActorComponentTestBase::Fail

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 137 · function

```
void __anon0cf9d88c0111::FAutoRTFMActorComponentTestBase::Fail(const TCHAR * What,const TCHAR * File,unsigned int Line)
```

AST · строки 137–140

```
139 Вызывает AddError(FString::Printf(TEXT("FAILED: %s:%u %s"), File, Line, What), 1)
```

<a id="sym-1356187"></a>

## __anon0cf9d88c0111::CountAAutoRTFMTestActors

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 148 · function

```
size_t __anon0cf9d88c0111::CountAAutoRTFMTestActors()
```

AST · строки 148–156

```
150 Объявляет — size_t Count = 0;
151 Вызывает ForEachObjectOfClass(AAutoRTFMTestActor::StaticClass(), [&](UObject* const Obj) { Count++; })
155 Возвращает Count
```

<a id="sym-1356188"></a>

## __anon0cf9d88c0111::CountAAutoRTFMTestActors::__anon0cf9d88c0202

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 152 · function

```
__anon0cf9d88c0111::CountAAutoRTFMTestActors::__anon0cf9d88c0202(UObject* const Obj)
```

Лямбда AST · строки 152–154

```
151 Захват лямбды — [&]
153 Операция — Count++
```

<a id="sym-1356189"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 160 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST(RegisterComponent_UnregisterComponent)
```

AST · строки 160–205

```
162 Вызывает Component->BodyInstance.SetPhysicsActor(Chaos::FSingleParticlePhysicsProxy::Create(Chaos::FGeometryParticle::CreateParticle()))
163 Вызывает Component->BodyInstance.GetPhysicsActor()->GetParticle_LowLevel()->SetGeometry(MakeImplicitObjectPtr<Chaos::FSphere>(Chaos::FVec3(1, 2, 3), 1))
164 Вызывает World->GetPhysicsScene()->GetSolver()->RegisterObject(Component->BodyInstance.GetPhysicsActor())
166 Объявляет — AutoRTFM::ETransactionResult Result = AutoRTFM::Transact([&] { Component->RegisterComponent(); if (Component->IsRegistered()) { AutoRTFM::AbortTransaction(); } });
176 Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::AbortedByRequest == Result)
177 Вызывает TestFalseExpr(Component->IsRegistered())
179 Объявляет — bool bWasRegistered = false;
181 Вызывает AutoRTFM::Testing::Commit([&] { Component->RegisterComponent(); bWasRegistered = Component->IsRegistered(); })
187 Вызывает TestTrueExpr(bWasRegistered)
188 Вызывает TestTrueExpr(Component->IsRegistered())
190 Записывает в Result значение AutoRTFM::Transact([&] { Component->UnregisterComponent(); AutoRTFM::AbortTransaction(); })
196 Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::AbortedByRequest == Result)
197 Вызывает TestTrueExpr(Component->IsRegistered())
199 Вызывает AutoRTFM::Testing::Commit([&] { Component->UnregisterComponent(); })
204 Вызывает TestFalseExpr(Component->IsRegistered())
```

<a id="sym-1356190"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c0302

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 167 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c0302
```

Лямбда AST · строки 167–174

```
166 Захват лямбды — [&]
168 Вызывает Component->RegisterComponent()
170 Если (Component->IsRegistered())
172   Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356191"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c0402

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 182 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c0402
```

Лямбда AST · строки 182–185

```
181 Захват лямбды — [&]
183 Вызывает Component->RegisterComponent()
184 Записывает в bWasRegistered значение Component->IsRegistered()
```

<a id="sym-1356192"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c0502

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 191 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c0502
```

Лямбда AST · строки 191–194

```
190 Захват лямбды — [&]
192 Вызывает Component->UnregisterComponent()
193 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356193"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c0602

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 200 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c0602
```

Лямбда AST · строки 200–202

```
199 Захват лямбды — [&]
201 Вызывает Component->UnregisterComponent()
```

<a id="sym-1356194"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 209 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST(RegisterComponentWithWorld)
```

AST · строки 209–231

```
212 Записывает в Component->BodySetup значение NewObject<UAutoRTFMTestBodySetup>()
213 Вызывает Component->BodySetup->AggGeom.SphereElems.Add(FKSphereElem(1.0f))
215 Объявляет — AutoRTFM::ETransactionResult Result;
216 Записывает в Result значение AutoRTFM::Transact([&] { Component->RegisterComponentWithWorld(World); AutoRTFM::AbortTransaction(); })
222 Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::AbortedByRequest == Result)
223 Вызывает TestFalseExpr(Component->IsRegistered())
225 Вызывает AutoRTFM::Testing::Commit([&] { Component->RegisterComponentWithWorld(World); })
230 Вызывает TestTrueExpr(Component->IsRegistered())
```

<a id="sym-1356195"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c0702

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 217 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c0702
```

Лямбда AST · строки 217–220

```
216 Захват лямбды — [&]
218 Вызывает Component->RegisterComponentWithWorld(World)
219 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356196"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c0802

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 226 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c0802
```

Лямбда AST · строки 226–228

```
225 Захват лямбды — [&]
227 Вызывает Component->RegisterComponentWithWorld(World)
```

<a id="sym-1356197"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 235 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST(WeldTo)
```

AST · строки 235–304

```
237 Вызывает Component->RegisterComponent()
239 Объявляет — FBodyInstance SomeInstance;
242 Записывает в Component->BodyInstance значение FBodyInstance()
243 Записывает в Component->BodyInstance.bSimulatePhysics значение 1
244 Записывает в Component->BodyInstance.WeldParent значение &SomeInstance
245 Вызывает TestTrueExpr(Component->IsWelded())
247 Объявляет — UAutoRTFMTestBodySetup* BodySetup = NewObject<UAutoRTFMTestBodySetup>();
248 Вызывает BodySetup->AggGeom.SphereElems.Add(FKSphereElem(1.0f))
250 Записывает в Component->BodyInstance.BodySetup значение BodySetup
252 Объявляет — UAutoRTFMTestPrimitiveComponent* Parent0 = NewObject<UAutoRTFMTestPrimitiveComponent>(Actor);
253 Объявляет — UAutoRTFMTestPrimitiveComponent* Parent1 = NewObject<UAutoRTFMTestPrimitiveComponent>(Actor);
255 Объявляет — AutoRTFM::ETransactionResult Result = AutoRTFM::Transact([&] { Component->WeldTo(Parent0); AutoRTFM::AbortTransaction(); });
261 Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::AbortedByRequest == Result)
262 Вызывает TestTrueExpr(Component->IsWelded())
263 Вызывает TestTrueExpr(&SomeInstance == Component->BodyInstance.WeldParent)
265 Вызывает AutoRTFM::Testing::Commit([&] { Component->WeldTo(Parent0); })
270 Вызывает TestFalseExpr(Component->IsWelded())
271 Вызывает TestTrueExpr(nullptr == Component->BodyInstance.WeldParent)
273 Записывает в Result значение AutoRTFM::Transact([&] { Component->WeldTo(Parent1); AutoRTFM::AbortTransaction(); })
279 Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::AbortedByRequest == Result)
280 Вызывает TestFalseExpr(Component->IsWelded())
282 Вызывает AutoRTFM::Testing::Commit([&] { Component->WeldTo(Parent1); })
287 Вызывает TestFalseExpr(Component->IsWelded())
289 Записывает в Result значение AutoRTFM::Transact([&] { Component->UnWeldFromParent(); AutoRTFM::AbortTransaction(); })
295 Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::AbortedByRequest == Result)
296 Вызывает TestFalseExpr(Component->IsWelded())
298 Вызывает AutoRTFM::Testing::Commit([&] { Component->UnWeldFromParent(); })
303 Вызывает TestFalseExpr(Component->IsWelded())
```

<a id="sym-1356198"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c0902

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 256 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c0902
```

Лямбда AST · строки 256–259

```
255 Захват лямбды — [&]
257 Вызывает Component->WeldTo(Parent0)
258 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356199"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c0a02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 266 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c0a02
```

Лямбда AST · строки 266–268

```
265 Захват лямбды — [&]
267 Вызывает Component->WeldTo(Parent0)
```

<a id="sym-1356200"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c0b02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 274 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c0b02
```

Лямбда AST · строки 274–277

```
273 Захват лямбды — [&]
275 Вызывает Component->WeldTo(Parent1)
276 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356201"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c0c02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 283 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c0c02
```

Лямбда AST · строки 283–285

```
282 Захват лямбды — [&]
284 Вызывает Component->WeldTo(Parent1)
```

<a id="sym-1356202"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c0d02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 290 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c0d02
```

Лямбда AST · строки 290–293

```
289 Захват лямбды — [&]
291 Вызывает Component->UnWeldFromParent()
292 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356203"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c0e02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 299 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c0e02
```

Лямбда AST · строки 299–301

```
298 Захват лямбды — [&]
300 Вызывает Component->UnWeldFromParent()
```

<a id="sym-1356204"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 309 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST(FSparseDelegate)
```

AST · строки 309–333

```
311 Объявляет — UAutoRTFMTestObject* const Object = NewObject<UAutoRTFMTestObject>();
313 Вызывает Component->RegisterComponent()
314 Вызывает Component->OnComponentPhysicsStateChanged.AddDynamic(Object, &UAutoRTFMTestObject::OnComponentPhysicsStateChanged)
316 Вызывает TestFalseExpr(Object->bHitOnComponentPhysicsStateChanged)
318 Объявляет — AutoRTFM::ETransactionResult Result = AutoRTFM::Transact([&] { Component->UnregisterComponent(); AutoRTFM::AbortTransaction(); });
324 Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::AbortedByRequest == Result)
325 Вызывает TestFalseExpr(Object->bHitOnComponentPhysicsStateChanged)
327 Вызывает AutoRTFM::Testing::Commit([&] { Component->UnregisterComponent(); })
332 Вызывает TestTrueExpr(Object->bHitOnComponentPhysicsStateChanged)
```

<a id="sym-1356205"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c0f02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 319 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c0f02
```

Лямбда AST · строки 319–322

```
318 Захват лямбды — [&]
320 Вызывает Component->UnregisterComponent()
321 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356206"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1002

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 328 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1002
```

Лямбда AST · строки 328–330

```
327 Захват лямбды — [&]
329 Вызывает Component->UnregisterComponent()
```

<a id="sym-1356207"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 335 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST(ChildActor)
```

AST · строки 335–400

```
337 Объявляет — UAutoRTFMTestChildActorComponent* const ChildActorComponent = NewObject<UAutoRTFMTestChildActorComponent>(Actor);
339 Объявляет — AAutoRTFMTestAnotherActor* const AnotherActor = NewObject<AAutoRTFMTestAnotherActor>();
341 Вызывает ChildActorComponent->RegisterComponentWithWorld(World)
343 Вызывает ChildActorComponent->ForceActorClass(AnotherActor->GetClass())
345 Если (nullptr != ChildActorComponent->GetChildActor())
347   Объявляет — AutoRTFM::ETransactionResult Result = AutoRTFM::Transact([&] { ChildActorComponent->DestroyChildActor(); AutoRTFM::AbortTransaction(); });
353   Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::AbortedByRequest == Result)
354   Вызывает TestTrueExpr(nullptr != ChildActorComponent->GetChildActor())
356   Записывает в Result значение AutoRTFM::Transact([&] { ChildActorComponent->DestroyChildActor(); })
361   Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::Committed == Result)
362   Вызывает TestTrueExpr(nullptr == ChildActorComponent->GetChildActor())
365 Объявляет — AutoRTFM::ETransactionResult Result = AutoRTFM::Transact([&] { ChildActorComponent->CreateChildActor(); AutoRTFM::AbortTransaction(); });
371 Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::AbortedByRequest == Result)
372 Вызывает TestTrueExpr(nullptr == ChildActorComponent->GetChildActor())
374 Записывает в Result значение AutoRTFM::Transact([&] { ChildActorComponent->CreateChildActor(); })
379 Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::Committed == Result)
380 Вызывает TestTrueExpr(nullptr != ChildActorComponent->GetChildActor())
381 Вызывает TestFalseExpr(ChildActorComponent->GetChildActor()->HasAnyFlags(EObjectFlags::RF_MirroredGarbage))
382 Вызывает TestFalseExpr(ChildActorComponent->GetChildActor()->HasAnyInternalFlags(EInternalObjectFlags::Garbage))
384 Записывает в Result значение AutoRTFM::Transact([&] { ChildActorComponent->DestroyChildActor(); AutoRTFM::AbortTransaction(); })
390 Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::AbortedByRequest == Result)
391 Вызывает TestTrueExpr(nullptr != ChildActorComponent->GetChildActor())
393 Записывает в Result значение AutoRTFM::Transact([&] { ChildActorComponent->DestroyChildActor(); })
398 Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::Committed == Result)
399 Вызывает TestTrueExpr(nullptr == ChildActorComponent->GetChildActor())
```

<a id="sym-1356208"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1102

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 348 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1102
```

Лямбда AST · строки 348–351

```
347 Захват лямбды — [&]
349 Вызывает ChildActorComponent->DestroyChildActor()
350 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356209"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1202

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 357 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1202
```

Лямбда AST · строки 357–359

```
356 Захват лямбды — [&]
358 Вызывает ChildActorComponent->DestroyChildActor()
```

<a id="sym-1356210"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1302

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 366 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1302
```

Лямбда AST · строки 366–369

```
365 Захват лямбды — [&]
367 Вызывает ChildActorComponent->CreateChildActor()
368 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356211"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1402

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 375 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1402
```

Лямбда AST · строки 375–377

```
374 Захват лямбды — [&]
376 Вызывает ChildActorComponent->CreateChildActor()
```

<a id="sym-1356212"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1502

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 385 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1502
```

Лямбда AST · строки 385–388

```
384 Захват лямбды — [&]
386 Вызывает ChildActorComponent->DestroyChildActor()
387 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356213"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1602

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 394 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1602
```

Лямбда AST · строки 394–396

```
393 Захват лямбды — [&]
395 Вызывает ChildActorComponent->DestroyChildActor()
```

<a id="sym-1356214"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 405 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST(USkeletalMeshComponent)
```

AST · строки 405–426

```
407 Объявляет — USkeleton* Skeleton = NewObject<USkeleton>();
408 Объявляет — USkeletalMesh* SkeletalMesh = NewObject<USkeletalMesh>();
409 Вызывает SkeletalMesh->SetSkeleton(Skeleton)
410 Вызывает SkeletalMesh->AllocateResourceForRendering()
411 Объявляет — FSkeletalMeshRenderData* RenderData = SkeletalMesh->GetResourceForRendering();
412 Объявляет — TRefCountPtr<FSkeletalMeshLODRenderData> LODRenderData = MakeRefCount<FSkeletalMeshLODRenderData>();
413 Вызывает RenderData->LODRenderData.Add(LODRenderData)
414 Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = NewObject<USkeletalMeshComponent>(Actor);
415 Вызывает SkeletalMeshComponent->SetSkeletalMeshAsset(SkeletalMesh)
416 Записывает в SkeletalMeshComponent->PostProcessAnimInstance значение NewObject<UAnimInstance>(SkeletalMeshComponent)
418 Объявляет — AutoRTFM::ETransactionResult Result;
419 Записывает в Result значение AutoRTFM::Transact([&] { SkeletalMeshComponent->RegisterComponent(); AutoRTFM::AbortTransaction(); })
425 Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::AbortedByRequest == Result)
```

<a id="sym-1356215"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1702

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 420 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1702
```

Лямбда AST · строки 420–423

```
419 Захват лямбды — [&]
421 Вызывает SkeletalMeshComponent->RegisterComponent()
422 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356216"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 430 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST(CreateComponentFromTemplate)
```

AST · строки 430–439

```
432 Объявляет — AutoRTFM::ETransactionResult Result = AutoRTFM::Transact([&] { Actor->CreateComponentFromTemplate(Component); AutoRTFM::AbortTransaction(); });
438 Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::AbortedByRequest == Result)
```

<a id="sym-1356217"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1802

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 433 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1802
```

Лямбда AST · строки 433–436

```
432 Захват лямбды — [&]
434 Вызывает Actor->CreateComponentFromTemplate(Component)
435 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356218"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 443 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST(GetArchetype)
```

AST · строки 443–452

```
445 Объявляет — AutoRTFM::ETransactionResult Result = AutoRTFM::Transact([&] { Actor->GetArchetype(); AutoRTFM::AbortTransaction(); });
451 Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::AbortedByRequest == Result)
```

<a id="sym-1356219"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1902

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 446 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1902
```

Лямбда AST · строки 446–449

```
445 Захват лямбды — [&]
447 Вызывает Actor->GetArchetype()
448 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356220"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 456 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST(CloseDisregardForGC)
```

AST · строки 456–466

```
458 Объявляет — FUObjectArray ObjectArray;
459 Объявляет — AutoRTFM::ETransactionResult Result = AutoRTFM::Transact([&] { ObjectArray.CloseDisregardForGC(); AutoRTFM::AbortTransaction(); });
465 Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::AbortedByRequest == Result)
```

<a id="sym-1356221"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1a02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 460 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1a02
```

Лямбда AST · строки 460–463

```
459 Захват лямбды — [&]
461 Вызывает ObjectArray.CloseDisregardForGC()
462 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356222"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 468 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST(WorldGetWorldSettings)
```

AST · строки 468–479

```
470 Объявляет — AWorldSettings* Settings = nullptr;
472 Объявляет — AutoRTFM::ETransactionResult Result = AutoRTFM::Transact([&] { Settings = World->GetWorldSettings(); });
477 Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::Committed == Result)
478 Вызывает TestTrueExpr(Settings != nullptr)
```

<a id="sym-1356223"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1b02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 473 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1b02
```

Лямбда AST · строки 473–475

```
472 Захват лямбды — [&]
474 Записывает в Settings значение World->GetWorldSettings()
```

<a id="sym-1356224"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 481 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST(WorldProcessLevelStreamingVolumes)
```

AST · строки 481–489

```
483 Объявляет — AutoRTFM::ETransactionResult Result = AutoRTFM::Transact([&] { World->ProcessLevelStreamingVolumes(); });
488 Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::Committed == Result)
```

<a id="sym-1356225"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1c02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 484 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1c02
```

Лямбда AST · строки 484–486

```
483 Захват лямбды — [&]
485 Вызывает World->ProcessLevelStreamingVolumes()
```

<a id="sym-1356226"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 491 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST(WorldBlockTillLevelStreamingCompleted)
```

AST · строки 491–509

```
493 Объявляет — ULevelStreamingPersistent* LevelStreamingPersistent = NewObject<ULevelStreamingPersistent>( World, TEXT("WOWWEE"));
496 Вызывает LevelStreamingPersistent->SetWorldAsset(World)
497 Вызывает World->AddStreamingLevel(LevelStreamingPersistent)
499 Вызывает TestTrueExpr(World->HasStreamingLevelsToConsider())
501 Объявляет — AutoRTFM::ETransactionResult Result = AutoRTFM::Transact([&] { World->BlockTillLevelStreamingCompleted(); });
506 Вызывает TestFalseExpr(World->HasStreamingLevelsToConsider())
508 Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::Committed == Result)
```

<a id="sym-1356227"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1d02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 502 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1d02
```

Лямбда AST · строки 502–504

```
501 Захват лямбды — [&]
503 Вызывает World->BlockTillLevelStreamingCompleted()
```

<a id="sym-1356228"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 511 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST(ReconstructActor)
```

AST · строки 511–548

```
513 Объявляет — FName Name = "MyObjectToBeReplaced";
514 Объявляет — UObject* Outer = static_cast<UObject*>(GetTransientPackage());
515 Объявляет — AAutoRTFMTestActor* Old = NewObject<AAutoRTFMTestActor>(Outer, Name);
516 Вызывает TestTrueExpr(0 == Old->ActorCategory)
517 Записывает в Old->ActorCategory значение 123
519 Объявляет — TWeakObjectPtr<AAutoRTFMTestActor> OldWeak = Old;
520 Вызывает TestTrueExpr(OldWeak == Old)
522 Объявляет — const uint32 OldID = Old->GetUniqueID();
525 Цикл — for (int I = 0; I < 5; I++)
527   Вызывает NewObject<AAutoRTFMTestActor>()
530 Вызывает AutoRTFM::Testing::Abort([&] { // Reconstruct the object by using the same name, then immediately abort. AAutoRTFMTestActor* New = NewObject<AAutoRTFMTestActor>(Outer, Name); TestTrueExpr(Old == New); TestTrueExpr(OldWeak == New); TestTrueExpr(OldID == New->GetUniqueID()); TestTrueExpr(0 == New->ActorCategory); AutoRTFM::AbortTransaction(); })
541 Вызывает TestTrueExpr(OldWeak == Old)
542 Вызывает TestTrueExpr(OldID == Old->GetUniqueID())
543 Вызывает TestTrueExpr(123 == Old->ActorCategory)
547 Вызывает NewObject<AAutoRTFMTestActor>(Outer, Name)
```

<a id="sym-1356229"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1e02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 531 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1e02
```

Лямбда AST · строки 531–539

```
530 Захват лямбды — [&]
533 Объявляет — AAutoRTFMTestActor* New = NewObject<AAutoRTFMTestActor>(Outer, Name);
534 Вызывает TestTrueExpr(Old == New)
535 Вызывает TestTrueExpr(OldWeak == New)
536 Вызывает TestTrueExpr(OldID == New->GetUniqueID())
537 Вызывает TestTrueExpr(0 == New->ActorCategory)
538 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356230"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 551 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST(ReconstructActorThenObtainWeakPtr)
```

AST · строки 551–577

```
553 Вызывает AutoRTFM::Testing::Abort([&] { // Construct a UObject. // The FUObjectItem::SerialNumber begins with 0, assigned in the open // with the AutoRTFM sanitizer disabled. This is open-write is slightly // iffy, but can be considered part of the UObject construction / reconstruction // logic, which has a lot of "special leniency". UAutoRTFMTestPrimitiveComponent* Original = NewObject<UAutoRTFMTestPrimitiveComponent>(Actor, "ReconstructedComponent"); // Reconstruct the object. // This calls FUObjectArray::ResetSerialNumber() which assigns 0 to // FUObjectItem::SerialNumber in the closed. UAutoRTFMTestPrimitiveComponent* Reconstructed = NewObject<UAutoRTFMTestPrimitiveComponent>(Actor, "ReconstructedComponent"); TestTrueExpr(Original == Reconstructed); // Obtain a weak pointer to the object. // This calls into FUObjectArray::AllocateSerialNumber() which assigns a // new number to FUObjectItem::SerialNumber in the open. // The AutoRTFM sanitizer would catch the closed write followed by the // open write. The applied fix for this is to disable the AutoRTFM // sanitizer on this open, and to explicitly record the write. To the // AutoRTFM sanitizer this behaves like a regular closed write, despite // the logic using atomic CAS which is not permitted in the closed. FWeakObjectPtr WeakReconstructed = Reconstructed; AutoRTFM::AbortTransaction(); })
```

<a id="sym-1356231"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1f02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 554 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c1f02
```

Лямбда AST · строки 554–576

```
553 Захват лямбды — [&]
560 Объявляет — UAutoRTFMTestPrimitiveComponent* Original = NewObject<UAutoRTFMTestPrimitiveComponent>(Actor, "ReconstructedComponent");
564 Объявляет — UAutoRTFMTestPrimitiveComponent* Reconstructed = NewObject<UAutoRTFMTestPrimitiveComponent>(Actor, "ReconstructedComponent");
565 Вызывает TestTrueExpr(Original == Reconstructed)
574 Объявляет — FWeakObjectPtr WeakReconstructed = Reconstructed;
575 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356232"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 579 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST(ReconstructCameraShake)
```

AST · строки 579–598

```
581 Объявляет — FName Name = "ShakyMcShakeface";
582 Объявляет — UObject* Outer = static_cast<UObject*>(GetTransientPackage());
583 Объявляет — UAutoRTFMTestCameraShake* Old = NewObject<UAutoRTFMTestCameraShake>(Outer, Name);
584 Вызывает TestTrueExpr(1.0 == Old->ShakeScale)
585 Записывает в Old->ShakeScale значение 123
587 Объявляет — UAutoRTFMTestCameraShake* New = nullptr;
589 Вызывает AutoRTFM::Testing::Abort([&] { // Reconstruct the object by using the same name, then immediately abort. New = NewObject<UAutoRTFMTestCameraShake>(Outer, Name); AutoRTFM::AbortTransaction(); })
596 Вызывает TestTrueExpr(nullptr == New)
597 Вызывает TestTrueExpr(123 == Old->ShakeScale)
```

<a id="sym-1356233"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c2002

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 590 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c2002
```

Лямбда AST · строки 590–594

```
589 Захват лямбды — [&]
592 Записывает в New значение NewObject<UAutoRTFMTestCameraShake>(Outer, Name)
593 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356234"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 600 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST(ForEachObjectOfClass_Fresh)
```

AST · строки 600–614

```
602 Объявляет — const size_t InitialCount = CountAAutoRTFMTestActors();
604 Вызывает TestTrueExpr(CountAAutoRTFMTestActors() == InitialCount)
606 Вызывает AutoRTFM::Testing::Abort([&] { AAutoRTFMTestActor* Object = NewObject<AAutoRTFMTestActor>(); TestTrueExpr(CountAAutoRTFMTestActors() == InitialCount + 1); AutoRTFM::AbortTransaction(); })
613 Вызывает TestTrueExpr(CountAAutoRTFMTestActors() == InitialCount)
```

<a id="sym-1356235"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c2102

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 607 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c2102
```

Лямбда AST · строки 607–611

```
606 Захват лямбды — [&]
608 Объявляет — AAutoRTFMTestActor* Object = NewObject<AAutoRTFMTestActor>();
609 Вызывает TestTrueExpr(CountAAutoRTFMTestActors() == InitialCount + 1)
610 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356236"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 616 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST(ForEachObjectOfClass_Reconstructed)
```

AST · строки 616–641

```
618 Объявляет — const size_t InitialCount = CountAAutoRTFMTestActors();
620 Вызывает TestTrueExpr(CountAAutoRTFMTestActors() == InitialCount)
622 Вызывает AutoRTFM::Testing::Commit([&] { FName Name = "MyObject"; UObject* Outer = static_cast<UObject*>(GetTransientPackage()); AAutoRTFMTestActor* Old = NewObject<AAutoRTFMTestActor>(Outer, Name); TestTrueExpr(CountAAutoRTFMTestActors() == InitialCount + 1u); AutoRTFM::Testing::Abort([&] { AAutoRTFMTestActor* New = NewObject<AAutoRTFMTestActor>(Outer, Name); TestTrueExpr(Old == New); TestTrueExpr(CountAAutoRTFMTestActors() == InitialCount + 1u); AutoRTFM::AbortTransaction(); }); TestTrueExpr(CountAAutoRTFMTestActors() == InitialCount + 1u); })
640 Вызывает TestTrueExpr(CountAAutoRTFMTestActors() == InitialCount + 1u)
```

<a id="sym-1356237"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c2202

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 623 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c2202
```

Лямбда AST · строки 623–638

```
622 Захват лямбды — [&]
624 Объявляет — FName Name = "MyObject";
625 Объявляет — UObject* Outer = static_cast<UObject*>(GetTransientPackage());
626 Объявляет — AAutoRTFMTestActor* Old = NewObject<AAutoRTFMTestActor>(Outer, Name);
627 Вызывает TestTrueExpr(CountAAutoRTFMTestActors() == InitialCount + 1u)
629 Вызывает AutoRTFM::Testing::Abort([&] { AAutoRTFMTestActor* New = NewObject<AAutoRTFMTestActor>(Outer, Name); TestTrueExpr(Old == New); TestTrueExpr(CountAAutoRTFMTestActors() == InitialCount + 1u); AutoRTFM::AbortTransaction(); })
637 Вызывает TestTrueExpr(CountAAutoRTFMTestActors() == InitialCount + 1u)
```

<a id="sym-1356238"></a>

## __anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c2202::__anon0cf9d88c2302

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMActorComponentTests.cpp, строка 630 · function

```
__anon0cf9d88c0111::AUTORTFM_ACTOR_COMPONENT_TEST::__anon0cf9d88c2202::__anon0cf9d88c2302
```

Лямбда AST · строки 630–635

```
629 Захват лямбды — [&]
631 Объявляет — AAutoRTFMTestActor* New = NewObject<AAutoRTFMTestActor>(Outer, Name);
632 Вызывает TestTrueExpr(Old == New)
633 Вызывает TestTrueExpr(CountAAutoRTFMTestActors() == InitialCount + 1u)
634 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356239"></a>

## FAutoRTFMDebugDrawServiceTest::RunTest

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMDebugDrawServiceTest.cpp, строка 17 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAutoRTFMDebugDrawServiceTest,"AutoRTFM + UDebugDrawService",EAutomationTestFlags::EngineFilter|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ServerContext|EAutomationTestFlags::CommandletContext)bool FAutoRTFMDebugDrawServiceTest::RunTest(const FString & Parameters)
```

AST · строки 17–140

```
19 Если (!AutoRTFM::ForTheRuntime::IsAutoRTFMRuntimeEnabled())
21   Вызывает ExecutionInfo.AddEvent(FAutomationEvent(EAutomationEventType::Info, TEXT("SKIPPED 'FAutoRTFMDebugDrawServiceTest' test. AutoRTFM disabled.")))
22   Возвращает true
27 Объявляет — struct FMyRenderTarget final : public FRenderTarget { FIntPoint GetSizeXY() const override { return FIntPoint(128); } } RenderTarget;
32 Объявляет — struct FMyHitProxyConsumer final : public FHitProxyConsumer { void AddHitProxy(HHitProxy*) override {} } HitProxyConsumer;
37 Объявляет — FGameTime GameTime;
39 Объявляет — FCanvas Canvas(&RenderTarget, &HitProxyConsumer, GameTime, ERHIFeatureLevel::SM5);
40 Объявляет — UCanvas* const CanvasObject = NewObject<UCanvas>();
41 Записывает в CanvasObject->Canvas значение &Canvas
43 Объявляет — auto Section = [&](const TCHAR* Name, auto&& Test) { bool Result = Test(); if (!Result) { AddError(FString::Printf(TEXT("In section '%s'."), Name), 1); } };
52 Вызывает Section(TEXT("Transact(Register, Draw, Unregister)"), [&] { bool bHit = false; bool bIsClosed = false; AutoRTFM::Transact([&] { FDebugDrawDelegate Delegate; Delegate.BindLambda([&](UCanvas*, APlayerController*) { bHit = true; bIsClosed = AutoRTFM::IsClosed(); }); FDelegateHandle Handle = UDebugDrawService::Register(TEXT("Tonemapper"), Delegate); FEngineShowFlags EngineShowFlags(EShowFlagInitMode::ESFIM_Game); EngineShowFlags.SetTonemapper(true); UDebugDrawService::Draw(EngineShowFlags, CanvasObject); UDebugDrawService::Unregister(Handle); }); CHECK_EQ(bHit, true); CHECK_EQ(bIsClosed, true); return true; })
83 Вызывает Section(TEXT("Transact(Register, Unregister), Draw"), [&] { bool bHit = false; AutoRTFM::Transact([&] { FDebugDrawDelegate Delegate; Delegate.BindLambda([&](UCanvas*, APlayerController*) { bHit = true; }); FDelegateHandle Handle = UDebugDrawService::Register(TEXT("Tonemapper"), Delegate); UDebugDrawService::Unregister(Handle); }); FEngineShowFlags EngineShowFlags(EShowFlagInitMode::ESFIM_Game); EngineShowFlags.SetTonemapper(true); UDebugDrawService::Draw(EngineShowFlags, CanvasObject); CHECK_EQ(bHit, false); return true; })
111 Вызывает Section(TEXT("Transact(Register, Abort), Draw"), [&] { bool bHit = false; AutoRTFM::Transact([&] { FDebugDrawDelegate Delegate; Delegate.BindLambda([&](UCanvas*, APlayerController*) { bHit = true; }); FDelegateHandle Handle = UDebugDrawService::Register(TEXT("Tonemapper"), Delegate); AutoRTFM::AbortTransaction(); }); FEngineShowFlags EngineShowFlags(EShowFlagInitMode::ESFIM_Game); EngineShowFlags.SetTonemapper(true); UDebugDrawService::Draw(EngineShowFlags, CanvasObject); CHECK_EQ(bHit, false); return true; })
139 Возвращает true
```

<a id="sym-1356240"></a>

## FAutoRTFMDebugDrawServiceTest::RunTest::FMyRenderTarget::GetSizeXY

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMDebugDrawServiceTest.cpp, строка 29 · function

```
FIntPoint FAutoRTFMDebugDrawServiceTest::RunTest::FMyRenderTarget::GetSizeXY() const
```

Возвращает результат FIntPoint с аргументами 128. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает FIntPoint(128)
```

<a id="sym-1356241"></a>

## FAutoRTFMDebugDrawServiceTest::RunTest::FMyHitProxyConsumer::AddHitProxy

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMDebugDrawServiceTest.cpp, строка 34 · function

```
void FAutoRTFMDebugDrawServiceTest::RunTest::FMyHitProxyConsumer::AddHitProxy(HHitProxy *)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1356242"></a>

## FAutoRTFMDebugDrawServiceTest::RunTest::__anonae6a97330102

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMDebugDrawServiceTest.cpp, строка 44 · function

```
FAutoRTFMDebugDrawServiceTest::RunTest::__anonae6a97330102(const TCHAR* Name, auto&& Test)
```

Лямбда AST · строки 44–50

```
43 Захват лямбды — [&]
45 Объявляет — bool Result = Test();
46 Если (!Result)
48   Вызывает AddError(FString::Printf(TEXT("In section '%s'."), Name), 1)
```

<a id="sym-1356243"></a>

## FAutoRTFMDebugDrawServiceTest::RunTest::__anonae6a97330202

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMDebugDrawServiceTest.cpp, строка 53 · function

```
FAutoRTFMDebugDrawServiceTest::RunTest::__anonae6a97330202
```

Лямбда AST · строки 53–81

```
52 Захват лямбды — [&]
54 Объявляет — bool bHit = false;
55 Объявляет — bool bIsClosed = false;
57 Вызывает AutoRTFM::Transact([&] { FDebugDrawDelegate Delegate; Delegate.BindLambda([&](UCanvas*, APlayerController*) { bHit = true; bIsClosed = AutoRTFM::IsClosed(); }); FDelegateHandle Handle = UDebugDrawService::Register(TEXT("Tonemapper"), Delegate); FEngineShowFlags EngineShowFlags(EShowFlagInitMode::ESFIM_Game); EngineShowFlags.SetTonemapper(true); UDebugDrawService::Draw(EngineShowFlags, CanvasObject); UDebugDrawService::Unregister(Handle); })
77 Вызывает CHECK_EQ(bHit, true)
78 Вызывает CHECK_EQ(bIsClosed, true)
80 Возвращает true
```

<a id="sym-1356244"></a>

## FAutoRTFMDebugDrawServiceTest::RunTest::__anonae6a97330202::__anonae6a97330302

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMDebugDrawServiceTest.cpp, строка 58 · function

```
FAutoRTFMDebugDrawServiceTest::RunTest::__anonae6a97330202::__anonae6a97330302
```

Лямбда AST · строки 58–75

```
57 Захват лямбды — [&]
59 Объявляет — FDebugDrawDelegate Delegate;
60 Вызывает Delegate.BindLambda([&](UCanvas*, APlayerController*) { bHit = true; bIsClosed = AutoRTFM::IsClosed(); })
66 Объявляет — FDelegateHandle Handle = UDebugDrawService::Register(TEXT("Tonemapper"), Delegate);
68 Объявляет — FEngineShowFlags EngineShowFlags(EShowFlagInitMode::ESFIM_Game);
70 Вызывает EngineShowFlags.SetTonemapper(true)
72 Вызывает UDebugDrawService::Draw(EngineShowFlags, CanvasObject)
74 Вызывает UDebugDrawService::Unregister(Handle)
```

<a id="sym-1356245"></a>

## FAutoRTFMDebugDrawServiceTest::RunTest::__anonae6a97330202::__anonae6a97330302::__anonae6a97330402

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMDebugDrawServiceTest.cpp, строка 61 · function

```
FAutoRTFMDebugDrawServiceTest::RunTest::__anonae6a97330202::__anonae6a97330302::__anonae6a97330402(UCanvas*, APlayerController*)
```

Лямбда AST · строки 61–64

```
60 Захват лямбды — [&]
62 Записывает в bHit значение true
63 Записывает в bIsClosed значение AutoRTFM::IsClosed()
```

<a id="sym-1356246"></a>

## FAutoRTFMDebugDrawServiceTest::RunTest::__anonae6a97330502

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMDebugDrawServiceTest.cpp, строка 84 · function

```
FAutoRTFMDebugDrawServiceTest::RunTest::__anonae6a97330502
```

Лямбда AST · строки 84–109

```
83 Захват лямбды — [&]
85 Объявляет — bool bHit = false;
87 Вызывает AutoRTFM::Transact([&] { FDebugDrawDelegate Delegate; Delegate.BindLambda([&](UCanvas*, APlayerController*) { bHit = true; }); FDelegateHandle Handle = UDebugDrawService::Register(TEXT("Tonemapper"), Delegate); UDebugDrawService::Unregister(Handle); })
100 Объявляет — FEngineShowFlags EngineShowFlags(EShowFlagInitMode::ESFIM_Game);
102 Вызывает EngineShowFlags.SetTonemapper(true)
104 Вызывает UDebugDrawService::Draw(EngineShowFlags, CanvasObject)
106 Вызывает CHECK_EQ(bHit, false)
108 Возвращает true
```

<a id="sym-1356247"></a>

## FAutoRTFMDebugDrawServiceTest::RunTest::__anonae6a97330502::__anonae6a97330602

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMDebugDrawServiceTest.cpp, строка 88 · function

```
FAutoRTFMDebugDrawServiceTest::RunTest::__anonae6a97330502::__anonae6a97330602
```

Лямбда AST · строки 88–98

```
87 Захват лямбды — [&]
89 Объявляет — FDebugDrawDelegate Delegate;
90 Вызывает Delegate.BindLambda([&](UCanvas*, APlayerController*) { bHit = true; })
95 Объявляет — FDelegateHandle Handle = UDebugDrawService::Register(TEXT("Tonemapper"), Delegate);
97 Вызывает UDebugDrawService::Unregister(Handle)
```

<a id="sym-1356248"></a>

## FAutoRTFMDebugDrawServiceTest::RunTest::__anonae6a97330502::__anonae6a97330602::__anonae6a97330702

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMDebugDrawServiceTest.cpp, строка 91 · function

```
FAutoRTFMDebugDrawServiceTest::RunTest::__anonae6a97330502::__anonae6a97330602::__anonae6a97330702(UCanvas*, APlayerController*)
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — [&]
92 Записывает в bHit значение true
```

<a id="sym-1356249"></a>

## FAutoRTFMDebugDrawServiceTest::RunTest::__anonae6a97330802

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMDebugDrawServiceTest.cpp, строка 112 · function

```
FAutoRTFMDebugDrawServiceTest::RunTest::__anonae6a97330802
```

Лямбда AST · строки 112–137

```
111 Захват лямбды — [&]
113 Объявляет — bool bHit = false;
115 Вызывает AutoRTFM::Transact([&] { FDebugDrawDelegate Delegate; Delegate.BindLambda([&](UCanvas*, APlayerController*) { bHit = true; }); FDelegateHandle Handle = UDebugDrawService::Register(TEXT("Tonemapper"), Delegate); AutoRTFM::AbortTransaction(); })
128 Объявляет — FEngineShowFlags EngineShowFlags(EShowFlagInitMode::ESFIM_Game);
130 Вызывает EngineShowFlags.SetTonemapper(true)
132 Вызывает UDebugDrawService::Draw(EngineShowFlags, CanvasObject)
134 Вызывает CHECK_EQ(bHit, false)
136 Возвращает true
```

<a id="sym-1356250"></a>

## FAutoRTFMDebugDrawServiceTest::RunTest::__anonae6a97330802::__anonae6a97330902

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMDebugDrawServiceTest.cpp, строка 116 · function

```
FAutoRTFMDebugDrawServiceTest::RunTest::__anonae6a97330802::__anonae6a97330902
```

Лямбда AST · строки 116–126

```
115 Захват лямбды — [&]
117 Объявляет — FDebugDrawDelegate Delegate;
118 Вызывает Delegate.BindLambda([&](UCanvas*, APlayerController*) { bHit = true; })
123 Объявляет — FDelegateHandle Handle = UDebugDrawService::Register(TEXT("Tonemapper"), Delegate);
125 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356251"></a>

## FAutoRTFMDebugDrawServiceTest::RunTest::__anonae6a97330802::__anonae6a97330902::__anonae6a97330a02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMDebugDrawServiceTest.cpp, строка 119 · function

```
FAutoRTFMDebugDrawServiceTest::RunTest::__anonae6a97330802::__anonae6a97330902::__anonae6a97330a02(UCanvas*, APlayerController*)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [&]
120 Записывает в bHit значение true
```

<a id="sym-1356252"></a>

## FAutoRTFMGameplayTagTests::RunTest

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMGameplayTagTests.cpp, строка 12 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAutoRTFMGameplayTagTests,"AutoRTFM + FGameplayTag",EAutomationTestFlags::EngineFilter|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ServerContext|EAutomationTestFlags::CommandletContext)bool FAutoRTFMGameplayTagTests::RunTest(const FString & Parameters)
```

AST · строки 12–52

```
14 Если (!AutoRTFM::ForTheRuntime::IsAutoRTFMRuntimeEnabled())
16   Вызывает ExecutionInfo.AddEvent(FAutomationEvent(EAutomationEventType::Info, TEXT("SKIPPED 'FAutoRTFMGameplayTagTests' test. AutoRTFM disabled.")))
17   Возвращает true
20 Объявляет — FGameplayTag Tag;
21 Объявляет — FGameplayTag Other;
23 Объявляет — bool bResult = true;
25 Объявляет — AutoRTFM::ETransactionResult Result = AutoRTFM::Transact([&] { bResult = Tag.MatchesTag(Other); });
30 Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::Committed == Result)
31 Вызывает TestFalseExpr(bResult)
33 Объявляет — TArray<FGameplayTag> Parents;
35 Записывает в Result значение AutoRTFM::Transact([&] { UGameplayTagsManager::Get().ExtractParentTags(Tag, Parents); })
40 Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::Committed == Result)
41 Вызывает TestTrueExpr(Parents.IsEmpty())
43 Записывает в Result значение AutoRTFM::Transact([&] { bResult = UGameplayTagsManager::Get().RequestGameplayTagParents(Tag).IsEmpty(); })
48 Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::Committed == Result)
49 Вызывает TestTrueExpr(bResult)
51 Возвращает true
```

<a id="sym-1356253"></a>

## FAutoRTFMGameplayTagTests::RunTest::__anon661e5e2c0102

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMGameplayTagTests.cpp, строка 26 · function

```
FAutoRTFMGameplayTagTests::RunTest::__anon661e5e2c0102
```

Лямбда AST · строки 26–28

```
25 Захват лямбды — [&]
27 Записывает в bResult значение Tag.MatchesTag(Other)
```

<a id="sym-1356254"></a>

## FAutoRTFMGameplayTagTests::RunTest::__anon661e5e2c0202

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMGameplayTagTests.cpp, строка 36 · function

```
FAutoRTFMGameplayTagTests::RunTest::__anon661e5e2c0202
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — [&]
37 Вызывает UGameplayTagsManager::Get().ExtractParentTags(Tag, Parents)
```

<a id="sym-1356255"></a>

## FAutoRTFMGameplayTagTests::RunTest::__anon661e5e2c0302

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMGameplayTagTests.cpp, строка 44 · function

```
FAutoRTFMGameplayTagTests::RunTest::__anon661e5e2c0302
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — [&]
45 Записывает в bResult значение UGameplayTagsManager::Get().RequestGameplayTagParents(Tag).IsEmpty()
```

<a id="sym-1356256"></a>

## FHttpTestModule::FHttpTestModule

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 24 · function

```
FHttpTestModule::FHttpTestModule()
```

AST · строки 24–38

```
26 Вызывает StartupModule()
28 Вызывает GetHttpManager().SetRequestAddedDelegate(FHttpManagerRequestAddedDelegate::CreateLambda([this](const FHttpRequestRef&) -> void { ++ActiveRequests; }))
33 Вызывает GetHttpManager().SetRequestCompletedDelegate(FHttpManagerRequestCompletedDelegate::CreateLambda([this](const FHttpRequestRef&) -> void { check(ActiveRequests > 0); --ActiveRequests; }))
```

<a id="sym-1356257"></a>

## FHttpTestModule::FHttpTestModule::__anon948018460102

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 29 · function

```
void FHttpTestModule::FHttpTestModule::__anon948018460102(const FHttpRequestRef&)
```

Лямбда AST · строки 29–31

```
28 Захват лямбды — [this]
30 Операция — ++ActiveRequests
```

<a id="sym-1356258"></a>

## FHttpTestModule::FHttpTestModule::__anon948018460202

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 34 · function

```
void FHttpTestModule::FHttpTestModule::__anon948018460202(const FHttpRequestRef&)
```

Лямбда AST · строки 34–37

```
33 Захват лямбды — [this]
35 Вызывает check(ActiveRequests > 0)
36 Операция — --ActiveRequests
```

<a id="sym-1356259"></a>

## FHttpTestModule::~FHttpTestModule

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 40 · function

```
FHttpTestModule::~FHttpTestModule()
```

Передаёт управление ShutdownModule без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает ShutdownModule()
```

<a id="sym-1356260"></a>

## FHttpTestModule::NumActiveRequests

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 45 · function

```
int FHttpTestModule::NumActiveRequests()
```

AST · строки 45–48

```
47 Возвращает ActiveRequests
```

<a id="sym-1356261"></a>

## FHttpTestModule::BlockOnActiveRequests

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 50 · function

```
bool FHttpTestModule::BlockOnActiveRequests()
```

AST · строки 50–68

```
54 Объявляет — constexpr float TicksPerSecond = 60.0f;
55 Объявляет — constexpr float SecondsBeforeTimeout = 10.0f;
56 Объявляет — constexpr float MaximumTicksToWait = SecondsBeforeTimeout * TicksPerSecond;
57 Цикл — for (float Tick = 0.0f; Tick < MaximumTicksToWait; Tick += 1.0f)
59   Вызывает FPlatformProcess::Sleep(1.0f / TicksPerSecond)
60   Вызывает GetHttpManager().Tick(1.0f / TicksPerSecond)
61   Если (ActiveRequests == 0)
63     Возвращает true
67 Возвращает false
```

<a id="sym-1356262"></a>

## FAutoRTFMHttpModuleNetworking::RunTest

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 79 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAutoRTFMHttpModuleNetworking,"AutoRTFM + HttpModuleNetworking",EAutomationTestFlags::EngineFilter|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ServerContext|EAutomationTestFlags::CommandletContext|EAutomationTestFlags::RequiresUser)bool FAutoRTFMHttpModuleNetworking::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 79–155

```
81 Если (!AutoRTFM::ForTheRuntime::IsAutoRTFMRuntimeEnabled())
83   Вызывает ExecutionInfo.AddEvent(FAutomationEvent(EAutomationEventType::Info, TEXT("SKIPPED 'FAutoRTFMHttpModuleTests' test. AutoRTFM disabled.")))
84   Возвращает true
90 Объявляет — auto IssueHttpRequest = [&] AUTORTFM_ENABLE (FHttpModule& Module) -> void { TSharedRef<IHttpRequest> HttpRequest = Module.CreateRequest(); HttpRequest->SetVerb(TEXT("GET")); HttpRequest->SetURL(TEXT("https://www.epicgames.com/favicon.ico")); HttpRequest->OnProcessRequestComplete().BindLambda([&](FHttpRequestPtr HttpRequest, FHttpResponsePtr HttpResponse, bool bSucceeded) { TestTrue("HTTP request was processed successfully", bSucceeded); TestTrueExpr(HttpResponse != nullptr); TestTrueExpr(HttpResponse->GetResponseCode() == 200 || HttpResponse->GetResponseCode() == 301 || HttpResponse->GetResponseCode() == 307 || HttpResponse->GetResponseCode() == 403 || HttpResponse->GetResponseCode() == 404); }); HttpRequest->ProcessRequest(); };
109 Объявляет — FHttpTestModule Module;
110 Вызывает IssueHttpRequest(Module)
111 Вызывает TestTrue("HTTP requests are issued immediately outside of a transaction", Module.NumActiveRequests() == 1)
115 Вызывает AutoRTFM::Transact([&] { TSharedRef<IHttpRequest> HttpRequest = Module.CreateRequest(); HttpRequest->SetVerb(TEXT("GET")); HttpRequest->SetURL(TEXT("https://www.unrealengine.com/en-US")); AutoRTFM::AbortTransaction(); })
123 Вызывает AutoRTFM::Testing::Commit([&] { TSharedRef<IHttpRequest> HttpRequest = Module.CreateRequest(); HttpRequest->SetVerb(TEXT("GET")); HttpRequest->SetURL(TEXT("https://www.epicgames.com/unrealtournament")); })
131 Вызывает AutoRTFM::Transact([&] { IssueHttpRequest(Module); TestTrue("HTTP requests are deferred inside a transaction", Module.NumActiveRequests() == 1); AutoRTFM::AbortTransaction(); })
138 Вызывает TestTrue("HTTP requests are abandoned on abort", Module.NumActiveRequests() == 1)
141 Вызывает AutoRTFM::Testing::Commit([&] { IssueHttpRequest(Module); TestTrue("HTTP requests are deferred inside a transaction", Module.NumActiveRequests() == 1); })
148 Вызывает TestTrue("HTTP requests are issued when transaction commits", Module.NumActiveRequests() == 2)
151 Вызывает TestTrue("HTTP requests complete normally without timing out", Module.BlockOnActiveRequests())
152 Вызывает TestTrue("HTTP requests fully complete", Module.NumActiveRequests() == 0)
154 Возвращает true
```

<a id="sym-1356263"></a>

## FAutoRTFMHttpModuleNetworking::RunTest::__anon948018460302

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 96 · function

```
FAutoRTFMHttpModuleNetworking::RunTest::__anon948018460302(FHttpRequestPtr HttpRequest, FHttpResponsePtr HttpResponse, bool bSucceeded)
```

Лямбда AST · строки 96–104

```
95 Захват лямбды — [&]
97 Вызывает TestTrue("HTTP request was processed successfully", bSucceeded)
98 Вызывает TestTrueExpr(HttpResponse != nullptr)
99 Вызывает TestTrueExpr(HttpResponse->GetResponseCode() == 200 || HttpResponse->GetResponseCode() == 301 || HttpResponse->GetResponseCode() == 307 || HttpResponse->GetResponseCode() == 403 || HttpResponse->GetResponseCode() == 404)
```

<a id="sym-1356264"></a>

## FAutoRTFMHttpModuleNetworking::RunTest::__anon948018460402

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 116 · function

```
FAutoRTFMHttpModuleNetworking::RunTest::__anon948018460402
```

Лямбда AST · строки 116–121

```
115 Захват лямбды — [&]
117 Объявляет — TSharedRef<IHttpRequest> HttpRequest = Module.CreateRequest();
118 Вызывает HttpRequest->SetVerb(TEXT("GET"))
119 Вызывает HttpRequest->SetURL(TEXT("https://www.unrealengine.com/en-US"))
120 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356265"></a>

## FAutoRTFMHttpModuleNetworking::RunTest::__anon948018460502

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 124 · function

```
FAutoRTFMHttpModuleNetworking::RunTest::__anon948018460502
```

Лямбда AST · строки 124–128

```
123 Захват лямбды — [&]
125 Объявляет — TSharedRef<IHttpRequest> HttpRequest = Module.CreateRequest();
126 Вызывает HttpRequest->SetVerb(TEXT("GET"))
127 Вызывает HttpRequest->SetURL(TEXT("https://www.epicgames.com/unrealtournament"))
```

<a id="sym-1356266"></a>

## FAutoRTFMHttpModuleNetworking::RunTest::__anon948018460602

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 132 · function

```
FAutoRTFMHttpModuleNetworking::RunTest::__anon948018460602
```

Лямбда AST · строки 132–136

```
131 Захват лямбды — [&]
133 Вызывает IssueHttpRequest(Module)
134 Вызывает TestTrue("HTTP requests are deferred inside a transaction", Module.NumActiveRequests() == 1)
135 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356267"></a>

## FAutoRTFMHttpModuleNetworking::RunTest::__anon948018460702

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 142 · function

```
FAutoRTFMHttpModuleNetworking::RunTest::__anon948018460702
```

Лямбда AST · строки 142–145

```
141 Захват лямбды — [&]
143 Вызывает IssueHttpRequest(Module)
144 Вызывает TestTrue("HTTP requests are deferred inside a transaction", Module.NumActiveRequests() == 1)
```

<a id="sym-1356268"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 161 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAutoRTFMHttpRequestPreservesSettings,"AutoRTFM + HttpRequestPreservesSettings",EAutomationTestFlags::EngineFilter|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ServerContext|EAutomationTestFlags::CommandletContext)bool FAutoRTFMHttpRequestPreservesSettings::RunTest(const FString & Parameters)
```

AST · строки 161–429

```
163 Если (!AutoRTFM::ForTheRuntime::IsAutoRTFMRuntimeEnabled())
165   Вызывает ExecutionInfo.AddEvent(FAutomationEvent(EAutomationEventType::Info, TEXT("SKIPPED 'FAutoRTFMHttpModuleTests' test. AutoRTFM disabled.")))
166   Возвращает true
169 Объявляет — FHttpTestModule Module;
175 Объявляет — auto DoCheck = [&](AUTORTFM_IMPLICIT_ENABLE auto&& SetterFn, AUTORTFM_IMPLICIT_ENABLE auto&& GetterFn) -> void { // Test that changes are reflected both before and after a transactional commit. { TSharedPtr<IHttpRequest> Request; AutoRTFM::Testing::Commit([&] { Request = Module.CreateRequest(); SetterFn(*Request); // Sets data on a FClosedHttpRequest GetterFn(*Request); // Gets data on a FClosedHttpRequest }); GetterFn(*Request); // Gets data on the platform-specific FHttpRequest } };
191 Вызывает DoCheck( [&](IHttpRequest& Request) { Request.SetURL(TEXT("https://www.fortnite.com/?lang=en-US")); }, [&](IHttpRequest& Request) { TestTrueExpr(Request.GetURL() == FString("https://www.fortnite.com/?lang=en-US")); TestTrueExpr(Request.GetEffectiveURL() == FString()); TestTrueExpr(Request.GetURLParameter(TEXT("lang")) == FString("en-US")); })
204 Вызывает DoCheck( [&](IHttpRequest& Request) { Request.SetVerb(TEXT("POST")); }, [&](IHttpRequest& Request) { TestTrueExpr(Request.GetVerb() == FString("POST")); })
215 Вызывает DoCheck( [&](IHttpRequest& Request) { Request.SetHeader(TEXT("Cat"), TEXT("Meow")); Request.SetHeader(TEXT("Dog"), TEXT("Woof")); Request.SetHeader(TEXT("Cow"), TEXT("Moo")); }, [&](IHttpRequest& Request) { TestTrueExpr(Request.GetHeader(TEXT("Dog")) == FString("Woof")); TestTrueExpr(Request.GetHeader(TEXT("Cow")) == FString("Moo")); TestTrueExpr(Request.GetHeader(TEXT("Cat")) == FString("Meow")); TestTrueExpr(Request.GetHeader(TEXT("Fox")) == FString()); })
231 Вызывает DoCheck( [&](IHttpRequest& Request) { #if UE_HTTP_SUPPORT_UNIX_SOCKET Request.SetOption(HttpRequestOptions::UnixSocketPath, "MyUnixSocketPath"); #endif }, [&](IHttpRequest& Request) { #if UE_HTTP_SUPPORT_UNIX_SOCKET TestTrueExpr(Request.GetOption(HttpRequestOptions::UnixSocketPath) == FString("MyUnixSocketPath")); #endif TestTrueExpr(Request.GetOption(FName()) == FString()); })
247 Вызывает DoCheck( [&](IHttpRequest& Request) { Request.SetContent(TArray<uint8>{'A', 'B', 'C'}); }, [&](IHttpRequest& Request) { TestTrueExpr(Request.GetContent() == TArray<uint8>{'A', 'B', 'C'}); })
258 Вызывает DoCheck( [&](IHttpRequest& Request) { Request.SetContentAsString(TEXT("Strings!")); }, [&](IHttpRequest& Request) { TestTrueExpr(Request.GetContent() == TArray<uint8>{'S', 't', 'r', 'i', 'n', 'g', 's', '!'}); })
269 Вызывает DoCheck( [&](IHttpRequest& Request) { Request.SetContentAsStreamedFile(TEXT("C:\\HttpRequestTest.txt")); }, [&](IHttpRequest& Request) { // (No matching getter exists here. A thorough test would need to issue a POST request and verify the contents match.) })
280 Вызывает DoCheck( [&](IHttpRequest& Request) { TArray<uint8> StreamData{'A', 'B', 'C'}; Request.SetContentFromStream(MakeShared<FMemoryReader>(StreamData)); }, [&](IHttpRequest& Request) { // (No matching getter exists here. A thorough test would need to issue a POST request and verify the contents match.) })
292 Вызывает DoCheck( [&](IHttpRequest& Request) { Request.SetTimeout(2.5f); }, [&](IHttpRequest& Request) { TestTrueExpr(Request.GetTimeout() == 2.5f); })
303 Вызывает DoCheck( [&](IHttpRequest& Request) { Request.SetTimeout(2.5f); Request.ClearTimeout(); }, [&](IHttpRequest& Request) { TestTrueExpr(!Request.GetTimeout().IsSet()); })
315 Вызывает DoCheck( [&](IHttpRequest& Request) { Request.SetActivityTimeout(2.5f); }, [&](IHttpRequest& Request) { // (No matching getter exists here.) })
326 Вызывает DoCheck( [&](IHttpRequest& Request) { Request.SetDelegateThreadPolicy(EHttpRequestDelegateThreadPolicy::CompleteOnHttpThread); }, [&](IHttpRequest& Request) { TestTrueExpr(Request.GetDelegateThreadPolicy() == EHttpRequestDelegateThreadPolicy::CompleteOnHttpThread); })
337 Объявляет — bool bCalledDelegate;
338 Вызывает DoCheck( [&](IHttpRequest& Request) { Request.OnProcessRequestComplete().BindLambda([&](FHttpRequestPtr, FHttpResponsePtr, bool) { bCalledDelegate = true; }); }, [&](IHttpRequest& Request) { bCalledDelegate = false; Request.OnProcessRequestComplete().Execute(nullptr, nullptr, true); TestTrueExpr(bCalledDelegate); })
351 Вызывает DoCheck( [&](IHttpRequest& Request) { Request.OnRequestProgress64().BindLambda([&](FHttpRequestPtr, uint64, uint64) { bCalledDelegate = true; }); }, [&](IHttpRequest& Request) { bCalledDelegate = false; Request.OnRequestProgress64().Execute(nullptr, 0, 0); TestTrueExpr(bCalledDelegate); })
364 Вызывает DoCheck( [&](IHttpRequest& Request) { Request.OnRequestWillRetry().BindLambda([&](FHttpRequestPtr, FHttpResponsePtr, float) { bCalledDelegate = true; }); }, [&](IHttpRequest& Request) { bCalledDelegate = false; Request.OnRequestWillRetry().Execute(nullptr, nullptr, 0.0f); TestTrueExpr(bCalledDelegate); })
377 Вызывает DoCheck( [&](IHttpRequest& Request) { Request.OnHeaderReceived().BindLambda([&](FHttpRequestPtr, const FString&, const FString&) { bCalledDelegate = true; }); }, [&](IHttpRequest& Request) { bCalledDelegate = false; Request.OnHeaderReceived().Execute(nullptr, FString(), FString()); TestTrueExpr(bCalledDelegate); })
390 Вызывает DoCheck( [&](IHttpRequest& Request) { Request.OnStatusCodeReceived().BindLambda([&](FHttpRequestPtr, int32) { bCalledDelegate = true; }); }, [&](IHttpRequest& Request) { bCalledDelegate = false; Request.OnStatusCodeReceived().Execute(nullptr, 0); TestTrueExpr(bCalledDelegate); })
403 Вызывает DoCheck( [&](IHttpRequest& Request) { }, [&](IHttpRequest& Request) { TestTrueExpr(Request.GetURL() == FString()); TestTrueExpr(Request.GetEffectiveURL() == FString()); TestTrueExpr(Request.GetVerb() == FString("GET")); TestTrueExpr(Request.GetHeader(TEXT("Mystery")) == FString()); #if UE_HTTP_SUPPORT_UNIX_SOCKET TestTrueExpr(Request.GetOption(HttpRequestOptions::UnixSocketPath) == FString()); #endif TestTrueExpr(Request.GetContent() == TArray<uint8>{}); TestTrueExpr(Request.GetStatus() == EHttpRequestStatus::NotStarted); TestTrueExpr(!Request.GetTimeout().IsSet()); TestTrueExpr(Request.GetResponse() == nullptr); TestTrueExpr(Request.GetDelegateThreadPolicy() == EHttpRequestDelegateThreadPolicy::CompleteOnGameThread); TestTrueExpr(!Request.OnProcessRequestComplete().IsBound()); TestTrueExpr(!Request.OnRequestProgress64().IsBound()); TestTrueExpr(!Request.OnRequestWillRetry().IsBound()); TestTrueExpr(!Request.OnHeaderReceived().IsBound()); TestTrueExpr(!Request.OnStatusCodeReceived().IsBound()); })
428 Возвращает true
```

<a id="sym-1356269"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018460802

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 176 · function

```
void FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018460802(AUTORTFM_IMPLICIT_ENABLE auto&& SetterFn, AUTORTFM_IMPLICIT_ENABLE auto&& GetterFn)
```

Лямбда AST · строки 176–188

```
175 Захват лямбды — [&]
179 Объявляет — TSharedPtr<IHttpRequest> Request;
180 Вызывает AutoRTFM::Testing::Commit([&] { Request = Module.CreateRequest(); SetterFn(*Request); // Sets data on a FClosedHttpRequest GetterFn(*Request); // Gets data on a FClosedHttpRequest })
186 Вызывает GetterFn(*Request)
```

<a id="sym-1356270"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018460802::__anon948018460902

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 181 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018460802::__anon948018460902
```

Лямбда AST · строки 181–185

```
180 Захват лямбды — [&]
182 Записывает в Request значение Module.CreateRequest()
183 Вызывает SetterFn(*Request)
184 Вызывает GetterFn(*Request)
```

<a id="sym-1356271"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018460a02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 193 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018460a02(IHttpRequest& Request)
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [&]
194 Вызывает Request.SetURL(TEXT("https://www.fortnite.com/?lang=en-US"))
```

<a id="sym-1356272"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018460b02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 197 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018460b02(IHttpRequest& Request)
```

Лямбда AST · строки 197–201

```
196 Захват лямбды — [&]
198 Вызывает TestTrueExpr(Request.GetURL() == FString("https://www.fortnite.com/?lang=en-US"))
199 Вызывает TestTrueExpr(Request.GetEffectiveURL() == FString())
200 Вызывает TestTrueExpr(Request.GetURLParameter(TEXT("lang")) == FString("en-US"))
```

<a id="sym-1356273"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018460c02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 206 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018460c02(IHttpRequest& Request)
```

Лямбда AST · строки 206–208

```
205 Захват лямбды — [&]
207 Вызывает Request.SetVerb(TEXT("POST"))
```

<a id="sym-1356274"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018460d02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 210 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018460d02(IHttpRequest& Request)
```

Лямбда AST · строки 210–212

```
209 Захват лямбды — [&]
211 Вызывает TestTrueExpr(Request.GetVerb() == FString("POST"))
```

<a id="sym-1356275"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018460e02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 217 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018460e02(IHttpRequest& Request)
```

Лямбда AST · строки 217–221

```
216 Захват лямбды — [&]
218 Вызывает Request.SetHeader(TEXT("Cat"), TEXT("Meow"))
219 Вызывает Request.SetHeader(TEXT("Dog"), TEXT("Woof"))
220 Вызывает Request.SetHeader(TEXT("Cow"), TEXT("Moo"))
```

<a id="sym-1356276"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018460f02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 223 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018460f02(IHttpRequest& Request)
```

Лямбда AST · строки 223–228

```
222 Захват лямбды — [&]
224 Вызывает TestTrueExpr(Request.GetHeader(TEXT("Dog")) == FString("Woof"))
225 Вызывает TestTrueExpr(Request.GetHeader(TEXT("Cow")) == FString("Moo"))
226 Вызывает TestTrueExpr(Request.GetHeader(TEXT("Cat")) == FString("Meow"))
227 Вызывает TestTrueExpr(Request.GetHeader(TEXT("Fox")) == FString())
```

<a id="sym-1356277"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461002

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 233 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461002(IHttpRequest& Request)
```

Лямбда AST · строки 233–237

```
232 Захват лямбды — [&]
234 Ветка препроцессора — #if UE_HTTP_SUPPORT_UNIX_SOCKET
235   Вызывает Request.SetOption(HttpRequestOptions::UnixSocketPath, "MyUnixSocketPath")
```

<a id="sym-1356278"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461102

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 239 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461102(IHttpRequest& Request)
```

Лямбда AST · строки 239–244

```
238 Захват лямбды — [&]
240 Ветка препроцессора — #if UE_HTTP_SUPPORT_UNIX_SOCKET
241   Вызывает TestTrueExpr(Request.GetOption(HttpRequestOptions::UnixSocketPath) == FString("MyUnixSocketPath"))
243 Вызывает TestTrueExpr(Request.GetOption(FName()) == FString())
```

<a id="sym-1356279"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461202

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 249 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461202(IHttpRequest& Request)
```

Лямбда AST · строки 249–251

```
248 Захват лямбды — [&]
250 Вызывает Request.SetContent(TArray<uint8>{'A', 'B', 'C'})
```

<a id="sym-1356280"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461302

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 253 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461302(IHttpRequest& Request)
```

Лямбда AST · строки 253–255

```
252 Захват лямбды — [&]
254 Вызывает TestTrueExpr(Request.GetContent() == TArray<uint8>{'A', 'B', 'C'})
```

<a id="sym-1356281"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461402

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 260 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461402(IHttpRequest& Request)
```

Лямбда AST · строки 260–262

```
259 Захват лямбды — [&]
261 Вызывает Request.SetContentAsString(TEXT("Strings!"))
```

<a id="sym-1356282"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461502

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 264 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461502(IHttpRequest& Request)
```

Лямбда AST · строки 264–266

```
263 Захват лямбды — [&]
265 Вызывает TestTrueExpr(Request.GetContent() == TArray<uint8>{'S', 't', 'r', 'i', 'n', 'g', 's', '!'})
```

<a id="sym-1356283"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461602

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 271 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461602(IHttpRequest& Request)
```

Лямбда AST · строки 271–273

```
270 Захват лямбды — [&]
272 Вызывает Request.SetContentAsStreamedFile(TEXT("C:\\HttpRequestTest.txt"))
```

<a id="sym-1356284"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461702

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 275 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461702(IHttpRequest& Request)
```

Лямбда AST · строки 275–277

```
274 Захват лямбды — [&]
275 Пустое тело функции.
```

<a id="sym-1356285"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461802

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 282 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461802(IHttpRequest& Request)
```

Лямбда AST · строки 282–285

```
281 Захват лямбды — [&]
283 Объявляет — TArray<uint8> StreamData{'A', 'B', 'C'};
284 Вызывает Request.SetContentFromStream(MakeShared<FMemoryReader>(StreamData))
```

<a id="sym-1356286"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461902

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 287 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461902(IHttpRequest& Request)
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — [&]
287 Пустое тело функции.
```

<a id="sym-1356287"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461a02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 294 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461a02(IHttpRequest& Request)
```

Лямбда AST · строки 294–296

```
293 Захват лямбды — [&]
295 Вызывает Request.SetTimeout(2.5f)
```

<a id="sym-1356288"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461b02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 298 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461b02(IHttpRequest& Request)
```

Лямбда AST · строки 298–300

```
297 Захват лямбды — [&]
299 Вызывает TestTrueExpr(Request.GetTimeout() == 2.5f)
```

<a id="sym-1356289"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461c02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 305 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461c02(IHttpRequest& Request)
```

Лямбда AST · строки 305–308

```
304 Захват лямбды — [&]
306 Вызывает Request.SetTimeout(2.5f)
307 Вызывает Request.ClearTimeout()
```

<a id="sym-1356290"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461d02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 310 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461d02(IHttpRequest& Request)
```

Лямбда AST · строки 310–312

```
309 Захват лямбды — [&]
311 Вызывает TestTrueExpr(!Request.GetTimeout().IsSet())
```

<a id="sym-1356291"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461e02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 317 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461e02(IHttpRequest& Request)
```

Лямбда AST · строки 317–319

```
316 Захват лямбды — [&]
318 Вызывает Request.SetActivityTimeout(2.5f)
```

<a id="sym-1356292"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461f02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 321 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018461f02(IHttpRequest& Request)
```

Лямбда AST · строки 321–323

```
320 Захват лямбды — [&]
321 Пустое тело функции.
```

<a id="sym-1356293"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462002

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 328 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462002(IHttpRequest& Request)
```

Лямбда AST · строки 328–330

```
327 Захват лямбды — [&]
329 Вызывает Request.SetDelegateThreadPolicy(EHttpRequestDelegateThreadPolicy::CompleteOnHttpThread)
```

<a id="sym-1356294"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462102

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 332 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462102(IHttpRequest& Request)
```

Лямбда AST · строки 332–334

```
331 Захват лямбды — [&]
333 Вызывает TestTrueExpr(Request.GetDelegateThreadPolicy() == EHttpRequestDelegateThreadPolicy::CompleteOnHttpThread)
```

<a id="sym-1356295"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462202

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 340 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462202(IHttpRequest& Request)
```

Лямбда AST · строки 340–342

```
339 Захват лямбды — [&]
341 Вызывает Request.OnProcessRequestComplete().BindLambda([&](FHttpRequestPtr, FHttpResponsePtr, bool) { bCalledDelegate = true; })
```

<a id="sym-1356296"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462202::__anon948018462302

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 341 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462202::__anon948018462302(FHttpRequestPtr, FHttpResponsePtr, bool)
```

Лямбда AST · строки 341–341

```
341 Захват лямбды — [&]
341 Записывает в bCalledDelegate значение true
```

<a id="sym-1356297"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462402

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 344 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462402(IHttpRequest& Request)
```

Лямбда AST · строки 344–348

```
343 Захват лямбды — [&]
345 Записывает в bCalledDelegate значение false
346 Вызывает Request.OnProcessRequestComplete().Execute(nullptr, nullptr, true)
347 Вызывает TestTrueExpr(bCalledDelegate)
```

<a id="sym-1356298"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462502

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 353 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462502(IHttpRequest& Request)
```

Лямбда AST · строки 353–355

```
352 Захват лямбды — [&]
354 Вызывает Request.OnRequestProgress64().BindLambda([&](FHttpRequestPtr, uint64, uint64) { bCalledDelegate = true; })
```

<a id="sym-1356299"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462502::__anon948018462602

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 354 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462502::__anon948018462602(FHttpRequestPtr, uint64, uint64)
```

Лямбда AST · строки 354–354

```
354 Захват лямбды — [&]
354 Записывает в bCalledDelegate значение true
```

<a id="sym-1356300"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462702

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 357 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462702(IHttpRequest& Request)
```

Лямбда AST · строки 357–361

```
356 Захват лямбды — [&]
358 Записывает в bCalledDelegate значение false
359 Вызывает Request.OnRequestProgress64().Execute(nullptr, 0, 0)
360 Вызывает TestTrueExpr(bCalledDelegate)
```

<a id="sym-1356301"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462802

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 366 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462802(IHttpRequest& Request)
```

Лямбда AST · строки 366–368

```
365 Захват лямбды — [&]
367 Вызывает Request.OnRequestWillRetry().BindLambda([&](FHttpRequestPtr, FHttpResponsePtr, float) { bCalledDelegate = true; })
```

<a id="sym-1356302"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462802::__anon948018462902

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 367 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462802::__anon948018462902(FHttpRequestPtr, FHttpResponsePtr, float)
```

Лямбда AST · строки 367–367

```
367 Захват лямбды — [&]
367 Записывает в bCalledDelegate значение true
```

<a id="sym-1356303"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462a02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 370 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462a02(IHttpRequest& Request)
```

Лямбда AST · строки 370–374

```
369 Захват лямбды — [&]
371 Записывает в bCalledDelegate значение false
372 Вызывает Request.OnRequestWillRetry().Execute(nullptr, nullptr, 0.0f)
373 Вызывает TestTrueExpr(bCalledDelegate)
```

<a id="sym-1356304"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462b02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 379 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462b02(IHttpRequest& Request)
```

Лямбда AST · строки 379–381

```
378 Захват лямбды — [&]
380 Вызывает Request.OnHeaderReceived().BindLambda([&](FHttpRequestPtr, const FString&, const FString&) { bCalledDelegate = true; })
```

<a id="sym-1356305"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462b02::__anon948018462c02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 380 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462b02::__anon948018462c02(FHttpRequestPtr, const FString&, const FString&)
```

Лямбда AST · строки 380–380

```
380 Захват лямбды — [&]
380 Записывает в bCalledDelegate значение true
```

<a id="sym-1356306"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462d02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 383 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462d02(IHttpRequest& Request)
```

Лямбда AST · строки 383–387

```
382 Захват лямбды — [&]
384 Записывает в bCalledDelegate значение false
385 Вызывает Request.OnHeaderReceived().Execute(nullptr, FString(), FString())
386 Вызывает TestTrueExpr(bCalledDelegate)
```

<a id="sym-1356307"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462e02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 392 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462e02(IHttpRequest& Request)
```

Лямбда AST · строки 392–394

```
391 Захват лямбды — [&]
393 Вызывает Request.OnStatusCodeReceived().BindLambda([&](FHttpRequestPtr, int32) { bCalledDelegate = true; })
```

<a id="sym-1356308"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462e02::__anon948018462f02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 393 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018462e02::__anon948018462f02(FHttpRequestPtr, int32)
```

Лямбда AST · строки 393–393

```
393 Захват лямбды — [&]
393 Записывает в bCalledDelegate значение true
```

<a id="sym-1356309"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018463002

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 396 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018463002(IHttpRequest& Request)
```

Лямбда AST · строки 396–400

```
395 Захват лямбды — [&]
397 Записывает в bCalledDelegate значение false
398 Вызывает Request.OnStatusCodeReceived().Execute(nullptr, 0)
399 Вызывает TestTrueExpr(bCalledDelegate)
```

<a id="sym-1356310"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018463102

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 405 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018463102(IHttpRequest& Request)
```

Лямбда AST · строки 405–406

```
404 Захват лямбды — [&]
405 Пустое тело функции.
```

<a id="sym-1356311"></a>

## FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018463202

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 408 · function

```
FAutoRTFMHttpRequestPreservesSettings::RunTest::__anon948018463202(IHttpRequest& Request)
```

Лямбда AST · строки 408–426

```
407 Захват лямбды — [&]
409 Вызывает TestTrueExpr(Request.GetURL() == FString())
410 Вызывает TestTrueExpr(Request.GetEffectiveURL() == FString())
411 Вызывает TestTrueExpr(Request.GetVerb() == FString("GET"))
412 Вызывает TestTrueExpr(Request.GetHeader(TEXT("Mystery")) == FString())
413 Ветка препроцессора — #if UE_HTTP_SUPPORT_UNIX_SOCKET
414   Вызывает TestTrueExpr(Request.GetOption(HttpRequestOptions::UnixSocketPath) == FString())
416 Вызывает TestTrueExpr(Request.GetContent() == TArray<uint8>{})
417 Вызывает TestTrueExpr(Request.GetStatus() == EHttpRequestStatus::NotStarted)
418 Вызывает TestTrueExpr(!Request.GetTimeout().IsSet())
419 Вызывает TestTrueExpr(Request.GetResponse() == nullptr)
420 Вызывает TestTrueExpr(Request.GetDelegateThreadPolicy() == EHttpRequestDelegateThreadPolicy::CompleteOnGameThread)
421 Вызывает TestTrueExpr(!Request.OnProcessRequestComplete().IsBound())
422 Вызывает TestTrueExpr(!Request.OnRequestProgress64().IsBound())
423 Вызывает TestTrueExpr(!Request.OnRequestWillRetry().IsBound())
424 Вызывает TestTrueExpr(!Request.OnHeaderReceived().IsBound())
425 Вызывает TestTrueExpr(!Request.OnStatusCodeReceived().IsBound())
```

<a id="sym-1356312"></a>

## FAutoRTFMHttpRequestSafeToDelete::RunTest

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 435 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAutoRTFMHttpRequestSafeToDelete,"AutoRTFM + HttpRequestSafeToDelete",EAutomationTestFlags::EngineFilter|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ServerContext|EAutomationTestFlags::CommandletContext)bool FAutoRTFMHttpRequestSafeToDelete::RunTest(const FString & Parameters)
```

AST · строки 435–467

```
437 Объявляет — FHttpTestModule Module;
440 Вызывает AutoRTFM::Testing::Commit([&] { TSharedPtr<IHttpRequest> HttpRequest = Module.CreateRequest(); HttpRequest->SetURL(TEXT("https://www.unrealengine.com/")); HttpRequest = nullptr; })
448 Вызывает AutoRTFM::Transact([&] { TSharedPtr<IHttpRequest> HttpRequest = Module.CreateRequest(); HttpRequest->SetURL(TEXT("https://www.unrealengine.com/")); HttpRequest = nullptr; AutoRTFM::AbortTransaction(); })
458 Объявляет — TSharedPtr<IHttpRequest> OuterRequest;
459 Вызывает AutoRTFM::Testing::Commit([&] { OuterRequest = Module.CreateRequest(); OuterRequest->SetURL(TEXT("https://www.unrealengine.com/")); })
464 Записывает в OuterRequest значение nullptr
466 Возвращает true
```

<a id="sym-1356313"></a>

## FAutoRTFMHttpRequestSafeToDelete::RunTest::__anon948018463302

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 441 · function

```
FAutoRTFMHttpRequestSafeToDelete::RunTest::__anon948018463302
```

Лямбда AST · строки 441–445

```
440 Захват лямбды — [&]
442 Объявляет — TSharedPtr<IHttpRequest> HttpRequest = Module.CreateRequest();
443 Вызывает HttpRequest->SetURL(TEXT("https://www.unrealengine.com/"))
444 Записывает в HttpRequest значение nullptr
```

<a id="sym-1356314"></a>

## FAutoRTFMHttpRequestSafeToDelete::RunTest::__anon948018463402

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 449 · function

```
FAutoRTFMHttpRequestSafeToDelete::RunTest::__anon948018463402
```

Лямбда AST · строки 449–454

```
448 Захват лямбды — [&]
450 Объявляет — TSharedPtr<IHttpRequest> HttpRequest = Module.CreateRequest();
451 Вызывает HttpRequest->SetURL(TEXT("https://www.unrealengine.com/"))
452 Записывает в HttpRequest значение nullptr
453 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356315"></a>

## FAutoRTFMHttpRequestSafeToDelete::RunTest::__anon948018463502

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMHttpModuleTests.cpp, строка 460 · function

```
FAutoRTFMHttpRequestSafeToDelete::RunTest::__anon948018463502
```

Лямбда AST · строки 460–463

```
459 Захват лямбды — [&]
461 Записывает в OuterRequest значение Module.CreateRequest()
462 Вызывает OuterRequest->SetURL(TEXT("https://www.unrealengine.com/"))
```

<a id="sym-1356316"></a>

## FAutoRTFMLargeMemoryDataTest::RunTest

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMLargeMemoryDataTest.cpp, строка 11 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAutoRTFMLargeMemoryDataTest,"AutoRTFM + FPooledLargeMemoryData",EAutomationTestFlags::EngineFilter|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ServerContext|EAutomationTestFlags::CommandletContext)bool FAutoRTFMLargeMemoryDataTest::RunTest(const FString & Parameters)
```

AST · строки 11–39

```
13 Если (!AutoRTFM::ForTheRuntime::IsAutoRTFMRuntimeEnabled())
15   Вызывает ExecutionInfo.AddEvent(FAutomationEvent(EAutomationEventType::Info, TEXT("SKIPPED 'FAutoRTFMLargeMemoryDataTest' test. AutoRTFM disabled.")))
16   Возвращает true
19 Вызывает AutoRTFM::Transact([&] { FPooledLargeMemoryData Data; })
24 Вызывает AutoRTFM::Transact([&] { FPooledLargeMemoryData Data; AutoRTFM::AbortTransaction(); })
30 Вызывает AutoRTFM::Transact([&] { { FPooledLargeMemoryData Data; } AutoRTFM::AbortTransaction(); })
38 Возвращает true
```

<a id="sym-1356317"></a>

## FAutoRTFMLargeMemoryDataTest::RunTest::__anonb8599ecb0102

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMLargeMemoryDataTest.cpp, строка 20 · function

```
FAutoRTFMLargeMemoryDataTest::RunTest::__anonb8599ecb0102
```

Лямбда AST · строки 20–22

```
19 Захват лямбды — [&]
21 Объявляет — FPooledLargeMemoryData Data;
```

<a id="sym-1356318"></a>

## FAutoRTFMLargeMemoryDataTest::RunTest::__anonb8599ecb0202

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMLargeMemoryDataTest.cpp, строка 25 · function

```
FAutoRTFMLargeMemoryDataTest::RunTest::__anonb8599ecb0202
```

Лямбда AST · строки 25–28

```
24 Захват лямбды — [&]
26 Объявляет — FPooledLargeMemoryData Data;
27 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356319"></a>

## FAutoRTFMLargeMemoryDataTest::RunTest::__anonb8599ecb0302

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMLargeMemoryDataTest.cpp, строка 31 · function

```
FAutoRTFMLargeMemoryDataTest::RunTest::__anonb8599ecb0302
```

Лямбда AST · строки 31–36

```
30 Захват лямбды — [&]
33 Объявляет — FPooledLargeMemoryData Data;
35 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356320"></a>

## FAutoRTFMNetDriverTests::RunTest

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMNetDriverTest.cpp, строка 12 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAutoRTFMNetDriverTests,"AutoRTFM + FTraceFilter",EAutomationTestFlags::EngineFilter|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ServerContext|EAutomationTestFlags::CommandletContext)bool FAutoRTFMNetDriverTests::RunTest(const FString & Parameters)
```

AST · строки 12–52

```
14 Если (!AutoRTFM::ForTheRuntime::IsAutoRTFMRuntimeEnabled())
16   Вызывает ExecutionInfo.AddEvent(FAutomationEvent(EAutomationEventType::Info, TEXT("SKIPPED 'FAutoRTFMNetDriverTests' test. AutoRTFM disabled.")))
17   Возвращает true
20 Объявляет — UNetDriver* const Driver = NewObject<UDemoNetDriver>();
22 Объявляет — UNetConnection* const Connection = NewObject<UDemoNetConnection>();
23 Записывает в Connection->Driver значение Driver
24 Вызывает Driver->AddClientConnection(Connection)
26 Объявляет — UActorChannel* const ActorChannel = NewObject<UActorChannel>();
27 Записывает в ActorChannel->OpenedLocally значение true
28 Записывает в ActorChannel->Connection значение Connection
29 Вызывает Connection->Channels.Add(ActorChannel)
30 Вызывает Connection->OpenChannels.Add(ActorChannel)
32 Объявляет — FString Description;
34 Объявляет — AutoRTFM::ETransactionResult Result = AutoRTFM::Transact([&] { Description = ActorChannel->Describe(); AutoRTFM::AbortTransaction(); });
40 Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::AbortedByRequest == Result)
41 Вызывает TestTrueExpr(Description.IsEmpty())
43 Записывает в Result значение AutoRTFM::Transact([&] { Description = ActorChannel->Describe(); })
48 Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::Committed == Result)
49 Вызывает TestFalseExpr(Description.IsEmpty())
51 Возвращает true
```

<a id="sym-1356321"></a>

## FAutoRTFMNetDriverTests::RunTest::__anon4f97bf200102

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMNetDriverTest.cpp, строка 35 · function

```
FAutoRTFMNetDriverTests::RunTest::__anon4f97bf200102
```

Лямбда AST · строки 35–38

```
34 Захват лямбды — [&]
36 Записывает в Description значение ActorChannel->Describe()
37 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356322"></a>

## FAutoRTFMNetDriverTests::RunTest::__anon4f97bf200202

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMNetDriverTest.cpp, строка 44 · function

```
FAutoRTFMNetDriverTests::RunTest::__anon4f97bf200202
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — [&]
45 Записывает в Description значение ActorChannel->Describe()
```

<a id="sym-1356323"></a>

## FAutoRTFMNetProfilerTests::RunTest

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMNetworkProfilerTests.cpp, строка 17 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAutoRTFMNetProfilerTests,"AutoRTFM + FNetworkProfiler",EAutomationTestFlags::EngineFilter|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ServerContext|EAutomationTestFlags::CommandletContext)bool FAutoRTFMNetProfilerTests::RunTest(const FString & Parameters)
```

AST · строки 17–96

```
19 Если (!AutoRTFM::ForTheRuntime::IsAutoRTFMRuntimeEnabled())
21   Вызывает ExecutionInfo.AddEvent(FAutomationEvent(EAutomationEventType::Info, TEXT("SKIPPED 'FAutoRTFMNetProfilerTests' test. AutoRTFM disabled.")))
22   Возвращает true
25 Объявляет — UNetDriver* const Driver = NewObject<UDemoNetDriver>();
27 Объявляет — UNetConnection* const Connection = NewObject<UDemoNetConnection>();
28 Записывает в Connection->Driver значение Driver
29 Вызывает Driver->AddClientConnection(Connection)
31 Объявляет — UActorChannel* const ActorChannel = NewObject<UActorChannel>();
32 Записывает в ActorChannel->OpenedLocally значение true
33 Записывает в ActorChannel->Connection значение Connection
34 Вызывает Connection->Channels.Add(ActorChannel)
35 Вызывает Connection->OpenChannels.Add(ActorChannel)
37 Объявляет — AAutoRTFMTestActor* const Actor = NewObject<AAutoRTFMTestActor>();
39 Объявляет — FProperty* const Property = AAutoRTFMTestActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(AAutoRTFMTestActor, MyProperty));
41 Объявляет — FNetworkProfiler Profiler;
42 Вызывает Profiler.EnableTracking(/* bShouldEnableTracking */ true)
43 Вызывает Profiler.TrackSessionChange(/* bShouldContinueTracking */ true, FURL(TEXT("FAutoRTFMNetProfilerTests")))
45 Вызывает AutoRTFM::Testing::Commit([&] { Profiler.TrackWritePropertyHandle(16, Connection); })
49 Вызывает AutoRTFM::Testing::Abort([&] { Profiler.TrackWritePropertyHandle(16, Connection); AutoRTFM::AbortTransaction(); })
55 Вызывает AutoRTFM::Testing::Commit([&] { Profiler.TrackWritePropertyHeader(Property, 16, Connection); })
59 Вызывает AutoRTFM::Testing::Abort([&] { Profiler.TrackWritePropertyHeader(Property, 16, Connection); AutoRTFM::AbortTransaction(); })
65 Вызывает AutoRTFM::Testing::Commit([&] { Profiler.TrackReplicateProperty(Property, 16, Connection); })
69 Вызывает AutoRTFM::Testing::Abort([&] { Profiler.TrackReplicateProperty(Property, 16, Connection); AutoRTFM::AbortTransaction(); })
75 Вызывает AutoRTFM::Testing::Commit([&] { Profiler.TrackBeginContentBlock(Actor, 16, Connection); })
79 Вызывает AutoRTFM::Testing::Abort([&] { Profiler.TrackBeginContentBlock(Actor, 16, Connection); AutoRTFM::AbortTransaction(); })
85 Вызывает AutoRTFM::Testing::Commit([&] { Profiler.TrackEndContentBlock(Actor, 16, Connection); })
89 Вызывает AutoRTFM::Testing::Abort([&] { Profiler.TrackEndContentBlock(Actor, 16, Connection); AutoRTFM::AbortTransaction(); })
95 Возвращает true
```

<a id="sym-1356324"></a>

## FAutoRTFMNetProfilerTests::RunTest::__anond48c848d0102

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMNetworkProfilerTests.cpp, строка 46 · function

```
FAutoRTFMNetProfilerTests::RunTest::__anond48c848d0102
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — [&]
47 Вызывает Profiler.TrackWritePropertyHandle(16, Connection)
```

<a id="sym-1356325"></a>

## FAutoRTFMNetProfilerTests::RunTest::__anond48c848d0202

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMNetworkProfilerTests.cpp, строка 50 · function

```
FAutoRTFMNetProfilerTests::RunTest::__anond48c848d0202
```

Лямбда AST · строки 50–53

```
49 Захват лямбды — [&]
51 Вызывает Profiler.TrackWritePropertyHandle(16, Connection)
52 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356326"></a>

## FAutoRTFMNetProfilerTests::RunTest::__anond48c848d0302

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMNetworkProfilerTests.cpp, строка 56 · function

```
FAutoRTFMNetProfilerTests::RunTest::__anond48c848d0302
```

Лямбда AST · строки 56–58

```
55 Захват лямбды — [&]
57 Вызывает Profiler.TrackWritePropertyHeader(Property, 16, Connection)
```

<a id="sym-1356327"></a>

## FAutoRTFMNetProfilerTests::RunTest::__anond48c848d0402

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMNetworkProfilerTests.cpp, строка 60 · function

```
FAutoRTFMNetProfilerTests::RunTest::__anond48c848d0402
```

Лямбда AST · строки 60–63

```
59 Захват лямбды — [&]
61 Вызывает Profiler.TrackWritePropertyHeader(Property, 16, Connection)
62 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356328"></a>

## FAutoRTFMNetProfilerTests::RunTest::__anond48c848d0502

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMNetworkProfilerTests.cpp, строка 66 · function

```
FAutoRTFMNetProfilerTests::RunTest::__anond48c848d0502
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — [&]
67 Вызывает Profiler.TrackReplicateProperty(Property, 16, Connection)
```

<a id="sym-1356329"></a>

## FAutoRTFMNetProfilerTests::RunTest::__anond48c848d0602

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMNetworkProfilerTests.cpp, строка 70 · function

```
FAutoRTFMNetProfilerTests::RunTest::__anond48c848d0602
```

Лямбда AST · строки 70–73

```
69 Захват лямбды — [&]
71 Вызывает Profiler.TrackReplicateProperty(Property, 16, Connection)
72 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356330"></a>

## FAutoRTFMNetProfilerTests::RunTest::__anond48c848d0702

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMNetworkProfilerTests.cpp, строка 76 · function

```
FAutoRTFMNetProfilerTests::RunTest::__anond48c848d0702
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — [&]
77 Вызывает Profiler.TrackBeginContentBlock(Actor, 16, Connection)
```

<a id="sym-1356331"></a>

## FAutoRTFMNetProfilerTests::RunTest::__anond48c848d0802

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMNetworkProfilerTests.cpp, строка 80 · function

```
FAutoRTFMNetProfilerTests::RunTest::__anond48c848d0802
```

Лямбда AST · строки 80–83

```
79 Захват лямбды — [&]
81 Вызывает Profiler.TrackBeginContentBlock(Actor, 16, Connection)
82 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356332"></a>

## FAutoRTFMNetProfilerTests::RunTest::__anond48c848d0902

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMNetworkProfilerTests.cpp, строка 86 · function

```
FAutoRTFMNetProfilerTests::RunTest::__anond48c848d0902
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — [&]
87 Вызывает Profiler.TrackEndContentBlock(Actor, 16, Connection)
```

<a id="sym-1356333"></a>

## FAutoRTFMNetProfilerTests::RunTest::__anond48c848d0a02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMNetworkProfilerTests.cpp, строка 90 · function

```
FAutoRTFMNetProfilerTests::RunTest::__anond48c848d0a02
```

Лямбда AST · строки 90–93

```
89 Захват лямбды — [&]
91 Вызывает Profiler.TrackEndContentBlock(Actor, 16, Connection)
92 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356334"></a>

## UAutoRTFMTestChildActorComponent::ForceActorClass

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTestChildActorComponent.h, строка 14 · function

```
void UAutoRTFMTestChildActorComponent::ForceActorClass(UClass * const Class)
```

Передаёт управление SetChildActorClass с аргументами Class. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает SetChildActorClass(Class)
```

<a id="sym-1356335"></a>

## UAutoRTFMTestObject::UAutoRTFMTestObject

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTestObject.h, строка 13 · function

```
UAutoRTFMTestObject::UAutoRTFMTestObject(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 13–23

```
13 Инициализирует — : Value(42)
15 Объявляет — UObject* const Obj = ObjectInitializer.GetObj();
16 Объявляет — UObject* const Outer = Obj->GetOuter();
18 Если (Outer->IsA<UAutoRTFMTestObject>())
20   Объявляет — UAutoRTFMTestObject* const OuterAsType = static_cast<UAutoRTFMTestObject*>(Outer);
21   Обновляет OuterAsType->Value операцией += с 13
```

<a id="sym-1356336"></a>

## UAutoRTFMTestObject::OnComponentPhysicsStateChanged

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTestObject.h, строка 30 · function

```
void UAutoRTFMTestObject::OnComponentPhysicsStateChanged(UPrimitiveComponent * ChangedComponent,EComponentPhysicsStateChange StateChange)
```

Выполняет присваивание bHitOnComponentPhysicsStateChanged из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–33

```
32 Записывает в bHitOnComponentPhysicsStateChanged значение true
```

<a id="sym-1356337"></a>

## UAutoRTFMTestObject::SetValueTo100

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTestObject.h, строка 35 · function

```
void UAutoRTFMTestObject::SetValueTo100()
```

Выполняет присваивание Value из 100. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в Value значение 100
```

<a id="sym-1356338"></a>

## UAutoRTFMTestPrimitiveComponent::GetBodySetup

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTestPrimitiveComponent.h, строка 21 · function

```
UBodySetup * UAutoRTFMTestPrimitiveComponent::GetBodySetup()
```

AST · строки 21–21

```
21 Возвращает BodySetup
```

<a id="sym-1356339"></a>

## AutoRTFM::Testing::AssertionFailure

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTestingAssertionFailure.cpp, строка 8 · function

```
void AutoRTFM::Testing::AssertionFailure(const char * Expression,const char * File,int Line)
```

Передаёт управление FDebug::AssertFailed с аргументами Expression, File, Line. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 8–11

```
10 Вызывает FDebug::AssertFailed(Expression, File, Line)
```

<a id="sym-1356340"></a>

## FMyTickableGameObject::Tick

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTickableTests.cpp, строка 13 · function

```
void FMyTickableGameObject::Tick(float)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-1356341"></a>

## FMyTickableGameObject::GetStatId

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTickableTests.cpp, строка 14 · function

```
TStatId FMyTickableGameObject::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает TStatId()
```

<a id="sym-1356342"></a>

## SetTickableTickType

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTickableTests.cpp, строка 18 · prototype

```
Tickable. SetTickableTickType(ETickableTickType::Always)
```

Реализация для этой записи пока не установлена.

<a id="sym-1356343"></a>

## FAutoRTFMTickerTest::RunTest

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTickerTest.cpp, строка 15 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAutoRTFMTickerTest,"AutoRTFM + FTSTicker",EAutomationTestFlags::EngineFilter|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ServerContext|EAutomationTestFlags::CommandletContext)bool FAutoRTFMTickerTest::RunTest(const FString & Parameters)
```

AST · строки 15–160

```
17 Если (!AutoRTFM::ForTheRuntime::IsAutoRTFMRuntimeEnabled())
19   Вызывает ExecutionInfo.AddEvent(FAutomationEvent(EAutomationEventType::Info, TEXT("SKIPPED 'FAutoRTFMTickerTest' test. AutoRTFM disabled.")))
20   Возвращает true
23 Объявляет — FTSTicker& Ticker = FTSTicker::GetCoreTicker();
26 Объявляет — std::vector<float> CallbackEvents;
27 Объявляет — auto Delegate = [&](float DeltaTime) { AutoRTFM::Open([&]{ CallbackEvents.push_back(DeltaTime); }); return /* reschedule? */ false; };
33 Объявляет — auto Section = [&](const TCHAR* Name, auto&& Test) { bool Result = Test(); CallbackEvents.clear(); Ticker.Reset(); if (!Result) { AddError(FString::Printf(TEXT("In section '%s'."), Name), 1); } };
44 Вызывает Section(TEXT("Basic assumptions"), [&] { Section(TEXT("Explicit remove"), [&] { auto Handle = Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate); FTSTicker::RemoveTicker(Handle); Ticker.Tick(1.0f); CHECK_EQ(CallbackEvents, {}); return true; }); Section(TEXT("One-shot self removal"), [&] { Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate); Ticker.Tick(1.0f); CHECK_EQ(CallbackEvents, {1.0f}); Ticker.Tick(2.0f); CHECK_EQ(CallbackEvents, {1.0f}); // Doesn't repeat. return true; }); return true; })
66 Вызывает Section(TEXT("Transact(AddTicker), Tick"), [&] { AutoRTFM::Transact([&] { Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate); }); Ticker.Tick(1.0f); CHECK_EQ(CallbackEvents, {1.0f}); return true; })
77 Вызывает Section(TEXT("Transact(AddTicker, Abort), Tick"), [&] { AutoRTFM::Transact([&] { Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate); AutoRTFM::AbortTransaction(); }); Ticker.Tick(1.0f); CHECK_EQ(CallbackEvents, {}); return true; })
89 Вызывает Section(TEXT("Transact(AddTicker, RemoveTicker), Tick"), [&] { AutoRTFM::Transact([&] { FTSTicker::FDelegateHandle Handle = Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate); FTSTicker::RemoveTicker(Handle); }); Ticker.Tick(1.0f); CHECK_EQ(CallbackEvents, {}); return true; })
101 Вызывает Section(TEXT("Transact(AddTicker, RemoveTicker, Abort), Tick"), [&] { AutoRTFM::Transact([&] { FTSTicker::FDelegateHandle Handle = Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate); FTSTicker::RemoveTicker(Handle); AutoRTFM::AbortTransaction(); }); Ticker.Tick(1.0f); CHECK_EQ(CallbackEvents, {}); return true; })
114 Вызывает Section(TEXT("Transact(AddTicker, Abort), Transact(AddTicker), Tick"), [&] { AutoRTFM::Transact([&] { Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate); AutoRTFM::AbortTransaction(); }); AutoRTFM::Transact([&] { Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate); }); Ticker.Tick(1.0f); CHECK_EQ(CallbackEvents, {1.0f}); return true; })
130 Вызывает Section(TEXT("AddTicker, Transact(RemoveTicker), Tick"), [&] { FTSTicker::FDelegateHandle Handle = Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate); AutoRTFM::Transact([&] { FTSTicker::RemoveTicker(Handle); }); Ticker.Tick(1.0f); CHECK_EQ(CallbackEvents, {}); return true; })
144 Вызывает Section(TEXT("AddTicker, Transact(RemoveTicker, Abort), Tick"), [&] { FTSTicker::FDelegateHandle Handle = Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate); AutoRTFM::Transact([&] { FTSTicker::RemoveTicker(Handle); AutoRTFM::AbortTransaction(); }); Ticker.Tick(1.0f); CHECK_EQ(CallbackEvents, {1.0f}); return true; })
159 Возвращает true
```

<a id="sym-1356344"></a>

## FAutoRTFMTickerTest::RunTest::__anon3381a18f0102

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTickerTest.cpp, строка 28 · function

```
FAutoRTFMTickerTest::RunTest::__anon3381a18f0102(float DeltaTime)
```

Лямбда AST · строки 28–31

```
27 Захват лямбды — [&]
29 Вызывает AutoRTFM::Open([&]{ CallbackEvents.push_back(DeltaTime); })
30 Возвращает /* reschedule? */ false
```

<a id="sym-1356345"></a>

## FAutoRTFMTickerTest::RunTest::__anon3381a18f0102::__anon3381a18f0202

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTickerTest.cpp, строка 29 · function

```
FAutoRTFMTickerTest::RunTest::__anon3381a18f0102::__anon3381a18f0202
```

Лямбда AST · строки 29–29

```
29 Захват лямбды — [&]
29 Вызывает CallbackEvents.push_back(DeltaTime)
```

<a id="sym-1356346"></a>

## FAutoRTFMTickerTest::RunTest::__anon3381a18f0302

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTickerTest.cpp, строка 34 · function

```
FAutoRTFMTickerTest::RunTest::__anon3381a18f0302(const TCHAR* Name, auto&& Test)
```

Лямбда AST · строки 34–42

```
33 Захват лямбды — [&]
35 Объявляет — bool Result = Test();
36 Вызывает CallbackEvents.clear()
37 Вызывает Ticker.Reset()
38 Если (!Result)
40   Вызывает AddError(FString::Printf(TEXT("In section '%s'."), Name), 1)
```

<a id="sym-1356347"></a>

## FAutoRTFMTickerTest::RunTest::__anon3381a18f0402

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTickerTest.cpp, строка 45 · function

```
FAutoRTFMTickerTest::RunTest::__anon3381a18f0402
```

Лямбда AST · строки 45–64

```
44 Захват лямбды — [&]
46 Вызывает Section(TEXT("Explicit remove"), [&] { auto Handle = Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate); FTSTicker::RemoveTicker(Handle); Ticker.Tick(1.0f); CHECK_EQ(CallbackEvents, {}); return true; })
54 Вызывает Section(TEXT("One-shot self removal"), [&] { Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate); Ticker.Tick(1.0f); CHECK_EQ(CallbackEvents, {1.0f}); Ticker.Tick(2.0f); CHECK_EQ(CallbackEvents, {1.0f}); // Doesn't repeat. return true; })
63 Возвращает true
```

<a id="sym-1356348"></a>

## FAutoRTFMTickerTest::RunTest::__anon3381a18f0402::__anon3381a18f0502

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTickerTest.cpp, строка 47 · function

```
FAutoRTFMTickerTest::RunTest::__anon3381a18f0402::__anon3381a18f0502
```

Лямбда AST · строки 47–53

```
46 Захват лямбды — [&]
48 Объявляет — auto Handle = Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate);
49 Вызывает FTSTicker::RemoveTicker(Handle)
50 Вызывает Ticker.Tick(1.0f)
51 Вызывает CHECK_EQ(CallbackEvents, {})
52 Возвращает true
```

<a id="sym-1356349"></a>

## FAutoRTFMTickerTest::RunTest::__anon3381a18f0402::__anon3381a18f0602

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTickerTest.cpp, строка 55 · function

```
FAutoRTFMTickerTest::RunTest::__anon3381a18f0402::__anon3381a18f0602
```

Лямбда AST · строки 55–62

```
54 Захват лямбды — [&]
56 Вызывает Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate)
57 Вызывает Ticker.Tick(1.0f)
58 Вызывает CHECK_EQ(CallbackEvents, {1.0f})
59 Вызывает Ticker.Tick(2.0f)
60 Вызывает CHECK_EQ(CallbackEvents, {1.0f})
61 Возвращает true
```

<a id="sym-1356350"></a>

## FAutoRTFMTickerTest::RunTest::__anon3381a18f0702

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTickerTest.cpp, строка 67 · function

```
FAutoRTFMTickerTest::RunTest::__anon3381a18f0702
```

Лямбда AST · строки 67–75

```
66 Захват лямбды — [&]
68 Вызывает AutoRTFM::Transact([&] { Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate); })
72 Вызывает Ticker.Tick(1.0f)
73 Вызывает CHECK_EQ(CallbackEvents, {1.0f})
74 Возвращает true
```

<a id="sym-1356351"></a>

## FAutoRTFMTickerTest::RunTest::__anon3381a18f0702::__anon3381a18f0802

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTickerTest.cpp, строка 69 · function

```
FAutoRTFMTickerTest::RunTest::__anon3381a18f0702::__anon3381a18f0802
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [&]
70 Вызывает Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate)
```

<a id="sym-1356352"></a>

## FAutoRTFMTickerTest::RunTest::__anon3381a18f0902

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTickerTest.cpp, строка 78 · function

```
FAutoRTFMTickerTest::RunTest::__anon3381a18f0902
```

Лямбда AST · строки 78–87

```
77 Захват лямбды — [&]
79 Вызывает AutoRTFM::Transact([&] { Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate); AutoRTFM::AbortTransaction(); })
84 Вызывает Ticker.Tick(1.0f)
85 Вызывает CHECK_EQ(CallbackEvents, {})
86 Возвращает true
```

<a id="sym-1356353"></a>

## FAutoRTFMTickerTest::RunTest::__anon3381a18f0902::__anon3381a18f0a02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTickerTest.cpp, строка 80 · function

```
FAutoRTFMTickerTest::RunTest::__anon3381a18f0902::__anon3381a18f0a02
```

Лямбда AST · строки 80–83

```
79 Захват лямбды — [&]
81 Вызывает Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate)
82 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356354"></a>

## FAutoRTFMTickerTest::RunTest::__anon3381a18f0b02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTickerTest.cpp, строка 90 · function

```
FAutoRTFMTickerTest::RunTest::__anon3381a18f0b02
```

Лямбда AST · строки 90–99

```
89 Захват лямбды — [&]
91 Вызывает AutoRTFM::Transact([&] { FTSTicker::FDelegateHandle Handle = Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate); FTSTicker::RemoveTicker(Handle); })
96 Вызывает Ticker.Tick(1.0f)
97 Вызывает CHECK_EQ(CallbackEvents, {})
98 Возвращает true
```

<a id="sym-1356355"></a>

## FAutoRTFMTickerTest::RunTest::__anon3381a18f0b02::__anon3381a18f0c02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTickerTest.cpp, строка 92 · function

```
FAutoRTFMTickerTest::RunTest::__anon3381a18f0b02::__anon3381a18f0c02
```

Лямбда AST · строки 92–95

```
91 Захват лямбды — [&]
93 Объявляет — FTSTicker::FDelegateHandle Handle = Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate);
94 Вызывает FTSTicker::RemoveTicker(Handle)
```

<a id="sym-1356356"></a>

## FAutoRTFMTickerTest::RunTest::__anon3381a18f0d02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTickerTest.cpp, строка 102 · function

```
FAutoRTFMTickerTest::RunTest::__anon3381a18f0d02
```

Лямбда AST · строки 102–112

```
101 Захват лямбды — [&]
103 Вызывает AutoRTFM::Transact([&] { FTSTicker::FDelegateHandle Handle = Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate); FTSTicker::RemoveTicker(Handle); AutoRTFM::AbortTransaction(); })
109 Вызывает Ticker.Tick(1.0f)
110 Вызывает CHECK_EQ(CallbackEvents, {})
111 Возвращает true
```

<a id="sym-1356357"></a>

## FAutoRTFMTickerTest::RunTest::__anon3381a18f0d02::__anon3381a18f0e02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTickerTest.cpp, строка 104 · function

```
FAutoRTFMTickerTest::RunTest::__anon3381a18f0d02::__anon3381a18f0e02
```

Лямбда AST · строки 104–108

```
103 Захват лямбды — [&]
105 Объявляет — FTSTicker::FDelegateHandle Handle = Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate);
106 Вызывает FTSTicker::RemoveTicker(Handle)
107 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356358"></a>

## FAutoRTFMTickerTest::RunTest::__anon3381a18f0f02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTickerTest.cpp, строка 115 · function

```
FAutoRTFMTickerTest::RunTest::__anon3381a18f0f02
```

Лямбда AST · строки 115–128

```
114 Захват лямбды — [&]
116 Вызывает AutoRTFM::Transact([&] { Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate); AutoRTFM::AbortTransaction(); })
121 Вызывает AutoRTFM::Transact([&] { Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate); })
125 Вызывает Ticker.Tick(1.0f)
126 Вызывает CHECK_EQ(CallbackEvents, {1.0f})
127 Возвращает true
```

<a id="sym-1356359"></a>

## FAutoRTFMTickerTest::RunTest::__anon3381a18f0f02::__anon3381a18f1002

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTickerTest.cpp, строка 117 · function

```
FAutoRTFMTickerTest::RunTest::__anon3381a18f0f02::__anon3381a18f1002
```

Лямбда AST · строки 117–120

```
116 Захват лямбды — [&]
118 Вызывает Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate)
119 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356360"></a>

## FAutoRTFMTickerTest::RunTest::__anon3381a18f0f02::__anon3381a18f1102

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTickerTest.cpp, строка 122 · function

```
FAutoRTFMTickerTest::RunTest::__anon3381a18f0f02::__anon3381a18f1102
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — [&]
123 Вызывает Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate)
```

<a id="sym-1356361"></a>

## FAutoRTFMTickerTest::RunTest::__anon3381a18f1202

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTickerTest.cpp, строка 131 · function

```
FAutoRTFMTickerTest::RunTest::__anon3381a18f1202
```

Лямбда AST · строки 131–142

```
130 Захват лямбды — [&]
132 Объявляет — FTSTicker::FDelegateHandle Handle = Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate);
134 Вызывает AutoRTFM::Transact([&] { FTSTicker::RemoveTicker(Handle); })
139 Вызывает Ticker.Tick(1.0f)
140 Вызывает CHECK_EQ(CallbackEvents, {})
141 Возвращает true
```

<a id="sym-1356362"></a>

## FAutoRTFMTickerTest::RunTest::__anon3381a18f1202::__anon3381a18f1302

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTickerTest.cpp, строка 135 · function

```
FAutoRTFMTickerTest::RunTest::__anon3381a18f1202::__anon3381a18f1302
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — [&]
136 Вызывает FTSTicker::RemoveTicker(Handle)
```

<a id="sym-1356363"></a>

## FAutoRTFMTickerTest::RunTest::__anon3381a18f1402

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTickerTest.cpp, строка 145 · function

```
FAutoRTFMTickerTest::RunTest::__anon3381a18f1402
```

Лямбда AST · строки 145–157

```
144 Захват лямбды — [&]
146 Объявляет — FTSTicker::FDelegateHandle Handle = Ticker.AddTicker(TEXT(""), /* Delay */ 0.1f, Delegate);
148 Вызывает AutoRTFM::Transact([&] { FTSTicker::RemoveTicker(Handle); AutoRTFM::AbortTransaction(); })
154 Вызывает Ticker.Tick(1.0f)
155 Вызывает CHECK_EQ(CallbackEvents, {1.0f})
156 Возвращает true
```

<a id="sym-1356364"></a>

## FAutoRTFMTickerTest::RunTest::__anon3381a18f1402::__anon3381a18f1502

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTickerTest.cpp, строка 149 · function

```
FAutoRTFMTickerTest::RunTest::__anon3381a18f1402::__anon3381a18f1502
```

Лямбда AST · строки 149–152

```
148 Захват лямбды — [&]
150 Вызывает FTSTicker::RemoveTicker(Handle)
151 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356365"></a>

## FAutoRTFMTimerManagerTest::RunTest

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 16 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAutoRTFMTimerManagerTest,"AutoRTFM + FTimerManager",EAutomationTestFlags::EngineFilter|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ServerContext|EAutomationTestFlags::CommandletContext)bool FAutoRTFMTimerManagerTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 16–1183

```
18 Если (!AutoRTFM::ForTheRuntime::IsAutoRTFMRuntimeEnabled())
20   Вызывает ExecutionInfo.AddEvent(FAutomationEvent(EAutomationEventType::Info, TEXT("SKIPPED 'FAutoRTFMTimerManagerTest' test. AutoRTFM disabled.")))
21   Возвращает true
24 Объявляет — auto Section = [&](const TCHAR* Name, auto&& Test) { { FTimerManager TimerManager; TimerManager.Tick(0); if (!Test(TimerManager)) { AddError(FString::Printf(TEXT("In section '%s' (HasBeenTickedThisFrame: true)."), Name), 1); } } { FTimerManager TimerManager; TimerManager.Tick(0); GFrameCounter++; if (!Test(TimerManager)) { AddError(FString::Printf(TEXT("In section '%s' (HasBeenTickedThisFrame: false)."), Name), 1); } } };
45 Объявляет — auto Tick = [&](FTimerManager& TimerManager) { // Simulate two frames to ensure that pending timers are activated and triggered. for (int I = 0; I < 2; I++) { GFrameCounter++; TimerManager.Tick(1.5f); } };
56 Объявляет — auto ClearTimer = [&] AUTORTFM_ENABLE (FTimerManager& TimerManager, FTimerHandle TimerHandle) { TimerManager.ClearTimer(TimerHandle); };
61 Вложенное определение — struct AUTORTFM_ENABLE FTimer
76 Операция — ;
78 Вызывает Section(TEXT("Transact(SetTimer), Tick"), [&] (FTimerManager& TimerManager) { constexpr size_t NumTimers = 16; FTimer Timers[NumTimers]{}; AutoRTFM::Testing::Commit([&] { for (FTimer& Timer : Timers) { TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); } }); Tick(TimerManager); for (FTimer& Timer : Timers) { check(Timer.bCalled); check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f); } return true; })
106 Вызывает Section(TEXT("Transact(SetTimer, Abort), Tick"), [&] (FTimerManager& TimerManager) { constexpr size_t NumTimers = 16; FTimer Timers[NumTimers]{}; AutoRTFM::Testing::Abort([&] { for (FTimer& Timer : Timers) { TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); } AutoRTFM::AbortTransaction(); }); Tick(TimerManager); for (FTimer& Timer : Timers) { check(!Timer.bCalled); check(!TimerManager.IsTimerActive(Timer.Handle)); } return true; })
134 Вызывает Section(TEXT("Tick, Transact(SetTimer, Abort), Tick"), [&] (FTimerManager& TimerManager) { constexpr size_t NumTimers = 16; FTimer Timers[NumTimers]{}; Tick(TimerManager); AutoRTFM::Testing::Abort([&] { for (FTimer& Timer : Timers) { TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); } AutoRTFM::AbortTransaction(); }); Tick(TimerManager); for (FTimer& Timer : Timers) { check(!Timer.bCalled); check(!TimerManager.IsTimerActive(Timer.Handle)); } return true; })
164 Вызывает Section(TEXT("Transact(SetTimer, ClearTimer), Tick"), [&] (FTimerManager& TimerManager) { constexpr size_t NumTimers = 16; FTimer Timers[NumTimers]{}; AutoRTFM::Testing::Commit([&] { for (FTimer& Timer : Timers) { TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); ClearTimer(TimerManager, Timer.Handle); check(!TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f); } }); Tick(TimerManager); for (FTimer& Timer : Timers) { check(!Timer.bCalled); check(!TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f); } return true; })
197 Вызывает Section(TEXT("Transact(SetTimer, ClearTimer, Abort), Tick"), [&] (FTimerManager& TimerManager) { constexpr size_t NumTimers = 16; FTimer Timers[NumTimers]{}; AutoRTFM::Testing::Abort([&] { for (FTimer& Timer : Timers) { TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); ClearTimer(TimerManager, Timer.Handle); check(!TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f); } AutoRTFM::AbortTransaction(); }); Tick(TimerManager); for (FTimer& Timer : Timers) { check(!Timer.bCalled); check(!TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f); } return true; })
231 Вызывает Section(TEXT("Transact(SetTimer, Open(SetTimer)), Tick"), [&] (FTimerManager& TimerManager) { constexpr size_t NumOpenTimers = 16; FTimer OpenTimers[NumOpenTimers]; constexpr size_t NumClosedTimers = 16; FTimer ClosedTimers[NumClosedTimers]; AutoRTFM::Testing::Commit([&] { for (FTimer& ClosedTimer : ClosedTimers) { TimerManager.SetTimer(ClosedTimer.Handle, ClosedTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(ClosedTimer.Handle)); check(TimerManager.GetTimerRemaining(ClosedTimer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(ClosedTimer.Handle) == 0.0f); } AutoRTFM::Open([&] { for (FTimer& OpenTimer : OpenTimers) { TimerManager.SetTimer(OpenTimer.Handle, OpenTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(OpenTimer.Handle)); check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == 0.0f); } }); }); Tick(TimerManager); for (FTimer& ClosedTimer : ClosedTimers) { check(ClosedTimer.bCalled); check(TimerManager.GetTimerRemaining(ClosedTimer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(ClosedTimer.Handle) == -1.0f); } for (FTimer& OpenTimer : OpenTimers) { check(OpenTimer.bCalled); check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == -1.0f); } return true; })
279 Вызывает Section(TEXT("Transact(SetTimer, Open(SetTimer), Abort), Tick"), [&] (FTimerManager& TimerManager) { constexpr size_t NumOpenTimers = 16; FTimer OpenTimers[NumOpenTimers]; constexpr size_t NumClosedTimers = 16; FTimer ClosedTimers[NumClosedTimers]; AutoRTFM::Testing::Abort([&] { for (FTimer& ClosedTimer : ClosedTimers) { TimerManager.SetTimer(ClosedTimer.Handle, ClosedTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(ClosedTimer.Handle)); check(TimerManager.GetTimerRemaining(ClosedTimer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(ClosedTimer.Handle) == 0.0f); } AutoRTFM::Open([&] { for (FTimer& OpenTimer : OpenTimers) { TimerManager.SetTimer(OpenTimer.Handle, OpenTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(OpenTimer.Handle)); check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == 0.0f); } }); AutoRTFM::AbortTransaction(); }); Tick(TimerManager); for (FTimer& ClosedTimer : ClosedTimers) { check(!ClosedTimer.bCalled); check(TimerManager.GetTimerRemaining(ClosedTimer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(ClosedTimer.Handle) == -1.0f); } for (FTimer& OpenTimer : OpenTimers) { check(OpenTimer.bCalled); check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == -1.0f); } return true; })
329 Вызывает Section(TEXT("Transact(Open(SetTimer), SetTimer, Open(ClearTimer)), Tick"), [&] (FTimerManager& TimerManager) { constexpr size_t NumOpenTimers = 16; FTimer OpenTimers[NumOpenTimers]; constexpr size_t NumClosedTimers = 16; FTimer ClosedTimers[NumClosedTimers]; AutoRTFM::Testing::Commit([&] { AutoRTFM::Open([&] { for (FTimer& OpenTimer : OpenTimers) { TimerManager.SetTimer(OpenTimer.Handle, OpenTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(OpenTimer.Handle)); check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == 0.0f); } }); for (FTimer& ClosedTimer : ClosedTimers) { TimerManager.SetTimer(ClosedTimer.Handle, ClosedTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(ClosedTimer.Handle)); check(TimerManager.GetTimerRemaining(ClosedTimer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(ClosedTimer.Handle) == 0.0f); } AutoRTFM::Open([&] { for (FTimer& OpenTimer : OpenTimers) { check(TimerManager.IsTimerActive(OpenTimer.Handle)); ClearTimer(TimerManager, OpenTimer.Handle); check(!TimerManager.IsTimerActive(OpenTimer.Handle)); check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == -1.0f); } }); }); Tick(TimerManager); for (FTimer& OpenTimer : OpenTimers) { check(!OpenTimer.bCalled); check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == -1.0f); } for (FTimer& ClosedTimer : ClosedTimers) { check(ClosedTimer.bCalled); check(TimerManager.GetTimerRemaining(ClosedTimer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(ClosedTimer.Handle) == -1.0f); } return true; })
389 Вызывает Section(TEXT("Transact(Open(SetTimer), SetTimer, Open(ClearTimer), Abort), Tick"), [&] (FTimerManager& TimerManager) { constexpr size_t NumOpenTimers = 16; FTimer OpenTimers[NumOpenTimers]; constexpr size_t NumClosedTimers = 16; FTimer ClosedTimers[NumClosedTimers]; AutoRTFM::Testing::Abort([&] { AutoRTFM::Open([&] { for (FTimer& OpenTimer : OpenTimers) { TimerManager.SetTimer(OpenTimer.Handle, OpenTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(OpenTimer.Handle)); check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == 0.0f); } }); for (FTimer& ClosedTimer : ClosedTimers) { TimerManager.SetTimer(ClosedTimer.Handle, ClosedTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(ClosedTimer.Handle)); check(TimerManager.GetTimerRemaining(ClosedTimer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(ClosedTimer.Handle) == 0.0f); } AutoRTFM::Open([&] { for (FTimer& OpenTimer : OpenTimers) { check(TimerManager.IsTimerActive(OpenTimer.Handle)); ClearTimer(TimerManager, OpenTimer.Handle); check(!TimerManager.IsTimerActive(OpenTimer.Handle)); check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == -1.0f); } }); AutoRTFM::AbortTransaction(); }); Tick(TimerManager); for (FTimer& OpenTimer : OpenTimers) { check(!OpenTimer.bCalled); check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == -1.0f); } for (FTimer& ClosedTimer : ClosedTimers) { check(!ClosedTimer.bCalled); check(TimerManager.GetTimerRemaining(ClosedTimer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(ClosedTimer.Handle) == -1.0f); } return true; })
451 Вызывает Section(TEXT("SetTimer, Transact(ClearTimer), Tick"), [&] (FTimerManager& TimerManager) { constexpr size_t NumTimers = 16; FTimer Timers[NumTimers]{}; for (FTimer& Timer : Timers) { TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); } AutoRTFM::Testing::Commit([&] { for (size_t I = 0; I < NumTimers; I++) { if ((I & 1) == 0) { FTimer& Timer = Timers[I]; check(TimerManager.IsTimerActive(Timer.Handle)); ClearTimer(TimerManager, Timer.Handle); check(!TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f); } } }); Tick(TimerManager); for (size_t I = 0; I < NumTimers; I++) { FTimer& Timer = Timers[I]; bool const bCleared = (I & 1) == 0; check(Timer.bCalled == !bCleared); check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f); } return true; })
494 Вызывает Section(TEXT("SetTimer, Transact(ClearTimer, Abort), Tick"), [&] (FTimerManager& TimerManager) { constexpr size_t NumTimers = 16; FTimer Timers[NumTimers]{}; for (FTimer& Timer : Timers) { TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); } AutoRTFM::Testing::Abort([&] { for (size_t I = 0; I < NumTimers; I++) { FTimer& Timer = Timers[I]; ClearTimer(TimerManager, Timer.Handle); check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f); } AutoRTFM::AbortTransaction(); }); for (size_t I = 0; I < NumTimers; I++) { FTimer& Timer = Timers[I]; check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); } Tick(TimerManager); for (size_t I = 0; I < NumTimers; I++) { FTimer& Timer = Timers[I]; check(Timer.bCalled); check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f); } return true; })
539 Вызывает Section(TEXT("SetTimer, Transact(PauseTimer), Tick"), [&] (FTimerManager& TimerManager) { constexpr size_t NumTimers = 16; FTimer Timers[NumTimers]{}; for (FTimer& Timer : Timers) { TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); } AutoRTFM::Testing::Commit([&] { for (size_t I = 0; I < NumTimers; I++) { if ((I & 1) == 0) { FTimer& Timer = Timers[I]; check(!TimerManager.IsTimerPaused(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); TimerManager.PauseTimer(Timer.Handle); check(TimerManager.IsTimerPaused(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); } } }); Tick(TimerManager); for (size_t I = 0; I < NumTimers; I++) { FTimer& Timer = Timers[I]; bool const bPaused = (I & 1) == 0; check(Timer.bCalled == !bPaused); check(TimerManager.IsTimerPaused(Timer.Handle) == bPaused); check(TimerManager.GetTimerRemaining(Timer.Handle) == (bPaused ? 1.0f : -1.0f)); check(TimerManager.GetTimerElapsed(Timer.Handle) == (bPaused ? 0.0f : -1.0f)); } return true; })
585 Вызывает Section(TEXT("SetTimer, Transact(PauseTimer, Abort), Tick"), [&] (FTimerManager& TimerManager) { constexpr size_t NumTimers = 16; FTimer Timers[NumTimers]{}; for (FTimer& Timer : Timers) { TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); } AutoRTFM::Testing::Abort([&] { for (size_t I = 0; I < NumTimers; I++) { if ((I & 1) == 0) { FTimer& Timer = Timers[I]; TimerManager.PauseTimer(Timer.Handle); check(TimerManager.IsTimerPaused(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); } } AutoRTFM::AbortTransaction(); }); Tick(TimerManager); for (size_t I = 0; I < NumTimers; I++) { FTimer& Timer = Timers[I]; check(Timer.bCalled); check(!TimerManager.IsTimerPaused(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f); } return true; })
628 Вызывает Section(TEXT("SetTimer, PauseTimer, Transact(UnPauseTimer), Tick"), [&] (FTimerManager& TimerManager) { constexpr size_t NumTimers = 16; FTimer Timers[NumTimers]{}; for (FTimer& Timer : Timers) { TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); TimerManager.PauseTimer(Timer.Handle); check(TimerManager.IsTimerPaused(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); } AutoRTFM::Testing::Commit([&] { for (size_t I = 0; I < NumTimers; I++) { if ((I & 1) == 0) { FTimer& Timer = Timers[I]; check(TimerManager.IsTimerPaused(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); TimerManager.UnPauseTimer(Timer.Handle); check(!TimerManager.IsTimerPaused(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); } } }); Tick(TimerManager); for (size_t I = 0; I < NumTimers; I++) { FTimer& Timer = Timers[I]; bool const bPaused = (I & 1) != 0; check(Timer.bCalled == !bPaused); check(TimerManager.IsTimerPaused(Timer.Handle) == bPaused); check(TimerManager.GetTimerRemaining(Timer.Handle) == (bPaused ? 1.0f : -1.0f)); check(TimerManager.GetTimerElapsed(Timer.Handle) == (bPaused ? 0.0f : -1.0f)); } return true; })
678 Вызывает Section(TEXT("SetTimer, PauseTimer, Transact(UnPauseTimer, Abort), Tick"), [&] (FTimerManager& TimerManager) { constexpr size_t NumTimers = 16; FTimer Timers[NumTimers]{}; for (FTimer& Timer : Timers) { TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); TimerManager.PauseTimer(Timer.Handle); check(TimerManager.IsTimerPaused(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); } AutoRTFM::Testing::Abort([&] { for (size_t I = 0; I < NumTimers; I++) { if ((I & 1) == 0) { FTimer& Timer = Timers[I]; check(TimerManager.IsTimerPaused(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); TimerManager.UnPauseTimer(Timer.Handle); check(!TimerManager.IsTimerPaused(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); } } AutoRTFM::AbortTransaction(); }); Tick(TimerManager); for (size_t I = 0; I < NumTimers; I++) { FTimer& Timer = Timers[I]; check(!Timer.bCalled); check(TimerManager.IsTimerPaused(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); } return true; })
728 Вызывает Section(TEXT("Transact(SetTimer, ClearTimer, Open(SetTimer), Abort), Tick"), [&] (FTimerManager& TimerManager) { constexpr size_t NumTimers = 16; FTimer ClosedTimers[NumTimers]{}; FTimer OpenTimers[NumTimers]{}; AutoRTFM::Testing::Abort([&] { for (FTimer& Timer : ClosedTimers) { TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); } for (FTimer& Timer : ClosedTimers) { check(TimerManager.IsTimerActive(Timer.Handle)); ClearTimer(TimerManager, Timer.Handle); check(!TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f); } AutoRTFM::Open([&] { for (FTimer& Timer : OpenTimers) { TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); } }); AutoRTFM::AbortTransaction(); }); Tick(TimerManager); for (FTimer& Timer : ClosedTimers) { check(!Timer.bCalled); check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f); } for (FTimer& Timer : OpenTimers) { check(Timer.bCalled); check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f); } return true; })
784 Вызывает Section(TEXT("SetTimerForNextTick, Transact(ClearAllTimersForObject), Tick"), [&] (FTimerManager& TimerManager) { UAutoRTFMTestObject* Object = NewObject<UAutoRTFMTestObject>(); FTimerHandle TimerHandle = TimerManager.SetTimerForNextTick(Object, &UAutoRTFMTestObject::SetValueTo100); AutoRTFM::Testing::Commit([&] { TimerManager.ClearAllTimersForObject(Object); check(!TimerManager.IsTimerActive(TimerHandle)); }); Tick(TimerManager); check(Object->Value != 100); return true; })
802 Вызывает Section(TEXT("SetTimerForNextTick, Transact(ClearAllTimersForObject, Abort), Tick"), [&] (FTimerManager& TimerManager) { UAutoRTFMTestObject* Object = NewObject<UAutoRTFMTestObject>(); FTimerHandle TimerHandle = TimerManager.SetTimerForNextTick(Object, &UAutoRTFMTestObject::SetValueTo100); AutoRTFM::Testing::Abort([&] { TimerManager.ClearAllTimersForObject(Object); check(!TimerManager.IsTimerActive(TimerHandle)); AutoRTFM::AbortTransaction(); }); check(TimerManager.IsTimerActive(TimerHandle)); Tick(TimerManager); check(Object->Value == 100); return true; })
822 Вызывает Section(TEXT("Transact(SetTimerForNextTick, ClearAllTimersForObject), Tick"), [&] (FTimerManager& TimerManager) { UAutoRTFMTestObject* Object = NewObject<UAutoRTFMTestObject>(); AutoRTFM::Testing::Commit([&] { FTimerHandle TimerHandle = TimerManager.SetTimerForNextTick(Object, &UAutoRTFMTestObject::SetValueTo100); TimerManager.ClearAllTimersForObject(Object); }); Tick(TimerManager); check(Object->Value != 100); return true; })
840 Вызывает Section(TEXT("Transact(SetTimerForNextTick, ClearAllTimersForObject, Abort), Tick"), [&] (FTimerManager& TimerManager) { UAutoRTFMTestObject* Object = NewObject<UAutoRTFMTestObject>(); AutoRTFM::Testing::Abort([&] { FTimerHandle TimerHandle = TimerManager.SetTimerForNextTick(Object, &UAutoRTFMTestObject::SetValueTo100); TimerManager.ClearAllTimersForObject(Object); AutoRTFM::AbortTransaction(); }); Tick(TimerManager); check(Object->Value != 100); return true; })
860 Вызывает Section(TEXT("Transact(SetTimer, ClearTimer, ClearTimer, Abort)"), [&] (FTimerManager& TimerManager) { FTimer Timer{}; AutoRTFM::Testing::Abort([&] { TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); ClearTimer(TimerManager, Timer.Handle); ClearTimer(TimerManager, Timer.Handle); AutoRTFM::AbortTransaction(); }); return true; })
878 Вызывает Section(TEXT("SetTimerForNextTick, ClearTimer, Tick, SetTimerForNextTick, Transact(ClearTimer, Abort)"), [&] (FTimerManager& TimerManager) { FTimerHandle HandleA = TimerManager.SetTimerForNextTick([]{}); ClearTimer(TimerManager, HandleA); Tick(TimerManager); // As the timer with HandleA was cleared and then ticked, the FTimerHandle.Timers slot // that contained it should now be vacant. Creating a new timer should reuse that slot. FTimerHandle HandleB = TimerManager.SetTimerForNextTick([]{}); // HandleA and HandleB now share the same slot index, but have different serials. AutoRTFM::Testing::Abort([&] { // Attempting to reuse the dead handle should be a no-op. TimerManager.SetTimer(HandleA, []{}, /* InRate */ 1.0f, FTimerManagerTimerParameters{}); AutoRTFM::AbortTransaction(); }); return true; })
903 Вызывает Section(TEXT("Transact(SetTimer, ClearTimer, PauseTimer, Abort)"), [&] (FTimerManager& TimerManager) { FTimer Timer{}; AutoRTFM::Testing::Abort([&] { TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); ClearTimer(TimerManager, Timer.Handle); TimerManager.PauseTimer(Timer.Handle); AutoRTFM::AbortTransaction(); }); return true; })
921 Вызывает Section(TEXT("Transact(SetTimerForNextTick, ClearTimer, ClearTimer, Abort)"), [&] (FTimerManager& TimerManager) { FTimer Timer{}; AutoRTFM::Testing::Abort([&] { Timer.Handle = TimerManager.SetTimerForNextTick(Timer.Callback()); ClearTimer(TimerManager, Timer.Handle); ClearTimer(TimerManager, Timer.Handle); AutoRTFM::AbortTransaction(); }); return true; })
939 Вызывает Section(TEXT("Transact(SetTimerForNextTick, ClearTimer, PauseTimer, Abort)"), [&] (FTimerManager& TimerManager) { FTimer Timer{}; AutoRTFM::Testing::Abort([&] { Timer.Handle = TimerManager.SetTimerForNextTick(Timer.Callback()); ClearTimer(TimerManager, Timer.Handle); TimerManager.PauseTimer(Timer.Handle); AutoRTFM::AbortTransaction(); }); return true; })
957 Вызывает Section(TEXT("SetTimerForNextTick(Transact(ClearTimer, ClearTimer)))"), [&] (FTimerManager& TimerManager) { FTimerHandle TimerHandle; TimerHandle = TimerManager.SetTimerForNextTick([&] { AutoRTFM::Testing::Commit([&] { ClearTimer(TimerManager, TimerHandle); ClearTimer(TimerManager, TimerHandle); }); }); Tick(TimerManager); return true; })
975 Вызывает Section(TEXT("SetTimer(Early) Transact(SetTimer(Late))"), [&] (FTimerManager& TimerManager) { TimerManager.Tick(1000.0f); FTimer EarlyTimer{}; TimerManager.SetTimer(EarlyTimer.Handle, EarlyTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); // EarlyTimer.ExpireTime = InternalTime(1000.0f) + InRate(1.0) FTimer LateTimer{}; AutoRTFM::Testing::Commit([&] { TimerManager.SetTimer(LateTimer.Handle, LateTimer.Callback(), /* InRate */ 1000.0f, FTimerManagerTimerParameters{}); // LateTimer.ExpireTime = InternalTime(1000.0f) + InRate(1000.0) }); // LateTimer has a much larger ExpireTime, but was inserted with a InRate less than EarlyTimer.ExpireTime. // If ExpireTime was not increased by InternalTime before the call to ActiveTimerHeap.HeapPush() // then LateTimer will block EarlyTimer from running. Tick(TimerManager); check(EarlyTimer.bCalled); check(!LateTimer.bCalled); return true; })
1004 Объявляет — auto SingleTick = [&](FTimerManager& TimerManager) { GFrameCounter++; TimerManager.Tick(1.5f); };
1010 Вызывает Section(TEXT("Transact(SetTimerForNextTick), SingleTick"), [&] (FTimerManager& TimerManager) { constexpr size_t NumTimers = 16; FTimer Timers[NumTimers]{}; AutoRTFM::Testing::Commit([&] { for (FTimer& Timer : Timers) { Timer.Handle = TimerManager.SetTimerForNextTick(Timer.Callback()); } }); // One tick is enough - the closed-scheduled timers must not be deferred to a // second frame. SingleTick(TimerManager); for (FTimer const& Timer : Timers) { check(Timer.bCalled); } return true; })
1035 Вызывает Section(TEXT("Open(SetTimerForNextTick), Transact(SetTimerForNextTick), SingleTick"), [&] (FTimerManager& TimerManager) { // The open path and the closed path must agree on same-frame execution: a // single Tick after both registrations must fire both timers. FTimer OpenTimer{}; FTimer ClosedTimer{}; OpenTimer.Handle = TimerManager.SetTimerForNextTick(OpenTimer.Callback()); AutoRTFM::Testing::Commit([&] { ClosedTimer.Handle = TimerManager.SetTimerForNextTick(ClosedTimer.Callback()); }); SingleTick(TimerManager); check(OpenTimer.bCalled); check(ClosedTimer.bCalled); return true; })
1057 Вызывает Section(TEXT("Transact(Open(SetTimerForNextTick), SetTimerForNextTick), SingleTick"), [&] (FTimerManager& TimerManager) { // Open and closed SetTimerForNextTick calls inside the same transaction must // both fire on a single subsequent tick. FTimer OpenTimer{}; FTimer ClosedTimer{}; AutoRTFM::Testing::Commit([&] { AutoRTFM::Open([&] { OpenTimer.Handle = TimerManager.SetTimerForNextTick(OpenTimer.Callback()); }); ClosedTimer.Handle = TimerManager.SetTimerForNextTick(ClosedTimer.Callback()); }); SingleTick(TimerManager); check(OpenTimer.bCalled); check(ClosedTimer.bCalled); return true; })
1082 Вызывает Section(TEXT("Transact(SetTimerForNextTick) x N, SingleTick"), [&] (FTimerManager& TimerManager) { // Mirrors the camera repro: many short transactions in succession, each // scheduling a next-tick timer, then a single Tick. All must fire. constexpr size_t NumTransactions = 8; constexpr size_t NumTimersPerTransaction = 4; FTimer Timers[NumTransactions][NumTimersPerTransaction]{}; for (size_t T = 0; T < NumTransactions; T++) { AutoRTFM::Testing::Commit([&] { for (FTimer& Timer : Timers[T]) { Timer.Handle = TimerManager.SetTimerForNextTick(Timer.Callback()); } }); } SingleTick(TimerManager); for (size_t T = 0; T < NumTransactions; T++) { for (FTimer const& Timer : Timers[T]) { check(Timer.bCalled); } } return true; })
1114 Вызывает Section(TEXT("Transact(ClearTimer(invalid-handle))"), [&] (FTimerManager& TimerManager) { AutoRTFM::Testing::Commit([&] { FTimerHandle InvalidHandle; TimerManager.ClearTimer(InvalidHandle); }); return true; })
1125 Вызывает Section(TEXT("Transact(ClearTimer(invalid-handle), Abort)"), [&] (FTimerManager& TimerManager) { AutoRTFM::Testing::Abort([&] { FTimerHandle InvalidHandle; TimerManager.ClearTimer(InvalidHandle); AutoRTFM::AbortTransaction(); }); return true; })
1137 Вызывает Section(TEXT("Transact(PauseTimer(invalid-handle))"), [&] (FTimerManager& TimerManager) { AutoRTFM::Testing::Commit([&] { FTimerHandle InvalidHandle; TimerManager.PauseTimer(InvalidHandle); }); return true; })
1148 Вызывает Section(TEXT("Transact(PauseTimer(invalid-handle), Abort)"), [&] (FTimerManager& TimerManager) { AutoRTFM::Testing::Abort([&] { FTimerHandle InvalidHandle; TimerManager.PauseTimer(InvalidHandle); AutoRTFM::AbortTransaction(); }); return true; })
1160 Вызывает Section(TEXT("Transact(UnpauseTimer(invalid-handle))"), [&] (FTimerManager& TimerManager) { AutoRTFM::Testing::Commit([&] { FTimerHandle InvalidHandle; TimerManager.UnPauseTimer(InvalidHandle); }); return true; })
1170 Вызывает Section(TEXT("Transact(UnpauseTimer(invalid-handle), Abort)"), [&] (FTimerManager& TimerManager) { AutoRTFM::Testing::Abort([&] { FTimerHandle InvalidHandle; TimerManager.UnPauseTimer(InvalidHandle); AutoRTFM::AbortTransaction(); }); return true; })
1182 Возвращает true
```

<a id="sym-1356366"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0102

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 25 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0102(const TCHAR* Name, auto&& Test)
```

Лямбда AST · строки 25–43

```
24 Захват лямбды — [&]
27 Объявляет — FTimerManager TimerManager;
28 Вызывает TimerManager.Tick(0)
29 Если (!Test(TimerManager))
31   Вызывает AddError(FString::Printf(TEXT("In section '%s' (HasBeenTickedThisFrame: true)."), Name), 1)
35 Объявляет — FTimerManager TimerManager;
36 Вызывает TimerManager.Tick(0)
37 Операция — GFrameCounter++
38 Если (!Test(TimerManager))
40   Вызывает AddError(FString::Printf(TEXT("In section '%s' (HasBeenTickedThisFrame: false)."), Name), 1)
```

<a id="sym-1356367"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0202

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 46 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0202(FTimerManager& TimerManager)
```

Лямбда AST · строки 46–53

```
45 Захват лямбды — [&]
48 Цикл — for (int I = 0; I < 2; I++)
50   Операция — GFrameCounter++
51   Вызывает TimerManager.Tick(1.5f)
```

<a id="sym-1356368"></a>

## FAutoRTFMTimerManagerTest::RunTest::FTimer::Callback

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 65 · function

```
TFunction<void ()> FAutoRTFMTimerManagerTest::RunTest::FTimer::Callback()
```

AST · строки 65–71

```
67 Возвращает [this] { bCalled = true; }
```

<a id="sym-1356369"></a>

## FAutoRTFMTimerManagerTest::RunTest::FTimer::Callback::__anon769a609c0302

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 68 · function

```
FAutoRTFMTimerManagerTest::RunTest::FTimer::Callback::__anon769a609c0302
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — [this]
69 Записывает в bCalled значение true
```

<a id="sym-1356370"></a>

## FAutoRTFMTimerManagerTest::RunTest::FTimer::MarkCalled

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 72 · function

```
void FAutoRTFMTimerManagerTest::RunTest::FTimer::MarkCalled()
```

Выполняет присваивание bCalled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–75

```
74 Записывает в bCalled значение true
```

<a id="sym-1356371"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0402

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 79 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0402(FTimerManager& TimerManager)
```

Лямбда AST · строки 79–104

```
78 Захват лямбды — [&]
80 Объявляет — constexpr size_t NumTimers = 16;
81 Объявляет — FTimer Timers[NumTimers]{};
83 Вызывает AutoRTFM::Testing::Commit([&] { for (FTimer& Timer : Timers) { TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); } })
94 Вызывает Tick(TimerManager)
96 Перебор — for (FTimer& Timer : Timers)
98   Вызывает check(Timer.bCalled)
99   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f)
100   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f)
103 Возвращает true
```

<a id="sym-1356372"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0402::__anon769a609c0502

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 84 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0402::__anon769a609c0502
```

Лямбда AST · строки 84–92

```
83 Захват лямбды — [&]
85 Перебор — for (FTimer& Timer : Timers)
87   Вызывает TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{})
88   Вызывает check(TimerManager.IsTimerActive(Timer.Handle))
89   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f)
90   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f)
```

<a id="sym-1356373"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0602

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 107 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0602(FTimerManager& TimerManager)
```

Лямбда AST · строки 107–132

```
106 Захват лямбды — [&]
108 Объявляет — constexpr size_t NumTimers = 16;
109 Объявляет — FTimer Timers[NumTimers]{};
111 Вызывает AutoRTFM::Testing::Abort([&] { for (FTimer& Timer : Timers) { TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); } AutoRTFM::AbortTransaction(); })
123 Вызывает Tick(TimerManager)
125 Перебор — for (FTimer& Timer : Timers)
127   Вызывает check(!Timer.bCalled)
128   Вызывает check(!TimerManager.IsTimerActive(Timer.Handle))
131 Возвращает true
```

<a id="sym-1356374"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0602::__anon769a609c0702

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 112 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0602::__anon769a609c0702
```

Лямбда AST · строки 112–121

```
111 Захват лямбды — [&]
113 Перебор — for (FTimer& Timer : Timers)
115   Вызывает TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{})
116   Вызывает check(TimerManager.IsTimerActive(Timer.Handle))
117   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f)
118   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f)
120 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356375"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0802

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 135 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0802(FTimerManager& TimerManager)
```

Лямбда AST · строки 135–162

```
134 Захват лямбды — [&]
136 Объявляет — constexpr size_t NumTimers = 16;
137 Объявляет — FTimer Timers[NumTimers]{};
139 Вызывает Tick(TimerManager)
141 Вызывает AutoRTFM::Testing::Abort([&] { for (FTimer& Timer : Timers) { TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); } AutoRTFM::AbortTransaction(); })
153 Вызывает Tick(TimerManager)
155 Перебор — for (FTimer& Timer : Timers)
157   Вызывает check(!Timer.bCalled)
158   Вызывает check(!TimerManager.IsTimerActive(Timer.Handle))
161 Возвращает true
```

<a id="sym-1356376"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0802::__anon769a609c0902

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 142 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0802::__anon769a609c0902
```

Лямбда AST · строки 142–151

```
141 Захват лямбды — [&]
143 Перебор — for (FTimer& Timer : Timers)
145   Вызывает TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{})
146   Вызывает check(TimerManager.IsTimerActive(Timer.Handle))
147   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f)
148   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f)
150 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356377"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0a02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 165 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0a02(FTimerManager& TimerManager)
```

Лямбда AST · строки 165–195

```
164 Захват лямбды — [&]
166 Объявляет — constexpr size_t NumTimers = 16;
167 Объявляет — FTimer Timers[NumTimers]{};
169 Вызывает AutoRTFM::Testing::Commit([&] { for (FTimer& Timer : Timers) { TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); ClearTimer(TimerManager, Timer.Handle); check(!TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f); } })
184 Вызывает Tick(TimerManager)
186 Перебор — for (FTimer& Timer : Timers)
188   Вызывает check(!Timer.bCalled)
189   Вызывает check(!TimerManager.IsTimerActive(Timer.Handle))
190   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f)
191   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f)
194 Возвращает true
```

<a id="sym-1356378"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0a02::__anon769a609c0b02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 170 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0a02::__anon769a609c0b02
```

Лямбда AST · строки 170–182

```
169 Захват лямбды — [&]
171 Перебор — for (FTimer& Timer : Timers)
173   Вызывает TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{})
174   Вызывает check(TimerManager.IsTimerActive(Timer.Handle))
175   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f)
176   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f)
177   Вызывает ClearTimer(TimerManager, Timer.Handle)
178   Вызывает check(!TimerManager.IsTimerActive(Timer.Handle))
179   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f)
180   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f)
```

<a id="sym-1356379"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0c02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 198 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0c02(FTimerManager& TimerManager)
```

Лямбда AST · строки 198–229

```
197 Захват лямбды — [&]
199 Объявляет — constexpr size_t NumTimers = 16;
200 Объявляет — FTimer Timers[NumTimers]{};
202 Вызывает AutoRTFM::Testing::Abort([&] { for (FTimer& Timer : Timers) { TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); ClearTimer(TimerManager, Timer.Handle); check(!TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f); } AutoRTFM::AbortTransaction(); })
218 Вызывает Tick(TimerManager)
220 Перебор — for (FTimer& Timer : Timers)
222   Вызывает check(!Timer.bCalled)
223   Вызывает check(!TimerManager.IsTimerActive(Timer.Handle))
224   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f)
225   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f)
228 Возвращает true
```

<a id="sym-1356380"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0c02::__anon769a609c0d02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 203 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0c02::__anon769a609c0d02
```

Лямбда AST · строки 203–216

```
202 Захват лямбды — [&]
204 Перебор — for (FTimer& Timer : Timers)
206   Вызывает TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{})
207   Вызывает check(TimerManager.IsTimerActive(Timer.Handle))
208   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f)
209   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f)
210   Вызывает ClearTimer(TimerManager, Timer.Handle)
211   Вызывает check(!TimerManager.IsTimerActive(Timer.Handle))
212   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f)
213   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f)
215 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356381"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0e02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 232 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0e02(FTimerManager& TimerManager)
```

Лямбда AST · строки 232–277

```
231 Захват лямбды — [&]
233 Объявляет — constexpr size_t NumOpenTimers = 16;
234 Объявляет — FTimer OpenTimers[NumOpenTimers];
235 Объявляет — constexpr size_t NumClosedTimers = 16;
236 Объявляет — FTimer ClosedTimers[NumClosedTimers];
238 Вызывает AutoRTFM::Testing::Commit([&] { for (FTimer& ClosedTimer : ClosedTimers) { TimerManager.SetTimer(ClosedTimer.Handle, ClosedTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(ClosedTimer.Handle)); check(TimerManager.GetTimerRemaining(ClosedTimer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(ClosedTimer.Handle) == 0.0f); } AutoRTFM::Open([&] { for (FTimer& OpenTimer : OpenTimers) { TimerManager.SetTimer(OpenTimer.Handle, OpenTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(OpenTimer.Handle)); check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == 0.0f); } }); })
260 Вызывает Tick(TimerManager)
262 Перебор — for (FTimer& ClosedTimer : ClosedTimers)
264   Вызывает check(ClosedTimer.bCalled)
265   Вызывает check(TimerManager.GetTimerRemaining(ClosedTimer.Handle) == -1.0f)
266   Вызывает check(TimerManager.GetTimerElapsed(ClosedTimer.Handle) == -1.0f)
269 Перебор — for (FTimer& OpenTimer : OpenTimers)
271   Вызывает check(OpenTimer.bCalled)
272   Вызывает check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == -1.0f)
273   Вызывает check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == -1.0f)
276 Возвращает true
```

<a id="sym-1356382"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0e02::__anon769a609c0f02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 239 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0e02::__anon769a609c0f02
```

Лямбда AST · строки 239–258

```
238 Захват лямбды — [&]
240 Перебор — for (FTimer& ClosedTimer : ClosedTimers)
242   Вызывает TimerManager.SetTimer(ClosedTimer.Handle, ClosedTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{})
243   Вызывает check(TimerManager.IsTimerActive(ClosedTimer.Handle))
244   Вызывает check(TimerManager.GetTimerRemaining(ClosedTimer.Handle) == 1.0f)
245   Вызывает check(TimerManager.GetTimerElapsed(ClosedTimer.Handle) == 0.0f)
248 Вызывает AutoRTFM::Open([&] { for (FTimer& OpenTimer : OpenTimers) { TimerManager.SetTimer(OpenTimer.Handle, OpenTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(OpenTimer.Handle)); check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == 0.0f); } })
```

<a id="sym-1356383"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0e02::__anon769a609c0f02::__anon769a609c1002

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 249 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c0e02::__anon769a609c0f02::__anon769a609c1002
```

Лямбда AST · строки 249–257

```
248 Захват лямбды — [&]
250 Перебор — for (FTimer& OpenTimer : OpenTimers)
252   Вызывает TimerManager.SetTimer(OpenTimer.Handle, OpenTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{})
253   Вызывает check(TimerManager.IsTimerActive(OpenTimer.Handle))
254   Вызывает check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == 1.0f)
255   Вызывает check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == 0.0f)
```

<a id="sym-1356384"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1102

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 280 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1102(FTimerManager& TimerManager)
```

Лямбда AST · строки 280–327

```
279 Захват лямбды — [&]
281 Объявляет — constexpr size_t NumOpenTimers = 16;
282 Объявляет — FTimer OpenTimers[NumOpenTimers];
283 Объявляет — constexpr size_t NumClosedTimers = 16;
284 Объявляет — FTimer ClosedTimers[NumClosedTimers];
286 Вызывает AutoRTFM::Testing::Abort([&] { for (FTimer& ClosedTimer : ClosedTimers) { TimerManager.SetTimer(ClosedTimer.Handle, ClosedTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(ClosedTimer.Handle)); check(TimerManager.GetTimerRemaining(ClosedTimer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(ClosedTimer.Handle) == 0.0f); } AutoRTFM::Open([&] { for (FTimer& OpenTimer : OpenTimers) { TimerManager.SetTimer(OpenTimer.Handle, OpenTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(OpenTimer.Handle)); check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == 0.0f); } }); AutoRTFM::AbortTransaction(); })
310 Вызывает Tick(TimerManager)
312 Перебор — for (FTimer& ClosedTimer : ClosedTimers)
314   Вызывает check(!ClosedTimer.bCalled)
315   Вызывает check(TimerManager.GetTimerRemaining(ClosedTimer.Handle) == -1.0f)
316   Вызывает check(TimerManager.GetTimerElapsed(ClosedTimer.Handle) == -1.0f)
319 Перебор — for (FTimer& OpenTimer : OpenTimers)
321   Вызывает check(OpenTimer.bCalled)
322   Вызывает check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == -1.0f)
323   Вызывает check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == -1.0f)
326 Возвращает true
```

<a id="sym-1356385"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1102::__anon769a609c1202

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 287 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1102::__anon769a609c1202
```

Лямбда AST · строки 287–308

```
286 Захват лямбды — [&]
288 Перебор — for (FTimer& ClosedTimer : ClosedTimers)
290   Вызывает TimerManager.SetTimer(ClosedTimer.Handle, ClosedTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{})
291   Вызывает check(TimerManager.IsTimerActive(ClosedTimer.Handle))
292   Вызывает check(TimerManager.GetTimerRemaining(ClosedTimer.Handle) == 1.0f)
293   Вызывает check(TimerManager.GetTimerElapsed(ClosedTimer.Handle) == 0.0f)
296 Вызывает AutoRTFM::Open([&] { for (FTimer& OpenTimer : OpenTimers) { TimerManager.SetTimer(OpenTimer.Handle, OpenTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(OpenTimer.Handle)); check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == 0.0f); } })
307 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356386"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1102::__anon769a609c1202::__anon769a609c1302

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 297 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1102::__anon769a609c1202::__anon769a609c1302
```

Лямбда AST · строки 297–305

```
296 Захват лямбды — [&]
298 Перебор — for (FTimer& OpenTimer : OpenTimers)
300   Вызывает TimerManager.SetTimer(OpenTimer.Handle, OpenTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{})
301   Вызывает check(TimerManager.IsTimerActive(OpenTimer.Handle))
302   Вызывает check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == 1.0f)
303   Вызывает check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == 0.0f)
```

<a id="sym-1356387"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1402

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 330 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1402(FTimerManager& TimerManager)
```

Лямбда AST · строки 330–387

```
329 Захват лямбды — [&]
331 Объявляет — constexpr size_t NumOpenTimers = 16;
332 Объявляет — FTimer OpenTimers[NumOpenTimers];
333 Объявляет — constexpr size_t NumClosedTimers = 16;
334 Объявляет — FTimer ClosedTimers[NumClosedTimers];
336 Вызывает AutoRTFM::Testing::Commit([&] { AutoRTFM::Open([&] { for (FTimer& OpenTimer : OpenTimers) { TimerManager.SetTimer(OpenTimer.Handle, OpenTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(OpenTimer.Handle)); check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == 0.0f); } }); for (FTimer& ClosedTimer : ClosedTimers) { TimerManager.SetTimer(ClosedTimer.Handle, ClosedTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(ClosedTimer.Handle)); check(TimerManager.GetTimerRemaining(ClosedTimer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(ClosedTimer.Handle) == 0.0f); } AutoRTFM::Open([&] { for (FTimer& OpenTimer : OpenTimers) { check(TimerManager.IsTimerActive(OpenTimer.Handle)); ClearTimer(TimerManager, OpenTimer.Handle); check(!TimerManager.IsTimerActive(OpenTimer.Handle)); check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == -1.0f); } }); })
370 Вызывает Tick(TimerManager)
372 Перебор — for (FTimer& OpenTimer : OpenTimers)
374   Вызывает check(!OpenTimer.bCalled)
375   Вызывает check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == -1.0f)
376   Вызывает check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == -1.0f)
379 Перебор — for (FTimer& ClosedTimer : ClosedTimers)
381   Вызывает check(ClosedTimer.bCalled)
382   Вызывает check(TimerManager.GetTimerRemaining(ClosedTimer.Handle) == -1.0f)
383   Вызывает check(TimerManager.GetTimerElapsed(ClosedTimer.Handle) == -1.0f)
386 Возвращает true
```

<a id="sym-1356388"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1402::__anon769a609c1502

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 337 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1402::__anon769a609c1502
```

Лямбда AST · строки 337–368

```
336 Захват лямбды — [&]
338 Вызывает AutoRTFM::Open([&] { for (FTimer& OpenTimer : OpenTimers) { TimerManager.SetTimer(OpenTimer.Handle, OpenTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(OpenTimer.Handle)); check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == 0.0f); } })
349 Перебор — for (FTimer& ClosedTimer : ClosedTimers)
351   Вызывает TimerManager.SetTimer(ClosedTimer.Handle, ClosedTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{})
352   Вызывает check(TimerManager.IsTimerActive(ClosedTimer.Handle))
353   Вызывает check(TimerManager.GetTimerRemaining(ClosedTimer.Handle) == 1.0f)
354   Вызывает check(TimerManager.GetTimerElapsed(ClosedTimer.Handle) == 0.0f)
357 Вызывает AutoRTFM::Open([&] { for (FTimer& OpenTimer : OpenTimers) { check(TimerManager.IsTimerActive(OpenTimer.Handle)); ClearTimer(TimerManager, OpenTimer.Handle); check(!TimerManager.IsTimerActive(OpenTimer.Handle)); check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == -1.0f); } })
```

<a id="sym-1356389"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1402::__anon769a609c1502::__anon769a609c1602

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 339 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1402::__anon769a609c1502::__anon769a609c1602
```

Лямбда AST · строки 339–347

```
338 Захват лямбды — [&]
340 Перебор — for (FTimer& OpenTimer : OpenTimers)
342   Вызывает TimerManager.SetTimer(OpenTimer.Handle, OpenTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{})
343   Вызывает check(TimerManager.IsTimerActive(OpenTimer.Handle))
344   Вызывает check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == 1.0f)
345   Вызывает check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == 0.0f)
```

<a id="sym-1356390"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1402::__anon769a609c1502::__anon769a609c1702

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 358 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1402::__anon769a609c1502::__anon769a609c1702
```

Лямбда AST · строки 358–367

```
357 Захват лямбды — [&]
359 Перебор — for (FTimer& OpenTimer : OpenTimers)
361   Вызывает check(TimerManager.IsTimerActive(OpenTimer.Handle))
362   Вызывает ClearTimer(TimerManager, OpenTimer.Handle)
363   Вызывает check(!TimerManager.IsTimerActive(OpenTimer.Handle))
364   Вызывает check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == -1.0f)
365   Вызывает check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == -1.0f)
```

<a id="sym-1356391"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1802

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 390 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1802(FTimerManager& TimerManager)
```

Лямбда AST · строки 390–449

```
389 Захват лямбды — [&]
391 Объявляет — constexpr size_t NumOpenTimers = 16;
392 Объявляет — FTimer OpenTimers[NumOpenTimers];
393 Объявляет — constexpr size_t NumClosedTimers = 16;
394 Объявляет — FTimer ClosedTimers[NumClosedTimers];
396 Вызывает AutoRTFM::Testing::Abort([&] { AutoRTFM::Open([&] { for (FTimer& OpenTimer : OpenTimers) { TimerManager.SetTimer(OpenTimer.Handle, OpenTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(OpenTimer.Handle)); check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == 0.0f); } }); for (FTimer& ClosedTimer : ClosedTimers) { TimerManager.SetTimer(ClosedTimer.Handle, ClosedTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(ClosedTimer.Handle)); check(TimerManager.GetTimerRemaining(ClosedTimer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(ClosedTimer.Handle) == 0.0f); } AutoRTFM::Open([&] { for (FTimer& OpenTimer : OpenTimers) { check(TimerManager.IsTimerActive(OpenTimer.Handle)); ClearTimer(TimerManager, OpenTimer.Handle); check(!TimerManager.IsTimerActive(OpenTimer.Handle)); check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == -1.0f); } }); AutoRTFM::AbortTransaction(); })
432 Вызывает Tick(TimerManager)
434 Перебор — for (FTimer& OpenTimer : OpenTimers)
436   Вызывает check(!OpenTimer.bCalled)
437   Вызывает check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == -1.0f)
438   Вызывает check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == -1.0f)
441 Перебор — for (FTimer& ClosedTimer : ClosedTimers)
443   Вызывает check(!ClosedTimer.bCalled)
444   Вызывает check(TimerManager.GetTimerRemaining(ClosedTimer.Handle) == -1.0f)
445   Вызывает check(TimerManager.GetTimerElapsed(ClosedTimer.Handle) == -1.0f)
448 Возвращает true
```

<a id="sym-1356392"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1802::__anon769a609c1902

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 397 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1802::__anon769a609c1902
```

Лямбда AST · строки 397–430

```
396 Захват лямбды — [&]
398 Вызывает AutoRTFM::Open([&] { for (FTimer& OpenTimer : OpenTimers) { TimerManager.SetTimer(OpenTimer.Handle, OpenTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(OpenTimer.Handle)); check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == 0.0f); } })
409 Перебор — for (FTimer& ClosedTimer : ClosedTimers)
411   Вызывает TimerManager.SetTimer(ClosedTimer.Handle, ClosedTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{})
412   Вызывает check(TimerManager.IsTimerActive(ClosedTimer.Handle))
413   Вызывает check(TimerManager.GetTimerRemaining(ClosedTimer.Handle) == 1.0f)
414   Вызывает check(TimerManager.GetTimerElapsed(ClosedTimer.Handle) == 0.0f)
417 Вызывает AutoRTFM::Open([&] { for (FTimer& OpenTimer : OpenTimers) { check(TimerManager.IsTimerActive(OpenTimer.Handle)); ClearTimer(TimerManager, OpenTimer.Handle); check(!TimerManager.IsTimerActive(OpenTimer.Handle)); check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == -1.0f); } })
429 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356393"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1802::__anon769a609c1902::__anon769a609c1a02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 399 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1802::__anon769a609c1902::__anon769a609c1a02
```

Лямбда AST · строки 399–407

```
398 Захват лямбды — [&]
400 Перебор — for (FTimer& OpenTimer : OpenTimers)
402   Вызывает TimerManager.SetTimer(OpenTimer.Handle, OpenTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{})
403   Вызывает check(TimerManager.IsTimerActive(OpenTimer.Handle))
404   Вызывает check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == 1.0f)
405   Вызывает check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == 0.0f)
```

<a id="sym-1356394"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1802::__anon769a609c1902::__anon769a609c1b02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 418 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1802::__anon769a609c1902::__anon769a609c1b02
```

Лямбда AST · строки 418–427

```
417 Захват лямбды — [&]
419 Перебор — for (FTimer& OpenTimer : OpenTimers)
421   Вызывает check(TimerManager.IsTimerActive(OpenTimer.Handle))
422   Вызывает ClearTimer(TimerManager, OpenTimer.Handle)
423   Вызывает check(!TimerManager.IsTimerActive(OpenTimer.Handle))
424   Вызывает check(TimerManager.GetTimerRemaining(OpenTimer.Handle) == -1.0f)
425   Вызывает check(TimerManager.GetTimerElapsed(OpenTimer.Handle) == -1.0f)
```

<a id="sym-1356395"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1c02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 452 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1c02(FTimerManager& TimerManager)
```

Лямбда AST · строки 452–492

```
451 Захват лямбды — [&]
453 Объявляет — constexpr size_t NumTimers = 16;
454 Объявляет — FTimer Timers[NumTimers]{};
456 Перебор — for (FTimer& Timer : Timers)
458   Вызывает TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{})
459   Вызывает check(TimerManager.IsTimerActive(Timer.Handle))
460   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f)
461   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f)
464 Вызывает AutoRTFM::Testing::Commit([&] { for (size_t I = 0; I < NumTimers; I++) { if ((I & 1) == 0) { FTimer& Timer = Timers[I]; check(TimerManager.IsTimerActive(Timer.Handle)); ClearTimer(TimerManager, Timer.Handle); check(!TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f); } } })
480 Вызывает Tick(TimerManager)
482 Цикл — for (size_t I = 0; I < NumTimers; I++)
484   Объявляет — FTimer& Timer = Timers[I];
485   Объявляет — bool const bCleared = (I & 1) == 0;
486   Вызывает check(Timer.bCalled == !bCleared)
487   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f)
488   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f)
491 Возвращает true
```

<a id="sym-1356396"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1c02::__anon769a609c1d02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 465 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1c02::__anon769a609c1d02
```

Лямбда AST · строки 465–478

```
464 Захват лямбды — [&]
466 Цикл — for (size_t I = 0; I < NumTimers; I++)
468   Если ((I & 1) == 0)
470     Объявляет — FTimer& Timer = Timers[I];
471     Вызывает check(TimerManager.IsTimerActive(Timer.Handle))
472     Вызывает ClearTimer(TimerManager, Timer.Handle)
473     Вызывает check(!TimerManager.IsTimerActive(Timer.Handle))
474     Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f)
475     Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f)
```

<a id="sym-1356397"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1e02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 495 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1e02(FTimerManager& TimerManager)
```

Лямбда AST · строки 495–537

```
494 Захват лямбды — [&]
496 Объявляет — constexpr size_t NumTimers = 16;
497 Объявляет — FTimer Timers[NumTimers]{};
499 Перебор — for (FTimer& Timer : Timers)
501   Вызывает TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{})
502   Вызывает check(TimerManager.IsTimerActive(Timer.Handle))
503   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f)
504   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f)
507 Вызывает AutoRTFM::Testing::Abort([&] { for (size_t I = 0; I < NumTimers; I++) { FTimer& Timer = Timers[I]; ClearTimer(TimerManager, Timer.Handle); check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f); } AutoRTFM::AbortTransaction(); })
519 Цикл — for (size_t I = 0; I < NumTimers; I++)
521   Объявляет — FTimer& Timer = Timers[I];
522   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f)
523   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f)
526 Вызывает Tick(TimerManager)
528 Цикл — for (size_t I = 0; I < NumTimers; I++)
530   Объявляет — FTimer& Timer = Timers[I];
531   Вызывает check(Timer.bCalled)
532   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f)
533   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f)
536 Возвращает true
```

<a id="sym-1356398"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1e02::__anon769a609c1f02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 508 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c1e02::__anon769a609c1f02
```

Лямбда AST · строки 508–517

```
507 Захват лямбды — [&]
509 Цикл — for (size_t I = 0; I < NumTimers; I++)
511   Объявляет — FTimer& Timer = Timers[I];
512   Вызывает ClearTimer(TimerManager, Timer.Handle)
513   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f)
514   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f)
516 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356399"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2002

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 540 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2002(FTimerManager& TimerManager)
```

Лямбда AST · строки 540–583

```
539 Захват лямбды — [&]
541 Объявляет — constexpr size_t NumTimers = 16;
542 Объявляет — FTimer Timers[NumTimers]{};
544 Перебор — for (FTimer& Timer : Timers)
546   Вызывает TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{})
547   Вызывает check(TimerManager.IsTimerActive(Timer.Handle))
548   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f)
549   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f)
552 Вызывает AutoRTFM::Testing::Commit([&] { for (size_t I = 0; I < NumTimers; I++) { if ((I & 1) == 0) { FTimer& Timer = Timers[I]; check(!TimerManager.IsTimerPaused(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); TimerManager.PauseTimer(Timer.Handle); check(TimerManager.IsTimerPaused(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); } } })
570 Вызывает Tick(TimerManager)
572 Цикл — for (size_t I = 0; I < NumTimers; I++)
574   Объявляет — FTimer& Timer = Timers[I];
575   Объявляет — bool const bPaused = (I & 1) == 0;
576   Вызывает check(Timer.bCalled == !bPaused)
577   Вызывает check(TimerManager.IsTimerPaused(Timer.Handle) == bPaused)
578   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == (bPaused ? 1.0f : -1.0f))
579   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == (bPaused ? 0.0f : -1.0f))
582 Возвращает true
```

<a id="sym-1356400"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2002::__anon769a609c2102

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 553 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2002::__anon769a609c2102
```

Лямбда AST · строки 553–568

```
552 Захват лямбды — [&]
554 Цикл — for (size_t I = 0; I < NumTimers; I++)
556   Если ((I & 1) == 0)
558     Объявляет — FTimer& Timer = Timers[I];
559     Вызывает check(!TimerManager.IsTimerPaused(Timer.Handle))
560     Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f)
561     Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f)
562     Вызывает TimerManager.PauseTimer(Timer.Handle)
563     Вызывает check(TimerManager.IsTimerPaused(Timer.Handle))
564     Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f)
565     Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f)
```

<a id="sym-1356401"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2202

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 586 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2202(FTimerManager& TimerManager)
```

Лямбда AST · строки 586–626

```
585 Захват лямбды — [&]
587 Объявляет — constexpr size_t NumTimers = 16;
588 Объявляет — FTimer Timers[NumTimers]{};
590 Перебор — for (FTimer& Timer : Timers)
592   Вызывает TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{})
593   Вызывает check(TimerManager.IsTimerActive(Timer.Handle))
594   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f)
595   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f)
598 Вызывает AutoRTFM::Testing::Abort([&] { for (size_t I = 0; I < NumTimers; I++) { if ((I & 1) == 0) { FTimer& Timer = Timers[I]; TimerManager.PauseTimer(Timer.Handle); check(TimerManager.IsTimerPaused(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); } } AutoRTFM::AbortTransaction(); })
614 Вызывает Tick(TimerManager)
616 Цикл — for (size_t I = 0; I < NumTimers; I++)
618   Объявляет — FTimer& Timer = Timers[I];
619   Вызывает check(Timer.bCalled)
620   Вызывает check(!TimerManager.IsTimerPaused(Timer.Handle))
621   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f)
622   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f)
625 Возвращает true
```

<a id="sym-1356402"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2202::__anon769a609c2302

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 599 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2202::__anon769a609c2302
```

Лямбда AST · строки 599–612

```
598 Захват лямбды — [&]
600 Цикл — for (size_t I = 0; I < NumTimers; I++)
602   Если ((I & 1) == 0)
604     Объявляет — FTimer& Timer = Timers[I];
605     Вызывает TimerManager.PauseTimer(Timer.Handle)
606     Вызывает check(TimerManager.IsTimerPaused(Timer.Handle))
607     Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f)
608     Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f)
611 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356403"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2402

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 629 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2402(FTimerManager& TimerManager)
```

Лямбда AST · строки 629–676

```
628 Захват лямбды — [&]
630 Объявляет — constexpr size_t NumTimers = 16;
631 Объявляет — FTimer Timers[NumTimers]{};
633 Перебор — for (FTimer& Timer : Timers)
635   Вызывает TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{})
636   Вызывает check(TimerManager.IsTimerActive(Timer.Handle))
637   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f)
638   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f)
639   Вызывает TimerManager.PauseTimer(Timer.Handle)
640   Вызывает check(TimerManager.IsTimerPaused(Timer.Handle))
641   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f)
642   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f)
645 Вызывает AutoRTFM::Testing::Commit([&] { for (size_t I = 0; I < NumTimers; I++) { if ((I & 1) == 0) { FTimer& Timer = Timers[I]; check(TimerManager.IsTimerPaused(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); TimerManager.UnPauseTimer(Timer.Handle); check(!TimerManager.IsTimerPaused(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); } } })
663 Вызывает Tick(TimerManager)
665 Цикл — for (size_t I = 0; I < NumTimers; I++)
667   Объявляет — FTimer& Timer = Timers[I];
668   Объявляет — bool const bPaused = (I & 1) != 0;
669   Вызывает check(Timer.bCalled == !bPaused)
670   Вызывает check(TimerManager.IsTimerPaused(Timer.Handle) == bPaused)
671   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == (bPaused ? 1.0f : -1.0f))
672   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == (bPaused ? 0.0f : -1.0f))
675 Возвращает true
```

<a id="sym-1356404"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2402::__anon769a609c2502

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 646 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2402::__anon769a609c2502
```

Лямбда AST · строки 646–661

```
645 Захват лямбды — [&]
647 Цикл — for (size_t I = 0; I < NumTimers; I++)
649   Если ((I & 1) == 0)
651     Объявляет — FTimer& Timer = Timers[I];
652     Вызывает check(TimerManager.IsTimerPaused(Timer.Handle))
653     Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f)
654     Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f)
655     Вызывает TimerManager.UnPauseTimer(Timer.Handle)
656     Вызывает check(!TimerManager.IsTimerPaused(Timer.Handle))
657     Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f)
658     Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f)
```

<a id="sym-1356405"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2602

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 679 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2602(FTimerManager& TimerManager)
```

Лямбда AST · строки 679–726

```
678 Захват лямбды — [&]
680 Объявляет — constexpr size_t NumTimers = 16;
681 Объявляет — FTimer Timers[NumTimers]{};
683 Перебор — for (FTimer& Timer : Timers)
685   Вызывает TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{})
686   Вызывает check(TimerManager.IsTimerActive(Timer.Handle))
687   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f)
688   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f)
689   Вызывает TimerManager.PauseTimer(Timer.Handle)
690   Вызывает check(TimerManager.IsTimerPaused(Timer.Handle))
691   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f)
692   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f)
695 Вызывает AutoRTFM::Testing::Abort([&] { for (size_t I = 0; I < NumTimers; I++) { if ((I & 1) == 0) { FTimer& Timer = Timers[I]; check(TimerManager.IsTimerPaused(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); TimerManager.UnPauseTimer(Timer.Handle); check(!TimerManager.IsTimerPaused(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); } } AutoRTFM::AbortTransaction(); })
714 Вызывает Tick(TimerManager)
716 Цикл — for (size_t I = 0; I < NumTimers; I++)
718   Объявляет — FTimer& Timer = Timers[I];
719   Вызывает check(!Timer.bCalled)
720   Вызывает check(TimerManager.IsTimerPaused(Timer.Handle))
721   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f)
722   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f)
725 Возвращает true
```

<a id="sym-1356406"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2602::__anon769a609c2702

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 696 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2602::__anon769a609c2702
```

Лямбда AST · строки 696–712

```
695 Захват лямбды — [&]
697 Цикл — for (size_t I = 0; I < NumTimers; I++)
699   Если ((I & 1) == 0)
701     Объявляет — FTimer& Timer = Timers[I];
702     Вызывает check(TimerManager.IsTimerPaused(Timer.Handle))
703     Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f)
704     Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f)
705     Вызывает TimerManager.UnPauseTimer(Timer.Handle)
706     Вызывает check(!TimerManager.IsTimerPaused(Timer.Handle))
707     Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f)
708     Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f)
711 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356407"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2802

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 729 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2802(FTimerManager& TimerManager)
```

Лямбда AST · строки 729–782

```
728 Захват лямбды — [&]
730 Объявляет — constexpr size_t NumTimers = 16;
731 Объявляет — FTimer ClosedTimers[NumTimers]{};
732 Объявляет — FTimer OpenTimers[NumTimers]{};
734 Вызывает AutoRTFM::Testing::Abort([&] { for (FTimer& Timer : ClosedTimers) { TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); } for (FTimer& Timer : ClosedTimers) { check(TimerManager.IsTimerActive(Timer.Handle)); ClearTimer(TimerManager, Timer.Handle); check(!TimerManager.IsTimerActive(Timer.Handle)); check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f); } AutoRTFM::Open([&] { for (FTimer& Timer : OpenTimers) { TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); } }); AutoRTFM::AbortTransaction(); })
766 Вызывает Tick(TimerManager)
768 Перебор — for (FTimer& Timer : ClosedTimers)
770   Вызывает check(!Timer.bCalled)
771   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f)
772   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f)
774 Перебор — for (FTimer& Timer : OpenTimers)
776   Вызывает check(Timer.bCalled)
777   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f)
778   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f)
781 Возвращает true
```

<a id="sym-1356408"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2802::__anon769a609c2902

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 735 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2802::__anon769a609c2902
```

Лямбда AST · строки 735–764

```
734 Захват лямбды — [&]
736 Перебор — for (FTimer& Timer : ClosedTimers)
738   Вызывает TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{})
739   Вызывает check(TimerManager.IsTimerActive(Timer.Handle))
740   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f)
741   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f)
744 Перебор — for (FTimer& Timer : ClosedTimers)
746   Вызывает check(TimerManager.IsTimerActive(Timer.Handle))
747   Вызывает ClearTimer(TimerManager, Timer.Handle)
748   Вызывает check(!TimerManager.IsTimerActive(Timer.Handle))
749   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == -1.0f)
750   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == -1.0f)
753 Вызывает AutoRTFM::Open([&] { for (FTimer& Timer : OpenTimers) { TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f); check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f); } })
763 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356409"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2802::__anon769a609c2902::__anon769a609c2a02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 754 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2802::__anon769a609c2902::__anon769a609c2a02
```

Лямбда AST · строки 754–761

```
753 Захват лямбды — [&]
755 Перебор — for (FTimer& Timer : OpenTimers)
757   Вызывает TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{})
758   Вызывает check(TimerManager.GetTimerRemaining(Timer.Handle) == 1.0f)
759   Вызывает check(TimerManager.GetTimerElapsed(Timer.Handle) == 0.0f)
```

<a id="sym-1356410"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2b02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 785 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2b02(FTimerManager& TimerManager)
```

Лямбда AST · строки 785–800

```
784 Захват лямбды — [&]
786 Объявляет — UAutoRTFMTestObject* Object = NewObject<UAutoRTFMTestObject>();
787 Объявляет — FTimerHandle TimerHandle = TimerManager.SetTimerForNextTick(Object, &UAutoRTFMTestObject::SetValueTo100);
789 Вызывает AutoRTFM::Testing::Commit([&] { TimerManager.ClearAllTimersForObject(Object); check(!TimerManager.IsTimerActive(TimerHandle)); })
795 Вызывает Tick(TimerManager)
797 Вызывает check(Object->Value != 100)
799 Возвращает true
```

<a id="sym-1356411"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2b02::__anon769a609c2c02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 790 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2b02::__anon769a609c2c02
```

Лямбда AST · строки 790–793

```
789 Захват лямбды — [&]
791 Вызывает TimerManager.ClearAllTimersForObject(Object)
792 Вызывает check(!TimerManager.IsTimerActive(TimerHandle))
```

<a id="sym-1356412"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2d02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 803 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2d02(FTimerManager& TimerManager)
```

Лямбда AST · строки 803–820

```
802 Захват лямбды — [&]
804 Объявляет — UAutoRTFMTestObject* Object = NewObject<UAutoRTFMTestObject>();
805 Объявляет — FTimerHandle TimerHandle = TimerManager.SetTimerForNextTick(Object, &UAutoRTFMTestObject::SetValueTo100);
807 Вызывает AutoRTFM::Testing::Abort([&] { TimerManager.ClearAllTimersForObject(Object); check(!TimerManager.IsTimerActive(TimerHandle)); AutoRTFM::AbortTransaction(); })
814 Вызывает check(TimerManager.IsTimerActive(TimerHandle))
815 Вызывает Tick(TimerManager)
817 Вызывает check(Object->Value == 100)
819 Возвращает true
```

<a id="sym-1356413"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2d02::__anon769a609c2e02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 808 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2d02::__anon769a609c2e02
```

Лямбда AST · строки 808–812

```
807 Захват лямбды — [&]
809 Вызывает TimerManager.ClearAllTimersForObject(Object)
810 Вызывает check(!TimerManager.IsTimerActive(TimerHandle))
811 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356414"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2f02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 823 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2f02(FTimerManager& TimerManager)
```

Лямбда AST · строки 823–838

```
822 Захват лямбды — [&]
824 Объявляет — UAutoRTFMTestObject* Object = NewObject<UAutoRTFMTestObject>();
826 Вызывает AutoRTFM::Testing::Commit([&] { FTimerHandle TimerHandle = TimerManager.SetTimerForNextTick(Object, &UAutoRTFMTestObject::SetValueTo100); TimerManager.ClearAllTimersForObject(Object); })
833 Вызывает Tick(TimerManager)
835 Вызывает check(Object->Value != 100)
837 Возвращает true
```

<a id="sym-1356415"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2f02::__anon769a609c3002

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 827 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c2f02::__anon769a609c3002
```

Лямбда AST · строки 827–831

```
826 Захват лямбды — [&]
828 Объявляет — FTimerHandle TimerHandle = TimerManager.SetTimerForNextTick(Object, &UAutoRTFMTestObject::SetValueTo100);
830 Вызывает TimerManager.ClearAllTimersForObject(Object)
```

<a id="sym-1356416"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3102

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 841 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3102(FTimerManager& TimerManager)
```

Лямбда AST · строки 841–858

```
840 Захват лямбды — [&]
842 Объявляет — UAutoRTFMTestObject* Object = NewObject<UAutoRTFMTestObject>();
844 Вызывает AutoRTFM::Testing::Abort([&] { FTimerHandle TimerHandle = TimerManager.SetTimerForNextTick(Object, &UAutoRTFMTestObject::SetValueTo100); TimerManager.ClearAllTimersForObject(Object); AutoRTFM::AbortTransaction(); })
853 Вызывает Tick(TimerManager)
855 Вызывает check(Object->Value != 100)
857 Возвращает true
```

<a id="sym-1356417"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3102::__anon769a609c3202

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 845 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3102::__anon769a609c3202
```

Лямбда AST · строки 845–851

```
844 Захват лямбды — [&]
846 Объявляет — FTimerHandle TimerHandle = TimerManager.SetTimerForNextTick(Object, &UAutoRTFMTestObject::SetValueTo100);
848 Вызывает TimerManager.ClearAllTimersForObject(Object)
850 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356418"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3302

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 861 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3302(FTimerManager& TimerManager)
```

Лямбда AST · строки 861–876

```
860 Захват лямбды — [&]
862 Объявляет — FTimer Timer{};
864 Вызывает AutoRTFM::Testing::Abort([&] { TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); ClearTimer(TimerManager, Timer.Handle); ClearTimer(TimerManager, Timer.Handle); AutoRTFM::AbortTransaction(); })
875 Возвращает true
```

<a id="sym-1356419"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3302::__anon769a609c3402

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 865 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3302::__anon769a609c3402
```

Лямбда AST · строки 865–873

```
864 Захват лямбды — [&]
866 Вызывает TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{})
868 Вызывает ClearTimer(TimerManager, Timer.Handle)
870 Вызывает ClearTimer(TimerManager, Timer.Handle)
872 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356420"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3502

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 879 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3502(FTimerManager& TimerManager)
```

Лямбда AST · строки 879–901

```
878 Захват лямбды — [&]
880 Объявляет — FTimerHandle HandleA = TimerManager.SetTimerForNextTick([]{});
882 Вызывает ClearTimer(TimerManager, HandleA)
884 Вызывает Tick(TimerManager)
889 Объявляет — FTimerHandle HandleB = TimerManager.SetTimerForNextTick([]{});
892 Вызывает AutoRTFM::Testing::Abort([&] { // Attempting to reuse the dead handle should be a no-op. TimerManager.SetTimer(HandleA, []{}, /* InRate */ 1.0f, FTimerManagerTimerParameters{}); AutoRTFM::AbortTransaction(); })
900 Возвращает true
```

<a id="sym-1356421"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3502::__anon769a609c3602

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 880 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3502::__anon769a609c3602
```

Лямбда AST · строки 880–880

```
880 Захват лямбды — []
880 Пустое тело функции.
```

<a id="sym-1356422"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3502::__anon769a609c3702

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 889 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3502::__anon769a609c3702
```

Лямбда AST · строки 889–889

```
889 Захват лямбды — []
889 Пустое тело функции.
```

<a id="sym-1356423"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3502::__anon769a609c3802

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 893 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3502::__anon769a609c3802
```

Лямбда AST · строки 893–898

```
892 Захват лямбды — [&]
895 Вызывает TimerManager.SetTimer(HandleA, []{}, /* InRate */ 1.0f, FTimerManagerTimerParameters{})
897 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356424"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3502::__anon769a609c3802::__anon769a609c3902

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 895 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3502::__anon769a609c3802::__anon769a609c3902
```

Лямбда AST · строки 895–895

```
895 Захват лямбды — []
895 Пустое тело функции.
```

<a id="sym-1356425"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3a02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 904 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3a02(FTimerManager& TimerManager)
```

Лямбда AST · строки 904–919

```
903 Захват лямбды — [&]
905 Объявляет — FTimer Timer{};
907 Вызывает AutoRTFM::Testing::Abort([&] { TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{}); ClearTimer(TimerManager, Timer.Handle); TimerManager.PauseTimer(Timer.Handle); AutoRTFM::AbortTransaction(); })
918 Возвращает true
```

<a id="sym-1356426"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3a02::__anon769a609c3b02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 908 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3a02::__anon769a609c3b02
```

Лямбда AST · строки 908–916

```
907 Захват лямбды — [&]
909 Вызывает TimerManager.SetTimer(Timer.Handle, Timer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{})
911 Вызывает ClearTimer(TimerManager, Timer.Handle)
913 Вызывает TimerManager.PauseTimer(Timer.Handle)
915 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356427"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3c02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 922 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3c02(FTimerManager& TimerManager)
```

Лямбда AST · строки 922–937

```
921 Захват лямбды — [&]
923 Объявляет — FTimer Timer{};
925 Вызывает AutoRTFM::Testing::Abort([&] { Timer.Handle = TimerManager.SetTimerForNextTick(Timer.Callback()); ClearTimer(TimerManager, Timer.Handle); ClearTimer(TimerManager, Timer.Handle); AutoRTFM::AbortTransaction(); })
936 Возвращает true
```

<a id="sym-1356428"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3c02::__anon769a609c3d02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 926 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3c02::__anon769a609c3d02
```

Лямбда AST · строки 926–934

```
925 Захват лямбды — [&]
927 Записывает в Timer.Handle значение TimerManager.SetTimerForNextTick(Timer.Callback())
929 Вызывает ClearTimer(TimerManager, Timer.Handle)
931 Вызывает ClearTimer(TimerManager, Timer.Handle)
933 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356429"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3e02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 940 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3e02(FTimerManager& TimerManager)
```

Лямбда AST · строки 940–955

```
939 Захват лямбды — [&]
941 Объявляет — FTimer Timer{};
943 Вызывает AutoRTFM::Testing::Abort([&] { Timer.Handle = TimerManager.SetTimerForNextTick(Timer.Callback()); ClearTimer(TimerManager, Timer.Handle); TimerManager.PauseTimer(Timer.Handle); AutoRTFM::AbortTransaction(); })
954 Возвращает true
```

<a id="sym-1356430"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3e02::__anon769a609c3f02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 944 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c3e02::__anon769a609c3f02
```

Лямбда AST · строки 944–952

```
943 Захват лямбды — [&]
945 Записывает в Timer.Handle значение TimerManager.SetTimerForNextTick(Timer.Callback())
947 Вызывает ClearTimer(TimerManager, Timer.Handle)
949 Вызывает TimerManager.PauseTimer(Timer.Handle)
951 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356431"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4002

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 958 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4002(FTimerManager& TimerManager)
```

Лямбда AST · строки 958–973

```
957 Захват лямбды — [&]
959 Объявляет — FTimerHandle TimerHandle;
960 Записывает в TimerHandle значение TimerManager.SetTimerForNextTick([&] { AutoRTFM::Testing::Commit([&] { ClearTimer(TimerManager, TimerHandle); ClearTimer(TimerManager, TimerHandle); }); })
970 Вызывает Tick(TimerManager)
972 Возвращает true
```

<a id="sym-1356432"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4002::__anon769a609c4102

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 961 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4002::__anon769a609c4102
```

Лямбда AST · строки 961–968

```
960 Захват лямбды — [&]
962 Вызывает AutoRTFM::Testing::Commit([&] { ClearTimer(TimerManager, TimerHandle); ClearTimer(TimerManager, TimerHandle); })
```

<a id="sym-1356433"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4002::__anon769a609c4102::__anon769a609c4202

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 963 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4002::__anon769a609c4102::__anon769a609c4202
```

Лямбда AST · строки 963–967

```
962 Захват лямбды — [&]
964 Вызывает ClearTimer(TimerManager, TimerHandle)
966 Вызывает ClearTimer(TimerManager, TimerHandle)
```

<a id="sym-1356434"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4302

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 976 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4302(FTimerManager& TimerManager)
```

Лямбда AST · строки 976–999

```
975 Захват лямбды — [&]
977 Вызывает TimerManager.Tick(1000.0f)
979 Объявляет — FTimer EarlyTimer{};
980 Вызывает TimerManager.SetTimer(EarlyTimer.Handle, EarlyTimer.Callback(), /* InRate */ 1.0f, FTimerManagerTimerParameters{})
983 Объявляет — FTimer LateTimer{};
984 Вызывает AutoRTFM::Testing::Commit([&] { TimerManager.SetTimer(LateTimer.Handle, LateTimer.Callback(), /* InRate */ 1000.0f, FTimerManagerTimerParameters{}); // LateTimer.ExpireTime = InternalTime(1000.0f) + InRate(1000.0) })
993 Вызывает Tick(TimerManager)
995 Вызывает check(EarlyTimer.bCalled)
996 Вызывает check(!LateTimer.bCalled)
998 Возвращает true
```

<a id="sym-1356435"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4302::__anon769a609c4402

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 985 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4302::__anon769a609c4402
```

Лямбда AST · строки 985–988

```
984 Захват лямбды — [&]
986 Вызывает TimerManager.SetTimer(LateTimer.Handle, LateTimer.Callback(), /* InRate */ 1000.0f, FTimerManagerTimerParameters{})
```

<a id="sym-1356436"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4502

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 1005 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4502(FTimerManager& TimerManager)
```

Лямбда AST · строки 1005–1008

```
1004 Захват лямбды — [&]
1006 Операция — GFrameCounter++
1007 Вызывает TimerManager.Tick(1.5f)
```

<a id="sym-1356437"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4602

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 1011 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4602(FTimerManager& TimerManager)
```

Лямбда AST · строки 1011–1033

```
1010 Захват лямбды — [&]
1012 Объявляет — constexpr size_t NumTimers = 16;
1013 Объявляет — FTimer Timers[NumTimers]{};
1015 Вызывает AutoRTFM::Testing::Commit([&] { for (FTimer& Timer : Timers) { Timer.Handle = TimerManager.SetTimerForNextTick(Timer.Callback()); } })
1025 Вызывает SingleTick(TimerManager)
1027 Перебор — for (FTimer const& Timer : Timers)
1029   Вызывает check(Timer.bCalled)
1032 Возвращает true
```

<a id="sym-1356438"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4602::__anon769a609c4702

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 1016 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4602::__anon769a609c4702
```

Лямбда AST · строки 1016–1021

```
1015 Захват лямбды — [&]
1017 Перебор — for (FTimer& Timer : Timers)
1019   Записывает в Timer.Handle значение TimerManager.SetTimerForNextTick(Timer.Callback())
```

<a id="sym-1356439"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4802

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 1036 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4802(FTimerManager& TimerManager)
```

Лямбда AST · строки 1036–1055

```
1035 Захват лямбды — [&]
1039 Объявляет — FTimer OpenTimer{};
1040 Объявляет — FTimer ClosedTimer{};
1042 Записывает в OpenTimer.Handle значение TimerManager.SetTimerForNextTick(OpenTimer.Callback())
1044 Вызывает AutoRTFM::Testing::Commit([&] { ClosedTimer.Handle = TimerManager.SetTimerForNextTick(ClosedTimer.Callback()); })
1049 Вызывает SingleTick(TimerManager)
1051 Вызывает check(OpenTimer.bCalled)
1052 Вызывает check(ClosedTimer.bCalled)
1054 Возвращает true
```

<a id="sym-1356440"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4802::__anon769a609c4902

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 1045 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4802::__anon769a609c4902
```

Лямбда AST · строки 1045–1047

```
1044 Захват лямбды — [&]
1046 Записывает в ClosedTimer.Handle значение TimerManager.SetTimerForNextTick(ClosedTimer.Callback())
```

<a id="sym-1356441"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4a02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 1058 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4a02(FTimerManager& TimerManager)
```

Лямбда AST · строки 1058–1080

```
1057 Захват лямбды — [&]
1061 Объявляет — FTimer OpenTimer{};
1062 Объявляет — FTimer ClosedTimer{};
1064 Вызывает AutoRTFM::Testing::Commit([&] { AutoRTFM::Open([&] { OpenTimer.Handle = TimerManager.SetTimerForNextTick(OpenTimer.Callback()); }); ClosedTimer.Handle = TimerManager.SetTimerForNextTick(ClosedTimer.Callback()); })
1074 Вызывает SingleTick(TimerManager)
1076 Вызывает check(OpenTimer.bCalled)
1077 Вызывает check(ClosedTimer.bCalled)
1079 Возвращает true
```

<a id="sym-1356442"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4a02::__anon769a609c4b02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 1065 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4a02::__anon769a609c4b02
```

Лямбда AST · строки 1065–1072

```
1064 Захват лямбды — [&]
1066 Вызывает AutoRTFM::Open([&] { OpenTimer.Handle = TimerManager.SetTimerForNextTick(OpenTimer.Callback()); })
1071 Записывает в ClosedTimer.Handle значение TimerManager.SetTimerForNextTick(ClosedTimer.Callback())
```

<a id="sym-1356443"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4a02::__anon769a609c4b02::__anon769a609c4c02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 1067 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4a02::__anon769a609c4b02::__anon769a609c4c02
```

Лямбда AST · строки 1067–1069

```
1066 Захват лямбды — [&]
1068 Записывает в OpenTimer.Handle значение TimerManager.SetTimerForNextTick(OpenTimer.Callback())
```

<a id="sym-1356444"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4d02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 1083 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4d02(FTimerManager& TimerManager)
```

Лямбда AST · строки 1083–1112

```
1082 Захват лямбды — [&]
1086 Объявляет — constexpr size_t NumTransactions = 8;
1087 Объявляет — constexpr size_t NumTimersPerTransaction = 4;
1088 Объявляет — FTimer Timers[NumTransactions][NumTimersPerTransaction]{};
1090 Цикл — for (size_t T = 0; T < NumTransactions; T++)
1092   Вызывает AutoRTFM::Testing::Commit([&] { for (FTimer& Timer : Timers[T]) { Timer.Handle = TimerManager.SetTimerForNextTick(Timer.Callback()); } })
1101 Вызывает SingleTick(TimerManager)
1103 Цикл — for (size_t T = 0; T < NumTransactions; T++)
1105   Перебор — for (FTimer const& Timer : Timers[T])
1107     Вызывает check(Timer.bCalled)
1111 Возвращает true
```

<a id="sym-1356445"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4d02::__anon769a609c4e02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 1093 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4d02::__anon769a609c4e02
```

Лямбда AST · строки 1093–1098

```
1092 Захват лямбды — [&]
1094 Перебор — for (FTimer& Timer : Timers[T])
1096   Записывает в Timer.Handle значение TimerManager.SetTimerForNextTick(Timer.Callback())
```

<a id="sym-1356446"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4f02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 1115 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4f02(FTimerManager& TimerManager)
```

Лямбда AST · строки 1115–1123

```
1114 Захват лямбды — [&]
1116 Вызывает AutoRTFM::Testing::Commit([&] { FTimerHandle InvalidHandle; TimerManager.ClearTimer(InvalidHandle); })
1122 Возвращает true
```

<a id="sym-1356447"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4f02::__anon769a609c5002

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 1117 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c4f02::__anon769a609c5002
```

Лямбда AST · строки 1117–1120

```
1116 Захват лямбды — [&]
1118 Объявляет — FTimerHandle InvalidHandle;
1119 Вызывает TimerManager.ClearTimer(InvalidHandle)
```

<a id="sym-1356448"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c5102

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 1126 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c5102(FTimerManager& TimerManager)
```

Лямбда AST · строки 1126–1135

```
1125 Захват лямбды — [&]
1127 Вызывает AutoRTFM::Testing::Abort([&] { FTimerHandle InvalidHandle; TimerManager.ClearTimer(InvalidHandle); AutoRTFM::AbortTransaction(); })
1134 Возвращает true
```

<a id="sym-1356449"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c5102::__anon769a609c5202

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 1128 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c5102::__anon769a609c5202
```

Лямбда AST · строки 1128–1132

```
1127 Захват лямбды — [&]
1129 Объявляет — FTimerHandle InvalidHandle;
1130 Вызывает TimerManager.ClearTimer(InvalidHandle)
1131 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356450"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c5302

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 1138 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c5302(FTimerManager& TimerManager)
```

Лямбда AST · строки 1138–1146

```
1137 Захват лямбды — [&]
1139 Вызывает AutoRTFM::Testing::Commit([&] { FTimerHandle InvalidHandle; TimerManager.PauseTimer(InvalidHandle); })
1145 Возвращает true
```

<a id="sym-1356451"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c5302::__anon769a609c5402

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 1140 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c5302::__anon769a609c5402
```

Лямбда AST · строки 1140–1143

```
1139 Захват лямбды — [&]
1141 Объявляет — FTimerHandle InvalidHandle;
1142 Вызывает TimerManager.PauseTimer(InvalidHandle)
```

<a id="sym-1356452"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c5502

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 1149 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c5502(FTimerManager& TimerManager)
```

Лямбда AST · строки 1149–1158

```
1148 Захват лямбды — [&]
1150 Вызывает AutoRTFM::Testing::Abort([&] { FTimerHandle InvalidHandle; TimerManager.PauseTimer(InvalidHandle); AutoRTFM::AbortTransaction(); })
1157 Возвращает true
```

<a id="sym-1356453"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c5502::__anon769a609c5602

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 1151 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c5502::__anon769a609c5602
```

Лямбда AST · строки 1151–1155

```
1150 Захват лямбды — [&]
1152 Объявляет — FTimerHandle InvalidHandle;
1153 Вызывает TimerManager.PauseTimer(InvalidHandle)
1154 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356454"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c5702

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 1161 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c5702(FTimerManager& TimerManager)
```

Лямбда AST · строки 1161–1169

```
1160 Захват лямбды — [&]
1162 Вызывает AutoRTFM::Testing::Commit([&] { FTimerHandle InvalidHandle; TimerManager.UnPauseTimer(InvalidHandle); })
1168 Возвращает true
```

<a id="sym-1356455"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c5702::__anon769a609c5802

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 1163 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c5702::__anon769a609c5802
```

Лямбда AST · строки 1163–1166

```
1162 Захват лямбды — [&]
1164 Объявляет — FTimerHandle InvalidHandle;
1165 Вызывает TimerManager.UnPauseTimer(InvalidHandle)
```

<a id="sym-1356456"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c5902

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 1171 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c5902(FTimerManager& TimerManager)
```

Лямбда AST · строки 1171–1180

```
1170 Захват лямбды — [&]
1172 Вызывает AutoRTFM::Testing::Abort([&] { FTimerHandle InvalidHandle; TimerManager.UnPauseTimer(InvalidHandle); AutoRTFM::AbortTransaction(); })
1179 Возвращает true
```

<a id="sym-1356457"></a>

## FAutoRTFMTimerManagerTest::RunTest::__anon769a609c5902::__anon769a609c5a02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTimerManagerTests.cpp, строка 1173 · function

```
FAutoRTFMTimerManagerTest::RunTest::__anon769a609c5902::__anon769a609c5a02
```

Лямбда AST · строки 1173–1177

```
1172 Захват лямбды — [&]
1174 Объявляет — FTimerHandle InvalidHandle;
1175 Вызывает TimerManager.UnPauseTimer(InvalidHandle)
1176 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356458"></a>

## FAutoRTFMTraceFilterTests::RunTest

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTraceFilterTests.cpp, строка 12 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAutoRTFMTraceFilterTests,"AutoRTFM + FTraceFilter",EAutomationTestFlags::EngineFilter|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ServerContext|EAutomationTestFlags::CommandletContext)bool FAutoRTFMTraceFilterTests::RunTest(const FString & Parameters)
```

AST · строки 12–195

```
14 Если (!AutoRTFM::ForTheRuntime::IsAutoRTFMRuntimeEnabled())
16   Вызывает ExecutionInfo.AddEvent(FAutomationEvent(EAutomationEventType::Info, TEXT("SKIPPED 'FAutoRTFMTraceFilterTests' test. AutoRTFM disabled.")))
17   Возвращает true
20 Ветка препроцессора — #if TRACE_FILTERING_ENABLED
22   Объявляет — UAutoRTFMTestObject* Object = NewObject<UAutoRTFMTestObject>();
24   Вызывает FTraceFilter::SetObjectIsTraceable(Object, false)
25   Вызывает TestFalseExpr(FTraceFilter::IsObjectTraceable(Object))
27   Объявляет — AutoRTFM::ETransactionResult Result = AutoRTFM::Transact([&] { FTraceFilter::SetObjectIsTraceable(Object, true); AutoRTFM::AbortTransaction(); });
33   Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::AbortedByRequest == Result)
34   Вызывает TestFalseExpr(FTraceFilter::IsObjectTraceable(Object))
36   Записывает в Result значение AutoRTFM::Transact([&] { FTraceFilter::SetObjectIsTraceable(Object, true); })
41   Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::Committed == Result)
42   Вызывает TestTrueExpr(FTraceFilter::IsObjectTraceable(Object))
44   Записывает в Result значение AutoRTFM::Transact([&] { AutoRTFM::OnAbort([Object] { FTraceFilter::SetObjectIsTraceable(Object, false); }); AutoRTFM::AbortTransaction(); })
54   Вызывает TestFalseExpr(FTraceFilter::IsObjectTraceable(Object))
56   Записывает в Result значение AutoRTFM::Transact([&] { AutoRTFM::OnCommit([Object] { FTraceFilter::SetObjectIsTraceable(Object, true); }); })
64   Вызывает TestTrueExpr(FTraceFilter::IsObjectTraceable(Object))
66   Вызывает FTraceFilter::SetObjectIsTraceable(Object, false)
67   Вызывает TestFalseExpr(FTraceFilter::IsObjectTraceable(Object))
69   Объявляет — UAutoRTFMTestObject* Other = NewObject<UAutoRTFMTestObject>();
70   Объявляет — UAutoRTFMTestObject* Another = NewObject<UAutoRTFMTestObject>();
72   Вызывает FTraceFilter::SetObjectIsTraceable(Other, false)
73   Вызывает TestFalseExpr(FTraceFilter::IsObjectTraceable(Other))
75   Записывает в Result значение AutoRTFM::Transact([&] { AutoRTFM::OnAbort([&] { FTraceFilter::SetObjectIsTraceable(Other, true); }); FTraceFilter::SetObjectIsTraceable(Object, true); AutoRTFM::OnAbort([&] { FTraceFilter::SetObjectIsTraceable(Another, true); }); AutoRTFM::AbortTransaction(); })
92   Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::AbortedByRequest == Result)
93   Вызывает TestFalseExpr(FTraceFilter::IsObjectTraceable(Object))
94   Вызывает TestTrueExpr(FTraceFilter::IsObjectTraceable(Other))
95   Вызывает TestTrueExpr(FTraceFilter::IsObjectTraceable(Another))
97   Записывает в Result значение AutoRTFM::Transact([&] { AutoRTFM::OnCommit([&] { FTraceFilter::SetObjectIsTraceable(Other, false); }); FTraceFilter::SetObjectIsTraceable(Object, true); AutoRTFM::OnCommit([&] { FTraceFilter::SetObjectIsTraceable(Another, false); }); })
112   Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::Committed == Result)
113   Вызывает TestTrueExpr(FTraceFilter::IsObjectTraceable(Object))
114   Вызывает TestFalseExpr(FTraceFilter::IsObjectTraceable(Other))
115   Вызывает TestFalseExpr(FTraceFilter::IsObjectTraceable(Another))
119   Объявляет — UAutoRTFMTestObject* Object = NewObject<UAutoRTFMTestObject>();
121   Вызывает FTraceFilter::SetObjectIsTraceable(Object, false)
122   Вызывает TestFalseExpr(FTraceFilter::IsObjectTraceable(Object))
124   Вызывает FTraceFilter::MarkObjectTraceable(Object)
125   Вызывает TestTrueExpr(FTraceFilter::IsObjectTraceable(Object))
127   Вызывает FTraceFilter::SetObjectIsTraceable(Object, false)
128   Вызывает TestFalseExpr(FTraceFilter::IsObjectTraceable(Object))
130   Объявляет — AutoRTFM::ETransactionResult Result = AutoRTFM::Transact([&] { FTraceFilter::MarkObjectTraceable(Object); AutoRTFM::AbortTransaction(); });
136   Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::AbortedByRequest == Result)
137   Вызывает TestFalseExpr(FTraceFilter::IsObjectTraceable(Object))
139   Записывает в Result значение AutoRTFM::Transact([&] { FTraceFilter::MarkObjectTraceable(Object); })
144   Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::Committed == Result)
145   Вызывает TestTrueExpr(FTraceFilter::IsObjectTraceable(Object))
147   Вызывает FTraceFilter::SetObjectIsTraceable(Object, false)
148   Вызывает TestFalseExpr(FTraceFilter::IsObjectTraceable(Object))
150   Записывает в Result значение AutoRTFM::Transact([&] { AutoRTFM::OnAbort([Object] { FTraceFilter::MarkObjectTraceable(Object); }); AutoRTFM::AbortTransaction(); })
160   Вызывает TestTrueExpr(FTraceFilter::IsObjectTraceable(Object))
162   Вызывает FTraceFilter::SetObjectIsTraceable(Object, false)
163   Вызывает TestFalseExpr(FTraceFilter::IsObjectTraceable(Object))
165   Записывает в Result значение AutoRTFM::Transact([&] { AutoRTFM::OnCommit([Object] { FTraceFilter::MarkObjectTraceable(Object); }); })
173   Вызывает TestTrueExpr(FTraceFilter::IsObjectTraceable(Object))
177   Объявляет — UAutoRTFMTestObject* Object = NewObject<UAutoRTFMTestObject>();
179   Объявляет — bool bTraceable = true;
181   Объявляет — AutoRTFM::ETransactionResult Result = AutoRTFM::Transact([&] { bTraceable = FTraceFilter::IsObjectTraceable(Object); });
186   Вызывает TestTrueExpr(AutoRTFM::ETransactionResult::Committed == Result)
187   Вызывает TestTrueExpr(FTraceFilter::IsObjectTraceable(Object) == bTraceable)
190   Возвращает true
191   Ветка препроцессора — #else
192     Вызывает ExecutionInfo.AddEvent(FAutomationEvent(EAutomationEventType::Info, TEXT("SKIPPED 'FAutoRTFMTraceFilterTests' test. Trace filtering disabled.")))
193     Возвращает true
```

<a id="sym-1356459"></a>

## FAutoRTFMTraceFilterTests::RunTest::__anona37d49950102

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTraceFilterTests.cpp, строка 28 · function

```
FAutoRTFMTraceFilterTests::RunTest::__anona37d49950102
```

Лямбда AST · строки 28–31

```
27 Захват лямбды — [&]
29 Вызывает FTraceFilter::SetObjectIsTraceable(Object, true)
30 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356460"></a>

## FAutoRTFMTraceFilterTests::RunTest::__anona37d49950202

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTraceFilterTests.cpp, строка 37 · function

```
FAutoRTFMTraceFilterTests::RunTest::__anona37d49950202
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — [&]
38 Вызывает FTraceFilter::SetObjectIsTraceable(Object, true)
```

<a id="sym-1356461"></a>

## FAutoRTFMTraceFilterTests::RunTest::__anona37d49950302

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTraceFilterTests.cpp, строка 45 · function

```
FAutoRTFMTraceFilterTests::RunTest::__anona37d49950302
```

Лямбда AST · строки 45–52

```
44 Захват лямбды — [&]
46 Вызывает AutoRTFM::OnAbort([Object] { FTraceFilter::SetObjectIsTraceable(Object, false); })
51 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356462"></a>

## FAutoRTFMTraceFilterTests::RunTest::__anona37d49950302::__anona37d49950402

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTraceFilterTests.cpp, строка 47 · function

```
FAutoRTFMTraceFilterTests::RunTest::__anona37d49950302::__anona37d49950402
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [Object]
48 Вызывает FTraceFilter::SetObjectIsTraceable(Object, false)
```

<a id="sym-1356463"></a>

## FAutoRTFMTraceFilterTests::RunTest::__anona37d49950502

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTraceFilterTests.cpp, строка 57 · function

```
FAutoRTFMTraceFilterTests::RunTest::__anona37d49950502
```

Лямбда AST · строки 57–62

```
56 Захват лямбды — [&]
58 Вызывает AutoRTFM::OnCommit([Object] { FTraceFilter::SetObjectIsTraceable(Object, true); })
```

<a id="sym-1356464"></a>

## FAutoRTFMTraceFilterTests::RunTest::__anona37d49950502::__anona37d49950602

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTraceFilterTests.cpp, строка 59 · function

```
FAutoRTFMTraceFilterTests::RunTest::__anona37d49950502::__anona37d49950602
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — [Object]
60 Вызывает FTraceFilter::SetObjectIsTraceable(Object, true)
```

<a id="sym-1356465"></a>

## FAutoRTFMTraceFilterTests::RunTest::__anona37d49950702

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTraceFilterTests.cpp, строка 76 · function

```
FAutoRTFMTraceFilterTests::RunTest::__anona37d49950702
```

Лямбда AST · строки 76–90

```
75 Захват лямбды — [&]
77 Вызывает AutoRTFM::OnAbort([&] { FTraceFilter::SetObjectIsTraceable(Other, true); })
82 Вызывает FTraceFilter::SetObjectIsTraceable(Object, true)
84 Вызывает AutoRTFM::OnAbort([&] { FTraceFilter::SetObjectIsTraceable(Another, true); })
89 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356466"></a>

## FAutoRTFMTraceFilterTests::RunTest::__anona37d49950702::__anona37d49950802

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTraceFilterTests.cpp, строка 78 · function

```
FAutoRTFMTraceFilterTests::RunTest::__anona37d49950702::__anona37d49950802
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [&]
79 Вызывает FTraceFilter::SetObjectIsTraceable(Other, true)
```

<a id="sym-1356467"></a>

## FAutoRTFMTraceFilterTests::RunTest::__anona37d49950702::__anona37d49950902

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTraceFilterTests.cpp, строка 85 · function

```
FAutoRTFMTraceFilterTests::RunTest::__anona37d49950702::__anona37d49950902
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — [&]
86 Вызывает FTraceFilter::SetObjectIsTraceable(Another, true)
```

<a id="sym-1356468"></a>

## FAutoRTFMTraceFilterTests::RunTest::__anona37d49950a02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTraceFilterTests.cpp, строка 98 · function

```
FAutoRTFMTraceFilterTests::RunTest::__anona37d49950a02
```

Лямбда AST · строки 98–110

```
97 Захват лямбды — [&]
99 Вызывает AutoRTFM::OnCommit([&] { FTraceFilter::SetObjectIsTraceable(Other, false); })
104 Вызывает FTraceFilter::SetObjectIsTraceable(Object, true)
106 Вызывает AutoRTFM::OnCommit([&] { FTraceFilter::SetObjectIsTraceable(Another, false); })
```

<a id="sym-1356469"></a>

## FAutoRTFMTraceFilterTests::RunTest::__anona37d49950a02::__anona37d49950b02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTraceFilterTests.cpp, строка 100 · function

```
FAutoRTFMTraceFilterTests::RunTest::__anona37d49950a02::__anona37d49950b02
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — [&]
101 Вызывает FTraceFilter::SetObjectIsTraceable(Other, false)
```

<a id="sym-1356470"></a>

## FAutoRTFMTraceFilterTests::RunTest::__anona37d49950a02::__anona37d49950c02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTraceFilterTests.cpp, строка 107 · function

```
FAutoRTFMTraceFilterTests::RunTest::__anona37d49950a02::__anona37d49950c02
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — [&]
108 Вызывает FTraceFilter::SetObjectIsTraceable(Another, false)
```

<a id="sym-1356471"></a>

## FAutoRTFMTraceFilterTests::RunTest::__anona37d49950d02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTraceFilterTests.cpp, строка 131 · function

```
FAutoRTFMTraceFilterTests::RunTest::__anona37d49950d02
```

Лямбда AST · строки 131–134

```
130 Захват лямбды — [&]
132 Вызывает FTraceFilter::MarkObjectTraceable(Object)
133 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356472"></a>

## FAutoRTFMTraceFilterTests::RunTest::__anona37d49950e02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTraceFilterTests.cpp, строка 140 · function

```
FAutoRTFMTraceFilterTests::RunTest::__anona37d49950e02
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — [&]
141 Вызывает FTraceFilter::MarkObjectTraceable(Object)
```

<a id="sym-1356473"></a>

## FAutoRTFMTraceFilterTests::RunTest::__anona37d49950f02

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTraceFilterTests.cpp, строка 151 · function

```
FAutoRTFMTraceFilterTests::RunTest::__anona37d49950f02
```

Лямбда AST · строки 151–158

```
150 Захват лямбды — [&]
152 Вызывает AutoRTFM::OnAbort([Object] { FTraceFilter::MarkObjectTraceable(Object); })
157 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356474"></a>

## FAutoRTFMTraceFilterTests::RunTest::__anona37d49950f02::__anona37d49951002

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTraceFilterTests.cpp, строка 153 · function

```
FAutoRTFMTraceFilterTests::RunTest::__anona37d49950f02::__anona37d49951002
```

Лямбда AST · строки 153–155

```
152 Захват лямбды — [Object]
154 Вызывает FTraceFilter::MarkObjectTraceable(Object)
```

<a id="sym-1356475"></a>

## FAutoRTFMTraceFilterTests::RunTest::__anona37d49951102

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTraceFilterTests.cpp, строка 166 · function

```
FAutoRTFMTraceFilterTests::RunTest::__anona37d49951102
```

Лямбда AST · строки 166–171

```
165 Захват лямбды — [&]
167 Вызывает AutoRTFM::OnCommit([Object] { FTraceFilter::MarkObjectTraceable(Object); })
```

<a id="sym-1356476"></a>

## FAutoRTFMTraceFilterTests::RunTest::__anona37d49951102::__anona37d49951202

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTraceFilterTests.cpp, строка 168 · function

```
FAutoRTFMTraceFilterTests::RunTest::__anona37d49951102::__anona37d49951202
```

Лямбда AST · строки 168–170

```
167 Захват лямбды — [Object]
169 Вызывает FTraceFilter::MarkObjectTraceable(Object)
```

<a id="sym-1356477"></a>

## FAutoRTFMTraceFilterTests::RunTest::__anona37d49951302

Source/Runtime/Engine/Private/Tests/AutoRTFM/AutoRTFMTraceFilterTests.cpp, строка 182 · function

```
FAutoRTFMTraceFilterTests::RunTest::__anona37d49951302
```

Лямбда AST · строки 182–184

```
181 Захват лямбды — [&]
183 Записывает в bTraceable значение FTraceFilter::IsObjectTraceable(Object)
```

<a id="sym-1356478"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 32 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogEngineAutomationLatentCommand,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1356479"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 33 · prototype

```
DEFINE_LOG_CATEGORY(LogEditorAutomationTests)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1356480"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY(LogEngineAutomationTests)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1356481"></a>

## FTestWorldWrapper::~FTestWorldWrapper

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 50 · function

```
FTestWorldWrapper::~FTestWorldWrapper()
```

AST · строки 50–57

```
53 Если (UObjectInitialized() && !IsEngineExitRequested())
55   Вызывает DestroyTestWorld(false)
```

<a id="sym-1356482"></a>

## FTestWorldWrapper::CreateTestWorld

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 59 · function

```
bool FTestWorldWrapper::CreateTestWorld(EWorldType::Type WorldType)
```

AST · строки 59–115

```
61 Если (TestWorld != nullptr)
63   Вызывает ReportFailure(TEXT("TestWorld already exists in CreateTestWorld!"))
64   Возвращает false
67 Объявляет — UGameInstance* TestGameInstance = nullptr;
69 Выбор ветви — switch (WorldType)
71   Ветка EWorldType::Game
73     Записывает в TestGameInstance значение NewObject<UGameInstance>(GEngine)
74     Выходит из ближайшего цикла или switch — break;
76   Ветка EWorldType::Editor
77   Ветка EWorldType::EditorPreview
78   Ветка EWorldType::GamePreview
79   Ветка EWorldType::GameRPC
80   Ветка EWorldType::Inactive
82     Выходит из ближайшего цикла или switch — break;
84   Ветка EWorldType::PIE
85   Ветка default
86     Вызывает ensureMsgf(false, TEXT("Unsupported world type in CreateTestWorld"))
87     Вызывает ReportFailure(TEXT("Unsupported world type in CreateTestWorld"))
88     Возвращает false
91 Записывает в TestWorld значение UWorld::CreateWorld(WorldType, false)
93 Если (!TestWorld)
95   Вызывает ReportFailure(TEXT("Failed to create world in CreateTestWorld"))
96   Возвращает false
100 Вызывает TestWorld->SetShouldTick(false)
101 Вызывает TestWorld->AddToRoot()
103 Объявляет — FWorldContext& WorldContext = GEngine->CreateNewWorldContext(WorldType);
104 Записывает в WorldContext.OwningGameInstance значение TestGameInstance
106 Вызывает TestWorld->SetGameInstance(TestGameInstance)
107 Вызывает WorldContext.SetCurrentWorld(TestWorld)
109 Если (TestGameInstance)
111   Вызывает TestGameInstance->Init()
114 Возвращает true
```

<a id="sym-1356483"></a>

## FTestWorldWrapper::DestroyTestWorld

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 117 · function

```
bool FTestWorldWrapper::DestroyTestWorld(bool bForceGarbageCollect)
```

AST · строки 117–147

```
119 Если (TestWorld == nullptr)
121   Вызывает ReportFailure(TEXT("TestWorld does not exist in DestroyTestWorld!"))
122   Возвращает false
126 Вызывает EndPlayInTestWorld()
128 Вызывает TestWorld->RemoveFromRoot()
129 Если (TestWorld->GetGameInstance() != nullptr)
131   Вызывает TestWorld->GetGameInstance()->Shutdown()
134 Вызывает GEngine->DestroyWorldContext(TestWorld)
135 Вызывает TestWorld->DestroyWorld(false)
136 Записывает в TestWorld значение nullptr
138 Если (bForceGarbageCollect)
140   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
143   Вызывает GEngine->CheckAndHandleStaleWorldObjectReferences()
146 Возвращает true
```

<a id="sym-1356484"></a>

## FTestWorldWrapper::BeginPlayInTestWorld

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 149 · function

```
bool FTestWorldWrapper::BeginPlayInTestWorld()
```

AST · строки 149–197

```
151 Если (TestWorld == nullptr)
153   Вызывает ReportFailure(TEXT("TestWorld does not exist in BeginPlayInTestWorld!"))
154   Возвращает false
157 Если (TestWorld->HasBegunPlay())
159   Вызывает ReportFailure(TEXT("TestWorld has already begin play in BeginPlayInTestWorld!"))
160   Возвращает false
163 Записывает в CachedFrameCounter значение GFrameCounter
165 Объявляет — FURL URL;
166 Если (TestWorld->GetGameInstance())
169   Вызывает TestWorld->SetGameMode(URL)
171   Если (!TestWorld->GetAuthGameMode())
173     Вызывает ReportFailure(TEXT("BeginPlayInTestWorld failed to create GameMode"))
174     Возвращает false
177   Если (!TestWorld->GetWorldSettings())
179     Вызывает ReportFailure(TEXT("BeginPlayInTestWorld failed to create WorldSettings"))
180     Возвращает false
184 Вызывает TestWorld->InitializeActorsForPlay(URL)
185 Вызывает TestWorld->BeginPlay()
187 Если (TestWorld->GetGameInstance())
189   Если (!TestWorld->GetGameState())
191     Вызывает ReportFailure(TEXT("BeginPlayInTestWorld failed to create GameState"))
192     Возвращает false
196 Возвращает true
```

<a id="sym-1356485"></a>

## FTestWorldWrapper::EndPlayInTestWorld

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 199 · function

```
bool FTestWorldWrapper::EndPlayInTestWorld()
```

AST · строки 199–218

```
201 Если (!TestWorld)
203   Вызывает ReportFailure(TEXT("Failed to find world in EndPlayInTestWorld"))
204   Возвращает false
208 Если (TestWorld->HasBegunPlay())
210   Вызывает TestWorld->BeginTearingDown()
211   Вызывает TestWorld->EndPlay(EEndPlayReason::Quit)
214   Записывает в GFrameCounter значение CachedFrameCounter
217 Возвращает true
```

<a id="sym-1356486"></a>

## FTestWorldWrapper::TickTestWorld

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 220 · function

```
bool FTestWorldWrapper::TickTestWorld(float DeltaTime)
```

AST · строки 220–236

```
222 Если (!TestWorld)
224   Вызывает ReportFailure(TEXT("Failed to find world in TickTestWorld"))
225   Возвращает false
228 Вызывает TestWorld->Tick(LEVELTICK_All, DeltaTime)
229 Если (TestWorld->HasBegunPlay())
232   Операция — GFrameCounter++
235 Возвращает true
```

<a id="sym-1356487"></a>

## FTestWorldWrapper::ReportFailure

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 238 · function

```
void FTestWorldWrapper::ReportFailure(const TCHAR * ErrorMessage)
```

Передаёт управление FailureErrors.Emplace с аргументами ErrorMessage. Сам вызов записан как отдельная инструкция.

AST · строки 238–241

```
240 Вызывает FailureErrors.Emplace(ErrorMessage)
```

<a id="sym-1356488"></a>

## FTestWorldWrapper::ClearFailureState

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 243 · function

```
void FTestWorldWrapper::ClearFailureState()
```

Передаёт управление FailureErrors.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает FailureErrors.Reset()
```

<a id="sym-1356489"></a>

## FTestWorldWrapper::HasFailed

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 248 · function

```
bool FTestWorldWrapper::HasFailed() const
```

AST · строки 248–251

```
250 Возвращает FailureErrors.Num() > 0
```

<a id="sym-1356490"></a>

## FTestWorldWrapper::AppendErrorMessages

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 253 · function

```
void FTestWorldWrapper::AppendErrorMessages(TArray<FString> & OutErrorMessages) const
```

Передаёт управление OutErrorMessages.Append с аргументами FailureErrors. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает OutErrorMessages.Append(FailureErrors)
```

<a id="sym-1356491"></a>

## FTestWorldWrapper::ForwardErrorMessages

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 258 · function

```
void FTestWorldWrapper::ForwardErrorMessages(FAutomationTestBase * AutomationTest) const
```

AST · строки 258–269

```
260 Если (HasFailed())
262   Объявляет — TArray<FString> FailureMessages;
263   Вызывает AppendErrorMessages(FailureMessages)
264   Перебор — for (const FString& Failure : FailureMessages)
266     Вызывает AutomationTest->AddError(Failure)
```

<a id="sym-1356492"></a>

## FTestConsoleVariable::FTestConsoleVariable

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 274 · function

```
FTestConsoleVariable::FTestConsoleVariable(const FString & InConsoleVariableName)
```

AST · строки 274–278

```
275 Инициализирует — : bModified(false) , ConsoleVariableName(InConsoleVariableName)
277 Пустое тело функции.
```

<a id="sym-1356493"></a>

## FTestConsoleVariable::FTestConsoleVariable

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 280 · function

```
FTestConsoleVariable::FTestConsoleVariable(FTestConsoleVariable && Other)
```

AST · строки 280–287

```
281 Инициализирует — : bModified(MoveTemp(Other.bModified)) , ConsoleVariableName(MoveTemp(Other.ConsoleVariableName)) , OriginalValue(MoveTemp(Other.OriginalValue))
286 Записывает в Other.bModified значение false
```

<a id="sym-1356494"></a>

## FTestConsoleVariable::~FTestConsoleVariable

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 289 · function

```
FTestConsoleVariable::~FTestConsoleVariable()
```

Передаёт управление Restore без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 289–292

```
291 Вызывает Restore()
```

<a id="sym-1356495"></a>

## FTestConsoleVariable::Set

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 294 · function

```
void FTestConsoleVariable::Set(const FString & Value)
```

AST · строки 294–311

```
296 Объявляет — IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(*ConsoleVariableName);
297 Если (ensure(ConsoleVariable))
299   Если (!bModified)
301     Записывает в bModified значение true
302     Записывает в OriginalValue значение ConsoleVariable->GetString()
305   Вызывает ConsoleVariable->AsVariable()->SetWithCurrentPriority(*Value)
307   Ветка препроцессора — #if WITH_AUTOMATION_TESTS
308     Вызывает UE_LOGF(LogEngineAutomationTests, Verbose, "CVar '%ls' was set with the value '%ls'.", *ConsoleVariableName, *Value)
```

<a id="sym-1356496"></a>

## FTestConsoleVariable::Get

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 313 · function

```
FString FTestConsoleVariable::Get()
```

AST · строки 313–322

```
315 Объявляет — IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(*ConsoleVariableName);
316 Если (ensure(ConsoleVariable))
318   Возвращает ConsoleVariable->GetString()
321 Возвращает FString{}
```

<a id="sym-1356497"></a>

## FTestConsoleVariable::Restore

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 324 · function

```
void FTestConsoleVariable::Restore()
```

AST · строки 324–340

```
326 Если (bModified)
328   Объявляет — IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(*ConsoleVariableName);
329   Если (ensure(ConsoleVariable))
331     Вызывает ConsoleVariable->AsVariable()->SetWithCurrentPriority(*OriginalValue)
333     Ветка препроцессора — #if WITH_AUTOMATION_TESTS
334       Вызывает UE_LOGF(LogEngineAutomationTests, Verbose, "CVar '%ls' was restored with the original value '%ls'.", *ConsoleVariableName, *OriginalValue)
338   Записывает в bModified значение false
```

<a id="sym-1356498"></a>

## FScopedTestEnvironment::~FScopedTestEnvironment

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 347 · function

```
FScopedTestEnvironment::~FScopedTestEnvironment()
```

Передаёт управление Restore без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 347–350

```
349 Вызывает Restore()
```

<a id="sym-1356499"></a>

## FScopedTestEnvironment::Get

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 352 · function

```
TSharedPtr<FScopedTestEnvironment> FScopedTestEnvironment::Get()
```

AST · строки 352–365

```
354 Вызывает check(IsInGameThread())
356 Объявляет — TSharedPtr<FScopedTestEnvironment> Instance = EnvironmentInstance.Pin();
357 Если (!Instance.IsValid())
359   Записывает в Instance значение MakeShareable(new FScopedTestEnvironment())
360   Записывает в EnvironmentInstance значение Instance
363 Вызывает check(Instance.IsValid())
364 Возвращает Instance
```

<a id="sym-1356500"></a>

## FScopedTestEnvironment::SetConsoleVariableValue

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 367 · function

```
void FScopedTestEnvironment::SetConsoleVariableValue(const FString & ConsoleVariableName,const FString & Value)
```

AST · строки 367–381

```
369 Вызывает check(IsInGameThread())
371 Если (FTestConsoleVariable* Variable = Variables.Find(ConsoleVariableName))
373   Вызывает Variable->Set(Value)
375 Иначе
377   Объявляет — FTestConsoleVariable NewVariable(ConsoleVariableName);
378   Вызывает NewVariable.Set(Value)
379   Вызывает Variables.Emplace(ConsoleVariableName, MoveTemp(NewVariable))
```

<a id="sym-1356501"></a>

## FScopedTestEnvironment::TryGetConsoleVariableValue

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 383 · function

```
bool FScopedTestEnvironment::TryGetConsoleVariableValue(const FString & ConsoleVariableName,FString * OutValue)
```

AST · строки 383–397

```
385 Вызывает check(IsInGameThread())
387 Если (FTestConsoleVariable* Variable = Variables.Find(ConsoleVariableName))
389   Если (OutValue)
391     Записывает в *OutValue значение Variable->Get()
393   Возвращает true
396 Возвращает false
```

<a id="sym-1356502"></a>

## FScopedTestEnvironment::Restore

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 399 · function

```
void FScopedTestEnvironment::Restore()
```

AST · строки 399–407

```
401 Если (!Variables.IsEmpty())
403   Вызывает check(IsInGameThread())
405   Вызывает Variables.Empty()
```

<a id="sym-1356503"></a>

## AutomationCommon::GetRenderDetailsString

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 415 · function

```
FString AutomationCommon::GetRenderDetailsString()
```

AST · строки 415–456

```
417 Объявляет — FString HardwareDetailsString;
420 Объявляет — FString HardwareDetails = FHardwareInfo::GetHardwareDetailsString();
422 Объявляет — FString RHIString;
423 Объявляет — FString RHILookup = NAME_RHI.ToString() + TEXT("=");
424 Если ( FParse::Value(*HardwareDetails, *RHILookup, RHIString) )
426   Записывает в HardwareDetailsString значение ( HardwareDetailsString + TEXT("_") ) + RHIString
429 Объявляет — FString TextureFormatString;
430 Объявляет — FString TextureFormatLookup = NAME_TextureFormat.ToString() + TEXT("=");
431 Если ( FParse::Value(*HardwareDetails, *TextureFormatLookup, TextureFormatString) )
433   Записывает в HardwareDetailsString значение ( HardwareDetailsString + TEXT("_") ) + TextureFormatString
436 Объявляет — FString DeviceTypeString;
437 Объявляет — FString DeviceTypeLookup = NAME_DeviceType.ToString() + TEXT("=");
438 Если ( FParse::Value(*HardwareDetails, *DeviceTypeLookup, DeviceTypeString) )
440   Записывает в HardwareDetailsString значение ( HardwareDetailsString + TEXT("_") ) + DeviceTypeString
443 Объявляет — FString FeatureLevelString;
444 Вызывает GetFeatureLevelName(GMaxRHIFeatureLevel, FeatureLevelString)
446 Записывает в HardwareDetailsString значение ( HardwareDetailsString + TEXT("_") ) + FeatureLevelString
449 Если ( HardwareDetailsString.Len() > 0 )
452   Вызывает HardwareDetailsString.RightChopInline(1, EAllowShrinking::No)
455 Возвращает HardwareDetailsString
```

<a id="sym-1356504"></a>

## AutomationCommon::GetScreenshotPath

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 459 · function

```
FString AutomationCommon::GetScreenshotPath(const FString & TestName)
```

AST · строки 459–469

```
461 Объявляет — FString PathName = TestName / FPlatformProperties::IniPlatformName();
462 Записывает в PathName значение PathName + TEXT("/") + GetRenderDetailsString()
466 Объявляет — static FString UUID = FGuid::NewGuid().ToString(EGuidFormats::Short).ToLower();
468 Возвращает FString::Printf(TEXT("%s/%s.png"), *PathName, *UUID)
```

<a id="sym-1356505"></a>

## AutomationCommon::GetLocalPathForScreenshot

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 471 · function

```
FString AutomationCommon::GetLocalPathForScreenshot(const FString & InScreenshotName)
```

AST · строки 471–474

```
473 Возвращает FPaths::AutomationDir() + InScreenshotName
```

<a id="sym-1356506"></a>

## AutomationCommon::BuildScreenshotData

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 476 · function

```
FAutomationScreenshotData AutomationCommon::BuildScreenshotData(const FString & MapOrContext,const FString & TestName,const FString & ScreenShotName,int32 Width,int32 Height)
```

AST · строки 476–522

```
478 Объявляет — FAutomationScreenshotData Data;
480 Записывает в Data.ScreenShotName значение FPaths::MakeValidFileName(ScreenShotName, TEXT('_'))
481 Записывает в Data.Context значение MapOrContext
482 Записывает в Data.TestName значение TestName
483 Записывает в Data.Id значение FGuid::NewGuid()
484 Записывает в Data.Commit значение FEngineVersion::Current().HasChangelist() ? FString::FromInt(FEngineVersion::Current().GetChangelist()) : FString()
486 Записывает в Data.Width значение Width
487 Записывает в Data.Height значение Height
488 Записывает в Data.Platform значение FPlatformProperties::IniPlatformName()
489 Записывает в Data.Rhi значение FHardwareInfo::GetHardwareInfo(NAME_RHI)
490 Вызывает GetFeatureLevelName(GMaxRHIFeatureLevel, Data.FeatureLevel)
491 Записывает в Data.bIsStereo значение GEngine->StereoRenderingDevice.IsValid() ? GEngine->StereoRenderingDevice->IsStereoEnabled() : false
492 Записывает в Data.bIsSubstrate значение Substrate::IsSubstrateEnabled()
493 Записывает в Data.Vendor значение RHIVendorIdToString()
494 Записывает в Data.AdapterName значение GRHIAdapterName
495 Записывает в Data.AdapterInternalDriverVersion значение GRHIAdapterInternalDriverVersion
496 Записывает в Data.AdapterUserDriverVersion значение GRHIAdapterUserDriverVersion
497 Записывает в Data.UniqueDeviceId значение FPlatformMisc::GetDeviceId()
499 Объявляет — Scalability::FQualityLevels QualityLevels = Scalability::GetQualityLevels();
501 Записывает в Data.ResolutionQuality значение QualityLevels.ResolutionQuality
502 Записывает в Data.ViewDistanceQuality значение QualityLevels.ViewDistanceQuality
503 Записывает в Data.AntiAliasingQuality значение QualityLevels.AntiAliasingQuality
504 Записывает в Data.ShadowQuality значение QualityLevels.ShadowQuality
505 Записывает в Data.GlobalIlluminationQuality значение QualityLevels.GlobalIlluminationQuality
506 Записывает в Data.ReflectionQuality значение QualityLevels.ReflectionQuality
507 Записывает в Data.PostProcessQuality значение QualityLevels.PostProcessQuality
508 Записывает в Data.TextureQuality значение QualityLevels.TextureQuality
509 Записывает в Data.EffectsQuality значение QualityLevels.EffectsQuality
510 Записывает в Data.FoliageQuality значение QualityLevels.FoliageQuality
511 Записывает в Data.ShadingQuality значение QualityLevels.ShadingQuality
518 Объявляет — const FString MapAndTest = MapOrContext + TEXT("/") + Data.ScreenShotName;
519 Записывает в Data.ScreenshotPath значение GetScreenshotPath(MapAndTest)
521 Возвращает Data
```

<a id="sym-1356507"></a>

## AutomationCommon::CaptureFrameTrace

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 524 · function

```
TArray<uint8> AutomationCommon::CaptureFrameTrace(const FString & MapOrContext,const FString & TestName)
```

AST · строки 524–561

```
526 Объявляет — TArray<uint8> FrameTrace;
528 Если (CVarAutomationAllowFrameTraceCapture.GetValueOnGameThread() != 0 && IRenderCaptureProvider::IsAvailable() && FModuleManager::Get().IsModuleLoaded("RenderDocPlugin"))
532   Объявляет — const FString MapAndTest = MapOrContext / FPaths::MakeValidFileName(TestName, TEXT('_'));
533   Объявляет — FString ScreenshotPath = GetScreenshotPath(MapAndTest);
534   Объявляет — FString TempCaptureFilePath = FPaths::ChangeExtension(FPaths::ConvertRelativePathToFull(FPaths::AutomationDir() / TEXT("Incoming/") / ScreenshotPath), TEXT(".rdc"));
536   Вызывает UE_LOGF(LogEngineAutomationTests, Log, "Taking Frame Trace: %ls", *TempCaptureFilePath)
538   Вызывает IRenderCaptureProvider::Get().CaptureFrame(GEngine->GameViewport->Viewport, 0, TempCaptureFilePath)
539   Вызывает FlushRenderingCommands()
541   Объявляет — IPlatformFile& PlatformFileSystem = IPlatformFile::GetPlatformPhysical();
542   Если (PlatformFileSystem.FileExists(*TempCaptureFilePath))
545     Объявляет — TUniquePtr<IFileHandle> FileHandle(PlatformFileSystem.OpenRead(*TempCaptureFilePath));
547     Объявляет — int64 FileSize = FileHandle->Size();
548     Вызывает FrameTrace.SetNumUninitialized(FileSize)
549     Вызывает FileHandle->Read(FrameTrace.GetData(), FileSize)
552     Вызывает PlatformFileSystem.DeleteFile(*TempCaptureFilePath)
554   Иначе
556     Вызывает UE_LOGF(LogEngineAutomationTests, Warning, "Failed taking frame trace: %ls", *TempCaptureFilePath)
560 Возвращает FrameTrace
```

<a id="sym-1356508"></a>

## AutomationCommon::FindWidgetByTag

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 563 · function

```
SWidget * AutomationCommon::FindWidgetByTag(const FName Tag)
```

AST · строки 563–601

```
565 Объявляет — const FTagMetaData UniqueMetaData(Tag);
567 Объявляет — TArray<TSharedRef<SWindow>> Windows;
568 Вызывает FSlateApplication::Get().GetAllVisibleWindowsOrdered(/*OUT*/Windows)
570 Объявляет — TArray<SWidget*> Stack;
571 Перебор — for (const TSharedRef<SWindow>& Window : Windows)
573   Вызывает Stack.Push(&Window.Get())
576 Цикл с условием — while (Stack.Num() > 0)
578   Объявляет — SWidget* Widget = Stack.Pop();
579   Объявляет — const int32 NumChildren = Widget->GetChildren()->Num();
580   Цикл — for (int32 ChildIndex = 0; ChildIndex < NumChildren; ChildIndex++)
582     Объявляет — SWidget& ChildWidget = Widget->GetChildren()->GetChildAt(ChildIndex).Get();
583     Объявляет — const TArray<TSharedRef<FTagMetaData>> AllMetaData = ChildWidget.GetAllMetaData<FTagMetaData>();
584     Цикл — for (int32 MetaDataIndex = 0; MetaDataIndex < AllMetaData.Num(); ++MetaDataIndex)
586       Объявляет — TSharedRef<FTagMetaData> MetaData = AllMetaData[MetaDataIndex];
587       Если (MetaData->Tag == UniqueMetaData.Tag)
590         Возвращает &ChildWidget
595     Вызывает Stack.Push(&ChildWidget)
600 Возвращает nullptr
```

<a id="sym-1356509"></a>

## AutomationCommon::FAutomationImageComparisonRequest::FAutomationImageComparisonRequest

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 606 · function

```
AutomationCommon::FAutomationImageComparisonRequest::FAutomationImageComparisonRequest(const FString & InImageName,const FString & InContext,int32 InWidth,int32 InHeight,const TArray<FColor> & InImageData,const FAutomationComparisonToleranceAmount & InTolerance,const FString & InNotes)
```

AST · строки 606–645

```
607 Инициализирует — : ImageData(InImageData), Initiate(false), TaskCompleted(false)
609 Объявляет — FString Context = InContext;
610 Объявляет — FString TestName;
612 Если (FAutomationTestBase* CurrentTest = FAutomationTestFramework::Get().GetCurrentTest())
614   Записывает в TestName значение CurrentTest->GetTestFullName()
615   Если (Context.IsEmpty())
617     Если (!CurrentTest->GetTestContext().IsEmpty())
619       Записывает в Context значение CurrentTest->GetTestContext()
621     Иначе
623       Записывает в Context значение CurrentTest->GetTestFullName()
628 Записывает в ComparisonParameters значение BuildScreenshotData(Context, TestName, InImageName, InWidth, InHeight)
631 Записывает в ComparisonParameters.bHasComparisonRules значение true
632 Записывает в ComparisonParameters.ToleranceRed значение InTolerance.Red
633 Записывает в ComparisonParameters.ToleranceGreen значение InTolerance.Green
634 Записывает в ComparisonParameters.ToleranceBlue значение InTolerance.Blue
635 Записывает в ComparisonParameters.ToleranceAlpha значение InTolerance.Alpha
636 Записывает в ComparisonParameters.ToleranceMinBrightness значение InTolerance.MinBrightness
637 Записывает в ComparisonParameters.ToleranceMaxBrightness значение InTolerance.MaxBrightness
638 Записывает в ComparisonParameters.bIgnoreAntiAliasing значение true
639 Записывает в ComparisonParameters.bIgnoreColors значение false
640 Записывает в ComparisonParameters.MaximumLocalError значение 0.10f
641 Записывает в ComparisonParameters.MaximumGlobalError значение 0.02f
644 Записывает в ComparisonParameters.Notes значение InNotes
```

<a id="sym-1356510"></a>

## AutomationCommon::FAutomationImageComparisonRequest::~FAutomationImageComparisonRequest

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 647 · function

```
AutomationCommon::FAutomationImageComparisonRequest::~FAutomationImageComparisonRequest()
```

AST · строки 647–650

```
649 Вызывает FAutomationTestFramework::Get().OnScreenshotCompared.RemoveAll(this)
```

<a id="sym-1356511"></a>

## AutomationCommon::FAutomationImageComparisonRequest::OnComparisonComplete

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 652 · function

```
void AutomationCommon::FAutomationImageComparisonRequest::OnComparisonComplete(const FAutomationScreenshotCompareResults & CompareResults)
```

AST · строки 652–662

```
654 Вызывает FAutomationTestFramework::Get().OnScreenshotCompared.RemoveAll(this)
656 Если (FAutomationTestBase* CurrentTest = FAutomationTestFramework::Get().GetCurrentTest())
658   Вызывает CurrentTest->AddEvent(CompareResults.ToAutomationEvent())
661 Записывает в TaskCompleted значение true
```

<a id="sym-1356512"></a>

## AutomationCommon::FAutomationImageComparisonRequest::IsTaskCompleted

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 664 · function

```
bool AutomationCommon::FAutomationImageComparisonRequest::IsTaskCompleted()
```

AST · строки 664–667

```
666 Возвращает TaskCompleted
```

<a id="sym-1356513"></a>

## AutomationCommon::FAutomationImageComparisonRequest::Update

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 669 · function

```
bool AutomationCommon::FAutomationImageComparisonRequest::Update()
```

AST · строки 669–681

```
671 Если (!Initiate)
673   Вызывает FAutomationTestFramework::Get().OnScreenshotCaptured().ExecuteIfBound(ImageData, ComparisonParameters)
675   Вызывает UE_LOGF(LogEditorAutomationTests, Log, "Requesting image %ls to be compared.", *ComparisonParameters.ScreenshotPath)
677   Вызывает FAutomationTestFramework::Get().OnScreenshotCompared.AddRaw(this, &FAutomationImageComparisonRequest::OnComparisonComplete)
678   Записывает в Initiate значение true
680 Возвращает IsTaskCompleted()
```

<a id="sym-1356514"></a>

## AutomationCommon::SaveWindowAsScreenshot

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 691 · function

```
void AutomationCommon::SaveWindowAsScreenshot(TSharedRef<SWindow> Window,const FString & ScreenshotName)
```

AST · строки 691–705

```
693 Объявляет — TSharedRef<SWidget> WindowRef = Window;
695 Объявляет — TArray<FColor> OutImageData;
696 Объявляет — FIntVector OutImageSize;
697 Если (FSlateApplication::Get().TakeScreenshot(WindowRef, OutImageData, OutImageSize))
699   Объявляет — FAutomationScreenshotData Data;
700   Записывает в Data.Width значение OutImageSize.X
701   Записывает в Data.Height значение OutImageSize.Y
702   Записывает в Data.ScreenshotPath значение ScreenshotName
703   Вызывает FAutomationTestFramework::Get().OnScreenshotCaptured().ExecuteIfBound(OutImageData, Data)
```

<a id="sym-1356515"></a>

## AutomationCommon::GetAnyGameWorld

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 709 · function

```
UWorld * AutomationCommon::GetAnyGameWorld()
```

AST · строки 709–723

```
711 Объявляет — UWorld* TestWorld = nullptr;
712 Объявляет — const TIndirectArray<FWorldContext>& WorldContexts = GEngine->GetWorldContexts();
713 Перебор — for ( const FWorldContext& Context : WorldContexts )
715   Если ( ( ( Context.WorldType == EWorldType::PIE ) || ( Context.WorldType == EWorldType::Game ) ) && ( Context.World() != NULL ) )
717     Записывает в TestWorld значение Context.World()
718     Выходит из ближайшего цикла или switch — break;
722 Возвращает TestWorld
```

<a id="sym-1356516"></a>

## AutomationCommon::GetAnyGameViewportClient

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 726 · function

```
UGameViewportClient * AutomationCommon::GetAnyGameViewportClient()
```

AST · строки 726–743

```
728 Если (GEngine->GameViewport)
730   Возвращает GEngine->GameViewport
733 Объявляет — const TIndirectArray<FWorldContext>& WorldContexts = GEngine->GetWorldContexts();
734 Перебор — for (const FWorldContext& Context : WorldContexts)
736   Если ((Context.WorldType == EWorldType::PIE) && Context.World() != nullptr && Context.GameViewport != nullptr)
738     Возвращает Context.GameViewport
742 Возвращает nullptr
```

<a id="sym-1356517"></a>

## AutomationCommon::GetWorldContext

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 745 · function

```
FString AutomationCommon::GetWorldContext(UWorld * InWorld)
```

AST · строки 745–757

```
747 Объявляет — FString Result = InWorld->GetName();
750 Если (UPackage* Package = InWorld->GetPackage())
752   Записывает в Result значение FPaths::GetBaseFilename(Package->GetLoadedPath().GetPackageName())
753   Вызывает checkf(FCString::Stricmp(*InWorld->GetName(), *Result) == 0, TEXT("Unexpected inconsistency between world and package path: expected \"%s\" got \"%s\""), *InWorld->GetName(), *Result)
756 Возвращает Result
```

<a id="sym-1356518"></a>

## AutomationOpenMap

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 761 · function

```
bool AutomationOpenMap(const FString & MapName,bool bForceReload)
```

AST с фрагментами · строки 761–794

```
763 Объявляет — bool bCanProceed = true;
764 Объявляет — FString OutString;
765 Ветка препроцессора — #if WITH_EDITOR
766   Если (GIsEditor && AutomationCommon::OnEditorAutomationMapLoad.IsBound())
768     Вызывает AutomationCommon::OnEditorAutomationMapLoad.Broadcast(MapName, bForceReload, &OutString)
770   Фрагмент с неоднозначным синтаксисом — else
773 Объявляет — UWorld* TestWorld = AutomationCommon::GetAnyGameWorld();
776 Объявляет — FString ShortMapName = FPackageName::GetShortName(MapName);
777 Объявляет — FString ShortWorldMapName = FPackageName::GetShortName(TestWorld->GetMapName());
779 Если (TestWorld->GetOutermost()->GetPIEInstanceID() != INDEX_NONE)
781   Объявляет — FString PIEPrefix = FString::Printf(PLAYWORLD_PACKAGE_PREFIX TEXT("_%d_"), TestWorld->GetOutermost()->GetPIEInstanceID());
782   Вызывает ShortWorldMapName.ReplaceInline(*PIEPrefix, TEXT(""))
784 Если (ShortMapName != ShortWorldMapName || bForceReload)
786   Объявляет — FString OpenCommand = FString::Printf(TEXT("Open %s"), *MapName);
787   Вызывает GEngine->Exec(TestWorld, *OpenCommand)
790 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForMapToLoadCommand())
793 Возвращает (OutString.IsEmpty())
```

<a id="sym-1356519"></a>

## FWaitLatentCommand::Update

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 797 · function

```
bool FWaitLatentCommand::Update()
```

AST · строки 797–805

```
799 Объявляет — const double NewTime = FPlatformTime::Seconds();
800 Если (NewTime - StartTime >= Duration)
802   Возвращает true
804 Возвращает false
```

<a id="sym-1356520"></a>

## FEditorAutomationLogCommand::Update

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 807 · function

```
bool FEditorAutomationLogCommand::Update()
```

AST · строки 807–811

```
809 Вызывает UE_LOGF(LogEditorAutomationTests, Log, "%ls", *LogText)
810 Возвращает true
```

<a id="sym-1356521"></a>

## FTakeActiveEditorScreenshotCommand::Update

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 813 · function

```
bool FTakeActiveEditorScreenshotCommand::Update()
```

AST · строки 813–817

```
815 Вызывает AutomationCommon::SaveWindowAsScreenshot(FSlateApplication::Get().GetActiveTopLevelWindow().ToSharedRef(),ScreenshotName)
816 Возвращает true
```

<a id="sym-1356522"></a>

## FTakeEditorScreenshotCommand::Update

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 819 · function

```
bool FTakeEditorScreenshotCommand::Update()
```

AST · строки 819–823

```
821 Вызывает AutomationCommon::SaveWindowAsScreenshot(ScreenshotParameters.CurrentWindow.ToSharedRef(), ScreenshotParameters.ScreenshotName)
822 Возвращает true
```

<a id="sym-1356523"></a>

## FLoadGameMapCommand::Update

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 825 · function

```
bool FLoadGameMapCommand::Update()
```

AST · строки 825–833

```
827 Вызывает check(GEngine->GetWorldContexts().Num() == 1)
828 Вызывает check(GEngine->GetWorldContexts()[0].WorldType == EWorldType::Game)
830 Вызывает UE_LOGF(LogEngineAutomationTests, Log, "Loading Map Now. '%ls'", *MapName)
831 Вызывает GEngine->Exec(GEngine->GetWorldContexts()[0].World(), *FString::Printf(TEXT("Open %s"), *MapName))
832 Возвращает true
```

<a id="sym-1356524"></a>

## FExitGameCommand::Update

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 835 · function

```
bool FExitGameCommand::Update()
```

AST · строки 835–845

```
837 Объявляет — UWorld* TestWorld = AutomationCommon::GetAnyGameWorld();
839 Если ( APlayerController* TargetPC = UGameplayStatics::GetPlayerController(TestWorld, 0) )
841   Вызывает TargetPC->ConsoleCommand(TEXT("Exit"), true)
844 Возвращает true
```

<a id="sym-1356525"></a>

## FRequestExitCommand::Update

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 847 · function

```
bool FRequestExitCommand::Update()
```

AST · строки 847–861

```
849 Вызывает GLog->FlushThreadedLogs()
850 Ветка препроцессора — #if WITH_EDITOR
851   Если (GIsEditor)
853     Вызывает GEngine->DeferredCommands.Add(TEXT("QUIT_EDITOR"))
854     Возвращает true
858 Вызывает FPlatformMisc::RequestExitWithStatus(!FPlatformProperties::SupportsQuit(), 0)
860 Возвращает true
```

<a id="sym-1356526"></a>

## FWaitForMapToLoadCommand::Update

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 863 · function

```
bool FWaitForMapToLoadCommand::Update()
```

AST · строки 863–877

```
865 Объявляет — UWorld* TestWorld = AutomationCommon::GetAnyGameWorld();
867 Если ( TestWorld && TestWorld->AreActorsInitialized() )
869   Объявляет — AGameStateBase* GameState = TestWorld->GetGameState();
870   Если (GameState && GameState->HasMatchStarted() )
872     Возвращает true
876 Возвращает false
```

<a id="sym-1356527"></a>

## FWaitForSpecifiedMapToLoadCommand::Update

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 879 · function

```
bool FWaitForSpecifiedMapToLoadCommand::Update()
```

AST · строки 879–901

```
881 Объявляет — UWorld* TestWorld = AutomationCommon::GetAnyGameWorld();
883 Если ( TestWorld && TestWorld->AreActorsInitialized() )
885   Объявляет — AGameStateBase* GameState = TestWorld->GetGameState();
886   Если (GameState && GameState->HasMatchStarted())
889     Объявляет — FString ShortMapName = FPackageName::GetShortName(MapName);
890     Записывает в ShortMapName значение FPaths::GetBaseFilename(ShortMapName)
893     Если (TestWorld->GetName() == ShortMapName)
895       Возвращает true
900 Возвращает false
```

<a id="sym-1356528"></a>

## TWaitForFrameRateRollingAverage::SetNum

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 912 · function

```
void TWaitForFrameRateRollingAverage::SetNum(int32 NewSize)
```

AST · строки 912–917

```
915 Вызывает Buffer.SetNum(FMath::Max(NewSize, 1))
916 Записывает в BufferOffset значение BufferOffset % Buffer.Num()
```

<a id="sym-1356529"></a>

## TWaitForFrameRateRollingAverage::Reset

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 919 · function

```
void TWaitForFrameRateRollingAverage::Reset()
```

Выполняет присваивание BufferOffset из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 919–922

```
921 Записывает в BufferOffset значение 0
```

<a id="sym-1356530"></a>

## TWaitForFrameRateRollingAverage::Add

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 924 · function

```
void TWaitForFrameRateRollingAverage::Add(const T Value)
```

AST · строки 924–928

```
926 Записывает в Buffer[BufferOffset] значение Value
927 Записывает в BufferOffset значение (BufferOffset + 1) % Buffer.Num()
```

<a id="sym-1356531"></a>

## TWaitForFrameRateRollingAverage::Average

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 930 · function

```
const T TWaitForFrameRateRollingAverage::Average() const
```

AST · строки 930–934

```
932 Объявляет — const int32 Num = Buffer.Num();
933 Возвращает Num > 0 ? Algo::Accumulate(Buffer, 0) / Num : 0
```

<a id="sym-1356532"></a>

## FWaitForInteractiveFrameRate::FWaitForInteractiveFrameRate

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 937 · function

```
FWaitForInteractiveFrameRate::FWaitForInteractiveFrameRate(float InDesiredFrameRate,float InDuration,float InMaxWaitTime)
```

AST · строки 937–962

```
938 Инициализирует — : DesiredFrameRate(InDesiredFrameRate) , Duration(InDuration) , MaxWaitTime(InMaxWaitTime) , StartTimeOfWait(0) , StartTimeOfAcceptableFrameRate(0) , LastTickTime(0) , BufferIndex(0)
946 Объявляет — UAutomationTestSettings const* AutomationTestSettings = GetDefault<UAutomationTestSettings>();
948 Если (DesiredFrameRate == 0)
950   Записывает в DesiredFrameRate значение AutomationTestSettings->DefaultInteractiveFramerate
953 Если (Duration == 0)
955   Записывает в Duration значение AutomationTestSettings->DefaultInteractiveFramerateDuration
958 Если (MaxWaitTime == 0)
960   Записывает в MaxWaitTime значение AutomationTestSettings->DefaultInteractiveFramerateWaitTime
```

<a id="sym-1356533"></a>

## FWaitForInteractiveFrameRate::AddTickRateSample

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 964 · function

```
void FWaitForInteractiveFrameRate::AddTickRateSample(const double Value)
```

AST · строки 964–975

```
966 Если (RollingTickRateBuffer.Num() == kSampleCount)
968   Записывает в RollingTickRateBuffer[BufferIndex] значение Value
969   Записывает в BufferIndex значение (BufferIndex + 1) % RollingTickRateBuffer.Num()
971 Иначе
973   Вызывает RollingTickRateBuffer.Add(Value)
```

<a id="sym-1356534"></a>

## FWaitForInteractiveFrameRate::CurrentAverageTickRate

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 977 · function

```
double FWaitForInteractiveFrameRate::CurrentAverageTickRate() const
```

AST · строки 977–981

```
979 Объявляет — const int32 Num = RollingTickRateBuffer.Num();
980 Возвращает Num > 0 ? (Algo::Accumulate(RollingTickRateBuffer, 0.0) / Num) : 0.0
```

<a id="sym-1356535"></a>

## FWaitForInteractiveFrameRate::Update

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 983 · function

```
bool FWaitForInteractiveFrameRate::Update()
```

AST · строки 983–1093

```
985 Объявляет — const double kReportInterval = 30;
986 Объявляет — const double TimeNow = FPlatformTime::Seconds();
988 Если (FApp::CanEverRender() == false)
990   Вызывает UE_LOGF(LogEngineAutomationLatentCommand, Log, "FWaitForInteractiveFrameRate: FApp::CanEverRender() == false. Passing wait immediately.")
991   Возвращает true
994 Если (StartTimeOfWait == 0)
996   Вызывает UE_LOGF(LogEngineAutomationLatentCommand, Log, "FWaitForInteractiveFrameRate: Starting wait for framerate of >= %.f FPS", DesiredFrameRate)
997   Записывает в StartTimeOfWait значение TimeNow
998   Записывает в LastReportTime значение TimeNow
999   Записывает в LastTickTime значение TimeNow
1002 Объявляет — const double TickDelta = TimeNow - LastTickTime;
1005 Если (TickDelta < (1 / kTickRate))
1007   Возвращает false
1010 Записывает в LastTickTime значение TimeNow
1013 Вызывает AddTickRateSample(TickDelta)
1015 Объявляет — const double AvgTickRate = CurrentAverageTickRate();
1017 Объявляет — const double AverageFrameRate = AvgTickRate > 0 ? (1.f / AvgTickRate) : 0;
1018 Объявляет — bool AtDesiredFramerate = AverageFrameRate >= DesiredFrameRate;
1020 Объявляет — const double TimeAtFrameRate = AtDesiredFramerate ? (TimeNow - StartTimeOfAcceptableFrameRate) : 0;
1021 Объявляет — const double ElapsedWaitTime = TimeNow - StartTimeOfWait;
1036 Если (!AtDesiredFramerate)
1038   Если (StartTimeOfAcceptableFrameRate > 0)
1040     Объявляет — const double FailedTimeAtFrameRate = (TimeNow - StartTimeOfAcceptableFrameRate);
1042     Вызывает UE_LOGF(LogEngineAutomationLatentCommand, Display, "FWaitForInteractiveFrameRate: Dropped below minimal framerate of %.f after %.02f secs. Now %.02f FPS ", DesiredFrameRate, FailedTimeAtFrameRate, AverageFrameRate)
1045   Записывает в StartTimeOfAcceptableFrameRate значение 0
1047 Иначе
1049   Если (StartTimeOfAcceptableFrameRate == 0)
1051     Записывает в StartTimeOfAcceptableFrameRate значение TimeNow
1053   Иначе
1055     Если (TimeAtFrameRate >= Duration)
1057       Вызывает UE_LOGF(LogEngineAutomationLatentCommand, Log, "FWaitForInteractiveFrameRate: Hit %.02f FPS for %.f seconds after %.f seconds of waiting", AverageFrameRate, TimeAtFrameRate, ElapsedWaitTime)
1058       Возвращает true
1063 Если (ElapsedWaitTime >= MaxWaitTime)
1065   Объявляет — FString Msg = FString::Printf(TEXT("FWaitForInteractiveFrameRate: Game did not reach %.02f FPS within %.02f seconds. Current FPS=%.f. Giving up."), DesiredFrameRate, MaxWaitTime, AverageFrameRate);
1066   Вызывает UE_LOGF(LogEngineAutomationLatentCommand, Display, "%ls", *Msg)
1068   Если (FAutomationTestBase* CurrentTest = FAutomationTestFramework::Get().GetCurrentTest())
1070     Вызывает CurrentTest->AddError(Msg)
1073   Возвращает true
1076 Если (TimeNow - LastReportTime >= kReportInterval)
1078   Если (AtDesiredFramerate)
1080     Вызывает UE_LOGF(LogEngineAutomationLatentCommand, Display, "FWaitForInteractiveFrameRate: Waited %.f seconds. Will timeout in %.f. Current FPS=%.f for %.02f secs", ElapsedWaitTime, MaxWaitTime- ElapsedWaitTime, AverageFrameRate, TimeAtFrameRate)
1083   Иначе
1085     Вызывает UE_LOGF(LogEngineAutomationLatentCommand, Display, "FWaitForInteractiveFrameRate: Waited %.f seconds. Will timeout in %.f. Current FPS=%.f ", ElapsedWaitTime, MaxWaitTime - ElapsedWaitTime, AverageFrameRate)
1089   Записывает в LastReportTime значение TimeNow
1092 Возвращает false
```

<a id="sym-1356536"></a>

## FWaitForNextEngineFrameCommand::Update

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 1095 · function

```
bool FWaitForNextEngineFrameCommand::Update()
```

AST · строки 1095–1103

```
1097 Если (LastFrame == 0)
1099   Записывает в LastFrame значение GFrameCounter
1102 Возвращает LastFrame != GFrameCounter
```

<a id="sym-1356537"></a>

## FWaitForEngineFramesCommand::FWaitForEngineFramesCommand

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 1105 · function

```
FWaitForEngineFramesCommand::FWaitForEngineFramesCommand(int32 InFramesToWait)
```

AST · строки 1105–1110

```
1108 Вызывает check(InFramesToWait > 0)
1109 Записывает в FramesToWait значение InFramesToWait
```

<a id="sym-1356538"></a>

## FWaitForEngineFramesCommand::Update

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 1112 · function

```
bool FWaitForEngineFramesCommand::Update()
```

AST · строки 1112–1116

```
1114 Обновляет FrameCounter операцией += с 1
1115 Возвращает FrameCounter == FramesToWait
```

<a id="sym-1356539"></a>

## FExecStringLatentCommand::Update

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 1123 · function

```
bool FExecStringLatentCommand::Update()
```

AST · строки 1123–1136

```
1125 Вызывает UE_LOGF(LogEngineAutomationLatentCommand, Log, "Executing the console command: '%ls'", *ExecCommand)
1127 Если (GEngine->GameViewport)
1129   Вызывает GEngine->GameViewport->Exec(NULL, *ExecCommand, *GLog)
1131 Иначе
1133   Вызывает GEngine->Exec(NULL, *ExecCommand)
1135 Возвращает true
```

<a id="sym-1356540"></a>

## FEngineWaitLatentCommand::Update

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 1139 · function

```
bool FEngineWaitLatentCommand::Update()
```

AST · строки 1139–1147

```
1141 Объявляет — const double NewTime = FPlatformTime::Seconds();
1142 Если (NewTime - StartTime >= Duration)
1144   Возвращает true
1146 Возвращает false
```

<a id="sym-1356541"></a>

## FStreamAllResourcesLatentCommand::Update

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 1150 · function

```
bool FStreamAllResourcesLatentCommand::Update()
```

AST · строки 1150–1168

```
1152 Объявляет — const double LocalStartTime = FPlatformTime::Seconds();
1154 Записывает в GStreamAllResourcesStillInFlight значение IStreamingManager::Get().StreamAllResources(Duration)
1156 Объявляет — const double Time = FPlatformTime::Seconds();
1158 Если (GStreamAllResourcesStillInFlight)
1160   Вызывает UE_LOGF(LogEngineAutomationLatentCommand, Warning, "StreamAllResources() waited for %.2fs but %d resources are still in flight.", Time - LocalStartTime, GStreamAllResourcesStillInFlight)
1162 Иначе
1164   Вызывает UE_LOGF(LogEngineAutomationLatentCommand, Log, "StreamAllResources() waited for %.2fs (max duration: %.2f).", Time - LocalStartTime, Duration)
1167 Возвращает true
```

<a id="sym-1356542"></a>

## FExecWorldStringLatentCommand::Update

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 1172 · function

```
bool FExecWorldStringLatentCommand::Update()
```

AST · строки 1172–1180

```
1174 Вызывает check(GEngine->GetWorldContexts().Num() == 1)
1175 Вызывает check(GEngine->GetWorldContexts()[0].WorldType == EWorldType::Game)
1177 Вызывает UE_LOGF(LogEngineAutomationLatentCommand, Log, "Running Exec Command. '%ls'", *ExecCommand)
1178 Вызывает GEngine->Exec(GEngine->GetWorldContexts()[0].World(), *ExecCommand)
1179 Возвращает true
```

<a id="sym-1356543"></a>

## FWaitForShadersToFinishCompilingInGame::Update

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 1186 · function

```
bool FWaitForShadersToFinishCompilingInGame::Update()
```

AST · строки 1186–1245

```
1188 Ветка препроцессора — #if WITH_EDITOR
1189   Объявляет — static double TimeShadersFinishedCompiling = 0;
1190   Объявляет — static double LastReportTime = FPlatformTime::Seconds();
1191   Объявляет — static bool DidCompileSomething = false;
1192   Объявляет — const double TimeToWaitForJobsToStart = 2.0;
1194   Объявляет — bool ShadersCompiling = GShaderCompilingManager && GShaderCompilingManager->IsCompiling();
1195   Объявляет — bool AssetsCompiling = FAssetCompilingManager::Get().GetNumRemainingAssets() > 0;
1197   Объявляет — double TimeNow = FPlatformTime::Seconds();
1199   Если (ShadersCompiling || AssetsCompiling)
1201     Если (TimeNow - LastReportTime > 5.0)
1203       Записывает в LastReportTime значение TimeNow
1205       Если (ShadersCompiling)
1207         Вызывает UE_LOGF(LogEditorAutomationTests, Log, "Waiting for %i shaders to finish.", GShaderCompilingManager->GetNumRemainingJobs() + GShaderCompilingManager->GetNumPendingJobs())
1210       Если (AssetsCompiling)
1212         Вызывает UE_LOGF(LogEditorAutomationTests, Log, "Waiting for %i assets to finish.", FAssetCompilingManager::Get().GetNumRemainingAssets())
1216     Записывает в TimeShadersFinishedCompiling значение 0
1217     Записывает в DidCompileSomething значение true
1219     Возвращает false
1223   Если (TimeShadersFinishedCompiling == 0)
1225     Записывает в TimeShadersFinishedCompiling значение FPlatformTime::Seconds()
1228   Если (FPlatformTime::Seconds() - TimeShadersFinishedCompiling < TimeToWaitForJobsToStart)
1230     Возвращает false
1234   Вызывает GShaderCompilingManager->FinishAllCompilation()
1235   Вызывает FAssetCompilingManager::Get().FinishAllCompilation()
1237   Если (DidCompileSomething)
1239     Вызывает UE_LOGF(LogEditorAutomationTests, Log, "Done waiting for shaders to finish.")
1240     Записывает в DidCompileSomething значение false
1244 Возвращает true
```

<a id="sym-1356544"></a>

## RequestImageComparison

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 1247 · function

```
void RequestImageComparison(const FString & InImageName,int32 InWidth,int32 InHeight,const TArray<FColor> & InImageData,EAutomationComparisonToleranceLevel InTolerance,const FString & InContext,const FString & InNotes)
```

AST · строки 1247–1253

```
1249 Ветка препроцессора — #if WITH_AUTOMATION_TESTS
1250   Объявляет — FAutomationComparisonToleranceAmount ToleranceAmount = FAutomationComparisonToleranceAmount::FromToleranceLevel(InTolerance);
1251   Вызывает ADD_LATENT_AUTOMATION_COMMAND(AutomationCommon::FAutomationImageComparisonRequest(InImageName, InContext, InWidth, InHeight, InImageData, ToleranceAmount, InNotes))
```

<a id="sym-1356545"></a>

## DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 1259 · prototype

```
DEFINE_ENGINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FEngineAutomationLogCommand,FString,LogText)
```

[Одноимённые определения макроса](macros.md#macro-401)

Комментарий исходника

```
Write a string to editor automation tests log
```

<a id="sym-1356546"></a>

## FEngineAutomationLogCommand::Update

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 1261 · function

```
bool FEngineAutomationLogCommand::Update()
```

AST · строки 1261–1265

```
1263 Вызывает UE_LOGF(LogEngineAutomationTests, Log, "%ls", *LogText)
1264 Возвращает true
```

<a id="sym-1356547"></a>

## FProjectMapsCycleTest::RunTest

Source/Runtime/Engine/Private/Tests/AutomationCommon.cpp, строка 1283 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FProjectMapsCycleTest,"Project.Maps.Cycle",EAutomationTestFlags::ClientContext|EAutomationTestFlags::ProductFilter)bool FProjectMapsCycleTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 1283–1384

```
1285 Объявляет — UAutomationTestSettings const* AutomationTestSettings = GetDefault<UAutomationTestSettings>();
1286 Вызывает check(AutomationTestSettings)
1289 Объявляет — int CycleCount = 2;
1290 Объявляет — TArray<FString> CycleMaps;
1292 Объявляет — FString ParsedMapName;
1294 Если (FParse::Value(FCommandLine::Get(), TEXT("map="), ParsedMapName))
1296   Объявляет — TArray<FString> MapList;
1298   Вызывает ParsedMapName.ParseIntoArray(MapList, TEXT("+"), true)
1300   Перебор — for (const FString& Map : MapList)
1302     Объявляет — FString ActualName = Map;
1304     Если (FPackageName::SearchForPackageOnDisk(Map, NULL, &ActualName) && // and it's a valid map file FPaths::GetExtension(ActualName, /*bIncludeDot=*/true) == FPackageName::GetMapPackageExtension())
1308       Вызывает CycleMaps.Add(ActualName)
1309       Вызывает UE_LOGF(LogEngineAutomationTests, Display, "Found Map %ls on command line. Cycle Test will be use this map", *ActualName)
1311     Иначе
1313       Вызывает UE_LOGF(LogEngineAutomationTests, Fatal, "Cound not find package for Map '%ls' specified on command line.", *ActualName)
1318 Вызывает FParse::Value(FCommandLine::Get(), TEXT("map.cycles="), CycleCount)
1321 Если (CycleMaps.Num() == 0)
1324   Ветка препроцессора — #if 0
1325     Если (AutomationTestSettings->MapsToPIETest.Num())
1327       Перебор — for (const FString& Map : AutomationTestSettings->MapsToPIETest)
1329         Вызывает CycleMaps.Add(Map)
1332     Фрагмент с неоднозначным синтаксисом — else
1336   Объявляет — UGameMapsSettings const* MapSettings = GetDefault<UGameMapsSettings>();
1338   Если (MapSettings->GetGameDefaultMap().Len())
1340     Объявляет — FString StartupMap = MapSettings->GetGameDefaultMap();
1342     Вызывает UE_LOGF(LogEngineAutomationTests, Display, "No MapsToCycle specified in DefaultEngine.ini [/Script/Engine.AutomationTestSettings]. Using GameStartup Map %ls", *StartupMap)
1343     Вызывает CycleMaps.Add(StartupMap)
1349 Если (CycleMaps.Num() == 0)
1351   Вызывает UE_LOGF(LogEngineAutomationTests, Fatal, "No automation or default maps are configured for cycling!")
1354 Цикл — for (int i = 1; i <= CycleCount; i++)
1356   Вызывает AddCommand(new FEngineAutomationLogCommand(FString::Printf(TEXT("Starting Project.Maps Cycle (%d/%d)"), i, CycleCount)))
1357   Перебор — for (const FString& Map : CycleMaps)
1359     Объявляет — FString MapPackageName = FPackageName::ObjectPathToPackageName(Map);
1361     Если (!FPackageName::IsValidObjectPath(MapPackageName))
1363       Если (!FPackageName::SearchForPackageOnDisk(MapPackageName, NULL, &MapPackageName))
1365         Вызывает UE_LOGF(LogEditorAutomationTests, Error, "Couldn't resolve map for PIE test from %ls to valid package name!", *MapPackageName)
1366         Переходит к следующей итерации — continue;
1370     Вызывает AddCommand(new FEngineAutomationLogCommand(FString::Printf(TEXT("LoadMap-Begin: %s"), *MapPackageName)))
1371     Вызывает AddCommand(new FLoadGameMapCommand(Map))
1372     Вызывает AddCommand(new FEngineAutomationLogCommand(FString::Printf(TEXT("LoadMap-End: %s"), *MapPackageName)))
1373     Вызывает AddCommand(new FEngineAutomationLogCommand(FString::Printf(TEXT("MapWait-Begin: %s"), *MapPackageName)))
1374     Вызывает AddCommand(new FWaitForShadersToFinishCompilingInGame())
1375     Вызывает AddCommand(new FWaitForSpecifiedMapToLoadCommand(MapPackageName))
1376     Вызывает AddCommand(new FWaitLatentCommand(AutomationTestSettings->PIETestDuration))
1377     Вызывает AddCommand(new FEngineAutomationLogCommand(FString::Printf(TEXT("MapWait-End: %s"), *Map)))
1380   Вызывает AddCommand(new FEngineAutomationLogCommand(FString::Printf(TEXT("Ended Project.Maps Cycle (%d/%d)"), i, CycleCount)))
1383 Возвращает true
```

<a id="sym-1356548"></a>

## UAutomationTestSettings::UAutomationTestSettings

Source/Runtime/Engine/Private/Tests/AutomationTestSettings.cpp, строка 9 · function

```
UAutomationTestSettings::UAutomationTestSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–20

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в DefaultScreenshotResolution значение FIntPoint(1920, 1080)
13 Записывает в PIETestDuration значение 5.f
15 Записывает в DefaultInteractiveFramerate значение 10.f
16 Записывает в DefaultInteractiveFramerateWaitTime значение 10.f * 60.f
17 Записывает в DefaultInteractiveFramerateDuration значение 5.f
18 Записывает в NavMeshBuildTimeoutSeconds значение 60.f
19 Записывает в PIEStartTimeoutSeconds значение 60.f
```

<a id="sym-1356549"></a>

## __anonbba2fe040111::GetSimpleEngineAutomationTestGameWorld

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 26 · function

```
UWorld * __anonbba2fe040111::GetSimpleEngineAutomationTestGameWorld(const EAutomationTestFlags TestFlags)
```

AST · строки 26–34

```
29 Вызывает check((TestFlags & EAutomationTestFlags_ApplicationContextMask) == EAutomationTestFlags::ClientContext)
30 Вызывает check(GEngine->GetWorldContexts().Num() == 1)
31 Вызывает check(GEngine->GetWorldContexts()[0].WorldType == EWorldType::Game)
33 Возвращает GEngine->GetWorldContexts()[0].World()
```

<a id="sym-1356550"></a>

## __anonbba2fe040111::PopulateTestsForAllAvailableMaps

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 42 · function

```
void __anonbba2fe040111::PopulateTestsForAllAvailableMaps(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands)
```

AST · строки 42–67

```
44 Объявляет — TArray<FString> FileList;
45 Ветка препроцессора — #if WITH_EDITOR
46   Вызывает FEditorFileUtils::FindAllPackageFiles(FileList)
47   Ветка препроцессора — #else
49     Вызывает FPackageName::FindPackagesInDirectory(FileList, *FPaths::ProjectContentDir())
53 Цикл — for (int32 FileIndex = 0; FileIndex < FileList.Num(); FileIndex++)
55   Объявляет — const FString& Filename = FileList[FileIndex];
58   Если (FPaths::GetExtension(Filename, true) == FPackageName::GetMapPackageExtension())
60     Если (FAutomationTestFramework::Get().ShouldTestContent(Filename))
62       Вызывает OutBeautifiedNames.Add(FPaths::GetBaseFilename(Filename))
63       Вызывает OutTestCommands.Add(Filename)
```

<a id="sym-1356551"></a>

## FSetResTest::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 83 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSetResTest,"System.Windows.Set Resolution",EAutomationTestFlags::ClientContext|EAutomationTestFlags::EngineFilter)bool FSetResTest::RunTest(const FString & Parameters)
```

AST · строки 83–104

```
87 Объявляет — const UGameMapsSettings* GameMapsSettings = GetDefault<UGameMapsSettings>();
88 Объявляет — const FString& MapName = GameMapsSettings->GetGameDefaultMap();
91 Вызывает GEngine->Exec(GetSimpleEngineAutomationTestGameWorld(GetTestFlags()), *FString::Printf(TEXT("Open %s"), *MapName))
94 Объявляет — int32 ResX = GSystemResolution.ResX;
95 Объявляет — int32 ResY = GSystemResolution.ResY;
96 Объявляет — FString RestoreResolutionString = FString::Printf(TEXT("setres %dx%d"), ResX, ResY);
99 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(2.0f))
100 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("setres 640x480")))
101 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(2.0f))
102 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(RestoreResolutionString))
103 Возвращает true
```

<a id="sym-1356552"></a>

## FStatsVerificationMapTest::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 119 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FStatsVerificationMapTest,"System.Maps.Stats Verification",EAutomationTestFlags::ClientContext|EAutomationTestFlags::EngineFilter)bool FStatsVerificationMapTest::RunTest(const FString & Parameters)
```

AST · строки 119–152

```
121 Объявляет — UAutomationTestSettings const* AutomationTestSettings = GetDefault<UAutomationTestSettings>();
122 Вызывает check(AutomationTestSettings)
124 Если ( AutomationTestSettings->AutomationTestmap.IsValid() )
126   Объявляет — FString MapName = AutomationTestSettings->AutomationTestmap.GetLongPackageName();
128   Вызывает GEngine->Exec(GetSimpleEngineAutomationTestGameWorld(GetTestFlags()), *FString::Printf(TEXT("Open %s"), *MapName))
130 Иначе
132   Вызывает UE_LOGF(LogEngineAutomationTests, Log, "Automation test map doesn't exist or is not set: %ls.  \nUsing the currently loaded map.", *AutomationTestSettings->AutomationTestmap.GetLongPackageName())
135 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("stat game")))
136 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(1.0))
137 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("stat game")))
139 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("stat scenerendering")))
140 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(1.0))
141 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("stat scenerendering")))
143 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("stat memory")))
144 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(1.0))
145 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("stat memory")))
147 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("stat slate")))
148 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(1.0))
149 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("stat slate")))
151 Возвращает true
```

<a id="sym-1356553"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 157 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FTakeViewportScreenshotCommand,FString,ScreenshotFileName)
```

[Одноимённые определения макроса](macros.md#macro-418)

Комментарий исходника

```
Latent command to take a screenshot of the viewport
```

<a id="sym-1356554"></a>

## FTakeViewportScreenshotCommand::Update

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 159 · function

```
bool FTakeViewportScreenshotCommand::Update()
```

AST · строки 159–165

```
161 Объявляет — const bool bShowUI = false;
162 Объявляет — const bool bAddFilenameSuffix = false;
163 Вызывает FScreenshotRequest::RequestScreenshot( ScreenshotFileName, bShowUI, bAddFilenameSuffix )
164 Возвращает true
```

<a id="sym-1356555"></a>

## FSaveGameTest::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 179 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSaveGameTest,"System.Engine.Game.Noninteractive Save",EAutomationTestFlags::ClientContext|EAutomationTestFlags::EngineFilter)bool FSaveGameTest::RunTest(const FString & Parameters)
```

AST · строки 179–228

```
182 Объявляет — const TCHAR* SaveName = TEXT("AutomationSaveTest");
183 Объявляет — uint32 SavedData = 99;
186 Объявляет — TArray<uint8> Blob;
187 Объявляет — FMemoryWriter WriteAr(Blob);
188 Операция — WriteAr << SavedData
191 Объявляет — ISaveGameSystem* Save = IPlatformFeaturesModule::Get().GetSaveGameSystem();
194 Если (Save->SaveGame(false, SaveName, 0, Blob) == false)
196   Возвращает false
200 Если (Save->DoesSaveGameExist(SaveName, 0) == false)
202   Возвращает false
206 Вызывает Blob.Empty()
207 Если (Save->LoadGame(false, SaveName, 0, Blob) == false)
209   Возвращает false
213 Объявляет — FMemoryReader ReadAr(Blob);
214 Объявляет — uint32 LoadedData;
215 Операция — ReadAr << LoadedData
218 Если (Save->DeleteGame(false, SaveName, 0))
221   Если (Save->DoesSaveGameExist(SaveName, 0) == true)
223     Возвращает false
227 Возвращает LoadedData == SavedData
```

<a id="sym-1356556"></a>

## FCVarEnvironmentTest::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 242 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCVarEnvironmentTest,"System.Engine.Automation.Environment.CVar",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FCVarEnvironmentTest::RunTest(const FString & Parameters)
```

AST · строки 242–300

```
244 Объявляет — const FString DummyTestName = "Automation.DummyTestVariable";
245 Объявляет — const int32 TestValue = 12345;
247 Объявляет — TAutoConsoleVariable<int32> CVarDummyTestVariable( *DummyTestName, 111, TEXT("Used for the purposes of testing if the CVar is getting set and reset."), ECVF_Default);
253 Объявляет — IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(*DummyTestName);
254 Если (!ConsoleVariable)
256   Вызывает AddError(FString::Format(TEXT("Could not find CVar for '{0}'"), { DummyTestName }))
257   Возвращает false
260 Объявляет — int32 InitialValue = ConsoleVariable->GetInt();
261 Если (InitialValue == TestValue)
263   Вызывает AddError(FString::Format(TEXT("Initial and values to test are the same '{0}'"), { InitialValue }))
264   Возвращает false
269 Объявляет — TSharedPtr<FScopedTestEnvironment> TestCVarEnvironment = FScopedTestEnvironment::Get();
270 Вызывает TestCVarEnvironment->SetConsoleVariableValue(DummyTestName, FString::FromInt(TestValue))
273 Объявляет — int32 CurrentValue = ConsoleVariable->GetInt();
274 Если (CurrentValue == InitialValue)
276   Вызывает AddError(FString::Format(TEXT("CVar was not set as the current value matches the initial value of '{0}'"), { InitialValue }))
277   Возвращает false
281 Объявляет — FString ConsoleVariableValue;
282 Объявляет — bool bWasCVarSet = TestCVarEnvironment->TryGetConsoleVariableValue(DummyTestName, &ConsoleVariableValue);
283 Если (!bWasCVarSet)
285   Вызывает AddError(TEXT("CVar was not found as being set in the ScopedTestEnvironment."))
286   Возвращает false
289 Если (ConsoleVariableValue != FString::FromInt(CurrentValue))
291   Вызывает AddError(FString::Format(TEXT("CVar value of '{0}' does not match the CVar value fetched from ScopedTestEnvironment '{1}'"), { CurrentValue, ConsoleVariableValue }))
292   Возвращает false
296 Объявляет — int32 CurrentValue = ConsoleVariable->GetInt();
297 Вызывает AddErrorIfFalse(CurrentValue == InitialValue, FString::Format(TEXT("CVar was not reset as the current value of '{0}' does not match the initial value of '{1}'"), { CurrentValue, InitialValue }))
299 Возвращает !HasAnyErrors()
```

<a id="sym-1356557"></a>

## FCVarEnvironmentReuseTest::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 314 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCVarEnvironmentReuseTest,"System.Engine.Automation.Environment.CVar Reuse",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FCVarEnvironmentReuseTest::RunTest(const FString & Parameters)
```

AST · строки 314–355

```
316 Объявляет — const FString DummyTestName = "Automation.DummyTestVariable";
318 Объявляет — TAutoConsoleVariable<int32> CVarDummyTestVariable( *DummyTestName, 111, TEXT("Used for the purposes of testing if the CVar is getting set and reset."), ECVF_Default);
324 Объявляет — IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(*DummyTestName);
325 Если (!ConsoleVariable)
327   Вызывает AddError(FString::Format(TEXT("Could not find CVar for '{0}'"), { DummyTestName }))
328   Возвращает false
331 Объявляет — int32 InitialValue = ConsoleVariable->GetInt();
335 Объявляет — TSharedPtr<FScopedTestEnvironment> TestCVarEnvironment = FScopedTestEnvironment::Get();
338 Цикл — for (int32 TestValue = 0; TestValue < 5; ++TestValue)
340   Вызывает TestCVarEnvironment->SetConsoleVariableValue(DummyTestName, FString::FromInt(TestValue))
342   Объявляет — int32 CurrentValue = ConsoleVariable->GetInt();
343   Если (TestValue != CurrentValue)
345     Вызывает AddError(FString::Format(TEXT("CVar was not set as the current value '{0}' does not match the expected value of '{1}'"), { CurrentValue, TestValue }))
346     Возвращает false
351 Объявляет — int32 CurrentValue = ConsoleVariable->GetInt();
352 Вызывает AddErrorIfFalse(CurrentValue == InitialValue, FString::Format(TEXT("CVar was not reset as the current value of '{0}' does not match the initial value of '{1}'"), { CurrentValue, InitialValue }))
354 Возвращает !HasAnyErrors()
```

<a id="sym-1356558"></a>

## FAutomationLogAddMessage::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 359 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAutomationLogAddMessage,"TestFramework.Log.Add Log Message",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FAutomationLogAddMessage::RunTest(const FString & Parameters)
```

AST · строки 359–372

```
362 Вызывает AddInfo(TEXT("Test log message."))
365 Вызывает TestEqual<FString>(TEXT("Test log message was not added to the ExecutionInfo.Log array."), ExecutionInfo.GetEntries().Last().Event.Message, TEXT("Test log message."))
369 Вызывает ExecutionInfo.RemoveAllEvents(EAutomationEventType::Info)
371 Возвращает true
```

<a id="sym-1356559"></a>

## FAutomationLogAddWarning::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 376 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAutomationLogAddWarning,"TestFramework.Log.Add Warning Message",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FAutomationLogAddWarning::RunTest(const FString & Parameters)
```

AST · строки 376–389

```
379 Вызывает AddWarning(TEXT("Test warning message."))
382 Объявляет — FString CurrentWarningMessage = ExecutionInfo.GetEntries().Last().Event.Message;
384 Вызывает ExecutionInfo.RemoveAllEvents(EAutomationEventType::Warning)
386 Вызывает TestEqual<FString>(TEXT("Test warning message was not added to the ExecutionInfo.Warning array."), CurrentWarningMessage, TEXT("Test warning message."))
388 Возвращает true
```

<a id="sym-1356560"></a>

## FAutomationLogAddError::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 393 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAutomationLogAddError,"TestFramework.Log.Add Error Message",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FAutomationLogAddError::RunTest(const FString & Parameters)
```

AST · строки 393–406

```
396 Вызывает AddError(TEXT("Test error message"))
399 Объявляет — FString CurrentErrorMessage = ExecutionInfo.GetEntries().Last().Event.Message;
401 Вызывает ExecutionInfo.RemoveAllEvents(EAutomationEventType::Error)
403 Вызывает TestEqual<FString>(TEXT("Test error message was not added to the ExecutionInfo.Error array."), CurrentErrorMessage, TEXT("Test error message"))
405 Возвращает true
```

<a id="sym-1356561"></a>

## FAutomationNearlyEqualTest::FAutomationNearlyEqualTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 411 · function

```
FAutomationNearlyEqualTest::FAutomationNearlyEqualTest(const FString & InName,const bool bInComplexTask)
```

AST · строки 411–414

```
412 Инициализирует — : FAutomationTestBase(InName, bInComplexTask)
413 Пустое тело функции.
```

<a id="sym-1356562"></a>

## FAutomationNearlyEqualTest::RunSimpleTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 418 · function

```
int32 FAutomationNearlyEqualTest::RunSimpleTest(const FString & What,const T ActualValue,const T ExpectedValue,float Tolerance)
```

AST · строки 418–426

```
420 Объявляет — int32 CasesCheckedTotal = 0;
422 Вызывает TestNearlyEqual(What, ActualValue, ExpectedValue, Tolerance)
423 Операция — ++CasesCheckedTotal
425 Возвращает CasesCheckedTotal
```

<a id="sym-1356563"></a>

## FAutomationNearlyEqualTest::RunSimpleTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 430 · function

```
int32 FAutomationNearlyEqualTest::RunSimpleTest(const FString & What,double ActualValue,double ExpectedValue,float Tolerance)
```

AST · строки 430–438

```
432 Объявляет — int32 CasesCheckedTotal = 0;
434 Вызывает TestNearlyEqual(What, ActualValue, ExpectedValue, static_cast<double>(Tolerance))
435 Операция — ++CasesCheckedTotal
437 Возвращает CasesCheckedTotal
```

<a id="sym-1356564"></a>

## FAutomationNearlyEqualTest::RunFloatMutationTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 440 · function

```
int32 FAutomationNearlyEqualTest::RunFloatMutationTest(const FString & WhatPrefix,float BaseValue,float Difference,float Tolerance)
```

AST · строки 440–457

```
442 Вызывает check(Difference != 0.f)
443 Вызывает check(Tolerance > 0.f)
445 Объявляет — int32 CasesCheckedTotal = 0;
448 Вызывает TestNearlyEqual(FString::Format(*ActualValueIsIncreasedByFormatString, { *WhatPrefix, Difference }), BaseValue + Difference, BaseValue, Tolerance)
450 Операция — ++CasesCheckedTotal
452 Вызывает TestNearlyEqual(FString::Format(*ExpectedValueIsIncreasedByFormatString, { *WhatPrefix, Difference }), BaseValue, BaseValue + Difference, Tolerance)
454 Операция — ++CasesCheckedTotal
456 Возвращает CasesCheckedTotal
```

<a id="sym-1356565"></a>

## FAutomationNearlyEqualTest::RunDoubleMutationTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 459 · function

```
int32 FAutomationNearlyEqualTest::RunDoubleMutationTest(const FString & WhatPrefix,double BaseValue,double Difference,float Tolerance)
```

AST · строки 459–475

```
461 Вызывает check(Difference != 0.f)
462 Вызывает check(Tolerance > 0.f)
464 Объявляет — int32 CasesCheckedTotal = 0;
467 Вызывает TestNearlyEqual(FString::Format(*ActualValueIsIncreasedByFormatString, { *WhatPrefix, Difference }), BaseValue + Difference, BaseValue, static_cast<double>(Tolerance))
469 Операция — ++CasesCheckedTotal
470 Вызывает TestNearlyEqual(FString::Format(*ExpectedValueIsIncreasedByFormatString, { *WhatPrefix, Difference }), BaseValue, BaseValue + Difference, static_cast<double>(Tolerance))
472 Операция — ++CasesCheckedTotal
474 Возвращает CasesCheckedTotal
```

<a id="sym-1356566"></a>

## FAutomationNearlyEqualTest::RunFVectorMutationTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 483 · function

```
int32 FAutomationNearlyEqualTest::RunFVectorMutationTest(const FString & WhatPrefix,const FVector & BaseValue,double Difference,float Tolerance)
```

AST · строки 483–513

```
485 Объявляет — GetWhatCallable GetWhatCallableImpl = [](const FString& WhatPrefix, uint32 ActualValueMutationBitMask, uint32 ExpectedValueMutationBitMask, double Difference) { return FString::Printf( TEXT( "%s: the actual FVector value is not nearly equal to the expected FVector value\n" "(mutation mask for actual value is (%c, %c, %c), mutation mask for expected value is (%c, %c, %c), values were increased by %f)" ), *WhatPrefix, GetNthBitAsChar(ActualValueMutationBitMask, 2), GetNthBitAsChar(ActualValueMutationBitMask, 1), GetNthBitAsChar(ActualValueMutationBitMask, 0), GetNthBitAsChar(ExpectedValueMutationBitMask, 2), GetNthBitAsChar(ExpectedValueMutationBitMask, 1), GetNthBitAsChar(ExpectedValueMutationBitMask, 0), Difference); };
502 Объявляет — GetMutatedValueCallable<FVector> GetMutatedValueCallableImpl = [](const FVector& BaseValue, uint32 MutationBitMask, double Difference) { return FVector( BaseValue.X + GetNthBitAsUInt32(MutationBitMask, 2) * Difference, BaseValue.Y + GetNthBitAsUInt32(MutationBitMask, 1) * Difference, BaseValue.Z + GetNthBitAsUInt32(MutationBitMask, 0) * Difference ); };
511 Возвращает RunMutationTestImpl<FVector>(WhatPrefix, BaseValue, MaxFVectorMutationBitMask, Difference, Tolerance, GetWhatCallableImpl, GetMutatedValueCallableImpl)
```

<a id="sym-1356567"></a>

## FAutomationNearlyEqualTest::RunFVectorMutationTest::__anonbba2fe040202

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 486 · function

```
FAutomationNearlyEqualTest::RunFVectorMutationTest::__anonbba2fe040202(const FString& WhatPrefix, uint32 ActualValueMutationBitMask, uint32 ExpectedValueMutationBitMask, double Difference)
```

Лямбда AST · строки 486–500

```
485 Захват лямбды — []
487 Возвращает FString::Printf( TEXT( "%s: the actual FVector value is not nearly equal to the expected FVector value\n" "(mutation mask for actual value is (%c, %c, %c), mutation mask for expected value is (%c, %c, %c), values were increased by %f)" ), *WhatPrefix, GetNthBitAsChar(ActualValueMutationBitMask, 2), GetNthBitAsChar(ActualValueMutationBitMask, 1), GetNthBitAsChar(ActualValueMutationBitMask, 0), GetNthBitAsChar(ExpectedValueMutationBitMask, 2), GetNthBitAsChar(ExpectedValueMutationBitMask, 1), GetNthBitAsChar(ExpectedValueMutationBitMask, 0), Difference)
```

<a id="sym-1356568"></a>

## FAutomationNearlyEqualTest::RunFVectorMutationTest::__anonbba2fe040302

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 503 · function

```
FAutomationNearlyEqualTest::RunFVectorMutationTest::__anonbba2fe040302(const FVector& BaseValue, uint32 MutationBitMask, double Difference)
```

Лямбда AST · строки 503–509

```
502 Захват лямбды — []
504 Возвращает FVector( BaseValue.X + GetNthBitAsUInt32(MutationBitMask, 2) * Difference, BaseValue.Y + GetNthBitAsUInt32(MutationBitMask, 1) * Difference, BaseValue.Z + GetNthBitAsUInt32(MutationBitMask, 0) * Difference )
```

<a id="sym-1356569"></a>

## FAutomationNearlyEqualTest::RunFRotatorMutationTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 515 · function

```
int32 FAutomationNearlyEqualTest::RunFRotatorMutationTest(const FString & WhatPrefix,const FRotator & BaseValue,double Difference,float Tolerance)
```

AST · строки 515–545

```
517 Объявляет — GetWhatCallable GetWhatCallableImpl = [](const FString& WhatPrefix, uint32 ActualValueMutationBitMask, uint32 ExpectedValueMutationBitMask, double Difference) { return FString::Printf( TEXT( "%s: the actual FRotator value is not nearly equal to the expected FRotator value\n" "(mutation mask for actual value is (%c, %c, %c), mutation mask for expected value is (%c, %c, %c), values were increased by %f)" ), *WhatPrefix, GetNthBitAsChar(ActualValueMutationBitMask, 2), GetNthBitAsChar(ActualValueMutationBitMask, 1), GetNthBitAsChar(ActualValueMutationBitMask, 0), GetNthBitAsChar(ExpectedValueMutationBitMask, 2), GetNthBitAsChar(ExpectedValueMutationBitMask, 1), GetNthBitAsChar(ExpectedValueMutationBitMask, 0), Difference); };
534 Объявляет — GetMutatedValueCallable<FRotator> GetMutatedValueCallableImpl = [](const FRotator& BaseValue, uint32 MutationBitMask, double Difference) { return FRotator( BaseValue.Pitch + GetNthBitAsUInt32(MutationBitMask, 2) * Difference, BaseValue.Yaw + GetNthBitAsUInt32(MutationBitMask, 1) * Difference, BaseValue.Roll + GetNthBitAsUInt32(MutationBitMask, 0) * Difference ); };
543 Возвращает RunMutationTestImpl<FRotator>(WhatPrefix, BaseValue, MaxFRotatorMutationBitMask, Difference, Tolerance, GetWhatCallableImpl, GetMutatedValueCallableImpl)
```

<a id="sym-1356570"></a>

## FAutomationNearlyEqualTest::RunFRotatorMutationTest::__anonbba2fe040402

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 518 · function

```
FAutomationNearlyEqualTest::RunFRotatorMutationTest::__anonbba2fe040402(const FString& WhatPrefix, uint32 ActualValueMutationBitMask, uint32 ExpectedValueMutationBitMask, double Difference)
```

Лямбда AST · строки 518–532

```
517 Захват лямбды — []
519 Возвращает FString::Printf( TEXT( "%s: the actual FRotator value is not nearly equal to the expected FRotator value\n" "(mutation mask for actual value is (%c, %c, %c), mutation mask for expected value is (%c, %c, %c), values were increased by %f)" ), *WhatPrefix, GetNthBitAsChar(ActualValueMutationBitMask, 2), GetNthBitAsChar(ActualValueMutationBitMask, 1), GetNthBitAsChar(ActualValueMutationBitMask, 0), GetNthBitAsChar(ExpectedValueMutationBitMask, 2), GetNthBitAsChar(ExpectedValueMutationBitMask, 1), GetNthBitAsChar(ExpectedValueMutationBitMask, 0), Difference)
```

<a id="sym-1356571"></a>

## FAutomationNearlyEqualTest::RunFRotatorMutationTest::__anonbba2fe040502

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 535 · function

```
FAutomationNearlyEqualTest::RunFRotatorMutationTest::__anonbba2fe040502(const FRotator& BaseValue, uint32 MutationBitMask, double Difference)
```

Лямбда AST · строки 535–541

```
534 Захват лямбды — []
536 Возвращает FRotator( BaseValue.Pitch + GetNthBitAsUInt32(MutationBitMask, 2) * Difference, BaseValue.Yaw + GetNthBitAsUInt32(MutationBitMask, 1) * Difference, BaseValue.Roll + GetNthBitAsUInt32(MutationBitMask, 0) * Difference )
```

<a id="sym-1356572"></a>

## FAutomationNearlyEqualTest::RunFTransformMutationTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 547 · function

```
int32 FAutomationNearlyEqualTest::RunFTransformMutationTest(const FString & WhatPrefix,const FTransform & BaseValue,double Difference,float Tolerance)
```

AST · строки 547–602

```
549 Объявляет — GetWhatCallable GetWhatCallableImpl = [](const FString& WhatPrefix, uint32 ActualValueMutationBitMask, uint32 ExpectedValueMutationBitMask, double Difference) { return FString::Printf( TEXT( "%s: the actual FTransform value is not nearly equal to the expected FTransform value\n" "(mutation mask for actual value is (%c, %c, %c, %c, %c, %c, %c, %c, %c), " "mutation mask for expected value is (%c, %c, %c, %c, %c, %c, %c, %c, %c), values were increased by %f)" ), *WhatPrefix, GetNthBitAsChar(ActualValueMutationBitMask, 8), GetNthBitAsChar(ActualValueMutationBitMask, 7), GetNthBitAsChar(ActualValueMutationBitMask, 6), GetNthBitAsChar(ActualValueMutationBitMask, 5), GetNthBitAsChar(ActualValueMutationBitMask, 4), GetNthBitAsChar(ActualValueMutationBitMask, 3), GetNthBitAsChar(ActualValueMutationBitMask, 2), GetNthBitAsChar(ActualValueMutationBitMask, 1), GetNthBitAsChar(ActualValueMutationBitMask, 0), GetNthBitAsChar(ExpectedValueMutationBitMask, 8), GetNthBitAsChar(ExpectedValueMutationBitMask, 7), GetNthBitAsChar(ExpectedValueMutationBitMask, 6), GetNthBitAsChar(ExpectedValueMutationBitMask, 5), GetNthBitAsChar(ExpectedValueMutationBitMask, 4), GetNthBitAsChar(ExpectedValueMutationBitMask, 3), GetNthBitAsChar(ExpectedValueMutationBitMask, 2), GetNthBitAsChar(ExpectedValueMutationBitMask, 1), GetNthBitAsChar(ExpectedValueMutationBitMask, 0), Difference); };
579 Объявляет — GetMutatedValueCallable<FTransform> GetMutatedValueCallableImpl = [](const FTransform& BaseValue, uint32 MutationBitMask, double Difference) { return FTransform( FRotator( BaseValue.Rotator().Pitch + GetNthBitAsUInt32(MutationBitMask, 8) * Difference, BaseValue.Rotator().Yaw + GetNthBitAsUInt32(MutationBitMask, 7) * Difference, BaseValue.Rotator().Roll + GetNthBitAsUInt32(MutationBitMask, 6) * Difference ), FVector( BaseValue.GetTranslation().X + GetNthBitAsUInt32(MutationBitMask, 5) * Difference, BaseValue.GetTranslation().Y + GetNthBitAsUInt32(MutationBitMask, 4) * Difference, BaseValue.GetTranslation().Z + GetNthBitAsUInt32(MutationBitMask, 3) * Difference ), FVector( BaseValue.GetScale3D().X + GetNthBitAsUInt32(MutationBitMask, 2) * Difference, BaseValue.GetScale3D().Y + GetNthBitAsUInt32(MutationBitMask, 1) * Difference, BaseValue.GetScale3D().Z + GetNthBitAsUInt32(MutationBitMask, 0) * Difference ) ); };
600 Возвращает RunMutationTestImpl<FTransform>(WhatPrefix, BaseValue, MaxFTransformMutationBitMask, Difference, Tolerance, GetWhatCallableImpl, GetMutatedValueCallableImpl)
```

<a id="sym-1356573"></a>

## FAutomationNearlyEqualTest::RunFTransformMutationTest::__anonbba2fe040602

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 550 · function

```
FAutomationNearlyEqualTest::RunFTransformMutationTest::__anonbba2fe040602(const FString& WhatPrefix, uint32 ActualValueMutationBitMask, uint32 ExpectedValueMutationBitMask, double Difference)
```

Лямбда AST · строки 550–577

```
549 Захват лямбды — []
551 Возвращает FString::Printf( TEXT( "%s: the actual FTransform value is not nearly equal to the expected FTransform value\n" "(mutation mask for actual value is (%c, %c, %c, %c, %c, %c, %c, %c, %c), " "mutation mask for expected value is (%c, %c, %c, %c, %c, %c, %c, %c, %c), values were increased by %f)" ), *WhatPrefix, GetNthBitAsChar(ActualValueMutationBitMask, 8), GetNthBitAsChar(ActualValueMutationBitMask, 7), GetNthBitAsChar(ActualValueMutationBitMask, 6), GetNthBitAsChar(ActualValueMutationBitMask, 5), GetNthBitAsChar(ActualValueMutationBitMask, 4), GetNthBitAsChar(ActualValueMutationBitMask, 3), GetNthBitAsChar(ActualValueMutationBitMask, 2), GetNthBitAsChar(ActualValueMutationBitMask, 1), GetNthBitAsChar(ActualValueMutationBitMask, 0), GetNthBitAsChar(ExpectedValueMutationBitMask, 8), GetNthBitAsChar(ExpectedValueMutationBitMask, 7), GetNthBitAsChar(ExpectedValueMutationBitMask, 6), GetNthBitAsChar(ExpectedValueMutationBitMask, 5), GetNthBitAsChar(ExpectedValueMutationBitMask, 4), GetNthBitAsChar(ExpectedValueMutationBitMask, 3), GetNthBitAsChar(ExpectedValueMutationBitMask, 2), GetNthBitAsChar(ExpectedValueMutationBitMask, 1), GetNthBitAsChar(ExpectedValueMutationBitMask, 0), Difference)
```

<a id="sym-1356574"></a>

## FAutomationNearlyEqualTest::RunFTransformMutationTest::__anonbba2fe040702

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 580 · function

```
FAutomationNearlyEqualTest::RunFTransformMutationTest::__anonbba2fe040702(const FTransform& BaseValue, uint32 MutationBitMask, double Difference)
```

Лямбда AST · строки 580–598

```
579 Захват лямбды — []
581 Возвращает FTransform( FRotator( BaseValue.Rotator().Pitch + GetNthBitAsUInt32(MutationBitMask, 8) * Difference, BaseValue.Rotator().Yaw + GetNthBitAsUInt32(MutationBitMask, 7) * Difference, BaseValue.Rotator().Roll + GetNthBitAsUInt32(MutationBitMask, 6) * Difference ), FVector( BaseValue.GetTranslation().X + GetNthBitAsUInt32(MutationBitMask, 5) * Difference, BaseValue.GetTranslation().Y + GetNthBitAsUInt32(MutationBitMask, 4) * Difference, BaseValue.GetTranslation().Z + GetNthBitAsUInt32(MutationBitMask, 3) * Difference ), FVector( BaseValue.GetScale3D().X + GetNthBitAsUInt32(MutationBitMask, 2) * Difference, BaseValue.GetScale3D().Y + GetNthBitAsUInt32(MutationBitMask, 1) * Difference, BaseValue.GetScale3D().Z + GetNthBitAsUInt32(MutationBitMask, 0) * Difference ) )
```

<a id="sym-1356575"></a>

## FAutomationNearlyEqualTest::RunMutationTestImpl

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 645 · function

```
int32 FAutomationNearlyEqualTest::RunMutationTestImpl(const FString & WhatPrefix,const T & BaseValue,uint32 MaxMutationBitMask,float Difference,float Tolerance,GetWhatCallable GetWhatCallableImpl,GetMutatedValueCallable<T> GetMutatedValueCallableImpl)
```

AST · строки 645–674

```
648 Вызывает check(Difference != 0.f)
649 Вызывает check(Tolerance > 0.f)
651 Объявляет — int32 CasesCheckedTotal = 0;
653 Цикл — for (uint32 ActualValueMutationBitMask = 0; ActualValueMutationBitMask <= MaxMutationBitMask; ++ActualValueMutationBitMask)
655   Цикл — for (uint32 ExpectedValueMutationBitMask = 0; ExpectedValueMutationBitMask <= MaxMutationBitMask; ++ExpectedValueMutationBitMask)
657     Если (ActualValueMutationBitMask == ExpectedValueMutationBitMask)
660       Переходит к следующей итерации — continue;
664     Объявляет — const FString WhatMessage(GetWhatCallableImpl(WhatPrefix, ActualValueMutationBitMask, ExpectedValueMutationBitMask, Difference));
665     Объявляет — const T ActualValue(GetMutatedValueCallableImpl(BaseValue, ActualValueMutationBitMask, Difference));
666     Объявляет — const T ExpectedValue(GetMutatedValueCallableImpl(BaseValue, ExpectedValueMutationBitMask, Difference));
668     Вызывает TestNearlyEqual(WhatMessage, ActualValue, ExpectedValue, Tolerance)
669     Операция — ++CasesCheckedTotal
673 Возвращает CasesCheckedTotal
```

<a id="sym-1356576"></a>

## FAutomationNearlyEqualTest::GetNthBitAsUInt32

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 676 · function

```
uint32 FAutomationNearlyEqualTest::GetNthBitAsUInt32(uint32 Value,uint32 BitIndex)
```

AST · строки 676–679

```
678 Возвращает ((Value & (1 << BitIndex)) == 0 ? 0 : 1)
```

<a id="sym-1356577"></a>

## FAutomationNearlyEqualTest::GetNthBitAsChar

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 681 · function

```
char FAutomationNearlyEqualTest::GetNthBitAsChar(uint32 Value,uint32 BitIndex)
```

AST · строки 681–684

```
683 Возвращает (GetNthBitAsUInt32(Value, BitIndex) == 1 ? '1' : '0')
```

<a id="sym-1356578"></a>

## FAutomationNearlyEqualTest::ActualFloatValue

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 701 · prototype

```
const float FAutomationNearlyEqualTest::ActualFloatValue(BaseFloatValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1356579"></a>

## FAutomationNearlyEqualTest::ExpectedFloatValue

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 702 · prototype

```
const float FAutomationNearlyEqualTest::ExpectedFloatValue(BaseFloatValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1356580"></a>

## FAutomationNearlyEqualTest::ActualDoubleValue

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 708 · prototype

```
const double FAutomationNearlyEqualTest::ActualDoubleValue(BaseDoubleValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1356581"></a>

## FAutomationNearlyEqualTest::ExpectedDoubleValue

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 709 · prototype

```
const double FAutomationNearlyEqualTest::ExpectedDoubleValue(BaseDoubleValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1356582"></a>

## FAutomationNearlyEqualTest::ExpectedFVectorValue

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 715 · prototype

```
const FVector & FAutomationNearlyEqualTest::ExpectedFVectorValue(ActualFVectorValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1356583"></a>

## FAutomationNearlyEqualTest::BaseFVectorValue

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 716 · prototype

```
const FVector & FAutomationNearlyEqualTest::BaseFVectorValue(ActualFVectorValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1356584"></a>

## FAutomationNearlyEqualTest::ExpectedFRotatorValue

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 719 · prototype

```
const FRotator & FAutomationNearlyEqualTest::ExpectedFRotatorValue(ActualFRotatorValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1356585"></a>

## FAutomationNearlyEqualTest::BaseFRotatorValue

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 720 · prototype

```
const FRotator & FAutomationNearlyEqualTest::BaseFRotatorValue(ActualFRotatorValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1356586"></a>

## FAutomationNearlyEqualTest::ExpectedFTransformValue

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 723 · prototype

```
const FTransform & FAutomationNearlyEqualTest::ExpectedFTransformValue(ActualFTransformValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1356587"></a>

## FAutomationNearlyEqualTest::BaseFTransformValue

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 724 · prototype

```
const FTransform & FAutomationNearlyEqualTest::BaseFTransformValue(ActualFTransformValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1356588"></a>

## FAutomationTestNearlyEqualFloatPositive::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 731 · function

```
bool FAutomationTestNearlyEqualFloatPositive::RunTest(const FString & Parameters)
```

AST · строки 731–755

```
734 Вызывает RunSimpleTest<float>(TEXT("The same float values with null tolerance"), ActualFloatValue, ExpectedFloatValue, NullTolerance)
736 Вызывает RunSimpleTest<float>(TEXT("The same float values with positive tolerance"), ActualFloatValue, ExpectedFloatValue, PositiveTolerance)
738 Вызывает RunFloatMutationTest(TEXT("Mutation of base float value with the same positive difference and tolerance (edge case)"), BaseFloatValue, PositiveDifference, PositiveTolerance)
740 Вызывает RunFloatMutationTest(TEXT("Mutation of base float value with negative difference and positive tolerance that are equal after being placed in Abs"), BaseFloatValue, -PositiveDifference, PositiveTolerance)
742 Вызывает RunFloatMutationTest(TEXT("Mutation of base float value with positive half difference and positive tolerance"), BaseFloatValue, PositiveHalfDifference, PositiveTolerance)
744 Вызывает RunFloatMutationTest(TEXT("Mutation of base float value with negative half difference and positive tolerance"), BaseFloatValue, -PositiveHalfDifference, PositiveTolerance)
748 Объявляет — const int32 ErrorTotal = ExecutionInfo.GetErrorTotal();
749 Объявляет — const int32 ExpectedErrorTotal = 0;
751 Вызывает ExecutionInfo.RemoveAllEvents(EAutomationEventType::Error)
752 Вызывает TestEqual(TestFailMessage, ErrorTotal, ExpectedErrorTotal)
754 Возвращает true
```

<a id="sym-1356589"></a>

## FAutomationTestNearlyEqualFloatNegative::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 758 · function

```
bool FAutomationTestNearlyEqualFloatNegative::RunTest(const FString & Parameters)
```

AST · строки 758–778

```
760 Объявляет — int32 CasesCheckedTotal = 0;
763 Обновляет CasesCheckedTotal операцией += с RunSimpleTest<float>(TEXT("Different float values with null tolerance"), ActualFloatValue, ExpectedFloatValueForNullTolerance, NullTolerance)
765 Обновляет CasesCheckedTotal операцией += с RunSimpleTest<float>(TEXT("Different float values with positive tolerance"), ActualFloatValue, ExpectedFloatValueOutOfTolerance, PositiveTolerance)
767 Обновляет CasesCheckedTotal операцией += с RunFloatMutationTest(TEXT("Mutation of base float value with positive difference that is greater than positive tolerance"), BaseFloatValue, FloatDifferenceToGetOutOfTolerance, PositiveTolerance)
769 Обновляет CasesCheckedTotal операцией += с RunFloatMutationTest(TEXT("Mutation of base float value with negative difference which absolute value is greater than positive tolerance"), BaseFloatValue, -FloatDifferenceToGetOutOfTolerance, PositiveTolerance)
773 Объявляет — const int32 ErrorTotal = ExecutionInfo.GetErrorTotal();
774 Вызывает ExecutionInfo.RemoveAllEvents(EAutomationEventType::Error)
775 Вызывает TestEqual(TestFailMessage, ErrorTotal, CasesCheckedTotal)
777 Возвращает true
```

<a id="sym-1356590"></a>

## FAutomationTestNearlyEqualDoublePositive::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 781 · function

```
bool FAutomationTestNearlyEqualDoublePositive::RunTest(const FString & Parameters)
```

AST · строки 781–804

```
784 Вызывает RunSimpleTest<double>(TEXT("The same double values with null tolerance"), ActualDoubleValue, ExpectedDoubleValue, NullTolerance)
786 Вызывает RunSimpleTest<double>(TEXT("The same double values with positive tolerance"), ActualDoubleValue, ExpectedDoubleValue, PositiveTolerance)
788 Вызывает RunDoubleMutationTest(TEXT("Mutation of base double value with the same positive difference and tolerance (edge case)"), BaseDoubleValue, PositiveDifference, PositiveTolerance)
790 Вызывает RunDoubleMutationTest(TEXT("Mutation of base double value with negative difference and positive tolerance that are equal after being placed in Abs"), BaseDoubleValue, -PositiveDifference, PositiveTolerance)
792 Вызывает RunDoubleMutationTest(TEXT("Mutation of base double value with positive half difference and positive tolerance"), BaseDoubleValue, PositiveHalfDifference, PositiveTolerance)
794 Вызывает RunDoubleMutationTest(TEXT("Mutation of base double value with negative half difference and positive tolerance"), BaseDoubleValue, -PositiveHalfDifference, PositiveTolerance)
798 Объявляет — const int32 ErrorTotal = ExecutionInfo.GetErrorTotal();
799 Объявляет — const int32 ExpectedErrorTotal = 0;
801 Вызывает TestEqual(TestFailMessage, ErrorTotal, ExpectedErrorTotal)
803 Возвращает true
```

<a id="sym-1356591"></a>

## FAutomationTestNearlyEqualDoubleNegative::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 807 · function

```
bool FAutomationTestNearlyEqualDoubleNegative::RunTest(const FString & Parameters)
```

AST · строки 807–827

```
809 Объявляет — int32 CasesCheckedTotal = 0;
812 Обновляет CasesCheckedTotal операцией += с RunSimpleTest<double>(TEXT("Different double values with null tolerance"), ActualDoubleValue, ExpectedDoubleValueForNullTolerance, NullTolerance)
814 Обновляет CasesCheckedTotal операцией += с RunSimpleTest<double>(TEXT("Different double values with positive tolerance"), ActualDoubleValue, ExpectedDoubleValueOutOfTolerance, PositiveTolerance)
816 Обновляет CasesCheckedTotal операцией += с RunDoubleMutationTest(TEXT("Mutation of base double value with positive difference that is greater than positive tolerance"), BaseDoubleValue, DoubleDifferenceToGetOutOfTolerance, PositiveTolerance)
818 Обновляет CasesCheckedTotal операцией += с RunDoubleMutationTest(TEXT("Mutation of base double value with negative difference which absolute value is greater than positive tolerance"), BaseDoubleValue, -DoubleDifferenceToGetOutOfTolerance, PositiveTolerance)
822 Объявляет — const int32 ErrorTotal = ExecutionInfo.GetErrorTotal();
823 Вызывает ExecutionInfo.RemoveAllEvents(EAutomationEventType::Error)
824 Вызывает TestEqual(TestFailMessage, ErrorTotal, CasesCheckedTotal)
826 Возвращает true
```

<a id="sym-1356592"></a>

## FAutomationTestNearlyEqualFVectorPositive::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 830 · function

```
bool FAutomationTestNearlyEqualFVectorPositive::RunTest(const FString & Parameters)
```

AST · строки 830–853

```
833 Вызывает RunSimpleTest<FVector>(TEXT("The same FVector values with null tolerance"), ActualFVectorValue, ExpectedFVectorValue, NullTolerance)
835 Вызывает RunSimpleTest<FVector>(TEXT("The same FVector values with positive tolerance"), ActualFVectorValue, ExpectedFVectorValue, PositiveTolerance)
837 Вызывает RunFVectorMutationTest(TEXT("Mutation of base FVector value with the same positive difference and tolerance (edge case)"), BaseFVectorValue, PositiveDifference, PositiveTolerance)
839 Вызывает RunFVectorMutationTest(TEXT("Mutation of base FVector value with negative difference and positive tolerance that are equal after being placed in Abs"), BaseFVectorValue, -PositiveDifference, PositiveTolerance)
841 Вызывает RunFVectorMutationTest(TEXT("Mutation of base FVector value with positive half difference and positive tolerance"), BaseFVectorValue, PositiveHalfDifference, PositiveTolerance)
843 Вызывает RunFVectorMutationTest(TEXT("Mutation of base FVector value with negative half difference and positive tolerance"), BaseFVectorValue, -PositiveHalfDifference, PositiveTolerance)
847 Объявляет — const int32 ErrorTotal = ExecutionInfo.GetErrorTotal();
848 Объявляет — const int32 ExpectedErrorTotal = 0;
850 Вызывает TestEqual(TestFailMessage, ErrorTotal, ExpectedErrorTotal)
852 Возвращает true
```

<a id="sym-1356593"></a>

## FAutomationTestNearlyEqualFVectorNegative::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 856 · function

```
bool FAutomationTestNearlyEqualFVectorNegative::RunTest(const FString & Parameters)
```

AST · строки 856–872

```
858 Объявляет — int32 CasesCheckedTotal = 0;
861 Обновляет CasesCheckedTotal операцией += с RunFVectorMutationTest(TEXT("Mutation of base FVector value with positive difference that is greater than positive tolerance"), BaseFVectorValue, PositiveDifference + 0.1f, PositiveTolerance)
863 Обновляет CasesCheckedTotal операцией += с RunFVectorMutationTest(TEXT("Mutation of base FVector value with negative difference which absolute value is greater than positive tolerance"), BaseFVectorValue, -PositiveDifference - 0.1f, PositiveTolerance)
867 Объявляет — const int32 ErrorTotal = ExecutionInfo.GetErrorTotal();
868 Вызывает ExecutionInfo.RemoveAllEvents(EAutomationEventType::Error)
869 Вызывает TestEqual(TestFailMessage, ErrorTotal, CasesCheckedTotal)
871 Возвращает true
```

<a id="sym-1356594"></a>

## FAutomationTestNearlyEqualFRotatorPositive::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 875 · function

```
bool FAutomationTestNearlyEqualFRotatorPositive::RunTest(const FString & Parameters)
```

AST · строки 875–898

```
878 Вызывает RunSimpleTest<FRotator>(TEXT("The same FRotator values with null tolerance"), ActualFRotatorValue, ExpectedFRotatorValue, NullTolerance)
880 Вызывает RunSimpleTest<FRotator>(TEXT("The same FRotator values with positive tolerance"), ActualFRotatorValue, ExpectedFRotatorValue, PositiveTolerance)
882 Вызывает RunFRotatorMutationTest(TEXT("Mutation of base FRotator value with the same positive difference and tolerance (edge case)"), BaseFRotatorValue, PositiveDifference, PositiveTolerance)
884 Вызывает RunFRotatorMutationTest(TEXT("Mutation of base FRotator value with negative difference and positive tolerance that are equal after being placed in Abs"), BaseFRotatorValue, -PositiveDifference, PositiveTolerance)
886 Вызывает RunFRotatorMutationTest(TEXT("Mutation of base FRotator value with positive half difference and positive tolerance"), BaseFRotatorValue, PositiveHalfDifference, PositiveTolerance)
888 Вызывает RunFRotatorMutationTest(TEXT("Mutation of base FRotator value with negative half difference and positive tolerance"), BaseFRotatorValue, -PositiveHalfDifference, PositiveTolerance)
892 Объявляет — const int32 ErrorTotal = ExecutionInfo.GetErrorTotal();
893 Объявляет — const int32 ExpectedErrorTotal = 0;
895 Вызывает TestEqual(TestFailMessage, ErrorTotal, ExpectedErrorTotal)
897 Возвращает true
```

<a id="sym-1356595"></a>

## FAutomationTestNearlyEqualFRotatorNegative::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 901 · function

```
bool FAutomationTestNearlyEqualFRotatorNegative::RunTest(const FString & Parameters)
```

AST · строки 901–917

```
903 Объявляет — int32 CasesCheckedTotal = 0;
906 Обновляет CasesCheckedTotal операцией += с RunFRotatorMutationTest(TEXT("Mutation of base FRotator value with positive difference that is greater than positive tolerance"), BaseFRotatorValue, PositiveDifference + 1, PositiveTolerance)
908 Обновляет CasesCheckedTotal операцией += с RunFRotatorMutationTest(TEXT("Mutation of base FRotator value with negative difference which absolute value is greater than positive tolerance"), BaseFRotatorValue, -PositiveDifference - 1, PositiveTolerance)
912 Объявляет — const int32 ErrorTotal = ExecutionInfo.GetErrorTotal();
913 Вызывает ExecutionInfo.RemoveAllEvents(EAutomationEventType::Error)
914 Вызывает TestEqual(TestFailMessage, ErrorTotal, CasesCheckedTotal)
916 Возвращает true
```

<a id="sym-1356596"></a>

## FAutomationTestNearlyEqualFTransformPositive::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 920 · function

```
bool FAutomationTestNearlyEqualFTransformPositive::RunTest(const FString & Parameters)
```

AST · строки 920–943

```
923 Вызывает RunSimpleTest<FTransform>(TEXT("The same FTransform values with null tolerance"), ActualFTransformValue, ExpectedFTransformValue, NullTolerance)
925 Вызывает RunSimpleTest<FTransform>(TEXT("The same FTransform values with positive tolerance"), ActualFTransformValue, ExpectedFTransformValue, PositiveTolerance)
927 Вызывает RunFTransformMutationTest(TEXT("Mutation of base FTransform value with the same positive difference and tolerance (edge case)"), BaseFTransformValue, PositiveDifference, PositiveTolerance)
929 Вызывает RunFTransformMutationTest(TEXT("Mutation of base FTransform value with negative difference and positive tolerance that are equal after being placed in Abs"), BaseFTransformValue, -PositiveDifference, PositiveTolerance)
931 Вызывает RunFTransformMutationTest(TEXT("Mutation of base FTransform value with positive half difference and positive tolerance"), BaseFTransformValue, PositiveHalfDifference, PositiveTolerance)
933 Вызывает RunFTransformMutationTest(TEXT("Mutation of base FTransform value with negative half difference and positive tolerance"), BaseFTransformValue, -PositiveHalfDifference, PositiveTolerance)
937 Объявляет — const int32 ErrorTotal = ExecutionInfo.GetErrorTotal();
938 Объявляет — const int32 ExpectedErrorTotal = 0;
940 Вызывает TestEqual(TestFailMessage, ErrorTotal, ExpectedErrorTotal)
942 Возвращает true
```

<a id="sym-1356597"></a>

## FAutomationTestNearlyEqualFTransformNegative::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 946 · function

```
bool FAutomationTestNearlyEqualFTransformNegative::RunTest(const FString & Parameters)
```

AST · строки 946–962

```
948 Объявляет — int32 CasesCheckedTotal = 0;
951 Обновляет CasesCheckedTotal операцией += с RunFTransformMutationTest(TEXT("Mutation of base FTransform value with positive difference that is greater than positive tolerance"), BaseFTransformValue, PositiveDifference + 0.1f, PositiveTolerance)
953 Обновляет CasesCheckedTotal операцией += с RunFTransformMutationTest(TEXT("Mutation of base FTransform value with negative difference which absolute value is greater than positive tolerance"), BaseFTransformValue, -PositiveDifference - 0.1f, PositiveTolerance)
957 Объявляет — const int32 ErrorTotal = ExecutionInfo.GetErrorTotal();
958 Вызывает ExecutionInfo.RemoveAllEvents(EAutomationEventType::Error)
959 Вызывает TestEqual(TestFailMessage, ErrorTotal, CasesCheckedTotal)
961 Возвращает true
```

<a id="sym-1356598"></a>

## FAutomationTestInequalityBool::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 965 · function

```
bool FAutomationTestInequalityBool::RunTest(const FString & Parameters)
```

AST · строки 965–973

```
967 Вызывает TestTrue("True constant", true)
968 Вызывает TestTrue("True int", 1)
969 Вызывает TestFalse("False constant", false)
970 Вызывает TestFalse("False int", 0)
972 Возвращает true
```

<a id="sym-1356599"></a>

## FAutomationTestInequalityPointer::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 976 · function

```
bool FAutomationTestInequalityPointer::RunTest(const FString & Parameters)
```

AST · строки 976–1001

```
978 Объявляет — int32 StackValue = 42;
979 Объявляет — int32* StackPointer = &StackValue;
980 Объявляет — int32* SameStackPointer = &StackValue;
981 Объявляет — int32 OtherStackValue = 42;
982 Объявляет — int32* OtherStackPointer = &OtherStackValue;
983 Объявляет — UWorld* World = UWorld::CreateWorld(EWorldType::Game, false);
984 Объявляет — UWorld* SameWorld = World;
985 Объявляет — UWorld* OtherWorld = UWorld::CreateWorld(EWorldType::Game, false);
987 Вызывает TestSamePtr("Identity stack primitive", StackPointer, StackPointer)
988 Вызывает TestSamePtr("Identity world object", World, World)
989 Вызывает TestSamePtr("Same stack primitive", SameStackPointer, StackPointer)
990 Вызывает TestSamePtr("Same world object", SameWorld, World)
991 Вызывает TestNotSamePtr("Other stack primitive", OtherStackPointer, StackPointer)
992 Вызывает TestNotSamePtr("Other world object", OtherWorld, World)
993 Вызывает TestNotNull("Stack primitive not null", StackPointer)
994 Вызывает TestNotNull("Constructed World object not null", World)
995 Вызывает TestNull("Nullptr", nullptr)
997 Вызывает World->DestroyWorld(false)
998 Вызывает OtherWorld->DestroyWorld(false)
1000 Возвращает true
```

<a id="sym-1356600"></a>

## FAutomationTestInequalityReference::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 1004 · function

```
bool FAutomationTestInequalityReference::RunTest(const FString & Parameters)
```

AST · строки 1004–1025

```
1006 Объявляет — int32 StackValue = 42;
1007 Объявляет — int32& StackRef = StackValue;
1008 Объявляет — int32& SameStackRef = StackValue;
1009 Объявляет — int32 OtherStackValue = 42;
1010 Объявляет — int32& OtherStackRef = OtherStackValue;
1011 Объявляет — int32&& StackRValRef = 42;
1012 Объявляет — int32& StackLValFromRvalRef = StackRValRef;
1014 Вызывает TestSame("Identity primitive", StackRef, StackRef)
1015 Вызывает TestSame("Identity value", StackValue, StackRef)
1016 Вызывает TestSame("Same primitive", SameStackRef, StackRef)
1017 Вызывает TestSame("Identity rvalue", StackRValRef, StackRValRef)
1018 Вызывает TestSame("Same rvalue and lvalue", StackLValFromRvalRef, StackRValRef)
1019 Вызывает TestNotSame("Other primitive", OtherStackRef, StackRef)
1020 Вызывает TestNotSame("Other value", OtherStackValue, StackRef)
1021 Вызывает TestNotSame("Other rvalue", StackRValRef, StackRef)
1022 Вызывает TestNotSame("Other lvalue from rvalue", StackLValFromRvalRef, StackRef)
1024 Возвращает true
```

<a id="sym-1356601"></a>

## FAutomationTestInequalityInt32::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 1028 · function

```
bool FAutomationTestInequalityInt32::RunTest(const FString & Parameters)
```

AST · строки 1028–1056

```
1030 Объявляет — int32 Expected(42);
1031 Объявляет — int32 Identical(Expected);
1032 Объявляет — int32 Zero(0);
1033 Объявляет — int32 LargePositive(2048);
1034 Объявляет — int32 LargeNegative(-2048);
1035 Объявляет — int32 MaxPositive(INT32_MAX);
1036 Объявляет — int32 MaxNegative(INT32_MIN);
1038 Вызывает TestEqual(TEXT("Identity equal"), Identical, Expected)
1039 Вызывает TestNotEqual(TEXT("Zero unequal"), Zero, Expected)
1040 Вызывает TestNotEqual(TEXT("Positive unequal"), LargePositive, Expected)
1041 Вызывает TestNotEqual(TEXT("Negative unequal"), LargeNegative, Expected)
1042 Вызывает TestNotEqual(TEXT("Max unequal"), MaxPositive, Expected)
1043 Вызывает TestNotEqual(TEXT("Min unequal"), MaxNegative, Expected)
1044 Вызывает TestLessEqual(TEXT("Identity LE"), Identical, Expected)
1045 Вызывает TestLessEqual(TEXT("Less LE"), LargeNegative, Expected)
1046 Вызывает TestLessThan(TEXT("Min LE"), MaxNegative, Expected)
1047 Вызывает TestLessThan(TEXT("Less than"), LargeNegative, Expected)
1048 Вызывает TestLessThan(TEXT("Min less than"), MaxNegative, Expected)
1049 Вызывает TestGreaterEqual(TEXT("Identity GE"), Identical, Expected)
1050 Вызывает TestGreaterEqual(TEXT("Less GE"), LargePositive, Expected)
1051 Вызывает TestGreaterEqual(TEXT("Max GE"), MaxPositive, Expected)
1052 Вызывает TestGreaterThan(TEXT("Greater than"), LargePositive, Expected)
1053 Вызывает TestGreaterThan(TEXT("Max greater than"), MaxPositive, Expected)
1055 Возвращает true
```

<a id="sym-1356602"></a>

## FAutomationTestInequalityInt64::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 1059 · function

```
bool FAutomationTestInequalityInt64::RunTest(const FString & Parameters)
```

AST · строки 1059–1087

```
1061 Объявляет — int64 Expected(42);
1062 Объявляет — int64 Identical(Expected);
1063 Объявляет — int64 Zero(0);
1064 Объявляет — int64 LargePositive(2048);
1065 Объявляет — int64 LargeNegative(-2048);
1066 Объявляет — int64 MaxPositive(INT64_MAX);
1067 Объявляет — int64 MaxNegative(INT64_MIN);
1069 Вызывает TestEqual(TEXT("Identity equal"), Identical, Expected)
1070 Вызывает TestNotEqual(TEXT("Zero unequal"), Zero, Expected)
1071 Вызывает TestNotEqual(TEXT("Positive unequal"), LargePositive, Expected)
1072 Вызывает TestNotEqual(TEXT("Negative unequal"), LargeNegative, Expected)
1073 Вызывает TestNotEqual(TEXT("Max unequal"), MaxPositive, Expected)
1074 Вызывает TestNotEqual(TEXT("Min unequal"), MaxNegative, Expected)
1075 Вызывает TestLessEqual(TEXT("Identity LE"), Identical, Expected)
1076 Вызывает TestLessEqual(TEXT("Less LE"), LargeNegative, Expected)
1077 Вызывает TestLessThan(TEXT("Min LE"), MaxNegative, Expected)
1078 Вызывает TestLessThan(TEXT("Less than"), LargeNegative, Expected)
1079 Вызывает TestLessThan(TEXT("Min less than"), MaxNegative, Expected)
1080 Вызывает TestGreaterEqual(TEXT("Identity GE"), Identical, Expected)
1081 Вызывает TestGreaterEqual(TEXT("Less GE"), LargePositive, Expected)
1082 Вызывает TestGreaterEqual(TEXT("Max GE"), MaxPositive, Expected)
1083 Вызывает TestGreaterThan(TEXT("Greater than"), LargePositive, Expected)
1084 Вызывает TestGreaterThan(TEXT("Max greater than"), MaxPositive, Expected)
1086 Возвращает true
```

<a id="sym-1356603"></a>

## FAutomationTestInequalitySizeT::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 1090 · function

```
bool FAutomationTestInequalitySizeT::RunTest(const FString & Parameters)
```

AST · строки 1090–1115

```
1092 Объявляет — SIZE_T Expected(42);
1093 Объявляет — SIZE_T Identical(Expected);
1094 Объявляет — SIZE_T Zero(0);
1095 Объявляет — SIZE_T LargePositive(2048);
1096 Объявляет — SIZE_T SmallPositive(17);
1098 Вызывает TestEqual(TEXT("Identity equal"), Identical, Expected)
1099 Вызывает TestNotEqual(TEXT("Zero unequal"), Zero, Expected)
1100 Вызывает TestNotEqual(TEXT("Positive unequal"), LargePositive, Expected)
1101 Вызывает TestLessEqual(TEXT("Identity LE"), Identical, Expected)
1102 Вызывает TestLessEqual(TEXT("Less LE"), SmallPositive, Expected)
1103 Вызывает TestLessThan(TEXT("Less than"), SmallPositive, Expected)
1104 Вызывает TestGreaterEqual(TEXT("Identity GE"), Identical, Expected)
1105 Вызывает TestGreaterEqual(TEXT("Less GE"), LargePositive, Expected)
1106 Вызывает TestGreaterThan(TEXT("Greater than"), LargePositive, Expected)
1107 Ветка препроцессора — #ifdef SIZE_T_MAX
1108   Объявляет — SIZE_T MaxPositive(SIZE_T_MAX);
1109   Вызывает TestNotEqual(TEXT("Max unequal"), MaxPositive, Expected)
1110   Вызывает TestGreaterEqual(TEXT("Max GE"), MaxPositive, Expected)
1111   Вызывает TestGreaterThan(TEXT("Max greater than"), MaxPositive, Expected)
1114 Возвращает true
```

<a id="sym-1356604"></a>

## FAutomationTestInequalityFloat::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 1118 · function

```
bool FAutomationTestInequalityFloat::RunTest(const FString & Parameters)
```

AST · строки 1118–1177

```
1120 Объявляет — float Expected(42);
1121 Объявляет — float Identical(Expected);
1122 Объявляет — float Zero(0);
1123 Объявляет — float LargePositive(2048);
1124 Объявляет — float LargeNegative(-2048);
1125 Объявляет — float LargeTolerance(1);
1126 Объявляет — float SmallTolerance(UE_SMALL_NUMBER);
1127 Объявляет — float KindaClosePositive(Expected + (UE_KINDA_SMALL_NUMBER * 0.9));
1128 Объявляет — float KindaCloseNegative(Expected - (UE_KINDA_SMALL_NUMBER * 0.9));
1129 Объявляет — float ExtremelyClosePositive(Expected + (UE_SMALL_NUMBER * 0.9));
1130 Объявляет — float ExtremelyCloseNegative(Expected - (UE_SMALL_NUMBER * 0.9));
1132 Вызывает TestNearlyEqual(TEXT("Identity equal"), Identical, Expected)
1133 Вызывает TestNearlyEqual(TEXT("Identity equal low tolerance"), Identical, Expected, LargeTolerance)
1134 Вызывает TestNearlyEqual(TEXT("Identity equal high tolerance"), Identical, Expected, SmallTolerance)
1135 Вызывает TestNearlyEqual(TEXT("Nearby positive equal"), KindaClosePositive, Expected)
1136 Вызывает TestNearlyEqual(TEXT("Nearby positive equal low tolerance"), KindaClosePositive, Expected, LargeTolerance)
1137 Вызывает TestNearlyEqual(TEXT("Nearby positive equal high tolerance"), ExtremelyClosePositive, Expected, SmallTolerance)
1138 Вызывает TestNearlyEqual(TEXT("Nearby negative equal"), KindaCloseNegative, Expected)
1139 Вызывает TestNearlyEqual(TEXT("Nearby negative equal low tolerance"), KindaCloseNegative, Expected, LargeTolerance)
1140 Вызывает TestNearlyEqual(TEXT("Nearby negative equal high tolerance"), ExtremelyCloseNegative, Expected, SmallTolerance)
1142 Вызывает TestEqual(TEXT("Identity equal (forwards to TestNearlyEqual)"), Identical, Expected)
1143 Вызывает TestEqual(TEXT("Identity equal low tolerance (forwards to TestNearlyEqual)"), Identical, Expected, LargeTolerance)
1144 Вызывает TestEqual(TEXT("Identity equal high tolerance (forwards to TestNearlyEqual)"), Identical, Expected, SmallTolerance)
1145 Вызывает TestEqual(TEXT("Nearby positive equal (forwards to TestNearlyEqual)"), KindaClosePositive, Expected)
1146 Вызывает TestEqual(TEXT("Nearby positive equal low tolerance (forwards to TestNearlyEqual)"), KindaClosePositive, Expected, LargeTolerance)
1147 Вызывает TestEqual(TEXT("Nearby positive equal high tolerance (forwards to TestNearlyEqual)"), ExtremelyClosePositive, Expected, SmallTolerance)
1148 Вызывает TestEqual(TEXT("Nearby negative equal (forwards to TestNearlyEqual)"), KindaCloseNegative, Expected)
1149 Вызывает TestEqual(TEXT("Nearby negative equal low tolerance (forwards to TestNearlyEqual)"), KindaCloseNegative, Expected, LargeTolerance)
1150 Вызывает TestEqual(TEXT("Nearby negative equal high tolerance (forwards to TestNearlyEqual)"), ExtremelyCloseNegative, Expected, SmallTolerance)
1152 Вызывает TestNotEqual(TEXT("Zero unequal"), Zero, Expected)
1153 Вызывает TestNotEqual(TEXT("Positive unequal"), LargePositive, Expected)
1154 Вызывает TestNotEqual(TEXT("Nearby positive unequal due to high tolerance"), KindaClosePositive, Expected, SmallTolerance)
1155 Вызывает TestNotEqual(TEXT("Negative unequal"), LargeNegative, Expected)
1156 Вызывает TestNotEqual(TEXT("Nearby negative unequal due to high tolerance"), KindaClosePositive, Expected, SmallTolerance)
1157 Вызывает TestNotEqual(TEXT("Max unequal"), FLT_MAX, Expected)
1158 Вызывает TestNotEqual(TEXT("Min unequal"), FLT_MIN, Expected)
1160 Вызывает TestLessEqual(TEXT("Identity LE"), Identical, Expected)
1161 Вызывает TestLessEqual(TEXT("Identity LE low tolerance"), Identical, Expected, LargeTolerance)
1162 Вызывает TestLessEqual(TEXT("Identity LE high tolerance"), Identical, Expected, SmallTolerance)
1163 Вызывает TestLessEqual(TEXT("Less LE"), LargeNegative, Expected)
1164 Вызывает TestLessThan(TEXT("Min LE"), FLT_MIN, Expected)
1165 Вызывает TestLessThan(TEXT("Less than"), LargeNegative, Expected)
1166 Вызывает TestLessThan(TEXT("Min less than"), FLT_MIN, Expected)
1168 Вызывает TestGreaterEqual(TEXT("Identity GE"), Identical, Expected)
1169 Вызывает TestGreaterEqual(TEXT("Identity GE low tolerance"), Identical, Expected, LargeTolerance)
1170 Вызывает TestGreaterEqual(TEXT("Identity GE high tolerance"), Identical, Expected, SmallTolerance)
1171 Вызывает TestGreaterEqual(TEXT("Less GE"), LargePositive, Expected)
1172 Вызывает TestGreaterEqual(TEXT("Max GE"), FLT_MAX, Expected)
1173 Вызывает TestGreaterThan(TEXT("Greater than"), LargePositive, Expected)
1174 Вызывает TestGreaterThan(TEXT("Max greater than"), FLT_MAX, Expected)
1176 Возвращает true
```

<a id="sym-1356605"></a>

## FAutomationTestInequalityDouble::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 1180 · function

```
bool FAutomationTestInequalityDouble::RunTest(const FString & Parameters)
```

AST · строки 1180–1239

```
1182 Объявляет — double Expected(42);
1183 Объявляет — double Identical(Expected);
1184 Объявляет — double Zero(0);
1185 Объявляет — double LargePositive(2048);
1186 Объявляет — double LargeNegative(-2048);
1187 Объявляет — double SmallTolerance(UE_SMALL_NUMBER);
1188 Объявляет — double LargeTolerance(1);
1189 Объявляет — double KindaClosePositive(Expected + (UE_KINDA_SMALL_NUMBER * 0.9));
1190 Объявляет — double KindaCloseNegative(Expected - (UE_KINDA_SMALL_NUMBER * 0.9));
1191 Объявляет — double ExtremelyClosePositive(Expected + (UE_SMALL_NUMBER * 0.9));
1192 Объявляет — double ExtremelyCloseNegative(Expected - (UE_SMALL_NUMBER * 0.9));
1194 Вызывает TestNearlyEqual(TEXT("Identity equal"), Identical, Expected)
1195 Вызывает TestNearlyEqual(TEXT("Identity equal low tolerance"), Identical, Expected, LargeTolerance)
1196 Вызывает TestNearlyEqual(TEXT("Identity equal high tolerance"), Identical, Expected, SmallTolerance)
1197 Вызывает TestNearlyEqual(TEXT("Nearby positive equal"), KindaClosePositive, Expected)
1198 Вызывает TestNearlyEqual(TEXT("Nearby positive equal low tolerance"), KindaClosePositive, Expected, LargeTolerance)
1199 Вызывает TestNearlyEqual(TEXT("Nearby positive equal high tolerance"), ExtremelyClosePositive, Expected, SmallTolerance)
1200 Вызывает TestNearlyEqual(TEXT("Nearby negative equal"), KindaCloseNegative, Expected)
1201 Вызывает TestNearlyEqual(TEXT("Nearby negative equal low tolerance"), KindaCloseNegative, Expected, LargeTolerance)
1202 Вызывает TestNearlyEqual(TEXT("Nearby negative equal high tolerance"), ExtremelyCloseNegative, Expected, SmallTolerance)
1204 Вызывает TestEqual(TEXT("Identity equal (forwards to TestNearlyEqual)"), Identical, Expected)
1205 Вызывает TestEqual(TEXT("Identity equal low tolerance (forwards to TestNearlyEqual)"), Identical, Expected, LargeTolerance)
1206 Вызывает TestEqual(TEXT("Identity equal high tolerance (forwards to TestNearlyEqual)"), Identical, Expected, SmallTolerance)
1207 Вызывает TestEqual(TEXT("Nearby positive equal (forwards to TestNearlyEqual)"), KindaClosePositive, Expected)
1208 Вызывает TestEqual(TEXT("Nearby positive equal low tolerance (forwards to TestNearlyEqual)"), KindaClosePositive, Expected, LargeTolerance)
1209 Вызывает TestEqual(TEXT("Nearby positive equal high tolerance (forwards to TestNearlyEqual)"), ExtremelyClosePositive, Expected, SmallTolerance)
1210 Вызывает TestEqual(TEXT("Nearby negative equal (forwards to TestNearlyEqual)"), KindaCloseNegative, Expected)
1211 Вызывает TestEqual(TEXT("Nearby negative equal low tolerance (forwards to TestNearlyEqual)"), KindaCloseNegative, Expected, LargeTolerance)
1212 Вызывает TestEqual(TEXT("Nearby negative equal high tolerance (forwards to TestNearlyEqual)"), ExtremelyCloseNegative, Expected, SmallTolerance)
1214 Вызывает TestNotEqual(TEXT("Zero unequal"), Zero, Expected)
1215 Вызывает TestNotEqual(TEXT("Positive unequal"), LargePositive, Expected)
1216 Вызывает TestNotEqual(TEXT("Nearby positive unequal due to high tolerance"), KindaClosePositive, Expected, SmallTolerance)
1217 Вызывает TestNotEqual(TEXT("Negative unequal"), LargeNegative, Expected)
1218 Вызывает TestNotEqual(TEXT("Nearby negative unequal due to high tolerance"), KindaClosePositive, Expected, SmallTolerance)
1219 Вызывает TestNotEqual(TEXT("Max unequal"), DBL_MAX, Expected)
1220 Вызывает TestNotEqual(TEXT("Min unequal"), DBL_MIN, Expected)
1222 Вызывает TestLessEqual(TEXT("Identity LE"), Identical, Expected)
1223 Вызывает TestLessEqual(TEXT("Identity LE low tolerance"), Identical, Expected, LargeTolerance)
1224 Вызывает TestLessEqual(TEXT("Identity LE high tolerance"), Identical, Expected, SmallTolerance)
1225 Вызывает TestLessEqual(TEXT("Less LE"), LargeNegative, Expected)
1226 Вызывает TestLessThan(TEXT("Min LE"), DBL_MIN, Expected)
1227 Вызывает TestLessThan(TEXT("Less than"), LargeNegative, Expected)
1228 Вызывает TestLessThan(TEXT("Min less than"), DBL_MIN, Expected)
1230 Вызывает TestGreaterEqual(TEXT("Identity GE"), Identical, Expected)
1231 Вызывает TestGreaterEqual(TEXT("Identity GE low tolerance"), Identical, Expected, LargeTolerance)
1232 Вызывает TestGreaterEqual(TEXT("Identity GE high tolerance"), Identical, Expected, SmallTolerance)
1233 Вызывает TestGreaterEqual(TEXT("Less GE"), LargePositive, Expected)
1234 Вызывает TestGreaterEqual(TEXT("Max GE"), DBL_MAX, Expected)
1235 Вызывает TestGreaterThan(TEXT("Greater than"), LargePositive, Expected)
1236 Вызывает TestGreaterThan(TEXT("Max greater than"), DBL_MAX, Expected)
1238 Возвращает true
```

<a id="sym-1356606"></a>

## FAutomationTestInequalityString::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 1242 · function

```
bool FAutomationTestInequalityString::RunTest(const FString & Parameters)
```

AST · строки 1242–1294

```
1244 Объявляет — FString ExpectedString("Forty-two");
1245 Объявляет — const TCHAR* ExpectedCharPtr = TEXT("Forty-two");
1246 Объявляет — const UTF8CHAR* ExpectedCharPtrUtf8 = UTF8TEXT("Forty-two");
1247 Объявляет — FString IdenticalString("Forty-two");
1248 Объявляет — const TCHAR* IdenticalCharPtr = TEXT("Forty-two");
1249 Объявляет — FString LowercaseString("forty-two");
1250 Объявляет — const TCHAR* LowercaseCharPtr = TEXT("forty-two");
1251 Объявляет — FString UppercaseString("FORTY-TWO");
1252 Объявляет — const TCHAR* UppercaseCharPtr = TEXT("FORTY-TWO");
1253 Объявляет — FString EmptyString;
1254 Объявляет — const TCHAR* EmptyCharPtr = TEXT("");
1255 Объявляет — FString DifferentString("42");
1256 Объявляет — const TCHAR* DifferentCharPtr = TEXT("42");
1257 Объявляет — const TCHAR* NullCharPtr = nullptr;
1258 Объявляет — const UTF8CHAR* NullCharPtrUtf8 = nullptr;
1260 Вызывает TestEqual(TEXT("String identity equal"), IdenticalString, ExpectedString)
1261 Вызывает TestEqual(TEXT("char* identity equal"), IdenticalCharPtr, ExpectedCharPtr)
1262 Вызывает TestEqual(TEXT("String equals char*"), ExpectedString, ExpectedCharPtr)
1263 Вызывает TestEqual(TEXT("char* equals string"), ExpectedCharPtr, ExpectedString)
1264 Вызывает TestEqual(TEXT("String equals char* empty"), EmptyString, EmptyCharPtr)
1265 Вызывает TestEqual(TEXT("char* equals string empty"), EmptyCharPtr, EmptyString)
1267 Вызывает TestNotEqual(TEXT("String unequal"), DifferentString, ExpectedString)
1268 Вызывает TestNotEqual(TEXT("char* unequal"), DifferentCharPtr, ExpectedCharPtr)
1269 Вызывает TestNotEqual(TEXT("String unequal empty"), EmptyString, ExpectedString)
1270 Вызывает TestNotEqual(TEXT("char* unequal empty"), EmptyCharPtr, ExpectedCharPtr)
1271 Вызывает TestNotEqual(TEXT("char* unequal null"), NullCharPtr, ExpectedCharPtr)
1273 Вызывает TestEqual(TEXT("String insensitive equal identity"), IdenticalString, ExpectedString)
1274 Вызывает TestEqual(TEXT("char* insensitive equal identity"), IdenticalCharPtr, ExpectedCharPtr)
1275 Вызывает TestEqual(TEXT("String insensitive equal lower"), LowercaseString, ExpectedString)
1276 Вызывает TestEqual(TEXT("char* insensitive equal lower"), LowercaseCharPtr, ExpectedCharPtr)
1277 Вызывает TestEqual(TEXT("String insensitive equal upper"), UppercaseString, ExpectedString)
1278 Вызывает TestEqual(TEXT("char* insensitive equal upper"), UppercaseCharPtr, ExpectedCharPtr)
1279 Вызывает TestNotEqual(TEXT("String insensitive unequal"), DifferentString, ExpectedString)
1280 Вызывает TestNotEqual(TEXT("char* insensitive unequal"), DifferentCharPtr, ExpectedCharPtr)
1281 Вызывает TestNotEqual(TEXT("char* insensitive unequal null"), NullCharPtr, ExpectedCharPtr)
1283 Вызывает TestEqualSensitive(TEXT("String sensitive equal identity"), IdenticalString, ExpectedString)
1284 Вызывает TestEqualSensitive(TEXT("char* sensitive equal identity"), IdenticalCharPtr, ExpectedCharPtr)
1285 Вызывает TestNotEqualSensitive(TEXT("String sensitive unequal lower"), LowercaseString, ExpectedString)
1286 Вызывает TestNotEqualSensitive(TEXT("char* sensitive unequal lower"), LowercaseCharPtr, ExpectedCharPtr)
1287 Вызывает TestNotEqualSensitive(TEXT("String sensitive unequal upper"), UppercaseString, ExpectedString)
1288 Вызывает TestNotEqualSensitive(TEXT("char* sensitive unequal upper"), UppercaseCharPtr, ExpectedCharPtr)
1289 Вызывает TestNotEqualSensitive(TEXT("String sensitive unequal"), DifferentString, ExpectedString)
1290 Вызывает TestNotEqualSensitive(TEXT("char* sensitive unequal"), DifferentCharPtr, ExpectedCharPtr)
1291 Вызывает TestNotEqualSensitive(TEXT("char* sensitive unequal null"), NullCharPtr, ExpectedCharPtr)
1293 Возвращает true
```

<a id="sym-1356607"></a>

## FAutomationTestInequalityStringNulls::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 1297 · function

```
bool FAutomationTestInequalityStringNulls::RunTest(const FString & Parameters)
```

AST · строки 1297–1356

```
1299 Объявляет — const TCHAR* ExpectedCharPtr = TEXT("Forty-two");
1300 Объявляет — const UTF8CHAR* ExpectedCharPtrUtf8 = UTF8TEXT("Forty-two");
1301 Объявляет — const TCHAR* NullCharPtr = nullptr;
1302 Объявляет — const UTF8CHAR* NullCharPtrUtf8 = nullptr;
1305 Вызывает TestEqual(TEXT("char* equal null null"), NullCharPtr, NullCharPtr)
1306 Вызывает TestEqual(TEXT("char* equal null string"), NullCharPtr, ExpectedCharPtr)
1307 Вызывает TestEqual(TEXT("char* equal string null"), ExpectedCharPtr, NullCharPtr)
1309 Вызывает TestNotEqual(TEXT("char* unequal null null"), NullCharPtr, NullCharPtr)
1310 Вызывает TestNotEqual(TEXT("char* unequal null string"), NullCharPtr, ExpectedCharPtr)
1311 Вызывает TestNotEqual(TEXT("char* unequal string null"), ExpectedCharPtr, NullCharPtr)
1313 Вызывает TestEqualSensitive(TEXT("char* equal(sensitive) null null"), NullCharPtr, NullCharPtr)
1314 Вызывает TestEqualSensitive(TEXT("char* equal(sensitive) null string"), NullCharPtr, ExpectedCharPtr)
1315 Вызывает TestEqualSensitive(TEXT("char* equal(sensitive) string null"), ExpectedCharPtr, NullCharPtr)
1317 Вызывает TestNotEqualSensitive(TEXT("char* unequal(sensitive) null null"), NullCharPtr, NullCharPtr)
1318 Вызывает TestNotEqualSensitive(TEXT("char* unequal(sensitive) null string"), NullCharPtr, ExpectedCharPtr)
1319 Вызывает TestNotEqualSensitive(TEXT("char* unequal(sensitive) string null"), ExpectedCharPtr, NullCharPtr)
1322 Вызывает TestEqual(TEXT("stringview equal null null"), MakeStringView(NullCharPtr), MakeStringView(NullCharPtr))
1323 Вызывает TestEqual(TEXT("stringview equal null string"), MakeStringView(NullCharPtr), MakeStringView(ExpectedCharPtr))
1324 Вызывает TestEqual(TEXT("stringview equal string null"), MakeStringView(ExpectedCharPtr), MakeStringView(NullCharPtr))
1326 Вызывает TestNotEqual(TEXT("stringview unequal null null"), MakeStringView(NullCharPtr), MakeStringView(NullCharPtr))
1327 Вызывает TestNotEqual(TEXT("stringview unequal null string"), MakeStringView(NullCharPtr), MakeStringView(ExpectedCharPtr))
1328 Вызывает TestNotEqual(TEXT("stringview unequal string null"), MakeStringView(ExpectedCharPtr), MakeStringView(NullCharPtr))
1330 Вызывает TestEqualSensitive(TEXT("stringview equal(sensitive) null null"), MakeStringView(NullCharPtr), MakeStringView(NullCharPtr))
1331 Вызывает TestEqualSensitive(TEXT("stringview equal(sensitive) null string"), MakeStringView(NullCharPtr), MakeStringView(ExpectedCharPtr))
1332 Вызывает TestEqualSensitive(TEXT("stringview equal(sensitive) string null"), MakeStringView(ExpectedCharPtr), MakeStringView(NullCharPtr))
1334 Вызывает TestNotEqualSensitive(TEXT("stringview unequal(sensitive) null null"), MakeStringView(NullCharPtr), MakeStringView(NullCharPtr))
1335 Вызывает TestNotEqualSensitive(TEXT("stringview unequal(sensitive) null string"), MakeStringView(NullCharPtr), MakeStringView(ExpectedCharPtr))
1336 Вызывает TestNotEqualSensitive(TEXT("stringview unequal(sensitive) string null"), MakeStringView(ExpectedCharPtr), MakeStringView(NullCharPtr))
1339 Вызывает TestEqual(TEXT("stringview8 equal null null"), MakeStringView(NullCharPtrUtf8), MakeStringView(NullCharPtrUtf8))
1340 Вызывает TestEqual(TEXT("stringview8 equal null string"), MakeStringView(NullCharPtrUtf8), MakeStringView(ExpectedCharPtrUtf8))
1341 Вызывает TestEqual(TEXT("stringview8 equal string null"), MakeStringView(ExpectedCharPtrUtf8), MakeStringView(NullCharPtrUtf8))
1343 Вызывает TestNotEqual(TEXT("stringview8 unequal null null"), MakeStringView(NullCharPtrUtf8), MakeStringView(NullCharPtrUtf8))
1344 Вызывает TestNotEqual(TEXT("stringview8 unequal null string"), MakeStringView(NullCharPtrUtf8), MakeStringView(ExpectedCharPtrUtf8))
1345 Вызывает TestNotEqual(TEXT("stringview8 unequal string null"), MakeStringView(ExpectedCharPtrUtf8), MakeStringView(NullCharPtrUtf8))
1347 Вызывает TestEqualSensitive(TEXT("stringview8 equal(sensitive) null null"), MakeStringView(NullCharPtrUtf8), MakeStringView(NullCharPtrUtf8))
1348 Вызывает TestEqualSensitive(TEXT("stringview8 equal(sensitive) null string"), MakeStringView(NullCharPtrUtf8), MakeStringView(ExpectedCharPtrUtf8))
1349 Вызывает TestEqualSensitive(TEXT("stringview8 equal(sensitive) string null"), MakeStringView(ExpectedCharPtrUtf8), MakeStringView(NullCharPtrUtf8))
1351 Вызывает TestNotEqualSensitive(TEXT("stringview8 unequal(sensitive) null null"), MakeStringView(NullCharPtrUtf8), MakeStringView(NullCharPtrUtf8))
1352 Вызывает TestNotEqualSensitive(TEXT("stringview8 unequal(sensitive) null string"), MakeStringView(NullCharPtrUtf8), MakeStringView(ExpectedCharPtrUtf8))
1353 Вызывает TestNotEqualSensitive(TEXT("stringview8 unequal(sensitive) string null"), MakeStringView(ExpectedCharPtrUtf8), MakeStringView(NullCharPtrUtf8))
1355 Возвращает true
```

<a id="sym-1356608"></a>

## FAutomationUTestMacrosExpr::FAutomationUTestMacrosExpr

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 1361 · function

```
FAutomationUTestMacrosExpr::FAutomationUTestMacrosExpr(const FString & InName,const bool bInComplexTask)
```

AST · строки 1361–1364

```
1362 Инициализирует — : FAutomationTestBase(InName, bInComplexTask)
1363 Пустое тело функции.
```

<a id="sym-1356609"></a>

## FAutomationUTestMacrosExpr::ExpectedFloatValue

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 1385 · prototype

```
const float FAutomationUTestMacrosExpr::ExpectedFloatValue(ActualFloatValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1356610"></a>

## FAutomationEqualEXPR::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 1398 · function

```
bool FAutomationEqualEXPR::RunTest(const FString & Parameters)
```

AST · строки 1398–1419

```
1401 Вызывает UTEST_EQUAL_EXPR(ActualFloatValue, ExpectedFloatValue)
1402 Вызывает UTEST_EQUAL(CustomDescriptionString, ActualFloatValue, ExpectedFloatValue)
1403 Вызывает UTEST_NEARLY_EQUAL_EXPR(ActualFloatValue, ExpectedFloatValueOutOfTolerance, PositiveToleranceFloat)
1404 Вызывает UTEST_NEARLY_EQUAL(CustomDescriptionString, ActualFloatValue, ExpectedFloatValueOutOfTolerance, PositiveToleranceFloat)
1405 Вызывает UTEST_EQUAL_TOLERANCE_EXPR(ActualFloatValue, ExpectedFloatValueOutOfTolerance, PositiveToleranceFloat)
1406 Вызывает UTEST_EQUAL_TOLERANCE(CustomDescriptionString, ActualFloatValue, ExpectedFloatValueOutOfTolerance, PositiveToleranceFloat)
1407 Вызывает UTEST_NOT_EQUAL_EXPR(ActualFloatValue, WrongFloatValue)
1408 Вызывает UTEST_NOT_EQUAL(CustomDescriptionString, ActualFloatValue, WrongFloatValue)
1409 Вызывает UTEST_EQUAL_INSENSITIVE_EXPR(*ActualFStringValue, *ExpectedFStringValueLowerCase)
1410 Вызывает UTEST_EQUAL_INSENSITIVE(*CustomDescriptionString, *ActualFStringValue, *ExpectedFStringValueLowerCase)
1411 Вызывает UTEST_NOT_EQUAL_INSENSITIVE_EXPR(*ActualFStringValue, *UnexpectedFStringValueLowerCase)
1412 Вызывает UTEST_NOT_EQUAL_INSENSITIVE(*CustomDescriptionString, *ActualFStringValue, *UnexpectedFStringValueLowerCase)
1413 Вызывает UTEST_EQUAL_SENSITIVE_EXPR(*ActualFStringValue, *ActualFStringValueCopy)
1414 Вызывает UTEST_EQUAL_SENSITIVE(*CustomDescriptionString, *ActualFStringValue, *ActualFStringValueCopy)
1415 Вызывает UTEST_NOT_EQUAL_SENSITIVE_EXPR(*ActualFStringValue, *ExpectedFStringValueLowerCase)
1416 Вызывает UTEST_NOT_EQUAL_SENSITIVE(*CustomDescriptionString, *ActualFStringValue, *ExpectedFStringValueLowerCase)
1418 Возвращает true
```

<a id="sym-1356611"></a>

## FAutomationSameNotSameEXPR::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 1422 · function

```
bool FAutomationSameNotSameEXPR::RunTest(const FString & Parameters)
```

AST · строки 1422–1431

```
1425 Вызывает UTEST_SAME_EXPR(ActualFStringValue, ActualFStringValue)
1426 Вызывает UTEST_SAME(CustomDescriptionString, ActualFStringValue, ActualFStringValue)
1427 Вызывает UTEST_NOT_SAME_EXPR(ActualFStringValue, ExpectedFStringValueLowerCase)
1428 Вызывает UTEST_NOT_SAME(CustomDescriptionString, ActualFStringValue, ExpectedFStringValueLowerCase)
1430 Возвращает true
```

<a id="sym-1356612"></a>

## FAutomationSameNotSamePtrEXPR::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 1434 · function

```
bool FAutomationSameNotSamePtrEXPR::RunTest(const FString & Parameters)
```

AST · строки 1434–1443

```
1437 Вызывает UTEST_SAME_PTR_EXPR(&ActualFStringValue, &ActualFStringValue)
1438 Вызывает UTEST_SAME_PTR(CustomDescriptionString, &ActualFStringValue, &ActualFStringValue)
1439 Вызывает UTEST_NOT_SAME_PTR_EXPR(&ActualFStringValue, &ExpectedFStringValueLowerCase)
1440 Вызывает UTEST_NOT_SAME_PTR(CustomDescriptionString, &ActualFStringValue, &ExpectedFStringValueLowerCase)
1442 Возвращает true
```

<a id="sym-1356613"></a>

## FAutomationTrueFalseEXPR::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 1446 · function

```
bool FAutomationTrueFalseEXPR::RunTest(const FString & Parameters)
```

AST · строки 1446–1454

```
1448 Вызывает UTEST_TRUE_EXPR(ActualFloatValue == ExpectedFloatValue)
1449 Вызывает UTEST_TRUE(CustomDescriptionString, ActualFloatValue == ExpectedFloatValue)
1450 Вызывает UTEST_FALSE_EXPR(ActualFloatValue > ExpectedFloatValue)
1451 Вызывает UTEST_FALSE(CustomDescriptionString, ActualFloatValue > ExpectedFloatValue)
1453 Возвращает true
```

<a id="sym-1356614"></a>

## FAutomationValidInvalidEXPR::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 1457 · function

```
bool FAutomationValidInvalidEXPR::RunTest(const FString & Parameters)
```

AST · строки 1457–1490

```
1459 Операция — struct FHasIsValid { explicit FHasIsValid(bool bInIsValid) : bIsValid(bInIsValid) { } bool IsValid() const { return bIsValid; } private: bool bIsValid; }
1472 Объявляет — TSharedPtr<FVector> ValidSharedPtr = MakeShared<FVector>();
1473 Объявляет — TSharedPtr<UObject> InvalidSharedPtr = nullptr;
1475 Объявляет — FHasIsValid ValidObject(true);
1476 Объявляет — FHasIsValid InvalidObject(false);
1479 Вызывает UTEST_VALID_EXPR(ValidSharedPtr)
1480 Вызывает UTEST_VALID(CustomDescriptionString, ValidSharedPtr)
1481 Вызывает UTEST_INVALID_EXPR(InvalidSharedPtr)
1482 Вызывает UTEST_INVALID(CustomDescriptionString, InvalidSharedPtr)
1484 Вызывает UTEST_VALID_EXPR(ValidObject)
1485 Вызывает UTEST_VALID(CustomDescriptionString, ValidObject)
1486 Вызывает UTEST_INVALID_EXPR(InvalidObject)
1487 Вызывает UTEST_INVALID(CustomDescriptionString, InvalidObject)
1489 Возвращает true
```

<a id="sym-1356615"></a>

## FAutomationValidInvalidEXPR::RunTest::FHasIsValid::FHasIsValid

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 1461 · function

```
FAutomationValidInvalidEXPR::RunTest::FHasIsValid::FHasIsValid(bool bInIsValid)
```

AST · строки 1461–1463

```
1462 Инициализирует — : bIsValid(bInIsValid)
1463 Пустое тело функции.
```

<a id="sym-1356616"></a>

## FAutomationValidInvalidEXPR::RunTest::FHasIsValid::IsValid

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 1465 · function

```
bool FAutomationValidInvalidEXPR::RunTest::FHasIsValid::IsValid() const
```

AST · строки 1465–1465

```
1465 Возвращает bIsValid
```

<a id="sym-1356617"></a>

## FAutomationNullNotNullPtrEXPR::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 1493 · function

```
bool FAutomationNullNotNullPtrEXPR::RunTest(const FString & Parameters)
```

AST · строки 1493–1505

```
1495 Объявляет — UWorld* World = UWorld::CreateWorld(EWorldType::Game, false);
1497 Вызывает UTEST_NULL_EXPR(nullptr)
1498 Вызывает UTEST_NULL(CustomDescriptionString, nullptr)
1499 Вызывает UTEST_NOT_NULL_EXPR(World)
1500 Вызывает UTEST_NOT_NULL(CustomDescriptionString, World)
1502 Вызывает World->DestroyWorld(false)
1504 Возвращает true
```

<a id="sym-1356618"></a>

## FAutomationLessGreaterEXPR::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 1508 · function

```
bool FAutomationLessGreaterEXPR::RunTest(const FString & Parameters)
```

AST · строки 1508–1539

```
1511 Вызывает UTEST_LESS_EXPR(ActualFloatValue, ExpectedFloatValueLess)
1512 Вызывает UTEST_LESS(CustomDescriptionString, ActualFloatValue, ExpectedFloatValueLess)
1513 Вызывает UTEST_LESS_TOLERANCE_EXPR(ActualFloatValue, ExpectedFloatValueLess, PositiveToleranceFloat)
1514 Вызывает UTEST_LESS_TOLERANCE(CustomDescriptionString, ActualFloatValue, ExpectedFloatValueLess, PositiveToleranceFloat)
1515 Вызывает UTEST_LESS_EQUAL_EXPR(ActualFloatValue, ExpectedFloatValueLess)
1516 Вызывает UTEST_LESS_EQUAL(CustomDescriptionString, ActualFloatValue, ExpectedFloatValueLess)
1517 Вызывает UTEST_LESS_EQUAL_TOLERANCE_EXPR(ActualFloatValue, ExpectedFloatValueLess, PositiveToleranceFloat)
1518 Вызывает UTEST_LESS_EQUAL_TOLERANCE(CustomDescriptionString, ActualFloatValue, ExpectedFloatValueLess, PositiveToleranceFloat)
1519 Вызывает UTEST_GREATER_EXPR(ActualFloatValue, ExpectedFloatValueGreater)
1520 Вызывает UTEST_GREATER(CustomDescriptionString, ActualFloatValue, ExpectedFloatValueGreater)
1521 Вызывает UTEST_GREATER_TOLERANCE_EXPR(ActualFloatValue, ExpectedFloatValueGreater, PositiveToleranceFloat)
1522 Вызывает UTEST_GREATER_TOLERANCE(CustomDescriptionString, ActualFloatValue, ExpectedFloatValueGreater, PositiveToleranceFloat)
1523 Вызывает UTEST_GREATER_EQUAL_EXPR(ActualFloatValue, ExpectedFloatValueGreater)
1524 Вызывает UTEST_GREATER_EQUAL(CustomDescriptionString, ActualFloatValue, ExpectedFloatValueGreater)
1525 Вызывает UTEST_GREATER_EQUAL_TOLERANCE_EXPR(ActualFloatValue, ExpectedFloatValueGreater, PositiveToleranceFloat)
1526 Вызывает UTEST_GREATER_EQUAL_TOLERANCE(CustomDescriptionString, ActualFloatValue, ExpectedFloatValueGreater, PositiveToleranceFloat)
1529 Вызывает UTEST_LESS_EQUAL_EXPR(ActualFloatValue, ExpectedFloatValue)
1530 Вызывает UTEST_LESS_EQUAL(CustomDescriptionString, ActualFloatValue, ExpectedFloatValue)
1531 Вызывает UTEST_LESS_EQUAL_TOLERANCE_EXPR(ActualFloatValue, ExpectedFloatValue, PositiveToleranceFloat)
1532 Вызывает UTEST_LESS_EQUAL_TOLERANCE(CustomDescriptionString, ActualFloatValue, ExpectedFloatValue, PositiveToleranceFloat)
1533 Вызывает UTEST_GREATER_EQUAL_EXPR(ActualFloatValue, ExpectedFloatValue)
1534 Вызывает UTEST_GREATER_EQUAL(CustomDescriptionString, ActualFloatValue, ExpectedFloatValue)
1535 Вызывает UTEST_GREATER_EQUAL_TOLERANCE_EXPR(ActualFloatValue, ExpectedFloatValue, PositiveToleranceFloat)
1536 Вызывает UTEST_GREATER_EQUAL_TOLERANCE(CustomDescriptionString, ActualFloatValue, ExpectedFloatValue, PositiveToleranceFloat)
1538 Возвращает true
```

<a id="sym-1356619"></a>

## AttachmentTest_CommonTests

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 1557 · function

```
void AttachmentTest_CommonTests(AActor * ParentActor,AActor * ChildActor,FAutomationTestBase * Test)
```

AST с фрагментами · строки 1557–2097

```
1559 Ветка препроцессора — #if TEST_DEPRECATED_ATTACHMENTS
1560   Объявляет — static const FTransform LegacyExpectedChildTransforms[4][2] = { { FTransform( FQuat(-0.49031073f, -0.11344112f, 0.64335662f, 0.57690436f), FVector(10.26776695f, -7.73223305f, 7.53553343f), FVector(1.56250000f, 1.56250000f, 1.56250000f) ), FTransform( FQuat(-0.49031067f, -0.11344092f, 0.64335656f, 0.57690459f), FVector(10.26776695f, -7.73223305f, 7.53553343f), FVector(1.56250000f, 1.56250000f, 1.56250000f) ), }, { FTransform( FQuat(-0.49031067f, -0.11344092f, 0.64335662f, 0.57690459f), FVector(10.26776695f, -7.73223305f, 7.53553343f), FVector(1.56250000f, 1.56250000f, 1.56250000f) ), FTransform( FQuat(-0.49031061f, -0.11344086f, 0.64335656f, 0.57690465f), FVector(10.26776695f, -7.73223305f, 7.53553343f), FVector(1.56250000f, 1.56250000f, 1.56250000f) ), }, { FTransform( FQuat(-0.35355338f, -0.14644660f, 0.35355338f, 0.85355335f), FVector(1.00000000f, -2.00000000f, 4.00000000f), FVector(1.56250000f, 1.56250000f, 1.56250000f) ), FTransform( FQuat(-0.35355335f, -0.14644656f, 0.35355335f, 0.85355347f), FVector(1.00000000f, -2.00000000f, 4.00000000f), FVector(1.56250000f, 1.56250000f, 1.56250000f) ), }, { FTransform( FQuat(-0.35355338f, -0.14644660f, 0.35355338f, 0.85355335f), FVector(1.00000000f, -2.00000000f, 4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), FTransform( FQuat(-0.35355335f, -0.14644656f, 0.35355335f, 0.85355347f), FVector(1.00000000f, -2.00000000f, 4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, };
1612   Цикл — for (uint8 LocationInteger = (uint8)EAttachLocation::KeepRelativeOffset; LocationInteger <= (uint8)EAttachLocation::SnapToTargetIncludingScale; ++LocationInteger)
1614     Ветка препроцессора — #if DUMP_EXPECTED_TRANSFORMS
1615       Вызывает UE_LOGF(LogTemp, Log, "{")
1617     Объявляет — EAttachLocation::Type Location = (EAttachLocation::Type)LocationInteger;
1619     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ChildActor->AttachRootComponentToActor(ParentActor, NAME_None, Location, true);
1621     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // check parent actor is unaffected by attachment Test->TestEqual<FVector>(TEXT("Parent location was affected by attachment"), ParentActor->GetActorLocation(), AttachTestConstants::ParentLocation);
1625     Вызывает Test->TestEqual<FQuat>(TEXT("Parent rotation was affected by attachment"), ParentActor->GetActorQuat(), AttachTestConstants::ParentRotation)
1626     Вызывает Test->TestEqual<FVector>(TEXT("Parent scale was affected by attachment"), ParentActor->GetActorScale3D(), AttachTestConstants::ParentScale)
1629     Ветка препроцессора — #if DUMP_EXPECTED_TRANSFORMS
1630       Вызывает UE_LOGF(LogTemp, Log, "\tFTransform(")
1631       Вызывает UE_LOGF(LogTemp, Log, "\t\tFQuat(%.8ff, %.8ff, %.8ff, %.8ff),", ChildActor->GetActorQuat().X, ChildActor->GetActorQuat().Y, ChildActor->GetActorQuat().Z, ChildActor->GetActorQuat().W)
1632       Вызывает UE_LOGF(LogTemp, Log, "\t\tFVector(%.8ff, %.8ff, %.8ff),", ChildActor->GetActorLocation().X, ChildActor->GetActorLocation().Y, ChildActor->GetActorLocation().Z)
1633       Вызывает UE_LOGF(LogTemp, Log, "\t\tFVector(%.8ff, %.8ff, %.8ff)", ChildActor->GetActorScale3D().X, ChildActor->GetActorScale3D().Y, ChildActor->GetActorScale3D().Z)
1634       Вызывает UE_LOGF(LogTemp, Log, "\t),")
1637     Вызывает Test->TestTrue(FString::Printf(TEXT("Child world location was incorrect after attachment (was %s, should be %s)"), *ChildActor->GetActorLocation().ToString(), *LegacyExpectedChildTransforms[LocationInteger][0].GetLocation().ToString()), ChildActor->GetActorLocation().Equals(LegacyExpectedChildTransforms[LocationInteger][0].GetLocation(), KINDA_SMALL_NUMBER))
1638     Вызывает Test->TestTrue(FString::Printf(TEXT("Child world rotation was incorrect after attachment (was %s, should be %s)"), *ChildActor->GetActorQuat().ToString(), *LegacyExpectedChildTransforms[LocationInteger][0].GetRotation().ToString()), ChildActor->GetActorQuat().Equals(LegacyExpectedChildTransforms[LocationInteger][0].GetRotation(), KINDA_SMALL_NUMBER))
1639     Вызывает Test->TestTrue(FString::Printf(TEXT("Child world scale was incorrect after attachment (was %s, should be %s)"), *ChildActor->GetActorScale3D().ToString(), *LegacyExpectedChildTransforms[LocationInteger][0].GetScale3D().ToString()), ChildActor->GetActorScale3D().Equals(LegacyExpectedChildTransforms[LocationInteger][0].GetScale3D(), KINDA_SMALL_NUMBER))
1641     Вызывает ChildActor->DetachFromActor(FDetachmentTransformRules::KeepWorldTransform)
1644     Вызывает Test->TestEqual<FVector>(TEXT("Parent location was affected by detachment"), ParentActor->GetActorLocation(), AttachTestConstants::ParentLocation)
1645     Вызывает Test->TestEqual<FQuat>(TEXT("Parent rotation was affected by detachment"), ParentActor->GetActorQuat(), AttachTestConstants::ParentRotation)
1646     Вызывает Test->TestEqual<FVector>(TEXT("Parent scale was affected by detachment"), ParentActor->GetActorScale3D(), AttachTestConstants::ParentScale)
1649     Ветка препроцессора — #if DUMP_EXPECTED_TRANSFORMS
1650       Вызывает UE_LOGF(LogTemp, Log, "\tFTransform(")
1651       Вызывает UE_LOGF(LogTemp, Log, "\t\tFQuat(%.8ff, %.8ff, %.8ff, %.8ff),", ChildActor->GetActorQuat().X, ChildActor->GetActorQuat().Y, ChildActor->GetActorQuat().Z, ChildActor->GetActorQuat().W)
1652       Вызывает UE_LOGF(LogTemp, Log, "\t\tFVector(%.8ff, %.8ff, %.8ff),", ChildActor->GetActorLocation().X, ChildActor->GetActorLocation().Y, ChildActor->GetActorLocation().Z)
1653       Вызывает UE_LOGF(LogTemp, Log, "\t\tFVector(%.8ff, %.8ff, %.8ff)", ChildActor->GetActorScale3D().X, ChildActor->GetActorScale3D().Y, ChildActor->GetActorScale3D().Z)
1654       Вызывает UE_LOGF(LogTemp, Log, "\t),")
1657     Вызывает Test->TestTrue(FString::Printf(TEXT("Child relative location was incorrect after detachment (was %s, should be %s)"), *ChildActor->GetActorLocation().ToString(), *LegacyExpectedChildTransforms[LocationInteger][1].GetLocation().ToString()), ChildActor->GetActorLocation().Equals(LegacyExpectedChildTransforms[LocationInteger][1].GetLocation(), KINDA_SMALL_NUMBER))
1658     Вызывает Test->TestTrue(FString::Printf(TEXT("Child relative rotation was incorrect after detachment (was %s, should be %s)"), *ChildActor->GetActorQuat().ToString(), *LegacyExpectedChildTransforms[LocationInteger][1].GetRotation().ToString()), ChildActor->GetActorQuat().Equals(LegacyExpectedChildTransforms[LocationInteger][1].GetRotation(), KINDA_SMALL_NUMBER))
1659     Вызывает Test->TestTrue(FString::Printf(TEXT("Child relative scale was incorrect after detachment (was %s, should be %s)"), *ChildActor->GetActorScale3D().ToString(), *LegacyExpectedChildTransforms[LocationInteger][1].GetScale3D().ToString()), ChildActor->GetActorScale3D().Equals(LegacyExpectedChildTransforms[LocationInteger][1].GetScale3D(), KINDA_SMALL_NUMBER))
1660     Ветка препроцессора — #if DUMP_EXPECTED_TRANSFORMS
1661       Вызывает UE_LOGF(LogTemp, Log, "},")
1666 Ветка препроцессора — #if TEST_NEW_ATTACHMENTS
1668   Объявляет — static const FTransform ExpectedChildTransforms[3][3][3][2] = { { { { FTransform( FQuat(-0.49031073f, -0.11344108f, 0.64335668f, 0.57690459f), FVector(10.26776695f, -7.73223495f, 7.53553295f), FVector(1.56250000f, 1.56250000f, 1.56250000f) ), FTransform( FQuat(-0.16042995f, -0.06645225f, 0.37686956f, 0.90984380f), FVector(2.00000000f, -8.00000000f, -4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, { FTransform( FQuat(-0.49031073f, -0.11344108f, 0.64335668f, 0.57690459f), FVector(10.26776695f, -7.73223495f, 7.53553295f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), FTransform( FQuat(-0.16042995f, -0.06645225f, 0.37686956f, 0.90984380f), FVector(2.00000000f, -8.00000000f, -4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, { FTransform( FQuat(-0.49031073f, -0.11344108f, 0.64335668f, 0.57690459f), FVector(10.26776695f, -7.73223495f, 7.53553295f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), FTransform( FQuat(-0.16042995f, -0.06645225f, 0.37686956f, 0.90984380f), FVector(2.00000000f, -8.00000000f, -4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, }, { { FTransform( FQuat(-0.16042994f, -0.06645226f, 0.37686956f, 0.90984380f), FVector(10.26776695f, -7.73223495f, 7.53553295f), FVector(1.56250000f, 1.56250000f, 1.56250000f) ), FTransform( FQuat(-0.16042991f, -0.06645230f, 0.37686959f, 0.90984380f), FVector(2.00000000f, -8.00000000f, -4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, { FTransform( FQuat(-0.16042991f, -0.06645229f, 0.37686959f, 0.90984380f), FVector(10.26776695f, -7.73223495f, 7.53553295f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), FTransform( FQuat(-0.16042989f, -0.06645229f, 0.37686959f, 0.90984380f), FVector(2.00000000f, -8.00000000f, -4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, { FTransform( FQuat(-0.16042989f, -0.06645229f, 0.37686956f, 0.90984380f), FVector(10.26776695f, -7.73223495f, 7.53553295f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), FTransform( FQuat(-0.16042989f, -0.06645229f, 0.37686959f, 0.90984380f), FVector(2.00000000f, -8.00000000f, -4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, }, { { FTransform( FQuat(-0.35355335f, -0.14644656f, 0.35355335f, 0.85355347f), FVector(10.26776695f, -7.73223495f, 7.53553295f), FVector(1.56250000f, 1.56250000f, 1.56250000f) ), FTransform( FQuat(-0.35355335f, -0.14644659f, 0.35355335f, 0.85355347f), FVector(2.00000000f, -8.00000000f, -4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, { FTransform( FQuat(-0.35355335f, -0.14644656f, 0.35355335f, 0.85355347f), FVector(10.26776695f, -7.73223495f, 7.53553295f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), FTransform( FQuat(-0.35355335f, -0.14644659f, 0.35355335f, 0.85355347f), FVector(2.00000000f, -8.00000000f, -4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, { FTransform( FQuat(-0.35355335f, -0.14644656f, 0.35355335f, 0.85355347f), FVector(10.26776695f, -7.73223495f, 7.53553295f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), FTransform( FQuat(-0.35355335f, -0.14644659f, 0.35355335f, 0.85355347f), FVector(2.00000000f, -8.00000000f, -4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, }, }, { { { FTransform( FQuat(-0.60355335f, -0.24999997f, 0.60355341f, 0.45710698f), FVector(1.99999976f, -8.00000000f, -4.00000095f), FVector(1.56250000f, 1.56250000f, 1.56250000f) ), FTransform( FQuat(-0.35355335f, -0.14644659f, 0.35355335f, 0.85355347f), FVector(1.99999976f, -8.00000000f, -4.00000095f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, { FTransform( FQuat(-0.60355335f, -0.24999997f, 0.60355341f, 0.45710698f), FVector(1.99999881f, -8.00000095f, -4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), FTransform( FQuat(-0.35355335f, -0.14644659f, 0.35355335f, 0.85355347f), FVector(1.99999881f, -8.00000095f, -4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, { FTransform( FQuat(-0.60355335f, -0.24999997f, 0.60355341f, 0.45710698f), FVector(1.99999857f, -8.00000191f, -4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), FTransform( FQuat(-0.35355335f, -0.14644659f, 0.35355335f, 0.85355347f), FVector(1.99999857f, -8.00000191f, -4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, }, { { FTransform( FQuat(-0.35355335f, -0.14644657f, 0.35355335f, 0.85355347f), FVector(1.99999857f, -8.00000191f, -4.00000000f), FVector(1.56250000f, 1.56250000f, 1.56250000f) ), FTransform( FQuat(-0.35355335f, -0.14644659f, 0.35355335f, 0.85355347f), FVector(1.99999857f, -8.00000191f, -4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, { FTransform( FQuat(-0.35355335f, -0.14644657f, 0.35355335f, 0.85355347f), FVector(1.99999857f, -8.00000191f, -4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), FTransform( FQuat(-0.35355335f, -0.14644659f, 0.35355335f, 0.85355347f), FVector(1.99999857f, -8.00000191f, -4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, { FTransform( FQuat(-0.35355335f, -0.14644657f, 0.35355335f, 0.85355347f), FVector(1.99999857f, -8.00000191f, -4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), FTransform( FQuat(-0.35355335f, -0.14644659f, 0.35355335f, 0.85355347f), FVector(1.99999857f, -8.00000191f, -4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, }, { { FTransform( FQuat(-0.35355335f, -0.14644656f, 0.35355335f, 0.85355347f), FVector(1.99999857f, -8.00000191f, -4.00000000f), FVector(1.56250000f, 1.56250000f, 1.56250000f) ), FTransform( FQuat(-0.35355335f, -0.14644659f, 0.35355335f, 0.85355347f), FVector(1.99999857f, -8.00000191f, -4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, { FTransform( FQuat(-0.35355335f, -0.14644656f, 0.35355335f, 0.85355347f), FVector(1.99999857f, -8.00000191f, -4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), FTransform( FQuat(-0.35355335f, -0.14644659f, 0.35355335f, 0.85355347f), FVector(1.99999857f, -8.00000191f, -4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, { FTransform( FQuat(-0.35355335f, -0.14644656f, 0.35355335f, 0.85355347f), FVector(1.99999857f, -8.00000191f, -4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), FTransform( FQuat(-0.35355335f, -0.14644659f, 0.35355335f, 0.85355347f), FVector(1.99999857f, -8.00000191f, -4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, }, }, { { { FTransform( FQuat(-0.60355335f, -0.24999997f, 0.60355341f, 0.45710698f), FVector(1.00000000f, -2.00000000f, 4.00000000f), FVector(1.56250000f, 1.56250000f, 1.56250000f) ), FTransform( FQuat(-0.35355335f, -0.14644659f, 0.35355335f, 0.85355347f), FVector(1.00000000f, -2.00000000f, 4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, { FTransform( FQuat(-0.60355335f, -0.24999997f, 0.60355341f, 0.45710698f), FVector(1.00000000f, -2.00000000f, 4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), FTransform( FQuat(-0.35355335f, -0.14644659f, 0.35355335f, 0.85355347f), FVector(1.00000000f, -2.00000000f, 4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, { FTransform( FQuat(-0.60355335f, -0.24999997f, 0.60355341f, 0.45710698f), FVector(1.00000000f, -2.00000000f, 4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), FTransform( FQuat(-0.35355335f, -0.14644659f, 0.35355335f, 0.85355347f), FVector(1.00000000f, -2.00000000f, 4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, }, { { FTransform( FQuat(-0.35355335f, -0.14644657f, 0.35355335f, 0.85355347f), FVector(1.00000000f, -2.00000000f, 4.00000000f), FVector(1.56250000f, 1.56250000f, 1.56250000f) ), FTransform( FQuat(-0.35355335f, -0.14644659f, 0.35355335f, 0.85355347f), FVector(1.00000000f, -2.00000000f, 4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, { FTransform( FQuat(-0.35355335f, -0.14644657f, 0.35355335f, 0.85355347f), FVector(1.00000000f, -2.00000000f, 4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), FTransform( FQuat(-0.35355335f, -0.14644659f, 0.35355335f, 0.85355347f), FVector(1.00000000f, -2.00000000f, 4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, { FTransform( FQuat(-0.35355335f, -0.14644657f, 0.35355335f, 0.85355347f), FVector(1.00000000f, -2.00000000f, 4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), FTransform( FQuat(-0.35355335f, -0.14644659f, 0.35355335f, 0.85355347f), FVector(1.00000000f, -2.00000000f, 4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, }, { { FTransform( FQuat(-0.35355335f, -0.14644656f, 0.35355335f, 0.85355347f), FVector(1.00000000f, -2.00000000f, 4.00000000f), FVector(1.56250000f, 1.56250000f, 1.56250000f) ), FTransform( FQuat(-0.35355335f, -0.14644659f, 0.35355335f, 0.85355347f), FVector(1.00000000f, -2.00000000f, 4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, { FTransform( FQuat(-0.35355335f, -0.14644656f, 0.35355335f, 0.85355347f), FVector(1.00000000f, -2.00000000f, 4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), FTransform( FQuat(-0.35355335f, -0.14644659f, 0.35355335f, 0.85355347f), FVector(1.00000000f, -2.00000000f, 4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, { FTransform( FQuat(-0.35355335f, -0.14644656f, 0.35355335f, 0.85355347f), FVector(1.00000000f, -2.00000000f, 4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), FTransform( FQuat(-0.35355335f, -0.14644659f, 0.35355335f, 0.85355347f), FVector(1.00000000f, -2.00000000f, 4.00000000f), FVector(1.25000000f, 1.25000000f, 1.25000000f) ), }, }, }, };
2020   Объявляет — const FVector ParentPreAttachmentLocation = ParentActor->GetActorLocation();
2021   Объявляет — const FQuat ParentPreAttachmentRotation = ParentActor->GetActorQuat();
2022   Объявляет — const FVector ParentPreAttachmentScale = ParentActor->GetActorScale3D();
2024   Цикл — for (uint8 RuleInteger0 = (uint8)EAttachmentRule::KeepRelative; RuleInteger0 <= (uint8)EAttachmentRule::SnapToTarget; ++RuleInteger0)
2026     Ветка препроцессора — #if DUMP_EXPECTED_TRANSFORMS
2027       Вызывает UE_LOGF(LogTemp, Log, "{")
2029     Цикл — for (uint8 RuleInteger1 = (uint8)EAttachmentRule::KeepRelative; RuleInteger1 <= (uint8)EAttachmentRule::SnapToTarget; ++RuleInteger1)
2031       Ветка препроцессора — #if DUMP_EXPECTED_TRANSFORMS
2032         Вызывает UE_LOGF(LogTemp, Log, "\t{")
2034       Цикл — for (uint8 RuleInteger2 = (uint8)EAttachmentRule::KeepRelative; RuleInteger2 <= (uint8)EAttachmentRule::SnapToTarget; ++RuleInteger2)
2036         Ветка препроцессора — #if DUMP_EXPECTED_TRANSFORMS
2037           Вызывает UE_LOGF(LogTemp, Log, "\t\t{")
2039         Объявляет — EAttachmentRule Rule0 = (EAttachmentRule)RuleInteger0;
2040         Объявляет — EAttachmentRule Rule1 = (EAttachmentRule)RuleInteger1;
2041         Объявляет — EAttachmentRule Rule2 = (EAttachmentRule)RuleInteger2;
2043         Объявляет — FAttachmentTransformRules Rules(Rule0, Rule1, Rule2, false);
2045         Вызывает ChildActor->AttachToActor(ParentActor, Rules)
2048         Вызывает Test->TestEqual<FVector>(TEXT("Parent location was affected by attachment"), ParentActor->GetActorLocation(), ParentPreAttachmentLocation)
2049         Вызывает Test->TestEqual<FQuat>(TEXT("Parent rotation was affected by attachment"), ParentActor->GetActorQuat(), ParentPreAttachmentRotation)
2050         Вызывает Test->TestEqual<FVector>(TEXT("Parent scale was affected by attachment"), ParentActor->GetActorScale3D(), ParentPreAttachmentScale)
2053         Ветка препроцессора — #if DUMP_EXPECTED_TRANSFORMS
2054           Вызывает UE_LOGF(LogTemp, Log, "\t\t\tFTransform(")
2055           Вызывает UE_LOGF(LogTemp, Log, "\t\t\t\tFQuat(%.8ff, %.8ff, %.8ff, %.8ff),", ChildActor->GetActorQuat().X, ChildActor->GetActorQuat().Y, ChildActor->GetActorQuat().Z, ChildActor->GetActorQuat().W)
2056           Вызывает UE_LOGF(LogTemp, Log, "\t\t\t\tFVector(%.8ff, %.8ff, %.8ff),", ChildActor->GetActorLocation().X, ChildActor->GetActorLocation().Y, ChildActor->GetActorLocation().Z)
2057           Вызывает UE_LOGF(LogTemp, Log, "\t\t\t\tFVector(%.8ff, %.8ff, %.8ff)", ChildActor->GetActorScale3D().X, ChildActor->GetActorScale3D().Y, ChildActor->GetActorScale3D().Z)
2058           Вызывает UE_LOGF(LogTemp, Log, "\t\t\t),")
2061         Вызывает Test->TestTrue(FString::Printf(TEXT("Child world location was incorrect after attachment (was %s, should be %s)"), *ChildActor->GetActorLocation().ToString(), *ExpectedChildTransforms[RuleInteger0][RuleInteger1][RuleInteger2][0].GetLocation().ToString()), ChildActor->GetActorLocation().Equals(ExpectedChildTransforms[RuleInteger0][RuleInteger1][RuleInteger2][0].GetLocation(), UE_KINDA_SMALL_NUMBER))
2062         Вызывает Test->TestTrue(FString::Printf(TEXT("Child world rotation was incorrect after attachment (was %s, should be %s)"), *ChildActor->GetActorQuat().ToString(), *ExpectedChildTransforms[RuleInteger0][RuleInteger1][RuleInteger2][0].GetRotation().ToString()), ChildActor->GetActorQuat().Equals(ExpectedChildTransforms[RuleInteger0][RuleInteger1][RuleInteger2][0].GetRotation(), UE_KINDA_SMALL_NUMBER))
2063         Вызывает Test->TestTrue(FString::Printf(TEXT("Child world scale was incorrect after attachment (was %s, should be %s)"), *ChildActor->GetActorScale3D().ToString(), *ExpectedChildTransforms[RuleInteger0][RuleInteger1][RuleInteger2][0].GetScale3D().ToString()), ChildActor->GetActorScale3D().Equals(ExpectedChildTransforms[RuleInteger0][RuleInteger1][RuleInteger2][0].GetScale3D(), UE_KINDA_SMALL_NUMBER))
2065         Вызывает ChildActor->DetachFromActor(FDetachmentTransformRules(Rules, true))
2068         Вызывает Test->TestEqual<FVector>(TEXT("Parent location was affected by detachment"), ParentActor->GetActorLocation(), ParentPreAttachmentLocation)
2069         Вызывает Test->TestEqual<FQuat>(TEXT("Parent rotation was affected by detachment"), ParentActor->GetActorQuat(), ParentPreAttachmentRotation)
2070         Вызывает Test->TestEqual<FVector>(TEXT("Parent scale was affected by detachment"), ParentActor->GetActorScale3D(), ParentPreAttachmentScale)
2073         Ветка препроцессора — #if DUMP_EXPECTED_TRANSFORMS
2074           Вызывает UE_LOGF(LogTemp, Log, "\t\t\tFTransform(")
2075           Вызывает UE_LOGF(LogTemp, Log, "\t\t\t\tFQuat(%.8ff, %.8ff, %.8ff, %.8ff),", ChildActor->GetActorQuat().X, ChildActor->GetActorQuat().Y, ChildActor->GetActorQuat().Z, ChildActor->GetActorQuat().W)
2076           Вызывает UE_LOGF(LogTemp, Log, "\t\t\t\tFVector(%.8ff, %.8ff, %.8ff),", ChildActor->GetActorLocation().X, ChildActor->GetActorLocation().Y, ChildActor->GetActorLocation().Z)
2077           Вызывает UE_LOGF(LogTemp, Log, "\t\t\t\tFVector(%.8ff, %.8ff, %.8ff)", ChildActor->GetActorScale3D().X, ChildActor->GetActorScale3D().Y, ChildActor->GetActorScale3D().Z)
2078           Вызывает UE_LOGF(LogTemp, Log, "\t\t\t),")
2081         Вызывает Test->TestTrue(FString::Printf(TEXT("Child relative location was incorrect after detachment (was %s, should be %s)"), *ChildActor->GetActorLocation().ToString(), *ExpectedChildTransforms[RuleInteger0][RuleInteger1][RuleInteger2][1].GetLocation().ToString()), ChildActor->GetActorLocation().Equals(ExpectedChildTransforms[RuleInteger0][RuleInteger1][RuleInteger2][1].GetLocation(), UE_KINDA_SMALL_NUMBER))
2082         Вызывает Test->TestTrue(FString::Printf(TEXT("Child relative rotation was incorrect after detachment (was %s, should be %s)"), *ChildActor->GetActorQuat().ToString(), *ExpectedChildTransforms[RuleInteger0][RuleInteger1][RuleInteger2][1].GetRotation().ToString()), ChildActor->GetActorQuat().Equals(ExpectedChildTransforms[RuleInteger0][RuleInteger1][RuleInteger2][1].GetRotation(), UE_KINDA_SMALL_NUMBER))
2083         Вызывает Test->TestTrue(FString::Printf(TEXT("Child relative scale was incorrect after detachment (was %s, should be %s)"), *ChildActor->GetActorScale3D().ToString(), *ExpectedChildTransforms[RuleInteger0][RuleInteger1][RuleInteger2][1].GetScale3D().ToString()), ChildActor->GetActorScale3D().Equals(ExpectedChildTransforms[RuleInteger0][RuleInteger1][RuleInteger2][1].GetScale3D(), UE_KINDA_SMALL_NUMBER))
2084         Ветка препроцессора — #if DUMP_EXPECTED_TRANSFORMS
2085           Вызывает UE_LOGF(LogTemp, Log, "\t\t},")
2088       Ветка препроцессора — #if DUMP_EXPECTED_TRANSFORMS
2089         Вызывает UE_LOGF(LogTemp, Log, "\t},")
2092     Ветка препроцессора — #if DUMP_EXPECTED_TRANSFORMS
2093       Вызывает UE_LOGF(LogTemp, Log, "},")
```

<a id="sym-1356620"></a>

## AttachmentTest_SetupParentAndChild

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 2100 · function

```
void AttachmentTest_SetupParentAndChild(UWorld * World,AActor * & InOutParentActor,AActor * & InOutChildActor)
```

AST · строки 2100–2114

```
2102 Объявляет — ADefaultPawn* ParentActor = NewObject<ADefaultPawn>(World->PersistentLevel);
2103 Вызывает ParentActor->SetActorLocation(AttachTestConstants::ParentLocation)
2104 Вызывает ParentActor->SetActorRotation(AttachTestConstants::ParentRotation)
2105 Вызывает ParentActor->SetActorScale3D(AttachTestConstants::ParentScale)
2107 Объявляет — ADefaultPawn* ChildActor = NewObject<ADefaultPawn>(World->PersistentLevel);
2108 Вызывает ChildActor->SetActorLocation(AttachTestConstants::ChildLocation)
2109 Вызывает ChildActor->SetActorRotation(AttachTestConstants::ChildRotation)
2110 Вызывает ChildActor->SetActorScale3D(AttachTestConstants::ChildScale)
2112 Записывает в InOutParentActor значение ParentActor
2113 Записывает в InOutChildActor значение ChildActor
```

<a id="sym-1356621"></a>

## AttachmentTest_AttachWhenNotAttached

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 2116 · function

```
void AttachmentTest_AttachWhenNotAttached(UWorld * World,FAutomationTestBase * Test)
```

AST · строки 2116–2123

```
2118 Объявляет — AActor* ParentActor = nullptr;
2119 Объявляет — AActor* ChildActor = nullptr;
2120 Вызывает AttachmentTest_SetupParentAndChild(World, ParentActor, ChildActor)
2122 Вызывает AttachmentTest_CommonTests(ParentActor, ChildActor, Test)
```

<a id="sym-1356622"></a>

## AttachmentTest_AttachWhenAttached

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 2125 · function

```
void AttachmentTest_AttachWhenAttached(UWorld * World,FAutomationTestBase * Test)
```

AST с фрагментами · строки 2125–2145

```
2127 Объявляет — ADefaultPawn* PreviousParentActor = NewObject<ADefaultPawn>(World->PersistentLevel);
2128 Вызывает PreviousParentActor->SetActorLocation(FVector::ZeroVector)
2129 Вызывает PreviousParentActor->SetActorRotation(FQuat::Identity)
2130 Вызывает PreviousParentActor->SetActorScale3D(FVector(1.0f))
2132 Объявляет — AActor* ParentActor = nullptr;
2133 Объявляет — AActor* ChildActor = nullptr;
2134 Вызывает AttachmentTest_SetupParentAndChild(World, ParentActor, ChildActor)
2136 Ветка препроцессора — #if TEST_DEPRECATED_ATTACHMENTS
2137   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ChildActor->AttachRootComponentToActor(PreviousParentActor, NAME_None, EAttachLocation::KeepWorldPosition, true);
2139   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
2140   Ветка препроцессора — #else
2141     Вызывает ChildActor->AttachToActor(PreviousParentActor, FAttachmentTransformRules(EAttachmentRule::KeepWorld, false))
2144 Вызывает AttachmentTest_CommonTests(ParentActor, ChildActor, Test)
```

<a id="sym-1356623"></a>

## FAutomationAttachment::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 2147 · function

```
bool FAutomationAttachment::RunTest(const FString & Parameters)
```

AST · строки 2147–2164

```
2150 Объявляет — FTestWorldWrapper WorldWrapper;
2151 Вызывает WorldWrapper.CreateTestWorld(EWorldType::Game)
2152 Объявляет — UWorld* World = WorldWrapper.GetTestWorld();
2154 Если (World)
2156   Вызывает WorldWrapper.BeginPlayInTestWorld()
2157   Вызывает AttachmentTest_AttachWhenNotAttached(World, this)
2158   Вызывает AttachmentTest_AttachWhenAttached(World, this)
2159   Вызывает WorldWrapper.ForwardErrorMessages(this)
2161   Возвращает !HasAnyErrors()
2163 Возвращает false
```

<a id="sym-1356624"></a>

## REGISTER_SIMPLE_AUTOMATION_TEST_TAGS

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 2174 · function

```
FAutomationTagsExist,FullTestNameTagsExist,EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter REGISTER_SIMPLE_AUTOMATION_TEST_TAGS(FAutomationTagsExist,FullTestNameTagsExist,ExampleTag)
```

Границы Ctags · строки 2174–2182

```
2178 Объявляет — FString MyTags = FAutomationTestFramework::Get().GetTagsForAutomationTest(FullTestNameTagsExist);
2180 Вызывает TestEqual(TEXT("Tags statically register"), MyTags, ExampleTag)
2181 Возвращает true
```

<a id="sym-1356625"></a>

## REGISTER_SIMPLE_AUTOMATION_TEST_TAGS

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 2186 · function

```
FAutomationTagsSelect,FullTestNameSelect,EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter REGISTER_SIMPLE_AUTOMATION_TEST_TAGS(FAutomationTagsSelect,FullTestNameSelect,NegativeAndExampleTags)
```

Границы Ctags · строки 2186–2205

```
2189 Объявляет — TArray<FString> TestNames;
2190 Объявляет — FString PositiveFilter("[TestExampleTag]");
2192 Вызывает FAutomationTestFramework::Get().GetTestFullNamesMatchingTagPattern(TestNames, PositiveFilter)
2194 Вызывает TestGreaterEqual("Tags get selected", TestNames.Num(), 1)
2195 Объявляет — bool FoundThisTest = false;
2196 Перебор — for (FString Element : TestNames)
2198   Если (Element.Equals(FullTestNameSelect))
2200     Записывает в FoundThisTest значение true
2203 Вызывает TestTrue("Current test was selected", FoundThisTest)
2204 Возвращает true
```

<a id="sym-1356626"></a>

## FAutomationTagsUnion::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 2210 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAutomationTagsUnion,FullTestNameUnion,EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FAutomationTagsUnion::RunTest(const FString & Parameters)
```

AST · строки 2210–2236

```
2212 Объявляет — TArray<FString> TestNames;
2213 Объявляет — FString UnionFilter("[TestExampleTag] OR [SomeOtherTag]");
2215 Вызывает FAutomationTestFramework::Get().GetTestFullNamesMatchingTagPattern(TestNames, UnionFilter)
2217 Вызывает TestGreaterEqual("Tags get selected", TestNames.Num(), 1)
2218 Объявляет — bool FoundExample = false;
2219 Объявляет — bool FoundOther = false;
2220 Перебор — for (FString Element : TestNames)
2222   Если (Element.Equals(FullTestNameTagsExist))
2224     Записывает в FoundExample значение true
2226   Иначе
2227     Если (Element.Equals(FullTestNameSelect))
2229       Записывает в FoundOther значение true
2233 Вызывает TestTrue("First test was selected", FoundExample)
2234 Вызывает TestTrue("Second test was selected", FoundOther)
2235 Возвращает true
```

<a id="sym-1356627"></a>

## REGISTER_SIMPLE_AUTOMATION_TEST_TAGS

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 2240 · function

```
FAutomationTagsFilterNoBrackets,FullTestNameNoBracket,EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter REGISTER_SIMPLE_AUTOMATION_TEST_TAGS(FAutomationTagsFilterNoBrackets,FullTestNameNoBracket,OtherTag)
```

Границы Ctags · строки 2240–2259

```
2243 Объявляет — TArray<FString> TestNames;
2244 Объявляет — FString PositiveFilter("SomeOtherTag");
2246 Вызывает FAutomationTestFramework::Get().GetTestFullNamesMatchingTagPattern(TestNames, PositiveFilter)
2248 Вызывает TestGreaterEqual("Tags get selected", TestNames.Num(), 1)
2249 Объявляет — bool FoundThisTest = false;
2250 Перебор — for (FString Element : TestNames)
2252   Если (Element.Equals(FullTestNameNoBracket))
2254     Записывает в FoundThisTest значение true
2257 Вызывает TestTrue("Current test was selected", FoundThisTest)
2258 Возвращает true
```

<a id="sym-1356628"></a>

## REGISTER_SIMPLE_AUTOMATION_TEST_TAGS

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 2263 · function

```
FAutomationTagsFilter,FullTestNameFilter,EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter REGISTER_SIMPLE_AUTOMATION_TEST_TAGS(FAutomationTagsFilter,FullTestNameFilter,NegativeAndExampleTags)
```

Границы Ctags · строки 2263–2274

```
2266 Объявляет — TArray<FString> TestNames;
2267 Объявляет — FString NegativeFilter("[TestExampleTag] AND NOT [DoNotWant]");
2269 Вызывает FAutomationTestFramework::Get().GetTestFullNamesMatchingTagPattern(TestNames, NegativeFilter)
2271 Вызывает TestEqual("One element", TestNames.Num(), 1 )
2272 Вызывает TestEqual("Current test is not selected", TestNames[0], FullTestNameTagsExist)
2273 Возвращает true
```

<a id="sym-1356629"></a>

## REGISTER_SIMPLE_AUTOMATION_TEST_TAGS

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 2278 · function

```
FAutomationTagsFilterPatternOrder,FullTestNameFilterReversePattern,EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter REGISTER_SIMPLE_AUTOMATION_TEST_TAGS(FAutomationTagsFilterPatternOrder,FullTestNameFilterReversePattern,NegativeAndExampleTags)
```

Границы Ctags · строки 2278–2289

```
2281 Объявляет — TArray<FString> TestNames;
2282 Объявляет — FString NegativeFilter("NOT [DoNotWant] AND [TestExampleTag]");
2284 Вызывает FAutomationTestFramework::Get().GetTestFullNamesMatchingTagPattern(TestNames, NegativeFilter)
2286 Вызывает TestEqual("One element", TestNames.Num(), 1)
2287 Вызывает TestEqual("Current test is not selected", TestNames[0], FullTestNameTagsExist)
2288 Возвращает true
```

<a id="sym-1356630"></a>

## REGISTER_SIMPLE_AUTOMATION_TEST_TAGS

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 2293 · function

```
FAutomationTagsFilterTagOrder,FullTestNameFilterReverseTags,EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter REGISTER_SIMPLE_AUTOMATION_TEST_TAGS(FAutomationTagsFilterTagOrder,FullTestNameFilterReverseTags,NegativeAndExampleTagsReversed)
```

Границы Ctags · строки 2293–2304

```
2296 Объявляет — TArray<FString> TestNames;
2297 Объявляет — FString NegativeFilter("[TestExampleTag] AND NOT [DoNotWant]");
2299 Вызывает FAutomationTestFramework::Get().GetTestFullNamesMatchingTagPattern(TestNames, NegativeFilter)
2301 Вызывает TestEqual("One element", TestNames.Num(), 1)
2302 Вызывает TestEqual("Current test is not selected", TestNames[0], FullTestNameTagsExist)
2303 Возвращает true
```

<a id="sym-1356631"></a>

## REGISTER_SIMPLE_AUTOMATION_TEST_TAGS

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 2308 · function

```
FAutomationTagsFilterBothReverseOrder,FullTestNameFilterReverseBoth,EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter REGISTER_SIMPLE_AUTOMATION_TEST_TAGS(FAutomationTagsFilterBothReverseOrder,FullTestNameFilterReverseBoth,NegativeAndExampleTagsReversed)
```

Границы Ctags · строки 2308–2319

```
2311 Объявляет — TArray<FString> TestNames;
2312 Объявляет — FString NegativeFilter("NOT [DoNotWant] AND [TestExampleTag]");
2314 Вызывает FAutomationTestFramework::Get().GetTestFullNamesMatchingTagPattern(TestNames, NegativeFilter)
2316 Вызывает TestEqual("One element", TestNames.Num(), 1)
2317 Вызывает TestEqual("Current test is not selected", TestNames[0], FullTestNameTagsExist)
2318 Возвращает true
```

<a id="sym-1356632"></a>

## FAutomationTagsForComplexSuite::GetTests

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 2325 · function

```
IMPLEMENT_COMPLEX_AUTOMATION_TEST (FAutomationTagsForComplexSuite,ComplexTagTestPath,EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)void FAutomationTagsForComplexSuite::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 2325–2336

```
2327 Объявляет — FAutomationTestFramework& Framework = FAutomationTestFramework::Get();
2329 Вызывает OutBeautifiedNames.Add("First")
2330 Вызывает Framework.RegisterComplexAutomationTestTags(this, "First", ComplexTags1)
2332 Вызывает OutBeautifiedNames.Add("Second")
2333 Вызывает Framework.RegisterComplexAutomationTestTags(this, "Second", ComplexTags2)
2335 Записывает в OutTestCommands значение OutBeautifiedNames
```

<a id="sym-1356633"></a>

## FAutomationTagsForComplexSuite::RunTest

Source/Runtime/Engine/Private/Tests/EngineAutomationTests.cpp, строка 2338 · function

```
bool FAutomationTagsForComplexSuite::RunTest(const FString & Parameters)
```

AST · строки 2338–2357

```
2341 Объявляет — FString MyName = GetTestFullName();
2342 Вызывает TestTrue(TEXT("Complex tests construct names as expected"), MyName.EndsWith(Parameters))
2344 Объявляет — FString MyTags = FAutomationTestFramework::Get().GetTagsForAutomationTest(MyName);
2345 Вызывает TestFalse(TEXT("Tag is found"), MyTags.IsEmpty())
2347 Объявляет — FString ExpectedTags;
2348 Если ( Parameters.Equals("First"))
2350   Записывает в ExpectedTags значение FString(ComplexTags1)
2352 Иначе
2353   Записывает в ExpectedTags значение FString(ComplexTags2)
2355 Вызывает TestEqual(TEXT("Tags dynamically registered for intended complex test"), MyTags, ExpectedTags)
2356 Возвращает true
```

<a id="sym-1356634"></a>

## FDeferredExecCommandTest::RunTest

Source/Runtime/Engine/Private/Tests/ExecCommandsTests.cpp, строка 23 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDeferredExecCommandTest,"System.Engine.ExecCommands.Deferred Command",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::EngineFilter)bool FDeferredExecCommandTest::RunTest(const FString & Parameters)
```

AST · строки 23–66

```
25 Если (!GEngine)
27   Возвращает false
30 Объявляет — struct FExecCommandHandler : FSelfRegisteringExec { bool bCommandExecuted = false; virtual bool Exec_Dev(UWorld* Inworld, const TCHAR* Cmd, FOutputDevice& Ar) override { if (FParse::Command(&Cmd, TEXT("Test_DeferredCommand"))) { bCommandExecuted = true; return true; } return false; } } ExecCommandHandler;
48 Вызывает GEngine->DeferredCommands.Add(TEXT("Test_DeferredCommand"))
49 Вызывает GEngine->TickDeferredCommands()
51 Вызывает TestTrue(TEXT("Deferred Exec Command failed to execute."), ExecCommandHandler.bCommandExecuted)
54 Записывает в ExecCommandHandler.bCommandExecuted значение false
58 Вызывает GEngine->Exec(nullptr, TEXT("DEFER Test_DeferredCommand"))
59 Вызывает TestFalse(TEXT("Deferred Exec Command executed without deferring."), ExecCommandHandler.bCommandExecuted)
61 Вызывает GEngine->TickDeferredCommands()
62 Вызывает TestTrue(TEXT("Deferred Exec Command failed to execute."), ExecCommandHandler.bCommandExecuted)
65 Возвращает true
```

<a id="sym-1356635"></a>

## FDeferredExecCommandTest::RunTest::FExecCommandHandler::Exec_Dev

Source/Runtime/Engine/Private/Tests/ExecCommandsTests.cpp, строка 34 · function

```
bool FDeferredExecCommandTest::RunTest::FExecCommandHandler::Exec_Dev(UWorld * Inworld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 34–43

```
36 Если (FParse::Command(&Cmd, TEXT("Test_DeferredCommand")))
38   Записывает в bCommandExecuted значение true
39   Возвращает true
42 Возвращает false
```

<a id="sym-1356636"></a>

## FSelfRegisteringExecCommandTest::RunTest

Source/Runtime/Engine/Private/Tests/ExecCommandsTests.cpp, строка 74 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSelfRegisteringExecCommandTest,"System.Engine.ExecCommands.Self Registering",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::EngineFilter)bool FSelfRegisteringExecCommandTest::RunTest(const FString & Parameters)
```

AST · строки 74–103

```
76 Если (!GEngine)
78   Возвращает false
81 Объявляет — struct FExecCommandHandler : FSelfRegisteringExec { bool bCommandExecuted = false; virtual bool Exec_Dev(UWorld* Inworld, const TCHAR* Cmd, FOutputDevice& Ar) override { if (FParse::Command(&Cmd, TEXT("Test_Command"))) { bCommandExecuted = true; return true; } return false; } } ExecCommandHandler;
98 Вызывает GEngine->Exec(nullptr, TEXT("Test_Command"))
100 Вызывает TestTrue(TEXT("Exec Command failed to execute."), ExecCommandHandler.bCommandExecuted)
102 Возвращает true
```

<a id="sym-1356637"></a>

## FSelfRegisteringExecCommandTest::RunTest::FExecCommandHandler::Exec_Dev

Source/Runtime/Engine/Private/Tests/ExecCommandsTests.cpp, строка 85 · function

```
bool FSelfRegisteringExecCommandTest::RunTest::FExecCommandHandler::Exec_Dev(UWorld * Inworld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 85–94

```
87 Если (FParse::Command(&Cmd, TEXT("Test_Command")))
89   Записывает в bCommandExecuted значение true
90   Возвращает true
93 Возвращает false
```

<a id="sym-1356638"></a>

## FConsoleCommandExecCommandTest::RunTest

Source/Runtime/Engine/Private/Tests/ExecCommandsTests.cpp, строка 111 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FConsoleCommandExecCommandTest,"System.Engine.ExecCommands.Console Command",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::EngineFilter)bool FConsoleCommandExecCommandTest::RunTest(const FString & Parameters)
```

AST · строки 111–137

```
113 Если (!GEngine)
115   Возвращает false
118 Объявляет — const TCHAR* ConsoleCommandName = TEXT("TestConsoleCommand");
120 Объявляет — bool bConsoleCommandExecuted = false;
122 Объявляет — FAutoConsoleCommand ConsoleCommand( ConsoleCommandName, TEXT(""), FConsoleCommandDelegate::CreateLambda( [&bConsoleCommandExecuted]() { bConsoleCommandExecuted = true; }) );
132 Вызывает GEngine->Exec(nullptr, ConsoleCommandName)
134 Вызывает TestTrue(TEXT("Console command failed to execute through Exec."), bConsoleCommandExecuted)
136 Возвращает true
```

<a id="sym-1356639"></a>

## FConsoleCommandExecCommandTest::RunTest::__anon15d64ac40102

Source/Runtime/Engine/Private/Tests/ExecCommandsTests.cpp, строка 127 · function

```
FConsoleCommandExecCommandTest::RunTest::__anon15d64ac40102()
```

Лямбда AST · строки 127–129

```
126 Захват лямбды — [&bConsoleCommandExecuted]
128 Записывает в bConsoleCommandExecuted значение true
```

<a id="sym-1356640"></a>

## FExecCommandTargetVariantsTest::RunTest

Source/Runtime/Engine/Private/Tests/ExecCommandsTests.cpp, строка 145 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FExecCommandTargetVariantsTest,"System.Engine.ExecCommands.Target Variants",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::EngineFilter)bool FExecCommandTargetVariantsTest::RunTest(const FString & Parameters)
```

AST · строки 145–211

```
147 Если (!GEngine)
149   Возвращает false
152 Объявляет — struct FExecCommandHandler : FSelfRegisteringExec { bool bEditorCommandExecuted = false; bool bDevCommandExecuted = false; bool bRuntimeCommandExecuted = false; virtual bool Exec_Editor(UWorld* Inworld, const TCHAR* Cmd, FOutputDevice& Ar) override { if (FParse::Command(&Cmd, TEXT("Test_EditorCommand"))) { bEditorCommandExecuted = true; return true; } return false; } virtual bool Exec_Dev(UWorld* Inworld, const TCHAR* Cmd, FOutputDevice& Ar) override { if (FParse::Command(&Cmd, TEXT("Test_DevCommand"))) { bDevCommandExecuted = true; return true; } return false; } virtual bool Exec_Runtime(UWorld* Inworld, const TCHAR* Cmd, FOutputDevice& Ar) override { if (FParse::Command(&Cmd, TEXT("Test_RuntimeCommand"))) { bRuntimeCommandExecuted = true; return true; } return false; } } ExecCommandHandler;
192 Вызывает GEngine->Exec(nullptr, TEXT("Test_EditorCommand"))
193 Вызывает GEngine->Exec(nullptr, TEXT("Test_DevCommand"))
194 Вызывает GEngine->Exec(nullptr, TEXT("Test_RuntimeCommand"))
196 Ветка препроцессора — #if UE_ALLOW_EXEC_EDITOR
197   Вызывает TestTrue(TEXT("Editor Exec Command failed to execute."), ExecCommandHandler.bEditorCommandExecuted)
198   Ветка препроцессора — #else
199     Вызывает TestFalse(TEXT("Editor Exec Command executed in an invalid context."), ExecCommandHandler.bEditorCommandExecuted)
202 Ветка препроцессора — #if UE_ALLOW_EXEC_DEV
203   Вызывает TestTrue(TEXT("Dev Exec Command failed to execute."), ExecCommandHandler.bDevCommandExecuted)
204   Ветка препроцессора — #else
205     Вызывает TestFalse(TEXT("Dev Exec Command executed in an invalid context."), ExecCommandHandler.bDevCommandExecuted)
208 Вызывает TestTrue(TEXT("Runtime Exec Command failed to execute."), ExecCommandHandler.bRuntimeCommandExecuted)
210 Возвращает true
```

<a id="sym-1356641"></a>

## FExecCommandTargetVariantsTest::RunTest::FExecCommandHandler::Exec_Editor

Source/Runtime/Engine/Private/Tests/ExecCommandsTests.cpp, строка 158 · function

```
bool FExecCommandTargetVariantsTest::RunTest::FExecCommandHandler::Exec_Editor(UWorld * Inworld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 158–167

```
160 Если (FParse::Command(&Cmd, TEXT("Test_EditorCommand")))
162   Записывает в bEditorCommandExecuted значение true
163   Возвращает true
166 Возвращает false
```

<a id="sym-1356642"></a>

## FExecCommandTargetVariantsTest::RunTest::FExecCommandHandler::Exec_Dev

Source/Runtime/Engine/Private/Tests/ExecCommandsTests.cpp, строка 169 · function

```
bool FExecCommandTargetVariantsTest::RunTest::FExecCommandHandler::Exec_Dev(UWorld * Inworld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 169–178

```
171 Если (FParse::Command(&Cmd, TEXT("Test_DevCommand")))
173   Записывает в bDevCommandExecuted значение true
174   Возвращает true
177 Возвращает false
```

<a id="sym-1356643"></a>

## FExecCommandTargetVariantsTest::RunTest::FExecCommandHandler::Exec_Runtime

Source/Runtime/Engine/Private/Tests/ExecCommandsTests.cpp, строка 180 · function

```
bool FExecCommandTargetVariantsTest::RunTest::FExecCommandHandler::Exec_Runtime(UWorld * Inworld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 180–189

```
182 Если (FParse::Command(&Cmd, TEXT("Test_RuntimeCommand")))
184   Записывает в bRuntimeCommandExecuted значение true
185   Возвращает true
188 Возвращает false
```

<a id="sym-1356644"></a>

## FCommonCommandsExecCommandTest::RunTest

Source/Runtime/Engine/Private/Tests/ExecCommandsTests.cpp, строка 219 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCommonCommandsExecCommandTest,"System.Engine.ExecCommands.Common Commands",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::EngineFilter)bool FCommonCommandsExecCommandTest::RunTest(const FString & Parameters)
```

AST · строки 219–273

```
221 Если (!GEngine)
223   Возвращает false
226 Объявляет — TArray<FString> CommonCommands;
227 Вызывает CommonCommands.Reserve(5)
229 Вызывает CommonCommands.Emplace(TEXT("recompileshaders"))
231 Ветка препроцессора — #if STATS
232   Вызывает CommonCommands.Emplace(TEXT("stat"))
235 Если (GEngine->IsA<UGameEngine>())
237   Вызывает CommonCommands.Emplace(TEXT("quit"))
239 Иначе
239   Если (GIsEditor)
241     Вызывает CommonCommands.Emplace(TEXT("quit_editor"))
244 Объявляет — const int32 PreserveSize = 256 * 1024;
245 Объявляет — const int32 BufferSize = 2048 * 1024;
246 Объявляет — const bool bSuppressEventTag = true;
247 Объявляет — FOutputDeviceMemory MemoryOutput(PreserveSize, BufferSize, bSuppressEventTag);
249 Объявляет — const bool bDumpConsoleCommandsExecuted = GEngine->Exec(nullptr, TEXT("DumpConsoleCommands"), MemoryOutput);
250 Вызывает TestTrue(TEXT("DumpConsoleCommands failed to execute."), bDumpConsoleCommandsExecuted)
252 Объявляет — TArray<uint8> Buffer;
253 Объявляет — FMemoryWriter MemoryWriter(Buffer);
254 Вызывает MemoryOutput.Dump(MemoryWriter)
256 Если (static_cast<ANSICHAR>(Buffer.Last()) != '\0')
258   Вызывает Buffer.Add('\0')
261 Объявляет — FString ConsoleCommandsDump(reinterpret_cast<ANSICHAR*>(Buffer.GetData()));
263 Объявляет — TArray<FString> CommandList;
264 Вызывает ConsoleCommandsDump.ParseIntoArrayLines(CommandList)
266 Перебор — for ( const FString& CommonCommand : CommonCommands )
268   Объявляет — const bool bCommandFound = ( Algo::BinarySearch(CommandList, CommonCommand) != INDEX_NONE );
269   Вызывает TestTrue( FString::Printf( TEXT("%s failed to execute."), *CommonCommand ), bCommandFound )
272 Возвращает true
```

<a id="sym-1356645"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Tests/ExternalToolTest.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogBaseAutomationTests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1356646"></a>

## ExternalProcessHelper::ExternalProcessInfo::ExternalProcessInfo

Source/Runtime/Engine/Private/Tests/ExternalToolTest.cpp, строка 19 · function

```
ExternalProcessHelper::ExternalProcessInfo::ExternalProcessInfo()
```

AST · строки 19–24

```
20 Инициализирует — : ProcessHandle() , ReadPipe(NULL) , WritePipe(NULL)
23 Пустое тело функции.
```

<a id="sym-1356647"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Source/Runtime/Engine/Private/Tests/ExternalToolTest.cpp, строка 36 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FWaitForProcessToCompleteLatentCommand,ExternalProcessHelper::ExternalProcessInfo,ProcessInfo)
```

[Одноимённые определения макроса](macros.md#macro-418)

Комментарий исходника

```
Wait for an external process to finish
```

<a id="sym-1356648"></a>

## FWaitForProcessToCompleteLatentCommand::Update

Source/Runtime/Engine/Private/Tests/ExternalToolTest.cpp, строка 38 · function

```
bool FWaitForProcessToCompleteLatentCommand::Update()
```

AST · строки 38–78

```
40 Если ( ProcessInfo.ProcessHandle.IsValid() )
43   Объявляет — FString ProcessOutput = FPlatformProcess::ReadPipe(ProcessInfo.ReadPipe);
44   Если ( ProcessOutput.Len() > 0 )
46     Объявляет — TArray<FString> OutputLines;
47     Вызывает ProcessOutput.ParseIntoArray(OutputLines, TEXT("\n"), false)
48     Цикл — for( int32 i = 0; i < OutputLines.Num(); i++ )
50       Вызывает UE_LOGF(LogBaseAutomationTests, Log, "%ls", *OutputLines[i])
55   Если ( FPlatformProcess::IsProcRunning(ProcessInfo.ProcessHandle) )
57     Возвращает false
60   Вызывает FPlatformProcess::ClosePipe(ProcessInfo.ReadPipe,ProcessInfo.WritePipe)
61   Записывает в ProcessInfo.ReadPipe значение NULL
62   Записывает в ProcessInfo.WritePipe значение NULL
65   Объявляет — int32 ReturnCode;
66   Если ( !FPlatformProcess::GetProcReturnCode(ProcessInfo.ProcessHandle,&ReturnCode) )
68     Записывает в ReturnCode значение -1
71   Если ( ReturnCode != 0 )
73     Вызывает UE_LOGF(LogBaseAutomationTests, Error, "External Tool failed with error code: %i",ReturnCode)
77 Возвращает true
```

<a id="sym-1356649"></a>

## FRunExternalToolTest::GetTests

Source/Runtime/Engine/Private/Tests/ExternalToolTest.cpp, строка 88 · function

```
IMPLEMENT_COMPLEX_AUTOMATION_TEST (FRunExternalToolTest,"External",EAutomationTestFlags::EditorContext|EAutomationTestFlags::NonNullRHI|EAutomationTestFlags::EngineFilter)void FRunExternalToolTest::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 88–125

```
90 Объявляет — UAutomationTestSettings const* AutomationTestSettings = GetDefault<UAutomationTestSettings>();
91 Вызывает check(AutomationTestSettings)
93 Цикл — for( int32 i = 0; i < AutomationTestSettings->ExternalTools.Num(); i++ )
95   Объявляет — const FExternalToolDefinition& ToolIt = AutomationTestSettings->ExternalTools[i];
96   Если ( ToolIt.ExecutablePath.FilePath.Len() > 0 )
99     Если ( ToolIt.ScriptExtension.Len() > 0 && ToolIt.ScriptDirectory.Path.Len() > 0 )
101       Объявляет — TArray<FString> ScriptFileNames;
104       Объявляет — const FString ScriptExtension = ToolIt.ScriptExtension.StartsWith(TEXT(".")) ? ToolIt.ScriptExtension.Right(ToolIt.ScriptExtension.Len() - 1) : ToolIt.ScriptExtension;
106       Вызывает IFileManager::Get().FindFiles(ScriptFileNames, *(ToolIt.ScriptDirectory.Path / TEXT("*.") + ScriptExtension), true, false)
108       Цикл — for (TArray<FString>::TConstIterator ScriptIt(ScriptFileNames); ScriptIt; ++ScriptIt)
110         Объявляет — const FString ScriptName = FString::Printf(TEXT("%s: %s"),*ToolIt.ToolName,*FPaths::GetBaseFilename(*ScriptIt));
111         Вызывает OutBeautifiedNames.Add(*ScriptName)
113         Объявляет — const FString SctiptCommand = FString::Printf(TEXT("%s;%s;%s"),*ToolIt.ExecutablePath.FilePath,**ScriptIt,ToolIt.WorkingDirectory.Path.Len() > 0 ? *ToolIt.WorkingDirectory.Path : *ToolIt.ScriptDirectory.Path);
114         Вызывает OutTestCommands.Add(*SctiptCommand)
117     Иначе
119       Вызывает OutBeautifiedNames.Add(*ToolIt.ToolName)
120       Объявляет — const FString ToolCommand = FString::Printf(TEXT("%s;%s;%s"),*ToolIt.ExecutablePath.FilePath,*ToolIt.CommandLineOptions,*ToolIt.WorkingDirectory.Path);
121       Вызывает OutTestCommands.Add(*ToolCommand)
```

<a id="sym-1356650"></a>

## FRunExternalToolTest::RunTest

Source/Runtime/Engine/Private/Tests/ExternalToolTest.cpp, строка 133 · function

```
bool FRunExternalToolTest::RunTest(const FString & Parameters)
```

AST · строки 133–179

```
135 Объявляет — TArray<FString> Commands;
136 Вызывает Parameters.ParseIntoArray(Commands,TEXT(";"),false)
138 Если ( Commands.Num() != 3 )
140   Вызывает UE_LOGF(LogBaseAutomationTests, Error, "ERROR Parsing commands for external tool: %ls",*Parameters)
141   Возвращает false
144 Объявляет — const FString& Executable = Commands[0];
145 Объявляет — const FString& Options = Commands[1];
146 Объявляет — const FString& WorkingDirectory = Commands[2];
149 Объявляет — ExternalProcessHelper::ExternalProcessInfo ProcessInfo;
150 Если (!FPlatformProcess::CreatePipe(ProcessInfo.ReadPipe, ProcessInfo.WritePipe))
152   Возвращает false
156 Записывает в ProcessInfo.ProcessHandle значение FPlatformProcess::CreateProc(*Executable, *Options, true, false, false, NULL, 0, WorkingDirectory.Len() > 0 ? *WorkingDirectory : NULL, ProcessInfo.WritePipe)
167 Если ( ProcessInfo.ProcessHandle.IsValid() )
169   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForProcessToCompleteLatentCommand(ProcessInfo))
171 Иначе
173   Вызывает UE_LOGF(LogBaseAutomationTests, Error, "Failed to launch executable (%ls) for external tool %ls",*Executable, *Parameters)
174   Вызывает FPlatformProcess::ClosePipe(ProcessInfo.ReadPipe, ProcessInfo.WritePipe)
175   Возвращает false
178 Возвращает true
```

<a id="sym-1356651"></a>

## InstancedStaticMeshTests::VerifyCustomDataInvariant

Source/Runtime/Engine/Private/Tests/InstancedStaticMeshTest.cpp, строка 24 · function

```
bool InstancedStaticMeshTests::VerifyCustomDataInvariant(FAutomationTestBase & Test,const UInstancedStaticMeshComponent * ISM,const TCHAR * Context)
```

AST · строки 24–33

```
26 Объявляет — const int32 ExpectedCount = ISM->GetInstanceCount() * ISM->NumCustomDataFloats;
27 Объявляет — const int32 ActualCount = ISM->PerInstanceSMCustomData.Num();
28 Возвращает Test.TestEqual( FString::Printf(TEXT("%s: PerInstanceSMCustomData.Num() should be %d (Instances=%d * NumCustomDataFloats=%d), got %d"), Context, ExpectedCount, ISM->GetInstanceCount(), ISM->NumCustomDataFloats, ActualCount), ActualCount, ExpectedCount)
```

<a id="sym-1356652"></a>

## InstancedStaticMeshTests::SimulateEditorArrayRemove

Source/Runtime/Engine/Private/Tests/InstancedStaticMeshTest.cpp, строка 41 · function

```
void InstancedStaticMeshTests::SimulateEditorArrayRemove(UInstancedStaticMeshComponent * ISM,int32 IndexToRemove)
```

AST · строки 41–63

```
44 Вызывает ISM->PerInstanceSMData.RemoveAt(IndexToRemove)
47 Объявляет — FProperty* PerInstanceSMDataProp = UInstancedStaticMeshComponent::StaticClass()->FindPropertyByName( GET_MEMBER_NAME_CHECKED(UInstancedStaticMeshComponent, PerInstanceSMData));
49 Вызывает check(PerInstanceSMDataProp)
51 Объявляет — TMap<FString, int32> ArrayIndices;
52 Вызывает ArrayIndices.Add(PerInstanceSMDataProp->GetFName().ToString(), IndexToRemove)
54 Объявляет — FPropertyChangedEvent ChangeEvent(PerInstanceSMDataProp, EPropertyChangeType::ArrayRemove);
55 Записывает в ChangeEvent.ObjectIteratorIndex значение 0
56 Вызывает ChangeEvent.SetArrayIndexPerObject(MakeArrayView(&ArrayIndices, 1))
58 Объявляет — FEditPropertyChain PropertyChain;
59 Вызывает PropertyChain.AddHead(PerInstanceSMDataProp)
61 Объявляет — FPropertyChangedChainEvent ChainEvent(PropertyChain, ChangeEvent);
62 Вызывает ISM->PostEditChangeChainProperty(ChainEvent)
```

<a id="sym-1356653"></a>

## InstancedStaticMeshTests::FISMCustomData_PublicRemoveKeepsInvariant::RunTest

Source/Runtime/Engine/Private/Tests/InstancedStaticMeshTest.cpp, строка 78 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FISMCustomData_PublicRemoveKeepsInvariant,TEST_NAME_ROOT".CustomData.PublicRemoveKeepsInvariant",TestFlags)bool InstancedStaticMeshTests::FISMCustomData_PublicRemoveKeepsInvariant::RunTest(const FString & Parameters)
```

AST · строки 78–103

```
80 Объявляет — UInstancedStaticMeshComponent* ISM = NewObject<UInstancedStaticMeshComponent>(GetTransientPackage());
81 Записывает в ISM->NumCustomDataFloats значение 2
83 Вызывает ISM->AddInstance(FTransform::Identity)
84 Вызывает ISM->AddInstance(FTransform::Identity)
85 Вызывает ISM->AddInstance(FTransform::Identity)
87 Вызывает TestEqual(TEXT("Instance count after adds"), ISM->GetInstanceCount(), 3)
88 Вызывает VerifyCustomDataInvariant(*this, ISM, TEXT("After adding 3 instances"))
91 Вызывает ISM->RemoveInstance(1)
93 Вызывает TestEqual(TEXT("Instance count after remove"), ISM->GetInstanceCount(), 2)
94 Вызывает VerifyCustomDataInvariant(*this, ISM, TEXT("After public API removal of middle instance"))
97 Вызывает ISM->AddInstance(FTransform::Identity)
99 Вызывает TestEqual(TEXT("Instance count after re-add"), ISM->GetInstanceCount(), 3)
100 Вызывает VerifyCustomDataInvariant(*this, ISM, TEXT("After re-adding instance"))
102 Возвращает true
```

<a id="sym-1356654"></a>

## InstancedStaticMeshTests::FISMCustomData_EditorRemoveMiddleKeepsInvariant::RunTest

Source/Runtime/Engine/Private/Tests/InstancedStaticMeshTest.cpp, строка 114 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FISMCustomData_EditorRemoveMiddleKeepsInvariant,TEST_NAME_ROOT".CustomData.EditorRemoveMiddleKeepsInvariant",TestFlags)bool InstancedStaticMeshTests::FISMCustomData_EditorRemoveMiddleKeepsInvariant::RunTest(const FString & Parameters)
```

AST · строки 114–135

```
116 Объявляет — UInstancedStaticMeshComponent* ISM = NewObject<UInstancedStaticMeshComponent>(GetTransientPackage());
117 Записывает в ISM->NumCustomDataFloats значение 2
119 Вызывает ISM->AddInstance(FTransform::Identity)
120 Вызывает ISM->AddInstance(FTransform::Identity)
121 Вызывает ISM->AddInstance(FTransform::Identity)
123 Вызывает TestEqual(TEXT("Instance count after adds"), ISM->GetInstanceCount(), 3)
124 Вызывает VerifyCustomDataInvariant(*this, ISM, TEXT("After adding 3 instances"))
128 Вызывает SimulateEditorArrayRemove(ISM, 1)
130 Вызывает TestEqual(TEXT("Instance count after editor remove"), ISM->GetInstanceCount(), 2)
132 Вызывает VerifyCustomDataInvariant(*this, ISM, TEXT("After editor removal of middle instance"))
134 Возвращает true
```

<a id="sym-1356655"></a>

## InstancedStaticMeshTests::FISMCustomData_EditorRemoveLastKeepsInvariant::RunTest

Source/Runtime/Engine/Private/Tests/InstancedStaticMeshTest.cpp, строка 147 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FISMCustomData_EditorRemoveLastKeepsInvariant,TEST_NAME_ROOT".CustomData.EditorRemoveLastKeepsInvariant",TestFlags)bool InstancedStaticMeshTests::FISMCustomData_EditorRemoveLastKeepsInvariant::RunTest(const FString & Parameters)
```

AST · строки 147–169

```
149 Объявляет — UInstancedStaticMeshComponent* ISM = NewObject<UInstancedStaticMeshComponent>(GetTransientPackage());
150 Записывает в ISM->NumCustomDataFloats значение 2
152 Вызывает ISM->AddInstance(FTransform::Identity)
153 Вызывает ISM->AddInstance(FTransform::Identity)
154 Вызывает ISM->AddInstance(FTransform::Identity)
156 Вызывает TestEqual(TEXT("Instance count after adds"), ISM->GetInstanceCount(), 3)
157 Вызывает VerifyCustomDataInvariant(*this, ISM, TEXT("After adding 3 instances"))
162 Вызывает SimulateEditorArrayRemove(ISM, 2)
164 Вызывает TestEqual(TEXT("Instance count after editor remove"), ISM->GetInstanceCount(), 2)
166 Вызывает VerifyCustomDataInvariant(*this, ISM, TEXT("After editor removal of last instance"))
168 Возвращает true
```

<a id="sym-1356656"></a>

## InstancedStaticMeshTests::FISMCustomData_AddAfterEditorRemoveKeepsInvariant::RunTest

Source/Runtime/Engine/Private/Tests/InstancedStaticMeshTest.cpp, строка 183 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FISMCustomData_AddAfterEditorRemoveKeepsInvariant,TEST_NAME_ROOT".CustomData.AddAfterEditorRemoveKeepsInvariant",TestFlags)bool InstancedStaticMeshTests::FISMCustomData_AddAfterEditorRemoveKeepsInvariant::RunTest(const FString & Parameters)
```

AST · строки 183–209

```
185 Объявляет — UInstancedStaticMeshComponent* ISM = NewObject<UInstancedStaticMeshComponent>(GetTransientPackage());
186 Записывает в ISM->NumCustomDataFloats значение 2
189 Вызывает ISM->AddInstance(FTransform::Identity)
190 Вызывает ISM->AddInstance(FTransform::Identity)
191 Вызывает ISM->AddInstance(FTransform::Identity)
193 Вызывает VerifyCustomDataInvariant(*this, ISM, TEXT("After adding 3 instances"))
196 Вызывает SimulateEditorArrayRemove(ISM, 1)
198 Вызывает TestEqual(TEXT("Instance count after editor remove"), ISM->GetInstanceCount(), 2)
199 Вызывает VerifyCustomDataInvariant(*this, ISM, TEXT("After editor removal"))
203 Вызывает ISM->AddInstance(FTransform::Identity)
205 Вызывает TestEqual(TEXT("Instance count after re-add"), ISM->GetInstanceCount(), 3)
206 Вызывает VerifyCustomDataInvariant(*this, ISM, TEXT("After adding instance post-editor-removal"))
208 Возвращает true
```

<a id="sym-1356657"></a>

## InstancedStaticMeshTests::FISMCustomData_MultipleEditorRemovalsKeepInvariant::RunTest

Source/Runtime/Engine/Private/Tests/InstancedStaticMeshTest.cpp, строка 220 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FISMCustomData_MultipleEditorRemovalsKeepInvariant,TEST_NAME_ROOT".CustomData.MultipleEditorRemovalsKeepInvariant",TestFlags)bool InstancedStaticMeshTests::FISMCustomData_MultipleEditorRemovalsKeepInvariant::RunTest(const FString & Parameters)
```

AST · строки 220–246

```
222 Объявляет — UInstancedStaticMeshComponent* ISM = NewObject<UInstancedStaticMeshComponent>(GetTransientPackage());
223 Записывает в ISM->NumCustomDataFloats значение 3
226 Цикл — for (int32 i = 0; i < 5; ++i)
228   Вызывает ISM->AddInstance(FTransform::Identity)
231 Вызывает TestEqual(TEXT("Instance count after adds"), ISM->GetInstanceCount(), 5)
232 Вызывает VerifyCustomDataInvariant(*this, ISM, TEXT("After adding 5 instances"))
235 Цикл — for (int32 i = 4; i >= 2; --i)
237   Вызывает SimulateEditorArrayRemove(ISM, 0)
238   Вызывает TestEqual( *FString::Printf(TEXT("Instance count after removal %d"), 5 - i), ISM->GetInstanceCount(), i)
241   Вызывает VerifyCustomDataInvariant(*this, ISM, *FString::Printf(TEXT("After editor removal %d (remaining: %d)"), 5 - i, i))
245 Возвращает true
```

<a id="sym-1356658"></a>

## FIntSerializationTest::RunTest

Source/Runtime/Engine/Private/Tests/IntSerializationTest.cpp, строка 12 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FIntSerializationTest,"System.Engine.Int Serialization",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FIntSerializationTest::RunTest(const FString & Parameters)
```

AST · строки 12–51

```
17 Объявляет — auto SerializableObject = NewObject<UIntSerialization>();
18 Записывает в SerializableObject->UnsignedInt8Variable значение 255U
19 Записывает в SerializableObject->UnsignedInt16Variable значение 65535U
20 Записывает в SerializableObject->UnsignedInt32Variable значение 4294967295U
21 Записывает в SerializableObject->UnsignedInt64Variable значение 18446744073709551615U
22 Записывает в SerializableObject->SignedInt8Variable значение -128
23 Записывает в SerializableObject->SignedInt16Variable значение -32768
24 Записывает в SerializableObject->SignedInt32Variable значение 2147483647
25 Записывает в SerializableObject->SignedInt64Variable значение 9223372036854775807
30 Объявляет — TArray<uint8> SaveData;
31 Объявляет — FMemoryWriter OutAr(SaveData, true);
32 Вызывает SerializableObject->Serialize(OutAr)
35 Объявляет — FMemoryReader InAr(SaveData, true);
36 Объявляет — auto DeSerializableObject = NewObject<UIntSerialization>();
37 Вызывает DeSerializableObject->Serialize(InAr)
40 Вызывает TestEqual(TEXT("int8 serialised and deserialised incorrectly"), SerializableObject->SignedInt8Variable, DeSerializableObject->SignedInt8Variable)
41 Вызывает TestEqual(TEXT("int16 serialised and deserialised incorrectly"), SerializableObject->SignedInt16Variable, DeSerializableObject->SignedInt16Variable)
42 Вызывает TestEqual(TEXT("int32 serialised and deserialised incorrectly"), SerializableObject->SignedInt32Variable, DeSerializableObject->SignedInt32Variable)
43 Вызывает TestEqual(TEXT("int64 serialised and deserialised incorrectly"), SerializableObject->SignedInt64Variable, DeSerializableObject->SignedInt64Variable)
44 Вызывает TestEqual(TEXT("uint8 serialised and deserialised incorrectly"), SerializableObject->UnsignedInt8Variable, DeSerializableObject->UnsignedInt8Variable)
45 Вызывает TestEqual(TEXT("uint16 serialised and deserialised incorrectly"), SerializableObject->UnsignedInt16Variable, DeSerializableObject->UnsignedInt16Variable)
46 Вызывает TestEqual(TEXT("uint32 serialised and deserialised incorrectly"), SerializableObject->UnsignedInt32Variable, DeSerializableObject->UnsignedInt32Variable)
47 Вызывает TestEqual(TEXT("uint64 serialised and deserialised incorrectly"), SerializableObject->UnsignedInt64Variable, DeSerializableObject->UnsignedInt64Variable)
50 Возвращает true
```

<a id="sym-1356659"></a>

## UTextPropertyTestObject::UTextPropertyTestObject

Source/Runtime/Engine/Private/Tests/Internationalization/TextPropertyTest.cpp, строка 13 · function

```
UTextPropertyTestObject::UTextPropertyTestObject(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer), DefaultedText(LOCTEXT("DefaultedText", "DefaultValue"))
15 Пустое тело функции.
```

<a id="sym-1356660"></a>

## FTextPropertyTest::RunTest

Source/Runtime/Engine/Private/Tests/Internationalization/TextPropertyTest.cpp, строка 22 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTextPropertyTest,"System.Engine.Internationalization.Text Property Test",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FTextPropertyTest::RunTest(const FString & Parameters)
```

AST · строки 22–140

```
24 Объявляет — UClass* const TextPropertyTestObjectClass = UTextPropertyTestObject::StaticClass();
25 Объявляет — FTextProperty* const DefaultedTextProperty = FindFProperty<FTextProperty>(TextPropertyTestObjectClass, "DefaultedText");
26 Объявляет — FTextProperty* const UndefaultedTextProperty = FindFProperty<FTextProperty>(TextPropertyTestObjectClass, "UndefaultedText");
27 Объявляет — const UTextPropertyTestObject* const TextPropertyTestCDO = Cast<UTextPropertyTestObject>( TextPropertyTestObjectClass->GetDefaultObject(false) );
30 Объявляет — UTextPropertyTestObject* NewUObject = NewObject<UTextPropertyTestObject>(GetTransientPackage(), TextPropertyTestObjectClass);
33 Если ((DefaultedTextProperty->Identical(&(NewUObject->DefaultedText), &(TextPropertyTestCDO->DefaultedText), 0) != true) || (UndefaultedTextProperty->Identical(&(NewUObject->UndefaultedText), &(TextPropertyTestCDO->UndefaultedText), 0) != true))
37   Вызывает AddError(TEXT("FTextProperty::Identical failed to return true comparing a newly constructed object and the class default object."))
42 Объявляет — FString ExportedStringValue;
43 Вызывает DefaultedTextProperty->ExportTextItem_Direct(ExportedStringValue, &(NewUObject->DefaultedText), nullptr, nullptr, 0, nullptr)
44 Объявляет — FText ExportedTextValue;
45 Вызывает FTextStringHelper::ReadFromBuffer(*ExportedStringValue, ExportedTextValue)
46 Если (ExportedTextValue.ToString() != NewUObject->DefaultedText.ToString())
48   Вызывает AddError(TEXT("FTextProperty::ExportTextItem failed to provide the display string."))
54 Объявляет — FString ImportedStringValue = "ImportValue";
55 Вызывает DefaultedTextProperty->ImportText_Direct(*ImportedStringValue, &(NewUObject->DefaultedText), nullptr, 0)
56 Объявляет — const FString* const SourceString = FTextInspector::GetSourceString(NewUObject->DefaultedText);
57 Если ( !SourceString || ImportedStringValue != *SourceString )
59   Вызывает AddError(TEXT("FTextProperty::ImportText failed to alter the source string to the provided value."))
66 Объявляет — UTextPropertyTestObject* NewUObject = NewObject<UTextPropertyTestObject>(GetTransientPackage(), TextPropertyTestObjectClass);
68 Записывает в NewUObject->DefaultedText значение LOCTEXT("ModifiedDefaultedText", "Modified DefaultedText Value")
69 Записывает в NewUObject->UndefaultedText значение LOCTEXT("ModifiedUndefaultedText", "Modified UndefaultedText Value")
70 Если ( DefaultedTextProperty->Identical(&(NewUObject->DefaultedText), &(TextPropertyTestCDO->DefaultedText), 0) || UndefaultedTextProperty->Identical(&(NewUObject->UndefaultedText), &(TextPropertyTestCDO->UndefaultedText), 0) )
76   Вызывает AddError(TEXT("FTextProperty::Identical failed to return false comparing a modified object and the class default object."))
81 Объявляет — TArray<uint8> BackingStore;
83 Объявляет — auto SavedObject = NewObject<UTextPropertyTestObject>();
85 Записывает в SavedObject->DefaultedText значение FText::AsLocalizable_Advanced( TEXT("TextPropertyTest"), TEXT("DefaultedText"), TEXT("DefaultValue") )
86 Записывает в SavedObject->UndefaultedText значение LOCTEXT("ModifiedUndefaultedText", "Modified UndefaultedText Value")
87 Объявляет — const FText TransientText = FText::Format( LOCTEXT("TransientTest", "{0}"), LOCTEXT("TransientTestMessage", "Testing Transient serialization detection") );
88 Записывает в SavedObject->TransientText значение TransientText
91 Если ( !( DefaultedTextProperty->Identical(&(SavedObject->DefaultedText), &(TextPropertyTestCDO->DefaultedText), 0) ) )
93   Вызывает AddError(TEXT("FTextProperty::Identical failed to return true comparing an FText with an identical source string to the class default object."))
98 Объявляет — FMemoryWriter MemoryWriter(BackingStore, true);
99 Вызывает SavedObject->Serialize(MemoryWriter)
102 Объявляет — auto LoadedObject = NewObject<UTextPropertyTestObject>();
106 Объявляет — FMemoryReader MemoryReader(BackingStore, true);
107 Вызывает LoadedObject->Serialize(MemoryReader)
111 Если ( !( DefaultedTextProperty->Identical(&(LoadedObject->DefaultedText), &(SavedObject->DefaultedText), 0) ) || !( UndefaultedTextProperty->Identical(&(LoadedObject->UndefaultedText), &(SavedObject->UndefaultedText), 0) ) )
117   Вызывает AddError(TEXT("Saving and loading a serialized object containing FText properties failed to maintain FText values."))
121 Если ( !( DefaultedTextProperty->Identical(&(LoadedObject->DefaultedText), &(TextPropertyTestCDO->DefaultedText), 0) ) )
123   Вызывает AddError(TEXT("FTextProperty::Identical failed to collapse identical source strings into the same namespace and key during serialization."))
127 Объявляет — const FString* const LoadedTransientTextString = FTextInspector::GetSourceString(LoadedObject->TransientText);
128 Объявляет — const FString* const TransientTextString = FTextInspector::GetSourceString(TransientText);
129 Если ( GIsEditor && LoadedTransientTextString && TransientTextString && *(LoadedTransientTextString) != *(TransientTextString) )
131   Вызывает AddError(TEXT("Transient Texts should not exist in the editor."))
133 Иначе
133   Если ( !GIsEditor && LoadedObject->TransientText.ToString() != FText::Format( LOCTEXT("Error_SerializationFailure", "ERR: Transient text cannot be serialized \"{0}\"."), TransientText ).ToString() )
139 Возвращает true
```

<a id="sym-1356661"></a>

## UE::Kismet::Test::Private::VerifySort

Source/Runtime/Engine/Private/Tests/KismetArrayTests.cpp, строка 13 · function

```
void UE::Kismet::Test::Private::VerifySort(const TArray<ElementType> & InArray,const TArray<ElementType> & InExpected,InSortFunc SortFunc,InArgs...ExtraArgs)
```

AST · строки 13–46

```
19 Объявляет — const auto RunTest = [&](const TCHAR* SortType, bool bStableSort, EArraySortOrder SortOrder) { TArray<ElementType> ArrayCopy = InArray; TArray<ElementType> ExpectedCopy = InExpected; if (SortOrder == EArraySortOrder::Descending) { Algo::Reverse(ExpectedCopy); } Invoke(SortFunc, ArrayCopy, bStableSort, SortOrder, ExtraArgs...); const auto ToStringHelper = [](const ElementType& Element) { return LexToString(Element); }; const FString ErrorMessage = FString::Printf( TEXT("Sorted array doesn't match expected array for %s sort. Sorted: %s, Expected: %s."), SortType, *FString::JoinBy(ArrayCopy, TEXT(","), ToStringHelper), *FString::JoinBy(ExpectedCopy, TEXT(","), ToStringHelper)); REQUIRE_MESSAGE(*ErrorMessage, ArrayCopy == ExpectedCopy); };
42 Вызывает RunTest(TEXT("unstable-ascending"), false, EArraySortOrder::Ascending)
43 Вызывает RunTest(TEXT("unstable-descending"), false, EArraySortOrder::Descending)
44 Вызывает RunTest(TEXT("stable-ascending"),true, EArraySortOrder::Ascending)
45 Вызывает RunTest(TEXT("stable-descending"),true, EArraySortOrder::Descending)
```

<a id="sym-1356662"></a>

## UE::Kismet::Test::Private::VerifySort::__anon83d658f90102

Source/Runtime/Engine/Private/Tests/KismetArrayTests.cpp, строка 20 · function

```
UE::Kismet::Test::Private::VerifySort::__anon83d658f90102(const TCHAR* SortType, bool bStableSort, EArraySortOrder SortOrder)
```

Лямбда AST · строки 20–39

```
19 Захват лямбды — [&]
21 Объявляет — TArray<ElementType> ArrayCopy = InArray;
22 Объявляет — TArray<ElementType> ExpectedCopy = InExpected;
23 Если (SortOrder == EArraySortOrder::Descending)
25   Вызывает Algo::Reverse(ExpectedCopy)
28 Вызывает Invoke(SortFunc, ArrayCopy, bStableSort, SortOrder, ExtraArgs...)
30 Объявляет — const auto ToStringHelper = [](const ElementType& Element) { return LexToString(Element); };
32 Объявляет — const FString ErrorMessage = FString::Printf( TEXT("Sorted array doesn't match expected array for %s sort. Sorted: %s, Expected: %s."), SortType, *FString::JoinBy(ArrayCopy, TEXT(","), ToStringHelper), *FString::JoinBy(ExpectedCopy, TEXT(","), ToStringHelper));
38 Вызывает REQUIRE_MESSAGE(*ErrorMessage, ArrayCopy == ExpectedCopy)
```

<a id="sym-1356663"></a>

## UE::Kismet::Test::Private::VerifySort::__anon83d658f90102::__anon83d658f90202

Source/Runtime/Engine/Private/Tests/KismetArrayTests.cpp, строка 30 · function

```
UE::Kismet::Test::Private::VerifySort::__anon83d658f90102::__anon83d658f90202(const ElementType& Element)
```

Лямбда AST · строки 30–30

```
30 Захват лямбды — []
30 Возвращает LexToString(Element)
```

<a id="sym-1356664"></a>

## UE::Kismet::Test::UKismetArrayLibrary::SortStringArray

Source/Runtime/Engine/Private/Tests/KismetArrayTests.cpp, строка 78 · prototype

```
UE::Kismet::Test::UKismetArrayLibrary::SortStringArray(InArray,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1356665"></a>

## UE::Kismet::Test::__anon83d658f90302

Source/Runtime/Engine/Private/Tests/KismetArrayTests.cpp, строка 96 · function

```
UE::Kismet::Test::__anon83d658f90302(TArray<FName>& TargetArray, bool bStableSort, EArraySortOrder SortOrder, bool bLexicalSort)
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — []
97 Вызывает UKismetArrayLibrary::SortNameArray(TargetArray, bStableSort, bLexicalSort, SortOrder)
```

<a id="sym-1356666"></a>

## UE::Kismet::Test::Sort

Source/Runtime/Engine/Private/Tests/KismetArrayTests.cpp, строка 105 · prototype

```
Expected. UE::Kismet::Test::Sort(FNameFastLess{})
```

Комментарий исходника

```
Sorted by comparison index so can't easily hard-code expected array.
```

<a id="sym-1356667"></a>

## UE::Kismet::Test::Private::VerifySort

Source/Runtime/Engine/Private/Tests/KismetArrayTests.cpp, строка 108 · prototype

```
UE::Kismet::Test::Private::VerifySort(InArray,Expected,SortNamesRedirector,bLexicalSort)
```

Реализация для этой записи пока не установлена.

<a id="sym-1356668"></a>

## UE::Kismet::Test::Private::VerifySort

Source/Runtime/Engine/Private/Tests/KismetArrayTests.cpp, строка 114 · prototype

```
UE::Kismet::Test::Private::VerifySort(TArray<FName>{ TEXT("Billy"), TEXT("Carol"), TEXT("Thomas"), TEXT("Riley"), TEXT("Adam") },TArray<FName>{ TEXT("Adam"), TEXT("Billy"), TEXT("Carol"), TEXT("Riley"), TEXT("Thomas") },SortNamesRedirector,bLexicalSort)
```

Реализация для этой записи пока не установлена.

<a id="sym-1356669"></a>

## FThreadSafeAsyncLoadingTest::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests.cpp, строка 24 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FThreadSafeAsyncLoadingTest,TEXT (TEST_NAME_ROOT".ThreadSafeAsyncLoadingTest"),EAutomationTestFlags::ClientContext|EAutomationTestFlags::EngineFilter)bool FThreadSafeAsyncLoadingTest::RunTest(const FString & Parameters)
```

AST · строки 24–66

```
27 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(FName("AssetRegistry")).Get();
28 Вызывает AssetRegistry.WaitForCompletion()
31 Объявляет — constexpr int32 MaxPackageCount = 5000;
33 Объявляет — TSet<FName> UniquePackages;
34 Вызывает AssetRegistry.EnumerateAllAssets( [&UniquePackages](const FAssetData& AssetData) { if (UniquePackages.Num() < MaxPackageCount) { if (LoadingTestsUtils::IsAssetSuitableForTests(AssetData)) { UniquePackages.FindOrAdd(AssetData.PackageName); } return true; } return false; }, UE::AssetRegistry::EEnumerateAssetsFlags::OnlyOnDiskAssets )
52 Объявляет — TArray<FName> PackagesToLoad(UniquePackages.Array());
53 Объявляет — TArray<int32> RequestIDs;
54 Вызывает RequestIDs.SetNum(PackagesToLoad.Num())
56 Вызывает ParallelFor(PackagesToLoad.Num(), [&PackagesToLoad, &RequestIDs](int32 Index) { RequestIDs[Index] = LoadPackageAsync(PackagesToLoad[Index].ToString()); } )
63 Вызывает FlushAsyncLoading(RequestIDs)
65 Возвращает true
```

<a id="sym-1356670"></a>

## FThreadSafeAsyncLoadingTest::RunTest::__anona70f72760102

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests.cpp, строка 36 · function

```
FThreadSafeAsyncLoadingTest::RunTest::__anona70f72760102(const FAssetData& AssetData)
```

Лямбда AST · строки 36–48

```
35 Захват лямбды — [&UniquePackages]
37 Если (UniquePackages.Num() < MaxPackageCount)
39   Если (LoadingTestsUtils::IsAssetSuitableForTests(AssetData))
41     Вызывает UniquePackages.FindOrAdd(AssetData.PackageName)
44   Возвращает true
47 Возвращает false
```

<a id="sym-1356671"></a>

## FThreadSafeAsyncLoadingTest::RunTest::__anona70f72760202

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests.cpp, строка 58 · function

```
FThreadSafeAsyncLoadingTest::RunTest::__anona70f72760202(int32 Index)
```

Лямбда AST · строки 58–60

```
57 Захват лямбды — [&PackagesToLoad, &RequestIDs]
59 Записывает в RequestIDs[Index] значение LoadPackageAsync(PackagesToLoad[Index].ToString())
```

<a id="sym-1356672"></a>

## FAsyncLoadingTestInvalidateExportDuringPreload::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests.cpp, строка 72 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAsyncLoadingTestInvalidateExportDuringPreload,TEXT (TEST_NAME_ROOT".InvalidateExportDuringPreload"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FAsyncLoadingTestInvalidateExportDuringPreload::RunTest(const FString & Parameters)
```

AST · строки 72–118

```
74 Объявляет — auto VerifyLoad = [this](FLoadingTestsScope& LoadingTestScope, bool bExpectToFindObject) { UPackage* Package = LoadPackage(nullptr, LoadingTestScope.PackagePath1, LOAD_None); TestTrue(TEXT("The package should load successfully"), Package != nullptr); // Exclude garbage objects as the GC won't have run yet but invalidated objects shdould be marked as garbage by this point UAsyncLoadingTests_Shared* Object1 = FindObjectFast<UAsyncLoadingTests_Shared>(Package, LoadingTestScope.ObjectName, EFindObjectFlags::ExactClass, EObjectFlags::RF_MirroredGarbage); if (bExpectToFindObject) { TestTrue(TEXT("The object should have been loaded"), Object1 != nullptr); } else { TestTrue(TEXT("The object should not have been loaded"), Object1 == nullptr); } };
92 Объявляет — FLoadingTestsScope LoadingTestScope(this);
95 Вызывает VerifyLoad(LoadingTestScope, true /*bExpectToFindObject*/)
99 Объявляет — FLoadingTestsScope LoadingTestScope(this);
101 Вызывает UAsyncLoadingTests_Shared::OnSerialize.BindLambda( [this](FArchive& Ar, UAsyncLoadingTests_Shared* Object) { if (Ar.IsLoading()) { if (FLinkerLoad* Linker = Object->GetLinker()) { Object->MarkAsGarbage(); Linker->InvalidateExport(Object, true /*bHidesGarbageObjects*/); } } } )
115 Вызывает VerifyLoad(LoadingTestScope, false /*bExpectToFindObject*/)
117 Возвращает true
```

<a id="sym-1356673"></a>

## FAsyncLoadingTestInvalidateExportDuringPreload::RunTest::__anona70f72760302

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests.cpp, строка 75 · function

```
FAsyncLoadingTestInvalidateExportDuringPreload::RunTest::__anona70f72760302(FLoadingTestsScope& LoadingTestScope, bool bExpectToFindObject)
```

Лямбда AST · строки 75–89

```
74 Захват лямбды — [this]
76 Объявляет — UPackage* Package = LoadPackage(nullptr, LoadingTestScope.PackagePath1, LOAD_None);
77 Вызывает TestTrue(TEXT("The package should load successfully"), Package != nullptr)
80 Объявляет — UAsyncLoadingTests_Shared* Object1 = FindObjectFast<UAsyncLoadingTests_Shared>(Package, LoadingTestScope.ObjectName, EFindObjectFlags::ExactClass, EObjectFlags::RF_MirroredGarbage);
81 Если (bExpectToFindObject)
83   Вызывает TestTrue(TEXT("The object should have been loaded"), Object1 != nullptr)
85 Иначе
87   Вызывает TestTrue(TEXT("The object should not have been loaded"), Object1 == nullptr)
```

<a id="sym-1356674"></a>

## FAsyncLoadingTestInvalidateExportDuringPreload::RunTest::__anona70f72760402

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests.cpp, строка 103 · function

```
FAsyncLoadingTestInvalidateExportDuringPreload::RunTest::__anona70f72760402(FArchive& Ar, UAsyncLoadingTests_Shared* Object)
```

Лямбда AST · строки 103–112

```
102 Захват лямбды — [this]
104 Если (Ar.IsLoading())
106   Если (FLinkerLoad* Linker = Object->GetLinker())
108     Вызывает Object->MarkAsGarbage()
109     Вызывает Linker->InvalidateExport(Object, true /*bHidesGarbageObjects*/)
```

<a id="sym-1356675"></a>

## FAsyncLoadingTestFailedImportPropagation::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests.cpp, строка 124 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAsyncLoadingTestFailedImportPropagation,TEXT (TEST_NAME_ROOT".FailedImportPropagation"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FAsyncLoadingTestFailedImportPropagation::RunTest(const FString & Parameters)
```

Текст тела в диапазоне Ctags · строки 124–243

```
126 Строка реализации — class FMockPackageStoreBackend final : public IPackageStoreBackend
128 Строка реализации — public:
129 Строка реализации — virtual EPackageLoader GetSupportedLoaders() override { return EPackageLoader::Zen | EPackageLoader::LinkerLoad; }
130 Строка реализации — virtual void OnMounted(TSharedRef<const FPackageStoreBackendContext> Context) override {}
131 Строка реализации — virtual void BeginRead() override {}
132 Строка реализации — virtual void EndRead() override {}
133 Строка реализации — virtual bool GetPackageRedirectInfo(FPackageId PackageId, FName& OutSourcePackageName, FPackageId& OutRedirectedToPackageId) override { return false; }
135 Строка реализации — FMockPackageStoreBackend(const FLoadingTestsScope& LoadingTestScope)
137 Строка реализации — const FPackageId PackageId1 = FPackageId::FromName(FName(LoadingTestScope.PackagePath1));
138 Строка реализации — const FPackageId PackageId2 = FPackageId::FromName(FName(LoadingTestScope.PackagePath2));
139 Строка реализации — const FPackageId PackageId3 = FPackageId::FromName(FName(LoadingTestScope.PackagePath3));
141 Строка реализации — PackageImportPackageIds.Add(PackageId1, { PackageId2, PackageId3 });
142 Строка реализации — PackageImportPackageIds.Add(PackageId2, { PackageId3 });
143 Строка реализации — PackageImportPackageIds.Add(PackageId3, { });
145 Строка реализации — Entries.Add(PackageId1,
147 Директива препроцессора — #if WITH_EDITORONLY_DATA
148 Строка реализации — .LinkerLoadCaseCorrectedPackageName = LoadingTestScope.PackagePath1,
149 Директива препроцессора — #endif
150 Строка реализации — .PackageExtension = EPackageExtension::Asset,
151 Строка реализации — .LoaderType = EPackageLoader::LinkerLoad,
152 Строка реализации — .ImportedPackageIds = *PackageImportPackageIds.Find(PackageId1)
153 Строка реализации — });
154 Строка реализации — Entries.Add(PackageId2,
156 Директива препроцессора — #if WITH_EDITORONLY_DATA
157 Строка реализации — .LinkerLoadCaseCorrectedPackageName = LoadingTestScope.PackagePath2,
158 Директива препроцессора — #endif
159 Строка реализации — .PackageExtension = EPackageExtension::Asset,
160 Строка реализации — .LoaderType = EPackageLoader::LinkerLoad,
161 Строка реализации — .ImportedPackageIds = *PackageImportPackageIds.Find(PackageId2)
162 Строка реализации — });
163 Строка реализации — Entries.Add(PackageId3,
165 Директива препроцессора — #if WITH_EDITORONLY_DATA
166 Строка реализации — .LinkerLoadCaseCorrectedPackageName = LoadingTestScope.PackagePath3,
167 Директива препроцессора — #endif
168 Строка реализации — .PackageExtension = EPackageExtension::Asset,
169 Строка реализации — .LoaderType = EPackageLoader::LinkerLoad,
170 Строка реализации — .ImportedPackageIds = *PackageImportPackageIds.Find(PackageId3)
171 Строка реализации — });
174 Строка реализации — virtual EPackageStoreEntryStatus GetPackageStoreEntry(FPackageId PackageId, FName PackageName, FPackageStoreEntry& OutPackageStoreEntry) override
176 Условие в исходнике — if (FPackageStoreEntry* Entry = Entries.Find(PackageId))
178 Строка реализации — OutPackageStoreEntry = *Entry;
180 Условие в исходнике — if (NotInstalledPackages.Contains(PackageId))
182 Возвращает — return EPackageStoreEntryStatus::NotInstalled;
185 Возвращает — return EPackageStoreEntryStatus::Ok;
187 Возвращает — return EPackageStoreEntryStatus::Missing;
190 Строка реализации — void MarkPackageAsNotInstalled(const FPackageId PackageId)
192 Строка реализации — NotInstalledPackages.Add(PackageId);
195 Строка реализации — void MarkPackageAsAvailable(const FPackageId PackageId)
197 Строка реализации — NotInstalledPackages.Remove(PackageId);
199 Строка реализации — private:
200 Строка реализации — TSet<FPackageId> NotInstalledPackages;
201 Строка реализации — TMap<FPackageId, TArray<FPackageId>> PackageImportPackageIds;
202 Строка реализации — TMap<FPackageId, FPackageStoreEntry> Entries;
206 Строка реализации — auto MutateObjects =
207 Строка реализации — [](FLoadingTestsScope& Scope)
209 Строка реализации — Scope.Object1->HardReference = Scope.Object2;
210 Строка реализации — Scope.Object2->HardReference = Scope.Object3;
213 Строка реализации — FLoadingTestsScope LoadingTestScope(this, MutateObjects);
214 Строка реализации — const FPackageId PackageId3 = FPackageId::FromName(FName(LoadingTestScope.PackagePath3));
216 Строка реализации — TSharedPtr<FMockPackageStoreBackend> MockBackend = MakeShared<FMockPackageStoreBackend>(LoadingTestScope);
217 Строка реализации — FPackageStore::Get().Mount(MockBackend.ToSharedRef(), INT_MAX /*Priority*/);
219 Строка реализации — TArray<const TCHAR*> PathsToLoad = { LoadingTestScope.PackagePath3, LoadingTestScope.PackagePath2, LoadingTestScope.PackagePath1 };
221 Строка реализации — MockBackend->MarkPackageAsNotInstalled(PackageId3);
224 Строка реализации — AddExpectedMessage(TEXT("will not be loaded due to the NotInstalled imported package"), EAutomationExpectedErrorFlags::Contains, 2 /*Occurrences*/);
227 Цикл — for (const TCHAR* PackagePath : PathsToLoad)
229 Строка реализации — TestTrue(TEXT("Package with a failed transitive import should not have loaded"), LoadPackage(nullptr, PackagePath, LOAD_None) == nullptr);
230 Строка реализации — TestTrue(TEXT("Package1 should not have been loaded"), FindPackage(nullptr, LoadingTestScope.PackagePath1) == nullptr);
231 Строка реализации — TestTrue(TEXT("Package2 should not have been loaded"), FindPackage(nullptr, LoadingTestScope.PackagePath2) == nullptr);
232 Строка реализации — TestTrue(TEXT("Package3 should not have been loaded"), FindPackage(nullptr, LoadingTestScope.PackagePath3) == nullptr);
235 Строка реализации — MockBackend->MarkPackageAsAvailable(PackageId3);
238 Строка реализации — TestTrue(TEXT("Package1 is expected to be loaded"), LoadPackage(nullptr, LoadingTestScope.PackagePath1, LOAD_None) != nullptr);
239 Строка реализации — TestTrue(TEXT("Package2 is expected to be implicitly loaded by Package1"), FindPackage(nullptr, LoadingTestScope.PackagePath2) != nullptr);
240 Строка реализации — TestTrue(TEXT("Package3 is expected to be implicitly loaded by Package2"), FindPackage(nullptr, LoadingTestScope.PackagePath3) != nullptr);
242 Возвращает — return true;
```

<a id="sym-1356676"></a>

## FAsyncLoadingTestFailedImportPropagation::RunTest::FMockPackageStoreBackend::GetSupportedLoaders

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests.cpp, строка 129 · function

```
EPackageLoader FAsyncLoadingTestFailedImportPropagation::RunTest::FMockPackageStoreBackend::GetSupportedLoaders()
```

AST · строки 129–129

```
129 Возвращает EPackageLoader::Zen | EPackageLoader::LinkerLoad
```

<a id="sym-1356677"></a>

## FAsyncLoadingTestFailedImportPropagation::RunTest::FMockPackageStoreBackend::OnMounted

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests.cpp, строка 130 · function

```
void FAsyncLoadingTestFailedImportPropagation::RunTest::FMockPackageStoreBackend::OnMounted(TSharedRef<const FPackageStoreBackendContext> Context)
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-1356678"></a>

## FAsyncLoadingTestFailedImportPropagation::RunTest::FMockPackageStoreBackend::BeginRead

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests.cpp, строка 131 · function

```
void FAsyncLoadingTestFailedImportPropagation::RunTest::FMockPackageStoreBackend::BeginRead()
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-1356679"></a>

## FAsyncLoadingTestFailedImportPropagation::RunTest::FMockPackageStoreBackend::EndRead

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests.cpp, строка 132 · function

```
void FAsyncLoadingTestFailedImportPropagation::RunTest::FMockPackageStoreBackend::EndRead()
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-1356680"></a>

## FAsyncLoadingTestFailedImportPropagation::RunTest::FMockPackageStoreBackend::GetPackageRedirectInfo

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests.cpp, строка 133 · function

```
bool FAsyncLoadingTestFailedImportPropagation::RunTest::FMockPackageStoreBackend::GetPackageRedirectInfo(FPackageId PackageId,FName & OutSourcePackageName,FPackageId & OutRedirectedToPackageId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 133–133

```
133 Возвращает false
```

<a id="sym-1356681"></a>

## FAsyncLoadingTestFailedImportPropagation::RunTest::FMockPackageStoreBackend::FMockPackageStoreBackend

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests.cpp, строка 135 · function

```
FAsyncLoadingTestFailedImportPropagation::RunTest::FMockPackageStoreBackend::FMockPackageStoreBackend(const FLoadingTestsScope & LoadingTestScope)
```

Текст тела в диапазоне Ctags · строки 135–172

```
137 Строка реализации — const FPackageId PackageId1 = FPackageId::FromName(FName(LoadingTestScope.PackagePath1));
138 Строка реализации — const FPackageId PackageId2 = FPackageId::FromName(FName(LoadingTestScope.PackagePath2));
139 Строка реализации — const FPackageId PackageId3 = FPackageId::FromName(FName(LoadingTestScope.PackagePath3));
141 Строка реализации — PackageImportPackageIds.Add(PackageId1, { PackageId2, PackageId3 });
142 Строка реализации — PackageImportPackageIds.Add(PackageId2, { PackageId3 });
143 Строка реализации — PackageImportPackageIds.Add(PackageId3, { });
145 Строка реализации — Entries.Add(PackageId1,
147 Директива препроцессора — #if WITH_EDITORONLY_DATA
148 Строка реализации — .LinkerLoadCaseCorrectedPackageName = LoadingTestScope.PackagePath1,
149 Директива препроцессора — #endif
150 Строка реализации — .PackageExtension = EPackageExtension::Asset,
151 Строка реализации — .LoaderType = EPackageLoader::LinkerLoad,
152 Строка реализации — .ImportedPackageIds = *PackageImportPackageIds.Find(PackageId1)
153 Строка реализации — });
154 Строка реализации — Entries.Add(PackageId2,
156 Директива препроцессора — #if WITH_EDITORONLY_DATA
157 Строка реализации — .LinkerLoadCaseCorrectedPackageName = LoadingTestScope.PackagePath2,
158 Директива препроцессора — #endif
159 Строка реализации — .PackageExtension = EPackageExtension::Asset,
160 Строка реализации — .LoaderType = EPackageLoader::LinkerLoad,
161 Строка реализации — .ImportedPackageIds = *PackageImportPackageIds.Find(PackageId2)
162 Строка реализации — });
163 Строка реализации — Entries.Add(PackageId3,
165 Директива препроцессора — #if WITH_EDITORONLY_DATA
166 Строка реализации — .LinkerLoadCaseCorrectedPackageName = LoadingTestScope.PackagePath3,
167 Директива препроцессора — #endif
168 Строка реализации — .PackageExtension = EPackageExtension::Asset,
169 Строка реализации — .LoaderType = EPackageLoader::LinkerLoad,
170 Строка реализации — .ImportedPackageIds = *PackageImportPackageIds.Find(PackageId3)
171 Строка реализации — });
```

<a id="sym-1356682"></a>

## FAsyncLoadingTestFailedImportPropagation::RunTest::FMockPackageStoreBackend::GetPackageStoreEntry

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests.cpp, строка 174 · function

```
EPackageStoreEntryStatus FAsyncLoadingTestFailedImportPropagation::RunTest::FMockPackageStoreBackend::GetPackageStoreEntry(FPackageId PackageId,FName PackageName,FPackageStoreEntry & OutPackageStoreEntry)
```

AST · строки 174–188

```
176 Если (FPackageStoreEntry* Entry = Entries.Find(PackageId))
178   Записывает в OutPackageStoreEntry значение *Entry
180   Если (NotInstalledPackages.Contains(PackageId))
182     Возвращает EPackageStoreEntryStatus::NotInstalled
185   Возвращает EPackageStoreEntryStatus::Ok
187 Возвращает EPackageStoreEntryStatus::Missing
```

<a id="sym-1356683"></a>

## FAsyncLoadingTestFailedImportPropagation::RunTest::FMockPackageStoreBackend::MarkPackageAsNotInstalled

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests.cpp, строка 190 · function

```
void FAsyncLoadingTestFailedImportPropagation::RunTest::FMockPackageStoreBackend::MarkPackageAsNotInstalled(const FPackageId PackageId)
```

Передаёт управление NotInstalledPackages.Add с аргументами PackageId. Сам вызов записан как отдельная инструкция.

AST · строки 190–193

```
192 Вызывает NotInstalledPackages.Add(PackageId)
```

<a id="sym-1356684"></a>

## FAsyncLoadingTestFailedImportPropagation::RunTest::FMockPackageStoreBackend::MarkPackageAsAvailable

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests.cpp, строка 195 · function

```
void FAsyncLoadingTestFailedImportPropagation::RunTest::FMockPackageStoreBackend::MarkPackageAsAvailable(const FPackageId PackageId)
```

Передаёт управление NotInstalledPackages.Remove с аргументами PackageId. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает NotInstalledPackages.Remove(PackageId)
```

<a id="sym-1356685"></a>

## FAsyncLoadingTestFailedImportPropagation::RunTest::__anona70f72760502

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests.cpp, строка 208 · function

```
FAsyncLoadingTestFailedImportPropagation::RunTest::__anona70f72760502(FLoadingTestsScope& Scope)
```

Лямбда AST · строки 208–211

```
207 Захват лямбды — []
209 Записывает в Scope.Object1->HardReference значение Scope.Object2
210 Записывает в Scope.Object2->HardReference значение Scope.Object3
```

<a id="sym-1356686"></a>

## FClassRedirectScope::FClassRedirectScope

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_ConvertFromType.cpp, строка 17 · function

```
FClassRedirectScope::FClassRedirectScope(UClass * OldClass,UClass * NewClass)
```

AST · строки 17–21

```
19 Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Class, OldClass->GetName(), NewClass->GetName())
20 Вызывает check(FCoreRedirects::AddRedirectList(Redirects, TEXT("Tests")))
```

<a id="sym-1356687"></a>

## FClassRedirectScope::~FClassRedirectScope

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_ConvertFromType.cpp, строка 23 · function

```
FClassRedirectScope::~FClassRedirectScope()
```

AST · строки 23–26

```
25 Вызывает check(FCoreRedirects::RemoveRedirectList(Redirects, TEXT("Tests")))
```

<a id="sym-1356688"></a>

## FConvertFromType_SoftToHard::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_ConvertFromType.cpp, строка 33 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FConvertFromType_SoftToHard,TEXT ("System.Engine.Loading.ConvertFromType_SoftToHard"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FConvertFromType_SoftToHard::RunTest(const FString & Parameters)
```

AST · строки 33–127

```
36 Вызывает FlushAsyncLoading()
38 Объявляет — constexpr const TCHAR* ObjectName = TEXT("TestObject");
39 Объявляет — constexpr const TCHAR* PackagePath1 = TEXT("/Engine/TestConvertFromType_SoftToHard1");
40 Объявляет — constexpr const TCHAR* ObjectPath1 = TEXT("/Engine/TestConvertFromType_SoftToHard1.TestObject");
41 Объявляет — constexpr const TCHAR* PackagePath2 = TEXT("/Engine/TestConvertFromType_SoftToHard2");
42 Объявляет — constexpr const TCHAR* ObjectPath2 = TEXT("/Engine/TestConvertFromType_SoftToHard2.TestObject");
46 Объявляет — UPackage* Package1 = CreatePackage(PackagePath1);
47 Объявляет — UAsyncLoadingTests_ConvertFromType_V1* Object1 = NewObject<UAsyncLoadingTests_ConvertFromType_V1>(Package1, ObjectName, RF_Public | RF_Standalone);
49 Объявляет — UPackage* Package2 = CreatePackage(PackagePath2);
50 Объявляет — UAsyncLoadingTests_ConvertFromType_V1* Object2 = NewObject<UAsyncLoadingTests_ConvertFromType_V1>(Package2, ObjectName, RF_Public | RF_Standalone);
53 Записывает в Object1->Reference значение Object2
56 Вызывает Package1->MarkAsFullyLoaded()
57 Вызывает Package2->MarkAsFullyLoaded()
60 Вызывает check(UPackage::SavePackage(Package1, nullptr, *FPackageName::LongPackageNameToFilename(PackagePath1, FPackageName::GetAssetPackageExtension()), FSavePackageArgs()))
61 Вызывает check(UPackage::SavePackage(Package2, nullptr, *FPackageName::LongPackageNameToFilename(PackagePath2, FPackageName::GetAssetPackageExtension()), FSavePackageArgs()))
64 Вызывает Object1->ClearFlags(RF_Standalone)
65 Вызывает Object2->ClearFlags(RF_Standalone)
68 Вызывает check(FindObject<UAsyncLoadingTests_ConvertFromType_V1>(nullptr, ObjectPath1) != nullptr)
69 Вызывает check(FindObject<UPackage>(nullptr, PackagePath1) != nullptr)
70 Вызывает check(FindObject<UAsyncLoadingTests_ConvertFromType_V1>(nullptr, ObjectPath2) != nullptr)
71 Вызывает check(FindObject<UPackage>(nullptr, PackagePath2) != nullptr)
73 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
75 Вызывает check(FindObject<UAsyncLoadingTests_ConvertFromType_V1>(nullptr, ObjectPath1) == nullptr)
76 Вызывает check(FindObject<UPackage>(nullptr, PackagePath1) == nullptr)
77 Вызывает check(FindObject<UAsyncLoadingTests_ConvertFromType_V1>(nullptr, ObjectPath2) == nullptr)
78 Вызывает check(FindObject<UPackage>(nullptr, PackagePath2) == nullptr)
84 Объявляет — FClassRedirectScope RedirectScope(UAsyncLoadingTests_ConvertFromType_V1::StaticClass(), UAsyncLoadingTests_ConvertFromType_V2::StaticClass());
86 Объявляет — UPackage* LoadedPackage = nullptr;
87 Объявляет — UAsyncLoadingTests_ConvertFromType_V2* LoadedObject = nullptr;
88 Объявляет — int32 RequestID = LoadPackageAsync(PackagePath1, FLoadPackageAsyncDelegate::CreateLambda( [&LoadedPackage, &LoadedObject, &ObjectName](const FName& InPackageName, UPackage* InLoadedPackage, EAsyncLoadingResult::Type InResult) { LoadedPackage = InLoadedPackage; LoadedObject = FindObject<UAsyncLoadingTests_ConvertFromType_V2>(LoadedPackage, ObjectName); } ));
96 Вызывает FlushAsyncLoading(RequestID)
98 Вызывает TestTrue(TEXT("The object should have been properly loaded"), LoadedObject != nullptr)
99 Если (LoadedObject)
101   Вызывает TestTrue(TEXT("The hard-ref should now point to the object inside the second package"), LoadedObject->Reference.Get() != nullptr)
102   Вызывает TestTrue(TEXT("The hard-ref should now point to the object inside the second package"), LoadedObject->Reference->GetPathName() == ObjectPath2)
109 Вызывает check(FindObject<UAsyncLoadingTests_ConvertFromType_V2>(nullptr, ObjectPath1) != nullptr)
110 Вызывает check(FindObject<UPackage>(nullptr, PackagePath1) != nullptr)
111 Вызывает check(FindObject<UAsyncLoadingTests_ConvertFromType_V2>(nullptr, ObjectPath2) != nullptr)
112 Вызывает check(FindObject<UPackage>(nullptr, PackagePath2) != nullptr)
115 Вызывает FindObject<UAsyncLoadingTests_ConvertFromType_V2>(nullptr, ObjectPath1)->ClearFlags(RF_Standalone)
116 Вызывает FindObject<UAsyncLoadingTests_ConvertFromType_V2>(nullptr, ObjectPath2)->ClearFlags(RF_Standalone)
118 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
120 Вызывает check(FindObject<UAsyncLoadingTests_ConvertFromType_V2>(nullptr, ObjectPath1) == nullptr)
121 Вызывает check(FindObject<UPackage>(nullptr, PackagePath1) == nullptr)
122 Вызывает check(FindObject<UAsyncLoadingTests_ConvertFromType_V2>(nullptr, ObjectPath2) == nullptr)
123 Вызывает check(FindObject<UPackage>(nullptr, PackagePath2) == nullptr)
126 Возвращает true
```

<a id="sym-1356689"></a>

## FConvertFromType_SoftToHard::RunTest::__anonf9a8c5cc0102

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_ConvertFromType.cpp, строка 91 · function

```
FConvertFromType_SoftToHard::RunTest::__anonf9a8c5cc0102(const FName& InPackageName, UPackage* InLoadedPackage, EAsyncLoadingResult::Type InResult)
```

Лямбда AST · строки 91–94

```
90 Захват лямбды — [&LoadedPackage, &LoadedObject, &ObjectName]
92 Записывает в LoadedPackage значение InLoadedPackage
93 Записывает в LoadedObject значение FindObject<UAsyncLoadingTests_ConvertFromType_V2>(LoadedPackage, ObjectName)
```

<a id="sym-1356690"></a>

## FLoadingTests_ExternalReadDependencies::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_ExternalReadDependencies.cpp, строка 14 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FLoadingTests_ExternalReadDependencies,TEXT ("System.Engine.Loading.ExternalReadDependencies"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_ExternalReadDependencies::RunTest(const FString & Parameters)
```

AST · строки 14–42

```
16 Объявляет — FLoadingTestsScope LoadingTestScope(this);
18 Объявляет — std::atomic<int32> NumExternalReads = 0;
19 Вызывает UAsyncLoadingTests_Shared::OnSerialize.BindLambda( [this, &NumExternalReads](FArchive& Ar, UAsyncLoadingTests_Shared* Object) { FExternalReadCallback ExternalReadCallback = [&NumExternalReads](double RemainingTime) { NumExternalReads++; return true; }; Ar.AttachExternalReadDependency(ExternalReadCallback); } )
34 Объявляет — int32 RequestId = LoadPackageAsync(FLoadingTestsScope::PackagePath1);
37 Вызывает FlushAsyncLoading(RequestId)
39 Вызывает TestTrue("ExternalReadDependency callbacks should have been called", NumExternalReads != 0)
41 Возвращает true
```

<a id="sym-1356691"></a>

## FLoadingTests_ExternalReadDependencies::RunTest::__anon3ce67b7b0102

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_ExternalReadDependencies.cpp, строка 21 · function

```
FLoadingTests_ExternalReadDependencies::RunTest::__anon3ce67b7b0102(FArchive& Ar, UAsyncLoadingTests_Shared* Object)
```

Лямбда AST · строки 21–30

```
20 Захват лямбды — [this, &NumExternalReads]
22 Объявляет — FExternalReadCallback ExternalReadCallback = [&NumExternalReads](double RemainingTime) { NumExternalReads++; return true; };
29 Вызывает Ar.AttachExternalReadDependency(ExternalReadCallback)
```

<a id="sym-1356692"></a>

## FLoadingTests_ExternalReadDependencies::RunTest::__anon3ce67b7b0102::__anon3ce67b7b0202

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_ExternalReadDependencies.cpp, строка 24 · function

```
FLoadingTests_ExternalReadDependencies::RunTest::__anon3ce67b7b0102::__anon3ce67b7b0202(double RemainingTime)
```

Лямбда AST · строки 24–27

```
23 Захват лямбды — [&NumExternalReads]
25 Операция — NumExternalReads++
26 Возвращает true
```

<a id="sym-1356693"></a>

## FLoadingTests_Flush_InvalidFromWorker::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 27 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FLoadingTests_Flush_InvalidFromWorker,FLoadingTests_Flush_Base,TEXT ("System.Engine.Loading.Flush.InvalidFromWorker"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_Flush_InvalidFromWorker::RunTest(const FString & Parameters)
```

AST · строки 27–51

```
29 Вызывает AddExpectedError(TEXT("is unable to FlushAsyncLoading from the current thread"), EAutomationExpectedErrorFlags::Contains)
30 Вызывает AddExpectedError(TEXT("[Callstack]"), EAutomationExpectedErrorFlags::Contains, 0 /* At least 1 occurrence */)
32 Объявляет — FLoadingTestsScope LoadingTestScope(this);
34 Вызывает UAsyncLoadingTests_Shared::OnSerialize.BindLambda( [this](FArchive& Ar, UAsyncLoadingTests_Shared* Object) { if (Ar.IsLoading()) { // Use event instead of waiting on the task to prevent retraction as we really want that task // to execute on a worker thread instead of being retracted in the serialize thread. UE::FManualResetEvent Event; UE::Tasks::Launch(TEXT("FlushAsyncLoading"), [&Event]() { FlushAsyncLoading(); Event.Notify(); }); Event.Wait(); } } )
48 Вызывает LoadingTestScope.LoadObjects()
50 Возвращает true
```

<a id="sym-1356694"></a>

## FLoadingTests_Flush_InvalidFromWorker::RunTest::__anon3626168f0102

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 36 · function

```
FLoadingTests_Flush_InvalidFromWorker::RunTest::__anon3626168f0102(FArchive& Ar, UAsyncLoadingTests_Shared* Object)
```

Лямбда AST · строки 36–45

```
35 Захват лямбды — [this]
37 Если (Ar.IsLoading())
41   Объявляет — UE::FManualResetEvent Event;
42   Вызывает UE::Tasks::Launch(TEXT("FlushAsyncLoading"), [&Event]() { FlushAsyncLoading(); Event.Notify(); })
43   Вызывает Event.Wait()
```

<a id="sym-1356695"></a>

## FLoadingTests_Flush_InvalidFromWorker::RunTest::__anon3626168f0102::__anon3626168f0202

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 42 · function

```
FLoadingTests_Flush_InvalidFromWorker::RunTest::__anon3626168f0102::__anon3626168f0202()
```

Лямбда AST · строки 42–42

```
42 Захват лямбды — [&Event]
42 Вызывает FlushAsyncLoading()
42 Вызывает Event.Notify()
```

<a id="sym-1356696"></a>

## FLoadingTests_Flush_ValidFromCallback::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 59 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FLoadingTests_Flush_ValidFromCallback,FLoadingTests_Flush_Base,TEXT ("System.Engine.Loading.Flush.ValidFromCallback"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_Flush_ValidFromCallback::RunTest(const FString & Parameters)
```

AST · строки 59–67

```
61 Объявляет — FLoadingTestsScope LoadingTestScope(this);
63 Вызывает LoadPackageAsync(FLoadingTestsScope::PackagePath1, FLoadPackageAsyncDelegate::CreateLambda([](const FName&, UPackage*, EAsyncLoadingResult::Type) { FlushAsyncLoading(); }))
66 Возвращает true
```

<a id="sym-1356697"></a>

## FLoadingTests_Flush_ValidFromCallback::RunTest::__anon3626168f0302

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 64 · function

```
FLoadingTests_Flush_ValidFromCallback::RunTest::__anon3626168f0302(const FName&, UPackage*, EAsyncLoadingResult::Type)
```

Лямбда AST · строки 64–64

```
64 Захват лямбды — []
64 Вызывает FlushAsyncLoading()
```

<a id="sym-1356698"></a>

## FLoadingTests_Flush_LoadOrder_LoadFromPostLoad::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 75 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FLoadingTests_Flush_LoadOrder_LoadFromPostLoad,FLoadingTests_Flush_Base,TEXT ("System.Engine.Loading.Flush.LoadOrder_LoadFromPostLoad"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_Flush_LoadOrder_LoadFromPostLoad::RunTest(const FString & Parameters)
```

AST · строки 75–110

```
77 Объявляет — TArray<const TCHAR*> CompletionCallbackOrder;
78 Объявляет — FLoadPackageAsyncDelegate LoadCompletedFn;
78 Вызывает LoadCompletedFn.BindLambda([&CompletionCallbackOrder](const FName& PackageName, UPackage* LoadedPackage, EAsyncLoadingResult::Type Result) { if (PackageName == FLoadingTestsScope::PackagePath1) { CompletionCallbackOrder.AddUnique(FLoadingTestsScope::PackagePath1); } else if (PackageName == FLoadingTestsScope::PackagePath2) { CompletionCallbackOrder.AddUnique(FLoadingTestsScope::PackagePath2); } })
89 Вызывает UAsyncLoadingTests_Shared::OnPostLoad.BindLambda([&CompletionCallbackOrder, &LoadCompletedFn](UAsyncLoadingTests_Shared* Object) { UPackage* Package = Object->GetPackage(); if (!Package) { return; } FString PackageName = Package->GetFName().ToString(); if (PackageName.Equals(FLoadingTestsScope::PackagePath1)) { FlushAsyncLoading(LoadPackageAsync(FLoadingTestsScope::PackagePath2, LoadCompletedFn)); } })
103 Объявляет — FLoadingTestsScope LoadingTestScope(this);
104 Вызывает FlushAsyncLoading(LoadPackageAsync(FLoadingTestsScope::PackagePath1, LoadCompletedFn))
107 Объявляет — const TArray<const TCHAR*> ExpectedOrder = { FLoadingTestsScope::PackagePath2, FLoadingTestsScope::PackagePath1 };
108 Вызывает TestEqual(TEXT("Expected LoadCompletion callback order to be identical"), CompletionCallbackOrder, ExpectedOrder)
109 Возвращает true
```

<a id="sym-1356699"></a>

## FLoadingTests_Flush_LoadOrder_LoadFromPostLoad::RunTest::__anon3626168f0402

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 79 · function

```
FLoadingTests_Flush_LoadOrder_LoadFromPostLoad::RunTest::__anon3626168f0402(const FName& PackageName, UPackage* LoadedPackage, EAsyncLoadingResult::Type Result)
```

Лямбда AST · строки 79–88

```
78 Захват лямбды — [&CompletionCallbackOrder]
80 Если (PackageName == FLoadingTestsScope::PackagePath1)
82   Вызывает CompletionCallbackOrder.AddUnique(FLoadingTestsScope::PackagePath1)
84 Иначе
84   Если (PackageName == FLoadingTestsScope::PackagePath2)
86     Вызывает CompletionCallbackOrder.AddUnique(FLoadingTestsScope::PackagePath2)
```

<a id="sym-1356700"></a>

## FLoadingTests_Flush_LoadOrder_LoadFromPostLoad::RunTest::__anon3626168f0502

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 90 · function

```
FLoadingTests_Flush_LoadOrder_LoadFromPostLoad::RunTest::__anon3626168f0502(UAsyncLoadingTests_Shared* Object)
```

Лямбда AST · строки 90–101

```
89 Захват лямбды — [&CompletionCallbackOrder, &LoadCompletedFn]
91 Объявляет — UPackage* Package = Object->GetPackage();
92 Если (!Package)
94   Завершает вызов без значения
96 Объявляет — FString PackageName = Package->GetFName().ToString();
97 Если (PackageName.Equals(FLoadingTestsScope::PackagePath1))
99   Вызывает FlushAsyncLoading(LoadPackageAsync(FLoadingTestsScope::PackagePath2, LoadCompletedFn))
```

<a id="sym-1356701"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 120 · prototype

```
ENUM_CLASS_FLAGS(EVerifyOrder)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1356702"></a>

## TestLoadPhases

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 123 · function

```
void TestLoadPhases(FAutomationTestBase * AutomationTest,TMutateObjectsFn & MutateObjectsFn,const TArray<const TCHAR * > & PackagesToFlush,TIsOrderedFn & IsOrderedFn,EVerifyOrder VerifyOrder)
```

AST · строки 123–219

```
125 Объявляет — TArray<const TCHAR*> SerializedPackages;
125 Вызывает SerializedPackages.Reserve(3)
126 Объявляет — TArray<const TCHAR*> PostLoadedPackages;
126 Вызывает PostLoadedPackages.Reserve(3)
127 Объявляет — TArray<const TCHAR*> LoadCompletedPackages;
127 Вызывает LoadCompletedPackages.Reserve(3)
129 Объявляет — auto CheckNameFn = [](UObject* Object, TArray<const TCHAR*>& OutPackagesFound) { UPackage* Package = Cast<UPackage>(Object); if (!Package) { Package = Object->GetPackage(); } FString PackageName = Package->GetFName().ToString(); if (PackageName == FLoadingTestsScope::PackagePath1) { OutPackagesFound.AddUnique(FLoadingTestsScope::PackagePath1); } else if (PackageName == FLoadingTestsScope::PackagePath2) { OutPackagesFound.AddUnique(FLoadingTestsScope::PackagePath2); } else if (PackageName == FLoadingTestsScope::PackagePath3) { OutPackagesFound.AddUnique(FLoadingTestsScope::PackagePath3); } else if (PackageName == FLoadingTestsScope::PackagePath4) { OutPackagesFound.AddUnique(FLoadingTestsScope::PackagePath4); } };
156 Вызывает UAsyncLoadingTests_Shared::OnSerialize.BindLambda([&SerializedPackages, &CheckNameFn](FArchive& Ar, UAsyncLoadingTests_Shared* Object) { CheckNameFn(Object, SerializedPackages); })
160 Вызывает UAsyncLoadingTests_Shared::OnPostLoad.BindLambda([&PostLoadedPackages, &CheckNameFn](UAsyncLoadingTests_Shared* Object) { CheckNameFn(Object, PostLoadedPackages); })
165 Объявляет — FLoadPackageAsyncDelegate LoadCompletedFn;
165 Вызывает LoadCompletedFn.BindLambda([&LoadCompletedPackages, &CheckNameFn](const FName& PackageName, UPackage* LoadedPackage, EAsyncLoadingResult::Type Result) { if (Result != EAsyncLoadingResult::Type::Succeeded) { return; } CheckNameFn(LoadedPackage, LoadCompletedPackages); })
174 Объявляет — FLoadingTestsScope LoadingTestScope(AutomationTest, MutateObjectsFn);
175 Вызывает LoadPackageAsync(FLoadingTestsScope::PackagePath1, LoadCompletedFn)
176 Вызывает LoadPackageAsync(FLoadingTestsScope::PackagePath2, LoadCompletedFn)
177 Вызывает LoadPackageAsync(FLoadingTestsScope::PackagePath3, LoadCompletedFn)
178 Вызывает LoadPackageAsync(FLoadingTestsScope::PackagePath4, LoadCompletedFn)
182 Объявляет — TArray<int32, TInlineAllocator<4>> FlushRequests;
183 Перебор — for (const TCHAR* PackagePath : PackagesToFlush)
185   Вызывает FlushRequests.Add(LoadPackageAsync(PackagePath, LoadCompletedFn))
187 Вызывает FlushAsyncLoading(FlushRequests)
189 Объявляет — auto VerifyLoads = [AutomationTest,&IsOrderedFn](const TCHAR* OrderType, const TArray<const TCHAR*>& Actual, bool bVerifyOrder) { const bool bOnlyVerifyExistence = !bVerifyOrder; const bool bMatch = IsOrderedFn(Actual, bOnlyVerifyExistence); if (!bMatch) { TStringBuilder<256> Builder; Builder.Appendf(TEXT("Expected to %s packages with '%s' ordering for packages 1 to 4:\n\t"), OrderType, (bVerifyOrder ? TEXT("custom") : TEXT("any"))); Builder.Append(TEXT("Actual order:\n\t")); if (!Actual.IsEmpty()) { for (const TCHAR* Path : Actual) { Builder.Append(Path); Builder.Append(TEXT(", ")); } Builder.RemoveSuffix(2); } Builder.Append(TEXT("\nFailed to find all 4 package, or failed to find the expected package ordering (refer to IsOrdered lambda in test).")); AutomationTest->TestTrue(Builder.ToString(), false); } };
216 Вызывает VerifyLoads(TEXT("Serialize"), SerializedPackages, false /*!!(VerifyOrder& EVerifyOrder::Serialize)*/)
217 Вызывает VerifyLoads(TEXT("PostLoad"), PostLoadedPackages, !!(VerifyOrder & EVerifyOrder::PostLoad))
218 Вызывает VerifyLoads(TEXT("LoadCompletedCallbacks"), LoadCompletedPackages, !!(VerifyOrder & EVerifyOrder::LoadCompleted))
```

<a id="sym-1356703"></a>

## TestLoadPhases::__anon3626168f0602

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 130 · function

```
TestLoadPhases::__anon3626168f0602(UObject* Object, TArray<const TCHAR*>& OutPackagesFound)
```

Лямбда AST · строки 130–154

```
129 Захват лямбды — []
131 Объявляет — UPackage* Package = Cast<UPackage>(Object);
132 Если (!Package)
134   Записывает в Package значение Object->GetPackage()
136 Объявляет — FString PackageName = Package->GetFName().ToString();
138 Если (PackageName == FLoadingTestsScope::PackagePath1)
140   Вызывает OutPackagesFound.AddUnique(FLoadingTestsScope::PackagePath1)
142 Иначе
142   Если (PackageName == FLoadingTestsScope::PackagePath2)
144     Вызывает OutPackagesFound.AddUnique(FLoadingTestsScope::PackagePath2)
146   Иначе
146     Если (PackageName == FLoadingTestsScope::PackagePath3)
148       Вызывает OutPackagesFound.AddUnique(FLoadingTestsScope::PackagePath3)
150     Иначе
150       Если (PackageName == FLoadingTestsScope::PackagePath4)
152         Вызывает OutPackagesFound.AddUnique(FLoadingTestsScope::PackagePath4)
```

<a id="sym-1356704"></a>

## TestLoadPhases::__anon3626168f0702

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 157 · function

```
TestLoadPhases::__anon3626168f0702(FArchive& Ar, UAsyncLoadingTests_Shared* Object)
```

Лямбда AST · строки 157–159

```
156 Захват лямбды — [&SerializedPackages, &CheckNameFn]
158 Вызывает CheckNameFn(Object, SerializedPackages)
```

<a id="sym-1356705"></a>

## TestLoadPhases::__anon3626168f0802

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 161 · function

```
TestLoadPhases::__anon3626168f0802(UAsyncLoadingTests_Shared* Object)
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — [&PostLoadedPackages, &CheckNameFn]
162 Вызывает CheckNameFn(Object, PostLoadedPackages)
```

<a id="sym-1356706"></a>

## TestLoadPhases::__anon3626168f0902

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 166 · function

```
TestLoadPhases::__anon3626168f0902(const FName& PackageName, UPackage* LoadedPackage, EAsyncLoadingResult::Type Result)
```

Лямбда AST · строки 166–172

```
165 Захват лямбды — [&LoadCompletedPackages, &CheckNameFn]
167 Если (Result != EAsyncLoadingResult::Type::Succeeded)
169   Завершает вызов без значения
171 Вызывает CheckNameFn(LoadedPackage, LoadCompletedPackages)
```

<a id="sym-1356707"></a>

## TestLoadPhases::__anon3626168f0a02

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 190 · function

```
TestLoadPhases::__anon3626168f0a02(const TCHAR* OrderType, const TArray<const TCHAR*>& Actual, bool bVerifyOrder)
```

Лямбда AST · строки 190–211

```
189 Захват лямбды — [AutomationTest,&IsOrderedFn]
191 Объявляет — const bool bOnlyVerifyExistence = !bVerifyOrder;
192 Объявляет — const bool bMatch = IsOrderedFn(Actual, bOnlyVerifyExistence);
193 Если (!bMatch)
195   Объявляет — TStringBuilder<256> Builder;
196   Вызывает Builder.Appendf(TEXT("Expected to %s packages with '%s' ordering for packages 1 to 4:\n\t"), OrderType, (bVerifyOrder ? TEXT("custom") : TEXT("any")))
198   Вызывает Builder.Append(TEXT("Actual order:\n\t"))
199   Если (!Actual.IsEmpty())
201     Перебор — for (const TCHAR* Path : Actual)
203       Вызывает Builder.Append(Path)
204       Вызывает Builder.Append(TEXT(", "))
206     Вызывает Builder.RemoveSuffix(2)
208   Вызывает Builder.Append(TEXT("\nFailed to find all 4 package, or failed to find the expected package ordering (refer to IsOrdered lambda in test)."))
209   Вызывает AutomationTest->TestTrue(Builder.ToString(), false)
```

<a id="sym-1356708"></a>

## IsLoadOrderReverseSorted

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 222 · function

```
bool IsLoadOrderReverseSorted(const TArray<const TCHAR * > FlushedPackages,const bool bOnlyVerifyExistence)
```

AST · строки 222–233

```
224 Объявляет — const int IndexOfPackage1 = FlushedPackages.IndexOfByKey(FLoadingTestsScope::PackagePath1);
224 Если (IndexOfPackage1 == INDEX_NONE)
224   Возвращает false
225 Объявляет — const int IndexOfPackage2 = FlushedPackages.IndexOfByKey(FLoadingTestsScope::PackagePath2);
225 Если (IndexOfPackage2 == INDEX_NONE)
225   Возвращает false
226 Объявляет — const int IndexOfPackage3 = FlushedPackages.IndexOfByKey(FLoadingTestsScope::PackagePath3);
226 Если (IndexOfPackage3 == INDEX_NONE)
226   Возвращает false
227 Объявляет — const int IndexOfPackage4 = FlushedPackages.IndexOfByKey(FLoadingTestsScope::PackagePath4);
227 Если (IndexOfPackage4 == INDEX_NONE)
227   Возвращает false
228 Если (bOnlyVerifyExistence)
230   Возвращает true
232 Возвращает IndexOfPackage4 < IndexOfPackage3 && IndexOfPackage3 < IndexOfPackage2 && IndexOfPackage2 < IndexOfPackage1
```

<a id="sym-1356709"></a>

## FLoadingTests_Flush_LoadOrder_A::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 241 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FLoadingTests_Flush_LoadOrder_A,FLoadingTests_Flush_Base,TEXT ("System.Engine.Loading.Flush.LoadOrder_A"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_Flush_LoadOrder_A::RunTest(const FString & Parameters)
```

AST · строки 241–257

```
245 Объявляет — auto MutateObjects = [](FLoadingTestsScope& Scope) { Scope.Object1->HardReference = Scope.Object2; Scope.Object2->HardReference = Scope.Object3; Scope.Object3->HardReference = Scope.Object4; };
253 Объявляет — bool bVerifyExactOrder = true;
254 Объявляет — const TArray<const TCHAR*> PackagesToFlush = { FLoadingTestsScope::PackagePath1 };
255 Вызывает TestLoadPhases(this, MutateObjects, PackagesToFlush, IsLoadOrderReverseSorted, EVerifyOrder::All)
256 Возвращает true
```

<a id="sym-1356710"></a>

## FLoadingTests_Flush_LoadOrder_A::RunTest::__anon3626168f0b02

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 247 · function

```
FLoadingTests_Flush_LoadOrder_A::RunTest::__anon3626168f0b02(FLoadingTestsScope& Scope)
```

Лямбда AST · строки 247–251

```
246 Захват лямбды — []
248 Записывает в Scope.Object1->HardReference значение Scope.Object2
249 Записывает в Scope.Object2->HardReference значение Scope.Object3
250 Записывает в Scope.Object3->HardReference значение Scope.Object4
```

<a id="sym-1356711"></a>

## FLoadingTests_Flush_LoadOrder_B::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 265 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FLoadingTests_Flush_LoadOrder_B,FLoadingTests_Flush_Base,TEXT ("System.Engine.Loading.Flush.LoadOrder_B"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_Flush_LoadOrder_B::RunTest(const FString & Parameters)
```

AST · строки 265–280

```
268 Объявляет — auto MutateObjects = [](FLoadingTestsScope& Scope) { Scope.Object1->HardReference = Scope.Object2; Scope.Object2->HardReference = Scope.Object3; Scope.Object3->HardReference = Scope.Object4; };
276 Объявляет — bool bVerifyExactOrder = true;
277 Объявляет — const TArray<const TCHAR*> PackagesToFlush = { FLoadingTestsScope::PackagePath3, FLoadingTestsScope::PackagePath1 };
278 Вызывает TestLoadPhases(this, MutateObjects, PackagesToFlush, IsLoadOrderReverseSorted, EVerifyOrder::All)
279 Возвращает true
```

<a id="sym-1356712"></a>

## FLoadingTests_Flush_LoadOrder_B::RunTest::__anon3626168f0c02

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 270 · function

```
FLoadingTests_Flush_LoadOrder_B::RunTest::__anon3626168f0c02(FLoadingTestsScope& Scope)
```

Лямбда AST · строки 270–274

```
269 Захват лямбды — []
271 Записывает в Scope.Object1->HardReference значение Scope.Object2
272 Записывает в Scope.Object2->HardReference значение Scope.Object3
273 Записывает в Scope.Object3->HardReference значение Scope.Object4
```

<a id="sym-1356713"></a>

## FLoadingTests_Flush_LoadOrder_C::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 288 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FLoadingTests_Flush_LoadOrder_C,FLoadingTests_Flush_Base,TEXT ("System.Engine.Loading.Flush.LoadOrder_C"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_Flush_LoadOrder_C::RunTest(const FString & Parameters)
```

AST · строки 288–327

```
293 Объявляет — auto MutateObjects = [](FLoadingTestsScope& Scope) { Scope.Object1->HardReference = Scope.Object2; Scope.Object2->HardReference = Scope.Object4; Scope.Object3->HardReference = Scope.Object4; };
303 Объявляет — bool bVerifyExactOrder = true;
304 Объявляет — const TArray<const TCHAR*> PackagesToFlush = { FLoadingTestsScope::PackagePath3, FLoadingTestsScope::PackagePath1 };
305 Вызывает TestLoadPhases(this, MutateObjects, PackagesToFlush, IsLoadOrderReverseSorted, EVerifyOrder::LoadCompleted)
310 Объявляет — const TArray<const TCHAR*> PackagesToFlush = { FLoadingTestsScope::PackagePath1, FLoadingTestsScope::PackagePath3 };
311 Объявляет — auto IsOrdered = [](const TArray<const TCHAR*> FlushedPackages, const bool bOnlyVerifyExistence) { const int IndexOfPackage1 = FlushedPackages.IndexOfByKey(FLoadingTestsScope::PackagePath1); if (IndexOfPackage1 == INDEX_NONE) return false; const int IndexOfPackage2 = FlushedPackages.IndexOfByKey(FLoadingTestsScope::PackagePath2); if (IndexOfPackage2 == INDEX_NONE) return false; const int IndexOfPackage3 = FlushedPackages.IndexOfByKey(FLoadingTestsScope::PackagePath3); if (IndexOfPackage3 == INDEX_NONE) return false; const int IndexOfPackage4 = FlushedPackages.IndexOfByKey(FLoadingTestsScope::PackagePath4); if (IndexOfPackage4 == INDEX_NONE) return false; if (bOnlyVerifyExistence) { return true; } // Ensure we load leaf nodes first for the first flush and then load anything outstanding in the second (4,2,1 then 3) return IndexOfPackage4 < IndexOfPackage2 && IndexOfPackage2 < IndexOfPackage1 && IndexOfPackage1 < IndexOfPackage3; };
324 Вызывает TestLoadPhases(this, MutateObjects, PackagesToFlush, IsOrdered, EVerifyOrder::LoadCompleted)
326 Возвращает true
```

<a id="sym-1356714"></a>

## FLoadingTests_Flush_LoadOrder_C::RunTest::__anon3626168f0d02

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 295 · function

```
FLoadingTests_Flush_LoadOrder_C::RunTest::__anon3626168f0d02(FLoadingTestsScope& Scope)
```

Лямбда AST · строки 295–300

```
294 Захват лямбды — []
296 Записывает в Scope.Object1->HardReference значение Scope.Object2
297 Записывает в Scope.Object2->HardReference значение Scope.Object4
299 Записывает в Scope.Object3->HardReference значение Scope.Object4
```

<a id="sym-1356715"></a>

## FLoadingTests_Flush_LoadOrder_C::RunTest::__anon3626168f0e02

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 312 · function

```
FLoadingTests_Flush_LoadOrder_C::RunTest::__anon3626168f0e02(const TArray<const TCHAR*> FlushedPackages, const bool bOnlyVerifyExistence)
```

Лямбда AST · строки 312–323

```
311 Захват лямбды — []
313 Объявляет — const int IndexOfPackage1 = FlushedPackages.IndexOfByKey(FLoadingTestsScope::PackagePath1);
313 Если (IndexOfPackage1 == INDEX_NONE)
313   Возвращает false
314 Объявляет — const int IndexOfPackage2 = FlushedPackages.IndexOfByKey(FLoadingTestsScope::PackagePath2);
314 Если (IndexOfPackage2 == INDEX_NONE)
314   Возвращает false
315 Объявляет — const int IndexOfPackage3 = FlushedPackages.IndexOfByKey(FLoadingTestsScope::PackagePath3);
315 Если (IndexOfPackage3 == INDEX_NONE)
315   Возвращает false
316 Объявляет — const int IndexOfPackage4 = FlushedPackages.IndexOfByKey(FLoadingTestsScope::PackagePath4);
316 Если (IndexOfPackage4 == INDEX_NONE)
316   Возвращает false
317 Если (bOnlyVerifyExistence)
319   Возвращает true
322 Возвращает IndexOfPackage4 < IndexOfPackage2 && IndexOfPackage2 < IndexOfPackage1 && IndexOfPackage1 < IndexOfPackage3
```

<a id="sym-1356716"></a>

## FLoadingTests_Flush_LoadOrder_CircularDependencies_A::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 339 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FLoadingTests_Flush_LoadOrder_CircularDependencies_A,FLoadingTests_Flush_Base,TEXT ("System.Engine.Loading.Flush.LoadOrder_CircularDependencies_A"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_Flush_LoadOrder_CircularDependencies_A::RunTest(const FString & Parameters)
```

AST · строки 339–356

```
343 Объявляет — auto MutateObjects = [](FLoadingTestsScope& Scope) { Scope.Object1->HardReference = Scope.Object2; Scope.Object2->HardReference = Scope.Object3; Scope.Object3->HardReference = Scope.Object4; // Circular ref back to Package1 Scope.Object4->HardReference = Scope.Object1; };
353 Объявляет — const TArray<const TCHAR*> PackagesToFlush = { FLoadingTestsScope::PackagePath1 };
354 Вызывает TestLoadPhases(this, MutateObjects, PackagesToFlush, IsLoadOrderReverseSorted, EVerifyOrder::LoadCompleted)
355 Возвращает true
```

<a id="sym-1356717"></a>

## FLoadingTests_Flush_LoadOrder_CircularDependencies_A::RunTest::__anon3626168f0f02

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 345 · function

```
FLoadingTests_Flush_LoadOrder_CircularDependencies_A::RunTest::__anon3626168f0f02(FLoadingTestsScope& Scope)
```

Лямбда AST · строки 345–351

```
344 Захват лямбды — []
346 Записывает в Scope.Object1->HardReference значение Scope.Object2
347 Записывает в Scope.Object2->HardReference значение Scope.Object3
348 Записывает в Scope.Object3->HardReference значение Scope.Object4
350 Записывает в Scope.Object4->HardReference значение Scope.Object1
```

<a id="sym-1356718"></a>

## FLoadingTests_Flush_LoadOrder_CircularDependencies_B::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 364 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FLoadingTests_Flush_LoadOrder_CircularDependencies_B,FLoadingTests_Flush_Base,TEXT ("System.Engine.Loading.Flush.LoadOrder_CircularDependencies_B"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_Flush_LoadOrder_CircularDependencies_B::RunTest(const FString & Parameters)
```

AST · строки 364–381

```
368 Объявляет — auto MutateObjects = [](FLoadingTestsScope& Scope) { Scope.Object1->HardReference = Scope.Object2; Scope.Object2->HardReference = Scope.Object3; Scope.Object3->HardReference = Scope.Object4; // Circular ref back to Package3 Scope.Object4->HardReference = Scope.Object3; };
378 Объявляет — const TArray<const TCHAR*> PackagesToFlush = { FLoadingTestsScope::PackagePath1 };
379 Вызывает TestLoadPhases(this, MutateObjects, PackagesToFlush, IsLoadOrderReverseSorted, EVerifyOrder::LoadCompleted)
380 Возвращает true
```

<a id="sym-1356719"></a>

## FLoadingTests_Flush_LoadOrder_CircularDependencies_B::RunTest::__anon3626168f1002

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 370 · function

```
FLoadingTests_Flush_LoadOrder_CircularDependencies_B::RunTest::__anon3626168f1002(FLoadingTestsScope& Scope)
```

Лямбда AST · строки 370–376

```
369 Захват лямбды — []
371 Записывает в Scope.Object1->HardReference значение Scope.Object2
372 Записывает в Scope.Object2->HardReference значение Scope.Object3
373 Записывает в Scope.Object3->HardReference значение Scope.Object4
375 Записывает в Scope.Object4->HardReference значение Scope.Object3
```

<a id="sym-1356720"></a>

## FLoadingTests_Flush_LoadOrder_CircularDependencies_C::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 389 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FLoadingTests_Flush_LoadOrder_CircularDependencies_C,FLoadingTests_Flush_Base,TEXT ("System.Engine.Loading.Flush.LoadOrder_CircularDependencies_C"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_Flush_LoadOrder_CircularDependencies_C::RunTest(const FString & Parameters)
```

AST · строки 389–408

```
393 Объявляет — auto MutateObjects = [](FLoadingTestsScope& Scope) { Scope.Object1->HardReference = Scope.Object2; // Circular ref back to Package1 Scope.Object2->HardReference = Scope.Object1; Scope.Object2->HardReference2 = Scope.Object3; // Circular ref back to Package2 Scope.Object3->HardReference = Scope.Object2; Scope.Object3->HardReference2 = Scope.Object4; };
405 Объявляет — const TArray<const TCHAR*> PackagesToFlush = { FLoadingTestsScope::PackagePath1 };
406 Вызывает TestLoadPhases(this, MutateObjects, PackagesToFlush, IsLoadOrderReverseSorted, EVerifyOrder::LoadCompleted)
407 Возвращает true
```

<a id="sym-1356721"></a>

## FLoadingTests_Flush_LoadOrder_CircularDependencies_C::RunTest::__anon3626168f1102

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 395 · function

```
FLoadingTests_Flush_LoadOrder_CircularDependencies_C::RunTest::__anon3626168f1102(FLoadingTestsScope& Scope)
```

Лямбда AST · строки 395–403

```
394 Захват лямбды — []
396 Записывает в Scope.Object1->HardReference значение Scope.Object2
398 Записывает в Scope.Object2->HardReference значение Scope.Object1
399 Записывает в Scope.Object2->HardReference2 значение Scope.Object3
401 Записывает в Scope.Object3->HardReference значение Scope.Object2
402 Записывает в Scope.Object3->HardReference2 значение Scope.Object4
```

<a id="sym-1356722"></a>

## FLoadingTests_Flush_LoadOrder_CircularDependencies_D::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 416 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FLoadingTests_Flush_LoadOrder_CircularDependencies_D,FLoadingTests_Flush_Base,TEXT ("System.Engine.Loading.Flush.LoadOrder_CircularDependencies_D"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_Flush_LoadOrder_CircularDependencies_D::RunTest(const FString & Parameters)
```

AST · строки 416–438

```
424 Объявляет — auto MutateObjects = [](FLoadingTestsScope& Scope) { Scope.Object1->HardReference = Scope.Object2; Scope.Object1->HardReference2 = Scope.Object4; Scope.Object2->HardReference = Scope.Object3; Scope.Object3->HardReference = Scope.Object4; // Circular ref back to Package3 Scope.Object4->HardReference = Scope.Object3; };
435 Объявляет — const TArray<const TCHAR*> PackagesToFlush = { FLoadingTestsScope::PackagePath1 };
436 Вызывает TestLoadPhases(this, MutateObjects, PackagesToFlush, IsLoadOrderReverseSorted, EVerifyOrder::LoadCompleted)
437 Возвращает true
```

<a id="sym-1356723"></a>

## FLoadingTests_Flush_LoadOrder_CircularDependencies_D::RunTest::__anon3626168f1202

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 426 · function

```
FLoadingTests_Flush_LoadOrder_CircularDependencies_D::RunTest::__anon3626168f1202(FLoadingTestsScope& Scope)
```

Лямбда AST · строки 426–433

```
425 Захват лямбды — []
427 Записывает в Scope.Object1->HardReference значение Scope.Object2
428 Записывает в Scope.Object1->HardReference2 значение Scope.Object4
429 Записывает в Scope.Object2->HardReference значение Scope.Object3
430 Записывает в Scope.Object3->HardReference значение Scope.Object4
432 Записывает в Scope.Object4->HardReference значение Scope.Object3
```

<a id="sym-1356724"></a>

## FLoadingTests_Flush_LoadOrder_CircularDependencies_E::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 446 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FLoadingTests_Flush_LoadOrder_CircularDependencies_E,FLoadingTests_Flush_Base,TEXT ("System.Engine.Loading.Flush.LoadOrder_CircularDependencies_E"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_Flush_LoadOrder_CircularDependencies_E::RunTest(const FString & Parameters)
```

AST · строки 446–482

```
453 Объявляет — auto MutateObjects = [](FLoadingTestsScope& Scope) { Scope.Object1->HardReference = Scope.Object2; Scope.Object1->HardReference2 = Scope.Object3; Scope.Object2->HardReference = Scope.Object3; // Circular ref back to Package2 Scope.Object3->HardReference = Scope.Object2; Scope.Object3->HardReference2 = Scope.Object4; Scope.Object4->HardReference = Scope.Object2; };
465 Объявляет — const TArray<const TCHAR*> PackagesToFlush = { FLoadingTestsScope::PackagePath1 };
466 Объявляет — auto IsOrdered = [](const TArray<const TCHAR*> FlushedPackages, const bool bOnlyVerifyExistence) { const int IndexOfPackage1 = FlushedPackages.IndexOfByKey(FLoadingTestsScope::PackagePath1); if (IndexOfPackage1 == INDEX_NONE) return false; const int IndexOfPackage2 = FlushedPackages.IndexOfByKey(FLoadingTestsScope::PackagePath2); if (IndexOfPackage2 == INDEX_NONE) return false; const int IndexOfPackage3 = FlushedPackages.IndexOfByKey(FLoadingTestsScope::PackagePath3); if (IndexOfPackage3 == INDEX_NONE) return false; const int IndexOfPackage4 = FlushedPackages.IndexOfByKey(FLoadingTestsScope::PackagePath4); if (IndexOfPackage4 == INDEX_NONE) return false; if (bOnlyVerifyExistence) { return true; } // We only care that depth is sorted (handle leaf nodes before the cycle first). For nodes at the same depth, the order does not need to be strictly ordered. return IndexOfPackage4 == 0 && (IndexOfPackage3 == 1 || IndexOfPackage3 == 2) && (IndexOfPackage2 == 1 || IndexOfPackage2 == 2) && IndexOfPackage1 == 3; };
480 Вызывает TestLoadPhases(this, MutateObjects, PackagesToFlush, IsOrdered, EVerifyOrder::LoadCompleted)
481 Возвращает true
```

<a id="sym-1356725"></a>

## FLoadingTests_Flush_LoadOrder_CircularDependencies_E::RunTest::__anon3626168f1302

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 455 · function

```
FLoadingTests_Flush_LoadOrder_CircularDependencies_E::RunTest::__anon3626168f1302(FLoadingTestsScope& Scope)
```

Лямбда AST · строки 455–463

```
454 Захват лямбды — []
456 Записывает в Scope.Object1->HardReference значение Scope.Object2
457 Записывает в Scope.Object1->HardReference2 значение Scope.Object3
458 Записывает в Scope.Object2->HardReference значение Scope.Object3
460 Записывает в Scope.Object3->HardReference значение Scope.Object2
461 Записывает в Scope.Object3->HardReference2 значение Scope.Object4
462 Записывает в Scope.Object4->HardReference значение Scope.Object2
```

<a id="sym-1356726"></a>

## FLoadingTests_Flush_LoadOrder_CircularDependencies_E::RunTest::__anon3626168f1402

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Flushes.cpp, строка 467 · function

```
FLoadingTests_Flush_LoadOrder_CircularDependencies_E::RunTest::__anon3626168f1402(const TArray<const TCHAR*> FlushedPackages, const bool bOnlyVerifyExistence)
```

Лямбда AST · строки 467–479

```
466 Захват лямбды — []
468 Объявляет — const int IndexOfPackage1 = FlushedPackages.IndexOfByKey(FLoadingTestsScope::PackagePath1);
468 Если (IndexOfPackage1 == INDEX_NONE)
468   Возвращает false
469 Объявляет — const int IndexOfPackage2 = FlushedPackages.IndexOfByKey(FLoadingTestsScope::PackagePath2);
469 Если (IndexOfPackage2 == INDEX_NONE)
469   Возвращает false
470 Объявляет — const int IndexOfPackage3 = FlushedPackages.IndexOfByKey(FLoadingTestsScope::PackagePath3);
470 Если (IndexOfPackage3 == INDEX_NONE)
470   Возвращает false
471 Объявляет — const int IndexOfPackage4 = FlushedPackages.IndexOfByKey(FLoadingTestsScope::PackagePath4);
471 Если (IndexOfPackage4 == INDEX_NONE)
471   Возвращает false
472 Если (bOnlyVerifyExistence)
474   Возвращает true
478 Возвращает IndexOfPackage4 == 0 && (IndexOfPackage3 == 1 || IndexOfPackage3 == 2) && (IndexOfPackage2 == 1 || IndexOfPackage2 == 2) && IndexOfPackage1 == 3
```

<a id="sym-1356727"></a>

## FLoadingTests_IsReadyForAsyncPostLoad::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_IsReadyForAsyncPostLoad.cpp, строка 14 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FLoadingTests_IsReadyForAsyncPostLoad,TEXT ("System.Engine.Loading.IsReadyForAsyncPostLoad.Tick"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_IsReadyForAsyncPostLoad::RunTest(const FString & Parameters)
```

AST · строки 14–53

```
16 Объявляет — FLoadingTestsScope LoadingTestScope(this);
19 Объявляет — bool bIsReadyForAsyncPostLoad = false;
20 Вызывает UAsyncLoadingTests_Shared::OnIsReadyForAsyncPostLoad.BindLambda( [&bIsReadyForAsyncPostLoad](const UAsyncLoadingTests_Shared* Object) { return bIsReadyForAsyncPostLoad; } )
28 Объявляет — bool bPostLoadCalled = false;
29 Вызывает UAsyncLoadingTests_Shared::OnPostLoad.BindLambda( [&bPostLoadCalled](UAsyncLoadingTests_Shared* Object) { bPostLoadCalled = true; } )
37 Объявляет — int32 RequestId = LoadPackageAsync(FLoadingTestsScope::PackagePath1);
40 Объявляет — EAsyncPackageState::Type State = ProcessAsyncLoadingUntilComplete([&bPostLoadCalled]() { return bPostLoadCalled; }, 5.0);
41 Вызывает TestNotEqual("Async loading should not have been able to complete due to bIsReadyForAsyncPostLoad being false", State, EAsyncPackageState::Complete)
42 Вызывает TestFalse("No postload should have been called", bPostLoadCalled)
45 Записывает в bIsReadyForAsyncPostLoad значение true
46 Записывает в State значение ProcessAsyncLoadingUntilComplete([&bPostLoadCalled]() { return bPostLoadCalled; }, 1.0)
49 Вызывает TestEqual("AsyncLoading should now be complete", State, EAsyncPackageState::Complete)
50 Вызывает TestTrue("Postload should have been called", bPostLoadCalled)
52 Возвращает true
```

<a id="sym-1356728"></a>

## FLoadingTests_IsReadyForAsyncPostLoad::RunTest::__anon73a7bd910102

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_IsReadyForAsyncPostLoad.cpp, строка 22 · function

```
FLoadingTests_IsReadyForAsyncPostLoad::RunTest::__anon73a7bd910102(const UAsyncLoadingTests_Shared* Object)
```

Лямбда AST · строки 22–24

```
21 Захват лямбды — [&bIsReadyForAsyncPostLoad]
23 Возвращает bIsReadyForAsyncPostLoad
```

<a id="sym-1356729"></a>

## FLoadingTests_IsReadyForAsyncPostLoad::RunTest::__anon73a7bd910202

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_IsReadyForAsyncPostLoad.cpp, строка 31 · function

```
FLoadingTests_IsReadyForAsyncPostLoad::RunTest::__anon73a7bd910202(UAsyncLoadingTests_Shared* Object)
```

Лямбда AST · строки 31–33

```
30 Захват лямбды — [&bPostLoadCalled]
32 Записывает в bPostLoadCalled значение true
```

<a id="sym-1356730"></a>

## FLoadingTests_IsReadyForAsyncPostLoad::RunTest::__anon73a7bd910302

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_IsReadyForAsyncPostLoad.cpp, строка 40 · function

```
FLoadingTests_IsReadyForAsyncPostLoad::RunTest::__anon73a7bd910302()
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — [&bPostLoadCalled]
40 Возвращает bPostLoadCalled
```

<a id="sym-1356731"></a>

## FLoadingTests_IsReadyForAsyncPostLoad::RunTest::__anon73a7bd910402

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_IsReadyForAsyncPostLoad.cpp, строка 46 · function

```
FLoadingTests_IsReadyForAsyncPostLoad::RunTest::__anon73a7bd910402()
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — [&bPostLoadCalled]
46 Возвращает bPostLoadCalled
```

<a id="sym-1356732"></a>

## FLoadingTests_IsReadyForAsyncPostLoad_Flush::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_IsReadyForAsyncPostLoad.cpp, строка 61 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FLoadingTests_IsReadyForAsyncPostLoad_Flush,FLoadingTests_ZenLoaderOnly_Base,TEXT ("System.Engine.Loading.IsReadyForAsyncPostLoad.Flush"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_IsReadyForAsyncPostLoad_Flush::RunTest(const FString & Parameters)
```

AST · строки 61–93

```
63 Объявляет — FLoadingTestsScope LoadingTestScope(this);
66 Объявляет — bool bIsReadyForAsyncPostLoad = false;
67 Вызывает UAsyncLoadingTests_Shared::OnIsReadyForAsyncPostLoad.BindLambda( [&bIsReadyForAsyncPostLoad](const UAsyncLoadingTests_Shared* Object) { return bIsReadyForAsyncPostLoad; } )
75 Объявляет — bool bPostLoadCalled = false;
76 Вызывает UAsyncLoadingTests_Shared::OnPostLoad.BindLambda( [&bPostLoadCalled](UAsyncLoadingTests_Shared* Object) { bPostLoadCalled = true; } )
84 Объявляет — int32 RequestId = LoadPackageAsync(FLoadingTestsScope::PackagePath1);
87 Вызывает FlushAsyncLoading(RequestId)
90 Вызывает TestTrue("Postload should have been called", bPostLoadCalled)
92 Возвращает true
```

<a id="sym-1356733"></a>

## FLoadingTests_IsReadyForAsyncPostLoad_Flush::RunTest::__anon73a7bd910502

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_IsReadyForAsyncPostLoad.cpp, строка 69 · function

```
FLoadingTests_IsReadyForAsyncPostLoad_Flush::RunTest::__anon73a7bd910502(const UAsyncLoadingTests_Shared* Object)
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [&bIsReadyForAsyncPostLoad]
70 Возвращает bIsReadyForAsyncPostLoad
```

<a id="sym-1356734"></a>

## FLoadingTests_IsReadyForAsyncPostLoad_Flush::RunTest::__anon73a7bd910602

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_IsReadyForAsyncPostLoad.cpp, строка 78 · function

```
FLoadingTests_IsReadyForAsyncPostLoad_Flush::RunTest::__anon73a7bd910602(UAsyncLoadingTests_Shared* Object)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [&bPostLoadCalled]
79 Записывает в bPostLoadCalled значение true
```

<a id="sym-1356735"></a>

## FLoadingTests_IsReadyForAsyncPostLoad_FullFlush::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_IsReadyForAsyncPostLoad.cpp, строка 101 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FLoadingTests_IsReadyForAsyncPostLoad_FullFlush,FLoadingTests_ZenLoaderOnly_Base,TEXT ("System.Engine.Loading.IsReadyForAsyncPostLoad.FullFlush"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_IsReadyForAsyncPostLoad_FullFlush::RunTest(const FString & Parameters)
```

AST · строки 101–133

```
103 Объявляет — FLoadingTestsScope LoadingTestScope(this);
106 Объявляет — bool bIsReadyForAsyncPostLoad = false;
107 Вызывает UAsyncLoadingTests_Shared::OnIsReadyForAsyncPostLoad.BindLambda( [&bIsReadyForAsyncPostLoad](const UAsyncLoadingTests_Shared* Object) { return bIsReadyForAsyncPostLoad; } )
115 Объявляет — bool bPostLoadCalled = false;
116 Вызывает UAsyncLoadingTests_Shared::OnPostLoad.BindLambda( [&bPostLoadCalled](UAsyncLoadingTests_Shared* Object) { bPostLoadCalled = true; } )
124 Вызывает LoadPackageAsync(FLoadingTestsScope::PackagePath1)
127 Вызывает FlushAsyncLoading()
130 Вызывает TestTrue("Postload should have been called", bPostLoadCalled)
132 Возвращает true
```

<a id="sym-1356736"></a>

## FLoadingTests_IsReadyForAsyncPostLoad_FullFlush::RunTest::__anon73a7bd910702

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_IsReadyForAsyncPostLoad.cpp, строка 109 · function

```
FLoadingTests_IsReadyForAsyncPostLoad_FullFlush::RunTest::__anon73a7bd910702(const UAsyncLoadingTests_Shared* Object)
```

Лямбда AST · строки 109–111

```
108 Захват лямбды — [&bIsReadyForAsyncPostLoad]
110 Возвращает bIsReadyForAsyncPostLoad
```

<a id="sym-1356737"></a>

## FLoadingTests_IsReadyForAsyncPostLoad_FullFlush::RunTest::__anon73a7bd910802

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_IsReadyForAsyncPostLoad.cpp, строка 118 · function

```
FLoadingTests_IsReadyForAsyncPostLoad_FullFlush::RunTest::__anon73a7bd910802(UAsyncLoadingTests_Shared* Object)
```

Лямбда AST · строки 118–120

```
117 Захват лямбды — [&bPostLoadCalled]
119 Записывает в bPostLoadCalled значение true
```

<a id="sym-1356738"></a>

## FLoadingTests_RecursiveLoads_FromSerialize::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 23 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FLoadingTests_RecursiveLoads_FromSerialize,FLoadingTests_RecursiveLoads_Base,TEXT ("System.Engine.Loading.RecursiveLoads.FromSerialize"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_RecursiveLoads_FromSerialize::RunTest(const FString & Parameters)
```

AST · строки 23–82

```
25 Объявляет — FLoadingTestsScope LoadingTestScope(this);
27 Объявляет — UE::FManualResetEvent PostLoadEvent;
28 Объявляет — std::atomic<bool> bHasBeenPostloaded = false;
29 Объявляет — std::atomic<bool> bIsMultithreadedLoading = false;
31 Вызывает UAsyncLoadingTests_Shared::OnPostLoad.BindLambda( [this, &PostLoadEvent, &bHasBeenPostloaded, &bIsMultithreadedLoading](UAsyncLoadingTests_Shared* Object) { if (Object->GetPathName() == FLoadingTestsScope::ObjectPath2) { check(IsInGameThread()); if (bIsMultithreadedLoading) { // If we run with ALT enabled, we want just enough time to make sure the flush // can return before this function exits, proving that we're not waiting on postload // during serialize. PostLoadEvent.WaitFor(UE::FMonotonicTimeSpan::FromSeconds(1.0)); } bHasBeenPostloaded = true; } } )
51 Вызывает UAsyncLoadingTests_Shared::OnSerialize.BindLambda( [this, &bHasBeenPostloaded, &PostLoadEvent, &bIsMultithreadedLoading](FArchive& Ar, UAsyncLoadingTests_Shared* Object) { // Loading from serialize is not supported in the multithreaded workers as it can lead to deadlocks. // Classes that end up doing it should be added to the .ini (search ParallelPreloadExclusions for examples) to prevent them from running wide. if (IsInParallelLoadingThread()) { return; } if (Ar.IsLoading()) { bIsMultithreadedLoading = !IsInGameThread(); if (UObject* Obj = Object->SoftReference.LoadSynchronous()) { TestTrue(TEXT("Recursive loads in serialize should be deserialized"), !Obj->HasAnyFlags(RF_NeedLoad)); if (!IsInGameThread()) { TestFalse(TEXT("Recursive loads in serialize skip thread-unsafe postloads when run from the ALT"), bHasBeenPostloaded); PostLoadEvent.Notify(); } } } } )
79 Вызывает LoadingTestScope.LoadObjects()
81 Возвращает true
```

<a id="sym-1356739"></a>

## FLoadingTests_RecursiveLoads_FromSerialize::RunTest::__anon574833600102

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 33 · function

```
FLoadingTests_RecursiveLoads_FromSerialize::RunTest::__anon574833600102(UAsyncLoadingTests_Shared* Object)
```

Лямбда AST · строки 33–48

```
32 Захват лямбды — [this, &PostLoadEvent, &bHasBeenPostloaded, &bIsMultithreadedLoading]
34 Если (Object->GetPathName() == FLoadingTestsScope::ObjectPath2)
36   Вызывает check(IsInGameThread())
38   Если (bIsMultithreadedLoading)
43     Вызывает PostLoadEvent.WaitFor(UE::FMonotonicTimeSpan::FromSeconds(1.0))
46   Записывает в bHasBeenPostloaded значение true
```

<a id="sym-1356740"></a>

## FLoadingTests_RecursiveLoads_FromSerialize::RunTest::__anon574833600202

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 53 · function

```
FLoadingTests_RecursiveLoads_FromSerialize::RunTest::__anon574833600202(FArchive& Ar, UAsyncLoadingTests_Shared* Object)
```

Лямбда AST · строки 53–76

```
52 Захват лямбды — [this, &bHasBeenPostloaded, &PostLoadEvent, &bIsMultithreadedLoading]
56 Если (IsInParallelLoadingThread())
58   Завершает вызов без значения
61 Если (Ar.IsLoading())
63   Записывает в bIsMultithreadedLoading значение !IsInGameThread()
65   Если (UObject* Obj = Object->SoftReference.LoadSynchronous())
67     Вызывает TestTrue(TEXT("Recursive loads in serialize should be deserialized"), !Obj->HasAnyFlags(RF_NeedLoad))
68     Если (!IsInGameThread())
70       Вызывает TestFalse(TEXT("Recursive loads in serialize skip thread-unsafe postloads when run from the ALT"), bHasBeenPostloaded)
72       Вызывает PostLoadEvent.Notify()
```

<a id="sym-1356741"></a>

## FLoadingTests_RecursiveLoads_FromPostLoad_ThreadSafe::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 93 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FLoadingTests_RecursiveLoads_FromPostLoad_ThreadSafe,FLoadingTests_RecursiveLoads_Base,TEXT ("System.Engine.Loading.RecursiveLoads.FromPostLoad_ThreadSafe"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_RecursiveLoads_FromPostLoad_ThreadSafe::RunTest(const FString & Parameters)
```

AST · строки 93–120

```
95 Объявляет — FLoadingTestsScope LoadingTestScope(this);
98 Вызывает UAsyncLoadingTests_Shared::OnIsPostLoadThreadSafe.BindLambda( [](const UAsyncLoadingTests_Shared* Object) { return true; } )
106 Вызывает UAsyncLoadingTests_Shared::OnPostLoad.BindLambda( [this](UAsyncLoadingTests_Shared* Object) { // We expect objects that are thread-safe to postload, to have been postloaded before returning from their sync load. if (UObject* Obj = Object->SoftReference.LoadSynchronous()) { TestFalse(TEXT("Sync loads inside thread-safe postload of objects that are thread-safe to postload should be fully loaded"), Obj->HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad)); } } )
117 Вызывает LoadingTestScope.LoadObjects()
119 Возвращает true
```

<a id="sym-1356742"></a>

## FLoadingTests_RecursiveLoads_FromPostLoad_ThreadSafe::RunTest::__anon574833600302

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 100 · function

```
FLoadingTests_RecursiveLoads_FromPostLoad_ThreadSafe::RunTest::__anon574833600302(const UAsyncLoadingTests_Shared* Object)
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — []
101 Возвращает true
```

<a id="sym-1356743"></a>

## FLoadingTests_RecursiveLoads_FromPostLoad_ThreadSafe::RunTest::__anon574833600402

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 108 · function

```
FLoadingTests_RecursiveLoads_FromPostLoad_ThreadSafe::RunTest::__anon574833600402(UAsyncLoadingTests_Shared* Object)
```

Лямбда AST · строки 108–114

```
107 Захват лямбды — [this]
110 Если (UObject* Obj = Object->SoftReference.LoadSynchronous())
112   Вызывает TestFalse(TEXT("Sync loads inside thread-safe postload of objects that are thread-safe to postload should be fully loaded"), Obj->HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad))
```

<a id="sym-1356744"></a>

## FLoadingTests_RecursiveLoads_FromPostLoad_ThreadUnsafe::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 131 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FLoadingTests_RecursiveLoads_FromPostLoad_ThreadUnsafe,FLoadingTests_RecursiveLoads_Base,TEXT ("System.Engine.Loading.RecursiveLoads.FromPostLoad_ThreadUnsafe"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_RecursiveLoads_FromPostLoad_ThreadUnsafe::RunTest(const FString & Parameters)
```

AST · строки 131–173

```
133 Объявляет — FLoadingTestsScope LoadingTestScope(this);
136 Вызывает UAsyncLoadingTests_Shared::OnIsPostLoadThreadSafe.BindLambda( [](const UAsyncLoadingTests_Shared* Object) { return Object->GetPathName() == FLoadingTestsScope::ObjectPath1; } )
143 Вызывает UAsyncLoadingTests_Shared::OnPostLoad.BindLambda( [this](UAsyncLoadingTests_Shared* Object) { if (Object->GetPathName() == FLoadingTestsScope::ObjectPath1) { if (IsAsyncLoadingMultithreaded()) { TestFalse(TEXT("Thread-safe postloads should get called from the async loading thread when it is active"), IsInGameThread()); } if (UObject* Obj = Object->SoftReference.LoadSynchronous()) { TestTrue(TEXT("Sync loads of non thread-safe objects from thread-safe postload should be deserialized"), !Obj->HasAnyFlags(RF_NeedLoad)); // Since the Object returned will continue to postload on the game-thread, we can't verify the RF_NeedPostLoad flag as we could race // trying to look at the value depending on its state on the game-thread. // What we can do is verify below that postload is called from the game-thread on the object } } else { TestTrue(TEXT("Sync loads of non thread-safe objects from thread-safe postload should have their postload deferred on the game-thread"), IsInGameThread()); } } )
170 Вызывает LoadingTestScope.LoadObjects()
172 Возвращает true
```

<a id="sym-1356745"></a>

## FLoadingTests_RecursiveLoads_FromPostLoad_ThreadUnsafe::RunTest::__anon574833600502

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 138 · function

```
FLoadingTests_RecursiveLoads_FromPostLoad_ThreadUnsafe::RunTest::__anon574833600502(const UAsyncLoadingTests_Shared* Object)
```

Лямбда AST · строки 138–140

```
137 Захват лямбды — []
139 Возвращает Object->GetPathName() == FLoadingTestsScope::ObjectPath1
```

<a id="sym-1356746"></a>

## FLoadingTests_RecursiveLoads_FromPostLoad_ThreadUnsafe::RunTest::__anon574833600602

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 145 · function

```
FLoadingTests_RecursiveLoads_FromPostLoad_ThreadUnsafe::RunTest::__anon574833600602(UAsyncLoadingTests_Shared* Object)
```

Лямбда AST · строки 145–167

```
144 Захват лямбды — [this]
146 Если (Object->GetPathName() == FLoadingTestsScope::ObjectPath1)
148   Если (IsAsyncLoadingMultithreaded())
150     Вызывает TestFalse(TEXT("Thread-safe postloads should get called from the async loading thread when it is active"), IsInGameThread())
153   Если (UObject* Obj = Object->SoftReference.LoadSynchronous())
155     Вызывает TestTrue(TEXT("Sync loads of non thread-safe objects from thread-safe postload should be deserialized"), !Obj->HasAnyFlags(RF_NeedLoad))
163 Иначе
165   Вызывает TestTrue(TEXT("Sync loads of non thread-safe objects from thread-safe postload should have their postload deferred on the game-thread"), IsInGameThread())
```

<a id="sym-1356747"></a>

## FLoadingTests_RecursiveLoads_FromDeferredPostLoad::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 184 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FLoadingTests_RecursiveLoads_FromDeferredPostLoad,FLoadingTests_RecursiveLoads_Base,TEXT ("System.Engine.Loading.RecursiveLoads.FromDeferredPostLoad"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_RecursiveLoads_FromDeferredPostLoad::RunTest(const FString & Parameters)
```

AST · строки 184–201

```
186 Объявляет — FLoadingTestsScope LoadingTestScope(this);
188 Вызывает UAsyncLoadingTests_Shared::OnPostLoad.BindLambda( [this](UAsyncLoadingTests_Shared* Object) { if (UObject* Obj = Object->SoftReference.LoadSynchronous()) { TestFalse(TEXT("Recursive loads in postload should be fully loaded"), Obj->HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad)); } } )
198 Вызывает LoadingTestScope.LoadObjects()
200 Возвращает true
```

<a id="sym-1356748"></a>

## FLoadingTests_RecursiveLoads_FromDeferredPostLoad::RunTest::__anon574833600702

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 190 · function

```
FLoadingTests_RecursiveLoads_FromDeferredPostLoad::RunTest::__anon574833600702(UAsyncLoadingTests_Shared* Object)
```

Лямбда AST · строки 190–195

```
189 Захват лямбды — [this]
191 Если (UObject* Obj = Object->SoftReference.LoadSynchronous())
193   Вызывает TestFalse(TEXT("Recursive loads in postload should be fully loaded"), Obj->HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad))
```

<a id="sym-1356749"></a>

## FLoadingTests_RecursiveLoads_FullFlushFrom_Serialize::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 212 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FLoadingTests_RecursiveLoads_FullFlushFrom_Serialize,FLoadingTests_RecursiveLoads_Base,TEXT ("System.Engine.Loading.RecursiveLoads.FullFlushFrom.Serialize"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_RecursiveLoads_FullFlushFrom_Serialize::RunTest(const FString & Parameters)
```

AST · строки 212–271

```
214 Объявляет — FLoadingTestsScope LoadingTestScope(this);
216 Вызывает AddExpectedMessage(TEXT("to avoid deadlock when it was recursively flushed by package"), EAutomationExpectedErrorFlags::Contains)
218 Объявляет — UE::FManualResetEvent PostLoadEvent;
219 Объявляет — std::atomic<bool> bHasBeenPostloaded = false;
220 Объявляет — std::atomic<bool> bIsMultithreadedLoading = false;
222 Вызывает UAsyncLoadingTests_Shared::OnPostLoad.BindLambda( [this, &PostLoadEvent, &bHasBeenPostloaded, &bIsMultithreadedLoading](UAsyncLoadingTests_Shared* Object) { if (Object->GetPathName() == FLoadingTestsScope::ObjectPath2) { check(IsInGameThread()); if (bIsMultithreadedLoading) { // If we run with ALT enabled, we want just enough time to make sure the flush // can return before this function exits, proving that we're not waiting on postload // during serialize. PostLoadEvent.WaitFor(UE::FMonotonicTimeSpan::FromSeconds(1.0)); } bHasBeenPostloaded = true; } } )
242 Объявляет — int32 RequestId = 0;
243 Вызывает UAsyncLoadingTests_Shared::OnSerialize.BindLambda( [this, &RequestId, &PostLoadEvent, &bHasBeenPostloaded, &bIsMultithreadedLoading](FArchive& Ar, UAsyncLoadingTests_Shared* Object) { // Do not try to flush ourself as this would lead to a fatal error :) // Just flush Package2 when we're in Package1 if (Ar.IsLoading() && Object->GetPathName() == FLoadingTestsScope::ObjectPath1) { bIsMultithreadedLoading = !IsInGameThread(); // Flush the requestId that has been created outside of the recursive load. This request // should be a full request and flushing it should result in an error being reported. FlushAsyncLoading(RequestId); UAsyncLoadingTests_Shared* Object2 = FindObject<UAsyncLoadingTests_Shared>(nullptr, FLoadingTestsScope::ObjectPath2); TestFalse(TEXT("The object should be serialized"), Object2->HasAnyFlags(RF_NeedLoad)); TestFalse(TEXT("The object should not have been postloaded"), bHasBeenPostloaded); PostLoadEvent.Notify(); } } )
266 Записывает в RequestId значение LoadPackageAsync(FLoadingTestsScope::PackagePath2)
268 Вызывает LoadingTestScope.LoadObjects()
270 Возвращает true
```

<a id="sym-1356750"></a>

## FLoadingTests_RecursiveLoads_FullFlushFrom_Serialize::RunTest::__anon574833600802

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 224 · function

```
FLoadingTests_RecursiveLoads_FullFlushFrom_Serialize::RunTest::__anon574833600802(UAsyncLoadingTests_Shared* Object)
```

Лямбда AST · строки 224–239

```
223 Захват лямбды — [this, &PostLoadEvent, &bHasBeenPostloaded, &bIsMultithreadedLoading]
225 Если (Object->GetPathName() == FLoadingTestsScope::ObjectPath2)
227   Вызывает check(IsInGameThread())
229   Если (bIsMultithreadedLoading)
234     Вызывает PostLoadEvent.WaitFor(UE::FMonotonicTimeSpan::FromSeconds(1.0))
237   Записывает в bHasBeenPostloaded значение true
```

<a id="sym-1356751"></a>

## FLoadingTests_RecursiveLoads_FullFlushFrom_Serialize::RunTest::__anon574833600902

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 245 · function

```
FLoadingTests_RecursiveLoads_FullFlushFrom_Serialize::RunTest::__anon574833600902(FArchive& Ar, UAsyncLoadingTests_Shared* Object)
```

Лямбда AST · строки 245–262

```
244 Захват лямбды — [this, &RequestId, &PostLoadEvent, &bHasBeenPostloaded, &bIsMultithreadedLoading]
248 Если (Ar.IsLoading() && Object->GetPathName() == FLoadingTestsScope::ObjectPath1)
250   Записывает в bIsMultithreadedLoading значение !IsInGameThread()
254   Вызывает FlushAsyncLoading(RequestId)
256   Объявляет — UAsyncLoadingTests_Shared* Object2 = FindObject<UAsyncLoadingTests_Shared>(nullptr, FLoadingTestsScope::ObjectPath2);
257   Вызывает TestFalse(TEXT("The object should be serialized"), Object2->HasAnyFlags(RF_NeedLoad))
258   Вызывает TestFalse(TEXT("The object should not have been postloaded"), bHasBeenPostloaded)
260   Вызывает PostLoadEvent.Notify()
```

<a id="sym-1356752"></a>

## FLoadingTests_RecursiveLoads_FullFlushFrom_PostLoad::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 279 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FLoadingTests_RecursiveLoads_FullFlushFrom_PostLoad,FLoadingTests_RecursiveLoads_Base,TEXT ("System.Engine.Loading.RecursiveLoads.FullFlushFrom.Postload"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_RecursiveLoads_FullFlushFrom_PostLoad::RunTest(const FString & Parameters)
```

AST · строки 279–307

```
281 Объявляет — FLoadingTestsScope LoadingTestScope(this);
283 Объявляет — int32 RequestId = 0;
284 Вызывает UAsyncLoadingTests_Shared::OnPostLoad.BindLambda( [this, &RequestId](UAsyncLoadingTests_Shared* Object) { // Do not try to flush ourself as this would lead to a fatal error :) // Just flush Package2 when we're in Package1 if (Object->GetPathName() == FLoadingTestsScope::ObjectPath1) { // Flush the requestId that has been created outside of the recursive load. This request // should be a full request and flushing it should result in an error being reported. FlushAsyncLoading(RequestId); UAsyncLoadingTests_Shared* Object2 = FindObject<UAsyncLoadingTests_Shared>(nullptr, FLoadingTestsScope::ObjectPath2); TestFalse(TEXT("The object should be serialized and postloaded"), Object2->HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad)); } } )
302 Записывает в RequestId значение LoadPackageAsync(FLoadingTestsScope::PackagePath2)
304 Вызывает LoadingTestScope.LoadObjects()
306 Возвращает true
```

<a id="sym-1356753"></a>

## FLoadingTests_RecursiveLoads_FullFlushFrom_PostLoad::RunTest::__anon574833600a02

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 286 · function

```
FLoadingTests_RecursiveLoads_FullFlushFrom_PostLoad::RunTest::__anon574833600a02(UAsyncLoadingTests_Shared* Object)
```

Лямбда AST · строки 286–298

```
285 Захват лямбды — [this, &RequestId]
289 Если (Object->GetPathName() == FLoadingTestsScope::ObjectPath1)
293   Вызывает FlushAsyncLoading(RequestId)
295   Объявляет — UAsyncLoadingTests_Shared* Object2 = FindObject<UAsyncLoadingTests_Shared>(nullptr, FLoadingTestsScope::ObjectPath2);
296   Вызывает TestFalse(TEXT("The object should be serialized and postloaded"), Object2->HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad))
```

<a id="sym-1356754"></a>

## FLoadingTests_RecursiveLoads_FullFlushFrom_CompletionCallback::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 315 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FLoadingTests_RecursiveLoads_FullFlushFrom_CompletionCallback,FLoadingTests_RecursiveLoads_Base,TEXT ("System.Engine.Loading.RecursiveLoads.FullFlushFrom.CompletionCallback"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_RecursiveLoads_FullFlushFrom_CompletionCallback::RunTest(const FString & Parameters)
```

AST · строки 315–349

```
317 Объявляет — FLoadingTestsScope LoadingTestScope(this);
319 Объявляет — bool bIsCallback1Called = false;
320 Объявляет — bool bIsCallback2Called = false;
321 Объявляет — int32 RequestId1 = 0;
324 Записывает в RequestId1 значение LoadPackageAsync(FLoadingTestsScope::PackagePath1, FLoadPackageAsyncDelegate::CreateLambda( [this, &bIsCallback1Called, &bIsCallback2Called](const FName& LoadedPackageName, UPackage* LoadedPackage, EAsyncLoadingResult::Type Result) { bIsCallback1Called = true; int32 RequestId2 = LoadPackageAsync(FLoadingTestsScope::PackagePath2, FLoadPackageAsyncDelegate::CreateLambda( [&bIsCallback2Called](const FName& LoadedPackageName, UPackage* LoadedPackage, EAsyncLoadingResult::Type Result) { bIsCallback2Called = true; } )); FlushAsyncLoading(RequestId2); TestTrue(TEXT("Callback function 2 should have been called"), bIsCallback2Called); } ))
344 Вызывает FlushAsyncLoading(RequestId1)
345 Вызывает TestTrue(TEXT("Callback function 1 should have been called"), bIsCallback1Called)
346 Вызывает TestTrue(TEXT("Callback function 2 should have been called"), bIsCallback2Called)
348 Возвращает true
```

<a id="sym-1356755"></a>

## FLoadingTests_RecursiveLoads_FullFlushFrom_CompletionCallback::RunTest::__anon574833600b02

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 327 · function

```
FLoadingTests_RecursiveLoads_FullFlushFrom_CompletionCallback::RunTest::__anon574833600b02(const FName& LoadedPackageName, UPackage* LoadedPackage, EAsyncLoadingResult::Type Result)
```

Лямбда AST · строки 327–341

```
326 Захват лямбды — [this, &bIsCallback1Called, &bIsCallback2Called]
328 Записывает в bIsCallback1Called значение true
330 Объявляет — int32 RequestId2 = LoadPackageAsync(FLoadingTestsScope::PackagePath2, FLoadPackageAsyncDelegate::CreateLambda( [&bIsCallback2Called](const FName& LoadedPackageName, UPackage* LoadedPackage, EAsyncLoadingResult::Type Result) { bIsCallback2Called = true; } ));
339 Вызывает FlushAsyncLoading(RequestId2)
340 Вызывает TestTrue(TEXT("Callback function 2 should have been called"), bIsCallback2Called)
```

<a id="sym-1356756"></a>

## FLoadingTests_RecursiveLoads_FullFlushFrom_CompletionCallback::RunTest::__anon574833600b02::__anon574833600c02

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 334 · function

```
FLoadingTests_RecursiveLoads_FullFlushFrom_CompletionCallback::RunTest::__anon574833600b02::__anon574833600c02(const FName& LoadedPackageName, UPackage* LoadedPackage, EAsyncLoadingResult::Type Result)
```

Лямбда AST · строки 334–336

```
333 Захват лямбды — [&bIsCallback2Called]
335 Записывает в bIsCallback2Called значение true
```

<a id="sym-1356757"></a>

## FLoadingTests_RecursiveLoads_FromBothSerializeAndPostLoad::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 358 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FLoadingTests_RecursiveLoads_FromBothSerializeAndPostLoad,FLoadingTests_RecursiveLoads_Base,TEXT ("System.Engine.Loading.RecursiveLoads.FromBothSerializeAndPostLoad"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_RecursiveLoads_FromBothSerializeAndPostLoad::RunTest(const FString & Parameters)
```

AST · строки 358–458

```
360 Объявляет — FLoadingTestsScope LoadingTestScope(this, [](FLoadingTestsScope& TestScope) { TestScope.DefaultMutateObjects(); } );
367 Объявляет — std::atomic<bool> PartialLoadAchieved = false;
368 Объявляет — UE::FManualResetEvent Event;
369 Объявляет — int32 SerializeCount = 0;
371 Объявляет — UE::FManualResetEvent PostLoadEvent;
372 Объявляет — std::atomic<bool> bHasBeenPostloaded = false;
373 Объявляет — std::atomic<bool> bIsMultithreadedLoading = false;
376 Вызывает UAsyncLoadingTests_Shared::OnSerialize.BindLambda( [this, &LoadingTestScope, &PartialLoadAchieved, &Event, &SerializeCount, &bHasBeenPostloaded, &PostLoadEvent, &bIsMultithreadedLoading](FArchive& Ar, UAsyncLoadingTests_Shared* Object) { if (Ar.IsLoading() && Object->GetPathName() == FLoadingTestsScope::ObjectPath1) { SerializeCount++; check(SerializeCount == 1); bIsMultithreadedLoading = !IsInGameThread(); // Loading Object2 while being in Object1 serialize should trigger partial load of Object2 if (UObject* Obj = Object->SoftReference.LoadSynchronous()) { TestTrue(TEXT("Recursive loads in serialize should be deserialized"), !Obj->HasAnyFlags(RF_NeedLoad)); if (!IsInGameThread()) { TestFalse(TEXT("Recursive loads in serialize skip thread-unsafe postloads when run from the ALT"), bHasBeenPostloaded); } PostLoadEvent.Notify(); PartialLoadAchieved = true; // When everything runs on GT, we will have no choice but to use the whole time // but when running with ALT, we will be able to resolve earlier as the GT will // unlock us sooner. Event.WaitFor(UE::FMonotonicTimeSpan::FromSeconds(1.0f)); } } } )
408 Вызывает UAsyncLoadingTests_Shared::OnPostLoad.BindLambda( [this, &LoadingTestScope, &bHasBeenPostloaded, &PostLoadEvent, &bIsMultithreadedLoading](UAsyncLoadingTests_Shared* Object) { if (Object->GetPathName() == FLoadingTestsScope::ObjectPath2) { check(IsInGameThread()); if (bIsMultithreadedLoading) { // If we run with ALT enabled, we want just enough time to make sure the flush // can return before this function exits, proving that we're not waiting on postload // during serialize. PostLoadEvent.WaitFor(UE::FMonotonicTimeSpan::FromSeconds(1.0)); } bHasBeenPostloaded = true; } if (Object->GetPathName() == FLoadingTestsScope::ObjectPath3) { // Trying to load Package2 completely while being in package 3 postload should be able to succeed // even if the Package2 is now a dynamic import of Package1. if (UObject* Obj = LoadObject<UObject>(nullptr, LoadingTestScope.ObjectPath2)) { TestTrue(TEXT("Recursive loads in postload should be deserialized"), !Obj->HasAnyFlags(RF_NeedLoad)); TestTrue(TEXT("Recursive loads in postload should be able to postload"), !Obj->HasAnyFlags(RF_NeedPostLoad)); } } } )
439 Объявляет — int32 Request1 = LoadPackageAsync(LoadingTestScope.PackagePath1);
443 Цикл с условием — while (!PartialLoadAchieved)
445   Вызывает ProcessAsyncLoadingUntilComplete([&PartialLoadAchieved](){ return PartialLoadAchieved.load(); }, 0.1f)
449 Объявляет — int32 Request2 = LoadPackageAsync(LoadingTestScope.PackagePath3);
452 Вызывает Event.Notify()
454 Вызывает FlushAsyncLoading(Request2)
455 Вызывает FlushAsyncLoading(Request1)
457 Возвращает true
```

<a id="sym-1356758"></a>

## FLoadingTests_RecursiveLoads_FromBothSerializeAndPostLoad::RunTest::__anon574833600d02

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 362 · function

```
FLoadingTests_RecursiveLoads_FromBothSerializeAndPostLoad::RunTest::__anon574833600d02(FLoadingTestsScope& TestScope)
```

Лямбда AST · строки 362–364

```
361 Захват лямбды — []
363 Вызывает TestScope.DefaultMutateObjects()
```

<a id="sym-1356759"></a>

## FLoadingTests_RecursiveLoads_FromBothSerializeAndPostLoad::RunTest::__anon574833600e02

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 378 · function

```
FLoadingTests_RecursiveLoads_FromBothSerializeAndPostLoad::RunTest::__anon574833600e02(FArchive& Ar, UAsyncLoadingTests_Shared* Object)
```

Лямбда AST · строки 378–404

```
377 Захват лямбды — [this, &LoadingTestScope, &PartialLoadAchieved, &Event, &SerializeCount, &bHasBeenPostloaded, &PostLoadEvent, &bIsMultithreadedLoading]
379 Если (Ar.IsLoading() && Object->GetPathName() == FLoadingTestsScope::ObjectPath1)
381   Операция — SerializeCount++
382   Вызывает check(SerializeCount == 1)
383   Записывает в bIsMultithreadedLoading значение !IsInGameThread()
386   Если (UObject* Obj = Object->SoftReference.LoadSynchronous())
388     Вызывает TestTrue(TEXT("Recursive loads in serialize should be deserialized"), !Obj->HasAnyFlags(RF_NeedLoad))
389     Если (!IsInGameThread())
391       Вызывает TestFalse(TEXT("Recursive loads in serialize skip thread-unsafe postloads when run from the ALT"), bHasBeenPostloaded)
394     Вызывает PostLoadEvent.Notify()
396     Записывает в PartialLoadAchieved значение true
401     Вызывает Event.WaitFor(UE::FMonotonicTimeSpan::FromSeconds(1.0f))
```

<a id="sym-1356760"></a>

## FLoadingTests_RecursiveLoads_FromBothSerializeAndPostLoad::RunTest::__anon574833600f02

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 410 · function

```
FLoadingTests_RecursiveLoads_FromBothSerializeAndPostLoad::RunTest::__anon574833600f02(UAsyncLoadingTests_Shared* Object)
```

Лямбда AST · строки 410–436

```
409 Захват лямбды — [this, &LoadingTestScope, &bHasBeenPostloaded, &PostLoadEvent, &bIsMultithreadedLoading]
411 Если (Object->GetPathName() == FLoadingTestsScope::ObjectPath2)
413   Вызывает check(IsInGameThread())
415   Если (bIsMultithreadedLoading)
420     Вызывает PostLoadEvent.WaitFor(UE::FMonotonicTimeSpan::FromSeconds(1.0))
423   Записывает в bHasBeenPostloaded значение true
426 Если (Object->GetPathName() == FLoadingTestsScope::ObjectPath3)
430   Если (UObject* Obj = LoadObject<UObject>(nullptr, LoadingTestScope.ObjectPath2))
432     Вызывает TestTrue(TEXT("Recursive loads in postload should be deserialized"), !Obj->HasAnyFlags(RF_NeedLoad))
433     Вызывает TestTrue(TEXT("Recursive loads in postload should be able to postload"), !Obj->HasAnyFlags(RF_NeedPostLoad))
```

<a id="sym-1356761"></a>

## FLoadingTests_RecursiveLoads_FromBothSerializeAndPostLoad::RunTest::__anon574833601002

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 445 · function

```
FLoadingTests_RecursiveLoads_FromBothSerializeAndPostLoad::RunTest::__anon574833601002()
```

Лямбда AST · строки 445–445

```
445 Захват лямбды — [&PartialLoadAchieved]
445 Возвращает PartialLoadAchieved.load()
```

<a id="sym-1356762"></a>

## FLoadingTests_RecursiveLoads_LoadSelfFromPostLoad_Direct::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 469 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FLoadingTests_RecursiveLoads_LoadSelfFromPostLoad_Direct,FLoadingTests_RecursiveLoads_Base,TEXT ("System.Engine.Loading.RecursiveLoads.LoadSelfFromPostLoad_Direct"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_RecursiveLoads_LoadSelfFromPostLoad_Direct::RunTest(const FString & Parameters)
```

AST · строки 469–498

```
471 Объявляет — FLoadingTestsScope LoadingTestScope(this, [](FLoadingTestsScope& TestScope) { TestScope.Object1->SoftReference = TestScope.Object1; } );
478 Вызывает UAsyncLoadingTests_Shared::OnPostLoad.BindLambda( [this](UAsyncLoadingTests_Shared* Object) { if (UObject* Obj = Object->SoftReference.LoadSynchronous()) { TestFalse(TEXT("Recursive loads in postload should be fully loaded"), Obj->HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad)); } } )
488 Вызывает LoadPackage(nullptr, LoadingTestScope.PackagePath1, LOAD_None)
490 Объявляет — UAsyncLoadingTests_Shared* LocalObject1 = FindObject<UAsyncLoadingTests_Shared>(nullptr, LoadingTestScope.ObjectPath1);
491 Вызывает TestTrue(TEXT("The object should have been properly loaded recursively"), LocalObject1 != nullptr)
492 Если (LocalObject1)
494   Вызывает TestFalse(TEXT("The object should have been properly loaded recursively"), LocalObject1->HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad))
497 Возвращает true
```

<a id="sym-1356763"></a>

## FLoadingTests_RecursiveLoads_LoadSelfFromPostLoad_Direct::RunTest::__anon574833601102

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 473 · function

```
FLoadingTests_RecursiveLoads_LoadSelfFromPostLoad_Direct::RunTest::__anon574833601102(FLoadingTestsScope& TestScope)
```

Лямбда AST · строки 473–475

```
472 Захват лямбды — []
474 Записывает в TestScope.Object1->SoftReference значение TestScope.Object1
```

<a id="sym-1356764"></a>

## FLoadingTests_RecursiveLoads_LoadSelfFromPostLoad_Direct::RunTest::__anon574833601202

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 480 · function

```
FLoadingTests_RecursiveLoads_LoadSelfFromPostLoad_Direct::RunTest::__anon574833601202(UAsyncLoadingTests_Shared* Object)
```

Лямбда AST · строки 480–485

```
479 Захват лямбды — [this]
481 Если (UObject* Obj = Object->SoftReference.LoadSynchronous())
483   Вызывает TestFalse(TEXT("Recursive loads in postload should be fully loaded"), Obj->HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad))
```

<a id="sym-1356765"></a>

## FLoadingTests_RecursiveLoads_LoadSelfFromPostLoad_Indirect::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 506 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FLoadingTests_RecursiveLoads_LoadSelfFromPostLoad_Indirect,FLoadingTests_RecursiveLoads_Base,TEXT ("System.Engine.Loading.RecursiveLoads.LoadSelfFromPostLoad_Indirect"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_RecursiveLoads_LoadSelfFromPostLoad_Indirect::RunTest(const FString & Parameters)
```

AST · строки 506–544

```
508 Объявляет — FLoadingTestsScope LoadingTestScope(this, [](FLoadingTestsScope& TestScope) { // Soft-circular reference back to Object1 TestScope.Object1->SoftReference = TestScope.Object2; TestScope.Object2->HardReference = TestScope.Object1; } );
517 Вызывает UAsyncLoadingTests_Shared::OnPostLoad.BindLambda( [this](UAsyncLoadingTests_Shared* Object) { if (UObject* Obj = Object->SoftReference.LoadSynchronous()) { TestFalse(TEXT("Recursive loads in postload should be fully loaded"), Obj->HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad)); } } )
527 Вызывает LoadPackage(nullptr, LoadingTestScope.PackagePath1, LOAD_None)
529 Объявляет — UAsyncLoadingTests_Shared* LocalObject1 = FindObject<UAsyncLoadingTests_Shared>(nullptr, LoadingTestScope.ObjectPath1);
530 Вызывает TestTrue(TEXT("The object should have been properly loaded recursively"), LocalObject1 != nullptr)
531 Если (LocalObject1)
533   Вызывает TestFalse(TEXT("The object should have been properly loaded recursively"), LocalObject1->HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad))
536 Объявляет — UAsyncLoadingTests_Shared* LocalObject2 = FindObject<UAsyncLoadingTests_Shared>(nullptr, LoadingTestScope.ObjectPath2);
537 Вызывает TestTrue(TEXT("The object should have been properly loaded recursively"), LocalObject2 != nullptr)
538 Если (LocalObject2)
540   Вызывает TestFalse(TEXT("The object should have been properly loaded recursively"), LocalObject2->HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad))
543 Возвращает true
```

<a id="sym-1356766"></a>

## FLoadingTests_RecursiveLoads_LoadSelfFromPostLoad_Indirect::RunTest::__anon574833601302

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 510 · function

```
FLoadingTests_RecursiveLoads_LoadSelfFromPostLoad_Indirect::RunTest::__anon574833601302(FLoadingTestsScope& TestScope)
```

Лямбда AST · строки 510–514

```
509 Захват лямбды — []
512 Записывает в TestScope.Object1->SoftReference значение TestScope.Object2
513 Записывает в TestScope.Object2->HardReference значение TestScope.Object1
```

<a id="sym-1356767"></a>

## FLoadingTests_RecursiveLoads_LoadSelfFromPostLoad_Indirect::RunTest::__anon574833601402

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_RecursiveLoads.cpp, строка 519 · function

```
FLoadingTests_RecursiveLoads_LoadSelfFromPostLoad_Indirect::RunTest::__anon574833601402(UAsyncLoadingTests_Shared* Object)
```

Лямбда AST · строки 519–524

```
518 Захват лямбды — [this]
520 Если (UObject* Obj = Object->SoftReference.LoadSynchronous())
522   Вызывает TestFalse(TEXT("Recursive loads in postload should be fully loaded"), Obj->HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad))
```

<a id="sym-1356768"></a>

## FLoadingTests_Renames_Base::DoRenameTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Renames.cpp, строка 18 · function

```
void FLoadingTests_Renames_Base::DoRenameTest(bool bWithSave,bool bWithGC)
```

AST · строки 18–78

```
21 Объявляет — auto MutateObjects = [](FLoadingTestsScope& Scope) { Scope.Object1->HardReference = Scope.Object2; };
27 Объявляет — FLoadingTestsScope LoadingTestScope(this, MutateObjects);
29 Объявляет — UAsyncLoadingTests_Shared* Object2 = LoadObject<UAsyncLoadingTests_Shared>(nullptr, FLoadingTestsScope::ObjectPath2);
33 Объявляет — UPackage* NewPackage = LoadingTestScope.CreatePackage();
34 Вызывает Object2->Rename(nullptr, NewPackage)
36 Объявляет — FString MovedObjectName = Object2->GetFullName();
38 Если (bWithSave)
40   Вызывает LoadingTestScope.SavePackages()
43 Если (bWithGC)
45   Вызывает LoadingTestScope.GarbageCollect()
49 Объявляет — UAsyncLoadingTests_Shared* Object1 = LoadObject<UAsyncLoadingTests_Shared>(nullptr, FLoadingTestsScope::ObjectPath1);
51 Вызывает TestNotEqual<UObject*>("Object1 should have been loaded", Object1, nullptr)
52 Если (Object1)
54   Вызывает TestNotEqual<UObject*>("Object1's hard reference should have been loaded", Object1->HardReference, nullptr)
56   Если (Object1->HardReference)
58     Вызывает TestEqual("Object1's hard reference object name should be the moved object", Object1->HardReference.GetFullName(), MovedObjectName)
63 Объявляет — UPackage* Package = LoadPackage(nullptr, FLoadingTestsScope::PackagePath2, LOAD_None);
65 Вызывает TestNotEqual<UObject*>("Package should have been loaded", Package, nullptr)
66 Если (Package)
68   Вызывает TestEqual("Package name is wrong", Package->GetPathName(), FLoadingTestsScope::PackagePath2)
71 Записывает в Object2 значение LoadObject<UAsyncLoadingTests_Shared>(nullptr, FLoadingTestsScope::ObjectPath2)
73 Вызывает TestNotEqual<UObject*>("Object should have been loaded", Object2, nullptr)
74 Если (Object2)
76   Вызывает TestEqual("Object name is wrong", Object2->GetFullName(), MovedObjectName)
```

<a id="sym-1356769"></a>

## FLoadingTests_Renames_Base::DoRenameTest::__anon0f0fbea00102

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Renames.cpp, строка 23 · function

```
FLoadingTests_Renames_Base::DoRenameTest::__anon0f0fbea00102(FLoadingTestsScope& Scope)
```

Лямбда AST · строки 23–25

```
22 Захват лямбды — []
24 Записывает в Scope.Object1->HardReference значение Scope.Object2
```

<a id="sym-1356770"></a>

## FLoadingTests_Renames_ObjectMovedToAnotherPackage_InMemory::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Renames.cpp, строка 90 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FLoadingTests_Renames_ObjectMovedToAnotherPackage_InMemory,FLoadingTests_Renames_Base,TEXT ("System.Engine.Loading.Renames.ObjectMovedToAnotherPackage.InMemory"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_Renames_ObjectMovedToAnotherPackage_InMemory::RunTest(const FString & Parameters)
```

AST · строки 90–97

```
92 Объявляет — static constexpr bool bWithSave = false;
93 Объявляет — static constexpr bool bWithGC = false;
94 Вызывает DoRenameTest(bWithSave, bWithGC)
96 Возвращает true
```

<a id="sym-1356771"></a>

## FLoadingTests_Renames_ObjectMovedToAnotherPackage_OnDisk::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Renames.cpp, строка 108 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FLoadingTests_Renames_ObjectMovedToAnotherPackage_OnDisk,FLoadingTests_Renames_Base,TEXT ("System.Engine.Loading.Renames.ObjectMovedToAnotherPackage.OnDisk"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_Renames_ObjectMovedToAnotherPackage_OnDisk::RunTest(const FString & Parameters)
```

AST · строки 108–115

```
110 Объявляет — static constexpr bool bWithSave = true;
111 Объявляет — static constexpr bool bWithGC = false;
112 Вызывает DoRenameTest(bWithSave, bWithGC)
114 Возвращает true
```

<a id="sym-1356772"></a>

## FLoadingTests_Renames_ObjectMovedToAnotherPackage_OnDiskReload::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Renames.cpp, строка 126 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FLoadingTests_Renames_ObjectMovedToAnotherPackage_OnDiskReload,FLoadingTests_Renames_Base,TEXT ("System.Engine.Loading.Renames.ObjectMovedToAnotherPackage.OnDiskReload"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_Renames_ObjectMovedToAnotherPackage_OnDiskReload::RunTest(const FString & Parameters)
```

AST · строки 126–133

```
128 Объявляет — static constexpr bool bWithSave = true;
129 Объявляет — static constexpr bool bWithGC = true;
130 Вызывает DoRenameTest(bWithSave, bWithGC)
132 Возвращает true
```

<a id="sym-1356773"></a>

## FLoadingTests_Renames_ImportReplacedObject::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Renames.cpp, строка 138 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FLoadingTests_Renames_ImportReplacedObject,TEXT ("System.Engine.Loading.Renames.ImportReplacedObject"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_Renames_ImportReplacedObject::RunTest(const FString & Parameters)
```

AST · строки 138–178

```
141 Объявляет — auto MutateObjects = [](FLoadingTestsScope& Scope) { Scope.Object2->HardReference = Scope.Object1; };
147 Объявляет — FLoadingTestsScope LoadingTestScope(this, MutateObjects);
150 Объявляет — UPackage* ParentPackage = LoadPackage(nullptr, FLoadingTestsScope::PackagePath1, LOAD_None);
153 Объявляет — UAsyncLoadingTests_Shared* Parent = FindObject<UAsyncLoadingTests_Shared>(nullptr, FLoadingTestsScope::ObjectPath1);
154 Вызывает TestNotNull(TEXT("Expected to be able to load our Parent object"), Parent)
156 Объявляет — FName OriginalName = Parent->GetFName();
157 Вызывает Parent->Rename(TEXT("TRASH_TestObject"), nullptr, REN_DontCreateRedirectors)
158 Вызывает Parent->ClearFlags(RF_Standalone)
159 Вызывает Parent->MarkAsGarbage()
162 Объявляет — UAsyncLoadingTests_Shared* ReplacementObject = NewObject<UAsyncLoadingTests_Shared>(ParentPackage, OriginalName);
163 Объявляет — UAsyncLoadingTests_Shared* NewParent = FindObject<UAsyncLoadingTests_Shared>(nullptr, FLoadingTestsScope::ObjectPath1);
164 Вызывает TestEqual(TEXT("Expect new object named ontop of orignal object name to be the same instance"), ReplacementObject, NewParent)
167 Вызывает LoadPackage(nullptr, FLoadingTestsScope::PackagePath2, LOAD_None)
169 Объявляет — UAsyncLoadingTests_Shared* Child = FindObject<UAsyncLoadingTests_Shared>(nullptr, FLoadingTestsScope::ObjectPath2);
170 Вызывает TestNotNull(TEXT("Expected to be able to load our Child object"), Child)
171 Вызывает TestEqual(TEXT("Expected Child package to import the new renamed Parent object, not the trashed object or a new object create from disk."), Cast<UAsyncLoadingTests_Shared>(Child->HardReference), NewParent)
173 Вызывает ReplacementObject->ClearFlags(RF_Standalone)
174 Вызывает ReplacementObject->MarkAsGarbage()
176 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
177 Возвращает true
```

<a id="sym-1356774"></a>

## FLoadingTests_Renames_ImportReplacedObject::RunTest::__anon0f0fbea00202

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Renames.cpp, строка 143 · function

```
FLoadingTests_Renames_ImportReplacedObject::RunTest::__anon0f0fbea00202(FLoadingTestsScope& Scope)
```

Лямбда AST · строки 143–145

```
142 Захват лямбды — []
144 Записывает в Scope.Object2->HardReference значение Scope.Object1
```

<a id="sym-1356775"></a>

## FLoadingTests_Renames_ImportRenamedObjectReloadsImport::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Renames.cpp, строка 181 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FLoadingTests_Renames_ImportRenamedObjectReloadsImport,TEXT ("System.Engine.Loading.Renames.ImportRenamedObjectReloadsImport"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_Renames_ImportRenamedObjectReloadsImport::RunTest(const FString & Parameters)
```

AST · строки 181–220

```
184 Объявляет — auto MutateObjects = [](FLoadingTestsScope& Scope) { Scope.Object2->HardReference = Scope.Object1; };
190 Объявляет — FLoadingTestsScope LoadingTestScope(this, MutateObjects);
193 Объявляет — UPackage* ParentPackage = LoadPackage(nullptr, FLoadingTestsScope::PackagePath1, LOAD_None);
196 Объявляет — UAsyncLoadingTests_Shared* Parent = FindObject<UAsyncLoadingTests_Shared>(nullptr, FLoadingTestsScope::ObjectPath1);
197 Вызывает TestNotNull(TEXT("Expected to be able to load our Parent object"), Parent)
199 Объявляет — FName OriginalName = Parent->GetFName();
200 Вызывает Parent->Rename(TEXT("TRASH_TestObject"), nullptr, REN_DontCreateRedirectors)
201 Вызывает Parent->ClearFlags(RF_Standalone)
202 Вызывает Parent->MarkAsGarbage()
204 Объявляет — UAsyncLoadingTests_Shared* ReloadedParent = FindObject<UAsyncLoadingTests_Shared>(nullptr, FLoadingTestsScope::ObjectPath1);
205 Вызывает TestNull(TEXT("Expected to be able Parent to no longer exist at the name FLoadingTestsScope::ObjectPath1"), ReloadedParent)
208 Вызывает LoadPackage(nullptr, FLoadingTestsScope::PackagePath2, LOAD_None)
210 Объявляет — UAsyncLoadingTests_Shared* Child = FindObject<UAsyncLoadingTests_Shared>(nullptr, FLoadingTestsScope::ObjectPath2);
211 Вызывает TestNotNull(TEXT("Expected to be able to load our Child object"), Child)
213 Записывает в ReloadedParent значение FindObject<UAsyncLoadingTests_Shared>(nullptr, FLoadingTestsScope::ObjectPath1)
214 Вызывает TestNotNull(TEXT("Expected to be able to load our ReloadedParent object"), ReloadedParent)
216 Вызывает TestEqual(TEXT("Expected Child package to import the renamed Parent object"), Cast<UAsyncLoadingTests_Shared>(Child->HardReference), ReloadedParent)
217 Вызывает TestNotEqual(TEXT("Expected the reloaded parent to be a new instance and not the trashed parent object"), Parent, ReloadedParent)
219 Возвращает true
```

<a id="sym-1356776"></a>

## FLoadingTests_Renames_ImportRenamedObjectReloadsImport::RunTest::__anon0f0fbea00302

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Renames.cpp, строка 186 · function

```
FLoadingTests_Renames_ImportRenamedObjectReloadsImport::RunTest::__anon0f0fbea00302(FLoadingTestsScope& Scope)
```

Лямбда AST · строки 186–188

```
185 Захват лямбды — []
187 Записывает в Scope.Object2->HardReference значение Scope.Object1
```

<a id="sym-1356777"></a>

## FLoadingTestsScope::CreateObjects

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Shared.cpp, строка 22 · function

```
void FLoadingTestsScope::CreateObjects()
```

AST · строки 22–35

```
24 Записывает в Package1 значение CreatePackage()
25 Записывает в Object1 значение NewObject<UAsyncLoadingTests_Shared>(Package1, ObjectName, RF_Public | RF_Standalone)
27 Записывает в Package2 значение CreatePackage()
28 Записывает в Object2 значение NewObject<UAsyncLoadingTests_Shared>(Package2, ObjectName, RF_Public | RF_Standalone)
30 Записывает в Package3 значение CreatePackage()
31 Записывает в Object3 значение NewObject<UAsyncLoadingTests_Shared>(Package3, ObjectName, RF_Public | RF_Standalone)
33 Записывает в Package4 значение CreatePackage()
34 Записывает в Object4 значение NewObject<UAsyncLoadingTests_Shared>(Package4, ObjectName, RF_Public | RF_Standalone)
```

<a id="sym-1356778"></a>

## FLoadingTestsScope::DefaultMutateObjects

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Shared.cpp, строка 37 · function

```
void FLoadingTestsScope::DefaultMutateObjects()
```

Выполняет присваивание Object1->SoftReference из Object2. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–41

```
40 Записывает в Object1->SoftReference значение Object2
```

<a id="sym-1356779"></a>

## FLoadingTestsScope::SavePackages

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Shared.cpp, строка 43 · function

```
void FLoadingTestsScope::SavePackages()
```

AST · строки 43–62

```
46 Перебор — for (const FString& PackageName : PackageNames)
48   Если (UPackage* Package = FindObject<UPackage>(nullptr, *PackageName))
50     Вызывает Package->MarkAsFullyLoaded()
55 Перебор — for (const FString& PackageName : PackageNames)
57   Если (UPackage* Package = FindObject<UPackage>(nullptr, *PackageName))
59     Вызывает check(UPackage::SavePackage(Package, nullptr, *FPackageName::LongPackageNameToFilename(*PackageName, FPackageName::GetAssetPackageExtension()), FSavePackageArgs()))
```

<a id="sym-1356780"></a>

## FLoadingTestsScope::GarbageCollect

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Shared.cpp, строка 64 · function

```
void FLoadingTestsScope::GarbageCollect()
```

Передаёт управление GarbageCollect с аргументами PackageNames, AutomationTest. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает GarbageCollect(PackageNames, AutomationTest)
```

<a id="sym-1356781"></a>

## FLoadingTestsScope::GarbageCollect

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Shared.cpp, строка 69 · function

```
void FLoadingTestsScope::GarbageCollect(const TArray<FString> & PackageNames,FAutomationTestBase & AutomationTest)
```

AST · строки 69–110

```
71 Объявляет — TArray<FString> ObjectPaths;
74 Перебор — for (const FString& PackageName : PackageNames)
76   Если (UPackage* Package = FindObject<UPackage>(nullptr, *PackageName))
78     Вызывает ObjectPaths.Add(PackageName)
80     Вызывает ForEachObjectWithPackage(Package, [&ObjectPaths](UObject* Object) { ObjectPaths.Add(Object->GetPathName()); Object->ClearFlags(RF_Standalone); return true; } )
92 Перебор — for (const FString& ObjectPath : ObjectPaths)
94   Вызывает AutomationTest.TestTrue(FString::Printf(TEXT("%s should be present in memory"), *ObjectPath), FindObject<UObject>(nullptr, *ObjectPath) != nullptr)
99 Объявляет — TGuardValue<bool> GuardIsInitialLoad(GIsInitialLoad, false);
102 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
106 Перебор — for (const FString& ObjectPath : ObjectPaths)
108   Вызывает AutomationTest.TestTrue(FString::Printf(TEXT("%s should have been garbage collected"), *ObjectPath), FindObject<UObject>(nullptr, *ObjectPath) == nullptr)
```

<a id="sym-1356782"></a>

## FLoadingTestsScope::GarbageCollect::__anon7bde852c0102

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Shared.cpp, строка 82 · function

```
FLoadingTestsScope::GarbageCollect::__anon7bde852c0102(UObject* Object)
```

Лямбда AST · строки 82–86

```
81 Захват лямбды — [&ObjectPaths]
83 Вызывает ObjectPaths.Add(Object->GetPathName())
84 Вызывает Object->ClearFlags(RF_Standalone)
85 Возвращает true
```

<a id="sym-1356783"></a>

## FLoadingTestsScope::LoadObjects

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Shared.cpp, строка 112 · function

```
void FLoadingTestsScope::LoadObjects()
```

AST · строки 112–122

```
114 Вызывает LoadPackage(nullptr, PackagePath1, LOAD_None)
116 Объявляет — UAsyncLoadingTests_Shared* LocalObject1 = FindObject<UAsyncLoadingTests_Shared>(nullptr, ObjectPath1);
117 Вызывает AutomationTest.TestTrue(TEXT("The object should have been properly loaded recursively"), LocalObject1 != nullptr)
118 Если (LocalObject1)
120   Вызывает AutomationTest.TestFalse(TEXT("The object should have been properly loaded recursively"), LocalObject1->HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad))
```

<a id="sym-1356784"></a>

## FLoadingTestsScope::CleanupObjects

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Shared.cpp, строка 124 · function

```
void FLoadingTestsScope::CleanupObjects()
```

AST · строки 124–151

```
129 Ветка препроцессора — #if WITH_EDITOR
130   Перебор — for (const FString& PackageName : PackageNames)
132     Объявляет — FSoftObjectPath ObjectPath(PackageName + TEXT(".") + ObjectName);
133     Вызывает GRedirectCollector.RemoveAssetPathRedirection(ObjectPath)
137 Вызывает GarbageCollect()
140 Перебор — for (const FString& PackageName : PackageNames)
142   Объявляет — FString FilePath = FPackageName::LongPackageNameToFilename(PackageName, FPackageName::GetAssetPackageExtension());
143   Вызывает IFileManager::Get().Delete(*FilePath)
146 Вызывает UAsyncLoadingTests_Shared::OnConstruct.Unbind()
147 Вызывает UAsyncLoadingTests_Shared::OnPostLoad.Unbind()
148 Вызывает UAsyncLoadingTests_Shared::OnSerialize.Unbind()
149 Вызывает UAsyncLoadingTests_Shared::OnIsPostLoadThreadSafe.Unbind()
150 Вызывает UAsyncLoadingTests_Shared::OnIsReadyForAsyncPostLoad.Unbind()
```

<a id="sym-1356785"></a>

## LoadingTestsUtils::IsAssetSuitableForTests

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Shared.cpp, строка 157 · function

```
bool LoadingTestsUtils::IsAssetSuitableForTests(const FAssetData & AssetData)
```

AST · строки 157–176

```
159 Объявляет — FString PackageName = AssetData.PackageName.ToString();
163 Если (!PackageName.StartsWith(TEXT("/Engine/")) && !PackageName.StartsWith(TEXT("/Game/")))
165   Возвращает false
170 Если (PackageName.StartsWith(TEXT("/Game/Tests/WorldPartition")))
172   Возвращает false
175 Возвращает true
```

<a id="sym-1356786"></a>

## FLoadingTests_Timeouts_Postload::RunTest

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Timeouts.cpp, строка 15 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FLoadingTests_Timeouts_Postload,TEXT ("System.Engine.Loading.Timeouts.Postload"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadingTests_Timeouts_Postload::RunTest(const FString & Parameters)
```

AST · строки 15–49

```
17 Объявляет — FLoadingTestsScope LoadingTestScope(this);
19 Объявляет — UE::FManualResetEvent PostLoadWaitEvent;
21 Объявляет — int32 PostLoadCount = 0;
22 Вызывает UAsyncLoadingTests_Shared::OnPostLoad.BindLambda( [this, &PostLoadCount](UAsyncLoadingTests_Shared* Object) { PostLoadCount++; FPlatformProcess::Sleep(1.5); } )
31 Вызывает LoadPackageAsync(FLoadingTestsScope::PackagePath1)
32 Вызывает LoadPackageAsync(FLoadingTestsScope::PackagePath2)
35 Объявляет — EAsyncPackageState::Type State = ProcessAsyncLoadingUntilComplete([&PostLoadCount]() { return PostLoadCount == 2; }, 1.0);
38 Вызывает TestEqual("Async loading should have timed out", State, EAsyncPackageState::TimeOut)
39 Вызывает TestEqual("Only the first package should have been postloaded due to the timeout", PostLoadCount, 1)
42 Записывает в State значение ProcessAsyncLoadingUntilComplete([&PostLoadCount]() { return PostLoadCount == 2; }, 5.0)
45 Вызывает TestTrue("Async loading should not have timeout on the second wait", State == EAsyncPackageState::Complete || State == EAsyncPackageState::PendingImports)
46 Вызывает TestEqual("All packages should have been postloaded by now", PostLoadCount, 2)
48 Возвращает true
```

<a id="sym-1356787"></a>

## FLoadingTests_Timeouts_Postload::RunTest::__anone588478f0102

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Timeouts.cpp, строка 24 · function

```
FLoadingTests_Timeouts_Postload::RunTest::__anone588478f0102(UAsyncLoadingTests_Shared* Object)
```

Лямбда AST · строки 24–27

```
23 Захват лямбды — [this, &PostLoadCount]
25 Операция — PostLoadCount++
26 Вызывает FPlatformProcess::Sleep(1.5)
```

<a id="sym-1356788"></a>

## FLoadingTests_Timeouts_Postload::RunTest::__anone588478f0202

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Timeouts.cpp, строка 35 · function

```
FLoadingTests_Timeouts_Postload::RunTest::__anone588478f0202()
```

Лямбда AST · строки 35–35

```
35 Захват лямбды — [&PostLoadCount]
35 Возвращает PostLoadCount == 2
```

<a id="sym-1356789"></a>

## FLoadingTests_Timeouts_Postload::RunTest::__anone588478f0302

Source/Runtime/Engine/Private/Tests/Loading/AsyncLoadingTests_Timeouts.cpp, строка 42 · function

```
FLoadingTests_Timeouts_Postload::RunTest::__anone588478f0302()
```

Лямбда AST · строки 42–42

```
42 Захват лямбды — [&PostLoadCount]
42 Возвращает PostLoadCount == 2
```

<a id="sym-1356790"></a>

## UnattendedLoadTestImpl::TThreadSafeQueue::TThreadSafeQueue

Source/Runtime/Engine/Private/Tests/Loading/UnattendedAsyncLoadingTests.cpp, строка 26 · function

```
UnattendedLoadTestImpl::TThreadSafeQueue::TThreadSafeQueue(TArray<T> && InArray)
```

AST · строки 26–29

```
27 Инициализирует — : Array(MoveTemp(InArray))
28 Пустое тело функции.
```

<a id="sym-1356791"></a>

## UnattendedLoadTestImpl::TThreadSafeQueue::Dequeue

Source/Runtime/Engine/Private/Tests/Loading/UnattendedAsyncLoadingTests.cpp, строка 31 · function

```
bool UnattendedLoadTestImpl::TThreadSafeQueue::Dequeue(T & OutName)
```

AST · строки 31–41

```
33 Объявляет — FWriteScopeLock Scope(Lock);
34 Если (Array.IsEmpty())
36   Возвращает false
39 Записывает в OutName значение Array.Pop(EAllowShrinking::No)
40 Возвращает true
```

<a id="sym-1356792"></a>

## UnattendedLoadTestImpl::TThreadSafeQueue::Num

Source/Runtime/Engine/Private/Tests/Loading/UnattendedAsyncLoadingTests.cpp, строка 43 · function

```
int32 UnattendedLoadTestImpl::TThreadSafeQueue::Num() const
```

AST · строки 43–47

```
45 Объявляет — FReadScopeLock Scope(Lock);
46 Возвращает Array.Num()
```

<a id="sym-1356793"></a>

## UnattendedLoadTestImpl::FExecutionCheck::FExecutionCheck

Source/Runtime/Engine/Private/Tests/Loading/UnattendedAsyncLoadingTests.cpp, строка 64 · prototype

```
UnattendedLoadTestImpl::FExecutionCheck::FExecutionCheck()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1356794"></a>

## UnattendedLoadTestImpl::FExecutionCheck::~FExecutionCheck

Source/Runtime/Engine/Private/Tests/Loading/UnattendedAsyncLoadingTests.cpp, строка 65 · function

```
UnattendedLoadTestImpl::FExecutionCheck::~FExecutionCheck()
```

Передаёт управление check с аргументами ExecutionState == EExecutionCheck::Executed || ExecutionState == EExecutionCheck::MovedFrom. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает check(ExecutionState == EExecutionCheck::Executed || ExecutionState == EExecutionCheck::MovedFrom)
```

<a id="sym-1356795"></a>

## UnattendedLoadTestImpl::FExecutionCheck::FExecutionCheck

Source/Runtime/Engine/Private/Tests/Loading/UnattendedAsyncLoadingTests.cpp, строка 69 · function

```
UnattendedLoadTestImpl::FExecutionCheck::FExecutionCheck(const FExecutionCheck &)
```

AST · строки 69–72

```
71 Вызывает checkf(false, TEXT("Delegate should be moved, not copied"))
```

<a id="sym-1356796"></a>

## UnattendedLoadTestImpl::FExecutionCheck::operator =

Source/Runtime/Engine/Private/Tests/Loading/UnattendedAsyncLoadingTests.cpp, строка 73 · function

```
FExecutionCheck & UnattendedLoadTestImpl::FExecutionCheck::operator =(const FExecutionCheck &)
```

Границы Ctags · строки 73–77

```
75 Вызывает checkf(false, TEXT("Delegate should be moved, not copied"))
76 Возвращает *this
```

<a id="sym-1356797"></a>

## UnattendedLoadTestImpl::FExecutionCheck::FExecutionCheck

Source/Runtime/Engine/Private/Tests/Loading/UnattendedAsyncLoadingTests.cpp, строка 78 · function

```
UnattendedLoadTestImpl::FExecutionCheck::FExecutionCheck(FExecutionCheck && Other)
```

AST · строки 78–83

```
80 Вызывает checkf(ExecutionState != EExecutionCheck::Executed, TEXT("Probably don't want to move from an executed object"))
81 Записывает в ExecutionState значение Other.ExecutionState
82 Записывает в Other.ExecutionState значение EExecutionCheck::MovedFrom
```

<a id="sym-1356798"></a>

## UnattendedLoadTestImpl::FExecutionCheck::operator =

Source/Runtime/Engine/Private/Tests/Loading/UnattendedAsyncLoadingTests.cpp, строка 84 · function

```
FExecutionCheck & UnattendedLoadTestImpl::FExecutionCheck::operator =(FExecutionCheck && Other)
```

Границы Ctags · строки 84–89

```
86 Объявляет — FExecutionCheck Temp = MoveTemp(Other);
87 Вызывает Swap(Temp, *this)
88 Возвращает *this
```

<a id="sym-1356799"></a>

## UnattendedLoadTestImpl::FExecutionCheck::SetHasBeenExecuted

Source/Runtime/Engine/Private/Tests/Loading/UnattendedAsyncLoadingTests.cpp, строка 90 · function

```
void UnattendedLoadTestImpl::FExecutionCheck::SetHasBeenExecuted()
```

AST · строки 90–94

```
92 Вызывает check(ExecutionState != EExecutionCheck::MovedFrom)
93 Записывает в ExecutionState значение EExecutionCheck::Executed
```

<a id="sym-1356800"></a>

## UnattendedLoadTestImpl::FExecutionCheck::HasBeenExecuted

Source/Runtime/Engine/Private/Tests/Loading/UnattendedAsyncLoadingTests.cpp, строка 95 · function

```
bool UnattendedLoadTestImpl::FExecutionCheck::HasBeenExecuted() const
```

Результат определяет оператор == для левого операнда ExecutionState и правого операнда EExecutionCheck::Executed.

AST · строки 95–95

```
95 Возвращает ExecutionState == EExecutionCheck::Executed
```

<a id="sym-1356801"></a>

## UnattendedLoadTestImpl::FUnattendedLoader::LoadNextPackage

Source/Runtime/Engine/Private/Tests/Loading/UnattendedAsyncLoadingTests.cpp, строка 105 · function

```
void UnattendedLoadTestImpl::FUnattendedLoader::LoadNextPackage()
```

AST · строки 105–164

```
107 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LoadNextPackage)
109 Объявляет — FName PackageName;
110 Если (PackagesToLoad.Dequeue(PackageName))
112   Вызывает UE_LOGF(LogTemp, Display, "Loading %ls (Remaining: %d)", *PackageName.ToString(), PackagesToLoad.Num())
113   Вызывает LoadPackageAsync(PackageName.ToString(), { .ProgressDelegate = MakeShared<FLoadPackageAsyncProgressDelegate>( FLoadPackageAsyncProgressDelegate::DelegateType::CreateLambda( [this, ExecutionCheck = FExecutionCheck()](FLoadPackageAsyncProgressParams& Params) mutable { // If we already triggered the next load from this callback, don't do anything else
									if (ExecutionCheck.HasBeenExecuted())
									{
										return;
									}
							
									switch (Params.ProgressType)
									{
										// Filter out some progress types as we wait until later to start loading the next package
										case EAsyncLoadingProgress::Started:
											[[fallthrough]];
										case EAsyncLoadingProgress::Read:
											return;

										// Whenever we receive a progress type that indicate the request has finished being processed
										// we schedule the next package to be loaded.
										// LoadNextPackage is thread-safe when using zenloader, so we can run directly from the
										// callback even if it comes from the ALT thread.
										case EAsyncLoadingProgress::Failed:
											[[fallthrough]];
										case EAsyncLoadingProgress::FullyLoaded:
											[[fallthrough]];
										case EAsyncLoadingProgress::Serialized:
											// Serialized is an intermediate state that happens just before postloading but it generally
											// indicate that what's left to be processed needs to happen on the game-thread. // This event is expected to be called directly from ALT, so this is a perfect place to // schedule the next load in our unattended test. LoadNextPackage(); // We expect further progress to happen on the same package, so we set this // to make sure only one package gets scheduled per load request. ExecutionCheck.SetHasBeenExecuted(); break; default: checkNoEntry(); break; } })) } )
159 Иначе
161   Вызывает UE_LOGF(LogTemp, Display, "Loading finished")
162   Записывает в bFinished значение true
```

<a id="sym-1356802"></a>

## UnattendedLoadTestImpl::FUnattendedLoader::LoadNextPackage::__anon08871ce20102

Source/Runtime/Engine/Private/Tests/Loading/UnattendedAsyncLoadingTests.cpp, строка 118 · function

```
UnattendedLoadTestImpl::FUnattendedLoader::LoadNextPackage::__anon08871ce20102(FLoadPackageAsyncProgressParams& Params)
```

Лямбда AST · строки 118–155

```
117 Захват лямбды — [this, ExecutionCheck = FExecutionCheck()]
120 Если (ExecutionCheck.HasBeenExecuted())
122   Завершает вызов без значения
125 Выбор ветви — switch (Params.ProgressType)
128   Ветка EAsyncLoadingProgress::Started
129     Операция — [[fallthrough]];
130   Ветка EAsyncLoadingProgress::Read
131     Завершает вызов без значения
137   Ветка EAsyncLoadingProgress::Failed
138     Операция — [[fallthrough]];
139   Ветка EAsyncLoadingProgress::FullyLoaded
140     Операция — [[fallthrough]];
141   Ветка EAsyncLoadingProgress::Serialized
146     Вызывает LoadNextPackage()
149     Вызывает ExecutionCheck.SetHasBeenExecuted()
150     Выходит из ближайшего цикла или switch — break;
151   Ветка default
152     Вызывает checkNoEntry()
153     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1356803"></a>

## UnattendedLoadTestImpl::FUnattendedLoader::FUnattendedLoader

Source/Runtime/Engine/Private/Tests/Loading/UnattendedAsyncLoadingTests.cpp, строка 166 · function

```
UnattendedLoadTestImpl::FUnattendedLoader::FUnattendedLoader(TArray<FName> && InPackagesToLoad)
```

AST · строки 166–170

```
167 Инициализирует — : PackagesToLoad(MoveTemp(InPackagesToLoad))
169 Вызывает LoadNextPackage()
```

<a id="sym-1356804"></a>

## UnattendedLoadTestImpl::FUnattendedLoader::HasFinished

Source/Runtime/Engine/Private/Tests/Loading/UnattendedAsyncLoadingTests.cpp, строка 172 · function

```
bool UnattendedLoadTestImpl::FUnattendedLoader::HasFinished() const
```

AST · строки 172–175

```
174 Возвращает bFinished
```

<a id="sym-1356805"></a>

## FUnattendedLoadingTest::RunTest

Source/Runtime/Engine/Private/Tests/Loading/UnattendedAsyncLoadingTests.cpp, строка 185 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FUnattendedLoadingTest,TEXT (TEST_NAME_ROOT".UnattendedAsyncLoadingTest"),EAutomationTestFlags::ClientContext|EAutomationTestFlags::EngineFilter)bool FUnattendedLoadingTest::RunTest(const FString & Parameters)
```

AST · строки 185–229

```
187 Объявляет — using namespace UnattendedLoadTestImpl;
190 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(FName("AssetRegistry")).Get();
191 Вызывает AssetRegistry.WaitForCompletion()
194 Объявляет — constexpr int32 MaxPackageCount = 5000;
196 Объявляет — TSet<FName> UniquePackages;
197 Вызывает AssetRegistry.EnumerateAllAssets( [&UniquePackages](const FAssetData& AssetData) { if (UniquePackages.Num() < MaxPackageCount) { if (LoadingTestsUtils::IsAssetSuitableForTests(AssetData)) { UniquePackages.FindOrAdd(AssetData.PackageName); } return true; } return false; }, UE::AssetRegistry::EEnumerateAssetsFlags::OnlyOnDiskAssets )
219 Объявляет — FUnattendedLoader Loader(UniquePackages.Array());
223 Цикл с условием — while (GetNumAsyncPackages() != 0 || !Loader.HasFinished())
225   Вызывает ProcessAsyncLoading(true/*bUseTimeLimit*/, false/*bUseFullTimeLimit*/, 1.0f)
228 Возвращает true
```

<a id="sym-1356806"></a>

## FUnattendedLoadingTest::RunTest::__anon08871ce20202

Source/Runtime/Engine/Private/Tests/Loading/UnattendedAsyncLoadingTests.cpp, строка 199 · function

```
FUnattendedLoadingTest::RunTest::__anon08871ce20202(const FAssetData& AssetData)
```

Лямбда AST · строки 199–211

```
198 Захват лямбды — [&UniquePackages]
200 Если (UniquePackages.Num() < MaxPackageCount)
202   Если (LoadingTestsUtils::IsAssetSuitableForTests(AssetData))
204     Вызывает UniquePackages.FindOrAdd(AssetData.PackageName)
207   Возвращает true
210 Возвращает false
```

<a id="sym-1356807"></a>

## UE::Net::FScopedNetEmulationOverride::FScopedNetEmulationOverride

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 37 · function

```
UE::Net::FScopedNetEmulationOverride::FScopedNetEmulationOverride(UNetDriver * InNetDriver,const FPacketSimulationSettings & InSettings)
```

AST · строки 37–49

```
38 Инициализирует — : WeakNetDriver(InNetDriver) #if DO_ENABLE_NET_TEST , SavedSettings(InNetDriver->PacketSimulationSettings)
43 Ветка препроцессора — #if DO_ENABLE_NET_TEST
44   Записывает в InNetDriver->PacketSimulationSettings значение InSettings
45   Вызывает InNetDriver->OnPacketSimulationSettingsChanged()
46   Ветка препроцессора — #else
47     Вызывает ensureMsgf(false, TEXT("FScopedNetEmulationOverride will have no effect since DO_ENABLE_NET_TEST is not defined."))
```

<a id="sym-1356808"></a>

## UE::Net::FScopedNetEmulationOverride::~FScopedNetEmulationOverride

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 51 · function

```
UE::Net::FScopedNetEmulationOverride::~FScopedNetEmulationOverride()
```

AST · строки 51–61

```
53 Ветка препроцессора — #if DO_ENABLE_NET_TEST
54   Объявляет — UNetDriver* NetDriver = WeakNetDriver.Get();
55   Если (ensureMsgf(NetDriver, TEXT("~FScopedNetEmulationOverride: WeakNetDriver is invalid.")))
57     Записывает в NetDriver->PacketSimulationSettings значение SavedSettings
58     Вызывает NetDriver->OnPacketSimulationSettingsChanged()
```

<a id="sym-1356809"></a>

## UE::Net::IsClientConnected

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 65 · function

```
bool UE::Net::IsClientConnected(FTestWorldInstance & Instance)
```

AST · строки 65–85

```
67 Объявляет — UNetDriver* NetDriver = Instance.GetNetDriver();
68 Если (NetDriver && NetDriver->ServerConnection)
70   Если (NetDriver->ServerConnection->GetConnectionState() == USOCK_Open)
72     Возвращает true
75   Перебор — for (UChildConnection* ChildConnection : NetDriver->ServerConnection->Children)
77     Если (ChildConnection->GetConnectionState() != USOCK_Open)
79       Возвращает false
84 Возвращает false
```

<a id="sym-1356810"></a>

## UE::Net::IsServerConnected

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 87 · function

```
bool UE::Net::IsServerConnected(FTestWorldInstance & Instance)
```

AST · строки 87–112

```
89 Объявляет — UNetDriver* NetDriver = Instance.GetNetDriver();
90 Если (NetDriver)
92   Перебор — for (UNetConnection* Connection : NetDriver->ClientConnections)
94     Если (Connection->GetConnectionState() != USOCK_Open)
96       Возвращает false
99     Перебор — for (UChildConnection* ChildConnection : Connection->Children)
101       Если (ChildConnection->GetConnectionState() != USOCK_Open)
103         Возвращает false
108   Возвращает true
111 Возвращает false
```

<a id="sym-1356811"></a>

## UE::Net::FTestWorldInstance::CreateServer

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 114 · function

```
FTestWorldInstance UE::Net::FTestWorldInstance::CreateServer(const TCHAR * InURL,const EReplicationSystem ReplicationSystem)
```

AST · строки 114–156

```
116 Объявляет — const bool bPrevShouldUseIrisReplication = ShouldUseIrisReplication();
117 Если (ReplicationSystem == EReplicationSystem::Iris)
119   Вызывает SetUseIrisReplication(true)
121 Иначе
121   Если (ReplicationSystem == EReplicationSystem::Generic)
123     Вызывает SetUseIrisReplication(false)
126 Объявляет — FGameInstancePIEParameters ServerParams;
127 Записывает в ServerParams.bSimulateInEditor значение false
128 Записывает в ServerParams.bAnyBlueprintErrors значение false
129 Записывает в ServerParams.bStartInSpectatorMode значение false
130 Записывает в ServerParams.bRunAsDedicated значение true
131 Записывает в ServerParams.bIsPrimaryPIEClient значение false
132 Записывает в ServerParams.WorldFeatureLevel значение ERHIFeatureLevel::Num
133 Записывает в ServerParams.EditorPlaySettings значение nullptr
134 Записывает в ServerParams.NetMode значение PIE_ListenServer
135 Записывает в ServerParams.OverrideMapURL значение TEXT("/Engine/Maps/Entry")
137 Объявляет — FTestWorldInstance NewInstance(ServerParams);
141 Объявляет — FScopedNetTestPIERestoration PieScope;
142 Вызывает UE::SetPlayInEditorID(-1)
144 Объявляет — FURL LocalURL(nullptr, InURL, TRAVEL_Absolute);
145 Объявляет — FString BrowseError;
146 Объявляет — const EBrowseReturnVal::Type Result = GEngine->Browse(*NewInstance.GameInstance->GetWorldContext(), LocalURL, BrowseError);
147 Записывает в NewInstance.bIsLoaded значение (Result == EBrowseReturnVal::Success)
150 Если (ReplicationSystem != EReplicationSystem::Default)
152   Вызывает SetUseIrisReplication(bPrevShouldUseIrisReplication)
155 Возвращает NewInstance
```

<a id="sym-1356812"></a>

## UE::Net::FTestWorldInstance::CreateClient

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 158 · function

```
FTestWorldInstance UE::Net::FTestWorldInstance::CreateClient(int32 ServerPort,int32 NumLocalPlayers)
```

AST · строки 158–201

```
160 Объявляет — FGameInstancePIEParameters ClientParams;
161 Записывает в ClientParams.bSimulateInEditor значение false
162 Записывает в ClientParams.bAnyBlueprintErrors значение false
163 Записывает в ClientParams.bStartInSpectatorMode значение false
164 Записывает в ClientParams.bRunAsDedicated значение false
165 Записывает в ClientParams.bIsPrimaryPIEClient значение false
166 Записывает в ClientParams.WorldFeatureLevel значение ERHIFeatureLevel::Num
167 Записывает в ClientParams.EditorPlaySettings значение nullptr
168 Записывает в ClientParams.NetMode значение PIE_Client
170 Объявляет — FTestWorldInstance NewInstance(ClientParams);
172 Объявляет — FWorldContext* ClientWorldContext = NewInstance.GameInstance->GetWorldContext();
174 Объявляет — UGameViewportClient* ViewportClient = NewObject<UGameViewportClient>(GEngine, GEngine->GameViewportClientClass);
175 Вызывает ViewportClient->Init(*ClientWorldContext, NewInstance.GameInstance)
176 Записывает в ClientWorldContext->GameViewport значение ViewportClient
178 Объявляет — FString OutCreatePlayerError;
179 Вызывает ViewportClient->SetupInitialLocalPlayer(OutCreatePlayerError)
182 Объявляет — FScopedNetTestPIERestoration PieScope;
183 Вызывает UE::SetPlayInEditorID(-1)
184 Вызывает GEngine->BrowseToDefaultMap(*ClientWorldContext)
186 Объявляет — FString ClientURLString = FString::Format(TEXT("127.0.0.1:{0}"), { ServerPort });
188 Объявляет — FURL ClientURL(nullptr, *ClientURLString, TRAVEL_Absolute);
189 Объявляет — FString ClientBrowseError;
190 Объявляет — const EBrowseReturnVal::Type Result = GEngine->Browse(*ClientWorldContext, ClientURL, ClientBrowseError);
191 Записывает в NewInstance.bIsLoaded значение (Result == EBrowseReturnVal::Success)
194 Цикл — for (int32 LocalPlayerIndex = 1; LocalPlayerIndex < NumLocalPlayers; LocalPlayerIndex++)
196   Объявляет — FString Error;
197   Вызывает NewInstance.GameInstance->CreateLocalPlayer(LocalPlayerIndex, Error, true)
200 Возвращает NewInstance
```

<a id="sym-1356813"></a>

## UE::Net::FTestWorldInstance::CreateProxy

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 203 · function

```
FTestWorldInstance UE::Net::FTestWorldInstance::CreateProxy()
```

AST · строки 203–223

```
205 Объявляет — FGameInstancePIEParameters ServerParams;
206 Записывает в ServerParams.bSimulateInEditor значение false
207 Записывает в ServerParams.bAnyBlueprintErrors значение false
208 Записывает в ServerParams.bStartInSpectatorMode значение false
209 Записывает в ServerParams.bRunAsDedicated значение true
210 Записывает в ServerParams.bIsPrimaryPIEClient значение false
211 Записывает в ServerParams.WorldFeatureLevel значение ERHIFeatureLevel::Num
212 Записывает в ServerParams.EditorPlaySettings значение nullptr
213 Записывает в ServerParams.NetMode значение PIE_ListenServer
214 Записывает в ServerParams.OverrideMapURL значение TEXT("/Engine/Maps/Entry")
216 Объявляет — FTestWorldInstance NewInstance(ServerParams);
218 Объявляет — FURL LocalURL(nullptr, TEXT("/Engine/Maps/Entry?listen?NetDriverDef=ProxyNetDriver"), TRAVEL_Absolute);
219 Объявляет — FString BrowseError;
220 Вызывает GEngine->Browse(*NewInstance.GameInstance->GetWorldContext(), LocalURL, BrowseError)
222 Возвращает NewInstance
```

<a id="sym-1356814"></a>

## UE::Net::FTestWorldInstance::FTestWorldInstance

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 225 · function

```
UE::Net::FTestWorldInstance::FTestWorldInstance(const FGameInstancePIEParameters & InstanceParams)
```

AST · строки 225–233

```
227 Записывает в GameInstance значение NewObject<UGameInstance>(GEngine, UGameInstance::StaticClass())
228 Вызывает GameInstance->AddToRoot()
230 Вызывает GameInstance->InitializeForPlayInEditor(FindUnusedPIEInstance(), InstanceParams)
232 Объявляет — FWorldContext* WorldContext = GameInstance->GetWorldContext();
```

<a id="sym-1356815"></a>

## UE::Net::FTestWorldInstance::operator =

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 235 · function

```
FTestWorldInstance & UE::Net::FTestWorldInstance::operator =(FTestWorldInstance && Other)
```

Границы Ctags · строки 235–249

```
237 Если (this != &Other)
239   Вызывает Shutdown()
241   Записывает в GameInstance значение Other.GameInstance
242   Записывает в bIsLoaded значение Other.bIsLoaded
244   Записывает в Other.GameInstance значение nullptr
245   Записывает в Other.bIsLoaded значение false
248 Возвращает *this
```

<a id="sym-1356816"></a>

## UE::Net::FTestWorldInstance::~FTestWorldInstance

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 251 · function

```
UE::Net::FTestWorldInstance::~FTestWorldInstance()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 251–254

```
253 Вызывает Shutdown()
```

<a id="sym-1356817"></a>

## UE::Net::FTestWorldInstance::Shutdown

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 256 · function

```
void UE::Net::FTestWorldInstance::Shutdown()
```

AST · строки 256–294

```
258 Объявляет — UWorld* World = GetWorld();
259 Объявляет — FWorldContext* WorldContext = nullptr;
261 Если (World)
263   Объявляет — TGuardConsoleVariable<bool> CVarOverrideRPCSendWarnings(TEXT("net.Iris.EnableRPCSendWarnings"), false);
264   Вызывает World->EndPlay(EEndPlayReason::EndPlayInEditor)
267 Если (GameInstance)
269   Записывает в WorldContext значение GetWorldContext()
270   Вызывает GameInstance->Shutdown()
271   Вызывает GameInstance->RemoveFromRoot()
274 Если (World)
276   Вызывает GEngine->ShutdownWorldNetDriver(World)
279   Объявляет — UOnlineEngineInterface* Online = UOnlineEngineInterface::Get();
280   Если (Online && WorldContext)
282     Объявляет — FName OnlineIdentifier = Online->GetOnlineIdentifier(*WorldContext);
283     Если (Online->DoesInstanceExist(OnlineIdentifier))
285       Вызывает Online->ShutdownOnlineSubsystem(OnlineIdentifier)
286       Вызывает Online->DestroyOnlineSubsystem(OnlineIdentifier)
290   Объявляет — constexpr bool bInformEngineOfDestroyedWorld = true;
291   Вызывает World->DestroyWorld(bInformEngineOfDestroyedWorld)
292   Вызывает GEngine->DestroyWorldContext(World)
```

<a id="sym-1356818"></a>

## UE::Net::FTestWorldInstance::FindUnusedPIEInstance

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 296 · function

```
int32 UE::Net::FTestWorldInstance::FindUnusedPIEInstance()
```

AST · строки 296–310

```
298 Если (!GEngine)
300   Возвращает INDEX_NONE
303 Объявляет — int32 MaxUsedPIEInstance = INDEX_NONE;
304 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
306   Записывает в MaxUsedPIEInstance значение FMath::Max(MaxUsedPIEInstance, Context.PIEInstance)
309 Возвращает MaxUsedPIEInstance + 1
```

<a id="sym-1356819"></a>

## UE::Net::FTestWorldInstance::GetTestContext

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 312 · function

```
FTestWorldInstance::FContext UE::Net::FTestWorldInstance::GetTestContext() const
```

AST · строки 312–324

```
314 Объявляет — UReplicationSystem* RepSystem = GetNetDriver() ? GetNetDriver()->GetReplicationSystem() : nullptr;
315 Объявляет — UObjectReplicationBridge* RepBridge = RepSystem ? RepSystem->GetReplicationBridge() : nullptr;
317 Возвращает FContext { .World = GetWorld(), .NetDriver = GetNetDriver(), .IrisRepSystem = RepSystem, .IrisRepBridge = RepBridge, }
```

<a id="sym-1356820"></a>

## UE::Net::FTestWorldInstance::GetWorld

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 326 · function

```
UWorld * UE::Net::FTestWorldInstance::GetWorld() const
```

AST · строки 326–329

```
328 Возвращает GameInstance ? GameInstance->GetWorld() : nullptr
```

<a id="sym-1356821"></a>

## UE::Net::FTestWorldInstance::GetWorldContext

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 331 · function

```
FWorldContext * UE::Net::FTestWorldInstance::GetWorldContext() const
```

Возвращает результат GameInstance->GetWorldContext без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–334

```
333 Возвращает GameInstance->GetWorldContext()
```

<a id="sym-1356822"></a>

## UE::Net::FTestWorldInstance::GetNetDriver

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 336 · function

```
UNetDriver * UE::Net::FTestWorldInstance::GetNetDriver() const
```

AST · строки 336–340

```
338 Объявляет — UWorld* World = GetWorld();
339 Возвращает World ? World->GetNetDriver() : nullptr
```

<a id="sym-1356823"></a>

## UE::Net::FTestWorldInstance::Tick

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 342 · function

```
void UE::Net::FTestWorldInstance::Tick(float DeltaSeconds)
```

AST · строки 342–350

```
344 Вызывает GEngine->TickWorldTravel(*GetWorldContext(), DeltaSeconds)
345 Если (UWorld* World = GetWorld())
347   Вызывает World->Tick(LEVELTICK_All, DeltaSeconds)
348   Вызывает World->UpdateLevelStreaming()
```

<a id="sym-1356824"></a>

## UE::Net::FTestWorldInstance::GetPort

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 352 · function

```
int32 UE::Net::FTestWorldInstance::GetPort() const
```

AST · строки 352–366

```
354 Если (const UWorld* const World = GetWorld())
356   Если (UNetDriver* const NetDriver = World->GetNetDriver())
358     Если (NetDriver->GetLocalAddr().IsValid())
360       Возвращает NetDriver->GetLocalAddr()->GetPort()
365 Возвращает 0
```

<a id="sym-1356825"></a>

## UE::Net::FTestWorldInstance::LoadStreamingLevel

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 368 · function

```
void UE::Net::FTestWorldInstance::LoadStreamingLevel(FName LevelName)
```

AST · строки 368–375

```
370 Объявляет — FLatentActionInfo LoadLatentInfo;
371 Записывает в LoadLatentInfo.UUID значение LevelStreamRequestUUID++
372 Объявляет — constexpr bool bMakeVisibleAfterLoad = true;
373 Объявляет — constexpr bool bShouldBlockOnLoad = true;
374 Вызывает UGameplayStatics::LoadStreamLevel(GetWorld(), LevelName, bMakeVisibleAfterLoad, bShouldBlockOnLoad, LoadLatentInfo)
```

<a id="sym-1356826"></a>

## UE::Net::FTestWorldInstance::UnloadStreamingLevel

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 377 · function

```
void UE::Net::FTestWorldInstance::UnloadStreamingLevel(FName LevelName)
```

AST · строки 377–383

```
379 Объявляет — FLatentActionInfo UnloadLatentInfo;
380 Записывает в UnloadLatentInfo.UUID значение LevelStreamRequestUUID++
381 Объявляет — constexpr bool bShouldBlockOnUnload = true;
382 Вызывает UGameplayStatics::UnloadStreamLevel(GetWorld(), LevelName, UnloadLatentInfo, bShouldBlockOnUnload)
```

<a id="sym-1356827"></a>

## UE::Net::FTestWorlds::FTestWorlds

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 389 · function

```
UE::Net::FTestWorlds::FTestWorlds(const EReplicationSystem ReplicationSystem)
```

AST · строки 389–393

```
390 Инициализирует — : Server(true)
392 Записывает в Server значение FTestWorldInstance::CreateServer(TEXT("/Engine/Maps/Entry?listen?Game=/Script/Engine.GameMode"), ReplicationSystem)
```

<a id="sym-1356828"></a>

## UE::Net::FTestWorlds::FTestWorlds

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 395 · function

```
UE::Net::FTestWorlds::FTestWorlds(const FString & MapName,const FString & GameModeName,const EReplicationSystem ReplicationSystem)
```

AST · строки 395–401

```
396 Инициализирует — : Server(true)
398 Объявляет — FString URL = FString::Printf(TEXT("%s?listen?Game=%s"), *MapName, *GameModeName);
400 Записывает в Server значение FTestWorldInstance::CreateServer(*URL, ReplicationSystem)
```

<a id="sym-1356829"></a>

## UE::Net::FTestWorlds::FTestWorlds

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 403 · function

```
UE::Net::FTestWorlds::FTestWorlds(const TCHAR * ServerURL,const EReplicationSystem ReplicationSystem)
```

AST · строки 403–407

```
404 Инициализирует — : Server(true)
406 Записывает в Server значение FTestWorldInstance::CreateServer(ServerURL, ReplicationSystem)
```

<a id="sym-1356830"></a>

## UE::Net::FTestWorlds::~FTestWorlds

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 409 · function

```
UE::Net::FTestWorlds::~FTestWorlds()
```

AST · строки 409–411

```
410 Пустое тело функции.
```

<a id="sym-1356831"></a>

## UE::Net::FTestWorlds::SetTickInSeconds

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 413 · function

```
void UE::Net::FTestWorlds::SetTickInSeconds(float TickInSeconds)
```

Выполняет присваивание TickDeltaSeconds из TickInSeconds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 413–416

```
415 Записывает в TickDeltaSeconds значение TickInSeconds
```

<a id="sym-1356832"></a>

## UE::Net::FTestWorlds::CreateAndConnectClient

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 418 · function

```
bool UE::Net::FTestWorlds::CreateAndConnectClient()
```

AST · строки 418–423

```
420 Вызывает Clients.Emplace(FTestWorldInstance::CreateClient(Server.GetPort()))
421 Объявляет — const bool bConnected = WaitForClientConnect(Clients.Last());
422 Возвращает bConnected
```

<a id="sym-1356833"></a>

## UE::Net::FTestWorlds::ConnectNewClient

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 425 · function

```
int32 UE::Net::FTestWorlds::ConnectNewClient()
```

AST · строки 425–430

```
427 Вызывает Clients.Emplace(FTestWorldInstance::CreateClient(Server.GetPort()))
428 Объявляет — const bool bConnected = WaitForClientConnect(Clients.Last());
429 Возвращает bConnected ? (Clients.Num()-1) : INDEX_NONE
```

<a id="sym-1356834"></a>

## UE::Net::FTestWorlds::FindClientIdFromWorld

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 432 · function

```
int32 UE::Net::FTestWorlds::FindClientIdFromWorld(const UWorld * ClientWorld) const
```

AST · строки 432–440

```
434 Объявляет — const int32 Index = Clients.IndexOfByPredicate([ClientWorld](const FTestWorldInstance& ClientInstance) { return ClientInstance.GetWorld() == ClientWorld; });
439 Возвращает Index
```

<a id="sym-1356835"></a>

## UE::Net::FTestWorlds::FindClientIdFromWorld::__anona3a18bd40102

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 435 · function

```
UE::Net::FTestWorlds::FindClientIdFromWorld::__anona3a18bd40102(const FTestWorldInstance& ClientInstance)
```

Лямбда AST · строки 435–437

```
434 Захват лямбды — [ClientWorld]
436 Возвращает ClientInstance.GetWorld() == ClientWorld
```

<a id="sym-1356836"></a>

## UE::Net::FTestWorlds::GetClientContext

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 442 · function

```
FTestWorldInstance::FContext UE::Net::FTestWorlds::GetClientContext(int32 ClientId) const
```

AST · строки 442–450

```
444 Если (Clients.IsValidIndex(ClientId))
446   Возвращает Clients[ClientId].GetTestContext()
449 Возвращает {}
```

<a id="sym-1356837"></a>

## UE::Net::FTestWorlds::WaitForClientConnect

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 452 · function

```
bool UE::Net::FTestWorlds::WaitForClientConnect(FTestWorldInstance & Client)
```

AST · строки 452–471

```
454 Объявляет — bool bConnected = TickAllUntil([&Client]() { if (UWorld* World = Client.GetWorld()) { APlayerController* PC = World->GetFirstPlayerController(); return IsValid(PC) && (PC->GetLocalRole() == ROLE_AutonomousProxy); } return false; });
464 Если (bConnected)
466   Вызывает OnClientConnected.Broadcast(Client)
467   Вызывает UE_NET_TRACE_UPDATE_INSTANCE(Client.GetNetDriver()->GetNetTraceId(), false, *Description)
470 Возвращает bConnected
```

<a id="sym-1356838"></a>

## UE::Net::FTestWorlds::WaitForClientConnect::__anona3a18bd40202

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 455 · function

```
UE::Net::FTestWorlds::WaitForClientConnect::__anona3a18bd40202()
```

Лямбда AST · строки 455–462

```
454 Захват лямбды — [&Client]
456 Если (UWorld* World = Client.GetWorld())
458   Объявляет — APlayerController* PC = World->GetFirstPlayerController();
459   Возвращает IsValid(PC) && (PC->GetLocalRole() == ROLE_AutonomousProxy)
461 Возвращает false
```

<a id="sym-1356839"></a>

## UE::Net::FTestWorlds::SetDescription

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 473 · function

```
void UE::Net::FTestWorlds::SetDescription(const FString & InDescription)
```

AST · строки 473–490

```
475 Записывает в Description значение InDescription
477 Ветка препроцессора — #if UE_NET_TRACE_ENABLED
478   Если (Server.GetNetDriver())
480     Вызывает UE_NET_TRACE_UPDATE_INSTANCE(Server.GetNetDriver()->GetNetTraceId(), true, *Description)
482   Перебор — for (FTestWorldInstance& ClientIt : Clients)
484     Если (ClientIt.GetNetDriver())
486       Вызывает UE_NET_TRACE_UPDATE_INSTANCE(ClientIt.GetNetDriver()->GetNetTraceId(), false, *Description)
```

<a id="sym-1356840"></a>

## UE::Net::FTestWorlds::TickAll

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 492 · function

```
void UE::Net::FTestWorlds::TickAll(int32 NumTicks)
```

AST · строки 492–502

```
494 Вызывает PreTickAllDelegate.Broadcast()
496 Цикл — for (int32 i = 0; i < NumTicks; ++i)
498   Вызывает TickServer()
499   Вызывает TickClients()
500   Операция — GFrameCounter++
```

<a id="sym-1356841"></a>

## UE::Net::FTestWorlds::TickServer

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 504 · function

```
void UE::Net::FTestWorlds::TickServer()
```

Передаёт управление Server.Tick с аргументами TickDeltaSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 504–507

```
506 Вызывает Server.Tick(TickDeltaSeconds)
```

<a id="sym-1356842"></a>

## UE::Net::FTestWorlds::TickClients

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 509 · function

```
void UE::Net::FTestWorlds::TickClients()
```

AST · строки 509–515

```
511 Перебор — for (FTestWorldInstance& Client : Clients)
513   Вызывает Client.Tick(TickDeltaSeconds)
```

<a id="sym-1356843"></a>

## UE::Net::FTestWorlds::TickServerAndDrop

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 517 · function

```
void UE::Net::FTestWorlds::TickServerAndDrop()
```

AST · строки 517–531

```
519 Ветка препроцессора — #if DO_ENABLE_NET_TEST
520   Объявляет — UNetDriver* NetDriver = Server.GetNetDriver();
521   Записывает в NetDriver->PacketSimulationSettings.PktLoss значение 100
522   Вызывает NetDriver->OnPacketSimulationSettingsChanged()
524   Вызывает Server.Tick(TickDeltaSeconds)
526   Записывает в NetDriver->PacketSimulationSettings.PktLoss значение 0
527   Вызывает NetDriver->OnPacketSimulationSettingsChanged()
528   Ветка препроцессора — #else
529     Вызывает UE_LOGF(LogNet, Error, "FTestWorlds::TickServerAndDrop does not work called without NetDriver Simulation Settings")
```

<a id="sym-1356844"></a>

## UE::Net::FTestWorlds::TickClientsAndDrop

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 533 · function

```
void UE::Net::FTestWorlds::TickClientsAndDrop()
```

AST · строки 533–550

```
535 Ветка препроцессора — #if DO_ENABLE_NET_TEST
536   Перебор — for (FTestWorldInstance& Client : Clients)
538     Объявляет — UNetDriver* NetDriver = Client.GetNetDriver();
539     Записывает в NetDriver->PacketSimulationSettings.PktLoss значение 100
540     Вызывает NetDriver->OnPacketSimulationSettingsChanged()
542     Вызывает Client.Tick(TickDeltaSeconds)
544     Записывает в NetDriver->PacketSimulationSettings.PktLoss значение 0
545     Вызывает NetDriver->OnPacketSimulationSettingsChanged()
547   Ветка препроцессора — #else
548     Вызывает UE_LOGF(LogNet, Error, "FTestWorlds::TickClientsAndDrop does not work without NetDriver Simulation Settings")
```

<a id="sym-1356845"></a>

## UE::Net::FTestWorlds::TickServerAndDelay

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 552 · function

```
void UE::Net::FTestWorlds::TickServerAndDelay(uint32 NumFramesToDelay)
```

AST · строки 552–566

```
554 Ветка препроцессора — #if DO_ENABLE_NET_TEST
555   Объявляет — UNetDriver* NetDriver = Server.GetNetDriver();
556   Записывает в NetDriver->PacketSimulationSettings.PktFrameDelay значение NumFramesToDelay
557   Вызывает NetDriver->OnPacketSimulationSettingsChanged()
559   Вызывает Server.Tick(TickDeltaSeconds)
561   Записывает в NetDriver->PacketSimulationSettings.PktFrameDelay значение 0
562   Вызывает NetDriver->OnPacketSimulationSettingsChanged()
563   Ветка препроцессора — #else
564     Вызывает UE_LOGF(LogNet, Error, "FTestWorlds::TickServerAndDelay does not work without NetDriver Simulation Settings")
```

<a id="sym-1356846"></a>

## UE::Net::FTestWorlds::TickClientsAndDelay

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 568 · function

```
void UE::Net::FTestWorlds::TickClientsAndDelay(uint32 NumFramesToDelay)
```

AST · строки 568–585

```
570 Ветка препроцессора — #if DO_ENABLE_NET_TEST
571   Перебор — for (FTestWorldInstance& Client : Clients)
573     Объявляет — UNetDriver* NetDriver = Client.GetNetDriver();
574     Записывает в NetDriver->PacketSimulationSettings.PktFrameDelay значение NumFramesToDelay
575     Вызывает NetDriver->OnPacketSimulationSettingsChanged()
577     Вызывает Client.Tick(TickDeltaSeconds)
579     Записывает в NetDriver->PacketSimulationSettings.PktFrameDelay значение 0
580     Вызывает NetDriver->OnPacketSimulationSettingsChanged()
582   Ветка препроцессора — #else
583     Вызывает UE_LOGF(LogNet, Error, "FTestWorlds::TickClientsAndDelay does not work without NetDriver Simulation Settings")
```

<a id="sym-1356847"></a>

## UE::Net::FTestWorlds::GetServerPlayerControllerOfClient

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 587 · function

```
APlayerController * UE::Net::FTestWorlds::GetServerPlayerControllerOfClient(uint32 ClientIndex)
```

AST · строки 587–621

```
589 Если (Clients.IsValidIndex(ClientIndex) == false)
592   Возвращает nullptr
595 Объявляет — int32 PlayerId = -1;
598 Объявляет — APlayerController* ClientPC = Clients[ClientIndex].GetWorld()->GetFirstPlayerController();
599 Если (!ClientPC || !ClientPC->PlayerState)
601   Возвращает nullptr
604 Записывает в PlayerId значение ClientPC->PlayerState->GetPlayerId()
608 Объявляет — UWorld* ServerWorld = Server.GetWorld();
609 Цикл — for (FConstPlayerControllerIterator PCIter = ServerWorld->GetPlayerControllerIterator(); PCIter; ++PCIter)
611   Если (APlayerController* PC = PCIter->Get())
613     Если (PC->PlayerState && PC->PlayerState->GetPlayerId() == PlayerId)
615       Возвращает PC
620 Возвращает nullptr
```

<a id="sym-1356848"></a>

## UE::Net::FTestWorlds::MovePlayerToLocation

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 623 · function

```
void UE::Net::FTestWorlds::MovePlayerToLocation(uint32 ClientIndex,const FVector & Location)
```

AST · строки 623–640

```
625 Если (Clients.IsValidIndex(ClientIndex) == false)
627   Вызывает ensureMsgf(false, TEXT("No client exists for that index"))
628   Завершает вызов без значения
631 Объявляет — APlayerController* ClientPC = GetServerPlayerControllerOfClient(ClientIndex);
632 Если (!ClientPC)
634   Вызывает ensureMsgf(false, TEXT("No PlayerController found for this client"))
635   Завершает вызов без значения
638 Объявляет — AActor* ViewTarget = ClientPC->GetViewTarget();
639 Вызывает ViewTarget->SetActorLocation(Location)
```

<a id="sym-1356849"></a>

## UE::Net::FTestWorlds::FindReplicatedObjectOnClient

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 642 · function

```
UObject * UE::Net::FTestWorlds::FindReplicatedObjectOnClient(UObject * ServerObject,uint32 ClientIndex) const
```

AST · строки 642–703

```
644 Объявляет — using namespace UE::Net;
646 Если (ClientIndex == UINT32_MAX)
648   Если (Clients.IsEmpty())
650     Вызывает ensureMsgf(false, TEXT("%hs failed. No client world exist"), __FUNCTION__)
651     Возвращает nullptr
655   Записывает в ClientIndex значение 0
658 Если (!Clients.IsValidIndex(ClientIndex))
660   Вызывает ensureMsgf(false, TEXT("FTestWorlds::FindReplicatedObjectOnClient received invalid ClientIndex: %u"), ClientIndex)
661   Возвращает nullptr
664 Если (!ServerObject)
666   Вызывает ensureMsgf(false, TEXT("Expected valid pointer"))
667   Возвращает nullptr
670 Если (ServerObject->GetWorld() != Server.GetWorld() && ServerObject->GetOuter() != GetTransientPackage())
672   Вызывает ensureMsgf(false, TEXT("FTestWorlds::FindReplicatedObjectOnClient received object %s not part of the Server world"), *GetFullNameSafe(ServerObject))
673   Возвращает nullptr
676 Объявляет — const FTestWorldInstance::FContext ServerContext = Server.GetTestContext();
677 Объявляет — const FTestWorldInstance::FContext ClientContext = Clients[ClientIndex].GetTestContext();
679 Если (ServerContext.NetDriver->IsUsingIrisReplication())
681   Объявляет — const FNetRefHandle NetHandle = ServerContext.IrisRepBridge->GetReplicatedRefHandle(ServerObject);
683   Если (!NetHandle.IsValid())
685     Вызывает ensureMsgf(false, TEXT("FTestWorlds::FindReplicatedObjectOnClient ServerObject: %s is not replicated."), *GetFullNameSafe(ServerObject))
686     Возвращает nullptr
689   Возвращает ClientContext.IrisRepBridge ? ClientContext.IrisRepBridge->GetReplicatedObject(NetHandle) : nullptr
691 Иначе
693   Объявляет — const FNetworkGUID NetGUID = ServerContext.NetDriver->GetNetGuidCache()->GetNetGUID(ServerObject);
695   Если (!NetGUID.IsValid())
697     Вызывает ensureMsgf(false, TEXT("FTestWorlds::FindReplicatedObjectOnClient ServerObject: %s is not replicated."), *GetFullNameSafe(ServerObject))
698     Возвращает nullptr
701   Возвращает ClientContext.NetDriver->GetNetGuidCache()->GetObjectFromNetGUID(NetGUID, false)
```

<a id="sym-1356850"></a>

## UE::Net::FTestWorlds::DoesReplicatedObjectExistOnClient

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 705 · function

```
bool UE::Net::FTestWorlds::DoesReplicatedObjectExistOnClient(UObject * ServerObject,uint32 ClientIndex) const
```

AST · строки 705–708

```
707 Возвращает IsValid(FindReplicatedObjectOnClient(ServerObject, ClientIndex))
```

<a id="sym-1356851"></a>

## UE::Net::FTestWorlds::IsServerObjectReplicated

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 710 · function

```
bool UE::Net::FTestWorlds::IsServerObjectReplicated(const UObject * ServerObject) const
```

AST · строки 710–732

```
712 Объявляет — using namespace UE::Net;
714 Если (ServerObject->GetWorld() != Server.GetWorld() && ServerObject->GetOuter() != GetTransientPackage())
716   Вызывает ensureMsgf(false, TEXT("FTestWorlds::FindReplicatedObjectOnClient received object %s not part of the Server world"), *GetFullNameSafe(ServerObject))
717   Возвращает false
720 Объявляет — const FTestWorldInstance::FContext ServerContext = Server.GetTestContext();
722 Если (ServerContext.NetDriver->IsUsingIrisReplication())
724   Объявляет — const FNetRefHandle NetHandle = ServerContext.IrisRepBridge->GetReplicatedRefHandle(ServerObject);
725   Возвращает NetHandle.IsValid()
727 Иначе
729   Объявляет — const FNetworkGUID NetGUID = ServerContext.NetDriver->GetNetGuidCache()->GetNetGUID(ServerObject);
730   Возвращает NetGUID.IsValid()
```

<a id="sym-1356852"></a>

## UE::Net::FScopedCVarOverrideInt::FScopedCVarOverrideInt

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 736 · function

```
UE::Net::FScopedCVarOverrideInt::FScopedCVarOverrideInt(const TCHAR * VariableName,int32 Value)
```

AST · строки 736–744

```
737 Инициализирует — : Variable(IConsoleManager::Get().FindConsoleVariable(VariableName, false /* false to avoid frequent find warnings */ ))
739 Если (Variable)
741   Записывает в SavedValue значение Variable->GetInt()
742   Вызывает Variable->Set(Value, ECVF_SetByConsole /* Use highest priority so we override even console setters */)
```

<a id="sym-1356853"></a>

## UE::Net::FScopedCVarOverrideInt::~FScopedCVarOverrideInt

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 746 · function

```
UE::Net::FScopedCVarOverrideInt::~FScopedCVarOverrideInt()
```

AST · строки 746–752

```
748 Если (Variable)
750   Вызывает Variable->Set(SavedValue, ECVF_SetByConsole)
```

<a id="sym-1356854"></a>

## UE::Net::FScopedCVarOverrideFloat::FScopedCVarOverrideFloat

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 756 · function

```
UE::Net::FScopedCVarOverrideFloat::FScopedCVarOverrideFloat(const TCHAR * VariableName,float Value)
```

AST · строки 756–764

```
757 Инициализирует — : Variable(IConsoleManager::Get().FindConsoleVariable(VariableName, false /* false to avoid frequent find warnings */))
759 Если (Variable)
761   Записывает в SavedValue значение Variable->GetFloat()
762   Вызывает Variable->Set(Value, ECVF_SetByConsole /* Use highest priority so we override even console setters */)
```

<a id="sym-1356855"></a>

## UE::Net::FScopedCVarOverrideFloat::~FScopedCVarOverrideFloat

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 766 · function

```
UE::Net::FScopedCVarOverrideFloat::~FScopedCVarOverrideFloat()
```

AST · строки 766–772

```
768 Если (Variable)
770   Вызывает Variable->Set(SavedValue, ECVF_SetByConsole)
```

<a id="sym-1356856"></a>

## UE::Net::FScopedTestSettings::FScopedTestSettings

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 777 · function

```
UE::Net::FScopedTestSettings::FScopedTestSettings()
```

AST · строки 777–792

```
778 Инициализирует — : AddressResolutionDisabled(TEXT("net.IpConnectionDisableResolution"), 1) , BandwidthThrottlingDisabled(TEXT("net.DisableBandwithThrottling"), 1) , RepGraphBandwidthThrottlingDisabled(TEXT("Net.RepGraph.DisableBandwithLimit"), 1) , RandomNetUpdateDelayDisabled(TEXT("net.DisableRandomNetUpdateDelay"), 1) , GameplayDebuggerDisabled(TEXT("GameplayDebugger.AutoCreateGameplayDebuggerManager"), 0) #if WITH_EDITOR , ClientsShareAudioDevice(TEXT("au.ForcePieClientsToShareAudio"), 1)
787 Записывает в NetDriverCreatedHandle значение FWorldDelegates::OnNetDriverCreated.AddLambda([](UWorld* InWorld, UNetDriver* InNetDriver) { // Make sure NetDriver will tick every engine frame InNetDriver->MaxNetTickRate = 0; })
```

<a id="sym-1356857"></a>

## UE::Net::FScopedTestSettings::FScopedTestSettings::__anona3a18bd40302

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 788 · function

```
UE::Net::FScopedTestSettings::FScopedTestSettings::__anona3a18bd40302(UWorld* InWorld, UNetDriver* InNetDriver)
```

Лямбда AST · строки 788–791

```
787 Захват лямбды — []
790 Записывает в InNetDriver->MaxNetTickRate значение 0
```

<a id="sym-1356858"></a>

## UE::Net::FScopedTestSettings::~FScopedTestSettings

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 794 · function

```
UE::Net::FScopedTestSettings::~FScopedTestSettings()
```

Передаёт управление FWorldDelegates::OnNetDriverCreated.Remove с аргументами NetDriverCreatedHandle. Сам вызов записан как отдельная инструкция.

AST · строки 794–797

```
796 Вызывает FWorldDelegates::OnNetDriverCreated.Remove(NetDriverCreatedHandle)
```

<a id="sym-1356859"></a>

## UE::Net::FScopedNetTestPIERestoration::FScopedNetTestPIERestoration

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 801 · function

```
UE::Net::FScopedNetTestPIERestoration::FScopedNetTestPIERestoration()
```

AST · строки 801–807

```
802 Инициализирует — : OldGWorld(GWorld) , OldPIEID(UE::GetPlayInEditorID()) , OldGIsPlayInEditorWorld(GIsPlayInEditorWorld)
805 Пустое тело функции.
```

<a id="sym-1356860"></a>

## UE::Net::FScopedNetTestPIERestoration::~FScopedNetTestPIERestoration

Source/Runtime/Engine/Private/Tests/NetTestHelpers.cpp, строка 809 · function

```
UE::Net::FScopedNetTestPIERestoration::~FScopedNetTestPIERestoration()
```

AST · строки 809–814

```
811 Записывает в GWorld значение OldGWorld
812 Вызывает UE::SetPlayInEditorID(OldPIEID)
813 Записывает в GIsPlayInEditorWorld значение OldGIsPlayInEditorWorld
```

<a id="sym-1356861"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Tests/NetworkAutomationTests.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogNetworkAutomationTests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1356862"></a>

## FMultiplayer4PlayerTest::RunTest

Source/Runtime/Engine/Private/Tests/NetworkAutomationTests.cpp, строка 39 · function

```
IMPLEMENT_NETWORKED_AUTOMATION_TEST (FMultiplayer4PlayerTest,"System.Networking.Multiplayer.TwoPlayerSessionStartupShutdown",EAutomationTestFlags::ClientContext|EAutomationTestFlags::EngineFilter,EMultiplayerAutomationRoles::MaxNumParticipants)bool FMultiplayer4PlayerTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 39–70

```
42 Вызывает check((GetTestFlags() & EAutomationTestFlags_ApplicationContextMask) == EAutomationTestFlags::ClientContext)
43 Вызывает check(GEngine->GetWorldContexts().Num() == 1)
44 Вызывает check(GEngine->GetWorldContexts()[0].WorldType == EWorldType::Game)
46 Вложенное определение — START_NETWORK_AUTOMATION_COMMAND(OpenMap)
53 Вызывает END_NETWORK_AUTOMATION_COMMAND(OpenMap, EMultiplayerAutomationRoles::Host)
57 Цикл — for (int32 i = 0; i < EMultiplayerAutomationRoles::MaxNumParticipants; ++i)
60   Вложенное определение — START_NETWORK_AUTOMATION_COMMAND(InvitePlayers)
66   Вызывает END_NETWORK_AUTOMATION_COMMAND(InvitePlayers, i)
69 Возвращает true
```

<a id="sym-1356863"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Tests/OSSTests.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogHackAutomationTests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1356864"></a>

## FMCPFriendsTest::RunTest

Source/Runtime/Engine/Private/Tests/OSSTests.cpp, строка 23 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMCPFriendsTest,"System.OSS.MCP.Test Friends",EAutomationTestFlags::Disabled|EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMCPFriendsTest::RunTest(const FString & Parameters)
```

AST · строки 23–30

```
26 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(3.0))
27 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("online sub=mcp test friends")))
29 Возвращает true
```

<a id="sym-1356865"></a>

## FAmazonFriendsTest::RunTest

Source/Runtime/Engine/Private/Tests/OSSTests.cpp, строка 34 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAmazonFriendsTest,"System.OSS.Amazon.Test Friends",EAutomationTestFlags::Disabled|EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FAmazonFriendsTest::RunTest(const FString & Parameters)
```

AST · строки 34–40

```
36 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(3.0))
37 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("online sub=amazon test friends")))
39 Возвращает true
```

<a id="sym-1356866"></a>

## FFacebookFriendsTest::RunTest

Source/Runtime/Engine/Private/Tests/OSSTests.cpp, строка 44 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFacebookFriendsTest,"System.OSS.Facebook.Test Friends",EAutomationTestFlags::Disabled|EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FFacebookFriendsTest::RunTest(const FString & Parameters)
```

AST · строки 44–50

```
46 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(3.0))
47 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("online sub=facebook test friends")))
49 Возвращает true
```

<a id="sym-1356867"></a>

## FSteamFriendsTest::RunTest

Source/Runtime/Engine/Private/Tests/OSSTests.cpp, строка 54 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSteamFriendsTest,"System.OSS.Steam.Test Friends",EAutomationTestFlags::Disabled|EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FSteamFriendsTest::RunTest(const FString & Parameters)
```

AST · строки 54–60

```
56 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(3.0))
57 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("online sub=steam test friends")))
59 Возвращает true
```

<a id="sym-1356868"></a>

## FIOSFriendsTest::RunTest

Source/Runtime/Engine/Private/Tests/OSSTests.cpp, строка 66 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FIOSFriendsTest,"System.OSS.IOS.Test Friends",EAutomationTestFlags::Disabled|EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FIOSFriendsTest::RunTest(const FString & Parameters)
```

AST · строки 66–72

```
68 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(3.0))
69 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("online sub=ios test friends")))
71 Возвращает true
```

<a id="sym-1356869"></a>

## FOculusFriendsTest::RunTest

Source/Runtime/Engine/Private/Tests/OSSTests.cpp, строка 78 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FOculusFriendsTest,"System.OSS.Oculus.Test Friends",EAutomationTestFlags::Disabled|EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FOculusFriendsTest::RunTest(const FString & Parameters)
```

AST · строки 78–84

```
80 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(3.0))
81 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("online sub=oculus test friends")))
83 Возвращает true
```

<a id="sym-1356870"></a>

## FMCPCloudTest::RunTest

Source/Runtime/Engine/Private/Tests/OSSTests.cpp, строка 104 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMCPCloudTest,"System.OSS.MCP.Test Cloud",EAutomationTestFlags::Disabled|EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMCPCloudTest::RunTest(const FString & Parameters)
```

AST · строки 104–110

```
106 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(3.0))
107 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("online sub=mcp test cloud")))
109 Возвращает true
```

<a id="sym-1356871"></a>

## FSteamCloudTest::RunTest

Source/Runtime/Engine/Private/Tests/OSSTests.cpp, строка 114 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSteamCloudTest,"System.OSS.Steam.Test Cloud",EAutomationTestFlags::Disabled|EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FSteamCloudTest::RunTest(const FString & Parameters)
```

AST · строки 114–120

```
116 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(3.0))
117 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("online sub=steam test cloud")))
119 Возвращает true
```

<a id="sym-1356872"></a>

## FIosLeaderBoardTest::RunTest

Source/Runtime/Engine/Private/Tests/OSSTests.cpp, строка 156 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FIosLeaderBoardTest,"System.OSS.IOS.Test Leaderboards",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FIosLeaderBoardTest::RunTest(const FString & Parameters)
```

AST · строки 156–162

```
158 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(3.0))
159 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("online sub=ios test leaderboards")))
161 Возвращает true
```

<a id="sym-1356873"></a>

## FSteamLeaderBoardTest::RunTest

Source/Runtime/Engine/Private/Tests/OSSTests.cpp, строка 168 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSteamLeaderBoardTest,"System.OSS.Steam.Test Leaderboards",EAutomationTestFlags::Disabled|EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FSteamLeaderBoardTest::RunTest(const FString & Parameters)
```

AST · строки 168–174

```
170 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(3.0))
171 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("online sub=steam test leaderboards")))
173 Возвращает true
```

<a id="sym-1356874"></a>

## FMCPTimeTest::RunTest

Source/Runtime/Engine/Private/Tests/OSSTests.cpp, строка 178 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMCPTimeTest,"System.OSS.MCP.Test Time",EAutomationTestFlags::Disabled|EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMCPTimeTest::RunTest(const FString & Parameters)
```

AST · строки 178–184

```
180 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(3.0))
181 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("online sub=mcp test time")))
183 Возвращает true
```

<a id="sym-1356875"></a>

## FMCPIdentityTest::RunTest

Source/Runtime/Engine/Private/Tests/OSSTests.cpp, строка 188 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMCPIdentityTest,"System.OSS.MCP.Test Identity",EAutomationTestFlags::Disabled|EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMCPIdentityTest::RunTest(const FString & Parameters)
```

AST · строки 188–194

```
190 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(3.0))
191 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("online sub=mcp test identity")))
193 Возвращает true
```

<a id="sym-1356876"></a>

## FSteamIdentityTest::RunTest

Source/Runtime/Engine/Private/Tests/OSSTests.cpp, строка 198 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSteamIdentityTest,"System.OSS.Steam.Test Identity",EAutomationTestFlags::Disabled|EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FSteamIdentityTest::RunTest(const FString & Parameters)
```

AST · строки 198–204

```
200 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(3.0))
201 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("online sub=steam test identity")))
203 Возвращает true
```

<a id="sym-1356877"></a>

## FAmazonIdentityTest::RunTest

Source/Runtime/Engine/Private/Tests/OSSTests.cpp, строка 208 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAmazonIdentityTest,"System.OSS.Amazon.Test Identity",EAutomationTestFlags::Disabled|EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FAmazonIdentityTest::RunTest(const FString & Parameters)
```

AST · строки 208–214

```
210 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(3.0))
211 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("online sub=amazon test identity")))
213 Возвращает true
```

<a id="sym-1356878"></a>

## FFacebookIdentityTest::RunTest

Source/Runtime/Engine/Private/Tests/OSSTests.cpp, строка 218 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFacebookIdentityTest,"System.OSS.Facebook.Test Identity",EAutomationTestFlags::Disabled|EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FFacebookIdentityTest::RunTest(const FString & Parameters)
```

AST · строки 218–224

```
220 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(3.0))
221 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("online sub=facebook test identity ")))
223 Возвращает true
```

<a id="sym-1356879"></a>

## FIOSIdentityTest::RunTest

Source/Runtime/Engine/Private/Tests/OSSTests.cpp, строка 230 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FIOSIdentityTest,"System.OSS.IOS.Test Identity",EAutomationTestFlags::Disabled|EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FIOSIdentityTest::RunTest(const FString & Parameters)
```

AST · строки 230–236

```
232 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(3.0))
233 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("online sub=ios test identity ")))
235 Возвращает true
```

<a id="sym-1356880"></a>

## FOculusIdentityTest::RunTest

Source/Runtime/Engine/Private/Tests/OSSTests.cpp, строка 242 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FOculusIdentityTest,"System.OSS.Oculus.Test Identity",EAutomationTestFlags::Disabled|EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FOculusIdentityTest::RunTest(const FString & Parameters)
```

AST · строки 242–248

```
244 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(3.0))
245 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("online sub=oculus test identity ")))
247 Возвращает true
```

<a id="sym-1356881"></a>

## FMCPEntitlementsTest::RunTest

Source/Runtime/Engine/Private/Tests/OSSTests.cpp, строка 267 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMCPEntitlementsTest,"System.OSS.MCP.Test Entitlements",EAutomationTestFlags::Disabled|EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMCPEntitlementsTest::RunTest(const FString & Parameters)
```

AST · строки 267–273

```
269 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(3.0))
270 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("online sub=mcp test entitlements")))
272 Возвращает true
```

<a id="sym-1356882"></a>

## FMCPTitleFileTest::RunTest

Source/Runtime/Engine/Private/Tests/OSSTests.cpp, строка 277 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMCPTitleFileTest,"System.OSS.MCP.Test Title File",EAutomationTestFlags::Disabled|EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMCPTitleFileTest::RunTest(const FString & Parameters)
```

AST · строки 277–283

```
279 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(3.0))
280 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("online sub=mcp test titlefile")))
282 Возвращает true
```

<a id="sym-1356883"></a>

## FSteamAchievementsTest::RunTest

Source/Runtime/Engine/Private/Tests/OSSTests.cpp, строка 287 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSteamAchievementsTest,"System.OSS.Steam.Test Achievements",EAutomationTestFlags::Disabled|EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FSteamAchievementsTest::RunTest(const FString & Parameters)
```

AST · строки 287–293

```
289 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEngineWaitLatentCommand(3.0))
290 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecStringLatentCommand(TEXT("online sub=steam test achievements")))
292 Возвращает true
```

<a id="sym-1356884"></a>

## PropertyPairsMapTests::IMPLEMENT_SIMPLE_AUTOMATION_TEST

Source/Runtime/Engine/Private/Tests/PropertyPairsMapTests.cpp, строка 14 · function

```
PropertyPairsMapTests::IMPLEMENT_SIMPLE_AUTOMATION_TEST(FPropertyPairsMapTests,TEST_NAME_ROOT,TestFlags)
```

Границы Ctags · строки 14–57

```
17 Объявляет — FPropertyPairsMap PropertyPairsMap;
19 Вызывает TestFalse(TEXT("PropertyPairsMap.HasProperty(Invalid)"), PropertyPairsMap.HasProperty(TEXT("Invalid")))
21 Объявляет — FName WithoutValueValue("Invalid");
22 Вызывает PropertyPairsMap.AddProperty(TEXT("WithoutValue"))
23 Вызывает TestTrue(TEXT("PropertyPairsMap.HasProperty(WithoutValue)"), PropertyPairsMap.HasProperty(TEXT("WithoutValue")))
24 Вызывает TestTrue(TEXT("PropertyPairsMap.GetProperty(WithoutValue)"), PropertyPairsMap.GetProperty(TEXT("WithoutValue")))
25 Вызывает TestTrue(TEXT("WithoutValueValue is Invalid"), WithoutValueValue.ToString() == TEXT("Invalid"))
26 Вызывает TestTrue(TEXT("PropertyPairsMap.GetProperty(WithVoutValue)"), PropertyPairsMap.GetProperty(TEXT("WithoutValue"), &WithoutValueValue))
27 Вызывает TestTrue(TEXT("WithoutValueValue is None"), WithoutValueValue.IsNone())
29 Объявляет — FName WithValueValue("Invalid");
30 Вызывает PropertyPairsMap.AddProperty(TEXT("WithValue"), TEXT("Value1"))
31 Вызывает TestTrue(TEXT("PropertyPairsMap.HasProperty(WithValue)"), PropertyPairsMap.HasProperty(TEXT("WithValue")))
32 Вызывает TestTrue(TEXT("PropertyPairsMap.GetProperty(WithValue)"), PropertyPairsMap.GetProperty(TEXT("WithValue")))
33 Вызывает TestTrue(TEXT("WithValueValue is Invalid"), WithValueValue.ToString() == TEXT("Invalid"))
34 Вызывает TestTrue(TEXT("PropertyPairsMap.GetProperty(WithValue)"), PropertyPairsMap.GetProperty(TEXT("WithValue"), &WithValueValue))
35 Вызывает TestTrue(TEXT("WithValueValue is Value1"), WithValueValue.ToString() == TEXT("Value1"))
36 Вызывает PropertyPairsMap.AddProperty(TEXT("WithValue"), TEXT("Value2"))
37 Вызывает TestTrue(TEXT("PropertyPairsMap.HasProperty(WithValue)"), PropertyPairsMap.HasProperty(TEXT("WithValue")))
38 Вызывает TestTrue(TEXT("PropertyPairsMap.GetProperty(WithValue)"), PropertyPairsMap.GetProperty(TEXT("WithValue")))
39 Вызывает TestTrue(TEXT("WithValueValue is Value1"), WithValueValue.ToString() == TEXT("Value1"))
40 Вызывает TestTrue(TEXT("PropertyPairsMap.GetProperty(WithValue)"), PropertyPairsMap.GetProperty(TEXT("WithValue"), &WithValueValue))
41 Вызывает TestTrue(TEXT("WithValueValue is Value2"), WithValueValue.ToString() == TEXT("Value2"))
43 Вызывает PropertyPairsMap.ForEachProperty([this](FName Name, FName Value) { TestTrue(TEXT("Unbreakable iterator"), (Name == TEXT("WithoutValue")) || (Name == TEXT("WithValue"))); TestTrue(TEXT("Unbreakable iterator"), Value.IsNone() || (Value == TEXT("Value2"))); })
49 Вызывает PropertyPairsMap.ForEachProperty([this](FName Name, FName Value) { TestTrue(TEXT("Breakable iterator"), (Name == TEXT("WithoutValue")) || (Name == TEXT("WithValue"))); TestTrue(TEXT("Breakable iterator"), Value.IsNone() || (Value == TEXT("Value2"))); return true; })
56 Возвращает true
```

<a id="sym-1356885"></a>

## PropertyPairsMapTests::IMPLEMENT_SIMPLE_AUTOMATION_TEST::__anon5cbb19af0102

Source/Runtime/Engine/Private/Tests/PropertyPairsMapTests.cpp, строка 44 · function

```
PropertyPairsMapTests::IMPLEMENT_SIMPLE_AUTOMATION_TEST::__anon5cbb19af0102(FName Name, FName Value)
```

Лямбда AST · строки 44–47

```
43 Захват лямбды — [this]
45 Вызывает TestTrue(TEXT("Unbreakable iterator"), (Name == TEXT("WithoutValue")) || (Name == TEXT("WithValue")))
46 Вызывает TestTrue(TEXT("Unbreakable iterator"), Value.IsNone() || (Value == TEXT("Value2")))
```

<a id="sym-1356886"></a>

## PropertyPairsMapTests::IMPLEMENT_SIMPLE_AUTOMATION_TEST::__anon5cbb19af0202

Source/Runtime/Engine/Private/Tests/PropertyPairsMapTests.cpp, строка 50 · function

```
PropertyPairsMapTests::IMPLEMENT_SIMPLE_AUTOMATION_TEST::__anon5cbb19af0202(FName Name, FName Value)
```

Лямбда AST · строки 50–54

```
49 Захват лямбды — [this]
51 Вызывает TestTrue(TEXT("Breakable iterator"), (Name == TEXT("WithoutValue")) || (Name == TEXT("WithValue")))
52 Вызывает TestTrue(TEXT("Breakable iterator"), Value.IsNone() || (Value == TEXT("Value2")))
53 Возвращает true
```

<a id="sym-1356887"></a>

## ReferenceClusterTests::IMPLEMENT_SIMPLE_AUTOMATION_TEST

Source/Runtime/Engine/Private/Tests/ReferenceClusterTest.cpp, строка 14 · function

```
ReferenceClusterTests::IMPLEMENT_SIMPLE_AUTOMATION_TEST(FReferenceClusterTest,TEST_NAME_ROOT,TestFlags)
```

Границы Ctags · строки 14–70

```
18 Объявляет — TMap<FGuid, FGuid> ObjectToClusters;
19 Объявляет — TMap<FGuid, TSet<FGuid>> Clusters;
21 Перебор — for (const auto& Object : InObjects)
23   Объявляет — const FGuid& ObjectGuid = Object.Key;
24   Объявляет — FGuid ClusterGuid = ObjectToClusters.FindRef(ObjectGuid);
26   Если (!ClusterGuid.IsValid())
28     Записывает в ClusterGuid значение FGuid::NewGuid()
29     Объявляет — TSet<FGuid>& Cluster = Clusters.Add(ClusterGuid);
30     Вызывает ObjectToClusters.Add(ObjectGuid, ClusterGuid)
31     Вызывает Cluster.Add(ObjectGuid)
34   Перебор — for (const FGuid& ReferenceGuid : Object.Value)
36     Объявляет — FGuid ReferenceClusterGuid = ObjectToClusters.FindRef(ReferenceGuid);
38     Если (ReferenceClusterGuid.IsValid())
40       Если (ReferenceClusterGuid != ClusterGuid)
42         Объявляет — TSet<FGuid> ReferenceCluster = Clusters.FindAndRemoveChecked(ReferenceClusterGuid);
43         Объявляет — TSet<FGuid>& Cluster = Clusters.FindChecked(ClusterGuid);
44         Вызывает Cluster.Append(ReferenceCluster)
45         Перебор — for (const FGuid& OtherReferenceGuid : ReferenceCluster)
47           Записывает в ObjectToClusters.FindChecked(OtherReferenceGuid) значение ClusterGuid
51     Иначе
53       Объявляет — TSet<FGuid>& Cluster = Clusters.FindChecked(ClusterGuid);
54       Вызывает Cluster.Add(ReferenceGuid)
57     Вызывает ObjectToClusters.Add(ReferenceGuid, ClusterGuid)
61 Объявляет — TArray<TArray<FGuid>> Result;
62 Вызывает Result.Reserve(Clusters.Num())
64 Перебор — for (const auto& Cluster : Clusters)
66   Записывает в Result.AddDefaulted_GetRef() значение Cluster.Value.Array()
69 Возвращает MoveTemp(Result)
```

<a id="sym-1356888"></a>

## ReferenceClusterTests::FReferenceClusterTest::RunTest

Source/Runtime/Engine/Private/Tests/ReferenceClusterTest.cpp, строка 72 · function

```
bool ReferenceClusterTests::FReferenceClusterTest::RunTest(const FString & Parameters)
```

AST · строки 72–225

```
74 Ветка препроцессора — #if WITH_EDITOR
75   Объявляет — TArray<TPair<FGuid, TArray<FGuid>>> ObjectsWithRefs;
76   Вызывает ObjectsWithRefs.AddDefaulted(10)
78   Перебор — for (auto& ObjectWithRefs : ObjectsWithRefs)
80     Записывает в ObjectWithRefs.Key значение FGuid::NewGuid()
85   Объявляет — TArray<TArray<FGuid>> Clusters = GenerateObjectsClusters(ObjectsWithRefs);
87   Вызывает TestTrue(TEXT("Reference Cluster Basic"), Clusters.Num() == 10)
88   Перебор — for (const TArray<FGuid>& Cluster : Clusters)
90     Вызывает TestTrue(TEXT("Reference Cluster Basic"), Cluster.Num() == 1)
101   Вызывает ObjectsWithRefs[0].Value.Add(ObjectsWithRefs[1].Key)
102   Вызывает ObjectsWithRefs[0].Value.Add(ObjectsWithRefs[2].Key)
103   Вызывает ObjectsWithRefs[2].Value.Add(ObjectsWithRefs[3].Key)
104   Вызывает ObjectsWithRefs[3].Value.Add(ObjectsWithRefs[1].Key)
105   Вызывает ObjectsWithRefs[4].Value.Add(ObjectsWithRefs[5].Key)
109   Объявляет — TArray<TArray<FGuid>> Clusters = GenerateObjectsClusters(ObjectsWithRefs);
110   Вызывает TestTrue(TEXT("Reference Cluster Simple"), Clusters.Num() == 6)
120   Вызывает ObjectsWithRefs[5].Value.Add(ObjectsWithRefs[3].Key)
124   Объявляет — TArray<TArray<FGuid>> Clusters = GenerateObjectsClusters(ObjectsWithRefs);
125   Вызывает TestTrue(TEXT("Reference Cluster Simple"), Clusters.Num() == 5)
138   Вызывает ObjectsWithRefs[9].Value.Add(ObjectsWithRefs[8].Key)
139   Вызывает ObjectsWithRefs[9].Value.Add(ObjectsWithRefs[7].Key)
140   Вызывает ObjectsWithRefs[9].Value.Add(ObjectsWithRefs[6].Key)
144   Объявляет — TArray<TArray<FGuid>> Clusters = GenerateObjectsClusters(ObjectsWithRefs);
145   Вызывает TestTrue(TEXT("Reference Cluster Double"), Clusters.Num() == 2)
158   Вызывает ObjectsWithRefs[8].Value.Add(ObjectsWithRefs[5].Key)
162   Объявляет — TArray<TArray<FGuid>> Clusters = GenerateObjectsClusters(ObjectsWithRefs);
164   Вызывает TestTrue(TEXT("Reference Cluster Complex Merging"), Clusters.Num() == 1)
165   Вызывает TestTrue(TEXT("Reference Cluster Complex Merging"), Clusters[0].Num() == 10)
170   Объявляет — const int32 NumObjects = 25000;
172   Объявляет — TArray<FGuid> Objects;
173   Вызывает Objects.Reserve(NumObjects)
174   Цикл — for (int32 i=0; i<NumObjects; i++)
176     Вызывает Objects.Emplace(FGuid::NewGuid())
179   Вызывает ObjectsWithRefs.Empty(Objects.Num())
180   Цикл — for (int32 i=0; i<Objects.Num(); i++)
182     Объявляет — TPair<FGuid, TArray<FGuid>>& Pair = ObjectsWithRefs.AddDefaulted_GetRef();
183     Записывает в Pair.Key значение Objects[i]
185     Объявляет — const int32 NumRefs = FMath::RandRange(-10, 10);
187     Если (NumRefs > 0)
189       Вызывает Pair.Value.Reserve(NumRefs)
190       Цикл — for (int32 j=0; j<NumRefs; j++)
192         Вызывает Pair.Value.Add(Objects[FMath::RandHelper(Objects.Num())])
197   Объявляет — const double StartTimeRef = FPlatformTime::Seconds();
198   Объявляет — TArray<TArray<FGuid>> ClustersRef = GenerateObjectsClustersReference(ObjectsWithRefs);
199   Объявляет — const double RunTimeRef = FPlatformTime::Seconds() - StartTimeRef;
200   Вызывает AddInfo(FString::Printf(TEXT("Clustered %d objects into %d clusters in %s (reference)"), ObjectsWithRefs.Num(), ClustersRef.Num(), *FPlatformTime::PrettyTime(RunTimeRef)))
202   Объявляет — const double StartTimeCur = FPlatformTime::Seconds();
203   Объявляет — TArray<TArray<FGuid>> ClustersCur = GenerateObjectsClusters(ObjectsWithRefs);
204   Объявляет — const double RunTimeCur = FPlatformTime::Seconds() - StartTimeCur;
205   Вызывает AddInfo(FString::Printf(TEXT("Clustered %d objects into %d clusters in %s (current)"), ObjectsWithRefs.Num(), ClustersCur.Num(), *FPlatformTime::PrettyTime(RunTimeCur)))
207   Объявляет — auto SortInnerClusters = [](const TArray<FGuid>& A, const TArray<FGuid>& B) { const FGuid Guid0; const FGuid& GuidA = A.Num() ? A[0] : Guid0; const FGuid& GuidB = B.Num() ? B[0] : Guid0; return GuidA < GuidB; };
215   Перебор — for (TArray<FGuid>& Cluster : ClustersRef)
215     Вызывает Cluster.Sort()
216   Вызывает ClustersRef.Sort(SortInnerClusters)
218   Перебор — for (TArray<FGuid>& Cluster : ClustersCur)
218     Вызывает Cluster.Sort()
219   Вызывает ClustersCur.Sort(SortInnerClusters)
221   Вызывает TestTrue(TEXT("Clustering against reference algorithm"), ClustersRef == ClustersCur)
224 Возвращает true
```

<a id="sym-1356889"></a>

## ReferenceClusterTests::FReferenceClusterTest::RunTest::__anone22ab18b0102

Source/Runtime/Engine/Private/Tests/ReferenceClusterTest.cpp, строка 208 · function

```
ReferenceClusterTests::FReferenceClusterTest::RunTest::__anone22ab18b0102(const TArray<FGuid>& A, const TArray<FGuid>& B)
```

Лямбда AST · строки 208–213

```
207 Захват лямбды — []
209 Объявляет — const FGuid Guid0;
210 Объявляет — const FGuid& GuidA = A.Num() ? A[0] : Guid0;
211 Объявляет — const FGuid& GuidB = B.Num() ? B[0] : Guid0;
212 Возвращает GuidA < GuidB
```

<a id="sym-1356890"></a>

## SSAMTests::FSSAMSingleObjectRegistration::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 132 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMSingleObjectRegistration,SSAM_TEST_NAME".Registration.SingleObject",TestFlags)bool SSAMTests::FSSAMSingleObjectRegistration::RunTest(const FString & Parameters)
```

AST · строки 132–154

```
134 Объявляет — FSSAMTestEnvironment Env;
136 Объявляет — USSAMTestStreamableAsset* AssetA = Env.CreateTestAsset();
137 Объявляет — USSAMTestStreamableAsset* AssetB = Env.CreateTestAsset();
139 Объявляет — const FBoxSphereBounds TestBounds(FVector(100.f, 200.f, 300.f), FVector(50.f), 50.f);
141 Вызывает Env.SpawnTestComponent({ { AssetA, 512.f }, { AssetB, 256.f } }, TestBounds)
142 Вызывает Env.ProcessSSAM()
144 Вызывает TestTrue(TEXT("AssetA has valid SSAM index"), FSimpleStreamableAssetManager::IsAssetRegistered(AssetA->GetSSAMAssetHandle()))
145 Вызывает TestTrue(TEXT("AssetB has valid SSAM index"), FSimpleStreamableAssetManager::IsAssetRegistered(AssetB->GetSSAMAssetHandle()))
147 Объявляет — TArray<FBox> BoxesA, BoxesB;
148 Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(AssetA, BoxesA)
149 Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(AssetB, BoxesB)
150 Вызывает TestEqual(TEXT("AssetA has 1 reference bound"), BoxesA.Num(), 1)
151 Вызывает TestEqual(TEXT("AssetB has 1 reference bound"), BoxesB.Num(), 1)
153 Возвращает true
```

<a id="sym-1356891"></a>

## SSAMTests::FSSAMMultipleObjectsSharingAsset::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 163 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMMultipleObjectsSharingAsset,SSAM_TEST_NAME".Registration.MultipleObjectsSharingAsset",TestFlags)bool SSAMTests::FSSAMMultipleObjectsSharingAsset::RunTest(const FString & Parameters)
```

AST · строки 163–181

```
165 Объявляет — FSSAMTestEnvironment Env;
167 Объявляет — USSAMTestStreamableAsset* SharedAsset = Env.CreateTestAsset();
169 Вызывает Env.SpawnTestComponent({ { SharedAsset, 512.f } }, FBoxSphereBounds(FVector(0.f), FVector(100.f), 100.f))
170 Вызывает Env.SpawnTestComponent({ { SharedAsset, 256.f } }, FBoxSphereBounds(FVector(500.f, 0.f, 0.f), FVector(100.f), 100.f))
172 Вызывает Env.ProcessSSAM()
174 Вызывает TestTrue(TEXT("SharedAsset has valid SSAM index"), FSimpleStreamableAssetManager::IsAssetRegistered(SharedAsset->GetSSAMAssetHandle()))
176 Объявляет — TArray<FBox> Boxes;
177 Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(SharedAsset, Boxes)
178 Вызывает TestEqual(TEXT("SharedAsset has 2 reference bounds"), Boxes.Num(), 2)
180 Возвращает true
```

<a id="sym-1356892"></a>

## SSAMTests::FSSAMMultipleAssetsPerObject::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 190 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMMultipleAssetsPerObject,SSAM_TEST_NAME".Registration.MultipleAssetsPerObject",TestFlags)bool SSAMTests::FSSAMMultipleAssetsPerObject::RunTest(const FString & Parameters)
```

AST · строки 190–222

```
192 Объявляет — FSSAMTestEnvironment Env;
194 Объявляет — constexpr int32 NumAssets = 5;
195 Объявляет — TArray<USSAMTestStreamableAsset*> Assets;
196 Объявляет — TArray<FSSAMTestAssetEntry> Entries;
197 Цикл — for (int32 i = 0; i < NumAssets; ++i)
199   Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
200   Вызывает Assets.Add(Asset)
201   Вызывает Entries.Add({ Asset, (float)(100 * (i + 1)) })
204 Вызывает Env.SpawnTestComponent(Entries)
205 Вызывает Env.ProcessSSAM()
207 Объявляет — TSet<int32> SeenIndices;
208 Цикл — for (int32 i = 0; i < NumAssets; ++i)
210   Вызывает TestTrue(FString::Printf(TEXT("Asset[%d] has valid SSAM index"), i), FSimpleStreamableAssetManager::IsAssetRegistered(Assets[i]->GetSSAMAssetHandle()))
212   Объявляет — bool bAlreadyInSet = false;
213   Вызывает SeenIndices.Add(FSimpleStreamableAssetManager::GetAssetRegistrationIndex(Assets[i]->GetSSAMAssetHandle()), &bAlreadyInSet)
214   Вызывает TestFalse(FString::Printf(TEXT("Asset[%d] index is unique"), i), bAlreadyInSet)
216   Объявляет — TArray<FBox> Boxes;
217   Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(Assets[i], Boxes)
218   Вызывает TestEqual(FString::Printf(TEXT("Asset[%d] has 1 reference bound"), i), Boxes.Num(), 1)
221 Возвращает true
```

<a id="sym-1356893"></a>

## SSAMTests::FSSAMAssetDeduplication::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 233 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMAssetDeduplication,SSAM_TEST_NAME".Registration.AssetDeduplication",TestFlags)bool SSAMTests::FSSAMAssetDeduplication::RunTest(const FString & Parameters)
```

AST · строки 233–261

```
235 Объявляет — FSSAMTestEnvironment Env;
238 Объявляет — IConsoleVariable* DedupCVar = IConsoleManager::Get().FindConsoleVariable( TEXT("s.StreamableAssets.SimpleStreamableAssetManager.SortAssetsOnRegistration"));
239 Объявляет — const int32 OriginalDedup = DedupCVar ? DedupCVar->GetInt() : 1;
240 Если (DedupCVar)
242   Вызывает DedupCVar->Set(1, ECVF_SetByCode)
245 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
247 Вызывает Env.SpawnTestComponent({ { Asset, 128.f }, { Asset, 512.f } })
248 Вызывает Env.ProcessSSAM()
250 Вызывает TestTrue(TEXT("Asset has valid index"), FSimpleStreamableAssetManager::IsAssetRegistered(Asset->GetSSAMAssetHandle()))
252 Объявляет — TArray<FBox> Boxes;
253 Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(Asset, Boxes)
254 Вызывает TestEqual(TEXT("Deduplicated asset has exactly 1 reference bound"), Boxes.Num(), 1)
256 Если (DedupCVar)
258   Вызывает DedupCVar->Set(OriginalDedup, ECVF_SetByCode)
260 Возвращает true
```

<a id="sym-1356894"></a>

## SSAMTests::FSSAMZeroTexelFactorFiltered::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 271 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMZeroTexelFactorFiltered,SSAM_TEST_NAME".Registration.ZeroTexelFactorFiltered",TestFlags)bool SSAMTests::FSSAMZeroTexelFactorFiltered::RunTest(const FString & Parameters)
```

AST · строки 271–288

```
273 Объявляет — FSSAMTestEnvironment Env;
275 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
278 Вызывает Env.SpawnTestComponent({ { Asset, 0.f } })
279 Вызывает Env.ProcessSSAM()
283 Объявляет — TArray<FBox> Boxes;
284 Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(Asset, Boxes)
285 Вызывает TestEqual(TEXT("Zero texel factor asset has 0 bounds (filtered out)"), Boxes.Num(), 0)
287 Возвращает true
```

<a id="sym-1356895"></a>

## SSAMTests::FSSAMUnregisterObject::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 306 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMUnregisterObject,SSAM_TEST_NAME".Unregistration.Object",TestFlags)bool SSAMTests::FSSAMUnregisterObject::RunTest(const FString & Parameters)
```

AST · строки 306–326

```
308 Объявляет — FSSAMTestEnvironment Env;
310 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
311 Объявляет — USSAMTestComponent* Comp = Env.SpawnTestComponent({ { Asset, 512.f } });
312 Вызывает Env.ProcessSSAM()
314 Вызывает TestTrue(TEXT("Asset registered"), FSimpleStreamableAssetManager::IsAssetRegistered(Asset->GetSSAMAssetHandle()))
318 Вызывает Comp->DestroyComponent()
319 Вызывает Env.ProcessSSAM()
321 Объявляет — TArray<FBox> Boxes;
322 Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(Asset, Boxes)
323 Вызывает TestEqual(TEXT("Asset has 0 bounds after unregister"), Boxes.Num(), 0)
325 Возвращает true
```

<a id="sym-1356896"></a>

## SSAMTests::FSSAMUnregisterOneOfTwoObjects::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 334 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMUnregisterOneOfTwoObjects,SSAM_TEST_NAME".Unregistration.OneOfTwoObjects",TestFlags)bool SSAMTests::FSSAMUnregisterOneOfTwoObjects::RunTest(const FString & Parameters)
```

AST · строки 334–363

```
336 Объявляет — FSSAMTestEnvironment Env;
338 Объявляет — USSAMTestStreamableAsset* SharedAsset = Env.CreateTestAsset();
340 Объявляет — USSAMTestComponent* Comp1 = Env.SpawnTestComponent({ { SharedAsset, 512.f } }, FBoxSphereBounds(FVector::ZeroVector, FVector(100.f), 100.f));
341 Объявляет — USSAMTestComponent* Comp2 = Env.SpawnTestComponent({ { SharedAsset, 256.f } }, FBoxSphereBounds(FVector(1000.f, 0.f, 0.f), FVector(100.f), 100.f));
343 Вызывает Env.ProcessSSAM()
346 Объявляет — TArray<FBox> Boxes;
347 Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(SharedAsset, Boxes)
348 Вызывает TestEqual(TEXT("Asset has 2 bounds before partial unregister"), Boxes.Num(), 2)
351 Вызывает Comp1->DestroyComponent()
352 Вызывает Env.ProcessSSAM()
355 Объявляет — TArray<FBox> Boxes;
356 Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(SharedAsset, Boxes)
357 Вызывает TestEqual(TEXT("Asset has 1 bound after partial unregister"), Boxes.Num(), 1)
360 Вызывает TestTrue(TEXT("SharedAsset still has valid SSAM index"), FSimpleStreamableAssetManager::IsAssetRegistered(SharedAsset->GetSSAMAssetHandle()))
362 Возвращает true
```

<a id="sym-1356897"></a>

## SSAMTests::FSSAMRegisterUnregisterSameFrame::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 374 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMRegisterUnregisterSameFrame,SSAM_TEST_NAME".Unregistration.SameFrame",TestFlags)bool SSAMTests::FSSAMRegisterUnregisterSameFrame::RunTest(const FString & Parameters)
```

AST · строки 374–388

```
376 Объявляет — FSSAMTestEnvironment Env;
378 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
379 Объявляет — USSAMTestComponent* Comp = Env.SpawnTestComponent({ { Asset, 512.f } });
380 Вызывает Comp->DestroyComponent()
381 Вызывает Env.ProcessSSAM()
383 Объявляет — TArray<FBox> Boxes;
384 Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(Asset, Boxes)
385 Вызывает TestEqual(TEXT("Asset has 0 bounds after same-frame register+unregister"), Boxes.Num(), 0)
387 Возвращает true
```

<a id="sym-1356898"></a>

## SSAMTests::FSSAMUnregisterAsset::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 398 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMUnregisterAsset,SSAM_TEST_NAME".Unregistration.Asset",TestFlags)bool SSAMTests::FSSAMUnregisterAsset::RunTest(const FString & Parameters)
```

AST · строки 398–421

```
400 Объявляет — FSSAMTestEnvironment Env;
402 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
403 Объявляет — USSAMTestComponent* Comp = Env.SpawnTestComponent({ { Asset, 512.f } });
404 Вызывает Env.ProcessSSAM()
406 Вызывает TestTrue(TEXT("Asset has valid index"), FSimpleStreamableAssetManager::IsAssetRegistered(Asset->GetSSAMAssetHandle()))
409 Вызывает FSimpleStreamableAssetManager::UnregisterAsset(Asset)
410 Вызывает Env.ProcessSSAM()
414 Вызывает TestFalse(TEXT("Asset is unregistered after UnregisterAsset"), FSimpleStreamableAssetManager::IsAssetRegistered(Asset->GetSSAMAssetHandle()))
416 Объявляет — TArray<FBox> Boxes;
417 Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(Asset, Boxes)
418 Вызывает TestEqual(TEXT("Asset has 0 bounds after UnregisterAsset"), Boxes.Num(), 0)
420 Возвращает true
```

<a id="sym-1356899"></a>

## SSAMTests::FSSAMUnregisterInstanceRemovedTimestamp::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 434 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMUnregisterInstanceRemovedTimestamp,SSAM_TEST_NAME".Unregistration.InstanceRemovedTimestamp",TestFlags)bool SSAMTests::FSSAMUnregisterInstanceRemovedTimestamp::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 434–514

```
438 Объявляет — IConsoleVariable* TextureStreamingCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.TextureStreaming"));
439 Объявляет — const int32 OriginalTextureStreaming = TextureStreamingCVar ? TextureStreamingCVar->GetInt() : 0;
440 Если (TextureStreamingCVar && !OriginalTextureStreaming)
442   Вызывает TextureStreamingCVar->Set(1, ECVF_SetByCode)
443   Вызывает IStreamingManager::Get().Tick(0.f, true)
445 Операция — ON_SCOPE_EXIT { if (TextureStreamingCVar && !OriginalTextureStreaming) { TextureStreamingCVar->Set(0, ECVF_SetByCode); IStreamingManager::Get().Tick(0.f, true); } }
454 Объявляет — FSSAMTestEnvironment Env;
456 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
460 Вызывает Asset->SetupFakeStreamingState()
461 Вызывает Asset->SetStreamingIndexForTest(INDEX_NONE)
463 Объявляет — FRenderAssetStreamingManager& StreamingMgr = static_cast<FRenderAssetStreamingManager&>( IStreamingManager::Get().GetRenderAssetStreamingManager());
465 Вызывает StreamingMgr.AddStreamingRenderAsset(Asset)
468 Объявляет — USSAMTestComponent* Comp = Env.SpawnTestComponent({ { Asset, 512.f } });
469 Вызывает Env.ProcessSSAM()
474 Вызывает StreamingMgr.UpdateResourceStreaming(0.f, true)
476 Объявляет — FStreamingRenderAsset* StreamingAsset = StreamingMgr.GetStreamingRenderAsset(Asset);
477 Если (!TestNotNull(TEXT("FStreamingRenderAsset exists after flush"), StreamingAsset))
479   Вызывает StreamingMgr.RemoveStreamingRenderAsset(Asset)
480   Возвращает false
484 Объявляет — const double TimestampBefore = StreamingAsset->InstanceRemovedTimestamp;
489 Вызывает FAppTime::SetCurrentTime(FApp::GetCurrentTime() + 1.0)
492 Вызывает Comp->DestroyComponent()
493 Вызывает Env.ProcessSSAM()
497 Вызывает StreamingMgr.UpdateResourceStreaming(0.f, true)
500 Записывает в StreamingAsset значение StreamingMgr.GetStreamingRenderAsset(Asset)
501 Если (!TestNotNull(TEXT("FStreamingRenderAsset still valid after streaming update"), StreamingAsset))
503   Вызывает StreamingMgr.RemoveStreamingRenderAsset(Asset)
504   Возвращает false
509 Вызывает TestTrue(TEXT("InstanceRemovedTimestamp updated after SSAM unregistration"), StreamingAsset->InstanceRemovedTimestamp > TimestampBefore)
512 Вызывает StreamingMgr.RemoveStreamingRenderAsset(Asset)
513 Возвращает true
```

<a id="sym-1356900"></a>

## SSAMTests::FAutoRTFMTestSSAMEnabler::FAutoRTFMTestSSAMEnabler

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 567 · function

```
SSAMTests::FAutoRTFMTestSSAMEnabler::FAutoRTFMTestSSAMEnabler()
```

AST · строки 567–575

```
568 Инициализирует — : CVar(IConsoleManager::Get().FindConsoleVariable(TEXT("s.StreamableAssets.UseSimpleStreamableAssetManager"))) , PreviousValue(CVar ? CVar->GetInt() : 0)
571 Если (CVar && PreviousValue == 0)
573   Вызывает CVar->Set(1, ECVF_SetByCode)
```

<a id="sym-1356901"></a>

## SSAMTests::FAutoRTFMTestSSAMEnabler::~FAutoRTFMTestSSAMEnabler

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 576 · function

```
SSAMTests::FAutoRTFMTestSSAMEnabler::~FAutoRTFMTestSSAMEnabler()
```

AST · строки 576–582

```
578 Если (CVar && PreviousValue == 0)
580   Вызывает CVar->Set(0, ECVF_SetByCode)
```

<a id="sym-1356902"></a>

## SSAMTests::FSSAMReleaseAssetHandleCommitInvalidates::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 595 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMReleaseAssetHandleCommitInvalidates,SSAM_TEST_NAME".AutoRTFM.ReleaseAssetHandleCommitInvalidates",AutoRTFMTestFlags)bool SSAMTests::FSSAMReleaseAssetHandleCommitInvalidates::RunTest(const FString & Parameters)
```

AST · строки 595–623

```
597 Если (!AutoRTFM::ForTheRuntime::IsAutoRTFMRuntimeEnabled())
599   Возвращает true
602 Объявляет — FAutoRTFMTestSSAMEnabler EnableSSAM;
603 Объявляет — FSSAMAssetHandle Handle = FSimpleStreamableAssetManager::AllocateAssetHandle();
604 Вызывает TestTrue(TEXT("Handle is valid after Allocate"), Handle.IsValid())
605 Вызывает TestFalse(TEXT("Handle is not stale after Allocate"), Handle.IsStale())
607 Объявляет — AutoRTFM::ETransactionResult Result = AutoRTFM::Transact([&] { // OnCommit must be registered from closed code -- from an open nest it runs // immediately, which would defeat the deferral. AutoRTFM::OnCommit([Handle] { FSimpleStreamableAssetManager::ReleaseAssetHandle(Handle); }); });
616 Вызывает TestTrue(TEXT("Transaction committed"), Result == AutoRTFM::ETransactionResult::Committed)
620 Вызывает TestTrue(TEXT("Captured handle is stale after committed release"), Handle.IsStale())
622 Возвращает true
```

<a id="sym-1356903"></a>

## SSAMTests::FSSAMReleaseAssetHandleCommitInvalidates::RunTest::__anoncbb811c30102

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 608 · function

```
SSAMTests::FSSAMReleaseAssetHandleCommitInvalidates::RunTest::__anoncbb811c30102
```

Лямбда AST · строки 608–615

```
607 Захват лямбды — [&]
611 Вызывает AutoRTFM::OnCommit([Handle] { FSimpleStreamableAssetManager::ReleaseAssetHandle(Handle); })
```

<a id="sym-1356904"></a>

## SSAMTests::FSSAMReleaseAssetHandleCommitInvalidates::RunTest::__anoncbb811c30102::__anoncbb811c30202

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 612 · function

```
SSAMTests::FSSAMReleaseAssetHandleCommitInvalidates::RunTest::__anoncbb811c30102::__anoncbb811c30202
```

Лямбда AST · строки 612–614

```
611 Захват лямбды — [Handle]
613 Вызывает FSimpleStreamableAssetManager::ReleaseAssetHandle(Handle)
```

<a id="sym-1356905"></a>

## SSAMTests::FSSAMReleaseAssetHandleAbortPreserves::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 633 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMReleaseAssetHandleAbortPreserves,SSAM_TEST_NAME".AutoRTFM.ReleaseAssetHandleAbortPreserves",AutoRTFMTestFlags)bool SSAMTests::FSSAMReleaseAssetHandleAbortPreserves::RunTest(const FString & Parameters)
```

AST · строки 633–665

```
635 Если (!AutoRTFM::ForTheRuntime::IsAutoRTFMRuntimeEnabled())
637   Возвращает true
640 Объявляет — FAutoRTFMTestSSAMEnabler EnableSSAM;
641 Объявляет — FSSAMAssetHandle Handle = FSimpleStreamableAssetManager::AllocateAssetHandle();
642 Вызывает TestTrue(TEXT("Handle is valid after Allocate"), Handle.IsValid())
643 Вызывает TestFalse(TEXT("Handle is not stale after Allocate"), Handle.IsStale())
645 Объявляет — AutoRTFM::ETransactionResult Result = AutoRTFM::Transact([&] { // OnCommit must be registered from closed code -- from an open nest it runs // immediately, which would defeat the deferral. AutoRTFM::OnCommit([Handle] { FSimpleStreamableAssetManager::ReleaseAssetHandle(Handle); }); AutoRTFM::AbortTransaction(); });
655 Вызывает TestTrue(TEXT("Transaction aborted as requested"), Result == AutoRTFM::ETransactionResult::AbortedByRequest)
659 Вызывает TestFalse(TEXT("Handle is not stale after aborted release"), Handle.IsStale())
662 Вызывает FSimpleStreamableAssetManager::ReleaseAssetHandle(Handle)
664 Возвращает true
```

<a id="sym-1356906"></a>

## SSAMTests::FSSAMReleaseAssetHandleAbortPreserves::RunTest::__anoncbb811c30302

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 646 · function

```
SSAMTests::FSSAMReleaseAssetHandleAbortPreserves::RunTest::__anoncbb811c30302
```

Лямбда AST · строки 646–654

```
645 Захват лямбды — [&]
649 Вызывает AutoRTFM::OnCommit([Handle] { FSimpleStreamableAssetManager::ReleaseAssetHandle(Handle); })
653 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1356907"></a>

## SSAMTests::FSSAMReleaseAssetHandleAbortPreserves::RunTest::__anoncbb811c30302::__anoncbb811c30402

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 650 · function

```
SSAMTests::FSSAMReleaseAssetHandleAbortPreserves::RunTest::__anoncbb811c30302::__anoncbb811c30402
```

Лямбда AST · строки 650–652

```
649 Захват лямбды — [Handle]
651 Вызывает FSimpleStreamableAssetManager::ReleaseAssetHandle(Handle)
```

<a id="sym-1356908"></a>

## SSAMTests::FSSAMRecoverMissedUnregisterPath::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 695 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMRecoverMissedUnregisterPath,SSAM_TEST_NAME".Unregistration.RecoverMissedUnregisterPath",TestFlags)bool SSAMTests::FSSAMRecoverMissedUnregisterPath::RunTest(const FString & Parameters)
```

AST · строки 695–758

```
697 Объявляет — FSSAMTestEnvironment Env;
698 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
699 Объявляет — USSAMTestComponent* Comp = Env.SpawnTestComponent({ { Asset, 512.f } });
700 Вызывает Env.ProcessSSAM()
702 Объявляет — const FSSAMPrimitiveHandle BeforeHandle = Comp->GetSSAMPrimitiveHandle();
703 Вызывает TestTrue(TEXT("Handle is live before BeginDestroy"), BeforeHandle.IsValid() && !BeforeHandle.IsStale())
707 Объявляет — TArray<FBox> Boxes;
708 Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(Asset, Boxes)
709 Вызывает TestEqual(TEXT("Asset has 1 bound before BeginDestroy"), Boxes.Num(), 1)
717 Вызывает AddExpectedError(TEXT("Ensure condition failed"), EAutomationExpectedErrorFlags::Contains, -1)
719 Вызывает AddExpectedError(TEXT("Component held a live SSAM handle"), EAutomationExpectedErrorFlags::Contains, -1)
721 Вызывает AddExpectedError(TEXT("Handled ensure"), EAutomationExpectedErrorFlags::Contains, -1)
723 Вызывает AddExpectedError(TEXT("Stack:"), EAutomationExpectedErrorFlags::Contains, -1)
725 Вызывает AddExpectedError(TEXT("\\[Callstack\\]"), EAutomationExpectedErrorFlags::Contains, -1)
728 Вызывает AddExpectedError(TEXT("^$"), EAutomationExpectedErrorFlags::Contains, -1)
737 Если (AutoRTFM::ForTheRuntime::IsAutoRTFMRuntimeEnabled())
739   Объявляет — AutoRTFM::ETransactionResult Result = AutoRTFM::Transact([&] { Comp->ConditionalBeginDestroy(); });
743   Вызывает TestTrue(TEXT("Transaction committed"), Result == AutoRTFM::ETransactionResult::Committed)
746 Иначе
748   Вызывает Comp->ConditionalBeginDestroy()
751 Вызывает Env.ProcessSSAM()
753 Объявляет — TArray<FBox> Boxes;
754 Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(Asset, Boxes)
755 Вызывает TestEqual(TEXT("Recovery path cleared registration"), Boxes.Num(), 0)
757 Возвращает true
```

<a id="sym-1356909"></a>

## SSAMTests::FSSAMRecoverMissedUnregisterPath::RunTest::__anoncbb811c30502

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 740 · function

```
SSAMTests::FSSAMRecoverMissedUnregisterPath::RunTest::__anoncbb811c30502
```

Лямбда AST · строки 740–742

```
739 Захват лямбды — [&]
741 Вызывает Comp->ConditionalBeginDestroy()
```

<a id="sym-1356910"></a>

## SSAMTests::FSSAMFallbackRegistration::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 780 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMFallbackRegistration,SSAM_TEST_NAME".Fallback.Registration",TestFlags)bool SSAMTests::FSSAMFallbackRegistration::RunTest(const FString & Parameters)
```

AST · строки 780–798

```
782 Объявляет — FSSAMTestEnvironment Env;
784 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
785 Объявляет — USSAMTestComponent* Comp = Env.SpawnTestFallbackComponent({ { Asset, 512.f } });
788 Вызывает Env.ProcessFallbackRegistrations()
789 Вызывает Env.ProcessSSAM()
791 Вызывает TestTrue(TEXT("Asset has valid index after registration"), FSimpleStreamableAssetManager::IsAssetRegistered(Asset->GetSSAMAssetHandle()))
793 Объявляет — TArray<FBox> Boxes;
794 Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(Asset, Boxes)
795 Вызывает TestEqual(TEXT("Asset has 1 reference bound via fallback"), Boxes.Num(), 1)
797 Возвращает true
```

<a id="sym-1356911"></a>

## SSAMTests::FSSAMFallbackDoubleRegistrationBug::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 815 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMFallbackDoubleRegistrationBug,SSAM_TEST_NAME".Fallback.DoubleRegistrationBug",TestFlags)bool SSAMTests::FSSAMFallbackDoubleRegistrationBug::RunTest(const FString & Parameters)
```

AST · строки 815–836

```
817 Объявляет — FSSAMTestEnvironment Env;
819 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
820 Объявляет — USSAMTestComponent* Comp = Env.SpawnTestFallbackComponent({ { Asset, 512.f } });
823 Вызывает Comp->RecreateRenderState_Concurrent()
826 Вызывает Env.ProcessFallbackRegistrations()
827 Вызывает Env.ProcessSSAM()
831 Объявляет — TArray<FBox> Boxes;
832 Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(Asset, Boxes)
833 Вызывает TestEqual(TEXT("Asset has exactly 1 bound (no double registration)"), Boxes.Num(), 1)
835 Возвращает true
```

<a id="sym-1356912"></a>

## SSAMTests::FSSAMDoubleRegisterWithoutUnregister::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 858 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMDoubleRegisterWithoutUnregister,SSAM_TEST_NAME".Registration.DoubleRegisterWithoutUnregister",TestFlags)bool SSAMTests::FSSAMDoubleRegisterWithoutUnregister::RunTest(const FString & Parameters)
```

AST · строки 858–897

```
861 Вызывает AddExpectedError(TEXT("already has a live SSAMPrimitiveHandle"), EAutomationExpectedErrorFlags::Contains, 1)
863 Объявляет — FSSAMTestEnvironment Env;
865 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
866 Объявляет — USSAMTestComponent* Comp = Env.SpawnTestComponent({ { Asset, 512.f } });
867 Вызывает Env.ProcessSSAM()
869 Объявляет — FPrimitiveSceneProxy* Proxy = Comp->GetSceneProxy();
870 Вызывает TestNotNull(TEXT("Scene proxy exists after registration"), Proxy)
871 Если (!Proxy)
873   Возвращает false
876 Объявляет — const FSSAMPrimitiveHandle FirstHandle = Proxy->GetSSAMPrimitiveHandle();
877 Вызывает TestTrue(TEXT("First registration produced a live handle"), FirstHandle.IsValid())
882 Вызывает FSimpleStreamableAssetManager::Register(Comp->GetPrimitiveComponentInterface(), Proxy, Comp->GetRenderMatrix(), Comp->Bounds)
883 Вызывает Env.ProcessSSAM()
885 Объявляет — const FSSAMPrimitiveHandle SecondHandle = Proxy->GetSSAMPrimitiveHandle();
886 Вызывает TestTrue(TEXT("Second registration produced a live handle"), SecondHandle.IsValid())
887 Вызывает TestTrue(TEXT("Second handle differs from first"), SecondHandle != FirstHandle)
888 Вызывает TestTrue(TEXT("First handle is stale after self-heal"), FirstHandle.IsStale())
892 Объявляет — TArray<FBox> Boxes;
893 Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(Asset, Boxes)
894 Вызывает TestEqual(TEXT("Asset has exactly 1 bound (no leaked prior registration)"), Boxes.Num(), 1)
896 Возвращает true
```

<a id="sym-1356913"></a>

## SSAMTests::FSSAMScreenSizeMathCorrectness::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 923 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMScreenSizeMathCorrectness,SSAM_TEST_NAME".StreamingQuery.MathCorrectness",TestFlags)bool SSAMTests::FSSAMScreenSizeMathCorrectness::RunTest(const FString & Parameters)
```

AST · строки 923–967

```
925 Объявляет — FSSAMTestEnvironment Env;
929 Объявляет — IConsoleVariable* MetricsCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Streaming.UseNewMetrics"));
930 Объявляет — const int32 OriginalMetrics = MetricsCVar ? MetricsCVar->GetInt() : 1;
931 Если (MetricsCVar)
933   Вызывает MetricsCVar->Set(1, ECVF_SetByCode)
936 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
938 Объявляет — const FVector BoundsExtent(100.f, 100.f, 100.f);
939 Объявляет — const float TexelFactor = 512.f;
940 Объявляет — const FBoxSphereBounds Bounds(FVector::ZeroVector, BoundsExtent, BoundsExtent.Size());
942 Вызывает Env.SpawnTestComponent({ { Asset, TexelFactor } }, Bounds)
943 Вызывает Env.ProcessSSAM()
945 Объявляет — const FSSAMAssetHandle AssetHandle = Asset->GetSSAMAssetHandle();
946 Вызывает TestTrue(TEXT("Asset registered"), FSimpleStreamableAssetManager::IsAssetRegistered(AssetHandle))
949 Объявляет — const float ScreenSizeParam = 1920.f;
950 Вызывает Env.UpdateBoundSizes(FVector(1000.f, 0.f, 0.f), ScreenSizeParam)
951 Объявляет — FSSAMTestEnvironment::FScreenSizeResult Result = Env.QueryScreenSize(AssetHandle);
956 Объявляет — const float DistToBox = 1000.f - 100.f;
957 Объявляет — const float ExpectedMaxSize = TexelFactor * 1.0f * (ScreenSizeParam / DistToBox);
959 Вызывает TestTrue(FString::Printf(TEXT("MaxSize (%.2f) matches expected (%.2f) within 1%%"), Result.MaxSize, ExpectedMaxSize), FMath::IsNearlyEqual(Result.MaxSize, ExpectedMaxSize, ExpectedMaxSize * 0.01f))
962 Если (MetricsCVar)
964   Вызывает MetricsCVar->Set(OriginalMetrics, ECVF_SetByCode)
966 Возвращает true
```

<a id="sym-1356914"></a>

## SSAMTests::FSSAMScreenSizeRelativeCorrectness::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 977 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMScreenSizeRelativeCorrectness,SSAM_TEST_NAME".StreamingQuery.RelativeCorrectness",TestFlags)bool SSAMTests::FSSAMScreenSizeRelativeCorrectness::RunTest(const FString & Parameters)
```

AST · строки 977–1016

```
979 Объявляет — FSSAMTestEnvironment Env;
981 Объявляет — USSAMTestStreamableAsset* AssetNear = Env.CreateTestAsset();
982 Объявляет — USSAMTestStreamableAsset* AssetFar = Env.CreateTestAsset();
983 Объявляет — USSAMTestStreamableAsset* AssetHighTexel = Env.CreateTestAsset();
984 Объявляет — USSAMTestStreamableAsset* AssetLowTexel = Env.CreateTestAsset();
986 Объявляет — const float R = 100.f;
987 Объявляет — const FBoxSphereBounds NearBounds(FVector::ZeroVector, FVector(R), R);
988 Объявляет — const FBoxSphereBounds FarBounds(FVector(2000.f, 0.f, 0.f), FVector(R), R);
990 Вызывает Env.SpawnTestComponent({ { AssetNear, 512.f } }, NearBounds)
991 Вызывает Env.SpawnTestComponent({ { AssetFar, 512.f } }, FarBounds)
992 Вызывает Env.SpawnTestComponent({ { AssetHighTexel, 1024.f } }, NearBounds)
993 Вызывает Env.SpawnTestComponent({ { AssetLowTexel, 256.f } }, NearBounds)
994 Вызывает Env.ProcessSSAM()
997 Вызывает Env.UpdateBoundSizes(FVector(500.f, 0.f, 0.f))
999 Объявляет — const float SizeNear = Env.QueryScreenSize(AssetNear->GetSSAMAssetHandle()).MaxSize;
1000 Объявляет — const float SizeFar = Env.QueryScreenSize(AssetFar->GetSSAMAssetHandle()).MaxSize;
1001 Объявляет — const float SizeHighTexel = Env.QueryScreenSize(AssetHighTexel->GetSSAMAssetHandle()).MaxSize;
1002 Объявляет — const float SizeLowTexel = Env.QueryScreenSize(AssetLowTexel->GetSSAMAssetHandle()).MaxSize;
1005 Вызывает TestTrue(FString::Printf(TEXT("Nearer (%.2f) > Farther (%.2f)"), SizeNear, SizeFar), SizeNear > SizeFar)
1008 Вызывает TestTrue(FString::Printf(TEXT("HighTexel (%.2f) > LowTexel (%.2f)"), SizeHighTexel, SizeLowTexel), SizeHighTexel > SizeLowTexel)
1012 Объявляет — const float Ratio = SizeHighTexel / SizeNear;
1013 Вызывает TestTrue(FString::Printf(TEXT("Texel factor 2x ratio is ~2.0 (actual: %.3f)"), Ratio), FMath::IsNearlyEqual(Ratio, 2.0f, 0.01f))
1015 Возвращает true
```

<a id="sym-1356915"></a>

## SSAMTests::FSSAMScreenSizeUpdatesOnMove::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 1025 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMScreenSizeUpdatesOnMove,SSAM_TEST_NAME".StreamingQuery.UpdatesOnMove",TestFlags)bool SSAMTests::FSSAMScreenSizeUpdatesOnMove::RunTest(const FString & Parameters)
```

AST · строки 1025–1046

```
1027 Объявляет — FSSAMTestEnvironment Env;
1029 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
1030 Вызывает Env.SpawnTestComponent({ { Asset, 512.f } }, FBoxSphereBounds(FVector::ZeroVector, FVector(100.f), 100.f))
1031 Вызывает Env.ProcessSSAM()
1033 Объявляет — const FSSAMAssetHandle AssetHandle = Asset->GetSSAMAssetHandle();
1034 Вызывает TestTrue(TEXT("Asset registered"), FSimpleStreamableAssetManager::IsAssetRegistered(AssetHandle))
1036 Вызывает Env.UpdateBoundSizes(FVector(5000.f, 0.f, 0.f))
1037 Объявляет — const float SizeFar = Env.QueryScreenSize(AssetHandle).MaxSize;
1038 Вызывает Env.UpdateBoundSizes(FVector(500.f, 0.f, 0.f))
1039 Объявляет — const float SizeNear = Env.QueryScreenSize(AssetHandle).MaxSize;
1041 Вызывает TestTrue(TEXT("Far screen size is positive"), SizeFar > 0.f)
1042 Вызывает TestTrue(TEXT("Near screen size is positive"), SizeNear > 0.f)
1043 Вызывает TestTrue(TEXT("Closer view produces larger screen size"), SizeNear > SizeFar)
1045 Возвращает true
```

<a id="sym-1356916"></a>

## SSAMTests::FSSAMForceMipStreaming::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 1056 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMForceMipStreaming,SSAM_TEST_NAME".StreamingQuery.ForceMipStreaming",TestFlags)bool SSAMTests::FSSAMForceMipStreaming::RunTest(const FString & Parameters)
```

AST · строки 1056–1080

```
1058 Объявляет — FSSAMTestEnvironment Env;
1060 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
1061 Объявляет — const FBoxSphereBounds Bounds(FVector::ZeroVector, FVector(100.f), 100.f);
1062 Объявляет — USSAMTestComponent* Comp = Env.SpawnTestComponent({ { Asset, 512.f } }, Bounds);
1065 Записывает в Comp->bForceMipStreaming значение true
1066 Вызывает Comp->MarkRenderStateDirty()
1067 Вызывает Comp->RecreateRenderState_Concurrent()
1068 Вызывает Env.ProcessSSAM()
1070 Объявляет — const FSSAMAssetHandle AssetHandle = Asset->GetSSAMAssetHandle();
1071 Вызывает TestTrue(TEXT("Asset registered"), FSimpleStreamableAssetManager::IsAssetRegistered(AssetHandle))
1074 Вызывает Env.UpdateBoundSizes(FVector(100000.f, 0.f, 0.f))
1075 Объявляет — FSSAMTestEnvironment::FScreenSizeResult Result = Env.QueryScreenSize(AssetHandle);
1077 Вызывает TestEqual(TEXT("ForceMipStreaming produces FLT_MAX screen size"), Result.MaxSize, FLT_MAX)
1079 Возвращает true
```

<a id="sym-1356917"></a>

## SSAMTests::FSSAMVisibilityBasedStreaming::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 1097 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMVisibilityBasedStreaming,SSAM_TEST_NAME".StreamingQuery.VisibilityBased",TestFlags)bool SSAMTests::FSSAMVisibilityBasedStreaming::RunTest(const FString & Parameters)
```

AST · строки 1097–1123

```
1099 Объявляет — FSSAMTestEnvironment Env;
1102 Объявляет — IConsoleVariable* VisibilityCVar = IConsoleManager::Get().FindConsoleVariable( TEXT("s.StreamableAssets.SimpleStreamableAssetManager.ConsiderVisibility"));
1103 Вызывает TestNotNull(TEXT("ConsiderVisibility CVar exists"), VisibilityCVar)
1104 Объявляет — const int32 OriginalValue = VisibilityCVar->GetInt();
1105 Вызывает VisibilityCVar->Set(1, ECVF_SetByCode)
1107 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
1108 Вызывает Env.SpawnTestComponent({ { Asset, 512.f } }, FBoxSphereBounds(FVector::ZeroVector, FVector(100.f), 100.f))
1109 Вызывает Env.ProcessSSAM()
1111 Объявляет — const FSSAMAssetHandle AssetHandle = Asset->GetSSAMAssetHandle();
1112 Вызывает TestTrue(TEXT("Asset registered"), FSimpleStreamableAssetManager::IsAssetRegistered(AssetHandle))
1114 Вызывает Env.UpdateBoundSizes(FVector(500.f, 0.f, 0.f))
1115 Объявляет — FSSAMTestEnvironment::FScreenSizeResult Result = Env.QueryScreenSize(AssetHandle);
1117 Вызывает TestTrue(TEXT("MaxSize is positive for non-visible object"), Result.MaxSize > 0.f)
1118 Вызывает TestEqual(TEXT("MaxSize_VisibleOnly is 0 for never-rendered object"), Result.MaxSizeVisibleOnly, 0.f)
1121 Вызывает VisibilityCVar->Set(OriginalValue, ECVF_SetByCode)
1122 Возвращает true
```

<a id="sym-1356918"></a>

## SSAMTests::FSSAMViewInsideBounds::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 1134 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMViewInsideBounds,SSAM_TEST_NAME".StreamingQuery.ViewInsideBounds",TestFlags)bool SSAMTests::FSSAMViewInsideBounds::RunTest(const FString & Parameters)
```

AST · строки 1134–1161

```
1136 Объявляет — FSSAMTestEnvironment Env;
1138 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
1140 Объявляет — const float TexelFactor = 512.f;
1141 Объявляет — const FBoxSphereBounds Bounds(FVector::ZeroVector, FVector(500.f), 500.f);
1142 Вызывает Env.SpawnTestComponent({ { Asset, TexelFactor } }, Bounds)
1143 Вызывает Env.ProcessSSAM()
1145 Объявляет — const FSSAMAssetHandle AssetHandle = Asset->GetSSAMAssetHandle();
1146 Вызывает TestTrue(TEXT("Asset registered"), FSimpleStreamableAssetManager::IsAssetRegistered(AssetHandle))
1149 Объявляет — const float ScreenSizeParam = 1920.f;
1150 Вызывает Env.UpdateBoundSizes(FVector::ZeroVector, ScreenSizeParam)
1151 Объявляет — FSSAMTestEnvironment::FScreenSizeResult Result = Env.QueryScreenSize(AssetHandle);
1156 Объявляет — const float ExpectedMaxSize = TexelFactor * ScreenSizeParam;
1157 Вызывает TestTrue(FString::Printf(TEXT("View inside bounds: MaxSize (%.2f) matches expected (%.2f) within 1%%"), Result.MaxSize, ExpectedMaxSize), FMath::IsNearlyEqual(Result.MaxSize, ExpectedMaxSize, ExpectedMaxSize * 0.01f))
1160 Возвращает true
```

<a id="sym-1356919"></a>

## SSAMTests::FSSAMMultipleViews::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 1170 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMMultipleViews,SSAM_TEST_NAME".StreamingQuery.MultipleViews",TestFlags)bool SSAMTests::FSSAMMultipleViews::RunTest(const FString & Parameters)
```

AST · строки 1170–1196

```
1172 Объявляет — FSSAMTestEnvironment Env;
1174 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
1175 Объявляет — const float TexelFactor = 512.f;
1176 Вызывает Env.SpawnTestComponent({ { Asset, TexelFactor } }, FBoxSphereBounds(FVector::ZeroVector, FVector(100.f), 100.f))
1177 Вызывает Env.ProcessSSAM()
1179 Объявляет — const FSSAMAssetHandle AssetHandle = Asset->GetSSAMAssetHandle();
1180 Вызывает TestTrue(TEXT("Asset registered"), FSimpleStreamableAssetManager::IsAssetRegistered(AssetHandle))
1183 Вызывает Env.UpdateBoundSizes(FVector(500.f, 0.f, 0.f))
1184 Объявляет — const float SizeNearOnly = Env.QueryScreenSize(AssetHandle).MaxSize;
1187 Объявляет — const FVector MultiViewOrigins[] = { FVector(10000.f, 0.f, 0.f), FVector(500.f, 0.f, 0.f) };
1188 Вызывает Env.UpdateBoundSizes(MultiViewOrigins)
1189 Объявляет — const float MaxSizeMulti = Env.QueryScreenSize(AssetHandle).MaxSize;
1192 Вызывает TestTrue(FString::Printf(TEXT("Multi-view (%.2f) matches near-only (%.2f) within 1%%"), MaxSizeMulti, SizeNearOnly), FMath::IsNearlyEqual(MaxSizeMulti, SizeNearOnly, SizeNearOnly * 0.01f))
1195 Возвращает true
```

<a id="sym-1356920"></a>

## SSAMTests::FSSAMMaxDrawDistance::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 1208 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMMaxDrawDistance,SSAM_TEST_NAME".StreamingQuery.MaxDrawDistance",TestFlags)bool SSAMTests::FSSAMMaxDrawDistance::RunTest(const FString & Parameters)
```

AST · строки 1208–1236

```
1210 Объявляет — FSSAMTestEnvironment Env;
1212 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
1215 Объявляет — const FBoxSphereBounds Bounds(FVector::ZeroVector, FVector(100.f), 100.f);
1216 Объявляет — USSAMTestComponent* Comp = Env.SpawnTestComponent({ { Asset, 512.f } }, Bounds);
1217 Записывает в Comp->CachedMaxDrawDistance значение 1000.f
1220 Вызывает Comp->MarkRenderStateDirty()
1221 Вызывает Comp->RecreateRenderState_Concurrent()
1222 Вызывает Env.ProcessSSAM()
1224 Объявляет — const FSSAMAssetHandle AssetHandle = Asset->GetSSAMAssetHandle();
1225 Вызывает TestTrue(TEXT("Asset registered"), FSimpleStreamableAssetManager::IsAssetRegistered(AssetHandle))
1228 Вызывает Env.UpdateBoundSizes(FVector(500.f, 0.f, 0.f))
1229 Вызывает TestTrue(TEXT("Within range: MaxSize_VisibleOnly is positive"), Env.QueryScreenSize(AssetHandle).MaxSizeVisibleOnly > 0.f)
1232 Вызывает Env.UpdateBoundSizes(FVector(5000.f, 0.f, 0.f))
1233 Вызывает TestEqual(TEXT("Beyond range: MaxSize_VisibleOnly is 0"), Env.QueryScreenSize(AssetHandle).MaxSizeVisibleOnly, 0.f)
1235 Возвращает true
```

<a id="sym-1356921"></a>

## SSAMTests::FSSAMStreamingScaleFactor::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 1247 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMStreamingScaleFactor,SSAM_TEST_NAME".StreamingQuery.ScaleFactor",TestFlags)bool SSAMTests::FSSAMStreamingScaleFactor::RunTest(const FString & Parameters)
```

AST · строки 1247–1294

```
1249 Объявляет — FSSAMTestEnvironment Env;
1251 Объявляет — USSAMTestStreamableAsset* AssetUnscaled = Env.CreateTestAsset();
1252 Объявляет — USSAMTestStreamableAsset* AssetScaled = Env.CreateTestAsset();
1254 Объявляет — const FBoxSphereBounds Bounds(FVector::ZeroVector, FVector(100.f), 100.f);
1258 Объявляет — USSAMTestComponent* Comp = Env.SpawnTestComponent({ { AssetUnscaled, 512.f } }, Bounds);
1259 Записывает в Comp->bSupportScaleFactor значение true
1260 Вызывает Comp->SetWorldScale3D(FVector(1.f))
1261 Вызывает Comp->MarkRenderStateDirty()
1262 Вызывает Comp->RecreateRenderState_Concurrent()
1267 Объявляет — USSAMTestComponent* Comp = Env.SpawnTestComponent({ { AssetScaled, 512.f } }, Bounds);
1268 Записывает в Comp->bSupportScaleFactor значение true
1269 Вызывает Comp->SetWorldScale3D(FVector(2.f))
1270 Вызывает Comp->MarkRenderStateDirty()
1271 Вызывает Comp->RecreateRenderState_Concurrent()
1274 Вызывает Env.ProcessSSAM()
1276 Вызывает TestTrue(TEXT("Unscaled asset registered"), FSimpleStreamableAssetManager::IsAssetRegistered(AssetUnscaled->GetSSAMAssetHandle()))
1277 Вызывает TestTrue(TEXT("Scaled asset registered"), FSimpleStreamableAssetManager::IsAssetRegistered(AssetScaled->GetSSAMAssetHandle()))
1280 Вызывает Env.UpdateBoundSizes(FVector(1000.f, 0.f, 0.f))
1282 Объявляет — const float SizeUnscaled = Env.QueryScreenSize(AssetUnscaled->GetSSAMAssetHandle()).MaxSize;
1283 Объявляет — const float SizeScaled = Env.QueryScreenSize(AssetScaled->GetSSAMAssetHandle()).MaxSize;
1285 Вызывает TestTrue(TEXT("Unscaled screen size is positive"), SizeUnscaled > 0.f)
1286 Вызывает TestTrue(TEXT("Scaled screen size is positive"), SizeScaled > 0.f)
1290 Объявляет — const float Ratio = SizeScaled / SizeUnscaled;
1291 Вызывает TestTrue(FString::Printf(TEXT("2x scale produces ratio > 2.0 (actual: %.3f)"), Ratio), Ratio > 2.0f)
1293 Возвращает true
```

<a id="sym-1356922"></a>

## SSAMTests::FSSAMBoostFactor::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 1305 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMBoostFactor,SSAM_TEST_NAME".StreamingQuery.BoostFactor",TestFlags)bool SSAMTests::FSSAMBoostFactor::RunTest(const FString & Parameters)
```

AST · строки 1305–1329

```
1307 Объявляет — FSSAMTestEnvironment Env;
1309 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
1310 Вызывает Env.SpawnTestComponent({ { Asset, 512.f } }, FBoxSphereBounds(FVector::ZeroVector, FVector(100.f), 100.f))
1311 Вызывает Env.ProcessSSAM()
1313 Объявляет — const FSSAMAssetHandle AssetHandle = Asset->GetSSAMAssetHandle();
1314 Вызывает TestTrue(TEXT("Asset registered"), FSimpleStreamableAssetManager::IsAssetRegistered(AssetHandle))
1316 Вызывает Env.UpdateBoundSizes(FVector(1000.f, 0.f, 0.f), 1920.f, 1.0f)
1317 Объявляет — const float VisibleOnly_1x = Env.QueryScreenSize(AssetHandle).MaxSizeVisibleOnly;
1319 Вызывает Env.UpdateBoundSizes(FVector(1000.f, 0.f, 0.f), 1920.f, 2.0f)
1320 Объявляет — const float VisibleOnly_2x = Env.QueryScreenSize(AssetHandle).MaxSizeVisibleOnly;
1322 Вызывает TestTrue(TEXT("VisibleOnly with 1x boost is positive"), VisibleOnly_1x > 0.f)
1323 Вызывает TestTrue(TEXT("VisibleOnly with 2x boost is positive"), VisibleOnly_2x > 0.f)
1325 Объявляет — const float Ratio = VisibleOnly_2x / VisibleOnly_1x;
1326 Вызывает TestTrue(FString::Printf(TEXT("2x boost ratio is ~2.0 (actual: %.3f)"), Ratio), FMath::IsNearlyEqual(Ratio, 2.0f, 0.1f))
1328 Возвращает true
```

<a id="sym-1356923"></a>

## SSAMTests::FSSAMObjectMovementUpdate::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 1341 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMObjectMovementUpdate,SSAM_TEST_NAME".StreamingQuery.ObjectMovement",TestFlags)bool SSAMTests::FSSAMObjectMovementUpdate::RunTest(const FString & Parameters)
```

AST · строки 1341–1387

```
1343 Объявляет — FSSAMTestEnvironment Env;
1345 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
1348 Объявляет — USSAMTestComponent* Comp = Env.SpawnTestComponent({ { Asset, 512.f } }, FBoxSphereBounds(FVector::ZeroVector, FVector(100.f), 100.f));
1349 Вызывает Env.ProcessSSAM()
1351 Объявляет — const FSSAMAssetHandle AssetHandle = Asset->GetSSAMAssetHandle();
1352 Вызывает TestTrue(TEXT("Asset registered"), FSimpleStreamableAssetManager::IsAssetRegistered(AssetHandle))
1355 Вызывает Env.UpdateBoundSizes(FVector(1000.f, 0.f, 0.f))
1356 Объявляет — const float SizeAtOrigin = Env.QueryScreenSize(AssetHandle).MaxSize;
1357 Вызывает TestTrue(TEXT("Screen size at origin is positive"), SizeAtOrigin > 0.f)
1372 Вызывает Comp->SetWorldLocation(FVector(800.f, 0.f, 0.f))
1373 Вызывает Comp->SendRenderTransform_Concurrent()
1374 Вызывает FlushRenderingCommands()
1375 Вызывает Env.ProcessSSAM()
1377 Вызывает Env.UpdateBoundSizes(FVector(1000.f, 0.f, 0.f))
1378 Объявляет — const float SizeAfterMove = Env.QueryScreenSize(AssetHandle).MaxSize;
1379 Вызывает TestTrue(TEXT("Screen size after move is positive"), SizeAfterMove > 0.f)
1384 Вызывает TestTrue(FString::Printf(TEXT("Screen size increased after moving closer: %.2f > %.2f"), SizeAfterMove, SizeAtOrigin), SizeAfterMove > SizeAtOrigin)
1386 Возвращает true
```

<a id="sym-1356924"></a>

## SSAMTests::FSSAMComponentScaleFlagOptOut::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 1415 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMComponentScaleFlagOptOut,SSAM_TEST_NAME".ComponentScale.FlagOptOut",TestFlags)bool SSAMTests::FSSAMComponentScaleFlagOptOut::RunTest(const FString & Parameters)
```

AST · строки 1415–1463

```
1417 Объявляет — FSSAMTestEnvironment Env;
1419 Объявляет — USSAMTestStreamableAsset* AssetFlagTrue = Env.CreateTestAsset();
1420 Объявляет — USSAMTestStreamableAsset* AssetFlagFalse = Env.CreateTestAsset();
1422 Объявляет — const FBoxSphereBounds Bounds(FVector::ZeroVector, FVector(100.f), 100.f);
1423 Объявляет — const float TexelFactor = 512.f;
1427 Объявляет — USSAMTestComponent* Comp = Env.SpawnTestComponent( { FSSAMTestAssetEntry{ AssetFlagTrue, TexelFactor, /*bAffectedByComponentScale*/ true } }, Bounds);
1429 Записывает в Comp->bSupportScaleFactor значение true
1430 Вызывает Comp->SetWorldScale3D(FVector(2.f))
1431 Вызывает Comp->MarkRenderStateDirty()
1432 Вызывает Comp->RecreateRenderState_Concurrent()
1437 Объявляет — USSAMTestComponent* Comp = Env.SpawnTestComponent( { FSSAMTestAssetEntry{ AssetFlagFalse, TexelFactor, /*bAffectedByComponentScale*/ false } }, Bounds);
1439 Записывает в Comp->bSupportScaleFactor значение true
1440 Вызывает Comp->SetWorldScale3D(FVector(2.f))
1441 Вызывает Comp->MarkRenderStateDirty()
1442 Вызывает Comp->RecreateRenderState_Concurrent()
1445 Вызывает Env.ProcessSSAM()
1446 Вызывает Env.UpdateBoundSizes(FVector(1000.f, 0.f, 0.f))
1448 Объявляет — const float SizeFlagTrue = Env.QueryScreenSize(AssetFlagTrue->GetSSAMAssetHandle()).MaxSize;
1449 Объявляет — const float SizeFlagFalse = Env.QueryScreenSize(AssetFlagFalse->GetSSAMAssetHandle()).MaxSize;
1451 Вызывает TestTrue(TEXT("flag=true MaxSize > 0"), SizeFlagTrue > 0.f)
1452 Вызывает TestTrue(TEXT("flag=false MaxSize > 0"), SizeFlagFalse > 0.f)
1458 Объявляет — const float Ratio = SizeFlagTrue / SizeFlagFalse;
1459 Вызывает TestTrue(FString::Printf(TEXT("flag=true vs flag=false ratio is ~2.0 (actual: %.3f)"), Ratio), FMath::IsNearlyEqual(Ratio, 2.0f, 0.05f))
1462 Возвращает true
```

<a id="sym-1356925"></a>

## SSAMTests::FSSAMFallbackComponentScale::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 1480 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMFallbackComponentScale,SSAM_TEST_NAME".ComponentScale.FallbackComponentScale",TestFlags)bool SSAMTests::FSSAMFallbackComponentScale::RunTest(const FString & Parameters)
```

AST · строки 1480–1526

```
1482 Объявляет — FSSAMTestEnvironment Env;
1484 Объявляет — USSAMTestStreamableAsset* AssetUnscaled = Env.CreateTestAsset();
1485 Объявляет — USSAMTestStreamableAsset* AssetScaled = Env.CreateTestAsset();
1487 Объявляет — const FBoxSphereBounds Bounds(FVector::ZeroVector, FVector(100.f), 100.f);
1488 Объявляет — const float TexelFactor = 512.f;
1492 Объявляет — USSAMTestComponent* Comp = Env.SpawnTestFallbackComponent({ FSSAMTestAssetEntry{ AssetUnscaled, TexelFactor } }, Bounds);
1493 Записывает в Comp->bSupportScaleFactor значение true
1494 Вызывает Comp->SetWorldScale3D(FVector(1.f))
1495 Вызывает Comp->MarkRenderStateDirty()
1496 Вызывает Comp->RecreateRenderState_Concurrent()
1501 Объявляет — USSAMTestComponent* Comp = Env.SpawnTestFallbackComponent({ FSSAMTestAssetEntry{ AssetScaled, TexelFactor } }, Bounds);
1502 Записывает в Comp->bSupportScaleFactor значение true
1503 Вызывает Comp->SetWorldScale3D(FVector(2.f))
1504 Вызывает Comp->MarkRenderStateDirty()
1505 Вызывает Comp->RecreateRenderState_Concurrent()
1508 Вызывает Env.ProcessFallbackRegistrations()
1509 Вызывает Env.ProcessSSAM()
1510 Вызывает Env.UpdateBoundSizes(FVector(1000.f, 0.f, 0.f))
1512 Объявляет — const float SizeUnscaled = Env.QueryScreenSize(AssetUnscaled->GetSSAMAssetHandle()).MaxSize;
1513 Объявляет — const float SizeScaled = Env.QueryScreenSize(AssetScaled->GetSSAMAssetHandle()).MaxSize;
1515 Вызывает TestTrue(TEXT("unscaled MaxSize > 0"), SizeUnscaled > 0.f)
1516 Вызывает TestTrue(TEXT("scaled MaxSize > 0"), SizeScaled > 0.f)
1522 Объявляет — const float Ratio = SizeScaled / SizeUnscaled;
1523 Вызывает TestTrue(FString::Printf(TEXT("fallback path: 2x scale produces ratio > 2.0 (actual: %.3f)"), Ratio), Ratio > 2.0f)
1525 Возвращает true
```

<a id="sym-1356926"></a>

## SSAMTests::FSSAMMeshTransformScaleNotApplied::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 1544 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMMeshTransformScaleNotApplied,SSAM_TEST_NAME".ComponentScale.MeshTransformScaleNotApplied",TestFlags)bool SSAMTests::FSSAMMeshTransformScaleNotApplied::RunTest(const FString & Parameters)
```

AST · строки 1544–1584

```
1546 Объявляет — FSSAMTestEnvironment Env;
1548 Объявляет — USSAMTestStreamableAsset* TextureAsset = Env.CreateTestAsset();
1549 Объявляет — USSAMTestStreamableAsset* MeshAsset = Env.CreateTestAsset();
1551 Объявляет — const FBoxSphereBounds Bounds(FVector::ZeroVector, FVector(100.f), 100.f);
1552 Объявляет — const float TexelFactor = 512.f;
1556 Объявляет — USSAMTestComponent* Comp = Env.SpawnTestComponent( { FSSAMTestAssetEntry{ TextureAsset, TexelFactor, /*bAffectedByComponentScale*/ true }, FSSAMTestAssetEntry{ MeshAsset, TexelFactor, /*bAffectedByComponentScale*/ false }, }, Bounds);
1561 Записывает в Comp->bSupportScaleFactor значение true
1562 Вызывает Comp->SetWorldScale3D(FVector(2.f))
1563 Вызывает Comp->MarkRenderStateDirty()
1564 Вызывает Comp->RecreateRenderState_Concurrent()
1567 Вызывает Env.ProcessSSAM()
1568 Вызывает Env.UpdateBoundSizes(FVector(1000.f, 0.f, 0.f))
1570 Объявляет — const float SizeTexture = Env.QueryScreenSize(TextureAsset->GetSSAMAssetHandle(), EStreamableRenderAssetType::Texture).MaxSize;
1571 Объявляет — const float SizeMesh = Env.QueryScreenSize(MeshAsset->GetSSAMAssetHandle(), EStreamableRenderAssetType::StaticMesh).MaxSize;
1573 Вызывает TestTrue(TEXT("texture MaxSize > 0"), SizeTexture > 0.f)
1574 Вызывает TestTrue(TEXT("mesh MaxSize > 0"), SizeMesh > 0.f)
1579 Объявляет — const float Ratio = SizeTexture / SizeMesh;
1580 Вызывает TestTrue(FString::Printf(TEXT("texture (with TS) vs mesh (no TS) ratio is ~2.0 (actual: %.3f)"), Ratio), FMath::IsNearlyEqual(Ratio, 2.0f, 0.01f))
1583 Возвращает true
```

<a id="sym-1356927"></a>

## SSAMTests::FSSAMFallbackComponentScaleFlagOptOut::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 1599 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMFallbackComponentScaleFlagOptOut,SSAM_TEST_NAME".ComponentScale.FallbackFlagOptOut",TestFlags)bool SSAMTests::FSSAMFallbackComponentScaleFlagOptOut::RunTest(const FString & Parameters)
```

AST · строки 1599–1646

```
1601 Объявляет — FSSAMTestEnvironment Env;
1603 Объявляет — USSAMTestStreamableAsset* AssetFlagTrue = Env.CreateTestAsset();
1604 Объявляет — USSAMTestStreamableAsset* AssetFlagFalse = Env.CreateTestAsset();
1606 Объявляет — const FBoxSphereBounds Bounds(FVector::ZeroVector, FVector(100.f), 100.f);
1607 Объявляет — const float TexelFactor = 512.f;
1611 Объявляет — USSAMTestComponent* Comp = Env.SpawnTestFallbackComponent( { FSSAMTestAssetEntry{ AssetFlagTrue, TexelFactor, /*bAffectedByComponentScale*/ true } }, Bounds);
1613 Записывает в Comp->bSupportScaleFactor значение true
1614 Вызывает Comp->SetWorldScale3D(FVector(2.f))
1615 Вызывает Comp->MarkRenderStateDirty()
1616 Вызывает Comp->RecreateRenderState_Concurrent()
1621 Объявляет — USSAMTestComponent* Comp = Env.SpawnTestFallbackComponent( { FSSAMTestAssetEntry{ AssetFlagFalse, TexelFactor, /*bAffectedByComponentScale*/ false } }, Bounds);
1623 Записывает в Comp->bSupportScaleFactor значение true
1624 Вызывает Comp->SetWorldScale3D(FVector(2.f))
1625 Вызывает Comp->MarkRenderStateDirty()
1626 Вызывает Comp->RecreateRenderState_Concurrent()
1629 Вызывает Env.ProcessFallbackRegistrations()
1630 Вызывает Env.ProcessSSAM()
1631 Вызывает Env.UpdateBoundSizes(FVector(1000.f, 0.f, 0.f))
1633 Объявляет — const float SizeFlagTrue = Env.QueryScreenSize(AssetFlagTrue->GetSSAMAssetHandle()).MaxSize;
1634 Объявляет — const float SizeFlagFalse = Env.QueryScreenSize(AssetFlagFalse->GetSSAMAssetHandle()).MaxSize;
1636 Вызывает TestTrue(TEXT("fallback flag=true MaxSize > 0"), SizeFlagTrue > 0.f)
1637 Вызывает TestTrue(TEXT("fallback flag=false MaxSize > 0"), SizeFlagFalse > 0.f)
1641 Объявляет — const float Ratio = SizeFlagTrue / SizeFlagFalse;
1642 Вызывает TestTrue(FString::Printf(TEXT("fallback flag=true vs flag=false ratio is ~2.0 (actual: %.3f)"), Ratio), FMath::IsNearlyEqual(Ratio, 2.0f, 0.05f))
1645 Возвращает true
```

<a id="sym-1356928"></a>

## SSAMTests::FSSAMFallbackMeshTransformScaleNotApplied::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 1663 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMFallbackMeshTransformScaleNotApplied,SSAM_TEST_NAME".ComponentScale.FallbackMeshTransformScaleNotApplied",TestFlags)bool SSAMTests::FSSAMFallbackMeshTransformScaleNotApplied::RunTest(const FString & Parameters)
```

AST · строки 1663–1704

```
1665 Объявляет — FSSAMTestEnvironment Env;
1667 Объявляет — USSAMTestStreamableAsset* TextureAsset = Env.CreateTestAsset();
1668 Объявляет — USSAMTestStreamableAsset* MeshAsset = Env.CreateTestAsset();
1670 Объявляет — const FBoxSphereBounds Bounds(FVector::ZeroVector, FVector(100.f), 100.f);
1671 Объявляет — const float TexelFactor = 512.f;
1674 Объявляет — USSAMTestComponent* Comp = Env.SpawnTestFallbackComponent( { FSSAMTestAssetEntry{ TextureAsset, TexelFactor, /*bAffectedByComponentScale*/ true }, FSSAMTestAssetEntry{ MeshAsset, TexelFactor, /*bAffectedByComponentScale*/ false }, }, Bounds);
1679 Записывает в Comp->bSupportScaleFactor значение true
1680 Вызывает Comp->SetWorldScale3D(FVector(2.f))
1681 Вызывает Comp->MarkRenderStateDirty()
1682 Вызывает Comp->RecreateRenderState_Concurrent()
1685 Вызывает Env.ProcessFallbackRegistrations()
1686 Вызывает Env.ProcessSSAM()
1687 Вызывает Env.UpdateBoundSizes(FVector(1000.f, 0.f, 0.f))
1689 Объявляет — const float SizeTexture = Env.QueryScreenSize(TextureAsset->GetSSAMAssetHandle(), EStreamableRenderAssetType::Texture).MaxSize;
1690 Объявляет — const float SizeMesh = Env.QueryScreenSize(MeshAsset->GetSSAMAssetHandle(), EStreamableRenderAssetType::StaticMesh).MaxSize;
1692 Вызывает TestTrue(TEXT("fallback texture MaxSize > 0"), SizeTexture > 0.f)
1693 Вызывает TestTrue(TEXT("fallback mesh MaxSize > 0"), SizeMesh > 0.f)
1699 Объявляет — const float Ratio = SizeTexture / SizeMesh;
1700 Вызывает TestTrue(FString::Printf(TEXT("fallback texture (with TS) vs fallback mesh (no TS) ratio is ~2.0 (actual: %.3f)"), Ratio), FMath::IsNearlyEqual(Ratio, 2.0f, 0.05f))
1703 Возвращает true
```

<a id="sym-1356929"></a>

## SSAMTests::FSSAMMeshScaleViaBoundsOnly::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 1723 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMMeshScaleViaBoundsOnly,SSAM_TEST_NAME".ComponentScale.MeshScaleViaBoundsOnly",TestFlags)bool SSAMTests::FSSAMMeshScaleViaBoundsOnly::RunTest(const FString & Parameters)
```

AST · строки 1723–1767

```
1725 Объявляет — FSSAMTestEnvironment Env;
1727 Объявляет — USSAMTestStreamableAsset* MeshUnscaled = Env.CreateTestAsset();
1728 Объявляет — USSAMTestStreamableAsset* MeshScaled = Env.CreateTestAsset();
1730 Объявляет — const FBoxSphereBounds Bounds(FVector::ZeroVector, FVector(100.f), 100.f);
1731 Объявляет — const float TexelFactor = 512.f;
1735 Объявляет — USSAMTestComponent* Comp = Env.SpawnTestComponent( { FSSAMTestAssetEntry{ MeshUnscaled, TexelFactor, /*bAffectedByComponentScale*/ false } }, Bounds);
1737 Записывает в Comp->bSupportScaleFactor значение true
1738 Вызывает Comp->SetWorldScale3D(FVector(1.f))
1739 Вызывает Comp->MarkRenderStateDirty()
1740 Вызывает Comp->RecreateRenderState_Concurrent()
1745 Объявляет — USSAMTestComponent* Comp = Env.SpawnTestComponent( { FSSAMTestAssetEntry{ MeshScaled, TexelFactor, /*bAffectedByComponentScale*/ false } }, Bounds);
1747 Записывает в Comp->bSupportScaleFactor значение true
1748 Вызывает Comp->SetWorldScale3D(FVector(2.f))
1749 Вызывает Comp->MarkRenderStateDirty()
1750 Вызывает Comp->RecreateRenderState_Concurrent()
1753 Вызывает Env.ProcessSSAM()
1754 Вызывает Env.UpdateBoundSizes(FVector(1000.f, 0.f, 0.f))
1756 Объявляет — const float SizeUnscaled = Env.QueryScreenSize(MeshUnscaled->GetSSAMAssetHandle(), EStreamableRenderAssetType::StaticMesh).MaxSize;
1757 Объявляет — const float SizeScaled = Env.QueryScreenSize(MeshScaled->GetSSAMAssetHandle(), EStreamableRenderAssetType::StaticMesh).MaxSize;
1759 Вызывает TestTrue(TEXT("unscaled mesh MaxSize > 0"), SizeUnscaled > 0.f)
1760 Вызывает TestTrue(TEXT("scaled mesh MaxSize > 0"), SizeScaled > 0.f)
1762 Объявляет — const float Ratio = SizeScaled / SizeUnscaled;
1763 Вызывает TestTrue(FString::Printf(TEXT("mesh: scale=2 vs scale=1 ratio is ~1.125 (distance bonus only) (actual: %.3f)"), Ratio), FMath::IsNearlyEqual(Ratio, 1.125f, 0.02f))
1766 Возвращает true
```

<a id="sym-1356930"></a>

## SSAMTests::FSSAMFallbackMeshScaleViaBoundsOnly::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 1780 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMFallbackMeshScaleViaBoundsOnly,SSAM_TEST_NAME".ComponentScale.FallbackMeshScaleViaBoundsOnly",TestFlags)bool SSAMTests::FSSAMFallbackMeshScaleViaBoundsOnly::RunTest(const FString & Parameters)
```

AST · строки 1780–1823

```
1782 Объявляет — FSSAMTestEnvironment Env;
1784 Объявляет — USSAMTestStreamableAsset* MeshUnscaled = Env.CreateTestAsset();
1785 Объявляет — USSAMTestStreamableAsset* MeshScaled = Env.CreateTestAsset();
1787 Объявляет — const FBoxSphereBounds Bounds(FVector::ZeroVector, FVector(100.f), 100.f);
1788 Объявляет — const float TexelFactor = 512.f;
1791 Объявляет — USSAMTestComponent* Comp = Env.SpawnTestFallbackComponent( { FSSAMTestAssetEntry{ MeshUnscaled, TexelFactor, /*bAffectedByComponentScale*/ false } }, Bounds);
1793 Записывает в Comp->bSupportScaleFactor значение true
1794 Вызывает Comp->SetWorldScale3D(FVector(1.f))
1795 Вызывает Comp->MarkRenderStateDirty()
1796 Вызывает Comp->RecreateRenderState_Concurrent()
1800 Объявляет — USSAMTestComponent* Comp = Env.SpawnTestFallbackComponent( { FSSAMTestAssetEntry{ MeshScaled, TexelFactor, /*bAffectedByComponentScale*/ false } }, Bounds);
1802 Записывает в Comp->bSupportScaleFactor значение true
1803 Вызывает Comp->SetWorldScale3D(FVector(2.f))
1804 Вызывает Comp->MarkRenderStateDirty()
1805 Вызывает Comp->RecreateRenderState_Concurrent()
1808 Вызывает Env.ProcessFallbackRegistrations()
1809 Вызывает Env.ProcessSSAM()
1810 Вызывает Env.UpdateBoundSizes(FVector(1000.f, 0.f, 0.f))
1812 Объявляет — const float SizeUnscaled = Env.QueryScreenSize(MeshUnscaled->GetSSAMAssetHandle(), EStreamableRenderAssetType::StaticMesh).MaxSize;
1813 Объявляет — const float SizeScaled = Env.QueryScreenSize(MeshScaled->GetSSAMAssetHandle(), EStreamableRenderAssetType::StaticMesh).MaxSize;
1815 Вызывает TestTrue(TEXT("unscaled fallback mesh MaxSize > 0"), SizeUnscaled > 0.f)
1816 Вызывает TestTrue(TEXT("scaled fallback mesh MaxSize > 0"), SizeScaled > 0.f)
1818 Объявляет — const float Ratio = SizeScaled / SizeUnscaled;
1819 Вызывает TestTrue(FString::Printf(TEXT("fallback mesh: scale=2 vs scale=1 ratio is ~1.125 (distance bonus only) (actual: %.3f)"), Ratio), FMath::IsNearlyEqual(Ratio, 1.125f, 0.02f))
1822 Возвращает true
```

<a id="sym-1356931"></a>

## SSAMTests::FSSAMEmptyProcess::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 1840 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMEmptyProcess,SSAM_TEST_NAME".Lifecycle.EmptyProcess",TestFlags)bool SSAMTests::FSSAMEmptyProcess::RunTest(const FString & Parameters)
```

AST · строки 1840–1861

```
1842 Объявляет — FSSAMTestEnvironment Env;
1845 Вызывает Env.ProcessSSAM()
1846 Вызывает Env.ProcessSSAM()
1847 Вызывает Env.ProcessSSAM()
1850 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
1851 Вызывает Env.SpawnTestComponent({ { Asset, 512.f } })
1852 Вызывает Env.ProcessSSAM()
1854 Вызывает TestTrue(TEXT("Registration works after empty Process() calls"), FSimpleStreamableAssetManager::IsAssetRegistered(Asset->GetSSAMAssetHandle()))
1856 Объявляет — TArray<FBox> Boxes;
1857 Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(Asset, Boxes)
1858 Вызывает TestEqual(TEXT("Asset has 1 bound after empty Process() calls"), Boxes.Num(), 1)
1860 Возвращает true
```

<a id="sym-1356932"></a>

## SSAMTests::FSSAMIndexRecyclingNoLeak::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 1870 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMIndexRecyclingNoLeak,SSAM_TEST_NAME".Lifecycle.IndexRecyclingNoLeak",TestFlags)bool SSAMTests::FSSAMIndexRecyclingNoLeak::RunTest(const FString & Parameters)
```

AST · строки 1870–1916

```
1872 Объявляет — FSSAMTestEnvironment Env;
1874 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
1875 Объявляет — constexpr int32 N = 10;
1878 Объявляет — TArray<USSAMTestComponent*> Components;
1879 Цикл — for (int32 i = 0; i < N; ++i)
1881   Вызывает Components.Add(Env.SpawnTestComponent({ { Asset, 512.f } }, FBoxSphereBounds(FVector::ZeroVector, FVector(100.f), 100.f), FVector(i * 500.f, 0.f, 0.f)))
1884 Вызывает Env.ProcessSSAM()
1885 Объявляет — const uint32 SizeAfterFirstBatch = FSimpleStreamableAssetManager::GetAllocatedSize();
1888 Перебор — for (USSAMTestComponent* Comp : Components)
1890   Вызывает Comp->DestroyComponent()
1892 Вызывает Components.Empty()
1893 Вызывает Env.ProcessSSAM()
1896 Цикл — for (int32 i = 0; i < N; ++i)
1898   Вызывает Components.Add(Env.SpawnTestComponent({ { Asset, 512.f } }, FBoxSphereBounds(FVector::ZeroVector, FVector(100.f), 100.f), FVector(i * 500.f, 0.f, 0.f)))
1901 Вызывает Env.ProcessSSAM()
1902 Объявляет — const uint32 SizeAfterSecondBatch = FSimpleStreamableAssetManager::GetAllocatedSize();
1904 Вызывает TestTrue(TEXT("Allocated size did not grow significantly after index recycling"), SizeAfterSecondBatch <= SizeAfterFirstBatch * 2)
1906 Объявляет — TArray<FBox> Boxes;
1907 Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(Asset, Boxes)
1908 Вызывает TestEqual(TEXT("Asset has N bounds after re-registration"), Boxes.Num(), N)
1910 Перебор — for (USSAMTestComponent* Comp : Components)
1912   Вызывает Comp->DestroyComponent()
1914 Вызывает Env.ProcessSSAM()
1915 Возвращает true
```

<a id="sym-1356933"></a>

## SSAMTests::FSSAMRapidCreateDestroy::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 1925 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMRapidCreateDestroy,SSAM_TEST_NAME".Lifecycle.RapidCreateDestroy",TestFlags)bool SSAMTests::FSSAMRapidCreateDestroy::RunTest(const FString & Parameters)
```

AST · строки 1925–1956

```
1927 Объявляет — FSSAMTestEnvironment Env;
1929 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
1934 Объявляет — USSAMTestComponent* Comp = Env.SpawnTestComponent({ { Asset, 512.f } });
1935 Вызывает Env.ProcessSSAM()
1936 Вызывает Comp->DestroyComponent()
1937 Вызывает Env.ProcessSSAM()
1939 Объявляет — const uint32 BaselineSize = FSimpleStreamableAssetManager::GetAllocatedSize();
1941 Цикл — for (int32 i = 0; i < 50; ++i)
1943   Объявляет — USSAMTestComponent* Comp = Env.SpawnTestComponent({ { Asset, 512.f } });
1944   Вызывает Env.ProcessSSAM()
1945   Вызывает Comp->DestroyComponent()
1946   Вызывает Env.ProcessSSAM()
1949 Вызывает TestTrue(TEXT("Allocated size stays bounded after rapid create/destroy"), FSimpleStreamableAssetManager::GetAllocatedSize() <= BaselineSize * 2)
1951 Объявляет — TArray<FBox> Boxes;
1952 Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(Asset, Boxes)
1953 Вызывает TestEqual(TEXT("No lingering bounds"), Boxes.Num(), 0)
1955 Возвращает true
```

<a id="sym-1356934"></a>

## SSAMTests::FSSAMMemoryBloatOnLevelTransition::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 1967 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMMemoryBloatOnLevelTransition,SSAM_TEST_NAME".Lifecycle.MemoryBloatOnLevelTransition",TestFlags)bool SSAMTests::FSSAMMemoryBloatOnLevelTransition::RunTest(const FString & Parameters)
```

AST · строки 1967–2043

```
1969 Объявляет — FSSAMTestEnvironment Env;
1975 Объявляет — constexpr int32 NumLevels = 10;
1976 Объявляет — constexpr int32 AssetsPerLevel = 10;
1977 Объявляет — constexpr int32 ObjectsPerLevel = 50;
1980 Объявляет — TArray<USSAMTestStreamableAsset*> AllAssets;
1981 Цикл — for (int32 i = 0; i < NumLevels * AssetsPerLevel; ++i)
1983   Вызывает AllAssets.Add(Env.CreateTestAsset())
1988 Объявляет — auto SimulateLevel = [&](int32 Level) { TArray<USSAMTestComponent*> LevelComponents; for (int32 i = 0; i < ObjectsPerLevel; ++i) { const int32 AssetBase = Level * AssetsPerLevel; LevelComponents.Add(Env.SpawnTestComponent( { { AllAssets[AssetBase + (i % AssetsPerLevel)], 256.f }, { AllAssets[AssetBase + ((i + 1) % AssetsPerLevel)], 128.f } }, FBoxSphereBounds(FVector(i * 200.f, Level * 1000.f, 0.f), FVector(50.f), 50.f))); } Env.ProcessSSAM(); for (USSAMTestComponent* Comp : LevelComponents) { Comp->DestroyComponent(); } Env.ProcessSSAM(); };
2009 Вызывает SimulateLevel(0)
2010 Объявляет — const uint32 SizeAfterLevel1 = FSimpleStreamableAssetManager::GetAllocatedSize();
2013 Цикл — for (int32 Level = 1; Level < NumLevels; ++Level)
2015   Вызывает SimulateLevel(Level)
2017 Объявляет — const uint32 SizeAfterAllLevels = FSimpleStreamableAssetManager::GetAllocatedSize();
2027 Объявляет — const int64 MemoryGrowth = (int64)SizeAfterAllLevels - (int64)SizeAfterLevel1;
2029 Вызывает UE_LOGF(LogTemp, Display, "UE-363476 test: SizeAfterLevel1=%u, SizeAfterAllLevels=%u, Growth=%lld bytes", SizeAfterLevel1, SizeAfterAllLevels, MemoryGrowth)
2032 Вызывает TestTrue(TEXT("Memory growth across level transitions stays bounded (UE-363476)"), MemoryGrowth < 16384)
2035 Перебор — for (USSAMTestStreamableAsset* Asset : AllAssets)
2037   Объявляет — TArray<FBox> Boxes;
2038   Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(Asset, Boxes)
2039   Вызывает TestEqual(TEXT("Asset has 0 bounds after all objects destroyed"), Boxes.Num(), 0)
2042 Возвращает true
```

<a id="sym-1356935"></a>

## SSAMTests::FSSAMMemoryBloatOnLevelTransition::RunTest::__anoncbb811c30602

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 1989 · function

```
SSAMTests::FSSAMMemoryBloatOnLevelTransition::RunTest::__anoncbb811c30602(int32 Level)
```

Лямбда AST · строки 1989–2005

```
1988 Захват лямбды — [&]
1990 Объявляет — TArray<USSAMTestComponent*> LevelComponents;
1991 Цикл — for (int32 i = 0; i < ObjectsPerLevel; ++i)
1993   Объявляет — const int32 AssetBase = Level * AssetsPerLevel;
1994   Вызывает LevelComponents.Add(Env.SpawnTestComponent( { { AllAssets[AssetBase + (i % AssetsPerLevel)], 256.f }, { AllAssets[AssetBase + ((i + 1) % AssetsPerLevel)], 128.f } }, FBoxSphereBounds(FVector(i * 200.f, Level * 1000.f, 0.f), FVector(50.f), 50.f)))
1998 Вызывает Env.ProcessSSAM()
2000 Перебор — for (USSAMTestComponent* Comp : LevelComponents)
2002   Вызывает Comp->DestroyComponent()
2004 Вызывает Env.ProcessSSAM()
```

<a id="sym-1356936"></a>

## SSAMTests::FSSAMBulkRegisterUnregister::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 2053 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMBulkRegisterUnregister,SSAM_TEST_NAME".Lifecycle.BulkRegisterUnregister",TestFlags)bool SSAMTests::FSSAMBulkRegisterUnregister::RunTest(const FString & Parameters)
```

AST · строки 2053–2107

```
2055 Объявляет — FSSAMTestEnvironment Env;
2057 Объявляет — constexpr int32 NumAssets = 3;
2058 Объявляет — constexpr int32 NumComponents = 100;
2060 Объявляет — TArray<USSAMTestStreamableAsset*> Assets;
2061 Цикл — for (int32 i = 0; i < NumAssets; ++i)
2063   Вызывает Assets.Add(Env.CreateTestAsset())
2067 Объявляет — TArray<USSAMTestComponent*> Components;
2068 Цикл — for (int32 i = 0; i < NumComponents; ++i)
2070   Объявляет — TArray<FSSAMTestAssetEntry> Entries;
2071   Цикл — for (int32 j = 0; j <= (i % NumAssets); ++j)
2073     Вызывает Entries.Add({ Assets[j], 256.f * (j + 1) })
2075   Вызывает Components.Add(Env.SpawnTestComponent(Entries, FBoxSphereBounds(FVector::ZeroVector, FVector(100.f), 100.f), FVector(i * 200.f, 0.f, 0.f)))
2078 Вызывает Env.ProcessSSAM()
2080 Цикл — for (int32 i = 0; i < NumAssets; ++i)
2082   Вызывает TestTrue(FString::Printf(TEXT("Asset[%d] has valid index"), i), FSimpleStreamableAssetManager::IsAssetRegistered(Assets[i]->GetSSAMAssetHandle()))
2087 Объявляет — TArray<FBox> Boxes;
2088 Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(Assets[0], Boxes)
2089 Вызывает TestEqual(TEXT("Asset[0] referenced by all components"), Boxes.Num(), NumComponents)
2093 Перебор — for (USSAMTestComponent* Comp : Components)
2095   Вызывает Comp->DestroyComponent()
2097 Вызывает Env.ProcessSSAM()
2099 Цикл — for (int32 i = 0; i < NumAssets; ++i)
2101   Объявляет — TArray<FBox> Boxes;
2102   Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(Assets[i], Boxes)
2103   Вызывает TestEqual(FString::Printf(TEXT("Asset[%d] has 0 bounds after bulk unregister"), i), Boxes.Num(), 0)
2106 Возвращает true
```

<a id="sym-1356937"></a>

## SSAMTests::FSSAMConcurrentRegistration::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 2127 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMConcurrentRegistration,SSAM_TEST_NAME".Concurrency.ParallelRegistration",TestFlags)bool SSAMTests::FSSAMConcurrentRegistration::RunTest(const FString & Parameters)
```

AST · строки 2127–2210

```
2129 Объявляет — FSSAMTestEnvironment Env;
2131 Объявляет — constexpr int32 NumPrimitives = 50;
2132 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
2134 Объявляет — UWorld* World = Env.GetWorld();
2135 Объявляет — FSceneInterface* Scene = World->Scene;
2136 Вызывает TestNotNull(TEXT("World has a scene"), Scene)
2141 Операция — struct FTestPrimitive { FSSAMTestProxyDesc ProxyDesc; FPrimitiveSceneInfoData SceneData; FPrimitiveSceneDesc SceneDesc; FSSAMTestSceneProxy* Proxy = nullptr; }
2149 Объявляет — TArray<TUniquePtr<FTestPrimitive>> Primitives;
2150 Вызывает Primitives.Reserve(NumPrimitives)
2152 Цикл — for (int32 i = 0; i < NumPrimitives; ++i)
2154   Объявляет — auto P = MakeUnique<FTestPrimitive>();
2155   Объявляет — const FBoxSphereBounds Bounds(FVector(i * 200.f, 0.f, 0.f), FVector(100.f), 100.f);
2157   Объявляет — TArray<FStreamingRenderAssetPrimitiveInfo> AssetInfos;
2158   Вызывает AssetInfos.Emplace(Asset, Bounds, 256.f, PackedRelativeBox_Identity, false, true)
2160   Записывает в P->ProxyDesc.Scene значение Scene
2161   Записывает в P->Proxy значение new FSSAMTestSceneProxy(&P->ProxyDesc, MoveTemp(AssetInfos))
2163   Записывает в P->SceneData.SceneProxy значение P->Proxy
2164   Записывает в P->SceneDesc.SceneProxy значение P->Proxy
2165   Записывает в P->SceneDesc.ProxyDesc значение &P->ProxyDesc
2166   Записывает в P->SceneDesc.PrimitiveSceneData значение &P->SceneData
2167   Записывает в P->SceneDesc.Bounds значение Bounds
2168   Записывает в P->SceneDesc.LocalBounds значение Bounds
2169   Записывает в P->SceneDesc.RenderMatrix значение FMatrix::Identity
2170   Записывает в P->SceneDesc.AttachmentRootPosition значение Bounds.Origin
2171   Записывает в P->SceneDesc.Mobility значение EComponentMobility::Movable
2173   Вызывает Primitives.Add(MoveTemp(P))
2177 Вызывает ParallelFor(NumPrimitives, [&Primitives, Scene](int32 Index) { FTaskTagScope Scope(ETaskTag::EParallelGameThread); Scene->AddPrimitive(&Primitives[Index]->SceneDesc); })
2182 Вызывает FlushRenderingCommands()
2183 Вызывает Env.ProcessSSAM()
2186 Объявляет — TArray<FBox> Boxes;
2187 Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(Asset, Boxes)
2188 Вызывает TestEqual(TEXT("Asset has N bounds from concurrent registration"), Boxes.Num(), NumPrimitives)
2192 Вызывает ParallelFor(NumPrimitives, [&Primitives, Scene](int32 Index) { FTaskTagScope Scope(ETaskTag::EParallelGameThread); Scene->RemovePrimitive(&Primitives[Index]->SceneDesc); })
2197 Вызывает FlushRenderingCommands()
2198 Вызывает Env.ProcessSSAM()
2201 Объявляет — TArray<FBox> Boxes;
2202 Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(Asset, Boxes)
2203 Вызывает TestEqual(TEXT("No bounds after concurrent cleanup"), Boxes.Num(), 0)
2209 Возвращает true
```

<a id="sym-1356938"></a>

## SSAMTests::FSSAMConcurrentRegistration::RunTest::__anoncbb811c30702

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 2178 · function

```
SSAMTests::FSSAMConcurrentRegistration::RunTest::__anoncbb811c30702(int32 Index)
```

Лямбда AST · строки 2178–2181

```
2177 Захват лямбды — [&Primitives, Scene]
2179 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelGameThread);
2180 Вызывает Scene->AddPrimitive(&Primitives[Index]->SceneDesc)
```

<a id="sym-1356939"></a>

## SSAMTests::FSSAMConcurrentRegistration::RunTest::__anoncbb811c30802

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 2193 · function

```
SSAMTests::FSSAMConcurrentRegistration::RunTest::__anoncbb811c30802(int32 Index)
```

Лямбда AST · строки 2193–2196

```
2192 Захват лямбды — [&Primitives, Scene]
2194 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelGameThread);
2195 Вызывает Scene->RemovePrimitive(&Primitives[Index]->SceneDesc)
```

<a id="sym-1356940"></a>

## SSAMTests::FSSAMConcurrentProcessAndRegister::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 2230 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMConcurrentProcessAndRegister,SSAM_TEST_NAME".Concurrency.ConcurrentProcessAndRegister",TestFlags)bool SSAMTests::FSSAMConcurrentProcessAndRegister::RunTest(const FString & Parameters)
```

AST · строки 2230–2276

```
2232 Объявляет — FSSAMTestEnvironment Env;
2234 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
2236 Объявляет — std::atomic<bool> bStopProcessing{ false };
2240 Объявляет — UE::Tasks::FTask ProcessTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [&Env, &bStopProcessing]() { while (!bStopProcessing.load(std::memory_order_relaxed)) { Env.ProcessSSAM(); FPlatformProcess::Yield(); } });
2250 Объявляет — constexpr int32 NumBursts = 10;
2251 Объявляет — constexpr int32 NumPerBurst = 5;
2252 Объявляет — TArray<USSAMTestComponent*> AllComponents;
2253 Цикл — for (int32 Burst = 0; Burst < NumBursts; ++Burst)
2255   Цикл — for (int32 i = 0; i < NumPerBurst; ++i)
2257     Вызывает AllComponents.Add(Env.SpawnTestComponent({ { Asset, 512.f } }, FBoxSphereBounds(FVector::ZeroVector, FVector(100.f), 100.f), FVector(float(Burst * NumPerBurst + i) * 200.f, 0.f, 0.f)))
2261   Вызывает FPlatformProcess::Yield()
2265 Вызывает bStopProcessing.store(true, std::memory_order_relaxed)
2266 Вызывает ProcessTask.Wait()
2269 Вызывает Env.ProcessSSAM()
2271 Объявляет — TArray<FBox> Boxes;
2272 Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(Asset, Boxes)
2273 Вызывает TestEqual(TEXT("All components registered after concurrent process+register"), Boxes.Num(), NumBursts * NumPerBurst)
2275 Возвращает true
```

<a id="sym-1356941"></a>

## SSAMTests::FSSAMConcurrentProcessAndRegister::RunTest::__anoncbb811c30902

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 2241 · function

```
SSAMTests::FSSAMConcurrentProcessAndRegister::RunTest::__anoncbb811c30902()
```

Лямбда AST · строки 2241–2247

```
2240 Захват лямбды — [&Env, &bStopProcessing]
2242 Цикл с условием — while (!bStopProcessing.load(std::memory_order_relaxed))
2244   Вызывает Env.ProcessSSAM()
2245   Вызывает FPlatformProcess::Yield()
```

<a id="sym-1356942"></a>

## SSAMTests::FSSAMConcurrentProcessAndUnregister::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 2287 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMConcurrentProcessAndUnregister,SSAM_TEST_NAME".Concurrency.ConcurrentProcessAndUnregister",TestFlags)bool SSAMTests::FSSAMConcurrentProcessAndUnregister::RunTest(const FString & Parameters)
```

AST · строки 2287–2338

```
2289 Объявляет — FSSAMTestEnvironment Env;
2291 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
2294 Объявляет — constexpr int32 NumComponents = 30;
2295 Объявляет — TArray<USSAMTestComponent*> Components;
2296 Цикл — for (int32 i = 0; i < NumComponents; ++i)
2298   Вызывает Components.Add(Env.SpawnTestComponent({ { Asset, 512.f } }, FBoxSphereBounds(FVector::ZeroVector, FVector(100.f), 100.f), FVector(i * 200.f, 0.f, 0.f)))
2301 Вызывает Env.ProcessSSAM()
2304 Объявляет — TArray<FBox> Boxes;
2305 Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(Asset, Boxes)
2306 Вызывает TestEqual(TEXT("All registered before concurrent unregister"), Boxes.Num(), NumComponents)
2309 Объявляет — std::atomic<bool> bStopProcessing{ false };
2312 Объявляет — UE::Tasks::FTask ProcessTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [&Env, &bStopProcessing]() { while (!bStopProcessing.load(std::memory_order_relaxed)) { Env.ProcessSSAM(); FPlatformProcess::Yield(); } });
2322 Перебор — for (USSAMTestComponent* Comp : Components)
2324   Вызывает Comp->DestroyComponent()
2325   Вызывает FPlatformProcess::Yield()
2328 Вызывает bStopProcessing.store(true, std::memory_order_relaxed)
2329 Вызывает ProcessTask.Wait()
2331 Вызывает Env.ProcessSSAM()
2333 Объявляет — TArray<FBox> Boxes;
2334 Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(Asset, Boxes)
2335 Вызывает TestEqual(TEXT("All unregistered after concurrent process+unregister"), Boxes.Num(), 0)
2337 Возвращает true
```

<a id="sym-1356943"></a>

## SSAMTests::FSSAMConcurrentProcessAndUnregister::RunTest::__anoncbb811c30a02

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 2313 · function

```
SSAMTests::FSSAMConcurrentProcessAndUnregister::RunTest::__anoncbb811c30a02()
```

Лямбда AST · строки 2313–2319

```
2312 Захват лямбды — [&Env, &bStopProcessing]
2314 Цикл с условием — while (!bStopProcessing.load(std::memory_order_relaxed))
2316   Вызывает Env.ProcessSSAM()
2317   Вызывает FPlatformProcess::Yield()
```

<a id="sym-1356944"></a>

## SSAMTests::FSSAMConcurrentProcessAndUpdate::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 2347 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMConcurrentProcessAndUpdate,SSAM_TEST_NAME".Concurrency.ConcurrentProcessAndUpdate",TestFlags)bool SSAMTests::FSSAMConcurrentProcessAndUpdate::RunTest(const FString & Parameters)
```

AST · строки 2347–2404

```
2349 Объявляет — FSSAMTestEnvironment Env;
2351 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
2353 Объявляет — constexpr int32 NumComponents = 10;
2354 Объявляет — TArray<USSAMTestComponent*> Components;
2355 Цикл — for (int32 i = 0; i < NumComponents; ++i)
2357   Вызывает Components.Add(Env.SpawnTestComponent({ { Asset, 512.f } }, FBoxSphereBounds(FVector::ZeroVector, FVector(100.f), 100.f), FVector(i * 200.f, 0.f, 0.f)))
2360 Вызывает Env.ProcessSSAM()
2362 Объявляет — std::atomic<bool> bStopProcessing{ false };
2365 Объявляет — UE::Tasks::FTask ProcessTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [&Env, &bStopProcessing]() { while (!bStopProcessing.load(std::memory_order_relaxed)) { Env.ProcessSSAM(); FPlatformProcess::Yield(); } });
2380 Объявляет — constexpr int32 NumMoveIterations = 20;
2381 Цикл — for (int32 Iter = 0; Iter < NumMoveIterations; ++Iter)
2383   Цикл — for (int32 i = 0; i < NumComponents; ++i)
2385     Вызывает Components[i]->SetWorldLocation(FVector(i * 200.f + Iter * 10.f, 0.f, 0.f))
2386     Вызывает Components[i]->SendRenderTransform_Concurrent()
2390   Вызывает FlushRenderingCommands()
2393 Вызывает bStopProcessing.store(true, std::memory_order_relaxed)
2394 Вызывает ProcessTask.Wait()
2395 Вызывает FlushRenderingCommands()
2396 Вызывает Env.ProcessSSAM()
2399 Объявляет — TArray<FBox> Boxes;
2400 Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(Asset, Boxes)
2401 Вызывает TestEqual(TEXT("All components still registered after concurrent moves"), Boxes.Num(), NumComponents)
2403 Возвращает true
```

<a id="sym-1356945"></a>

## SSAMTests::FSSAMConcurrentProcessAndUpdate::RunTest::__anoncbb811c30b02

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 2366 · function

```
SSAMTests::FSSAMConcurrentProcessAndUpdate::RunTest::__anoncbb811c30b02()
```

Лямбда AST · строки 2366–2372

```
2365 Захват лямбды — [&Env, &bStopProcessing]
2367 Цикл с условием — while (!bStopProcessing.load(std::memory_order_relaxed))
2369   Вызывает Env.ProcessSSAM()
2370   Вызывает FPlatformProcess::Yield()
```

<a id="sym-1356946"></a>

## SSAMTests::FSSAMTripleProducerConcurrency::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 2416 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMTripleProducerConcurrency,SSAM_TEST_NAME".Concurrency.TripleProducerConcurrency",TestFlags)bool SSAMTests::FSSAMTripleProducerConcurrency::RunTest(const FString & Parameters)
```

AST · строки 2416–2532

```
2418 Объявляет — FSSAMTestEnvironment Env;
2420 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
2422 Объявляет — UWorld* World = Env.GetWorld();
2423 Объявляет — FSceneInterface* Scene = World->Scene;
2424 Вызывает TestNotNull(TEXT("World has a scene"), Scene)
2427 Объявляет — constexpr int32 NumToUnregister = 15;
2428 Объявляет — TArray<USSAMTestComponent*> ComponentsToUnregister;
2429 Цикл — for (int32 i = 0; i < NumToUnregister; ++i)
2431   Вызывает ComponentsToUnregister.Add(Env.SpawnTestComponent({ { Asset, 512.f } }, FBoxSphereBounds(FVector::ZeroVector, FVector(100.f), 100.f), FVector(i * 200.f, 0.f, 0.f)))
2434 Вызывает Env.ProcessSSAM()
2437 Объявляет — constexpr int32 NumDescPrimitives = 15;
2438 Операция — struct FTestPrimitive { FSSAMTestProxyDesc ProxyDesc; FPrimitiveSceneInfoData SceneData; FPrimitiveSceneDesc SceneDesc; }
2445 Объявляет — TArray<TUniquePtr<FTestPrimitive>> Primitives;
2446 Вызывает Primitives.Reserve(NumDescPrimitives)
2447 Цикл — for (int32 i = 0; i < NumDescPrimitives; ++i)
2449   Объявляет — auto P = MakeUnique<FTestPrimitive>();
2450   Объявляет — const FBoxSphereBounds Bounds(FVector((NumToUnregister + i) * 200.f, 0.f, 0.f), FVector(100.f), 100.f);
2452   Объявляет — TArray<FStreamingRenderAssetPrimitiveInfo> AssetInfos;
2453   Вызывает AssetInfos.Emplace(Asset, Bounds, 256.f, PackedRelativeBox_Identity, false, true)
2455   Записывает в P->ProxyDesc.Scene значение Scene
2456   Объявляет — FSSAMTestSceneProxy* Proxy = new FSSAMTestSceneProxy(&P->ProxyDesc, MoveTemp(AssetInfos));
2458   Записывает в P->SceneData.SceneProxy значение Proxy
2459   Записывает в P->SceneDesc.SceneProxy значение Proxy
2460   Записывает в P->SceneDesc.ProxyDesc значение &P->ProxyDesc
2461   Записывает в P->SceneDesc.PrimitiveSceneData значение &P->SceneData
2462   Записывает в P->SceneDesc.Bounds значение Bounds
2463   Записывает в P->SceneDesc.LocalBounds значение Bounds
2464   Записывает в P->SceneDesc.RenderMatrix значение FMatrix::Identity
2465   Записывает в P->SceneDesc.AttachmentRootPosition значение Bounds.Origin
2466   Записывает в P->SceneDesc.Mobility значение EComponentMobility::Movable
2468   Вызывает Primitives.Add(MoveTemp(P))
2471 Объявляет — std::atomic<bool> bStopProcessing{ false };
2474 Объявляет — UE::Tasks::FTask ProcessTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [&Env, &bStopProcessing]() { while (!bStopProcessing.load(std::memory_order_relaxed)) { Env.ProcessSSAM(); FPlatformProcess::Yield(); } });
2484 Объявляет — UE::Tasks::FTask RegisterTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [&Primitives, Scene, NumDescPrimitives]() { ParallelFor(NumDescPrimitives, [&Primitives, Scene](int32 Index) { FTaskTagScope Scope(ETaskTag::EParallelGameThread); Scene->AddPrimitive(&Primitives[Index]->SceneDesc); }); });
2494 Перебор — for (USSAMTestComponent* Comp : ComponentsToUnregister)
2496   Вызывает Comp->DestroyComponent()
2497   Вызывает FPlatformProcess::Yield()
2501 Вызывает RegisterTask.Wait()
2504 Вызывает bStopProcessing.store(true, std::memory_order_relaxed)
2505 Вызывает ProcessTask.Wait()
2506 Вызывает FlushRenderingCommands()
2507 Вызывает Env.ProcessSSAM()
2511 Объявляет — TArray<FBox> Boxes;
2512 Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(Asset, Boxes)
2513 Вызывает TestEqual(TEXT("Only desc-based primitives remain after triple-producer"), Boxes.Num(), NumDescPrimitives)
2517 Вызывает ParallelFor(NumDescPrimitives, [&Primitives, Scene](int32 Index) { FTaskTagScope Scope(ETaskTag::EParallelGameThread); Scene->RemovePrimitive(&Primitives[Index]->SceneDesc); })
2522 Вызывает FlushRenderingCommands()
2523 Вызывает Env.ProcessSSAM()
2526 Объявляет — TArray<FBox> Boxes;
2527 Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(Asset, Boxes)
2528 Вызывает TestEqual(TEXT("Clean state after triple-producer cleanup"), Boxes.Num(), 0)
2531 Возвращает true
```

<a id="sym-1356947"></a>

## SSAMTests::FSSAMTripleProducerConcurrency::RunTest::__anoncbb811c30c02

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 2475 · function

```
SSAMTests::FSSAMTripleProducerConcurrency::RunTest::__anoncbb811c30c02()
```

Лямбда AST · строки 2475–2481

```
2474 Захват лямбды — [&Env, &bStopProcessing]
2476 Цикл с условием — while (!bStopProcessing.load(std::memory_order_relaxed))
2478   Вызывает Env.ProcessSSAM()
2479   Вызывает FPlatformProcess::Yield()
```

<a id="sym-1356948"></a>

## SSAMTests::FSSAMTripleProducerConcurrency::RunTest::__anoncbb811c30d02

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 2485 · function

```
SSAMTests::FSSAMTripleProducerConcurrency::RunTest::__anoncbb811c30d02()
```

Лямбда AST · строки 2485–2491

```
2484 Захват лямбды — [&Primitives, Scene, NumDescPrimitives]
2486 Вызывает ParallelFor(NumDescPrimitives, [&Primitives, Scene](int32 Index) { FTaskTagScope Scope(ETaskTag::EParallelGameThread); Scene->AddPrimitive(&Primitives[Index]->SceneDesc); })
```

<a id="sym-1356949"></a>

## SSAMTests::FSSAMTripleProducerConcurrency::RunTest::__anoncbb811c30d02::__anoncbb811c30e02

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 2487 · function

```
SSAMTests::FSSAMTripleProducerConcurrency::RunTest::__anoncbb811c30d02::__anoncbb811c30e02(int32 Index)
```

Лямбда AST · строки 2487–2490

```
2486 Захват лямбды — [&Primitives, Scene]
2488 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelGameThread);
2489 Вызывает Scene->AddPrimitive(&Primitives[Index]->SceneDesc)
```

<a id="sym-1356950"></a>

## SSAMTests::FSSAMTripleProducerConcurrency::RunTest::__anoncbb811c30f02

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 2518 · function

```
SSAMTests::FSSAMTripleProducerConcurrency::RunTest::__anoncbb811c30f02(int32 Index)
```

Лямбда AST · строки 2518–2521

```
2517 Захват лямбды — [&Primitives, Scene]
2519 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelGameThread);
2520 Вызывает Scene->RemovePrimitive(&Primitives[Index]->SceneDesc)
```

<a id="sym-1356951"></a>

## SSAMTests::FSSAMGarbageCollectionDuringProcess::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 2543 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMGarbageCollectionDuringProcess,SSAM_TEST_NAME".Concurrency.GarbageCollectionDuringProcess",TestFlags)bool SSAMTests::FSSAMGarbageCollectionDuringProcess::RunTest(const FString & Parameters)
```

AST · строки 2543–2618

```
2545 Объявляет — FSSAMTestEnvironment Env;
2547 Объявляет — constexpr int32 NumAssets = 10;
2548 Объявляет — constexpr int32 NumComponentsPerAsset = 5;
2550 Объявляет — TArray<USSAMTestStreamableAsset*> Assets;
2551 Цикл — for (int32 i = 0; i < NumAssets; ++i)
2553   Вызывает Assets.Add(Env.CreateTestAsset())
2557 Объявляет — TArray<USSAMTestComponent*> Components;
2558 Цикл — for (int32 i = 0; i < NumAssets; ++i)
2560   Цикл — for (int32 j = 0; j < NumComponentsPerAsset; ++j)
2562     Вызывает Components.Add(Env.SpawnTestComponent({ { Assets[i], 256.f } }, FBoxSphereBounds(FVector(i * 1000.f + j * 200.f, 0.f, 0.f), FVector(100.f), 100.f)))
2565 Вызывает Env.ProcessSSAM()
2571 Объявляет — TArray<FSSAMAssetHandle> SavedHandles;
2572 Перебор — for (USSAMTestStreamableAsset* Asset : Assets)
2574   Вызывает SavedHandles.Add(Asset->GetSSAMAssetHandle())
2575   Вызывает TestTrue(TEXT("Asset has valid SSAM index before GC"), FSimpleStreamableAssetManager::IsAssetRegistered(SavedHandles.Last()))
2579 Перебор — for (USSAMTestComponent* Comp : Components)
2581   Вызывает Comp->DestroyComponent()
2583 Вызывает Env.ProcessSSAM()
2586 Объявляет — std::atomic<bool> bStopProcessing{ false };
2587 Объявляет — UE::Tasks::FTask ProcessTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [&Env, &bStopProcessing]() { while (!bStopProcessing.load(std::memory_order_relaxed)) { Env.ProcessSSAM(); FPlatformProcess::Yield(); } });
2598 Вызывает Env.ReleaseAssetsForGC(Assets)
2603 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS, true)
2606 Вызывает bStopProcessing.store(true, std::memory_order_relaxed)
2607 Вызывает ProcessTask.Wait()
2608 Вызывает Env.ProcessSSAM()
2612 Цикл — for (int32 i = 0; i < NumAssets; ++i)
2614   Вызывает TestFalse(FString::Printf(TEXT("Asset[%d] SSAM handle is stale after GC"), i), FSimpleStreamableAssetManager::IsAssetRegistered(SavedHandles[i]))
2617 Возвращает true
```

<a id="sym-1356952"></a>

## SSAMTests::FSSAMGarbageCollectionDuringProcess::RunTest::__anoncbb811c31002

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 2588 · function

```
SSAMTests::FSSAMGarbageCollectionDuringProcess::RunTest::__anoncbb811c31002()
```

Лямбда AST · строки 2588–2594

```
2587 Захват лямбды — [&Env, &bStopProcessing]
2589 Цикл с условием — while (!bStopProcessing.load(std::memory_order_relaxed))
2591   Вызывает Env.ProcessSSAM()
2592   Вызывает FPlatformProcess::Yield()
```

<a id="sym-1356953"></a>

## SSAMTests::FSSAMRaceDetectorCanary::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 2628 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMRaceDetectorCanary,SSAM_TEST_NAME".Concurrency.RaceDetectorCanary",TestFlags)bool SSAMTests::FSSAMRaceDetectorCanary::RunTest(const FString & Parameters)
```

AST · строки 2628–2654

```
2630 Объявляет — FSSAMTestEnvironment Env;
2632 Объявляет — volatile int32 SharedCounter = 0;
2634 Объявляет — UE::Tasks::FTask WriterTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [&SharedCounter]() { for (int32 i = 0; i < 1000; ++i) { ++SharedCounter; } });
2643 Цикл — for (int32 i = 0; i < 1000; ++i)
2645   Если (SharedCounter > 500)
2647     Выходит из ближайшего цикла или switch — break;
2651 Вызывает WriterTask.Wait()
2652 Вызывает TestTrue(TEXT("Counter was incremented"), SharedCounter > 0)
2653 Возвращает true
```

<a id="sym-1356954"></a>

## SSAMTests::FSSAMRaceDetectorCanary::RunTest::__anoncbb811c31102

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 2635 · function

```
SSAMTests::FSSAMRaceDetectorCanary::RunTest::__anoncbb811c31102()
```

Лямбда AST · строки 2635–2640

```
2634 Захват лямбды — [&SharedCounter]
2636 Цикл — for (int32 i = 0; i < 1000; ++i)
2638   Операция — ++SharedCounter
```

<a id="sym-1356955"></a>

## SSAMTests::FSSAMConcurrentOperationsStress::RunTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 2663 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSSAMConcurrentOperationsStress,SSAM_TEST_NAME".Concurrency.ConcurrentOperationsStress",TestFlags)bool SSAMTests::FSSAMConcurrentOperationsStress::RunTest(const FString & Parameters)
```

AST · строки 2663–2764

```
2665 Объявляет — FSSAMTestEnvironment Env;
2667 Объявляет — constexpr int32 NumPrimitives = 30;
2668 Объявляет — USSAMTestStreamableAsset* Asset = Env.CreateTestAsset();
2670 Объявляет — UWorld* World = Env.GetWorld();
2671 Объявляет — FSceneInterface* Scene = World->Scene;
2672 Вызывает TestNotNull(TEXT("World has a scene"), Scene)
2674 Операция — struct FTestPrimitive { FSSAMTestProxyDesc ProxyDesc; FPrimitiveSceneInfoData SceneData; FPrimitiveSceneDesc SceneDesc; FSSAMTestSceneProxy* Proxy = nullptr; }
2682 Объявляет — TArray<TUniquePtr<FTestPrimitive>> Primitives;
2683 Вызывает Primitives.Reserve(NumPrimitives)
2685 Цикл — for (int32 i = 0; i < NumPrimitives; ++i)
2687   Объявляет — auto P = MakeUnique<FTestPrimitive>();
2688   Объявляет — const FBoxSphereBounds Bounds(FVector(i * 200.f, 0.f, 0.f), FVector(100.f), 100.f);
2690   Объявляет — TArray<FStreamingRenderAssetPrimitiveInfo> AssetInfos;
2691   Вызывает AssetInfos.Emplace(Asset, Bounds, 256.f, PackedRelativeBox_Identity, false, true)
2693   Записывает в P->ProxyDesc.Scene значение Scene
2694   Записывает в P->Proxy значение new FSSAMTestSceneProxy(&P->ProxyDesc, MoveTemp(AssetInfos))
2696   Записывает в P->SceneData.SceneProxy значение P->Proxy
2697   Записывает в P->SceneDesc.SceneProxy значение P->Proxy
2698   Записывает в P->SceneDesc.ProxyDesc значение &P->ProxyDesc
2699   Записывает в P->SceneDesc.PrimitiveSceneData значение &P->SceneData
2700   Записывает в P->SceneDesc.Bounds значение Bounds
2701   Записывает в P->SceneDesc.LocalBounds значение Bounds
2702   Записывает в P->SceneDesc.RenderMatrix значение FMatrix::Identity
2703   Записывает в P->SceneDesc.AttachmentRootPosition значение Bounds.Origin
2704   Записывает в P->SceneDesc.Mobility значение EComponentMobility::Movable
2706   Вызывает Primitives.Add(MoveTemp(P))
2710 Объявляет — constexpr int32 NumIterations = 5;
2711 Цикл — for (int32 Iter = 0; Iter < NumIterations; ++Iter)
2714   Вызывает ParallelFor(NumPrimitives, [&Primitives, Scene](int32 Index) { FTaskTagScope Scope(ETaskTag::EParallelGameThread); Scene->AddPrimitive(&Primitives[Index]->SceneDesc); })
2719   Вызывает FlushRenderingCommands()
2720   Вызывает Env.ProcessSSAM()
2724   Объявляет — TArray<FBox> Boxes;
2725   Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(Asset, Boxes)
2726   Вызывает TestEqual(FString::Printf(TEXT("Iter %d: Asset has N bounds after registration"), Iter), Boxes.Num(), NumPrimitives)
2730   Вызывает ParallelFor(NumPrimitives, [&Primitives, Scene](int32 Index) { FTaskTagScope Scope(ETaskTag::EParallelGameThread); Scene->RemovePrimitive(&Primitives[Index]->SceneDesc); })
2735   Вызывает FlushRenderingCommands()
2736   Вызывает Env.ProcessSSAM()
2740   Объявляет — TArray<FBox> Boxes;
2741   Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(Asset, Boxes)
2742   Вызывает TestEqual(FString::Printf(TEXT("Iter %d: No bounds after unregistration"), Iter), Boxes.Num(), 0)
2746   Если (Iter < NumIterations - 1)
2748     Цикл — for (int32 i = 0; i < NumPrimitives; ++i)
2750       Объявляет — FTestPrimitive& P = *Primitives[i];
2751       Объявляет — const FBoxSphereBounds Bounds(FVector(i * 200.f, 0.f, 0.f), FVector(100.f), 100.f);
2753       Объявляет — TArray<FStreamingRenderAssetPrimitiveInfo> AssetInfos;
2754       Вызывает AssetInfos.Emplace(Asset, Bounds, 256.f, PackedRelativeBox_Identity, false, true)
2756       Записывает в P.Proxy значение new FSSAMTestSceneProxy(&P.ProxyDesc, MoveTemp(AssetInfos))
2757       Записывает в P.SceneData.SceneProxy значение P.Proxy
2758       Записывает в P.SceneDesc.SceneProxy значение P.Proxy
2763 Возвращает true
```

<a id="sym-1356956"></a>

## SSAMTests::FSSAMConcurrentOperationsStress::RunTest::__anoncbb811c31202

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 2715 · function

```
SSAMTests::FSSAMConcurrentOperationsStress::RunTest::__anoncbb811c31202(int32 Index)
```

Лямбда AST · строки 2715–2718

```
2714 Захват лямбды — [&Primitives, Scene]
2716 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelGameThread);
2717 Вызывает Scene->AddPrimitive(&Primitives[Index]->SceneDesc)
```

<a id="sym-1356957"></a>

## SSAMTests::FSSAMConcurrentOperationsStress::RunTest::__anoncbb811c31302

Source/Runtime/Engine/Private/Tests/Streaming/SSAMCoreTests.cpp, строка 2731 · function

```
SSAMTests::FSSAMConcurrentOperationsStress::RunTest::__anoncbb811c31302(int32 Index)
```

Лямбда AST · строки 2731–2734

```
2730 Захват лямбды — [&Primitives, Scene]
2732 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelGameThread);
2733 Вызывает Scene->RemovePrimitive(&Primitives[Index]->SceneDesc)
```

<a id="sym-1356958"></a>

## USSAMTestStreamableAsset::BeginDestroy

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.cpp, строка 17 · function

```
void USSAMTestStreamableAsset::BeginDestroy()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_DEV_AUTOMATION_TESTS
```

AST · строки 17–27

```
19 Если (FSimpleStreamableAssetManager::IsAssetRegistered(GetSSAMAssetHandle()))
21   Вызывает FSimpleStreamableAssetManager::UnregisterAsset(this)
25 Записывает в StreamingIndex значение INDEX_NONE
26 Вызывает Super::BeginDestroy()
```

<a id="sym-1356959"></a>

## USSAMTestComponent::CreateSceneProxy

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.cpp, строка 33 · function

```
FPrimitiveSceneProxy * USSAMTestComponent::CreateSceneProxy()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_DEV_AUTOMATION_TESTS
```

AST · строки 33–60

```
35 Если (bUseFallbackProxy)
37   Возвращает new FSSAMTestFallbackSceneProxy(this)
40 Объявляет — TArray<FStreamingRenderAssetPrimitiveInfo> AssetInfos;
41 Вызывает AssetInfos.Reserve(TestAssets.Num())
43 Перебор — for (const FAssetEntry& Entry : TestAssets)
45   Если (Entry.Asset)
47     Объявляет — FStreamingRenderAssetPrimitiveInfo Info( Entry.Asset, TestBounds, Entry.TexelFactor, PackedRelativeBox_Identity, false, // bAllowInvalidTexelFactorWhenUnregistered Entry.bAffectedByComponentScale );
55     Вызывает AssetInfos.Add(MoveTemp(Info))
59 Возвращает new FSSAMTestSceneProxy(this, MoveTemp(AssetInfos), bSupportScaleFactor)
```

<a id="sym-1356960"></a>

## USSAMTestComponent::GetStreamingRenderAssetInfo

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.cpp, строка 62 · function

```
void USSAMTestComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_DEV_AUTOMATION_TESTS
```

AST · строки 62–84

```
64 Если (bUseFallbackProxy)
66   Перебор — for (const FAssetEntry& Entry : TestAssets)
68     Если (Entry.Asset)
70       Вызывает OutStreamingRenderAssets.Emplace( Entry.Asset, GetBounds(), Entry.TexelFactor, PackedRelativeBox_Identity, false, // bAllowInvalidTexelFactorWhenUnregistered Entry.bAffectedByComponentScale )
80   Завершает вызов без значения
83 Вызывает Super::GetStreamingRenderAssetInfo(LevelContext, OutStreamingRenderAssets)
```

<a id="sym-1356961"></a>

## FSSAMTestProxyDesc::FSSAMTestProxyDesc

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.cpp, строка 90 · function

```
FSSAMTestProxyDesc::FSSAMTestProxyDesc()
```

AST · строки 90–95

```
92 Записывает в CustomPrimitiveData значение &TestCustomPrimitiveData
93 Записывает в Mobility значение EComponentMobility::Movable
94 Записывает в bIsVisible значение true
```

<a id="sym-1356962"></a>

## FSSAMTestSceneProxy::GetTypeHash

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.cpp, строка 101 · function

```
SIZE_T FSSAMTestSceneProxy::GetTypeHash() const
```

AST · строки 101–105

```
103 Объявляет — static size_t UniquePointer;
104 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1356963"></a>

## FSSAMTestSceneProxy::FSSAMTestSceneProxy

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.cpp, строка 107 · function

```
FSSAMTestSceneProxy::FSSAMTestSceneProxy(const UPrimitiveComponent * InComponent,TArray<FStreamingRenderAssetPrimitiveInfo> && InAssets,bool bInSupportScaleFactor)
```

AST · строки 107–113

```
108 Инициализирует — : FPrimitiveSceneProxy(InComponent) , CapturedAssets(MoveTemp(InAssets)) , bSupportScaleFactor(bInSupportScaleFactor)
112 Записывает в bImplementsStreamableAssetGathering значение true
```

<a id="sym-1356964"></a>

## FSSAMTestSceneProxy::FSSAMTestSceneProxy

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.cpp, строка 115 · function

```
FSSAMTestSceneProxy::FSSAMTestSceneProxy(const FPrimitiveSceneProxyDesc * InDesc,TArray<FStreamingRenderAssetPrimitiveInfo> && InAssets,bool bInSupportScaleFactor)
```

AST · строки 115–121

```
116 Инициализирует — : FPrimitiveSceneProxy(*InDesc) , CapturedAssets(MoveTemp(InAssets)) , bSupportScaleFactor(bInSupportScaleFactor)
120 Записывает в bImplementsStreamableAssetGathering значение true
```

<a id="sym-1356965"></a>

## FSSAMTestSceneProxy::CanApplyStreamableRenderAssetScaleFactor

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.cpp, строка 123 · function

```
bool FSSAMTestSceneProxy::CanApplyStreamableRenderAssetScaleFactor() const
```

AST · строки 123–126

```
125 Возвращает bSupportScaleFactor
```

<a id="sym-1356966"></a>

## FSSAMTestSceneProxy::GetStreamableRenderAssetInfo

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.cpp, строка 128 · function

```
void FSSAMTestSceneProxy::GetStreamableRenderAssetInfo(const FBoxSphereBounds & PrimitiveBounds,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamableRenderAssets) const
```

Выполняет присваивание OutStreamableRenderAssets из CapturedAssets. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–131

```
130 Записывает в OutStreamableRenderAssets значение CapturedAssets
```

<a id="sym-1356967"></a>

## FSSAMTestSceneProxy::GetViewRelevance

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.cpp, строка 133 · function

```
FPrimitiveViewRelevance FSSAMTestSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 133–138

```
135 Объявляет — FPrimitiveViewRelevance Relevance;
136 Записывает в Relevance.bDrawRelevance значение false
137 Возвращает Relevance
```

<a id="sym-1356968"></a>

## FSSAMTestFallbackSceneProxy::GetTypeHash

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.cpp, строка 144 · function

```
SIZE_T FSSAMTestFallbackSceneProxy::GetTypeHash() const
```

AST · строки 144–148

```
146 Объявляет — static size_t UniquePointer;
147 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1356969"></a>

## FSSAMTestFallbackSceneProxy::FSSAMTestFallbackSceneProxy

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.cpp, строка 150 · function

```
FSSAMTestFallbackSceneProxy::FSSAMTestFallbackSceneProxy(const UPrimitiveComponent * InComponent)
```

AST · строки 150–153

```
151 Инициализирует — : FPrimitiveSceneProxy(InComponent)
152 Пустое тело функции.
```

<a id="sym-1356970"></a>

## FSSAMTestFallbackSceneProxy::GetViewRelevance

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.cpp, строка 155 · function

```
FPrimitiveViewRelevance FSSAMTestFallbackSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 155–160

```
157 Объявляет — FPrimitiveViewRelevance Relevance;
158 Записывает в Relevance.bDrawRelevance значение false
159 Возвращает Relevance
```

<a id="sym-1356971"></a>

## FSSAMTestEnvironment::FSSAMTestEnvironment

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.cpp, строка 166 · function

```
FSSAMTestEnvironment::FSSAMTestEnvironment()
```

AST · строки 166–187

```
167 Инициализирует — : bDidInit(false) , bWasEnabled(FSimpleStreamableAssetManager::IsEnabled())
170 Если (!bWasEnabled)
172   Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("s.StreamableAssets.UseSimpleStreamableAssetManager"));
173   Если (CVar)
175     Вызывает CVar->Set(1, ECVF_SetByCode)
179 Если (!FSimpleStreamableAssetManager::GetCriticalSection())
181   Вызывает FSimpleStreamableAssetManager::Init()
182   Записывает в bDidInit значение true
185 Вызывает WorldWrapper.CreateTestWorld(EWorldType::Game)
186 Вызывает WorldWrapper.BeginPlayInTestWorld()
```

<a id="sym-1356972"></a>

## FSSAMTestEnvironment::~FSSAMTestEnvironment

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.cpp, строка 189 · function

```
FSSAMTestEnvironment::~FSSAMTestEnvironment()
```

AST · строки 189–207

```
191 Вызывает CleanupAssets()
192 Вызывает WorldWrapper.DestroyTestWorld(true)
194 Если (bDidInit)
196   Вызывает FSimpleStreamableAssetManager::Shutdown()
199 Если (!bWasEnabled)
201   Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("s.StreamableAssets.UseSimpleStreamableAssetManager"));
202   Если (CVar)
204     Вызывает CVar->Set(0, ECVF_SetByCode)
```

<a id="sym-1356973"></a>

## FSSAMTestEnvironment::CreateTestAsset

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.cpp, строка 209 · function

```
USSAMTestStreamableAsset * FSSAMTestEnvironment::CreateTestAsset()
```

AST · строки 209–216

```
211 Объявляет — USSAMTestStreamableAsset* Asset = NewObject<USSAMTestStreamableAsset>();
212 Вызывает Asset->SetStreamingIndexForTest(0)
213 Вызывает Asset->AddToRoot()
214 Вызывает CreatedAssets.Add(Asset)
215 Возвращает Asset
```

<a id="sym-1356974"></a>

## FSSAMTestEnvironment::SpawnTestComponent

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.cpp, строка 218 · function

```
USSAMTestComponent * FSSAMTestEnvironment::SpawnTestComponent(const TArray<FSSAMTestAssetEntry> & Assets,const FBoxSphereBounds & Bounds,const FVector & Location)
```

AST · строки 218–239

```
220 Объявляет — UWorld* World = GetWorld();
221 Вызывает check(World)
223 Объявляет — FActorSpawnParameters SpawnParams;
224 Записывает в SpawnParams.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
225 Объявляет — AActor* Actor = World->SpawnActor<AActor>(SpawnParams);
226 Вызывает check(Actor)
228 Объявляет — USSAMTestComponent* Comp = NewObject<USSAMTestComponent>(Actor);
229 Записывает в Comp->TestAssets значение Assets
230 Записывает в Comp->TestBounds значение Bounds
231 Если (Actor->GetRootComponent())
233   Вызывает Comp->AttachToComponent(Actor->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
235 Вызывает Actor->SetActorLocation(Location)
236 Вызывает Comp->RegisterComponent()
238 Возвращает Comp
```

<a id="sym-1356975"></a>

## FSSAMTestEnvironment::SpawnTestFallbackComponent

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.cpp, строка 241 · function

```
USSAMTestComponent * FSSAMTestEnvironment::SpawnTestFallbackComponent(const TArray<FSSAMTestAssetEntry> & Assets,const FBoxSphereBounds & Bounds,const FVector & Location)
```

AST · строки 241–263

```
243 Объявляет — UWorld* World = GetWorld();
244 Вызывает check(World)
246 Объявляет — FActorSpawnParameters SpawnParams;
247 Записывает в SpawnParams.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
248 Объявляет — AActor* Actor = World->SpawnActor<AActor>(SpawnParams);
249 Вызывает check(Actor)
251 Объявляет — USSAMTestComponent* Comp = NewObject<USSAMTestComponent>(Actor);
252 Записывает в Comp->TestAssets значение Assets
253 Записывает в Comp->TestBounds значение Bounds
254 Записывает в Comp->bUseFallbackProxy значение true
255 Если (Actor->GetRootComponent())
257   Вызывает Comp->AttachToComponent(Actor->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
259 Вызывает Actor->SetActorLocation(Location)
260 Вызывает Comp->RegisterComponent()
262 Возвращает Comp
```

<a id="sym-1356976"></a>

## FSSAMTestEnvironment::CleanupAssets

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.cpp, строка 265 · function

```
void FSSAMTestEnvironment::CleanupAssets()
```

AST · строки 265–276

```
267 Перебор — for (USSAMTestStreamableAsset* Asset : CreatedAssets)
269   Если (Asset)
271     Вызывает Asset->SetStreamingIndexForTest(INDEX_NONE)
272     Вызывает Asset->RemoveFromRoot()
275 Вызывает CreatedAssets.Empty()
```

<a id="sym-1356977"></a>

## FSSAMTestEnvironment::ReleaseAssetsForGC

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.cpp, строка 278 · function

```
void FSSAMTestEnvironment::ReleaseAssetsForGC(TArrayView<USSAMTestStreamableAsset * > Assets)
```

AST · строки 278–285

```
280 Перебор — for (USSAMTestStreamableAsset* Asset : Assets)
282   Вызывает CreatedAssets.Remove(Asset)
283   Вызывает Asset->RemoveFromRoot()
```

<a id="sym-1356978"></a>

## FSSAMTestEnvironment::UpdateBoundSizes

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.cpp, строка 287 · function

```
void FSSAMTestEnvironment::UpdateBoundSizes(const FVector & ViewOrigin,float ScreenSize,float BoostFactor,float LastUpdateTime)
```

AST · строки 287–290

```
289 Вызывает UpdateBoundSizes(MakeArrayView(&ViewOrigin, 1), ScreenSize, BoostFactor, LastUpdateTime)
```

<a id="sym-1356979"></a>

## FSSAMTestEnvironment::UpdateBoundSizes

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.cpp, строка 292 · function

```
void FSSAMTestEnvironment::UpdateBoundSizes(TArrayView<const FVector> ViewOrigins,float ScreenSize,float BoostFactor,float LastUpdateTime)
```

AST · строки 292–310

```
294 Объявляет — TArray<FStreamingViewInfo> ViewInfos;
295 Объявляет — FStreamingViewInfoExtraArray ViewInfoExtras;
296 Вызывает ViewInfos.Reserve(ViewOrigins.Num())
297 Вызывает ViewInfoExtras.Reserve(ViewOrigins.Num())
299 Перебор — for (const FVector& Origin : ViewOrigins)
301   Вызывает ViewInfos.Emplace(Origin, ScreenSize, ScreenSize, BoostFactor, false, 0.f, TWeakObjectPtr<AActor>(), TWeakObjectPtr<UWorld>())
302   Объявляет — FStreamingViewInfoExtra Extra;
303   Записывает в Extra.ScreenSizeFloat значение ScreenSize
304   Записывает в Extra.ExtraBoostForVisiblePrimitiveFloat значение BoostFactor
305   Вызывает ViewInfoExtras.Add(Extra)
308 Объявляет — FRenderAssetStreamingSettings Settings;
309 Вызывает FSimpleStreamableAssetManager::UpdateBoundSizes(ViewInfos, ViewInfoExtras, LastUpdateTime, Settings)
```

<a id="sym-1356980"></a>

## FSSAMTestEnvironment::QueryScreenSize

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.cpp, строка 312 · function

```
FSSAMTestEnvironment::FScreenSizeResult FSSAMTestEnvironment::QueryScreenSize(FSSAMAssetHandle Handle,EStreamableRenderAssetType AssetType)
```

AST · строки 312–317

```
314 Объявляет — FScreenSizeResult Result;
315 Вызывает FSimpleStreamableAssetManager::GetRenderAssetScreenSize(AssetType, Handle, Result.MaxSize, Result.MaxSizeVisibleOnly, Result.MaxNumForcedLODs, FLT_MAX, MAX_TEXTURE_MIP_COUNT, TEXT("Test"))
316 Возвращает Result
```

<a id="sym-1356981"></a>

## USSAMTestStreamableAsset::BeginDestroy

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.cpp, строка 321 · function

```
void USSAMTestStreamableAsset::BeginDestroy()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_DEV_AUTOMATION_TESTS → #else
```

Передаёт управление Super::BeginDestroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 321–324

```
323 Вызывает Super::BeginDestroy()
```

<a id="sym-1356982"></a>

## USSAMTestComponent::CreateSceneProxy

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.cpp, строка 326 · function

```
FPrimitiveSceneProxy * USSAMTestComponent::CreateSceneProxy()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_DEV_AUTOMATION_TESTS → #else
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 326–329

```
328 Возвращает nullptr
```

<a id="sym-1356983"></a>

## USSAMTestComponent::GetStreamingRenderAssetInfo

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.cpp, строка 331 · function

```
void USSAMTestComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_DEV_AUTOMATION_TESTS → #else
```

Передаёт управление Super::GetStreamingRenderAssetInfo с аргументами LevelContext, OutStreamingRenderAssets. Сам вызов записан как отдельная инструкция.

AST · строки 331–334

```
333 Вызывает Super::GetStreamingRenderAssetInfo(LevelContext, OutStreamingRenderAssets)
```

<a id="sym-1356984"></a>

## USSAMTestStreamableAsset::GetRenderAssetType

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.h, строка 39 · function

```
EStreamableRenderAssetType USSAMTestStreamableAsset::GetRenderAssetType() const
```

AST · строки 39–42

```
41 Возвращает EStreamableRenderAssetType::Texture
```

<a id="sym-1356985"></a>

## USSAMTestStreamableAsset::SetStreamingIndexForTest

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.h, строка 48 · function

```
void USSAMTestStreamableAsset::SetStreamingIndexForTest(int32 InIndex)
```

Выполняет присваивание StreamingIndex из InIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–51

```
50 Записывает в StreamingIndex значение InIndex
```

<a id="sym-1356986"></a>

## USSAMTestStreamableAsset::BeginDestroy

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.h, строка 56 · prototype

```
void USSAMTestStreamableAsset::BeginDestroy()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1357.md#sym-1356958) · [вариант 2](symbols-1357.md#sym-1356981)

Комментарий исходника

```
Override BeginDestroy to route asset cleanup through SSAM's UnregisterAsset
directly, bypassing UnlinkStreaming which calls into the real
FRenderAssetStreamingManager (our test assets were never registered there).
```

<a id="sym-1356987"></a>

## USSAMTestStreamableAsset::CalcCumulativeLODSize

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.h, строка 58 · function

```
int32 USSAMTestStreamableAsset::CalcCumulativeLODSize(int32 NumLODs) const
```

AST · строки 58–67

```
61 Объявляет — int32 Size = 0;
62 Цикл — for (int32 i = 0; i < NumLODs; ++i)
64   Обновляет Size операцией += с 1024 << i
66 Возвращает Size
```

<a id="sym-1356988"></a>

## USSAMTestStreamableAsset::SetupFakeStreamingState

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.h, строка 71 · function

```
void USSAMTestStreamableAsset::SetupFakeStreamingState(int32 NumMips=10,int32 NumNonStreaming=1)
```

AST · строки 71–80

```
73 Записывает в CachedSRRState.bSupportsStreaming значение true
74 Записывает в CachedSRRState.MaxNumLODs значение NumMips
75 Записывает в CachedSRRState.NumNonStreamingLODs значение NumNonStreaming
76 Записывает в CachedSRRState.NumNonOptionalLODs значение NumMips
77 Записывает в CachedSRRState.NumResidentLODs значение NumMips
78 Записывает в CachedSRRState.NumRequestedLODs значение NumMips
79 Записывает в CachedSRRState.AssetLODBias значение 0
```

<a id="sym-1356989"></a>

## USSAMTestComponent::AddTestAsset

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.h, строка 108 · function

```
void USSAMTestComponent::AddTestAsset(USSAMTestStreamableAsset * Asset,float TexelFactor=1.0f,bool bAffectedByComponentScale=true)
```

Передаёт управление TestAssets.Add с аргументами FAssetEntry{ Asset, TexelFactor, bAffectedByComponentScale }. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает TestAssets.Add(FAssetEntry{ Asset, TexelFactor, bAffectedByComponentScale })
```

<a id="sym-1356990"></a>

## USSAMTestComponent::CreateSceneProxy

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.h, строка 113 · prototype

```
FPrimitiveSceneProxy * USSAMTestComponent::CreateSceneProxy()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1357.md#sym-1356959) · [вариант 2](symbols-1357.md#sym-1356982)

<a id="sym-1356991"></a>

## USSAMTestComponent::CalcBounds

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.h, строка 115 · function

```
FBoxSphereBounds USSAMTestComponent::CalcBounds(const FTransform & LocalToWorld) const
```

Возвращает результат TestBounds.TransformBy с аргументами LocalToWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает TestBounds.TransformBy(LocalToWorld)
```

<a id="sym-1356992"></a>

## USSAMTestComponent::GetStreamingScale

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.h, строка 123 · function

```
float USSAMTestComponent::GetStreamingScale() const
```

AST · строки 123–126

```
125 Возвращает bSupportScaleFactor ? GetComponentTransform().GetMaximumAxisScale() : 1.f
```

<a id="sym-1356993"></a>

## USSAMTestComponent::GetStreamingRenderAssetInfo

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.h, строка 133 · prototype

```
void USSAMTestComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1357.md#sym-1356960) · [вариант 2](symbols-1357.md#sym-1356983)

Комментарий исходника

```
Override the streaming asset gathering used by the FALLBACK path.
When using the fallback proxy, ProcessFallbackRegistrations_GameThread
calls FStreamingTextureLevelContext::GetStreamingRenderAssetInfoWithNULLRemoval
which calls Component->GetStreamingRenderAssetInfo. This override
returns our test assets directly, bypassing the material system.
```

<a id="sym-1356994"></a>

## FSSAMTestProxyDesc::FSSAMTestProxyDesc

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.h, строка 155 · prototype

```
FSSAMTestProxyDesc::FSSAMTestProxyDesc()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356961)

<a id="sym-1356995"></a>

## FSSAMTestProxyDesc::GetUsedMaterials

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.h, строка 157 · function

```
void FSSAMTestProxyDesc::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

AST · строки 157–159

```
158 Пустое тело функции.
```

<a id="sym-1356996"></a>

## FSSAMTestSceneProxy::GetTypeHash

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.h, строка 172 · prototype

```
SIZE_T FSSAMTestSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356962)

<a id="sym-1356997"></a>

## FSSAMTestSceneProxy::GetMemoryFootprint

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.h, строка 173 · function

```
uint32 FSSAMTestSceneProxy::GetMemoryFootprint() const
```

Возвращает результат sizeof с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–173

```
173 Возвращает sizeof(*this)
```

<a id="sym-1356998"></a>

## FSSAMTestSceneProxy::FSSAMTestSceneProxy

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.h, строка 175 · prototype

```
FSSAMTestSceneProxy::FSSAMTestSceneProxy(const UPrimitiveComponent * InComponent,TArray<FStreamingRenderAssetPrimitiveInfo> && InAssets,bool bInSupportScaleFactor=false)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356963)

<a id="sym-1356999"></a>

## FSSAMTestSceneProxy::FSSAMTestSceneProxy

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.h, строка 176 · prototype

```
FSSAMTestSceneProxy::FSSAMTestSceneProxy(const FPrimitiveSceneProxyDesc * InDesc,TArray<FStreamingRenderAssetPrimitiveInfo> && InAssets,bool bInSupportScaleFactor=false)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356964)

<a id="sym-1357000"></a>

## FSSAMTestSceneProxy::CanApplyStreamableRenderAssetScaleFactor

Source/Runtime/Engine/Private/Tests/Streaming/SSAMTestTypes.h, строка 178 · prototype

```
bool FSSAMTestSceneProxy::CanApplyStreamableRenderAssetScaleFactor() const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356965)

