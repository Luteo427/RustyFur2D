# Записи 772001–773000

[По модулям](README.md) · [Предыдущий том](symbols-0772.md) · [Следующий том](symbols-0774.md)

<a id="sym-772001"></a>

## HdRenderIndex::GetResourceRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 434 · prototype

```
HD_API HdResourceRegistrySharedPtr HdRenderIndex::GetResourceRegistry() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772002"></a>

## HdRenderIndex::IsSceneIndexEmulationEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 440 · prototype

```
HD_API bool HdRenderIndex::IsSceneIndexEmulationEnabled()
```

Реализация для этой записи пока не установлена.

<a id="sym-772003"></a>

## HdRenderIndex::SceneIndexEmulationNoticeBatchBegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 450 · prototype

```
HD_API void HdRenderIndex::SceneIndexEmulationNoticeBatchBegin()
```

Реализация для этой записи пока не установлена.

<a id="sym-772004"></a>

## HdRenderIndex::SceneIndexEmulationNoticeBatchEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 458 · prototype

```
HD_API void HdRenderIndex::SceneIndexEmulationNoticeBatchEnd()
```

Реализация для этой записи пока не установлена.

<a id="sym-772005"></a>

## HdRenderIndex::MergingSceneIndexNoticeBatchBegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 466 · prototype

```
HD_API void HdRenderIndex::MergingSceneIndexNoticeBatchBegin()
```

Реализация для этой записи пока не установлена.

<a id="sym-772006"></a>

## HdRenderIndex::MergingSceneIndexNoticeBatchEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 474 · prototype

```
HD_API void HdRenderIndex::MergingSceneIndexNoticeBatchEnd()
```

Реализация для этой записи пока не установлена.

<a id="sym-772007"></a>

## HdRenderIndex::GetInstanceName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 477 · prototype

```
HD_API std::string HdRenderIndex::GetInstanceName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772008"></a>

## HdRenderIndex::HdRenderIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 482 · prototype

```
HdRenderIndex::HdRenderIndex(HdRenderDelegate * renderDelegate,HdDriverVector const & drivers,const std::string & instanceName,const std::string & appName,HdSceneIndexBaseRefPtr const & terminalSceneIndex=nullptr,bool createFrontEndEmulationOnly=false)
```

Комментарий исходника

```
The render index constructor is private so we can check
renderDelegate before construction: see HdRenderIndex::New(...).
```

<a id="sym-772009"></a>

## HdRenderIndex::_CompactPrimIds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 496 · prototype

```
void HdRenderIndex::_CompactPrimIds()
```

Комментарий исходника

```
Go through all RPrims and reallocate their instance ids
This is called once we have exhausted all 24bit instance ids.
```

<a id="sym-772010"></a>

## HdRenderIndex::_AllocatePrimId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 499 · prototype

```
void HdRenderIndex::_AllocatePrimId(HdRprim * prim)
```

Комментарий исходника

```
Allocate the next available instance id to the prim
```

<a id="sym-772011"></a>

## HdRenderIndex::_InsertSceneDelegateTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 507 · prototype

