# Записи 1390001–1391000

[По модулям](README.md) · [Предыдущий том](symbols-1390.md) · [Следующий том](symbols-1392.md)

<a id="sym-1390001"></a>

## TActorDescContainerInstanceCollection::TBaseIterator::operator ++

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 124 · function

```
void TActorDescContainerInstanceCollection::TBaseIterator::operator ++()
```

AST · строки 124–132

```
126 Операция — ++(*ActorsIterator)
128 Если (!*ActorsIterator)
130   Вызывает AdvanceToRelevantActorInNextContainer()
```

<a id="sym-1390002"></a>

## TActorDescContainerInstanceCollection::TBaseIterator::operator *

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 139 · function

```
ReturnType TActorDescContainerInstanceCollection::TBaseIterator::operator *() const
```

AST · строки 139–142

```
141 Возвращает StaticCast<ReturnType>(**ActorsIterator)
```

<a id="sym-1390003"></a>

## TActorDescContainerInstanceCollection::TBaseIterator::operator ->

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 149 · function

```
ReturnType TActorDescContainerInstanceCollection::TBaseIterator::operator ->() const
```

AST · строки 149–152

```
151 Возвращает StaticCast<ReturnType>(**ActorsIterator)
```

<a id="sym-1390004"></a>

## TActorDescContainerInstanceCollection::TBaseIterator::operator bool

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 159 · function

```
TActorDescContainerInstanceCollection::TBaseIterator::operator bool() const
```

Границы Ctags · строки 159–162

```
161 Возвращает ActorsIterator ? (bool)*ActorsIterator : false
```

<a id="sym-1390005"></a>

## TActorDescContainerInstanceCollection::TBaseIterator::AdvanceToRelevantActorInNextContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 165 · function

```
void TActorDescContainerInstanceCollection::TBaseIterator::AdvanceToRelevantActorInNextContainer()
```

AST · строки 165–175

```
167 Цикл с условием — while (!(*ActorsIterator) && ContainerIterator)
169   Операция — ++ContainerIterator
170   Если (ContainerIterator)
172     Записывает в ActorsIterator значение MakeUnique<ActDescIteratorType>(*ContainerIterator)
```

<a id="sym-1390006"></a>

## TActorDescContainerInstanceCollection::TIterator::TIterator

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 188 · function

```
TActorDescContainerInstanceCollection::TIterator::TIterator(T * Collection)
```

AST · строки 188–190

```
189 Инициализирует — : BaseType(Collection)
190 Пустое тело функции.
```

<a id="sym-1390007"></a>

## TActorDescContainerInstanceCollection::TConstIterator::TConstIterator

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 200 · function

```
TActorDescContainerInstanceCollection::TConstIterator::TConstIterator(T * Collection)
```

AST · строки 200–202

```
201 Инициализирует — : BaseType(Collection)
202 Пустое тело функции.
```

<a id="sym-1390008"></a>

## TActorDescContainerInstanceCollection::TActorDescContainerInstanceCollection

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 211 · function

```
TActorDescContainerInstanceCollection::TActorDescContainerInstanceCollection(std::initializer_list<U> ActorDescContainerInstanceArray)
```

AST · строки 211–218

```
212 Инициализирует — : ActorDescContainerInstanceCollection(ActorDescContainerInstanceArray)
214 Вызывает ForEachActorDescContainerInstance([this](ActorDescContPtrType ActorDescContainerInstance) { RegisterDelegates(ActorDescContainerInstance); })
```

<a id="sym-1390009"></a>

## TActorDescContainerInstanceCollection::TActorDescContainerInstanceCollection::__anon9f634c8e0102

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 215 · function

```
TActorDescContainerInstanceCollection::TActorDescContainerInstanceCollection::__anon9f634c8e0102(ActorDescContPtrType ActorDescContainerInstance)
```

Лямбда AST · строки 215–217

```
214 Захват лямбды — [this]
216 Вызывает RegisterDelegates(ActorDescContainerInstance)
```

<a id="sym-1390010"></a>

## TActorDescContainerInstanceCollection::TActorDescContainerInstanceCollection

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 222 · function

```
TActorDescContainerInstanceCollection::TActorDescContainerInstanceCollection(const TArray<U> & ActorDescContainerInstances)
```

AST · строки 222–229

```
223 Инициализирует — : ActorDescContainerInstanceCollection(ActorDescContainerInstances)
225 Вызывает ForEachActorDescContainerInstance([this](ActorDescContPtrType ActorDescContainerInstance) { RegisterDelegates(ActorDescContainerInstance); })
```

<a id="sym-1390011"></a>

## TActorDescContainerInstanceCollection::TActorDescContainerInstanceCollection::__anon9f634c8e0202

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 226 · function

```
TActorDescContainerInstanceCollection::TActorDescContainerInstanceCollection::__anon9f634c8e0202(ActorDescContPtrType ActorDescContainerInstance)
```

Лямбда AST · строки 226–228

```
225 Захват лямбды — [this]
227 Вызывает RegisterDelegates(ActorDescContainerInstance)
```

<a id="sym-1390012"></a>

## TActorDescContainerInstanceCollection::~TActorDescContainerInstanceCollection

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 232 · function

```
TActorDescContainerInstanceCollection::~TActorDescContainerInstanceCollection()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает Empty()
```

<a id="sym-1390013"></a>

## TActorDescContainerInstanceCollection::AddContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 238 · function

```
void TActorDescContainerInstanceCollection::AddContainer(ActorDescContPtrType Container)
```

AST · строки 238–243

```
240 Вызывает ActorDescContainerInstanceCollection.Add(Container)
241 Вызывает RegisterDelegates(Container)
242 Вызывает OnCollectionChanged()
```

<a id="sym-1390014"></a>

## TActorDescContainerInstanceCollection::RemoveContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 246 · function

```
bool TActorDescContainerInstanceCollection::RemoveContainer(ActorDescContPtrType Container)
```

AST · строки 246–255

```
248 Если (ActorDescContainerInstanceCollection.RemoveSwap(Container) > 0)
250   Вызывает UnregisterDelegates(Container)
251   Вызывает OnCollectionChanged()
252   Возвращает true
254 Возвращает false
```

<a id="sym-1390015"></a>

## TActorDescContainerInstanceCollection::Append

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 259 · function

```
void TActorDescContainerInstanceCollection::Append(const TActorDescContainerInstanceCollection<U> & OtherCollection)
```

AST · строки 259–274

```
261 Если (OtherCollection.IsEmpty())
263   Завершает вызов без значения
266 Вызывает ActorDescContainerInstanceCollection.Append(OtherCollection.ActorDescContainerInstanceCollection)
267 Объявляет — int32 AppendedContainerIndex = ActorDescContainerInstanceCollection.Num() - OtherCollection.ActorDescContainerInstanceCollection.Num();
268 Цикл — for (; AppendedContainerIndex < ActorDescContainerInstanceCollection.Num(); ++AppendedContainerIndex)
270   Вызывает RegisterDelegates(ActorDescContainerInstanceCollection[AppendedContainerIndex])
273 Вызывает OnCollectionChanged()
```

<a id="sym-1390016"></a>

## TActorDescContainerInstanceCollection::Contains

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 277 · function

```
bool TActorDescContainerInstanceCollection::Contains(const FName & ContainerPackageName) const
```

AST · строки 277–280

```
279 Возвращает FindContainer(ContainerPackageName) != nullptr
```

<a id="sym-1390017"></a>

## TActorDescContainerInstanceCollection::FindContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 283 · function

```
ActorDescContPtrType TActorDescContainerInstanceCollection::FindContainer(const FName & ContainerPackageName) const
```

AST · строки 283–287

```
285 Объявляет — auto ContainerPtr = ActorDescContainerInstanceCollection.FindByPredicate([&ContainerPackageName](ActorDescContPtrType ActorDescContainerInstance) { return ActorDescContainerInstance->GetContainerPackage() == ContainerPackageName; });
286 Возвращает ContainerPtr != nullptr ? *ContainerPtr : nullptr
```

<a id="sym-1390018"></a>

## TActorDescContainerInstanceCollection::FindContainer::__anon9f634c8e0302

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 285 · function

```
TActorDescContainerInstanceCollection::FindContainer::__anon9f634c8e0302(ActorDescContPtrType ActorDescContainerInstance)
```

Лямбда AST · строки 285–285

```
285 Захват лямбды — [&ContainerPackageName]
285 Возвращает ActorDescContainerInstance->GetContainerPackage() == ContainerPackageName
```

<a id="sym-1390019"></a>

## TActorDescContainerInstanceCollection::Empty

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 290 · function

```
void TActorDescContainerInstanceCollection::Empty()
```

AST · строки 290–299

```
292 Вызывает ForEachActorDescContainerInstance([this](ActorDescContPtrType ActorDescContainerInstance) { UnregisterDelegates(ActorDescContainerInstance); })
297 Вызывает ActorDescContainerInstanceCollection.Empty()
298 Вызывает OnCollectionChanged()
```

<a id="sym-1390020"></a>

## TActorDescContainerInstanceCollection::Empty::__anon9f634c8e0402

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 293 · function

```
TActorDescContainerInstanceCollection::Empty::__anon9f634c8e0402(ActorDescContPtrType ActorDescContainerInstance)
```

Лямбда AST · строки 293–295

```
292 Захват лямбды — [this]
294 Вызывает UnregisterDelegates(ActorDescContainerInstance)
```

<a id="sym-1390021"></a>

## TActorDescContainerInstanceCollection::RegisterDelegates

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 302 · function

```
void TActorDescContainerInstanceCollection::RegisterDelegates(ActorDescContPtrType Container)
```

AST · строки 302–310

```
304 Если (ShouldRegisterDelegates())
306   Вызывает ConstCast(Container)->OnActorDescInstanceAddedEvent.AddRaw(this, &TActorDescContainerInstanceCollection<ActorDescContPtrType>::OnActorDescInstanceAdded)
307   Вызывает ConstCast(Container)->OnActorDescInstanceRemovedEvent.AddRaw(this, &TActorDescContainerInstanceCollection<ActorDescContPtrType>::OnActorDescInstanceRemoved)
308   Вызывает ConstCast(Container)->OnActorReplacedEvent.AddRaw(this, &TActorDescContainerInstanceCollection<ActorDescContPtrType>::OnActorReplaced)
```

<a id="sym-1390022"></a>

## TActorDescContainerInstanceCollection::UnregisterDelegates

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 313 · function

```
void TActorDescContainerInstanceCollection::UnregisterDelegates(ActorDescContPtrType Container)
```

AST · строки 313–321

```
315 Если (ShouldRegisterDelegates())
317   Вызывает ConstCast(Container)->OnActorDescInstanceAddedEvent.RemoveAll(this)
318   Вызывает ConstCast(Container)->OnActorDescInstanceRemovedEvent.RemoveAll(this)
319   Вызывает ConstCast(Container)->OnActorReplacedEvent.RemoveAll(this)
```

<a id="sym-1390023"></a>

## TActorDescContainerInstanceCollection::GetActorDescInstance

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 324 · function

```
const FWorldPartitionActorDescInstance * TActorDescContainerInstanceCollection::GetActorDescInstance(const FGuid & Guid) const
```

AST · строки 324–334

```
326 Объявляет — const FWorldPartitionActorDescInstance* ActorDescInstance = nullptr;
327 Вызывает ForEachActorDescContainerInstanceBreakable([&Guid, &ActorDescInstance](ActorDescContPtrType ActorDescContainerInstance) { ActorDescInstance = ActorDescContainerInstance->GetActorDescInstance(Guid); return ActorDescInstance == nullptr; })
333 Возвращает ActorDescInstance
```

<a id="sym-1390024"></a>

## TActorDescContainerInstanceCollection::GetActorDescInstance::__anon9f634c8e0502

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 328 · function

```
TActorDescContainerInstanceCollection::GetActorDescInstance::__anon9f634c8e0502(ActorDescContPtrType ActorDescContainerInstance)
```

Лямбда AST · строки 328–331

```
327 Захват лямбды — [&Guid, &ActorDescInstance]
329 Записывает в ActorDescInstance значение ActorDescContainerInstance->GetActorDescInstance(Guid)
330 Возвращает ActorDescInstance == nullptr
```

<a id="sym-1390025"></a>

## TActorDescContainerInstanceCollection::GetActorDescInstance

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 337 · function

```
FWorldPartitionActorDescInstance * TActorDescContainerInstanceCollection::GetActorDescInstance(const FGuid & Guid)
```

AST · строки 337–340

```
339 Возвращает const_cast<FWorldPartitionActorDescInstance*>(const_cast<const TActorDescContainerInstanceCollection*>(this)->GetActorDescInstance(Guid))
```

<a id="sym-1390026"></a>

## TActorDescContainerInstanceCollection::GetActorDescInstanceByPath

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 343 · function

```
const FWorldPartitionActorDescInstance * TActorDescContainerInstanceCollection::GetActorDescInstanceByPath(const FString & ActorPath) const
```

AST · строки 343–353

```
345 Объявляет — const FWorldPartitionActorDescInstance* ActorDescInstance = nullptr;
346 Вызывает ForEachActorDescContainerInstanceBreakable([&ActorPath, &ActorDescInstance](ActorDescContPtrType ActorDescContainerInstance) { ActorDescInstance = ActorDescContainerInstance->GetActorDescInstanceByPath(ActorPath); return ActorDescInstance == nullptr; })
352 Возвращает ActorDescInstance
```

<a id="sym-1390027"></a>

## TActorDescContainerInstanceCollection::GetActorDescInstanceByPath::__anon9f634c8e0602

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 347 · function

```
TActorDescContainerInstanceCollection::GetActorDescInstanceByPath::__anon9f634c8e0602(ActorDescContPtrType ActorDescContainerInstance)
```

Лямбда AST · строки 347–350

```
346 Захват лямбды — [&ActorPath, &ActorDescInstance]
348 Записывает в ActorDescInstance значение ActorDescContainerInstance->GetActorDescInstanceByPath(ActorPath)
349 Возвращает ActorDescInstance == nullptr
```

<a id="sym-1390028"></a>

## TActorDescContainerInstanceCollection::GetActorDescInstanceByPath

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 356 · function

```
const FWorldPartitionActorDescInstance * TActorDescContainerInstanceCollection::GetActorDescInstanceByPath(const FSoftObjectPath & ActorPath) const
```

AST · строки 356–366

```
358 Объявляет — const FWorldPartitionActorDescInstance* ActorDescInstance = nullptr;
359 Вызывает ForEachActorDescContainerInstanceBreakable([&ActorPath, &ActorDescInstance](ActorDescContPtrType ActorDescContainerInstance) { ActorDescInstance = ActorDescContainerInstance->GetActorDescInstanceByPath(ActorPath); return ActorDescInstance == nullptr; })
365 Возвращает ActorDescInstance
```

<a id="sym-1390029"></a>

## TActorDescContainerInstanceCollection::GetActorDescInstanceByPath::__anon9f634c8e0702

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 360 · function

```
TActorDescContainerInstanceCollection::GetActorDescInstanceByPath::__anon9f634c8e0702(ActorDescContPtrType ActorDescContainerInstance)
```

Лямбда AST · строки 360–363

```
359 Захват лямбды — [&ActorPath, &ActorDescInstance]
361 Записывает в ActorDescInstance значение ActorDescContainerInstance->GetActorDescInstanceByPath(ActorPath)
362 Возвращает ActorDescInstance == nullptr
```

<a id="sym-1390030"></a>

## TActorDescContainerInstanceCollection::GetActorDescInstanceByName

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 369 · function

```
const FWorldPartitionActorDescInstance * TActorDescContainerInstanceCollection::GetActorDescInstanceByName(FName ActorName) const
```

AST · строки 369–379

```
371 Объявляет — const FWorldPartitionActorDescInstance* ActorDescInstance = nullptr;
372 Вызывает ForEachActorDescContainerInstanceBreakable([&ActorName, &ActorDescInstance](ActorDescContPtrType ActorDescContainerInstance) { ActorDescInstance = ActorDescContainerInstance->GetActorDescInstanceByName(ActorName); return ActorDescInstance == nullptr; })
378 Возвращает ActorDescInstance
```

<a id="sym-1390031"></a>

## TActorDescContainerInstanceCollection::GetActorDescInstanceByName::__anon9f634c8e0802

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 373 · function

```
TActorDescContainerInstanceCollection::GetActorDescInstanceByName::__anon9f634c8e0802(ActorDescContPtrType ActorDescContainerInstance)
```

Лямбда AST · строки 373–376

```
372 Захват лямбды — [&ActorName, &ActorDescInstance]
374 Записывает в ActorDescInstance значение ActorDescContainerInstance->GetActorDescInstanceByName(ActorName)
375 Возвращает ActorDescInstance == nullptr
```

<a id="sym-1390032"></a>

## TActorDescContainerInstanceCollection::GetActorDescContainerInstance

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 382 · function

```
ActorDescContPtrType TActorDescContainerInstanceCollection::GetActorDescContainerInstance(const FGuid & ActorGuid) const
```

AST · строки 382–395

```
384 Объявляет — ActorDescContPtrType ActorDescContainerInstance = nullptr;
385 Вызывает ForEachActorDescContainerInstanceBreakable([&ActorGuid, &ActorDescContainerInstance](ActorDescContPtrType InActorDescContainerInstance) { if (InActorDescContainerInstance->GetActorDescInstance(ActorGuid) != nullptr) { ActorDescContainerInstance = InActorDescContainerInstance; } return ActorDescContainerInstance == nullptr; })
394 Возвращает ActorDescContainerInstance
```

<a id="sym-1390033"></a>

## TActorDescContainerInstanceCollection::GetActorDescContainerInstance::__anon9f634c8e0902

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 386 · function

```
TActorDescContainerInstanceCollection::GetActorDescContainerInstance::__anon9f634c8e0902(ActorDescContPtrType InActorDescContainerInstance)
```

Лямбда AST · строки 386–392

```
385 Захват лямбды — [&ActorGuid, &ActorDescContainerInstance]
387 Если (InActorDescContainerInstance->GetActorDescInstance(ActorGuid) != nullptr)
389   Записывает в ActorDescContainerInstance значение InActorDescContainerInstance
391 Возвращает ActorDescContainerInstance == nullptr
```

<a id="sym-1390034"></a>

## TActorDescContainerInstanceCollection::FindHandlingContainerInstance

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 398 · function

```
ActorDescContPtrType TActorDescContainerInstanceCollection::FindHandlingContainerInstance(const AActor * Actor) const
```

AST · строки 398–418

```
401 Если (ActorDescContPtrType ActorDescContainerInstance = GetActorDescContainerInstance(Actor->GetActorGuid()))
403   Возвращает ActorDescContainerInstance
407 Объявляет — ActorDescContPtrType ActorDescContainerInstance = nullptr;
408 Вызывает ForEachActorDescContainerInstanceBreakable([&ActorDescContainerInstance, &Actor](ActorDescContPtrType InActorDescContainerInstance) { if (InActorDescContainerInstance->IsActorDescHandled(Actor)) { ActorDescContainerInstance = InActorDescContainerInstance; } return ActorDescContainerInstance == nullptr; })
417 Возвращает ActorDescContainerInstance
```

<a id="sym-1390035"></a>

## TActorDescContainerInstanceCollection::FindHandlingContainerInstance::__anon9f634c8e0a02

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 409 · function

```
TActorDescContainerInstanceCollection::FindHandlingContainerInstance::__anon9f634c8e0a02(ActorDescContPtrType InActorDescContainerInstance)
```

Лямбда AST · строки 409–415

```
408 Захват лямбды — [&ActorDescContainerInstance, &Actor]
410 Если (InActorDescContainerInstance->IsActorDescHandled(Actor))
412   Записывает в ActorDescContainerInstance значение InActorDescContainerInstance
414 Возвращает ActorDescContainerInstance == nullptr
```

<a id="sym-1390036"></a>

## TActorDescContainerInstanceCollection::RemoveActor

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 421 · function

```
bool TActorDescContainerInstanceCollection::RemoveActor(const FGuid & ActorGuid)
```

AST · строки 421–432

```
424 Объявляет — bool bRemoved = false;
425 Вызывает ForEachActorDescContainerInstanceBreakable([&ActorGuid, &bRemoved](ActorDescContPtrType ContainerInstance) { bRemoved = ContainerInstance->GetContainer()->RemoveActor(ActorGuid); return !bRemoved; })
431 Возвращает bRemoved
```

<a id="sym-1390037"></a>

## TActorDescContainerInstanceCollection::RemoveActor::__anon9f634c8e0b02

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 426 · function

```
TActorDescContainerInstanceCollection::RemoveActor::__anon9f634c8e0b02(ActorDescContPtrType ContainerInstance)
```

Лямбда AST · строки 426–429

```
425 Захват лямбды — [&ActorGuid, &bRemoved]
427 Записывает в bRemoved значение ContainerInstance->GetContainer()->RemoveActor(ActorGuid)
428 Возвращает !bRemoved
```

<a id="sym-1390038"></a>

## TActorDescContainerInstanceCollection::OnPackageDeleted

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 435 · function

```
void TActorDescContainerInstanceCollection::OnPackageDeleted(UPackage * Package)
```

AST · строки 435–442

```
438 Вызывает ForEachActorDescContainerInstance([Package](ActorDescContPtrType ContainerInstance) { ContainerInstance->GetContainer()->OnPackageDeleted(Package); })
```

<a id="sym-1390039"></a>

## TActorDescContainerInstanceCollection::OnPackageDeleted::__anon9f634c8e0c02

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 439 · function

```
TActorDescContainerInstanceCollection::OnPackageDeleted::__anon9f634c8e0c02(ActorDescContPtrType ContainerInstance)
```

Лямбда AST · строки 439–441

```
438 Захват лямбды — [Package]
440 Вызывает ContainerInstance->GetContainer()->OnPackageDeleted(Package)
```

<a id="sym-1390040"></a>

## TActorDescContainerInstanceCollection::LoadAllActors

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 445 · function

```
void TActorDescContainerInstanceCollection::LoadAllActors(TArray<FWorldPartitionReference> & OutReferences)
```

AST · строки 445–452

```
448 Вызывает ForEachActorDescContainerInstance([&OutReferences](ActorDescContPtrType ContainerInstance) { ContainerInstance->LoadAllActors(OutReferences); })
```

<a id="sym-1390041"></a>

## TActorDescContainerInstanceCollection::LoadAllActors::__anon9f634c8e0d02

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 449 · function

```
TActorDescContainerInstanceCollection::LoadAllActors::__anon9f634c8e0d02(ActorDescContPtrType ContainerInstance)
```

Лямбда AST · строки 449–451

```
448 Захват лямбды — [&OutReferences]
450 Вызывает ContainerInstance->LoadAllActors(OutReferences)
```

<a id="sym-1390042"></a>

## TActorDescContainerInstanceCollection::ForEachActorDescContainerInstanceBreakable

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 456 · function

```
void TActorDescContainerInstanceCollection::ForEachActorDescContainerInstanceBreakable(TFunctionRef<bool (ActorDescContPtrType)> Func,bool bRecursive) const
```

AST · строки 456–486

```
458 Объявляет — TFunction<bool(ActorDescContPtrType)> InvokeFunc = [&Func, &InvokeFunc, bRecursive](ActorDescContPtrType ActorDescContainerInstance) { if (!Func(ActorDescContainerInstance)) { return false; } if (bRecursive) { for (auto [Guid, ChildActorDescContainerInstance] : ActorDescContainerInstance->GetChildContainerInstances()) { if (!InvokeFunc(ChildActorDescContainerInstance)) { return false; } } } return true; };
479 Перебор — for (ActorDescContPtrType ActorDescContainerInstance : ActorDescContainerInstanceCollection)
481   Если (!InvokeFunc(ActorDescContainerInstance))
483     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1390043"></a>

## TActorDescContainerInstanceCollection::ForEachActorDescContainerInstanceBreakable::__anon9f634c8e0e02

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 459 · function

```
TActorDescContainerInstanceCollection::ForEachActorDescContainerInstanceBreakable::__anon9f634c8e0e02(ActorDescContPtrType ActorDescContainerInstance)
```

Лямбда AST · строки 459–477

```
458 Захват лямбды — [&Func, &InvokeFunc, bRecursive]
460 Если (!Func(ActorDescContainerInstance))
462   Возвращает false
465 Если (bRecursive)
467   Перебор — for (auto [Guid, ChildActorDescContainerInstance] : ActorDescContainerInstance->GetChildContainerInstances())
469     Если (!InvokeFunc(ChildActorDescContainerInstance))
471       Возвращает false
476 Возвращает true
```

<a id="sym-1390044"></a>

## TActorDescContainerInstanceCollection::ForEachActorDescContainerInstanceBreakable

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 489 · function

```
void TActorDescContainerInstanceCollection::ForEachActorDescContainerInstanceBreakable(TFunctionRef<bool (ActorDescContPtrType)> Func,bool bRecursive)
```

AST · строки 489–492

```
491 Вызывает const_cast<const TActorDescContainerInstanceCollection*>(this)->ForEachActorDescContainerInstanceBreakable(Func, bRecursive)
```

<a id="sym-1390045"></a>

## TActorDescContainerInstanceCollection::ForEachActorDescContainerInstance

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 495 · function

```
void TActorDescContainerInstanceCollection::ForEachActorDescContainerInstance(TFunctionRef<void (ActorDescContPtrType)> Func,bool bRecursive) const
```

AST · строки 495–501

```
497 Вызывает ForEachActorDescContainerInstanceBreakable([&Func](ActorDescContPtrType ActorDescContainerInstance) { Func(ActorDescContainerInstance); return true; }, bRecursive)
```

<a id="sym-1390046"></a>

## TActorDescContainerInstanceCollection::ForEachActorDescContainerInstance::__anon9f634c8e0f02

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 498 · function

```
TActorDescContainerInstanceCollection::ForEachActorDescContainerInstance::__anon9f634c8e0f02(ActorDescContPtrType ActorDescContainerInstance)
```

Лямбда AST · строки 498–500

```
497 Захват лямбды — [&Func]
499 Вызывает Func(ActorDescContainerInstance)
499 Возвращает true
```

<a id="sym-1390047"></a>

## TActorDescContainerInstanceCollection::ForEachActorDescContainerInstance

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 504 · function

```
void TActorDescContainerInstanceCollection::ForEachActorDescContainerInstance(TFunctionRef<void (ActorDescContPtrType)> Func,bool bRecursive)
```

AST · строки 504–507

```
506 Вызывает const_cast<const TActorDescContainerInstanceCollection*>(this)->ForEachActorDescContainerInstance(Func, bRecursive)
```

<a id="sym-1390048"></a>

## TActorDescContainerInstanceCollection::OnActorDescInstanceAdded

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 510 · function

```
void TActorDescContainerInstanceCollection::OnActorDescInstanceAdded(FWorldPartitionActorDescInstance * ActorDescInstance)
```

Передаёт управление OnActorDescInstanceAddedEvent.Broadcast с аргументами ActorDescInstance. Сам вызов записан как отдельная инструкция.

AST · строки 510–513

```
512 Вызывает OnActorDescInstanceAddedEvent.Broadcast(ActorDescInstance)
```

<a id="sym-1390049"></a>

## TActorDescContainerInstanceCollection::OnActorDescInstanceRemoved

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 516 · function

```
void TActorDescContainerInstanceCollection::OnActorDescInstanceRemoved(FWorldPartitionActorDescInstance * ActorDescInstance)
```

Передаёт управление OnActorDescInstanceRemovedEvent.Broadcast с аргументами ActorDescInstance. Сам вызов записан как отдельная инструкция.

AST · строки 516–519

```
518 Вызывает OnActorDescInstanceRemovedEvent.Broadcast(ActorDescInstance)
```

<a id="sym-1390050"></a>

## TActorDescContainerInstanceCollection::OnActorReplaced

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 522 · function

```
void TActorDescContainerInstanceCollection::OnActorReplaced(FWorldPartitionActorDescInstance * ActorDescInstance)
```

Передаёт управление OnActorReplacedEvent.Broadcast с аргументами ActorDescInstance. Сам вызов записан как отдельная инструкция.

AST · строки 522–525

```
524 Вызывает OnActorReplacedEvent.Broadcast(ActorDescInstance)
```

<a id="sym-1390051"></a>

## UActorDescContainerSubsystem::UActorDescContainerSubsystem

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 20 · function

```
UActorDescContainerSubsystem::UActorDescContainerSubsystem()
```

Границы Ctags · строки 20–24

```
24 Пустое тело функции.
```

<a id="sym-1390052"></a>

## UActorDescContainerSubsystem::ShouldCreateSubsystem

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 27 · function

```
bool UActorDescContainerSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 27–34

```
29 Ветка препроцессора — #if WITH_EDITOR
30   Возвращает true
31   Ветка препроцессора — #else
32     Возвращает false
```

<a id="sym-1390053"></a>

## UActorDescContainerSubsystem::Get

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 37 · prototype

```
UActorDescContainerSubsystem * UActorDescContainerSubsystem::Get()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361319)

<a id="sym-1390054"></a>

## UActorDescContainerSubsystem::GetChecked

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 38 · prototype

```
UActorDescContainerSubsystem & UActorDescContainerSubsystem::GetChecked()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361320)

<a id="sym-1390055"></a>

## UActorDescContainerSubsystem::Initialize

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 40 · prototype

```
void UActorDescContainerSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361321)

<a id="sym-1390056"></a>

## UActorDescContainerSubsystem::Deinitialize

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 41 · prototype

```
void UActorDescContainerSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361322)

<a id="sym-1390057"></a>

## UActorDescContainerSubsystem::OnAssetCollision

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 43 · prototype

```
void UActorDescContainerSubsystem::OnAssetCollision(FAssetData & A,FAssetData & B,FAssetData * & Keep)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361323)

<a id="sym-1390058"></a>

## UActorDescContainerSubsystem::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 45 · prototype

```
UActorDescContainerSubsystem::DECLARE_EVENT_OneParam(UActorDescContainerSubsystem,FContainerUpdatedEvent,FName)
```

Явное объявление · строки 45–45

```
Объявляет событие. Аргументы объявления — (UActorDescContainerSubsystem,FContainerUpdatedEvent,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1390059"></a>

## UActorDescContainerSubsystem::DECLARE_EVENT_TwoParams

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 46 · prototype

```
UActorDescContainerSubsystem::DECLARE_EVENT_TwoParams(UActorDescContainerSubsystem,FContainerReplacedEvent,UActorDescContainer *,UActorDescContainer *)
```

Явное объявление · строки 46–46

```
Объявляет событие. Аргументы объявления — (UActorDescContainerSubsystem,FContainerReplacedEvent,UActorDescContainer *,UActorDescContainer *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1390060"></a>

## UActorDescContainerSubsystem::ContainerUpdated

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 48 · function

```
FContainerUpdatedEvent & UActorDescContainerSubsystem::ContainerUpdated()
```

Границы Ctags · строки 48–48

```
48 Возвращает OnContainerUpdated
```

<a id="sym-1390061"></a>

## UActorDescContainerSubsystem::ContainerReplaced

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 49 · function

```
FContainerReplacedEvent & UActorDescContainerSubsystem::ContainerReplaced()
```

Границы Ctags · строки 49–49

```
49 Возвращает OnContainerReplaced
```

<a id="sym-1390062"></a>

## UActorDescContainerSubsystem::RegisterContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 52 · function

```
ContainerType * UActorDescContainerSubsystem::RegisterContainer(const typename UActorDescContainer::FInitializeParams & InitParams)
```

AST · строки 52–52

```
52 Возвращает ContainerManager.RegisterContainer<ContainerType>(InitParams)
```

<a id="sym-1390063"></a>

## UActorDescContainerSubsystem::GetActorDescContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 53 · function

```
UActorDescContainer * UActorDescContainerSubsystem::GetActorDescContainer(const FString & InContainerName)
```

Возвращает результат ContainerManager.GetActorDescContainer с аргументами InContainerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает ContainerManager.GetActorDescContainer(InContainerName)
```

<a id="sym-1390064"></a>

## UActorDescContainerSubsystem::GetActorDescContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 54 · function

```
const UActorDescContainer * UActorDescContainerSubsystem::GetActorDescContainer(const FString & InContainerName) const
```

Возвращает результат ContainerManager.GetActorDescContainer с аргументами InContainerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает ContainerManager.GetActorDescContainer(InContainerName)
```

<a id="sym-1390065"></a>

## UActorDescContainerSubsystem::RegisterContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 55 · function

```
void UActorDescContainerSubsystem::RegisterContainer(UActorDescContainer * Container)
```

Передаёт управление ContainerManager.RegisterContainer с аргументами Container. Сам вызов записан как отдельная инструкция.

AST · строки 55–55

```
55 Вызывает ContainerManager.RegisterContainer(Container)
```

<a id="sym-1390066"></a>

## UActorDescContainerSubsystem::UnregisterContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 56 · function

```
void UActorDescContainerSubsystem::UnregisterContainer(UActorDescContainer * Container)
```

Передаёт управление ContainerManager.UnregisterContainer с аргументами Container. Сам вызов записан как отдельная инструкция.

AST · строки 56–56

```
56 Вызывает ContainerManager.UnregisterContainer(Container)
```

<a id="sym-1390067"></a>

## UActorDescContainerSubsystem::GetContainerBounds

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 57 · function

```
FBox UActorDescContainerSubsystem::GetContainerBounds(const FString & ContainerName,bool bIsEditorBounds=false) const
```

Возвращает результат ContainerManager.GetContainerBounds с аргументами ContainerName, bIsEditorBounds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает ContainerManager.GetContainerBounds(ContainerName, bIsEditorBounds)
```

<a id="sym-1390068"></a>

## UActorDescContainerSubsystem::UpdateContainerBounds

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 58 · function

```
void UActorDescContainerSubsystem::UpdateContainerBounds(const FString & ContainerName)
```

Передаёт управление ContainerManager.UpdateContainerBounds с аргументами ContainerName. Сам вызов записан как отдельная инструкция.

AST · строки 58–58

```
58 Вызывает ContainerManager.UpdateContainerBounds(ContainerName)
```

<a id="sym-1390069"></a>

## UActorDescContainerSubsystem::SetContainerPackage

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 59 · function

```
void UActorDescContainerSubsystem::SetContainerPackage(UActorDescContainer * Container,FName ContainerPackageName)
```

Передаёт управление ContainerManager.SetContainerPackage с аргументами Container, ContainerPackageName. Сам вызов записан как отдельная инструкция.

AST · строки 59–59

```
59 Вызывает ContainerManager.SetContainerPackage(Container, ContainerPackageName)
```

<a id="sym-1390070"></a>

## UActorDescContainerSubsystem::NotifyContainerUpdated

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 60 · function

```
void UActorDescContainerSubsystem::NotifyContainerUpdated(FName ContainerPackage)
```

AST · строки 60–64

```
62 Вызывает ContainerManager.UpdateContainerBoundsFromPackage(ContainerPackage)
63 Вызывает OnContainerUpdated.Broadcast(ContainerPackage)
```

<a id="sym-1390071"></a>

## UActorDescContainerSubsystem::NotifyContainerReplaced

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 65 · function

```
void UActorDescContainerSubsystem::NotifyContainerReplaced(UActorDescContainer * OldContainer,UActorDescContainer * NewContainer)
```

Передаёт управление OnContainerReplaced.Broadcast с аргументами OldContainer, NewContainer. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает OnContainerReplaced.Broadcast(OldContainer, NewContainer)
```

<a id="sym-1390072"></a>

## UActorDescContainerSubsystem::AddReferencedObjects

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 73 · prototype

```
void UActorDescContainerSubsystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361325)

<a id="sym-1390073"></a>

## UActorDescContainerSubsystem::FContainerManager::FContainerManager

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 84 · function

```
UActorDescContainerSubsystem::FContainerManager::FContainerManager(UActorDescContainerSubsystem * InOwner)
```

AST · строки 84–86

```
85 Инициализирует — : Owner(InOwner)
86 Пустое тело функции.
```

<a id="sym-1390074"></a>

## UActorDescContainerSubsystem::FContainerManager::FContainerManager

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 88 · function

```
UActorDescContainerSubsystem::FContainerManager::FContainerManager()
```

AST · строки 88–90

```
89 Инициализирует — : Owner(nullptr)
90 Пустое тело функции.
```

<a id="sym-1390075"></a>

## UActorDescContainerSubsystem::FContainerManager::FRegisteredContainer::FRegisteredContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 96 · function

```
UActorDescContainerSubsystem::FContainerManager::FRegisteredContainer::FRegisteredContainer()
```

AST · строки 96–101

```
97 Инициализирует — : Container(nullptr) , RefCount(0) , Bounds(ForceInit) , EditorBounds(ForceInit)
101 Пустое тело функции.
```

<a id="sym-1390076"></a>

## UActorDescContainerSubsystem::FContainerManager::FRegisteredContainer::AddReferencedObjects

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 103 · prototype

```
UE_API void UActorDescContainerSubsystem::FContainerManager::FRegisteredContainer::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361326)

<a id="sym-1390077"></a>

## UActorDescContainerSubsystem::FContainerManager::FRegisteredContainer::UpdateBounds

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 104 · prototype

```
UE_API void UActorDescContainerSubsystem::FContainerManager::FRegisteredContainer::UpdateBounds()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361327)

<a id="sym-1390078"></a>

## UActorDescContainerSubsystem::FContainerManager::AddReferencedObjects

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 112 · prototype

