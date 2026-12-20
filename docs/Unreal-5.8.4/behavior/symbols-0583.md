# Записи 582001–583000

[По модулям](README.md) · [Предыдущий том](symbols-0582.md) · [Следующий том](symbols-0584.md)

<a id="sym-582001"></a>

## UPCGGenSourceComponent::GetGenSourceManager

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceComponent.h, строка 43 · prototype

```
FPCGGenSourceManager * UPCGGenSourceComponent::GetGenSourceManager() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571653)

<a id="sym-582002"></a>

## UPCGGenSourceEditorCamera::Tick

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceEditorCamera.h, строка 24 · prototype

```
void UPCGGenSourceEditorCamera::Tick(const FPCGRuntimeGenContext & InContext)
```

[Разбор связанной реализации](symbols-0572.md#sym-571654)

Комментарий исходника

```
~ Begin IPCGGenSourceInterface
```

<a id="sym-582003"></a>

## UPCGGenSourceEditorCamera::GetPosition

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceEditorCamera.h, строка 25 · prototype

```
TOptional<FVector> UPCGGenSourceEditorCamera::GetPosition() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571655)

<a id="sym-582004"></a>

## UPCGGenSourceEditorCamera::GetDirection

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceEditorCamera.h, строка 26 · prototype

```
TOptional<FVector> UPCGGenSourceEditorCamera::GetDirection() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571656)

<a id="sym-582005"></a>

## UPCGGenSourceEditorCamera::GetViewFrustum

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceEditorCamera.h, строка 27 · prototype

```
TOptional<FConvexVolume> UPCGGenSourceEditorCamera::GetViewFrustum(bool bIs2DGrid) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571657)

<a id="sym-582006"></a>

## UPCGGenSourceEditorCamera::GetDebugName

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceEditorCamera.h, строка 28 · function

```
FString UPCGGenSourceEditorCamera::GetDebugName() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает GetName()
```

<a id="sym-582007"></a>

## UPCGGenSourcePlayer::Tick

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourcePlayer.h, строка 21 · prototype

```
void UPCGGenSourcePlayer::Tick(const FPCGRuntimeGenContext & InContext)
```

[Разбор связанной реализации](symbols-0572.md#sym-571658)

Комментарий исходника

```
~ Begin IPCGGenSourceInterface
```

<a id="sym-582008"></a>

## UPCGGenSourcePlayer::GetPosition

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourcePlayer.h, строка 22 · prototype

```
TOptional<FVector> UPCGGenSourcePlayer::GetPosition() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571659)

<a id="sym-582009"></a>

## UPCGGenSourcePlayer::GetDirection

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourcePlayer.h, строка 23 · prototype

```
TOptional<FVector> UPCGGenSourcePlayer::GetDirection() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571660)

<a id="sym-582010"></a>

## UPCGGenSourcePlayer::GetViewFrustum

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourcePlayer.h, строка 24 · function

```
TOptional<FConvexVolume> UPCGGenSourcePlayer::GetViewFrustum(bool bIs2DGrid) const
```

AST · строки 24–24

```
24 Возвращает ViewFrustum
```

<a id="sym-582011"></a>

## UPCGGenSourcePlayer::IsLocal

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourcePlayer.h, строка 25 · prototype

```
bool UPCGGenSourcePlayer::IsLocal() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571662)

<a id="sym-582012"></a>

## UPCGGenSourcePlayer::GetDebugName

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourcePlayer.h, строка 26 · function

```
FString UPCGGenSourcePlayer::GetDebugName() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает GetName()
```

<a id="sym-582013"></a>

## UPCGGenSourcePlayer::GetPlayerController

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourcePlayer.h, строка 29 · function

```
TWeakObjectPtr<const APlayerController> UPCGGenSourcePlayer::GetPlayerController() const
```

AST · строки 29–29

```
29 Возвращает PlayerController
```

<a id="sym-582014"></a>

## UPCGGenSourcePlayer::SetPlayerController

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourcePlayer.h, строка 30 · prototype

```
void UPCGGenSourcePlayer::SetPlayerController(const APlayerController * InPlayerController)
```

[Разбор связанной реализации](symbols-0572.md#sym-571661)

<a id="sym-582015"></a>

## UPCGGenSourcePlayer::IsValid

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourcePlayer.h, строка 32 · function

```
bool UPCGGenSourcePlayer::IsValid() const
```

Возвращает результат PlayerController.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает PlayerController.IsValid()
```

<a id="sym-582016"></a>

## UPCGGenSourceWPStreamingSource::GetPosition

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceWPStreamingSource.h, строка 18 · prototype

```
TOptional<FVector> UPCGGenSourceWPStreamingSource::GetPosition() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571663)

Комментарий исходника

```
~ Begin IPCGGenSourceInterface
```

<a id="sym-582017"></a>

## UPCGGenSourceWPStreamingSource::GetDirection

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceWPStreamingSource.h, строка 19 · prototype

```
TOptional<FVector> UPCGGenSourceWPStreamingSource::GetDirection() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571664)

<a id="sym-582018"></a>

## UPCGGenSourceWPStreamingSource::GetDebugName

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceWPStreamingSource.h, строка 20 · function

```
FString UPCGGenSourceWPStreamingSource::GetDebugName() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает GetName()
```

<a id="sym-582019"></a>

## FPCGGenSourceManager::FPCGGenSourceManager

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGGenSourceManager.h, строка 23 · prototype

```
FPCGGenSourceManager::FPCGGenSourceManager(const FPCGRuntimeGenContext & InContext)
```

[Разбор связанной реализации](symbols-0572.md#sym-571665)

<a id="sym-582020"></a>

## FPCGGenSourceManager::~FPCGGenSourceManager

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGGenSourceManager.h, строка 24 · prototype

```
FPCGGenSourceManager::~FPCGGenSourceManager()
```

[Разбор связанной реализации](symbols-0572.md#sym-571666)

<a id="sym-582021"></a>

## FPCGGenSourceManager::Tick

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGGenSourceManager.h, строка 27 · function

```
void FPCGGenSourceManager::Tick()
```

Выполняет присваивание bDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–27

```
27 Записывает в bDirty значение true
```

<a id="sym-582022"></a>

## FPCGGenSourceManager::GetAllGenSources

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGGenSourceManager.h, строка 30 · prototype

```
TSet<IPCGGenSourceBase * > FPCGGenSourceManager::GetAllGenSources(const APCGWorldActor * InPCGWorldActor)
```

[Разбор связанной реализации](symbols-0572.md#sym-571667)

Комментарий исходника

```
Creates the set of all generation sources tracked by the manager. Call 'Tick()' to keep tracked generation sources up to date.
```

<a id="sym-582023"></a>

## FPCGGenSourceManager::GetUniqueGenSources

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGGenSourceManager.h, строка 33 · prototype

```
void FPCGGenSourceManager::GetUniqueGenSources(const FPCGRuntimeGenContext & InContext,TSet<IPCGGenSourceBase * > & OutUniqueGenSources)
```

[Разбор связанной реализации](symbols-0572.md#sym-571668)

Комментарий исходника

```
Creates a set of generation sources that are unique for a given runtime gen context (de-duplicating sources which will produce equivalent grid cell scans).
```

<a id="sym-582024"></a>

## FPCGGenSourceManager::RegisterGenSource

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGGenSourceManager.h, строка 36 · prototype

```
bool FPCGGenSourceManager::RegisterGenSource(IPCGGenSourceBase * InGenSource,FName InGenSourceName=NAME_None)
```

[Разбор связанной реализации](symbols-0572.md#sym-571670)

Комментарий исходника

```
Adds a UPCGGenSource to be tracked by the GenSourceManager.
```

<a id="sym-582025"></a>

## FPCGGenSourceManager::UnregisterGenSource

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGGenSourceManager.h, строка 39 · prototype

```
bool FPCGGenSourceManager::UnregisterGenSource(const IPCGGenSourceBase * InGenSource)
```

[Разбор связанной реализации](symbols-0572.md#sym-571671)

Комментарий исходника

```
Removes a UPCGGenSource from being tracked by the GenSourceManager.
```

<a id="sym-582026"></a>

## FPCGGenSourceManager::UnregisterGenSource

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGGenSourceManager.h, строка 42 · prototype

```
bool FPCGGenSourceManager::UnregisterGenSource(FName InGenSourceName)
```

[Разбор связанной реализации](symbols-0572.md#sym-571672)

Комментарий исходника

```
Removes a UPCGGenSource from being tracked by the GenSourceManaged on a name-basis.
```

<a id="sym-582027"></a>

## FPCGGenSourceManager::AddReferencedObjects

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGGenSourceManager.h, строка 45 · prototype

```
void FPCGGenSourceManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0572.md#sym-571676)

Комментарий исходника

```
Add UObject references for GC
```

<a id="sym-582028"></a>

## FPCGGenSourceManager::UpdatePerTickGenSources

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGGenSourceManager.h, строка 49 · prototype

```
void FPCGGenSourceManager::UpdatePerTickGenSources(const APCGWorldActor * InPCGWorldActor)
```

[Разбор связанной реализации](symbols-0572.md#sym-571673)

Комментарий исходника

```
Updates tracked generation sources that should be refreshed per tick.
```

<a id="sym-582029"></a>

## FPCGGenSourceManager::UpdateWorldPartitionGenSources

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGGenSourceManager.h, строка 51 · prototype

```
void FPCGGenSourceManager::UpdateWorldPartitionGenSources(const APCGWorldActor * InPCGWorldActor)
```

[Разбор связанной реализации](symbols-0572.md#sym-571675)

<a id="sym-582030"></a>

## FPCGGenSourceManager::GatherWorldPartitionGenSources

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGGenSourceManager.h, строка 52 · prototype

```
void FPCGGenSourceManager::GatherWorldPartitionGenSources(TSet<IPCGGenSourceBase * > & OutGenSources) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571674)

<a id="sym-582031"></a>

## FPCGGenSourceManager::FPCGGenSourceManager

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGGenSourceManager.h, строка 78 · prototype

```
FPCGGenSourceManager::FPCGGenSourceManager(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0572.md#sym-571677)

<a id="sym-582032"></a>

## FPCGRuntimeGenScheduler::FPCGRuntimeGenScheduler

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 77 · prototype

```
FPCGRuntimeGenScheduler::FPCGRuntimeGenScheduler(UWorld * InWorld,FPCGTrackingManager * InTrackingManager)
```

[Разбор связанной реализации](symbols-0572.md#sym-571823)

<a id="sym-582033"></a>

## FPCGRuntimeGenScheduler::~FPCGRuntimeGenScheduler

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 78 · prototype

```
FPCGRuntimeGenScheduler::~FPCGRuntimeGenScheduler()
```

[Разбор связанной реализации](symbols-0572.md#sym-571825)

<a id="sym-582034"></a>

## FPCGRuntimeGenScheduler::FPCGRuntimeGenScheduler

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 80 · prototype

```
FPCGRuntimeGenScheduler::FPCGRuntimeGenScheduler(const FPCGRuntimeGenScheduler &)
```

Явное объявление · строки 80–80

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-582035"></a>

## FPCGRuntimeGenScheduler::FPCGRuntimeGenScheduler

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 81 · prototype

```
FPCGRuntimeGenScheduler::FPCGRuntimeGenScheduler(FPCGRuntimeGenScheduler && other)
```

Явное объявление · строки 81–81

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-582036"></a>

## FPCGRuntimeGenScheduler::operator =

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 82 · prototype

```
FPCGRuntimeGenScheduler & FPCGRuntimeGenScheduler::operator =(const FPCGRuntimeGenScheduler & other)
```

Явное объявление · строки 82–82

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-582037"></a>

## FPCGRuntimeGenScheduler::operator =

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 83 · prototype

```
FPCGRuntimeGenScheduler & FPCGRuntimeGenScheduler::operator =(FPCGRuntimeGenScheduler && other)
```

Явное объявление · строки 83–83

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-582038"></a>

## FPCGRuntimeGenScheduler::Tick

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 85 · prototype

```
void FPCGRuntimeGenScheduler::Tick(APCGWorldActor * InPCGWorldActor,double InDeltaTime,double InEndTime)
```

[Разбор связанной реализации](symbols-0572.md#sym-571826)

<a id="sym-582039"></a>

## FPCGRuntimeGenScheduler::OnOriginalComponentRegistered

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 87 · prototype

```
void FPCGRuntimeGenScheduler::OnOriginalComponentRegistered(UPCGComponent * InOriginalComponent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571838)

<a id="sym-582040"></a>

## FPCGRuntimeGenScheduler::OnOriginalComponentUnregistered

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 88 · prototype

```
void FPCGRuntimeGenScheduler::OnOriginalComponentUnregistered(UPCGComponent * InOriginalComponent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571839)

<a id="sym-582041"></a>

## FPCGRuntimeGenScheduler::OnOriginalComponentReplaced

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 89 · prototype

```
void FPCGRuntimeGenScheduler::OnOriginalComponentReplaced(const UPCGComponent * InOldComponent,UPCGComponent * InNewComponent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571840)

<a id="sym-582042"></a>

## FPCGRuntimeGenScheduler::FlushAllGeneratedActors

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 92 · function

```
void FPCGRuntimeGenScheduler::FlushAllGeneratedActors()
```

Выполняет присваивание bActorFlushRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–92

```
92 Записывает в bActorFlushRequested значение true
```

<a id="sym-582043"></a>

## FPCGRuntimeGenScheduler::OnObjectsReplaced

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 95 · prototype

```
void FPCGRuntimeGenScheduler::OnObjectsReplaced(const TMap<UObject *,UObject * > & InOldToNewInstances)
```

[Разбор связанной реализации](symbols-0572.md#sym-571841)

<a id="sym-582044"></a>

## FPCGRuntimeGenScheduler::FGridGenerationKey::FGridGenerationKey

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 102 · function

```
FPCGRuntimeGenScheduler::FGridGenerationKey::FGridGenerationKey(uint32 InGridSize,const FIntVector & InGridCoords,IPCGGraphExecutionSource * InOriginalSource)
```

AST · строки 102–105

```
103 Инициализирует — : FGridGenerationKey(InGridSize, InGridCoords, InOriginalSource, /*InLocalSource=*/nullptr)
104 Пустое тело функции.
```

<a id="sym-582045"></a>

## FPCGRuntimeGenScheduler::FGridGenerationKey::FGridGenerationKey

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 107 · prototype

```
FPCGRuntimeGenScheduler::FGridGenerationKey::FGridGenerationKey(uint32 InGridSize,const FIntVector & InGridCoords,IPCGGraphExecutionSource * InOriginalSource,IPCGGraphExecutionSource * InLocalSource)
```

[Разбор связанной реализации](symbols-0572.md#sym-571842)

<a id="sym-582046"></a>

## FPCGRuntimeGenScheduler::FGridGenerationKey::operator ==

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 109 · function

```
bool FPCGRuntimeGenScheduler::FGridGenerationKey::operator ==(const FGridGenerationKey & Other) const
```

AST · строки 109–115

```
111 Возвращает GridSize == Other.GridSize && GridCoords == Other.GridCoords && bUse2DGrid == Other.bUse2DGrid && OriginalSource == Other.OriginalSource
```

<a id="sym-582047"></a>

## FPCGRuntimeGenScheduler::FGridGenerationKey::IsValid

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 117 · function

```
bool FPCGRuntimeGenScheduler::FGridGenerationKey::IsValid() const
```

AST · строки 117–117

```
117 Возвращает !!OriginalSource.ResolveObjectPtr()
```

<a id="sym-582048"></a>

## FPCGRuntimeGenScheduler::FGridGenerationKey::Use2DGrid

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 119 · function

```
bool FPCGRuntimeGenScheduler::FGridGenerationKey::Use2DGrid() const
```

AST · строки 119–119

```
119 Возвращает bUse2DGrid
```

<a id="sym-582049"></a>

## FPCGRuntimeGenScheduler::FGridGenerationKey::GetGridSize

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 120 · function

```
uint32 FPCGRuntimeGenScheduler::FGridGenerationKey::GetGridSize() const
```

AST · строки 120–120

```
120 Возвращает GridSize
```

<a id="sym-582050"></a>

## FPCGRuntimeGenScheduler::FGridGenerationKey::GetGridCoords

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 121 · function

```
FIntVector FPCGRuntimeGenScheduler::FGridGenerationKey::GetGridCoords() const
```

AST · строки 121–121

```
121 Возвращает GridCoords
```

<a id="sym-582051"></a>

## FPCGRuntimeGenScheduler::FGridGenerationKey::GetOriginalSource

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 123 · function

```
IPCGGraphExecutionSource * FPCGRuntimeGenScheduler::FGridGenerationKey::GetOriginalSource() const
```

AST · строки 123–123

```
123 Возвращает Cast<IPCGGraphExecutionSource>(OriginalSource.ResolveObjectPtr())
```

<a id="sym-582052"></a>

## FPCGRuntimeGenScheduler::FGridGenerationKey::GetOriginalSourceEvenIfGarbage

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 124 · function

```
IPCGGraphExecutionSource * FPCGRuntimeGenScheduler::FGridGenerationKey::GetOriginalSourceEvenIfGarbage() const
```

AST · строки 124–124

```
124 Возвращает Cast<IPCGGraphExecutionSource>(OriginalSource.ResolveObjectPtrEvenIfGarbage())
```

<a id="sym-582053"></a>

## FPCGRuntimeGenScheduler::FGridGenerationKey::SetOriginalSource

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 125 · function

```
void FPCGRuntimeGenScheduler::FGridGenerationKey::SetOriginalSource(UObject * InOriginalSource)
```

Выполняет присваивание OriginalSource из InOriginalSource. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–125

```
125 Записывает в OriginalSource значение InOriginalSource
```

<a id="sym-582054"></a>

## FPCGRuntimeGenScheduler::FGridGenerationKey::GetCachedLocalSource

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 127 · function

```
IPCGGraphExecutionSource * FPCGRuntimeGenScheduler::FGridGenerationKey::GetCachedLocalSource() const
```

Возвращает результат CachedLocalSource.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает CachedLocalSource.Get()
```

<a id="sym-582055"></a>

## FPCGRuntimeGenScheduler::FGridGenerationKey::SetCachedLocalSource

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 128 · function

```
void FPCGRuntimeGenScheduler::FGridGenerationKey::SetCachedLocalSource(IPCGGraphExecutionSource * InLocalSource) const
```

AST · строки 128–136

```
130 Записывает в CachedLocalSource значение InLocalSource
132 Если (InLocalSource)
134   Записывает в CachedBounds значение InLocalSource->GetExecutionState().GetBounds()
```

<a id="sym-582056"></a>

## FPCGRuntimeGenScheduler::FGridGenerationKey::GetCachedBounds

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 138 · function

```
const TOptional<FBox> & FPCGRuntimeGenScheduler::FGridGenerationKey::GetCachedBounds() const
```

Границы Ctags · строки 138–138

```
138 Возвращает CachedBounds
```

<a id="sym-582057"></a>

## FPCGRuntimeGenScheduler::FGridGenerationKey::GetGridDescriptor

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 140 · prototype

```
FPCGGridDescriptor FPCGRuntimeGenScheduler::FGridGenerationKey::GetGridDescriptor() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571817)

<a id="sym-582058"></a>

## FPCGRuntimeGenScheduler::GetTypeHash

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 153 · function

```
uint32 FPCGRuntimeGenScheduler::GetTypeHash(const FGridGenerationKey & In)
```

AST · строки 153–156

```
155 Возвращает HashCombine(GetTypeHash(In.GridCoords), GetTypeHash(In.GridSize), GetTypeHash(In.bUse2DGrid), GetTypeHash(In.OriginalSource))
```

<a id="sym-582059"></a>

## FPCGRuntimeGenScheduler::FGridGenerationKey::GetOriginalComponent

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 161 · prototype

```
UPCGComponent * FPCGRuntimeGenScheduler::FGridGenerationKey::GetOriginalComponent() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571818)

<a id="sym-582060"></a>

## FPCGRuntimeGenScheduler::FGridGenerationKey::GetOriginalComponentEvenIfGarbage

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 163 · prototype

```
UPCGComponent * FPCGRuntimeGenScheduler::FGridGenerationKey::GetOriginalComponentEvenIfGarbage() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571819)

<a id="sym-582061"></a>

## FPCGRuntimeGenScheduler::FGridGenerationKey::SetOriginalComponent

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 165 · prototype

```
void FPCGRuntimeGenScheduler::FGridGenerationKey::SetOriginalComponent(UPCGComponent * InComponent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571820)

<a id="sym-582062"></a>

## FPCGRuntimeGenScheduler::FGridGenerationKey::GetCachedLocalComponent

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 167 · prototype

```
IPCGGraphExecutionSource * FPCGRuntimeGenScheduler::FGridGenerationKey::GetCachedLocalComponent() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571821)

<a id="sym-582063"></a>

## FPCGRuntimeGenScheduler::FGridGenerationKey::SetCachedLocalComponent

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 169 · prototype

```
void FPCGRuntimeGenScheduler::FGridGenerationKey::SetCachedLocalComponent(IPCGGraphExecutionSource * InLocalComponent) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571822)

<a id="sym-582064"></a>

## FPCGRuntimeGenScheduler::ShouldTick

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 173 · prototype

```
bool FPCGRuntimeGenScheduler::ShouldTick(double InDeltaTime)
```

[Разбор связанной реализации](symbols-0572.md#sym-571828)

Комментарий исходника

```
Returns true if the scheduler should tick this frame.
```

<a id="sym-582065"></a>

## FPCGRuntimeGenScheduler::TickQueueSourcesForGeneration

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 186 · prototype

```
void FPCGRuntimeGenScheduler::TickQueueSourcesForGeneration(const FTickQueueSourcesForGenerationInputs & Inputs,TMap<FGridGenerationKey,double> & OutSourcesToGenerate)
```

[Разбор связанной реализации](symbols-0572.md#sym-571829)

Комментарий исходника

```
Queue nearby execution sources for generation.
```

<a id="sym-582066"></a>

## FPCGRuntimeGenScheduler::TickCleanup

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 189 · prototype

```
void FPCGRuntimeGenScheduler::TickCleanup(const TSet<IPCGGenSourceBase * > & GenSources,const APCGWorldActor * InPCGWorldActor,double InEndTime)
```

[Разбор связанной реализации](symbols-0572.md#sym-571832)

Комментарий исходника

```
Perform immediate cleanup on execution sources that become out of range.
```

<a id="sym-582067"></a>

## FPCGRuntimeGenScheduler::TickScheduleGeneration

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 192 · prototype

```
void FPCGRuntimeGenScheduler::TickScheduleGeneration(TMap<FGridGenerationKey,double> & InOutSourcesToGenerate)
```

[Разбор связанной реализации](symbols-0572.md#sym-571835)

Комментарий исходника

```
Schedule generation on execution sources in priority order.
```

<a id="sym-582068"></a>

## FPCGRuntimeGenScheduler::TickRequestVirtualTexturePriming

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 195 · prototype

```
void FPCGRuntimeGenScheduler::TickRequestVirtualTexturePriming(const TSet<IPCGGenSourceBase * > & InGenSources)
```

[Разбор связанной реализации](symbols-0572.md#sym-571836)

Комментарий исходника

```
Request any required virtual textures to be primed within the necessary generation radius.
```

<a id="sym-582069"></a>

## FPCGRuntimeGenScheduler::TickCVars

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 198 · prototype

```
void FPCGRuntimeGenScheduler::TickCVars(const APCGWorldActor * InPCGWorldActor)
```

[Разбор связанной реализации](symbols-0572.md#sym-571837)

Комментарий исходника

```
Detects changes in RuntimeGen CVars to keep the PA pool in a valid state.
```

<a id="sym-582070"></a>

## FPCGRuntimeGenScheduler::CleanupLocalSources

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 201 · prototype

```
void FPCGRuntimeGenScheduler::CleanupLocalSources(const APCGWorldActor * InPCGWorldActor)
```

[Разбор связанной реализации](symbols-0572.md#sym-571844)

Комментарий исходника

```
Cleanup all local execution sources in the GeneratedSources set.
```

<a id="sym-582071"></a>

## FPCGRuntimeGenScheduler::CleanupSource

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 204 · prototype

```
void FPCGRuntimeGenScheduler::CleanupSource(const FGridGenerationKey & GenerationKey,IPCGGraphExecutionSource * InGeneratedSource)
```

[Разбор связанной реализации](symbols-0572.md#sym-571849)

Комментарий исходника

```
Cleanup a execution source and remove it from the GeneratedSources set.
```

<a id="sym-582072"></a>

## FPCGRuntimeGenScheduler::CleanupDelayedRefreshSources

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 207 · prototype

```
void FPCGRuntimeGenScheduler::CleanupDelayedRefreshSources()
```

[Разбор связанной реализации](symbols-0572.md#sym-571850)

Комментарий исходника

```
Remove execution sources from the GeneratedSources set that have been marked for delayed refresh. Fully cleanup any that would be leaked otherwise.
```

<a id="sym-582073"></a>

## FPCGRuntimeGenScheduler::RefreshExecutionSource

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 210 · prototype

```
void FPCGRuntimeGenScheduler::RefreshExecutionSource(IPCGGraphExecutionSource * InExecutionSource,bool bRemovePartitionActors=false)
```

[Разбор связанной реализации](symbols-0572.md#sym-571851)

Комментарий исходника

```
Refresh a generated execution source. bRemovePartitionActors will also perform a full cleanup of PAs and local sources.
```

<a id="sym-582074"></a>

## FPCGRuntimeGenScheduler::GetPartitionActorFromPool

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 215 · prototype

```
APCGPartitionActor * FPCGRuntimeGenScheduler::GetPartitionActorFromPool(const FPCGGridDescriptor & GridDescriptor,const FIntVector & GridCoords)
```

[Разбор связанной реализации](symbols-0572.md#sym-571853)

Комментарий исходника

```
Grabs an empty RuntimeGen PA from the PartitionActorPool and initializes it at the given GridSize and GridCoords. If no PAs are available in the pool,
the pool capacity will double and new PAs will be created.
```

<a id="sym-582075"></a>

## FPCGRuntimeGenScheduler::AddPartitionActorPoolCount

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 218 · prototype

```
void FPCGRuntimeGenScheduler::AddPartitionActorPoolCount(int32 Count)
```

[Разбор связанной реализации](symbols-0572.md#sym-571854)

Комментарий исходника

```
Adds Count new RuntimeGen PAs to the Runtime PA pool.
```

<a id="sym-582076"></a>

## FPCGRuntimeGenScheduler::ResetPartitionActorPoolToSize

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 221 · prototype

```
void FPCGRuntimeGenScheduler::ResetPartitionActorPoolToSize(uint32 NewPoolSize)
```

[Разбор связанной реализации](symbols-0572.md#sym-571855)

Комментарий исходника

```
Destroy all pooled partition actors and rebuild with the NewPoolSize.
```

<a id="sym-582077"></a>

## FPCGRuntimeGenScheduler::AddReferencedObjects

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 224 · prototype

```
void FPCGRuntimeGenScheduler::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0572.md#sym-571856)

Комментарий исходника

```
Add UObject references for GC
```

<a id="sym-582078"></a>

## FPCGRuntimeGenScheduler::OnLevelStreamingStateChanged

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 228 · prototype

```
void FPCGRuntimeGenScheduler::OnLevelStreamingStateChanged(UWorld * InWorld,const ULevelStreaming * InLevelStreaming,ULevel * InLevelIfLoaded,ELevelStreamingState InPreviousState,ELevelStreamingState InNewState)
```

[Разбор связанной реализации](symbols-0572.md#sym-571845)

Комментарий исходника

```
Called on world streaming events.
```

<a id="sym-582079"></a>

## FPCGRuntimeGenScheduler::OnNetworkReplayScrub

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 231 · prototype

```
void FPCGRuntimeGenScheduler::OnNetworkReplayScrub(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0572.md#sym-571846)

Комментарий исходника

```
Called before network replay scrub. Unregisters all runtime-gen execution sources and suspends ticking.
```

<a id="sym-582080"></a>

## FPCGRuntimeGenScheduler::OnNetworkReplayScrubComplete

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 234 · prototype

```
void FPCGRuntimeGenScheduler::OnNetworkReplayScrubComplete(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0572.md#sym-571847)

Комментарий исходника

```
Called after network replay scrub completes. Resumes ticking so sources can re-register naturally.
```

<a id="sym-582081"></a>

## FPCGRuntimeGenScheduler::CleanupLocalSource

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 237 · prototype

```
void FPCGRuntimeGenScheduler::CleanupLocalSource(APCGPartitionActor * InPartitionActor,IPCGGraphExecutionSource * InLocalSource)
```

[Разбор связанной реализации](symbols-0572.md#sym-571848)

Комментарий исходника

```
Cleanup a local execution source along with its partition actor if it exists.
```

<a id="sym-582082"></a>

## FPCGRuntimeGenScheduler::CleanupRemainingSources

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 240 · prototype

```
void FPCGRuntimeGenScheduler::CleanupRemainingSources(IPCGGraphExecutionSource * InOriginalSource)
```

[Разбор связанной реализации](symbols-0572.md#sym-571843)

Комментарий исходника

```
Cleanup the remaining execution sources that are not part of the GeneratedSources
```

<a id="sym-582083"></a>

## FPCGRuntimeGenScheduler::CacheVirtualTexturePrimingInfos

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 243 · prototype

```
void FPCGRuntimeGenScheduler::CacheVirtualTexturePrimingInfos(UPCGComponent * InOriginalComponent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571857)

Комментарий исходника

```
Cache VT priming infos found in graph params of the given component.
```

<a id="sym-582084"></a>

## FPCGRuntimeGenScheduler::RefreshContext

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 246 · prototype

```
void FPCGRuntimeGenScheduler::RefreshContext()
```

[Разбор связанной реализации](symbols-0572.md#sym-571858)

Комментарий исходника

```
Update RGS context information.
```

<a id="sym-582085"></a>

## FPCGRuntimeGenScheduler::IsChangeDetectionEnabled

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 249 · prototype

```
bool FPCGRuntimeGenScheduler::IsChangeDetectionEnabled() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571860)

Комментарий исходника

```
Whether the change detection is enabled which avoids scanning grids when not necessary.
```

<a id="sym-582086"></a>

## FPCGRuntimeGenScheduler::RegisterOriginalRuntimeGenExecutionSource

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 251 · prototype

```
void FPCGRuntimeGenScheduler::RegisterOriginalRuntimeGenExecutionSource(UPCGComponent * InOriginalComponent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571861)

<a id="sym-582087"></a>

## FPCGRuntimeGenScheduler::UnregisterOriginalRuntimeGenExecutionSource

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 252 · prototype

```
void FPCGRuntimeGenScheduler::UnregisterOriginalRuntimeGenExecutionSource(UPCGComponent * InOriginalComponent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571862)

<a id="sym-582088"></a>

## FPCGRuntimeGenScheduler::GetOriginalRuntimeGenExecutionSource

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 253 · prototype

```
UPCGRuntimeGenExecutionSource * FPCGRuntimeGenScheduler::GetOriginalRuntimeGenExecutionSource(UPCGComponent * InOriginalComponent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571863)

<a id="sym-582089"></a>

## FPCGRuntimeGenScheduler::RegisterGraphParameterChangedEvent

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 256 · prototype

```
void FPCGRuntimeGenScheduler::RegisterGraphParameterChangedEvent(const UPCGComponent * InOriginalComponent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571864)

<a id="sym-582090"></a>

## FPCGRuntimeGenScheduler::UnregisterGraphParameterChangedEvent

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 257 · prototype

```
void FPCGRuntimeGenScheduler::UnregisterGraphParameterChangedEvent(const UPCGComponent * InOriginalComponent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571865)

<a id="sym-582091"></a>

## FPCGRuntimeGenScheduler::OnGraphParametersChanged

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 258 · prototype

```
void FPCGRuntimeGenScheduler::OnGraphParametersChanged(UPCGGraphInterface * InGraph,EPCGGraphParameterEvent InChangeType,FName InChangedPropertyName)
```

[Разбор связанной реализации](symbols-0572.md#sym-571866)

<a id="sym-582092"></a>

## FPCGRuntimeGenScheduler::OnCVarSinkFired

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 263 · prototype

```
void FPCGRuntimeGenScheduler::OnCVarSinkFired()
```

[Разбор связанной реализации](symbols-0572.md#sym-571868)

Комментарий исходника

```
Called once per frame whenever any console variable changes value. Checks registered sources for matching CVars.
```

<a id="sym-582093"></a>

## FPCGRuntimeGenScheduler::FStreamingCompleteQueryKey::operator ==

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 334 · prototype

```
bool FPCGRuntimeGenScheduler::FStreamingCompleteQueryKey::operator ==(const FStreamingCompleteQueryKey & Other) const
```

Явное объявление · строки 334–334

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-582094"></a>

## FPCGRuntimeGenScheduler::GetTypeHash

Plugins/PCG/Source/PCG/Public/RuntimeGen/PCGRuntimeGenScheduler.h, строка 336 · function

```
uint32 FPCGRuntimeGenScheduler::GetTypeHash(const FStreamingCompleteQueryKey & Key)
```

AST · строки 336–342

```
340 Объявляет — const uint32 GridsHash32 = uint32(Key.TargetGridsHash) ^ uint32(Key.TargetGridsHash >> 32);
341 Возвращает HashCombine(HashCombine(GetTypeHash(Key.Location), GetTypeHash(Key.GridSize)), GridsHash32)
```

<a id="sym-582095"></a>

## UPCGSchedulingPolicyBase::PostLoad

Plugins/PCG/Source/PCG/Public/RuntimeGen/SchedulingPolicies/PCGSchedulingPolicyBase.h, строка 35 · prototype

```
void UPCGSchedulingPolicyBase::PostLoad()
```

[Разбор связанной реализации](symbols-0572.md#sym-571870)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-582096"></a>

## UPCGSchedulingPolicyBase::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/RuntimeGen/SchedulingPolicies/PCGSchedulingPolicyBase.h, строка 37 · prototype

```
void UPCGSchedulingPolicyBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571871)

<a id="sym-582097"></a>

## UPCGSchedulingPolicyBase::CalculatePriority

Plugins/PCG/Source/PCG/Public/RuntimeGen/SchedulingPolicies/PCGSchedulingPolicyBase.h, строка 42 · prototype

```
double UPCGSchedulingPolicyBase::CalculatePriority(const IPCGGenSourceBase * InGenSource,const FBox & GenerationBounds,bool bUse2DGrid) const
```

Явное объявление · строки 42–42

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-582098"></a>

## UPCGSchedulingPolicyBase::ShouldGenerate

Plugins/PCG/Source/PCG/Public/RuntimeGen/SchedulingPolicies/PCGSchedulingPolicyBase.h, строка 46 · function

```
bool UPCGSchedulingPolicyBase::ShouldGenerate(const IPCGGenSourceBase * InGenSource,const FBox & GenerationBounds,bool bUse2DGrid) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-582099"></a>

## UPCGSchedulingPolicyBase::ShouldCull

Plugins/PCG/Source/PCG/Public/RuntimeGen/SchedulingPolicies/PCGSchedulingPolicyBase.h, строка 49 · function

```
bool UPCGSchedulingPolicyBase::ShouldCull(const IPCGGenSourceBase * InGenSource,const FBox & GenerationBounds,bool bUse2DGrid) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-582100"></a>

## UPCGSchedulingPolicyBase::CullsBasedOnDirection

Plugins/PCG/Source/PCG/Public/RuntimeGen/SchedulingPolicies/PCGSchedulingPolicyBase.h, строка 52 · function

```
bool UPCGSchedulingPolicyBase::CullsBasedOnDirection() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-582101"></a>

## UPCGSchedulingPolicyBase::IsEquivalent

Plugins/PCG/Source/PCG/Public/RuntimeGen/SchedulingPolicies/PCGSchedulingPolicyBase.h, строка 55 · prototype

```
bool UPCGSchedulingPolicyBase::IsEquivalent(const UPCGSchedulingPolicyBase * OtherSchedulingPolicy) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571873)

Комментарий исходника

```
A SchedulingPolicy is equivalent to another SchedulingPolicy if they are the same (same ptr), or if they have the same type and parameter values.
```

<a id="sym-582102"></a>

## UPCGSchedulingPolicyBase::SetShouldDisplayProperties

Plugins/PCG/Source/PCG/Public/RuntimeGen/SchedulingPolicies/PCGSchedulingPolicyBase.h, строка 59 · function

```
void UPCGSchedulingPolicyBase::SetShouldDisplayProperties(bool bInShouldDisplayProperties)
```

Выполняет присваивание bShouldDisplayProperties из bInShouldDisplayProperties. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–59

```
59 Записывает в bShouldDisplayProperties значение bInShouldDisplayProperties
```

<a id="sym-582103"></a>

## UPCGSchedulingPolicyBase::DoesGridDependOnWorldStreaming

Plugins/PCG/Source/PCG/Public/RuntimeGen/SchedulingPolicies/PCGSchedulingPolicyBase.h, строка 62 · function

```
bool UPCGSchedulingPolicyBase::DoesGridDependOnWorldStreaming(uint32 InGridSize) const
```

AST · строки 62–79

```
64 Если (GridStreamingDependencyMode == EPCGGridStreamingDependencyMode::NoGrids)
66   Возвращает false
69 Объявляет — const EPCGHiGenGrid Grid = PCGHiGenGrid::GridSizeToGrid(InGridSize);
71 Если (Grid == EPCGHiGenGrid::Uninitialized)
73   Возвращает false
76 Возвращает GridStreamingDependencyMode == EPCGGridStreamingDependencyMode::AllGrids || (GridStreamingDependencyMode == EPCGGridStreamingDependencyMode::AllGridsExceptUnbounded && Grid != EPCGHiGenGrid::Unbounded) || (GridStreamingDependencyMode == EPCGGridStreamingDependencyMode::SpecificGrids && GridsDependentOnWorldStreaming.Contains(Grid))
```

<a id="sym-582104"></a>

## UPCGSchedulingPolicyBase::GetWorldPartitionTargetGrids

Plugins/PCG/Source/PCG/Public/RuntimeGen/SchedulingPolicies/PCGSchedulingPolicyBase.h, строка 81 · function

```
const TSet<FName> & UPCGSchedulingPolicyBase::GetWorldPartitionTargetGrids() const
```

Границы Ctags · строки 81–81

```
81 Возвращает WorldPartitionTargetGrids
```

<a id="sym-582105"></a>

## UPCGSchedulingPolicyBase::GetWorldPartitionTargetGridsHash

Plugins/PCG/Source/PCG/Public/RuntimeGen/SchedulingPolicies/PCGSchedulingPolicyBase.h, строка 84 · function

```
uint64 UPCGSchedulingPolicyBase::GetWorldPartitionTargetGridsHash() const
```

AST · строки 84–84

```
84 Возвращает WorldPartitionTargetGridsHash
```

<a id="sym-582106"></a>

## UPCGSchedulingPolicyBase::UpdateWorldPartitionTargetGridsHash

Plugins/PCG/Source/PCG/Public/RuntimeGen/SchedulingPolicies/PCGSchedulingPolicyBase.h, строка 106 · prototype

```
void UPCGSchedulingPolicyBase::UpdateWorldPartitionTargetGridsHash()
```

[Разбор связанной реализации](symbols-0572.md#sym-571872)

<a id="sym-582107"></a>

## UPCGSchedulingPolicyDistanceAndDirection::CalculatePriority

Plugins/PCG/Source/PCG/Public/RuntimeGen/SchedulingPolicies/PCGSchedulingPolicyDistanceAndDirection.h, строка 32 · prototype

```
double UPCGSchedulingPolicyDistanceAndDirection::CalculatePriority(const IPCGGenSourceBase * InGenSource,const FBox & GenerationBounds,bool bUse2DGrid) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571874)

Комментарий исходника

```
~ Begin UPCGSchedulingPolicyBase interface
```

<a id="sym-582108"></a>

## UPCGSchedulingPolicyDistanceAndDirection::ShouldGenerate

Plugins/PCG/Source/PCG/Public/RuntimeGen/SchedulingPolicies/PCGSchedulingPolicyDistanceAndDirection.h, строка 33 · prototype

```
bool UPCGSchedulingPolicyDistanceAndDirection::ShouldGenerate(const IPCGGenSourceBase * InGenSource,const FBox & GenerationBounds,bool bUse2DGrid) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571875)

<a id="sym-582109"></a>

## UPCGSchedulingPolicyDistanceAndDirection::ShouldCull

Plugins/PCG/Source/PCG/Public/RuntimeGen/SchedulingPolicies/PCGSchedulingPolicyDistanceAndDirection.h, строка 34 · prototype

```
bool UPCGSchedulingPolicyDistanceAndDirection::ShouldCull(const IPCGGenSourceBase * InGenSource,const FBox & GenerationBounds,bool bUse2DGrid) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571876)

<a id="sym-582110"></a>

## UPCGSchedulingPolicyDistanceAndDirection::CullsBasedOnDirection

Plugins/PCG/Source/PCG/Public/RuntimeGen/SchedulingPolicies/PCGSchedulingPolicyDistanceAndDirection.h, строка 35 · function

```
bool UPCGSchedulingPolicyDistanceAndDirection::CullsBasedOnDirection() const
```

AST · строки 35–35

```
35 Возвращает bUseFrustumCulling
```

<a id="sym-582111"></a>

## UPCGSchedulingPolicyDistanceAndDirection::IsEquivalent

Plugins/PCG/Source/PCG/Public/RuntimeGen/SchedulingPolicies/PCGSchedulingPolicyDistanceAndDirection.h, строка 36 · prototype

```
bool UPCGSchedulingPolicyDistanceAndDirection::IsEquivalent(const UPCGSchedulingPolicyBase * OtherSchedulingPolicy) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571877)

<a id="sym-582112"></a>

## UPCGSchedulingPolicyDistanceAndDirection::GetDistanceWeight_DEPRECATED

Plugins/PCG/Source/PCG/Public/RuntimeGen/SchedulingPolicies/PCGSchedulingPolicyDistanceAndDirection.h, строка 75 · function

```
float UPCGSchedulingPolicyDistanceAndDirection::GetDistanceWeight_DEPRECATED() const
```

AST · строки 75–75

```
75 Возвращает 0.0f
```

<a id="sym-582113"></a>

## UPCGSchedulingPolicyDistanceAndDirection::SetDistanceWeight_DEPRECATED

Plugins/PCG/Source/PCG/Public/RuntimeGen/SchedulingPolicies/PCGSchedulingPolicyDistanceAndDirection.h, строка 78 · function

```
void UPCGSchedulingPolicyDistanceAndDirection::SetDistanceWeight_DEPRECATED(float Value)
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-582114"></a>

## PCGSpatialAlgo::AStar::FPointDescription::FPointDescription

Plugins/PCG/Source/PCG/Public/SpatialAlgo/PCGAStar.h, строка 16 · prototype

```
PCGSpatialAlgo::AStar::FPointDescription::FPointDescription()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-582115"></a>

## PCGSpatialAlgo::AStar::FPointDescription::FPointDescription

Plugins/PCG/Source/PCG/Public/SpatialAlgo/PCGAStar.h, строка 17 · function

```
PCGSpatialAlgo::AStar::FPointDescription::FPointDescription(const FPCGPointInputRange & InSrcPointRange,int32 InPointIndexInRange)
```

AST · строки 17–20

```
17 Инициализирует — : SrcPointRange(InSrcPointRange), PointIndexInRange(InPointIndexInRange), CachedLocation(SrcPointRange.PointData->GetTransform(SrcPointRange.RangeStartIndex + PointIndexInRange).GetLocation())
20 Пустое тело функции.
```

<a id="sym-582116"></a>

## PCGSpatialAlgo::AStar::FPointDescription::GetLocation

Plugins/PCG/Source/PCG/Public/SpatialAlgo/PCGAStar.h, строка 23 · function

```
const FVector & PCGSpatialAlgo::AStar::FPointDescription::GetLocation() const
```

Границы Ctags · строки 23–26

```
25 Возвращает CachedLocation
```

<a id="sym-582117"></a>

## PCGSpatialAlgo::AStar::Cost::CalculateCost_EuclideanDistance

Plugins/PCG/Source/PCG/Public/SpatialAlgo/PCGAStar.h, строка 31 · prototype

```
double PCGSpatialAlgo::AStar::Cost::CalculateCost_EuclideanDistance(const FPointDescription & PreviousNodePoint,const double DistanceToPreviousNodeSquared,const FPointDescription & CurrentPoint)
```

[Разбор связанной реализации](symbols-0572.md#sym-571885)

<a id="sym-582118"></a>

## PCGSpatialAlgo::AStar::Heuristic::CalculateHeuristic_EuclideanDistance

Plugins/PCG/Source/PCG/Public/SpatialAlgo/PCGAStar.h, строка 36 · prototype

```
double PCGSpatialAlgo::AStar::Heuristic::CalculateHeuristic_EuclideanDistance(const FVector & CurrentLocation,const FVector & GoalLocation)
```

[Разбор связанной реализации](symbols-0572.md#sym-571886)

<a id="sym-582119"></a>

## PCGSpatialAlgo::AStar::FSearchState::FSearchState

Plugins/PCG/Source/PCG/Public/SpatialAlgo/PCGAStar.h, строка 53 · prototype

```
PCGSpatialAlgo::AStar::FSearchState::FSearchState()
```

[Разбор связанной реализации](symbols-0572.md#sym-571880)

<a id="sym-582120"></a>

## PCGSpatialAlgo::AStar::FSearchState::~FSearchState

Plugins/PCG/Source/PCG/Public/SpatialAlgo/PCGAStar.h, строка 54 · prototype

```
PCGSpatialAlgo::AStar::FSearchState::~FSearchState()
```

[Разбор связанной реализации](symbols-0572.md#sym-571881)

<a id="sym-582121"></a>

## PCGSpatialAlgo::AStar::Initialize

Plugins/PCG/Source/PCG/Public/SpatialAlgo/PCGAStar.h, строка 79 · prototype

```
void PCGSpatialAlgo::AStar::Initialize(const FPCGPointInputRange & StartPoint,const FPCGPointInputRange & GoalPoints,FSearchState & OutSearchState)
```

[Разбор связанной реализации](symbols-0572.md#sym-571887)

Комментарий исходника

```
Initialize the search state for AStar. Must be called before ExecuteSearchIteration.
```

<a id="sym-582122"></a>

## PCGSpatialAlgo::AStar::ExecuteSearchIteration

Plugins/PCG/Source/PCG/Public/SpatialAlgo/PCGAStar.h, строка 82 · prototype

```
ESearchResult PCGSpatialAlgo::AStar::ExecuteSearchIteration(const FSearchSettings & SearchSettings,FSearchState & SearchState,TArray<FPointDescription> & OutPath)
```

[Разбор связанной реализации](symbols-0572.md#sym-571888)

Комментарий исходника

```
Runs a single iteration of the A* algorithm. Intended to be called multiple times, whereupon it will return true when the algorithm is finished.
```

<a id="sym-582123"></a>

## PCGSpatialAlgo::MarchingSquares

Plugins/PCG/Source/PCG/Public/SpatialAlgo/PCGMarchingSquares.h, строка 47 · prototype

```
TArray<FPCGMarchingSquareResult> PCGSpatialAlgo::MarchingSquares(const int32 CellCountX,const int32 CellCountY,const double Isovalue,TFunctionRef<double (int32 X,int32 Y)> ValueQuery,bool bUseLinearInterpolation)
```

Комментарий исходника

```
Marching Squares Algorithm (cf. https://en.wikipedia.org/wiki/Marching_squares) 
It takes some kind of map of values (like a heightmap, texture, etc...) and will return a list of coordinates on a grid that will form a line where the value in the map on the line is
the isovalue passed as argument.
It can be used for example to find isolines on the landscape, where the line will be where the landscape is a the "Isovalue" height.
Marching Squares is discretizing the map of values into a 2D grid, of size CellCountX * CellCountY.

@param CellCountX               Size of the grid on the X axis
@param CellCountY               Size of the grid on the Y axis
@param Isovalue                 Defines the value where the lines computed will have in the map of values.
@param ValueQuery               Sampling function to get the value for the cell (X,Y).
@param bUseLinearInterpolation  If disabled, a point will be at the middle of cell edges. If we use linear interpolation the point will be linearly interpolated to be placed where the isovalue would be
(using the values on each extremity of the cell edge, so requires 2 more sampling).
```

<a id="sym-582124"></a>

## UPCGOctreeQueries::ForEachPointInsideSphere

Plugins/PCG/Source/PCG/Public/SpatialAlgo/PCGOctreeQueries.h, строка 25 · prototype

```
void UPCGOctreeQueries::ForEachPointInsideSphere(const UPCGBasePointData * InPointData,const FVector & InCenter,const double InRadius,Func InCallback)
```

[Разбор связанной реализации](symbols-0583.md#sym-582139)

Комментарий исходника

```
Query the internal octree to call a func on all points within some sphere. Callback takes the point (as const ref) and its squared distance to the center.
```

<a id="sym-582125"></a>

## UPCGOctreeQueries::GetClosestPoint

Plugins/PCG/Source/PCG/Public/SpatialAlgo/PCGOctreeQueries.h, строка 28 · prototype

```
const FPCGPoint * UPCGOctreeQueries::GetClosestPoint(const UPCGPointData * InPointData,const FVector & InCenter,const bool bInDiscardCenter,const double InSearchDistance=DefaultSearchDistance)
```

[Разбор связанной реализации](symbols-0572.md#sym-571910)

Комментарий исходника

```
Get the closest point to a given position within the search distance, If bInDiscardCenter is true, will reject any points that are exactly at the center. Returns null if not found.
```

<a id="sym-582126"></a>

## UPCGOctreeQueries::GetClosestPointIndex

Plugins/PCG/Source/PCG/Public/SpatialAlgo/PCGOctreeQueries.h, строка 29 · prototype

```
int32 UPCGOctreeQueries::GetClosestPointIndex(const UPCGBasePointData * InPointData,const FVector & InCenter,const bool bInDiscardCenter,const double InSearchDistance=DefaultSearchDistance)
```

[Разбор связанной реализации](symbols-0572.md#sym-571911)

<a id="sym-582127"></a>

## UPCGOctreeQueries::GetClosestPointFromOtherPoint

Plugins/PCG/Source/PCG/Public/SpatialAlgo/PCGOctreeQueries.h, строка 32 · prototype

```
const FPCGPoint * UPCGOctreeQueries::GetClosestPointFromOtherPoint(const UPCGPointData * InPointData,const FPCGPoint & InPoint,const double InSearchDistance=DefaultSearchDistance)
```

[Разбор связанной реализации](symbols-0572.md#sym-571914)

Комментарий исходника

```
Get the nearest point to a given point (that is not itself) within the search distance. Returns null if not found.
```

<a id="sym-582128"></a>

## UPCGOctreeQueries::GetClosestPointIndexFromOtherPointIndex

Plugins/PCG/Source/PCG/Public/SpatialAlgo/PCGOctreeQueries.h, строка 33 · prototype

```
int32 UPCGOctreeQueries::GetClosestPointIndexFromOtherPointIndex(const UPCGBasePointData * InPointData,int32 OtherPointIndex,const double InSearchDistance=DefaultSearchDistance)
```

[Разбор связанной реализации](symbols-0572.md#sym-571916)

<a id="sym-582129"></a>

## UPCGOctreeQueries::GetFarthestPoint

Plugins/PCG/Source/PCG/Public/SpatialAlgo/PCGOctreeQueries.h, строка 36 · prototype

```
const FPCGPoint * UPCGOctreeQueries::GetFarthestPoint(const UPCGPointData * InPointData,const FVector & InCenter,const double InSearchDistance=DefaultSearchDistance)
```

[Разбор связанной реализации](symbols-0572.md#sym-571919)

Комментарий исходника

```
Get the farthest point from a given position within the search distance. Returns null if not found.
```

<a id="sym-582130"></a>

## UPCGOctreeQueries::GetFarthestPointIndex

Plugins/PCG/Source/PCG/Public/SpatialAlgo/PCGOctreeQueries.h, строка 37 · prototype

```
int32 UPCGOctreeQueries::GetFarthestPointIndex(const UPCGBasePointData * InPointData,const FVector & InCenter,const double InSearchDistance=DefaultSearchDistance)
```

[Разбор связанной реализации](symbols-0572.md#sym-571920)

<a id="sym-582131"></a>

## UPCGOctreeQueries::GetFarthestPointFromOtherPoint

Plugins/PCG/Source/PCG/Public/SpatialAlgo/PCGOctreeQueries.h, строка 40 · prototype

```
const FPCGPoint * UPCGOctreeQueries::GetFarthestPointFromOtherPoint(const UPCGPointData * InPointData,const FPCGPoint & InPoint,const double InSearchDistance=DefaultSearchDistance)
```

[Разбор связанной реализации](symbols-0572.md#sym-571923)

Комментарий исходника

```
Get the farthest point from a given point (that is not itself) within the search distance. Returns null if not found.
```

<a id="sym-582132"></a>

## UPCGOctreeQueries::GetFarthestPointIndexFromOtherPointIndex

Plugins/PCG/Source/PCG/Public/SpatialAlgo/PCGOctreeQueries.h, строка 41 · prototype

```
int32 UPCGOctreeQueries::GetFarthestPointIndexFromOtherPointIndex(const UPCGBasePointData * InPointData,int32 OtherPointIndex,const double InSearchDistance)
```

[Разбор связанной реализации](symbols-0572.md#sym-571925)

<a id="sym-582133"></a>

## UPCGOctreeQueries::GetPointsInsideBounds

Plugins/PCG/Source/PCG/Public/SpatialAlgo/PCGOctreeQueries.h, строка 48 · prototype

```
TArray<FPCGPoint> UPCGOctreeQueries::GetPointsInsideBounds(const UPCGPointData * InPointData,const FBox & InBounds)
```

[Разбор связанной реализации](symbols-0572.md#sym-571905)

Комментарий исходника

```
Query the internal octree to return all the points within some bounds.
```

<a id="sym-582134"></a>

## UPCGOctreeQueries::GetPointsInsideSphere

Plugins/PCG/Source/PCG/Public/SpatialAlgo/PCGOctreeQueries.h, строка 52 · prototype

```
TArray<FPCGPoint> UPCGOctreeQueries::GetPointsInsideSphere(const UPCGPointData * InPointData,const FVector & InCenter,const double InRadius)
```

[Разбор связанной реализации](symbols-0572.md#sym-571907)

Комментарий исходника

```
Query the internal octree to return all the points within some sphere.
```

<a id="sym-582135"></a>

## UPCGOctreeQueries::GetClosestPoint

Plugins/PCG/Source/PCG/Public/SpatialAlgo/PCGOctreeQueries.h, строка 56 · prototype

```
void UPCGOctreeQueries::GetClosestPoint(const UPCGPointData * InPointData,const FVector & InCenter,const bool bInDiscardCenter,bool & bOutFound,FPCGPoint & OutPoint,const double InSearchDistance=20000.0)
```

[Разбор связанной реализации](symbols-0572.md#sym-571909)

Комментарий исходника

```
Get the closest point to a given position within the search distance. If bInDiscardCenter is true, will reject any points that is at the center exactly.
```

<a id="sym-582136"></a>

## UPCGOctreeQueries::GetClosestPointFromOtherPoint

Plugins/PCG/Source/PCG/Public/SpatialAlgo/PCGOctreeQueries.h, строка 60 · prototype

```
void UPCGOctreeQueries::GetClosestPointFromOtherPoint(const UPCGPointData * InPointData,const int32 InPointIndex,bool & bOutFound,FPCGPoint & OutPoint,const double InSearchDistance=20000.0)
```

[Разбор связанной реализации](symbols-0572.md#sym-571913)

Комментарий исходника

```
Get the nearest point to a given point within the search distance. The point is referenced by its point index in this point data.
```

<a id="sym-582137"></a>

## UPCGOctreeQueries::GetFarthestPoint

Plugins/PCG/Source/PCG/Public/SpatialAlgo/PCGOctreeQueries.h, строка 64 · prototype

```
void UPCGOctreeQueries::GetFarthestPoint(const UPCGPointData * InPointData,const FVector & InCenter,bool & bOutFound,FPCGPoint & OutPoint,const double InSearchDistance=20000.0)
```

[Разбор связанной реализации](symbols-0572.md#sym-571918)

Комментарий исходника

```
Get the farthest point from a given position, within the search distance.
```

<a id="sym-582138"></a>

## UPCGOctreeQueries::GetFarthestPointFromOtherPoint

Plugins/PCG/Source/PCG/Public/SpatialAlgo/PCGOctreeQueries.h, строка 68 · prototype

```
void UPCGOctreeQueries::GetFarthestPointFromOtherPoint(const UPCGPointData * InPointData,const int32 InPointIndex,bool & bOutFound,FPCGPoint & OutPoint,const double InSearchDistance=20000.0)
```

[Разбор связанной реализации](symbols-0572.md#sym-571922)

Комментарий исходника

```
Get the farthest point from a given point within the search distance. The point is referenced by its point index in this point data.
```

<a id="sym-582139"></a>

## UPCGOctreeQueries::ForEachPointInsideSphere

Plugins/PCG/Source/PCG/Public/SpatialAlgo/PCGOctreeQueries.h, строка 72 · function

```
void UPCGOctreeQueries::ForEachPointInsideSphere(const UPCGBasePointData * InPointData,const FVector & InCenter,const double InRadius,Func Callback)
```

AST · строки 72–109

```
74 Если (!InPointData)
76   Завершает вызов без значения
79 Объявляет — const double Extents = UE_DOUBLE_SQRT_2 * InRadius;
80 Объявляет — const double SquaredRadius = InRadius * InRadius;
81 Объявляет — FBoxCenterAndExtent SearchBounds(InCenter, FVector(Extents, Extents, Extents));
84 Объявляет — const UPCGPointData* PointData = Cast<UPCGPointData>(InPointData);
85 Объявляет — const TArray<FPCGPoint>* Points = PointData ? &PointData->GetPoints() : nullptr;
86 Объявляет — const FPCGPointTransform::ConstValueRange TransformValueRange = InPointData->GetConstTransformValueRange();
88 Вызывает InPointData->GetPointOctree().FindElementsWithBoundsTest(SearchBounds, [InPointData, Points, &TransformValueRange, &InCenter, SquaredRadius, Callback = std::move(Callback)](const PCGPointOctree::FPointRef& PointRef) { if (!InPointData->IsValidRef(PointRef)) { return; } const double SquaredDistance = FVector::DistSquared(InCenter, TransformValueRange[PointRef.Index].GetLocation()); if (SquaredDistance <= SquaredRadius) { if constexpr (std::is_invocable_v<Func, const FPCGPoint&, double>) { check(Points); Callback((*Points)[PointRef.Index], SquaredDistance); } else { Callback(InPointData, PointRef.Index, SquaredDistance); } } })
```

<a id="sym-582140"></a>

## UPCGOctreeQueries::ForEachPointInsideSphere::__anon0e3a80660102

Plugins/PCG/Source/PCG/Public/SpatialAlgo/PCGOctreeQueries.h, строка 89 · function

```
UPCGOctreeQueries::ForEachPointInsideSphere::__anon0e3a80660102(const PCGPointOctree::FPointRef& PointRef)
```

Лямбда AST · строки 89–108

```
88 Захват лямбды — [InPointData, Points, &TransformValueRange, &InCenter, SquaredRadius, Callback = std::move(Callback)]
90 Если (!InPointData->IsValidRef(PointRef))
92   Завершает вызов без значения
95 Объявляет — const double SquaredDistance = FVector::DistSquared(InCenter, TransformValueRange[PointRef.Index].GetLocation());
96 Если (SquaredDistance <= SquaredRadius)
98   Если (std::is_invocable_v<Func, const FPCGPoint&, double>)
100     Вызывает check(Points)
101     Вызывает Callback((*Points)[PointRef.Index], SquaredDistance)
103   Иначе
105     Вызывает Callback(InPointData, PointRef.Index, SquaredDistance)
```

<a id="sym-582141"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 33 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FPCGOnPCGSourceGenerationDone,IPCGBaseSubsystem *,IPCGGraphExecutionSource *,EPCGGenerationStatus)
```

Явное объявление · строки 33–33

```
Объявляет многоадресный делегат. Аргументы объявления — (FPCGOnPCGSourceGenerationDone,IPCGBaseSubsystem *,IPCGGraphExecutionSource *,EPCGGenerationStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-582142"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 34 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FPCGOnPCGSourceUnregistered,IPCGGraphExecutionSource *)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FPCGOnPCGSourceUnregistered,IPCGGraphExecutionSource *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-582143"></a>

## IPCGBaseSubsystem::GetSubsystemWorld

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 48 · function

```
UWorld * IPCGBaseSubsystem::GetSubsystemWorld() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 48–48

```
48 Возвращает nullptr
```

<a id="sym-582144"></a>

## IPCGBaseSubsystem::InitializeBaseSubsystem

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 50 · prototype

```
void IPCGBaseSubsystem::InitializeBaseSubsystem()
```

[Разбор связанной реализации](symbols-0572.md#sym-571927)

<a id="sym-582145"></a>

## IPCGBaseSubsystem::DeinitializeBaseSubsystem

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 51 · prototype

```
void IPCGBaseSubsystem::DeinitializeBaseSubsystem()
```

[Разбор связанной реализации](symbols-0572.md#sym-571928)

<a id="sym-582146"></a>

## IPCGBaseSubsystem::OnScheduleGraph

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 58 · prototype

```
void IPCGBaseSubsystem::OnScheduleGraph(const FPCGStackContext & StackContext)
```

[Разбор связанной реализации](symbols-0572.md#sym-571929)

Комментарий исходника

```
Called by graph executor when a graph is scheduled.
```

<a id="sym-582147"></a>

## IPCGBaseSubsystem::ScheduleGraph

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 61 · prototype

```
FPCGTaskId IPCGBaseSubsystem::ScheduleGraph(const FPCGScheduleGraphParams & InParams)
```

[Разбор связанной реализации](symbols-0572.md#sym-571931)

Комментарий исходника

```
Schedule graph (used internally for dynamic subgraph execution)
```

<a id="sym-582148"></a>

## IPCGBaseSubsystem::ScheduleGeneric

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 64 · prototype

```
FPCGTaskId IPCGBaseSubsystem::ScheduleGeneric(const FPCGScheduleGenericParams & InParams)
```

[Разбор связанной реализации](symbols-0572.md#sym-571932)

Комментарий исходника

```
General job scheduling
```

<a id="sym-582149"></a>

## IPCGBaseSubsystem::CancelGeneration

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 67 · prototype

```
void IPCGBaseSubsystem::CancelGeneration(IPCGGraphExecutionSource * Source)
```

[Разбор связанной реализации](symbols-0572.md#sym-571933)

Комментарий исходника

```
Cancels currently running generation
```

<a id="sym-582150"></a>

## IPCGBaseSubsystem::CancelGeneration

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 70 · prototype

```
void IPCGBaseSubsystem::CancelGeneration(UPCGGraph * Graph)
```

[Разбор связанной реализации](symbols-0572.md#sym-571937)

Комментарий исходника

```
Cancels currently running generation on given graph
```

<a id="sym-582151"></a>

## IPCGBaseSubsystem::IsGraphCurrentlyExecuting

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 73 · prototype

```
bool IPCGBaseSubsystem::IsGraphCurrentlyExecuting(UPCGGraph * Graph)
```

[Разбор связанной реализации](symbols-0572.md#sym-571939)

Комментарий исходника

```
Returns true if there are any tasks for this graph currently scheduled or executing.
```

<a id="sym-582152"></a>

## IPCGBaseSubsystem::IsAnyGraphCurrentlyExecuting

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 76 · prototype

```
bool IPCGBaseSubsystem::IsAnyGraphCurrentlyExecuting() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571940)

Комментарий исходника

```
Returns true if any task is scheduled or executing for any graph
```

<a id="sym-582153"></a>

## IPCGBaseSubsystem::CancelAllGeneration

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 79 · prototype

```
void IPCGBaseSubsystem::CancelAllGeneration()
```

[Разбор связанной реализации](symbols-0572.md#sym-571938)

Комментарий исходника

```
Cancels everything running
```

<a id="sym-582154"></a>

## IPCGBaseSubsystem::GetOutputData

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 82 · prototype

```
bool IPCGBaseSubsystem::GetOutputData(FPCGTaskId InTaskId,FPCGDataCollection & OutData)
```

[Разбор связанной реализации](symbols-0572.md#sym-571944)

Комментарий исходника

```
Gets the output data for a given task
```

<a id="sym-582155"></a>

## IPCGBaseSubsystem::ClearOutputData

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 85 · prototype

```
void IPCGBaseSubsystem::ClearOutputData(FPCGTaskId InTaskId)
```

[Разбор связанной реализации](symbols-0572.md#sym-571945)

Комментарий исходника

```
Clears the output data for a given task. Should only be called on tasks with bNeedsManualClear set to true
```

<a id="sym-582156"></a>

## IPCGBaseSubsystem::GetCache

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 88 · prototype

```
IPCGGraphCache * IPCGBaseSubsystem::GetCache()
```

[Разбор связанной реализации](symbols-0572.md#sym-571955)

Комментарий исходника

```
Returns the interface to the cache, required for element per-data caching
```

<a id="sym-582157"></a>

## IPCGBaseSubsystem::FlushCache

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 91 · prototype

```
void IPCGBaseSubsystem::FlushCache()
```

[Разбор связанной реализации](symbols-0572.md#sym-571956)

Комментарий исходника

```
Flushes the graph cache and graph compiler cache, and in editor trigger a GC.
```

<a id="sym-582158"></a>

## IPCGBaseSubsystem::IsGraphCacheDebuggingEnabled

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 94 · prototype

```
bool IPCGBaseSubsystem::IsGraphCacheDebuggingEnabled() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571941)

Комментарий исходника

```
True if graph cache debugging is enabled.
```

<a id="sym-582159"></a>

## IPCGBaseSubsystem::GetGraphCompiler

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 96 · prototype

```
FPCGGraphCompiler * IPCGBaseSubsystem::GetGraphCompiler()
```

[Разбор связанной реализации](symbols-0572.md#sym-571942)

<a id="sym-582160"></a>

## IPCGBaseSubsystem::GetComputeGraph

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 99 · prototype

```
UPCGComputeGraph * IPCGBaseSubsystem::GetComputeGraph(const UPCGGraph * InGraph,uint32 GridSize,uint32 ComputeGraphIndex)
```

[Разбор связанной реализации](symbols-0572.md#sym-571943)

<a id="sym-582161"></a>

## IPCGBaseSubsystem::GetExecutionCacheEntry

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 103 · function

```
TOptional<typename T::ValueType> IPCGBaseSubsystem::GetExecutionCacheEntry(const IPCGGraphExecutionSource * InSource,TPCGPerExecutionCacheId<T> InCacheId)
```

AST · строки 103–115

```
105 Вызывает check(InSource)
106 Если (IPCGBaseSubsystem* PCGSubsystem = InSource->GetExecutionState().GetSubsystem())
108   Если (FPCGPerExecutionCache* Cache = PCGSubsystem->GetCacheInternal())
110     Возвращает Cache->GetExecutionCacheEntry(InSource, InCacheId)
114 Возвращает TOptional<typename T::ValueType>{}
```

<a id="sym-582162"></a>

## IPCGBaseSubsystem::SetExecutionCacheEntry

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 119 · function

```
void IPCGBaseSubsystem::SetExecutionCacheEntry(const IPCGGraphExecutionSource * InSource,TPCGPerExecutionCacheId<T> InCacheId,typename T::ValueType InValue,bool bValidateWritable=true)
```

AST · строки 119–129

```
121 Вызывает check(InSource)
122 Если (IPCGBaseSubsystem* PCGSubsystem = InSource->GetExecutionState().GetSubsystem())
124   Если (FPCGPerExecutionCache* Cache = PCGSubsystem->GetCacheInternal())
126     Вызывает Cache->SetExecutionCacheEntry(InSource, InCacheId, InValue, bValidateWritable)
```

<a id="sym-582163"></a>

## IPCGBaseSubsystem::GetOrCreateExecutionCacheValue

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 135 · function

```
T::ValueType IPCGBaseSubsystem::GetOrCreateExecutionCacheValue(const IPCGGraphExecutionSource * InSource,TPCGPerExecutionCacheId<T> InCacheId,const FuncType & InMakeEntry,bool bValidateWritable=true)
```

AST · строки 135–146

```
137 Вызывает check(InSource)
138 Если (IPCGBaseSubsystem* PCGSubsystem = InSource->GetExecutionState().GetSubsystem(); PCGSubsystem)
140   Если (FPCGPerExecutionCache* Cache = PCGSubsystem->GetCacheInternal())
142     Возвращает Cache->GetOrCreateExecutionCacheValue(InSource, InCacheId, InMakeEntry, bValidateWritable, PCGSubsystem->IsGraphCacheDebuggingEnabled())
145 Возвращает InMakeEntry()
```

<a id="sym-582164"></a>

## IPCGBaseSubsystem::OnPCGSourceGenerationDone

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 150 · prototype

```
void IPCGBaseSubsystem::OnPCGSourceGenerationDone(IPCGGraphExecutionSource * InExecutionSource,EPCGGenerationStatus InStatus)
```

[Разбор связанной реализации](symbols-0572.md#sym-571952)

<a id="sym-582165"></a>

## IPCGBaseSubsystem::NotifyGraphChanged

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 156 · prototype

```
void IPCGBaseSubsystem::NotifyGraphChanged(UPCGGraph * InGraph,EPCGChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0572.md#sym-571947)

Комментарий исходника

```
Propagate to the graph compiler graph changes
```

<a id="sym-582166"></a>

## IPCGBaseSubsystem::CleanFromCache

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 159 · prototype

```
void IPCGBaseSubsystem::CleanFromCache(const IPCGElement * InElement,const UPCGSettings * InSettings=nullptr)
```

[Разбор связанной реализации](symbols-0572.md#sym-571948)

Комментарий исходника

```
Cleans up the graph cache on an element basis. InSettings is used for debugging and is optional.
```

<a id="sym-582167"></a>

## IPCGBaseSubsystem::GetStackContext

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 162 · prototype

```
bool IPCGBaseSubsystem::GetStackContext(const IPCGGraphExecutionSource * InSource,FPCGStackContext & OutStackContext)
```

[Разбор связанной реализации](symbols-0572.md#sym-571950)

Комментарий исходника

```
Gets the execution stack information for the given component (depending on partitioning, grid size, etc.) but with no component frames.
```

<a id="sym-582168"></a>

## IPCGBaseSubsystem::GetStackContext

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 165 · prototype

```
bool IPCGBaseSubsystem::GetStackContext(UPCGGraph * InGraph,uint32 GridSize,bool bIsPartitioned,FPCGStackContext & OutStackContext)
```

[Разбор связанной реализации](symbols-0572.md#sym-571949)

Комментарий исходника

```
Gets the base execution stack information for a specific graph & grid size.
```

<a id="sym-582169"></a>

## IPCGBaseSubsystem::GetGraphCacheEntryCount

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 168 · prototype

```
uint32 IPCGBaseSubsystem::GetGraphCacheEntryCount(IPCGElement * InElement) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571951)

Комментарий исходника

```
Returns how many times InElement is present in the cache.
```

<a id="sym-582170"></a>

## IPCGBaseSubsystem::GetOnPCGSourceGenerationDone

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 170 · function

```
FPCGOnPCGSourceGenerationDone & IPCGBaseSubsystem::GetOnPCGSourceGenerationDone()
```

Границы Ctags · строки 170–170

```
170 Возвращает OnPCGSourceGenerationDoneDelegate
```

<a id="sym-582171"></a>

## IPCGBaseSubsystem::GetOnPCGSourceUnregistered

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 171 · function

```
FPCGOnPCGSourceUnregistered & IPCGBaseSubsystem::GetOnPCGSourceUnregistered()
```

Границы Ctags · строки 171–171

```
171 Возвращает OnPCGSourceUnregisteredDelegate
```

<a id="sym-582172"></a>

## IPCGBaseSubsystem::CreateExecutionSource

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 176 · function

```
requires std::is_base_of_v<IPCGGraphExecutionSource,SourceType> SourceType * IPCGBaseSubsystem::CreateExecutionSource(const typename SourceType::ParamsType & InParams,UObject * Outer=nullptr)
```

AST · строки 176–206

```
178 Вызывает check(IsInGameThread())
179 Если (!InParams.GraphInterface)
181   Возвращает nullptr
184 Объявляет — SourceType* NewSource = NewObject<SourceType>(Outer ? Outer : GetTransientPackageAsObject());
185 Вызывает NewSource->Initialize(InParams)
187 Если (InParams.bFireAndForgetExecution)
189   Объявляет — IPCGBaseSubsystem* Subsystem = NewSource->GetExecutionState().GetSubsystem();
190   Вызывает check(Subsystem)
192   Объявляет — FPCGOnPCGSourceGenerationDone GenerationCallbackWrapper;
193   Если (InParams.GenerationCallback.IsBound())
195     Вызывает GenerationCallbackWrapper.AddLambda([GenerationCallback = InParams.GenerationCallback](IPCGBaseSubsystem*, IPCGGraphExecutionSource* Source, EPCGGenerationStatus Status) { GenerationCallback.ExecuteIfBound(Source, Status); })
201   Вызывает Subsystem->GraphExecutions.Emplace(NewSource, GenerationCallbackWrapper)
202   Вызывает NewSource->Generate()
205 Возвращает NewSource
```

<a id="sym-582173"></a>

## IPCGBaseSubsystem::CreateExecutionSource::__anonbffc206a0102

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 196 · function

```
IPCGBaseSubsystem::CreateExecutionSource::__anonbffc206a0102(IPCGBaseSubsystem*, IPCGGraphExecutionSource* Source, EPCGGenerationStatus Status)
```

Лямбда AST · строки 196–198

```
195 Захват лямбды — [GenerationCallback = InParams.GenerationCallback]
197 Вызывает GenerationCallback.ExecuteIfBound(Source, Status)
```

<a id="sym-582174"></a>

## IPCGBaseSubsystem::GetTickEndTime

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 211 · prototype

```
double IPCGBaseSubsystem::GetTickEndTime() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571934)

Комментарий исходника

```
Returns the expected end time of the tick. By default, it's the current time + the budget of the graph executor.
```

<a id="sym-582175"></a>

## IPCGBaseSubsystem::Tick

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 214 · prototype

```
double IPCGBaseSubsystem::Tick()
```

[Разбор связанной реализации](symbols-0572.md#sym-571935)

Комментарий исходника

```
Tick the graph executor. Return expected end time.
```

<a id="sym-582176"></a>

## IPCGBaseSubsystem::CancelGeneration

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 216 · prototype

```
void IPCGBaseSubsystem::CancelGeneration(IPCGGraphExecutionSource * Source,bool bCleanupUnusedResources)
```

[Разбор связанной реализации](symbols-0572.md#sym-571936)

<a id="sym-582177"></a>

## IPCGBaseSubsystem::CancelGenerationInternal

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 218 · function

```
void IPCGBaseSubsystem::CancelGenerationInternal(IPCGGraphExecutionSource * Source,bool bCleanupUnusedResources)
```

Границы Ctags · строки 218–218

```
218 Пустое тело функции.
```

<a id="sym-582178"></a>

## IPCGBaseSubsystem::GetCacheInternal

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 220 · prototype

```
FPCGPerExecutionCache * IPCGBaseSubsystem::GetCacheInternal() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571930)

<a id="sym-582179"></a>

## IPCGBaseSubsystem::SetDisableClearResults

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 225 · prototype

```
void IPCGBaseSubsystem::SetDisableClearResults(bool bInDisableClearResults)
```

[Разбор связанной реализации](symbols-0572.md#sym-571954)

<a id="sym-582180"></a>

## IPCGBaseSubsystem::AddReferencedObjects

Plugins/PCG/Source/PCG/Public/Subsystems/IPCGBaseSubsystem.h, строка 227 · prototype

```
void IPCGBaseSubsystem::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0572.md#sym-571946)

<a id="sym-582181"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/PCG/Source/PCG/Public/Subsystems/PCGEngineSubsystem.h, строка 16 · prototype

```
DECLARE_DELEGATE_TwoParams(FPCGOnEditorGenerationDone,IPCGGraphExecutionSource *,EPCGGenerationStatus)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FPCGOnEditorGenerationDone,IPCGGraphExecutionSource *,EPCGGenerationStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-582182"></a>

## UPCGEngineSubsystem::Get

Plugins/PCG/Source/PCG/Public/Subsystems/PCGEngineSubsystem.h, строка 40 · prototype

```
UPCGEngineSubsystem * UPCGEngineSubsystem::Get()
```

[Разбор связанной реализации](symbols-0572.md#sym-571957)

<a id="sym-582183"></a>

## UPCGEngineSubsystem::AddReferencedObjects

Plugins/PCG/Source/PCG/Public/Subsystems/PCGEngineSubsystem.h, строка 43 · prototype

```
void UPCGEngineSubsystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0572.md#sym-571958)

<a id="sym-582184"></a>

## UPCGEngineSubsystem::Initialize

Plugins/PCG/Source/PCG/Public/Subsystems/PCGEngineSubsystem.h, строка 45 · prototype

```
void UPCGEngineSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0572.md#sym-571959)

<a id="sym-582185"></a>

## UPCGEngineSubsystem::Deinitialize

Plugins/PCG/Source/PCG/Public/Subsystems/PCGEngineSubsystem.h, строка 46 · prototype

```
void UPCGEngineSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0572.md#sym-571960)

<a id="sym-582186"></a>

## UPCGEngineSubsystem::GenerateGraph

Plugins/PCG/Source/PCG/Public/Subsystems/PCGEngineSubsystem.h, строка 48 · prototype

```
void UPCGEngineSubsystem::GenerateGraph(const FPCGGenerateGraphParams & InParams)
```

[Разбор связанной реализации](symbols-0572.md#sym-571962)

<a id="sym-582187"></a>

## UPCGEngineSubsystem::NotifyGraphChanged

Plugins/PCG/Source/PCG/Public/Subsystems/PCGEngineSubsystem.h, строка 50 · prototype

```
void UPCGEngineSubsystem::NotifyGraphChanged(UPCGGraph * InGraph,EPCGChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0572.md#sym-571961)

<a id="sym-582188"></a>

## UPCGEngineSubsystem::CreateExecutionSource

Plugins/PCG/Source/PCG/Public/Subsystems/PCGEngineSubsystem.h, строка 53 · prototype

```
UPCGDefaultExecutionSource * UPCGEngineSubsystem::CreateExecutionSource(const FPCGDefaultExecutionSourceParams & InParams)
```

[Разбор связанной реализации](symbols-0572.md#sym-571963)

<a id="sym-582189"></a>

## UPCGEngineSubsystem::Tick

Plugins/PCG/Source/PCG/Public/Subsystems/PCGEngineSubsystem.h, строка 58 · prototype

```
void UPCGEngineSubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0572.md#sym-571964)

Комментарий исходника

```
** FTickableGameObject Interface
```

<a id="sym-582190"></a>

## UPCGEngineSubsystem::GetTickableTickType

Plugins/PCG/Source/PCG/Public/Subsystems/PCGEngineSubsystem.h, строка 59 · prototype

```
ETickableTickType UPCGEngineSubsystem::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571965)

<a id="sym-582191"></a>

## UPCGEngineSubsystem::GetStatId

Plugins/PCG/Source/PCG/Public/Subsystems/PCGEngineSubsystem.h, строка 60 · prototype

```
TStatId UPCGEngineSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571966)

<a id="sym-582192"></a>

## UPCGEngineSubsystem::IsTickableInEditor

Plugins/PCG/Source/PCG/Public/Subsystems/PCGEngineSubsystem.h, строка 61 · function

```
bool UPCGEngineSubsystem::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–61

```
61 Возвращает true
```

<a id="sym-582193"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 55 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FPCGOnComponentGenerationCompleteOrCancelled,UPCGSubsystem *)
```

Явное объявление · строки 55–55

```
Объявляет многоадресный делегат. Аргументы объявления — (FPCGOnComponentGenerationCompleteOrCancelled,UPCGSubsystem *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-582194"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 58 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FPCGOnPCGComponentGenerationDone,UPCGSubsystem *,UPCGComponent *,EPCGGenerationStatus)
```

Явное объявление · строки 58–58

```
Объявляет многоадресный делегат. Аргументы объявления — (FPCGOnPCGComponentGenerationDone,UPCGSubsystem *,UPCGComponent *,EPCGGenerationStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-582195"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 61 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FPCGOnPCGComponentUnregistered,UPCGComponent *)
```

Явное объявление · строки 61–61

```
Объявляет многоадресный делегат. Аргументы объявления — (FPCGOnPCGComponentUnregistered,UPCGComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-582196"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 64 · prototype

```
DECLARE_MULTICAST_DELEGATE(FPCGOnAllComponentsGenerated)
```

Явное объявление · строки 64–64

```
Объявляет многоадресный делегат. Аргументы объявления — (FPCGOnAllComponentsGenerated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-582197"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 67 · prototype

```
DECLARE_MULTICAST_DELEGATE(FPCGOnAllComponentsCleanedup)
```

Явное объявление · строки 67–67

```
Объявляет многоадресный делегат. Аргументы объявления — (FPCGOnAllComponentsCleanedup). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-582198"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 70 · prototype

```
DECLARE_MULTICAST_DELEGATE(FPCGOnAllComponentsClearedLink)
```

Явное объявление · строки 70–70

```
Объявляет многоадресный делегат. Аргументы объявления — (FPCGOnAllComponentsClearedLink). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-582199"></a>

## UPCGSubsystem::UPCGSubsystem

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 86 · prototype

```
UPCGSubsystem::UPCGSubsystem()
```

[Разбор связанной реализации](symbols-0572.md#sym-571976)

<a id="sym-582200"></a>

## UPCGSubsystem::AddReferencedObjects

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 89 · prototype

```
void UPCGSubsystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0572.md#sym-571977)

Комментарий исходника

```
Add UObject references for GC
```

<a id="sym-582201"></a>

## UPCGSubsystem::GetSubsystemForCurrentWorld

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 92 · prototype

```
UPCGSubsystem * UPCGSubsystem::GetSubsystemForCurrentWorld()
```

[Разбор связанной реализации](symbols-0572.md#sym-571978)

Комментарий исходника

```
To be used when a PCG component can not have a world anymore, to unregister itself.
```

<a id="sym-582202"></a>

## UPCGSubsystem::GetSubsystemWorld

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 94 · function

```
UWorld * UPCGSubsystem::GetSubsystemWorld() const
```

Возвращает результат GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает GetWorld()
```

<a id="sym-582203"></a>

## UPCGSubsystem::Deinitialize

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 97 · prototype

```
void UPCGSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0572.md#sym-571979)

Комментарий исходника

```
~ Begin USubsystem Interface.
```

<a id="sym-582204"></a>

## UPCGSubsystem::PostInitialize

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 101 · prototype

```
void UPCGSubsystem::PostInitialize()
```

[Разбор связанной реализации](symbols-0572.md#sym-571980)

Комментарий исходника

```
~ Begin UWorldSubsystem Interface.
```

<a id="sym-582205"></a>

## UPCGSubsystem::Tick

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 106 · prototype

```
void UPCGSubsystem::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0572.md#sym-571987)

Комментарий исходника

```
~ Begin FTickableGameObject
```

<a id="sym-582206"></a>

## UPCGSubsystem::IsTickableInEditor

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 107 · function

```
bool UPCGSubsystem::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 107–107

```
107 Возвращает true
```

<a id="sym-582207"></a>

## UPCGSubsystem::GetTickableTickType

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 108 · prototype

```
ETickableTickType UPCGSubsystem::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-0573.md#sym-572018)

<a id="sym-582208"></a>

## UPCGSubsystem::GetStatId

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 109 · prototype

```
TStatId UPCGSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-0573.md#sym-572019)

<a id="sym-582209"></a>

## UPCGSubsystem::GetInstance

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 113 · prototype

```
UPCGSubsystem * UPCGSubsystem::GetInstance(UWorld * World)
```

[Разбор связанной реализации](symbols-0572.md#sym-571982)

Комментарий исходника

```
Will return the subsystem from the World if it exists and if it is initialized
```

<a id="sym-582210"></a>

## UPCGSubsystem::RegisterBeginTickAction

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 119 · prototype

```
void UPCGSubsystem::RegisterBeginTickAction(FTickAction && Action)
```

[Разбор связанной реализации](symbols-0572.md#sym-571983)

<a id="sym-582211"></a>

## UPCGSubsystem::GetActiveEditorInstance

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 123 · prototype

```
UPCGSubsystem * UPCGSubsystem::GetActiveEditorInstance()
```

[Разбор связанной реализации](symbols-0572.md#sym-571984)

Комментарий исходника

```
Returns PIE world if it is active, otherwise returns editor world.
```

<a id="sym-582212"></a>

## UPCGSubsystem::SetConstructionScriptSourceComponent

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 125 · prototype

```
void UPCGSubsystem::SetConstructionScriptSourceComponent(UPCGComponent * InComponent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571985)

<a id="sym-582213"></a>

## UPCGSubsystem::RemoveAndCopyConstructionScriptSourceComponent

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 126 · prototype

```
bool UPCGSubsystem::RemoveAndCopyConstructionScriptSourceComponent(AActor * InComponentOwner,FName InComponentName,UPCGComponent * & OutSourceComponent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571986)

<a id="sym-582214"></a>

## UPCGSubsystem::IsComponentBeingUnloaded

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 129 · prototype

```
bool UPCGSubsystem::IsComponentBeingUnloaded(UActorComponent * InActorComponent) const
```

[Разбор связанной реализации](symbols-0573.md#sym-572093)

Комментарий исходника

```
Returns true if the Component is being unloaded through World Partition editor unloading or if the level the component is part of is being removed from world
```

<a id="sym-582215"></a>

## UPCGSubsystem::GetPCGWorldActor

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 132 · prototype

```
APCGWorldActor * UPCGSubsystem::GetPCGWorldActor()
```

[Разбор связанной реализации](symbols-0572.md#sym-571989)

<a id="sym-582216"></a>

## UPCGSubsystem::FindPCGWorldActor

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 133 · prototype

```
APCGWorldActor * UPCGSubsystem::FindPCGWorldActor()
```

[Разбор связанной реализации](symbols-0572.md#sym-571992)

<a id="sym-582217"></a>

## UPCGSubsystem::GetPCGQualityLevel

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 136 · prototype

```
int32 UPCGSubsystem::GetPCGQualityLevel()
```

[Разбор связанной реализации](symbols-0572.md#sym-571993)

Комментарий исходника

```
Returns current quality level between Low (0) and Cinematic (4).
```

<a id="sym-582218"></a>

## UPCGSubsystem::OnPCGQualityLevelChanged

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 137 · prototype

```
void UPCGSubsystem::OnPCGQualityLevelChanged()
```

[Разбор связанной реализации](symbols-0572.md#sym-571994)

<a id="sym-582219"></a>

## UPCGSubsystem::OnScalabilitySettingsChanged

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 139 · prototype

```
void UPCGSubsystem::OnScalabilitySettingsChanged(const Scalability::FQualityLevels & QualityLevels)
```

[Разбор связанной реализации](symbols-0572.md#sym-571996)

<a id="sym-582220"></a>

## UPCGSubsystem::DestroyAllPCGWorldActors

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 142 · prototype

```
void UPCGSubsystem::DestroyAllPCGWorldActors()
```

[Разбор связанной реализации](symbols-0572.md#sym-571998)

<a id="sym-582221"></a>

## UPCGSubsystem::DestroyCurrentPCGWorldActor

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 143 · prototype

```
void UPCGSubsystem::DestroyCurrentPCGWorldActor()
```

[Разбор связанной реализации](symbols-0572.md#sym-571997)

<a id="sym-582222"></a>

## UPCGSubsystem::LogAbnormalComponentStates

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 144 · prototype

```
void UPCGSubsystem::LogAbnormalComponentStates(bool bGroupByState) const
```

[Разбор связанной реализации](symbols-0573.md#sym-572001)

<a id="sym-582223"></a>

## UPCGSubsystem::GetOrCreateDebugActor

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 146 · prototype

```
AActor * UPCGSubsystem::GetOrCreateDebugActor()
```

[Разбор связанной реализации](symbols-0572.md#sym-572000)

<a id="sym-582224"></a>

## UPCGSubsystem::RegisterPCGWorldActor

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 148 · prototype

```
void UPCGSubsystem::RegisterPCGWorldActor(APCGWorldActor * InActor)
```

[Разбор связанной реализации](symbols-0573.md#sym-572003)

<a id="sym-582225"></a>

## UPCGSubsystem::UnregisterPCGWorldActor

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 149 · prototype

```
void UPCGSubsystem::UnregisterPCGWorldActor(APCGWorldActor * InActor)
```

[Разбор связанной реализации](symbols-0573.md#sym-572004)

<a id="sym-582226"></a>

## UPCGSubsystem::OnOriginalExecutionSourceRegistered

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 151 · prototype

```
void UPCGSubsystem::OnOriginalExecutionSourceRegistered(IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0573.md#sym-572005)

<a id="sym-582227"></a>

## UPCGSubsystem::OnOriginalExecutionSourceUnregistered

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 152 · prototype

```
void UPCGSubsystem::OnOriginalExecutionSourceUnregistered(IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0573.md#sym-572006)

<a id="sym-582228"></a>

## UPCGSubsystem::OnOriginalExecutionSourceReplaced

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 155 · prototype

```
void UPCGSubsystem::OnOriginalExecutionSourceReplaced(const IPCGGraphExecutionSource * InOldExecutionSource,IPCGGraphExecutionSource * InNewExecutionSource)
```

[Разбор связанной реализации](symbols-0573.md#sym-572007)

Комментарий исходника

```
In case of blueprints, we need to remap the old execution source destroyed by the construction script to the new one.
```

<a id="sym-582229"></a>

## UPCGSubsystem::GetLandscapeCache

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 157 · prototype

```
UPCGLandscapeCache * UPCGSubsystem::GetLandscapeCache()
```

[Разбор связанной реализации](symbols-0573.md#sym-572008)

<a id="sym-582230"></a>

## UPCGSubsystem::ScheduleComponent

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 160 · prototype

```
FPCGTaskId UPCGSubsystem::ScheduleComponent(UPCGComponent * PCGComponent,uint32 Grid,bool bForce,const TArray<FPCGTaskId> & InDependencies)
```

[Разбор связанной реализации](symbols-0573.md#sym-572009)

Комментарий исходника

```
Schedule graph(owner->graph)
```

<a id="sym-582231"></a>

## UPCGSubsystem::ScheduleComponent

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 163 · prototype

```
FPCGTaskId UPCGSubsystem::ScheduleComponent(UPCGComponent * PCGComponent,EPCGHiGenGrid Grid,bool bForce,const TArray<FPCGTaskId> & InDependencies)
```

[Разбор связанной реализации](symbols-0573.md#sym-572012)

<a id="sym-582232"></a>

## UPCGSubsystem::ScheduleCleanup

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 166 · prototype

```
FPCGTaskId UPCGSubsystem::ScheduleCleanup(UPCGComponent * PCGComponent,bool bRemoveComponents,const TArray<FPCGTaskId> & Dependencies)
```

[Разбор связанной реализации](symbols-0573.md#sym-572013)

Комментарий исходника

```
Schedule cleanup(owner->graph).
```

<a id="sym-582233"></a>

## UPCGSubsystem::ScheduleGraph

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 170 · prototype

```
FPCGTaskId UPCGSubsystem::ScheduleGraph(UPCGGraph * Graph,IPCGGraphExecutionSource * ExecutionSource,FPCGElementPtr PreGraphElement,FPCGElementPtr InputElement,const TArray<FPCGTaskId> & Dependencies,const FPCGStack * InFromStack,bool bAllowHierarchicalGeneration)
```

[Разбор связанной реализации](symbols-0573.md#sym-572017)

<a id="sym-582234"></a>

## UPCGSubsystem::ScheduleGraph

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 180 · prototype

```
FPCGTaskId UPCGSubsystem::ScheduleGraph(IPCGGraphExecutionSource * ExecutionSource,const TArray<FPCGTaskId> & Dependencies)
```

[Разбор связанной реализации](symbols-0573.md#sym-572016)

Комментарий исходника

```
Schedule graph (used internally for dynamic subgraph execution)
```

<a id="sym-582235"></a>

## UPCGSubsystem::ScheduleGeneric

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 189 · prototype

```
FPCGTaskId UPCGSubsystem::ScheduleGeneric(TFunction<bool ()> InOperation,IPCGGraphExecutionSource * ExecutionSource,const TArray<FPCGTaskId> & TaskExecutionDependencies) const
```

[Разбор связанной реализации](symbols-0573.md#sym-572020)

Комментарий исходника

```
General job scheduling
 @param InOperation:               Callback that returns true if the task is done, false otherwise.
 @param ExecutionSource:           Execution source associated with this task. Can be null.
 @param TaskExecutionDependencies: Task will wait on these tasks to execute and won't take their output data as input.
```

<a id="sym-582236"></a>

## UPCGSubsystem::ScheduleGeneric

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 197 · prototype

```
FPCGTaskId UPCGSubsystem::ScheduleGeneric(TFunction<bool ()> InOperation,TFunction<void ()> InAbortOperation,IPCGGraphExecutionSource * ExecutionSource,const TArray<FPCGTaskId> & TaskExecutionDependencies) const
```

[Разбор связанной реализации](symbols-0573.md#sym-572021)

Комментарий исходника

```
General job scheduling
 @param InOperation:               Callback that returns true if the task is done, false otherwise.
 @param InAbortOperation:          Callback that will be called if the generic task is cancelled for any reason.
 @param ExecutionSource:           Execution source associated with this task. Can be null.
 @param TaskExecutionDependencies: Task will wait on these tasks to execute and won't take their output data as input.
```

<a id="sym-582237"></a>

## UPCGSubsystem::ScheduleGenericWithContext

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 205 · prototype

```
FPCGTaskId UPCGSubsystem::ScheduleGenericWithContext(TFunction<bool (FPCGContext *)> InOperation,IPCGGraphExecutionSource * ExecutionSource,const TArray<FPCGTaskId> & TaskExecutionDependencies,const TArray<FPCGTaskId> & TaskDataDependencies) const
```

[Разбор связанной реализации](symbols-0573.md#sym-572022)

Комментарий исходника

```
General job scheduling with context
 @param InOperation:               Callback that takes a Context as argument and returns true if the task is done, false otherwise.
 @param ExecutionSource:           Execution source associated with this task. Can be null.
 @param TaskExecutionDependencies: Task will wait on these tasks to execute and won't take their output data as input.
 @param TaskDataDependencies:      Task will wait on these tasks to execute and will take their output data as input.
```

<a id="sym-582238"></a>

## UPCGSubsystem::ScheduleGenericWithContext

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 214 · prototype

```
FPCGTaskId UPCGSubsystem::ScheduleGenericWithContext(TFunction<bool (FPCGContext *)> InOperation,TFunction<void (FPCGContext *)> InAbortOperation,IPCGGraphExecutionSource * ExecutionSource,const TArray<FPCGTaskId> & TaskExecutionDependencies,const TArray<FPCGTaskId> & TaskDataDependencies) const
```

[Разбор связанной реализации](symbols-0573.md#sym-572023)

Комментарий исходника

```
General job scheduling with context
 @param InOperation:               Callback that takes a Context as argument and returns true if the task is done, false otherwise.
 @param InAbortOperation:          Callback that will be called if the generic task is cancelled for any reason.
 @param ExecutionSource:           Execution source associated with this task. Can be null.
 @param TaskExecutionDependencies: Task will wait on these tasks to execute and won't take their output data as input.
 @param TaskDataDependencies:      Task will wait on these tasks to execute and will take their output data as input.
```

<a id="sym-582239"></a>

## UPCGSubsystem::RefreshRuntimeGenExecutionSource

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 217 · prototype

```
void UPCGSubsystem::RefreshRuntimeGenExecutionSource(IPCGGraphExecutionSource * RuntimeExecutionSource,EPCGChangeType ChangeType=EPCGChangeType::None)
```

[Разбор связанной реализации](symbols-0573.md#sym-572027)

Комментарий исходника

```
Asks the runtime generation scheduler to refresh a given GenerateAtRuntime execution source. ChangeType should be 'GenerationGrid' to perform a full cleanup of PAs and local sources.
```

<a id="sym-582240"></a>

## UPCGSubsystem::RefreshAllRuntimeGenExecutionSources

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 221 · prototype

```
void UPCGSubsystem::RefreshAllRuntimeGenExecutionSources(EPCGChangeType ChangeType=EPCGChangeType::None,ERuntimeGenRefreshReason Reason=ERuntimeGenRefreshReason::UserRequested)
```

[Разбор связанной реализации](symbols-0573.md#sym-572029)

Комментарий исходника

```
Refresh all GenerateAtRuntime execution sources. ChangeType should be 'GenerationGrid' to perform a full cleanup of PAs and local sources.
 If reason is UserRequested then all sources will refresh; otherwise it depends on the refresh flags set on the graph for each source.
```

<a id="sym-582241"></a>

## UPCGSubsystem::DirtyRuntimeGenExecutionSources

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 225 · prototype

```
void UPCGSubsystem::DirtyRuntimeGenExecutionSources(EPCGChangeType ChangeType=EPCGChangeType::None,ERuntimeGenRefreshReason Reason=ERuntimeGenRefreshReason::UserRequested)
```

[Разбор связанной реализации](symbols-0573.md#sym-572030)

Комментарий исходника

```
Marks execution sources dirty; on next tick they are refreshed via RefreshAllRuntimeGenExecutionSources with the union of all reasons queued since last tick.
 Defer variant for events that may fire many times in quick succession (e.g. viewport resize).
```

<a id="sym-582242"></a>

## UPCGSubsystem::RefreshAllComponentsFiltered

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 229 · prototype

```
void UPCGSubsystem::RefreshAllComponentsFiltered(const TFunction<bool (UPCGComponent *)> & ComponentFilter,EPCGChangeType ChangeType=EPCGChangeType::None)
```

[Разбор связанной реализации](symbols-0573.md#sym-572031)

Комментарий исходника

```
Refresh all components selected by the filter (runtime generated or otherwise).
```

<a id="sym-582243"></a>

## UPCGSubsystem::GetRuntimeGenScheduler

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 232 · function

```
FPCGRuntimeGenScheduler * UPCGSubsystem::GetRuntimeGenScheduler() const
```

AST · строки 232–232

```
232 Возвращает RuntimeGenScheduler
```

<a id="sym-582244"></a>

## UPCGSubsystem::RegisterOrUpdateExecutionSource

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 235 · prototype

```
bool UPCGSubsystem::RegisterOrUpdateExecutionSource(IPCGGraphExecutionSource * InExecutionSource,bool bDoPartitionMapping=true)
```

[Разбор связанной реализации](symbols-0573.md#sym-572104)

Комментарий исходника

```
Register a new execution source or update it, will be added to the octree if it doesn't exists yet. Returns true if it was added/updated. Thread safe
```

<a id="sym-582245"></a>

## UPCGSubsystem::RemapExecutionSource

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 238 · prototype

```
bool UPCGSubsystem::RemapExecutionSource(const IPCGGraphExecutionSource * InOldExecutionSource,IPCGGraphExecutionSource * InNewExecutionSource,bool bDoPartitionMapping)
```

[Разбор связанной реализации](symbols-0573.md#sym-572105)

Комментарий исходника

```
In case of blueprints, we need to remap the old execution source destroyed by the construction script to the new one. Returns true if re-mapping succeeded.
```

<a id="sym-582246"></a>

## UPCGSubsystem::UnregisterExecutionSource

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 241 · prototype

```
void UPCGSubsystem::UnregisterExecutionSource(IPCGGraphExecutionSource * InExecutionSource,bool bForce=false)
```

[Разбор связанной реализации](symbols-0573.md#sym-572106)

Комментарий исходника

```
Unregister a execution source, will be removed from the octree. Can force it, if we have a delayed unregister. Thread safe
```

<a id="sym-582247"></a>

## UPCGSubsystem::RegisterPartitionActor

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 244 · prototype

```
void UPCGSubsystem::RegisterPartitionActor(APCGPartitionActor * InActor)
```

[Разбор связанной реализации](symbols-0573.md#sym-572102)

Комментарий исходника

```
Register a new Partition actor, will be added to a map and will query all intersecting volume to bind to them if asked. Thread safe
```

<a id="sym-582248"></a>

## UPCGSubsystem::UnregisterPartitionActor

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 247 · prototype

```
void UPCGSubsystem::UnregisterPartitionActor(APCGPartitionActor * InActor)
```

[Разбор связанной реализации](symbols-0573.md#sym-572103)

Комментарий исходника

```
Unregister a Partition actor, will be removed from the map and remove itself to all intersecting volumes. Thread safe
```

<a id="sym-582249"></a>

## UPCGSubsystem::GetAllRegisteredPartitionedExecutionSources

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 249 · prototype

```
TSet<IPCGGraphExecutionSource * > UPCGSubsystem::GetAllRegisteredPartitionedExecutionSources() const
```

[Разбор связанной реализации](symbols-0573.md#sym-572107)

<a id="sym-582250"></a>

## UPCGSubsystem::GetAllRegisteredExecutionSources

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 250 · prototype

```
TSet<IPCGGraphExecutionSource * > UPCGSubsystem::GetAllRegisteredExecutionSources() const
```

[Разбор связанной реализации](symbols-0573.md#sym-572108)

<a id="sym-582251"></a>

## UPCGSubsystem::ForAllRegisteredLocalComponents

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 253 · prototype

```
void UPCGSubsystem::ForAllRegisteredLocalComponents(UPCGComponent * InOriginalComponent,const TFunctionRef<void (UPCGComponent *)> & InFunc) const
```

[Разбор связанной реализации](symbols-0573.md#sym-572032)

Комментарий исходника

```
Call the InFunc function to all local components registered to the original component. Thread safe
```

<a id="sym-582252"></a>

## UPCGSubsystem::ForAllRegisteredIntersectingLocalComponents

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 256 · prototype

```
void UPCGSubsystem::ForAllRegisteredIntersectingLocalComponents(UPCGComponent * InOriginalComponent,const FBoxCenterAndExtent & InBounds,const TFunctionRef<void (UPCGComponent *)> & InFunc) const
```

[Разбор связанной реализации](symbols-0573.md#sym-572034)

Комментарий исходника

```
Call the InFunc function to all local component registered to the original component within some bounds. Thread safe
```

<a id="sym-582253"></a>

## UPCGSubsystem::GetAllIntersectingExecutionSources

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 259 · prototype

```
TArray<IPCGGraphExecutionSource * > UPCGSubsystem::GetAllIntersectingExecutionSources(const FBoxCenterAndExtent & InBounds) const
```

[Разбор связанной реализации](symbols-0573.md#sym-572110)

Комментарий исходника

```
Gather all the Execution sources within some bounds.
```

<a id="sym-582254"></a>

## UPCGSubsystem::ForAllOverlappingComponentsInHierarchy

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 262 · prototype

```
void UPCGSubsystem::ForAllOverlappingComponentsInHierarchy(UPCGComponent * InComponent,const TFunctionRef<void (UPCGComponent *)> & InFunc) const
```

[Разбор связанной реализации](symbols-0573.md#sym-572036)

Комментарий исходника

```
Traverses the hierarchy associated with the given component and calls InFunc for each overlapping component.
```

<a id="sym-582255"></a>

## UPCGSubsystem::ForAllIntersectingPartitionedExecutionSources

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 265 · prototype

```
void UPCGSubsystem::ForAllIntersectingPartitionedExecutionSources(const FBoxCenterAndExtent & InBounds,TFunctionRef<void (IPCGGraphExecutionSource *)> InFunc) const
```

[Разбор связанной реализации](symbols-0573.md#sym-572109)

Комментарий исходника

```
Call the InFunc on all partitioned execution source in specified bounds.
```

<a id="sym-582256"></a>

## UPCGSubsystem::OnOriginalComponentRegistered

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 268 · prototype

```
void UPCGSubsystem::OnOriginalComponentRegistered(UPCGComponent * InComponent)
```

[Разбор связанной реализации](symbols-0573.md#sym-572125)

<a id="sym-582257"></a>

## UPCGSubsystem::OnOriginalComponentUnregistered

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 271 · prototype

```
void UPCGSubsystem::OnOriginalComponentUnregistered(UPCGComponent * InComponent)
```

[Разбор связанной реализации](symbols-0573.md#sym-572126)

<a id="sym-582258"></a>

## UPCGSubsystem::RegisterOrUpdatePCGComponent

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 274 · prototype

```
bool UPCGSubsystem::RegisterOrUpdatePCGComponent(UPCGComponent * InComponent,bool bDoActorMapping=true)
```

[Разбор связанной реализации](symbols-0573.md#sym-572111)

<a id="sym-582259"></a>

## UPCGSubsystem::RemapPCGComponent

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 277 · prototype

```
bool UPCGSubsystem::RemapPCGComponent(const UPCGComponent * OldComponent,UPCGComponent * NewComponent,bool bDoActorMapping)
```

[Разбор связанной реализации](symbols-0573.md#sym-572112)

<a id="sym-582260"></a>

## UPCGSubsystem::UnregisterPCGComponent

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 280 · prototype

```
void UPCGSubsystem::UnregisterPCGComponent(UPCGComponent * InComponent,bool bForce=false)
```

[Разбор связанной реализации](symbols-0573.md#sym-572113)

<a id="sym-582261"></a>

## UPCGSubsystem::GetAllRegisteredPartitionedComponents

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 283 · prototype

```
TSet<UPCGComponent * > UPCGSubsystem::GetAllRegisteredPartitionedComponents() const
```

[Разбор связанной реализации](symbols-0573.md#sym-572114)

<a id="sym-582262"></a>

## UPCGSubsystem::GetAllRegisteredComponents

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 286 · prototype

```
TSet<UPCGComponent * > UPCGSubsystem::GetAllRegisteredComponents() const
```

[Разбор связанной реализации](symbols-0573.md#sym-572117)

<a id="sym-582263"></a>

## UPCGSubsystem::GetAllIntersectingComponents

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 289 · prototype

```
TArray<UPCGComponent * > UPCGSubsystem::GetAllIntersectingComponents(const FBoxCenterAndExtent & InBounds) const
```

[Разбор связанной реализации](symbols-0573.md#sym-572122)

<a id="sym-582264"></a>

## UPCGSubsystem::ForAllIntersectingPartitionedComponents

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 292 · prototype

```
void UPCGSubsystem::ForAllIntersectingPartitionedComponents(const FBoxCenterAndExtent & InBounds,TFunctionRef<void (UPCGComponent *)> InFunc) const
```

[Разбор связанной реализации](symbols-0573.md#sym-572120)

<a id="sym-582265"></a>

## UPCGSubsystem::RefreshRuntimeGenComponent

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 295 · prototype

```
void UPCGSubsystem::RefreshRuntimeGenComponent(UPCGComponent * RuntimeComponent,EPCGChangeType ChangeType=EPCGChangeType::None)
```

[Разбор связанной реализации](symbols-0573.md#sym-572026)

<a id="sym-582266"></a>

## UPCGSubsystem::RefreshAllRuntimeGenComponents

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 298 · prototype

```
void UPCGSubsystem::RefreshAllRuntimeGenComponents(EPCGChangeType ChangeType=EPCGChangeType::None)
```

[Разбор связанной реализации](symbols-0573.md#sym-572028)

<a id="sym-582267"></a>

## UPCGSubsystem::__anondf8bac860102

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 311 · function

```
UPCGSubsystem::__anondf8bac860102(const FPCGGridDescriptor&, const FIntVector&, const FBox&)
```

Лямбда AST · строки 311–311

```
311 Захват лямбды — []
311 Возвращает InvalidPCGTaskId
```

<a id="sym-582268"></a>

## UPCGSubsystem::ForAllOverlappingCells

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 304 · prototype

```
FPCGTaskId UPCGSubsystem::ForAllOverlappingCells(UPCGComponent * InPCGComponent,const FBox & InBounds,const PCGHiGenGrid::FSizeArray & InGridSizes,bool bCanCreateActor,const TArray<FPCGTaskId> & Dependencies,TFunctionRef<FPCGTaskId (APCGPartitionActor *,const FBox &)> InFunc,TFunctionRef<FPCGTaskId (const FPCGGridDescriptor &,const FIntVector &,const FBox &)> InUnloadedFunc=[](const FPCGGridDescriptor &,const FIntVector &,const FBox &){}) const
```

[Разбор связанной реализации](symbols-0573.md#sym-572038)

Комментарий исходника

```
Call InFunc to all partition grid cells matching 'InGridSizes' and overlapping with 'InBounds'. 'InFunc' can schedule work or execute immediately.
'InGridSizes' should be sorted in descending order. If 'bCanCreateActor' is true, it will create the partition actor at that cell if necessary.
```

<a id="sym-582269"></a>

## UPCGSubsystem::CleanupLocalComponentsImmediate

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 314 · prototype

```
void UPCGSubsystem::CleanupLocalComponentsImmediate(UPCGComponent * InOriginalComponent,bool bRemoveComponents)
```

[Разбор связанной реализации](symbols-0573.md#sym-572042)

Комментарий исходника

```
Immediately cleanup the local components associated with an original component.
```

<a id="sym-582270"></a>

## UPCGSubsystem::GetLocalComponent

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 317 · prototype

```
UPCGComponent * UPCGSubsystem::GetLocalComponent(const FPCGGridDescriptor & GridDescriptor,const FIntVector & CellCoords,const UPCGComponent * InOriginalComponent) const
```

[Разбор связанной реализации](symbols-0573.md#sym-572044)

Комментарий исходника

```
Retrieves a local component using grid descriptor and grid coordinates, returns nullptr if no such component is found.
```

<a id="sym-582271"></a>

## UPCGSubsystem::GetRegisteredPCGPartitionActor

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 320 · prototype

```
APCGPartitionActor * UPCGSubsystem::GetRegisteredPCGPartitionActor(const FPCGGridDescriptor & GridDescriptor,const FIntVector & GridCoords) const
```

[Разбор связанной реализации](symbols-0573.md#sym-572045)

Комментарий исходника

```
Retrieves a registered partition actor using grid size and grid coordinates, returns nullptr if no such partition actor is found.
```

<a id="sym-582272"></a>

## UPCGSubsystem::FindOrCreatePCGPartitionActor

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 323 · prototype

```
APCGPartitionActor * UPCGSubsystem::FindOrCreatePCGPartitionActor(const FPCGGridDescriptor & GridDescriptor,const FIntVector & GridCoords,bool bCanCreateActor=true,bool bHideFromOutliner=false) const
```

[Разбор связанной реализации](symbols-0573.md#sym-572046)

Комментарий исходника

```
Creates a new partition actor if one does not already exist with the same grid size, coords, and generation mode.
```

<a id="sym-582273"></a>

## UPCGSubsystem::GetPCGComponentPartitionActorMappings

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 326 · prototype

```
TSet<TObjectPtr<APCGPartitionActor>> UPCGSubsystem::GetPCGComponentPartitionActorMappings(UPCGComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0573.md#sym-572047)

Комментарий исходника

```
Retrieves partition actors for this original component
```

<a id="sym-582274"></a>

## UPCGSubsystem::GetGenSourceManager

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 328 · prototype

```
FPCGGenSourceManager * UPCGSubsystem::GetGenSourceManager() const
```

[Разбор связанной реализации](symbols-0573.md#sym-572048)

<a id="sym-582275"></a>

## UPCGSubsystem::OnViewportResized

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 330 · prototype

```
void UPCGSubsystem::OnViewportResized(FViewport * Viewport,uint32 val)
```

[Разбор связанной реализации](symbols-0573.md#sym-572049)

<a id="sym-582276"></a>

## UPCGSubsystem::ResetCacheStats

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 332 · prototype

```
void UPCGSubsystem::ResetCacheStats()
```

[Разбор связанной реализации](symbols-0573.md#sym-572050)

<a id="sym-582277"></a>

## UPCGSubsystem::LogCacheStats

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 333 · prototype

```
void UPCGSubsystem::LogCacheStats()
```

[Разбор связанной реализации](symbols-0573.md#sym-572051)

<a id="sym-582278"></a>

## UPCGSubsystem::ScheduleRefresh

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 338 · prototype

```
FPCGTaskId UPCGSubsystem::ScheduleRefresh(UPCGComponent * SourceComponent,bool bForceRefresh)
```

[Разбор связанной реализации](symbols-0573.md#sym-572052)

Комментарий исходника

```
Schedule refresh on the current or next frame
```

<a id="sym-582279"></a>

## UPCGSubsystem::DirtyGraph

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 341 · prototype

```
void UPCGSubsystem::DirtyGraph(UPCGComponent * Component,const FBox & InBounds,EPCGComponentDirtyFlag DirtyFlag)
```

[Разбор связанной реализации](symbols-0573.md#sym-572054)

Комментарий исходника

```
Immediately dirties the partition actors in the given bounds
```

<a id="sym-582280"></a>

## UPCGSubsystem::DeleteSerializedPartitionActors

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 344 · prototype

```
void UPCGSubsystem::DeleteSerializedPartitionActors(bool bOnlyDeleteUnused,bool bOnlyChildren=false)
```

[Разбор связанной реализации](symbols-0573.md#sym-572065)

Комментарий исходника

```
Delete serialized partition actors in the level. If 'bOnlyDeleteUnused' is true, only PAs with no graph instances will be deleted.
```

<a id="sym-582281"></a>

## UPCGSubsystem::UpdateTracking

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 347 · prototype

```
void UPCGSubsystem::UpdateTracking(IPCGGraphExecutionSource * InExecutionSource,const TArray<FPCGSelectionKey> * OptionalChangedKeys=nullptr)
```

[Разбор связанной реализации](symbols-0573.md#sym-572098)

Комментарий исходника

```
Update the tracking on a given component.
```

<a id="sym-582282"></a>

## UPCGSubsystem::UpdateComponentTracking

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 350 · function

```
void UPCGSubsystem::UpdateComponentTracking(IPCGGraphExecutionSource * InExecutionSource,bool bShouldDirtyActors,const TArray<FPCGSelectionKey> * OptionalChangedKeys=nullptr)
```

Передаёт управление UpdateTracking с аргументами InExecutionSource, OptionalChangedKeys. Сам вызов записан как отдельная инструкция.

AST · строки 350–350

```
350 Вызывает UpdateTracking(InExecutionSource, OptionalChangedKeys)
```

<a id="sym-582283"></a>

## UPCGSubsystem::PropagateEditingModeToLocalComponents

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 353 · prototype

```
void UPCGSubsystem::PropagateEditingModeToLocalComponents(UPCGComponent * InOriginalComponent,EPCGEditorDirtyMode EditingMode)
```

[Разбор связанной реализации](symbols-0573.md#sym-572071)

Комментарий исходника

```
Propagates transient state change from an original component to the relevant partition actors
```

<a id="sym-582284"></a>

## UPCGSubsystem::ClearPCGLink

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 356 · prototype

```
void UPCGSubsystem::ClearPCGLink(IPCGGraphExecutionSource * InExecutionSource,const FBox & InBounds,const FPCGMoveResourceParams & InParams)
```

[Разбор связанной реализации](symbols-0573.md#sym-572057)

Комментарий исходника

```
Move all resources from sub actors to a new actor
```

<a id="sym-582285"></a>

## UPCGSubsystem::ClearPCGLink

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 360 · prototype

```
void UPCGSubsystem::ClearPCGLink(UPCGComponent * InComponent,const FBox & InBounds,AActor * InNewActor)
```

[Разбор связанной реализации](symbols-0573.md#sym-572056)

Комментарий исходника

```
Move all resources from sub actors to a new actor
```

<a id="sym-582286"></a>

## UPCGSubsystem::ResetPartitionActorsMap

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 363 · prototype

```
void UPCGSubsystem::ResetPartitionActorsMap()
```

[Разбор связанной реализации](symbols-0573.md#sym-572099)

Комментарий исходника

```
If the partition grid size change, call this to empty the Partition actors map
```

<a id="sym-582287"></a>

## UPCGSubsystem::BuildLandscapeCache

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 366 · prototype

```
void UPCGSubsystem::BuildLandscapeCache(bool bQuiet=false,bool bForceBuild=true)
```

[Разбор связанной реализации](symbols-0573.md#sym-572073)

Комментарий исходника

```
Builds the landscape data cache. If force build is true, then it will build the cache even if it is never serialized.
```

<a id="sym-582288"></a>

## UPCGSubsystem::ClearLandscapeCache

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 369 · prototype

```
void UPCGSubsystem::ClearLandscapeCache()
```

[Разбор связанной реализации](symbols-0573.md#sym-572074)

Комментарий исходника

```
Clears the landscape data cache
```

<a id="sym-582289"></a>

## UPCGSubsystem::GenerateAllPCGComponents

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 372 · prototype

```
void UPCGSubsystem::GenerateAllPCGComponents(bool bForce) const
```

[Разбор связанной реализации](symbols-0573.md#sym-572075)

Комментарий исходника

```
Will gather all the components registered, and ask for generate.
```

<a id="sym-582290"></a>

## UPCGSubsystem::CleanupAllPCGComponents

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 375 · prototype

```
void UPCGSubsystem::CleanupAllPCGComponents(bool bPurge) const
```

[Разбор связанной реализации](symbols-0573.md#sym-572077)

Комментарий исходника

```
Will gather all the components registered, and ask for cleanup.
```

<a id="sym-582291"></a>

## UPCGSubsystem::ClearLinkForAllPCGComponents

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 378 · prototype

```
void UPCGSubsystem::ClearLinkForAllPCGComponents(const FPCGMoveResourceParams & InParams) const
```

[Разбор связанной реализации](symbols-0573.md#sym-572079)

Комментарий исходника

```
Will gather all the components registered, and ask for Clear PCG Link
```

<a id="sym-582292"></a>

## UPCGSubsystem::NotifySelectionKeyChanged

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 381 · prototype

```
void UPCGSubsystem::NotifySelectionKeyChanged(const FPCGSelectionKey & InSelectionKey,const UObject * InOriginatingChangeObject,TArrayView<const FBox> InBounds)
```

[Разбор связанной реализации](symbols-0573.md#sym-572080)

Комментарий исходника

```
Notification that a Selection key needs refreshing
```

<a id="sym-582293"></a>

## UPCGSubsystem::NotifyLandscapeEditModeExited

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 385 · function

```
void UPCGSubsystem::NotifyLandscapeEditModeExited()
```

AST · строки 385–385

```
385 Пустое тело функции.
```

<a id="sym-582294"></a>

## UPCGSubsystem::CreateMissingPartitionActors

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 397 · prototype

```
void UPCGSubsystem::CreateMissingPartitionActors()
```

[Разбор связанной реализации](symbols-0573.md#sym-572081)

<a id="sym-582295"></a>

## UPCGSubsystem::OnPreviewPlatformChanged

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 399 · prototype

```
void UPCGSubsystem::OnPreviewPlatformChanged(EShaderPlatform NewShaderPlatform)
```

[Разбор связанной реализации](symbols-0573.md#sym-572083)

<a id="sym-582296"></a>

## UPCGSubsystem::OnPCGGraphCancelled

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 402 · prototype

```
void UPCGSubsystem::OnPCGGraphCancelled(IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0573.md#sym-572094)

<a id="sym-582297"></a>

## UPCGSubsystem::OnPCGGraphStartGenerating

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 403 · prototype

```
void UPCGSubsystem::OnPCGGraphStartGenerating(IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0573.md#sym-572095)

<a id="sym-582298"></a>

## UPCGSubsystem::OnPCGGraphGenerated

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 404 · prototype

```
void UPCGSubsystem::OnPCGGraphGenerated(IPCGGraphExecutionSource * InExecutionSource,TOptional<FBox> OptionalExecutionBounds={})
```

[Разбор связанной реализации](symbols-0573.md#sym-572096)

<a id="sym-582299"></a>

## UPCGSubsystem::OnPCGGraphCleaned

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 405 · prototype

```
void UPCGSubsystem::OnPCGGraphCleaned(IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0573.md#sym-572097)

<a id="sym-582300"></a>

## UPCGSubsystem::CreatePartitionActorsWithinBounds

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 407 · prototype

```
void UPCGSubsystem::CreatePartitionActorsWithinBounds(UPCGComponent * InComponent,const FBox & InBounds,const PCGHiGenGrid::FSizeArray & InGridSizes)
```

[Разбор связанной реализации](symbols-0573.md#sym-572084)

<a id="sym-582301"></a>

## UPCGSubsystem::UpdateMappingPCGComponentPartitionActor

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 408 · prototype

```
void UPCGSubsystem::UpdateMappingPCGComponentPartitionActor(UPCGComponent * InComponent)
```

[Разбор связанной реализации](symbols-0573.md#sym-572086)

<a id="sym-582302"></a>

## UPCGSubsystem::SetChainedDispatchToLocalComponents

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 410 · prototype

```
void UPCGSubsystem::SetChainedDispatchToLocalComponents(bool bInChainedDispatch)
```

[Разбор связанной реализации](symbols-0573.md#sym-572087)

<a id="sym-582303"></a>

## UPCGSubsystem::OnObjectsReplaced

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 412 · prototype

```
void UPCGSubsystem::OnObjectsReplaced(const TMap<UObject *,UObject * > & InOldToNewInstances)
```

[Разбор связанной реализации](symbols-0573.md#sym-572088)

<a id="sym-582304"></a>

## UPCGSubsystem::OnLevelAddedToWorld

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 413 · prototype

```
void UPCGSubsystem::OnLevelAddedToWorld(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0573.md#sym-572089)

<a id="sym-582305"></a>

## UPCGSubsystem::OnLevelRemovedFromWorld

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 414 · prototype

```
void UPCGSubsystem::OnLevelRemovedFromWorld(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0573.md#sym-572090)

<a id="sym-582306"></a>

## UPCGSubsystem::OnLoadedActorRemovedFromLevelPreEvent

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 415 · prototype

```
void UPCGSubsystem::OnLoadedActorRemovedFromLevelPreEvent(const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-0573.md#sym-572091)

<a id="sym-582307"></a>

## UPCGSubsystem::OnLoadedActorRemovedFromLevelPostEvent

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 416 · prototype

```
void UPCGSubsystem::OnLoadedActorRemovedFromLevelPostEvent(const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-0573.md#sym-572092)

<a id="sym-582308"></a>

## UPCGSubsystem::GetPCGWorldActorForPartitionActor

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 421 · prototype

```
APCGWorldActor * UPCGSubsystem::GetPCGWorldActorForPartitionActor(APCGPartitionActor * InActor)
```

[Разбор связанной реализации](symbols-0572.md#sym-571990)

Комментарий исходника

```
When registering PAs, we might not have a PCG World Actor already registered (at runtime). In that case we'll look for a World Actor in the same level.
```

<a id="sym-582309"></a>

## UPCGSubsystem::ExecuteBeginTickActions

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 423 · prototype

```
void UPCGSubsystem::ExecuteBeginTickActions()
```

[Разбор связанной реализации](symbols-0573.md#sym-572100)

<a id="sym-582310"></a>

## UPCGSubsystem::OnGlobalComponentReregisterContextDestroyed

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 425 · prototype

```
void UPCGSubsystem::OnGlobalComponentReregisterContextDestroyed()
```

[Разбор связанной реализации](symbols-0573.md#sym-572101)

<a id="sym-582311"></a>

## UPCGSubsystem::SetDisablePartitionActorCreationForWorld

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 453 · function

```
void UPCGSubsystem::SetDisablePartitionActorCreationForWorld(UWorld * InWorld,bool bDisable)
```

AST · строки 453–463

```
455 Если (bDisable)
457   Вызывает DisablePartitionActorCreationForWorld.Add(InWorld)
459 Иначе
461   Вызывает DisablePartitionActorCreationForWorld.Remove(InWorld)
```

<a id="sym-582312"></a>

## UPCGSubsystem::IsPartitionActorCreationDisabledForWorld

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 465 · function

```
bool UPCGSubsystem::IsPartitionActorCreationDisabledForWorld(UWorld * InWorld)
```

Возвращает результат DisablePartitionActorCreationForWorld.Contains с аргументами InWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–468

```
467 Возвращает DisablePartitionActorCreationForWorld.Contains(InWorld)
```

<a id="sym-582313"></a>

## UPCGSubsystem::CancelGenerationInternal

Plugins/PCG/Source/PCG/Public/Subsystems/PCGSubsystem.h, строка 472 · prototype

```
void UPCGSubsystem::CancelGenerationInternal(IPCGGraphExecutionSource * Source,bool bCleanupUnusedResources)
```

[Разбор связанной реализации](symbols-0573.md#sym-572024)

<a id="sym-582314"></a>

## PCGDeterminismTests::FNativeTestRegistry::Create

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismNativeTests.h, строка 14 · prototype

```
void PCGDeterminismTests::FNativeTestRegistry::Create()
```

[Разбор связанной реализации](symbols-0573.md#sym-572366)

Комментарий исходника

```
Allocates the static class
```

<a id="sym-582315"></a>

## PCGDeterminismTests::FNativeTestRegistry::Destroy

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismNativeTests.h, строка 16 · prototype

```
void PCGDeterminismTests::FNativeTestRegistry::Destroy()
```

[Разбор связанной реализации](symbols-0573.md#sym-572367)

Комментарий исходника

```
Deallocates the static class
```

<a id="sym-582316"></a>

## PCGDeterminismTests::FNativeTestRegistry::RegisterTestFunction

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismNativeTests.h, строка 19 · prototype

```
void PCGDeterminismTests::FNativeTestRegistry::RegisterTestFunction(UClass * SettingsStaticClass,TFunction<bool ()> TestFunction)
```

[Разбор связанной реализации](symbols-0573.md#sym-572368)

Комментарий исходника

```
Registers a test function given the StaticClass of an element's settings
```

<a id="sym-582317"></a>

## PCGDeterminismTests::FNativeTestRegistry::DeregisterTestFunction

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismNativeTests.h, строка 21 · prototype

```
void PCGDeterminismTests::FNativeTestRegistry::DeregisterTestFunction(const UClass * SettingsStaticClass)
```

[Разбор связанной реализации](symbols-0573.md#sym-572369)

Комментарий исходника

```
Deregisters a test function given the StaticClass of an element's settings
```

<a id="sym-582318"></a>

## PCGDeterminismTests::FNativeTestRegistry::GetNativeTestFunction

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismNativeTests.h, строка 23 · prototype

```
TFunction<bool ()> PCGDeterminismTests::FNativeTestRegistry::GetNativeTestFunction(const UPCGSettings * PCGSettings)
```

[Разбор связанной реализации](symbols-0573.md#sym-572370)

Комментарий исходника

```
Gets a native test function, given an element's UPCGSettings
```

<a id="sym-582319"></a>

## PCGDeterminismTests::FNativeTestRegistry::FNativeTestRegistry

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismNativeTests.h, строка 26 · prototype

```
PCGDeterminismTests::FNativeTestRegistry::FNativeTestRegistry()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-582320"></a>

## PCGDeterminismTests::FNativeTestRegistry::FNativeTestRegistry

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismNativeTests.h, строка 27 · prototype

```
PCGDeterminismTests::FNativeTestRegistry::FNativeTestRegistry(const FNativeTestRegistry &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-582321"></a>

## PCGDeterminismTests::FNativeTestRegistry::operator =

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismNativeTests.h, строка 28 · prototype

```
FNativeTestRegistry & PCGDeterminismTests::FNativeTestRegistry::operator =(const FNativeTestRegistry &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-582322"></a>

## PCGDeterminismTests::FNativeTestRegistry::FNativeTestRegistry

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismNativeTests.h, строка 29 · prototype

```
PCGDeterminismTests::FNativeTestRegistry::FNativeTestRegistry(FNativeTestRegistry &&)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-582323"></a>

## PCGDeterminismTests::FNativeTestRegistry::operator =

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismNativeTests.h, строка 30 · prototype

```
FNativeTestRegistry & PCGDeterminismTests::FNativeTestRegistry::operator =(FNativeTestRegistry &&)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-582324"></a>

## UPCGDeterminismTestBlueprintBase::ExecuteTest

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestBlueprintBase.h, строка 21 · prototype

```
UE_API void UPCGDeterminismTestBlueprintBase::ExecuteTest(const UPCGNode * InPCGNode,FDeterminismTestResult & InOutTestResult)
```

Явное объявление · строки 21–21

```
21 Событие UPCGDeterminismTestBlueprintBase::ExecuteTest допускает переопределение в Blueprint. Нативная точка реализации — ExecuteTest_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0573.md#sym-572371)

<a id="sym-582325"></a>

## PCGDeterminismTests::LogInvalidTest

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 109 · prototype

```
bool PCGDeterminismTests::LogInvalidTest(const UPCGNode * InPCGNode,const FName & TestName,FDeterminismTestResult & OutResult)
```

Комментарий исходника

```
A default delegate to report an unset test
```

<a id="sym-582326"></a>

## PCGDeterminismTests::FNodeTestInfo::FNodeTestInfo

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 115 · function

```
PCGDeterminismTests::FNodeTestInfo::FNodeTestInfo(FText Label,TestFunction Delegate,float LabelWidth=140.f)
```

AST · строки 115–119

```
115 Инициализирует — : TestLabel(Label), TestName(Label.ToString()), TestDelegate(Delegate), TestLabelWidth(LabelWidth)
119 Пустое тело функции.
```

<a id="sym-582327"></a>

## PCGDeterminismTests::FNodeAndOptions::FNodeAndOptions

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 129 · function

```
PCGDeterminismTests::FNodeAndOptions::FNodeAndOptions(const UPCGNode * PCGNode,const int32 Seed,bool bMultipleOptionsPerPin)
```

AST · строки 129–132

```
129 Инициализирует — : PCGNode(PCGNode), Seed(Seed), bMultipleOptionsPerPin(bMultipleOptionsPerPin)
132 Пустое тело функции.
```

<a id="sym-582328"></a>

## PCGDeterminismTests::RunDeterminismTest

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 141 · prototype

```
void PCGDeterminismTests::RunDeterminismTest(const UPCGNode * InPCGNode,FDeterminismTestResult & OutResult,const FNodeTestInfo & TestToRun)
```

[Разбор связанной реализации](symbols-0573.md#sym-572373)

Комментарий исходника

```
Validates if a PCGNode is deterministic
```

<a id="sym-582329"></a>

## PCGDeterminismTests::RunDeterminismTest

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 145 · prototype

```
void PCGDeterminismTests::RunDeterminismTest(const UPCGGraph * InPCGGraph,const IPCGGraphExecutionSource * InSource,FDeterminismTestResult & OutResult)
```

[Разбор связанной реализации](symbols-0573.md#sym-572375)

Комментарий исходника

```
Validates if a PCGGraph is deterministic
```

<a id="sym-582330"></a>

## PCGDeterminismTests::RunBasicTestSuite

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 149 · prototype

```
bool PCGDeterminismTests::RunBasicTestSuite(const UPCGNode * InPCGNode,const FName & TestName,FDeterminismTestResult & OutResult)
```

[Разбор связанной реализации](symbols-0573.md#sym-572380)

Комментарий исходника

```
Validates all the generic determinism tests for any given node
```

<a id="sym-582331"></a>

## PCGDeterminismTests::RunOrderIndependenceSuite

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 152 · prototype

```
bool PCGDeterminismTests::RunOrderIndependenceSuite(const UPCGNode * InPCGNode,const FName & TestName,FDeterminismTestResult & OutResult)
```

[Разбор связанной реализации](symbols-0573.md#sym-572381)

Комментарий исходника

```
Validates the various levels of order independence for any given node
```

<a id="sym-582332"></a>

## PCGDeterminismTests::RunBasicSelfTest

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 155 · prototype

```
bool PCGDeterminismTests::RunBasicSelfTest(const FNodeAndOptions & NodeAndOptions)
```

[Разбор связанной реализации](symbols-0573.md#sym-572382)

Комментарий исходника

```
Validates minimal node determinism against the same single test data
```

<a id="sym-582333"></a>

## PCGDeterminismTests::RunBasicCopiedSelfTest

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 157 · prototype

```
bool PCGDeterminismTests::RunBasicCopiedSelfTest(const FNodeAndOptions & NodeAndOptions)
```

[Разбор связанной реализации](symbols-0573.md#sym-572383)

Комментарий исходника

```
Validates minimal node determinism against two identical single test data
```

<a id="sym-582334"></a>

## PCGDeterminismTests::GetHighestDeterminismLevel

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 160 · prototype

```
EDeterminismLevel PCGDeterminismTests::GetHighestDeterminismLevel(const FNodeAndOptions & NodeAndOptions,int32 NumInputsPerPin=Defaults::NumTestInputsPerPin,EDeterminismLevel MaxLevel=EDeterminismLevel::OrderIndependent)
```

[Разбор связанной реализации](symbols-0573.md#sym-572384)

Комментарий исходника

```
Conducts tests on all permutations and determines the highest level of determinism
```

<a id="sym-582335"></a>

## PCGDeterminismTests::GetHighestDeterminismLevelSimpleShuffleInput

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 164 · prototype

```
EDeterminismLevel PCGDeterminismTests::GetHighestDeterminismLevelSimpleShuffleInput(const FNodeAndOptions & NodeAndOptions,int32 NumInputsPerPin=Defaults::NumTestInputsPerPin,EDeterminismLevel MaxLevel=EDeterminismLevel::OrderIndependent)
```

[Разбор связанной реализации](symbols-0573.md#sym-572385)

Комментарий исходника

```
Conducts simplified shuffled input tests and determines the highest level of determinism
```

<a id="sym-582336"></a>

## PCGDeterminismTests::AddRandomizedInputData

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 169 · prototype

```
void PCGDeterminismTests::AddRandomizedInputData(PCGTestsCommon::FTestData & TestData,FPCGDataTypeIdentifier DataType,const FName & PinName=Defaults::TestPinName)
```

[Разбор связанной реализации](symbols-0573.md#sym-572386)

Комментарий исходника

```
Adds input data to test data, based on input pins' allowed types
```

<a id="sym-582337"></a>

## PCGDeterminismTests::AddSinglePointInputData

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 172 · prototype

```
void PCGDeterminismTests::AddSinglePointInputData(FPCGDataCollection & InputData,const FVector & Location,const FName & PinName=Defaults::TestPinName)
```

[Разбор связанной реализации](symbols-0573.md#sym-572387)

Комментарий исходника

```
Helper for adding PointData with a single Point to an InputData
```

<a id="sym-582338"></a>

## PCGDeterminismTests::AddMultiplePointsInputData

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 174 · prototype

```
void PCGDeterminismTests::AddMultiplePointsInputData(FPCGDataCollection & InputData,const TArray<FPCGPoint> & Points,const FName & PinName=Defaults::TestPinName)
```

[Разбор связанной реализации](symbols-0573.md#sym-572388)

Комментарий исходника

```
Helper for adding PointData with multiple Points to an InputData
```

<a id="sym-582339"></a>

## PCGDeterminismTests::AddVolumeInputData

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 176 · prototype

```
void PCGDeterminismTests::AddVolumeInputData(FPCGDataCollection & InputData,const FVector & Location,const FVector & HalfSize,const FVector & VoxelSize,const FName & PinName=Defaults::TestPinName)
```

[Разбор связанной реализации](symbols-0573.md#sym-572389)

Комментарий исходника

```
Helper for adding VolumeData to an InputData
```

<a id="sym-582340"></a>

## PCGDeterminismTests::AddPolyLineInputData

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 178 · prototype

```
void PCGDeterminismTests::AddPolyLineInputData(FPCGDataCollection & InputData,USplineComponent * SplineComponent,const FName & PinName=Defaults::TestPinName)
```

[Разбор связанной реализации](symbols-0573.md#sym-572390)

Комментарий исходника

```
Helper for adding PolyLineData to an InputData
```

<a id="sym-582341"></a>

## PCGDeterminismTests::AddPrimitiveInputData

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 180 · prototype

```
void PCGDeterminismTests::AddPrimitiveInputData(FPCGDataCollection & InputData,UPrimitiveComponent * SplineComponent,const FVector & VoxelSize,const FName & PinName=Defaults::TestPinName)
```

[Разбор связанной реализации](symbols-0573.md#sym-572391)

Комментарий исходника

```
Helper for adding PrimitiveData to an InputData
```

<a id="sym-582342"></a>

## PCGDeterminismTests::AddLandscapeInputData

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 182 · prototype

```
void PCGDeterminismTests::AddLandscapeInputData(FPCGDataCollection & InputData)
```

[Разбор связанной реализации](symbols-0573.md#sym-572392)

Комментарий исходника

```
Helper for adding LandscapeData to an InputData
```

<a id="sym-582343"></a>

## PCGDeterminismTests::AddRandomizedSinglePointInputData

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 185 · prototype

```
void PCGDeterminismTests::AddRandomizedSinglePointInputData(PCGTestsCommon::FTestData & TestData,int32 PointNum=Defaults::NumPointsToGenerate,const FName & PinName=Defaults::TestPinName)
```

[Разбор связанной реализации](symbols-0573.md#sym-572393)

Комментарий исходника

```
Adds randomized PointData with a single Point
```

<a id="sym-582344"></a>

## PCGDeterminismTests::AddRandomizedMultiplePointInputData

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 187 · prototype

```
void PCGDeterminismTests::AddRandomizedMultiplePointInputData(PCGTestsCommon::FTestData & TestData,int32 PointNum=Defaults::NumPointsToGenerate,const FName & PinName=Defaults::TestPinName)
```

[Разбор связанной реализации](symbols-0573.md#sym-572394)

Комментарий исходника

```
Adds randomized PointData with multiple Points
```

<a id="sym-582345"></a>

## PCGDeterminismTests::AddRandomizedVolumeInputData

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 189 · prototype

```
void PCGDeterminismTests::AddRandomizedVolumeInputData(PCGTestsCommon::FTestData & TestData,const FName & PinName=Defaults::TestPinName)
```

[Разбор связанной реализации](symbols-0573.md#sym-572395)

Комментарий исходника

```
Adds randomized Volume Spatial Data
```

<a id="sym-582346"></a>

## PCGDeterminismTests::AddRandomizedSurfaceInputData

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 191 · prototype

```
void PCGDeterminismTests::AddRandomizedSurfaceInputData(PCGTestsCommon::FTestData & TestData,const FName & PinName=Defaults::TestPinName)
```

[Разбор связанной реализации](symbols-0573.md#sym-572396)

Комментарий исходника

```
Adds randomized Surface Spatial Data
```

<a id="sym-582347"></a>

## PCGDeterminismTests::AddRandomizedPolyLineInputData

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 193 · prototype

```
void PCGDeterminismTests::AddRandomizedPolyLineInputData(PCGTestsCommon::FTestData & TestData,int32 PointNum=Defaults::NumPolyLinePointsToGenerate,const FName & PinName=Defaults::TestPinName)
```

[Разбор связанной реализации](symbols-0573.md#sym-572397)

Комментарий исходника

```
Adds randomized PolyLine Spatial Data
```

<a id="sym-582348"></a>

## PCGDeterminismTests::AddRandomizedPrimitiveInputData

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 195 · prototype

```
void PCGDeterminismTests::AddRandomizedPrimitiveInputData(PCGTestsCommon::FTestData & TestData,const FName & PinName=Defaults::TestPinName)
```

[Разбор связанной реализации](symbols-0573.md#sym-572398)

Комментарий исходника

```
Adds randomized Primitive Spatial Data
```

<a id="sym-582349"></a>

## PCGDeterminismTests::AddRandomizedLandscapeInputData

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 197 · prototype

```
void PCGDeterminismTests::AddRandomizedLandscapeInputData(PCGTestsCommon::FTestData & TestData,const FName & PinName=Defaults::TestPinName)
```

[Разбор связанной реализации](symbols-0573.md#sym-572399)

Комментарий исходника

```
Adds randomized Landscape Spatial Data
```

<a id="sym-582350"></a>

## PCGDeterminismTests::DataCollectionsAreIdentical

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 200 · prototype

```
bool PCGDeterminismTests::DataCollectionsAreIdentical(const FPCGDataCollection & FirstCollection,const FPCGDataCollection & SecondCollection)
```

[Разбор связанной реализации](symbols-0573.md#sym-572400)

Комментарий исходника

```
Validates whether two DataCollection objects are exactly identical
```

<a id="sym-582351"></a>

## PCGDeterminismTests::DataCollectionsAreConsistent

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 202 · prototype

```
bool PCGDeterminismTests::DataCollectionsAreConsistent(const FPCGDataCollection & FirstCollection,const FPCGDataCollection & SecondCollection,int32 NumInputs)
```

[Разбор связанной реализации](symbols-0573.md#sym-572401)

Комментарий исходника

```
Validates whether two DataCollection objects have data in order relative to their inputs
```

<a id="sym-582352"></a>

## PCGDeterminismTests::DataCollectionsContainSameData

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 204 · prototype

```
bool PCGDeterminismTests::DataCollectionsContainSameData(const FPCGDataCollection & FirstCollection,const FPCGDataCollection & SecondCollection)
```

[Разбор связанной реализации](symbols-0573.md#sym-572402)

Комментарий исходника

```
Validates whether two DataCollection objects contain all the same data
```

<a id="sym-582353"></a>

## PCGDeterminismTests::DataCollectionsMatch

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 206 · prototype

```
bool PCGDeterminismTests::DataCollectionsMatch(const FPCGDataCollection & FirstCollection,const FPCGDataCollection & SecondCollection,TArray<int32> & OutIndexOffsets)
```

[Разбор связанной реализации](symbols-0573.md#sym-572403)

Комментарий исходника

```
Validates the data collections match and delivers matched indices and offsets
```

<a id="sym-582354"></a>

## PCGDeterminismTests::InternalDataMatches

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 210 · prototype

```
bool PCGDeterminismTests::InternalDataMatches(const UPCGData * FirstData,const UPCGData * SecondData,TArray<int32> & OutIndexOffsets)
```

[Разбор связанной реализации](symbols-0573.md#sym-572404)

Комментарий исходника

```
Validates whether the internal data within the two DataCollection objects are consistent
```

<a id="sym-582355"></a>

## PCGDeterminismTests::SpatialDataIsIdentical

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 213 · prototype

```
bool PCGDeterminismTests::SpatialDataIsIdentical(const UPCGData * FirstData,const UPCGData * SecondData)
```

[Разбор связанной реализации](symbols-0573.md#sym-572405)

Комментарий исходника

```
Validates whether two SpatialData objects are identical
```

<a id="sym-582356"></a>

## PCGDeterminismTests::PointDataIsIdentical

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 215 · prototype

```
bool PCGDeterminismTests::PointDataIsIdentical(const UPCGData * FirstData,const UPCGData * SecondData)
```

[Разбор связанной реализации](symbols-0573.md#sym-572407)

Комментарий исходника

```
Validates whether two PointData objects are identical
```

<a id="sym-582357"></a>

## PCGDeterminismTests::VolumeDataIsIdentical

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 217 · prototype

```
bool PCGDeterminismTests::VolumeDataIsIdentical(const UPCGData * FirstData,const UPCGData * SecondData)
```

[Разбор связанной реализации](symbols-0573.md#sym-572408)

Комментарий исходника

```
Validates whether two VolumeData objects are identical
```

<a id="sym-582358"></a>

## PCGDeterminismTests::SurfaceDataIsIdentical

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 219 · prototype

```
bool PCGDeterminismTests::SurfaceDataIsIdentical(const UPCGData * FirstData,const UPCGData * SecondData)
```

[Разбор связанной реализации](symbols-0573.md#sym-572409)

Комментарий исходника

```
Validates whether two SurfaceData objects are identical
```

<a id="sym-582359"></a>

## PCGDeterminismTests::PolyLineDataIsIdentical

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 221 · prototype

```
bool PCGDeterminismTests::PolyLineDataIsIdentical(const UPCGData * FirstData,const UPCGData * SecondData)
```

[Разбор связанной реализации](symbols-0573.md#sym-572410)

Комментарий исходника

```
Validates whether two PolyLineData objects are identical
```

<a id="sym-582360"></a>

## PCGDeterminismTests::PrimitiveDataIsIdentical

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 223 · prototype

```
bool PCGDeterminismTests::PrimitiveDataIsIdentical(const UPCGData * FirstData,const UPCGData * SecondData)
```

[Разбор связанной реализации](symbols-0573.md#sym-572411)

Комментарий исходника

```
Validates whether two PrimitiveData objects are identical
```

<a id="sym-582361"></a>

## PCGDeterminismTests::SampledSpatialDataIsIdentical

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 225 · prototype

```
bool PCGDeterminismTests::SampledSpatialDataIsIdentical(const UPCGSpatialData * FirstSpatialData,const UPCGSpatialData * SecondSpatialData)
```

[Разбор связанной реализации](symbols-0573.md#sym-572412)

Комментарий исходника

```
Validates whether two SpatialData objects are identical via Point Sampling
```

<a id="sym-582362"></a>

## PCGDeterminismTests::SpatialBasicsAreIdentical

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 227 · prototype

```
bool PCGDeterminismTests::SpatialBasicsAreIdentical(const UPCGData * FirstData,const UPCGData * SecondData)
```

[Разбор связанной реализации](symbols-0573.md#sym-572413)

Комментарий исходника

```
Validates the basics of SpatialData are identical
```

<a id="sym-582363"></a>

## PCGDeterminismTests::SpatialDataIsConsistent

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 230 · prototype

```
bool PCGDeterminismTests::SpatialDataIsConsistent(const UPCGData * FirstData,const UPCGData * SecondData)
```

[Разбор связанной реализации](symbols-0573.md#sym-572414)

Комментарий исходника

```
Validates whether two SpatialData objects are consistent
```

<a id="sym-582364"></a>

## PCGDeterminismTests::PointDataIsConsistent

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 232 · prototype

```
bool PCGDeterminismTests::PointDataIsConsistent(const UPCGData * FirstData,const UPCGData * SecondData)
```

[Разбор связанной реализации](symbols-0573.md#sym-572415)

Комментарий исходника

```
Validates whether two PointData objects are consistent
```

<a id="sym-582365"></a>

## PCGDeterminismTests::SpatialDataIsOrthogonal

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 235 · prototype

```
bool PCGDeterminismTests::SpatialDataIsOrthogonal(const UPCGData * FirstData,const UPCGData * SecondData)
```

[Разбор связанной реализации](symbols-0573.md#sym-572416)

Комментарий исходника

```
Validates whether two SpatialData objects contain the same spatial data
```

<a id="sym-582366"></a>

## PCGDeterminismTests::PointDataIsOrthogonal

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 237 · prototype

```
bool PCGDeterminismTests::PointDataIsOrthogonal(const UPCGData * FirstData,const UPCGData * SecondData)
```

[Разбор связанной реализации](symbols-0573.md#sym-572417)

Комментарий исходника

```
Validates whether two PointData objects contain the same points
```

<a id="sym-582367"></a>

## PCGDeterminismTests::ParamDataIsIdentical

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 240 · prototype

```
bool PCGDeterminismTests::ParamDataIsIdentical(const UPCGData * FirstData,const UPCGData * SecondData)
```

[Разбор связанной реализации](symbols-0573.md#sym-572418)

Комментарий исходника

```
Validates whether two ParamData objects are identical
```

<a id="sym-582368"></a>

## PCGDeterminismTests::MetadataIsIdentical

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 243 · prototype

```
bool PCGDeterminismTests::MetadataIsIdentical(const UPCGMetadata * FirstMetadata,const UPCGMetadata * SecondMetadata)
```

[Разбор связанной реализации](symbols-0573.md#sym-572419)

Комментарий исходника

```
Validates whether two Metadata objects are identical
```

<a id="sym-582369"></a>

## PCGDeterminismTests::ComparisonIsUnimplemented

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 246 · prototype

```
bool PCGDeterminismTests::ComparisonIsUnimplemented(const UPCGData * FirstData,const UPCGData * SecondData)
```

[Разбор связанной реализации](symbols-0573.md#sym-572420)

Комментарий исходника

```
A catch function for unimplemented comparisons
```

<a id="sym-582370"></a>

## PCGDeterminismTests::UpdateTestResultForOverPermutationLimitError

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 248 · prototype

```
void PCGDeterminismTests::UpdateTestResultForOverPermutationLimitError(FDeterminismTestResult & OutResult)
```

[Разбор связанной реализации](symbols-0573.md#sym-572421)

Комментарий исходника

```
Updates the test result output to reflect that the permutation limit has been exceeded
```

<a id="sym-582371"></a>

## PCGDeterminismTests::DataTypeIsComparable

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 251 · prototype

```
bool PCGDeterminismTests::DataTypeIsComparable(FPCGDataTypeIdentifier DataType)
```

[Разбор связанной реализации](symbols-0573.md#sym-572423)

Комментарий исходника

```
Determines if a PCG DataType is a type that should be compared
```

<a id="sym-582372"></a>

## PCGDeterminismTests::DataIsComparable

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 253 · prototype

```
bool PCGDeterminismTests::DataIsComparable(const UPCGData * Data)
```

[Разбор связанной реализации](symbols-0573.md#sym-572424)

Комментарий исходника

```
Validates PCGData and if its DataType is comparable
```

<a id="sym-582373"></a>

## PCGDeterminismTests::DataCanBeShuffled

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 255 · prototype

```
bool PCGDeterminismTests::DataCanBeShuffled(const UPCGData * Data)
```

[Разбор связанной реализации](symbols-0573.md#sym-572425)

Комментарий исходника

```
Validates that the data contains a shuffle-able array of data
```

<a id="sym-582374"></a>

## PCGDeterminismTests::ShuffleInputOrder

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 258 · prototype

```
void PCGDeterminismTests::ShuffleInputOrder(PCGTestsCommon::FTestData & TestData)
```

[Разбор связанной реализации](symbols-0573.md#sym-572426)

Комментарий исходника

```
Randomizes the order of InputData collections
```

<a id="sym-582375"></a>

## PCGDeterminismTests::ShuffleOutputOrder

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 260 · prototype

```
void PCGDeterminismTests::ShuffleOutputOrder(PCGTestsCommon::FTestData & TestData)
```

[Разбор связанной реализации](symbols-0573.md#sym-572427)

Комментарий исходника

```
Randomizes the order of OutputData collections
```

<a id="sym-582376"></a>

## PCGDeterminismTests::ShuffleAllInternalData

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 262 · prototype

```
void PCGDeterminismTests::ShuffleAllInternalData(PCGTestsCommon::FTestData & TestData)
```

[Разбор связанной реализации](symbols-0573.md#sym-572428)

Комментарий исходника

```
Randomizes the order of all internal data
```

<a id="sym-582377"></a>

## PCGDeterminismTests::ShiftInputOrder

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 264 · prototype

```
void PCGDeterminismTests::ShiftInputOrder(PCGTestsCommon::FTestData & TestData,int32 NumShifts=1)
```

[Разбор связанной реализации](symbols-0573.md#sym-572429)

Комментарий исходника

```
Shifts the order of InputData collections
```

<a id="sym-582378"></a>

## PCGDeterminismTests::FilterTestableDataTypes

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 267 · prototype

```
TArray<FPCGDataTypeIdentifier> PCGDeterminismTests::FilterTestableDataTypes(FPCGDataTypeIdentifier AllowedDataTypes,int32 NumMultipleInputs=1)
```

[Разбор связанной реализации](symbols-0573.md#sym-572430)

Комментарий исходника

```
Gets an array of the union between an InputPin's allowed types and testable types
```

<a id="sym-582379"></a>

## PCGDeterminismTests::RetrieveBaseOptionsPerPin

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 269 · prototype

```
void PCGDeterminismTests::RetrieveBaseOptionsPerPin(TArray<TArray<FPCGDataTypeIdentifier>> & InBaseOptionsArray,const TArray<TObjectPtr<UPCGPin>> & InputPins,FPCGDataTypeIdentifier & OutDataTypesTested,int32 NumMultipleInputs=1)
```

[Разбор связанной реализации](symbols-0573.md#sym-572431)

Комментарий исходника

```
Given input pins, updates an array with a permutation base of options
```

<a id="sym-582380"></a>

## PCGDeterminismTests::GetNumPermutations

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 274 · prototype

```
int32 PCGDeterminismTests::GetNumPermutations(const TArray<TArray<FPCGDataTypeIdentifier>> & BaseOptionsArray)
```

[Разбор связанной реализации](symbols-0573.md#sym-572432)

Комментарий исходника

```
Gets the number of permutations from a base set of options
```

<a id="sym-582381"></a>

## PCGDeterminismTests::GetPermutation

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 276 · prototype

```
FPCGDataTypeIdentifier PCGDeterminismTests::GetPermutation(int32 PermutationIteration,int32 PinIndex,const TArray<TArray<FPCGDataTypeIdentifier>> & BaseOptionsPerPin)
```

[Разбор связанной реализации](symbols-0573.md#sym-572433)

Комментарий исходника

```
Gets the index of a pin's permutation based on the permutation iteration
```

<a id="sym-582382"></a>

## PCGDeterminismTests::UpdateTestResults

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 279 · prototype

```
void PCGDeterminismTests::UpdateTestResults(FName TestName,FDeterminismTestResult & OutResult,EDeterminismLevel DeterminismLevel)
```

[Разбор связанной реализации](symbols-0573.md#sym-572434)

Комментарий исходника

```
Helper to update a tests' outgoing results
```

<a id="sym-582383"></a>

## PCGDeterminismTests::GetDataCompareFunction

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 282 · prototype

```
TFunction<bool (const UPCGData *,const UPCGData *)> PCGDeterminismTests::GetDataCompareFunction(FPCGDataTypeIdentifier DataType,EDeterminismLevel DeterminismLevel)
```

[Разбор связанной реализации](symbols-0573.md#sym-572435)

Комментарий исходника

```
Gets a comparison function to compare two data objects
```

<a id="sym-582384"></a>

## PCGDeterminismTests::GetDataCollectionCompareFunction

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 284 · prototype

```
TFunction<bool (const UPCGData *,const UPCGData *)> PCGDeterminismTests::GetDataCollectionCompareFunction(FPCGDataTypeIdentifier DataType)
```

[Разбор связанной реализации](symbols-0573.md#sym-572436)

Комментарий исходника

```
Gets a comparison function to compare two data collection entry basics
```

<a id="sym-582385"></a>

## PCGDeterminismTests::ExecuteWithTestData

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 287 · prototype

```
void PCGDeterminismTests::ExecuteWithTestData(PCGTestsCommon::FTestData & TestData,const UPCGNode * PCGNode)
```

[Разбор связанной реализации](symbols-0573.md#sym-572437)

Комментарий исходника

```
Executes the element with given test data
```

<a id="sym-582386"></a>

## PCGDeterminismTests::ExecuteWithSameTestData

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 289 · prototype

```
void PCGDeterminismTests::ExecuteWithSameTestData(const PCGTestsCommon::FTestData & TestData,const UPCGNode * PCGNode,FPCGDataCollection & OutFirstOutputData,FPCGDataCollection & OutSecondOutputData)
```

[Разбор связанной реализации](symbols-0573.md#sym-572438)

Комментарий исходника

```
Executes the element with given test data against itself
```

<a id="sym-582387"></a>

## PCGDeterminismTests::ExecuteWithSameTestDataSameElement

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 291 · prototype

```
void PCGDeterminismTests::ExecuteWithSameTestDataSameElement(const PCGTestsCommon::FTestData & TestData,const UPCGNode * PCGNode,FPCGDataCollection & OutFirstOutputData,FPCGDataCollection & OutSecondOutputData)
```

[Разбор связанной реализации](symbols-0573.md#sym-572439)

Комментарий исходника

```
Executes the element with given test data against itself, with the same element
```

<a id="sym-582388"></a>

## PCGDeterminismTests::ExecutionIsDeterministic

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 293 · prototype

```
bool PCGDeterminismTests::ExecutionIsDeterministic(PCGTestsCommon::FTestData & FirstTestData,PCGTestsCommon::FTestData & SecondTestData,const UPCGNode * PCGNode=nullptr)
```

[Разбор связанной реализации](symbols-0573.md#sym-572440)

Комментарий исходника

```
Execute the elements for each valid input and compare if all the outputs are at least orthogonally deterministic
```

<a id="sym-582389"></a>

## PCGDeterminismTests::ExecutionIsConcretelyDeterministic

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 295 · prototype

```
bool PCGDeterminismTests::ExecutionIsConcretelyDeterministic(PCGTestsCommon::FTestData & FirstTestData,PCGTestsCommon::FTestData & SecondTestData,const UPCGNode * PCGNode=nullptr)
```

[Разбор связанной реализации](symbols-0573.md#sym-572441)

Комментарий исходника

```
Execute the elements for each valid input, convert output to points, and compare if all the outputs are at least orthogonally deterministic
```

<a id="sym-582390"></a>

## PCGDeterminismTests::ExecutionIsDeterministicSameData

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 297 · prototype

```
bool PCGDeterminismTests::ExecutionIsDeterministicSameData(const PCGTestsCommon::FTestData & TestData,const UPCGNode * PCGNode=nullptr)
```

[Разбор связанной реализации](symbols-0573.md#sym-572442)

Комментарий исходника

```
Execute the same element twice compare if all the outputs are at least orthogonally deterministic
```

<a id="sym-582391"></a>

## PCGDeterminismTests::BothDataCastsToDataType

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 301 · function

```
bool PCGDeterminismTests::BothDataCastsToDataType(const UPCGData * FirstData,const UPCGData * SecondData)
```

AST · строки 301–306

```
303 Вызывает check(FirstData && SecondData)
305 Возвращает Cast<const DataType>(FirstData) != nullptr && Cast<const DataType>(SecondData) != nullptr
```

<a id="sym-582392"></a>

## PCGDeterminismTests::MetadataAttributesAreEqual

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDeterminismTestsCommon.h, строка 309 · function

```
bool PCGDeterminismTests::MetadataAttributesAreEqual(const FPCGMetadataAttributeBase * FirstAttributeBase,const FPCGMetadataAttributeBase * SecondAttributeBase,PCGMetadataValueKey ValueKey)
```

AST · строки 309–327

```
311 Вызывает check(FirstAttributeBase && SecondAttributeBase)
313 Если (std::is_same_v<FTransform, MetadataAttributeType>)
315   Объявляет — const FTransform FirstTypedAttribute = static_cast<const FPCGMetadataAttribute<FTransform>*>(FirstAttributeBase)->GetValue(ValueKey);
316   Объявляет — const FTransform SecondTypedAttribute = static_cast<const FPCGMetadataAttribute<FTransform>*>(SecondAttributeBase)->GetValue(ValueKey);
318   Возвращает FirstTypedAttribute.Equals(SecondTypedAttribute)
320 Иначе
322   Объявляет — const MetadataAttributeType FirstTypedAttribute = static_cast<const FPCGMetadataAttribute<MetadataAttributeType>*>(FirstAttributeBase)->GetValue(ValueKey);
323   Объявляет — const MetadataAttributeType SecondTypedAttribute = static_cast<const FPCGMetadataAttribute<MetadataAttributeType>*>(SecondAttributeBase)->GetValue(ValueKey);
325   Возвращает (FirstTypedAttribute == SecondTypedAttribute)
```

<a id="sym-582393"></a>

## PCGDeterminismTests::DifferenceElement::RunTestSuite

Plugins/PCG/Source/PCG/Public/Tests/Determinism/PCGDifferenceDeterminismTest.h, строка 11 · prototype

```
bool PCGDeterminismTests::DifferenceElement::RunTestSuite()
```

[Разбор связанной реализации](symbols-0573.md#sym-572450)

<a id="sym-582394"></a>

## PCGTestsCommon::InitializeTestContext

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 40 · prototype

```
TUniquePtr<FPCGContext> PCGTestsCommon::InitializeTestContext(IPCGElement * InElement,const FPCGDataCollection & InputData,UPCGComponent * InSourceComponent,const UPCGNode * InNode)
```

[Разбор связанной реализации](symbols-0573.md#sym-572976)

Комментарий исходника

```
If you are using a FTestData, you can use FTestData::InitializeTestContext. Initialize a context and set the number of tasks available to 1.
```

<a id="sym-582395"></a>

## PCGTestsCommon::FTestData::FTestData

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 44 · prototype

```
UE_API PCGTestsCommon::FTestData::FTestData(int32 Seed=42,UPCGSettings * DefaultSettings=nullptr,TSubclassOf<AActor> ActorClass=AActor::StaticClass ())
```

[Разбор связанной реализации](symbols-0573.md#sym-572973)

<a id="sym-582396"></a>

## PCGTestsCommon::FTestData::~FTestData

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 45 · prototype

```
UE_API PCGTestsCommon::FTestData::~FTestData()
```

[Разбор связанной реализации](symbols-0573.md#sym-572974)

<a id="sym-582397"></a>

## PCGTestsCommon::FTestData::Reset

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 47 · prototype

```
UE_API void PCGTestsCommon::FTestData::Reset(UPCGSettings * InSettings=nullptr)
```

[Разбор связанной реализации](symbols-0573.md#sym-572975)

<a id="sym-582398"></a>

## PCGTestsCommon::FTestData::InitializeTestContext

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 50 · prototype

```
UE_API TUniquePtr<FPCGContext> PCGTestsCommon::FTestData::InitializeTestContext(const UPCGNode * InNode=nullptr) const
```

[Разбор связанной реализации](symbols-0573.md#sym-572977)

Комментарий исходника

```
Initialize a context and set the number of tasks available to 1.
```

<a id="sym-582399"></a>

## PCGTestsCommon::FTestData::SetCurrentGenerationTask

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 52 · prototype

```
UE_API void PCGTestsCommon::FTestData::SetCurrentGenerationTask(FPCGTaskId InTaskId)
```

[Разбор связанной реализации](symbols-0573.md#sym-572978)

<a id="sym-582400"></a>

## PCGTestsCommon::CreateFlatLandscape

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 65 · prototype

```
ALandscape * PCGTestsCommon::CreateFlatLandscape(UWorld * World,const FTransform & Transform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0573.md#sym-572970)

Комментарий исходника

```
Spawn a small flat landscape (Z=0 everywhere) in the given world.
```

<a id="sym-582401"></a>

## PCGTestsCommon::CreatePerlinLandscape

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 68 · prototype

```
ALandscape * PCGTestsCommon::CreatePerlinLandscape(UWorld * World,const FTransform & Transform=FTransform::Identity,int32 Seed=0)
```

[Разбор связанной реализации](symbols-0573.md#sym-572971)

Комментарий исходника

```
Spawn a landscape with layered Perlin noise (hills, medium detail, small bumps). Deterministic for a given Seed.
```

<a id="sym-582402"></a>

## PCGTestsCommon::AddCreatePointsNode

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 71 · prototype

```
UPCGNode * PCGTestsCommon::AddCreatePointsNode(UPCGGraph * Graph,TArrayView<const FTransform> Transforms)
```

[Разбор связанной реализации](symbols-0573.md#sym-572972)

Комментарий исходника

```
Add a CreatePoints node to a graph with the given transforms (world space).
```

<a id="sym-582403"></a>

## PCGTestsCommon::AddCreateAttributeSetNode

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 75 · function

```
UPCGNode * PCGTestsCommon::AddCreateAttributeSetNode(UPCGGraph * Graph,FName AttributeName,const T & Value)
```

AST · строки 75–98

```
77 Объявляет — UPCGCreateAttributeSetSettings* Settings = nullptr;
78 Объявляет — UPCGNode* Node = Graph->AddNodeOfType<UPCGCreateAttributeSetSettings>(Settings);
79 Вызывает Settings->OutputTarget.SetAttributeName(AttributeName)
81 Объявляет — FPCGMetadataTypesConstantStruct& Attr = Settings->AttributeTypes;
82 Если (std::is_same_v<T, bool>)
82   Записывает в Attr.Type значение EPCGMetadataTypes::Boolean
82   Записывает в Attr.BoolValue значение Value
83 Иначе
83   Если (std::is_same_v<T, int32>)
83     Записывает в Attr.Type значение EPCGMetadataTypes::Integer32
83     Записывает в Attr.Int32Value значение Value
84   Иначе
84     Если (std::is_same_v<T, int64>)
84       Записывает в Attr.Type значение EPCGMetadataTypes::Integer64
84       Записывает в Attr.IntValue значение Value
85     Иначе
85       Если (std::is_same_v<T, float>)
85         Записывает в Attr.Type значение EPCGMetadataTypes::Float
85         Записывает в Attr.FloatValue значение Value
86       Иначе
86         Если (std::is_same_v<T, double>)
86           Записывает в Attr.Type значение EPCGMetadataTypes::Double
86           Записывает в Attr.DoubleValue значение Value
87         Иначе
87           Если (std::is_same_v<T, FVector2D>)
87             Записывает в Attr.Type значение EPCGMetadataTypes::Vector2
87             Записывает в Attr.Vector2Value значение Value
88           Иначе
88             Если (std::is_same_v<T, FVector>)
88               Записывает в Attr.Type значение EPCGMetadataTypes::Vector
88               Записывает в Attr.VectorValue значение Value
89             Иначе
89               Если (std::is_same_v<T, FVector4>)
89                 Записывает в Attr.Type значение EPCGMetadataTypes::Vector4
89                 Записывает в Attr.Vector4Value значение Value
90               Иначе
90                 Если (std::is_same_v<T, FQuat>)
90                   Записывает в Attr.Type значение EPCGMetadataTypes::Quaternion
90                   Записывает в Attr.QuatValue значение Value
91                 Иначе
91                   Если (std::is_same_v<T, FRotator>)
91                     Записывает в Attr.Type значение EPCGMetadataTypes::Rotator
91                     Записывает в Attr.RotatorValue значение Value
92                   Иначе
92                     Если (std::is_same_v<T, FTransform>)
92                       Записывает в Attr.Type значение EPCGMetadataTypes::Transform
92                       Записывает в Attr.TransformValue значение Value
93                     Иначе
93                       Если (std::is_same_v<T, FString>)
93                         Записывает в Attr.Type значение EPCGMetadataTypes::String
93                         Записывает в Attr.StringValue значение Value
94                       Иначе
94                         Если (std::is_same_v<T, FName>)
94                           Записывает в Attr.Type значение EPCGMetadataTypes::Name
94                           Записывает в Attr.NameValue значение Value
95                         Иначе
95                           Операция — static_assert(sizeof(T) == 0, "Unsupported type for AddCreateAttributeSetNode");
97 Возвращает Node
```

<a id="sym-582404"></a>

## PCGTestsCommon::CreateTemporaryActor

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 101 · prototype

```
AActor * PCGTestsCommon::CreateTemporaryActor()
```

[Разбор связанной реализации](symbols-0573.md#sym-572979)

<a id="sym-582405"></a>

## PCGTestsCommon::CreateEmptyParamData

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 102 · prototype

```
UPCGParamData * PCGTestsCommon::CreateEmptyParamData()
```

[Разбор связанной реализации](symbols-0573.md#sym-572984)

<a id="sym-582406"></a>

## PCGTestsCommon::CreateEmptyBasePointData

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 104 · prototype

```
UPCGBasePointData * PCGTestsCommon::CreateEmptyBasePointData()
```

[Разбор связанной реализации](symbols-0573.md#sym-572985)

<a id="sym-582407"></a>

## PCGTestsCommon::CreateEmptyPointData

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 108 · function

```
PointDataType * PCGTestsCommon::CreateEmptyPointData()
```

AST · строки 108–111

```
110 Возвращает NewObject<PointDataType>()
```

<a id="sym-582408"></a>

## PCGTestsCommon::CreateBasePointData

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 113 · prototype

```
UPCGBasePointData * PCGTestsCommon::CreateBasePointData()
```

[Разбор связанной реализации](symbols-0573.md#sym-572986)

<a id="sym-582409"></a>

## PCGTestsCommon::CreatePointData

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 116 · function

```
PointDataType * PCGTestsCommon::CreatePointData()
```

AST · строки 116–125

```
118 Объявляет — PointDataType* SinglePointData = CreateEmptyPointData<PointDataType>();
120 Вызывает check(SinglePointData)
122 Вызывает SinglePointData->SetNumPoints(1)
124 Возвращает SinglePointData
```

<a id="sym-582410"></a>

## PCGTestsCommon::CreateBasePointData

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 127 · prototype

```
UPCGBasePointData * PCGTestsCommon::CreateBasePointData(const FVector & InLocation)
```

[Разбор связанной реализации](symbols-0573.md#sym-572987)

<a id="sym-582411"></a>

## PCGTestsCommon::CreatePointData

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 130 · function

```
PointDataType * PCGTestsCommon::CreatePointData(const FVector & InLocation)
```

AST · строки 130–142

```
132 Объявляет — PointDataType* SinglePointData = CreatePointData<PointDataType>();
134 Вызывает check(SinglePointData)
135 Вызывает check(SinglePointData->GetNumPoints() == 1)
137 Объявляет — TPCGValueRange<FTransform> TransformRange = SinglePointData->GetTransformValueRange();
139 Вызывает TransformRange[0].SetLocation(InLocation)
141 Возвращает SinglePointData
```

<a id="sym-582412"></a>

## PCGTestsCommon::CreateRandomBasePointData

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 144 · prototype

```
UPCGBasePointData * PCGTestsCommon::CreateRandomBasePointData(int32 PointCount,int32 Seed,bool bRandomDensity=false)
```

[Разбор связанной реализации](symbols-0573.md#sym-572988)

<a id="sym-582413"></a>

## PCGTestsCommon::CreateRandomPointData

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 148 · function

```
PointDataType * PCGTestsCommon::CreateRandomPointData(int32 PointCount,int32 Seed,bool bRandomDensity=false)
```

AST · строки 148–173

```
150 Объявляет — TObjectPtr<PointDataType> PointData = PCGTestsCommon::CreateEmptyPointData<PointDataType>();
152 Вызывает PointData->SetNumPoints(PointCount)
154 Объявляет — TPCGValueRange<FTransform> TransformRange = PointData->GetTransformValueRange();
155 Объявляет — TPCGValueRange<int32> SeedRange = PointData->GetSeedValueRange();
156 Объявляет — TPCGValueRange<float> DensityRange = PointData->GetDensityValueRange();
157 Объявляет — TPCGValueRange<FVector4> ColorRange = PointData->GetColorValueRange();
159 Объявляет — FRandomStream RandomSource(Seed);
160 Цикл — for (int I = 0; I < PointCount; ++I)
162   Объявляет — FQuat Rotation(FRotator(RandomSource.FRandRange(0.f, 360.f)).Quaternion());
163   Объявляет — FVector Scale(RandomSource.VRand());
164   Объявляет — FVector Location(RandomSource.VRand());
166   Записывает в TransformRange[I] значение FTransform(Rotation, Location, Scale)
167   Записывает в SeedRange[I] значение I
168   Записывает в DensityRange[I] значение bRandomDensity ? RandomSource.GetFraction() : 1.0f
169   Записывает в ColorRange[I] значение RandomSource.VRand()
172 Возвращает PointData
```

<a id="sym-582414"></a>

## PCGTestsCommon::CreatePolyLineData

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 175 · prototype

```
UPCGPolyLineData * PCGTestsCommon::CreatePolyLineData()
```

[Разбор связанной реализации](symbols-0573.md#sym-572980)

<a id="sym-582415"></a>

## PCGTestsCommon::CreateSurfaceData

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 176 · prototype

```
UPCGSurfaceData * PCGTestsCommon::CreateSurfaceData()
```

[Разбор связанной реализации](symbols-0573.md#sym-572981)

<a id="sym-582416"></a>

## PCGTestsCommon::CreateVolumeData

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 177 · prototype

```
UPCGVolumeData * PCGTestsCommon::CreateVolumeData(const FBox & InBounds=FBox::BuildAABB (FVector::ZeroVector,FVector::OneVector * 100))
```

[Разбор связанной реализации](symbols-0573.md#sym-572982)

<a id="sym-582417"></a>

## PCGTestsCommon::CreatePrimitiveData

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 178 · prototype

```
UPCGPrimitiveData * PCGTestsCommon::CreatePrimitiveData()
```

[Разбор связанной реализации](symbols-0573.md#sym-572983)

<a id="sym-582418"></a>

## PCGTestsCommon::GenerateAllowedData

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 180 · prototype

```
TArray<FPCGDataCollection> PCGTestsCommon::GenerateAllowedData(const FPCGPinProperties & PinProperties)
```

[Разбор связанной реализации](symbols-0573.md#sym-572989)

<a id="sym-582419"></a>

## PCGTestsCommon::PointsAreIdentical

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 183 · prototype

```
bool PCGTestsCommon::PointsAreIdentical(const FPCGPoint & FirstPoint,const FPCGPoint & SecondPoint)
```

[Разбор связанной реализации](symbols-0573.md#sym-572996)

Комментарий исходника

```
Validates that two Spatial Points are identical
```

<a id="sym-582420"></a>

## PCGTestsCommon::ValidateSingleTaggedData

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 191 · prototype

```
bool PCGTestsCommon::ValidateSingleTaggedData(FAutomationTestBase * Test,const FPCGDataCollection & DataCollection,TFunctionRef<bool (const FPCGTaggedData &)> Validator)
```

[Разбор связанной реализации](symbols-0573.md#sym-572997)

Комментарий исходника

```
Verifies DataCollection contains exactly one item, then calls Validator on it.
Returns false (with a logged failure) if the count check fails, otherwise returns
whatever Validator returns.
```

<a id="sym-582421"></a>

## PCGTestsCommon::CompareDataCollections

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 200 · prototype

```
bool PCGTestsCommon::CompareDataCollections(FAutomationTestBase * Test,const FPCGDataCollection & Expected,const FPCGDataCollection & Actual,FTaggedDataComparator InComparator)
```

[Разбор связанной реализации](symbols-0574.md#sym-573001)

Комментарий исходника

```
Compare two data collections structurally (same tagged data count, matching data types per entry),
then delegate per-entry content comparison to InComparator.
```

<a id="sym-582422"></a>

## PCGTestsCommon::ComparePointDataCollections

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 203 · prototype

```
bool PCGTestsCommon::ComparePointDataCollections(FAutomationTestBase * Test,const FPCGDataCollection & Expected,const FPCGDataCollection & Actual)
```

[Разбор связанной реализации](symbols-0574.md#sym-573002)

Комментарий исходника

```
Convenience overload: compares data collections assuming all entries are point data.
```

<a id="sym-582423"></a>

## PCGTestsCommon::CompareBasePointData

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 206 · prototype

```
bool PCGTestsCommon::CompareBasePointData(FAutomationTestBase * Test,const UPCGBasePointData * Expected,const UPCGBasePointData * Actual)
```

[Разбор связанной реализации](symbols-0573.md#sym-573000)

Комментарий исходника

```
Compare two UPCGBasePointData objects: native point properties and metadata attributes.
```

<a id="sym-582424"></a>

## PCGTestsCommon::CompareMetadata

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 209 · prototype

```
bool PCGTestsCommon::CompareMetadata(FAutomationTestBase * Test,const UPCGMetadata * Expected,const UPCGMetadata * Actual,int32 NumEntries)
```

[Разбор связанной реализации](symbols-0573.md#sym-572998)

Комментарий исходника

```
Compare metadata attributes. Checks attribute names, types, and per-entry values.
```

<a id="sym-582425"></a>

## PCGTestsCommon::GenerateSettings

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 214 · function

```
SettingsType * PCGTestsCommon::GenerateSettings(FTestData & TestData,TFunction<void (FTestData &)> ExtraSettingsDelegate=nullptr)
```

AST · строки 214–231

```
216 Объявляет — SettingsType* TypedSettings = NewObject<SettingsType>();
217 Вызывает check(TypedSettings)
219 Записывает в TestData.Settings значение TypedSettings
220 Записывает в TestData.Settings->Seed значение TestData.Seed
222 Записывает в TestData.InputData.TaggedData.Emplace_GetRef().Data значение TestData.Settings
223 Записывает в TestData.InputData.TaggedData.Last().Pin значение FName(TEXT("Settings"))
225 Если (ExtraSettingsDelegate)
227   Вызывает ExtraSettingsDelegate(TestData)
230 Возвращает TypedSettings
```

<a id="sym-582426"></a>

## PCGTestsCommon::GenerateRandomValue

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 238 · function

```
T PCGTestsCommon::GenerateRandomValue(FRandomStream & RandomStream)
```

AST · строки 238–248

```
240 Если (std::is_same_v<bool, T>)
242   Возвращает RandomStream.FRand() > 0.5
244 Иначе
246   Возвращает T(RandomStream.FRandRange(-50.0, 50.0))
```

<a id="sym-582427"></a>

## PCGTestsCommon::GenerateRandomValue

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 252 · function

```
T PCGTestsCommon::GenerateRandomValue(FRandomStream & RandomStream)
```

AST · строки 252–255

```
254 Возвращает T(RandomStream.VRand())
```

<a id="sym-582428"></a>

## PCGTestsCommon::GenerateRandomValue

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 259 · function

```
T PCGTestsCommon::GenerateRandomValue(FRandomStream & RandomStream)
```

AST · строки 259–262

```
261 Возвращает T::MakeFromEuler(RandomStream.VRand() * 360.0)
```

<a id="sym-582429"></a>

## PCGTestsCommon::GenerateRandomValue

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 266 · function

```
T PCGTestsCommon::GenerateRandomValue(FRandomStream & RandomStream)
```

AST · строки 266–284

```
268 Объявляет — static constexpr const TCHAR* Dictionary[] = { TEXT("Foo"), TEXT("Bar"), TEXT("PCG"), TEXT("YOLO"), TEXT("Bla") };
269 Объявляет — constexpr int32 NumWords = static_cast<int32>(sizeof(Dictionary) / sizeof(const TCHAR*));
270 Объявляет — constexpr int32 MaxNumWords = 5;
271 Объявляет — TStringBuilder<32> Builder;
273 Цикл — for (uint32 i = 0; i < (RandomStream.GetUnsignedInt() % (MaxNumWords - 1) + 1); ++i)
275   Если (i != 0)
277     Обновляет Builder операцией += с TEXT("_")
280   Обновляет Builder операцией += с Dictionary[RandomStream.GetUnsignedInt() % NumWords]
283 Возвращает Builder.ToString()
```

<a id="sym-582430"></a>

## PCGTestsCommon::GenerateRandomValue

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 288 · function

```
T PCGTestsCommon::GenerateRandomValue(FRandomStream & RandomStream)
```

AST · строки 288–298

```
290 Объявляет — static const FSoftObjectPath Dictionary[] = { FSoftObjectPath(TEXT("/PCG/DebugObjects/PCG_Cube.PCG_Cube")), FSoftObjectPath(TEXT("Material'/PCG/DebugObjects/PCG_DebugMaterial.PCG_DebugMaterial'")) };
296 Объявляет — constexpr int32 NumWords = static_cast<int32>(sizeof(Dictionary) / sizeof(FSoftObjectPath));
297 Возвращает Dictionary[RandomStream.GetUnsignedInt() % NumWords]
```

<a id="sym-582431"></a>

## PCGTestsCommon::GenerateRandomValue

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 302 · function

```
T PCGTestsCommon::GenerateRandomValue(FRandomStream & RandomStream)
```

AST · строки 302–313

```
304 Объявляет — static const FSoftClassPath Dictionary[] = { UPCGData::StaticClass(), UPCGPointData::StaticClass(), UPCGMetadata::StaticClass(), };
311 Объявляет — constexpr int32 NumWords = static_cast<int32>(sizeof(Dictionary) / sizeof(FSoftClassPath));
312 Возвращает Dictionary[RandomStream.GetUnsignedInt() % NumWords]
```

<a id="sym-582432"></a>

## PCGTestsCommon::CreateAndFillRandomAttribute

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 316 · function

```
void PCGTestsCommon::CreateAndFillRandomAttribute(UPCGData * InData,const FName AttributeName,T DefaultValue,const int32 NumValues,int32 Seed=42,const bool * bForceAllowInterpolation=nullptr)
```

AST · строки 316–347

```
318 Вызывает check(InData)
320 Объявляет — UPCGMetadata* Metadata = InData->MutableMetadata();
321 Объявляет — UPCGBasePointData* PointData = Cast<UPCGBasePointData>(InData);
322 Объявляет — TPCGValueRange<PCGMetadataEntryKey> MetadataEntryRange = PointData ? PointData->GetMetadataEntryValueRange() : TPCGValueRange<PCGMetadataEntryKey>();
324 Вызывает check(Metadata && (!PointData || NumValues == 0 || NumValues == PointData->GetNumPoints()))
326 Объявляет — const bool bAllowInterpolation = bForceAllowInterpolation ? *bForceAllowInterpolation : PCG::Private::MetadataTraits<T>::CanInterpolate;
327 Объявляет — FPCGMetadataAttribute<T>* NewAttribute = Metadata->CreateAttribute<T>(AttributeName, /*DefaultValue=*/std::move(DefaultValue), /*bAllowInterpolation=*/bAllowInterpolation, /*bOverrideParent=*/false);
328 Вызывает check(NewAttribute)
330 Объявляет — FRandomStream RandomStream(Seed);
332 Цикл — for (int i = 0; i < NumValues; ++i)
334   Объявляет — PCGMetadataEntryKey EntryKey;
335   Если (PointData)
337     Вызывает Metadata->InitializeOnSet(MetadataEntryRange[i])
338     Записывает в EntryKey значение MetadataEntryRange[i]
340   Иначе
342     Записывает в EntryKey значение Metadata->AddEntry()
345   Вызывает NewAttribute->SetValue(EntryKey, GenerateRandomValue<T>(RandomStream))
```

<a id="sym-582433"></a>

## FPCGTestBaseClass::RunPCGTest

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 355 · function

```
bool FPCGTestBaseClass::RunPCGTest(const FString & Parameters)
```

Возвращает результат RunTest с аргументами Parameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–355

```
355 Возвращает RunTest(Parameters)
```

<a id="sym-582434"></a>

## FPCGTestBaseClass::SmokeTestAnyValidInput

Plugins/PCG/Source/PCG/Public/Tests/PCGTestsCommon.h, строка 359 · prototype

```
bool FPCGTestBaseClass::SmokeTestAnyValidInput(UPCGSettings * InSettings,TFunction<bool (const FPCGDataCollection &,const FPCGDataCollection &)> ValidationFn=TFunction<bool (const FPCGDataCollection &,const FPCGDataCollection &)> ())
```

[Разбор связанной реализации](symbols-0574.md#sym-573004)

Комментарий исходника

```
Generates all valid input combinations
```

<a id="sym-582435"></a>

## PCGUtils::FCallTime::PrepareDataWallTime

Plugins/PCG/Source/PCG/Public/Utils/PCGExtraCapture.h, строка 41 · function

```
double PCGUtils::FCallTime::PrepareDataWallTime() const
```

AST · строки 41–41

```
41 Возвращает PrepareDataEndTime - PrepareDataStartTime
```

<a id="sym-582436"></a>

## PCGUtils::FCallTime::ExecutionWallTime

Plugins/PCG/Source/PCG/Public/Utils/PCGExtraCapture.h, строка 42 · function

```
double PCGUtils::FCallTime::ExecutionWallTime() const
```

AST · строки 42–42

```
42 Возвращает ExecutionEndTime - ExecutionStartTime
```

<a id="sym-582437"></a>

## PCGUtils::FCallTime::TotalTime

Plugins/PCG/Source/PCG/Public/Utils/PCGExtraCapture.h, строка 43 · function

```
double PCGUtils::FCallTime::TotalTime() const
```

AST · строки 43–43

```
43 Возвращает ExecutionTime + PrepareDataTime
```

<a id="sym-582438"></a>

## PCGUtils::FCallTime::TotalWallTime

Plugins/PCG/Source/PCG/Public/Utils/PCGExtraCapture.h, строка 44 · function

```
double PCGUtils::FCallTime::TotalWallTime() const
```

AST · строки 44–44

```
44 Возвращает ExecutionEndTime - PrepareDataStartTime
```

<a id="sym-582439"></a>

## PCGUtils::FScopedCallOutputDevice::FScopedCallOutputDevice

Plugins/PCG/Source/PCG/Public/Utils/PCGExtraCapture.h, строка 74 · prototype

```
UE_API PCGUtils::FScopedCallOutputDevice::FScopedCallOutputDevice()
```

[Разбор связанной реализации](symbols-0574.md#sym-573053)

<a id="sym-582440"></a>

## PCGUtils::FScopedCallOutputDevice::~FScopedCallOutputDevice

Plugins/PCG/Source/PCG/Public/Utils/PCGExtraCapture.h, строка 75 · prototype

```
UE_API PCGUtils::FScopedCallOutputDevice::~FScopedCallOutputDevice()
```

[Разбор связанной реализации](symbols-0574.md#sym-573054)

<a id="sym-582441"></a>

## PCGUtils::FScopedCallOutputDevice::IsMemoryOnly

Plugins/PCG/Source/PCG/Public/Utils/PCGExtraCapture.h, строка 78 · function

```
bool PCGUtils::FScopedCallOutputDevice::IsMemoryOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–78

```
78 Возвращает true
```

<a id="sym-582442"></a>

## PCGUtils::FScopedCallOutputDevice::CanBeUsedOnMultipleThreads

Plugins/PCG/Source/PCG/Public/Utils/PCGExtraCapture.h, строка 79 · function

```
bool PCGUtils::FScopedCallOutputDevice::CanBeUsedOnMultipleThreads() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–79

```
79 Возвращает true
```

<a id="sym-582443"></a>

## PCGUtils::FScopedCallOutputDevice::CanBeUsedOnAnyThread

Plugins/PCG/Source/PCG/Public/Utils/PCGExtraCapture.h, строка 80 · function

```
bool PCGUtils::FScopedCallOutputDevice::CanBeUsedOnAnyThread() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 80–80

```
80 Возвращает true
```

<a id="sym-582444"></a>

## PCGUtils::FScopedCallOutputDevice::Serialize

Plugins/PCG/Source/PCG/Public/Utils/PCGExtraCapture.h, строка 81 · prototype

```
UE_API void PCGUtils::FScopedCallOutputDevice::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-0574.md#sym-573055)

<a id="sym-582445"></a>

## PCGUtils::FExtraCapture::Update

Plugins/PCG/Source/PCG/Public/Utils/PCGExtraCapture.h, строка 100 · prototype

```
UE_API void PCGUtils::FExtraCapture::Update(const FScopedCall & InScopedCall)
```

Реализация для этой записи пока не установлена.

<a id="sym-582446"></a>

## PCGUtils::FExtraCapture::ResetCapturedMessages

Plugins/PCG/Source/PCG/Public/Utils/PCGExtraCapture.h, строка 103 · prototype

```
UE_API void PCGUtils::FExtraCapture::ResetCapturedMessages()
```

[Разбор связанной реализации](symbols-0574.md#sym-573046)

<a id="sym-582447"></a>

## PCGUtils::FExtraCapture::GetCapturedMessages

Plugins/PCG/Source/PCG/Public/Utils/PCGExtraCapture.h, строка 107 · function

```
const TCapturedMessageMap & PCGUtils::FExtraCapture::GetCapturedMessages() const
```

Границы Ctags · строки 107–107

```
107 Возвращает CapturedMessages
```

<a id="sym-582448"></a>

## PCGUtils::FExtraCapture::CalculateCallTreeInfo

Plugins/PCG/Source/PCG/Public/Utils/PCGExtraCapture.h, строка 109 · prototype

```
UE_API FCallTreeInfo PCGUtils::FExtraCapture::CalculateCallTreeInfo(const IPCGGraphExecutionSource * ExecutionSource,const FPCGStack & RootStack) const
```

[Разбор связанной реализации](symbols-0574.md#sym-573048)

<a id="sym-582449"></a>

## PCGUtils::FScopedCall::FScopedCall

Plugins/PCG/Source/PCG/Public/Utils/PCGExtraCapture.h, строка 119 · prototype

```
UE_API PCGUtils::FScopedCall::FScopedCall(const IPCGElement * InOwner,FPCGContext * InContext,FScopedCallOutputDevice & InOutputDevice)
```

[Разбор связанной реализации](symbols-0574.md#sym-573051)

<a id="sym-582450"></a>

## PCGUtils::FScopedCall::~FScopedCall

Plugins/PCG/Source/PCG/Public/Utils/PCGExtraCapture.h, строка 120 · prototype

```
UE_API PCGUtils::FScopedCall::~FScopedCall()
```

[Разбор связанной реализации](symbols-0574.md#sym-573052)

<a id="sym-582451"></a>

## PCGLog::LogErrorOnGraph

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 17 · prototype

```
void PCGLog::LogErrorOnGraph(const FText & InMsg,const FPCGContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0574.md#sym-573123)

Комментарий исходника

```
Convenience function that would either log error on the graph if there is a context, or in the console if not.
Note that if the context is not set, it will look for the current context for this thread.
```

<a id="sym-582452"></a>

## PCGLog::LogWarningOnGraph

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 23 · prototype

```
void PCGLog::LogWarningOnGraph(const FText & InMsg,const FPCGContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0574.md#sym-573124)

Комментарий исходника

```
Convenience function that would either log warning on the graph if there is a context, or in the console if not.
Note that if the context is not set, it will look for the current context for this thread.
```

<a id="sym-582453"></a>

## PCGLog::InputOutput::LogTypedDataNotFoundWarning

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 38 · prototype

```
void PCGLog::InputOutput::LogTypedDataNotFoundWarning(EPCGDataType DataType,const FName PinLabel,const FPCGContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0574.md#sym-573125)

Комментарий исходника

```
Warnings
```

<a id="sym-582454"></a>

## PCGLog::InputOutput::LogFirstInputOnlyWarning

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 39 · prototype

```
void PCGLog::InputOutput::LogFirstInputOnlyWarning(const FName PinLabel,const FPCGContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0574.md#sym-573126)

<a id="sym-582455"></a>

## PCGLog::InputOutput::LogInvalidInputDataError

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 42 · prototype

```
void PCGLog::InputOutput::LogInvalidInputDataError(const FPCGContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0574.md#sym-573127)

Комментарий исходника

```
Errors
```

<a id="sym-582456"></a>

## PCGLog::InputOutput::LogInvalidCardinalityError

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 43 · prototype

```
void PCGLog::InputOutput::LogInvalidCardinalityError(const FName SourcePinLabel,const FName TargetPinLabel,const FPCGContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0574.md#sym-573128)

<a id="sym-582457"></a>

## PCGLog::InputOutput::LogFileNotFound

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 44 · prototype

```
void PCGLog::InputOutput::LogFileNotFound(const FString & FilePath,const FPCGContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0574.md#sym-573129)

<a id="sym-582458"></a>

## PCGLog::InputOutput::LogInvalidFileType

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 45 · prototype

```
void PCGLog::InputOutput::LogInvalidFileType(const FString & FileType,const FString & ExpectedType,const FPCGContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0574.md#sym-573130)

<a id="sym-582459"></a>

## PCGLog::InputOutput::LogDirectoryNotFound

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 46 · prototype

```
void PCGLog::InputOutput::LogDirectoryNotFound(const FString & DirectoryPath,const FPCGContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0574.md#sym-573131)

<a id="sym-582460"></a>

## PCGLog::Metadata::LogFailToCreateAccessorError

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 63 · prototype

```
void PCGLog::Metadata::LogFailToCreateAccessorError(const FPCGAttributePropertySelector & Selector,const FPCGContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0574.md#sym-573132)

Комментарий исходника

```
Errors
```

<a id="sym-582461"></a>

## PCGLog::Metadata::LogInvalidMetadataDomain

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 64 · prototype

```
void PCGLog::Metadata::LogInvalidMetadataDomain(const FPCGAttributePropertySelector & Selector,const FPCGContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0574.md#sym-573135)

<a id="sym-582462"></a>

## PCGLog::Metadata::LogInvalidMetadata

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 65 · prototype

```
void PCGLog::Metadata::LogInvalidMetadata(const FPCGContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0574.md#sym-573133)

<a id="sym-582463"></a>

## PCGLog::Metadata::LogFailToCreateAttributeError

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 66 · prototype

```
void PCGLog::Metadata::LogFailToCreateAttributeError(const FPCGMetadataAttributeDesc & Desc,const FPCGContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0574.md#sym-573134)

<a id="sym-582464"></a>

## PCGLog::Metadata::LogFailToCreateAttributeError

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 69 · function

```
void PCGLog::Metadata::LogFailToCreateAttributeError(const FText & AttributeName,const FPCGContext * InContext=nullptr)
```

AST · строки 69–72

```
71 Вызывает LogFailToCreateAttributeError(PCG::Private::MakeAttributeDesc<T>(FName(AttributeName.ToString())), InContext)
```

<a id="sym-582465"></a>

## PCGLog::Metadata::LogFailToCreateAttributeError

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 75 · function

```
void PCGLog::Metadata::LogFailToCreateAttributeError(FName AttributeName,const FPCGContext * InContext=nullptr)
```

AST · строки 75–78

```
77 Вызывает LogFailToCreateAttributeError(PCG::Private::MakeAttributeDesc<T>(AttributeName), InContext)
```

<a id="sym-582466"></a>

## PCGLog::Metadata::LogFailToGetAttributeError

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 80 · prototype

```
void PCGLog::Metadata::LogFailToGetAttributeError(const FText & AttributeName,const FPCGContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0574.md#sym-573136)

<a id="sym-582467"></a>

## PCGLog::Metadata::LogFailToGetAttributeError

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 81 · prototype

```
void PCGLog::Metadata::LogFailToGetAttributeError(FName AttributeName,const FPCGContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0574.md#sym-573137)

<a id="sym-582468"></a>

## PCGLog::Metadata::LogFailToGetAttributeError

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 82 · prototype

```
void PCGLog::Metadata::LogFailToGetAttributeError(const FPCGAttributePropertySelector & Selector,const FPCGContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0574.md#sym-573138)

<a id="sym-582469"></a>

## PCGLog::Metadata::LogIncomparableAttributesError

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 83 · prototype

```
void PCGLog::Metadata::LogIncomparableAttributesError(const FPCGAttributePropertySelector & FirstSelector,const FPCGAttributePropertySelector & SecondSelector,const FPCGContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0574.md#sym-573139)

<a id="sym-582470"></a>

## PCGLog::Metadata::LogFailToGetAttributeError

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 86 · function

```
void PCGLog::Metadata::LogFailToGetAttributeError(const FText & AttributeName,const IPCGAttributeAccessor * Accessor,const FPCGContext * InContext=nullptr)
```

AST · строки 86–96

```
88 Если (Accessor)
90   Вызывает PCGLog::LogErrorOnGraph(FText::Format(Format::GetTypedAttributeFailure, AttributeName, PCG::Private::GetTypeNameText<T>(), PCG::Private::GetTypeNameText(Accessor->GetUnderlyingType())), InContext)
92 Иначе
94   Вызывает PCGLog::LogErrorOnGraph(FText::Format(Format::GetTypedAttributeFailureNoAccessor, AttributeName, PCG::Private::GetTypeNameText<T>()), InContext)
```

<a id="sym-582471"></a>

## PCGLog::Metadata::LogFailToGetAttributeError

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 99 · function

```
void PCGLog::Metadata::LogFailToGetAttributeError(FName AttributeName,const IPCGAttributeAccessor * Accessor,const FPCGContext * InContext=nullptr)
```

AST · строки 99–102

```
101 Вызывает LogFailToGetAttributeError<T>(FText::FromName(AttributeName), Accessor, InContext)
```

<a id="sym-582472"></a>

## PCGLog::Metadata::LogFailToGetAttributeError

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 105 · function

```
void PCGLog::Metadata::LogFailToGetAttributeError(const FPCGAttributePropertySelector & Selector,const IPCGAttributeAccessor * Accessor,const FPCGContext * InContext=nullptr)
```

AST · строки 105–108

```
107 Возвращает LogFailToGetAttributeError<T>(Selector.GetDisplayText(), Accessor, InContext)
```

<a id="sym-582473"></a>

## PCGLog::Metadata::LogFailToSetAttributeError

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 111 · function

```
void PCGLog::Metadata::LogFailToSetAttributeError(const FText & AttributeName,const IPCGAttributeAccessor * Accessor,const FPCGContext * InContext=nullptr)
```

AST · строки 111–121

```
113 Если (Accessor)
115   Вызывает PCGLog::LogErrorOnGraph(FText::Format(Format::SetTypedAttributeFailure, AttributeName, PCG::Private::GetTypeNameText(Accessor->GetUnderlyingType()), PCG::Private::GetTypeNameText<T>()), InContext)
117 Иначе
119   Вызывает PCGLog::LogErrorOnGraph(FText::Format(Format::SetTypedAttributeFailureNoAccessor, AttributeName, PCG::Private::GetTypeNameText<T>()), InContext)
```

<a id="sym-582474"></a>

## PCGLog::Metadata::LogFailToSetAttributeError

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 124 · function

```
void PCGLog::Metadata::LogFailToSetAttributeError(FName AttributeName,const IPCGAttributeAccessor * Accessor,const FPCGContext * InContext=nullptr)
```

AST · строки 124–127

```
126 Вызывает LogFailToSetAttributeError<T>(FText::FromName(AttributeName), Accessor, InContext)
```

<a id="sym-582475"></a>

## PCGLog::Metadata::LogFailToSetAttributeError

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 130 · function

```
void PCGLog::Metadata::LogFailToSetAttributeError(const FPCGAttributePropertySelector & Selector,const IPCGAttributeAccessor * Accessor,const FPCGContext * InContext=nullptr)
```

AST · строки 130–133

```
132 Возвращает LogFailToSetAttributeError<T>(Selector.GetDisplayText(), Accessor, InContext)
```

<a id="sym-582476"></a>

## PCGLog::Parsing::LogEmptyExpressionWarning

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 139 · prototype

```
void PCGLog::Parsing::LogEmptyExpressionWarning(const FPCGContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0574.md#sym-573140)

Комментарий исходника

```
Warnings
```

<a id="sym-582477"></a>

## PCGLog::Parsing::LogInvalidCharacterInParsedStringError

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 142 · prototype

```
void PCGLog::Parsing::LogInvalidCharacterInParsedStringError(const FStringView & ParsedString,const FPCGContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0574.md#sym-573141)

Комментарий исходника

```
Errors
```

<a id="sym-582478"></a>

## PCGLog::Parsing::LogInvalidExpressionInParsedStringError

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 143 · prototype

```
void PCGLog::Parsing::LogInvalidExpressionInParsedStringError(const FStringView & ParsedString,const FPCGContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0574.md#sym-573142)

<a id="sym-582479"></a>

## PCGLog::Component::LogComponentAttachmentFailedWarning

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 148 · prototype

```
void PCGLog::Component::LogComponentAttachmentFailedWarning(const FPCGContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0574.md#sym-573143)

<a id="sym-582480"></a>

## PCGLog::Settings::LogInvalidPreconfigurationWarning

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 153 · prototype

```
void PCGLog::Settings::LogInvalidPreconfigurationWarning(int32 PreconfigurationIndex,const FText & NodeTitle)
```

[Разбор связанной реализации](symbols-0574.md#sym-573144)

<a id="sym-582481"></a>

## PCGLog::Settings::LogInvalidConversionError

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 154 · prototype

```
void PCGLog::Settings::LogInvalidConversionError(int32 PreconfigurationIndex,const FText & NodeTitle,const FText & Reason)
```

[Разбор связанной реализации](symbols-0574.md#sym-573145)

<a id="sym-582482"></a>

## PCGLog::Landscape::LogLandscapeCacheNotAvailableError

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 159 · prototype

```
void PCGLog::Landscape::LogLandscapeCacheNotAvailableError(const FPCGContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0574.md#sym-573146)

<a id="sym-582483"></a>

## PCGLog::Validation::LogInvalidRotationsReset

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 164 · prototype

```
void PCGLog::Validation::LogInvalidRotationsReset(const FPCGContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0574.md#sym-573147)

<a id="sym-582484"></a>

## PCGLog::Validation::LogInvalidRotationsSkipped

Plugins/PCG/Source/PCG/Public/Utils/PCGLogErrors.h, строка 165 · prototype

```
void PCGLog::Validation::LogInvalidRotationsSkipped(const FPCGContext * InContext=nullptr)
```

[Разбор связанной реализации](symbols-0574.md#sym-573148)

<a id="sym-582485"></a>

## FPCGNodeLogEntry::FPCGNodeLogEntry

Plugins/PCG/Source/PCG/Public/Utils/PCGNodeVisualLogs.h, строка 21 · prototype

```
FPCGNodeLogEntry::FPCGNodeLogEntry()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-582486"></a>

## FPCGNodeLogEntry::FPCGNodeLogEntry

Plugins/PCG/Source/PCG/Public/Utils/PCGNodeVisualLogs.h, строка 23 · function

```
FPCGNodeLogEntry::FPCGNodeLogEntry(const FText & InMessage,ELogVerbosity::Type InVerbosity)
```

AST · строки 23–27

```
24 Инициализирует — : Message(InMessage) , Verbosity(InVerbosity)
26 Пустое тело функции.
```

<a id="sym-582487"></a>

## FPCGNodeLogEntry::operator ==

Plugins/PCG/Source/PCG/Public/Utils/PCGNodeVisualLogs.h, строка 29 · function

```
bool FPCGNodeLogEntry::operator ==(const FPCGNodeLogEntry & Other) const
```

AST · строки 29–32

```
31 Возвращает Verbosity == Other.Verbosity && Message.EqualTo(Other.Message)
```

<a id="sym-582488"></a>

## FPCGNodeVisualLogs::Log

Plugins/PCG/Source/PCG/Public/Utils/PCGNodeVisualLogs.h, строка 45 · prototype

```
UE_API void FPCGNodeVisualLogs::Log(const FPCGStack & InPCGStack,ELogVerbosity::Type InVerbosity,const FText & InMessage)
```

[Разбор связанной реализации](symbols-0574.md#sym-573149)

Комментарий исходника

```
Log warnings and errors to be displayed on node in graph editor.
```

<a id="sym-582489"></a>

## FPCGNodeVisualLogs::HasLogs

Plugins/PCG/Source/PCG/Public/Utils/PCGNodeVisualLogs.h, строка 48 · prototype

```
UE_API bool FPCGNodeVisualLogs::HasLogs(const FPCGStack & InPCGStack) const
```

[Разбор связанной реализации](symbols-0574.md#sym-573151)

Комментарий исходника

```
Returns true if any issues were logged during last execution.
```

<a id="sym-582490"></a>

## FPCGNodeVisualLogs::HasLogs

Plugins/PCG/Source/PCG/Public/Utils/PCGNodeVisualLogs.h, строка 51 · prototype

```
UE_API bool FPCGNodeVisualLogs::HasLogs(const FPCGStack & InPCGStack,ELogVerbosity::Type & OutMinVerbosity) const
```

[Разбор связанной реализации](symbols-0574.md#sym-573152)

Комментарий исходника

```
Returns true if an issue with given severity was logged during last execution, and writes the minimum encountered verbosity to OutMinVerbosity.
```

<a id="sym-582491"></a>

## FPCGNodeVisualLogs::HasLogsOfVerbosity

Plugins/PCG/Source/PCG/Public/Utils/PCGNodeVisualLogs.h, строка 54 · prototype

```
UE_API bool FPCGNodeVisualLogs::HasLogsOfVerbosity(const FPCGStack & InPCGStack,ELogVerbosity::Type InVerbosity) const
```

[Разбор связанной реализации](symbols-0574.md#sym-573153)

Комментарий исходника

```
Returns true if an issue with given severity was logged during last execution.
```

<a id="sym-582492"></a>

## FPCGNodeVisualLogs::GetLogs

Plugins/PCG/Source/PCG/Public/Utils/PCGNodeVisualLogs.h, строка 57 · prototype

```
UE_API FPCGPerNodeVisualLogs FPCGNodeVisualLogs::GetLogs(const FPCGStack & InPCGStack) const
```

[Разбор связанной реализации](symbols-0574.md#sym-573155)

Комментарий исходника

```
Returns all logs from a given stack
```

<a id="sym-582493"></a>

## FPCGNodeVisualLogs::GetLogs

Plugins/PCG/Source/PCG/Public/Utils/PCGNodeVisualLogs.h, строка 60 · function

```
void FPCGNodeVisualLogs::GetLogs(const UPCGNode * InNode,FPCGPerNodeVisualLogs & OutLogs,TArray<const UPCGComponent * > & OutComponents) const
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-582494"></a>

## FPCGNodeVisualLogs::GetLogsAndSources

Plugins/PCG/Source/PCG/Public/Utils/PCGNodeVisualLogs.h, строка 63 · prototype

```
UE_API void FPCGNodeVisualLogs::GetLogsAndSources(const UPCGNode * InNode,FPCGPerNodeVisualLogs & OutLogs,TArray<const IPCGGraphExecutionSource * > & OutComponents) const
```

[Разбор связанной реализации](symbols-0574.md#sym-573158)

Комментарий исходника

```
Returns all logs for a given node
```

<a id="sym-582495"></a>

## FPCGNodeVisualLogs::ForAllMatchingLogs

Plugins/PCG/Source/PCG/Public/Utils/PCGNodeVisualLogs.h, строка 66 · prototype

```
UE_API void FPCGNodeVisualLogs::ForAllMatchingLogs(const FPCGStack & InPCGStack,TFunctionRef<bool (const FPCGStack &,const FPCGPerNodeVisualLogs &)> InFunc) const
```

[Разбор связанной реализации](symbols-0574.md#sym-573157)

Комментарий исходника

```
Calls a function for all stacks that match in the logs or until the function returns false.
```

<a id="sym-582496"></a>

## FPCGNodeVisualLogs::GetLogsSummaryText

Plugins/PCG/Source/PCG/Public/Utils/PCGNodeVisualLogs.h, строка 69 · prototype

```
UE_API FText FPCGNodeVisualLogs::GetLogsSummaryText(const FPCGStack & InBaseStack,ELogVerbosity::Type * OutMinimumVerbosity=nullptr) const
```

[Разбор связанной реализации](symbols-0574.md#sym-573161)

Комментарий исходника

```
Summary text of all visual logs produced while executing the provided base stack, appropriate for display in graph editor tooltip.
```

<a id="sym-582497"></a>

## FPCGNodeVisualLogs::GetLogsSummaryText

Plugins/PCG/Source/PCG/Public/Utils/PCGNodeVisualLogs.h, строка 75 · prototype

```
UE_API FText FPCGNodeVisualLogs::GetLogsSummaryText(const UPCGNode * InNode,ELogVerbosity::Type & OutMinimumVerbosity) const
```

[Разбор связанной реализации](symbols-0574.md#sym-573160)

Комментарий исходника

```
Returns summary text of visual logs from recent execution, appropriate for display in graph editor tooltip. Writes the minimum encountered verbosity
to OutMinimumVerbosity.
```

<a id="sym-582498"></a>

## FPCGNodeVisualLogs::ClearLogs

Plugins/PCG/Source/PCG/Public/Utils/PCGNodeVisualLogs.h, строка 78 · prototype

```
UE_API void FPCGNodeVisualLogs::ClearLogs(const FPCGStack & InPCGStack)
```

[Разбор связанной реализации](symbols-0574.md#sym-573162)

Комментарий исходника

```
Clear all errors and warnings that occurred while executing stacks beginning with the given stack.
```

<a id="sym-582499"></a>

## FPCGNodeVisualLogs::ClearLogs

Plugins/PCG/Source/PCG/Public/Utils/PCGNodeVisualLogs.h, строка 81 · prototype

```
UE_API void FPCGNodeVisualLogs::ClearLogs(const IPCGGraphExecutionSource * InSource)
```

[Разбор связанной реализации](symbols-0574.md#sym-573165)

Комментарий исходника

```
Clear all errors and warnings corresponding to the given execution source.
```

<a id="sym-582500"></a>

## FPCGNodeVisualLogs::GetSummaryText

Plugins/PCG/Source/PCG/Public/Utils/PCGNodeVisualLogs.h, строка 84 · function

```
FText FPCGNodeVisualLogs::GetSummaryText(const FPCGPerNodeVisualLogs & InLogs,const TArray<const IPCGGraphExecutionSource * > * InComponents,ELogVerbosity::Type * OutMinimumVerbosity=nullptr)
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает FText()
```

<a id="sym-582501"></a>

## FPCGNodeVisualLogs::GetSummaryTextWithSources

Plugins/PCG/Source/PCG/Public/Utils/PCGNodeVisualLogs.h, строка 87 · prototype

```
UE_API FText FPCGNodeVisualLogs::GetSummaryTextWithSources(const FPCGPerNodeVisualLogs & InLogs,const TArray<const IPCGGraphExecutionSource * > * InSources,ELogVerbosity::Type * OutMinimumVerbosity=nullptr)
```

[Разбор связанной реализации](symbols-0574.md#sym-573159)

Комментарий исходника

```
Generates summary text from log list, with optional source pointers to show actor label.
```

<a id="sym-582502"></a>

## PCGPointOctree::FPointRef::FPointRef

Plugins/PCG/Source/PCG/Public/Utils/PCGPointOctree.h, строка 12 · prototype

```
PCGPointOctree::FPointRef::FPointRef()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-582503"></a>

## PCGPointOctree::FPointRef::FPointRef

Plugins/PCG/Source/PCG/Public/Utils/PCGPointOctree.h, строка 14 · function

```
PCGPointOctree::FPointRef::FPointRef(int32 InIndex,const FBoxSphereBounds & InBounds)
```

AST · строки 14–18

```
16 Записывает в Index значение InIndex
17 Записывает в Bounds значение InBounds
```

<a id="sym-582504"></a>

## PCGPointOctree::FPointRefSemantics::GetBoundingBox

Plugins/PCG/Source/PCG/Public/Utils/PCGPointOctree.h, строка 32 · function

```
const FBoxSphereBounds & PCGPointOctree::FPointRefSemantics::GetBoundingBox(const FPointRef & InPoint)
```

Границы Ctags · строки 32–35

```
34 Возвращает InPoint.Bounds
```

<a id="sym-582505"></a>

## PCGPointOctree::FPointRefSemantics::AreElementsEqual

Plugins/PCG/Source/PCG/Public/Utils/PCGPointOctree.h, строка 37 · function

```
const bool PCGPointOctree::FPointRefSemantics::AreElementsEqual(const FPointRef & A,const FPointRef & B)
```

Результат определяет оператор == для левого операнда A.Index и правого операнда B.Index.

AST · строки 37–41

```
40 Возвращает A.Index == B.Index
```

<a id="sym-582506"></a>

## PCGPointOctree::FPointRefSemantics::ApplyOffset

Plugins/PCG/Source/PCG/Public/Utils/PCGPointOctree.h, строка 43 · function

```
void PCGPointOctree::FPointRefSemantics::ApplyOffset(FPointRef & InPoint)
```

AST · строки 43–46

```
45 Вызывает ensureMsgf(false, TEXT("Not implemented"))
```

<a id="sym-582507"></a>

## PCGPointOctree::FPointRefSemantics::SetElementId

Plugins/PCG/Source/PCG/Public/Utils/PCGPointOctree.h, строка 48 · function

```
void PCGPointOctree::FPointRefSemantics::SetElementId(const FPointRef & Element,FOctreeElementId2 OctreeElementID)
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-582508"></a>

## FPCGPreconfiguredInfo::FPCGPreconfiguredInfo

Plugins/PCG/Source/PCG/Public/Utils/PCGPreconfiguration.h, строка 24 · prototype

```
FPCGPreconfiguredInfo::FPCGPreconfiguredInfo()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-582509"></a>

## FPCGPreconfiguredInfo::FPCGPreconfiguredInfo

Plugins/PCG/Source/PCG/Public/Utils/PCGPreconfiguration.h, строка 26 · function

```
FPCGPreconfiguredInfo::FPCGPreconfiguredInfo(int32 InIndex,FText InLabel=FText{})
```

AST · строки 26–29

```
27 Инициализирует — : PreconfiguredIndex(InIndex) , Label(MoveTemp(InLabel))
29 Пустое тело функции.
```

<a id="sym-582510"></a>

## FPCGPreconfiguredInfo::FPCGPreconfiguredInfo

Plugins/PCG/Source/PCG/Public/Utils/PCGPreconfiguration.h, строка 32 · function

```
FPCGPreconfiguredInfo::FPCGPreconfiguredInfo(int32 InIndex,FText InLabel,FText InTooltip)
```

AST · строки 32–36

```
33 Инициализирует — : PreconfiguredIndex(InIndex) , Label(MoveTemp(InLabel)) , Tooltip(MoveTemp(InTooltip))
36 Пустое тело функции.
```

<a id="sym-582511"></a>

## FPCGPreconfiguredInfo::PopulateFromEnum

Plugins/PCG/Source/PCG/Public/Utils/PCGPreconfiguration.h, строка 49 · function

```
TArray<SubclassType> FPCGPreconfiguredInfo::PopulateFromEnum(const TSet<EnumType> & InValuesToSkip={},const FTextFormat & InOptionalFormat=FTextFormat (),const FTextFormat & InOptionalTooltipFormat=FTextFormat (),const TFunction<bool (SubclassType & InOutInfo,const UEnum * EnumPtr,int32 ValueIndex)> & ProcessFunc=nullptr)
```

AST · строки 49–96

```
51 Операция — static_assert(std::is_base_of_v<FPCGPreconfiguredInfo, SubclassType>, "SubclassType must be a subclass of FPCGPreconfiguredInfo");
53 Объявляет — static const FTextFormat EmptyFormat = INVTEXT("{0}");
54 Объявляет — const FTextFormat Format = InOptionalFormat.GetSourceText().IsEmpty() ? EmptyFormat : InOptionalFormat;
55 Объявляет — const bool bHasTooltipFormat = !InOptionalTooltipFormat.GetSourceText().IsEmpty();
56 Объявляет — TArray<SubclassType> PreconfiguredInfo;
58 Если (const UEnum* EnumPtr = StaticEnum<EnumType>())
60   Вызывает PreconfiguredInfo.Reserve(EnumPtr->NumEnums())
61   Цикл — for (int32 i = 0; i < EnumPtr->NumEnums(); ++i)
63     Ветка препроцессора — #if WITH_EDITOR
64       Если (EnumPtr->HasMetaData(TEXT("Hidden"), i))
66         Переходит к следующей итерации — continue;
70     Объявляет — int64 Value = EnumPtr->GetValueByIndex(i);
72     Если (Value != EnumPtr->GetMaxEnumValue() && !InValuesToSkip.Contains(EnumType(Value)))
74       Объявляет — FText DisplayName = EnumPtr->GetDisplayNameTextByValue(Value);
75       Если (!DisplayName.IsEmpty())
77         Объявляет — SubclassType Info(Value, FText::Format(Format, MoveTemp(DisplayName)));
79         Ветка препроцессора — #if WITH_EDITOR
80           Если (bHasTooltipFormat)
82             Записывает в Info.Tooltip значение FText::Format(InOptionalTooltipFormat, EnumPtr->GetToolTipTextByIndex(i))
86         Если (!ProcessFunc || ProcessFunc(Info, EnumPtr, i))
88           Вызывает PreconfiguredInfo.Emplace(MoveTemp(Info))
95 Возвращает PreconfiguredInfo
```

<a id="sym-582512"></a>

## FPCGPreconfiguredInfo::PopulateFromEnum

Plugins/PCG/Source/PCG/Public/Utils/PCGPreconfiguration.h, строка 99 · function

```
TArray<SubclassType> FPCGPreconfiguredInfo::PopulateFromEnum(const TSet<EnumType> & InValuesToSkip={},const FTextFormat & InOptionalFormat=FTextFormat (),const TFunction<bool (SubclassType & InOutInfo,const UEnum * EnumPtr,int32 ValueIndex)> & ProcessFunc=nullptr)
```

Возвращает результат PopulateFromEnum с аргументами InValuesToSkip, InOptionalFormat, {}, ProcessFunc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает PopulateFromEnum(InValuesToSkip, InOptionalFormat, {}, ProcessFunc)
```

<a id="sym-582513"></a>

## IPCGActionIconDescriptorBase::~IPCGActionIconDescriptorBase

Plugins/PCG/Source/PCG/Public/Utils/PCGPreconfiguration.h, строка 129 · prototype

```
IPCGActionIconDescriptorBase::~IPCGActionIconDescriptorBase()
```

Явное объявление · строки 129–129

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-582514"></a>

## IPCGActionIconDescriptorBase::GetActionIconDescriptorType

Plugins/PCG/Source/PCG/Public/Utils/PCGPreconfiguration.h, строка 130 · prototype

```
EPCGActionIconDescriptorType IPCGActionIconDescriptorBase::GetActionIconDescriptorType() const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-582515"></a>

## FPCGActionIconByLabelDescriptor::GetActionIconDescriptorType

Plugins/PCG/Source/PCG/Public/Utils/PCGPreconfiguration.h, строка 136 · function

```
EPCGActionIconDescriptorType FPCGActionIconByLabelDescriptor::GetActionIconDescriptorType() const
```

AST · строки 136–136

```
136 Возвращает EPCGActionIconDescriptorType::Label
```

<a id="sym-582516"></a>

## FPCGActionIconByMetadataDescriptor::FPCGActionIconByMetadataDescriptor

Plugins/PCG/Source/PCG/Public/Utils/PCGPreconfiguration.h, строка 145 · function

```
FPCGActionIconByMetadataDescriptor::FPCGActionIconByMetadataDescriptor(const EPCGMetadataTypes InType,const EPCGContainerType InContainerType=EPCGContainerType::Element)
```

AST · строки 145–147

```
146 Инициализирует — : MetadataType(InType) , ContainerType(InContainerType)
147 Пустое тело функции.
```

<a id="sym-582517"></a>

## FPCGActionIconByMetadataDescriptor::GetActionIconDescriptorType

Plugins/PCG/Source/PCG/Public/Utils/PCGPreconfiguration.h, строка 149 · function

```
EPCGActionIconDescriptorType FPCGActionIconByMetadataDescriptor::GetActionIconDescriptorType() const
```

AST · строки 149–149

```
149 Возвращает EPCGActionIconDescriptorType::Metadata
```

<a id="sym-582518"></a>

## FPCGActionIconByMetadataDescriptor::GetMetadataType

Plugins/PCG/Source/PCG/Public/Utils/PCGPreconfiguration.h, строка 150 · function

```
EPCGMetadataTypes FPCGActionIconByMetadataDescriptor::GetMetadataType() const
```

AST · строки 150–150

```
150 Возвращает MetadataType
```

<a id="sym-582519"></a>

## FPCGActionIconByMetadataDescriptor::GetContainerType

Plugins/PCG/Source/PCG/Public/Utils/PCGPreconfiguration.h, строка 151 · function

```
EPCGContainerType FPCGActionIconByMetadataDescriptor::GetContainerType() const
```

AST · строки 151–151

```
151 Возвращает ContainerType
```

<a id="sym-582520"></a>

## FPCGPreConfiguredSettingsInfo::FPCGPreConfiguredSettingsInfo

Plugins/PCG/Source/PCG/Public/Utils/PCGPreconfiguration.h, строка 191 · prototype

```
FPCGPreConfiguredSettingsInfo::FPCGPreConfiguredSettingsInfo()
```

Явное объявление · строки 191–191

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-582521"></a>

## FPCGPreConfiguredSettingsInfo::FPCGPreConfiguredSettingsInfo

Plugins/PCG/Source/PCG/Public/Utils/PCGPreconfiguration.h, строка 193 · function

```
FPCGPreConfiguredSettingsInfo::FPCGPreConfiguredSettingsInfo(int32 InIndex,FText InLabel=FText{})
```

AST · строки 193–195

```
194 Инициализирует — : FPCGPreconfiguredInfo(InIndex, InLabel)
195 Пустое тело функции.
```

<a id="sym-582522"></a>

## FPCGPreConfiguredSettingsInfo::FPCGPreConfiguredSettingsInfo

Plugins/PCG/Source/PCG/Public/Utils/PCGPreconfiguration.h, строка 198 · function

```
FPCGPreConfiguredSettingsInfo::FPCGPreConfiguredSettingsInfo(const int32 InIndex,const FText & InLabel,const FText & InTooltip,const FText & InSearchHints={},TSharedPtr<IPCGActionIconDescriptorBase> InActionIconDescriptor=nullptr)
```

AST · строки 198–201

```
199 Инициализирует — : FPCGPreconfiguredInfo(InIndex, InLabel, InTooltip) , SearchHints(InSearchHints) , ActionIconDescriptor(MoveTemp(InActionIconDescriptor))
201 Пустое тело функции.
```

<a id="sym-582523"></a>

## FPCGPreConfiguredSettingsInfo::PopulateFromEnum

Plugins/PCG/Source/PCG/Public/Utils/PCGPreconfiguration.h, строка 205 · function

```
TArray<FPCGPreConfiguredSettingsInfo> FPCGPreConfiguredSettingsInfo::PopulateFromEnum(const TSet<EnumType> & InValuesToSkip={},const FTextFormat & InOptionalFormat=FTextFormat (),const FTextFormat & InOptionalTooltipFormat=FTextFormat ())
```

AST · строки 205–247

```
207 Операция — static_assert(std::is_enum_v<EnumType>, "Must use an enum to populate.");
209 Ветка препроцессора — #if WITH_EDITOR
210   Возвращает FPCGPreconfiguredInfo::PopulateFromEnum<EnumType, FPCGPreConfiguredSettingsInfo>(InValuesToSkip, InOptionalFormat, InOptionalTooltipFormat, [](FPCGPreConfiguredSettingsInfo& InOutInfo, const UEnum* EnumPtr, const int32 ValueIndex) -> bool { if (EnumPtr) { if (EnumPtr->HasMetaData(SearchHintMetadataKey, ValueIndex)) { InOutInfo.SearchHints = FText::FromString(EnumPtr->GetMetaData(SearchHintMetadataKey, ValueIndex)); InOutInfo.EnumPtr = EnumPtr; } // For anything we populate from metadata type enum, add the type icon as the palette icon if constexpr (std::is_same_v<EnumType, EPCGMetadataTypes>) { if (!InOutInfo.ActionIconDescriptor) { InOutInfo.ActionIconDescriptor = MakeShared<FPCGActionIconByMetadataDescriptor>(static_cast<EPCGMetadataTypes>(EnumPtr->GetValueByIndex(ValueIndex))); } } // Get the brush icon and color directly from the metadata else if (EnumPtr->HasMetaData(ActionIconMetadataKey, ValueIndex)) { FPCGActionIconByLabelDescriptor IconDescriptor; IconDescriptor.BrushLabel = FName(EnumPtr->GetMetaData(ActionIconMetadataKey, ValueIndex)); // @todo_pcg: Parse the metadata into RGBA channels. For now just make it white. // if (EnumPtr->HasMetaData(ActionIconTintMetadataKey, ValueIndex)) {} IconDescriptor.Tint = FLinearColor::White; InOutInfo.ActionIconDescriptor = MakeShared<FPCGActionIconByLabelDescriptor>(MoveTemp(IconDescriptor)); } } return true; })
244   Ветка препроцессора — #else
245     Возвращает FPCGPreconfiguredInfo::PopulateFromEnum<EnumType, FPCGPreConfiguredSettingsInfo>(InValuesToSkip, InOptionalFormat, InOptionalTooltipFormat)
```

<a id="sym-582524"></a>

## FPCGPreConfiguredSettingsInfo::PopulateFromEnum::__anon3bfaf2a50102

Plugins/PCG/Source/PCG/Public/Utils/PCGPreconfiguration.h, строка 211 · function

```
bool FPCGPreConfiguredSettingsInfo::PopulateFromEnum::__anon3bfaf2a50102(FPCGPreConfiguredSettingsInfo& InOutInfo, const UEnum* EnumPtr, const int32 ValueIndex)
```

Лямбда AST · строки 211–243

```
210 Захват лямбды — []
212 Если (EnumPtr)
214   Если (EnumPtr->HasMetaData(SearchHintMetadataKey, ValueIndex))
216     Записывает в InOutInfo.SearchHints значение FText::FromString(EnumPtr->GetMetaData(SearchHintMetadataKey, ValueIndex))
217     Записывает в InOutInfo.EnumPtr значение EnumPtr
221   Если (std::is_same_v<EnumType, EPCGMetadataTypes>)
223     Если (!InOutInfo.ActionIconDescriptor)
225       Записывает в InOutInfo.ActionIconDescriptor значение MakeShared<FPCGActionIconByMetadataDescriptor>(static_cast<EPCGMetadataTypes>(EnumPtr->GetValueByIndex(ValueIndex)))
229   Иначе
229     Если (EnumPtr->HasMetaData(ActionIconMetadataKey, ValueIndex))
231       Объявляет — FPCGActionIconByLabelDescriptor IconDescriptor;
232       Записывает в IconDescriptor.BrushLabel значение FName(EnumPtr->GetMetaData(ActionIconMetadataKey, ValueIndex))
236       Записывает в IconDescriptor.Tint значение FLinearColor::White
238       Записывает в InOutInfo.ActionIconDescriptor значение MakeShared<FPCGActionIconByLabelDescriptor>(MoveTemp(IconDescriptor))
242 Возвращает true
```

<a id="sym-582525"></a>

## TPCGValueRange::TPCGValueRange

Plugins/PCG/Source/PCG/Public/Utils/PCGValueRange.h, строка 51 · function

```
TPCGValueRange::TPCGValueRange()
```

AST · строки 51–54

```
52 Инициализирует — : TPCGValueRange(ViewType(), 0)
53 Пустое тело функции.
```

<a id="sym-582526"></a>

## TPCGValueRange::TPCGValueRange

Plugins/PCG/Source/PCG/Public/Utils/PCGValueRange.h, строка 56 · function

```
TPCGValueRange::TPCGValueRange(ViewType InElementView)
```

AST · строки 56–59

```
57 Инициализирует — : TPCGValueRange(InElementView, InElementView.Num())
58 Пустое тело функции.
```

<a id="sym-582527"></a>

## TPCGValueRange::TPCGValueRange

Plugins/PCG/Source/PCG/Public/Utils/PCGValueRange.h, строка 61 · function

```
TPCGValueRange::TPCGValueRange(ViewType InElementView,SizeType InNumElements)
```

AST · строки 61–64

```
62 Инициализирует — : ElementView(InElementView), NumElements(InNumElements)
63 Пустое тело функции.
```

<a id="sym-582528"></a>

## TPCGValueRange::GetSingleValue

Plugins/PCG/Source/PCG/Public/Utils/PCGValueRange.h, строка 66 · function

```
TOptional<ElementType> TPCGValueRange::GetSingleValue() const
```

AST · строки 66–69

```
68 Возвращает ViewNum() == 1 && Num() > 0 ? TOptional<ElementType>(GetElement(0)) : TOptional<ElementType>()
```

<a id="sym-582529"></a>

## TPCGValueRange::IsValidIndex

Plugins/PCG/Source/PCG/Public/Utils/PCGValueRange.h, строка 71 · function

```
bool TPCGValueRange::IsValidIndex(SizeType Index) const
```

AST · строки 71–74

```
73 Возвращает (Index >= 0) && (Index < NumElements)
```

<a id="sym-582530"></a>

## TPCGValueRange::IsEmpty

Plugins/PCG/Source/PCG/Public/Utils/PCGValueRange.h, строка 76 · function

```
bool TPCGValueRange::IsEmpty() const
```

Результат определяет оператор == для левого операнда NumElements и правого операнда 0.

AST · строки 76–79

```
78 Возвращает NumElements == 0
```

<a id="sym-582531"></a>

## TPCGValueRange::Num

Plugins/PCG/Source/PCG/Public/Utils/PCGValueRange.h, строка 81 · function

```
SizeType TPCGValueRange::Num() const
```

AST · строки 81–84

```
83 Возвращает NumElements
```

<a id="sym-582532"></a>

## TPCGValueRange::ViewNum

Plugins/PCG/Source/PCG/Public/Utils/PCGValueRange.h, строка 86 · function

```
SizeType TPCGValueRange::ViewNum() const
```

AST · строки 86–89

```
88 Возвращает FMath::Min(NumElements, ElementView.Num())
```

<a id="sym-582533"></a>

## TPCGValueRange::operator []

Plugins/PCG/Source/PCG/Public/Utils/PCGValueRange.h, строка 91 · function

```
ElementType & TPCGValueRange::operator [](SizeType Index) const
```

Возвращает результат GetElement с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 91–94

```
93 Возвращает GetElement(Index)
```

<a id="sym-582534"></a>

## TPCGValueRange::Set

Plugins/PCG/Source/PCG/Public/Utils/PCGValueRange.h, строка 96 · function

```
void TPCGValueRange::Set(const ElementType & Value)
```

AST · строки 96–103

```
99 Цикл — for (SizeType i = 0; i < ElementView.Num(); ++i)
101   Записывает в ElementView[i] значение Value
```

<a id="sym-582535"></a>

## TPCGValueRange::FIterator::operator ++

Plugins/PCG/Source/PCG/Public/Utils/PCGValueRange.h, строка 110 · function

```
FIterator & TPCGValueRange::FIterator::operator ++()
```

Границы Ctags · строки 110–114

```
112 Операция — ++Index
113 Возвращает *this
```

<a id="sym-582536"></a>

## TPCGValueRange::FIterator::operator *

Plugins/PCG/Source/PCG/Public/Utils/PCGValueRange.h, строка 116 · function

```
ElementType & TPCGValueRange::FIterator::operator *()
```

Возвращает результат Owner->GetElementUnsafe с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 116–119

```
118 Возвращает Owner->GetElementUnsafe(Index)
```

<a id="sym-582537"></a>

## TPCGValueRange::FIterator::operator ==

Plugins/PCG/Source/PCG/Public/Utils/PCGValueRange.h, строка 121 · function

```
bool TPCGValueRange::FIterator::operator ==(const FIterator & Other) const
```

AST · строки 121–125

```
123 Возвращает Owner == Other.Owner && Index == Other.Index
```

<a id="sym-582538"></a>

## TPCGValueRange::FIterator::operator !=

Plugins/PCG/Source/PCG/Public/Utils/PCGValueRange.h, строка 127 · function

```
bool TPCGValueRange::FIterator::operator !=(const FIterator & Other) const
```

AST · строки 127–130

```
129 Возвращает !(*this == Other)
```

<a id="sym-582539"></a>

## TPCGValueRange::begin

Plugins/PCG/Source/PCG/Public/Utils/PCGValueRange.h, строка 133 · function

```
FIterator TPCGValueRange::begin() const
```

AST · строки 133–133

```
133 Возвращает FIterator{ this, 0 }
```

<a id="sym-582540"></a>

## TPCGValueRange::end

Plugins/PCG/Source/PCG/Public/Utils/PCGValueRange.h, строка 134 · function

```
FIterator TPCGValueRange::end() const
```

AST · строки 134–134

```
134 Возвращает FIterator{ this, Num() }
```

<a id="sym-582541"></a>

## TPCGValueRange::RangeCheck

Plugins/PCG/Source/PCG/Public/Utils/PCGValueRange.h, строка 137 · function

```
void TPCGValueRange::RangeCheck(SizeType Index) const
```

Текст тела в диапазоне Ctags · строки 137–140

```
139 Строка реализации — checkf((Index >= 0) & (Index < NumElements), TEXT("Array index out of bounds: %" INT64_FMT " from an array of size %" INT64_FMT), int64(Index), int64(NumElements))
```

<a id="sym-582542"></a>

## TPCGValueRange::GetElementUnsafe

Plugins/PCG/Source/PCG/Public/Utils/PCGValueRange.h, строка 142 · function

```
ElementType & TPCGValueRange::GetElementUnsafe(SizeType Index) const
```

Границы Ctags · строки 142–167

```
144 Объявляет — const SizeType ViewIndex = Index % ElementView.Num();
145 Объявляет — ElementType& Value = ElementView.GetUnsafe(ViewIndex);
148 Если (std::is_const_v<ElementType>)
150   Возвращает Value
152 Иначе
158   Если (Index == ViewIndex)
160     Возвращает Value
162   Иначе
164     Возвращает StubValue
```

<a id="sym-582543"></a>

## TPCGValueRange::GetElement

Plugins/PCG/Source/PCG/Public/Utils/PCGValueRange.h, строка 169 · function

```
ElementType & TPCGValueRange::GetElement(SizeType Index) const
```

Границы Ctags · строки 169–173

```
171 Вызывает RangeCheck(Index)
172 Возвращает GetElementUnsafe(Index)
```

<a id="sym-582544"></a>

## PCGValueRangeHelpers::~PCGValueRangeHelpers

Plugins/PCG/Source/PCG/Public/Utils/PCGValueRange.h, строка 186 · prototype

```
PCGValueRangeHelpers::~PCGValueRangeHelpers()
```

Явное объявление · строки 186–186

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-582545"></a>

## PCGValueRangeHelpers::MakeValueRange

Plugins/PCG/Source/PCG/Public/Utils/PCGValueRange.h, строка 190 · function

```
TPCGValueRange<ElementType> PCGValueRangeHelpers::MakeValueRange(TArrayView<ElementType> InView)
```

AST · строки 190–193

```
192 Возвращает TPCGValueRange<ElementType>(MakeStridedView(InView))
```

<a id="sym-582546"></a>

## PCGValueRangeHelpers::MakeConstValueRange

Plugins/PCG/Source/PCG/Public/Utils/PCGValueRange.h, строка 196 · function

```
TConstPCGValueRange<ElementType> PCGValueRangeHelpers::MakeConstValueRange(TArrayView<const ElementType> InView)
```

AST · строки 196–199

```
198 Возвращает TConstPCGValueRange<ElementType>(MakeConstStridedView(InView))
```

<a id="sym-582547"></a>

## PCGValueRangeHelpers::MakeValueRange

Plugins/PCG/Source/PCG/Public/Utils/PCGValueRange.h, строка 203 · function

```
TPCGValueRange<ElementType> PCGValueRangeHelpers::MakeValueRange(const TArray<ElementType,Args...> & InArray)
```

AST · строки 203–206

```
205 Возвращает TPCGValueRange<ElementType>(MakeStridedView(InArray))
```

<a id="sym-582548"></a>

## PCGValueRangeHelpers::MakeConstValueRange

Plugins/PCG/Source/PCG/Public/Utils/PCGValueRange.h, строка 209 · function

```
TConstPCGValueRange<ElementType> PCGValueRangeHelpers::MakeConstValueRange(const TArray<const ElementType,Args...> & InArray)
```

AST · строки 209–212

```
211 Возвращает TConstPCGValueRange<ElementType>(MakeConstStridedView(InArray))
```

<a id="sym-582549"></a>

## PCGValueRangeHelpers::MakeConstValueRange

Plugins/PCG/Source/PCG/Public/Utils/PCGValueRange.h, строка 215 · function

```
TConstPCGValueRange<ElementType> PCGValueRangeHelpers::MakeConstValueRange(const TArray<ElementType,Args...> & InArray)
```

AST · строки 215–218

```
217 Возвращает TConstPCGValueRange<ElementType>(MakeConstStridedView(InArray))
```

<a id="sym-582550"></a>

## PCGValueRangeHelpers::MakeConstValueRange

Plugins/PCG/Source/PCG/Public/Utils/PCGValueRange.h, строка 222 · function

```
TConstPCGValueRange<ElementType> PCGValueRangeHelpers::MakeConstValueRange(TPCGValueRange<ElementType> InView)
```

AST · строки 222–225

```
224 Возвращает TConstPCGValueRange<ElementType>(MakeConstStridedView(InView.ElementView.GetStride(), &InView.ElementView.GetUnsafe(0), InView.Num()))
```

<a id="sym-582551"></a>

## PCGValueRangeHelpers::MakeValueRange_Unsafe

Plugins/PCG/Source/PCG/Public/Utils/PCGValueRange.h, строка 229 · function

```
TPCGValueRange<ElementType> PCGValueRangeHelpers::MakeValueRange_Unsafe(TConstPCGValueRange<ElementType> InView)
```

AST · строки 229–232

```
231 Возвращает TPCGValueRange<ElementType>(MakeStridedView(InView.ElementView.GetStride(), const_cast<ElementType*>(&InView.ElementView.GetUnsafe(0)), InView.Num()))
```

<a id="sym-582552"></a>

## PCGDilate::AddDilatePass

Plugins/PCG/Source/PCGCompute/Internal/PCGDilate.h, строка 12 · prototype

```
bool PCGDilate::AddDilatePass(FRDGBuilder & GraphBuilder,FRDGTextureRef OutputTexture,int32 Iterations)
```

[Разбор связанной реализации](symbols-0583.md#sym-582573)

Комментарий исходника

```
Grows valid data (alpha == 1) outward by one texel per iteration into uncovered neighbors.
```

<a id="sym-582553"></a>

## FPCGGrassMapUnpackerCS::SHADER_USE_PARAMETER_STRUCT

Plugins/PCG/Source/PCGCompute/Internal/PCGGrassMapUnpackerCS.h, строка 19 · prototype

```
FPCGGrassMapUnpackerCS::SHADER_USE_PARAMETER_STRUCT(FPCGGrassMapUnpackerCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-582554"></a>

## FPCGGrassMapUnpackerCS::ModifyCompilationEnvironment

Plugins/PCG/Source/PCGCompute/Internal/PCGGrassMapUnpackerCS.h, строка 41 · prototype

```
void FPCGGrassMapUnpackerCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0583.md#sym-582574)

<a id="sym-582555"></a>

## PCGRayTrace::RenderPCGRayTraceInline

Plugins/PCG/Source/PCGCompute/Internal/PCGRayTrace.h, строка 32 · prototype

```
void PCGRayTrace::RenderPCGRayTraceInline(FRDGBuilder & GraphBuilder,const FPCGRayTraceParams & InParams)
```

[Разбор связанной реализации](symbols-0583.md#sym-582577)

<a id="sym-582556"></a>

## PCGRayTracingUVCache::RequestEnable_GameThread

Plugins/PCG/Source/PCGCompute/Internal/PCGRayTracingUVCacheUtils.h, строка 12 · prototype

```
void PCGRayTracingUVCache::RequestEnable_GameThread(FSceneInterface * SceneInterface)
```

[Разбор связанной реализации](symbols-0583.md#sym-582588)

Комментарий исходника

```
Enable the PCG ray tracing UV cache for a given scene. Enqueues a render command that builds the cache from all existing scene primitives. No-op if already enabled or if ray tracing is disabled.
```

<a id="sym-582557"></a>

## FPCGSceneWriterCS::SHADER_USE_PARAMETER_STRUCT

Plugins/PCG/Source/PCGCompute/Internal/PCGSceneWriterCS.h, строка 16 · prototype

```
FPCGSceneWriterCS::SHADER_USE_PARAMETER_STRUCT(FPCGSceneWriterCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-582558"></a>

## FPCGSceneWriterCS::ModifyCompilationEnvironment

Plugins/PCG/Source/PCGCompute/Internal/PCGSceneWriterCS.h, строка 36 · prototype

```
void FPCGSceneWriterCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0583.md#sym-582595)

<a id="sym-582559"></a>

## PCGTextureDownsample::DownsampleTexture

Plugins/PCG/Source/PCGCompute/Internal/PCGTextureDownsample.h, строка 30 · prototype

```
void PCGTextureDownsample::DownsampleTexture(FRDGBuilder & GraphBuilder,FParams & InParams)
```

[Разбор связанной реализации](symbols-0583.md#sym-582596)

<a id="sym-582560"></a>

## PCGUnwrapMesh::FUnwrapParams::InitFromLOD

Plugins/PCG/Source/PCGCompute/Internal/PCGUnwrapMesh.h, строка 40 · prototype

```
void PCGUnwrapMesh::FUnwrapParams::InitFromLOD(const FStaticMeshLODResources & LOD)
```

[Разбор связанной реализации](symbols-0583.md#sym-582615)

<a id="sym-582561"></a>

## PCGUnwrapMesh::ValidateParams

Plugins/PCG/Source/PCGCompute/Internal/PCGUnwrapMesh.h, строка 44 · prototype

```
bool PCGUnwrapMesh::ValidateParams(const FUnwrapParams & Params)
```

[Разбор связанной реализации](symbols-0583.md#sym-582616)

Комментарий исходника

```
Check params are valid for rendering and log errors if not.
```

<a id="sym-582562"></a>

## PCGUnwrapMesh::AddUnwrapMeshPass

Plugins/PCG/Source/PCGCompute/Internal/PCGUnwrapMesh.h, строка 50 · prototype

```
bool PCGUnwrapMesh::AddUnwrapMeshPass(FRDGBuilder & GraphBuilder,FRDGTextureRef OutputTexture,const FUnwrapParams & Params)
```

[Разбор связанной реализации](symbols-0583.md#sym-582617)

Комментарий исходника

```
Adds an RDG raster pass that draws the input mesh into OutputTexture, with triangles placed in UV space
(UV mapped to clip space). The pixel shader writes the selected mesh attribute at every covered texel.
```

<a id="sym-582563"></a>

## FPCGComputeModule::StartupModule

Plugins/PCG/Source/PCGCompute/Private/PCGComputeModule.cpp, строка 17 · prototype

```
void FPCGComputeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0583.md#sym-582565)

<a id="sym-582564"></a>

## FPCGComputeModule::ShutdownModule

Plugins/PCG/Source/PCGCompute/Private/PCGComputeModule.cpp, строка 18 · prototype

```
void FPCGComputeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0583.md#sym-582566)

<a id="sym-582565"></a>

## FPCGComputeModule::StartupModule

Plugins/PCG/Source/PCGCompute/Private/PCGComputeModule.cpp, строка 24 · function

```
void FPCGComputeModule::StartupModule()
```

AST · строки 24–29

```
27 Объявляет — const FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("PCG"))->GetBaseDir(), TEXT("Shaders/Private"));
28 Вызывает AddShaderSourceDirectoryMapping(TEXT("/PCGComputeShaders"), PluginShaderDir)
```

<a id="sym-582566"></a>

## FPCGComputeModule::ShutdownModule

Plugins/PCG/Source/PCGCompute/Private/PCGComputeModule.cpp, строка 31 · function

```
void FPCGComputeModule::ShutdownModule()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-582567"></a>

## IMPLEMENT_MODULE

Plugins/PCG/Source/PCGCompute/Private/PCGComputeModule.cpp, строка 36 · prototype

```
IMPLEMENT_MODULE(FPCGComputeModule,PCGCompute)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-582568"></a>

## DEFINE_LOG_CATEGORY

Plugins/PCG/Source/PCGCompute/Private/PCGComputeModule.cpp, строка 38 · prototype

```
DEFINE_LOG_CATEGORY(LogPCGCompute)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-582569"></a>

## LLM_DEFINE_TAG

Plugins/PCG/Source/PCGCompute/Private/PCGComputeModule.cpp, строка 40 · prototype

```
LLM_DEFINE_TAG(PCGCompute)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-582570"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/PCG/Source/PCGCompute/Private/PCGDilate.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPCGDilate,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-582571"></a>

## PCGDilate::FPCGDilatePS::DECLARE_GLOBAL_SHADER

Plugins/PCG/Source/PCGCompute/Private/PCGDilate.cpp, строка 17 · prototype

```
PCGDilate::FPCGDilatePS::DECLARE_GLOBAL_SHADER(FPCGDilatePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-582572"></a>

## PCGDilate::FPCGDilatePS::SHADER_USE_PARAMETER_STRUCT

Plugins/PCG/Source/PCGCompute/Private/PCGDilate.cpp, строка 18 · prototype

```
PCGDilate::FPCGDilatePS::SHADER_USE_PARAMETER_STRUCT(FPCGDilatePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-582573"></a>

## PCGDilate::AddDilatePass

Plugins/PCG/Source/PCGCompute/Private/PCGDilate.cpp, строка 32 · function

```
bool PCGDilate::AddDilatePass(FRDGBuilder & GraphBuilder,FRDGTextureRef OutputTexture,int32 Iterations)
```

AST · строки 32–80

```
34 Если (Iterations <= 0)
36   Возвращает true
39 Если (!OutputTexture)
41   Вызывает UE_LOG(LogPCGDilate, Error, TEXT("PCGDilate::AddDilatePass: OutputTexture is null."))
42   Возвращает false
45 Объявляет — const FRDGTextureDesc& OutputDesc = OutputTexture->Desc;
46 Объявляет — FRDGTextureDesc ScratchDesc = OutputDesc;
47 Обновляет ScratchDesc.Flags операцией |= с TexCreate_ShaderResource | TexCreate_RenderTargetable
49 Объявляет — FRDGTextureRef Scratch = GraphBuilder.CreateTexture(ScratchDesc, TEXT("PCGDilate.Scratch"));
51 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
52 Объявляет — TShaderMapRef<FPCGDilatePS> PixelShader(ShaderMap);
54 Объявляет — const FIntPoint ResolutionMinusOne(FMath::Max(0, OutputDesc.Extent.X - 1), FMath::Max(0, OutputDesc.Extent.Y - 1));
55 Объявляет — const FIntRect Viewport(0, 0, OutputDesc.Extent.X, OutputDesc.Extent.Y);
59 Объявляет — FRDGTextureRef Source = OutputTexture;
60 Объявляет — FRDGTextureRef Dest = Scratch;
62 Цикл — for (int32 Iteration = 0; Iteration < Iterations; ++Iteration)
64   Объявляет — FPCGDilatePS::FParameters* Parameters = GraphBuilder.AllocParameters<FPCGDilatePS::FParameters>();
65   Записывает в Parameters->InputTexture значение Source
66   Записывает в Parameters->ResolutionMinusOne значение ResolutionMinusOne
67   Записывает в Parameters->RenderTargets[0] значение FRenderTargetBinding(Dest, ERenderTargetLoadAction::ENoAction)
69   Вызывает FPixelShaderUtils::AddFullscreenPass(GraphBuilder, ShaderMap, RDG_EVENT_NAME("PCGDilate(%d/%d)", Iteration + 1, Iterations), PixelShader, Parameters, Viewport)
71   Вызывает Swap(Source, Dest)
74 Если (Source != OutputTexture)
76   Вызывает AddCopyTexturePass(GraphBuilder, Source, OutputTexture)
79 Возвращает true
```

<a id="sym-582574"></a>

## FPCGGrassMapUnpackerCS::ModifyCompilationEnvironment

Plugins/PCG/Source/PCGCompute/Private/PCGGrassMapUnpackerCS.cpp, строка 5 · function

```
void FPCGGrassMapUnpackerCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 5–13

```
7 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
9 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUPSIZE_X"), ThreadGroupDim)
10 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUPSIZE_Y"), ThreadGroupDim)
11 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUPSIZE_Z"), 1)
12 Вызывает OutEnvironment.SetDefine(TEXT("PCG_MAX_NUM_LANDSCAPE_COMPONENTS"), MaxNumLandscapeComponents)
```

<a id="sym-582575"></a>

## FPCGRayTraceCS::SHADER_USE_PARAMETER_STRUCT

Plugins/PCG/Source/PCGCompute/Private/PCGRayTrace.cpp, строка 31 · function

```
FPCGRayTraceCS FPCGRayTraceCS::SHADER_USE_PARAMETER_STRUCT(FPCGRayTraceCS,FGlobalShader)
```

Границы Ctags · строки 31–54

```
52 Возвращает IsRayTracingEnabledForProject(Parameters.Platform) && IsBindlessEnabledForRayTracing(FShaderPlatformConfig::GetBindlessConfiguration(Parameters.Platform))
```

<a id="sym-582576"></a>

## FPCGRayTraceCS::ModifyCompilationEnvironment

Plugins/PCG/Source/PCGCompute/Private/PCGRayTrace.cpp, строка 56 · function

```
void FPCGRayTraceCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 56–69

```
58 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
60 Вызывает OutEnvironment.SetDefine(TEXT("PCG_NUM_THREADS_PER_GROUP"), NumThreadsPerGroup)
61 Вызывает OutEnvironment.SetDefine(TEXT("VF_SUPPORTS_PRIMITIVE_SCENE_DATA"), 1)
62 Вызывает OutEnvironment.SetDefine(TEXT("USE_GLOBAL_GPU_SCENE_DATA"), 1)
63 Вызывает OutEnvironment.SetDefine(TEXT("PCG_RAY_CULLED"), FString::FromInt(PCGRaytraceConstants::RAY_CULLED))
64 Вызывает OutEnvironment.SetDefine(TEXT("PCG_RAY_TRACE_PACKED_BUFFER_STRIDE_UINTS"), FString::FromInt(PCGRaytraceConstants::RAY_TRACE_PACKED_BUFFER_STRIDE_UINTS))
66 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_SupportsMinimalBindless)
67 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_InlineRayTracing)
68 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceDXC)
```

<a id="sym-582577"></a>

## PCGRayTrace::RenderPCGRayTraceInline

Plugins/PCG/Source/PCGCompute/Private/PCGRayTrace.cpp, строка 76 · function

```
void PCGRayTrace::RenderPCGRayTraceInline(FRDGBuilder & GraphBuilder,const FPCGRayTraceParams & InParams)
```

AST · строки 76–227

```
78 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGRayTrace::RenderPCGRayTraceInline)
79 Вызывает check(IsInRenderingThread())
81 Если (!IsRayTracingEnabled())
83   Вызывает UE_LOGF(LogPCGCompute, Error, "Failed to submit inline raytrace shader. Ray tracing is not enabled.")
84   Завершает вызов без значения
87 Если (!GRHISupportsInlineRayTracing)
89   Вызывает UE_LOGF(LogPCGCompute, Error, "Failed to submit inline raytrace shader. Inline ray tracing is not supported.")
90   Завершает вызов без значения
93 Если (!IsBindlessEnabledForRayTracing(FShaderPlatformConfig::GetBindlessConfiguration(GMaxRHIShaderPlatform)))
95   Вызывает UE_LOGF(LogPCGCompute, Error, "Failed to submit inline raytrace shader. Bindless rendering is not enabled for platform '%ls'. Check your project settings.", *LexToString(GMaxRHIShaderPlatform))
96   Завершает вызов без значения
99 Если (!InParams.Scene)
101   Вызывает UE_LOGF(LogPCGCompute, Error, "Failed to submit inline raytrace shader. Invalid scene.")
102   Завершает вызов без значения
105 Если (!InParams.View)
107   Вызывает UE_LOGF(LogPCGCompute, Error, "Failed to submit inline raytrace shader. Invalid view.")
108   Завершает вызов без значения
111 Если (!InParams.View->GetInlineRayTracingBindingDataBuffer())
113   Вызывает UE_LOGF(LogPCGCompute, Error, "Failed to submit inline raytrace shader. Inline ray tracing binding data buffer is not available.")
114   Завершает вызов без значения
117 Если (InParams.NumRays <= 0)
119   Завершает вызов без значения
122 Объявляет — const FScene* RenderScene = InParams.Scene->GetRenderScene();
124 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
125 Объявляет — TShaderMapRef<FPCGRayTraceCS> ComputeShader(ShaderMap);
128 Объявляет — TArray<FRHIResourceCollectionMember, SceneRenderingAllocator> PrimitiveUVCollectionMembers;
129 Объявляет — FRDGUploadData<FUintPoint> PrimitiveIndirections(GraphBuilder, 1);
130 Записывает в PrimitiveIndirections[0] значение { ~0u, 0u }
132 Если (InParams.bNeedsUVData && InParams.TexCoordsChannelIndex >= 0)
134   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGRayTrace::BuildPrimitiveUVData)
136   Объявляет — const FPCGRayTracingUVCacheExtension* UVCache = RenderScene->GetExtensionPtr<FPCGRayTracingUVCacheExtension>();
138   Если (UVCache && UVCache->Cache.Num() > 0)
141     Записывает в PrimitiveIndirections значение FRDGUploadData<FUintPoint>(GraphBuilder, UVCache->MaxPersistentIndex + 1)
142     Вызывает FMemory::Memset(PrimitiveIndirections.GetData(), 0xFF, PrimitiveIndirections.GetTotalSize())
144     Перебор — for (const auto& [PrimitiveIdx, Entry] : UVCache->Cache)
146       Записывает в PrimitiveIndirections[PrimitiveIdx] значение { static_cast<uint32>(PrimitiveUVCollectionMembers.Num()), Entry.NumCoordinates }
147       Вызывает PrimitiveUVCollectionMembers.Add(FRHIResourceCollectionMember(Entry.BufferSRV))
150   Иначе
154     Объявляет — TArray<TPair<FRaytracingVFUVData, uint32>, SceneRenderingAllocator> UVBuffers;
155     Объявляет — uint32 MaxPrimitiveId = 0;
157     Цикл — for (int32 PrimitiveIndex = 0; PrimitiveIndex < RenderScene->Primitives.Num(); PrimitiveIndex++)
159       Объявляет — const FPrimitiveSceneInfo* Primitive = RenderScene->Primitives[PrimitiveIndex];
161       Если (!Primitive || !Primitive->Proxy || !Primitive->Proxy->HasRayTracingRepresentation())
163         Переходит к следующей итерации — continue;
166       Объявляет — const uint32 PrimitiveId = Primitive->GetPersistentIndex().Index;
167       Записывает в MaxPrimitiveId значение FMath::Max(MaxPrimitiveId, PrimitiveId)
169       Объявляет — const FRaytracingVFAttributeData VFAttributeData = Primitive->Proxy->GetRaytracingVFAttributeData(InParams.View);
171       Если (VFAttributeData.Sections.IsEmpty() || !VFAttributeData.Sections[0].UV.BufferSRV)
173         Переходит к следующей итерации — continue;
176       Вызывает UVBuffers.Emplace(VFAttributeData.Sections[0].UV, PrimitiveId)
179     Записывает в PrimitiveIndirections значение FRDGUploadData<FUintPoint>(GraphBuilder, MaxPrimitiveId + 1)
180     Вызывает FMemory::Memset(PrimitiveIndirections.GetData(), 0xFF, PrimitiveIndirections.GetTotalSize())
182     Перебор — for (auto&& [UVBuffer, Key] : UVBuffers)
184       Записывает в PrimitiveIndirections[Key] значение { static_cast<uint32>(PrimitiveUVCollectionMembers.Num()), UVBuffer.NumCoordinates }
185       Вызывает PrimitiveUVCollectionMembers.Add(FRHIResourceCollectionMember(UVBuffer.BufferSRV))
190 Объявляет — FRHIResourceCollectionRef PrimitiveUVCollection = GraphBuilder.RHICmdList.CreateResourceCollection(PrimitiveUVCollectionMembers);
191 Объявляет — FRDGBufferRef PrimitiveIndirectionsRDG = CreateUploadBuffer( GraphBuilder, TEXT("PCG::UVIndirectionBuffer"), /*BytesPerElement=*/sizeof(FUintPoint), /*NumElements=*/FMath::RoundUpToPowerOfTwo(PrimitiveIndirections.Num()), PrimitiveIndirections);
198 Объявляет — FSceneUniformBuffer SceneUniformBuffer;
199 Объявляет — TRDGUniformBufferRef<FSceneUniformParameters> SceneUniformBufferRDG = UE::FXRenderingUtils::GetSceneUniformBuffer(GraphBuilder, SceneUniformBuffer);
201 Объявляет — FPCGRayTraceCS::FParameters* ShaderParameters = GraphBuilder.AllocParameters<FPCGRayTraceCS::FParameters>();
202 Записывает в ShaderParameters->InOutPackedData значение InParams.PackedDataUAV
203 Записывает в ShaderParameters->InTLAS значение UE::FXRenderingUtils::RayTracing::GetRayTracingSceneViewRDG(*InParams.Scene, *InParams.View)
204 Записывает в ShaderParameters->InPrimitiveUVCollection значение PrimitiveUVCollection
205 Записывает в ShaderParameters->InPrimitiveUVOffsets значение GraphBuilder.CreateSRV(PrimitiveIndirectionsRDG, PF_R32_UINT)
206 Записывает в ShaderParameters->InRayTracingSceneMetadata значение GraphBuilder.CreateSRV(InParams.View->GetInlineRayTracingBindingDataBuffer())
207 Записывает в ShaderParameters->InPreViewTranslation значение FVector3f(InParams.View->ViewMatrices.GetPreViewTranslation())
208 Записывает в ShaderParameters->InNumRays значение InParams.NumRays
209 Записывает в ShaderParameters->InTexCoordsChannelIndex значение InParams.TexCoordsChannelIndex
210 Записывает в ShaderParameters->NaniteRayTracing значение Nanite::GetPublicGlobalRayTracingUniformBuffer()
211 Записывает в ShaderParameters->Scene значение SceneUniformBufferRDG
212 Записывает в ShaderParameters->View значение InParams.View->ViewUniformBuffer
213 Записывает в ShaderParameters->GPUSceneParameters значение RenderScene->GPUScene.GetShaderParameters(GraphBuilder)
215 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("PCGRayTrace"), ShaderParameters, ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, [NumRays=InParams.NumRays, ShaderParameters, ComputeShader](FRDGAsyncTask, FRHICommandList& RHICmdList) { FComputeShaderUtils::Dispatch( RHICmdList, ComputeShader, *ShaderParameters, FComputeShaderUtils::GetGroupCountWrapped(NumRays, FPCGRayTraceCS::NumThreadsPerGroup)); })
```

<a id="sym-582578"></a>

## PCGRayTrace::RenderPCGRayTraceInline::__anonfad988150102

Plugins/PCG/Source/PCGCompute/Private/PCGRayTrace.cpp, строка 220 · function

```
PCGRayTrace::RenderPCGRayTraceInline::__anonfad988150102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 220–226

```
219 Захват лямбды — [NumRays=InParams.NumRays, ShaderParameters, ComputeShader]
221 Вызывает FComputeShaderUtils::Dispatch( RHICmdList, ComputeShader, *ShaderParameters, FComputeShaderUtils::GetGroupCountWrapped(NumRays, FPCGRayTraceCS::NumThreadsPerGroup))
```

<a id="sym-582579"></a>

## IMPLEMENT_SCENE_EXTENSION

Plugins/PCG/Source/PCGCompute/Private/PCGRayTracingUVCache.cpp, строка 25 · prototype

```
IMPLEMENT_SCENE_EXTENSION(FPCGRayTracingUVCacheExtension)
```

[Одноимённые определения макроса](macros.md#macro-665)

<a id="sym-582580"></a>

## PCGRayTracingUVCache::AddPrimitiveToCache

Plugins/PCG/Source/PCGCompute/Private/PCGRayTracingUVCache.cpp, строка 29 · function

```
void PCGRayTracingUVCache::AddPrimitiveToCache(FPCGRayTracingUVCacheExtension & Extension,const FPrimitiveSceneInfo * PrimitiveSceneInfo)
```

AST · строки 29–54

```
31 Объявляет — FPrimitiveSceneProxy* Proxy = PrimitiveSceneInfo ? PrimitiveSceneInfo->Proxy : nullptr;
32 Если (!Proxy || !Proxy->HasRayTracingRepresentation())
34   Завершает вызов без значения
38 Объявляет — const FRaytracingVFAttributeData VFData = Proxy->GetRaytracingVFAttributeData(nullptr);
39 Если (VFData.Sections.IsEmpty() || !VFData.Sections[0].UV.BufferSRV)
41   Завершает вызов без значения
44 Объявляет — const int32 Index = PrimitiveSceneInfo->GetPersistentIndex().Index;
46 Объявляет — FPCGRayTracingUVCacheExtension::FCachedEntry Entry;
47 Записывает в Entry.BufferSRV значение VFData.Sections[0].UV.BufferSRV
48 Записывает в Entry.NumCoordinates значение VFData.Sections[0].UV.NumCoordinates
50 Вызывает Extension.Cache.Add(Index, MoveTemp(Entry))
53 Записывает в Extension.MaxPersistentIndex значение FMath::Max(Extension.MaxPersistentIndex, static_cast<uint32>(Index))
```

<a id="sym-582581"></a>

## FPCGRayTracingUVCacheUpdater::DECLARE_SCENE_EXTENSION_UPDATER

Plugins/PCG/Source/PCGCompute/Private/PCGRayTracingUVCache.cpp, строка 59 · prototype

```
FPCGRayTracingUVCacheUpdater::DECLARE_SCENE_EXTENSION_UPDATER(FPCGRayTracingUVCacheUpdater,FPCGRayTracingUVCacheExtension)
```

[Одноимённые определения макроса](macros.md#macro-362)

<a id="sym-582582"></a>

## FPCGRayTracingUVCacheUpdater::FPCGRayTracingUVCacheUpdater

Plugins/PCG/Source/PCGCompute/Private/PCGRayTracingUVCache.cpp, строка 62 · function

```
FPCGRayTracingUVCacheUpdater::FPCGRayTracingUVCacheUpdater(FPCGRayTracingUVCacheExtension & InExtension)
```

AST · строки 62–65

```
63 Инициализирует — : Extension(InExtension)
64 Пустое тело функции.
```

<a id="sym-582583"></a>

## FPCGRayTracingUVCacheUpdater::PreSceneUpdate

Plugins/PCG/Source/PCGCompute/Private/PCGRayTracingUVCache.cpp, строка 67 · function

```
void FPCGRayTracingUVCacheUpdater::PreSceneUpdate(FRDGBuilder & GraphBuilder,const FScenePreUpdateChangeSet & ChangeSet)
```

AST · строки 67–79

```
69 Если (!Extension.bEnabled)
71   Завершает вызов без значения
74 Вызывает LLM_SCOPE_BYTAG(PCGCompute)
75 Перебор — for (const FPersistentPrimitiveIndex& Id : ChangeSet.RemovedPrimitiveIds)
77   Вызывает Extension.Cache.Remove(Id.Index)
```

<a id="sym-582584"></a>

## FPCGRayTracingUVCacheUpdater::PostSceneUpdate

Plugins/PCG/Source/PCGCompute/Private/PCGRayTracingUVCache.cpp, строка 81 · function

```
void FPCGRayTracingUVCacheUpdater::PostSceneUpdate(FRDGBuilder & GraphBuilder,const FScenePostUpdateChangeSet & ChangeSet)
```

AST · строки 81–94

```
83 Если (!Extension.bEnabled)
85   Завершает вызов без значения
88 Вызывает LLM_SCOPE_BYTAG(PCGCompute)
90 Перебор — for (FPrimitiveSceneInfo* PrimitiveSceneInfo : ChangeSet.AddedPrimitiveSceneInfos)
92   Вызывает PCGRayTracingUVCache::AddPrimitiveToCache(Extension, PrimitiveSceneInfo)
```

<a id="sym-582585"></a>

## FPCGRayTracingUVCacheExtension::FPCGRayTracingUVCacheExtension

Plugins/PCG/Source/PCGCompute/Private/PCGRayTracingUVCache.cpp, строка 100 · function

```
FPCGRayTracingUVCacheExtension::FPCGRayTracingUVCacheExtension(FScene & InScene)
```

AST · строки 100–103

```
101 Инициализирует — : ISceneExtension(InScene)
102 Пустое тело функции.
```

<a id="sym-582586"></a>

## FPCGRayTracingUVCacheExtension::ShouldCreateExtension

Plugins/PCG/Source/PCGCompute/Private/PCGRayTracingUVCache.cpp, строка 105 · function

```
bool FPCGRayTracingUVCacheExtension::ShouldCreateExtension(FScene & Scene)
```

AST · строки 105–108

```
107 Возвращает IsRayTracingEnabled() && CVarPCGRayTracingUVCache.GetValueOnAnyThread()
```

<a id="sym-582587"></a>

## FPCGRayTracingUVCacheExtension::CreateUpdater

Plugins/PCG/Source/PCGCompute/Private/PCGRayTracingUVCache.cpp, строка 110 · function

```
ISceneExtensionUpdater * FPCGRayTracingUVCacheExtension::CreateUpdater()
```

AST · строки 110–113

```
112 Возвращает new FPCGRayTracingUVCacheUpdater(*this)
```

<a id="sym-582588"></a>

## PCGRayTracingUVCache::RequestEnable_GameThread

Plugins/PCG/Source/PCGCompute/Private/PCGRayTracingUVCache.cpp, строка 117 · function

```
void PCGRayTracingUVCache::RequestEnable_GameThread(FSceneInterface * SceneInterface)
```

AST · строки 117–153

```
119 Ветка препроцессора — #if RHI_RAYTRACING
120   Если (!SceneInterface)
122     Завершает вызов без значения
125   Объявляет — FScene* RenderScene = SceneInterface->GetRenderScene();
126   Если (!RenderScene)
128     Завершает вызов без значения
131   Вызывает ENQUEUE_RENDER_COMMAND(EnablePCGRTUVCache)([RenderScene](FRHICommandListImmediate&) { FPCGRayTracingUVCacheExtension* Ext = RenderScene->GetExtensionPtr<FPCGRayTracingUVCacheExtension>(); if (!Ext || Ext->IsEnabled()) { return; } TRACE_CPUPROFILER_EVENT_SCOPE(PCGRayTracingUVCache::Initialize); LLM_SCOPE_BYTAG(PCGCompute); for (FPrimitiveSceneInfo* PrimitiveSceneInfo : RenderScene->Primitives) { PCGRayTracingUVCache::AddPrimitiveToCache(*Ext, PrimitiveSceneInfo); } Ext->SetEnabled(true); UE_LOGF(LogPCGCompute, Verbose, "PCGRayTracingUVCache: Initialized with %d entries from %d scene primitives", Ext->Cache.Num(), RenderScene->Primitives.Num()); })
```

<a id="sym-582589"></a>

## PCGRayTracingUVCache::RequestEnable_GameThread::__anonffc725ad0102

Plugins/PCG/Source/PCGCompute/Private/PCGRayTracingUVCache.cpp, строка 132 · function

```
PCGRayTracingUVCache::RequestEnable_GameThread::__anonffc725ad0102(FRHICommandListImmediate&)
```

Лямбда AST · строки 132–151

```
131 Захват лямбды — [RenderScene]
133 Объявляет — FPCGRayTracingUVCacheExtension* Ext = RenderScene->GetExtensionPtr<FPCGRayTracingUVCacheExtension>();
134 Если (!Ext || Ext->IsEnabled())
136   Завершает вызов без значения
139 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGRayTracingUVCache::Initialize)
140 Вызывает LLM_SCOPE_BYTAG(PCGCompute)
142 Перебор — for (FPrimitiveSceneInfo* PrimitiveSceneInfo : RenderScene->Primitives)
144   Вызывает PCGRayTracingUVCache::AddPrimitiveToCache(*Ext, PrimitiveSceneInfo)
147 Вызывает Ext->SetEnabled(true)
149 Вызывает UE_LOGF(LogPCGCompute, Verbose, "PCGRayTracingUVCache: Initialized with %d entries from %d scene primitives", Ext->Cache.Num(), RenderScene->Primitives.Num())
```

<a id="sym-582590"></a>

## FPCGRayTracingUVCacheExtension::FPCGRayTracingUVCacheExtension

Plugins/PCG/Source/PCGCompute/Private/PCGRayTracingUVCache.h, строка 25 · prototype

```
FPCGRayTracingUVCacheExtension::FPCGRayTracingUVCacheExtension(FScene & InScene)
```

[Разбор связанной реализации](symbols-0583.md#sym-582585)

<a id="sym-582591"></a>

## FPCGRayTracingUVCacheExtension::ShouldCreateExtension

Plugins/PCG/Source/PCGCompute/Private/PCGRayTracingUVCache.h, строка 27 · prototype

```
bool FPCGRayTracingUVCacheExtension::ShouldCreateExtension(FScene & Scene)
```

[Разбор связанной реализации](symbols-0583.md#sym-582586)

<a id="sym-582592"></a>

## FPCGRayTracingUVCacheExtension::CreateUpdater

Plugins/PCG/Source/PCGCompute/Private/PCGRayTracingUVCache.h, строка 28 · prototype

```
ISceneExtensionUpdater * FPCGRayTracingUVCacheExtension::CreateUpdater()
```

[Разбор связанной реализации](symbols-0583.md#sym-582587)

<a id="sym-582593"></a>

## FPCGRayTracingUVCacheExtension::IsEnabled

Plugins/PCG/Source/PCGCompute/Private/PCGRayTracingUVCache.h, строка 30 · function

```
bool FPCGRayTracingUVCacheExtension::IsEnabled() const
```

AST · строки 30–30

```
30 Возвращает bEnabled
```

<a id="sym-582594"></a>

## FPCGRayTracingUVCacheExtension::SetEnabled

Plugins/PCG/Source/PCGCompute/Private/PCGRayTracingUVCache.h, строка 31 · function

```
void FPCGRayTracingUVCacheExtension::SetEnabled(bool bInEnabled)
```

Выполняет присваивание bEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–31

```
31 Записывает в bEnabled значение bInEnabled
```

<a id="sym-582595"></a>

## FPCGSceneWriterCS::ModifyCompilationEnvironment

Plugins/PCG/Source/PCGCompute/Private/PCGSceneWriterCS.cpp, строка 5 · function

```
void FPCGSceneWriterCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 5–12

```
7 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
9 Вызывает OutEnvironment.SetDefine(TEXT("VF_SUPPORTS_PRIMITIVE_SCENE_DATA"), 1)
10 Вызывает OutEnvironment.SetDefine(TEXT("USE_GPU_SCENE_DATA_RW"), 1)
11 Вызывает OutEnvironment.SetDefine(TEXT("NUM_THREADS_PER_GROUP"), NumThreadsPerGroup)
```

<a id="sym-582596"></a>

## PCGTextureDownsample::DownsampleTexture

Plugins/PCG/Source/PCGCompute/Private/PCGTextureDownsample.cpp, строка 40 · function

```
void PCGTextureDownsample::DownsampleTexture(FRDGBuilder & GraphBuilder,FParams & InParams)
```

AST · строки 40–93

```
42 Объявляет — FRDGTextureRef Texture = InParams.Texture;
43 Объявляет — FRHISamplerState* Sampler = InParams.Sampler;
44 Вызывает check(Texture)
45 Вызывает check(Sampler)
47 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
49 Объявляет — const FRDGTextureDesc& TextureDesc = Texture->Desc;
52 Объявляет — const bool bMipsSRGB = EnumHasAnyFlags(TextureDesc.Flags, TexCreate_SRGB);
53 Объявляет — FPCGTextureDownsampleCS::FPermutationDomain PermutationVector;
54 Вызывает PermutationVector.Set<FPCGTextureDownsampleCS::FDownsampleTextureArray>(InParams.NumSlices > 1)
55 Вызывает PermutationVector.Set<FPCGTextureDownsampleCS::FDownsampleSRGB>(bMipsSRGB)
56 Вызывает PermutationVector.Set<FPCGTextureDownsampleCS::FDownsampleMode>(static_cast<int>(InParams.Mode))
57 Объявляет — TShaderMapRef<FPCGTextureDownsampleCS> ComputeShader(ShaderMap, PermutationVector);
60 Цикл — for (uint8 MipLevel = 1, MipCount = TextureDesc.NumMips; MipLevel < MipCount; ++MipLevel)
62   Объявляет — const FUintVector2 DestTextureSize( FMath::Max(TextureDesc.Extent.X >> MipLevel, 1), FMath::Max(TextureDesc.Extent.Y >> MipLevel, 1));
66   Объявляет — FPCGTextureDownsampleCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FPCGTextureDownsampleCS::FParameters>();
67   Записывает в PassParameters->MipOutSize значение DestTextureSize
68   Записывает в PassParameters->TexelSize значение FVector2f(1.0f / DestTextureSize.X, 1.0f / DestTextureSize.Y)
69   Записывает в PassParameters->MipSampler значение Sampler
71   Если (InParams.NumSlices > 1)
73     Записывает в PassParameters->MipArrayInSRV значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(Texture, MipLevel - 1))
74     Записывает в PassParameters->MipArrayOutUAV значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(Texture, MipLevel))
75     Записывает в PassParameters->MipInSRV значение nullptr
76     Записывает в PassParameters->MipOutUAV значение nullptr
78   Иначе
80     Записывает в PassParameters->MipInSRV значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(Texture, MipLevel - 1))
81     Записывает в PassParameters->MipOutUAV значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(Texture, MipLevel))
82     Записывает в PassParameters->MipArrayInSRV значение nullptr
83     Записывает в PassParameters->MipArrayOutUAV значение nullptr
86   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("GenerateMips DestMipLevel=%d", MipLevel), ComputeShader, PassParameters, FIntVector(FMath::DivideAndRoundUp<int>(DestTextureSize.X, 8), FMath::DivideAndRoundUp<int>(DestTextureSize.Y, 8), InParams.NumSlices))
```

<a id="sym-582597"></a>

## FPCGTextureReadbackCS::DECLARE_GLOBAL_SHADER

Plugins/PCG/Source/PCGCompute/Private/PCGTextureReadback.cpp, строка 18 · prototype

```
FPCGTextureReadbackCS::DECLARE_GLOBAL_SHADER(FPCGTextureReadbackCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-582598"></a>

## FPCGTextureReadbackCS::SHADER_USE_PARAMETER_STRUCT

Plugins/PCG/Source/PCGCompute/Private/PCGTextureReadback.cpp, строка 19 · prototype

```
FPCGTextureReadbackCS::SHADER_USE_PARAMETER_STRUCT(FPCGTextureReadbackCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-582599"></a>

## FPCGTextureReadbackCS::ModifyCompilationEnvironment

Plugins/PCG/Source/PCGCompute/Private/PCGTextureReadback.cpp, строка 31 · function

```
void FPCGTextureReadbackCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 31–38

```
33 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
35 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUPSIZE_X"), PCG_NUM_THREADS_PER_GROUP_DIMENSION)
36 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUPSIZE_Y"), PCG_NUM_THREADS_PER_GROUP_DIMENSION)
37 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUPSIZE_Z"), 1)
```

<a id="sym-582600"></a>

## FPCGTextureReadbackInterface::Dispatch_RenderThread

Plugins/PCG/Source/PCGCompute/Private/PCGTextureReadback.cpp, строка 43 · function

```
void FPCGTextureReadbackInterface::Dispatch_RenderThread(FRHICommandListImmediate & RHICmdList,const FPCGTextureReadbackDispatchParams & Params,const TFunction<void (void * OutBuffer,int32 ReadbackWidth,int32 ReadbackHeight)> & AsyncCallback)
```

AST · строки 43–167

```
45 Вызывает LLM_SCOPE_BYTAG(PCGCompute)
46 Вызывает check(Params.SourceTexture && Params.SourceSampler)
48 Объявляет — const bool bIsTextureArray = Params.SourceTexture->GetDesc().Dimension == ETextureDimension::Texture2DArray;
50 Объявляет — FPCGTextureReadbackCS::FParameters PassParameters;
51 Записывает в PassParameters.SourceSampler значение Params.SourceSampler
52 Записывает в PassParameters.SourceDimensions значение { (float)Params.SourceDimensions.X, (float)Params.SourceDimensions.Y }
54 Если (bIsTextureArray)
56   Объявляет — const FRHITextureCreateDesc DummyTextureDesc = FRHITextureCreateDesc::Create2D(TEXT("PCGDummyTexture"), 1, 1, PF_G8) .SetFlags(ETextureCreateFlags::ShaderResource);
60   Объявляет — FTextureRHIRef DummyTexture = RHICmdList.CreateTexture(DummyTextureDesc);
63   Объявляет — uint32 DestStride;
64   Объявляет — uint8* DestBuffer = (uint8*)RHICmdList.LockTexture2D(DummyTexture, 0, RLM_WriteOnly, DestStride, false);
65   Записывает в *DestBuffer значение 0
66   Вызывает RHICmdList.UnlockTexture2D(DummyTexture, 0, false)
69   Записывает в PassParameters.SourceTexture значение MoveTemp(DummyTexture)
70   Записывает в PassParameters.SourceTextureArray значение Params.SourceTexture
71   Записывает в PassParameters.SourceTextureIndex значение Params.SourceTextureIndex
73 Иначе
75   Объявляет — const FRHITextureCreateDesc DummyTextureDesc = FRHITextureCreateDesc::Create2DArray(TEXT("PCGDummyTextureArray"), 1, 1, 1, PF_G8) .SetFlags(ETextureCreateFlags::ShaderResource);
79   Объявляет — FTextureRHIRef DummyTexture = RHICmdList.CreateTexture(DummyTextureDesc);
82   Объявляет — uint32 DestStride;
83   Объявляет — uint8* DestBuffer = (uint8*)RHICmdList.LockTexture2DArray(DummyTexture, 0, 0, RLM_WriteOnly, DestStride, false);
84   Записывает в *DestBuffer значение 0
85   Вызывает RHICmdList.UnlockTexture2DArray(DummyTexture, 0, 0, false)
88   Записывает в PassParameters.SourceTexture значение Params.SourceTexture
89   Записывает в PassParameters.SourceTextureArray значение MoveTemp(DummyTexture)
90   Записывает в PassParameters.SourceTextureIndex значение -1
93 Объявляет — FRHITextureCreateDesc TargetTextureDesc = FRHITextureCreateDesc::Create2D(TEXT("PCGTexture Readback Compute Target"), Params.SourceDimensions.X, Params.SourceDimensions.Y, Params.OutputFormat) .SetClearValue(FClearValueBinding::None) .SetFlags(ETextureCreateFlags::UAV | ETextureCreateFlags::ShaderResource | ETextureCreateFlags::NoTiling ) .SetInitialState(ERHIAccess::UAVCompute) .DetermineInititialState();
102 Вызывает check(TargetTextureDesc.IsValid())
105 Объявляет — FTextureRHIRef OutputTexture = RHICmdList.CreateTexture(TargetTextureDesc);
106 Записывает в PassParameters.OutputTexture значение RHICmdList.CreateUnorderedAccessView(OutputTexture, FRHIViewDesc::CreateTextureUAV().SetDimensionFromTexture(OutputTexture))
108 Объявляет — TShaderMapRef<FPCGTextureReadbackCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
109 Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, PassParameters, FIntVector(FMath::DivideAndRoundUp(Params.SourceDimensions.X, PCG_NUM_THREADS_PER_GROUP_DIMENSION), FMath::DivideAndRoundUp(Params.SourceDimensions.Y, PCG_NUM_THREADS_PER_GROUP_DIMENSION), 1))
114 Вызывает RHICmdList.Transition(FRHITransitionInfo(OutputTexture, ERHIAccess::UAVCompute, ERHIAccess::CopySrc))
116 Объявляет — TUniquePtr<FRHIGPUTextureReadback> GPUTextureReadback = MakeUnique<FRHIGPUTextureReadback>(TEXT("PCGTextureReadbackCopy"));
117 Вызывает GPUTextureReadback->EnqueueCopy(RHICmdList, PassParameters.OutputTexture->GetTexture())
119 Объявляет — auto ExecuteAsync = [](auto&& RunnerFunc) -> void { if(IsInActualRenderingThread()) { AsyncTask(ENamedThreads::ActualRenderingThread, [RunnerFunc]() { RunnerFunc(RunnerFunc); }); } else { // In specific cases (Server, -onethread, etc) the RenderingThread is actually the same as the GameThread. // When this happens we want to avoid calling AsyncTask which could put us in a infinite task execution loop. // The reason is that if we are running this callback through the task graph we might stay in an executing loop until it has no tasks to execute, // since we are pushing a new task as long as our data isn't ready and we are not advancing the GameThread as we are already on the GameThread this causes a infinite task execution. // Instead delay to GameThread with ExecuteOnGameThread ExecuteOnGameThread(UE_SOURCE_LOCATION, [RunnerFunc]() { RunnerFunc(RunnerFunc); }); } };
142 Объявляет — auto RunnerFunc = [GPUTextureReadBackPtr = GPUTextureReadback.Release(), AsyncCallback, ExecuteAsync](auto&& RunnerFunc) -> void { LLM_SCOPE_BYTAG(PCGCompute); if (GPUTextureReadBackPtr->IsReady()) { // NOTE: Lock() returns the row pitch in pixels as ReadbackWidth, which may be larger than the source texture width due to GPU alignment (e.g. D3D12 256-byte row pitch). // Call sites must capture SourceDimensions and use ReadbackWidth only as a row stride when unpacking the buffer. // See PCGTextureData and PCGSaveTextureToAsset for examples. // @todo_pcg: Maybe we should just unpack the buffer here, but it would cost some perf. int32 ReadbackWidth = 0, ReadbackHeight = 0; void* OutBuffer = GPUTextureReadBackPtr->Lock(ReadbackWidth, &ReadbackHeight); AsyncCallback(OutBuffer, ReadbackWidth, ReadbackHeight); GPUTextureReadBackPtr->Unlock(); delete GPUTextureReadBackPtr; } else { ExecuteAsync(RunnerFunc); } };
166 Вызывает ExecuteAsync(RunnerFunc)
```

<a id="sym-582601"></a>

## FPCGTextureReadbackInterface::Dispatch_RenderThread::__anonc1a934780102

Plugins/PCG/Source/PCGCompute/Private/PCGTextureReadback.cpp, строка 120 · function

```
void FPCGTextureReadbackInterface::Dispatch_RenderThread::__anonc1a934780102(auto&& RunnerFunc)
```

Лямбда AST · строки 120–140

```
119 Захват лямбды — []
121 Если (IsInActualRenderingThread())
123   Вызывает AsyncTask(ENamedThreads::ActualRenderingThread, [RunnerFunc]() { RunnerFunc(RunnerFunc); })
128 Иначе
135   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [RunnerFunc]() { RunnerFunc(RunnerFunc); })
```

<a id="sym-582602"></a>

## FPCGTextureReadbackInterface::Dispatch_RenderThread::__anonc1a934780102::__anonc1a934780202

Plugins/PCG/Source/PCGCompute/Private/PCGTextureReadback.cpp, строка 124 · function

```
FPCGTextureReadbackInterface::Dispatch_RenderThread::__anonc1a934780102::__anonc1a934780202()
```

Лямбда AST · строки 124–126

```
123 Захват лямбды — [RunnerFunc]
125 Вызывает RunnerFunc(RunnerFunc)
```

<a id="sym-582603"></a>

## FPCGTextureReadbackInterface::Dispatch_RenderThread::__anonc1a934780102::__anonc1a934780302

Plugins/PCG/Source/PCGCompute/Private/PCGTextureReadback.cpp, строка 136 · function

```
FPCGTextureReadbackInterface::Dispatch_RenderThread::__anonc1a934780102::__anonc1a934780302()
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — [RunnerFunc]
137 Вызывает RunnerFunc(RunnerFunc)
```

<a id="sym-582604"></a>

## FPCGTextureReadbackInterface::Dispatch_RenderThread::__anonc1a934780402

Plugins/PCG/Source/PCGCompute/Private/PCGTextureReadback.cpp, строка 143 · function

```
void FPCGTextureReadbackInterface::Dispatch_RenderThread::__anonc1a934780402(auto&& RunnerFunc)
```

Лямбда AST · строки 143–164

```
142 Захват лямбды — [GPUTextureReadBackPtr = GPUTextureReadback.Release(), AsyncCallback, ExecuteAsync]
144 Вызывает LLM_SCOPE_BYTAG(PCGCompute)
146 Если (GPUTextureReadBackPtr->IsReady())
152   Объявляет — int32 ReadbackWidth = 0, ReadbackHeight = 0;
153   Объявляет — void* OutBuffer = GPUTextureReadBackPtr->Lock(ReadbackWidth, &ReadbackHeight);
155   Вызывает AsyncCallback(OutBuffer, ReadbackWidth, ReadbackHeight)
157   Вызывает GPUTextureReadBackPtr->Unlock()
158   Операция — delete GPUTextureReadBackPtr
160 Иначе
162   Вызывает ExecuteAsync(RunnerFunc)
```

<a id="sym-582605"></a>

## FPCGTextureReadbackInterface::Dispatch_GameThread

Plugins/PCG/Source/PCGCompute/Private/PCGTextureReadback.cpp, строка 169 · function

```
void FPCGTextureReadbackInterface::Dispatch_GameThread(const FPCGTextureReadbackDispatchParams & Params,const TFunction<void (void * OutBuffer,int32 ReadbackWidth,int32 ReadbackHeight)> & AsyncCallback)
```

AST · строки 169–176

```
171 Вызывает ENQUEUE_RENDER_COMMAND(SceneDrawCompletion)( [Params, AsyncCallback](FRHICommandListImmediate& RHICmdList) { Dispatch_RenderThread(RHICmdList, Params, AsyncCallback); })
```

<a id="sym-582606"></a>

## FPCGTextureReadbackInterface::Dispatch_GameThread::__anonc1a934780502

Plugins/PCG/Source/PCGCompute/Private/PCGTextureReadback.cpp, строка 173 · function

```
FPCGTextureReadbackInterface::Dispatch_GameThread::__anonc1a934780502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 173–175

```
172 Захват лямбды — [Params, AsyncCallback]
174 Вызывает Dispatch_RenderThread(RHICmdList, Params, AsyncCallback)
```

<a id="sym-582607"></a>

## FPCGTextureReadbackInterface::Dispatch

Plugins/PCG/Source/PCGCompute/Private/PCGTextureReadback.cpp, строка 178 · function

```
void FPCGTextureReadbackInterface::Dispatch(const FPCGTextureReadbackDispatchParams & Params,const TFunction<void (void * OutBuffer,int32 ReadbackWidth,int32 ReadbackHeight)> & AsyncCallback)
```

AST · строки 178–188

```
180 Если (IsInRenderingThread())
182   Вызывает Dispatch_RenderThread(FRHICommandListImmediate::Get(), Params, AsyncCallback)
184 Иначе
186   Вызывает Dispatch_GameThread(Params, AsyncCallback)
```

<a id="sym-582608"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/PCG/Source/PCGCompute/Private/PCGUnwrapMesh.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPCGUnwrapMesh,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-582609"></a>

## PCGUnwrapMesh::FPCGUnwrapMeshVS::DECLARE_GLOBAL_SHADER

Plugins/PCG/Source/PCGCompute/Private/PCGUnwrapMesh.cpp, строка 18 · prototype

```
PCGUnwrapMesh::FPCGUnwrapMeshVS::DECLARE_GLOBAL_SHADER(FPCGUnwrapMeshVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-582610"></a>

## PCGUnwrapMesh::FPCGUnwrapMeshVS::SHADER_USE_PARAMETER_STRUCT

Plugins/PCG/Source/PCGCompute/Private/PCGUnwrapMesh.cpp, строка 19 · prototype

```
PCGUnwrapMesh::FPCGUnwrapMeshVS::SHADER_USE_PARAMETER_STRUCT(FPCGUnwrapMeshVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-582611"></a>

## PCGUnwrapMesh::FPCGUnwrapMeshPS::DECLARE_GLOBAL_SHADER

Plugins/PCG/Source/PCGCompute/Private/PCGUnwrapMesh.cpp, строка 27 · prototype

```
PCGUnwrapMesh::FPCGUnwrapMeshPS::DECLARE_GLOBAL_SHADER(FPCGUnwrapMeshPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-582612"></a>

## PCGUnwrapMesh::FPCGUnwrapMeshPS::SHADER_USE_PARAMETER_STRUCT

Plugins/PCG/Source/PCGCompute/Private/PCGUnwrapMesh.cpp, строка 28 · prototype

```
PCGUnwrapMesh::FPCGUnwrapMeshPS::SHADER_USE_PARAMETER_STRUCT(FPCGUnwrapMeshPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-582613"></a>

## PCGUnwrapMesh::FPCGUnwrapMeshPS::RENDER_TARGET_BINDING_SLOTS

Plugins/PCG/Source/PCGCompute/Private/PCGUnwrapMesh.cpp, строка 34 · function

```
FParameters, PCGUnwrapMesh::FPCGUnwrapMeshPS::RENDER_TARGET_BINDING_SLOTS()
```

Границы Ctags · строки 34–42

```
39 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
40 Вызывает OutEnvironment.SetDefine(TEXT("PCG_MESH_ATTRIBUTE_LOCALPOSITION"), static_cast<int32>(EMeshAttribute::LocalPosition))
41 Вызывает OutEnvironment.SetDefine(TEXT("PCG_MESH_ATTRIBUTE_MASK"), static_cast<int32>(EMeshAttribute::Mask))
```

<a id="sym-582614"></a>

## PCGUnwrapMesh::BuildVertexDeclaration

Plugins/PCG/Source/PCGCompute/Private/PCGUnwrapMesh.cpp, строка 51 · function

```
FVertexDeclarationRHIRef PCGUnwrapMesh::BuildVertexDeclaration(bool bFullPrecisionUVs,uint32 NumTexCoords,uint32 UVChannelIndex)
```

AST · строки 51–65

```
57 Объявляет — const uint32 UVElementSize = bFullPrecisionUVs ? sizeof(FVector2f) : sizeof(FVector2DHalf);
58 Объявляет — const uint32 UVStride = NumTexCoords * UVElementSize;
59 Объявляет — const uint32 UVOffset = UVChannelIndex * UVElementSize;
61 Объявляет — FVertexDeclarationElementList Elements;
62 Вызывает Elements.Add(FVertexElement(/*StreamIndex=*/0, /*Offset=*/0, VET_Float3, /*AttributeIndex=*/0, /*Stride=*/sizeof(FVector3f)))
63 Вызывает Elements.Add(FVertexElement(/*StreamIndex=*/1, UVOffset, bFullPrecisionUVs ? VET_Float2 : VET_Half2, /*AttributeIndex=*/1, UVStride))
64 Возвращает PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
```

<a id="sym-582615"></a>

## PCGUnwrapMesh::FUnwrapParams::InitFromLOD

Plugins/PCG/Source/PCGCompute/Private/PCGUnwrapMesh.cpp, строка 67 · function

```
void PCGUnwrapMesh::FUnwrapParams::InitFromLOD(const FStaticMeshLODResources & LOD)
```

AST · строки 67–76

```
69 Записывает в PositionBufferRHI значение LOD.VertexBuffers.PositionVertexBuffer.VertexBufferRHI
70 Записывает в TexCoordBufferRHI значение LOD.VertexBuffers.StaticMeshVertexBuffer.TexCoordVertexBuffer.VertexBufferRHI
71 Записывает в IndexBufferRHI значение LOD.IndexBuffer.IndexBufferRHI
72 Записывает в NumVerts значение LOD.GetNumVertices()
73 Записывает в NumTris значение LOD.GetNumTriangles()
74 Записывает в NumTexCoords значение LOD.VertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords()
75 Записывает в bFullPrecisionUVs значение LOD.VertexBuffers.StaticMeshVertexBuffer.GetUseFullPrecisionUVs()
```

<a id="sym-582616"></a>

## PCGUnwrapMesh::ValidateParams

Plugins/PCG/Source/PCGCompute/Private/PCGUnwrapMesh.cpp, строка 78 · function

```
bool PCGUnwrapMesh::ValidateParams(const FUnwrapParams & Params)
```

AST · строки 78–94

```
80 Если (!Params.PositionBufferRHI || !Params.TexCoordBufferRHI || !Params.IndexBufferRHI)
82   Вызывает UE_LOG(LogPCGUnwrapMesh, Error, TEXT("ValidateParams: RHI buffer ref null."))
83   Возвращает false
87 Если (Params.PositionBufferRHI->GetSize() == 0 || Params.TexCoordBufferRHI->GetSize() == 0 || Params.IndexBufferRHI->GetSize() == 0)
89   Вызывает UE_LOG(LogPCGUnwrapMesh, Error, TEXT("ValidateParams: GPU storage zero-sized."))
90   Возвращает false
93 Возвращает true
```

<a id="sym-582617"></a>

## PCGUnwrapMesh::AddUnwrapMeshPass

Plugins/PCG/Source/PCGCompute/Private/PCGUnwrapMesh.cpp, строка 96 · function

```
bool PCGUnwrapMesh::AddUnwrapMeshPass(FRDGBuilder & GraphBuilder,FRDGTextureRef OutputTexture,const FUnwrapParams & Params)
```

AST · строки 96–161

```
98 Если (!Params.PositionBufferRHI || !Params.TexCoordBufferRHI || !Params.IndexBufferRHI || Params.NumTris == 0)
100   Вызывает UE_LOG(LogPCGUnwrapMesh, Error, TEXT("PCGUnwrapMesh::AddUnwrapMeshPass: invalid params (Position=%p, TexCoord=%p, Index=%p, NumTris=%u)"), Params.PositionBufferRHI.GetReference(), Params.TexCoordBufferRHI.GetReference(), Params.IndexBufferRHI.GetReference(), Params.NumTris)
103   Возвращает false
106 Если (Params.Resolution.X <= 0 || Params.Resolution.Y <= 0)
108   Вызывает UE_LOG(LogPCGUnwrapMesh, Error, TEXT("PCGUnwrapMesh::AddUnwrapMeshPass: invalid Resolution=%dx%d"), Params.Resolution.X, Params.Resolution.Y)
109   Возвращает false
112 Если (static_cast<uint8>(Params.Attribute) >= static_cast<uint8>(EMeshAttribute::Num))
114   Вызывает UE_LOG(LogPCGUnwrapMesh, Error, TEXT("PCGUnwrapMesh::AddUnwrapMeshPass: invalid Attribute=%u (Num=%u)"), static_cast<uint8>(Params.Attribute), static_cast<uint8>(EMeshAttribute::Num))
115   Возвращает false
118 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
120 Объявляет — FPCGUnwrapMeshPS::FPermutationDomain PermutationVector;
121 Вызывает PermutationVector.Set<FPCGUnwrapMeshPS::FAttribute>(static_cast<int32>(Params.Attribute))
123 Объявляет — TShaderMapRef<FPCGUnwrapMeshVS> VertexShader(ShaderMap);
124 Объявляет — TShaderMapRef<FPCGUnwrapMeshPS> PixelShader(ShaderMap, PermutationVector);
126 Объявляет — FPCGUnwrapMeshPS::FParameters* PassParameters = GraphBuilder.AllocParameters<FPCGUnwrapMeshPS::FParameters>();
127 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(OutputTexture, ERenderTargetLoadAction::EClear)
129 Объявляет — FVertexDeclarationRHIRef VertexDecl = BuildVertexDeclaration(Params.bFullPrecisionUVs, Params.NumTexCoords, Params.UVChannelIndex);
131 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("PCGBakeMeshAttr(%dx%d, %u tris)", Params.Resolution.X, Params.Resolution.Y, Params.NumTris), PassParameters, ERDGPassFlags::Raster, [PassParameters, VertexShader, PixelShader, Params, VertexDecl](FRHICommandList& RHICmdList) { FPCGUnwrapMeshVS::FParameters VSParams; FPCGUnwrapMeshPS::FParameters PSParams = *PassParameters; FGraphicsPipelineStateInitializer PSOInit; RHICmdList.ApplyCachedRenderTargets(PSOInit); PSOInit.BlendState = TStaticBlendState<>::GetRHI(); PSOInit.RasterizerState = TStaticRasterizerState<FM_Solid, CM_None>::GetRHI(); PSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); PSOInit.BoundShaderState.VertexDeclarationRHI = VertexDecl; PSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); PSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); PSOInit.PrimitiveType = PT_TriangleList; SetGraphicsPipelineState(RHICmdList, PSOInit, /*StencilRef=*/0); SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), VSParams); SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PSParams); RHICmdList.SetStreamSource(/*StreamIndex=*/0, Params.PositionBufferRHI, /*Offset=*/0); RHICmdList.SetStreamSource(/*StreamIndex=*/1, Params.TexCoordBufferRHI, /*Offset=*/0); RHICmdList.SetViewport(/*MinX=*/0, /*MinY=*/0, /*MinZ=*/0.0f, Params.Resolution.X, Params.Resolution.Y, /*MaxZ=*/1.0f); RHICmdList.DrawIndexedPrimitive(Params.IndexBufferRHI, /*BaseVertexIndex=*/0, /*FirstInstance=*/0, Params.NumVerts, /*StartIndex=*/0, Params.NumTris, /*NumInstances=*/1); })
160 Возвращает true
```

<a id="sym-582618"></a>

## PCGUnwrapMesh::AddUnwrapMeshPass::__anonf1ff51a40102

Plugins/PCG/Source/PCGCompute/Private/PCGUnwrapMesh.cpp, строка 136 · function

```
PCGUnwrapMesh::AddUnwrapMeshPass::__anonf1ff51a40102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 136–158

```
135 Захват лямбды — [PassParameters, VertexShader, PixelShader, Params, VertexDecl]
137 Объявляет — FPCGUnwrapMeshVS::FParameters VSParams;
138 Объявляет — FPCGUnwrapMeshPS::FParameters PSParams = *PassParameters;
140 Объявляет — FGraphicsPipelineStateInitializer PSOInit;
141 Вызывает RHICmdList.ApplyCachedRenderTargets(PSOInit)
142 Записывает в PSOInit.BlendState значение TStaticBlendState<>::GetRHI()
143 Записывает в PSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
144 Записывает в PSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
145 Записывает в PSOInit.BoundShaderState.VertexDeclarationRHI значение VertexDecl
146 Записывает в PSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
147 Записывает в PSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
148 Записывает в PSOInit.PrimitiveType значение PT_TriangleList
149 Вызывает SetGraphicsPipelineState(RHICmdList, PSOInit, /*StencilRef=*/0)
151 Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), VSParams)
152 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PSParams)
154 Вызывает RHICmdList.SetStreamSource(/*StreamIndex=*/0, Params.PositionBufferRHI, /*Offset=*/0)
155 Вызывает RHICmdList.SetStreamSource(/*StreamIndex=*/1, Params.TexCoordBufferRHI, /*Offset=*/0)
156 Вызывает RHICmdList.SetViewport(/*MinX=*/0, /*MinY=*/0, /*MinZ=*/0.0f, Params.Resolution.X, Params.Resolution.Y, /*MaxZ=*/1.0f)
157 Вызывает RHICmdList.DrawIndexedPrimitive(Params.IndexBufferRHI, /*BaseVertexIndex=*/0, /*FirstInstance=*/0, Params.NumVerts, /*StartIndex=*/0, Params.NumTris, /*NumInstances=*/1)
```

<a id="sym-582619"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/PCG/Source/PCGCompute/Public/PCGComputeModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPCGCompute,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Logs
```

<a id="sym-582620"></a>

## LLM_DECLARE_TAG

Plugins/PCG/Source/PCGCompute/Public/PCGComputeModule.h, строка 13 · prototype

```
TEXT ("PCGCompute"),STATGROUP_PCGCompute,STATCAT_Advanced LLM_DECLARE_TAG(PCGCompute)
```

[Одноимённые определения макроса](macros.md#macro-1523)

<a id="sym-582621"></a>

## FPCGTextureReadbackInterface::Dispatch_RenderThread

Plugins/PCG/Source/PCGCompute/Public/PCGTextureReadback.h, строка 36 · prototype

```
UE_API void FPCGTextureReadbackInterface::Dispatch_RenderThread(FRHICommandListImmediate & RHICmdList,const FPCGTextureReadbackDispatchParams & Params,const TFunction<void (void * OutBuffer,int32 ReadbackWidth,int32 ReadbackHeight)> & AsyncCallback)
```

[Разбор связанной реализации](symbols-0583.md#sym-582600)

<a id="sym-582622"></a>

## FPCGTextureReadbackInterface::Dispatch_GameThread

Plugins/PCG/Source/PCGCompute/Public/PCGTextureReadback.h, строка 37 · prototype

```
UE_API void FPCGTextureReadbackInterface::Dispatch_GameThread(const FPCGTextureReadbackDispatchParams & Params,const TFunction<void (void * OutBuffer,int32 ReadbackWidth,int32 ReadbackHeight)> & AsyncCallback)
```

[Разбор связанной реализации](symbols-0583.md#sym-582605)

<a id="sym-582623"></a>

## FPCGTextureReadbackInterface::Dispatch

Plugins/PCG/Source/PCGCompute/Public/PCGTextureReadback.h, строка 40 · prototype

```
UE_API void FPCGTextureReadbackInterface::Dispatch(const FPCGTextureReadbackDispatchParams & Params,const TFunction<void (void * OutBuffer,int32 ReadbackWidth,int32 ReadbackHeight)> & AsyncCallback)
```

[Разбор связанной реализации](symbols-0583.md#sym-582607)

Комментарий исходника

```
Dispatches the texture readback compute shader. Can be called from any thread.
```

<a id="sym-582624"></a>

## FPCGActorTracker::~FPCGActorTracker

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGActorTracker.h, строка 29 · prototype

```
FPCGActorTracker::~FPCGActorTracker()
```

[Разбор связанной реализации](symbols-0583.md#sym-582839)

<a id="sym-582625"></a>

## FPCGActorTracker::MakeInstance

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGActorTracker.h, строка 31 · prototype

```
TUniquePtr<IPCGChangeTracker> FPCGActorTracker::MakeInstance(FPCGTrackingManager * InOwner)
```

[Разбор связанной реализации](symbols-0583.md#sym-582840)

<a id="sym-582626"></a>

## FPCGActorTracker::GetName

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGActorTracker.h, строка 32 · prototype

```
FName FPCGActorTracker::GetName()
```

[Разбор связанной реализации](symbols-0583.md#sym-582841)

<a id="sym-582627"></a>

## FPCGActorTracker::Tick

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGActorTracker.h, строка 34 · prototype

```
void FPCGActorTracker::Tick()
```

[Разбор связанной реализации](symbols-0583.md#sym-582842)

<a id="sym-582628"></a>

## FPCGActorTracker::OnObjectPropertyChanged

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGActorTracker.h, строка 36 · prototype

```
bool FPCGActorTracker::OnObjectPropertyChanged(const UObject * InObject,FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0583.md#sym-582866)

<a id="sym-582629"></a>

## FPCGActorTracker::OnNotifyObjectChanged

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGActorTracker.h, строка 37 · prototype

```
bool FPCGActorTracker::OnNotifyObjectChanged(const UObject * InObject,const FPCGTrackingChangeID & InChangeID,const UObject * InOriginatingChangeObject)
```

[Разбор связанной реализации](symbols-0583.md#sym-582865)

<a id="sym-582630"></a>

## FPCGActorTracker::FPCGActorTracker

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGActorTracker.h, строка 43 · prototype

```
FPCGActorTracker::FPCGActorTracker(FPCGTrackingManager * InOwner)
```

[Разбор связанной реализации](symbols-0583.md#sym-582838)

<a id="sym-582631"></a>

## FPCGActorTracker::IsActorTracked

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGActorTracker.h, строка 45 · prototype

```
bool FPCGActorTracker::IsActorTracked(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582843)

<a id="sym-582632"></a>

## FPCGActorTracker::ShouldDelayActor

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGActorTracker.h, строка 46 · prototype

```
bool FPCGActorTracker::ShouldDelayActor(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582845)

<a id="sym-582633"></a>

## FPCGActorTracker::OnLevelInstancesUpdated

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGActorTracker.h, строка 48 · prototype

```
void FPCGActorTracker::OnLevelInstancesUpdated(const TArray<ILevelInstanceInterface * > & InLevelInstances)
```

[Разбор связанной реализации](symbols-0583.md#sym-582847)

<a id="sym-582634"></a>

## FPCGActorTracker::OnLevelInstanceEditCancelled

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGActorTracker.h, строка 49 · prototype

```
void FPCGActorTracker::OnLevelInstanceEditCancelled(ILevelInstanceInterface * InLevelInstance,bool bInHasDiscardedChanges)
```

[Разбор связанной реализации](symbols-0583.md#sym-582848)

<a id="sym-582635"></a>

## FPCGActorTracker::OnActorLoaded

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGActorTracker.h, строка 50 · prototype

```
void FPCGActorTracker::OnActorLoaded(AActor & InActor)
```

[Разбор связанной реализации](symbols-0583.md#sym-582849)

<a id="sym-582636"></a>

## FPCGActorTracker::OnActorAdded

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGActorTracker.h, строка 51 · prototype

```
void FPCGActorTracker::OnActorAdded(AActor * InActor)
```

[Разбор связанной реализации](symbols-0583.md#sym-582850)

<a id="sym-582637"></a>

## FPCGActorTracker::OnActorAdded_Internal

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGActorTracker.h, строка 52 · prototype

```
void FPCGActorTracker::OnActorAdded_Internal(const AActor * InActor,bool bShouldDirty)
```

[Разбор связанной реализации](symbols-0583.md#sym-582851)

<a id="sym-582638"></a>

## FPCGActorTracker::OnActorChanged_Internal

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGActorTracker.h, строка 53 · prototype

```
void FPCGActorTracker::OnActorChanged_Internal(const AActor * InActor,const UObject * InOriginatingChangeObject,const FPCGTrackingChangeID & InChangeID)
```

[Разбор связанной реализации](symbols-0583.md#sym-582852)

<a id="sym-582639"></a>

## FPCGActorTracker::OnActorChanged_Recursive

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGActorTracker.h, строка 54 · prototype

```
void FPCGActorTracker::OnActorChanged_Recursive(const AActor * InActor,const UObject * InOriginatingChangeObject,const FPCGTrackingChangeID & InChangeID)
```

[Разбор связанной реализации](symbols-0583.md#sym-582853)

<a id="sym-582640"></a>

## FPCGActorTracker::OnActorChanged_Impl

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGActorTracker.h, строка 55 · prototype

```
void FPCGActorTracker::OnActorChanged_Impl(const AActor * InActor,const UObject * InOriginatingChangeObject,const FPCGTrackingChangeID & InChangeID,FActorPreviousData * InPreviousData)
```

[Разбор связанной реализации](symbols-0583.md#sym-582856)

<a id="sym-582641"></a>

## FPCGActorTracker::OnActorUnloaded

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGActorTracker.h, строка 56 · prototype

```
void FPCGActorTracker::OnActorUnloaded(AActor & InActor)
```

[Разбор связанной реализации](symbols-0583.md#sym-582857)

<a id="sym-582642"></a>

## FPCGActorTracker::OnActorDeleted

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGActorTracker.h, строка 57 · prototype

```
void FPCGActorTracker::OnActorDeleted(AActor * InActor)
```

[Разбор связанной реализации](symbols-0583.md#sym-582858)

<a id="sym-582643"></a>

## FPCGActorTracker::OnActorDeleted_Internal

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGActorTracker.h, строка 58 · prototype

```
void FPCGActorTracker::OnActorDeleted_Internal(const AActor * InActor,bool bShouldDirty)
```

[Разбор связанной реализации](symbols-0583.md#sym-582859)

<a id="sym-582644"></a>

## FPCGActorTracker::OnObjectModified

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGActorTracker.h, строка 59 · prototype

```
void FPCGActorTracker::OnObjectModified(UObject * InObject)
```

[Разбор связанной реализации](symbols-0583.md#sym-582862)

<a id="sym-582645"></a>

## FPCGActorTracker::OnObjectTransacted

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGActorTracker.h, строка 60 · prototype

```
void FPCGActorTracker::OnObjectTransacted(UObject * Object,const FTransactionObjectEvent & Event)
```

[Разбор связанной реализации](symbols-0583.md#sym-582861)

<a id="sym-582646"></a>

## FPCGComponentChangeHandler::~FPCGComponentChangeHandler

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGComponentChangeHandler.h, строка 16 · prototype

```
FPCGComponentChangeHandler::~FPCGComponentChangeHandler()
```

[Разбор связанной реализации](symbols-0583.md#sym-582871)

<a id="sym-582647"></a>

## FPCGComponentChangeHandler::MakeInstance

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGComponentChangeHandler.h, строка 18 · prototype

```
TUniquePtr<IPCGChangeHandler> FPCGComponentChangeHandler::MakeInstance(FPCGTrackingManager * InOwner)
```

[Разбор связанной реализации](symbols-0583.md#sym-582872)

<a id="sym-582648"></a>

## FPCGComponentChangeHandler::GetName

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGComponentChangeHandler.h, строка 19 · prototype

```
FName FPCGComponentChangeHandler::GetName()
```

[Разбор связанной реализации](symbols-0583.md#sym-582873)

<a id="sym-582649"></a>

## FPCGComponentChangeHandler::BeginChangeHandling

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGComponentChangeHandler.h, строка 21 · prototype

```
void FPCGComponentChangeHandler::BeginChangeHandling(const TSharedRef<FPCGChangeHandlerChange> & InChange)
```

[Разбор связанной реализации](symbols-0583.md#sym-582874)

<a id="sym-582650"></a>

## FPCGComponentChangeHandler::HandleChange

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGComponentChangeHandler.h, строка 22 · prototype

```
void FPCGComponentChangeHandler::HandleChange(IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0583.md#sym-582875)

<a id="sym-582651"></a>

## FPCGComponentChangeHandler::HandleBoundedChange

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGComponentChangeHandler.h, строка 23 · prototype

```
void FPCGComponentChangeHandler::HandleBoundedChange(IPCGGraphExecutionSource * InExecutionSource,const FBox & InExecutionSourceBounds,const FBox & InChangeBounds)
```

[Разбор связанной реализации](symbols-0583.md#sym-582876)

<a id="sym-582652"></a>

## FPCGComponentChangeHandler::EndChangeHandling

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGComponentChangeHandler.h, строка 24 · prototype

```
void FPCGComponentChangeHandler::EndChangeHandling(bool bSkipRefresh)
```

[Разбор связанной реализации](symbols-0583.md#sym-582879)

<a id="sym-582653"></a>

## FPCGComponentChangeHandler::FPCGComponentChangeHandler

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGComponentChangeHandler.h, строка 27 · prototype

```
FPCGComponentChangeHandler::FPCGComponentChangeHandler(FPCGTrackingManager * InOwner)
```

[Разбор связанной реализации](symbols-0583.md#sym-582870)

<a id="sym-582654"></a>

## FPCGComponentChangeHandler::ShouldDiscardComponent

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGComponentChangeHandler.h, строка 29 · prototype

```
bool FPCGComponentChangeHandler::ShouldDiscardComponent(UPCGComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582878)

<a id="sym-582655"></a>

## FPCGLandscapeTracker::~FPCGLandscapeTracker

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGLandscapeTracker.h, строка 21 · prototype

```
FPCGLandscapeTracker::~FPCGLandscapeTracker()
```

[Разбор связанной реализации](symbols-0583.md#sym-582882)

<a id="sym-582656"></a>

## FPCGLandscapeTracker::MakeInstance

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGLandscapeTracker.h, строка 23 · prototype

```
TUniquePtr<IPCGChangeTracker> FPCGLandscapeTracker::MakeInstance(FPCGTrackingManager * InOwner)
```

[Разбор связанной реализации](symbols-0583.md#sym-582883)

<a id="sym-582657"></a>

## FPCGLandscapeTracker::GetName

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGLandscapeTracker.h, строка 24 · prototype

```
FName FPCGLandscapeTracker::GetName()
```

[Разбор связанной реализации](symbols-0583.md#sym-582884)

<a id="sym-582658"></a>

## FPCGLandscapeTracker::Tick

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGLandscapeTracker.h, строка 26 · prototype

```
void FPCGLandscapeTracker::Tick()
```

[Разбор связанной реализации](symbols-0583.md#sym-582885)

<a id="sym-582659"></a>

## FPCGLandscapeTracker::ShouldSkipRefresh

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGLandscapeTracker.h, строка 27 · prototype

```
bool FPCGLandscapeTracker::ShouldSkipRefresh(const UObject * InChangedObject)
```

[Разбор связанной реализации](symbols-0583.md#sym-582886)

<a id="sym-582660"></a>

## FPCGLandscapeTracker::FPCGLandscapeTracker

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGLandscapeTracker.h, строка 30 · prototype

```
FPCGLandscapeTracker::FPCGLandscapeTracker(FPCGTrackingManager * InOwner)
```

[Разбор связанной реализации](symbols-0583.md#sym-582881)

<a id="sym-582661"></a>

## FPCGLandscapeTracker::OnLandscapeChanged

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGLandscapeTracker.h, строка 32 · prototype

```
void FPCGLandscapeTracker::OnLandscapeChanged(ALandscapeProxy * InLandscape,const FLandscapeProxyComponentDataChangedParams & InChangeParams)
```

[Разбор связанной реализации](symbols-0583.md#sym-582887)

<a id="sym-582662"></a>

## FPCGLandscapeTracker::ApplyLandscapeChanges

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGLandscapeTracker.h, строка 33 · prototype

```
void FPCGLandscapeTracker::ApplyLandscapeChanges(ALandscapeProxy * InLandscape)
```

[Разбор связанной реализации](symbols-0583.md#sym-582888)

<a id="sym-582663"></a>

## FPCGLandscapeTracker::OnEditorModeIDChanged

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGLandscapeTracker.h, строка 34 · prototype

```
void FPCGLandscapeTracker::OnEditorModeIDChanged(const FEditorModeID & EditorModeID,bool bIsEntering)
```

[Разбор связанной реализации](symbols-0583.md#sym-582889)

<a id="sym-582664"></a>

## FPCGLandscapeTracker::OnLandscapeEditModeExited

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGLandscapeTracker.h, строка 35 · prototype

```
void FPCGLandscapeTracker::OnLandscapeEditModeExited()
```

[Разбор связанной реализации](symbols-0583.md#sym-582890)

<a id="sym-582665"></a>

## FPCGMiscTracker::~FPCGMiscTracker

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGMiscTracker.h, строка 18 · prototype

```
FPCGMiscTracker::~FPCGMiscTracker()
```

[Разбор связанной реализации](symbols-0583.md#sym-582892)

<a id="sym-582666"></a>

## FPCGMiscTracker::MakeInstance

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGMiscTracker.h, строка 20 · prototype

```
TUniquePtr<IPCGChangeTracker> FPCGMiscTracker::MakeInstance(FPCGTrackingManager * InOwner)
```

[Разбор связанной реализации](symbols-0583.md#sym-582893)

<a id="sym-582667"></a>

## FPCGMiscTracker::GetName

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGMiscTracker.h, строка 21 · prototype

```
FName FPCGMiscTracker::GetName()
```

[Разбор связанной реализации](symbols-0583.md#sym-582894)

<a id="sym-582668"></a>

## FPCGMiscTracker::FPCGMiscTracker

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGMiscTracker.h, строка 24 · prototype

```
FPCGMiscTracker::FPCGMiscTracker(FPCGTrackingManager * InOwner)
```

[Разбор связанной реализации](symbols-0583.md#sym-582891)

<a id="sym-582669"></a>

## FPCGMiscTracker::OnObjectSaved

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGMiscTracker.h, строка 26 · prototype

```
void FPCGMiscTracker::OnObjectSaved(UObject * InObject,FObjectPreSaveContext InObjectSaveContext)
```

[Разбор связанной реализации](symbols-0583.md#sym-582895)

<a id="sym-582670"></a>

## FPCGRuntimeGenChangeHandler::MakeInstance

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGRuntimeGenChangeHandler.h, строка 16 · prototype

```
TUniquePtr<IPCGChangeHandler> FPCGRuntimeGenChangeHandler::MakeInstance(FPCGTrackingManager * InOwner)
```

[Разбор связанной реализации](symbols-0583.md#sym-582897)

<a id="sym-582671"></a>

## FPCGRuntimeGenChangeHandler::GetName

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGRuntimeGenChangeHandler.h, строка 17 · prototype

```
FName FPCGRuntimeGenChangeHandler::GetName()
```

[Разбор связанной реализации](symbols-0583.md#sym-582898)

<a id="sym-582672"></a>

## FPCGRuntimeGenChangeHandler::BeginChangeHandling

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGRuntimeGenChangeHandler.h, строка 20 · prototype

```
void FPCGRuntimeGenChangeHandler::BeginChangeHandling(const TSharedRef<FPCGChangeHandlerChange> & InChange)
```

[Разбор связанной реализации](symbols-0583.md#sym-582899)

Комментарий исходника

```
~ Begin IPCGChangeHandler Interface
```

<a id="sym-582673"></a>

## FPCGRuntimeGenChangeHandler::HandleChange

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGRuntimeGenChangeHandler.h, строка 21 · prototype

```
void FPCGRuntimeGenChangeHandler::HandleChange(IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0583.md#sym-582900)

<a id="sym-582674"></a>

## FPCGRuntimeGenChangeHandler::HandleBoundedChange

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGRuntimeGenChangeHandler.h, строка 22 · prototype

```
void FPCGRuntimeGenChangeHandler::HandleBoundedChange(IPCGGraphExecutionSource * InExecutionSource,const FBox & InExecutionSourceBounds,const FBox & InChangeBounds)
```

[Разбор связанной реализации](symbols-0583.md#sym-582901)

<a id="sym-582675"></a>

## FPCGRuntimeGenChangeHandler::EndChangeHandling

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGRuntimeGenChangeHandler.h, строка 23 · prototype

```
void FPCGRuntimeGenChangeHandler::EndChangeHandling(bool bSkipRefresh)
```

[Разбор связанной реализации](symbols-0583.md#sym-582902)

<a id="sym-582676"></a>

## FPCGRuntimeGenChangeHandler::FPCGRuntimeGenChangeHandler

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGRuntimeGenChangeHandler.h, строка 27 · prototype

```
FPCGRuntimeGenChangeHandler::FPCGRuntimeGenChangeHandler(FPCGTrackingManager * InOwner)
```

[Разбор связанной реализации](symbols-0583.md#sym-582896)

<a id="sym-582677"></a>

## FPCGRuntimeGenChangeHandler::HandleChangeInternal

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGRuntimeGenChangeHandler.h, строка 29 · prototype

```
void FPCGRuntimeGenChangeHandler::HandleChangeInternal(IPCGGraphExecutionSource * InExecutionSource,const FBox * InExecutionSourceBounds=nullptr,const FBox * InChangeBounds=nullptr)
```

[Разбор связанной реализации](symbols-0583.md#sym-582903)

<a id="sym-582678"></a>

## FPCGRuntimeGenChangeHandler::ShouldDiscardExecutionSource

Plugins/PCG/Source/PCGEditor/Internal/ChangeTracking/PCGRuntimeGenChangeHandler.h, строка 30 · prototype

```
bool FPCGRuntimeGenChangeHandler::ShouldDiscardExecutionSource(UPCGRuntimeGenExecutionSource * InExecutionSource) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582904)

<a id="sym-582679"></a>

## UAssetDefinition_PCGAsset::GetAssetDisplayName

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGAsset.cpp, строка 12 · function

```
FText UAssetDefinition_PCGAsset::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "PCG Data Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает LOCTEXT("DisplayName", "PCG Data Asset")
```

<a id="sym-582680"></a>

## UAssetDefinition_PCGAsset::GetAssetColor

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGAsset.cpp, строка 17 · function

```
FLinearColor UAssetDefinition_PCGAsset::GetAssetColor() const
```

AST · строки 17–20

```
19 Возвращает FColor::Emerald
```

<a id="sym-582681"></a>

## UAssetDefinition_PCGAsset::GetAssetClass

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGAsset.cpp, строка 22 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PCGAsset::GetAssetClass() const
```

Возвращает результат UPCGDataAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает UPCGDataAsset::StaticClass()
```

<a id="sym-582682"></a>

## UAssetDefinition_PCGAsset::GetAssetCategories

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGAsset.cpp, строка 27 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PCGAsset::GetAssetCategories() const
```

AST · строки 27–31

```
29 Объявляет — static const FAssetCategoryPath Categories[] = { FPCGEditorCommon::PCGAssetCategoryPath };
30 Возвращает Categories
```

<a id="sym-582683"></a>

## UAssetDefinition_PCGAsset::GetAssetDisplayName

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGAsset.h, строка 16 · prototype

```
FText UAssetDefinition_PCGAsset::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582679)

<a id="sym-582684"></a>

## UAssetDefinition_PCGAsset::GetAssetColor

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGAsset.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_PCGAsset::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582680)

<a id="sym-582685"></a>

## UAssetDefinition_PCGAsset::GetAssetClass

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGAsset.h, строка 18 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_PCGAsset::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582681)

<a id="sym-582686"></a>

## UAssetDefinition_PCGAsset::GetAssetCategories

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGAsset.h, строка 19 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PCGAsset::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582682)

<a id="sym-582687"></a>

## UAssetDefinition_PCGBuilderSettings::GetAssetDisplayName

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGBuilderSettings.cpp, строка 13 · function

```
FText UAssetDefinition_PCGBuilderSettings::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "PCG Builder Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("DisplayName", "PCG Builder Settings")
```

<a id="sym-582688"></a>

## UAssetDefinition_PCGBuilderSettings::GetAssetColor

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGBuilderSettings.cpp, строка 18 · function

```
FLinearColor UAssetDefinition_PCGBuilderSettings::GetAssetColor() const
```

AST · строки 18–21

```
20 Возвращает FColor::Purple
```

<a id="sym-582689"></a>

## UAssetDefinition_PCGBuilderSettings::GetAssetClass

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGBuilderSettings.cpp, строка 23 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PCGBuilderSettings::GetAssetClass() const
```

Возвращает результат UPCGBuilderSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает UPCGBuilderSettings::StaticClass()
```

<a id="sym-582690"></a>

## UAssetDefinition_PCGBuilderSettings::GetAssetCategories

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGBuilderSettings.cpp, строка 28 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PCGBuilderSettings::GetAssetCategories() const
```

AST · строки 28–32

```
30 Объявляет — static const FAssetCategoryPath Categories[] = { FPCGEditorCommon::PCGAdvancedAssetCategoryPath };
31 Возвращает Categories
```

<a id="sym-582691"></a>

## UAssetDefinition_PCGBuilderSettings::GetAssetDisplayName

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGBuilderSettings.h, строка 15 · prototype

```
FText UAssetDefinition_PCGBuilderSettings::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582687)

<a id="sym-582692"></a>

## UAssetDefinition_PCGBuilderSettings::GetAssetColor

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGBuilderSettings.h, строка 16 · prototype

```
FLinearColor UAssetDefinition_PCGBuilderSettings::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582688)

<a id="sym-582693"></a>

## UAssetDefinition_PCGBuilderSettings::GetAssetClass

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGBuilderSettings.h, строка 17 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_PCGBuilderSettings::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582689)

<a id="sym-582694"></a>

## UAssetDefinition_PCGBuilderSettings::GetAssetCategories

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGBuilderSettings.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PCGBuilderSettings::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582690)

<a id="sym-582695"></a>

## UAssetDefinition_PCGBuilderSettings::CanLocalize

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGBuilderSettings.h, строка 19 · function

```
FAssetSupportResponse UAssetDefinition_PCGBuilderSettings::CanLocalize(const FAssetData & InAsset) const
```

Возвращает результат FAssetSupportResponse::NotSupported без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает FAssetSupportResponse::NotSupported()
```

<a id="sym-582696"></a>

## UAssetDefinition_PCGComputeSource::GetAssetDisplayName

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGComputeSource.cpp, строка 17 · function

```
FText UAssetDefinition_PCGComputeSource::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "PCG Compute Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает LOCTEXT("DisplayName", "PCG Compute Source")
```

<a id="sym-582697"></a>

## UAssetDefinition_PCGComputeSource::GetAssetColor

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGComputeSource.cpp, строка 22 · function

```
FLinearColor UAssetDefinition_PCGComputeSource::GetAssetColor() const
```

AST · строки 22–25

```
24 Возвращает FColor::Orange
```

<a id="sym-582698"></a>

## UAssetDefinition_PCGComputeSource::GetAssetClass

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGComputeSource.cpp, строка 27 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PCGComputeSource::GetAssetClass() const
```

Возвращает результат UPCGComputeSource::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает UPCGComputeSource::StaticClass()
```

<a id="sym-582699"></a>

## UAssetDefinition_PCGComputeSource::GetAssetCategories

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGComputeSource.cpp, строка 32 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PCGComputeSource::GetAssetCategories() const
```

AST · строки 32–36

```
34 Объявляет — static const FAssetCategoryPath Categories[] = { FPCGEditorCommon::PCGAdvancedAssetCategoryPath };
35 Возвращает Categories
```

<a id="sym-582700"></a>

## UAssetDefinition_PCGComputeSource::PerformAssetDiff

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGComputeSource.cpp, строка 38 · function

```
EAssetCommandResult UAssetDefinition_PCGComputeSource::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

AST · строки 38–86

```
40 Объявляет — const UPCGComputeSource* OldSource = Cast<UPCGComputeSource>(DiffArgs.OldAsset);
41 Объявляет — const UPCGComputeSource* NewSource = Cast<UPCGComputeSource>(DiffArgs.NewAsset);
42 Если (OldSource == nullptr && NewSource == nullptr)
44   Возвращает EAssetCommandResult::Unhandled
48 Объявляет — FString OldTextFilename;
50 Объявляет — const FString AssetName = OldSource ? OldSource->GetName() : TEXT("empty");
52 Если (DiffArgs.OldRevision.Changelist != -1)
54   Записывает в OldTextFilename значение FPaths::ConvertRelativePathToFull(FString::Printf(TEXT("%s%s-%d.txt"), *FPaths::DiffDir(), *AssetName, DiffArgs.OldRevision.Changelist))
56 Иначе
58   Записывает в OldTextFilename значение FPaths::ConvertRelativePathToFull(FString::Printf(TEXT("%s%s-A.txt"), *FPaths::DiffDir(), *AssetName))
62 Объявляет — FString NewTextFilename;
64 Объявляет — const FString AssetName = NewSource ? NewSource->GetName() : TEXT("empty");
66 Если (DiffArgs.NewRevision.Changelist != -1)
68   Записывает в NewTextFilename значение FPaths::ConvertRelativePathToFull(FString::Printf(TEXT("%s%s-%d.txt"), *FPaths::DiffDir(), *AssetName, DiffArgs.NewRevision.Changelist))
70 Иначе
72   Записывает в NewTextFilename значение FPaths::ConvertRelativePathToFull(FString::Printf(TEXT("%s%s-B.txt"), *FPaths::DiffDir(), *AssetName))
77 Вызывает FFileHelper::SaveStringToFile(OldSource ? OldSource->GetSource() : TEXT(""), *OldTextFilename)
78 Вызывает FFileHelper::SaveStringToFile(NewSource ? NewSource->GetSource() : TEXT(""), *NewTextFilename)
81 Объявляет — const FString DiffCommand = GetDefault<UEditorLoadingSavingSettings>()->TextDiffToolPath.FilePath;
82 Объявляет — IAssetTools& AssetTools = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
83 Вызывает AssetTools.CreateDiffProcess(DiffCommand, OldTextFilename, NewTextFilename)
85 Возвращает EAssetCommandResult::Handled
```

<a id="sym-582701"></a>

## UAssetDefinition_PCGComputeSource::GetAssetDisplayName

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGComputeSource.h, строка 15 · prototype

```
FText UAssetDefinition_PCGComputeSource::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582696)

<a id="sym-582702"></a>

## UAssetDefinition_PCGComputeSource::GetAssetColor

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGComputeSource.h, строка 16 · prototype

```
FLinearColor UAssetDefinition_PCGComputeSource::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582697)

<a id="sym-582703"></a>

## UAssetDefinition_PCGComputeSource::GetAssetClass

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGComputeSource.h, строка 17 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_PCGComputeSource::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582698)

<a id="sym-582704"></a>

## UAssetDefinition_PCGComputeSource::GetAssetCategories

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGComputeSource.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PCGComputeSource::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582699)

<a id="sym-582705"></a>

## UAssetDefinition_PCGComputeSource::PerformAssetDiff

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGComputeSource.h, строка 19 · prototype

```
EAssetCommandResult UAssetDefinition_PCGComputeSource::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582700)

<a id="sym-582706"></a>

## UAssetDefinition_PCGGraph::GetAssetDisplayName

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraph.cpp, строка 13 · function

```
FText UAssetDefinition_PCGGraph::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "PCG Graph". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("DisplayName", "PCG Graph")
```

<a id="sym-582707"></a>

## UAssetDefinition_PCGGraph::GetAssetClass

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraph.cpp, строка 18 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PCGGraph::GetAssetClass() const
```

Возвращает результат UPCGGraph::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает UPCGGraph::StaticClass()
```

<a id="sym-582708"></a>

## UAssetDefinition_PCGGraph::OpenAssets

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraph.cpp, строка 23 · function

```
EAssetCommandResult UAssetDefinition_PCGGraph::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 23–27

```
25 Вызывает FPCGEditor::OpenAssets(OpenArgs)
26 Возвращает EAssetCommandResult::Handled
```

<a id="sym-582709"></a>

## UAssetDefinition_PCGGraph::PerformAssetDiff

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraph.cpp, строка 29 · function

```
EAssetCommandResult UAssetDefinition_PCGGraph::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

AST · строки 29–41

```
31 Объявляет — const UPCGGraph* OldGraph = Cast<UPCGGraph>(DiffArgs.OldAsset);
32 Объявляет — const UPCGGraph* NewGraph = Cast<UPCGGraph>(DiffArgs.NewAsset);
34 Если (NewGraph == nullptr && OldGraph == nullptr)
36   Возвращает EAssetCommandResult::Unhandled
39 Вызывает SPCGEditorGraphDiff::CreateDiffWindow(OldGraph, NewGraph, DiffArgs.OldRevision, DiffArgs.NewRevision)
40 Возвращает EAssetCommandResult::Handled
```

<a id="sym-582710"></a>

## UAssetDefinition_PCGGraph::GetAssetDisplayName

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraph.h, строка 15 · prototype

```
FText UAssetDefinition_PCGGraph::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582706)

<a id="sym-582711"></a>

## UAssetDefinition_PCGGraph::GetAssetClass

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraph.h, строка 16 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_PCGGraph::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582707)

<a id="sym-582712"></a>

## UAssetDefinition_PCGGraph::OpenAssets

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraph.h, строка 17 · prototype

```
EAssetCommandResult UAssetDefinition_PCGGraph::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582708)

<a id="sym-582713"></a>

## UAssetDefinition_PCGGraph::PerformAssetDiff

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraph.h, строка 18 · prototype

```
EAssetCommandResult UAssetDefinition_PCGGraph::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582709)

<a id="sym-582714"></a>

## UAssetDefinition_PCGGraphInstance::GetAssetDisplayName

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInstance.cpp, строка 13 · function

```
FText UAssetDefinition_PCGGraphInstance::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "PCG Graph Instance". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("DisplayName", "PCG Graph Instance")
```

<a id="sym-582715"></a>

## UAssetDefinition_PCGGraphInstance::GetAssetColor

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInstance.cpp, строка 18 · function

```
FLinearColor UAssetDefinition_PCGGraphInstance::GetAssetColor() const
```

AST · строки 18–25

```
20 Объявляет — FLinearColor Color = UAssetDefinition_PCGGraphInterface::GetAssetColor();
22 Обновляет Color операцией *= с 0.25f
23 Записывает в Color.A значение 1.0f
24 Возвращает Color
```

<a id="sym-582716"></a>

## UAssetDefinition_PCGGraphInstance::GetAssetClass

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInstance.cpp, строка 27 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PCGGraphInstance::GetAssetClass() const
```

Возвращает результат UPCGGraphInstance::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает UPCGGraphInstance::StaticClass()
```

<a id="sym-582717"></a>

## UAssetDefinition_PCGGraphInstance::PerformAssetDiff

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInstance.cpp, строка 32 · function

```
EAssetCommandResult UAssetDefinition_PCGGraphInstance::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

AST · строки 32–44

```
34 Объявляет — const UPCGGraphInstance* OldGraph = Cast<UPCGGraphInstance>(DiffArgs.OldAsset);
35 Объявляет — const UPCGGraphInstance* NewGraph = Cast<UPCGGraphInstance>(DiffArgs.NewAsset);
37 Если (NewGraph == nullptr && OldGraph == nullptr)
39   Возвращает EAssetCommandResult::Unhandled
42 Вызывает SDetailsDiff::CreateDiffWindow(OldGraph, NewGraph, DiffArgs.OldRevision, DiffArgs.NewRevision, UPCGGraphInstance::StaticClass())
43 Возвращает EAssetCommandResult::Handled
```

<a id="sym-582718"></a>

## UAssetDefinition_PCGGraphInstance::GetAssetDisplayName

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInstance.h, строка 15 · prototype

```
FText UAssetDefinition_PCGGraphInstance::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582714)

<a id="sym-582719"></a>

## UAssetDefinition_PCGGraphInstance::GetAssetColor

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInstance.h, строка 16 · prototype

```
FLinearColor UAssetDefinition_PCGGraphInstance::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582715)

<a id="sym-582720"></a>

## UAssetDefinition_PCGGraphInstance::GetAssetClass

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInstance.h, строка 17 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_PCGGraphInstance::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582716)

<a id="sym-582721"></a>

## UAssetDefinition_PCGGraphInstance::PerformAssetDiff

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInstance.h, строка 18 · prototype

```
EAssetCommandResult UAssetDefinition_PCGGraphInstance::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582717)

<a id="sym-582722"></a>

## UAssetDefinition_PCGGraphInterface::GetAssetDisplayName

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.cpp, строка 35 · function

```
FText UAssetDefinition_PCGGraphInterface::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "PCG Graph Interface". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает LOCTEXT("DisplayName", "PCG Graph Interface")
```

<a id="sym-582723"></a>

## UAssetDefinition_PCGGraphInterface::GetAssetColor

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.cpp, строка 40 · function

```
FLinearColor UAssetDefinition_PCGGraphInterface::GetAssetColor() const
```

AST · строки 40–43

```
42 Возвращает FColor::Turquoise
```

<a id="sym-582724"></a>

## UAssetDefinition_PCGGraphInterface::GetAssetClass

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.cpp, строка 45 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PCGGraphInterface::GetAssetClass() const
```

Возвращает результат UPCGGraphInterface::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает UPCGGraphInterface::StaticClass()
```

<a id="sym-582725"></a>

## UAssetDefinition_PCGGraphInterface::GetAssetCategories

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.cpp, строка 50 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PCGGraphInterface::GetAssetCategories() const
```

AST · строки 50–54

```
52 Объявляет — static const FAssetCategoryPath Categories[] = { FPCGEditorCommon::PCGAssetSubCategoryPath };
53 Возвращает Categories
```

<a id="sym-582726"></a>

## MenuExtension_PCGGraphInterface::ExecuteNewPCGGraphInstance

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.cpp, строка 61 · function

```
void MenuExtension_PCGGraphInterface::ExecuteNewPCGGraphInstance(const FToolMenuContext & MenuContext)
```

AST · строки 61–73

```
63 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext);
65 Вызывает IAssetTools::Get().CreateAssetsFrom<UPCGGraphInterface>( CBContext->LoadSelectedObjects<UPCGGraphInterface>(), UPCGGraphInstance::StaticClass(), TEXT("_Inst"), [](UPCGGraphInterface* SourceObject) { UPCGGraphInstanceFactory* Factory = NewObject<UPCGGraphInstanceFactory>(); Factory->ParentGraph = SourceObject; return Factory; } )
```

<a id="sym-582727"></a>

## MenuExtension_PCGGraphInterface::ExecuteNewPCGGraphInstance::__anon08a131ba0102

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.cpp, строка 67 · function

```
MenuExtension_PCGGraphInterface::ExecuteNewPCGGraphInstance::__anon08a131ba0102(UPCGGraphInterface* SourceObject)
```

Лямбда AST · строки 67–71

```
66 Захват лямбды — []
68 Объявляет — UPCGGraphInstanceFactory* Factory = NewObject<UPCGGraphInstanceFactory>();
69 Записывает в Factory->ParentGraph значение SourceObject
70 Возвращает Factory
```

<a id="sym-582728"></a>

## MenuExtension_PCGGraphInterface::HasGraphParameters

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.cpp, строка 76 · function

```
bool MenuExtension_PCGGraphInterface::HasGraphParameters(const UPCGGraphInterface * GraphInterface)
```

AST · строки 76–80

```
78 Объявляет — const FInstancedPropertyBag* UserParams = GraphInterface ? GraphInterface->GetUserParametersStruct() : nullptr;
79 Возвращает UserParams && UserParams->GetNumPropertiesInBag() > 0
```

<a id="sym-582729"></a>

## MenuExtension_PCGGraphInterface::ShowConfigureAndExecuteDialog

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.cpp, строка 83 · function

```
void MenuExtension_PCGGraphInterface::ShowConfigureAndExecuteDialog(UPCGGraphInterface * GraphInterface,TFunction<void (UPCGGraphInstance *)> OnExecute)
```

AST · строки 83–175

```
85 Вызывает check(GraphInterface)
88 Объявляет — UPCGGraphInstance* TempInstance = NewObject<UPCGGraphInstance>(GetTransientPackage(), NAME_None, RF_Transient);
90 Вызывает TempInstance->AddToRoot()
91 Вызывает TempInstance->SetGraph(GraphInterface)
94 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
95 Объявляет — FDetailsViewArgs DetailsViewArgs;
96 Записывает в DetailsViewArgs.bAllowSearch значение false
97 Записывает в DetailsViewArgs.bHideSelectionTip значение true
98 Записывает в DetailsViewArgs.bLockable значение false
99 Записывает в DetailsViewArgs.bShowScrollBar значение true
101 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
102 Вызывает DetailsView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateLambda([](const FPropertyAndParent& PropertyAndParent) -> bool { return PropertyAndParent.Property.GetFName() != GET_MEMBER_NAME_CHECKED(UPCGGraphInstance, Graph); }))
106 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UPCGGraphInstance::StaticClass(), DetailsView->GetGenericLayoutDetailsDelegate())
107 Вызывает DetailsView->SetObject(TempInstance)
108 Вызывает DetailsView->SetRootExpansionStates(/*bExpand=*/true, /*bRecurse=*/false)
110 Объявляет — bool bShouldExecute = false;
112 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(FText::Format(LOCTEXT("ConfigureAndExecuteTitle", "Configure: {0}"), GraphInterface->GetDisplayName())) .ClientSize(FVector2D(500, 400)) .SizingRule(ESizingRule::UserSized) .SupportsMinimize(false) .SupportsMaximize(false) .AutoCenter(EAutoCenter::PreferredWorkArea);
120 Вызывает Window->SetContent( SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.f) [ StaticCastSharedRef<SWidget>(DetailsView) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(FMargin(8.f, 4.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4.f, 0.f)) [ SNew(SButton) .Text(LOCTEXT("ExecuteButton", "Execute")) .OnClicked_Lambda([&bShouldExecute, WeakWindow = TWeakPtr<SWindow>(Window)]() -> FReply { bShouldExecute = true; if (TSharedPtr<SWindow> PinnedWindow = WeakWindow.Pin()) { PinnedWindow->RequestDestroyWindow(); } return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4.f, 0.f)) [ SNew(SButton) .Text(LOCTEXT("CancelButton", "Cancel")) .OnClicked_Lambda([WeakWindow = TWeakPtr<SWindow>(Window)]() -> FReply { if (TSharedPtr<SWindow> PinnedWindow = WeakWindow.Pin()) { PinnedWindow->RequestDestroyWindow(); } return FReply::Handled(); }) ] ] )
167 Вызывает FSlateApplication::Get().AddModalWindow(Window, FSlateApplication::Get().GetActiveTopLevelWindow())
169 Если (bShouldExecute)
171   Вызывает OnExecute(TempInstance)
174 Вызывает TempInstance->RemoveFromRoot()
```

<a id="sym-582730"></a>

## MenuExtension_PCGGraphInterface::ShowConfigureAndExecuteDialog::__anon08a131ba0202

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.cpp, строка 103 · function

```
bool MenuExtension_PCGGraphInterface::ShowConfigureAndExecuteDialog::__anon08a131ba0202(const FPropertyAndParent& PropertyAndParent)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — []
104 Возвращает PropertyAndParent.Property.GetFName() != GET_MEMBER_NAME_CHECKED(UPCGGraphInstance, Graph)
```

<a id="sym-582731"></a>

## MenuExtension_PCGGraphInterface::ShowConfigureAndExecuteDialog::__anon08a131ba0302

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.cpp, строка 140 · function

```
FReply MenuExtension_PCGGraphInterface::ShowConfigureAndExecuteDialog::__anon08a131ba0302()
```

Лямбда AST · строки 140–147

```
139 Захват лямбды — [&bShouldExecute, WeakWindow = TWeakPtr<SWindow>(Window)]
141 Записывает в bShouldExecute значение true
142 Если (TSharedPtr<SWindow> PinnedWindow = WeakWindow.Pin())
144   Вызывает PinnedWindow->RequestDestroyWindow()
146 Возвращает FReply::Handled()
```

<a id="sym-582732"></a>

## MenuExtension_PCGGraphInterface::ShowConfigureAndExecuteDialog::__anon08a131ba0402

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.cpp, строка 156 · function

```
FReply MenuExtension_PCGGraphInterface::ShowConfigureAndExecuteDialog::__anon08a131ba0402()
```

Лямбда AST · строки 156–162

```
155 Захват лямбды — [WeakWindow = TWeakPtr<SWindow>(Window)]
157 Если (TSharedPtr<SWindow> PinnedWindow = WeakWindow.Pin())
159   Вызывает PinnedWindow->RequestDestroyWindow()
161 Возвращает FReply::Handled()
```

<a id="sym-582733"></a>

## MenuExtension_PCGGraphInterface::__anon08a131ba0502

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.cpp, строка 177 · function

```
MenuExtension_PCGGraphInterface::__anon08a131ba0502
```

Лямбда AST · строки 177–360

```
177 Захват лямбды — []
178 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UPCGGraphInterface::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const TAttribute<FText> Label = LOCTEXT("PCGGraph_NewInstance", "Create PCG Graph Instance"); const TAttribute<FText> ToolTip = LOCTEXT("PCGGraph_NewInstanceToolTip", "Creates a parameterized PCG graph using this graph as a base."); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewPCGGraphInstance); InSection.AddMenuEntry("PCGGraph_NewInstance", Label, ToolTip, FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "ClassIcon.PCGGraphInstance"), UIAction); })); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection); if (!CBContext) { return; } TArray<FAssetData> AssetGraphs; TArray<FAssetData> LevelGraphs; auto GetGraphsByType = [CBContext](EPCGGraphUsage Usage) { TArray<FAssetData> Graphs; Algo::CopyIf(CBContext->SelectedAssets, Graphs, [Usage](const FAssetData& InAsset) { bool bTagValue = false; return InAsset.IsInstanceOf<UPCGGraphInterface>() && InAsset.GetTagValue(GET_MEMBER_NAME_CHECKED(UPCGGraphInterface, bExposeGenerationInAssetExplorer), bTagValue) && bTagValue && UPCGGraphInterface::GetGraphUsage(InAsset) == Usage; }); return Graphs; }; AssetGraphs = GetGraphsByType(EPCGGraphUsage::Asset); LevelGraphs = GetGraphsByType(EPCGGraphUsage::Level); // When exactly one asset is selected, check whether it has parameters to offer the configure option. // TODO: Loading the asset at menu-build time to check for parameters - revisit if this proves too slow for large unloaded assets. const bool bShowConfigureInstance = CBContext->SelectedAssets.Num() == 1 && (!AssetGraphs.IsEmpty() || !LevelGraphs.IsEmpty()) && HasGraphParameters(Cast<UPCGGraphInterface>(CBContext->SelectedAssets[0].GetAsset())); const FSlateIcon Icon = FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "ClassIcon.PCGGraph"); auto AddMenuEntry = [bShowConfigureInstance, &InSection, &Icon](FName SubmenuName, const TAttribute<FText>& Label, const TAttribute<FText>& ToolTip, auto&& ExecuteGraphs, auto&& ConfigureAndExecuteGraph) { if (bShowConfigureInstance) { FToolMenuEntry& SubMenuEntry = InSection.AddSubMenu( SubmenuName, Label, ToolTip, FNewToolMenuDelegate::CreateLambda([ExecuteGraphs, ConfigureAndExecuteGraph](UToolMenu* SubMenu) { FToolMenuSection& SubSection = SubMenu->FindOrAddSection(NAME_None); FToolUIAction GenerateAction; GenerateAction.ExecuteAction.BindLambda(ExecuteGraphs); SubSection.AddMenuEntry( "GenerateStandaloneGraphsDirect", LOCTEXT("GenerateLabel", "Generate"), LOCTEXT("GenerateToolTip", "Generate the graph immediately."), FSlateIcon(), GenerateAction); FToolUIAction ConfigureAction; ConfigureAction.ExecuteAction.BindLambda(ConfigureAndExecuteGraph); SubSection.AddMenuEntry( "ConfigureAndGenerateStandaloneGraph", LOCTEXT("ConfigureAndGenerateLabel", "Configure and Generate..."), LOCTEXT("ConfigureAndGenerateToolTip", "Configure graph parameters before generating."), FSlateIcon(), ConfigureAction); })); SubMenuEntry.Icon = Icon; } else { FToolUIAction UIAction; UIAction.ExecuteAction.BindLambda(ExecuteGraphs); InSection.AddMenuEntry(SubmenuName, Label, ToolTip, Icon, UIAction); } }; if(!AssetGraphs.IsEmpty()) { auto ExecuteAssetGraphs = [AssetGraphs](const FToolMenuContext&) { if (UPCGEngineSubsystem* EngineSubsystem = UPCGEngineSubsystem::Get()) { for (const FAssetData& AssetData : AssetGraphs) { if (UPCGGraphInterface* GraphInterface = Cast<UPCGGraphInterface>(AssetData.GetAsset())) { IPCGBaseSubsystem::CreateExecutionSource<UPCGDefaultExecutionSource>({ .GraphInterface = GraphInterface, .bFireAndForgetExecution = true }); } } } }; auto ConfigureAndExecuteAssetGraph = [AssetGraphs](const FToolMenuContext&) { if (UPCGEngineSubsystem* EngineSubsystem = UPCGEngineSubsystem::Get(); EngineSubsystem && AssetGraphs.Num() == 1) { if (UPCGGraphInterface* GraphInterface = Cast<UPCGGraphInterface>(AssetGraphs[0].GetAsset())) { ShowConfigureAndExecuteDialog(GraphInterface, [](UPCGGraphInstance* TemporaryInstance) { IPCGBaseSubsystem::CreateExecutionSource<UPCGDefaultExecutionSource>({ .GraphInterface = TemporaryInstance, .bFireAndForgetExecution = true }); }); } } }; const TAttribute<FText> Label = LOCTEXT("GenerateAssetGraphsMenuLabel", "Generate Asset Graph(s)"); const TAttribute<FText> ToolTip = LOCTEXT("GenerateAssetGraphsMenuToolTip", "Will generate every asset graph in the selection."); AddMenuEntry("GenerateAssetGraphsMenu", Label, ToolTip, ExecuteAssetGraphs, ConfigureAndExecuteAssetGraph); } if (UPCGSubsystem* Subsystem = UPCGSubsystem::GetSubsystemForCurrentWorld(); Subsystem && !LevelGraphs.IsEmpty()) { auto ExecuteLevelGraphs = [LevelGraphs](const FToolMenuContext&) { UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld(); if (!PCGSubsystem) { return; } for (const FAssetData& AssetData : LevelGraphs) { ensure(UPCGGraphInterface::GetGraphUsage(AssetData) == EPCGGraphUsage::Level); if (UPCGGraphInterface* GraphInterface = Cast<UPCGGraphInterface>(AssetData.GetAsset())) { FPCGDefaultWorldObjectExecutionSourceParams Params; Params.GraphInterface = GraphInterface; Params.WorldObject = PCGSubsystem; Params.bFireAndForgetExecution = true; IPCGBaseSubsystem::CreateExecutionSource<UPCGDefaultWorldObjectExecutionSource>(Params); } } }; auto ConfigureAndExecuteLevelGraph = [LevelGraphs](const FToolMenuContext&) { UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld(); if (!PCGSubsystem || LevelGraphs.Num() != 1) { return; } ensure(UPCGGraphInterface::GetGraphUsage(LevelGraphs[0]) == EPCGGraphUsage::Level); if (UPCGGraphInterface* GraphInterface = Cast<UPCGGraphInterface>(LevelGraphs[0].GetAsset())) { ShowConfigureAndExecuteDialog(GraphInterface, [PCGSubsystem](UPCGGraphInstance* TemporaryInstance) { FPCGDefaultWorldObjectExecutionSourceParams Params; Params.GraphInterface = TemporaryInstance; Params.WorldObject = PCGSubsystem; Params.bFireAndForgetExecution = true; IPCGBaseSubsystem::CreateExecutionSource<UPCGDefaultWorldObjectExecutionSource>(Params); }); } }; const TAttribute<FText> Label = LOCTEXT("GenerateGraphInWorldMenuLabel", "Runs Graph(s) in Current World"); const TAttribute<FText> ToolTip = LOCTEXT("GenerateGraphInWorldMenuToolTip", "Will generate the graph(s) in the world context."); AddMenuEntry("GenerateGraphInWorld", Label, ToolTip, ExecuteLevelGraphs, ConfigureAndExecuteLevelGraph); } })); }))
```

<a id="sym-582734"></a>

## MenuExtension_PCGGraphInterface::__anon08a131ba0502::__anon08a131ba0602

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.cpp, строка 179 · function

```
MenuExtension_PCGGraphInterface::__anon08a131ba0502::__anon08a131ba0602()
```

Лямбда AST · строки 179–359

```
178 Захват лямбды — []
180 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
181 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UPCGGraphInterface::StaticClass());
183 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
184 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const TAttribute<FText> Label = LOCTEXT("PCGGraph_NewInstance", "Create PCG Graph Instance"); const TAttribute<FText> ToolTip = LOCTEXT("PCGGraph_NewInstanceToolTip", "Creates a parameterized PCG graph using this graph as a base."); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewPCGGraphInstance); InSection.AddMenuEntry("PCGGraph_NewInstance", Label, ToolTip, FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "ClassIcon.PCGGraphInstance"), UIAction); }))
193 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection); if (!CBContext) { return; } TArray<FAssetData> AssetGraphs; TArray<FAssetData> LevelGraphs; auto GetGraphsByType = [CBContext](EPCGGraphUsage Usage) { TArray<FAssetData> Graphs; Algo::CopyIf(CBContext->SelectedAssets, Graphs, [Usage](const FAssetData& InAsset) { bool bTagValue = false; return InAsset.IsInstanceOf<UPCGGraphInterface>() && InAsset.GetTagValue(GET_MEMBER_NAME_CHECKED(UPCGGraphInterface, bExposeGenerationInAssetExplorer), bTagValue) && bTagValue && UPCGGraphInterface::GetGraphUsage(InAsset) == Usage; }); return Graphs; }; AssetGraphs = GetGraphsByType(EPCGGraphUsage::Asset); LevelGraphs = GetGraphsByType(EPCGGraphUsage::Level); // When exactly one asset is selected, check whether it has parameters to offer the configure option. // TODO: Loading the asset at menu-build time to check for parameters - revisit if this proves too slow for large unloaded assets. const bool bShowConfigureInstance = CBContext->SelectedAssets.Num() == 1 && (!AssetGraphs.IsEmpty() || !LevelGraphs.IsEmpty()) && HasGraphParameters(Cast<UPCGGraphInterface>(CBContext->SelectedAssets[0].GetAsset())); const FSlateIcon Icon = FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "ClassIcon.PCGGraph"); auto AddMenuEntry = [bShowConfigureInstance, &InSection, &Icon](FName SubmenuName, const TAttribute<FText>& Label, const TAttribute<FText>& ToolTip, auto&& ExecuteGraphs, auto&& ConfigureAndExecuteGraph) { if (bShowConfigureInstance) { FToolMenuEntry& SubMenuEntry = InSection.AddSubMenu( SubmenuName, Label, ToolTip, FNewToolMenuDelegate::CreateLambda([ExecuteGraphs, ConfigureAndExecuteGraph](UToolMenu* SubMenu) { FToolMenuSection& SubSection = SubMenu->FindOrAddSection(NAME_None); FToolUIAction GenerateAction; GenerateAction.ExecuteAction.BindLambda(ExecuteGraphs); SubSection.AddMenuEntry( "GenerateStandaloneGraphsDirect", LOCTEXT("GenerateLabel", "Generate"), LOCTEXT("GenerateToolTip", "Generate the graph immediately."), FSlateIcon(), GenerateAction); FToolUIAction ConfigureAction; ConfigureAction.ExecuteAction.BindLambda(ConfigureAndExecuteGraph); SubSection.AddMenuEntry( "ConfigureAndGenerateStandaloneGraph", LOCTEXT("ConfigureAndGenerateLabel", "Configure and Generate..."), LOCTEXT("ConfigureAndGenerateToolTip", "Configure graph parameters before generating."), FSlateIcon(), ConfigureAction); })); SubMenuEntry.Icon = Icon; } else { FToolUIAction UIAction; UIAction.ExecuteAction.BindLambda(ExecuteGraphs); InSection.AddMenuEntry(SubmenuName, Label, ToolTip, Icon, UIAction); } }; if(!AssetGraphs.IsEmpty()) { auto ExecuteAssetGraphs = [AssetGraphs](const FToolMenuContext&) { if (UPCGEngineSubsystem* EngineSubsystem = UPCGEngineSubsystem::Get()) { for (const FAssetData& AssetData : AssetGraphs) { if (UPCGGraphInterface* GraphInterface = Cast<UPCGGraphInterface>(AssetData.GetAsset())) { IPCGBaseSubsystem::CreateExecutionSource<UPCGDefaultExecutionSource>({ .GraphInterface = GraphInterface, .bFireAndForgetExecution = true }); } } } }; auto ConfigureAndExecuteAssetGraph = [AssetGraphs](const FToolMenuContext&) { if (UPCGEngineSubsystem* EngineSubsystem = UPCGEngineSubsystem::Get(); EngineSubsystem && AssetGraphs.Num() == 1) { if (UPCGGraphInterface* GraphInterface = Cast<UPCGGraphInterface>(AssetGraphs[0].GetAsset())) { ShowConfigureAndExecuteDialog(GraphInterface, [](UPCGGraphInstance* TemporaryInstance) { IPCGBaseSubsystem::CreateExecutionSource<UPCGDefaultExecutionSource>({ .GraphInterface = TemporaryInstance, .bFireAndForgetExecution = true }); }); } } }; const TAttribute<FText> Label = LOCTEXT("GenerateAssetGraphsMenuLabel", "Generate Asset Graph(s)"); const TAttribute<FText> ToolTip = LOCTEXT("GenerateAssetGraphsMenuToolTip", "Will generate every asset graph in the selection."); AddMenuEntry("GenerateAssetGraphsMenu", Label, ToolTip, ExecuteAssetGraphs, ConfigureAndExecuteAssetGraph); } if (UPCGSubsystem* Subsystem = UPCGSubsystem::GetSubsystemForCurrentWorld(); Subsystem && !LevelGraphs.IsEmpty()) { auto ExecuteLevelGraphs = [LevelGraphs](const FToolMenuContext&) { UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld(); if (!PCGSubsystem) { return; } for (const FAssetData& AssetData : LevelGraphs) { ensure(UPCGGraphInterface::GetGraphUsage(AssetData) == EPCGGraphUsage::Level); if (UPCGGraphInterface* GraphInterface = Cast<UPCGGraphInterface>(AssetData.GetAsset())) { FPCGDefaultWorldObjectExecutionSourceParams Params; Params.GraphInterface = GraphInterface; Params.WorldObject = PCGSubsystem; Params.bFireAndForgetExecution = true; IPCGBaseSubsystem::CreateExecutionSource<UPCGDefaultWorldObjectExecutionSource>(Params); } } }; auto ConfigureAndExecuteLevelGraph = [LevelGraphs](const FToolMenuContext&) { UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld(); if (!PCGSubsystem || LevelGraphs.Num() != 1) { return; } ensure(UPCGGraphInterface::GetGraphUsage(LevelGraphs[0]) == EPCGGraphUsage::Level); if (UPCGGraphInterface* GraphInterface = Cast<UPCGGraphInterface>(LevelGraphs[0].GetAsset())) { ShowConfigureAndExecuteDialog(GraphInterface, [PCGSubsystem](UPCGGraphInstance* TemporaryInstance) { FPCGDefaultWorldObjectExecutionSourceParams Params; Params.GraphInterface = TemporaryInstance; Params.WorldObject = PCGSubsystem; Params.bFireAndForgetExecution = true; IPCGBaseSubsystem::CreateExecutionSource<UPCGDefaultWorldObjectExecutionSource>(Params); }); } }; const TAttribute<FText> Label = LOCTEXT("GenerateGraphInWorldMenuLabel", "Runs Graph(s) in Current World"); const TAttribute<FText> ToolTip = LOCTEXT("GenerateGraphInWorldMenuToolTip", "Will generate the graph(s) in the world context."); AddMenuEntry("GenerateGraphInWorld", Label, ToolTip, ExecuteLevelGraphs, ConfigureAndExecuteLevelGraph); } }))
```

<a id="sym-582735"></a>

## MenuExtension_PCGGraphInterface::__anon08a131ba0502::__anon08a131ba0602::__anon08a131ba0702

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.cpp, строка 185 · function

```
MenuExtension_PCGGraphInterface::__anon08a131ba0502::__anon08a131ba0602::__anon08a131ba0702(FToolMenuSection& InSection)
```

Лямбда AST · строки 185–191

```
184 Захват лямбды — []
186 Объявляет — const TAttribute<FText> Label = LOCTEXT("PCGGraph_NewInstance", "Create PCG Graph Instance");
187 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("PCGGraph_NewInstanceToolTip", "Creates a parameterized PCG graph using this graph as a base.");
188 Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&ExecuteNewPCGGraphInstance);
190 Вызывает InSection.AddMenuEntry("PCGGraph_NewInstance", Label, ToolTip, FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "ClassIcon.PCGGraphInstance"), UIAction)
```

<a id="sym-582736"></a>

## MenuExtension_PCGGraphInterface::__anon08a131ba0502::__anon08a131ba0602::__anon08a131ba0802

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.cpp, строка 194 · function

```
MenuExtension_PCGGraphInterface::__anon08a131ba0502::__anon08a131ba0602::__anon08a131ba0802(FToolMenuSection& InSection)
```

Лямбда AST · строки 194–358

```
193 Захват лямбды — []
195 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection);
196 Если (!CBContext)
198   Завершает вызов без значения
201 Объявляет — TArray<FAssetData> AssetGraphs;
202 Объявляет — TArray<FAssetData> LevelGraphs;
204 Объявляет — auto GetGraphsByType = [CBContext](EPCGGraphUsage Usage) { TArray<FAssetData> Graphs; Algo::CopyIf(CBContext->SelectedAssets, Graphs, [Usage](const FAssetData& InAsset) { bool bTagValue = false; return InAsset.IsInstanceOf<UPCGGraphInterface>() && InAsset.GetTagValue(GET_MEMBER_NAME_CHECKED(UPCGGraphInterface, bExposeGenerationInAssetExplorer), bTagValue) && bTagValue && UPCGGraphInterface::GetGraphUsage(InAsset) == Usage; }); return Graphs; };
219 Записывает в AssetGraphs значение GetGraphsByType(EPCGGraphUsage::Asset)
220 Записывает в LevelGraphs значение GetGraphsByType(EPCGGraphUsage::Level)
224 Объявляет — const bool bShowConfigureInstance = CBContext->SelectedAssets.Num() == 1 && (!AssetGraphs.IsEmpty() || !LevelGraphs.IsEmpty()) && HasGraphParameters(Cast<UPCGGraphInterface>(CBContext->SelectedAssets[0].GetAsset()));
225 Объявляет — const FSlateIcon Icon = FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "ClassIcon.PCGGraph");
227 Объявляет — auto AddMenuEntry = [bShowConfigureInstance, &InSection, &Icon](FName SubmenuName, const TAttribute<FText>& Label, const TAttribute<FText>& ToolTip, auto&& ExecuteGraphs, auto&& ConfigureAndExecuteGraph) { if (bShowConfigureInstance) { FToolMenuEntry& SubMenuEntry = InSection.AddSubMenu( SubmenuName, Label, ToolTip, FNewToolMenuDelegate::CreateLambda([ExecuteGraphs, ConfigureAndExecuteGraph](UToolMenu* SubMenu) { FToolMenuSection& SubSection = SubMenu->FindOrAddSection(NAME_None); FToolUIAction GenerateAction; GenerateAction.ExecuteAction.BindLambda(ExecuteGraphs); SubSection.AddMenuEntry( "GenerateStandaloneGraphsDirect", LOCTEXT("GenerateLabel", "Generate"), LOCTEXT("GenerateToolTip", "Generate the graph immediately."), FSlateIcon(), GenerateAction); FToolUIAction ConfigureAction; ConfigureAction.ExecuteAction.BindLambda(ConfigureAndExecuteGraph); SubSection.AddMenuEntry( "ConfigureAndGenerateStandaloneGraph", LOCTEXT("ConfigureAndGenerateLabel", "Configure and Generate..."), LOCTEXT("ConfigureAndGenerateToolTip", "Configure graph parameters before generating."), FSlateIcon(), ConfigureAction); })); SubMenuEntry.Icon = Icon; } else { FToolUIAction UIAction; UIAction.ExecuteAction.BindLambda(ExecuteGraphs); InSection.AddMenuEntry(SubmenuName, Label, ToolTip, Icon, UIAction); } };
269 Если (!AssetGraphs.IsEmpty())
271   Объявляет — auto ExecuteAssetGraphs = [AssetGraphs](const FToolMenuContext&) { if (UPCGEngineSubsystem* EngineSubsystem = UPCGEngineSubsystem::Get()) { for (const FAssetData& AssetData : AssetGraphs) { if (UPCGGraphInterface* GraphInterface = Cast<UPCGGraphInterface>(AssetData.GetAsset())) { IPCGBaseSubsystem::CreateExecutionSource<UPCGDefaultExecutionSource>({ .GraphInterface = GraphInterface, .bFireAndForgetExecution = true }); } } } };
285   Объявляет — auto ConfigureAndExecuteAssetGraph = [AssetGraphs](const FToolMenuContext&) { if (UPCGEngineSubsystem* EngineSubsystem = UPCGEngineSubsystem::Get(); EngineSubsystem && AssetGraphs.Num() == 1) { if (UPCGGraphInterface* GraphInterface = Cast<UPCGGraphInterface>(AssetGraphs[0].GetAsset())) { ShowConfigureAndExecuteDialog(GraphInterface, [](UPCGGraphInstance* TemporaryInstance) { IPCGBaseSubsystem::CreateExecutionSource<UPCGDefaultExecutionSource>({ .GraphInterface = TemporaryInstance, .bFireAndForgetExecution = true }); }); } } };
299   Объявляет — const TAttribute<FText> Label = LOCTEXT("GenerateAssetGraphsMenuLabel", "Generate Asset Graph(s)");
300   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("GenerateAssetGraphsMenuToolTip", "Will generate every asset graph in the selection.");
302   Вызывает AddMenuEntry("GenerateAssetGraphsMenu", Label, ToolTip, ExecuteAssetGraphs, ConfigureAndExecuteAssetGraph)
305 Если (UPCGSubsystem* Subsystem = UPCGSubsystem::GetSubsystemForCurrentWorld(); Subsystem && !LevelGraphs.IsEmpty())
307   Объявляет — auto ExecuteLevelGraphs = [LevelGraphs](const FToolMenuContext&) { UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld(); if (!PCGSubsystem) { return; } for (const FAssetData& AssetData : LevelGraphs) { ensure(UPCGGraphInterface::GetGraphUsage(AssetData) == EPCGGraphUsage::Level); if (UPCGGraphInterface* GraphInterface = Cast<UPCGGraphInterface>(AssetData.GetAsset())) { FPCGDefaultWorldObjectExecutionSourceParams Params; Params.GraphInterface = GraphInterface; Params.WorldObject = PCGSubsystem; Params.bFireAndForgetExecution = true; IPCGBaseSubsystem::CreateExecutionSource<UPCGDefaultWorldObjectExecutionSource>(Params); } } };
330   Объявляет — auto ConfigureAndExecuteLevelGraph = [LevelGraphs](const FToolMenuContext&) { UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld(); if (!PCGSubsystem || LevelGraphs.Num() != 1) { return; } ensure(UPCGGraphInterface::GetGraphUsage(LevelGraphs[0]) == EPCGGraphUsage::Level); if (UPCGGraphInterface* GraphInterface = Cast<UPCGGraphInterface>(LevelGraphs[0].GetAsset())) { ShowConfigureAndExecuteDialog(GraphInterface, [PCGSubsystem](UPCGGraphInstance* TemporaryInstance) { FPCGDefaultWorldObjectExecutionSourceParams Params; Params.GraphInterface = TemporaryInstance; Params.WorldObject = PCGSubsystem; Params.bFireAndForgetExecution = true; IPCGBaseSubsystem::CreateExecutionSource<UPCGDefaultWorldObjectExecutionSource>(Params); }); } };
353   Объявляет — const TAttribute<FText> Label = LOCTEXT("GenerateGraphInWorldMenuLabel", "Runs Graph(s) in Current World");
354   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("GenerateGraphInWorldMenuToolTip", "Will generate the graph(s) in the world context.");
356   Вызывает AddMenuEntry("GenerateGraphInWorld", Label, ToolTip, ExecuteLevelGraphs, ConfigureAndExecuteLevelGraph)
```

<a id="sym-582737"></a>

## MenuExtension_PCGGraphInterface::__anon08a131ba0502::__anon08a131ba0602::__anon08a131ba0802::__anon08a131ba0902

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.cpp, строка 205 · function

```
MenuExtension_PCGGraphInterface::__anon08a131ba0502::__anon08a131ba0602::__anon08a131ba0802::__anon08a131ba0902(EPCGGraphUsage Usage)
```

Лямбда AST · строки 205–217

```
204 Захват лямбды — [CBContext]
206 Объявляет — TArray<FAssetData> Graphs;
207 Вызывает Algo::CopyIf(CBContext->SelectedAssets, Graphs, [Usage](const FAssetData& InAsset) { bool bTagValue = false; return InAsset.IsInstanceOf<UPCGGraphInterface>() && InAsset.GetTagValue(GET_MEMBER_NAME_CHECKED(UPCGGraphInterface, bExposeGenerationInAssetExplorer), bTagValue) && bTagValue && UPCGGraphInterface::GetGraphUsage(InAsset) == Usage; })
216 Возвращает Graphs
```

<a id="sym-582738"></a>

## MenuExtension_PCGGraphInterface::__anon08a131ba0502::__anon08a131ba0602::__anon08a131ba0802::__anon08a131ba0902::__anon08a131ba0a02

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.cpp, строка 208 · function

```
MenuExtension_PCGGraphInterface::__anon08a131ba0502::__anon08a131ba0602::__anon08a131ba0802::__anon08a131ba0902::__anon08a131ba0a02(const FAssetData& InAsset)
```

Лямбда AST · строки 208–214

```
207 Захват лямбды — [Usage]
209 Объявляет — bool bTagValue = false;
210 Возвращает InAsset.IsInstanceOf<UPCGGraphInterface>() && InAsset.GetTagValue(GET_MEMBER_NAME_CHECKED(UPCGGraphInterface, bExposeGenerationInAssetExplorer), bTagValue) && bTagValue && UPCGGraphInterface::GetGraphUsage(InAsset) == Usage
```

<a id="sym-582739"></a>

## MenuExtension_PCGGraphInterface::__anon08a131ba0502::__anon08a131ba0602::__anon08a131ba0802::__anon08a131ba0b02

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.cpp, строка 228 · function

```
MenuExtension_PCGGraphInterface::__anon08a131ba0502::__anon08a131ba0602::__anon08a131ba0802::__anon08a131ba0b02(FName SubmenuName, const TAttribute<FText>& Label, const TAttribute<FText>& ToolTip, auto&& ExecuteGraphs, auto&& ConfigureAndExecuteGraph)
```

Лямбда AST · строки 228–267

```
227 Захват лямбды — [bShowConfigureInstance, &InSection, &Icon]
229 Если (bShowConfigureInstance)
231   Объявляет — FToolMenuEntry& SubMenuEntry = InSection.AddSubMenu( SubmenuName, Label, ToolTip, FNewToolMenuDelegate::CreateLambda([ExecuteGraphs, ConfigureAndExecuteGraph](UToolMenu* SubMenu) { FToolMenuSection& SubSection = SubMenu->FindOrAddSection(NAME_None); FToolUIAction GenerateAction; GenerateAction.ExecuteAction.BindLambda(ExecuteGraphs); SubSection.AddMenuEntry( "GenerateStandaloneGraphsDirect", LOCTEXT("GenerateLabel", "Generate"), LOCTEXT("GenerateToolTip", "Generate the graph immediately."), FSlateIcon(), GenerateAction); FToolUIAction ConfigureAction; ConfigureAction.ExecuteAction.BindLambda(ConfigureAndExecuteGraph); SubSection.AddMenuEntry( "ConfigureAndGenerateStandaloneGraph", LOCTEXT("ConfigureAndGenerateLabel", "Configure and Generate..."), LOCTEXT("ConfigureAndGenerateToolTip", "Configure graph parameters before generating."), FSlateIcon(), ConfigureAction); }));
259   Записывает в SubMenuEntry.Icon значение Icon
261 Иначе
263   Объявляет — FToolUIAction UIAction;
264   Вызывает UIAction.ExecuteAction.BindLambda(ExecuteGraphs)
265   Вызывает InSection.AddMenuEntry(SubmenuName, Label, ToolTip, Icon, UIAction)
```

<a id="sym-582740"></a>

## MenuExtension_PCGGraphInterface::__anon08a131ba0502::__anon08a131ba0602::__anon08a131ba0802::__anon08a131ba0b02::__anon08a131ba0c02

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.cpp, строка 236 · function

```
MenuExtension_PCGGraphInterface::__anon08a131ba0502::__anon08a131ba0602::__anon08a131ba0802::__anon08a131ba0b02::__anon08a131ba0c02(UToolMenu* SubMenu)
```

Лямбда AST · строки 236–257

```
235 Захват лямбды — [ExecuteGraphs, ConfigureAndExecuteGraph]
237 Объявляет — FToolMenuSection& SubSection = SubMenu->FindOrAddSection(NAME_None);
239 Объявляет — FToolUIAction GenerateAction;
240 Вызывает GenerateAction.ExecuteAction.BindLambda(ExecuteGraphs)
241 Вызывает SubSection.AddMenuEntry( "GenerateStandaloneGraphsDirect", LOCTEXT("GenerateLabel", "Generate"), LOCTEXT("GenerateToolTip", "Generate the graph immediately."), FSlateIcon(), GenerateAction)
248 Объявляет — FToolUIAction ConfigureAction;
249 Вызывает ConfigureAction.ExecuteAction.BindLambda(ConfigureAndExecuteGraph)
251 Вызывает SubSection.AddMenuEntry( "ConfigureAndGenerateStandaloneGraph", LOCTEXT("ConfigureAndGenerateLabel", "Configure and Generate..."), LOCTEXT("ConfigureAndGenerateToolTip", "Configure graph parameters before generating."), FSlateIcon(), ConfigureAction)
```

<a id="sym-582741"></a>

## MenuExtension_PCGGraphInterface::__anon08a131ba0502::__anon08a131ba0602::__anon08a131ba0802::__anon08a131ba0d02

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.cpp, строка 272 · function

```
MenuExtension_PCGGraphInterface::__anon08a131ba0502::__anon08a131ba0602::__anon08a131ba0802::__anon08a131ba0d02(const FToolMenuContext&)
```

Лямбда AST · строки 272–283

```
271 Захват лямбды — [AssetGraphs]
273 Если (UPCGEngineSubsystem* EngineSubsystem = UPCGEngineSubsystem::Get())
275   Перебор — for (const FAssetData& AssetData : AssetGraphs)
277     Если (UPCGGraphInterface* GraphInterface = Cast<UPCGGraphInterface>(AssetData.GetAsset()))
279       Вызывает IPCGBaseSubsystem::CreateExecutionSource<UPCGDefaultExecutionSource>({ .GraphInterface = GraphInterface, .bFireAndForgetExecution = true })
```

<a id="sym-582742"></a>

## MenuExtension_PCGGraphInterface::__anon08a131ba0502::__anon08a131ba0602::__anon08a131ba0802::__anon08a131ba0e02

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.cpp, строка 286 · function

```
MenuExtension_PCGGraphInterface::__anon08a131ba0502::__anon08a131ba0602::__anon08a131ba0802::__anon08a131ba0e02(const FToolMenuContext&)
```

Лямбда AST · строки 286–297

```
285 Захват лямбды — [AssetGraphs]
287 Если (UPCGEngineSubsystem* EngineSubsystem = UPCGEngineSubsystem::Get(); EngineSubsystem && AssetGraphs.Num() == 1)
289   Если (UPCGGraphInterface* GraphInterface = Cast<UPCGGraphInterface>(AssetGraphs[0].GetAsset()))
291     Вызывает ShowConfigureAndExecuteDialog(GraphInterface, [](UPCGGraphInstance* TemporaryInstance) { IPCGBaseSubsystem::CreateExecutionSource<UPCGDefaultExecutionSource>({ .GraphInterface = TemporaryInstance, .bFireAndForgetExecution = true }); })
```

<a id="sym-582743"></a>

## MenuExtension_PCGGraphInterface::__anon08a131ba0502::__anon08a131ba0602::__anon08a131ba0802::__anon08a131ba0e02::__anon08a131ba0f02

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.cpp, строка 292 · function

```
MenuExtension_PCGGraphInterface::__anon08a131ba0502::__anon08a131ba0602::__anon08a131ba0802::__anon08a131ba0e02::__anon08a131ba0f02(UPCGGraphInstance* TemporaryInstance)
```

Лямбда AST · строки 292–294

```
291 Захват лямбды — []
293 Вызывает IPCGBaseSubsystem::CreateExecutionSource<UPCGDefaultExecutionSource>({ .GraphInterface = TemporaryInstance, .bFireAndForgetExecution = true })
```

<a id="sym-582744"></a>

## MenuExtension_PCGGraphInterface::__anon08a131ba0502::__anon08a131ba0602::__anon08a131ba0802::__anon08a131ba1002

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.cpp, строка 308 · function

```
MenuExtension_PCGGraphInterface::__anon08a131ba0502::__anon08a131ba0602::__anon08a131ba0802::__anon08a131ba1002(const FToolMenuContext&)
```

Лямбда AST · строки 308–328

```
307 Захват лямбды — [LevelGraphs]
309 Объявляет — UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld();
310 Если (!PCGSubsystem)
312   Завершает вызов без значения
315 Перебор — for (const FAssetData& AssetData : LevelGraphs)
317   Вызывает ensure(UPCGGraphInterface::GetGraphUsage(AssetData) == EPCGGraphUsage::Level)
318   Если (UPCGGraphInterface* GraphInterface = Cast<UPCGGraphInterface>(AssetData.GetAsset()))
320     Объявляет — FPCGDefaultWorldObjectExecutionSourceParams Params;
321     Записывает в Params.GraphInterface значение GraphInterface
322     Записывает в Params.WorldObject значение PCGSubsystem
323     Записывает в Params.bFireAndForgetExecution значение true
325     Вызывает IPCGBaseSubsystem::CreateExecutionSource<UPCGDefaultWorldObjectExecutionSource>(Params)
```

<a id="sym-582745"></a>

## MenuExtension_PCGGraphInterface::__anon08a131ba0502::__anon08a131ba0602::__anon08a131ba0802::__anon08a131ba1102

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.cpp, строка 331 · function

```
MenuExtension_PCGGraphInterface::__anon08a131ba0502::__anon08a131ba0602::__anon08a131ba0802::__anon08a131ba1102(const FToolMenuContext&)
```

Лямбда AST · строки 331–351

```
330 Захват лямбды — [LevelGraphs]
332 Объявляет — UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld();
333 Если (!PCGSubsystem || LevelGraphs.Num() != 1)
335   Завершает вызов без значения
338 Вызывает ensure(UPCGGraphInterface::GetGraphUsage(LevelGraphs[0]) == EPCGGraphUsage::Level)
339 Если (UPCGGraphInterface* GraphInterface = Cast<UPCGGraphInterface>(LevelGraphs[0].GetAsset()))
341   Вызывает ShowConfigureAndExecuteDialog(GraphInterface, [PCGSubsystem](UPCGGraphInstance* TemporaryInstance) { FPCGDefaultWorldObjectExecutionSourceParams Params; Params.GraphInterface = TemporaryInstance; Params.WorldObject = PCGSubsystem; Params.bFireAndForgetExecution = true; IPCGBaseSubsystem::CreateExecutionSource<UPCGDefaultWorldObjectExecutionSource>(Params); })
```

<a id="sym-582746"></a>

## MenuExtension_PCGGraphInterface::__anon08a131ba0502::__anon08a131ba0602::__anon08a131ba0802::__anon08a131ba1102::__anon08a131ba1202

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.cpp, строка 342 · function

```
MenuExtension_PCGGraphInterface::__anon08a131ba0502::__anon08a131ba0602::__anon08a131ba0802::__anon08a131ba1102::__anon08a131ba1202(UPCGGraphInstance* TemporaryInstance)
```

Лямбда AST · строки 342–349

```
341 Захват лямбды — [PCGSubsystem]
343 Объявляет — FPCGDefaultWorldObjectExecutionSourceParams Params;
344 Записывает в Params.GraphInterface значение TemporaryInstance
345 Записывает в Params.WorldObject значение PCGSubsystem
346 Записывает в Params.bFireAndForgetExecution значение true
348 Вызывает IPCGBaseSubsystem::CreateExecutionSource<UPCGDefaultWorldObjectExecutionSource>(Params)
```

<a id="sym-582747"></a>

## UAssetDefinition_PCGGraphInterface::GetAssetDisplayName

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.h, строка 15 · prototype

```
FText UAssetDefinition_PCGGraphInterface::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582722)

<a id="sym-582748"></a>

## UAssetDefinition_PCGGraphInterface::GetAssetColor

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.h, строка 16 · prototype

```
FLinearColor UAssetDefinition_PCGGraphInterface::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582723)

<a id="sym-582749"></a>

## UAssetDefinition_PCGGraphInterface::GetAssetClass

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.h, строка 17 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_PCGGraphInterface::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582724)

<a id="sym-582750"></a>

## UAssetDefinition_PCGGraphInterface::GetAssetCategories

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGGraphInterface.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PCGGraphInterface::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582725)

<a id="sym-582751"></a>

## UAssetDefinition_PCGSettings::GetAssetDisplayName

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGSettings.cpp, строка 12 · function

```
FText UAssetDefinition_PCGSettings::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "PCG Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает LOCTEXT("DisplayName", "PCG Settings")
```

<a id="sym-582752"></a>

## UAssetDefinition_PCGSettings::GetAssetColor

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGSettings.cpp, строка 17 · function

```
FLinearColor UAssetDefinition_PCGSettings::GetAssetColor() const
```

AST · строки 17–20

```
19 Возвращает FColor::Turquoise
```

<a id="sym-582753"></a>

## UAssetDefinition_PCGSettings::GetAssetClass

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGSettings.cpp, строка 22 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PCGSettings::GetAssetClass() const
```

Возвращает результат UPCGSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает UPCGSettings::StaticClass()
```

<a id="sym-582754"></a>

## UAssetDefinition_PCGSettings::GetAssetCategories

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGSettings.cpp, строка 27 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PCGSettings::GetAssetCategories() const
```

AST · строки 27–31

```
29 Объявляет — static const FAssetCategoryPath Categories[] = { FPCGEditorCommon::PCGAssetCategoryPath };
30 Возвращает Categories
```

<a id="sym-582755"></a>

## UAssetDefinition_PCGSettings::GetAssetDisplayName

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGSettings.h, строка 15 · prototype

```
FText UAssetDefinition_PCGSettings::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582751)

<a id="sym-582756"></a>

## UAssetDefinition_PCGSettings::GetAssetColor

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGSettings.h, строка 16 · prototype

```
FLinearColor UAssetDefinition_PCGSettings::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582752)

<a id="sym-582757"></a>

## UAssetDefinition_PCGSettings::GetAssetClass

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGSettings.h, строка 17 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_PCGSettings::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582753)

<a id="sym-582758"></a>

## UAssetDefinition_PCGSettings::GetAssetCategories

Plugins/PCG/Source/PCGEditor/Private/AssetDefinitions/AssetDefinition_PCGSettings.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PCGSettings::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582754)

<a id="sym-582759"></a>

## UPCGAssetEditorMode::UPCGAssetEditorMode

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/PCGAssetEdMode.cpp, строка 20 · function

```
UPCGAssetEditorMode::UPCGAssetEditorMode()
```

AST · строки 20–28

```
22 Записывает в Info значение FEditorModeInfo( EM_PCGAssetEditorModeId, LOCTEXT("PCGAssetEditorModeDisplayName", "PCG"), FSlateIcon("PCGEditorModeStyle", "PCGEditorModeIcon"), /*InVisibility*/ false )
```

<a id="sym-582760"></a>

## UPCGAssetEditorMode::Enter

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/PCGAssetEdMode.cpp, строка 30 · function

```
void UPCGAssetEditorMode::Enter()
```

AST · строки 30–69

```
32 Вызывает Super::Enter()
34 Объявляет — UInteractiveToolManager* ToolManager = GetToolManager();
35 Если (!ToolManager)
37   Завершает вызов без значения
40 Объявляет — const TObjectPtr<UEditorInteractiveToolsContext> ToolsContext = GetInteractiveToolsContext();
41 Если (!ToolsContext)
43   Завершает вызов без значения
46 Вызывает UE::TransformGizmoUtil::RegisterTransformGizmoContextObject(ToolsContext)
47 Вызывает ToolsContext->SetForceCombinedGizmoMode(true)
50 Вызывает ToolManager->OnToolShutdownRequest.BindLambda([this](UInteractiveToolManager*, UInteractiveTool*, const EToolShutdownType ShutdownType) { if (UEditorInteractiveToolsContext* Context = GetInteractiveToolsContext()) { Context->EndTool(ShutdownType); return true; } return false; })
61 Перебор — for (const TSubclassOf<UPCGAssetEditorInteractiveTool>& ToolClass : FPCGAssetEditorToolRegistry::Get().GetAllToolClasses())
63   Объявляет — UPCGAssetEditorInteractiveToolBuilder* Builder = NewObject<UPCGAssetEditorInteractiveToolBuilder>();
64   Записывает в Builder->ToolClass значение ToolClass
65   Вызывает ToolManager->RegisterToolType(ToolClass->GetName(), Builder)
68 Вызывает ConfigureRealTimeViewportsOverride(/*bEnable=*/true)
```

<a id="sym-582761"></a>

## UPCGAssetEditorMode::Enter::__anone6c710cd0102

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/PCGAssetEdMode.cpp, строка 51 · function

```
UPCGAssetEditorMode::Enter::__anone6c710cd0102(UInteractiveToolManager*, UInteractiveTool*, const EToolShutdownType ShutdownType)
```

Лямбда AST · строки 51–58

```
50 Захват лямбды — [this]
52 Если (UEditorInteractiveToolsContext* Context = GetInteractiveToolsContext())
54   Вызывает Context->EndTool(ShutdownType)
55   Возвращает true
57 Возвращает false
```

<a id="sym-582762"></a>

## UPCGAssetEditorMode::Exit

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/PCGAssetEdMode.cpp, строка 71 · function

```
void UPCGAssetEditorMode::Exit()
```

AST · строки 71–89

```
74 Вызывает ConfigureRealTimeViewportsOverride(/*bEnable=*/false)
76 Если (UInteractiveToolManager* ToolManager = GetToolManager())
78   Вызывает ToolManager->OnToolShutdownRequest.Unbind()
79   Вызывает ToolManager->OnToolPostBuild.RemoveAll(this)
82 Если (const TObjectPtr<UEditorInteractiveToolsContext> ToolsContext = GetInteractiveToolsContext())
84   Вызывает UE::TransformGizmoUtil::DeregisterTransformGizmoContextObject(ToolsContext)
88 Вызывает Super::Exit()
```

<a id="sym-582763"></a>

## UPCGAssetEditorMode::ShouldToolStartBeAllowed

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/PCGAssetEdMode.cpp, строка 91 · function

```
bool UPCGAssetEditorMode::ShouldToolStartBeAllowed(const FString & ToolIdentifier) const
```

AST · строки 91–106

```
94 Если (UInteractiveToolManager* ToolManager = GetToolManager())
96   Если (IsAnyToolActive())
98     Вызывает ToolManager->DisplayMessage( LOCTEXT("ToolAlreadyActive", "Another tool is already active. Complete or cancel the current tool first."), EToolMessageLevel::UserWarning)
101     Возвращает false
105 Возвращает Super::ShouldToolStartBeAllowed(ToolIdentifier)
```

<a id="sym-582764"></a>

## UPCGAssetEditorMode::IsAnyToolActive

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/PCGAssetEdMode.cpp, строка 108 · function

```
bool UPCGAssetEditorMode::IsAnyToolActive() const
```

AST · строки 108–118

```
110 Если (const UInteractiveToolManager* ToolManager = GetToolManager())
112   Возвращает ToolManager->HasAnyActiveTool()
114 Иначе
116   Возвращает false
```

<a id="sym-582765"></a>

## UPCGAssetEditorMode::ConfigureRealTimeViewportsOverride

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/PCGAssetEdMode.cpp, строка 120 · function

```
void UPCGAssetEditorMode::ConfigureRealTimeViewportsOverride(const bool bEnable)
```

AST · строки 120–136

```
122 Если (const FEditorModeTools* ModeManager = GetModeManager())
124   Если (FEditorViewportClient* const FocusedViewport = ModeManager->GetFocusedViewportClient())
126     Если (bEnable)
128       Вызывает FocusedViewport->AddRealtimeOverride(bEnable, LOCTEXT("PCGAssetEditorModeDisplayName", "PCG"))
130     Иначе
132       Вызывает FocusedViewport->RemoveRealtimeOverride(LOCTEXT("PCGAssetEditorModeDisplayName", "PCG"), /*bCheckMissingOverride=*/ false)
```

<a id="sym-582766"></a>

## FPCGAssetEditorToolRegistry::Get

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/PCGAssetEditorToolRegistry.cpp, строка 10 · function

```
FPCGAssetEditorToolRegistry & FPCGAssetEditorToolRegistry::Get()
```

Границы Ctags · строки 10–13

```
12 Возвращает TLazySingleton<FPCGAssetEditorToolRegistry>::Get()
```

<a id="sym-582767"></a>

## FPCGAssetEditorToolRegistry::TearDown

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/PCGAssetEditorToolRegistry.cpp, строка 15 · function

```
void FPCGAssetEditorToolRegistry::TearDown()
```

AST · строки 15–18

```
17 Вызывает TLazySingleton<FPCGAssetEditorToolRegistry>::TearDown()
```

<a id="sym-582768"></a>

## FPCGAssetEditorToolRegistry::RegisterTool

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/PCGAssetEditorToolRegistry.cpp, строка 20 · function

```
void FPCGAssetEditorToolRegistry::RegisterTool(UClass * SettingsClass,TSubclassOf<UPCGAssetEditorInteractiveTool> ToolClass)
```

AST · строки 20–38

```
22 Если (SettingsClass == nullptr)
24   Вызывает UE_LOGF(LogPCGEditor, Fatal, "Settings Class is null")
27 Если (ToolClass == nullptr)
29   Вызывает UE_LOGF(LogPCGEditor, Fatal, "Tool Class is null")
32 Если (const auto FoundToolClass = SettingsToToolMap.Find(TObjectKey<UClass>(SettingsClass)))
34   Вызывает UE_LOGF(LogPCGEditor, Fatal, "Settings Class %ls already registered with Tool %ls", *SettingsClass->GetName(), *((*FoundToolClass)->GetName()))
37 Вызывает SettingsToToolMap.Add(TObjectKey<UClass>(SettingsClass), ToolClass)
```

<a id="sym-582769"></a>

## FPCGAssetEditorToolRegistry::FindToolForSettings

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/PCGAssetEditorToolRegistry.cpp, строка 40 · function

```
const TSubclassOf<UPCGAssetEditorInteractiveTool> * FPCGAssetEditorToolRegistry::FindToolForSettings(const UClass * SettingsClass) const
```

AST · строки 40–52

```
42 Объявляет — const UClass* Class = SettingsClass;
43 Цикл с условием — while (Class && Class != UObject::StaticClass())
45   Если (const TSubclassOf<UPCGAssetEditorInteractiveTool>* Found = SettingsToToolMap.Find(TObjectKey<UClass>(Class)))
47     Возвращает Found
49   Записывает в Class значение Class->GetSuperClass()
51 Возвращает nullptr
```

<a id="sym-582770"></a>

## FPCGAssetEditorToolRegistry::GetAllToolClasses

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/PCGAssetEditorToolRegistry.cpp, строка 54 · function

```
TArray<TSubclassOf<UPCGAssetEditorInteractiveTool>> FPCGAssetEditorToolRegistry::GetAllToolClasses() const
```

AST · строки 54–62

```
56 Объявляет — TSet<TSubclassOf<UPCGAssetEditorInteractiveTool>> Unique;
57 Перебор — for (const TPair<TObjectKey<UClass>, TSubclassOf<UPCGAssetEditorInteractiveTool>>& Pair : SettingsToToolMap)
59   Вызывает Unique.Add(Pair.Value)
61 Возвращает Unique.Array()
```

<a id="sym-582771"></a>

## FPCGAssetEditorToolRegistry::Get

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/PCGAssetEditorToolRegistry.h, строка 17 · prototype

```
FPCGAssetEditorToolRegistry & FPCGAssetEditorToolRegistry::Get()
```

[Разбор связанной реализации](symbols-0583.md#sym-582766)

<a id="sym-582772"></a>

## FPCGAssetEditorToolRegistry::TearDown

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/PCGAssetEditorToolRegistry.h, строка 18 · prototype

```
void FPCGAssetEditorToolRegistry::TearDown()
```

[Разбор связанной реализации](symbols-0583.md#sym-582767)

<a id="sym-582773"></a>

## FPCGAssetEditorToolRegistry::RegisterTool

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/PCGAssetEditorToolRegistry.h, строка 20 · prototype

```
void FPCGAssetEditorToolRegistry::RegisterTool(UClass * SettingsClass,TSubclassOf<UPCGAssetEditorInteractiveTool> ToolClass)
```

[Разбор связанной реализации](symbols-0583.md#sym-582768)

<a id="sym-582774"></a>

## FPCGAssetEditorToolRegistry::FindToolForSettings

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/PCGAssetEditorToolRegistry.h, строка 23 · prototype

```
const TSubclassOf<UPCGAssetEditorInteractiveTool> * FPCGAssetEditorToolRegistry::FindToolForSettings(const UClass * SettingsClass) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582769)

Комментарий исходника

```
Walks the settings class hierarchy; returns null if no tool is registered.
```

<a id="sym-582775"></a>

## FPCGAssetEditorToolRegistry::GetAllToolClasses

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/PCGAssetEditorToolRegistry.h, строка 26 · prototype

```
TArray<TSubclassOf<UPCGAssetEditorInteractiveTool>> FPCGAssetEditorToolRegistry::GetAllToolClasses() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582770)

Комментарий исходника

```
Returns deduplicated list of all registered tool classes, for tool-manager registration.
```

<a id="sym-582776"></a>

## UPCGNodeToolContext::GetExecutionSource

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGAssetEditorInteractiveTool.cpp, строка 15 · function

```
IPCGGraphExecutionSource * UPCGNodeToolContext::GetExecutionSource() const
```

AST · строки 15–18

```
17 Возвращает Cast<IPCGGraphExecutionSource>(ExecutionSourceObject)
```

<a id="sym-582777"></a>

## UPCGAssetEditorInteractiveTool::Setup

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGAssetEditorInteractiveTool.cpp, строка 23 · function

```
void UPCGAssetEditorInteractiveTool::Setup()
```

AST · строки 23–42

```
25 Вызывает Super::Setup()
28 Записывает в ToolSettings значение NewObject<UPCGAssetEditorInteractiveToolSettings>(this)
29 Вызывает AddToolPropertySource(ToolSettings)
32 Записывает в NodeToolContext значение GetToolManager()->GetContextObjectStore()->FindContext<UPCGNodeToolContext>()
33 Вызывает checkf(NodeToolContext, TEXT("Invalid NodeToolContext"))
35 Записывает в ExecutionSource значение NodeToolContext->GetExecutionSource()
36 Вызывает checkf(ExecutionSource, TEXT("Invalid ExecutionSource"))
39 Вызывает GetToolManager()->ConfigureChangeTrackingMode(EToolChangeTrackingMode::NoChangeTracking)
41 Вызывает NodeToolContext->NodeSettings->OnSettingsChangedDelegate.AddUObject(this, &UPCGAssetEditorInteractiveTool::OnNodeSettingsChanged)
```

<a id="sym-582778"></a>

## UPCGAssetEditorInteractiveTool::Shutdown

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGAssetEditorInteractiveTool.cpp, строка 44 · function

```
void UPCGAssetEditorInteractiveTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 44–64

```
46 Если (ShutdownType == EToolShutdownType::Accept || ShutdownType == EToolShutdownType::Completed)
48   Вызывает OnAccept()
50 Иначе
50   Если (ShutdownType == EToolShutdownType::Cancel)
52     Вызывает OnCancel()
55 Если (NodeToolContext)
57   Вызывает NodeToolContext->NodeSettings->OnSettingsChangedDelegate.RemoveAll(this)
60 Записывает в NodeToolContext значение nullptr
61 Записывает в ExecutionSource значение nullptr
63 Вызывает Super::Shutdown(ShutdownType)
```

<a id="sym-582779"></a>

## UPCGAssetEditorInteractiveToolBuilder::CanBuildTool

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGAssetEditorInteractiveTool.cpp, строка 69 · function

```
bool UPCGAssetEditorInteractiveToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 69–74

```
71 Возвращает ToolClass && SceneState.ToolManager && SceneState.ToolManager->GetContextObjectStore()->FindContext<UPCGNodeToolContext>() != nullptr
```

<a id="sym-582780"></a>

## UPCGAssetEditorInteractiveToolBuilder::BuildTool

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGAssetEditorInteractiveTool.cpp, строка 76 · function

```
UInteractiveTool * UPCGAssetEditorInteractiveToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 76–81

```
78 Объявляет — UPCGAssetEditorInteractiveTool* NewTool = NewObject<UPCGAssetEditorInteractiveTool>(SceneState.ToolManager, ToolClass);
79 Вызывает NewTool->PostBuild(SceneState)
80 Возвращает NewTool
```

<a id="sym-582781"></a>

## HPCGCreatePointsHitProxy::DECLARE_HIT_PROXY

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.cpp, строка 43 · prototype

```
HPCGCreatePointsHitProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-582782"></a>

## HPCGCreatePointsHitProxy::HPCGCreatePointsHitProxy

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.cpp, строка 50 · function

```
HPCGCreatePointsHitProxy::HPCGCreatePointsHitProxy(int32 InIndex,FTransform InPointTransform,FBox InBounds,const FPCGSourceDataStorageKey & InStorageKey)
```

AST · строки 50–61

```
56 Инициализирует — : HHitProxy(HPP_UI) , PointIndex(InIndex) , PointTransform(InPointTransform) , PointBounds(InBounds) , StorageKey(InStorageKey)
61 Пустое тело функции.
```

<a id="sym-582783"></a>

## PCGCreatePointsToolHelpers::DrawMeshWireframe

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.cpp, строка 75 · function

```
void PCGCreatePointsToolHelpers::DrawMeshWireframe(FPrimitiveDrawInterface * PDI,const FTransform & Transform,const TArray<uint32> & Indices,const FPositionVertexBuffer * PositionBuffer,const FLinearColor & Color)
```

AST · строки 75–87

```
78 Цикл — for (int32 i = 0; i + 2 < Indices.Num(); i += 3)
80   Объявляет — const FVector P0 = Transform.TransformPosition(FVector(PositionBuffer->VertexPosition(Indices[i])));
81   Объявляет — const FVector P1 = Transform.TransformPosition(FVector(PositionBuffer->VertexPosition(Indices[i + 1])));
82   Объявляет — const FVector P2 = Transform.TransformPosition(FVector(PositionBuffer->VertexPosition(Indices[i + 2])));
83   Вызывает PDI->DrawLine(P0, P1, Color, SDPG_World)
84   Вызывает PDI->DrawLine(P1, P2, Color, SDPG_World)
85   Вызывает PDI->DrawLine(P2, P0, Color, SDPG_World)
```

<a id="sym-582784"></a>

## UPCGEditPointsInteractiveTool::Setup

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.cpp, строка 93 · function

```
void UPCGEditPointsInteractiveTool::Setup()
```

AST · строки 93–126

```
95 Вызывает Super::Setup()
98 Объявляет — USingleClickInputBehavior* ClickBehavior = NewObject<USingleClickInputBehavior>(this);
99 Вызывает ClickBehavior->Initialize(this)
100 Вызывает AddInputBehavior(ClickBehavior)
103 Записывает в TransformProxy значение NewObject<UTransformProxy>(this)
104 Вызывает TransformProxy->OnBeginTransformEdit.AddUObject(this, &UPCGEditPointsInteractiveTool::OnGizmoTransformBegin)
105 Вызывает TransformProxy->OnTransformChanged.AddUObject(this, &UPCGEditPointsInteractiveTool::OnGizmoTransformChanged)
106 Вызывает TransformProxy->OnEndTransformEdit.AddUObject(this, &UPCGEditPointsInteractiveTool::OnGizmoTransformEnd)
108 Записывает в CombinedGizmo значение UE::TransformGizmoUtil::Create3AxisTransformGizmo(GetToolManager(), this)
109 Если (ensure(CombinedGizmo))
111   Вызывает CombinedGizmo->SetActiveTarget(TransformProxy, GetToolManager())
112   Вызывает CombinedGizmo->SetVisibility(false)
113   Записывает в CombinedGizmo->ActiveGizmoMode значение EToolContextTransformGizmoMode::Combined
114   Записывает в CombinedGizmo->bUseContextGizmoMode значение false
115   Записывает в CombinedGizmo->bUseContextCoordinateSystem значение false
118 Если (IPCGBaseSubsystem* Subsystem = ExecutionSource->GetExecutionState().GetSubsystem())
120   Вызывает Subsystem->GetOnPCGSourceGenerationDone().AddUObject(this, &UPCGEditPointsInteractiveTool::OnGraphExecuted)
123 Записывает в CachedNodeStacks значение ExecutionSource->GetExecutionState().GetInspection().GetExecutedNodeStacks()
125 Вызывает BuildCachedMesh()
```

<a id="sym-582785"></a>

## UPCGEditPointsInteractiveTool::Shutdown

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.cpp, строка 128 · function

```
void UPCGEditPointsInteractiveTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 128–155

```
130 Если (GEditor->IsTransactionActive())
132   Вызывает GEditor->EndTransaction()
135 Если (CombinedGizmo)
137   Вызывает CombinedGizmo->ClearActiveTarget()
138   Вызывает CombinedGizmo->Shutdown()
139   Записывает в CombinedGizmo значение nullptr
142 Записывает в TransformProxy значение nullptr
144 Если (IPCGBaseSubsystem* Subsystem = ExecutionSource->GetExecutionState().GetSubsystem())
146   Вызывает Subsystem->GetOnPCGSourceGenerationDone().RemoveAll(this)
149 Вызывает CachedMesh.Reset()
150 Вызывает CachedMeshIndices.Empty()
151 Записывает в CachedPositionBuffer значение nullptr
152 Вызывает CachedNodeStacks.Empty()
154 Вызывает Super::Shutdown(ShutdownType)
```

<a id="sym-582786"></a>

## UPCGEditPointsInteractiveTool::Render

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.cpp, строка 157 · function

```
void UPCGEditPointsInteractiveTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 157–296

```
159 Объявляет — using namespace PCGCreatePointsTool;
160 Объявляет — using namespace PCGCreatePointsToolHelpers;
162 Если (!NodeToolContext)
164   Завершает вызов без значения
168 Объявляет — const UPCGSettings* NodeSettings = NodeToolContext->NodeSettings;
169 Вызывает check(NodeSettings)
171 Если (!CachedMesh.IsValid() || !CachedPositionBuffer || CachedMeshIndices.IsEmpty())
173   Завершает вызов без значения
176 Объявляет — const float PointScale = NodeSettings->DebugSettings.PointScale;
177 Объявляет — const bool bIsAbsolute = NodeSettings->DebugSettings.ScaleMethod == EPCGDebugVisScaleMethod::Absolute;
178 Объявляет — const bool bIsRelative = NodeSettings->DebugSettings.ScaleMethod == EPCGDebugVisScaleMethod::Relative;
179 Объявляет — const bool bScaleWithExtents = NodeSettings->DebugSettings.ScaleMethod == EPCGDebugVisScaleMethod::Extents;
180 Объявляет — const FVector MeshExtents = CachedMesh->GetBoundingBox().GetExtent();
182 Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
183 Вызывает check(PDI)
185 Объявляет — const bool bHitTesting = PDI->IsHitTesting();
187 Объявляет — const FPCGPointTransformDelta* CurrentTransformDelta = nullptr;
188 Если (const FPCGDeltaCollection* Collection = GetCollection(CurrentStorageKey))
191   Объявляет — const TInstancedStruct<FPCGDeltaBase>* EditDelta = Collection->Find(CurrentDeltaKey);
192   Записывает в CurrentTransformDelta значение GetTransformDelta(EditDelta)
193   Если (CurrentTransformDelta && bIsTransforming)
195     Вызывает DrawMeshWireframe(PDI, CurrentTransformDelta->TransformOverride, CachedMeshIndices, CachedPositionBuffer, SelectedColor)
196     Завершает вызов без значения
200 Объявляет — const FPCGGraphExecutionInspection& Inspection = ExecutionSource->GetExecutionState().GetInspection();
203 Перебор — for (const auto& [ObjectKey, StackSet] : CachedNodeStacks)
205   Объявляет — const UPCGNode* Node = ObjectKey.ResolveObjectPtr();
206   Если (!Node || Node->GetSettings() != NodeSettings)
208     Переходит к следующей итерации — continue;
211   Объявляет — const TArray<TObjectPtr<UPCGPin>>& OutputPins = Node->GetOutputPins();
212   Если (OutputPins.IsEmpty())
214     Переходит к следующей итерации — continue;
218   Объявляет — const UPCGPin* OutputPin = OutputPins[0];
220   Перебор — for (const FPCGGraphExecutionInspection::FNodeExecutedNotificationData& StackData : StackSet)
222     Объявляет — FPCGStack PinStack = StackData.Stack;
223     Вызывает PinStack.PushFrame(Node)
224     Вызывает PinStack.PushFrame(OutputPin)
226     Объявляет — TSharedPtr<FPCGInspectionData> InspectionData = Inspection.GetInspectionDataPtr(PinStack);
227     Если (!InspectionData || !InspectionData->Data)
229       Переходит к следующей итерации — continue;
232     Объявляет — const FPCGSourceDataStorageKey StorageKey( PCG::DataOverride::Constants::DefaultOverrideLabel, PCG::DataOverride::Helpers::ComputePinOverrideKey(StackData.Stack, Node, OutputPin->Properties.Label).Hash );
237     Объявляет — const TArray<FPCGTaggedData>& DataArray = InspectionData->Data->GetAllInputs();
238     Объявляет — int32 GlobalPointIndex = 0;
239     Перебор — for (const FPCGTaggedData& Input : DataArray)
241       Объявляет — const UPCGBasePointData* PointData = Cast<UPCGBasePointData>(Input.Data);
242       Если (!PointData)
244         Переходит к следующей итерации — continue;
247       Объявляет — TConstPCGValueRange<FTransform> TransformRange = PointData->GetConstTransformValueRange();
248       Объявляет — TConstPCGValueRange<FVector> BoundsMinRange = PointData->GetConstBoundsMinValueRange();
249       Объявляет — TConstPCGValueRange<FVector> BoundsMaxRange = PointData->GetConstBoundsMaxValueRange();
250       Цикл — for (int32 i = 0; i < PointData->GetNumPoints(); ++i)
252         Объявляет — const FTransform& Transform = TransformRange[i];
254         Объявляет — const bool bIsSelected = CurrentTransformDelta && CurrentTransformDelta->TransformOverride.Equals(Transform);
256         Объявляет — const FLinearColor Color = bIsSelected ? SelectedColor : DefaultColor;
258         Если (bHitTesting)
260           Вызывает PDI->SetHitProxy(new HPCGCreatePointsHitProxy(GlobalPointIndex, Transform, PointData->GetBounds(), StorageKey))
263         Объявляет — FTransform InstanceTransform = Transform;
264         Если (bIsRelative)
266           Вызывает InstanceTransform.SetScale3D(InstanceTransform.GetScale3D() * PointScale)
268         Иначе
268           Если (bScaleWithExtents)
270             Объявляет — const FVector Extents = PCGPointHelpers::GetExtents(BoundsMinRange[i], BoundsMaxRange[i]);
271             Объявляет — const FVector LocalCenter = PCGPointHelpers::GetLocalCenter(BoundsMinRange[i], BoundsMaxRange[i]);
273             Объявляет — const FVector ScaleWithExtents = Extents / MeshExtents;
274             Объявляет — const FVector TransformedBoxCenterWithOffset = InstanceTransform.TransformPosition(LocalCenter) - InstanceTransform. GetLocation();
276             Вызывает InstanceTransform.SetTranslation(InstanceTransform.GetTranslation() + TransformedBoxCenterWithOffset)
277             Вызывает InstanceTransform.SetScale3D(InstanceTransform.GetScale3D() * ScaleWithExtents)
279           Иначе
279             Если (bIsAbsolute)
281               Вызывает InstanceTransform.SetScale3D(FVector(PointScale))
283         Вызывает DrawMeshWireframe(PDI, InstanceTransform, CachedMeshIndices, CachedPositionBuffer, Color)
285         Если (bHitTesting)
287           Вызывает PDI->SetHitProxy(nullptr)
290         Операция — ++GlobalPointIndex
294   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-582787"></a>

## UPCGEditPointsInteractiveTool::IsHitByClick

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.cpp, строка 298 · function

```
FInputRayHit UPCGEditPointsInteractiveTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

Возвращает результат FInputRayHit с аргументами 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–302

```
301 Возвращает FInputRayHit(1.0f)
```

<a id="sym-582788"></a>

## UPCGEditPointsInteractiveTool::OnClicked

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.cpp, строка 304 · function

```
void UPCGEditPointsInteractiveTool::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 304–375

```
306 Объявляет — FViewport* FocusedViewport = GetToolManager()->GetContextQueriesAPI()->GetFocusedViewport();
307 Объявляет — const HHitProxy* HitProxy = FocusedViewport ? FocusedViewport->GetHitProxy(ClickPos.ScreenPosition.X, ClickPos.ScreenPosition.Y) : nullptr;
311 Объявляет — const HPCGCreatePointsHitProxy* PointProxy = HitProxy && HitProxy->IsA(HPCGCreatePointsHitProxy::StaticGetType()) ? static_cast<const HPCGCreatePointsHitProxy*>(HitProxy) : nullptr;
314 Объявляет — const int32 HitPointIndex = PointProxy ? PointProxy->PointIndex : INDEX_NONE;
316 Если (FPCGDeltaCollection* Collection = GetCollection(CurrentStorageKey))
319   Объявляет — const TInstancedStruct<FPCGDeltaBase>* EditDelta = Collection->Find(CurrentDeltaKey);
320   Объявляет — const FPCGPointTransformDelta* Delta = GetTransformDelta(EditDelta);
321   Если (Collection && Delta && Delta->TransformOverride.Equals(Delta->OriginalTransform))
323     Объявляет — const FPCGDeltaKey ToRemoveKey = PCG::DataOverride::Keys::FPCGCompositeTransformDeltaKey( Delta->OriginalTransform, Collection->Settings.SpatialTolerance, /*bPosition*/ true, /*bRotation*/ true, /*bScale*/ true, FPCGPointTransformDelta::GetDeltaNameStatic() );
331     Вызывает Collection->Remove(ToRemoveKey)
332     Вызывает MarkDataContainerDirty()
336 Записывает в CurrentEditDelta значение nullptr
337 Записывает в CurrentDeltaKey значение FPCGDeltaKey()
339 Если (PointProxy == nullptr)
341   Записывает в CurrentCollection значение nullptr
342   Записывает в CurrentStorageKey значение FPCGSourceDataStorageKey()
343   Вызывает HideGizmo()
344   Завершает вызов без значения
347 Записывает в CurrentStorageKey значение PointProxy->StorageKey
348 Записывает в CurrentCollection значение GetOrCreateCollection(CurrentStorageKey)
349 Вызывает check(CurrentCollection)
351 Объявляет — FPCGPointTransformDelta PointTransformDelta;
352 Записывает в PointTransformDelta.OriginalTransform значение PointProxy->PointTransform
353 Записывает в PointTransformDelta.TransformOverride значение PointProxy->PointTransform
354 Записывает в PointTransformDelta.Bounds значение PointProxy->PointBounds
355 Ветка препроцессора — #if WITH_EDITORONLY_DATA
356   Записывает в PointTransformDelta.ElementIndex значение HitPointIndex
359 Объявляет — const FPCGDeltaKey DeltaKey = PCG::DataOverride::Keys::FPCGCompositeTransformDeltaKey( PointTransformDelta.OriginalTransform, CurrentCollection->Settings.SpatialTolerance, /*bPosition*/ true, /*bRotation*/ true, /*bScale*/ true, FPCGPointTransformDelta::GetDeltaNameStatic() );
367 Записывает в CurrentDeltaKey значение DeltaKey
368 Записывает в CurrentEditDelta значение CurrentCollection->Find(DeltaKey)
369 Если (!CurrentEditDelta)
371   Записывает в CurrentEditDelta значение &CurrentCollection->Add_GetRef(DeltaKey, TInstancedStruct<FPCGPointTransformDelta>::Make(PointTransformDelta))
374 Вызывает ShowGizmoAt(PointProxy->PointTransform)
```

<a id="sym-582789"></a>

## UPCGEditPointsInteractiveTool::MatchesContext

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.cpp, строка 377 · function

```
bool UPCGEditPointsInteractiveTool::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

AST · строки 377–396

```
382 Если (!NodeToolContext)
384   Возвращает false
387 Перебор — for (const auto& [Object, Event] : TransactionObjectContexts)
389   Если (Object == NodeToolContext->ExecutionSourceObject)
391     Возвращает true
395 Возвращает false
```

<a id="sym-582790"></a>

## UPCGEditPointsInteractiveTool::PostUndo

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.cpp, строка 398 · function

```
void UPCGEditPointsInteractiveTool::PostUndo(bool bSuccess)
```

AST · строки 398–423

```
400 Если (!bSuccess)
402   Завершает вызов без значения
406 Записывает в CurrentEditDelta значение nullptr
407 Записывает в CurrentCollection значение GetCollection(CurrentStorageKey)
408 Если (CurrentCollection)
410   Записывает в CurrentEditDelta значение CurrentCollection->Find(CurrentDeltaKey)
413 Если (!CurrentEditDelta)
415   Записывает в CurrentCollection значение nullptr
416   Записывает в CurrentStorageKey значение FPCGSourceDataStorageKey()
417   Записывает в CurrentDeltaKey значение FPCGDeltaKey()
418   Вызывает HideGizmo()
421 Вызывает MarkDataContainerDirty()
422 Вызывает NotifyGraphChanged()
```

<a id="sym-582791"></a>

## UPCGEditPointsInteractiveTool::OnAccept

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.cpp, строка 425 · function

```
void UPCGEditPointsInteractiveTool::OnAccept()
```

AST · строки 425–431

```
429 Вызывает NotifyGraphChanged()
430 Вызывает HideGizmo()
```

<a id="sym-582792"></a>

## UPCGEditPointsInteractiveTool::OnCancel

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.cpp, строка 433 · function

```
void UPCGEditPointsInteractiveTool::OnCancel()
```

AST · строки 433–446

```
437 Объявляет — FPCGSourceDataContainer* DataContainer = GetDataContainer();
438 Если (DataContainer)
440   Вызывает DataContainer->Remove(CurrentStorageKey)
441   Вызывает DataContainer->MarkDirty()
444 Вызывает HideGizmo()
445 Вызывает NotifyGraphChanged()
```

<a id="sym-582793"></a>

## UPCGEditPointsInteractiveTool::OnNodeSettingsChanged

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.cpp, строка 448 · function

```
void UPCGEditPointsInteractiveTool::OnNodeSettingsChanged(UPCGSettings * InNodeSettings,EPCGChangeType InChangeType)
```

AST · строки 448–453

```
450 Вызывает Super::OnNodeSettingsChanged(InNodeSettings, InChangeType)
452 Вызывает BuildCachedMesh()
```

<a id="sym-582794"></a>

## UPCGEditPointsInteractiveTool::OnGraphExecuted

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.cpp, строка 455 · function

```
void UPCGEditPointsInteractiveTool::OnGraphExecuted(IPCGBaseSubsystem * InSubsystem,IPCGGraphExecutionSource * InExecutionSource,EPCGGenerationStatus InGenerationStatus)
```

AST · строки 455–470

```
461 Если (InGenerationStatus != EPCGGenerationStatus::Completed)
463   Завершает вызов без значения
466 Если (ExecutionSource == InExecutionSource)
468   Записывает в CachedNodeStacks значение ExecutionSource->GetExecutionState().GetInspection().GetExecutedNodeStacks()
```

<a id="sym-582795"></a>

## UPCGEditPointsInteractiveTool::OnGizmoTransformBegin

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.cpp, строка 472 · function

```
void UPCGEditPointsInteractiveTool::OnGizmoTransformBegin(UTransformProxy * Proxy)
```

AST · строки 472–486

```
474 Вызывает MarkDataContainerDirty()
476 Вызывает GEditor->BeginTransaction(LOCTEXT("MovePoint", "Move PCG Point"))
478 Записывает в bIsTransforming значение true
480 Вызывает NodeToolContext->ExecutionSourceObject->Modify()
482 Если (CurrentCollection)
484   Записывает в CurrentEditDelta значение CurrentCollection->Find(CurrentDeltaKey)
```

<a id="sym-582796"></a>

## UPCGEditPointsInteractiveTool::OnGizmoTransformChanged

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.cpp, строка 488 · function

```
void UPCGEditPointsInteractiveTool::OnGizmoTransformChanged(UTransformProxy * Proxy,FTransform NewTransform)
```

AST · строки 488–494

```
490 Если (FPCGPointTransformDelta* const TransformDelta = GetTransformDelta(CurrentEditDelta))
492   Записывает в TransformDelta->TransformOverride значение NewTransform
```

<a id="sym-582797"></a>

## UPCGEditPointsInteractiveTool::OnGizmoTransformEnd

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.cpp, строка 496 · function

```
void UPCGEditPointsInteractiveTool::OnGizmoTransformEnd(UTransformProxy * Proxy)
```

AST · строки 496–505

```
498 Если (GEditor->IsTransactionActive())
500   Вызывает GEditor->EndTransaction()
503 Записывает в bIsTransforming значение false
504 Вызывает NotifyGraphChanged()
```

<a id="sym-582798"></a>

## UPCGEditPointsInteractiveTool::ShowGizmoAt

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.cpp, строка 507 · function

```
void UPCGEditPointsInteractiveTool::ShowGizmoAt(const FTransform & Transform)
```

AST · строки 507–515

```
509 Если (CombinedGizmo && TransformProxy)
511   Вызывает TransformProxy->SetTransform(Transform)
512   Вызывает CombinedGizmo->ReinitializeGizmoTransform(Transform)
513   Вызывает CombinedGizmo->SetVisibility(true)
```

<a id="sym-582799"></a>

## UPCGEditPointsInteractiveTool::HideGizmo

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.cpp, строка 517 · function

```
void UPCGEditPointsInteractiveTool::HideGizmo()
```

AST · строки 517–523

```
519 Если (CombinedGizmo)
521   Вызывает CombinedGizmo->SetVisibility(false)
```

<a id="sym-582800"></a>

## UPCGEditPointsInteractiveTool::BuildCachedMesh

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.cpp, строка 525 · function

```
void UPCGEditPointsInteractiveTool::BuildCachedMesh()
```

AST · строки 525–553

```
527 Объявляет — const UPCGSettings* NodeSettings = NodeToolContext->NodeSettings;
528 Вызывает check(NodeSettings)
530 Объявляет — UStaticMesh* DebugMesh = NodeSettings->DebugSettings.PointMesh.Get();
531 Если (!DebugMesh)
533   Записывает в DebugMesh значение LoadObject<UStaticMesh>(nullptr, *PCGDebugVisConstants::DefaultPointMesh.ToString())
537 Если (DebugMesh != CachedMesh.Get())
539   Вызывает CachedMesh.Reset()
540   Вызывает CachedMeshIndices.Empty()
541   Записывает в CachedPositionBuffer значение nullptr
543   Если (const FStaticMeshRenderData* RenderData = DebugMesh ? DebugMesh->GetRenderData() : nullptr)
545     Если (!RenderData->LODResources.IsEmpty() && RenderData->LODResources[0].IndexBuffer.GetNumIndices() > 0)
547       Вызывает RenderData->LODResources[0].IndexBuffer.GetCopy(CachedMeshIndices)
548       Записывает в CachedPositionBuffer значение &RenderData->LODResources[0].VertexBuffers.PositionVertexBuffer
549       Записывает в CachedMesh значение DebugMesh
```

<a id="sym-582801"></a>

## UPCGEditPointsInteractiveTool::NotifyGraphChanged

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.cpp, строка 555 · function

```
void UPCGEditPointsInteractiveTool::NotifyGraphChanged()
```

AST · строки 555–566

```
562 Если (const TObjectPtr<UPCGGraphInstance> GraphInstance = NodeToolContext->GraphInstance)
564   Вызывает GraphInstance->OnGraphChangedDelegate.Broadcast(GraphInstance, EPCGChangeType::ExternalModification)
```

<a id="sym-582802"></a>

## UPCGEditPointsInteractiveTool::GetDataContainer

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.cpp, строка 568 · function

```
FPCGSourceDataContainer * UPCGEditPointsInteractiveTool::GetDataContainer() const
```

AST · строки 568–571

```
570 Возвращает ExecutionSource->GetExecutionState().GetSourceDataContainer()
```

<a id="sym-582803"></a>

## UPCGEditPointsInteractiveTool::MarkDataContainerDirty

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.cpp, строка 573 · function

```
bool UPCGEditPointsInteractiveTool::MarkDataContainerDirty()
```

AST · строки 573–584

```
575 Если (FPCGSourceDataContainer* DataContainer = GetDataContainer())
577   Вызывает DataContainer->MarkDirty()
578   Возвращает true
580 Иначе
582   Возвращает false
```

<a id="sym-582804"></a>

## UPCGEditPointsInteractiveTool::GetCollection

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.cpp, строка 586 · function

```
FPCGDeltaCollection * UPCGEditPointsInteractiveTool::GetCollection(const FPCGSourceDataStorageKey & StorageKey) const
```

AST · строки 586–596

```
588 Если (StorageKey.Hash == 0)
590   Возвращает nullptr
593 Объявляет — FPCGSourceDataContainer* DataContainer = GetDataContainer();
594 Объявляет — const FSharedStruct SharedStruct = DataContainer ? DataContainer->GetMutable<FPCGDeltaCollection>(StorageKey) : FSharedStruct();
595 Возвращает SharedStruct.IsValid() ? SharedStruct.GetPtr<FPCGDeltaCollection>() : nullptr
```

<a id="sym-582805"></a>

## UPCGEditPointsInteractiveTool::GetOrCreateCollection

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.cpp, строка 598 · function

```
FPCGDeltaCollection * UPCGEditPointsInteractiveTool::GetOrCreateCollection(const FPCGSourceDataStorageKey & StorageKey) const
```

AST · строки 598–627

```
600 Если (StorageKey.Hash == 0)
602   Возвращает nullptr
605 Объявляет — FPCGSourceDataContainer* DataContainer = GetDataContainer();
606 Если (!DataContainer)
608   Возвращает nullptr
611 Объявляет — const FSharedStruct SharedStruct = DataContainer->GetMutable<FPCGDeltaCollection>(StorageKey);
612 Объявляет — FPCGDeltaCollection* Collection = SharedStruct.IsValid() ? SharedStruct.GetPtr<FPCGDeltaCollection>() : nullptr;
613 Если (!Collection)
616   Объявляет — FPCGDeltaCollection NewCollection;
617   Записывает в NewCollection.Settings.KeyPolicy значение EPCGDataOverrideKeyPolicy::Spatial
618   Записывает в NewCollection.Settings.KeyTarget значение EPCGSpatialKeyTarget::Position
619   Записывает в NewCollection.Settings.SpatialTolerance значение PCG::DataOverride::Constants::SpatialToleranceDefault
620   Вызывает DataContainer->Store(StorageKey, NewCollection)
621   Вызывает DataContainer->MarkDirty()
623   Записывает в Collection значение DataContainer->GetMutable<FPCGDeltaCollection>(StorageKey).GetPtr<FPCGDeltaCollection>()
624   Вызывает check(Collection)
626 Возвращает Collection
```

<a id="sym-582806"></a>

## UPCGEditPointsInteractiveTool::GetTransformDelta

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.cpp, строка 629 · function

```
FPCGPointTransformDelta * UPCGEditPointsInteractiveTool::GetTransformDelta(TInstancedStruct<FPCGDeltaBase> * InstancedStructDelta)
```

AST · строки 629–632

```
631 Возвращает InstancedStructDelta ? InstancedStructDelta->GetMutablePtr<FPCGPointTransformDelta>() : nullptr
```

<a id="sym-582807"></a>

## UPCGEditPointsInteractiveTool::GetTransformDelta

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.cpp, строка 634 · function

```
const FPCGPointTransformDelta * UPCGEditPointsInteractiveTool::GetTransformDelta(const TInstancedStruct<FPCGDeltaBase> * InstancedStructDelta) const
```

AST · строки 634–637

```
636 Возвращает InstancedStructDelta ? InstancedStructDelta->GetPtr<FPCGPointTransformDelta>() : nullptr
```

<a id="sym-582808"></a>

## UPCGEditPointsInteractiveTool::PCG_DECLARE_SUPPORTED_NODES

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.h, строка 39 · prototype

```
UPCGEditPointsInteractiveTool::PCG_DECLARE_SUPPORTED_NODES(UPCGCreatePointsSettings,UPCGCreatePointsGridSettings,UPCGCreatePointsSphereSettings,UPCGEditPointsSettings)
```

[Одноимённые определения макроса](macros.md#macro-1635)

<a id="sym-582809"></a>

## UPCGEditPointsInteractiveTool::Setup

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.h, строка 47 · prototype

```
void UPCGEditPointsInteractiveTool::Setup()
```

[Разбор связанной реализации](symbols-0583.md#sym-582784)

Комментарий исходника

```
~ Begin UInteractiveTool Interface
```

<a id="sym-582810"></a>

## UPCGEditPointsInteractiveTool::Shutdown

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.h, строка 48 · prototype

```
void UPCGEditPointsInteractiveTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0583.md#sym-582785)

<a id="sym-582811"></a>

## UPCGEditPointsInteractiveTool::Render

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.h, строка 49 · prototype

```
void UPCGEditPointsInteractiveTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0583.md#sym-582786)

<a id="sym-582812"></a>

## UPCGEditPointsInteractiveTool::IsHitByClick

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.h, строка 53 · prototype

```
FInputRayHit UPCGEditPointsInteractiveTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0583.md#sym-582787)

Комментарий исходника

```
~ Begin IClickBehaviorTarget Interface
```

<a id="sym-582813"></a>

## UPCGEditPointsInteractiveTool::OnClicked

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.h, строка 54 · prototype

```
void UPCGEditPointsInteractiveTool::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0583.md#sym-582788)

<a id="sym-582814"></a>

## UPCGEditPointsInteractiveTool::MatchesContext

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.h, строка 57 · prototype

```
bool UPCGEditPointsInteractiveTool::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582789)

<a id="sym-582815"></a>

## UPCGEditPointsInteractiveTool::PostUndo

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.h, строка 58 · prototype

```
void UPCGEditPointsInteractiveTool::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0583.md#sym-582790)

<a id="sym-582816"></a>

## UPCGEditPointsInteractiveTool::PostRedo

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.h, строка 59 · function

```
void UPCGEditPointsInteractiveTool::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 59–59

```
59 Вызывает PostUndo(bSuccess)
```

<a id="sym-582817"></a>

## UPCGEditPointsInteractiveTool::OnAccept

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.h, строка 63 · prototype

```
void UPCGEditPointsInteractiveTool::OnAccept()
```

[Разбор связанной реализации](symbols-0583.md#sym-582791)

Комментарий исходника

```
~ Begin UPCGAssetEditorInteractiveTool Interface
```

<a id="sym-582818"></a>

## UPCGEditPointsInteractiveTool::OnCancel

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.h, строка 64 · prototype

```
void UPCGEditPointsInteractiveTool::OnCancel()
```

[Разбор связанной реализации](symbols-0583.md#sym-582792)

<a id="sym-582819"></a>

## UPCGEditPointsInteractiveTool::OnNodeSettingsChanged

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.h, строка 66 · prototype

```
void UPCGEditPointsInteractiveTool::OnNodeSettingsChanged(UPCGSettings * NodeSettings,EPCGChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0583.md#sym-582793)

<a id="sym-582820"></a>

## UPCGEditPointsInteractiveTool::OnGraphExecuted

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.h, строка 70 · prototype

```
void UPCGEditPointsInteractiveTool::OnGraphExecuted(IPCGBaseSubsystem * InSubsystem,IPCGGraphExecutionSource * InExecutionSource,EPCGGenerationStatus InGenerationStatus)
```

[Разбор связанной реализации](symbols-0583.md#sym-582794)

<a id="sym-582821"></a>

## UPCGEditPointsInteractiveTool::OnGizmoTransformBegin

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.h, строка 72 · prototype

```
void UPCGEditPointsInteractiveTool::OnGizmoTransformBegin(UTransformProxy * Proxy)
```

[Разбор связанной реализации](symbols-0583.md#sym-582795)

<a id="sym-582822"></a>

## UPCGEditPointsInteractiveTool::OnGizmoTransformChanged

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.h, строка 73 · prototype

```
void UPCGEditPointsInteractiveTool::OnGizmoTransformChanged(UTransformProxy * Proxy,FTransform NewTransform)
```

[Разбор связанной реализации](symbols-0583.md#sym-582796)

<a id="sym-582823"></a>

## UPCGEditPointsInteractiveTool::OnGizmoTransformEnd

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.h, строка 74 · prototype

```
void UPCGEditPointsInteractiveTool::OnGizmoTransformEnd(UTransformProxy * Proxy)
```

[Разбор связанной реализации](symbols-0583.md#sym-582797)

<a id="sym-582824"></a>

## UPCGEditPointsInteractiveTool::ShowGizmoAt

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.h, строка 76 · prototype

```
void UPCGEditPointsInteractiveTool::ShowGizmoAt(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0583.md#sym-582798)

<a id="sym-582825"></a>

## UPCGEditPointsInteractiveTool::HideGizmo

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.h, строка 77 · prototype

```
void UPCGEditPointsInteractiveTool::HideGizmo()
```

[Разбор связанной реализации](symbols-0583.md#sym-582799)

<a id="sym-582826"></a>

## UPCGEditPointsInteractiveTool::BuildCachedMesh

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.h, строка 79 · prototype

```
void UPCGEditPointsInteractiveTool::BuildCachedMesh()
```

[Разбор связанной реализации](symbols-0583.md#sym-582800)

<a id="sym-582827"></a>

## UPCGEditPointsInteractiveTool::NotifyGraphChanged

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.h, строка 82 · prototype

```
void UPCGEditPointsInteractiveTool::NotifyGraphChanged()
```

[Разбор связанной реализации](symbols-0583.md#sym-582801)

Комментарий исходника

```
Trigger graph re-execution after delta changes.
```

<a id="sym-582828"></a>

## UPCGEditPointsInteractiveTool::GetDataContainer

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.h, строка 84 · prototype

```
FPCGSourceDataContainer * UPCGEditPointsInteractiveTool::GetDataContainer() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582802)

<a id="sym-582829"></a>

## UPCGEditPointsInteractiveTool::MarkDataContainerDirty

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.h, строка 85 · prototype

```
bool UPCGEditPointsInteractiveTool::MarkDataContainerDirty()
```

[Разбор связанной реализации](symbols-0583.md#sym-582803)

<a id="sym-582830"></a>

## UPCGEditPointsInteractiveTool::GetCollection

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.h, строка 87 · prototype

```
FPCGDeltaCollection * UPCGEditPointsInteractiveTool::GetCollection(const FPCGSourceDataStorageKey & StorageKey) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582804)

<a id="sym-582831"></a>

## UPCGEditPointsInteractiveTool::GetOrCreateCollection

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.h, строка 88 · prototype

```
FPCGDeltaCollection * UPCGEditPointsInteractiveTool::GetOrCreateCollection(const FPCGSourceDataStorageKey & StorageKey) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582805)

<a id="sym-582832"></a>

## UPCGEditPointsInteractiveTool::GetTransformDelta

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.h, строка 89 · prototype

```
FPCGPointTransformDelta * UPCGEditPointsInteractiveTool::GetTransformDelta(TInstancedStruct<FPCGDeltaBase> * InstancedStructDelta)
```

[Разбор связанной реализации](symbols-0583.md#sym-582806)

<a id="sym-582833"></a>

## UPCGEditPointsInteractiveTool::GetTransformDelta

Plugins/PCG/Source/PCGEditor/Private/AssetEditorMode/Tools/PCGEditPointsInteractiveTool.h, строка 90 · prototype

```
const FPCGPointTransformDelta * UPCGEditPointsInteractiveTool::GetTransformDelta(const TInstancedStruct<FPCGDeltaBase> * InstancedStructDelta) const
```

[Разбор связанной реализации](symbols-0583.md#sym-582807)

<a id="sym-582834"></a>

## PCGActorTracker::ShouldIgnoreActor

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 49 · function

```
bool PCGActorTracker::ShouldIgnoreActor(const AActor * InActor)
```

AST · строки 49–57

```
51 Если (!InActor)
53   Возвращает true
56 Возвращает InActor->bIsEditorPreviewActor || InActor->IsA<ALevelInstanceEditorInstanceActor>() || InActor->IsA<APCGWorldActor>() || InActor->Implements<ULevelInstanceEditorPivotInterface>()
```

<a id="sym-582835"></a>

## PCGActorTracker::PropagateToLevelInstanceActors

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 59 · function

```
void PCGActorTracker::PropagateToLevelInstanceActors(const ILevelInstanceInterface * InLevelInstance,TFunctionRef<bool (const AActor * LevelActor)> InFunc)
```

AST · строки 59–85

```
61 Если (InLevelInstance)
63   Если (const ULevelInstanceSubsystem* LevelInstanceSubsystem = InLevelInstance->GetLevelInstanceSubsystem())
66     Если (LevelInstanceSubsystem->GetWorld()->IsGameWorld())
68       Объявляет — ULevel* LoadedLevel = LevelInstanceSubsystem->GetLevelInstanceLevel(InLevelInstance);
69       Если (!LoadedLevel || !LoadedLevel->OwningWorld)
71         Завершает вызов без значения
75     Вызывает LevelInstanceSubsystem->ForEachActorInLevelInstance(InLevelInstance, [InFunc](const AActor* LevelActor) { if (!ShouldIgnoreActor(LevelActor)) { return InFunc(LevelActor); } return true; })
```

<a id="sym-582836"></a>

## PCGActorTracker::PropagateToLevelInstanceActors::__anonefcf9ed10102

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 76 · function

```
PCGActorTracker::PropagateToLevelInstanceActors::__anonefcf9ed10102(const AActor* LevelActor)
```

Лямбда AST · строки 76–82

```
75 Захват лямбды — [InFunc]
77 Если (!ShouldIgnoreActor(LevelActor))
79   Возвращает InFunc(LevelActor)
81 Возвращает true
```

<a id="sym-582837"></a>

## PCGActorTracker::PropagateToLevelInstanceActors

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 87 · function

```
void PCGActorTracker::PropagateToLevelInstanceActors(const AActor * InActor,TFunctionRef<bool (const AActor * LevelActor)> InFunc)
```

AST · строки 87–90

```
89 Вызывает PropagateToLevelInstanceActors(Cast<ILevelInstanceInterface>(InActor), InFunc)
```

<a id="sym-582838"></a>

## FPCGActorTracker::FPCGActorTracker

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 95 · function

```
FPCGActorTracker::FPCGActorTracker(FPCGTrackingManager * InOwner)
```

AST · строки 95–117

```
96 Инициализирует — : IPCGChangeTracker(InOwner)
98 Вызывает GEngine->OnLevelActorAdded().AddRaw(this, &FPCGActorTracker::OnActorAdded)
99 Вызывает GEngine->OnLevelActorDeleted().AddRaw(this, &FPCGActorTracker::OnActorDeleted)
100 Вызывает FCoreUObjectDelegates::OnObjectModified.AddRaw(this, &FPCGActorTracker::OnObjectModified)
101 Вызывает FCoreUObjectDelegates::OnObjectTransacted.AddRaw(this, &FPCGActorTracker::OnObjectTransacted)
103 Объявляет — UWorld* World = Owner->GetWorld();
104 Вызывает check(World)
106 Если (World->PersistentLevel && !World->IsGameWorld())
108   Вызывает World->PersistentLevel->OnLoadedActorAddedToLevelEvent.AddRaw(this, &FPCGActorTracker::OnActorLoaded)
109   Вызывает World->PersistentLevel->OnLoadedActorRemovedFromLevelEvent.AddRaw(this, &FPCGActorTracker::OnActorUnloaded)
111   Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(World))
113     Вызывает LevelInstanceSubsystem->OnLevelInstancesUpdated().AddRaw(this, &FPCGActorTracker::OnLevelInstancesUpdated)
114     Вызывает LevelInstanceSubsystem->OnLevelInstanceEditCancelled().AddRaw(this, &FPCGActorTracker::OnLevelInstanceEditCancelled)
```

<a id="sym-582839"></a>

## FPCGActorTracker::~FPCGActorTracker

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 119 · function

```
FPCGActorTracker::~FPCGActorTracker()
```

AST · строки 119–143

```
121 Если (GEngine)
123   Вызывает GEngine->OnLevelActorAdded().RemoveAll(this)
124   Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
127 Вызывает FCoreUObjectDelegates::OnObjectModified.RemoveAll(this)
128 Вызывает FCoreUObjectDelegates::OnObjectTransacted.RemoveAll(this)
130 Объявляет — UWorld* World = Owner ? Owner->GetWorld() : nullptr;
132 Если (World && World->PersistentLevel && !World->IsGameWorld())
134   Вызывает World->PersistentLevel->OnLoadedActorAddedToLevelEvent.RemoveAll(this)
135   Вызывает World->PersistentLevel->OnLoadedActorRemovedFromLevelEvent.RemoveAll(this)
137   Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(World))
139     Вызывает LevelInstanceSubsystem->OnLevelInstancesUpdated().RemoveAll(this)
140     Вызывает LevelInstanceSubsystem->OnLevelInstanceEditCancelled().RemoveAll(this)
```

<a id="sym-582840"></a>

## FPCGActorTracker::MakeInstance

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 145 · function

```
TUniquePtr<IPCGChangeTracker> FPCGActorTracker::MakeInstance(FPCGTrackingManager * InOwner)
```

AST · строки 145–148

```
147 Возвращает TUniquePtr<IPCGChangeTracker>(new FPCGActorTracker(InOwner))
```

<a id="sym-582841"></a>

## FPCGActorTracker::GetName

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 150 · function

```
FName FPCGActorTracker::GetName()
```

Возвращает результат Name.Resolve без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает Name.Resolve()
```

<a id="sym-582842"></a>

## FPCGActorTracker::Tick

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 155 · function

```
void FPCGActorTracker::Tick()
```

AST · строки 155–206

```
157 Объявляет — const bool bEnablePreviousDataCleanupFix = PCGActorTracker::CVarEnablePreviousDataCleanupHotFix.GetValueOnGameThread();
158 Если (!bEnablePreviousDataCleanupFix && DelayedChangedActors.IsEmpty())
160   Завершает вызов без значения
163 Объявляет — auto LocalDelayedChangedActors = MoveTemp(DelayedChangedActors);
165 Перебор — for (const auto& ActorToObject : LocalDelayedChangedActors)
167   Объявляет — AActor* Actor = ActorToObject.Key.ResolveObjectPtr();
168   Объявляет — UObject* Object = ActorToObject.Value.Get<0>().ResolveObjectPtr();
169   Объявляет — const FPCGTrackingChangeID& Reason = ActorToObject.Value.Get<1>();
171   Если (!Actor)
173     Переходит к следующей итерации — continue;
176   Вызывает OnActorChanged_Internal(Actor, Object, Reason)
181 Если (bEnablePreviousDataCleanupFix && (ActorToPreviousDataMap.IsEmpty() || !DelayedChangedActors.IsEmpty() || (GEditor && GEditor->IsTransactionActive())))
186   Завершает вызов без значения
189 Объявляет — const double CurrentTime = FApp::GetCurrentTime();
191 Если (LastPreviousActorDataCleanup < 0.0 || ((CurrentTime - LastPreviousActorDataCleanup) * 1000) > PCGActorTracker::CVarActorModifiedPreviousDataCheckDelayMS.GetValueOnAnyThread())
193   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGTrackingManager::Tick::PreviousActorDataCleanupCheck)
195   Записывает в LastPreviousActorDataCleanup значение CurrentTime
196   Объявляет — TArray<TObjectKey<AActor>> Keys;
197   Вызывает ActorToPreviousDataMap.GetKeys(Keys)
198   Перебор — for (const TObjectKey<AActor>& Key : Keys)
200     Если (((CurrentTime - ActorToPreviousDataMap[Key].Get<2>()) * 1000) > PCGActorTracker::CVarActorModifiedPreviousDataCleanupDelayMS.GetValueOnAnyThread())
202       Вызывает ActorToPreviousDataMap.Remove(Key)
```

<a id="sym-582843"></a>

## FPCGActorTracker::IsActorTracked

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 208 · function

```
bool FPCGActorTracker::IsActorTracked(const AActor * InActor) const
```

AST · строки 208–228

```
210 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGActorTracker::IsActorTracked)
212 Объявляет — const FPCGSelectionKey ActorKey = FPCGSelectionKey::CreateFromObjectPtr(InActor);
213 Объявляет — bool bFoundMatch = false;
214 Объявляет — TSet<FName> EmptySet;
216 Вызывает Owner->ForEachTrackedKey([&bFoundMatch, &ActorKey, &EmptySet](const FPCGSelectionKey& Key, const TSet<IPCGGraphExecutionSource*>& ExecutionSources) -> bool { if(Key.IsMatching(ActorKey, EmptySet, ExecutionSources, nullptr)) { bFoundMatch = true; return false; } return true; })
227 Возвращает bFoundMatch
```

<a id="sym-582844"></a>

## FPCGActorTracker::IsActorTracked::__anonefcf9ed10202

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 217 · function

```
bool FPCGActorTracker::IsActorTracked::__anonefcf9ed10202(const FPCGSelectionKey& Key, const TSet<IPCGGraphExecutionSource*>& ExecutionSources)
```

Лямбда AST · строки 217–225

```
216 Захват лямбды — [&bFoundMatch, &ActorKey, &EmptySet]
218 Если (Key.IsMatching(ActorKey, EmptySet, ExecutionSources, nullptr))
220   Записывает в bFoundMatch значение true
221   Возвращает false
224 Возвращает true
```

<a id="sym-582845"></a>

## FPCGActorTracker::ShouldDelayActor

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 230 · function

```
bool FPCGActorTracker::ShouldDelayActor(const AActor * InActor) const
```

AST · строки 230–261

```
232 Объявляет — const bool bDisableDelayedActorRegistering = PCGActorTracker::CVarDisableDelayedActorRegistering.GetValueOnAnyThread();
233 Если (!InActor->HasActorRegisteredAllComponents() && !bDisableDelayedActorRegistering)
235   Возвращает true
238 Объявляет — bool bShouldDelay = false;
241 Если (const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(InActor))
244   Если (!LevelInstance->IsLoaded() && !InActor->IsA<APackedLevelActor>())
246     Возвращает true
249   Вызывает PCGActorTracker::PropagateToLevelInstanceActors(LevelInstance, [this, &bShouldDelay](const AActor* InChildActor) { if (ShouldDelayActor(InChildActor)) { bShouldDelay = true; return false; } return true; })
260 Возвращает bShouldDelay
```

<a id="sym-582846"></a>

## FPCGActorTracker::ShouldDelayActor::__anonefcf9ed10302

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 250 · function

```
FPCGActorTracker::ShouldDelayActor::__anonefcf9ed10302(const AActor* InChildActor)
```

Лямбда AST · строки 250–257

```
249 Захват лямбды — [this, &bShouldDelay]
251 Если (ShouldDelayActor(InChildActor))
253   Записывает в bShouldDelay значение true
254   Возвращает false
256 Возвращает true
```

<a id="sym-582847"></a>

## FPCGActorTracker::OnLevelInstancesUpdated

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 263 · function

```
void FPCGActorTracker::OnLevelInstancesUpdated(const TArray<ILevelInstanceInterface * > & InLevelInstances)
```

AST · строки 263–269

```
265 Перебор — for (ILevelInstanceInterface* LevelInstance : InLevelInstances)
267   Вызывает OnActorAdded(Cast<AActor>(LevelInstance))
```

<a id="sym-582848"></a>

## FPCGActorTracker::OnLevelInstanceEditCancelled

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 271 · function

```
void FPCGActorTracker::OnLevelInstanceEditCancelled(ILevelInstanceInterface * InLevelInstance,bool bInHasDiscardedChanges)
```

AST · строки 271–277

```
273 Если (bInHasDiscardedChanges)
275   Вызывает OnActorAdded(Cast<AActor>(InLevelInstance))
```

<a id="sym-582849"></a>

## FPCGActorTracker::OnActorLoaded

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 279 · function

```
void FPCGActorTracker::OnActorLoaded(AActor & InActor)
```

AST · строки 279–289

```
282 Если (PCGActorTracker::ShouldIgnoreActor(&InActor) || InActor.GetWorld() != Owner->GetWorld())
284   Завершает вызов без значения
288 Вызывает OnActorAdded_Internal(&InActor, /*bShouldDirty=*/ false)
```

<a id="sym-582850"></a>

## FPCGActorTracker::OnActorAdded

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 291 · function

```
void FPCGActorTracker::OnActorAdded(AActor * InActor)
```

AST · строки 291–303

```
294 Если (PCGActorTracker::ShouldIgnoreActor(InActor) || InActor->GetWorld() != Owner->GetWorld())
296   Завершает вызов без значения
302 Вызывает OnActorAdded_Internal(InActor, /*bShouldDirty=*/ !UE::GetIsEditorLoadingPackage())
```

<a id="sym-582851"></a>

## FPCGActorTracker::OnActorAdded_Internal

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 305 · function

```
void FPCGActorTracker::OnActorAdded_Internal(const AActor * InActor,bool bShouldDirty)
```

AST · строки 305–320

```
307 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGActorTracker::OnActorAdded)
308 Вызывает check(!PCGActorTracker::ShouldIgnoreActor(InActor) && InActor->GetWorld() == Owner->GetWorld())
311 Если (!bShouldDirty || DelayedChangedActors.Contains(InActor))
314   Завершает вызов без значения
319 Вызывает DelayedChangedActors.Emplace(InActor, { nullptr, PCGActorTracker::ActorAdded })
```

<a id="sym-582852"></a>

## FPCGActorTracker::OnActorChanged_Internal

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 322 · function

```
void FPCGActorTracker::OnActorChanged_Internal(const AActor * InActor,const UObject * InOriginatingChangeObject,const FPCGTrackingChangeID & InChangeID)
```

AST · строки 322–339

```
325 Если (DelayedChangedActors.Contains(InActor))
327   Завершает вызов без значения
331 Если (ShouldDelayActor(InActor))
333   Вызывает DelayedChangedActors.Emplace(InActor, { InOriginatingChangeObject, InChangeID })
334   Завершает вызов без значения
338 Вызывает OnActorChanged_Recursive(InActor, InOriginatingChangeObject, InChangeID)
```

<a id="sym-582853"></a>

## FPCGActorTracker::OnActorChanged_Recursive

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 341 · function

```
void FPCGActorTracker::OnActorChanged_Recursive(const AActor * InActor,const UObject * InOriginatingChangeObject,const FPCGTrackingChangeID & InChangeID)
```

AST · строки 341–368

```
343 Вызывает check(!DelayedChangedActors.Contains(InActor))
346 Объявляет — auto OnActorChanged = [this, InOriginatingChangeObject, InChangeID](const AActor* InActor, auto&& OnActorChangedRecursive) -> void { if (InActor) { FActorPreviousData* PreviousData = ActorToPreviousDataMap.Find(InActor); OnActorChanged_Impl(InActor, InOriginatingChangeObject, InChangeID, PreviousData); if (PreviousData) { ActorToPreviousDataMap.Remove(InActor); } } PCGActorTracker::PropagateToLevelInstanceActors(InActor, [this, OnActorChangedRecursive](const AActor* LevelActor) { OnActorChangedRecursive(LevelActor, OnActorChangedRecursive); return true; }); };
367 Вызывает OnActorChanged(InActor, OnActorChanged)
```

<a id="sym-582854"></a>

## FPCGActorTracker::OnActorChanged_Recursive::__anonefcf9ed10402

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 347 · function

```
void FPCGActorTracker::OnActorChanged_Recursive::__anonefcf9ed10402(const AActor* InActor, auto&& OnActorChangedRecursive)
```

Лямбда AST · строки 347–365

```
346 Захват лямбды — [this, InOriginatingChangeObject, InChangeID]
348 Если (InActor)
350   Объявляет — FActorPreviousData* PreviousData = ActorToPreviousDataMap.Find(InActor);
352   Вызывает OnActorChanged_Impl(InActor, InOriginatingChangeObject, InChangeID, PreviousData)
354   Если (PreviousData)
356     Вызывает ActorToPreviousDataMap.Remove(InActor)
360 Вызывает PCGActorTracker::PropagateToLevelInstanceActors(InActor, [this, OnActorChangedRecursive](const AActor* LevelActor) { OnActorChangedRecursive(LevelActor, OnActorChangedRecursive); return true; })
```

<a id="sym-582855"></a>

## FPCGActorTracker::OnActorChanged_Recursive::__anonefcf9ed10402::__anonefcf9ed10502

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 361 · function

```
FPCGActorTracker::OnActorChanged_Recursive::__anonefcf9ed10402::__anonefcf9ed10502(const AActor* LevelActor)
```

Лямбда AST · строки 361–364

```
360 Захват лямбды — [this, OnActorChangedRecursive]
362 Вызывает OnActorChangedRecursive(LevelActor, OnActorChangedRecursive)
363 Возвращает true
```

<a id="sym-582856"></a>

## FPCGActorTracker::OnActorChanged_Impl

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 370 · function

```
void FPCGActorTracker::OnActorChanged_Impl(const AActor * InActor,const UObject * InOriginatingChangeObject,const FPCGTrackingChangeID & InChangeID,FActorPreviousData * InPreviousData)
```

AST · строки 370–409

```
372 Вызывает check(InActor)
374 Если (!Owner->IsTracking())
376   Завершает вызов без значения
380 Объявляет — const bool bNoRefreshOwner = InChangeID == PCGActorTracker::ActorAdded || InChangeID == PCGActorTracker::ActorDeleted;
382 Вызывает ensure(InActor->GetWorld() == Owner->GetWorld())
384 Объявляет — TSet<FName> RemovedTags;
385 Если (InPreviousData && !InPreviousData->Get<1>().IsEmpty())
387   Записывает в RemovedTags значение InPreviousData->Get<1>().Difference(TSet<FName>(InActor->Tags))
390 Объявляет — FPCGSelectionKey SelectionKey = FPCGSelectionKey::CreateFromObjectPtr(InActor);
392 Объявляет — TArray<FBox, TInlineAllocator<2>> Bounds;
393 Объявляет — const FBox ActorBounds = PCGHelpers::GetActorBounds(InActor, /*bIgnorePCGCreatedComponents=*/false);
394 Вызывает Bounds.Add(ActorBounds)
397 Если (InPreviousData)
399   Объявляет — const FBox& PreviousBounds = InPreviousData->Get<0>();
400   Если (PreviousBounds.IsValid && !PreviousBounds.Equals(ActorBounds))
402     Вызывает Bounds.Add(PreviousBounds)
406 Записывает в SelectionKey.OptionalBounds значение Bounds
408 Вызывает Owner->OnSelectionKeyChanged(SelectionKey, InOriginatingChangeObject, RemovedTags, bNoRefreshOwner, Bounds)
```

<a id="sym-582857"></a>

## FPCGActorTracker::OnActorUnloaded

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 411 · function

```
void FPCGActorTracker::OnActorUnloaded(AActor & InActor)
```

Передаёт управление OnActorDeleted_Internal с аргументами &InActor, /*bShouldDirty=*/false. Сам вызов записан как отдельная инструкция.

AST · строки 411–415

```
414 Вызывает OnActorDeleted_Internal(&InActor, /*bShouldDirty=*/false)
```

<a id="sym-582858"></a>

## FPCGActorTracker::OnActorDeleted

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 417 · function

```
void FPCGActorTracker::OnActorDeleted(AActor * InActor)
```

AST · строки 417–426

```
419 Если (PCGActorTracker::ShouldIgnoreActor(InActor) || InActor->GetWorld() != Owner->GetWorld())
421   Завершает вызов без значения
425 Вызывает OnActorDeleted_Internal(InActor, /*bShouldDirty=*/ !UE::GetIsEditorLoadingPackage())
```

<a id="sym-582859"></a>

## FPCGActorTracker::OnActorDeleted_Internal

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 428 · function

```
void FPCGActorTracker::OnActorDeleted_Internal(const AActor * InActor,bool bShouldDirty)
```

AST · строки 428–447

```
430 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGActorTracker::OnActorDeleted_Internal)
431 Вызывает check(InActor && InActor->GetWorld() == Owner->GetWorld())
433 Если (!bShouldDirty)
436   Завершает вызов без значения
439 Вызывает PCGActorTracker::PropagateToLevelInstanceActors(InActor, [this, bShouldDirty](const AActor* LevelActor) { OnActorDeleted_Internal(LevelActor, bShouldDirty); return true; })
446 Вызывает OnActorChanged_Impl(InActor, nullptr, PCGActorTracker::ActorDeleted, /*InPreviousData=*/nullptr)
```

<a id="sym-582860"></a>

## FPCGActorTracker::OnActorDeleted_Internal::__anonefcf9ed10602

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 440 · function

```
FPCGActorTracker::OnActorDeleted_Internal::__anonefcf9ed10602(const AActor* LevelActor)
```

Лямбда AST · строки 440–443

```
439 Захват лямбды — [this, bShouldDirty]
441 Вызывает OnActorDeleted_Internal(LevelActor, bShouldDirty)
442 Возвращает true
```

<a id="sym-582861"></a>

## FPCGActorTracker::OnObjectTransacted

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 449 · function

```
void FPCGActorTracker::OnObjectTransacted(UObject * Object,const FTransactionObjectEvent & Event)
```

AST · строки 449–467

```
452 Объявляет — const bool bProcessChange = Event.GetEventType() == ETransactionObjectEventType::UndoRedo && Event.HasPendingKillChange() && !IsValid(Object);
453 Если (!bProcessChange)
455   Завершает вызов без значения
458 Объявляет — const AActor* Actor = Cast<AActor>(Object);
461 Если (!Actor || (Actor->GetWorld() != Owner->GetWorld()))
463   Завершает вызов без значения
466 Вызывает OnActorDeleted_Internal(Actor, /*bShouldDirty=*/ true)
```

<a id="sym-582862"></a>

## FPCGActorTracker::OnObjectModified

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 469 · function

```
void FPCGActorTracker::OnObjectModified(UObject * InObject)
```

AST · строки 469–522

```
471 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGActorTracker::OnObjectModified)
473 Если (!Owner->IsTracking())
475   Завершает вызов без значения
478 Объявляет — AActor* Actor = Cast<AActor>(InObject);
481 Если (!Actor)
483   Если (UActorComponent* ActorComponent = Cast<UActorComponent>(InObject))
485     Записывает в Actor значение ActorComponent->GetOwner()
489 Если (!Actor || (Actor->GetWorld() != Owner->GetWorld()))
491   Завершает вызов без значения
494 Если (PCGActorTracker::ShouldIgnoreActor(Actor))
496   Завершает вызов без значения
499 Объявляет — auto StorePreviousData = [this](const AActor* InActor, auto&& RecursiveCall) -> void { if (!ActorToPreviousDataMap.Contains(InActor)) { // Registration calls Modify() before component bounds have been initialized. if (InActor->HasActorRegisteredAllComponents() && IsActorTracked(InActor)) { FActorPreviousData& PreviousData = ActorToPreviousDataMap.Add(InActor); PreviousData.Get<0>() = PCGHelpers::GetActorBounds(InActor, /*bIgnorePCGCreatedComponents=*/false); PreviousData.Get<1>() = TSet<FName>(InActor->Tags); PreviousData.Get<2>() = FApp::GetCurrentTime(); } // Also propagate the pre-change to all child actors if it is within a level instance. PCGActorTracker::PropagateToLevelInstanceActors(InActor, [this, RecursiveCall](const AActor* LevelActor) { RecursiveCall(LevelActor, RecursiveCall); return true; }); } };
521 Вызывает StorePreviousData(Actor, StorePreviousData)
```

<a id="sym-582863"></a>

## FPCGActorTracker::OnObjectModified::__anonefcf9ed10702

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 500 · function

```
void FPCGActorTracker::OnObjectModified::__anonefcf9ed10702(const AActor* InActor, auto&& RecursiveCall)
```

Лямбда AST · строки 500–519

```
499 Захват лямбды — [this]
501 Если (!ActorToPreviousDataMap.Contains(InActor))
504   Если (InActor->HasActorRegisteredAllComponents() && IsActorTracked(InActor))
506     Объявляет — FActorPreviousData& PreviousData = ActorToPreviousDataMap.Add(InActor);
507     Записывает в PreviousData.Get<0>() значение PCGHelpers::GetActorBounds(InActor, /*bIgnorePCGCreatedComponents=*/false)
508     Записывает в PreviousData.Get<1>() значение TSet<FName>(InActor->Tags)
509     Записывает в PreviousData.Get<2>() значение FApp::GetCurrentTime()
513   Вызывает PCGActorTracker::PropagateToLevelInstanceActors(InActor, [this, RecursiveCall](const AActor* LevelActor) { RecursiveCall(LevelActor, RecursiveCall); return true; })
```

<a id="sym-582864"></a>

## FPCGActorTracker::OnObjectModified::__anonefcf9ed10702::__anonefcf9ed10802

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 514 · function

```
FPCGActorTracker::OnObjectModified::__anonefcf9ed10702::__anonefcf9ed10802(const AActor* LevelActor)
```

Лямбда AST · строки 514–517

```
513 Захват лямбды — [this, RecursiveCall]
515 Вызывает RecursiveCall(LevelActor, RecursiveCall)
516 Возвращает true
```

<a id="sym-582865"></a>

## FPCGActorTracker::OnNotifyObjectChanged

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 524 · function

```
bool FPCGActorTracker::OnNotifyObjectChanged(const UObject * InObject,const FPCGTrackingChangeID & InChangeID,const UObject * InOriginatingChangeObject)
```

AST · строки 524–539

```
526 Если (InChangeID != PCGActorTracker::ActorChanged)
528   Возвращает false
531 Объявляет — const AActor* Actor = Cast<AActor>(InObject);
532 Если (PCGActorTracker::ShouldIgnoreActor(Actor) || Actor->GetWorld() != Owner->GetWorld())
534   Возвращает true
537 Вызывает OnActorChanged_Internal(Actor, InOriginatingChangeObject, InChangeID)
538 Возвращает true
```

<a id="sym-582866"></a>

## FPCGActorTracker::OnObjectPropertyChanged

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 541 · function

```
bool FPCGActorTracker::OnObjectPropertyChanged(const UObject * InObject,FPropertyChangedEvent & InEvent)
```

AST · строки 541–598

```
543 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGActorTracker::OnObjectPropertyChanged)
544 Вызывает check(Owner->IsTracking())
547 Объявляет — const AActor* Actor = Cast<AActor>(InObject);
550 Если (!Actor)
552   Если (const UActorComponent* ActorComponent = Cast<UActorComponent>(InObject))
554     Записывает в Actor значение ActorComponent->GetOwner()
559 Если (!Actor)
561   Возвращает false
564 Если ((Actor->GetWorld() != Owner->GetWorld()) || PCGActorTracker::ShouldIgnoreActor(Actor))
566   Возвращает true
569 Объявляет — const bool bInteractiveChange = (InEvent.ChangeType == EPropertyChangeType::Interactive);
571 Объявляет — const bool bActorTagChange = (InEvent.Property && InEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(AActor, Tags));
573 Объявляет — const bool bNoOperation = (bInteractiveChange && !bActorTagChange) || (Actor && (DelayedChangedActors.Contains(Actor)));
575 Если (bNoOperation)
578   Если (Actor && !(DelayedChangedActors.Contains(Actor)))
580     Объявляет — auto RemoveAll = [this](const AActor* InActor, auto&& RecursiveCall) -> void { ActorToPreviousDataMap.Remove(InActor); PCGActorTracker::PropagateToLevelInstanceActors(InActor, [this, RecursiveCall](const AActor* LevelActor) { RecursiveCall(LevelActor, RecursiveCall); return true; }); };
590     Вызывает RemoveAll(Actor, RemoveAll)
593   Возвращает true
596 Вызывает OnActorChanged_Internal(Actor, /*InOriginatingChangeObject=*/ InObject, PCGActorTracker::ActorChanged)
597 Возвращает true
```

<a id="sym-582867"></a>

## FPCGActorTracker::OnObjectPropertyChanged::__anonefcf9ed10902

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 581 · function

```
void FPCGActorTracker::OnObjectPropertyChanged::__anonefcf9ed10902(const AActor* InActor, auto&& RecursiveCall)
```

Лямбда AST · строки 581–588

```
580 Захват лямбды — [this]
582 Вызывает ActorToPreviousDataMap.Remove(InActor)
583 Вызывает PCGActorTracker::PropagateToLevelInstanceActors(InActor, [this, RecursiveCall](const AActor* LevelActor) { RecursiveCall(LevelActor, RecursiveCall); return true; })
```

<a id="sym-582868"></a>

## FPCGActorTracker::OnObjectPropertyChanged::__anonefcf9ed10902::__anonefcf9ed10a02

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGActorTracker.cpp, строка 584 · function

```
FPCGActorTracker::OnObjectPropertyChanged::__anonefcf9ed10902::__anonefcf9ed10a02(const AActor* LevelActor)
```

Лямбда AST · строки 584–587

```
583 Захват лямбды — [this, RecursiveCall]
585 Вызывает RecursiveCall(LevelActor, RecursiveCall)
586 Возвращает true
```

<a id="sym-582869"></a>

## PCGComponentChangeHandler::ShouldDirtyGenerated

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGComponentChangeHandler.cpp, строка 21 · function

```
bool PCGComponentChangeHandler::ShouldDirtyGenerated(UPCGComponent * InPCGComponent,const UObject * InChangedObject)
```

AST с фрагментами · строки 21–28

```
24 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS check(InPCGComponent);
26 Возвращает InPCGComponent->ShouldTrackLandscape() && InChangedObject && InChangedObject->IsA<ALandscapeProxy>()
27 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-582870"></a>

## FPCGComponentChangeHandler::FPCGComponentChangeHandler

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGComponentChangeHandler.cpp, строка 31 · function

```
FPCGComponentChangeHandler::FPCGComponentChangeHandler(FPCGTrackingManager * InOwner)
```

AST · строки 31–34

```
32 Инициализирует — : IPCGChangeHandler(InOwner)
33 Пустое тело функции.
```

<a id="sym-582871"></a>

## FPCGComponentChangeHandler::~FPCGComponentChangeHandler

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGComponentChangeHandler.cpp, строка 36 · function

```
FPCGComponentChangeHandler::~FPCGComponentChangeHandler()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-582872"></a>

## FPCGComponentChangeHandler::MakeInstance

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGComponentChangeHandler.cpp, строка 40 · function

```
TUniquePtr<IPCGChangeHandler> FPCGComponentChangeHandler::MakeInstance(FPCGTrackingManager * InOwner)
```

AST · строки 40–43

```
42 Возвращает TUniquePtr<IPCGChangeHandler>(new FPCGComponentChangeHandler(InOwner))
```

<a id="sym-582873"></a>

## FPCGComponentChangeHandler::GetName

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGComponentChangeHandler.cpp, строка 45 · function

```
FName FPCGComponentChangeHandler::GetName()
```

Возвращает результат Name.Resolve без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает Name.Resolve()
```

<a id="sym-582874"></a>

## FPCGComponentChangeHandler::BeginChangeHandling

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGComponentChangeHandler.cpp, строка 50 · function

```
void FPCGComponentChangeHandler::BeginChangeHandling(const TSharedRef<FPCGChangeHandlerChange> & InChange)
```

AST · строки 50–83

```
52 Вызывает check(InChange->ChangedObject)
54 Записывает в CurrentChange значение MakeUnique<FCurrentChange>()
55 Записывает в CurrentChange->Change значение InChange.ToWeakPtr()
57 Вызывает CurrentChange->ChangedObjects.Add(InChange->ChangedObject)
58 Если (InChange->OriginatingChangeObject != nullptr && InChange->ChangedObject != InChange->OriginatingChangeObject)
60   Вызывает CurrentChange->ChangedObjects.Add(InChange->OriginatingChangeObject)
64 Если (AActor* OuterActor = InChange->OriginatingChangeObject ? InChange->OriginatingChangeObject->GetTypedOuter<AActor>() : nullptr)
66   Объявляет — TArray<UPCGComponent*> OriginatingComponents;
67   Вызывает OuterActor->GetComponents<UPCGComponent>(OriginatingComponents)
68   Перебор — for (UPCGComponent* OriginatingComponent : OriginatingComponents)
70     Если (!OriginatingComponent->IsCleaningUp() && OriginatingComponent->IsAnyObjectManagedByResource(CurrentChange->ChangedObjects))
72       Записывает в CurrentChange->ChangedObjectDynamicTrackingPriority значение OriginatingComponent->GetExecutionState().GetDynamicTrackingPriority()
73       Выходит из ближайшего цикла или switch — break;
78 Записывает в CurrentChange->DirtyFlag значение EPCGComponentDirtyFlag::Actor
79 Если (InChange->ChangedObject->IsA<ALandscapeProxy>())
81   Записывает в CurrentChange->DirtyFlag значение CurrentChange->DirtyFlag | EPCGComponentDirtyFlag::Landscape
```

<a id="sym-582875"></a>

## FPCGComponentChangeHandler::HandleChange

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGComponentChangeHandler.cpp, строка 85 · function

```
void FPCGComponentChangeHandler::HandleChange(IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 85–121

```
87 Вызывает check(CurrentChange.IsValid())
89 Объявляет — TSharedPtr<FPCGChangeHandlerChange> Change = CurrentChange->Change.Pin();
90 Если (!Change)
92   Завершает вызов без значения
95 Объявляет — UPCGComponent* PCGComponent = Cast<UPCGComponent>(InExecutionSource);
96 Если (!PCGComponent)
98   Завершает вызов без значения
101 Если (CurrentChange->DirtyComponents.Contains(PCGComponent) || ShouldDiscardComponent(PCGComponent))
103   Завершает вызов без значения
108 Объявляет — const bool bOwnerChanged = (PCGComponent->GetOwner() == Change->ChangedObject) && (!Change->OriginatingChangeObject || !Change->OriginatingChangeObject->IsA<UPCGComponent>());
109 Объявляет — bool bShouldDirty = bOwnerChanged || PCGComponentChangeHandler::ShouldDirtyGenerated(PCGComponent, Change->ChangedObject);
115 Обновляет bShouldDirty операцией |= с Owner->ClearCacheForKeys(Change->MatchedKeys, PCGComponent, /*bIntersect=*/true, Change->OriginatingChangeObject)
116 Если (bShouldDirty)
118   Вызывает PCGComponent->DirtyGenerated(CurrentChange->DirtyFlag, /*bDispatchToLocalComponents=*/true)
119   Вызывает CurrentChange->DirtyComponents.Add(PCGComponent)
```

<a id="sym-582876"></a>

## FPCGComponentChangeHandler::HandleBoundedChange

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGComponentChangeHandler.cpp, строка 123 · function

```
void FPCGComponentChangeHandler::HandleBoundedChange(IPCGGraphExecutionSource * InExecutionSource,const FBox & InExecutionSourceBounds,const FBox & InChangeBounds)
```

AST · строки 123–196

```
125 Вызывает check(CurrentChange.IsValid())
127 Объявляет — TSharedPtr<FPCGChangeHandlerChange> Change = CurrentChange->Change.Pin();
128 Если (!Change)
130   Завершает вызов без значения
133 Объявляет — UPCGComponent* PCGComponent = Cast<UPCGComponent>(InExecutionSource);
134 Если (!PCGComponent)
136   Завершает вызов без значения
139 Если (ShouldDiscardComponent(PCGComponent))
141   Завершает вызов без значения
144 Если (PCGComponent->IsPartitioned())
149   Объявляет — const bool bIntersect = InChangeBounds.Intersect(InExecutionSourceBounds);
150   Если (!bIntersect)
152     Завершает вызов без значения
155   Объявляет — const FBox Overlap = InChangeBounds.Overlap(InExecutionSourceBounds);
156   Объявляет — bool bShouldDirty = PCGComponentChangeHandler::ShouldDirtyGenerated(PCGComponent, Change->ChangedObject);
157   Обновляет bShouldDirty операцией |= с Owner->ClearCacheForKeys(Change->MatchedKeys, PCGComponent, /*bIntersect=*/true, Change->OriginatingChangeObject)
158   Объявляет — bool bWasDirtied = false;
161   Если (bShouldDirty)
163     Вызывает Owner->ForAllIntersectingPartitionActors(Overlap, [PCGComponent, &bWasDirtied, this](APCGPartitionActor* InPartitionActor) -> void { if (UPCGComponent* LocalComponent = InPartitionActor->GetLocalComponent(PCGComponent)) { bWasDirtied = true; LocalComponent->DirtyGenerated(CurrentChange->DirtyFlag); } })
173   Если (bWasDirtied)
176     Вызывает PCGComponent->DirtyGenerated(CurrentChange->DirtyFlag, /*bDispatchToLocalComponents=*/false)
177     Вызывает CurrentChange->DirtyComponents.Add(PCGComponent)
180 Иначе
183   Если (CurrentChange->DirtyComponents.Contains(PCGComponent))
185     Завершает вызов без значения
188   Объявляет — bool bShouldDirty = PCGComponentChangeHandler::ShouldDirtyGenerated(PCGComponent, Change->ChangedObject);
189   Обновляет bShouldDirty операцией |= с Owner->ClearCacheForKeys(Change->MatchedKeys, PCGComponent, /*bIntersect=*/true, Change->OriginatingChangeObject)
190   Если (bShouldDirty)
192     Вызывает PCGComponent->DirtyGenerated(CurrentChange->DirtyFlag)
193     Вызывает CurrentChange->DirtyComponents.Add(PCGComponent)
```

<a id="sym-582877"></a>

## FPCGComponentChangeHandler::HandleBoundedChange::__anonfa2cb1030102

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGComponentChangeHandler.cpp, строка 164 · function

```
void FPCGComponentChangeHandler::HandleBoundedChange::__anonfa2cb1030102(APCGPartitionActor* InPartitionActor)
```

Лямбда AST · строки 164–170

```
163 Захват лямбды — [PCGComponent, &bWasDirtied, this]
165 Если (UPCGComponent* LocalComponent = InPartitionActor->GetLocalComponent(PCGComponent))
167   Записывает в bWasDirtied значение true
168   Вызывает LocalComponent->DirtyGenerated(CurrentChange->DirtyFlag)
```

<a id="sym-582878"></a>

## FPCGComponentChangeHandler::ShouldDiscardComponent

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGComponentChangeHandler.cpp, строка 205 · function

```
bool FPCGComponentChangeHandler::ShouldDiscardComponent(UPCGComponent * InComponent) const
```

AST · строки 205–236

```
207 Вызывает check(CurrentChange.IsValid())
209 Объявляет — TSharedPtr<FPCGChangeHandlerChange> Change = CurrentChange->Change.Pin();
210 Если (!Change)
212   Возвращает true
215 Если (!InComponent || CurrentChange->ChangedObjects.Contains(InComponent) || (Change->bNoRefreshOwner && CurrentChange->ChangedObjects.Contains(InComponent->GetOwner())) || InComponent->IsCleaningUp() || InComponent->IsAnyObjectManagedByResource(CurrentChange->ChangedObjects) || (CurrentChange->ChangedObjectDynamicTrackingPriority.IsSet() && InComponent->GetExecutionState().GetDynamicTrackingPriority() < CurrentChange->ChangedObjectDynamicTrackingPriority.GetValue()))
222   Возвращает true
225 Объявляет — const UObject* ObjectIgnored = nullptr;
226 Объявляет — const UPCGComponent* OriginalComponent = InComponent->GetConstOriginalComponent();
227 Объявляет — EPCGIgnoreChangeOriginReason Reason;
229 Если (ensure(OriginalComponent) && OriginalComponent->IsIgnoringAnyChangeOrigins(CurrentChange->ChangedObjects, ObjectIgnored, Reason))
231   Вызывает PCGGraphExecutionLogging::LogChangeOriginIgnoredForComponent(ObjectIgnored, InComponent, Reason)
232   Возвращает true
235 Возвращает false
```

<a id="sym-582879"></a>

## FPCGComponentChangeHandler::EndChangeHandling

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGComponentChangeHandler.cpp, строка 238 · function

```
void FPCGComponentChangeHandler::EndChangeHandling(bool bSkipRefresh)
```

AST с фрагментами · строки 238–338

```
240 Вызывает check(CurrentChange.IsValid())
243 Операция — ON_SCOPE_EXIT { CurrentChange.Reset(); }
248 Если (bSkipRefresh)
250   Завершает вызов без значения
253 Объявляет — TSharedPtr<FPCGChangeHandlerChange> Change = CurrentChange->Change.Pin();
254 Если (!Change)
256   Завершает вызов без значения
259 Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = Owner->GetWorld()->GetSubsystem<ULevelInstanceSubsystem>();
260 Объявляет — const IPCGGraphExecutionSource* OriginatingExecutionSource = Cast<const IPCGGraphExecutionSource>(Change->OriginatingChangeObject);
263 Перебор — for (UPCGComponent* Component : CurrentChange->DirtyComponents)
265   Если (!ensure(Component))
267     Переходит к следующей итерации — continue;
272   Если (OriginatingExecutionSource && !Owner->RemoveExecutionSourceDependency(OriginatingExecutionSource, Component))
274     Переходит к следующей итерации — continue;
277   Объявляет — const AActor* ComponentOwner = Component->GetOwner();
278   Объявляет — const bool bOwnerHasChanged = ComponentOwner == Change->ChangedObject;
280   Если ((!Change->bNoRefreshOwner || !bOwnerHasChanged) && (!Component->bOnlyTrackItself || bOwnerHasChanged))
282     Объявляет — const AActor* Actor = Cast<AActor>(Change->ChangedObject);
288     Если (LevelInstanceSubsystem && Actor)
291       Объявляет — const ILevelInstanceInterface* ActorLevelInstance = LevelInstanceSubsystem->GetParentLevelInstance(Actor);
294       Объявляет — const ILevelInstanceInterface* ComponentLevelInstance = ComponentOwner ? LevelInstanceSubsystem->GetParentLevelInstance(ComponentOwner) : nullptr;
297       Объявляет — bool bActorLevelInstanceInComponentLevelInstanceHierarchy = false;
301       Если (ComponentLevelInstance)
303         Вызывает LevelInstanceSubsystem->ForEachLevelInstanceAncestors(Actor, [ComponentLevelInstance, &bActorLevelInstanceInComponentLevelInstanceHierarchy](const ILevelInstanceInterface* Ancestor) { if (Ancestor == ComponentLevelInstance) { bActorLevelInstanceInComponentLevelInstanceHierarchy = true; return false; // stop iterating } return !Ancestor->IsEditing(); })
316       Если (bActorLevelInstanceInComponentLevelInstanceHierarchy)
319         Если (!ComponentLevelInstance->IsEditing() && Component->GetEditingMode() != EPCGEditorDirtyMode::Preview)
321           Переходит к следующей итерации — continue;
324       Иначе
324         Если (Actor->IsInEditLevelInstanceHierarchy() && (Component->GetEditingMode() != EPCGEditorDirtyMode::Preview || ComponentLevelInstance != nullptr))
326           Переходит к следующей итерации — continue;
329         Иначе
329           Если (ActorLevelInstance && ComponentLevelInstance != nullptr)
331             Переходит к следующей итерации — continue;
335     Вызывает Component->Refresh()
```

<a id="sym-582880"></a>

## FPCGComponentChangeHandler::EndChangeHandling::__anonfa2cb1030202

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGComponentChangeHandler.cpp, строка 304 · function

```
FPCGComponentChangeHandler::EndChangeHandling::__anonfa2cb1030202(const ILevelInstanceInterface* Ancestor)
```

Лямбда AST · строки 304–312

```
303 Захват лямбды — [ComponentLevelInstance, &bActorLevelInstanceInComponentLevelInstanceHierarchy]
305 Если (Ancestor == ComponentLevelInstance)
307   Записывает в bActorLevelInstanceInComponentLevelInstanceHierarchy значение true
308   Возвращает false
311 Возвращает !Ancestor->IsEditing()
```

<a id="sym-582881"></a>

## FPCGLandscapeTracker::FPCGLandscapeTracker

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGLandscapeTracker.cpp, строка 24 · function

```
FPCGLandscapeTracker::FPCGLandscapeTracker(FPCGTrackingManager * InOwner)
```

AST · строки 24–37

```
25 Инициализирует — : IPCGChangeTracker(InOwner)
27 Если (ULandscapeSubsystem* LandscapeSubsystem = Owner->GetWorld()->GetSubsystem<ULandscapeSubsystem>())
29   Вызывает LandscapeSubsystem->OnLandscapeProxyComponentDataChanged().AddRaw(this, &FPCGLandscapeTracker::OnLandscapeChanged)
32 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
33 Если (TSharedPtr<ILevelEditor> FirstLevelEditor = LevelEditorModule.GetFirstLevelEditor())
35   Вызывает FirstLevelEditor->GetEditorModeManager().OnEditorModeIDChanged().AddRaw(this, &FPCGLandscapeTracker::OnEditorModeIDChanged)
```

<a id="sym-582882"></a>

## FPCGLandscapeTracker::~FPCGLandscapeTracker

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGLandscapeTracker.cpp, строка 39 · function

```
FPCGLandscapeTracker::~FPCGLandscapeTracker()
```

AST · строки 39–54

```
41 Если (ULandscapeSubsystem* LandscapeSubsystem = Owner->GetWorld()->GetSubsystem<ULandscapeSubsystem>())
43   Вызывает LandscapeSubsystem->OnLandscapeProxyComponentDataChanged().RemoveAll(this)
46 Если (FModuleManager::Get().IsModuleLoaded("LevelEditor"))
48   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
49   Если (TSharedPtr<ILevelEditor> FirstLevelEditor = LevelEditorModule.GetFirstLevelEditor())
51     Вызывает FirstLevelEditor->GetEditorModeManager().OnEditorModeIDChanged().RemoveAll(this)
```

<a id="sym-582883"></a>

## FPCGLandscapeTracker::MakeInstance

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGLandscapeTracker.cpp, строка 56 · function

```
TUniquePtr<IPCGChangeTracker> FPCGLandscapeTracker::MakeInstance(FPCGTrackingManager * InOwner)
```

AST · строки 56–59

```
58 Возвращает TUniquePtr<IPCGChangeTracker>(new FPCGLandscapeTracker(InOwner))
```

<a id="sym-582884"></a>

## FPCGLandscapeTracker::GetName

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGLandscapeTracker.cpp, строка 61 · function

```
FName FPCGLandscapeTracker::GetName()
```

Возвращает результат Name.Resolve без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает Name.Resolve()
```

<a id="sym-582885"></a>

## FPCGLandscapeTracker::Tick

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGLandscapeTracker.cpp, строка 66 · function

```
void FPCGLandscapeTracker::Tick()
```

AST · строки 66–80

```
68 Объявляет — const double CurrentTime = FApp::GetCurrentTime();
70 Если (!DelayedModifiedLandscapes.IsEmpty() && LastLandscapeDirtyTime > 0.0 && ((CurrentTime - LastLandscapeDirtyTime) * 1000.0) > PCGLandscapeCVars::CVarLandscapeRefreshTimeDelay.GetValueOnAnyThread())
72   Записывает в LastLandscapeDirtyTime значение -1.0
73   Перебор — for (TObjectKey<ALandscapeProxy> Landscape : DelayedModifiedLandscapes)
75     Вызывает ApplyLandscapeChanges(Landscape.ResolveObjectPtr())
78   Вызывает DelayedModifiedLandscapes.Empty()
```

<a id="sym-582886"></a>

## FPCGLandscapeTracker::ShouldSkipRefresh

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGLandscapeTracker.cpp, строка 82 · function

```
bool FPCGLandscapeTracker::ShouldSkipRefresh(const UObject * InChangedObject)
```

AST · строки 82–112

```
84 Объявляет — const ALandscapeProxy* LandscapeProxy = Cast<ALandscapeProxy>(InChangedObject);
86 Если (!LandscapeProxy)
88   Возвращает false
92 Если (PCGLandscapeCVars::CVarLandscapeDisableRefreshTracking.GetValueOnAnyThread())
94   Возвращает true
98 Если (!PCGLandscapeCVars::CVarLandscapeDisableRefreshTrackingInLandscapeEditingMode.GetValueOnAnyThread())
100   Возвращает false
104 Объявляет — const ALandscape* Landscape = LandscapeProxy->GetLandscapeActor();
105 Если (Landscape && Landscape->HasLandscapeEdMode() && !bIsCurrentlyExitingLandscapeEditMode)
107   Вызывает DirtiedLandscapes.AddUnique(LandscapeProxy)
108   Возвращает true
111 Возвращает false
```

<a id="sym-582887"></a>

## FPCGLandscapeTracker::OnLandscapeChanged

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGLandscapeTracker.cpp, строка 114 · function

```
void FPCGLandscapeTracker::OnLandscapeChanged(ALandscapeProxy * InLandscape,const FLandscapeProxyComponentDataChangedParams & InChangeParams)
```

AST · строки 114–130

```
116 Если (!InLandscape)
118   Завершает вызов без значения
121 Если (PCGLandscapeCVars::CVarLandscapeRefreshTimeDelay.GetValueOnAnyThread() > 0)
123   Записывает в LastLandscapeDirtyTime значение FApp::GetCurrentTime()
124   Вызывает DelayedModifiedLandscapes.AddUnique(InLandscape)
126 Иначе
128   Вызывает ApplyLandscapeChanges(InLandscape)
```

<a id="sym-582888"></a>

## FPCGLandscapeTracker::ApplyLandscapeChanges

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGLandscapeTracker.cpp, строка 132 · function

```
void FPCGLandscapeTracker::ApplyLandscapeChanges(ALandscapeProxy * InLandscape)
```

AST · строки 132–154

```
134 Если (!InLandscape || !Owner->IsTracking())
136   Завершает вызов без значения
139 Ветка препроцессора — #if WITH_EDITOR
140   Если (PCGLandscapeCVars::CVarLandscapeForceRefreshRuntimeGen.GetValueOnAnyThread())
142     Если (UPCGSubsystem* Subsystem = UPCGSubsystem::GetInstance(Owner->GetWorld()))
147       Вызывает Subsystem->RefreshAllRuntimeGenExecutionSources(EPCGChangeType::GenerationGrid)
153 Вызывает Owner->NotifyObjectChanged(InLandscape, PCGActorTracker::ActorChanged)
```

<a id="sym-582889"></a>

## FPCGLandscapeTracker::OnEditorModeIDChanged

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGLandscapeTracker.cpp, строка 156 · function

```
void FPCGLandscapeTracker::OnEditorModeIDChanged(const FEditorModeID & EditorModeID,bool bIsEntering)
```

AST · строки 156–162

```
158 Если (EditorModeID == FBuiltinEditorModes::EM_Landscape && !bIsEntering)
160   Вызывает OnLandscapeEditModeExited()
```

<a id="sym-582890"></a>

## FPCGLandscapeTracker::OnLandscapeEditModeExited

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGLandscapeTracker.cpp, строка 164 · function

```
void FPCGLandscapeTracker::OnLandscapeEditModeExited()
```

AST · строки 164–182

```
166 Объявляет — TGuardValue<bool> Guard(bIsCurrentlyExitingLandscapeEditMode, true);
169 Перебор — for (TObjectKey<ALandscapeProxy> Landscape : DelayedModifiedLandscapes)
171   Вызывает DirtiedLandscapes.AddUnique(Landscape)
174 Вызывает DelayedModifiedLandscapes.Empty()
176 Перебор — for (TObjectKey<ALandscapeProxy> Landscape : DirtiedLandscapes)
178   Вызывает ApplyLandscapeChanges(Landscape.ResolveObjectPtr())
181 Вызывает DirtiedLandscapes.Empty()
```

<a id="sym-582891"></a>

## FPCGMiscTracker::FPCGMiscTracker

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGMiscTracker.cpp, строка 16 · function

```
FPCGMiscTracker::FPCGMiscTracker(FPCGTrackingManager * InOwner)
```

AST · строки 16–20

```
17 Инициализирует — : IPCGChangeTracker(InOwner)
19 Вызывает FCoreUObjectDelegates::OnObjectPreSave.AddRaw(this, &FPCGMiscTracker::OnObjectSaved)
```

<a id="sym-582892"></a>

## FPCGMiscTracker::~FPCGMiscTracker

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGMiscTracker.cpp, строка 22 · function

```
FPCGMiscTracker::~FPCGMiscTracker()
```

Передаёт управление FCoreUObjectDelegates::OnObjectPreSave.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает FCoreUObjectDelegates::OnObjectPreSave.RemoveAll(this)
```

<a id="sym-582893"></a>

## FPCGMiscTracker::MakeInstance

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGMiscTracker.cpp, строка 27 · function

```
TUniquePtr<IPCGChangeTracker> FPCGMiscTracker::MakeInstance(FPCGTrackingManager * InOwner)
```

AST · строки 27–30

```
29 Возвращает TUniquePtr<IPCGChangeTracker>(new FPCGMiscTracker(InOwner))
```

<a id="sym-582894"></a>

## FPCGMiscTracker::GetName

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGMiscTracker.cpp, строка 32 · function

```
FName FPCGMiscTracker::GetName()
```

Возвращает результат Name.Resolve без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает Name.Resolve()
```

<a id="sym-582895"></a>

## FPCGMiscTracker::OnObjectSaved

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGMiscTracker.cpp, строка 37 · function

```
void FPCGMiscTracker::OnObjectSaved(UObject * InObject,FObjectPreSaveContext InObjectSaveContext)
```

AST · строки 37–55

```
39 Вызывает check(Owner)
42 Если (!InObject || !Owner->IsTracking())
44   Завершает вызов без значения
50 Если (!InObjectSaveContext.IsProceduralSave() && (InObject->IsA<UDataTable>() || InObject->IsA<UPCGDataAsset>() || InObject->IsA<UStaticMesh>()))
52   Объявляет — FPCGSelectionKey SelectionKey = FPCGSelectionKey::CreateFromObjectPtr(InObject);
53   Вызывает Owner->OnSelectionKeyChanged(SelectionKey)
```

<a id="sym-582896"></a>

## FPCGRuntimeGenChangeHandler::FPCGRuntimeGenChangeHandler

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGRuntimeGenChangeHandler.cpp, строка 18 · function

```
FPCGRuntimeGenChangeHandler::FPCGRuntimeGenChangeHandler(FPCGTrackingManager * InOwner)
```

AST · строки 18–21

```
19 Инициализирует — : IPCGChangeHandler(InOwner)
20 Пустое тело функции.
```

<a id="sym-582897"></a>

## FPCGRuntimeGenChangeHandler::MakeInstance

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGRuntimeGenChangeHandler.cpp, строка 23 · function

```
TUniquePtr<IPCGChangeHandler> FPCGRuntimeGenChangeHandler::MakeInstance(FPCGTrackingManager * InOwner)
```

AST · строки 23–26

```
25 Возвращает MakeUnique<IPCGChangeHandler>(InOwner)
```

<a id="sym-582898"></a>

## FPCGRuntimeGenChangeHandler::GetName

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGRuntimeGenChangeHandler.cpp, строка 28 · function

```
FName FPCGRuntimeGenChangeHandler::GetName()
```

AST · строки 28–31

```
30 Возвращает PCGRuntimeGenChangeHandler::Name
```

<a id="sym-582899"></a>

## FPCGRuntimeGenChangeHandler::BeginChangeHandling

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGRuntimeGenChangeHandler.cpp, строка 33 · function

```
void FPCGRuntimeGenChangeHandler::BeginChangeHandling(const TSharedRef<FPCGChangeHandlerChange> & InChange)
```

AST · строки 33–45

```
35 Вызывает check(InChange->ChangedObject)
37 Записывает в CurrentChange значение MakeUnique<FCurrentChange>()
38 Записывает в CurrentChange->Change значение InChange.ToWeakPtr()
39 Вызывает CurrentChange->ChangedObjects.Add(InChange->ChangedObject)
41 Если (InChange->OriginatingChangeObject != nullptr && InChange->ChangedObject != InChange->OriginatingChangeObject)
43   Вызывает CurrentChange->ChangedObjects.Add(InChange->OriginatingChangeObject)
```

<a id="sym-582900"></a>

## FPCGRuntimeGenChangeHandler::HandleChange

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGRuntimeGenChangeHandler.cpp, строка 47 · function

```
void FPCGRuntimeGenChangeHandler::HandleChange(IPCGGraphExecutionSource * InExecutionSource)
```

Передаёт управление HandleChangeInternal с аргументами InExecutionSource. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает HandleChangeInternal(InExecutionSource)
```

<a id="sym-582901"></a>

## FPCGRuntimeGenChangeHandler::HandleBoundedChange

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGRuntimeGenChangeHandler.cpp, строка 52 · function

```
void FPCGRuntimeGenChangeHandler::HandleBoundedChange(IPCGGraphExecutionSource * InExecutionSource,const FBox & InExecutionSourceBounds,const FBox & InChangeBounds)
```

Передаёт управление HandleChangeInternal с аргументами InExecutionSource, &InExecutionSourceBounds, &InChangeBounds. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает HandleChangeInternal(InExecutionSource, &InExecutionSourceBounds, &InChangeBounds)
```

<a id="sym-582902"></a>

## FPCGRuntimeGenChangeHandler::EndChangeHandling

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGRuntimeGenChangeHandler.cpp, строка 57 · function

```
void FPCGRuntimeGenChangeHandler::EndChangeHandling(bool bSkipRefresh)
```

AST с фрагментами · строки 57–97

```
59 Вызывает check(CurrentChange.IsValid())
62 Операция — ON_SCOPE_EXIT { CurrentChange.Reset(); }
67 Если (bSkipRefresh)
69   Завершает вызов без значения
72 Объявляет — TSharedPtr<FPCGChangeHandlerChange> Change = CurrentChange->Change.Pin();
74 Если (!Change)
76   Завершает вызов без значения
80 Перебор — for (UPCGRuntimeGenExecutionSource* DirtyExecutionSource : CurrentChange->DirtyExecutionSources)
82   Если (!ensure(DirtyExecutionSource))
84     Переходит к следующей итерации — continue;
87   Объявляет — const bool bOwnerHasChanged = DirtyExecutionSource->GetExecutionState().GetTarget() == Change->ChangedObject;
89   Если (!Change->bNoRefreshOwner || !bOwnerHasChanged)
91     Если (UPCGSubsystem* Subsystem = Cast<UPCGSubsystem>(DirtyExecutionSource->GetExecutionState().GetSubsystem()))
93       Вызывает Subsystem->RefreshRuntimeGenExecutionSource(DirtyExecutionSource)
```

<a id="sym-582903"></a>

## FPCGRuntimeGenChangeHandler::HandleChangeInternal

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGRuntimeGenChangeHandler.cpp, строка 99 · function

```
void FPCGRuntimeGenChangeHandler::HandleChangeInternal(IPCGGraphExecutionSource * InExecutionSource,const FBox * InExecutionSourceBounds,const FBox * InChangeBounds)
```

AST · строки 99–131

```
101 Вызывает check(CurrentChange.IsValid())
103 Объявляет — TSharedPtr<FPCGChangeHandlerChange> Change = CurrentChange->Change.Pin();
105 Если (!Change)
107   Завершает вызов без значения
110 Объявляет — UPCGRuntimeGenExecutionSource* ExecutionSource = Cast<UPCGRuntimeGenExecutionSource>(InExecutionSource);
112 Если (!ExecutionSource || CurrentChange->DirtyExecutionSources.Contains(ExecutionSource))
114   Завершает вызов без значения
117 Если (ShouldDiscardExecutionSource(ExecutionSource))
119   Завершает вызов без значения
122 Если (InExecutionSourceBounds && InChangeBounds && !InChangeBounds->Intersect(*InExecutionSourceBounds))
124   Завершает вызов без значения
127 Если (Owner->ClearCacheForKeys(Change->MatchedKeys, ExecutionSource, /*bIntersect=*/true, Change->OriginatingChangeObject))
129   Вызывает CurrentChange->DirtyExecutionSources.Add(ExecutionSource)
```

<a id="sym-582904"></a>

## FPCGRuntimeGenChangeHandler::ShouldDiscardExecutionSource

Plugins/PCG/Source/PCGEditor/Private/ChangeTracking/PCGRuntimeGenChangeHandler.cpp, строка 133 · function

```
bool FPCGRuntimeGenChangeHandler::ShouldDiscardExecutionSource(UPCGRuntimeGenExecutionSource * InExecutionSource) const
```

AST · строки 133–162

```
135 Вызывает check(CurrentChange.IsValid())
137 Объявляет — TSharedPtr<FPCGChangeHandlerChange> Change = CurrentChange->Change.Pin();
139 Если (!Change)
141   Возвращает true
145 Если (!InExecutionSource)
147   Возвращает true
151 Если (FPCGContext* CurrentContext = FPCGContext::GetContextForThread(); CurrentContext && CurrentContext->ExecutionSource.Get() == InExecutionSource)
153   Возвращает true
156 Если (Change->bNoRefreshOwner && CurrentChange->ChangedObjects.Contains(InExecutionSource->GetExecutionState().GetTarget()))
158   Возвращает true
161 Возвращает false
```

<a id="sym-582905"></a>

## FPCGBaseTextureDataVisualization::LoadRequiredResources

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGBaseTextureDataVisualization.cpp, строка 16 · function

```
TArray<TSharedPtr<FStreamableHandle>> FPCGBaseTextureDataVisualization::LoadRequiredResources(const UPCGData * Data) const
```

AST · строки 16–23

```
18 Объявляет — TArray<TSharedPtr<FStreamableHandle>> LoadHandles;
19 Вызывает LoadHandles.Add(UAssetManager::GetStreamableManager().RequestAsyncLoad(PCGTextureVisualizationConstants::PlaneMeshPath, nullptr))
20 Вызывает LoadHandles.Add(UAssetManager::GetStreamableManager().RequestAsyncLoad(PCGTextureVisualizationConstants::DebugMaterialPath, nullptr))
22 Возвращает LoadHandles
```

<a id="sym-582906"></a>

## FPCGBaseTextureDataVisualization::GetViewportSetupFunc

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGBaseTextureDataVisualization.cpp, строка 25 · function

```
FPCGSetupSceneFunc FPCGBaseTextureDataVisualization::GetViewportSetupFunc(const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data) const
```

AST · строки 25–115

```
27 Возвращает [this, WeakData=TWeakObjectPtr<const UPCGTexture2DSingleBaseData>(Cast<UPCGTexture2DSingleBaseData>(Data))](FPCGSceneSetupParams& InOutParams) { check(InOutParams.Scene); check(InOutParams.EditorViewportClient); check(InOutParams.EditorViewportClient->Viewport); if (InOutParams.Resources.Num() != 2) { return; } if (!WeakData.IsValid()) { UE_LOGF(LogPCG, Error, "Failed to setup data viewport, the data was lost or invalid."); return; } TObjectPtr<UTexture> Texture = nullptr; bool bIsTextureArray = false; if (WeakData->GetTextureResourceType() == EPCGTextureResourceType::TextureObject) { Texture = WeakData->GetTexture(); bIsTextureArray = WeakData->GetTextureRHI() && WeakData->GetTextureRHI()->GetDesc().Dimension == ETextureDimension::Texture2DArray; } else if (WeakData->GetTextureResourceType() == EPCGTextureResourceType::ExportedTexture) { FPCGVisualizationTexture2DParams VisParams; VisParams.TextureRHI = WeakData->GetTextureRHI(); VisParams.Resolution = WeakData->GetResolution(); VisParams.SliceIndex = WeakData->GetTextureSlice(); Texture = UPCGVisualizationTexture2D::Create(VisParams); InOutParams.ManagedResources.Add(Texture); } else { UE_LOGF(LogPCG, Error, "Texture data uses an unsupported resource type for data viewport visualization."); return; } UMaterialInterface* DebugMaterial = Cast<UMaterialInterface>(InOutParams.Resources[1]); UMaterialInstanceDynamic* MaterialInstance = UMaterialInstanceDynamic::Create(DebugMaterial, GetTransientPackage()); if (bIsTextureArray) { MaterialInstance->SetTextureParameterValue(FName(TEXT("DebugTextureArray")), Texture); MaterialInstance->SetScalarParameterValue(FName(TEXT("SliceIndex")), WeakData->GetTextureSlice()); MaterialInstance->SetScalarParameterValue(FName(TEXT("UseTextureArray")), 1.0f); } else { MaterialInstance->SetTextureParameterValue(FName(TEXT("DebugTexture")), Texture); } InOutParams.ManagedResources.Add(MaterialInstance); TObjectPtr<UStaticMeshComponent> MeshComponent = NewObject<UStaticMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient); MeshComponent->SetStaticMesh(Cast<UStaticMesh>(InOutParams.Resources[0])); MeshComponent->OverrideMaterials.Add(MaterialInstance); InOutParams.ManagedResources.Add(MeshComponent); if (GEditor->PreviewPlatform.GetEffectivePreviewFeatureLevel() <= ERHIFeatureLevel::ES3_1) { MeshComponent->SetMobility(EComponentMobility::Static); } static const FTransform MeshTransform(FRotator(0.0, -90.0, 0.0), FVector::ZeroVector, FVector::OneVector); InOutParams.Scene->AddComponent(MeshComponent, MeshTransform); // @todo_pcg: These settings should all be exposed through InOutParams. Textures should probably have their own preview scene profile that gets selected automatically. InOutParams.Scene->SetFloorVisibility(false); InOutParams.Scene->SetEnvironmentVisibility(false); InOutParams.PreferredViewportType = ELevelViewportType::LVT_OrthoTop; InOutParams.EditorViewportClient->SetViewMode(EViewModeIndex::VMI_Unlit); const FIntPoint ViewportSize = InOutParams.EditorViewportClient->Viewport->GetSizeXY(); if (ViewportSize.X > 0 && ViewportSize.Y > 0) { // Bounds will be updated already by SetStaticMesh() call. InOutParams.FocusBounds = MeshComponent->Bounds; // Fit the orthographic zoom to the mesh. 0.8f is chosen arbitrarily to add some padding around the mesh. const float MeshUnitsPerPixel = FMath::Max(InOutParams.FocusBounds.BoxExtent.X / ViewportSize.X, InOutParams.FocusBounds.BoxExtent.Y / ViewportSize.Y) * 2.0f; InOutParams.FocusOrthoZoom = FMath::Clamp(MeshUnitsPerPixel * DEFAULT_ORTHOZOOM * 0.8f, MIN_ORTHOZOOM, MAX_ORTHOZOOM); } }
```

<a id="sym-582907"></a>

## FPCGBaseTextureDataVisualization::GetViewportSetupFunc::__anon0fa4e1aa0102

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGBaseTextureDataVisualization.cpp, строка 28 · function

```
FPCGBaseTextureDataVisualization::GetViewportSetupFunc::__anon0fa4e1aa0102(FPCGSceneSetupParams& InOutParams)
```

Лямбда AST · строки 28–114

```
27 Захват лямбды — [this, WeakData=TWeakObjectPtr<const UPCGTexture2DSingleBaseData>(Cast<UPCGTexture2DSingleBaseData>(Data))]
29 Вызывает check(InOutParams.Scene)
30 Вызывает check(InOutParams.EditorViewportClient)
31 Вызывает check(InOutParams.EditorViewportClient->Viewport)
33 Если (InOutParams.Resources.Num() != 2)
35   Завершает вызов без значения
38 Если (!WeakData.IsValid())
40   Вызывает UE_LOGF(LogPCG, Error, "Failed to setup data viewport, the data was lost or invalid.")
41   Завершает вызов без значения
44 Объявляет — TObjectPtr<UTexture> Texture = nullptr;
45 Объявляет — bool bIsTextureArray = false;
47 Если (WeakData->GetTextureResourceType() == EPCGTextureResourceType::TextureObject)
49   Записывает в Texture значение WeakData->GetTexture()
50   Записывает в bIsTextureArray значение WeakData->GetTextureRHI() && WeakData->GetTextureRHI()->GetDesc().Dimension == ETextureDimension::Texture2DArray
52 Иначе
52   Если (WeakData->GetTextureResourceType() == EPCGTextureResourceType::ExportedTexture)
54     Объявляет — FPCGVisualizationTexture2DParams VisParams;
55     Записывает в VisParams.TextureRHI значение WeakData->GetTextureRHI()
56     Записывает в VisParams.Resolution значение WeakData->GetResolution()
57     Записывает в VisParams.SliceIndex значение WeakData->GetTextureSlice()
59     Записывает в Texture значение UPCGVisualizationTexture2D::Create(VisParams)
60     Вызывает InOutParams.ManagedResources.Add(Texture)
62   Иначе
64     Вызывает UE_LOGF(LogPCG, Error, "Texture data uses an unsupported resource type for data viewport visualization.")
65     Завершает вызов без значения
68 Объявляет — UMaterialInterface* DebugMaterial = Cast<UMaterialInterface>(InOutParams.Resources[1]);
69 Объявляет — UMaterialInstanceDynamic* MaterialInstance = UMaterialInstanceDynamic::Create(DebugMaterial, GetTransientPackage());
71 Если (bIsTextureArray)
73   Вызывает MaterialInstance->SetTextureParameterValue(FName(TEXT("DebugTextureArray")), Texture)
74   Вызывает MaterialInstance->SetScalarParameterValue(FName(TEXT("SliceIndex")), WeakData->GetTextureSlice())
75   Вызывает MaterialInstance->SetScalarParameterValue(FName(TEXT("UseTextureArray")), 1.0f)
77 Иначе
79   Вызывает MaterialInstance->SetTextureParameterValue(FName(TEXT("DebugTexture")), Texture)
82 Вызывает InOutParams.ManagedResources.Add(MaterialInstance)
84 Объявляет — TObjectPtr<UStaticMeshComponent> MeshComponent = NewObject<UStaticMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient);
85 Вызывает MeshComponent->SetStaticMesh(Cast<UStaticMesh>(InOutParams.Resources[0]))
86 Вызывает MeshComponent->OverrideMaterials.Add(MaterialInstance)
87 Вызывает InOutParams.ManagedResources.Add(MeshComponent)
89 Если (GEditor->PreviewPlatform.GetEffectivePreviewFeatureLevel() <= ERHIFeatureLevel::ES3_1)
91   Вызывает MeshComponent->SetMobility(EComponentMobility::Static)
94 Объявляет — static const FTransform MeshTransform(FRotator(0.0, -90.0, 0.0), FVector::ZeroVector, FVector::OneVector);
95 Вызывает InOutParams.Scene->AddComponent(MeshComponent, MeshTransform)
98 Вызывает InOutParams.Scene->SetFloorVisibility(false)
99 Вызывает InOutParams.Scene->SetEnvironmentVisibility(false)
100 Записывает в InOutParams.PreferredViewportType значение ELevelViewportType::LVT_OrthoTop
101 Вызывает InOutParams.EditorViewportClient->SetViewMode(EViewModeIndex::VMI_Unlit)
103 Объявляет — const FIntPoint ViewportSize = InOutParams.EditorViewportClient->Viewport->GetSizeXY();
105 Если (ViewportSize.X > 0 && ViewportSize.Y > 0)
108   Записывает в InOutParams.FocusBounds значение MeshComponent->Bounds
111   Объявляет — const float MeshUnitsPerPixel = FMath::Max(InOutParams.FocusBounds.BoxExtent.X / ViewportSize.X, InOutParams.FocusBounds.BoxExtent.Y / ViewportSize.Y) * 2.0f;
112   Записывает в InOutParams.FocusOrthoZoom значение FMath::Clamp(MeshUnitsPerPixel * DEFAULT_ORTHOZOOM * 0.8f, MIN_ORTHOZOOM, MAX_ORTHOZOOM)
```

<a id="sym-582908"></a>

## FPCGCollisionVisProxy::GetTypeHash

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGCollisionVisComponent.cpp, строка 19 · function

```
SIZE_T FPCGCollisionVisProxy::GetTypeHash() const
```

AST · строки 19–23

```
21 Объявляет — static size_t UniquePointer;
22 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-582909"></a>

## FPCGCollisionVisProxy::FPCGCollisionVisProxy

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGCollisionVisComponent.cpp, строка 25 · function

```
FPCGCollisionVisProxy::FPCGCollisionVisProxy(UPCGCollisionVisComponent * Component)
```

AST · строки 25–31

```
26 Инициализирует — : FPrimitiveSceneProxy(Component)
28 Записывает в bWillEverBeLit значение false
29 Записывает в BodySetups значение Component->BodySetups
30 Записывает в BodyTransforms значение Component->BodyTransforms
```

<a id="sym-582910"></a>

## FPCGCollisionVisProxy::GetDynamicMeshElements

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGCollisionVisComponent.cpp, строка 33 · function

```
void FPCGCollisionVisProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 33–65

```
35 Если (AllowDebugViewmodes())
37   Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
39     Если (VisibilityMap & (1 << ViewIndex))
41       Объявляет — const FLinearColor DrawColor(GEngine->C_BrushWire);
42       Объявляет — const FColor DrawColorInFColor = DrawColor.ToFColor(true);
43       Объявляет — auto SolidMaterialInstance = new FColoredMaterialRenderProxy( GEngine->ShadedLevelColorationUnlitMaterial->GetRenderProxy(), DrawColor );
48       Вызывает Collector.RegisterOneFrameMaterialProxy(SolidMaterialInstance)
50       Объявляет — const FSceneView* View = Views[ViewIndex];
52       Цикл — for (int Instance = 0; Instance < BodySetups.Num(); ++Instance)
54         Объявляет — UBodySetup* BodySetup = BodySetups[Instance];
56         Если (BodySetup)
58           Объявляет — FTransform GeomTransform = BodyTransforms[Instance] * FTransform(GetLocalToWorld());
59           Вызывает BodySetup->AggGeom.GetAggGeom(GeomTransform, DrawColorInFColor, /*Material=*/SolidMaterialInstance, false, /*bSolid=*/ true, AlwaysHasVelocity(), ViewIndex, Collector)
```

<a id="sym-582911"></a>

## FPCGCollisionVisProxy::GetViewRelevance

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGCollisionVisComponent.cpp, строка 67 · function

```
FPrimitiveViewRelevance FPCGCollisionVisProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 67–82

```
69 Объявляет — bool bVisible = false;
71 Если (IsShown(View))
73   Записывает в bVisible значение true
76 Объявляет — FPrimitiveViewRelevance Result;
77 Записывает в Result.bDrawRelevance значение bVisible
78 Записывает в Result.bDynamicRelevance значение true
79 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
81 Возвращает Result
```

<a id="sym-582912"></a>

## FPCGCollisionVisProxy::GetMemoryFootprint

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGCollisionVisComponent.cpp, строка 84 · function

```
uint32 FPCGCollisionVisProxy::GetMemoryFootprint(void) const
```

AST · строки 84–84

```
84 Возвращает (sizeof(*this) + GetAllocatedSize())
```

<a id="sym-582913"></a>

## FPCGCollisionVisProxy::GetAllocatedSize

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGCollisionVisComponent.cpp, строка 85 · function

```
uint32 FPCGCollisionVisProxy::GetAllocatedSize(void) const
```

AST · строки 85–85

```
85 Возвращает (FPrimitiveSceneProxy::GetAllocatedSize())
```

<a id="sym-582914"></a>

## UPCGCollisionVisComponent::CreateSceneProxy

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGCollisionVisComponent.cpp, строка 91 · function

```
FPrimitiveSceneProxy * UPCGCollisionVisComponent::CreateSceneProxy()
```

AST · строки 91–94

```
93 Возвращает BodySetups.IsEmpty() ? nullptr : new FPCGCollisionVisProxy(this)
```

<a id="sym-582915"></a>

## UPCGCollisionVisComponent::CalcBounds

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGCollisionVisComponent.cpp, строка 96 · function

```
FBoxSphereBounds UPCGCollisionVisComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 96–125

```
98 Если (BodySetups.IsEmpty())
100   Возвращает FBoxSphereBounds(LocalToWorld.GetLocation(), FVector::ZeroVector, 0.f)
102 Иначе
104   Объявляет — FBoxSphereBounds NewBounds(EForceInit::ForceInit);
105   Объявляет — bool bHasBounds = false;
107   Цикл — for (int Instance = 0; Instance < BodySetups.Num(); ++Instance)
109     Объявляет — FBoxSphereBounds InstanceBounds;
110     Вызывает BodySetups[Instance]->AggGeom.CalcBoxSphereBounds(InstanceBounds, BodyTransforms[Instance] * LocalToWorld)
112     Если (bHasBounds)
114       Записывает в NewBounds значение NewBounds + InstanceBounds
116     Иначе
118       Записывает в bHasBounds значение true
119       Записывает в NewBounds значение InstanceBounds
123   Возвращает NewBounds
```

<a id="sym-582916"></a>

## UPCGCollisionVisComponent::SetBodySetup

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGCollisionVisComponent.cpp, строка 127 · function

```
void UPCGCollisionVisComponent::SetBodySetup(UBodySetup * InBodySetup)
```

AST · строки 127–137

```
129 Вызывает BodySetups.Reset()
130 Вызывает BodyTransforms.Reset()
132 Если (InBodySetup)
134   Вызывает BodySetups.Add(InBodySetup)
135   Вызывает BodyTransforms.Add(FTransform::Identity)
```

<a id="sym-582917"></a>

## UPCGCollisionVisComponent::AddBodySetup

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGCollisionVisComponent.cpp, строка 139 · function

```
void UPCGCollisionVisComponent::AddBodySetup(UBodySetup * InBodySetup,const FTransform & InBodyTransform)
```

AST · строки 139–146

```
141 Если (InBodySetup)
143   Вызывает BodySetups.Add(InBodySetup)
144   Вызывает BodyTransforms.Add(InBodyTransform)
```

<a id="sym-582918"></a>

## FPCGDataViewVisualization::ExecuteDebugDisplay

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGDataViewVisualization.cpp, строка 9 · function

```
void FPCGDataViewVisualization::ExecuteDebugDisplay(FPCGContext * Context,const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data,AActor * TargetActor) const
```

AST · строки 9–12

```
10 Пустое тело функции.
```

<a id="sym-582919"></a>

## FPCGDataViewVisualization::GetTableVisualizerInfoWithDomain

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGDataViewVisualization.cpp, строка 15 · function

```
FPCGTableVisualizerInfo FPCGDataViewVisualization::GetTableVisualizerInfoWithDomain(const UPCGData * Data,const FPCGMetadataDomainID & DomainID) const
```

AST · строки 15–108

```
17 Объявляет — const UPCGDataViewData* DataViewData = Cast<UPCGDataViewData>(Data);
18 Если (!DataViewData)
20   Возвращает FPCGTableVisualizerInfo{}
24 Объявляет — const FPCGDataView& DataView = DataViewData->GetDataView();
25 Если (const UPCGData* ViewedData = DataView.ViewedData)
27   Объявляет — const FPCGDataVisualizationRegistry& DataVisRegistry = FPCGModule::GetConstPCGDataVisualizationRegistry();
29   Если (const IPCGDataVisualization* DataVisualization = DataVisRegistry.GetDataVisualization(ViewedData->GetClass()))
31     Возвращает DataVisualization->GetTableVisualizerInfoWithDomain(ViewedData, DomainID)
34   Объявляет — FPCGTableVisualizerInfo Info;
35   Записывает в Info.Data значение ViewedData
37   Если (DataView.Selection.bAllAttributes)
39     Вызывает PCGDataVisualizationHelpers::CreateDefaultMetadataColumnInfos(ViewedData, DomainID)
40     Возвращает Info
44   Объявляет — const UPCGMetadata* Metadata = ViewedData->ConstMetadata();
45   Вызывает check(Metadata)
47   Объявляет — const FPCGMetadataDomain* MetadataDomain = Metadata ? Metadata->GetConstMetadataDomain(DomainID) : nullptr;
48   Если (!MetadataDomain)
50     Возвращает FPCGTableVisualizerInfo{}
54   Объявляет — TArray<FPCGAttributePropertySelector> Attributes = DataView.Selection.Attributes;
55   Объявляет — FPCGAttributePropertySelector IndexSelector = FPCGAttributePropertySelector::CreateExtraPropertySelector(EPCGExtraProperties::Index);
56   Объявляет — const int32 IndexIndex = Attributes.IndexOfByPredicate([&IndexSelector](const FPCGAttributePropertySelector& Selector) { return Selector == IndexSelector; });
61   Если (IndexIndex > 0)
63     Вызывает Attributes.Swap(0, IndexIndex)
66   Перебор — for (const FPCGAttributePropertySelector& Selector : Attributes)
68     Объявляет — const FName AttributeName = Selector.IsBasicAttribute() ? Selector.GetAttributeName() : Selector.GetPropertyName();
69     Объявляет — FPCGMetadataDomainID ID = ViewedData->GetMetadataDomainIDFromSelector(Selector);
70     Если (MetadataDomain->HasAttribute(AttributeName) && ID == DomainID)
72       Объявляет — auto AddInfo = [ViewedData, &Info]<typename T>(T, const FPCGAttributePropertySelector& InSelector) { PCGDataVisualizationHelpers::AddTypedColumnInfo<T>(Info, ViewedData, InSelector); };
77       Объявляет — const FPCGMetadataAttributeBase* AttributeBase = MetadataDomain->GetConstAttribute(AttributeName);
78       Вызывает PCGMetadataAttribute::CallbackWithRightType(AttributeBase->GetTypeId(), AddInfo, Selector)
82   Если (!Info.ColumnInfos.IsEmpty())
85     Объявляет — const bool bHasIndex = Info.ColumnInfos.ContainsByPredicate([&IndexSelector](const FPCGTableVisualizerColumnInfo& ColumnInfo) { return ColumnInfo.Id == IndexSelector.GetPropertyName(); });
90     Если (bHasIndex)
93       Вызывает ensure(Info.ColumnInfos[0].Id == IndexSelector.GetExtraNames()[0])
94       Записывает в Info.SortingColumn значение Info.ColumnInfos[0].Id
96     Иначе
98       Вызывает ViewedData->SetDomainFromDomainID(DomainID, IndexSelector)
99       Вызывает PCGDataVisualizationHelpers::AddColumnInfo(Info, ViewedData, IndexSelector)
100       Записывает в Info.SortingColumn значение Info.ColumnInfos.Last().Id
104   Возвращает Info
107 Возвращает FPCGTableVisualizerInfo{}
```

<a id="sym-582920"></a>

## FPCGDataViewVisualization::GetTableVisualizerInfoWithDomain::__anon58bc13d90102

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGDataViewVisualization.cpp, строка 57 · function

```
FPCGDataViewVisualization::GetTableVisualizerInfoWithDomain::__anon58bc13d90102(const FPCGAttributePropertySelector& Selector)
```

Лямбда AST · строки 57–59

```
56 Захват лямбды — [&IndexSelector]
58 Возвращает Selector == IndexSelector
```

<a id="sym-582921"></a>

## FPCGDataViewVisualization::GetTableVisualizerInfoWithDomain::__anon58bc13d90202

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGDataViewVisualization.cpp, строка 86 · function

```
FPCGDataViewVisualization::GetTableVisualizerInfoWithDomain::__anon58bc13d90202(const FPCGTableVisualizerColumnInfo& ColumnInfo)
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — [&IndexSelector]
87 Возвращает ColumnInfo.Id == IndexSelector.GetPropertyName()
```

<a id="sym-582922"></a>

## FPCGDataViewVisualization::GetDomainDisplayNameForInspection

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGDataViewVisualization.cpp, строка 110 · function

```
FString FPCGDataViewVisualization::GetDomainDisplayNameForInspection(const UPCGData * Data,const FPCGMetadataDomainID & DomainID) const
```

AST · строки 110–124

```
112 Если (const UPCGDataViewData* DataViewData = Cast<UPCGDataViewData>(Data))
114   Объявляет — const FPCGDataView& DataView = DataViewData->GetDataView();
115   Если (const UPCGData* ViewedData = Cast<UPCGData>(DataView.ViewedData))
117     Объявляет — FPCGAttributePropertySelector Selector;
118     Вызывает ViewedData->SetDomainFromDomainID(DomainID, Selector)
119     Возвращает Selector.GetDomainName().ToString()
123 Возвращает {}
```

<a id="sym-582923"></a>

## PCGDataVisualizationHelpers::AddColumnInfo

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGDataVisualizationHelpers.cpp, строка 25 · function

```
void PCGDataVisualizationHelpers::AddColumnInfo(FPCGTableVisualizerInfo & OutInfo,const UPCGData * Data,const FPCGAttributePropertySelector & InSelector,const FColumnInfoOverrides & Overrides)
```

AST · строки 25–91

```
27 Объявляет — FPCGTableVisualizerColumnInfo& ColumnInfo = OutInfo.ColumnInfos.Emplace_GetRef();
29 Записывает в ColumnInfo.Accessor значение Overrides.CreateAccessorFuncOverride ? Overrides.CreateAccessorFuncOverride() : TSharedPtr<const IPCGAttributeAccessor>(PCGAttributeAccessorHelpers::CreateConstAccessor(Data, InSelector).Release())
30 Записывает в ColumnInfo.AccessorKeys значение Overrides.CreateAccessorKeysFuncOverride ? Overrides.CreateAccessorKeysFuncOverride() : TSharedPtr<const IPCGAttributeAccessorKeys>(PCGAttributeAccessorHelpers::CreateConstKeys(Data, InSelector).Release())
32 Если (ensure(ColumnInfo.Accessor))
34   Объявляет — const uint16 Type = Overrides.TypeOverride == EPCGMetadataTypes::Unknown ? ColumnInfo.Accessor->GetUnderlyingType() : static_cast<uint16>(Overrides.TypeOverride);
36   Если (!Overrides.TooltipOverride.IsEmpty())
38     Записывает в ColumnInfo.Tooltip значение Overrides.TooltipOverride
41   Если (Overrides.bAddTypeToTooltip)
43     Объявляет — FText TypeNameText;
44     Если (Overrides.TypeOverride != EPCGMetadataTypes::Unknown)
46       Объявляет — FPCGMetadataAttributeDesc Desc{};
47       Записывает в Desc.ValueType значение Overrides.TypeOverride
48       Записывает в TypeNameText значение Desc.GetTypeText()
50     Иначе
52       Записывает в TypeNameText значение ColumnInfo.Accessor->GetUnderlyingDesc().GetTypeText()
55     Если (!ColumnInfo.Tooltip.IsEmpty())
57       Записывает в ColumnInfo.Tooltip значение FText::Format(INVTEXT("{0} ({1})"), ColumnInfo.Tooltip, TypeNameText)
59     Иначе
61       Записывает в ColumnInfo.Tooltip значение TypeNameText
65   Если (Overrides.bIsConstantValueCompressed)
67     Записывает в ColumnInfo.Tooltip значение FText::Format(INVTEXT("{0}\n\n{1}"), ColumnInfo.Tooltip, PCGDataVisualizationConstants::TEXT_ConstantValueCompressedAttribute)
70   Если (PCG::Private::IsOfTypes<FString>(Type))
72     Записывает в ColumnInfo.CellAlignment значение EPCGTableVisualizerCellAlignment::Left
73     Записывает в ColumnInfo.Width значение PCGEditorGraphAttributeListView::MaxColumnWidth
76   Если (!Overrides.LabelOverride.IsEmpty())
78     Записывает в ColumnInfo.Label значение Overrides.LabelOverride
80   Иначе
80     Если (InSelector.GetName() == NAME_None)
82       Записывает в ColumnInfo.Label значение FText::Format(LOCTEXT("NoneLabelFormat", "{1} ({0})"), UEnum::GetDisplayValueAsText(static_cast<EPCGMetadataTypes>(ColumnInfo.Accessor->GetUnderlyingType())), InSelector.GetDisplayText(/*bSkipDomain=*/true))
84     Иначе
86       Записывает в ColumnInfo.Label значение InSelector.GetDisplayText(/*bSkipDomain=*/true)
89   Записывает в ColumnInfo.Id значение *ColumnInfo.Label.ToString()
```

<a id="sym-582924"></a>

## PCGDataVisualizationHelpers::AddColumnInfoExtraNames

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGDataVisualizationHelpers.cpp, строка 93 · function

```
void PCGDataVisualizationHelpers::AddColumnInfoExtraNames(FPCGTableVisualizerInfo & OutInfo,const UPCGData * Data,const FPCGAttributePropertySelector & BaseSelector,const TArray<FString> & AllExtraNames,const FColumnInfoOverrides & Overrides)
```

AST · строки 93–102

```
95 Объявляет — FPCGAttributePropertySelector SelectorCopy = BaseSelector;
96 Объявляет — FString& SelectorExtraName = SelectorCopy.GetExtraNamesMutable().Emplace_GetRef();
97 Перебор — for (const FString& ExtraName : AllExtraNames)
99   Записывает в SelectorExtraName значение ExtraName
100   Вызывает AddColumnInfo(OutInfo, Data, SelectorCopy, Overrides)
```

<a id="sym-582925"></a>

## PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGDataVisualizationHelpers.cpp, строка 104 · function

```
void PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl(FPCGTableVisualizerInfo & OutInfo,const UPCGData * Data,const FPCGAttributePropertySelector & InSelector,const FColumnInfoOverrides & Overrides)
```

AST · строки 104–107

```
106 Вызывает AddColumnInfoExtraNames(OutInfo, Data, InSelector, {TEXT("X"), TEXT("Y")}, Overrides)
```

<a id="sym-582926"></a>

## PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGDataVisualizationHelpers.cpp, строка 109 · function

```
void PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl(FPCGTableVisualizerInfo & OutInfo,const UPCGData * Data,const FPCGAttributePropertySelector & InSelector,const FColumnInfoOverrides & Overrides)
```

AST · строки 109–112

```
111 Вызывает AddColumnInfoExtraNames(OutInfo, Data, InSelector, {TEXT("X"), TEXT("Y"), TEXT("Z")}, Overrides)
```

<a id="sym-582927"></a>

## PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGDataVisualizationHelpers.cpp, строка 114 · function

```
void PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl(FPCGTableVisualizerInfo & OutInfo,const UPCGData * Data,const FPCGAttributePropertySelector & InSelector,const FColumnInfoOverrides & Overrides)
```

AST · строки 114–117

```
116 Вызывает AddColumnInfoExtraNames(OutInfo, Data, InSelector, {TEXT("X"), TEXT("Y"), TEXT("Z"), TEXT("W")}, Overrides)
```

<a id="sym-582928"></a>

## PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGDataVisualizationHelpers.cpp, строка 119 · function

```
void PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl(FPCGTableVisualizerInfo & OutInfo,const UPCGData * Data,const FPCGAttributePropertySelector & InSelector,const FColumnInfoOverrides & Overrides)
```

AST · строки 119–122

```
121 Вызывает AddColumnInfoExtraNames(OutInfo, Data, InSelector, {TEXT("R"), TEXT("G"), TEXT("B"), TEXT("A")}, Overrides)
```

<a id="sym-582929"></a>

## PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGDataVisualizationHelpers.cpp, строка 124 · function

```
void PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl(FPCGTableVisualizerInfo & OutInfo,const UPCGData * Data,const FPCGAttributePropertySelector & InSelector,const FColumnInfoOverrides & Overrides)
```

AST · строки 124–127

```
126 Возвращает AddTypedColumnInfo<FVector4>(OutInfo, Data, InSelector, Overrides)
```

<a id="sym-582930"></a>

## PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGDataVisualizationHelpers.cpp, строка 129 · function

```
void PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl(FPCGTableVisualizerInfo & OutInfo,const UPCGData * Data,const FPCGAttributePropertySelector & InSelector,const FColumnInfoOverrides & Overrides)
```

AST · строки 129–132

```
131 Вызывает AddColumnInfoExtraNames(OutInfo, Data, InSelector, {TEXT("Roll"), TEXT("Pitch"), TEXT("Yaw")}, Overrides)
```

<a id="sym-582931"></a>

## PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGDataVisualizationHelpers.cpp, строка 134 · function

```
void PCGDataVisualizationHelpers::AddTypedColumnInfo_Impl(FPCGTableVisualizerInfo & OutInfo,const UPCGData * Data,const FPCGAttributePropertySelector & InSelector,const FColumnInfoOverrides & Overrides)
```

AST · строки 134–147

```
136 Объявляет — FPCGAttributePropertySelector SelectorCopy = InSelector;
137 Объявляет — FString& SelectorExtraName = SelectorCopy.GetExtraNamesMutable().Emplace_GetRef();
139 Записывает в SelectorExtraName значение TEXT("Position")
140 Вызывает AddTypedColumnInfo<FVector>(OutInfo, Data, SelectorCopy, Overrides)
142 Записывает в SelectorExtraName значение TEXT("Rotation")
143 Вызывает AddTypedColumnInfo<FRotator>(OutInfo, Data, SelectorCopy, Overrides)
145 Записывает в SelectorExtraName значение TEXT("Scale")
146 Вызывает AddTypedColumnInfo<FVector>(OutInfo, Data, SelectorCopy, Overrides)
```

<a id="sym-582932"></a>

## PCGDataVisualizationHelpers::CreateMetadataColumnInfos

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGDataVisualizationHelpers.cpp, строка 149 · function

```
void PCGDataVisualizationHelpers::CreateMetadataColumnInfos(const UPCGData * Data,FPCGTableVisualizerInfo & OutInfo,const FPCGMetadataDomainID & DomainID)
```

AST · строки 149–197

```
151 Объявляет — const UPCGMetadata* Metadata = Data->ConstMetadata();
152 Если (!Metadata)
154   Завершает вызов без значения
157 Объявляет — const FPCGMetadataDomain* MetadataDomain = Metadata->GetConstMetadataDomain(DomainID);
158 Если (!MetadataDomain)
160   Завершает вызов без значения
163 Объявляет — TArray<FName> AttributeNames;
164 Объявляет — TArray<EPCGMetadataTypes> AttributeTypes;
165 Вызывает MetadataDomain->GetAttributes(AttributeNames, AttributeTypes)
168 Объявляет — FPCGAttributePropertySelector Selector{};
169 Вызывает Data->SetDomainFromDomainID(DomainID, Selector)
171 Объявляет — auto AddInfo = [Data, &OutInfo, &Selector]<typename T>(T, const FName AttributeName) -> bool { Selector.SetAttributeName(AttributeName); AddTypedColumnInfo<T>(OutInfo, Data, Selector); return true; };
178 Цикл — for (int32 I = 0; I < AttributeNames.Num(); I++)
180   Объявляет — const FPCGMetadataAttributeBase* Attribute = MetadataDomain->GetConstAttribute(AttributeNames[I]);
182   Объявляет — const bool bColumnAdded = PCGMetadataAttribute::CallbackWithRightType(static_cast<uint16>(AttributeTypes[I]), AddInfo, AttributeNames[I]);
185   Если (!bColumnAdded && Attribute)
187     Объявляет — FPCGTableVisualizerColumnInfo& ColumnInfo = OutInfo.ColumnInfos.Emplace_GetRef();
188     Записывает в ColumnInfo.Label значение FText::FromName(AttributeNames[I])
189     Записывает в ColumnInfo.Id значение AttributeNames[I] == NAME_None ? TEXT("AttrNone") : AttributeNames[I]
190     Записывает в ColumnInfo.UnderlyingAttribute значение Attribute
191     Вызывает Selector.SetAttributeName(AttributeNames[I])
192     Записывает в ColumnInfo.Accessor значение TSharedPtr<const IPCGAttributeAccessor>(PCGAttributeAccessorHelpers::CreateConstAccessor(Data, Selector).Release())
193     Записывает в ColumnInfo.AccessorKeys значение TSharedPtr<const IPCGAttributeAccessorKeys>(PCGAttributeAccessorHelpers::CreateConstKeys(Data, Selector).Release())
194     Записывает в ColumnInfo.Tooltip значение ColumnInfo.Accessor ? ColumnInfo.Accessor->GetUnderlyingDesc().GetTypeText() : FText{}
```

<a id="sym-582933"></a>

## PCGDataVisualizationHelpers::CreateDefaultMetadataColumnInfos

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGDataVisualizationHelpers.cpp, строка 199 · function

```
FPCGTableVisualizerInfo PCGDataVisualizationHelpers::CreateDefaultMetadataColumnInfos(const UPCGData * Data,const FPCGMetadataDomainID & DomainID)
```

AST · строки 199–223

```
201 Вызывает check(Data)
203 Объявляет — const UPCGMetadata* Metadata = Data->ConstMetadata();
204 Объявляет — const FPCGMetadataDomain* MetadataDomain = Metadata ? Metadata->GetConstMetadataDomain(DomainID) : nullptr;
205 Если (!MetadataDomain)
207   Возвращает {}
210 Объявляет — FPCGTableVisualizerInfo Info;
211 Записывает в Info.Data значение Data
213 Объявляет — FPCGAttributePropertySelector IndexSelector = FPCGAttributePropertySelector::CreateExtraPropertySelector(EPCGExtraProperties::Index);
214 Вызывает Data->SetDomainFromDomainID(DomainID, IndexSelector)
216 Вызывает AddColumnInfo(Info, Data, IndexSelector)
217 Записывает в Info.SortingColumn значение Info.ColumnInfos.Last().Id
220 Вызывает CreateMetadataColumnInfos(Data, Info, DomainID)
222 Возвращает Info
```

<a id="sym-582934"></a>

## IPCGLandscapeDataVisualization::CollapseToDebugBasePointData

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGLandscapeDataVisualization.cpp, строка 10 · function

```
const UPCGBasePointData * IPCGLandscapeDataVisualization::CollapseToDebugBasePointData(FPCGContext * Context,const UPCGData * Data) const
```

AST · строки 10–34

```
12 Объявляет — const UPCGLandscapeData* LandscapeData = Cast<UPCGLandscapeData>(Data);
14 Если (!LandscapeData)
16   Возвращает nullptr
19 Объявляет — const int32 NumPointsUpperBound = FMath::Max(1, GetDefault<UPCGEditorSettings>()->TargetNumPointsForDebug);
21 Объявляет — const FBox Bounds = LandscapeData->GetBounds();
22 Объявляет — const double BoundsSurface = (Bounds.Max.X - Bounds.Min.X) * (Bounds.Max.Y - Bounds.Min.Y);
23 Объявляет — const double Extents = FMath::Max(1.0, FMath::Sqrt(BoundsSurface / NumPointsUpperBound) * 0.5);
25 Объявляет — const PCGSurfaceSampler::FSurfaceSamplerParams SamplerParams { .PointsPerSquaredMeter = 99999999.0f, // Big number to make sure we saturate the random process to always select a cell to spawn in. .PointExtents = FVector(Extents, Extents, Extents), .Looseness = 0, .bApplyDensityToPoints = false };
33 Возвращает PCGSurfaceSampler::SampleSurface(Context, SamplerParams, LandscapeData, nullptr, Bounds)
```

<a id="sym-582935"></a>

## IPCGParamDataVisualization::GetTableVisualizerInfoWithDomain

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGParamDataVisualization.cpp, строка 11 · function

```
FPCGTableVisualizerInfo IPCGParamDataVisualization::GetTableVisualizerInfoWithDomain(const UPCGData * Data,const FPCGMetadataDomainID & DomainID) const
```

Возвращает результат PCGDataVisualizationHelpers::CreateDefaultMetadataColumnInfos с аргументами Data, DomainID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает PCGDataVisualizationHelpers::CreateDefaultMetadataColumnInfos(Data, DomainID)
```

<a id="sym-582936"></a>

## FPCGPolygon2DDataVisualization::GetTableVisualizerInfoWithDomain

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGPolygon2DDataVisualization.cpp, строка 13 · function

```
FPCGTableVisualizerInfo FPCGPolygon2DDataVisualization::GetTableVisualizerInfoWithDomain(const UPCGData * Data,const FPCGMetadataDomainID & DomainID) const
```

AST · строки 13–126

```
15 Объявляет — using namespace PCGDataVisualizationHelpers;
17 Объявляет — const UPCGPolygon2DData* PolygonData = Cast<UPCGPolygon2DData>(Data);
18 Если (!PolygonData)
20   Если (const UPCGPolygon2DInteriorSurfaceData* PolygonSurfaceData = Cast<UPCGPolygon2DInteriorSurfaceData>(Data))
22     Записывает в PolygonData значение PolygonSurfaceData->GetPolygonData()
26 Объявляет — FPCGTableVisualizerInfo Info;
27 Записывает в Info.Data значение PolygonData
29 Если (!PolygonData)
31   Возвращает Info
34 Если (DomainID == PCGMetadataDomainID::Data)
37   Объявляет — FPCGAttributePropertySelector IndexSelector = FPCGAttributePropertySelector::CreateExtraPropertySelector(EPCGExtraProperties::Index, PCGDataConstants::DataDomainName);
38   Вызывает AddColumnInfo(Info, PolygonData, IndexSelector)
39   Записывает в Info.SortingColumn значение Info.ColumnInfos.Last().Id
42   Вызывает AddPropertyEnumColumnInfo<FTransform>(Info, PolygonData, EPCGPolygon2DDataProperties::Transform)
43   Вызывает AddPropertyEnumColumnInfo<double>(Info, PolygonData, EPCGPolygon2DDataProperties::Area)
44   Вызывает AddPropertyEnumColumnInfo<double>(Info, PolygonData, EPCGPolygon2DDataProperties::Perimeter)
45   Вызывает AddPropertyEnumColumnInfo<FVector2d>(Info, PolygonData, EPCGPolygon2DDataProperties::BoundsMin)
46   Вызывает AddPropertyEnumColumnInfo<FVector2d>(Info, PolygonData, EPCGPolygon2DDataProperties::BoundsMax)
47   Вызывает AddPropertyEnumColumnInfo<int32>(Info, PolygonData, EPCGPolygon2DDataProperties::SegmentCount)
48   Вызывает AddPropertyEnumColumnInfo<int32>(Info, PolygonData, EPCGPolygon2DDataProperties::OuterSegmentCount)
49   Вызывает AddPropertyEnumColumnInfo<int32>(Info, PolygonData, EPCGPolygon2DDataProperties::HoleCount)
50   Вызывает AddPropertyEnumColumnInfo<int32>(Info, PolygonData, EPCGPolygon2DDataProperties::LongestOuterSegmentIndex)
51   Вызывает AddPropertyEnumColumnInfo<bool>(Info, PolygonData, EPCGPolygon2DDataProperties::IsClockwise)
54   Вызывает CreateMetadataColumnInfos(PolygonData, Info, PCGMetadataDomainID::Data)
56 Иначе
56   Если (DomainID == PCGMetadataDomainID::Elements)
59     Объявляет — FPCGAttributePropertySelector IndexSelector = FPCGAttributePropertySelector::CreateExtraPropertySelector(EPCGExtraProperties::Index, PCGPolygon2DData::VertexDomainName);
60     Вызывает AddColumnInfo(Info, PolygonData, IndexSelector)
61     Записывает в Info.SortingColumn значение Info.ColumnInfos.Last().Id
64     Вызывает AddPropertyEnumColumnInfo<FVector>(Info, PolygonData, EPCGPolygon2DProperties::Position)
65     Вызывает AddPropertyEnumColumnInfo<FRotator>(Info, PolygonData, EPCGPolygon2DProperties::Rotation)
66     Вызывает AddPropertyEnumColumnInfo<int32>(Info, PolygonData, EPCGPolygon2DProperties::SegmentIndex)
67     Вызывает AddPropertyEnumColumnInfo<int32>(Info, PolygonData, EPCGPolygon2DProperties::HoleIndex)
68     Вызывает AddPropertyEnumColumnInfo<double>(Info, PolygonData, EPCGPolygon2DProperties::SegmentLength)
69     Вызывает AddPropertyEnumColumnInfo<FVector2d>(Info, PolygonData, EPCGPolygon2DProperties::LocalPosition)
70     Вызывает AddPropertyEnumColumnInfo<FRotator>(Info, PolygonData, EPCGPolygon2DProperties::LocalRotation)
73     Вызывает CreateMetadataColumnInfos(PolygonData, Info, PCGMetadataDomainID::Elements)
76     Записывает в Info.FocusOnDataCallback значение [](const UPCGData* Data, TArrayView<const int> Indices) { const UPCGPolygon2DData* PolygonData = Cast<UPCGPolygon2DData>(Data); if (!PolygonData) { if (const UPCGPolygon2DInteriorSurfaceData* PolygonSurfaceData = Cast<UPCGPolygon2DInteriorSurfaceData>(Data)) { PolygonData = PolygonSurfaceData->GetPolygonData(); } } if (!PolygonData) { return; } FBox BoundingBox(EForceInit::ForceInit); if (Indices.IsEmpty()) { BoundingBox = PolygonData->GetBounds(); } else { const FTransform& Transform = PolygonData->GetTransform(); const TMap<int, TPair<int, int>>& VertexIndexToSegmentAndHoleIndices = PolygonData->GetSegmentIndexToSegmentAndHoleIndices(); const UE::Geometry::FGeneralPolygon2d& Polygon = PolygonData->GetPolygon(); const FVector HalfExtents(50.0); for (const int& Index : Indices) { if (const TPair<int, int>* SegmentAndHoleIndex = VertexIndexToSegmentAndHoleIndices.Find(Index)) { FVector2D VertexPosition = Polygon.Segment(SegmentAndHoleIndex->Key, SegmentAndHoleIndex->Value).StartPoint(); FVector VertexWorldPosition = Transform.TransformPosition(FVector(VertexPosition, 0.0)); FBox PointBoundingBox(VertexWorldPosition + HalfExtents, VertexWorldPosition - HalfExtents); BoundingBox += PointBoundingBox; } } } if (GEditor && BoundingBox.IsValid) { GEditor->MoveViewportCamerasToBox(BoundingBox, /*bActiveViewportOnly=*/true, /*DrawDebugBoxTimeInSeconds=*/2.5f); } }
125 Возвращает Info
```

<a id="sym-582937"></a>

## FPCGPolygon2DDataVisualization::GetTableVisualizerInfoWithDomain::__anone2fd301c0102

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGPolygon2DDataVisualization.cpp, строка 77 · function

```
FPCGPolygon2DDataVisualization::GetTableVisualizerInfoWithDomain::__anone2fd301c0102(const UPCGData* Data, TArrayView<const int> Indices)
```

Лямбда AST · строки 77–122

```
76 Захват лямбды — []
78 Объявляет — const UPCGPolygon2DData* PolygonData = Cast<UPCGPolygon2DData>(Data);
79 Если (!PolygonData)
81   Если (const UPCGPolygon2DInteriorSurfaceData* PolygonSurfaceData = Cast<UPCGPolygon2DInteriorSurfaceData>(Data))
83     Записывает в PolygonData значение PolygonSurfaceData->GetPolygonData()
87 Если (!PolygonData)
89   Завершает вызов без значения
92 Объявляет — FBox BoundingBox(EForceInit::ForceInit);
94 Если (Indices.IsEmpty())
96   Записывает в BoundingBox значение PolygonData->GetBounds()
98 Иначе
100   Объявляет — const FTransform& Transform = PolygonData->GetTransform();
101   Объявляет — const TMap<int, TPair<int, int>>& VertexIndexToSegmentAndHoleIndices = PolygonData->GetSegmentIndexToSegmentAndHoleIndices();
102   Объявляет — const UE::Geometry::FGeneralPolygon2d& Polygon = PolygonData->GetPolygon();
103   Объявляет — const FVector HalfExtents(50.0);
105   Перебор — for (const int& Index : Indices)
107     Если (const TPair<int, int>* SegmentAndHoleIndex = VertexIndexToSegmentAndHoleIndices.Find(Index))
109       Объявляет — FVector2D VertexPosition = Polygon.Segment(SegmentAndHoleIndex->Key, SegmentAndHoleIndex->Value).StartPoint();
110       Объявляет — FVector VertexWorldPosition = Transform.TransformPosition(FVector(VertexPosition, 0.0));
112       Объявляет — FBox PointBoundingBox(VertexWorldPosition + HalfExtents, VertexWorldPosition - HalfExtents);
113       Обновляет BoundingBox операцией += с PointBoundingBox
118 Если (GEditor && BoundingBox.IsValid)
120   Вызывает GEditor->MoveViewportCamerasToBox(BoundingBox, /*bActiveViewportOnly=*/true, /*DrawDebugBoxTimeInSeconds=*/2.5f)
```

<a id="sym-582938"></a>

## FPCGPolygon2DDataVisualization::GetViewportSetupFunc

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGPolygon2DDataVisualization.cpp, строка 128 · function

```
FPCGSetupSceneFunc FPCGPolygon2DDataVisualization::GetViewportSetupFunc(const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data) const
```

AST · строки 128–201

```
130 Возвращает [this, Data](FPCGSceneSetupParams& InOutParams) { check(InOutParams.Scene); check(InOutParams.EditorViewportClient); const UPCGPolygon2DData* PolygonData = Cast<UPCGPolygon2DData>(Data); if (!PolygonData) { if (const UPCGPolygon2DInteriorSurfaceData* PolygonSurfaceData = Cast<UPCGPolygon2DInteriorSurfaceData>(Data)) { PolygonData = PolygonSurfaceData->GetPolygonData(); } } if (!PolygonData) { return; } const FTransform& Transform = PolygonData->GetTransform(); auto CreateSplineComponent = [PolygonData, &InOutParams, &Transform](const UE::Geometry::FPolygon2d& Polygon) { TObjectPtr<USplineComponent> SplineComponent = NewObject<USplineComponent>(GetTransientPackage(), NAME_None, RF_Transient); // Setup spline - done similarly to the Create Spline node. { // Create points TArray<FSplinePoint> SplinePoints; const TArray<FVector2d>& PolygonVertices = Polygon.GetVertices(); SplinePoints.Reserve(PolygonVertices.Num()); for(int VertexIndex = 0; VertexIndex < PolygonVertices.Num(); ++VertexIndex) { SplinePoints.Emplace(static_cast<float>(VertexIndex), FVector(PolygonVertices[VertexIndex], 0.0), ESplinePointType::Linear); } // Set points to component SplineComponent->SetWorldTransform(Transform); SplineComponent->DefaultUpVector = Transform.GetRotation().GetUpVector(); SplineComponent->ClearSplinePoints(/*bUpdateSpline=*/false); SplineComponent->AddPoints(SplinePoints, /*bUpdateSpline=*/false); SplineComponent->SetClosedLoop(true); SplineComponent->UpdateSpline(); SplineComponent->UpdateBounds(); } if (GEditor->PreviewPlatform.GetEffectivePreviewFeatureLevel() <= ERHIFeatureLevel::ES3_1) { SplineComponent->SetMobility(EComponentMobility::Static); } InOutParams.ManagedResources.Add(SplineComponent); InOutParams.Scene->AddComponent(SplineComponent, Transform); return SplineComponent; }; TObjectPtr<USplineComponent> OuterPolygon = CreateSplineComponent(PolygonData->GetPolygon().GetOuter()); for (const UE::Geometry::FPolygon2d& Hole : PolygonData->GetPolygon().GetHoles()) { CreateSplineComponent(Hole); } InOutParams.FocusBounds = OuterPolygon->CalcBounds(Transform); }
```

<a id="sym-582939"></a>

## FPCGPolygon2DDataVisualization::GetViewportSetupFunc::__anone2fd301c0202

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGPolygon2DDataVisualization.cpp, строка 131 · function

```
FPCGPolygon2DDataVisualization::GetViewportSetupFunc::__anone2fd301c0202(FPCGSceneSetupParams& InOutParams)
```

Лямбда AST · строки 131–200

```
130 Захват лямбды — [this, Data]
132 Вызывает check(InOutParams.Scene)
133 Вызывает check(InOutParams.EditorViewportClient)
135 Объявляет — const UPCGPolygon2DData* PolygonData = Cast<UPCGPolygon2DData>(Data);
137 Если (!PolygonData)
139   Если (const UPCGPolygon2DInteriorSurfaceData* PolygonSurfaceData = Cast<UPCGPolygon2DInteriorSurfaceData>(Data))
141     Записывает в PolygonData значение PolygonSurfaceData->GetPolygonData()
145 Если (!PolygonData)
147   Завершает вызов без значения
150 Объявляет — const FTransform& Transform = PolygonData->GetTransform();
152 Объявляет — auto CreateSplineComponent = [PolygonData, &InOutParams, &Transform](const UE::Geometry::FPolygon2d& Polygon) { TObjectPtr<USplineComponent> SplineComponent = NewObject<USplineComponent>(GetTransientPackage(), NAME_None, RF_Transient); // Setup spline - done similarly to the Create Spline node. { // Create points TArray<FSplinePoint> SplinePoints; const TArray<FVector2d>& PolygonVertices = Polygon.GetVertices(); SplinePoints.Reserve(PolygonVertices.Num()); for(int VertexIndex = 0; VertexIndex < PolygonVertices.Num(); ++VertexIndex) { SplinePoints.Emplace(static_cast<float>(VertexIndex), FVector(PolygonVertices[VertexIndex], 0.0), ESplinePointType::Linear); } // Set points to component SplineComponent->SetWorldTransform(Transform); SplineComponent->DefaultUpVector = Transform.GetRotation().GetUpVector(); SplineComponent->ClearSplinePoints(/*bUpdateSpline=*/false); SplineComponent->AddPoints(SplinePoints, /*bUpdateSpline=*/false); SplineComponent->SetClosedLoop(true); SplineComponent->UpdateSpline(); SplineComponent->UpdateBounds(); } if (GEditor->PreviewPlatform.GetEffectivePreviewFeatureLevel() <= ERHIFeatureLevel::ES3_1) { SplineComponent->SetMobility(EComponentMobility::Static); } InOutParams.ManagedResources.Add(SplineComponent); InOutParams.Scene->AddComponent(SplineComponent, Transform); return SplineComponent; };
192 Объявляет — TObjectPtr<USplineComponent> OuterPolygon = CreateSplineComponent(PolygonData->GetPolygon().GetOuter());
194 Перебор — for (const UE::Geometry::FPolygon2d& Hole : PolygonData->GetPolygon().GetHoles())
196   Вызывает CreateSplineComponent(Hole)
199 Записывает в InOutParams.FocusBounds значение OuterPolygon->CalcBounds(Transform)
```

<a id="sym-582940"></a>

## FPCGPolygon2DDataVisualization::GetViewportSetupFunc::__anone2fd301c0202::__anone2fd301c0302

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGPolygon2DDataVisualization.cpp, строка 153 · function

```
FPCGPolygon2DDataVisualization::GetViewportSetupFunc::__anone2fd301c0202::__anone2fd301c0302(const UE::Geometry::FPolygon2d& Polygon)
```

Лямбда AST · строки 153–190

```
152 Захват лямбды — [PolygonData, &InOutParams, &Transform]
154 Объявляет — TObjectPtr<USplineComponent> SplineComponent = NewObject<USplineComponent>(GetTransientPackage(), NAME_None, RF_Transient);
159 Объявляет — TArray<FSplinePoint> SplinePoints;
160 Объявляет — const TArray<FVector2d>& PolygonVertices = Polygon.GetVertices();
162 Вызывает SplinePoints.Reserve(PolygonVertices.Num())
164 Цикл — for(int VertexIndex = 0; VertexIndex < PolygonVertices.Num(); ++VertexIndex)
166   Вызывает SplinePoints.Emplace(static_cast<float>(VertexIndex), FVector(PolygonVertices[VertexIndex], 0.0), ESplinePointType::Linear)
172 Вызывает SplineComponent->SetWorldTransform(Transform)
173 Записывает в SplineComponent->DefaultUpVector значение Transform.GetRotation().GetUpVector()
174 Вызывает SplineComponent->ClearSplinePoints(/*bUpdateSpline=*/false)
175 Вызывает SplineComponent->AddPoints(SplinePoints, /*bUpdateSpline=*/false)
176 Вызывает SplineComponent->SetClosedLoop(true)
177 Вызывает SplineComponent->UpdateSpline()
178 Вызывает SplineComponent->UpdateBounds()
181 Если (GEditor->PreviewPlatform.GetEffectivePreviewFeatureLevel() <= ERHIFeatureLevel::ES3_1)
183   Вызывает SplineComponent->SetMobility(EComponentMobility::Static)
186 Вызывает InOutParams.ManagedResources.Add(SplineComponent)
187 Вызывает InOutParams.Scene->AddComponent(SplineComponent, Transform)
189 Возвращает SplineComponent
```

<a id="sym-582941"></a>

## PCGRawBufferVisualization::FKeys::FKeys

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGRawBufferDataVisualization.cpp, строка 17 · function

```
PCGRawBufferVisualization::FKeys::FKeys(int32 InCount)
```

AST · строки 17–20

```
18 Инициализирует — : IPCGAttributeAccessorKeys(/*bInReadOnly=*/ true) , Count(InCount)
20 Пустое тело функции.
```

<a id="sym-582942"></a>

## PCGRawBufferVisualization::FKeys::GetNum

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGRawBufferDataVisualization.cpp, строка 22 · function

```
int32 PCGRawBufferVisualization::FKeys::GetNum() const
```

AST · строки 22–22

```
22 Возвращает Count
```

<a id="sym-582943"></a>

## PCGRawBufferVisualization::FValueAccessor::FValueAccessor

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGRawBufferDataVisualization.cpp, строка 35 · function

```
PCGRawBufferVisualization::FValueAccessor::FValueAccessor(const TArray<uint32> & InData)
```

AST · строки 35–38

```
36 Инициализирует — : Super(/*bInReadOnly=*/ true) , Data(InData)
38 Пустое тело функции.
```

<a id="sym-582944"></a>

## PCGRawBufferVisualization::FValueAccessor::GetRangeImpl

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGRawBufferDataVisualization.cpp, строка 40 · function

```
bool PCGRawBufferVisualization::FValueAccessor::GetRangeImpl(TArrayView<int32> OutValues,int32 Index,const IPCGAttributeAccessorKeys & InKeys) const
```

AST · строки 40–64

```
42 Объявляет — const int32 NumKeys = InKeys.GetNum();
43 Если (NumKeys == 0)
45   Возвращает false
48 Объявляет — int32 Current = Index;
49 Если (Current >= NumKeys)
51   Обновляет Current операцией %= с NumKeys
54 Цикл — for (int32 i = 0; i < OutValues.Num(); ++i)
56   Записывает в OutValues[i] значение Data.IsValidIndex(Current) ? static_cast<int32>(Data[Current]) : 0
57   Если (++Current >= NumKeys)
59     Записывает в Current значение 0
63 Возвращает true
```

<a id="sym-582945"></a>

## PCGRawBufferVisualization::FValueAccessor::SetRangeImpl

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGRawBufferDataVisualization.cpp, строка 66 · function

```
bool PCGRawBufferVisualization::FValueAccessor::SetRangeImpl(TArrayView<const int32>,int32,IPCGAttributeAccessorKeys &,EPCGAttributeAccessorFlags)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–69

```
68 Возвращает false
```

<a id="sym-582946"></a>

## FPCGRawBufferDataVisualization::ExecuteDebugDisplay

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGRawBufferDataVisualization.cpp, строка 76 · function

```
void FPCGRawBufferDataVisualization::ExecuteDebugDisplay(FPCGContext * Context,const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data,AActor * TargetActor) const
```

AST · строки 76–79

```
77 Пустое тело функции.
```

<a id="sym-582947"></a>

## FPCGRawBufferDataVisualization::GetTableVisualizerInfoWithDomain

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGRawBufferDataVisualization.cpp, строка 81 · function

```
FPCGTableVisualizerInfo FPCGRawBufferDataVisualization::GetTableVisualizerInfoWithDomain(const UPCGData * Data,const FPCGMetadataDomainID & DomainID) const
```

AST · строки 81–118

```
83 Объявляет — FPCGTableVisualizerInfo Info;
85 Объявляет — const UPCGRawBufferData* RawBufferData = Cast<UPCGRawBufferData>(Data);
86 Если (!RawBufferData)
88   Возвращает Info
91 Записывает в Info.Data значение RawBufferData
93 Объявляет — const int32 NumValues = RawBufferData->GetNumUint32s();
94 Объявляет — TSharedRef<PCGRawBufferVisualization::FKeys> Keys = MakeShared<PCGRawBufferVisualization::FKeys>(NumValues);
98 Объявляет — FPCGTableVisualizerColumnInfo& Col = Info.ColumnInfos.Emplace_GetRef();
99 Записывает в Col.Id значение PCGDataVisualizationConstants::NAME_Index
100 Записывает в Col.Label значение FText::FromString(TEXT("$Index"))
101 Записывает в Col.Accessor значение MakeShared<FPCGIndexAccessor>()
102 Записывает в Col.AccessorKeys значение Keys
107 Объявляет — FPCGTableVisualizerColumnInfo& Col = Info.ColumnInfos.Emplace_GetRef();
108 Записывает в Col.Id значение FName(TEXT("Value"))
109 Записывает в Col.Label значение FText::FromString(TEXT("Value"))
110 Записывает в Col.Tooltip значение FText::FromString(TEXT("Raw uint32 value"))
111 Записывает в Col.Accessor значение MakeShared<PCGRawBufferVisualization::FValueAccessor>(RawBufferData->GetConstData())
112 Записывает в Col.AccessorKeys значение Keys
115 Записывает в Info.SortingColumn значение PCGDataVisualizationConstants::NAME_Index
117 Возвращает Info
```

<a id="sym-582948"></a>

## IPCGSpatialDataVisualization::ExecuteDebugDisplay

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGSpatialDataVisualization.cpp, строка 39 · function

```
void IPCGSpatialDataVisualization::ExecuteDebugDisplay(FPCGContext * Context,const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data,AActor * TargetActor) const
```

AST · строки 39–53

```
41 Если (!TargetActor)
43   Вызывает PCGE_LOG_C(Error, GraphAndLog, Context, LOCTEXT("NoTargetActor", "Cannot execute debug display for spatial data with no target actor."))
44   Завершает вызов без значения
47 Если (!SettingsInterface || !SettingsInterface->GetSettings())
49   Завершает вызов без значения
52 Вызывает ExecuteDebugDisplayHelper(Data, SettingsInterface->DebugSettings, Context, TargetActor, SettingsInterface->GetSettings()->GetSettingsCrc(), [](UInstancedStaticMeshComponent*) {})
```

<a id="sym-582949"></a>

## IPCGSpatialDataVisualization::ExecuteDebugDisplay::__anon0321db4c0102

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGSpatialDataVisualization.cpp, строка 52 · function

```
IPCGSpatialDataVisualization::ExecuteDebugDisplay::__anon0321db4c0102(UInstancedStaticMeshComponent*)
```

Лямбда AST · строки 52–52

```
52 Захват лямбды — []
52 Пустое тело функции.
```

<a id="sym-582950"></a>

## IPCGSpatialDataVisualization::ExecuteDebugDisplayHelper

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGSpatialDataVisualization.cpp, строка 55 · function

```
void IPCGSpatialDataVisualization::ExecuteDebugDisplayHelper(const UPCGData * Data,const FPCGDebugVisualizationSettings & DebugSettings,FPCGContext * Context,AActor * TargetActor,const FPCGCrc & Crc,const TFunction<void (UInstancedStaticMeshComponent *)> & OnISMCCreatedCallback) const
```

AST · строки 55–267

```
63 Объявляет — UStaticMesh* Mesh = DebugSettings.PointMesh.LoadSynchronous();
65 Если (!Mesh)
67   Вызывает PCGE_LOG_C(Error, GraphAndLog, Context, FText::Format(LOCTEXT("UnableToLoadMesh", "Debug display was unable to load mesh '{0}'."), FText::FromString(DebugSettings.PointMesh.ToString())))
69   Завершает вызов без значения
72 Объявляет — TArray<TSoftObjectPtr<UMaterialInterface>> Materials;
73 Вызывает Materials.Add(DebugSettings.GetMaterial())
75 Объявляет — const UPCGBasePointData* PointData = CollapseToDebugBasePointData(Context, Data);
77 Если (!PointData)
79   Завершает вызов без значения
82 Если (PointData->IsEmpty())
84   Завершает вызов без значения
87 Объявляет — const int NumCustomData = 8;
88 Объявляет — const int32 NumPoints = PointData->GetNumPoints();
90 Объявляет — TArray<FTransform> ForwardInstances;
91 Объявляет — TArray<FTransform> ReverseInstances;
92 Объявляет — TArray<float> InstanceCustomData;
94 Вызывает ForwardInstances.Reserve(NumPoints)
95 Вызывает InstanceCustomData.Reserve(NumCustomData)
98 Объявляет — const float PointScale = DebugSettings.PointScale;
99 Объявляет — const bool bIsAbsolute = DebugSettings.ScaleMethod == EPCGDebugVisScaleMethod::Absolute;
100 Объявляет — const bool bIsRelative = DebugSettings.ScaleMethod == EPCGDebugVisScaleMethod::Relative;
101 Объявляет — const bool bScaleWithExtents = DebugSettings.ScaleMethod == EPCGDebugVisScaleMethod::Extents;
102 Объявляет — const FVector MeshExtents = Mesh->GetBoundingBox().GetExtent();
108 Объявляет — const int32 NumDesiredInstances = FMath::Min(NumPoints, static_cast<int32>(MAX_INSTANCE_ID));
109 Если (NumDesiredInstances != NumPoints)
111   Вызывает PCGE_LOG_C(Error, GraphAndLog, Context, FText::Format(LOCTEXT( "DebugPointsOverLimit", "Debug point display ({0}) surpassed the max instance limit ({1}) and will be clamped."), FText::AsNumber(NumPoints), FText::AsNumber(MAX_INSTANCE_ID)))
114 Объявляет — const FConstPCGPointValueRanges ValueRanges(PointData);
115 Объявляет — bool bFoundNonNormalizedInstances = false;
117 Цикл — for (int i = 0; i < NumDesiredInstances; ++i)
119   Объявляет — TArray<FTransform>& Instances = ((bIsAbsolute || ValueRanges.TransformRange[i].GetDeterminant() >= 0) ? ForwardInstances : ReverseInstances);
120   Объявляет — FTransform& InstanceTransform = Instances.Add_GetRef(ValueRanges.TransformRange[i]);
121   Если (bIsRelative)
123     Вызывает InstanceTransform.SetScale3D(InstanceTransform.GetScale3D() * PointScale)
125   Иначе
125     Если (bScaleWithExtents)
127       Объявляет — const FVector Extents = PCGPointHelpers::GetExtents(ValueRanges.BoundsMinRange[i], ValueRanges.BoundsMaxRange[i]);
128       Объявляет — const FVector LocalCenter = PCGPointHelpers::GetLocalCenter(ValueRanges.BoundsMinRange[i], ValueRanges.BoundsMaxRange[i]);
130       Объявляет — const FVector ScaleWithExtents = Extents / MeshExtents;
131       Объявляет — const FVector TransformedBoxCenterWithOffset = InstanceTransform.TransformPosition(LocalCenter) - InstanceTransform.GetLocation();
132       Вызывает InstanceTransform.SetTranslation(InstanceTransform.GetTranslation() + TransformedBoxCenterWithOffset)
133       Вызывает InstanceTransform.SetScale3D(InstanceTransform.GetScale3D() * ScaleWithExtents)
135     Иначе
137       Вызывает InstanceTransform.SetScale3D(FVector(PointScale))
141   Если (!InstanceTransform.IsRotationNormalized())
143     Вызывает InstanceTransform.NormalizeRotation()
144     Записывает в bFoundNonNormalizedInstances значение true
148 Если (bFoundNonNormalizedInstances)
150   Вызывает PCGE_LOG_C(Warning, GraphAndLog, Context, LOCTEXT("UnnormalizedRotation", "PCGSpatialDataVisualization: Encountered one or more transforms with unnormalized rotation. Rotations will be normalized for visualization."))
153 Объявляет — FPCGISMComponentBuilderParams Params[2];
154 Записывает в Params[0].SettingsCrc значение Crc
155 Записывает в Params[0].bTransient значение true
156 Записывает в Params[0].NumCustomDataFloats значение NumCustomData
157 Записывает в Params[0].Descriptor.StaticMesh значение Mesh
158 Записывает в Params[0].Descriptor.OverrideMaterials значение Materials
159 Записывает в Params[0].Descriptor.Mobility значение EComponentMobility::Static
160 Вызывает Params[0].Descriptor.BodyInstance.SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
163 Записывает в Params[0].Descriptor.InstanceStartCullDistance значение Params[0].Descriptor.InstanceEndCullDistance = 0
165 Записывает в Params[0].Descriptor.bAffectDistanceFieldLighting значение false
166 Записывает в Params[0].Descriptor.bAffectDynamicIndirectLighting значение false
167 Записывает в Params[0].Descriptor.bAffectDynamicIndirectLightingWhileHidden значение false
168 Записывает в Params[0].Descriptor.bCastContactShadow значение false
169 Записывает в Params[0].Descriptor.bCastDynamicShadow значение false
170 Записывает в Params[0].Descriptor.bCastShadow значение false
171 Записывает в Params[0].Descriptor.bCastStaticShadow значение false
172 Записывает в Params[0].Descriptor.bGenerateOverlapEvents значение false
173 Записывает в Params[0].Descriptor.bIncludeInHLOD значение false
174 Записывает в Params[0].Descriptor.bReceivesDecals значение false
175 Записывает в Params[0].Descriptor.bVisibleInRayTracing значение false
178 Объявляет — USceneComponent* SceneComponent = TargetActor ? TargetActor->GetRootComponent() : nullptr;
179 Если (SceneComponent)
181   Записывает в Params[0].Descriptor.Mobility значение SceneComponent->Mobility
184 Записывает в Params[1] значение Params[0]
185 Записывает в Params[1].Descriptor.bReverseCulling значение true
188 Объявляет — int32 NumCurrentInstances = 0;
189 Цикл — for (int32 Direction = 0; Direction < 2; ++Direction)
191   Объявляет — TArray<FTransform>& Instances = (Direction == 0 ? ForwardInstances : ReverseInstances);
193   Если (Instances.IsEmpty())
195     Переходит к следующей итерации — continue;
198   Объявляет — UInstancedStaticMeshComponent* ISMC = nullptr;
200   Если (TargetActor && Context && Context->ExecutionSource.Get())
202     Записывает в ISMC значение UPCGActorHelpers::GetOrCreateISMC(TargetActor, Context->ExecutionSource.Get(), Params[Direction], Context)
204   Иначе
207     Записывает в ISMC значение NewObject<UInstancedStaticMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient)
209     Объявляет — FISMComponentDescriptor Descriptor(Params[Direction].Descriptor);
210     Вызывает Descriptor.InitComponent(ISMC)
211     Вызывает ISMC->SetNumCustomDataFloats(Params[Direction].NumCustomDataFloats)
214   Вызывает check(ISMC && ISMC->NumCustomDataFloats == NumCustomData)
216   Вызывает ISMC->ComponentTags.AddUnique(PCGHelpers::DefaultPCGDebugTag)
217   Объявляет — const int32 PreExistingInstanceCount = ISMC->GetInstanceCount();
218   Обновляет NumCurrentInstances операцией += с PreExistingInstanceCount
221   Если (NumCurrentInstances + Instances.Num() > MAX_INSTANCE_ID)
225     Вызывает Instances.SetNum(FMath::Max(0, static_cast<int32>(MAX_INSTANCE_ID) - NumCurrentInstances))
226     Если (Instances.IsEmpty())
228       Переходит к следующей итерации — continue;
232   Обновляет NumCurrentInstances операцией += с Instances.Num()
233   Вызывает ISMC->AddInstances(Instances, /*bShouldReturnIndices=*/false, /*bWorldSpace=*/true)
236   Объявляет — int32 PointCounter = 0;
237   Цикл — for (int32 PointIndex = 0; PointIndex < NumPoints; ++PointIndex)
239     Объявляет — const int32 PointDirection = ((bIsAbsolute || ValueRanges.TransformRange[PointIndex].GetDeterminant() >= 0) ? 0 : 1);
240     Если (PointDirection != Direction)
242       Переходит к следующей итерации — continue;
245     Объявляет — const FVector4& Color = ValueRanges.ColorRange[PointIndex];
246     Объявляет — const FVector Extents = PCGPointHelpers::GetExtents(ValueRanges.BoundsMinRange[PointIndex], ValueRanges.BoundsMaxRange[PointIndex]);
247     Вызывает InstanceCustomData.Add(ValueRanges.DensityRange[PointIndex])
249     Вызывает InstanceCustomData.Add(Extents[0])
250     Вызывает InstanceCustomData.Add(Extents[1])
251     Вызывает InstanceCustomData.Add(Extents[2])
252     Вызывает InstanceCustomData.Add(Color[0])
253     Вызывает InstanceCustomData.Add(Color[1])
254     Вызывает InstanceCustomData.Add(Color[2])
255     Вызывает InstanceCustomData.Add(Color[3])
257     Вызывает ISMC->SetCustomData(PreExistingInstanceCount + PointCounter, InstanceCustomData)
259     Вызывает InstanceCustomData.Reset()
261     Операция — ++PointCounter
264   Вызывает ISMC->UpdateBounds()
265   Вызывает OnISMCCreatedCallback(ISMC)
```

<a id="sym-582951"></a>

## IPCGSpatialDataVisualization::GetTableVisualizerInfoWithDomain

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGSpatialDataVisualization.cpp, строка 269 · function

```
FPCGTableVisualizerInfo IPCGSpatialDataVisualization::GetTableVisualizerInfoWithDomain(const UPCGData * Data,const FPCGMetadataDomainID & DomainID) const
```

AST · строки 269–386

```
271 Объявляет — using namespace PCGDataVisualizationHelpers;
272 Объявляет — using namespace PCGPointDataVisualizationConstants;
275 Объявляет — const UPCGBasePointData* PointData = CollapseToDebugBasePointData(/*Context=*/nullptr, Data);
277 Если (DomainID == PCGMetadataDomainID::Data)
279   Возвращает CreateDefaultMetadataColumnInfos(PointData, DomainID)
282 Объявляет — FPCGTableVisualizerInfo Info;
283 Записывает в Info.Data значение PointData
286 Вызывает AddColumnInfo(Info, PointData, FPCGAttributePropertySelector::CreateExtraPropertySelector(EPCGExtraProperties::Index))
287 Записывает в Info.SortingColumn значение Info.ColumnInfos.Last().Id
289 Объявляет — const EPCGPointNativeProperties AllocatedProperties = PointData->GetAllocatedProperties();
291 Вызывает AddPropertyEnumColumnInfo<FVector>(Info, PointData, EPCGPointProperties::Position, { .bIsConstantValueCompressed = !(AllocatedProperties & EPCGPointNativeProperties::Transform) })
292 Вызывает AddPropertyEnumColumnInfo<FRotator>(Info, PointData, EPCGPointProperties::Rotation, { .bIsConstantValueCompressed = !(AllocatedProperties & EPCGPointNativeProperties::Transform) })
293 Вызывает AddPropertyEnumColumnInfo<FVector>(Info, PointData, EPCGPointProperties::Scale, { .bIsConstantValueCompressed = !(AllocatedProperties & EPCGPointNativeProperties::Transform) })
294 Вызывает AddPropertyEnumColumnInfo<FVector>(Info, PointData, EPCGPointProperties::BoundsMin, { .bIsConstantValueCompressed = !(AllocatedProperties & EPCGPointNativeProperties::BoundsMin) })
295 Вызывает AddPropertyEnumColumnInfo<FVector>(Info, PointData, EPCGPointProperties::BoundsMax, { .bIsConstantValueCompressed = !(AllocatedProperties & EPCGPointNativeProperties::BoundsMax) })
296 Вызывает AddPropertyEnumColumnInfo<FLinearColor>(Info, PointData, EPCGPointProperties::Color, { .bIsConstantValueCompressed = !(AllocatedProperties & EPCGPointNativeProperties::Color) })
297 Вызывает AddPropertyEnumColumnInfo<float>(Info, PointData, EPCGPointProperties::Density, { .bIsConstantValueCompressed = !(AllocatedProperties & EPCGPointNativeProperties::Density) })
298 Вызывает AddPropertyEnumColumnInfo<float>(Info, PointData, EPCGPointProperties::Steepness, { .bIsConstantValueCompressed = !(AllocatedProperties & EPCGPointNativeProperties::Steepness) })
299 Вызывает AddPropertyEnumColumnInfo<int32>(Info, PointData, EPCGPointProperties::Seed, { .bIsConstantValueCompressed = !(AllocatedProperties & EPCGPointNativeProperties::Seed) })
301 Если (FPCGEditorCommon::CVarShowAdvancedAttributesFields.GetValueOnAnyThread())
303   Объявляет — FColumnInfoOverrides Overrides;
304   Записывает в Overrides.LabelOverride значение TEXT_MetadataEntry
305   Записывает в Overrides.CreateAccessorFuncOverride значение [PointData]() { FPCGAttributePropertySelector MetadataEntrySelector; MetadataEntrySelector.SetPropertyName(*StaticEnum<EPCGPointNativeProperties>()->GetNameStringByValue((int64)EPCGPointNativeProperties::MetadataEntry)); return TSharedPtr<const IPCGAttributeAccessor>(PCGAttributeAccessorHelpers::CreateConstAccessor(PointData, MetadataEntrySelector).Release()); }
312   Записывает в Overrides.bIsConstantValueCompressed значение !(AllocatedProperties & EPCGPointNativeProperties::MetadataEntry)
314   Вызывает AddTypedColumnInfo<int64>(Info, PointData, FPCGAttributePropertySelector{}, Overrides)
316   Записывает в Overrides.LabelOverride значение TEXT_MetadataEntryParent
317   Записывает в Overrides.CreateAccessorFuncOverride значение [PointData]() { return MakeShared<FPCGCustomPointPropertyAccessor<int64, TConstPCGValueRange<int64>>>(PointData, [Metadata = PointData->ConstMetadata()](int32 Index, int64& OutValue, const TConstPCGValueRange<int64>& MetaDataEntryRange) { if (Metadata) { OutValue = Metadata->GetParentKey(MetaDataEntryRange[Index]); return true; } return false; }, PointData->GetConstMetadataEntryValueRange()); }
331   Вызывает AddTypedColumnInfo<int64>(Info, PointData, FPCGAttributePropertySelector{}, Overrides)
335 Вызывает CreateMetadataColumnInfos(PointData, Info, PCGMetadataDomainID::Elements)
338 Записывает в Info.FocusOnDataCallback значение [](const UPCGData* Data, TArrayView<const int> Indices) { if (const UPCGSpatialData* SpatialData = Cast<UPCGSpatialData>(Data)) { const UPCGBasePointData* PointData = SpatialData->ToBasePointData(nullptr); if (!PointData) { return; } FBox BoundingBox(EForceInit::ForceInit); if (Indices.IsEmpty()) { BoundingBox = PointData->GetBounds(); } else { FTransform TempTransform; const FConstPCGPointValueRanges ValueRanges(PointData); for (const int& Index : Indices) { const FBox LocalBounds = PCGPointHelpers::GetLocalBounds(ValueRanges.BoundsMinRange[Index], ValueRanges.BoundsMaxRange[Index]); const FTransform& Transform = ValueRanges.TransformRange[Index]; const bool bRotationNormalized = Transform.IsRotationNormalized(); if (!bRotationNormalized) // just null out the rotation if it's invalid - we'll still show the 'right sized' box at the right position { TempTransform = Transform; TempTransform.SetRotation(FQuat::Identity); } const FTransform& BoxTransform = (bRotationNormalized ? Transform : TempTransform); const FBox PointBoundingBox = LocalBounds.TransformBy(BoxTransform.ToMatrixWithScale()); BoundingBox += PointBoundingBox; } } if (GEditor && BoundingBox.IsValid) { GEditor->MoveViewportCamerasToBox(BoundingBox, /*bActiveViewportOnly=*/true, /*DrawDebugBoxTimeInSeconds=*/2.5f); } } }
385 Возвращает Info
```

<a id="sym-582952"></a>

## IPCGSpatialDataVisualization::GetTableVisualizerInfoWithDomain::__anon0321db4c0202

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGSpatialDataVisualization.cpp, строка 306 · function

```
IPCGSpatialDataVisualization::GetTableVisualizerInfoWithDomain::__anon0321db4c0202()
```

Лямбда AST · строки 306–310

```
305 Захват лямбды — [PointData]
307 Объявляет — FPCGAttributePropertySelector MetadataEntrySelector;
308 Вызывает MetadataEntrySelector.SetPropertyName(*StaticEnum<EPCGPointNativeProperties>()->GetNameStringByValue((int64)EPCGPointNativeProperties::MetadataEntry))
309 Возвращает TSharedPtr<const IPCGAttributeAccessor>(PCGAttributeAccessorHelpers::CreateConstAccessor(PointData, MetadataEntrySelector).Release())
```

<a id="sym-582953"></a>

## IPCGSpatialDataVisualization::GetTableVisualizerInfoWithDomain::__anon0321db4c0302

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGSpatialDataVisualization.cpp, строка 318 · function

```
IPCGSpatialDataVisualization::GetTableVisualizerInfoWithDomain::__anon0321db4c0302()
```

Лямбда AST · строки 318–329

```
317 Захват лямбды — [PointData]
319 Возвращает MakeShared<FPCGCustomPointPropertyAccessor<int64, TConstPCGValueRange<int64>>>(PointData, [Metadata = PointData->ConstMetadata()](int32 Index, int64& OutValue, const TConstPCGValueRange<int64>& MetaDataEntryRange) { if (Metadata) { OutValue = Metadata->GetParentKey(MetaDataEntryRange[Index]); return true; } return false; }, PointData->GetConstMetadataEntryValueRange())
```

<a id="sym-582954"></a>

## IPCGSpatialDataVisualization::GetTableVisualizerInfoWithDomain::__anon0321db4c0302::__anon0321db4c0402

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGSpatialDataVisualization.cpp, строка 320 · function

```
IPCGSpatialDataVisualization::GetTableVisualizerInfoWithDomain::__anon0321db4c0302::__anon0321db4c0402(int32 Index, int64& OutValue, const TConstPCGValueRange<int64>& MetaDataEntryRange)
```

Лямбда AST · строки 320–327

```
319 Захват лямбды — [Metadata = PointData->ConstMetadata()]
321 Если (Metadata)
323   Записывает в OutValue значение Metadata->GetParentKey(MetaDataEntryRange[Index])
324   Возвращает true
326 Возвращает false
```

<a id="sym-582955"></a>

## IPCGSpatialDataVisualization::GetTableVisualizerInfoWithDomain::__anon0321db4c0502

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGSpatialDataVisualization.cpp, строка 339 · function

```
IPCGSpatialDataVisualization::GetTableVisualizerInfoWithDomain::__anon0321db4c0502(const UPCGData* Data, TArrayView<const int> Indices)
```

Лямбда AST · строки 339–383

```
338 Захват лямбды — []
340 Если (const UPCGSpatialData* SpatialData = Cast<UPCGSpatialData>(Data))
342   Объявляет — const UPCGBasePointData* PointData = SpatialData->ToBasePointData(nullptr);
344   Если (!PointData)
346     Завершает вызов без значения
349   Объявляет — FBox BoundingBox(EForceInit::ForceInit);
350   Если (Indices.IsEmpty())
352     Записывает в BoundingBox значение PointData->GetBounds()
354   Иначе
356     Объявляет — FTransform TempTransform;
358     Объявляет — const FConstPCGPointValueRanges ValueRanges(PointData);
359     Перебор — for (const int& Index : Indices)
361       Объявляет — const FBox LocalBounds = PCGPointHelpers::GetLocalBounds(ValueRanges.BoundsMinRange[Index], ValueRanges.BoundsMaxRange[Index]);
362       Объявляет — const FTransform& Transform = ValueRanges.TransformRange[Index];
364       Объявляет — const bool bRotationNormalized = Transform.IsRotationNormalized();
365       Если (!bRotationNormalized)
367         Записывает в TempTransform значение Transform
368         Вызывает TempTransform.SetRotation(FQuat::Identity)
371       Объявляет — const FTransform& BoxTransform = (bRotationNormalized ? Transform : TempTransform);
372       Объявляет — const FBox PointBoundingBox = LocalBounds.TransformBy(BoxTransform.ToMatrixWithScale());
374       Обновляет BoundingBox операцией += с PointBoundingBox
378   Если (GEditor && BoundingBox.IsValid)
380     Вызывает GEditor->MoveViewportCamerasToBox(BoundingBox, /*bActiveViewportOnly=*/true, /*DrawDebugBoxTimeInSeconds=*/2.5f)
```

<a id="sym-582956"></a>

## IPCGSpatialDataVisualization::CollapseToDebugPointData

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGSpatialDataVisualization.cpp, строка 388 · function

```
const UPCGPointData * IPCGSpatialDataVisualization::CollapseToDebugPointData(FPCGContext * Context,const UPCGData * Data) const
```

AST · строки 388–396

```
390 Если (const UPCGSpatialData* SpatialData = Cast<UPCGSpatialData>(Data))
392   Возвращает SpatialData->ToPointData(Context)
395 Возвращает nullptr
```

<a id="sym-582957"></a>

## IPCGSpatialDataVisualization::CollapseToDebugBasePointData

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGSpatialDataVisualization.cpp, строка 398 · function

```
const UPCGBasePointData * IPCGSpatialDataVisualization::CollapseToDebugBasePointData(FPCGContext * Context,const UPCGData * Data) const
```

AST с фрагментами · строки 398–415

```
400 Если (const UPCGSpatialData* SpatialData = Cast<UPCGSpatialData>(Data))
402   Если (CVarPCGEnablePointArrayData.GetValueOnAnyThread())
404     Возвращает SpatialData->ToPointArrayData(Context)
406   Иначе
408     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CollapseToDebugPointData(Context, Data);
410     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
414 Возвращает nullptr
```

<a id="sym-582958"></a>

## IPCGSpatialDataVisualization::GetDomainDisplayNameForInspection

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGSpatialDataVisualization.cpp, строка 417 · function

```
FString IPCGSpatialDataVisualization::GetDomainDisplayNameForInspection(const UPCGData * Data,const FPCGMetadataDomainID & DomainID) const
```

AST · строки 417–428

```
419 Если (DomainID != PCGMetadataDomainID::Elements || Data->IsSupportedMetadataDomainID(DomainID))
421   Возвращает IPCGDataVisualization::GetDomainDisplayNameForInspection(Data, DomainID)
423 Иначе
426   Возвращает TEXT("Default Sampled Points")
```

<a id="sym-582959"></a>

## IPCGSpatialDataVisualization::GetAllSupportedDomainsForInspection

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGSpatialDataVisualization.cpp, строка 430 · function

```
TArray<FPCGMetadataDomainID> IPCGSpatialDataVisualization::GetAllSupportedDomainsForInspection(const UPCGData * Data) const
```

AST · строки 430–433

```
432 Возвращает GetDefault<UPCGBasePointData>()->GetAllSupportedMetadataDomainIDs()
```

<a id="sym-582960"></a>

## IPCGSpatialDataVisualization::GetViewportSetupFunc

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGSpatialDataVisualization.cpp, строка 435 · function

```
FPCGSetupSceneFunc IPCGSpatialDataVisualization::GetViewportSetupFunc(const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data) const
```

AST · строки 435–487

```
437 Возвращает [this, WeakData=TWeakObjectPtr<const UPCGData>(Data), WeakSettingsInterface=TWeakObjectPtr<const UPCGSettingsInterface>(SettingsInterface)](FPCGSceneSetupParams& InOutParams) { check(InOutParams.Scene); check(InOutParams.EditorViewportClient); if (!WeakData.IsValid()) { UE_LOGF(LogPCG, Error, "Failed to setup data viewport, the data was lost or invalid."); return; } FVector BoundsMin, BoundsMax; bool bInitializedBounds = false; ExecuteDebugDisplayHelper( WeakData.Get(), WeakSettingsInterface.IsValid() ? WeakSettingsInterface->DebugSettings : FPCGDebugVisualizationSettings(), nullptr, nullptr, FPCGCrc(), [&InOutParams, &bInitializedBounds, &BoundsMin, &BoundsMax](UInstancedStaticMeshComponent* ISMC) { check(ISMC); InOutParams.ManagedResources.Add(ISMC); InOutParams.Scene->AddComponent(ISMC, FTransform::Identity); const FVector CurrentBoundsMin = ISMC->Bounds.Origin - ISMC->Bounds.BoxExtent; const FVector CurrentBoundsMax = ISMC->Bounds.Origin + ISMC->Bounds.BoxExtent; if (!bInitializedBounds) { BoundsMin = CurrentBoundsMin; BoundsMax = CurrentBoundsMax; bInitializedBounds = true; } else { BoundsMin = BoundsMin.ComponentMin(CurrentBoundsMin); BoundsMax = BoundsMax.ComponentMax(CurrentBoundsMax); } } ); if (bInitializedBounds) { InOutParams.FocusBounds = FBoxSphereBounds(FBox(BoundsMin, BoundsMax)); } }
```

<a id="sym-582961"></a>

## IPCGSpatialDataVisualization::GetViewportSetupFunc::__anon0321db4c0602

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGSpatialDataVisualization.cpp, строка 439 · function

```
IPCGSpatialDataVisualization::GetViewportSetupFunc::__anon0321db4c0602(FPCGSceneSetupParams& InOutParams)
```

Лямбда AST · строки 439–486

```
437 Захват лямбды — [this, WeakData=TWeakObjectPtr<const UPCGData>(Data), WeakSettingsInterface=TWeakObjectPtr<const UPCGSettingsInterface>(SettingsInterface)]
440 Вызывает check(InOutParams.Scene)
441 Вызывает check(InOutParams.EditorViewportClient)
443 Если (!WeakData.IsValid())
445   Вызывает UE_LOGF(LogPCG, Error, "Failed to setup data viewport, the data was lost or invalid.")
446   Завершает вызов без значения
449 Объявляет — FVector BoundsMin, BoundsMax;
450 Объявляет — bool bInitializedBounds = false;
452 Вызывает ExecuteDebugDisplayHelper( WeakData.Get(), WeakSettingsInterface.IsValid() ? WeakSettingsInterface->DebugSettings : FPCGDebugVisualizationSettings(), nullptr, nullptr, FPCGCrc(), [&InOutParams, &bInitializedBounds, &BoundsMin, &BoundsMax](UInstancedStaticMeshComponent* ISMC) { check(ISMC); InOutParams.ManagedResources.Add(ISMC); InOutParams.Scene->AddComponent(ISMC, FTransform::Identity); const FVector CurrentBoundsMin = ISMC->Bounds.Origin - ISMC->Bounds.BoxExtent; const FVector CurrentBoundsMax = ISMC->Bounds.Origin + ISMC->Bounds.BoxExtent; if (!bInitializedBounds) { BoundsMin = CurrentBoundsMin; BoundsMax = CurrentBoundsMax; bInitializedBounds = true; } else { BoundsMin = BoundsMin.ComponentMin(CurrentBoundsMin); BoundsMax = BoundsMax.ComponentMax(CurrentBoundsMax); } } )
482 Если (bInitializedBounds)
484   Записывает в InOutParams.FocusBounds значение FBoxSphereBounds(FBox(BoundsMin, BoundsMax))
```

<a id="sym-582962"></a>

## IPCGSpatialDataVisualization::GetViewportSetupFunc::__anon0321db4c0602::__anon0321db4c0702

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGSpatialDataVisualization.cpp, строка 459 · function

```
IPCGSpatialDataVisualization::GetViewportSetupFunc::__anon0321db4c0602::__anon0321db4c0702(UInstancedStaticMeshComponent* ISMC)
```

Лямбда AST · строки 459–479

```
458 Захват лямбды — [&InOutParams, &bInitializedBounds, &BoundsMin, &BoundsMax]
460 Вызывает check(ISMC)
462 Вызывает InOutParams.ManagedResources.Add(ISMC)
463 Вызывает InOutParams.Scene->AddComponent(ISMC, FTransform::Identity)
465 Объявляет — const FVector CurrentBoundsMin = ISMC->Bounds.Origin - ISMC->Bounds.BoxExtent;
466 Объявляет — const FVector CurrentBoundsMax = ISMC->Bounds.Origin + ISMC->Bounds.BoxExtent;
468 Если (!bInitializedBounds)
470   Записывает в BoundsMin значение CurrentBoundsMin
471   Записывает в BoundsMax значение CurrentBoundsMax
472   Записывает в bInitializedBounds значение true
474 Иначе
476   Записывает в BoundsMin значение BoundsMin.ComponentMin(CurrentBoundsMin)
477   Записывает в BoundsMax значение BoundsMax.ComponentMax(CurrentBoundsMax)
```

<a id="sym-582963"></a>

## IPCGSplineDataVisualization::GetTableVisualizerInfoWithDomain

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGSplineDataVisualization.cpp, строка 22 · function

```
FPCGTableVisualizerInfo IPCGSplineDataVisualization::GetTableVisualizerInfoWithDomain(const UPCGData * Data,const FPCGMetadataDomainID & DomainID) const
```

AST · строки 22–107

```
24 Объявляет — using namespace PCGDataVisualizationHelpers;
26 Объявляет — const UPCGSplineData* SplineData = CastChecked<const UPCGSplineData>(Data);
28 Объявляет — FPCGTableVisualizerInfo Info;
29 Записывает в Info.Data значение SplineData
31 Если (DomainID == PCGMetadataDomainID::Data)
34   Объявляет — FPCGAttributePropertySelector IndexSelector = FPCGAttributePropertySelector::CreateExtraPropertySelector(EPCGExtraProperties::Index, PCGDataConstants::DataDomainName);
35   Вызывает AddColumnInfo(Info, SplineData, IndexSelector)
36   Записывает в Info.SortingColumn значение Info.ColumnInfos.Last().Id
39   Вызывает AddPropertyEnumColumnInfo<FTransform>(Info, SplineData, EPCGSplineDataProperties::SplineTransform)
40   Вызывает AddPropertyEnumColumnInfo<bool>(Info, SplineData, EPCGSplineDataProperties::IsClosed)
41   Вызывает AddPropertyEnumColumnInfo<double>(Info, SplineData, EPCGSplineDataProperties::Length)
44   Вызывает CreateMetadataColumnInfos(SplineData, Info, PCGMetadataDomainID::Data)
46   Возвращает Info
49 Если (DomainID == PCGMetadataDomainID::Elements)
52   Объявляет — FPCGAttributePropertySelector IndexSelector = FPCGAttributePropertySelector::CreateExtraPropertySelector(EPCGExtraProperties::Index, PCGSplineData::ControlPointDomainName);
53   Вызывает AddColumnInfo(Info, SplineData, IndexSelector)
54   Записывает в Info.SortingColumn значение Info.ColumnInfos.Last().Id
57   Вызывает AddPropertyEnumColumnInfo<FVector>(Info, SplineData, EPCGSplineStructProperties::Position)
58   Вызывает AddPropertyEnumColumnInfo<FRotator>(Info, SplineData, EPCGSplineStructProperties::Rotation)
59   Вызывает AddPropertyEnumColumnInfo<FVector>(Info, SplineData, EPCGSplineStructProperties::Scale)
60   Вызывает AddPropertyEnumColumnInfo<FVector>(Info, SplineData, EPCGSplineStructProperties::LocalPosition)
61   Вызывает AddPropertyEnumColumnInfo<FRotator>(Info, SplineData, EPCGSplineStructProperties::LocalRotation)
62   Вызывает AddPropertyEnumColumnInfo<FVector>(Info, SplineData, EPCGSplineStructProperties::LocalScale)
63   Вызывает AddPropertyEnumColumnInfo<FVector>(Info, SplineData, EPCGSplineStructProperties::ArriveTangent)
64   Вызывает AddPropertyEnumColumnInfo<FVector>(Info, SplineData, EPCGSplineStructProperties::LeaveTangent)
65   Вызывает AddPropertyEnumColumnInfo<int32>(Info, SplineData, EPCGSplineStructProperties::InterpType)
68   Вызывает CreateMetadataColumnInfos(SplineData, Info, PCGMetadataDomainID::Elements)
71   Записывает в Info.FocusOnDataCallback значение [](const UPCGData* Data, TArrayView<const int> Indices) { if (const UPCGSplineData* SplineData = Cast<UPCGSplineData>(Data)) { FBox BoundingBox(EForceInit::ForceInit); if (Indices.IsEmpty()) { BoundingBox = SplineData->GetBounds(); } else { const TArray<FInterpCurvePointVector>& Positions = SplineData->SplineStruct.GetSplinePointsPosition().Points; const TArray<FInterpCurvePointVector>& Scales = SplineData->SplineStruct.GetSplinePointsScale().Points; for (const int& Index : Indices) { check(Positions.IsValidIndex(Index) && Scales.IsValidIndex(Index)); const FVector& Position = SplineData->GetTransform().TransformPosition(Positions[Index].OutVal); const FVector HalfExtent = Scales[Index].OutVal * PCGSplineDataVisualizationConstants::HalfExtents; FBox PointBoundingBox(Position + HalfExtent, Position - HalfExtent); BoundingBox += PointBoundingBox; } } if (GEditor && BoundingBox.IsValid) { GEditor->MoveViewportCamerasToBox(BoundingBox, /*bActiveViewportOnly=*/true, /*DrawDebugBoxTimeInSeconds=*/2.5f); } } }
106 Возвращает Info
```

<a id="sym-582964"></a>

## IPCGSplineDataVisualization::GetTableVisualizerInfoWithDomain::__anon41aa40a90102

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGSplineDataVisualization.cpp, строка 72 · function

```
IPCGSplineDataVisualization::GetTableVisualizerInfoWithDomain::__anon41aa40a90102(const UPCGData* Data, TArrayView<const int> Indices)
```

Лямбда AST · строки 72–103

```
71 Захват лямбды — []
73 Если (const UPCGSplineData* SplineData = Cast<UPCGSplineData>(Data))
75   Объявляет — FBox BoundingBox(EForceInit::ForceInit);
77   Если (Indices.IsEmpty())
79     Записывает в BoundingBox значение SplineData->GetBounds()
81   Иначе
83     Объявляет — const TArray<FInterpCurvePointVector>& Positions = SplineData->SplineStruct.GetSplinePointsPosition().Points;
84     Объявляет — const TArray<FInterpCurvePointVector>& Scales = SplineData->SplineStruct.GetSplinePointsScale().Points;
86     Перебор — for (const int& Index : Indices)
88       Вызывает check(Positions.IsValidIndex(Index) && Scales.IsValidIndex(Index))
90       Объявляет — const FVector& Position = SplineData->GetTransform().TransformPosition(Positions[Index].OutVal);
91       Объявляет — const FVector HalfExtent = Scales[Index].OutVal * PCGSplineDataVisualizationConstants::HalfExtents;
93       Объявляет — FBox PointBoundingBox(Position + HalfExtent, Position - HalfExtent);
94       Обновляет BoundingBox операцией += с PointBoundingBox
98   Если (GEditor && BoundingBox.IsValid)
100     Вызывает GEditor->MoveViewportCamerasToBox(BoundingBox, /*bActiveViewportOnly=*/true, /*DrawDebugBoxTimeInSeconds=*/2.5f)
```

<a id="sym-582965"></a>

## IPCGSplineDataVisualization::CollapseToDebugBasePointData

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGSplineDataVisualization.cpp, строка 109 · function

```
const UPCGBasePointData * IPCGSplineDataVisualization::CollapseToDebugBasePointData(FPCGContext * Context,const UPCGData * Data) const
```

AST · строки 109–142

```
111 Если (const UPCGSplineData* SplineData = Cast<UPCGSplineData>(Data))
113   Объявляет — UPCGBasePointData* PointData = FPCGContext::NewPointData_AnyThread(Context);
114   Объявляет — FPCGInitializeFromDataParams InitializeFromDataParams(SplineData);
115   Вызывает PointData->InitializeFromDataWithParams(InitializeFromDataParams)
117   Объявляет — const int32 NumControlPoints = SplineData->SplineStruct.GetSplinePointsPosition().Points.Num();
118   Объявляет — TConstArrayView<PCGMetadataEntryKey> EntryKeys = SplineData->SplineStruct.GetConstControlPointsEntryKeys();
120   Вызывает PointData->SetNumPoints(NumControlPoints)
121   Вызывает PointData->SetExtents(PCGSplineDataVisualizationConstants::HalfExtents)
122   Вызывает PointData->AllocateProperties(EPCGPointNativeProperties::Transform | EPCGPointNativeProperties::MetadataEntry)
124   Объявляет — TPCGValueRange<FTransform> TransformRange = PointData->GetTransformValueRange(/*bAllocate=*/false);
125   Объявляет — TPCGValueRange<int64> MetadataEntryRange = PointData->GetMetadataEntryValueRange(/*bAllocate=*/false);
127   Цикл — for (int ControlPointIndex = 0; ControlPointIndex < NumControlPoints; ++ControlPointIndex)
129     Записывает в TransformRange[ControlPointIndex] значение SplineData->SplineStruct.GetTransformAtSplineInputKey(ControlPointIndex, ESplineCoordinateSpace::World)
130     Записывает в MetadataEntryRange[ControlPointIndex] значение EntryKeys.IsValidIndex(ControlPointIndex) ? EntryKeys[ControlPointIndex] : PCGInvalidEntryKey
133   Если (SplineData->HasCachedLastSelector())
135     Вызывает PointData->SetLastSelector(SplineData->GetCachedLastSelector())
138   Возвращает PointData
141 Возвращает nullptr
```

<a id="sym-582966"></a>

## IPCGSplineDataVisualization::GetViewportSetupFunc

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGSplineDataVisualization.cpp, строка 144 · function

```
FPCGSetupSceneFunc IPCGSplineDataVisualization::GetViewportSetupFunc(const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data) const
```

AST · строки 144–170

```
146 Возвращает [this, Data](FPCGSceneSetupParams& InOutParams) { check(InOutParams.Scene); check(InOutParams.EditorViewportClient); const UPCGSplineData* SplineData = Cast<UPCGSplineData>(Data); if (!SplineData) { return; } TObjectPtr<USplineComponent> SplineComponent = NewObject<USplineComponent>(GetTransientPackage(), NAME_None, RF_Transient); SplineData->ApplyTo(SplineComponent); if (GEditor->PreviewPlatform.GetEffectivePreviewFeatureLevel() <= ERHIFeatureLevel::ES3_1) { SplineComponent->SetMobility(EComponentMobility::Static); } InOutParams.ManagedResources.Add(SplineComponent); InOutParams.Scene->AddComponent(SplineComponent, SplineComponent->GetComponentToWorld()); InOutParams.FocusBounds = SplineComponent->CalcBounds(SplineComponent->GetComponentToWorld()); }
```

<a id="sym-582967"></a>

## IPCGSplineDataVisualization::GetViewportSetupFunc::__anon41aa40a90202

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGSplineDataVisualization.cpp, строка 147 · function

```
IPCGSplineDataVisualization::GetViewportSetupFunc::__anon41aa40a90202(FPCGSceneSetupParams& InOutParams)
```

Лямбда AST · строки 147–169

```
146 Захват лямбды — [this, Data]
148 Вызывает check(InOutParams.Scene)
149 Вызывает check(InOutParams.EditorViewportClient)
151 Объявляет — const UPCGSplineData* SplineData = Cast<UPCGSplineData>(Data);
153 Если (!SplineData)
155   Завершает вызов без значения
158 Объявляет — TObjectPtr<USplineComponent> SplineComponent = NewObject<USplineComponent>(GetTransientPackage(), NAME_None, RF_Transient);
159 Вызывает SplineData->ApplyTo(SplineComponent)
161 Если (GEditor->PreviewPlatform.GetEffectivePreviewFeatureLevel() <= ERHIFeatureLevel::ES3_1)
163   Вызывает SplineComponent->SetMobility(EComponentMobility::Static)
166 Вызывает InOutParams.ManagedResources.Add(SplineComponent)
167 Вызывает InOutParams.Scene->AddComponent(SplineComponent, SplineComponent->GetComponentToWorld())
168 Записывает в InOutParams.FocusBounds значение SplineComponent->CalcBounds(SplineComponent->GetComponentToWorld())
```

<a id="sym-582968"></a>

## IPCGStaticMeshDataVisualization::GetTableVisualizerInfoWithDomain

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGStaticMeshDataVisualization.cpp, строка 12 · function

```
FPCGTableVisualizerInfo IPCGStaticMeshDataVisualization::GetTableVisualizerInfoWithDomain(const UPCGData * Data,const FPCGMetadataDomainID & DomainID) const
```

AST · строки 12–19

```
14 Объявляет — FPCGTableVisualizerInfo Info;
15 Записывает в Info.Data значение Data
18 Возвращает Info
```

<a id="sym-582969"></a>

## IPCGStaticMeshDataVisualization::LoadRequiredResources

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGStaticMeshDataVisualization.cpp, строка 21 · function

```
TArray<TSharedPtr<FStreamableHandle>> IPCGStaticMeshDataVisualization::LoadRequiredResources(const UPCGData * Data) const
```

AST · строки 21–31

```
23 Объявляет — TArray<TSharedPtr<FStreamableHandle>> LoadHandles;
25 Если (const UPCGStaticMeshResourceData* StaticMeshData = Cast<UPCGStaticMeshResourceData>(Data))
27   Вызывает LoadHandles.Add(StaticMeshData->RequestResourceLoad())
30 Возвращает LoadHandles
```

<a id="sym-582970"></a>

## IPCGStaticMeshDataVisualization::GetViewportSetupFunc

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGStaticMeshDataVisualization.cpp, строка 33 · function

```
FPCGSetupSceneFunc IPCGStaticMeshDataVisualization::GetViewportSetupFunc(const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data) const
```

AST · строки 33–62

```
35 Возвращает [this](FPCGSceneSetupParams& InOutParams) { check(InOutParams.Scene); check(InOutParams.EditorViewportClient); if (InOutParams.Resources.IsEmpty()) { return; } // Note: Using UMaterialEditorMeshComponent subclass for more accurate mesh bounds. TObjectPtr<UStaticMeshComponent> MeshComponent = NewObject<UMaterialEditorMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient); InOutParams.ManagedResources.Add(MeshComponent); if (GEditor->PreviewPlatform.GetEffectivePreviewFeatureLevel() <= ERHIFeatureLevel::ES3_1) { MeshComponent->SetMobility(EComponentMobility::Static); } InOutParams.Scene->AddComponent(MeshComponent, FTransform::Identity); UStaticMesh* StaticMesh = Cast<UStaticMesh>(InOutParams.Resources[0]); MeshComponent->SetStaticMesh(StaticMesh); // Bounds will be updated already by SetStaticMesh() call. InOutParams.FocusBounds = MeshComponent->Bounds; }
```

<a id="sym-582971"></a>

## IPCGStaticMeshDataVisualization::GetViewportSetupFunc::__anon339185730102

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGStaticMeshDataVisualization.cpp, строка 36 · function

```
IPCGStaticMeshDataVisualization::GetViewportSetupFunc::__anon339185730102(FPCGSceneSetupParams& InOutParams)
```

Лямбда AST · строки 36–61

```
35 Захват лямбды — [this]
37 Вызывает check(InOutParams.Scene)
38 Вызывает check(InOutParams.EditorViewportClient)
40 Если (InOutParams.Resources.IsEmpty())
42   Завершает вызов без значения
46 Объявляет — TObjectPtr<UStaticMeshComponent> MeshComponent = NewObject<UMaterialEditorMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient);
47 Вызывает InOutParams.ManagedResources.Add(MeshComponent)
49 Если (GEditor->PreviewPlatform.GetEffectivePreviewFeatureLevel() <= ERHIFeatureLevel::ES3_1)
51   Вызывает MeshComponent->SetMobility(EComponentMobility::Static)
54 Вызывает InOutParams.Scene->AddComponent(MeshComponent, FTransform::Identity)
56 Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMesh>(InOutParams.Resources[0]);
57 Вызывает MeshComponent->SetStaticMesh(StaticMesh)
60 Записывает в InOutParams.FocusBounds значение MeshComponent->Bounds
```

<a id="sym-582972"></a>

## FPCGTexture2DArrayDataVisualization::LoadRequiredResources

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGTexture2DArrayDataVisualization.cpp, строка 17 · function

```
TArray<TSharedPtr<FStreamableHandle>> FPCGTexture2DArrayDataVisualization::LoadRequiredResources(const UPCGData * Data) const
```

AST · строки 17–24

```
19 Объявляет — TArray<TSharedPtr<FStreamableHandle>> LoadHandles;
20 Вызывает LoadHandles.Add(UAssetManager::GetStreamableManager().RequestAsyncLoad(PCGTextureVisualizationConstants::PlaneMeshPath, nullptr))
21 Вызывает LoadHandles.Add(UAssetManager::GetStreamableManager().RequestAsyncLoad(PCGTextureVisualizationConstants::DebugMaterialPath, nullptr))
23 Возвращает LoadHandles
```

<a id="sym-582973"></a>

## FPCGTexture2DArrayDataVisualization::GetViewportSetupFunc

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGTexture2DArrayDataVisualization.cpp, строка 26 · function

```
FPCGSetupSceneFunc FPCGTexture2DArrayDataVisualization::GetViewportSetupFunc(const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data) const
```

AST · строки 26–126

```
28 Возвращает [this, WeakData=TWeakObjectPtr<const UPCGTexture2DArrayData>(Cast<UPCGTexture2DArrayData>(Data))](FPCGSceneSetupParams& InOutParams) { check(InOutParams.Scene); check(InOutParams.EditorViewportClient); check(InOutParams.EditorViewportClient->Viewport); if (InOutParams.Resources.Num() != 2) { return; } if (!WeakData.IsValid()) { UE_LOGF(LogPCG, Error, "Failed to setup data viewport, the data was lost or invalid."); return; } const EPCGTextureResourceType ResourceType = WeakData->GetResourceType(); TObjectPtr<UTexture> Texture = nullptr; bool bIsTextureArray = false; const uint16 SliceIndex = 0; if (ResourceType == EPCGTextureResourceType::TextureObject) { Texture = WeakData->GetTexture(); bIsTextureArray = true; } else if (ResourceType == EPCGTextureResourceType::ExportedTexture) { FPCGVisualizationTexture2DParams VisParams; VisParams.TextureRHI = WeakData->GetRHI(); VisParams.Resolution = WeakData->GetResolution(); VisParams.SliceIndex = SliceIndex; Texture = UPCGVisualizationTexture2D::Create(VisParams); InOutParams.ManagedResources.Add(Texture); } else { UE_LOGF(LogPCG, Error, "Texture2DArray data uses an unsupported resource type for data viewport visualization."); return; } UMaterialInterface* DebugMaterial = Cast<UMaterialInterface>(InOutParams.Resources[1]); UMaterialInstanceDynamic* MaterialInstance = UMaterialInstanceDynamic::Create(DebugMaterial, GetTransientPackage()); if (bIsTextureArray) { MaterialInstance->SetTextureParameterValue(FName(TEXT("DebugTextureArray")), Texture); MaterialInstance->SetScalarParameterValue(FName(TEXT("SliceIndex")), SliceIndex); MaterialInstance->SetScalarParameterValue(FName(TEXT("UseTextureArray")), 1.0f); } else { MaterialInstance->SetTextureParameterValue(FName(TEXT("DebugTexture")), Texture); } InOutParams.ManagedResources.Add(MaterialInstance); if (WeakData->GetArraySize() > 1) { InOutParams.ViewportToolbarWidget = SNew(SPCGTextureSliceSelector) .WeakData(WeakData) .WeakMaterial(MaterialInstance) .ViewportClient(InOutParams.EditorViewportClient); } TObjectPtr<UStaticMeshComponent> MeshComponent = NewObject<UStaticMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient); MeshComponent->SetStaticMesh(Cast<UStaticMesh>(InOutParams.Resources[0])); MeshComponent->OverrideMaterials.Add(MaterialInstance); InOutParams.ManagedResources.Add(MeshComponent); if (GEditor->PreviewPlatform.GetEffectivePreviewFeatureLevel() <= ERHIFeatureLevel::ES3_1) { MeshComponent->SetMobility(EComponentMobility::Static); } static const FTransform MeshTransform(FRotator(0.0, -90.0, 0.0), FVector::ZeroVector, FVector::OneVector); InOutParams.Scene->AddComponent(MeshComponent, MeshTransform); // @todo_pcg: These settings should all be exposed through InOutParams. Textures should probably have their own preview scene profile that gets selected automatically. InOutParams.Scene->SetFloorVisibility(false); InOutParams.Scene->SetEnvironmentVisibility(false); InOutParams.PreferredViewportType = ELevelViewportType::LVT_OrthoTop; InOutParams.EditorViewportClient->SetViewMode(EViewModeIndex::VMI_Unlit); const FIntPoint ViewportSize = InOutParams.EditorViewportClient->Viewport->GetSizeXY(); if (ViewportSize.X > 0 && ViewportSize.Y > 0) { // Bounds will be updated already by SetStaticMesh() call. InOutParams.FocusBounds = MeshComponent->Bounds; // Fit the orthographic zoom to the mesh. 0.8f is chosen arbitrarily to add some padding around the mesh. const float MeshUnitsPerPixel = FMath::Max(InOutParams.FocusBounds.BoxExtent.X / ViewportSize.X, InOutParams.FocusBounds.BoxExtent.Y / ViewportSize.Y) * 2.0f; InOutParams.FocusOrthoZoom = FMath::Clamp(MeshUnitsPerPixel * DEFAULT_ORTHOZOOM * 0.8f, MIN_ORTHOZOOM, MAX_ORTHOZOOM); } }
```

<a id="sym-582974"></a>

## FPCGTexture2DArrayDataVisualization::GetViewportSetupFunc::__anondd2cab040102

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGTexture2DArrayDataVisualization.cpp, строка 29 · function

```
FPCGTexture2DArrayDataVisualization::GetViewportSetupFunc::__anondd2cab040102(FPCGSceneSetupParams& InOutParams)
```

Лямбда AST · строки 29–125

```
28 Захват лямбды — [this, WeakData=TWeakObjectPtr<const UPCGTexture2DArrayData>(Cast<UPCGTexture2DArrayData>(Data))]
30 Вызывает check(InOutParams.Scene)
31 Вызывает check(InOutParams.EditorViewportClient)
32 Вызывает check(InOutParams.EditorViewportClient->Viewport)
34 Если (InOutParams.Resources.Num() != 2)
36   Завершает вызов без значения
39 Если (!WeakData.IsValid())
41   Вызывает UE_LOGF(LogPCG, Error, "Failed to setup data viewport, the data was lost or invalid.")
42   Завершает вызов без значения
45 Объявляет — const EPCGTextureResourceType ResourceType = WeakData->GetResourceType();
46 Объявляет — TObjectPtr<UTexture> Texture = nullptr;
47 Объявляет — bool bIsTextureArray = false;
48 Объявляет — const uint16 SliceIndex = 0;
50 Если (ResourceType == EPCGTextureResourceType::TextureObject)
52   Записывает в Texture значение WeakData->GetTexture()
53   Записывает в bIsTextureArray значение true
55 Иначе
55   Если (ResourceType == EPCGTextureResourceType::ExportedTexture)
57     Объявляет — FPCGVisualizationTexture2DParams VisParams;
58     Записывает в VisParams.TextureRHI значение WeakData->GetRHI()
59     Записывает в VisParams.Resolution значение WeakData->GetResolution()
60     Записывает в VisParams.SliceIndex значение SliceIndex
62     Записывает в Texture значение UPCGVisualizationTexture2D::Create(VisParams)
63     Вызывает InOutParams.ManagedResources.Add(Texture)
65   Иначе
67     Вызывает UE_LOGF(LogPCG, Error, "Texture2DArray data uses an unsupported resource type for data viewport visualization.")
68     Завершает вызов без значения
71 Объявляет — UMaterialInterface* DebugMaterial = Cast<UMaterialInterface>(InOutParams.Resources[1]);
72 Объявляет — UMaterialInstanceDynamic* MaterialInstance = UMaterialInstanceDynamic::Create(DebugMaterial, GetTransientPackage());
74 Если (bIsTextureArray)
76   Вызывает MaterialInstance->SetTextureParameterValue(FName(TEXT("DebugTextureArray")), Texture)
77   Вызывает MaterialInstance->SetScalarParameterValue(FName(TEXT("SliceIndex")), SliceIndex)
78   Вызывает MaterialInstance->SetScalarParameterValue(FName(TEXT("UseTextureArray")), 1.0f)
80 Иначе
82   Вызывает MaterialInstance->SetTextureParameterValue(FName(TEXT("DebugTexture")), Texture)
85 Вызывает InOutParams.ManagedResources.Add(MaterialInstance)
87 Если (WeakData->GetArraySize() > 1)
89   Записывает в InOutParams.ViewportToolbarWidget значение SNew(SPCGTextureSliceSelector) .WeakData(WeakData) .WeakMaterial(MaterialInstance) .ViewportClient(InOutParams.EditorViewportClient)
95 Объявляет — TObjectPtr<UStaticMeshComponent> MeshComponent = NewObject<UStaticMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient);
96 Вызывает MeshComponent->SetStaticMesh(Cast<UStaticMesh>(InOutParams.Resources[0]))
97 Вызывает MeshComponent->OverrideMaterials.Add(MaterialInstance)
98 Вызывает InOutParams.ManagedResources.Add(MeshComponent)
100 Если (GEditor->PreviewPlatform.GetEffectivePreviewFeatureLevel() <= ERHIFeatureLevel::ES3_1)
102   Вызывает MeshComponent->SetMobility(EComponentMobility::Static)
105 Объявляет — static const FTransform MeshTransform(FRotator(0.0, -90.0, 0.0), FVector::ZeroVector, FVector::OneVector);
106 Вызывает InOutParams.Scene->AddComponent(MeshComponent, MeshTransform)
109 Вызывает InOutParams.Scene->SetFloorVisibility(false)
110 Вызывает InOutParams.Scene->SetEnvironmentVisibility(false)
111 Записывает в InOutParams.PreferredViewportType значение ELevelViewportType::LVT_OrthoTop
112 Вызывает InOutParams.EditorViewportClient->SetViewMode(EViewModeIndex::VMI_Unlit)
114 Объявляет — const FIntPoint ViewportSize = InOutParams.EditorViewportClient->Viewport->GetSizeXY();
116 Если (ViewportSize.X > 0 && ViewportSize.Y > 0)
119   Записывает в InOutParams.FocusBounds значение MeshComponent->Bounds
122   Объявляет — const float MeshUnitsPerPixel = FMath::Max(InOutParams.FocusBounds.BoxExtent.X / ViewportSize.X, InOutParams.FocusBounds.BoxExtent.Y / ViewportSize.Y) * 2.0f;
123   Записывает в InOutParams.FocusOrthoZoom значение FMath::Clamp(MeshUnitsPerPixel * DEFAULT_ORTHOZOOM * 0.8f, MIN_ORTHOZOOM, MAX_ORTHOZOOM)
```

<a id="sym-582975"></a>

## PCGVisTexture2DHelpers::CreateDummyTexture

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVisualizationTexture2D.cpp, строка 20 · function

```
FTextureRHIRef PCGVisTexture2DHelpers::CreateDummyTexture(FRHICommandListImmediate & RHICmdList)
```

AST · строки 20–36

```
22 Объявляет — const FRHITextureCreateDesc DummyTextureDesc = FRHITextureCreateDesc::Create2D(TEXT("PCGDummyTexture"), 1, 1, PF_G8) .SetFlags(ETextureCreateFlags::ShaderResource);
26 Объявляет — FTextureRHIRef DummyTexture = RHICmdList.CreateTexture(DummyTextureDesc);
29 Объявляет — uint32 DestStride;
30 Объявляет — uint8* DestBuffer = (uint8*)RHICmdList.LockTexture2D(DummyTexture, 0, RLM_WriteOnly, DestStride, false);
31 Записывает в *DestBuffer значение 0
32 Вызывает RHICmdList.UnlockTexture2D(DummyTexture, 0, false)
35 Возвращает DummyTexture
```

<a id="sym-582976"></a>

## FPCGVisualizationTexture2DResource::FPCGVisualizationTexture2DResource

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVisualizationTexture2D.cpp, строка 46 · function

```
FPCGVisualizationTexture2DResource::FPCGVisualizationTexture2DResource(UPCGVisualizationTexture2D * InOwner)
```

AST · строки 46–48

```
47 Инициализирует — : Owner(InOwner)
48 Пустое тело функции.
```

<a id="sym-582977"></a>

## FPCGVisualizationTexture2DResource::GetSizeX

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVisualizationTexture2D.cpp, строка 50 · function

```
uint32 FPCGVisualizationTexture2DResource::GetSizeX() const
```

AST · строки 50–50

```
50 Возвращает ensure(Owner) ? Owner->GetSurfaceWidth() : 1u
```

<a id="sym-582978"></a>

## FPCGVisualizationTexture2DResource::GetSizeY

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVisualizationTexture2D.cpp, строка 51 · function

```
uint32 FPCGVisualizationTexture2DResource::GetSizeY() const
```

AST · строки 51–51

```
51 Возвращает ensure(Owner) ? Owner->GetSurfaceHeight() : 1u
```

<a id="sym-582979"></a>

## FPCGVisualizationTexture2DResource::InitRHI

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVisualizationTexture2D.cpp, строка 54 · prototype

```
void FPCGVisualizationTexture2DResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0583.md#sym-582981)

Комментарий исходника

```
Called when the resource is initialized. This is only called by the rendering thread.
```

<a id="sym-582980"></a>

## FPCGVisualizationTexture2DResource::ReleaseRHI

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVisualizationTexture2D.cpp, строка 57 · prototype

```
void FPCGVisualizationTexture2DResource::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0583.md#sym-582982)

Комментарий исходника

```
Called when the resource is released. This is only called by the rendering thread.
```

<a id="sym-582981"></a>

## FPCGVisualizationTexture2DResource::InitRHI

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVisualizationTexture2D.cpp, строка 64 · function

```
void FPCGVisualizationTexture2DResource::InitRHI(FRHICommandListBase & RHICmdListBase)
```

AST · строки 64–111

```
66 Если (!Owner)
68   Завершает вызов без значения
71 Объявляет — FRHICommandListImmediate& RHICmdList = RHICmdListBase.GetAsImmediate();
73 Объявляет — FTextureRHIRef SourceTextureRHI = Owner->GetTextureRHI();
75 Если (SourceTextureRHI.IsValid())
77   Объявляет — RenderCaptureInterface::FScopedCapture RenderCapture(PCGVisTexture2DHelpers::GTriggerGPUCaptureDispatches > 0, &RHICmdList, TEXT("FPCGVisualizationTextureResource::InitRHI::CopySource"));
78   Записывает в PCGVisTexture2DHelpers::GTriggerGPUCaptureDispatches значение FMath::Max(PCGVisTexture2DHelpers::GTriggerGPUCaptureDispatches - 1, 0)
81   Объявляет — const FRHITextureDesc& SourceDesc = SourceTextureRHI->GetDesc();
83   Объявляет — const FRHITextureCreateDesc CreateDesc = FRHITextureCreateDesc::Create2D(TEXT("PCGVisualizationTexture2D")) .SetExtent(SourceDesc.Extent) .SetFormat(SourceDesc.Format) .SetFlags(SourceDesc.Flags) .SetInitialState(ERHIAccess::CopyDest);
90   Записывает в TextureRHI значение RHICmdList.CreateTexture(CreateDesc)
93   Вызывает RHICmdList.Transition(FRHITransitionInfo(SourceTextureRHI, ERHIAccess::Unknown, ERHIAccess::CopySrc))
96   Объявляет — FRHICopyTextureInfo CopyInfo;
97   Записывает в CopyInfo.SourceSliceIndex значение Owner->GetSliceIndex()
98   Вызывает RHICmdList.CopyTexture(SourceTextureRHI, TextureRHI, CopyInfo)
100   Вызывает RHICmdList.Transition(FRHITransitionInfo(TextureRHI, ERHIAccess::CopyDest, ERHIAccess::SRVMask))
102 Иначе
105   Записывает в TextureRHI значение PCGVisTexture2DHelpers::CreateDummyTexture(RHICmdList)
108 Записывает в SamplerStateRHI значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
110 Вызывает RHICmdList.UpdateTextureReference(Owner->TextureReference.TextureReferenceRHI, TextureRHI)
```

<a id="sym-582982"></a>

## FPCGVisualizationTexture2DResource::ReleaseRHI

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVisualizationTexture2D.cpp, строка 113 · function

```
void FPCGVisualizationTexture2DResource::ReleaseRHI()
```

AST · строки 113–122

```
115 Если (Owner)
117   Вызывает RHIClearTextureReference(Owner->TextureReference.TextureReferenceRHI)
120 Вызывает FTextureResource::ReleaseRHI()
121 Вызывает TextureRHI.SafeRelease()
```

<a id="sym-582983"></a>

## UPCGVisualizationTexture2D::CreateResource

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVisualizationTexture2D.cpp, строка 124 · function

```
FTextureResource * UPCGVisualizationTexture2D::CreateResource()
```

AST · строки 124–127

```
126 Возвращает new FPCGVisualizationTexture2DResource(this)
```

<a id="sym-582984"></a>

## UPCGVisualizationTexture2D::GetSurfaceWidth

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVisualizationTexture2D.cpp, строка 129 · function

```
float UPCGVisualizationTexture2D::GetSurfaceWidth() const
```

AST · строки 129–132

```
131 Возвращает Resolution.X
```

<a id="sym-582985"></a>

## UPCGVisualizationTexture2D::GetSurfaceHeight

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVisualizationTexture2D.cpp, строка 134 · function

```
float UPCGVisualizationTexture2D::GetSurfaceHeight() const
```

AST · строки 134–137

```
136 Возвращает Resolution.Y
```

<a id="sym-582986"></a>

## UPCGVisualizationTexture2D::GetTextureRHI

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVisualizationTexture2D.cpp, строка 139 · function

```
FTextureRHIRef UPCGVisualizationTexture2D::GetTextureRHI() const
```

AST · строки 139–142

```
141 Возвращает TextureRHI
```

<a id="sym-582987"></a>

## UPCGVisualizationTexture2D::GetSliceIndex

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVisualizationTexture2D.cpp, строка 144 · function

```
uint16 UPCGVisualizationTexture2D::GetSliceIndex() const
```

AST · строки 144–147

```
146 Возвращает SliceIndex
```

<a id="sym-582988"></a>

## UPCGVisualizationTexture2D::Init

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVisualizationTexture2D.cpp, строка 149 · function

```
void UPCGVisualizationTexture2D::Init(const FPCGVisualizationTexture2DParams & InParams)
```

AST · строки 149–156

```
151 Записывает в TextureRHI значение InParams.TextureRHI
152 Записывает в Resolution значение InParams.Resolution
153 Записывает в SliceIndex значение InParams.SliceIndex
155 Вызывает UpdateResource()
```

<a id="sym-582989"></a>

## UPCGVisualizationTexture2D::Create

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVisualizationTexture2D.cpp, строка 158 · function

```
UPCGVisualizationTexture2D * UPCGVisualizationTexture2D::Create(const FPCGVisualizationTexture2DParams & InParams)
```

AST · строки 158–165

```
160 Объявляет — UPCGVisualizationTexture2D* NewTexture = NewObject<UPCGVisualizationTexture2D>(GetTransientPackage(), NAME_None, RF_Transient);
162 Вызывает NewTexture->Init(InParams)
164 Возвращает NewTexture
```

<a id="sym-582990"></a>

## UPCGVisualizationTexture2D::GetTextureClass

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVisualizationTexture2D.h, строка 36 · function

```
ETextureClass UPCGVisualizationTexture2D::GetTextureClass() const
```

AST · строки 36–36

```
36 Возвращает ETextureClass::TwoDDynamic
```

<a id="sym-582991"></a>

## UPCGVisualizationTexture2D::CreateResource

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVisualizationTexture2D.h, строка 37 · prototype

```
FTextureResource * UPCGVisualizationTexture2D::CreateResource()
```

[Разбор связанной реализации](symbols-0583.md#sym-582983)

<a id="sym-582992"></a>

## UPCGVisualizationTexture2D::GetMaterialType

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVisualizationTexture2D.h, строка 38 · function

```
EMaterialValueType UPCGVisualizationTexture2D::GetMaterialType() const
```

AST · строки 38–38

```
38 Возвращает MCT_Texture2D
```

<a id="sym-582993"></a>

## UPCGVisualizationTexture2D::GetSurfaceWidth

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVisualizationTexture2D.h, строка 39 · prototype

```
float UPCGVisualizationTexture2D::GetSurfaceWidth() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582984)

<a id="sym-582994"></a>

## UPCGVisualizationTexture2D::GetSurfaceHeight

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVisualizationTexture2D.h, строка 40 · prototype

```
float UPCGVisualizationTexture2D::GetSurfaceHeight() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582985)

<a id="sym-582995"></a>

## UPCGVisualizationTexture2D::GetSurfaceDepth

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVisualizationTexture2D.h, строка 41 · function

```
float UPCGVisualizationTexture2D::GetSurfaceDepth() const
```

AST · строки 41–41

```
41 Возвращает 0
```

<a id="sym-582996"></a>

## UPCGVisualizationTexture2D::GetSurfaceArraySize

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVisualizationTexture2D.h, строка 42 · function

```
uint32 UPCGVisualizationTexture2D::GetSurfaceArraySize() const
```

AST · строки 42–42

```
42 Возвращает 0
```

<a id="sym-582997"></a>

## UPCGVisualizationTexture2D::Init

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVisualizationTexture2D.h, строка 45 · prototype

```
void UPCGVisualizationTexture2D::Init(const FPCGVisualizationTexture2DParams & InParams)
```

[Разбор связанной реализации](symbols-0583.md#sym-582988)

<a id="sym-582998"></a>

## UPCGVisualizationTexture2D::Create

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVisualizationTexture2D.h, строка 48 · prototype

```
UPCGVisualizationTexture2D * UPCGVisualizationTexture2D::Create(const FPCGVisualizationTexture2DParams & InParams)
```

[Разбор связанной реализации](symbols-0583.md#sym-582989)

Комментарий исходника

```
Creates and initializes a new UPCGVisualizationTexture2D from the texture data.
```

<a id="sym-582999"></a>

## UPCGVisualizationTexture2D::GetTextureRHI

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVisualizationTexture2D.h, строка 50 · prototype

```
FTextureRHIRef UPCGVisualizationTexture2D::GetTextureRHI() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582986)

<a id="sym-583000"></a>

## UPCGVisualizationTexture2D::GetSliceIndex

Plugins/PCG/Source/PCGEditor/Private/DataVisualizations/PCGVisualizationTexture2D.h, строка 51 · prototype

```
uint16 UPCGVisualizationTexture2D::GetSliceIndex() const
```

[Разбор связанной реализации](symbols-0583.md#sym-582987)

