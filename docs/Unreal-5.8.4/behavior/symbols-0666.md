# Записи 665001–666000

[По модулям](README.md) · [Предыдущий том](symbols-0665.md) · [Следующий том](symbols-0667.md)

<a id="sym-665001"></a>

## UMassReplicationSubsystem::DebugCheckArraysAreInSync

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 291 · prototype

```
UE_API void UMassReplicationSubsystem::DebugCheckArraysAreInSync()
```

[Разбор связанной реализации](symbols-0665.md#sym-664824)

<a id="sym-665002"></a>

## UE::Mass::Replication::TReplicationTraits::ExtractData

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 106 · prototype

```
UE::Mass::Replication::TReplicationTraits::ExtractData(Frag,Data)
```

Реализация для этой записи пока не установлена.

<a id="sym-665003"></a>

## UE::Mass::Replication::TReplicationTraits::ApplyData

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 114 · prototype

```
UE::Mass::Replication::TReplicationTraits::ApplyData(Frag,Data)
```

Реализация для этой записи пока не установлена.

<a id="sym-665004"></a>

## UE::Mass::Replication::CheckIsDirty

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 144 · function

```
bool UE::Mass::Replication::CheckIsDirty(const TReplicatedDataType & OldData,const TReplicatedDataType & NewData)
```

AST · строки 144–158

```
146 Если (TraitsHaveIsDirty<TReplicatedDataType>)
148   Возвращает TReplicationTraits<TReplicatedDataType>::IsDirty(OldData, NewData)
150 Иначе
150   Если (ReplicatedDataHasIsDirty<TReplicatedDataType>)
152     Возвращает TReplicatedDataType::IsDirty(OldData, NewData)
154   Иначе
156     Возвращает !(OldData == NewData)
```

<a id="sym-665005"></a>

## UE::Mass::Replication::TReplicationProcessorHandler::GetView

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 181 · function

```
TArrayView<const T> & UE::Mass::Replication::TReplicationProcessorHandler::GetView()
```

Границы Ctags · строки 181–184

```
183 Возвращает std::get<TArrayView<const T>>(FragmentViewLists)
```

<a id="sym-665006"></a>

## UE::Mass::Replication::TReplicationProcessorHandler::GetView

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 187 · function

```
const TArrayView<const T> & UE::Mass::Replication::TReplicationProcessorHandler::GetView() const
```

Границы Ctags · строки 187–190

```
189 Возвращает std::get<TArrayView<const T>>(FragmentViewLists)
```

<a id="sym-665007"></a>

## UE::Mass::Replication::TReplicationProcessorHandler::AddRequirements

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 192 · function

```
void UE::Mass::Replication::TReplicationProcessorHandler::AddRequirements(FMassEntityQuery & InQuery)
```

AST · строки 192–195

```
194 Операция — (InQuery.AddRequirement<TFragments>(EMassFragmentAccess::ReadOnly), ...)
```

<a id="sym-665008"></a>

## UE::Mass::Replication::TReplicationProcessorHandler::CacheFragmentViews

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 197 · function

```
void UE::Mass::Replication::TReplicationProcessorHandler::CacheFragmentViews(FMassExecutionContext & ExecContext)
```

AST · строки 197–205

```
199 Вызывает std::apply([&ExecContext](auto&... FragmentView) { (( FragmentView = ExecContext.GetFragmentView<TFragmentType<decltype(FragmentView)>>() ), ...); }, FragmentViewLists)
```

<a id="sym-665009"></a>

## UE::Mass::Replication::TReplicationProcessorHandler::CacheFragmentViews::__anon2e16fc7a0102

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 200 · function

```
UE::Mass::Replication::TReplicationProcessorHandler::CacheFragmentViews::__anon2e16fc7a0102(auto&... FragmentView)
```

Лямбда AST · строки 200–204

```
199 Захват лямбды — [&ExecContext]
201 Операция — (( FragmentView = ExecContext.GetFragmentView<TFragmentType<decltype(FragmentView)>>() ), ...)
```

<a id="sym-665010"></a>

## UE::Mass::Replication::TReplicationProcessorHandler::AddEntity

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 207 · function

```
void UE::Mass::Replication::TReplicationProcessorHandler::AddEntity(const int32 EntityIndex,FReplicatedDataType & OutReplicatedData) const
```

AST · строки 207–212

```
209 Операция — (( ExtractSingleFragment<TFragments>(EntityIndex, OutReplicatedData) ), ...)
```

<a id="sym-665011"></a>

## UE::Mass::Replication::TReplicationProcessorHandler::ModifyEntity

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 221 · function

```
requires TIsDerivedFrom<TClientBubbleHandler,IClientBubbleHandlerInterface>::Value void UE::Mass::Replication::TReplicationProcessorHandler::ModifyEntity(const FMassReplicatedAgentHandle Handle,const int32 EntityIndex,TClientBubbleHandler & ClientBubble)
```

AST · строки 221–231

```
223 Если (!TraitsHaveSkipEntityModification<FReplicatedDataType>)
225   Объявляет — FReplicatedDataType NewData;
226   Операция — (( ExtractSingleFragment<TFragments>(EntityIndex, NewData) ), ...)
229   Вызывает ClientBubble.SetBubbleData(Handle, NewData)
```

<a id="sym-665012"></a>

## UE::Mass::Replication::TReplicationProcessorHandler::ExtractSingleFragment

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 235 · function

```
void UE::Mass::Replication::TReplicationProcessorHandler::ExtractSingleFragment(const int32 EntityIndex,FReplicatedDataType & OutReplicatedData) const
```

AST · строки 235–246

```
237 Объявляет — const TFragment& Fragment = GetView<TFragment>()[EntityIndex];
238 Если (TraitsHaveExtractData<FReplicatedDataType, TFragment>)
240   Вызывает TReplicationTraits<FReplicatedDataType>::ExtractData(Fragment, OutReplicatedData)
242 Иначе
244   Записывает в OutReplicatedData значение Fragment
```

<a id="sym-665013"></a>

## UE::Mass::Replication::TClientBubbleFragmentHandler::GetView

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 273 · function

```
TArrayView<T> & UE::Mass::Replication::TClientBubbleFragmentHandler::GetView()
```

Границы Ctags · строки 273–276

```
275 Возвращает std::get<TArrayView<T>>(FragmentViewLists)
```

<a id="sym-665014"></a>

## UE::Mass::Replication::TClientBubbleFragmentHandler::GetView

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 279 · function

```
const TArrayView<T> & UE::Mass::Replication::TClientBubbleFragmentHandler::GetView() const
```

Границы Ctags · строки 279–282

```
281 Возвращает std::get<TArrayView<T>>(FragmentViewLists)
```

<a id="sym-665015"></a>

## UE::Mass::Replication::TClientBubbleFragmentHandler::AddRequirementsForSpawnQuery

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 285 · function

```
void UE::Mass::Replication::TClientBubbleFragmentHandler::AddRequirementsForSpawnQuery(FMassEntityQuery & InQuery)
```

AST · строки 285–288

```
287 Операция — (InQuery.AddRequirement<TFragments>(EMassFragmentAccess::ReadWrite), ...)
```

<a id="sym-665016"></a>

## UE::Mass::Replication::TClientBubbleFragmentHandler::CacheFragmentViewsForSpawnQuery

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 291 · function

```
void UE::Mass::Replication::TClientBubbleFragmentHandler::CacheFragmentViewsForSpawnQuery(FMassExecutionContext & InExecContext)
```

AST · строки 291–299

```
293 Вызывает std::apply([&InExecContext](auto&... FragmentView) { (( FragmentView = InExecContext.GetMutableFragmentView<TFragmentType<decltype(FragmentView)>>() ), ...); }, FragmentViewLists)
```

<a id="sym-665017"></a>

## UE::Mass::Replication::TClientBubbleFragmentHandler::CacheFragmentViewsForSpawnQuery::__anon2e16fc7a0202

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 294 · function

```
UE::Mass::Replication::TClientBubbleFragmentHandler::CacheFragmentViewsForSpawnQuery::__anon2e16fc7a0202(auto&... FragmentView)
```

Лямбда AST · строки 294–298

```
293 Захват лямбды — [&InExecContext]
295 Операция — (( FragmentView = InExecContext.GetMutableFragmentView<TFragmentType<decltype(FragmentView)>>() ), ...)
```

<a id="sym-665018"></a>

## UE::Mass::Replication::TClientBubbleFragmentHandler::ClearFragmentViewsForSpawnQuery

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 302 · function

```
void UE::Mass::Replication::TClientBubbleFragmentHandler::ClearFragmentViewsForSpawnQuery()
```

AST · строки 302–310

```
304 Вызывает std::apply([](auto&... FragmentView) { (( FragmentView = {} ), ...); }, FragmentViewLists)
```

<a id="sym-665019"></a>

## UE::Mass::Replication::TClientBubbleFragmentHandler::ClearFragmentViewsForSpawnQuery::__anon2e16fc7a0302

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 305 · function

```
UE::Mass::Replication::TClientBubbleFragmentHandler::ClearFragmentViewsForSpawnQuery::__anon2e16fc7a0302(auto&... FragmentView)
```

Лямбда AST · строки 305–309

```
304 Захват лямбды — []
306 Операция — (( FragmentView = {} ), ...)
```

<a id="sym-665020"></a>

## UE::Mass::Replication::TClientBubbleFragmentHandler::SetSpawnedEntityData

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 313 · function

```
void UE::Mass::Replication::TClientBubbleFragmentHandler::SetSpawnedEntityData(const int32 EntityIndex,const FReplicatedDataType & Data)
```

AST · строки 313–316

```
315 Операция — (ApplySingleFragment<TFragments>(EntityIndex, Data), ...)
```

<a id="sym-665021"></a>

## UE::Mass::Replication::TClientBubbleFragmentHandler::SetModifiedEntityData

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 319 · function

```
void UE::Mass::Replication::TClientBubbleFragmentHandler::SetModifiedEntityData(const FMassEntityView & EntityView,const FReplicatedDataType & Data)
```

AST · строки 319–325

```
321 Если (!TraitsHaveSkipEntityModification<FReplicatedDataType>)
323   Операция — (ApplyModifiedFragment<TFragments>(EntityView, Data), ...)
```

<a id="sym-665022"></a>

## UE::Mass::Replication::TClientBubbleFragmentHandler::ApplySingleFragment

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 329 · function

```
void UE::Mass::Replication::TClientBubbleFragmentHandler::ApplySingleFragment(const int32 EntityIndex,const FReplicatedDataType & Data)
```

AST · строки 329–333

```
331 Объявляет — TFragment& Fragment = GetView<TFragment>()[EntityIndex];
332 Вызывает ApplyToFragment(Fragment, Data)
```

<a id="sym-665023"></a>

## UE::Mass::Replication::TClientBubbleFragmentHandler::ApplyModifiedFragment

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 336 · function

```
void UE::Mass::Replication::TClientBubbleFragmentHandler::ApplyModifiedFragment(const FMassEntityView & EntityView,const FReplicatedDataType & Data)
```

AST · строки 336–340

```
338 Объявляет — TFragment& Fragment = EntityView.GetFragmentData<TFragment>();
339 Вызывает ApplyToFragment(Fragment, Data)
```

<a id="sym-665024"></a>

## UE::Mass::Replication::TClientBubbleFragmentHandler::ApplyToFragment

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 343 · function

```
void UE::Mass::Replication::TClientBubbleFragmentHandler::ApplyToFragment(TFragment & Fragment,const FReplicatedDataType & Data)
```

AST · строки 343–353

```
345 Если (TraitsHaveApplyData<FReplicatedDataType, TFragment>)
347   Вызывает TReplicationTraits<FReplicatedDataType>::ApplyData(Fragment, Data)
349 Иначе
351   Записывает в Fragment значение Data
```

<a id="sym-665025"></a>

## UE::Mass::Replication::TReplicationProcessorHandlerPack::AddRequirements

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 373 · function

```
void UE::Mass::Replication::TReplicationProcessorHandlerPack::AddRequirements(FMassEntityQuery & InQuery)
```

AST · строки 373–376

```
375 Операция — (TFragmentHandlers::AddRequirements(InQuery), ...)
```

<a id="sym-665026"></a>

## UE::Mass::Replication::TReplicationProcessorHandlerPack::CacheFragmentViews

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 378 · function

```
void UE::Mass::Replication::TReplicationProcessorHandlerPack::CacheFragmentViews(FMassExecutionContext & InExecContext)
```

AST · строки 378–386

```
380 Вызывает std::apply([&InExecContext](auto&... FragmentHandler) { (( FragmentHandler.CacheFragmentViews(InExecContext) ), ...); }, FragmentHandlers)
```

<a id="sym-665027"></a>

## UE::Mass::Replication::TReplicationProcessorHandlerPack::CacheFragmentViews::__anon2e16fc7a0402

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 381 · function

```
UE::Mass::Replication::TReplicationProcessorHandlerPack::CacheFragmentViews::__anon2e16fc7a0402(auto&... FragmentHandler)
```

Лямбда AST · строки 381–385

```
380 Захват лямбды — [&InExecContext]
382 Операция — (( FragmentHandler.CacheFragmentViews(InExecContext) ), ...)
```

<a id="sym-665028"></a>

## UE::Mass::Replication::TReplicationProcessorHandlerPack::AddEntity

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 389 · function

```
void UE::Mass::Replication::TReplicationProcessorHandlerPack::AddEntity(const int32 EntityIndex,TReplicatedEntityData & ReplicatedEntity) const
```

AST · строки 389–398

```
391 Вызывает std::apply([&ReplicatedEntity, EntityIndex](auto&... FragmentHandler) { (( FragmentHandler.AddEntity(EntityIndex, ReplicatedEntity .template GetReplicatedData<TReplicatedData<decltype(FragmentHandler)>>()) ), ...); }, FragmentHandlers)
```

<a id="sym-665029"></a>

## UE::Mass::Replication::TReplicationProcessorHandlerPack::AddEntity::__anon2e16fc7a0502

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 392 · function

```
UE::Mass::Replication::TReplicationProcessorHandlerPack::AddEntity::__anon2e16fc7a0502(auto&... FragmentHandler)
```

Лямбда AST · строки 392–397

```
391 Захват лямбды — [&ReplicatedEntity, EntityIndex]
393 Операция — (( FragmentHandler.AddEntity(EntityIndex, ReplicatedEntity .template GetReplicatedData<TReplicatedData<decltype(FragmentHandler)>>()) ), ...)
```

<a id="sym-665030"></a>

## UE::Mass::Replication::TReplicationProcessorHandlerPack::ModifyEntity

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 402 · function

```
requires TIsDerivedFrom<TClientBubbleHandler,IClientBubbleHandlerInterface>::Value void UE::Mass::Replication::TReplicationProcessorHandlerPack::ModifyEntity(const FMassReplicatedAgentHandle Handle,const int32 EntityIndex,TClientBubbleHandler & ClientBubble)
```

AST · строки 402–410

```
404 Вызывает std::apply([Handle, EntityIndex, &ClientBubble](auto&... FragmentHandler) { (( FragmentHandler.ModifyEntity(Handle, EntityIndex, ClientBubble) ), ...); }, FragmentHandlers)
```

<a id="sym-665031"></a>

## UE::Mass::Replication::TReplicationProcessorHandlerPack::ModifyEntity::__anon2e16fc7a0602

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 405 · function

```
UE::Mass::Replication::TReplicationProcessorHandlerPack::ModifyEntity::__anon2e16fc7a0602(auto&... FragmentHandler)
```

Лямбда AST · строки 405–409

```
404 Захват лямбды — [Handle, EntityIndex, &ClientBubble]
406 Операция — (( FragmentHandler.ModifyEntity(Handle, EntityIndex, ClientBubble) ), ...)
```

<a id="sym-665032"></a>

## UE::Mass::Replication::TCachedSpawnQuery::GetSpawnQuery

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 428 · function

```
FMassEntityQuery & UE::Mass::Replication::TCachedSpawnQuery::GetSpawnQuery(const TSharedRef<FMassEntityManager> & EntityManager)
```

Границы Ctags · строки 428–437

```
430 Если (!SpawnQuery.IsInitialized())
432   Вызывает SpawnQuery.Initialize(EntityManager)
433   Вызывает static_cast<THandlers*>(this)->AddRequirementsForSpawnQuery(SpawnQuery)
434   Вызывает SpawnQuery.AddRequirement<FMassNetworkIDFragment>(EMassFragmentAccess::ReadWrite)
436 Возвращает SpawnQuery
```

<a id="sym-665033"></a>

## UE::Mass::Replication::TClientBubbleDataHandlerPack::AddRequirementsForSpawnQuery

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 455 · function

```
void UE::Mass::Replication::TClientBubbleDataHandlerPack::AddRequirementsForSpawnQuery(FMassEntityQuery & InQuery)
```

AST · строки 455–458

```
457 Операция — (TFragmentHandlers::AddRequirementsForSpawnQuery(InQuery), ...)
```

<a id="sym-665034"></a>

## UE::Mass::Replication::TClientBubbleDataHandlerPack::CacheFragmentViewsForSpawnQuery

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 460 · function

```
void UE::Mass::Replication::TClientBubbleDataHandlerPack::CacheFragmentViewsForSpawnQuery(FMassExecutionContext & InExecContext)
```

AST · строки 460–468

```
462 Вызывает std::apply([&InExecContext](auto&... FragmentHandler) { (( FragmentHandler.CacheFragmentViewsForSpawnQuery(InExecContext) ), ...); }, FragmentHandlers)
```

<a id="sym-665035"></a>

## UE::Mass::Replication::TClientBubbleDataHandlerPack::CacheFragmentViewsForSpawnQuery::__anon2e16fc7a0702

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 463 · function

```
UE::Mass::Replication::TClientBubbleDataHandlerPack::CacheFragmentViewsForSpawnQuery::__anon2e16fc7a0702(auto&... FragmentHandler)
```

Лямбда AST · строки 463–467

```
462 Захват лямбды — [&InExecContext]
464 Операция — (( FragmentHandler.CacheFragmentViewsForSpawnQuery(InExecContext) ), ...)
```

<a id="sym-665036"></a>

## UE::Mass::Replication::TClientBubbleDataHandlerPack::ClearFragmentViewsForSpawnQuery

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 470 · function

```
void UE::Mass::Replication::TClientBubbleDataHandlerPack::ClearFragmentViewsForSpawnQuery()
```

AST · строки 470–478

```
472 Вызывает std::apply([](auto&... FragmentHandler) { (( FragmentHandler.ClearFragmentViewsForSpawnQuery() ), ...); }, FragmentHandlers)
```

<a id="sym-665037"></a>

## UE::Mass::Replication::TClientBubbleDataHandlerPack::ClearFragmentViewsForSpawnQuery::__anon2e16fc7a0802

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 473 · function

```
UE::Mass::Replication::TClientBubbleDataHandlerPack::ClearFragmentViewsForSpawnQuery::__anon2e16fc7a0802(auto&... FragmentHandler)
```

Лямбда AST · строки 473–477

```
472 Захват лямбды — []
474 Операция — (( FragmentHandler.ClearFragmentViewsForSpawnQuery() ), ...)
```

<a id="sym-665038"></a>

## UE::Mass::Replication::TClientBubbleDataHandlerPack::SetSpawnedEntityData

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 481 · function

```
void UE::Mass::Replication::TClientBubbleDataHandlerPack::SetSpawnedEntityData(const FMassEntityView & EntityView,const TReplicatedEntityData & ReplicatedEntity,const int32 EntityIndex)
```

AST · строки 481–490

```
483 Вызывает std::apply([&ReplicatedEntity, EntityIndex](auto&... FragmentHandler) { (( FragmentHandler.SetSpawnedEntityData(EntityIndex, ReplicatedEntity .template GetReplicatedData<TReplicatedData<decltype(FragmentHandler)>>()) ), ...); }, FragmentHandlers)
```

<a id="sym-665039"></a>

## UE::Mass::Replication::TClientBubbleDataHandlerPack::SetSpawnedEntityData::__anon2e16fc7a0902

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 484 · function

```
UE::Mass::Replication::TClientBubbleDataHandlerPack::SetSpawnedEntityData::__anon2e16fc7a0902(auto&... FragmentHandler)
```

Лямбда AST · строки 484–489

```
483 Захват лямбды — [&ReplicatedEntity, EntityIndex]
485 Операция — (( FragmentHandler.SetSpawnedEntityData(EntityIndex, ReplicatedEntity .template GetReplicatedData<TReplicatedData<decltype(FragmentHandler)>>()) ), ...)
```

<a id="sym-665040"></a>

## UE::Mass::Replication::TClientBubbleDataHandlerPack::SetModifiedEntityData

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTemplates.h, строка 493 · function

```
void UE::Mass::Replication::TClientBubbleDataHandlerPack::SetModifiedEntityData(const FMassEntityView & EntityView,const TReplicatedEntityData & ReplicatedEntity)
```

AST · строки 493–499

```
495 Операция — (( TFragmentHandlers::SetModifiedEntityData(EntityView, ReplicatedEntity .template GetReplicatedData<TReplicatedData<TFragmentHandlers>>()) ), ...)
```

<a id="sym-665041"></a>

## UMassReplicationTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTrait.h, строка 19 · prototype

```
UE_API void UMassReplicationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664828)

<a id="sym-665042"></a>

## FReplicatedAgentPositionYawData::FReplicatedAgentPositionYawData

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTransformHandlers.h, строка 35 · function

```
FReplicatedAgentPositionYawData::FReplicatedAgentPositionYawData()
```

AST · строки 35–37

```
36 Инициализирует — : Position(ForceInitToZero)
37 Пустое тело функции.
```

<a id="sym-665043"></a>

## FReplicatedAgentPositionYawData::SetPosition

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTransformHandlers.h, строка 39 · function

```
void FReplicatedAgentPositionYawData::SetPosition(const FVector & InPosition)
```

Выполняет присваивание Position из InPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в Position значение InPosition
```

<a id="sym-665044"></a>

## FReplicatedAgentPositionYawData::GetPosition

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTransformHandlers.h, строка 40 · function

```
const FVector & FReplicatedAgentPositionYawData::GetPosition() const
```

Границы Ctags · строки 40–40

```
40 Возвращает Position
```

<a id="sym-665045"></a>

## FReplicatedAgentPositionYawData::SetYaw

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTransformHandlers.h, строка 42 · function

```
void FReplicatedAgentPositionYawData::SetYaw(const float InYaw)
```

Выполняет присваивание Yaw из InYaw. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в Yaw значение InYaw
```

<a id="sym-665046"></a>

## FReplicatedAgentPositionYawData::GetYaw

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTransformHandlers.h, строка 43 · function

```
float FReplicatedAgentPositionYawData::GetYaw() const
```

AST · строки 43–43

```
43 Возвращает Yaw
```

<a id="sym-665047"></a>

## TMassClientBubbleTransformHandler::TMassClientBubbleTransformHandler

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTransformHandlers.h, строка 67 · function

```
TMassClientBubbleTransformHandler::TMassClientBubbleTransformHandler(TClientBubbleHandlerBase<AgentArrayItem> & InOwnerHandler)
```

AST · строки 67–69

```
68 Инициализирует — : OwnerHandler(InOwnerHandler)
69 Пустое тело функции.
```

<a id="sym-665048"></a>

## TMassClientBubbleTransformHandler::SetBubblePositionYawFromTransform

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTransformHandlers.h, строка 73 · prototype

```
void TMassClientBubbleTransformHandler::SetBubblePositionYawFromTransform(const FMassReplicatedAgentHandle Handle,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0666.md#sym-665055)

Комментарий исходника

```
Sets the position and yaw data in the client bubble on the server
```

<a id="sym-665049"></a>

## TMassClientBubbleTransformHandler::AddRequirementsForSpawnQuery

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTransformHandlers.h, строка 83 · prototype

```
void TMassClientBubbleTransformHandler::AddRequirementsForSpawnQuery(FMassEntityQuery & InQuery)
```

[Разбор связанной реализации](symbols-0666.md#sym-665056)

Комментарий исходника

```
When entities are spawned in Mass by the replication system on the client, a spawn query is used to set the data on the spawned entities.
The following functions are used to configure the query and then set the position and yaw data.
```

<a id="sym-665050"></a>

## TMassClientBubbleTransformHandler::CacheFragmentViewsForSpawnQuery

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTransformHandlers.h, строка 84 · prototype

```
void TMassClientBubbleTransformHandler::CacheFragmentViewsForSpawnQuery(FMassExecutionContext & InExecContext)
```

[Разбор связанной реализации](symbols-0666.md#sym-665057)

<a id="sym-665051"></a>

## TMassClientBubbleTransformHandler::ClearFragmentViewsForSpawnQuery

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTransformHandlers.h, строка 85 · prototype

```
void TMassClientBubbleTransformHandler::ClearFragmentViewsForSpawnQuery()
```

[Разбор связанной реализации](symbols-0666.md#sym-665058)

<a id="sym-665052"></a>

## TMassClientBubbleTransformHandler::SetSpawnedEntityData

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTransformHandlers.h, строка 87 · prototype

```
void TMassClientBubbleTransformHandler::SetSpawnedEntityData(const int32 EntityIdx,const FReplicatedAgentPositionYawData & ReplicatedPathData) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665059)

<a id="sym-665053"></a>

## TMassClientBubbleTransformHandler::SetModifiedEntityData

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTransformHandlers.h, строка 90 · prototype

```
void TMassClientBubbleTransformHandler::SetModifiedEntityData(const FMassEntityView & EntityView,const FReplicatedAgentPositionYawData & ReplicatedPathData)
```

[Разбор связанной реализации](symbols-0666.md#sym-665060)

Комментарий исходника

```
Call this when an Entity that has already been spawned is modified on the client
```

<a id="sym-665054"></a>

## TMassClientBubbleTransformHandler::SetEntityData

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTransformHandlers.h, строка 97 · prototype

```
void TMassClientBubbleTransformHandler::SetEntityData(FTransformFragment & TransformFragment,const FReplicatedAgentPositionYawData & ReplicatedPositionYawData)
```

[Разбор связанной реализации](symbols-0666.md#sym-665061)

<a id="sym-665055"></a>

## TMassClientBubbleTransformHandler::SetBubblePositionYawFromTransform

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTransformHandlers.h, строка 108 · function

```
void TMassClientBubbleTransformHandler::SetBubblePositionYawFromTransform(const FMassReplicatedAgentHandle Handle,const FTransform & Transform)
```

AST · строки 108–141

```
110 Объявляет — bool bMarkDirty = false;
112 Объявляет — AgentArrayItem& Item = OwnerHandler.GetAgentItem(Handle);
114 Вызывает checkf(Item.Agent.GetNetID().IsValid(), TEXT("Pos should not be updated on FCrowdFastArrayItem's that have an Invalid ID! First Add the Agent!"))
117 Объявляет — FReplicatedAgentPositionYawData& ReplicatedPositionYaw = Item.Agent.GetReplicatedPositionYawDataMutable();
120 Объявляет — const FVector Pos = Transform.GetLocation();
121 Если (!Pos.Equals(ReplicatedPositionYaw.GetPosition(), UE::Mass::Replication::PositionReplicateTolerance))
123   Вызывает ReplicatedPositionYaw.SetPosition(Pos)
124   Записывает в bMarkDirty значение true
127 Объявляет — const float Yaw = static_cast<float>(FMath::DegreesToRadians(Transform.GetRotation().Rotator().Yaw));
130 Если (FMath::Abs(FMath::FindDeltaAngleRadians(Yaw, ReplicatedPositionYaw.GetYaw())) > UE::Mass::Replication::YawReplicateTolerance)
132   Вызывает ReplicatedPositionYaw.SetYaw(Yaw)
133   Записывает в bMarkDirty значение true
136 Если (bMarkDirty)
138   Вызывает OwnerHandler.MarkItemDirty(Item)
```

<a id="sym-665056"></a>

## TMassClientBubbleTransformHandler::AddRequirementsForSpawnQuery

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTransformHandlers.h, строка 146 · function

```
void TMassClientBubbleTransformHandler::AddRequirementsForSpawnQuery(FMassEntityQuery & InQuery)
```

AST · строки 146–149

```
148 Вызывает InQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-665057"></a>

## TMassClientBubbleTransformHandler::CacheFragmentViewsForSpawnQuery

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTransformHandlers.h, строка 154 · function

```
void TMassClientBubbleTransformHandler::CacheFragmentViewsForSpawnQuery(FMassExecutionContext & InExecContext)
```

AST · строки 154–157

```
156 Записывает в TransformList значение InExecContext.GetMutableFragmentView<FTransformFragment>()
```

<a id="sym-665058"></a>

## TMassClientBubbleTransformHandler::ClearFragmentViewsForSpawnQuery

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTransformHandlers.h, строка 162 · function

```
void TMassClientBubbleTransformHandler::ClearFragmentViewsForSpawnQuery()
```

AST · строки 162–165

```
164 Записывает в TransformList значение TArrayView<FTransformFragment>()
```

<a id="sym-665059"></a>

## TMassClientBubbleTransformHandler::SetSpawnedEntityData

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTransformHandlers.h, строка 170 · function

```
void TMassClientBubbleTransformHandler::SetSpawnedEntityData(const int32 EntityIdx,const FReplicatedAgentPositionYawData & ReplicatedPositionYawData) const
```

AST · строки 170–175

```
172 Объявляет — FTransformFragment& TransformFragment = TransformList[EntityIdx];
174 Вызывает SetEntityData(TransformFragment, ReplicatedPositionYawData)
```

<a id="sym-665060"></a>

## TMassClientBubbleTransformHandler::SetModifiedEntityData

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTransformHandlers.h, строка 180 · function

```
void TMassClientBubbleTransformHandler::SetModifiedEntityData(const FMassEntityView & EntityView,const FReplicatedAgentPositionYawData & ReplicatedPositionYawData)
```

AST · строки 180–185

```
182 Объявляет — FTransformFragment& TransformFragment = EntityView.GetFragmentData<FTransformFragment>();
184 Вызывает SetEntityData(TransformFragment, ReplicatedPositionYawData)
```

<a id="sym-665061"></a>

## TMassClientBubbleTransformHandler::SetEntityData

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTransformHandlers.h, строка 190 · function

```
void TMassClientBubbleTransformHandler::SetEntityData(FTransformFragment & TransformFragment,const FReplicatedAgentPositionYawData & ReplicatedPositionYawData)
```

AST · строки 190–194

```
192 Вызывает TransformFragment.GetMutableTransform().SetLocation(ReplicatedPositionYawData.GetPosition())
193 Вызывает TransformFragment.GetMutableTransform().SetRotation(FQuat(FVector::UpVector, ReplicatedPositionYawData.GetYaw()))
```

<a id="sym-665062"></a>

## FMassReplicationProcessorTransformHandlerBase::AddRequirements

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTransformHandlers.h, строка 203 · prototype

```
void FMassReplicationProcessorTransformHandlerBase::AddRequirements(FMassEntityQuery & InQuery)
```

[Разбор связанной реализации](symbols-0665.md#sym-664829)

<a id="sym-665063"></a>

## FMassReplicationProcessorTransformHandlerBase::CacheFragmentViews

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTransformHandlers.h, строка 204 · prototype

```
void FMassReplicationProcessorTransformHandlerBase::CacheFragmentViews(FMassExecutionContext & ExecContext)
```

[Разбор связанной реализации](symbols-0665.md#sym-664830)

<a id="sym-665064"></a>

## FMassReplicationProcessorPositionYawHandler::AddEntity

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTransformHandlers.h, строка 220 · prototype

```
void FMassReplicationProcessorPositionYawHandler::AddEntity(const int32 EntityIdx,FReplicatedAgentPositionYawData & InOUtReplicatedPathData) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664831)

<a id="sym-665065"></a>

## FMassReplicationProcessorPositionYawHandler::ModifyEntity

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTransformHandlers.h, строка 223 · prototype

```
void FMassReplicationProcessorPositionYawHandler::ModifyEntity(const FMassReplicatedAgentHandle Handle,const int32 EntityIdx,TMassClientBubbleTransformHandler<AgentArrayItem> & BubblePathHandler)
```

[Разбор связанной реализации](symbols-0666.md#sym-665066)

<a id="sym-665066"></a>

## FMassReplicationProcessorPositionYawHandler::ModifyEntity

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTransformHandlers.h, строка 227 · function

```
void FMassReplicationProcessorPositionYawHandler::ModifyEntity(const FMassReplicatedAgentHandle Handle,const int32 EntityIdx,TMassClientBubbleTransformHandler<AgentArrayItem> & BubbleTransformHandler)
```

AST · строки 227–232

```
229 Объявляет — const FTransformFragment& TransformFragment = TransformList[EntityIdx];
231 Вызывает BubbleTransformHandler.SetBubblePositionYawFromTransform(Handle, TransformFragment.GetTransform())
```

<a id="sym-665067"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTypes.h, строка 67 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMassReplication,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-665068"></a>

## FMassReplicatedAgentHandle::FMassReplicatedAgentHandle

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTypes.h, строка 78 · prototype

```
FMassReplicatedAgentHandle::FMassReplicatedAgentHandle()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-665069"></a>

## FMassReplicatedAgentHandle::FMassReplicatedAgentHandle

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTypes.h, строка 81 · function

```
FMassReplicatedAgentHandle::FMassReplicatedAgentHandle(int32 InIndex,uint32 InSerialNumber)
```

AST · строки 81–83

```
81 Инициализирует — : FCompactIndexedHandleBase(InIndex, InSerialNumber)
82 Пустое тело функции.
```

<a id="sym-665070"></a>

## FMassClientHandle::FMassClientHandle

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTypes.h, строка 94 · prototype

```
FMassClientHandle::FMassClientHandle()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-665071"></a>

## FMassClientHandle::FMassClientHandle

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTypes.h, строка 97 · function

```
FMassClientHandle::FMassClientHandle(int32 InIndex,uint32 InSerialNumber)
```

AST · строки 97–99

```
97 Инициализирует — : FIndexedHandleBase(InIndex, InSerialNumber)
98 Пустое тело функции.
```

<a id="sym-665072"></a>

## FMassBubbleInfoClassHandle::FMassBubbleInfoClassHandle

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTypes.h, строка 109 · prototype

```
FMassBubbleInfoClassHandle::FMassBubbleInfoClassHandle()
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-665073"></a>

## FMassBubbleInfoClassHandle::FMassBubbleInfoClassHandle

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTypes.h, строка 112 · function

```
FMassBubbleInfoClassHandle::FMassBubbleInfoClassHandle(int32 InIndex)
```

AST · строки 112–114

```
112 Инициализирует — : FSimpleIndexedHandleBase(InIndex)
113 Пустое тело функции.
```

<a id="sym-665074"></a>

## FReplicatedAgentBase::FReplicatedAgentBase

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTypes.h, строка 122 · prototype

```
FReplicatedAgentBase::FReplicatedAgentBase()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-665075"></a>

## FReplicatedAgentBase::FReplicatedAgentBase

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTypes.h, строка 124 · function

```
FReplicatedAgentBase::FReplicatedAgentBase(FMassNetworkID InNetID,FMassEntityTemplateID InTemplateID)
```

AST · строки 124–127

```
125 Инициализирует — : NetID(InNetID) , TemplateID(InTemplateID)
127 Пустое тело функции.
```

<a id="sym-665076"></a>

## FReplicatedAgentBase::SetNetID

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTypes.h, строка 129 · function

```
void FReplicatedAgentBase::SetNetID(FMassNetworkID InNetID)
```

Выполняет присваивание NetID из InNetID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–129

```
129 Записывает в NetID значение InNetID
```

<a id="sym-665077"></a>

## FReplicatedAgentBase::GetNetID

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTypes.h, строка 130 · function

```
FMassNetworkID FReplicatedAgentBase::GetNetID() const
```

AST · строки 130–130

```
130 Возвращает NetID
```

<a id="sym-665078"></a>

## FReplicatedAgentBase::SetTemplateID

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTypes.h, строка 132 · function

```
void FReplicatedAgentBase::SetTemplateID(FMassEntityTemplateID InTemplateID)
```

Выполняет присваивание TemplateID из InTemplateID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–132

```
132 Записывает в TemplateID значение InTemplateID
```

<a id="sym-665079"></a>

## FReplicatedAgentBase::GetTemplateID

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTypes.h, строка 133 · function

```
FMassEntityTemplateID FReplicatedAgentBase::GetTemplateID() const
```

AST · строки 133–133

```
133 Возвращает TemplateID
```

<a id="sym-665080"></a>

## FMassReplicatedAgentData::Invalidate

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTypes.h, строка 149 · function

```
void FMassReplicatedAgentData::Invalidate()
```

AST · строки 149–155

```
151 Вызывает Handle.Invalidate()
152 Записывает в LastUpdateTime значение 0.
153 Записывает в LOD значение EMassLOD::Off
154 Записывает в bPendingDestruction значение false
```

<a id="sym-665081"></a>

## FMassReplicationEntityInfo::FMassReplicationEntityInfo

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTypes.h, строка 167 · prototype

```
FMassReplicationEntityInfo::FMassReplicationEntityInfo()
```

Явное объявление · строки 167–167

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-665082"></a>

## FMassReplicationEntityInfo::FMassReplicationEntityInfo

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationTypes.h, строка 168 · function

```
FMassReplicationEntityInfo::FMassReplicationEntityInfo(FMassEntityHandle InEntity,int32 InReplicationID)
```

AST · строки 168–171

```
169 Инициализирует — : Entity(InEntity) , ReplicationID(InReplicationID)
171 Пустое тело функции.
```

<a id="sym-665083"></a>

## UMassDistanceLODProcessor::UMassDistanceLODProcessor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassDistanceLODProcessor.cpp, строка 15 · function

```
UMassDistanceLODProcessor::UMassDistanceLODProcessor()
```

AST · строки 15–21

```
17 Записывает в bAutoRegisterWithProcessingPhases значение true
18 Записывает в ExecutionFlags значение (int32)(EProcessorExecutionFlags::AllNetModes)
19 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::LOD
20 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::LODCollector)
```

<a id="sym-665084"></a>

## UMassDistanceLODProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassDistanceLODProcessor.cpp, строка 23 · function

```
void UMassDistanceLODProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 23–47

```
25 Объявляет — FMassEntityQuery BaseQuery(EntityManager);
26 Вызывает BaseQuery.AddTagRequirement<FMassDistanceLODProcessorTag>(EMassFragmentPresence::All)
27 Вызывает BaseQuery.AddRequirement<FMassViewerInfoFragment>(EMassFragmentAccess::ReadOnly)
28 Вызывает BaseQuery.AddRequirement<FMassRepresentationLODFragment>(EMassFragmentAccess::ReadWrite)
29 Вызывает BaseQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
30 Вызывает BaseQuery.AddConstSharedRequirement<FMassDistanceLODParameters>()
31 Вызывает BaseQuery.AddSharedRequirement<FMassDistanceLODSharedFragment>(EMassFragmentAccess::ReadWrite)
33 Записывает в CloseEntityQuery значение BaseQuery
34 Вызывает CloseEntityQuery.AddTagRequirement<FMassVisibilityCulledByDistanceTag>(EMassFragmentPresence::None)
35 Вызывает CloseEntityQuery.RegisterWithProcessor(*this)
37 Записывает в FarEntityQuery значение BaseQuery
38 Вызывает FarEntityQuery.AddTagRequirement<FMassVisibilityCulledByDistanceTag>(EMassFragmentPresence::All)
39 Вызывает FarEntityQuery.AddChunkRequirement<FMassVisualizationChunkFragment>(EMassFragmentAccess::ReadOnly)
40 Вызывает FarEntityQuery.SetChunkFilter(&FMassVisualizationChunkFragment::ShouldUpdateVisualizationForChunk)
41 Вызывает FarEntityQuery.RegisterWithProcessor(*this)
43 Записывает в DebugEntityQuery значение BaseQuery
44 Вызывает DebugEntityQuery.RegisterWithProcessor(*this)
46 Вызывает ProcessorRequirements.AddSubsystemRequirement<UMassLODSubsystem>(EMassFragmentAccess::ReadOnly)
```

<a id="sym-665085"></a>

## UMassDistanceLODProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassDistanceLODProcessor.cpp, строка 49 · function

```
void UMassDistanceLODProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST с фрагментами · строки 49–118

```
51 Если (bForceOFFLOD)
53   Вызывает CloseEntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { FMassDistanceLODSharedFragment& LODSharedFragment = Context.GetMutableSharedFragment<FMassDistanceLODSharedFragment>(); TArrayView<FMassRepresentationLODFragment> RepresentationLODList = Context.GetMutableFragmentView<FMassRepresentationLODFragment>(); LODSharedFragment.LODCalculator.ForceOffLOD(Context, RepresentationLODList); })
59   Завершает вызов без значения
63 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(PrepareExecution) const
64 Объявляет — UMassLODSubsystem& LODSubsystem = Context.GetSubsystemChecked<UMassLODSubsystem>();
65 Объявляет — const TArray<FViewerInfo>& Viewers = LODSubsystem.GetViewers();
66 Вызывает EntityManager.ForEachSharedFragment<FMassDistanceLODSharedFragment>([this, &Viewers](FMassDistanceLODSharedFragment& LODSharedFragment) { if (FilterTag == LODSharedFragment.FilterTag) { LODSharedFragment.LODCalculator.PrepareExecution(Viewers); } })
76 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CalculateLOD)
78 Объявляет — auto CalculateLOD = [this](FMassExecutionContext& Context) { FMassDistanceLODSharedFragment& LODSharedFragment = Context.GetMutableSharedFragment<FMassDistanceLODSharedFragment>(); TArrayView<FMassRepresentationLODFragment> RepresentationLODList = Context.GetMutableFragmentView<FMassRepresentationLODFragment>(); TConstArrayView<FMassViewerInfoFragment> ViewerInfoList = Context.GetFragmentView<FMassViewerInfoFragment>(); LODSharedFragment.LODCalculator.CalculateLOD(Context, ViewerInfoList, RepresentationLODList); };
85 Вызывает CloseEntityQuery.ForEachEntityChunk(Context, CalculateLOD)
86 Вызывает FarEntityQuery.ForEachEntityChunk(Context, CalculateLOD)
89 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
91   Если (UE::Mass::Representation::Debug::DebugRepresentationLOD == 1 || UE::Mass::Representation::Debug::DebugRepresentationLOD >= 3)
93     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DebugDisplayLOD)
94     Если (UWorld* DebugDrawingWorld = UE::Mass::Debug::GetDebugDrawWorld(Context))
96       Вызывает DebugEntityQuery.ForEachEntityChunk(Context, [DebugDrawingWorld](FMassExecutionContext& LocalContext) { FMassDistanceLODSharedFragment& LODSharedFragment = LocalContext.GetMutableSharedFragment<FMassDistanceLODSharedFragment>(); TConstArrayView<FMassRepresentationLODFragment> RepresentationLODList = LocalContext.GetFragmentView<FMassRepresentationLODFragment>(); TConstArrayView<FTransformFragment> TransformList = LocalContext.GetFragmentView<FTransformFragment>(); LODSharedFragment.LODCalculator.DebugDisplaySignificantLOD(LocalContext, RepresentationLODList, TransformList, DebugDrawingWorld, UE::Mass::Representation::Debug::DebugRepresentationLODMaxSignificance); })
106   Если (UE::Mass::Representation::Debug::DebugRepresentationLOD >= 2)
108     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VisLogLOD)
109     Вызывает DebugEntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { FMassDistanceLODSharedFragment& LODSharedFragment = Context.GetMutableSharedFragment<FMassDistanceLODSharedFragment>(); TConstArrayView<FMassRepresentationLODFragment> RepresentationLODList = Context.GetFragmentView<FMassRepresentationLODFragment>(); TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>(); LODSharedFragment.LODCalculator.VisLogSignificantLOD(Context, RepresentationLODList, TransformList, this, UE::Mass::Representation::Debug::DebugRepresentationLODMaxSignificance); })
```

<a id="sym-665086"></a>

## UMassDistanceLODProcessor::Execute::__anond675012b0102

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassDistanceLODProcessor.cpp, строка 54 · function

```
UMassDistanceLODProcessor::Execute::__anond675012b0102(FMassExecutionContext& Context)
```

Лямбда AST · строки 54–58

```
53 Захват лямбды — [this]
55 Объявляет — FMassDistanceLODSharedFragment& LODSharedFragment = Context.GetMutableSharedFragment<FMassDistanceLODSharedFragment>();
56 Объявляет — TArrayView<FMassRepresentationLODFragment> RepresentationLODList = Context.GetMutableFragmentView<FMassRepresentationLODFragment>();
57 Вызывает LODSharedFragment.LODCalculator.ForceOffLOD(Context, RepresentationLODList)
```

<a id="sym-665087"></a>

## UMassDistanceLODProcessor::Execute::__anond675012b0202

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassDistanceLODProcessor.cpp, строка 67 · function

```
UMassDistanceLODProcessor::Execute::__anond675012b0202(FMassDistanceLODSharedFragment& LODSharedFragment)
```

Лямбда AST · строки 67–72

```
66 Захват лямбды — [this, &Viewers]
68 Если (FilterTag == LODSharedFragment.FilterTag)
70   Вызывает LODSharedFragment.LODCalculator.PrepareExecution(Viewers)
```

<a id="sym-665088"></a>

## UMassDistanceLODProcessor::Execute::__anond675012b0302

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassDistanceLODProcessor.cpp, строка 79 · function

```
UMassDistanceLODProcessor::Execute::__anond675012b0302(FMassExecutionContext& Context)
```

Лямбда AST · строки 79–84

```
78 Захват лямбды — [this]
80 Объявляет — FMassDistanceLODSharedFragment& LODSharedFragment = Context.GetMutableSharedFragment<FMassDistanceLODSharedFragment>();
81 Объявляет — TArrayView<FMassRepresentationLODFragment> RepresentationLODList = Context.GetMutableFragmentView<FMassRepresentationLODFragment>();
82 Объявляет — TConstArrayView<FMassViewerInfoFragment> ViewerInfoList = Context.GetFragmentView<FMassViewerInfoFragment>();
83 Вызывает LODSharedFragment.LODCalculator.CalculateLOD(Context, ViewerInfoList, RepresentationLODList)
```

<a id="sym-665089"></a>

## UMassDistanceLODProcessor::Execute::__anond675012b0402

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassDistanceLODProcessor.cpp, строка 97 · function

```
UMassDistanceLODProcessor::Execute::__anond675012b0402(FMassExecutionContext& LocalContext)
```

Лямбда AST · строки 97–102

```
96 Захват лямбды — [DebugDrawingWorld]
98 Объявляет — FMassDistanceLODSharedFragment& LODSharedFragment = LocalContext.GetMutableSharedFragment<FMassDistanceLODSharedFragment>();
99 Объявляет — TConstArrayView<FMassRepresentationLODFragment> RepresentationLODList = LocalContext.GetFragmentView<FMassRepresentationLODFragment>();
100 Объявляет — TConstArrayView<FTransformFragment> TransformList = LocalContext.GetFragmentView<FTransformFragment>();
101 Вызывает LODSharedFragment.LODCalculator.DebugDisplaySignificantLOD(LocalContext, RepresentationLODList, TransformList, DebugDrawingWorld, UE::Mass::Representation::Debug::DebugRepresentationLODMaxSignificance)
```

<a id="sym-665090"></a>

## UMassDistanceLODProcessor::Execute::__anond675012b0502

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassDistanceLODProcessor.cpp, строка 110 · function

```
UMassDistanceLODProcessor::Execute::__anond675012b0502(FMassExecutionContext& Context)
```

Лямбда AST · строки 110–115

```
109 Захват лямбды — [this]
111 Объявляет — FMassDistanceLODSharedFragment& LODSharedFragment = Context.GetMutableSharedFragment<FMassDistanceLODSharedFragment>();
112 Объявляет — TConstArrayView<FMassRepresentationLODFragment> RepresentationLODList = Context.GetFragmentView<FMassRepresentationLODFragment>();
113 Объявляет — TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>();
114 Вызывает LODSharedFragment.LODCalculator.VisLogSignificantLOD(Context, RepresentationLODList, TransformList, this, UE::Mass::Representation::Debug::DebugRepresentationLODMaxSignificance)
```

<a id="sym-665091"></a>

## UMassDistanceVisualizationTrait::UMassDistanceVisualizationTrait

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassDistanceVisualizationTrait.cpp, строка 19 · function

```
UMassDistanceVisualizationTrait::UMassDistanceVisualizationTrait()
```

AST · строки 19–37

```
21 Записывает в RepresentationSubsystemClass значение UMassRepresentationSubsystem::StaticClass()
23 Записывает в Params.RepresentationActorManagementClass значение UMassRepresentationActorManagement::StaticClass()
24 Записывает в Params.LODRepresentation[EMassLOD::High] значение EMassRepresentationType::HighResSpawnedActor
25 Записывает в Params.LODRepresentation[EMassLOD::Medium] значение EMassRepresentationType::LowResSpawnedActor
26 Записывает в Params.LODRepresentation[EMassLOD::Low] значение EMassRepresentationType::StaticMeshInstance
27 Записывает в Params.LODRepresentation[EMassLOD::Off] значение EMassRepresentationType::None
29 Записывает в LODParams.LODDistance[EMassLOD::High] значение 0.f
30 Записывает в LODParams.LODDistance[EMassLOD::Medium] значение 1000.f
31 Записывает в LODParams.LODDistance[EMassLOD::Low] значение 2500.f
32 Записывает в LODParams.LODDistance[EMassLOD::Off] значение 10000.f
34 Записывает в LODParams.BufferHysteresisOnDistancePercentage значение 10.0f
36 Записывает в bAllowServerSideVisualization значение false
```

<a id="sym-665092"></a>

## UMassDistanceVisualizationTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassDistanceVisualizationTrait.cpp, строка 39 · function

```
void UMassDistanceVisualizationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 39–98

```
42 Если (World.IsNetMode(NM_DedicatedServer) && !bAllowServerSideVisualization && !BuildContext.IsInspectingData())
45   Завершает вызов без значения
48 Вызывает BuildContext.RequireFragment<FMassViewerInfoFragment>()
49 Вызывает BuildContext.RequireFragment<FTransformFragment>()
50 Вызывает BuildContext.RequireFragment<FMassActorFragment>()
52 Объявляет — FMassEntityManager& EntityManager = UE::Mass::Utils::GetEntityManagerChecked(World);
54 Объявляет — UMassRepresentationSubsystem* RepresentationSubsystem = Cast<UMassRepresentationSubsystem>(World.GetSubsystemBase(RepresentationSubsystemClass));
55 Если (RepresentationSubsystem == nullptr && !BuildContext.IsInspectingData())
57   Вызывает UE_LOGF(LogMassRepresentation, Error, "Expecting a valid class for the representation subsystem")
58   Записывает в RepresentationSubsystem значение UWorld::GetSubsystem<UMassRepresentationSubsystem>(&World)
59   Вызывает check(RepresentationSubsystem)
62 Объявляет — FMassRepresentationSubsystemSharedFragment SubsystemSharedFragment;
63 Записывает в SubsystemSharedFragment.RepresentationSubsystem значение RepresentationSubsystem
64 Объявляет — FSharedStruct SubsystemFragment = EntityManager.GetOrCreateSharedFragment(SubsystemSharedFragment);
65 Вызывает BuildContext.AddSharedFragment(SubsystemFragment)
67 Если (!Params.RepresentationActorManagementClass && !BuildContext.IsInspectingData())
69   Вызывает UE_LOGF(LogMassRepresentation, Error, "Expecting a valid class for the representation actor management")
71 Объявляет — FConstSharedStruct ParamsFragment = EntityManager.GetOrCreateConstSharedFragment(Params);
72 Вызывает ParamsFragment.Get<const FMassRepresentationParameters>().ComputeCachedValues()
73 Вызывает BuildContext.AddConstSharedFragment(ParamsFragment)
75 Объявляет — FMassRepresentationFragment& RepresentationFragment = BuildContext.AddFragment_GetRef<FMassRepresentationFragment>();
76 Если (LIKELY(!BuildContext.IsInspectingData()))
78   Если (bRegisterStaticMeshDesc && !BuildContext.IsInspectingData())
80     Записывает в RepresentationFragment.StaticMeshDescHandle значение RepresentationSubsystem->FindOrAddStaticMeshDesc(StaticMeshInstanceDesc)
82   Записывает в RepresentationFragment.HighResTemplateActorIndex значение HighResTemplateActor.Get() ? RepresentationSubsystem->FindOrAddTemplateActor(HighResTemplateActor.Get()) : INDEX_NONE
83   Записывает в RepresentationFragment.LowResTemplateActorIndex значение LowResTemplateActor.Get() ? RepresentationSubsystem->FindOrAddTemplateActor(LowResTemplateActor.Get()) : INDEX_NONE
86 Объявляет — FConstSharedStruct LODParamsFragment = EntityManager.GetOrCreateConstSharedFragment(LODParams);
87 Вызывает BuildContext.AddConstSharedFragment(LODParamsFragment)
89 Объявляет — FSharedStruct LODSharedFragment = EntityManager.GetOrCreateSharedFragment<FMassDistanceLODSharedFragment>(FConstStructView::Make(LODParams), LODParams);
90 Вызывает BuildContext.AddSharedFragment(LODSharedFragment)
92 Вызывает BuildContext.AddFragment<FMassRepresentationLODFragment>()
93 Вызывает BuildContext.AddTag<FMassVisibilityCulledByDistanceTag>()
94 Вызывает BuildContext.AddChunkFragment<FMassVisualizationChunkFragment>()
96 Вызывает BuildContext.AddTag<FMassDistanceLODProcessorTag>()
97 Вызывает BuildContext.AddTag<FMassVisualizationProcessorTag>()
```

<a id="sym-665093"></a>

## UMassDistanceVisualizationTrait::DestroyTemplate

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassDistanceVisualizationTrait.cpp, строка 100 · function

```
void UMassDistanceVisualizationTrait::DestroyTemplate(const UWorld & World) const
```

AST · строки 100–107

```
102 Если (UMassRepresentationSubsystem* RepresentationSubsystem = Cast<UMassRepresentationSubsystem>(World.GetSubsystemBase(RepresentationSubsystemClass)))
104   Вызывает RepresentationSubsystem->ReleaseTemplate(HighResTemplateActor)
105   Вызывает RepresentationSubsystem->ReleaseTemplate(LowResTemplateActor)
```

<a id="sym-665094"></a>

## UMassMovableVisualizationTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassMovableVisualizationTrait.cpp, строка 9 · function

```
void UMassMovableVisualizationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 9–23

```
11 Если (!bAllowServerSideVisualization && World.IsNetMode(NM_DedicatedServer) && !BuildContext.IsInspectingData())
14   Завершает вызов без значения
17 Перебор — for (FMassStaticMeshInstanceVisualizationMeshDesc& MeshDesc : StaticMeshInstanceDesc.Meshes)
19   Записывает в MeshDesc.Mobility значение EComponentMobility::Movable
22 Вызывает Super::BuildTemplate(BuildContext, World)
```

<a id="sym-665095"></a>

## UMassRepresentationActorManagement::GetSpawnPriority

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationActorManagement.cpp, строка 12 · function

```
float UMassRepresentationActorManagement::GetSpawnPriority(const FMassRepresentationLODFragment & Representation) const
```

AST · строки 12–16

```
15 Возвращает Representation.LODSignificance - (Representation.Visibility == EMassVisibility::CanBeSeen ? 1.0f : 0.0f)
```

<a id="sym-665096"></a>

## UMassRepresentationActorManagement::GetOrSpawnActor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationActorManagement.cpp, строка 18 · function

```
AActor * UMassRepresentationActorManagement::GetOrSpawnActor(UMassRepresentationSubsystem & RepresentationSubsystem,FMassEntityManager & EntityManager,const FMassEntityHandle MassAgent,const FTransform & Transform,const int16 TemplateActorIndex,FMassActorSpawnRequestHandle & InOutSpawnRequestHandle,const float Priority) const
```

AST · строки 18–27

```
22 Объявляет — TSharedRef<FMassEntityManager> SharedEntityManager = EntityManager.AsShared();
24 Возвращает RepresentationSubsystem.GetOrRequestSpawnActorFromTemplate(MassAgent, Transform, TemplateActorIndex, InOutSpawnRequestHandle, Priority, FMassActorPreSpawnDelegate::CreateUObject(this, &UMassRepresentationActorManagement::OnPreActorSpawn, SharedEntityManager), FMassActorPostSpawnDelegate::CreateUObject(this, &UMassRepresentationActorManagement::OnPostActorSpawn, SharedEntityManager))
```

<a id="sym-665097"></a>

## UMassRepresentationActorManagement::SetActorEnabled

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationActorManagement.cpp, строка 30 · function

```
void UMassRepresentationActorManagement::SetActorEnabled(const EMassActorEnabledType EnabledType,AActor & Actor,const int32 EntityIdx,FMassCommandBuffer & CommandBuffer) const
```

AST · строки 30–45

```
32 Объявляет — const bool bEnabled = EnabledType != EMassActorEnabledType::Disabled;
33 Если (Actor.IsActorTickEnabled() != bEnabled)
35   Вызывает Actor.SetActorTickEnabled(bEnabled)
37 Если (Actor.GetActorEnableCollision() != bEnabled)
40   Вызывает CommandBuffer.PushCommand<FMassDeferredSetCommand>([&Actor, bEnabled](FMassEntityManager&) { Actor.SetActorEnableCollision(bEnabled); })
```

<a id="sym-665098"></a>

## UMassRepresentationActorManagement::SetActorEnabled::__anond3a8a10a0102

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationActorManagement.cpp, строка 41 · function

```
UMassRepresentationActorManagement::SetActorEnabled::__anond3a8a10a0102(FMassEntityManager&)
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — [&Actor, bEnabled]
42 Вызывает Actor.SetActorEnableCollision(bEnabled)
```

<a id="sym-665099"></a>

## UMassRepresentationActorManagement::TeleportActor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationActorManagement.cpp, строка 47 · function

```
void UMassRepresentationActorManagement::TeleportActor(const FTransform & Transform,AActor & Actor,FMassCommandBuffer & CommandBuffer) const
```

AST · строки 47–56

```
49 Если (!Actor.GetTransform().Equals(Transform))
51   Вызывает CommandBuffer.PushCommand<FMassDeferredSetCommand>([&Actor, Transform](FMassEntityManager&) { Actor.SetActorTransform(Transform, /*bSweep*/false, /*OutSweepHitResult*/nullptr, ETeleportType::TeleportPhysics); })
```

<a id="sym-665100"></a>

## UMassRepresentationActorManagement::TeleportActor::__anond3a8a10a0202

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationActorManagement.cpp, строка 52 · function

```
UMassRepresentationActorManagement::TeleportActor::__anond3a8a10a0202(FMassEntityManager&)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — [&Actor, Transform]
53 Вызывает Actor.SetActorTransform(Transform, /*bSweep*/false, /*OutSweepHitResult*/nullptr, ETeleportType::TeleportPhysics)
```

<a id="sym-665101"></a>

## UMassRepresentationActorManagement::IsActorReadyForRepresentation

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationActorManagement.cpp, строка 58 · function

```
bool UMassRepresentationActorManagement::IsActorReadyForRepresentation(const AActor & Actor) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–61

```
60 Возвращает true
```

<a id="sym-665102"></a>

## UMassRepresentationActorManagement::OnPreActorSpawn

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationActorManagement.cpp, строка 63 · function

```
void UMassRepresentationActorManagement::OnPreActorSpawn(const FMassActorSpawnRequestHandle & SpawnRequestHandle,FConstStructView SpawnRequest,TSharedRef<FMassEntityManager> EntityManager) const
```

AST · строки 63–90

```
65 Объявляет — const FMassActorSpawnRequest& MassActorSpawnRequest = SpawnRequest.Get<const FMassActorSpawnRequest>();
66 Объявляет — const FMassEntityView EntityView(*EntityManager, MassActorSpawnRequest.MassAgent);
67 Объявляет — FMassActorFragment& ActorInfo = EntityView.GetFragmentData<FMassActorFragment>();
68 Объявляет — FMassRepresentationFragment& Representation = EntityView.GetFragmentData<FMassRepresentationFragment>();
69 Объявляет — UMassRepresentationSubsystem* RepresentationSubsystem = EntityView.GetSharedFragmentData<FMassRepresentationSubsystemSharedFragment>().RepresentationSubsystem;
70 Вызывает check(RepresentationSubsystem)
73 Если (AActor* Actor = ActorInfo.GetMutable())
75   Вызывает checkf(ActorInfo.IsOwnedByMass(), TEXT("If we reach here, we expect the actor to be owned by mass, otherwise we should not be spawning a new one one top of this one."))
80   Вызывает ActorInfo.ResetAndUpdateHandleMap()
82   Если (!RepresentationSubsystem->ReleaseTemplateActor(MassActorSpawnRequest.MassAgent, Representation.HighResTemplateActorIndex, Actor, /*bImmediate*/ true))
84     Если (!RepresentationSubsystem->ReleaseTemplateActor(MassActorSpawnRequest.MassAgent, Representation.LowResTemplateActorIndex, Actor, /*bImmediate*/ true))
86       Вызывает checkf(false, TEXT("Expecting to be able to release spawned actor either the high res or low res one"))
```

<a id="sym-665103"></a>

## UMassRepresentationActorManagement::OnPostActorSpawn

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationActorManagement.cpp, строка 92 · function

```
EMassActorSpawnRequestAction UMassRepresentationActorManagement::OnPostActorSpawn(const FMassActorSpawnRequestHandle & SpawnRequestHandle,FConstStructView SpawnRequest,TSharedRef<FMassEntityManager> EntityManager) const
```

AST · строки 92–117

```
95 Объявляет — const FMassActorSpawnRequest& MassActorSpawnRequest = SpawnRequest.Get<const FMassActorSpawnRequest>();
97 Если (MassActorSpawnRequest.SpawnedActor)
100   Объявляет — FMassActorFragment& ActorInfo = EntityManager->GetFragmentDataChecked<FMassActorFragment>(MassActorSpawnRequest.MassAgent);
101   Если (ActorInfo.IsValid())
104     Вызывает checkf(ActorInfo.Get() == MassActorSpawnRequest.SpawnedActor, TEXT("Expecting the pointer to the spawned actor in the actor fragment"))
106   Иначе
108     Вызывает ActorInfo.SetAndUpdateHandleMap(MassActorSpawnRequest.MassAgent, MassActorSpawnRequest.SpawnedActor, true/*bIsOwnedByMass*/)
113   Возвращает EMassActorSpawnRequestAction::Keep
116 Возвращает EMassActorSpawnRequestAction::Remove
```

<a id="sym-665104"></a>

## UMassRepresentationActorManagement::ReleaseAnyActorOrCancelAnySpawning

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationActorManagement.cpp, строка 119 · function

```
void UMassRepresentationActorManagement::ReleaseAnyActorOrCancelAnySpawning(FMassEntityManager & EntityManager,const FMassEntityHandle MassAgent,const bool bImmediate)
```

AST · строки 119–127

```
121 Объявляет — FMassEntityView EntityView(EntityManager, MassAgent);
122 Объявляет — FMassActorFragment& ActorInfo = EntityView.GetFragmentData<FMassActorFragment>();
123 Объявляет — FMassRepresentationFragment& Representation = EntityView.GetFragmentData<FMassRepresentationFragment>();
124 Объявляет — UMassRepresentationSubsystem* RepresentationSubsystem = EntityView.GetSharedFragmentData<FMassRepresentationSubsystemSharedFragment>().RepresentationSubsystem;
125 Вызывает check(RepresentationSubsystem)
126 Вызывает ReleaseAnyActorOrCancelAnySpawning(*RepresentationSubsystem, MassAgent, ActorInfo, Representation, /*CachedActorSubsystem=*/nullptr, bImmediate)
```

<a id="sym-665105"></a>

## UMassRepresentationActorManagement::ReleaseAnyActorOrCancelAnySpawning

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationActorManagement.cpp, строка 129 · function

```
void UMassRepresentationActorManagement::ReleaseAnyActorOrCancelAnySpawning(UMassRepresentationSubsystem & RepresentationSubsystem,const FMassEntityHandle MassAgent,FMassActorFragment & ActorInfo,FMassRepresentationFragment & Representation,UMassActorSubsystem * CachedActorSubsystem,bool bImmediate)
```

AST · строки 129–152

```
134 Объявляет — AActor* Actor = ActorInfo.GetOwnedByMassMutable();
135 Если (Actor)
140   Вызывает ActorInfo.ResetAndUpdateHandleMap(CachedActorSubsystem)
143 Если (Representation.HighResTemplateActorIndex != INDEX_NONE)
145   Вызывает RepresentationSubsystem.ReleaseTemplateActorOrCancelSpawning(MassAgent, Representation.HighResTemplateActorIndex, Actor, Representation.ActorSpawnRequestHandle, bImmediate)
147 Если (Representation.LowResTemplateActorIndex != Representation.HighResTemplateActorIndex && Representation.LowResTemplateActorIndex != INDEX_NONE)
149   Вызывает RepresentationSubsystem.ReleaseTemplateActorOrCancelSpawning(MassAgent, Representation.LowResTemplateActorIndex, Actor, Representation.ActorSpawnRequestHandle, bImmediate)
151 Вызывает check(!Representation.ActorSpawnRequestHandle.IsValid())
```

<a id="sym-665106"></a>

## UMassConsumeInstancedSkinnedMeshAnimationProcessor::UMassConsumeInstancedSkinnedMeshAnimationProcessor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationAnimationProcessor.cpp, строка 17 · function

```
UMassConsumeInstancedSkinnedMeshAnimationProcessor::UMassConsumeInstancedSkinnedMeshAnimationProcessor()
```

AST · строки 17–25

```
18 Инициализирует — : EntityQuery(*this)
20 Записывает в ExecutionFlags значение (int32)(EProcessorExecutionFlags::Client | EProcessorExecutionFlags::Standalone)
22 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::Representation
23 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::VisualizationProcessing)
24 Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-665107"></a>

## UMassConsumeInstancedSkinnedMeshAnimationProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationAnimationProcessor.cpp, строка 27 · function

```
void UMassConsumeInstancedSkinnedMeshAnimationProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 27–35

```
29 Вызывает EntityQuery.AddRequirement<FMassRepresentationFragment>(EMassFragmentAccess::ReadOnly)
30 Вызывает EntityQuery.AddRequirement<FMassRepresentationAnimationFragment>(EMassFragmentAccess::ReadOnly)
31 Вызывает EntityQuery.AddRequirement<FMassRepresentationLODFragment>(EMassFragmentAccess::ReadOnly)
33 Вызывает EntityQuery.AddSharedRequirement<FMassRepresentationSubsystemSharedFragment>(EMassFragmentAccess::ReadWrite)
34 Вызывает EntityQuery.AddSubsystemRequirement<UMassRepresentationSubsystem>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-665108"></a>

## UMassConsumeInstancedSkinnedMeshAnimationProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationAnimationProcessor.cpp, строка 37 · function

```
void UMassConsumeInstancedSkinnedMeshAnimationProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 37–66

```
39 Вызывает EntityQuery.ForEachEntityChunk(Context, [](FMassExecutionContext& Context) { UMassRepresentationSubsystem* RepresentationSubsystem = Context.GetSharedFragment<FMassRepresentationSubsystemSharedFragment>().RepresentationSubsystem; check(RepresentationSubsystem); FMassInstancedSkinnedMeshInfoArrayView MeshInfos = RepresentationSubsystem->GetMutableInstancedSkinnedMeshInfos(); const TConstArrayView<FMassRepresentationFragment> RepresentationList = Context.GetFragmentView<FMassRepresentationFragment>(); const TConstArrayView<FMassRepresentationLODFragment> RepresentationLODList = Context.GetFragmentView<FMassRepresentationLODFragment>(); const TConstArrayView<FMassRepresentationAnimationFragment> AnimationList = Context.GetFragmentView<FMassRepresentationAnimationFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FMassRepresentationLODFragment& RepresentationLOD = RepresentationLODList[EntityIt]; const FMassRepresentationAnimationFragment& Animation = AnimationList[EntityIt]; const FMassRepresentationFragment& Representation = RepresentationList[EntityIt]; if (Representation.CurrentRepresentation == EMassRepresentationType::SkinnedMeshInstance) { const int32 MeshInfoIndex = Representation.SkinnedMeshDescHandle.ToIndex(); if (ensureMsgf(MeshInfos.IsValidIndex(MeshInfoIndex), TEXT("Invalid handle index %u for MeshInfos View"), MeshInfoIndex)) { UpdateMeshAnimation(Context.GetEntity(EntityIt), MeshInfos[MeshInfoIndex], Animation.AnimData, RepresentationLOD.LODSignificance, Representation.PrevLODSignificance); } } } })
```

<a id="sym-665109"></a>

## UMassConsumeInstancedSkinnedMeshAnimationProcessor::Execute::__anon8a5482d40102

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationAnimationProcessor.cpp, строка 40 · function

```
UMassConsumeInstancedSkinnedMeshAnimationProcessor::Execute::__anon8a5482d40102(FMassExecutionContext& Context)
```

Лямбда AST · строки 40–65

```
39 Захват лямбды — []
41 Объявляет — UMassRepresentationSubsystem* RepresentationSubsystem = Context.GetSharedFragment<FMassRepresentationSubsystemSharedFragment>().RepresentationSubsystem;
42 Вызывает check(RepresentationSubsystem)
44 Объявляет — FMassInstancedSkinnedMeshInfoArrayView MeshInfos = RepresentationSubsystem->GetMutableInstancedSkinnedMeshInfos();
46 Объявляет — const TConstArrayView<FMassRepresentationFragment> RepresentationList = Context.GetFragmentView<FMassRepresentationFragment>();
47 Объявляет — const TConstArrayView<FMassRepresentationLODFragment> RepresentationLODList = Context.GetFragmentView<FMassRepresentationLODFragment>();
48 Объявляет — const TConstArrayView<FMassRepresentationAnimationFragment> AnimationList = Context.GetFragmentView<FMassRepresentationAnimationFragment>();
50 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
52   Объявляет — const FMassRepresentationLODFragment& RepresentationLOD = RepresentationLODList[EntityIt];
53   Объявляет — const FMassRepresentationAnimationFragment& Animation = AnimationList[EntityIt];
54   Объявляет — const FMassRepresentationFragment& Representation = RepresentationList[EntityIt];
56   Если (Representation.CurrentRepresentation == EMassRepresentationType::SkinnedMeshInstance)
58     Объявляет — const int32 MeshInfoIndex = Representation.SkinnedMeshDescHandle.ToIndex();
59     Если (ensureMsgf(MeshInfos.IsValidIndex(MeshInfoIndex), TEXT("Invalid handle index %u for MeshInfos View"), MeshInfoIndex))
61       Вызывает UpdateMeshAnimation(Context.GetEntity(EntityIt), MeshInfos[MeshInfoIndex], Animation.AnimData, RepresentationLOD.LODSignificance, Representation.PrevLODSignificance)
```

<a id="sym-665110"></a>

## UMassConsumeInstancedSkinnedMeshAnimationProcessor::UpdateMeshAnimation

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationAnimationProcessor.cpp, строка 68 · function

```
void UMassConsumeInstancedSkinnedMeshAnimationProcessor::UpdateMeshAnimation(FMassEntityHandle EntityHandle,FMassInstancedSkinnedMeshInfo & MeshInfo,FAnimSequenceTrackAutoPlayData AnimationData,const float LODSignificance,const float PrevLODSignificance)
```

Передаёт управление MeshInfo.AddBatchedAnimationData с аргументами EntityHandle, AnimationData, LODSignificance, PrevLODSignificance. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает MeshInfo.AddBatchedAnimationData(EntityHandle, AnimationData, LODSignificance, PrevLODSignificance)
```

<a id="sym-665111"></a>

## UE::Mass::Representation::Debug::DebugDisplayRepresentation

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationDebug.cpp, строка 36 · function

```
void UE::Mass::Representation::Debug::DebugDisplayRepresentation(FMassExecutionContext & Context,TConstArrayView<FMassRepresentationLODFragment> RepresentationLODList,TConstArrayView<FMassRepresentationFragment> RepresentationList,TConstArrayView<FTransformFragment> LocationList,UWorld * World)
```

AST · строки 36–51

```
38 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
39   Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
41     Объявляет — const FMassRepresentationLODFragment& RepresentationLOD = RepresentationLODList[EntityIt];
42     Если (RepresentationLOD.LODSignificance <= UE::Mass::Representation::Debug::DebugRepresentationMaxSignificance)
44       Объявляет — const FMassRepresentationFragment& Representation = RepresentationList[EntityIt];
45       Объявляет — const FTransformFragment& EntityLocation = LocationList[EntityIt];
46       Объявляет — int32 CurrentRepresentationIdx = (int32)Representation.CurrentRepresentation;
47       Вызывает DrawDebugSolidBox(World, EntityLocation.GetTransform().GetLocation() + FVector(0.0f, 0.0f, 150.0f), FVector(25.0f), UE::Mass::Representation::Debug::RepresentationColors[CurrentRepresentationIdx])
```

<a id="sym-665112"></a>

## UE::Mass::Representation::Debug::VisLogRepresentation

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationDebug.cpp, строка 53 · function

```
void UE::Mass::Representation::Debug::VisLogRepresentation(FMassExecutionContext & Context,TConstArrayView<FMassRepresentationLODFragment> RepresentationLODList,TConstArrayView<FMassRepresentationFragment> RepresentationList,TConstArrayView<FTransformFragment> LocationList,UObject * LogOwner)
```

AST · строки 53–71

```
55 Ветка препроцессора — #if ENABLE_VISUAL_LOG
56   Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
58     Объявляет — const FMassRepresentationLODFragment& RepresentationLOD = RepresentationLODList[EntityIt];
59     Если (RepresentationLOD.LODSignificance <= UE::Mass::Representation::Debug::DebugRepresentationMaxSignificance)
61       Объявляет — const FTransformFragment& EntityLocation = LocationList[EntityIt];
62       Объявляет — const FMassRepresentationFragment& Representation = RepresentationList[EntityIt];
63       Объявляет — int32 CurrentRepresentationIdx = (int32)Representation.CurrentRepresentation;
64       Объявляет — int32 PrevRepresentationIdx = (int32)Representation.PrevRepresentation;
66       Вызывает UE_CVLOG_LOCATION(Representation.CurrentRepresentation == Representation.PrevRepresentation, LogOwner, LogMassRepresentation, Verbose, EntityLocation.GetTransform().GetLocation() + FVector(0.0f, 0.0f, 20.0f), 20, UE::Mass::Representation::Debug::RepresentationColors[CurrentRepresentationIdx], TEXT("%s %d"), *Context.GetEntity(EntityIt).DebugGetDescription(), CurrentRepresentationIdx)
67       Вызывает UE_CVLOG_LOCATION(Representation.CurrentRepresentation != Representation.PrevRepresentation, LogOwner, LogMassRepresentation, Verbose, EntityLocation.GetTransform().GetLocation() + FVector(0.0f, 0.0f, 20.0f), 20, UE::Mass::Representation::Debug::RepresentationColors[CurrentRepresentationIdx], TEXT("%s %d -> %d"), *Context.GetEntity(EntityIt).DebugGetDescription(), PrevRepresentationIdx, CurrentRepresentationIdx)
```

<a id="sym-665113"></a>

## FMassVisualizationLODSharedFragment::FMassVisualizationLODSharedFragment

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationFragments.cpp, строка 7 · function

```
FMassVisualizationLODSharedFragment::FMassVisualizationLODSharedFragment(const FMassVisualizationLODParameters & LODParams)
```

AST · строки 7–12

```
9 Вызывает LODCalculator.Initialize(LODParams.BaseLODDistance, LODParams.BufferHysteresisOnDistancePercentage / 100.f, LODParams.LODMaxCount , /*InLODMaxCountPerViewer=*/nullptr, LODParams.DistanceToFrustum, LODParams.DistanceToFrustumHysteresis, LODParams.VisibleLODDistance)
11 Записывает в FilterTag значение LODParams.FilterTag
```

<a id="sym-665114"></a>

## FMassDistanceLODSharedFragment::FMassDistanceLODSharedFragment

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationFragments.cpp, строка 14 · function

```
FMassDistanceLODSharedFragment::FMassDistanceLODSharedFragment(const FMassDistanceLODParameters & LODParams)
```

AST · строки 14–18

```
16 Вызывает LODCalculator.Initialize(LODParams.LODDistance, LODParams.BufferHysteresisOnDistancePercentage / 100.f, /*InLODMaxCount=*/nullptr)
17 Записывает в FilterTag значение LODParams.FilterTag
```

<a id="sym-665115"></a>

## FMassRepresentationModule::StartupModule

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationModule.cpp, строка 10 · prototype

```
void FMassRepresentationModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-665116"></a>

## FMassRepresentationModule::ShutdownModule

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationModule.cpp, строка 11 · prototype

```
void FMassRepresentationModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0666.md#sym-665118)

<a id="sym-665117"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationModule.cpp, строка 14 · function

```
IMPLEMENT_MODULE(FMassRepresentationModule,MassRepresentation)
```

Границы Ctags · строки 14–20

```
19 Пустое тело функции.
```

<a id="sym-665118"></a>

## FMassRepresentationModule::ShutdownModule

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationModule.cpp, строка 23 · function

```
void FMassRepresentationModule::ShutdownModule()
```

AST · строки 23–27

```
24 Пустое тело функции.
```

<a id="sym-665119"></a>

## UMassRepresentationProcessor::UMassRepresentationProcessor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationProcessor.cpp, строка 51 · function

```
UMassRepresentationProcessor::UMassRepresentationProcessor()
```

AST · строки 51–58

```
52 Инициализирует — : EntityQuery(*this)
54 Записывает в bAutoRegisterWithProcessingPhases значение false
56 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::Representation
57 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::LOD)
```

<a id="sym-665120"></a>

## UMassRepresentationProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationProcessor.cpp, строка 60 · function

```
void UMassRepresentationProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 60–70

```
62 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
63 Вызывает EntityQuery.AddRequirement<FMassRepresentationFragment>(EMassFragmentAccess::ReadWrite)
64 Вызывает EntityQuery.AddRequirement<FMassRepresentationLODFragment>(EMassFragmentAccess::ReadOnly)
65 Вызывает EntityQuery.AddRequirement<FMassActorFragment>(EMassFragmentAccess::ReadWrite)
66 Вызывает EntityQuery.AddConstSharedRequirement<FMassRepresentationParameters>()
67 Вызывает EntityQuery.AddSharedRequirement<FMassRepresentationSubsystemSharedFragment>(EMassFragmentAccess::ReadWrite)
68 Вызывает EntityQuery.AddSubsystemRequirement<UMassActorSubsystem>(EMassFragmentAccess::ReadWrite)
69 Вызывает EntityQuery.AddSubsystemRequirement<UMassRepresentationSubsystem>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-665121"></a>

## UMassRepresentationProcessor::UpdateRepresentation

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationProcessor.cpp, строка 72 · function

```
void UMassRepresentationProcessor::UpdateRepresentation(FMassExecutionContext & Context,const FMassRepresentationUpdateParams & Params)
```

AST с фрагментами · строки 72–470

```
74 Объявляет — UMassRepresentationSubsystem* RepresentationSubsystem = Context.GetMutableSharedFragment<FMassRepresentationSubsystemSharedFragment>().RepresentationSubsystem;
75 Вызывает check(RepresentationSubsystem)
77 Объявляет — const FMassRepresentationParameters& RepresentationParams = Context.GetConstSharedFragment<FMassRepresentationParameters>();
78 Объявляет — UMassRepresentationActorManagement* RepresentationActorManagement = RepresentationParams.CachedRepresentationActorManagement;
79 Вызывает check(RepresentationActorManagement)
81 Объявляет — UMassActorSubsystem* MassActorSubsystem = Context.GetMutableSubsystem<UMassActorSubsystem>();
83 Объявляет — FMassEntityManager& CachedEntityManager = Context.GetEntityManagerChecked();
86 Объявляет — const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>();
87 Объявляет — const TArrayView<FMassRepresentationFragment> RepresentationList = Context.GetMutableFragmentView<FMassRepresentationFragment>();
88 Объявляет — const TConstArrayView<FMassRepresentationLODFragment> RepresentationLODList = Context.GetFragmentView<FMassRepresentationLODFragment>();
89 Объявляет — const TArrayView<FMassActorFragment> ActorList = Context.GetMutableFragmentView<FMassActorFragment>();
91 Объявляет — const bool bDoKeepActorExtraFrame = UE::Mass::Representation::ShouldKeepActorExtraFrame(RepresentationParams);
92 Объявляет — const bool bDoWaitForActorVisualReadiness = UE::Mass::Representation::bAllowWaitForActorVisualReadiness ? RepresentationParams.bWaitForActorVisualReadiness : false;
103 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
105   Объявляет — const FMassEntityHandle MassAgentEntityHandle = Context.GetEntity(EntityIt);
106   Объявляет — const FTransformFragment& TransformFragment = TransformList[EntityIt];
107   Объявляет — const FMassRepresentationLODFragment& RepresentationLOD = RepresentationLODList[EntityIt];
108   Объявляет — FMassRepresentationFragment& Representation = RepresentationList[EntityIt];
109   Объявляет — FMassActorFragment& ActorInfo = ActorList[EntityIt];
110   Объявляет — AActor* Actor = ActorInfo.GetMutable();
112   Если (Representation.bIsPendingDestruction)
114     Переходит к следующей итерации — continue;
118   Объявляет — const EMassRepresentationType PrevRepresentationCopy = Representation.PrevRepresentation;
119   Если (!Representation.IsWaitingForActorVisualReadiness())
121     Записывает в Representation.PrevRepresentation значение Representation.CurrentRepresentation
125   Объявляет — EMassRepresentationType WantedRepresentationType = RepresentationParams.LODRepresentation[FMath::Min((int32)RepresentationLOD.LOD, (int32)EMassLOD::Off)];
130   Если (Params.bTestCollisionAvailibilityForActorVisualization && (WantedRepresentationType == EMassRepresentationType::HighResSpawnedActor || WantedRepresentationType == EMassRepresentationType::LowResSpawnedActor) && !RepresentationSubsystem->IsCollisionLoaded(RepresentationParams.WorldPartitionGridNameContainingCollision, TransformFragment.GetTransform()))
134     Записывает в WantedRepresentationType значение RepresentationParams.CachedDefaultRepresentationType
148   Если (IsValid(Actor))
150     Если (RepresentationParams.bForceActorRepresentationForExternalActors && !ActorInfo.IsOwnedByMass())
152       Записывает в WantedRepresentationType значение (Representation.CurrentRepresentation == EMassRepresentationType::LowResSpawnedActor) ? EMassRepresentationType::LowResSpawnedActor : EMassRepresentationType::HighResSpawnedActor
158   Иначе
158     Если (Representation.CurrentRepresentation == EMassRepresentationType::LowResSpawnedActor || Representation.CurrentRepresentation == EMassRepresentationType::HighResSpawnedActor)
163       Записывает в Representation.CurrentRepresentation значение EMassRepresentationType::None
164       Вызывает Representation.SetIsWaitingForActorVisualReadiness(false)
168   Объявляет — auto DisableActorForISM = [&](AActor*& Actor) { if (Actor != nullptr) { RepresentationActorManagement->SetActorEnabled(EMassActorEnabledType::Disabled, *Actor, EntityIt, Context.Defer()); } if (!Actor || ActorInfo.IsOwnedByMass()) { // Execute only if the high res is different than the low res Actor // Or if we do not wish to keep the low res actor while in TransformList if (Representation.HighResTemplateActorIndex != Representation.LowResTemplateActorIndex || !RepresentationParams.bKeepLowResActors) { // Try releasing the high actor or any high res spawning request ReleaseActorOrCancelSpawning(*RepresentationSubsystem, MassActorSubsystem, MassAgentEntityHandle, ActorInfo, Representation.HighResTemplateActorIndex, Representation.ActorSpawnRequestHandle, Context.Defer()); // Do not do the same with low res if indicated so if (!RepresentationParams.bKeepLowResActors) { ReleaseActorOrCancelSpawning(*RepresentationSubsystem, MassActorSubsystem, MassAgentEntityHandle, ActorInfo, Representation.LowResTemplateActorIndex, Representation.ActorSpawnRequestHandle, Context.Defer()); } } // If we already queued spawn request but have changed our mind, continue with it but once we get the actor back, disable it immediately if (Representation.ActorSpawnRequestHandle.IsValid()) { Actor = RepresentationActorManagement->GetOrSpawnActor(*RepresentationSubsystem, CachedEntityManager, MassAgentEntityHandle, TransformFragment.GetTransform(), Representation.LowResTemplateActorIndex, Representation.ActorSpawnRequestHandle, RepresentationActorManagement->GetSpawnPriority(RepresentationLOD)); if (Actor != nullptr) { RepresentationActorManagement->SetActorEnabled(EMassActorEnabledType::Disabled, *Actor, EntityIt, Context.Defer()); } } } };
202   Если (WantedRepresentationType != Representation.CurrentRepresentation || Representation.ActorSpawnRequestHandle.IsValid())
204     Если (Representation.CurrentRepresentation == EMassRepresentationType::None)
206       Записывает в Representation.PrevTransform значение TransformFragment.GetTransform()
207       Записывает в Representation.PrevLODSignificance значение RepresentationLOD.LODSignificance
210     Выбор ветви — switch (WantedRepresentationType)
212       Ветка EMassRepresentationType::HighResSpawnedActor
213       Ветка EMassRepresentationType::LowResSpawnedActor
215         Объявляет — const bool bHighResActor = WantedRepresentationType == EMassRepresentationType::HighResSpawnedActor;
217         Если (Representation.IsWaitingForActorVisualReadiness() && Representation.LowResTemplateActorIndex == Representation.HighResTemplateActorIndex)
229           Записывает в Representation.CurrentRepresentation значение WantedRepresentationType
230           Выходит из ближайшего цикла или switch — break;
234         Объявляет — AActor* NewActor = nullptr;
235         Если (!Actor || ActorInfo.IsOwnedByMass())
237           Объявляет — const int16 WantedTemplateActorIndex = bHighResActor ? Representation.HighResTemplateActorIndex : Representation.LowResTemplateActorIndex;
240           Если (Representation.LowResTemplateActorIndex != Representation.HighResTemplateActorIndex)
242             Вызывает ReleaseActorOrCancelSpawning(*RepresentationSubsystem, MassActorSubsystem, MassAgentEntityHandle, ActorInfo, bHighResActor ? Representation.LowResTemplateActorIndex : Representation.HighResTemplateActorIndex, Representation.ActorSpawnRequestHandle, Context.Defer(), /*bCancelSpawningOnly*/true)
243             Записывает в Actor значение ActorInfo.GetOwnedByMassMutable()
250           Если (!Actor || !RepresentationSubsystem->DoesActorMatchTemplate(*Actor, WantedTemplateActorIndex) || Representation.ActorSpawnRequestHandle.IsValid())
254             Записывает в NewActor значение RepresentationActorManagement->GetOrSpawnActor(*RepresentationSubsystem, CachedEntityManager, MassAgentEntityHandle, TransformFragment.GetTransform(), WantedTemplateActorIndex, Representation.ActorSpawnRequestHandle, RepresentationActorManagement->GetSpawnPriority(RepresentationLOD))
256           Иначе
258             Записывает в NewActor значение Actor
261         Иначе
263           Записывает в NewActor значение Actor
266         Если (NewActor)
270           Если (UE::Mass::Representation::IsValidMeshRepresentation(Representation.CurrentRepresentation))
272             Вызывает RepresentationActorManagement->TeleportActor(TransformFragment.GetTransform(), *NewActor, Context.Defer())
275           Объявляет — const bool bActorReady = RepresentationActorManagement->IsActorReadyForRepresentation(*NewActor);
276           Объявляет — const bool bHasMeshFallback = UE::Mass::Representation::IsValidMeshRepresentation(Representation.CurrentRepresentation);
284           Объявляет — const bool bShouldDefer = (bDoWaitForActorVisualReadiness && bHasMeshFallback) || !bActorReady;
286           Если (bShouldDefer)
291             Вызывает Representation.SetIsWaitingForActorVisualReadiness(true)
292             Записывает в Representation.CurrentRepresentation значение WantedRepresentationType
294           Иначе
296             Объявляет — const EMassActorEnabledType EnabledType = bHighResActor ? EMassActorEnabledType::HighRes : EMassActorEnabledType::LowRes;
298             Вызывает RepresentationActorManagement->SetActorEnabled(EnabledType, *NewActor, EntityIt, Context.Defer())
299             Записывает в Representation.CurrentRepresentation значение WantedRepresentationType
303             Вызывает Representation.SetIsWaitingForActorVisualReadiness(false)
306         Иначе
306           Если (!Actor)
308             Записывает в Representation.CurrentRepresentation значение RepresentationParams.CachedDefaultRepresentationType
314             Вызывает Representation.SetIsWaitingForActorVisualReadiness(false)
316           Иначе
316             Если (Representation.IsWaitingForActorVisualReadiness())
326               Записывает в Representation.CurrentRepresentation значение Representation.PrevRepresentation
327               Вызывает Representation.SetIsWaitingForActorVisualReadiness(false)
329         Выходит из ближайшего цикла или switch — break;
331       Ветка EMassRepresentationType::StaticMeshInstance
332         Если (Representation.IsWaitingForActorVisualReadiness())
336           Вызывает DisableActorForISM(Actor)
337           Вызывает Representation.SetIsWaitingForActorVisualReadiness(false)
338           Записывает в Representation.CurrentRepresentation значение EMassRepresentationType::StaticMeshInstance
339           Выходит из ближайшего цикла или switch — break;
341         Если (!bDoKeepActorExtraFrame || !UE::Mass::Representation::IsValidActorRepresentation(Representation.PrevRepresentation))
343           Вызывает DisableActorForISM(Actor)
346         Записывает в Representation.CurrentRepresentation значение EMassRepresentationType::StaticMeshInstance
349         Записывает в Representation.PrevTransform значение TransformFragment.GetTransform()
350         Выходит из ближайшего цикла или switch — break;
351       Ветка EMassRepresentationType::SkinnedMeshInstance
352         Если (Representation.IsWaitingForActorVisualReadiness())
354           Вызывает DisableActorForISM(Actor)
355           Вызывает Representation.SetIsWaitingForActorVisualReadiness(false)
356           Записывает в Representation.CurrentRepresentation значение EMassRepresentationType::SkinnedMeshInstance
357           Выходит из ближайшего цикла или switch — break;
359         Если (!bDoKeepActorExtraFrame || !UE::Mass::Representation::IsValidActorRepresentation(Representation.PrevRepresentation))
361           Вызывает DisableActorForISM(Actor)
364         Записывает в Representation.CurrentRepresentation значение EMassRepresentationType::SkinnedMeshInstance
365         Записывает в Representation.PrevTransform значение TransformFragment.GetTransform()
366         Выходит из ближайшего цикла или switch — break;
367       Ветка EMassRepresentationType::None
368         Если (!Actor || ActorInfo.IsOwnedByMass())
371           Вызывает ReleaseActorOrCancelSpawning(*RepresentationSubsystem, MassActorSubsystem, MassAgentEntityHandle, ActorInfo, Representation.LowResTemplateActorIndex, Representation.ActorSpawnRequestHandle, Context.Defer())
372           Вызывает ReleaseActorOrCancelSpawning(*RepresentationSubsystem, MassActorSubsystem, MassAgentEntityHandle, ActorInfo, Representation.HighResTemplateActorIndex, Representation.ActorSpawnRequestHandle, Context.Defer())
374         Иначе
376           Вызывает RepresentationActorManagement->SetActorEnabled(EMassActorEnabledType::Disabled, *Actor, EntityIt, Context.Defer())
378         Записывает в Representation.CurrentRepresentation значение EMassRepresentationType::None
379         Вызывает Representation.SetIsWaitingForActorVisualReadiness(false)
380         Выходит из ближайшего цикла или switch — break;
381       Ветка default
382         Вызывает checkf(false, TEXT("Unsupported LOD type"))
383         Выходит из ближайшего цикла или switch — break;
386   Иначе
386     Если (Representation.IsWaitingForActorVisualReadiness())
395       Объявляет — const bool bActorReady = !Actor || RepresentationActorManagement->IsActorReadyForRepresentation(*Actor);
401       Объявляет — const int32 EffectiveMaxFrames = FMath::Min(UE::Mass::Representation::MaxActorVisualReadinessWaitFrames, FMassRepresentationFragment::MaxActorVisualReadinessWaitFrames);
402       Объявляет — const bool bHitTimeout = !bActorReady && EffectiveMaxFrames > 0 && Representation.IsActorVisualRedinessTimedOut(EffectiveMaxFrames);
405       Если (bHitTimeout)
407         Вызывает UE_LOGF(LogMassRepresentation, Warning, "%s: IsActorReadyForRepresentation never returned true within %d frames for entity %ls, " "force-enabling actor %ls. The actor will likely render with missing/blank mesh until streaming " "completes. Verify your override's logic.", __FUNCTION__, EffectiveMaxFrames, *MassAgentEntityHandle.DebugGetDescription(), Actor ? *Actor->GetName() : TEXT("<null>"))
416       Если (bActorReady || bHitTimeout)
418         Если (Actor)
428           Вызывает RepresentationActorManagement->TeleportActor(TransformFragment.GetTransform(), *Actor, Context.Defer())
430           Объявляет — const bool bHighResActor = Representation.CurrentRepresentation == EMassRepresentationType::HighResSpawnedActor;
431           Вызывает RepresentationActorManagement->SetActorEnabled( bHighResActor ? EMassActorEnabledType::HighRes : EMassActorEnabledType::LowRes, *Actor, EntityIt, Context.Defer())
435         Вызывает Representation.SetIsWaitingForActorVisualReadiness(false)
437       Иначе
440         Вызывает Representation.IncreaseActorVisualReadinessWaitFrames()
443     Иначе
443       Если (bDoKeepActorExtraFrame && UE::Mass::Representation::IsValidMeshRepresentation(Representation.PrevRepresentation) && (PrevRepresentationCopy == EMassRepresentationType::HighResSpawnedActor || PrevRepresentationCopy == EMassRepresentationType::LowResSpawnedActor))
448         Вызывает DisableActorForISM(Actor)
453 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
455   Если (UE::Mass::Representation::Debug::DebugRepresentation == 1 || UE::Mass::Representation::Debug::DebugRepresentation >= 3)
457     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DebugDisplayRepresentation)
458     Если (UWorld* DebugDrawingWorld = UE::Mass::Debug::GetDebugDrawWorld(Context))
460       Вызывает UE::Mass::Representation::Debug::DebugDisplayRepresentation(Context, RepresentationLODList, RepresentationList, TransformList, DebugDrawingWorld)
464   Если (UE::Mass::Representation::Debug::DebugRepresentation >= 2)
466     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VisLogRepresentation)
467     Вызывает UE::Mass::Representation::Debug::VisLogRepresentation(Context, RepresentationLODList, RepresentationList, TransformList, RepresentationSubsystem)
```

<a id="sym-665122"></a>

## UMassRepresentationProcessor::UpdateRepresentation::__anon904c87940102

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationProcessor.cpp, строка 169 · function

```
UMassRepresentationProcessor::UpdateRepresentation::__anon904c87940102(AActor*& Actor)
```

Лямбда AST · строки 169–198

```
168 Захват лямбды — [&]
170 Если (Actor != nullptr)
172   Вызывает RepresentationActorManagement->SetActorEnabled(EMassActorEnabledType::Disabled, *Actor, EntityIt, Context.Defer())
174 Если (!Actor || ActorInfo.IsOwnedByMass())
178   Если (Representation.HighResTemplateActorIndex != Representation.LowResTemplateActorIndex || !RepresentationParams.bKeepLowResActors)
181     Вызывает ReleaseActorOrCancelSpawning(*RepresentationSubsystem, MassActorSubsystem, MassAgentEntityHandle, ActorInfo, Representation.HighResTemplateActorIndex, Representation.ActorSpawnRequestHandle, Context.Defer())
183     Если (!RepresentationParams.bKeepLowResActors)
185       Вызывает ReleaseActorOrCancelSpawning(*RepresentationSubsystem, MassActorSubsystem, MassAgentEntityHandle, ActorInfo, Representation.LowResTemplateActorIndex, Representation.ActorSpawnRequestHandle, Context.Defer())
189   Если (Representation.ActorSpawnRequestHandle.IsValid())
191     Записывает в Actor значение RepresentationActorManagement->GetOrSpawnActor(*RepresentationSubsystem, CachedEntityManager, MassAgentEntityHandle, TransformFragment.GetTransform(), Representation.LowResTemplateActorIndex, Representation.ActorSpawnRequestHandle, RepresentationActorManagement->GetSpawnPriority(RepresentationLOD))
192     Если (Actor != nullptr)
194       Вызывает RepresentationActorManagement->SetActorEnabled(EMassActorEnabledType::Disabled, *Actor, EntityIt, Context.Defer())
```

<a id="sym-665123"></a>

## UMassRepresentationProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationProcessor.cpp, строка 472 · function

```
void UMassRepresentationProcessor::Execute(FMassEntityManager & InEntityManager,FMassExecutionContext & Context)
```

AST · строки 472–479

```
475 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { UpdateRepresentation(Context, UpdateParams); })
```

<a id="sym-665124"></a>

## UMassRepresentationProcessor::Execute::__anon904c87940202

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationProcessor.cpp, строка 476 · function

```
UMassRepresentationProcessor::Execute::__anon904c87940202(FMassExecutionContext& Context)
```

Лямбда AST · строки 476–478

```
475 Захват лямбды — [this]
477 Вызывает UpdateRepresentation(Context, UpdateParams)
```

<a id="sym-665125"></a>

## UMassRepresentationProcessor::ReleaseActorOrCancelSpawning

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationProcessor.cpp, строка 481 · function

```
bool UMassRepresentationProcessor::ReleaseActorOrCancelSpawning(UMassRepresentationSubsystem & RepresentationSubsystem,UMassActorSubsystem * MassActorSubsystem,const FMassEntityHandle MassAgent,FMassActorFragment & ActorInfo,const int16 TemplateActorIndex,FMassActorSpawnRequestHandle & SpawnRequestHandle,FMassCommandBuffer & CommandBuffer,bool bCancelSpawningOnly)
```

AST · строки 481–516

```
485 Если (TemplateActorIndex == INDEX_NONE)
488   Возвращает false
490 Вызывает check(!ActorInfo.IsValid() || ActorInfo.IsOwnedByMass())
492 Объявляет — AActor* Actor = ActorInfo.GetOwnedByMassMutable();
495 Объявляет — const bool bSuccess = bCancelSpawningOnly ? RepresentationSubsystem.CancelSpawning(MassAgent, TemplateActorIndex, SpawnRequestHandle) : RepresentationSubsystem.ReleaseTemplateActorOrCancelSpawning(MassAgent, TemplateActorIndex, Actor, SpawnRequestHandle);
497 Если (bSuccess)
499   Записывает в Actor значение ActorInfo.GetOwnedByMassMutable()
500   Если (Actor && RepresentationSubsystem.DoesActorMatchTemplate(*Actor, TemplateActorIndex))
502     Вызывает ActorInfo.ResetNoHandleMapUpdate()
504     Объявляет — TObjectKey<const AActor> ActorKey(Actor);
505     Если (MassActorSubsystem)
507       Вызывает CommandBuffer.PushCommand<FMassDeferredSetCommand>([MassActorSubsystem, ActorKey](FMassEntityManager&) { MassActorSubsystem->RemoveHandleForActor(ActorKey); })
513   Возвращает true
515 Возвращает false
```

<a id="sym-665126"></a>

## UMassRepresentationProcessor::ReleaseActorOrCancelSpawning::__anon904c87940302

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationProcessor.cpp, строка 508 · function

```
UMassRepresentationProcessor::ReleaseActorOrCancelSpawning::__anon904c87940302(FMassEntityManager&)
```

Лямбда AST · строки 508–510

```
507 Захват лямбды — [MassActorSubsystem, ActorKey]
509 Вызывает MassActorSubsystem->RemoveHandleForActor(ActorKey)
```

<a id="sym-665127"></a>

## UMassVisualizationProcessor::UMassVisualizationProcessor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationProcessor.cpp, строка 521 · function

```
UMassVisualizationProcessor::UMassVisualizationProcessor()
```

Выполняет присваивание ExecutionOrder.ExecuteInGroup из UE::Mass::ProcessorGroupNames::VisualizationProcessing. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 521–524

```
523 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::VisualizationProcessing
```

<a id="sym-665128"></a>

## UMassVisualizationProcessor::UpdateVisualization

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationProcessor.cpp, строка 526 · function

```
void UMassVisualizationProcessor::UpdateVisualization(FMassExecutionContext & Context)
```

AST · строки 526–547

```
528 Объявляет — FMassVisualizationChunkFragment& ChunkData = UpdateChunkVisibility(Context);
529 Если (!ChunkData.ShouldUpdateVisualization())
531   Завершает вызов без значения
534 Вызывает UpdateRepresentation(Context, UpdateParams)
537 Объявляет — const TArrayView<FMassRepresentationFragment> RepresentationList = Context.GetMutableFragmentView<FMassRepresentationFragment>();
538 Объявляет — const TConstArrayView<FMassRepresentationLODFragment> RepresentationLODList = Context.GetFragmentView<FMassRepresentationLODFragment>();
540 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
542   Объявляет — const FMassEntityHandle Entity = Context.GetEntity(EntityIt);
543   Объявляет — FMassRepresentationFragment& Representation = RepresentationList[EntityIt];
544   Объявляет — const FMassRepresentationLODFragment& RepresentationLOD = RepresentationLODList[EntityIt];
545   Вызывает UpdateEntityVisibility(Entity, Representation, RepresentationLOD, ChunkData, Context.Defer())
```

<a id="sym-665129"></a>

## UMassVisualizationProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationProcessor.cpp, строка 549 · function

```
void UMassVisualizationProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 549–554

```
551 Вызывает Super::ConfigureQueries(EntityManager)
552 Вызывает EntityQuery.AddChunkRequirement<FMassVisualizationChunkFragment>(EMassFragmentAccess::ReadWrite)
553 Вызывает EntityQuery.AddTagRequirement<FMassVisualizationProcessorTag>(EMassFragmentPresence::All)
```

<a id="sym-665130"></a>

## UMassVisualizationProcessor::UpdateChunkVisibility

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationProcessor.cpp, строка 556 · function

```
FMassVisualizationChunkFragment & UMassVisualizationProcessor::UpdateChunkVisibility(FMassExecutionContext & Context) const
```

Границы Ctags с фрагментами · строки 556–599

```
558 Объявляет — const FMassRepresentationParameters& RepresentationParams = Context.GetConstSharedFragment<FMassRepresentationParameters>();
559 Объявляет — bool bFirstUpdate = false;
562 Объявляет — FMassVisualizationChunkFragment& ChunkData = Context.GetMutableChunkFragment<FMassVisualizationChunkFragment>();
563 Объявляет — EMassVisibility ChunkVisibility = ChunkData.GetVisibility();
564 Если (ChunkVisibility == EMassVisibility::Max)
567   Записывает в ChunkVisibility значение UE::Mass::Representation::GetVisibilityFromArchetype(Context)
568   Вызывает ChunkData.SetVisibility(ChunkVisibility)
569   Записывает в bFirstUpdate значение RepresentationParams.bSpreadFirstVisualizationUpdate
571 Иначе
573   Вызывает checkfSlow(UE::Mass::Representation::IsVisibilityTagSet(Context, ChunkVisibility), TEXT("Expecting the same Visibility as what we saved in the chunk data, maybe external code is modifying the tags"))
576 Если (ChunkVisibility == EMassVisibility::CulledByDistance)
578   Объявляет — float DeltaTime = ChunkData.GetDeltaTime();
579   Если (bFirstUpdate)
583     Записывает в DeltaTime значение UE::Mass::Utils::IsDeterministic() ? RepresentationParams.NotVisibleUpdateRate * 0.5f : FMath::RandRange(0.0f, RepresentationParams.NotVisibleUpdateRate)
585   Иначе
587     Если (DeltaTime < 0.0f)
590       Обновляет DeltaTime операцией += с UE::Mass::Utils::IsDeterministic() ? RepresentationParams.NotVisibleUpdateRate : (RepresentationParams.NotVisibleUpdateRate * (1.0f + FMath::RandRange(-0.1f, 0.1f)))
592     Обновляет DeltaTime операцией -= с Context.GetDeltaTimeSeconds()
595   Вызывает ChunkData.Update(DeltaTime)
598 Возвращает ChunkData
```

<a id="sym-665131"></a>

## UMassVisualizationProcessor::UpdateEntityVisibility

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationProcessor.cpp, строка 601 · function

```
void UMassVisualizationProcessor::UpdateEntityVisibility(const FMassEntityHandle Entity,const FMassRepresentationFragment & Representation,const FMassRepresentationLODFragment & RepresentationLOD,FMassVisualizationChunkFragment & ChunkData,FMassCommandBuffer & CommandBuffer)
```

AST · строки 601–612

```
604 Объявляет — const EMassVisibility Visibility = Representation.CurrentRepresentation != EMassRepresentationType::None ? EMassVisibility::CanBeSeen : RepresentationLOD.Visibility;
606 Объявляет — const EMassVisibility ChunkVisibility = ChunkData.GetVisibility();
607 Если (ChunkVisibility != Visibility)
609   Вызывает UE::Mass::Representation::PushSwapTagsCommand(CommandBuffer, Entity, ChunkVisibility, Visibility)
610   Вызывает ChunkData.SetContainsNewlyVisibleEntity(Visibility == EMassVisibility::CanBeSeen)
```

<a id="sym-665132"></a>

## UMassVisualizationProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationProcessor.cpp, строка 614 · function

```
void UMassVisualizationProcessor::Execute(FMassEntityManager & InEntityManager,FMassExecutionContext & Context)
```

AST · строки 614–627

```
616 Вызывает SCOPE_CYCLE_COUNTER(STAT_Mass_VisProcessor_Execute)
618 Объявляет — int32 TotalEntitiesProcessed = 0;
620 Вызывает EntityQuery.ForEachEntityChunk(Context, [this, &TotalEntitiesProcessed](FMassExecutionContext& Context) { TotalEntitiesProcessed += Context.GetNumEntities(); UpdateVisualization(Context); })
626 Вызывает UE_VLOG(this, LogMassRepresentation, Verbose, TEXT("UMassVisualizationProcessor::Execute processed %d entities"), TotalEntitiesProcessed)
```

<a id="sym-665133"></a>

## UMassVisualizationProcessor::Execute::__anon904c87940402

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationProcessor.cpp, строка 621 · function

```
UMassVisualizationProcessor::Execute::__anon904c87940402(FMassExecutionContext& Context)
```

Лямбда AST · строки 621–624

```
620 Захват лямбды — [this, &TotalEntitiesProcessed]
622 Обновляет TotalEntitiesProcessed операцией += с Context.GetNumEntities()
623 Вызывает UpdateVisualization(Context)
```

<a id="sym-665134"></a>

## UMassRepresentationFragmentDestructor::UMassRepresentationFragmentDestructor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationProcessor.cpp, строка 632 · function

```
UMassRepresentationFragmentDestructor::UMassRepresentationFragmentDestructor()
```

AST · строки 632–639

```
633 Инициализирует — : EntityQuery(*this)
635 Вызывает ObservedTypes.Add(FMassRepresentationFragment::StaticStruct())
636 Записывает в ObservedOperations значение EMassObservedOperationFlags::Remove
637 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
638 Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-665135"></a>

## UMassRepresentationFragmentDestructor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationProcessor.cpp, строка 641 · function

```
void UMassRepresentationFragmentDestructor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 641–648

```
643 Вызывает EntityQuery.AddRequirement<FMassRepresentationFragment>(EMassFragmentAccess::ReadWrite)
644 Вызывает EntityQuery.AddRequirement<FMassActorFragment>(EMassFragmentAccess::ReadWrite)
645 Вызывает EntityQuery.AddConstSharedRequirement<FMassRepresentationParameters>()
646 Вызывает EntityQuery.AddSharedRequirement<FMassRepresentationSubsystemSharedFragment>(EMassFragmentAccess::ReadWrite)
647 Вызывает EntityQuery.AddSubsystemRequirement<UMassActorSubsystem>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-665136"></a>

## UMassRepresentationFragmentDestructor::Execute

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationProcessor.cpp, строка 650 · function

```
void UMassRepresentationFragmentDestructor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 650–671

```
652 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { UMassRepresentationSubsystem* RepresentationSubsystem = Context.GetMutableSharedFragment<FMassRepresentationSubsystemSharedFragment>().RepresentationSubsystem; check(RepresentationSubsystem); UMassActorSubsystem* ActorSubsystem = Context.GetMutableSubsystem<UMassActorSubsystem>(); const TArrayView<FMassRepresentationFragment> RepresentationList = Context.GetMutableFragmentView<FMassRepresentationFragment>(); const TArrayView<FMassActorFragment> ActorList = Context.GetMutableFragmentView<FMassActorFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassRepresentationFragment& Representation = RepresentationList[EntityIt]; FMassActorFragment& ActorInfo = ActorList[EntityIt]; const FMassEntityHandle MassAgentEntityHandle = Context.GetEntity(EntityIt); UMassRepresentationActorManagement::ReleaseAnyActorOrCancelAnySpawning(*RepresentationSubsystem, MassAgentEntityHandle, ActorInfo, Representation, ActorSubsystem, /*bImmediate=*/true); } })
```

<a id="sym-665137"></a>

## UMassRepresentationFragmentDestructor::Execute::__anon904c87940502

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationProcessor.cpp, строка 653 · function

```
UMassRepresentationFragmentDestructor::Execute::__anon904c87940502(FMassExecutionContext& Context)
```

Лямбда AST · строки 653–670

```
652 Захват лямбды — [this]
654 Объявляет — UMassRepresentationSubsystem* RepresentationSubsystem = Context.GetMutableSharedFragment<FMassRepresentationSubsystemSharedFragment>().RepresentationSubsystem;
655 Вызывает check(RepresentationSubsystem)
656 Объявляет — UMassActorSubsystem* ActorSubsystem = Context.GetMutableSubsystem<UMassActorSubsystem>();
658 Объявляет — const TArrayView<FMassRepresentationFragment> RepresentationList = Context.GetMutableFragmentView<FMassRepresentationFragment>();
659 Объявляет — const TArrayView<FMassActorFragment> ActorList = Context.GetMutableFragmentView<FMassActorFragment>();
661 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
663   Объявляет — FMassRepresentationFragment& Representation = RepresentationList[EntityIt];
664   Объявляет — FMassActorFragment& ActorInfo = ActorList[EntityIt];
666   Объявляет — const FMassEntityHandle MassAgentEntityHandle = Context.GetEntity(EntityIt);
668   Вызывает UMassRepresentationActorManagement::ReleaseAnyActorOrCancelAnySpawning(*RepresentationSubsystem, MassAgentEntityHandle, ActorInfo, Representation, ActorSubsystem, /*bImmediate=*/true)
```

<a id="sym-665138"></a>

## UMassRepresentationSubsystem::FindOrAddStaticMeshDesc

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 25 · function

```
FStaticMeshInstanceVisualizationDescHandle UMassRepresentationSubsystem::FindOrAddStaticMeshDesc(const FStaticMeshInstanceVisualizationDesc & Desc)
```

AST · строки 25–33

```
27 Если (LIKELY(VisualizationComponent))
29   Возвращает VisualizationComponent->FindOrAddVisualDesc(Desc)
32 Возвращает FStaticMeshInstanceVisualizationDescHandle()
```

<a id="sym-665139"></a>

## UMassRepresentationSubsystem::AddVisualDescWithISMComponent

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 35 · function

```
FStaticMeshInstanceVisualizationDescHandle UMassRepresentationSubsystem::AddVisualDescWithISMComponent(const FStaticMeshInstanceVisualizationDesc & Desc,UInstancedStaticMeshComponent & ISMComponent)
```

AST · строки 35–43

```
37 Если (LIKELY(VisualizationComponent))
39   Возвращает VisualizationComponent->AddVisualDescWithISMComponent(Desc, ISMComponent)
42 Возвращает FStaticMeshInstanceVisualizationDescHandle()
```

<a id="sym-665140"></a>

## UMassRepresentationSubsystem::AddVisualDescWithISMComponents

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 45 · function

```
FStaticMeshInstanceVisualizationDescHandle UMassRepresentationSubsystem::AddVisualDescWithISMComponents(const FStaticMeshInstanceVisualizationDesc & Desc,TArrayView<TObjectPtr<UInstancedStaticMeshComponent>> ISMComponents)
```

AST · строки 45–53

```
47 Если (LIKELY(VisualizationComponent))
49   Возвращает VisualizationComponent->AddVisualDescWithISMComponents(Desc, ISMComponents)
52 Возвращает FStaticMeshInstanceVisualizationDescHandle()
```

<a id="sym-665141"></a>

## UMassRepresentationSubsystem::GetISMCSharedDataForDescriptionIndex

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 55 · function

```
const FMassISMCSharedData * UMassRepresentationSubsystem::GetISMCSharedDataForDescriptionIndex(const int32 DescriptionIndex) const
```

AST · строки 55–63

```
57 Если (LIKELY(VisualizationComponent))
59   Возвращает VisualizationComponent->GetISMCSharedDataForDescriptionIndex(DescriptionIndex)
62 Возвращает nullptr
```

<a id="sym-665142"></a>

## UMassRepresentationSubsystem::GetISMCSharedDataForInstancedStaticMesh

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 65 · function

```
const FMassISMCSharedData * UMassRepresentationSubsystem::GetISMCSharedDataForInstancedStaticMesh(const UInstancedStaticMeshComponent * ISMC) const
```

AST · строки 65–72

```
67 Если (LIKELY(VisualizationComponent))
69   Возвращает VisualizationComponent->GetISMCSharedDataForInstancedStaticMesh(ISMC)
71 Возвращает nullptr
```

<a id="sym-665143"></a>

## UMassRepresentationSubsystem::RemoveVisualDesc

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 74 · function

```
void UMassRepresentationSubsystem::RemoveVisualDesc(const FStaticMeshInstanceVisualizationDescHandle VisualizationHandle)
```

AST · строки 74–80

```
76 Если (LIKELY(VisualizationComponent))
78   Вызывает VisualizationComponent->RemoveVisualDesc(VisualizationHandle)
```

<a id="sym-665144"></a>

## UMassRepresentationSubsystem::GetMutableInstancedStaticMeshInfos

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 82 · function

```
FMassInstancedStaticMeshInfoArrayView UMassRepresentationSubsystem::GetMutableInstancedStaticMeshInfos()
```

AST · строки 82–95

```
84 Если (LIKELY(VisualizationComponent))
86   Объявляет — FMassInstancedStaticMeshInfoArrayView View = VisualizationComponent->GetMutableVisualInfos();
87   Возвращает MoveTemp(View)
93 Объявляет — FMassInstancedStaticMeshInfoArrayView EmptyView = MAKE_MASS_INSTANCED_STATIC_MESH_INFO_ARRAY_VIEW(MakeArrayView<FMassInstancedStaticMeshInfo>(nullptr, 0), InstancedStaticMeshInfosDetector);
94 Возвращает MoveTemp(EmptyView)
```

<a id="sym-665145"></a>

## UMassRepresentationSubsystem::GetMutableInstancedSkinnedMeshInfos

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 97 · function

```
FMassInstancedSkinnedMeshInfoArrayView UMassRepresentationSubsystem::GetMutableInstancedSkinnedMeshInfos()
```

AST · строки 97–110

```
99 Если (LIKELY(VisualizationComponent))
101   Объявляет — FMassInstancedSkinnedMeshInfoArrayView View = VisualizationComponent->GetMutableInstanceVisualInfos();
102   Возвращает MoveTemp(View)
108 Объявляет — FMassInstancedSkinnedMeshInfoArrayView EmptyView = MAKE_MASS_INSTANCED_SKINNED_MESH_INFO_ARRAY_VIEW(MakeArrayView<FMassInstancedSkinnedMeshInfo>(nullptr, 0), InstancedSkinnedMeshInfosDetector);
109 Возвращает MoveTemp(EmptyView)
```

<a id="sym-665146"></a>

## UMassRepresentationSubsystem::DirtyStaticMeshInstances

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 112 · function

```
void UMassRepresentationSubsystem::DirtyStaticMeshInstances()
```

AST · строки 112–118

```
114 Если (LIKELY(VisualizationComponent))
116   Возвращает VisualizationComponent->DirtyVisuals()
```

<a id="sym-665147"></a>

## UMassRepresentationSubsystem::FindOrAddTemplateActor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 120 · function

```
int16 UMassRepresentationSubsystem::FindOrAddTemplateActor(const TSubclassOf<AActor> & ActorClass)
```

AST · строки 120–137

```
122 Вызывает UE_MT_SCOPED_WRITE_ACCESS(TemplateActorsMTAccessDetector)
124 Объявляет — int32 VisualIndex = TemplateActors.IndexOfByPredicate(FTemplateActorEqualsPredicate{ActorClass});
126 Если (VisualIndex == INDEX_NONE)
128   Записывает в VisualIndex значение TemplateActors.Add({ActorClass, 1u})
130 Иначе
132   Операция — ++TemplateActors[VisualIndex].RefCount
135 Вызывает check(VisualIndex < INT16_MAX)
136 Возвращает (int16)VisualIndex
```

<a id="sym-665148"></a>

## UMassRepresentationSubsystem::GetOrRequestSpawnActorFromTemplate

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 139 · function

```
AActor * UMassRepresentationSubsystem::GetOrRequestSpawnActorFromTemplate(const FMassEntityHandle MassAgent,const FTransform & Transform,const int16 TemplateActorIndex,FMassActorSpawnRequestHandle & InOutSpawnRequestHandle,float Priority,FMassActorPreSpawnDelegate ActorPreSpawnDelegate,FMassActorPostSpawnDelegate ActorPostSpawnDelegate)
```

AST · строки 139–222

```
143 Вызывает UE_MT_SCOPED_READ_ACCESS(TemplateActorsMTAccessDetector)
144 Если (!TemplateActors.IsValidIndex(TemplateActorIndex))
146   Вызывает UE_LOGF(LogMassRepresentation, Error, "Template actor type %i is not referring to a valid type", TemplateActorIndex)
147   Возвращает nullptr
151 Вызывает check(ActorSpawnerSubsystem)
152 Объявляет — const TSubclassOf<AActor> TemplateToSpawn = TemplateActors[TemplateActorIndex].Actor;
154 Если (InOutSpawnRequestHandle.IsValid() && ensureMsgf(ActorSpawnerSubsystem->IsSpawnRequestHandleValid(InOutSpawnRequestHandle) , TEXT("Given FMassActorSpawnRequestHandle(%d,sn:%d) %s"), InOutSpawnRequestHandle.GetIndex(), InOutSpawnRequestHandle.GetSerialNumber() , ActorSpawnerSubsystem->IsHandleReleased(InOutSpawnRequestHandle) ? TEXT("has already been RELEASED") : TEXT("is OUTDATED")))
159   Объявляет — FMassActorSpawnRequest& SpawnRequest = ActorSpawnerSubsystem->GetMutableSpawnRequest<FMassActorSpawnRequest>(InOutSpawnRequestHandle);
161   Если (SpawnRequest.Template != TemplateToSpawn)
163     Возвращает nullptr
165   Выбор ветви — switch (SpawnRequest.SpawnStatus)
167     Ветка ESpawnRequestStatus::RetryPending
168     Ветка ESpawnRequestStatus::Pending
170       Записывает в SpawnRequest.Transform значение Transform
171       Записывает в SpawnRequest.Priority значение Priority
172       Возвращает nullptr
173     Ветка ESpawnRequestStatus::Failed
175       Вызывает check(!SpawnRequest.SpawnedActor)
177       Объявляет — UWorld* World = GetWorld();
178       Вызывает check(World)
181       Если ((World->GetTimeSeconds() - SpawnRequest.RequestedTime) > RetryTimeInterval || (SpawnRequest.Transform.GetLocation() - Transform.GetLocation()).SizeSquared() > RetryMovedDistanceSq)
185         Записывает в SpawnRequest.Transform значение Transform
186         Записывает в SpawnRequest.Priority значение Priority
187         Вызывает ActorSpawnerSubsystem->RetryActorSpawnRequest(InOutSpawnRequestHandle)
189       Возвращает nullptr
191     Ветка ESpawnRequestStatus::Succeeded
193       Объявляет — AActor* SpawnedActor = SpawnRequest.SpawnedActor;
194       Вызывает check(SpawnedActor)
195       Вызывает ensureMsgf(ActorSpawnerSubsystem->RemoveActorSpawnRequest(InOutSpawnRequestHandle), TEXT("Unable to remove a valid spawn request"))
196       Возвращает SpawnedActor
198     Ветка default
199       Вызывает checkf(false, TEXT("Unexpected spawn request status!"))
200       Вызывает InOutSpawnRequestHandle.Invalidate()
201       Возвращает nullptr
206 Объявляет — FMassActorSpawnRequest SpawnRequest;
207 Записывает в SpawnRequest.MassAgent значение MassAgent
208 Если (FMassGuidFragment* GuidFragment = EntityManager->GetFragmentDataPtr<FMassGuidFragment>(MassAgent))
210   Записывает в SpawnRequest.Guid значение GuidFragment->Guid
212 Записывает в SpawnRequest.Template значение TemplateToSpawn
213 Записывает в SpawnRequest.Transform значение Transform
214 Записывает в SpawnRequest.Priority значение Priority
215 Записывает в SpawnRequest.ActorPreSpawnDelegate значение ActorPreSpawnDelegate
216 Записывает в SpawnRequest.ActorPostSpawnDelegate значение ActorPostSpawnDelegate
217 Записывает в InOutSpawnRequestHandle значение ActorSpawnerSubsystem->RequestActorSpawn(SpawnRequest)
219 Операция — ++(HandledMassAgents.FindOrAdd(MassAgent))
221 Возвращает nullptr
```

<a id="sym-665149"></a>

## UMassRepresentationSubsystem::GetTemplateActorClass

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 224 · function

```
TSubclassOf<AActor> UMassRepresentationSubsystem::GetTemplateActorClass(const int16 TemplateActorIndex)
```

AST · строки 224–234

```
226 Вызывает UE_MT_SCOPED_READ_ACCESS(TemplateActorsMTAccessDetector)
227 Если (!TemplateActors.IsValidIndex(TemplateActorIndex))
229   Вызывает UE_LOGF(LogMassRepresentation, Error, "Template actor type %i is not referring to a valid type", TemplateActorIndex)
230   Возвращает nullptr
233 Возвращает TemplateActors[TemplateActorIndex].Actor
```

<a id="sym-665150"></a>

## UMassRepresentationSubsystem::IsCollisionLoaded

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 236 · function

```
bool UMassRepresentationSubsystem::IsCollisionLoaded(const FName TargetGrid,const FTransform & Transform) const
```

AST · строки 236–261

```
238 Если (!WorldPartitionSubsystem)
241   Возвращает true
246 Объявляет — TArray<FWorldPartitionStreamingQuerySource> QuerySources;
247 Объявляет — FWorldPartitionStreamingQuerySource& QuerySource = QuerySources.Emplace_GetRef();
248 Записывает в QuerySource.bSpatialQuery значение true
249 Записывает в QuerySource.Location значение Transform.GetLocation()
250 Записывает в QuerySource.Rotation значение Transform.Rotator()
251 Если (!TargetGrid.IsNone())
253   Вызывает QuerySource.TargetGrids.Add(TargetGrid)
255 Записывает в QuerySource.bUseGridLoadingRange значение false
256 Записывает в QuerySource.Radius значение 1.f
257 Записывает в QuerySource.bDataLayersOnly значение false
260 Возвращает WorldPartitionSubsystem->IsStreamingCompleted(EWorldPartitionRuntimeCellState::Activated, QuerySources, /*bExactState*/ false)
```

<a id="sym-665151"></a>

## UMassRepresentationSubsystem::ReleaseTemplate

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 263 · function

```
void UMassRepresentationSubsystem::ReleaseTemplate(const TSubclassOf<AActor> & ActorClass)
```

AST · строки 263–281

```
265 Если (ActorClass)
267   Вызывает UE_MT_SCOPED_WRITE_ACCESS(TemplateActorsMTAccessDetector)
269   Объявляет — const int32 TemplateActorIndex = TemplateActors.IndexOfByPredicate(FTemplateActorEqualsPredicate{ActorClass});
270   Вызывает check(TemplateActors.IsValidIndex(TemplateActorIndex))
272   Объявляет — FTemplateActorData& TemplateActorData = TemplateActors[TemplateActorIndex];
273   Вызывает check(TemplateActorData.RefCount > 0u)
274   Операция — --TemplateActorData.RefCount
276   Если (TemplateActorData.RefCount == 0u)
278     Вызывает TemplateActors.RemoveAt(TemplateActorIndex)
```

<a id="sym-665152"></a>

## UMassRepresentationSubsystem::ReleaseAllResources

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 283 · function

```
void UMassRepresentationSubsystem::ReleaseAllResources()
```

AST · строки 283–298

```
285 Вызывает ensureMsgf(HandledMassAgents.Num() == 0, TEXT("All entities must be released before releasing resources"))
289 Вызывает UE_MT_SCOPED_WRITE_ACCESS(TemplateActorsMTAccessDetector)
290 Вызывает TemplateActors.Reset()
294 Если (LIKELY(VisualizationComponent))
296   Вызывает VisualizationComponent->ClearAllVisualInstances()
```

<a id="sym-665153"></a>

## UMassRepresentationSubsystem::ReleaseTemplateActorOrCancelSpawning

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 300 · function

```
bool UMassRepresentationSubsystem::ReleaseTemplateActorOrCancelSpawning(const FMassEntityHandle MassAgent,const int16 TemplateActorIndex,AActor * ActorToRelease,FMassActorSpawnRequestHandle & SpawnRequestHandle,const bool bImmediate)
```

AST · строки 300–317

```
304 Если (CancelSpawningInternal(TemplateActorIndex, SpawnRequestHandle, bImmediate) || ReleaseTemplateActorInternal(TemplateActorIndex, ActorToRelease, bImmediate))
307   Объявляет — const int32 RefCount = --(HandledMassAgents.FindChecked(MassAgent));
308   Вызывает checkf(RefCount >= 0, TEXT("RefCount are expected to be greater than or equal to 0"))
309   Если (RefCount == 0)
311     Вызывает HandledMassAgents.Remove(MassAgent)
313   Возвращает true
316 Возвращает false
```

<a id="sym-665154"></a>

## UMassRepresentationSubsystem::ReleaseTemplateActor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 319 · function

```
bool UMassRepresentationSubsystem::ReleaseTemplateActor(const FMassEntityHandle MassAgent,const int16 TemplateActorIndex,AActor * ActorToRelease,bool bImmediate)
```

AST · строки 319–333

```
321 Если (ReleaseTemplateActorInternal(TemplateActorIndex, ActorToRelease, bImmediate))
323   Объявляет — const int32 RefCount = --HandledMassAgents.FindChecked(MassAgent);
324   Вызывает checkf(RefCount >= 0, TEXT("RefCount are expected to be greater than or equal to 0"))
325   Если (RefCount == 0)
327     Вызывает HandledMassAgents.Remove(MassAgent)
329   Возвращает true
332 Возвращает false
```

<a id="sym-665155"></a>

## UMassRepresentationSubsystem::CancelSpawning

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 335 · function

```
bool UMassRepresentationSubsystem::CancelSpawning(const FMassEntityHandle MassAgent,const int16 TemplateActorIndex,FMassActorSpawnRequestHandle & SpawnRequestHandle)
```

AST · строки 335–348

```
337 Если (CancelSpawningInternal(TemplateActorIndex, SpawnRequestHandle))
339   Объявляет — const int32 RefCount = --HandledMassAgents.FindChecked(MassAgent);
340   Вызывает checkf(RefCount >= 0, TEXT("RefCount are expected to be greater than or equal to 0"))
341   Если (RefCount == 0)
343     Вызывает HandledMassAgents.Remove(MassAgent)
345   Возвращает true
347 Возвращает false
```

<a id="sym-665156"></a>

## UMassRepresentationSubsystem::ReleaseTemplateActorInternal

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 350 · function

```
bool UMassRepresentationSubsystem::ReleaseTemplateActorInternal(const int16 TemplateActorIndex,AActor * ActorToRelease,bool bImmediate)
```

AST · строки 350–367

```
352 Вызывает UE_MT_SCOPED_READ_ACCESS(TemplateActorsMTAccessDetector)
353 Если (!TemplateActors.IsValidIndex(TemplateActorIndex))
355   Вызывает UE_LOGF(LogMassRepresentation, Error, "Template actor type %i is not referring a valid type", TemplateActorIndex)
356   Возвращает false
358 Объявляет — const TSubclassOf<AActor> TemplateToRelease = TemplateActors[TemplateActorIndex].Actor;
361 Если (!ActorToRelease || ActorToRelease->GetClass() != TemplateToRelease)
363   Возвращает false
365 Вызывает ActorSpawnerSubsystem->DestroyActor(ActorToRelease, bImmediate)
366 Возвращает true
```

<a id="sym-665157"></a>

## UMassRepresentationSubsystem::CancelSpawningInternal

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 369 · function

```
bool UMassRepresentationSubsystem::CancelSpawningInternal(const int16 TemplateActorIndex,FMassActorSpawnRequestHandle & SpawnRequestHandle,const bool bImmediateActorRelease)
```

AST · строки 369–411

```
371 Вызывает UE_MT_SCOPED_READ_ACCESS(TemplateActorsMTAccessDetector)
372 Если (!TemplateActors.IsValidIndex(TemplateActorIndex))
374   Вызывает UE_LOGF(LogMassRepresentation, Error, "Template actor type %i is not referring a valid type", TemplateActorIndex)
375   Возвращает false
377 Объявляет — const TSubclassOf<AActor> TemplateToRelease = TemplateActors[TemplateActorIndex].Actor;
380 Если (SpawnRequestHandle.IsValid() == false)
382   Возвращает false
385 Вызывает check(ActorSpawnerSubsystem)
386 Если (ActorSpawnerSubsystem->IsSpawnRequestHandleValid(SpawnRequestHandle) == false)
388   Вызывает UE_VLOG_UELOG(this, LogMassRepresentation, Error , TEXT("Attempting to cancel spawning using a NO LONGER VALID spawn request handle [i: %d, s/n: %d]") , SpawnRequestHandle.GetIndex(), SpawnRequestHandle.GetSerialNumber())
391   Возвращает false
394 Объявляет — const FMassActorSpawnRequest& SpawnRequest = ActorSpawnerSubsystem->GetMutableSpawnRequest<FMassActorSpawnRequest>(SpawnRequestHandle);
396 Если (SpawnRequest.Template != TemplateToRelease)
398   Возвращает false
401 Если (SpawnRequest.SpawnStatus == ESpawnRequestStatus::Succeeded)
403   Вызывает check(SpawnRequest.SpawnedActor)
404   Вызывает ReleaseTemplateActorInternal(TemplateActorIndex, SpawnRequest.SpawnedActor, bImmediateActorRelease)
408 Вызывает ensureMsgf(ActorSpawnerSubsystem->RemoveActorSpawnRequest(SpawnRequestHandle), TEXT("Unable to remove a valid spawn request"))
410 Возвращает true
```

<a id="sym-665158"></a>

## UMassRepresentationSubsystem::DoesActorMatchTemplate

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 413 · function

```
bool UMassRepresentationSubsystem::DoesActorMatchTemplate(const AActor & Actor,const int16 TemplateActorIndex) const
```

AST · строки 413–424

```
415 Вызывает UE_MT_SCOPED_READ_ACCESS(TemplateActorsMTAccessDetector)
416 Если (!TemplateActors.IsValidIndex(TemplateActorIndex))
418   Вызывает UE_LOGF(LogMassRepresentation, Error, "Template actor type %i is not referring to a valid type", TemplateActorIndex)
419   Возвращает false
422 Объявляет — const TSubclassOf<AActor> Template = TemplateActors[TemplateActorIndex].Actor;
423 Возвращает Actor.GetClass() == Template
```

<a id="sym-665159"></a>

## UMassRepresentationSubsystem::Initialize

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 426 · function

```
void UMassRepresentationSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 426–458

```
428 Вызывает Collection.InitializeDependency(UMassSimulationSubsystem::StaticClass())
429 Вызывает Collection.InitializeDependency(UMassActorSpawnerSubsystem::StaticClass())
430 Вызывает Collection.InitializeDependency(UMassAgentSubsystem::StaticClass())
431 Вызывает Super::Initialize(Collection)
433 Если (UWorld* World = GetWorld())
435   Записывает в EntityManager значение UE::Mass::Utils::GetEntityManagerChecked(*World).AsShared()
437   Записывает в ActorSpawnerSubsystem значение World->GetSubsystem<UMassActorSpawnerSubsystem>()
438   Записывает в WorldPartitionSubsystem значение World->GetSubsystem<UWorldPartitionSubsystem>()
440   Если (SpawnVisualizer(World))
442     Объявляет — UMassSimulationSubsystem* SimSystem = World->GetSubsystem<UMassSimulationSubsystem>();
443     Вызывает check(SimSystem)
444     Вызывает SimSystem->GetOnProcessingPhaseStarted(EMassProcessingPhase::PrePhysics).AddUObject(this, &UMassRepresentationSubsystem::OnProcessingPhaseStarted, EMassProcessingPhase::PrePhysics)
445     Вызывает SimSystem->GetOnProcessingPhaseFinished(EMassProcessingPhase::PostPhysics).AddUObject(this, &UMassRepresentationSubsystem::OnProcessingPhaseStarted, EMassProcessingPhase::PostPhysics)
448   Объявляет — UMassAgentSubsystem* AgentSystem = World->GetSubsystem<UMassAgentSubsystem>();
449   Вызывает check(AgentSystem)
450   Вызывает AgentSystem->GetOnMassAgentComponentEntityAssociated().AddUObject(this, &UMassRepresentationSubsystem::OnMassAgentComponentEntityAssociated)
451   Вызывает AgentSystem->GetOnMassAgentComponentEntityDetaching().AddUObject(this, &UMassRepresentationSubsystem::OnMassAgentComponentEntityDetaching)
454 Объявляет — const UMassSimulationSettings* SimSettings = GetDefault<UMassSimulationSettings>();
455 Вызывает check(SimSettings)
456 Записывает в RetryMovedDistanceSq значение FMath::Square(SimSettings->DesiredActorFailedSpawningRetryMoveDistance)
457 Записывает в RetryTimeInterval значение SimSettings->DesiredActorFailedSpawningRetryTimeInterval
```

<a id="sym-665160"></a>

## UMassRepresentationSubsystem::Deinitialize

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 460 · function

```
void UMassRepresentationSubsystem::Deinitialize()
```

AST · строки 460–479

```
462 Если (const UWorld* World = GetWorld())
464   Если (UMassSimulationSubsystem* SimSystem = World->GetSubsystem<UMassSimulationSubsystem>())
466     Вызывает SimSystem->GetOnProcessingPhaseStarted(EMassProcessingPhase::PrePhysics).RemoveAll(this)
467     Вызывает SimSystem->GetOnProcessingPhaseFinished(EMassProcessingPhase::PostPhysics).RemoveAll(this)
470   Если (UMassAgentSubsystem* AgentSystem = World->GetSubsystem<UMassAgentSubsystem>())
472     Вызывает AgentSystem->GetOnMassAgentComponentEntityAssociated().RemoveAll(this)
473     Вызывает AgentSystem->GetOnMassAgentComponentEntityDetaching().RemoveAll(this)
476 Вызывает EntityManager.Reset()
478 Вызывает Super::Deinitialize()
```

<a id="sym-665161"></a>

## UMassRepresentationSubsystem::HandleVisualizerEndPlay

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 481 · function

```
void UMassRepresentationSubsystem::HandleVisualizerEndPlay(AActor * Actor,const EEndPlayReason::Type EndPlayReason)
```

AST · строки 481–499

```
483 Записывает в Visualizer значение nullptr
484 Записывает в VisualizationComponent значение nullptr
486 Если (UWorld* World = GetWorld())
489   Если (!SpawnVisualizer(World))
492     Если (UMassSimulationSubsystem* SimSystem = World->GetSubsystem<UMassSimulationSubsystem>())
494       Вызывает SimSystem->GetOnProcessingPhaseStarted(EMassProcessingPhase::PrePhysics).RemoveAll(this)
495       Вызывает SimSystem->GetOnProcessingPhaseFinished(EMassProcessingPhase::PostPhysics).RemoveAll(this)
```

<a id="sym-665162"></a>

## UMassRepresentationSubsystem::SpawnVisualizer

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 501 · function

```
bool UMassRepresentationSubsystem::SpawnVisualizer(TNotNull<UWorld * > World)
```

AST · строки 501–524

```
503 Если (World->bIsTearingDown)
505   Возвращает false
508 Если (Visualizer == nullptr)
510   Объявляет — FActorSpawnParameters SpawnInfo;
511   Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
513   Записывает в SpawnInfo.bAllowDuringConstructionScript значение true
514   Записывает в Visualizer значение World->SpawnActor<AMassVisualizer>(SpawnInfo)
515   Вызывает check(Visualizer)
516   Вызывает Visualizer->OnEndPlay.AddUniqueDynamic(this, &UMassRepresentationSubsystem::HandleVisualizerEndPlay)
517   Записывает в VisualizationComponent значение &Visualizer->GetVisualizationComponent()
519   Ветка препроцессора — #if WITH_EDITOR
520     Вызывает Visualizer->SetActorLabel(FString::Printf(TEXT("%sVisualizer"), *GetClass()->GetName()), /*bMarkDirty*/false)
523 Возвращает true
```

<a id="sym-665163"></a>

## UMassRepresentationSubsystem::OnProcessingPhaseStarted

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 526 · function

```
void UMassRepresentationSubsystem::OnProcessingPhaseStarted(const float,const EMassProcessingPhase Phase) const
```

AST · строки 526–543

```
528 Если (LIKELY(VisualizationComponent))
530   Выбор ветви — switch (Phase)
532     Ветка EMassProcessingPhase::PrePhysics
533       Вызывает VisualizationComponent->BeginVisualChanges()
534       Выходит из ближайшего цикла или switch — break;
535     Ветка EMassProcessingPhase::PostPhysics
536       Вызывает VisualizationComponent->EndVisualChanges()
537       Выходит из ближайшего цикла или switch — break;
538     Ветка default
539       Вызывает check(false)
540       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-665164"></a>

## UMassRepresentationSubsystem::OnMassAgentComponentEntityAssociated

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 545 · function

```
void UMassRepresentationSubsystem::OnMassAgentComponentEntityAssociated(const UMassAgentComponent & AgentComponent)
```

AST · строки 545–559

```
547 Вызывает check(EntityManager)
549 Объявляет — const FMassEntityHandle MassAgent = AgentComponent.GetEntityHandle();
550 Вызывает checkf(EntityManager->IsEntityValid(MassAgent), TEXT("Expecting a valid mass entity"))
551 Если (EntityManager->IsEntityValid(MassAgent) && AgentComponent.IsNetSimulating())
554   Если (HandledMassAgents.Find(MassAgent))
556     Вызывает UMassRepresentationActorManagement::ReleaseAnyActorOrCancelAnySpawning(*EntityManager.Get(), MassAgent)
```

<a id="sym-665165"></a>

## UMassRepresentationSubsystem::OnMassAgentComponentEntityDetaching

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 561 · function

```
void UMassRepresentationSubsystem::OnMassAgentComponentEntityDetaching(const UMassAgentComponent & AgentComponent)
```

AST · строки 561–579

```
563 Вызывает check(EntityManager)
565 Объявляет — AActor* ComponentOwner = AgentComponent.GetOwner();
566 Вызывает check(ComponentOwner)
568 Объявляет — const FMassEntityHandle MassAgent = AgentComponent.GetEntityHandle();
569 Вызывает checkf(EntityManager->IsEntityValid(MassAgent), TEXT("Expecting a valid mass entity"))
570 Если (EntityManager->IsEntityValid(MassAgent) && AgentComponent.IsNetSimulating())
572   Объявляет — const FMassEntityView EntityView(*EntityManager.Get(), MassAgent);
573   Если (FMassRepresentationFragment* Representation = EntityView.GetFragmentDataPtr<FMassRepresentationFragment>())
576     Записывает в Representation->CurrentRepresentation значение EMassRepresentationType::None
```

<a id="sym-665166"></a>

## UMassRepresentationSubsystem::AddReferencedObjects

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 581 · function

```
void UMassRepresentationSubsystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 581–590

```
583 Вызывает Super::AddReferencedObjects(InThis, Collector)
585 Объявляет — UMassRepresentationSubsystem& TypedThis = *CastChecked<UMassRepresentationSubsystem>(InThis);
586 Перебор — for (FTemplateActorData& TemplateActorData : TypedThis.TemplateActors)
588   Вызывает Collector.AddStableReference(&TemplateActorData.Actor.GetGCPtr())
```

<a id="sym-665167"></a>

## UMassRepresentationSubsystem::FindOrAddSkinnedMeshVisualizationDesc

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationSubsystem.cpp, строка 592 · function

```
FSkinnedMeshInstanceVisualizationDescHandle UMassRepresentationSubsystem::FindOrAddSkinnedMeshVisualizationDesc(const FSkinnedMeshInstanceVisualizationDesc & Desc)
```

AST · строки 592–600

```
594 Если (LIKELY(VisualizationComponent))
596   Возвращает VisualizationComponent->FindOrAddSkinnedMeshInstanceVisualDesc(Desc)
599 Возвращает FSkinnedMeshInstanceVisualizationDescHandle()
```

<a id="sym-665168"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationTypes.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogMassRepresentation)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-665169"></a>

## UE::Mass::Representation::UE_ARRAY_COUNT

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationTypes.cpp, строка 23 · prototype

```
static_assert (==static_cast<uint8> (EMassRepresentationType::None)+1,"RepresentationTypeColors must have one entry per EMassRepresentationType value. ""If you added a new value to the enum, append a matching color entry here and update this assertion.") UE::Mass::Representation::UE_ARRAY_COUNT(RepresentationTypeColors)
```

[Одноимённые определения макроса](macros.md#macro-1896)

<a id="sym-665170"></a>

## UE::Mass::Representation::PushSwapTagsCommand

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationTypes.cpp, строка 27 · function

```
void UE::Mass::Representation::PushSwapTagsCommand(FMassCommandBuffer & CommandBuffer,const FMassEntityHandle Entity,const EMassVisibility PrevVisibility,const EMassVisibility NewVisibility)
```

AST с фрагментами · строки 27–90

```
29 Операция — #define CASE_SWAP_TAGS(OldVisibility, NewVisibility) \ case NewVisibility: \ CommandBuffer.SwapTags<TMassVisibilityTagForLevel<OldVisibility>::FTag, TMassVisibilityTagForLevel<NewVisibility>::FTag>(Entity); \ break
34 Операция — #define CASE_ADD_TAG(NewVisibility) \ case NewVisibility: \ CommandBuffer.AddTag<TMassVisibilityTagForLevel<NewVisibility>::FTag>(Entity); \ break
39 Операция — #define DEFAULT_REMOVE_TAG(OldVisibility) \ case EMassVisibility::Max: /* fall through on purpose */ \ default: \ CommandBuffer.RemoveTag<TMassVisibilityTagForLevel<OldVisibility>::FTag>(Entity); \ break
45 Вызывает check(PrevVisibility != NewVisibility)
47 Выбор ветви — switch (PrevVisibility)
49   Ветка EMassVisibility::CanBeSeen
50     Выбор ветви — switch (NewVisibility)
52       Вызывает CASE_SWAP_TAGS(EMassVisibility::CanBeSeen, EMassVisibility::CulledByFrustum)
53       Вызывает CASE_SWAP_TAGS(EMassVisibility::CanBeSeen, EMassVisibility::CulledByDistance)
54       Вызывает DEFAULT_REMOVE_TAG(EMassVisibility::CanBeSeen)
56     Выходит из ближайшего цикла или switch — break;
57   Ветка EMassVisibility::CulledByFrustum
58     Выбор ветви — switch (NewVisibility)
60       Вызывает CASE_SWAP_TAGS(EMassVisibility::CulledByFrustum, EMassVisibility::CanBeSeen)
61       Вызывает CASE_SWAP_TAGS(EMassVisibility::CulledByFrustum, EMassVisibility::CulledByDistance)
62       Вызывает DEFAULT_REMOVE_TAG(EMassVisibility::CulledByFrustum)
64     Выходит из ближайшего цикла или switch — break;
65   Ветка EMassVisibility::CulledByDistance
66     Выбор ветви — switch (NewVisibility)
68       Вызывает CASE_SWAP_TAGS(EMassVisibility::CulledByDistance, EMassVisibility::CanBeSeen)
69       Вызывает CASE_SWAP_TAGS(EMassVisibility::CulledByDistance, EMassVisibility::CulledByFrustum)
70       Вызывает DEFAULT_REMOVE_TAG(EMassVisibility::CulledByDistance)
72     Выходит из ближайшего цикла или switch — break;
73   Ветка EMassVisibility::Max
74     Выбор ветви — switch (NewVisibility)
76       Вызывает CASE_ADD_TAG(EMassVisibility::CanBeSeen)
77       Вызывает CASE_ADD_TAG(EMassVisibility::CulledByFrustum)
78       Вызывает CASE_ADD_TAG(EMassVisibility::CulledByDistance)
79       Ветка default
80         Вызывает checkf(false, TEXT("Unsupported Visibility types!"))
81         Выходит из ближайшего цикла или switch — break;
83     Выходит из ближайшего цикла или switch — break;
84   Ветка default
85     Вызывает checkf(false, TEXT("Unsupported Visibility type!"))
86     Выходит из ближайшего цикла или switch — break;
89 Операция — #undef CASE_SWAP_TAGS
```

<a id="sym-665171"></a>

## FMassInstancedStaticMeshInfo::ClearVisualInstance

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationTypes.cpp, строка 96 · function

```
void FMassInstancedStaticMeshInfo::ClearVisualInstance(UInstancedStaticMeshComponent & ISMComponent)
```

AST · строки 96–108

```
98 Если (InstancedStaticMeshComponents.RemoveSingleSwap(&ISMComponent, EAllowShrinking::No))
100   Вызывает ISMComponent.ClearInstances()
101   Вызывает ISMComponent.DestroyComponent()
103 Иначе
105   Вызывает InstancedStaticMeshComponents.Reset()
106   Вызывает LODSignificanceRanges.Reset()
```

<a id="sym-665172"></a>

## FMassInstancedStaticMeshInfo::Reset

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationTypes.cpp, строка 110 · function

```
void FMassInstancedStaticMeshInfo::Reset()
```

AST · строки 110–115

```
112 Вызывает Desc.Reset()
113 Вызывает InstancedStaticMeshComponents.Reset()
114 Вызывает LODSignificanceRanges.Reset()
```

<a id="sym-665173"></a>

## FMassStaticMeshInstanceVisualizationMeshDesc::FMassStaticMeshInstanceVisualizationMeshDesc

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationTypes.cpp, строка 120 · function

```
FMassStaticMeshInstanceVisualizationMeshDesc::FMassStaticMeshInstanceVisualizationMeshDesc()
```

AST · строки 120–123

```
122 Записывает в ISMComponentClass значение UInstancedStaticMeshComponent::StaticClass()
```

<a id="sym-665174"></a>

## FStaticMeshInstanceVisualizationDesc::IsValid

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassRepresentationTypes.cpp, строка 128 · function

```
bool FStaticMeshInstanceVisualizationDesc::IsValid() const
```

AST · строки 128–138

```
130 Перебор — for (const FMassStaticMeshInstanceVisualizationMeshDesc& MeshDesc : Meshes)
132   Если (MeshDesc.Mesh && MeshDesc.ISMComponentClass)
134     Возвращает true
137 Возвращает false
```

<a id="sym-665175"></a>

## FMassSkinnedMeshInstanceVisualizationMeshDesc::FMassSkinnedMeshInstanceVisualizationMeshDesc

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassSkinnedMeshRepresentationTypes.cpp, строка 9 · function

```
FMassSkinnedMeshInstanceVisualizationMeshDesc::FMassSkinnedMeshInstanceVisualizationMeshDesc()
```

AST · строки 9–12

```
11 Записывает в InstancedSkinnedMeshComponentClass значение UInstancedSkinnedMeshComponent::StaticClass()
```

<a id="sym-665176"></a>

## FSkinnedMeshInstanceVisualizationDesc::IsValid

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassSkinnedMeshRepresentationTypes.cpp, строка 17 · function

```
bool FSkinnedMeshInstanceVisualizationDesc::IsValid() const
```

AST · строки 17–27

```
19 Перебор — for (const FMassSkinnedMeshInstanceVisualizationMeshDesc& MeshDesc : Meshes)
21   Если (MeshDesc.Asset && MeshDesc.InstancedSkinnedMeshComponentClass)
23     Возвращает true
26 Возвращает false
```

<a id="sym-665177"></a>

## FMassInstancedSkinnedMeshInfo::Reset

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassSkinnedMeshRepresentationTypes.cpp, строка 29 · function

```
void FMassInstancedSkinnedMeshInfo::Reset()
```

AST · строки 29–34

```
31 Вызывает Desc.Reset()
32 Вызывает InstancedSkinnedMeshComponents.Reset()
33 Вызывает LODSignificanceRanges.Reset()
```

<a id="sym-665178"></a>

## UMassStationaryDistanceVisualizationTrait::UMassStationaryDistanceVisualizationTrait

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassStationaryDistanceVisualizationTrait.cpp, строка 12 · function

```
UMassStationaryDistanceVisualizationTrait::UMassStationaryDistanceVisualizationTrait(const FObjectInitializer & ObjectInitializer)
```

Выполняет присваивание bAllowServerSideVisualization из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 12–15

```
14 Записывает в bAllowServerSideVisualization значение true
```

<a id="sym-665179"></a>

## UMassStationaryDistanceVisualizationTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassStationaryDistanceVisualizationTrait.cpp, строка 17 · function

```
void UMassStationaryDistanceVisualizationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 17–24

```
19 Вызывает UE::Mass::LOD::Private::SetUpStationaryVisualizationTrait(*this, BuildContext, StaticMeshInstanceDesc)
21 Вызывает Super::BuildTemplate(BuildContext, World)
23 Вызывает BuildContext.RequireTag<FMassCollectDistanceLODViewerInfoTag>()
```

<a id="sym-665180"></a>

## UMassStationaryDistanceVisualizationTrait::PostEditChangeProperty

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassStationaryDistanceVisualizationTrait.cpp, строка 27 · function

```
void UMassStationaryDistanceVisualizationTrait::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 27–40

```
29 Объявляет — static const FName StaticMeshInstanceDescName = GET_MEMBER_NAME_CHECKED(UMassStationaryDistanceVisualizationTrait, StaticMeshInstanceDesc);
31 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
33 Если (PropertyChangedEvent.MemberProperty && PropertyChangedEvent.MemberProperty->GetFName() == StaticMeshInstanceDescName)
35   Перебор — for (FMassStaticMeshInstanceVisualizationMeshDesc& MeshDesc : StaticMeshInstanceDesc.Meshes)
37     Записывает в MeshDesc.Mobility значение EComponentMobility::Stationary
```

<a id="sym-665181"></a>

## UMassStationaryISMRepresentationFragmentDestructor::UMassStationaryISMRepresentationFragmentDestructor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassStationaryISMRepresentationFragmentDestructor.cpp, строка 14 · function

```
UMassStationaryISMRepresentationFragmentDestructor::UMassStationaryISMRepresentationFragmentDestructor()
```

AST · строки 14–21

```
15 Инициализирует — : EntityQuery(*this)
17 Вызывает ObservedTypes.Add(FMassRepresentationFragment::StaticStruct())
18 Записывает в ObservedOperations значение EMassObservedOperationFlags::Remove
19 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllWorldModes
20 Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-665182"></a>

## UMassStationaryISMRepresentationFragmentDestructor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassStationaryISMRepresentationFragmentDestructor.cpp, строка 23 · function

```
void UMassStationaryISMRepresentationFragmentDestructor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 23–29

```
25 Вызывает EntityQuery.AddRequirement<FMassRepresentationFragment>(EMassFragmentAccess::ReadWrite)
26 Вызывает EntityQuery.AddConstSharedRequirement<FMassRepresentationParameters>()
27 Вызывает EntityQuery.AddSharedRequirement<FMassRepresentationSubsystemSharedFragment>(EMassFragmentAccess::ReadWrite)
28 Вызывает EntityQuery.AddTagRequirement<FMassStaticRepresentationTag>(EMassFragmentPresence::All)
```

<a id="sym-665183"></a>

## UMassStationaryISMRepresentationFragmentDestructor::Execute

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassStationaryISMRepresentationFragmentDestructor.cpp, строка 31 · function

```
void UMassStationaryISMRepresentationFragmentDestructor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 31–99

```
33 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { UMassRepresentationSubsystem* RepresentationSubsystem = Context.GetMutableSharedFragment<FMassRepresentationSubsystemSharedFragment>().RepresentationSubsystem; check(RepresentationSubsystem); FMassInstancedStaticMeshInfoArrayView ISMInfosView = RepresentationSubsystem->GetMutableInstancedStaticMeshInfos(); FMassInstancedSkinnedMeshInfoArrayView MeshInfosView = RepresentationSubsystem->GetMutableInstancedSkinnedMeshInfos(); if (ISMInfosView.Num() == 0 && MeshInfosView.Num() == 0) { return; } const TArrayView<FMassRepresentationFragment> RepresentationList = Context.GetMutableFragmentView<FMassRepresentationFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassRepresentationFragment& Representation = RepresentationList[EntityIt]; // Also handle pending init: CurrentRepresentation is actor type but ISM instance is still live if (Representation.CurrentRepresentation == EMassRepresentationType::StaticMeshInstance || (Representation.IsWaitingForActorVisualReadiness() && Representation.PrevRepresentation == EMassRepresentationType::StaticMeshInstance)) { const int32 ISMInfoIndex = Representation.StaticMeshDescHandle.ToIndex(); if (!ISMInfosView.IsValidIndex(ISMInfoIndex)) { UE_LOGF(LogMassRepresentation, Warning, "Invalid handle index %u for ISMInfosView", ISMInfoIndex); Representation.CurrentRepresentation = EMassRepresentationType::None; continue; } FMassInstancedStaticMeshInfo& ISMInfo = ISMInfosView[ISMInfoIndex]; if (FMassLODSignificanceRange* OldRange = ISMInfo.GetLODSignificanceRange(Representation.PrevLODSignificance)) { const FMassEntityHandle EntityHandle = Context.GetEntity(EntityIt); if (OldRange) { OldRange->RemoveInstance(EntityHandle); } } Representation.CurrentRepresentation = EMassRepresentationType::None; Representation.SetIsWaitingForActorVisualReadiness(false); } else if (Representation.CurrentRepresentation == EMassRepresentationType::SkinnedMeshInstance || (Representation.IsWaitingForActorVisualReadiness() && Representation.PrevRepresentation == EMassRepresentationType::SkinnedMeshInstance)) { const int32 MeshInfoIndex = Representation.SkinnedMeshDescHandle.ToIndex(); if (!MeshInfosView.IsValidIndex(MeshInfoIndex)) { UE_LOGF(LogMassRepresentation, Warning, "Invalid handle index %u for MeshInfosView", MeshInfoIndex); Representation.CurrentRepresentation = EMassRepresentationType::None; continue; } FMassInstancedSkinnedMeshInfo& MeshInfo = MeshInfosView[MeshInfoIndex]; if (FMassLODInstancedSkinnedMeshSignificanceRange* OldRange = MeshInfo.GetLODSignificanceRange(Representation.PrevLODSignificance)) { const FMassEntityHandle EntityHandle = Context.GetEntity(EntityIt); if (OldRange) { OldRange->RemoveInstance(EntityHandle); } } Representation.CurrentRepresentation = EMassRepresentationType::None; Representation.SetIsWaitingForActorVisualReadiness(false); } } })
```

<a id="sym-665184"></a>

## UMassStationaryISMRepresentationFragmentDestructor::Execute::__anon5cbc402e0102

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassStationaryISMRepresentationFragmentDestructor.cpp, строка 34 · function

```
UMassStationaryISMRepresentationFragmentDestructor::Execute::__anon5cbc402e0102(FMassExecutionContext& Context)
```

Лямбда AST · строки 34–98

```
33 Захват лямбды — [this]
35 Объявляет — UMassRepresentationSubsystem* RepresentationSubsystem = Context.GetMutableSharedFragment<FMassRepresentationSubsystemSharedFragment>().RepresentationSubsystem;
36 Вызывает check(RepresentationSubsystem)
37 Объявляет — FMassInstancedStaticMeshInfoArrayView ISMInfosView = RepresentationSubsystem->GetMutableInstancedStaticMeshInfos();
38 Объявляет — FMassInstancedSkinnedMeshInfoArrayView MeshInfosView = RepresentationSubsystem->GetMutableInstancedSkinnedMeshInfos();
40 Если (ISMInfosView.Num() == 0 && MeshInfosView.Num() == 0)
42   Завершает вызов без значения
45 Объявляет — const TArrayView<FMassRepresentationFragment> RepresentationList = Context.GetMutableFragmentView<FMassRepresentationFragment>();
47 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
49   Объявляет — FMassRepresentationFragment& Representation = RepresentationList[EntityIt];
51   Если (Representation.CurrentRepresentation == EMassRepresentationType::StaticMeshInstance || (Representation.IsWaitingForActorVisualReadiness() && Representation.PrevRepresentation == EMassRepresentationType::StaticMeshInstance))
55     Объявляет — const int32 ISMInfoIndex = Representation.StaticMeshDescHandle.ToIndex();
56     Если (!ISMInfosView.IsValidIndex(ISMInfoIndex))
58       Вызывает UE_LOGF(LogMassRepresentation, Warning, "Invalid handle index %u for ISMInfosView", ISMInfoIndex)
59       Записывает в Representation.CurrentRepresentation значение EMassRepresentationType::None
60       Переходит к следующей итерации — continue;
62     Объявляет — FMassInstancedStaticMeshInfo& ISMInfo = ISMInfosView[ISMInfoIndex];
63     Если (FMassLODSignificanceRange* OldRange = ISMInfo.GetLODSignificanceRange(Representation.PrevLODSignificance))
65       Объявляет — const FMassEntityHandle EntityHandle = Context.GetEntity(EntityIt);
66       Если (OldRange)
68         Вызывает OldRange->RemoveInstance(EntityHandle)
71     Записывает в Representation.CurrentRepresentation значение EMassRepresentationType::None
72     Вызывает Representation.SetIsWaitingForActorVisualReadiness(false)
74   Иначе
74     Если (Representation.CurrentRepresentation == EMassRepresentationType::SkinnedMeshInstance || (Representation.IsWaitingForActorVisualReadiness() && Representation.PrevRepresentation == EMassRepresentationType::SkinnedMeshInstance))
78       Объявляет — const int32 MeshInfoIndex = Representation.SkinnedMeshDescHandle.ToIndex();
79       Если (!MeshInfosView.IsValidIndex(MeshInfoIndex))
81         Вызывает UE_LOGF(LogMassRepresentation, Warning, "Invalid handle index %u for MeshInfosView", MeshInfoIndex)
82         Записывает в Representation.CurrentRepresentation значение EMassRepresentationType::None
83         Переходит к следующей итерации — continue;
85       Объявляет — FMassInstancedSkinnedMeshInfo& MeshInfo = MeshInfosView[MeshInfoIndex];
86       Если (FMassLODInstancedSkinnedMeshSignificanceRange* OldRange = MeshInfo.GetLODSignificanceRange(Representation.PrevLODSignificance))
88         Объявляет — const FMassEntityHandle EntityHandle = Context.GetEntity(EntityIt);
89         Если (OldRange)
91           Вызывает OldRange->RemoveInstance(EntityHandle)
94       Записывает в Representation.CurrentRepresentation значение EMassRepresentationType::None
95       Вызывает Representation.SetIsWaitingForActorVisualReadiness(false)
```

<a id="sym-665185"></a>

## UMassStationaryISMSwitcherProcessor::UMassStationaryISMSwitcherProcessor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassStationaryISMSwitcherProcessor.cpp, строка 14 · function

```
UMassStationaryISMSwitcherProcessor::UMassStationaryISMSwitcherProcessor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–21

```
15 Инициализирует — : EntityQuery(*this)
17 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::Representation
18 Вызывает ExecutionOrder.ExecuteAfter.Add(UMassVisualizationProcessor::StaticClass()->GetFName())
19 Записывает в bAutoRegisterWithProcessingPhases значение true
20 Записывает в ExecutionFlags значение static_cast<int32>(EProcessorExecutionFlags::AllNetModes)
```

<a id="sym-665186"></a>

## UMassStationaryISMSwitcherProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassStationaryISMSwitcherProcessor.cpp, строка 23 · function

```
void UMassStationaryISMSwitcherProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 23–34

```
25 Вызывает EntityQuery.AddRequirement<FMassRepresentationLODFragment>(EMassFragmentAccess::ReadOnly)
26 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
27 Вызывает EntityQuery.AddRequirement<FMassRepresentationFragment>(EMassFragmentAccess::ReadWrite)
28 Вызывает EntityQuery.AddConstSharedRequirement<FMassRepresentationParameters>()
29 Вызывает EntityQuery.AddSharedRequirement<FMassRepresentationSubsystemSharedFragment>(EMassFragmentAccess::ReadWrite)
30 Вызывает EntityQuery.AddTagRequirement<FMassStaticRepresentationTag>(EMassFragmentPresence::All)
31 Вызывает EntityQuery.AddTagRequirement<FMassStationaryISMSwitcherProcessorTag>(EMassFragmentPresence::All)
32 Вызывает EntityQuery.AddSubsystemRequirement<UMassSignalSubsystem>(EMassFragmentAccess::ReadWrite)
33 Вызывает EntityQuery.AddSubsystemRequirement<UMassRepresentationSubsystem>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-665187"></a>

## UMassStationaryISMSwitcherProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassStationaryISMSwitcherProcessor.cpp, строка 36 · function

```
void UMassStationaryISMSwitcherProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

Передаёт управление EntityQuery.ForEachEntityChunk с аргументами Context, &UMassStationaryISMSwitcherProcessor::ProcessContext. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает EntityQuery.ForEachEntityChunk(Context, &UMassStationaryISMSwitcherProcessor::ProcessContext)
```

<a id="sym-665188"></a>

## UMassStationaryISMSwitcherProcessor::ProcessContext

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassStationaryISMSwitcherProcessor.cpp, строка 41 · function

```
void UMassStationaryISMSwitcherProcessor::ProcessContext(FMassExecutionContext & Context)
```

AST · строки 41–278

```
43 Объявляет — UMassSignalSubsystem& SignalSubsystem = Context.GetMutableSubsystemChecked<UMassSignalSubsystem>();
45 Объявляет — UMassRepresentationSubsystem* RepresentationSubsystem = Context.GetMutableSharedFragment<FMassRepresentationSubsystemSharedFragment>().RepresentationSubsystem;
46 Вызывает check(RepresentationSubsystem)
47 Объявляет — FMassInstancedStaticMeshInfoArrayView ISMInfosView = RepresentationSubsystem->GetMutableInstancedStaticMeshInfos();
48 Объявляет — FMassInstancedSkinnedMeshInfoArrayView MeshInfosView = RepresentationSubsystem->GetMutableInstancedSkinnedMeshInfos();
50 Объявляет — const TConstArrayView<FMassRepresentationLODFragment> RepresentationLODList = Context.GetFragmentView<FMassRepresentationLODFragment>();
51 Объявляет — const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>();
52 Объявляет — const TArrayView<FMassRepresentationFragment> RepresentationList = Context.GetMutableFragmentView<FMassRepresentationFragment>();
54 Объявляет — const FMassRepresentationParameters& RepresentationParams = Context.GetConstSharedFragment<FMassRepresentationParameters>();
55 Объявляет — const bool bDoKeepActorExtraFrame = UE::Mass::Representation::ShouldKeepActorExtraFrame(RepresentationParams);
57 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
59   Объявляет — const FMassEntityHandle EntityHandle = Context.GetEntity(EntityIt);
60   Объявляет — const FMassRepresentationLODFragment& RepresentationLOD = RepresentationLODList[EntityIt];
61   Объявляет — const FTransformFragment& TransformFragment = TransformList[EntityIt];
62   Объявляет — FMassRepresentationFragment& Representation = RepresentationList[EntityIt];
64   Если (Representation.bIsPendingDestruction)
67     Переходит к следующей итерации — continue;
70   Если (!UE::Mass::Representation::IsValidMeshRepresentation(Representation.PrevRepresentation) && !UE::Mass::Representation::IsValidMeshRepresentation(Representation.CurrentRepresentation))
73     Переходит к следующей итерации — continue;
76   Объявляет — bool bIsStaticMeshInstance = (Representation.PrevRepresentation == EMassRepresentationType::StaticMeshInstance || Representation.CurrentRepresentation == EMassRepresentationType::StaticMeshInstance);
77   Объявляет — bool bIsSkinnedMeshInstance = (Representation.PrevRepresentation == EMassRepresentationType::SkinnedMeshInstance || Representation.CurrentRepresentation == EMassRepresentationType::SkinnedMeshInstance);
79   Если (bIsStaticMeshInstance && !ensureMsgf(Representation.StaticMeshDescHandle.IsValid() && ISMInfosView.IsValidIndex(Representation.StaticMeshDescHandle.ToIndex()) , TEXT("Invalid handle index %u for ISMInfosView"), Representation.StaticMeshDescHandle.ToIndex()))
82     Переходит к следующей итерации — continue;
85   Если (bIsSkinnedMeshInstance && !ensureMsgf(Representation.SkinnedMeshDescHandle.IsValid() && MeshInfosView.IsValidIndex(Representation.SkinnedMeshDescHandle.ToIndex()) , TEXT("Invalid handle index %u for MeshInfosView"), Representation.SkinnedMeshDescHandle.ToIndex()))
88     Переходит к следующей итерации — continue;
91   Если (const bool bSwitchedAwayFromStaticMesh = (Representation.PrevRepresentation == EMassRepresentationType::StaticMeshInstance && Representation.CurrentRepresentation != EMassRepresentationType::StaticMeshInstance))
94     Если (Representation.IsWaitingForActorVisualReadiness())
98       Переходит к следующей итерации — continue;
101     Объявляет — FMassInstancedStaticMeshInfo& ISMInfo = ISMInfosView[Representation.StaticMeshDescHandle.ToIndex()];
105     Вызывает ISMInfo.RemoveInstance(EntityHandle, Representation.PrevLODSignificance)
108     Записывает в Representation.PrevRepresentation значение Representation.CurrentRepresentation
110     Если (Representation.PrevRepresentation != EMassRepresentationType::None && !bIsSkinnedMeshInstance)
112       Вызывает SignalSubsystem.SignalEntity(UE::Mass::Signals::SwitchedToActor, EntityHandle)
115   Иначе
115     Если (const bool bSwitchedAwayFromSkinnedMesh = (Representation.PrevRepresentation == EMassRepresentationType::SkinnedMeshInstance && Representation.CurrentRepresentation != EMassRepresentationType::SkinnedMeshInstance))
118       Если (Representation.IsWaitingForActorVisualReadiness())
120         Переходит к следующей итерации — continue;
123       Объявляет — FMassInstancedSkinnedMeshInfo& MeshInfo = MeshInfosView[Representation.SkinnedMeshDescHandle.ToIndex()];
127       Вызывает MeshInfo.RemoveInstance(EntityHandle, Representation.PrevLODSignificance)
130       Записывает в Representation.PrevRepresentation значение Representation.CurrentRepresentation
132       Если (Representation.PrevRepresentation != EMassRepresentationType::None && !bIsStaticMeshInstance)
134         Вызывает SignalSubsystem.SignalEntity(UE::Mass::Signals::SwitchedToActor, EntityHandle)
137     Иначе
137       Если (const bool bSwitchedToStaticMesh = (Representation.PrevRepresentation != EMassRepresentationType::StaticMeshInstance && Representation.CurrentRepresentation == EMassRepresentationType::StaticMeshInstance))
140         Объявляет — FMassInstancedStaticMeshInfo& ISMInfo = ISMInfosView[Representation.StaticMeshDescHandle.ToIndex()];
142         Объявляет — const FTransform& Transform = TransformFragment.GetTransform();
143         Объявляет — const float LODSignificance = RepresentationLOD.LODSignificance;
145         Если (FMassLODSignificanceRange* NewRange = ISMInfo.GetLODSignificanceRange(RepresentationLOD.LODSignificance))
147           Если (ISMInfo.ShouldUseTransformOffset())
149             Объявляет — const FTransform& TransformOffset = ISMInfo.GetTransformOffset();
150             Объявляет — const FTransform SMTransform = TransformOffset * Transform;
151             Вызывает NewRange->AddInstance(EntityHandle, SMTransform)
153           Иначе
155             Вызывает NewRange->AddInstance(EntityHandle, Transform)
158           Если (ISMInfo.GetDesc().CustomDataFloats.Num() > 0)
160             Вызывает NewRange->AddBatchedCustomDataFloats(ISMInfo.GetDesc().CustomDataFloats, {})
166         Записывает в Representation.PrevLODSignificance значение RepresentationLOD.LODSignificance
172         Если (bDoKeepActorExtraFrame == false)
174           Записывает в Representation.PrevRepresentation значение Representation.CurrentRepresentation
177         Если (!bIsSkinnedMeshInstance)
179           Вызывает SignalSubsystem.SignalEntity(UE::Mass::Signals::SwitchedToISM, EntityHandle)
182       Иначе
182         Если (const bool bSwitchedToSkinnedMesh = (Representation.PrevRepresentation != EMassRepresentationType::SkinnedMeshInstance && Representation.CurrentRepresentation == EMassRepresentationType::SkinnedMeshInstance))
185           Объявляет — FMassInstancedSkinnedMeshInfo& MeshInfo = MeshInfosView[Representation.SkinnedMeshDescHandle.ToIndex()];
187           Объявляет — const FTransform& Transform = TransformFragment.GetTransform();
188           Объявляет — const float LODSignificance = RepresentationLOD.LODSignificance;
190           Если (FMassLODInstancedSkinnedMeshSignificanceRange* NewRange = MeshInfo.GetLODSignificanceRange(RepresentationLOD.LODSignificance))
192             Если (MeshInfo.ShouldUseTransformOffset())
194               Объявляет — const FTransform& TransformOffset = MeshInfo.GetTransformOffset();
195               Объявляет — const FTransform SMTransform = TransformOffset * Transform;
196               Вызывает NewRange->AddInstance(EntityHandle, SMTransform)
198             Иначе
200               Вызывает NewRange->AddInstance(EntityHandle, Transform)
203             Если (MeshInfo.GetDesc().CustomDataFloats.Num() > 0)
205               Вызывает NewRange->AddBatchedCustomDataFloats(MeshInfo.GetDesc().CustomDataFloats, {})
209           Записывает в Representation.PrevLODSignificance значение RepresentationLOD.LODSignificance
215           Если (bDoKeepActorExtraFrame == false)
217             Записывает в Representation.PrevRepresentation значение Representation.CurrentRepresentation
220           Если (bIsStaticMeshInstance)
222             Вызывает SignalSubsystem.SignalEntity(UE::Mass::Signals::SwitchedToISM, EntityHandle)
225         Иначе
225           Если (bIsStaticMeshInstance)
227             Объявляет — FMassInstancedStaticMeshInfo& ISMInfo = ISMInfosView[Representation.StaticMeshDescHandle.ToIndex()];
229             Если (ISMInfo.GetLODSignificanceRangesNum() > 1 && Representation.PrevLODSignificance != RepresentationLOD.LODSignificance)
232               Объявляет — FMassLODSignificanceRange* OldRange = ISMInfo.GetLODSignificanceRange(Representation.PrevLODSignificance);
233               Объявляет — FMassLODSignificanceRange* NewRange = ISMInfo.GetLODSignificanceRange(RepresentationLOD.LODSignificance);
234               Если (OldRange != NewRange)
236                 Если (OldRange)
238                   Вызывает OldRange->RemoveInstance(EntityHandle)
240                 Если (NewRange)
242                   Объявляет — const FTransform& Transform = TransformFragment.GetTransform();
243                   Вызывает NewRange->AddInstance(EntityHandle, Transform)
248               Записывает в Representation.PrevLODSignificance значение RepresentationLOD.LODSignificance
251           Иначе
251             Если (bIsSkinnedMeshInstance)
253               Объявляет — FMassInstancedSkinnedMeshInfo& MeshInfo = MeshInfosView[Representation.SkinnedMeshDescHandle.ToIndex()];
255               Если (MeshInfo.GetLODSignificanceRangesNum() > 1 && Representation.PrevLODSignificance != RepresentationLOD.LODSignificance)
258                 Объявляет — FMassLODInstancedSkinnedMeshSignificanceRange* OldRange = MeshInfo.GetLODSignificanceRange(Representation.PrevLODSignificance);
259                 Объявляет — FMassLODInstancedSkinnedMeshSignificanceRange* NewRange = MeshInfo.GetLODSignificanceRange(RepresentationLOD.LODSignificance);
260                 Если (OldRange != NewRange)
262                   Если (OldRange)
264                     Вызывает OldRange->RemoveInstance(EntityHandle)
266                   Если (NewRange)
268                     Объявляет — const FTransform& Transform = TransformFragment.GetTransform();
269                     Вызывает NewRange->AddInstance(EntityHandle, Transform)
274                 Записывает в Representation.PrevLODSignificance значение RepresentationLOD.LODSignificance
```

<a id="sym-665189"></a>

## UE::Mass::LOD::Private::SetUpStationaryVisualizationTrait

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassStationaryVisualizationTrait.cpp, строка 13 · function

```
void UE::Mass::LOD::Private::SetUpStationaryVisualizationTrait(const UMassEntityTraitBase & Trait,FMassEntityTemplateBuildContext & BuildContext,FStaticMeshInstanceVisualizationDesc & StaticMeshInstanceDesc)
```

AST · строки 13–25

```
15 Объявляет — bool bIssuesFound = false;
16 Перебор — for (FMassStaticMeshInstanceVisualizationMeshDesc& MeshDesc : StaticMeshInstanceDesc.Meshes)
18   Записывает в bIssuesFound значение bIssuesFound || (MeshDesc.Mobility != EComponentMobility::Stationary)
19   Записывает в MeshDesc.Mobility значение EComponentMobility::Stationary
20   Записывает в MeshDesc.bRequiresExternalInstanceIDTracking значение true
22 Вызывает UE_CVLOG_UELOG(bIssuesFound, &Trait, LogMass, Log, TEXT("%s some Meshes' mobility has been set to non-Stationary. These settings will be overridden."), *Trait.GetPathName())
23 Вызывает BuildContext.AddTag<FMassStaticRepresentationTag>()
24 Вызывает BuildContext.AddTag<FMassStationaryISMSwitcherProcessorTag>()
```

<a id="sym-665190"></a>

## UMassStationaryVisualizationTrait::UMassStationaryVisualizationTrait

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassStationaryVisualizationTrait.cpp, строка 31 · function

```
UMassStationaryVisualizationTrait::UMassStationaryVisualizationTrait(const FObjectInitializer & ObjectInitializer)
```

Выполняет присваивание bAllowServerSideVisualization из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–34

```
33 Записывает в bAllowServerSideVisualization значение true
```

<a id="sym-665191"></a>

## UMassStationaryVisualizationTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassStationaryVisualizationTrait.cpp, строка 36 · function

```
void UMassStationaryVisualizationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 36–43

```
38 Вызывает UE::Mass::LOD::Private::SetUpStationaryVisualizationTrait(*this, BuildContext, StaticMeshInstanceDesc)
40 Вызывает Super::BuildTemplate(BuildContext, World)
42 Вызывает BuildContext.RequireTag<FMassCollectLODViewerInfoTag>()
```

<a id="sym-665192"></a>

## UMassStationaryVisualizationTrait::PostEditChangeProperty

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassStationaryVisualizationTrait.cpp, строка 46 · function

```
void UMassStationaryVisualizationTrait::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 46–59

```
48 Объявляет — static const FName StaticMeshInstanceDescName = GET_MEMBER_NAME_CHECKED(UMassStationaryVisualizationTrait, StaticMeshInstanceDesc);
50 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
52 Если (PropertyChangedEvent.MemberProperty && PropertyChangedEvent.MemberProperty->GetFName() == StaticMeshInstanceDescName)
54   Перебор — for (FMassStaticMeshInstanceVisualizationMeshDesc& MeshDesc : StaticMeshInstanceDesc.Meshes)
56     Записывает в MeshDesc.Mobility значение EComponentMobility::Stationary
```

<a id="sym-665193"></a>

## UMassUpdateISMProcessor::UMassUpdateISMProcessor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassUpdateISMProcessor.cpp, строка 15 · function

```
UMassUpdateISMProcessor::UMassUpdateISMProcessor()
```

AST · строки 15–22

```
16 Инициализирует — : EntityQuery(*this)
18 Записывает в ExecutionFlags значение (int32)(EProcessorExecutionFlags::Client | EProcessorExecutionFlags::Standalone)
20 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::Representation)
21 Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-665194"></a>

## UMassUpdateISMProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassUpdateISMProcessor.cpp, строка 24 · function

```
void UMassUpdateISMProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 24–36

```
26 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
27 Вызывает EntityQuery.AddRequirement<FMassRepresentationFragment>(EMassFragmentAccess::ReadWrite)
28 Вызывает EntityQuery.AddRequirement<FMassRepresentationLODFragment>(EMassFragmentAccess::ReadOnly)
29 Вызывает EntityQuery.AddChunkRequirement<FMassVisualizationChunkFragment>(EMassFragmentAccess::ReadWrite)
30 Вызывает EntityQuery.SetChunkFilter(&FMassVisualizationChunkFragment::AreAnyEntitiesVisibleInChunk)
31 Вызывает EntityQuery.AddSharedRequirement<FMassRepresentationSubsystemSharedFragment>(EMassFragmentAccess::ReadWrite)
32 Вызывает EntityQuery.AddSubsystemRequirement<UMassRepresentationSubsystem>(EMassFragmentAccess::ReadWrite)
35 Вызывает EntityQuery.AddTagRequirement<FMassStaticRepresentationTag>(EMassFragmentPresence::None)
```

<a id="sym-665195"></a>

## UMassUpdateISMProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassUpdateISMProcessor.cpp, строка 38 · function

```
void UMassUpdateISMProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 38–69

```
40 Вызывает EntityQuery.ForEachEntityChunk(Context, [](FMassExecutionContext& Context) { UMassRepresentationSubsystem* RepresentationSubsystem = Context.GetSharedFragment<FMassRepresentationSubsystemSharedFragment>().RepresentationSubsystem; check(RepresentationSubsystem); FMassInstancedStaticMeshInfoArrayView ISMInfo = RepresentationSubsystem->GetMutableInstancedStaticMeshInfos(); const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>(); const TArrayView<FMassRepresentationFragment> RepresentationList = Context.GetMutableFragmentView<FMassRepresentationFragment>(); const TConstArrayView<FMassRepresentationLODFragment> RepresentationLODList = Context.GetFragmentView<FMassRepresentationLODFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FTransformFragment& TransformFragment = TransformList[EntityIt]; const FMassRepresentationLODFragment& RepresentationLOD = RepresentationLODList[EntityIt]; FMassRepresentationFragment& Representation = RepresentationList[EntityIt]; if (Representation.CurrentRepresentation == EMassRepresentationType::StaticMeshInstance) { const int32 ISMInfoIndex = Representation.StaticMeshDescHandle.ToIndex(); if (ensureMsgf(ISMInfo.IsValidIndex(ISMInfoIndex), TEXT("Invalid handle index %u for ISMInfosView"), ISMInfoIndex)) { UpdateISMTransform(Context.GetEntity(EntityIt), ISMInfo[ISMInfoIndex], TransformFragment.GetTransform(), Representation.PrevTransform, RepresentationLOD.LODSignificance, Representation.PrevLODSignificance); } Representation.PrevTransform = TransformFragment.GetTransform(); Representation.PrevLODSignificance = RepresentationLOD.LODSignificance; } } })
```

<a id="sym-665196"></a>

## UMassUpdateISMProcessor::Execute::__anon6ea3856d0102

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassUpdateISMProcessor.cpp, строка 41 · function

```
UMassUpdateISMProcessor::Execute::__anon6ea3856d0102(FMassExecutionContext& Context)
```

Лямбда AST · строки 41–68

```
40 Захват лямбды — []
42 Объявляет — UMassRepresentationSubsystem* RepresentationSubsystem = Context.GetSharedFragment<FMassRepresentationSubsystemSharedFragment>().RepresentationSubsystem;
43 Вызывает check(RepresentationSubsystem)
44 Объявляет — FMassInstancedStaticMeshInfoArrayView ISMInfo = RepresentationSubsystem->GetMutableInstancedStaticMeshInfos();
46 Объявляет — const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>();
47 Объявляет — const TArrayView<FMassRepresentationFragment> RepresentationList = Context.GetMutableFragmentView<FMassRepresentationFragment>();
48 Объявляет — const TConstArrayView<FMassRepresentationLODFragment> RepresentationLODList = Context.GetFragmentView<FMassRepresentationLODFragment>();
50 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
52   Объявляет — const FTransformFragment& TransformFragment = TransformList[EntityIt];
53   Объявляет — const FMassRepresentationLODFragment& RepresentationLOD = RepresentationLODList[EntityIt];
54   Объявляет — FMassRepresentationFragment& Representation = RepresentationList[EntityIt];
56   Если (Representation.CurrentRepresentation == EMassRepresentationType::StaticMeshInstance)
58     Объявляет — const int32 ISMInfoIndex = Representation.StaticMeshDescHandle.ToIndex();
59     Если (ensureMsgf(ISMInfo.IsValidIndex(ISMInfoIndex), TEXT("Invalid handle index %u for ISMInfosView"), ISMInfoIndex))
61       Вызывает UpdateISMTransform(Context.GetEntity(EntityIt), ISMInfo[ISMInfoIndex], TransformFragment.GetTransform(), Representation.PrevTransform, RepresentationLOD.LODSignificance, Representation.PrevLODSignificance)
64     Записывает в Representation.PrevTransform значение TransformFragment.GetTransform()
65     Записывает в Representation.PrevLODSignificance значение RepresentationLOD.LODSignificance
```

<a id="sym-665197"></a>

## UMassUpdateISMProcessor::UpdateISMTransform

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassUpdateISMProcessor.cpp, строка 71 · function

```
void UMassUpdateISMProcessor::UpdateISMTransform(FMassEntityHandle EntityHandle,FMassInstancedStaticMeshInfo & ISMInfo,const FTransform & Transform,const FTransform & PrevTransform,const float LODSignificance,const float PrevLODSignificance)
```

AST · строки 71–85

```
73 Если (ISMInfo.ShouldUseTransformOffset())
75   Объявляет — const FTransform& TransformOffset = ISMInfo.GetTransformOffset();
76   Объявляет — const FTransform SMTransform = TransformOffset * Transform;
77   Объявляет — const FTransform SMPrevTransform = TransformOffset * PrevTransform;
79   Вызывает ISMInfo.AddBatchedTransform(EntityHandle, SMTransform, SMPrevTransform, LODSignificance, PrevLODSignificance)
81 Иначе
83   Вызывает ISMInfo.AddBatchedTransform(EntityHandle, Transform, PrevTransform, LODSignificance, PrevLODSignificance)
```

<a id="sym-665198"></a>

## UMassUpdateInstancedSkinnedMeshProcessor::UMassUpdateInstancedSkinnedMeshProcessor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassUpdateSkinnedMeshProcessor.cpp, строка 16 · function

```
UMassUpdateInstancedSkinnedMeshProcessor::UMassUpdateInstancedSkinnedMeshProcessor()
```

AST · строки 16–24

```
17 Инициализирует — : EntityQuery(*this)
19 Записывает в ExecutionFlags значение (int32)(EProcessorExecutionFlags::Client | EProcessorExecutionFlags::Standalone)
21 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::Representation
22 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::VisualizationProcessing)
23 Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-665199"></a>

## UMassUpdateInstancedSkinnedMeshProcessor::UpdateMeshTransform

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassUpdateSkinnedMeshProcessor.cpp, строка 26 · function

```
void UMassUpdateInstancedSkinnedMeshProcessor::UpdateMeshTransform(FMassEntityHandle EntityHandle,FMassInstancedSkinnedMeshInfo & MeshInfo,const FTransform & Transform,const FTransform & PrevTransform,const float LODSignificance,const float PrevLODSignificance)
```

AST · строки 26–40

```
28 Если (MeshInfo.ShouldUseTransformOffset())
30   Объявляет — const FTransform& TransformOffset = MeshInfo.GetTransformOffset();
31   Объявляет — const FTransform SMTransform = TransformOffset * Transform;
32   Объявляет — const FTransform SMPrevTransform = TransformOffset * PrevTransform;
34   Вызывает MeshInfo.AddBatchedTransform(EntityHandle, SMTransform, SMPrevTransform, LODSignificance, PrevLODSignificance)
36 Иначе
38   Вызывает MeshInfo.AddBatchedTransform(EntityHandle, Transform, PrevTransform, LODSignificance, PrevLODSignificance)
```

<a id="sym-665200"></a>

## UMassUpdateInstancedSkinnedMeshProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassUpdateSkinnedMeshProcessor.cpp, строка 42 · function

```
void UMassUpdateInstancedSkinnedMeshProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 42–54

```
44 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
45 Вызывает EntityQuery.AddRequirement<FMassRepresentationFragment>(EMassFragmentAccess::ReadWrite)
46 Вызывает EntityQuery.AddRequirement<FMassRepresentationLODFragment>(EMassFragmentAccess::ReadOnly)
47 Вызывает EntityQuery.AddChunkRequirement<FMassVisualizationChunkFragment>(EMassFragmentAccess::ReadWrite)
48 Вызывает EntityQuery.SetChunkFilter(&FMassVisualizationChunkFragment::AreAnyEntitiesVisibleInChunk)
49 Вызывает EntityQuery.AddSharedRequirement<FMassRepresentationSubsystemSharedFragment>(EMassFragmentAccess::ReadWrite)
50 Вызывает EntityQuery.AddSubsystemRequirement<UMassRepresentationSubsystem>(EMassFragmentAccess::ReadWrite)
53 Вызывает EntityQuery.AddTagRequirement<FMassStaticRepresentationTag>(EMassFragmentPresence::None)
```

<a id="sym-665201"></a>

## UMassUpdateInstancedSkinnedMeshProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassUpdateSkinnedMeshProcessor.cpp, строка 56 · function

```
void UMassUpdateInstancedSkinnedMeshProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 56–89

```
58 Вызывает EntityQuery.ForEachEntityChunk(Context, [](FMassExecutionContext& Context) { UMassRepresentationSubsystem* RepresentationSubsystem = Context.GetSharedFragment<FMassRepresentationSubsystemSharedFragment>().RepresentationSubsystem; check(RepresentationSubsystem); FMassInstancedSkinnedMeshInfoArrayView SkinnedMeshInfos = RepresentationSubsystem->GetMutableInstancedSkinnedMeshInfos(); const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>(); const TArrayView<FMassRepresentationFragment> RepresentationList = Context.GetMutableFragmentView<FMassRepresentationFragment>(); const TConstArrayView<FMassRepresentationLODFragment> RepresentationLODList = Context.GetFragmentView<FMassRepresentationLODFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FTransformFragment& TransformFragment = TransformList[EntityIt]; const FMassRepresentationLODFragment& RepresentationLOD = RepresentationLODList[EntityIt]; FMassRepresentationFragment& Representation = RepresentationList[EntityIt]; if (Representation.CurrentRepresentation == EMassRepresentationType::SkinnedMeshInstance) { const int32 SkinnedMeshInfoIndex = Representation.SkinnedMeshDescHandle.ToIndex(); if (ensureMsgf(SkinnedMeshInfos.IsValidIndex(SkinnedMeshInfoIndex), TEXT("Invalid handle index %u for MeshInfos View"), SkinnedMeshInfoIndex)) { UpdateMeshTransform(Context.GetEntity(EntityIt), SkinnedMeshInfos[SkinnedMeshInfoIndex], TransformFragment.GetTransform(), Representation.PrevTransform, RepresentationLOD.LODSignificance, Representation.PrevLODSignificance); } Representation.PrevTransform = TransformFragment.GetTransform(); Representation.PrevLODSignificance = RepresentationLOD.LODSignificance; } } })
```

<a id="sym-665202"></a>

## UMassUpdateInstancedSkinnedMeshProcessor::Execute::__anon8e4072bd0102

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassUpdateSkinnedMeshProcessor.cpp, строка 59 · function

```
UMassUpdateInstancedSkinnedMeshProcessor::Execute::__anon8e4072bd0102(FMassExecutionContext& Context)
```

Лямбда AST · строки 59–88

```
58 Захват лямбды — []
60 Объявляет — UMassRepresentationSubsystem* RepresentationSubsystem = Context.GetSharedFragment<FMassRepresentationSubsystemSharedFragment>().RepresentationSubsystem;
61 Вызывает check(RepresentationSubsystem)
63 Объявляет — FMassInstancedSkinnedMeshInfoArrayView SkinnedMeshInfos = RepresentationSubsystem->GetMutableInstancedSkinnedMeshInfos();
65 Объявляет — const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>();
66 Объявляет — const TArrayView<FMassRepresentationFragment> RepresentationList = Context.GetMutableFragmentView<FMassRepresentationFragment>();
67 Объявляет — const TConstArrayView<FMassRepresentationLODFragment> RepresentationLODList = Context.GetFragmentView<FMassRepresentationLODFragment>();
69 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
71   Объявляет — const FTransformFragment& TransformFragment = TransformList[EntityIt];
72   Объявляет — const FMassRepresentationLODFragment& RepresentationLOD = RepresentationLODList[EntityIt];
74   Объявляет — FMassRepresentationFragment& Representation = RepresentationList[EntityIt];
76   Если (Representation.CurrentRepresentation == EMassRepresentationType::SkinnedMeshInstance)
78     Объявляет — const int32 SkinnedMeshInfoIndex = Representation.SkinnedMeshDescHandle.ToIndex();
79     Если (ensureMsgf(SkinnedMeshInfos.IsValidIndex(SkinnedMeshInfoIndex), TEXT("Invalid handle index %u for MeshInfos View"), SkinnedMeshInfoIndex))
81       Вызывает UpdateMeshTransform(Context.GetEntity(EntityIt), SkinnedMeshInfos[SkinnedMeshInfoIndex], TransformFragment.GetTransform(), Representation.PrevTransform, RepresentationLOD.LODSignificance, Representation.PrevLODSignificance)
84     Записывает в Representation.PrevTransform значение TransformFragment.GetTransform()
85     Записывает в Representation.PrevLODSignificance значение RepresentationLOD.LODSignificance
```

<a id="sym-665203"></a>

## UMassVisualizationComponent::PostInitProperties

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 40 · function

```
void UMassVisualizationComponent::PostInitProperties()
```

AST · строки 40–47

```
42 Вызывает Super::PostInitProperties()
43 Если (HasAnyFlags(RF_ClassDefaultObject) == false && GetOuter())
45   Вызывает ensureMsgf(GetOuter()->GetClass()->IsChildOf(AMassVisualizer::StaticClass()), TEXT("UMassVisualizationComponent should only be added to AMassVisualizer-like instances"))
```

<a id="sym-665204"></a>

## UMassVisualizationComponent::AddInstancedStaticMeshInfo

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 49 · function

```
FStaticMeshInstanceVisualizationDescHandle UMassVisualizationComponent::AddInstancedStaticMeshInfo(const FStaticMeshInstanceVisualizationDesc & Desc)
```

AST · строки 49–64

```
51 Объявляет — FStaticMeshInstanceVisualizationDescHandle Handle;
52 Если (InstancedStaticMeshInfosFreeIndices.Num() > 0)
54   Записывает в Handle значение InstancedStaticMeshInfosFreeIndices.Pop(EAllowShrinking::No)
55   Операция — new(&InstancedStaticMeshInfos[Handle.ToIndex()]) FMassInstancedStaticMeshInfo(Desc)
57 Иначе
59   Объявляет — int32 AddedInfoIndex = InstancedStaticMeshInfos.Emplace(Desc);
60   Записывает в Handle значение FStaticMeshInstanceVisualizationDescHandle(AddedInfoIndex)
63 Возвращает Handle
```

<a id="sym-665205"></a>

## UMassVisualizationComponent::FindOrAddVisualDesc

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 66 · function

```
FStaticMeshInstanceVisualizationDescHandle UMassVisualizationComponent::FindOrAddVisualDesc(const FStaticMeshInstanceVisualizationDesc & Desc)
```

AST · строки 66–102

```
68 Вызывает UE_MT_SCOPED_WRITE_ACCESS(InstancedStaticMeshInfosDetector)
71 Объявляет — FStaticMeshInstanceVisualizationDescHandle VisualDescHandle(InstancedStaticMeshInfos.IndexOfByPredicate([&Desc](const FMassInstancedStaticMeshInfo& Info) { return Info.GetDesc() == Desc; }));
72 Если (!VisualDescHandle.IsValid())
74   Если (Desc.IsValid())
76     Перебор — for (const FMassStaticMeshInstanceVisualizationMeshDesc& MeshDesc : Desc.Meshes)
78       Если (MeshDesc.Mesh && MeshDesc.ISMComponentClass)
85         Вызывает MeshDescToISMCMap.FindOrAdd(GetTypeHash(MeshDesc), FISMCSharedDataKey())
89     Записывает в VisualDescHandle значение AddInstancedStaticMeshInfo(Desc)
90     Вызывает check(VisualDescHandle.IsValid())
93     Вызывает InstancedSMComponentsRequiringConstructing.Add(VisualDescHandle)
95   Иначе
97     Вызывает UE_LOGF(LogMassRepresentation, Warning, "%s: invalid FStaticMeshInstanceVisualizationDesc passed in. Check the contained meshes.", __FUNCTION__)
101 Возвращает VisualDescHandle
```

<a id="sym-665206"></a>

## UMassVisualizationComponent::FindOrAddVisualDesc::__anon1c077d860102

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 71 · function

```
UMassVisualizationComponent::FindOrAddVisualDesc::__anon1c077d860102(const FMassInstancedStaticMeshInfo& Info)
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — [&Desc]
71 Возвращает Info.GetDesc() == Desc
```

<a id="sym-665207"></a>

## UMassVisualizationComponent::AddVisualDescWithISMComponent

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 104 · function

```
FStaticMeshInstanceVisualizationDescHandle UMassVisualizationComponent::AddVisualDescWithISMComponent(const FStaticMeshInstanceVisualizationDesc & Desc,UInstancedStaticMeshComponent & ISMComponent)
```

AST · строки 104–108

```
106 Объявляет — TObjectPtr<UInstancedStaticMeshComponent> AsObjectPtr = &ISMComponent;
107 Возвращает AddVisualDescWithISMComponents(Desc, MakeArrayView(&AsObjectPtr, 1))
```

<a id="sym-665208"></a>

## UMassVisualizationComponent::AddVisualDescWithISMComponents

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 110 · function

```
FStaticMeshInstanceVisualizationDescHandle UMassVisualizationComponent::AddVisualDescWithISMComponents(const FStaticMeshInstanceVisualizationDesc & Desc,TArrayView<TObjectPtr<UInstancedStaticMeshComponent>> ISMComponents)
```

AST · строки 110–155

```
112 Вызывает check(Desc.Meshes.Num() == ISMComponents.Num())
114 Вызывает UE_MT_SCOPED_WRITE_ACCESS(InstancedStaticMeshInfosDetector)
118 Объявляет — FStaticMeshInstanceVisualizationDescHandle VisualHandle;
119 Объявляет — TArray<UInstancedStaticMeshComponent*> ISMComponentsUsed;
120 Цикл — for (int32 EntryIndex = 0; EntryIndex < Desc.Meshes.Num(); ++EntryIndex)
122   Объявляет — const FMassStaticMeshInstanceVisualizationMeshDesc& MeshDesc = Desc.Meshes[EntryIndex];
123   Если (MeshDesc.Mesh == nullptr || ISMComponents[EntryIndex] == nullptr)
126     Вызывает UE_VLOG_UELOG(this, LogMassRepresentation, Error, TEXT("Empty mesh at index %d while registering FStaticMeshInstanceVisualizationDesc instance"), EntryIndex)
127     Переходит к следующей итерации — continue;
131   Если (!VisualHandle.IsValid())
133     Записывает в VisualHandle значение AddInstancedStaticMeshInfo(Desc)
134     Вызывает check(VisualHandle.IsValid())
139   Объявляет — FMassISMCSharedData& NewData = ISMCSharedData.FindOrAdd(ISMComponents[EntryIndex], FMassISMCSharedData(ISMComponents[EntryIndex], /*bInRequiresExternalInstanceIDTracking=*/true, /*InTransformOffset=*/MeshDesc.LocalTransform));
142   Вызывает InstancedStaticMeshInfos[VisualHandle.ToIndex()].AddISMComponent(NewData)
144   Вызывает ISMComponentMap.Add(ISMComponents[EntryIndex], VisualHandle)
146   Вызывает ISMComponentsUsed.Add(ISMComponents[EntryIndex])
149 Если (VisualHandle.IsValid())
151   Вызывает BuildLODSignificanceForInfo(InstancedStaticMeshInfos[VisualHandle.ToIndex()], ISMComponentsUsed)
154 Возвращает VisualHandle
```

<a id="sym-665209"></a>

## UMassVisualizationComponent::GetISMCSharedDataForDescriptionIndex

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 157 · function

```
const FMassISMCSharedData * UMassVisualizationComponent::GetISMCSharedDataForDescriptionIndex(const int32 DescriptionIndex) const
```

Возвращает результат ISMCSharedData.GetDataForIndex с аргументами DescriptionIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает ISMCSharedData.GetDataForIndex(DescriptionIndex)
```

<a id="sym-665210"></a>

## UMassVisualizationComponent::GetISMCSharedDataForInstancedStaticMesh

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 162 · function

```
const FMassISMCSharedData * UMassVisualizationComponent::GetISMCSharedDataForInstancedStaticMesh(const UInstancedStaticMeshComponent * ISMC) const
```

Возвращает результат ISMCSharedData.GetDataForKey с аргументами ISMC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает ISMCSharedData.GetDataForKey(ISMC)
```

<a id="sym-665211"></a>

## UMassVisualizationComponent::RemoveVisualDesc

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 167 · function

```
void UMassVisualizationComponent::RemoveVisualDesc(const FStaticMeshInstanceVisualizationDescHandle VisualizationHandle)
```

AST · строки 167–190

```
169 Вызывает UE_MT_SCOPED_WRITE_ACCESS(InstancedStaticMeshInfosDetector)
171 Если (ensure(InstancedStaticMeshInfos.IsValidIndex(VisualizationHandle.ToIndex())) && ensureMsgf(InstancedStaticMeshInfos[VisualizationHandle.ToIndex()].IsValid(), TEXT("Trying to remove visualization data that has already been cleaned")))
174   Перебор — for (TObjectPtr<UInstancedStaticMeshComponent>& ISMComponent : InstancedStaticMeshInfos[VisualizationHandle.ToIndex()].InstancedStaticMeshComponents)
176     Объявляет — const bool bValidKey = ISMComponentMap.Contains(ISMComponent);
177     Вызывает checkf(bValidKey, TEXT("Failed to find ISMC in ISMComponentMap, path: %s"), *ISMComponent.GetPathName())
178     Если (bValidKey)
180       Объявляет — const FStaticMeshInstanceVisualizationDescHandle StoredVisualizationDescHandle = ISMComponentMap.FindAndRemoveChecked(ISMComponent);
181       Вызывает ensure(StoredVisualizationDescHandle == VisualizationHandle)
184     Вызывает ISMCSharedData.Remove(ISMComponent)
187   Вызывает InstancedStaticMeshInfos[VisualizationHandle.ToIndex()].Reset()
188   Вызывает InstancedStaticMeshInfosFreeIndices.Add(VisualizationHandle)
```

<a id="sym-665212"></a>

## UMassVisualizationComponent::ConstructStaticMeshComponents

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 192 · function

```
void UMassVisualizationComponent::ConstructStaticMeshComponents()
```

AST · строки 192–290

```
194 Объявляет — AActor* ActorOwner = GetOwner();
195 Вызывает check(ActorOwner)
197 Объявляет — TArray<UInstancedStaticMeshComponent*> TransientISMCs;
199 Вызывает UE_MT_SCOPED_WRITE_ACCESS(InstancedStaticMeshInfosDetector)
200 Перебор — for (const FStaticMeshInstanceVisualizationDescHandle VisualDescHandle : InstancedSMComponentsRequiringConstructing)
202   Если (!ensureMsgf(InstancedStaticMeshInfos.IsValidIndex(VisualDescHandle.ToIndex()) , TEXT("InstancedStaticMeshInfos (size: %d) is never expected to shrink, so VisualDescHandle (value: %u) being invalid indicates it was wrong from the start.") , InstancedStaticMeshInfos.Num(), VisualDescHandle.ToIndex()))
206     Переходит к следующей итерации — continue;
209   Объявляет — FMassInstancedStaticMeshInfo& Info = InstancedStaticMeshInfos[VisualDescHandle.ToIndex()];
212   Если (!Info.InstancedStaticMeshComponents.IsEmpty())
214     Переходит к следующей итерации — continue;
218   Если (Info.Desc.Meshes.Num() == 0)
220     Вызывает UE_LOGF(LogMassRepresentation, Error, "No associated meshes for this instanced static mesh type")
221     Переходит к следующей итерации — continue;
224   Вызывает TransientISMCs.Reset()
225   Перебор — for (const FMassStaticMeshInstanceVisualizationMeshDesc& MeshDesc : Info.Desc.Meshes)
232     Объявляет — FISMCSharedDataKey& ISMCKey = MeshDescToISMCMap.FindChecked(GetTypeHash(MeshDesc));
233     Объявляет — FMassISMCSharedData* SharedData = ISMCSharedData.Find(ISMCKey);
234     Объявляет — UInstancedStaticMeshComponent* ISMC = SharedData ? SharedData->GetMutableISMComponent() : nullptr;
236     Если (ISMC == nullptr)
238       Записывает в ISMC значение NewObject<UInstancedStaticMeshComponent>(ActorOwner, MeshDesc.ISMComponentClass)
239       Вызывает CA_ASSUME(ISMC)
240       Вызывает REDIRECT_OBJECT_TO_VLOG(ISMC, this)
245       Записывает в ISMCKey значение ISMC
247       Вызывает ISMC->SetStaticMesh(MeshDesc.Mesh)
248       Цикл — for (int32 ElementIndex = 0; ElementIndex < MeshDesc.MaterialOverrides.Num(); ++ElementIndex)
250         Если (UMaterialInterface* MaterialOverride = MeshDesc.MaterialOverrides[ElementIndex])
252           Вызывает ISMC->SetMaterial(ElementIndex, MaterialOverride)
255       Вызывает ISMC->SetCullDistances(0, 1000000)
256       Вызывает ISMC->SetupAttachment(ActorOwner->GetRootComponent())
257       Вызывает ISMC->SetCanEverAffectNavigation(false)
258       Вызывает ISMC->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
259       Вызывает ISMC->SetCastShadow(MeshDesc.bCastShadows)
260       Записывает в ISMC->Mobility значение MeshDesc.Mobility
261       Вызывает ISMC->SetReceivesDecals(false)
262       Вызывает ISMC->RegisterComponent()
264       Если (SharedData == nullptr)
266         Записывает в SharedData значение &ISMCSharedData.Add(ISMC, FMassISMCSharedData(ISMC, MeshDesc.bRequiresExternalInstanceIDTracking, MeshDesc.LocalTransform))
268       Иначе
270         Вызывает SharedData->SetISMComponent(*ISMC)
273       Вызывает ensureMsgf(ISMComponentMap.Find(ISMC) == nullptr, TEXT("We've just created the ISMC that's being used here, so this check failing indicates hash-clash."))
274       Вызывает ISMComponentMap.Add(ISMC, VisualDescHandle)
277     Вызывает TransientISMCs.Add(ISMC)
279     Вызывает check(SharedData)
280     Вызывает Info.AddISMComponent(*SharedData)
284   Если (TransientISMCs.Num())
286     Вызывает check(Info.LODSignificanceRanges.Num() == 0)
287     Вызывает BuildLODSignificanceForInfo(Info, TransientISMCs)
```

<a id="sym-665213"></a>

## UMassVisualizationComponent::BuildLODSignificanceForInfo

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 292 · function

```
void UMassVisualizationComponent::BuildLODSignificanceForInfo(FMassInstancedStaticMeshInfo & Info,TConstArrayView<UInstancedStaticMeshComponent * > StaticMeshRefKeys)
```

AST · строки 292–341

```
294 Объявляет — TArray<float> AllLODSignificances;
295 Объявляет — auto UniqueInsertOrdered = [&AllLODSignificances](const float Significance) { int i = 0; for (; i < AllLODSignificances.Num(); ++i) { // I did not use epsilon check here on purpose, because it will make it hard later meshes inside. if (Significance == AllLODSignificances[i]) { return; } if (AllLODSignificances[i] > Significance) { break; } } AllLODSignificances.Insert(Significance, i); };
312 Перебор — for (const FMassStaticMeshInstanceVisualizationMeshDesc& MeshDesc : Info.Desc.Meshes)
314   Вызывает UniqueInsertOrdered(MeshDesc.MinLODSignificance)
315   Вызывает UniqueInsertOrdered(MeshDesc.MaxLODSignificance)
318 Если (AllLODSignificances.Num() > 1)
320   Вызывает Info.LODSignificanceRanges.SetNum(AllLODSignificances.Num() - 1)
321   Цикл — for (int RangeIndex = 0; RangeIndex < Info.LODSignificanceRanges.Num(); ++RangeIndex)
323     Объявляет — FMassLODSignificanceRange& Range = Info.LODSignificanceRanges[RangeIndex];
324     Записывает в Range.MinSignificance значение AllLODSignificances[RangeIndex]
325     Записывает в Range.MaxSignificance значение AllLODSignificances[RangeIndex + 1]
326     Записывает в Range.ISMCSharedDataPtr значение &ISMCSharedData
328     Цикл — for (int MeshIndex = 0; MeshIndex < Info.Desc.Meshes.Num(); ++MeshIndex)
330       Объявляет — const FMassStaticMeshInstanceVisualizationMeshDesc& MeshDesc = Info.Desc.Meshes[MeshIndex];
331       Объявляет — const bool bAddMeshInRange = (Range.MinSignificance >= MeshDesc.MinLODSignificance && Range.MinSignificance < MeshDesc.MaxLODSignificance);
332       Если (bAddMeshInRange)
334         Вызывает checkf(StaticMeshRefKeys.IsValidIndex(MeshIndex) && StaticMeshRefKeys[MeshIndex] , TEXT("We don't expect receiving null ISMCs at this point"))
336         Вызывает Range.StaticMeshRefs.Add(StaticMeshRefKeys[MeshIndex])
```

<a id="sym-665214"></a>

## UMassVisualizationComponent::BuildLODSignificanceForInfo::__anon1c077d860202

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 296 · function

```
UMassVisualizationComponent::BuildLODSignificanceForInfo::__anon1c077d860202(const float Significance)
```

Лямбда AST · строки 296–311

```
295 Захват лямбды — [&AllLODSignificances]
297 Объявляет — int i = 0;
298 Цикл — for (; i < AllLODSignificances.Num(); ++i)
301   Если (Significance == AllLODSignificances[i])
303     Завершает вызов без значения
305   Если (AllLODSignificances[i] > Significance)
307     Выходит из ближайшего цикла или switch — break;
310 Вызывает AllLODSignificances.Insert(Significance, i)
```

<a id="sym-665215"></a>

## UMassVisualizationComponent::ClearAllVisualInstances

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 343 · function

```
void UMassVisualizationComponent::ClearAllVisualInstances()
```

AST · строки 343–378

```
345 Вызывает UE_MT_SCOPED_WRITE_ACCESS(InstancedStaticMeshInfosDetector)
347 Цикл — for (int32 SharedDataIndex = 0; SharedDataIndex < ISMCSharedData.Num(); ++SharedDataIndex)
349   Если (UInstancedStaticMeshComponent* InstancedStaticMeshComponent = ISMCSharedData.GetAtIndex(SharedDataIndex).GetMutableISMComponent())
351     Вызывает InstancedStaticMeshComponent->ClearInstances()
352     Вызывает InstancedStaticMeshComponent->DestroyComponent()
356 Вызывает MeshDescToISMCMap.Reset()
357 Вызывает ISMCSharedData.Reset()
358 Вызывает InstancedSMComponentsRequiringConstructing.Reset()
359 Вызывает InstancedStaticMeshInfos.Reset()
361 Вызывает UE_MT_SCOPED_WRITE_ACCESS(InstancedSkinnedMeshInfosDetector)
363 Цикл — for (int32 SharedDataIndex = 0; SharedDataIndex < InstancedSkinnedMeshComponentSharedData.Num(); ++SharedDataIndex)
365   Если (UInstancedSkinnedMeshComponent* InstancedSkinnedMeshComponent = InstancedSkinnedMeshComponentSharedData.GetAtIndex(SharedDataIndex).GetMutableInstancedSkinnedMeshComponent())
367     Вызывает InstancedSkinnedMeshComponent->ClearInstances()
368     Вызывает InstancedSkinnedMeshComponent->DestroyComponent()
372 Вызывает InstancedSkinnedMeshComponentMap.Reset()
373 Вызывает MeshDescToInstancedSkinnedMeshComponentMap.Reset()
374 Вызывает InstancedSkinnedMeshComponentSharedData.Reset()
375 Вызывает InstancedSkinnedMeshComponentsRequiringConstructing.Reset()
376 Вызывает InstancedSkinnedMeshInfos.Reset()
377 Вызывает InstancedSkinnedMeshInfosFreeIndices.Reset()
```

<a id="sym-665216"></a>

## UMassVisualizationComponent::DirtyVisuals

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 380 · function

```
void UMassVisualizationComponent::DirtyVisuals()
```

AST · строки 380–399

```
382 Вызывает UE_MT_SCOPED_WRITE_ACCESS(InstancedStaticMeshInfosDetector)
383 Перебор — for (FMassInstancedStaticMeshInfo& Info : InstancedStaticMeshInfos)
385   Перебор — for (UInstancedStaticMeshComponent* InstancedStaticMeshComponent : Info.InstancedStaticMeshComponents)
387     Вызывает InstancedStaticMeshComponent->MarkRenderStateDirty()
391 Вызывает UE_MT_SCOPED_WRITE_ACCESS(InstancedSkinnedMeshInfosDetector)
392 Перебор — for (FMassInstancedSkinnedMeshInfo& Info : InstancedSkinnedMeshInfos)
394   Перебор — for (UInstancedSkinnedMeshComponent* InstancedSkinnedMeshComponent : Info.InstancedSkinnedMeshComponents)
396     Вызывает InstancedSkinnedMeshComponent->MarkRenderStateDirty()
```

<a id="sym-665217"></a>

## UMassVisualizationComponent::BeginVisualChanges

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 401 · function

```
void UMassVisualizationComponent::BeginVisualChanges()
```

AST с фрагментами · строки 401–418

```
403 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("MassVisualizationComponent BeginVisualChanges")
406 Если (InstancedSMComponentsRequiringConstructing.Num())
408   Вызывает ConstructStaticMeshComponents()
409   Вызывает InstancedSMComponentsRequiringConstructing.Reset()
413 Если (InstancedSkinnedMeshComponentsRequiringConstructing.Num())
415   Вызывает ConstructSkinnedMeshComponents()
416   Вызывает InstancedSkinnedMeshComponentsRequiringConstructing.Reset()
```

<a id="sym-665218"></a>

## UMassVisualizationComponent::HandleChangesWithExternalIDTracking

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 420 · function

```
void UMassVisualizationComponent::HandleChangesWithExternalIDTracking(UInstancedStaticMeshComponent & ISMComponent,FMassISMCSharedData & SharedData)
```

AST · строки 420–497

```
422 Если (SharedData.HasUpdatesToApply() == false)
426   Завершает вызов без значения
429 Вызывает SCOPE_CYCLE_COUNTER(STAT_Mass_VisualizationComponent_HandleChangesWithExternalIDTracking)
433 Вызывает ProcessRemoves(ISMComponent, SharedData, /*bUpdateNavigation=*/false)
436 Объявляет — TArray<FMassEntityHandle>& EntityHandles = SharedData.UpdateInstanceIds;
437 Если (!EntityHandles.IsEmpty())
439   Вызывает INC_DWORD_STAT_BY(STAT_Mass_VisualizationComponent_InstancesAddedNum, EntityHandles.Num())
441   Объявляет — FMassISMCSharedData::FEntityToPrimitiveIdMap& SharedIdMap = SharedData.GetMutableEntityPrimitiveToIdMap();
442   Объявляет — TArray<Experimental::FHashElementId> ElementIds;
443   Вызывает ElementIds.SetNumUninitialized(EntityHandles.Num())
445   Цикл — for (int32 IDIndex = EntityHandles.Num() - 1; IDIndex >= 0; --IDIndex)
447     Объявляет — bool bWasAlreadyInMap = false;
448     Объявляет — Experimental::FHashElementId ElementId = SharedIdMap.FindOrAddId(EntityHandles[IDIndex], FPrimitiveInstanceId{INDEX_NONE}, bWasAlreadyInMap);
450     Если (bWasAlreadyInMap)
452       Вызывает SharedData.RemoveUpdatedInstanceIdsAtSwap(IDIndex)
453       Вызывает ElementIds.RemoveAtSwap(IDIndex)
455     Иначе
457       Записывает в ElementIds[IDIndex] значение ElementId
462   Если (!EntityHandles.IsEmpty())
464     Вызывает check(ElementIds.Num() == EntityHandles.Num())
466     Объявляет — const TArray<FTransform>& InstanceTransforms = SharedData.GetStaticMeshInstanceTransformsArray();
467     Объявляет — TConstArrayView<float> CustomFloatData = SharedData.GetStaticMeshInstanceCustomFloats();
468     Объявляет — const int32 NumCustomDataFloatsPerInstance = CustomFloatData.Num() / EntityHandles.Num();
472     Объявляет — const int32 StartingCount = ISMComponent.GetNumInstances();
473     Объявляет — const bool bInitiallyEmpty = (StartingCount == 0);
474     Вызывает ensure(bInitiallyEmpty || ISMComponent.NumCustomDataFloats == NumCustomDataFloatsPerInstance)
475     Если (bInitiallyEmpty && NumCustomDataFloatsPerInstance > 0 && ISMComponent.Mobility != EComponentMobility::Static)
477       Вызывает ISMComponent.SetNumCustomDataFloats(NumCustomDataFloatsPerInstance)
480     Вызывает check(EntityHandles.Num() == InstanceTransforms.Num())
481     Объявляет — TArray<FPrimitiveInstanceId> NewIds = ISMComponent.AddInstancesById(InstanceTransforms, /*bWorldSpace=*/true, /*bUpdateNavigation =*/bInitiallyEmpty);
482     Вызывает check(EntityHandles.Num() == NewIds.Num())
483     Объявляет — int32 EntityHandleToUpdateIndex = StartingCount;
484     Цикл — for (int32 EntityHandleIndex = 0; EntityHandleIndex < EntityHandles.Num(); ++EntityHandleIndex, ++EntityHandleToUpdateIndex)
486       Записывает в SharedIdMap.GetByElementId(ElementIds[EntityHandleIndex]).Value значение NewIds[EntityHandleIndex]
489     Вызывает ISMComponent.SetCustomData(StartingCount, StartingCount + EntityHandles.Num() - 1, CustomFloatData)
493 Если (bNavigationRelevant && ISMComponent.GetInstanceCount() == 0)
495   Вызывает FNavigationSystem::UnregisterComponent(ISMComponent)
```

<a id="sym-665219"></a>

## UMassVisualizationComponent::ProcessRemoves

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 500 · function

```
void UMassVisualizationComponent::ProcessRemoves(UInstancedStaticMeshComponent & ISMComponent,FMassISMCSharedData & SharedData,const bool bUpdateNavigation)
```

AST · строки 500–527

```
502 Если (!SharedData.GetRemoveInstanceIds().IsEmpty())
504   Объявляет — FMassISMCSharedData::FEntityToPrimitiveIdMap& SharedIdMap = SharedData.GetMutableEntityPrimitiveToIdMap();
505   Вызывает INC_DWORD_STAT_BY(STAT_Mass_VisualizationComponent_InstancesRemovedNum, SharedData.GetRemoveInstanceIds().Num())
507   Объявляет — TConstArrayView<FMassEntityHandle> EntityHandles = SharedData.GetRemoveInstanceIds();
509   Объявляет — TArray<FPrimitiveInstanceId> ISMInstanceIds;
510   Вызывает ISMInstanceIds.Reserve(EntityHandles.Num())
513   Перебор — for (const FMassEntityHandle MassInstanceId : EntityHandles)
515     Объявляет — Experimental::FHashElementId ElementId = SharedIdMap.FindId(MassInstanceId);
516     Если (ElementId.IsValid())
518       Объявляет — FPrimitiveInstanceId InstanceId = SharedIdMap.GetByElementId(ElementId).Value;
519       Вызывает check(InstanceId.IsValid())
520       Вызывает SharedIdMap.RemoveByElementId(ElementId)
521       Вызывает ISMInstanceIds.Add(InstanceId)
525   Вызывает ISMComponent.RemoveInstancesById(ISMInstanceIds, bUpdateNavigation)
```

<a id="sym-665220"></a>

## UMassVisualizationComponent::EndVisualChanges

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 529 · function

```
void UMassVisualizationComponent::EndVisualChanges()
```

AST с фрагментами · строки 529–903

```
531 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("MassVisualizationComponent EndVisualChanges")
532 Вызывает SCOPE_CYCLE_COUNTER(STAT_Mass_VisualizationComponent_EndVisualChanges)
534 Ветка препроцессора — #if STATS
535   Если (UE::Mass::Representation::LastStatsResetFrame != GFrameNumber)
537     Вызывает SET_DWORD_STAT(STAT_Mass_VisualizationComponent_InstancesRemovedNum, 0)
538     Вызывает SET_DWORD_STAT(STAT_Mass_VisualizationComponent_InstancesAddedNum, 0)
539     Записывает в UE::Mass::Representation::LastStatsResetFrame значение GFrameNumber
544 Цикл — for (FMassISMCSharedDataMap::FDirtyIterator It(ISMCSharedData); It; ++It)
546   Объявляет — FMassISMCSharedData& SharedData = *It;
548   Объявляет — UInstancedStaticMeshComponent* ISMComponent = SharedData.GetMutableISMComponent();
552   Если (IsValid(ISMComponent))
554     Вызывает ensureMsgf(!Cast<UHierarchicalInstancedStaticMeshComponent>(ISMComponent), TEXT("The UMassVisualizationComponent does not support driving a HISM, since it is not suitable for rapid updates, replace `%s`."), *ISMComponent->GetFullName())
556     Если (SharedData.RequiresExternalInstanceIDTracking())
558       Вызывает HandleChangesWithExternalIDTracking(*ISMComponent, SharedData)
559       Вызывает It.ClearDirtyFlag()
561     Иначе
564       Вызывает ProcessRemoves(*ISMComponent, SharedData)
566       Объявляет — const int32 NumCustomDataFloats = SharedData.StaticMeshInstanceCustomFloats.Num() / (FMath::Max(1, SharedData.UpdateInstanceIds.Num()));
570       Вызывает ensure(NumCustomDataFloats == 0 || (SharedData.StaticMeshInstanceCustomFloats.Num() == NumCustomDataFloats * SharedData.UpdateInstanceIds.Num()))
571       Вызывает ISMComponent->SetNumCustomDataFloats(NumCustomDataFloats)
572       Объявляет — TArray<FMassEntityHandle>& EntityHandles = SharedData.UpdateInstanceIds;
577       Объявляет — FMassISMCSharedData::FEntityToPrimitiveIdMap& SharedIdMap = SharedData.GetMutableEntityPrimitiveToIdMap();
579       Объявляет — TBitArray<> Unprocessed;
580       Вызывает Unprocessed.SetNum(SharedIdMap.GetMaxIndex(), true)
583       Объявляет — TConstArrayView<FTransform> PrevInstanceTransforms = SharedData.GetStaticMeshInstancePrevTransforms();
584       Объявляет — TConstArrayView<FTransform> InstanceTransforms = SharedData.GetStaticMeshInstanceTransformsArray();
585       Объявляет — TConstArrayView<float> CustomDataFloats = SharedData.GetStaticMeshInstanceCustomFloats();
588       Вызывает ISMComponent->SetHasPerInstancePrevTransforms(!PrevInstanceTransforms.IsEmpty())
590       Операция — struct FAddItem { Experimental::FHashElementId ElementId; int32 IDIndex; }
595       Объявляет — TArray<FAddItem> ToAdd;
596       Вызывает ToAdd.Reserve(EntityHandles.Num())
597       Цикл — for (int32 IDIndex = 0; IDIndex < EntityHandles.Num(); ++IDIndex)
599         Объявляет — bool bWasAlreadyInMap = false;
600         Объявляет — Experimental::FHashElementId ElementId = SharedIdMap.FindOrAddId(EntityHandles[IDIndex], FPrimitiveInstanceId{INDEX_NONE}, bWasAlreadyInMap);
603         Объявляет — bool bIsDuplicate = bWasAlreadyInMap && !Unprocessed[ElementId.GetIndex()];
604         Если (bIsDuplicate)
606           Переходит к следующей итерации — continue;
609         Объявляет — FPrimitiveInstanceId Id = SharedIdMap.GetByElementId(ElementId).Value;
610         Если (!Id.IsValid())
612           Вызывает check(!bWasAlreadyInMap)
613           Вызывает ToAdd.Emplace(FAddItem{ElementId, IDIndex})
615         Иначе
617           Вызывает ISMComponent->UpdateInstanceTransformById(Id, InstanceTransforms[IDIndex])
618           Если (!PrevInstanceTransforms.IsEmpty())
620             Вызывает ISMComponent->SetPreviousTransformById(Id, PrevInstanceTransforms[IDIndex])
622           Если (!CustomDataFloats.IsEmpty())
624             Вызывает ISMComponent->SetCustomDataById(Id, MakeArrayView(CustomDataFloats.GetData() + IDIndex * NumCustomDataFloats, NumCustomDataFloats))
629         Вызывает Unprocessed.SetNum(SharedIdMap.GetMaxIndex(), true)
630         Записывает в Unprocessed[ElementId.GetIndex()] значение false
633       Объявляет — TArray<FPrimitiveInstanceId> RemovedISMInstanceIds;
634       Вызывает RemovedISMInstanceIds.Reserve(Unprocessed.Num())
636       Цикл — for(TConstSetBitIterator<> BitIt(Unprocessed); BitIt; ++BitIt)
638         Объявляет — Experimental::FHashElementId ElementId(BitIt.GetIndex());
639         Если (SharedIdMap.ContainsElementId(ElementId))
641           Объявляет — FPrimitiveInstanceId InstanceId = SharedIdMap.GetByElementId(ElementId).Value;
642           Вызывает check(InstanceId.IsValid())
643           Вызывает SharedIdMap.RemoveByElementId(ElementId)
644           Вызывает RemovedISMInstanceIds.Add(InstanceId)
647       Вызывает ISMComponent->RemoveInstancesById(RemovedISMInstanceIds)
650       Перебор — for (FAddItem AddItem : ToAdd)
652         Объявляет — FPrimitiveInstanceId Id = ISMComponent->AddInstanceById(InstanceTransforms[AddItem.IDIndex]);
653         Вызывает check(!SharedIdMap.GetByElementId(AddItem.ElementId).Value.IsValid())
654         Записывает в SharedIdMap.GetByElementId(AddItem.ElementId).Value значение Id
656         Если (!PrevInstanceTransforms.IsEmpty())
658           Вызывает ISMComponent->SetPreviousTransformById(Id, PrevInstanceTransforms[AddItem.IDIndex])
660         Если (!CustomDataFloats.IsEmpty())
662           Вызывает ISMComponent->SetCustomDataById(Id, MakeArrayView(CustomDataFloats.GetData() + AddItem.IDIndex * NumCustomDataFloats, NumCustomDataFloats))
671     Операция — ++SharedData.ComponentInstanceIdTouchCounter
674   Вызывает SharedData.ResetAccumulatedData()
678 Цикл — for (FMassInstancedSkinnedMeshComponentSharedDataMap::FDirtyIterator It(InstancedSkinnedMeshComponentSharedData); It; ++It)
680   Объявляет — FMassInstancedSkinnedMeshComponentSharedData& SharedData = *It;
682   Объявляет — UInstancedSkinnedMeshComponent* InstancedSkinnedMeshComponent = SharedData.GetMutableInstancedSkinnedMeshComponent();
686   Если (IsValid(InstancedSkinnedMeshComponent))
688     Если (SharedData.RequiresExternalInstanceIDTracking())
690       Вызывает HandleChangesWithExternalIDTrackingForComponent(*InstancedSkinnedMeshComponent, SharedData)
691       Вызывает It.ClearDirtyFlag()
693     Иначе
696       Вызывает ProcessRemovesForComponent(*InstancedSkinnedMeshComponent, SharedData)
698       Объявляет — const int32 NumCustomDataFloats = SharedData.MeshInstanceCustomFloats.Num() / (FMath::Max(1, SharedData.EntitiesRequiringUpdate.Num()));
702       Вызывает ensure(NumCustomDataFloats == 0 || (SharedData.MeshInstanceCustomFloats.Num() == NumCustomDataFloats * SharedData.EntitiesRequiringUpdate.Num()))
703       Вызывает InstancedSkinnedMeshComponent->SetNumCustomDataFloats(NumCustomDataFloats)
704       Объявляет — TArray<FMassEntityHandle>& EntityHandlesWithPendingUpdates = SharedData.EntitiesRequiringUpdate;
709       Объявляет — FMassInstancedSkinnedMeshComponentSharedData::FEntityToPrimitiveIdMap& SharedIdMap = SharedData.GetMutableEntityToPrimitiveIdMap();
710       Объявляет — FMassInstancedSkinnedMeshComponentSharedData::FEntityToTrackIdMap& TrackMap = SharedData.GetMutableEntityToTrackMap();
712       Объявляет — TBitArray<> Unprocessed;
713       Вызывает Unprocessed.SetNum(SharedIdMap.GetMaxIndex(), true)
716       Объявляет — TConstArrayView<FTransform> PrevInstanceTransforms = SharedData.GetMeshInstancePrevTransforms();
717       Объявляет — TConstArrayView<FTransform> InstanceTransforms = SharedData.GetMeshInstanceTransformsArray();
718       Объявляет — TConstArrayView<FAnimSequenceTrackAutoPlayData> InstanceAnimationData = SharedData.GetMeshInstanceAnimationData();
719       Объявляет — TConstArrayView<float> CustomDataFloats = SharedData.GetMeshInstanceCustomFloats();
721       Операция — struct FAddItem { Experimental::FHashElementId ElementId; int32 IDIndex; }
726       Объявляет — TArray<FAddItem> ToAdd;
727       Вызывает ToAdd.Reserve(EntityHandlesWithPendingUpdates.Num())
728       Цикл — for (int32 IDIndex = 0; IDIndex < EntityHandlesWithPendingUpdates.Num(); ++IDIndex)
730         Объявляет — bool bWasAlreadyInMap = false;
731         Объявляет — Experimental::FHashElementId ElementId = SharedIdMap.FindOrAddId(EntityHandlesWithPendingUpdates[IDIndex], FPrimitiveInstanceId{ INDEX_NONE }, bWasAlreadyInMap);
734         Объявляет — bool bIsDuplicate = bWasAlreadyInMap && !Unprocessed[ElementId.GetIndex()];
735         Если (bIsDuplicate)
737           Переходит к следующей итерации — continue;
740         Объявляет — FPrimitiveInstanceId Id = SharedIdMap.GetByElementId(ElementId).Value;
741         Если (!Id.IsValid())
743           Вызывает check(!bWasAlreadyInMap)
744           Вызывает ToAdd.Emplace(FAddItem{ ElementId, IDIndex })
746         Иначе
748           Вызывает ensure(InstanceTransforms.IsValidIndex(IDIndex))
749           Вызывает InstancedSkinnedMeshComponent->SetInstanceTransform(Id, InstanceTransforms[IDIndex])
750           Если (!PrevInstanceTransforms.IsEmpty())
752             Вызывает InstancedSkinnedMeshComponent->SetInstancePrevTransform(Id, PrevInstanceTransforms[IDIndex])
754           Если (InstanceAnimationData.IsValidIndex(IDIndex))
756             Объявляет — int DesiredAnimIndex = -1;
757             Объявляет — int CurrentAnimIndex = -1;
758             Если (UAnimSequenceTransformProviderDataInstance* ASTPDI = Cast<UAnimSequenceTransformProviderDataInstance>(InstancedSkinnedMeshComponent->GetTransformProvider()))
760               Объявляет — bool bAlreadyPresent = false;
761               Объявляет — auto TrackElementId = TrackMap.FindOrAddId(EntityHandlesWithPendingUpdates[IDIndex], 0, bAlreadyPresent);
762               Объявляет — int32 TrackId = INDEX_NONE;
763               Если (bAlreadyPresent)
765                 Записывает в TrackId значение TrackMap.GetByElementId(TrackElementId).Value
766                 Если (ASTPDI->GetSequenceIndex(TrackId, 0) != InstanceAnimationData[IDIndex].SequenceIndex)
768                   Вызывает ASTPDI->SetAutoPlayData(TrackId, 0, InstanceAnimationData[IDIndex])
771               Иначе
773                 Записывает в TrackId значение TrackMap.GetByElementId(TrackElementId).Value = ASTPDI->AllocateTrack()
774                 Вызывает ASTPDI->SetAutoPlayData(TrackId, 0, InstanceAnimationData[IDIndex])
778               Объявляет — const TArray<FAnimSequenceTransformProviderSequence>& Sequences = ASTPDI->GetSequences();
779               Объявляет — FMassSkinnedMeshResolvedAnimState State = { .SequenceIndex = ASTPDI->GetSequenceIndex(TrackId, 0), .Position = ASTPDI->GetPosition(TrackId, 0).TargetPosition, .PlayRate = ASTPDI->GetPlayRate(TrackId, 0), .AnimSequence = Sequences.IsValidIndex(State.SequenceIndex) ? Sequences[State.SequenceIndex].Sequence.Get() : nullptr };
785               Объявляет — bool bAnimStatePresent = false;
786               Объявляет — auto AnimStateElementId = ResolvedAnimStates.FindOrAddId(EntityHandlesWithPendingUpdates[IDIndex], FMassSkinnedMeshResolvedAnimState(), bAnimStatePresent);
787               Записывает в ResolvedAnimStates.GetByElementId(AnimStateElementId).Value значение State
790               Записывает в DesiredAnimIndex значение TrackId
792             Иначе
794               Записывает в DesiredAnimIndex значение InstanceAnimationData[IDIndex].SequenceIndex
797             Если (InstancedSkinnedMeshComponent->GetInstanceAnimationIndex(Id,CurrentAnimIndex) && CurrentAnimIndex != DesiredAnimIndex)
799               Вызывает InstancedSkinnedMeshComponent->SetInstanceAnimationIndex(Id, DesiredAnimIndex)
802           Если (!CustomDataFloats.IsEmpty())
804             Вызывает InstancedSkinnedMeshComponent->SetCustomData(Id, MakeArrayView(CustomDataFloats.GetData() + IDIndex * NumCustomDataFloats, NumCustomDataFloats))
809         Вызывает Unprocessed.SetNum(SharedIdMap.GetMaxIndex(), true)
810         Записывает в Unprocessed[ElementId.GetIndex()] значение false
813       Объявляет — TArray<FPrimitiveInstanceId> RemovedInstancedSkinnedMeshInstanceIds;
814       Вызывает RemovedInstancedSkinnedMeshInstanceIds.Reserve(Unprocessed.Num())
816       Цикл — for (TConstSetBitIterator<> BitIt(Unprocessed); BitIt; ++BitIt)
818         Объявляет — Experimental::FHashElementId ElementId(BitIt.GetIndex());
819         Если (SharedIdMap.ContainsElementId(ElementId))
821           Объявляет — FPrimitiveInstanceId InstanceId = SharedIdMap.GetByElementId(ElementId).Value;
822           Вызывает check(InstanceId.IsValid())
823           Вызывает SharedIdMap.RemoveByElementId(ElementId)
824           Вызывает RemovedInstancedSkinnedMeshInstanceIds.Add(InstanceId)
827       Вызывает InstancedSkinnedMeshComponent->RemoveInstances(RemovedInstancedSkinnedMeshInstanceIds)
830       Перебор — for (FAddItem AddItem : ToAdd)
832         Объявляет — FPrimitiveInstanceId Id = InstancedSkinnedMeshComponent->AddInstance(InstanceTransforms[AddItem.IDIndex], 0);
833         Вызывает check(!SharedIdMap.GetByElementId(AddItem.ElementId).Value.IsValid())
834         Записывает в SharedIdMap.GetByElementId(AddItem.ElementId).Value значение Id
836         Если (!PrevInstanceTransforms.IsEmpty())
838           Вызывает InstancedSkinnedMeshComponent->SetInstancePrevTransform(Id, PrevInstanceTransforms[AddItem.IDIndex])
840         Если (!CustomDataFloats.IsEmpty())
842           Вызывает InstancedSkinnedMeshComponent->SetCustomData(Id, MakeArrayView(CustomDataFloats.GetData() + AddItem.IDIndex * NumCustomDataFloats, NumCustomDataFloats))
844         Если (InstanceAnimationData.IsValidIndex(AddItem.IDIndex))
846           Объявляет — int DesiredAnimIndex = -1;
847           Объявляет — int CurrentAnimIndex = -1;
848           Объявляет — auto EntityHandle = SharedIdMap.GetByElementId(AddItem.ElementId).Key;
849           Если (UAnimSequenceTransformProviderDataInstance* ASTPDI = Cast<UAnimSequenceTransformProviderDataInstance>(InstancedSkinnedMeshComponent->GetTransformProvider()))
851             Объявляет — bool bAlreadyPresent = false;
852             Объявляет — auto TrackElementId = TrackMap.FindOrAddId(EntityHandle, 0, bAlreadyPresent);
853             Объявляет — int32 TrackId = INDEX_NONE;
854             Если (bAlreadyPresent)
856               Записывает в TrackId значение TrackMap.GetByElementId(TrackElementId).Value
857               Если (ASTPDI->GetSequenceIndex(TrackId, 0) != InstanceAnimationData[AddItem.IDIndex].SequenceIndex)
859                 Вызывает ASTPDI->SetAutoPlayData(TrackId, 0, InstanceAnimationData[AddItem.IDIndex])
862             Иначе
864               Записывает в TrackId значение TrackMap.GetByElementId(TrackElementId).Value = ASTPDI->AllocateTrack()
865               Вызывает ASTPDI->SetAutoPlayData(TrackId, 0, InstanceAnimationData[AddItem.IDIndex])
869             Объявляет — const TArray<FAnimSequenceTransformProviderSequence>& Sequences = ASTPDI->GetSequences();
870             Объявляет — FMassSkinnedMeshResolvedAnimState State = { .SequenceIndex = ASTPDI->GetSequenceIndex(TrackId, 0), .Position = ASTPDI->GetPosition(TrackId, 0).TargetPosition, .PlayRate = ASTPDI->GetPlayRate(TrackId, 0), .AnimSequence = Sequences.IsValidIndex(State.SequenceIndex) ? Sequences[State.SequenceIndex].Sequence.Get() : nullptr };
876             Объявляет — bool bAnimStatePresent = false;
877             Объявляет — auto AnimStateElementId = ResolvedAnimStates.FindOrAddId(EntityHandlesWithPendingUpdates[AddItem.IDIndex], FMassSkinnedMeshResolvedAnimState(), bAnimStatePresent);
878             Записывает в ResolvedAnimStates.GetByElementId(AnimStateElementId).Value значение State
881             Записывает в DesiredAnimIndex значение TrackId
883           Иначе
885             Записывает в DesiredAnimIndex значение InstanceAnimationData[AddItem.IDIndex].SequenceIndex
888           Если (InstancedSkinnedMeshComponent->GetInstanceAnimationIndex(Id,CurrentAnimIndex) && CurrentAnimIndex != DesiredAnimIndex)
890             Вызывает InstancedSkinnedMeshComponent->SetInstanceAnimationIndex(Id, DesiredAnimIndex)
899     Операция — ++SharedData.ComponentInstanceIdTouchCounter
901   Вызывает SharedData.ResetAccumulatedData()
```

<a id="sym-665221"></a>

## FMassLODSignificanceRange::AddBatchedTransform

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 909 · function

```
void FMassLODSignificanceRange::AddBatchedTransform(const FMassEntityHandle EntityHandle,const FTransform & Transform,const FTransform & PrevTransform,TConstArrayView<FISMCSharedDataKey> ExcludeStaticMeshRefs)
```

AST · строки 909–927

```
911 Вызывает check(ISMCSharedDataPtr)
912 Цикл — for (int32 StaticMeshIndex = 0; StaticMeshIndex < StaticMeshRefs.Num(); ++StaticMeshIndex)
914   Если (ExcludeStaticMeshRefs.Contains(StaticMeshRefs[StaticMeshIndex]))
916     Переходит к следующей итерации — continue;
919   Если (FMassISMCSharedData* SharedData = ISMCSharedDataPtr->GetAndMarkDirty(StaticMeshRefs[StaticMeshIndex]))
921     Вызывает SharedData->UpdateInstanceIds.Add(EntityHandle)
923     Вызывает SharedData->StaticMeshInstanceTransforms.Add(SharedData->LocalTransform * Transform)
924     Вызывает SharedData->StaticMeshInstancePrevTransforms.Add(SharedData->LocalTransform * PrevTransform)
```

<a id="sym-665222"></a>

## FMassLODSignificanceRange::AddBatchedCustomDataFloats

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 929 · function

```
void FMassLODSignificanceRange::AddBatchedCustomDataFloats(const TArray<float> & CustomFloats,const TArray<FISMCSharedDataKey> & ExcludeStaticMeshRefs)
```

AST · строки 929–944

```
931 Вызывает check(ISMCSharedDataPtr)
932 Цикл — for (int32 StaticMeshIndex = 0; StaticMeshIndex < StaticMeshRefs.Num(); ++StaticMeshIndex)
934   Если (ExcludeStaticMeshRefs.Contains(StaticMeshRefs[StaticMeshIndex]))
936     Переходит к следующей итерации — continue;
939   Если (FMassISMCSharedData* SharedData = ISMCSharedDataPtr->GetAndMarkDirty(StaticMeshRefs[StaticMeshIndex]))
941     Вызывает SharedData->StaticMeshInstanceCustomFloats.Append(CustomFloats)
```

<a id="sym-665223"></a>

## FMassLODSignificanceRange::AddInstance

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 946 · function

```
void FMassLODSignificanceRange::AddInstance(const FMassEntityHandle EntityHandle,const FTransform & Transform)
```

AST · строки 946–961

```
948 Вызывает check(ISMCSharedDataPtr)
949 Цикл — for (int32 StaticMeshIndex = 0; StaticMeshIndex < StaticMeshRefs.Num(); ++StaticMeshIndex)
951   Если (FMassISMCSharedData* SharedData = ISMCSharedDataPtr->GetAndMarkDirty(StaticMeshRefs[StaticMeshIndex]))
953     Вызывает SharedData->UpdateInstanceIds.Add(EntityHandle)
955     Объявляет — FTransform AdjustedTransform{SharedData->LocalTransform * Transform};
957     Вызывает SharedData->StaticMeshInstanceTransforms.Add(AdjustedTransform)
958     Вызывает SharedData->StaticMeshInstancePrevTransforms.Add(AdjustedTransform)
```

<a id="sym-665224"></a>

## FMassLODSignificanceRange::RemoveInstance

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 963 · function

```
void FMassLODSignificanceRange::RemoveInstance(const FMassEntityHandle EntityHandle)
```

AST · строки 963–973

```
965 Вызывает check(ISMCSharedDataPtr)
966 Цикл — for (int32 StaticMeshIndex = 0; StaticMeshIndex < StaticMeshRefs.Num(); ++StaticMeshIndex)
968   Если (FMassISMCSharedData* SharedData = ISMCSharedDataPtr->GetAndMarkDirty(StaticMeshRefs[StaticMeshIndex]))
970     Вызывает SharedData->RemoveInstanceIds.Add(EntityHandle)
```

<a id="sym-665225"></a>

## FMassLODSignificanceRange::WriteCustomDataFloatsAtStartIndex

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 975 · function

```
void FMassLODSignificanceRange::WriteCustomDataFloatsAtStartIndex(int32 StaticMeshIndex,const TArrayView<float> & CustomFloats,const int32 FloatsPerInstance,const int32 StartFloatIndex,const TArray<FISMCSharedDataKey> & ExcludeStaticMeshRefs)
```

AST · строки 975–998

```
977 Вызывает check(ISMCSharedDataPtr)
978 Если (StaticMeshRefs.IsValidIndex(StaticMeshIndex))
980   Если (ExcludeStaticMeshRefs.Contains(StaticMeshRefs[StaticMeshIndex]))
982     Завершает вызов без значения
985   Если (FMassISMCSharedData* SharedData = ISMCSharedDataPtr->GetAndMarkDirty(StaticMeshRefs[StaticMeshIndex]))
987     Объявляет — const int32 StartIndex = FloatsPerInstance * SharedData->WriteIterator + StartFloatIndex;
989     Вызывает ensure(SharedData->StaticMeshInstanceCustomFloats.Num() >= StartIndex + CustomFloats.Num())
991     Цикл — for (int CustomFloatIdx = 0; CustomFloatIdx < CustomFloats.Num(); CustomFloatIdx++)
993       Записывает в SharedData->StaticMeshInstanceCustomFloats[StartIndex + CustomFloatIdx] значение CustomFloats[CustomFloatIdx]
995     Операция — SharedData->WriteIterator++
```

<a id="sym-665226"></a>

## UMassVisualizationComponent::FindOrAddSkinnedMeshInstanceVisualDesc

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 1000 · function

```
FSkinnedMeshInstanceVisualizationDescHandle UMassVisualizationComponent::FindOrAddSkinnedMeshInstanceVisualDesc(const FSkinnedMeshInstanceVisualizationDesc & Desc)
```

AST · строки 1000–1036

```
1002 Вызывает UE_MT_SCOPED_WRITE_ACCESS(InstancedSkinnedMeshInfosDetector)
1005 Объявляет — FSkinnedMeshInstanceVisualizationDescHandle VisualDescHandle(InstancedSkinnedMeshInfos.IndexOfByPredicate([&Desc](const FMassInstancedSkinnedMeshInfo& Info) { return Info.GetDesc() == Desc; }));
1006 Если (!VisualDescHandle.IsValid())
1008   Если (Desc.IsValid())
1010     Перебор — for (const FMassSkinnedMeshInstanceVisualizationMeshDesc& MeshDesc : Desc.Meshes)
1012       Если (MeshDesc.Asset && MeshDesc.InstancedSkinnedMeshComponentClass)
1019         Вызывает MeshDescToInstancedSkinnedMeshComponentMap.FindOrAdd(GetTypeHash(MeshDesc), FInstancedSkinnedMeshComponentSharedDataKey())
1023     Записывает в VisualDescHandle значение AddInstancedSkinnedMeshInfo(Desc)
1024     Вызывает check(VisualDescHandle.IsValid())
1027     Вызывает InstancedSkinnedMeshComponentsRequiringConstructing.Add(VisualDescHandle)
1029   Иначе
1031     Вызывает UE_LOGF(LogMassRepresentation, Warning, "%s: invalid FSkinnedMeshInstanceVisualizationDesc passed in. Check the contained meshes.", __FUNCTION__)
1035 Возвращает VisualDescHandle
```

<a id="sym-665227"></a>

## UMassVisualizationComponent::FindOrAddSkinnedMeshInstanceVisualDesc::__anon1c077d860302

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 1005 · function

```
UMassVisualizationComponent::FindOrAddSkinnedMeshInstanceVisualDesc::__anon1c077d860302(const FMassInstancedSkinnedMeshInfo& Info)
```

Лямбда AST · строки 1005–1005

```
1005 Захват лямбды — [&Desc]
1005 Возвращает Info.GetDesc() == Desc
```

<a id="sym-665228"></a>

## UMassVisualizationComponent::AddSkinnedMeshInstanceVisualDescWithComponent

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 1038 · function

```
FSkinnedMeshInstanceVisualizationDescHandle UMassVisualizationComponent::AddSkinnedMeshInstanceVisualDescWithComponent(const FSkinnedMeshInstanceVisualizationDesc & Desc,UInstancedSkinnedMeshComponent & InstancedSkinnedMeshComponent)
```

AST · строки 1038–1043

```
1041 Объявляет — TObjectPtr<UInstancedSkinnedMeshComponent> AsObjectPtr = &InstancedSkinnedMeshComponent;
1042 Возвращает AddSkinnedMeshInstanceVisualDescWithComponents(Desc, MakeArrayView(&AsObjectPtr, 1))
```

<a id="sym-665229"></a>

## UMassVisualizationComponent::AddSkinnedMeshInstanceVisualDescWithComponents

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 1045 · function

```
FSkinnedMeshInstanceVisualizationDescHandle UMassVisualizationComponent::AddSkinnedMeshInstanceVisualDescWithComponents(const FSkinnedMeshInstanceVisualizationDesc & Desc,TArrayView<TObjectPtr<UInstancedSkinnedMeshComponent>> InstancedSkinnedMeshComponents)
```

AST · строки 1045–1089

```
1047 Вызывает check(Desc.Meshes.Num() == InstancedSkinnedMeshComponents.Num())
1049 Вызывает UE_MT_SCOPED_WRITE_ACCESS(InstancedSkinnedMeshInfosDetector)
1052 Объявляет — FSkinnedMeshInstanceVisualizationDescHandle VisualHandle;
1054 Объявляет — TArray<UInstancedSkinnedMeshComponent*> InstancedSkinnedMeshComponentsUsed;
1055 Цикл — for (int32 EntryIndex = 0; EntryIndex < Desc.Meshes.Num(); ++EntryIndex)
1057   Объявляет — const FMassSkinnedMeshInstanceVisualizationMeshDesc& MeshDesc = Desc.Meshes[EntryIndex];
1058   Если (MeshDesc.Asset == nullptr || InstancedSkinnedMeshComponents[EntryIndex] == nullptr)
1061     Вызывает UE_VLOG_UELOG(this, LogMassRepresentation, Error, TEXT("Empty mesh at index %d while registering FSkinnedMeshInstanceVisualizationDesc instance"), EntryIndex)
1062     Переходит к следующей итерации — continue;
1066   Если (!VisualHandle.IsValid())
1068     Записывает в VisualHandle значение AddInstancedSkinnedMeshInfo(Desc)
1069     Вызывает check(VisualHandle.IsValid())
1074   Объявляет — FMassInstancedSkinnedMeshComponentSharedData& NewData = InstancedSkinnedMeshComponentSharedData.FindOrAdd(InstancedSkinnedMeshComponents[EntryIndex], FMassInstancedSkinnedMeshComponentSharedData(InstancedSkinnedMeshComponents[EntryIndex], /*bInRequiresExternalInstanceIDTracking=*/true, /*InTransformOffset=*/MeshDesc.LocalTransform));
1077   Вызывает InstancedSkinnedMeshInfos[VisualHandle.ToIndex()].AddInstancedSkinnedMeshComponent(NewData)
1079   Вызывает InstancedSkinnedMeshComponentMap.Add(InstancedSkinnedMeshComponents[EntryIndex], VisualHandle)
1081   Вызывает InstancedSkinnedMeshComponentsUsed.Add(InstancedSkinnedMeshComponents[EntryIndex])
1083 Если (VisualHandle.IsValid())
1085   Вызывает BuildLODSignificanceForInstancedSkinnedMeshInfo(InstancedSkinnedMeshInfos[VisualHandle.ToIndex()], InstancedSkinnedMeshComponentsUsed)
1088 Возвращает VisualHandle
```

<a id="sym-665230"></a>

## UMassVisualizationComponent::GetSharedDataForDescriptionIndex

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 1091 · function

```
const FMassInstancedSkinnedMeshComponentSharedData * UMassVisualizationComponent::GetSharedDataForDescriptionIndex(const int32 DescriptionIndex) const
```

Возвращает результат InstancedSkinnedMeshComponentSharedData.GetDataForIndex с аргументами DescriptionIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1091–1094

```
1093 Возвращает InstancedSkinnedMeshComponentSharedData.GetDataForIndex(DescriptionIndex)
```

<a id="sym-665231"></a>

## UMassVisualizationComponent::GetSharedDataForInstancedSkinnedMeshComponent

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 1096 · function

```
const FMassInstancedSkinnedMeshComponentSharedData * UMassVisualizationComponent::GetSharedDataForInstancedSkinnedMeshComponent(const UInstancedSkinnedMeshComponent * InstancedSkinnedMeshComponent) const
```

Возвращает результат InstancedSkinnedMeshComponentSharedData.GetDataForKey с аргументами InstancedSkinnedMeshComponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1096–1099

```
1098 Возвращает InstancedSkinnedMeshComponentSharedData.GetDataForKey(InstancedSkinnedMeshComponent)
```

<a id="sym-665232"></a>

## UMassVisualizationComponent::RemoveSkinnedMeshInstanceVisualDesc

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 1101 · function

```
void UMassVisualizationComponent::RemoveSkinnedMeshInstanceVisualDesc(const FSkinnedMeshInstanceVisualizationDescHandle VisualizationHandle)
```

AST · строки 1101–1124

```
1103 Вызывает UE_MT_SCOPED_WRITE_ACCESS(InstancedSkinnedMeshInfosDetector)
1105 Если (ensure(InstancedSkinnedMeshInfos.IsValidIndex(VisualizationHandle.ToIndex())) && ensureMsgf(InstancedSkinnedMeshInfos[VisualizationHandle.ToIndex()].IsValid(), TEXT("Trying to remove visualization data that has already been cleaned")))
1108   Перебор — for (TObjectPtr<UInstancedSkinnedMeshComponent>& InstancedSkinnedMeshComponent : InstancedSkinnedMeshInfos[VisualizationHandle.ToIndex()].InstancedSkinnedMeshComponents)
1110     Объявляет — const bool bValidKey = InstancedSkinnedMeshComponentMap.Contains(InstancedSkinnedMeshComponent);
1111     Вызывает checkf(bValidKey, TEXT("Failed to find Instanced Mesh in InstancedSkinnedMeshComponentMap, path: %s"), *InstancedSkinnedMeshComponent.GetPathName())
1112     Если (bValidKey)
1114       Объявляет — const FSkinnedMeshInstanceVisualizationDescHandle StoredVisualizationDescHandle = InstancedSkinnedMeshComponentMap.FindAndRemoveChecked(InstancedSkinnedMeshComponent);
1115       Вызывает ensure(StoredVisualizationDescHandle == VisualizationHandle)
1118     Вызывает InstancedSkinnedMeshComponentSharedData.Remove(InstancedSkinnedMeshComponent)
1121   Вызывает InstancedSkinnedMeshInfos[VisualizationHandle.ToIndex()].Reset()
1122   Вызывает InstancedSkinnedMeshInfosFreeIndices.Add(VisualizationHandle)
```

<a id="sym-665233"></a>

## UMassVisualizationComponent::ProcessRemovesForComponent

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 1126 · function

```
void UMassVisualizationComponent::ProcessRemovesForComponent(UInstancedSkinnedMeshComponent & InstancedSkinnedMeshComponent,FMassInstancedSkinnedMeshComponentSharedData & SharedData)
```

AST · строки 1126–1171

```
1128 Если (!SharedData.GetEntitiesRequiringRemoval().IsEmpty())
1130   Объявляет — FMassInstancedSkinnedMeshComponentSharedData::FEntityToPrimitiveIdMap& SharedIdMap = SharedData.GetMutableEntityToPrimitiveIdMap();
1131   Объявляет — FMassInstancedSkinnedMeshComponentSharedData::FEntityToTrackIdMap& SharedTrackMap = SharedData.GetMutableEntityToTrackMap();
1133   Вызывает INC_DWORD_STAT_BY(STAT_Mass_VisualizationComponent_InstancesRemovedNum, SharedData.GetEntitiesRequiringRemoval().Num())
1135   Объявляет — TConstArrayView<FMassEntityHandle> EntityHandles = SharedData.GetEntitiesRequiringRemoval();
1137   Объявляет — TArray<FPrimitiveInstanceId> InstancedSkinnedMeshInstanceIds;
1138   Вызывает InstancedSkinnedMeshInstanceIds.Reserve(EntityHandles.Num())
1141   Перебор — for (const FMassEntityHandle MassInstanceId : EntityHandles)
1143     Объявляет — Experimental::FHashElementId ElementId = SharedIdMap.FindId(MassInstanceId);
1144     Если (ElementId.IsValid())
1146       Объявляет — FPrimitiveInstanceId InstanceId = SharedIdMap.GetByElementId(ElementId).Value;
1147       Вызывает check(InstanceId.IsValid())
1148       Вызывает SharedIdMap.RemoveByElementId(ElementId)
1149       Вызывает InstancedSkinnedMeshInstanceIds.Add(InstanceId)
1151     Объявляет — Experimental::FHashElementId TrackElementId = SharedTrackMap.FindId(MassInstanceId);
1152     Если (TrackElementId.IsValid())
1154       Если (UAnimSequenceTransformProviderDataInstance* ASTPDI = Cast<UAnimSequenceTransformProviderDataInstance>(InstancedSkinnedMeshComponent.GetTransformProvider()))
1156         Вызывает ASTPDI->DeallocateTrack(SharedTrackMap.GetByElementId(TrackElementId).Value)
1158       Вызывает SharedTrackMap.RemoveByElementId(TrackElementId)
1161       Объявляет — Experimental::FHashElementId AnimStateId = ResolvedAnimStates.FindId(MassInstanceId);
1162       Если (AnimStateId.IsValid())
1164         Вызывает ResolvedAnimStates.RemoveByElementId(AnimStateId)
1169   Вызывает InstancedSkinnedMeshComponent.RemoveInstances(InstancedSkinnedMeshInstanceIds)
```

<a id="sym-665234"></a>

## UMassVisualizationComponent::HandleChangesWithExternalIDTrackingForComponent

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 1173 · function

```
void UMassVisualizationComponent::HandleChangesWithExternalIDTrackingForComponent(UInstancedSkinnedMeshComponent & InstancedSkinnedMeshComponent,FMassInstancedSkinnedMeshComponentSharedData & SharedData)
```

AST · строки 1173–1257

```
1175 Если (SharedData.HasUpdatesToApply() == false)
1179   Завершает вызов без значения
1182 Вызывает SCOPE_CYCLE_COUNTER(STAT_Mass_VisualizationComponent_HandleChangesWithExternalIDTracking)
1186 Вызывает ProcessRemovesForComponent(InstancedSkinnedMeshComponent, SharedData)
1189 Объявляет — TArray<FMassEntityHandle>& EntityHandles = SharedData.EntitiesRequiringUpdate;
1190 Если (!EntityHandles.IsEmpty())
1192   Вызывает INC_DWORD_STAT_BY(STAT_Mass_VisualizationComponent_InstancesAddedNum, EntityHandles.Num())
1194   Объявляет — FMassISMCSharedData::FEntityToPrimitiveIdMap& SharedIdMap = SharedData.GetMutableEntityToPrimitiveIdMap();
1195   Объявляет — TArray<Experimental::FHashElementId> ElementIds;
1196   Вызывает ElementIds.SetNumUninitialized(EntityHandles.Num())
1198   Цикл — for (int32 IDIndex = EntityHandles.Num() - 1; IDIndex >= 0; --IDIndex)
1200     Объявляет — bool bWasAlreadyInMap = false;
1201     Объявляет — Experimental::FHashElementId ElementId = SharedIdMap.FindOrAddId(EntityHandles[IDIndex], FPrimitiveInstanceId{ INDEX_NONE }, bWasAlreadyInMap);
1203     Если (bWasAlreadyInMap)
1205       Вызывает SharedData.RemoveUpdatedInstanceIdsAtSwap(IDIndex)
1206       Вызывает ElementIds.RemoveAtSwap(IDIndex)
1208     Иначе
1210       Записывает в ElementIds[IDIndex] значение ElementId
1215   Если (!EntityHandles.IsEmpty())
1217     Вызывает check(ElementIds.Num() == EntityHandles.Num())
1219     Объявляет — const TArray<FTransform>& InstanceTransforms = SharedData.GetMeshInstanceTransformsArray();
1221     Объявляет — TArray<int32> InstanceAnimationIndices;
1222     Вызывает InstanceAnimationIndices.Init(0, InstanceTransforms.Num())
1224     Объявляет — TConstArrayView<float> CustomFloatData = SharedData.GetMeshInstanceCustomFloats();
1225     Объявляет — const int32 NumCustomDataFloatsPerInstance = CustomFloatData.Num() / EntityHandles.Num();
1229     Объявляет — const int32 StartingCount = InstancedSkinnedMeshComponent.GetInstanceCount();
1230     Объявляет — const bool bInitiallyEmpty = (StartingCount == 0);
1231     Вызывает ensure(bInitiallyEmpty || InstancedSkinnedMeshComponent.GetNumCustomDataFloats() == NumCustomDataFloatsPerInstance)
1232     Если (bInitiallyEmpty && NumCustomDataFloatsPerInstance > 0 && InstancedSkinnedMeshComponent.Mobility != EComponentMobility::Static)
1234       Вызывает InstancedSkinnedMeshComponent.SetNumCustomDataFloats(NumCustomDataFloatsPerInstance)
1237     Вызывает check(EntityHandles.Num() == InstanceTransforms.Num())
1238     Объявляет — TArray<FPrimitiveInstanceId> NewIds = InstancedSkinnedMeshComponent.AddInstances(InstanceTransforms, InstanceAnimationIndices, /*bShouldReturnIds=*/true, /*bWorldSpace=*/true);
1239     Вызывает check(EntityHandles.Num() == NewIds.Num())
1240     Объявляет — int32 EntityHandleToUpdateIndex = StartingCount;
1241     Цикл — for (int32 EntityHandleIndex = 0; EntityHandleIndex < EntityHandles.Num(); ++EntityHandleIndex, ++EntityHandleToUpdateIndex)
1243       Записывает в SharedIdMap.GetByElementId(ElementIds[EntityHandleIndex]).Value значение NewIds[EntityHandleIndex]
1245       Если (!CustomFloatData.IsEmpty())
1247         Вызывает InstancedSkinnedMeshComponent.SetCustomData(NewIds[EntityHandleIndex], MakeArrayView(CustomFloatData.GetData() + EntityHandleIndex * NumCustomDataFloatsPerInstance, NumCustomDataFloatsPerInstance))
1253 Если (bNavigationRelevant && InstancedSkinnedMeshComponent.GetInstanceCount() == 0)
1255   Вызывает FNavigationSystem::UnregisterComponent(InstancedSkinnedMeshComponent)
```

<a id="sym-665235"></a>

## UMassVisualizationComponent::ConstructSkinnedMeshComponents

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 1259 · function

```
void UMassVisualizationComponent::ConstructSkinnedMeshComponents()
```

AST · строки 1259–1369

```
1261 Объявляет — AActor* ActorOwner = GetOwner();
1262 Вызывает check(ActorOwner)
1264 Объявляет — TArray<UInstancedSkinnedMeshComponent*> TransientInstancedSkinnedMeshComponents;
1266 Вызывает UE_MT_SCOPED_WRITE_ACCESS(InstancedSkinnedMeshInfosDetector)
1267 Перебор — for (const FSkinnedMeshInstanceVisualizationDescHandle VisualDescHandle : InstancedSkinnedMeshComponentsRequiringConstructing)
1269   Если (!ensureMsgf(InstancedSkinnedMeshInfos.IsValidIndex(VisualDescHandle.ToIndex()) , TEXT("InstancedSkinnedMeshInfos (size: %d) is never expected to shrink, so VisualDescHandle (value: %u) being invalid indicates it was wrong from the start.") , InstancedSkinnedMeshInfos.Num(), VisualDescHandle.ToIndex()))
1273     Переходит к следующей итерации — continue;
1276   Объявляет — FMassInstancedSkinnedMeshInfo& Info = InstancedSkinnedMeshInfos[VisualDescHandle.ToIndex()];
1279   Если (!Info.InstancedSkinnedMeshComponents.IsEmpty())
1281     Переходит к следующей итерации — continue;
1285   Если (Info.Desc.Meshes.Num() == 0)
1287     Вызывает UE_LOGF(LogMassRepresentation, Error, "No associated meshes for this instanced static mesh type")
1288     Переходит к следующей итерации — continue;
1291   Вызывает TransientInstancedSkinnedMeshComponents.Reset()
1292   Перебор — for (const FMassSkinnedMeshInstanceVisualizationMeshDesc& InstancedSkinnedMeshDesc : Info.Desc.Meshes)
1299     Объявляет — FInstancedSkinnedMeshComponentSharedDataKey& InstancedSkinnedMeshComponentKey = MeshDescToInstancedSkinnedMeshComponentMap.FindChecked(GetTypeHash(InstancedSkinnedMeshDesc));
1300     Объявляет — FMassInstancedSkinnedMeshComponentSharedData* SharedData = InstancedSkinnedMeshComponentSharedData.Find(InstancedSkinnedMeshComponentKey);
1301     Объявляет — UInstancedSkinnedMeshComponent* InstancedSkinnedMeshComponent = SharedData ? SharedData->GetMutableInstancedSkinnedMeshComponent() : nullptr;
1303     Если (InstancedSkinnedMeshComponent == nullptr)
1305       Записывает в InstancedSkinnedMeshComponent значение NewObject<UInstancedSkinnedMeshComponent>(ActorOwner, InstancedSkinnedMeshDesc.InstancedSkinnedMeshComponentClass)
1306       Вызывает CA_ASSUME(InstancedSkinnedMeshComponent)
1307       Вызывает REDIRECT_OBJECT_TO_VLOG(InstancedSkinnedMeshComponent, this)
1312       Записывает в InstancedSkinnedMeshComponentKey значение InstancedSkinnedMeshComponent
1314       Вызывает InstancedSkinnedMeshComponent->SetSkinnedAssetAndUpdate(InstancedSkinnedMeshDesc.Asset)
1315       Цикл — for (int32 ElementIndex = 0; ElementIndex < InstancedSkinnedMeshDesc.MaterialOverrides.Num(); ++ElementIndex)
1317         Если (UMaterialInterface* MaterialOverride = InstancedSkinnedMeshDesc.MaterialOverrides[ElementIndex])
1319           Вызывает InstancedSkinnedMeshComponent->SetMaterial(ElementIndex, MaterialOverride)
1323       Если (UAnimSequenceTransformProviderData* ASTPD = Cast<UAnimSequenceTransformProviderData>(InstancedSkinnedMeshDesc.TransformProvider))
1325         Вызывает InstancedSkinnedMeshComponent->SetTransformProvider(UAnimSequenceTransformProviderDataInstance::CreateAnimSequenceTransformProviderDataInstance(ASTPD, InstancedSkinnedMeshComponent))
1327       Иначе
1329         Вызывает InstancedSkinnedMeshComponent->SetTransformProvider(InstancedSkinnedMeshDesc.TransformProvider)
1332       Вызывает InstancedSkinnedMeshComponent->SetCullDistances(0, 1000000)
1333       Вызывает InstancedSkinnedMeshComponent->SetAnimationMinScreenSize(InstancedSkinnedMeshDesc.AnimationMinScreenSize)
1334       Вызывает InstancedSkinnedMeshComponent->SetupAttachment(ActorOwner->GetRootComponent())
1335       Вызывает InstancedSkinnedMeshComponent->SetCanEverAffectNavigation(false)
1336       Вызывает InstancedSkinnedMeshComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
1337       Вызывает InstancedSkinnedMeshComponent->SetCastShadow(InstancedSkinnedMeshDesc.bCastShadows)
1338       Записывает в InstancedSkinnedMeshComponent->Mobility значение InstancedSkinnedMeshDesc.Mobility
1339       Вызывает InstancedSkinnedMeshComponent->SetReceivesDecals(false)
1340       Вызывает InstancedSkinnedMeshComponent->SetHasPerInstancePrevTransforms(true)
1341       Вызывает InstancedSkinnedMeshComponent->RegisterComponent()
1343       Если (SharedData == nullptr)
1345         Записывает в SharedData значение &InstancedSkinnedMeshComponentSharedData.Add(InstancedSkinnedMeshComponent, FMassInstancedSkinnedMeshComponentSharedData(InstancedSkinnedMeshComponent, InstancedSkinnedMeshDesc.bRequiresExternalInstanceIDTracking, InstancedSkinnedMeshDesc.LocalTransform))
1347       Иначе
1349         Вызывает SharedData->SetInstancedSkinnedMeshComponent(*InstancedSkinnedMeshComponent)
1352       Вызывает ensureMsgf(InstancedSkinnedMeshComponentMap.Find(InstancedSkinnedMeshComponent) == nullptr, TEXT("We've just created the ISMC that's being used here, so this check failing indicates hash-clash."))
1353       Вызывает InstancedSkinnedMeshComponentMap.Add(InstancedSkinnedMeshComponent, VisualDescHandle)
1356     Вызывает TransientInstancedSkinnedMeshComponents.Add(InstancedSkinnedMeshComponent)
1358     Вызывает check(SharedData)
1359     Вызывает Info.AddInstancedSkinnedMeshComponent(*SharedData)
1363   Если (TransientInstancedSkinnedMeshComponents.Num())
1365     Вызывает check(Info.LODSignificanceRanges.Num() == 0)
1366     Вызывает BuildLODSignificanceForInstancedSkinnedMeshInfo(Info, TransientInstancedSkinnedMeshComponents)
```

<a id="sym-665236"></a>

## UMassVisualizationComponent::BuildLODSignificanceForInstancedSkinnedMeshInfo

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 1371 · function

```
void UMassVisualizationComponent::BuildLODSignificanceForInstancedSkinnedMeshInfo(FMassInstancedSkinnedMeshInfo & Info,TConstArrayView<UInstancedSkinnedMeshComponent * > MeshRefKeys)
```

AST · строки 1371–1421

```
1373 Объявляет — TArray<float> AllLODSignificances;
1374 Объявляет — auto UniqueInsertOrdered = [&AllLODSignificances](const float Significance) { int i = 0; for (; i < AllLODSignificances.Num(); ++i) { // I did not use epsilon check here on purpose, because it will make it hard later meshes inside. if (Significance == AllLODSignificances[i]) { return; } if (AllLODSignificances[i] > Significance) { break; } } AllLODSignificances.Insert(Significance, i); };
1391 Перебор — for (const FMassSkinnedMeshInstanceVisualizationMeshDesc& MeshDesc : Info.Desc.Meshes)
1393   Вызывает UniqueInsertOrdered(MeshDesc.MinLODSignificance)
1394   Вызывает UniqueInsertOrdered(MeshDesc.MaxLODSignificance)
1397 Если (AllLODSignificances.Num() > 1)
1399   Вызывает Info.LODSignificanceRanges.SetNum(AllLODSignificances.Num() - 1)
1400   Цикл — for (int RangeIndex = 0; RangeIndex < Info.LODSignificanceRanges.Num(); ++RangeIndex)
1402     Объявляет — FMassLODInstancedSkinnedMeshSignificanceRange& Range = Info.LODSignificanceRanges[RangeIndex];
1403     Записывает в Range.MinSignificance значение AllLODSignificances[RangeIndex]
1404     Записывает в Range.MaxSignificance значение AllLODSignificances[RangeIndex + 1]
1405     Записывает в Range.InstancedSkinnedMeshSharedDataPtr значение &InstancedSkinnedMeshComponentSharedData
1407     Цикл — for (int MeshIndex = 0; MeshIndex < Info.Desc.Meshes.Num(); ++MeshIndex)
1409       Объявляет — const FMassSkinnedMeshInstanceVisualizationMeshDesc& SkinnedMeshDesc = Info.Desc.Meshes[MeshIndex];
1410       Объявляет — const bool bAddMeshInRange = (Range.MinSignificance >= SkinnedMeshDesc.MinLODSignificance && Range.MinSignificance < SkinnedMeshDesc.MaxLODSignificance);
1411       Если (bAddMeshInRange)
1413         Вызывает checkf(MeshRefKeys.IsValidIndex(MeshIndex) && MeshRefKeys[MeshIndex] , TEXT("We don't expect receiving null ISMCs at this point"))
1415         Вызывает Range.SkinnedMeshComponentRefs.Add(MeshRefKeys[MeshIndex])
1416         Вызывает Range.SourceDescMeshIndices.Add(MeshIndex)
```

<a id="sym-665237"></a>

## UMassVisualizationComponent::BuildLODSignificanceForInstancedSkinnedMeshInfo::__anon1c077d860402

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 1375 · function

```
UMassVisualizationComponent::BuildLODSignificanceForInstancedSkinnedMeshInfo::__anon1c077d860402(const float Significance)
```

Лямбда AST · строки 1375–1390

```
1374 Захват лямбды — [&AllLODSignificances]
1376 Объявляет — int i = 0;
1377 Цикл — for (; i < AllLODSignificances.Num(); ++i)
1380   Если (Significance == AllLODSignificances[i])
1382     Завершает вызов без значения
1384   Если (AllLODSignificances[i] > Significance)
1386     Выходит из ближайшего цикла или switch — break;
1389 Вызывает AllLODSignificances.Insert(Significance, i)
```

<a id="sym-665238"></a>

## UMassVisualizationComponent::AddInstancedSkinnedMeshInfo

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 1423 · function

```
FSkinnedMeshInstanceVisualizationDescHandle UMassVisualizationComponent::AddInstancedSkinnedMeshInfo(const FSkinnedMeshInstanceVisualizationDesc & Desc)
```

AST · строки 1423–1438

```
1425 Объявляет — FSkinnedMeshInstanceVisualizationDescHandle Handle;
1426 Если (InstancedSkinnedMeshInfosFreeIndices.Num() > 0)
1428   Записывает в Handle значение InstancedSkinnedMeshInfosFreeIndices.Pop(EAllowShrinking::No)
1429   Операция — new(&InstancedSkinnedMeshInfos[Handle.ToIndex()]) FMassInstancedSkinnedMeshInfo(Desc)
1431 Иначе
1433   Объявляет — int32 AddedInfoIndex = InstancedSkinnedMeshInfos.Emplace(Desc);
1434   Записывает в Handle значение FSkinnedMeshInstanceVisualizationDescHandle(AddedInfoIndex)
1437 Возвращает Handle
```

<a id="sym-665239"></a>

## FMassLODInstancedSkinnedMeshSignificanceRange::AddBatchedTransform

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 1440 · function

```
void FMassLODInstancedSkinnedMeshSignificanceRange::AddBatchedTransform(const FMassEntityHandle EntityHandle,const FTransform & Transform,const FTransform & PrevTransform,TConstArrayView<FInstancedSkinnedMeshComponentSharedDataKey> ExcludeMeshRefs)
```

AST · строки 1440–1458

```
1442 Вызывает check(InstancedSkinnedMeshSharedDataPtr)
1443 Цикл — for (int32 MeshIndex = 0; MeshIndex < SkinnedMeshComponentRefs.Num(); ++MeshIndex)
1445   Если (ExcludeMeshRefs.Contains(SkinnedMeshComponentRefs[MeshIndex]))
1447     Переходит к следующей итерации — continue;
1450   Если (FMassInstancedSkinnedMeshComponentSharedData* SharedData = InstancedSkinnedMeshSharedDataPtr->GetAndMarkDirty(SkinnedMeshComponentRefs[MeshIndex]))
1452     Вызывает SharedData->EntitiesRequiringUpdate.Add(EntityHandle)
1454     Вызывает SharedData->MeshInstanceTransforms.Add(SharedData->LocalTransform * Transform)
1455     Вызывает SharedData->MeshInstancePrevTransforms.Add(SharedData->LocalTransform * PrevTransform)
```

<a id="sym-665240"></a>

## FMassLODInstancedSkinnedMeshSignificanceRange::AddBatchedAnimationData

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 1460 · function

```
void FMassLODInstancedSkinnedMeshSignificanceRange::AddBatchedAnimationData(const FMassEntityHandle EntityHandle,FAnimSequenceTrackAutoPlayData AnimationData,TConstArrayView<FInstancedSkinnedMeshComponentSharedDataKey> ExcludeMeshRefs)
```

AST · строки 1460–1475

```
1462 Вызывает check(InstancedSkinnedMeshSharedDataPtr)
1463 Цикл — for (int32 MeshIndex = 0; MeshIndex < SkinnedMeshComponentRefs.Num(); ++MeshIndex)
1465   Если (ExcludeMeshRefs.Contains(SkinnedMeshComponentRefs[MeshIndex]))
1467     Переходит к следующей итерации — continue;
1470   Если (FMassInstancedSkinnedMeshComponentSharedData* SharedData = InstancedSkinnedMeshSharedDataPtr->GetAndMarkDirty(SkinnedMeshComponentRefs[MeshIndex]))
1472     Вызывает SharedData->MeshInstanceAnimationData.Add(AnimationData)
```

<a id="sym-665241"></a>

## FMassLODInstancedSkinnedMeshSignificanceRange::AddBatchedCustomDataFloats

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 1477 · function

```
void FMassLODInstancedSkinnedMeshSignificanceRange::AddBatchedCustomDataFloats(const TArray<float> & CustomFloats,const TArray<FInstancedSkinnedMeshComponentSharedDataKey> & ExcludeMeshRefs)
```

AST · строки 1477–1492

```
1479 Вызывает check(InstancedSkinnedMeshSharedDataPtr)
1480 Цикл — for (int32 MeshIndex = 0; MeshIndex < SkinnedMeshComponentRefs.Num(); ++MeshIndex)
1482   Если (ExcludeMeshRefs.Contains(SkinnedMeshComponentRefs[MeshIndex]))
1484     Переходит к следующей итерации — continue;
1487   Если (FMassInstancedSkinnedMeshComponentSharedData* SharedData = InstancedSkinnedMeshSharedDataPtr->GetAndMarkDirty(SkinnedMeshComponentRefs[MeshIndex]))
1489     Вызывает SharedData->MeshInstanceCustomFloats.Append(CustomFloats)
```

<a id="sym-665242"></a>

## FMassLODInstancedSkinnedMeshSignificanceRange::AddBatchedCustomDataFloats

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 1494 · function

```
void FMassLODInstancedSkinnedMeshSignificanceRange::AddBatchedCustomDataFloats(TConstArrayView<TArray<float>> PerMeshFloats,const TArray<FInstancedSkinnedMeshComponentSharedDataKey> & ExcludeMeshRefs)
```

AST · строки 1494–1518

```
1496 Вызывает check(InstancedSkinnedMeshSharedDataPtr)
1497 Вызывает check(SourceDescMeshIndices.Num() == SkinnedMeshComponentRefs.Num())
1499 Цикл — for (int32 RangeMeshIndex = 0; RangeMeshIndex < SkinnedMeshComponentRefs.Num(); ++RangeMeshIndex)
1501   Объявляет — const FInstancedSkinnedMeshComponentSharedDataKey& MeshKey = SkinnedMeshComponentRefs[RangeMeshIndex];
1502   Если (ExcludeMeshRefs.Contains(MeshKey))
1504     Переходит к следующей итерации — continue;
1507   Объявляет — const int32 SourceIdx = SourceDescMeshIndices[RangeMeshIndex];
1508   Если (!PerMeshFloats.IsValidIndex(SourceIdx) || PerMeshFloats[SourceIdx].IsEmpty())
1510     Переходит к следующей итерации — continue;
1513   Если (FMassInstancedSkinnedMeshComponentSharedData* SharedData = InstancedSkinnedMeshSharedDataPtr->GetAndMarkDirty(MeshKey))
1515     Вызывает SharedData->MeshInstanceCustomFloats.Append(PerMeshFloats[SourceIdx])
```

<a id="sym-665243"></a>

## FMassLODInstancedSkinnedMeshSignificanceRange::AddInstance

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 1520 · function

```
void FMassLODInstancedSkinnedMeshSignificanceRange::AddInstance(const FMassEntityHandle EntityHandle,const FTransform & Transform)
```

AST · строки 1520–1535

```
1522 Вызывает check(InstancedSkinnedMeshSharedDataPtr)
1523 Цикл — for (int32 MeshIndex = 0; MeshIndex < SkinnedMeshComponentRefs.Num(); ++MeshIndex)
1525   Если (FMassInstancedSkinnedMeshComponentSharedData* SharedData = InstancedSkinnedMeshSharedDataPtr->GetAndMarkDirty(SkinnedMeshComponentRefs[MeshIndex]))
1527     Вызывает SharedData->EntitiesRequiringUpdate.Add(EntityHandle)
1529     Объявляет — FTransform AdjustedTransform{ SharedData->LocalTransform * Transform };
1531     Вызывает SharedData->MeshInstanceTransforms.Add(AdjustedTransform)
1532     Вызывает SharedData->MeshInstancePrevTransforms.Add(AdjustedTransform)
```

<a id="sym-665244"></a>

## FMassLODInstancedSkinnedMeshSignificanceRange::RemoveInstance

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 1537 · function

```
void FMassLODInstancedSkinnedMeshSignificanceRange::RemoveInstance(const FMassEntityHandle EntityHandle)
```

AST · строки 1537–1547

```
1539 Вызывает check(InstancedSkinnedMeshSharedDataPtr)
1540 Цикл — for (int32 MeshIndex = 0; MeshIndex < SkinnedMeshComponentRefs.Num(); ++MeshIndex)
1542   Если (FMassInstancedSkinnedMeshComponentSharedData* SharedData = InstancedSkinnedMeshSharedDataPtr->GetAndMarkDirty(SkinnedMeshComponentRefs[MeshIndex]))
1544     Вызывает SharedData->EntitiesRequiringRemoval.Add(EntityHandle)
```

<a id="sym-665245"></a>

## FMassLODInstancedSkinnedMeshSignificanceRange::WriteCustomDataFloatsAtStartIndex

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationComponent.cpp, строка 1549 · function

```
void FMassLODInstancedSkinnedMeshSignificanceRange::WriteCustomDataFloatsAtStartIndex(int32 MeshIndex,const TArrayView<float> & CustomFloats,const int32 FloatsPerInstance,const int32 StartFloatIndex,const TArray<FInstancedSkinnedMeshComponentSharedDataKey> & ExcludeMeshRefs)
```

AST · строки 1549–1572

```
1551 Вызывает check(InstancedSkinnedMeshSharedDataPtr)
1552 Если (SkinnedMeshComponentRefs.IsValidIndex(MeshIndex))
1554   Если (ExcludeMeshRefs.Contains(SkinnedMeshComponentRefs[MeshIndex]))
1556     Завершает вызов без значения
1559   Если (FMassInstancedSkinnedMeshComponentSharedData* SharedData = InstancedSkinnedMeshSharedDataPtr->GetAndMarkDirty(SkinnedMeshComponentRefs[MeshIndex]))
1561     Объявляет — const int32 StartIndex = FloatsPerInstance * SharedData->WriteIterator + StartFloatIndex;
1563     Вызывает ensure(SharedData->MeshInstanceCustomFloats.Num() >= StartIndex + CustomFloats.Num())
1565     Цикл — for (int CustomFloatIdx = 0; CustomFloatIdx < CustomFloats.Num(); CustomFloatIdx++)
1567       Записывает в SharedData->MeshInstanceCustomFloats[StartIndex + CustomFloatIdx] значение CustomFloats[CustomFloatIdx]
1569     Операция — SharedData->WriteIterator++
```

<a id="sym-665246"></a>

## UMassVisualizationLODProcessor::UMassVisualizationLODProcessor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationLODProcessor.cpp, строка 11 · function

```
UMassVisualizationLODProcessor::UMassVisualizationLODProcessor()
```

AST · строки 11–17

```
13 Записывает в bAutoRegisterWithProcessingPhases значение false
15 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::LOD
16 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::LODCollector)
```

<a id="sym-665247"></a>

## UMassVisualizationLODProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationLODProcessor.cpp, строка 19 · function

```
void UMassVisualizationLODProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 19–51

```
21 Объявляет — FMassEntityQuery BaseQuery(EntityManager);
22 Вызывает BaseQuery.AddTagRequirement<FMassVisualizationLODProcessorTag>(EMassFragmentPresence::All)
23 Вызывает BaseQuery.AddRequirement<FMassViewerInfoFragment>(EMassFragmentAccess::ReadOnly)
24 Вызывает BaseQuery.AddRequirement<FMassRepresentationLODFragment>(EMassFragmentAccess::ReadWrite)
25 Вызывает BaseQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
26 Вызывает BaseQuery.AddConstSharedRequirement<FMassVisualizationLODParameters>()
27 Вызывает BaseQuery.AddSharedRequirement<FMassVisualizationLODSharedFragment>(EMassFragmentAccess::ReadWrite)
29 Записывает в CloseEntityQuery значение BaseQuery
30 Вызывает CloseEntityQuery.AddTagRequirement<FMassVisibilityCulledByDistanceTag>(EMassFragmentPresence::None)
31 Вызывает CloseEntityQuery.RegisterWithProcessor(*this)
33 Записывает в CloseEntityAdjustDistanceQuery значение CloseEntityQuery
34 Вызывает CloseEntityAdjustDistanceQuery.SetChunkFilter([](const FMassExecutionContext& Context) { const FMassVisualizationLODSharedFragment& LODSharedFragment = Context.GetSharedFragment<FMassVisualizationLODSharedFragment>(); return LODSharedFragment.bHasAdjustedDistancesFromCount; })
39 Вызывает CloseEntityAdjustDistanceQuery.RegisterWithProcessor(*this)
41 Записывает в FarEntityQuery значение BaseQuery
42 Вызывает FarEntityQuery.AddTagRequirement<FMassVisibilityCulledByDistanceTag>(EMassFragmentPresence::All)
43 Вызывает FarEntityQuery.AddChunkRequirement<FMassVisualizationChunkFragment>(EMassFragmentAccess::ReadOnly)
44 Вызывает FarEntityQuery.SetChunkFilter(&FMassVisualizationChunkFragment::ShouldUpdateVisualizationForChunk)
45 Вызывает FarEntityQuery.RegisterWithProcessor(*this)
47 Записывает в DebugEntityQuery значение BaseQuery
48 Вызывает DebugEntityQuery.RegisterWithProcessor(*this)
50 Вызывает ProcessorRequirements.AddSubsystemRequirement<UMassLODSubsystem>(EMassFragmentAccess::ReadOnly)
```

<a id="sym-665248"></a>

## UMassVisualizationLODProcessor::ConfigureQueries::__anon3a33e2720102

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationLODProcessor.cpp, строка 35 · function

```
UMassVisualizationLODProcessor::ConfigureQueries::__anon3a33e2720102(const FMassExecutionContext& Context)
```

Лямбда AST · строки 35–38

```
34 Захват лямбды — []
36 Объявляет — const FMassVisualizationLODSharedFragment& LODSharedFragment = Context.GetSharedFragment<FMassVisualizationLODSharedFragment>();
37 Возвращает LODSharedFragment.bHasAdjustedDistancesFromCount
```

<a id="sym-665249"></a>

## UMassVisualizationLODProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationLODProcessor.cpp, строка 53 · function

```
void UMassVisualizationLODProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST с фрагментами · строки 53–144

```
55 Если (bForceOFFLOD)
57   Вызывает CloseEntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { FMassVisualizationLODSharedFragment& LODSharedFragment = Context.GetMutableSharedFragment<FMassVisualizationLODSharedFragment>(); TArrayView<FMassRepresentationLODFragment> RepresentationLODList = Context.GetMutableFragmentView<FMassRepresentationLODFragment>(); LODSharedFragment.LODCalculator.ForceOffLOD(Context, RepresentationLODList); })
63   Завершает вызов без значения
67 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(PrepareExecution) const
68 Объявляет — UMassLODSubsystem& LODSubsystem = Context.GetSubsystemChecked<UMassLODSubsystem>();
69 Объявляет — const TArray<FViewerInfo>& Viewers = LODSubsystem.GetViewers();
70 Вызывает EntityManager.ForEachSharedFragment<FMassVisualizationLODSharedFragment>([this, &Viewers](FMassVisualizationLODSharedFragment& LODSharedFragment) { if (FilterTag == LODSharedFragment.FilterTag) { LODSharedFragment.LODCalculator.PrepareExecution(Viewers); } })
80 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CalculateLOD)
82 Объявляет — auto CalculateLOD = [this](FMassExecutionContext& Context) { FMassVisualizationLODSharedFragment& LODSharedFragment = Context.GetMutableSharedFragment<FMassVisualizationLODSharedFragment>(); TArrayView<FMassRepresentationLODFragment> RepresentationLODList = Context.GetMutableFragmentView<FMassRepresentationLODFragment>(); TConstArrayView<FMassViewerInfoFragment> ViewerInfoList = Context.GetFragmentView<FMassViewerInfoFragment>(); LODSharedFragment.LODCalculator.CalculateLOD(Context, ViewerInfoList, RepresentationLODList); };
89 Вызывает CloseEntityQuery.ForEachEntityChunk(Context, CalculateLOD)
90 Вызывает FarEntityQuery.ForEachEntityChunk(Context, CalculateLOD)
93 Если (bDoAdjustmentFromCount)
95   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AdjustDistanceAndLODFromCount)
96   Вызывает EntityManager.ForEachSharedFragment<FMassVisualizationLODSharedFragment>([this](FMassVisualizationLODSharedFragment& LODSharedFragment) { if (FilterTag == LODSharedFragment.FilterTag) { LODSharedFragment.bHasAdjustedDistancesFromCount = LODSharedFragment.LODCalculator.AdjustDistancesFromCount(); } })
104   Вызывает CloseEntityAdjustDistanceQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { FMassVisualizationLODSharedFragment& LODSharedFragment = Context.GetMutableSharedFragment<FMassVisualizationLODSharedFragment>(); TConstArrayView<FMassViewerInfoFragment> ViewerInfoList = Context.GetFragmentView<FMassViewerInfoFragment>(); TArrayView<FMassRepresentationLODFragment> RepresentationLODList = Context.GetMutableFragmentView<FMassRepresentationLODFragment>(); LODSharedFragment.LODCalculator.AdjustLODFromCount(Context, ViewerInfoList, RepresentationLODList); })
114 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
116   Если (UE::Mass::Representation::Debug::DebugRepresentationLOD == 1 || UE::Mass::Representation::Debug::DebugRepresentationLOD >= 3)
118     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DebugDisplayLOD)
120     Если (UWorld* DebugDrawingWorld = UE::Mass::Debug::GetDebugDrawWorld(Context))
122       Вызывает DebugEntityQuery.ForEachEntityChunk(Context, [DebugDrawingWorld](FMassExecutionContext& Context) { FMassVisualizationLODSharedFragment& LODSharedFragment = Context.GetMutableSharedFragment<FMassVisualizationLODSharedFragment>(); TConstArrayView<FMassRepresentationLODFragment> RepresentationLODList = Context.GetFragmentView<FMassRepresentationLODFragment>(); TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>(); LODSharedFragment.LODCalculator.DebugDisplaySignificantLOD(Context, RepresentationLODList, TransformList, DebugDrawingWorld, UE::Mass::Representation::Debug::DebugRepresentationLODMaxSignificance); })
132   Если (UE::Mass::Representation::Debug::DebugRepresentationLOD >= 2)
134     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VisLogLOD)
135     Вызывает DebugEntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { FMassVisualizationLODSharedFragment& LODSharedFragment = Context.GetMutableSharedFragment<FMassVisualizationLODSharedFragment>(); TConstArrayView<FMassRepresentationLODFragment> RepresentationLODList = Context.GetFragmentView<FMassRepresentationLODFragment>(); TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>(); LODSharedFragment.LODCalculator.VisLogSignificantLOD(Context, RepresentationLODList, TransformList, this, UE::Mass::Representation::Debug::DebugRepresentationLODMaxSignificance); })
```

<a id="sym-665250"></a>

## UMassVisualizationLODProcessor::Execute::__anon3a33e2720202

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationLODProcessor.cpp, строка 58 · function

```
UMassVisualizationLODProcessor::Execute::__anon3a33e2720202(FMassExecutionContext& Context)
```

Лямбда AST · строки 58–62

```
57 Захват лямбды — [this]
59 Объявляет — FMassVisualizationLODSharedFragment& LODSharedFragment = Context.GetMutableSharedFragment<FMassVisualizationLODSharedFragment>();
60 Объявляет — TArrayView<FMassRepresentationLODFragment> RepresentationLODList = Context.GetMutableFragmentView<FMassRepresentationLODFragment>();
61 Вызывает LODSharedFragment.LODCalculator.ForceOffLOD(Context, RepresentationLODList)
```

<a id="sym-665251"></a>

## UMassVisualizationLODProcessor::Execute::__anon3a33e2720302

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationLODProcessor.cpp, строка 71 · function

```
UMassVisualizationLODProcessor::Execute::__anon3a33e2720302(FMassVisualizationLODSharedFragment& LODSharedFragment)
```

Лямбда AST · строки 71–76

```
70 Захват лямбды — [this, &Viewers]
72 Если (FilterTag == LODSharedFragment.FilterTag)
74   Вызывает LODSharedFragment.LODCalculator.PrepareExecution(Viewers)
```

<a id="sym-665252"></a>

## UMassVisualizationLODProcessor::Execute::__anon3a33e2720402

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationLODProcessor.cpp, строка 83 · function

```
UMassVisualizationLODProcessor::Execute::__anon3a33e2720402(FMassExecutionContext& Context)
```

Лямбда AST · строки 83–88

```
82 Захват лямбды — [this]
84 Объявляет — FMassVisualizationLODSharedFragment& LODSharedFragment = Context.GetMutableSharedFragment<FMassVisualizationLODSharedFragment>();
85 Объявляет — TArrayView<FMassRepresentationLODFragment> RepresentationLODList = Context.GetMutableFragmentView<FMassRepresentationLODFragment>();
86 Объявляет — TConstArrayView<FMassViewerInfoFragment> ViewerInfoList = Context.GetFragmentView<FMassViewerInfoFragment>();
87 Вызывает LODSharedFragment.LODCalculator.CalculateLOD(Context, ViewerInfoList, RepresentationLODList)
```

<a id="sym-665253"></a>

## UMassVisualizationLODProcessor::Execute::__anon3a33e2720502

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationLODProcessor.cpp, строка 97 · function

```
UMassVisualizationLODProcessor::Execute::__anon3a33e2720502(FMassVisualizationLODSharedFragment& LODSharedFragment)
```

Лямбда AST · строки 97–102

```
96 Захват лямбды — [this]
98 Если (FilterTag == LODSharedFragment.FilterTag)
100   Записывает в LODSharedFragment.bHasAdjustedDistancesFromCount значение LODSharedFragment.LODCalculator.AdjustDistancesFromCount()
```

<a id="sym-665254"></a>

## UMassVisualizationLODProcessor::Execute::__anon3a33e2720602

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationLODProcessor.cpp, строка 105 · function

```
UMassVisualizationLODProcessor::Execute::__anon3a33e2720602(FMassExecutionContext& Context)
```

Лямбда AST · строки 105–110

```
104 Захват лямбды — [this]
106 Объявляет — FMassVisualizationLODSharedFragment& LODSharedFragment = Context.GetMutableSharedFragment<FMassVisualizationLODSharedFragment>();
107 Объявляет — TConstArrayView<FMassViewerInfoFragment> ViewerInfoList = Context.GetFragmentView<FMassViewerInfoFragment>();
108 Объявляет — TArrayView<FMassRepresentationLODFragment> RepresentationLODList = Context.GetMutableFragmentView<FMassRepresentationLODFragment>();
109 Вызывает LODSharedFragment.LODCalculator.AdjustLODFromCount(Context, ViewerInfoList, RepresentationLODList)
```

<a id="sym-665255"></a>

## UMassVisualizationLODProcessor::Execute::__anon3a33e2720702

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationLODProcessor.cpp, строка 123 · function

```
UMassVisualizationLODProcessor::Execute::__anon3a33e2720702(FMassExecutionContext& Context)
```

Лямбда AST · строки 123–128

```
122 Захват лямбды — [DebugDrawingWorld]
124 Объявляет — FMassVisualizationLODSharedFragment& LODSharedFragment = Context.GetMutableSharedFragment<FMassVisualizationLODSharedFragment>();
125 Объявляет — TConstArrayView<FMassRepresentationLODFragment> RepresentationLODList = Context.GetFragmentView<FMassRepresentationLODFragment>();
126 Объявляет — TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>();
127 Вызывает LODSharedFragment.LODCalculator.DebugDisplaySignificantLOD(Context, RepresentationLODList, TransformList, DebugDrawingWorld, UE::Mass::Representation::Debug::DebugRepresentationLODMaxSignificance)
```

<a id="sym-665256"></a>

## UMassVisualizationLODProcessor::Execute::__anon3a33e2720802

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationLODProcessor.cpp, строка 136 · function

```
UMassVisualizationLODProcessor::Execute::__anon3a33e2720802(FMassExecutionContext& Context)
```

Лямбда AST · строки 136–141

```
135 Захват лямбды — [this]
137 Объявляет — FMassVisualizationLODSharedFragment& LODSharedFragment = Context.GetMutableSharedFragment<FMassVisualizationLODSharedFragment>();
138 Объявляет — TConstArrayView<FMassRepresentationLODFragment> RepresentationLODList = Context.GetFragmentView<FMassRepresentationLODFragment>();
139 Объявляет — TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>();
140 Вызывает LODSharedFragment.LODCalculator.VisLogSignificantLOD(Context, RepresentationLODList, TransformList, this, UE::Mass::Representation::Debug::DebugRepresentationLODMaxSignificance)
```

<a id="sym-665257"></a>

## UMassVisualizationTrait::UMassVisualizationTrait

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationTrait.cpp, строка 26 · function

```
UMassVisualizationTrait::UMassVisualizationTrait()
```

AST · строки 26–56

```
28 Записывает в RepresentationSubsystemClass значение UMassRepresentationSubsystem::StaticClass()
30 Записывает в Params.RepresentationActorManagementClass значение UMassRepresentationActorManagement::StaticClass()
31 Записывает в Params.LODRepresentation[EMassLOD::High] значение EMassRepresentationType::HighResSpawnedActor
32 Записывает в Params.LODRepresentation[EMassLOD::Medium] значение EMassRepresentationType::LowResSpawnedActor
33 Записывает в Params.LODRepresentation[EMassLOD::Low] значение EMassRepresentationType::StaticMeshInstance
34 Записывает в Params.LODRepresentation[EMassLOD::Off] значение EMassRepresentationType::None
36 Записывает в LODParams.BaseLODDistance[EMassLOD::High] значение 0.f
37 Записывает в LODParams.BaseLODDistance[EMassLOD::Medium] значение 1000.f
38 Записывает в LODParams.BaseLODDistance[EMassLOD::Low] значение 2500.f
39 Записывает в LODParams.BaseLODDistance[EMassLOD::Off] значение 10000.f
41 Записывает в LODParams.VisibleLODDistance[EMassLOD::High] значение 0.f
42 Записывает в LODParams.VisibleLODDistance[EMassLOD::Medium] значение 2000.f
43 Записывает в LODParams.VisibleLODDistance[EMassLOD::Low] значение 4000.f
44 Записывает в LODParams.VisibleLODDistance[EMassLOD::Off] значение 10000.f
46 Записывает в LODParams.LODMaxCount[EMassLOD::High] значение 50
47 Записывает в LODParams.LODMaxCount[EMassLOD::Medium] значение 100
48 Записывает в LODParams.LODMaxCount[EMassLOD::Low] значение 500
49 Записывает в LODParams.LODMaxCount[EMassLOD::Off] значение 0
51 Записывает в LODParams.BufferHysteresisOnDistancePercentage значение 10.0f
52 Записывает в LODParams.DistanceToFrustum значение 0.0f
53 Записывает в LODParams.DistanceToFrustumHysteresis значение 0.0f
55 Записывает в bAllowServerSideVisualization значение false
```

<a id="sym-665258"></a>

## UMassVisualizationTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationTrait.cpp, строка 58 · function

```
void UMassVisualizationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 58–154

```
61 Если (World.IsNetMode(NM_DedicatedServer) && !bAllowServerSideVisualization && !BuildContext.IsInspectingData())
64   Завершает вызов без значения
67 Вызывает BuildContext.RequireFragment<FMassViewerInfoFragment>()
68 Вызывает BuildContext.RequireFragment<FTransformFragment>()
69 Вызывает BuildContext.RequireFragment<FMassActorFragment>()
71 Объявляет — FMassEntityManager& EntityManager = UE::Mass::Utils::GetEntityManagerChecked(World);
73 Объявляет — UMassRepresentationSubsystem* RepresentationSubsystem = Cast<UMassRepresentationSubsystem>(World.GetSubsystemBase(RepresentationSubsystemClass));
74 Если (RepresentationSubsystem == nullptr && !BuildContext.IsInspectingData())
76   Вызывает UE_LOGF(LogMassRepresentation, Error, "Expecting a valid class for the representation subsystem")
77   Записывает в RepresentationSubsystem значение UWorld::GetSubsystem<UMassRepresentationSubsystem>(&World)
78   Вызывает check(RepresentationSubsystem)
81 Объявляет — FMassRepresentationSubsystemSharedFragment SubsystemSharedFragment;
82 Записывает в SubsystemSharedFragment.RepresentationSubsystem значение RepresentationSubsystem
83 Объявляет — FSharedStruct SubsystemFragment = EntityManager.GetOrCreateSharedFragment(SubsystemSharedFragment);
84 Вызывает BuildContext.AddSharedFragment(SubsystemFragment)
86 Если (!Params.RepresentationActorManagementClass)
88   Вызывает UE_LOGF(LogMassRepresentation, Error, "Expecting a valid class for the representation actor management")
91 Объявляет — FMassRepresentationFragment& RepresentationFragment = BuildContext.AddFragment_GetRef<FMassRepresentationFragment>();
92 Если (LIKELY(BuildContext.IsInspectingData() == false))
94   Записывает в RepresentationFragment.HighResTemplateActorIndex значение HighResTemplateActor.Get() ? RepresentationSubsystem->FindOrAddTemplateActor(HighResTemplateActor.Get()) : INDEX_NONE
95   Записывает в RepresentationFragment.LowResTemplateActorIndex значение LowResTemplateActor.Get() ? RepresentationSubsystem->FindOrAddTemplateActor(LowResTemplateActor.Get()) : INDEX_NONE
98 Объявляет — bool bStaticMeshDescriptionValid = StaticMeshInstanceDesc.IsValid();
99 Если (bStaticMeshDescriptionValid)
101   Если (bRegisterStaticMeshDesc && !BuildContext.IsInspectingData())
103     Записывает в RepresentationFragment.StaticMeshDescHandle значение RepresentationSubsystem->FindOrAddStaticMeshDesc(StaticMeshInstanceDesc)
104     Вызывает ensureMsgf(RepresentationFragment.StaticMeshDescHandle.IsValid() , TEXT("Expected to get a valid StaticMeshDescHandle since we already checked that StaticMeshInstanceDesc is valid"))
108     Записывает в bStaticMeshDescriptionValid значение RepresentationFragment.StaticMeshDescHandle.IsValid()
112 Объявляет — bool bSkinnedMeshDescriptionValid = SkinnedMeshInstanceDesc.IsValid();
113 Если (bSkinnedMeshDescriptionValid)
115   Если (!BuildContext.IsInspectingData())
117     Записывает в RepresentationFragment.SkinnedMeshDescHandle значение RepresentationSubsystem->FindOrAddSkinnedMeshVisualizationDesc(SkinnedMeshInstanceDesc)
118     Вызывает ensureMsgf(RepresentationFragment.SkinnedMeshDescHandle.IsValid() , TEXT("Expected to get a valid SkinnedMeshDescHandle since we already checked that SkinnedMeshInstanceDesc is valid"))
122     Записывает в bSkinnedMeshDescriptionValid значение RepresentationFragment.SkinnedMeshDescHandle.IsValid()
128 Объявляет — FConstSharedStruct ParamsFragment;
129 Если (bStaticMeshDescriptionValid && bSkinnedMeshDescriptionValid)
131   Записывает в ParamsFragment значение EntityManager.GetOrCreateConstSharedFragment(Params)
133 Иначе
135   Объявляет — FMassRepresentationParameters ParamsCopy = Params;
136   Вызывает SanitizeMeshParams(ParamsCopy, !bStaticMeshDescriptionValid, !bSkinnedMeshDescriptionValid)
137   Записывает в ParamsFragment значение EntityManager.GetOrCreateConstSharedFragment(ParamsCopy)
139 Вызывает ParamsFragment.Get<const FMassRepresentationParameters>().ComputeCachedValues()
140 Вызывает BuildContext.AddConstSharedFragment(ParamsFragment)
142 Объявляет — FConstSharedStruct LODParamsFragment = EntityManager.GetOrCreateConstSharedFragment(LODParams);
143 Вызывает BuildContext.AddConstSharedFragment(LODParamsFragment)
145 Объявляет — FSharedStruct LODSharedFragment = EntityManager.GetOrCreateSharedFragment<FMassVisualizationLODSharedFragment>(FConstStructView::Make(LODParams), LODParams);
146 Вызывает BuildContext.AddSharedFragment(LODSharedFragment)
148 Вызывает BuildContext.AddFragment<FMassRepresentationLODFragment>()
149 Вызывает BuildContext.AddTag<FMassVisibilityCulledByDistanceTag>()
150 Вызывает BuildContext.AddChunkFragment<FMassVisualizationChunkFragment>()
152 Вызывает BuildContext.AddTag<FMassVisualizationLODProcessorTag>()
153 Вызывает BuildContext.AddTag<FMassVisualizationProcessorTag>()
```

<a id="sym-665259"></a>

## UMassVisualizationTrait::SanitizeParams

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationTrait.cpp, строка 156 · function

```
void UMassVisualizationTrait::SanitizeParams(FMassRepresentationParameters & InOutParams,const bool bStaticMeshDeterminedInvalid) const
```

Передаёт управление SanitizeMeshParams с аргументами InOutParams, bStaticMeshDeterminedInvalid. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает SanitizeMeshParams(InOutParams, bStaticMeshDeterminedInvalid)
```

<a id="sym-665260"></a>

## UMassVisualizationTrait::SanitizeMeshParams

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationTrait.cpp, строка 161 · function

```
void UMassVisualizationTrait::SanitizeMeshParams(FMassRepresentationParameters & InOutParams,const bool bStaticMeshDeterminedInvalid,const bool bSkinnedMeshDeterminedInvalid) const
```

AST · строки 161–184

```
163 Если (bStaticMeshDeterminedInvalid)
165   Цикл — for (int32 LODIndex = 0; LODIndex < EMassLOD::Max; ++LODIndex)
167     Если (InOutParams.LODRepresentation[LODIndex] == EMassRepresentationType::StaticMeshInstance)
169       Записывает в InOutParams.LODRepresentation[LODIndex] значение EMassRepresentationType::None
174 Если (bSkinnedMeshDeterminedInvalid)
176   Цикл — for (int32 LODIndex = 0; LODIndex < EMassLOD::Max; ++LODIndex)
178     Если (InOutParams.LODRepresentation[LODIndex] == EMassRepresentationType::SkinnedMeshInstance)
180       Записывает в InOutParams.LODRepresentation[LODIndex] значение EMassRepresentationType::None
```

<a id="sym-665261"></a>

## UMassVisualizationTrait::Serialize

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationTrait.cpp, строка 186 · function

```
void UMassVisualizationTrait::Serialize(FArchive & Ar)
```

AST · строки 186–196

```
188 Вызывает Super::Serialize(Ar)
190 Ветка препроцессора — #if WITH_EDITOR
191   Если (GEditor && (Ar.IsLoading() || Ar.IsSaving()))
193     Вызывает ValidateParams()
```

<a id="sym-665262"></a>

## UMassVisualizationTrait::ValidateTemplate

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationTrait.cpp, строка 198 · function

```
bool UMassVisualizationTrait::ValidateTemplate(const FMassEntityTemplateBuildContext & BuildContext,const UWorld & World,FAdditionalTraitRequirements & OutTraitRequirements) const
```

AST · строки 198–207

```
200 Вызывает Super::ValidateTemplate(BuildContext, World, OutTraitRequirements)
202 Ветка препроцессора — #if WITH_EDITOR
203   Возвращает ValidateParams()
204   Ветка препроцессора — #else
205     Возвращает true
```

<a id="sym-665263"></a>

## UMassVisualizationTrait::ValidateParams

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationTrait.cpp, строка 210 · function

```
bool UMassVisualizationTrait::ValidateParams() const
```

AST · строки 210–238

```
212 Объявляет — bool bIssuesFound = false;
215 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
219   Если (bRequireValidStaticMeshInstanceDesc == true && StaticMeshInstanceDesc.IsValid() == false)
222     Цикл — for (int32 LODIndex = 0; LODIndex < EMassLOD::Max; ++LODIndex)
224       Если (Params.LODRepresentation[LODIndex] == EMassRepresentationType::StaticMeshInstance)
226         Записывает в bIssuesFound значение true
228         Вызывает UE_LOGF(LogMassRepresentation, Error, "Trait %ls is using StaticMeshInstance representation type for " "LODRepresentation[%ls] while the trait's StaticMeshInstanceDesc is not valid (has no Meshes). Entities " "won't be visible at this LOD level." , *GetPathName(), *UEnum::GetValueAsString(EMassLOD::Type(LODIndex)))
237 Возвращает !bIssuesFound
```

<a id="sym-665264"></a>

## UMassVisualizationTrait::PostEditChangeProperty

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizationTrait.cpp, строка 240 · function

```
void UMassVisualizationTrait::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 240–255

```
242 Объявляет — static const FName ParamsName = GET_MEMBER_NAME_CHECKED(UMassVisualizationTrait, Params);
243 Объявляет — static const FName StaticMeshDescriptionName = GET_MEMBER_NAME_CHECKED(UMassVisualizationTrait, StaticMeshInstanceDesc);
245 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
247 Если (PropertyChangedEvent.MemberProperty)
249   Объявляет — const FName PropName = PropertyChangedEvent.MemberProperty->GetFName();
250   Если (PropName == ParamsName || PropName == StaticMeshDescriptionName)
252     Вызывает ValidateParams()
```

<a id="sym-665265"></a>

## AMassVisualizer::AMassVisualizer

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/MassVisualizer.cpp, строка 8 · function

```
AMassVisualizer::AMassVisualizer()
```

AST · строки 8–18

```
10 Записывает в RootComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("SceneComp"))
11 Вызывает RootComponent->SetMobility(EComponentMobility::Static)
12 Записывает в VisComponent значение CreateDefaultSubobject<UMassVisualizationComponent>(TEXT("VisualizerComponent"))
15 Ветка препроцессора — #if WITH_EDITORONLY_DATA
16   Записывает в bListedInSceneOutliner значение false
```

<a id="sym-665266"></a>

## UE::Mass::LOD::Private::SetUpStationaryVisualizationTrait

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Private/StationaryVisualizationTraitUtils.h, строка 11 · prototype

```
void UE::Mass::LOD::Private::SetUpStationaryVisualizationTrait(const UMassEntityTraitBase & Trait,FMassEntityTemplateBuildContext & BuildContext,FStaticMeshInstanceVisualizationDesc & StaticMeshInstanceDesc)
```

[Разбор связанной реализации](symbols-0666.md#sym-665189)

<a id="sym-665267"></a>

## IMassRepresentationModule::Get

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/IMassRepresentationModule.h, строка 25 · function

```
IMassRepresentationModule & IMassRepresentationModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked<IMassRepresentationModule>( "MassRepresentation" )
```

<a id="sym-665268"></a>

## IMassRepresentationModule::IsAvailable

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/IMassRepresentationModule.h, строка 35 · function

```
bool IMassRepresentationModule::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "MassRepresentation" )
```

<a id="sym-665269"></a>

## UMassDistanceLODProcessor::UMassDistanceLODProcessor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassDistanceLODProcessor.h, строка 31 · prototype

```
UMassDistanceLODProcessor::UMassDistanceLODProcessor()
```

[Разбор связанной реализации](symbols-0666.md#sym-665083)

<a id="sym-665270"></a>

## UMassDistanceLODProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassDistanceLODProcessor.h, строка 36 · prototype

```
void UMassDistanceLODProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0666.md#sym-665084)

Комментарий исходника

```
Configure the owned FMassEntityQuery instances to express processor's requirements
```

<a id="sym-665271"></a>

## UMassDistanceLODProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassDistanceLODProcessor.h, строка 43 · prototype

```
void UMassDistanceLODProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0666.md#sym-665085)

Комментарий исходника

```
Execution method for this processor 
@param EntitySubsystem is the system to execute the lambdas on each entity chunk
@param Context is the execution context to be passed when executing the lambdas
```

<a id="sym-665272"></a>

## UMassDistanceLODProcessor::ForceOffLOD

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassDistanceLODProcessor.h, строка 49 · function

```
void UMassDistanceLODProcessor::ForceOffLOD(bool bForce)
```

Выполняет присваивание bForceOFFLOD из bForce. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–49

```
49 Записывает в bForceOFFLOD значение bForce
```

<a id="sym-665273"></a>

## UMassDistanceVisualizationTrait::UMassDistanceVisualizationTrait

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassDistanceVisualizationTrait.h, строка 23 · prototype

```
UE_API UMassDistanceVisualizationTrait::UMassDistanceVisualizationTrait()
```

[Разбор связанной реализации](symbols-0666.md#sym-665091)

<a id="sym-665274"></a>

## UMassDistanceVisualizationTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassDistanceVisualizationTrait.h, строка 25 · prototype

```
UE_API void UMassDistanceVisualizationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665092)

<a id="sym-665275"></a>

## UMassDistanceVisualizationTrait::DestroyTemplate

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassDistanceVisualizationTrait.h, строка 26 · prototype

```
UE_API void UMassDistanceVisualizationTrait::DestroyTemplate(const UWorld & World) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665093)

<a id="sym-665276"></a>

## UMassMovableVisualizationTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassMovableVisualizationTrait.h, строка 16 · prototype

```
UE_API void UMassMovableVisualizationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665094)

<a id="sym-665277"></a>

## UMassRepresentationActorManagement::GetSpawnPriority

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationActorManagement.h, строка 33 · prototype

```
UE_API float UMassRepresentationActorManagement::GetSpawnPriority(const FMassRepresentationLODFragment & Representation) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665095)

Комментарий исходника

```
Returns the spawn priority from the LOD
@param Representation is the type of enabling to do on this actor
```

<a id="sym-665278"></a>

## UMassRepresentationActorManagement::GetOrSpawnActor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationActorManagement.h, строка 47 · prototype

```
UE_API AActor * UMassRepresentationActorManagement::GetOrSpawnActor(UMassRepresentationSubsystem & RepresentationSubsystem,FMassEntityManager & EntityManager,const FMassEntityHandle MassAgent,const FTransform & Transform,const int16 TemplateActorIndex,FMassActorSpawnRequestHandle & InOutSpawnRequestHandle,const float Priority) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665096)

Комментарий исходника

```
Returns an actor of the template type and setup fragments values from it
@param RepresentationSubsystem to use to get or spawn the actor
@param EntityManager associated to the mass agent
@param MassAgent is the handle to the associated mass agent
@param ActorInfo is the fragment where we are going to store the actor pointer
@param Transform is the spatial information about where to spawn the actor
@param TemplateActorIndex is the index of the type fetched with UMassRepresentationSubsystem::FindOrAddTemplateActor()
@param SpawnRequestHandle (in/out) In: previously requested spawn Out: newly requested spawn
@param Priority of this spawn request in comparison with the others, lower value means higher priority
@return the actor spawned
```

<a id="sym-665279"></a>

## UMassRepresentationActorManagement::SetActorEnabled

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationActorManagement.h, строка 58 · prototype

```
UE_API void UMassRepresentationActorManagement::SetActorEnabled(const EMassActorEnabledType EnabledType,AActor & Actor,const int32 EntityIdx,FMassCommandBuffer & CommandBuffer) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665097)

Комментарий исходника

```
Enable/disable a spawned actor for a mass entity
@param EnabledType is the type of enabling to do on this actor
@param Actor is the actual actor to perform enabling type on
@param EntityIdx is the entity index currently processing
@param CommandBuffer to queue up anything that is thread sensitive
```

<a id="sym-665280"></a>

## UMassRepresentationActorManagement::TeleportActor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationActorManagement.h, строка 67 · prototype

```
UE_API void UMassRepresentationActorManagement::TeleportActor(const FTransform & Transform,AActor & Actor,FMassCommandBuffer & CommandBuffer) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665099)

Комментарий исходника

```
Teleports the actor at the specified transform by preserving its velocity and without collision.
The destination will be adjusted to fit an existing capsule.
@param Transform is the new actor's transform
@param Actor is the actual actor to teleport
@param CommandBuffer to queue up anything that is thread sensitive
```

<a id="sym-665281"></a>

## UMassRepresentationActorManagement::IsActorReadyForRepresentation

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationActorManagement.h, строка 94 · prototype

```
UE_API bool UMassRepresentationActorManagement::IsActorReadyForRepresentation(const AActor & Actor) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665101)

Комментарий исходника

```
Returns whether the given actor is ready to be used as the visual representation of a Mass entity.
The default implementation always returns true, preserving the original behavior of switching
the representation as soon as UWorld::SpawnActor returns. Game-side subclasses should override
this to keep the entity on its non-actor representation (typically StaticMeshInstance) while
an asynchronously streamed asset (SkeletalMesh, StaticMesh, ...) is still being loaded by the
spawned actor.

Called from UMassRepresentationProcessor::UpdateRepresentation: while this returns false the
actor stays disabled and the ISM/SkinnedMesh instance remains visible (via bIsWaitingForActorVisualReadiness).
The wait is bounded by the cvar ai.massrepresentation.MaxActorVisualReadinessWaitFrames; after that
cap the processor force-enables and logs a warning, so a buggy override doesn't strand entities.

The hook also fires for externally-owned actors (those hydrated by replication or other
non-Mass spawners) on the frame Mass first commits CurrentRepresentation to an actor type;
once committed those actors don't re-enter the spawn switch on subsequent frames, so
post-commit streaming changes are not gated.

Note on dedicated servers: signals like AActor::WasRecentlyRendered will never report true on
a server. Implementations should short-circuit to true when IsNetMode(NM_DedicatedServer) is
true, otherwise entities will never leave the default representation server-side.

@param Actor the just-spawned (or pre-existing externally-owned) actor under consideration
@return true once the actor is ready to represent the entity, false to keep waiting
```

<a id="sym-665282"></a>

## UMassRepresentationActorManagement::OnPreActorSpawn

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationActorManagement.h, строка 102 · prototype

```
UE_API void UMassRepresentationActorManagement::OnPreActorSpawn(const FMassActorSpawnRequestHandle & SpawnRequestHandle,FConstStructView SpawnRequest,TSharedRef<FMassEntityManager> EntityManager) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665102)

Комментарий исходника

```
Method that will be bound to a delegate called before the spawning of an actor to let the requester prepare it
@param SpawnRequestHandle the handle of the spawn request that is about to spawn
@param SpawnRequest of the actor that is about to spawn
@param EntityManager to use to retrieve the mass agent fragments
```

<a id="sym-665283"></a>

## UMassRepresentationActorManagement::OnPostActorSpawn

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationActorManagement.h, строка 111 · prototype

```
UE_API EMassActorSpawnRequestAction UMassRepresentationActorManagement::OnPostActorSpawn(const FMassActorSpawnRequestHandle & SpawnRequestHandle,FConstStructView SpawnRequest,TSharedRef<FMassEntityManager> EntityManager) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665103)

Комментарий исходника

```
Method that will be bound to a delegate used post-spawn to notify and let the requester configure the actor
@param SpawnRequestHandle the handle of the spawn request that was just spawned
@param SpawnRequest of the actor that just spawned
@param EntityManager to use to retrieve the mass agent fragments
@return The action to take on the spawn request, either keep it there or remove it.
```

<a id="sym-665284"></a>

## UMassRepresentationActorManagement::ReleaseAnyActorOrCancelAnySpawning

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationActorManagement.h, строка 122 · prototype

```
UE_API void UMassRepresentationActorManagement::ReleaseAnyActorOrCancelAnySpawning(FMassEntityManager & EntityManager,const FMassEntityHandle MassAgent,bool bImmediate=false)
```

[Разбор связанной реализации](symbols-0666.md#sym-665104)

Комментарий исходника

```
Static methods to Release an actor or cancel its spawning (calls ReleaseAnyActorOrCancelAnySpawning)
WARNING: This method will destroy the associated actor in any and by the same fact might also move the entity into a new archetype.
         So any reference to fragment might become invalid.
@param EntityManager to use to retrieve the mass agent fragments
@param MassAgent is the handle to the associated mass agent
@param bImmediate whether to perform the actor destruction immediately, otherwise it will be queued for processing later
@return True if actor was release or spawning request was canceled
```

<a id="sym-665285"></a>

## UMassRepresentationActorManagement::ReleaseAnyActorOrCancelAnySpawning

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationActorManagement.h, строка 136 · prototype

```
UE_API void UMassRepresentationActorManagement::ReleaseAnyActorOrCancelAnySpawning(UMassRepresentationSubsystem & RepresentationSubsystem,const FMassEntityHandle MassAgent,FMassActorFragment & ActorInfo,FMassRepresentationFragment & Representation,UMassActorSubsystem * ActorSubsystem=nullptr,bool bImmediate=false)
```

[Разбор связанной реализации](symbols-0666.md#sym-665105)

Комментарий исходника

```
static Release an actor or cancel its spawning
WARNING: This method will destroy the associated actor in any and by the same fact might also move the entity into a new archetype.
         So any reference to fragment might become invalid if you are not within the pipe execution
@param RepresentationSubsystem to use to release any actors or cancel spawning requests
@param MassAgent is the handle to the associated mass agent
@param ActorInfo is the fragment where we are going to store the actor pointer
@param Representation fragment containing the current and previous visual state
@param ActorSubsystem passed over to FMassActorFragment::ResetAndUpdateHandleMap, used to avoid fetching the subsystem
from UWorld every time.
@param bImmediate whether to perform the actor destruction immediately, otherwise it will be queued for processing later
```

<a id="sym-665286"></a>

## UMassConsumeInstancedSkinnedMeshAnimationProcessor::UMassConsumeInstancedSkinnedMeshAnimationProcessor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationAnimationProcessor.h, строка 24 · prototype

```
UE_API UMassConsumeInstancedSkinnedMeshAnimationProcessor::UMassConsumeInstancedSkinnedMeshAnimationProcessor()
```

[Разбор связанной реализации](symbols-0666.md#sym-665106)

<a id="sym-665287"></a>

## UMassConsumeInstancedSkinnedMeshAnimationProcessor::UpdateMeshAnimation

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationAnimationProcessor.h, строка 26 · prototype

```
UE_API void UMassConsumeInstancedSkinnedMeshAnimationProcessor::UpdateMeshAnimation(FMassEntityHandle EntityHandle,FMassInstancedSkinnedMeshInfo & MeshInfo,FAnimSequenceTrackAutoPlayData AnimationData,const float LODSignificance,const float PrevLODSignificance=-1.0f)
```

[Разбор связанной реализации](symbols-0666.md#sym-665110)

<a id="sym-665288"></a>

## UMassConsumeInstancedSkinnedMeshAnimationProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationAnimationProcessor.h, строка 31 · prototype

```
UE_API void UMassConsumeInstancedSkinnedMeshAnimationProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0666.md#sym-665107)

Комментарий исходника

```
UMassProcessor overrides begin
```

<a id="sym-665289"></a>

## UMassConsumeInstancedSkinnedMeshAnimationProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationAnimationProcessor.h, строка 33 · prototype

```
UE_API void UMassConsumeInstancedSkinnedMeshAnimationProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0666.md#sym-665108)

<a id="sym-665290"></a>

## UE::Mass::Representation::Debug::DebugDisplayRepresentation

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationDebug.h, строка 27 · prototype

```
void UE::Mass::Representation::Debug::DebugDisplayRepresentation(FMassExecutionContext & Context,TConstArrayView<FMassRepresentationLODFragment> RepresentationLODList,TConstArrayView<FMassRepresentationFragment> RepresentationList,TConstArrayView<FTransformFragment> LocationList,UWorld * World)
```

[Разбор связанной реализации](symbols-0666.md#sym-665111)

<a id="sym-665291"></a>

## UE::Mass::Representation::Debug::VisLogRepresentation

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationDebug.h, строка 29 · prototype

```
void UE::Mass::Representation::Debug::VisLogRepresentation(FMassExecutionContext & Context,TConstArrayView<FMassRepresentationLODFragment> RepresentationLODList,TConstArrayView<FMassRepresentationFragment> RepresentationList,TConstArrayView<FTransformFragment> LocationList,UObject * LogOwner)
```

[Разбор связанной реализации](symbols-0666.md#sym-665112)

<a id="sym-665292"></a>

## FMassRepresentationFragment::IsWaitingForActorVisualReadiness

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationFragments.h, строка 109 · function

```
bool FMassRepresentationFragment::IsWaitingForActorVisualReadiness() const
```

AST · строки 109–112

```
111 Возвращает bIsWaitingForActorVisualReadiness
```

<a id="sym-665293"></a>

## FMassRepresentationFragment::SetIsWaitingForActorVisualReadiness

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationFragments.h, строка 115 · function

```
void FMassRepresentationFragment::SetIsWaitingForActorVisualReadiness(const bool bNewValue)
```

AST · строки 115–119

```
117 Записывает в bIsWaitingForActorVisualReadiness значение bNewValue
118 Записывает в ActorVisualReadinessWaitFrames значение 0
```

<a id="sym-665294"></a>

## FMassRepresentationFragment::IncreaseActorVisualReadinessWaitFrames

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationFragments.h, строка 121 · function

```
void FMassRepresentationFragment::IncreaseActorVisualReadinessWaitFrames()
```

AST · строки 121–124

```
123 Записывает в ActorVisualReadinessWaitFrames значение static_cast<uint8>(FMath::Min(static_cast<int32>(ActorVisualReadinessWaitFrames + 1), MaxActorVisualReadinessWaitFrames))
```

<a id="sym-665295"></a>

## FMassRepresentationFragment::IsActorVisualRedinessTimedOut

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationFragments.h, строка 126 · function

```
bool FMassRepresentationFragment::IsActorVisualRedinessTimedOut(const int32 Limit) const
```

AST · строки 126–129

```
128 Возвращает static_cast<int32>(ActorVisualReadinessWaitFrames >= Limit)
```

<a id="sym-665296"></a>

## FMassRepresentationParameters::FMassRepresentationParameters

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationFragments.h, строка 165 · prototype

```
FMassRepresentationParameters::FMassRepresentationParameters()
```

Явное объявление · строки 165–165

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-665297"></a>

## FMassRepresentationParameters::ComputeCachedValues

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationFragments.h, строка 223 · prototype

```
void FMassRepresentationParameters::ComputeCachedValues() const
```

[Разбор связанной реализации](symbols-0666.md#sym-665299)

<a id="sym-665298"></a>

## FMassRepresentationParameters::Identical

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationFragments.h, строка 236 · function

```
bool FMassRepresentationParameters::Identical(const FMassRepresentationParameters * InOtherValue,uint32) const
```

AST с фрагментами · строки 236–252

```
238 Объявляет — constexpr size_t NumBytesToCompare = offsetof(FMassRepresentationParameters, NotVisibleUpdateRate) + sizeof(NotVisibleUpdateRate);
239 Объявляет — const int32 Result = FMemory::Memcmp(this, InOtherValue, NumBytesToCompare);
241 Возвращает Result == 0 // comparing bitfields separately since the padding might contain garbage && bForceActorRepresentationForExternalActors == InOtherValue->bForceActorRepresentationForExternalActors && bKeepLowResActors == InOtherValue->bKeepLowResActors && bKeepActorExtraFrame == InOtherValue->bKeepActorExtraFrame && bWaitForActorVisualReadiness == InOtherValue->bWaitForActorVisualReadiness && bSpreadFirstVisualizationUpdate == InOtherValue->bSpreadFirstVisualizationUpdate
248 Ветка препроцессора — #if WITH_EDITORONLY_DATA
249   Фрагмент с неоднозначным синтаксисом — && bCanModifyRepresentationActorManagementClass == InOtherValue->bCanModifyRepresentationActorManagementClass
251 Операция — ;
```

<a id="sym-665299"></a>

## FMassRepresentationParameters::ComputeCachedValues

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationFragments.h, строка 274 · function

```
void FMassRepresentationParameters::ComputeCachedValues() const
```

AST · строки 274–296

```
277 Цикл — for (int32 LOD = EMassLOD::High; LOD < EMassLOD::Max; LOD++)
280   Если (LODRepresentation[LOD] == EMassRepresentationType::HighResSpawnedActor || LODRepresentation[LOD] == EMassRepresentationType::LowResSpawnedActor)
283     Переходит к следующей итерации — continue;
286   Записывает в CachedDefaultRepresentationType значение LODRepresentation[LOD]
287   Выходит из ближайшего цикла или switch — break;
290 Записывает в CachedRepresentationActorManagement значение RepresentationActorManagementClass.GetDefaultObject()
291 Если (CachedRepresentationActorManagement == nullptr)
294   Записывает в CachedRepresentationActorManagement значение UMassRepresentationActorManagement::StaticClass()->GetDefaultObject<UMassRepresentationActorManagement>()
```

<a id="sym-665300"></a>

## FMassVisualizationLODSharedFragment::FMassVisualizationLODSharedFragment

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationFragments.h, строка 337 · prototype

```
FMassVisualizationLODSharedFragment::FMassVisualizationLODSharedFragment()
```

Явное объявление · строки 337–337

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-665301"></a>

## FMassVisualizationLODSharedFragment::FMassVisualizationLODSharedFragment

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationFragments.h, строка 338 · prototype

```
FMassVisualizationLODSharedFragment::FMassVisualizationLODSharedFragment(const FMassVisualizationLODParameters & LODParams)
```

[Разбор связанной реализации](symbols-0666.md#sym-665113)

<a id="sym-665302"></a>

## FMassDistanceLODSharedFragment::FMassDistanceLODSharedFragment

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationFragments.h, строка 380 · prototype

```
FMassDistanceLODSharedFragment::FMassDistanceLODSharedFragment()
```

Явное объявление · строки 380–380

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-665303"></a>

## FMassDistanceLODSharedFragment::FMassDistanceLODSharedFragment

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationFragments.h, строка 381 · prototype

```
FMassDistanceLODSharedFragment::FMassDistanceLODSharedFragment(const FMassDistanceLODParameters & LODParams)
```

[Разбор связанной реализации](symbols-0666.md#sym-665114)

<a id="sym-665304"></a>

## UE::Mass::Representation::ShouldKeepActorExtraFrame

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationProcessor.h, строка 27 · function

```
bool UE::Mass::Representation::ShouldKeepActorExtraFrame(const FMassRepresentationParameters & Params)
```

AST · строки 27–30

```
29 Возвращает bAllowKeepActorExtraFrame != 0 && Params.bKeepLowResActors && Params.bKeepActorExtraFrame
```

<a id="sym-665305"></a>

## UMassRepresentationProcessor::UMassRepresentationProcessor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationProcessor.h, строка 53 · prototype

```
UE_API UMassRepresentationProcessor::UMassRepresentationProcessor()
```

[Разбор связанной реализации](symbols-0666.md#sym-665119)

<a id="sym-665306"></a>

## UMassRepresentationProcessor::UpdateRepresentation

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationProcessor.h, строка 59 · prototype

```
UE_API void UMassRepresentationProcessor::UpdateRepresentation(FMassExecutionContext & Context,const FMassRepresentationUpdateParams & Params)
```

[Разбор связанной реализации](symbols-0666.md#sym-665121)

Комментарий исходника

```
Update representation type for each entity, must be called within a ForEachEntityChunk
@param Context of the execution from the entity sub system
```

<a id="sym-665307"></a>

## UMassRepresentationProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationProcessor.h, строка 64 · prototype

```
UE_API void UMassRepresentationProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0666.md#sym-665120)

Комментарий исходника

```
Configure the owned FMassEntityQuery instances to express processor's requirements
```

<a id="sym-665308"></a>

## UMassRepresentationProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationProcessor.h, строка 71 · prototype

```
UE_API void UMassRepresentationProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0666.md#sym-665123)

Комментарий исходника

```
Execution method for this processor 
@param EntityManager is the system to execute the lambdas on each entity chunk
@param Context is the execution context to be passed when executing the lambdas
```

<a id="sym-665309"></a>

## UMassRepresentationProcessor::ReleaseActorOrCancelSpawning

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationProcessor.h, строка 84 · prototype

```
UE_API bool UMassRepresentationProcessor::ReleaseActorOrCancelSpawning(UMassRepresentationSubsystem & RepresentationSubsystem,UMassActorSubsystem * MassActorSubsystem,const FMassEntityHandle MassAgent,FMassActorFragment & ActorInfo,const int16 TemplateActorIndex,FMassActorSpawnRequestHandle & SpawnRequestHandle,FMassCommandBuffer & CommandBuffer,const bool bCancelSpawningOnly=false)
```

[Разбор связанной реализации](symbols-0666.md#sym-665125)

Комментарий исходника

```
Release the actor to the subsystem, will only release it the actor or spawn request matches the template actor
@param RepresentationSubsystem to use to release the actor or cancel the spawning
@param MassAgent is the handle to the associated mass agent
@param ActorInfo is the fragment where we are going to store the actor pointer
@param TemplateActorIndex is the index of the type to release
@param SpawnRequestHandle (in/out) In: previously requested spawn to cancel if any
@param CommandBuffer to queue up anything that is thread sensitive
@param bCancelSpawningOnly tell to only cancel the existing spawning request and to not release the associated actor it any.
@return if the actor was release or the spawning was canceled.
```

<a id="sym-665310"></a>

## UMassVisualizationProcessor::UMassVisualizationProcessor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationProcessor.h, строка 111 · prototype

```
UE_API UMassVisualizationProcessor::UMassVisualizationProcessor()
```

[Разбор связанной реализации](symbols-0666.md#sym-665127)

<a id="sym-665311"></a>

## UMassVisualizationProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationProcessor.h, строка 116 · prototype

```
UE_API void UMassVisualizationProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0666.md#sym-665129)

Комментарий исходника

```
Configure the owned FMassEntityQuery instances to express processor's requirements
```

<a id="sym-665312"></a>

## UMassVisualizationProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationProcessor.h, строка 123 · prototype

```
UE_API void UMassVisualizationProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0666.md#sym-665132)

Комментарий исходника

```
Execution method for this processor
@param EntityManager is the system to execute the lambdas on each entity chunk
@param Context is the execution context to be passed when executing the lambdas
```

<a id="sym-665313"></a>

## UMassVisualizationProcessor::UpdateChunkVisibility

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationProcessor.h, строка 130 · prototype

```
UE_API FMassVisualizationChunkFragment & UMassVisualizationProcessor::UpdateChunkVisibility(FMassExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665130)

Комментарий исходника

```
Updates chunk visibility info for later chunk logic optimization
@param Context of the execution from the entity sub system
@return The visualization chunk fragment
```

<a id="sym-665314"></a>

## UMassVisualizationProcessor::UpdateEntityVisibility

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationProcessor.h, строка 140 · prototype

```
UE_API void UMassVisualizationProcessor::UpdateEntityVisibility(const FMassEntityHandle Entity,const FMassRepresentationFragment & Representation,const FMassRepresentationLODFragment & RepresentationLOD,FMassVisualizationChunkFragment & ChunkData,FMassCommandBuffer & CommandBuffer)
```

[Разбор связанной реализации](symbols-0666.md#sym-665131)

Комментарий исходника

```
Updates entity visibility tag for later chunk logic optimization
@param Entity of the entity to update visibility on
@param Representation fragment containing the current and previous visual state
@param RepresentationLOD fragment containing the visibility information
@param ChunkData is the visualization chunk fragment
@param CommandBuffer to queue up anything that is thread sensitive
```

<a id="sym-665315"></a>

## UMassVisualizationProcessor::UpdateVisualization

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationProcessor.h, строка 146 · prototype

```
UE_API void UMassVisualizationProcessor::UpdateVisualization(FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0666.md#sym-665128)

Комментарий исходника

```
Update representation and visibility for each entity, must be called within a ForEachEntityChunk
@param Context of the execution from the entity sub system
```

<a id="sym-665316"></a>

## UMassRepresentationFragmentDestructor::UMassRepresentationFragmentDestructor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationProcessor.h, строка 156 · prototype

```
UE_API UMassRepresentationFragmentDestructor::UMassRepresentationFragmentDestructor()
```

[Разбор связанной реализации](symbols-0666.md#sym-665134)

<a id="sym-665317"></a>

## UMassRepresentationFragmentDestructor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationProcessor.h, строка 159 · prototype

```
UE_API void UMassRepresentationFragmentDestructor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0666.md#sym-665135)

<a id="sym-665318"></a>

## UMassRepresentationFragmentDestructor::Execute

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationProcessor.h, строка 160 · prototype

```
UE_API void UMassRepresentationFragmentDestructor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0666.md#sym-665136)

<a id="sym-665319"></a>

## UMassRepresentationSubsystem::FindOrAddStaticMeshDesc

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 42 · prototype

```
FStaticMeshInstanceVisualizationDescHandle UMassRepresentationSubsystem::FindOrAddStaticMeshDesc(const FStaticMeshInstanceVisualizationDesc & Desc)
```

[Разбор связанной реализации](symbols-0666.md#sym-665138)

Комментарий исходника

```
Get the index of the static mesh visual type, will add a new one if does not exist  
@param Desc is the information for the static mesh that will be instantiated later via AddStaticMeshInstance()
@return The index of the static mesh type
```

<a id="sym-665320"></a>

## UMassRepresentationSubsystem::AddVisualDescWithISMComponent

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 49 · prototype

```
FStaticMeshInstanceVisualizationDescHandle UMassRepresentationSubsystem::AddVisualDescWithISMComponent(const FStaticMeshInstanceVisualizationDesc & Desc,UInstancedStaticMeshComponent & ISMComponent)
```

[Разбор связанной реализации](symbols-0666.md#sym-665139)

Комментарий исходника

```
Creates a dedicated visual type described by host Desc and ties ISMComponent to it.
@note this is a helper function for a common "single ISMComponent" case. Calls AddVisualDescWithISMComponents under the hood.
@return The index of the visual type
```

<a id="sym-665321"></a>

## UMassRepresentationSubsystem::AddVisualDescWithISMComponents

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 55 · prototype

```
FStaticMeshInstanceVisualizationDescHandle UMassRepresentationSubsystem::AddVisualDescWithISMComponents(const FStaticMeshInstanceVisualizationDesc & Desc,TArrayView<TObjectPtr<UInstancedStaticMeshComponent>> ISMComponents)
```

[Разбор связанной реализации](symbols-0666.md#sym-665140)

Комментарий исходника

```
Creates a dedicated visual type described by host Desc and ties given ISMComponents to it.
@return The index of the visual type
```

<a id="sym-665322"></a>

## UMassRepresentationSubsystem::GetISMCSharedDataForDescriptionIndex

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 60 · prototype

```
const FMassISMCSharedData * UMassRepresentationSubsystem::GetISMCSharedDataForDescriptionIndex(const int32 DescriptionIndex) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665141)

Комментарий исходника

```
Fetches FMassISMCSharedData indicated by DescriptionIndex, or nullptr if it's not a valid index
```

<a id="sym-665323"></a>

## UMassRepresentationSubsystem::GetISMCSharedDataForInstancedStaticMesh

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 65 · prototype

```
const FMassISMCSharedData * UMassRepresentationSubsystem::GetISMCSharedDataForInstancedStaticMesh(const UInstancedStaticMeshComponent * ISMC) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665142)

Комментарий исходника

```
Fetches FMassISMCSharedData indicated by an ISMC, or nullptr if the ISMC is not represented by any shared data.
```

<a id="sym-665324"></a>

## UMassRepresentationSubsystem::RemoveVisualDesc

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 71 · prototype

```
void UMassRepresentationSubsystem::RemoveVisualDesc(const FStaticMeshInstanceVisualizationDescHandle VisualizationHandle)
```

[Разбор связанной реализации](symbols-0666.md#sym-665143)

Комментарий исходника

```
Removes all data associated with a given VisualizationIndex. Note that this is safe to do only if there are no
entities relying on this index. No entity data patching will take place.
```

<a id="sym-665325"></a>

## UMassRepresentationSubsystem::GetMutableInstancedStaticMeshInfos

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 76 · prototype

```
FMassInstancedStaticMeshInfoArrayView UMassRepresentationSubsystem::GetMutableInstancedStaticMeshInfos()
```

[Разбор связанной реализации](symbols-0666.md#sym-665144)

Комментарий исходника

```
@return the array of all the static mesh instance component information
```

<a id="sym-665326"></a>

## UMassRepresentationSubsystem::DirtyStaticMeshInstances

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 79 · prototype

```
void UMassRepresentationSubsystem::DirtyStaticMeshInstances()
```

[Разбор связанной реализации](symbols-0666.md#sym-665146)

Комментарий исходника

```
Mark render state of the static mesh instances dirty
```

<a id="sym-665327"></a>

## UMassRepresentationSubsystem::FindOrAddTemplateActor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 86 · prototype

```
int16 UMassRepresentationSubsystem::FindOrAddTemplateActor(const TSubclassOf<AActor> & ActorClass)
```

[Разбор связанной реализации](symbols-0666.md#sym-665147)

Комментарий исходника

```
Store the template actor uniquely and return an index to it 
@param ActorClass is a template actor class we will need to spawn for an agent 
@return The index of the template actor type
```

<a id="sym-665328"></a>

## UMassRepresentationSubsystem::GetOrRequestSpawnActorFromTemplate

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 99 · prototype

```
AActor * UMassRepresentationSubsystem::GetOrRequestSpawnActorFromTemplate(const FMassEntityHandle MassAgent,const FTransform & Transform,const int16 TemplateActorIndex,FMassActorSpawnRequestHandle & InOutSpawnRequestHandle,float Priority=MAX_FLT,FMassActorPreSpawnDelegate ActorPreSpawnDelegate=FMassActorPreSpawnDelegate (),FMassActorPostSpawnDelegate ActorPostSpawnDelegate=FMassActorPostSpawnDelegate ())
```

[Разбор связанной реализации](symbols-0666.md#sym-665148)

Комментарий исходника

```
Get or spawn an actor from the TemplateActorIndex
@param MassAgent is the handle to the associated mass agent
@param Transform where to create this actor
@param TemplateActorIndex is the index of the type fetched with FindOrAddTemplateActor()
@param SpawnRequestHandle [IN/OUT] IN: previously requested spawn OUT: newly requested spawn
@param Priority of this spawn request in comparison with the others, lower value means higher priority (optional)
@param ActorPreSpawnDelegate is an optional delegate called before the spawning of an actor
@param ActorPostSpawnDelegate is an optional delegate called once the actor is spawned
@return The spawned actor from the template actor type if ready
```

<a id="sym-665329"></a>

## UMassRepresentationSubsystem::CancelSpawning

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 109 · prototype

```
bool UMassRepresentationSubsystem::CancelSpawning(const FMassEntityHandle MassAgent,const int16 TemplateActorIndex,FMassActorSpawnRequestHandle & SpawnRequestHandle)
```

[Разбор связанной реализации](symbols-0666.md#sym-665155)

Комментарий исходника

```
Cancel spawning request that is matching the TemplateActorIndex
@param MassAgent is the handle to the associated mass agent
@param TemplateActorIndex is the template type of the actor to release in case it was successfully spawned
@param SpawnRequestHandle [IN/OUT] previously requested spawn, gets invalidated as a result of this call.
@return True if spawning request was canceled
```

<a id="sym-665330"></a>

## UMassRepresentationSubsystem::ReleaseTemplateActor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 119 · prototype

```
bool UMassRepresentationSubsystem::ReleaseTemplateActor(const FMassEntityHandle MassAgent,const int16 TemplateActorIndex,AActor * ActorToRelease,bool bImmediate)
```

[Разбор связанной реализации](symbols-0666.md#sym-665154)

Комментарий исходника

```
Release an actor that is matching the TemplateActorIndex
@param MassAgent is the handle to the associated mass agent
@param TemplateActorIndex is the template type of the actor to release in case it was successfully spawned
@param ActorToRelease is the actual actor to release if any
@param bImmediate means it needs to be done immediately and not queue for later
@return True if actor was released
```

<a id="sym-665331"></a>

## UMassRepresentationSubsystem::ReleaseTemplateActorOrCancelSpawning

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 130 · prototype

```
bool UMassRepresentationSubsystem::ReleaseTemplateActorOrCancelSpawning(const FMassEntityHandle MassAgent,const int16 TemplateActorIndex,AActor * ActorToRelease,FMassActorSpawnRequestHandle & SpawnRequestHandle,bool bImmediate=false)
```

[Разбор связанной реализации](symbols-0666.md#sym-665153)

Комментарий исходника

```
Release an actor or cancel its spawning if it is matching the TemplateActorIndex
@param MassAgent is the handle to the associated mass agent
@param TemplateActorIndex is the template type of the actor to release in case it was successfully spawned
@param ActorToRelease is the actual actor to release if any
@param SpawnRequestHandle [IN/OUT] previously requested spawn, gets invalidated as a result of this call.
@param bImmediate whether to perform the actor destruction immediately, otherwise it will be queued for processing later
@return True if actor was released or spawning request was canceled
```

<a id="sym-665332"></a>

## UMassRepresentationSubsystem::DoesActorMatchTemplate

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 139 · prototype

```
bool UMassRepresentationSubsystem::DoesActorMatchTemplate(const AActor & Actor,const int16 TemplateActorIndex) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665158)

Комментарий исходника

```
Compare if an actor matches the registered template actor
@param Actor to compare its class against the template
@param TemplateActorIndex is the template type of the actor to compare against
@return True if actor matches the template
```

<a id="sym-665333"></a>

## UMassRepresentationSubsystem::GetTemplateActorClass

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 141 · prototype

```
TSubclassOf<AActor> UMassRepresentationSubsystem::GetTemplateActorClass(const int16 TemplateActorIndex)
```

[Разбор связанной реализации](symbols-0666.md#sym-665149)

<a id="sym-665334"></a>

## UMassRepresentationSubsystem::IsCollisionLoaded

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 143 · prototype

```
bool UMassRepresentationSubsystem::IsCollisionLoaded(const FName TargetGrid,const FTransform & Transform) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665150)

<a id="sym-665335"></a>

## UMassRepresentationSubsystem::ReleaseTemplate

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 148 · prototype

```
void UMassRepresentationSubsystem::ReleaseTemplate(const TSubclassOf<AActor> & ActorClass)
```

[Разбор связанной реализации](symbols-0666.md#sym-665151)

Комментарий исходника

```
Responds to the FMassEntityTemplate getting destroyed, and releases reference to corresponding Actor in TemplateActors
```

<a id="sym-665336"></a>

## UMassRepresentationSubsystem::ReleaseAllResources

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 153 · prototype

```
void UMassRepresentationSubsystem::ReleaseAllResources()
```

[Разбор связанной реализации](symbols-0666.md#sym-665152)

Комментарий исходника

```
Release all references to static meshes and template actors
Use with caution, all entities using this representation subsystem must be destroy otherwise they will point to invalid resources
```

<a id="sym-665337"></a>

## UMassRepresentationSubsystem::GetActorSpawnerSubsystem

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 155 · function

```
UMassActorSpawnerSubsystem * UMassRepresentationSubsystem::GetActorSpawnerSubsystem() const
```

AST · строки 155–155

```
155 Возвращает ActorSpawnerSubsystem
```

<a id="sym-665338"></a>

## UMassRepresentationSubsystem::GetVisualizationComponent

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 158 · function

```
UMassVisualizationComponent * UMassRepresentationSubsystem::GetVisualizationComponent() const
```

AST · строки 158–158

```
158 Возвращает VisualizationComponent
```

<a id="sym-665339"></a>

## UMassRepresentationSubsystem::Initialize

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 162 · prototype

```
void UMassRepresentationSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0666.md#sym-665159)

Комментарий исходника

```
USubsystem BEGIN
```

<a id="sym-665340"></a>

## UMassRepresentationSubsystem::Deinitialize

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 163 · prototype

```
void UMassRepresentationSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0666.md#sym-665160)

<a id="sym-665341"></a>

## UMassRepresentationSubsystem::SpawnVisualizer

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 166 · prototype

```
bool UMassRepresentationSubsystem::SpawnVisualizer(TNotNull<UWorld * > World)
```

[Разбор связанной реализации](symbols-0666.md#sym-665162)

<a id="sym-665342"></a>

## UMassRepresentationSubsystem::OnProcessingPhaseStarted

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 169 · prototype

```
void UMassRepresentationSubsystem::OnProcessingPhaseStarted(const float DeltaSeconds,const EMassProcessingPhase Phase) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665163)

Комментарий исходника

```
Needed for batching the update of static mesh transform
```

<a id="sym-665343"></a>

## UMassRepresentationSubsystem::OnMassAgentComponentEntityAssociated

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 171 · prototype

```
void UMassRepresentationSubsystem::OnMassAgentComponentEntityAssociated(const UMassAgentComponent & AgentComponent)
```

[Разбор связанной реализации](symbols-0666.md#sym-665164)

<a id="sym-665344"></a>

## UMassRepresentationSubsystem::OnMassAgentComponentEntityDetaching

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 172 · prototype

```
void UMassRepresentationSubsystem::OnMassAgentComponentEntityDetaching(const UMassAgentComponent & AgentComponent)
```

[Разбор связанной реализации](symbols-0666.md#sym-665165)

<a id="sym-665345"></a>

## UMassRepresentationSubsystem::ReleaseTemplateActorInternal

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 174 · prototype

```
bool UMassRepresentationSubsystem::ReleaseTemplateActorInternal(const int16 TemplateActorIndex,AActor * ActorToRelease,bool bImmediate)
```

[Разбор связанной реализации](symbols-0666.md#sym-665156)

<a id="sym-665346"></a>

## UMassRepresentationSubsystem::CancelSpawningInternal

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 175 · prototype

```
bool UMassRepresentationSubsystem::CancelSpawningInternal(const int16 TemplateActorIndex,FMassActorSpawnRequestHandle & SpawnRequestHandle,bool bImmediateActorRelease=false)
```

[Разбор связанной реализации](symbols-0666.md#sym-665157)

<a id="sym-665347"></a>

## UMassRepresentationSubsystem::AddReferencedObjects

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 177 · prototype

```
void UMassRepresentationSubsystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0666.md#sym-665166)

<a id="sym-665348"></a>

## UMassRepresentationSubsystem::GetMutableInstancedSkinnedMeshInfos

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 184 · prototype

```
FMassInstancedSkinnedMeshInfoArrayView UMassRepresentationSubsystem::GetMutableInstancedSkinnedMeshInfos()
```

[Разбор связанной реализации](symbols-0666.md#sym-665145)

Комментарий исходника

```
@return the array of all the skinned mesh instance component information
```

<a id="sym-665349"></a>

## UMassRepresentationSubsystem::FindOrAddSkinnedMeshVisualizationDesc

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 191 · prototype

```
FSkinnedMeshInstanceVisualizationDescHandle UMassRepresentationSubsystem::FindOrAddSkinnedMeshVisualizationDesc(const FSkinnedMeshInstanceVisualizationDesc & Desc)
```

[Разбор связанной реализации](symbols-0666.md#sym-665167)

Комментарий исходника

```
Get the index of the skinned mesh visual type, will add a new one if does not exist
@param Desc is the information for the mesh that will be instantiated later when adding a skinned mesh instance
@return The index of the mesh type
```

<a id="sym-665350"></a>

## UMassRepresentationSubsystem::FTemplateActorEqualsPredicate::FTemplateActorEqualsPredicate

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 205 · function

```
UMassRepresentationSubsystem::FTemplateActorEqualsPredicate::FTemplateActorEqualsPredicate(const TSubclassOf<AActor> & ActorClass)
```

AST · строки 205–205

```
205 Инициализирует — : ActorClass(ActorClass)
205 Пустое тело функции.
```

<a id="sym-665351"></a>

## UMassRepresentationSubsystem::FTemplateActorEqualsPredicate::operator ()

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 207 · function

```
bool UMassRepresentationSubsystem::FTemplateActorEqualsPredicate::operator ()(const FTemplateActorData & ActorData) const
```

Результат определяет оператор == для левого операнда ActorData.Actor и правого операнда ActorClass.

AST · строки 207–210

```
209 Возвращает ActorData.Actor == ActorClass
```

<a id="sym-665352"></a>

## UMassRepresentationSubsystem::UE_MT_DECLARE_RW_ACCESS_DETECTOR

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 215 · prototype

```
UMassRepresentationSubsystem::UE_MT_DECLARE_RW_ACCESS_DETECTOR(TemplateActorsMTAccessDetector)
```

[Одноимённые определения макроса](macros.md#macro-1949)

<a id="sym-665353"></a>

## UMassRepresentationSubsystem::GetOrSpawnActorFromTemplate

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 247 · function

```
AActor * UMassRepresentationSubsystem::GetOrSpawnActorFromTemplate(const FMassEntityHandle MassAgent,const FTransform & Transform,const int16 TemplateActorIndex,FMassActorSpawnRequestHandle & InOutSpawnRequestHandle,float Priority=MAX_FLT,FMassActorPreSpawnDelegate ActorPreSpawnDelegate=FMassActorPreSpawnDelegate (),FMassActorPostSpawnDelegate ActorPostSpawnDelegate=FMassActorPostSpawnDelegate ())
```

AST · строки 247–251

```
250 Возвращает GetOrRequestSpawnActorFromTemplate(MassAgent, Transform, TemplateActorIndex, InOutSpawnRequestHandle, Priority, MoveTemp(ActorPreSpawnDelegate), MoveTemp(ActorPostSpawnDelegate))
```

<a id="sym-665354"></a>

## UMassRepresentationSubsystem::HandleVisualizerEndPlay

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 255 · prototype

```
void UMassRepresentationSubsystem::HandleVisualizerEndPlay(AActor * Actor,const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0666.md#sym-665161)

<a id="sym-665355"></a>

## UMassRepresentationSubsystem::UE_MT_DECLARE_RW_ACCESS_DETECTOR

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 258 · prototype

```
UMassRepresentationSubsystem::UE_MT_DECLARE_RW_ACCESS_DETECTOR(InstancedStaticMeshInfosDetector)
```

[Одноимённые определения макроса](macros.md#macro-1949)

Комментарий исходника

```
Used for default return value from GetMutableInstancedStaticMeshInfos
```

<a id="sym-665356"></a>

## UMassRepresentationSubsystem::UE_MT_DECLARE_RW_ACCESS_DETECTOR

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationSubsystem.h, строка 261 · prototype

```
UMassRepresentationSubsystem::UE_MT_DECLARE_RW_ACCESS_DETECTOR(InstancedSkinnedMeshInfosDetector)
```

[Одноимённые определения макроса](macros.md#macro-1949)

Комментарий исходника

```
Used for default return value from GetMutableInstancedSkinedMeshInfos
```

<a id="sym-665357"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 23 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMassRepresentation,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-665358"></a>

## UE::Mass::Representation::IsValidMeshRepresentation

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 47 · function

```
UE_API bool UE::Mass::Representation::IsValidMeshRepresentation(EMassRepresentationType RepresentationType)
```

AST · строки 47–50

```
49 Возвращает RepresentationType == EMassRepresentationType::SkinnedMeshInstance || RepresentationType == EMassRepresentationType::StaticMeshInstance
```

<a id="sym-665359"></a>

## UE::Mass::Representation::IsValidActorRepresentation

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 52 · function

```
UE_API bool UE::Mass::Representation::IsValidActorRepresentation(EMassRepresentationType RepresentationType)
```

AST · строки 52–55

```
54 Возвращает RepresentationType == EMassRepresentationType::HighResSpawnedActor || RepresentationType == EMassRepresentationType::LowResSpawnedActor
```

<a id="sym-665360"></a>

## FMassStaticMeshInstanceVisualizationMeshDesc::FMassStaticMeshInstanceVisualizationMeshDesc

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 77 · prototype

```
UE_API FMassStaticMeshInstanceVisualizationMeshDesc::FMassStaticMeshInstanceVisualizationMeshDesc()
```

[Разбор связанной реализации](symbols-0666.md#sym-665173)

<a id="sym-665361"></a>

## FMassStaticMeshInstanceVisualizationMeshDesc::operator ==

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 121 · function

```
bool FMassStaticMeshInstanceVisualizationMeshDesc::operator ==(const FMassStaticMeshInstanceVisualizationMeshDesc & Other) const
```

AST · строки 121–130

```
123 Возвращает Mesh == Other.Mesh && MaterialOverrides == Other.MaterialOverrides && FMath::IsNearlyEqual(MinLODSignificance, Other.MinLODSignificance, KINDA_SMALL_NUMBER) && FMath::IsNearlyEqual(MaxLODSignificance, Other.MaxLODSignificance, KINDA_SMALL_NUMBER) && bCastShadows == Other.bCastShadows && Mobility == Other.Mobility && LocalTransform.Equals(Other.LocalTransform)
```

<a id="sym-665362"></a>

## GetTypeHash

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 132 · function

```
uint32 GetTypeHash(const FMassStaticMeshInstanceVisualizationMeshDesc & MeshDesc)
```

AST · строки 132–147

```
134 Объявляет — uint32 Hash = 0x0;
135 Записывает в Hash значение PointerHash(MeshDesc.Mesh, Hash)
136 Записывает в Hash значение HashCombine(GetTypeHash(MeshDesc.bCastShadows), Hash)
137 Записывает в Hash значение HashCombine(GetTypeHash(MeshDesc.Mobility), Hash)
138 Записывает в Hash значение HashCombine(GetTypeHash(MeshDesc.LocalTransform), Hash)
139 Перебор — for (UMaterialInterface* MaterialOverride : MeshDesc.MaterialOverrides)
141   Если (MaterialOverride)
143     Записывает в Hash значение PointerHash(MaterialOverride, Hash)
146 Возвращает Hash
```

<a id="sym-665363"></a>

## FMassStaticMeshInstanceVisualizationMeshDesc::SetSignificanceRange

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 150 · function

```
void FMassStaticMeshInstanceVisualizationMeshDesc::SetSignificanceRange(const EMassLOD::Type MinLOD,const EMassLOD::Type MaxLOD)
```

AST · строки 150–155

```
152 Вызывает checkSlow(MinLOD <= MaxLOD)
153 Записывает в MinLODSignificance значение float(MinLOD)
154 Записывает в MaxLODSignificance значение float(MaxLOD)
```

<a id="sym-665364"></a>

## FStaticMeshInstanceVisualizationDesc::operator ==

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 182 · function

```
bool FStaticMeshInstanceVisualizationDesc::operator ==(const FStaticMeshInstanceVisualizationDesc & Other) const
```

AST · строки 182–185

```
184 Возвращает Meshes == Other.Meshes && bUseTransformOffset == Other.bUseTransformOffset && TransformOffset.Equals(Other.TransformOffset)
```

<a id="sym-665365"></a>

## FStaticMeshInstanceVisualizationDesc::Reset

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 187 · function

```
void FStaticMeshInstanceVisualizationDesc::Reset()
```

AST · строки 187–193

```
189 Вызывает Meshes.Empty()
190 Записывает в bUseTransformOffset значение false
191 Записывает в TransformOffset значение FTransform::Identity
192 Вызывает CustomDataFloats.Empty()
```

<a id="sym-665366"></a>

## FStaticMeshInstanceVisualizationDesc::IsValid

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 196 · prototype

```
UE_API bool FStaticMeshInstanceVisualizationDesc::IsValid() const
```

[Разбор связанной реализации](symbols-0666.md#sym-665174)

Комментарий исходника

```
@return whether any of descriptions in Meshes is valid. This implies that empty Meshes will be treated as not valid.
```

<a id="sym-665367"></a>

## FStaticMeshInstanceVisualizationDescHandle::FStaticMeshInstanceVisualizationDescHandle

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 207 · prototype

```
FStaticMeshInstanceVisualizationDescHandle::FStaticMeshInstanceVisualizationDescHandle()
```

Явное объявление · строки 207–207

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-665368"></a>

## FStaticMeshInstanceVisualizationDescHandle::FStaticMeshInstanceVisualizationDescHandle

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 209 · function

```
FStaticMeshInstanceVisualizationDescHandle::FStaticMeshInstanceVisualizationDescHandle(uint16 InIndex)
```

AST · строки 209–211

```
210 Инициализирует — : Index(InIndex)
211 Пустое тело функции.
```

<a id="sym-665369"></a>

## FStaticMeshInstanceVisualizationDescHandle::FStaticMeshInstanceVisualizationDescHandle

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 213 · function

```
FStaticMeshInstanceVisualizationDescHandle::FStaticMeshInstanceVisualizationDescHandle(int32 InIndex)
```

AST · строки 213–225

```
216 Если (InIndex == INDEX_NONE)
218   Записывает в Index значение InvalidIndex
220 Иначе
222   Вызывает checkf(InIndex < static_cast<int32>(InvalidIndex), TEXT("Visualization description index InIndex %d is out of expected bounds (< %u)"), InIndex, InvalidIndex)
223   Записывает в Index значение static_cast<uint16>(InIndex)
```

<a id="sym-665370"></a>

## FStaticMeshInstanceVisualizationDescHandle::ToIndex

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 227 · function

```
int32 FStaticMeshInstanceVisualizationDescHandle::ToIndex() const
```

AST · строки 227–230

```
229 Возвращает IsValid() ? Index : INDEX_NONE
```

<a id="sym-665371"></a>

## FStaticMeshInstanceVisualizationDescHandle::IsValid

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 232 · function

```
bool FStaticMeshInstanceVisualizationDescHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда InvalidIndex.

AST · строки 232–235

```
234 Возвращает Index != InvalidIndex
```

<a id="sym-665372"></a>

## FStaticMeshInstanceVisualizationDescHandle::operator ==

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 237 · prototype

```
bool FStaticMeshInstanceVisualizationDescHandle::operator ==(const FStaticMeshInstanceVisualizationDescHandle & Other) const
```

Явное объявление · строки 237–237

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-665373"></a>

## FMassISMCSharedData::FMassISMCSharedData

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 256 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMassISMCSharedData::FMassISMCSharedData()
```

AST · строки 256–259

```
257 Инициализирует — : bRequiresExternalInstanceIDTracking(false)
258 Пустое тело функции.
```

<a id="sym-665374"></a>

## FMassISMCSharedData::FMassISMCSharedData

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 261 · function

```
FMassISMCSharedData::FMassISMCSharedData(UInstancedStaticMeshComponent * InISMC,bool bInRequiresExternalInstanceIDTracking=false,const FTransform & InTransformOffset=FTransform::Identity)
```

AST · строки 261–264

```
262 Инициализирует — : LocalTransform(InTransformOffset), ISMC(InISMC), bRequiresExternalInstanceIDTracking(bInRequiresExternalInstanceIDTracking)
263 Пустое тело функции.
```

<a id="sym-665375"></a>

## FMassISMCSharedData::FMassISMCSharedData

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 266 · prototype

```
FMassISMCSharedData::FMassISMCSharedData(const FMassISMCSharedData & Other)
```

Явное объявление · строки 266–266

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-665376"></a>

## FMassISMCSharedData::operator =

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 267 · prototype

```
FMassISMCSharedData & FMassISMCSharedData::operator =(const FMassISMCSharedData & Other)
```

Явное объявление · строки 267–267

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-665377"></a>

## FMassISMCSharedData::SetISMComponent

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 270 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FMassISMCSharedData::SetISMComponent(UInstancedStaticMeshComponent & InISMC)
```

AST · строки 270–274

```
272 Вызывает check(ISMC == nullptr && ISMComponentReferencesCount == 0)
273 Записывает в ISMC значение &InISMC
```

<a id="sym-665378"></a>

## FMassISMCSharedData::GetMutableISMComponent

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 276 · function

```
UInstancedStaticMeshComponent * FMassISMCSharedData::GetMutableISMComponent()
```

AST · строки 276–276

```
276 Возвращает ISMC
```

<a id="sym-665379"></a>

## FMassISMCSharedData::GetISMComponent

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 277 · function

```
const UInstancedStaticMeshComponent * FMassISMCSharedData::GetISMComponent() const
```

AST · строки 277–277

```
277 Возвращает ISMC
```

<a id="sym-665380"></a>

## FMassISMCSharedData::OnISMComponentReferenceStored

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 278 · function

```
int32 FMassISMCSharedData::OnISMComponentReferenceStored()
```

AST · строки 278–278

```
278 Возвращает ++ISMComponentReferencesCount
```

<a id="sym-665381"></a>

## FMassISMCSharedData::OnISMComponentReferenceReleased

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 279 · function

```
int32 FMassISMCSharedData::OnISMComponentReferenceReleased()
```

AST · строки 279–279

```
279 Вызывает ensure(ISMComponentReferencesCount >= 0)
279 Возвращает --ISMComponentReferencesCount
```

<a id="sym-665382"></a>

## FMassISMCSharedData::ResetAccumulatedData

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 281 · function

```
void FMassISMCSharedData::ResetAccumulatedData()
```

AST · строки 281–289

```
283 Вызывает UpdateInstanceIds.Reset()
284 Вызывает StaticMeshInstanceCustomFloats.Reset()
285 Вызывает StaticMeshInstanceTransforms.Reset()
286 Вызывает StaticMeshInstancePrevTransforms.Reset()
287 Вызывает RemoveInstanceIds.Reset()
288 Записывает в WriteIterator значение 0
```

<a id="sym-665383"></a>

## FMassISMCSharedData::RemoveUpdatedInstanceIdsAtSwap

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 291 · function

```
void FMassISMCSharedData::RemoveUpdatedInstanceIdsAtSwap(const int32 InstanceIDIndex)
```

AST · строки 291–300

```
293 Вызывает UpdateInstanceIds.RemoveAtSwap(InstanceIDIndex, EAllowShrinking::No)
294 Вызывает StaticMeshInstanceTransforms.RemoveAtSwap(InstanceIDIndex, EAllowShrinking::No)
295 Вызывает StaticMeshInstancePrevTransforms.RemoveAtSwap(InstanceIDIndex, EAllowShrinking::No)
296 Если (StaticMeshInstanceCustomFloats.Num())
298   Вызывает StaticMeshInstanceCustomFloats.RemoveAtSwap(InstanceIDIndex, EAllowShrinking::No)
```

<a id="sym-665384"></a>

## FMassISMCSharedData::HasUpdatesToApply

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 302 · function

```
bool FMassISMCSharedData::HasUpdatesToApply() const
```

AST · строки 302–302

```
302 Возвращает UpdateInstanceIds.Num() || RemoveInstanceIds.Num()
```

<a id="sym-665385"></a>

## FMassISMCSharedData::GetUpdateInstanceIds

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 303 · function

```
TConstArrayView<FMassEntityHandle> FMassISMCSharedData::GetUpdateInstanceIds() const
```

AST · строки 303–303

```
303 Возвращает UpdateInstanceIds
```

<a id="sym-665386"></a>

## FMassISMCSharedData::GetStaticMeshInstanceTransforms

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 304 · function

```
TConstArrayView<FTransform> FMassISMCSharedData::GetStaticMeshInstanceTransforms() const
```

AST · строки 304–304

```
304 Возвращает StaticMeshInstanceTransforms
```

<a id="sym-665387"></a>

## FMassISMCSharedData::GetStaticMeshInstanceTransformsArray

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 309 · function

```
const TArray<FTransform> & FMassISMCSharedData::GetStaticMeshInstanceTransformsArray() const
```

Границы Ctags · строки 309–309

```
309 Возвращает StaticMeshInstanceTransforms
```

<a id="sym-665388"></a>

## FMassISMCSharedData::GetStaticMeshInstancePrevTransforms

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 310 · function

```
TConstArrayView<FTransform> FMassISMCSharedData::GetStaticMeshInstancePrevTransforms() const
```

AST · строки 310–310

```
310 Возвращает StaticMeshInstancePrevTransforms
```

<a id="sym-665389"></a>

## FMassISMCSharedData::GetRemoveInstanceIds

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 311 · function

```
TConstArrayView<FMassEntityHandle> FMassISMCSharedData::GetRemoveInstanceIds() const
```

AST · строки 311–311

```
311 Возвращает RemoveInstanceIds
```

<a id="sym-665390"></a>

## FMassISMCSharedData::GetStaticMeshInstanceCustomFloats

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 312 · function

```
TConstArrayView<float> FMassISMCSharedData::GetStaticMeshInstanceCustomFloats() const
```

AST · строки 312–312

```
312 Возвращает StaticMeshInstanceCustomFloats
```

<a id="sym-665391"></a>

## FMassISMCSharedData::RequiresExternalInstanceIDTracking

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 314 · function

```
bool FMassISMCSharedData::RequiresExternalInstanceIDTracking() const
```

AST · строки 314–314

```
314 Возвращает bRequiresExternalInstanceIDTracking
```

<a id="sym-665392"></a>

## FMassISMCSharedData::Reset

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 316 · function

```
void FMassISMCSharedData::Reset()
```

AST · строки 316–319

```
318 Записывает в *this значение FMassISMCSharedData()
```

<a id="sym-665393"></a>

## FMassISMCSharedData::GetMutableEntityPrimitiveToIdMap

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 323 · function

```
FEntityToPrimitiveIdMap & FMassISMCSharedData::GetMutableEntityPrimitiveToIdMap()
```

Границы Ctags · строки 323–323

```
323 Возвращает EntityHandleToPrimitiveIdMap
```

<a id="sym-665394"></a>

## FMassISMCSharedData::GetEntityPrimitiveToIdMap

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 324 · function

```
const FEntityToPrimitiveIdMap & FMassISMCSharedData::GetEntityPrimitiveToIdMap() const
```

Границы Ctags · строки 324–324

```
324 Возвращает EntityHandleToPrimitiveIdMap
```

<a id="sym-665395"></a>

## FMassISMCSharedData::GetComponentInstanceIdTouchCounter

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 326 · function

```
int16 FMassISMCSharedData::GetComponentInstanceIdTouchCounter() const
```

AST · строки 326–326

```
326 Возвращает ComponentInstanceIdTouchCounter
```

<a id="sym-665396"></a>

## FMassISMCSharedDataMap::FDirtyIterator::FDirtyIterator

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 383 · function

```
FMassISMCSharedDataMap::FDirtyIterator::FDirtyIterator(FMassISMCSharedDataMap & InContainer)
```

AST · строки 383–391

```
384 Инициализирует — : Container(InContainer), It(InContainer.GetDirtyArray())
386 Если (It && It.GetValue() != bValueToCheck)
389   Операция — ++(*this)
```

<a id="sym-665397"></a>

## FMassISMCSharedDataMap::FDirtyIterator::operator bool

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 393 · function

```
FMassISMCSharedDataMap::FDirtyIterator::operator bool() const
```

Возвращает результат bool с аргументами It. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 393–393

```
393 Возвращает bool(It)
```

<a id="sym-665398"></a>

## FMassISMCSharedDataMap::FDirtyIterator::operator ++

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 395 · function

```
FDirtyIterator & FMassISMCSharedDataMap::FDirtyIterator::operator ++()
```

Границы Ctags · строки 395–405

```
397 Цикл с условием — while (++It)
399   Если (It.GetValue() == bValueToCheck)
401     Выходит из ближайшего цикла или switch — break;
404 Возвращает *this
```

<a id="sym-665399"></a>

## FMassISMCSharedDataMap::FDirtyIterator::operator *

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 407 · function

```
FMassISMCSharedData & FMassISMCSharedDataMap::FDirtyIterator::operator *() const
```

Границы Ctags · строки 407–410

```
409 Возвращает Container.GetAtIndex(It.GetIndex())
```

<a id="sym-665400"></a>

## FMassISMCSharedDataMap::FDirtyIterator::ClearDirtyFlag

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 412 · function

```
void FMassISMCSharedDataMap::FDirtyIterator::ClearDirtyFlag()
```

AST · строки 412–415

```
414 Записывает в It.GetValue() значение false
```

<a id="sym-665401"></a>

## FMassISMCSharedDataMap::GetAndMarkDirtyChecked

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 423 · function

```
FMassISMCSharedData & FMassISMCSharedDataMap::GetAndMarkDirtyChecked(const FISMCSharedDataKey OwnerKey)
```

Границы Ctags · строки 423–428

```
425 Объявляет — const int32 DataIndex = Map[OwnerKey];
426 Записывает в DirtyData[DataIndex] значение true
427 Возвращает Data[DataIndex]
```

<a id="sym-665402"></a>

## FMassISMCSharedDataMap::GetAndMarkDirty

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 430 · function

```
FMassISMCSharedData * FMassISMCSharedDataMap::GetAndMarkDirty(const FISMCSharedDataKey OwnerKey)
```

AST · строки 430–439

```
432 Объявляет — const int32* DataIndex = Map.Find(OwnerKey);
433 Если (ensureMsgf(DataIndex, TEXT("%hs Failed to find OwnerKey %s"), __FUNCTION__, *GetNameSafe(OwnerKey.ResolveObjectPtrEvenIfGarbage())))
435   Записывает в DirtyData[*DataIndex] значение true
436   Возвращает &Data[*DataIndex]
438 Возвращает nullptr
```

<a id="sym-665403"></a>

## FMassISMCSharedDataMap::FindOrAdd

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 442 · function

```
FMassISMCSharedData & FMassISMCSharedDataMap::FindOrAdd(const FISMCSharedDataKey OwnerKey,TArgs &&...InNewInstanceArgs)
```

Границы Ctags · строки 442–451

```
444 Объявляет — const int32* DataIndex = Map.Find(OwnerKey);
445 Если (DataIndex == nullptr)
447   Возвращает Add(OwnerKey, Forward<TArgs>(InNewInstanceArgs)...)
449 Вызывает check(Data.IsValidIndex(*DataIndex))
450 Возвращает Data[*DataIndex]
```

<a id="sym-665404"></a>

## FMassISMCSharedDataMap::Find

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 453 · function

```
FMassISMCSharedData * FMassISMCSharedDataMap::Find(const FISMCSharedDataKey OwnerKey)
```

AST · строки 453–457

```
455 Объявляет — int32* DataIndex = Map.Find(OwnerKey);
456 Возвращает (DataIndex == nullptr || *DataIndex == INDEX_NONE) ? (FMassISMCSharedData*)nullptr : &Data[*DataIndex]
```

<a id="sym-665405"></a>

## FMassISMCSharedDataMap::Add

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 460 · function

```
FMassISMCSharedData & FMassISMCSharedDataMap::Add(const FISMCSharedDataKey OwnerKey,TArgs &&...InNewInstanceArgs)
```

Границы Ctags · строки 460–477

```
462 Объявляет — const int32 DataIndex = FreeIndices.Num() ? FreeIndices.Pop() : Data.Num();
463 Вызывает Map.Add(OwnerKey, DataIndex)
465 Если (DataIndex == Data.Num())
467   Вызывает DirtyData.Add(false, DataIndex - DirtyData.Num() + 1)
468   Записывает в DirtyData[DataIndex] значение true
469   Возвращает Data.Add_GetRef(FMassISMCSharedData(Forward<TArgs>(InNewInstanceArgs)...))
471 Иначе
473   Записывает в DirtyData[DataIndex] значение true
474   Записывает в Data[DataIndex] значение FMassISMCSharedData(Forward<TArgs>(InNewInstanceArgs)...)
475   Возвращает Data[DataIndex]
```

<a id="sym-665406"></a>

## FMassISMCSharedDataMap::Remove

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 479 · function

```
void FMassISMCSharedDataMap::Remove(const FISMCSharedDataKey OwnerKey)
```

AST · строки 479–488

```
481 Объявляет — int32 DataIndex = INDEX_NONE;
482 Если (ensure(Map.RemoveAndCopyValue(OwnerKey, DataIndex)))
484   Записывает в DirtyData[DataIndex] значение false
485   Вызывает Data[DataIndex].Reset()
486   Вызывает FreeIndices.Add(DataIndex)
```

<a id="sym-665407"></a>

## FMassISMCSharedDataMap::GetAtIndex

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 490 · function

```
FMassISMCSharedData & FMassISMCSharedDataMap::GetAtIndex(const int32 DataIndex)
```

Возвращает результат индексирования Data значением DataIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Data.

Границы Ctags · строки 490–493

```
492 Возвращает Data[DataIndex]
```

<a id="sym-665408"></a>

## FMassISMCSharedDataMap::GetDirtyArray

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 495 · function

```
TBitArray<> & FMassISMCSharedDataMap::GetDirtyArray()
```

Границы Ctags · строки 495–498

```
497 Возвращает DirtyData
```

<a id="sym-665409"></a>

## FMassISMCSharedDataMap::Num

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 501 · function

```
int32 FMassISMCSharedDataMap::Num() const
```

Возвращает результат Data.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–504

```
503 Возвращает Data.Num()
```

<a id="sym-665410"></a>

## FMassISMCSharedDataMap::NumValid

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 507 · function

```
int32 FMassISMCSharedDataMap::NumValid() const
```

AST · строки 507–510

```
509 Возвращает Data.Num() - FreeIndices.Num()
```

<a id="sym-665411"></a>

## FMassISMCSharedDataMap::IsDirty

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 512 · function

```
bool FMassISMCSharedDataMap::IsDirty(const int32 DataIndex) const
```

Возвращает результат индексирования DirtyData значением DataIndex. Проверка допустимости индекса внутри оператора [] зависит от типа DirtyData.

AST · строки 512–515

```
514 Возвращает DirtyData[DataIndex]
```

<a id="sym-665412"></a>

## FMassISMCSharedDataMap::IsEmpty

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 517 · function

```
bool FMassISMCSharedDataMap::IsEmpty() const
```

AST · строки 517–520

```
519 Возвращает NumValid() == 0
```

<a id="sym-665413"></a>

## FMassISMCSharedDataMap::Reset

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 522 · function

```
void FMassISMCSharedDataMap::Reset()
```

AST · строки 522–525

```
524 Записывает в *this значение FMassISMCSharedDataMap()
```

<a id="sym-665414"></a>

## FMassISMCSharedDataMap::GetDataForIndex

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 527 · function

```
const FMassISMCSharedData * FMassISMCSharedDataMap::GetDataForIndex(const int32 Index) const
```

AST · строки 527–530

```
529 Возвращает Data.IsValidIndex(Index) ? &Data[Index] : nullptr
```

<a id="sym-665415"></a>

## FMassISMCSharedDataMap::GetDataForKey

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 532 · function

```
const FMassISMCSharedData * FMassISMCSharedDataMap::GetDataForKey(const FISMCSharedDataKey Key) const
```

AST · строки 532–538

```
534 Объявляет — const int32* Index = Map.Find(Key);
535 Возвращает (Index && Data.IsValidIndex(*Index)) ? &Data[*Index] : nullptr
```

<a id="sym-665416"></a>

## FMassLODSignificanceRange::AddBatchedTransform

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 557 · prototype

```
UE_API void FMassLODSignificanceRange::AddBatchedTransform(const FMassEntityHandle EntityHandle,const FTransform & Transform,const FTransform & PrevTransform,TConstArrayView<FISMCSharedDataKey> ExcludeStaticMeshRefs)
```

[Разбор связанной реализации](symbols-0666.md#sym-665221)

<a id="sym-665417"></a>

## FMassLODSignificanceRange::AddBatchedCustomData

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 562 · function

```
void FMassLODSignificanceRange::AddBatchedCustomData(InCustomDataType InCustomData,const TArray<FISMCSharedDataKey> & ExcludeStaticMeshRefs,int32 NumFloatsToPad=0)
```

AST · строки 562–580

```
564 Вызывает check(ISMCSharedDataPtr)
565 Операция — static_assert((sizeof(InCustomDataType) % sizeof(float)) == 0, "AddBatchedCustomData: InCustomDataType should have a total size multiple of sizeof(float), and have members that fit in a float's boundaries");
566 Объявляет — const size_t StructSize = sizeof(InCustomDataType);
567 Объявляет — const size_t StructSizeInFloats = StructSize / sizeof(float);
568 Цикл — for (int i = 0; i < StaticMeshRefs.Num(); i++)
570   Если (ExcludeStaticMeshRefs.Contains(StaticMeshRefs[i]))
572     Переходит к следующей итерации — continue;
575   Объявляет — FMassISMCSharedData& SharedData = (*ISMCSharedDataPtr).GetAndMarkDirtyChecked(StaticMeshRefs[i]);
576   Объявляет — const int32 StartIndex = SharedData.StaticMeshInstanceCustomFloats.AddDefaulted(StructSizeInFloats + NumFloatsToPad);
577   Объявляет — InCustomDataType* CustomData = reinterpret_cast<InCustomDataType*>(&SharedData.StaticMeshInstanceCustomFloats[StartIndex]);
578   Записывает в *CustomData значение InCustomData
```

<a id="sym-665418"></a>

## FMassLODSignificanceRange::AddBatchedCustomDataFloats

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 582 · prototype

```
UE_API void FMassLODSignificanceRange::AddBatchedCustomDataFloats(const TArray<float> & CustomFloats,const TArray<FISMCSharedDataKey> & ExcludeStaticMeshRefs)
```

[Разбор связанной реализации](symbols-0666.md#sym-665222)

<a id="sym-665419"></a>

## FMassLODSignificanceRange::AddInstance

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 585 · prototype

```
UE_API void FMassLODSignificanceRange::AddInstance(const FMassEntityHandle EntityHandle,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0666.md#sym-665223)

Комментарий исходника

```
Single-instance version of AddBatchedCustomData when called to add entities (as opposed to modify existing ones).
```

<a id="sym-665420"></a>

## FMassLODSignificanceRange::RemoveInstance

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 587 · prototype

```
UE_API void FMassLODSignificanceRange::RemoveInstance(const FMassEntityHandle EntityHandle)
```

[Разбор связанной реализации](symbols-0666.md#sym-665224)

<a id="sym-665421"></a>

## FMassLODSignificanceRange::WriteCustomDataFloatsAtStartIndex

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 589 · prototype

```
UE_API void FMassLODSignificanceRange::WriteCustomDataFloatsAtStartIndex(int32 StaticMeshIndex,const TArrayView<float> & CustomFloats,const int32 FloatsPerInstance,const int32 StartIndex,const TArray<FISMCSharedDataKey> & ExcludeStaticMeshRefs)
```

[Разбор связанной реализации](symbols-0666.md#sym-665225)

<a id="sym-665422"></a>

## FMassInstancedStaticMeshInfo::FMassInstancedStaticMeshInfo

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 607 · prototype

```
FMassInstancedStaticMeshInfo::FMassInstancedStaticMeshInfo()
```

Явное объявление · строки 607–607

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-665423"></a>

## FMassInstancedStaticMeshInfo::FMassInstancedStaticMeshInfo

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 609 · function

```
FMassInstancedStaticMeshInfo::FMassInstancedStaticMeshInfo(const FStaticMeshInstanceVisualizationDesc & InDesc)
```

AST · строки 609–612

```
610 Инициализирует — : Desc(InDesc)
611 Пустое тело функции.
```

<a id="sym-665424"></a>

## FMassInstancedStaticMeshInfo::Reset

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 615 · prototype

```
UE_API void FMassInstancedStaticMeshInfo::Reset()
```

[Разбор связанной реализации](symbols-0666.md#sym-665172)

Комментарий исходника

```
Clears out contents so that a given FMassInstancedStaticMeshInfo instance can be reused
```

<a id="sym-665425"></a>

## FMassInstancedStaticMeshInfo::GetDesc

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 617 · function

```
const FStaticMeshInstanceVisualizationDesc & FMassInstancedStaticMeshInfo::GetDesc() const
```

Границы Ctags · строки 617–620

```
619 Возвращает Desc
```

<a id="sym-665426"></a>

## FMassInstancedStaticMeshInfo::ShouldUseTransformOffset

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 623 · function

```
bool FMassInstancedStaticMeshInfo::ShouldUseTransformOffset() const
```

AST · строки 623–623

```
623 Возвращает Desc.bUseTransformOffset
```

<a id="sym-665427"></a>

## FMassInstancedStaticMeshInfo::GetTransformOffset

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 624 · function

```
FTransform FMassInstancedStaticMeshInfo::GetTransformOffset() const
```

AST · строки 624–624

```
624 Возвращает Desc.TransformOffset
```

<a id="sym-665428"></a>

## FMassInstancedStaticMeshInfo::GetLODSignificanceRange

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 626 · function

```
FMassLODSignificanceRange * FMassInstancedStaticMeshInfo::GetLODSignificanceRange(float LODSignificance)
```

AST · строки 626–636

```
628 Перебор — for (FMassLODSignificanceRange& Range : LODSignificanceRanges)
630   Если (LODSignificance >= Range.MinSignificance && LODSignificance < Range.MaxSignificance)
632     Возвращает &Range
635 Возвращает nullptr
```

<a id="sym-665429"></a>

## FMassInstancedStaticMeshInfo::AddBatchedTransform

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 638 · function

```
void FMassInstancedStaticMeshInfo::AddBatchedTransform(const FMassEntityHandle EntityHandle,const FTransform & Transform,const FTransform & PrevTransform,const float LODSignificance,const float PrevLODSignificance=-1.0f)
```

AST · строки 638–653

```
640 Если (FMassLODSignificanceRange* Range = GetLODSignificanceRange(LODSignificance))
642   Вызывает Range->AddBatchedTransform(EntityHandle, Transform, PrevTransform, {})
643   Если (PrevLODSignificance >= 0.0f)
645     Объявляет — FMassLODSignificanceRange* PrevRange = GetLODSignificanceRange(PrevLODSignificance);
646     Если (ensureMsgf(PrevRange, TEXT("Couldn't find a valid LODSignificanceRange for PrevLODSignificance %f"), PrevLODSignificance) && PrevRange != Range)
649       Вызывает PrevRange->AddBatchedTransform(EntityHandle, Transform, PrevTransform, Range->StaticMeshRefs)
```

<a id="sym-665430"></a>

## FMassInstancedStaticMeshInfo::RemoveInstance

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 655 · function

```
void FMassInstancedStaticMeshInfo::RemoveInstance(const FMassEntityHandle EntityHandle,const float LODSignificance)
```

AST · строки 655–661

```
657 Если (FMassLODSignificanceRange* Range = GetLODSignificanceRange(LODSignificance))
659   Вызывает Range->RemoveInstance(EntityHandle)
```

<a id="sym-665431"></a>

## FMassInstancedStaticMeshInfo::AddBatchedCustomData

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 666 · function

```
void FMassInstancedStaticMeshInfo::AddBatchedCustomData(InCustomDataType InCustomData,const float LODSignificance,const float PrevLODSignificance=-1.0f,int32 NumFloatsToPad=0)
```

AST · строки 666–681

```
668 Если (FMassLODSignificanceRange* Range = GetLODSignificanceRange(LODSignificance))
670   Вызывает Range->AddBatchedCustomData(InCustomData, {}, NumFloatsToPad)
671   Если (PrevLODSignificance >= 0.0f)
673     Объявляет — FMassLODSignificanceRange* PrevRange = GetLODSignificanceRange(PrevLODSignificance);
674     Если (ensureMsgf(PrevRange, TEXT("Couldn't find a valid LODSignificanceRange for PrevLODSignificance %f"), PrevLODSignificance) && PrevRange != Range)
677       Вызывает PrevRange->AddBatchedCustomData(InCustomData, Range->StaticMeshRefs, NumFloatsToPad)
```

<a id="sym-665432"></a>

## FMassInstancedStaticMeshInfo::AddBatchedCustomDataFloats

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 683 · function

```
void FMassInstancedStaticMeshInfo::AddBatchedCustomDataFloats(const TArray<float> & CustomFloats,const float LODSignificance,const float PrevLODSignificance=-1.0f)
```

AST · строки 683–698

```
685 Если (FMassLODSignificanceRange* Range = GetLODSignificanceRange(LODSignificance))
687   Вызывает Range->AddBatchedCustomDataFloats(CustomFloats, {})
688   Если (PrevLODSignificance >= 0.0f)
690     Объявляет — FMassLODSignificanceRange* PrevRange = GetLODSignificanceRange(PrevLODSignificance);
691     Если (ensureMsgf(PrevRange, TEXT("Couldn't find a valid LODSignificanceRange for PrevLODSignificance %f"), PrevLODSignificance) && PrevRange != Range)
694       Вызывает PrevRange->AddBatchedCustomDataFloats(CustomFloats, Range->StaticMeshRefs)
```

<a id="sym-665433"></a>

## FMassInstancedStaticMeshInfo::WriteCustomDataFloatsAtStartIndex

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 700 · function

```
void FMassInstancedStaticMeshInfo::WriteCustomDataFloatsAtStartIndex(int32 StaticMeshIndex,const TArrayView<float> & CustomFloats,const float LODSignificance,const int32 FloatsPerInstance,const int32 FloatStartIndex,const float PrevLODSignificance=-1.0f)
```

AST · строки 700–715

```
702 Если (FMassLODSignificanceRange* Range = GetLODSignificanceRange(LODSignificance))
704   Вызывает Range->WriteCustomDataFloatsAtStartIndex(StaticMeshIndex, CustomFloats, FloatsPerInstance, FloatStartIndex, {})
705   Если (PrevLODSignificance >= 0.0f)
707     Объявляет — FMassLODSignificanceRange* PrevRange = GetLODSignificanceRange(PrevLODSignificance);
708     Если (ensureMsgf(PrevRange, TEXT("Couldn't find a valid LODSignificanceRange for PrevLODSignificance %f"), PrevLODSignificance) && PrevRange != Range)
711       Вызывает PrevRange->WriteCustomDataFloatsAtStartIndex(StaticMeshIndex, CustomFloats, FloatsPerInstance, FloatStartIndex, Range->StaticMeshRefs)
```

<a id="sym-665434"></a>

## FMassInstancedStaticMeshInfo::AddISMComponent

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 717 · function

```
void FMassInstancedStaticMeshInfo::AddISMComponent(FMassISMCSharedData & SharedData)
```

AST · строки 717–724

```
719 Если (ensure(SharedData.GetISMComponent()))
721   Вызывает InstancedStaticMeshComponents.Add(SharedData.GetMutableISMComponent())
722   Вызывает SharedData.OnISMComponentReferenceStored()
```

<a id="sym-665435"></a>

## FMassInstancedStaticMeshInfo::GetLODSignificanceRangesNum

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 726 · function

```
int32 FMassInstancedStaticMeshInfo::GetLODSignificanceRangesNum() const
```

Возвращает результат LODSignificanceRanges.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 726–726

```
726 Возвращает LODSignificanceRanges.Num()
```

<a id="sym-665436"></a>

## FMassInstancedStaticMeshInfo::IsValid

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 728 · function

```
bool FMassInstancedStaticMeshInfo::IsValid() const
```

AST · строки 728–731

```
730 Возвращает Desc.Meshes.Num() && InstancedStaticMeshComponents.Num() && LODSignificanceRanges.Num()
```

<a id="sym-665437"></a>

## FMassInstancedStaticMeshInfo::ClearVisualInstance

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 736 · prototype

```
UE_API void FMassInstancedStaticMeshInfo::ClearVisualInstance(UInstancedStaticMeshComponent & ISMComponent)
```

[Разбор связанной реализации](symbols-0666.md#sym-665171)

Комментарий исходника

```
Destroy the visual instance
```

<a id="sym-665438"></a>

## FMassInstancedStaticMeshInfoArrayViewAccessDetector::FMassInstancedStaticMeshInfoArrayViewAccessDetector

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 757 · function

```
FMassInstancedStaticMeshInfoArrayViewAccessDetector::FMassInstancedStaticMeshInfoArrayViewAccessDetector(TArrayView<FMassInstancedStaticMeshInfo> InInstancedStaticMeshInfos,const FRWAccessDetector & InAccessDetector)
```

AST · строки 757–762

```
758 Инициализирует — : InstancedStaticMeshInfos(InInstancedStaticMeshInfos) , AccessDetector(&InAccessDetector)
761 Вызывает UE_MT_ACQUIRE_WRITE_ACCESS(*AccessDetector)
```

<a id="sym-665439"></a>

## FMassInstancedStaticMeshInfoArrayViewAccessDetector::FMassInstancedStaticMeshInfoArrayViewAccessDetector

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 764 · function

```
FMassInstancedStaticMeshInfoArrayViewAccessDetector::FMassInstancedStaticMeshInfoArrayViewAccessDetector(FMassInstancedStaticMeshInfoArrayViewAccessDetector && Other)
```

AST · строки 764–769

```
765 Инициализирует — : InstancedStaticMeshInfos(Other.InstancedStaticMeshInfos) , AccessDetector(Other.AccessDetector)
768 Записывает в Other.AccessDetector значение nullptr
```

<a id="sym-665440"></a>

## FMassInstancedStaticMeshInfoArrayViewAccessDetector::FMassInstancedStaticMeshInfoArrayViewAccessDetector

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 770 · prototype

```
FMassInstancedStaticMeshInfoArrayViewAccessDetector::FMassInstancedStaticMeshInfoArrayViewAccessDetector(const FMassInstancedStaticMeshInfoArrayViewAccessDetector & Other)
```

Явное объявление · строки 770–770

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-665441"></a>

## FMassInstancedStaticMeshInfoArrayViewAccessDetector::operator =

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 771 · prototype

```
void FMassInstancedStaticMeshInfoArrayViewAccessDetector::operator =(const FMassInstancedStaticMeshInfoArrayViewAccessDetector & Other)
```

Явное объявление · строки 771–771

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-665442"></a>

## FMassInstancedStaticMeshInfoArrayViewAccessDetector::~FMassInstancedStaticMeshInfoArrayViewAccessDetector

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 773 · function

```
FMassInstancedStaticMeshInfoArrayViewAccessDetector::~FMassInstancedStaticMeshInfoArrayViewAccessDetector()
```

AST · строки 773–779

```
775 Если (AccessDetector)
777   Вызывает UE_MT_RELEASE_WRITE_ACCESS(*AccessDetector)
```

<a id="sym-665443"></a>

## FMassInstancedStaticMeshInfoArrayViewAccessDetector::operator []

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 781 · function

```
FMassInstancedStaticMeshInfo & FMassInstancedStaticMeshInfoArrayViewAccessDetector::operator [](int32 Index) const
```

Возвращает результат индексирования InstancedStaticMeshInfos значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа InstancedStaticMeshInfos.

Границы Ctags · строки 781–784

```
783 Возвращает InstancedStaticMeshInfos[Index]
```

<a id="sym-665444"></a>

## FMassInstancedStaticMeshInfoArrayViewAccessDetector::IsValidIndex

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 786 · function

```
bool FMassInstancedStaticMeshInfoArrayViewAccessDetector::IsValidIndex(const int32 Index) const
```

Возвращает результат InstancedStaticMeshInfos.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 786–789

```
788 Возвращает InstancedStaticMeshInfos.IsValidIndex(Index)
```

<a id="sym-665445"></a>

## FMassInstancedStaticMeshInfoArrayViewAccessDetector::Num

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationTypes.h, строка 791 · function

```
int32 FMassInstancedStaticMeshInfoArrayViewAccessDetector::Num() const
```

Возвращает результат InstancedStaticMeshInfos.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 791–794

```
793 Возвращает InstancedStaticMeshInfos.Num()
```

<a id="sym-665446"></a>

## UE::Mass::Representation::GetVisibilityFromArchetype

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationUtils.h, строка 19 · function

```
EMassVisibility UE::Mass::Representation::GetVisibilityFromArchetype(const FMassExecutionContext & Context)
```

AST · строки 19–34

```
21 Если (Context.DoesArchetypeHaveTag<FMassVisibilityCanBeSeenTag>())
23   Возвращает EMassVisibility::CanBeSeen
25 Если (Context.DoesArchetypeHaveTag<FMassVisibilityCulledByFrustumTag>())
27   Возвращает EMassVisibility::CulledByFrustum
29 Если (Context.DoesArchetypeHaveTag<FMassVisibilityCulledByDistanceTag>())
31   Возвращает EMassVisibility::CulledByDistance
33 Возвращает EMassVisibility::Max
```

<a id="sym-665447"></a>

## UE::Mass::Representation::GetTagFromVisibility

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationUtils.h, строка 60 · function

```
const UScriptStruct * UE::Mass::Representation::GetTagFromVisibility(EMassVisibility Visibility)
```

AST · строки 60–75

```
62 Выбор ветви — switch (Visibility)
64   Ветка EMassVisibility::CanBeSeen
65     Возвращает TMassVisibilityTagForLevel<EMassVisibility::CanBeSeen>::FTag::StaticStruct()
66   Ветка EMassVisibility::CulledByFrustum
67     Возвращает TMassVisibilityTagForLevel<EMassVisibility::CulledByFrustum>::FTag::StaticStruct()
68   Ветка EMassVisibility::CulledByDistance
69     Возвращает TMassVisibilityTagForLevel<EMassVisibility::CulledByDistance>::FTag::StaticStruct()
70   Ветка default
71     Вызывает checkf(false, TEXT("Unsupported visibility Type"))
72   Ветка EMassVisibility::Max
73     Возвращает nullptr
```

<a id="sym-665448"></a>

## UE::Mass::Representation::IsVisibilityTagSet

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationUtils.h, строка 77 · function

```
bool UE::Mass::Representation::IsVisibilityTagSet(const FMassExecutionContext & Context,EMassVisibility Visibility)
```

AST · строки 77–92

```
79 Выбор ветви — switch (Visibility)
81   Ветка EMassVisibility::CanBeSeen
82     Возвращает Context.DoesArchetypeHaveTag<FMassVisibilityCanBeSeenTag>()
83   Ветка EMassVisibility::CulledByFrustum
84     Возвращает Context.DoesArchetypeHaveTag<FMassVisibilityCulledByFrustumTag>()
85   Ветка EMassVisibility::CulledByDistance
86     Возвращает Context.DoesArchetypeHaveTag<FMassVisibilityCulledByDistanceTag>()
87   Ветка default
88     Вызывает checkf(false, TEXT("Unsupported visibility Type"))
89   Ветка EMassVisibility::Max
90     Возвращает false
```

<a id="sym-665449"></a>

## UE::Mass::Representation::PushSwapTagsCommand

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassRepresentationUtils.h, строка 94 · prototype

```
void UE::Mass::Representation::PushSwapTagsCommand(FMassCommandBuffer & CommandBuffer,const FMassEntityHandle Entity,const EMassVisibility PrevVisibility,const EMassVisibility NewVisibility)
```

[Разбор связанной реализации](symbols-0666.md#sym-665170)

<a id="sym-665450"></a>

## FMassSkinnedMeshInstanceVisualizationMeshDesc::FMassSkinnedMeshInstanceVisualizationMeshDesc

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 47 · prototype

```
UE_API FMassSkinnedMeshInstanceVisualizationMeshDesc::FMassSkinnedMeshInstanceVisualizationMeshDesc()
```

[Разбор связанной реализации](symbols-0666.md#sym-665175)

<a id="sym-665451"></a>

## FMassSkinnedMeshInstanceVisualizationMeshDesc::operator ==

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 103 · function

```
bool FMassSkinnedMeshInstanceVisualizationMeshDesc::operator ==(const FMassSkinnedMeshInstanceVisualizationMeshDesc & Other) const
```

AST · строки 103–116

```
105 Возвращает Asset == Other.Asset && TransformProvider == Other.TransformProvider && InstancedSkinnedMeshComponentClass == Other.InstancedSkinnedMeshComponentClass && MaterialOverrides == Other.MaterialOverrides && FMath::IsNearlyEqual(MinLODSignificance, Other.MinLODSignificance, KINDA_SMALL_NUMBER) && FMath::IsNearlyEqual(MaxLODSignificance, Other.MaxLODSignificance, KINDA_SMALL_NUMBER) && bCastShadows == Other.bCastShadows && Mobility == Other.Mobility && bRequiresExternalInstanceIDTracking == Other.bRequiresExternalInstanceIDTracking && LocalTransform.Equals(Other.LocalTransform) && AnimationMinScreenSize == Other.AnimationMinScreenSize
```

<a id="sym-665452"></a>

## GetTypeHash

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 118 · function

```
uint32 GetTypeHash(const FMassSkinnedMeshInstanceVisualizationMeshDesc & MeshDesc)
```

AST · строки 118–137

```
120 Объявляет — uint32 Hash = 0x0;
121 Записывает в Hash значение PointerHash(MeshDesc.Asset, Hash)
122 Записывает в Hash значение HashCombine(GetTypeHash(MeshDesc.TransformProvider), Hash)
123 Записывает в Hash значение HashCombine(GetTypeHash(MeshDesc.InstancedSkinnedMeshComponentClass), Hash)
124 Записывает в Hash значение HashCombine(GetTypeHash(MeshDesc.bCastShadows), Hash)
125 Записывает в Hash значение HashCombine(GetTypeHash(MeshDesc.Mobility), Hash)
126 Записывает в Hash значение HashCombine(GetTypeHash(MeshDesc.LocalTransform), Hash)
127 Записывает в Hash значение HashCombine(GetTypeHash(MeshDesc.bRequiresExternalInstanceIDTracking), Hash)
128 Записывает в Hash значение HashCombine(GetTypeHash(MeshDesc.AnimationMinScreenSize), Hash)
129 Перебор — for (UMaterialInterface* MaterialOverride : MeshDesc.MaterialOverrides)
131   Если (MaterialOverride)
133     Записывает в Hash значение PointerHash(MaterialOverride, Hash)
136 Возвращает Hash
```

<a id="sym-665453"></a>

## FMassSkinnedMeshInstanceVisualizationMeshDesc::SetSignificanceRange

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 140 · function

```
void FMassSkinnedMeshInstanceVisualizationMeshDesc::SetSignificanceRange(const EMassLOD::Type MinLOD,const EMassLOD::Type MaxLOD)
```

AST · строки 140–145

```
142 Вызывает checkSlow(MinLOD <= MaxLOD)
143 Записывает в MinLODSignificance значение float(MinLOD)
144 Записывает в MaxLODSignificance значение float(MaxLOD)
```

<a id="sym-665454"></a>

## FSkinnedMeshInstanceVisualizationDesc::operator ==

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 172 · function

```
bool FSkinnedMeshInstanceVisualizationDesc::operator ==(const FSkinnedMeshInstanceVisualizationDesc & Other) const
```

AST · строки 172–175

```
174 Возвращает Meshes == Other.Meshes && bUseTransformOffset == Other.bUseTransformOffset && TransformOffset.Equals(Other.TransformOffset)
```

<a id="sym-665455"></a>

## FSkinnedMeshInstanceVisualizationDesc::Reset

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 177 · function

```
void FSkinnedMeshInstanceVisualizationDesc::Reset()
```

AST · строки 177–183

```
179 Вызывает Meshes.Empty()
180 Записывает в bUseTransformOffset значение false
181 Записывает в TransformOffset значение FTransform::Identity
182 Вызывает CustomDataFloats.Empty()
```

<a id="sym-665456"></a>

## FSkinnedMeshInstanceVisualizationDesc::IsValid

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 186 · prototype

```
UE_API bool FSkinnedMeshInstanceVisualizationDesc::IsValid() const
```

[Разбор связанной реализации](symbols-0666.md#sym-665176)

Комментарий исходника

```
@return whether any of descriptions in Meshes is valid. This implies that empty Meshes will be treated as not valid.
```

<a id="sym-665457"></a>

## FSkinnedMeshInstanceVisualizationDescHandle::FSkinnedMeshInstanceVisualizationDescHandle

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 197 · prototype

```
FSkinnedMeshInstanceVisualizationDescHandle::FSkinnedMeshInstanceVisualizationDescHandle()
```

Явное объявление · строки 197–197

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-665458"></a>

## FSkinnedMeshInstanceVisualizationDescHandle::FSkinnedMeshInstanceVisualizationDescHandle

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 199 · function

```
FSkinnedMeshInstanceVisualizationDescHandle::FSkinnedMeshInstanceVisualizationDescHandle(uint16 InIndex)
```

AST · строки 199–201

```
200 Инициализирует — : Index(InIndex)
201 Пустое тело функции.
```

<a id="sym-665459"></a>

## FSkinnedMeshInstanceVisualizationDescHandle::FSkinnedMeshInstanceVisualizationDescHandle

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 203 · function

```
FSkinnedMeshInstanceVisualizationDescHandle::FSkinnedMeshInstanceVisualizationDescHandle(int32 InIndex)
```

AST · строки 203–215

```
206 Если (InIndex == INDEX_NONE)
208   Записывает в Index значение InvalidIndex
210 Иначе
212   Вызывает checkf(InIndex < static_cast<int32>(InvalidIndex), TEXT("Visualization description index InIndex %d is out of expected bounds (< %u)"), InIndex, InvalidIndex)
213   Записывает в Index значение static_cast<uint16>(InIndex)
```

<a id="sym-665460"></a>

## FSkinnedMeshInstanceVisualizationDescHandle::ToIndex

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 217 · function

```
int32 FSkinnedMeshInstanceVisualizationDescHandle::ToIndex() const
```

AST · строки 217–220

```
219 Возвращает IsValid() ? Index : INDEX_NONE
```

<a id="sym-665461"></a>

## FSkinnedMeshInstanceVisualizationDescHandle::IsValid

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 222 · function

```
bool FSkinnedMeshInstanceVisualizationDescHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда InvalidIndex.

AST · строки 222–225

```
224 Возвращает Index != InvalidIndex
```

<a id="sym-665462"></a>

## FSkinnedMeshInstanceVisualizationDescHandle::operator ==

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 227 · prototype

```
bool FSkinnedMeshInstanceVisualizationDescHandle::operator ==(const FSkinnedMeshInstanceVisualizationDescHandle & Other) const
```

Явное объявление · строки 227–227

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-665463"></a>

## FMassInstancedSkinnedMeshComponentSharedData::FMassInstancedSkinnedMeshComponentSharedData

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 242 · function

```
FMassInstancedSkinnedMeshComponentSharedData::FMassInstancedSkinnedMeshComponentSharedData()
```

AST · строки 242–245

```
243 Инициализирует — : bRequiresExternalInstanceIDTracking(false)
244 Пустое тело функции.
```

<a id="sym-665464"></a>

## FMassInstancedSkinnedMeshComponentSharedData::FMassInstancedSkinnedMeshComponentSharedData

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 247 · function

```
FMassInstancedSkinnedMeshComponentSharedData::FMassInstancedSkinnedMeshComponentSharedData(UInstancedSkinnedMeshComponent * InInstancedSkinnedMeshComponent,bool bInRequiresExternalInstanceIDTracking=false,const FTransform & InTransformOffset=FTransform::Identity)
```

AST · строки 247–250

```
248 Инициализирует — : LocalTransform(InTransformOffset), InstancedSkinnedMeshComponent(InInstancedSkinnedMeshComponent), bRequiresExternalInstanceIDTracking(bInRequiresExternalInstanceIDTracking)
249 Пустое тело функции.
```

<a id="sym-665465"></a>

## FMassInstancedSkinnedMeshComponentSharedData::FMassInstancedSkinnedMeshComponentSharedData

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 252 · prototype

```
FMassInstancedSkinnedMeshComponentSharedData::FMassInstancedSkinnedMeshComponentSharedData(const FMassInstancedSkinnedMeshComponentSharedData & Other)
```

Явное объявление · строки 252–252

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-665466"></a>

## FMassInstancedSkinnedMeshComponentSharedData::operator =

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 253 · prototype

```
FMassInstancedSkinnedMeshComponentSharedData & FMassInstancedSkinnedMeshComponentSharedData::operator =(const FMassInstancedSkinnedMeshComponentSharedData & Other)
```

Явное объявление · строки 253–253

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-665467"></a>

## FMassInstancedSkinnedMeshComponentSharedData::SetInstancedSkinnedMeshComponent

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 256 · function

```
void FMassInstancedSkinnedMeshComponentSharedData::SetInstancedSkinnedMeshComponent(UInstancedSkinnedMeshComponent & InInstancedSkinnedMeshComponent)
```

AST · строки 256–260

```
258 Вызывает check(InstancedSkinnedMeshComponent == nullptr && InstancedSkinnedMeshComponentReferencesCount == 0)
259 Записывает в InstancedSkinnedMeshComponent значение &InInstancedSkinnedMeshComponent
```

<a id="sym-665468"></a>

## FMassInstancedSkinnedMeshComponentSharedData::GetMutableInstancedSkinnedMeshComponent

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 263 · function

```
UInstancedSkinnedMeshComponent * FMassInstancedSkinnedMeshComponentSharedData::GetMutableInstancedSkinnedMeshComponent()
```

AST · строки 263–263

```
263 Возвращает InstancedSkinnedMeshComponent
```

<a id="sym-665469"></a>

## FMassInstancedSkinnedMeshComponentSharedData::GetInstancedSkinnedMeshComponent

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 264 · function

```
const UInstancedSkinnedMeshComponent * FMassInstancedSkinnedMeshComponentSharedData::GetInstancedSkinnedMeshComponent() const
```

AST · строки 264–264

```
264 Возвращает InstancedSkinnedMeshComponent
```

<a id="sym-665470"></a>

## FMassInstancedSkinnedMeshComponentSharedData::OnInstancedSkinnedMeshComponentReferenceStored

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 265 · function

```
int32 FMassInstancedSkinnedMeshComponentSharedData::OnInstancedSkinnedMeshComponentReferenceStored()
```

AST · строки 265–265

```
265 Возвращает ++InstancedSkinnedMeshComponentReferencesCount
```

<a id="sym-665471"></a>

## FMassInstancedSkinnedMeshComponentSharedData::OnInstancedSkinnedMeshComponentReferenceReleased

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 266 · function

```
int32 FMassInstancedSkinnedMeshComponentSharedData::OnInstancedSkinnedMeshComponentReferenceReleased()
```

AST · строки 266–270

```
268 Вызывает ensure(InstancedSkinnedMeshComponentReferencesCount >= 0)
269 Возвращает --InstancedSkinnedMeshComponentReferencesCount
```

<a id="sym-665472"></a>

## FMassInstancedSkinnedMeshComponentSharedData::ResetAccumulatedData

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 272 · function

```
void FMassInstancedSkinnedMeshComponentSharedData::ResetAccumulatedData()
```

AST · строки 272–281

```
274 Вызывает EntitiesRequiringUpdate.Reset()
275 Вызывает MeshInstanceCustomFloats.Reset()
276 Вызывает MeshInstanceTransforms.Reset()
277 Вызывает MeshInstancePrevTransforms.Reset()
278 Вызывает MeshInstanceAnimationData.Reset()
279 Вызывает EntitiesRequiringRemoval.Reset()
280 Записывает в WriteIterator значение 0
```

<a id="sym-665473"></a>

## FMassInstancedSkinnedMeshComponentSharedData::RemoveUpdatedInstanceIdsAtSwap

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 283 · function

```
void FMassInstancedSkinnedMeshComponentSharedData::RemoveUpdatedInstanceIdsAtSwap(const int32 InstanceIDIndex)
```

AST · строки 283–293

```
285 Вызывает EntitiesRequiringUpdate.RemoveAtSwap(InstanceIDIndex, EAllowShrinking::No)
286 Вызывает MeshInstanceTransforms.RemoveAtSwap(InstanceIDIndex, EAllowShrinking::No)
287 Вызывает MeshInstancePrevTransforms.RemoveAtSwap(InstanceIDIndex, EAllowShrinking::No)
288 Вызывает MeshInstanceAnimationData.RemoveAtSwap(InstanceIDIndex, EAllowShrinking::No)
289 Если (MeshInstanceCustomFloats.Num())
291   Вызывает MeshInstanceCustomFloats.RemoveAtSwap(InstanceIDIndex, EAllowShrinking::No)
```

<a id="sym-665474"></a>

## FMassInstancedSkinnedMeshComponentSharedData::HasUpdatesToApply

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 295 · function

```
bool FMassInstancedSkinnedMeshComponentSharedData::HasUpdatesToApply() const
```

AST · строки 295–295

```
295 Возвращает EntitiesRequiringUpdate.Num() || EntitiesRequiringRemoval.Num()
```

<a id="sym-665475"></a>

## FMassInstancedSkinnedMeshComponentSharedData::GetEntitiesRequiringUpdate

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 296 · function

```
TConstArrayView<FMassEntityHandle> FMassInstancedSkinnedMeshComponentSharedData::GetEntitiesRequiringUpdate() const
```

AST · строки 296–296

```
296 Возвращает EntitiesRequiringUpdate
```

<a id="sym-665476"></a>

## FMassInstancedSkinnedMeshComponentSharedData::GetMeshInstanceTransforms

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 297 · function

```
TConstArrayView<FTransform> FMassInstancedSkinnedMeshComponentSharedData::GetMeshInstanceTransforms() const
```

AST · строки 297–297

```
297 Возвращает MeshInstanceTransforms
```

<a id="sym-665477"></a>

## FMassInstancedSkinnedMeshComponentSharedData::GetMeshInstanceAnimationData

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 298 · function

```
TConstArrayView<FAnimSequenceTrackAutoPlayData> FMassInstancedSkinnedMeshComponentSharedData::GetMeshInstanceAnimationData() const
```

AST · строки 298–298

```
298 Возвращает MeshInstanceAnimationData
```

<a id="sym-665478"></a>

## FMassInstancedSkinnedMeshComponentSharedData::GetMeshInstanceTransformsArray

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 303 · function

```
const TArray<FTransform> & FMassInstancedSkinnedMeshComponentSharedData::GetMeshInstanceTransformsArray() const
```

Границы Ctags · строки 303–303

```
303 Возвращает MeshInstanceTransforms
```

<a id="sym-665479"></a>

## FMassInstancedSkinnedMeshComponentSharedData::GetMeshInstanceAnimatioDataArray

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 304 · function

```
const TArray<FAnimSequenceTrackAutoPlayData> & FMassInstancedSkinnedMeshComponentSharedData::GetMeshInstanceAnimatioDataArray() const
```

Границы Ctags · строки 304–304

```
304 Возвращает MeshInstanceAnimationData
```

<a id="sym-665480"></a>

## FMassInstancedSkinnedMeshComponentSharedData::GetMeshInstancePrevTransforms

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 306 · function

```
TConstArrayView<FTransform> FMassInstancedSkinnedMeshComponentSharedData::GetMeshInstancePrevTransforms() const
```

AST · строки 306–306

```
306 Возвращает MeshInstancePrevTransforms
```

<a id="sym-665481"></a>

## FMassInstancedSkinnedMeshComponentSharedData::GetEntitiesRequiringRemoval

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 307 · function

```
TConstArrayView<FMassEntityHandle> FMassInstancedSkinnedMeshComponentSharedData::GetEntitiesRequiringRemoval() const
```

AST · строки 307–307

```
307 Возвращает EntitiesRequiringRemoval
```

<a id="sym-665482"></a>

## FMassInstancedSkinnedMeshComponentSharedData::GetMeshInstanceCustomFloats

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 308 · function

```
TConstArrayView<float> FMassInstancedSkinnedMeshComponentSharedData::GetMeshInstanceCustomFloats() const
```

AST · строки 308–308

```
308 Возвращает MeshInstanceCustomFloats
```

<a id="sym-665483"></a>

## FMassInstancedSkinnedMeshComponentSharedData::RequiresExternalInstanceIDTracking

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 310 · function

```
bool FMassInstancedSkinnedMeshComponentSharedData::RequiresExternalInstanceIDTracking() const
```

AST · строки 310–310

```
310 Возвращает bRequiresExternalInstanceIDTracking
```

<a id="sym-665484"></a>

## FMassInstancedSkinnedMeshComponentSharedData::Reset

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 312 · function

```
void FMassInstancedSkinnedMeshComponentSharedData::Reset()
```

AST · строки 312–315

```
314 Записывает в *this значение FMassInstancedSkinnedMeshComponentSharedData()
```

<a id="sym-665485"></a>

## FMassInstancedSkinnedMeshComponentSharedData::GetMutableEntityPrimitiveToIdMap

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 320 · function

```
FEntityToPrimitiveIdMap & FMassInstancedSkinnedMeshComponentSharedData::GetMutableEntityPrimitiveToIdMap()
```

Границы Ctags · строки 320–320

```
320 Возвращает EntityHandleToPrimitiveIdMap
```

<a id="sym-665486"></a>

## FMassInstancedSkinnedMeshComponentSharedData::GetEntityPrimitiveToIdMap

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 321 · function

```
const FEntityToPrimitiveIdMap & FMassInstancedSkinnedMeshComponentSharedData::GetEntityPrimitiveToIdMap() const
```

Границы Ctags · строки 321–321

```
321 Возвращает EntityHandleToPrimitiveIdMap
```

<a id="sym-665487"></a>

## FMassInstancedSkinnedMeshComponentSharedData::GetMutableEntityToTrackMap

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 323 · function

```
FEntityToTrackIdMap & FMassInstancedSkinnedMeshComponentSharedData::GetMutableEntityToTrackMap()
```

Границы Ctags · строки 323–323

```
323 Возвращает EntityHandleToTrackIdMap
```

<a id="sym-665488"></a>

## FMassInstancedSkinnedMeshComponentSharedData::GetEntityToTrackMap

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 324 · function

```
const FEntityToTrackIdMap & FMassInstancedSkinnedMeshComponentSharedData::GetEntityToTrackMap() const
```

Границы Ctags · строки 324–324

```
324 Возвращает EntityHandleToTrackIdMap
```

<a id="sym-665489"></a>

## FMassInstancedSkinnedMeshComponentSharedData::GetMutableEntityToPrimitiveIdMap

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 326 · function

```
FEntityToPrimitiveIdMap & FMassInstancedSkinnedMeshComponentSharedData::GetMutableEntityToPrimitiveIdMap()
```

Границы Ctags · строки 326–326

```
326 Возвращает EntityHandleToPrimitiveIdMap
```

<a id="sym-665490"></a>

## FMassInstancedSkinnedMeshComponentSharedData::GetEntityToPrimitiveIdMap

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 327 · function

```
const FEntityToPrimitiveIdMap & FMassInstancedSkinnedMeshComponentSharedData::GetEntityToPrimitiveIdMap() const
```

Границы Ctags · строки 327–327

```
327 Возвращает EntityHandleToPrimitiveIdMap
```

<a id="sym-665491"></a>

## FMassInstancedSkinnedMeshComponentSharedData::GetComponentInstanceIdTouchCounter

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 329 · function

```
int16 FMassInstancedSkinnedMeshComponentSharedData::GetComponentInstanceIdTouchCounter() const
```

AST · строки 329–329

```
329 Возвращает ComponentInstanceIdTouchCounter
```

<a id="sym-665492"></a>

## FMassInstancedSkinnedMeshComponentSharedDataMap::FDirtyIterator::FDirtyIterator

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 390 · function

```
FMassInstancedSkinnedMeshComponentSharedDataMap::FDirtyIterator::FDirtyIterator(FMassInstancedSkinnedMeshComponentSharedDataMap & InContainer)
```

AST · строки 390–398

```
391 Инициализирует — : Container(InContainer), It(InContainer.GetDirtyArray())
393 Если (It && It.GetValue() != bValueToCheck)
396   Операция — ++(*this)
```

<a id="sym-665493"></a>

## FMassInstancedSkinnedMeshComponentSharedDataMap::FDirtyIterator::operator bool

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 400 · function

```
FMassInstancedSkinnedMeshComponentSharedDataMap::FDirtyIterator::operator bool() const
```

Возвращает результат bool с аргументами It. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 400–400

```
400 Возвращает bool(It)
```

<a id="sym-665494"></a>

## FMassInstancedSkinnedMeshComponentSharedDataMap::FDirtyIterator::operator ++

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 402 · function

```
FDirtyIterator & FMassInstancedSkinnedMeshComponentSharedDataMap::FDirtyIterator::operator ++()
```

Границы Ctags · строки 402–412

```
404 Цикл с условием — while (++It)
406   Если (It.GetValue() == bValueToCheck)
408     Выходит из ближайшего цикла или switch — break;
411 Возвращает *this
```

<a id="sym-665495"></a>

## FMassInstancedSkinnedMeshComponentSharedDataMap::FDirtyIterator::operator *

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 414 · function

```
FMassInstancedSkinnedMeshComponentSharedData & FMassInstancedSkinnedMeshComponentSharedDataMap::FDirtyIterator::operator *() const
```

Границы Ctags · строки 414–417

```
416 Возвращает Container.GetAtIndex(It.GetIndex())
```

<a id="sym-665496"></a>

## FMassInstancedSkinnedMeshComponentSharedDataMap::FDirtyIterator::ClearDirtyFlag

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 419 · function

```
void FMassInstancedSkinnedMeshComponentSharedDataMap::FDirtyIterator::ClearDirtyFlag()
```

AST · строки 419–422

```
421 Записывает в It.GetValue() значение false
```

<a id="sym-665497"></a>

## FMassInstancedSkinnedMeshComponentSharedDataMap::GetAndMarkDirtyChecked

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 430 · function

```
FMassInstancedSkinnedMeshComponentSharedData & FMassInstancedSkinnedMeshComponentSharedDataMap::GetAndMarkDirtyChecked(const FInstancedSkinnedMeshComponentSharedDataKey OwnerKey)
```

Границы Ctags · строки 430–435

```
432 Объявляет — const int32 DataIndex = Map[OwnerKey];
433 Записывает в DirtyData[DataIndex] значение true
434 Возвращает Data[DataIndex]
```

<a id="sym-665498"></a>

## FMassInstancedSkinnedMeshComponentSharedDataMap::GetAndMarkDirty

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 437 · function

```
FMassInstancedSkinnedMeshComponentSharedData * FMassInstancedSkinnedMeshComponentSharedDataMap::GetAndMarkDirty(const FInstancedSkinnedMeshComponentSharedDataKey OwnerKey)
```

AST · строки 437–446

```
439 Объявляет — const int32* DataIndex = Map.Find(OwnerKey);
440 Если (ensureMsgf(DataIndex, TEXT("%hs Failed to find OwnerKey %s"), __FUNCTION__, *GetNameSafe(OwnerKey.ResolveObjectPtrEvenIfGarbage())))
442   Записывает в DirtyData[*DataIndex] значение true
443   Возвращает &Data[*DataIndex]
445 Возвращает nullptr
```

<a id="sym-665499"></a>

## FMassInstancedSkinnedMeshComponentSharedDataMap::FindOrAdd

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 449 · function

```
FMassInstancedSkinnedMeshComponentSharedData & FMassInstancedSkinnedMeshComponentSharedDataMap::FindOrAdd(const FInstancedSkinnedMeshComponentSharedDataKey OwnerKey,TArgs &&...InNewInstanceArgs)
```

Границы Ctags · строки 449–458

```
451 Объявляет — const int32* DataIndex = Map.Find(OwnerKey);
452 Если (DataIndex == nullptr)
454   Возвращает Add(OwnerKey, Forward<TArgs>(InNewInstanceArgs)...)
456 Вызывает check(Data.IsValidIndex(*DataIndex))
457 Возвращает Data[*DataIndex]
```

<a id="sym-665500"></a>

## FMassInstancedSkinnedMeshComponentSharedDataMap::Find

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 460 · function

```
FMassInstancedSkinnedMeshComponentSharedData * FMassInstancedSkinnedMeshComponentSharedDataMap::Find(const FInstancedSkinnedMeshComponentSharedDataKey OwnerKey)
```

AST · строки 460–464

```
462 Объявляет — int32* DataIndex = Map.Find(OwnerKey);
463 Возвращает (DataIndex == nullptr || *DataIndex == INDEX_NONE) ? (FMassInstancedSkinnedMeshComponentSharedData*)nullptr : &Data[*DataIndex]
```

<a id="sym-665501"></a>

## FMassInstancedSkinnedMeshComponentSharedDataMap::Add

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 467 · function

```
FMassInstancedSkinnedMeshComponentSharedData & FMassInstancedSkinnedMeshComponentSharedDataMap::Add(const FInstancedSkinnedMeshComponentSharedDataKey OwnerKey,TArgs &&...InNewInstanceArgs)
```

Границы Ctags · строки 467–484

```
469 Объявляет — const int32 DataIndex = FreeIndices.Num() ? FreeIndices.Pop() : Data.Num();
470 Вызывает Map.Add(OwnerKey, DataIndex)
472 Если (DataIndex == Data.Num())
474   Вызывает DirtyData.Add(false, DataIndex - DirtyData.Num() + 1)
475   Записывает в DirtyData[DataIndex] значение true
476   Возвращает Data.Add_GetRef(FMassInstancedSkinnedMeshComponentSharedData(Forward<TArgs>(InNewInstanceArgs)...))
478 Иначе
480   Записывает в DirtyData[DataIndex] значение true
481   Записывает в Data[DataIndex] значение FMassInstancedSkinnedMeshComponentSharedData(Forward<TArgs>(InNewInstanceArgs)...)
482   Возвращает Data[DataIndex]
```

<a id="sym-665502"></a>

## FMassInstancedSkinnedMeshComponentSharedDataMap::Remove

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 486 · function

```
void FMassInstancedSkinnedMeshComponentSharedDataMap::Remove(const FInstancedSkinnedMeshComponentSharedDataKey OwnerKey)
```

AST · строки 486–495

```
488 Объявляет — int32 DataIndex = INDEX_NONE;
489 Если (ensure(Map.RemoveAndCopyValue(OwnerKey, DataIndex)))
491   Записывает в DirtyData[DataIndex] значение false
492   Вызывает Data[DataIndex].Reset()
493   Вызывает FreeIndices.Add(DataIndex)
```

<a id="sym-665503"></a>

## FMassInstancedSkinnedMeshComponentSharedDataMap::GetAtIndex

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 497 · function

```
FMassInstancedSkinnedMeshComponentSharedData & FMassInstancedSkinnedMeshComponentSharedDataMap::GetAtIndex(const int32 DataIndex)
```

Возвращает результат индексирования Data значением DataIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Data.

Границы Ctags · строки 497–500

```
499 Возвращает Data[DataIndex]
```

<a id="sym-665504"></a>

## FMassInstancedSkinnedMeshComponentSharedDataMap::GetDirtyArray

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 502 · function

```
TBitArray<> & FMassInstancedSkinnedMeshComponentSharedDataMap::GetDirtyArray()
```

Границы Ctags · строки 502–505

```
504 Возвращает DirtyData
```

<a id="sym-665505"></a>

## FMassInstancedSkinnedMeshComponentSharedDataMap::Num

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 508 · function

```
int32 FMassInstancedSkinnedMeshComponentSharedDataMap::Num() const
```

Возвращает результат Data.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–511

```
510 Возвращает Data.Num()
```

<a id="sym-665506"></a>

## FMassInstancedSkinnedMeshComponentSharedDataMap::NumValid

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 514 · function

```
int32 FMassInstancedSkinnedMeshComponentSharedDataMap::NumValid() const
```

AST · строки 514–517

```
516 Возвращает Data.Num() - FreeIndices.Num()
```

<a id="sym-665507"></a>

## FMassInstancedSkinnedMeshComponentSharedDataMap::IsDirty

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 519 · function

```
bool FMassInstancedSkinnedMeshComponentSharedDataMap::IsDirty(const int32 DataIndex) const
```

Возвращает результат индексирования DirtyData значением DataIndex. Проверка допустимости индекса внутри оператора [] зависит от типа DirtyData.

AST · строки 519–522

```
521 Возвращает DirtyData[DataIndex]
```

<a id="sym-665508"></a>

## FMassInstancedSkinnedMeshComponentSharedDataMap::IsEmpty

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 524 · function

```
bool FMassInstancedSkinnedMeshComponentSharedDataMap::IsEmpty() const
```

AST · строки 524–527

```
526 Возвращает NumValid() == 0
```

<a id="sym-665509"></a>

## FMassInstancedSkinnedMeshComponentSharedDataMap::Reset

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 529 · function

```
void FMassInstancedSkinnedMeshComponentSharedDataMap::Reset()
```

AST · строки 529–532

```
531 Записывает в *this значение FMassInstancedSkinnedMeshComponentSharedDataMap()
```

<a id="sym-665510"></a>

## FMassInstancedSkinnedMeshComponentSharedDataMap::GetDataForIndex

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 534 · function

```
const FMassInstancedSkinnedMeshComponentSharedData * FMassInstancedSkinnedMeshComponentSharedDataMap::GetDataForIndex(const int32 Index) const
```

AST · строки 534–537

```
536 Возвращает Data.IsValidIndex(Index) ? &Data[Index] : nullptr
```

<a id="sym-665511"></a>

## FMassInstancedSkinnedMeshComponentSharedDataMap::GetDataForKey

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 539 · function

```
const FMassInstancedSkinnedMeshComponentSharedData * FMassInstancedSkinnedMeshComponentSharedDataMap::GetDataForKey(const FInstancedSkinnedMeshComponentSharedDataKey Key) const
```

AST · строки 539–545

```
541 Объявляет — const int32* Index = Map.Find(Key);
542 Возвращает (Index && Data.IsValidIndex(*Index)) ? &Data[*Index] : nullptr
```

<a id="sym-665512"></a>

## FMassLODInstancedSkinnedMeshSignificanceRange::AddBatchedTransform

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 565 · prototype

```
UE_API void FMassLODInstancedSkinnedMeshSignificanceRange::AddBatchedTransform(const FMassEntityHandle EntityHandle,const FTransform & Transform,const FTransform & PrevTransform,TConstArrayView<FInstancedSkinnedMeshComponentSharedDataKey> ExcludeMeshRefs)
```

[Разбор связанной реализации](symbols-0666.md#sym-665239)

<a id="sym-665513"></a>

## FMassLODInstancedSkinnedMeshSignificanceRange::AddBatchedAnimationData

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 566 · prototype

```
UE_API void FMassLODInstancedSkinnedMeshSignificanceRange::AddBatchedAnimationData(const FMassEntityHandle EntityHandle,FAnimSequenceTrackAutoPlayData AnimationData,TConstArrayView<FInstancedSkinnedMeshComponentSharedDataKey> ExcludeMeshRefs)
```

[Разбор связанной реализации](symbols-0666.md#sym-665240)

<a id="sym-665514"></a>

## FMassLODInstancedSkinnedMeshSignificanceRange::AddBatchedCustomData

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 571 · function

```
void FMassLODInstancedSkinnedMeshSignificanceRange::AddBatchedCustomData(InCustomDataType InCustomData,const TArray<FInstancedSkinnedMeshComponentSharedDataKey> & ExcludeMeshRefs,int32 NumFloatsToPad=0)
```

AST · строки 571–589

```
573 Вызывает check(InstancedSkinnedMeshSharedDataPtr)
574 Операция — static_assert((sizeof(InCustomDataType) % sizeof(float)) == 0, "AddBatchedCustomData: InCustomDataType should have a total size multiple of sizeof(float), and have members that fit in a float's boundaries");
575 Объявляет — const size_t StructSize = sizeof(InCustomDataType);
576 Объявляет — const size_t StructSizeInFloats = StructSize / sizeof(float);
577 Цикл — for (int i = 0; i < SkinnedMeshComponentRefs.Num(); i++)
579   Если (ExcludeMeshRefs.Contains(SkinnedMeshComponentRefs[i]))
581     Переходит к следующей итерации — continue;
584   Объявляет — FMassInstancedSkinnedMeshComponentSharedData& SharedData = (*InstancedSkinnedMeshSharedDataPtr).GetAndMarkDirtyChecked(SkinnedMeshComponentRefs[i]);
585   Объявляет — const int32 StartIndex = SharedData.MeshInstanceCustomFloats.AddDefaulted(StructSizeInFloats + NumFloatsToPad);
586   Объявляет — InCustomDataType* CustomData = reinterpret_cast<InCustomDataType*>(&SharedData.MeshInstanceCustomFloats[StartIndex]);
587   Записывает в *CustomData значение InCustomData
```

<a id="sym-665515"></a>

## FMassLODInstancedSkinnedMeshSignificanceRange::AddBatchedCustomDataFloats

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 597 · prototype

```
UE_API void FMassLODInstancedSkinnedMeshSignificanceRange::AddBatchedCustomDataFloats(const TArray<float> & CustomFloats,const TArray<FInstancedSkinnedMeshComponentSharedDataKey> & ExcludeMeshRefs)
```

[Разбор связанной реализации](symbols-0666.md#sym-665241)

Комментарий исходника

```
Adds uniform custom data, CustomFloats is applied to all meshes in the SignificanceRange.

Only safe to call from a Mass Processor.
Requires: UMassRepresentationSubsystem (ReadWrite)
```

<a id="sym-665516"></a>

## FMassLODInstancedSkinnedMeshSignificanceRange::AddBatchedCustomDataFloats

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 605 · prototype

```
UE_API void FMassLODInstancedSkinnedMeshSignificanceRange::AddBatchedCustomDataFloats(TConstArrayView<TArray<float>> PerMeshFloats,const TArray<FInstancedSkinnedMeshComponentSharedDataKey> & ExcludeMeshRefs)
```

[Разбор связанной реализации](symbols-0666.md#sym-665242)

Комментарий исходника

```
Adds per-mesh custom data, PerMeshFloats is indexed in source Desc.Meshes order.

Only safe to call from a Mass Processor.
Requires: UMassRepresentationSubsystem (ReadWrite)
```

<a id="sym-665517"></a>

## FMassLODInstancedSkinnedMeshSignificanceRange::AddInstance

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 608 · prototype

```
UE_API void FMassLODInstancedSkinnedMeshSignificanceRange::AddInstance(const FMassEntityHandle EntityHandle,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0666.md#sym-665243)

Комментарий исходника

```
Single-instance version of AddBatchedCustomData when called to add entities (as opposed to modify existing ones).
```

<a id="sym-665518"></a>

## FMassLODInstancedSkinnedMeshSignificanceRange::RemoveInstance

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 610 · prototype

```
UE_API void FMassLODInstancedSkinnedMeshSignificanceRange::RemoveInstance(const FMassEntityHandle EntityHandle)
```

[Разбор связанной реализации](symbols-0666.md#sym-665244)

<a id="sym-665519"></a>

## FMassLODInstancedSkinnedMeshSignificanceRange::WriteCustomDataFloatsAtStartIndex

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 612 · prototype

```
UE_API void FMassLODInstancedSkinnedMeshSignificanceRange::WriteCustomDataFloatsAtStartIndex(int32 MeshIndex,const TArrayView<float> & CustomFloats,const int32 FloatsPerInstance,const int32 StartIndex,const TArray<FInstancedSkinnedMeshComponentSharedDataKey> & ExcludeMeshRefs)
```

[Разбор связанной реализации](symbols-0666.md#sym-665245)

<a id="sym-665520"></a>

## FMassInstancedSkinnedMeshInfo::FMassInstancedSkinnedMeshInfo

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 634 · prototype

```
FMassInstancedSkinnedMeshInfo::FMassInstancedSkinnedMeshInfo()
```

Явное объявление · строки 634–634

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-665521"></a>

## FMassInstancedSkinnedMeshInfo::FMassInstancedSkinnedMeshInfo

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 636 · function

```
FMassInstancedSkinnedMeshInfo::FMassInstancedSkinnedMeshInfo(const FSkinnedMeshInstanceVisualizationDesc & InDesc)
```

AST · строки 636–639

```
637 Инициализирует — : Desc(InDesc)
638 Пустое тело функции.
```

<a id="sym-665522"></a>

## FMassInstancedSkinnedMeshInfo::Reset

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 642 · prototype

```
UE_API void FMassInstancedSkinnedMeshInfo::Reset()
```

[Разбор связанной реализации](symbols-0666.md#sym-665177)

Комментарий исходника

```
Clears out contents so that a given FMassInstancedSkinnedMeshInfo instance can be reused
```

<a id="sym-665523"></a>

## FMassInstancedSkinnedMeshInfo::GetDesc

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 644 · function

```
const FSkinnedMeshInstanceVisualizationDesc & FMassInstancedSkinnedMeshInfo::GetDesc() const
```

Границы Ctags · строки 644–647

```
646 Возвращает Desc
```

<a id="sym-665524"></a>

## FMassInstancedSkinnedMeshInfo::ShouldUseTransformOffset

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 650 · function

```
bool FMassInstancedSkinnedMeshInfo::ShouldUseTransformOffset() const
```

AST · строки 650–650

```
650 Возвращает Desc.bUseTransformOffset
```

<a id="sym-665525"></a>

## FMassInstancedSkinnedMeshInfo::GetTransformOffset

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 651 · function

```
FTransform FMassInstancedSkinnedMeshInfo::GetTransformOffset() const
```

AST · строки 651–651

```
651 Возвращает Desc.TransformOffset
```

<a id="sym-665526"></a>

## FMassInstancedSkinnedMeshInfo::GetLODSignificanceRange

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 653 · function

```
FMassLODInstancedSkinnedMeshSignificanceRange * FMassInstancedSkinnedMeshInfo::GetLODSignificanceRange(float LODSignificance)
```

AST · строки 653–663

```
655 Перебор — for (FMassLODInstancedSkinnedMeshSignificanceRange& Range : LODSignificanceRanges)
657   Если (LODSignificance >= Range.MinSignificance && LODSignificance < Range.MaxSignificance)
659     Возвращает &Range
662 Возвращает nullptr
```

<a id="sym-665527"></a>

## FMassInstancedSkinnedMeshInfo::AddBatchedTransform

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 665 · function

```
void FMassInstancedSkinnedMeshInfo::AddBatchedTransform(const FMassEntityHandle EntityHandle,const FTransform & Transform,const FTransform & PrevTransform,const float LODSignificance,const float PrevLODSignificance=-1.0f)
```

AST · строки 665–680

```
667 Если (FMassLODInstancedSkinnedMeshSignificanceRange* Range = GetLODSignificanceRange(LODSignificance))
669   Вызывает Range->AddBatchedTransform(EntityHandle, Transform, PrevTransform, {})
670   Если (PrevLODSignificance >= 0.0f)
672     Объявляет — FMassLODInstancedSkinnedMeshSignificanceRange* PrevRange = GetLODSignificanceRange(PrevLODSignificance);
673     Если (ensureMsgf(PrevRange, TEXT("Couldn't find a valid LODSignificanceRange for PrevLODSignificance %f"), PrevLODSignificance) && PrevRange != Range)
676       Вызывает PrevRange->AddBatchedTransform(EntityHandle, Transform, PrevTransform, Range->SkinnedMeshComponentRefs)
```

<a id="sym-665528"></a>

## FMassInstancedSkinnedMeshInfo::AddBatchedAnimationData

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 682 · function

```
void FMassInstancedSkinnedMeshInfo::AddBatchedAnimationData(const FMassEntityHandle EntityHandle,FAnimSequenceTrackAutoPlayData AnimationData,const float LODSignificance,const float PrevLODSignificance=-1.0f)
```

AST · строки 682–697

```
684 Если (FMassLODInstancedSkinnedMeshSignificanceRange* Range = GetLODSignificanceRange(LODSignificance))
686   Вызывает Range->AddBatchedAnimationData(EntityHandle, AnimationData, {})
687   Если (PrevLODSignificance >= 0.0f)
689     Объявляет — FMassLODInstancedSkinnedMeshSignificanceRange* PrevRange = GetLODSignificanceRange(PrevLODSignificance);
690     Если (ensureMsgf(PrevRange, TEXT("Couldn't find a valid LODSignificanceRange for PrevLODSignificance %f"), PrevLODSignificance) && PrevRange != Range)
693       Вызывает PrevRange->AddBatchedAnimationData(EntityHandle, AnimationData, Range->SkinnedMeshComponentRefs)
```

<a id="sym-665529"></a>

## FMassInstancedSkinnedMeshInfo::RemoveInstance

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 700 · function

```
void FMassInstancedSkinnedMeshInfo::RemoveInstance(const FMassEntityHandle EntityHandle,const float LODSignificance)
```

AST · строки 700–706

```
702 Если (FMassLODInstancedSkinnedMeshSignificanceRange* Range = GetLODSignificanceRange(LODSignificance))
704   Вызывает Range->RemoveInstance(EntityHandle)
```

<a id="sym-665530"></a>

## FMassInstancedSkinnedMeshInfo::AddBatchedCustomData

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 711 · function

```
void FMassInstancedSkinnedMeshInfo::AddBatchedCustomData(InCustomDataType InCustomData,const float LODSignificance,const float PrevLODSignificance=-1.0f,int32 NumFloatsToPad=0)
```

AST · строки 711–726

```
713 Если (FMassLODInstancedSkinnedMeshSignificanceRange* Range = GetLODSignificanceRange(LODSignificance))
715   Вызывает Range->AddBatchedCustomData(InCustomData, {}, NumFloatsToPad)
716   Если (PrevLODSignificance >= 0.0f)
718     Объявляет — FMassLODInstancedSkinnedMeshSignificanceRange* PrevRange = GetLODSignificanceRange(PrevLODSignificance);
719     Если (ensureMsgf(PrevRange, TEXT("Couldn't find a valid LODSignificanceRange for PrevLODSignificance %f"), PrevLODSignificance) && PrevRange != Range)
722       Вызывает PrevRange->AddBatchedCustomData(InCustomData, Range->SkinnedMeshComponentRefs, NumFloatsToPad)
```

<a id="sym-665531"></a>

## FMassInstancedSkinnedMeshInfo::AddBatchedCustomDataFloats

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 734 · function

```
void FMassInstancedSkinnedMeshInfo::AddBatchedCustomDataFloats(const TArray<float> & CustomFloats,const float LODSignificance,const float PrevLODSignificance=-1.0f)
```

AST · строки 734–749

```
736 Если (FMassLODInstancedSkinnedMeshSignificanceRange* Range = GetLODSignificanceRange(LODSignificance))
738   Вызывает Range->AddBatchedCustomDataFloats(CustomFloats, {})
739   Если (PrevLODSignificance >= 0.0f)
741     Объявляет — FMassLODInstancedSkinnedMeshSignificanceRange* PrevRange = GetLODSignificanceRange(PrevLODSignificance);
742     Если (ensureMsgf(PrevRange, TEXT("Couldn't find a valid LODSignificanceRange for PrevLODSignificance %f"), PrevLODSignificance) && PrevRange != Range)
745       Вызывает PrevRange->AddBatchedCustomDataFloats(CustomFloats, Range->SkinnedMeshComponentRefs)
```

<a id="sym-665532"></a>

## FMassInstancedSkinnedMeshInfo::AddBatchedCustomDataFloats

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 757 · function

```
void FMassInstancedSkinnedMeshInfo::AddBatchedCustomDataFloats(TConstArrayView<TArray<float>> PerMeshFloats,const float LODSignificance,const float PrevLODSignificance=-1.0f)
```

AST · строки 757–772

```
759 Если (FMassLODInstancedSkinnedMeshSignificanceRange* Range = GetLODSignificanceRange(LODSignificance))
761   Вызывает Range->AddBatchedCustomDataFloats(PerMeshFloats, {})
762   Если (PrevLODSignificance >= 0.0f)
764     Объявляет — FMassLODInstancedSkinnedMeshSignificanceRange* PrevRange = GetLODSignificanceRange(PrevLODSignificance);
765     Если (ensureMsgf(PrevRange, TEXT("Couldn't find a valid LODSignificanceRange for PrevLODSignificance %f"), PrevLODSignificance) && PrevRange != Range)
768       Вызывает PrevRange->AddBatchedCustomDataFloats(PerMeshFloats, Range->SkinnedMeshComponentRefs)
```

<a id="sym-665533"></a>

## FMassInstancedSkinnedMeshInfo::WriteCustomDataFloatsAtStartIndex

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 774 · function

```
void FMassInstancedSkinnedMeshInfo::WriteCustomDataFloatsAtStartIndex(int32 MeshIndex,const TArrayView<float> & CustomFloats,const float LODSignificance,const int32 FloatsPerInstance,const int32 FloatStartIndex,const float PrevLODSignificance=-1.0f)
```

AST · строки 774–789

```
776 Если (FMassLODInstancedSkinnedMeshSignificanceRange* Range = GetLODSignificanceRange(LODSignificance))
778   Вызывает Range->WriteCustomDataFloatsAtStartIndex(MeshIndex, CustomFloats, FloatsPerInstance, FloatStartIndex, {})
779   Если (PrevLODSignificance >= 0.0f)
781     Объявляет — FMassLODInstancedSkinnedMeshSignificanceRange* PrevRange = GetLODSignificanceRange(PrevLODSignificance);
782     Если (ensureMsgf(PrevRange, TEXT("Couldn't find a valid LODSignificanceRange for PrevLODSignificance %f"), PrevLODSignificance) && PrevRange != Range)
785       Вызывает PrevRange->WriteCustomDataFloatsAtStartIndex(MeshIndex, CustomFloats, FloatsPerInstance, FloatStartIndex, Range->SkinnedMeshComponentRefs)
```

<a id="sym-665534"></a>

## FMassInstancedSkinnedMeshInfo::AddInstancedSkinnedMeshComponent

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 791 · function

```
void FMassInstancedSkinnedMeshInfo::AddInstancedSkinnedMeshComponent(FMassInstancedSkinnedMeshComponentSharedData & SharedData)
```

AST · строки 791–798

```
793 Если (ensure(SharedData.GetInstancedSkinnedMeshComponent()))
795   Вызывает InstancedSkinnedMeshComponents.Add(SharedData.GetMutableInstancedSkinnedMeshComponent())
796   Вызывает SharedData.OnInstancedSkinnedMeshComponentReferenceStored()
```

<a id="sym-665535"></a>

## FMassInstancedSkinnedMeshInfo::GetLODSignificanceRangesNum

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 800 · function

```
int32 FMassInstancedSkinnedMeshInfo::GetLODSignificanceRangesNum() const
```

Возвращает результат LODSignificanceRanges.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 800–800

```
800 Возвращает LODSignificanceRanges.Num()
```

<a id="sym-665536"></a>

## FMassInstancedSkinnedMeshInfo::IsValid

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 802 · function

```
bool FMassInstancedSkinnedMeshInfo::IsValid() const
```

AST · строки 802–805

```
804 Возвращает Desc.Meshes.Num() && InstancedSkinnedMeshComponents.Num() && LODSignificanceRanges.Num()
```

<a id="sym-665537"></a>

## FMassInstancedSkinnedMeshInfo::ClearVisualInstance

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 810 · prototype

```
UE_API void FMassInstancedSkinnedMeshInfo::ClearVisualInstance(UInstancedSkinnedMeshComponent & ISMComponent)
```

Комментарий исходника

```
Destroy the visual instance
```

<a id="sym-665538"></a>

## FMassInstancedSkinnedMeshInfoArrayViewAccessDetector::FMassInstancedSkinnedMeshInfoArrayViewAccessDetector

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 832 · function

```
FMassInstancedSkinnedMeshInfoArrayViewAccessDetector::FMassInstancedSkinnedMeshInfoArrayViewAccessDetector(TArrayView<FMassInstancedSkinnedMeshInfo> InInstancedSkinnedMeshInfos,const FRWAccessDetector & InAccessDetector)
```

AST · строки 832–837

```
833 Инициализирует — : InstancedSkinnedMeshInfos(InInstancedSkinnedMeshInfos) , AccessDetector(&InAccessDetector)
836 Вызывает UE_MT_ACQUIRE_WRITE_ACCESS(*AccessDetector)
```

<a id="sym-665539"></a>

## FMassInstancedSkinnedMeshInfoArrayViewAccessDetector::FMassInstancedSkinnedMeshInfoArrayViewAccessDetector

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 839 · function

```
FMassInstancedSkinnedMeshInfoArrayViewAccessDetector::FMassInstancedSkinnedMeshInfoArrayViewAccessDetector(FMassInstancedSkinnedMeshInfoArrayViewAccessDetector && Other)
```

AST · строки 839–844

```
840 Инициализирует — : InstancedSkinnedMeshInfos(Other.InstancedSkinnedMeshInfos) , AccessDetector(Other.AccessDetector)
843 Записывает в Other.AccessDetector значение nullptr
```

<a id="sym-665540"></a>

## FMassInstancedSkinnedMeshInfoArrayViewAccessDetector::FMassInstancedSkinnedMeshInfoArrayViewAccessDetector

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 845 · prototype

```
FMassInstancedSkinnedMeshInfoArrayViewAccessDetector::FMassInstancedSkinnedMeshInfoArrayViewAccessDetector(const FMassInstancedSkinnedMeshInfoArrayViewAccessDetector & Other)
```

Явное объявление · строки 845–845

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-665541"></a>

## FMassInstancedSkinnedMeshInfoArrayViewAccessDetector::operator =

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 846 · prototype

```
void FMassInstancedSkinnedMeshInfoArrayViewAccessDetector::operator =(const FMassInstancedSkinnedMeshInfoArrayViewAccessDetector & Other)
```

Явное объявление · строки 846–846

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-665542"></a>

## FMassInstancedSkinnedMeshInfoArrayViewAccessDetector::~FMassInstancedSkinnedMeshInfoArrayViewAccessDetector

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 848 · function

```
FMassInstancedSkinnedMeshInfoArrayViewAccessDetector::~FMassInstancedSkinnedMeshInfoArrayViewAccessDetector()
```

AST · строки 848–854

```
850 Если (AccessDetector)
852   Вызывает UE_MT_RELEASE_WRITE_ACCESS(*AccessDetector)
```

<a id="sym-665543"></a>

## FMassInstancedSkinnedMeshInfoArrayViewAccessDetector::operator []

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 856 · function

```
FMassInstancedSkinnedMeshInfo & FMassInstancedSkinnedMeshInfoArrayViewAccessDetector::operator [](int32 Index) const
```

Возвращает результат индексирования InstancedSkinnedMeshInfos значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа InstancedSkinnedMeshInfos.

Границы Ctags · строки 856–859

```
858 Возвращает InstancedSkinnedMeshInfos[Index]
```

<a id="sym-665544"></a>

## FMassInstancedSkinnedMeshInfoArrayViewAccessDetector::IsValidIndex

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 861 · function

```
bool FMassInstancedSkinnedMeshInfoArrayViewAccessDetector::IsValidIndex(const int32 Index) const
```

Возвращает результат InstancedSkinnedMeshInfos.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 861–864

```
863 Возвращает InstancedSkinnedMeshInfos.IsValidIndex(Index)
```

<a id="sym-665545"></a>

## FMassInstancedSkinnedMeshInfoArrayViewAccessDetector::Num

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassSkinnedMeshRepresentationTypes.h, строка 866 · function

```
int32 FMassInstancedSkinnedMeshInfoArrayViewAccessDetector::Num() const
```

Возвращает результат InstancedSkinnedMeshInfos.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 866–869

```
868 Возвращает InstancedSkinnedMeshInfos.Num()
```

<a id="sym-665546"></a>

## UMassStationaryDistanceVisualizationTrait::UMassStationaryDistanceVisualizationTrait

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassStationaryDistanceVisualizationTrait.h, строка 16 · prototype

```
UE_API UMassStationaryDistanceVisualizationTrait::UMassStationaryDistanceVisualizationTrait(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0666.md#sym-665178)

<a id="sym-665547"></a>

## UMassStationaryDistanceVisualizationTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassStationaryDistanceVisualizationTrait.h, строка 18 · prototype

```
UE_API void UMassStationaryDistanceVisualizationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665179)

<a id="sym-665548"></a>

## UMassStationaryDistanceVisualizationTrait::PostEditChangeProperty

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassStationaryDistanceVisualizationTrait.h, строка 22 · prototype

```
UE_API void UMassStationaryDistanceVisualizationTrait::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0666.md#sym-665180)

<a id="sym-665549"></a>

## UMassStationaryISMRepresentationFragmentDestructor::UMassStationaryISMRepresentationFragmentDestructor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassStationaryISMRepresentationFragmentDestructor.h, строка 20 · prototype

```
UE_API UMassStationaryISMRepresentationFragmentDestructor::UMassStationaryISMRepresentationFragmentDestructor()
```

[Разбор связанной реализации](symbols-0666.md#sym-665181)

<a id="sym-665550"></a>

## UMassStationaryISMRepresentationFragmentDestructor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassStationaryISMRepresentationFragmentDestructor.h, строка 23 · prototype

```
UE_API void UMassStationaryISMRepresentationFragmentDestructor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0666.md#sym-665182)

<a id="sym-665551"></a>

## UMassStationaryISMRepresentationFragmentDestructor::Execute

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassStationaryISMRepresentationFragmentDestructor.h, строка 24 · prototype

```
UE_API void UMassStationaryISMRepresentationFragmentDestructor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0666.md#sym-665183)

<a id="sym-665552"></a>

## UMassStationaryISMSwitcherProcessor::UMassStationaryISMSwitcherProcessor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassStationaryISMSwitcherProcessor.h, строка 41 · prototype

```
UE_API UMassStationaryISMSwitcherProcessor::UMassStationaryISMSwitcherProcessor(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0666.md#sym-665185)

<a id="sym-665553"></a>

## UMassStationaryISMSwitcherProcessor::ProcessContext

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassStationaryISMSwitcherProcessor.h, строка 43 · prototype

```
UE_API void UMassStationaryISMSwitcherProcessor::ProcessContext(FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0666.md#sym-665188)

<a id="sym-665554"></a>

## UMassStationaryISMSwitcherProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassStationaryISMSwitcherProcessor.h, строка 47 · prototype

```
UE_API void UMassStationaryISMSwitcherProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0666.md#sym-665186)

Комментарий исходника

```
UMassProcessor overrides begin
```

<a id="sym-665555"></a>

## UMassStationaryISMSwitcherProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassStationaryISMSwitcherProcessor.h, строка 51 · prototype

```
UE_API void UMassStationaryISMSwitcherProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0666.md#sym-665187)

Комментарий исходника

```
UMassProcessor overrides end

UMassRepresentationProcessor overrides begin
```

<a id="sym-665556"></a>

## UMassStationaryVisualizationTrait::UMassStationaryVisualizationTrait

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassStationaryVisualizationTrait.h, строка 16 · prototype

```
UE_API UMassStationaryVisualizationTrait::UMassStationaryVisualizationTrait(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0666.md#sym-665190)

<a id="sym-665557"></a>

## UMassStationaryVisualizationTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassStationaryVisualizationTrait.h, строка 18 · prototype

```
UE_API void UMassStationaryVisualizationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665191)

<a id="sym-665558"></a>

## UMassStationaryVisualizationTrait::PostEditChangeProperty

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassStationaryVisualizationTrait.h, строка 22 · prototype

```
UE_API void UMassStationaryVisualizationTrait::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0666.md#sym-665192)

<a id="sym-665559"></a>

## UMassUpdateISMProcessor::UMassUpdateISMProcessor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassUpdateISMProcessor.h, строка 21 · prototype

```
UE_API UMassUpdateISMProcessor::UMassUpdateISMProcessor()
```

[Разбор связанной реализации](symbols-0666.md#sym-665193)

<a id="sym-665560"></a>

## UMassUpdateISMProcessor::UpdateISMTransform

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassUpdateISMProcessor.h, строка 23 · prototype

```
UE_API void UMassUpdateISMProcessor::UpdateISMTransform(FMassEntityHandle EntityHandle,FMassInstancedStaticMeshInfo & ISMInfo,const FTransform & Transform,const FTransform & PrevTransform,const float LODSignificance,const float PrevLODSignificance=-1.0f)
```

[Разбор связанной реализации](symbols-0666.md#sym-665197)

<a id="sym-665561"></a>

## UMassUpdateISMProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassUpdateISMProcessor.h, строка 28 · prototype

```
UE_API void UMassUpdateISMProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0666.md#sym-665194)

Комментарий исходника

```
Configure the owned FMassEntityQuery instances to express processor's requirements
```

<a id="sym-665562"></a>

## UMassUpdateISMProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassUpdateISMProcessor.h, строка 34 · prototype

```
UE_API void UMassUpdateISMProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0666.md#sym-665195)

Комментарий исходника

```
Execution method for this processor
@param EntitySubsystem is the system to execute the lambdas on each entity chunk
@param Context is the execution context to be passed when executing the lambdas
```

<a id="sym-665563"></a>

## UMassUpdateInstancedSkinnedMeshProcessor::UMassUpdateInstancedSkinnedMeshProcessor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassUpdateSkinnedMeshProcessor.h, строка 20 · prototype

```
UE_API UMassUpdateInstancedSkinnedMeshProcessor::UMassUpdateInstancedSkinnedMeshProcessor()
```

[Разбор связанной реализации](symbols-0666.md#sym-665198)

<a id="sym-665564"></a>

## UMassUpdateInstancedSkinnedMeshProcessor::UpdateMeshTransform

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassUpdateSkinnedMeshProcessor.h, строка 22 · prototype

```
UE_API void UMassUpdateInstancedSkinnedMeshProcessor::UpdateMeshTransform(FMassEntityHandle EntityHandle,FMassInstancedSkinnedMeshInfo & MeshInfo,const FTransform & Transform,const FTransform & PrevTransform,const float LODSignificance,const float PrevLODSignificance=-1.0f)
```

[Разбор связанной реализации](symbols-0666.md#sym-665199)

<a id="sym-665565"></a>

## UMassUpdateInstancedSkinnedMeshProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassUpdateSkinnedMeshProcessor.h, строка 27 · prototype

```
UE_API void UMassUpdateInstancedSkinnedMeshProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0666.md#sym-665200)

Комментарий исходника

```
Configure the owned FMassEntityQuery instances to express processor's requirements
```

<a id="sym-665566"></a>

## UMassUpdateInstancedSkinnedMeshProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassUpdateSkinnedMeshProcessor.h, строка 33 · prototype

```
UE_API void UMassUpdateInstancedSkinnedMeshProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0666.md#sym-665201)

Комментарий исходника

```
Execution method for this processor
@param EntitySubsystem is the system to execute the lambdas on each entity chunk
@param Context is the execution context to be passed when executing the lambdas
```

<a id="sym-665567"></a>

## UMassVisualizationComponent::FindOrAddVisualDesc

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 31 · prototype

```
FStaticMeshInstanceVisualizationDescHandle UMassVisualizationComponent::FindOrAddVisualDesc(const FStaticMeshInstanceVisualizationDesc & Desc)
```

[Разбор связанной реализации](symbols-0666.md#sym-665205)

Комментарий исходника

```
Get the index of the visual type, will add a new one if does not exist
@param Desc is the information for the visual that will be instantiated later via AddVisualInstance()
@return The index of the visual type
```

<a id="sym-665568"></a>

## UMassVisualizationComponent::AddVisualDescWithISMComponent

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 38 · prototype

```
FStaticMeshInstanceVisualizationDescHandle UMassVisualizationComponent::AddVisualDescWithISMComponent(const FStaticMeshInstanceVisualizationDesc & Desc,UInstancedStaticMeshComponent & ISMComponent)
```

[Разбор связанной реализации](symbols-0666.md#sym-665207)

Комментарий исходника

```
Creates a dedicated visual type described by host Desc and ties ISMComponent to it.
@note this is a helper function for a common "single ISMComponent" case. Calls AddVisualDescWithISMComponents under the hood.
@return The index of the visual type
```

<a id="sym-665569"></a>

## UMassVisualizationComponent::AddVisualDescWithISMComponents

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 44 · prototype

```
FStaticMeshInstanceVisualizationDescHandle UMassVisualizationComponent::AddVisualDescWithISMComponents(const FStaticMeshInstanceVisualizationDesc & Desc,TArrayView<TObjectPtr<UInstancedStaticMeshComponent>> ISMComponents)
```

[Разбор связанной реализации](symbols-0666.md#sym-665208)

Комментарий исходника

```
Creates a dedicated visual type described by host Desc and ties given ISMComponents to it.
@return The index of the visual type
```

<a id="sym-665570"></a>

## UMassVisualizationComponent::GetISMCSharedDataForDescriptionIndex

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 49 · prototype

```
const FMassISMCSharedData * UMassVisualizationComponent::GetISMCSharedDataForDescriptionIndex(const int32 DescriptionIndex) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665209)

Комментарий исходника

```
Fetches FMassISMCSharedData indicated by DescriptionIndex, or nullptr if it's not a valid index
```

<a id="sym-665571"></a>

## UMassVisualizationComponent::GetISMCSharedDataForInstancedStaticMesh

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 54 · prototype

```
const FMassISMCSharedData * UMassVisualizationComponent::GetISMCSharedDataForInstancedStaticMesh(const UInstancedStaticMeshComponent * ISMC) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665210)

Комментарий исходника

```
Fetches FMassISMCSharedData indicated by an ISMC, or nullptr if the ISMC is not represented by any shared data.
```

<a id="sym-665572"></a>

## UMassVisualizationComponent::RemoveVisualDesc

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 60 · prototype

```
void UMassVisualizationComponent::RemoveVisualDesc(const FStaticMeshInstanceVisualizationDescHandle VisualizationHandle)
```

[Разбор связанной реализации](symbols-0666.md#sym-665211)

Комментарий исходника

```
Removes all data associated with a given VisualizationIndex. Note that this is safe to do only if there are no
entities relying on this index. No entity data patching will take place.
```

<a id="sym-665573"></a>

## UMassVisualizationComponent::GetMutableVisualInfos

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 63 · function

```
FMassInstancedStaticMeshInfoArrayView UMassVisualizationComponent::GetMutableVisualInfos()
```

AST · строки 63–67

```
65 Объявляет — FMassInstancedStaticMeshInfoArrayView View = MAKE_MASS_INSTANCED_STATIC_MESH_INFO_ARRAY_VIEW(MakeArrayView(InstancedStaticMeshInfos), InstancedStaticMeshInfosDetector);
66 Возвращает MoveTemp(View)
```

<a id="sym-665574"></a>

## UMassVisualizationComponent::ClearAllVisualInstances

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 70 · prototype

```
void UMassVisualizationComponent::ClearAllVisualInstances()
```

[Разбор связанной реализации](symbols-0666.md#sym-665215)

Комментарий исходника

```
Destroy all visual instances
```

<a id="sym-665575"></a>

## UMassVisualizationComponent::DirtyVisuals

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 73 · prototype

```
void UMassVisualizationComponent::DirtyVisuals()
```

[Разбор связанной реализации](symbols-0666.md#sym-665216)

Комментарий исходника

```
Dirty render state on all static mesh components
```

<a id="sym-665576"></a>

## UMassVisualizationComponent::BeginVisualChanges

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 76 · prototype

```
void UMassVisualizationComponent::BeginVisualChanges()
```

[Разбор связанной реализации](symbols-0666.md#sym-665217)

Комментарий исходника

```
Signal the beginning of the static mesh instance changes, used to prepare the batching update of the static mesh instance transforms
```

<a id="sym-665577"></a>

## UMassVisualizationComponent::EndVisualChanges

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 79 · prototype

```
void UMassVisualizationComponent::EndVisualChanges()
```

[Разбор связанной реализации](symbols-0666.md#sym-665220)

Комментарий исходника

```
Signal the end of the static mesh instance changes, used to batch apply the transforms on the static mesh instances
```

<a id="sym-665578"></a>

## UMassVisualizationComponent::ProcessRemoves

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 85 · prototype

```
void UMassVisualizationComponent::ProcessRemoves(UInstancedStaticMeshComponent & ISMComponent,FMassISMCSharedData & SharedData,bool bUpdateNavigation=true)
```

[Разбор связанной реализации](symbols-0666.md#sym-665219)

Комментарий исходника

```
Process all removed IDs in FMassISMCSharedData and apply to the ISM component.
```

<a id="sym-665579"></a>

## UMassVisualizationComponent::HandleChangesWithExternalIDTracking

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 91 · prototype

```
void UMassVisualizationComponent::HandleChangesWithExternalIDTracking(UInstancedStaticMeshComponent & ISMComponent,FMassISMCSharedData & SharedData)
```

[Разбор связанной реализации](symbols-0666.md#sym-665218)

Комментарий исходника

```
Applies changes accumulated in SharedData while manually updating the Instance ID mapping. This approach is done in preparation 
to upcoming ISM changes to keep the mapping management more secure (by making mapping private and fully component-owned).
```

<a id="sym-665580"></a>

## UMassVisualizationComponent::ConstructStaticMeshComponents

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 94 · prototype

```
void UMassVisualizationComponent::ConstructStaticMeshComponents()
```

[Разбор связанной реализации](symbols-0666.md#sym-665212)

Комментарий исходника

```
Recreate all the static mesh components from the InstancedStaticMeshInfos
```

<a id="sym-665581"></a>

## UMassVisualizationComponent::PostInitProperties

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 97 · prototype

```
void UMassVisualizationComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-0666.md#sym-665203)

Комментарий исходника

```
Overridden to make sure this component is only added to a MassVisualizer actor
```

<a id="sym-665582"></a>

## UMassVisualizationComponent::BuildLODSignificanceForInfo

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 104 · prototype

```
void UMassVisualizationComponent::BuildLODSignificanceForInfo(FMassInstancedStaticMeshInfo & Info,TConstArrayView<UInstancedStaticMeshComponent * > StaticMeshRefKeys)
```

[Разбор связанной реализации](symbols-0666.md#sym-665213)

Комментарий исходника

```
Creates LODSignificance ranges for all the meshes indicated by Info
@param ForcedStaticMeshRefKeys if not empty will be used when adding individual FMassStaticMeshInstanceVisualizationMeshDesc
instances to LOD significance ranges.
```

<a id="sym-665583"></a>

## UMassVisualizationComponent::AddInstancedStaticMeshInfo

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 107 · prototype

```
FStaticMeshInstanceVisualizationDescHandle UMassVisualizationComponent::AddInstancedStaticMeshInfo(const FStaticMeshInstanceVisualizationDesc & Desc)
```

[Разбор связанной реализации](symbols-0666.md#sym-665204)

Комментарий исходника

```
Either adds an element to InstancedStaticMeshInfos or reuses an existing entry based on InstancedStaticMeshInfosFreeIndices
```

<a id="sym-665584"></a>

## UMassVisualizationComponent::UE_MT_DECLARE_RW_ACCESS_DETECTOR

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 112 · prototype

```
UMassVisualizationComponent::UE_MT_DECLARE_RW_ACCESS_DETECTOR(InstancedStaticMeshInfosDetector)
```

[Одноимённые определения макроса](macros.md#macro-1949)

<a id="sym-665585"></a>

## UMassVisualizationComponent::FindOrAddSkinnedMeshInstanceVisualDesc

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 139 · prototype

```
FSkinnedMeshInstanceVisualizationDescHandle UMassVisualizationComponent::FindOrAddSkinnedMeshInstanceVisualDesc(const FSkinnedMeshInstanceVisualizationDesc & Desc)
```

[Разбор связанной реализации](symbols-0666.md#sym-665226)

Комментарий исходника

```
Get the index of the visual type, will add a new one if does not exist
@param Desc is the information for the visual that will be instantiated later via AddVisualInstance()
@return The index of the visual type
```

<a id="sym-665586"></a>

## UMassVisualizationComponent::AddSkinnedMeshInstanceVisualDescWithComponent

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 146 · prototype

```
FSkinnedMeshInstanceVisualizationDescHandle UMassVisualizationComponent::AddSkinnedMeshInstanceVisualDescWithComponent(const FSkinnedMeshInstanceVisualizationDesc & Desc,UInstancedSkinnedMeshComponent & InstancedSkinnedMeshComponent)
```

[Разбор связанной реализации](symbols-0666.md#sym-665228)

Комментарий исходника

```
Creates a dedicated visual type described by host Desc and ties InstancedSkinnedMeshComponent to it.
@note this is a helper function for a common "single ISMComponent" case. Calls AddVisualDescWithComponents under the hood.
@return The index of the visual type
```

<a id="sym-665587"></a>

## UMassVisualizationComponent::AddSkinnedMeshInstanceVisualDescWithComponents

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 152 · prototype

```
FSkinnedMeshInstanceVisualizationDescHandle UMassVisualizationComponent::AddSkinnedMeshInstanceVisualDescWithComponents(const FSkinnedMeshInstanceVisualizationDesc & Desc,TArrayView<TObjectPtr<UInstancedSkinnedMeshComponent>> InstancedSkinnedMeshComponents)
```

[Разбор связанной реализации](symbols-0666.md#sym-665229)

Комментарий исходника

```
Creates a dedicated visual type described by host Desc and ties given InstancedSkinnedMeshComponents to it.
@return The index of the visual type
```

<a id="sym-665588"></a>

## UMassVisualizationComponent::GetSharedDataForDescriptionIndex

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 157 · prototype

```
const FMassInstancedSkinnedMeshComponentSharedData * UMassVisualizationComponent::GetSharedDataForDescriptionIndex(const int32 DescriptionIndex) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665230)

Комментарий исходника

```
Fetches FMassInstancedSkinnedMeshComponentSharedData indicated by DescriptionIndex, or nullptr if it's not a valid index
```

<a id="sym-665589"></a>

## UMassVisualizationComponent::GetSharedDataForInstancedSkinnedMeshComponent

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 162 · prototype

```
const FMassInstancedSkinnedMeshComponentSharedData * UMassVisualizationComponent::GetSharedDataForInstancedSkinnedMeshComponent(const UInstancedSkinnedMeshComponent * InstancedSkinnedMeshComponent) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665231)

Комментарий исходника

```
Fetches FMassInstancedSkinnedMeshComponentSharedData indicated by an InstancedSkinnedMeshComponent, or nullptr if the InstancedSkinnedMeshComponent is not represented by any shared data.
```

<a id="sym-665590"></a>

## UMassVisualizationComponent::RemoveSkinnedMeshInstanceVisualDesc

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 168 · prototype

```
void UMassVisualizationComponent::RemoveSkinnedMeshInstanceVisualDesc(const FSkinnedMeshInstanceVisualizationDescHandle VisualizationHandle)
```

[Разбор связанной реализации](symbols-0666.md#sym-665232)

Комментарий исходника

```
Removes all data associated with a given VisualizationIndex. Note that this is safe to do only if there are no
entities relying on this index. No entity data patching will take place.
```

<a id="sym-665591"></a>

## UMassVisualizationComponent::GetMutableInstanceVisualInfos

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 171 · function

```
FMassInstancedSkinnedMeshInfoArrayView UMassVisualizationComponent::GetMutableInstanceVisualInfos()
```

AST · строки 171–175

```
173 Объявляет — FMassInstancedSkinnedMeshInfoArrayView View = MAKE_MASS_INSTANCED_SKINNED_MESH_INFO_ARRAY_VIEW(MakeArrayView(InstancedSkinnedMeshInfos), InstancedSkinnedMeshInfosDetector);
174 Возвращает MoveTemp(View)
```

<a id="sym-665592"></a>

## UMassVisualizationComponent::FindResolvedAnimState

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 177 · function

```
const FMassSkinnedMeshResolvedAnimState * UMassVisualizationComponent::FindResolvedAnimState(const FMassEntityHandle & EntityHandle) const
```

Возвращает результат ResolvedAnimStates.Find с аргументами EntityHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает ResolvedAnimStates.Find(EntityHandle)
```

<a id="sym-665593"></a>

## UMassVisualizationComponent::ProcessRemovesForComponent

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 186 · prototype

```
void UMassVisualizationComponent::ProcessRemovesForComponent(UInstancedSkinnedMeshComponent & InstancedSkinnedMeshComponent,FMassInstancedSkinnedMeshComponentSharedData & SharedData)
```

[Разбор связанной реализации](symbols-0666.md#sym-665233)

Комментарий исходника

```
Process all removed IDs in FMassInstancedSkinnedMeshComponentSharedData and apply to the Instanced Skinned Mesh component.
```

<a id="sym-665594"></a>

## UMassVisualizationComponent::HandleChangesWithExternalIDTrackingForComponent

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 192 · prototype

```
void UMassVisualizationComponent::HandleChangesWithExternalIDTrackingForComponent(UInstancedSkinnedMeshComponent & InstancedSkinnedMeshComponent,FMassInstancedSkinnedMeshComponentSharedData & SharedData)
```

[Разбор связанной реализации](symbols-0666.md#sym-665234)

Комментарий исходника

```
Applies changes accumulated in SharedData while manually updating the Instance ID mapping. This approach is done in preparation
to upcoming Instanced Mesh changes to keep the mapping management more secure (by making mapping private and fully component-owned).
```

<a id="sym-665595"></a>

## UMassVisualizationComponent::ConstructSkinnedMeshComponents

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 195 · prototype

```
void UMassVisualizationComponent::ConstructSkinnedMeshComponents()
```

[Разбор связанной реализации](symbols-0666.md#sym-665235)

Комментарий исходника

```
Recreate all the instanced skinned mesh components from the InstancedSkinnedMeshInfos
```

<a id="sym-665596"></a>

## UMassVisualizationComponent::BuildLODSignificanceForInstancedSkinnedMeshInfo

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 202 · prototype

```
void UMassVisualizationComponent::BuildLODSignificanceForInstancedSkinnedMeshInfo(FMassInstancedSkinnedMeshInfo & Info,TConstArrayView<UInstancedSkinnedMeshComponent * > MeshRefKeys)
```

[Разбор связанной реализации](symbols-0666.md#sym-665236)

Комментарий исходника

```
Creates LODSignificance ranges for all the meshes indicated by Info
@param MeshRefKeys if not empty will be used when adding individual FMassSkinnedMeshInstanceVisualizationMeshDesc
instances to LOD significance ranges.
```

<a id="sym-665597"></a>

## UMassVisualizationComponent::AddInstancedSkinnedMeshInfo

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 205 · prototype

```
FSkinnedMeshInstanceVisualizationDescHandle UMassVisualizationComponent::AddInstancedSkinnedMeshInfo(const FSkinnedMeshInstanceVisualizationDesc & Desc)
```

[Разбор связанной реализации](symbols-0666.md#sym-665238)

Комментарий исходника

```
Either adds an element to InstancedSkinnedMeshInfos or reuses an existing entry based on InstancedSkinnedMeshInfosFreeIndices
```

<a id="sym-665598"></a>

## UMassVisualizationComponent::UE_MT_DECLARE_RW_ACCESS_DETECTOR

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationComponent.h, строка 210 · prototype

```
UMassVisualizationComponent::UE_MT_DECLARE_RW_ACCESS_DETECTOR(InstancedSkinnedMeshInfosDetector)
```

[Одноимённые определения макроса](macros.md#macro-1949)

<a id="sym-665599"></a>

## UMassVisualizationLODProcessor::UMassVisualizationLODProcessor

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationLODProcessor.h, строка 30 · prototype

```
UMassVisualizationLODProcessor::UMassVisualizationLODProcessor()
```

[Разбор связанной реализации](symbols-0666.md#sym-665246)

<a id="sym-665600"></a>

## UMassVisualizationLODProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationLODProcessor.h, строка 35 · prototype

```
void UMassVisualizationLODProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0666.md#sym-665247)

Комментарий исходника

```
Configure the owned FMassEntityQuery instances to express processor's requirements
```

<a id="sym-665601"></a>

## UMassVisualizationLODProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationLODProcessor.h, строка 42 · prototype

```
void UMassVisualizationLODProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0666.md#sym-665249)

Комментарий исходника

```
Execution method for this processor 
@param EntitySubsystem is the system to execute the lambdas on each entity chunk
@param Context is the execution context to be passed when executing the lambdas
```

<a id="sym-665602"></a>

## UMassVisualizationLODProcessor::ForceOffLOD

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationLODProcessor.h, строка 48 · function

```
void UMassVisualizationLODProcessor::ForceOffLOD(bool bForce)
```

Выполняет присваивание bForceOFFLOD из bForce. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в bForceOFFLOD значение bForce
```

<a id="sym-665603"></a>

## UMassVisualizationTrait::UMassVisualizationTrait

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationTrait.h, строка 24 · prototype

```
UE_API UMassVisualizationTrait::UMassVisualizationTrait()
```

[Разбор связанной реализации](symbols-0666.md#sym-665257)

<a id="sym-665604"></a>

## UMassVisualizationTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationTrait.h, строка 84 · prototype

```
UE_API void UMassVisualizationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665258)

<a id="sym-665605"></a>

## UMassVisualizationTrait::ValidateTemplate

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationTrait.h, строка 85 · prototype

```
UE_API bool UMassVisualizationTrait::ValidateTemplate(const FMassEntityTemplateBuildContext & BuildContext,const UWorld & World,FAdditionalTraitRequirements & OutTraitRequirements) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665262)

<a id="sym-665606"></a>

## UMassVisualizationTrait::SanitizeParams

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationTrait.h, строка 94 · prototype

```
UE_API void UMassVisualizationTrait::SanitizeParams(FMassRepresentationParameters & InOutParams,const bool bStaticMeshDeterminedInvalid=false) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665259)

Комментарий исходника

```
Tests whether StaticMeshInstanceDesc is valid and if not cleans up InOutParamss of EMassRepresentationType::StaticMeshInstance
occurrences. 
@param bStaticMeshDeterminedInvalid if StaticMeshInstanceDesc has already been determined invalid then bStaticMeshDeterminedInvalid
can be set to `true` to skip the redundant check.
```

<a id="sym-665607"></a>

## UMassVisualizationTrait::SanitizeMeshParams

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationTrait.h, строка 103 · prototype

```
UE_API void UMassVisualizationTrait::SanitizeMeshParams(FMassRepresentationParameters & InOutParams,const bool bStaticMeshDeterminedInvalid=false,const bool bSkinnedMeshDeterminedInvalid=false) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665260)

Комментарий исходника

```
Tests whether StaticMeshInstanceDesc and SkinnedMeshInstanceDesc are valid and if not cleans up InOutParams for those occurrences.
@param bStaticMeshDeterminedInvalid if StaticMeshInstanceDesc has already been determined invalid then bStaticMeshDeterminedInvalid
can be set to `true` to skip the redundant check.
@param bSkinnedMeshDeterminedInvalid if SkinnedMeshInstanceDesc has already been determined invalid then bSkinnedMeshDeterminedInvalid
can be set to `true` to skip the redundant check.
```

<a id="sym-665608"></a>

## UMassVisualizationTrait::Serialize

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationTrait.h, строка 105 · prototype

```
UE_API void UMassVisualizationTrait::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0666.md#sym-665261)

<a id="sym-665609"></a>

## UMassVisualizationTrait::PostEditChangeProperty

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationTrait.h, строка 107 · prototype

```
UE_API void UMassVisualizationTrait::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0666.md#sym-665264)

<a id="sym-665610"></a>

## UMassVisualizationTrait::ValidateParams

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizationTrait.h, строка 108 · prototype

```
UE_API bool UMassVisualizationTrait::ValidateParams() const
```

[Разбор связанной реализации](symbols-0666.md#sym-665263)

<a id="sym-665611"></a>

## AMassVisualizer::AMassVisualizer

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizer.h, строка 22 · prototype

```
UE_API AMassVisualizer::AMassVisualizer()
```

[Разбор связанной реализации](symbols-0666.md#sym-665265)

<a id="sym-665612"></a>

## AMassVisualizer::GetVisualizationComponent

Plugins/Runtime/MassGameplay/Source/MassRepresentation/Public/MassVisualizer.h, строка 25 · function

```
UMassVisualizationComponent & AMassVisualizer::GetVisualizationComponent() const
```

Границы Ctags · строки 25–25

```
25 Возвращает *VisComponent
```

<a id="sym-665613"></a>

## FMassSimulationModule::StartupModule

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationModule.cpp, строка 10 · prototype

```
void FMassSimulationModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-665614"></a>

## FMassSimulationModule::ShutdownModule

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationModule.cpp, строка 11 · prototype

```
void FMassSimulationModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0666.md#sym-665616)

<a id="sym-665615"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationModule.cpp, строка 14 · function

```
IMPLEMENT_MODULE(FMassSimulationModule,MassSimulation)
```

Границы Ctags · строки 14–21

```
19 Пустое тело функции.
```

<a id="sym-665616"></a>

## FMassSimulationModule::ShutdownModule

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationModule.cpp, строка 24 · function

```
void FMassSimulationModule::ShutdownModule()
```

AST · строки 24–28

```
25 Пустое тело функции.
```

<a id="sym-665617"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationSubsystem.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogMassSim)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-665618"></a>

## UMassSimulationSubsystem::UMassSimulationSubsystem

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationSubsystem.cpp, строка 38 · function

```
UMassSimulationSubsystem::UMassSimulationSubsystem(const FObjectInitializer &)
```

AST · строки 38–41

```
39 Инициализирует — : PhaseManager(new FMassProcessingPhaseManager())
40 Пустое тело функции.
```

<a id="sym-665619"></a>

## UMassSimulationSubsystem::BeginDestroy

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationSubsystem.cpp, строка 43 · function

```
void UMassSimulationSubsystem::BeginDestroy()
```

AST · строки 43–54

```
45 Вызывает ReleaseEventHandles()
47 Если (bSimulationStarted)
49   Вызывает check(EntityManager)
50   Вызывает StopSimulation()
53 Вызывает Super::BeginDestroy()
```

<a id="sym-665620"></a>

## UMassSimulationSubsystem::GetOnProcessingPhaseStarted

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationSubsystem.cpp, строка 56 · function

```
FMassProcessingPhase::FOnPhaseEvent & UMassSimulationSubsystem::GetOnProcessingPhaseStarted(const EMassProcessingPhase Phase)
```

Возвращает результат PhaseManager->GetOnPhaseStart с аргументами Phase. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 56–59

```
58 Возвращает PhaseManager->GetOnPhaseStart(Phase)
```

<a id="sym-665621"></a>

## UMassSimulationSubsystem::GetOnProcessingPhaseFinished

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationSubsystem.cpp, строка 61 · function

```
FMassProcessingPhase::FOnPhaseEvent & UMassSimulationSubsystem::GetOnProcessingPhaseFinished(const EMassProcessingPhase Phase)
```

Возвращает результат PhaseManager->GetOnPhaseEnd с аргументами Phase. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 61–64

```
63 Возвращает PhaseManager->GetOnPhaseEnd(Phase)
```

<a id="sym-665622"></a>

## UMassSimulationSubsystem::GetOnSimulationStarted

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationSubsystem.cpp, строка 66 · function

```
UMassSimulationSubsystem::FOnSimulationStarted & UMassSimulationSubsystem::GetOnSimulationStarted()
```

Границы Ctags · строки 66–69

```
68 Возвращает OnSimulationStarted
```

<a id="sym-665623"></a>

## UMassSimulationSubsystem::IsDuringMassProcessing

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationSubsystem.cpp, строка 71 · function

```
bool UMassSimulationSubsystem::IsDuringMassProcessing() const
```

AST · строки 71–74

```
73 Возвращает EntityManager.IsValid() && EntityManager->IsProcessing()
```

<a id="sym-665624"></a>

## UMassSimulationSubsystem::Initialize

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationSubsystem.cpp, строка 76 · function

```
void UMassSimulationSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 76–87

```
78 Вызывает Super::Initialize(Collection)
80 Объявляет — UMassEntitySubsystem* EntitySubsystem = Collection.InitializeDependency<UMassEntitySubsystem>();
81 Вызывает check(EntitySubsystem)
82 Записывает в EntityManager значение EntitySubsystem->GetMutableEntityManager().AsShared()
84 Вызывает GetOnProcessingPhaseStarted(EMassProcessingPhase::PrePhysics).AddUObject(this, &UMassSimulationSubsystem::OnProcessingPhaseStarted, EMassProcessingPhase::PrePhysics)
86 Вызывает HandleLateCreation()
```

<a id="sym-665625"></a>

## UMassSimulationSubsystem::Deinitialize

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationSubsystem.cpp, строка 89 · function

```
void UMassSimulationSubsystem::Deinitialize()
```

AST · строки 89–100

```
91 Вызывает GetOnProcessingPhaseStarted(EMassProcessingPhase::PrePhysics).RemoveAll(this)
92 Вызывает StopSimulation()
94 Вызывает PhaseManager->Deinitialize()
95 Вызывает EntityManager.Reset()
97 Вызывает ReleaseEventHandles()
99 Вызывает Super::Deinitialize()
```

<a id="sym-665626"></a>

## UMassSimulationSubsystem::PostInitialize

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationSubsystem.cpp, строка 102 · function

```
void UMassSimulationSubsystem::PostInitialize()
```

AST · строки 102–124

```
104 Вызывает Super::PostInitialize()
106 Ветка препроцессора — #if WITH_EDITOR
107   Объявляет — UWorld* World = GetWorld();
108   Если (GEditor && World != nullptr && !World->IsGameWorld())
111     Вызывает RebuildTickPipeline()
113     Записывает в PieBeginEventHandle значение FEditorDelegates::BeginPIE.AddUObject(this, &UMassSimulationSubsystem::OnPieBegin)
114     Записывает в PieEndedEventHandle значение FEditorDelegates::PrePIEEnded.AddUObject(this, &UMassSimulationSubsystem::OnPieEnded)
116     Объявляет — UMassEntitySettings* Settings = GetMutableDefault<UMassEntitySettings>();
117     Вызывает check(Settings)
118     Записывает в MassEntitySettingsChangeHandle значение Settings->GetOnSettingsChange().AddUObject(this, &UMassSimulationSubsystem::OnMassEntitySettingsChange)
121     Вызывает StartSimulation(*World)
```

<a id="sym-665627"></a>

## UMassSimulationSubsystem::OnWorldBeginPlay

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationSubsystem.cpp, строка 126 · function

```
void UMassSimulationSubsystem::OnWorldBeginPlay(UWorld & InWorld)
```

AST · строки 126–136

```
128 Вызывает Super::OnWorldBeginPlay(InWorld)
132 Вызывает RebuildTickPipeline()
135 Вызывает StartSimulation(InWorld)
```

<a id="sym-665628"></a>

## UMassSimulationSubsystem::RegisterDynamicProcessor

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationSubsystem.cpp, строка 138 · function

```
void UMassSimulationSubsystem::RegisterDynamicProcessor(UMassProcessor & Processor)
```

Передаёт управление PhaseManager->RegisterDynamicProcessor с аргументами Processor. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает PhaseManager->RegisterDynamicProcessor(Processor)
```

<a id="sym-665629"></a>

## UMassSimulationSubsystem::UnregisterDynamicProcessor

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationSubsystem.cpp, строка 143 · function

```
void UMassSimulationSubsystem::UnregisterDynamicProcessor(UMassProcessor & Processor)
```

Передаёт управление PhaseManager->UnregisterDynamicProcessor с аргументами Processor. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает PhaseManager->UnregisterDynamicProcessor(Processor)
```

<a id="sym-665630"></a>

## UMassSimulationSubsystem::HandleSimulationTickingEnabledCVarChange

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationSubsystem.cpp, строка 148 · function

```
void UMassSimulationSubsystem::HandleSimulationTickingEnabledCVarChange(IConsoleVariable *)
```

AST · строки 148–185

```
150 Если (GEngine == nullptr)
152   Завершает вызов без значения
155 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
157   Если (Context.WorldType != EWorldType::Inactive)
159     Объявляет — UWorld* World = Context.World();
162     Если (World == nullptr || World->IsGameWorld() == false)
164       Переходит к следующей итерации — continue;
167     Если (UMassSimulationSubsystem* MassSimulationSubsystem = UWorld::GetSubsystem<UMassSimulationSubsystem>(World))
169       Если (UE::Mass::Simulation::bSimulationTickingEnabled)
173         Если (MassSimulationSubsystem->HasCalledBeginPlay())
175           Вызывает MassSimulationSubsystem->StartSimulation(*World)
178       Иначе
180         Вызывает MassSimulationSubsystem->StopSimulation()
```

<a id="sym-665631"></a>

## UMassSimulationSubsystem::RebuildTickPipeline

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationSubsystem.cpp, строка 187 · function

```
void UMassSimulationSubsystem::RebuildTickPipeline()
```

AST · строки 187–203

```
189 Объявляет — UMassEntitySettings* Settings = GetMutableDefault<UMassEntitySettings>();
190 Вызывает check(Settings)
191 Объявляет — TConstArrayView<FMassProcessingPhaseConfig> ProcessingPhasesConfig = Settings->GetProcessingPhasesConfig();
192 Объявляет — FString DependencyGraphFileName;
194 Ветка препроцессора — #if WITH_EDITOR
195   Объявляет — const UWorld* World = GetWorld();
196   Если (World != nullptr && !Settings->DumpDependencyGraphFileName.IsEmpty())
198     Записывает в DependencyGraphFileName значение FString::Printf(TEXT("%s_%s"), *Settings->DumpDependencyGraphFileName, *ToString(World->GetNetMode()))
202 Вызывает PhaseManager->Initialize(*this, ProcessingPhasesConfig, DependencyGraphFileName)
```

<a id="sym-665632"></a>

## UMassSimulationSubsystem::StartSimulation

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationSubsystem.cpp, строка 205 · function

```
void UMassSimulationSubsystem::StartSimulation(UWorld & InWorld)
```

AST · строки 205–220

```
207 Если (bSimulationStarted)
209   Завершает вызов без значения
212 Если (UE::Mass::Simulation::bSimulationTickingEnabled)
214   Вызывает PhaseManager->Start(InWorld)
216   Записывает в bSimulationStarted значение true
218   Вызывает OnSimulationStarted.Broadcast(&InWorld)
```

<a id="sym-665633"></a>

## UMassSimulationSubsystem::StopSimulation

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationSubsystem.cpp, строка 222 · function

```
void UMassSimulationSubsystem::StopSimulation()
```

AST · строки 222–232

```
224 Если (bSimulationStarted == false)
226   Завершает вызов без значения
229 Вызывает PhaseManager->Stop()
231 Записывает в bSimulationStarted значение false
```

<a id="sym-665634"></a>

## UMassSimulationSubsystem::PauseSimulation

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationSubsystem.cpp, строка 234 · function

```
void UMassSimulationSubsystem::PauseSimulation()
```

AST · строки 234–246

```
236 Если (bSimulationPaused == true)
238   Завершает вызов без значения
241 Записывает в bSimulationPaused значение true
243 Вызывает PhaseManager->Pause()
245 Вызывает OnSimulationPaused.Broadcast(this)
```

<a id="sym-665635"></a>

## UMassSimulationSubsystem::ResumeSimulation

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationSubsystem.cpp, строка 248 · function

```
void UMassSimulationSubsystem::ResumeSimulation()
```

AST · строки 248–260

```
250 Если (bSimulationPaused == false)
252   Завершает вызов без значения
255 Записывает в bSimulationPaused значение false
257 Вызывает PhaseManager->Resume()
259 Вызывает OnSimulationResumed.Broadcast(this)
```

<a id="sym-665636"></a>

## UMassSimulationSubsystem::OnProcessingPhaseStarted

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationSubsystem.cpp, строка 262 · function

```
void UMassSimulationSubsystem::OnProcessingPhaseStarted(const float DeltaSeconds,const EMassProcessingPhase Phase) const
```

AST · строки 262–282

```
264 Выбор ветви — switch (Phase)
266   Ветка EMassProcessingPhase::PrePhysics
268     Объявляет — const UMassSimulationSettings* SimSettings = GetDefault<UMassSimulationSettings>();
269     Вызывает check(SimSettings)
270     Если (UE::Mass::Simulation::bDoEntityCompaction && SimSettings->bEntityCompactionEnabled)
272       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DoEntityCompaction)
273       Вызывает check(EntityManager)
274       Вызывает EntityManager->DoEntityCompaction(SimSettings->DesiredEntityCompactionTimeSlicePerTick)
277     Выходит из ближайшего цикла или switch — break;
278   Ветка default
280     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-665637"></a>

## UMassSimulationSubsystem::OnPieBegin

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationSubsystem.cpp, строка 285 · function

```
void UMassSimulationSubsystem::OnPieBegin(const bool bIsSimulation)
```

Передаёт управление StopSimulation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 285–289

```
288 Вызывает StopSimulation()
```

<a id="sym-665638"></a>

## UMassSimulationSubsystem::OnPieEnded

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationSubsystem.cpp, строка 291 · function

```
void UMassSimulationSubsystem::OnPieEnded(const bool bIsSimulation)
```

AST · строки 291–299

```
293 Объявляет — UWorld* World = GetWorld();
294 Если (World && !bSimulationStarted)
297   Вызывает StartSimulation(*World)
```

<a id="sym-665639"></a>

## UMassSimulationSubsystem::OnMassEntitySettingsChange

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationSubsystem.cpp, строка 301 · function

```
void UMassSimulationSubsystem::OnMassEntitySettingsChange(const FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление RebuildTickPipeline без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 301–304

```
303 Вызывает RebuildTickPipeline()
```

<a id="sym-665640"></a>

## UMassSimulationSubsystem::ReleaseEventHandles

Plugins/Runtime/MassGameplay/Source/MassSimulation/Private/MassSimulationSubsystem.cpp, строка 307 · function

```
void UMassSimulationSubsystem::ReleaseEventHandles()
```

AST · строки 307–331

```
309 Ветка препроцессора — #if WITH_EDITOR
310   Если (PieBeginEventHandle.IsValid())
312     Вызывает FEditorDelegates::BeginPIE.Remove(PieBeginEventHandle)
313     Вызывает PieBeginEventHandle.Reset()
315   Если (PieEndedEventHandle.IsValid())
317     Вызывает FEditorDelegates::PrePIEEnded.Remove(PieEndedEventHandle)
318     Вызывает PieEndedEventHandle.Reset()
320   Если (MassEntitySettingsChangeHandle.IsValid())
322     Если (UMassEntitySettings* Settings = GetMutableDefault<UMassEntitySettings>())
324       Вызывает Settings->GetOnSettingsChange().Remove(MassEntitySettingsChangeHandle)
326     Вызывает MassEntitySettingsChangeHandle.Reset()
330 Вызывает OnReleasingEventHandles()
```

<a id="sym-665641"></a>

## IMassSimulationModule::Get

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/IMassSimulationModule.h, строка 25 · function

```
IMassSimulationModule & IMassSimulationModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked<IMassSimulationModule>( "MassSimulation" )
```

<a id="sym-665642"></a>

## IMassSimulationModule::IsAvailable

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/IMassSimulationModule.h, строка 35 · function

```
bool IMassSimulationModule::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "MassSimulation" )
```

<a id="sym-665643"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMassSim,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-665644"></a>

## UMassSimulationSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 22 · prototype

```
UMassSimulationSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSimulationStarted,UWorld *)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSimulationStarted,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-665645"></a>

## UMassSimulationSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 23 · prototype

```
UMassSimulationSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSimulationPauseEvent,TNotNull<UMassSimulationSubsystem * >)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSimulationPauseEvent,TNotNull<UMassSimulationSubsystem * >). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-665646"></a>

## UMassSimulationSubsystem::UMassSimulationSubsystem

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 25 · prototype

```
UMassSimulationSubsystem::UMassSimulationSubsystem(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0666.md#sym-665618)

<a id="sym-665647"></a>

## UMassSimulationSubsystem::GetPhaseManager

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 27 · prototype

```
const FMassProcessingPhaseManager & UMassSimulationSubsystem::GetPhaseManager() const
```

[Разбор связанной реализации](symbols-0666.md#sym-665679)

<a id="sym-665648"></a>

## UMassSimulationSubsystem::GetMutablePhaseManager

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 28 · prototype

```
FMassProcessingPhaseManager & UMassSimulationSubsystem::GetMutablePhaseManager()
```

[Разбор связанной реализации](symbols-0666.md#sym-665680)

<a id="sym-665649"></a>

## UMassSimulationSubsystem::GetOnProcessingPhaseStarted

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 30 · prototype

```
FMassProcessingPhase::FOnPhaseEvent & UMassSimulationSubsystem::GetOnProcessingPhaseStarted(const EMassProcessingPhase Phase)
```

[Разбор связанной реализации](symbols-0666.md#sym-665620)

<a id="sym-665650"></a>

## UMassSimulationSubsystem::GetOnProcessingPhaseFinished

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 31 · prototype

```
FMassProcessingPhase::FOnPhaseEvent & UMassSimulationSubsystem::GetOnProcessingPhaseFinished(const EMassProcessingPhase Phase)
```

[Разбор связанной реализации](symbols-0666.md#sym-665621)

<a id="sym-665651"></a>

## UMassSimulationSubsystem::GetOnSimulationStarted

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 32 · prototype

```
FOnSimulationStarted & UMassSimulationSubsystem::GetOnSimulationStarted()
```

[Разбор связанной реализации](symbols-0666.md#sym-665622)

<a id="sym-665652"></a>

## UMassSimulationSubsystem::GetOnSimulationPaused

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 34 · prototype

```
FOnSimulationPauseEvent & UMassSimulationSubsystem::GetOnSimulationPaused()
```

[Разбор связанной реализации](symbols-0666.md#sym-665676)

<a id="sym-665653"></a>

## UMassSimulationSubsystem::GetOnSimulationResumed

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 35 · prototype

```
FOnSimulationPauseEvent & UMassSimulationSubsystem::GetOnSimulationResumed()
```

[Разбор связанной реализации](symbols-0666.md#sym-665677)

<a id="sym-665654"></a>

## UMassSimulationSubsystem::RegisterDynamicProcessor

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 37 · prototype

```
void UMassSimulationSubsystem::RegisterDynamicProcessor(UMassProcessor & Processor)
```

[Разбор связанной реализации](symbols-0666.md#sym-665628)

<a id="sym-665655"></a>

## UMassSimulationSubsystem::UnregisterDynamicProcessor

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 38 · prototype

```
void UMassSimulationSubsystem::UnregisterDynamicProcessor(UMassProcessor & Processor)
```

[Разбор связанной реализации](symbols-0666.md#sym-665629)

<a id="sym-665656"></a>

## UMassSimulationSubsystem::IsSimulationStarted

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 40 · prototype

```
bool UMassSimulationSubsystem::IsSimulationStarted() const
```

[Разбор связанной реализации](symbols-0666.md#sym-665681)

<a id="sym-665657"></a>

## UMassSimulationSubsystem::IsDuringMassProcessing

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 43 · prototype

```
bool UMassSimulationSubsystem::IsDuringMassProcessing() const
```

[Разбор связанной реализации](symbols-0666.md#sym-665623)

Комментарий исходника

```
@return whether hosted EntityManager is currently, actively being used for processing purposes. Equivalent to calling FMassEntityManager.IsProcessing()
```

<a id="sym-665658"></a>

## UMassSimulationSubsystem::HandleSimulationTickingEnabledCVarChange

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 46 · prototype

```
void UMassSimulationSubsystem::HandleSimulationTickingEnabledCVarChange(IConsoleVariable *)
```

[Разбор связанной реализации](symbols-0666.md#sym-665630)

Комментарий исходника

```
Starts/stops simulation ticking for all worlds, based on new `mass.SimulationTickingEnabled` cvar value
```

<a id="sym-665659"></a>

## UMassSimulationSubsystem::IsSimulationPaused

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 56 · prototype

```
bool UMassSimulationSubsystem::IsSimulationPaused() const
```

[Разбор связанной реализации](symbols-0666.md#sym-665678)

Комментарий исходника

```
Determine if this Simulation is currently paused.

While paused, phases will transition as usual, but processors
will not be executed.

@return True if this Simulation is currently paused; else False
```

<a id="sym-665660"></a>

## UMassSimulationSubsystem::PauseSimulation

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 59 · prototype

```
void UMassSimulationSubsystem::PauseSimulation()
```

[Разбор связанной реализации](symbols-0666.md#sym-665634)

Комментарий исходника

```
Pause the simulation from executing processors during phase ticks
```

<a id="sym-665661"></a>

## UMassSimulationSubsystem::ResumeSimulation

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 62 · prototype

```
void UMassSimulationSubsystem::ResumeSimulation()
```

[Разбор связанной реализации](symbols-0666.md#sym-665635)

Комментарий исходника

```
Resume the simulation executing processors during phase ticks
```

<a id="sym-665662"></a>

## UMassSimulationSubsystem::Initialize

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 66 · prototype

```
void UMassSimulationSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0666.md#sym-665624)

Комментарий исходника

```
UWorldSubsystem BEGIN
```

<a id="sym-665663"></a>

## UMassSimulationSubsystem::PostInitialize

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 67 · prototype

```
void UMassSimulationSubsystem::PostInitialize()
```

[Разбор связанной реализации](symbols-0666.md#sym-665626)

<a id="sym-665664"></a>

## UMassSimulationSubsystem::OnWorldBeginPlay

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 68 · prototype

```
void UMassSimulationSubsystem::OnWorldBeginPlay(UWorld & InWorld)
```

[Разбор связанной реализации](symbols-0666.md#sym-665627)

<a id="sym-665665"></a>

## UMassSimulationSubsystem::Deinitialize

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 69 · prototype

```
void UMassSimulationSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0666.md#sym-665625)

<a id="sym-665666"></a>

## UMassSimulationSubsystem::BeginDestroy

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 71 · prototype

```
void UMassSimulationSubsystem::BeginDestroy()
```

[Разбор связанной реализации](symbols-0666.md#sym-665619)

Комментарий исходника

```
UWorldSubsystem END
```

<a id="sym-665667"></a>

## UMassSimulationSubsystem::RebuildTickPipeline

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 73 · prototype

```
void UMassSimulationSubsystem::RebuildTickPipeline()
```

[Разбор связанной реализации](symbols-0666.md#sym-665631)

<a id="sym-665668"></a>

## UMassSimulationSubsystem::StartSimulation

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 75 · prototype

```
void UMassSimulationSubsystem::StartSimulation(UWorld & InWorld)
```

[Разбор связанной реализации](symbols-0666.md#sym-665632)

<a id="sym-665669"></a>

## UMassSimulationSubsystem::StopSimulation

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 76 · prototype

```
void UMassSimulationSubsystem::StopSimulation()
```

[Разбор связанной реализации](symbols-0666.md#sym-665633)

<a id="sym-665670"></a>

## UMassSimulationSubsystem::OnProcessingPhaseStarted

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 78 · prototype

```
void UMassSimulationSubsystem::OnProcessingPhaseStarted(const float DeltaSeconds,const EMassProcessingPhase Phase) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665636)

<a id="sym-665671"></a>

## UMassSimulationSubsystem::OnPieBegin

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 81 · prototype

```
void UMassSimulationSubsystem::OnPieBegin(const bool bIsSimulation)
```

[Разбор связанной реализации](symbols-0666.md#sym-665637)

<a id="sym-665672"></a>

## UMassSimulationSubsystem::OnPieEnded

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 82 · prototype

```
void UMassSimulationSubsystem::OnPieEnded(const bool bIsSimulation)
```

[Разбор связанной реализации](symbols-0666.md#sym-665638)

<a id="sym-665673"></a>

## UMassSimulationSubsystem::OnMassEntitySettingsChange

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 83 · prototype

```
void UMassSimulationSubsystem::OnMassEntitySettingsChange(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0666.md#sym-665639)

<a id="sym-665674"></a>

## UMassSimulationSubsystem::ReleaseEventHandles

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 87 · prototype

```
void UMassSimulationSubsystem::ReleaseEventHandles()
```

[Разбор связанной реализации](symbols-0666.md#sym-665640)

Комментарий исходника

```
Called when it's time to clean up all the delegate handles. Override OnReleasingEventHandles to add more handles cleanup
```

<a id="sym-665675"></a>

## UMassSimulationSubsystem::OnReleasingEventHandles

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 90 · function

```
void UMassSimulationSubsystem::OnReleasingEventHandles()
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-665676"></a>

## UMassSimulationSubsystem::GetOnSimulationPaused

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 122 · function

```
UMassSimulationSubsystem::FOnSimulationPauseEvent & UMassSimulationSubsystem::GetOnSimulationPaused()
```

Границы Ctags · строки 122–125

```
124 Возвращает OnSimulationPaused
```

<a id="sym-665677"></a>

## UMassSimulationSubsystem::GetOnSimulationResumed

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 127 · function

```
UMassSimulationSubsystem::FOnSimulationPauseEvent & UMassSimulationSubsystem::GetOnSimulationResumed()
```

Границы Ctags · строки 127–130

```
129 Возвращает OnSimulationResumed
```

<a id="sym-665678"></a>

## UMassSimulationSubsystem::IsSimulationPaused

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 132 · function

```
bool UMassSimulationSubsystem::IsSimulationPaused() const
```

AST · строки 132–135

```
134 Возвращает bSimulationPaused
```

<a id="sym-665679"></a>

## UMassSimulationSubsystem::GetPhaseManager

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 137 · function

```
const FMassProcessingPhaseManager & UMassSimulationSubsystem::GetPhaseManager() const
```

Возвращает результат PhaseManager.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 137–140

```
139 Возвращает PhaseManager.Get()
```

<a id="sym-665680"></a>

## UMassSimulationSubsystem::GetMutablePhaseManager

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 142 · function

```
FMassProcessingPhaseManager & UMassSimulationSubsystem::GetMutablePhaseManager()
```

Возвращает результат PhaseManager.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 142–145

```
144 Возвращает PhaseManager.Get()
```

<a id="sym-665681"></a>

## UMassSimulationSubsystem::IsSimulationStarted

Plugins/Runtime/MassGameplay/Source/MassSimulation/Public/MassSimulationSubsystem.h, строка 147 · function

```
bool UMassSimulationSubsystem::IsSimulationStarted() const
```

AST · строки 147–150

```
149 Возвращает bSimulationStarted
```

<a id="sym-665682"></a>

## USmartObjectMassBehaviorDefinition::Activate

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectBehaviorDefinition.cpp, строка 10 · function

```
void USmartObjectMassBehaviorDefinition::Activate(FMassCommandBuffer & CommandBuffer,const FMassBehaviorEntityContext & EntityContext) const
```

AST · строки 10–15

```
12 Объявляет — FMassSmartObjectTimedBehaviorFragment TimedBehaviorFragment;
13 Записывает в TimedBehaviorFragment.UseTime значение UseTime
14 Вызывает CommandBuffer.PushCommand<FMassCommandAddFragmentInstances>(EntityContext.EntityView.GetEntity(), TimedBehaviorFragment)
```

<a id="sym-665683"></a>

## USmartObjectMassBehaviorDefinition::Deactivate

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectBehaviorDefinition.cpp, строка 17 · function

```
void USmartObjectMassBehaviorDefinition::Deactivate(FMassCommandBuffer & CommandBuffer,const FMassBehaviorEntityContext & EntityContext) const
```

AST · строки 17–20

```
19 Вызывает CommandBuffer.RemoveFragment<FMassSmartObjectTimedBehaviorFragment>(EntityContext.EntityView.GetEntity())
```

<a id="sym-665684"></a>

## UE::Mass::SmartObject::StopInteraction

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectHandler.cpp, строка 18 · function

```
void UE::Mass::SmartObject::StopInteraction(FMassCommandBuffer & CommandBuffer,const FMassBehaviorEntityContext & Context,const FSmartObjectClaimHandle & ClaimHandle,const EMassSmartObjectInteractionStatus NewStatus)
```

AST · строки 18–35

```
20 Объявляет — FMassSmartObjectUserFragment& User = Context.EntityView.GetFragmentData<FMassSmartObjectUserFragment>();
21 Если ( User.InteractionHandle == ClaimHandle)
23   Если (User.InteractionStatus == EMassSmartObjectInteractionStatus::InProgress || User.InteractionStatus == EMassSmartObjectInteractionStatus::BehaviorCompleted)
26     Если (const USmartObjectMassBehaviorDefinition* BehaviorDefinition = Context.SmartObjectSubsystem.GetBehaviorDefinition<USmartObjectMassBehaviorDefinition>(User.InteractionHandle))
28       Вызывает BehaviorDefinition->Deactivate(CommandBuffer, Context)
32   Записывает в User.InteractionStatus значение NewStatus
33   Вызывает User.InteractionHandle.Invalidate()
```

<a id="sym-665685"></a>

## UE::Mass::SmartObject::OnSlotInvalidated

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectHandler.cpp, строка 45 · function

```
void UE::Mass::SmartObject::OnSlotInvalidated(const FSmartObjectClaimHandle & ClaimHandle,const ESmartObjectSlotState State,FPayload Payload)
```

AST · строки 45–62

```
47 Объявляет — USmartObjectSubsystem* SmartObjectSubsystem = Payload.SmartObjectSubsystem.Get();
48 Объявляет — FMassEntityManager* EntityManager = Payload.EntityManager.Get();
49 Объявляет — UMassSignalSubsystem* SignalSubsystem = Payload.SignalSubsystem.Get();
50 Если (SmartObjectSubsystem != nullptr && EntityManager != nullptr && SignalSubsystem != nullptr && EntityManager->IsEntityActive(Payload.Entity))
52   Объявляет — const FMassBehaviorEntityContext Context(FMassEntityView(*EntityManager, Payload.Entity), *SmartObjectSubsystem);
54   Вызывает StopInteraction(EntityManager->Defer(), Context, ClaimHandle, EMassSmartObjectInteractionStatus::Aborted)
55   Если (EntityManager->IsProcessing() == false)
57     Вызывает EntityManager->FlushCommands()
60   Вызывает SignalSubsystem->SignalEntity(UE::Mass::Signals::SmartObjectInteractionAborted, Payload.Entity)
```

<a id="sym-665686"></a>

## FMassSmartObjectHandler::FindCandidatesAsync

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectHandler.cpp, строка 68 · function

```
FMassSmartObjectRequestID FMassSmartObjectHandler::FindCandidatesAsync(const FMassEntityHandle RequestingEntity,const FGameplayTagContainer & UserTags,const FGameplayTagQuery & ActivityRequirements,const FVector & Location) const
```

AST · строки 68–78

```
70 Объявляет — UE::Mass::SmartObject::FFindCandidatesParameters Parameters { .UserTags = UserTags, .ActivityRequirements = ActivityRequirements, .Location = Location };
77 Возвращает FindCandidatesAsync(RequestingEntity, MoveTemp(Parameters))
```

<a id="sym-665687"></a>

## FMassSmartObjectHandler::FindCandidatesAsync

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectHandler.cpp, строка 80 · function

```
FMassSmartObjectRequestID FMassSmartObjectHandler::FindCandidatesAsync(const FMassEntityHandle RequestingEntity,const FGameplayTagContainer & UserTags,const FGameplayTagQuery & ActivityRequirements,const FZoneGraphCompactLaneLocation & LaneLocation) const
```

AST · строки 80–90

```
82 Объявляет — UE::Mass::SmartObject::FFindCandidatesParameters Parameters { .UserTags = UserTags, .ActivityRequirements = ActivityRequirements, .LaneLocation = LaneLocation };
89 Возвращает FindCandidatesAsync(RequestingEntity, MoveTemp(Parameters))
```

<a id="sym-665688"></a>

## FMassSmartObjectHandler::FindCandidatesAsync

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectHandler.cpp, строка 92 · function

```
FMassSmartObjectRequestID FMassSmartObjectHandler::FindCandidatesAsync(const FMassEntityHandle RequestingEntity,UE::Mass::SmartObject::FFindCandidatesParameters && Parameters) const
```

AST · строки 92–135

```
94 Объявляет — const FMassEntityHandle ReservedEntity = ExecutionContext.GetEntityManagerChecked().ReserveEntity();
95 Объявляет — FMassSmartObjectRequestResultFragment ResultFragment;
97 Если (Parameters.LaneLocation.LaneHandle.IsValid())
99   Объявляет — FMassSmartObjectLaneLocationRequestFragment RequestFragment;
100   Записывает в RequestFragment.CompactLaneLocation значение Parameters.LaneLocation
101   Записывает в RequestFragment.RequestingEntity значение RequestingEntity
102   Записывает в RequestFragment.UserTags значение Parameters.UserTags
103   Записывает в RequestFragment.ActivityRequirements значение Parameters.ActivityRequirements
105   Если (Parameters.MRUSlots.NumSlots > 0)
107     Объявляет — UE::Mass::SmartObject::FMRUSlotsFragment MRUSlotsFragment{.Slots = Parameters.MRUSlots};
108     Вызывает ExecutionContext.Defer().PushCommand<FMassCommandAddFragmentInstances>(ReservedEntity, RequestFragment, MRUSlotsFragment, ResultFragment)
110   Иначе
112     Вызывает ExecutionContext.Defer().PushCommand<FMassCommandAddFragmentInstances>(ReservedEntity, RequestFragment, ResultFragment)
115 Иначе
117   Объявляет — FMassSmartObjectWorldLocationRequestFragment RequestFragment;
118   Записывает в RequestFragment.SearchOrigin значение Parameters.Location
119   Записывает в RequestFragment.RequestingEntity значение RequestingEntity
120   Записывает в RequestFragment.UserTags значение Parameters.UserTags
121   Записывает в RequestFragment.ActivityRequirements значение Parameters.ActivityRequirements
123   Если (Parameters.MRUSlots.NumSlots > 0)
125     Объявляет — UE::Mass::SmartObject::FMRUSlotsFragment MRUSlotsFragment{ .Slots = Parameters.MRUSlots };
126     Вызывает ExecutionContext.Defer().PushCommand<FMassCommandAddFragmentInstances>(ReservedEntity, RequestFragment, MRUSlotsFragment, ResultFragment)
128   Иначе
130     Вызывает ExecutionContext.Defer().PushCommand<FMassCommandAddFragmentInstances>(ReservedEntity, RequestFragment, ResultFragment)
134 Возвращает FMassSmartObjectRequestID(ReservedEntity)
```

<a id="sym-665689"></a>

## FMassSmartObjectHandler::GetRequestCandidates

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectHandler.cpp, строка 137 · function

```
const FMassSmartObjectCandidateSlots * FMassSmartObjectHandler::GetRequestCandidates(const FMassSmartObjectRequestID & RequestID) const
```

AST · строки 137–156

```
139 Объявляет — const FMassEntityHandle RequestEntity = static_cast<FMassEntityHandle>(RequestID);
140 Объявляет — const FMassEntityManager& EntityManager = ExecutionContext.GetEntityManagerChecked();
142 Если (!ensureMsgf(EntityManager.IsEntityValid(RequestEntity), TEXT("Invalid request.")))
144   Возвращает nullptr
148 Если (!EntityManager.IsEntityBuilt(RequestEntity))
150   Возвращает nullptr
153 Объявляет — const FMassSmartObjectRequestResultFragment& RequestFragment = EntityManager.GetFragmentDataChecked<FMassSmartObjectRequestResultFragment>(RequestEntity);
155 Возвращает RequestFragment.bProcessed ? &RequestFragment.Candidates : nullptr
```

<a id="sym-665690"></a>

## FMassSmartObjectHandler::RemoveRequest

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectHandler.cpp, строка 158 · function

```
void FMassSmartObjectHandler::RemoveRequest(const FMassSmartObjectRequestID & RequestID) const
```

AST · строки 158–162

```
160 Объявляет — const FMassEntityHandle RequestEntity = static_cast<FMassEntityHandle>(RequestID);
161 Вызывает ExecutionContext.Defer().DestroyEntity(RequestEntity)
```

<a id="sym-665691"></a>

## FMassSmartObjectHandler::ClaimCandidate

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectHandler.cpp, строка 164 · function

```
FSmartObjectClaimHandle FMassSmartObjectHandler::ClaimCandidate(const FMassEntityHandle Entity,FMassSmartObjectUserFragment & User,const FMassSmartObjectCandidateSlots & Candidates,ESmartObjectClaimPriority ClaimPriority) const
```

AST · строки 164–191

```
166 Вызывает checkf(!User.InteractionHandle.IsValid(), TEXT("User should not already have an interaction."))
168 Объявляет — const TConstArrayView<FSmartObjectCandidateSlot> View = MakeArrayView(Candidates.Slots.GetData(), Candidates.NumSlots);
170 Объявляет — FSmartObjectClaimHandle ClaimedSlot;
172 Перебор — for (const FSmartObjectCandidateSlot& CandidateSlot : View)
174   Записывает в ClaimedSlot значение ClaimSmartObject(Entity, User, CandidateSlot.Result, ClaimPriority)
175   Если (ClaimedSlot.IsValid())
177     Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
178       Вызывает UE_CVLOG(UE::Mass::Debug::IsDebuggingEntity(Entity), &SmartObjectSubsystem, LogSmartObject, Log, TEXT("[%s] claimed [%s]"), *Entity.DebugGetDescription(), *LexToString(CandidateSlot.Result))
186     Выходит из ближайшего цикла или switch — break;
190 Возвращает ClaimedSlot
```

<a id="sym-665692"></a>

## FMassSmartObjectHandler::ClaimSmartObject

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectHandler.cpp, строка 193 · function

```
FSmartObjectClaimHandle FMassSmartObjectHandler::ClaimSmartObject(const FMassEntityHandle Entity,FMassSmartObjectUserFragment & User,const FSmartObjectRequestResult & RequestResult,ESmartObjectClaimPriority ClaimPriority) const
```

AST · строки 193–218

```
195 Объявляет — const FSmartObjectClaimHandle ClaimHandle = SmartObjectSubsystem.MarkSlotAsClaimed(RequestResult.SlotHandle, ClaimPriority, FConstStructView::Make(FSmartObjectMassEntityUserData(Entity)));
197 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
198   Вызывает UE_CVLOG(UE::Mass::Debug::IsDebuggingEntity(Entity), &SmartObjectSubsystem, LogSmartObject, Log, TEXT("[%s] claim for [%s] %s"), *Entity.DebugGetDescription(), *LexToString(RequestResult), ClaimHandle.IsValid() ? TEXT("Succeeded") : TEXT("Failed"))
210 Объявляет — UE::Mass::SmartObject::FPayload Payload;
211 Записывает в Payload.Entity значение Entity
212 Записывает в Payload.EntityManager значение ExecutionContext.GetEntityManagerChecked().AsShared()
213 Записывает в Payload.SmartObjectSubsystem значение &SmartObjectSubsystem
214 Записывает в Payload.SignalSubsystem значение &SignalSubsystem
215 Вызывает SmartObjectSubsystem.RegisterSlotInvalidationCallback(ClaimHandle, FOnSlotInvalidated::CreateStatic(&UE::Mass::SmartObject::OnSlotInvalidated, Payload))
217 Возвращает ClaimHandle
```

<a id="sym-665693"></a>

## FMassSmartObjectHandler::StartUsingSmartObject

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectHandler.cpp, строка 220 · function

```
bool FMassSmartObjectHandler::StartUsingSmartObject(const FMassEntityHandle Entity,FMassSmartObjectUserFragment & User,const FSmartObjectClaimHandle ClaimHandle) const
```

AST · строки 220–249

```
225 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
226   Вызывает UE_CVLOG(UE::Mass::Debug::IsDebuggingEntity(Entity), &SmartObjectSubsystem, LogSmartObject, Log, TEXT("[%s] starts using [%s]"), *Entity.DebugGetDescription(), *LexToString(User.InteractionHandle))
235 Объявляет — const USmartObjectMassBehaviorDefinition* BehaviorDefinition = SmartObjectSubsystem.MarkSlotAsOccupied<USmartObjectMassBehaviorDefinition>(ClaimHandle);
236 Если (BehaviorDefinition == nullptr)
238   Возвращает false
241 Записывает в User.InteractionStatus значение EMassSmartObjectInteractionStatus::InProgress
242 Записывает в User.InteractionHandle значение ClaimHandle
245 Объявляет — const FMassBehaviorEntityContext Context(FMassEntityView(ExecutionContext.GetEntityManagerChecked(), Entity), SmartObjectSubsystem);
246 Вызывает BehaviorDefinition->Activate(ExecutionContext.Defer(), Context)
248 Возвращает true
```

<a id="sym-665694"></a>

## FMassSmartObjectHandler::StopUsingSmartObject

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectHandler.cpp, строка 252 · function

```
void FMassSmartObjectHandler::StopUsingSmartObject(const FMassEntityHandle Entity,FMassSmartObjectUserFragment & User,const EMassSmartObjectInteractionStatus NewStatus) const
```

AST · строки 252–303

```
254 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
255   Вызывает UE_CVLOG(UE::Mass::Debug::IsDebuggingEntity(Entity), &SmartObjectSubsystem, LogSmartObject, Log, TEXT("[%s] releases handle [%s]"), *Entity.DebugGetDescription(), *LexToString(User.InteractionHandle))
264 Ветка препроцессора — #if DO_ENSURE
265   Объявляет — const EMassSmartObjectInteractionStatus CurrentStatus = User.InteractionStatus;
267   Выбор ветви — switch (CurrentStatus)
269     Ветка EMassSmartObjectInteractionStatus::Unset
270       Вызывает ensureMsgf(NewStatus == EMassSmartObjectInteractionStatus::Unset, TEXT("Not expecting new status for inactive interaction. Received %s"), *UEnum::GetValueAsString(NewStatus))
273       Выходит из ближайшего цикла или switch — break;
275     Ветка EMassSmartObjectInteractionStatus::InProgress
276       Вызывает ensureMsgf(NewStatus == EMassSmartObjectInteractionStatus::BehaviorCompleted || NewStatus == EMassSmartObjectInteractionStatus::TaskCompleted || NewStatus == EMassSmartObjectInteractionStatus::Aborted, TEXT("Expecting status 'BehaviorCompleted', 'TaskCompleted' or 'Aborted' for in progress interaction. Received %s"), *UEnum::GetValueAsString(NewStatus))
281       Выходит из ближайшего цикла или switch — break;
283     Ветка EMassSmartObjectInteractionStatus::BehaviorCompleted
284       Вызывает ensureMsgf(NewStatus == EMassSmartObjectInteractionStatus::TaskCompleted || NewStatus == EMassSmartObjectInteractionStatus::Aborted, TEXT("Expecting status 'TaskCompleted' or 'Aborted' for 'BehaviorCompleted' interaction. Received %s"), *UEnum::GetValueAsString(NewStatus))
287       Выходит из ближайшего цикла или switch — break;
289     Ветка EMassSmartObjectInteractionStatus::TaskCompleted
290     Ветка EMassSmartObjectInteractionStatus::Aborted
291       Вызывает ensureMsgf(false, TEXT("Not expecting status changes for'Completed' or 'Aborted' interaction. Current %s - Received %s"), *UEnum::GetValueAsString(CurrentStatus), *UEnum::GetValueAsString(NewStatus))
294       Выходит из ближайшего цикла или switch — break;
296     Ветка default
297       Вызывает ensureMsgf(false, TEXT("Unhandled state: %s"), *UEnum::GetValueAsString(NewStatus))
301 Объявляет — const FMassBehaviorEntityContext Context(FMassEntityView(ExecutionContext.GetEntityManagerChecked(), Entity), SmartObjectSubsystem);
302 Вызывает UE::Mass::SmartObject::StopInteraction(ExecutionContext.Defer(), Context, User.InteractionHandle, NewStatus)
```

<a id="sym-665695"></a>

## FMassSmartObjectHandler::ReleaseSmartObject

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectHandler.cpp, строка 306 · function

```
void FMassSmartObjectHandler::ReleaseSmartObject(const FMassEntityHandle Entity,FMassSmartObjectUserFragment & User,const FSmartObjectClaimHandle ClaimHandle) const
```

AST · строки 306–330

```
308 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
309   Вызывает UE_CVLOG(UE::Mass::Debug::IsDebuggingEntity(Entity), &SmartObjectSubsystem, LogSmartObject, Log, TEXT("[%s] releases handle [%s]"), *Entity.DebugGetDescription(), *LexToString(User.InteractionHandle))
318 Ветка препроцессора — #if DO_ENSURE
319   Если (User.InteractionStatus == EMassSmartObjectInteractionStatus::InProgress)
321     Вызывает ensureMsgf(false, TEXT("Expecting interaction to be compled before releasing the SmartObject. Current state %s"), *UEnum::GetValueAsString(User.InteractionStatus))
325 Объявляет — const FMassBehaviorEntityContext Context(FMassEntityView(ExecutionContext.GetEntityManagerChecked(), Entity), SmartObjectSubsystem);
327 Вызывает SmartObjectSubsystem.UnregisterSlotInvalidationCallback(ClaimHandle)
329 Вызывает Context.SmartObjectSubsystem.MarkSlotAsFree(ClaimHandle)
```

<a id="sym-665696"></a>

## UMassSmartObjectCandidatesFinderProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectProcessor.cpp, строка 28 · function

```
void UMassSmartObjectCandidatesFinderProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 28–47

```
30 Вызывает WorldRequestQuery.AddRequirement<FMassSmartObjectWorldLocationRequestFragment>(EMassFragmentAccess::ReadOnly)
31 Вызывает WorldRequestQuery.AddRequirement<FMassSmartObjectRequestResultFragment>(EMassFragmentAccess::ReadWrite)
32 Вызывает WorldRequestQuery.AddRequirement<UE::Mass::SmartObject::FMRUSlotsFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
33 Вызывает WorldRequestQuery.AddTagRequirement<FMassSmartObjectCompletedRequestTag>(EMassFragmentPresence::None)
34 Вызывает WorldRequestQuery.AddSubsystemRequirement<USmartObjectSubsystem>(EMassFragmentAccess::ReadOnly)
35 Вызывает WorldRequestQuery.RegisterWithProcessor(*this)
37 Вызывает LaneRequestQuery.AddRequirement<FMassSmartObjectLaneLocationRequestFragment>(EMassFragmentAccess::ReadOnly)
38 Вызывает LaneRequestQuery.AddRequirement<FMassSmartObjectRequestResultFragment>(EMassFragmentAccess::ReadWrite)
39 Вызывает LaneRequestQuery.AddRequirement<UE::Mass::SmartObject::FMRUSlotsFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
40 Вызывает LaneRequestQuery.AddTagRequirement<FMassSmartObjectCompletedRequestTag>(EMassFragmentPresence::None)
41 Вызывает LaneRequestQuery.AddSubsystemRequirement<UZoneGraphSubsystem>(EMassFragmentAccess::ReadOnly)
42 Вызывает LaneRequestQuery.AddSubsystemRequirement<USmartObjectSubsystem>(EMassFragmentAccess::ReadOnly)
43 Вызывает LaneRequestQuery.RegisterWithProcessor(*this)
45 Вызывает ProcessorRequirements.AddSubsystemRequirement<UMassSignalSubsystem>(EMassFragmentAccess::ReadWrite)
46 Вызывает ProcessorRequirements.AddSubsystemRequirement<UZoneGraphAnnotationSubsystem>(EMassFragmentAccess::ReadOnly)
```

<a id="sym-665697"></a>

## UMassSmartObjectCandidatesFinderProcessor::UMassSmartObjectCandidatesFinderProcessor

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectProcessor.cpp, строка 49 · function

```
UMassSmartObjectCandidatesFinderProcessor::UMassSmartObjectCandidatesFinderProcessor()
```

AST · строки 49–58

```
50 Инициализирует — : WorldRequestQuery(*this) , LaneRequestQuery(*this)
57 Вызывает ExecutionOrder.ExecuteBefore.Add(UE::Mass::ProcessorGroupNames::Behavior)
```

<a id="sym-665698"></a>

## UMassSmartObjectCandidatesFinderProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectProcessor.cpp, строка 60 · function

```
void UMassSmartObjectCandidatesFinderProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext)
```

AST с фрагментами · строки 60–340

```
62 Объявляет — UMassSignalSubsystem& SignalSubsystem = ExecutionContext.GetMutableSubsystemChecked<UMassSignalSubsystem>();
63 Объявляет — const UZoneGraphAnnotationSubsystem& AnnotationSubsystem = ExecutionContext.GetSubsystemChecked<UZoneGraphAnnotationSubsystem>();
66 Объявляет — FSmartObjectRequestFilter Filter;
67 Записывает в Filter.BehaviorDefinitionClasses значение { USmartObjectMassBehaviorDefinition::StaticClass() }
70 Объявляет — TArray<FMassEntityHandle> EntitiesToSignal;
72 Объявляет — auto BeginRequestProcessing = [](const FMassEntityHandle Entity, FMassExecutionContext& Context, FMassSmartObjectRequestResultFragment& Result) { Context.Defer().AddTag<FMassSmartObjectCompletedRequestTag>(Entity); Result.Candidates.NumSlots = 0; };
78 Объявляет — auto EndRequestProcessing = [](const UObject* LogOwner, const FMassEntityHandle Entity, FMassSmartObjectRequestResultFragment& Result) { if (Result.Candidates.NumSlots > 0) { TArrayView<FSmartObjectCandidateSlot> View = MakeArrayView(Result.Candidates.Slots.GetData(), Result.Candidates.NumSlots); Algo::Sort(View, [](const FSmartObjectCandidateSlot& LHS, const FSmartObjectCandidateSlot& RHS) { return LHS.Cost < RHS.Cost; }); } Result.bProcessed = true; #if WITH_MASSGAMEPLAY_DEBUG UE_VLOG(LogOwner, LogSmartObject, VeryVerbose, TEXT("[%s] search completed: found %d"), *Entity.DebugGetDescription(), Result.Candidates.NumSlots); #endif // WITH_MASSGAMEPLAY_DEBUG };
93 Вызывает WorldRequestQuery.ForEachEntityChunk(ExecutionContext, [this, &Filter, &EntitiesToSignal, &BeginRequestProcessing, &EndRequestProcessing](FMassExecutionContext& Context) { const USmartObjectSubsystem& SmartObjectSubsystem = Context.GetSubsystemChecked<USmartObjectSubsystem>(); const int32 NumEntities = Context.GetNumEntities(); EntitiesToSignal.Reserve(EntitiesToSignal.Num() + NumEntities); const TConstArrayView<FMassSmartObjectWorldLocationRequestFragment> RequestList = Context.GetFragmentView<FMassSmartObjectWorldLocationRequestFragment>(); const TConstArrayView<UE::Mass::SmartObject::FMRUSlotsFragment> MRUSlotsList = Context.GetFragmentView<UE::Mass::SmartObject::FMRUSlotsFragment>(); const TArrayView<FMassSmartObjectRequestResultFragment> ResultList = Context.GetMutableFragmentView<FMassSmartObjectRequestResultFragment>(); TArray<FSmartObjectRequestResult> QueryResults; TArray<FSmartObjectCandidateSlot> SortedCandidateSlots; for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FMassSmartObjectWorldLocationRequestFragment& RequestFragment = RequestList[EntityIt]; FMassSmartObjectRequestResultFragment& Result = ResultList[EntityIt]; EntitiesToSignal.Add(RequestFragment.RequestingEntity); const FVector& SearchOrigin = RequestFragment.SearchOrigin; const FBox& SearchBounds = FBox::BuildAABB(SearchOrigin, FVector(SearchExtents)); const FMassEntityHandle Entity = Context.GetEntity(EntityIt); bool bDisplayDebug = false; FColor DebugColor(FColor::White); #if WITH_MASSGAMEPLAY_DEBUG bDisplayDebug = UE::Mass::Debug::IsDebuggingEntity(Entity, &DebugColor); #endif // WITH_MASSGAMEPLAY_DEBUG BeginRequestProcessing(Entity, Context, Result); ON_SCOPE_EXIT{ EndRequestProcessing(&SmartObjectSubsystem, Entity, Result); }; Filter.UserTags = RequestFragment.UserTags; Filter.ActivityRequirements = RequestFragment.ActivityRequirements; QueryResults.Reset(); SmartObjectSubsystem.FindSmartObjects(FSmartObjectRequest(SearchBounds, Filter), QueryResults); SortedCandidateSlots.Reset(QueryResults.Num()); // Gather MRU slots to ignore if the settings are set to use them TArray<FSmartObjectSlotHandle> SlotsToIgnore; if (MRUSlotsList.Num() > 0) { MRUSlotsList[EntityIt].Slots.AppendTo(SlotsToIgnore); const UE::Mass::SmartObject::FMRUSlots& Slots = MRUSlotsList[EntityIt].Slots; SlotsToIgnore.Reserve(Slots.NumSlots); for (int32 SlotIndex = Slots.NumSlots - 1; SlotIndex >= 0; SlotIndex--) { SlotsToIgnore.Push(Slots.Slots[SlotIndex].Slot); } } for (const FSmartObjectRequestResult& QueryResult : QueryResults) { if (SlotsToIgnore.Contains(QueryResult.SlotHandle)) { continue; } const FVector SlotLocation = SmartObjectSubsystem.GetSlotLocation(QueryResult.SlotHandle).GetValue(); SortedCandidateSlots.Emplace(QueryResult, UE_REAL_TO_FLOAT_CLAMPED_MAX(FVector::DistSquared(SearchOrigin, SlotLocation))); #if WITH_MASSGAMEPLAY_DEBUG if (bDisplayDebug) { constexpr uint16 DebugRadius = 10; UE_VLOG_LOCATION(&SmartObjectSubsystem, LogSmartObject, Display, SlotLocation, DebugRadius, DebugColor, TEXT("%s"), *LexToString(QueryResult.SmartObjectHandle)); UE_VLOG_SEGMENT(&SmartObjectSubsystem, LogSmartObject, Display, SearchOrigin, SlotLocation, DebugColor, TEXT("")); } #endif // WITH_MASSGAMEPLAY_DEBUG } SortedCandidateSlots.Sort([](const FSmartObjectCandidateSlot& First, const FSmartObjectCandidateSlot& Second){ return First.Cost < Second.Cost; }); Result.Candidates.NumSlots = IntCastChecked<uint8>(FMath::Min(FMassSmartObjectCandidateSlots::MaxNumCandidates, (uint32)SortedCandidateSlots.Num())); for (int ResultIndex = 0; ResultIndex < Result.Candidates.NumSlots; ResultIndex++) { Result.Candidates.Slots[ResultIndex] = SortedCandidateSlots[ResultIndex]; } } })
181 Объявляет — const FZoneGraphTag SmartObjectTag = GetDefault<UMassSmartObjectSettings>()->SmartObjectTag;
182 Объявляет — USmartObjectZoneAnnotations* Annotations = Cast<USmartObjectZoneAnnotations>(AnnotationSubsystem.GetFirstAnnotationForTag(SmartObjectTag));
184 Вызывает LaneRequestQuery.ForEachEntityChunk(ExecutionContext, [&AnnotationSubsystem, Annotations, &Filter, SmartObjectTag, &EntitiesToSignal, &BeginRequestProcessing, &EndRequestProcessing](FMassExecutionContext& Context) { #if WITH_MASSGAMEPLAY_DEBUG const UZoneGraphSubsystem& ZoneGraphSubsystem = Context.GetSubsystemChecked<UZoneGraphSubsystem>(); #endif // WITH_MASSGAMEPLAY_DEBUG const USmartObjectSubsystem& SmartObjectSubsystem = Context.GetSubsystemChecked<USmartObjectSubsystem>(); const int32 NumEntities = Context.GetNumEntities(); EntitiesToSignal.Reserve(EntitiesToSignal.Num() + NumEntities); TConstArrayView<FMassSmartObjectLaneLocationRequestFragment> RequestList = Context.GetFragmentView<FMassSmartObjectLaneLocationRequestFragment>(); TArrayView<FMassSmartObjectRequestResultFragment> ResultList = Context.GetMutableFragmentView<FMassSmartObjectRequestResultFragment>(); const TConstArrayView<UE::Mass::SmartObject::FMRUSlotsFragment> MRUSlotsList = Context.GetFragmentView<UE::Mass::SmartObject::FMRUSlotsFragment>(); // Cache latest used data since request are most of the time on the same zone graph FZoneGraphDataHandle LastUsedDataHandle; const FSmartObjectAnnotationData* GraphData = nullptr; for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FMassSmartObjectLaneLocationRequestFragment& RequestFragment = RequestList[EntityIt]; FMassSmartObjectRequestResultFragment& Result = ResultList[EntityIt]; EntitiesToSignal.Add(RequestFragment.RequestingEntity); const FZoneGraphCompactLaneLocation RequestLocation = RequestFragment.CompactLaneLocation; const FZoneGraphLaneHandle RequestLaneHandle = RequestLocation.LaneHandle; const FMassEntityHandle Entity = Context.GetEntity(EntityIt); bool bDisplayDebug = false; #if WITH_MASSGAMEPLAY_DEBUG FColor DebugColor(FColor::White); bDisplayDebug = UE::Mass::Debug::IsDebuggingEntity(Entity, &DebugColor); #endif // WITH_MASSGAMEPLAY_DEBUG BeginRequestProcessing(Entity, Context, Result); ON_SCOPE_EXIT{ EndRequestProcessing(&SmartObjectSubsystem, Entity, Result); }; if (!ensureMsgf(RequestLaneHandle.IsValid(), TEXT("Requesting smart objects using an invalid handle"))) { continue; } if (Annotations == nullptr) { UE_VLOG(&SmartObjectSubsystem, LogSmartObject, Warning, TEXT("%d lane location based requests failed since SmartObject annotations are not available"), NumEntities); return; } // Fetch smart object data associated to the current graph if different than last used one if (LastUsedDataHandle != RequestLaneHandle.DataHandle) { LastUsedDataHandle = RequestLaneHandle.DataHandle; GraphData = Annotations->GetAnnotationData(RequestLaneHandle.DataHandle); } if (GraphData == nullptr) { continue; } // Fetch current annotations for the specified lane and look for the smart object tag const FZoneGraphTagMask LaneMask = AnnotationSubsystem.GetAnnotationTags(RequestLaneHandle); if (!LaneMask.Contains(SmartObjectTag)) { continue; } const FSmartObjectLaneLocationIndices* SmartObjectList = GraphData->LaneToLaneLocationIndicesLookup.Find(RequestLaneHandle.Index); if (SmartObjectList == nullptr || !ensureMsgf(SmartObjectList->SmartObjectLaneLocationIndices.Num() > 0, TEXT("Lookup table should only contains lanes with one or more associated object(s)."))) { continue; } Filter.UserTags = RequestFragment.UserTags; Filter.ActivityRequirements = RequestFragment.ActivityRequirements; for (const int32 Index : SmartObjectList->SmartObjectLaneLocationIndices) { // Find entry point using FindChecked since all smart objects added to LaneToSmartObjects lookup table // were also added to the entry point lookup table check(GraphData->SmartObjectLaneLocations.IsValidIndex(Index)); const FSmartObjectLaneLocation& EntryPoint = GraphData->SmartObjectLaneLocations[Index]; const FSmartObjectHandle Handle = EntryPoint.ObjectHandle; float Cost = 0.f; if (ensureMsgf(EntryPoint.LaneIndex == RequestLocation.LaneHandle.Index, TEXT("Must be on same lane to be able to use distance along lane."))) { // Only consider object ahead const float DistAhead = EntryPoint.DistanceAlongLane - RequestLocation.DistanceAlongLane; if (DistAhead < 0) { continue; } Cost = DistAhead; } // Make sure that we can use a slot in that object (availability with supported definitions, etc.) TArray<FSmartObjectSlotHandle> SlotHandles; SmartObjectSubsystem.FindSlots(Handle, Filter, SlotHandles, FConstStructView::Make(FSmartObjectMassEntityUserData(Entity))); if (SlotHandles.IsEmpty()) { continue; } // Gather MRU slots to ignore if the settings are set to use them TArray<FSmartObjectSlotHandle> SlotsToIgnore; if (MRUSlotsList.Num() > 0) { MRUSlotsList[EntityIt].Slots.AppendTo(SlotsToIgnore); } for (FSmartObjectSlotHandle SlotHandle : SlotHandles) { if (SlotsToIgnore.Contains(SlotHandle)) { continue; } Result.Candidates.Slots[Result.Candidates.NumSlots++] = FSmartObjectCandidateSlot(FSmartObjectRequestResult(Handle, SlotHandle), Cost); #if WITH_MASSGAMEPLAY_DEBUG if (bDisplayDebug) { FZoneGraphLaneLocation RequestLaneLocation, EntryPointLaneLocation; ZoneGraphSubsystem.CalculateLocationAlongLane(RequestLaneHandle, RequestLocation.DistanceAlongLane, RequestLaneLocation); ZoneGraphSubsystem.CalculateLocationAlongLane(RequestLaneHandle, EntryPoint.DistanceAlongLane, EntryPointLaneLocation); constexpr uint16 DebugRadius = 10; FVector SlotLocation = SmartObjectSubsystem.GetSlotLocation(SlotHandle).Get(EntryPointLaneLocation.Position); UE_VLOG_LOCATION(&SmartObjectSubsystem, LogSmartObject, Display, SlotLocation, DebugRadius, DebugColor, TEXT("%s"), *LexToString(SlotHandle)); UE_VLOG_SEGMENT(&SmartObjectSubsystem, LogSmartObject, Display, SlotLocation, EntryPointLaneLocation.Position, DebugColor, TEXT("")); UE_VLOG_SEGMENT(&SmartObjectSubsystem, LogSmartObject, Display, RequestLaneLocation.Position, EntryPointLaneLocation.Position, DebugColor, TEXT("")); } #endif // WITH_MASSGAMEPLAY_DEBUG if (Result.Candidates.NumSlots == FMassSmartObjectCandidateSlots::MaxNumCandidates) { break; } } if (Result.Candidates.NumSlots == FMassSmartObjectCandidateSlots::MaxNumCandidates) { break; } } } })
336 Если (EntitiesToSignal.Num())
338   Вызывает SignalSubsystem.SignalEntities(UE::Mass::Signals::SmartObjectCandidatesReady, EntitiesToSignal)
```

<a id="sym-665699"></a>

## UMassSmartObjectCandidatesFinderProcessor::Execute::__anon345c907d0102

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectProcessor.cpp, строка 73 · function

```
UMassSmartObjectCandidatesFinderProcessor::Execute::__anon345c907d0102(const FMassEntityHandle Entity, FMassExecutionContext& Context, FMassSmartObjectRequestResultFragment& Result)
```

Лямбда AST · строки 73–76

```
72 Захват лямбды — []
74 Вызывает Context.Defer().AddTag<FMassSmartObjectCompletedRequestTag>(Entity)
75 Записывает в Result.Candidates.NumSlots значение 0
```

<a id="sym-665700"></a>

## UMassSmartObjectCandidatesFinderProcessor::Execute::__anon345c907d0202

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectProcessor.cpp, строка 79 · function

```
UMassSmartObjectCandidatesFinderProcessor::Execute::__anon345c907d0202(const UObject* LogOwner, const FMassEntityHandle Entity, FMassSmartObjectRequestResultFragment& Result)
```

Лямбда AST · строки 79–90

```
78 Захват лямбды — []
80 Если (Result.Candidates.NumSlots > 0)
82   Объявляет — TArrayView<FSmartObjectCandidateSlot> View = MakeArrayView(Result.Candidates.Slots.GetData(), Result.Candidates.NumSlots);
83   Вызывает Algo::Sort(View, [](const FSmartObjectCandidateSlot& LHS, const FSmartObjectCandidateSlot& RHS) { return LHS.Cost < RHS.Cost; })
85 Записывает в Result.bProcessed значение true
87 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
88   Вызывает UE_VLOG(LogOwner, LogSmartObject, VeryVerbose, TEXT("[%s] search completed: found %d"), *Entity.DebugGetDescription(), Result.Candidates.NumSlots)
```

<a id="sym-665701"></a>

## UMassSmartObjectCandidatesFinderProcessor::Execute::__anon345c907d0202::__anon345c907d0302

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectProcessor.cpp, строка 83 · function

```
UMassSmartObjectCandidatesFinderProcessor::Execute::__anon345c907d0202::__anon345c907d0302(const FSmartObjectCandidateSlot& LHS, const FSmartObjectCandidateSlot& RHS)
```

Лямбда AST · строки 83–83

```
83 Захват лямбды — []
83 Возвращает LHS.Cost < RHS.Cost
```

<a id="sym-665702"></a>

## UMassSmartObjectCandidatesFinderProcessor::Execute::__anon345c907d0402

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectProcessor.cpp, строка 94 · function

```
UMassSmartObjectCandidatesFinderProcessor::Execute::__anon345c907d0402(FMassExecutionContext& Context)
```

Лямбда AST с фрагментами · строки 94–178

```
93 Захват лямбды — [this, &Filter, &EntitiesToSignal, &BeginRequestProcessing, &EndRequestProcessing]
95 Объявляет — const USmartObjectSubsystem& SmartObjectSubsystem = Context.GetSubsystemChecked<USmartObjectSubsystem>();
97 Объявляет — const int32 NumEntities = Context.GetNumEntities();
98 Вызывает EntitiesToSignal.Reserve(EntitiesToSignal.Num() + NumEntities)
100 Объявляет — const TConstArrayView<FMassSmartObjectWorldLocationRequestFragment> RequestList = Context.GetFragmentView<FMassSmartObjectWorldLocationRequestFragment>();
101 Объявляет — const TConstArrayView<UE::Mass::SmartObject::FMRUSlotsFragment> MRUSlotsList = Context.GetFragmentView<UE::Mass::SmartObject::FMRUSlotsFragment>();
102 Объявляет — const TArrayView<FMassSmartObjectRequestResultFragment> ResultList = Context.GetMutableFragmentView<FMassSmartObjectRequestResultFragment>();
104 Объявляет — TArray<FSmartObjectRequestResult> QueryResults;
105 Объявляет — TArray<FSmartObjectCandidateSlot> SortedCandidateSlots;
107 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
109   Объявляет — const FMassSmartObjectWorldLocationRequestFragment& RequestFragment = RequestList[EntityIt];
110   Объявляет — FMassSmartObjectRequestResultFragment& Result = ResultList[EntityIt];
112   Вызывает EntitiesToSignal.Add(RequestFragment.RequestingEntity)
114   Объявляет — const FVector& SearchOrigin = RequestFragment.SearchOrigin;
115   Объявляет — const FBox& SearchBounds = FBox::BuildAABB(SearchOrigin, FVector(SearchExtents));
117   Объявляет — const FMassEntityHandle Entity = Context.GetEntity(EntityIt);
118   Объявляет — bool bDisplayDebug = false;
119   Объявляет — FColor DebugColor(FColor::White);
121   Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
122     Записывает в bDisplayDebug значение UE::Mass::Debug::IsDebuggingEntity(Entity, &DebugColor)
125   Вызывает BeginRequestProcessing(Entity, Context, Result)
126   Операция — ON_SCOPE_EXIT{ EndRequestProcessing(&SmartObjectSubsystem, Entity, Result); }
128   Записывает в Filter.UserTags значение RequestFragment.UserTags
129   Записывает в Filter.ActivityRequirements значение RequestFragment.ActivityRequirements
131   Вызывает QueryResults.Reset()
132   Вызывает SmartObjectSubsystem.FindSmartObjects(FSmartObjectRequest(SearchBounds, Filter), QueryResults)
134   Вызывает SortedCandidateSlots.Reset(QueryResults.Num())
137   Объявляет — TArray<FSmartObjectSlotHandle> SlotsToIgnore;
138   Если (MRUSlotsList.Num() > 0)
140     Вызывает MRUSlotsList[EntityIt].Slots.AppendTo(SlotsToIgnore)
142     Объявляет — const UE::Mass::SmartObject::FMRUSlots& Slots = MRUSlotsList[EntityIt].Slots;
143     Вызывает SlotsToIgnore.Reserve(Slots.NumSlots)
145     Цикл — for (int32 SlotIndex = Slots.NumSlots - 1; SlotIndex >= 0; SlotIndex--)
147       Вызывает SlotsToIgnore.Push(Slots.Slots[SlotIndex].Slot)
151   Перебор — for (const FSmartObjectRequestResult& QueryResult : QueryResults)
153     Если (SlotsToIgnore.Contains(QueryResult.SlotHandle))
155       Переходит к следующей итерации — continue;
158     Объявляет — const FVector SlotLocation = SmartObjectSubsystem.GetSlotLocation(QueryResult.SlotHandle).GetValue();
159     Вызывает SortedCandidateSlots.Emplace(QueryResult, UE_REAL_TO_FLOAT_CLAMPED_MAX(FVector::DistSquared(SearchOrigin, SlotLocation)))
161     Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
162       Если (bDisplayDebug)
164         Объявляет — constexpr uint16 DebugRadius = 10;
165         Вызывает UE_VLOG_LOCATION(&SmartObjectSubsystem, LogSmartObject, Display, SlotLocation, DebugRadius, DebugColor, TEXT("%s"), *LexToString(QueryResult.SmartObjectHandle))
166         Вызывает UE_VLOG_SEGMENT(&SmartObjectSubsystem, LogSmartObject, Display, SearchOrigin, SlotLocation, DebugColor, TEXT(""))
170   Вызывает SortedCandidateSlots.Sort([](const FSmartObjectCandidateSlot& First, const FSmartObjectCandidateSlot& Second){ return First.Cost < Second.Cost; })
172   Записывает в Result.Candidates.NumSlots значение IntCastChecked<uint8>(FMath::Min(FMassSmartObjectCandidateSlots::MaxNumCandidates, (uint32)SortedCandidateSlots.Num()))
173   Цикл — for (int ResultIndex = 0; ResultIndex < Result.Candidates.NumSlots; ResultIndex++)
175     Записывает в Result.Candidates.Slots[ResultIndex] значение SortedCandidateSlots[ResultIndex]
```

<a id="sym-665703"></a>

## UMassSmartObjectCandidatesFinderProcessor::Execute::__anon345c907d0402::__anon345c907d0502

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectProcessor.cpp, строка 170 · function

```
UMassSmartObjectCandidatesFinderProcessor::Execute::__anon345c907d0402::__anon345c907d0502(const FSmartObjectCandidateSlot& First, const FSmartObjectCandidateSlot& Second)
```

Лямбда AST · строки 170–170

```
170 Захват лямбды — []
170 Возвращает First.Cost < Second.Cost
```

<a id="sym-665704"></a>

## UMassSmartObjectCandidatesFinderProcessor::Execute::__anon345c907d0602

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectProcessor.cpp, строка 186 · function

```
UMassSmartObjectCandidatesFinderProcessor::Execute::__anon345c907d0602(FMassExecutionContext& Context)
```

Лямбда AST с фрагментами · строки 186–333

```
185 Захват лямбды — [&AnnotationSubsystem, Annotations, &Filter, SmartObjectTag, &EntitiesToSignal, &BeginRequestProcessing, &EndRequestProcessing]
187 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
188   Объявляет — const UZoneGraphSubsystem& ZoneGraphSubsystem = Context.GetSubsystemChecked<UZoneGraphSubsystem>();
190 Объявляет — const USmartObjectSubsystem& SmartObjectSubsystem = Context.GetSubsystemChecked<USmartObjectSubsystem>();
192 Объявляет — const int32 NumEntities = Context.GetNumEntities();
193 Вызывает EntitiesToSignal.Reserve(EntitiesToSignal.Num() + NumEntities)
195 Объявляет — TConstArrayView<FMassSmartObjectLaneLocationRequestFragment> RequestList = Context.GetFragmentView<FMassSmartObjectLaneLocationRequestFragment>();
196 Объявляет — TArrayView<FMassSmartObjectRequestResultFragment> ResultList = Context.GetMutableFragmentView<FMassSmartObjectRequestResultFragment>();
197 Объявляет — const TConstArrayView<UE::Mass::SmartObject::FMRUSlotsFragment> MRUSlotsList = Context.GetFragmentView<UE::Mass::SmartObject::FMRUSlotsFragment>();
200 Объявляет — FZoneGraphDataHandle LastUsedDataHandle;
201 Объявляет — const FSmartObjectAnnotationData* GraphData = nullptr;
203 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
205   Объявляет — const FMassSmartObjectLaneLocationRequestFragment& RequestFragment = RequestList[EntityIt];
206   Объявляет — FMassSmartObjectRequestResultFragment& Result = ResultList[EntityIt];
208   Вызывает EntitiesToSignal.Add(RequestFragment.RequestingEntity)
210   Объявляет — const FZoneGraphCompactLaneLocation RequestLocation = RequestFragment.CompactLaneLocation;
211   Объявляет — const FZoneGraphLaneHandle RequestLaneHandle = RequestLocation.LaneHandle;
213   Объявляет — const FMassEntityHandle Entity = Context.GetEntity(EntityIt);
214   Объявляет — bool bDisplayDebug = false;
215   Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
216     Объявляет — FColor DebugColor(FColor::White);
217     Записывает в bDisplayDebug значение UE::Mass::Debug::IsDebuggingEntity(Entity, &DebugColor)
220   Вызывает BeginRequestProcessing(Entity, Context, Result)
221   Операция — ON_SCOPE_EXIT{ EndRequestProcessing(&SmartObjectSubsystem, Entity, Result); }
223   Если (!ensureMsgf(RequestLaneHandle.IsValid(), TEXT("Requesting smart objects using an invalid handle")))
225     Переходит к следующей итерации — continue;
228   Если (Annotations == nullptr)
230     Вызывает UE_VLOG(&SmartObjectSubsystem, LogSmartObject, Warning, TEXT("%d lane location based requests failed since SmartObject annotations are not available"), NumEntities)
231     Завершает вызов без значения
235   Если (LastUsedDataHandle != RequestLaneHandle.DataHandle)
237     Записывает в LastUsedDataHandle значение RequestLaneHandle.DataHandle
238     Записывает в GraphData значение Annotations->GetAnnotationData(RequestLaneHandle.DataHandle)
241   Если (GraphData == nullptr)
243     Переходит к следующей итерации — continue;
247   Объявляет — const FZoneGraphTagMask LaneMask = AnnotationSubsystem.GetAnnotationTags(RequestLaneHandle);
248   Если (!LaneMask.Contains(SmartObjectTag))
250     Переходит к следующей итерации — continue;
253   Объявляет — const FSmartObjectLaneLocationIndices* SmartObjectList = GraphData->LaneToLaneLocationIndicesLookup.Find(RequestLaneHandle.Index);
254   Если (SmartObjectList == nullptr || !ensureMsgf(SmartObjectList->SmartObjectLaneLocationIndices.Num() > 0, TEXT("Lookup table should only contains lanes with one or more associated object(s).")))
256     Переходит к следующей итерации — continue;
259   Записывает в Filter.UserTags значение RequestFragment.UserTags
260   Записывает в Filter.ActivityRequirements значение RequestFragment.ActivityRequirements
262   Перебор — for (const int32 Index : SmartObjectList->SmartObjectLaneLocationIndices)
266     Вызывает check(GraphData->SmartObjectLaneLocations.IsValidIndex(Index))
267     Объявляет — const FSmartObjectLaneLocation& EntryPoint = GraphData->SmartObjectLaneLocations[Index];
268     Объявляет — const FSmartObjectHandle Handle = EntryPoint.ObjectHandle;
270     Объявляет — float Cost = 0.f;
271     Если (ensureMsgf(EntryPoint.LaneIndex == RequestLocation.LaneHandle.Index, TEXT("Must be on same lane to be able to use distance along lane.")))
274       Объявляет — const float DistAhead = EntryPoint.DistanceAlongLane - RequestLocation.DistanceAlongLane;
275       Если (DistAhead < 0)
277         Переходит к следующей итерации — continue;
279       Записывает в Cost значение DistAhead
283     Объявляет — TArray<FSmartObjectSlotHandle> SlotHandles;
284     Вызывает SmartObjectSubsystem.FindSlots(Handle, Filter, SlotHandles, FConstStructView::Make(FSmartObjectMassEntityUserData(Entity)))
286     Если (SlotHandles.IsEmpty())
288       Переходит к следующей итерации — continue;
292     Объявляет — TArray<FSmartObjectSlotHandle> SlotsToIgnore;
293     Если (MRUSlotsList.Num() > 0)
295       Вызывает MRUSlotsList[EntityIt].Slots.AppendTo(SlotsToIgnore)
298     Перебор — for (FSmartObjectSlotHandle SlotHandle : SlotHandles)
300       Если (SlotsToIgnore.Contains(SlotHandle))
302         Переходит к следующей итерации — continue;
305       Записывает в Result.Candidates.Slots[Result.Candidates.NumSlots++] значение FSmartObjectCandidateSlot(FSmartObjectRequestResult(Handle, SlotHandle), Cost)
307       Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
308         Если (bDisplayDebug)
310           Объявляет — FZoneGraphLaneLocation RequestLaneLocation, EntryPointLaneLocation;
311           Вызывает ZoneGraphSubsystem.CalculateLocationAlongLane(RequestLaneHandle, RequestLocation.DistanceAlongLane, RequestLaneLocation)
312           Вызывает ZoneGraphSubsystem.CalculateLocationAlongLane(RequestLaneHandle, EntryPoint.DistanceAlongLane, EntryPointLaneLocation)
314           Объявляет — constexpr uint16 DebugRadius = 10;
315           Объявляет — FVector SlotLocation = SmartObjectSubsystem.GetSlotLocation(SlotHandle).Get(EntryPointLaneLocation.Position);
316           Вызывает UE_VLOG_LOCATION(&SmartObjectSubsystem, LogSmartObject, Display, SlotLocation, DebugRadius, DebugColor, TEXT("%s"), *LexToString(SlotHandle))
317           Вызывает UE_VLOG_SEGMENT(&SmartObjectSubsystem, LogSmartObject, Display, SlotLocation, EntryPointLaneLocation.Position, DebugColor, TEXT(""))
318           Вызывает UE_VLOG_SEGMENT(&SmartObjectSubsystem, LogSmartObject, Display, RequestLaneLocation.Position, EntryPointLaneLocation.Position, DebugColor, TEXT(""))
321       Если (Result.Candidates.NumSlots == FMassSmartObjectCandidateSlots::MaxNumCandidates)
323         Выходит из ближайшего цикла или switch — break;
327     Если (Result.Candidates.NumSlots == FMassSmartObjectCandidateSlots::MaxNumCandidates)
329       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-665705"></a>

## UMassSmartObjectTimedBehaviorProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectProcessor.cpp, строка 345 · function

```
void UMassSmartObjectTimedBehaviorProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 345–352

```
347 Вызывает EntityQuery.AddRequirement<FMassSmartObjectUserFragment>(EMassFragmentAccess::ReadWrite)
348 Вызывает EntityQuery.AddRequirement<FMassSmartObjectTimedBehaviorFragment>(EMassFragmentAccess::ReadWrite)
349 Вызывает EntityQuery.AddSubsystemRequirement<USmartObjectSubsystem>(EMassFragmentAccess::ReadOnly)
351 Вызывает ProcessorRequirements.AddSubsystemRequirement<UMassSignalSubsystem>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-665706"></a>

## UMassSmartObjectTimedBehaviorProcessor::UMassSmartObjectTimedBehaviorProcessor

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectProcessor.cpp, строка 354 · function

```
UMassSmartObjectTimedBehaviorProcessor::UMassSmartObjectTimedBehaviorProcessor()
```

AST · строки 354–358

```
355 Инициализирует — : EntityQuery(*this)
357 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::SyncWorldToMass
```

<a id="sym-665707"></a>

## UMassSmartObjectTimedBehaviorProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectProcessor.cpp, строка 360 · function

```
void UMassSmartObjectTimedBehaviorProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 360–419

```
362 Объявляет — TArray<FMassEntityHandle> ToRelease;
364 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UMassProcessor_SmartObjectTestBehavior_Run)
366 Вызывает EntityQuery.ForEachEntityChunk(Context, [this, &ToRelease](FMassExecutionContext& Context) { const USmartObjectSubsystem& SmartObjectSubsystem = Context.GetSubsystemChecked<USmartObjectSubsystem>(); const TArrayView<FMassSmartObjectUserFragment> UserList = Context.GetMutableFragmentView<FMassSmartObjectUserFragment>(); const TArrayView<FMassSmartObjectTimedBehaviorFragment> TimedBehaviorFragments = Context.GetMutableFragmentView<FMassSmartObjectTimedBehaviorFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassSmartObjectUserFragment& SOUser = UserList[EntityIt]; FMassSmartObjectTimedBehaviorFragment& TimedBehaviorFragment = TimedBehaviorFragments[EntityIt]; ensureMsgf(SOUser.InteractionStatus == EMassSmartObjectInteractionStatus::InProgress, TEXT("TimedBehavior fragment should only be present for in-progress interactions: %s"), *Context.GetEntity(EntityIt).DebugGetDescription()); const float DT = Context.GetDeltaTimeSeconds(); float& UseTime = TimedBehaviorFragment.UseTime; UseTime = FMath::Max(UseTime - DT, 0.0f); const bool bMustRelease = UseTime <= 0.f; #if WITH_MASSGAMEPLAY_DEBUG const FMassEntityHandle Entity = Context.GetEntity(EntityIt); FColor DebugColor(FColor::White); const bool bIsDebuggingEntity = UE::Mass::Debug::IsDebuggingEntity(Entity, &DebugColor); if (bIsDebuggingEntity) { UE_CVLOG(bMustRelease, &SmartObjectSubsystem, LogSmartObject, Log, TEXT("[%s] stops using [%s]"), *Entity.DebugGetDescription(), *LexToString(SOUser.InteractionHandle)); UE_CVLOG(!bMustRelease, &SmartObjectSubsystem, LogSmartObject, VeryVerbose, TEXT("[%s] using [%s]. Time left: %.1f"), *Entity.DebugGetDescription(), *LexToString(SOUser.InteractionHandle), UseTime); const TOptional<FTransform> Transform = SmartObjectSubsystem.GetSlotTransform(SOUser.InteractionHandle); if (Transform.IsSet()) { constexpr float Radius = 40.f; const FVector HalfHeightOffset(0.f, 0.f, 100.f); const FVector Pos = Transform.GetValue().GetLocation(); const FVector Dir = Transform.GetValue().GetRotation().GetForwardVector(); UE_VLOG_CYLINDER(&SmartObjectSubsystem, LogSmartObject, Display, Pos - HalfHeightOffset, Pos + HalfHeightOffset, Radius, DebugColor, TEXT("")); UE_VLOG_ARROW(&SmartObjectSubsystem, LogSmartObject, Display, Pos, Pos + Dir * 2.0f * Radius, DebugColor, TEXT("")); } } #endif // WITH_MASSGAMEPLAY_DEBUG if (bMustRelease) { SOUser.InteractionStatus = EMassSmartObjectInteractionStatus::BehaviorCompleted; ToRelease.Add(Context.GetEntity(EntityIt)); } } })
414 Если (ToRelease.Num())
416   Объявляет — UMassSignalSubsystem& SignalSubsystem = Context.GetMutableSubsystemChecked<UMassSignalSubsystem>();
417   Вызывает SignalSubsystem.SignalEntities(UE::Mass::Signals::SmartObjectInteractionDone, ToRelease)
```

<a id="sym-665708"></a>

## UMassSmartObjectTimedBehaviorProcessor::Execute::__anon345c907d0702

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectProcessor.cpp, строка 367 · function

```
UMassSmartObjectTimedBehaviorProcessor::Execute::__anon345c907d0702(FMassExecutionContext& Context)
```

Лямбда AST · строки 367–412

```
366 Захват лямбды — [this, &ToRelease]
368 Объявляет — const USmartObjectSubsystem& SmartObjectSubsystem = Context.GetSubsystemChecked<USmartObjectSubsystem>();
370 Объявляет — const TArrayView<FMassSmartObjectUserFragment> UserList = Context.GetMutableFragmentView<FMassSmartObjectUserFragment>();
371 Объявляет — const TArrayView<FMassSmartObjectTimedBehaviorFragment> TimedBehaviorFragments = Context.GetMutableFragmentView<FMassSmartObjectTimedBehaviorFragment>();
373 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
375   Объявляет — FMassSmartObjectUserFragment& SOUser = UserList[EntityIt];
376   Объявляет — FMassSmartObjectTimedBehaviorFragment& TimedBehaviorFragment = TimedBehaviorFragments[EntityIt];
377   Вызывает ensureMsgf(SOUser.InteractionStatus == EMassSmartObjectInteractionStatus::InProgress, TEXT("TimedBehavior fragment should only be present for in-progress interactions: %s"), *Context.GetEntity(EntityIt).DebugGetDescription())
379   Объявляет — const float DT = Context.GetDeltaTimeSeconds();
380   Объявляет — float& UseTime = TimedBehaviorFragment.UseTime;
381   Записывает в UseTime значение FMath::Max(UseTime - DT, 0.0f)
382   Объявляет — const bool bMustRelease = UseTime <= 0.f;
384   Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
385     Объявляет — const FMassEntityHandle Entity = Context.GetEntity(EntityIt);
386     Объявляет — FColor DebugColor(FColor::White);
387     Объявляет — const bool bIsDebuggingEntity = UE::Mass::Debug::IsDebuggingEntity(Entity, &DebugColor);
388     Если (bIsDebuggingEntity)
390       Вызывает UE_CVLOG(bMustRelease, &SmartObjectSubsystem, LogSmartObject, Log, TEXT("[%s] stops using [%s]"), *Entity.DebugGetDescription(), *LexToString(SOUser.InteractionHandle))
391       Вызывает UE_CVLOG(!bMustRelease, &SmartObjectSubsystem, LogSmartObject, VeryVerbose, TEXT("[%s] using [%s]. Time left: %.1f"), *Entity.DebugGetDescription(), *LexToString(SOUser.InteractionHandle), UseTime)
393       Объявляет — const TOptional<FTransform> Transform = SmartObjectSubsystem.GetSlotTransform(SOUser.InteractionHandle);
394       Если (Transform.IsSet())
396         Объявляет — constexpr float Radius = 40.f;
397         Объявляет — const FVector HalfHeightOffset(0.f, 0.f, 100.f);
398         Объявляет — const FVector Pos = Transform.GetValue().GetLocation();
399         Объявляет — const FVector Dir = Transform.GetValue().GetRotation().GetForwardVector();
400         Вызывает UE_VLOG_CYLINDER(&SmartObjectSubsystem, LogSmartObject, Display, Pos - HalfHeightOffset, Pos + HalfHeightOffset, Radius, DebugColor, TEXT(""))
401         Вызывает UE_VLOG_ARROW(&SmartObjectSubsystem, LogSmartObject, Display, Pos, Pos + Dir * 2.0f * Radius, DebugColor, TEXT(""))
406   Если (bMustRelease)
408     Записывает в SOUser.InteractionStatus значение EMassSmartObjectInteractionStatus::BehaviorCompleted
409     Вызывает ToRelease.Add(Context.GetEntity(EntityIt))
```

<a id="sym-665709"></a>

## UMassSmartObjectUserFragmentDeinitializer::UMassSmartObjectUserFragmentDeinitializer

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectProcessor.cpp, строка 425 · function

```
UMassSmartObjectUserFragmentDeinitializer::UMassSmartObjectUserFragmentDeinitializer()
```

AST · строки 425–431

```
426 Инициализирует — : EntityQuery(*this)
428 Вызывает ObservedTypes.Add(FMassSmartObjectUserFragment::StaticStruct())
429 Записывает в ObservedOperations значение EMassObservedOperationFlags::Remove
430 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
```

<a id="sym-665710"></a>

## UMassSmartObjectUserFragmentDeinitializer::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectProcessor.cpp, строка 433 · function

```
void UMassSmartObjectUserFragmentDeinitializer::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 433–437

```
435 Вызывает EntityQuery.AddRequirement<FMassSmartObjectUserFragment>(EMassFragmentAccess::ReadWrite)
436 Вызывает EntityQuery.AddSubsystemRequirement<USmartObjectSubsystem>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-665711"></a>

## UMassSmartObjectUserFragmentDeinitializer::Execute

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectProcessor.cpp, строка 439 · function

```
void UMassSmartObjectUserFragmentDeinitializer::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 439–451

```
441 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { USmartObjectSubsystem& SmartObjectSubsystem = Context.GetMutableSubsystemChecked<USmartObjectSubsystem>(); const TArrayView<FMassSmartObjectUserFragment> SmartObjectUserFragments = Context.GetMutableFragmentView<FMassSmartObjectUserFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { SmartObjectSubsystem.UnregisterSlotInvalidationCallback(SmartObjectUserFragments[EntityIt].InteractionHandle); } })
```

<a id="sym-665712"></a>

## UMassSmartObjectUserFragmentDeinitializer::Execute::__anon345c907d0802

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectProcessor.cpp, строка 442 · function

```
UMassSmartObjectUserFragmentDeinitializer::Execute::__anon345c907d0802(FMassExecutionContext& Context)
```

Лямбда AST · строки 442–450

```
441 Захват лямбды — [this]
443 Объявляет — USmartObjectSubsystem& SmartObjectSubsystem = Context.GetMutableSubsystemChecked<USmartObjectSubsystem>();
444 Объявляет — const TArrayView<FMassSmartObjectUserFragment> SmartObjectUserFragments = Context.GetMutableFragmentView<FMassSmartObjectUserFragment>();
446 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
448   Вызывает SmartObjectSubsystem.UnregisterSlotInvalidationCallback(SmartObjectUserFragments[EntityIt].InteractionHandle)
```

<a id="sym-665713"></a>

## UE::Mass::SmartObject::UMRUSlotsProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectProcessor.cpp, строка 459 · function

```
void UE::Mass::SmartObject::UMRUSlotsProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 459–463

```
461 Вызывает EntityQuery.AddRequirement<FMassSmartObjectUserFragment>(EMassFragmentAccess::ReadOnly)
462 Вызывает EntityQuery.AddRequirement<FMRUSlotsFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-665714"></a>

## UE::Mass::SmartObject::UMRUSlotsProcessor::UMRUSlotsProcessor

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectProcessor.cpp, строка 465 · function

```
UE::Mass::SmartObject::UMRUSlotsProcessor::UMRUSlotsProcessor()
```

AST · строки 465–469

```
466 Инициализирует — : EntityQuery(*this)
468 Записывает в ExecutionOrder.ExecuteInGroup значение ProcessorGroupNames::SyncWorldToMass
```

<a id="sym-665715"></a>

## UE::Mass::SmartObject::UMRUSlotsProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectProcessor.cpp, строка 471 · function

```
void UE::Mass::SmartObject::UMRUSlotsProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 471–504

```
473 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UMassProcessor_SmartObjecMRUSlots)
475 Объявляет — const UMassSmartObjectSettings* Settings = GetDefault<UMassSmartObjectSettings>();
476 Если (Settings && Settings->bUseCooldownForMRUSlots == false)
478   Завершает вызов без значения
481 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const float DT = Context.GetDeltaTimeSeconds(); const TArrayView<FMRUSlotsFragment> MRUsList = Context.GetMutableFragmentView<FMRUSlotsFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMRUSlotsFragment& MRUs = MRUsList[EntityIt]; FMRUSlots UpdatedSlots; for (int32 Index = MRUs.Slots.NumSlots - 1; Index >= 0; Index--) { float& Time = MRUs.Slots.Slots[Index].RemainingTime; Time = FMath::Max(Time - DT, 0.0f); if (Time > 0.f) { UpdatedSlots.Slots[UpdatedSlots.NumSlots] = MRUs.Slots.Slots[Index]; UpdatedSlots.NumSlots++; } } MRUs.Slots = MoveTemp(UpdatedSlots); } })
```

<a id="sym-665716"></a>

## UE::Mass::SmartObject::UMRUSlotsProcessor::Execute::__anon345c907d0902

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectProcessor.cpp, строка 482 · function

```
UE::Mass::SmartObject::UMRUSlotsProcessor::Execute::__anon345c907d0902(FMassExecutionContext& Context)
```

Лямбда AST · строки 482–503

```
481 Захват лямбды — [this]
483 Объявляет — const float DT = Context.GetDeltaTimeSeconds();
484 Объявляет — const TArrayView<FMRUSlotsFragment> MRUsList = Context.GetMutableFragmentView<FMRUSlotsFragment>();
486 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
488   Объявляет — FMRUSlotsFragment& MRUs = MRUsList[EntityIt];
489   Объявляет — FMRUSlots UpdatedSlots;
490   Цикл — for (int32 Index = MRUs.Slots.NumSlots - 1; Index >= 0; Index--)
492     Объявляет — float& Time = MRUs.Slots.Slots[Index].RemainingTime;
493     Записывает в Time значение FMath::Max(Time - DT, 0.0f)
494     Если (Time > 0.f)
496       Записывает в UpdatedSlots.Slots[UpdatedSlots.NumSlots] значение MRUs.Slots.Slots[Index]
497       Операция — UpdatedSlots.NumSlots++
501   Записывает в MRUs.Slots значение MoveTemp(UpdatedSlots)
```

<a id="sym-665717"></a>

## UMassSmartObjectInitializerBase::UMassSmartObjectInitializerBase

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectRegistration.cpp, строка 21 · function

```
UMassSmartObjectInitializerBase::UMassSmartObjectInitializerBase()
```

AST · строки 21–26

```
22 Инициализирует — : EntityQuery(*this)
24 Записывает в ExecutionFlags значение static_cast<int32>(EProcessorExecutionFlags::Standalone | EProcessorExecutionFlags::Server)
25 Записывает в ObservedOperations значение EMassObservedOperationFlags::Add
```

<a id="sym-665718"></a>

## UMassSmartObjectInitializerBase::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectRegistration.cpp, строка 28 · function

```
void UMassSmartObjectInitializerBase::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 28–34

```
30 Вызывает ProcessorRequirements.AddSubsystemRequirement<UMassSignalSubsystem>(EMassFragmentAccess::ReadWrite)
31 Вызывает EntityQuery.AddTagRequirement<FMassInActiveSmartObjectsRangeTag>(EMassFragmentPresence::All)
32 Вызывает EntityQuery.AddRequirement<FMassActorInstanceFragment>(EMassFragmentAccess::ReadOnly)
33 Вызывает EntityQuery.AddRequirement<FSmartObjectRegistrationFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-665719"></a>

## UMassSmartObjectInitializerBase::Execute

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectRegistration.cpp, строка 36 · function

```
void UMassSmartObjectInitializerBase::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext)
```

AST с фрагментами · строки 36–74

```
38 Объявляет — UMassSignalSubsystem& SignalSubsystem = ExecutionContext.GetMutableSubsystemChecked<UMassSignalSubsystem>();
39 Объявляет — TArray<FMassEntityHandle> EntitiesToSignal;
41 Вызывает EntityQuery.ForEachEntityChunk(ExecutionContext,[&EntitiesToSignal](FMassExecutionContext& Context) { const TConstArrayView<FMassActorInstanceFragment> InstancedActorFragments = Context.GetFragmentView<FMassActorInstanceFragment>(); const TArrayView<FSmartObjectRegistrationFragment> RegistrationFragments = Context.GetMutableFragmentView<FSmartObjectRegistrationFragment>(); const int32 NumEntities = Context.GetNumEntities(); EntitiesToSignal.Reserve(EntitiesToSignal.Num() + NumEntities); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FSmartObjectRegistrationFragment& RegistrationFragment = RegistrationFragments[EntityIt]; const FMassActorInstanceFragment& InstancedActorFragment = InstancedActorFragments[EntityIt]; checkf(!RegistrationFragment.Handle.IsValid(), TEXT("Should create smartobject only once.")) if (RegistrationFragment.Asset.Get() == nullptr) { continue; } if (!InstancedActorFragment.Handle.IsValid()) { continue; } EntitiesToSignal.Add(Context.GetEntity(EntityIt)); } })
70 Если (EntitiesToSignal.Num())
72   Вызывает SignalSubsystem.SignalEntities(Signal, EntitiesToSignal)
```

<a id="sym-665720"></a>

## UMassSmartObjectInitializerBase::Execute::__anonc7d335780102

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectRegistration.cpp, строка 42 · function

```
UMassSmartObjectInitializerBase::Execute::__anonc7d335780102(FMassExecutionContext& Context)
```

Лямбда AST с фрагментами · строки 42–67

```
41 Захват лямбды — [&EntitiesToSignal]
43 Объявляет — const TConstArrayView<FMassActorInstanceFragment> InstancedActorFragments = Context.GetFragmentView<FMassActorInstanceFragment>();
44 Объявляет — const TArrayView<FSmartObjectRegistrationFragment> RegistrationFragments = Context.GetMutableFragmentView<FSmartObjectRegistrationFragment>();
46 Объявляет — const int32 NumEntities = Context.GetNumEntities();
47 Вызывает EntitiesToSignal.Reserve(EntitiesToSignal.Num() + NumEntities)
49 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
51   Объявляет — FSmartObjectRegistrationFragment& RegistrationFragment = RegistrationFragments[EntityIt];
52   Объявляет — const FMassActorInstanceFragment& InstancedActorFragment = InstancedActorFragments[EntityIt];
54   Вызывает checkf(!RegistrationFragment.Handle.IsValid(), TEXT("Should create smartobject only once."))
55   Если (RegistrationFragment.Asset.Get() == nullptr)
57     Переходит к следующей итерации — continue;
60   Если (!InstancedActorFragment.Handle.IsValid())
62     Переходит к следующей итерации — continue;
65   Вызывает EntitiesToSignal.Add(Context.GetEntity(EntityIt))
```

<a id="sym-665721"></a>

## UMassSmartObjectDeinitializerBase::UMassSmartObjectDeinitializerBase

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectRegistration.cpp, строка 79 · function

```
UMassSmartObjectDeinitializerBase::UMassSmartObjectDeinitializerBase()
```

AST · строки 79–84

```
80 Инициализирует — : EntityQuery(*this)
82 Записывает в ExecutionFlags значение static_cast<int32>(EProcessorExecutionFlags::Standalone | EProcessorExecutionFlags::Server)
83 Записывает в ObservedOperations значение EMassObservedOperationFlags::Remove
```

<a id="sym-665722"></a>

## UMassSmartObjectDeinitializerBase::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectRegistration.cpp, строка 86 · function

```
void UMassSmartObjectDeinitializerBase::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 86–89

```
88 Вызывает ProcessorRequirements.AddSubsystemRequirement<UMassSignalSubsystem>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-665723"></a>

## UMassSmartObjectDeinitializerBase::Execute

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectRegistration.cpp, строка 91 · function

```
void UMassSmartObjectDeinitializerBase::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext)
```

AST · строки 91–111

```
93 Объявляет — UMassSignalSubsystem& SignalSubsystem = ExecutionContext.GetMutableSubsystemChecked<UMassSignalSubsystem>();
94 Объявляет — TArray<FMassEntityHandle> EntitiesToSignal;
96 Вызывает EntityQuery.ForEachEntityChunk(ExecutionContext, [&EntitiesToSignal](FMassExecutionContext& Context) { const int32 NumEntities = Context.GetNumEntities(); EntitiesToSignal.Reserve(EntitiesToSignal.Num() + NumEntities); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { EntitiesToSignal.Add(Context.GetEntity(EntityIt)); } })
107 Если (EntitiesToSignal.Num())
109   Вызывает SignalSubsystem.SignalEntities(Signal, EntitiesToSignal)
```

<a id="sym-665724"></a>

## UMassSmartObjectDeinitializerBase::Execute::__anonc7d335780202

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectRegistration.cpp, строка 97 · function

```
UMassSmartObjectDeinitializerBase::Execute::__anonc7d335780202(FMassExecutionContext& Context)
```

Лямбда AST · строки 97–104

```
96 Захват лямбды — [&EntitiesToSignal]
98 Объявляет — const int32 NumEntities = Context.GetNumEntities();
99 Вызывает EntitiesToSignal.Reserve(EntitiesToSignal.Num() + NumEntities)
100 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
102   Вызывает EntitiesToSignal.Add(Context.GetEntity(EntityIt))
```

<a id="sym-665725"></a>

## UMassActiveSmartObjectInitializer::UMassActiveSmartObjectInitializer

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectRegistration.cpp, строка 116 · function

```
UMassActiveSmartObjectInitializer::UMassActiveSmartObjectInitializer()
```

AST · строки 116–120

```
118 Вызывает ObservedTypes.Add(FMassInActiveSmartObjectsRangeTag::StaticStruct())
119 Записывает в Signal значение UE::Mass::Signals::SmartObjectActivationChanged
```

<a id="sym-665726"></a>

## UMassActiveSmartObjectDeinitializer::UMassActiveSmartObjectDeinitializer

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectRegistration.cpp, строка 125 · function

```
UMassActiveSmartObjectDeinitializer::UMassActiveSmartObjectDeinitializer()
```

AST · строки 125–129

```
127 Вызывает ObservedTypes.Add(FMassInActiveSmartObjectsRangeTag::StaticStruct())
128 Записывает в Signal значение UE::Mass::Signals::SmartObjectActivationChanged
```

<a id="sym-665727"></a>

## UMassActorInstanceHandleInitializer::UMassActorInstanceHandleInitializer

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectRegistration.cpp, строка 134 · function

```
UMassActorInstanceHandleInitializer::UMassActorInstanceHandleInitializer()
```

AST · строки 134–138

```
136 Вызывает ObservedTypes.Add(FMassActorInstanceFragment::StaticStruct())
137 Записывает в Signal значение UE::Mass::Signals::ActorInstanceHandleChanged
```

<a id="sym-665728"></a>

## UMassActorInstanceHandleDeinitializer::UMassActorInstanceHandleDeinitializer

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectRegistration.cpp, строка 143 · function

```
UMassActorInstanceHandleDeinitializer::UMassActorInstanceHandleDeinitializer()
```

AST · строки 143–147

```
145 Вызывает ObservedTypes.Add(FMassActorInstanceFragment::StaticStruct())
146 Записывает в Signal значение UE::Mass::Signals::ActorInstanceHandleChanged
```

<a id="sym-665729"></a>

## UMassActiveSmartObjectSignalProcessor::UMassActiveSmartObjectSignalProcessor

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectRegistration.cpp, строка 152 · function

```
UMassActiveSmartObjectSignalProcessor::UMassActiveSmartObjectSignalProcessor()
```

AST · строки 152–159

```
153 Инициализирует — : InsideSmartObjectActiveRangeQuery(*this) , OutsideSmartObjectActiveRangeQuery(*this)
158 Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-665730"></a>

## UMassActiveSmartObjectSignalProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectRegistration.cpp, строка 161 · function

```
void UMassActiveSmartObjectSignalProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 161–172

```
163 Вызывает InsideSmartObjectActiveRangeQuery.AddSubsystemRequirement<USmartObjectSubsystem>(EMassFragmentAccess::ReadWrite)
164 Вызывает InsideSmartObjectActiveRangeQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
165 Вызывает InsideSmartObjectActiveRangeQuery.AddRequirement<FMassActorInstanceFragment>(EMassFragmentAccess::ReadOnly)
166 Вызывает InsideSmartObjectActiveRangeQuery.AddRequirement<FSmartObjectRegistrationFragment>(EMassFragmentAccess::ReadWrite)
167 Вызывает InsideSmartObjectActiveRangeQuery.AddTagRequirement<FMassInActiveSmartObjectsRangeTag>(EMassFragmentPresence::All)
169 Вызывает OutsideSmartObjectActiveRangeQuery.AddSubsystemRequirement<USmartObjectSubsystem>(EMassFragmentAccess::ReadWrite)
170 Вызывает OutsideSmartObjectActiveRangeQuery.AddRequirement<FSmartObjectRegistrationFragment>(EMassFragmentAccess::ReadWrite)
171 Вызывает OutsideSmartObjectActiveRangeQuery.AddTagRequirement<FMassInActiveSmartObjectsRangeTag>(EMassFragmentPresence::None)
```

<a id="sym-665731"></a>

## UMassActiveSmartObjectSignalProcessor::InitializeInternal

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectRegistration.cpp, строка 174 · function

```
void UMassActiveSmartObjectSignalProcessor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 174–181

```
176 Вызывает Super::InitializeInternal(Owner, EntityManager)
178 Объявляет — UMassSignalSubsystem* SignalSubsystem = UWorld::GetSubsystem<UMassSignalSubsystem>(Owner.GetWorld());
179 Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::ActorInstanceHandleChanged)
180 Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::SmartObjectActivationChanged)
```

<a id="sym-665732"></a>

## UMassActiveSmartObjectSignalProcessor::SignalEntities

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectRegistration.cpp, строка 183 · function

```
void UMassActiveSmartObjectSignalProcessor::SignalEntities(FMassEntityManager & EntityManager,FMassExecutionContext & Context,FMassSignalNameLookup &)
```

AST · строки 183–237

```
186 Вызывает InsideSmartObjectActiveRangeQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { USmartObjectSubsystem& Subsystem = Context.GetMutableSubsystemChecked<USmartObjectSubsystem>(); const TConstArrayView<FTransformFragment> TransformFragments = Context.GetFragmentView<FTransformFragment>(); const TConstArrayView<FMassActorInstanceFragment> InstancedActorFragments = Context.GetFragmentView<FMassActorInstanceFragment>(); const TArrayView<FSmartObjectRegistrationFragment> RegistrationFragments = Context.GetMutableFragmentView<FSmartObjectRegistrationFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FSmartObjectRegistrationFragment& RegistrationFragment = RegistrationFragments[EntityIt]; const FMassActorInstanceFragment& InstancedActorFragment = InstancedActorFragments[EntityIt]; const FTransformFragment& TransformFragment = TransformFragments[EntityIt]; // Creation if (!RegistrationFragment.Handle.IsValid() && InstancedActorFragment.Handle.IsValid()) { if (const USmartObjectDefinition* Definition = RegistrationFragment.Asset.Get()) { FSmartObjectActorOwnerData InstancedActorOwnerData(InstancedActorFragment.Handle); RegistrationFragment.Handle = Subsystem.CreateSmartObject( *Definition, TransformFragment.GetTransform(), FConstStructView::Make(InstancedActorOwnerData)); } } // Destruction else if (RegistrationFragment.Handle.IsValid() && !InstancedActorFragment.Handle.IsValid()) { Subsystem.DestroySmartObject(RegistrationFragment.Handle); RegistrationFragment.Handle.Invalidate(); } } })
221 Вызывает OutsideSmartObjectActiveRangeQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { USmartObjectSubsystem& Subsystem = Context.GetMutableSubsystemChecked<USmartObjectSubsystem>(); const TArrayView<FSmartObjectRegistrationFragment> RegistrationFragments = Context.GetMutableFragmentView<FSmartObjectRegistrationFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FSmartObjectRegistrationFragment& RegistrationFragment = RegistrationFragments[EntityIt]; if (RegistrationFragment.Handle.IsValid()) { Subsystem.DestroySmartObject(RegistrationFragment.Handle); RegistrationFragment.Handle.Invalidate(); } } })
```

<a id="sym-665733"></a>

## UMassActiveSmartObjectSignalProcessor::SignalEntities::__anonc7d335780302

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectRegistration.cpp, строка 187 · function

```
UMassActiveSmartObjectSignalProcessor::SignalEntities::__anonc7d335780302(FMassExecutionContext& Context)
```

Лямбда AST · строки 187–218

```
186 Захват лямбды — [this]
188 Объявляет — USmartObjectSubsystem& Subsystem = Context.GetMutableSubsystemChecked<USmartObjectSubsystem>();
189 Объявляет — const TConstArrayView<FTransformFragment> TransformFragments = Context.GetFragmentView<FTransformFragment>();
190 Объявляет — const TConstArrayView<FMassActorInstanceFragment> InstancedActorFragments = Context.GetFragmentView<FMassActorInstanceFragment>();
191 Объявляет — const TArrayView<FSmartObjectRegistrationFragment> RegistrationFragments = Context.GetMutableFragmentView<FSmartObjectRegistrationFragment>();
193 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
195   Объявляет — FSmartObjectRegistrationFragment& RegistrationFragment = RegistrationFragments[EntityIt];
196   Объявляет — const FMassActorInstanceFragment& InstancedActorFragment = InstancedActorFragments[EntityIt];
197   Объявляет — const FTransformFragment& TransformFragment = TransformFragments[EntityIt];
200   Если (!RegistrationFragment.Handle.IsValid() && InstancedActorFragment.Handle.IsValid())
202     Если (const USmartObjectDefinition* Definition = RegistrationFragment.Asset.Get())
204       Объявляет — FSmartObjectActorOwnerData InstancedActorOwnerData(InstancedActorFragment.Handle);
205       Записывает в RegistrationFragment.Handle значение Subsystem.CreateSmartObject( *Definition, TransformFragment.GetTransform(), FConstStructView::Make(InstancedActorOwnerData))
212   Иначе
212     Если (RegistrationFragment.Handle.IsValid() && !InstancedActorFragment.Handle.IsValid())
214       Вызывает Subsystem.DestroySmartObject(RegistrationFragment.Handle)
215       Вызывает RegistrationFragment.Handle.Invalidate()
```

<a id="sym-665734"></a>

## UMassActiveSmartObjectSignalProcessor::SignalEntities::__anonc7d335780402

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectRegistration.cpp, строка 222 · function

```
UMassActiveSmartObjectSignalProcessor::SignalEntities::__anonc7d335780402(FMassExecutionContext& Context)
```

Лямбда AST · строки 222–236

```
221 Захват лямбды — [this]
223 Объявляет — USmartObjectSubsystem& Subsystem = Context.GetMutableSubsystemChecked<USmartObjectSubsystem>();
224 Объявляет — const TArrayView<FSmartObjectRegistrationFragment> RegistrationFragments = Context.GetMutableFragmentView<FSmartObjectRegistrationFragment>();
226 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
228   Объявляет — FSmartObjectRegistrationFragment& RegistrationFragment = RegistrationFragments[EntityIt];
230   Если (RegistrationFragment.Handle.IsValid())
232     Вызывает Subsystem.DestroySmartObject(RegistrationFragment.Handle)
233     Вызывает RegistrationFragment.Handle.Invalidate()
```

<a id="sym-665735"></a>

## UMassSmartObjectSettings::PostEditChangeChainProperty

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectSettings.cpp, строка 8 · function

```
void UMassSmartObjectSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 8–26

```
10 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
12 Объявляет — FProperty* Property = PropertyChangedEvent.Property;
13 Объявляет — FProperty* MemberProperty = nullptr;
14 Если (PropertyChangedEvent.PropertyChain.GetActiveMemberNode())
16   Записывает в MemberProperty значение PropertyChangedEvent.PropertyChain.GetActiveMemberNode()->GetValue()
19 Если (MemberProperty != nullptr && Property != nullptr)
21   Если (MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UMassSmartObjectSettings, SmartObjectTag))
23     Вызывает OnAnnotationSettingsChanged.Broadcast()
```

<a id="sym-665736"></a>

## UE::Mass::SmartObject::FMRUSlots::Push

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectTypes.cpp, строка 10 · function

```
void UE::Mass::SmartObject::FMRUSlots::Push(const FSmartObjectSlotHandle & ClaimedSlot)
```

AST · строки 10–31

```
12 Объявляет — int32 InsertIndex = NumSlots;
13 Если (NumSlots == MaxNumSlots)
15   Записывает в InsertIndex значение NumSlots - 1
16   Цикл — for (int32 Index = 0; Index < InsertIndex; ++Index)
18     Записывает в Slots[Index] значение Slots[Index + 1]
21 Иначе
23   Операция — NumSlots++
26 Объявляет — const UMassSmartObjectSettings* Settings = GetDefault<UMassSmartObjectSettings>();
27 Записывает в Slots[InsertIndex].Slot значение ClaimedSlot
28 Записывает в Slots[InsertIndex].RemainingTime значение (Settings && Settings->bUseCooldownForMRUSlots) ? Settings->MRUSlotsCooldown : FMRUSlot::NoCoolDown
```

<a id="sym-665737"></a>

## UE::Mass::SmartObject::FMRUSlots::AppendTo

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectTypes.cpp, строка 33 · function

```
void UE::Mass::SmartObject::FMRUSlots::AppendTo(TArray<FSmartObjectSlotHandle> & OutSlots) const
```

AST · строки 33–41

```
35 Вызывает OutSlots.Reserve(OutSlots.Num() + NumSlots)
37 Цикл — for (int32 SlotIndex = NumSlots - 1; SlotIndex >= 0; SlotIndex--)
39   Вызывает OutSlots.Push(Slots[SlotIndex].Slot)
```

<a id="sym-665738"></a>

## UMassSmartObjectUserTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectUserTrait.cpp, строка 10 · function

```
void UMassSmartObjectUserTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 10–16

```
12 Объявляет — FMassSmartObjectUserFragment SmartObjectUser;
13 Записывает в SmartObjectUser.UserTags значение UserTags
15 Вызывает BuildContext.AddFragment(FConstStructView::Make(SmartObjectUser))
```

<a id="sym-665739"></a>

## FMassSmartObjectsModule::StartupModule

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectsModule.cpp, строка 10 · prototype

```
void FMassSmartObjectsModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-665740"></a>

## FMassSmartObjectsModule::ShutdownModule

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectsModule.cpp, строка 11 · prototype

```
void FMassSmartObjectsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0666.md#sym-665742)

<a id="sym-665741"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectsModule.cpp, строка 14 · function

```
IMPLEMENT_MODULE(FMassSmartObjectsModule,MassSmartObjects)
```

Границы Ctags · строки 14–21

```
19 Пустое тело функции.
```

<a id="sym-665742"></a>

## FMassSmartObjectsModule::ShutdownModule

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/MassSmartObjectsModule.cpp, строка 24 · function

```
void FMassSmartObjectsModule::ShutdownModule()
```

AST · строки 24–28

```
25 Пустое тело функции.
```

<a id="sym-665743"></a>

## USmartObjectZoneAnnotations::PostSubsystemsInitialized

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/SmartObjectZoneAnnotations.cpp, строка 16 · function

```
void USmartObjectZoneAnnotations::PostSubsystemsInitialized()
```

AST · строки 16–66

```
18 Записывает в SmartObjectSubsystem значение UWorld::GetSubsystem<USmartObjectSubsystem>(GetWorld())
20 Ветка препроцессора — #if WITH_EDITOR
22   Если (SmartObjectSubsystem != nullptr)
24     Записывает в OnMainCollectionChangedHandle значение SmartObjectSubsystem->OnMainCollectionChanged.AddLambda([this]() { const UWorld* World = GetWorld(); if (World != nullptr && !World->IsGameWorld()) { RebuildForAllGraphs(); } })
33     Записывает в OnMainCollectionDirtiedHandle значение SmartObjectSubsystem->OnMainCollectionDirtied.AddLambda([this]() { const UWorld* World = GetWorld(); if (World != nullptr && !World->IsGameWorld()) { // Simply queue a rebuild request until we serialize the annotations. // This is to avoid large amount of rebuild triggered from SmartObjectComponents being constantly // unregistered/registered when modifying their properties (e.g. dragging the actor(s) in the level) bRebuildAllGraphsRequested = true; MarkPackageDirty(); } })
47   Объявляет — const UMassSmartObjectSettings* MassSmartObjectSettings = GetDefault<UMassSmartObjectSettings>();
48   Записывает в BehaviorTag значение MassSmartObjectSettings->SmartObjectTag
51   Записывает в OnAnnotationSettingsChangedHandle значение MassSmartObjectSettings->OnAnnotationSettingsChanged.AddLambda([this]() { BehaviorTag = GetDefault<UMassSmartObjectSettings>()->SmartObjectTag; })
57   Записывает в OnGraphDataChangedHandle значение UE::ZoneGraphDelegates::OnZoneGraphDataBuildDone.AddLambda([this](const FZoneGraphBuildData& BuildData) { RebuildForAllGraphs(); })
65 Вызывает Super::PostSubsystemsInitialized()
```

<a id="sym-665744"></a>

## USmartObjectZoneAnnotations::PostSubsystemsInitialized::__anon030b0b130102

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/SmartObjectZoneAnnotations.cpp, строка 25 · function

```
USmartObjectZoneAnnotations::PostSubsystemsInitialized::__anon030b0b130102()
```

Лямбда AST · строки 25–31

```
24 Захват лямбды — [this]
26 Объявляет — const UWorld* World = GetWorld();
27 Если (World != nullptr && !World->IsGameWorld())
29   Вызывает RebuildForAllGraphs()
```

<a id="sym-665745"></a>

## USmartObjectZoneAnnotations::PostSubsystemsInitialized::__anon030b0b130202

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/SmartObjectZoneAnnotations.cpp, строка 34 · function

```
USmartObjectZoneAnnotations::PostSubsystemsInitialized::__anon030b0b130202()
```

Лямбда AST · строки 34–44

```
33 Захват лямбды — [this]
35 Объявляет — const UWorld* World = GetWorld();
36 Если (World != nullptr && !World->IsGameWorld())
41   Записывает в bRebuildAllGraphsRequested значение true
42   Вызывает MarkPackageDirty()
```

<a id="sym-665746"></a>

## USmartObjectZoneAnnotations::PostSubsystemsInitialized::__anon030b0b130302

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/SmartObjectZoneAnnotations.cpp, строка 52 · function

```
USmartObjectZoneAnnotations::PostSubsystemsInitialized::__anon030b0b130302()
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — [this]
53 Записывает в BehaviorTag значение GetDefault<UMassSmartObjectSettings>()->SmartObjectTag
```

<a id="sym-665747"></a>

## USmartObjectZoneAnnotations::PostSubsystemsInitialized::__anon030b0b130402

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/SmartObjectZoneAnnotations.cpp, строка 58 · function

```
USmartObjectZoneAnnotations::PostSubsystemsInitialized::__anon030b0b130402(const FZoneGraphBuildData& BuildData)
```

Лямбда AST · строки 58–60

```
57 Захват лямбды — [this]
59 Вызывает RebuildForAllGraphs()
```

<a id="sym-665748"></a>

## USmartObjectZoneAnnotations::PostZoneGraphDataAdded

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/SmartObjectZoneAnnotations.cpp, строка 68 · function

```
void USmartObjectZoneAnnotations::PostZoneGraphDataAdded(const AZoneGraphData & ZoneGraphData)
```

AST · строки 68–96

```
70 Объявляет — const FZoneGraphStorage& Storage = ZoneGraphData.GetStorage();
71 Объявляет — const int32 Index = Storage.DataHandle.Index;
73 Ветка препроцессора — #if WITH_EDITOR
74   Если (Index >= SmartObjectAnnotationDataArray.Num())
76     Вызывает SmartObjectAnnotationDataArray.SetNum(Index + 1)
80 Вызывает checkf(SmartObjectAnnotationDataArray.IsValidIndex(Index), TEXT("In Editor should always resize when necessary and runtime should always have valid precomputed data."))
81 Объявляет — FSmartObjectAnnotationData& Data = SmartObjectAnnotationDataArray[Index];
82 Если (!Data.IsValid())
84   Записывает в Data.DataHandle значение Storage.DataHandle
87 Ветка препроцессора — #if WITH_EDITOR
89   Если (!ZoneGraphData.GetWorld()->IsGameWorld())
91     Вызывает RebuildForSingleGraph(Data, Storage)
95 Записывает в Data.bInitialTaggingCompleted значение false
```

<a id="sym-665749"></a>

## USmartObjectZoneAnnotations::PreZoneGraphDataRemoved

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/SmartObjectZoneAnnotations.cpp, строка 98 · function

```
void USmartObjectZoneAnnotations::PreZoneGraphDataRemoved(const AZoneGraphData & ZoneGraphData)
```

AST · строки 98–119

```
100 Объявляет — const FZoneGraphStorage& Storage = ZoneGraphData.GetStorage();
101 Объявляет — const int32 Index = Storage.DataHandle.Index;
103 Если (!SmartObjectAnnotationDataArray.IsValidIndex(Index))
105   Завершает вызов без значения
108 Объявляет — FSmartObjectAnnotationData& Data = SmartObjectAnnotationDataArray[Index];
111 Если (ZoneGraphData.GetWorld()->IsGameWorld())
113   Записывает в Data.DataHandle значение {}
115 Иначе
117   Вызывает Data.Reset()
```

<a id="sym-665750"></a>

## USmartObjectZoneAnnotations::GetAnnotationTags

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/SmartObjectZoneAnnotations.cpp, строка 121 · function

```
FZoneGraphTagMask USmartObjectZoneAnnotations::GetAnnotationTags() const
```

Возвращает результат FZoneGraphTagMask с аргументами BehaviorTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает FZoneGraphTagMask(BehaviorTag)
```

<a id="sym-665751"></a>

## USmartObjectZoneAnnotations::GetAnnotationData

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/SmartObjectZoneAnnotations.cpp, строка 126 · function

```
const FSmartObjectAnnotationData * USmartObjectZoneAnnotations::GetAnnotationData(const FZoneGraphDataHandle DataHandle) const
```

AST · строки 126–135

```
128 Объявляет — const int32 Index = DataHandle.Index;
129 Если (!SmartObjectAnnotationDataArray.IsValidIndex(Index))
131   Возвращает nullptr
134 Возвращает &SmartObjectAnnotationDataArray[Index]
```

<a id="sym-665752"></a>

## USmartObjectZoneAnnotations::GetSmartObjectLaneLocation

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/SmartObjectZoneAnnotations.cpp, строка 137 · function

```
TOptional<FSmartObjectLaneLocation> USmartObjectZoneAnnotations::GetSmartObjectLaneLocation(const FZoneGraphDataHandle DataHandle,const FSmartObjectHandle SmartObjectHandle) const
```

AST · строки 137–149

```
139 Объявляет — TOptional<FSmartObjectLaneLocation> SmartObjectLaneLocation;
140 Если (const FSmartObjectAnnotationData* AnnotationData = GetAnnotationData(DataHandle))
142   Объявляет — const int32 Index = AnnotationData->SmartObjectToLaneLocationIndexLookup.FindChecked(SmartObjectHandle);
143   Если (AnnotationData->SmartObjectLaneLocations.IsValidIndex(Index))
145     Записывает в SmartObjectLaneLocation значение AnnotationData->SmartObjectLaneLocations[Index]
148 Возвращает SmartObjectLaneLocation
```

<a id="sym-665753"></a>

## USmartObjectZoneAnnotations::ApplyComponentInstanceData

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/SmartObjectZoneAnnotations.cpp, строка 151 · function

```
void USmartObjectZoneAnnotations::ApplyComponentInstanceData(FSmartObjectZoneAnnotationsInstanceData * InstanceData)
```

AST · строки 151–155

```
153 Вызывает check(InstanceData)
154 Записывает в SmartObjectAnnotationDataArray значение InstanceData->SmartObjectAnnotations
```

<a id="sym-665754"></a>

## USmartObjectZoneAnnotations::TickAnnotation

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/SmartObjectZoneAnnotations.cpp, строка 157 · function

```
void USmartObjectZoneAnnotations::TickAnnotation(const float DeltaTime,FZoneGraphAnnotationTagContainer & BehaviorTagContainer)
```

AST · строки 157–184

```
159 Если (!BehaviorTag.IsValid())
161   Завершает вызов без значения
164 Перебор — for (FSmartObjectAnnotationData& Data : SmartObjectAnnotationDataArray)
166   Если (Data.bInitialTaggingCompleted || !Data.IsValid() || Data.SmartObjectToLaneLocationIndexLookup.IsEmpty())
168     Переходит к следующей итерации — continue;
172   Объявляет — TArrayView<FZoneGraphTagMask> LaneTags = BehaviorTagContainer.GetMutableAnnotationTagsForData(Data.DataHandle);
173   Перебор — for (const int32 LaneIndex : Data.AffectedLanes)
175     Вызывает LaneTags[LaneIndex].Add(BehaviorTag)
178   Записывает в Data.bInitialTaggingCompleted значение true
181 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
182   Вызывает MarkRenderStateDirty()
```

<a id="sym-665755"></a>

## USmartObjectZoneAnnotations::GetComponentInstanceData

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/SmartObjectZoneAnnotations.cpp, строка 186 · function

```
TStructOnScope<FActorComponentInstanceData> USmartObjectZoneAnnotations::GetComponentInstanceData() const
```

AST · строки 186–189

```
188 Возвращает MakeStructOnScope<FActorComponentInstanceData, FSmartObjectZoneAnnotationsInstanceData>(this)
```

<a id="sym-665756"></a>

## USmartObjectZoneAnnotations::DebugDraw

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/SmartObjectZoneAnnotations.cpp, строка 192 · function

```
void USmartObjectZoneAnnotations::DebugDraw(FZoneGraphAnnotationSceneProxy * DebugProxy)
```

AST · строки 192–229

```
194 Объявляет — UZoneGraphSubsystem* ZoneGraph = UWorld::GetSubsystem<UZoneGraphSubsystem>(GetWorld());
195 Если (ZoneGraph == nullptr || SmartObjectSubsystem == nullptr)
197   Завершает вызов без значения
200 Объявляет — const FSmartObjectContainer& SmartObjectContainer = SmartObjectSubsystem->GetSmartObjectContainer();
202 Перебор — for (FSmartObjectAnnotationData& AnnotationData : SmartObjectAnnotationDataArray)
204   Объявляет — const FZoneGraphStorage* ZoneStorage = AnnotationData.DataHandle.IsValid() ? ZoneGraph->GetZoneGraphStorage(AnnotationData.DataHandle) : nullptr;
205   Если (ZoneStorage == nullptr)
207     Переходит к следующей итерации — continue;
210   Перебор — for (const FSmartObjectCollectionEntry& Entry : SmartObjectContainer.GetEntries())
212     Объявляет — int32* Index = AnnotationData.SmartObjectToLaneLocationIndexLookup.Find(Entry.GetHandle());
213     Если (Index == nullptr)
215       Переходит к следующей итерации — continue;
217     Объявляет — const FSmartObjectLaneLocation& SOLaneLocation = AnnotationData.SmartObjectLaneLocations[*Index];
219     Объявляет — const FVector& ObjectLocation = Entry.GetTransform().GetLocation();
220     Объявляет — FZoneGraphLaneLocation EntryPointLocation;
221     Вызывает UE::ZoneGraph::Query::CalculateLocationAlongLane(*ZoneStorage, SOLaneLocation.LaneIndex, SOLaneLocation.DistanceAlongLane, EntryPointLocation)
222     Объявляет — const FColor Color = FColor::Silver;
223     Объявляет — constexpr float SphereRadius = 25.f;
224     Вызывает DebugProxy->Spheres.Emplace(SphereRadius, EntryPointLocation.Position, Color)
225     Вызывает DebugProxy->Spheres.Emplace(SphereRadius, ObjectLocation, Color)
226     Вызывает DebugProxy->DashedLines.Emplace(ObjectLocation, EntryPointLocation.Position, Color, /*dash size*/10.f)
```

<a id="sym-665757"></a>

## USmartObjectZoneAnnotations::Serialize

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/SmartObjectZoneAnnotations.cpp, строка 233 · function

```
void USmartObjectZoneAnnotations::Serialize(FArchive & Ar)
```

AST · строки 233–245

```
235 Если (bRebuildAllGraphsRequested && Ar.IsSaving() && Ar.IsPersistent() // saving archive for persistent storage (package) && !Ar.IsTransacting() // do not rebuild for transactions (i.e. undo/redo) )
241   Вызывает RebuildForAllGraphs()
244 Вызывает Super::Serialize(Ar)
```

<a id="sym-665758"></a>

## USmartObjectZoneAnnotations::OnUnregister

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/SmartObjectZoneAnnotations.cpp, строка 249 · function

```
void USmartObjectZoneAnnotations::OnUnregister()
```

AST · строки 249–267

```
251 Если (SmartObjectSubsystem != nullptr)
253   Вызывает SmartObjectSubsystem->OnMainCollectionChanged.Remove(OnMainCollectionChangedHandle)
254   Вызывает OnMainCollectionChangedHandle.Reset()
256   Вызывает SmartObjectSubsystem->OnMainCollectionDirtied.Remove(OnMainCollectionDirtiedHandle)
257   Вызывает OnMainCollectionDirtiedHandle.Reset()
260 Вызывает GetDefault<UMassSmartObjectSettings>()->OnAnnotationSettingsChanged.Remove(OnAnnotationSettingsChangedHandle)
261 Вызывает OnAnnotationSettingsChangedHandle.Reset()
263 Вызывает UE::ZoneGraphDelegates::OnZoneGraphDataBuildDone.Remove(OnGraphDataChangedHandle)
264 Вызывает OnGraphDataChangedHandle.Reset()
266 Вызывает Super::OnUnregister()
```

<a id="sym-665759"></a>

## USmartObjectZoneAnnotations::PostEditChangeChainProperty

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/SmartObjectZoneAnnotations.cpp, строка 269 · function

```
void USmartObjectZoneAnnotations::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 269–287

```
271 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
273 Объявляет — FProperty* Property = PropertyChangedEvent.Property;
274 Объявляет — FProperty* MemberProperty = nullptr;
275 Если (PropertyChangedEvent.PropertyChain.GetActiveMemberNode())
277   Записывает в MemberProperty значение PropertyChangedEvent.PropertyChain.GetActiveMemberNode()->GetValue()
280 Если (MemberProperty && Property)
282   Если (MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(USmartObjectZoneAnnotations, AffectedLaneTags))
284     Вызывает RebuildForAllGraphs()
```

<a id="sym-665760"></a>

## USmartObjectZoneAnnotations::RebuildForSingleGraph

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/SmartObjectZoneAnnotations.cpp, строка 289 · function

```
void USmartObjectZoneAnnotations::RebuildForSingleGraph(FSmartObjectAnnotationData & Data,const FZoneGraphStorage & Storage)
```

AST с фрагментами · строки 289–365

```
291 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("ZoneGraphSmartObjectBehavior RebuildData")
293 Если (SmartObjectSubsystem == nullptr)
295   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Error, TEXT("Attempting to rebuild data while SmartObjectSubsystem is not set. This indicates a problem in the initialization flow."))
296   Завершает вызов без значения
299 Если (!BehaviorTag.IsValid())
301   Вызывает UE_VLOG_UELOG(this, LogSmartObject, Warning, TEXT("Attempting to rebuild data while BehaviorTag is invalid (e.g. not set in MassSmartObjectSettings)"))
302   Завершает вызов без значения
305 Объявляет — const FSmartObjectContainer& SmartObjectContainer = SmartObjectSubsystem->GetSmartObjectContainer();
307 Объявляет — const FVector SearchExtent(GetDefault<UMassSmartObjectSettings>()->SearchExtents);
308 Объявляет — int32 NumAdded = 0;
309 Объявляет — int32 NumDiscarded = 0;
311 Объявляет — const int32 NumSO = SmartObjectContainer.GetEntries().Num();
312 Объявляет — const int32 NumLanes = Storage.Lanes.Num();
313 Вызывает Data.SmartObjectLaneLocations.Empty(NumSO)
314 Вызывает Data.SmartObjectToLaneLocationIndexLookup.Empty(NumSO)
315 Вызывает Data.LaneToLaneLocationIndicesLookup.Empty(NumLanes)
316 Вызывает Data.AffectedLanes.Empty(NumLanes)
318 Перебор — for (const FSmartObjectCollectionEntry& Entry : SmartObjectContainer.GetEntries())
320   Объявляет — FSmartObjectHandle Handle = Entry.GetHandle();
321   Объявляет — const FVector& ObjectLocation = Entry.GetTransform().GetLocation();
322   Объявляет — const FBox QueryBounds(ObjectLocation - SearchExtent, ObjectLocation + SearchExtent);
324   Объявляет — FZoneGraphLaneLocation LaneLocation;
325   Объявляет — float DistanceSqr = 0.f;
326   Объявляет — const bool bFound = UE::ZoneGraph::Query::FindNearestLane(Storage, QueryBounds, AffectedLaneTags, LaneLocation, DistanceSqr);
327   Если (bFound)
329     Операция — NumAdded++
331     Объявляет — const int32 LaneIndex = LaneLocation.LaneHandle.Index;
333     Объявляет — const int32 SOLaneLocationIndex = Data.SmartObjectLaneLocations.Add(FSmartObjectLaneLocation(Handle, LaneIndex, LaneLocation.DistanceAlongLane));
334     Вызывает Data.SmartObjectToLaneLocationIndexLookup.Add(Handle, SOLaneLocationIndex)
335     Вызывает Data.AffectedLanes.AddUnique(LaneIndex)
336     Вызывает Data.LaneToLaneLocationIndicesLookup.FindOrAdd(LaneIndex).SmartObjectLaneLocationIndices.Add(SOLaneLocationIndex)
338     Вызывает UE_VLOG_UELOG(this, LogSmartObject, Verbose, TEXT("Adding ZG annotation for SmartObject '%s' on lane '%s'"), *LexToString(Handle), *LaneLocation.LaneHandle.ToString())
339     Вызывает UE_VLOG_SEGMENT(this, LogSmartObject, Display, ObjectLocation, LaneLocation.Position, FColor::Green, TEXT(""))
340     Вызывает UE_VLOG_LOCATION(this, LogSmartObject, Display, ObjectLocation, 50 /*radius*/, FColor::Green, TEXT("%s"), *LexToString(Handle))
342   Иначе
344     Операция — NumDiscarded++
345     Вызывает UE_VLOG_LOCATION(this, LogSmartObject, Display, ObjectLocation, 75 /*radius*/, FColor::Red, TEXT("%s"), *LexToString(Handle))
350 Цикл — for (auto It(Data.LaneToLaneLocationIndicesLookup.CreateIterator()); It; ++It)
352   Вызывает It.Value().SmartObjectLaneLocationIndices.Sort([Locations = Data.SmartObjectLaneLocations](const int32 FirstIndex, const int32 SecondIndex) { return Locations[FirstIndex].DistanceAlongLane < Locations[SecondIndex].DistanceAlongLane; })
358 Вызывает Data.SmartObjectLaneLocations.Shrink()
359 Вызывает Data.SmartObjectToLaneLocationIndexLookup.Shrink()
360 Вызывает Data.AffectedLanes.Shrink()
361 Вызывает Data.LaneToLaneLocationIndicesLookup.Shrink()
362 Записывает в Data.bInitialTaggingCompleted значение false
364 Вызывает UE_VLOG_UELOG(this, LogSmartObject, Log, TEXT("Summary: %d entry points added, %d discarded%s."), NumAdded, NumDiscarded, NumDiscarded == 0 ? TEXT("") : TEXT(" (too far from any lane)"))
```

<a id="sym-665761"></a>

## USmartObjectZoneAnnotations::RebuildForSingleGraph::__anon030b0b130502

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/SmartObjectZoneAnnotations.cpp, строка 353 · function

```
USmartObjectZoneAnnotations::RebuildForSingleGraph::__anon030b0b130502(const int32 FirstIndex, const int32 SecondIndex)
```

Лямбда AST · строки 353–355

```
352 Захват лямбды — [Locations = Data.SmartObjectLaneLocations]
354 Возвращает Locations[FirstIndex].DistanceAlongLane < Locations[SecondIndex].DistanceAlongLane
```

<a id="sym-665762"></a>

## USmartObjectZoneAnnotations::RebuildForAllGraphs

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Private/SmartObjectZoneAnnotations.cpp, строка 367 · function

```
void USmartObjectZoneAnnotations::RebuildForAllGraphs()
```

AST · строки 367–394

```
369 Записывает в bRebuildAllGraphsRequested значение false
371 Объявляет — UZoneGraphSubsystem* ZoneGraphSubsystem = UWorld::GetSubsystem<UZoneGraphSubsystem>(GetWorld());
372 Если (!ZoneGraphSubsystem)
374   Завершает вызов без значения
377 Перебор — for (const FRegisteredZoneGraphData& RegisteredZoneGraphData : ZoneGraphSubsystem->GetRegisteredZoneGraphData())
379   Если (!RegisteredZoneGraphData.bInUse || RegisteredZoneGraphData.ZoneGraphData == nullptr)
381     Переходит к следующей итерации — continue;
384   Объявляет — const FZoneGraphStorage& Storage = RegisteredZoneGraphData.ZoneGraphData->GetStorage();
385   Объявляет — const int32 Index = Storage.DataHandle.Index;
387   Если (SmartObjectAnnotationDataArray.IsValidIndex(Index))
389     Объявляет — FSmartObjectAnnotationData& AnnotationData = SmartObjectAnnotationDataArray[Index];
390     Вызывает AnnotationData.Reset()
391     Вызывает RebuildForSingleGraph(AnnotationData, Storage)
```

<a id="sym-665763"></a>

## IMassSmartObjectsModule::Get

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/IMassSmartObjectsModule.h, строка 25 · function

```
IMassSmartObjectsModule & IMassSmartObjectsModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked<IMassSmartObjectsModule>( "MassSmartObjects" )
```

<a id="sym-665764"></a>

## IMassSmartObjectsModule::IsAvailable

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/IMassSmartObjectsModule.h, строка 35 · function

```
bool IMassSmartObjectsModule::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "MassSmartObjects" )
```

<a id="sym-665765"></a>

## FMassBehaviorEntityContext::FMassBehaviorEntityContext

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectBehaviorDefinition.h, строка 24 · prototype

```
FMassBehaviorEntityContext::FMassBehaviorEntityContext()
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-665766"></a>

## FMassBehaviorEntityContext::FMassBehaviorEntityContext

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectBehaviorDefinition.h, строка 26 · function

```
FMassBehaviorEntityContext::FMassBehaviorEntityContext(FMassEntityView && InEntityView,USmartObjectSubsystem & InSubsystem)
```

AST · строки 26–29

```
27 Инициализирует — : EntityView(MoveTemp(InEntityView)) , SmartObjectSubsystem(InSubsystem)
29 Пустое тело функции.
```

<a id="sym-665767"></a>

## USmartObjectMassBehaviorDefinition::Activate

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectBehaviorDefinition.h, строка 46 · prototype

```
UE_API void USmartObjectMassBehaviorDefinition::Activate(FMassCommandBuffer & CommandBuffer,const FMassBehaviorEntityContext & EntityContext) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665682)

Комментарий исходника

```
This virtual method allows subclasses to configure the MassEntity based on their parameters (e.g. Add fragments)
```

<a id="sym-665768"></a>

## USmartObjectMassBehaviorDefinition::Deactivate

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectBehaviorDefinition.h, строка 49 · prototype

```
UE_API void USmartObjectMassBehaviorDefinition::Deactivate(FMassCommandBuffer & CommandBuffer,const FMassBehaviorEntityContext & EntityContext) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665683)

Комментарий исходника

```
This virtual method allows subclasses to update the MassEntity on interaction deactivation (e.g. Remove fragments)
```

<a id="sym-665769"></a>

## FMassSmartObjectHandler::FMassSmartObjectHandler

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectHandler.h, строка 34 · function

```
FMassSmartObjectHandler::FMassSmartObjectHandler(FMassExecutionContext & InExecutionContext,USmartObjectSubsystem & InSmartObjectSubsystem,UMassSignalSubsystem & InSignalSubsystem)
```

AST · строки 34–39

```
35 Инициализирует — : ExecutionContext(InExecutionContext) , SmartObjectSubsystem(InSmartObjectSubsystem) , SignalSubsystem(InSignalSubsystem)
38 Пустое тело функции.
```

<a id="sym-665770"></a>

## FMassSmartObjectHandler::FMassSmartObjectHandler

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectHandler.h, строка 42 · function

```
FMassSmartObjectHandler::FMassSmartObjectHandler(FMassEntityManager & InEntityManager,FMassExecutionContext & InExecutionContext,USmartObjectSubsystem & InSmartObjectSubsystem,UMassSignalSubsystem & InSignalSubsystem)
```

AST · строки 42–45

```
43 Инициализирует — : FMassSmartObjectHandler(InExecutionContext, InSmartObjectSubsystem, InSignalSubsystem)
44 Пустое тело функции.
```

<a id="sym-665771"></a>

## FMassSmartObjectHandler::FindCandidatesAsync

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectHandler.h, строка 56 · prototype

```
UE_API FMassSmartObjectRequestID FMassSmartObjectHandler::FindCandidatesAsync(const FMassEntityHandle RequestingEntity,const FGameplayTagContainer & UserTags,const FGameplayTagQuery & ActivityRequirements,const FVector & Location) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665686)

Комментарий исходника

```
Creates an async request to build a list of compatible smart objects
around the provided location. The caller must poll using the request id
to know when the reservation can be done.
@param RequestingEntity Entity requesting the candidates list
@param Location The center of the query
@return Request identifier that can be used to try claiming a result once available
```

<a id="sym-665772"></a>

## FMassSmartObjectHandler::FindCandidatesAsync

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectHandler.h, строка 67 · prototype

```
UE_API FMassSmartObjectRequestID FMassSmartObjectHandler::FindCandidatesAsync(const FMassEntityHandle RequestingEntity,const FGameplayTagContainer & UserTags,const FGameplayTagQuery & ActivityRequirements,const FZoneGraphCompactLaneLocation & LaneLocation) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665687)

Комментарий исходника

```
Creates an async request to build a list of compatible smart objects
around the provided lane location. The caller must poll using the request id
to know when the reservation can be done.
@param RequestingEntity Entity requesting the candidates list
@param LaneLocation The lane location as reference for the query
@return Request identifier that can be used to try claiming a result once available
```

<a id="sym-665773"></a>

## FMassSmartObjectHandler::FindCandidatesAsync

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectHandler.h, строка 77 · prototype

```
UE_API FMassSmartObjectRequestID FMassSmartObjectHandler::FindCandidatesAsync(const FMassEntityHandle RequestingEntity,UE::Mass::SmartObject::FFindCandidatesParameters && Parameters) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665688)

Комментарий исходника

```
Creates an async request to build a list of compatible smart objects
using the provided set of parameters. The caller must poll using the request id
to know when the reservation can be done.
@param RequestingEntity Entity requesting the candidates list
@param Parameters All parameters of the query
@return Request identifier that can be used to try claiming a result once available
```

<a id="sym-665774"></a>

## FMassSmartObjectHandler::GetRequestCandidates

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectHandler.h, строка 85 · prototype

```
UE_API const FMassSmartObjectCandidateSlots * FMassSmartObjectHandler::GetRequestCandidates(const FMassSmartObjectRequestID & RequestID) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665689)

Комментарий исходника

```
Provides the result of a previously created request from FindCandidatesAsync to indicate if it has been processed
and the results can be used by ClaimCandidate.
@param RequestID A valid request identifier (method will ensure otherwise)
@return The current request's result, nullptr if request not ready yet.
```

<a id="sym-665775"></a>

## FMassSmartObjectHandler::RemoveRequest

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectHandler.h, строка 91 · prototype

```
UE_API void FMassSmartObjectHandler::RemoveRequest(const FMassSmartObjectRequestID & RequestID) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665690)

Комментарий исходника

```
Deletes the request associated to the specified identifier
@param RequestID A valid request identifier (method will ensure otherwise)
```

<a id="sym-665776"></a>

## FMassSmartObjectHandler::ClaimCandidate

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectHandler.h, строка 101 · prototype

```
UE_API FSmartObjectClaimHandle FMassSmartObjectHandler::ClaimCandidate(const FMassEntityHandle Entity,FMassSmartObjectUserFragment & User,const FMassSmartObjectCandidateSlots & Candidates,ESmartObjectClaimPriority ClaimPriority=ESmartObjectClaimPriority::Normal) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665691)

Комментарий исходника

```
Claims the first available smart object from the provided candidates.
@param Entity MassEntity associated to the user fragment
@param User Fragment of the user claiming
@param Candidates Candidate slots to choose from.
@param ClaimPriority Claim priority, a slot claimed at lower priority can be claimed by higher priority (unless already in use).
@return Whether the slot has been successfully claimed or not
```

<a id="sym-665777"></a>

## FMassSmartObjectHandler::ClaimSmartObject

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectHandler.h, строка 112 · prototype

```
UE_API FSmartObjectClaimHandle FMassSmartObjectHandler::ClaimSmartObject(const FMassEntityHandle Entity,FMassSmartObjectUserFragment & User,const FSmartObjectRequestResult & RequestResult,ESmartObjectClaimPriority ClaimPriority=ESmartObjectClaimPriority::Normal) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665692)

Комментарий исходника

```
Claims the first available slot holding any type of USmartObjectMassBehaviorDefinition in the smart object
associated to the provided identifier.
@param Entity MassEntity associated to the user fragment
@param User Fragment of the user claiming
@param RequestResult A valid smart object request result (method will ensure otherwise)
@param ClaimPriority Claim priority, a slot claimed at lower priority can be claimed by higher priority (unless already in use).
@return Whether the slot has been successfully claimed or not
```

<a id="sym-665778"></a>

## FMassSmartObjectHandler::StartUsingSmartObject

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectHandler.h, строка 122 · prototype

```
UE_API bool FMassSmartObjectHandler::StartUsingSmartObject(const FMassEntityHandle Entity,FMassSmartObjectUserFragment & User,const FSmartObjectClaimHandle ClaimHandle) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665693)

Комментарий исходника

```
Activates the mass gameplay behavior associated to the previously claimed smart object.
@param Entity MassEntity associated to the user fragment
@param User Fragment of the user claiming
@param ClaimHandle claimed smart object slot to use.
@param Transform Fragment holding the transform of the user claiming
@return Whether the slot has been successfully claimed or not
```

<a id="sym-665779"></a>

## FMassSmartObjectHandler::StopUsingSmartObject

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectHandler.h, строка 130 · prototype

```
UE_API void FMassSmartObjectHandler::StopUsingSmartObject(const FMassEntityHandle Entity,FMassSmartObjectUserFragment & User,const EMassSmartObjectInteractionStatus NewStatus) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665694)

Комментарий исходника

```
Deactivates the mass gameplay behavior started using StartUsingSmartObject.
@param Entity MassEntity associated to the user fragment
@param User Fragment of the user claiming
@param NewStatus Reason of the deactivation.
```

<a id="sym-665780"></a>

## FMassSmartObjectHandler::ReleaseSmartObject

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectHandler.h, строка 138 · prototype

```
UE_API void FMassSmartObjectHandler::ReleaseSmartObject(const FMassEntityHandle Entity,FMassSmartObjectUserFragment & User,const FSmartObjectClaimHandle ClaimHandle) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665695)

Комментарий исходника

```
Releases a claimed/in-use smart object and update user fragment.
@param Entity MassEntity associated to the user fragment
@param User Fragment of the user claiming
@param ClaimHandle claimed smart object slot to release.
```

<a id="sym-665781"></a>

## UMassSmartObjectCandidatesFinderProcessor::UMassSmartObjectCandidatesFinderProcessor

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectProcessor.h, строка 22 · prototype

```
UE_API UMassSmartObjectCandidatesFinderProcessor::UMassSmartObjectCandidatesFinderProcessor()
```

[Разбор связанной реализации](symbols-0666.md#sym-665697)

<a id="sym-665782"></a>

## UMassSmartObjectCandidatesFinderProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectProcessor.h, строка 25 · prototype

```
UE_API void UMassSmartObjectCandidatesFinderProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0666.md#sym-665696)

<a id="sym-665783"></a>

## UMassSmartObjectCandidatesFinderProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectProcessor.h, строка 26 · prototype

```
UE_API void UMassSmartObjectCandidatesFinderProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0666.md#sym-665698)

<a id="sym-665784"></a>

## UMassSmartObjectTimedBehaviorProcessor::UMassSmartObjectTimedBehaviorProcessor

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectProcessor.h, строка 45 · prototype

```
UE_API UMassSmartObjectTimedBehaviorProcessor::UMassSmartObjectTimedBehaviorProcessor()
```

[Разбор связанной реализации](symbols-0666.md#sym-665706)

<a id="sym-665785"></a>

## UMassSmartObjectTimedBehaviorProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectProcessor.h, строка 48 · prototype

```
UE_API void UMassSmartObjectTimedBehaviorProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0666.md#sym-665707)

<a id="sym-665786"></a>

## UMassSmartObjectTimedBehaviorProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectProcessor.h, строка 49 · prototype

```
UE_API void UMassSmartObjectTimedBehaviorProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0666.md#sym-665705)

<a id="sym-665787"></a>

## UMassSmartObjectUserFragmentDeinitializer::UMassSmartObjectUserFragmentDeinitializer

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectProcessor.h, строка 60 · prototype

```
UMassSmartObjectUserFragmentDeinitializer::UMassSmartObjectUserFragmentDeinitializer()
```

[Разбор связанной реализации](symbols-0666.md#sym-665709)

<a id="sym-665788"></a>

## UMassSmartObjectUserFragmentDeinitializer::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectProcessor.h, строка 63 · prototype

```
UE_API void UMassSmartObjectUserFragmentDeinitializer::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0666.md#sym-665710)

<a id="sym-665789"></a>

## UMassSmartObjectUserFragmentDeinitializer::Execute

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectProcessor.h, строка 64 · prototype

```
UE_API void UMassSmartObjectUserFragmentDeinitializer::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0666.md#sym-665711)

<a id="sym-665790"></a>

## UE::Mass::SmartObject::UMRUSlotsProcessor::UMRUSlotsProcessor

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectProcessor.h, строка 78 · prototype

```
UE_API UE::Mass::SmartObject::UMRUSlotsProcessor::UMRUSlotsProcessor()
```

[Разбор связанной реализации](symbols-0666.md#sym-665714)

<a id="sym-665791"></a>

## UE::Mass::SmartObject::UMRUSlotsProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectProcessor.h, строка 81 · prototype

```
UE_API void UE::Mass::SmartObject::UMRUSlotsProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0666.md#sym-665715)

<a id="sym-665792"></a>

## UE::Mass::SmartObject::UMRUSlotsProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectProcessor.h, строка 82 · prototype

```
UE_API void UE::Mass::SmartObject::UMRUSlotsProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0666.md#sym-665713)

<a id="sym-665793"></a>

## UMassSmartObjectInitializerBase::UMassSmartObjectInitializerBase

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectRegistration.h, строка 44 · prototype

```
UMassSmartObjectInitializerBase::UMassSmartObjectInitializerBase()
```

[Разбор связанной реализации](symbols-0666.md#sym-665717)

<a id="sym-665794"></a>

## UMassSmartObjectInitializerBase::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectRegistration.h, строка 47 · prototype

```
void UMassSmartObjectInitializerBase::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0666.md#sym-665718)

<a id="sym-665795"></a>

## UMassSmartObjectInitializerBase::Execute

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectRegistration.h, строка 48 · prototype

```
void UMassSmartObjectInitializerBase::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0666.md#sym-665719)

<a id="sym-665796"></a>

## UMassSmartObjectDeinitializerBase::UMassSmartObjectDeinitializerBase

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectRegistration.h, строка 65 · prototype

```
UMassSmartObjectDeinitializerBase::UMassSmartObjectDeinitializerBase()
```

[Разбор связанной реализации](symbols-0666.md#sym-665721)

<a id="sym-665797"></a>

## UMassSmartObjectDeinitializerBase::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectRegistration.h, строка 68 · prototype

```
void UMassSmartObjectDeinitializerBase::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0666.md#sym-665722)

<a id="sym-665798"></a>

## UMassSmartObjectDeinitializerBase::Execute

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectRegistration.h, строка 69 · prototype

```
void UMassSmartObjectDeinitializerBase::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0666.md#sym-665723)

<a id="sym-665799"></a>

## UMassActiveSmartObjectInitializer::UMassActiveSmartObjectInitializer

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectRegistration.h, строка 83 · prototype

```
UMassActiveSmartObjectInitializer::UMassActiveSmartObjectInitializer()
```

[Разбор связанной реализации](symbols-0666.md#sym-665725)

<a id="sym-665800"></a>

## UMassActiveSmartObjectDeinitializer::UMassActiveSmartObjectDeinitializer

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectRegistration.h, строка 95 · prototype

```
UMassActiveSmartObjectDeinitializer::UMassActiveSmartObjectDeinitializer()
```

[Разбор связанной реализации](symbols-0666.md#sym-665726)

<a id="sym-665801"></a>

## UMassActorInstanceHandleInitializer::UMassActorInstanceHandleInitializer

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectRegistration.h, строка 106 · prototype

```
UMassActorInstanceHandleInitializer::UMassActorInstanceHandleInitializer()
```

[Разбор связанной реализации](symbols-0666.md#sym-665727)

<a id="sym-665802"></a>

## UMassActorInstanceHandleDeinitializer::UMassActorInstanceHandleDeinitializer

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectRegistration.h, строка 118 · prototype

```
UMassActorInstanceHandleDeinitializer::UMassActorInstanceHandleDeinitializer()
```

[Разбор связанной реализации](symbols-0666.md#sym-665728)

<a id="sym-665803"></a>

## UMassActiveSmartObjectSignalProcessor::UMassActiveSmartObjectSignalProcessor

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectRegistration.h, строка 135 · prototype

```
UMassActiveSmartObjectSignalProcessor::UMassActiveSmartObjectSignalProcessor()
```

[Разбор связанной реализации](symbols-0666.md#sym-665729)

<a id="sym-665804"></a>

## UMassActiveSmartObjectSignalProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectRegistration.h, строка 138 · prototype

```
void UMassActiveSmartObjectSignalProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0666.md#sym-665730)

<a id="sym-665805"></a>

## UMassActiveSmartObjectSignalProcessor::InitializeInternal

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectRegistration.h, строка 139 · prototype

```
void UMassActiveSmartObjectSignalProcessor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0666.md#sym-665731)

<a id="sym-665806"></a>

## UMassActiveSmartObjectSignalProcessor::SignalEntities

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectRegistration.h, строка 140 · prototype

```
void UMassActiveSmartObjectSignalProcessor::SignalEntities(FMassEntityManager & EntityManager,FMassExecutionContext & Context,FMassSignalNameLookup &)
```

[Разбор связанной реализации](symbols-0666.md#sym-665732)

<a id="sym-665807"></a>

## FSmartObjectCandidateSlot::FSmartObjectCandidateSlot

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectRequest.h, строка 24 · prototype

```
FSmartObjectCandidateSlot::FSmartObjectCandidateSlot()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-665808"></a>

## FSmartObjectCandidateSlot::FSmartObjectCandidateSlot

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectRequest.h, строка 25 · function

```
FSmartObjectCandidateSlot::FSmartObjectCandidateSlot(const FSmartObjectRequestResult InResult,const float InCost)
```

AST · строки 25–25

```
25 Инициализирует — : Result(InResult), Cost(InCost)
25 Пустое тело функции.
```

<a id="sym-665809"></a>

## FMassSmartObjectRequestID::FMassSmartObjectRequestID

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectRequest.h, строка 43 · prototype

```
FMassSmartObjectRequestID::FMassSmartObjectRequestID()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-665810"></a>

## FMassSmartObjectRequestID::FMassSmartObjectRequestID

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectRequest.h, строка 44 · function

```
FMassSmartObjectRequestID::FMassSmartObjectRequestID(const FMassEntityHandle InEntity)
```

AST · строки 44–44

```
44 Инициализирует — : Entity(InEntity)
44 Пустое тело функции.
```

<a id="sym-665811"></a>

## FMassSmartObjectRequestID::IsSet

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectRequest.h, строка 46 · function

```
bool FMassSmartObjectRequestID::IsSet() const
```

Возвращает результат Entity.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает Entity.IsSet()
```

<a id="sym-665812"></a>

## FMassSmartObjectRequestID::Reset

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectRequest.h, строка 47 · function

```
void FMassSmartObjectRequestID::Reset()
```

Передаёт управление Entity.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–47

```
47 Вызывает Entity.Reset()
```

<a id="sym-665813"></a>

## FMassSmartObjectRequestID::operator FMassEntityHandle

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectRequest.h, строка 49 · function

```
FMassSmartObjectRequestID::operator FMassEntityHandle() const
```

Границы Ctags · строки 49–49

```
49 Возвращает Entity
```

<a id="sym-665814"></a>

## FMassSmartObjectCandidateSlots::Reset

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectRequest.h, строка 64 · function

```
void FMassSmartObjectCandidateSlots::Reset()
```

Выполняет присваивание NumSlots из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в NumSlots значение 0
```

<a id="sym-665815"></a>

## FMassSmartObjectCandidateSlots::ExportTextItem

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectRequest.h, строка 70 · prototype

```
bool FMassSmartObjectCandidateSlots::ExportTextItem(FString & ValueStr,const FMassSmartObjectCandidateSlots & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665816)

Комментарий исходника

```
~ For StructOpsTypeTraits
```

<a id="sym-665816"></a>

## FMassSmartObjectCandidateSlots::ExportTextItem

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectRequest.h, строка 79 · function

```
bool FMassSmartObjectCandidateSlots::ExportTextItem(FString & ValueStr,const FMassSmartObjectCandidateSlots & DefaultValue,UObject * Parent,const int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 79–89

```
81 Цикл — for (int32 SlotIndex = 0; SlotIndex < NumSlots; SlotIndex++)
83   Объявляет — const FSmartObjectCandidateSlot& Slot = Slots[SlotIndex];
84   Вызывает FSmartObjectCandidateSlot::StaticStruct()->ExportText(ValueStr, &Slot, &Slot, Parent, PortFlags, ExportRootScope)
87 Объявляет — constexpr bool bSkipGenericExport = false;
88 Возвращает bSkipGenericExport
```

<a id="sym-665817"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectSettings.h, строка 13 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnAnnotationSettingsChanged)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAnnotationSettingsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-665818"></a>

## UMassSmartObjectSettings::PostEditChangeChainProperty

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectSettings.h, строка 71 · prototype

```
UE_API void UMassSmartObjectSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0666.md#sym-665735)

<a id="sym-665819"></a>

## FSmartObjectMassEntityUserData::FSmartObjectMassEntityUserData

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectTypes.h, строка 68 · prototype

```
FSmartObjectMassEntityUserData::FSmartObjectMassEntityUserData()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-665820"></a>

## FSmartObjectMassEntityUserData::FSmartObjectMassEntityUserData

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectTypes.h, строка 69 · function

```
FSmartObjectMassEntityUserData::FSmartObjectMassEntityUserData(const FMassEntityHandle InEntityHandle)
```

AST · строки 69–69

```
69 Инициализирует — : UserEntity(InEntityHandle)
69 Пустое тело функции.
```

<a id="sym-665821"></a>

## UE::Mass::SmartObject::FMRUSlots::Reset

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectTypes.h, строка 103 · function

```
void UE::Mass::SmartObject::FMRUSlots::Reset()
```

Выполняет присваивание NumSlots из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–106

```
105 Записывает в NumSlots значение 0
```

<a id="sym-665822"></a>

## UE::Mass::SmartObject::FMRUSlots::Push

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectTypes.h, строка 108 · prototype

```
UE_API void UE::Mass::SmartObject::FMRUSlots::Push(const FSmartObjectSlotHandle & ClaimedSlot)
```

[Разбор связанной реализации](symbols-0666.md#sym-665736)

<a id="sym-665823"></a>

## UE::Mass::SmartObject::FMRUSlots::AppendTo

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectTypes.h, строка 109 · prototype

```
UE_API void UE::Mass::SmartObject::FMRUSlots::AppendTo(TArray<FSmartObjectSlotHandle> & OutSlots) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665737)

<a id="sym-665824"></a>

## UMassSmartObjectUserTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/MassSmartObjectUserTrait.h, строка 20 · prototype

```
UE_API void UMassSmartObjectUserTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665738)

<a id="sym-665825"></a>

## FSmartObjectLaneLocation::FSmartObjectLaneLocation

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/SmartObjectZoneAnnotations.h, строка 22 · prototype

```
FSmartObjectLaneLocation::FSmartObjectLaneLocation()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-665826"></a>

## FSmartObjectLaneLocation::FSmartObjectLaneLocation

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/SmartObjectZoneAnnotations.h, строка 23 · function

```
FSmartObjectLaneLocation::FSmartObjectLaneLocation(const FSmartObjectHandle InObjectHandle,const int32 InLaneIndex,const float InDistanceAlongLane)
```

AST · строки 23–28

```
24 Инициализирует — : ObjectHandle(InObjectHandle) , LaneIndex(InLaneIndex) , DistanceAlongLane(InDistanceAlongLane)
27 Пустое тело функции.
```

<a id="sym-665827"></a>

## FSmartObjectAnnotationData::IsValid

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/SmartObjectZoneAnnotations.h, строка 60 · function

```
bool FSmartObjectAnnotationData::IsValid() const
```

Возвращает результат DataHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает DataHandle.IsValid()
```

<a id="sym-665828"></a>

## FSmartObjectAnnotationData::Reset

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/SmartObjectZoneAnnotations.h, строка 63 · function

```
void FSmartObjectAnnotationData::Reset()
```

AST · строки 63–70

```
65 Записывает в DataHandle значение {}
66 Вызывает AffectedLanes.Reset()
67 Вызывает SmartObjectLaneLocations.Reset()
68 Вызывает SmartObjectToLaneLocationIndexLookup.Reset()
69 Вызывает LaneToLaneLocationIndicesLookup.Reset()
```

<a id="sym-665829"></a>

## USmartObjectZoneAnnotations::GetAnnotationData

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/SmartObjectZoneAnnotations.h, строка 100 · prototype

```
UE_API const FSmartObjectAnnotationData * USmartObjectZoneAnnotations::GetAnnotationData(FZoneGraphDataHandle DataHandle) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665751)

<a id="sym-665830"></a>

## USmartObjectZoneAnnotations::GetSmartObjectLaneLocation

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/SmartObjectZoneAnnotations.h, строка 101 · prototype

```
UE_API TOptional<FSmartObjectLaneLocation> USmartObjectZoneAnnotations::GetSmartObjectLaneLocation(const FZoneGraphDataHandle DataHandle,const FSmartObjectHandle SmartObjectHandle) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665752)

<a id="sym-665831"></a>

## USmartObjectZoneAnnotations::ApplyComponentInstanceData

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/SmartObjectZoneAnnotations.h, строка 102 · prototype

```
UE_API void USmartObjectZoneAnnotations::ApplyComponentInstanceData(FSmartObjectZoneAnnotationsInstanceData * InstanceData)
```

[Разбор связанной реализации](symbols-0666.md#sym-665753)

<a id="sym-665832"></a>

## USmartObjectZoneAnnotations::GetSmartObjectAnnotations

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/SmartObjectZoneAnnotations.h, строка 104 · function

```
TConstArrayView<FSmartObjectAnnotationData> USmartObjectZoneAnnotations::GetSmartObjectAnnotations() const
```

AST · строки 104–107

```
106 Возвращает SmartObjectAnnotationDataArray
```

<a id="sym-665833"></a>

## USmartObjectZoneAnnotations::PostSubsystemsInitialized

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/SmartObjectZoneAnnotations.h, строка 110 · prototype

```
UE_API void USmartObjectZoneAnnotations::PostSubsystemsInitialized()
```

[Разбор связанной реализации](symbols-0666.md#sym-665743)

<a id="sym-665834"></a>

## USmartObjectZoneAnnotations::GetAnnotationTags

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/SmartObjectZoneAnnotations.h, строка 111 · prototype

```
UE_API FZoneGraphTagMask USmartObjectZoneAnnotations::GetAnnotationTags() const
```

[Разбор связанной реализации](symbols-0666.md#sym-665750)

<a id="sym-665835"></a>

## USmartObjectZoneAnnotations::TickAnnotation

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/SmartObjectZoneAnnotations.h, строка 112 · prototype

```
UE_API void USmartObjectZoneAnnotations::TickAnnotation(const float DeltaTime,FZoneGraphAnnotationTagContainer & BehaviorTagContainer)
```

[Разбор связанной реализации](symbols-0666.md#sym-665754)

<a id="sym-665836"></a>

## USmartObjectZoneAnnotations::GetComponentInstanceData

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/SmartObjectZoneAnnotations.h, строка 114 · prototype

```
UE_API TStructOnScope<FActorComponentInstanceData> USmartObjectZoneAnnotations::GetComponentInstanceData() const
```

[Разбор связанной реализации](symbols-0666.md#sym-665755)

<a id="sym-665837"></a>

## USmartObjectZoneAnnotations::PostZoneGraphDataAdded

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/SmartObjectZoneAnnotations.h, строка 116 · prototype

```
UE_API void USmartObjectZoneAnnotations::PostZoneGraphDataAdded(const AZoneGraphData & ZoneGraphData)
```

[Разбор связанной реализации](symbols-0666.md#sym-665748)

<a id="sym-665838"></a>

## USmartObjectZoneAnnotations::PreZoneGraphDataRemoved

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/SmartObjectZoneAnnotations.h, строка 117 · prototype

```
UE_API void USmartObjectZoneAnnotations::PreZoneGraphDataRemoved(const AZoneGraphData & ZoneGraphData)
```

[Разбор связанной реализации](symbols-0666.md#sym-665749)

<a id="sym-665839"></a>

## USmartObjectZoneAnnotations::DebugDraw

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/SmartObjectZoneAnnotations.h, строка 120 · prototype

```
UE_API void USmartObjectZoneAnnotations::DebugDraw(FZoneGraphAnnotationSceneProxy * DebugProxy)
```

[Разбор связанной реализации](symbols-0666.md#sym-665756)

<a id="sym-665840"></a>

## USmartObjectZoneAnnotations::PostEditChangeChainProperty

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/SmartObjectZoneAnnotations.h, строка 136 · prototype

```
UE_API void USmartObjectZoneAnnotations::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0666.md#sym-665759)

<a id="sym-665841"></a>

## USmartObjectZoneAnnotations::OnUnregister

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/SmartObjectZoneAnnotations.h, строка 137 · prototype

```
UE_API void USmartObjectZoneAnnotations::OnUnregister()
```

[Разбор связанной реализации](symbols-0666.md#sym-665758)

<a id="sym-665842"></a>

## USmartObjectZoneAnnotations::RebuildForSingleGraph

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/SmartObjectZoneAnnotations.h, строка 139 · prototype

```
UE_API void USmartObjectZoneAnnotations::RebuildForSingleGraph(FSmartObjectAnnotationData & Data,const FZoneGraphStorage & Storage)
```

[Разбор связанной реализации](symbols-0666.md#sym-665760)

<a id="sym-665843"></a>

## USmartObjectZoneAnnotations::RebuildForAllGraphs

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/SmartObjectZoneAnnotations.h, строка 140 · prototype

```
UE_API void USmartObjectZoneAnnotations::RebuildForAllGraphs()
```

[Разбор связанной реализации](symbols-0666.md#sym-665762)

<a id="sym-665844"></a>

## USmartObjectZoneAnnotations::Serialize

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/SmartObjectZoneAnnotations.h, строка 149 · prototype

```
UE_API void USmartObjectZoneAnnotations::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0666.md#sym-665757)

<a id="sym-665845"></a>

## FSmartObjectZoneAnnotationsInstanceData::FSmartObjectZoneAnnotationsInstanceData

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/SmartObjectZoneAnnotations.h, строка 165 · prototype

```
FSmartObjectZoneAnnotationsInstanceData::FSmartObjectZoneAnnotationsInstanceData()
```

Явное объявление · строки 165–165

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-665846"></a>

## FSmartObjectZoneAnnotationsInstanceData::FSmartObjectZoneAnnotationsInstanceData

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/SmartObjectZoneAnnotations.h, строка 166 · function

```
FSmartObjectZoneAnnotationsInstanceData::FSmartObjectZoneAnnotationsInstanceData(const USmartObjectZoneAnnotations * SourceComponent)
```

AST · строки 166–169

```
167 Инициализирует — : FActorComponentInstanceData(SourceComponent) , SmartObjectAnnotations(SourceComponent->GetSmartObjectAnnotations())
169 Пустое тело функции.
```

<a id="sym-665847"></a>

## FSmartObjectZoneAnnotationsInstanceData::~FSmartObjectZoneAnnotationsInstanceData

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/SmartObjectZoneAnnotations.h, строка 171 · prototype

```
FSmartObjectZoneAnnotationsInstanceData::~FSmartObjectZoneAnnotationsInstanceData()
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-665848"></a>

## FSmartObjectZoneAnnotationsInstanceData::ContainsData

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/SmartObjectZoneAnnotations.h, строка 173 · function

```
bool FSmartObjectZoneAnnotationsInstanceData::ContainsData() const
```

AST · строки 173–176

```
175 Возвращает SmartObjectAnnotations.Num() || Super::ContainsData()
```

<a id="sym-665849"></a>

## FSmartObjectZoneAnnotationsInstanceData::ApplyToComponent

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/Public/SmartObjectZoneAnnotations.h, строка 178 · function

```
void FSmartObjectZoneAnnotationsInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

AST · строки 178–186

```
180 Вызывает Super::ApplyToComponent(Component, CacheApplyPhase)
182 Если (CacheApplyPhase == ECacheApplyPhase::PostUserConstructionScript)
184   Вызывает CastChecked<USmartObjectZoneAnnotations>(Component)->ApplyComponentInstanceData(this)
```

<a id="sym-665850"></a>

## UMassCreatedBySpawnerTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Internal/MassSpawnerInternalTypes.cpp, строка 9 · function

```
void UMassCreatedBySpawnerTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 9–12

```
11 Вызывает BuildContext.AddFragment<FMassCreatedBySpawner>()
```

<a id="sym-665851"></a>

## UMassCreatedBySpawnerTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Internal/MassSpawnerInternalTypes.h, строка 19 · prototype

```
void UMassCreatedBySpawnerTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665850)

<a id="sym-665852"></a>

## UMassAssortedFragmentsTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassAssortedFragmentsTrait.cpp, строка 9 · function

```
void UMassAssortedFragmentsTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 9–40

```
11 Перебор — for (const FInstancedStruct& Fragment : Fragments)
13   Если (Fragment.IsValid())
15     Объявляет — const UScriptStruct* Type = Fragment.GetScriptStruct();
16     Вызывает CA_ASSUME(Type)
17     Если (UE::Mass::IsA<FMassFragment>(Type))
19       Вызывает BuildContext.AddFragment(Fragment)
21     Иначе
23       Вызывает UE_LOGF(LogMass, Error, "Struct type %ls is not a child of FMassFragment", *GetPathNameSafe(Type))
28 Перебор — for (const FInstancedStruct& Tag : Tags)
30   Объявляет — const UScriptStruct* Type = Tag.GetScriptStruct();
31   Если (UE::Mass::IsA<FMassTag>(Type))
33     Вызывает BuildContext.AddTag(Type)
35   Иначе
37     Вызывает UE_LOGF(LogMass, Error, "Struct type %ls is not a child of FMassTag", *GetPathNameSafe(Type))
```

<a id="sym-665853"></a>

## FMassEntityConfig::FMassEntityConfig

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityConfigAsset.cpp, строка 25 · function

```
FMassEntityConfig::FMassEntityConfig()
```

AST · строки 25–28

```
27 Записывает в ConfigGuid значение FGuid::NewGuid()
```

<a id="sym-665854"></a>

## FMassEntityConfig::FMassEntityConfig

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityConfigAsset.cpp, строка 30 · function

```
FMassEntityConfig::FMassEntityConfig(UObject & InOwner)
```

AST · строки 30–34

```
31 Инициализирует — : ConfigOwner(&InOwner)
33 Записывает в ConfigGuid значение FGuid::NewDeterministicGuid(InOwner.GetPathName())
```

<a id="sym-665855"></a>

## FMassEntityConfig::FindTraitInternal

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityConfigAsset.cpp, строка 36 · function

```
UMassEntityTraitBase * FMassEntityConfig::FindTraitInternal(TSubclassOf<UMassEntityTraitBase> TraitClass,const bool bExactMatch) const
```

AST · строки 36–64

```
38 Объявляет — TArray<const UMassEntityConfigAsset*, TInlineAllocator<8>> Visited;
39 Цикл — for (const FMassEntityConfig* Current = this; Current != nullptr; )
41   Перебор — for (const TObjectPtr<UMassEntityTraitBase>& Trait : Current->Traits)
43     Если (Trait && (bExactMatch ? Trait->GetClass() == TraitClass : Trait->IsA(TraitClass)))
45       Возвращает Trait
49   Объявляет — const UMassEntityConfigAsset* NextParent = Current->Parent;
50   Если (NextParent == nullptr)
52     Выходит из ближайшего цикла или switch — break;
54   Если (Visited.Contains(NextParent))
56     Вызывает UE_VLOG(Current->ConfigOwner, LogMassSpawner, Error, TEXT("%s: Encountered %s as parent second time (Infinite loop) while searching for trait %s") , *GetNameSafe(Current->ConfigOwner), *GetNameSafe(NextParent), *GetNameSafe(TraitClass.Get()))
58     Выходит из ближайшего цикла или switch — break;
60   Вызывает Visited.Add(NextParent)
61   Записывает в Current значение &NextParent->GetConfig()
63 Возвращает nullptr
```

<a id="sym-665856"></a>

## FMassEntityConfig::GetOrCreateEntityTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityConfigAsset.cpp, строка 66 · function

```
const FMassEntityTemplate & FMassEntityConfig::GetOrCreateEntityTemplate(const UWorld & World) const
```

Границы Ctags · строки 66–93

```
68 Объявляет — FMassEntityTemplateID TemplateID;
69 Если (const FMassEntityTemplate* ExistingTemplate = GetEntityTemplateInternal(World, TemplateID))
71   Возвращает *ExistingTemplate
74 Объявляет — UMassSpawnerSubsystem* SpawnerSystem = UWorld::GetSubsystem<UMassSpawnerSubsystem>(&World);
75 Вызывает check(SpawnerSystem)
76 Объявляет — FMassEntityTemplateRegistry& TemplateRegistry = SpawnerSystem->GetMutableTemplateRegistryInstance();
83 Объявляет — FMassEntityTemplateData TemplateData;
84 Объявляет — FMassEntityTemplateBuildContext BuildContext(TemplateData, TemplateID);
86 Объявляет — TArray<UMassEntityTraitBase*> CombinedTraits;
87 Вызывает GetCombinedTraits(CombinedTraits)
89 Вызывает BuildContext.BuildFromTraits(CombinedTraits, World)
90 Вызывает BuildContext.SetTemplateName(GetNameSafe(ConfigOwner))
92 Возвращает TemplateRegistry.FindOrAddTemplate(TemplateID, MoveTemp(TemplateData)).Get()
```

<a id="sym-665857"></a>

## FMassEntityConfig::DestroyEntityTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityConfigAsset.cpp, строка 95 · function

```
void FMassEntityConfig::DestroyEntityTemplate(const UWorld & World) const
```

AST · строки 95–120

```
97 Объявляет — FMassEntityTemplateID TemplateID;
98 Объявляет — const FMassEntityTemplate* Template = GetEntityTemplateInternal(World, TemplateID);
99 Если (Template == nullptr)
101   Завершает вызов без значения
104 Объявляет — UMassSpawnerSubsystem* SpawnerSystem = UWorld::GetSubsystem<UMassSpawnerSubsystem>(&World);
105 Вызывает check(SpawnerSystem)
106 Объявляет — FMassEntityTemplateRegistry& TemplateRegistry = SpawnerSystem->GetMutableTemplateRegistryInstance();
108 Объявляет — TArray<UMassEntityTraitBase*> CombinedTraits;
109 Вызывает GetCombinedTraits(CombinedTraits)
111 Перебор — for (const UMassEntityTraitBase* Trait : CombinedTraits)
113   Вызывает check(Trait)
114   Вызывает Trait->DestroyTemplate(World)
119 Вызывает TemplateRegistry.DestroyTemplate(TemplateID)
```

<a id="sym-665858"></a>

## FMassEntityConfig::GetEntityTemplateChecked

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityConfigAsset.cpp, строка 122 · function

```
const FMassEntityTemplate & FMassEntityConfig::GetEntityTemplateChecked(const UWorld & World) const
```

Границы Ctags · строки 122–128

```
124 Объявляет — FMassEntityTemplateID TemplateID;
125 Объявляет — const FMassEntityTemplate* ExistingTemplate = GetEntityTemplateInternal(World, TemplateID);
126 Вызывает check(ExistingTemplate)
127 Возвращает *ExistingTemplate
```

<a id="sym-665859"></a>

## FMassEntityConfig::GetEntityTemplateInternal

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityConfigAsset.cpp, строка 130 · function

```
const FMassEntityTemplate * FMassEntityConfig::GetEntityTemplateInternal(const UWorld & World,FMassEntityTemplateID & OutTemplateID) const
```

AST · строки 130–140

```
132 Объявляет — UMassSpawnerSubsystem* SpawnerSystem = UWorld::GetSubsystem<UMassSpawnerSubsystem>(&World);
133 Вызывает check(SpawnerSystem)
134 Объявляет — const FMassEntityTemplateRegistry& TemplateRegistry = SpawnerSystem->GetTemplateRegistryInstance();
137 Записывает в OutTemplateID значение FMassEntityTemplateIDFactory::Make(ConfigGuid)
138 Объявляет — const TSharedRef<FMassEntityTemplate>* TemplateFound = TemplateRegistry.FindTemplateFromTemplateID(OutTemplateID);
139 Возвращает TemplateFound ? &TemplateFound->Get() : nullptr
```

<a id="sym-665860"></a>

## FMassEntityConfig::GetCombinedTraits

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityConfigAsset.cpp, строка 142 · function

```
void FMassEntityConfig::GetCombinedTraits(TArray<UMassEntityTraitBase * > & OutTraits,FMassEntityTemplateBuildContext * BuildContext) const
```

AST · строки 142–148

```
144 Объявляет — TArray<const UObject*> Visited;
145 Вызывает OutTraits.Reset()
146 Вызывает Visited.Add(ConfigOwner)
147 Вызывает GetCombinedTraitsInternal(OutTraits, Visited, BuildContext)
```

<a id="sym-665861"></a>

## FMassEntityConfig::GetCombinedTraitsInternal

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityConfigAsset.cpp, строка 150 · function

```
void FMassEntityConfig::GetCombinedTraitsInternal(TArray<UMassEntityTraitBase * > & OutTraits,TArray<const UObject * > & Visited,FMassEntityTemplateBuildContext * BuildContext) const
```

AST · строки 150–201

```
152 Если (Parent)
154   Если (Visited.IndexOfByKey(Parent) != INDEX_NONE)
157     Объявляет — FString Path;
158     Перебор — for (const UObject* Object : Visited)
160       Обновляет Path операцией += с Object->GetName()
161       Обновляет Path операцией += с TEXT("/")
163     Вызывает UE_VLOG(ConfigOwner, LogMassSpawner, Error, TEXT("%s: Encountered %s as parent second time (Infinite loop). %s"), *GetNameSafe(ConfigOwner), *GetNameSafe(Parent), *Path)
165   Иначе
167     Вызывает Visited.Add(Parent)
168     Вызывает Parent->GetConfig().GetCombinedTraitsInternal(OutTraits, Visited, nullptr)
172 Перебор — for (UMassEntityTraitBase* Trait : Traits)
174   Если (!Trait)
176     Переходит к следующей итерации — continue;
179   Объявляет — const int32 Index = OutTraits.IndexOfByPredicate([Trait](const UMassEntityTraitBase* ExistingFeature) -> bool { return Trait->GetClass() == ExistingFeature->GetClass() // we allow duplicating trait's that are configured for different targets && static_cast<bool>(Trait->ValidTargetConfig & ExistingFeature->ValidTargetConfig); });
186   Если (Index != INDEX_NONE)
188     Вызывает UE_LOGF(LogMassSpawner, Warning, "%ls: Overriding %ls trait with another instance" , *GetNameSafe(ConfigOwner), *Trait->GetName())
190     Если (BuildContext)
192       Вызывает BuildContext->RegisterOverriddenTrait(Trait)
194     Записывает в OutTraits[Index] значение Trait
196   Иначе
198     Вызывает OutTraits.Add(Trait)
```

<a id="sym-665862"></a>

## FMassEntityConfig::GetCombinedTraitsInternal::__anon1bbe5da10102

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityConfigAsset.cpp, строка 180 · function

```
bool FMassEntityConfig::GetCombinedTraitsInternal::__anon1bbe5da10102(const UMassEntityTraitBase* ExistingFeature)
```

Лямбда AST · строки 180–184

```
179 Захват лямбды — [Trait]
181 Возвращает Trait->GetClass() == ExistingFeature->GetClass() // we allow duplicating trait's that are configured for different targets && static_cast<bool>(Trait->ValidTargetConfig & ExistingFeature->ValidTargetConfig)
```

<a id="sym-665863"></a>

## FMassEntityConfig::AddTrait

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityConfigAsset.cpp, строка 203 · function

```
void FMassEntityConfig::AddTrait(UMassEntityTraitBase & Trait)
```

Передаёт управление Traits.Add с аргументами &Trait. Сам вызов записан как отдельная инструкция.

AST · строки 203–206

```
205 Вызывает Traits.Add(&Trait)
```

<a id="sym-665864"></a>

## FMassEntityConfig::ValidateEntityTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityConfigAsset.cpp, строка 208 · function

```
bool FMassEntityConfig::ValidateEntityTemplate(const UWorld & World)
```

AST · строки 208–216

```
210 Объявляет — FMassEntityTemplateData Template;
211 Объявляет — FMassEntityTemplateBuildContext BuildContext(Template);
212 Объявляет — TArray<UMassEntityTraitBase*> CombinedTraits;
213 Вызывает GetCombinedTraits(CombinedTraits, &BuildContext)
215 Возвращает BuildContext.BuildFromTraits(CombinedTraits, World)
```

<a id="sym-665865"></a>

## FMassEntityConfig::PostDuplicate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityConfigAsset.cpp, строка 219 · function

```
void FMassEntityConfig::PostDuplicate(const bool bDuplicateForPIE)
```

AST · строки 219–225

```
221 Если (bDuplicateForPIE == false)
223   Вызывает ForceRegenerateGUID()
```

<a id="sym-665866"></a>

## FMassEntityConfig::ForceRegenerateGUID

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityConfigAsset.cpp, строка 227 · function

```
void FMassEntityConfig::ForceRegenerateGUID()
```

AST · строки 227–230

```
229 Записывает в ConfigGuid значение FGuid::NewGuid()
```

<a id="sym-665867"></a>

## FMassEntityConfig::FindMutableTrait

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityConfigAsset.cpp, строка 232 · function

```
UMassEntityTraitBase * FMassEntityConfig::FindMutableTrait(TSubclassOf<UMassEntityTraitBase> TraitClass,const bool bExactMatch)
```

Возвращает результат FindTraitInternal с аргументами TraitClass, bExactMatch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает FindTraitInternal(TraitClass, bExactMatch)
```

<a id="sym-665868"></a>

## UMassEntityConfigAsset::PostDuplicate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityConfigAsset.cpp, строка 242 · function

```
void UMassEntityConfigAsset::PostDuplicate(const bool bDuplicateForPIE)
```

AST · строки 242–247

```
244 Вызывает Super::PostDuplicate(bDuplicateForPIE)
246 Вызывает Config.PostDuplicate(bDuplicateForPIE)
```

<a id="sym-665869"></a>

## UMassEntityConfigAsset::ValidateEntityConfig

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityConfigAsset.cpp, строка 249 · function

```
void UMassEntityConfigAsset::ValidateEntityConfig()
```

AST · строки 249–265

```
251 Если (UWorld* EditorWorld = GEditor->GetEditorWorldContext().World())
253   Объявляет — FMessageLog MessageLog(UE::Mass::Editor::MessageLogPageName);
254   Вызывает MessageLog.NewPage(FText::FromName(UE::Mass::Editor::MessageLogPageName))
256   Если (Config.ValidateEntityTemplate(*EditorWorld))
258     Объявляет — FMassEditorNotification Notification;
259     Записывает в Notification.Message значение FText::FormatOrdered(LOCTEXT("MassEntityConfigAssetNoErrorsDetected", "There were no errors detected during validation of {0}") , FText::FromName(GetFName()))
261     Записывает в Notification.Severity значение EMessageSeverity::Info
262     Вызывает Notification.Show()
```

<a id="sym-665870"></a>

## UMassEntityConfigAsset::AddTrait

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityConfigAsset.cpp, строка 267 · function

```
UMassEntityTraitBase * UMassEntityConfigAsset::AddTrait(TSubclassOf<UMassEntityTraitBase> TraitClass)
```

AST · строки 267–283

```
269 Вызывает check(TraitClass)
271 Объявляет — UMassEntityTraitBase* TraitInstance = Config.FindMutableTrait(TraitClass, /*bExactMatch=*/true);
272 Если (TraitInstance == nullptr)
274   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ProcedurallyAddingTrait", "Adding a trait procedurally"));
276   Вызывает Modify()
278   Записывает в TraitInstance значение NewObject<UMassEntityTraitBase>(this, TraitClass, FName(), RF_Transactional)
279   Вызывает check(TraitInstance)
280   Вызывает Config.AddTrait(*TraitInstance)
282 Возвращает TraitInstance
```

<a id="sym-665871"></a>

## UMassEntityEQSSpawnPointsGenerator::UMassEntityEQSSpawnPointsGenerator

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityEQSSpawnPointsGenerator.cpp, строка 13 · function

```
UMassEntityEQSSpawnPointsGenerator::UMassEntityEQSSpawnPointsGenerator()
```

Выполняет присваивание EQSRequest.RunMode из EEnvQueryRunMode::AllMatching. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 13–16

```
15 Записывает в EQSRequest.RunMode значение EEnvQueryRunMode::AllMatching
```

<a id="sym-665872"></a>

## UMassEntityEQSSpawnPointsGenerator::Generate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityEQSSpawnPointsGenerator.cpp, строка 18 · function

```
void UMassEntityEQSSpawnPointsGenerator::Generate(UObject & QueryOwner,TConstArrayView<FMassSpawnedEntityType> EntityTypes,const int32 Count,FFinishedGeneratingSpawnDataSignature & FinishedGeneratingSpawnPointsDelegate) const
```

AST · строки 18–44

```
20 Если (Count <= 0)
22   Вызывает FinishedGeneratingSpawnPointsDelegate.Execute(TArray<FMassEntitySpawnDataGeneratorResult>())
23   Завершает вызов без значения
27 Объявляет — FEQSParametrizedQueryExecutionRequest EQSRequestInstanced = EQSRequest;
28 Если (EQSRequestInstanced.IsValid() == false)
30   Вызывает EQSRequestInstanced.InitForOwnerAndBlackboard(QueryOwner, /*BBAsset=*/nullptr)
31   Если (!ensureMsgf(EQSRequestInstanced.IsValid(), TEXT("Query request initialization can fail due to missing parameters. See the runtime log for details")))
33     Завершает вызов без значения
39 Объявляет — TArray<FMassEntitySpawnDataGeneratorResult> Results;
40 Вызывает BuildResultsFromEntityTypes(Count, EntityTypes, Results)
42 Объявляет — FQueryFinishedSignature Delegate = FQueryFinishedSignature::CreateUObject(this, &UMassEntityEQSSpawnPointsGenerator::OnEQSQueryFinished, Results, FinishedGeneratingSpawnPointsDelegate);
43 Вызывает EQSRequestInstanced.Execute(QueryOwner, /*BlackboardComponent=*/nullptr, Delegate)
```

<a id="sym-665873"></a>

## UMassEntityEQSSpawnPointsGenerator::OnEQSQueryFinished

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityEQSSpawnPointsGenerator.cpp, строка 46 · function

```
void UMassEntityEQSSpawnPointsGenerator::OnEQSQueryFinished(TSharedPtr<FEnvQueryResult> EQSResult,TArray<FMassEntitySpawnDataGeneratorResult> Results,FFinishedGeneratingSpawnDataSignature FinishedGeneratingSpawnPointsDelegate) const
```

AST · строки 46–114

```
49 Если (EQSResult.IsValid() == false || EQSResult->IsSuccessful() == false)
51   Вызывает UE_VLOG_UELOG(this, LogMassSpawner, Error, TEXT("EQS query failed or result is invalid"))
53   Вызывает Results.Reset()
54   Вызывает FinishedGeneratingSpawnPointsDelegate.Execute(Results)
55   Завершает вызов без значения
58 Объявляет — TArray<FVector> Locations;
59 Вызывает EQSResult->GetAllAsLocations(Locations)
62 Объявляет — FRandomStream RandomStream(UE::Mass::Utils::OverrideRandomSeedForTesting(GetRandomSelectionSeed()));
63 Цикл — for (int32 I = 0; I < Locations.Num(); ++I)
65   Объявляет — const int32 J = RandomStream.RandHelper(Locations.Num());
66   Вызывает Locations.Swap(I, J)
69 Объявляет — const int32 LocationCount = Locations.Num();
70 Объявляет — int32 LocationIndex = 0;
73 Перебор — for (FMassEntitySpawnDataGeneratorResult& Result : Results)
75   Записывает в Result.SpawnDataProcessor значение UMassSpawnLocationProcessor::StaticClass()
76   Вызывает Result.SpawnData.InitializeAs<FMassTransformsSpawnData>()
77   Объявляет — FMassTransformsSpawnData& Transforms = Result.SpawnData.GetMutable<FMassTransformsSpawnData>();
79   Вызывает Transforms.Transforms.Reserve(Result.NumEntities)
80   Цикл — for (int i = 0; i < Result.NumEntities; i++)
82     Объявляет — FTransform& Transform = Transforms.Transforms.AddDefaulted_GetRef();
83     Вызывает Transform.SetLocation(Locations[LocationIndex % LocationCount])
84     Операция — LocationIndex++
88 Ветка препроцессора — #if ENABLE_VISUAL_LOG
89   Вызывает UE_VLOG(this, LogMassSpawner, Log, TEXT("Spawning at %d locations"), LocationIndex)
90   Если (GetDefault<UMassGameplaySettings>()->bLogSpawnLocations)
92     Вызывает FVisualLogger::Get().ExecuteOnLastEntryForObject(this, [LocationIndex, &Results](FVisualLogEntry& LogEntry) { FVisualLogShapeElement Element(TEXT(""), FColor::Orange, /*Thickness*/20, LogMassSpawner.GetCategoryName()); Element.Points.Reserve(LocationIndex); for (const FMassEntitySpawnDataGeneratorResult& Result : Results) { const FMassTransformsSpawnData& Transforms = Result.SpawnData.Get<FMassTransformsSpawnData>(); for (int i = 0; i < Result.NumEntities; i++) { Element.Points.Add(Transforms.Transforms[i].GetLocation()); } } Element.Type = EVisualLoggerShapeElement::SinglePoint; Element.Verbosity = ELogVerbosity::Display; LogEntry.AddElement(Element); })
113 Вызывает FinishedGeneratingSpawnPointsDelegate.Execute(Results)
```

<a id="sym-665874"></a>

## UMassEntityEQSSpawnPointsGenerator::OnEQSQueryFinished::__anon55697b810102

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityEQSSpawnPointsGenerator.cpp, строка 93 · function

```
UMassEntityEQSSpawnPointsGenerator::OnEQSQueryFinished::__anon55697b810102(FVisualLogEntry& LogEntry)
```

Лямбда AST · строки 93–109

```
92 Захват лямбды — [LocationIndex, &Results]
94 Объявляет — FVisualLogShapeElement Element(TEXT(""), FColor::Orange, /*Thickness*/20, LogMassSpawner.GetCategoryName());
96 Вызывает Element.Points.Reserve(LocationIndex)
97 Перебор — for (const FMassEntitySpawnDataGeneratorResult& Result : Results)
99   Объявляет — const FMassTransformsSpawnData& Transforms = Result.SpawnData.Get<FMassTransformsSpawnData>();
100   Цикл — for (int i = 0; i < Result.NumEntities; i++)
102     Вызывает Element.Points.Add(Transforms.Transforms[i].GetLocation())
106 Записывает в Element.Type значение EVisualLoggerShapeElement::SinglePoint
107 Записывает в Element.Verbosity значение ELogVerbosity::Display
108 Вызывает LogEntry.AddElement(Element)
```

<a id="sym-665875"></a>

## UMassEntityEQSSpawnPointsGenerator::PostEditChangeProperty

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityEQSSpawnPointsGenerator.cpp, строка 117 · function

```
void UMassEntityEQSSpawnPointsGenerator::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 117–127

```
119 Объявляет — static const FName EQSRequestName = GET_MEMBER_NAME_CHECKED(UMassEntityEQSSpawnPointsGenerator, EQSRequest);
121 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
123 Если (PropertyChangedEvent.MemberProperty && PropertyChangedEvent.MemberProperty->GetFName() == EQSRequestName)
125   Вызывает EQSRequest.PostEditChangeProperty(*this, PropertyChangedEvent)
```

<a id="sym-665876"></a>

## UMassEntitySpawnDataGeneratorBase::BuildResultsFromEntityTypes

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntitySpawnDataGeneratorBase.cpp, строка 9 · function

```
void UMassEntitySpawnDataGeneratorBase::BuildResultsFromEntityTypes(const int32 SpawnCount,TConstArrayView<FMassSpawnedEntityType> EntityTypes,TArray<FMassEntitySpawnDataGeneratorResult> & OutResults) const
```

AST · строки 9–44

```
11 Объявляет — float TotalProportion = 0.0f;
12 Перебор — for (const FMassSpawnedEntityType& EntityType : EntityTypes)
14   Обновляет TotalProportion операцией += с EntityType.Proportion
17 Если (TotalProportion <= 0)
19   Вызывает UE_VLOG_UELOG(this, LogMassSpawner, Error, TEXT("The total combined proportion of all the entity types needs to be greater than 0."))
20   Завершает вызов без значения
23 Объявляет — float CumulativeProportion = 0.0f;
24 Объявляет — int TotalSpawned = 0;
26 Цикл — for (int32 i = 0; i < EntityTypes.Num(); i++)
28   Объявляет — const FMassSpawnedEntityType& EntityType = EntityTypes[i];
30   Обновляет CumulativeProportion операцией += с EntityType.Proportion
31   Объявляет — const int32 CumulativeEntityCount = FMath::RoundToInt(static_cast<float>(SpawnCount) * CumulativeProportion / TotalProportion);
33   Объявляет — const int32 EntityCount = CumulativeEntityCount - TotalSpawned;
35   Если (EntityCount > 0 && EntityType.GetEntityConfig() != nullptr)
37     Объявляет — FMassEntitySpawnDataGeneratorResult& Res = OutResults.AddDefaulted_GetRef();
38     Записывает в Res.NumEntities значение EntityCount
39     Записывает в Res.EntityConfigIndex значение i
42   Записывает в TotalSpawned значение CumulativeEntityCount
```

<a id="sym-665877"></a>

## FMassEntityTemplateID::ToString

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTemplate.cpp, строка 15 · function

```
FString FMassEntityTemplateID::ToString() const
```

AST · строки 15–19

```
17 Возвращает IsValid() ? FString::Printf(TEXT("[%s:%d]"), *ConfigGuid.ToString(EGuidFormats::DigitsLower), FlavorHash) : FString::Printf(TEXT("[Invalid]"))
```

<a id="sym-665878"></a>

## FMassEntityTemplateData::FMassEntityTemplateData

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTemplate.cpp, строка 24 · function

```
FMassEntityTemplateData::FMassEntityTemplateData(const FMassEntityTemplate & InFinalizedTemplate)
```

AST · строки 24–28

```
25 Инициализирует — : FMassEntityTemplateData(InFinalizedTemplate.GetTemplateData())
26 Пустое тело функции.
```

<a id="sym-665879"></a>

## FMassEntityTemplateData::SlowIsEquivalent

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTemplate.cpp, строка 30 · function

```
bool FMassEntityTemplateData::SlowIsEquivalent(const FMassEntityTemplateData & Other) const
```

AST · строки 30–61

```
32 Если (Composition.IsEquivalent(Other.GetCompositionDescriptor()) == false)
34   Возвращает false
36 Иначе
36   Если (SharedFragmentValues.IsEquivalent(Other.GetSharedFragmentValues()) == false)
38     Возвращает false
41 Объявляет — TConstArrayView<FInstancedStruct> OtherInitialFragmentValues = Other.GetInitialFragmentValues();
43 Если (OtherInitialFragmentValues.Num() != InitialFragmentValues.Num())
45   Возвращает false
48 Перебор — for (const FInstancedStruct& InitialValue : InitialFragmentValues)
50   Объявляет — const FInstancedStruct* FoundElement = Algo::FindByPredicate(OtherInitialFragmentValues, [&InitialValue](const FInstancedStruct& Element) { return InitialValue == Element; });
55   Если (FoundElement == nullptr)
57     Возвращает false
60 Возвращает true
```

<a id="sym-665880"></a>

## FMassEntityTemplateData::SlowIsEquivalent::__anon2d05ca670102

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTemplate.cpp, строка 51 · function

```
FMassEntityTemplateData::SlowIsEquivalent::__anon2d05ca670102(const FInstancedStruct& Element)
```

Лямбда AST · строки 51–53

```
50 Захват лямбды — [&InitialValue]
52 Возвращает InitialValue == Element
```

<a id="sym-665881"></a>

## FMassEntityTemplateData::CreateEntityBuilder

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTemplate.cpp, строка 63 · function

```
UE::Mass::FEntityBuilder FMassEntityTemplateData::CreateEntityBuilder(const TSharedRef<FMassEntityManager> & InEntityManager) const
```

AST · строки 63–75

```
65 Объявляет — UE::Mass::FEntityBuilder Builder = UE::Mass::FEntityBuilder::Make(InEntityManager, Composition , InitialFragmentValues , SharedFragmentValues.GetConstSharedFragments() , SharedFragmentValues.GetSharedFragments());
70 Вызывает Builder.ConfigureArchetypeCreation(CreationParams)
72 Вызывает ensureMsgf(ObjectInitializers.Num() == 0, TEXT("%hs: EntityBuilder doesn't support object initializers (yet)."), __FUNCTION__)
74 Возвращает Builder
```

<a id="sym-665882"></a>

## GetTypeHash

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTemplate.cpp, строка 77 · function

```
uint32 GetTypeHash(const FMassEntityTemplateData & Template)
```

AST · строки 77–104

```
81 Объявляет — const int32 NameHash = GetTypeHash(Template.GetTemplateName());
82 Объявляет — const uint32 CompositionHash = Template.GetCompositionDescriptor().CalculateHash();
84 Объявляет — const uint32 SharedFragmentValuesHash = GetTypeHash(Template.GetSharedFragmentValues());
86 Объявляет — uint32 InitialValuesHash = 0;
88 Перебор — for (const FInstancedStruct& Struct : Template.GetInitialFragmentValues())
90   Записывает в InitialValuesHash значение UE::StructUtils::GetStructInstanceCrc32(Struct, InitialValuesHash)
95 Объявляет — uint32 InitializersHash = 0;
103 Возвращает HashCombine(NameHash, HashCombine(HashCombine(CompositionHash, SharedFragmentValuesHash), HashCombine(InitialValuesHash, InitializersHash)))
```

<a id="sym-665883"></a>

## FMassEntityTemplate::MakeFinalTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTemplate.cpp, строка 109 · function

```
TSharedRef<FMassEntityTemplate> FMassEntityTemplate::MakeFinalTemplate(FMassEntityManager & EntityManager,FMassEntityTemplateData && TempTemplateData,FMassEntityTemplateID InTemplateID)
```

AST · строки 109–112

```
111 Возвращает MakeShared<FMassEntityTemplate>(MoveTemp(TempTemplateData), EntityManager, InTemplateID)
```

<a id="sym-665884"></a>

## FMassEntityTemplate::FMassEntityTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTemplate.cpp, строка 114 · function

```
FMassEntityTemplate::FMassEntityTemplate(const FMassEntityTemplateData & InData,FMassEntityManager & EntityManager,FMassEntityTemplateID InTemplateID)
```

AST · строки 114–124

```
115 Инициализирует — : TemplateData(InData) , TemplateID(InTemplateID)
119 Вызывает TemplateData.Sort()
121 Записывает в TemplateData.GetArchetypeCreationParams().DebugName значение FName(GetTemplateName())
122 Объявляет — const FMassArchetypeHandle ArchetypeHandle = EntityManager.CreateArchetype(GetCompositionDescriptor(), TemplateData.GetArchetypeCreationParams());
123 Вызывает SetArchetype(ArchetypeHandle)
```

<a id="sym-665885"></a>

## FMassEntityTemplate::FMassEntityTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTemplate.cpp, строка 126 · function

```
FMassEntityTemplate::FMassEntityTemplate(FMassEntityTemplateData && InData,FMassEntityManager & EntityManager,FMassEntityTemplateID InTemplateID)
```

AST · строки 126–136

```
127 Инициализирует — : TemplateData(InData) , TemplateID(InTemplateID)
131 Вызывает TemplateData.Sort()
133 Записывает в TemplateData.GetArchetypeCreationParams().DebugName значение FName(GetTemplateName())
134 Объявляет — const FMassArchetypeHandle ArchetypeHandle = EntityManager.CreateArchetype(GetCompositionDescriptor(), TemplateData.GetArchetypeCreationParams());
135 Вызывает SetArchetype(ArchetypeHandle)
```

<a id="sym-665886"></a>

## FMassEntityTemplate::SetArchetype

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTemplate.cpp, строка 138 · function

```
void FMassEntityTemplate::SetArchetype(const FMassArchetypeHandle & InArchetype)
```

AST · строки 138–142

```
140 Вызывает check(InArchetype.IsValid())
141 Записывает в Archetype значение InArchetype
```

<a id="sym-665887"></a>

## FMassEntityTemplate::DebugGetArchetypeDescription

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTemplate.cpp, строка 144 · function

```
FString FMassEntityTemplate::DebugGetArchetypeDescription(FMassEntityManager & EntityManager) const
```

AST · строки 144–151

```
146 Объявляет — FStringOutputDevice OutDescription;
147 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
148   Вызывает FMassDebugger::OutputArchetypeDescription(OutDescription, Archetype)
150 Возвращает MoveTemp(OutDescription)
```

<a id="sym-665888"></a>

## FMassEntityTemplate::DebugGetDescription

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTemplate.cpp, строка 153 · function

```
FString FMassEntityTemplate::DebugGetDescription(FMassEntityManager * EntityManager) const
```

AST · строки 153–172

```
155 Объявляет — FStringOutputDevice Ar;
156 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
157   Вызывает Ar.SetAutoEmitLineTerminator(true)
159   Если (EntityManager)
161     Обновляет Ar операцией += с TEXT("Archetype details:\n")
162     Обновляет Ar операцией += с DebugGetArchetypeDescription(*EntityManager)
164   Иначе
166     Обновляет Ar операцией += с TEXT("Composition:\n")
167     Вызывает GetCompositionDescriptor().DebugOutputDescription(Ar)
171 Возвращает MoveTemp(Ar)
```

<a id="sym-665889"></a>

## FMassEntityTemplate::CreateEntityBuilder

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTemplate.cpp, строка 174 · function

```
UE::Mass::FEntityBuilder FMassEntityTemplate::CreateEntityBuilder(const TSharedRef<FMassEntityManager> & InEntityManager) const
```

Возвращает результат TemplateData.CreateEntityBuilder с аргументами InEntityManager. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает TemplateData.CreateEntityBuilder(InEntityManager)
```

<a id="sym-665890"></a>

## FMassEntityTemplateIDFactory::Make

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTemplate.cpp, строка 182 · function

```
FMassEntityTemplateID FMassEntityTemplateIDFactory::Make(const FGuid & ConfigGuid)
```

Возвращает результат FMassEntityTemplateID с аргументами ConfigGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает FMassEntityTemplateID(ConfigGuid)
```

<a id="sym-665891"></a>

## FMassEntityTemplateIDFactory::MakeFlavor

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTemplate.cpp, строка 187 · function

```
FMassEntityTemplateID FMassEntityTemplateIDFactory::MakeFlavor(const FMassEntityTemplateID & SourceTemplateID,const int32 Flavor)
```

Возвращает результат FMassEntityTemplateID с аргументами SourceTemplateID.ConfigGuid, Flavor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает FMassEntityTemplateID(SourceTemplateID.ConfigGuid, Flavor)
```

<a id="sym-665892"></a>

## FMassEntityTemplateRegistry::FMassEntityTemplateRegistry

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTemplateRegistry.cpp, строка 47 · function

```
FMassEntityTemplateRegistry::FMassEntityTemplateRegistry(UObject * InOwner)
```

AST · строки 47–50

```
48 Инициализирует — : Owner(InOwner)
49 Пустое тело функции.
```

<a id="sym-665893"></a>

## FMassEntityTemplateRegistry::ShutDown

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTemplateRegistry.cpp, строка 52 · function

```
void FMassEntityTemplateRegistry::ShutDown()
```

AST · строки 52–56

```
54 Вызывает TemplateIDToTemplateMap.Reset()
55 Записывает в EntityManager значение nullptr
```

<a id="sym-665894"></a>

## FMassEntityTemplateRegistry::GetWorld

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTemplateRegistry.cpp, строка 58 · function

```
UWorld * FMassEntityTemplateRegistry::GetWorld() const
```

AST · строки 58–61

```
60 Возвращает Owner.IsValid() ? Owner->GetWorld() : nullptr
```

<a id="sym-665895"></a>

## FMassEntityTemplateRegistry::FindOrAdd

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTemplateRegistry.cpp, строка 63 · function

```
FMassEntityTemplateRegistry::FStructToTemplateBuilderDelegate & FMassEntityTemplateRegistry::FindOrAdd(const UScriptStruct & DataType)
```

Возвращает результат StructBasedBuilders.FindOrAdd с аргументами &DataType. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 63–66

```
65 Возвращает StructBasedBuilders.FindOrAdd(&DataType)
```

<a id="sym-665896"></a>

## FMassEntityTemplateRegistry::Initialize

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTemplateRegistry.cpp, строка 68 · function

```
void FMassEntityTemplateRegistry::Initialize(const TSharedPtr<FMassEntityManager> & InEntityManager)
```

AST · строки 68–77

```
70 Если (EntityManager)
72   Вызывает ensureMsgf(EntityManager == InEntityManager, TEXT("Attempting to store a different EntityManager then the previously stored one - this indicated a set up issue, attempting to use multiple EntityManager instances"))
73   Завершает вызов без значения
76 Записывает в EntityManager значение InEntityManager
```

<a id="sym-665897"></a>

## FMassEntityTemplateRegistry::DebugReset

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTemplateRegistry.cpp, строка 79 · function

```
void FMassEntityTemplateRegistry::DebugReset()
```

AST · строки 79–84

```
81 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
82   Вызывает TemplateIDToTemplateMap.Reset()
```

<a id="sym-665898"></a>

## FMassEntityTemplateRegistry::FindTemplateFromTemplateID

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTemplateRegistry.cpp, строка 86 · function

```
const TSharedRef<FMassEntityTemplate> * FMassEntityTemplateRegistry::FindTemplateFromTemplateID(FMassEntityTemplateID TemplateID) const
```

Возвращает результат TemplateIDToTemplateMap.Find с аргументами TemplateID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает TemplateIDToTemplateMap.Find(TemplateID)
```

<a id="sym-665899"></a>

## FMassEntityTemplateRegistry::FindOrAddTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTemplateRegistry.cpp, строка 91 · function

```
const TSharedRef<FMassEntityTemplate> & FMassEntityTemplateRegistry::FindOrAddTemplate(FMassEntityTemplateID TemplateID,FMassEntityTemplateData && TemplateData)
```

Границы Ctags · строки 91–101

```
93 Вызывает check(EntityManager)
94 Объявляет — const TSharedRef<FMassEntityTemplate>* ExistingTemplate = FindTemplateFromTemplateID(TemplateID);
95 Если (ExistingTemplate != nullptr)
97   Возвращает *ExistingTemplate
100 Возвращает TemplateIDToTemplateMap.Add(TemplateID, FMassEntityTemplate::MakeFinalTemplate(*EntityManager, MoveTemp(TemplateData), TemplateID))
```

<a id="sym-665900"></a>

## FMassEntityTemplateRegistry::DestroyTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTemplateRegistry.cpp, строка 103 · function

```
void FMassEntityTemplateRegistry::DestroyTemplate(FMassEntityTemplateID TemplateID)
```

Передаёт управление TemplateIDToTemplateMap.Remove с аргументами TemplateID. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает TemplateIDToTemplateMap.Remove(TemplateID)
```

<a id="sym-665901"></a>

## FMassEntityTemplateBuildContext::BuildFromTraits

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTemplateRegistry.cpp, строка 111 · function

```
bool FMassEntityTemplateBuildContext::BuildFromTraits(TConstArrayView<UMassEntityTraitBase * > Traits,const UWorld & World)
```

AST · строки 111–145

```
113 Вызывает ensureMsgf(bBuildInProgress == false, TEXT("Unexpected occurrence - it suggests FMassEntityTemplateBuildContext::BuildFromTraits " "has been called as a consequence of some UMassEntityTraitBase::BuildTemplate call. Check the callstack."))
116 Объявляет — const EProcessorExecutionFlags WorldProcessingFlags = World.IsGameWorld() ? UE::Mass::Utils::DetermineProcessorExecutionFlags(&World) : EProcessorExecutionFlags::All;
120 Записывает в bBuildInProgress значение true
121 Перебор — for (const UMassEntityTraitBase* Trait : Traits)
123   Вызывает check(Trait)
124   Если (static_cast<bool>(Trait->ValidTargetConfig & WorldProcessingFlags) && SetTraitBeingProcessed(Trait))
127     Вызывает Trait->BuildTemplate(*this, World)
132 Перебор — for (FRemovedType& Removed : RemovedTypes)
134   Вызывает check(Removed.TypeRemoved)
135   Вызывает TemplateData.RemoveTag(CastChecked<UScriptStruct>(Removed.TypeRemoved))
138 Записывает в bBuildInProgress значение false
140 Объявляет — const bool bTemplateValid = ValidateBuildContext(World);
142 Вызывает ResetBuildTimeData()
144 Возвращает bTemplateValid
```

<a id="sym-665902"></a>

## FMassEntityTemplateBuildContext::SetTraitBeingProcessed

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTemplateRegistry.cpp, строка 147 · function

```
bool FMassEntityTemplateBuildContext::SetTraitBeingProcessed(const UMassEntityTraitBase * Trait)
```

AST · строки 147–160

```
149 Если (Trait == nullptr || TraitsProcessed.Contains(Trait) == false)
151   Вызывает TraitsData.Add({Trait})
152   Возвращает true
155 Вызывает UE_LOGF(LogMass, Warning, "Attempting to add %ls to FMassEntityTemplateBuildContext while this or another instance of the trait class has already been added." , *GetNameSafe(Trait))
158 Вызывает IgnoredTraits.Add(Trait)
159 Возвращает false
```

<a id="sym-665903"></a>

## FMassEntityTemplateBuildContext::ValidateBuildContext

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTemplateRegistry.cpp, строка 162 · function

```
bool FMassEntityTemplateBuildContext::ValidateBuildContext(const UWorld & World)
```

AST с фрагментами · строки 162–291

```
164 Ветка препроцессора — #if WITH_UNREAL_DEVELOPER_TOOLS && WITH_EDITOR && WITH_EDITORONLY_DATA && WITH_MASSENTITY_DEBUG
165   Операция — #define IF_MESSAGES(Message) if (GEditor) { Message }
166   Ветка препроцессора — #else
167     Операция — #define IF_MESSAGES(_)
170 Объявляет — int32 ErrorCount = 0;
171 Объявляет — int32 WarningCount = 0;
172 Объявляет — int32 InfosCount = 0;
175 Перебор — for (FTraitData& TraitData : TraitsData)
177   Объявляет — UMassEntityTraitBase::FAdditionalTraitRequirements TraitRequirementsWrapper(TraitData.TypesRequired);
178   Если (LIKELY(TraitData.Trait) && TraitData.Trait->ValidateTemplate(*this, World, TraitRequirementsWrapper) == false)
180     Операция — ++ErrorCount
181     Вызывает IF_MESSAGES( FMassDebugger::DebugEvent(UE::Mass::Debug::TraitFailedValidation, FConstStructView::Make(FMassGenericDebugEvent{TraitData.Trait})); )
187 Объявляет — TMap<const UStruct*, const UMassEntityTraitBase*> TypesAlreadyAdded;
192 Перебор — for (const FTraitData& TraitData : TraitsData)
194   Перебор — for (const UStruct* TypeAdded : TraitData.TypesAdded)
196     Объявляет — const UMassEntityTraitBase*& SourceTrait = TypesAlreadyAdded.FindOrAdd(TypeAdded);
197     Если (SourceTrait != nullptr)
199       Если (UE::Mass::Debug::bReportDuplicatedFragmentsAsWarnings)
202         Вызывает UE_CLOGF(SourceTrait != TraitData.Trait , LogMass, Warning, "%ls: Fragment %ls already added by %ls. Check the entity config for conflicting traits" , *GetNameSafe(TraitData.Trait), *GetNameSafe(TypeAdded), *SourceTrait->GetName())
205         Операция — ++WarningCount
207       Вызывает IF_MESSAGES( FMassDebugger::DebugEvent(FMassDuplicateElementsMessage::StaticStruct()->GetFName() , FConstStructView::Make(FMassDuplicateElementsMessage{TraitData.Trait, SourceTrait, TypeAdded}) , UE::Mass::Debug::bReportDuplicatedFragmentsAsWarnings ? EMassDebugMessageSeverity::Warning : EMassDebugMessageSeverity::Info); )
213     Иначе
215       Записывает в SourceTrait значение TraitData.Trait
221 Перебор — for (const FRemovedType& RemovedElement : RemovedTypes)
223   Если (RemovedElement.TypeRemoved)
225     Вызывает TypesAlreadyAdded.Remove(RemovedElement.TypeRemoved)
230 Перебор — for (const FTraitData& TraitData : TraitsData)
232   Перебор — for (const UStruct* TypeRequired : TraitData.TypesRequired)
234     Если (TypesAlreadyAdded.Contains(TypeRequired) == false)
236       Вызывает UE_LOGF(LogMass, Error, "%ls: Missing required element of type %ls" , *GetNameSafe(TraitData.Trait), *GetNameSafe(TypeRequired))
238       Операция — ++ErrorCount
239       Вызывает IF_MESSAGES( { // check if it was removed const UMassEntityTraitBase* RemovedByTrait = nullptr; const int32 RemoverIndex = RemovedTypes.Find(FRemovedType({TypeRequired})); if (RemoverIndex != INDEX_NONE) { RemovedByTrait = RemovedTypes[RemoverIndex].Remover; } FMassDebugger::DebugEvent<FMassMissingTraitMessage>(TraitData.Trait, TypeRequired, RemovedByTrait); })
255 Перебор — for (const UMassEntityTraitBase* IgnoredTrait : IgnoredTraits)
257   Вызывает IF_MESSAGES( FMassDebugger::DebugEvent(UE::Mass::Debug::TraitIgnored, FConstStructView::Make(FMassGenericDebugEvent{IgnoredTrait})); )
260   Операция — ++WarningCount
263 Перебор — for (const UMassEntityTraitBase* Trait : OverriddenTraits)
265   Вызывает IF_MESSAGES( FMassDebugger::DebugEvent(UE::Mass::Debug::TraitOverridden, FConstStructView::Make(FMassGenericDebugEvent{Trait})); )
268   Операция — ++InfosCount
276 Ветка препроцессора — #if WITH_UNREAL_DEVELOPER_TOOLS && WITH_EDITOR
277   Если (GEditor && (ErrorCount || WarningCount || InfosCount))
279     Объявляет — FMassEditorNotification Notification;
280     Записывает в Notification.Message значение FText::FormatOrdered(LOCTEXT("TraitResult", "Mass Entity Template validation:\n{0} errors and {1} warnings found. {2} notes."), ErrorCount, WarningCount, InfosCount)
281     Записывает в Notification.Severity значение ErrorCount ? EMessageSeverity::Error : EMessageSeverity::Warning
282     Записывает в Notification.bIncludeSeeOutputLogForDetails значение true
283     Вызывает Notification.Show()
287 Операция — #undef IF_MESSAGES
290 Возвращает (ErrorCount == 0)
```

<a id="sym-665904"></a>

## UMassEntityTraitBase::ValidateTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTraitBase.cpp, строка 11 · function

```
bool UMassEntityTraitBase::ValidateTemplate(const FMassEntityTemplateBuildContext & BuildContext,const UWorld & World,FAdditionalTraitRequirements & OutTraitRequirements) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 11–14

```
13 Возвращает true
```

<a id="sym-665905"></a>

## UMassEntityTraitBase::PostInitProperties

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityTraitBase.cpp, строка 19 · function

```
void UMassEntityTraitBase::PostInitProperties()
```

AST · строки 19–27

```
21 Вызывает Super::PostInitProperties()
23 Если (HasAnyFlags(RF_ClassDefaultObject))
25   Вызывает OnNewTraitTypeEvent.Broadcast(*this)
```

<a id="sym-665906"></a>

## UMassEntityZoneGraphSpawnPointsGenerator::Generate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityZoneGraphSpawnPointsGenerator.cpp, строка 16 · function

```
void UMassEntityZoneGraphSpawnPointsGenerator::Generate(UObject & QueryOwner,TConstArrayView<FMassSpawnedEntityType> EntityTypes,int32 Count,FFinishedGeneratingSpawnDataSignature & FinishedGeneratingSpawnPointsDelegate) const
```

AST · строки 16–118

```
18 Если (Count <= 0)
20   Вызывает FinishedGeneratingSpawnPointsDelegate.Execute(TArray<FMassEntitySpawnDataGeneratorResult>())
21   Завершает вызов без значения
24 Объявляет — const UZoneGraphSubsystem* ZoneGraph = UWorld::GetSubsystem<UZoneGraphSubsystem>(QueryOwner.GetWorld());
25 Если (ZoneGraph == nullptr)
27   Вызывает UE_VLOG_UELOG(&QueryOwner, LogMassSpawner, Error, TEXT("No zone graph subsystem found in world"))
28   Завершает вызов без значения
31 Объявляет — TArray<FVector> Locations;
33 Объявляет — const FRandomStream RandomStream(UE::Mass::Utils::OverrideRandomSeedForTesting(GetRandomSelectionSeed()));
34 Объявляет — const TConstArrayView<FRegisteredZoneGraphData> RegisteredZoneGraphs = ZoneGraph->GetRegisteredZoneGraphData();
35 Если (RegisteredZoneGraphs.IsEmpty())
37   Вызывает UE_VLOG_UELOG(&QueryOwner, LogMassSpawner, Error, TEXT("No zone graphs found"))
38   Завершает вызов без значения
41 Перебор — for (const FRegisteredZoneGraphData& Registered : RegisteredZoneGraphs)
43   Если (Registered.bInUse && Registered.ZoneGraphData)
45     Вызывает GeneratePointsForZoneGraphData(*Registered.ZoneGraphData, Locations, RandomStream)
49 Если (Locations.IsEmpty())
51   Вызывает UE_VLOG_UELOG(&QueryOwner, LogMassSpawner, Error, TEXT("No locations found on zone graphs"))
52   Завершает вызов без значения
56 Цикл — for (int32 I = 0; I < Locations.Num(); ++I)
58   Объявляет — const int32 J = RandomStream.RandHelper(Locations.Num());
59   Вызывает Locations.Swap(I, J)
63 Если (Locations.Num() > Count)
65   Вызывает Locations.SetNum(Count)
69 Объявляет — TArray<FMassEntitySpawnDataGeneratorResult> Results;
70 Вызывает BuildResultsFromEntityTypes(Count, EntityTypes, Results)
72 Объявляет — const int32 LocationCount = Locations.Num();
73 Объявляет — int32 LocationIndex = 0;
76 Перебор — for (FMassEntitySpawnDataGeneratorResult& Result : Results)
79   Записывает в Result.SpawnDataProcessor значение UMassSpawnLocationProcessor::StaticClass()
80   Вызывает Result.SpawnData.InitializeAs<FMassTransformsSpawnData>()
81   Объявляет — FMassTransformsSpawnData& Transforms = Result.SpawnData.GetMutable<FMassTransformsSpawnData>();
83   Вызывает Transforms.Transforms.Reserve(Result.NumEntities)
84   Цикл — for (int i = 0; i < Result.NumEntities; i++)
86     Объявляет — FTransform& Transform = Transforms.Transforms.AddDefaulted_GetRef();
87     Вызывает Transform.SetLocation(Locations[LocationIndex % LocationCount])
88     Операция — LocationIndex++
92 Ветка препроцессора — #if ENABLE_VISUAL_LOG
93   Вызывает UE_VLOG(this, LogMassSpawner, Log, TEXT("Spawning at %d locations"), LocationIndex)
94   Если (GetDefault<UMassGameplaySettings>()->bLogSpawnLocations)
96     Вызывает FVisualLogger::Get().ExecuteOnLastEntryForObject(this, [LocationIndex, &Results](FVisualLogEntry& LogEntry) { FVisualLogShapeElement Element(TEXT(""), FColor::Orange, /*Thickness*/20, LogMassSpawner.GetCategoryName()); Element.Points.Reserve(LocationIndex); for (const FMassEntitySpawnDataGeneratorResult& Result : Results) { const FMassTransformsSpawnData& Transforms = Result.SpawnData.Get<FMassTransformsSpawnData>(); for (int i = 0; i < Result.NumEntities; i++) { Element.Points.Add(Transforms.Transforms[i].GetLocation()); } } Element.Type = EVisualLoggerShapeElement::SinglePoint; Element.Verbosity = ELogVerbosity::Display; LogEntry.AddElement(Element); })
117 Вызывает FinishedGeneratingSpawnPointsDelegate.Execute(Results)
```

<a id="sym-665907"></a>

## UMassEntityZoneGraphSpawnPointsGenerator::Generate::__anon928a8a860102

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityZoneGraphSpawnPointsGenerator.cpp, строка 97 · function

```
UMassEntityZoneGraphSpawnPointsGenerator::Generate::__anon928a8a860102(FVisualLogEntry& LogEntry)
```

Лямбда AST · строки 97–113

```
96 Захват лямбды — [LocationIndex, &Results]
98 Объявляет — FVisualLogShapeElement Element(TEXT(""), FColor::Orange, /*Thickness*/20, LogMassSpawner.GetCategoryName());
100 Вызывает Element.Points.Reserve(LocationIndex)
101 Перебор — for (const FMassEntitySpawnDataGeneratorResult& Result : Results)
103   Объявляет — const FMassTransformsSpawnData& Transforms = Result.SpawnData.Get<FMassTransformsSpawnData>();
104   Цикл — for (int i = 0; i < Result.NumEntities; i++)
106     Вызывает Element.Points.Add(Transforms.Transforms[i].GetLocation())
110 Записывает в Element.Type значение EVisualLoggerShapeElement::SinglePoint
111 Записывает в Element.Verbosity значение ELogVerbosity::Display
112 Вызывает LogEntry.AddElement(Element)
```

<a id="sym-665908"></a>

## UMassEntityZoneGraphSpawnPointsGenerator::GeneratePointsForZoneGraphData

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassEntityZoneGraphSpawnPointsGenerator.cpp, строка 120 · function

```
void UMassEntityZoneGraphSpawnPointsGenerator::GeneratePointsForZoneGraphData(const::AZoneGraphData & ZoneGraphData,TArray<FVector> & Locations,const FRandomStream & RandomStream) const
```

AST · строки 120–155

```
123 Если (MinGap == 0.0f && MaxGap == 0.0f)
125   Вызывает UE_VLOG_UELOG(this, LogMassSpawner, Error, TEXT("You cannot set both Min Gap and Max Gap to 0.0f"))
126   Завершает вызов без значения
129 Объявляет — const FZoneGraphStorage &ZoneGraphStorage = ZoneGraphData.GetStorage();
132 Цикл — for (int32 LaneIndex = 0; LaneIndex < ZoneGraphStorage.Lanes.Num(); ++LaneIndex)
134   Объявляет — const FZoneLaneData& Lane = ZoneGraphStorage.Lanes[LaneIndex];
135   Объявляет — const float LaneHalfWidth = Lane.Width / 2.0f;
136   Если (TagFilter.Pass(Lane.Tags))
138     Объявляет — float LaneLength = 0.0f;
139     Вызывает UE::ZoneGraph::Query::GetLaneLength(ZoneGraphStorage, LaneIndex, LaneLength)
141     Объявляет — float Distance = static_cast<float>(RandomStream.FRandRange(MinGap, MaxGap));
142     Цикл с условием — while (Distance <= LaneLength)
145       Объявляет — FZoneGraphLaneLocation LaneLocation;
146       Вызывает UE::ZoneGraph::Query::CalculateLocationAlongLane(ZoneGraphStorage, LaneIndex, Distance, LaneLocation)
147       Объявляет — const FVector Perp = LaneLocation.Direction ^ LaneLocation.Up;
148       Вызывает Locations.Add(LaneLocation.Position + Perp * RandomStream.FRandRange(-LaneHalfWidth, LaneHalfWidth))
151       Обновляет Distance операцией += с static_cast<float>(RandomStream.FRandRange(MinGap, MaxGap))
```

<a id="sym-665909"></a>

## UMassSpawnLocationProcessor::UMassSpawnLocationProcessor

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawnLocationProcessor.cpp, строка 17 · function

```
UMassSpawnLocationProcessor::UMassSpawnLocationProcessor()
```

AST · строки 17–22

```
18 Инициализирует — : EntityQuery(*this)
20 Записывает в bAutoRegisterWithProcessingPhases значение false
21 Вызывает RandomStream.Initialize(UE::Mass::Utils::GenerateRandomSeed())
```

<a id="sym-665910"></a>

## UMassSpawnLocationProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawnLocationProcessor.cpp, строка 24 · function

```
void UMassSpawnLocationProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 24–27

```
26 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-665911"></a>

## UMassSpawnLocationProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawnLocationProcessor.cpp, строка 29 · function

```
void UMassSpawnLocationProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext)
```

AST · строки 29–98

```
31 Если (!ensure(ExecutionContext.ValidateAuxDataType<FMassTransformsSpawnData>()))
33   Вызывает UE_VLOG_UELOG(this, LogMass, Log, TEXT("Execution context has invalid AuxData or it's not FMassSpawnAuxData. Entity transforms won't be initialized."))
34   Завершает вызов без значения
37 Объявляет — const UWorld* World = EntityManager.GetWorld();
38 Вызывает check(World)
40 Объявляет — const ENetMode NetMode = World->GetNetMode();
42 Объявляет — FMassTransformsSpawnData& AuxData = ExecutionContext.GetMutableAuxData().GetMutable<FMassTransformsSpawnData>();
43 Объявляет — TArray<FTransform>& Transforms = AuxData.Transforms;
45 Объявляет — const int32 NumSpawnTransforms = Transforms.Num();
46 Если (NumSpawnTransforms == 0)
48   Вызывает UE_VLOG_UELOG(this, LogMass, Error, TEXT("No spawn transforms provided. Entity transforms won't be initialized."))
49   Завершает вызов без значения
52 Объявляет — int32 NumRequiredSpawnTransforms = 0;
53 Вызывает EntityQuery.ForEachEntityChunk(ExecutionContext, [&NumRequiredSpawnTransforms](const FMassExecutionContext& Context) { NumRequiredSpawnTransforms += Context.GetNumEntities(); })
58 Объявляет — const int32 NumToAdd = NumRequiredSpawnTransforms - NumSpawnTransforms;
59 Если (NumToAdd > 0)
61   Вызывает UE_VLOG_UELOG(this, LogMass, Warning, TEXT("Not enough spawn locations provided (%d) for all entities (%d). Existing locations will be reused randomly to fill the %d missing positions."), NumSpawnTransforms, NumRequiredSpawnTransforms, NumToAdd)
65   Вызывает Transforms.AddUninitialized(NumToAdd)
66   Цикл — for (int EntityIndex = 0; EntityIndex < NumToAdd; ++EntityIndex)
68     Записывает в Transforms[NumSpawnTransforms + EntityIndex] значение Transforms[RandomStream.RandRange(0, NumSpawnTransforms - 1)]
72 Если (AuxData.bRandomize && !UE::Mass::Utils::IsDeterministic())
74   Вызывает EntityQuery.ForEachEntityChunk(ExecutionContext, [&Transforms, this](FMassExecutionContext& Context) { const TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const int32 AuxIndex = RandomStream.RandRange(0, Transforms.Num() - 1); LocationList[EntityIt].GetMutableTransform() = Transforms[AuxIndex]; Transforms.RemoveAtSwap(AuxIndex, EAllowShrinking::No); } })
85 Иначе
87   Объявляет — int32 NextTransformIndex = 0;
88   Вызывает EntityQuery.ForEachEntityChunk(ExecutionContext, [&Transforms, &NextTransformIndex, this](FMassExecutionContext& Context) { const int32 NumEntities = Context.GetNumEntities(); TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>(); check(NextTransformIndex + NumEntities <= Transforms.Num()); FMemory::Memcpy(LocationList.GetData(), &Transforms[NextTransformIndex], NumEntities * LocationList.GetTypeSize()); NextTransformIndex += NumEntities; })
```

<a id="sym-665912"></a>

## UMassSpawnLocationProcessor::Execute::__anonfd94adf00102

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawnLocationProcessor.cpp, строка 54 · function

```
UMassSpawnLocationProcessor::Execute::__anonfd94adf00102(const FMassExecutionContext& Context)
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — [&NumRequiredSpawnTransforms]
55 Обновляет NumRequiredSpawnTransforms операцией += с Context.GetNumEntities()
```

<a id="sym-665913"></a>

## UMassSpawnLocationProcessor::Execute::__anonfd94adf00202

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawnLocationProcessor.cpp, строка 75 · function

```
UMassSpawnLocationProcessor::Execute::__anonfd94adf00202(FMassExecutionContext& Context)
```

Лямбда AST · строки 75–83

```
74 Захват лямбды — [&Transforms, this]
76 Объявляет — const TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>();
77 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
79   Объявляет — const int32 AuxIndex = RandomStream.RandRange(0, Transforms.Num() - 1);
80   Записывает в LocationList[EntityIt].GetMutableTransform() значение Transforms[AuxIndex]
81   Вызывает Transforms.RemoveAtSwap(AuxIndex, EAllowShrinking::No)
```

<a id="sym-665914"></a>

## UMassSpawnLocationProcessor::Execute::__anonfd94adf00302

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawnLocationProcessor.cpp, строка 89 · function

```
UMassSpawnLocationProcessor::Execute::__anonfd94adf00302(FMassExecutionContext& Context)
```

Лямбда AST · строки 89–96

```
88 Захват лямбды — [&Transforms, &NextTransformIndex, this]
90 Объявляет — const int32 NumEntities = Context.GetNumEntities();
91 Объявляет — TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>();
92 Вызывает check(NextTransformIndex + NumEntities <= Transforms.Num())
94 Вызывает FMemory::Memcpy(LocationList.GetData(), &Transforms[NextTransformIndex], NumEntities * LocationList.GetTypeSize())
95 Обновляет NextTransformIndex операцией += с NumEntities
```

<a id="sym-665915"></a>

## UE::MassSpawner::__anon317ac72e0102

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 41 · function

```
UE::MassSpawner::__anon317ac72e0102(UWorld* World)
```

Лямбда AST · строки 41–49

```
40 Захват лямбды — []
42 Цикл — for (TActorIterator<AActor> It(World, AMassSpawner::StaticClass()); It; ++It)
44   Если (AMassSpawner* Spawner = Cast<AMassSpawner>(*It))
46     Вызывает Spawner->DoSpawning()
```

<a id="sym-665916"></a>

## UE::MassSpawner::__anon317ac72e0202

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 55 · function

```
UE::MassSpawner::__anon317ac72e0202(UWorld* World)
```

Лямбда AST · строки 55–63

```
54 Захват лямбды — []
56 Цикл — for (TActorIterator<AActor> It(World, AMassSpawner::StaticClass()); It; ++It)
58   Если (AMassSpawner* Spawner = Cast<AMassSpawner>(*It))
60     Вызывает Spawner->DoDespawning()
```

<a id="sym-665917"></a>

## UE::MassSpawner::__anon317ac72e0302

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 69 · function

```
UE::MassSpawner::__anon317ac72e0302(UWorld* World)
```

Лямбда AST · строки 69–78

```
68 Захват лямбды — []
70 Цикл — for (TActorIterator<AActor> It(World, AMassSpawner::StaticClass()); It; ++It)
72   Если (AMassSpawner* Spawner = Cast<AMassSpawner>(*It))
74     Вызывает Spawner->DoDespawning()
75     Вызывает Spawner->DoSpawning()
```

<a id="sym-665918"></a>

## AMassSpawner::AMassSpawner

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 82 · function

```
AMassSpawner::AMassSpawner()
```

AST · строки 82–125

```
84 Записывает в RootComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("SceneComp"))
85 Записывает в RootComponent->Mobility значение EComponentMobility::Static
87 Ветка препроцессора — #if WITH_EDITOR
88   Записывает в SpriteComponent значение CreateEditorOnlyDefaultSubobject<UBillboardComponent>(TEXT("Sprite"))
91   Если (!IsRunningCommandlet() && SpriteComponent != nullptr)
94     Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> IconTextureObject; FName MassSpawnerID; FText MassSpawnerName; FConstructorStatics() : IconTextureObject(TEXT("/MassGameplay/S_MassCrowd")) , MassSpawnerID(TEXT("MassSpawner")) , MassSpawnerName(NSLOCTEXT("SpriteCategory", "MassSpawner", "MassSpawner")) { } }
106     Объявляет — static FConstructorStatics ConstructorStatics;
108     Записывает в SpriteComponent->Sprite значение ConstructorStatics.IconTextureObject.Get()
109     Вызывает SpriteComponent->SetRelativeScale3D(FVector(0.5f, 0.5f, 0.5f))
110     Записывает в SpriteComponent->SpriteInfo.Category значение ConstructorStatics.MassSpawnerID
111     Записывает в SpriteComponent->SpriteInfo.DisplayName значение ConstructorStatics.MassSpawnerName
112     Вызывает SpriteComponent->SetupAttachment(RootComponent)
113     Записывает в SpriteComponent->Mobility значение EComponentMobility::Static
117 Вызывает SetCanBeDamaged(false)
119 Ветка препроцессора — #if UE_BUILD_SHIPPING || UE_BUILD_TEST
120   Вызывает SetActorHiddenInGame(true)
123 Записывает в bAutoSpawnOnBeginPlay значение true
124 Записывает в bOverrideSchematics значение false
```

<a id="sym-665919"></a>

## AMassSpawner::AMassSpawner::FConstructorStatics::FConstructorStatics

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 99 · function

```
AMassSpawner::AMassSpawner::FConstructorStatics::FConstructorStatics()
```

AST · строки 99–104

```
100 Инициализирует — : IconTextureObject(TEXT("/MassGameplay/S_MassCrowd")) , MassSpawnerID(TEXT("MassSpawner")) , MassSpawnerName(NSLOCTEXT("SpriteCategory", "MassSpawner", "MassSpawner"))
103 Пустое тело функции.
```

<a id="sym-665920"></a>

## AMassSpawner::PostLoad

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 127 · function

```
void AMassSpawner::PostLoad()
```

AST · строки 127–140

```
129 Вызывает Super::PostLoad()
131 Перебор — for (FMassSpawnDataGenerator& SpawnPointsGenerator : SpawnDataGenerators)
133   Если (SpawnPointsGenerator.GeneratorClass)
135     Записывает в SpawnPointsGenerator.GeneratorInstance значение NewObject<UMassEntitySpawnDataGeneratorBase>(this, SpawnPointsGenerator.GeneratorClass)
136     Записывает в SpawnPointsGenerator.GeneratorClass значение nullptr
137     Вызывает MarkPackageDirty()
```

<a id="sym-665921"></a>

## AMassSpawner::PostRegisterAllComponents

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 142 · function

```
void AMassSpawner::PostRegisterAllComponents()
```

AST · строки 142–168

```
144 Вызывает Super::PostRegisterAllComponents()
146 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
148   Объявляет — UWorld* World = GetWorld();
149   Вызывает check(World)
155   Если (GEngine->GetNetMode(GetWorld()) == NM_Client)
157     Объявляет — UMassSpawnerSubsystem* MassSpawnerSubsystem = UWorld::GetSubsystem<UMassSpawnerSubsystem>(World);
158     Если (MassSpawnerSubsystem)
160       Вызывает RegisterEntityTemplates()
162     Иначе
164       Вызывает FWorldDelegates::OnPostWorldInitialization.AddUObject(this, &AMassSpawner::OnPostWorldInit)
```

<a id="sym-665922"></a>

## AMassSpawner::OnPostWorldInit

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 170 · function

```
void AMassSpawner::OnPostWorldInit(UWorld * World,const UWorld::InitializationValues)
```

AST · строки 170–181

```
172 Если (World == GetWorld())
174   Объявляет — UMassSpawnerSubsystem* MassSpawnerSubsystem = UWorld::GetSubsystem<UMassSpawnerSubsystem>(World);
175   Вызывает check(MassSpawnerSubsystem)
177   Вызывает RegisterEntityTemplates()
179   Вызывает FWorldDelegates::OnPostWorldInitialization.Remove(OnPostWorldInitDelegateHandle)
```

<a id="sym-665923"></a>

## AMassSpawner::BeginDestroy

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 183 · function

```
void AMassSpawner::BeginDestroy()
```

AST · строки 183–195

```
185 Вызывает FWorldDelegates::OnPostWorldInitialization.Remove(OnPostWorldInitDelegateHandle)
187 Вызывает DoDespawning()
189 Если (StreamingHandle.IsValid() && StreamingHandle->IsActive())
191   Вызывает StreamingHandle->CancelHandle()
194 Вызывает Super::BeginDestroy()
```

<a id="sym-665924"></a>

## AMassSpawner::BeginPlay

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 197 · function

```
void AMassSpawner::BeginPlay()
```

AST · строки 197–226

```
199 Вызывает check(GEngine)
201 Вызывает Super::BeginPlay()
203 Объявляет — const ENetMode NetMode = GEngine->GetNetMode(GetWorld());
205 Если (bAutoSpawnOnBeginPlay && NetMode != NM_Client)
207   Объявляет — const UMassSimulationSubsystem* MassSimulationSubsystem = UWorld::GetSubsystem<UMassSimulationSubsystem>(GetWorld());
208   Если (MassSimulationSubsystem == nullptr || MassSimulationSubsystem->IsSimulationStarted())
210     Вызывает DoSpawning()
212   Иначе
215     Записывает в SimulationStartedHandle значение UMassSimulationSubsystem::GetOnSimulationStarted().AddLambda([this](UWorld* InWorld) { UWorld* World = GetWorld(); if (World == InWorld) { DoSpawning(); } })
```

<a id="sym-665925"></a>

## AMassSpawner::BeginPlay::__anon317ac72e0402

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 216 · function

```
AMassSpawner::BeginPlay::__anon317ac72e0402(UWorld* InWorld)
```

Лямбда AST · строки 216–223

```
215 Захват лямбды — [this]
217 Объявляет — UWorld* World = GetWorld();
219 Если (World == InWorld)
221   Вызывает DoSpawning()
```

<a id="sym-665926"></a>

## AMassSpawner::EndPlay

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 228 · function

```
void AMassSpawner::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 228–240

```
230 Вызывает UMassSimulationSubsystem::GetOnSimulationStarted().Remove(SimulationStartedHandle)
232 Если (StreamingHandle.IsValid() && StreamingHandle->IsActive())
234   Вызывает StreamingHandle->CancelHandle()
237 Вызывает DoDespawning()
239 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-665927"></a>

## AMassSpawner::PostEditChangeProperty

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 243 · function

```
void AMassSpawner::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 243–262

```
245 Объявляет — static const FName EntityTypesName = GET_MEMBER_NAME_CHECKED(AMassSpawner, EntityTypes);
247 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
249 Если (PropertyChangedEvent.Property)
251   Объявляет — const FName PropName = PropertyChangedEvent.Property->GetFName();
252   Если (PropName == EntityTypesName)
255     Объявляет — UMassSpawnerSubsystem* SpawnerSystem = UWorld::GetSubsystem<UMassSpawnerSubsystem>(GetWorld());
256     Если (SpawnerSystem)
258       Вызывает RegisterEntityTemplates()
```

<a id="sym-665928"></a>

## AMassSpawner::DEBUG_Spawn

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 264 · function

```
void AMassSpawner::DEBUG_Spawn()
```

Передаёт управление DoSpawning без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 264–267

```
266 Вызывает DoSpawning()
```

<a id="sym-665929"></a>

## AMassSpawner::DEBUG_Clear

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 269 · function

```
void AMassSpawner::DEBUG_Clear()
```

Передаёт управление DoDespawning без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 269–272

```
271 Вызывает DoDespawning()
```

<a id="sym-665930"></a>

## AMassSpawner::RegisterEntityTemplates

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 276 · function

```
void AMassSpawner::RegisterEntityTemplates()
```

AST · строки 276–287

```
278 Объявляет — UWorld* World = GetWorld();
279 Вызывает check(World)
280 Перебор — for (FMassSpawnedEntityType& EntityType : EntityTypes)
282   Если (const UMassEntityConfigAsset* EntityConfig = EntityType.GetEntityConfig())
284     Вызывает EntityConfig->GetOrCreateEntityTemplate(*World)
```

<a id="sym-665931"></a>

## AMassSpawner::DoSpawning

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 289 · function

```
void AMassSpawner::DoSpawning()
```

AST · строки 289–374

```
292 Если (SpawnDataGenerators.Num() == 0)
294   Вызывает UE_VLOG_UELOG(this, LogMassSpawner, Warning, TEXT("No Spawn Data Generators configured."))
295   Завершает вызов без значения
298 Если (EntityTypes.Num() == 0)
300   Вызывает UE_VLOG_UELOG(this, LogMassSpawner, Warning, TEXT("No EntityTypes configured."))
301   Завершает вызов без значения
304 Вызывает AllGeneratedResults.Reset()
306 Объявляет — float TotalProportion = 0.0f;
307 Перебор — for (FMassSpawnDataGenerator& Generator : SpawnDataGenerators)
309   Если (Generator.GeneratorInstance)
311     Записывает в Generator.bDataGenerated значение false
312     Обновляет TotalProportion операцией += с Generator.Proportion
316 Если (TotalProportion <= 0.0f)
318   Вызывает UE_VLOG_UELOG(this, LogMassSpawner, Error, TEXT("The total combined proportion of all the generator needs to be greater than 0."))
319   Завершает вызов без значения
323 Если (StreamingHandle.IsValid() && StreamingHandle->IsActive())
326   Вызывает StreamingHandle->CancelHandle()
328 Объявляет — TArray<FSoftObjectPath> AssetsToLoad;
329 Перебор — for (const FMassSpawnedEntityType& EntityType : EntityTypes)
331   Если (!EntityType.IsLoaded())
333     Вызывает AssetsToLoad.Add(EntityType.EntityConfig.ToSoftObjectPath())
337 Объявляет — const int32 TotalSpawnCount = GetSpawnCount();
339 Объявляет — auto GenerateSpawningPoints = [this, TotalSpawnCount, TotalProportion]() { int32 SpawnCountRemaining = TotalSpawnCount; float ProportionRemaining = TotalProportion; for (FMassSpawnDataGenerator& Generator : SpawnDataGenerators) { if (Generator.Proportion == 0.0f || ProportionRemaining <= 0.0f) { // If there's nothing to spawn, mark the generator done as OnSpawnDataGenerationFinished() will wait for all generators to complete before the actual spawning. Generator.bDataGenerated = true; continue; } if (Generator.GeneratorInstance) { const float ProportionRatio = FMath::Min(Generator.Proportion / ProportionRemaining, 1.0f); const int32 SpawnCount = FMath::CeilToInt(static_cast<float>(SpawnCountRemaining) * ProportionRatio); FFinishedGeneratingSpawnDataSignature Delegate = FFinishedGeneratingSpawnDataSignature::CreateUObject(this, &AMassSpawner::OnSpawnDataGenerationFinished, &Generator); Generator.GeneratorInstance->Generate(*this, EntityTypes, SpawnCount, Delegate); SpawnCountRemaining -= SpawnCount; ProportionRemaining -= Generator.Proportion; } } };
365 Если (AssetsToLoad.Num())
367   Объявляет — FStreamableManager& StreamableManager = UAssetManager::GetStreamableManager();
368   Записывает в StreamingHandle значение StreamableManager.RequestAsyncLoad(AssetsToLoad, FStreamableDelegate::CreateWeakLambda(this, GenerateSpawningPoints))
370 Иначе
372   Вызывает GenerateSpawningPoints()
```

<a id="sym-665932"></a>

## AMassSpawner::DoSpawning::__anon317ac72e0502

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 340 · function

```
AMassSpawner::DoSpawning::__anon317ac72e0502()
```

Лямбда AST · строки 340–363

```
339 Захват лямбды — [this, TotalSpawnCount, TotalProportion]
341 Объявляет — int32 SpawnCountRemaining = TotalSpawnCount;
342 Объявляет — float ProportionRemaining = TotalProportion;
343 Перебор — for (FMassSpawnDataGenerator& Generator : SpawnDataGenerators)
345   Если (Generator.Proportion == 0.0f || ProportionRemaining <= 0.0f)
348     Записывает в Generator.bDataGenerated значение true
349     Переходит к следующей итерации — continue;
352   Если (Generator.GeneratorInstance)
354     Объявляет — const float ProportionRatio = FMath::Min(Generator.Proportion / ProportionRemaining, 1.0f);
355     Объявляет — const int32 SpawnCount = FMath::CeilToInt(static_cast<float>(SpawnCountRemaining) * ProportionRatio);
357     Объявляет — FFinishedGeneratingSpawnDataSignature Delegate = FFinishedGeneratingSpawnDataSignature::CreateUObject(this, &AMassSpawner::OnSpawnDataGenerationFinished, &Generator);
358     Вызывает Generator.GeneratorInstance->Generate(*this, EntityTypes, SpawnCount, Delegate)
359     Обновляет SpawnCountRemaining операцией -= с SpawnCount
360     Обновляет ProportionRemaining операцией -= с Generator.Proportion
```

<a id="sym-665933"></a>

## AMassSpawner::OnSpawnDataGenerationFinished

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 376 · function

```
void AMassSpawner::OnSpawnDataGenerationFinished(TConstArrayView<FMassEntitySpawnDataGeneratorResult> Results,FMassSpawnDataGenerator * FinishedGenerator)
```

AST · строки 376–409

```
378 Если (UWorld* World = GetWorld())
380   Если (World->bIsTearingDown || World->IsCleanedUp())
382     Завершает вызов без значения
387 Вызывает AllGeneratedResults.Append(Results.GetData(), Results.Num())
389 Объявляет — bool bAllSpawnPointsGenerated = true;
390 Объявляет — bool bFoundFinishedGenerator = false;
391 Перебор — for (FMassSpawnDataGenerator& Generator : SpawnDataGenerators)
393   Если (&Generator == FinishedGenerator)
395     Записывает в Generator.bDataGenerated значение true
396     Записывает в bFoundFinishedGenerator значение true
399   Обновляет bAllSpawnPointsGenerated операцией &= с Generator.bDataGenerated
402 Вызывает checkf(bFoundFinishedGenerator, TEXT("Something went wrong, we are receiving a callback on an unknow spawn point generator"))
404 Если (bAllSpawnPointsGenerated)
406   Вызывает SpawnGeneratedEntities(AllGeneratedResults)
407   Вызывает AllGeneratedResults.Reset()
```

<a id="sym-665934"></a>

## AMassSpawner::GetSpawnCount

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 411 · function

```
int32 AMassSpawner::GetSpawnCount() const
```

AST · строки 411–415

```
413 Объявляет — const float FinalSpawningCountScale = SpawningCountScale * UE::MassSpawner::ScalabilitySpawnDensityMultiplier;
414 Возвращает static_cast<int32>(FinalSpawningCountScale * static_cast<float>(Count))
```

<a id="sym-665935"></a>

## AMassSpawner::GetPostSpawnProcessor

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 417 · function

```
UMassProcessor * AMassSpawner::GetPostSpawnProcessor(TSubclassOf<UMassProcessor> ProcessorClass)
```

AST · строки 417–445

```
419 Если (!ProcessorClass)
421   Возвращает nullptr
424 Объявляет — TObjectPtr<UMassProcessor>* const Initializer = PostSpawnProcessors.FindByPredicate([ProcessorClass](const UMassProcessor* Processor) { return Processor && Processor->GetClass() == ProcessorClass; } );
430 Если (Initializer)
432   Возвращает *Initializer
435 Объявляет — UMassProcessor* NewInitializer = NewObject<UMassProcessor>(this, ProcessorClass);
436 Объявляет — FMassEntityManager* EntityManager = UE::Mass::Utils::GetEntityManager(this);
437 Если (ensureMsgf(EntityManager, TEXT("Unable to determine the current MassEntityManager")))
439   Вызывает NewInitializer->CallInitialize(this, EntityManager->AsShared())
440   Вызывает PostSpawnProcessors.Add(NewInitializer)
441   Возвращает NewInitializer
444 Возвращает nullptr
```

<a id="sym-665936"></a>

## AMassSpawner::GetPostSpawnProcessor::__anon317ac72e0602

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 425 · function

```
AMassSpawner::GetPostSpawnProcessor::__anon317ac72e0602(const UMassProcessor* Processor)
```

Лямбда AST · строки 425–427

```
424 Захват лямбды — [ProcessorClass]
426 Возвращает Processor && Processor->GetClass() == ProcessorClass
```

<a id="sym-665937"></a>

## AMassSpawner::SpawnGeneratedEntities

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 447 · function

```
void AMassSpawner::SpawnGeneratedEntities(TConstArrayView<FMassEntitySpawnDataGeneratorResult> Results)
```

AST · строки 447–552

```
449 Объявляет — UMassSpawnerSubsystem* SpawnerSystem = UWorld::GetSubsystem<UMassSpawnerSubsystem>(GetWorld());
450 Если (SpawnerSystem == nullptr)
452   Вызывает UE_VLOG_UELOG(this, LogMassSpawner, Error, TEXT("UMassSpawnerSubsystem missing while trying to spawn entities"))
453   Завершает вызов без значения
456 Ветка препроцессора — #if WITH_EDITOR
457   Перебор — for (FMassSpawnedEntityType& EntityType : EntityTypes)
459     Если (UMassEntityConfigAsset* EntityConfig = EntityType.GetEntityConfig())
461       Вызывает EntityConfig->AddTrait(UMassCreatedBySpawnerTrait::StaticClass())
466 Объявляет — UWorld* World = GetWorld();
467 Вызывает check(World)
469 Объявляет — UMassEntitySubsystem* EntitySubsystem = World->GetSubsystemChecked<UMassEntitySubsystem>();
470 Объявляет — FMassEntityManager& EntityManager = EntitySubsystem->GetMutableEntityManager();
472 Объявляет — int32 TotalNum = 0;
473 Объявляет — const int32 StartIndex = AllSpawnedEntities.Num();
475 Перебор — for (const FMassEntitySpawnDataGeneratorResult& Result : Results)
477   Если (Result.NumEntities <= 0)
479     Переходит к следующей итерации — continue;
482   Вызывает check(EntityTypes.IsValidIndex(Result.EntityConfigIndex))
483   Вызывает check(Result.SpawnDataProcessor != nullptr)
485   Объявляет — const FMassSpawnedEntityType& EntityType = EntityTypes[Result.EntityConfigIndex];
487   Если (const UMassEntityConfigAsset* EntityConfig = EntityType.GetEntityConfig())
489     Объявляет — const FMassEntityTemplate& EntityTemplate = EntityConfig->GetOrCreateEntityTemplate(*World);
490     Если (EntityTemplate.IsValid())
492       Объявляет — FSpawnedEntities& SpawnedEntities = AllSpawnedEntities.AddDefaulted_GetRef();
493       Записывает в SpawnedEntities.TemplateID значение EntityTemplate.GetTemplateID()
494       Вызывает SpawnerSystem->SpawnEntities(EntityTemplate.GetTemplateID(), Result.NumEntities, Result.SpawnData, Result.SpawnDataProcessor, SpawnedEntities.Entities)
495       Обновляет TotalNum операцией += с SpawnedEntities.Entities.Num()
497       Ветка препроцессора — #if WITH_EDITOR
498         Перебор — for (FMassEntityHandle Entity : SpawnedEntities.Entities)
500           Если (FMassCreatedBySpawner* CreatedBy = EntityManager.GetFragmentDataPtr<FMassCreatedBySpawner>(Entity))
502             Записывает в CreatedBy->Spawner значение this
511 Если (TotalNum)
513   Объявляет — TArray<UMassProcessor*> Processors;
514   Объявляет — TSet<TSubclassOf<UMassProcessor>> AddedProcessorClasses;
516   Перебор — for (const FMassEntitySpawnDataGeneratorResult& Result : Results)
518     Перебор — for (const TSubclassOf<UMassProcessor>& ProcessorClass : Result.PostSpawnProcessors)
520       Если (AddedProcessorClasses.Contains(ProcessorClass) == false)
522         Если (UMassProcessor* Processor = GetPostSpawnProcessor(ProcessorClass))
524           Вызывает Processors.Add(Processor)
526         Вызывает AddedProcessorClasses.Add(ProcessorClass)
531   Если (Processors.Num() > 0)
533     Объявляет — FMassProcessingContext ProcessingContext(EntityManager, /*TimeDelta=*/0.0f);
536     Объявляет — TArray<FMassEntityHandle> AllEntities;
537     Вызывает AllEntities.Reserve(TotalNum)
539     Цикл — for (int32 Index = StartIndex; Index < AllSpawnedEntities.Num(); ++Index)
541       Вызывает AllEntities.Append(AllSpawnedEntities[Index].Entities)
545     Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
546     Вызывает UE::Mass::Utils::CreateEntityCollections(EntityManager, AllEntities, FMassArchetypeEntityCollection::NoDuplicates, EntityCollections)
547     Вызывает UE::Mass::Executor::RunProcessorsView(Processors, ProcessingContext, EntityCollections)
551 Вызывает OnSpawningFinishedEvent.Broadcast()
```

<a id="sym-665938"></a>

## AMassSpawner::DoDespawning

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 554 · function

```
void AMassSpawner::DoDespawning()
```

AST · строки 554–575

```
556 Если (AllSpawnedEntities.IsEmpty())
558   Завершает вызов без значения
561 Объявляет — UMassSpawnerSubsystem* SpawnerSystem = UWorld::GetSubsystem<UMassSpawnerSubsystem>(GetWorld());
562 Если (SpawnerSystem == nullptr)
564   Вызывает UE_LOGF(LogMassSpawner, Error, "UMassSpawnerSubsystem missing while trying to despawn entities")
565   Завершает вызов без значения
568 Перебор — for (const FSpawnedEntities& SpawnedEntities : AllSpawnedEntities)
570   Вызывает SpawnerSystem->DestroyEntities(SpawnedEntities.Entities)
572 Вызывает AllSpawnedEntities.Reset()
574 Вызывает OnDespawningFinishedEvent.Broadcast()
```

<a id="sym-665939"></a>

## AMassSpawner::DoDespawning

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 577 · function

```
void AMassSpawner::DoDespawning(TConstArrayView<FMassEntityHandle> EntitiesToIgnore)
```

AST · строки 577–605

```
581 Объявляет — TArray<FSpawnedEntities> AllEntitiesToKeep;
582 Перебор — for (FSpawnedEntities& SpawnedEntities : AllSpawnedEntities)
584   Объявляет — FSpawnedEntities* EntitiesToKeep = nullptr;
585   Перебор — for (const FMassEntityHandle& EntityToIgnore : EntitiesToIgnore)
587     Если (SpawnedEntities.Entities.RemoveSingleSwap(EntityToIgnore, EAllowShrinking::No))
589       Если (!EntitiesToKeep)
591         Записывает в EntitiesToKeep значение &AllEntitiesToKeep.AddDefaulted_GetRef()
592         Записывает в EntitiesToKeep->TemplateID значение SpawnedEntities.TemplateID
595       Вызывает EntitiesToKeep->Entities.Add(EntityToIgnore)
601 Вызывает DoDespawning()
604 Записывает в AllSpawnedEntities значение AllEntitiesToKeep
```

<a id="sym-665940"></a>

## AMassSpawner::DespawnEntity

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 607 · function

```
bool AMassSpawner::DespawnEntity(const FMassEntityHandle Entity)
```

AST · строки 607–627

```
609 Объявляет — UMassSpawnerSubsystem* SpawnerSystem = UWorld::GetSubsystem<UMassSpawnerSubsystem>(GetWorld());
610 Если (SpawnerSystem == nullptr)
612   Вызывает UE_LOGF(LogMassSpawner, Error, "UMassSpawnerSubsystem missing while trying to despawn a single entity")
613   Возвращает false
616 Перебор — for (FSpawnedEntities& SpawnedEntities : AllSpawnedEntities)
618   Объявляет — const int32 Index = SpawnedEntities.Entities.Find(Entity);
619   Если (Index != INDEX_NONE)
621     Вызывает SpawnerSystem->DestroyEntities(MakeArrayView(&Entity, 1))
622     Вызывает SpawnedEntities.Entities.RemoveAtSwap(Index, EAllowShrinking::No)
623     Возвращает true
626 Возвращает false
```

<a id="sym-665941"></a>

## AMassSpawner::GetCount

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 629 · function

```
int32 AMassSpawner::GetCount() const
```

AST · строки 629–632

```
631 Возвращает Count
```

<a id="sym-665942"></a>

## AMassSpawner::GetSpawningCountScale

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 634 · function

```
float AMassSpawner::GetSpawningCountScale() const
```

AST · строки 634–637

```
636 Возвращает SpawningCountScale
```

<a id="sym-665943"></a>

## AMassSpawner::ClearTemplates

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 639 · function

```
void AMassSpawner::ClearTemplates()
```

AST · строки 639–651

```
641 Объявляет — UWorld* World = GetWorld();
642 Вызывает check(World)
644 Перебор — for (FMassSpawnedEntityType& EntityType : EntityTypes)
646   Если (const UMassEntityConfigAsset* EntityConfig = EntityType.GetEntityConfig())
648     Вызывает EntityConfig->DestroyEntityTemplate(*World)
```

<a id="sym-665944"></a>

## AMassSpawner::UnloadConfig

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawner.cpp, строка 653 · function

```
void AMassSpawner::UnloadConfig()
```

AST · строки 653–666

```
656 Вызывает ClearTemplates()
657 Перебор — for (FMassSpawnedEntityType& EntityType : EntityTypes)
659   Вызывает EntityType.UnloadEntityConfig()
662 Если (StreamingHandle.IsValid() && StreamingHandle->IsActive())
664   Вызывает StreamingHandle->CancelHandle()
```

<a id="sym-665945"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawnerModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogMassSpawner)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-665946"></a>

## FMassSpawnerModule::StartupModule

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawnerModule.cpp, строка 13 · prototype

```
void FMassSpawnerModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-665947"></a>

## FMassSpawnerModule::ShutdownModule

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawnerModule.cpp, строка 14 · prototype

```
void FMassSpawnerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0666.md#sym-665949)

<a id="sym-665948"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawnerModule.cpp, строка 17 · function

```
IMPLEMENT_MODULE(FMassSpawnerModule,MassSpawner)
```

Границы Ctags · строки 17–24

```
22 Пустое тело функции.
```

<a id="sym-665949"></a>

## FMassSpawnerModule::ShutdownModule

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawnerModule.cpp, строка 27 · function

```
void FMassSpawnerModule::ShutdownModule()
```

AST · строки 27–31

```
28 Пустое тело функции.
```

<a id="sym-665950"></a>

## UMassSpawnerSubsystem::UMassSpawnerSubsystem

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawnerSubsystem.cpp, строка 25 · function

```
UMassSpawnerSubsystem::UMassSpawnerSubsystem()
```

AST · строки 25–29

```
26 Инициализирует — : TemplateRegistryInstance(this)
27 Пустое тело функции.
```

<a id="sym-665951"></a>

## UMassSpawnerSubsystem::Initialize

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawnerSubsystem.cpp, строка 31 · function

```
void UMassSpawnerSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 31–43

```
33 Вызывает Super::Initialize(Collection)
37 Вызывает Collection.InitializeDependency<UMassSimulationSubsystem>()
39 Объявляет — UWorld* World = GetWorld();
40 Вызывает check(World)
41 Записывает в EntityManager значение UE::Mass::Utils::GetEntityManagerChecked(*World).AsShared()
42 Вызывает TemplateRegistryInstance.Initialize(EntityManager)
```

<a id="sym-665952"></a>

## UMassSpawnerSubsystem::Deinitialize

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawnerSubsystem.cpp, строка 45 · function

```
void UMassSpawnerSubsystem::Deinitialize()
```

AST · строки 45–51

```
47 Вызывает EntityManager.Reset()
48 Вызывает TemplateRegistryInstance.ShutDown()
50 Вызывает Super::Deinitialize()
```

<a id="sym-665953"></a>

## UMassSpawnerSubsystem::SpawnEntities

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawnerSubsystem.cpp, строка 53 · function

```
TSharedPtr<FMassEntityManager::FEntityCreationContext> UMassSpawnerSubsystem::SpawnEntities(const FMassEntityTemplate & EntityTemplate,const uint32 NumberToSpawn,TArray<FMassEntityHandle> & OutEntities)
```

AST · строки 53–65

```
55 Вызывает check(EntityManager)
56 Вызывает check(EntityTemplate.IsValid())
58 Если (NumberToSpawn == 0)
60   Вызывает UE_VLOG(this, LogMassSpawner, Warning, TEXT("Trying to spawn 0 entities. This would cause inefficiency. Bailing out with result FALSE."))
61   Возвращает {}
64 Возвращает DoSpawning(EntityTemplate, NumberToSpawn, FStructView(), TSubclassOf<UMassProcessor>(), OutEntities)
```

<a id="sym-665954"></a>

## UMassSpawnerSubsystem::SpawnEntities

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawnerSubsystem.cpp, строка 67 · function

```
TSharedPtr<FMassEntityManager::FEntityCreationContext> UMassSpawnerSubsystem::SpawnEntities(FMassEntityTemplateID TemplateID,const uint32 NumberToSpawn,FConstStructView SpawnData,TSubclassOf<UMassProcessor> InitializerClass,TArray<FMassEntityHandle> & OutEntities)
```

AST · строки 67–75

```
69 Вызывает check(TemplateID.IsValid())
71 Объявляет — const TSharedRef<FMassEntityTemplate>* EntityTemplate = TemplateRegistryInstance.FindTemplateFromTemplateID(TemplateID);
72 Вызывает checkf(EntityTemplate, TEXT("SpawnEntities: TemplateID must have been registered!"))
74 Возвращает DoSpawning(EntityTemplate->Get(), NumberToSpawn, SpawnData, InitializerClass, OutEntities)
```

<a id="sym-665955"></a>

## UMassSpawnerSubsystem::DestroyEntities

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawnerSubsystem.cpp, строка 77 · function

```
void UMassSpawnerSubsystem::DestroyEntities(TConstArrayView<FMassEntityHandle> Entities)
```

AST с фрагментами · строки 77–92

```
79 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("MassSpawnerSubsystem_DestroyEntities")
81 Вызывает check(EntityManager)
82 Вызывает checkf(!EntityManager->IsProcessing() , TEXT("%s called while MassEntity processing in progress. This is unsupported and dangerous!"), ANSI_TO_TCHAR(__FUNCTION__))
85 Объявляет — UWorld* World = GetWorld();
86 Вызывает check(World)
89 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
90 Вызывает UE::Mass::Utils::CreateEntityCollections(*EntityManager.Get(), Entities, FMassArchetypeEntityCollection::NoDuplicates, EntityCollections)
91 Вызывает EntityManager->BatchDestroyEntityChunks(EntityCollections)
```

<a id="sym-665956"></a>

## UMassSpawnerSubsystem::GetSpawnDataInitializer

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawnerSubsystem.cpp, строка 94 · function

```
UMassProcessor * UMassSpawnerSubsystem::GetSpawnDataInitializer(TSubclassOf<UMassProcessor> InitializerClass)
```

AST · строки 94–116

```
96 Если (!InitializerClass || !EntityManager)
98   Возвращает nullptr
101 Объявляет — TObjectPtr<UMassProcessor>* const Initializer = SpawnDataInitializers.FindByPredicate([InitializerClass](const UMassProcessor* Processor) { return Processor && Processor->GetClass() == InitializerClass; } );
107 Если (Initializer == nullptr)
109   Объявляет — UMassProcessor* NewInitializer = NewObject<UMassProcessor>(this, InitializerClass);
110   Вызывает NewInitializer->CallInitialize(this, EntityManager.ToSharedRef())
111   Вызывает SpawnDataInitializers.Add(NewInitializer)
112   Возвращает NewInitializer
115 Возвращает *Initializer
```

<a id="sym-665957"></a>

## UMassSpawnerSubsystem::GetSpawnDataInitializer::__anon1b876b1d0102

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawnerSubsystem.cpp, строка 102 · function

```
UMassSpawnerSubsystem::GetSpawnDataInitializer::__anon1b876b1d0102(const UMassProcessor* Processor)
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [InitializerClass]
103 Возвращает Processor && Processor->GetClass() == InitializerClass
```

<a id="sym-665958"></a>

## UMassSpawnerSubsystem::DoSpawning

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawnerSubsystem.cpp, строка 118 · function

```
TSharedPtr<FMassEntityManager::FEntityCreationContext> UMassSpawnerSubsystem::DoSpawning(const FMassEntityTemplate & EntityTemplate,const int32 NumToSpawn,FConstStructView SpawnData,TSubclassOf<UMassProcessor> InitializerClass,TArray<FMassEntityHandle> & OutEntities)
```

AST с фрагментами · строки 118–171

```
120 Вызывает check(EntityManager)
121 Вызывает check(EntityTemplate.GetArchetype().IsValid())
122 Вызывает UE_VLOG(this, LogMassSpawner, Log, TEXT("Spawning with EntityTemplate:\n%s"), *EntityTemplate.DebugGetDescription(EntityManager.Get()))
124 Если (NumToSpawn <= 0)
126   Вызывает UE_VLOG(this, LogMassSpawner, Warning, TEXT("%s: Trying to spawn %d entities. Ignoring."), ANSI_TO_TCHAR(__FUNCTION__), NumToSpawn)
127   Возвращает {}
130 Операция — LLM_SCOPE_BYNAME(TEXT("Mass/Spawner")) //TRACE_CPUPROFILER_EVENT_SCOPE_STR("MassSpawnerSubsystem DoSpawning"); // 1. Create required number of entities with EntityTemplate.Archetype TArray<FMassEntityHandle> SpawnedEntities
135 Объявляет — TSharedRef<FMassEntityManager::FEntityCreationContext> CreationContext = EntityManager->BatchCreateEntities(EntityTemplate.GetArchetype(), EntityTemplate.GetSharedFragmentValues(), NumToSpawn, SpawnedEntities);
138 Если (SpawnedEntities.Num())
142   Объявляет — TConstArrayView<FInstancedStruct> FragmentInstances = EntityTemplate.GetInitialFragmentValues();
147   Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
148   Вызывает UE::Mass::Utils::CreateEntityCollections(*EntityManager, SpawnedEntities, FMassArchetypeEntityCollection::NoDuplicates, EntityCollections)
149   Вызывает EntityManager->BatchSetEntityFragmentValues(EntityCollections, FragmentInstances)
153   Объявляет — UMassProcessor* SpawnDataInitializer = SpawnData.IsValid() ? GetSpawnDataInitializer(InitializerClass) : nullptr;
157   Если (SpawnDataInitializer)
159     Объявляет — FMassProcessingContext ProcessingContext(EntityManager, /*TimeDelta=*/0.0f, /*bInFlushCommandBuffer=*/false);
160     Записывает в ProcessingContext.AuxData значение SpawnData
161     Вызывает UE::Mass::Executor::RunProcessorsView(MakeArrayView(&SpawnDataInitializer, 1), ProcessingContext, EntityCollections)
164   Вызывает OutEntities.Append(MoveTemp(SpawnedEntities))
170 Возвращает CreationContext
```

<a id="sym-665959"></a>

## UMassSpawnerSubsystem::GetMassEntityTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawnerSubsystem.cpp, строка 173 · function

```
const FMassEntityTemplate * UMassSpawnerSubsystem::GetMassEntityTemplate(FMassEntityTemplateID TemplateID) const
```

AST · строки 173–178

```
175 Вызывает check(TemplateID.IsValid())
176 Объявляет — const TSharedRef<FMassEntityTemplate>* TemplateFound = TemplateRegistryInstance.FindTemplateFromTemplateID(TemplateID);
177 Возвращает TemplateFound ? &TemplateFound->Get() : nullptr
```

<a id="sym-665960"></a>

## UE::MassSpawner::HashTraits

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawnerTypes.cpp, строка 12 · function

```
uint32 UE::MassSpawner::HashTraits(TConstArrayView<UMassEntityTraitBase * > CombinedTraits)
```

AST · строки 12–35

```
14 Операция — class FArchiveObjectCRC32AgentConfig : public FArchiveObjectCrc32 { public: virtual bool ShouldSkipProperty(const FProperty* InProperty) const override { check(InProperty); return FArchiveObjectCrc32::ShouldSkipProperty(InProperty) || InProperty->HasAllPropertyFlags(CPF_Transient); } }
24 Объявляет — uint32 CRC = 0;
25 Перебор — for (UMassEntityTraitBase* Trait : CombinedTraits)
27   Объявляет — FArchiveObjectCRC32AgentConfig Archive;
28   Записывает в CRC значение Archive.Crc32(Trait, CRC)
31   Вызывает check(Trait && Trait->GetClass())
32   Записывает в CRC значение HashCombine(CRC, GetTypeHash(Trait->GetClass()->GetName()))
34 Возвращает CRC
```

<a id="sym-665961"></a>

## UE::MassSpawner::HashTraits::FArchiveObjectCRC32AgentConfig::ShouldSkipProperty

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawnerTypes.cpp, строка 17 · function

```
bool UE::MassSpawner::HashTraits::FArchiveObjectCRC32AgentConfig::ShouldSkipProperty(const FProperty * InProperty) const
```

AST · строки 17–21

```
19 Вызывает check(InProperty)
20 Возвращает FArchiveObjectCrc32::ShouldSkipProperty(InProperty) || InProperty->HasAllPropertyFlags(CPF_Transient)
```

<a id="sym-665962"></a>

## FMassSpawnedEntityType::GetEntityConfig

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawnerTypes.cpp, строка 41 · function

```
const UMassEntityConfigAsset * FMassSpawnedEntityType::GetEntityConfig() const
```

AST · строки 41–48

```
43 Если (EntityConfigPtr == nullptr)
45   Записывает в EntityConfigPtr значение EntityConfig.LoadSynchronous()
47 Возвращает EntityConfigPtr
```

<a id="sym-665963"></a>

## FMassSpawnedEntityType::GetEntityConfig

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassSpawnerTypes.cpp, строка 50 · function

```
UMassEntityConfigAsset * FMassSpawnedEntityType::GetEntityConfig()
```

AST · строки 50–57

```
52 Если (EntityConfigPtr == nullptr)
54   Записывает в EntityConfigPtr значение EntityConfig.LoadSynchronous()
56 Возвращает EntityConfigPtr
```

<a id="sym-665964"></a>

## UMassTranslator::UMassTranslator

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassTranslator.cpp, строка 12 · function

```
UMassTranslator::UMassTranslator()
```

AST · строки 12–16

```
14 Записывает в bAutoRegisterWithProcessingPhases значение true
15 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::All
```

<a id="sym-665965"></a>

## UMassTranslator::AddRequiredTagsToQuery

Plugins/Runtime/MassGameplay/Source/MassSpawner/Private/MassTranslator.cpp, строка 18 · function

```
void UMassTranslator::AddRequiredTagsToQuery(FMassEntityQuery & EntityQuery)
```

AST · строки 18–21

```
20 Вызывает EntityQuery.AddTagRequirements<EMassFragmentPresence::All>(RequiredTags)
```

<a id="sym-665966"></a>

## IMassSpawnerModule::Get

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/IMassSpawnerModule.h, строка 25 · function

```
IMassSpawnerModule & IMassSpawnerModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked<IMassSpawnerModule>( "MassSpawner" )
```

<a id="sym-665967"></a>

## IMassSpawnerModule::IsAvailable

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/IMassSpawnerModule.h, строка 35 · function

```
bool IMassSpawnerModule::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "MassSpawner" )
```

<a id="sym-665968"></a>

## UMassAssortedFragmentsTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassAssortedFragmentsTrait.h, строка 22 · prototype

```
void UMassAssortedFragmentsTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665852)

<a id="sym-665969"></a>

## FMassEntityConfig::FMassEntityConfig

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 31 · prototype

```
FMassEntityConfig::FMassEntityConfig()
```

[Разбор связанной реализации](symbols-0666.md#sym-665853)

<a id="sym-665970"></a>

## FMassEntityConfig::FMassEntityConfig

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 32 · prototype

```
FMassEntityConfig::FMassEntityConfig(UObject & InOwner)
```

[Разбор связанной реализации](symbols-0666.md#sym-665854)

<a id="sym-665971"></a>

## FMassEntityConfig::GetOrCreateEntityTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 37 · prototype

```
const FMassEntityTemplate & FMassEntityConfig::GetOrCreateEntityTemplate(const UWorld & World) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665856)

Комментарий исходника

```
Create entity template based on the features included in this config.
 @param World in which we are creating the template.
```

<a id="sym-665972"></a>

## FMassEntityConfig::DestroyEntityTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 39 · prototype

```
void FMassEntityConfig::DestroyEntityTemplate(const UWorld & World) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665857)

<a id="sym-665973"></a>

## FMassEntityConfig::GetEntityTemplateChecked

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 44 · prototype

```
const FMassEntityTemplate & FMassEntityConfig::GetEntityTemplateChecked(const UWorld & World) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665858)

Комментарий исходника

```
Fetches the EntityTemplate for given World, fails a check if one cannot be found.
```

<a id="sym-665974"></a>

## FMassEntityConfig::GetParent

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 47 · function

```
const UMassEntityConfigAsset * FMassEntityConfig::GetParent() const
```

AST · строки 47–47

```
47 Возвращает Parent
```

<a id="sym-665975"></a>

## FMassEntityConfig::SetParentAsset

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 49 · function

```
void FMassEntityConfig::SetParentAsset(const UMassEntityConfigAsset & InParent)
```

AST · строки 49–49

```
49 Записывает в Parent значение &InParent
```

<a id="sym-665976"></a>

## FMassEntityConfig::GetTraits

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 52 · function

```
TConstArrayView<UMassEntityTraitBase * > FMassEntityConfig::GetTraits() const
```

AST · строки 52–52

```
52 Возвращает Traits
```

<a id="sym-665977"></a>

## FMassEntityConfig::FindTrait

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 55 · function

```
const UMassEntityTraitBase * FMassEntityConfig::FindTrait(TSubclassOf<UMassEntityTraitBase> TraitClass,const bool bExactMatch=false) const
```

Возвращает результат FindTraitInternal с аргументами TraitClass, bExactMatch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает FindTraitInternal(TraitClass, bExactMatch)
```

<a id="sym-665978"></a>

## FMassEntityConfig::AddTrait

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 61 · prototype

```
void FMassEntityConfig::AddTrait(UMassEntityTraitBase & Trait)
```

[Разбор связанной реализации](symbols-0666.md#sym-665863)

Комментарий исходника

```
Adds Trait to the collection of traits hosted by this FMassEntityConfig instance
```

<a id="sym-665979"></a>

## FMassEntityConfig::ValidateEntityTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 64 · prototype

```
bool FMassEntityConfig::ValidateEntityTemplate(const UWorld & World)
```

[Разбор связанной реализации](symbols-0666.md#sym-665864)

Комментарий исходника

```
Validates if the entity template is well built
```

<a id="sym-665980"></a>

## FMassEntityConfig::SetOwner

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 66 · function

```
void FMassEntityConfig::SetOwner(UObject & InOwner)
```

AST · строки 66–66

```
66 Записывает в ConfigOwner значение &InOwner
```

<a id="sym-665981"></a>

## FMassEntityConfig::IsEmpty

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 68 · function

```
bool FMassEntityConfig::IsEmpty() const
```

AST · строки 68–68

```
68 Возвращает Parent == nullptr && Traits.Num() == 0
```

<a id="sym-665982"></a>

## FMassEntityConfig::GetGuid

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 70 · function

```
const FGuid & FMassEntityConfig::GetGuid() const
```

Границы Ctags · строки 70–70

```
70 Возвращает ConfigGuid
```

<a id="sym-665983"></a>

## FMassEntityConfig::PostDuplicate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 74 · prototype

```
void FMassEntityConfig::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0666.md#sym-665865)

Комментарий исходника

```
Needs to be called when the given config is being duplicated - ensured the ConfigGuid remains unique
```

<a id="sym-665984"></a>

## FMassEntityConfig::ForceRegenerateGUID

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 75 · prototype

```
void FMassEntityConfig::ForceRegenerateGUID()
```

[Разбор связанной реализации](symbols-0666.md#sym-665866)

<a id="sym-665985"></a>

## FMassEntityConfig::FindMutableTrait

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 77 · prototype

```
UMassEntityTraitBase * FMassEntityConfig::FindMutableTrait(TSubclassOf<UMassEntityTraitBase> TraitClass,const bool bExactMatch=false)
```

[Разбор связанной реализации](symbols-0666.md#sym-665867)

<a id="sym-665986"></a>

## FMassEntityConfig::GetCombinedTraits

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 85 · prototype

```
void FMassEntityConfig::GetCombinedTraits(TArray<UMassEntityTraitBase * > & OutTraits,FMassEntityTemplateBuildContext * BuildContext=nullptr) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665860)

Комментарий исходника

```
Combines traits based on the config hierarchy and returns list of unique traits
@param BuildContext if provided, will be used to store additional information for reporting back to the user
```

<a id="sym-665987"></a>

## FMassEntityConfig::FindTraitInternal

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 89 · prototype

```
UMassEntityTraitBase * FMassEntityConfig::FindTraitInternal(TSubclassOf<UMassEntityTraitBase> TraitClass,const bool bExactMatch=false) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665855)

Комментарий исходника

```
Looks for a trait of the indicated type, accepting all child classes as well, unless bExactMatch == true.
 Walks the parent chain iteratively and detects cycles - logs an error and returns nullptr if a parent is reached twice.
```

<a id="sym-665988"></a>

## FMassEntityConfig::GetCombinedTraitsInternal

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 107 · prototype

```
void FMassEntityConfig::GetCombinedTraitsInternal(TArray<UMassEntityTraitBase * > & OutTraits,TArray<const UObject * > & Visited,FMassEntityTemplateBuildContext * BuildContext) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665861)

<a id="sym-665989"></a>

## FMassEntityConfig::GetEntityTemplateInternal

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 108 · prototype

```
const FMassEntityTemplate * FMassEntityConfig::GetEntityTemplateInternal(const UWorld & World,FMassEntityTemplateID & TemplateIDOut) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665859)

<a id="sym-665990"></a>

## UMassEntityConfigAsset::UMassEntityConfigAsset

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 121 · function

```
UMassEntityConfigAsset::UMassEntityConfigAsset()
```

AST · строки 121–123

```
122 Инициализирует — : Config(*this)
123 Пустое тело функции.
```

<a id="sym-665991"></a>

## UMassEntityConfigAsset::GetConfig

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 126 · function

```
const FMassEntityConfig & UMassEntityConfigAsset::GetConfig() const
```

Границы Ctags · строки 126–126

```
126 Возвращает Config
```

<a id="sym-665992"></a>

## UMassEntityConfigAsset::GetMutableConfig

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 129 · function

```
FMassEntityConfig & UMassEntityConfigAsset::GetMutableConfig()
```

Границы Ctags · строки 129–129

```
129 Возвращает Config
```

<a id="sym-665993"></a>

## UMassEntityConfigAsset::GetOrCreateEntityTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 131 · function

```
const FMassEntityTemplate & UMassEntityConfigAsset::GetOrCreateEntityTemplate(const UWorld & World) const
```

Возвращает результат Config.GetOrCreateEntityTemplate с аргументами World. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 131–134

```
133 Возвращает Config.GetOrCreateEntityTemplate(World)
```

<a id="sym-665994"></a>

## UMassEntityConfigAsset::DestroyEntityTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 136 · function

```
void UMassEntityConfigAsset::DestroyEntityTemplate(const UWorld & World) const
```

Передаёт управление Config.DestroyEntityTemplate с аргументами World. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает Config.DestroyEntityTemplate(World)
```

<a id="sym-665995"></a>

## UMassEntityConfigAsset::FindTrait

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 142 · function

```
const UMassEntityTraitBase * UMassEntityConfigAsset::FindTrait(TSubclassOf<UMassEntityTraitBase> TraitClass,const bool bExactMatch=false) const
```

Возвращает результат Config.FindTrait с аргументами TraitClass, bExactMatch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает Config.FindTrait(TraitClass, bExactMatch)
```

<a id="sym-665996"></a>

## UMassEntityConfigAsset::PostDuplicate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 149 · prototype

```
void UMassEntityConfigAsset::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0666.md#sym-665868)

Комментарий исходника

```
Called upon asset's dupllication. Ensured the underlying config's ConfigGuid remains unique
```

<a id="sym-665997"></a>

## UMassEntityConfigAsset::ValidateEntityConfig

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 152 · prototype

```
void UMassEntityConfigAsset::ValidateEntityConfig()
```

[Разбор связанной реализации](symbols-0666.md#sym-665869)

<a id="sym-665998"></a>

## UMassEntityConfigAsset::AddTrait

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityConfigAsset.h, строка 159 · prototype

```
UMassEntityTraitBase * UMassEntityConfigAsset::AddTrait(TSubclassOf<UMassEntityTraitBase> TraitClass)
```

[Разбор связанной реализации](symbols-0666.md#sym-665870)

Комментарий исходника

```
Returns a mutable instance of given trait class. If an instance of the given class can be found in
the hosted FMassEntityConfig then that instance is returned. Otherwise one will be created, added to
the FMassEntityConfig and returned.
```

<a id="sym-665999"></a>

## UMassEntityEQSSpawnPointsGenerator::UMassEntityEQSSpawnPointsGenerator

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityEQSSpawnPointsGenerator.h, строка 21 · prototype

```
UMassEntityEQSSpawnPointsGenerator::UMassEntityEQSSpawnPointsGenerator()
```

[Разбор связанной реализации](symbols-0666.md#sym-665871)

<a id="sym-666000"></a>

## UMassEntityEQSSpawnPointsGenerator::Generate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityEQSSpawnPointsGenerator.h, строка 23 · prototype

```
void UMassEntityEQSSpawnPointsGenerator::Generate(UObject & QueryOwner,TConstArrayView<FMassSpawnedEntityType> EntityTypes,int32 Count,FFinishedGeneratingSpawnDataSignature & FinishedGeneratingSpawnPointsDelegate) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665872)