```
UE_API void UActorDescContainerSubsystem::FContainerManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361328)

<a id="sym-1390079"></a>

## UActorDescContainerSubsystem::FContainerManager::RegisterContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 116 · function

```
ContainerType * UActorDescContainerSubsystem::FContainerManager::RegisterContainer(const typename UActorDescContainer::FInitializeParams & InitParams)
```

AST · строки 116–137

```
118 Вызывает check(Owner)
119 Объявляет — FRegisteredContainer* RegisteredContainer = &RegisteredContainers.FindOrAdd(InitParams.ContainerName);
120 Объявляет — UActorDescContainer* ActorDescContainer = RegisteredContainer->Container;
121 Вызывает check(RegisteredContainer->RefCount == 0 || ContainerType::StaticClass() == ActorDescContainer->GetClass())
123 Если (RegisteredContainer->RefCount++ == 0)
125   Записывает в ActorDescContainer значение NewObject<UActorDescContainer>(Owner, ContainerType::StaticClass(), NAME_None, RF_Transient)
126   Записывает в RegisteredContainer->Container значение ActorDescContainer
129   Вызывает ActorDescContainer->Initialize(InitParams)
131   Вызывает check(InitParams.ContainerName == ActorDescContainer->GetContainerName())
132   Записывает в RegisteredContainer значение &RegisteredContainers.FindChecked(ActorDescContainer->GetContainerName())
133   Вызывает RegisteredContainer->UpdateBounds()
136 Возвращает Cast<ContainerType>(ActorDescContainer)
```

<a id="sym-1390080"></a>

## UActorDescContainerSubsystem::FContainerManager::RegisterContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 139 · function

```
void UActorDescContainerSubsystem::FContainerManager::RegisterContainer(UActorDescContainer * Container)
```

AST · строки 139–143

```
141 Объявляет — FRegisteredContainer& RegisteredContainer = RegisteredContainers.FindChecked(Container->GetContainerName());
142 Операция — RegisteredContainer.RefCount++
```

<a id="sym-1390081"></a>

## UActorDescContainerSubsystem::FContainerManager::GetActorDescContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 145 · function

```
UActorDescContainer * UActorDescContainerSubsystem::FContainerManager::GetActorDescContainer(const FString & InContainerName)
```

AST · строки 145–149

```
147 Объявляет — FRegisteredContainer* RegisteredContainer = RegisteredContainers.Find(InContainerName);
148 Возвращает RegisteredContainer ? RegisteredContainer->Container : nullptr
```

<a id="sym-1390082"></a>

## UActorDescContainerSubsystem::FContainerManager::GetActorDescContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 151 · function

```
const UActorDescContainer * UActorDescContainerSubsystem::FContainerManager::GetActorDescContainer(const FString & InContainerName) const
```

AST · строки 151–154

```
153 Возвращает const_cast<FContainerManager*>(this)->GetActorDescContainer(InContainerName)
```

<a id="sym-1390083"></a>

## UActorDescContainerSubsystem::FContainerManager::UnregisterContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 156 · prototype

```
UE_API void UActorDescContainerSubsystem::FContainerManager::UnregisterContainer(UActorDescContainer * Container)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361329)

<a id="sym-1390084"></a>

## UActorDescContainerSubsystem::FContainerManager::GetContainerBounds

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 158 · prototype

```
UE_API FBox UActorDescContainerSubsystem::FContainerManager::GetContainerBounds(const FString & ContainerName,bool bIsEditorBounds=false) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361330)

<a id="sym-1390085"></a>

## UActorDescContainerSubsystem::FContainerManager::UpdateContainerBounds

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 159 · prototype

```
UE_API void UActorDescContainerSubsystem::FContainerManager::UpdateContainerBounds(const FString & ContainerName)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361331)

<a id="sym-1390086"></a>

## UActorDescContainerSubsystem::FContainerManager::UpdateContainerBoundsFromPackage

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 160 · prototype

```
UE_API void UActorDescContainerSubsystem::FContainerManager::UpdateContainerBoundsFromPackage(FName ContainerPackage)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361332)

<a id="sym-1390087"></a>

## UActorDescContainerSubsystem::FContainerManager::SetContainerPackage

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerSubsystem.h, строка 162 · prototype

```
UE_API void UActorDescContainerSubsystem::FContainerManager::SetContainerPackage(UActorDescContainer * Container,FName PackageName)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361333)

<a id="sym-1390088"></a>

## TActorDescList::FActorGuidKeyFuncs::GetKeyHash

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 27 · function

```
uint32 TActorDescList::FActorGuidKeyFuncs::GetKeyHash(const FGuid & Key)
```

AST · строки 27–30

```
29 Возвращает HashCombineFast(HashCombineFast(Key.A, Key.B), HashCombineFast(Key.C, Key.D))
```

<a id="sym-1390089"></a>

## TActorDescList::TActorDescList

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 39 · function

```
TActorDescList::TActorDescList()
```

AST · строки 39–39

```
39 Инициализирует — : bIsProxy(false)
39 Пустое тело функции.
```

<a id="sym-1390090"></a>

## TActorDescList::~TActorDescList

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 40 · prototype

```
TActorDescList::~TActorDescList()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1390091"></a>

## TActorDescList::TActorDescList

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 43 · prototype

```
TActorDescList::TActorDescList(const TActorDescList &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1390092"></a>

## TActorDescList::operator =

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 44 · prototype

```
TActorDescList & TActorDescList::operator =(const TActorDescList &)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1390093"></a>

## TActorDescList::IsEmpty

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 46 · function

```
bool TActorDescList::IsEmpty() const
```

AST · строки 46–46

```
46 Возвращает GetActorsByGuid().Num() == 0
```

<a id="sym-1390094"></a>

## TActorDescList::Empty

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 47 · function

```
void TActorDescList::Empty()
```

AST · строки 47–52

```
49 Вызывает check(!bIsProxy || ActorsByGuid.IsEmpty())
50 Вызывает ActorsByGuid.Empty()
51 Вызывает ActorDescList.Empty()
```

<a id="sym-1390095"></a>

## TActorDescList::TBaseIterator::TBaseIterator

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 67 · function

```
TActorDescList::TBaseIterator::TBaseIterator(ListType InActorDescList,UClass * InActorClass)
```

AST с фрагментами · строки 67–79

```
68 Инициализирует — : ActorsIterator(InActorDescList->GetActorsByGuid()) , ActorClass(InActorClass) , bIsProxy(InActorDescList->bIsProxy)
72 Вызывает check(ActorClass->IsNative())
73 Вызывает check(ActorClass->IsChildOf(ActorType::StaticClass()))
75 Если (ShouldSkip())
77   Фрагмент с неоднозначным синтаксисом — operator++()
77   Операция — ;
```

<a id="sym-1390096"></a>

## TActorDescList::TBaseIterator::operator ++

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 84 · function

```
void TActorDescList::TBaseIterator::operator ++()
```

AST · строки 84–90

```
86 Тело цикла — do
88   Операция — ++ActorsIterator
86 Условие продолжения — (ShouldSkip())
```

<a id="sym-1390097"></a>

## TActorDescList::TBaseIterator::RemoveCurrent

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 95 · function

```
void TActorDescList::TBaseIterator::RemoveCurrent()
```

AST · строки 95–99

```
97 Вызывает check(!bIsProxy)
98 Вызывает ActorsIterator.RemoveCurrent()
```

<a id="sym-1390098"></a>

## TActorDescList::TBaseIterator::operator *

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 106 · function

```
ReturnType TActorDescList::TBaseIterator::operator *() const
```

AST · строки 106–109

```
108 Возвращает StaticCast<ReturnType>(ActorsIterator->Value->Get())
```

<a id="sym-1390099"></a>

## TActorDescList::TBaseIterator::operator ->

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 116 · function

```
ReturnType TActorDescList::TBaseIterator::operator ->() const
```

AST · строки 116–119

```
118 Возвращает StaticCast<ReturnType>(ActorsIterator->Value->Get())
```

<a id="sym-1390100"></a>

## TActorDescList::TBaseIterator::operator bool

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 127 · function

```
TActorDescList::TBaseIterator::operator bool() const
```

Границы Ctags · строки 127–130

```
129 Возвращает (bool)ActorsIterator
```

<a id="sym-1390101"></a>

## TActorDescList::TBaseIterator::GetActorClass

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 137 · function

```
UClass * TActorDescList::TBaseIterator::GetActorClass() const
```

AST · строки 137–137

```
137 Возвращает ActorClass
```

<a id="sym-1390102"></a>

## TActorDescList::TBaseIterator::ShouldSkip

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 144 · function

```
bool TActorDescList::TBaseIterator::ShouldSkip() const
```

AST · строки 144–152

```
146 Если (!ActorsIterator)
148   Возвращает false
151 Возвращает !ActorsIterator->Value->Get()->GetActorNativeClass()->IsChildOf(ActorClass)
```

<a id="sym-1390103"></a>

## TActorDescList::TIterator::TIterator

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 165 · function

```
TActorDescList::TIterator::TIterator(typename BaseType::ListType InActorDescList,UClass * InActorClass=nullptr)
```

AST · строки 165–167

```
166 Инициализирует — : BaseType(InActorDescList, InActorClass ? InActorClass : ActorType::StaticClass())
167 Пустое тело функции.
```

<a id="sym-1390104"></a>

## TActorDescList::TConstIterator::TConstIterator

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 176 · function

```
TActorDescList::TConstIterator::TConstIterator(typename BaseType::ListType InActorDescList,UClass * InActorClass=nullptr)
```

AST · строки 176–178

```
177 Инициализирует — : BaseType(InActorDescList, InActorClass ? InActorClass : ActorType::StaticClass())
178 Пустое тело функции.
```

<a id="sym-1390105"></a>

## TActorDescList::AddActorDescriptor

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 181 · prototype

```
void TActorDescList::AddActorDescriptor(DescType * ActorDesc)
```

[Разбор связанной реализации](symbols-1391.md#sym-1390114)

<a id="sym-1390106"></a>

## TActorDescList::RemoveActorDescriptor

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 182 · prototype

```
void TActorDescList::RemoveActorDescriptor(DescType * ActorDesc)
```

[Разбор связанной реализации](symbols-1391.md#sym-1390115)

<a id="sym-1390107"></a>

## TActorDescList::GetActorsByGuid

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 184 · function

```
FGuidActorDescMap & TActorDescList::GetActorsByGuid() const
```

Возвращает результат GetProxyActorsByGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 184–184

```
184 Возвращает GetProxyActorsByGuid()
```

<a id="sym-1390108"></a>

## TActorDescList::SetIsProxy

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 186 · function

```
void TActorDescList::SetIsProxy()
```

AST · строки 186–190

```
188 Вызывает check(ActorsByGuid.IsEmpty())
189 Записывает в bIsProxy значение true
```

<a id="sym-1390109"></a>

## TActorDescList::GetProxyActorsByGuid

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 192 · function

```
FGuidActorDescMap & TActorDescList::GetProxyActorsByGuid() const
```

Границы Ctags · строки 192–192

```
192 Возвращает const_cast<FGuidActorDescMap&>(ActorsByGuid)
```

<a id="sym-1390110"></a>

## TActorDescList::GetActorDescriptor

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 194 · prototype

```
TUniquePtr<DescType> * TActorDescList::GetActorDescriptor(const FGuid & ActorGuid)
```

[Разбор связанной реализации](symbols-1391.md#sym-1390116)

<a id="sym-1390111"></a>

## TActorDescList::GetActorDescriptor

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 195 · prototype

```
const TUniquePtr<DescType> * TActorDescList::GetActorDescriptor(const FGuid & ActorGuid) const
```

[Разбор связанной реализации](symbols-1391.md#sym-1390117)

<a id="sym-1390112"></a>

## TActorDescList::GetActorDescriptorChecked

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 197 · prototype

```
TUniquePtr<DescType> * TActorDescList::GetActorDescriptorChecked(const FGuid & ActorGuid)
```

[Разбор связанной реализации](symbols-1391.md#sym-1390118)

<a id="sym-1390113"></a>

## TActorDescList::GetActorDescriptorChecked

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 198 · prototype

```
const TUniquePtr<DescType> * TActorDescList::GetActorDescriptorChecked(const FGuid & ActorGuid) const
```

[Разбор связанной реализации](symbols-1391.md#sym-1390119)

<a id="sym-1390114"></a>

## TActorDescList::AddActorDescriptor

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 208 · function

```
void TActorDescList::AddActorDescriptor(DescType * ActorDesc)
```

AST · строки 208–223

```
210 Вызывает check(!bIsProxy)
211 Вызывает check(ActorDesc)
213 Если (TUniquePtr<DescType>* ExistingActorDesc = ActorsByGuid.FindRef(ActorDesc->GetGuid()))
215   Вызывает UE_LOGF(LogWorldPartition, Error, "Duplicated actor descriptor detected:\n\tExisting: %ls\n\t     New: %ls", *ExistingActorDesc->Get()->ToString(FWorldPartitionActorDesc::EToStringMode::Full), *ActorDesc->ToString(FWorldPartitionActorDesc::EToStringMode::Full))
218 Иначе
220   Объявляет — TUniquePtr<DescType>* NewActorDesc = new(ActorDescList) TUniquePtr<DescType>(ActorDesc);
221   Вызывает ActorsByGuid.Add(ActorDesc->GetGuid(), NewActorDesc)
```

<a id="sym-1390115"></a>

## TActorDescList::RemoveActorDescriptor

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 226 · function

```
void TActorDescList::RemoveActorDescriptor(DescType * ActorDesc)
```

AST · строки 226–235

```
228 Вызывает check(!bIsProxy)
229 Вызывает check(ActorDesc)
231 Если (!ActorsByGuid.Remove(ActorDesc->GetGuid()))
233   Вызывает UE_LOGF(LogWorldPartition, Error, "Removing unknown actor descriptor: %ls", *ActorDesc->ToString(FWorldPartitionActorDesc::EToStringMode::Full))
```

<a id="sym-1390116"></a>

## TActorDescList::GetActorDescriptor

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 238 · function

```
TUniquePtr<DescType> * TActorDescList::GetActorDescriptor(const FGuid & ActorGuid)
```

AST · строки 238–241

```
240 Возвращает GetProxyActorsByGuid().FindRef(ActorGuid)
```

<a id="sym-1390117"></a>

## TActorDescList::GetActorDescriptor

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 244 · function

```
const TUniquePtr<DescType> * TActorDescList::GetActorDescriptor(const FGuid & ActorGuid) const
```

AST · строки 244–247

```
246 Возвращает GetProxyActorsByGuid().FindRef(ActorGuid)
```

<a id="sym-1390118"></a>

## TActorDescList::GetActorDescriptorChecked

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 250 · function

```
TUniquePtr<DescType> * TActorDescList::GetActorDescriptorChecked(const FGuid & ActorGuid)
```

AST · строки 250–253

```
252 Возвращает GetProxyActorsByGuid().FindChecked(ActorGuid)
```

<a id="sym-1390119"></a>

## TActorDescList::GetActorDescriptorChecked

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 256 · function

```
const TUniquePtr<DescType> * TActorDescList::GetActorDescriptorChecked(const FGuid & ActorGuid) const
```

AST · строки 256–259

```
258 Возвращает GetProxyActorsByGuid().FindChecked(ActorGuid)
```

<a id="sym-1390120"></a>

## FActorDescList::GetActorDesc

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 273 · prototype

```
FWorldPartitionActorDesc * FActorDescList::GetActorDesc(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361336)

<a id="sym-1390121"></a>

## FActorDescList::GetActorDesc

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 274 · prototype

```
const FWorldPartitionActorDesc * FActorDescList::GetActorDesc(const FGuid & Guid) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361335)

<a id="sym-1390122"></a>

## FActorDescList::GetActorDescChecked

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 276 · prototype

```
FWorldPartitionActorDesc & FActorDescList::GetActorDescChecked(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361338)

<a id="sym-1390123"></a>

## FActorDescList::GetActorDescChecked

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 277 · prototype

```
const FWorldPartitionActorDesc & FActorDescList::GetActorDescChecked(const FGuid & Guid) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361337)

<a id="sym-1390124"></a>

## FActorDescList::GetActorDescCount

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 279 · function

```
int32 FActorDescList::GetActorDescCount() const
```

AST · строки 279–279

```
279 Возвращает GetProxyActorsByGuid().Num()
```

<a id="sym-1390125"></a>

## FActorDescList::AddActor

Source/Runtime/Engine/Public/WorldPartition/ActorDescList.h, строка 281 · prototype

```
FWorldPartitionActorDesc * FActorDescList::AddActor(const AActor * InActor)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361334)

<a id="sym-1390126"></a>

## FActorInstanceGuid::IsDefault

Source/Runtime/Engine/Public/WorldPartition/ActorInstanceGuids.h, строка 16 · prototype

```
bool FActorInstanceGuid::IsDefault()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361345)

<a id="sym-1390127"></a>

## FActorInstanceGuid::InitializeFrom

Source/Runtime/Engine/Public/WorldPartition/ActorInstanceGuids.h, строка 18 · prototype

```
void FActorInstanceGuid::InitializeFrom(const AActor & InActor)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361344)

<a id="sym-1390128"></a>

## FActorInstanceGuid::ReleaseLevelInstanceGuid

Source/Runtime/Engine/Public/WorldPartition/ActorInstanceGuids.h, строка 21 · prototype

```
void FActorInstanceGuid::ReleaseLevelInstanceGuid(ULevel * Level)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361340)

<a id="sym-1390129"></a>

## FActorInstanceGuid::SetLevelInstanceGuid

Source/Runtime/Engine/Public/WorldPartition/ActorInstanceGuids.h, строка 22 · prototype

```
void FActorInstanceGuid::SetLevelInstanceGuid(ULevel * Level,ULevel * OwnerLevel,const FGuid & Guid,const FGuid & ResolvedGuid=FGuid ())
```

[Разбор связанной реализации](symbols-1362.md#sym-1361341)

<a id="sym-1390130"></a>

## FActorInstanceGuid::GetLevelInstanceGuid

Source/Runtime/Engine/Public/WorldPartition/ActorInstanceGuids.h, строка 23 · prototype

```
FGuid FActorInstanceGuid::GetLevelInstanceGuid(ULevel * Level)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361343)

<a id="sym-1390131"></a>

## FActorInstanceGuid::GetActorGuids

Source/Runtime/Engine/Public/WorldPartition/ActorInstanceGuids.h, строка 25 · prototype

```
FActorInstanceGuid FActorInstanceGuid::GetActorGuids(const AActor & InActor)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361346)

<a id="sym-1390132"></a>

## FActorInstanceGuid::GetActorInstanceGuid

Source/Runtime/Engine/Public/WorldPartition/ActorInstanceGuids.h, строка 26 · prototype

```
FGuid FActorInstanceGuid::GetActorInstanceGuid(const AActor & InActor)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361347)

<a id="sym-1390133"></a>

## FActorInstanceGuid::ReleaseActorInstanceGuid

Source/Runtime/Engine/Public/WorldPartition/ActorInstanceGuids.h, строка 27 · prototype

```
void FActorInstanceGuid::ReleaseActorInstanceGuid(const AActor & InActor)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361348)

<a id="sym-1390134"></a>

## FActorInstanceGuid::Serialize

Source/Runtime/Engine/Public/WorldPartition/ActorInstanceGuids.h, строка 28 · prototype

```
void FActorInstanceGuid::Serialize(FArchive & Ar,AActor & InActor)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361350)

<a id="sym-1390135"></a>

## operator <<

Source/Runtime/Engine/Public/WorldPartition/ActorInstanceGuids.h, строка 31 · prototype

```
FArchive & operator <<(FArchive & Ar,FActorInstanceGuid & InActorInstanceGuids)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361349)

<a id="sym-1390136"></a>

## FPartitionActorDesc::FPartitionActorDesc

Source/Runtime/Engine/Public/WorldPartition/ActorPartition/PartitionActorDesc.h, строка 22 · prototype

```
FPartitionActorDesc::FPartitionActorDesc()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361351)

<a id="sym-1390137"></a>

## FPartitionActorDesc::Init

Source/Runtime/Engine/Public/WorldPartition/ActorPartition/PartitionActorDesc.h, строка 25 · prototype

```
void FPartitionActorDesc::Init(const AActor * InActor)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361352)

<a id="sym-1390138"></a>

## FPartitionActorDesc::Equals

Source/Runtime/Engine/Public/WorldPartition/ActorPartition/PartitionActorDesc.h, строка 26 · prototype

```
bool FPartitionActorDesc::Equals(const FWorldPartitionActorDesc * Other) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361354)

<a id="sym-1390139"></a>

## FPartitionActorDesc::GetSizeOf

Source/Runtime/Engine/Public/WorldPartition/ActorPartition/PartitionActorDesc.h, строка 27 · function

```
uint32 FPartitionActorDesc::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FPartitionActorDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает sizeof(FPartitionActorDesc)
```

<a id="sym-1390140"></a>

## FPartitionActorDesc::Serialize

Source/Runtime/Engine/Public/WorldPartition/ActorPartition/PartitionActorDesc.h, строка 28 · prototype

```
void FPartitionActorDesc::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361353)

<a id="sym-1390141"></a>

## FPartitionActorDesc::TransferWorldData

Source/Runtime/Engine/Public/WorldPartition/ActorPartition/PartitionActorDesc.h, строка 29 · prototype

```
void FPartitionActorDesc::TransferWorldData(const FWorldPartitionActorDesc * From)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361355)

<a id="sym-1390142"></a>

## FPartitionActorDesc::SetGridIndices

Source/Runtime/Engine/Public/WorldPartition/ActorPartition/PartitionActorDesc.h, строка 31 · prototype

```
void FPartitionActorDesc::SetGridIndices(double LocationX,double LocationY,double LocationZ)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361356)

<a id="sym-1390143"></a>

## FContentBundle::FContentBundle

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundle.h, строка 18 · prototype

```
FContentBundle::FContentBundle(TSharedPtr<FContentBundleClient> & InClient,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361357)

<a id="sym-1390144"></a>

## FContentBundle::AddReferencedObjects

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundle.h, строка 21 · prototype

```
void FContentBundle::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361362)

Комментарий исходника

```
~ Begin IContentBundle Interface
```

<a id="sym-1390145"></a>

## FContentBundle::IsValid

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundle.h, строка 22 · prototype

```
bool FContentBundle::IsValid() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361363)

<a id="sym-1390146"></a>

## FContentBundle::HasContent

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundle.h, строка 23 · prototype

```
bool FContentBundle::HasContent() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361364)

<a id="sym-1390147"></a>

## FContentBundle::DoInitialize

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundle.h, строка 28 · prototype

```
void FContentBundle::DoInitialize()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361358)

Комментарий исходника

```
~ Begin IContentBundle Interface
```

<a id="sym-1390148"></a>

## FContentBundle::DoUninitialize

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundle.h, строка 29 · prototype

```
void FContentBundle::DoUninitialize()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361359)

<a id="sym-1390149"></a>

## FContentBundle::DoInjectContent

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundle.h, строка 30 · prototype

```
void FContentBundle::DoInjectContent()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361360)

<a id="sym-1390150"></a>

## FContentBundle::DoRemoveContent

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundle.h, строка 31 · prototype

```
void FContentBundle::DoRemoveContent()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361361)

<a id="sym-1390151"></a>

## FContentBundle::InitializeForPIE

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundle.h, строка 36 · prototype

```
void FContentBundle::InitializeForPIE()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361365)

<a id="sym-1390152"></a>

## FContentBundleActivationScope::FContentBundleActivationScope

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleActivationScope.h, строка 13 · function

```
FContentBundleActivationScope::FContentBundleActivationScope(FGuid InContentBundleGuid)
```

AST · строки 13–24

```
15 Записывает в ContentBundleGuid значение InContentBundleGuid
17 Объявляет — IContentBundleEditorSubsystemInterface* ContentBundleEditorSubsystem = IContentBundleEditorSubsystemInterface::Get();
18 Вызывает ContentBundleEditorSubsystem->PushContentBundleEditing()
20 Если (TSharedPtr<FContentBundleEditor> ContentBundleEditor = ContentBundleEditorSubsystem->GetEditorContentBundle(ContentBundleGuid))
22   Вызывает ContentBundleEditorSubsystem->ActivateContentBundleEditing(ContentBundleEditor)
```

<a id="sym-1390153"></a>

## FContentBundleActivationScope::~FContentBundleActivationScope

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleActivationScope.h, строка 25 · function

```
FContentBundleActivationScope::~FContentBundleActivationScope()
```

AST · строки 25–34

```
27 Объявляет — IContentBundleEditorSubsystemInterface* ContentBundleEditorSubsystem = IContentBundleEditorSubsystemInterface::Get();
28 Если (TSharedPtr<FContentBundleEditor> ContentBundleEditor = ContentBundleEditorSubsystem->GetEditorContentBundle(ContentBundleGuid))
30   Вызывает ContentBundleEditorSubsystem->DeactivateContentBundleEditing(ContentBundleEditor)
33 Вызывает ContentBundleEditorSubsystem->PopContentBundleEditing()
```

<a id="sym-1390154"></a>

## FContentBundleBase::FContentBundleBase

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleBase.h, строка 15 · prototype

```
FContentBundleBase::FContentBundleBase(TSharedPtr<FContentBundleClient> & InClient,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361366)

<a id="sym-1390155"></a>

## FContentBundleBase::~FContentBundleBase

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleBase.h, строка 16 · prototype

```
FContentBundleBase::~FContentBundleBase()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361367)

<a id="sym-1390156"></a>

## FContentBundleBase::Initialize

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleBase.h, строка 18 · prototype

```
void FContentBundleBase::Initialize()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361368)

<a id="sym-1390157"></a>

## FContentBundleBase::Uninitialize

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleBase.h, строка 19 · prototype

```
void FContentBundleBase::Uninitialize()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361369)

<a id="sym-1390158"></a>

## FContentBundleBase::InjectContent

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleBase.h, строка 21 · prototype

```
void FContentBundleBase::InjectContent()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361370)

<a id="sym-1390159"></a>

## FContentBundleBase::RemoveContent

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleBase.h, строка 22 · prototype

```
void FContentBundleBase::RemoveContent()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361371)

<a id="sym-1390160"></a>

## FContentBundleBase::AddReferencedObjects

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleBase.h, строка 24 · prototype

```
void FContentBundleBase::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361379)

<a id="sym-1390161"></a>

## FContentBundleBase::IsValid

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleBase.h, строка 26 · prototype

```
bool FContentBundleBase::IsValid() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390162"></a>

## FContentBundleBase::HasContent

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleBase.h, строка 27 · prototype

```
bool FContentBundleBase::HasContent() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390163"></a>

## FContentBundleBase::GetInjectedWorld

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleBase.h, строка 29 · prototype

```
UWorld * FContentBundleBase::GetInjectedWorld() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361376)

<a id="sym-1390164"></a>

## FContentBundleBase::GetDisplayName

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleBase.h, строка 30 · prototype

```
const FString & FContentBundleBase::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361377)

<a id="sym-1390165"></a>

## FContentBundleBase::GetDebugColor

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleBase.h, строка 31 · prototype

```
const FColor & FContentBundleBase::GetDebugColor() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361378)

<a id="sym-1390166"></a>

## FContentBundleBase::GetClient

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleBase.h, строка 32 · prototype

```
const TWeakPtr<FContentBundleClient> & FContentBundleBase::GetClient() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361372)

<a id="sym-1390167"></a>

## FContentBundleBase::GetDescriptor

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleBase.h, строка 33 · prototype

```
const UContentBundleDescriptor * FContentBundleBase::GetDescriptor() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361373)

<a id="sym-1390168"></a>

## FContentBundleBase::GetStatus

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleBase.h, строка 34 · function

```
EContentBundleStatus FContentBundleBase::GetStatus() const
```

AST · строки 34–34

```
34 Возвращает Status
```

<a id="sym-1390169"></a>

## FContentBundleBase::GetExternalStreamingObjectPackageName

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleBase.h, строка 35 · prototype

```
FString FContentBundleBase::GetExternalStreamingObjectPackageName() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361374)

<a id="sym-1390170"></a>

## FContentBundleBase::GetExternalStreamingObjectPackagePath

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleBase.h, строка 36 · prototype

```
FString FContentBundleBase::GetExternalStreamingObjectPackagePath() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361375)

<a id="sym-1390171"></a>

## FContentBundleBase::SetStatus

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleBase.h, строка 39 · prototype

```
void FContentBundleBase::SetStatus(EContentBundleStatus NewStatus)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361380)

<a id="sym-1390172"></a>

## FContentBundleBase::DoInitialize

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleBase.h, строка 41 · prototype

```
void FContentBundleBase::DoInitialize()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390173"></a>

## FContentBundleBase::DoUninitialize

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleBase.h, строка 42 · prototype

```
void FContentBundleBase::DoUninitialize()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390174"></a>

## FContentBundleBase::DoInjectContent

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleBase.h, строка 43 · prototype

```
void FContentBundleBase::DoInjectContent()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390175"></a>

## FContentBundleBase::DoRemoveContent

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleBase.h, строка 44 · prototype

```
void FContentBundleBase::DoRemoveContent()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390176"></a>

## FContentBundleClient::CreateClient

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleClient.h, строка 40 · prototype

```
TSharedPtr<FContentBundleClient> FContentBundleClient::CreateClient(const UContentBundleDescriptor * InContentBundleDescriptor,FString const & InDisplayName)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361381)

<a id="sym-1390177"></a>

## FContentBundleClient::FContentBundleClient

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleClient.h, строка 42 · prototype

```
FContentBundleClient::FContentBundleClient(const UContentBundleDescriptor * InContentBundleDescriptor,FString const & InDisplayName)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361382)

<a id="sym-1390178"></a>

## FContentBundleClient::~FContentBundleClient

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleClient.h, строка 43 · prototype

```
FContentBundleClient::~FContentBundleClient()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1390179"></a>

## FContentBundleClient::GetDescriptor

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleClient.h, строка 45 · function

```
const UContentBundleDescriptor * FContentBundleClient::GetDescriptor() const
```

Возвращает результат ContentBundleDescriptor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает ContentBundleDescriptor.Get()
```

<a id="sym-1390180"></a>

## FContentBundleClient::RequestContentInjection

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleClient.h, строка 47 · prototype

```
void FContentBundleClient::RequestContentInjection()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361383)

<a id="sym-1390181"></a>

## FContentBundleClient::RequestRemoveContent

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleClient.h, строка 48 · prototype

```
void FContentBundleClient::RequestRemoveContent()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361384)

<a id="sym-1390182"></a>

## FContentBundleClient::RequestUnregister

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleClient.h, строка 50 · prototype

```
void FContentBundleClient::RequestUnregister()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361385)

<a id="sym-1390183"></a>

## FContentBundleClient::GetState

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleClient.h, строка 52 · function

```
EContentBundleClientState FContentBundleClient::GetState() const
```

AST · строки 52–52

```
52 Возвращает State
```

<a id="sym-1390184"></a>

## FContentBundleClient::GetDisplayName

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleClient.h, строка 54 · function

```
FString const & FContentBundleClient::GetDisplayName() const
```

Границы Ctags · строки 54–54

```
54 Возвращает DisplayName
```

<a id="sym-1390185"></a>

## FContentBundleClient::ShouldInjectContent

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleClient.h, строка 56 · prototype

```
bool FContentBundleClient::ShouldInjectContent(UWorld * World) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361386)

<a id="sym-1390186"></a>

## FContentBundleClient::ShouldRemoveContent

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleClient.h, строка 57 · prototype

```
bool FContentBundleClient::ShouldRemoveContent(UWorld * World) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361387)

<a id="sym-1390187"></a>

## FContentBundleClient::DoOnContentRegisteredInWorld

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleClient.h, строка 60 · function

```
void FContentBundleClient::DoOnContentRegisteredInWorld(UWorld * InjectedWorld)
```

Границы Ctags · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1390188"></a>

## FContentBundleClient::DoOnContentInjectedInWorld

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleClient.h, строка 61 · function

```
void FContentBundleClient::DoOnContentInjectedInWorld(EContentBundleStatus InjectionStatus,UWorld * InjectedWorld)
```

Границы Ctags · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1390189"></a>

## FContentBundleClient::DoOnContentRemovedFromWorld

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleClient.h, строка 62 · function

```
void FContentBundleClient::DoOnContentRemovedFromWorld(UWorld * InjectedWorld)
```

Границы Ctags · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1390190"></a>

## FContentBundleClient::DoOnClientToUnregister

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleClient.h, строка 64 · function

```
void FContentBundleClient::DoOnClientToUnregister()
```

Границы Ctags · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1390191"></a>

## FContentBundleClient::HasContentToRemove

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleClient.h, строка 67 · prototype

```
bool FContentBundleClient::HasContentToRemove() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361393)

<a id="sym-1390192"></a>

## FContentBundleClient::OnContentRegisteredInWorld

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleClient.h, строка 69 · prototype

```
void FContentBundleClient::OnContentRegisteredInWorld(EContentBundleStatus ContentBundleStatus,UWorld * World)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361388)

<a id="sym-1390193"></a>

## FContentBundleClient::OnContentInjectedInWorld

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleClient.h, строка 70 · prototype

```
void FContentBundleClient::OnContentInjectedInWorld(EContentBundleStatus InjectionStatus,UWorld * InjectedWorld)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361389)

<a id="sym-1390194"></a>

## FContentBundleClient::OnContentRemovedFromWorld

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleClient.h, строка 71 · prototype

```
void FContentBundleClient::OnContentRemovedFromWorld(EContentBundleStatus RemovalStatus,UWorld * InjectedWorld)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361390)

<a id="sym-1390195"></a>

## FContentBundleClient::SetState

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleClient.h, строка 73 · prototype

```
void FContentBundleClient::SetState(EContentBundleClientState State)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361394)

<a id="sym-1390196"></a>

## FContentBundleClient::SetWorldContentState

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleClient.h, строка 74 · prototype

```
void FContentBundleClient::SetWorldContentState(UWorld * World,EWorldContentState State)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361391)

<a id="sym-1390197"></a>

## FContentBundleClient::GetWorldContentState

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleClient.h, строка 75 · prototype

```
EWorldContentState FContentBundleClient::GetWorldContentState(UWorld * World) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361392)

<a id="sym-1390198"></a>

## FContentBundleContainer::FContentBundleContainer

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 36 · prototype

```
FContentBundleContainer::FContentBundleContainer(UWorld * WorldToInjectIn)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361395)

<a id="sym-1390199"></a>

## FContentBundleContainer::~FContentBundleContainer

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 37 · prototype

```
FContentBundleContainer::~FContentBundleContainer()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361396)

<a id="sym-1390200"></a>

## FContentBundleContainer::GetInjectedWorld

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 39 · prototype

```
UWorld * FContentBundleContainer::GetInjectedWorld() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361397)

<a id="sym-1390201"></a>

## FContentBundleContainer::Initialize

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 41 · prototype

```
void FContentBundleContainer::Initialize()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361398)

<a id="sym-1390202"></a>

## FContentBundleContainer::Deinitialize

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 42 · prototype

```
void FContentBundleContainer::Deinitialize()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361399)

<a id="sym-1390203"></a>

## FContentBundleContainer::AddReferencedObjects

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 44 · prototype

```
void FContentBundleContainer::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361400)

<a id="sym-1390204"></a>

## FContentBundleContainer::GetNumContentBundles

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 46 · prototype

```
uint32 FContentBundleContainer::GetNumContentBundles() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361402)

<a id="sym-1390205"></a>

## FContentBundleContainer::GetGameContentBundles

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 48 · prototype

```
const TArray<TUniquePtr<FContentBundle>> & FContentBundleContainer::GetGameContentBundles() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361403)

<a id="sym-1390206"></a>

## FContentBundleContainer::GetGameContentBundles

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 49 · prototype

```
TArray<TUniquePtr<FContentBundle>> & FContentBundleContainer::GetGameContentBundles()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361404)

<a id="sym-1390207"></a>

## FContentBundleContainer::InjectContentBundle

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 51 · prototype

```
bool FContentBundleContainer::InjectContentBundle(FContentBundleClient & ContentBundleClient)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361418)

<a id="sym-1390208"></a>

## FContentBundleContainer::RemoveContentBundle

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 52 · prototype

```
bool FContentBundleContainer::RemoveContentBundle(FContentBundleClient & ContentBundleClient)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361420)

<a id="sym-1390209"></a>

## FContentBundleContainer::GetEditorContentBundle

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 55 · prototype

```
TSharedPtr<FContentBundleEditor> FContentBundleContainer::GetEditorContentBundle(const UContentBundleDescriptor * Descriptor) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361405)

<a id="sym-1390210"></a>

## FContentBundleContainer::GetEditorContentBundle

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 56 · prototype

```
TSharedPtr<FContentBundleEditor> FContentBundleContainer::GetEditorContentBundle(const FGuid & ContentBundleGuid) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361406)

<a id="sym-1390211"></a>

## FContentBundleContainer::GetEditorContentBundles

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 58 · prototype

```
const TArray<TSharedPtr<FContentBundleEditor>> & FContentBundleContainer::GetEditorContentBundles() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361407)

<a id="sym-1390212"></a>

## FContentBundleContainer::GetEditorContentBundles

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 59 · prototype

```
TArray<TSharedPtr<FContentBundleEditor>> & FContentBundleContainer::GetEditorContentBundles()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361408)

<a id="sym-1390213"></a>

## FContentBundleContainer::UseEditorContentBundle

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 61 · prototype

```
bool FContentBundleContainer::UseEditorContentBundle() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361409)

<a id="sym-1390214"></a>

## FContentBundleContainer::ForEachContentBundle

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 64 · prototype

```
void FContentBundleContainer::ForEachContentBundle(TFunctionRef<void (FContentBundleBase *)> Func) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361410)

<a id="sym-1390215"></a>

## FContentBundleContainer::ForEachContentBundleBreakable

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 65 · prototype

```
void FContentBundleContainer::ForEachContentBundleBreakable(TFunctionRef<bool (FContentBundleBase *)> Func) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361411)

<a id="sym-1390216"></a>

## FContentBundleContainer::GetContentBundle

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 68 · prototype

```
FContentBundleBase * FContentBundleContainer::GetContentBundle(const FContentBundleClient & ContentBundleClient)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361412)

<a id="sym-1390217"></a>

## FContentBundleContainer::RegisterContentBundleClientEvents

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 70 · prototype

```
void FContentBundleContainer::RegisterContentBundleClientEvents()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361426)

<a id="sym-1390218"></a>

## FContentBundleContainer::UnregisterContentBundleClientEvents

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 71 · prototype

```
void FContentBundleContainer::UnregisterContentBundleClientEvents()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361427)

<a id="sym-1390219"></a>

## FContentBundleContainer::OnContentBundleClientRegistered

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 73 · prototype

```
void FContentBundleContainer::OnContentBundleClientRegistered(TSharedPtr<FContentBundleClient> & ContentBundleClient)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361422)

<a id="sym-1390220"></a>

## FContentBundleContainer::OnContentBundleClientUnregistered

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 74 · prototype

```
void FContentBundleContainer::OnContentBundleClientUnregistered(FContentBundleClient & ContentBundleClient)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361423)

<a id="sym-1390221"></a>

## FContentBundleContainer::OnContentBundleClientContentInjectionRequested

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 75 · prototype

```
void FContentBundleContainer::OnContentBundleClientContentInjectionRequested(FContentBundleClient & ContentBundleClient)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361424)

<a id="sym-1390222"></a>

## FContentBundleContainer::OnContentBundleClientContentRemovalRequested

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 76 · prototype

```
void FContentBundleContainer::OnContentBundleClientContentRemovalRequested(FContentBundleClient & ContentBundleClient)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361425)

<a id="sym-1390223"></a>

## FContentBundleContainer::InitializeContentBundle

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 78 · prototype

```
FContentBundleBase & FContentBundleContainer::InitializeContentBundle(TSharedPtr<FContentBundleClient> & ContentBundleClient)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361414)

<a id="sym-1390224"></a>

## FContentBundleContainer::DeinitializeContentBundle

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 79 · prototype

```
void FContentBundleContainer::DeinitializeContentBundle(FContentBundleBase & ContentBundle)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361415)

<a id="sym-1390225"></a>

## FContentBundleContainer::InitializeContentBundlesForegisteredClients

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 81 · prototype