```
HD_API void HdRenderIndex::_InsertSceneDelegateTask(HdSceneDelegate * delegate,SdfPath const & taskId,HdLegacyTaskFactorySharedPtr factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-772012"></a>

## HdRenderIndex::_GetTypeId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 513 · prototype

```
const TfToken & HdRenderIndex::_GetTypeId()
```

Реализация для этой записи пока не установлена.

<a id="sym-772013"></a>

## HdRenderIndex::_InsertRprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 535 · prototype

```
void HdRenderIndex::_InsertRprim(TfToken const & typeId,HdSceneDelegate * sceneDelegate,SdfPath const & rprimId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772014"></a>

## HdRenderIndex::_InsertSprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 538 · prototype

```
void HdRenderIndex::_InsertSprim(TfToken const & typeId,HdSceneDelegate * delegate,SdfPath const & sprimId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772015"></a>

## HdRenderIndex::_InsertBprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 541 · prototype

```
void HdRenderIndex::_InsertBprim(TfToken const & typeId,HdSceneDelegate * delegate,SdfPath const & bprimId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772016"></a>

## HdRenderIndex::_InsertInstancer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 544 · prototype

```
void HdRenderIndex::_InsertInstancer(HdSceneDelegate * delegate,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772017"></a>

## HdRenderIndex::_InsertTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 546 · prototype

```
void HdRenderIndex::_InsertTask(HdSceneDelegate * delegate,SdfPath const & id,HdTaskSharedPtr const & task)
```

Реализация для этой записи пока не установлена.

<a id="sym-772018"></a>

## HdRenderIndex::_RemoveRprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 550 · prototype

```
void HdRenderIndex::_RemoveRprim(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772019"></a>

## HdRenderIndex::_RemoveSprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 551 · prototype

```
void HdRenderIndex::_RemoveSprim(TfToken const & typeId,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772020"></a>

## HdRenderIndex::_RemoveBprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 552 · prototype

```
void HdRenderIndex::_RemoveBprim(TfToken const & typeId,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772021"></a>

## HdRenderIndex::_RemoveInstancer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 553 · prototype

```
void HdRenderIndex::_RemoveInstancer(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772022"></a>

## HdRenderIndex::_RemoveSubtree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 554 · prototype

```
void HdRenderIndex::_RemoveSubtree(SdfPath const & id,HdSceneDelegate * sceneDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-772023"></a>

## HdRenderIndex::_RemoveRprimSubtree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 555 · prototype

```
void HdRenderIndex::_RemoveRprimSubtree(const SdfPath & root,HdSceneDelegate * sceneDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-772024"></a>

## HdRenderIndex::_RemoveInstancerSubtree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 557 · prototype

```
void HdRenderIndex::_RemoveInstancerSubtree(const SdfPath & root,HdSceneDelegate * sceneDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-772025"></a>

## HdRenderIndex::_RemoveExtComputationSubtree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 559 · prototype

```
void HdRenderIndex::_RemoveExtComputationSubtree(const SdfPath & root,HdSceneDelegate * sceneDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-772026"></a>

## HdRenderIndex::_RemoveTaskSubtree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 561 · prototype

```
void HdRenderIndex::_RemoveTaskSubtree(const SdfPath & root,HdSceneDelegate * sceneDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-772027"></a>

## HdRenderIndex::_RemoveTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 563 · prototype

```
void HdRenderIndex::_RemoveTask(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772028"></a>

## HdRenderIndex::_Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 564 · prototype

```
void HdRenderIndex::_Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-772029"></a>

## HdRenderIndex::_InitPrimTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 629 · prototype

```
void HdRenderIndex::_InitPrimTypes()
```

Комментарий исходника

```
Register the render delegate's list of supported prim types.
```

<a id="sym-772030"></a>

## HdRenderIndex::_CreateFallbackPrims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 632 · prototype

```
bool HdRenderIndex::_CreateFallbackPrims()
```

Комментарий исходника

```
Creates fallback prims for each supported prim type.
```

<a id="sym-772031"></a>

## HdRenderIndex::_DestroyFallbackPrims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 635 · prototype

```
void HdRenderIndex::_DestroyFallbackPrims()
```

Комментарий исходника

```
Release the fallback prims.
```

<a id="sym-772032"></a>

## HdRenderIndex::_AppendDrawItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 640 · prototype

```
void HdRenderIndex::_AppendDrawItems(const SdfPathVector & rprimIds,size_t begin,size_t end,HdRprimCollection const & collection,_ConcurrentDrawItems * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-772033"></a>

## HdRenderIndex::_ConfigureReprs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 649 · prototype

```
void HdRenderIndex::_ConfigureReprs()
```

Комментарий исходника

```
Register core hydra reprs. Only ever called once, the first time
a render index is created.
XXX: This code should move to the application layer.
```

<a id="sym-772034"></a>

## HdRenderIndex::HdRenderIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 652 · prototype

```
HdRenderIndex::HdRenderIndex()
```

Явное объявление · строки 652–652

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-772035"></a>

## HdRenderIndex::HdRenderIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 655 · prototype

```
HdRenderIndex::HdRenderIndex(const HdRenderIndex &)
```

Явное объявление · строки 655–655

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-772036"></a>

## HdRenderIndex::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 656 · prototype

```
HdRenderIndex & HdRenderIndex::operator =(const HdRenderIndex &)
```

Явное объявление · строки 656–656

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-772037"></a>

## HdRenderIndex::InsertTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndex.h, строка 662 · function

```
void HdRenderIndex::InsertTask(HdSceneDelegate * delegate,SdfPath const & id)
```

AST · строки 662–666

```
664 Вызывает _InsertSceneDelegateTask( delegate, id, HdMakeLegacyTaskFactory<T>())
```

<a id="sym-772038"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndexAdapterSceneIndex.h, строка 19 · prototype

```
TF_DECLARE_REF_PTRS(HdRenderIndexAdapterSceneIndex)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-772039"></a>

## HdRenderIndexAdapterSceneIndex::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndexAdapterSceneIndex.h, строка 30 · function

```
HdRenderIndexAdapterSceneIndexRefPtr HdRenderIndexAdapterSceneIndex::New(HdContainerDataSourceHandle const & inputArgs)
```

AST · строки 30–34

```
33 Возвращает TfCreateRefPtr(new HdRenderIndexAdapterSceneIndex(inputArgs))
```

<a id="sym-772040"></a>

## HdRenderIndexAdapterSceneIndex::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndexAdapterSceneIndex.h, строка 36 · function

```
HdRenderIndexAdapterSceneIndexRefPtr HdRenderIndexAdapterSceneIndex::New(const HdRenderDelegateInfo & info)
```

AST · строки 36–40

```
39 Возвращает TfCreateRefPtr(new HdRenderIndexAdapterSceneIndex(info))
```

<a id="sym-772041"></a>

## HdRenderIndexAdapterSceneIndex::GetRenderIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndexAdapterSceneIndex.h, строка 42 · function

```
HdRenderIndex * HdRenderIndexAdapterSceneIndex::GetRenderIndex() const
```

Возвращает результат _renderIndex.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает _renderIndex.get()
```

<a id="sym-772042"></a>

## HdRenderIndexAdapterSceneIndex::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndexAdapterSceneIndex.h, строка 45 · prototype

```
HD_API HdSceneIndexPrim HdRenderIndexAdapterSceneIndex::GetPrim(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-772043"></a>

## HdRenderIndexAdapterSceneIndex::GetChildPrimPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndexAdapterSceneIndex.h, строка 48 · prototype

```
HD_API SdfPathVector HdRenderIndexAdapterSceneIndex::GetChildPrimPaths(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-772044"></a>

## HdRenderIndexAdapterSceneIndex::~HdRenderIndexAdapterSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndexAdapterSceneIndex.h, строка 51 · prototype

```
HD_API HdRenderIndexAdapterSceneIndex::~HdRenderIndexAdapterSceneIndex()
```

Реализация для этой записи пока не установлена.

<a id="sym-772045"></a>

## HdRenderIndexAdapterSceneIndex::HdRenderIndexAdapterSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndexAdapterSceneIndex.h, строка 55 · prototype

```
HD_API HdRenderIndexAdapterSceneIndex::HdRenderIndexAdapterSceneIndex(HdContainerDataSourceHandle const & inputArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-772046"></a>

## HdRenderIndexAdapterSceneIndex::HdRenderIndexAdapterSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndexAdapterSceneIndex.h, строка 59 · prototype

```
HD_API HdRenderIndexAdapterSceneIndex::HdRenderIndexAdapterSceneIndex(const HdRenderDelegateInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-772047"></a>

## HdRenderIndexAdapterSceneIndex::_Observer::_Observer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndexAdapterSceneIndex.h, строка 69 · function

```
HdRenderIndexAdapterSceneIndex::_Observer::_Observer(HdRenderIndexAdapterSceneIndex * const owner)
```

AST · строки 69–70

```
70 Инициализирует — : _owner(owner)
70 Пустое тело функции.
```

<a id="sym-772048"></a>

## HdRenderIndexAdapterSceneIndex::_Observer::PrimsAdded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndexAdapterSceneIndex.h, строка 73 · prototype

```
HD_API void HdRenderIndexAdapterSceneIndex::_Observer::PrimsAdded(const HdSceneIndexBase & sender,const AddedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-772049"></a>

## HdRenderIndexAdapterSceneIndex::_Observer::PrimsRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndexAdapterSceneIndex.h, строка 78 · prototype

```
HD_API void HdRenderIndexAdapterSceneIndex::_Observer::PrimsRemoved(const HdSceneIndexBase & sender,const RemovedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-772050"></a>

## HdRenderIndexAdapterSceneIndex::_Observer::PrimsDirtied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndexAdapterSceneIndex.h, строка 83 · prototype

```
HD_API void HdRenderIndexAdapterSceneIndex::_Observer::PrimsDirtied(const HdSceneIndexBase & sender,const DirtiedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-772051"></a>

## HdRenderIndexAdapterSceneIndex::_Observer::PrimsRenamed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderIndexAdapterSceneIndex.h, строка 88 · prototype

```
HD_API void HdRenderIndexAdapterSceneIndex::_Observer::PrimsRenamed(const HdSceneIndexBase & sender,const RenamedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-772052"></a>

## HdRenderPass::HdRenderPass

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPass.h, строка 56 · prototype

```
HD_API HdRenderPass::HdRenderPass(HdRenderIndex * index,HdRprimCollection const & collection)
```

Реализация для этой записи пока не установлена.

<a id="sym-772053"></a>

## HdRenderPass::~HdRenderPass

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPass.h, строка 58 · prototype

```
HD_API HdRenderPass::~HdRenderPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-772054"></a>

## HdRenderPass::GetRprimCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPass.h, строка 61 · function

```
HdRprimCollection const & HdRenderPass::GetRprimCollection() const
```

Границы Ctags · строки 61–61

```
61 Возвращает _collection
```

<a id="sym-772055"></a>

## HdRenderPass::SetRprimCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPass.h, строка 66 · prototype

```
HD_API void HdRenderPass::SetRprimCollection(HdRprimCollection const & col)
```

Реализация для этой записи пока не установлена.

<a id="sym-772056"></a>

## HdRenderPass::GetRenderIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPass.h, строка 69 · function

```
HdRenderIndex * HdRenderPass::GetRenderIndex() const
```

AST · строки 69–69

```
69 Возвращает _renderIndex
```

<a id="sym-772057"></a>

## HdRenderPass::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPass.h, строка 77 · prototype

```
HD_API void HdRenderPass::Sync()
```

Реализация для этой записи пока не установлена.

<a id="sym-772058"></a>

## HdRenderPass::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPass.h, строка 85 · prototype

```
HD_API void HdRenderPass::Execute(HdRenderPassStateSharedPtr const & renderPassState,TfTokenVector const & renderTags)
```

Реализация для этой записи пока не установлена.

<a id="sym-772059"></a>

## HdRenderPass::IsConverged

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPass.h, строка 92 · function

```
bool HdRenderPass::IsConverged() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 92–92

```
92 Возвращает true
```

<a id="sym-772060"></a>

## HdRenderPass::_Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPass.h, строка 97 · prototype

```
void HdRenderPass::_Execute(HdRenderPassStateSharedPtr const & renderPassState,TfTokenVector const & renderTags)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-772061"></a>

## HdRenderPass::_MarkCollectionDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPass.h, строка 101 · function

```
void HdRenderPass::_MarkCollectionDirty()
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-772062"></a>

## HdRenderPass::_Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPass.h, строка 104 · function

```
void HdRenderPass::_Sync()
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-772063"></a>

## HdRenderPass::HdRenderPass

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPass.h, строка 109 · prototype

```
HdRenderPass::HdRenderPass(const HdRenderPass &)
```

Явное объявление · строки 109–109

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-772064"></a>

## HdRenderPass::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPass.h, строка 110 · prototype

```
HdRenderPass & HdRenderPass::operator =(const HdRenderPass &)
```

Явное объявление · строки 110–110

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-772065"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassSchema.h, строка 41 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdRenderPassSchemaTokens,HD_API,HD_RENDER_PASS_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-772066"></a>

## HdRenderPassSchema::HdRenderPassSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassSchema.h, строка 55 · function

```
HdRenderPassSchema::HdRenderPassSchema(HdContainerDataSourceHandle container)
```

AST · строки 55–56

```
56 Инициализирует — : HdSchema(container)
56 Пустое тело функции.
```

<a id="sym-772067"></a>

## HdRenderPassSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassSchema.h, строка 64 · prototype

```
HD_API HdRenderPassSchema HdRenderPassSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-772068"></a>

## HdRenderPassSchema::GetPassType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassSchema.h, строка 76 · prototype

```
HD_API HdTokenDataSourceHandle HdRenderPassSchema::GetPassType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772069"></a>

## HdRenderPassSchema::GetRenderSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassSchema.h, строка 79 · prototype

```
HD_API HdPathDataSourceHandle HdRenderPassSchema::GetRenderSource() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772070"></a>

## HdRenderPassSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassSchema.h, строка 89 · prototype

```
HD_API const TfToken & HdRenderPassSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-772071"></a>

## HdRenderPassSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassSchema.h, строка 94 · prototype

```
HD_API const HdDataSourceLocator & HdRenderPassSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772072"></a>

## HdRenderPassSchema::GetPassTypeLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassSchema.h, строка 109 · prototype

```
HD_API const HdDataSourceLocator & HdRenderPassSchema::GetPassTypeLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772073"></a>

## HdRenderPassSchema::GetRenderSourceLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassSchema.h, строка 113 · prototype

```
HD_API const HdDataSourceLocator & HdRenderPassSchema::GetRenderSourceLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772074"></a>

## HdRenderPassSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassSchema.h, строка 128 · prototype

```
HD_API HdContainerDataSourceHandle HdRenderPassSchema::BuildRetained(const HdTokenDataSourceHandle & passType,const HdPathDataSourceHandle & renderSource)
```

Реализация для этой записи пока не установлена.

<a id="sym-772075"></a>

## HdRenderPassSchema::Builder::SetPassType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassSchema.h, строка 143 · prototype

```
HD_API Builder & HdRenderPassSchema::Builder::SetPassType(const HdTokenDataSourceHandle & passType)
```

Реализация для этой записи пока не установлена.

<a id="sym-772076"></a>

## HdRenderPassSchema::Builder::SetRenderSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassSchema.h, строка 146 · prototype

```
HD_API Builder & HdRenderPassSchema::Builder::SetRenderSource(const HdPathDataSourceHandle & renderSource)
```

Реализация для этой записи пока не установлена.

<a id="sym-772077"></a>

## HdRenderPassSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassSchema.h, строка 151 · prototype

```
HD_API HdContainerDataSourceHandle HdRenderPassSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-772078"></a>

## HdRenderPassState::HdRenderPassState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 49 · prototype

```
HD_API HdRenderPassState::HdRenderPassState()
```

Реализация для этой записи пока не установлена.

<a id="sym-772079"></a>

## HdRenderPassState::~HdRenderPassState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 51 · prototype

```
HD_API HdRenderPassState::~HdRenderPassState()
```

Реализация для этой записи пока не установлена.

<a id="sym-772080"></a>

## HdRenderPassState::Prepare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 58 · prototype

```
HD_API void HdRenderPassState::Prepare(HdResourceRegistrySharedPtr const & resourceRegistry)
```

Реализация для этой записи пока не установлена.

<a id="sym-772081"></a>

## HdRenderPassState::SetCamera

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 68 · prototype

```
HD_API void HdRenderPassState::SetCamera(const HdCamera * camera)
```

Реализация для этой записи пока не установлена.

<a id="sym-772082"></a>

## HdRenderPassState::SetOverrideWindowPolicy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 75 · prototype

```
HD_API void HdRenderPassState::SetOverrideWindowPolicy(const std::optional<CameraUtilConformWindowPolicy> & overrideWindowPolicy)
```

Реализация для этой записи пока не установлена.

<a id="sym-772083"></a>

## HdRenderPassState::SetFraming

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 82 · prototype

```
HD_API void HdRenderPassState::SetFraming(const CameraUtilFraming & framing)
```

Реализация для этой записи пока не установлена.

<a id="sym-772084"></a>

## HdRenderPassState::SetViewport

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 89 · prototype

```
HD_API void HdRenderPassState::SetViewport(const GfVec4d & viewport)
```

Реализация для этой записи пока не установлена.

<a id="sym-772085"></a>

## HdRenderPassState::GetCamera

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 93 · function

```
HdCamera const * HdRenderPassState::GetCamera() const
```

AST · строки 93–93

```
93 Возвращает _camera
```

<a id="sym-772086"></a>

## HdRenderPassState::GetFraming

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 98 · function

```
const CameraUtilFraming & HdRenderPassState::GetFraming() const
```

AST · строки 98–98

```
98 Возвращает _framing
```

<a id="sym-772087"></a>

## HdRenderPassState::GetOverrideWindowPolicy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 103 · function

```
const std::optional<CameraUtilConformWindowPolicy> & HdRenderPassState::GetOverrideWindowPolicy() const
```

AST · строки 103–103

```
103 Возвращает _overrideWindowPolicy
```

<a id="sym-772088"></a>

## HdRenderPassState::GetWindowPolicy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 110 · prototype

```
HD_API CameraUtilConformWindowPolicy HdRenderPassState::GetWindowPolicy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772089"></a>

## HdRenderPassState::GetWorldToViewMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 117 · prototype

```
HD_API GfMatrix4d HdRenderPassState::GetWorldToViewMatrix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772090"></a>

## HdRenderPassState::GetProjectionMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 122 · prototype

```
HD_API GfMatrix4d HdRenderPassState::GetProjectionMatrix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772091"></a>

## HdRenderPassState::GetViewport

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 127 · function

```
GfVec4f const & HdRenderPassState::GetViewport() const
```

Границы Ctags · строки 127–127

```
127 Возвращает _viewport
```

<a id="sym-772092"></a>

## HdRenderPassState::GetImageToWorldMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 134 · prototype

```
HD_API GfMatrix4d HdRenderPassState::GetImageToWorldMatrix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772093"></a>

## HdRenderPassState::GetClipPlanes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 139 · prototype

```
HD_API ClipPlanesVector const & HdRenderPassState::GetClipPlanes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772094"></a>

## HdRenderPassState::SetOverrideColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 149 · prototype

```
HD_API void HdRenderPassState::SetOverrideColor(GfVec4f const & color)
```

Реализация для этой записи пока не установлена.

<a id="sym-772095"></a>

## HdRenderPassState::GetOverrideColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 150 · function

```
const GfVec4f & HdRenderPassState::GetOverrideColor() const
```

Границы Ctags · строки 150–150

```
150 Возвращает _overrideColor
```

<a id="sym-772096"></a>

## HdRenderPassState::SetWireframeColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 156 · prototype

```
HD_API void HdRenderPassState::SetWireframeColor(GfVec4f const & color)
```

Реализация для этой записи пока не установлена.

<a id="sym-772097"></a>

## HdRenderPassState::GetWireframeColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 157 · function

```
const GfVec4f & HdRenderPassState::GetWireframeColor() const
```

Границы Ctags · строки 157–157

```
157 Возвращает _wireframeColor
```

<a id="sym-772098"></a>

## HdRenderPassState::SetMaskColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 161 · prototype

```
HD_API void HdRenderPassState::SetMaskColor(GfVec4f const & color)
```

Реализация для этой записи пока не установлена.

<a id="sym-772099"></a>

## HdRenderPassState::GetMaskColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 162 · function

```
const GfVec4f & HdRenderPassState::GetMaskColor() const
```

Границы Ctags · строки 162–162

```
162 Возвращает _maskColor
```

<a id="sym-772100"></a>

## HdRenderPassState::SetIndicatorColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 166 · prototype

```
HD_API void HdRenderPassState::SetIndicatorColor(GfVec4f const & color)
```

Реализация для этой записи пока не установлена.

<a id="sym-772101"></a>

## HdRenderPassState::GetIndicatorColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 167 · function

```
const GfVec4f & HdRenderPassState::GetIndicatorColor() const
```

Границы Ctags · строки 167–167

```
167 Возвращает _indicatorColor
```

<a id="sym-772102"></a>

## HdRenderPassState::SetPointColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 173 · prototype

```
HD_API void HdRenderPassState::SetPointColor(GfVec4f const & color)
```

Реализация для этой записи пока не установлена.

<a id="sym-772103"></a>

## HdRenderPassState::GetPointColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 174 · function

```
const GfVec4f & HdRenderPassState::GetPointColor() const
```

Границы Ctags · строки 174–174

```
174 Возвращает _pointColor
```

<a id="sym-772104"></a>

## HdRenderPassState::SetPointSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 178 · prototype

```
HD_API void HdRenderPassState::SetPointSize(float size)
```

Реализация для этой записи пока не установлена.

<a id="sym-772105"></a>

## HdRenderPassState::GetPointSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 179 · function

```
float HdRenderPassState::GetPointSize() const
```

AST · строки 179–179

```
179 Возвращает _pointSize
```

<a id="sym-772106"></a>

## HdRenderPassState::SetPointSelectedSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 183 · prototype

```
HD_API void HdRenderPassState::SetPointSelectedSize(float size)
```

Реализация для этой записи пока не установлена.

<a id="sym-772107"></a>

## HdRenderPassState::GetPointSelectedSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 184 · function

```
float HdRenderPassState::GetPointSelectedSize() const
```

AST · строки 184–184

```
184 Возвращает _pointSelectedSize
```

<a id="sym-772108"></a>

## HdRenderPassState::SetLightingEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 188 · prototype

```
HD_API void HdRenderPassState::SetLightingEnabled(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-772109"></a>

## HdRenderPassState::GetLightingEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 189 · function

```
bool HdRenderPassState::GetLightingEnabled() const
```

AST · строки 189–189

```
189 Возвращает _lightingEnabled
```

<a id="sym-772110"></a>

## HdRenderPassState::SetClippingEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 192 · prototype

```
HD_API void HdRenderPassState::SetClippingEnabled(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-772111"></a>

## HdRenderPassState::GetClippingEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 193 · function

```
bool HdRenderPassState::GetClippingEnabled() const
```

AST · строки 193–193

```
193 Возвращает _clippingEnabled
```

<a id="sym-772112"></a>

## HdRenderPassState::SetEnableExposureCompensation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 196 · prototype

```
HD_API void HdRenderPassState::SetEnableExposureCompensation(bool enableExposureCompensation)
```

Реализация для этой записи пока не установлена.

<a id="sym-772113"></a>

## HdRenderPassState::GetEnableExposureCompensation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 197 · function

```
bool HdRenderPassState::GetEnableExposureCompensation() const
```

AST · строки 197–197

```
197 Возвращает _enableExposureCompensation
```

<a id="sym-772114"></a>

## HdRenderPassState::SetAovBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 205 · prototype

```
HD_API void HdRenderPassState::SetAovBindings(HdRenderPassAovBindingVector const & aovBindings)
```

Реализация для этой записи пока не установлена.

<a id="sym-772115"></a>

## HdRenderPassState::GetAovBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 207 · prototype

```
HD_API HdRenderPassAovBindingVector const & HdRenderPassState::GetAovBindings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772116"></a>

## HdRenderPassState::SetAovInputBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 211 · prototype

```
HD_API void HdRenderPassState::SetAovInputBindings(HdRenderPassAovBindingVector const & aovBindings)
```

Реализация для этой записи пока не установлена.

<a id="sym-772117"></a>

## HdRenderPassState::GetAovInputBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 213 · prototype

```
HD_API HdRenderPassAovBindingVector const & HdRenderPassState::GetAovInputBindings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772118"></a>

## HdRenderPassState::SetUseAovMultiSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 218 · prototype

```
HD_API void HdRenderPassState::SetUseAovMultiSample(bool state)
```

Реализация для этой записи пока не установлена.

<a id="sym-772119"></a>

## HdRenderPassState::GetUseAovMultiSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 220 · prototype

```
HD_API bool HdRenderPassState::GetUseAovMultiSample() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772120"></a>

## HdRenderPassState::SetCullStyle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 223 · prototype

```
HD_API void HdRenderPassState::SetCullStyle(HdCullStyle cullStyle)
```

Реализация для этой записи пока не установлена.

<a id="sym-772121"></a>

## HdRenderPassState::GetCullStyle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 225 · function

```
HD_API HdCullStyle HdRenderPassState::GetCullStyle() const
```

AST · строки 225–225

```
225 Возвращает _cullStyle
```

<a id="sym-772122"></a>

## HdRenderPassState::SetAlphaThreshold

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 228 · prototype

```
HD_API void HdRenderPassState::SetAlphaThreshold(float alphaThreshold)
```

Реализация для этой записи пока не установлена.

<a id="sym-772123"></a>

## HdRenderPassState::GetAlphaThreshold

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 229 · function

```
float HdRenderPassState::GetAlphaThreshold() const
```

AST · строки 229–229

```
229 Возвращает _alphaThreshold
```

<a id="sym-772124"></a>

## HdRenderPassState::SetTessLevel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 232 · prototype

```
HD_API void HdRenderPassState::SetTessLevel(float level)
```

Реализация для этой записи пока не установлена.

<a id="sym-772125"></a>

## HdRenderPassState::GetTessLevel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 233 · function

```
float HdRenderPassState::GetTessLevel() const
```

AST · строки 233–233

```
233 Возвращает _tessLevel
```

<a id="sym-772126"></a>

## HdRenderPassState::SetDrawingRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 236 · prototype

```
HD_API void HdRenderPassState::SetDrawingRange(GfVec2f const & drawRange)
```

Реализация для этой записи пока не установлена.

<a id="sym-772127"></a>

## HdRenderPassState::GetDrawingRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 237 · function

```
GfVec2f HdRenderPassState::GetDrawingRange() const
```

AST · строки 237–237

```
237 Возвращает _drawRange
```

<a id="sym-772128"></a>

## HdRenderPassState::GetDrawingRangeNDC

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 239 · prototype

```
HD_API GfVec2f HdRenderPassState::GetDrawingRangeNDC() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772129"></a>

## HdRenderPassState::SetDepthBiasUseDefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 242 · prototype

```
HD_API void HdRenderPassState::SetDepthBiasUseDefault(bool useDefault)
```

Реализация для этой записи пока не установлена.

<a id="sym-772130"></a>

## HdRenderPassState::GetDepthBiasUseDefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 243 · function

```
bool HdRenderPassState::GetDepthBiasUseDefault() const
```

AST · строки 243–243

```
243 Возвращает _depthBiasUseDefault
```

<a id="sym-772131"></a>

## HdRenderPassState::SetDepthBiasEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 246 · prototype

```
HD_API void HdRenderPassState::SetDepthBiasEnabled(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-772132"></a>

## HdRenderPassState::GetDepthBiasEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 247 · function

```
bool HdRenderPassState::GetDepthBiasEnabled() const
```

AST · строки 247–247

```
247 Возвращает _depthBiasEnabled
```

<a id="sym-772133"></a>

## HdRenderPassState::SetDepthBias

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 250 · prototype

```
HD_API void HdRenderPassState::SetDepthBias(float constantFactor,float slopeFactor)
```

Реализация для этой записи пока не установлена.

<a id="sym-772134"></a>

## HdRenderPassState::SetDepthFunc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 253 · prototype

```
HD_API void HdRenderPassState::SetDepthFunc(HdCompareFunction depthFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-772135"></a>

## HdRenderPassState::GetDepthFunc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 254 · function

```
HdCompareFunction HdRenderPassState::GetDepthFunc() const
```

AST · строки 254–254

```
254 Возвращает _depthFunc
```

<a id="sym-772136"></a>

## HdRenderPassState::SetEnableDepthMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 257 · prototype

```
HD_API void HdRenderPassState::SetEnableDepthMask(bool state)
```

Реализация для этой записи пока не установлена.

<a id="sym-772137"></a>

## HdRenderPassState::GetEnableDepthMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 259 · prototype

```
HD_API bool HdRenderPassState::GetEnableDepthMask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772138"></a>

## HdRenderPassState::SetEnableDepthTest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 262 · prototype

```
HD_API void HdRenderPassState::SetEnableDepthTest(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-772139"></a>

## HdRenderPassState::GetEnableDepthTest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 264 · prototype

```
HD_API bool HdRenderPassState::GetEnableDepthTest() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772140"></a>

## HdRenderPassState::SetEnableDepthClamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 267 · prototype

```
HD_API void HdRenderPassState::SetEnableDepthClamp(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-772141"></a>

## HdRenderPassState::GetEnableDepthClamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 269 · prototype

```
HD_API bool HdRenderPassState::GetEnableDepthClamp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772142"></a>

## HdRenderPassState::SetDepthRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 272 · prototype

```
HD_API void HdRenderPassState::SetDepthRange(GfVec2f const & depthRange)
```

Реализация для этой записи пока не установлена.

<a id="sym-772143"></a>

## HdRenderPassState::GetDepthRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 274 · prototype

```
HD_API const GfVec2f & HdRenderPassState::GetDepthRange() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772144"></a>

## HdRenderPassState::SetStencil

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 277 · prototype

```
HD_API void HdRenderPassState::SetStencil(HdCompareFunction func,int ref,int mask,HdStencilOp fail,HdStencilOp zfail,HdStencilOp zpass)
```

Реализация для этой записи пока не установлена.

<a id="sym-772145"></a>

## HdRenderPassState::GetStencilFunc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 279 · function

```
HdCompareFunction HdRenderPassState::GetStencilFunc() const
```

AST · строки 279–279

```
279 Возвращает _stencilFunc
```

<a id="sym-772146"></a>

## HdRenderPassState::GetStencilRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 280 · function

```
int HdRenderPassState::GetStencilRef() const
```

AST · строки 280–280

```
280 Возвращает _stencilRef
```

<a id="sym-772147"></a>

## HdRenderPassState::GetStencilMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 281 · function

```
int HdRenderPassState::GetStencilMask() const
```

AST · строки 281–281

```
281 Возвращает _stencilMask
```

<a id="sym-772148"></a>

## HdRenderPassState::GetStencilFailOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 282 · function

```
HdStencilOp HdRenderPassState::GetStencilFailOp() const
```

AST · строки 282–282

```
282 Возвращает _stencilFailOp
```

<a id="sym-772149"></a>

## HdRenderPassState::GetStencilDepthFailOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 283 · function

```
HdStencilOp HdRenderPassState::GetStencilDepthFailOp() const
```

AST · строки 283–283

```
283 Возвращает _stencilZFailOp
```

<a id="sym-772150"></a>

## HdRenderPassState::GetStencilDepthPassOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 284 · function

```
HdStencilOp HdRenderPassState::GetStencilDepthPassOp() const
```

AST · строки 284–284

```
284 Возвращает _stencilZPassOp
```

<a id="sym-772151"></a>

## HdRenderPassState::SetStencilEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 286 · prototype

```
HD_API void HdRenderPassState::SetStencilEnabled(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-772152"></a>

## HdRenderPassState::GetStencilEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 288 · prototype

```
HD_API bool HdRenderPassState::GetStencilEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772153"></a>

## HdRenderPassState::SetLineWidth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 291 · prototype

```
HD_API void HdRenderPassState::SetLineWidth(float width)
```

Реализация для этой записи пока не установлена.

<a id="sym-772154"></a>

## HdRenderPassState::GetLineWidth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 292 · function

```
float HdRenderPassState::GetLineWidth() const
```

AST · строки 292–292

```
292 Возвращает _lineWidth
```

<a id="sym-772155"></a>

## HdRenderPassState::SetBlend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 295 · prototype

```
HD_API void HdRenderPassState::SetBlend(HdBlendOp colorOp,HdBlendFactor colorSrcFactor,HdBlendFactor colorDstFactor,HdBlendOp alphaOp,HdBlendFactor alphaSrcFactor,HdBlendFactor alphaDstFactor)
```

Реализация для этой записи пока не установлена.

<a id="sym-772156"></a>

## HdRenderPassState::GetBlendColorOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 301 · function

```
HdBlendOp HdRenderPassState::GetBlendColorOp()
```

AST · строки 301–301

```
301 Возвращает _blendColorOp
```

<a id="sym-772157"></a>

## HdRenderPassState::GetBlendColorSrcFactor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 302 · function

```
HdBlendFactor HdRenderPassState::GetBlendColorSrcFactor()
```

AST · строки 302–302

```
302 Возвращает _blendColorSrcFactor
```

<a id="sym-772158"></a>

## HdRenderPassState::GetBlendColorDstFactor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 303 · function

```
HdBlendFactor HdRenderPassState::GetBlendColorDstFactor()
```

AST · строки 303–303

```
303 Возвращает _blendColorDstFactor
```

<a id="sym-772159"></a>

## HdRenderPassState::GetBlendAlphaOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 304 · function

```
HdBlendOp HdRenderPassState::GetBlendAlphaOp()
```

AST · строки 304–304

```
304 Возвращает _blendAlphaOp
```

<a id="sym-772160"></a>

## HdRenderPassState::GetBlendAlphaSrcFactor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 305 · function

```
HdBlendFactor HdRenderPassState::GetBlendAlphaSrcFactor()
```

AST · строки 305–305

```
305 Возвращает _blendAlphaSrcFactor
```

<a id="sym-772161"></a>

## HdRenderPassState::GetBlendAlphaDstFactor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 306 · function

```
HdBlendFactor HdRenderPassState::GetBlendAlphaDstFactor()
```

AST · строки 306–306

```
306 Возвращает _blendAlphaDstFactor
```

<a id="sym-772162"></a>

## HdRenderPassState::SetBlendConstantColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 310 · prototype

```
HD_API void HdRenderPassState::SetBlendConstantColor(GfVec4f const & color)
```

Реализация для этой записи пока не установлена.

<a id="sym-772163"></a>

## HdRenderPassState::GetBlendConstantColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 311 · function

```
const GfVec4f & HdRenderPassState::GetBlendConstantColor() const
```

Границы Ctags · строки 311–311

```
311 Возвращает _blendConstantColor
```

<a id="sym-772164"></a>

## HdRenderPassState::SetBlendEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 313 · prototype

```
HD_API void HdRenderPassState::SetBlendEnabled(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-772165"></a>

## HdRenderPassState::SetAlphaToCoverageEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 316 · prototype

```
HD_API void HdRenderPassState::SetAlphaToCoverageEnabled(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-772166"></a>

## HdRenderPassState::GetAlphaToCoverageEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 317 · function

```
bool HdRenderPassState::GetAlphaToCoverageEnabled() const
```

AST · строки 317–317

```
317 Возвращает _alphaToCoverageEnabled
```

<a id="sym-772167"></a>

## HdRenderPassState::SetColorMaskUseDefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 320 · prototype

```
HD_API void HdRenderPassState::SetColorMaskUseDefault(bool useDefault)
```

Реализация для этой записи пока не установлена.

<a id="sym-772168"></a>

## HdRenderPassState::GetColorMaskUseDefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 321 · function

```
bool HdRenderPassState::GetColorMaskUseDefault() const
```

AST · строки 321–321

```
321 Возвращает _colorMaskUseDefault
```

<a id="sym-772169"></a>

## HdRenderPassState::SetConservativeRasterizationEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 324 · prototype

```
HD_API void HdRenderPassState::SetConservativeRasterizationEnabled(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-772170"></a>

## HdRenderPassState::GetConservativeRasterizationEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 325 · function

```
bool HdRenderPassState::GetConservativeRasterizationEnabled() const
```

AST · строки 325–327

```
326 Возвращает _conservativeRasterizationEnabled
```

<a id="sym-772171"></a>

## HdRenderPassState::SetVolumeRenderingConstants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 330 · prototype

```
HD_API void HdRenderPassState::SetVolumeRenderingConstants(float stepSize,float stepSizeLighting)
```

Реализация для этой записи пока не установлена.

<a id="sym-772172"></a>

## HdRenderPassState::SetColorMasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 339 · prototype

```
HD_API void HdRenderPassState::SetColorMasks(std::vector<ColorMask> const & masks)
```

Реализация для этой записи пока не установлена.

<a id="sym-772173"></a>

## HdRenderPassState::GetColorMasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 340 · function

```
std::vector<ColorMask> const & HdRenderPassState::GetColorMasks() const
```

Границы Ctags · строки 340–340

```
340 Возвращает _colorMasks
```

<a id="sym-772174"></a>

## HdRenderPassState::SetMultiSampleEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 343 · prototype

```
HD_API void HdRenderPassState::SetMultiSampleEnabled(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-772175"></a>

## HdRenderPassState::GetMultiSampleEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderPassState.h, строка 344 · function

```
bool HdRenderPassState::GetMultiSampleEnabled() const
```

AST · строки 344–344

```
344 Возвращает _multiSampleEnabled
```

<a id="sym-772176"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 55 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdRenderProductSchemaTokens,HD_API,HD_RENDER_PRODUCT_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-772177"></a>

## HdRenderProductSchema::HdRenderProductSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 69 · function

```
HdRenderProductSchema::HdRenderProductSchema(HdContainerDataSourceHandle container)
```

AST · строки 69–70

```
70 Инициализирует — : HdSchema(container)
70 Пустое тело функции.
```

<a id="sym-772178"></a>

## HdRenderProductSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 78 · prototype

```
HD_API HdRenderProductSchema HdRenderProductSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-772179"></a>

## HdRenderProductSchema::GetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 90 · prototype

```
HD_API HdPathDataSourceHandle HdRenderProductSchema::GetPath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772180"></a>

## HdRenderProductSchema::GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 93 · prototype

```
HD_API HdTokenDataSourceHandle HdRenderProductSchema::GetType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772181"></a>

## HdRenderProductSchema::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 96 · prototype

```
HD_API HdTokenDataSourceHandle HdRenderProductSchema::GetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772182"></a>

## HdRenderProductSchema::GetResolution

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 99 · prototype

```
HD_API HdVec2iDataSourceHandle HdRenderProductSchema::GetResolution() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772183"></a>

## HdRenderProductSchema::GetRenderVars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 102 · prototype

```
HD_API HdRenderVarVectorSchema HdRenderProductSchema::GetRenderVars() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772184"></a>

## HdRenderProductSchema::GetCameraPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 105 · prototype

```
HD_API HdPathDataSourceHandle HdRenderProductSchema::GetCameraPrim() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772185"></a>

## HdRenderProductSchema::GetPixelAspectRatio

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 108 · prototype

```
HD_API HdFloatDataSourceHandle HdRenderProductSchema::GetPixelAspectRatio() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772186"></a>

## HdRenderProductSchema::GetAspectRatioConformPolicy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 111 · prototype

```
HD_API HdTokenDataSourceHandle HdRenderProductSchema::GetAspectRatioConformPolicy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772187"></a>

## HdRenderProductSchema::GetApertureSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 114 · prototype

```
HD_API HdVec2fDataSourceHandle HdRenderProductSchema::GetApertureSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772188"></a>

## HdRenderProductSchema::GetDataWindowNDC

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 117 · prototype

```
HD_API HdVec4fDataSourceHandle HdRenderProductSchema::GetDataWindowNDC() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772189"></a>

## HdRenderProductSchema::GetDisableMotionBlur

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 120 · prototype

```
HD_API HdBoolDataSourceHandle HdRenderProductSchema::GetDisableMotionBlur() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772190"></a>

## HdRenderProductSchema::GetDisableDepthOfField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 123 · prototype

```
HD_API HdBoolDataSourceHandle HdRenderProductSchema::GetDisableDepthOfField() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772191"></a>

## HdRenderProductSchema::GetNamespacedSettings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 126 · prototype

```
HD_API HdContainerDataSourceHandle HdRenderProductSchema::GetNamespacedSettings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772192"></a>

## HdRenderProductSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 136 · prototype

```
HD_API const TfToken & HdRenderProductSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-772193"></a>

## HdRenderProductSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 141 · prototype

```
HD_API const HdDataSourceLocator & HdRenderProductSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772194"></a>

## HdRenderProductSchema::GetResolutionLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 156 · prototype

```
HD_API const HdDataSourceLocator & HdRenderProductSchema::GetResolutionLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772195"></a>

## HdRenderProductSchema::GetRenderVarsLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 160 · prototype

```
HD_API const HdDataSourceLocator & HdRenderProductSchema::GetRenderVarsLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772196"></a>

## HdRenderProductSchema::GetNamespacedSettingsLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 164 · prototype

```
HD_API const HdDataSourceLocator & HdRenderProductSchema::GetNamespacedSettingsLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772197"></a>

## HdRenderProductSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 179 · prototype

```
HD_API HdContainerDataSourceHandle HdRenderProductSchema::BuildRetained(const HdPathDataSourceHandle & path,const HdTokenDataSourceHandle & type,const HdTokenDataSourceHandle & name,const HdVec2iDataSourceHandle & resolution,const HdVectorDataSourceHandle & renderVars,const HdPathDataSourceHandle & cameraPrim,const HdFloatDataSourceHandle & pixelAspectRatio,const HdTokenDataSourceHandle & aspectRatioConformPolicy,const HdVec2fDataSourceHandle & apertureSize,const HdVec4fDataSourceHandle & dataWindowNDC,const HdBoolDataSourceHandle & disableMotionBlur,const HdBoolDataSourceHandle & disableDepthOfField,const HdContainerDataSourceHandle & namespacedSettings)
```

Реализация для этой записи пока не установлена.

<a id="sym-772198"></a>

## HdRenderProductSchema::Builder::SetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 205 · prototype

```
HD_API Builder & HdRenderProductSchema::Builder::SetPath(const HdPathDataSourceHandle & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-772199"></a>

## HdRenderProductSchema::Builder::SetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 208 · prototype

```
HD_API Builder & HdRenderProductSchema::Builder::SetType(const HdTokenDataSourceHandle & type)
```

Реализация для этой записи пока не установлена.

<a id="sym-772200"></a>

## HdRenderProductSchema::Builder::SetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 211 · prototype

```
HD_API Builder & HdRenderProductSchema::Builder::SetName(const HdTokenDataSourceHandle & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-772201"></a>

## HdRenderProductSchema::Builder::SetResolution

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 214 · prototype

```
HD_API Builder & HdRenderProductSchema::Builder::SetResolution(const HdVec2iDataSourceHandle & resolution)
```

Реализация для этой записи пока не установлена.

<a id="sym-772202"></a>

## HdRenderProductSchema::Builder::SetRenderVars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 217 · prototype

```
HD_API Builder & HdRenderProductSchema::Builder::SetRenderVars(const HdVectorDataSourceHandle & renderVars)
```

Реализация для этой записи пока не установлена.

<a id="sym-772203"></a>

## HdRenderProductSchema::Builder::SetCameraPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 220 · prototype

```
HD_API Builder & HdRenderProductSchema::Builder::SetCameraPrim(const HdPathDataSourceHandle & cameraPrim)
```

Реализация для этой записи пока не установлена.

<a id="sym-772204"></a>

## HdRenderProductSchema::Builder::SetPixelAspectRatio

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 223 · prototype

```
HD_API Builder & HdRenderProductSchema::Builder::SetPixelAspectRatio(const HdFloatDataSourceHandle & pixelAspectRatio)
```

Реализация для этой записи пока не установлена.

<a id="sym-772205"></a>

## HdRenderProductSchema::Builder::SetAspectRatioConformPolicy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 226 · prototype

```
HD_API Builder & HdRenderProductSchema::Builder::SetAspectRatioConformPolicy(const HdTokenDataSourceHandle & aspectRatioConformPolicy)
```

Реализация для этой записи пока не установлена.

<a id="sym-772206"></a>

## HdRenderProductSchema::Builder::SetApertureSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 229 · prototype

```
HD_API Builder & HdRenderProductSchema::Builder::SetApertureSize(const HdVec2fDataSourceHandle & apertureSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-772207"></a>

## HdRenderProductSchema::Builder::SetDataWindowNDC

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 232 · prototype

```
HD_API Builder & HdRenderProductSchema::Builder::SetDataWindowNDC(const HdVec4fDataSourceHandle & dataWindowNDC)
```

Реализация для этой записи пока не установлена.

<a id="sym-772208"></a>

## HdRenderProductSchema::Builder::SetDisableMotionBlur

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 235 · prototype

```
HD_API Builder & HdRenderProductSchema::Builder::SetDisableMotionBlur(const HdBoolDataSourceHandle & disableMotionBlur)
```

Реализация для этой записи пока не установлена.

<a id="sym-772209"></a>

## HdRenderProductSchema::Builder::SetDisableDepthOfField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 238 · prototype

```
HD_API Builder & HdRenderProductSchema::Builder::SetDisableDepthOfField(const HdBoolDataSourceHandle & disableDepthOfField)
```

Реализация для этой записи пока не установлена.

<a id="sym-772210"></a>

## HdRenderProductSchema::Builder::SetNamespacedSettings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 241 · prototype

```
HD_API Builder & HdRenderProductSchema::Builder::SetNamespacedSettings(const HdContainerDataSourceHandle & namespacedSettings)
```

Реализация для этой записи пока не установлена.

<a id="sym-772211"></a>

## HdRenderProductSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderProductSchema.h, строка 246 · prototype

```
HD_API HdContainerDataSourceHandle HdRenderProductSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-772212"></a>

## HdRenderSettings::~HdRenderSettings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettings.h, строка 129 · prototype

```
HD_API HdRenderSettings::~HdRenderSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-772213"></a>

## HdRenderSettings::IsActive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettings.h, строка 135 · prototype

```
HD_API bool HdRenderSettings::IsActive() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772214"></a>

## HdRenderSettings::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettings.h, строка 138 · prototype

```
HD_API bool HdRenderSettings::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772215"></a>

## HdRenderSettings::GetNamespacedSettings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettings.h, строка 141 · prototype

```
HD_API const NamespacedSettings & HdRenderSettings::GetNamespacedSettings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772216"></a>

## HdRenderSettings::GetRenderProducts

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettings.h, строка 144 · prototype

```
HD_API const RenderProducts & HdRenderSettings::GetRenderProducts() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772217"></a>

## HdRenderSettings::GetIncludedPurposes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettings.h, строка 147 · prototype

```
HD_API const VtArray<TfToken> & HdRenderSettings::GetIncludedPurposes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772218"></a>

## HdRenderSettings::GetMaterialBindingPurposes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettings.h, строка 150 · prototype

```
HD_API const VtArray<TfToken> & HdRenderSettings::GetMaterialBindingPurposes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772219"></a>

## HdRenderSettings::GetRenderingColorSpace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettings.h, строка 153 · prototype

```
HD_API const TfToken & HdRenderSettings::GetRenderingColorSpace() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772220"></a>

## HdRenderSettings::GetShutterInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettings.h, строка 157 · prototype

```
HD_API const VtValue & HdRenderSettings::GetShutterInterval() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772221"></a>

## HdRenderSettings::GetAndResetHasDirtyProducts

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettings.h, строка 167 · prototype

```
HD_API bool HdRenderSettings::GetAndResetHasDirtyProducts()
```

Реализация для этой записи пока не установлена.

<a id="sym-772222"></a>

## HdRenderSettings::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettings.h, строка 174 · prototype

```
HD_API void HdRenderSettings::Sync(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-772223"></a>

## HdRenderSettings::GetInitialDirtyBitsMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettings.h, строка 180 · prototype

```
HD_API HdDirtyBits HdRenderSettings::GetInitialDirtyBitsMask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772224"></a>

## HdRenderSettings::HdRenderSettings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettings.h, строка 184 · prototype

```
HD_API HdRenderSettings::HdRenderSettings(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772225"></a>

## HdRenderSettings::_Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettings.h, строка 192 · prototype

```
void HdRenderSettings::_Sync(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,const HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-772226"></a>

## HdRenderSettings::HdRenderSettings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettings.h, строка 199 · prototype

```
HdRenderSettings::HdRenderSettings()
```

Явное объявление · строки 199–199

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-772227"></a>

## HdRenderSettings::HdRenderSettings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettings.h, строка 200 · prototype

```
HdRenderSettings::HdRenderSettings(const HdRenderSettings &)
```

Явное объявление · строки 200–200

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-772228"></a>

## HdRenderSettings::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettings.h, строка 201 · prototype

```
HdRenderSettings & HdRenderSettings::operator =(const HdRenderSettings &)
```

Явное объявление · строки 201–201

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-772229"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettings.h, строка 215 · prototype

```
HD_API size_t hash_value(HdRenderSettings::RenderProduct const & rp)
```

Реализация для этой записи пока не установлена.

<a id="sym-772230"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettings.h, строка 218 · prototype

```
HD_API std::ostream & operator <<(std::ostream & out,const HdRenderSettings::RenderProduct &)
```

Реализация для этой записи пока не установлена.

<a id="sym-772231"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettings.h, строка 222 · prototype

```
HD_API bool operator ==(const HdRenderSettings::RenderProduct & lhs,const HdRenderSettings::RenderProduct & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-772232"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettings.h, строка 225 · prototype

```
HD_API bool operator !=(const HdRenderSettings::RenderProduct & lhs,const HdRenderSettings::RenderProduct & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-772233"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettings.h, строка 228 · prototype

```
HD_API std::ostream & operator <<(std::ostream & out,const HdRenderSettings::RenderProduct::RenderVar &)
```

Реализация для этой записи пока не установлена.

<a id="sym-772234"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettings.h, строка 232 · prototype

```
HD_API bool operator ==(const HdRenderSettings::RenderProduct::RenderVar & lhs,const HdRenderSettings::RenderProduct::RenderVar & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-772235"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettings.h, строка 235 · prototype

```
HD_API bool operator !=(const HdRenderSettings::RenderProduct::RenderVar & lhs,const HdRenderSettings::RenderProduct::RenderVar & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-772236"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 49 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdRenderSettingsSchemaTokens,HD_API,HD_RENDER_SETTINGS_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-772237"></a>

## HdRenderSettingsSchema::HdRenderSettingsSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 63 · function

```
HdRenderSettingsSchema::HdRenderSettingsSchema(HdContainerDataSourceHandle container)
```

AST · строки 63–64

```
64 Инициализирует — : HdSchema(container)
64 Пустое тело функции.
```

<a id="sym-772238"></a>

## HdRenderSettingsSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 72 · prototype

```
HD_API HdRenderSettingsSchema HdRenderSettingsSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-772239"></a>

## HdRenderSettingsSchema::GetFrameLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 82 · prototype

```
HD_API const HdDataSourceLocator & HdRenderSettingsSchema::GetFrameLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772240"></a>

## HdRenderSettingsSchema::GetNamespacedSettings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 90 · prototype

```
HD_API HdSampledDataSourceContainerSchema HdRenderSettingsSchema::GetNamespacedSettings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772241"></a>

## HdRenderSettingsSchema::GetActive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 93 · prototype

```
HD_API HdBoolDataSourceHandle HdRenderSettingsSchema::GetActive() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772242"></a>

## HdRenderSettingsSchema::GetRenderProducts

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 96 · prototype

```
HD_API HdRenderProductVectorSchema HdRenderSettingsSchema::GetRenderProducts() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772243"></a>

## HdRenderSettingsSchema::GetIncludedPurposes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 99 · prototype

```
HD_API HdTokenArrayDataSourceHandle HdRenderSettingsSchema::GetIncludedPurposes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772244"></a>

## HdRenderSettingsSchema::GetMaterialBindingPurposes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 102 · prototype

```
HD_API HdTokenArrayDataSourceHandle HdRenderSettingsSchema::GetMaterialBindingPurposes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772245"></a>

## HdRenderSettingsSchema::GetRenderingColorSpace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 105 · prototype

```
HD_API HdTokenDataSourceHandle HdRenderSettingsSchema::GetRenderingColorSpace() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772246"></a>

## HdRenderSettingsSchema::GetShutterInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 115 · prototype

```
HD_API HdVec2dDataSourceHandle HdRenderSettingsSchema::GetShutterInterval() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772247"></a>

## HdRenderSettingsSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 125 · prototype

```
HD_API const TfToken & HdRenderSettingsSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-772248"></a>

## HdRenderSettingsSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 130 · prototype

```
HD_API const HdDataSourceLocator & HdRenderSettingsSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772249"></a>

## HdRenderSettingsSchema::GetNamespacedSettingsLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 145 · prototype

```
HD_API const HdDataSourceLocator & HdRenderSettingsSchema::GetNamespacedSettingsLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772250"></a>

## HdRenderSettingsSchema::GetActiveLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 149 · prototype

```
HD_API const HdDataSourceLocator & HdRenderSettingsSchema::GetActiveLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772251"></a>

## HdRenderSettingsSchema::GetRenderProductsLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 153 · prototype

```
HD_API const HdDataSourceLocator & HdRenderSettingsSchema::GetRenderProductsLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772252"></a>

## HdRenderSettingsSchema::GetIncludedPurposesLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 157 · prototype

```
HD_API const HdDataSourceLocator & HdRenderSettingsSchema::GetIncludedPurposesLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772253"></a>

## HdRenderSettingsSchema::GetMaterialBindingPurposesLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 161 · prototype

```
HD_API const HdDataSourceLocator & HdRenderSettingsSchema::GetMaterialBindingPurposesLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772254"></a>

## HdRenderSettingsSchema::GetRenderingColorSpaceLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 165 · prototype

```
HD_API const HdDataSourceLocator & HdRenderSettingsSchema::GetRenderingColorSpaceLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772255"></a>

## HdRenderSettingsSchema::GetShutterIntervalLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 169 · prototype

```
HD_API const HdDataSourceLocator & HdRenderSettingsSchema::GetShutterIntervalLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772256"></a>

## HdRenderSettingsSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 184 · prototype

```
HD_API HdContainerDataSourceHandle HdRenderSettingsSchema::BuildRetained(const HdContainerDataSourceHandle & namespacedSettings,const HdBoolDataSourceHandle & active,const HdVectorDataSourceHandle & renderProducts,const HdTokenArrayDataSourceHandle & includedPurposes,const HdTokenArrayDataSourceHandle & materialBindingPurposes,const HdTokenDataSourceHandle & renderingColorSpace,const HdVec2dDataSourceHandle & shutterInterval)
```

Реализация для этой записи пока не установлена.

<a id="sym-772257"></a>

## HdRenderSettingsSchema::Builder::SetNamespacedSettings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 204 · prototype

```
HD_API Builder & HdRenderSettingsSchema::Builder::SetNamespacedSettings(const HdContainerDataSourceHandle & namespacedSettings)
```

Реализация для этой записи пока не установлена.

<a id="sym-772258"></a>

## HdRenderSettingsSchema::Builder::SetActive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 207 · prototype

```
HD_API Builder & HdRenderSettingsSchema::Builder::SetActive(const HdBoolDataSourceHandle & active)
```

Реализация для этой записи пока не установлена.

<a id="sym-772259"></a>

## HdRenderSettingsSchema::Builder::SetRenderProducts

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 210 · prototype

```
HD_API Builder & HdRenderSettingsSchema::Builder::SetRenderProducts(const HdVectorDataSourceHandle & renderProducts)
```

Реализация для этой записи пока не установлена.

<a id="sym-772260"></a>

## HdRenderSettingsSchema::Builder::SetIncludedPurposes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 213 · prototype

```
HD_API Builder & HdRenderSettingsSchema::Builder::SetIncludedPurposes(const HdTokenArrayDataSourceHandle & includedPurposes)
```

Реализация для этой записи пока не установлена.

<a id="sym-772261"></a>

## HdRenderSettingsSchema::Builder::SetMaterialBindingPurposes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 216 · prototype

```
HD_API Builder & HdRenderSettingsSchema::Builder::SetMaterialBindingPurposes(const HdTokenArrayDataSourceHandle & materialBindingPurposes)
```

Реализация для этой записи пока не установлена.

<a id="sym-772262"></a>

## HdRenderSettingsSchema::Builder::SetRenderingColorSpace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 219 · prototype

```
HD_API Builder & HdRenderSettingsSchema::Builder::SetRenderingColorSpace(const HdTokenDataSourceHandle & renderingColorSpace)
```

Реализация для этой записи пока не установлена.

<a id="sym-772263"></a>

## HdRenderSettingsSchema::Builder::SetShutterInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 222 · prototype

```
HD_API Builder & HdRenderSettingsSchema::Builder::SetShutterInterval(const HdVec2dDataSourceHandle & shutterInterval)
```

Реализация для этой записи пока не установлена.

<a id="sym-772264"></a>

## HdRenderSettingsSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderSettingsSchema.h, строка 227 · prototype

```
HD_API HdContainerDataSourceHandle HdRenderSettingsSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-772265"></a>

## HdRenderThread::HdRenderThread

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderThread.h, строка 133 · prototype

```
HD_API HdRenderThread::HdRenderThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-772266"></a>

## HdRenderThread::~HdRenderThread

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderThread.h, строка 136 · prototype

```
HD_API HdRenderThread::~HdRenderThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-772267"></a>

## HdRenderThread::SetRenderCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderThread.h, строка 148 · prototype

```
HD_API void HdRenderThread::SetRenderCallback(std::function<void ()> renderCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-772268"></a>

## HdRenderThread::SetShutdownCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderThread.h, строка 155 · prototype

```
HD_API void HdRenderThread::SetShutdownCallback(std::function<void ()> shutdownCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-772269"></a>

## HdRenderThread::StartThread

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderThread.h, строка 162 · prototype

```
HD_API void HdRenderThread::StartThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-772270"></a>

## HdRenderThread::StopThread

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderThread.h, строка 170 · prototype

```
HD_API void HdRenderThread::StopThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-772271"></a>

## HdRenderThread::IsThreadRunning

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderThread.h, строка 175 · prototype

```
HD_API bool HdRenderThread::IsThreadRunning()
```

Реализация для этой записи пока не установлена.

<a id="sym-772272"></a>

## HdRenderThread::StartRender

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderThread.h, строка 193 · prototype

```
HD_API void HdRenderThread::StartRender()
```

Реализация для этой записи пока не установлена.

<a id="sym-772273"></a>

## HdRenderThread::StopRender

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderThread.h, строка 199 · prototype

```
HD_API void HdRenderThread::StopRender()
```

Реализация для этой записи пока не установлена.

<a id="sym-772274"></a>

## HdRenderThread::IsRendering

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderThread.h, строка 206 · prototype

```
HD_API bool HdRenderThread::IsRendering()
```

Реализация для этой записи пока не установлена.

<a id="sym-772275"></a>

## HdRenderThread::PauseRender

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderThread.h, строка 211 · prototype

```
HD_API void HdRenderThread::PauseRender()
```

Реализация для этой записи пока не установлена.

<a id="sym-772276"></a>

## HdRenderThread::ResumeRender

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderThread.h, строка 217 · prototype

```
HD_API void HdRenderThread::ResumeRender()
```

Реализация для этой записи пока не установлена.

<a id="sym-772277"></a>

## HdRenderThread::IsStopRequested

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderThread.h, строка 233 · prototype

```
HD_API bool HdRenderThread::IsStopRequested()
```

Реализация для этой записи пока не установлена.

<a id="sym-772278"></a>

## HdRenderThread::IsPauseRequested

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderThread.h, строка 239 · prototype

```
HD_API bool HdRenderThread::IsPauseRequested()
```

Реализация для этой записи пока не установлена.

<a id="sym-772279"></a>

## HdRenderThread::IsPauseDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderThread.h, строка 244 · prototype

```
HD_API bool HdRenderThread::IsPauseDirty()
```

Реализация для этой записи пока не установлена.

<a id="sym-772280"></a>

## HdRenderThread::LockFramebuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderThread.h, строка 260 · prototype

```
HD_API std::unique_lock<std::mutex> HdRenderThread::LockFramebuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-772281"></a>

## HdRenderThread::_RenderLoop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderThread.h, строка 269 · prototype

```
void HdRenderThread::_RenderLoop()
```

Комментарий исходника

```
_RenderLoop implements the render thread's state machine; see
\ref HdRenderThread_StateMachine for details.  It runs in a background
thread and manages synchronization with hydra.  To implement rendering,
it calls out to the render callback provided via SetRenderCallback.
```

<a id="sym-772282"></a>

## HdRenderThread::_DefaultRenderCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderThread.h, строка 281 · prototype

```
void HdRenderThread::_DefaultRenderCallback()
```

Комментарий исходника

```
A placeholder initial value for _renderCallback.
```

<a id="sym-772283"></a>

## HdRenderThread::_DefaultShutdownCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderThread.h, строка 284 · prototype

```
void HdRenderThread::_DefaultShutdownCallback()
```

Комментарий исходника

```
A placeholder initial value for _shutdownCallback.
```

<a id="sym-772284"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderVarSchema.h, строка 43 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdRenderVarSchemaTokens,HD_API,HD_RENDER_VAR_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-772285"></a>

## HdRenderVarSchema::HdRenderVarSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderVarSchema.h, строка 57 · function

```
HdRenderVarSchema::HdRenderVarSchema(HdContainerDataSourceHandle container)
```

AST · строки 57–58

```
58 Инициализирует — : HdSchema(container)
58 Пустое тело функции.
```

<a id="sym-772286"></a>

## HdRenderVarSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderVarSchema.h, строка 66 · prototype

```
HD_API HdRenderVarSchema HdRenderVarSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-772287"></a>

## HdRenderVarSchema::GetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderVarSchema.h, строка 78 · prototype

```
HD_API HdPathDataSourceHandle HdRenderVarSchema::GetPath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772288"></a>

## HdRenderVarSchema::GetDataType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderVarSchema.h, строка 81 · prototype

```
HD_API HdTokenDataSourceHandle HdRenderVarSchema::GetDataType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772289"></a>

## HdRenderVarSchema::GetSourceName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderVarSchema.h, строка 84 · prototype

```
HD_API HdTokenDataSourceHandle HdRenderVarSchema::GetSourceName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772290"></a>

## HdRenderVarSchema::GetSourceType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderVarSchema.h, строка 87 · prototype

```
HD_API HdTokenDataSourceHandle HdRenderVarSchema::GetSourceType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772291"></a>

## HdRenderVarSchema::GetNamespacedSettings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderVarSchema.h, строка 90 · prototype

```
HD_API HdContainerDataSourceHandle HdRenderVarSchema::GetNamespacedSettings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772292"></a>

## HdRenderVarSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderVarSchema.h, строка 100 · prototype

```
HD_API const TfToken & HdRenderVarSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-772293"></a>

## HdRenderVarSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderVarSchema.h, строка 105 · prototype

```
HD_API const HdDataSourceLocator & HdRenderVarSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772294"></a>

## HdRenderVarSchema::GetNamespacedSettingsLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderVarSchema.h, строка 120 · prototype

```
HD_API const HdDataSourceLocator & HdRenderVarSchema::GetNamespacedSettingsLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772295"></a>

## HdRenderVarSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderVarSchema.h, строка 135 · prototype

```
HD_API HdContainerDataSourceHandle HdRenderVarSchema::BuildRetained(const HdPathDataSourceHandle & path,const HdTokenDataSourceHandle & dataType,const HdTokenDataSourceHandle & sourceName,const HdTokenDataSourceHandle & sourceType,const HdContainerDataSourceHandle & namespacedSettings)
```

Реализация для этой записи пока не установлена.

<a id="sym-772296"></a>

## HdRenderVarSchema::Builder::SetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderVarSchema.h, строка 153 · prototype

```
HD_API Builder & HdRenderVarSchema::Builder::SetPath(const HdPathDataSourceHandle & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-772297"></a>

## HdRenderVarSchema::Builder::SetDataType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderVarSchema.h, строка 156 · prototype

```
HD_API Builder & HdRenderVarSchema::Builder::SetDataType(const HdTokenDataSourceHandle & dataType)
```

Реализация для этой записи пока не установлена.

<a id="sym-772298"></a>

## HdRenderVarSchema::Builder::SetSourceName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderVarSchema.h, строка 159 · prototype

```
HD_API Builder & HdRenderVarSchema::Builder::SetSourceName(const HdTokenDataSourceHandle & sourceName)
```

Реализация для этой записи пока не установлена.

<a id="sym-772299"></a>

## HdRenderVarSchema::Builder::SetSourceType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderVarSchema.h, строка 162 · prototype

```
HD_API Builder & HdRenderVarSchema::Builder::SetSourceType(const HdTokenDataSourceHandle & sourceType)
```

Реализация для этой записи пока не установлена.

<a id="sym-772300"></a>

## HdRenderVarSchema::Builder::SetNamespacedSettings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderVarSchema.h, строка 165 · prototype

```
HD_API Builder & HdRenderVarSchema::Builder::SetNamespacedSettings(const HdContainerDataSourceHandle & namespacedSettings)
```

Реализация для этой записи пока не установлена.

<a id="sym-772301"></a>

## HdRenderVarSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderVarSchema.h, строка 170 · prototype

```
HD_API HdContainerDataSourceHandle HdRenderVarSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-772302"></a>

## HdRenderer::~HdRenderer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderer.h, строка 32 · prototype

```
HdRenderer::~HdRenderer()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-772303"></a>

## HdRenderer::GetLegacyRenderControl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/renderer.h, строка 35 · prototype

```
HdLegacyRenderControlInterface * HdRenderer::GetLegacyRenderControl()
```

Комментарий исходника

```
Transitory Hydra-1.0-like API.
```

<a id="sym-772304"></a>

## HdRendererCreateArgs::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererCreateArgs.h, строка 27 · function

```
bool HdRendererCreateArgs::operator ==(const HdRendererCreateArgs & other) const
```

AST · строки 27–30

```
29 Возвращает gpuEnabled == other.gpuEnabled && hgi == other.hgi
```

<a id="sym-772305"></a>

## HdRendererCreateArgs::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererCreateArgs.h, строка 32 · function

```
bool HdRendererCreateArgs::operator !=(const HdRendererCreateArgs & other) const
```

AST · строки 32–35

```
34 Возвращает !(*this == other)
```

<a id="sym-772306"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererCreateArgsSchema.h, строка 42 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdRendererCreateArgsSchemaTokens,HD_API,HD_RENDERER_CREATE_ARGS_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-772307"></a>

## HdRendererCreateArgsSchema::HdRendererCreateArgsSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererCreateArgsSchema.h, строка 58 · function

```
HdRendererCreateArgsSchema::HdRendererCreateArgsSchema(HdContainerDataSourceHandle container)
```

AST · строки 58–59

```
59 Инициализирует — : HdSchema(container)
59 Пустое тело функции.
```

<a id="sym-772308"></a>

## HdRendererCreateArgsSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererCreateArgsSchema.h, строка 67 · prototype

```
HD_API HdRendererCreateArgsSchema HdRendererCreateArgsSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-772309"></a>

## HdRendererCreateArgsSchema::GetGpuEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererCreateArgsSchema.h, строка 80 · prototype

```
HD_API HdBoolDataSourceHandle HdRendererCreateArgsSchema::GetGpuEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772310"></a>

## HdRendererCreateArgsSchema::GetDrivers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererCreateArgsSchema.h, строка 84 · prototype

```
HD_API HdSampledDataSourceContainerSchema HdRendererCreateArgsSchema::GetDrivers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772311"></a>

## HdRendererCreateArgsSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererCreateArgsSchema.h, строка 94 · prototype

```
HD_API const TfToken & HdRendererCreateArgsSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-772312"></a>

## HdRendererCreateArgsSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererCreateArgsSchema.h, строка 99 · prototype

```
HD_API const HdDataSourceLocator & HdRendererCreateArgsSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772313"></a>

## HdRendererCreateArgsSchema::GetGpuEnabledLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererCreateArgsSchema.h, строка 114 · prototype

```
HD_API const HdDataSourceLocator & HdRendererCreateArgsSchema::GetGpuEnabledLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772314"></a>

## HdRendererCreateArgsSchema::GetDriversLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererCreateArgsSchema.h, строка 118 · prototype

```
HD_API const HdDataSourceLocator & HdRendererCreateArgsSchema::GetDriversLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772315"></a>

## HdRendererCreateArgsSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererCreateArgsSchema.h, строка 133 · prototype

```
HD_API HdContainerDataSourceHandle HdRendererCreateArgsSchema::BuildRetained(const HdBoolDataSourceHandle & gpuEnabled,const HdContainerDataSourceHandle & drivers)
```

Реализация для этой записи пока не установлена.

<a id="sym-772316"></a>

## HdRendererCreateArgsSchema::Builder::SetGpuEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererCreateArgsSchema.h, строка 148 · prototype

```
HD_API Builder & HdRendererCreateArgsSchema::Builder::SetGpuEnabled(const HdBoolDataSourceHandle & gpuEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-772317"></a>

## HdRendererCreateArgsSchema::Builder::SetDrivers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererCreateArgsSchema.h, строка 151 · prototype

```
HD_API Builder & HdRendererCreateArgsSchema::Builder::SetDrivers(const HdContainerDataSourceHandle & drivers)
```

Реализация для этой записи пока не установлена.

<a id="sym-772318"></a>

## HdRendererCreateArgsSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererCreateArgsSchema.h, строка 156 · prototype

```
HD_API HdContainerDataSourceHandle HdRendererCreateArgsSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-772319"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPlugin.h, строка 21 · prototype

```
TF_DECLARE_REF_PTRS(HdSceneIndexBase)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-772320"></a>

## HdRendererPlugin::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPlugin.h, строка 54 · prototype

```
HD_API bool HdRendererPlugin::IsSupported(HdContainerDataSourceHandle const & rendererCreateArgs,std::string * reasonWhyNot=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-772321"></a>

## HdRendererPlugin::GetSceneIndexInputArgs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPlugin.h, строка 80 · prototype

```
HD_API HdContainerDataSourceHandle HdRendererPlugin::GetSceneIndexInputArgs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772322"></a>

## HdRendererPlugin::CreateRenderer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPlugin.h, строка 96 · prototype

```
HD_API HdPluginRendererUniqueHandle HdRendererPlugin::CreateRenderer(HdSceneIndexBaseRefPtr const & sceneIndex,HdContainerDataSourceHandle const & rendererCreateArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-772323"></a>

## HdRendererPlugin::GetPluginId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPlugin.h, строка 106 · prototype

```
HD_API TfToken HdRendererPlugin::GetPluginId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772324"></a>

## HdRendererPlugin::GetDisplayName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPlugin.h, строка 112 · prototype

```
HD_API std::string HdRendererPlugin::GetDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772325"></a>

## HdRendererPlugin::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPlugin.h, строка 128 · prototype

```
bool HdRendererPlugin::IsSupported(HdRendererCreateArgs const & rendererCreateArgs,std::string * reasonWhyNot=nullptr) const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-772326"></a>

## HdRendererPlugin::CreateDelegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPlugin.h, строка 138 · prototype

```
HD_API HdPluginRenderDelegateUniqueHandle HdRendererPlugin::CreateDelegate(HdRenderSettingsMap const & settingsMap={})
```

Реализация для этой записи пока не установлена.

<a id="sym-772327"></a>

## HdRendererPlugin::CreateRenderDelegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPlugin.h, строка 148 · prototype

```
HdRenderDelegate * HdRendererPlugin::CreateRenderDelegate()
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-772328"></a>

## HdRendererPlugin::CreateRenderDelegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPlugin.h, строка 159 · prototype

```
HD_API HdRenderDelegate * HdRendererPlugin::CreateRenderDelegate(HdRenderSettingsMap const & settingsMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-772329"></a>

## HdRendererPlugin::DeleteRenderDelegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPlugin.h, строка 168 · prototype

```
void HdRendererPlugin::DeleteRenderDelegate(HdRenderDelegate * renderDelegate)
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-772330"></a>

## HdRendererPlugin::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPlugin.h, строка 184 · prototype

```
HD_API bool HdRendererPlugin::IsSupported(bool gpuEnabled=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-772331"></a>

## HdRendererPlugin::HdRendererPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPlugin.h, строка 187 · prototype

```
HdRendererPlugin::HdRendererPlugin()
```

Явное объявление · строки 187–187

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-772332"></a>

## HdRendererPlugin::~HdRendererPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPlugin.h, строка 189 · prototype

```
HD_API HdRendererPlugin::~HdRendererPlugin()
```

Реализация для этой записи пока не установлена.

<a id="sym-772333"></a>

## HdRendererPlugin::_CreateRenderer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPlugin.h, строка 192 · prototype

```
HD_API std::unique_ptr<HdRenderer> HdRendererPlugin::_CreateRenderer(HdSceneIndexBaseRefPtr const & sceneIndex,HdContainerDataSourceHandle const & rendererCreateArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-772334"></a>

## HdRendererPlugin::_CreateRendererFromRenderDelegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPlugin.h, строка 198 · prototype

```
HD_API std::unique_ptr<HdRenderer> HdRendererPlugin::_CreateRendererFromRenderDelegate(HdSceneIndexBaseRefPtr const & sceneIndex,HdContainerDataSourceHandle const & rendererCreateArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-772335"></a>

## HdRendererPlugin::HdRendererPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPlugin.h, строка 204 · prototype

```
HdRendererPlugin::HdRendererPlugin(const HdRendererPlugin &)
```

Явное объявление · строки 204–204

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-772336"></a>

## HdRendererPlugin::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPlugin.h, строка 205 · prototype

```
HdRendererPlugin & HdRendererPlugin::operator =(const HdRendererPlugin &)
```

Явное объявление · строки 205–205

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-772337"></a>

## HdRendererPluginHandle::HdRendererPluginHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPluginHandle.h, строка 33 · function

```
HdRendererPluginHandle::HdRendererPluginHandle()
```

AST · строки 33–33

```
33 Инициализирует — : _plugin(nullptr)
33 Пустое тело функции.
```

<a id="sym-772338"></a>

## HdRendererPluginHandle::HdRendererPluginHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPluginHandle.h, строка 34 · function

```
HdRendererPluginHandle::HdRendererPluginHandle(const std::nullptr_t &)
```

AST · строки 34–34

```
34 Инициализирует — : _plugin(nullptr)
34 Пустое тело функции.
```

<a id="sym-772339"></a>

## HdRendererPluginHandle::HdRendererPluginHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPluginHandle.h, строка 37 · prototype

```
HD_API HdRendererPluginHandle::HdRendererPluginHandle(const HdRendererPluginHandle &)
```

Реализация для этой записи пока не установлена.

<a id="sym-772340"></a>

## HdRendererPluginHandle::HdRendererPluginHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPluginHandle.h, строка 40 · prototype

```
HD_API HdRendererPluginHandle::HdRendererPluginHandle(HdRendererPluginHandle &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-772341"></a>

## HdRendererPluginHandle::~HdRendererPluginHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPluginHandle.h, строка 43 · prototype

```
HD_API HdRendererPluginHandle::~HdRendererPluginHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-772342"></a>

## HdRendererPluginHandle::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPluginHandle.h, строка 46 · prototype

```
HD_API HdRendererPluginHandle & HdRendererPluginHandle::operator =(const HdRendererPluginHandle &)
```

Реализация для этой записи пока не установлена.

<a id="sym-772343"></a>

## HdRendererPluginHandle::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPluginHandle.h, строка 49 · prototype

```
HD_API HdRendererPluginHandle & HdRendererPluginHandle::operator =(HdRendererPluginHandle &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-772344"></a>

## HdRendererPluginHandle::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPluginHandle.h, строка 52 · prototype

```
HD_API HdRendererPluginHandle & HdRendererPluginHandle::operator =(const std::nullptr_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-772345"></a>

## HdRendererPluginHandle::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPluginHandle.h, строка 55 · function

```
HdRendererPlugin * HdRendererPluginHandle::Get() const
```

AST · строки 55–55

```
55 Возвращает _plugin
```

<a id="sym-772346"></a>

## HdRendererPluginHandle::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPluginHandle.h, строка 57 · function

```
HdRendererPlugin * HdRendererPluginHandle::operator ->() const
```

AST · строки 57–57

```
57 Возвращает _plugin
```

<a id="sym-772347"></a>

## HdRendererPluginHandle::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPluginHandle.h, строка 58 · function

```
HdRendererPlugin & HdRendererPluginHandle::operator *() const
```

Границы Ctags · строки 58–58

```
58 Возвращает *_plugin
```

<a id="sym-772348"></a>

## HdRendererPluginHandle::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPluginHandle.h, строка 61 · function

```
HdRendererPluginHandle::operator bool() const
```

Границы Ctags · строки 61–61

```
61 Возвращает _plugin
```

<a id="sym-772349"></a>

## HdRendererPluginHandle::HdRendererPluginHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPluginHandle.h, строка 67 · function

```
HdRendererPluginHandle::HdRendererPluginHandle(HdRendererPlugin * const plugin)
```

AST · строки 67–68

```
68 Инициализирует — : _plugin(plugin)
68 Пустое тело функции.
```

<a id="sym-772350"></a>

## HdRendererPluginRegistry::GetInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPluginRegistry.h, строка 30 · prototype

```
HD_API HdRendererPluginRegistry & HdRendererPluginRegistry::GetInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-772351"></a>

## HdRendererPluginRegistry::Define

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPluginRegistry.h, строка 36 · prototype

```
void HdRendererPluginRegistry::Define()
```

[Разбор связанной реализации](symbols-0773.md#sym-772361)

Комментарий исходника

```

Entry point for defining an HdRendererPlugin plugin.
```

<a id="sym-772352"></a>

## HdRendererPluginRegistry::GetDefaultPluginId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPluginRegistry.h, строка 45 · prototype

```
HD_API TfToken HdRendererPluginRegistry::GetDefaultPluginId(bool gpuEnabled=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-772353"></a>

## HdRendererPluginRegistry::GetDefaultPluginId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPluginRegistry.h, строка 54 · prototype

```
HD_API TfToken HdRendererPluginRegistry::GetDefaultPluginId(HdRendererCreateArgs const & rendererCreateArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-772354"></a>

## HdRendererPluginRegistry::GetRendererPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPluginRegistry.h, строка 65 · prototype

```
HD_API HdRendererPlugin * HdRendererPluginRegistry::GetRendererPlugin(const TfToken & pluginId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772355"></a>

## HdRendererPluginRegistry::GetOrCreateRendererPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPluginRegistry.h, строка 74 · prototype

```
HD_API HdRendererPluginHandle HdRendererPluginRegistry::GetOrCreateRendererPlugin(const TfToken & pluginId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772356"></a>

## HdRendererPluginRegistry::CreateRenderDelegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPluginRegistry.h, строка 84 · prototype

```
HD_API HdPluginRenderDelegateUniqueHandle HdRendererPluginRegistry::CreateRenderDelegate(const TfToken & pluginId,const HdRenderSettingsMap & settingsMap={})
```

Реализация для этой записи пока не установлена.

<a id="sym-772357"></a>

## HdRendererPluginRegistry::_CollectAdditionalMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPluginRegistry.h, строка 92 · prototype

```
void HdRendererPluginRegistry::_CollectAdditionalMetadata(const PlugRegistry & plugRegistry,const TfType & pluginType)
```

Реализация для этой записи пока не установлена.

<a id="sym-772358"></a>

## HdRendererPluginRegistry::HdRendererPluginRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPluginRegistry.h, строка 96 · prototype

```
HdRendererPluginRegistry::HdRendererPluginRegistry()
```

Комментарий исходника

```
Singleton gets private constructed
```

<a id="sym-772359"></a>

## HdRendererPluginRegistry::HdRendererPluginRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPluginRegistry.h, строка 102 · prototype

```
HdRendererPluginRegistry::HdRendererPluginRegistry(const HdRendererPluginRegistry &)
```

Явное объявление · строки 102–102

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-772360"></a>

## HdRendererPluginRegistry::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPluginRegistry.h, строка 103 · prototype

```
HdRendererPluginRegistry & HdRendererPluginRegistry::operator =(const HdRendererPluginRegistry &)
```

Явное объявление · строки 103–103

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-772361"></a>

## HdRendererPluginRegistry::Define

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rendererPluginRegistry.h, строка 108 · function

```
void HdRendererPluginRegistry::Define()
```

AST · строки 108–111

```
110 Вызывает HfPluginRegistry::Define<T, HdRendererPlugin, Bases...>()
```

<a id="sym-772362"></a>

## HdReprSelector::HdReprSelector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/repr.h, строка 34 · function

```
HdReprSelector::HdReprSelector()
```

AST · строки 34–37

```
35 Инициализирует — : refinedToken() , unrefinedToken() , pointsToken()
37 Пустое тело функции.
```

<a id="sym-772363"></a>

## HdReprSelector::HdReprSelector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/repr.h, строка 39 · function

```
HdReprSelector::HdReprSelector(TfToken const & token)
```

AST · строки 39–42

```
40 Инициализирует — : refinedToken(token) , unrefinedToken() , pointsToken()
42 Пустое тело функции.
```

<a id="sym-772364"></a>

## HdReprSelector::HdReprSelector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/repr.h, строка 44 · function

```
HdReprSelector::HdReprSelector(TfToken const & refined,TfToken const & unrefined)
```

AST · строки 44–49

```
47 Инициализирует — : refinedToken(refined) , unrefinedToken(unrefined) , pointsToken()
49 Пустое тело функции.
```

<a id="sym-772365"></a>

## HdReprSelector::HdReprSelector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/repr.h, строка 51 · function

```
HdReprSelector::HdReprSelector(TfToken const & refined,TfToken const & unrefined,TfToken const & points)
```

AST · строки 51–57

```
55 Инициализирует — : refinedToken(refined) , unrefinedToken(unrefined) , pointsToken(points)
57 Пустое тело функции.
```

<a id="sym-772366"></a>

## HdReprSelector::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/repr.h, строка 65 · prototype

```
HD_API bool HdReprSelector::Contains(const TfToken & reprToken) const
```

Реализация для этой записи пока не установлена.

<a id="sym-772367"></a>

## HdReprSelector::IsActiveRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/repr.h, строка 70 · prototype

```
HD_API bool HdReprSelector::IsActiveRepr(size_t topologyIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-772368"></a>

## HdReprSelector::AnyActiveRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/repr.h, строка 75 · prototype

```
HD_API bool HdReprSelector::AnyActiveRepr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772369"></a>

## HdReprSelector::CompositeOver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/repr.h, строка 84 · prototype

```
HD_API HdReprSelector HdReprSelector::CompositeOver(const HdReprSelector & under) const
```

Реализация для этой записи пока не установлена.

<a id="sym-772370"></a>

## HdReprSelector::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/repr.h, строка 87 · prototype

```
HD_API bool HdReprSelector::operator ==(const HdReprSelector & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-772371"></a>

## HdReprSelector::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/repr.h, строка 90 · prototype

```
HD_API bool HdReprSelector::operator !=(const HdReprSelector & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-772372"></a>

## HdReprSelector::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/repr.h, строка 93 · prototype

```
HD_API bool HdReprSelector::operator <(const HdReprSelector & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-772373"></a>

## HdReprSelector::Hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/repr.h, строка 96 · prototype

```
HD_API size_t HdReprSelector::Hash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772374"></a>

## HdReprSelector::GetText

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/repr.h, строка 99 · prototype

```
HD_API char const * HdReprSelector::GetText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772375"></a>

## HdReprSelector::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/repr.h, строка 107 · prototype

```
HD_API TfToken const & HdReprSelector::operator [](size_t topologyIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-772376"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/repr.h, строка 113 · function

```
void TfHashAppend(HashState & h,HdReprSelector const & rs)
```

Передаёт управление h.Append с аргументами rs.refinedToken, rs.unrefinedToken, rs.pointsToken. Сам вызов записан как отдельная инструкция.

AST · строки 113–115

```
114 Вызывает h.Append(rs.refinedToken, rs.unrefinedToken, rs.pointsToken)
```

<a id="sym-772377"></a>

## HdRepr::HdRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/repr.h, строка 146 · prototype

```
HD_API HdRepr::HdRepr()
```

Реализация для этой записи пока не установлена.

<a id="sym-772378"></a>

## HdRepr::~HdRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/repr.h, строка 148 · prototype

```
HD_API HdRepr::~HdRepr()
```

Реализация для этой записи пока не установлена.

<a id="sym-772379"></a>

## HdRepr::GetDrawItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/repr.h, строка 151 · function

```
const DrawItemUniquePtrVector & HdRepr::GetDrawItems() const
```

Границы Ctags · строки 151–153

```
152 Возвращает _drawItems
```

<a id="sym-772380"></a>

## HdRepr::AddDrawItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/repr.h, строка 157 · function

```
void HdRepr::AddDrawItem(std::unique_ptr<HdDrawItem> && item)
```

AST · строки 157–161

```
158 Вызывает _drawItems.insert(_drawItems.begin() + _geomSubsetsStart, std::move(item))
160 Операция — _geomSubsetsStart++
```

<a id="sym-772381"></a>

## HdRepr::GetDrawItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/repr.h, строка 167 · function

```
HdDrawItem * HdRepr::GetDrawItem(size_t index) const
```

AST · строки 167–169

```
168 Возвращает _drawItems[index].get()
```

<a id="sym-772382"></a>

## HdRepr::AddGeomSubsetDrawItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/repr.h, строка 191 · function

```
void HdRepr::AddGeomSubsetDrawItem(std::unique_ptr<HdDrawItem> && item)
```

AST · строки 191–193

```
192 Вызывает _drawItems.push_back(std::move(item))
```

<a id="sym-772383"></a>

## HdRepr::GetDrawItemForGeomSubset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/repr.h, строка 196 · function

```
HdDrawItem * HdRepr::GetDrawItemForGeomSubset(size_t reprDescIndex,size_t numGeomSubsets,size_t geomSubsetIndex) const
```

AST · строки 196–200

```
198 Возвращает _drawItems[_geomSubsetsStart + reprDescIndex * numGeomSubsets + geomSubsetIndex].get()
```

<a id="sym-772384"></a>

## HdRepr::ClearGeomSubsetDrawItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/repr.h, строка 203 · function

```
void HdRepr::ClearGeomSubsetDrawItems()
```

AST · строки 203–206

```
204 Вызывает _drawItems.erase( _drawItems.begin() + _geomSubsetsStart, _drawItems.end())
```

<a id="sym-772385"></a>

## HdRepr::HdRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/repr.h, строка 210 · prototype

```
HdRepr::HdRepr(const HdRepr &)
```

Явное объявление · строки 210–210

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-772386"></a>

## HdRepr::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/repr.h, строка 211 · prototype

```
HdRepr & HdRepr::operator =(const HdRepr &)
```

Явное объявление · строки 211–211

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-772387"></a>

## HdResourceRegistry::HdResourceRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/resourceRegistry.h, строка 38 · prototype

```
HD_API HdResourceRegistry::HdResourceRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-772388"></a>

## HdResourceRegistry::~HdResourceRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/resourceRegistry.h, строка 41 · prototype

```
HD_API HdResourceRegistry::~HdResourceRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-772389"></a>

## HdResourceRegistry::Commit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/resourceRegistry.h, строка 45 · prototype

```
HD_API void HdResourceRegistry::Commit()
```

Реализация для этой записи пока не установлена.

<a id="sym-772390"></a>

## HdResourceRegistry::GarbageCollect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/resourceRegistry.h, строка 49 · prototype

```
HD_API void HdResourceRegistry::GarbageCollect()
```

Реализация для этой записи пока не установлена.

<a id="sym-772391"></a>

## HdResourceRegistry::InvalidateShaderRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/resourceRegistry.h, строка 57 · prototype

```
HD_API void HdResourceRegistry::InvalidateShaderRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-772392"></a>

## HdResourceRegistry::ReloadResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/resourceRegistry.h, строка 66 · prototype

```
HD_API void HdResourceRegistry::ReloadResource(TfToken const & resourceType,std::string const & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-772393"></a>

## HdResourceRegistry::GetResourceAllocation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/resourceRegistry.h, строка 73 · prototype

```
HD_API VtDictionary HdResourceRegistry::GetResourceAllocation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772394"></a>

## HdResourceRegistry::_Commit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/resourceRegistry.h, строка 78 · prototype

```
HD_API void HdResourceRegistry::_Commit()
```

Реализация для этой записи пока не установлена.

<a id="sym-772395"></a>

## HdResourceRegistry::_GarbageCollect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/resourceRegistry.h, строка 83 · prototype

```
HD_API void HdResourceRegistry::_GarbageCollect()
```

Реализация для этой записи пока не установлена.

<a id="sym-772396"></a>

## HdResourceRegistry::HdResourceRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/resourceRegistry.h, строка 87 · prototype

```
HdResourceRegistry::HdResourceRegistry(const HdResourceRegistry &)
```

Явное объявление · строки 87–87

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-772397"></a>

## HdResourceRegistry::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/resourceRegistry.h, строка 88 · prototype

```
HdResourceRegistry & HdResourceRegistry::operator =(const HdResourceRegistry &)
```

Явное объявление · строки 88–88

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-772398"></a>

## HdRetainedContainerDataSource::HD_DECLARE_DATASOURCE_ABSTRACT

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 33 · prototype

```
HdRetainedContainerDataSource::HD_DECLARE_DATASOURCE_ABSTRACT(HdRetainedContainerDataSource)
```

[Одноимённые определения макроса](macros.md#macro-619)

<a id="sym-772399"></a>

## HdRetainedContainerDataSource::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 36 · prototype

```
HD_API Handle HdRetainedContainerDataSource::New()
```

Реализация для этой записи пока не установлена.

<a id="sym-772400"></a>

## HdRetainedContainerDataSource::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 39 · prototype

```
HD_API Handle HdRetainedContainerDataSource::New(size_t count,const TfToken * names,const HdDataSourceBaseHandle * values)
```

Реализация для этой записи пока не установлена.

<a id="sym-772401"></a>

## HdRetainedContainerDataSource::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 45 · prototype

```
HD_API Handle HdRetainedContainerDataSource::New(const TfToken & name1,const HdDataSourceBaseHandle & value1)
```

Реализация для этой записи пока не установлена.

<a id="sym-772402"></a>

## HdRetainedContainerDataSource::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 50 · prototype

```
HD_API Handle HdRetainedContainerDataSource::New(const TfToken & name1,const HdDataSourceBaseHandle & value1,const TfToken & name2,const HdDataSourceBaseHandle & value2)
```

Реализация для этой записи пока не установлена.

<a id="sym-772403"></a>

## HdRetainedContainerDataSource::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 57 · prototype

```
HD_API Handle HdRetainedContainerDataSource::New(const TfToken & name1,const HdDataSourceBaseHandle & value1,const TfToken & name2,const HdDataSourceBaseHandle & value2,const TfToken & name3,const HdDataSourceBaseHandle & value3)
```

Реализация для этой записи пока не установлена.

<a id="sym-772404"></a>

## HdRetainedContainerDataSource::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 66 · prototype

```
HD_API Handle HdRetainedContainerDataSource::New(const TfToken & name1,const HdDataSourceBaseHandle & value1,const TfToken & name2,const HdDataSourceBaseHandle & value2,const TfToken & name3,const HdDataSourceBaseHandle & value3,const TfToken & name4,const HdDataSourceBaseHandle & value4)
```

Реализация для этой записи пока не установлена.

<a id="sym-772405"></a>

## HdRetainedContainerDataSource::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 77 · prototype

```
HD_API Handle HdRetainedContainerDataSource::New(const TfToken & name1,const HdDataSourceBaseHandle & value1,const TfToken & name2,const HdDataSourceBaseHandle & value2,const TfToken & name3,const HdDataSourceBaseHandle & value3,const TfToken & name4,const HdDataSourceBaseHandle & value4,const TfToken & name5,const HdDataSourceBaseHandle & value5)
```

Реализация для этой записи пока не установлена.

<a id="sym-772406"></a>

## HdRetainedContainerDataSource::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 90 · prototype

```
HD_API Handle HdRetainedContainerDataSource::New(const TfToken & name1,const HdDataSourceBaseHandle & value1,const TfToken & name2,const HdDataSourceBaseHandle & value2,const TfToken & name3,const HdDataSourceBaseHandle & value3,const TfToken & name4,const HdDataSourceBaseHandle & value4,const TfToken & name5,const HdDataSourceBaseHandle & value5,const TfToken & name6,const HdDataSourceBaseHandle & value6)
```

Реализация для этой записи пока не установлена.

<a id="sym-772407"></a>

## HD_DECLARE_DATASOURCE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 105 · prototype

```
HD_DECLARE_DATASOURCE_HANDLES(HdRetainedContainerDataSource)
```

[Одноимённые определения макроса](macros.md#macro-620)

<a id="sym-772408"></a>

## HdRetainedSampledDataSource::HD_DECLARE_DATASOURCE

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 117 · prototype

```
HdRetainedSampledDataSource::HD_DECLARE_DATASOURCE(HdRetainedSampledDataSource)
```

[Одноимённые определения макроса](macros.md#macro-618)

<a id="sym-772409"></a>

## HdRetainedSampledDataSource::HdRetainedSampledDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 119 · function

```
HdRetainedSampledDataSource::HdRetainedSampledDataSource(VtValue value)
```

AST · строки 119–120

```
120 Инициализирует — : _value(value)
120 Пустое тело функции.
```

<a id="sym-772410"></a>

## HdRetainedSampledDataSource::GetContributingSampleTimesForInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 122 · function

```
bool HdRetainedSampledDataSource::GetContributingSampleTimesForInterval(HdSampledDataSource::Time startTime,HdSampledDataSource::Time endTime,std::vector<HdSampledDataSource::Time> * outSampleTimes)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 122–128

```
127 Возвращает false
```

<a id="sym-772411"></a>

## HdRetainedSampledDataSource::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 130 · function

```
VtValue HdRetainedSampledDataSource::GetValue(HdSampledDataSource::Time shutterOffset)
```

AST · строки 130–133

```
132 Возвращает _value
```

<a id="sym-772412"></a>

## HD_DECLARE_DATASOURCE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 139 · prototype

```
HD_DECLARE_DATASOURCE_HANDLES(HdRetainedSampledDataSource)
```

[Одноимённые определения макроса](macros.md#macro-620)

<a id="sym-772413"></a>

## HdRetainedTypedSampledDataSource::HD_DECLARE_DATASOURCE_ABSTRACT

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 153 · prototype

```
HdRetainedTypedSampledDataSource::HD_DECLARE_DATASOURCE_ABSTRACT(HdRetainedTypedSampledDataSource<T>)
```

[Одноимённые определения макроса](macros.md#macro-619)

Комментарий исходника

```
abstract to implement New outside in service of specialization
```

<a id="sym-772414"></a>

## HdRetainedTypedSampledDataSource::HdRetainedTypedSampledDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 155 · function

```
HdRetainedTypedSampledDataSource::HdRetainedTypedSampledDataSource(const T & value)
```

AST · строки 155–156

```
156 Инициализирует — : _value(value)
156 Пустое тело функции.
```

<a id="sym-772415"></a>

## HdRetainedTypedSampledDataSource::GetContributingSampleTimesForInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 158 · function

```
bool HdRetainedTypedSampledDataSource::GetContributingSampleTimesForInterval(HdSampledDataSource::Time startTime,HdSampledDataSource::Time endTime,std::vector<HdSampledDataSource::Time> * outSampleTimes)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 158–164

```
163 Возвращает false
```

<a id="sym-772416"></a>

## HdRetainedTypedSampledDataSource::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 166 · function

```
VtValue HdRetainedTypedSampledDataSource::GetValue(HdSampledDataSource::Time shutterOffset)
```

Возвращает результат VtValue с аргументами _value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает VtValue(_value)
```

<a id="sym-772417"></a>

## HdRetainedTypedSampledDataSource::GetTypedValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 171 · function

```
T HdRetainedTypedSampledDataSource::GetTypedValue(HdSampledDataSource::Time shutterOffset)
```

AST · строки 171–174

```
173 Возвращает _value
```

<a id="sym-772418"></a>

## HdRetainedTypedSampledDataSource::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 177 · prototype

```
HdRetainedTypedSampledDataSource<T>::Handle HdRetainedTypedSampledDataSource::New(const T & value)
```

[Разбор связанной реализации](symbols-0773.md#sym-772419)

<a id="sym-772419"></a>

## HdRetainedTypedSampledDataSource::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 186 · function

```
HdRetainedTypedSampledDataSource<T>::Handle HdRetainedTypedSampledDataSource::New(const T & value)
```

AST · строки 186–190

```
188 Возвращает HdRetainedTypedSampledDataSource<T>::Handle( new HdRetainedTypedSampledDataSource<T>(value))
```

<a id="sym-772420"></a>

## HdRetainedTypedSampledDataSource::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 194 · prototype

```
HdRetainedTypedSampledDataSource<bool>::Handle HdRetainedTypedSampledDataSource::New(const bool & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-772421"></a>

## HdRetainedTypedMultisampledDataSource::HD_DECLARE_DATASOURCE

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 207 · prototype

```
HdRetainedTypedMultisampledDataSource::HD_DECLARE_DATASOURCE(HdRetainedTypedMultisampledDataSource<T>)
```

[Одноимённые определения макроса](macros.md#macro-618)

<a id="sym-772422"></a>

## HdRetainedTypedMultisampledDataSource::HdRetainedTypedMultisampledDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 209 · prototype

```
HdRetainedTypedMultisampledDataSource::HdRetainedTypedMultisampledDataSource(size_t count,HdSampledDataSource::Time * sampleTimes,T * sampleValues)
```

[Разбор связанной реализации](symbols-0773.md#sym-772426)

<a id="sym-772423"></a>

## HdRetainedTypedMultisampledDataSource::GetContributingSampleTimesForInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 214 · prototype

```
bool HdRetainedTypedMultisampledDataSource::GetContributingSampleTimesForInterval(HdSampledDataSource::Time startTime,HdSampledDataSource::Time endTime,std::vector<HdSampledDataSource::Time> * outSampleTimes)
```

[Разбор связанной реализации](symbols-0773.md#sym-772427)

<a id="sym-772424"></a>

## HdRetainedTypedMultisampledDataSource::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 219 · function

```
VtValue HdRetainedTypedMultisampledDataSource::GetValue(HdSampledDataSource::Time shutterOffset)
```

AST · строки 219–222

```
221 Возвращает VtValue(GetTypedValue(shutterOffset))
```

<a id="sym-772425"></a>

## HdRetainedTypedMultisampledDataSource::GetTypedValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 224 · prototype

```
T HdRetainedTypedMultisampledDataSource::GetTypedValue(HdSampledDataSource::Time shutterOffset)
```

[Разбор связанной реализации](symbols-0773.md#sym-772428)

<a id="sym-772426"></a>

## HdRetainedTypedMultisampledDataSource::HdRetainedTypedMultisampledDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 232 · function

```
HdRetainedTypedMultisampledDataSource::HdRetainedTypedMultisampledDataSource(size_t count,HdSampledDataSource::Time * sampleTimes,T * sampleValues)
```

AST · строки 232–244

```
237 Вызывает _sampledValues.reserve(count)
241 Цикл — for (size_t i = 0; i < count; ++i)
242   Вызывает _sampledValues.emplace_back(sampleTimes[i], sampleValues[i])
```

<a id="sym-772427"></a>

## HdRetainedTypedMultisampledDataSource::GetContributingSampleTimesForInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 248 · function

```
bool HdRetainedTypedMultisampledDataSource::GetContributingSampleTimesForInterval(HdSampledDataSource::Time startTime,HdSampledDataSource::Time endTime,std::vector<HdSampledDataSource::Time> * outSampleTimes)
```

AST · строки 248–269

```
253 Если (_sampledValues.size() < 2)
254   Возвращает false
257 Если (outSampleTimes)
258   Вызывает outSampleTimes->clear()
261   Вызывает outSampleTimes->reserve(_sampledValues.size())
263   Перебор — for (const auto & iter : _sampledValues)
264     Вызывает outSampleTimes->push_back(iter.first)
268 Возвращает true
```

<a id="sym-772428"></a>

## HdRetainedTypedMultisampledDataSource::GetTypedValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 273 · function

```
T HdRetainedTypedMultisampledDataSource::GetTypedValue(HdSampledDataSource::Time shutterOffset)
```

AST · строки 273–323

```
276 Если (_sampledValues.empty())
277   Возвращает T()
280 Объявляет — const HdSampledDataSource::Time epsilon = 0.0001;
282 Цикл — for (size_t i = 0, e = _sampledValues.size(); i < e; ++i)
284   Объявляет — const HdSampledDataSource::Time & sampleTime = _sampledValues[i].first;
286   Если (sampleTime > shutterOffset)
289     Если (i < 1)
290       Возвращает _sampledValues[i].second
291     Иначе
294       Объявляет — const HdSampledDataSource::Time delta = sampleTime - shutterOffset;
298       Если (delta < epsilon)
299         Возвращает _sampledValues[i].second
305       Объявляет — const HdSampledDataSource::Time previousDelta = shutterOffset - _sampledValues[i - 1].first;
308       Если (previousDelta <= delta)
309         Возвращает _sampledValues[i - 1].second
310       Иначе
311         Возвращает _sampledValues[i].second
314   Иначе
315     Если (fabs(sampleTime - shutterOffset) < epsilon)
316       Возвращает _sampledValues[i].second
322 Возвращает _sampledValues.back().second
```

<a id="sym-772429"></a>

## HdRetainedSmallVectorDataSource::HD_DECLARE_DATASOURCE

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 337 · prototype

```
HdRetainedSmallVectorDataSource::HD_DECLARE_DATASOURCE(HdRetainedSmallVectorDataSource)
```

[Одноимённые определения макроса](macros.md#macro-618)

<a id="sym-772430"></a>

## HdRetainedSmallVectorDataSource::HdRetainedSmallVectorDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 340 · prototype

```
HD_API HdRetainedSmallVectorDataSource::HdRetainedSmallVectorDataSource(size_t count,const HdDataSourceBaseHandle * values)
```

Реализация для этой записи пока не установлена.

<a id="sym-772431"></a>

## HdRetainedSmallVectorDataSource::GetNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 345 · prototype

```
HD_API size_t HdRetainedSmallVectorDataSource::GetNumElements()
```

Реализация для этой записи пока не установлена.

<a id="sym-772432"></a>

## HdRetainedSmallVectorDataSource::GetElement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 348 · prototype

```
HD_API HdDataSourceBaseHandle HdRetainedSmallVectorDataSource::GetElement(size_t element)
```

Реализация для этой записи пока не установлена.

<a id="sym-772433"></a>

## HD_DECLARE_DATASOURCE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 354 · prototype

```
HD_DECLARE_DATASOURCE_HANDLES(HdRetainedSmallVectorDataSource)
```

[Одноимённые определения макроса](macros.md#macro-620)

<a id="sym-772434"></a>

## HdCreateTypedRetainedDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 362 · prototype

```
HD_API HdSampledDataSourceHandle HdCreateTypedRetainedDataSource(VtValue const & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-772435"></a>

## HdMakeStaticCopy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 368 · prototype

```
HD_API HdDataSourceBaseHandle HdMakeStaticCopy(HdDataSourceBaseHandle const & ds)
```

Реализация для этой записи пока не установлена.

<a id="sym-772436"></a>

## HdMakeStaticCopy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedDataSource.h, строка 374 · prototype

```
HD_API HdContainerDataSourceHandle HdMakeStaticCopy(HdContainerDataSourceHandle const & ds)
```

Реализация для этой записи пока не установлена.

<a id="sym-772437"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedSceneIndex.h, строка 19 · prototype

```
TF_DECLARE_REF_PTRS(HdRetainedSceneIndex)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-772438"></a>

## HdRetainedSceneIndex::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedSceneIndex.h, строка 32 · function

```
HD_API HdRetainedSceneIndexRefPtr HdRetainedSceneIndex::New()
```

Возвращает результат TfCreateRefPtr с аргументами new HdRetainedSceneIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–34

```
33 Возвращает TfCreateRefPtr(new HdRetainedSceneIndex)
```

<a id="sym-772439"></a>

## HdRetainedSceneIndex::AddPrims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedSceneIndex.h, строка 52 · prototype

```
HD_API void HdRetainedSceneIndex::AddPrims(const AddedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-772440"></a>

## HdRetainedSceneIndex::RemovePrims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedSceneIndex.h, строка 57 · prototype

```
HD_API void HdRetainedSceneIndex::RemovePrims(const HdSceneIndexObserver::RemovedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-772441"></a>

## HdRetainedSceneIndex::DirtyPrims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedSceneIndex.h, строка 65 · prototype

```
HD_API void HdRetainedSceneIndex::DirtyPrims(const HdSceneIndexObserver::DirtiedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-772442"></a>

## HdRetainedSceneIndex::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedSceneIndex.h, строка 72 · prototype

```
HD_API HdSceneIndexPrim HdRetainedSceneIndex::GetPrim(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-772443"></a>

## HdRetainedSceneIndex::GetChildPrimPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedSceneIndex.h, строка 75 · prototype

```
HD_API SdfPathVector HdRetainedSceneIndex::GetChildPrimPaths(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-772444"></a>

## HdRetainedSceneIndex::HdRetainedSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/retainedSceneIndex.h, строка 80 · prototype

```
HD_API HdRetainedSceneIndex::HdRetainedSceneIndex()
```

Реализация для этой записи пока не установлена.

<a id="sym-772445"></a>

## HdRprim::HdRprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 41 · prototype

```
HD_API HdRprim::HdRprim(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772446"></a>

## HdRprim::~HdRprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 44 · prototype

```
HD_API HdRprim::~HdRprim()
```

Реализация для этой записи пока не установлена.

<a id="sym-772447"></a>

## HdRprim::GetInitialDirtyBitsMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 52 · prototype

```
HdDirtyBits HdRprim::GetInitialDirtyBitsMask() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-772448"></a>

## HdRprim::CanSkipDirtyBitPropagationAndSync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 60 · prototype

```
HD_API bool HdRprim::CanSkipDirtyBitPropagationAndSync(HdDirtyBits bits) const
```

Реализация для этой записи пока не установлена.

<a id="sym-772449"></a>

## HdRprim::PropagateRprimDirtyBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 70 · prototype

```
HD_API HdDirtyBits HdRprim::PropagateRprimDirtyBits(HdDirtyBits bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-772450"></a>

## HdRprim::InitRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 81 · prototype

```
HD_API void HdRprim::InitRepr(HdSceneDelegate * delegate,TfToken const & reprToken,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-772451"></a>

## HdRprim::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 114 · prototype

```
void HdRprim::Sync(HdSceneDelegate * delegate,HdRenderParam * renderParam,HdDirtyBits * dirtyBits,TfToken const & reprToken)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-772452"></a>

## HdRprim::GetDrawItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 128 · prototype

```
HD_API const HdRepr::DrawItemUniquePtrVector & HdRprim::GetDrawItems(TfToken const & reprToken) const
```

Реализация для этой записи пока не установлена.

<a id="sym-772453"></a>

## HdRprim::Finalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 137 · prototype

```
HD_API void HdRprim::Finalize(HdRenderParam * renderParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-772454"></a>

## HdRprim::GetId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 146 · function

```
SdfPath const & HdRprim::GetId() const
```

Границы Ctags · строки 146–146

```
146 Возвращает _sharedData.rprimID
```

<a id="sym-772455"></a>

## HdRprim::GetPrimId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 149 · function

```
int32_t HdRprim::GetPrimId() const
```

AST · строки 149–149

```
149 Возвращает _primId
```

<a id="sym-772456"></a>

## HdRprim::SetPrimId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 153 · prototype

```
HD_API void HdRprim::SetPrimId(int32_t primId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772457"></a>

## HdRprim::GetInstancerId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 157 · function

```
SdfPath const & HdRprim::GetInstancerId() const
```

Границы Ctags · строки 157–157

```
157 Возвращает _instancerId
```

<a id="sym-772458"></a>

## HdRprim::GetMaterialId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 162 · function

```
SdfPath const & HdRprim::GetMaterialId() const
```

Границы Ctags · строки 162–162

```
162 Возвращает _materialId
```

<a id="sym-772459"></a>

## HdRprim::SetMaterialId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 166 · prototype

```
HD_API void HdRprim::SetMaterialId(SdfPath const & materialId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772460"></a>

## HdRprim::GetReprSelector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 168 · function

```
HdReprSelector const & HdRprim::GetReprSelector() const
```

Границы Ctags · строки 168–170

```
169 Возвращает _authoredReprSelector
```

<a id="sym-772461"></a>

## HdRprim::GetRenderTag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 172 · function

```
TfToken const & HdRprim::GetRenderTag() const
```

Границы Ctags · строки 172–174

```
173 Возвращает _renderTag
```

<a id="sym-772462"></a>

## HdRprim::GetRenderTag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 177 · prototype

```
TfToken HdRprim::GetRenderTag(HdSceneDelegate * delegate) const
```

[Разбор связанной реализации](symbols-0773.md#sym-772482)

Комментарий исходника

```
Returns the render tag associated to this rprim
```

<a id="sym-772463"></a>

## HdRprim::GetExtent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 180 · prototype

```
GfRange3d HdRprim::GetExtent(HdSceneDelegate * delegate) const
```

[Разбор связанной реализации](symbols-0773.md#sym-772483)

Комментарий исходника

```
Returns the bounds of the rprim in local, untransformed space.
```

<a id="sym-772464"></a>

## HdRprim::GetPrimvarDescriptors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 184 · prototype

```
HdPrimvarDescriptorVector HdRprim::GetPrimvarDescriptors(HdSceneDelegate * delegate,HdInterpolation interpolation) const
```

[Разбор связанной реализации](symbols-0773.md#sym-772484)

<a id="sym-772465"></a>

## HdRprim::GetBuiltinPrimvarNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 190 · prototype

```
HD_API TfTokenVector const & HdRprim::GetBuiltinPrimvarNames() const
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-772466"></a>

## HdRprim::GetPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 193 · prototype

```
VtValue HdRprim::GetPrimvar(HdSceneDelegate * delegate,const TfToken & name) const
```

[Разбор связанной реализации](symbols-0773.md#sym-772485)

<a id="sym-772467"></a>

## HdRprim::GetIndexedPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 196 · prototype

```
VtValue HdRprim::GetIndexedPrimvar(HdSceneDelegate * delegate,const TfToken & name,VtIntArray * indices) const
```

[Разбор связанной реализации](symbols-0773.md#sym-772486)

<a id="sym-772468"></a>

## HdRprim::GetInstancerTransforms

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 200 · prototype

```
HD_API VtMatrix4dArray HdRprim::GetInstancerTransforms(HdSceneDelegate * delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-772469"></a>

## HdRprim::IsDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 204 · prototype

```
HD_API bool HdRprim::IsDirty(HdChangeTracker & changeTracker) const
```

Реализация для этой записи пока не установлена.

<a id="sym-772470"></a>

## HdRprim::IsVisible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 207 · function

```
bool HdRprim::IsVisible() const
```

AST · строки 207–207

```
207 Возвращает _sharedData.visible
```

<a id="sym-772471"></a>

## HdRprim::UpdateReprSelector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 210 · prototype

```
HD_API void HdRprim::UpdateReprSelector(HdSceneDelegate * delegate,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-772472"></a>

## HdRprim::UpdateRenderTag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 214 · prototype

```
HD_API void HdRprim::UpdateRenderTag(HdSceneDelegate * delegate,HdRenderParam * renderParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-772473"></a>

## HdRprim::_PropagateDirtyBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 232 · prototype

```
HdDirtyBits HdRprim::_PropagateDirtyBits(HdDirtyBits bits) const
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-772474"></a>

## HdRprim::_InitRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 246 · prototype

```
void HdRprim::_InitRepr(TfToken const & reprToken,HdDirtyBits * dirtyBits)
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-772475"></a>

## HdRprim::_GetRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 253 · prototype

```
HD_API HdReprSharedPtr const & HdRprim::_GetRepr(TfToken const & reprToken) const
```

Реализация для этой записи пока не установлена.

<a id="sym-772476"></a>

## HdRprim::_UpdateVisibility

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 256 · prototype

```
HD_API void HdRprim::_UpdateVisibility(HdSceneDelegate * sceneDelegate,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-772477"></a>

## HdRprim::_UpdateInstancer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 260 · prototype

```
HD_API void HdRprim::_UpdateInstancer(HdSceneDelegate * sceneDelegate,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-772478"></a>

## HdRprim::_ReprComparator::_ReprComparator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 287 · function

```
HdRprim::_ReprComparator::_ReprComparator(TfToken const & name)
```

AST · строки 287–287

```
287 Инициализирует — : _name(name)
287 Пустое тело функции.
```

<a id="sym-772479"></a>

## HdRprim::_ReprComparator::operator () 

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 288 · function

```
bool HdRprim::_ReprComparator::operator () (const std::pair<TfToken,HdReprSharedPtr> & e) const
```

Результат определяет оператор == для левого операнда _name и правого операнда e.first.

AST · строки 288–290

```
289 Возвращает _name == e.first
```

<a id="sym-772480"></a>

## HdRprim::_ReprDescConfigs::Find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 307 · function

```
DescArray HdRprim::_ReprDescConfigs::Find(TfToken const & reprToken) const
```

AST · строки 307–314

```
309 Вложенное определение — TF_FOR_ALL (it, _configs) {
312 Вызывает TF_CODING_ERROR("Repr %s not found", reprToken.GetText())
313 Возвращает DescArray()
```

<a id="sym-772481"></a>

## HdRprim::_ReprDescConfigs::AddOrUpdate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 315 · function

```
void HdRprim::_ReprDescConfigs::AddOrUpdate(TfToken const & reprToken,DescArray descs)
```

AST · строки 315–324

```
316 Перебор — for (auto& config : _configs)
317   Если (config.first == reprToken)
319     Записывает в config.second значение descs
320     Завершает вызов без значения
323 Вызывает _configs.push_back(std::make_pair(reprToken, descs))
```

<a id="sym-772482"></a>

## HdRprim::GetRenderTag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 335 · function

```
TfToken HdRprim::GetRenderTag(HdSceneDelegate * delegate) const
```

AST · строки 335–338

```
337 Возвращает delegate->GetRenderTag(GetId())
```

<a id="sym-772483"></a>

## HdRprim::GetExtent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 341 · function

```
GfRange3d HdRprim::GetExtent(HdSceneDelegate * delegate) const
```

AST · строки 341–344

```
343 Возвращает delegate->GetExtent(GetId())
```

<a id="sym-772484"></a>

## HdRprim::GetPrimvarDescriptors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 347 · function

```
HdPrimvarDescriptorVector HdRprim::GetPrimvarDescriptors(HdSceneDelegate * delegate,HdInterpolation interpolation) const
```

AST · строки 347–351

```
350 Возвращает delegate->GetPrimvarDescriptors(GetId(), interpolation)
```

<a id="sym-772485"></a>

## HdRprim::GetPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 354 · function

```
VtValue HdRprim::GetPrimvar(HdSceneDelegate * delegate,const TfToken & name) const
```

AST · строки 354–357

```
356 Возвращает delegate->Get(GetId(), name)
```

<a id="sym-772486"></a>

## HdRprim::GetIndexedPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprim.h, строка 360 · function

```
VtValue HdRprim::GetIndexedPrimvar(HdSceneDelegate * delegate,const TfToken & name,VtIntArray * indices) const
```

AST · строки 360–364

```
363 Возвращает delegate->GetIndexedPrimvar(GetId(), name, indices)
```

<a id="sym-772487"></a>

## HdRprimCollection::HdRprimCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimCollection.h, строка 40 · prototype

```
HD_API HdRprimCollection::HdRprimCollection()
```

Реализация для этой записи пока не установлена.

<a id="sym-772488"></a>

## HdRprimCollection::HdRprimCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimCollection.h, строка 50 · prototype

```
HD_API HdRprimCollection::HdRprimCollection(TfToken const & name,HdReprSelector const & reprSelector,bool forcedRepr=false,TfToken const & materialTag=TfToken ())
```

Реализация для этой записи пока не установлена.

<a id="sym-772489"></a>

## HdRprimCollection::HdRprimCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimCollection.h, строка 64 · prototype

```
HD_API HdRprimCollection::HdRprimCollection(TfToken const & name,HdReprSelector const & reprSelector,SdfPath const & rootPath,bool forcedRepr=false,TfToken const & materialTag=TfToken ())
```

Реализация для этой записи пока не установлена.

<a id="sym-772490"></a>

## HdRprimCollection::HdRprimCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimCollection.h, строка 72 · prototype

```
HD_API HdRprimCollection::HdRprimCollection(HdRprimCollection const & col)
```

Реализация для этой записи пока не установлена.

<a id="sym-772491"></a>

## HdRprimCollection::~HdRprimCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimCollection.h, строка 76 · prototype

```
HD_API HdRprimCollection::~HdRprimCollection()
```

Реализация для этой записи пока не установлена.

<a id="sym-772492"></a>

## HdRprimCollection::CreateInverseCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimCollection.h, строка 81 · prototype

```
HD_API HdRprimCollection HdRprimCollection::CreateInverseCollection() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772493"></a>

## HdRprimCollection::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimCollection.h, строка 87 · function

```
TfToken const & HdRprimCollection::GetName() const
```

Границы Ctags · строки 87–89

```
88 Возвращает _name
```

<a id="sym-772494"></a>

## HdRprimCollection::SetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimCollection.h, строка 92 · function

```
void HdRprimCollection::SetName(TfToken const & name)
```

Выполняет присваивание _name из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–94

```
93 Записывает в _name значение name
```

<a id="sym-772495"></a>

## HdRprimCollection::GetReprSelector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimCollection.h, строка 102 · function

```
HdReprSelector const & HdRprimCollection::GetReprSelector() const
```

Границы Ctags · строки 102–104

```
103 Возвращает _reprSelector
```

<a id="sym-772496"></a>

## HdRprimCollection::SetReprSelector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimCollection.h, строка 106 · function

```
void HdRprimCollection::SetReprSelector(HdReprSelector const & reprSelector)
```

Выполняет присваивание _reprSelector из reprSelector. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–108

```
107 Записывает в _reprSelector значение reprSelector
```

<a id="sym-772497"></a>

## HdRprimCollection::IsForcedRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimCollection.h, строка 110 · function

```
bool HdRprimCollection::IsForcedRepr() const
```

AST · строки 110–112

```
111 Возвращает _forcedRepr
```

<a id="sym-772498"></a>

## HdRprimCollection::SetForcedRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimCollection.h, строка 114 · function

```
void HdRprimCollection::SetForcedRepr(bool flag)
```

Выполняет присваивание _forcedRepr из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–116

```
115 Записывает в _forcedRepr значение flag
```

<a id="sym-772499"></a>

## HdRprimCollection::GetRootPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimCollection.h, строка 124 · prototype

```
HD_API SdfPathVector const & HdRprimCollection::GetRootPaths() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772500"></a>

## HdRprimCollection::SetRootPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimCollection.h, строка 130 · prototype

```
HD_API void HdRprimCollection::SetRootPaths(SdfPathVector const & rootPaths)
```

Реализация для этой записи пока не установлена.

<a id="sym-772501"></a>

## HdRprimCollection::SetRootPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimCollection.h, строка 136 · prototype

```
HD_API void HdRprimCollection::SetRootPath(SdfPath const & rootPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-772502"></a>

## HdRprimCollection::SetExcludePaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimCollection.h, строка 141 · prototype

```
HD_API void HdRprimCollection::SetExcludePaths(SdfPathVector const & excludePaths)
```

Реализация для этой записи пока не установлена.

<a id="sym-772503"></a>

## HdRprimCollection::GetExcludePaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimCollection.h, строка 147 · prototype

```
HD_API SdfPathVector const & HdRprimCollection::GetExcludePaths() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772504"></a>

## HdRprimCollection::SetMaterialTag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimCollection.h, строка 161 · prototype

```
HD_API void HdRprimCollection::SetMaterialTag(TfToken const & tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-772505"></a>

## HdRprimCollection::GetMaterialTag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimCollection.h, строка 164 · prototype

```
HD_API TfToken const & HdRprimCollection::GetMaterialTag() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772506"></a>

## HdRprimCollection::ComputeHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimCollection.h, строка 167 · prototype

```
HD_API size_t HdRprimCollection::ComputeHash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772507"></a>

## HdRprimCollection::Hash::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimCollection.h, строка 170 · function

```
size_t HdRprimCollection::Hash::operator ()(HdRprimCollection const & value) const
```

Возвращает результат value.ComputeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–172

```
171 Возвращает value.ComputeHash()
```

<a id="sym-772508"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimCollection.h, строка 177 · function

```
void TfHashAppend(HashState & h,HdRprimCollection const & rc)
```

Передаёт управление h.Append с аргументами rc._name, rc._reprSelector, rc._forcedRepr, rc._rootPaths, rc._excludePaths, rc._materialTag. Сам вызов записан как отдельная инструкция.

AST · строки 177–184

```
178 Вызывает h.Append(rc._name, rc._reprSelector, rc._forcedRepr, rc._rootPaths, rc._excludePaths, rc._materialTag)
```

<a id="sym-772509"></a>

## HdRprimCollection::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimCollection.h, строка 187 · prototype

```
HD_API bool HdRprimCollection::operator ==(HdRprimCollection const & lhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-772510"></a>

## HdRprimCollection::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimCollection.h, строка 189 · prototype

```
HD_API bool HdRprimCollection::operator !=(HdRprimCollection const & lhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-772511"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimCollection.h, строка 206 · prototype

```
HD_API std::ostream & operator <<(std::ostream & out,HdRprimCollection const & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-772512"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimCollection.h, строка 210 · prototype

```
HD_API size_t hash_value(HdRprimCollection const & col)
```

Реализация для этой записи пока не установлена.

<a id="sym-772513"></a>

## HdRprimSharedData::HdRprimSharedData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimSharedData.h, строка 40 · function

```
HdRprimSharedData::HdRprimSharedData(int barContainerSize)
```

AST · строки 40–46

```
41 Инициализирует — : barContainer(barContainerSize) , bounds() , instancerLevels(0) , visible(true) , rprimID()
46 Пустое тело функции.
```

<a id="sym-772514"></a>

## HdRprimSharedData::HdRprimSharedData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/rprimSharedData.h, строка 48 · function

```
HdRprimSharedData::HdRprimSharedData(int barContainerSize,bool visible)
```

AST · строки 48–55

```
50 Инициализирует — : barContainer(barContainerSize) , bounds() , instancerLevels(0) , visible(visible) , rprimID()
55 Пустое тело функции.
```

<a id="sym-772515"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sampleFilterSchema.h, строка 40 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdSampleFilterSchemaTokens,HD_API,HD_SAMPLE_FILTER_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-772516"></a>

## HdSampleFilterSchema::HdSampleFilterSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sampleFilterSchema.h, строка 54 · function

```
HdSampleFilterSchema::HdSampleFilterSchema(HdContainerDataSourceHandle container)
```

AST · строки 54–55

```
55 Инициализирует — : HdSchema(container)
55 Пустое тело функции.
```

<a id="sym-772517"></a>

## HdSampleFilterSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sampleFilterSchema.h, строка 63 · prototype

```
HD_API HdSampleFilterSchema HdSampleFilterSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-772518"></a>

## HdSampleFilterSchema::GetResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sampleFilterSchema.h, строка 75 · prototype

```
HD_API HdMaterialNodeSchema HdSampleFilterSchema::GetResource() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772519"></a>

## HdSampleFilterSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sampleFilterSchema.h, строка 85 · prototype

```
HD_API const TfToken & HdSampleFilterSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-772520"></a>

## HdSampleFilterSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sampleFilterSchema.h, строка 90 · prototype

```
HD_API const HdDataSourceLocator & HdSampleFilterSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772521"></a>

## HdSampleFilterSchema::GetResourceLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sampleFilterSchema.h, строка 105 · prototype

```
HD_API const HdDataSourceLocator & HdSampleFilterSchema::GetResourceLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772522"></a>

## HdSampleFilterSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sampleFilterSchema.h, строка 120 · prototype

```
HD_API HdContainerDataSourceHandle HdSampleFilterSchema::BuildRetained(const HdContainerDataSourceHandle & resource)
```

Реализация для этой записи пока не установлена.

<a id="sym-772523"></a>

## HdSampleFilterSchema::Builder::SetResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sampleFilterSchema.h, строка 134 · prototype

```
HD_API Builder & HdSampleFilterSchema::Builder::SetResource(const HdContainerDataSourceHandle & resource)
```

Реализация для этой записи пока не установлена.

<a id="sym-772524"></a>

## HdSampleFilterSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sampleFilterSchema.h, строка 139 · prototype

```
HD_API HdContainerDataSourceHandle HdSampleFilterSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-772525"></a>

## HdDisplayStyle::HdDisplayStyle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 99 · function

```
HdDisplayStyle::HdDisplayStyle()
```

AST · строки 99–107

```
100 Инициализирует — : refineLevel(0) , flatShadingEnabled(false) , displacementEnabled(true) , displayInOverlay(false) , occludedSelectionShowsThrough(false) , pointsShadingEnabled(false) , materialIsFinal(false)
107 Пустое тело функции.
```

<a id="sym-772526"></a>

## HdDisplayStyle::HdDisplayStyle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 122 · function

```
HdDisplayStyle::HdDisplayStyle(int refineLevel_,bool flatShading=false,bool displacement=true,bool displayInOverlay_=false,bool occludedSelectionShowsThrough_=false,bool pointsShadingEnabled_=false,bool materialIsFinal_=false)
```

AST · строки 122–142

```
129 Инициализирует — : refineLevel(std::max(0, refineLevel_)) , flatShadingEnabled(flatShading) , displacementEnabled(displacement) , displayInOverlay(displayInOverlay_) , occludedSelectionShowsThrough(occludedSelectionShowsThrough_) , pointsShadingEnabled(pointsShadingEnabled_) , materialIsFinal(materialIsFinal_)
137 Если (refineLevel_ < 0)
138   Вызывает TF_CODING_ERROR("negative refine level is not supported")
139 Иначе
139   Если (refineLevel_ > 8)
140     Вызывает TF_CODING_ERROR("refine level > 8 is not supported")
```

<a id="sym-772527"></a>

## HdDisplayStyle::HdDisplayStyle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 144 · prototype

```
HdDisplayStyle::HdDisplayStyle(HdDisplayStyle const & rhs)
```

Явное объявление · строки 144–144

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-772528"></a>

## HdDisplayStyle::~HdDisplayStyle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 145 · prototype

```
HdDisplayStyle::~HdDisplayStyle()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-772529"></a>

## HdDisplayStyle::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 147 · function

```
bool HdDisplayStyle::operator ==(HdDisplayStyle const & rhs) const
```

AST · строки 147–156

```
148 Возвращает refineLevel == rhs.refineLevel && flatShadingEnabled == rhs.flatShadingEnabled && displacementEnabled == rhs.displacementEnabled && displayInOverlay == rhs.displayInOverlay && occludedSelectionShowsThrough == rhs.occludedSelectionShowsThrough && pointsShadingEnabled == rhs.pointsShadingEnabled && materialIsFinal == rhs.materialIsFinal
```

<a id="sym-772530"></a>

## HdDisplayStyle::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 157 · function

```
bool HdDisplayStyle::operator !=(HdDisplayStyle const & rhs) const
```

AST · строки 157–159

```
158 Возвращает !(*this == rhs)
```

<a id="sym-772531"></a>

## HdPrimvarDescriptor::HdPrimvarDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 178 · function

```
HdPrimvarDescriptor::HdPrimvarDescriptor()
```

AST · строки 178–182

```
179 Инициализирует — : interpolation(HdInterpolationConstant) , role(HdPrimvarRoleTokens->none) , indexed(false)
182 Пустое тело функции.
```

<a id="sym-772532"></a>

## HdPrimvarDescriptor::HdPrimvarDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 183 · function

```
HdPrimvarDescriptor::HdPrimvarDescriptor(TfToken const & name_,HdInterpolation interp_,TfToken const & role_=HdPrimvarRoleTokens->none,bool indexed_=false)
```

AST · строки 183–188

```
187 Инициализирует — : name(name_), interpolation(interp_), role(role_), indexed(indexed_)
188 Пустое тело функции.
```

<a id="sym-772533"></a>

## HdPrimvarDescriptor::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 189 · function

```
bool HdPrimvarDescriptor::operator ==(HdPrimvarDescriptor const & rhs) const
```

AST · строки 189–192

```
190 Возвращает name == rhs.name && role == rhs.role && interpolation == rhs.interpolation
```

<a id="sym-772534"></a>

## HdPrimvarDescriptor::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 193 · function

```
bool HdPrimvarDescriptor::operator !=(HdPrimvarDescriptor const & rhs) const
```

AST · строки 193–195

```
194 Возвращает !(*this == rhs)
```

<a id="sym-772535"></a>

## HdModelDrawMode::HdModelDrawMode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 231 · function

```
HdModelDrawMode::HdModelDrawMode()
```

AST · строки 231–236

```
232 Инициализирует — : drawMode(HdModelDrawModeTokens->inherited) , applyDrawMode(false) , drawModeColor(GfVec3f(0.18)) , cardGeometry(HdModelDrawModeTokens->cross)
236 Пустое тело функции.
```

<a id="sym-772536"></a>

## HdModelDrawMode::HdModelDrawMode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 239 · function

```
HdModelDrawMode::HdModelDrawMode(TfToken const & drawMode_,bool applyDrawMode_=false,GfVec3f drawModeColor_=GfVec3f (0.18),TfToken const & cardGeometry_=HdModelDrawModeTokens->cross,SdfAssetPath cardTextureXPos_=SdfAssetPath (),SdfAssetPath cardTextureYPos_=SdfAssetPath (),SdfAssetPath cardTextureZPos_=SdfAssetPath (),SdfAssetPath cardTextureXNeg_=SdfAssetPath (),SdfAssetPath cardTextureYNeg_=SdfAssetPath (),SdfAssetPath cardTextureZNeg_=SdfAssetPath ())
```

AST · строки 239–255

```
250 Инициализирует — : drawMode(drawMode_), applyDrawMode(applyDrawMode_), drawModeColor(drawModeColor_), cardGeometry(cardGeometry_), cardTextureXPos(cardTextureXPos_), cardTextureYPos(cardTextureYPos_), cardTextureZPos(cardTextureZPos_), cardTextureXNeg(cardTextureXNeg_), cardTextureYNeg(cardTextureYNeg_), cardTextureZNeg(cardTextureZNeg_)
255 Пустое тело функции.
```

<a id="sym-772537"></a>

## HdModelDrawMode::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 257 · function

```
bool HdModelDrawMode::operator ==(HdModelDrawMode const & rhs) const
```

AST · строки 257–268

```
258 Возвращает drawMode == rhs.drawMode && applyDrawMode == rhs.applyDrawMode && drawModeColor == rhs.drawModeColor && cardGeometry == rhs.cardGeometry && cardTextureXPos == rhs.cardTextureXPos && cardTextureYPos == rhs.cardTextureYPos && cardTextureZPos == rhs.cardTextureZPos && cardTextureXNeg == rhs.cardTextureXNeg && cardTextureYNeg == rhs.cardTextureYNeg && cardTextureZNeg == rhs.cardTextureZNeg
```

<a id="sym-772538"></a>

## HdModelDrawMode::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 269 · function

```
bool HdModelDrawMode::operator !=(HdModelDrawMode const & rhs) const
```

AST · строки 269–271

```
270 Возвращает !(*this == rhs)
```

<a id="sym-772539"></a>

## HdExtComputationPrimvarDescriptor::HdExtComputationPrimvarDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 288 · function

```
HdExtComputationPrimvarDescriptor::HdExtComputationPrimvarDescriptor()
```

AST · строки 288–288

```
288 Пустое тело функции.
```

<a id="sym-772540"></a>

## HdExtComputationPrimvarDescriptor::HdExtComputationPrimvarDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 289 · function

```
HdExtComputationPrimvarDescriptor::HdExtComputationPrimvarDescriptor(TfToken const & name_,HdInterpolation interp_,TfToken const & role_,SdfPath const & sourceComputationId_,TfToken const & sourceComputationOutputName_,HdTupleType const & valueType_)
```

AST · строки 289–300

```
296 Инициализирует — : HdPrimvarDescriptor(name_, interp_, role_, false) , sourceComputationId(sourceComputationId_) , sourceComputationOutputName(sourceComputationOutputName_) , valueType(valueType_)
300 Пустое тело функции.
```

<a id="sym-772541"></a>

## HdExtComputationPrimvarDescriptor::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 301 · function

```
bool HdExtComputationPrimvarDescriptor::operator ==(HdExtComputationPrimvarDescriptor const & rhs) const
```

AST · строки 301–306

```
302 Возвращает HdPrimvarDescriptor::operator==(rhs) && sourceComputationId == rhs.sourceComputationId && sourceComputationOutputName == rhs.sourceComputationOutputName && valueType == rhs.valueType
```

<a id="sym-772542"></a>

## HdExtComputationPrimvarDescriptor::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 307 · function

```
bool HdExtComputationPrimvarDescriptor::operator !=(HdExtComputationPrimvarDescriptor const & rhs) const
```

AST · строки 307–309

```
308 Возвращает !(*this == rhs)
```

<a id="sym-772543"></a>

## HdExtComputationInputDescriptor::HdExtComputationInputDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 328 · function

```
HdExtComputationInputDescriptor::HdExtComputationInputDescriptor()
```

AST · строки 328–328

```
328 Пустое тело функции.
```

<a id="sym-772544"></a>

## HdExtComputationInputDescriptor::HdExtComputationInputDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 329 · function

```
HdExtComputationInputDescriptor::HdExtComputationInputDescriptor(TfToken const & name_,SdfPath const & sourceComputationId_,TfToken const & sourceComputationOutputName_)
```

AST · строки 329–335

```
333 Инициализирует — : name(name_), sourceComputationId(sourceComputationId_) , sourceComputationOutputName(sourceComputationOutputName_)
335 Пустое тело функции.
```

<a id="sym-772545"></a>

## HdExtComputationInputDescriptor::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 337 · function

```
bool HdExtComputationInputDescriptor::operator ==(HdExtComputationInputDescriptor const & rhs) const
```

AST · строки 337–341

```
338 Возвращает name == rhs.name && sourceComputationId == rhs.sourceComputationId && sourceComputationOutputName == rhs.sourceComputationOutputName
```

<a id="sym-772546"></a>

## HdExtComputationInputDescriptor::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 342 · function

```
bool HdExtComputationInputDescriptor::operator !=(HdExtComputationInputDescriptor const & rhs) const
```

AST · строки 342–344

```
343 Возвращает !(*this == rhs)
```

<a id="sym-772547"></a>

## HdExtComputationOutputDescriptor::HdExtComputationOutputDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 360 · function

```
HdExtComputationOutputDescriptor::HdExtComputationOutputDescriptor()
```

AST · строки 360–360

```
360 Пустое тело функции.
```

<a id="sym-772548"></a>

## HdExtComputationOutputDescriptor::HdExtComputationOutputDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 361 · function

```
HdExtComputationOutputDescriptor::HdExtComputationOutputDescriptor(TfToken const & name_,HdTupleType const & valueType_)
```

AST · строки 361–365

```
364 Инициализирует — : name(name_), valueType(valueType_)
365 Пустое тело функции.
```

<a id="sym-772549"></a>

## HdExtComputationOutputDescriptor::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 367 · function

```
bool HdExtComputationOutputDescriptor::operator ==(HdExtComputationOutputDescriptor const & rhs) const
```

AST · строки 367–370

```
368 Возвращает name == rhs.name && valueType == rhs.valueType
```

<a id="sym-772550"></a>

## HdExtComputationOutputDescriptor::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 371 · function

```
bool HdExtComputationOutputDescriptor::operator !=(HdExtComputationOutputDescriptor const & rhs) const
```

AST · строки 371–373

```
372 Возвращает !(*this == rhs)
```

<a id="sym-772551"></a>

## HdVolumeFieldDescriptor::HdVolumeFieldDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 388 · function

```
HdVolumeFieldDescriptor::HdVolumeFieldDescriptor()
```

AST · строки 388–388

```
388 Пустое тело функции.
```

<a id="sym-772552"></a>

## HdVolumeFieldDescriptor::HdVolumeFieldDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 389 · function

```
HdVolumeFieldDescriptor::HdVolumeFieldDescriptor(TfToken const & fieldName_,TfToken const & fieldPrimType_,SdfPath const & fieldId_)
```

AST · строки 389–394

```
393 Инициализирует — : fieldName(fieldName_), fieldPrimType(fieldPrimType_), fieldId(fieldId_)
394 Пустое тело функции.
```

<a id="sym-772553"></a>

## HdSceneDelegate::HdSceneDelegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 408 · prototype

```
HD_API HdSceneDelegate::HdSceneDelegate(HdRenderIndex * parentIndex,SdfPath const & delegateID)
```

Реализация для этой записи пока не установлена.

<a id="sym-772554"></a>

## HdSceneDelegate::~HdSceneDelegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 412 · prototype

```
HD_API HdSceneDelegate::~HdSceneDelegate()
```

Реализация для этой записи пока не установлена.

<a id="sym-772555"></a>

## HdSceneDelegate::GetRenderIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 415 · function

```
HdRenderIndex & HdSceneDelegate::GetRenderIndex()
```

Границы Ctags · строки 415–415

```
415 Возвращает *_index
```

<a id="sym-772556"></a>

## HdSceneDelegate::GetDelegateID

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 421 · function

```
SdfPath const & HdSceneDelegate::GetDelegateID() const
```

Границы Ctags · строки 421–421

```
421 Возвращает _delegateID
```

<a id="sym-772557"></a>

## HdSceneDelegate::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 425 · prototype

```
HD_API void HdSceneDelegate::Sync(HdSyncRequestVector * request)
```

Реализация для этой записи пока не установлена.

<a id="sym-772558"></a>

## HdSceneDelegate::PostSyncCleanup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 430 · prototype

```
HD_API void HdSceneDelegate::PostSyncCleanup()
```

Реализация для этой записи пока не установлена.

<a id="sym-772559"></a>

## HdSceneDelegate::IsEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 438 · prototype

```
HD_API bool HdSceneDelegate::IsEnabled(TfToken const & option) const
```

Реализация для этой записи пока не установлена.

<a id="sym-772560"></a>

## HdSceneDelegate::GetMeshTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 447 · prototype

```
HD_API HdMeshTopology HdSceneDelegate::GetMeshTopology(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772561"></a>

## HdSceneDelegate::GetBasisCurvesTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 451 · prototype

```
HD_API HdBasisCurvesTopology HdSceneDelegate::GetBasisCurvesTopology(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772562"></a>

## HdSceneDelegate::GetSubdivTags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 455 · prototype

```
HD_API PxOsdSubdivTags HdSceneDelegate::GetSubdivTags(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772563"></a>

## HdSceneDelegate::GetExtent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 466 · prototype

```
HD_API GfRange3d HdSceneDelegate::GetExtent(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772564"></a>

## HdSceneDelegate::GetTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 470 · prototype

```
HD_API GfMatrix4d HdSceneDelegate::GetTransform(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772565"></a>

## HdSceneDelegate::GetVisible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 474 · prototype

```
HD_API bool HdSceneDelegate::GetVisible(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772566"></a>

## HdSceneDelegate::GetDoubleSided

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 478 · prototype

```
HD_API bool HdSceneDelegate::GetDoubleSided(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772567"></a>

## HdSceneDelegate::GetCullStyle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 482 · prototype

```
HD_API HdCullStyle HdSceneDelegate::GetCullStyle(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772568"></a>

## HdSceneDelegate::GetShadingStyle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 486 · prototype

```
HD_API VtValue HdSceneDelegate::GetShadingStyle(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772569"></a>

## HdSceneDelegate::GetDisplayStyle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 490 · prototype

```
HD_API HdDisplayStyle HdSceneDelegate::GetDisplayStyle(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772570"></a>

## HdSceneDelegate::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 494 · prototype

```
HD_API VtValue HdSceneDelegate::Get(SdfPath const & id,TfToken const & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-772571"></a>

## HdSceneDelegate::GetIndexedPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 501 · prototype

```
HD_API VtValue HdSceneDelegate::GetIndexedPrimvar(SdfPath const & id,TfToken const & key,VtIntArray * outIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-772572"></a>

## HdSceneDelegate::GetReprSelector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 507 · prototype

```
HD_API HdReprSelector HdSceneDelegate::GetReprSelector(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772573"></a>

## HdSceneDelegate::GetRenderTag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 512 · prototype

```
HD_API TfToken HdSceneDelegate::GetRenderTag(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772574"></a>

## HdSceneDelegate::GetCategories

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 517 · prototype

```
HD_API VtArray<TfToken> HdSceneDelegate::GetCategories(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772575"></a>

## HdSceneDelegate::GetInstanceCategories

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 522 · prototype

```
HD_API std::vector<VtArray<TfToken>> HdSceneDelegate::GetInstanceCategories(SdfPath const & instancerId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772576"></a>

## HdSceneDelegate::GetCoordSysBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 526 · prototype

```
HD_API HdIdVectorSharedPtr HdSceneDelegate::GetCoordSysBindings(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772577"></a>

## HdSceneDelegate::GetModelDrawMode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 530 · prototype

```
HD_API HdModelDrawMode HdSceneDelegate::GetModelDrawMode(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772578"></a>

## HdSceneDelegate::SampleTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 553 · prototype

```
HD_API size_t HdSceneDelegate::SampleTransform(SdfPath const & id,size_t maxSampleCount,float * sampleTimes,GfMatrix4d * sampleValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-772579"></a>

## HdSceneDelegate::SampleTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 563 · prototype

```
HD_API size_t HdSceneDelegate::SampleTransform(SdfPath const & id,float startTime,float endTime,size_t maxSampleCount,float * sampleTimes,GfMatrix4d * sampleValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-772580"></a>

## HdSceneDelegate::SampleTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 575 · prototype

```
void HdSceneDelegate::SampleTransform(SdfPath const & id,HdTimeSampleArray<GfMatrix4d,CAPACITY> * sa)
```

[Разбор связанной реализации](symbols-0773.md#sym-772622)

<a id="sym-772581"></a>

## HdSceneDelegate::SampleTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 584 · prototype

```
void HdSceneDelegate::SampleTransform(SdfPath const & id,float startTime,float endTime,HdTimeSampleArray<GfMatrix4d,CAPACITY> * sa)
```

[Разбор связанной реализации](symbols-0773.md#sym-772623)

<a id="sym-772582"></a>

## HdSceneDelegate::SampleInstancerTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 606 · prototype

```
HD_API size_t HdSceneDelegate::SampleInstancerTransform(SdfPath const & instancerId,size_t maxSampleCount,float * sampleTimes,GfMatrix4d * sampleValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-772583"></a>

## HdSceneDelegate::SampleInstancerTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 616 · prototype

```
HD_API size_t HdSceneDelegate::SampleInstancerTransform(SdfPath const & instancerId,float startTime,float endTime,size_t maxSampleCount,float * sampleTimes,GfMatrix4d * sampleValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-772584"></a>

## HdSceneDelegate::SampleInstancerTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 629 · prototype

```
void HdSceneDelegate::SampleInstancerTransform(SdfPath const & instancerId,HdTimeSampleArray<GfMatrix4d,CAPACITY> * sa)
```

[Разбор связанной реализации](symbols-0773.md#sym-772624)

<a id="sym-772585"></a>

## HdSceneDelegate::SampleInstancerTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 638 · prototype

```
void HdSceneDelegate::SampleInstancerTransform(SdfPath const & instancerId,float startTime,float endTime,HdTimeSampleArray<GfMatrix4d,CAPACITY> * sa)
```

[Разбор связанной реализации](symbols-0773.md#sym-772625)

<a id="sym-772586"></a>

## HdSceneDelegate::SamplePrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 668 · prototype

```
HD_API size_t HdSceneDelegate::SamplePrimvar(SdfPath const & id,TfToken const & key,size_t maxSampleCount,float * sampleTimes,VtValue * sampleValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-772587"></a>

## HdSceneDelegate::SamplePrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 679 · prototype

```
HD_API size_t HdSceneDelegate::SamplePrimvar(SdfPath const & id,TfToken const & key,float startTime,float endTime,size_t maxSampleCount,float * sampleTimes,VtValue * sampleValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-772588"></a>

## HdSceneDelegate::SamplePrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 692 · prototype

```
void HdSceneDelegate::SamplePrimvar(SdfPath const & id,TfToken const & key,HdTimeSampleArray<VtValue,CAPACITY> * sa)
```

[Разбор связанной реализации](symbols-0773.md#sym-772626)

<a id="sym-772589"></a>

## HdSceneDelegate::SamplePrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 702 · prototype

```
void HdSceneDelegate::SamplePrimvar(SdfPath const & id,TfToken const & key,float startTime,float endTime,HdTimeSampleArray<VtValue,CAPACITY> * sa)
```

[Разбор связанной реализации](symbols-0773.md#sym-772627)

<a id="sym-772590"></a>

## HdSceneDelegate::SampleIndexedPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 715 · prototype

```
HD_API size_t HdSceneDelegate::SampleIndexedPrimvar(SdfPath const & id,TfToken const & key,size_t maxSampleCount,float * sampleTimes,VtValue * sampleValues,VtIntArray * sampleIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-772591"></a>

## HdSceneDelegate::SampleIndexedPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 727 · prototype

```
HD_API size_t HdSceneDelegate::SampleIndexedPrimvar(SdfPath const & id,TfToken const & key,float startTime,float endTime,size_t maxSampleCount,float * sampleTimes,VtValue * sampleValues,VtIntArray * sampleIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-772592"></a>

## HdSceneDelegate::SampleIndexedPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 742 · prototype

```
void HdSceneDelegate::SampleIndexedPrimvar(SdfPath const & id,TfToken const & key,HdIndexedTimeSampleArray<VtValue,CAPACITY> * sa)
```

[Разбор связанной реализации](symbols-0773.md#sym-772628)

<a id="sym-772593"></a>

## HdSceneDelegate::SampleIndexedPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 752 · prototype

```
void HdSceneDelegate::SampleIndexedPrimvar(SdfPath const & id,TfToken const & key,float startTime,float endTime,HdIndexedTimeSampleArray<VtValue,CAPACITY> * sa)
```

[Разбор связанной реализации](symbols-0773.md#sym-772629)

<a id="sym-772594"></a>

## HdSceneDelegate::GetInstanceIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 775 · prototype

```
HD_API VtIntArray HdSceneDelegate::GetInstanceIndices(SdfPath const & instancerId,SdfPath const & prototypeId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772595"></a>

## HdSceneDelegate::GetInstancerTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 780 · prototype

```
HD_API GfMatrix4d HdSceneDelegate::GetInstancerTransform(SdfPath const & instancerId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772596"></a>

## HdSceneDelegate::GetInstancerId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 784 · prototype

```
HD_API SdfPath HdSceneDelegate::GetInstancerId(SdfPath const & primId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772597"></a>

## HdSceneDelegate::GetInstancerPrototypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 791 · prototype

```
HD_API SdfPathVector HdSceneDelegate::GetInstancerPrototypes(SdfPath const & instancerId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772598"></a>

## HdSceneDelegate::GetScenePrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 802 · prototype

```
HD_API SdfPath HdSceneDelegate::GetScenePrimPath(SdfPath const & rprimId,int instanceIndex,HdInstancerContext * instancerContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-772599"></a>

## HdSceneDelegate::GetScenePrimPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 812 · prototype

```
HD_API SdfPathVector HdSceneDelegate::GetScenePrimPaths(SdfPath const & rprimId,std::vector<int> instanceIndices,std::vector<HdInstancerContext> * instancerContexts=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-772600"></a>

## HdSceneDelegate::GetMaterialId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 822 · prototype

```
HD_API SdfPath HdSceneDelegate::GetMaterialId(SdfPath const & rprimId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772601"></a>

## HdSceneDelegate::GetMaterialResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 827 · prototype

```
HD_API VtValue HdSceneDelegate::GetMaterialResource(SdfPath const & materialId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772602"></a>

## HdSceneDelegate::GetRenderBufferDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 835 · prototype

```
HD_API HdRenderBufferDescriptor HdSceneDelegate::GetRenderBufferDescriptor(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772603"></a>

## HdSceneDelegate::GetLightParamValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 843 · prototype

```
HD_API VtValue HdSceneDelegate::GetLightParamValue(SdfPath const & id,TfToken const & paramName)
```

Реализация для этой записи пока не установлена.

<a id="sym-772604"></a>

## HdSceneDelegate::GetCameraParamValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 853 · prototype

```
HD_API VtValue HdSceneDelegate::GetCameraParamValue(SdfPath const & cameraId,TfToken const & paramName)
```

Реализация для этой записи пока не установлена.

<a id="sym-772605"></a>

## HdSceneDelegate::GetVolumeFieldDescriptors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 862 · prototype

```
HD_API HdVolumeFieldDescriptorVector HdSceneDelegate::GetVolumeFieldDescriptors(SdfPath const & volumeId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772606"></a>

## HdSceneDelegate::GetExtComputationSceneInputNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 877 · prototype

```
HD_API TfTokenVector HdSceneDelegate::GetExtComputationSceneInputNames(SdfPath const & computationId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772607"></a>

## HdSceneDelegate::GetExtComputationInputDescriptors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 886 · prototype

```
HD_API HdExtComputationInputDescriptorVector HdSceneDelegate::GetExtComputationInputDescriptors(SdfPath const & computationId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772608"></a>

## HdSceneDelegate::GetExtComputationOutputDescriptors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 894 · prototype

```
HD_API HdExtComputationOutputDescriptorVector HdSceneDelegate::GetExtComputationOutputDescriptors(SdfPath const & computationId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772609"></a>

## HdSceneDelegate::GetExtComputationPrimvarDescriptors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 906 · prototype

```
HD_API HdExtComputationPrimvarDescriptorVector HdSceneDelegate::GetExtComputationPrimvarDescriptors(SdfPath const & id,HdInterpolation interpolationMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-772610"></a>

## HdSceneDelegate::GetExtComputationInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 912 · prototype

```
HD_API VtValue HdSceneDelegate::GetExtComputationInput(SdfPath const & computationId,TfToken const & input)
```

Реализация для этой записи пока не установлена.

<a id="sym-772611"></a>

## HdSceneDelegate::SampleExtComputationInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 923 · prototype

```
HD_API size_t HdSceneDelegate::SampleExtComputationInput(SdfPath const & computationId,TfToken const & input,size_t maxSampleCount,float * sampleTimes,VtValue * sampleValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-772612"></a>

## HdSceneDelegate::SampleExtComputationInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 933 · prototype

```
HD_API size_t HdSceneDelegate::SampleExtComputationInput(SdfPath const & computationId,TfToken const & input,float startTime,float endTime,size_t maxSampleCount,float * sampleTimes,VtValue * sampleValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-772613"></a>

## HdSceneDelegate::SampleExtComputationInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 946 · prototype

```
void HdSceneDelegate::SampleExtComputationInput(SdfPath const & computationId,TfToken const & input,HdTimeSampleArray<VtValue,CAPACITY> * sa)
```

[Разбор связанной реализации](symbols-0773.md#sym-772630)

Комментарий исходника

```
Convenience form of SampleExtComputationInput() that takes an
HdTimeSampleArray.
Returns the union of the authored samples and the boundaries
of the current camera shutter interval.
```

<a id="sym-772614"></a>

## HdSceneDelegate::SampleExtComputationInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 955 · prototype

```
void HdSceneDelegate::SampleExtComputationInput(SdfPath const & computationId,TfToken const & input,float startTime,float endTime,HdTimeSampleArray<VtValue,CAPACITY> * sa)
```

[Разбор связанной реализации](symbols-0773.md#sym-772631)

Комментарий исходника

```
Convenience form of SampleExtComputationInput() that takes an
HdTimeSampleArray.
Returns the union of the authored samples and the boundaries
of the current camera shutter interval.
```

<a id="sym-772615"></a>

## HdSceneDelegate::GetExtComputationKernel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 965 · prototype

```
HD_API std::string HdSceneDelegate::GetExtComputationKernel(SdfPath const & computationId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772616"></a>

## HdSceneDelegate::InvokeExtComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 978 · prototype

```
HD_API void HdSceneDelegate::InvokeExtComputation(SdfPath const & computationId,HdExtComputationContext * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-772617"></a>

## HdSceneDelegate::GetPrimvarDescriptors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 988 · prototype

```
HD_API HdPrimvarDescriptorVector HdSceneDelegate::GetPrimvarDescriptors(SdfPath const & id,HdInterpolation interpolation)
```

Реализация для этой записи пока не установлена.

<a id="sym-772618"></a>

## HdSceneDelegate::GetTaskRenderTags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 994 · prototype

```
HD_API TfTokenVector HdSceneDelegate::GetTaskRenderTags(SdfPath const & taskId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772619"></a>

## HdSceneDelegate::HdSceneDelegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 1000 · prototype

```
HdSceneDelegate::HdSceneDelegate()
```

Явное объявление · строки 1000–1000

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-772620"></a>

## HdSceneDelegate::HdSceneDelegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 1001 · prototype

```
HdSceneDelegate::HdSceneDelegate(HdSceneDelegate &)
```

Явное объявление · строки 1001–1001

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-772621"></a>

## HdSceneDelegate::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 1002 · prototype

```
HdSceneDelegate & HdSceneDelegate::operator =(HdSceneDelegate &)
```

Явное объявление · строки 1002–1002

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-772622"></a>

## HdSceneDelegate::SampleTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 1007 · function

```
void HdSceneDelegate::SampleTransform(SdfPath const & id,HdTimeSampleArray<GfMatrix4d,CAPACITY> * sa)
```

AST · строки 1007–1024

```
1009 Объявляет — size_t authoredSamples = SampleTransform(id, CAPACITY, sa->times.data(), sa->values.data());
1011 Если (authoredSamples > CAPACITY)
1012   Вызывает sa->Resize(authoredSamples)
1013   Объявляет — size_t authoredSamplesSecondAttempt = SampleTransform( id, authoredSamples, sa->times.data(), sa->values.data());
1021   Вызывает TF_VERIFY(authoredSamples == authoredSamplesSecondAttempt)
1023 Записывает в sa->count значение authoredSamples
```

<a id="sym-772623"></a>

## HdSceneDelegate::SampleTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 1028 · function

```
void HdSceneDelegate::SampleTransform(SdfPath const & id,float startTime,float endTime,HdTimeSampleArray<GfMatrix4d,CAPACITY> * sa)
```

AST · строки 1028–1050

```
1032 Объявляет — size_t authoredSamples = SampleTransform(id, startTime, endTime, CAPACITY, sa->times.data(), sa->values.data());
1035 Если (authoredSamples > CAPACITY)
1036   Вызывает sa->Resize(authoredSamples)
1037   Объявляет — size_t authoredSamplesSecondAttempt = SampleTransform( id, startTime, endTime, authoredSamples, sa->times.data(), sa->values.data());
1047   Вызывает TF_VERIFY(authoredSamples == authoredSamplesSecondAttempt)
1049 Записывает в sa->count значение authoredSamples
```

<a id="sym-772624"></a>

## HdSceneDelegate::SampleInstancerTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 1054 · function

```
void HdSceneDelegate::SampleInstancerTransform(SdfPath const & instancerId,HdTimeSampleArray<GfMatrix4d,CAPACITY> * sa)
```

AST · строки 1054–1076

```
1057 Объявляет — size_t authoredSamples = SampleInstancerTransform( instancerId, CAPACITY, sa->times.data(), sa->values.data());
1063 Если (authoredSamples > CAPACITY)
1064   Вызывает sa->Resize(authoredSamples)
1065   Объявляет — size_t authoredSamplesSecondAttempt = SampleInstancerTransform( instancerId, authoredSamples, sa->times.data(), sa->values.data());
1073   Вызывает TF_VERIFY(authoredSamples == authoredSamplesSecondAttempt)
1075 Записывает в sa->count значение authoredSamples
```

<a id="sym-772625"></a>

## HdSceneDelegate::SampleInstancerTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 1080 · function

```
void HdSceneDelegate::SampleInstancerTransform(SdfPath const & instancerId,float startTime,float endTime,HdTimeSampleArray<GfMatrix4d,CAPACITY> * sa)
```

AST · строки 1080–1107

```
1084 Объявляет — size_t authoredSamples = SampleInstancerTransform( instancerId, startTime, endTime, CAPACITY, sa->times.data(), sa->values.data());
1092 Если (authoredSamples > CAPACITY)
1093   Вызывает sa->Resize(authoredSamples)
1094   Объявляет — size_t authoredSamplesSecondAttempt = SampleInstancerTransform( instancerId, startTime, endTime, authoredSamples, sa->times.data(), sa->values.data());
1104   Вызывает TF_VERIFY(authoredSamples == authoredSamplesSecondAttempt)
1106 Записывает в sa->count значение authoredSamples
```

<a id="sym-772626"></a>

## HdSceneDelegate::SamplePrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 1111 · function

```
void HdSceneDelegate::SamplePrimvar(SdfPath const & id,TfToken const & key,HdTimeSampleArray<VtValue,CAPACITY> * sa)
```

AST · строки 1111–1135

```
1114 Объявляет — size_t authoredSamples = SamplePrimvar( id, key, CAPACITY, sa->times.data(), sa->values.data());
1121 Если (authoredSamples > CAPACITY)
1122   Вызывает sa->Resize(authoredSamples)
1123   Объявляет — size_t authoredSamplesSecondAttempt = SamplePrimvar( id, key, authoredSamples, sa->times.data(), sa->values.data());
1132   Вызывает TF_VERIFY(authoredSamples == authoredSamplesSecondAttempt)
1134 Записывает в sa->count значение authoredSamples
```

<a id="sym-772627"></a>

## HdSceneDelegate::SamplePrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 1139 · function

```
void HdSceneDelegate::SamplePrimvar(SdfPath const & id,TfToken const & key,float startTime,float endTime,HdTimeSampleArray<VtValue,CAPACITY> * sa)
```

AST · строки 1139–1169

```
1144 Объявляет — size_t authoredSamples = SamplePrimvar( id, key, startTime, endTime, CAPACITY, sa->times.data(), sa->values.data());
1153 Если (authoredSamples > CAPACITY)
1154   Вызывает sa->Resize(authoredSamples)
1155   Объявляет — size_t authoredSamplesSecondAttempt = SamplePrimvar( id, key, startTime, endTime, authoredSamples, sa->times.data(), sa->values.data());
1166   Вызывает TF_VERIFY(authoredSamples == authoredSamplesSecondAttempt)
1168 Записывает в sa->count значение authoredSamples
```

<a id="sym-772628"></a>

## HdSceneDelegate::SampleIndexedPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 1173 · function

```
void HdSceneDelegate::SampleIndexedPrimvar(SdfPath const & id,TfToken const & key,HdIndexedTimeSampleArray<VtValue,CAPACITY> * sa)
```

AST · строки 1173–1199

```
1176 Объявляет — size_t authoredSamples = SampleIndexedPrimvar( id, key, CAPACITY, sa->times.data(), sa->values.data(), sa->indices.data());
1184 Если (authoredSamples > CAPACITY)
1185   Вызывает sa->Resize(authoredSamples)
1186   Объявляет — size_t authoredSamplesSecondAttempt = SampleIndexedPrimvar( id, key, authoredSamples, sa->times.data(), sa->values.data(), sa->indices.data());
1196   Вызывает TF_VERIFY(authoredSamples == authoredSamplesSecondAttempt)
1198 Записывает в sa->count значение authoredSamples
```

<a id="sym-772629"></a>

## HdSceneDelegate::SampleIndexedPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 1203 · function

```
void HdSceneDelegate::SampleIndexedPrimvar(SdfPath const & id,TfToken const & key,float startTime,float endTime,HdIndexedTimeSampleArray<VtValue,CAPACITY> * sa)
```

AST · строки 1203–1235

```
1208 Объявляет — size_t authoredSamples = SampleIndexedPrimvar( id, key, startTime, endTime, CAPACITY, sa->times.data(), sa->values.data(), sa->indices.data());
1218 Если (authoredSamples > CAPACITY)
1219   Вызывает sa->Resize(authoredSamples)
1220   Объявляет — size_t authoredSamplesSecondAttempt = SampleIndexedPrimvar( id, key, startTime, endTime, authoredSamples, sa->times.data(), sa->values.data(), sa->indices.data());
1232   Вызывает TF_VERIFY(authoredSamples == authoredSamplesSecondAttempt)
1234 Записывает в sa->count значение authoredSamples
```

<a id="sym-772630"></a>

## HdSceneDelegate::SampleExtComputationInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 1239 · function

```
void HdSceneDelegate::SampleExtComputationInput(SdfPath const & computationId,TfToken const & input,HdTimeSampleArray<VtValue,CAPACITY> * sa)
```

AST · строки 1239–1257

```
1243 Объявляет — size_t authoredSamples = SampleExtComputationInput( computationId, input, CAPACITY, sa->times.data(), sa->values.data());
1247 Если (authoredSamples > CAPACITY)
1248   Вызывает sa->Resize(authoredSamples)
1249   Объявляет — size_t authoredSamplesSecondAttempt = SampleExtComputationInput( computationId, input, authoredSamples, sa->times.data(), sa->values.data());
1254   Вызывает TF_VERIFY(authoredSamples == authoredSamplesSecondAttempt)
1256 Записывает в sa->count значение authoredSamples
```

<a id="sym-772631"></a>

## HdSceneDelegate::SampleExtComputationInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneDelegate.h, строка 1261 · function

```
void HdSceneDelegate::SampleExtComputationInput(SdfPath const & computationId,TfToken const & input,float startTime,float endTime,HdTimeSampleArray<VtValue,CAPACITY> * sa)
```

AST · строки 1261–1281

```
1267 Объявляет — size_t authoredSamples = SampleExtComputationInput( computationId, input, startTime, endTime, CAPACITY, sa->times.data(), sa->values.data());
1271 Если (authoredSamples > CAPACITY)
1272   Вызывает sa->Resize(authoredSamples)
1273   Объявляет — size_t authoredSamplesSecondAttempt = SampleExtComputationInput( computationId, input, startTime, endTime, authoredSamples, sa->times.data(), sa->values.data());
1278   Вызывает TF_VERIFY(authoredSamples == authoredSamplesSecondAttempt)
1280 Записывает в sa->count значение authoredSamples
```

<a id="sym-772632"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 48 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdSceneGlobalsSchemaTokens,HD_API,HD_SCENE_GLOBALS_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-772633"></a>

## HdSceneGlobalsSchema::HdSceneGlobalsSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 75 · function

```
HdSceneGlobalsSchema::HdSceneGlobalsSchema(HdContainerDataSourceHandle container)
```

AST · строки 75–76

```
76 Инициализирует — : HdSchema(container)
76 Пустое тело функции.
```

<a id="sym-772634"></a>

## HdSceneGlobalsSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 84 · prototype

```
HD_API HdSceneGlobalsSchema HdSceneGlobalsSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-772635"></a>

## HdSceneGlobalsSchema::GetFromSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 99 · prototype

```
HD_API HdSceneGlobalsSchema HdSceneGlobalsSchema::GetFromSceneIndex(const HdSceneIndexBaseRefPtr & si)
```

Реализация для этой записи пока не установлена.

<a id="sym-772636"></a>

## HdSceneGlobalsSchema::GetDefaultPrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 105 · function

```
const SdfPath & HdSceneGlobalsSchema::GetDefaultPrimPath()
```

Возвращает результат SdfPath::AbsoluteRootPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–107

```
106 Возвращает SdfPath::AbsoluteRootPath()
```

<a id="sym-772637"></a>

## HdSceneGlobalsSchema::GetPrimaryCameraPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 115 · prototype

```
HD_API HdPathDataSourceHandle HdSceneGlobalsSchema::GetPrimaryCameraPrim() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772638"></a>

## HdSceneGlobalsSchema::GetActiveRenderPassPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 118 · prototype

```
HD_API HdPathDataSourceHandle HdSceneGlobalsSchema::GetActiveRenderPassPrim() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772639"></a>

## HdSceneGlobalsSchema::GetActiveRenderSettingsPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 121 · prototype

```
HD_API HdPathDataSourceHandle HdSceneGlobalsSchema::GetActiveRenderSettingsPrim() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772640"></a>

## HdSceneGlobalsSchema::GetStartTimeCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 124 · prototype

```
HD_API HdDoubleDataSourceHandle HdSceneGlobalsSchema::GetStartTimeCode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772641"></a>

## HdSceneGlobalsSchema::GetEndTimeCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 127 · prototype

```
HD_API HdDoubleDataSourceHandle HdSceneGlobalsSchema::GetEndTimeCode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772642"></a>

## HdSceneGlobalsSchema::GetTimeCodesPerSecond

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 130 · prototype

```
HD_API HdDoubleDataSourceHandle HdSceneGlobalsSchema::GetTimeCodesPerSecond() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772643"></a>

## HdSceneGlobalsSchema::GetCurrentFrame

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 133 · prototype

```
HD_API HdDoubleDataSourceHandle HdSceneGlobalsSchema::GetCurrentFrame() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772644"></a>

## HdSceneGlobalsSchema::GetSceneStateId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 136 · prototype

```
HD_API HdIntDataSourceHandle HdSceneGlobalsSchema::GetSceneStateId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772645"></a>

## HdSceneGlobalsSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 146 · prototype

```
HD_API const TfToken & HdSceneGlobalsSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-772646"></a>

## HdSceneGlobalsSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 151 · prototype

```
HD_API const HdDataSourceLocator & HdSceneGlobalsSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772647"></a>

## HdSceneGlobalsSchema::GetPrimaryCameraPrimLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 166 · prototype

```
HD_API const HdDataSourceLocator & HdSceneGlobalsSchema::GetPrimaryCameraPrimLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772648"></a>

## HdSceneGlobalsSchema::GetActiveRenderPassPrimLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 170 · prototype

```
HD_API const HdDataSourceLocator & HdSceneGlobalsSchema::GetActiveRenderPassPrimLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772649"></a>

## HdSceneGlobalsSchema::GetActiveRenderSettingsPrimLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 174 · prototype

```
HD_API const HdDataSourceLocator & HdSceneGlobalsSchema::GetActiveRenderSettingsPrimLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772650"></a>

## HdSceneGlobalsSchema::GetStartTimeCodeLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 178 · prototype

```
HD_API const HdDataSourceLocator & HdSceneGlobalsSchema::GetStartTimeCodeLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772651"></a>

## HdSceneGlobalsSchema::GetEndTimeCodeLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 182 · prototype

```
HD_API const HdDataSourceLocator & HdSceneGlobalsSchema::GetEndTimeCodeLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772652"></a>

## HdSceneGlobalsSchema::GetTimeCodesPerSecondLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 186 · prototype

```
HD_API const HdDataSourceLocator & HdSceneGlobalsSchema::GetTimeCodesPerSecondLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772653"></a>

## HdSceneGlobalsSchema::GetCurrentFrameLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 190 · prototype

```
HD_API const HdDataSourceLocator & HdSceneGlobalsSchema::GetCurrentFrameLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772654"></a>

## HdSceneGlobalsSchema::GetSceneStateIdLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 194 · prototype

```
HD_API const HdDataSourceLocator & HdSceneGlobalsSchema::GetSceneStateIdLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772655"></a>

## HdSceneGlobalsSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 209 · prototype

```
HD_API HdContainerDataSourceHandle HdSceneGlobalsSchema::BuildRetained(const HdPathDataSourceHandle & primaryCameraPrim,const HdPathDataSourceHandle & activeRenderPassPrim,const HdPathDataSourceHandle & activeRenderSettingsPrim,const HdDoubleDataSourceHandle & startTimeCode,const HdDoubleDataSourceHandle & endTimeCode,const HdDoubleDataSourceHandle & timeCodesPerSecond,const HdDoubleDataSourceHandle & currentFrame,const HdIntDataSourceHandle & sceneStateId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772656"></a>

## HdSceneGlobalsSchema::Builder::SetPrimaryCameraPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 230 · prototype

```
HD_API Builder & HdSceneGlobalsSchema::Builder::SetPrimaryCameraPrim(const HdPathDataSourceHandle & primaryCameraPrim)
```

Реализация для этой записи пока не установлена.

<a id="sym-772657"></a>

## HdSceneGlobalsSchema::Builder::SetActiveRenderPassPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 233 · prototype

```
HD_API Builder & HdSceneGlobalsSchema::Builder::SetActiveRenderPassPrim(const HdPathDataSourceHandle & activeRenderPassPrim)
```

Реализация для этой записи пока не установлена.

<a id="sym-772658"></a>

## HdSceneGlobalsSchema::Builder::SetActiveRenderSettingsPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 236 · prototype

```
HD_API Builder & HdSceneGlobalsSchema::Builder::SetActiveRenderSettingsPrim(const HdPathDataSourceHandle & activeRenderSettingsPrim)
```

Реализация для этой записи пока не установлена.

<a id="sym-772659"></a>

## HdSceneGlobalsSchema::Builder::SetStartTimeCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 239 · prototype

```
HD_API Builder & HdSceneGlobalsSchema::Builder::SetStartTimeCode(const HdDoubleDataSourceHandle & startTimeCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-772660"></a>

## HdSceneGlobalsSchema::Builder::SetEndTimeCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 242 · prototype

```
HD_API Builder & HdSceneGlobalsSchema::Builder::SetEndTimeCode(const HdDoubleDataSourceHandle & endTimeCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-772661"></a>

## HdSceneGlobalsSchema::Builder::SetTimeCodesPerSecond

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 245 · prototype

```
HD_API Builder & HdSceneGlobalsSchema::Builder::SetTimeCodesPerSecond(const HdDoubleDataSourceHandle & timeCodesPerSecond)
```

Реализация для этой записи пока не установлена.

<a id="sym-772662"></a>

## HdSceneGlobalsSchema::Builder::SetCurrentFrame

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 248 · prototype

```
HD_API Builder & HdSceneGlobalsSchema::Builder::SetCurrentFrame(const HdDoubleDataSourceHandle & currentFrame)
```

Реализация для этой записи пока не установлена.

<a id="sym-772663"></a>

## HdSceneGlobalsSchema::Builder::SetSceneStateId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 251 · prototype

```
HD_API Builder & HdSceneGlobalsSchema::Builder::SetSceneStateId(const HdIntDataSourceHandle & sceneStateId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772664"></a>

## HdSceneGlobalsSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneGlobalsSchema.h, строка 256 · prototype

```
HD_API HdContainerDataSourceHandle HdSceneGlobalsSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-772665"></a>

## HdSceneIndexPrim::IsDefined

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 41 · function

```
bool HdSceneIndexPrim::IsDefined() const
```

Возвращает результат bool с аргументами dataSource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает bool(dataSource)
```

<a id="sym-772666"></a>

## HdSceneIndexPrim::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 43 · function

```
HdSceneIndexPrim::operator bool() const
```

Возвращает результат IsDefined без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 43–43

```
43 Возвращает IsDefined()
```

<a id="sym-772667"></a>

## HdSceneIndexBase::HdSceneIndexBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 57 · prototype

```
HD_API HdSceneIndexBase::HdSceneIndexBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-772668"></a>

## HdSceneIndexBase::~HdSceneIndexBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 60 · prototype

```
HD_API HdSceneIndexBase::~HdSceneIndexBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-772669"></a>

## HdSceneIndexBase::AddObserver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 73 · prototype

```
HD_API void HdSceneIndexBase::AddObserver(const HdSceneIndexObserverPtr & observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-772670"></a>

## HdSceneIndexBase::RemoveObserver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 81 · prototype

```
HD_API void HdSceneIndexBase::RemoveObserver(const HdSceneIndexObserverPtr & observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-772671"></a>

## HdSceneIndexBase::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 98 · prototype

```
HdSceneIndexPrim HdSceneIndexBase::GetPrim(const SdfPath & primPath) const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-772672"></a>

## HdSceneIndexBase::GetChildPrimPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 109 · prototype

```
SdfPathVector HdSceneIndexBase::GetChildPrimPaths(const SdfPath & primPath) const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-772673"></a>

## HdSceneIndexBase::GetDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 115 · function

```
HdDataSourceBaseHandle HdSceneIndexBase::GetDataSource(const SdfPath & primPath,const HdDataSourceLocator & locator) const
```

AST · строки 115–121

```
119 Возвращает HdContainerDataSource::Get( GetPrim(primPath).dataSource, locator)
```

<a id="sym-772674"></a>

## HdSceneIndexBase::SystemMessage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 131 · prototype

```
HD_API void HdSceneIndexBase::SystemMessage(const TfToken & messageType,const HdDataSourceBaseHandle & args)
```

Реализация для этой записи пока не установлена.

<a id="sym-772675"></a>

## HdSceneIndexBase::GetDisplayName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 144 · prototype

```
HD_API std::string HdSceneIndexBase::GetDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772676"></a>

## HdSceneIndexBase::SetDisplayName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 150 · prototype

```
HD_API void HdSceneIndexBase::SetDisplayName(const std::string & n)
```

Реализация для этой записи пока не установлена.

<a id="sym-772677"></a>

## HdSceneIndexBase::AddTag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 156 · prototype

```
HD_API void HdSceneIndexBase::AddTag(const TfToken & tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-772678"></a>

## HdSceneIndexBase::RemoveTag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 162 · prototype

```
HD_API void HdSceneIndexBase::RemoveTag(const TfToken & tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-772679"></a>

## HdSceneIndexBase::HasTag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 168 · prototype

```
HD_API bool HdSceneIndexBase::HasTag(const TfToken & tag) const
```

Реализация для этой записи пока не установлена.

<a id="sym-772680"></a>

## HdSceneIndexBase::GetTags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 174 · prototype

```
HD_API TfTokenVector HdSceneIndexBase::GetTags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772681"></a>

## HdSceneIndexBase::_SendPrimsAdded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 187 · prototype

```
HD_API void HdSceneIndexBase::_SendPrimsAdded(const HdSceneIndexObserver::AddedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-772682"></a>

## HdSceneIndexBase::_SendPrimsRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 195 · prototype

```
HD_API void HdSceneIndexBase::_SendPrimsRemoved(const HdSceneIndexObserver::RemovedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-772683"></a>

## HdSceneIndexBase::_SendPrimsDirtied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 206 · prototype

```
HD_API void HdSceneIndexBase::_SendPrimsDirtied(const HdSceneIndexObserver::DirtiedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-772684"></a>

## HdSceneIndexBase::_SendPrimsRenamed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 215 · prototype

```
HD_API void HdSceneIndexBase::_SendPrimsRenamed(const HdSceneIndexObserver::RenamedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-772685"></a>

## HdSceneIndexBase::_IsObserved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 223 · prototype

```
HD_API bool HdSceneIndexBase::_IsObserved() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772686"></a>

## HdSceneIndexBase::_SystemMessage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 228 · prototype

```
HD_API void HdSceneIndexBase::_SystemMessage(const TfToken & messageType,const HdDataSourceBaseHandle & args)
```

Реализация для этой записи пока не установлена.

<a id="sym-772687"></a>

## HdSceneIndexBase::_RemoveExpiredObservers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 233 · prototype

```
void HdSceneIndexBase::_RemoveExpiredObservers()
```

Реализация для этой записи пока не установлена.

<a id="sym-772688"></a>

## HdSceneIndexNameRegistry::HdSceneIndexNameRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 270 · prototype

```
HdSceneIndexNameRegistry::HdSceneIndexNameRegistry()
```

Явное объявление · строки 270–270

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-772689"></a>

## HdSceneIndexNameRegistry::GetInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 277 · function

```
HD_API HdSceneIndexNameRegistry & HdSceneIndexNameRegistry::GetInstance()
```

Границы Ctags · строки 277–279

```
278 Возвращает TfSingleton<HdSceneIndexNameRegistry>::GetInstance()
```

<a id="sym-772690"></a>

## HdSceneIndexNameRegistry::RegisterNamedSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 284 · prototype

```
HD_API void HdSceneIndexNameRegistry::RegisterNamedSceneIndex(const std::string & name,HdSceneIndexBasePtr instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-772691"></a>

## HdSceneIndexNameRegistry::GetRegisteredNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 290 · prototype

```
HD_API std::vector<std::string> HdSceneIndexNameRegistry::GetRegisteredNames()
```

Реализация для этой записи пока не установлена.

<a id="sym-772692"></a>

## HdSceneIndexNameRegistry::GetNamedSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndex.h, строка 295 · prototype

```
HD_API HdSceneIndexBaseRefPtr HdSceneIndexNameRegistry::GetNamedSceneIndex(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-772693"></a>

## HdExtComputationPrimvarDescriptorFromSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 25 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE HD_API HdExtComputationPrimvarDescriptor HdExtComputationPrimvarDescriptorFromSchema(TfToken const & name,HdExtComputationPrimvarSchema primvar)
```

Реализация для этой записи пока не установлена.

<a id="sym-772694"></a>

## HdPrimvarDescriptorFromSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 32 · prototype

```
HD_API HdPrimvarDescriptor HdPrimvarDescriptorFromSchema(TfToken const & name,HdPrimvarSchema primvar)
```

Реализация для этой записи пока не установлена.

<a id="sym-772695"></a>

## HdSceneIndexAdapterSceneDelegate::HdSceneIndexAdapterSceneDelegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 49 · prototype

```
HdSceneIndexAdapterSceneDelegate::HdSceneIndexAdapterSceneDelegate(HdSceneIndexBaseRefPtr inputSceneIndex,HdRenderIndex * parentIndex,SdfPath const & delegateID)
```

Реализация для этой записи пока не установлена.

<a id="sym-772696"></a>

## HdSceneIndexAdapterSceneDelegate::PrimsAdded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 57 · prototype

```
void HdSceneIndexAdapterSceneDelegate::PrimsAdded(const HdSceneIndexBase & sender,const AddedPrimEntries & entries)
```

Комментарий исходника

```
satisfying HdSceneIndexObserver ----------------------------------------
```

<a id="sym-772697"></a>

## HdSceneIndexAdapterSceneDelegate::PrimsRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 61 · prototype

```
void HdSceneIndexAdapterSceneDelegate::PrimsRemoved(const HdSceneIndexBase & sender,const RemovedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-772698"></a>

## HdSceneIndexAdapterSceneDelegate::PrimsDirtied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 65 · prototype

```
void HdSceneIndexAdapterSceneDelegate::PrimsDirtied(const HdSceneIndexBase & sender,const DirtiedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-772699"></a>

## HdSceneIndexAdapterSceneDelegate::PrimsRenamed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 69 · prototype

```
void HdSceneIndexAdapterSceneDelegate::PrimsRenamed(const HdSceneIndexBase & sender,const RenamedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-772700"></a>

## HdSceneIndexAdapterSceneDelegate::GetMeshTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 79 · prototype

```
HdMeshTopology HdSceneIndexAdapterSceneDelegate::GetMeshTopology(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772701"></a>

## HdSceneIndexAdapterSceneDelegate::GetBasisCurvesTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 80 · prototype

```
HdBasisCurvesTopology HdSceneIndexAdapterSceneDelegate::GetBasisCurvesTopology(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772702"></a>

## HdSceneIndexAdapterSceneDelegate::GetSubdivTags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 81 · prototype

```
PxOsdSubdivTags HdSceneIndexAdapterSceneDelegate::GetSubdivTags(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772703"></a>

## HdSceneIndexAdapterSceneDelegate::GetExtent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 82 · prototype

```
GfRange3d HdSceneIndexAdapterSceneDelegate::GetExtent(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772704"></a>

## HdSceneIndexAdapterSceneDelegate::GetVisible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 83 · prototype

```
bool HdSceneIndexAdapterSceneDelegate::GetVisible(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772705"></a>

## HdSceneIndexAdapterSceneDelegate::GetDoubleSided

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 84 · prototype

```
bool HdSceneIndexAdapterSceneDelegate::GetDoubleSided(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772706"></a>

## HdSceneIndexAdapterSceneDelegate::GetCullStyle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 85 · prototype

```
HdCullStyle HdSceneIndexAdapterSceneDelegate::GetCullStyle(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772707"></a>

## HdSceneIndexAdapterSceneDelegate::GetShadingStyle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 86 · prototype

```
VtValue HdSceneIndexAdapterSceneDelegate::GetShadingStyle(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772708"></a>

## HdSceneIndexAdapterSceneDelegate::GetDisplayStyle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 87 · prototype

```
HdDisplayStyle HdSceneIndexAdapterSceneDelegate::GetDisplayStyle(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772709"></a>

## HdSceneIndexAdapterSceneDelegate::GetReprSelector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 88 · prototype

```
HdReprSelector HdSceneIndexAdapterSceneDelegate::GetReprSelector(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772710"></a>

## HdSceneIndexAdapterSceneDelegate::GetRenderTag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 89 · prototype

```
TfToken HdSceneIndexAdapterSceneDelegate::GetRenderTag(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772711"></a>

## HdSceneIndexAdapterSceneDelegate::GetCategories

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 90 · prototype

```
VtArray<TfToken> HdSceneIndexAdapterSceneDelegate::GetCategories(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772712"></a>

## HdSceneIndexAdapterSceneDelegate::GetVolumeFieldDescriptors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 91 · prototype

```
HdVolumeFieldDescriptorVector HdSceneIndexAdapterSceneDelegate::GetVolumeFieldDescriptors(SdfPath const & volumeId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772713"></a>

## HdSceneIndexAdapterSceneDelegate::GetTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 97 · prototype

```
GfMatrix4d HdSceneIndexAdapterSceneDelegate::GetTransform(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772714"></a>

## HdSceneIndexAdapterSceneDelegate::SampleTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 98 · prototype

```
size_t HdSceneIndexAdapterSceneDelegate::SampleTransform(SdfPath const & id,size_t maxSampleCount,float * sampleTimes,GfMatrix4d * sampleValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-772715"></a>

## HdSceneIndexAdapterSceneDelegate::SampleTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 100 · prototype

```
size_t HdSceneIndexAdapterSceneDelegate::SampleTransform(SdfPath const & id,float startTime,float endTime,size_t maxSampleCount,float * sampleTimes,GfMatrix4d * sampleValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-772716"></a>

## HdSceneIndexAdapterSceneDelegate::GetInstancerTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 105 · prototype

```
GfMatrix4d HdSceneIndexAdapterSceneDelegate::GetInstancerTransform(SdfPath const & instancerId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772717"></a>

## HdSceneIndexAdapterSceneDelegate::SampleInstancerTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 107 · prototype

```
size_t HdSceneIndexAdapterSceneDelegate::SampleInstancerTransform(SdfPath const & instancerId,size_t maxSampleCount,float * sampleTimes,GfMatrix4d * sampleValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-772718"></a>

## HdSceneIndexAdapterSceneDelegate::SampleInstancerTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 110 · prototype

```
size_t HdSceneIndexAdapterSceneDelegate::SampleInstancerTransform(SdfPath const & instancerId,float startTime,float endTime,size_t maxSampleCount,float * sampleTimes,GfMatrix4d * sampleValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-772719"></a>

## HdSceneIndexAdapterSceneDelegate::GetPrimvarDescriptors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 119 · prototype

```
HdPrimvarDescriptorVector HdSceneIndexAdapterSceneDelegate::GetPrimvarDescriptors(SdfPath const & id,HdInterpolation interpolation)
```

Реализация для этой записи пока не установлена.

<a id="sym-772720"></a>

## HdSceneIndexAdapterSceneDelegate::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 122 · prototype

```
VtValue HdSceneIndexAdapterSceneDelegate::Get(SdfPath const & id,TfToken const & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-772721"></a>

## HdSceneIndexAdapterSceneDelegate::GetIndexedPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 123 · prototype

```
VtValue HdSceneIndexAdapterSceneDelegate::GetIndexedPrimvar(SdfPath const & id,TfToken const & key,VtIntArray * outIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-772722"></a>

## HdSceneIndexAdapterSceneDelegate::SamplePrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 126 · prototype

```
size_t HdSceneIndexAdapterSceneDelegate::SamplePrimvar(SdfPath const & id,TfToken const & key,size_t maxSampleCount,float * sampleTimes,VtValue * sampleValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-772723"></a>

## HdSceneIndexAdapterSceneDelegate::SamplePrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 129 · prototype

```
size_t HdSceneIndexAdapterSceneDelegate::SamplePrimvar(SdfPath const & id,TfToken const & key,float startTime,float endTime,size_t maxSampleCount,float * sampleTimes,VtValue * sampleValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-772724"></a>

## HdSceneIndexAdapterSceneDelegate::SampleIndexedPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 133 · prototype

```
size_t HdSceneIndexAdapterSceneDelegate::SampleIndexedPrimvar(SdfPath const & id,TfToken const & key,size_t maxNumSamples,float * times,VtValue * samples,VtIntArray * sampleIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-772725"></a>

## HdSceneIndexAdapterSceneDelegate::SampleIndexedPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 136 · prototype

```
size_t HdSceneIndexAdapterSceneDelegate::SampleIndexedPrimvar(SdfPath const & id,TfToken const & key,float startTime,float endTime,size_t maxNumSamples,float * times,VtValue * samples,VtIntArray * sampleIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-772726"></a>

## HdSceneIndexAdapterSceneDelegate::GetInstanceCategories

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 144 · prototype

```
std::vector<VtArray<TfToken>> HdSceneIndexAdapterSceneDelegate::GetInstanceCategories(SdfPath const & instancerId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772727"></a>

## HdSceneIndexAdapterSceneDelegate::GetInstanceIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 146 · prototype

```
VtIntArray HdSceneIndexAdapterSceneDelegate::GetInstanceIndices(SdfPath const & instancerId,SdfPath const & prototypeId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772728"></a>

## HdSceneIndexAdapterSceneDelegate::GetInstancerId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 148 · prototype

```
SdfPath HdSceneIndexAdapterSceneDelegate::GetInstancerId(SdfPath const & primId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772729"></a>

## HdSceneIndexAdapterSceneDelegate::GetInstancerPrototypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 149 · prototype

```
SdfPathVector HdSceneIndexAdapterSceneDelegate::GetInstancerPrototypes(SdfPath const & instancerId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772730"></a>

## HdSceneIndexAdapterSceneDelegate::GetMaterialId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 154 · prototype

```
SdfPath HdSceneIndexAdapterSceneDelegate::GetMaterialId(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772731"></a>

## HdSceneIndexAdapterSceneDelegate::GetMaterialResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 155 · prototype

```
VtValue HdSceneIndexAdapterSceneDelegate::GetMaterialResource(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772732"></a>

## HdSceneIndexAdapterSceneDelegate::GetCoordSysBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 156 · prototype

```
HdIdVectorSharedPtr HdSceneIndexAdapterSceneDelegate::GetCoordSysBindings(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772733"></a>

## HdSceneIndexAdapterSceneDelegate::GetRenderBufferDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 161 · prototype

```
HdRenderBufferDescriptor HdSceneIndexAdapterSceneDelegate::GetRenderBufferDescriptor(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772734"></a>

## HdSceneIndexAdapterSceneDelegate::GetLightParamValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 167 · prototype

```
VtValue HdSceneIndexAdapterSceneDelegate::GetLightParamValue(SdfPath const & id,TfToken const & paramName)
```

Реализация для этой записи пока не установлена.

<a id="sym-772735"></a>

## HdSceneIndexAdapterSceneDelegate::GetCameraParamValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 173 · prototype

```
VtValue HdSceneIndexAdapterSceneDelegate::GetCameraParamValue(SdfPath const & cameraId,TfToken const & paramName)
```

Реализация для этой записи пока не установлена.

<a id="sym-772736"></a>

## HdSceneIndexAdapterSceneDelegate::GetExtComputationPrimvarDescriptors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 181 · prototype

```
HdExtComputationPrimvarDescriptorVector HdSceneIndexAdapterSceneDelegate::GetExtComputationPrimvarDescriptors(SdfPath const & id,HdInterpolation interpolationMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-772737"></a>

## HdSceneIndexAdapterSceneDelegate::GetExtComputationSceneInputNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 185 · prototype

```
TfTokenVector HdSceneIndexAdapterSceneDelegate::GetExtComputationSceneInputNames(SdfPath const & computationId)
```

Комментарий исходника

```
... on the sprim
```

<a id="sym-772738"></a>

## HdSceneIndexAdapterSceneDelegate::GetExtComputationInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 187 · prototype

```
VtValue HdSceneIndexAdapterSceneDelegate::GetExtComputationInput(SdfPath const & computationId,TfToken const & input)
```

Реализация для этой записи пока не установлена.

<a id="sym-772739"></a>

## HdSceneIndexAdapterSceneDelegate::SampleExtComputationInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 189 · prototype

```
size_t HdSceneIndexAdapterSceneDelegate::SampleExtComputationInput(SdfPath const & computationId,TfToken const & input,size_t maxSampleCount,float * sampleTimes,VtValue * sampleValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-772740"></a>

## HdSceneIndexAdapterSceneDelegate::SampleExtComputationInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 195 · prototype

```
size_t HdSceneIndexAdapterSceneDelegate::SampleExtComputationInput(SdfPath const & computationId,TfToken const & input,float startTime,float endTime,size_t maxSampleCount,float * sampleTimes,VtValue * sampleValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-772741"></a>

## HdSceneIndexAdapterSceneDelegate::GetExtComputationInputDescriptors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 204 · prototype

```
HdExtComputationInputDescriptorVector HdSceneIndexAdapterSceneDelegate::GetExtComputationInputDescriptors(SdfPath const & computationId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772742"></a>

## HdSceneIndexAdapterSceneDelegate::GetExtComputationOutputDescriptors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 206 · prototype

```
HdExtComputationOutputDescriptorVector HdSceneIndexAdapterSceneDelegate::GetExtComputationOutputDescriptors(SdfPath const & computationId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772743"></a>

## HdSceneIndexAdapterSceneDelegate::GetExtComputationKernel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 209 · prototype

```
std::string HdSceneIndexAdapterSceneDelegate::GetExtComputationKernel(SdfPath const & computationId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772744"></a>

## HdSceneIndexAdapterSceneDelegate::InvokeExtComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 210 · prototype

```
void HdSceneIndexAdapterSceneDelegate::InvokeExtComputation(SdfPath const & computationId,HdExtComputationContext * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-772745"></a>

## HdSceneIndexAdapterSceneDelegate::GetTaskRenderTags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 213 · prototype

```
TfTokenVector HdSceneIndexAdapterSceneDelegate::GetTaskRenderTags(SdfPath const & taskId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772746"></a>

## HdSceneIndexAdapterSceneDelegate::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 215 · prototype

```
void HdSceneIndexAdapterSceneDelegate::Sync(HdSyncRequestVector * request)
```

Реализация для этой записи пока не установлена.

<a id="sym-772747"></a>

## HdSceneIndexAdapterSceneDelegate::PostSyncCleanup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 216 · prototype

```
void HdSceneIndexAdapterSceneDelegate::PostSyncCleanup()
```

Реализация для этой записи пока не установлена.

<a id="sym-772748"></a>

## HdSceneIndexAdapterSceneDelegate::_GetInputPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 229 · prototype

```
HdSceneIndexPrim HdSceneIndexAdapterSceneDelegate::_GetInputPrim(SdfPath const & id)
```

Комментарий исходника

```
Compute and return an HdSceneIndexPrim from the input scene index.
Uses a per-thread single-entry cache to re-use this computation
across sequential Get...() calls in the public API.  This API returns
the prim by value rather than reference because callers may
indirectly re-invoke _GetInputPrim() on the same thread, but with
a different id path, if they make use of a TBB work queue.
```

<a id="sym-772749"></a>

## HdSceneIndexAdapterSceneDelegate::_PrimAdded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 237 · prototype

```
void HdSceneIndexAdapterSceneDelegate::_PrimAdded(const SdfPath & primPath,const TfToken & primType)
```

Реализация для этой записи пока не установлена.

<a id="sym-772750"></a>

## HdSceneIndexAdapterSceneDelegate::_GetPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 241 · prototype

```
VtValue HdSceneIndexAdapterSceneDelegate::_GetPrimvar(SdfPath const & id,TfToken const & key,VtIntArray * outIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-772751"></a>

## HdSceneIndexAdapterSceneDelegate::_GetPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 244 · prototype

```
VtValue HdSceneIndexAdapterSceneDelegate::_GetPrimvar(const HdContainerDataSourceHandle & primvarsDataSource,TfToken const & key,VtIntArray * outIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-772752"></a>

## HdSceneIndexAdapterSceneDelegate::_GetImageShaderValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 249 · prototype

```
VtValue HdSceneIndexAdapterSceneDelegate::_GetImageShaderValue(HdSceneIndexPrim prim,const TfToken & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-772753"></a>

## HdSceneIndexAdapterSceneDelegate::_SamplePrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 253 · prototype

```
size_t HdSceneIndexAdapterSceneDelegate::_SamplePrimvar(SdfPath const & id,TfToken const & key,float startTime,float endTime,size_t maxNumSamples,float * times,VtValue * samples,VtIntArray * sampleIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-772754"></a>

## HdSceneIndexAdapterSceneDelegate::_ComputePrimvarDescriptors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 277 · prototype

```
std::shared_ptr<_PrimCacheEntry::PrimvarDescriptorsArray> HdSceneIndexAdapterSceneDelegate::_ComputePrimvarDescriptors(const HdContainerDataSourceHandle & primDataSource)
```

Реализация для этой записи пока не установлена.

<a id="sym-772755"></a>

## HdSceneIndexAdapterSceneDelegate::_ComputeExtCmpPrimvarDescriptors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexAdapterSceneDelegate.h, строка 280 · prototype

```
std::shared_ptr<_PrimCacheEntry::ExtCmpPrimvarDescriptorsArray> HdSceneIndexAdapterSceneDelegate::_ComputeExtCmpPrimvarDescriptors(const HdContainerDataSourceHandle & primDataSource)
```

Реализация для этой записи пока не установлена.

<a id="sym-772756"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexInputArgsSchema.h, строка 44 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdSceneIndexInputArgsSchemaTokens,HD_API,HD_SCENE_INDEX_INPUT_ARGS_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-772757"></a>

## HdSceneIndexInputArgsSchema::HdSceneIndexInputArgsSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexInputArgsSchema.h, строка 72 · function

```
HdSceneIndexInputArgsSchema::HdSceneIndexInputArgsSchema(HdContainerDataSourceHandle container)
```

AST · строки 72–73

```
73 Инициализирует — : HdSchema(container)
73 Пустое тело функции.
```

<a id="sym-772758"></a>

## HdSceneIndexInputArgsSchema::GetMotionBlurSupport

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexInputArgsSchema.h, строка 88 · prototype

```
HD_API HdBoolDataSourceHandle HdSceneIndexInputArgsSchema::GetMotionBlurSupport() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772759"></a>

## HdSceneIndexInputArgsSchema::GetCameraMotionBlurSupport

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexInputArgsSchema.h, строка 95 · prototype

```
HD_API HdBoolDataSourceHandle HdSceneIndexInputArgsSchema::GetCameraMotionBlurSupport() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772760"></a>

## HdSceneIndexInputArgsSchema::GetLegacyRenderDelegateInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexInputArgsSchema.h, строка 103 · prototype

```
HD_API HdRenderDelegateInfoDataSourceHandle HdSceneIndexInputArgsSchema::GetLegacyRenderDelegateInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772761"></a>

## HdSceneIndexInputArgsSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexInputArgsSchema.h, строка 119 · prototype

```
HD_API HdContainerDataSourceHandle HdSceneIndexInputArgsSchema::BuildRetained(const HdBoolDataSourceHandle & motionBlurSupport,const HdBoolDataSourceHandle & cameraMotionBlurSupport,const HdRenderDelegateInfoDataSourceHandle & legacyRenderDelegateInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-772762"></a>

## HdSceneIndexInputArgsSchema::Builder::SetMotionBlurSupport

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexInputArgsSchema.h, строка 135 · prototype

```
HD_API Builder & HdSceneIndexInputArgsSchema::Builder::SetMotionBlurSupport(const HdBoolDataSourceHandle & motionBlurSupport)
```

Реализация для этой записи пока не установлена.

<a id="sym-772763"></a>

## HdSceneIndexInputArgsSchema::Builder::SetCameraMotionBlurSupport

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexInputArgsSchema.h, строка 138 · prototype

```
HD_API Builder & HdSceneIndexInputArgsSchema::Builder::SetCameraMotionBlurSupport(const HdBoolDataSourceHandle & cameraMotionBlurSupport)
```

Реализация для этой записи пока не установлена.

<a id="sym-772764"></a>

## HdSceneIndexInputArgsSchema::Builder::SetLegacyRenderDelegateInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexInputArgsSchema.h, строка 141 · prototype

```
HD_API Builder & HdSceneIndexInputArgsSchema::Builder::SetLegacyRenderDelegateInfo(const HdRenderDelegateInfoDataSourceHandle & legacyRenderDelegateInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-772765"></a>

## HdSceneIndexInputArgsSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexInputArgsSchema.h, строка 146 · prototype

```
HD_API HdContainerDataSourceHandle HdSceneIndexInputArgsSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-772766"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexObserver.h, строка 23 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(HdSceneIndexBase)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-772767"></a>

## TF_DECLARE_WEAK_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexObserver.h, строка 24 · prototype

```
TF_DECLARE_WEAK_PTRS(HdSceneIndexObserver)
```

[Одноимённые определения макроса](macros.md#macro-1867)

<a id="sym-772768"></a>

## HdSceneIndexObserver::~HdSceneIndexObserver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexObserver.h, строка 36 · prototype

```
HD_API HdSceneIndexObserver::~HdSceneIndexObserver()
```

Реализация для этой записи пока не установлена.

<a id="sym-772769"></a>

## HdSceneIndexObserver::AddedPrimEntry::AddedPrimEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexObserver.h, строка 46 · prototype

```
HdSceneIndexObserver::AddedPrimEntry::AddedPrimEntry()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-772770"></a>

## HdSceneIndexObserver::AddedPrimEntry::AddedPrimEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexObserver.h, строка 47 · function

```
HdSceneIndexObserver::AddedPrimEntry::AddedPrimEntry(const SdfPath & primPath,const TfToken & primType)
```

AST · строки 47–51

```
48 Инициализирует — : primPath(primPath) , primType(primType)
50 Пустое тело функции.
```

<a id="sym-772771"></a>

## HdSceneIndexObserver::RemovedPrimEntry::RemovedPrimEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexObserver.h, строка 64 · prototype

```
HdSceneIndexObserver::RemovedPrimEntry::RemovedPrimEntry()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-772772"></a>

## HdSceneIndexObserver::RemovedPrimEntry::RemovedPrimEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexObserver.h, строка 65 · function

```
HdSceneIndexObserver::RemovedPrimEntry::RemovedPrimEntry(const SdfPath & primPath)
```

AST · строки 65–67

```
66 Инициализирует — : primPath(primPath)
67 Пустое тело функции.
```

<a id="sym-772773"></a>

## HdSceneIndexObserver::DirtiedPrimEntry::DirtiedPrimEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexObserver.h, строка 84 · prototype

```
HdSceneIndexObserver::DirtiedPrimEntry::DirtiedPrimEntry()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-772774"></a>

## HdSceneIndexObserver::DirtiedPrimEntry::DirtiedPrimEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexObserver.h, строка 85 · function

```
HdSceneIndexObserver::DirtiedPrimEntry::DirtiedPrimEntry(const SdfPath & primPath,const HdDataSourceLocatorSet & dirtyLocators)
```

AST · строки 85–90

```
88 Инициализирует — : primPath(primPath) , dirtyLocators(dirtyLocators)
90 Пустое тело функции.
```

<a id="sym-772775"></a>

## HdSceneIndexObserver::RenamedPrimEntry::RenamedPrimEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexObserver.h, строка 104 · prototype

```
HdSceneIndexObserver::RenamedPrimEntry::RenamedPrimEntry()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-772776"></a>

## HdSceneIndexObserver::RenamedPrimEntry::RenamedPrimEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexObserver.h, строка 105 · function

```
HdSceneIndexObserver::RenamedPrimEntry::RenamedPrimEntry(const SdfPath & oldPrimPath,const SdfPath & newPrimPath)
```

AST · строки 105–110

```
108 Инициализирует — : oldPrimPath(oldPrimPath) , newPrimPath(newPrimPath)
110 Пустое тело функции.
```

<a id="sym-772777"></a>

## HdSceneIndexObserver::PrimsAdded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexObserver.h, строка 125 · prototype

```
HD_API void HdSceneIndexObserver::PrimsAdded(const HdSceneIndexBase & sender,const AddedPrimEntries & entries)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-772778"></a>

## HdSceneIndexObserver::PrimsRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexObserver.h, строка 134 · prototype

```
HD_API void HdSceneIndexObserver::PrimsRemoved(const HdSceneIndexBase & sender,const RemovedPrimEntries & entries)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-772779"></a>

## HdSceneIndexObserver::PrimsDirtied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexObserver.h, строка 145 · prototype

```
HD_API void HdSceneIndexObserver::PrimsDirtied(const HdSceneIndexBase & sender,const DirtiedPrimEntries & entries)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-772780"></a>

## HdSceneIndexObserver::PrimsRenamed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexObserver.h, строка 153 · prototype

```
HD_API void HdSceneIndexObserver::PrimsRenamed(const HdSceneIndexBase & sender,const RenamedPrimEntries & entries)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-772781"></a>

## HdSceneIndexObserver::ConvertPrimsRenamedToRemovedAndAdded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexObserver.h, строка 160 · prototype

```
HD_API void HdSceneIndexObserver::ConvertPrimsRenamedToRemovedAndAdded(const HdSceneIndexBase & sender,const HdSceneIndexObserver::RenamedPrimEntries & renamedEntries,HdSceneIndexObserver::RemovedPrimEntries * outputRemovedEntries,HdSceneIndexObserver::AddedPrimEntries * outputAddedEntries)
```

Реализация для этой записи пока не установлена.

<a id="sym-772782"></a>

## HdSceneIndexObserver::ConvertPrimsRenamedToRemovedAndAdded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexObserver.h, строка 169 · prototype

```
HD_API void HdSceneIndexObserver::ConvertPrimsRenamedToRemovedAndAdded(const HdSceneIndexBase & sender,const HdSceneIndexObserver::RenamedPrimEntries & renamedEntries,HdSceneIndexObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-772783"></a>

## HdSceneIndexPlugin::AppendSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPlugin.h, строка 22 · prototype

```
HD_API HdSceneIndexBaseRefPtr HdSceneIndexPlugin::AppendSceneIndex(const std::string & renderInstanceId,const HdSceneIndexBaseRefPtr & inputScene,const HdContainerDataSourceHandle & inputArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-772784"></a>

## HdSceneIndexPlugin::_AppendSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPlugin.h, строка 34 · prototype

```
HD_API HdSceneIndexBaseRefPtr HdSceneIndexPlugin::_AppendSceneIndex(const HdSceneIndexBaseRefPtr & inputScene,const HdContainerDataSourceHandle & inputArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-772785"></a>

## HdSceneIndexPlugin::_AppendSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPlugin.h, строка 49 · prototype

```
HD_API HdSceneIndexBaseRefPtr HdSceneIndexPlugin::_AppendSceneIndex(const std::string & renderInstanceId,const HdSceneIndexBaseRefPtr & inputScene,const HdContainerDataSourceHandle & inputArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-772786"></a>

## HdSceneIndexPlugin::HdSceneIndexPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPlugin.h, строка 54 · prototype

```
HdSceneIndexPlugin::HdSceneIndexPlugin()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-772787"></a>

## HdSceneIndexPlugin::~HdSceneIndexPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPlugin.h, строка 56 · prototype

```
HD_API HdSceneIndexPlugin::~HdSceneIndexPlugin()
```

Реализация для этой записи пока не установлена.

<a id="sym-772788"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPluginRegistry.h, строка 23 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdSceneIndexPluginRegistryTokens,HD_API,HDSCENEINDEXPLUGINREGISTRY_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-772789"></a>

## HdSceneIndexPluginRegistry::GetInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPluginRegistry.h, строка 40 · prototype

```
HD_API HdSceneIndexPluginRegistry & HdSceneIndexPluginRegistry::GetInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-772790"></a>

## HdSceneIndexPluginRegistry::Define

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPluginRegistry.h, строка 46 · prototype

```
void HdSceneIndexPluginRegistry::Define()
```

[Разбор связанной реализации](symbols-0773.md#sym-772805)

Комментарий исходника

```

Entry point for defining an HdSceneIndexPlugin plugin.
```

<a id="sym-772791"></a>

## HdSceneIndexPluginRegistry::AppendSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPluginRegistry.h, строка 54 · prototype

```
HD_API HdSceneIndexBaseRefPtr HdSceneIndexPluginRegistry::AppendSceneIndex(const TfToken & sceneIndexPluginId,const HdSceneIndexBaseRefPtr & inputScene,const HdContainerDataSourceHandle & inputArgs,const std::string & renderInstanceId=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-772792"></a>

## HdSceneIndexPluginRegistry::AppendSceneIndicesForRenderer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPluginRegistry.h, строка 76 · prototype

```
HD_API HdSceneIndexBaseRefPtr HdSceneIndexPluginRegistry::AppendSceneIndicesForRenderer(const std::string & rendererDisplayName,const HdSceneIndexBaseRefPtr & inputScene,const std::string & renderInstanceId=std::string (),const std::string & appName=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-772793"></a>

## HdSceneIndexPluginRegistry::RegisterSceneIndexForRenderer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPluginRegistry.h, строка 131 · prototype

```
HD_API void HdSceneIndexPluginRegistry::RegisterSceneIndexForRenderer(const std::string & rendererDisplayName,const TfToken & sceneIndexPluginId,const HdContainerDataSourceHandle & inputArgs,InsertionPhase insertionPhase,InsertionOrder insertionOrder)
```

Реализация для этой записи пока не установлена.

<a id="sym-772794"></a>

## HdSceneIndexPluginRegistry::RegisterSceneIndexForRenderer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPluginRegistry.h, строка 179 · prototype

```
HD_API void HdSceneIndexPluginRegistry::RegisterSceneIndexForRenderer(const std::string & rendererDisplayName,SceneIndexAppendCallback callback,const HdContainerDataSourceHandle & inputArgs,InsertionPhase insertionPhase,InsertionOrder insertionOrder)
```

Реализация для этой записи пока не установлена.

<a id="sym-772795"></a>

## HdSceneIndexPluginRegistry::LoadAndGetSceneIndexPluginIds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPluginRegistry.h, строка 191 · prototype

```
HD_API std::vector<TfToken> HdSceneIndexPluginRegistry::LoadAndGetSceneIndexPluginIds(const std::string & rendererDisplayName,const std::string & appName)
```

Реализация для этой записи пока не установлена.

<a id="sym-772796"></a>

## HdSceneIndexPluginRegistry::_CollectAdditionalMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPluginRegistry.h, строка 197 · prototype

```
void HdSceneIndexPluginRegistry::_CollectAdditionalMetadata(const PlugRegistry & plugRegistry,const TfType & pluginType)
```

Реализация для этой записи пока не установлена.

<a id="sym-772797"></a>

## HdSceneIndexPluginRegistry::HdSceneIndexPluginRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPluginRegistry.h, строка 204 · prototype

```
HdSceneIndexPluginRegistry::HdSceneIndexPluginRegistry()
```

Комментарий исходника

```
Singleton gets private constructed
```

<a id="sym-772798"></a>

## HdSceneIndexPluginRegistry::_LoadPluginsForRenderer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPluginRegistry.h, строка 207 · prototype

```
void HdSceneIndexPluginRegistry::_LoadPluginsForRenderer(const std::string & rendererDisplayName,const std::string & appName)
```

Реализация для этой записи пока не установлена.

<a id="sym-772799"></a>

## HdSceneIndexPluginRegistry::_GetSceneIndexPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPluginRegistry.h, строка 211 · prototype

```
HdSceneIndexPlugin * HdSceneIndexPluginRegistry::_GetSceneIndexPlugin(const TfToken & pluginId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772800"></a>

## HdSceneIndexPluginRegistry::_Entry::_Entry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPluginRegistry.h, строка 215 · function

```
HdSceneIndexPluginRegistry::_Entry::_Entry(const TfToken & sceneIndexPluginId,const HdContainerDataSourceHandle & args)
```

AST · строки 215–219

```
217 Инициализирует — : sceneIndexPluginId(sceneIndexPluginId) , args(args)
219 Пустое тело функции.
```

<a id="sym-772801"></a>

## HdSceneIndexPluginRegistry::_Entry::_Entry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPluginRegistry.h, строка 221 · function

```
HdSceneIndexPluginRegistry::_Entry::_Entry(SceneIndexAppendCallback callback,const HdContainerDataSourceHandle & args)
```

AST · строки 221–225

```
223 Инициализирует — : args(args) , callback(callback)
225 Пустое тело функции.
```

<a id="sym-772802"></a>

## HdSceneIndexPluginRegistry::_RendererEntriesToPhaseMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPluginRegistry.h, строка 240 · prototype

```
_EntriesByPhasesMap HdSceneIndexPluginRegistry::_RendererEntriesToPhaseMap(const _RendererEntries & rendererEntries)
```

Реализация для этой записи пока не установлена.

<a id="sym-772803"></a>

## HdSceneIndexPluginRegistry::_ComputeEntriesByPhasesMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPluginRegistry.h, строка 246 · prototype

```
_EntriesByPhasesMap HdSceneIndexPluginRegistry::_ComputeEntriesByPhasesMap(const std::string & rendererDisplayName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-772804"></a>

## HdSceneIndexPluginRegistry::_AppendForPhases

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPluginRegistry.h, строка 248 · prototype

```
HdSceneIndexBaseRefPtr HdSceneIndexPluginRegistry::_AppendForPhases(const HdSceneIndexBaseRefPtr & inputScene,const _EntriesByPhasesMap & entriesByPhases,const HdContainerDataSourceHandle & argsUnderlay,const std::string & renderInstanceId)
```

Реализация для этой записи пока не установлена.

<a id="sym-772805"></a>

## HdSceneIndexPluginRegistry::Define

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPluginRegistry.h, строка 273 · function

```
void HdSceneIndexPluginRegistry::Define()
```

AST · строки 273–276

```
275 Вызывает HfPluginRegistry::Define<T, HdSceneIndexPlugin, Bases...>()
```

<a id="sym-772806"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPrimView.h, строка 19 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_REF_PTRS(HdSceneIndexBase)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-772807"></a>

## HdSceneIndexPrimView::const_iterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPrimView.h, строка 53 · prototype

```
const SdfPath & HdSceneIndexPrimView::const_iterator::operator *() const
```

[Разбор связанной реализации](symbols-0773.md#sym-772819)

<a id="sym-772808"></a>

## HdSceneIndexPrimView::const_iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPrimView.h, строка 56 · prototype

```
HD_API const_iterator & HdSceneIndexPrimView::const_iterator::operator ++()
```

Реализация для этой записи пока не установлена.

<a id="sym-772809"></a>

## HdSceneIndexPrimView::const_iterator::SkipDescendants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPrimView.h, строка 58 · prototype

```
void HdSceneIndexPrimView::const_iterator::SkipDescendants()
```

[Разбор связанной реализации](symbols-0773.md#sym-772820)

<a id="sym-772810"></a>

## HdSceneIndexPrimView::const_iterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPrimView.h, строка 59 · prototype

```
bool HdSceneIndexPrimView::const_iterator::operator ==(const const_iterator & other) const
```

[Разбор связанной реализации](symbols-0773.md#sym-772821)

<a id="sym-772811"></a>

## HdSceneIndexPrimView::const_iterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPrimView.h, строка 60 · prototype

```
bool HdSceneIndexPrimView::const_iterator::operator !=(const const_iterator & other) const
```

[Разбор связанной реализации](symbols-0773.md#sym-772822)

<a id="sym-772812"></a>

## HdSceneIndexPrimView::const_iterator::const_iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPrimView.h, строка 66 · prototype

```
HdSceneIndexPrimView::const_iterator::const_iterator(HdSceneIndexBaseRefPtr const & inputSceneIndex,const SdfPath & root)
```

Реализация для этой записи пока не установлена.

<a id="sym-772813"></a>

## HdSceneIndexPrimView::const_iterator::const_iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPrimView.h, строка 68 · prototype

```
HdSceneIndexPrimView::const_iterator::const_iterator(HdSceneIndexBaseRefPtr const & inputSceneIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-772814"></a>

## HdSceneIndexPrimView::HdSceneIndexPrimView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPrimView.h, строка 76 · prototype

```
HD_API HdSceneIndexPrimView::HdSceneIndexPrimView(HdSceneIndexBaseRefPtr const & inputSceneIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-772815"></a>

## HdSceneIndexPrimView::HdSceneIndexPrimView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPrimView.h, строка 79 · prototype

```
HD_API HdSceneIndexPrimView::HdSceneIndexPrimView(HdSceneIndexBaseRefPtr const & inputSceneIndex,const SdfPath & root)
```

Реализация для этой записи пока не установлена.

<a id="sym-772816"></a>

## HdSceneIndexPrimView::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPrimView.h, строка 83 · prototype

```
HD_API const const_iterator & HdSceneIndexPrimView::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772817"></a>

## HdSceneIndexPrimView::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPrimView.h, строка 86 · prototype

```
HD_API const const_iterator & HdSceneIndexPrimView::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772818"></a>

## HdSceneIndexPrimView::const_iterator::_StackFrame::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPrimView.h, строка 99 · function

```
bool HdSceneIndexPrimView::const_iterator::_StackFrame::operator ==(const _StackFrame & other) const
```

AST · строки 99–101

```
100 Возвращает paths == other.paths && index == other.index
```

<a id="sym-772819"></a>

## HdSceneIndexPrimView::const_iterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPrimView.h, строка 105 · function

```
const SdfPath & HdSceneIndexPrimView::const_iterator::operator *() const
```

Границы Ctags · строки 105–109

```
107 Объявляет — const _StackFrame &frame = _stack.back();
108 Возвращает frame.paths[frame.index]
```

<a id="sym-772820"></a>

## HdSceneIndexPrimView::const_iterator::SkipDescendants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPrimView.h, строка 112 · function

```
void HdSceneIndexPrimView::const_iterator::SkipDescendants()
```

Выполняет присваивание _skipDescendants из true. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 112–115

```
114 Записывает в _skipDescendants значение true
```

<a id="sym-772821"></a>

## HdSceneIndexPrimView::const_iterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPrimView.h, строка 118 · function

```
bool HdSceneIndexPrimView::const_iterator::operator ==(const const_iterator & other) const
```

Результат определяет оператор == для левого операнда _stack и правого операнда other._stack.

Границы Ctags · строки 118–122

```
121 Возвращает _stack == other._stack
```

<a id="sym-772822"></a>

## HdSceneIndexPrimView::const_iterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexPrimView.h, строка 125 · function

```
bool HdSceneIndexPrimView::const_iterator::operator !=(const const_iterator & other) const
```

Границы Ctags · строки 125–129

```
128 Возвращает !(*this == other)
```

<a id="sym-772823"></a>

## HdMakeEncapsulatingSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sceneIndexUtil.h, строка 40 · prototype

```
HD_API HdSceneIndexBaseRefPtr HdMakeEncapsulatingSceneIndex(const std::vector<HdSceneIndexBaseRefPtr> & inputScenes,HdSceneIndexBaseRefPtr const & encapsulatedScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-772824"></a>

## HdSchema::HdSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/schema.h, строка 28 · function

```
HdSchema::HdSchema(HdContainerDataSourceHandle container)
```

AST · строки 28–29

```
29 Инициализирует — : _container(std::move(container))
29 Пустое тело функции.
```

<a id="sym-772825"></a>

## HdSchema::GetContainer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/schema.h, строка 34 · prototype

```
HD_API HdContainerDataSourceHandle HdSchema::GetContainer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772826"></a>

## HdSchema::IsDefined

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/schema.h, строка 36 · prototype

```
HD_API bool HdSchema::IsDefined() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772827"></a>

## HdSchema::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/schema.h, строка 40 · function

```
HdSchema::operator bool() const
```

Возвращает результат IsDefined без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 40–40

```
40 Возвращает IsDefined()
```

<a id="sym-772828"></a>

## HdSchema::_GetTypedDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/schema.h, строка 52 · function

```
T::Handle HdSchema::_GetTypedDataSource(TfToken name) const
```

AST · строки 52–55

```
53 Возвращает _container ? T::Cast( _container->Get(name)) : nullptr
```

<a id="sym-772829"></a>

## HdSelection::~HdSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selection.h, строка 47 · prototype

```
HD_API HdSelection::~HdSelection()
```

Реализация для этой записи пока не установлена.

<a id="sym-772830"></a>

## HdSelection::AddRprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selection.h, строка 51 · prototype

```
HD_API void HdSelection::AddRprim(HighlightMode const & mode,SdfPath const & renderIndexPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-772831"></a>

## HdSelection::AddInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selection.h, строка 55 · prototype

```
HD_API void HdSelection::AddInstance(HighlightMode const & mode,SdfPath const & renderIndexPath,VtIntArray const & instanceIndex=VtIntArray ())
```

Реализация для этой записи пока не установлена.

<a id="sym-772832"></a>

## HdSelection::AddElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selection.h, строка 60 · prototype

```
HD_API void HdSelection::AddElements(HighlightMode const & mode,SdfPath const & renderIndexPath,VtIntArray const & elementIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-772833"></a>

## HdSelection::AddEdges

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selection.h, строка 65 · prototype

```
HD_API void HdSelection::AddEdges(HighlightMode const & mode,SdfPath const & renderIndexPath,VtIntArray const & edgeIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-772834"></a>

## HdSelection::AddPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selection.h, строка 70 · prototype

```
HD_API void HdSelection::AddPoints(HighlightMode const & mode,SdfPath const & renderIndexPath,VtIntArray const & pointIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-772835"></a>

## HdSelection::AddPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selection.h, строка 78 · prototype

```
HD_API void HdSelection::AddPoints(HighlightMode const & mode,SdfPath const & renderIndexPath,VtIntArray const & pointIndices,GfVec4f const & pointColor)
```

Реализация для этой записи пока не установлена.

<a id="sym-772836"></a>

## HdSelection::PrimSelectionState::PrimSelectionState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selection.h, строка 88 · function

```
HdSelection::PrimSelectionState::PrimSelectionState()
```

AST · строки 88–88

```
88 Инициализирует — : fullySelected(false)
88 Пустое тело функции.
```

<a id="sym-772837"></a>

## HdSelection::GetPrimSelectionState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selection.h, строка 107 · prototype

```
HD_API PrimSelectionState const * HdSelection::GetPrimSelectionState(HighlightMode const & mode,SdfPath const & renderIndexPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-772838"></a>

## HdSelection::GetAllSelectedPrimPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selection.h, строка 114 · prototype

```
HD_API SdfPathVector HdSelection::GetAllSelectedPrimPaths() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772839"></a>

## HdSelection::GetSelectedPrimPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selection.h, строка 119 · prototype

```
HD_API SdfPathVector HdSelection::GetSelectedPrimPaths(HighlightMode const & mode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-772840"></a>

## HdSelection::GetSelectedPointColors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selection.h, строка 122 · prototype

```
HD_API std::vector<GfVec4f> const & HdSelection::GetSelectedPointColors() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772841"></a>

## HdSelection::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selection.h, строка 126 · prototype

```
HD_API bool HdSelection::IsEmpty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772842"></a>

## HdSelection::Merge

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selection.h, строка 130 · prototype

```
HD_API HdSelectionSharedPtr HdSelection::Merge(HdSelectionSharedPtr const &,HdSelectionSharedPtr const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-772843"></a>

## HdSelection::_AddPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selection.h, строка 135 · prototype

```
void HdSelection::_AddPoints(HighlightMode const & mode,SdfPath const & renderIndexPath,VtIntArray const & pointIndices,int pointColorIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-772844"></a>

## HdSelection::_GetSelectionPrimPathsForMode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selection.h, строка 140 · prototype

```
void HdSelection::_GetSelectionPrimPathsForMode(HighlightMode const & mode,SdfPathVector * paths) const
```

Реализация для этой записи пока не установлена.

<a id="sym-772845"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selectionSchema.h, строка 40 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdSelectionSchemaTokens,HD_API,HD_SELECTION_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-772846"></a>

## HdSelectionSchema::HdSelectionSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selectionSchema.h, строка 54 · function

```
HdSelectionSchema::HdSelectionSchema(HdContainerDataSourceHandle container)
```

AST · строки 54–55

```
55 Инициализирует — : HdSchema(container)
55 Пустое тело функции.
```

<a id="sym-772847"></a>

## HdSelectionSchema::GetFullySelected

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selectionSchema.h, строка 66 · prototype

```
HD_API HdBoolDataSourceHandle HdSelectionSchema::GetFullySelected() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772848"></a>

## HdSelectionSchema::GetNestedInstanceIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selectionSchema.h, строка 71 · prototype

```
HD_API HdInstanceIndicesVectorSchema HdSelectionSchema::GetNestedInstanceIndices() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772849"></a>

## HdSelectionSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selectionSchema.h, строка 87 · prototype

```
HD_API HdContainerDataSourceHandle HdSelectionSchema::BuildRetained(const HdBoolDataSourceHandle & fullySelected,const HdVectorDataSourceHandle & nestedInstanceIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-772850"></a>

## HdSelectionSchema::Builder::SetFullySelected

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selectionSchema.h, строка 102 · prototype

```
HD_API Builder & HdSelectionSchema::Builder::SetFullySelected(const HdBoolDataSourceHandle & fullySelected)
```

Реализация для этой записи пока не установлена.

<a id="sym-772851"></a>

## HdSelectionSchema::Builder::SetNestedInstanceIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selectionSchema.h, строка 105 · prototype

```
HD_API Builder & HdSelectionSchema::Builder::SetNestedInstanceIndices(const HdVectorDataSourceHandle & nestedInstanceIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-772852"></a>

## HdSelectionSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selectionSchema.h, строка 110 · prototype

```
HD_API HdContainerDataSourceHandle HdSelectionSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-772853"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selectionsSchema.h, строка 25 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdSelectionsSchemaTokens,HD_API,HDSELECTIONS_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-772854"></a>

## HdSelectionsSchema::HdSelectionsSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selectionsSchema.h, строка 33 · function

```
HdSelectionsSchema::HdSelectionsSchema(HdVectorDataSourceHandle const & vector)
```

AST · строки 33–34

```
34 Инициализирует — : HdVectorOfSchemasSchema<HdSelectionSchema>(vector)
34 Пустое тело функции.
```

<a id="sym-772855"></a>

## HdSelectionsSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selectionsSchema.h, строка 42 · prototype

```
HD_API HdSelectionsSchema HdSelectionsSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-772856"></a>

## HdSelectionsSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selectionsSchema.h, строка 48 · prototype

```
HD_API const TfToken & HdSelectionsSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-772857"></a>

## HdSelectionsSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/selectionsSchema.h, строка 54 · prototype

```
HD_API const HdDataSourceLocator & HdSelectionsSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772858"></a>

## HdSkinningSettings::IsSkinningDeferred

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/skinningSettings.h, строка 23 · prototype

```
HD_API bool HdSkinningSettings::IsSkinningDeferred()
```

Реализация для этой записи пока не установлена.

<a id="sym-772859"></a>

## HdSkinningSettings::GetSkinningInputNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/skinningSettings.h, строка 26 · prototype

```
HD_API TfTokenVector HdSkinningSettings::GetSkinningInputNames(const TfTokenVector & extraInputs={})
```

Реализация для этой записи пока не установлена.

<a id="sym-772860"></a>

## Hd_SmoothNormals::ComputeSmoothNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/smoothNormals.h, строка 36 · prototype

```
HD_API VtArray<GfVec3f> Hd_SmoothNormals::ComputeSmoothNormals(Hd_VertexAdjacency const * adjacency,int numPoints,GfVec3f const * pointsPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-772861"></a>

## Hd_SmoothNormals::ComputeSmoothNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/smoothNormals.h, строка 41 · prototype

```
HD_API VtArray<GfVec3d> Hd_SmoothNormals::ComputeSmoothNormals(Hd_VertexAdjacency const * adjacency,int numPoints,GfVec3d const * pointsPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-772862"></a>

## Hd_SmoothNormals::ComputeSmoothNormalsPacked

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/smoothNormals.h, строка 46 · prototype

```
HD_API VtArray<HdVec4f_2_10_10_10_REV> Hd_SmoothNormals::ComputeSmoothNormalsPacked(Hd_VertexAdjacency const * adjacency,int numPoints,GfVec3f const * pointsPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-772863"></a>

## Hd_SmoothNormals::ComputeSmoothNormalsPacked

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/smoothNormals.h, строка 51 · prototype

```
HD_API VtArray<HdVec4f_2_10_10_10_REV> Hd_SmoothNormals::ComputeSmoothNormalsPacked(Hd_VertexAdjacency const * adjacency,int numPoints,GfVec3d const * pointsPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-772864"></a>

## Hd_SmoothNormals::Hd_SmoothNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/smoothNormals.h, строка 57 · prototype

```
Hd_SmoothNormals::Hd_SmoothNormals()
```

Явное объявление · строки 57–57

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-772865"></a>

## Hd_SmoothNormals::~Hd_SmoothNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/smoothNormals.h, строка 58 · prototype

```
Hd_SmoothNormals::~Hd_SmoothNormals()
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-772866"></a>

## Hd_SortedIds::Hd_SortedIds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sortedIds.h, строка 29 · prototype

```
HD_API Hd_SortedIds::Hd_SortedIds()
```

Реализация для этой записи пока не установлена.

<a id="sym-772867"></a>

## Hd_SortedIds::~Hd_SortedIds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sortedIds.h, строка 32 · prototype

```
HD_API Hd_SortedIds::~Hd_SortedIds()
```

Реализация для этой записи пока не установлена.

<a id="sym-772868"></a>

## Hd_SortedIds::Hd_SortedIds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sortedIds.h, строка 36 · prototype

```
HD_API Hd_SortedIds::Hd_SortedIds(Hd_SortedIds const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-772869"></a>

## Hd_SortedIds::Hd_SortedIds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sortedIds.h, строка 40 · prototype

```
HD_API Hd_SortedIds::Hd_SortedIds(Hd_SortedIds &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-772870"></a>

## Hd_SortedIds::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sortedIds.h, строка 44 · prototype

```
HD_API Hd_SortedIds & Hd_SortedIds::operator =(Hd_SortedIds const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-772871"></a>

## Hd_SortedIds::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sortedIds.h, строка 48 · prototype

```
HD_API Hd_SortedIds & Hd_SortedIds::operator =(Hd_SortedIds &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-772872"></a>

## Hd_SortedIds::GetIds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sortedIds.h, строка 52 · prototype

```
HD_API const SdfPathVector & Hd_SortedIds::GetIds()
```

Реализация для этой записи пока не установлена.

<a id="sym-772873"></a>

## Hd_SortedIds::Insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sortedIds.h, строка 57 · prototype

```
HD_API void Hd_SortedIds::Insert(const SdfPath & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772874"></a>

## Hd_SortedIds::Remove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sortedIds.h, строка 62 · prototype

```
HD_API void Hd_SortedIds::Remove(const SdfPath & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772875"></a>

## Hd_SortedIds::RemoveRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sortedIds.h, строка 68 · prototype

```
HD_API void Hd_SortedIds::RemoveRange(size_t start,size_t end)
```

Реализация для этой записи пока не установлена.

<a id="sym-772876"></a>

## Hd_SortedIds::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sortedIds.h, строка 72 · prototype

```
HD_API void Hd_SortedIds::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-772877"></a>

## Hd_SortedIds::_Sort

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sortedIds.h, строка 79 · prototype

```
void Hd_SortedIds::_Sort()
```

Реализация для этой записи пока не установлена.

<a id="sym-772878"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sphereSchema.h, строка 39 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdSphereSchemaTokens,HD_API,HD_SPHERE_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-772879"></a>

## HdSphereSchema::HdSphereSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sphereSchema.h, строка 53 · function

```
HdSphereSchema::HdSphereSchema(HdContainerDataSourceHandle container)
```

AST · строки 53–54

```
54 Инициализирует — : HdSchema(container)
54 Пустое тело функции.
```

<a id="sym-772880"></a>

## HdSphereSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sphereSchema.h, строка 62 · prototype

```
HD_API HdSphereSchema HdSphereSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-772881"></a>

## HdSphereSchema::GetRadius

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sphereSchema.h, строка 74 · prototype

```
HD_API HdDoubleDataSourceHandle HdSphereSchema::GetRadius() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772882"></a>

## HdSphereSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sphereSchema.h, строка 84 · prototype

```
HD_API const TfToken & HdSphereSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-772883"></a>

## HdSphereSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sphereSchema.h, строка 89 · prototype

```
HD_API const HdDataSourceLocator & HdSphereSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772884"></a>

## HdSphereSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sphereSchema.h, строка 105 · prototype

```
HD_API HdContainerDataSourceHandle HdSphereSchema::BuildRetained(const HdDoubleDataSourceHandle & radius)
```

Реализация для этой записи пока не установлена.

<a id="sym-772885"></a>

## HdSphereSchema::Builder::SetRadius

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sphereSchema.h, строка 119 · prototype

```
HD_API Builder & HdSphereSchema::Builder::SetRadius(const HdDoubleDataSourceHandle & radius)
```

Реализация для этой записи пока не установлена.

<a id="sym-772886"></a>

## HdSphereSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sphereSchema.h, строка 124 · prototype

```
HD_API HdContainerDataSourceHandle HdSphereSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-772887"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/splitDiopterSchema.h, строка 46 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdSplitDiopterSchemaTokens,HD_API,HD_SPLIT_DIOPTER_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-772888"></a>

## HdSplitDiopterSchema::HdSplitDiopterSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/splitDiopterSchema.h, строка 60 · function

```
HdSplitDiopterSchema::HdSplitDiopterSchema(HdContainerDataSourceHandle container)
```

AST · строки 60–61

```
61 Инициализирует — : HdSchema(container)
61 Пустое тело функции.
```

<a id="sym-772889"></a>

## HdSplitDiopterSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/splitDiopterSchema.h, строка 69 · prototype

```
HD_API HdSplitDiopterSchema HdSplitDiopterSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-772890"></a>

## HdSplitDiopterSchema::GetCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/splitDiopterSchema.h, строка 81 · prototype

```
HD_API HdIntDataSourceHandle HdSplitDiopterSchema::GetCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772891"></a>

## HdSplitDiopterSchema::GetAngle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/splitDiopterSchema.h, строка 84 · prototype

```
HD_API HdFloatDataSourceHandle HdSplitDiopterSchema::GetAngle() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772892"></a>

## HdSplitDiopterSchema::GetOffset1

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/splitDiopterSchema.h, строка 87 · prototype

```
HD_API HdFloatDataSourceHandle HdSplitDiopterSchema::GetOffset1() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772893"></a>

## HdSplitDiopterSchema::GetWidth1

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/splitDiopterSchema.h, строка 90 · prototype

```
HD_API HdFloatDataSourceHandle HdSplitDiopterSchema::GetWidth1() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772894"></a>

## HdSplitDiopterSchema::GetFocusDistance1

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/splitDiopterSchema.h, строка 93 · prototype

```
HD_API HdFloatDataSourceHandle HdSplitDiopterSchema::GetFocusDistance1() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772895"></a>

## HdSplitDiopterSchema::GetOffset2

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/splitDiopterSchema.h, строка 96 · prototype

```
HD_API HdFloatDataSourceHandle HdSplitDiopterSchema::GetOffset2() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772896"></a>

## HdSplitDiopterSchema::GetWidth2

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/splitDiopterSchema.h, строка 99 · prototype

```
HD_API HdFloatDataSourceHandle HdSplitDiopterSchema::GetWidth2() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772897"></a>

## HdSplitDiopterSchema::GetFocusDistance2

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/splitDiopterSchema.h, строка 102 · prototype

```
HD_API HdFloatDataSourceHandle HdSplitDiopterSchema::GetFocusDistance2() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772898"></a>

## HdSplitDiopterSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/splitDiopterSchema.h, строка 112 · prototype

```
HD_API const TfToken & HdSplitDiopterSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-772899"></a>

## HdSplitDiopterSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/splitDiopterSchema.h, строка 117 · prototype

```
HD_API const HdDataSourceLocator & HdSplitDiopterSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772900"></a>

## HdSplitDiopterSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/splitDiopterSchema.h, строка 133 · prototype

```
HD_API HdContainerDataSourceHandle HdSplitDiopterSchema::BuildRetained(const HdIntDataSourceHandle & count,const HdFloatDataSourceHandle & angle,const HdFloatDataSourceHandle & offset1,const HdFloatDataSourceHandle & width1,const HdFloatDataSourceHandle & focusDistance1,const HdFloatDataSourceHandle & offset2,const HdFloatDataSourceHandle & width2,const HdFloatDataSourceHandle & focusDistance2)
```

Реализация для этой записи пока не установлена.

<a id="sym-772901"></a>

## HdSplitDiopterSchema::Builder::SetCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/splitDiopterSchema.h, строка 154 · prototype

```
HD_API Builder & HdSplitDiopterSchema::Builder::SetCount(const HdIntDataSourceHandle & count)
```

Реализация для этой записи пока не установлена.

<a id="sym-772902"></a>

## HdSplitDiopterSchema::Builder::SetAngle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/splitDiopterSchema.h, строка 157 · prototype

```
HD_API Builder & HdSplitDiopterSchema::Builder::SetAngle(const HdFloatDataSourceHandle & angle)
```

Реализация для этой записи пока не установлена.

<a id="sym-772903"></a>

## HdSplitDiopterSchema::Builder::SetOffset1

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/splitDiopterSchema.h, строка 160 · prototype

```
HD_API Builder & HdSplitDiopterSchema::Builder::SetOffset1(const HdFloatDataSourceHandle & offset1)
```

Реализация для этой записи пока не установлена.

<a id="sym-772904"></a>

## HdSplitDiopterSchema::Builder::SetWidth1

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/splitDiopterSchema.h, строка 163 · prototype

```
HD_API Builder & HdSplitDiopterSchema::Builder::SetWidth1(const HdFloatDataSourceHandle & width1)
```

Реализация для этой записи пока не установлена.

<a id="sym-772905"></a>

## HdSplitDiopterSchema::Builder::SetFocusDistance1

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/splitDiopterSchema.h, строка 166 · prototype

```
HD_API Builder & HdSplitDiopterSchema::Builder::SetFocusDistance1(const HdFloatDataSourceHandle & focusDistance1)
```

Реализация для этой записи пока не установлена.

<a id="sym-772906"></a>

## HdSplitDiopterSchema::Builder::SetOffset2

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/splitDiopterSchema.h, строка 169 · prototype

```
HD_API Builder & HdSplitDiopterSchema::Builder::SetOffset2(const HdFloatDataSourceHandle & offset2)
```

Реализация для этой записи пока не установлена.

<a id="sym-772907"></a>

## HdSplitDiopterSchema::Builder::SetWidth2

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/splitDiopterSchema.h, строка 172 · prototype

```
HD_API Builder & HdSplitDiopterSchema::Builder::SetWidth2(const HdFloatDataSourceHandle & width2)
```

Реализация для этой записи пока не установлена.

<a id="sym-772908"></a>

## HdSplitDiopterSchema::Builder::SetFocusDistance2

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/splitDiopterSchema.h, строка 175 · prototype

```
HD_API Builder & HdSplitDiopterSchema::Builder::SetFocusDistance2(const HdFloatDataSourceHandle & focusDistance2)
```

Реализация для этой записи пока не установлена.

<a id="sym-772909"></a>

## HdSplitDiopterSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/splitDiopterSchema.h, строка 180 · prototype

```
HD_API HdContainerDataSourceHandle HdSplitDiopterSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-772910"></a>

## HdSprim::HdSprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sprim.h, строка 38 · prototype

```
HD_API HdSprim::HdSprim(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772911"></a>

## HdSprim::~HdSprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sprim.h, строка 40 · prototype

```
HD_API HdSprim::~HdSprim()
```

Реализация для этой записи пока не установлена.

<a id="sym-772912"></a>

## HdSprim::GetId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sprim.h, строка 45 · function

```
SdfPath const & HdSprim::GetId() const
```

Границы Ctags · строки 45–45

```
45 Возвращает _id
```

<a id="sym-772913"></a>

## HdSprim::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sprim.h, строка 54 · prototype

```
void HdSprim::Sync(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,HdDirtyBits * dirtyBits)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-772914"></a>

## HdSprim::Finalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sprim.h, строка 62 · prototype

```
HD_API void HdSprim::Finalize(HdRenderParam * renderParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-772915"></a>

## HdSprim::GetInitialDirtyBitsMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/sprim.h, строка 67 · prototype

```
HdDirtyBits HdSprim::GetInitialDirtyBitsMask() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-772916"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/subdivisionTagsSchema.h, строка 46 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdSubdivisionTagsSchemaTokens,HD_API,HD_SUBDIVISION_TAGS_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-772917"></a>

## HdSubdivisionTagsSchema::HdSubdivisionTagsSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/subdivisionTagsSchema.h, строка 60 · function

```
HdSubdivisionTagsSchema::HdSubdivisionTagsSchema(HdContainerDataSourceHandle container)
```

AST · строки 60–61

```
61 Инициализирует — : HdSchema(container)
61 Пустое тело функции.
```

<a id="sym-772918"></a>

## HdSubdivisionTagsSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/subdivisionTagsSchema.h, строка 69 · prototype

```
HD_API HdSubdivisionTagsSchema HdSubdivisionTagsSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-772919"></a>

## HdSubdivisionTagsSchema::GetFaceVaryingLinearInterpolation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/subdivisionTagsSchema.h, строка 81 · prototype

```
HD_API HdTokenDataSourceHandle HdSubdivisionTagsSchema::GetFaceVaryingLinearInterpolation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772920"></a>

## HdSubdivisionTagsSchema::GetInterpolateBoundary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/subdivisionTagsSchema.h, строка 84 · prototype

```
HD_API HdTokenDataSourceHandle HdSubdivisionTagsSchema::GetInterpolateBoundary() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772921"></a>

## HdSubdivisionTagsSchema::GetTriangleSubdivisionRule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/subdivisionTagsSchema.h, строка 87 · prototype

```
HD_API HdTokenDataSourceHandle HdSubdivisionTagsSchema::GetTriangleSubdivisionRule() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772922"></a>

## HdSubdivisionTagsSchema::GetCornerIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/subdivisionTagsSchema.h, строка 90 · prototype

```
HD_API HdIntArrayDataSourceHandle HdSubdivisionTagsSchema::GetCornerIndices() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772923"></a>

## HdSubdivisionTagsSchema::GetCornerSharpnesses

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/subdivisionTagsSchema.h, строка 93 · prototype

```
HD_API HdFloatArrayDataSourceHandle HdSubdivisionTagsSchema::GetCornerSharpnesses() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772924"></a>

## HdSubdivisionTagsSchema::GetCreaseIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/subdivisionTagsSchema.h, строка 96 · prototype

```
HD_API HdIntArrayDataSourceHandle HdSubdivisionTagsSchema::GetCreaseIndices() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772925"></a>

## HdSubdivisionTagsSchema::GetCreaseLengths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/subdivisionTagsSchema.h, строка 99 · prototype

```
HD_API HdIntArrayDataSourceHandle HdSubdivisionTagsSchema::GetCreaseLengths() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772926"></a>

## HdSubdivisionTagsSchema::GetCreaseSharpnesses

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/subdivisionTagsSchema.h, строка 102 · prototype

```
HD_API HdFloatArrayDataSourceHandle HdSubdivisionTagsSchema::GetCreaseSharpnesses() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772927"></a>

## HdSubdivisionTagsSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/subdivisionTagsSchema.h, строка 112 · prototype

```
HD_API const TfToken & HdSubdivisionTagsSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-772928"></a>

## HdSubdivisionTagsSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/subdivisionTagsSchema.h, строка 117 · prototype

```
HD_API const HdDataSourceLocator & HdSubdivisionTagsSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772929"></a>

## HdSubdivisionTagsSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/subdivisionTagsSchema.h, строка 133 · prototype

```
HD_API HdContainerDataSourceHandle HdSubdivisionTagsSchema::BuildRetained(const HdTokenDataSourceHandle & faceVaryingLinearInterpolation,const HdTokenDataSourceHandle & interpolateBoundary,const HdTokenDataSourceHandle & triangleSubdivisionRule,const HdIntArrayDataSourceHandle & cornerIndices,const HdFloatArrayDataSourceHandle & cornerSharpnesses,const HdIntArrayDataSourceHandle & creaseIndices,const HdIntArrayDataSourceHandle & creaseLengths,const HdFloatArrayDataSourceHandle & creaseSharpnesses)
```

Реализация для этой записи пока не установлена.

<a id="sym-772930"></a>

## HdSubdivisionTagsSchema::Builder::SetFaceVaryingLinearInterpolation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/subdivisionTagsSchema.h, строка 154 · prototype

```
HD_API Builder & HdSubdivisionTagsSchema::Builder::SetFaceVaryingLinearInterpolation(const HdTokenDataSourceHandle & faceVaryingLinearInterpolation)
```

Реализация для этой записи пока не установлена.

<a id="sym-772931"></a>

## HdSubdivisionTagsSchema::Builder::SetInterpolateBoundary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/subdivisionTagsSchema.h, строка 157 · prototype

```
HD_API Builder & HdSubdivisionTagsSchema::Builder::SetInterpolateBoundary(const HdTokenDataSourceHandle & interpolateBoundary)
```

Реализация для этой записи пока не установлена.

<a id="sym-772932"></a>

## HdSubdivisionTagsSchema::Builder::SetTriangleSubdivisionRule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/subdivisionTagsSchema.h, строка 160 · prototype

```
HD_API Builder & HdSubdivisionTagsSchema::Builder::SetTriangleSubdivisionRule(const HdTokenDataSourceHandle & triangleSubdivisionRule)
```

Реализация для этой записи пока не установлена.

<a id="sym-772933"></a>

## HdSubdivisionTagsSchema::Builder::SetCornerIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/subdivisionTagsSchema.h, строка 163 · prototype

```
HD_API Builder & HdSubdivisionTagsSchema::Builder::SetCornerIndices(const HdIntArrayDataSourceHandle & cornerIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-772934"></a>

## HdSubdivisionTagsSchema::Builder::SetCornerSharpnesses

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/subdivisionTagsSchema.h, строка 166 · prototype

```
HD_API Builder & HdSubdivisionTagsSchema::Builder::SetCornerSharpnesses(const HdFloatArrayDataSourceHandle & cornerSharpnesses)
```

Реализация для этой записи пока не установлена.

<a id="sym-772935"></a>

## HdSubdivisionTagsSchema::Builder::SetCreaseIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/subdivisionTagsSchema.h, строка 169 · prototype

```
HD_API Builder & HdSubdivisionTagsSchema::Builder::SetCreaseIndices(const HdIntArrayDataSourceHandle & creaseIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-772936"></a>

## HdSubdivisionTagsSchema::Builder::SetCreaseLengths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/subdivisionTagsSchema.h, строка 172 · prototype

```
HD_API Builder & HdSubdivisionTagsSchema::Builder::SetCreaseLengths(const HdIntArrayDataSourceHandle & creaseLengths)
```

Реализация для этой записи пока не установлена.

<a id="sym-772937"></a>

## HdSubdivisionTagsSchema::Builder::SetCreaseSharpnesses

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/subdivisionTagsSchema.h, строка 175 · prototype

```
HD_API Builder & HdSubdivisionTagsSchema::Builder::SetCreaseSharpnesses(const HdFloatArrayDataSourceHandle & creaseSharpnesses)
```

Реализация для этой записи пока не установлена.

<a id="sym-772938"></a>

## HdSubdivisionTagsSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/subdivisionTagsSchema.h, строка 180 · prototype

```
HD_API HdContainerDataSourceHandle HdSubdivisionTagsSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-772939"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/systemMessages.h, строка 30 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdSystemMessageTokens,HD_API,HD_SYSTEM_MESSAGE_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-772940"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/systemSchema.h, строка 34 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_REF_PTRS(HdSceneIndexBase)
```

[Одноимённые определения макроса](macros.md#macro-1865)

Комментарий исходника

```
--(BEGIN CUSTOM CODE: Declares)--
```

<a id="sym-772941"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/systemSchema.h, строка 40 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdSystemSchemaTokens,HD_API,HD_SYSTEM_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-772942"></a>

## HdSystemSchema::HdSystemSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/systemSchema.h, строка 59 · function

```
HdSystemSchema::HdSystemSchema(HdContainerDataSourceHandle container)
```

AST · строки 59–60

```
60 Инициализирует — : HdSchema(container)
60 Пустое тело функции.
```

<a id="sym-772943"></a>

## HdSystemSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/systemSchema.h, строка 68 · prototype

```
HD_API HdSystemSchema HdSystemSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-772944"></a>

## HdSystemSchema::GetFromPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/systemSchema.h, строка 81 · prototype

```
HD_API HdDataSourceBaseHandle HdSystemSchema::GetFromPath(HdSceneIndexBaseRefPtr const & inputScene,SdfPath const & fromPath,TfToken const & key,SdfPath * foundAtPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-772945"></a>

## HdSystemSchema::Compose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/systemSchema.h, строка 96 · prototype

```
HD_API HdContainerDataSourceHandle HdSystemSchema::Compose(HdSceneIndexBaseRefPtr const & inputScene,SdfPath const & fromPath,SdfPath * foundAtPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-772946"></a>

## HdSystemSchema::ComposeAsPrimDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/systemSchema.h, строка 109 · prototype

```
HD_API HdContainerDataSourceHandle HdSystemSchema::ComposeAsPrimDataSource(HdSceneIndexBaseRefPtr const & inputScene,SdfPath const & fromPath,SdfPath * foundAtPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-772947"></a>

## HdSystemSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/systemSchema.h, строка 127 · prototype

```
HD_API const TfToken & HdSystemSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-772948"></a>

## HdSystemSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/systemSchema.h, строка 132 · prototype

```
HD_API const HdDataSourceLocator & HdSystemSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772949"></a>

## HdTask::HdTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/task.h, строка 52 · prototype

```
HD_API HdTask::HdTask(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772950"></a>

## HdTask::~HdTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/task.h, строка 55 · prototype

```
HD_API HdTask::~HdTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-772951"></a>

## HdTask::IsConverged

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/task.h, строка 67 · prototype

```
HD_API bool HdTask::IsConverged() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772952"></a>

## HdTask::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/task.h, строка 98 · prototype

```
void HdTask::Sync(HdSceneDelegate * delegate,HdTaskContext * ctx,HdDirtyBits * dirtyBits)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-772953"></a>

## HdTask::Prepare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/task.h, строка 121 · prototype

```
void HdTask::Prepare(HdTaskContext * ctx,HdRenderIndex * renderIndex)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-772954"></a>

## HdTask::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/task.h, строка 133 · prototype

```
void HdTask::Execute(HdTaskContext * ctx)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-772955"></a>

## HdTask::GetRenderTags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/task.h, строка 154 · prototype

```
HD_API const TfTokenVector & HdTask::GetRenderTags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772956"></a>

## HdTask::GetId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/task.h, строка 156 · function

```
SdfPath const & HdTask::GetId() const
```

Границы Ctags · строки 156–156

```
156 Возвращает _id
```

<a id="sym-772957"></a>

## HdTask::GetInitialDirtyBitsMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/task.h, строка 162 · prototype

```
HD_API HdDirtyBits HdTask::GetInitialDirtyBitsMask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772958"></a>

## HdTask::_HasTaskContextData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/task.h, строка 168 · prototype

```
HD_API bool HdTask::_HasTaskContextData(HdTaskContext const * ctx,TfToken const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-772959"></a>

## HdTask::_GetTaskContextData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/task.h, строка 179 · prototype

```
bool HdTask::_GetTaskContextData(HdTaskContext const * ctx,TfToken const & id,T * outValue)
```

[Разбор связанной реализации](symbols-0773.md#sym-772966)

Комментарий исходника

```
Extracts a typed value out of the task context at the given id.
If the id is missing or of the wrong type, the code will
throw a verify error, return false and outValue will be unmodified.
in case of success, the return value is true and the value is
copied into outValue.

outValue must not be null.
```

<a id="sym-772960"></a>

## HdTask::_GetTaskParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/task.h, строка 191 · prototype

```
bool HdTask::_GetTaskParams(HdSceneDelegate * delegate,T * outValue)
```

[Разбор связанной реализации](symbols-0773.md#sym-772967)

Комментарий исходника

```
Extracts a typed value out of the task context at the given id.
If the id is missing or of the wrong type, the code will
throw a verify error, return false and outValue will be unmodified.
in case of success, the return value is true and the value is
copied into outValue.

outValue must not be null.
```

<a id="sym-772961"></a>

## HdTask::_GetTaskRenderTags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/task.h, строка 195 · prototype

```
HD_API TfTokenVector HdTask::_GetTaskRenderTags(HdSceneDelegate * delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-772962"></a>

## HdTask::_GetDriver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/task.h, строка 200 · prototype

```
T HdTask::_GetDriver(HdTaskContext const * ctx,TfToken const & driverName)
```

[Разбор связанной реализации](symbols-0773.md#sym-772968)

Комментарий исходника

```
Extract an object from a HdDriver inside the task context.
Returns nullptr if driver was not found.
```

<a id="sym-772963"></a>

## HdTask::HdTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/task.h, строка 207 · prototype

```
HdTask::HdTask()
```

Явное объявление · строки 207–207

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-772964"></a>

## HdTask::HdTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/task.h, строка 208 · prototype

```
HdTask::HdTask(const HdTask &)
```

Явное объявление · строки 208–208

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-772965"></a>

## HdTask::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/task.h, строка 209 · prototype

```
HdTask & HdTask::operator =(const HdTask &)
```

Явное объявление · строки 209–209

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-772966"></a>

## HdTask::_GetTaskContextData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/task.h, строка 215 · function

```
bool HdTask::_GetTaskContextData(HdTaskContext const * ctx,TfToken const & id,T * outValue)
```

AST · строки 215–241

```
219 Вызывает TF_DEV_AXIOM(outValue != nullptr)
221 Если (!ctx)
222   Возвращает false
225 Объявляет — HdTaskContext::const_iterator valueIt = ctx->find(id);
226 Если (valueIt == ctx->cend())
227   Вызывает TF_CODING_ERROR("Token %s missing from task context", id.GetText())
228   Возвращает false
231 Объявляет — const VtValue &valueVt = (valueIt->second);
232 Если (!valueVt.IsHolding<T>())
233   Вызывает TF_CODING_ERROR("Token %s in task context is of mismatched type", id.GetText())
235   Возвращает false
238 Записывает в *outValue значение valueVt.UncheckedGet<T>()
240 Возвращает true
```

<a id="sym-772967"></a>

## HdTask::_GetTaskParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/task.h, строка 245 · function

```
bool HdTask::_GetTaskParams(HdSceneDelegate * delegate,T * outValue)
```

AST · строки 245–262

```
248 Вызывает TF_DEV_AXIOM(outValue != nullptr)
250 Объявляет — SdfPath const& taskId = GetId();
252 Объявляет — VtValue valueVt = delegate->Get(taskId, HdTokens->params);
253 Если (!valueVt.IsHolding<T>())
254   Вызывает TF_CODING_ERROR("Task params for %s is of unexpected type", taskId.GetText())
256   Возвращает false
259 Записывает в *outValue значение valueVt.UncheckedGet<T>()
261 Возвращает true
```

<a id="sym-772968"></a>

## HdTask::_GetDriver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/task.h, строка 266 · function

```
T HdTask::_GetDriver(HdTaskContext const * ctx,TfToken const & driverName)
```

AST · строки 266–286

```
270 Объявляет — auto it = ctx->find(HdTokens->drivers);
271 Если (it != ctx->end())
272   Объявляет — VtValue const& value = it->second;
273   Если (value.IsHolding<HdDriverVector>())
274     Объявляет — HdDriverVector const& drivers= value.UncheckedGet<HdDriverVector>();
275     Перебор — for (HdDriver* hdDriver : drivers)
276       Если (hdDriver->name == driverName)
277         Если (hdDriver->driver.IsHolding<T>())
278           Возвращает hdDriver->driver.UncheckedGet<T>()
285 Возвращает nullptr
```

<a id="sym-772969"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshSchema.h, строка 41 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdTetMeshSchemaTokens,HD_API,HD_TET_MESH_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-772970"></a>

## HdTetMeshSchema::HdTetMeshSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshSchema.h, строка 55 · function

```
HdTetMeshSchema::HdTetMeshSchema(HdContainerDataSourceHandle container)
```

AST · строки 55–56

```
56 Инициализирует — : HdSchema(container)
56 Пустое тело функции.
```

<a id="sym-772971"></a>

## HdTetMeshSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshSchema.h, строка 64 · prototype

```
HD_API HdTetMeshSchema HdTetMeshSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-772972"></a>

## HdTetMeshSchema::GetTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshSchema.h, строка 76 · prototype

```
HD_API HdTetMeshTopologySchema HdTetMeshSchema::GetTopology() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772973"></a>

## HdTetMeshSchema::GetDoubleSided

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshSchema.h, строка 79 · prototype

```
HD_API HdBoolDataSourceHandle HdTetMeshSchema::GetDoubleSided() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772974"></a>

## HdTetMeshSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshSchema.h, строка 89 · prototype

```
HD_API const TfToken & HdTetMeshSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-772975"></a>

## HdTetMeshSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshSchema.h, строка 94 · prototype

```
HD_API const HdDataSourceLocator & HdTetMeshSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772976"></a>

## HdTetMeshSchema::GetTopologyLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshSchema.h, строка 109 · prototype

```
HD_API const HdDataSourceLocator & HdTetMeshSchema::GetTopologyLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772977"></a>

## HdTetMeshSchema::GetDoubleSidedLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshSchema.h, строка 113 · prototype

```
HD_API const HdDataSourceLocator & HdTetMeshSchema::GetDoubleSidedLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772978"></a>

## HdTetMeshSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshSchema.h, строка 128 · prototype

```
HD_API HdContainerDataSourceHandle HdTetMeshSchema::BuildRetained(const HdContainerDataSourceHandle & topology,const HdBoolDataSourceHandle & doubleSided)
```

Реализация для этой записи пока не установлена.

<a id="sym-772979"></a>

## HdTetMeshSchema::Builder::SetTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshSchema.h, строка 143 · prototype

```
HD_API Builder & HdTetMeshSchema::Builder::SetTopology(const HdContainerDataSourceHandle & topology)
```

Реализация для этой записи пока не установлена.

<a id="sym-772980"></a>

## HdTetMeshSchema::Builder::SetDoubleSided

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshSchema.h, строка 146 · prototype

```
HD_API Builder & HdTetMeshSchema::Builder::SetDoubleSided(const HdBoolDataSourceHandle & doubleSided)
```

Реализация для этой записи пока не установлена.

<a id="sym-772981"></a>

## HdTetMeshSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshSchema.h, строка 151 · prototype

```
HD_API HdContainerDataSourceHandle HdTetMeshSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-772982"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshTopologySchema.h, строка 43 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdTetMeshTopologySchemaTokens,HD_API,HD_TET_MESH_TOPOLOGY_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-772983"></a>

## HdTetMeshTopologySchema::HdTetMeshTopologySchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshTopologySchema.h, строка 57 · function

```
HdTetMeshTopologySchema::HdTetMeshTopologySchema(HdContainerDataSourceHandle container)
```

AST · строки 57–58

```
58 Инициализирует — : HdSchema(container)
58 Пустое тело функции.
```

<a id="sym-772984"></a>

## HdTetMeshTopologySchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshTopologySchema.h, строка 66 · prototype

```
HD_API HdTetMeshTopologySchema HdTetMeshTopologySchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-772985"></a>

## HdTetMeshTopologySchema::GetTetVertexIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshTopologySchema.h, строка 78 · prototype

```
HD_API HdVec4iArrayDataSourceHandle HdTetMeshTopologySchema::GetTetVertexIndices() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772986"></a>

## HdTetMeshTopologySchema::GetSurfaceFaceVertexIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshTopologySchema.h, строка 81 · prototype

```
HD_API HdVec3iArrayDataSourceHandle HdTetMeshTopologySchema::GetSurfaceFaceVertexIndices() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772987"></a>

## HdTetMeshTopologySchema::GetOrientation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshTopologySchema.h, строка 84 · prototype

```
HD_API HdTokenDataSourceHandle HdTetMeshTopologySchema::GetOrientation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-772988"></a>

## HdTetMeshTopologySchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshTopologySchema.h, строка 94 · prototype

```
HD_API const TfToken & HdTetMeshTopologySchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-772989"></a>

## HdTetMeshTopologySchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshTopologySchema.h, строка 99 · prototype

```
HD_API const HdDataSourceLocator & HdTetMeshTopologySchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772990"></a>

## HdTetMeshTopologySchema::GetTetVertexIndicesLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshTopologySchema.h, строка 114 · prototype

```
HD_API const HdDataSourceLocator & HdTetMeshTopologySchema::GetTetVertexIndicesLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772991"></a>

## HdTetMeshTopologySchema::GetSurfaceFaceVertexIndicesLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshTopologySchema.h, строка 118 · prototype

```
HD_API const HdDataSourceLocator & HdTetMeshTopologySchema::GetSurfaceFaceVertexIndicesLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-772992"></a>

## HdTetMeshTopologySchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshTopologySchema.h, строка 133 · prototype

```
HD_API HdContainerDataSourceHandle HdTetMeshTopologySchema::BuildRetained(const HdVec4iArrayDataSourceHandle & tetVertexIndices,const HdVec3iArrayDataSourceHandle & surfaceFaceVertexIndices,const HdTokenDataSourceHandle & orientation)
```

Реализация для этой записи пока не установлена.

<a id="sym-772993"></a>

## HdTetMeshTopologySchema::Builder::SetTetVertexIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshTopologySchema.h, строка 149 · prototype

```
HD_API Builder & HdTetMeshTopologySchema::Builder::SetTetVertexIndices(const HdVec4iArrayDataSourceHandle & tetVertexIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-772994"></a>

## HdTetMeshTopologySchema::Builder::SetSurfaceFaceVertexIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshTopologySchema.h, строка 152 · prototype

```
HD_API Builder & HdTetMeshTopologySchema::Builder::SetSurfaceFaceVertexIndices(const HdVec3iArrayDataSourceHandle & surfaceFaceVertexIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-772995"></a>

## HdTetMeshTopologySchema::Builder::SetOrientation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshTopologySchema.h, строка 155 · prototype

```
HD_API Builder & HdTetMeshTopologySchema::Builder::SetOrientation(const HdTokenDataSourceHandle & orientation)
```

Реализация для этой записи пока не установлена.

<a id="sym-772996"></a>

## HdTetMeshTopologySchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshTopologySchema.h, строка 160 · prototype

```
HD_API HdContainerDataSourceHandle HdTetMeshTopologySchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-772997"></a>

## HdTetMeshTopologySchema::BuildOrientationDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tetMeshTopologySchema.h, строка 176 · prototype

```
HD_API HdTokenDataSourceHandle HdTetMeshTopologySchema::BuildOrientationDataSource(const TfToken & orientation)
```

Реализация для этой записи пока не установлена.

<a id="sym-772998"></a>

## HdResampleNeighbors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/timeSampleArray.h, строка 24 · function

```
PXR_NAMESPACE_OPEN_SCOPE T HdResampleNeighbors(float alpha,const T & v0,const T & v1)
```

Возвращает результат GfLerp с аргументами alpha, v0, v1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает GfLerp(alpha, v0, v1)
```

<a id="sym-772999"></a>

## HdResampleNeighbors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/timeSampleArray.h, строка 31 · function

```
HD_API GfQuatf HdResampleNeighbors(float alpha,const GfQuatf & v0,const GfQuatf & v1)
```

AST · строки 31–36

```
35 Возвращает GfSlerp(double(alpha), v0, v1)
```

<a id="sym-773000"></a>

## HdResampleNeighbors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/timeSampleArray.h, строка 40 · function

```
VtArray<T> HdResampleNeighbors(float alpha,const VtArray<T> & v0,const VtArray<T> & v1)
```

AST · строки 40–49

```
44 Объявляет — VtArray<T> r(v0.size());
45 Цикл — for (size_t i=0; i < r.size(); ++i)
46   Записывает в r[i] значение HdResampleNeighbors(alpha, v0[i], v1[i])
48 Возвращает r
```