```
void FContentBundleContainer::InitializeContentBundlesForegisteredClients()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361428)

<a id="sym-1390226"></a>

## FContentBundleContainer::DeinitializeContentBundles

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 82 · prototype

```
void FContentBundleContainer::DeinitializeContentBundles()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361429)

<a id="sym-1390227"></a>

## FContentBundleContainer::InjectContentBundle

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 84 · prototype

```
bool FContentBundleContainer::InjectContentBundle(FContentBundleBase & ContentBundle)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361419)

<a id="sym-1390228"></a>

## FContentBundleContainer::RemoveContentBundle

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 85 · prototype

```
bool FContentBundleContainer::RemoveContentBundle(FContentBundleBase & ContentBundle)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361421)

<a id="sym-1390229"></a>

## FContentBundleContainer::OnPreGenerateStreaming

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 88 · prototype

```
void FContentBundleContainer::OnPreGenerateStreaming(TArray<FString> * OutPackageToGenerate)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361431)

<a id="sym-1390230"></a>

## FContentBundleContainer::OnBeginCook

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 89 · prototype

```
void FContentBundleContainer::OnBeginCook(IWorldPartitionCookPackageContext & CookContext)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361432)

<a id="sym-1390231"></a>

## FContentBundleContainer::OnEndCook

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleContainer.h, строка 90 · prototype

```
void FContentBundleContainer::OnEndCook(IWorldPartitionCookPackageContext & CookContext)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361433)

<a id="sym-1390232"></a>

## UContentBundleDescriptor::GetDisplayName

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleDescriptor.h, строка 20 · function

```
const FString & UContentBundleDescriptor::GetDisplayName() const
```

Границы Ctags · строки 20–20

```
20 Возвращает DisplayName
```

<a id="sym-1390233"></a>

## UContentBundleDescriptor::GetDebugColor

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleDescriptor.h, строка 21 · function

```
const FColor & UContentBundleDescriptor::GetDebugColor() const
```

Границы Ctags · строки 21–21

```
21 Возвращает DebugColor
```

<a id="sym-1390234"></a>

## UContentBundleDescriptor::GetPackageRoot

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleDescriptor.h, строка 22 · prototype

```
FString UContentBundleDescriptor::GetPackageRoot() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361435)

<a id="sym-1390235"></a>

## UContentBundleDescriptor::GetGuid

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleDescriptor.h, строка 23 · function

```
const FGuid & UContentBundleDescriptor::GetGuid() const
```

Границы Ctags · строки 23–23

```
23 Возвращает Guid
```

<a id="sym-1390236"></a>

## UContentBundleDescriptor::InitializeObject

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleDescriptor.h, строка 26 · prototype

```
void UContentBundleDescriptor::InitializeObject(const FString & InContentBundleName)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361438)

<a id="sym-1390237"></a>

## UContentBundleDescriptor::PostLoad

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleDescriptor.h, строка 29 · prototype

```
void UContentBundleDescriptor::PostLoad()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361439)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1390238"></a>

## UContentBundleDescriptor::PostDuplicate

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleDescriptor.h, строка 30 · prototype

```
void UContentBundleDescriptor::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361440)

<a id="sym-1390239"></a>

## UContentBundleDescriptor::IsValid

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleDescriptor.h, строка 34 · prototype

```
bool UContentBundleDescriptor::IsValid() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361436)

<a id="sym-1390240"></a>

## UContentBundleDescriptor::GetContentBundleCompactString

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleDescriptor.h, строка 37 · prototype

```
FString UContentBundleDescriptor::GetContentBundleCompactString(const FGuid & InContentBundleID)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361437)

Комментарий исходника

```
Helper method that returns a compact string for a given content bundle ID
```

<a id="sym-1390241"></a>

## UContentBundleDescriptor::InitDebugColor

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleDescriptor.h, строка 40 · prototype

```
void UContentBundleDescriptor::InitDebugColor()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361441)

<a id="sym-1390242"></a>

## FContentBundleEditor::FContentBundleEditor

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 31 · prototype

```
FContentBundleEditor::FContentBundleEditor(TSharedPtr<FContentBundleClient> & InClient,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361442)

<a id="sym-1390243"></a>

## FContentBundleEditor::~FContentBundleEditor

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 32 · prototype

```
FContentBundleEditor::~FContentBundleEditor()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361443)

<a id="sym-1390244"></a>

## FContentBundleEditor::AddReferencedObjects

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 35 · prototype

```
void FContentBundleEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361463)

Комментарий исходника

```
~ Begin IContentBundle Interface
```

<a id="sym-1390245"></a>

## FContentBundleEditor::IsValid

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 36 · prototype

```
bool FContentBundleEditor::IsValid() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361450)

<a id="sym-1390246"></a>

## FContentBundleEditor::HasContent

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 37 · prototype

```
bool FContentBundleEditor::HasContent() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361451)

<a id="sym-1390247"></a>

## FContentBundleEditor::GetTreeItemID

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 40 · function

```
const FGuid & FContentBundleEditor::GetTreeItemID() const
```

Границы Ctags · строки 40–40

```
40 Возвращает TreeItemID
```

<a id="sym-1390248"></a>

## FContentBundleEditor::StartEditing

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 42 · prototype

```
void FContentBundleEditor::StartEditing()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361460)

<a id="sym-1390249"></a>

## FContentBundleEditor::StopEditing

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 43 · prototype

```
void FContentBundleEditor::StopEditing()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361461)

<a id="sym-1390250"></a>

## FContentBundleEditor::IsBeingEdited

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 44 · function

```
bool FContentBundleEditor::IsBeingEdited() const
```

AST · строки 44–44

```
44 Возвращает bIsBeingEdited
```

<a id="sym-1390251"></a>

## FContentBundleEditor::InjectBaseContent

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 46 · prototype

```
void FContentBundleEditor::InjectBaseContent()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361462)

<a id="sym-1390252"></a>

## FContentBundleEditor::AddActor

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 48 · prototype

```
bool FContentBundleEditor::AddActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361452)

<a id="sym-1390253"></a>

## FContentBundleEditor::ContainsActor

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 49 · prototype

```
bool FContentBundleEditor::ContainsActor(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361453)

<a id="sym-1390254"></a>

## FContentBundleEditor::GetActors

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 50 · prototype

```
bool FContentBundleEditor::GetActors(TArray<AActor * > & Actors)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361454)

<a id="sym-1390255"></a>

## FContentBundleEditor::HasUserPlacedActors

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 51 · prototype

```
bool FContentBundleEditor::HasUserPlacedActors() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361455)

<a id="sym-1390256"></a>

## FContentBundleEditor::GetActorCount

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 52 · prototype

```
uint32 FContentBundleEditor::GetActorCount() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361456)

<a id="sym-1390257"></a>

## FContentBundleEditor::GetUnsavedActorAcount

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 53 · prototype

```
uint32 FContentBundleEditor::GetUnsavedActorAcount() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361457)

<a id="sym-1390258"></a>

## FContentBundleEditor::ReferenceAllActors

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 55 · prototype

```
void FContentBundleEditor::ReferenceAllActors()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361458)

<a id="sym-1390259"></a>

## FContentBundleEditor::UnreferenceAllActors

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 56 · prototype

```
void FContentBundleEditor::UnreferenceAllActors()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361459)

<a id="sym-1390260"></a>

## FContentBundleEditor::GetActorDescContainer

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 59 · function

```
TWeakObjectPtr<UActorDescContainer> FContentBundleEditor::GetActorDescContainer() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 59–59

```
59 Возвращает nullptr
```

<a id="sym-1390261"></a>

## FContentBundleEditor::GetActorDescContainerInstance

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 61 · function

```
const TWeakObjectPtr<UActorDescContainerInstance> FContentBundleEditor::GetActorDescContainerInstance() const
```

AST · строки 61–61

```
61 Возвращает ActorDescContainerInstance
```

<a id="sym-1390262"></a>

## FContentBundleEditor::GenerateStreaming

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 64 · prototype

```
void FContentBundleEditor::GenerateStreaming(TArray<FString> * OutPackageToGenerate,bool bIsPIE)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361464)

<a id="sym-1390263"></a>

## FContentBundleEditor::GetStreamingObject

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 66 · function

```
URuntimeHashExternalStreamingObjectBase * FContentBundleEditor::GetStreamingObject() const
```

AST · строки 66–66

```
66 Возвращает ExternalStreamingObject
```

<a id="sym-1390264"></a>

## FContentBundleEditor::OnBeginCook

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 69 · prototype

```
void FContentBundleEditor::OnBeginCook(IWorldPartitionCookPackageContext & CookContext)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361466)

Комментарий исходника

```
Cooking
```

<a id="sym-1390265"></a>

## FContentBundleEditor::OnEndCook

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 70 · prototype

```
void FContentBundleEditor::OnEndCook(IWorldPartitionCookPackageContext & CookContext)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361467)

<a id="sym-1390266"></a>

## FContentBundleEditor::HasCookedContent

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 71 · function

```
bool FContentBundleEditor::HasCookedContent() const
```

Результат определяет оператор != для левого операнда ExternalStreamingObject и правого операнда nullptr.

AST · строки 71–71

```
71 Возвращает ExternalStreamingObject != nullptr
```

<a id="sym-1390267"></a>

## FContentBundleEditor::GatherPackagesToCook

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 73 · prototype

```
bool FContentBundleEditor::GatherPackagesToCook(class IWorldPartitionCookPackageContext & CookContext)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361468)

Комментарий исходника

```
~Begin IWorldPartitionCookPackageGenerator
```

<a id="sym-1390268"></a>

## FContentBundleEditor::PopulateGeneratorPackageForCook

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 74 · prototype

```
bool FContentBundleEditor::PopulateGeneratorPackageForCook(class IWorldPartitionCookPackageContext & CookContext,const TArray<FWorldPartitionCookPackage * > & PackagesToCook,TArray<UPackage * > & OutModifiedPackages)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361470)

<a id="sym-1390269"></a>

## FContentBundleEditor::PopulateGeneratedPackageForCook

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 75 · prototype

```
bool FContentBundleEditor::PopulateGeneratedPackageForCook(class IWorldPartitionCookPackageContext & CookContext,const FWorldPartitionCookPackage & PackageToCook,TArray<UPackage * > & OutModifiedPackages)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361471)

<a id="sym-1390270"></a>

## FContentBundleEditor::GetCellForPackage

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 76 · prototype

```
UWorldPartitionRuntimeCell * FContentBundleEditor::GetCellForPackage(const FWorldPartitionCookPackage & PackageToCook) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361472)

<a id="sym-1390271"></a>

## FContentBundleEditor::DoInitialize

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 81 · prototype

```
void FContentBundleEditor::DoInitialize()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361444)

Комментарий исходника

```
~ Begin IContentBundle Interface
```

<a id="sym-1390272"></a>

## FContentBundleEditor::DoUninitialize

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 82 · prototype

```
void FContentBundleEditor::DoUninitialize()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361445)

<a id="sym-1390273"></a>

## FContentBundleEditor::DoInjectContent

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 83 · prototype

```
void FContentBundleEditor::DoInjectContent()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361446)

<a id="sym-1390274"></a>

## FContentBundleEditor::DoRemoveContent

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 84 · prototype

```
void FContentBundleEditor::DoRemoveContent()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361449)

<a id="sym-1390275"></a>

## FContentBundleEditor::OnUnsavedActorDeleted

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 88 · prototype

```
void FContentBundleEditor::OnUnsavedActorDeleted(AActor * Actor)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361480)

<a id="sym-1390276"></a>

## FContentBundleEditor::BroadcastChanged

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 90 · prototype

```
void FContentBundleEditor::BroadcastChanged()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361473)

<a id="sym-1390277"></a>

## FContentBundleEditor::CreateActorPackage

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 91 · prototype

```
UPackage * FContentBundleEditor::CreateActorPackage(const FName & ActorName) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361474)

<a id="sym-1390278"></a>

## FContentBundleEditor::BuildWorlDataLayersName

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 92 · prototype

```
FName FContentBundleEditor::BuildWorlDataLayersName() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361475)

<a id="sym-1390279"></a>

## FContentBundleEditor::RegisterDelegates

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 94 · prototype

```
void FContentBundleEditor::RegisterDelegates()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361476)

<a id="sym-1390280"></a>

## FContentBundleEditor::UnregisterDelegates

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 95 · prototype

```
void FContentBundleEditor::UnregisterDelegates()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361477)

<a id="sym-1390281"></a>

## FContentBundleEditor::OnActorDescInstanceAdded

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 97 · prototype

```
void FContentBundleEditor::OnActorDescInstanceAdded(FWorldPartitionActorDescInstance * ActorDesc)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361478)

<a id="sym-1390282"></a>

## FContentBundleEditor::OnActorDescInstanceRemoved

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 98 · prototype

```
void FContentBundleEditor::OnActorDescInstanceRemoved(FWorldPartitionActorDescInstance * ActorDesc)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361479)

<a id="sym-1390283"></a>

## UContentBundleUnsavedActorMonitor::~UContentBundleUnsavedActorMonitor

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 125 · prototype

```
UContentBundleUnsavedActorMonitor::~UContentBundleUnsavedActorMonitor()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361481)

<a id="sym-1390284"></a>

## UContentBundleUnsavedActorMonitor::Initialize

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 128 · prototype

```
void UContentBundleUnsavedActorMonitor::Initialize(FContentBundleEditor & InContentBundleEditor)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361482)

<a id="sym-1390285"></a>

## UContentBundleUnsavedActorMonitor::Uninitialize

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 129 · prototype

```
void UContentBundleUnsavedActorMonitor::Uninitialize()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361485)

<a id="sym-1390286"></a>

## UContentBundleUnsavedActorMonitor::StartListenOnActorEvents

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 131 · prototype

```
void UContentBundleUnsavedActorMonitor::StartListenOnActorEvents()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361483)

<a id="sym-1390287"></a>

## UContentBundleUnsavedActorMonitor::StopListeningOnActorEvents

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 132 · prototype

```
void UContentBundleUnsavedActorMonitor::StopListeningOnActorEvents()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361484)

<a id="sym-1390288"></a>

## UContentBundleUnsavedActorMonitor::MonitorActor

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 134 · prototype

```
void UContentBundleUnsavedActorMonitor::MonitorActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361486)

<a id="sym-1390289"></a>

## UContentBundleUnsavedActorMonitor::StopMonitoringActor

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 135 · prototype

```
bool UContentBundleUnsavedActorMonitor::StopMonitoringActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361487)

<a id="sym-1390290"></a>

## UContentBundleUnsavedActorMonitor::GetActorCount

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 137 · function

```
uint32 UContentBundleUnsavedActorMonitor::GetActorCount() const
```

Возвращает результат UnsavedActors.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает UnsavedActors.Num()
```

<a id="sym-1390291"></a>

## UContentBundleUnsavedActorMonitor::IsMonitoringActors

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 139 · function

```
bool UContentBundleUnsavedActorMonitor::IsMonitoringActors() const
```

AST · строки 139–139

```
139 Возвращает !UnsavedActors.IsEmpty()
```

<a id="sym-1390292"></a>

## UContentBundleUnsavedActorMonitor::IsMonitoring

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 140 · prototype

```
bool UContentBundleUnsavedActorMonitor::IsMonitoring(const AActor * Actor) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361488)

<a id="sym-1390293"></a>

## UContentBundleUnsavedActorMonitor::GetUnsavedActors

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 142 · function

```
const TArray<TWeakObjectPtr<AActor>> & UContentBundleUnsavedActorMonitor::GetUnsavedActors() const
```

Границы Ctags · строки 142–142

```
142 Возвращает UnsavedActors
```

<a id="sym-1390294"></a>

## UContentBundleUnsavedActorMonitor::OnActorDeleted

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditor.h, строка 147 · prototype

```
void UContentBundleUnsavedActorMonitor::OnActorDeleted(AActor * InActor)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361489)

<a id="sym-1390295"></a>

## IContentBundleEditorSubsystemInterface::Get

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystemInterface.h, строка 12 · function

```
IContentBundleEditorSubsystemInterface * IContentBundleEditorSubsystemInterface::Get()
```

AST · строки 12–12

```
12 Возвращает Instance
```

<a id="sym-1390296"></a>

## IContentBundleEditorSubsystemInterface::~IContentBundleEditorSubsystemInterface

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystemInterface.h, строка 14 · prototype

```
IContentBundleEditorSubsystemInterface::~IContentBundleEditorSubsystemInterface()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1390297"></a>

## IContentBundleEditorSubsystemInterface::NotifyContentBundleAdded

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystemInterface.h, строка 16 · prototype

```
void IContentBundleEditorSubsystemInterface::NotifyContentBundleAdded(const FContentBundleEditor * ContentBundle)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390298"></a>

## IContentBundleEditorSubsystemInterface::NotifyContentBundleRemoved

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystemInterface.h, строка 17 · prototype

```
void IContentBundleEditorSubsystemInterface::NotifyContentBundleRemoved(const FContentBundleEditor * ContentBundle)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390299"></a>

## IContentBundleEditorSubsystemInterface::NotifyContentBundleInjectedContent

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystemInterface.h, строка 18 · prototype

```
void IContentBundleEditorSubsystemInterface::NotifyContentBundleInjectedContent(const FContentBundleEditor * ContentBundle)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390300"></a>

## IContentBundleEditorSubsystemInterface::NotifyContentBundleRemovedContent

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystemInterface.h, строка 19 · prototype

```
void IContentBundleEditorSubsystemInterface::NotifyContentBundleRemovedContent(const FContentBundleEditor * ContentBundle)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390301"></a>

## IContentBundleEditorSubsystemInterface::NotifyContentBundleChanged

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystemInterface.h, строка 20 · prototype

```
void IContentBundleEditorSubsystemInterface::NotifyContentBundleChanged(const FContentBundleEditor * ContentBundle)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390302"></a>

## IContentBundleEditorSubsystemInterface::GetEditorContentBundle

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystemInterface.h, строка 22 · prototype

```
TSharedPtr<FContentBundleEditor> IContentBundleEditorSubsystemInterface::GetEditorContentBundle(const FGuid & ContentBundleGuid) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390303"></a>

## IContentBundleEditorSubsystemInterface::IsEditingContentBundle

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystemInterface.h, строка 24 · prototype

```
bool IContentBundleEditorSubsystemInterface::IsEditingContentBundle() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390304"></a>

## IContentBundleEditorSubsystemInterface::ActivateContentBundleEditing

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystemInterface.h, строка 25 · prototype

```
bool IContentBundleEditorSubsystemInterface::ActivateContentBundleEditing(TSharedPtr<FContentBundleEditor> & ContentBundleEditor) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390305"></a>

## IContentBundleEditorSubsystemInterface::DeactivateContentBundleEditing

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystemInterface.h, строка 26 · prototype

```
bool IContentBundleEditorSubsystemInterface::DeactivateContentBundleEditing(TSharedPtr<FContentBundleEditor> & ContentBundleEditor) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390306"></a>

## IContentBundleEditorSubsystemInterface::DeactivateCurrentContentBundleEditing

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystemInterface.h, строка 27 · prototype

```
bool IContentBundleEditorSubsystemInterface::DeactivateCurrentContentBundleEditing() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390307"></a>

## IContentBundleEditorSubsystemInterface::PushContentBundleEditing

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystemInterface.h, строка 28 · function

```
void IContentBundleEditorSubsystemInterface::PushContentBundleEditing()
```

Передаёт управление PushContentBundleEditing с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 28–28

```
28 Вызывает PushContentBundleEditing(false)
```

<a id="sym-1390308"></a>

## IContentBundleEditorSubsystemInterface::PushContentBundleEditing

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystemInterface.h, строка 29 · prototype

```
void IContentBundleEditorSubsystemInterface::PushContentBundleEditing(bool bDuplicateContext)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390309"></a>

## IContentBundleEditorSubsystemInterface::PopContentBundleEditing

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystemInterface.h, строка 30 · prototype

```
void IContentBundleEditorSubsystemInterface::PopContentBundleEditing()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390310"></a>

## IContentBundleEditorSubsystemInterface::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystemInterface.h, строка 32 · prototype

```
IContentBundleEditorSubsystemInterface::DECLARE_EVENT_OneParam(UContentBundleEditorSubsystem,FOnContentBundleAdded,const FContentBundleEditor *)
```

Явное объявление · строки 32–32

```
Объявляет событие. Аргументы объявления — (UContentBundleEditorSubsystem,FOnContentBundleAdded,const FContentBundleEditor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1390311"></a>

## IContentBundleEditorSubsystemInterface::OnContentBundleAdded

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystemInterface.h, строка 33 · function

```
FOnContentBundleAdded & IContentBundleEditorSubsystemInterface::OnContentBundleAdded()
```

Границы Ctags · строки 33–33

```
33 Возвращает ContentBundleAdded
```

<a id="sym-1390312"></a>

## IContentBundleEditorSubsystemInterface::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystemInterface.h, строка 35 · prototype

```
IContentBundleEditorSubsystemInterface::DECLARE_EVENT_OneParam(UContentBundleEditorSubsystem,FOnContentBundleRemoved,const FContentBundleEditor *)
```

Явное объявление · строки 35–35

```
Объявляет событие. Аргументы объявления — (UContentBundleEditorSubsystem,FOnContentBundleRemoved,const FContentBundleEditor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1390313"></a>

## IContentBundleEditorSubsystemInterface::OnContentBundleRemoved

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystemInterface.h, строка 36 · function

```
FOnContentBundleRemoved & IContentBundleEditorSubsystemInterface::OnContentBundleRemoved()
```

Границы Ctags · строки 36–36

```
36 Возвращает ContentBundleRemoved
```

<a id="sym-1390314"></a>

## IContentBundleEditorSubsystemInterface::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystemInterface.h, строка 38 · prototype

```
IContentBundleEditorSubsystemInterface::DECLARE_EVENT_OneParam(UContentBundleEditorSubsystem,FOnContentBundleRemovedContent,const FContentBundleEditor *)
```

Явное объявление · строки 38–38

```
Объявляет событие. Аргументы объявления — (UContentBundleEditorSubsystem,FOnContentBundleRemovedContent,const FContentBundleEditor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1390315"></a>

## IContentBundleEditorSubsystemInterface::OnContentBundleRemovedContent

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystemInterface.h, строка 39 · function

```
FOnContentBundleRemovedContent & IContentBundleEditorSubsystemInterface::OnContentBundleRemovedContent()
```

Границы Ctags · строки 39–39

```
39 Возвращает ContentBundleRemovedContent
```

<a id="sym-1390316"></a>

## IContentBundleEditorSubsystemInterface::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystemInterface.h, строка 41 · prototype

```
IContentBundleEditorSubsystemInterface::DECLARE_EVENT_OneParam(UContentBundleEditorSubsystem,FOnContentBundleChanged,const FContentBundleEditor *)
```

Явное объявление · строки 41–41

```
Объявляет событие. Аргументы объявления — (UContentBundleEditorSubsystem,FOnContentBundleChanged,const FContentBundleEditor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1390317"></a>

## IContentBundleEditorSubsystemInterface::OnContentBundleChanged

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystemInterface.h, строка 42 · function

```
FOnContentBundleChanged & IContentBundleEditorSubsystemInterface::OnContentBundleChanged()
```

Границы Ctags · строки 42–42

```
42 Возвращает ContentBundleChanged
```

<a id="sym-1390318"></a>

## IContentBundleEditorSubsystemInterface::SetInstance

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystemInterface.h, строка 45 · prototype

```
void IContentBundleEditorSubsystemInterface::SetInstance(IContentBundleEditorSubsystemInterface * InInstance)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361490)

<a id="sym-1390319"></a>

## UContentBundleEngineSubsystem::Initialize

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.h, строка 23 · prototype

```
void UContentBundleEngineSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361491)

<a id="sym-1390320"></a>

## UContentBundleEngineSubsystem::Deinitialize

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.h, строка 24 · prototype

```
void UContentBundleEngineSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361492)

<a id="sym-1390321"></a>

## UContentBundleEngineSubsystem::RegisterContentBundle

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.h, строка 26 · prototype

```
TSharedPtr<FContentBundleClient> UContentBundleEngineSubsystem::RegisterContentBundle(const UContentBundleDescriptor * Descriptor,const FString & ClientDisplayName)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361493)

<a id="sym-1390322"></a>

## UContentBundleEngineSubsystem::UnregisterContentBundle

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.h, строка 27 · prototype

```
void UContentBundleEngineSubsystem::UnregisterContentBundle(FContentBundleClient & Client)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361494)

<a id="sym-1390323"></a>

## UContentBundleEngineSubsystem::RequestContentInjection

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.h, строка 29 · prototype

```
void UContentBundleEngineSubsystem::RequestContentInjection(FContentBundleClient & Client)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361496)

<a id="sym-1390324"></a>

## UContentBundleEngineSubsystem::RequestContentRemoval

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.h, строка 30 · prototype

```
void UContentBundleEngineSubsystem::RequestContentRemoval(FContentBundleClient & Client)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361497)

<a id="sym-1390325"></a>

## UContentBundleEngineSubsystem::GetContentBundleDescriptor

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.h, строка 32 · prototype

```
const UContentBundleDescriptor * UContentBundleEngineSubsystem::GetContentBundleDescriptor(const FGuid & ContentBundleGuid) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361498)

<a id="sym-1390326"></a>

## UContentBundleEngineSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.h, строка 34 · prototype

```
UContentBundleEngineSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam(FContentBundleRegisterDelegate,TSharedPtr<FContentBundleClient> &)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FContentBundleRegisterDelegate,TSharedPtr<FContentBundleClient> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1390327"></a>

## UContentBundleEngineSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.h, строка 37 · prototype

```
UContentBundleEngineSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam(FContentBundleEventDelegate,FContentBundleClient &)
```

Явное объявление · строки 37–37

```
Объявляет многоадресный делегат. Аргументы объявления — (FContentBundleEventDelegate,FContentBundleClient &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1390328"></a>

## UContentBundleEngineSubsystem::GetContentBundleClients

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.h, строка 42 · function

```
TArrayView<TSharedPtr<FContentBundleClient>> UContentBundleEngineSubsystem::GetContentBundleClients()
```

Возвращает результат MakeArrayView с аргументами ContentBundleClients. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает MakeArrayView(ContentBundleClients)
```

<a id="sym-1390329"></a>

## UContentBundleEngineSubsystem::Get

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.h, строка 44 · prototype

```
UContentBundleEngineSubsystem * UContentBundleEngineSubsystem::Get()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361499)

<a id="sym-1390330"></a>

## UContentBundleEngineSubsystem::SetEditingContentBundleGuid

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.h, строка 47 · function

```
void UContentBundleEngineSubsystem::SetEditingContentBundleGuid(FGuid InGuid)
```

Выполняет присваивание EditingContentBundleGuid из InGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–47

```
47 Записывает в EditingContentBundleGuid значение InGuid
```

<a id="sym-1390331"></a>

## UContentBundleEngineSubsystem::GetEditingContentBundleGuid

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.h, строка 48 · function

```
FGuid UContentBundleEngineSubsystem::GetEditingContentBundleGuid()
```

AST · строки 48–48

```
48 Возвращает EditingContentBundleGuid
```

<a id="sym-1390332"></a>

## UContentBundleEngineSubsystem::OnPreWorldInitialization

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.h, строка 51 · prototype

```
void UContentBundleEngineSubsystem::OnPreWorldInitialization(UWorld * World,const UWorld::InitializationValues IVS)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361503)

<a id="sym-1390333"></a>

## UContentBundleEngineSubsystem::OnWorldPostCleanup

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.h, строка 52 · prototype

```
void UContentBundleEngineSubsystem::OnWorldPostCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361504)

<a id="sym-1390334"></a>

## UContentBundleEngineSubsystem::FindRegisteredClient

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.h, строка 54 · prototype

```
TSharedPtr<FContentBundleClient> * UContentBundleEngineSubsystem::FindRegisteredClient(const UContentBundleDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361500)

<a id="sym-1390335"></a>

## UContentBundleEngineSubsystem::FindRegisteredClient

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleEngineSubsystem.h, строка 55 · prototype

```
TSharedPtr<FContentBundleClient> * UContentBundleEngineSubsystem::FindRegisteredClient(FContentBundleClient & InClient)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361502)

<a id="sym-1390336"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleLog.h, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogContentBundle,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1390337"></a>

## ContentBundle::Log::MakeDebugInfoString

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleLog.h, строка 18 · prototype

```
FString ContentBundle::Log::MakeDebugInfoString(const FContentBundleBase & ContentBundle)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361509)

<a id="sym-1390338"></a>

## ContentBundle::Log::MakeDebugInfoString

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleLog.h, строка 19 · prototype

```
FString ContentBundle::Log::MakeDebugInfoString(const FContentBundleClient & ContentBundleClient)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361510)

<a id="sym-1390339"></a>

## ContentBundle::Log::MakeDebugInfoString

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleLog.h, строка 20 · prototype

```
FString ContentBundle::Log::MakeDebugInfoString(const FContentBundleContainer & ContentBundleContainer)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361511)

<a id="sym-1390340"></a>

## ContentBundle::Log::MakeDebugInfoString

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleLog.h, строка 21 · prototype

```
FString ContentBundle::Log::MakeDebugInfoString(const FContentBundleClient & ContentBundleClient,UWorld * World)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361512)

<a id="sym-1390341"></a>

## ContentBundlePaths::GetContentBundleFolder

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundlePaths.h, строка 16 · function

```
FStringView ContentBundlePaths::GetContentBundleFolder()
```

AST · строки 16–16

```
16 Возвращает ContentBundleFolder
```

<a id="sym-1390342"></a>

## ContentBundlePaths::GetContentBundleFolderName

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundlePaths.h, строка 19 · function

```
FStringView ContentBundlePaths::GetContentBundleFolderName()
```

AST · строки 19–23

```
22 Возвращает FStringView(&GetContentBundleFolder()[1], GetContentBundleFolder().Len() - 2)
```

<a id="sym-1390343"></a>

## ContentBundlePaths::GetGeneratedFolder

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundlePaths.h, строка 26 · function

```
FStringView ContentBundlePaths::GetGeneratedFolder()
```

AST · строки 26–26

```
26 Возвращает GeneratedFolder
```

<a id="sym-1390344"></a>

## ContentBundlePaths::GetGeneratedFolderName

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundlePaths.h, строка 29 · function

```
FStringView ContentBundlePaths::GetGeneratedFolderName()
```

AST · строки 29–33

```
32 Возвращает FStringView(&GetGeneratedFolder()[1], GetGeneratedFolder().Len() - 2)
```

<a id="sym-1390345"></a>

## ContentBundlePaths::GetContentBundleGuidsAssetRegistryTag

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundlePaths.h, строка 35 · prototype

```
FName ContentBundlePaths::GetContentBundleGuidsAssetRegistryTag()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361513)

<a id="sym-1390346"></a>

## ContentBundlePaths::AddRegistryTags

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundlePaths.h, строка 36 · prototype

```
void ContentBundlePaths::AddRegistryTags(FAssetRegistryTagsContext Context,TArray<FGuid> & ContentBundleGuids)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361514)

<a id="sym-1390347"></a>

## ContentBundlePaths::ParseContentBundleGuids

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundlePaths.h, строка 37 · prototype

```
TArray<FGuid> ContentBundlePaths::ParseContentBundleGuids(const FString & GuidsStr)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361517)

<a id="sym-1390348"></a>

## ContentBundlePaths::ParseContentBundleGuids

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundlePaths.h, строка 38 · prototype

```
TArray<FGuid> ContentBundlePaths::ParseContentBundleGuids(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361516)

<a id="sym-1390349"></a>

## ContentBundlePaths::ForEachContentBundleLevelPackagePath

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundlePaths.h, строка 39 · prototype

```
void ContentBundlePaths::ForEachContentBundleLevelPackagePath(const FString & InLevelPackageName,TFunctionRef<void (const FString &)> Func)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361530)

<a id="sym-1390350"></a>

## ContentBundlePaths::GetCookedContentBundleLevelFolder

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundlePaths.h, строка 43 · prototype

```
FString ContentBundlePaths::GetCookedContentBundleLevelFolder(const FContentBundleBase & ContentBundle)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361518)

Комментарий исходника

```
Return value uses a reduced amount of character to avoid reaching character limit when cooking
return format is /{MountPoint}/CB/{ContentBundle_ShortUID}/{LevelPath}/{GeneratedFolder}/
```

<a id="sym-1390351"></a>

## ContentBundlePaths::GetRelativeLevelFolder

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundlePaths.h, строка 46 · prototype

```
FString ContentBundlePaths::GetRelativeLevelFolder(const FContentBundleBase & ContentBundle)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361519)

Комментарий исходника

```
return format is {LevelPath}
```

<a id="sym-1390352"></a>

## ContentBundlePaths::BuildContentBundleExternalActorPath

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundlePaths.h, строка 50 · prototype

```
bool ContentBundlePaths::BuildContentBundleExternalActorPath(const FString & InContenBundleMountPoint,const FGuid & InContentBundleGuid,FString & OutContentBundleRootPath)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361525)

Комментарий исходника

```
return format is /{MountPoint}/{ContentBundleFolder}/{ContentBundleUID}/
```

<a id="sym-1390353"></a>

## ContentBundlePaths::BuildContentBundleActorsRootPath

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundlePaths.h, строка 53 · prototype

```
bool ContentBundlePaths::BuildContentBundleActorsRootPath(const FString & InContenBundleMountPoint,const FGuid & InContentBundleGuid,FString & OutContainerPackagePath)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361526)

Комментарий исходника

```
return format is /{MountPoint}/{ExternalActorFolder}/{ContentBundleFolder}/{ContentBundleUID}
```

<a id="sym-1390354"></a>

## ContentBundlePaths::BuildActorDescContainerPackagePath

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundlePaths.h, строка 56 · prototype

```
bool ContentBundlePaths::BuildActorDescContainerPackagePath(const FString & InContenBundleMountPoint,const FGuid & InContentBundleGuid,const FString & InLevelPackagePath,FString & OutContainerPackagePath)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361527)

Комментарий исходника

```
return format is /{MountPoint}/{ContentBundleFolder}/{ContentBundleUID}/{LevelPath}/
```

<a id="sym-1390355"></a>

## ContentBundlePaths::GetRelativePath

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundlePaths.h, строка 60 · prototype

```
FStringView ContentBundlePaths::GetRelativePath(FStringView InContentBundlePath)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361528)

Комментарий исходника

```
InContentBundlePath format is : */{ContentBundleFolder}/{ContentBundleUID}/{RelativePath}
return format is {RelativePath}, empty otherwise
```

<a id="sym-1390356"></a>

## ContentBundlePaths::IsAContentBundlePath

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundlePaths.h, строка 63 · prototype

```
bool ContentBundlePaths::IsAContentBundlePath(FStringView InContentBundlePath)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361529)

Комментарий исходника

```
return true if InPackage follow format : */{ContentBundleFolder}/{ContentBundleUID}/*, false otherwise
```

<a id="sym-1390357"></a>

## ContentBundlePaths::MakeExternalActorPackagePath

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundlePaths.h, строка 66 · prototype

```
FString ContentBundlePaths::MakeExternalActorPackagePath(const FString & ContentBundleExternalActorFolder,const FString & ActorName)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361520)

Комментарий исходника

```
return an ExternalActor path following the format : /{MountPoint}/{ExternalActorFolder}/{ContentBundleFolder}/{ContentBundleUID}/{LevelPath}/{ExternalActorPackagePath}
```

<a id="sym-1390358"></a>

## ContentBundlePaths::IsAContentBundleExternalActorPackagePath

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundlePaths.h, строка 69 · prototype

```
bool ContentBundlePaths::IsAContentBundleExternalActorPackagePath(FStringView InPackagePath)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361521)

Комментарий исходника

```
return true if InPackage follow format : /{MountPoint}/{ExternalActorFolder}/{ContentBundleFolder}/{ContentBundleUID}/*, false otherwise
```

<a id="sym-1390359"></a>

## ContentBundlePaths::GetRelativeExternalActorPackagePath

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundlePaths.h, строка 73 · prototype

```
FStringView ContentBundlePaths::GetRelativeExternalActorPackagePath(FStringView InContentBundleExternalActorPackagePath)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361522)

Комментарий исходника

```
InContentBundleExternalActorPackagePath format is : /{MountPoint}/{ExternalActorFolder}/{ContentBundleFolder}/{ContentBundleUID}/{LevelPath}/{ExternalActorPackagePath}
return format is /{LevelPath}/{ExternalActorPackagePath}, empty otherwise
```

<a id="sym-1390360"></a>

## ContentBundlePaths::GetContentBundleGuidFromExternalActorPackagePath

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundlePaths.h, строка 77 · prototype

```
FGuid ContentBundlePaths::GetContentBundleGuidFromExternalActorPackagePath(FStringView InContentBundleExternalActorPackagePath)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361523)

Комментарий исходника

```
InContentBundleExternalActorPackagePath format is : /{MountPoint}/{ExternalActorFolder}/{ContentBundleFolder}/{ContentBundleUID}/{LevelPath}/{ExternalActorPackagePath}
return format is {ContentBundleUID}, 0 otherwise
```

<a id="sym-1390361"></a>

## ContentBundlePaths::GetActorPathRelativeToExternalActors

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundlePaths.h, строка 81 · prototype

```
FStringView ContentBundlePaths::GetActorPathRelativeToExternalActors(FStringView InContentBundleExternalActorPackagePath)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361524)

Комментарий исходника

```
InExternalActorPath format is : /{MountPoint}/{ExternalActorFolder}/{ContentBundleFolder}/{ContentBundleUID}/{LevelPath}/{ExternalActorPackagePath}
return format is /{ContentBundleFolder}/{ContentBundleUID}/{LevelPath}/{ExternalActorPackagePath}, empty otherwise
```

<a id="sym-1390362"></a>

## UContentBundleTypeFactory::CreateClient

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleTypeFactory.h, строка 19 · prototype

```
TSharedPtr<FContentBundleClient> UContentBundleTypeFactory::CreateClient(const UContentBundleDescriptor * Descriptor,const FString & ClientDisplayName)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361531)

<a id="sym-1390363"></a>

## UContentBundleManager::UContentBundleManager

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.h, строка 30 · prototype

```
UContentBundleManager::UContentBundleManager()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361532)

<a id="sym-1390364"></a>

## UContentBundleManager::Initialize

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.h, строка 32 · prototype

```
void UContentBundleManager::Initialize()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361533)

<a id="sym-1390365"></a>

## UContentBundleManager::Deinitialize

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.h, строка 33 · prototype

```
void UContentBundleManager::Deinitialize()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361534)

<a id="sym-1390366"></a>

## UContentBundleManager::CanInject

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.h, строка 35 · prototype

```
bool UContentBundleManager::CanInject() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361535)

<a id="sym-1390367"></a>

## UContentBundleManager::AddReferencedObjects

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.h, строка 37 · prototype

```
void UContentBundleManager::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361536)

<a id="sym-1390368"></a>

## UContentBundleManager::GetEditorContentBundle

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.h, строка 40 · prototype

```
bool UContentBundleManager::GetEditorContentBundle(TArray<TSharedPtr<FContentBundleEditor>> & OutContentBundles)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361542)

<a id="sym-1390369"></a>

## UContentBundleManager::GetEditorContentBundle

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.h, строка 41 · prototype

```
TSharedPtr<FContentBundleEditor> UContentBundleManager::GetEditorContentBundle(const UContentBundleDescriptor * Descriptor,const UWorld * ContentBundleWorld) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361543)

<a id="sym-1390370"></a>

## UContentBundleManager::GetEditorContentBundle

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.h, строка 42 · prototype

```
TSharedPtr<FContentBundleEditor> UContentBundleManager::GetEditorContentBundle(const FGuid & ContentBundleGuid) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361544)

<a id="sym-1390371"></a>

## UContentBundleManager::GetPIEDuplicateHelper

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.h, строка 44 · function

```
UContentBundleDuplicateForPIEHelper * UContentBundleManager::GetPIEDuplicateHelper() const
```

AST · строки 44–44

```
44 Возвращает PIEDuplicateHelper
```

<a id="sym-1390372"></a>

## UContentBundleManager::CheckForErrors

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.h, строка 46 · prototype

```
void UContentBundleManager::CheckForErrors() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361545)

<a id="sym-1390373"></a>

## UContentBundleManager::GetContentBundle

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.h, строка 49 · prototype

```
const FContentBundleBase * UContentBundleManager::GetContentBundle(const UWorld * InWorld,const FGuid & Guid) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361540)

<a id="sym-1390374"></a>

## UContentBundleManager::DrawContentBundlesStatus

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.h, строка 50 · prototype

```
void UContentBundleManager::DrawContentBundlesStatus(const UWorld * InWorld,UCanvas * Canvas,FVector2D & Offset) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361537)

<a id="sym-1390375"></a>

## UContentBundleManager::GetContentBundleContainerIndex

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.h, строка 53 · prototype

```
uint32 UContentBundleManager::GetContentBundleContainerIndex(const UWorld * InjectedWorld) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361546)

<a id="sym-1390376"></a>

## UContentBundleManager::GetContentBundleContainer

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.h, строка 54 · prototype

```
const TUniquePtr<FContentBundleContainer> * UContentBundleManager::GetContentBundleContainer(const UWorld * InjectedWorld) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361548)

<a id="sym-1390377"></a>

## UContentBundleManager::GetContentBundleContainer

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.h, строка 55 · prototype

```
TUniquePtr<FContentBundleContainer> * UContentBundleManager::GetContentBundleContainer(const UWorld * InjectedWorld)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361549)

<a id="sym-1390378"></a>

## UContentBundleManager::OnWorldPartitionInitialized

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.h, строка 57 · prototype

```
void UContentBundleManager::OnWorldPartitionInitialized(UWorldPartition * WorldPartition)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361550)

<a id="sym-1390379"></a>

## UContentBundleManager::OnWorldPartitionUninitialized

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.h, строка 58 · prototype

```
void UContentBundleManager::OnWorldPartitionUninitialized(UWorldPartition * WorldPartition)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361551)

<a id="sym-1390380"></a>

## UContentBundleDuplicateForPIEHelper::Initialize

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.h, строка 77 · prototype

```
void UContentBundleDuplicateForPIEHelper::Initialize()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361552)

<a id="sym-1390381"></a>

## UContentBundleDuplicateForPIEHelper::Deinitialize

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.h, строка 78 · prototype

```
void UContentBundleDuplicateForPIEHelper::Deinitialize()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361553)

<a id="sym-1390382"></a>

## UContentBundleDuplicateForPIEHelper::StoreContentBundleStreamingObect

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.h, строка 80 · prototype

```
bool UContentBundleDuplicateForPIEHelper::StoreContentBundleStreamingObect(const FContentBundleEditor & ContentBundleEditor,URuntimeHashExternalStreamingObjectBase * StreamingObject)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361554)

<a id="sym-1390383"></a>

## UContentBundleDuplicateForPIEHelper::RetrieveContentBundleStreamingObject

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.h, строка 81 · prototype

```
URuntimeHashExternalStreamingObjectBase * UContentBundleDuplicateForPIEHelper::RetrieveContentBundleStreamingObject(const FContentBundle & ContentBundle) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361555)

<a id="sym-1390384"></a>

## UContentBundleDuplicateForPIEHelper::GetStreamingObjectCount

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.h, строка 83 · function

```
uint32 UContentBundleDuplicateForPIEHelper::GetStreamingObjectCount()
```

Возвращает результат StreamingObjects.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает StreamingObjects.Num()
```

<a id="sym-1390385"></a>

## UContentBundleDuplicateForPIEHelper::Clear

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.h, строка 84 · function

```
void UContentBundleDuplicateForPIEHelper::Clear()
```

Передаёт управление StreamingObjects.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–84

```
84 Вызывает StreamingObjects.Empty()
```

<a id="sym-1390386"></a>

## UContentBundleDuplicateForPIEHelper::OnPIEEnded

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/ContentBundleWorldSubsystem.h, строка 88 · prototype

```
void UContentBundleDuplicateForPIEHelper::OnPIEEnded(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361556)

<a id="sym-1390387"></a>

## FWorldDataLayersReference::FWorldDataLayersReference

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/WorldDataLayerReference.h, строка 15 · prototype

```
FWorldDataLayersReference::FWorldDataLayersReference()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361557)

<a id="sym-1390388"></a>

## FWorldDataLayersReference::FWorldDataLayersReference

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/WorldDataLayerReference.h, строка 17 · prototype

```
FWorldDataLayersReference::FWorldDataLayersReference(UActorDescContainerInstance * ContainerInstance,FName WorldDataLayerName)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361559)

<a id="sym-1390389"></a>

## FWorldDataLayersReference::FWorldDataLayersReference

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/WorldDataLayerReference.h, строка 18 · prototype

```
FWorldDataLayersReference::FWorldDataLayersReference(const FActorSpawnParameters & SpawnParameters)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361560)

<a id="sym-1390390"></a>

## FWorldDataLayersReference::FWorldDataLayersReference

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/WorldDataLayerReference.h, строка 19 · prototype

```
FWorldDataLayersReference::FWorldDataLayersReference(FWorldDataLayersReference && Other)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361561)

<a id="sym-1390391"></a>

## FWorldDataLayersReference::~FWorldDataLayersReference

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/WorldDataLayerReference.h, строка 21 · prototype

```
FWorldDataLayersReference::~FWorldDataLayersReference()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361558)

<a id="sym-1390392"></a>

## FWorldDataLayersReference::IsValid

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/WorldDataLayerReference.h, строка 23 · function

```
bool FWorldDataLayersReference::IsValid() const
```

AST · строки 23–23

```
23 Возвращает Get() != nullptr
```

<a id="sym-1390393"></a>

## FWorldDataLayersReference::operator ->

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/WorldDataLayerReference.h, строка 25 · function

```
AWorldDataLayers * FWorldDataLayersReference::operator ->()
```

AST с фрагментами · строки 25–25

```
25 Возвращает const_cast<AWorldDataLayers*>(const_cast<const FWorldDataLayersReference*>(this)->operator->())
```

<a id="sym-1390394"></a>

## FWorldDataLayersReference::operator ->

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/WorldDataLayerReference.h, строка 26 · function

```
const AWorldDataLayers * FWorldDataLayersReference::operator ->() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает Get()
```

<a id="sym-1390395"></a>

## FWorldDataLayersReference::Get

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/WorldDataLayerReference.h, строка 28 · prototype

```
const AWorldDataLayers * FWorldDataLayersReference::Get() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361563)

<a id="sym-1390396"></a>

## FWorldDataLayersReference::Get

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/WorldDataLayerReference.h, строка 29 · function

```
AWorldDataLayers * FWorldDataLayersReference::Get()
```

AST · строки 29–29

```
29 Возвращает const_cast<AWorldDataLayers*>(const_cast<const FWorldDataLayersReference*>(this)->Get())
```

<a id="sym-1390397"></a>

## FWorldDataLayersReference::Reset

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/WorldDataLayerReference.h, строка 31 · prototype

```
void FWorldDataLayersReference::Reset()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361565)

<a id="sym-1390398"></a>

## FWorldDataLayersReference::operator =

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/WorldDataLayerReference.h, строка 33 · prototype

```
FWorldDataLayersReference & FWorldDataLayersReference::operator =(FWorldDataLayersReference && Other)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361562)

<a id="sym-1390399"></a>

## FWorldDataLayersReference::TrySetReference

Source/Runtime/Engine/Public/WorldPartition/ContentBundle/WorldDataLayerReference.h, строка 36 · prototype

```
bool FWorldDataLayersReference::TrySetReference(UActorDescContainerInstance * ContainerInstance,FName WorldDataLayerName)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361564)

<a id="sym-1390400"></a>

## FWorldPartitionCookPackage::MakeCookPackageID

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackage.h, строка 32 · function

```
IDType FWorldPartitionCookPackage::MakeCookPackageID(const FString & InRoot,const FString & InRelativeFilename)
```

AST · строки 32–43

```
34 Вызывает check(!InRoot.IsEmpty() && !InRelativeFilename.IsEmpty())
35 Вызывает check(InRoot[0] == '/' && InRoot[InRoot.Len() - 1] != '/')
36 Вызывает check(InRelativeFilename[0] == '/' && InRelativeFilename[InRelativeFilename.Len() - 1] != '/')
40 Объявляет — uint64 RootHash = CityHash64(reinterpret_cast<const char*>(*InRoot), InRoot.Len() * sizeof(TCHAR));
41 Объявляет — uint64 RelativePathHash = CityHash64(reinterpret_cast<const char*>(*InRelativeFilename), InRelativeFilename.Len() * sizeof(TCHAR));
42 Возвращает RootHash ^ RelativePathHash
```

<a id="sym-1390401"></a>

## FWorldPartitionCookPackage::SanitizePathComponent

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackage.h, строка 46 · function

```
FString FWorldPartitionCookPackage::SanitizePathComponent(const FString & Path)
```

AST · строки 46–57

```
48 Объявляет — FString SanitizedPath = TEXT("/") + Path;
49 Вызывает FPaths::RemoveDuplicateSlashes(SanitizedPath)
51 Если (SanitizedPath[SanitizedPath.Len() - 1] == '/')
53   Вызывает SanitizedPath.RemoveAt(SanitizedPath.Len() - 1, 1)
56 Возвращает SanitizedPath
```

<a id="sym-1390402"></a>

## FWorldPartitionCookPackage::MakeGeneratedFullPath

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackage.h, строка 59 · function

```
FString FWorldPartitionCookPackage::MakeGeneratedFullPath(const FString & InRoot,const FString & InRelativeFilename)
```

AST · строки 59–68

```
61 Объявляет — TStringBuilderWithBuffer<TCHAR, NAME_SIZE> FullPath;
62 Обновляет FullPath операцией += с TEXT("/")
63 Обновляет FullPath операцией += с InRoot
64 Обновляет FullPath операцией += с GeneratedFolder
65 Обновляет FullPath операцией += с InRelativeFilename
67 Возвращает FPaths::RemoveDuplicateSlashes(*FullPath)
```

<a id="sym-1390403"></a>

## FWorldPartitionCookPackage::FWorldPartitionCookPackage

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackage.h, строка 70 · function

```
FWorldPartitionCookPackage::FWorldPartitionCookPackage(const FString & InRoot,const FString & InRelativePath,EType InType,const FWorldPartitionPackageHash & InGenerationHash)
```

AST · строки 70–77

```
71 Инициализирует — : Root(SanitizePathComponent(InRoot)), RelativePath(SanitizePathComponent(InRelativePath)), PackageId(MakeCookPackageID(Root, RelativePath)), Type(InType), GenerationHash(InGenerationHash)
76 Пустое тело функции.
```

<a id="sym-1390404"></a>

## FWorldPartitionCookPackage::GetFullGeneratedPath

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackage.h, строка 79 · function

```
FString FWorldPartitionCookPackage::GetFullGeneratedPath() const
```

Возвращает результат MakeGeneratedFullPath с аргументами Root, RelativePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает MakeGeneratedFullPath(Root, RelativePath)
```

<a id="sym-1390405"></a>

## FWorldPartitionCookPackage::GetPackage

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackage.h, строка 81 · function

```
UPackage * FWorldPartitionCookPackage::GetPackage() const
```

AST · строки 81–81

```
81 Возвращает FindObject<UPackage>(nullptr, *GetFullGeneratedPath())
```

<a id="sym-1390406"></a>

## FWorldPartitionCookPackage::GetGeneratedFolderName

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackage.h, строка 91 · function

```
FStringView FWorldPartitionCookPackage::GetGeneratedFolderName()
```

AST · строки 91–91

```
91 Возвращает FStringView(&GeneratedFolder[1], GeneratedFolder.Len() - 2)
```

<a id="sym-1390407"></a>

## IWorldPartitionCookPackageContext::~IWorldPartitionCookPackageContext

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackageContextInterface.h, строка 23 · prototype

```
IWorldPartitionCookPackageContext::~IWorldPartitionCookPackageContext()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1390408"></a>

## IWorldPartitionCookPackageContext::RegisterPackageCookPackageGenerator

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackageContextInterface.h, строка 25 · prototype

```
void IWorldPartitionCookPackageContext::RegisterPackageCookPackageGenerator(IWorldPartitionCookPackageGenerator * Generator)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390409"></a>

## IWorldPartitionCookPackageContext::UnregisterPackageCookPackageGenerator

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackageContextInterface.h, строка 26 · prototype

```
void IWorldPartitionCookPackageContext::UnregisterPackageCookPackageGenerator(IWorldPartitionCookPackageGenerator * Generator)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390410"></a>

## IWorldPartitionCookPackageContext::AddPackageToGenerate

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackageContextInterface.h, строка 28 · prototype

```
const FWorldPartitionCookPackage * IWorldPartitionCookPackageContext::AddPackageToGenerate(IWorldPartitionCookPackageGenerator * Generator,IWorldPartitionCookPackageObject * InCookPackageObject,const FString & Root,const FString & RelativePath)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390411"></a>

## IWorldPartitionCookPackageContext::GetGeneratedPackagePath

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackageContextInterface.h, строка 29 · prototype

```
FString IWorldPartitionCookPackageContext::GetGeneratedPackagePath(IWorldPartitionCookPackageObject * InCookPackageObject) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390412"></a>

## IWorldPartitionCookPackageContext::GatherPackagesToCook

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackageContextInterface.h, строка 31 · prototype

```
bool IWorldPartitionCookPackageContext::GatherPackagesToCook(const FWorldPartitionCookPackageContextParams & Params=FWorldPartitionCookPackageContextParams ())
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390413"></a>

## IWorldPartitionCookPackageContext::GetParams

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackageContextInterface.h, строка 32 · prototype

```
const FWorldPartitionCookPackageContextParams & IWorldPartitionCookPackageContext::GetParams() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390414"></a>

## IWorldPartitionCookPackageContext::ReportSaveDependency

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackageContextInterface.h, строка 34 · prototype

```
void IWorldPartitionCookPackageContext::ReportSaveDependency(UE::Cook::FCookDependency CookDependency) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390415"></a>

## IWorldPartitionCookPackageGenerator::~IWorldPartitionCookPackageGenerator

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackageGenerator.h, строка 16 · prototype

```
IWorldPartitionCookPackageGenerator::~IWorldPartitionCookPackageGenerator()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1390416"></a>

## IWorldPartitionCookPackageGenerator::GatherPackagesToCook

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackageGenerator.h, строка 18 · prototype

```
bool IWorldPartitionCookPackageGenerator::GatherPackagesToCook(IWorldPartitionCookPackageContext & CookContext)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390417"></a>

## IWorldPartitionCookPackageGenerator::PrepareGeneratorPackageForCook

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackageGenerator.h, строка 19 · function

```
bool IWorldPartitionCookPackageGenerator::PrepareGeneratorPackageForCook(IWorldPartitionCookPackageContext & CookContext,TArray<UPackage * > & OutModifiedPackages)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-1390418"></a>

## IWorldPartitionCookPackageGenerator::PopulateGeneratorPackageForCook

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackageGenerator.h, строка 20 · prototype

```
bool IWorldPartitionCookPackageGenerator::PopulateGeneratorPackageForCook(IWorldPartitionCookPackageContext & CookContext,const TArray<FWorldPartitionCookPackage * > & InPackagesToCook,TArray<UPackage * > & OutModifiedPackages)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390419"></a>

## IWorldPartitionCookPackageGenerator::PopulateGeneratedPackageForCook

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackageGenerator.h, строка 21 · prototype

```
bool IWorldPartitionCookPackageGenerator::PopulateGeneratedPackageForCook(IWorldPartitionCookPackageContext & CookContext,const FWorldPartitionCookPackage & InPackageToCook,TArray<UPackage * > & OutModifiedPackages)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390420"></a>

## IWorldPartitionCookPackageGenerator::GetCellForPackage

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackageGenerator.h, строка 22 · prototype

```
UWorldPartitionRuntimeCell * IWorldPartitionCookPackageGenerator::GetCellForPackage(const FWorldPartitionCookPackage & PackageToCook) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390421"></a>

## IWorldPartitionCookPackageObject::IsLevelPackage

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackageInterface.h, строка 24 · prototype

```
bool IWorldPartitionCookPackageObject::IsLevelPackage() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390422"></a>

## IWorldPartitionCookPackageObject::GetExternalDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackageInterface.h, строка 25 · prototype

```
const UExternalDataLayerAsset * IWorldPartitionCookPackageObject::GetExternalDataLayerAsset() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390423"></a>

## IWorldPartitionCookPackageObject::GetPackageNameToCreate

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackageInterface.h, строка 26 · prototype

```
FString IWorldPartitionCookPackageObject::GetPackageNameToCreate() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390424"></a>

## IWorldPartitionCookPackageObject::GetGenerationHash

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackageInterface.h, строка 27 · prototype

```
FWorldPartitionPackageHash IWorldPartitionCookPackageObject::GetGenerationHash() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390425"></a>

## IWorldPartitionCookPackageObject::OnPrepareGeneratorPackageForCook

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackageInterface.h, строка 28 · prototype

```
bool IWorldPartitionCookPackageObject::OnPrepareGeneratorPackageForCook(TArray<UPackage * > & OutModifiedPackages)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390426"></a>

## IWorldPartitionCookPackageObject::OnPopulateGeneratorPackageForCook

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackageInterface.h, строка 29 · prototype

```
bool IWorldPartitionCookPackageObject::OnPopulateGeneratorPackageForCook(const IWorldPartitionCookPackageContext & InCookContext,UPackage * InPackage)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390427"></a>

## IWorldPartitionCookPackageObject::OnPopulateGeneratedPackageForCook

Source/Runtime/Engine/Public/WorldPartition/Cook/WorldPartitionCookPackageInterface.h, строка 30 · prototype

```
bool IWorldPartitionCookPackageObject::OnPopulateGeneratedPackageForCook(const IWorldPartitionCookPackageContext & InCookContext,UPackage * InPackage,TArray<UPackage * > & OutModifiedPackages)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390428"></a>

## UDataLayerAsset::PostLoad

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerAsset.h, строка 37 · prototype

```
void UDataLayerAsset::PostLoad()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361614)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-1390429"></a>

## UDataLayerAsset::CanEditChange

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerAsset.h, строка 38 · prototype

```
bool UDataLayerAsset::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361615)

<a id="sym-1390430"></a>

## UDataLayerAsset::GetDisplayNameText

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerAsset.h, строка 42 · prototype

```
FText UDataLayerAsset::GetDisplayNameText() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361616)

Комментарий исходника

```
~ Begin UDataAsset interface
```

<a id="sym-1390431"></a>

## UDataLayerAsset::CanEditDataLayerType

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerAsset.h, строка 46 · prototype

```
bool UDataLayerAsset::CanEditDataLayerType() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361618)

<a id="sym-1390432"></a>

## UDataLayerAsset::SetType

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerAsset.h, строка 47 · prototype

```
void UDataLayerAsset::SetType(EDataLayerType Type)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361619)

<a id="sym-1390433"></a>

## UDataLayerAsset::SetLoadFilter

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerAsset.h, строка 48 · prototype

```
void UDataLayerAsset::SetLoadFilter(EDataLayerLoadFilter LoadFilter)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361620)

<a id="sym-1390434"></a>

## UDataLayerAsset::SetDebugColor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerAsset.h, строка 49 · function

```
void UDataLayerAsset::SetDebugColor(FColor InDebugColor)
```

Выполняет присваивание DebugColor из InDebugColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–49

```
49 Записывает в DebugColor значение InDebugColor
```

<a id="sym-1390435"></a>

## UDataLayerAsset::CanBeReferencedByActor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerAsset.h, строка 50 · prototype

```
bool UDataLayerAsset::CanBeReferencedByActor(AActor * InActor) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361613)

<a id="sym-1390436"></a>

## UDataLayerAsset::CanBeReferencedByActor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerAsset.h, строка 51 · prototype

```
bool UDataLayerAsset::CanBeReferencedByActor(const TSoftObjectPtr<UDataLayerAsset> & InDataLayerAsset,AActor * InActor)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361612)

<a id="sym-1390437"></a>

## UDataLayerAsset::OnCreated

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerAsset.h, строка 53 · prototype

```
void UDataLayerAsset::OnCreated()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361617)

<a id="sym-1390438"></a>

## UDataLayerAsset::IsPrivate

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerAsset.h, строка 56 · prototype

```
bool UDataLayerAsset::IsPrivate() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361611)

<a id="sym-1390439"></a>

## UDataLayerAsset::GetType

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerAsset.h, строка 59 · function

```
EDataLayerType UDataLayerAsset::GetType() const
```

AST · строки 59–59

```
59 Возвращает DataLayerType
```

<a id="sym-1390440"></a>

## UDataLayerAsset::IsRuntime

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerAsset.h, строка 62 · function

```
bool UDataLayerAsset::IsRuntime() const
```

AST · строки 62–62

```
62 Возвращает !IsPrivate() && DataLayerType == EDataLayerType::Runtime
```

<a id="sym-1390441"></a>

## UDataLayerAsset::GetDebugColor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerAsset.h, строка 65 · function

```
FColor UDataLayerAsset::GetDebugColor() const
```

AST · строки 65–65

```
65 Возвращает DebugColor
```

<a id="sym-1390442"></a>

## UDataLayerAsset::SupportsActorFilters

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerAsset.h, строка 67 · function

```
bool UDataLayerAsset::SupportsActorFilters() const
```

AST · строки 67–67

```
67 Возвращает bSupportsActorFilters
```

<a id="sym-1390443"></a>

## UDataLayerAsset::IsClientOnly

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerAsset.h, строка 70 · function

```
bool UDataLayerAsset::IsClientOnly() const
```

AST · строки 70–70

```
70 Возвращает IsRuntime() && LoadFilter == EDataLayerLoadFilter::ClientOnly
```

<a id="sym-1390444"></a>

## UDataLayerAsset::IsServerOnly

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerAsset.h, строка 73 · function

```
bool UDataLayerAsset::IsServerOnly() const
```

AST · строки 73–73

```
73 Возвращает IsRuntime() && LoadFilter == EDataLayerLoadFilter::ServerOnly
```

<a id="sym-1390445"></a>

## FDataLayerEditorContext::FDataLayerEditorContext

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerEditorContext.h, строка 20 · function

```
FDataLayerEditorContext::FDataLayerEditorContext()
```

AST · строки 20–20

```
20 Инициализирует — : Hash(FDataLayerEditorContext::EmptyHash)
20 Пустое тело функции.
```

<a id="sym-1390446"></a>

## FDataLayerEditorContext::FDataLayerEditorContext

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerEditorContext.h, строка 21 · prototype

```
FDataLayerEditorContext::FDataLayerEditorContext(UWorld * InWorld,const TArray<FName> & InDataLayerInstances)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361621)

<a id="sym-1390447"></a>

## FDataLayerEditorContext::IsEmpty

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerEditorContext.h, строка 22 · function

```
bool FDataLayerEditorContext::IsEmpty() const
```

AST · строки 22–22

```
22 Возвращает (Hash == FDataLayerEditorContext::EmptyHash) && DataLayerInstances.IsEmpty()
```

<a id="sym-1390448"></a>

## FDataLayerEditorContext::GetHash

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerEditorContext.h, строка 23 · function

```
uint32 FDataLayerEditorContext::GetHash() const
```

AST · строки 23–23

```
23 Возвращает Hash
```

<a id="sym-1390449"></a>

## FDataLayerEditorContext::GetDataLayerInstanceNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerEditorContext.h, строка 24 · function

```
const TArray<FName> & FDataLayerEditorContext::GetDataLayerInstanceNames() const
```

Границы Ctags · строки 24–24

```
24 Возвращает DataLayerInstances
```

<a id="sym-1390450"></a>

## GetDataLayerRuntimeStateName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 46 · function

```
const TCHAR * GetDataLayerRuntimeStateName(EDataLayerRuntimeState State)
```

AST · строки 46–56

```
48 Выбор ветви — switch (State)
50   Ветка EDataLayerRuntimeState::Unloaded
50     Возвращает TEXT("Unloaded")
51   Ветка EDataLayerRuntimeState::Loaded
51     Возвращает TEXT("Loaded")
52   Ветка EDataLayerRuntimeState::Activated
52     Возвращает TEXT("Activated")
53   Ветка default
53     Вызывает check(0)
55 Возвращает TEXT("Invalid")
```

<a id="sym-1390451"></a>

## UDataLayerInstance::PostLoad

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 67 · prototype

```
void UDataLayerInstance::PostLoad()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361624)

<a id="sym-1390452"></a>

## UDataLayerInstance::GetTypedOuter

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 70 · function

```
T * UDataLayerInstance::GetTypedOuter() const
```

AST · строки 70–76

```
72 Операция — static_assert(!std::is_same<T, UWorld>::value, "Use GetOuterWorld instead");
73 Операция — static_assert(!std::is_same<T, ULevel>::value, "Use GetOuterWorld()->PersistentLevel instead");
74 Операция — static_assert(!std::is_same<T, AWorldDataLayers>::value, "Use GetOuterWorldDataLayers or GetDirectOuterWorldDataLayers instead");
75 Возвращает Super::GetTypedOuter<T>()
```

<a id="sym-1390453"></a>

## UDataLayerInstance::GetOuterWorld

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 78 · prototype

```
UWorld * UDataLayerInstance::GetOuterWorld() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361625)

<a id="sym-1390454"></a>

## UDataLayerInstance::GetOuterWorldDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 79 · prototype

```
AWorldDataLayers * UDataLayerInstance::GetOuterWorldDataLayers() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361626)

<a id="sym-1390455"></a>

## UDataLayerInstance::GetDirectOuterWorldDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 80 · prototype

```
AWorldDataLayers * UDataLayerInstance::GetDirectOuterWorldDataLayers() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361627)

<a id="sym-1390456"></a>

## UDataLayerInstance::IsAsset

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 84 · prototype

```
bool UDataLayerInstance::IsAsset() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361628)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-1390457"></a>

## UDataLayerInstance::GetAssetRegistryTags

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 85 · prototype

```
void UDataLayerInstance::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361629)

<a id="sym-1390458"></a>

## UDataLayerInstance::PreEditUndo

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 86 · prototype

```
void UDataLayerInstance::PreEditUndo()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361632)

<a id="sym-1390459"></a>

## UDataLayerInstance::PostEditUndo

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 87 · prototype

```
void UDataLayerInstance::PostEditUndo()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361633)

<a id="sym-1390460"></a>

## UDataLayerInstance::CanEditChange

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 88 · prototype

```
bool UDataLayerInstance::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361638)

<a id="sym-1390461"></a>

## UDataLayerInstance::SetParent

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 92 · prototype

```
bool UDataLayerInstance::SetParent(UDataLayerInstance * InParent)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361651)

Комментарий исходника

```
Getters/Setters
```

<a id="sym-1390462"></a>

## UDataLayerInstance::SetVisible

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 93 · prototype

```
void UDataLayerInstance::SetVisible(bool bIsVisible)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361634)

<a id="sym-1390463"></a>

## UDataLayerInstance::SetIsInitiallyVisible

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 94 · prototype

```
void UDataLayerInstance::SetIsInitiallyVisible(bool bIsInitiallyVisible)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361635)

<a id="sym-1390464"></a>

## UDataLayerInstance::SetIsLoadedInEditor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 95 · prototype

```
void UDataLayerInstance::SetIsLoadedInEditor(bool bIsLoadedInEditor,bool bFromUserChange)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361636)

<a id="sym-1390465"></a>

## UDataLayerInstance::SetIsLocked

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 96 · function

```
void UDataLayerInstance::SetIsLocked(bool bInIsLocked)
```

Выполняет присваивание bIsLocked из bInIsLocked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–96

```
96 Записывает в bIsLocked значение bInIsLocked
```

<a id="sym-1390466"></a>

## UDataLayerInstance::SetInitialRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 97 · prototype

```
void UDataLayerInstance::SetInitialRuntimeState(EDataLayerRuntimeState InInitialRuntimeState)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361650)

<a id="sym-1390467"></a>

## UDataLayerInstance::IsEffectiveLoadedInEditor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 99 · prototype

```
bool UDataLayerInstance::IsEffectiveLoadedInEditor() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361637)

<a id="sym-1390468"></a>

## UDataLayerInstance::IsInitiallyLoadedInEditor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 100 · function

```
bool UDataLayerInstance::IsInitiallyLoadedInEditor() const
```

AST · строки 100–100

```
100 Возвращает bIsInitiallyLoadedInEditor
```

<a id="sym-1390469"></a>

## UDataLayerInstance::IsLoadedInEditor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 101 · function

```
bool UDataLayerInstance::IsLoadedInEditor() const
```

AST · строки 101–101

```
101 Возвращает bIsLoadedInEditor
```

<a id="sym-1390470"></a>

## UDataLayerInstance::IsLoadedInEditorChangedByUserOperation

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 102 · function

```
bool UDataLayerInstance::IsLoadedInEditorChangedByUserOperation() const
```

AST · строки 102–102

```
102 Возвращает bIsLoadedInEditorChangedByUserOperation
```

<a id="sym-1390471"></a>

## UDataLayerInstance::IsReadOnly

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 103 · prototype

```
bool UDataLayerInstance::IsReadOnly(FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361640)

<a id="sym-1390472"></a>

## UDataLayerInstance::IsIncludedInActorFilterDefault

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 104 · function

```
bool UDataLayerInstance::IsIncludedInActorFilterDefault() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 104–104

```
104 Возвращает false
```

<a id="sym-1390473"></a>

## UDataLayerInstance::GetOverrideBlockOnSlowStreaming

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 105 · function

```
EOverrideBlockOnSlowStreaming UDataLayerInstance::GetOverrideBlockOnSlowStreaming() const
```

AST · строки 105–105

```
105 Возвращает OverrideBlockOnSlowStreaming
```

<a id="sym-1390474"></a>

## UDataLayerInstance::GetStreamingPriority

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 106 · function

```
int32 UDataLayerInstance::GetStreamingPriority() const
```

AST · строки 106–106

```
106 Возвращает StreamingPriority
```

<a id="sym-1390475"></a>

## UDataLayerInstance::CanBeChildOf

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 109 · prototype

```
bool UDataLayerInstance::CanBeChildOf(const UDataLayerInstance * InParent,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361648)

Комментарий исходника

```
Data Layer Instance features support
```

<a id="sym-1390476"></a>

## UDataLayerInstance::CanUserAddActors

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 110 · prototype

```
bool UDataLayerInstance::CanUserAddActors(FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361642)

<a id="sym-1390477"></a>

## UDataLayerInstance::CanUserRemoveActors

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 111 · prototype

```
bool UDataLayerInstance::CanUserRemoveActors(FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361643)

<a id="sym-1390478"></a>

## UDataLayerInstance::CanAddActor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 112 · prototype

```
bool UDataLayerInstance::CanAddActor(AActor * Actor,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361644)

<a id="sym-1390479"></a>

## UDataLayerInstance::CanRemoveActor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 113 · prototype

```
bool UDataLayerInstance::CanRemoveActor(AActor * Actor,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361646)

<a id="sym-1390480"></a>

## UDataLayerInstance::CanBeInActorEditorContext

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 114 · prototype

```
bool UDataLayerInstance::CanBeInActorEditorContext() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361656)

<a id="sym-1390481"></a>

## UDataLayerInstance::CanBeRemoved

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 115 · function

```
bool UDataLayerInstance::CanBeRemoved() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 115–115

```
115 Возвращает true
```

<a id="sym-1390482"></a>

## UDataLayerInstance::CanEditDataLayerShortName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 116 · function

```
bool UDataLayerInstance::CanEditDataLayerShortName() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 116–116

```
116 Возвращает false
```

<a id="sym-1390483"></a>

## UDataLayerInstance::SupportsActorFilters

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 117 · function

```
bool UDataLayerInstance::SupportsActorFilters() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 117–117

```
117 Возвращает false
```

<a id="sym-1390484"></a>

## UDataLayerInstance::GetRootExternalDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 118 · function

```
const UExternalDataLayerInstance * UDataLayerInstance::GetRootExternalDataLayerInstance() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 118–118

```
118 Возвращает nullptr
```

<a id="sym-1390485"></a>

## UDataLayerInstance::AddActor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 121 · prototype

```
bool UDataLayerInstance::AddActor(AActor * Actor) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361645)

Комментарий исходника

```
Actor assignation and removal
```

<a id="sym-1390486"></a>

## UDataLayerInstance::RemoveActor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 122 · prototype

```
bool UDataLayerInstance::RemoveActor(AActor * Actor) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361647)

<a id="sym-1390487"></a>

## UDataLayerInstance::IsActorEditorContextCurrentColorized

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 125 · prototype

```
bool UDataLayerInstance::IsActorEditorContextCurrentColorized() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361657)

Комментарий исходника

```
Actor Editor Context
```

<a id="sym-1390488"></a>

## UDataLayerInstance::IsInActorEditorContext

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 126 · prototype

```
bool UDataLayerInstance::IsInActorEditorContext() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361658)

<a id="sym-1390489"></a>

## UDataLayerInstance::AddToActorEditorContext

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 127 · prototype

```
bool UDataLayerInstance::AddToActorEditorContext()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361659)

<a id="sym-1390490"></a>

## UDataLayerInstance::RemoveFromActorEditorContext

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 128 · prototype

```
bool UDataLayerInstance::RemoveFromActorEditorContext()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361660)

<a id="sym-1390491"></a>

## UDataLayerInstance::Validate

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 131 · prototype

```
bool UDataLayerInstance::Validate(IStreamingGenerationErrorHandler * ErrorHandler) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361655)

Комментарий исходника

```
Validation
```

<a id="sym-1390492"></a>

## UDataLayerInstance::GetDataLayerIconName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 134 · prototype

```
const TCHAR * UDataLayerInstance::GetDataLayerIconName() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361641)

Комментарий исходника

```
Helpers
```

<a id="sym-1390493"></a>

## UDataLayerInstance::GetDataLayerText

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 135 · prototype

```
FText UDataLayerInstance::GetDataLayerText(const UDataLayerInstance * InDataLayer)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361654)

<a id="sym-1390494"></a>

## UDataLayerInstance::GetAssetRegistryInfoFromPackage

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 136 · prototype

```
bool UDataLayerInstance::GetAssetRegistryInfoFromPackage(FName InDataLayerInstancePackageName,FDataLayerInstanceDesc & OutDataLayerInstanceDesc)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361630)

<a id="sym-1390495"></a>

## UDataLayerInstance::GetAssetRegistryInfoFromPackage

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 137 · prototype

```
bool UDataLayerInstance::GetAssetRegistryInfoFromPackage(const FAssetData & InAsset,FDataLayerInstanceDesc & OutDataLayerInstanceDesc)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361631)

<a id="sym-1390496"></a>

## UDataLayerInstance::GetType

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 142 · function

```
EDataLayerType UDataLayerInstance::GetType() const
```

AST · строки 142–142

```
142 Возвращает EDataLayerType::Unknown
```

<a id="sym-1390497"></a>

## UDataLayerInstance::IsInitiallyVisible

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 145 · prototype

```
bool UDataLayerInstance::IsInitiallyVisible() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361661)

<a id="sym-1390498"></a>

## UDataLayerInstance::IsVisible

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 148 · prototype

```
bool UDataLayerInstance::IsVisible() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361662)

<a id="sym-1390499"></a>

## UDataLayerInstance::IsEffectiveVisible

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 151 · prototype

```
bool UDataLayerInstance::IsEffectiveVisible() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361663)

<a id="sym-1390500"></a>

## UDataLayerInstance::IsRuntime

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 154 · function

```
bool UDataLayerInstance::IsRuntime() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 154–154

```
154 Возвращает false
```

<a id="sym-1390501"></a>

## UDataLayerInstance::IsClientOnly

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 157 · function

```
bool UDataLayerInstance::IsClientOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 157–157

```
157 Возвращает false
```

<a id="sym-1390502"></a>

## UDataLayerInstance::IsServerOnly

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 160 · function

```
bool UDataLayerInstance::IsServerOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 160–160

```
160 Возвращает false
```

<a id="sym-1390503"></a>

## UDataLayerInstance::GetDebugColor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 163 · function

```
FColor UDataLayerInstance::GetDebugColor() const
```

AST · строки 163–163

```
163 Возвращает FColor::Black
```

<a id="sym-1390504"></a>

## UDataLayerInstance::GetInitialRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 166 · function

```
EDataLayerRuntimeState UDataLayerInstance::GetInitialRuntimeState() const
```

AST · строки 166–166

```
166 Возвращает IsRuntime() ? InitialRuntimeState : EDataLayerRuntimeState::Unloaded
```

<a id="sym-1390505"></a>

## UDataLayerInstance::GetDataLayerShortName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 169 · function

```
FString UDataLayerInstance::GetDataLayerShortName() const
```

Возвращает результат TEXT с аргументами "Invalid Data Layer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–169

```
169 Возвращает TEXT("Invalid Data Layer")
```

<a id="sym-1390506"></a>

## UDataLayerInstance::GetDataLayerFullName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 172 · function

```
FString UDataLayerInstance::GetDataLayerFullName() const
```

Возвращает результат TEXT с аргументами "Invalid Data Layer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает TEXT("Invalid Data Layer")
```

<a id="sym-1390507"></a>

## UDataLayerInstance::CanHaveChildDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 174 · function

```
bool UDataLayerInstance::CanHaveChildDataLayerInstance(const UDataLayerInstance * InChildDataLayerInstance) const
```

Результат определяет оператор != для левого операнда InChildDataLayerInstance и правого операнда nullptr.

AST · строки 174–174

```
174 Возвращает InChildDataLayerInstance != nullptr
```

<a id="sym-1390508"></a>

## UDataLayerInstance::CanHaveParentDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 175 · function

```
bool UDataLayerInstance::CanHaveParentDataLayerInstance() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 175–175

```
175 Возвращает true
```

<a id="sym-1390509"></a>

## UDataLayerInstance::GetParent

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 177 · function

```
const UDataLayerInstance * UDataLayerInstance::GetParent() const
```

AST · строки 177–177

```
177 Возвращает Parent
```

<a id="sym-1390510"></a>

## UDataLayerInstance::GetParent

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 178 · function

```
UDataLayerInstance * UDataLayerInstance::GetParent()
```

AST · строки 178–178

```
178 Возвращает Parent
```

<a id="sym-1390511"></a>

## UDataLayerInstance::CanEditInitialRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 180 · function

```
bool UDataLayerInstance::CanEditInitialRuntimeState() const
```

Возвращает результат IsRuntime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает IsRuntime()
```

<a id="sym-1390512"></a>

## UDataLayerInstance::GetRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 181 · prototype

```
EDataLayerRuntimeState UDataLayerInstance::GetRuntimeState() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361666)

<a id="sym-1390513"></a>

## UDataLayerInstance::GetEffectiveRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 182 · prototype

```
EDataLayerRuntimeState UDataLayerInstance::GetEffectiveRuntimeState() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361667)

<a id="sym-1390514"></a>

## UDataLayerInstance::GetAsset

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 185 · function

```
const UDataLayerAsset * UDataLayerInstance::GetAsset() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 185–185

```
185 Возвращает nullptr
```

<a id="sym-1390515"></a>

## UDataLayerInstance::GetChildren

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 187 · function

```
const TArray<TObjectPtr<UDataLayerInstance>> & UDataLayerInstance::GetChildren() const
```

Границы Ctags · строки 187–187

```
187 Возвращает Children
```

<a id="sym-1390516"></a>

## UDataLayerInstance::ForEachChild

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 188 · prototype

```
void UDataLayerInstance::ForEachChild(TFunctionRef<bool (const UDataLayerInstance *)> Operation) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361664)

<a id="sym-1390517"></a>

## UDataLayerInstance::GetDataLayerFName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 191 · function

```
FName UDataLayerInstance::GetDataLayerFName() const
```

Возвращает результат GetFName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает GetFName()
```

<a id="sym-1390518"></a>

## UDataLayerInstance::IsLocked

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 195 · prototype

```
bool UDataLayerInstance::IsLocked(FText * OutReason) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361639)

<a id="sym-1390519"></a>

## UDataLayerInstance::IsParentDataLayerTypeCompatible

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 196 · prototype

```
bool UDataLayerInstance::IsParentDataLayerTypeCompatible(const UDataLayerInstance * InParent,FText * OutReasonText=nullptr,IStreamingGenerationErrorHandler::EDataLayerHierarchyInvalidReason * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361649)

<a id="sym-1390520"></a>

## UDataLayerInstance::PerformAddActor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 198 · function

```
bool UDataLayerInstance::PerformAddActor(AActor * InActor) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 198–198

```
198 Возвращает false
```

<a id="sym-1390521"></a>

## UDataLayerInstance::PerformRemoveActor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 199 · function

```
bool UDataLayerInstance::PerformRemoveActor(AActor * InActor) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 199–199

```
199 Возвращает false
```

<a id="sym-1390522"></a>

## UDataLayerInstance::PerformSetDataLayerShortName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 200 · function

```
void UDataLayerInstance::PerformSetDataLayerShortName(const FString & InNewShortName)
```

AST · строки 200–200

```
200 Пустое тело функции.
```

<a id="sym-1390523"></a>

## UDataLayerInstance::OnRemovedFromWorldDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 244 · prototype

```
void UDataLayerInstance::OnRemovedFromWorldDataLayers()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361652)

<a id="sym-1390524"></a>

## UDataLayerInstance::ClearLoadedInEditorChangedByUserOperation

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 245 · function

```
void UDataLayerInstance::ClearLoadedInEditorChangedByUserOperation()
```

Выполняет присваивание bIsLoadedInEditorChangedByUserOperation из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 245–245

```
245 Записывает в bIsLoadedInEditorChangedByUserOperation значение false
```

<a id="sym-1390525"></a>

## UDataLayerInstance::RemoveChild

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 246 · prototype

```
void UDataLayerInstance::RemoveChild(UDataLayerInstance * DataLayer)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361653)

<a id="sym-1390526"></a>

## UDataLayerInstance::AddChild

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstance.h, строка 248 · prototype

```
void UDataLayerInstance::AddChild(UDataLayerInstance * DataLayer)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361665)

<a id="sym-1390527"></a>

## FDataLayerInstanceNames::FDataLayerInstanceNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceNames.h, строка 19 · function

```
GENERATED_USTRUCT_BODY () FDataLayerInstanceNames::FDataLayerInstanceNames()
```

AST · строки 19–25

```
20 Инициализирует — : bIsFirstDataLayerExternal(false)
22 Ветка препроцессора — #if WITH_EDITOR
23   Записывает в bIsForcedEmptyNonExternalDataLayers значение false
```

<a id="sym-1390528"></a>

## FDataLayerInstanceNames::FDataLayerInstanceNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceNames.h, строка 27 · function

```
FDataLayerInstanceNames::FDataLayerInstanceNames(const TArray<FName> & InDataLayers,bool bInIsFirstDataLayerExternal)
```

AST · строки 27–33

```
29 Объявляет — const int32 NonExternalDataLayersOffset = bInIsFirstDataLayerExternal && InDataLayers.Num() ? 1 : 0;
30 Объявляет — const int32 NumNonExternalDataLayers = InDataLayers.Num() - NonExternalDataLayersOffset;
31 Объявляет — const FName ExternalDataLayer = (NonExternalDataLayersOffset > 0) ? InDataLayers[0] : NAME_None;
32 Вызывает Initialize(MakeArrayView(NumNonExternalDataLayers ? &InDataLayers[NonExternalDataLayersOffset] : nullptr, NumNonExternalDataLayers), ExternalDataLayer)
```

<a id="sym-1390529"></a>

## FDataLayerInstanceNames::FDataLayerInstanceNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceNames.h, строка 35 · function

```
FDataLayerInstanceNames::FDataLayerInstanceNames(const TArray<FName> & InNonExternalDataLayers,FName InExternalDataLayer)
```

Передаёт управление Initialize с аргументами InNonExternalDataLayers, InExternalDataLayer. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает Initialize(InNonExternalDataLayers, InExternalDataLayer)
```

<a id="sym-1390530"></a>

## FDataLayerInstanceNames::GetExternalDataLayer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceNames.h, строка 40 · function

```
const FName FDataLayerInstanceNames::GetExternalDataLayer() const
```

AST · строки 40–44

```
42 Вызывает check(!bIsFirstDataLayerExternal || !DataLayers.IsEmpty())
43 Возвращает bIsFirstDataLayerExternal ? DataLayers[0] : NAME_None
```

<a id="sym-1390531"></a>

## FDataLayerInstanceNames::Append

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceNames.h, строка 47 · function

```
void FDataLayerInstanceNames::Append(const FDataLayerInstanceNames & Other)
```

AST · строки 47–72

```
49 Вызывает check(!HasExternalDataLayer() || !Other.HasExternalDataLayer() || (GetExternalDataLayer() == Other.GetExternalDataLayer()))
51 Если (!Other.HasExternalDataLayer())
53   Вызывает DataLayers.Append(Other.GetNonExternalDataLayers())
55 Иначе
57   Объявляет — TArrayView<const FName> ThisNonDataLayersView(GetNonExternalDataLayers());
58   Объявляет — TArray<FName> ThisNonDataLayers(ThisNonDataLayersView.GetData(), ThisNonDataLayersView.Num());
59   Записывает в DataLayers значение Other.ToArray()
60   Записывает в bIsFirstDataLayerExternal значение Other.bIsFirstDataLayerExternal
61   Вызывает DataLayers.Append(ThisNonDataLayers)
64 Если (bIsForcedEmptyNonExternalDataLayers)
66   Вызывает ForceEmptyNonExternalDataLayers()
70 Вызывает GetNonExternalDataLayers().Sort(FNameFastLess())
71 Вызывает DataLayers.SetNum(Algo::Unique(DataLayers))
```

<a id="sym-1390532"></a>

## FDataLayerInstanceNames::begin

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceNames.h, строка 79 · function

```
TArray<FName>::RangedForIteratorType FDataLayerInstanceNames::begin()
```

Возвращает результат DataLayers.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает DataLayers.begin()
```

<a id="sym-1390533"></a>

## FDataLayerInstanceNames::begin

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceNames.h, строка 80 · function

```
TArray<FName>::RangedForConstIteratorType FDataLayerInstanceNames::begin() const
```

Возвращает результат DataLayers.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает DataLayers.begin()
```

<a id="sym-1390534"></a>

## FDataLayerInstanceNames::end

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceNames.h, строка 81 · function

```
TArray<FName>::RangedForIteratorType FDataLayerInstanceNames::end()
```

Возвращает результат DataLayers.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает DataLayers.end()
```

<a id="sym-1390535"></a>

## FDataLayerInstanceNames::end

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceNames.h, строка 82 · function

```
TArray<FName>::RangedForConstIteratorType FDataLayerInstanceNames::end() const
```

Возвращает результат DataLayers.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает DataLayers.end()
```

<a id="sym-1390536"></a>

## FDataLayerInstanceNames::rbegin

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceNames.h, строка 83 · function

```
TArray<FName>::RangedForReverseIteratorType FDataLayerInstanceNames::rbegin()
```

Возвращает результат DataLayers.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает DataLayers.rbegin()
```

<a id="sym-1390537"></a>

## FDataLayerInstanceNames::rbegin

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceNames.h, строка 84 · function

```
TArray<FName>::RangedForConstReverseIteratorType FDataLayerInstanceNames::rbegin() const
```

Возвращает результат DataLayers.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает DataLayers.rbegin()
```

<a id="sym-1390538"></a>

## FDataLayerInstanceNames::rend

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceNames.h, строка 85 · function

```
TArray<FName>::RangedForReverseIteratorType FDataLayerInstanceNames::rend()
```

Возвращает результат DataLayers.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает DataLayers.rend()
```

<a id="sym-1390539"></a>

## FDataLayerInstanceNames::rend

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceNames.h, строка 86 · function

```
TArray<FName>::RangedForConstReverseIteratorType FDataLayerInstanceNames::rend() const
```

Возвращает результат DataLayers.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает DataLayers.rend()
```

<a id="sym-1390540"></a>

## FDataLayerInstanceNames::GetNonExternalDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceNames.h, строка 88 · function

```
TArrayView<const FName> FDataLayerInstanceNames::GetNonExternalDataLayers() const
```

AST · строки 88–95

```
90 Объявляет — static TArray<FName> EmptyArray;
91 Вызывает check(!bIsFirstDataLayerExternal || !DataLayers.IsEmpty())
92 Объявляет — const int32 Offset = bIsFirstDataLayerExternal ? 1 : 0;
93 Объявляет — const int32 NonExternalDataLayersCount = DataLayers.Num() - Offset;
94 Возвращает NonExternalDataLayersCount > 0 ? MakeArrayView(&DataLayers[Offset], NonExternalDataLayersCount) : EmptyArray
```

<a id="sym-1390541"></a>

## FDataLayerInstanceNames::Num

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceNames.h, строка 97 · function

```
int32 FDataLayerInstanceNames::Num() const
```

Возвращает результат DataLayers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает DataLayers.Num()
```

<a id="sym-1390542"></a>

## FDataLayerInstanceNames::IsEmpty

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceNames.h, строка 98 · function

```
bool FDataLayerInstanceNames::IsEmpty() const
```

Возвращает результат DataLayers.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает DataLayers.IsEmpty()
```

<a id="sym-1390543"></a>

## FDataLayerInstanceNames::Contains

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceNames.h, строка 99 · function

```
bool FDataLayerInstanceNames::Contains(FName InDataLayer) const
```

Возвращает результат DataLayers.Contains с аргументами InDataLayer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает DataLayers.Contains(InDataLayer)
```

<a id="sym-1390544"></a>

## FDataLayerInstanceNames::HasExternalDataLayer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceNames.h, строка 100 · function

```
bool FDataLayerInstanceNames::HasExternalDataLayer() const
```

AST · строки 100–100

```
100 Возвращает bIsFirstDataLayerExternal
```

<a id="sym-1390545"></a>

## FDataLayerInstanceNames::ToArray

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceNames.h, строка 101 · function

```
const TArray<FName> & FDataLayerInstanceNames::ToArray() const
```

Границы Ctags · строки 101–101

```
101 Возвращает DataLayers
```

<a id="sym-1390546"></a>

## FDataLayerInstanceNames::Initialize

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceNames.h, строка 105 · function

```
void FDataLayerInstanceNames::Initialize(TArrayView<const FName> InNonExternalDataLayers,FName InExternalDataLayer)
```

AST · строки 105–124

```
107 Ветка препроцессора — #if WITH_EDITOR
108   Записывает в bIsForcedEmptyNonExternalDataLayers значение false
110 Записывает в bIsFirstDataLayerExternal значение !InExternalDataLayer.IsNone()
112 Вызывает DataLayers.Reserve(InNonExternalDataLayers.Num() + (bIsFirstDataLayerExternal ? 1 : 0))
113 Если (bIsFirstDataLayerExternal)
115   Вызывает DataLayers.Add(InExternalDataLayer)
117 Перебор — for (FName DataLayer : InNonExternalDataLayers)
119   Если (DataLayer != InExternalDataLayer)
121     Вызывает DataLayers.AddUnique(DataLayer)
```

<a id="sym-1390547"></a>

## FDataLayerInstanceNames::IsForcedEmptyNonExternalDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceNames.h, строка 127 · function

```
bool FDataLayerInstanceNames::IsForcedEmptyNonExternalDataLayers() const
```

AST · строки 127–127

```
127 Возвращает bIsForcedEmptyNonExternalDataLayers
```

<a id="sym-1390548"></a>

## FDataLayerInstanceNames::ForceEmptyNonExternalDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceNames.h, строка 128 · function

```
void FDataLayerInstanceNames::ForceEmptyNonExternalDataLayers()
```

AST · строки 128–139

```
130 Записывает в bIsForcedEmptyNonExternalDataLayers значение true
131 Если (bIsFirstDataLayerExternal)
133   Записывает в DataLayers значение { DataLayers[0] }
135 Иначе
137   Вызывает DataLayers.Empty()
```

<a id="sym-1390549"></a>

## UDataLayerInstancePrivate::MakeName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstancePrivate.h, строка 16 · prototype

```
FName UDataLayerInstancePrivate::MakeName()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361669)

<a id="sym-1390550"></a>

## UDataLayerInstancePrivate::OnCreated

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstancePrivate.h, строка 17 · prototype

```
void UDataLayerInstancePrivate::OnCreated()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361670)

<a id="sym-1390551"></a>

## UDataLayerInstancePrivate::CanEditChange

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstancePrivate.h, строка 20 · prototype

```
bool UDataLayerInstancePrivate::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361675)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1390552"></a>

## UDataLayerInstancePrivate::IsReadOnly

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstancePrivate.h, строка 24 · prototype

```
bool UDataLayerInstancePrivate::IsReadOnly(FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361671)

Комментарий исходника

```
~ Begin UDataLayerInstance Interface
```

<a id="sym-1390553"></a>

## UDataLayerInstancePrivate::SupportsActorFilters

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstancePrivate.h, строка 25 · function

```
bool UDataLayerInstancePrivate::SupportsActorFilters() const
```

AST · строки 25–25

```
25 Возвращает GetAsset()->SupportsActorFilters()
```

<a id="sym-1390554"></a>

## UDataLayerInstancePrivate::IsIncludedInActorFilterDefault

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstancePrivate.h, строка 26 · function

```
bool UDataLayerInstancePrivate::IsIncludedInActorFilterDefault() const
```

AST · строки 26–26

```
26 Возвращает bIsIncludedInActorFilterDefault
```

<a id="sym-1390555"></a>

## UDataLayerInstancePrivate::CanEditDataLayerShortName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstancePrivate.h, строка 27 · function

```
bool UDataLayerInstancePrivate::CanEditDataLayerShortName() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-1390556"></a>

## UDataLayerInstancePrivate::CanAddActor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstancePrivate.h, строка 28 · prototype

```
bool UDataLayerInstancePrivate::CanAddActor(AActor * InActor,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361673)

<a id="sym-1390557"></a>

## UDataLayerInstancePrivate::GetAsset

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstancePrivate.h, строка 33 · function

```
const UDataLayerAsset * UDataLayerInstancePrivate::GetAsset() const
```

AST · строки 33–33

```
33 Возвращает DataLayerAsset
```

<a id="sym-1390558"></a>

## UDataLayerInstancePrivate::GetType

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstancePrivate.h, строка 34 · function

```
EDataLayerType UDataLayerInstancePrivate::GetType() const
```

Возвращает результат DataLayerAsset->GetType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает DataLayerAsset->GetType()
```

<a id="sym-1390559"></a>

## UDataLayerInstancePrivate::IsRuntime

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstancePrivate.h, строка 35 · function

```
bool UDataLayerInstancePrivate::IsRuntime() const
```

Возвращает результат DataLayerAsset->IsRuntime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает DataLayerAsset->IsRuntime()
```

<a id="sym-1390560"></a>

## UDataLayerInstancePrivate::GetDebugColor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstancePrivate.h, строка 36 · function

```
FColor UDataLayerInstancePrivate::GetDebugColor() const
```

Возвращает результат DataLayerAsset->GetDebugColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает DataLayerAsset->GetDebugColor()
```

<a id="sym-1390561"></a>

## UDataLayerInstancePrivate::GetDataLayerShortName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstancePrivate.h, строка 37 · function

```
FString UDataLayerInstancePrivate::GetDataLayerShortName() const
```

AST · строки 37–37

```
37 Возвращает ShortName
```

<a id="sym-1390562"></a>

## UDataLayerInstancePrivate::GetDataLayerFullName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstancePrivate.h, строка 38 · function

```
FString UDataLayerInstancePrivate::GetDataLayerFullName() const
```

Возвращает результат DataLayerAsset->GetPathName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает DataLayerAsset->GetPathName()
```

<a id="sym-1390563"></a>

## UDataLayerInstancePrivate::PerformAddActor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstancePrivate.h, строка 44 · prototype

```
bool UDataLayerInstancePrivate::PerformAddActor(AActor * InActor) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361672)

Комментарий исходника

```
~ Begin UDataLayerInstance Interface
```

<a id="sym-1390564"></a>

## UDataLayerInstancePrivate::PerformRemoveActor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstancePrivate.h, строка 45 · prototype

```
bool UDataLayerInstancePrivate::PerformRemoveActor(AActor * InActor) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361674)

<a id="sym-1390565"></a>

## UDataLayerInstancePrivate::PerformSetDataLayerShortName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstancePrivate.h, строка 46 · function

```
void UDataLayerInstancePrivate::PerformSetDataLayerShortName(const FString & InNewShortName)
```

Выполняет присваивание ShortName из InNewShortName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–46

```
46 Записывает в ShortName значение InNewShortName
```

<a id="sym-1390566"></a>

## IDataLayerInstanceProvider::GetDataLayerInstances

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceProviderInterface.h, строка 23 · prototype

```
TSet<TObjectPtr<UDataLayerInstance>> & IDataLayerInstanceProvider::GetDataLayerInstances()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390567"></a>

## IDataLayerInstanceProvider::GetDataLayerInstances

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceProviderInterface.h, строка 24 · prototype

```
const TSet<TObjectPtr<UDataLayerInstance>> & IDataLayerInstanceProvider::GetDataLayerInstances() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390568"></a>

## IDataLayerInstanceProvider::GetRootExternalDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceProviderInterface.h, строка 25 · prototype

```
const UExternalDataLayerInstance * IDataLayerInstanceProvider::GetRootExternalDataLayerInstance() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390569"></a>

## IDataLayerInstanceProvider::GetRootExternalDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceProviderInterface.h, строка 26 · prototype

```
const UExternalDataLayerAsset * IDataLayerInstanceProvider::GetRootExternalDataLayerAsset() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361677)

<a id="sym-1390570"></a>

## UDataLayerInstanceWithAsset::CanEditChange

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 17 · prototype

```
bool UDataLayerInstanceWithAsset::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361693)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-1390571"></a>

## UDataLayerInstanceWithAsset::PreEditUndo

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 18 · prototype

```
void UDataLayerInstanceWithAsset::PreEditUndo()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361696)

<a id="sym-1390572"></a>

## UDataLayerInstanceWithAsset::PostEditUndo

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 19 · prototype

```
void UDataLayerInstanceWithAsset::PostEditUndo()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361697)

<a id="sym-1390573"></a>

## UDataLayerInstanceWithAsset::PostEditChangeProperty

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 20 · prototype

```
void UDataLayerInstanceWithAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361692)

<a id="sym-1390574"></a>

## UDataLayerInstanceWithAsset::IsReadOnly

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 24 · prototype

```
bool UDataLayerInstanceWithAsset::IsReadOnly(FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361684)

Комментарий исходника

```
~ Begin UDataLayerInstance interface
```

<a id="sym-1390575"></a>

## UDataLayerInstanceWithAsset::CanAddActor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 25 · prototype

```
bool UDataLayerInstanceWithAsset::CanAddActor(AActor * InActor,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361686)

<a id="sym-1390576"></a>

## UDataLayerInstanceWithAsset::CanRemoveActor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 26 · prototype

```
bool UDataLayerInstanceWithAsset::CanRemoveActor(AActor * InActor,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361688)

<a id="sym-1390577"></a>

## UDataLayerInstanceWithAsset::CanBeInActorEditorContext

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 27 · prototype

```
bool UDataLayerInstanceWithAsset::CanBeInActorEditorContext() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361685)

<a id="sym-1390578"></a>

## UDataLayerInstanceWithAsset::SupportsActorFilters

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 28 · prototype

```
bool UDataLayerInstanceWithAsset::SupportsActorFilters() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361694)

<a id="sym-1390579"></a>

## UDataLayerInstanceWithAsset::IsIncludedInActorFilterDefault

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 29 · prototype

```
bool UDataLayerInstanceWithAsset::IsIncludedInActorFilterDefault() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361695)

<a id="sym-1390580"></a>

## UDataLayerInstanceWithAsset::Validate

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 30 · prototype

```
bool UDataLayerInstanceWithAsset::Validate(IStreamingGenerationErrorHandler * ErrorHandler) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361690)

<a id="sym-1390581"></a>

## UDataLayerInstanceWithAsset::GetRootExternalDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 31 · prototype

```
const UExternalDataLayerInstance * UDataLayerInstanceWithAsset::GetRootExternalDataLayerInstance() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361680)

<a id="sym-1390582"></a>

## UDataLayerInstanceWithAsset::GetDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 34 · function

```
const UDataLayerAsset * UDataLayerInstanceWithAsset::GetDataLayerAsset(const UDataLayerAsset * Asset)
```

AST · строки 34–34

```
34 Возвращает Asset
```

<a id="sym-1390583"></a>

## UDataLayerInstanceWithAsset::MakeName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 35 · prototype

```
FName UDataLayerInstanceWithAsset::MakeName(const UDataLayerAsset * InDataLayerAsset)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361681)

<a id="sym-1390584"></a>

## UDataLayerInstanceWithAsset::GetDataLayerInstanceClass

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 36 · prototype

```
TSubclassOf<UDataLayerInstanceWithAsset> UDataLayerInstanceWithAsset::GetDataLayerInstanceClass()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361682)

<a id="sym-1390585"></a>

## UDataLayerInstanceWithAsset::OnCreated

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 37 · prototype

```
void UDataLayerInstanceWithAsset::OnCreated(const UDataLayerAsset * Asset)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361683)

<a id="sym-1390586"></a>

## UDataLayerInstanceWithAsset::CanEditDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 38 · function

```
bool UDataLayerInstanceWithAsset::CanEditDataLayerAsset() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-1390587"></a>

## UDataLayerInstanceWithAsset::GetOuterWorld

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 42 · prototype

```
UWorld * UDataLayerInstanceWithAsset::GetOuterWorld() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361679)

Комментарий исходника

```
~ Begin UDataLayerInstance interface
```

<a id="sym-1390588"></a>

## UDataLayerInstanceWithAsset::GetAsset

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 43 · function

```
const UDataLayerAsset * UDataLayerInstanceWithAsset::GetAsset() const
```

AST · строки 43–43

```
43 Возвращает DataLayerAsset
```

<a id="sym-1390589"></a>

## UDataLayerInstanceWithAsset::GetType

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 44 · function

```
EDataLayerType UDataLayerInstanceWithAsset::GetType() const
```

AST · строки 44–44

```
44 Возвращает DataLayerAsset ? DataLayerAsset->GetType() : EDataLayerType::Unknown
```

<a id="sym-1390590"></a>

## UDataLayerInstanceWithAsset::IsRuntime

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 45 · function

```
bool UDataLayerInstanceWithAsset::IsRuntime() const
```

AST · строки 45–45

```
45 Возвращает DataLayerAsset && DataLayerAsset->IsRuntime()
```

<a id="sym-1390591"></a>

## UDataLayerInstanceWithAsset::IsClientOnly

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 46 · function

```
bool UDataLayerInstanceWithAsset::IsClientOnly() const
```

AST · строки 46–46

```
46 Возвращает DataLayerAsset && DataLayerAsset->IsClientOnly()
```

<a id="sym-1390592"></a>

## UDataLayerInstanceWithAsset::IsServerOnly

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 47 · function

```
bool UDataLayerInstanceWithAsset::IsServerOnly() const
```

AST · строки 47–47

```
47 Возвращает DataLayerAsset && DataLayerAsset->IsServerOnly()
```

<a id="sym-1390593"></a>

## UDataLayerInstanceWithAsset::GetDebugColor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 48 · function

```
FColor UDataLayerInstanceWithAsset::GetDebugColor() const
```

AST · строки 48–48

```
48 Возвращает DataLayerAsset ? DataLayerAsset->GetDebugColor() : FColor::Black
```

<a id="sym-1390594"></a>

## UDataLayerInstanceWithAsset::GetDataLayerShortName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 49 · function

```
FString UDataLayerInstanceWithAsset::GetDataLayerShortName() const
```

AST · строки 49–49

```
49 Возвращает DataLayerAsset ? DataLayerAsset->GetName() : GetFName().ToString()
```

<a id="sym-1390595"></a>

## UDataLayerInstanceWithAsset::GetDataLayerFullName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 50 · function

```
FString UDataLayerInstanceWithAsset::GetDataLayerFullName() const
```

AST · строки 50–50

```
50 Возвращает DataLayerAsset ? DataLayerAsset->GetPathName() : GetFName().ToString()
```

<a id="sym-1390596"></a>

## UDataLayerInstanceWithAsset::PerformAddActor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 55 · prototype

```
bool UDataLayerInstanceWithAsset::PerformAddActor(AActor * InActor) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361687)

<a id="sym-1390597"></a>

## UDataLayerInstanceWithAsset::PerformRemoveActor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerInstanceWithAsset.h, строка 56 · prototype

```
bool UDataLayerInstanceWithAsset::PerformRemoveActor(AActor * InActor) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361689)

<a id="sym-1390598"></a>

## UDataLayerLoadingPolicy::ResolveIsLoadedInEditor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerLoadingPolicy.h, строка 20 · prototype

```
UE_API bool UDataLayerLoadingPolicy::ResolveIsLoadedInEditor(TArray<const UDataLayerInstance * > & InDataLayers) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361699)

<a id="sym-1390599"></a>

## UDataLayerLoadingPolicy::GetDataLayersLogicOperator

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerLoadingPolicy.h, строка 23 · prototype

```
UE_API EWorldPartitionDataLayersLogicOperator UDataLayerLoadingPolicy::GetDataLayersLogicOperator() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361698)

<a id="sym-1390600"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 26 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnDataLayerInstanceRuntimeStateChanged,const UDataLayerInstance *,DataLayer,EDataLayerRuntimeState,State)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDataLayerInstanceRuntimeStateChanged,const UDataLayerInstance *,DataLayer,EDataLayerRuntimeState,State). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1390601"></a>

## FDataLayersEditorBroadcast::Get

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 32 · prototype

```
FDataLayersEditorBroadcast & FDataLayersEditorBroadcast::Get()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361762)

<a id="sym-1390602"></a>

## FDataLayersEditorBroadcast::StaticOnActorDataLayersEditorLoadingStateChanged

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 33 · prototype

```
void FDataLayersEditorBroadcast::StaticOnActorDataLayersEditorLoadingStateChanged(bool bIsFromUserChange)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361763)

<a id="sym-1390603"></a>

## FDataLayersEditorBroadcast::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 35 · prototype

```
FDataLayersEditorBroadcast::DECLARE_EVENT_OneParam(FDataLayersEditorBroadcast,FOnActorDataLayersEditorLoadingStateChanged,bool)
```

Явное объявление · строки 35–35

```
Объявляет событие. Аргументы объявления — (FDataLayersEditorBroadcast,FOnActorDataLayersEditorLoadingStateChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1390604"></a>

## FDataLayersEditorBroadcast::OnActorDataLayersEditorLoadingStateChanged

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 36 · function

```
FOnActorDataLayersEditorLoadingStateChanged & FDataLayersEditorBroadcast::OnActorDataLayersEditorLoadingStateChanged()
```

Границы Ctags · строки 36–36

```
36 Возвращает DataLayerEditorLoadingStateChanged
```

<a id="sym-1390605"></a>

## UDataLayerManager::GetDataLayerManager

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 52 · function

```
UDataLayerManager * UDataLayerManager::GetDataLayerManager(const T * InObject)
```

AST · строки 52–56

```
54 Объявляет — UWorldPartition* WorldPartition = IsValid(InObject) ? FWorldPartitionHelpers::GetWorldPartition(InObject) : nullptr;
55 Возвращает WorldPartition ? WorldPartition->GetDataLayerManager() : nullptr
```

<a id="sym-1390606"></a>

## UDataLayerManager::GetDataLayerInstances

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 62 · prototype

```
TArray<UDataLayerInstance * > UDataLayerManager::GetDataLayerInstances() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361714)

Комментарий исходника

```
Returns all Data Layer instances.
```

<a id="sym-1390607"></a>

## UDataLayerManager::GetDataLayerInstanceFromAsset

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 66 · prototype

```
const UDataLayerInstance * UDataLayerManager::GetDataLayerInstanceFromAsset(const UDataLayerAsset * InDataLayerAsset) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361716)

Комментарий исходника

```
Returns the Data Layer instance referencing the provided Data Layer asset (if any).
```

<a id="sym-1390608"></a>

## UDataLayerManager::GetDataLayerInstanceFromName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 70 · prototype

```
const UDataLayerInstance * UDataLayerManager::GetDataLayerInstanceFromName(const FName & InDataLayerInstanceName) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361717)

Комментарий исходника

```
Returns the Data Layer instance matching the provided Data Layer instance name (if any).
```

<a id="sym-1390609"></a>

## UDataLayerManager::SetDataLayerInstanceRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 82 · prototype

```
bool UDataLayerManager::SetDataLayerInstanceRuntimeState(const UDataLayerInstance * InDataLayerInstance,EDataLayerRuntimeState InState,bool bInIsRecursive=false)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361719)

Комментарий исходника

```
Changes the Data Layer instance runtime state.
If recursive is set to true, the runtime state will also be applied to all child Data Layer instances.
Note:
 - Changing the runtime state of a Client-Only Data Layer instance must be done on the client side or else it will have no effect.
 - Changing the runtime state of a Server-Only Data Layer instance can only be done on the server side or else it will have no effect.
 - Changing the runtime state of a runtime Data Layer instance (with no Load Filter set on the asset) must be done on the server side 
   or else it will have no effect. The runtime state will then be replicated on the client.
(see Data Layer asset Load Filter for more details)
```

<a id="sym-1390610"></a>

## UDataLayerManager::SetDataLayerRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 94 · prototype

```
bool UDataLayerManager::SetDataLayerRuntimeState(const UDataLayerAsset * InDataLayerAsset,EDataLayerRuntimeState InState,bool bInIsRecursive=false)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361720)

Комментарий исходника

```
Finds a matching Data Layer instance referencing the provided Data Layer asset and changes its runtime state (if any).
If recursive is set to true, the runtime state will also be applied to all child Data Layer instances.
Note:
 - Changing the runtime state of a Client-Only Data Layer instance must be done on the client side or else it will have no effect.
 - Changing the runtime state of a Server-Only Data Layer instance can only be done on the server side or else it will have no effect.
 - Changing the runtime state of a runtime Data Layer instance (with no Load Filter set on the asset) must be done on the server side
   or else it will have no effect. The runtime state will then be replicated on the client.
(see Data Layer asset Load Filter for more details)
```

<a id="sym-1390611"></a>

## UDataLayerManager::GetDataLayerInstanceRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 98 · prototype

```
EDataLayerRuntimeState UDataLayerManager::GetDataLayerInstanceRuntimeState(const UDataLayerInstance * InDataLayerInstance) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361722)

Комментарий исходника

```
Returns the Data Layer instance runtime state.
```

<a id="sym-1390612"></a>

## UDataLayerManager::GetDataLayerInstanceEffectiveRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 102 · prototype

```
EDataLayerRuntimeState UDataLayerManager::GetDataLayerInstanceEffectiveRuntimeState(const UDataLayerInstance * InDataLayerInstance) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361723)

Комментарий исходника

```
Finds a matching Data Layer instance referencing the provided Data Layer asset and returns the Data Layer Instance runtime state.
```

<a id="sym-1390613"></a>

## UDataLayerManager::GetDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 111 · prototype

```
const UDataLayerInstance * UDataLayerManager::GetDataLayerInstance(const T & InDataLayerIdentifier) const
```

[Разбор связанной реализации](symbols-1391.md#sym-1390652)

<a id="sym-1390614"></a>

## UDataLayerManager::GetDataLayerInstances

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 114 · prototype

```
TArray<const UDataLayerInstance * > UDataLayerManager::GetDataLayerInstances(const TArray<T> & InDataLayerIdentifiers) const
```

[Разбор связанной реализации](symbols-1391.md#sym-1390653)

<a id="sym-1390615"></a>

## UDataLayerManager::GetDataLayerInstanceNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 118 · prototype

```
TArray<FName> UDataLayerManager::GetDataLayerInstanceNames(const TArray<T> & InDataLayerIdentifiers) const
```

[Разбор связанной реализации](symbols-1391.md#sym-1390616)

<a id="sym-1390616"></a>

## UDataLayerManager::GetDataLayerInstanceNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 122 · function

```
TArray<FName> UDataLayerManager::GetDataLayerInstanceNames(const TArray<T> & InDataLayerIdentifiers) const
```

AST · строки 122–122

```
122 Возвращает {}
```

<a id="sym-1390617"></a>

## UDataLayerManager::ForEachDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 125 · prototype

```
void UDataLayerManager::ForEachDataLayerInstance(TFunctionRef<bool (UDataLayerInstance *)> Func)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361739)

<a id="sym-1390618"></a>

## UDataLayerManager::ForEachDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 126 · prototype

```
void UDataLayerManager::ForEachDataLayerInstance(TFunctionRef<bool (UDataLayerInstance *)> Func) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361741)

<a id="sym-1390619"></a>

## UDataLayerManager::GetEffectiveActiveDataLayerNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 129 · prototype

```
const TSet<FName> & UDataLayerManager::GetEffectiveActiveDataLayerNames() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361724)

Комментарий исходника

```
~ Begin Runtime State
```

<a id="sym-1390620"></a>

## UDataLayerManager::GetEffectiveLoadedDataLayerNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 130 · prototype

```
const TSet<FName> & UDataLayerManager::GetEffectiveLoadedDataLayerNames() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361725)

<a id="sym-1390621"></a>

## UDataLayerManager::IsAnyDataLayerInEffectiveRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 131 · prototype

```
bool UDataLayerManager::IsAnyDataLayerInEffectiveRuntimeState(TArrayView<const FName> InDataLayerNames,EDataLayerRuntimeState InState) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361726)

<a id="sym-1390622"></a>

## UDataLayerManager::IsAllDataLayerInEffectiveRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 132 · prototype

```
bool UDataLayerManager::IsAllDataLayerInEffectiveRuntimeState(TArrayView<const FName> InDataLayerNames,EDataLayerRuntimeState InState) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361728)

<a id="sym-1390623"></a>

## UDataLayerManager::UDataLayerManager

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 137 · prototype

```
UDataLayerManager::UDataLayerManager()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361709)

Комментарий исходника

```
~ Begin Initialization/Deinitialization
```

<a id="sym-1390624"></a>

## UDataLayerManager::Initialize

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 138 · prototype

```
void UDataLayerManager::Initialize()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361710)

<a id="sym-1390625"></a>

## UDataLayerManager::DeInitialize

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 139 · prototype

```
void UDataLayerManager::DeInitialize()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361712)

<a id="sym-1390626"></a>

## UDataLayerManager::DrawDataLayersStatus

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 143 · prototype

```
void UDataLayerManager::DrawDataLayersStatus(UCanvas * Canvas,FVector2D & Offset) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361731)

Комментарий исходника

```
~ Begin Debugging
```

<a id="sym-1390627"></a>

## UDataLayerManager::DumpDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 144 · prototype

```
void UDataLayerManager::DumpDataLayers(FOutputDevice & OutputDevice) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361730)

<a id="sym-1390628"></a>

## UDataLayerManager::ConvertArgsToDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 145 · prototype

```
TArray<UDataLayerInstance * > UDataLayerManager::ConvertArgsToDataLayers(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361737)

<a id="sym-1390629"></a>

## UDataLayerManager::GetWorldDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 148 · prototype

```
AWorldDataLayers * UDataLayerManager::GetWorldDataLayers() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361713)

<a id="sym-1390630"></a>

## UDataLayerManager::GetDataLayerInstanceFromAssetName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 149 · prototype

```
const UDataLayerInstance * UDataLayerManager::GetDataLayerInstanceFromAssetName(const FName & InDataLayerAssetPathName) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361718)

<a id="sym-1390631"></a>

## UDataLayerManager::BroadcastOnDataLayerInstanceRuntimeStateChanged

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 150 · prototype

```
void UDataLayerManager::BroadcastOnDataLayerInstanceRuntimeStateChanged(const UDataLayerInstance * InDataLayer,EDataLayerRuntimeState InState)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361721)

<a id="sym-1390632"></a>

## UDataLayerManager::IsAnyDataLayerInEffectiveRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 151 · prototype

```
bool UDataLayerManager::IsAnyDataLayerInEffectiveRuntimeState(TArrayView<const FName> InDataLayerNames,EDataLayerRuntimeState InState,const FWorldDataLayersEffectiveStates & InEffectiveStates)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361727)

<a id="sym-1390633"></a>

## UDataLayerManager::IsAllDataLayerInEffectiveRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 152 · prototype

```
bool UDataLayerManager::IsAllDataLayerInEffectiveRuntimeState(TArrayView<const FName> InDataLayerNames,EDataLayerRuntimeState InState,const FWorldDataLayersEffectiveStates & InEffectiveStates)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361729)

<a id="sym-1390634"></a>

## UDataLayerManager::PushActorEditorContext

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 181 · prototype

```
void UDataLayerManager::PushActorEditorContext(bool bDuplicateContext) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361748)

Комментарий исходника

```
~ Begin Editor Context
```

<a id="sym-1390635"></a>

## UDataLayerManager::PopActorEditorContext

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 182 · prototype

```
void UDataLayerManager::PopActorEditorContext() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361749)

<a id="sym-1390636"></a>

## UDataLayerManager::GetActorEditorContextDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 183 · prototype

```
TArray<UDataLayerInstance * > UDataLayerManager::GetActorEditorContextDataLayers() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361750)

<a id="sym-1390637"></a>

## UDataLayerManager::GetActorEditorContextWorldDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 184 · prototype

```
TArray<AWorldDataLayers * > UDataLayerManager::GetActorEditorContextWorldDataLayers() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361747)

<a id="sym-1390638"></a>

## UDataLayerManager::GetDataLayerEditorContextHash

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 185 · prototype

```
uint32 UDataLayerManager::GetDataLayerEditorContextHash() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361751)

<a id="sym-1390639"></a>

## UDataLayerManager::CanResolveDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 189 · prototype

```
bool UDataLayerManager::CanResolveDataLayers() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361752)

Комментарий исходника

```
~ Begin WorldPartitionActorDescInstance
```

<a id="sym-1390640"></a>

## UDataLayerManager::ResolveActorDescContainersDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 190 · prototype

```
void UDataLayerManager::ResolveActorDescContainersDataLayers() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361754)

<a id="sym-1390641"></a>

## UDataLayerManager::OnActorDescContainerInstanceInitialized

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 192 · prototype

```
void UDataLayerManager::OnActorDescContainerInstanceInitialized(UActorDescContainerInstance * InActorDescContainerInstance)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361753)

<a id="sym-1390642"></a>

## UDataLayerManager::ResolveActorDescContainerInstanceDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 193 · prototype

```
void UDataLayerManager::ResolveActorDescContainerInstanceDataLayers(UActorDescContainerInstance * InActorDescContainerInstance) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361756)

<a id="sym-1390643"></a>

## UDataLayerManager::ResolveActorDescInstanceDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 194 · prototype

```
void UDataLayerManager::ResolveActorDescInstanceDataLayers(FWorldPartitionActorDescInstance * InActorDescInstance) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361757)

<a id="sym-1390644"></a>

## UDataLayerManager::ResolveActorDescContainerInstanceDataLayersInternal

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 195 · prototype

```
void UDataLayerManager::ResolveActorDescContainerInstanceDataLayersInternal(UActorDescContainerInstance * InActorDescContainerInstance,FWorldPartitionActorDescInstance * InActorDescInstance) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361758)

<a id="sym-1390645"></a>

## UDataLayerManager::LoadWorldDataLayersActor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 196 · prototype

```
FWorldPartitionReference UDataLayerManager::LoadWorldDataLayersActor(UActorDescContainerInstance * InActorDescContainerInstance)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361755)

<a id="sym-1390646"></a>

## UDataLayerManager::GetDataLayerLoadingPolicyClass

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 201 · prototype

```
TSubclassOf<UDataLayerLoadingPolicy> UDataLayerManager::GetDataLayerLoadingPolicyClass() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361742)

Комментарий исходника

```
~ Begin Editor loading
```

<a id="sym-1390647"></a>

## UDataLayerManager::ResolveIsLoadedInEditor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 202 · prototype

```
bool UDataLayerManager::ResolveIsLoadedInEditor(const TArray<FName> & InDataLayerInstanceNames) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361759)

<a id="sym-1390648"></a>

## UDataLayerManager::GetDataLayerInstanceWithAssetClass

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 205 · prototype

```
TSubclassOf<UDataLayerInstanceWithAsset> UDataLayerManager::GetDataLayerInstanceWithAssetClass()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361743)

<a id="sym-1390649"></a>

## UDataLayerManager::GetRuntimeDataLayerInstances

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 208 · prototype

```
TArray<const UDataLayerInstance * > UDataLayerManager::GetRuntimeDataLayerInstances(const TArray<FName> & InDataLayerInstanceNames) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361761)

Комментарий исходника

```
Helper
```

<a id="sym-1390650"></a>

## UDataLayerManager::UpdateDataLayerEditorPerProjectUserSettings

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 211 · prototype

```
void UDataLayerManager::UpdateDataLayerEditorPerProjectUserSettings() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361744)

Комментарий исходника

```
~ Begin User settings
```

<a id="sym-1390651"></a>

## UDataLayerManager::GetUserLoadedInEditorStates

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 212 · prototype

```
void UDataLayerManager::GetUserLoadedInEditorStates(TArray<const UDataLayerInstance * > & OutDataLayersLoadedInEditor,TArray<const UDataLayerInstance * > & OutDataLayersNotLoadedInEditor) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361745)

<a id="sym-1390652"></a>

## UDataLayerManager::GetDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 258 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const UDataLayerInstance * UDataLayerManager::GetDataLayerInstance(const T & InDataLayerIdentifier) const
```

AST · строки 258–262

```
260 Объявляет — AWorldDataLayers* WorldDataLayers = GetWorldDataLayers();
261 Возвращает WorldDataLayers ? WorldDataLayers->GetDataLayerInstance(InDataLayerIdentifier) : nullptr
```

<a id="sym-1390653"></a>

## UDataLayerManager::GetDataLayerInstances

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 265 · function

```
TArray<const UDataLayerInstance * > UDataLayerManager::GetDataLayerInstances(const TArray<T> & InDataLayerIdentifiers) const
```

AST · строки 265–270

```
267 Объявляет — static TArray<const UDataLayerInstance*> EmptyArray;
268 Объявляет — AWorldDataLayers* WorldDataLayers = GetWorldDataLayers();
269 Возвращает WorldDataLayers ? WorldDataLayers->GetDataLayerInstances(InDataLayerIdentifiers) : EmptyArray
```

<a id="sym-1390654"></a>

## UDataLayerManager::GetDataLayerInstanceNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerManager.h, строка 275 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TArray<FName> UDataLayerManager::GetDataLayerInstanceNames(const TArray<T> & InDataLayerIdentifiers) const
```

AST · строки 275–280

```
277 Объявляет — static TArray<FName> EmptyArray;
278 Объявляет — AWorldDataLayers* WorldDataLayers = GetWorldDataLayers();
279 Возвращает WorldDataLayers ? WorldDataLayers->GetDataLayerInstanceNames(InDataLayerIdentifiers) : EmptyArray
```

<a id="sym-1390655"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 17 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnDataLayerRuntimeStateChanged,const UDataLayerInstance *,DataLayer,EDataLayerRuntimeState,State)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDataLayerRuntimeStateChanged,const UDataLayerInstance *,DataLayer,EDataLayerRuntimeState,State). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1390656"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 20 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnWorldDataLayersPostRegister,AWorldDataLayers *)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWorldDataLayersPostRegister,AWorldDataLayers *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1390657"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 21 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnWorldDataLayersPreUnregister,AWorldDataLayers *)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWorldDataLayersPreUnregister,AWorldDataLayers *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1390658"></a>

## UDataLayerSubsystem::DoesSupportWorldType

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 31 · prototype

```
bool UDataLayerSubsystem::DoesSupportWorldType(const EWorldType::Type WorldType) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361764)

<a id="sym-1390659"></a>

## UDataLayerSubsystem::GetDataLayerInstanceFromAsset

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 39 · prototype

```
UDataLayerInstance * UDataLayerSubsystem::GetDataLayerInstanceFromAsset(const UDataLayerAsset * InDataLayerAsset) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361779)

Комментарий исходника

```
Find a Data Layer by its asset.
```

<a id="sym-1390660"></a>

## UDataLayerSubsystem::GetDataLayerInstanceRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 43 · prototype

```
EDataLayerRuntimeState UDataLayerSubsystem::GetDataLayerInstanceRuntimeState(const UDataLayerAsset * InDataLayerAsset) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361769)

<a id="sym-1390661"></a>

## UDataLayerSubsystem::GetDataLayerInstanceEffectiveRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 47 · prototype

```
EDataLayerRuntimeState UDataLayerSubsystem::GetDataLayerInstanceEffectiveRuntimeState(const UDataLayerAsset * InDataLayerAsset) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361770)

<a id="sym-1390662"></a>

## UDataLayerSubsystem::SetDataLayerInstanceRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 52 · prototype

```
void UDataLayerSubsystem::SetDataLayerInstanceRuntimeState(const UDataLayerAsset * InDataLayerAsset,EDataLayerRuntimeState InState,bool bInIsRecursive=false)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361768)

Комментарий исходника

```
Set the Data Layer state using its name.
```

<a id="sym-1390663"></a>

## UDataLayerSubsystem::GetDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 63 · prototype

```
UDataLayerInstance * UDataLayerSubsystem::GetDataLayerInstance(const T & InDataLayerIdentifier,const ULevel * InLevelContext=nullptr) const
```

[Разбор связанной реализации](symbols-1391.md#sym-1390713)

<a id="sym-1390664"></a>

## UDataLayerSubsystem::GetDataLayerInstances

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 67 · prototype

```
TArray<const UDataLayerInstance * > UDataLayerSubsystem::GetDataLayerInstances(const TArray<T> & InDataLayerIdentifiers,const ULevel * InLevelContext=nullptr) const
```

[Разбор связанной реализации](symbols-1391.md#sym-1390715)

<a id="sym-1390665"></a>

## UDataLayerSubsystem::GetDataLayerInstanceNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 71 · prototype

```
TArray<FName> UDataLayerSubsystem::GetDataLayerInstanceNames(const TArray<T> & InDataLayerIdentifiers,const ULevel * InLevelContext=nullptr) const
```

[Разбор связанной реализации](symbols-1391.md#sym-1390714)

<a id="sym-1390666"></a>

## UDataLayerSubsystem::GetDataLayerInstanceFromAssetName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 74 · prototype

```
const UDataLayerInstance * UDataLayerSubsystem::GetDataLayerInstanceFromAssetName(const FName & InDataLayerAssetPathName) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361780)

<a id="sym-1390667"></a>

## UDataLayerSubsystem::SetDataLayerRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 77 · prototype

```
void UDataLayerSubsystem::SetDataLayerRuntimeState(const UDataLayerInstance * InDataLayerInstance,EDataLayerRuntimeState InState,bool bInIsRecursive=false)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361771)

<a id="sym-1390668"></a>

## UDataLayerSubsystem::GetDataLayerRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 80 · prototype

```
EDataLayerRuntimeState UDataLayerSubsystem::GetDataLayerRuntimeState(const UDataLayerInstance * InDataLayer) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361772)

<a id="sym-1390669"></a>

## UDataLayerSubsystem::GetDataLayerRuntimeStateByName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 83 · prototype

```
EDataLayerRuntimeState UDataLayerSubsystem::GetDataLayerRuntimeStateByName(const FName & InDataLayerName) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361773)

<a id="sym-1390670"></a>

## UDataLayerSubsystem::GetDataLayerEffectiveRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 86 · prototype

```
EDataLayerRuntimeState UDataLayerSubsystem::GetDataLayerEffectiveRuntimeState(const UDataLayerInstance * InDataLayer) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361774)

<a id="sym-1390671"></a>

## UDataLayerSubsystem::GetDataLayerEffectiveRuntimeStateByName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 89 · prototype

```
EDataLayerRuntimeState UDataLayerSubsystem::GetDataLayerEffectiveRuntimeStateByName(const FName & InDataLayerName) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361775)

<a id="sym-1390672"></a>

## UDataLayerSubsystem::IsAnyDataLayerInEffectiveRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 92 · prototype

```
bool UDataLayerSubsystem::IsAnyDataLayerInEffectiveRuntimeState(const TArray<FName> & InDataLayerNames,EDataLayerRuntimeState InState) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361776)

<a id="sym-1390673"></a>

## UDataLayerSubsystem::GetEffectiveActiveDataLayerNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 95 · prototype

```
const TSet<FName> & UDataLayerSubsystem::GetEffectiveActiveDataLayerNames() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361766)

<a id="sym-1390674"></a>

## UDataLayerSubsystem::GetEffectiveLoadedDataLayerNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 98 · prototype

```
const TSet<FName> & UDataLayerSubsystem::GetEffectiveLoadedDataLayerNames() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361767)

<a id="sym-1390675"></a>

## UDataLayerSubsystem::GetDataLayerDebugColors

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 101 · function

```
void UDataLayerSubsystem::GetDataLayerDebugColors(TMap<FName,FColor> & OutMapping) const
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1390676"></a>

## UDataLayerSubsystem::DrawDataLayersStatus

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 104 · prototype

```
void UDataLayerSubsystem::DrawDataLayersStatus(UCanvas * Canvas,FVector2D & Offset) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361777)

<a id="sym-1390677"></a>

## UDataLayerSubsystem::DumpDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 107 · prototype

```
void UDataLayerSubsystem::DumpDataLayers(FOutputDevice & OutputDevice) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361778)

<a id="sym-1390678"></a>

## UDataLayerSubsystem::RegisterWorldDataLayer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 110 · function

```
void UDataLayerSubsystem::RegisterWorldDataLayer(AWorldDataLayers * WorldDataLayers)
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-1390679"></a>

## UDataLayerSubsystem::UnregisterWorldDataLayer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 113 · function

```
void UDataLayerSubsystem::UnregisterWorldDataLayer(AWorldDataLayers * WorldDataLayers)
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-1390680"></a>

## UDataLayerSubsystem::ForEachWorldDataLayer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 116 · function

```
void UDataLayerSubsystem::ForEachWorldDataLayer(TFunctionRef<bool (AWorldDataLayers *)> Func)
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-1390681"></a>

## UDataLayerSubsystem::ForEachWorldDataLayer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 119 · function

```
void UDataLayerSubsystem::ForEachWorldDataLayer(TFunctionRef<bool (AWorldDataLayers *)> Func) const
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-1390682"></a>

## UDataLayerSubsystem::ForEachDataLayer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 122 · function

```
void UDataLayerSubsystem::ForEachDataLayer(TFunctionRef<bool (UDataLayerInstance *)> Func,const ULevel * InLevelContext=nullptr)
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-1390683"></a>

## UDataLayerSubsystem::ForEachDataLayer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 125 · function

```
void UDataLayerSubsystem::ForEachDataLayer(TFunctionRef<bool (UDataLayerInstance *)> Func,const ULevel * InLevelContext=nullptr) const
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-1390684"></a>

## UDataLayerSubsystem::GetRuntimeDataLayerInstances

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 129 · prototype

```
TArray<const UDataLayerInstance * > UDataLayerSubsystem::GetRuntimeDataLayerInstances(UWorld * InWorld,const TArray<FName> & InDataLayerInstanceNames)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361765)

<a id="sym-1390685"></a>

## UDataLayerSubsystem::ResolveIsLoadedInEditor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 132 · function

```
bool UDataLayerSubsystem::ResolveIsLoadedInEditor(const TArray<FName> & InDataLayerInstanceNames) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 132–132

```
132 Возвращает false
```

<a id="sym-1390686"></a>

## UDataLayerSubsystem::CanResolveDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 135 · function

```
bool UDataLayerSubsystem::CanResolveDataLayers() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 135–135

```
135 Возвращает false
```

<a id="sym-1390687"></a>

## UDataLayerSubsystem::RemoveDataLayer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 138 · function

```
bool UDataLayerSubsystem::RemoveDataLayer(const UDataLayerInstance * InDataLayer)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 138–138

```
138 Возвращает false
```

<a id="sym-1390688"></a>

## UDataLayerSubsystem::RemoveDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 141 · function

```
int32 UDataLayerSubsystem::RemoveDataLayers(const TArray<UDataLayerInstance * > & InDataLayerInstances)
```

AST · строки 141–141

```
141 Возвращает 0
```

<a id="sym-1390689"></a>

## UDataLayerSubsystem::UpdateDataLayerEditorPerProjectUserSettings

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 144 · function

```
void UDataLayerSubsystem::UpdateDataLayerEditorPerProjectUserSettings() const
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-1390690"></a>

## UDataLayerSubsystem::GetUserLoadedInEditorStates

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 147 · function

```
void UDataLayerSubsystem::GetUserLoadedInEditorStates(TArray<FName> & OutDataLayersLoadedInEditor,TArray<FName> & OutDataLayersNotLoadedInEditor) const
```

AST · строки 147–147

```
147 Пустое тело функции.
```

<a id="sym-1390691"></a>

## UDataLayerSubsystem::PushActorEditorContext

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 150 · function

```
void UDataLayerSubsystem::PushActorEditorContext() const
```

AST · строки 150–150

```
150 Пустое тело функции.
```

<a id="sym-1390692"></a>

## UDataLayerSubsystem::PopActorEditorContext

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 153 · function

```
void UDataLayerSubsystem::PopActorEditorContext() const
```

AST · строки 153–153

```
153 Пустое тело функции.
```

<a id="sym-1390693"></a>

## UDataLayerSubsystem::GetActorEditorContextDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 156 · function

```
TArray<UDataLayerInstance * > UDataLayerSubsystem::GetActorEditorContextDataLayers() const
```

AST · строки 156–156

```
156 Возвращает TArray<UDataLayerInstance*>()
```

<a id="sym-1390694"></a>

## UDataLayerSubsystem::GetDataLayerEditorContextHash

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 159 · function

```
uint32 UDataLayerSubsystem::GetDataLayerEditorContextHash() const
```

AST · строки 159–159

```
159 Возвращает 0
```

<a id="sym-1390695"></a>

## UDataLayerSubsystem::SetDataLayerState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 166 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UDataLayerSubsystem::SetDataLayerState(const FActorDataLayer & InDataLayer,EDataLayerState InState)
```

AST · строки 166–166

```
166 Вызывает SetDataLayerRuntimeState(InDataLayer, (EDataLayerRuntimeState)InState)
```

<a id="sym-1390696"></a>

## UDataLayerSubsystem::SetDataLayerStateByLabel

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 170 · function

```
void UDataLayerSubsystem::SetDataLayerStateByLabel(const FName & InDataLayerLabel,EDataLayerState InState)
```

AST · строки 170–170

```
170 Вызывает SetDataLayerRuntimeStateByLabel(InDataLayerLabel, (EDataLayerRuntimeState)InState)
```

<a id="sym-1390697"></a>

## UDataLayerSubsystem::GetDataLayerState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 174 · function

```
EDataLayerState UDataLayerSubsystem::GetDataLayerState(const FActorDataLayer & InDataLayer) const
```

AST · строки 174–174

```
174 Возвращает (EDataLayerState)GetDataLayerRuntimeState(InDataLayer)
```

<a id="sym-1390698"></a>

## UDataLayerSubsystem::GetDataLayerStateByLabel

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 178 · function

```
EDataLayerState UDataLayerSubsystem::GetDataLayerStateByLabel(const FName & InDataLayerLabel) const
```

AST · строки 178–178

```
178 Возвращает (EDataLayerState)GetDataLayerRuntimeStateByLabel(InDataLayerLabel)
```

<a id="sym-1390699"></a>

## UDataLayerSubsystem::GetDataLayerState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 181 · function

```
EDataLayerState UDataLayerSubsystem::GetDataLayerState(const UDataLayerInstance * InDataLayer) const
```

AST · строки 181–181

```
181 Возвращает (EDataLayerState)GetDataLayerRuntimeState(InDataLayer)
```

<a id="sym-1390700"></a>

## UDataLayerSubsystem::GetDataLayerStateByName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 184 · function

```
EDataLayerState UDataLayerSubsystem::GetDataLayerStateByName(const FName & InDataLayerName) const
```

AST · строки 184–184

```
184 Возвращает (EDataLayerState)GetDataLayerRuntimeStateByName(InDataLayerName)
```

<a id="sym-1390701"></a>

## UDataLayerSubsystem::IsAnyDataLayerInState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 187 · function

```
bool UDataLayerSubsystem::IsAnyDataLayerInState(const TArray<FName> & InDataLayerNames,EDataLayerState InState) const
```

AST · строки 187–187

```
187 Возвращает IsAnyDataLayerInEffectiveRuntimeState(InDataLayerNames, (EDataLayerRuntimeState)InState)
```

<a id="sym-1390702"></a>

## UDataLayerSubsystem::GetActiveDataLayerNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 193 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const TSet<FName> & UDataLayerSubsystem::GetActiveDataLayerNames() const
```

Границы Ctags · строки 193–193

```
193 Объявляет — static TSet<FName> EmptySet;
193 Возвращает EmptySet
```

<a id="sym-1390703"></a>

## UDataLayerSubsystem::GetLoadedDataLayerNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 197 · function

```
const TSet<FName> & UDataLayerSubsystem::GetLoadedDataLayerNames() const
```

Границы Ctags · строки 197–197

```
197 Объявляет — static TSet<FName> EmptySet;
197 Возвращает EmptySet
```

<a id="sym-1390704"></a>

## UDataLayerSubsystem::GetDataLayer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 202 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UDataLayerInstance * UDataLayerSubsystem::GetDataLayer(const FActorDataLayer & InDataLayer) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361781)

<a id="sym-1390705"></a>

## UDataLayerSubsystem::GetDataLayerFromName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 207 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UDataLayerInstance * UDataLayerSubsystem::GetDataLayerFromName(FName InDataLayerName) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361786)

<a id="sym-1390706"></a>

## UDataLayerSubsystem::GetDataLayerFromLabel

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 211 · function

```
UDataLayerInstance * UDataLayerSubsystem::GetDataLayerFromLabel(FName InDataLayerLabel) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 211–211

```
211 Возвращает nullptr
```

<a id="sym-1390707"></a>

## UDataLayerSubsystem::GetDataLayerRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 216 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EDataLayerRuntimeState UDataLayerSubsystem::GetDataLayerRuntimeState(const FActorDataLayer & InDataLayer) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361787)

<a id="sym-1390708"></a>

## UDataLayerSubsystem::GetDataLayerRuntimeStateByLabel

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 221 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS EDataLayerRuntimeState UDataLayerSubsystem::GetDataLayerRuntimeStateByLabel(const FName & InDataLayerLabel) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361782)

<a id="sym-1390709"></a>

## UDataLayerSubsystem::GetDataLayerEffectiveRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 226 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EDataLayerRuntimeState UDataLayerSubsystem::GetDataLayerEffectiveRuntimeState(const FActorDataLayer & InDataLayer) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361788)

<a id="sym-1390710"></a>

## UDataLayerSubsystem::GetDataLayerEffectiveRuntimeStateByLabel

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 231 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS EDataLayerRuntimeState UDataLayerSubsystem::GetDataLayerEffectiveRuntimeStateByLabel(const FName & InDataLayerLabel) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361783)

<a id="sym-1390711"></a>

## UDataLayerSubsystem::SetDataLayerRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 236 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UDataLayerSubsystem::SetDataLayerRuntimeState(const FActorDataLayer & InDataLayer,EDataLayerRuntimeState InState,bool bInIsRecursive=false)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361784)

<a id="sym-1390712"></a>

## UDataLayerSubsystem::SetDataLayerRuntimeStateByLabel

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 241 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UDataLayerSubsystem::SetDataLayerRuntimeStateByLabel(const FName & InDataLayerLabel,EDataLayerRuntimeState InState,bool bInIsRecursive=false)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361785)

<a id="sym-1390713"></a>

## UDataLayerSubsystem::GetDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 252 · function

```
UDataLayerInstance * UDataLayerSubsystem::GetDataLayerInstance(const T & InDataLayerIdentifier,const ULevel * InLevelContext) const
```

AST · строки 252–256

```
254 Объявляет — const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld());
255 Возвращает DataLayerManager ? const_cast<UDataLayerInstance*>(DataLayerManager->GetDataLayerInstance(InDataLayerIdentifier)) : nullptr
```

<a id="sym-1390714"></a>

## UDataLayerSubsystem::GetDataLayerInstanceNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 259 · function

```
TArray<FName> UDataLayerSubsystem::GetDataLayerInstanceNames(const TArray<T> & InDataLayerIdentifiers,const ULevel * InLevelContext) const
```

AST · строки 259–263

```
261 Объявляет — const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld());
262 Возвращает DataLayerManager ? DataLayerManager->GetDataLayerInstanceNames(InDataLayerIdentifiers) : TArray<FName>()
```

<a id="sym-1390715"></a>

## UDataLayerSubsystem::GetDataLayerInstances

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerSubsystem.h, строка 266 · function

```
TArray<const UDataLayerInstance * > UDataLayerSubsystem::GetDataLayerInstances(const TArray<T> & InDataLayerIdentifiers,const ULevel * InLevelContext) const
```

AST · строки 266–270

```
268 Объявляет — const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld());
269 Возвращает DataLayerManager ? DataLayerManager->GetDataLayerInstances(InDataLayerIdentifiers) : TArray<const UDataLayerInstance*>()
```

<a id="sym-1390716"></a>

## FDataLayerUtils::GetDataLayerIconName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerUtils.h, строка 24 · function

```
const TCHAR * FDataLayerUtils::GetDataLayerIconName(EDataLayerType DataLayerType)
```

AST · строки 24–28

```
26 Объявляет — static constexpr const TCHAR* IconNameByType[static_cast<int>(EDataLayerType::Size)] = { TEXT("DataLayer.Runtime") , TEXT("DataLayer.Editor"), TEXT("") };
27 Возвращает IconNameByType[static_cast<uint32>(DataLayerType)]
```

<a id="sym-1390717"></a>

## FDataLayerUtils::ResolvedDataLayerInstanceNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerUtils.h, строка 31 · function

```
TArray<FName> FDataLayerUtils::ResolvedDataLayerInstanceNames(const UDataLayerManager * InDataLayerManager,const FWorldPartitionActorDesc * InActorDesc,const TArray<const FWorldDataLayersActorDesc * > & InWorldDataLayersActorDescs=TArray<const FWorldDataLayersActorDesc * > ())
```

AST · строки 31–34

```
33 Возвращает ResolveDataLayerInstanceNames(InDataLayerManager, InActorDesc, InWorldDataLayersActorDescs).ToArray()
```

<a id="sym-1390718"></a>

## FDataLayerUtils::ResolveRuntimeDataLayerInstanceNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerUtils.h, строка 39 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool FDataLayerUtils::ResolveRuntimeDataLayerInstanceNames(const UDataLayerManager * InDataLayerManager,const class FWorldPartitionActorDescView & InActorDescView,const FStreamingGenerationActorDescViewMap & ActorDescViewMap,TArray<FName> & OutRuntimeDataLayerInstanceNames)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-1390719"></a>

## FDataLayerUtils::FindWorldDataLayerActorDescs

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerUtils.h, строка 42 · function

```
TArray<const FWorldDataLayersActorDesc * > FDataLayerUtils::FindWorldDataLayerActorDescs(const FStreamingGenerationActorDescViewMap & ActorDescViewMap)
```

AST · строки 42–42

```
42 Возвращает TArray<const FWorldDataLayersActorDesc*>()
```

<a id="sym-1390720"></a>

## FDataLayerUtils::ForEachDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerUtils.h, строка 55 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FDataLayerUtils::ForEachDataLayerInstance(const UDataLayerManager * InDataLayerManager,const FWorldPartitionActorDesc * InActorDesc,const TArray<const FWorldDataLayersActorDesc * > & InWorldDataLayersActorDescs,TFunctionRef<void (const UDataLayerInstance *,const FDataLayerInstanceDesc *,bool)> Callback)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361789)

Комментарий исходника

```
Calls Callback for each data layer instance that an actor belongs to.

@param InDataLayerManager If provided, we'll try to fetch the data layer instances for the current world
@param InActorDesc The actor for which we check the assigned instances
@param InWorldDataLayersActorDescs List of Data Layers to consider when Data Layer Manager is not available
@param Callback The function to call for each instance; only one of the two pointers will be valid
@return false if we failed to resolve data layer instances
```

<a id="sym-1390721"></a>

## FDataLayerUtils::ResolveDataLayerInstanceNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerUtils.h, строка 57 · prototype

```
FDataLayerInstanceNames FDataLayerUtils::ResolveDataLayerInstanceNames(const UDataLayerManager * InDataLayerManager,const FWorldPartitionActorDesc * InActorDesc,const TArray<const FWorldDataLayersActorDesc * > & InWorldDataLayersActorDescs=TArray<const FWorldDataLayersActorDesc * > ())
```

[Разбор связанной реализации](symbols-1362.md#sym-1361790)

<a id="sym-1390722"></a>

## FDataLayerUtils::ResolveRuntimeDataLayerInstanceNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerUtils.h, строка 59 · prototype

```
bool FDataLayerUtils::ResolveRuntimeDataLayerInstanceNames(const UDataLayerManager * InDataLayerManager,const IWorldPartitionActorDescInstanceView & InActorDescView,const TArray<const FWorldDataLayersActorDesc * > & InWorldDataLayersActorDescs,FDataLayerInstanceNames & OutRuntimeDataLayerInstanceNames)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361792)

<a id="sym-1390723"></a>

## FDataLayerUtils::GetDataLayerInstanceDescFromInstanceName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerUtils.h, строка 61 · prototype

```
const FDataLayerInstanceDesc * FDataLayerUtils::GetDataLayerInstanceDescFromInstanceName(const TArray<const FWorldDataLayersActorDesc * > & InWorldDataLayersActorDescs,const FName & DataLayerInstanceName)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361793)

<a id="sym-1390724"></a>

## FDataLayerUtils::GetDataLayerInstanceDescFromAssetPath

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerUtils.h, строка 63 · prototype

```
const FDataLayerInstanceDesc * FDataLayerUtils::GetDataLayerInstanceDescFromAssetPath(const TArray<const FWorldDataLayersActorDesc * > & InWorldDataLayersActorDescs,const FName & DataLayerAssetPath)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361794)

<a id="sym-1390725"></a>

## FDataLayerUtils::AreWorldDataLayersActorDescsSane

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerUtils.h, строка 65 · prototype

```
bool FDataLayerUtils::AreWorldDataLayersActorDescsSane(const TArray<const FWorldDataLayersActorDesc * > & InWorldDataLayersActorDescs)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361795)

<a id="sym-1390726"></a>

## FDataLayerUtils::GenerateUniqueDataLayerShortName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerUtils.h, строка 67 · prototype

```
FString FDataLayerUtils::GenerateUniqueDataLayerShortName(const UDataLayerManager * InDataLayerManager,const FString & InNewShortName)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361800)

<a id="sym-1390727"></a>

## FDataLayerUtils::SetDataLayerShortName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerUtils.h, строка 69 · prototype

```
bool FDataLayerUtils::SetDataLayerShortName(UDataLayerInstance * InDataLayerInstance,const FString & InNewShortName)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361797)

<a id="sym-1390728"></a>

## FDataLayerUtils::FindDataLayerByShortName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerUtils.h, строка 71 · prototype

```
bool FDataLayerUtils::FindDataLayerByShortName(const UDataLayerManager * InDataLayerManager,const FString & InShortName,TSet<UDataLayerInstance * > & OutDataLayerInstances)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361798)

<a id="sym-1390729"></a>

## FDataLayerUtils::AreDataLayerTypesCompatible

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerUtils.h, строка 73 · prototype

```
bool FDataLayerUtils::AreDataLayerTypesCompatible(EDataLayerType ParentDataLayerType,EDataLayerType ChildDataLayerType,bool bIsParentExternalDataLayer,FText * OutReason=nullptr)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361801)

<a id="sym-1390730"></a>

## FDataLayerUtils::IsClientOnlyFromDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerUtils.h, строка 83 · prototype

```
bool FDataLayerUtils::IsClientOnlyFromDataLayers(const TArray<const UDataLayerInstance * > & InCellDataLayerInstances)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361802)

Комментарий исходника

```
Returns true if a cell should be considered client-only based on its data layer instances.
When the list contains a mix of External Data Layer (EDL) and regular data layers,
the EDL is skipped as long as it is not server-only (i.e. its load filter is None or ClientOnly).
Only the regular data layers are tested via IsClientOnly().
When the list contains a single entry (EDL or regular), its IsClientOnly() value is used directly.
At most one EDL is expected in the list.
```

<a id="sym-1390731"></a>

## FDataLayerUtils::GetSanitizedDataLayerShortName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayerUtils.h, строка 86 · function

```
FString FDataLayerUtils::GetSanitizedDataLayerShortName(FString InShortName)
```

AST · строки 86–89

```
88 Возвращает InShortName.TrimStartAndEnd().Replace(TEXT("\""), TEXT(""))
```

<a id="sym-1390732"></a>

## FDataLayersID::FDataLayersID

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayersID.h, строка 13 · prototype

```
FDataLayersID::FDataLayersID()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361804)

<a id="sym-1390733"></a>

## FDataLayersID::FDataLayersID

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayersID.h, строка 14 · prototype

```
FDataLayersID::FDataLayersID(const TArray<const UDataLayerInstance * > & DataLayerInstance)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361805)

<a id="sym-1390734"></a>

## FDataLayersID::operator ==

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayersID.h, строка 16 · function

```
bool FDataLayersID::operator ==(const FDataLayersID & Other) const
```

Результат определяет оператор == для левого операнда Hash и правого операнда Other.Hash.

AST · строки 16–19

```
18 Возвращает Hash == Other.Hash
```

<a id="sym-1390735"></a>

## FDataLayersID::operator !=

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayersID.h, строка 21 · function

```
bool FDataLayersID::operator !=(const FDataLayersID & Other) const
```

AST · строки 21–24

```
23 Возвращает !(*this == Other)
```

<a id="sym-1390736"></a>

## FDataLayersID::GetHash

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayersID.h, строка 26 · function

```
uint32 FDataLayersID::GetHash() const
```

AST · строки 26–29

```
28 Возвращает Hash
```

<a id="sym-1390737"></a>

## operator <<

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayersID.h, строка 31 · function

```
FArchive & operator <<(FArchive & InAr,FDataLayersID & InDataLayersID)
```

Границы Ctags · строки 31–34

```
33 Возвращает InAr << InDataLayersID.Hash
```

<a id="sym-1390738"></a>

## GetTypeHash

Source/Runtime/Engine/Public/WorldPartition/DataLayer/DataLayersID.h, строка 36 · function

```
uint32 GetTypeHash(const FDataLayersID & InDataLayersID)
```

AST · строки 36–39

```
38 Возвращает InDataLayersID.Hash
```

<a id="sym-1390739"></a>

## FActorDataLayer::FActorDataLayer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 34 · function

```
GENERATED_USTRUCT_BODY () FActorDataLayer::FActorDataLayer()
```

AST · строки 34–36

```
35 Инициализирует — : Name(NAME_None)
36 Пустое тело функции.
```

<a id="sym-1390740"></a>

## FActorDataLayer::FActorDataLayer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 38 · function

```
FActorDataLayer::FActorDataLayer(const FName & InName)
```

AST · строки 38–40

```
39 Инициализирует — : Name(InName)
40 Пустое тело функции.
```

<a id="sym-1390741"></a>

## FActorDataLayer::operator ==

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 42 · function

```
bool FActorDataLayer::operator ==(const FActorDataLayer & Other) const
```

Результат определяет оператор == для левого операнда Name и правого операнда Other.Name.

AST · строки 42–42

```
42 Возвращает Name == Other.Name
```

<a id="sym-1390742"></a>

## FActorDataLayer::operator <

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 43 · function

```
bool FActorDataLayer::operator <(const FActorDataLayer & Other) const
```

Возвращает результат Name.FastLess с аргументами Other.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает Name.FastLess(Other.Name)
```

<a id="sym-1390743"></a>

## FActorDataLayer::operator FName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 45 · function

```
FActorDataLayer::operator FName() const
```

Границы Ctags · строки 45–45

```
45 Возвращает Name
```

<a id="sym-1390744"></a>

## GetTypeHash

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 51 · function

```
uint32 GetTypeHash(const FActorDataLayer & Value)
```

Возвращает результат GetTypeHash с аргументами Value.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает GetTypeHash(Value.Name)
```

<a id="sym-1390745"></a>

## UDEPRECATED_DataLayer::Equals

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 68 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UDEPRECATED_DataLayer::Equals(const FActorDataLayer & ActorDataLayer) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–68

```
68 Возвращает false
```

<a id="sym-1390746"></a>

## UDEPRECATED_DataLayer::GetDataLayerLabel

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 72 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FName UDEPRECATED_DataLayer::GetDataLayerLabel() const
```

AST · строки 72–72

```
72 Возвращает FName{}
```

<a id="sym-1390747"></a>

## UDEPRECATED_DataLayer::IsInitiallyVisible

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 75 · function

```
bool UDEPRECATED_DataLayer::IsInitiallyVisible() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–75

```
75 Возвращает false
```

<a id="sym-1390748"></a>

## UDEPRECATED_DataLayer::IsVisible

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 78 · function

```
bool UDEPRECATED_DataLayer::IsVisible() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 78–78

```
78 Возвращает false
```

<a id="sym-1390749"></a>

## UDEPRECATED_DataLayer::IsEffectiveVisible

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 81 · function

```
bool UDEPRECATED_DataLayer::IsEffectiveVisible() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 81–81

```
81 Возвращает false
```

<a id="sym-1390750"></a>

## UDEPRECATED_DataLayer::GetDebugColor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 84 · function

```
FColor UDEPRECATED_DataLayer::GetDebugColor() const
```

AST · строки 84–84

```
84 Возвращает FColor{}
```

<a id="sym-1390751"></a>

## UDEPRECATED_DataLayer::IsRuntime

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 87 · function

```
bool UDEPRECATED_DataLayer::IsRuntime() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 87–87

```
87 Возвращает false
```

<a id="sym-1390752"></a>

## UDEPRECATED_DataLayer::GetInitialRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 90 · function

```
EDataLayerRuntimeState UDEPRECATED_DataLayer::GetInitialRuntimeState() const
```

AST · строки 90–90

```
90 Возвращает EDataLayerRuntimeState::Unloaded
```

<a id="sym-1390753"></a>

## UDEPRECATED_DataLayer::IsDynamicallyLoaded

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 93 · function

```
bool UDEPRECATED_DataLayer::IsDynamicallyLoaded() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 93–93

```
93 Возвращает false
```

<a id="sym-1390754"></a>

## UDEPRECATED_DataLayer::IsInitiallyActive

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 96 · function

```
bool UDEPRECATED_DataLayer::IsInitiallyActive() const
```

AST · строки 96–96

```
96 Возвращает IsRuntime() && GetInitialRuntimeState() == EDataLayerRuntimeState::Activated
```

<a id="sym-1390755"></a>

## UDEPRECATED_DataLayer::GetInitialState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 100 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EDataLayerState UDEPRECATED_DataLayer::GetInitialState() const
```

AST · строки 100–100

```
100 Возвращает EDataLayerState::Unloaded
```

<a id="sym-1390756"></a>

## UDeprecatedDataLayerInstance::PostLoad

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 156 · function

```
void UDeprecatedDataLayerInstance::PostLoad()
```

AST · строки 156–164

```
158 Если (DebugColor == FColor::Black)
160   Записывает в DebugColor значение FColor::MakeRandomSeededColor(GetTypeHash(GetFName().ToString()))
163 Вызывает Super::PostLoad()
```

<a id="sym-1390757"></a>

## UDeprecatedDataLayerInstance::UDeprecatedDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 169 · function

```
UDeprecatedDataLayerInstance::UDeprecatedDataLayerInstance()
```

AST · строки 169–171

```
170 Инициализирует — : DataLayerType(EDataLayerType::Editor)
171 Пустое тело функции.
```

<a id="sym-1390758"></a>

## UDeprecatedDataLayerInstance::MakeName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 174 · function

```
FName UDeprecatedDataLayerInstance::MakeName()
```

AST · строки 174–177

```
176 Возвращает FName(FString::Format(TEXT("DataLayer_{0}"), { FGuid::NewGuid().ToString() }))
```

<a id="sym-1390759"></a>

## UDeprecatedDataLayerInstance::OnCreated

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 178 · function

```
void UDeprecatedDataLayerInstance::OnCreated()
```

AST · строки 178–187

```
180 Вызывает Modify(/*bAlwaysMarkDirty*/false)
182 Вызывает FDataLayerUtils::SetDataLayerShortName(this, TEXT("DataLayer"))
184 Записывает в DeprecatedDataLayerFName значение TEXT("")
186 Записывает в DebugColor значение FColor::MakeRandomSeededColor(GetTypeHash(GetFName().ToString()))
```

<a id="sym-1390760"></a>

## UDeprecatedDataLayerInstance::GetActorDataLayer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 189 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FActorDataLayer UDeprecatedDataLayerInstance::GetActorDataLayer() const
```

AST · строки 189–192

```
191 Возвращает FActorDataLayer(GetFName())
```

<a id="sym-1390761"></a>

## UDeprecatedDataLayerInstance::MakeName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 194 · function

```
FName UDeprecatedDataLayerInstance::MakeName(const class UDEPRECATED_DataLayer * DeprecatedDataLayer)
```

AST · строки 194–194

```
194 Возвращает FName{}
```

<a id="sym-1390762"></a>

## UDeprecatedDataLayerInstance::OnCreated

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 196 · function

```
void UDeprecatedDataLayerInstance::OnCreated(const class UDEPRECATED_DataLayer * DeprecatedDataLayer)
```

AST · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-1390763"></a>

## UDeprecatedDataLayerInstance::GetDataLayerLabel

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 200 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FName UDeprecatedDataLayerInstance::GetDataLayerLabel() const
```

AST · строки 200–200

```
200 Возвращает Label
```

<a id="sym-1390764"></a>

## UDeprecatedDataLayerInstance::PerformAddActor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 205 · function

```
bool UDeprecatedDataLayerInstance::PerformAddActor(AActor * InActor) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 205–205

```
205 Возвращает false
```

<a id="sym-1390765"></a>

## UDeprecatedDataLayerInstance::PerformRemoveActor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 206 · function

```
bool UDeprecatedDataLayerInstance::PerformRemoveActor(AActor * InActor) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 206–206

```
206 Возвращает false
```

<a id="sym-1390766"></a>

## UDeprecatedDataLayerInstance::CanEditDataLayerShortName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 207 · function

```
bool UDeprecatedDataLayerInstance::CanEditDataLayerShortName() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 207–207

```
207 Возвращает true
```

<a id="sym-1390767"></a>

## UDeprecatedDataLayerInstance::PerformSetDataLayerShortName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 208 · function

```
void UDeprecatedDataLayerInstance::PerformSetDataLayerShortName(const FString & InNewShortName)
```

AST · строки 208–208

```
208 Записывает в Label значение *InNewShortName
```

<a id="sym-1390768"></a>

## UDeprecatedDataLayerInstance::GetDataLayerFName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 213 · function

```
FName UDeprecatedDataLayerInstance::GetDataLayerFName() const
```

AST · строки 213–213

```
213 Возвращает !DeprecatedDataLayerFName.IsNone() ? DeprecatedDataLayerFName : GetFName()
```

<a id="sym-1390769"></a>

## UDeprecatedDataLayerInstance::GetType

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 214 · function

```
EDataLayerType UDeprecatedDataLayerInstance::GetType() const
```

AST · строки 214–214

```
214 Возвращает DataLayerType
```

<a id="sym-1390770"></a>

## UDeprecatedDataLayerInstance::IsRuntime

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 215 · function

```
bool UDeprecatedDataLayerInstance::IsRuntime() const
```

Результат определяет оператор == для левого операнда DataLayerType и правого операнда EDataLayerType::Runtime.

AST · строки 215–215

```
215 Возвращает DataLayerType == EDataLayerType::Runtime
```

<a id="sym-1390771"></a>

## UDeprecatedDataLayerInstance::GetDebugColor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 216 · function

```
FColor UDeprecatedDataLayerInstance::GetDebugColor() const
```

AST · строки 216–216

```
216 Возвращает DebugColor
```

<a id="sym-1390772"></a>

## UDeprecatedDataLayerInstance::GetDataLayerShortName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 217 · function

```
FString UDeprecatedDataLayerInstance::GetDataLayerShortName() const
```

Возвращает результат Label.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–217

```
217 Возвращает Label.ToString()
```

<a id="sym-1390773"></a>

## UDeprecatedDataLayerInstance::GetDataLayerFullName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/Deprecated/DeprecatedDataLayer.h, строка 218 · function

```
FString UDeprecatedDataLayerInstance::GetDataLayerFullName() const
```

AST · строки 218–218

```
218 Возвращает TEXT("Deprecated_") + Label.ToString()
```

<a id="sym-1390774"></a>

## UExternalDataLayerAsset::PostDuplicate

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerAsset.h, строка 26 · prototype

```
UE_API void UExternalDataLayerAsset::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361811)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1390775"></a>

## UExternalDataLayerAsset::GetAssetRegistryTags

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerAsset.h, строка 27 · prototype

```
UE_API void UExternalDataLayerAsset::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361812)

<a id="sym-1390776"></a>

## UExternalDataLayerAsset::GetAssetRegistryInfoFromPackage

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerAsset.h, строка 30 · prototype

```
UE_API bool UExternalDataLayerAsset::GetAssetRegistryInfoFromPackage(const FAssetData & InAsset,FExternalDataLayerUID & OutExternalDataLayerUID)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361813)

<a id="sym-1390777"></a>

## UExternalDataLayerAsset::OnCreated

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerAsset.h, строка 35 · prototype

```
UE_API void UExternalDataLayerAsset::OnCreated()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361810)

<a id="sym-1390778"></a>

## UExternalDataLayerAsset::CanEditDataLayerType

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerAsset.h, строка 36 · function

```
bool UExternalDataLayerAsset::CanEditDataLayerType() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-1390779"></a>

## UExternalDataLayerAsset::GetType

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerAsset.h, строка 38 · function

```
EDataLayerType UExternalDataLayerAsset::GetType() const
```

AST · строки 38–38

```
38 Возвращает EDataLayerType::Runtime
```

<a id="sym-1390780"></a>

## UExternalDataLayerAsset::GetUID

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerAsset.h, строка 41 · function

```
const FExternalDataLayerUID & UExternalDataLayerAsset::GetUID() const
```

Границы Ctags · строки 41–41

```
41 Возвращает UID
```

<a id="sym-1390781"></a>

## UExternalDataLayerEngineSubsystem::Get

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.h, строка 30 · prototype

```
UExternalDataLayerEngineSubsystem & UExternalDataLayerEngineSubsystem::Get()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361814)

<a id="sym-1390782"></a>

## UExternalDataLayerEngineSubsystem::Initialize

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.h, строка 33 · prototype

```
void UExternalDataLayerEngineSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361818)

<a id="sym-1390783"></a>

## UExternalDataLayerEngineSubsystem::Deinitialize

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.h, строка 34 · prototype

```
void UExternalDataLayerEngineSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361819)

<a id="sym-1390784"></a>

## UExternalDataLayerEngineSubsystem::IsTickableInEditor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.h, строка 36 · function

```
bool UExternalDataLayerEngineSubsystem::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-1390785"></a>

## UExternalDataLayerEngineSubsystem::GetTickableGameObjectWorld

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.h, строка 37 · prototype

```
UWorld * UExternalDataLayerEngineSubsystem::GetTickableGameObjectWorld() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361824)

<a id="sym-1390786"></a>

## UExternalDataLayerEngineSubsystem::IsTickable

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.h, строка 39 · prototype

```
bool UExternalDataLayerEngineSubsystem::IsTickable() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361816)

<a id="sym-1390787"></a>

## UExternalDataLayerEngineSubsystem::Tick

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.h, строка 40 · prototype

```
void UExternalDataLayerEngineSubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361815)

<a id="sym-1390788"></a>

## UExternalDataLayerEngineSubsystem::GetTickableTickType

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.h, строка 41 · function

```
ETickableTickType UExternalDataLayerEngineSubsystem::GetTickableTickType() const
```

AST · строки 41–41

```
41 Возвращает (IsTemplate() ? ETickableTickType::Never : ETickableTickType::Conditional)
```

<a id="sym-1390789"></a>

## UExternalDataLayerEngineSubsystem::GetStatId

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.h, строка 42 · prototype

```
TStatId UExternalDataLayerEngineSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361817)

<a id="sym-1390790"></a>

## UExternalDataLayerEngineSubsystem::RegisterExternalDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.h, строка 44 · prototype

```
void UExternalDataLayerEngineSubsystem::RegisterExternalDataLayerAsset(const UExternalDataLayerAsset * InExternalDataLayerAsset,const UObject * InClient)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361827)

<a id="sym-1390791"></a>

## UExternalDataLayerEngineSubsystem::UnregisterExternalDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.h, строка 45 · prototype

```
void UExternalDataLayerEngineSubsystem::UnregisterExternalDataLayerAsset(const UExternalDataLayerAsset * InExternalDataLayerAsset,const UObject * InClient)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361830)

<a id="sym-1390792"></a>

## UExternalDataLayerEngineSubsystem::ActivateExternalDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.h, строка 46 · prototype

```
void UExternalDataLayerEngineSubsystem::ActivateExternalDataLayerAsset(const UExternalDataLayerAsset * InExternalDataLayerAsset,const UObject * InClient)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361828)

<a id="sym-1390793"></a>

## UExternalDataLayerEngineSubsystem::DeactivateExternalDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.h, строка 47 · prototype

```
void UExternalDataLayerEngineSubsystem::DeactivateExternalDataLayerAsset(const UExternalDataLayerAsset * InExternalDataLayerAsset,const UObject * InClient)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361829)

<a id="sym-1390794"></a>

## UExternalDataLayerEngineSubsystem::IsExternalDataLayerAssetRegistered

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.h, строка 48 · prototype

```
bool UExternalDataLayerEngineSubsystem::IsExternalDataLayerAssetRegistered(const UExternalDataLayerAsset * InExternalDataLayerAsset,const UObject * InClient=nullptr) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361833)

<a id="sym-1390795"></a>

## UExternalDataLayerEngineSubsystem::IsExternalDataLayerAssetActive

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.h, строка 49 · prototype

```
bool UExternalDataLayerEngineSubsystem::IsExternalDataLayerAssetActive(const UExternalDataLayerAsset * InExternalDataLayerAsset,const UObject * InClient=nullptr) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361834)

<a id="sym-1390796"></a>

## UExternalDataLayerEngineSubsystem::GetExternalDataLayerAssetRegistrationState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.h, строка 50 · prototype

```
EExternalDataLayerRegistrationState UExternalDataLayerEngineSubsystem::GetExternalDataLayerAssetRegistrationState(const UExternalDataLayerAsset * InExternalDataLayerAsset) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361832)

<a id="sym-1390797"></a>

## UExternalDataLayerEngineSubsystem::GetClientsForExternalDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.h, строка 51 · prototype

```
TArray<UObject * > UExternalDataLayerEngineSubsystem::GetClientsForExternalDataLayerAsset(const UExternalDataLayerAsset * InExternalDataLayerAsset) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361831)

<a id="sym-1390798"></a>

## UExternalDataLayerEngineSubsystem::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.h, строка 53 · prototype

```
UExternalDataLayerEngineSubsystem::DECLARE_MULTICAST_DELEGATE_ThreeParams(FExternalDataLayerAssetRegistrationStateChangedEventDelegate,const UExternalDataLayerAsset * ExternalDataLayerAsset,EExternalDataLayerRegistrationState OldState,EExternalDataLayerRegistrationState NewState)
```

Явное объявление · строки 53–53

```
Объявляет многоадресный делегат. Аргументы объявления — (FExternalDataLayerAssetRegistrationStateChangedEventDelegate,const UExternalDataLayerAsset * ExternalDataLayerAsset,EExternalDataLayerRegistrationState OldState,EExternalDataLayerRegistrationState NewState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1390799"></a>

## UExternalDataLayerEngineSubsystem::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.h, строка 56 · prototype

```
UExternalDataLayerEngineSubsystem::DECLARE_MULTICAST_DELEGATE_ThreeParams(FExternalDataLayerOverrideInjectionDelegate,const UWorld * InWorld,const UExternalDataLayerAsset * InExternalDataLayerAsset,bool & bOutOverrideValue)
```

Явное объявление · строки 56–56

```
Объявляет многоадресный делегат. Аргументы объявления — (FExternalDataLayerOverrideInjectionDelegate,const UWorld * InWorld,const UExternalDataLayerAsset * InExternalDataLayerAsset,bool & bOutOverrideValue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1390800"></a>

## UExternalDataLayerEngineSubsystem::CanInjectOverride

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.h, строка 58 · prototype

```
bool UExternalDataLayerEngineSubsystem::CanInjectOverride(const UWorld * InWorld,const UExternalDataLayerAsset * InExternalDataLayerAsset,bool & bOutOverrideValue) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361826)

<a id="sym-1390801"></a>

## UExternalDataLayerEngineSubsystem::OnAssetsPreDelete

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.h, строка 62 · prototype

```
void UExternalDataLayerEngineSubsystem::OnAssetsPreDelete(const TArray<UObject * > & Objects)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361820)

<a id="sym-1390802"></a>

## UExternalDataLayerEngineSubsystem::OnGetLevelExternalActorsPaths

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.h, строка 63 · prototype

```
void UExternalDataLayerEngineSubsystem::OnGetLevelExternalActorsPaths(const FString & InLevelPackageName,const FString & InPackageShortName,TArray<FString> & OutExternalActorsPaths)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361821)

<a id="sym-1390803"></a>

## UExternalDataLayerEngineSubsystem::OnResolveLevelMountPoint

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.h, строка 64 · prototype

```
bool UExternalDataLayerEngineSubsystem::OnResolveLevelMountPoint(const FString & InLevelPackageName,const UObject * InLevelMountPointContext,FString & OutResolvedLevelMountPoint)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361823)

<a id="sym-1390804"></a>

## UExternalDataLayerEngineSubsystem::CanWorldInjectExternalDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.h, строка 66 · prototype

```
bool UExternalDataLayerEngineSubsystem::CanWorldInjectExternalDataLayerAsset(const UWorld * InWorld,const UExternalDataLayerAsset * InExternalDataLayerAsset,FText * OutFailureReason=nullptr) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361825)

<a id="sym-1390805"></a>

## UExternalDataLayerEngineSubsystem::GetRegisteredExternalDataLayerAssets

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerEngineSubsystem.h, строка 84 · function

```
const FRegisteredExternalDataLayerAssetMap & UExternalDataLayerEngineSubsystem::GetRegisteredExternalDataLayerAssets() const
```

Границы Ctags · строки 84–84

```
84 Возвращает ExternalDataLayerAssets
```

<a id="sym-1390806"></a>

## FMoveToExternalDataLayerParams::FMoveToExternalDataLayerParams

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerHelper.h, строка 22 · function

```
FMoveToExternalDataLayerParams::FMoveToExternalDataLayerParams()
```

AST · строки 22–25

```
23 Инициализирует — : ExternalDataLayerInstance (nullptr) , bAllowNonUserManaged(false)
25 Пустое тело функции.
```

<a id="sym-1390807"></a>

## FMoveToExternalDataLayerParams::FMoveToExternalDataLayerParams

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerHelper.h, строка 27 · function

```
FMoveToExternalDataLayerParams::FMoveToExternalDataLayerParams(const UExternalDataLayerInstance * InExternalDataLayerInstance,bool bInAllowNonUserManaged=false)
```

AST · строки 27–30

```
28 Инициализирует — : ExternalDataLayerInstance(InExternalDataLayerInstance) , bAllowNonUserManaged(bInAllowNonUserManaged)
30 Пустое тело функции.
```

<a id="sym-1390808"></a>

## FExternalDataLayerHelper::GetExternalStreamingObjectPackageName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerHelper.h, строка 40 · prototype

```
FString FExternalDataLayerHelper::GetExternalStreamingObjectPackageName(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361835)

Комментарий исходника

```
Returns the external streaming object package name
```

<a id="sym-1390809"></a>

## FExternalDataLayerHelper::BuildExternalDataLayerRootPath

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerHelper.h, строка 45 · prototype

```
bool FExternalDataLayerHelper::BuildExternalDataLayerRootPath(const FString & InEDLMountPoint,const FExternalDataLayerUID & InExternalDataLayerUID,FString & OutExternalDataLayerRootPath)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361836)

Комментарий исходника

```
Return true if succeeds building the external data layer root path (OutExternalDataLayerRootPath) using the provided mount point and EDL UID.
Format is /{MountPoint}/{ExternalDataLayerFolder}/{EDL_UID}
```

<a id="sym-1390810"></a>

## FExternalDataLayerHelper::BuildExternalDataLayerActorsRootPath

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerHelper.h, строка 50 · prototype

```
bool FExternalDataLayerHelper::BuildExternalDataLayerActorsRootPath(const FString & InEDLMountPoint,const FExternalDataLayerUID & InExternalDataLayerUID,FString & OutExternalDataLayerRootPath)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361837)

Комментарий исходника

```
Return true if succeeds building the external data layer actors root path (OutExternalDataLayerRootPath) using the provided mount point and EDL UID.
Format is /{MountPoint}/{ExternalActorFolder}/{ExternalDataLayerFolder}/{EDL_UID}
```

<a id="sym-1390811"></a>

## FExternalDataLayerHelper::GetExternalDataLayerLevelRootPath

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerHelper.h, строка 55 · prototype

```
FString FExternalDataLayerHelper::GetExternalDataLayerLevelRootPath(const UExternalDataLayerAsset * InExternalDataLayerAsset,const FString & InLevelPackagePath)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361838)

Комментарий исходника

```
Return the external data layer level root path (OutExternalDataLayerLevelRootPath) using the ExternalDataLayerAsset and the level package path.
Format is /{MountPoint}/{ExternalDataLayerFolder}/{EDL_UID}/{LevelPath}
```

<a id="sym-1390812"></a>

## FExternalDataLayerHelper::GetExternalDataLayerLevelRootPath

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerHelper.h, строка 60 · prototype

```
FString FExternalDataLayerHelper::GetExternalDataLayerLevelRootPath(const FString & InEDLMountPoint,const FExternalDataLayerUID & InExternalDataLayerUID,const FString & InLevelPackagePath)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361839)

Комментарий исходника

```
Return the external data layer level root path (OutExternalDataLayerLevelRootPath) using the provided mount point, EDL UID and the level package path.
Format is /{MountPoint}/{ExternalDataLayerFolder}/{EDL_UID}/{LevelPath}
```

<a id="sym-1390813"></a>

## FExternalDataLayerHelper::IsExternalDataLayerPath

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerHelper.h, строка 66 · prototype

```
bool FExternalDataLayerHelper::IsExternalDataLayerPath(FStringView InExternalDataLayerPath,FExternalDataLayerUID * OutExternalDataLayerUID=nullptr)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361853)

Комментарий исходника

```
Returns whether the provided path respects the format <start_path>/{ExternalDataLayerFolder}/{EDL_UID}/<end_path>. 
If true, fills OutExternalDataLayerUID when provided.
```

<a id="sym-1390814"></a>

## FExternalDataLayerHelper::AddAssetRegistryTags

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerHelper.h, строка 69 · prototype

```
void FExternalDataLayerHelper::AddAssetRegistryTags(FAssetRegistryTagsContext OutContext,const TArray<FExternalDataLayerUID> & InExternalDataLayerUIDs)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361841)

Комментарий исходника

```
Fills Asset Registry Tags Context with provided External Data Layer UIDs.
```

<a id="sym-1390815"></a>

## FExternalDataLayerHelper::GetExternalDataLayerUIDs

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerHelper.h, строка 72 · prototype

```
void FExternalDataLayerHelper::GetExternalDataLayerUIDs(const FAssetData & Asset,TArray<FExternalDataLayerUID> & OutExternalDataLayerUIDs)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361843)

Комментарий исходника

```
Retrieves External Data Layers UIDs from provided Asset.
```

<a id="sym-1390816"></a>

## FExternalDataLayerHelper::ForEachExternalDataLayerLevelPackagePath

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerHelper.h, строка 75 · prototype

```
void FExternalDataLayerHelper::ForEachExternalDataLayerLevelPackagePath(const FString & InLevelPackageName,TFunctionRef<void (const FString &)> Func)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361851)

Комментарий исходника

```
Iterates through all possible External Data Layer Level Package Paths using Asset Registry.
```

<a id="sym-1390817"></a>

## FExternalDataLayerHelper::GetRelativeExternalActorPackagePath

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerHelper.h, строка 81 · prototype

```
FStringView FExternalDataLayerHelper::GetRelativeExternalActorPackagePath(FStringView InExternalDataLayerExternalActorPackagePath)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361852)

Комментарий исходника

```
Returns the external actor package relative path for an actor package of an actor using External Data Layers.
InExternalDataLayerExternalActorPackagePath format is : /{MountPoint}/{ExternalActorFolder}/{ExternalDataLayerFolder}/{EDL_UID}/{ExternalActorPackagePath}
return format is : /{ExternalActorPackagePath}, empty otherwise
```

<a id="sym-1390818"></a>

## FExternalDataLayerHelper::GetExternalDataLayerAssetFromObject

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerHelper.h, строка 87 · prototype

```
const UExternalDataLayerAsset * FExternalDataLayerHelper::GetExternalDataLayerAssetFromObject(const UObject * InContextObject)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361854)

<a id="sym-1390819"></a>

## FExternalDataLayerHelper::CanMoveActorsToExternalDataLayer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerHelper.h, строка 93 · prototype

```
bool FExternalDataLayerHelper::CanMoveActorsToExternalDataLayer(const TArray<AActor * > & InActors,const FMoveToExternalDataLayerParams & InParams,FText * OutFailureReason=nullptr)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361845)

Комментарий исходника

```
Validates that all actors can change their External Data Layer to the new provided value (supports passing null) 
Returns false if any actor fails and fills OutFailureReason with the reason (if non-null).
```

<a id="sym-1390820"></a>

## FExternalDataLayerHelper::MoveActorsToExternalDataLayer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerHelper.h, строка 99 · prototype

```
bool FExternalDataLayerHelper::MoveActorsToExternalDataLayer(const TArray<AActor * > & InActors,const UExternalDataLayerInstance * InExternalDataLayerInstance,FText * OutFailureReason=nullptr)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361847)

Комментарий исходника

```
Changes all actors External Data Layer to the new provided value (supports passing null)
Returns false if any actor fails and fills OutFailureReason with the reason (if non-null).
```

<a id="sym-1390821"></a>

## FExternalDataLayerHelper::MoveActorsToExternalDataLayer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerHelper.h, строка 105 · prototype

```
bool FExternalDataLayerHelper::MoveActorsToExternalDataLayer(const TArray<AActor * > & InActors,const FMoveToExternalDataLayerParams & InParams,FText * OutFailureReason=nullptr)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361848)

Комментарий исходника

```
Changes all actors External Data Layer to the new provided value (supports passing null)
Returns false if any actor fails and fills OutFailureReason with the reason (if non-null).
```

<a id="sym-1390822"></a>

## FExternalDataLayerHelper::GetExternalDataLayerFolder

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerHelper.h, строка 115 · function

```
FStringView FExternalDataLayerHelper::GetExternalDataLayerFolder()
```

AST · строки 115–115

```
115 Возвращает ExternalDataLayerFolder
```

<a id="sym-1390823"></a>

## UExternalDataLayerInjectionPolicy::CanInject

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerInjectionPolicy.h, строка 21 · prototype

```
UE_API bool UExternalDataLayerInjectionPolicy::CanInject(const UWorld * InWorld,const UExternalDataLayerAsset * InExternalDataLayerAsset,const UObject * InClient,FText * OutFailureReason=nullptr) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361855)

<a id="sym-1390824"></a>

## UExternalDataLayerInstance::GetOuterWorld

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerInstance.h, строка 20 · prototype

```
UWorld * UExternalDataLayerInstance::GetOuterWorld() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361856)

Комментарий исходника

```
~ Begin UDataLayerInstance Interface
```

<a id="sym-1390825"></a>

## UExternalDataLayerInstance::CanHaveParentDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerInstance.h, строка 21 · function

```
bool UExternalDataLayerInstance::CanHaveParentDataLayerInstance() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–21

```
21 Возвращает false
```

<a id="sym-1390826"></a>

## UExternalDataLayerInstance::GetExternalDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerInstance.h, строка 24 · prototype

```
const UExternalDataLayerAsset * UExternalDataLayerInstance::GetExternalDataLayerAsset() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361857)

<a id="sym-1390827"></a>

## UExternalDataLayerInstance::MakeName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerInstance.h, строка 28 · prototype

```
FName UExternalDataLayerInstance::MakeName(const UDataLayerAsset * InDataLayerAsset)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361858)

Комментарий исходника

```
~ Begin UDataLayerInstanceWithAsset Interface
```

<a id="sym-1390828"></a>

## UExternalDataLayerInstance::GetDataLayerInstanceClass

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerInstance.h, строка 29 · prototype

```
TSubclassOf<UDataLayerInstanceWithAsset> UExternalDataLayerInstance::GetDataLayerInstanceClass()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361859)

<a id="sym-1390829"></a>

## UExternalDataLayerInstance::CanEditDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerInstance.h, строка 30 · function

```
bool UExternalDataLayerInstance::CanEditDataLayerAsset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-1390830"></a>

## UExternalDataLayerInstance::GetDataLayerIconName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerInstance.h, строка 34 · prototype

```
const TCHAR * UExternalDataLayerInstance::GetDataLayerIconName() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361860)

Комментарий исходника

```
~ Begin UDataLayerInstance Interface
```

<a id="sym-1390831"></a>

## UExternalDataLayerInstance::OnCreated

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerInstance.h, строка 35 · prototype

```
void UExternalDataLayerInstance::OnCreated(const UDataLayerAsset * Asset)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361861)

<a id="sym-1390832"></a>

## UExternalDataLayerInstance::IsReadOnly

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerInstance.h, строка 36 · prototype

```
bool UExternalDataLayerInstance::IsReadOnly(FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361867)

<a id="sym-1390833"></a>

## UExternalDataLayerInstance::CanUserAddActors

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerInstance.h, строка 37 · prototype

```
bool UExternalDataLayerInstance::CanUserAddActors(FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361862)

<a id="sym-1390834"></a>

## UExternalDataLayerInstance::CanUserRemoveActors

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerInstance.h, строка 38 · prototype

```
bool UExternalDataLayerInstance::CanUserRemoveActors(FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361863)

<a id="sym-1390835"></a>

## UExternalDataLayerInstance::CanAddActor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerInstance.h, строка 39 · prototype

```
bool UExternalDataLayerInstance::CanAddActor(AActor * Actor,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361864)

<a id="sym-1390836"></a>

## UExternalDataLayerInstance::CanRemoveActor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerInstance.h, строка 40 · prototype

```
bool UExternalDataLayerInstance::CanRemoveActor(AActor * Actor,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361865)

<a id="sym-1390837"></a>

## UExternalDataLayerInstance::CanHaveChildDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerInstance.h, строка 41 · prototype

```
bool UExternalDataLayerInstance::CanHaveChildDataLayerInstance(const UDataLayerInstance * DataLayerInstance) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361866)

<a id="sym-1390838"></a>

## UExternalDataLayerInstance::CanBeRemoved

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerInstance.h, строка 42 · function

```
bool UExternalDataLayerInstance::CanBeRemoved() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-1390839"></a>

## UExternalDataLayerInstance::PerformAddActor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerInstance.h, строка 49 · prototype

```
bool UExternalDataLayerInstance::PerformAddActor(AActor * Actor) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361868)

Комментарий исходника

```
~ Begin UDataLayerInstanceWithAsset Interface
```

<a id="sym-1390840"></a>

## UExternalDataLayerInstance::PerformRemoveActor

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerInstance.h, строка 50 · prototype

```
bool UExternalDataLayerInstance::PerformRemoveActor(AActor * Actor) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361869)

<a id="sym-1390841"></a>

## UExternalDataLayerManager::GetExternalDataLayerManager

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 32 · function

```
UExternalDataLayerManager * UExternalDataLayerManager::GetExternalDataLayerManager(const T * InObject)
```

AST · строки 32–36

```
34 Объявляет — UWorldPartition* WorldPartition = IsValid(InObject) ? FWorldPartitionHelpers::GetWorldPartition(InObject) : nullptr;
35 Возвращает WorldPartition ? WorldPartition->GetExternalDataLayerManager() : nullptr
```

<a id="sym-1390842"></a>

## UExternalDataLayerManager::UExternalDataLayerManager

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 40 · prototype

```
UE_API UExternalDataLayerManager::UExternalDataLayerManager()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361870)

Комментарий исходника

```
~ Begin Initialization/Deinitialization
```

<a id="sym-1390843"></a>

## UExternalDataLayerManager::Initialize

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 41 · prototype

```
UE_API void UExternalDataLayerManager::Initialize()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361872)

<a id="sym-1390844"></a>

## UExternalDataLayerManager::IsInitialized

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 42 · function

```
bool UExternalDataLayerManager::IsInitialized() const
```

AST · строки 42–42

```
42 Возвращает bIsInitialized
```

<a id="sym-1390845"></a>

## UExternalDataLayerManager::DeInitialize

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 43 · prototype

```
UE_API void UExternalDataLayerManager::DeInitialize()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361873)

<a id="sym-1390846"></a>

## UExternalDataLayerManager::Serialize

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 47 · prototype

```
UE_API void UExternalDataLayerManager::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361871)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1390847"></a>

## UExternalDataLayerManager::UpdateExternalDataLayerInjectionState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 51 · prototype

```
UE_API void UExternalDataLayerManager::UpdateExternalDataLayerInjectionState(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361889)

Комментарий исходника

```
~ Begin Injection/Removal
```

<a id="sym-1390848"></a>

## UExternalDataLayerManager::CanInjectExternalDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 52 · prototype

```
UE_API bool UExternalDataLayerManager::CanInjectExternalDataLayerAsset(const UExternalDataLayerAsset * InExternalDataLayerAsset,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361874)

<a id="sym-1390849"></a>

## UExternalDataLayerManager::IsExternalDataLayerInjected

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 53 · prototype

```
UE_API bool UExternalDataLayerManager::IsExternalDataLayerInjected(const UExternalDataLayerAsset * InExternalDataLayerAsset) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361878)

<a id="sym-1390850"></a>

## UExternalDataLayerManager::InjectExternalDataLayer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 54 · prototype

```
UE_API bool UExternalDataLayerManager::InjectExternalDataLayer(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361879)

<a id="sym-1390851"></a>

## UExternalDataLayerManager::RemoveExternalDataLayer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 55 · prototype

```
UE_API bool UExternalDataLayerManager::RemoveExternalDataLayer(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361884)

<a id="sym-1390852"></a>

## UExternalDataLayerManager::InjectIntoGameWorld

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 56 · prototype

```
UE_API bool UExternalDataLayerManager::InjectIntoGameWorld(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361880)

<a id="sym-1390853"></a>

## UExternalDataLayerManager::RemoveFromGameWorld

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 57 · prototype

```
UE_API bool UExternalDataLayerManager::RemoveFromGameWorld(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361881)

<a id="sym-1390854"></a>

## UExternalDataLayerManager::RegisterExternalStreamingObjectForGameWorld

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 58 · prototype

```
UE_API bool UExternalDataLayerManager::RegisterExternalStreamingObjectForGameWorld(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361875)

<a id="sym-1390855"></a>

## UExternalDataLayerManager::UnregisterExternalStreamingObjectForGameWorld

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 59 · prototype

```
UE_API bool UExternalDataLayerManager::UnregisterExternalStreamingObjectForGameWorld(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361876)

<a id="sym-1390856"></a>

## UExternalDataLayerManager::OnExternalDataLayerAssetRegistrationStateChanged

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 63 · prototype

```
UE_API void UExternalDataLayerManager::OnExternalDataLayerAssetRegistrationStateChanged(const UExternalDataLayerAsset * InExternalDataLayerAsset,EExternalDataLayerRegistrationState InOldState,EExternalDataLayerRegistrationState InNewState)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361888)

Комментарий исходника

```
Monitor when EDL state changes
```

<a id="sym-1390857"></a>

## UExternalDataLayerManager::GetExternalDataLayerLevelRootPath

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 65 · prototype

```
UE_API FString UExternalDataLayerManager::GetExternalDataLayerLevelRootPath(const UExternalDataLayerAsset * InExternalDataLayerAsset) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361882)

<a id="sym-1390858"></a>

## UExternalDataLayerManager::GetExternalStreamingObjectPackagePath

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 66 · prototype

```
UE_API FString UExternalDataLayerManager::GetExternalStreamingObjectPackagePath(const UExternalDataLayerAsset * InExternalDataLayerAsset) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361883)

<a id="sym-1390859"></a>

## UExternalDataLayerManager::GetExternalDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 67 · prototype

```
UE_API const UExternalDataLayerInstance * UExternalDataLayerManager::GetExternalDataLayerInstance(const UExternalDataLayerAsset * InExternalDataLayerAsset) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361887)

<a id="sym-1390860"></a>

## UExternalDataLayerManager::GetExternalDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 68 · prototype

```
UE_API UExternalDataLayerInstance * UExternalDataLayerManager::GetExternalDataLayerInstance(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361886)

<a id="sym-1390861"></a>

## UExternalDataLayerManager::GetDataLayerManager

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 69 · prototype

```
UE_API UDataLayerManager & UExternalDataLayerManager::GetDataLayerManager() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361885)

<a id="sym-1390862"></a>

## UExternalDataLayerManager::PreEditUndo

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 73 · prototype

```
UE_API void UExternalDataLayerManager::PreEditUndo()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361892)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1390863"></a>

## UExternalDataLayerManager::PostEditUndo

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 74 · prototype

```
UE_API void UExternalDataLayerManager::PostEditUndo()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361893)

<a id="sym-1390864"></a>

## UExternalDataLayerManager::RegisterExternalDataLayerActorDescContainer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 78 · prototype

```
UE_API UActorDescContainerInstance * UExternalDataLayerManager::RegisterExternalDataLayerActorDescContainer(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361900)

Комментарий исходника

```
Used in editor
```

<a id="sym-1390865"></a>

## UExternalDataLayerManager::UnregisterExternalDataLayerActorDescContainer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 79 · prototype

```
UE_API bool UExternalDataLayerManager::UnregisterExternalDataLayerActorDescContainer(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361904)

<a id="sym-1390866"></a>

## UExternalDataLayerManager::ValidateOnActorExternalDataLayerAssetChanged

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 80 · prototype

```
UE_API bool UExternalDataLayerManager::ValidateOnActorExternalDataLayerAssetChanged(AActor * InActor)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361909)

<a id="sym-1390867"></a>

## UExternalDataLayerManager::RegisterExternalDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 81 · prototype

```
UE_API bool UExternalDataLayerManager::RegisterExternalDataLayerInstance(UExternalDataLayerInstance * InExternalDataLayerInstance)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361903)

<a id="sym-1390868"></a>

## UExternalDataLayerManager::UnregisterExternalDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 82 · prototype

```
UE_API bool UExternalDataLayerManager::UnregisterExternalDataLayerInstance(UExternalDataLayerInstance * InExternalDataLayerInstance)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361905)

<a id="sym-1390869"></a>

## UExternalDataLayerManager::GetMatchingExternalDataLayerAssetForObjectPath

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 83 · prototype

```
UE_API const UExternalDataLayerAsset * UExternalDataLayerManager::GetMatchingExternalDataLayerAssetForObjectPath(const FSoftObjectPath & InObjectPath) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361891)

<a id="sym-1390870"></a>

## UExternalDataLayerManager::GetActorEditorContextCurrentExternalDataLayer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 84 · prototype

```
UE_API const UExternalDataLayerAsset * UExternalDataLayerManager::GetActorEditorContextCurrentExternalDataLayer() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361890)

<a id="sym-1390871"></a>

## UExternalDataLayerManager::GetWorldDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 85 · prototype

```
UE_API AWorldDataLayers * UExternalDataLayerManager::GetWorldDataLayers(const UExternalDataLayerAsset * InExternalDataLayerAsset,bool bInAllowCreate=false) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361910)

<a id="sym-1390872"></a>

## UExternalDataLayerManager::GetActorPackageName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 86 · prototype

```
UE_API FString UExternalDataLayerManager::GetActorPackageName(const UExternalDataLayerAsset * InExternalDataLayerAsset,const ULevel * InDestinationLevel,const FString & InActorPath) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361908)

<a id="sym-1390873"></a>

## UExternalDataLayerManager::CreateExternalStreamingObjectUsingStreamingGeneration

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 87 · prototype

```
UE_API URuntimeHashExternalStreamingObjectBase * UExternalDataLayerManager::CreateExternalStreamingObjectUsingStreamingGeneration(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361911)

<a id="sym-1390874"></a>

## UExternalDataLayerManager::HasInjectedExternalDataLayerAssets

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 88 · function

```
bool UExternalDataLayerManager::HasInjectedExternalDataLayerAssets() const
```

AST · строки 88–88

```
88 Возвращает InjectedExternalDataLayerAssets.Num() > 0
```

<a id="sym-1390875"></a>

## UExternalDataLayerManager::GetExternalStreamingObjectForDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 89 · prototype

```
UE_API URuntimeHashExternalStreamingObjectBase * UExternalDataLayerManager::GetExternalStreamingObjectForDataLayerAsset(const UExternalDataLayerAsset * InAsset) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361906)

<a id="sym-1390876"></a>

## UExternalDataLayerManager::PrepareEditorGameWorld

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 92 · prototype

```
UE_API void UExternalDataLayerManager::PrepareEditorGameWorld()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361894)

Комментарий исходника

```
Used for PIE/-game
```

<a id="sym-1390877"></a>

## UExternalDataLayerManager::ShutdownEditorGameWorld

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 93 · prototype

```
UE_API void UExternalDataLayerManager::ShutdownEditorGameWorld()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361895)

<a id="sym-1390878"></a>

## UExternalDataLayerManager::GetCellForCookPackage

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 96 · prototype

```
UE_API UWorldPartitionRuntimeCell * UExternalDataLayerManager::GetCellForCookPackage(const FString & InCookPackageName) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361896)

Комментарий исходника

```
~ Begin Cooking
```

<a id="sym-1390879"></a>

## UExternalDataLayerManager::GetExternalStreamingObjectForCookPackage

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 97 · prototype

```
UE_API URuntimeHashExternalStreamingObjectBase * UExternalDataLayerManager::GetExternalStreamingObjectForCookPackage(const FString & InCookPackageName) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361898)

<a id="sym-1390880"></a>

## UExternalDataLayerManager::ForEachExternalStreamingObjects

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 98 · prototype

```
UE_API void UExternalDataLayerManager::ForEachExternalStreamingObjects(TFunctionRef<bool (URuntimeHashExternalStreamingObjectBase *)> Func) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361907)

<a id="sym-1390881"></a>

## UExternalDataLayerManager::IsRunningGameOrInstancedWorldPartition

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerManager.h, строка 103 · function

```
bool UExternalDataLayerManager::IsRunningGameOrInstancedWorldPartition() const
```

AST · строки 103–103

```
103 Возвращает bIsRunningGameOrInstancedWorldPartition
```

<a id="sym-1390882"></a>

## FExternalDataLayerUID::IsValid

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerUID.h, строка 17 · prototype

```
UE_API bool FExternalDataLayerUID::IsValid() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361913)

<a id="sym-1390883"></a>

## FExternalDataLayerUID::operator uint32

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerUID.h, строка 18 · function

```
FExternalDataLayerUID::operator uint32() const
```

Границы Ctags · строки 18–18

```
18 Возвращает Value
```

<a id="sym-1390884"></a>

## FExternalDataLayerUID::ToString

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerUID.h, строка 20 · prototype

```
UE_API FString FExternalDataLayerUID::ToString() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361914)

<a id="sym-1390885"></a>

## FExternalDataLayerUID::FExternalDataLayerUID

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerUID.h, строка 22 · function

```
FExternalDataLayerUID::FExternalDataLayerUID(uint32 InValue=0)
```

Выполняет присваивание Value из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–22

```
22 Записывает в Value значение InValue
```

<a id="sym-1390886"></a>

## FExternalDataLayerUID::Parse

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerUID.h, строка 23 · prototype

```
UE_API bool FExternalDataLayerUID::Parse(const FString & InUIDString,FExternalDataLayerUID & OutUID)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361916)

<a id="sym-1390887"></a>

## FExternalDataLayerUID::NewUID

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerUID.h, строка 28 · prototype

```
UE_API FExternalDataLayerUID FExternalDataLayerUID::NewUID()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361915)

<a id="sym-1390888"></a>

## GetTypeHash

Source/Runtime/Engine/Public/WorldPartition/DataLayer/ExternalDataLayerUID.h, строка 34 · function

```
uint32 GetTypeHash(const FExternalDataLayerUID & InUID)
```

AST · строки 34–34

```
34 Возвращает InUID.Value
```

<a id="sym-1390889"></a>

## IDataLayerEditorModule::~IDataLayerEditorModule

Source/Runtime/Engine/Public/WorldPartition/DataLayer/IDataLayerEditorModule.h, строка 17 · prototype

```
IDataLayerEditorModule::~IDataLayerEditorModule()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1390890"></a>

## IDataLayerEditorModule::AddActorToDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/IDataLayerEditorModule.h, строка 18 · prototype

```
bool IDataLayerEditorModule::AddActorToDataLayers(AActor * Actor,const TArray<UDataLayerInstance * > & DataLayers)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390891"></a>

## IDataLayerEditorModule::SetActorEditorContextCurrentExternalDataLayer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/IDataLayerEditorModule.h, строка 19 · prototype

```
void IDataLayerEditorModule::SetActorEditorContextCurrentExternalDataLayer(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1390892"></a>

## FActorPlacementDataLayers::Reset

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 39 · function

```
void FActorPlacementDataLayers::Reset()
```

AST · строки 39–44

```
41 Вызывает DataLayerInstanceNames.Reset()
42 Записывает в ExternalDataLayerName значение NAME_None
43 Записывает в CurrentColorizedDataLayerInstanceName значение NAME_None
```

<a id="sym-1390893"></a>

## FWorldDataLayersEffectiveStates::FWorldDataLayersEffectiveStates

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 49 · prototype

```
FWorldDataLayersEffectiveStates::FWorldDataLayersEffectiveStates()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362005)

<a id="sym-1390894"></a>

## FWorldDataLayersEffectiveStates::GetAllEffectiveActiveDataLayerNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 50 · prototype

```
const TSet<FName> & FWorldDataLayersEffectiveStates::GetAllEffectiveActiveDataLayerNames() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362011)

<a id="sym-1390895"></a>

## FWorldDataLayersEffectiveStates::GetAllEffectiveLoadedDataLayerNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 51 · prototype

```
const TSet<FName> & FWorldDataLayersEffectiveStates::GetAllEffectiveLoadedDataLayerNames() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362012)

<a id="sym-1390896"></a>

## FWorldDataLayersEffectiveStates::GetDataLayerEffectiveRuntimeStateByName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 52 · prototype

```
EDataLayerRuntimeState FWorldDataLayersEffectiveStates::GetDataLayerEffectiveRuntimeStateByName(FName InDataLayerName) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362010)

<a id="sym-1390897"></a>

## FWorldDataLayersEffectiveStates::GetUpdateEpoch

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 53 · function

```
int32 FWorldDataLayersEffectiveStates::GetUpdateEpoch() const
```

AST · строки 53–53

```
53 Возвращает UpdateEpoch
```

<a id="sym-1390898"></a>

## FWorldDataLayersEffectiveStates::Reset

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 56 · prototype

```
void FWorldDataLayersEffectiveStates::Reset()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362009)

<a id="sym-1390899"></a>

## FWorldDataLayersEffectiveStates::SetReplicatedEffectiveActiveDataLayerNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 57 · prototype

```
void FWorldDataLayersEffectiveStates::SetReplicatedEffectiveActiveDataLayerNames(const TArray<FName> & InRepEffectiveActiveDataLayerNames)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362006)

<a id="sym-1390900"></a>

## FWorldDataLayersEffectiveStates::SetReplicatedEffectiveLoadedDataLayerNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 58 · prototype

```
void FWorldDataLayersEffectiveStates::SetReplicatedEffectiveLoadedDataLayerNames(const TArray<FName> & InRepEffectiveLoadedDataLayerNames)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362007)

<a id="sym-1390901"></a>

## FWorldDataLayersEffectiveStates::SetDataLayerEffectiveRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 59 · prototype

```
bool FWorldDataLayersEffectiveStates::SetDataLayerEffectiveRuntimeState(FName InDataLayerName,bool bIsLocalDataLayer,EDataLayerRuntimeState NewEffectiveRuntimeState,EDataLayerRuntimeState & OutOldEffectiveRuntimeState)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362008)

<a id="sym-1390902"></a>

## FWorldDataLayersEffectiveStates::GetReplicatedEffectiveActiveDataLayerNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 60 · function

```
const TSet<FName> & FWorldDataLayersEffectiveStates::GetReplicatedEffectiveActiveDataLayerNames() const
```

Границы Ctags · строки 60–60

```
60 Возвращает ReplicatedEffectiveActiveDataLayerNames
```

<a id="sym-1390903"></a>

## FWorldDataLayersEffectiveStates::GetReplicatedEffectiveLoadedDataLayerNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 61 · function

```
const TSet<FName> & FWorldDataLayersEffectiveStates::GetReplicatedEffectiveLoadedDataLayerNames() const
```

Границы Ctags · строки 61–61

```
61 Возвращает ReplicatedEffectiveLoadedDataLayerNames
```

<a id="sym-1390904"></a>

## AWorldDataLayers::PostLoad

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 87 · prototype

```
void AWorldDataLayers::PostLoad()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361987)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1390905"></a>

## AWorldDataLayers::Serialize

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 88 · prototype

```
void AWorldDataLayers::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361986)

<a id="sym-1390906"></a>

## AWorldDataLayers::PreEditUndo

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 93 · prototype

```
void AWorldDataLayers::PreEditUndo()
```

[Разбор связанной реализации](symbols-1362.md#sym-1362000)

<a id="sym-1390907"></a>

## AWorldDataLayers::PostEditUndo

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 94 · prototype

```
void AWorldDataLayers::PostEditUndo()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362001)

<a id="sym-1390908"></a>

## AWorldDataLayers::ShouldLevelKeepRefIfExternal

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 95 · prototype

```
bool AWorldDataLayers::ShouldLevelKeepRefIfExternal() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362003)

<a id="sym-1390909"></a>

## AWorldDataLayers::IsEditorOnly

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 96 · prototype

```
bool AWorldDataLayers::IsEditorOnly() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362004)

<a id="sym-1390910"></a>

## AWorldDataLayers::ShouldImport

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 97 · function

```
bool AWorldDataLayers::ShouldImport(FStringView ActorPropString,bool IsMovingLevel)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–97

```
97 Возвращает false
```

<a id="sym-1390911"></a>

## AWorldDataLayers::IsLockLocation

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 98 · function

```
bool AWorldDataLayers::IsLockLocation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 98–98

```
98 Возвращает true
```

<a id="sym-1390912"></a>

## AWorldDataLayers::IsUserManaged

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 99 · function

```
bool AWorldDataLayers::IsUserManaged() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 99–99

```
99 Возвращает false
```

<a id="sym-1390913"></a>

## AWorldDataLayers::ActorTypeSupportsDataLayer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 100 · function

```
bool AWorldDataLayers::ActorTypeSupportsDataLayer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–100

```
100 Возвращает false
```

<a id="sym-1390914"></a>

## AWorldDataLayers::ActorTypeSupportsExternalDataLayer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 101 · function

```
bool AWorldDataLayers::ActorTypeSupportsExternalDataLayer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–101

```
101 Возвращает false
```

<a id="sym-1390915"></a>

## AWorldDataLayers::CreateClassActorDesc

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 102 · prototype

```
TUniquePtr<class FWorldPartitionActorDesc> AWorldDataLayers::CreateClassActorDesc() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361947)

<a id="sym-1390916"></a>

## AWorldDataLayers::OnLoadedActorRemovedFromLevel

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 103 · prototype

```
void AWorldDataLayers::OnLoadedActorRemovedFromLevel()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361948)

<a id="sym-1390917"></a>

## AWorldDataLayers::Create

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 106 · prototype

```
AWorldDataLayers * AWorldDataLayers::Create(UWorld * World,FName InWorldDataLayerName=NAME_None)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361949)

<a id="sym-1390918"></a>

## AWorldDataLayers::Create

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 107 · prototype

```
AWorldDataLayers * AWorldDataLayers::Create(const FActorSpawnParameters & SpawnParameters)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361950)

<a id="sym-1390919"></a>

## AWorldDataLayers::IsEmpty

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 109 · prototype

```
bool AWorldDataLayers::IsEmpty() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361953)

<a id="sym-1390920"></a>

## AWorldDataLayers::CreateDataLayer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 112 · prototype

```
DataLayerInstanceType * AWorldDataLayers::CreateDataLayer(CreationsArgs...InCreationArgs)
```

[Разбор связанной реализации](symbols-1391.md#sym-1390987)

<a id="sym-1390921"></a>

## AWorldDataLayers::RemoveDataLayer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 114 · prototype

```
bool AWorldDataLayers::RemoveDataLayer(const UDataLayerInstance * InDataLayer,bool bInResolveActorDescContainers=true)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361956)

<a id="sym-1390922"></a>

## AWorldDataLayers::RemoveDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 115 · prototype

```
int32 AWorldDataLayers::RemoveDataLayers(const TArray<UDataLayerInstance * > & InDataLayerInstances,bool bInResolveActorDescContainers=true)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361955)

<a id="sym-1390923"></a>

## AWorldDataLayers::SetAllowRuntimeDataLayerEditing

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 116 · prototype

```
void AWorldDataLayers::SetAllowRuntimeDataLayerEditing(bool bInAllowRuntimeDataLayerEditing)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361957)

<a id="sym-1390924"></a>

## AWorldDataLayers::GetAllowRuntimeDataLayerEditing

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 117 · function

```
bool AWorldDataLayers::GetAllowRuntimeDataLayerEditing() const
```

AST · строки 117–117

```
117 Возвращает bAllowRuntimeDataLayerEditing
```

<a id="sym-1390925"></a>

## AWorldDataLayers::IsActorEditorContextCurrentColorized

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 119 · prototype

```
bool AWorldDataLayers::IsActorEditorContextCurrentColorized(const UDataLayerInstance * InDataLayerInstance) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361958)

<a id="sym-1390926"></a>

## AWorldDataLayers::IsInActorEditorContext

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 120 · prototype

```
bool AWorldDataLayers::IsInActorEditorContext(const UDataLayerInstance * InDataLayerInstance) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361959)

<a id="sym-1390927"></a>

## AWorldDataLayers::AddToActorEditorContext

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 121 · prototype

```
bool AWorldDataLayers::AddToActorEditorContext(UDataLayerInstance * InDataLayerInstance)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361961)

<a id="sym-1390928"></a>

## AWorldDataLayers::RemoveFromActorEditorContext

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 122 · prototype

```
bool AWorldDataLayers::RemoveFromActorEditorContext(UDataLayerInstance * InDataLayerInstance)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361962)

<a id="sym-1390929"></a>

## AWorldDataLayers::PushActorEditorContext

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 123 · prototype

```
void AWorldDataLayers::PushActorEditorContext(int32 InContextID,bool bDuplicateContext)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361963)

<a id="sym-1390930"></a>

## AWorldDataLayers::PopActorEditorContext

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 124 · prototype

```
void AWorldDataLayers::PopActorEditorContext(int32 InContextID)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361964)

<a id="sym-1390931"></a>

## AWorldDataLayers::GetActorEditorContextDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 125 · prototype

```
TArray<UDataLayerInstance * > AWorldDataLayers::GetActorEditorContextDataLayers() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361966)

<a id="sym-1390932"></a>

## AWorldDataLayers::GetDataLayerInstances

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 128 · prototype

```
TArray<const UDataLayerInstance * > AWorldDataLayers::GetDataLayerInstances(const TArray<UDataLayerAsset * > & InDataLayersAssets) const
```

Комментарий исходника

```
~ Begin Helper Functions
```

<a id="sym-1390933"></a>

## AWorldDataLayers::GetDataLayerInstances

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 129 · prototype

```
TArray<const UDataLayerInstance * > AWorldDataLayers::GetDataLayerInstances(const TArray<const UDataLayerAsset * > & InDataLayersAssets) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361952)

<a id="sym-1390934"></a>

## AWorldDataLayers::GetDataLayerInstanceNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 130 · prototype

```
TArray<FName> AWorldDataLayers::GetDataLayerInstanceNames(const TArray<const UDataLayerAsset * > & InDataLayersAssets) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361951)

<a id="sym-1390935"></a>

## AWorldDataLayers::OverwriteDataLayerRuntimeStates

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 136 · prototype

```
void AWorldDataLayers::OverwriteDataLayerRuntimeStates(const TArray<T> * InActiveDataLayers,const TArray<T> * InLoadedDataLayers)
```

Комментарий исходника

```
Allows overriding of DataLayers with PlayFromHere
```

<a id="sym-1390936"></a>

## AWorldDataLayers::IsReadOnly

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 138 · prototype

```
bool AWorldDataLayers::IsReadOnly(FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361996)

<a id="sym-1390937"></a>

## AWorldDataLayers::IsSubWorldDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 139 · prototype

```
bool AWorldDataLayers::IsSubWorldDataLayers() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361995)

<a id="sym-1390938"></a>

## AWorldDataLayers::SupportsExternalPackageDataLayerInstances

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 141 · prototype

```
bool AWorldDataLayers::SupportsExternalPackageDataLayerInstances() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361997)

<a id="sym-1390939"></a>

## AWorldDataLayers::IsUsingExternalPackageDataLayerInstances

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 142 · function

```
bool AWorldDataLayers::IsUsingExternalPackageDataLayerInstances() const
```

AST · строки 142–142

```
142 Возвращает bUseExternalPackageDataLayerInstances
```

<a id="sym-1390940"></a>

## AWorldDataLayers::SetUseExternalPackageDataLayerInstances

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 143 · prototype

```
bool AWorldDataLayers::SetUseExternalPackageDataLayerInstances(bool bInNewValue,bool bInInteractiveMode=false)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361998)

<a id="sym-1390941"></a>

## AWorldDataLayers::CanReferenceDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 146 · prototype

```
bool AWorldDataLayers::CanReferenceDataLayerAsset(const UDataLayerAsset * InDataLayerAsset,FText * OutFailureReason) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361991)

<a id="sym-1390942"></a>

## AWorldDataLayers::GetWorldPartitionWorldDataLayersName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 149 · function

```
FName AWorldDataLayers::GetWorldPartitionWorldDataLayersName()
```

Возвращает результат FName с аргументами "WorldDataLayers". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает FName("WorldDataLayers")
```

<a id="sym-1390943"></a>

## AWorldDataLayers::DumpDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 151 · prototype

```
void AWorldDataLayers::DumpDataLayers(FOutputDevice & OutputDevice) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361944)

<a id="sym-1390944"></a>

## AWorldDataLayers::ContainsDataLayer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 152 · prototype

```
bool AWorldDataLayers::ContainsDataLayer(const UDataLayerInstance * InDataLayer) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361967)

<a id="sym-1390945"></a>

## AWorldDataLayers::GetDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 153 · prototype

```
const UDataLayerInstance * AWorldDataLayers::GetDataLayerInstance(const FName & InDataLayerInstanceName) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361968)

<a id="sym-1390946"></a>

## AWorldDataLayers::GetDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 154 · prototype

```
const UDataLayerInstance * AWorldDataLayers::GetDataLayerInstance(const UDataLayerAsset * InDataLayerAsset) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361972)

<a id="sym-1390947"></a>

## AWorldDataLayers::GetDataLayerInstanceFromAssetName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 155 · prototype

```
const UDataLayerInstance * AWorldDataLayers::GetDataLayerInstanceFromAssetName(const FName & InDataLayerAssetPathName) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361970)

<a id="sym-1390948"></a>

## AWorldDataLayers::ForEachDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 157 · prototype

```
void AWorldDataLayers::ForEachDataLayerInstance(TFunctionRef<bool (UDataLayerInstance *)> Func)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361977)

<a id="sym-1390949"></a>

## AWorldDataLayers::ForEachDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 158 · prototype

```
void AWorldDataLayers::ForEachDataLayerInstance(TFunctionRef<bool (UDataLayerInstance *)> Func) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361978)

<a id="sym-1390950"></a>

## AWorldDataLayers::GetDataLayerInstances

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 160 · prototype

```
TArray<const UDataLayerInstance * > AWorldDataLayers::GetDataLayerInstances(const TArray<FName> & InDataLayerInstanceNames) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361979)

<a id="sym-1390951"></a>

## AWorldDataLayers::GetExternalDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 161 · prototype

```
const UExternalDataLayerInstance * AWorldDataLayers::GetExternalDataLayerInstance(const UExternalDataLayerAsset * InExternalDataLayerAsset) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361976)

<a id="sym-1390952"></a>

## AWorldDataLayers::IsExternalDataLayerWorldDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 162 · prototype

```
bool AWorldDataLayers::IsExternalDataLayerWorldDataLayers() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361974)

<a id="sym-1390953"></a>

## AWorldDataLayers::SetDataLayerRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 165 · prototype

```
bool AWorldDataLayers::SetDataLayerRuntimeState(const UDataLayerInstance * InDataLayerInstance,EDataLayerRuntimeState InState,bool bIsRecursive=false)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361924)

Комментарий исходника

```
DataLayer Runtime State
```

<a id="sym-1390954"></a>

## AWorldDataLayers::GetDataLayerRuntimeStateByName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 166 · prototype

```
EDataLayerRuntimeState AWorldDataLayers::GetDataLayerRuntimeStateByName(FName InDataLayerName) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361929)

<a id="sym-1390955"></a>

## AWorldDataLayers::GetDataLayerEffectiveRuntimeStateByName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 167 · prototype

```
EDataLayerRuntimeState AWorldDataLayers::GetDataLayerEffectiveRuntimeStateByName(FName InDataLAyerName) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361932)

<a id="sym-1390956"></a>

## AWorldDataLayers::GetEffectiveActiveDataLayerNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 168 · prototype

```
const TSet<FName> & AWorldDataLayers::GetEffectiveActiveDataLayerNames() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361934)

<a id="sym-1390957"></a>

## AWorldDataLayers::GetEffectiveLoadedDataLayerNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 169 · prototype

```
const TSet<FName> & AWorldDataLayers::GetEffectiveLoadedDataLayerNames() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361935)

<a id="sym-1390958"></a>

## AWorldDataLayers::OnDataLayerRuntimeStateChanged

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 171 · prototype

```
void AWorldDataLayers::OnDataLayerRuntimeStateChanged(const UDataLayerInstance * InDataLayer,EDataLayerRuntimeState InState)
```

Явное объявление · строки 171–171

```
171 Сетевой вызов NetMulticast. Целевая сторона исполнения — локально на сервере и на соответствующих клиентах при вызове сервером. Нативный обработчик называется OnDataLayerRuntimeStateChanged_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1362.md#sym-1361926)

<a id="sym-1390959"></a>

## AWorldDataLayers::GetDataLayersStateEpoch

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 172 · function

```
int32 AWorldDataLayers::GetDataLayersStateEpoch() const
```

AST · строки 172–172

```
172 Возвращает DataLayersStateEpoch
```

<a id="sym-1390960"></a>

## AWorldDataLayers::InitializeDataLayerRuntimeStates

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 175 · prototype

```
void AWorldDataLayers::InitializeDataLayerRuntimeStates()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361921)

<a id="sym-1390961"></a>

## AWorldDataLayers::ResetDataLayerRuntimeStates

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 176 · prototype

```
void AWorldDataLayers::ResetDataLayerRuntimeStates(bool bFlushNet=true)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361923)

<a id="sym-1390962"></a>

## AWorldDataLayers::OnRep_ActiveDataLayerNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 179 · prototype

```
void AWorldDataLayers::OnRep_ActiveDataLayerNames()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361927)

<a id="sym-1390963"></a>

## AWorldDataLayers::OnRep_LoadedDataLayerNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 182 · prototype

```
void AWorldDataLayers::OnRep_LoadedDataLayerNames()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361928)

<a id="sym-1390964"></a>

## AWorldDataLayers::OnRep_EffectiveActiveDataLayerNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 185 · prototype

```
void AWorldDataLayers::OnRep_EffectiveActiveDataLayerNames()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361930)

<a id="sym-1390965"></a>

## AWorldDataLayers::OnRep_EffectiveLoadedDataLayerNames

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 188 · prototype

```
void AWorldDataLayers::OnRep_EffectiveLoadedDataLayerNames()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361931)

<a id="sym-1390966"></a>

## AWorldDataLayers::GetEffectiveStates

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 199 · prototype

```
const FWorldDataLayersEffectiveStates & AWorldDataLayers::GetEffectiveStates() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361933)

<a id="sym-1390967"></a>

## AWorldDataLayers::AddExternalDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 202 · prototype

```
bool AWorldDataLayers::AddExternalDataLayerInstance(UExternalDataLayerInstance * ExternalDataLayerInstance)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361939)

Комментарий исходника

```
External Data Layers
```

<a id="sym-1390968"></a>

## AWorldDataLayers::RemoveExternalDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 203 · prototype

```
bool AWorldDataLayers::RemoveExternalDataLayerInstance(UExternalDataLayerInstance * ExternalDataLayerInstance)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361940)

<a id="sym-1390969"></a>

## AWorldDataLayers::GetExternalDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 204 · prototype

```
UExternalDataLayerInstance * AWorldDataLayers::GetExternalDataLayerInstance(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361975)

<a id="sym-1390970"></a>

## AWorldDataLayers::InitializeExternalPackageDataLayerInstances

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 208 · prototype

```
void AWorldDataLayers::InitializeExternalPackageDataLayerInstances()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361981)

Комментарий исходника

```
ExternalPackage Data Layer Instances
```

<a id="sym-1390971"></a>

## AWorldDataLayers::OnDataLayerManagerInitialized

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 211 · prototype

```
void AWorldDataLayers::OnDataLayerManagerInitialized()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361982)

<a id="sym-1390972"></a>

## AWorldDataLayers::OnDataLayerManagerDeinitialized

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 212 · prototype

```
void AWorldDataLayers::OnDataLayerManagerDeinitialized()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361985)

<a id="sym-1390973"></a>

## AWorldDataLayers::ResolveEffectiveRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 213 · prototype

```
void AWorldDataLayers::ResolveEffectiveRuntimeState(const UDataLayerInstance * InDataLayer,bool bInNotifyChange=true)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361936)

<a id="sym-1390974"></a>

## AWorldDataLayers::DumpDataLayerRecursively

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 214 · prototype

```
void AWorldDataLayers::DumpDataLayerRecursively(const UDataLayerInstance * DataLayer,FString Prefix,FOutputDevice & OutputDevice) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361941)

<a id="sym-1390975"></a>

## AWorldDataLayers::CanChangeDataLayerRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 215 · prototype

```
bool AWorldDataLayers::CanChangeDataLayerRuntimeState(const UDataLayerInstance * InDataLayerInstance,ESetDataLayerRuntimeStateError * OutReason=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1390976"></a>

## AWorldDataLayers::GetDataLayerInstances

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 218 · prototype

```
TSet<TObjectPtr<UDataLayerInstance>> & AWorldDataLayers::GetDataLayerInstances()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361980)

Комментарий исходника

```
~ Begin IDataLayerInstanceProvider interface
```

<a id="sym-1390977"></a>

## AWorldDataLayers::GetDataLayerInstances

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 219 · function

```
const TSet<TObjectPtr<UDataLayerInstance>> & AWorldDataLayers::GetDataLayerInstances() const
```

Границы Ctags · строки 219–219

```
219 Возвращает const_cast<AWorldDataLayers*>(this)->GetDataLayerInstances()
```

<a id="sym-1390978"></a>

## AWorldDataLayers::GetRootExternalDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 220 · function

```
const UExternalDataLayerInstance * AWorldDataLayers::GetRootExternalDataLayerInstance() const
```

AST · строки 220–220

```
220 Возвращает RootExternalDataLayerInstance
```

<a id="sym-1390979"></a>

## AWorldDataLayers::UpdateAccelerationTable

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 224 · prototype

```
void AWorldDataLayers::UpdateAccelerationTable(const UDataLayerInstance * DataLayerInstance,bool bIsAdding)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361990)

<a id="sym-1390980"></a>

## AWorldDataLayers::ActorTypeIsMainWorldOnly

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 228 · function

```
bool AWorldDataLayers::ActorTypeIsMainWorldOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 228–228

```
228 Возвращает true
```

<a id="sym-1390981"></a>

## AWorldDataLayers::AddDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 230 · prototype

```
void AWorldDataLayers::AddDataLayerInstance(UDataLayerInstance * InDataLayerInstance)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361954)

<a id="sym-1390982"></a>

## AWorldDataLayers::ResolveActorDescContainers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 231 · prototype

```
void AWorldDataLayers::ResolveActorDescContainers()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361999)

<a id="sym-1390983"></a>

## AWorldDataLayers::RemoveEditorDataLayers

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 232 · prototype

```
void AWorldDataLayers::RemoveEditorDataLayers()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361993)

<a id="sym-1390984"></a>

## AWorldDataLayers::UpdateCurrentColorizedDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 233 · prototype

```
void AWorldDataLayers::UpdateCurrentColorizedDataLayerInstance()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361960)

<a id="sym-1390985"></a>

## FWorldDataLayersEffectiveStatesAccessor::Get

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 321 · function

```
const FWorldDataLayersEffectiveStates & FWorldDataLayersEffectiveStatesAccessor::Get(const AWorldDataLayers * InWorldDataLayers)
```

Границы Ctags · строки 321–325

```
323 Вызывает check(InWorldDataLayers)
324 Возвращает InWorldDataLayers->GetEffectiveStates()
```

<a id="sym-1390986"></a>

## DEFINE_ACTORDESC_TYPE

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 332 · prototype

```
DEFINE_ACTORDESC_TYPE(AWorldDataLayers,FWorldDataLayersActorDesc)
```

[Одноимённые определения макроса](macros.md#macro-388)

<a id="sym-1390987"></a>

## AWorldDataLayers::CreateDataLayer

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 343 · function

```
DataLayerInstanceType * AWorldDataLayers::CreateDataLayer(CreationsArgs...InCreationArgs)
```

AST · строки 343–383

```
345 Объявляет — UClass* ClassToUse = DataLayerInstanceType::StaticClass();
346 Если (HasDataLayerInstanceClass<DataLayerInstanceType>::value)
347   Записывает в ClassToUse значение DataLayerInstanceType::GetDataLayerInstanceClass()
348 Объявляет — UPackage* ExternalPackage = nullptr;
349 Объявляет — UObject* OuterObject = this;
350 Объявляет — FName NewObjectName;
352 Если (IsUsingExternalPackageDataLayerInstances())
354   Вызывает check(SupportsExternalPackageDataLayerInstances())
355   Объявляет — const ULevel* Level = GetLevel();
356   Объявляет — const bool bIsTransient = (Level->IsInstancedLevel() && !Level->IsPersistentLevel()) || Level->GetPackage()->HasAnyPackageFlags(PKG_PlayInEditor);
357   Вызывает check(!bIsTransient)
360   Объявляет — const FGuid NewObjectGuid = FGuid::NewGuid();
361   Объявляет — FString ShortName = DataLayerInstanceType::StaticClass()->GetName() + TEXT("_UID_") + NewObjectGuid.ToString(EGuidFormats::UniqueObjectGuid);
362   Объявляет — TStringBuilderWithBuffer<TCHAR, NAME_SIZE> GloballyUniqueObjectPath;
363   Обновляет GloballyUniqueObjectPath операцией += с OuterObject->GetPathName()
364   Обновляет GloballyUniqueObjectPath операцией += с TEXT(".")
365   Обновляет GloballyUniqueObjectPath операцией += с ShortName
367   Записывает в ExternalPackage значение FExternalPackageHelper::CreateExternalPackage(OuterObject, *GloballyUniqueObjectPath, FExternalPackageHelper::GetDefaultExternalPackageFlags(), GetRootExternalDataLayerAsset())
368   Вызывает check(ExternalPackage)
369   Записывает в NewObjectName значение *ShortName
371 Иначе
373   Записывает в NewObjectName значение DataLayerInstanceType::MakeName(Forward<CreationsArgs>(InCreationArgs)...)
376 Объявляет — DataLayerInstanceType* NewDataLayer = NewObject<DataLayerInstanceType>(OuterObject, ClassToUse, NewObjectName, RF_Transactional, nullptr, /*bCopyTransientsFromClassDefaults*/false, /*InstanceGraph*/nullptr, ExternalPackage);
377 Вызывает check(NewDataLayer != nullptr)
378 Вызывает NewDataLayer->OnCreated(Forward<CreationsArgs>(InCreationArgs)...)
379 Вызывает AddDataLayerInstance(NewDataLayer)
381 Вызывает ResolveActorDescContainers()
382 Возвращает NewDataLayer
```

<a id="sym-1390988"></a>

## AWorldDataLayers::OverwriteDataLayerRuntimeStates

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 386 · function

```
void AWorldDataLayers::OverwriteDataLayerRuntimeStates(const TArray<IdentifierType> * InActiveDataLayers,const TArray<IdentifierType> * InLoadedDataLayers)
```

AST · строки 386–453

```
388 Если (GetLocalRole() == ROLE_Authority)
391   Объявляет — auto IdentifierToInstance = [this](const IdentifierType& Identifier) -> const UDataLayerInstance* { if constexpr (std::is_same_v<IdentifierType, TSoftObjectPtr<UDataLayerAsset>>) { return GetDataLayerInstance(Identifier.Get()); } else { return GetDataLayerInstance(Identifier); } };
403   Вызывает FlushNetDormancy()
406   Вызывает check(!GetWorld()->bMatchStarted)
408   Если (InActiveDataLayers)
410     Вызывает ActiveDataLayerNames.Empty(InActiveDataLayers->Num())
411     Перебор — for (const IdentifierType& DataLayerIdentitier : *InActiveDataLayers)
413       Объявляет — const UDataLayerInstance* DataLayerInstance = IdentifierToInstance(DataLayerIdentitier);
414       Если (DataLayerInstance && DataLayerInstance->IsRuntime())
416         Вызывает ActiveDataLayerNames.Add(DataLayerInstance->GetDataLayerFName())
419     Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(AWorldDataLayers, RepActiveDataLayerNames, this)
420     Записывает в RepActiveDataLayerNames значение ActiveDataLayerNames.Array()
424   Если (InLoadedDataLayers)
426     Вызывает LoadedDataLayerNames.Empty(InLoadedDataLayers->Num())
427     Перебор — for (const IdentifierType& DataLayerIdentitier : *InLoadedDataLayers)
429       Объявляет — const UDataLayerInstance* DataLayerInstance = IdentifierToInstance(DataLayerIdentitier);
430       Если (DataLayerInstance && DataLayerInstance->IsRuntime())
432         Вызывает LoadedDataLayerNames.Add(DataLayerInstance->GetDataLayerFName())
435     Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(AWorldDataLayers, RepLoadedDataLayerNames, this)
436     Записывает в RepLoadedDataLayerNames значение LoadedDataLayerNames.Array()
439   Вызывает ForEachDataLayerInstance([this](class UDataLayerInstance* DataLayerInstance) { if (DataLayerInstance->IsRuntime()) { ResolveEffectiveRuntimeState(DataLayerInstance, /*bNotifyChange*/false); } return true; })
448   Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(AWorldDataLayers, RepEffectiveActiveDataLayerNames, this)
449   Записывает в RepEffectiveActiveDataLayerNames значение EffectiveStates.GetReplicatedEffectiveActiveDataLayerNames().Array()
450   Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(AWorldDataLayers, RepEffectiveLoadedDataLayerNames, this)
451   Записывает в RepEffectiveLoadedDataLayerNames значение EffectiveStates.GetReplicatedEffectiveLoadedDataLayerNames().Array()
```

<a id="sym-1390989"></a>

## AWorldDataLayers::OverwriteDataLayerRuntimeStates::__anon8a90cc0a0102

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 392 · function

```
const UDataLayerInstance * AWorldDataLayers::OverwriteDataLayerRuntimeStates::__anon8a90cc0a0102(const IdentifierType& Identifier)
```

Лямбда AST · строки 392–401

```
391 Захват лямбды — [this]
393 Если (std::is_same_v<IdentifierType, TSoftObjectPtr<UDataLayerAsset>>)
395   Возвращает GetDataLayerInstance(Identifier.Get())
397 Иначе
399   Возвращает GetDataLayerInstance(Identifier)
```

<a id="sym-1390990"></a>

## AWorldDataLayers::OverwriteDataLayerRuntimeStates::__anon8a90cc0a0202

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayers.h, строка 440 · function

```
AWorldDataLayers::OverwriteDataLayerRuntimeStates::__anon8a90cc0a0202(class UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 440–446

```
439 Захват лямбды — [this]
441 Если (DataLayerInstance->IsRuntime())
443   Вызывает ResolveEffectiveRuntimeState(DataLayerInstance, /*bNotifyChange*/false)
445 Возвращает true
```

<a id="sym-1390991"></a>

## FDataLayerInstanceDesc::FDataLayerInstanceDesc

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayersActorDesc.h, строка 16 · prototype

```
FDataLayerInstanceDesc::FDataLayerInstanceDesc()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362021)

<a id="sym-1390992"></a>

## FDataLayerInstanceDesc::Init

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayersActorDesc.h, строка 17 · prototype

```
void FDataLayerInstanceDesc::Init(class UDataLayerInstance * DataLayerInstance)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362022)

<a id="sym-1390993"></a>

## FDataLayerInstanceDesc::GetName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayersActorDesc.h, строка 22 · function

```
FName FDataLayerInstanceDesc::GetName() const
```

AST · строки 22–22

```
22 Возвращает Name
```

<a id="sym-1390994"></a>

## FDataLayerInstanceDesc::GetParentName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayersActorDesc.h, строка 23 · function

```
FName FDataLayerInstanceDesc::GetParentName() const
```

AST · строки 23–23

```
23 Возвращает ParentName
```

<a id="sym-1390995"></a>

## FDataLayerInstanceDesc::IsUsingAsset

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayersActorDesc.h, строка 24 · function

```
bool FDataLayerInstanceDesc::IsUsingAsset() const
```

AST · строки 24–24

```
24 Возвращает bIsUsingAsset
```

<a id="sym-1390996"></a>

## FDataLayerInstanceDesc::GetAssetPath

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayersActorDesc.h, строка 25 · function

```
FName FDataLayerInstanceDesc::GetAssetPath() const
```

AST · строки 25–25

```
25 Возвращает AssetPath
```

<a id="sym-1390997"></a>

## FDataLayerInstanceDesc::GetDataLayerType

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayersActorDesc.h, строка 26 · prototype

```
EDataLayerType FDataLayerInstanceDesc::GetDataLayerType() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362017)

<a id="sym-1390998"></a>

## FDataLayerInstanceDesc::GetShortName

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayersActorDesc.h, строка 27 · prototype

```
FString FDataLayerInstanceDesc::GetShortName() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362018)

<a id="sym-1390999"></a>

## FDataLayerInstanceDesc::IsIncludedInActorFilterDefault

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayersActorDesc.h, строка 28 · function

```
bool FDataLayerInstanceDesc::IsIncludedInActorFilterDefault() const
```

AST · строки 28–28

```
28 Возвращает bIsIncludedInActorFilterDefault
```

<a id="sym-1391000"></a>

## FDataLayerInstanceDesc::GetInitialRuntimeState

Source/Runtime/Engine/Public/WorldPartition/DataLayer/WorldDataLayersActorDesc.h, строка 29 · prototype

```
EDataLayerRuntimeState FDataLayerInstanceDesc::GetInitialRuntimeState() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362019)

