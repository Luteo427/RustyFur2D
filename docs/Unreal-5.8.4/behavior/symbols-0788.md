# Записи 787001–788000

[По модулям](README.md) · [Предыдущий том](symbols-0787.md) · [Следующий том](symbols-0789.md)

<a id="sym-787001"></a>

## UsdImagingDelegate::_ExecuteWorkForTimeUpdate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/delegate.h, строка 623 · prototype

```
void UsdImagingDelegate::_ExecuteWorkForTimeUpdate(_Worker * worker)
```

Комментарий исходника

```
Execute all time update tasks that have been added to the given worker.
```

<a id="sym-787002"></a>

## UsdImagingDelegate::_GatherDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/delegate.h, строка 658 · prototype

```
void UsdImagingDelegate::_GatherDependencies(SdfPath const & subtree,SdfPathVector * affectedCachePaths)
```

Комментарий исходника

```
Appends hydra prim cache paths corresponding to the USD subtree
provided by looking up the dependency map (above).
```

<a id="sym-787003"></a>

## UsdImagingDelegate::_GatherDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/delegate.h, строка 665 · prototype

```
void UsdImagingDelegate::_GatherDependencies(SdfPath const & subtree,_FlattenedDependenciesCacheMap const & cache,SdfPathVector * affectedCachePaths)
```

Реализация для этой записи пока не установлена.

<a id="sym-787004"></a>

## UsdImagingDelegate::_AdapterLookup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/delegate.h, строка 678 · prototype

```
UsdImagingPrimAdapterSharedPtr const & UsdImagingDelegate::_AdapterLookup(UsdPrim const & prim,bool ignoreInstancing=false)
```

Комментарий исходника

```
Only use this method when we think no existing adapter has been
established. For example, during initial Population.
```

<a id="sym-787005"></a>

## UsdImagingDelegate::_AdapterLookup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/delegate.h, строка 681 · prototype

```
UsdImagingPrimAdapterSharedPtr const & UsdImagingDelegate::_AdapterLookup(TfToken const & adapterKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-787006"></a>

## UsdImagingDelegate::_GetHdPrimInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/delegate.h, строка 685 · prototype

```
_HdPrimInfo * UsdImagingDelegate::_GetHdPrimInfo(const SdfPath & cachePath)
```

Комментарий исходника

```
Obtain the prim tracking data for the given cache path.
```

<a id="sym-787007"></a>

## UsdImagingDelegate::_GetDisplayPredicate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/delegate.h, строка 687 · prototype

```
Usd_PrimFlagsConjunction UsdImagingDelegate::_GetDisplayPredicate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787008"></a>

## UsdImagingDelegate::_GetDisplayPredicateForPrototypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/delegate.h, строка 688 · prototype

```
Usd_PrimFlagsConjunction UsdImagingDelegate::_GetDisplayPredicateForPrototypes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787009"></a>

## UsdImagingDelegate::_MarkRenderTagsDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/delegate.h, строка 692 · prototype

```
void UsdImagingDelegate::_MarkRenderTagsDirty()
```

Комментарий исходника

```
Mark render tags dirty for all prims.
This is done in response to toggling the purpose-based display settings.
```

<a id="sym-787010"></a>

## UsdImagingDelegate::UsdImagingDelegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/delegate.h, строка 782 · prototype

```
UsdImagingDelegate::UsdImagingDelegate()
```

Явное объявление · строки 782–782

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-787011"></a>

## UsdImagingDelegate::UsdImagingDelegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/delegate.h, строка 783 · prototype

```
UsdImagingDelegate::UsdImagingDelegate(UsdImagingDelegate const &)
```

Явное объявление · строки 783–783

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-787012"></a>

## UsdImagingDelegate::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/delegate.h, строка 784 · prototype

```
UsdImagingDelegate & UsdImagingDelegate::operator =(UsdImagingDelegate const &)
```

Явное объявление · строки 784–784

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-787013"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/directMaterialBindingSchema.h, строка 40 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(UsdImagingDirectMaterialBindingSchemaTokens,USDIMAGING_API,USD_IMAGING_DIRECT_MATERIAL_BINDING_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-787014"></a>

## UsdImagingDirectMaterialBindingSchema::UsdImagingDirectMaterialBindingSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/directMaterialBindingSchema.h, строка 52 · function

```
UsdImagingDirectMaterialBindingSchema::UsdImagingDirectMaterialBindingSchema(HdContainerDataSourceHandle container)
```

AST · строки 52–53

```
53 Инициализирует — : HdSchema(container)
53 Пустое тело функции.
```

<a id="sym-787015"></a>

## UsdImagingDirectMaterialBindingSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/directMaterialBindingSchema.h, строка 61 · prototype

```
USDIMAGING_API UsdImagingDirectMaterialBindingSchema UsdImagingDirectMaterialBindingSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-787016"></a>

## UsdImagingDirectMaterialBindingSchema::GetMaterialPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/directMaterialBindingSchema.h, строка 73 · prototype

```
USDIMAGING_API HdPathDataSourceHandle UsdImagingDirectMaterialBindingSchema::GetMaterialPath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787017"></a>

## UsdImagingDirectMaterialBindingSchema::GetBindingStrength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/directMaterialBindingSchema.h, строка 76 · prototype

```
USDIMAGING_API HdTokenDataSourceHandle UsdImagingDirectMaterialBindingSchema::GetBindingStrength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787018"></a>

## UsdImagingDirectMaterialBindingSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/directMaterialBindingSchema.h, строка 86 · prototype

```
USDIMAGING_API const TfToken & UsdImagingDirectMaterialBindingSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-787019"></a>

## UsdImagingDirectMaterialBindingSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/directMaterialBindingSchema.h, строка 91 · prototype

```
USDIMAGING_API const HdDataSourceLocator & UsdImagingDirectMaterialBindingSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-787020"></a>

## UsdImagingDirectMaterialBindingSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/directMaterialBindingSchema.h, строка 107 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingDirectMaterialBindingSchema::BuildRetained(const HdPathDataSourceHandle & materialPath,const HdTokenDataSourceHandle & bindingStrength)
```

Реализация для этой записи пока не установлена.

<a id="sym-787021"></a>

## UsdImagingDirectMaterialBindingSchema::Builder::SetMaterialPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/directMaterialBindingSchema.h, строка 122 · prototype

```
USDIMAGING_API Builder & UsdImagingDirectMaterialBindingSchema::Builder::SetMaterialPath(const HdPathDataSourceHandle & materialPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-787022"></a>

## UsdImagingDirectMaterialBindingSchema::Builder::SetBindingStrength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/directMaterialBindingSchema.h, строка 125 · prototype

```
USDIMAGING_API Builder & UsdImagingDirectMaterialBindingSchema::Builder::SetBindingStrength(const HdTokenDataSourceHandle & bindingStrength)
```

Реализация для этой записи пока не установлена.

<a id="sym-787023"></a>

## UsdImagingDirectMaterialBindingSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/directMaterialBindingSchema.h, строка 130 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingDirectMaterialBindingSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-787024"></a>

## UsdImagingDiskLightAdapter::UsdImagingDiskLightAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/diskLightAdapter.h, строка 29 · function

```
UsdImagingDiskLightAdapter::UsdImagingDiskLightAdapter()
```

AST · строки 29–31

```
30 Инициализирует — : UsdImagingLightAdapter()
31 Пустое тело функции.
```

<a id="sym-787025"></a>

## UsdImagingDiskLightAdapter::~UsdImagingDiskLightAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/diskLightAdapter.h, строка 34 · prototype

```
USDIMAGING_API UsdImagingDiskLightAdapter::~UsdImagingDiskLightAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-787026"></a>

## UsdImagingDiskLightAdapter::GetImagingSubprims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/diskLightAdapter.h, строка 41 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingDiskLightAdapter::GetImagingSubprims(UsdPrim const & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787027"></a>

## UsdImagingDiskLightAdapter::GetImagingSubprimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/diskLightAdapter.h, строка 44 · prototype

```
USDIMAGING_API TfToken UsdImagingDiskLightAdapter::GetImagingSubprimType(UsdPrim const & prim,TfToken const & subprim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787028"></a>

## UsdImagingDiskLightAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/diskLightAdapter.h, строка 50 · prototype

```
USDIMAGING_API SdfPath UsdImagingDiskLightAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-787029"></a>

## UsdImagingDiskLightAdapter::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/diskLightAdapter.h, строка 56 · prototype

```
USDIMAGING_API bool UsdImagingDiskLightAdapter::IsSupported(UsdImagingIndexProxy const * index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787030"></a>

## UsdImagingDiskLightAdapter::_RemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/diskLightAdapter.h, строка 59 · prototype

```
void UsdImagingDiskLightAdapter::_RemovePrim(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787031"></a>

## UsdImagingDistantLightAdapter::UsdImagingDistantLightAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/distantLightAdapter.h, строка 29 · function

```
UsdImagingDistantLightAdapter::UsdImagingDistantLightAdapter()
```

AST · строки 29–31

```
30 Инициализирует — : UsdImagingLightAdapter()
31 Пустое тело функции.
```

<a id="sym-787032"></a>

## UsdImagingDistantLightAdapter::~UsdImagingDistantLightAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/distantLightAdapter.h, строка 34 · prototype

```
USDIMAGING_API UsdImagingDistantLightAdapter::~UsdImagingDistantLightAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-787033"></a>

## UsdImagingDistantLightAdapter::GetImagingSubprims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/distantLightAdapter.h, строка 41 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingDistantLightAdapter::GetImagingSubprims(UsdPrim const & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787034"></a>

## UsdImagingDistantLightAdapter::GetImagingSubprimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/distantLightAdapter.h, строка 44 · prototype

```
USDIMAGING_API TfToken UsdImagingDistantLightAdapter::GetImagingSubprimType(UsdPrim const & prim,TfToken const & subprim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787035"></a>

## UsdImagingDistantLightAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/distantLightAdapter.h, строка 50 · prototype

```
USDIMAGING_API SdfPath UsdImagingDistantLightAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-787036"></a>

## UsdImagingDistantLightAdapter::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/distantLightAdapter.h, строка 56 · prototype

```
USDIMAGING_API bool UsdImagingDistantLightAdapter::IsSupported(UsdImagingIndexProxy const * index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787037"></a>

## UsdImagingDistantLightAdapter::_RemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/distantLightAdapter.h, строка 59 · prototype

```
void UsdImagingDistantLightAdapter::_RemovePrim(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787038"></a>

## UsdImagingDomeLightAdapter::UsdImagingDomeLightAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/domeLightAdapter.h, строка 29 · function

```
UsdImagingDomeLightAdapter::UsdImagingDomeLightAdapter()
```

AST · строки 29–31

```
30 Инициализирует — : UsdImagingLightAdapter()
31 Пустое тело функции.
```

<a id="sym-787039"></a>

## UsdImagingDomeLightAdapter::~UsdImagingDomeLightAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/domeLightAdapter.h, строка 34 · prototype

```
USDIMAGING_API UsdImagingDomeLightAdapter::~UsdImagingDomeLightAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-787040"></a>

## UsdImagingDomeLightAdapter::GetImagingSubprims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/domeLightAdapter.h, строка 41 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingDomeLightAdapter::GetImagingSubprims(UsdPrim const & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787041"></a>

## UsdImagingDomeLightAdapter::GetImagingSubprimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/domeLightAdapter.h, строка 44 · prototype

```
USDIMAGING_API TfToken UsdImagingDomeLightAdapter::GetImagingSubprimType(UsdPrim const & prim,TfToken const & subprim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787042"></a>

## UsdImagingDomeLightAdapter::GetImagingSubprimData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/domeLightAdapter.h, строка 48 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingDomeLightAdapter::GetImagingSubprimData(UsdPrim const & prim,TfToken const & subprim,const UsdImagingDataSourceStageGlobals & stageGlobals)
```

Реализация для этой записи пока не установлена.

<a id="sym-787043"></a>

## UsdImagingDomeLightAdapter::InvalidateImagingSubprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/domeLightAdapter.h, строка 53 · prototype

```
USDIMAGING_API HdDataSourceLocatorSet UsdImagingDomeLightAdapter::InvalidateImagingSubprim(UsdPrim const & prim,TfToken const & subprim,TfTokenVector const & properties,UsdImagingPropertyInvalidationType invalidationType)
```

Реализация для этой записи пока не установлена.

<a id="sym-787044"></a>

## UsdImagingDomeLightAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/domeLightAdapter.h, строка 62 · prototype

```
USDIMAGING_API SdfPath UsdImagingDomeLightAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-787045"></a>

## UsdImagingDomeLightAdapter::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/domeLightAdapter.h, строка 67 · prototype

```
USDIMAGING_API bool UsdImagingDomeLightAdapter::IsSupported(UsdImagingIndexProxy const * index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787046"></a>

## UsdImagingDomeLightAdapter::_RemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/domeLightAdapter.h, строка 71 · prototype

```
USDIMAGING_API void UsdImagingDomeLightAdapter::_RemovePrim(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787047"></a>

## UsdImagingDomeLight_1Adapter::UsdImagingDomeLight_1Adapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/domeLight_1Adapter.h, строка 29 · function

```
UsdImagingDomeLight_1Adapter::UsdImagingDomeLight_1Adapter()
```

AST · строки 29–31

```
30 Инициализирует — : UsdImagingLightAdapter()
31 Пустое тело функции.
```

<a id="sym-787048"></a>

## UsdImagingDomeLight_1Adapter::~UsdImagingDomeLight_1Adapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/domeLight_1Adapter.h, строка 34 · prototype

```
USDIMAGING_API UsdImagingDomeLight_1Adapter::~UsdImagingDomeLight_1Adapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-787049"></a>

## UsdImagingDomeLight_1Adapter::GetImagingSubprims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/domeLight_1Adapter.h, строка 41 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingDomeLight_1Adapter::GetImagingSubprims(UsdPrim const & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787050"></a>

## UsdImagingDomeLight_1Adapter::GetImagingSubprimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/domeLight_1Adapter.h, строка 44 · prototype

```
USDIMAGING_API TfToken UsdImagingDomeLight_1Adapter::GetImagingSubprimType(UsdPrim const & prim,TfToken const & subprim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787051"></a>

## UsdImagingDomeLight_1Adapter::GetImagingSubprimData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/domeLight_1Adapter.h, строка 48 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingDomeLight_1Adapter::GetImagingSubprimData(UsdPrim const & prim,TfToken const & subprim,const UsdImagingDataSourceStageGlobals & stageGlobals)
```

Реализация для этой записи пока не установлена.

<a id="sym-787052"></a>

## UsdImagingDomeLight_1Adapter::InvalidateImagingSubprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/domeLight_1Adapter.h, строка 53 · prototype

```
USDIMAGING_API HdDataSourceLocatorSet UsdImagingDomeLight_1Adapter::InvalidateImagingSubprim(UsdPrim const & prim,TfToken const & subprim,TfTokenVector const & properties,UsdImagingPropertyInvalidationType invalidationType)
```

Реализация для этой записи пока не установлена.

<a id="sym-787053"></a>

## UsdImagingDomeLight_1Adapter::GetLightParamValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/domeLight_1Adapter.h, строка 64 · prototype

```
USDIMAGING_API VtValue UsdImagingDomeLight_1Adapter::GetLightParamValue(const UsdPrim & prim,const SdfPath & cachePath,const TfToken & paramName,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787054"></a>

## UsdImagingDomeLight_1Adapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/domeLight_1Adapter.h, строка 71 · prototype

```
USDIMAGING_API SdfPath UsdImagingDomeLight_1Adapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-787055"></a>

## UsdImagingDomeLight_1Adapter::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/domeLight_1Adapter.h, строка 76 · prototype

```
USDIMAGING_API bool UsdImagingDomeLight_1Adapter::IsSupported(UsdImagingIndexProxy const * index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787056"></a>

## UsdImagingDomeLight_1Adapter::_RemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/domeLight_1Adapter.h, строка 80 · prototype

```
USDIMAGING_API void UsdImagingDomeLight_1Adapter::_RemovePrim(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787057"></a>

## UsdImagingDrawModeAdapter::UsdImagingDrawModeAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 28 · prototype

```
UsdImagingDrawModeAdapter::UsdImagingDrawModeAdapter()
```

Вхождение вызова · строки 28–28

```
28 В теле другой функции вызывается UsdImagingDrawModeAdapter(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-787058"></a>

## UsdImagingDrawModeAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 34 · prototype

```
USDIMAGING_API SdfPath UsdImagingDrawModeAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-787059"></a>

## UsdImagingDrawModeAdapter::ShouldCullChildren

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 42 · prototype

```
USDIMAGING_API bool UsdImagingDrawModeAdapter::ShouldCullChildren() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787060"></a>

## UsdImagingDrawModeAdapter::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 47 · prototype

```
USDIMAGING_API bool UsdImagingDrawModeAdapter::IsSupported(UsdImagingIndexProxy const * index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787061"></a>

## UsdImagingDrawModeAdapter::CanPopulateUsdInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 52 · prototype

```
USDIMAGING_API bool UsdImagingDrawModeAdapter::CanPopulateUsdInstance() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787062"></a>

## UsdImagingDrawModeAdapter::TrackVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 59 · prototype

```
USDIMAGING_API void UsdImagingDrawModeAdapter::TrackVariability(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits * timeVaryingBits,UsdImagingInstancerContext const * instancerContext=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787063"></a>

## UsdImagingDrawModeAdapter::UpdateForTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 66 · prototype

```
USDIMAGING_API void UsdImagingDrawModeAdapter::UpdateForTime(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time,HdDirtyBits requestedBits,UsdImagingInstancerContext const * instancerContext=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787064"></a>

## UsdImagingDrawModeAdapter::ProcessPropertyChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 78 · prototype

```
USDIMAGING_API HdDirtyBits UsdImagingDrawModeAdapter::ProcessPropertyChange(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & property)
```

Реализация для этой записи пока не установлена.

<a id="sym-787065"></a>

## UsdImagingDrawModeAdapter::ProcessPrimResync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 85 · prototype

```
USDIMAGING_API void UsdImagingDrawModeAdapter::ProcessPrimResync(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787066"></a>

## UsdImagingDrawModeAdapter::ProcessPrimRemoval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 89 · prototype

```
USDIMAGING_API void UsdImagingDrawModeAdapter::ProcessPrimRemoval(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787067"></a>

## UsdImagingDrawModeAdapter::MarkDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 93 · prototype

```
USDIMAGING_API void UsdImagingDrawModeAdapter::MarkDirty(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits dirty,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787068"></a>

## UsdImagingDrawModeAdapter::MarkTransformDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 99 · prototype

```
USDIMAGING_API void UsdImagingDrawModeAdapter::MarkTransformDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787069"></a>

## UsdImagingDrawModeAdapter::MarkVisibilityDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 104 · prototype

```
USDIMAGING_API void UsdImagingDrawModeAdapter::MarkVisibilityDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787070"></a>

## UsdImagingDrawModeAdapter::MarkMaterialDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 109 · prototype

```
USDIMAGING_API void UsdImagingDrawModeAdapter::MarkMaterialDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787071"></a>

## UsdImagingDrawModeAdapter::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 118 · prototype

```
USDIMAGING_API VtValue UsdImagingDrawModeAdapter::Get(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & key,UsdTimeCode time,VtIntArray * outIndices) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787072"></a>

## UsdImagingDrawModeAdapter::GetCullStyle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 125 · prototype

```
USDIMAGING_API HdCullStyle UsdImagingDrawModeAdapter::GetCullStyle(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787073"></a>

## UsdImagingDrawModeAdapter::GetTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 130 · prototype

```
USDIMAGING_API VtValue UsdImagingDrawModeAdapter::GetTopology(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787074"></a>

## UsdImagingDrawModeAdapter::GetExtent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 135 · prototype

```
USDIMAGING_API GfRange3d UsdImagingDrawModeAdapter::GetExtent(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787075"></a>

## UsdImagingDrawModeAdapter::GetDoubleSided

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 140 · prototype

```
USDIMAGING_API bool UsdImagingDrawModeAdapter::GetDoubleSided(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787076"></a>

## UsdImagingDrawModeAdapter::GetTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 145 · prototype

```
USDIMAGING_API GfMatrix4d UsdImagingDrawModeAdapter::GetTransform(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time,bool ignoreRootTransform=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787077"></a>

## UsdImagingDrawModeAdapter::GetMaterialId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 151 · prototype

```
USDIMAGING_API SdfPath UsdImagingDrawModeAdapter::GetMaterialId(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787078"></a>

## UsdImagingDrawModeAdapter::GetMaterialResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 156 · prototype

```
USDIMAGING_API VtValue UsdImagingDrawModeAdapter::GetMaterialResource(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787079"></a>

## UsdImagingDrawModeAdapter::_RemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 162 · prototype

```
USDIMAGING_API void UsdImagingDrawModeAdapter::_RemovePrim(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787080"></a>

## UsdImagingDrawModeAdapter::_SanityCheckFaceSizes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 168 · prototype

```
void UsdImagingDrawModeAdapter::_SanityCheckFaceSizes(SdfPath const & cachePath,GfRange3d const & extents,uint8_t axes_mask) const
```

Комментарий исходника

```
For cards rendering, check if we're rendering any faces with 0 area;
if so, issue a warning.
```

<a id="sym-787081"></a>

## UsdImagingDrawModeAdapter::_ComputeGeometryData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 172 · prototype

```
void UsdImagingDrawModeAdapter::_ComputeGeometryData(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time,TfToken const & drawMode,VtValue * topology,VtValue * points,GfRange3d * extent,VtValue * uv) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787082"></a>

## UsdImagingDrawModeAdapter::_IsMaterialPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 182 · prototype

```
bool UsdImagingDrawModeAdapter::_IsMaterialPath(SdfPath const & path) const
```

Комментарий исходника

```
Check whether the given cachePath is a path to the draw mode material.
```

<a id="sym-787083"></a>

## UsdImagingDrawModeAdapter::_IsTexturePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 185 · prototype

```
bool UsdImagingDrawModeAdapter::_IsTexturePath(SdfPath const & path) const
```

Комментарий исходника

```
Check whether the given cachePath is a path to a draw mode texture.
```

<a id="sym-787084"></a>

## UsdImagingDrawModeAdapter::_HasVaryingExtent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 188 · prototype

```
bool UsdImagingDrawModeAdapter::_HasVaryingExtent(UsdPrim const & prim) const
```

Комментарий исходника

```
Return true if prim has a time varying extent or extentsHint attribute.
```

<a id="sym-787085"></a>

## UsdImagingDrawModeAdapter::_CheckForTextureVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 191 · prototype

```
void UsdImagingDrawModeAdapter::_CheckForTextureVariability(UsdPrim const & prim,HdDirtyBits dirtyBits,HdDirtyBits * timeVaryingBits) const
```

Комментарий исходника

```
Check if any of the cards texture attributes are marked as time-varying.
```

<a id="sym-787086"></a>

## UsdImagingDrawModeAdapter::_ComputeExtent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 197 · prototype

```
GfRange3d UsdImagingDrawModeAdapter::_ComputeExtent(UsdPrim const & prim,const UsdTimeCode & timecode) const
```

Комментарий исходника

```
Computes the extents of the given prim, using UsdGeomBBoxCache.
The extents are computed for purposes default/proxy/render.
```

<a id="sym-787087"></a>

## UsdImagingDrawModeAdapter::_GenerateOriginGeometry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 201 · prototype

```
void UsdImagingDrawModeAdapter::_GenerateOriginGeometry(VtValue * topo,VtValue * points,GfRange3d const & extents) const
```

Комментарий исходника

```
Generate geometry for "origin" draw mode.
```

<a id="sym-787088"></a>

## UsdImagingDrawModeAdapter::_GenerateBoundsGeometry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 205 · prototype

```
void UsdImagingDrawModeAdapter::_GenerateBoundsGeometry(VtValue * topo,VtValue * points,GfRange3d const & extents) const
```

Комментарий исходника

```
Generate geometry for "bounds" draw mode.
```

<a id="sym-787089"></a>

## UsdImagingDrawModeAdapter::_GenerateCardsGeometry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 209 · prototype

```
void UsdImagingDrawModeAdapter::_GenerateCardsGeometry(VtValue * topo,VtValue * points,GfRange3d const & extents,uint8_t axes_mask,TfToken cardGeometry,bool generateSubsets,UsdPrim const & prim) const
```

Комментарий исходника

```
Generate geometry for "cards" draw mode, cardGeometry "cross" or "box".
```

<a id="sym-787090"></a>

## UsdImagingDrawModeAdapter::_GenerateCardsFromTextureGeometry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 214 · prototype

```
void UsdImagingDrawModeAdapter::_GenerateCardsFromTextureGeometry(VtValue * topo,VtValue * points,VtValue * uv,GfRange3d * extents,UsdPrim const & prim) const
```

Комментарий исходника

```
Generate geometry for "cards" draw mode, cardGeometry "fromTexture".
```

<a id="sym-787091"></a>

## UsdImagingDrawModeAdapter::_GetMatrixFromImageMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 220 · prototype

```
bool UsdImagingDrawModeAdapter::_GetMatrixFromImageMetadata(UsdAttribute const & attr,GfMatrix4d * mat) const
```

Комментарий исходника

```
Given an asset attribute pointing to a texture, pull the "worldtoscreen"
matrix out of image metadata.
```

<a id="sym-787092"></a>

## UsdImagingDrawModeAdapter::_GenerateTextureCoordinates

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeAdapter.h, строка 224 · prototype

```
void UsdImagingDrawModeAdapter::_GenerateTextureCoordinates(VtValue * uv,uint8_t axes_mask) const
```

Комментарий исходника

```
Generate texture coordinates for cards "cross"/"box" mode.
```

<a id="sym-787093"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeSceneIndex.h, строка 18 · prototype

```
TF_DECLARE_REF_PTRS(UsdImagingDrawModeSceneIndex)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-787094"></a>

## UsdImagingDrawModeSceneIndex::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeSceneIndex.h, строка 43 · prototype

```
USDIMAGING_API UsdImagingDrawModeSceneIndexRefPtr UsdImagingDrawModeSceneIndex::New(const HdSceneIndexBaseRefPtr & inputSceneIndex,const HdContainerDataSourceHandle & inputArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-787095"></a>

## UsdImagingDrawModeSceneIndex::~UsdImagingDrawModeSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeSceneIndex.h, строка 47 · prototype

```
USDIMAGING_API UsdImagingDrawModeSceneIndex::~UsdImagingDrawModeSceneIndex()
```

Реализация для этой записи пока не установлена.

<a id="sym-787096"></a>

## UsdImagingDrawModeSceneIndex::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeSceneIndex.h, строка 50 · prototype

```
USDIMAGING_API HdSceneIndexPrim UsdImagingDrawModeSceneIndex::GetPrim(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787097"></a>

## UsdImagingDrawModeSceneIndex::GetChildPrimPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeSceneIndex.h, строка 52 · prototype

```
USDIMAGING_API SdfPathVector UsdImagingDrawModeSceneIndex::GetChildPrimPaths(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787098"></a>

## UsdImagingDrawModeSceneIndex::UsdImagingDrawModeSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeSceneIndex.h, строка 55 · prototype

```
UsdImagingDrawModeSceneIndex::UsdImagingDrawModeSceneIndex(const HdSceneIndexBaseRefPtr & inputSceneIndex,const HdContainerDataSourceHandle & inputArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-787099"></a>

## UsdImagingDrawModeSceneIndex::_PrimsAdded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeSceneIndex.h, строка 59 · prototype

```
void UsdImagingDrawModeSceneIndex::_PrimsAdded(const HdSceneIndexBase & sender,const HdSceneIndexObserver::AddedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787100"></a>

## UsdImagingDrawModeSceneIndex::_PrimsRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeSceneIndex.h, строка 63 · prototype

```
void UsdImagingDrawModeSceneIndex::_PrimsRemoved(const HdSceneIndexBase & sender,const HdSceneIndexObserver::RemovedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787101"></a>

## UsdImagingDrawModeSceneIndex::_PrimsDirtied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeSceneIndex.h, строка 67 · prototype

```
void UsdImagingDrawModeSceneIndex::_PrimsDirtied(const HdSceneIndexBase & sender,const HdSceneIndexObserver::DirtiedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787102"></a>

## UsdImagingDrawModeSceneIndex::_DeleteSubtree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeSceneIndex.h, строка 73 · prototype

```
void UsdImagingDrawModeSceneIndex::_DeleteSubtree(const SdfPath & path)
```

Комментарий исходника

```
Delete path and all descendents from _prims.
```

<a id="sym-787103"></a>

## UsdImagingDrawModeSceneIndex::_RecursePrims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeSceneIndex.h, строка 78 · prototype

```
void UsdImagingDrawModeSceneIndex::_RecursePrims(const TfToken & drawMode,const SdfPath & path,const HdSceneIndexPrim & prim,HdSceneIndexObserver::AddedPrimEntries * entries)
```

Комментарий исходника

```
Pull prim at path and recursively its descendants from input
scene index - stopping the recursion when a prim with
non-default drawmode is hit. When a prim has non-trivial drawmode,
the DrawModeStandin object is instantiated instead.
```

<a id="sym-787104"></a>

## UsdImagingDrawModeSceneIndex::_FindStandinForPrimOrAncestor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/drawModeSceneIndex.h, строка 88 · prototype

```
UsdImaging_DrawModeStandinSharedPtr UsdImagingDrawModeSceneIndex::_FindStandinForPrimOrAncestor(const SdfPath & path,bool * isPathDescendant=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787105"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/extentResolvingSceneIndex.h, строка 23 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(UsdImagingExtentResolvingSceneIndexTokens,USDIMAGING_API,USDIMAGINGEXTENTRESOLVINGSCENEINDEX_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-787106"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/extentResolvingSceneIndex.h, строка 27 · prototype

```
TF_DECLARE_REF_PTRS(UsdImagingExtentResolvingSceneIndex)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-787107"></a>

## UsdImagingExtentResolvingSceneIndex::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/extentResolvingSceneIndex.h, строка 48 · prototype

```
USDIMAGING_API UsdImagingExtentResolvingSceneIndexRefPtr UsdImagingExtentResolvingSceneIndex::New(HdSceneIndexBaseRefPtr const & inputSceneIndex,HdContainerDataSourceHandle const & inputArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-787108"></a>

## UsdImagingExtentResolvingSceneIndex::~UsdImagingExtentResolvingSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/extentResolvingSceneIndex.h, строка 52 · prototype

```
USDIMAGING_API UsdImagingExtentResolvingSceneIndex::~UsdImagingExtentResolvingSceneIndex()
```

Реализация для этой записи пока не установлена.

<a id="sym-787109"></a>

## UsdImagingExtentResolvingSceneIndex::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/extentResolvingSceneIndex.h, строка 55 · prototype

```
USDIMAGING_API HdSceneIndexPrim UsdImagingExtentResolvingSceneIndex::GetPrim(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787110"></a>

## UsdImagingExtentResolvingSceneIndex::GetChildPrimPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/extentResolvingSceneIndex.h, строка 57 · prototype

```
USDIMAGING_API SdfPathVector UsdImagingExtentResolvingSceneIndex::GetChildPrimPaths(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787111"></a>

## UsdImagingExtentResolvingSceneIndex::UsdImagingExtentResolvingSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/extentResolvingSceneIndex.h, строка 60 · prototype

```
UsdImagingExtentResolvingSceneIndex::UsdImagingExtentResolvingSceneIndex(HdSceneIndexBaseRefPtr const & inputSceneIndex,HdContainerDataSourceHandle const & inputArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-787112"></a>

## UsdImagingExtentResolvingSceneIndex::_PrimsAdded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/extentResolvingSceneIndex.h, строка 64 · prototype

```
void UsdImagingExtentResolvingSceneIndex::_PrimsAdded(const HdSceneIndexBase & sender,const HdSceneIndexObserver::AddedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787113"></a>

## UsdImagingExtentResolvingSceneIndex::_PrimsRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/extentResolvingSceneIndex.h, строка 68 · prototype

```
void UsdImagingExtentResolvingSceneIndex::_PrimsRemoved(const HdSceneIndexBase & sender,const HdSceneIndexObserver::RemovedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787114"></a>

## UsdImagingExtentResolvingSceneIndex::_PrimsDirtied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/extentResolvingSceneIndex.h, строка 72 · prototype

```
void UsdImagingExtentResolvingSceneIndex::_PrimsDirtied(const HdSceneIndexBase & sender,const HdSceneIndexObserver::DirtiedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787115"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/extentsHintSchema.h, строка 23 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(UsdImagingExtentsHintSchemaTokens,USDIMAGING_API,USDIMAGINGEXTENTSHINT_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-787116"></a>

## UsdImagingExtentsHintSchema::UsdImagingExtentsHintSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/extentsHintSchema.h, строка 29 · function

```
UsdImagingExtentsHintSchema::UsdImagingExtentsHintSchema(HdContainerDataSourceHandle container)
```

AST · строки 29–30

```
30 Инициализирует — : HdSchema(container)
30 Пустое тело функции.
```

<a id="sym-787117"></a>

## UsdImagingExtentsHintSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/extentsHintSchema.h, строка 34 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingExtentsHintSchema::BuildRetained(size_t count,const TfToken * names,const HdDataSourceBaseHandle * values)
```

Реализация для этой записи пока не установлена.

<a id="sym-787118"></a>

## UsdImagingExtentsHintSchema::GetExtent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/extentsHintSchema.h, строка 40 · prototype

```
USDIMAGING_API HdExtentSchema UsdImagingExtentsHintSchema::GetExtent(const TfToken & purpose)
```

Реализация для этой записи пока не установлена.

<a id="sym-787119"></a>

## UsdImagingExtentsHintSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/extentsHintSchema.h, строка 43 · prototype

```
USDIMAGING_API UsdImagingExtentsHintSchema UsdImagingExtentsHintSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-787120"></a>

## UsdImagingExtentsHintSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/extentsHintSchema.h, строка 49 · prototype

```
USDIMAGING_API const TfToken & UsdImagingExtentsHintSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-787121"></a>

## UsdImagingExtentsHintSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/extentsHintSchema.h, строка 54 · prototype

```
USDIMAGING_API const HdDataSourceLocator & UsdImagingExtentsHintSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-787122"></a>

## UsdImagingFieldAdapter::UsdImagingFieldAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/fieldAdapter.h, строка 30 · function

```
UsdImagingFieldAdapter::UsdImagingFieldAdapter()
```

AST · строки 30–32

```
31 Инициализирует — : UsdImagingPrimAdapter()
32 Пустое тело функции.
```

<a id="sym-787123"></a>

## UsdImagingFieldAdapter::~UsdImagingFieldAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/fieldAdapter.h, строка 35 · prototype

```
USDIMAGING_API UsdImagingFieldAdapter::~UsdImagingFieldAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-787124"></a>

## UsdImagingFieldAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/fieldAdapter.h, строка 38 · prototype

```
USDIMAGING_API SdfPath UsdImagingFieldAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-787125"></a>

## UsdImagingFieldAdapter::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/fieldAdapter.h, строка 44 · prototype

```
USDIMAGING_API bool UsdImagingFieldAdapter::IsSupported(UsdImagingIndexProxy const * index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787126"></a>

## UsdImagingFieldAdapter::TrackVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/fieldAdapter.h, строка 52 · prototype

```
USDIMAGING_API void UsdImagingFieldAdapter::TrackVariability(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits * timeVaryingBits,UsdImagingInstancerContext const * instancerContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787127"></a>

## UsdImagingFieldAdapter::UpdateForTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/fieldAdapter.h, строка 61 · prototype

```
USDIMAGING_API void UsdImagingFieldAdapter::UpdateForTime(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time,HdDirtyBits requestedBits,UsdImagingInstancerContext const * instancerContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787128"></a>

## UsdImagingFieldAdapter::ProcessPropertyChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/fieldAdapter.h, строка 75 · prototype

```
USDIMAGING_API HdDirtyBits UsdImagingFieldAdapter::ProcessPropertyChange(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & propertyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-787129"></a>

## UsdImagingFieldAdapter::MarkDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/fieldAdapter.h, строка 80 · prototype

```
USDIMAGING_API void UsdImagingFieldAdapter::MarkDirty(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits dirty,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787130"></a>

## UsdImagingFieldAdapter::MarkTransformDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/fieldAdapter.h, строка 86 · prototype

```
USDIMAGING_API void UsdImagingFieldAdapter::MarkTransformDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787131"></a>

## UsdImagingFieldAdapter::MarkVisibilityDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/fieldAdapter.h, строка 91 · prototype

```
USDIMAGING_API void UsdImagingFieldAdapter::MarkVisibilityDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787132"></a>

## UsdImagingFieldAdapter::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/fieldAdapter.h, строка 100 · prototype

```
USDIMAGING_API VtValue UsdImagingFieldAdapter::Get(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & key,UsdTimeCode time,VtIntArray * outIndices) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787133"></a>

## UsdImagingFieldAdapter::GetPrimTypeToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/fieldAdapter.h, строка 112 · prototype

```
USDIMAGING_API TfToken UsdImagingFieldAdapter::GetPrimTypeToken() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-787134"></a>

## UsdImagingFieldAdapter::_RemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/fieldAdapter.h, строка 116 · prototype

```
USDIMAGING_API void UsdImagingFieldAdapter::_RemovePrim(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787135"></a>

## UsdImagingFlattenedDataSourceProviders

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/flattenedDataSourceProviders.h, строка 23 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE USDIMAGING_API HdContainerDataSourceHandle UsdImagingFlattenedDataSourceProviders()
```

Реализация для этой записи пока не установлена.

<a id="sym-787136"></a>

## UsdImagingFlattenedGeomModelDataSourceProvider::GetFlattenedDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/flattenedGeomModelDataSourceProvider.h, строка 20 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingFlattenedGeomModelDataSourceProvider::GetFlattenedDataSource(const Context &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787137"></a>

## UsdImagingFlattenedGeomModelDataSourceProvider::ComputeDirtyLocatorsForDescendants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/flattenedGeomModelDataSourceProvider.h, строка 24 · prototype

```
USDIMAGING_API void UsdImagingFlattenedGeomModelDataSourceProvider::ComputeDirtyLocatorsForDescendants(HdDataSourceLocatorSet * locators) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787138"></a>

## UsdImagingFlattenedGeomModelDataSourceProvider::~UsdImagingFlattenedGeomModelDataSourceProvider

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/flattenedGeomModelDataSourceProvider.h, строка 30 · prototype

```
USDIMAGING_API UsdImagingFlattenedGeomModelDataSourceProvider::~UsdImagingFlattenedGeomModelDataSourceProvider()
```

Реализация для этой записи пока не установлена.

<a id="sym-787139"></a>

## UsdImagingFlattenedMaterialBindingsDataSourceProvider::GetFlattenedDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/flattenedMaterialBindingsDataSourceProvider.h, строка 20 · prototype

```
HD_API HdContainerDataSourceHandle UsdImagingFlattenedMaterialBindingsDataSourceProvider::GetFlattenedDataSource(const Context &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787140"></a>

## UsdImagingFlattenedMaterialBindingsDataSourceProvider::ComputeDirtyLocatorsForDescendants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/flattenedMaterialBindingsDataSourceProvider.h, строка 24 · prototype

```
HD_API void UsdImagingFlattenedMaterialBindingsDataSourceProvider::ComputeDirtyLocatorsForDescendants(HdDataSourceLocatorSet * locators) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787141"></a>

## UsdImagingGeomModelAPIAdapter::GetImagingSubprimData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelAPIAdapter.h, строка 21 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingGeomModelAPIAdapter::GetImagingSubprimData(UsdPrim const & prim,TfToken const & subprim,TfToken const & appliedInstanceName,const UsdImagingDataSourceStageGlobals & stageGlobals)
```

Реализация для этой записи пока не установлена.

<a id="sym-787142"></a>

## UsdImagingGeomModelAPIAdapter::InvalidateImagingSubprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelAPIAdapter.h, строка 28 · prototype

```
USDIMAGING_API HdDataSourceLocatorSet UsdImagingGeomModelAPIAdapter::InvalidateImagingSubprim(UsdPrim const & prim,TfToken const & subprim,TfToken const & appliedInstanceName,TfTokenVector const & properties,UsdImagingPropertyInvalidationType invalidationType)
```

Реализация для этой записи пока не установлена.

<a id="sym-787143"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 56 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(UsdImagingGeomModelSchemaTokens,USDIMAGING_API,USD_IMAGING_GEOM_MODEL_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-787144"></a>

## UsdImagingGeomModelSchema::UsdImagingGeomModelSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 68 · function

```
UsdImagingGeomModelSchema::UsdImagingGeomModelSchema(HdContainerDataSourceHandle container)
```

AST · строки 68–69

```
69 Инициализирует — : HdSchema(container)
69 Пустое тело функции.
```

<a id="sym-787145"></a>

## UsdImagingGeomModelSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 77 · prototype

```
USDIMAGING_API UsdImagingGeomModelSchema UsdImagingGeomModelSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-787146"></a>

## UsdImagingGeomModelSchema::GetDrawMode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 89 · prototype

```
USDIMAGING_API HdTokenDataSourceHandle UsdImagingGeomModelSchema::GetDrawMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787147"></a>

## UsdImagingGeomModelSchema::GetApplyDrawMode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 92 · prototype

```
USDIMAGING_API HdBoolDataSourceHandle UsdImagingGeomModelSchema::GetApplyDrawMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787148"></a>

## UsdImagingGeomModelSchema::GetDrawModeColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 95 · prototype

```
USDIMAGING_API HdVec3fDataSourceHandle UsdImagingGeomModelSchema::GetDrawModeColor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787149"></a>

## UsdImagingGeomModelSchema::GetCardGeometry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 98 · prototype

```
USDIMAGING_API HdTokenDataSourceHandle UsdImagingGeomModelSchema::GetCardGeometry() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787150"></a>

## UsdImagingGeomModelSchema::GetCardTextureXPos

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 101 · prototype

```
USDIMAGING_API HdAssetPathDataSourceHandle UsdImagingGeomModelSchema::GetCardTextureXPos() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787151"></a>

## UsdImagingGeomModelSchema::GetCardTextureYPos

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 104 · prototype

```
USDIMAGING_API HdAssetPathDataSourceHandle UsdImagingGeomModelSchema::GetCardTextureYPos() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787152"></a>

## UsdImagingGeomModelSchema::GetCardTextureZPos

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 107 · prototype

```
USDIMAGING_API HdAssetPathDataSourceHandle UsdImagingGeomModelSchema::GetCardTextureZPos() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787153"></a>

## UsdImagingGeomModelSchema::GetCardTextureXNeg

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 110 · prototype

```
USDIMAGING_API HdAssetPathDataSourceHandle UsdImagingGeomModelSchema::GetCardTextureXNeg() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787154"></a>

## UsdImagingGeomModelSchema::GetCardTextureYNeg

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 113 · prototype

```
USDIMAGING_API HdAssetPathDataSourceHandle UsdImagingGeomModelSchema::GetCardTextureYNeg() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787155"></a>

## UsdImagingGeomModelSchema::GetCardTextureZNeg

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 116 · prototype

```
USDIMAGING_API HdAssetPathDataSourceHandle UsdImagingGeomModelSchema::GetCardTextureZNeg() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787156"></a>

## UsdImagingGeomModelSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 126 · prototype

```
USDIMAGING_API const TfToken & UsdImagingGeomModelSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-787157"></a>

## UsdImagingGeomModelSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 131 · prototype

```
USDIMAGING_API const HdDataSourceLocator & UsdImagingGeomModelSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-787158"></a>

## UsdImagingGeomModelSchema::GetDrawModeLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 146 · prototype

```
USDIMAGING_API const HdDataSourceLocator & UsdImagingGeomModelSchema::GetDrawModeLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-787159"></a>

## UsdImagingGeomModelSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 161 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingGeomModelSchema::BuildRetained(const HdTokenDataSourceHandle & drawMode,const HdBoolDataSourceHandle & applyDrawMode,const HdVec3fDataSourceHandle & drawModeColor,const HdTokenDataSourceHandle & cardGeometry,const HdAssetPathDataSourceHandle & cardTextureXPos,const HdAssetPathDataSourceHandle & cardTextureYPos,const HdAssetPathDataSourceHandle & cardTextureZPos,const HdAssetPathDataSourceHandle & cardTextureXNeg,const HdAssetPathDataSourceHandle & cardTextureYNeg,const HdAssetPathDataSourceHandle & cardTextureZNeg)
```

Реализация для этой записи пока не установлена.

<a id="sym-787160"></a>

## UsdImagingGeomModelSchema::Builder::SetDrawMode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 184 · prototype

```
USDIMAGING_API Builder & UsdImagingGeomModelSchema::Builder::SetDrawMode(const HdTokenDataSourceHandle & drawMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-787161"></a>

## UsdImagingGeomModelSchema::Builder::SetApplyDrawMode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 187 · prototype

```
USDIMAGING_API Builder & UsdImagingGeomModelSchema::Builder::SetApplyDrawMode(const HdBoolDataSourceHandle & applyDrawMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-787162"></a>

## UsdImagingGeomModelSchema::Builder::SetDrawModeColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 190 · prototype

```
USDIMAGING_API Builder & UsdImagingGeomModelSchema::Builder::SetDrawModeColor(const HdVec3fDataSourceHandle & drawModeColor)
```

Реализация для этой записи пока не установлена.

<a id="sym-787163"></a>

## UsdImagingGeomModelSchema::Builder::SetCardGeometry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 193 · prototype

```
USDIMAGING_API Builder & UsdImagingGeomModelSchema::Builder::SetCardGeometry(const HdTokenDataSourceHandle & cardGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-787164"></a>

## UsdImagingGeomModelSchema::Builder::SetCardTextureXPos

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 196 · prototype

```
USDIMAGING_API Builder & UsdImagingGeomModelSchema::Builder::SetCardTextureXPos(const HdAssetPathDataSourceHandle & cardTextureXPos)
```

Реализация для этой записи пока не установлена.

<a id="sym-787165"></a>

## UsdImagingGeomModelSchema::Builder::SetCardTextureYPos

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 199 · prototype

```
USDIMAGING_API Builder & UsdImagingGeomModelSchema::Builder::SetCardTextureYPos(const HdAssetPathDataSourceHandle & cardTextureYPos)
```

Реализация для этой записи пока не установлена.

<a id="sym-787166"></a>

## UsdImagingGeomModelSchema::Builder::SetCardTextureZPos

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 202 · prototype

```
USDIMAGING_API Builder & UsdImagingGeomModelSchema::Builder::SetCardTextureZPos(const HdAssetPathDataSourceHandle & cardTextureZPos)
```

Реализация для этой записи пока не установлена.

<a id="sym-787167"></a>

## UsdImagingGeomModelSchema::Builder::SetCardTextureXNeg

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 205 · prototype

```
USDIMAGING_API Builder & UsdImagingGeomModelSchema::Builder::SetCardTextureXNeg(const HdAssetPathDataSourceHandle & cardTextureXNeg)
```

Реализация для этой записи пока не установлена.

<a id="sym-787168"></a>

## UsdImagingGeomModelSchema::Builder::SetCardTextureYNeg

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 208 · prototype

```
USDIMAGING_API Builder & UsdImagingGeomModelSchema::Builder::SetCardTextureYNeg(const HdAssetPathDataSourceHandle & cardTextureYNeg)
```

Реализация для этой записи пока не установлена.

<a id="sym-787169"></a>

## UsdImagingGeomModelSchema::Builder::SetCardTextureZNeg

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 211 · prototype

```
USDIMAGING_API Builder & UsdImagingGeomModelSchema::Builder::SetCardTextureZNeg(const HdAssetPathDataSourceHandle & cardTextureZNeg)
```

Реализация для этой записи пока не установлена.

<a id="sym-787170"></a>

## UsdImagingGeomModelSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 216 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingGeomModelSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-787171"></a>

## UsdImagingGeomModelSchema::BuildDrawModeDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 242 · prototype

```
USDIMAGING_API HdTokenDataSourceHandle UsdImagingGeomModelSchema::BuildDrawModeDataSource(const TfToken & drawMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-787172"></a>

## UsdImagingGeomModelSchema::BuildCardGeometryDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomModelSchema.h, строка 253 · prototype

```
USDIMAGING_API HdTokenDataSourceHandle UsdImagingGeomModelSchema::BuildCardGeometryDataSource(const TfToken & cardGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-787173"></a>

## UsdImagingGeomSubsetAdapter::UsdImagingGeomSubsetAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomSubsetAdapter.h, строка 33 · function

```
UsdImagingGeomSubsetAdapter::UsdImagingGeomSubsetAdapter()
```

AST · строки 33–35

```
34 Инициализирует — : BaseAdapter()
35 Пустое тело функции.
```

<a id="sym-787174"></a>

## UsdImagingGeomSubsetAdapter::~UsdImagingGeomSubsetAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomSubsetAdapter.h, строка 38 · prototype

```
USDIMAGING_API UsdImagingGeomSubsetAdapter::~UsdImagingGeomSubsetAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-787175"></a>

## UsdImagingGeomSubsetAdapter::GetImagingSubprims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomSubsetAdapter.h, строка 45 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingGeomSubsetAdapter::GetImagingSubprims(const UsdPrim & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787176"></a>

## UsdImagingGeomSubsetAdapter::GetImagingSubprimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomSubsetAdapter.h, строка 48 · prototype

```
USDIMAGING_API TfToken UsdImagingGeomSubsetAdapter::GetImagingSubprimType(const UsdPrim & prim,const TfToken & subprim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787177"></a>

## UsdImagingGeomSubsetAdapter::GetImagingSubprimData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomSubsetAdapter.h, строка 53 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingGeomSubsetAdapter::GetImagingSubprimData(const UsdPrim & prim,const TfToken & subprim,const UsdImagingDataSourceStageGlobals & stageGlobals)
```

Реализация для этой записи пока не установлена.

<a id="sym-787178"></a>

## UsdImagingGeomSubsetAdapter::InvalidateImagingSubprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomSubsetAdapter.h, строка 59 · prototype

```
USDIMAGING_API HdDataSourceLocatorSet UsdImagingGeomSubsetAdapter::InvalidateImagingSubprim(const UsdPrim & prim,const TfToken & subprim,const TfTokenVector & properties,UsdImagingPropertyInvalidationType invalidationType)
```

Реализация для этой записи пока не установлена.

<a id="sym-787179"></a>

## UsdImagingGeomSubsetAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomSubsetAdapter.h, строка 70 · prototype

```
USDIMAGING_API SdfPath UsdImagingGeomSubsetAdapter::Populate(const UsdPrim & prim,UsdImagingIndexProxy * index,const UsdImagingInstancerContext * instancerCtx=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-787180"></a>

## UsdImagingGeomSubsetAdapter::TrackVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomSubsetAdapter.h, строка 76 · function

```
USDIMAGING_API void UsdImagingGeomSubsetAdapter::TrackVariability(const UsdPrim & prim,const SdfPath & cachePath,HdDirtyBits * timeVaryingBits,const UsdImagingInstancerContext * instancerCtx=nullptr) const
```

AST · строки 76–81

```
81 Пустое тело функции.
```

<a id="sym-787181"></a>

## UsdImagingGeomSubsetAdapter::UpdateForTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomSubsetAdapter.h, строка 84 · function

```
USDIMAGING_API void UsdImagingGeomSubsetAdapter::UpdateForTime(const UsdPrim & prim,const SdfPath & cachePath,UsdTimeCode time,HdDirtyBits requestedBits,const UsdImagingInstancerContext * instancerCtx=nullptr) const
```

AST · строки 84–90

```
90 Пустое тело функции.
```

<a id="sym-787182"></a>

## UsdImagingGeomSubsetAdapter::ProcessPropertyChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomSubsetAdapter.h, строка 93 · prototype

```
USDIMAGING_API HdDirtyBits UsdImagingGeomSubsetAdapter::ProcessPropertyChange(const UsdPrim & prim,const SdfPath & cachePath,const TfToken & propertyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-787183"></a>

## UsdImagingGeomSubsetAdapter::MarkDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomSubsetAdapter.h, строка 99 · function

```
USDIMAGING_API void UsdImagingGeomSubsetAdapter::MarkDirty(const UsdPrim & prim,const SdfPath & cachePath,HdDirtyBits dirty,UsdImagingIndexProxy * index)
```

AST · строки 99–104

```
104 Пустое тело функции.
```

<a id="sym-787184"></a>

## UsdImagingGeomSubsetAdapter::_RemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomSubsetAdapter.h, строка 108 · function

```
USDIMAGING_API void UsdImagingGeomSubsetAdapter::_RemovePrim(const SdfPath & cachePath,UsdImagingIndexProxy * index)
```

AST · строки 108–111

```
111 Пустое тело функции.
```

<a id="sym-787185"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomXformVectorsSchema.h, строка 43 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(UsdImagingGeomXformVectorsSchemaTokens,USDIMAGING_API,USD_IMAGING_GEOM_XFORM_VECTORS_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-787186"></a>

## UsdImagingGeomXformVectorsSchema::UsdImagingGeomXformVectorsSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomXformVectorsSchema.h, строка 65 · function

```
UsdImagingGeomXformVectorsSchema::UsdImagingGeomXformVectorsSchema(HdContainerDataSourceHandle container)
```

AST · строки 65–66

```
66 Инициализирует — : HdSchema(container)
66 Пустое тело функции.
```

<a id="sym-787187"></a>

## UsdImagingGeomXformVectorsSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomXformVectorsSchema.h, строка 74 · prototype

```
USDIMAGING_API UsdImagingGeomXformVectorsSchema UsdImagingGeomXformVectorsSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-787188"></a>

## UsdImagingGeomXformVectorsSchema::GetTranslation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomXformVectorsSchema.h, строка 86 · prototype

```
USDIMAGING_API HdVec3dDataSourceHandle UsdImagingGeomXformVectorsSchema::GetTranslation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787189"></a>

## UsdImagingGeomXformVectorsSchema::GetRotation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomXformVectorsSchema.h, строка 89 · prototype

```
USDIMAGING_API HdVec3fDataSourceHandle UsdImagingGeomXformVectorsSchema::GetRotation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787190"></a>

## UsdImagingGeomXformVectorsSchema::GetRotationOrder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomXformVectorsSchema.h, строка 92 · prototype

```
USDIMAGING_API HdTokenDataSourceHandle UsdImagingGeomXformVectorsSchema::GetRotationOrder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787191"></a>

## UsdImagingGeomXformVectorsSchema::GetScale

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomXformVectorsSchema.h, строка 95 · prototype

```
USDIMAGING_API HdVec3fDataSourceHandle UsdImagingGeomXformVectorsSchema::GetScale() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787192"></a>

## UsdImagingGeomXformVectorsSchema::GetPivot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomXformVectorsSchema.h, строка 98 · prototype

```
USDIMAGING_API HdVec3fDataSourceHandle UsdImagingGeomXformVectorsSchema::GetPivot() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787193"></a>

## UsdImagingGeomXformVectorsSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomXformVectorsSchema.h, строка 108 · prototype

```
USDIMAGING_API const TfToken & UsdImagingGeomXformVectorsSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-787194"></a>

## UsdImagingGeomXformVectorsSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomXformVectorsSchema.h, строка 113 · prototype

```
USDIMAGING_API const HdDataSourceLocator & UsdImagingGeomXformVectorsSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-787195"></a>

## UsdImagingGeomXformVectorsSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomXformVectorsSchema.h, строка 129 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingGeomXformVectorsSchema::BuildRetained(const HdVec3dDataSourceHandle & translation,const HdVec3fDataSourceHandle & rotation,const HdTokenDataSourceHandle & rotationOrder,const HdVec3fDataSourceHandle & scale,const HdVec3fDataSourceHandle & pivot)
```

Реализация для этой записи пока не установлена.

<a id="sym-787196"></a>

## UsdImagingGeomXformVectorsSchema::Builder::SetTranslation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomXformVectorsSchema.h, строка 147 · prototype

```
USDIMAGING_API Builder & UsdImagingGeomXformVectorsSchema::Builder::SetTranslation(const HdVec3dDataSourceHandle & translation)
```

Реализация для этой записи пока не установлена.

<a id="sym-787197"></a>

## UsdImagingGeomXformVectorsSchema::Builder::SetRotation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomXformVectorsSchema.h, строка 150 · prototype

```
USDIMAGING_API Builder & UsdImagingGeomXformVectorsSchema::Builder::SetRotation(const HdVec3fDataSourceHandle & rotation)
```

Реализация для этой записи пока не установлена.

<a id="sym-787198"></a>

## UsdImagingGeomXformVectorsSchema::Builder::SetRotationOrder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomXformVectorsSchema.h, строка 153 · prototype

```
USDIMAGING_API Builder & UsdImagingGeomXformVectorsSchema::Builder::SetRotationOrder(const HdTokenDataSourceHandle & rotationOrder)
```

Реализация для этой записи пока не установлена.

<a id="sym-787199"></a>

## UsdImagingGeomXformVectorsSchema::Builder::SetScale

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomXformVectorsSchema.h, строка 156 · prototype

```
USDIMAGING_API Builder & UsdImagingGeomXformVectorsSchema::Builder::SetScale(const HdVec3fDataSourceHandle & scale)
```

Реализация для этой записи пока не установлена.

<a id="sym-787200"></a>

## UsdImagingGeomXformVectorsSchema::Builder::SetPivot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomXformVectorsSchema.h, строка 159 · prototype

```
USDIMAGING_API Builder & UsdImagingGeomXformVectorsSchema::Builder::SetPivot(const HdVec3fDataSourceHandle & pivot)
```

Реализация для этой записи пока не установлена.

<a id="sym-787201"></a>

## UsdImagingGeomXformVectorsSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geomXformVectorsSchema.h, строка 164 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingGeomXformVectorsSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-787202"></a>

## UsdImagingGeometryLightAdapter::UsdImagingGeometryLightAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geometryLightAdapter.h, строка 29 · function

```
UsdImagingGeometryLightAdapter::UsdImagingGeometryLightAdapter()
```

AST · строки 29–31

```
30 Инициализирует — : UsdImagingLightAdapter()
31 Пустое тело функции.
```

<a id="sym-787203"></a>

## UsdImagingGeometryLightAdapter::~UsdImagingGeometryLightAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geometryLightAdapter.h, строка 34 · prototype

```
USDIMAGING_API UsdImagingGeometryLightAdapter::~UsdImagingGeometryLightAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-787204"></a>

## UsdImagingGeometryLightAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geometryLightAdapter.h, строка 37 · prototype

```
USDIMAGING_API SdfPath UsdImagingGeometryLightAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-787205"></a>

## UsdImagingGeometryLightAdapter::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geometryLightAdapter.h, строка 42 · prototype

```
USDIMAGING_API bool UsdImagingGeometryLightAdapter::IsSupported(UsdImagingIndexProxy const * index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787206"></a>

## UsdImagingGeometryLightAdapter::_RemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/geometryLightAdapter.h, строка 45 · prototype

```
void UsdImagingGeometryLightAdapter::_RemovePrim(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787207"></a>

## UsdImagingGprimAdapter::InvalidateImagingSubprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/gprimAdapter.h, строка 41 · prototype

```
USDIMAGING_API HdDataSourceLocatorSet UsdImagingGprimAdapter::InvalidateImagingSubprim(UsdPrim const & prim,TfToken const & subprim,TfTokenVector const & properties,UsdImagingPropertyInvalidationType invalidationType)
```

Реализация для этой записи пока не установлена.

<a id="sym-787208"></a>

## UsdImagingGprimAdapter::TrackVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/gprimAdapter.h, строка 52 · prototype

```
USDIMAGING_API void UsdImagingGprimAdapter::TrackVariability(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits * timeVaryingBits,UsdImagingInstancerContext const * instancerContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787209"></a>

## UsdImagingGprimAdapter::UpdateForTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/gprimAdapter.h, строка 60 · prototype

```
USDIMAGING_API void UsdImagingGprimAdapter::UpdateForTime(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time,HdDirtyBits requestedBits,UsdImagingInstancerContext const * instancerContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787210"></a>

## UsdImagingGprimAdapter::ProcessPropertyChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/gprimAdapter.h, строка 72 · prototype

```
USDIMAGING_API HdDirtyBits UsdImagingGprimAdapter::ProcessPropertyChange(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & property)
```

Реализация для этой записи пока не установлена.

<a id="sym-787211"></a>

## UsdImagingGprimAdapter::MarkDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/gprimAdapter.h, строка 77 · prototype

```
USDIMAGING_API void UsdImagingGprimAdapter::MarkDirty(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits dirty,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787212"></a>

## UsdImagingGprimAdapter::MarkRefineLevelDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/gprimAdapter.h, строка 83 · prototype

```
USDIMAGING_API void UsdImagingGprimAdapter::MarkRefineLevelDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787213"></a>

## UsdImagingGprimAdapter::MarkReprDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/gprimAdapter.h, строка 88 · prototype

```
USDIMAGING_API void UsdImagingGprimAdapter::MarkReprDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787214"></a>

## UsdImagingGprimAdapter::MarkCullStyleDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/gprimAdapter.h, строка 93 · prototype

```
USDIMAGING_API void UsdImagingGprimAdapter::MarkCullStyleDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787215"></a>

## UsdImagingGprimAdapter::MarkRenderTagDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/gprimAdapter.h, строка 98 · prototype

```
USDIMAGING_API void UsdImagingGprimAdapter::MarkRenderTagDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787216"></a>

## UsdImagingGprimAdapter::MarkTransformDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/gprimAdapter.h, строка 103 · prototype

```
USDIMAGING_API void UsdImagingGprimAdapter::MarkTransformDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787217"></a>

## UsdImagingGprimAdapter::MarkVisibilityDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/gprimAdapter.h, строка 108 · prototype

```
USDIMAGING_API void UsdImagingGprimAdapter::MarkVisibilityDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787218"></a>

## UsdImagingGprimAdapter::MarkMaterialDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/gprimAdapter.h, строка 113 · prototype

```
USDIMAGING_API void UsdImagingGprimAdapter::MarkMaterialDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787219"></a>

## UsdImagingGprimAdapter::MarkCollectionsDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/gprimAdapter.h, строка 118 · prototype

```
USDIMAGING_API void UsdImagingGprimAdapter::MarkCollectionsDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787220"></a>

## UsdImagingGprimAdapter::GetPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/gprimAdapter.h, строка 128 · prototype

```
USDIMAGING_API VtValue UsdImagingGprimAdapter::GetPoints(UsdPrim const & prim,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787221"></a>

## UsdImagingGprimAdapter::GetColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/gprimAdapter.h, строка 137 · prototype

```
USDIMAGING_API bool UsdImagingGprimAdapter::GetColor(UsdPrim const & prim,UsdTimeCode time,TfToken * interpolation,VtValue * color,VtIntArray * indices)
```

Реализация для этой записи пока не установлена.

<a id="sym-787222"></a>

## UsdImagingGprimAdapter::GetOpacity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/gprimAdapter.h, строка 149 · prototype

```
USDIMAGING_API bool UsdImagingGprimAdapter::GetOpacity(UsdPrim const & prim,UsdTimeCode time,TfToken * interpolation,VtValue * opacity,VtIntArray * indices)
```

Реализация для этой записи пока не установлена.

<a id="sym-787223"></a>

## UsdImagingGprimAdapter::_AddRprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/gprimAdapter.h, строка 158 · prototype

```
USDIMAGING_API SdfPath UsdImagingGprimAdapter::_AddRprim(TfToken const & primType,UsdPrim const & usdPrim,UsdImagingIndexProxy * index,SdfPath const & materialUsdPath,UsdImagingInstancerContext const * instancerContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-787224"></a>

## UsdImagingGprimAdapter::GetExtent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/gprimAdapter.h, строка 167 · prototype

```
USDIMAGING_API GfRange3d UsdImagingGprimAdapter::GetExtent(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787225"></a>

## UsdImagingGprimAdapter::GetDoubleSided

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/gprimAdapter.h, строка 173 · prototype

```
USDIMAGING_API bool UsdImagingGprimAdapter::GetDoubleSided(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787226"></a>

## UsdImagingGprimAdapter::GetMaterialId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/gprimAdapter.h, строка 178 · prototype

```
USDIMAGING_API SdfPath UsdImagingGprimAdapter::GetMaterialId(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787227"></a>

## UsdImagingGprimAdapter::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/gprimAdapter.h, строка 186 · prototype

```
USDIMAGING_API VtValue UsdImagingGprimAdapter::Get(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & key,UsdTimeCode time,VtIntArray * outIndices) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787228"></a>

## UsdImagingGprimAdapter::GetImplicitBasis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/gprimAdapter.h, строка 197 · prototype

```
USDIMAGING_API GfMatrix4d UsdImagingGprimAdapter::GetImplicitBasis(TfToken const & spineAxis)
```

Реализация для этой записи пока не установлена.

<a id="sym-787229"></a>

## UsdImagingGprimAdapter::_RemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/gprimAdapter.h, строка 202 · prototype

```
USDIMAGING_API void UsdImagingGprimAdapter::_RemovePrim(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787230"></a>

## UsdImagingGprimAdapter::_IsBuiltinPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/gprimAdapter.h, строка 208 · prototype

```
USDIMAGING_API bool UsdImagingGprimAdapter::_IsBuiltinPrimvar(TfToken const & primvarName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787231"></a>

## UsdImagingGprimAdapter::_CollectMaterialPrimvars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/gprimAdapter.h, строка 213 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingGprimAdapter::_CollectMaterialPrimvars(SdfPathVector const & materialUsdPaths,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787232"></a>

## UsdImagingGprimAdapter::_GetRprimPrimvarNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/gprimAdapter.h, строка 221 · prototype

```
USDIMAGING_API TfTokenVector const & UsdImagingGprimAdapter::_GetRprimPrimvarNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787233"></a>

## UsdImagingHermiteCurvesAdapter::UsdImagingHermiteCurvesAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/hermiteCurvesAdapter.h, строка 32 · function

```
UsdImagingHermiteCurvesAdapter::UsdImagingHermiteCurvesAdapter()
```

AST · строки 32–34

```
33 Инициализирует — : UsdImagingGprimAdapter()
34 Пустое тело функции.
```

<a id="sym-787234"></a>

## UsdImagingHermiteCurvesAdapter::~UsdImagingHermiteCurvesAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/hermiteCurvesAdapter.h, строка 36 · prototype

```
USDIMAGING_API UsdImagingHermiteCurvesAdapter::~UsdImagingHermiteCurvesAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-787235"></a>

## UsdImagingHermiteCurvesAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/hermiteCurvesAdapter.h, строка 39 · prototype

```
USDIMAGING_API SdfPath UsdImagingHermiteCurvesAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-787236"></a>

## UsdImagingHermiteCurvesAdapter::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/hermiteCurvesAdapter.h, строка 45 · prototype

```
USDIMAGING_API bool UsdImagingHermiteCurvesAdapter::IsSupported(UsdImagingIndexProxy const * index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787237"></a>

## UsdImagingHermiteCurvesAdapter::TrackVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/hermiteCurvesAdapter.h, строка 53 · prototype

```
USDIMAGING_API void UsdImagingHermiteCurvesAdapter::TrackVariability(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits * timeVaryingBits,UsdImagingInstancerContext const * instancerContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787238"></a>

## UsdImagingHermiteCurvesAdapter::ProcessPropertyChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/hermiteCurvesAdapter.h, строка 65 · prototype

```
USDIMAGING_API HdDirtyBits UsdImagingHermiteCurvesAdapter::ProcessPropertyChange(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & propertyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-787239"></a>

## UsdImagingHermiteCurvesAdapter::GetTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/hermiteCurvesAdapter.h, строка 74 · prototype

```
USDIMAGING_API VtValue UsdImagingHermiteCurvesAdapter::GetTopology(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787240"></a>

## UsdImagingHermiteCurvesAdapter::_IsBuiltinPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/hermiteCurvesAdapter.h, строка 80 · prototype

```
USDIMAGING_API bool UsdImagingHermiteCurvesAdapter::_IsBuiltinPrimvar(TfToken const & primvarName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787241"></a>

## UsdImagingGetUnitSphereMeshTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/implicitSurfaceMeshUtils.h, строка 26 · prototype

```
USDIMAGING_API const PxOsdMeshTopology & UsdImagingGetUnitSphereMeshTopology()
```

Реализация для этой записи пока не установлена.

<a id="sym-787242"></a>

## UsdImagingGetUnitSphereMeshPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/implicitSurfaceMeshUtils.h, строка 38 · prototype

```
USDIMAGING_API const VtVec3fArray & UsdImagingGetUnitSphereMeshPoints()
```

Реализация для этой записи пока не установлена.

<a id="sym-787243"></a>

## UsdImagingGetUnitCubeMeshTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/implicitSurfaceMeshUtils.h, строка 47 · prototype

```
USDIMAGING_API const PxOsdMeshTopology & UsdImagingGetUnitCubeMeshTopology()
```

Реализация для этой записи пока не установлена.

<a id="sym-787244"></a>

## UsdImagingGetUnitCubeMeshPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/implicitSurfaceMeshUtils.h, строка 58 · prototype

```
USDIMAGING_API const VtVec3fArray & UsdImagingGetUnitCubeMeshPoints()
```

Реализация для этой записи пока не установлена.

<a id="sym-787245"></a>

## UsdImagingGetUnitConeMeshTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/implicitSurfaceMeshUtils.h, строка 67 · prototype

```
USDIMAGING_API const PxOsdMeshTopology & UsdImagingGetUnitConeMeshTopology()
```

Реализация для этой записи пока не установлена.

<a id="sym-787246"></a>

## UsdImagingGetUnitConeMeshPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/implicitSurfaceMeshUtils.h, строка 82 · prototype

```
USDIMAGING_API const VtVec3fArray & UsdImagingGetUnitConeMeshPoints()
```

Реализация для этой записи пока не установлена.

<a id="sym-787247"></a>

## UsdImagingGetUnitCylinderMeshTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/implicitSurfaceMeshUtils.h, строка 91 · prototype

```
USDIMAGING_API const PxOsdMeshTopology & UsdImagingGetUnitCylinderMeshTopology()
```

Реализация для этой записи пока не установлена.

<a id="sym-787248"></a>

## UsdImagingGetUnitCylinderMeshPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/implicitSurfaceMeshUtils.h, строка 106 · prototype

```
USDIMAGING_API const VtVec3fArray & UsdImagingGetUnitCylinderMeshPoints()
```

Реализация для этой записи пока не установлена.

<a id="sym-787249"></a>

## UsdImagingGetCapsuleMeshTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/implicitSurfaceMeshUtils.h, строка 115 · prototype

```
USDIMAGING_API const PxOsdMeshTopology & UsdImagingGetCapsuleMeshTopology()
```

Реализация для этой записи пока не установлена.

<a id="sym-787250"></a>

## UsdImagingGenerateCapsuleMeshPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/implicitSurfaceMeshUtils.h, строка 131 · prototype

```
USDIMAGING_API VtVec3fArray UsdImagingGenerateCapsuleMeshPoints(const double height,const double radius,const TfToken & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-787251"></a>

## UsdImagingGetPlaneTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/implicitSurfaceMeshUtils.h, строка 143 · prototype

```
USDIMAGING_API const PxOsdMeshTopology & UsdImagingGetPlaneTopology()
```

Реализация для этой записи пока не установлена.

<a id="sym-787252"></a>

## UsdImagingGeneratePlaneMeshPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/implicitSurfaceMeshUtils.h, строка 157 · prototype

```
USDIMAGING_API VtVec3fArray UsdImagingGeneratePlaneMeshPoints(const double width,const double length,const TfToken & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-787253"></a>

## UsdImagingGenerateSphereOrCubeTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/implicitSurfaceMeshUtils.h, строка 171 · prototype

```
USDIMAGING_API GfMatrix4d UsdImagingGenerateSphereOrCubeTransform(const double size)
```

Реализация для этой записи пока не установлена.

<a id="sym-787254"></a>

## UsdImagingGenerateConeOrCylinderTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/implicitSurfaceMeshUtils.h, строка 182 · prototype

```
USDIMAGING_API GfMatrix4d UsdImagingGenerateConeOrCylinderTransform(const double height,const double radius,const TfToken & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-787255"></a>

## UsdImagingIndexProxy::AddDependency

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 59 · prototype

```
USDIMAGING_API void UsdImagingIndexProxy::AddDependency(SdfPath const & cachePath,UsdPrim const & usdPrim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787256"></a>

## UsdImagingIndexProxy::InsertRprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 73 · prototype

```
USDIMAGING_API void UsdImagingIndexProxy::InsertRprim(TfToken const & primType,SdfPath const & cachePath,UsdPrim const & usdPrim,UsdImagingPrimAdapterSharedPtr adapter=UsdImagingPrimAdapterSharedPtr ())
```

Реализация для этой записи пока не установлена.

<a id="sym-787257"></a>

## UsdImagingIndexProxy::InsertSprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 80 · prototype

```
USDIMAGING_API void UsdImagingIndexProxy::InsertSprim(TfToken const & primType,SdfPath const & cachePath,UsdPrim const & usdPrim,UsdImagingPrimAdapterSharedPtr adapter=UsdImagingPrimAdapterSharedPtr ())
```

Реализация для этой записи пока не установлена.

<a id="sym-787258"></a>

## UsdImagingIndexProxy::InsertBprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 87 · prototype

```
USDIMAGING_API void UsdImagingIndexProxy::InsertBprim(TfToken const & primType,SdfPath const & cachePath,UsdPrim const & usdPrim,UsdImagingPrimAdapterSharedPtr adapter=UsdImagingPrimAdapterSharedPtr ())
```

Реализация для этой записи пока не установлена.

<a id="sym-787259"></a>

## UsdImagingIndexProxy::InsertInstancer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 94 · prototype

```
USDIMAGING_API void UsdImagingIndexProxy::InsertInstancer(SdfPath const & cachePath,UsdPrim const & usdPrim,UsdImagingPrimAdapterSharedPtr adapter=UsdImagingPrimAdapterSharedPtr ())
```

Реализация для этой записи пока не установлена.

<a id="sym-787260"></a>

## UsdImagingIndexProxy::RequestTrackVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 103 · prototype

```
USDIMAGING_API void UsdImagingIndexProxy::RequestTrackVariability(SdfPath const & cachePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-787261"></a>

## UsdImagingIndexProxy::RequestUpdateForTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 106 · prototype

```
USDIMAGING_API void UsdImagingIndexProxy::RequestUpdateForTime(SdfPath const & cachePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-787262"></a>

## UsdImagingIndexProxy::RemoveRprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 113 · function

```
void UsdImagingIndexProxy::RemoveRprim(SdfPath const & cachePath)
```

AST · строки 113–117

```
114 Вызывает _rprimsToRemove.push_back(cachePath)
115 Вызывает _hdPrimInfoToRemove.push_back(cachePath)
116 Вызывает _RemoveDependencies(cachePath)
```

<a id="sym-787263"></a>

## UsdImagingIndexProxy::RemoveSprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 120 · function

```
void UsdImagingIndexProxy::RemoveSprim(TfToken const & primType,SdfPath const & cachePath)
```

AST · строки 120–125

```
121 Объявляет — _TypeAndPath primToRemove = {primType, cachePath};
122 Вызывает _sprimsToRemove.push_back(primToRemove)
123 Вызывает _hdPrimInfoToRemove.push_back(cachePath)
124 Вызывает _RemoveDependencies(cachePath)
```

<a id="sym-787264"></a>

## UsdImagingIndexProxy::RemoveBprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 128 · function

```
void UsdImagingIndexProxy::RemoveBprim(TfToken const & primType,SdfPath const & cachePath)
```

AST · строки 128–133

```
129 Объявляет — _TypeAndPath primToRemove = {primType, cachePath};
130 Вызывает _bprimsToRemove.push_back(primToRemove)
131 Вызывает _hdPrimInfoToRemove.push_back(cachePath)
132 Вызывает _RemoveDependencies(cachePath)
```

<a id="sym-787265"></a>

## UsdImagingIndexProxy::RemoveInstancer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 136 · function

```
void UsdImagingIndexProxy::RemoveInstancer(SdfPath const & cachePath)
```

AST · строки 136–140

```
137 Вызывает _instancersToRemove.push_back(cachePath)
138 Вызывает _hdPrimInfoToRemove.push_back(cachePath)
139 Вызывает _RemoveDependencies(cachePath)
```

<a id="sym-787266"></a>

## UsdImagingIndexProxy::MarkRprimDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 143 · prototype

```
USDIMAGING_API void UsdImagingIndexProxy::MarkRprimDirty(SdfPath const & cachePath,HdDirtyBits dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-787267"></a>

## UsdImagingIndexProxy::MarkSprimDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 146 · prototype

```
USDIMAGING_API void UsdImagingIndexProxy::MarkSprimDirty(SdfPath const & cachePath,HdDirtyBits dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-787268"></a>

## UsdImagingIndexProxy::MarkBprimDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 149 · prototype

```
USDIMAGING_API void UsdImagingIndexProxy::MarkBprimDirty(SdfPath const & cachePath,HdDirtyBits dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-787269"></a>

## UsdImagingIndexProxy::MarkInstancerDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 152 · prototype

```
USDIMAGING_API void UsdImagingIndexProxy::MarkInstancerDirty(SdfPath const & cachePath,HdDirtyBits dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-787270"></a>

## UsdImagingIndexProxy::IsRprimTypeSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 155 · prototype

```
USDIMAGING_API bool UsdImagingIndexProxy::IsRprimTypeSupported(TfToken const & typeId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787271"></a>

## UsdImagingIndexProxy::IsSprimTypeSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 158 · prototype

```
USDIMAGING_API bool UsdImagingIndexProxy::IsSprimTypeSupported(TfToken const & typeId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787272"></a>

## UsdImagingIndexProxy::IsBprimTypeSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 161 · prototype

```
USDIMAGING_API bool UsdImagingIndexProxy::IsBprimTypeSupported(TfToken const & typeId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787273"></a>

## UsdImagingIndexProxy::IsPopulated

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 165 · prototype

```
USDIMAGING_API bool UsdImagingIndexProxy::IsPopulated(SdfPath const & cachePath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787274"></a>

## UsdImagingIndexProxy::Repopulate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 169 · prototype

```
USDIMAGING_API void UsdImagingIndexProxy::Repopulate(SdfPath const & usdPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-787275"></a>

## UsdImagingIndexProxy::GetMaterialAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 172 · prototype

```
USDIMAGING_API UsdImagingPrimAdapterSharedPtr UsdImagingIndexProxy::GetMaterialAdapter(UsdPrim const & materialPrim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787276"></a>

## UsdImagingIndexProxy::RemovePrimInfoDependency

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 184 · prototype

```
USDIMAGING_API void UsdImagingIndexProxy::RemovePrimInfoDependency(SdfPath const & cachePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-787277"></a>

## UsdImagingIndexProxy::UsdImagingIndexProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 188 · function

```
UsdImagingIndexProxy::UsdImagingIndexProxy(UsdImagingDelegate * delegate,UsdImagingDelegate::_Worker * worker)
```

AST · строки 188–192

```
190 Инициализирует — : _delegate(delegate) , _worker(worker)
192 Пустое тело функции.
```

<a id="sym-787278"></a>

## UsdImagingIndexProxy::_UniqueifyPathsToRepopulate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 196 · prototype

```
void UsdImagingIndexProxy::_UniqueifyPathsToRepopulate()
```

Комментарий исходника

```
Sort and de-duplicate "repopulate" paths to prevent double-inserts.
Called by UsdImagingDelegate::ApplyPendingUpdates.
```

<a id="sym-787279"></a>

## UsdImagingIndexProxy::_AddHdPrimInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 199 · prototype

```
UsdImagingDelegate::_HdPrimInfo * UsdImagingIndexProxy::_AddHdPrimInfo(SdfPath const & cachePath,UsdPrim const & usdPrim,UsdImagingPrimAdapterSharedPtr const & adapter)
```

Реализация для этой записи пока не установлена.

<a id="sym-787280"></a>

## UsdImagingIndexProxy::_RemoveDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 204 · prototype

```
USDIMAGING_API void UsdImagingIndexProxy::_RemoveDependencies(SdfPath const & cachePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-787281"></a>

## UsdImagingIndexProxy::_GetUsdPathsToRepopulate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 206 · function

```
SdfPathVector const & UsdImagingIndexProxy::_GetUsdPathsToRepopulate()
```

Границы Ctags · строки 206–208

```
207 Возвращает _usdPathsToRepopulate
```

<a id="sym-787282"></a>

## UsdImagingIndexProxy::_ProcessRemovals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 209 · prototype

```
void UsdImagingIndexProxy::_ProcessRemovals()
```

Реализация для этой записи пока не установлена.

<a id="sym-787283"></a>

## UsdImagingIndexProxy::_AddTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/indexProxy.h, строка 211 · prototype

```
void UsdImagingIndexProxy::_AddTask(SdfPath const & usdPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-787284"></a>

## UsdImagingInstanceAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 81 · prototype

```
USDIMAGING_API SdfPath UsdImagingInstanceAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-787285"></a>

## UsdImagingInstanceAdapter::ShouldCullChildren

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 87 · prototype

```
USDIMAGING_API bool UsdImagingInstanceAdapter::ShouldCullChildren() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787286"></a>

## UsdImagingInstanceAdapter::IsInstancerAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 90 · prototype

```
USDIMAGING_API bool UsdImagingInstanceAdapter::IsInstancerAdapter() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787287"></a>

## UsdImagingInstanceAdapter::TrackVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 97 · prototype

```
USDIMAGING_API void UsdImagingInstanceAdapter::TrackVariability(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits * timeVaryingBits,UsdImagingInstancerContext const * instancerContext=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787288"></a>

## UsdImagingInstanceAdapter::UpdateForTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 104 · prototype

```
USDIMAGING_API void UsdImagingInstanceAdapter::UpdateForTime(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time,HdDirtyBits requestedBits,UsdImagingInstancerContext const * instancerContext=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787289"></a>

## UsdImagingInstanceAdapter::ProcessPropertyChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 116 · prototype

```
USDIMAGING_API HdDirtyBits UsdImagingInstanceAdapter::ProcessPropertyChange(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & propertyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-787290"></a>

## UsdImagingInstanceAdapter::ProcessPrimResync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 122 · prototype

```
USDIMAGING_API void UsdImagingInstanceAdapter::ProcessPrimResync(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787291"></a>

## UsdImagingInstanceAdapter::ProcessPrimRemoval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 126 · prototype

```
USDIMAGING_API void UsdImagingInstanceAdapter::ProcessPrimRemoval(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787292"></a>

## UsdImagingInstanceAdapter::MarkDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 131 · prototype

```
USDIMAGING_API void UsdImagingInstanceAdapter::MarkDirty(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits dirty,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787293"></a>

## UsdImagingInstanceAdapter::MarkRefineLevelDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 140 · prototype

```
USDIMAGING_API void UsdImagingInstanceAdapter::MarkRefineLevelDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787294"></a>

## UsdImagingInstanceAdapter::MarkReprDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 145 · prototype

```
USDIMAGING_API void UsdImagingInstanceAdapter::MarkReprDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787295"></a>

## UsdImagingInstanceAdapter::MarkCullStyleDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 150 · prototype

```
USDIMAGING_API void UsdImagingInstanceAdapter::MarkCullStyleDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787296"></a>

## UsdImagingInstanceAdapter::MarkRenderTagDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 155 · prototype

```
USDIMAGING_API void UsdImagingInstanceAdapter::MarkRenderTagDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787297"></a>

## UsdImagingInstanceAdapter::MarkTransformDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 160 · prototype

```
USDIMAGING_API void UsdImagingInstanceAdapter::MarkTransformDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787298"></a>

## UsdImagingInstanceAdapter::MarkVisibilityDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 165 · prototype

```
USDIMAGING_API void UsdImagingInstanceAdapter::MarkVisibilityDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787299"></a>

## UsdImagingInstanceAdapter::GetInstanceCategories

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 174 · prototype

```
USDIMAGING_API std::vector<VtArray<TfToken>> UsdImagingInstanceAdapter::GetInstanceCategories(UsdPrim const & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787300"></a>

## UsdImagingInstanceAdapter::GetInstancerTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 178 · prototype

```
USDIMAGING_API GfMatrix4d UsdImagingInstanceAdapter::GetInstancerTransform(UsdPrim const & instancerPrim,SdfPath const & instancerPath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787301"></a>

## UsdImagingInstanceAdapter::GetInstancerId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 183 · prototype

```
USDIMAGING_API SdfPath UsdImagingInstanceAdapter::GetInstancerId(UsdPrim const & usdPrim,SdfPath const & cachePath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787302"></a>

## UsdImagingInstanceAdapter::GetInstancerPrototypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 188 · prototype

```
USDIMAGING_API SdfPathVector UsdImagingInstanceAdapter::GetInstancerPrototypes(UsdPrim const & usdPrim,SdfPath const & cachePath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787303"></a>

## UsdImagingInstanceAdapter::SampleInstancerTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 193 · prototype

```
USDIMAGING_API size_t UsdImagingInstanceAdapter::SampleInstancerTransform(UsdPrim const & instancerPrim,SdfPath const & instancerPath,UsdTimeCode time,size_t maxSampleCount,float * sampleTimes,GfMatrix4d * sampleValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-787304"></a>

## UsdImagingInstanceAdapter::SampleTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 201 · prototype

```
USDIMAGING_API size_t UsdImagingInstanceAdapter::SampleTransform(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time,size_t maxNumSamples,float * sampleTimes,GfMatrix4d * sampleValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-787305"></a>

## UsdImagingInstanceAdapter::SamplePrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 209 · prototype

```
USDIMAGING_API size_t UsdImagingInstanceAdapter::SamplePrimvar(UsdPrim const & usdPrim,SdfPath const & cachePath,TfToken const & key,UsdTimeCode time,size_t maxNumSamples,float * sampleTimes,VtValue * sampleValues,VtIntArray * sampleIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-787306"></a>

## UsdImagingInstanceAdapter::GetPurpose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 219 · prototype

```
USDIMAGING_API TfToken UsdImagingInstanceAdapter::GetPurpose(UsdPrim const & usdPrim,SdfPath const & cachePath,TfToken const & instanceInheritablePurpose) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787307"></a>

## UsdImagingInstanceAdapter::GetSubdivTags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 225 · prototype

```
USDIMAGING_API PxOsdSubdivTags UsdImagingInstanceAdapter::GetSubdivTags(UsdPrim const & usdPrim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787308"></a>

## UsdImagingInstanceAdapter::GetTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 230 · prototype

```
USDIMAGING_API VtValue UsdImagingInstanceAdapter::GetTopology(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787309"></a>

## UsdImagingInstanceAdapter::GetCullStyle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 235 · prototype

```
USDIMAGING_API HdCullStyle UsdImagingInstanceAdapter::GetCullStyle(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787310"></a>

## UsdImagingInstanceAdapter::GetExtent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 240 · prototype

```
USDIMAGING_API GfRange3d UsdImagingInstanceAdapter::GetExtent(UsdPrim const & usdPrim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787311"></a>

## UsdImagingInstanceAdapter::IsChildPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 245 · prototype

```
USDIMAGING_API bool UsdImagingInstanceAdapter::IsChildPath(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787312"></a>

## UsdImagingInstanceAdapter::GetVisible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 247 · prototype

```
bool UsdImagingInstanceAdapter::GetVisible(UsdPrim const & usdPrim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787313"></a>

## UsdImagingInstanceAdapter::GetDoubleSided

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 252 · prototype

```
USDIMAGING_API bool UsdImagingInstanceAdapter::GetDoubleSided(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787314"></a>

## UsdImagingInstanceAdapter::GetTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 257 · prototype

```
USDIMAGING_API GfMatrix4d UsdImagingInstanceAdapter::GetTransform(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time,bool ignoreRootTransform=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787315"></a>

## UsdImagingInstanceAdapter::GetMaterialId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 263 · prototype

```
USDIMAGING_API SdfPath UsdImagingInstanceAdapter::GetMaterialId(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787316"></a>

## UsdImagingInstanceAdapter::GetLightParamValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 268 · prototype

```
USDIMAGING_API VtValue UsdImagingInstanceAdapter::GetLightParamValue(const UsdPrim & prim,const SdfPath & cachePath,const TfToken & paramName,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787317"></a>

## UsdImagingInstanceAdapter::GetMaterialResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 275 · prototype

```
USDIMAGING_API VtValue UsdImagingInstanceAdapter::GetMaterialResource(const UsdPrim & prim,const SdfPath & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787318"></a>

## UsdImagingInstanceAdapter::GetExtComputationInputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 282 · prototype

```
USDIMAGING_API HdExtComputationInputDescriptorVector UsdImagingInstanceAdapter::GetExtComputationInputs(UsdPrim const & prim,SdfPath const & cachePath,const UsdImagingInstancerContext * instancerContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787319"></a>

## UsdImagingInstanceAdapter::GetExtComputationOutputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 290 · prototype

```
USDIMAGING_API HdExtComputationOutputDescriptorVector UsdImagingInstanceAdapter::GetExtComputationOutputs(UsdPrim const & prim,SdfPath const & cachePath,const UsdImagingInstancerContext * instancerContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787320"></a>

## UsdImagingInstanceAdapter::GetExtComputationPrimvars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 297 · prototype

```
USDIMAGING_API HdExtComputationPrimvarDescriptorVector UsdImagingInstanceAdapter::GetExtComputationPrimvars(UsdPrim const & prim,SdfPath const & cachePath,HdInterpolation interpolation,const UsdImagingInstancerContext * instancerContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787321"></a>

## UsdImagingInstanceAdapter::GetExtComputationInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 305 · prototype

```
USDIMAGING_API VtValue UsdImagingInstanceAdapter::GetExtComputationInput(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & name,UsdTimeCode time,const UsdImagingInstancerContext * instancerContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787322"></a>

## UsdImagingInstanceAdapter::GetExtComputationKernel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 314 · prototype

```
USDIMAGING_API std::string UsdImagingInstanceAdapter::GetExtComputationKernel(UsdPrim const & prim,SdfPath const & cachePath,const UsdImagingInstancerContext * instancerContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787323"></a>

## UsdImagingInstanceAdapter::GetInstanceIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 321 · prototype

```
USDIMAGING_API VtValue UsdImagingInstanceAdapter::GetInstanceIndices(UsdPrim const & instancerPrim,SdfPath const & instancerCachePath,SdfPath const & prototypeCachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787324"></a>

## UsdImagingInstanceAdapter::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 327 · prototype

```
USDIMAGING_API VtValue UsdImagingInstanceAdapter::Get(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & key,UsdTimeCode time,VtIntArray * outIndices) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787325"></a>

## UsdImagingInstanceAdapter::GetRelativeInstancerTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 338 · prototype

```
USDIMAGING_API GfMatrix4d UsdImagingInstanceAdapter::GetRelativeInstancerTransform(SdfPath const & parentInstancerPath,SdfPath const & instancerPath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787326"></a>

## UsdImagingInstanceAdapter::GetScenePrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 348 · prototype

```
USDIMAGING_API SdfPath UsdImagingInstanceAdapter::GetScenePrimPath(SdfPath const & cachePath,int instanceIndex,HdInstancerContext * instancerContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787327"></a>

## UsdImagingInstanceAdapter::GetScenePrimPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 354 · prototype

```
USDIMAGING_API SdfPathVector UsdImagingInstanceAdapter::GetScenePrimPaths(SdfPath const & cachePath,std::vector<int> const & instanceIndices,std::vector<HdInstancerContext> * instancerCtxs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787328"></a>

## UsdImagingInstanceAdapter::PopulateSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 360 · prototype

```
USDIMAGING_API bool UsdImagingInstanceAdapter::PopulateSelection(HdSelection::HighlightMode const & highlightMode,SdfPath const & cachePath,UsdPrim const & usdPrim,int const hydraInstanceIndex,VtIntArray const & parentInstanceIndices,HdSelectionSharedPtr const & result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787329"></a>

## UsdImagingInstanceAdapter::GetVolumeFieldDescriptors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 374 · prototype

```
USDIMAGING_API HdVolumeFieldDescriptorVector UsdImagingInstanceAdapter::GetVolumeFieldDescriptors(UsdPrim const & usdPrim,SdfPath const & id,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787330"></a>

## UsdImagingInstanceAdapter::_RemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 379 · prototype

```
USDIMAGING_API void UsdImagingInstanceAdapter::_RemovePrim(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787331"></a>

## UsdImagingInstanceAdapter::_Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 384 · prototype

```
SdfPath UsdImagingInstanceAdapter::_Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext,SdfPath const & parentProxyPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-787332"></a>

## UsdImagingInstanceAdapter::_IsChildPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 393 · prototype

```
bool UsdImagingInstanceAdapter::_IsChildPrim(UsdPrim const & prim,SdfPath const & cachePath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787333"></a>

## UsdImagingInstanceAdapter::_PrimIsInstancer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 397 · prototype

```
bool UsdImagingInstanceAdapter::_PrimIsInstancer(UsdPrim const & prim) const
```

Комментарий исходника

```
Returns true if the given prim serves as an instancer.
```

<a id="sym-787334"></a>

## UsdImagingInstanceAdapter::_InsertProtoPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 403 · prototype

```
SdfPath UsdImagingInstanceAdapter::_InsertProtoPrim(UsdPrimRange::iterator * iter,const UsdImagingPrimAdapterSharedPtr & primAdapter,const UsdImagingInstancerContext & ctx,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787335"></a>

## UsdImagingInstanceAdapter::_ResyncPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 409 · prototype

```
void UsdImagingInstanceAdapter::_ResyncPath(SdfPath const & cachePath,UsdImagingIndexProxy * index,bool reload)
```

Комментарий исходника

```
For a usd path, collects the instancers to resync.
```

<a id="sym-787336"></a>

## UsdImagingInstanceAdapter::_ResyncInstancer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 414 · prototype

```
void UsdImagingInstanceAdapter::_ResyncInstancer(SdfPath const & instancerPath,UsdImagingIndexProxy * index,bool reload)
```

Комментарий исходника

```
Removes and optionally reloads all instancer data, both locally and
from the render index.
```

<a id="sym-787337"></a>

## UsdImagingInstanceAdapter::_ComputeInstanceMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 420 · prototype

```
VtIntArray UsdImagingInstanceAdapter::_ComputeInstanceMap(UsdPrim const & instancerPrim,_InstancerData const & instrData,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787338"></a>

## UsdImagingInstanceAdapter::_ComputeInstanceMapVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 429 · prototype

```
bool UsdImagingInstanceAdapter::_ComputeInstanceMapVariability(UsdPrim const & instancerPrim,_InstancerData const & instrData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787339"></a>

## UsdImagingInstanceAdapter::_GetProtoPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 434 · prototype

```
_ProtoPrim const & UsdImagingInstanceAdapter::_GetProtoPrim(SdfPath const & instancerPath,SdfPath const & cachePath,UsdImagingInstancerContext * ctx) const
```

Комментарий исходника

```
Gets the associated _ProtoPrim and instancer context for the given
instancer and cache path.
```

<a id="sym-787340"></a>

## UsdImagingInstanceAdapter::_GetProtoPrimForChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 440 · prototype

```
bool UsdImagingInstanceAdapter::_GetProtoPrimForChild(UsdPrim const & usdPrim,SdfPath const & cachePath,_ProtoPrim const ** proto,UsdImagingInstancerContext * ctx) const
```

Комментарий исходника

```
Gets the associated _ProtoPrim and instancerContext if cachePath is a
child path and returns \c true, otherwise returns \c false.
```

<a id="sym-787341"></a>

## UsdImagingInstanceAdapter::_ComputeInstanceTransforms

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 449 · prototype

```
bool UsdImagingInstanceAdapter::_ComputeInstanceTransforms(UsdPrim const & instancer,VtMatrix4dArray * transforms,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787342"></a>

## UsdImagingInstanceAdapter::_GatherInstanceTransformsTimeSamples

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 455 · prototype

```
bool UsdImagingInstanceAdapter::_GatherInstanceTransformsTimeSamples(UsdPrim const & instancer,GfInterval interval,std::vector<double> * outTimes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787343"></a>

## UsdImagingInstanceAdapter::_GatherInstancePrimvarTimeSamples

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 462 · prototype

```
bool UsdImagingInstanceAdapter::_GatherInstancePrimvarTimeSamples(UsdPrim const & instancer,TfToken const & key,GfInterval interval,std::vector<double> * outTimes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787344"></a>

## UsdImagingInstanceAdapter::_IsInstanceTransformVarying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 471 · prototype

```
bool UsdImagingInstanceAdapter::_IsInstanceTransformVarying(UsdPrim const & instancer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787345"></a>

## UsdImagingInstanceAdapter::_ComputeInheritedPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 479 · prototype

```
bool UsdImagingInstanceAdapter::_ComputeInheritedPrimvar(UsdPrim const & instancer,TfToken const & primvarName,VtValue * result,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787346"></a>

## UsdImagingInstanceAdapter::_ComputeInheritedPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 484 · prototype

```
bool UsdImagingInstanceAdapter::_ComputeInheritedPrimvar(UsdPrim const & instancer,TfToken const & primvarName,SdfValueTypeName const & type,VtValue * result,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787347"></a>

## UsdImagingInstanceAdapter::_IsInstanceInheritedPrimvarVarying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 493 · prototype

```
bool UsdImagingInstanceAdapter::_IsInstanceInheritedPrimvarVarying(UsdPrim const & instancer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787348"></a>

## UsdImagingInstanceAdapter::_RunForAllInstancesToDraw

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 527 · prototype

```
void UsdImagingInstanceAdapter::_RunForAllInstancesToDraw(UsdPrim const & instancer,Functor * fn) const
```

Комментарий исходника

```
Helper functions for dealing with "actual" instances to be drawn.

Suppose we have:
/Root
Instance_A (prototype: /__Prototype_1)
Instance_B (prototype: /__Prototype_1)
/__Prototype_1
AnotherInstance_A (prototype: /__Prototype_2)
/__Prototype_2

/__Prototype_2 has only one associated instance in the Usd scenegraph:
/__Prototype_1/AnotherInstance_A. However, imaging actually needs to draw
two instances of /__Prototype_2, because AnotherInstance_A is a nested
instance beneath /__Prototype_1, and there are two instances of
/__Prototype_1.

Each instance to be drawn is addressed by the chain of instances
that caused it to be drawn. In the above example, the two instances
of /__Prototype_2 to be drawn are:

[ /Root/Instance_A, /__Prototype_1/AnotherInstance_A ],
[ /Root/Instance_B, /__Prototype_1/AnotherInstance_A ]

This "instance context" describes the chain of opinions that
ultimately affect the final drawn instance. For example, the
transform of each instance to draw is the combined transforms
of the prims in each context.
```

<a id="sym-787349"></a>

## UsdImagingInstanceAdapter::_RunForAllInstancesToDrawImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 529 · prototype

```
bool UsdImagingInstanceAdapter::_RunForAllInstancesToDrawImpl(UsdPrim const & instancer,std::vector<UsdPrim> * instanceContext,size_t * instanceIdx,Functor * fn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787350"></a>

## UsdImagingInstanceAdapter::_CountAllInstancesToDraw

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 535 · prototype

```
size_t UsdImagingInstanceAdapter::_CountAllInstancesToDraw(UsdPrim const & instancer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787351"></a>

## UsdImagingInstanceAdapter::_CountAllInstancesToDrawImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 536 · prototype

```
size_t UsdImagingInstanceAdapter::_CountAllInstancesToDrawImpl(UsdPrim const & instancer,_InstancerDrawCounts * drawCounts) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787352"></a>

## UsdImagingInstanceAdapter::_ProtoPrim::_ProtoPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 542 · function

```
UsdImagingInstanceAdapter::_ProtoPrim::_ProtoPrim()
```

AST · строки 542–542

```
542 Пустое тело функции.
```

<a id="sym-787353"></a>

## UsdImagingInstanceAdapter::_InstancerData::_InstancerData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 558 · function

```
UsdImagingInstanceAdapter::_InstancerData::_InstancerData()
```

AST · строки 558–558

```
558 Инициализирует — : numInstancesToDraw(0), refresh(false)
558 Пустое тело функции.
```

<a id="sym-787354"></a>

## UsdImagingInstanceAdapter::_InstancerData::PrimvarInfo::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 577 · prototype

```
bool UsdImagingInstanceAdapter::_InstancerData::PrimvarInfo::operator ==(const PrimvarInfo & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787355"></a>

## UsdImagingInstanceAdapter::_InstancerData::PrimvarInfo::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceAdapter.h, строка 578 · prototype

```
bool UsdImagingInstanceAdapter::_InstancerData::PrimvarInfo::operator <(const PrimvarInfo & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787356"></a>

## UsdImagingInstanceablePrimAdapter::ResolveCachePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceablePrimAdapter.h, строка 38 · prototype

```
USDIMAGING_API SdfPath UsdImagingInstanceablePrimAdapter::ResolveCachePath(const SdfPath & usdPath,const UsdImagingInstancerContext * instancerContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787357"></a>

## UsdImagingInstanceablePrimAdapter::ResolveProxyPrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/instanceablePrimAdapter.h, строка 46 · prototype

```
USDIMAGING_API SdfPath UsdImagingInstanceablePrimAdapter::ResolveProxyPrimPath(const SdfPath & cachePath,const UsdImagingInstancerContext * instancerContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787358"></a>

## UsdImagingLightAPIAdapter::GetImagingSubprimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightAPIAdapter.h, строка 21 · prototype

```
USDIMAGING_API TfToken UsdImagingLightAPIAdapter::GetImagingSubprimType(UsdPrim const & prim,TfToken const & subprim,TfToken const & appliedInstanceName)
```

Реализация для этой записи пока не установлена.

<a id="sym-787359"></a>

## UsdImagingLightAPIAdapter::GetImagingSubprimData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightAPIAdapter.h, строка 27 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingLightAPIAdapter::GetImagingSubprimData(UsdPrim const & prim,TfToken const & subprim,TfToken const & appliedInstanceName,const UsdImagingDataSourceStageGlobals & stageGlobals)
```

Реализация для этой записи пока не установлена.

<a id="sym-787360"></a>

## UsdImagingLightAPIAdapter::InvalidateImagingSubprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightAPIAdapter.h, строка 34 · prototype

```
USDIMAGING_API HdDataSourceLocatorSet UsdImagingLightAPIAdapter::InvalidateImagingSubprim(UsdPrim const & prim,TfToken const & subprim,TfToken const & appliedInstanceName,TfTokenVector const & properties,UsdImagingPropertyInvalidationType invalidationType)
```

Реализация для этой записи пока не установлена.

<a id="sym-787361"></a>

## UsdImagingLightAdapter::IsEnabledSceneLights

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightAdapter.h, строка 31 · prototype

```
USDIMAGING_API bool UsdImagingLightAdapter::IsEnabledSceneLights()
```

Реализация для этой записи пока не установлена.

<a id="sym-787362"></a>

## UsdImagingLightAdapter::GetImagingSubprimData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightAdapter.h, строка 38 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingLightAdapter::GetImagingSubprimData(UsdPrim const & prim,TfToken const & subprim,const UsdImagingDataSourceStageGlobals & stageGlobals)
```

Реализация для этой записи пока не установлена.

<a id="sym-787363"></a>

## UsdImagingLightAdapter::InvalidateImagingSubprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightAdapter.h, строка 44 · prototype

```
USDIMAGING_API HdDataSourceLocatorSet UsdImagingLightAdapter::InvalidateImagingSubprim(UsdPrim const & prim,TfToken const & subprim,TfTokenVector const & properties,UsdImagingPropertyInvalidationType invalidationType)
```

Реализация для этой записи пока не установлена.

<a id="sym-787364"></a>

## UsdImagingLightAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightAdapter.h, строка 55 · prototype

```
USDIMAGING_API SdfPath UsdImagingLightAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-787365"></a>

## UsdImagingLightAdapter::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightAdapter.h, строка 60 · prototype

```
USDIMAGING_API bool UsdImagingLightAdapter::IsSupported(UsdImagingIndexProxy const * index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787366"></a>

## UsdImagingLightAdapter::TrackVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightAdapter.h, строка 68 · prototype

```
USDIMAGING_API void UsdImagingLightAdapter::TrackVariability(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits * timeVaryingBits,UsdImagingInstancerContext const * instancerContext=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787367"></a>

## UsdImagingLightAdapter::UpdateForTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightAdapter.h, строка 77 · prototype

```
USDIMAGING_API void UsdImagingLightAdapter::UpdateForTime(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time,HdDirtyBits requestedBits,UsdImagingInstancerContext const * instancerContext=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787368"></a>

## UsdImagingLightAdapter::ProcessPropertyChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightAdapter.h, строка 91 · prototype

```
USDIMAGING_API HdDirtyBits UsdImagingLightAdapter::ProcessPropertyChange(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & propertyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-787369"></a>

## UsdImagingLightAdapter::MarkDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightAdapter.h, строка 96 · prototype

```
USDIMAGING_API void UsdImagingLightAdapter::MarkDirty(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits dirty,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787370"></a>

## UsdImagingLightAdapter::MarkTransformDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightAdapter.h, строка 102 · prototype

```
USDIMAGING_API void UsdImagingLightAdapter::MarkTransformDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787371"></a>

## UsdImagingLightAdapter::MarkVisibilityDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightAdapter.h, строка 107 · prototype

```
USDIMAGING_API void UsdImagingLightAdapter::MarkVisibilityDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787372"></a>

## UsdImagingLightAdapter::MarkLightParamsDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightAdapter.h, строка 112 · prototype

```
USDIMAGING_API void UsdImagingLightAdapter::MarkLightParamsDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787373"></a>

## UsdImagingLightAdapter::MarkCollectionsDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightAdapter.h, строка 117 · prototype

```
USDIMAGING_API void UsdImagingLightAdapter::MarkCollectionsDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787374"></a>

## UsdImagingLightAdapter::GetMaterialResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightAdapter.h, строка 126 · prototype

```
USDIMAGING_API VtValue UsdImagingLightAdapter::GetMaterialResource(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787375"></a>

## UsdImagingLightAdapter::_AddSprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightAdapter.h, строка 134 · prototype

```
USDIMAGING_API SdfPath UsdImagingLightAdapter::_AddSprim(const TfToken & primType,const UsdPrim & usdPrim,UsdImagingIndexProxy * index,const UsdImagingInstancerContext * instancerContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-787376"></a>

## UsdImagingLightAdapter::_RemoveSprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightAdapter.h, строка 142 · prototype

```
USDIMAGING_API void UsdImagingLightAdapter::_RemoveSprim(const TfToken & primType,const SdfPath & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787377"></a>

## UsdImagingLightAdapter::_RemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightAdapter.h, строка 149 · prototype

```
USDIMAGING_API void UsdImagingLightAdapter::_RemovePrim(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787378"></a>

## UsdImagingLightAdapter::_UnregisterLightCollections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightAdapter.h, строка 153 · prototype

```
void UsdImagingLightAdapter::_UnregisterLightCollections(SdfPath const & cachePath)
```

Комментарий исходника

```
To be called from the Light Populate method
```

<a id="sym-787379"></a>

## UsdImagingLightAdapter::_RegisterLightCollections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightAdapter.h, строка 156 · prototype

```
void UsdImagingLightAdapter::_RegisterLightCollections(UsdPrim const & prim)
```

Комментарий исходника

```
To be called from the Light _RemovePrim method
```

<a id="sym-787380"></a>

## UsdImagingLightAdapter::_UpdateCollectionsChanged

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightAdapter.h, строка 161 · prototype

```
bool UsdImagingLightAdapter::_UpdateCollectionsChanged(UsdPrim const & prim) const
```

Комментарий исходника

```
Updates the collection cache content
Checks for collection hash change and returns true if they are different
```

<a id="sym-787381"></a>

## UsdImagingLightFilterAdapter::UsdImagingLightFilterAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightFilterAdapter.h, строка 30 · function

```
UsdImagingLightFilterAdapter::UsdImagingLightFilterAdapter()
```

AST · строки 30–32

```
31 Инициализирует — : UsdImagingPrimAdapter()
32 Пустое тело функции.
```

<a id="sym-787382"></a>

## UsdImagingLightFilterAdapter::~UsdImagingLightFilterAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightFilterAdapter.h, строка 35 · prototype

```
USDIMAGING_API UsdImagingLightFilterAdapter::~UsdImagingLightFilterAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-787383"></a>

## UsdImagingLightFilterAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightFilterAdapter.h, строка 38 · prototype

```
USDIMAGING_API SdfPath UsdImagingLightFilterAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-787384"></a>

## UsdImagingLightFilterAdapter::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightFilterAdapter.h, строка 43 · prototype

```
USDIMAGING_API bool UsdImagingLightFilterAdapter::IsSupported(UsdImagingIndexProxy const * index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787385"></a>

## UsdImagingLightFilterAdapter::TrackVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightFilterAdapter.h, строка 51 · prototype

```
USDIMAGING_API void UsdImagingLightFilterAdapter::TrackVariability(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits * timeVaryingBits,UsdImagingInstancerContext const * instancerContext=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787386"></a>

## UsdImagingLightFilterAdapter::UpdateForTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightFilterAdapter.h, строка 60 · prototype

```
USDIMAGING_API void UsdImagingLightFilterAdapter::UpdateForTime(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time,HdDirtyBits requestedBits,UsdImagingInstancerContext const * instancerContext=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787387"></a>

## UsdImagingLightFilterAdapter::ProcessPropertyChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightFilterAdapter.h, строка 74 · prototype

```
USDIMAGING_API HdDirtyBits UsdImagingLightFilterAdapter::ProcessPropertyChange(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & propertyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-787388"></a>

## UsdImagingLightFilterAdapter::MarkDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightFilterAdapter.h, строка 79 · prototype

```
USDIMAGING_API void UsdImagingLightFilterAdapter::MarkDirty(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits dirty,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787389"></a>

## UsdImagingLightFilterAdapter::MarkTransformDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightFilterAdapter.h, строка 85 · prototype

```
USDIMAGING_API void UsdImagingLightFilterAdapter::MarkTransformDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787390"></a>

## UsdImagingLightFilterAdapter::MarkVisibilityDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightFilterAdapter.h, строка 90 · prototype

```
USDIMAGING_API void UsdImagingLightFilterAdapter::MarkVisibilityDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787391"></a>

## UsdImagingLightFilterAdapter::GetMaterialResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightFilterAdapter.h, строка 99 · prototype

```
USDIMAGING_API VtValue UsdImagingLightFilterAdapter::GetMaterialResource(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787392"></a>

## UsdImagingLightFilterAdapter::GetImagingSubprims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightFilterAdapter.h, строка 108 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingLightFilterAdapter::GetImagingSubprims(UsdPrim const & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787393"></a>

## UsdImagingLightFilterAdapter::GetImagingSubprimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightFilterAdapter.h, строка 111 · prototype

```
USDIMAGING_API TfToken UsdImagingLightFilterAdapter::GetImagingSubprimType(UsdPrim const & prim,TfToken const & subprim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787394"></a>

## UsdImagingLightFilterAdapter::GetImagingSubprimData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightFilterAdapter.h, строка 115 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingLightFilterAdapter::GetImagingSubprimData(UsdPrim const & prim,TfToken const & subprim,const UsdImagingDataSourceStageGlobals & stageGlobals)
```

Реализация для этой записи пока не установлена.

<a id="sym-787395"></a>

## UsdImagingLightFilterAdapter::InvalidateImagingSubprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightFilterAdapter.h, строка 121 · prototype

```
USDIMAGING_API HdDataSourceLocatorSet UsdImagingLightFilterAdapter::InvalidateImagingSubprim(UsdPrim const & prim,TfToken const & subprim,TfTokenVector const & properties,UsdImagingPropertyInvalidationType invalidationType)
```

Реализация для этой записи пока не установлена.

<a id="sym-787396"></a>

## UsdImagingLightFilterAdapter::GetPopulationMode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightFilterAdapter.h, строка 128 · prototype

```
USDIMAGING_API PopulationMode UsdImagingLightFilterAdapter::GetPopulationMode()
```

Реализация для этой записи пока не установлена.

<a id="sym-787397"></a>

## UsdImagingLightFilterAdapter::InvalidateImagingSubprimFromDescendent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightFilterAdapter.h, строка 131 · prototype

```
USDIMAGING_API HdDataSourceLocatorSet UsdImagingLightFilterAdapter::InvalidateImagingSubprimFromDescendent(UsdPrim const & prim,UsdPrim const & descendentPrim,TfToken const & subprim,TfTokenVector const & properties,UsdImagingPropertyInvalidationType invalidationType)
```

Реализация для этой записи пока не установлена.

<a id="sym-787398"></a>

## UsdImagingLightFilterAdapter::_RemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/lightFilterAdapter.h, строка 140 · prototype

```
USDIMAGING_API void UsdImagingLightFilterAdapter::_RemovePrim(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787399"></a>

## UsdImagingMaterialAdapter::UsdImagingMaterialAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialAdapter.h, строка 28 · function

```
UsdImagingMaterialAdapter::UsdImagingMaterialAdapter()
```

AST · строки 28–30

```
29 Инициализирует — : UsdImagingPrimAdapter()
30 Пустое тело функции.
```

<a id="sym-787400"></a>

## UsdImagingMaterialAdapter::~UsdImagingMaterialAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialAdapter.h, строка 33 · prototype

```
USDIMAGING_API UsdImagingMaterialAdapter::~UsdImagingMaterialAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-787401"></a>

## UsdImagingMaterialAdapter::GetImagingSubprims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialAdapter.h, строка 42 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingMaterialAdapter::GetImagingSubprims(UsdPrim const & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787402"></a>

## UsdImagingMaterialAdapter::GetImagingSubprimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialAdapter.h, строка 45 · prototype

```
USDIMAGING_API TfToken UsdImagingMaterialAdapter::GetImagingSubprimType(UsdPrim const & prim,TfToken const & subprim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787403"></a>

## UsdImagingMaterialAdapter::GetImagingSubprimData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialAdapter.h, строка 50 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingMaterialAdapter::GetImagingSubprimData(UsdPrim const & prim,TfToken const & subprim,const UsdImagingDataSourceStageGlobals & stageGlobals)
```

Реализация для этой записи пока не установлена.

<a id="sym-787404"></a>

## UsdImagingMaterialAdapter::InvalidateImagingSubprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialAdapter.h, строка 56 · prototype

```
USDIMAGING_API HdDataSourceLocatorSet UsdImagingMaterialAdapter::InvalidateImagingSubprim(UsdPrim const & prim,TfToken const & subprim,TfTokenVector const & properties,UsdImagingPropertyInvalidationType invalidationType)
```

Реализация для этой записи пока не установлена.

<a id="sym-787405"></a>

## UsdImagingMaterialAdapter::GetPopulationMode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialAdapter.h, строка 65 · prototype

```
USDIMAGING_API PopulationMode UsdImagingMaterialAdapter::GetPopulationMode()
```

Реализация для этой записи пока не установлена.

<a id="sym-787406"></a>

## UsdImagingMaterialAdapter::InvalidateImagingSubprimFromDescendent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialAdapter.h, строка 68 · prototype

```
USDIMAGING_API HdDataSourceLocatorSet UsdImagingMaterialAdapter::InvalidateImagingSubprimFromDescendent(UsdPrim const & prim,UsdPrim const & descendentPrim,TfToken const & subprim,TfTokenVector const & properties,UsdImagingPropertyInvalidationType invalidationType)
```

Реализация для этой записи пока не установлена.

<a id="sym-787407"></a>

## UsdImagingMaterialAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialAdapter.h, строка 80 · prototype

```
USDIMAGING_API SdfPath UsdImagingMaterialAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-787408"></a>

## UsdImagingMaterialAdapter::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialAdapter.h, строка 85 · prototype

```
USDIMAGING_API bool UsdImagingMaterialAdapter::IsSupported(UsdImagingIndexProxy const * index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787409"></a>

## UsdImagingMaterialAdapter::TrackVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialAdapter.h, строка 93 · prototype

```
USDIMAGING_API void UsdImagingMaterialAdapter::TrackVariability(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits * timeVaryingBits,UsdImagingInstancerContext const * instancerContext=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787410"></a>

## UsdImagingMaterialAdapter::UpdateForTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialAdapter.h, строка 102 · prototype

```
USDIMAGING_API void UsdImagingMaterialAdapter::UpdateForTime(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time,HdDirtyBits requestedBits,UsdImagingInstancerContext const * instancerContext=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787411"></a>

## UsdImagingMaterialAdapter::ProcessPropertyChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialAdapter.h, строка 116 · prototype

```
USDIMAGING_API HdDirtyBits UsdImagingMaterialAdapter::ProcessPropertyChange(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & propertyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-787412"></a>

## UsdImagingMaterialAdapter::MarkDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialAdapter.h, строка 121 · prototype

```
USDIMAGING_API void UsdImagingMaterialAdapter::MarkDirty(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits dirty,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787413"></a>

## UsdImagingMaterialAdapter::MarkMaterialDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialAdapter.h, строка 127 · prototype

```
USDIMAGING_API void UsdImagingMaterialAdapter::MarkMaterialDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787414"></a>

## UsdImagingMaterialAdapter::ProcessPrimResync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialAdapter.h, строка 132 · prototype

```
USDIMAGING_API void UsdImagingMaterialAdapter::ProcessPrimResync(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787415"></a>

## UsdImagingMaterialAdapter::GetMaterialResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialAdapter.h, строка 140 · prototype

```
USDIMAGING_API VtValue UsdImagingMaterialAdapter::GetMaterialResource(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787416"></a>

## UsdImagingMaterialAdapter::_RemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialAdapter.h, строка 146 · prototype

```
USDIMAGING_API void UsdImagingMaterialAdapter::_RemovePrim(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787417"></a>

## UsdImagingShaderAdapter::UsdImagingShaderAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialAdapter.h, строка 159 · function

```
UsdImagingShaderAdapter::UsdImagingShaderAdapter()
```

AST · строки 159–160

```
160 Инициализирует — : UsdImagingRepresentedByAncestorPrimAdapter()
160 Пустое тело функции.
```

<a id="sym-787418"></a>

## UsdImagingNodeGraphAdapter::UsdImagingNodeGraphAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialAdapter.h, строка 172 · function

```
UsdImagingNodeGraphAdapter::UsdImagingNodeGraphAdapter()
```

AST · строки 172–173

```
173 Инициализирует — : UsdImagingRepresentedByAncestorPrimAdapter()
173 Пустое тело функции.
```

<a id="sym-787419"></a>

## UsdImagingMaterialBindingAPIAdapter::GetImagingSubprimData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingAPIAdapter.h, строка 21 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingMaterialBindingAPIAdapter::GetImagingSubprimData(UsdPrim const & prim,TfToken const & subprim,TfToken const & appliedInstanceName,const UsdImagingDataSourceStageGlobals & stageGlobals)
```

Реализация для этой записи пока не установлена.

<a id="sym-787420"></a>

## UsdImagingMaterialBindingAPIAdapter::InvalidateImagingSubprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingAPIAdapter.h, строка 28 · prototype

```
USDIMAGING_API HdDataSourceLocatorSet UsdImagingMaterialBindingAPIAdapter::InvalidateImagingSubprim(UsdPrim const & prim,TfToken const & subprim,TfToken const & appliedInstanceName,TfTokenVector const & properties,UsdImagingPropertyInvalidationType invalidationType)
```

Реализация для этой записи пока не установлена.

<a id="sym-787421"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingSchema.h, строка 44 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(UsdImagingMaterialBindingSchemaTokens,USDIMAGING_API,USD_IMAGING_MATERIAL_BINDING_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-787422"></a>

## UsdImagingMaterialBindingSchema::UsdImagingMaterialBindingSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingSchema.h, строка 62 · function

```
UsdImagingMaterialBindingSchema::UsdImagingMaterialBindingSchema(HdContainerDataSourceHandle container)
```

AST · строки 62–63

```
63 Инициализирует — : HdSchema(container)
63 Пустое тело функции.
```

<a id="sym-787423"></a>

## UsdImagingMaterialBindingSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingSchema.h, строка 71 · prototype

```
USDIMAGING_API UsdImagingMaterialBindingSchema UsdImagingMaterialBindingSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-787424"></a>

## UsdImagingMaterialBindingSchema::GetDirectMaterialBinding

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingSchema.h, строка 83 · prototype

```
USDIMAGING_API UsdImagingDirectMaterialBindingSchema UsdImagingMaterialBindingSchema::GetDirectMaterialBinding() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787425"></a>

## UsdImagingMaterialBindingSchema::GetCollectionMaterialBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingSchema.h, строка 86 · prototype

```
USDIMAGING_API UsdImagingCollectionMaterialBindingVectorSchema UsdImagingMaterialBindingSchema::GetCollectionMaterialBindings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787426"></a>

## UsdImagingMaterialBindingSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingSchema.h, строка 96 · prototype

```
USDIMAGING_API const TfToken & UsdImagingMaterialBindingSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-787427"></a>

## UsdImagingMaterialBindingSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingSchema.h, строка 101 · prototype

```
USDIMAGING_API const HdDataSourceLocator & UsdImagingMaterialBindingSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-787428"></a>

## UsdImagingMaterialBindingSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingSchema.h, строка 117 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingMaterialBindingSchema::BuildRetained(const HdContainerDataSourceHandle & directMaterialBinding,const HdVectorDataSourceHandle & collectionMaterialBindings)
```

Реализация для этой записи пока не установлена.

<a id="sym-787429"></a>

## UsdImagingMaterialBindingSchema::Builder::SetDirectMaterialBinding

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingSchema.h, строка 132 · prototype

```
USDIMAGING_API Builder & UsdImagingMaterialBindingSchema::Builder::SetDirectMaterialBinding(const HdContainerDataSourceHandle & directMaterialBinding)
```

Реализация для этой записи пока не установлена.

<a id="sym-787430"></a>

## UsdImagingMaterialBindingSchema::Builder::SetCollectionMaterialBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingSchema.h, строка 135 · prototype

```
USDIMAGING_API Builder & UsdImagingMaterialBindingSchema::Builder::SetCollectionMaterialBindings(const HdVectorDataSourceHandle & collectionMaterialBindings)
```

Реализация для этой записи пока не установлена.

<a id="sym-787431"></a>

## UsdImagingMaterialBindingSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingSchema.h, строка 140 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingMaterialBindingSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-787432"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingsResolvingSceneIndex.h, строка 15 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_REF_PTRS(UsdImagingMaterialBindingsResolvingSceneIndex)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-787433"></a>

## UsdImagingMaterialBindingsResolvingSceneIndex::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingsResolvingSceneIndex.h, строка 29 · prototype

```
USDIMAGING_API UsdImagingMaterialBindingsResolvingSceneIndexRefPtr UsdImagingMaterialBindingsResolvingSceneIndex::New(const HdSceneIndexBaseRefPtr & inputSceneIndex,const HdContainerDataSourceHandle & inputArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-787434"></a>

## UsdImagingMaterialBindingsResolvingSceneIndex::~UsdImagingMaterialBindingsResolvingSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingsResolvingSceneIndex.h, строка 33 · prototype

```
USDIMAGING_API UsdImagingMaterialBindingsResolvingSceneIndex::~UsdImagingMaterialBindingsResolvingSceneIndex()
```

Реализация для этой записи пока не установлена.

<a id="sym-787435"></a>

## UsdImagingMaterialBindingsResolvingSceneIndex::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingsResolvingSceneIndex.h, строка 36 · prototype

```
USDIMAGING_API HdSceneIndexPrim UsdImagingMaterialBindingsResolvingSceneIndex::GetPrim(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787436"></a>

## UsdImagingMaterialBindingsResolvingSceneIndex::GetChildPrimPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingsResolvingSceneIndex.h, строка 38 · prototype

```
USDIMAGING_API SdfPathVector UsdImagingMaterialBindingsResolvingSceneIndex::GetChildPrimPaths(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787437"></a>

## UsdImagingMaterialBindingsResolvingSceneIndex::UsdImagingMaterialBindingsResolvingSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingsResolvingSceneIndex.h, строка 41 · prototype

```
UsdImagingMaterialBindingsResolvingSceneIndex::UsdImagingMaterialBindingsResolvingSceneIndex(const HdSceneIndexBaseRefPtr & inputSceneIndex,const HdContainerDataSourceHandle & inputArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-787438"></a>

## UsdImagingMaterialBindingsResolvingSceneIndex::_PrimsAdded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingsResolvingSceneIndex.h, строка 45 · prototype

```
void UsdImagingMaterialBindingsResolvingSceneIndex::_PrimsAdded(const HdSceneIndexBase & sender,const HdSceneIndexObserver::AddedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787439"></a>

## UsdImagingMaterialBindingsResolvingSceneIndex::_PrimsRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingsResolvingSceneIndex.h, строка 49 · prototype

```
void UsdImagingMaterialBindingsResolvingSceneIndex::_PrimsRemoved(const HdSceneIndexBase & sender,const HdSceneIndexObserver::RemovedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787440"></a>

## UsdImagingMaterialBindingsResolvingSceneIndex::_PrimsDirtied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingsResolvingSceneIndex.h, строка 53 · prototype

```
void UsdImagingMaterialBindingsResolvingSceneIndex::_PrimsDirtied(const HdSceneIndexBase & sender,const HdSceneIndexObserver::DirtiedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787441"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingsSchema.h, строка 42 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(UsdImagingMaterialBindingsSchemaTokens,USDIMAGING_API,USD_IMAGING_MATERIAL_BINDINGS_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-787442"></a>

## UsdImagingMaterialBindingsSchema::UsdImagingMaterialBindingsSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingsSchema.h, строка 62 · function

```
UsdImagingMaterialBindingsSchema::UsdImagingMaterialBindingsSchema(HdContainerDataSourceHandle container)
```

AST · строки 62–63

```
63 Инициализирует — : HdSchema(container)
63 Пустое тело функции.
```

<a id="sym-787443"></a>

## UsdImagingMaterialBindingsSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingsSchema.h, строка 71 · prototype

```
USDIMAGING_API UsdImagingMaterialBindingsSchema UsdImagingMaterialBindingsSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-787444"></a>

## UsdImagingMaterialBindingsSchema::GetPurposes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingsSchema.h, строка 81 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingMaterialBindingsSchema::GetPurposes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787445"></a>

## UsdImagingMaterialBindingsSchema::GetMaterialBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingsSchema.h, строка 85 · prototype

```
USDIMAGING_API UsdImagingMaterialBindingVectorSchema UsdImagingMaterialBindingsSchema::GetMaterialBindings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787446"></a>

## UsdImagingMaterialBindingsSchema::GetMaterialBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingsSchema.h, строка 90 · prototype

```
USDIMAGING_API UsdImagingMaterialBindingVectorSchema UsdImagingMaterialBindingsSchema::GetMaterialBindings(const TfToken & purpose) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787447"></a>

## UsdImagingMaterialBindingsSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingsSchema.h, строка 105 · prototype

```
USDIMAGING_API const TfToken & UsdImagingMaterialBindingsSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-787448"></a>

## UsdImagingMaterialBindingsSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialBindingsSchema.h, строка 110 · prototype

```
USDIMAGING_API const HdDataSourceLocator & UsdImagingMaterialBindingsSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-787449"></a>

## UsdImagingBuildHdMaterialNetworkFromTerminal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialParamUtils.h, строка 29 · prototype

```
USDIMAGING_API void UsdImagingBuildHdMaterialNetworkFromTerminal(UsdPrim const & usdTerminal,TfToken const & terminalIdentifier,TfTokenVector const & shaderSourceTypes,TfTokenVector const & renderContexts,HdMaterialNetworkMap * materialNetworkMap,UsdTimeCode time)
```

Реализация для этой записи пока не установлена.

<a id="sym-787450"></a>

## UsdImagingIsHdMaterialNetworkTimeVarying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/materialParamUtils.h, строка 42 · prototype

```
USDIMAGING_API bool UsdImagingIsHdMaterialNetworkTimeVarying(UsdPrim const & usdTerminal)
```

Реализация для этой записи пока не установлена.

<a id="sym-787451"></a>

## UsdImagingMeshAdapter::UsdImagingMeshAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/meshAdapter.h, строка 32 · function

```
UsdImagingMeshAdapter::UsdImagingMeshAdapter()
```

AST · строки 32–34

```
33 Инициализирует — : UsdImagingGprimAdapter()
34 Пустое тело функции.
```

<a id="sym-787452"></a>

## UsdImagingMeshAdapter::~UsdImagingMeshAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/meshAdapter.h, строка 36 · prototype

```
USDIMAGING_API UsdImagingMeshAdapter::~UsdImagingMeshAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-787453"></a>

## UsdImagingMeshAdapter::GetImagingSubprims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/meshAdapter.h, строка 43 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingMeshAdapter::GetImagingSubprims(UsdPrim const & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787454"></a>

## UsdImagingMeshAdapter::GetImagingSubprimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/meshAdapter.h, строка 46 · prototype

```
USDIMAGING_API TfToken UsdImagingMeshAdapter::GetImagingSubprimType(UsdPrim const & prim,TfToken const & subprim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787455"></a>

## UsdImagingMeshAdapter::GetImagingSubprimData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/meshAdapter.h, строка 51 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingMeshAdapter::GetImagingSubprimData(UsdPrim const & prim,TfToken const & subprim,const UsdImagingDataSourceStageGlobals & stageGlobals)
```

Реализация для этой записи пока не установлена.

<a id="sym-787456"></a>

## UsdImagingMeshAdapter::InvalidateImagingSubprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/meshAdapter.h, строка 57 · prototype

```
USDIMAGING_API HdDataSourceLocatorSet UsdImagingMeshAdapter::InvalidateImagingSubprim(UsdPrim const & prim,TfToken const & subprim,TfTokenVector const & properties,UsdImagingPropertyInvalidationType invalidationType)
```

Реализация для этой записи пока не установлена.

<a id="sym-787457"></a>

## UsdImagingMeshAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/meshAdapter.h, строка 68 · prototype

```
USDIMAGING_API SdfPath UsdImagingMeshAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-787458"></a>

## UsdImagingMeshAdapter::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/meshAdapter.h, строка 74 · prototype

```
USDIMAGING_API bool UsdImagingMeshAdapter::IsSupported(UsdImagingIndexProxy const * index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787459"></a>

## UsdImagingMeshAdapter::TrackVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/meshAdapter.h, строка 82 · prototype

```
USDIMAGING_API void UsdImagingMeshAdapter::TrackVariability(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits * timeVaryingBits,UsdImagingInstancerContext const * instancerContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787460"></a>

## UsdImagingMeshAdapter::UpdateForTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/meshAdapter.h, строка 91 · prototype

```
USDIMAGING_API void UsdImagingMeshAdapter::UpdateForTime(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time,HdDirtyBits requestedBits,UsdImagingInstancerContext const * instancerContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787461"></a>

## UsdImagingMeshAdapter::ProcessPropertyChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/meshAdapter.h, строка 103 · prototype

```
USDIMAGING_API HdDirtyBits UsdImagingMeshAdapter::ProcessPropertyChange(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & propertyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-787462"></a>

## UsdImagingMeshAdapter::GetSubdivTags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/meshAdapter.h, строка 112 · prototype

```
USDIMAGING_API PxOsdSubdivTags UsdImagingMeshAdapter::GetSubdivTags(UsdPrim const & usdPrim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787463"></a>

## UsdImagingMeshAdapter::GetTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/meshAdapter.h, строка 117 · prototype

```
USDIMAGING_API VtValue UsdImagingMeshAdapter::GetTopology(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787464"></a>

## UsdImagingMeshAdapter::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/meshAdapter.h, строка 122 · prototype

```
USDIMAGING_API VtValue UsdImagingMeshAdapter::Get(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & key,UsdTimeCode time,VtIntArray * outIndices) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787465"></a>

## UsdImagingMeshAdapter::_IsBuiltinPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/meshAdapter.h, строка 130 · prototype

```
USDIMAGING_API bool UsdImagingMeshAdapter::_IsBuiltinPrimvar(TfToken const & primvarName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787466"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/modelSchema.h, строка 42 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(UsdImagingModelSchemaTokens,USDIMAGING_API,USD_IMAGING_MODEL_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-787467"></a>

## UsdImagingModelSchema::UsdImagingModelSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/modelSchema.h, строка 54 · function

```
UsdImagingModelSchema::UsdImagingModelSchema(HdContainerDataSourceHandle container)
```

AST · строки 54–55

```
55 Инициализирует — : HdSchema(container)
55 Пустое тело функции.
```

<a id="sym-787468"></a>

## UsdImagingModelSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/modelSchema.h, строка 63 · prototype

```
USDIMAGING_API UsdImagingModelSchema UsdImagingModelSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-787469"></a>

## UsdImagingModelSchema::GetModelPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/modelSchema.h, строка 75 · prototype

```
USDIMAGING_API HdPathDataSourceHandle UsdImagingModelSchema::GetModelPath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787470"></a>

## UsdImagingModelSchema::GetAssetIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/modelSchema.h, строка 78 · prototype

```
USDIMAGING_API HdAssetPathDataSourceHandle UsdImagingModelSchema::GetAssetIdentifier() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787471"></a>

## UsdImagingModelSchema::GetAssetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/modelSchema.h, строка 81 · prototype

```
USDIMAGING_API HdStringDataSourceHandle UsdImagingModelSchema::GetAssetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787472"></a>

## UsdImagingModelSchema::GetAssetVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/modelSchema.h, строка 84 · prototype

```
USDIMAGING_API HdStringDataSourceHandle UsdImagingModelSchema::GetAssetVersion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787473"></a>

## UsdImagingModelSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/modelSchema.h, строка 94 · prototype

```
USDIMAGING_API const TfToken & UsdImagingModelSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-787474"></a>

## UsdImagingModelSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/modelSchema.h, строка 99 · prototype

```
USDIMAGING_API const HdDataSourceLocator & UsdImagingModelSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-787475"></a>

## UsdImagingModelSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/modelSchema.h, строка 115 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingModelSchema::BuildRetained(const HdPathDataSourceHandle & modelPath,const HdAssetPathDataSourceHandle & assetIdentifier,const HdStringDataSourceHandle & assetName,const HdStringDataSourceHandle & assetVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-787476"></a>

## UsdImagingModelSchema::Builder::SetModelPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/modelSchema.h, строка 132 · prototype

```
USDIMAGING_API Builder & UsdImagingModelSchema::Builder::SetModelPath(const HdPathDataSourceHandle & modelPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-787477"></a>

## UsdImagingModelSchema::Builder::SetAssetIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/modelSchema.h, строка 135 · prototype

```
USDIMAGING_API Builder & UsdImagingModelSchema::Builder::SetAssetIdentifier(const HdAssetPathDataSourceHandle & assetIdentifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-787478"></a>

## UsdImagingModelSchema::Builder::SetAssetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/modelSchema.h, строка 138 · prototype

```
USDIMAGING_API Builder & UsdImagingModelSchema::Builder::SetAssetName(const HdStringDataSourceHandle & assetName)
```

Реализация для этой записи пока не установлена.

<a id="sym-787479"></a>

## UsdImagingModelSchema::Builder::SetAssetVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/modelSchema.h, строка 141 · prototype

```
USDIMAGING_API Builder & UsdImagingModelSchema::Builder::SetAssetVersion(const HdStringDataSourceHandle & assetVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-787480"></a>

## UsdImagingModelSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/modelSchema.h, строка 146 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingModelSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-787481"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/niPrototypePropagatingSceneIndex.h, строка 17 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_REF_PTRS(HdMergingSceneIndex)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-787482"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/niPrototypePropagatingSceneIndex.h, строка 19 · prototype

```
TF_DECLARE_REF_PTRS(UsdImagingNiPrototypePropagatingSceneIndex)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-787483"></a>

## UsdImagingNiPrototypePropagatingSceneIndex::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/niPrototypePropagatingSceneIndex.h, строка 307 · prototype

```
USDIMAGING_API UsdImagingNiPrototypePropagatingSceneIndexRefPtr UsdImagingNiPrototypePropagatingSceneIndex::New(HdSceneIndexBaseRefPtr const & inputSceneIndex,const TfTokenVector & instanceDataSourceNames,const SceneIndexAppendCallback & sceneIndexAppendCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-787484"></a>

## UsdImagingNiPrototypePropagatingSceneIndex::~UsdImagingNiPrototypePropagatingSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/niPrototypePropagatingSceneIndex.h, строка 313 · prototype

```
USDIMAGING_API UsdImagingNiPrototypePropagatingSceneIndex::~UsdImagingNiPrototypePropagatingSceneIndex()
```

Реализация для этой записи пока не установлена.

<a id="sym-787485"></a>

## UsdImagingNiPrototypePropagatingSceneIndex::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/niPrototypePropagatingSceneIndex.h, строка 316 · prototype

```
USDIMAGING_API HdSceneIndexPrim UsdImagingNiPrototypePropagatingSceneIndex::GetPrim(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787486"></a>

## UsdImagingNiPrototypePropagatingSceneIndex::GetChildPrimPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/niPrototypePropagatingSceneIndex.h, строка 319 · prototype

```
USDIMAGING_API SdfPathVector UsdImagingNiPrototypePropagatingSceneIndex::GetChildPrimPaths(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787487"></a>

## UsdImagingNiPrototypePropagatingSceneIndex::GetInputScenes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/niPrototypePropagatingSceneIndex.h, строка 322 · prototype

```
USDIMAGING_API std::vector<HdSceneIndexBaseRefPtr> UsdImagingNiPrototypePropagatingSceneIndex::GetInputScenes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787488"></a>

## UsdImagingNiPrototypePropagatingSceneIndex::GetEncapsulatedScenes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/niPrototypePropagatingSceneIndex.h, строка 325 · prototype

```
USDIMAGING_API std::vector<HdSceneIndexBaseRefPtr> UsdImagingNiPrototypePropagatingSceneIndex::GetEncapsulatedScenes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787489"></a>

## UsdImagingNiPrototypePropagatingSceneIndex::_InstanceAggregationSceneIndexObserver::_InstanceAggregationSceneIndexObserver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/niPrototypePropagatingSceneIndex.h, строка 338 · prototype

```
UsdImagingNiPrototypePropagatingSceneIndex::_InstanceAggregationSceneIndexObserver::_InstanceAggregationSceneIndexObserver(UsdImagingNiPrototypePropagatingSceneIndex * owner)
```

Реализация для этой записи пока не установлена.

<a id="sym-787490"></a>

## UsdImagingNiPrototypePropagatingSceneIndex::_InstanceAggregationSceneIndexObserver::PrimsAdded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/niPrototypePropagatingSceneIndex.h, строка 341 · prototype

```
void UsdImagingNiPrototypePropagatingSceneIndex::_InstanceAggregationSceneIndexObserver::PrimsAdded(const HdSceneIndexBase & sender,const AddedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787491"></a>

## UsdImagingNiPrototypePropagatingSceneIndex::_InstanceAggregationSceneIndexObserver::PrimsDirtied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/niPrototypePropagatingSceneIndex.h, строка 344 · prototype

```
void UsdImagingNiPrototypePropagatingSceneIndex::_InstanceAggregationSceneIndexObserver::PrimsDirtied(const HdSceneIndexBase & sender,const DirtiedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787492"></a>

## UsdImagingNiPrototypePropagatingSceneIndex::_InstanceAggregationSceneIndexObserver::PrimsRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/niPrototypePropagatingSceneIndex.h, строка 347 · prototype

```
void UsdImagingNiPrototypePropagatingSceneIndex::_InstanceAggregationSceneIndexObserver::PrimsRemoved(const HdSceneIndexBase & sender,const RemovedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787493"></a>

## UsdImagingNiPrototypePropagatingSceneIndex::_InstanceAggregationSceneIndexObserver::PrimsRenamed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/niPrototypePropagatingSceneIndex.h, строка 350 · prototype

```
void UsdImagingNiPrototypePropagatingSceneIndex::_InstanceAggregationSceneIndexObserver::PrimsRenamed(const HdSceneIndexBase & sender,const RenamedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787494"></a>

## UsdImagingNiPrototypePropagatingSceneIndex::_MergingSceneIndexObserver::_MergingSceneIndexObserver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/niPrototypePropagatingSceneIndex.h, строка 362 · prototype

```
UsdImagingNiPrototypePropagatingSceneIndex::_MergingSceneIndexObserver::_MergingSceneIndexObserver(UsdImagingNiPrototypePropagatingSceneIndex * owner)
```

Реализация для этой записи пока не установлена.

<a id="sym-787495"></a>

## UsdImagingNiPrototypePropagatingSceneIndex::_MergingSceneIndexObserver::PrimsAdded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/niPrototypePropagatingSceneIndex.h, строка 365 · prototype

```
void UsdImagingNiPrototypePropagatingSceneIndex::_MergingSceneIndexObserver::PrimsAdded(const HdSceneIndexBase & sender,const AddedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787496"></a>

## UsdImagingNiPrototypePropagatingSceneIndex::_MergingSceneIndexObserver::PrimsDirtied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/niPrototypePropagatingSceneIndex.h, строка 368 · prototype

```
void UsdImagingNiPrototypePropagatingSceneIndex::_MergingSceneIndexObserver::PrimsDirtied(const HdSceneIndexBase & sender,const DirtiedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787497"></a>

## UsdImagingNiPrototypePropagatingSceneIndex::_MergingSceneIndexObserver::PrimsRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/niPrototypePropagatingSceneIndex.h, строка 371 · prototype

```
void UsdImagingNiPrototypePropagatingSceneIndex::_MergingSceneIndexObserver::PrimsRemoved(const HdSceneIndexBase & sender,const RemovedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787498"></a>

## UsdImagingNiPrototypePropagatingSceneIndex::_MergingSceneIndexObserver::PrimsRenamed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/niPrototypePropagatingSceneIndex.h, строка 374 · prototype

```
void UsdImagingNiPrototypePropagatingSceneIndex::_MergingSceneIndexObserver::PrimsRenamed(const HdSceneIndexBase & sender,const RenamedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787499"></a>

## UsdImagingNiPrototypePropagatingSceneIndex::_New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/niPrototypePropagatingSceneIndex.h, строка 383 · prototype

```
UsdImagingNiPrototypePropagatingSceneIndexRefPtr UsdImagingNiPrototypePropagatingSceneIndex::_New(const TfToken & prototypeName,HdContainerDataSourceHandle const & prototypeRootOverlayDs,_SceneIndexCacheSharedPtr const & cache)
```

Комментарий исходника

```
Use prototypeName to instantiate for "scene root".
```

<a id="sym-787500"></a>

## UsdImagingNiPrototypePropagatingSceneIndex::UsdImagingNiPrototypePropagatingSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/niPrototypePropagatingSceneIndex.h, строка 388 · prototype

```
UsdImagingNiPrototypePropagatingSceneIndex::UsdImagingNiPrototypePropagatingSceneIndex(const TfToken & prototypeName,HdContainerDataSourceHandle const & prototypeRootOverlayDs,_SceneIndexCacheSharedPtr const & cache)
```

Реализация для этой записи пока не установлена.

<a id="sym-787501"></a>

## UsdImagingNiPrototypePropagatingSceneIndex::_Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/niPrototypePropagatingSceneIndex.h, строка 393 · prototype

```
void UsdImagingNiPrototypePropagatingSceneIndex::_Populate(HdSceneIndexBaseRefPtr const & instanceAggregationSceneIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-787502"></a>

## UsdImagingNiPrototypePropagatingSceneIndex::_PrimsAdded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/niPrototypePropagatingSceneIndex.h, строка 394 · prototype

```
void UsdImagingNiPrototypePropagatingSceneIndex::_PrimsAdded(const HdSceneIndexObserver::AddedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787503"></a>

## UsdImagingNiPrototypePropagatingSceneIndex::_AddPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/niPrototypePropagatingSceneIndex.h, строка 396 · prototype

```
void UsdImagingNiPrototypePropagatingSceneIndex::_AddPrim(const SdfPath & primPath,_MergingSceneIndexOperations * mergingSceneIndexOperations)
```

Реализация для этой записи пока не установлена.

<a id="sym-787504"></a>

## UsdImagingNiPrototypePropagatingSceneIndex::_PrimsRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/niPrototypePropagatingSceneIndex.h, строка 399 · prototype

```
void UsdImagingNiPrototypePropagatingSceneIndex::_PrimsRemoved(const HdSceneIndexObserver::RemovedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787505"></a>

## UsdImagingNiPrototypePropagatingSceneIndex::_RemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/niPrototypePropagatingSceneIndex.h, строка 401 · prototype

```
void UsdImagingNiPrototypePropagatingSceneIndex::_RemovePrim(const SdfPath & primPath,_MergingSceneIndexOperations * mergingSceneIndexOperations)
```

Реализация для этой записи пока не установлена.

<a id="sym-787506"></a>

## UsdImagingNurbsCurvesAdapter::UsdImagingNurbsCurvesAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsCurvesAdapter.h, строка 29 · function

```
UsdImagingNurbsCurvesAdapter::UsdImagingNurbsCurvesAdapter()
```

AST · строки 29–31

```
30 Инициализирует — : UsdImagingGprimAdapter()
31 Пустое тело функции.
```

<a id="sym-787507"></a>

## UsdImagingNurbsCurvesAdapter::~UsdImagingNurbsCurvesAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsCurvesAdapter.h, строка 34 · prototype

```
USDIMAGING_API UsdImagingNurbsCurvesAdapter::~UsdImagingNurbsCurvesAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-787508"></a>

## UsdImagingNurbsCurvesAdapter::GetImagingSubprims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsCurvesAdapter.h, строка 41 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingNurbsCurvesAdapter::GetImagingSubprims(UsdPrim const & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787509"></a>

## UsdImagingNurbsCurvesAdapter::GetImagingSubprimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsCurvesAdapter.h, строка 44 · prototype

```
USDIMAGING_API TfToken UsdImagingNurbsCurvesAdapter::GetImagingSubprimType(UsdPrim const & prim,TfToken const & subprim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787510"></a>

## UsdImagingNurbsCurvesAdapter::GetImagingSubprimData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsCurvesAdapter.h, строка 49 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingNurbsCurvesAdapter::GetImagingSubprimData(UsdPrim const & prim,TfToken const & subprim,const UsdImagingDataSourceStageGlobals & stageGlobals)
```

Реализация для этой записи пока не установлена.

<a id="sym-787511"></a>

## UsdImagingNurbsCurvesAdapter::InvalidateImagingSubprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsCurvesAdapter.h, строка 55 · prototype

```
USDIMAGING_API HdDataSourceLocatorSet UsdImagingNurbsCurvesAdapter::InvalidateImagingSubprim(UsdPrim const & prim,TfToken const & subprim,TfTokenVector const & properties,UsdImagingPropertyInvalidationType invalidationType)
```

Реализация для этой записи пока не установлена.

<a id="sym-787512"></a>

## UsdImagingNurbsCurvesAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsCurvesAdapter.h, строка 66 · prototype

```
USDIMAGING_API SdfPath UsdImagingNurbsCurvesAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-787513"></a>

## UsdImagingNurbsCurvesAdapter::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsCurvesAdapter.h, строка 72 · prototype

```
USDIMAGING_API bool UsdImagingNurbsCurvesAdapter::IsSupported(UsdImagingIndexProxy const * index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787514"></a>

## UsdImagingNurbsCurvesAdapter::TrackVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsCurvesAdapter.h, строка 80 · prototype

```
USDIMAGING_API void UsdImagingNurbsCurvesAdapter::TrackVariability(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits * timeVaryingBits,UsdImagingInstancerContext const * instancerContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787515"></a>

## UsdImagingNurbsCurvesAdapter::UpdateForTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsCurvesAdapter.h, строка 89 · prototype

```
USDIMAGING_API void UsdImagingNurbsCurvesAdapter::UpdateForTime(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time,HdDirtyBits requestedBits,UsdImagingInstancerContext const * instancerContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787516"></a>

## UsdImagingNurbsCurvesAdapter::ProcessPropertyChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsCurvesAdapter.h, строка 98 · prototype

```
USDIMAGING_API HdDirtyBits UsdImagingNurbsCurvesAdapter::ProcessPropertyChange(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & propertyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-787517"></a>

## UsdImagingNurbsCurvesAdapter::GetTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsCurvesAdapter.h, строка 107 · prototype

```
USDIMAGING_API VtValue UsdImagingNurbsCurvesAdapter::GetTopology(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787518"></a>

## UsdImagingNurbsCurvesAdapter::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsCurvesAdapter.h, строка 112 · prototype

```
USDIMAGING_API VtValue UsdImagingNurbsCurvesAdapter::Get(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & key,UsdTimeCode time,VtIntArray * outIndices) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787519"></a>

## UsdImagingNurbsCurvesAdapter::_IsBuiltinPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsCurvesAdapter.h, строка 120 · prototype

```
USDIMAGING_API bool UsdImagingNurbsCurvesAdapter::_IsBuiltinPrimvar(TfToken const & primvarName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787520"></a>

## UsdImagingNurbsPatchAdapter::UsdImagingNurbsPatchAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsPatchAdapter.h, строка 29 · function

```
UsdImagingNurbsPatchAdapter::UsdImagingNurbsPatchAdapter()
```

AST · строки 29–31

```
30 Инициализирует — : UsdImagingGprimAdapter()
31 Пустое тело функции.
```

<a id="sym-787521"></a>

## UsdImagingNurbsPatchAdapter::~UsdImagingNurbsPatchAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsPatchAdapter.h, строка 33 · prototype

```
USDIMAGING_API UsdImagingNurbsPatchAdapter::~UsdImagingNurbsPatchAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-787522"></a>

## UsdImagingNurbsPatchAdapter::GetImagingSubprims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsPatchAdapter.h, строка 40 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingNurbsPatchAdapter::GetImagingSubprims(UsdPrim const & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787523"></a>

## UsdImagingNurbsPatchAdapter::GetImagingSubprimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsPatchAdapter.h, строка 43 · prototype

```
USDIMAGING_API TfToken UsdImagingNurbsPatchAdapter::GetImagingSubprimType(UsdPrim const & prim,TfToken const & subprim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787524"></a>

## UsdImagingNurbsPatchAdapter::GetImagingSubprimData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsPatchAdapter.h, строка 48 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingNurbsPatchAdapter::GetImagingSubprimData(UsdPrim const & prim,TfToken const & subprim,const UsdImagingDataSourceStageGlobals & stageGlobals)
```

Реализация для этой записи пока не установлена.

<a id="sym-787525"></a>

## UsdImagingNurbsPatchAdapter::InvalidateImagingSubprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsPatchAdapter.h, строка 54 · prototype

```
USDIMAGING_API HdDataSourceLocatorSet UsdImagingNurbsPatchAdapter::InvalidateImagingSubprim(UsdPrim const & prim,TfToken const & subprim,TfTokenVector const & properties,UsdImagingPropertyInvalidationType invalidationType)
```

Реализация для этой записи пока не установлена.

<a id="sym-787526"></a>

## UsdImagingNurbsPatchAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsPatchAdapter.h, строка 65 · prototype

```
USDIMAGING_API SdfPath UsdImagingNurbsPatchAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-787527"></a>

## UsdImagingNurbsPatchAdapter::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsPatchAdapter.h, строка 71 · prototype

```
USDIMAGING_API bool UsdImagingNurbsPatchAdapter::IsSupported(UsdImagingIndexProxy const * index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787528"></a>

## UsdImagingNurbsPatchAdapter::TrackVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsPatchAdapter.h, строка 79 · prototype

```
USDIMAGING_API void UsdImagingNurbsPatchAdapter::TrackVariability(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits * timeVaryingBits,UsdImagingInstancerContext const * instancerContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787529"></a>

## UsdImagingNurbsPatchAdapter::ProcessPropertyChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsPatchAdapter.h, строка 87 · prototype

```
USDIMAGING_API HdDirtyBits UsdImagingNurbsPatchAdapter::ProcessPropertyChange(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & propertyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-787530"></a>

## UsdImagingNurbsPatchAdapter::GetTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsPatchAdapter.h, строка 96 · prototype

```
USDIMAGING_API VtValue UsdImagingNurbsPatchAdapter::GetTopology(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787531"></a>

## UsdImagingNurbsPatchAdapter::GetPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsPatchAdapter.h, строка 103 · prototype

```
USDIMAGING_API VtValue UsdImagingNurbsPatchAdapter::GetPoints(UsdPrim const & prim,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787532"></a>

## UsdImagingNurbsPatchAdapter::GetMeshPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsPatchAdapter.h, строка 109 · prototype

```
USDIMAGING_API VtValue UsdImagingNurbsPatchAdapter::GetMeshPoints(UsdPrim const & prim,UsdTimeCode time)
```

Реализация для этой записи пока не установлена.

<a id="sym-787533"></a>

## UsdImagingNurbsPatchAdapter::GetMeshTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/nurbsPatchAdapter.h, строка 114 · prototype

```
USDIMAGING_API VtValue UsdImagingNurbsPatchAdapter::GetMeshTopology(UsdPrim const & prim,UsdTimeCode time)
```

Реализация для этой записи пока не установлена.

<a id="sym-787534"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/piPrototypePropagatingSceneIndex.h, строка 16 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_REF_PTRS(UsdImagingPiPrototypePropagatingSceneIndex)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-787535"></a>

## UsdImagingPiPrototypePropagatingSceneIndex::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/piPrototypePropagatingSceneIndex.h, строка 355 · prototype

```
USDIMAGING_API UsdImagingPiPrototypePropagatingSceneIndexRefPtr UsdImagingPiPrototypePropagatingSceneIndex::New(HdSceneIndexBaseRefPtr const & inputSceneIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-787536"></a>

## UsdImagingPiPrototypePropagatingSceneIndex::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/piPrototypePropagatingSceneIndex.h, строка 359 · prototype

```
USDIMAGING_API HdSceneIndexPrim UsdImagingPiPrototypePropagatingSceneIndex::GetPrim(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787537"></a>

## UsdImagingPiPrototypePropagatingSceneIndex::GetChildPrimPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/piPrototypePropagatingSceneIndex.h, строка 362 · prototype

```
USDIMAGING_API SdfPathVector UsdImagingPiPrototypePropagatingSceneIndex::GetChildPrimPaths(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787538"></a>

## UsdImagingPiPrototypePropagatingSceneIndex::GetInputScenes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/piPrototypePropagatingSceneIndex.h, строка 365 · prototype

```
USDIMAGING_API std::vector<HdSceneIndexBaseRefPtr> UsdImagingPiPrototypePropagatingSceneIndex::GetInputScenes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787539"></a>

## UsdImagingPiPrototypePropagatingSceneIndex::GetEncapsulatedScenes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/piPrototypePropagatingSceneIndex.h, строка 368 · prototype

```
USDIMAGING_API std::vector<HdSceneIndexBaseRefPtr> UsdImagingPiPrototypePropagatingSceneIndex::GetEncapsulatedScenes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787540"></a>

## UsdImagingPiPrototypePropagatingSceneIndex::UsdImagingPiPrototypePropagatingSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/piPrototypePropagatingSceneIndex.h, строка 371 · prototype

```
UsdImagingPiPrototypePropagatingSceneIndex::UsdImagingPiPrototypePropagatingSceneIndex(const HdSceneIndexBaseRefPtr & inputSceneIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-787541"></a>

## UsdImagingPiPrototypePropagatingSceneIndex::_MergingSceneIndexObserver::_MergingSceneIndexObserver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/piPrototypePropagatingSceneIndex.h, строка 378 · prototype

```
UsdImagingPiPrototypePropagatingSceneIndex::_MergingSceneIndexObserver::_MergingSceneIndexObserver(UsdImagingPiPrototypePropagatingSceneIndex * owner)
```

Реализация для этой записи пока не установлена.

<a id="sym-787542"></a>

## UsdImagingPiPrototypePropagatingSceneIndex::_MergingSceneIndexObserver::PrimsAdded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/piPrototypePropagatingSceneIndex.h, строка 381 · prototype

```
void UsdImagingPiPrototypePropagatingSceneIndex::_MergingSceneIndexObserver::PrimsAdded(const HdSceneIndexBase & sender,const AddedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787543"></a>

## UsdImagingPiPrototypePropagatingSceneIndex::_MergingSceneIndexObserver::PrimsDirtied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/piPrototypePropagatingSceneIndex.h, строка 384 · prototype

```
void UsdImagingPiPrototypePropagatingSceneIndex::_MergingSceneIndexObserver::PrimsDirtied(const HdSceneIndexBase & sender,const DirtiedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787544"></a>

## UsdImagingPiPrototypePropagatingSceneIndex::_MergingSceneIndexObserver::PrimsRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/piPrototypePropagatingSceneIndex.h, строка 387 · prototype

```
void UsdImagingPiPrototypePropagatingSceneIndex::_MergingSceneIndexObserver::PrimsRemoved(const HdSceneIndexBase & sender,const RemovedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787545"></a>

## UsdImagingPiPrototypePropagatingSceneIndex::_MergingSceneIndexObserver::PrimsRenamed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/piPrototypePropagatingSceneIndex.h, строка 390 · prototype

```
void UsdImagingPiPrototypePropagatingSceneIndex::_MergingSceneIndexObserver::PrimsRenamed(const HdSceneIndexBase & sender,const RenamedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787546"></a>

## UsdImagingPlaneAdapter::UsdImagingPlaneAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/planeAdapter.h, строка 29 · function

```
UsdImagingPlaneAdapter::UsdImagingPlaneAdapter()
```

AST · строки 29–31

```
30 Инициализирует — : UsdImagingGprimAdapter()
31 Пустое тело функции.
```

<a id="sym-787547"></a>

## UsdImagingPlaneAdapter::~UsdImagingPlaneAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/planeAdapter.h, строка 33 · prototype

```
USDIMAGING_API UsdImagingPlaneAdapter::~UsdImagingPlaneAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-787548"></a>

## UsdImagingPlaneAdapter::GetImagingSubprims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/planeAdapter.h, строка 40 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingPlaneAdapter::GetImagingSubprims(UsdPrim const & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787549"></a>

## UsdImagingPlaneAdapter::GetImagingSubprimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/planeAdapter.h, строка 43 · prototype

```
USDIMAGING_API TfToken UsdImagingPlaneAdapter::GetImagingSubprimType(UsdPrim const & prim,TfToken const & subprim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787550"></a>

## UsdImagingPlaneAdapter::GetImagingSubprimData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/planeAdapter.h, строка 48 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingPlaneAdapter::GetImagingSubprimData(UsdPrim const & prim,TfToken const & subprim,const UsdImagingDataSourceStageGlobals & stageGlobals)
```

Реализация для этой записи пока не установлена.

<a id="sym-787551"></a>

## UsdImagingPlaneAdapter::InvalidateImagingSubprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/planeAdapter.h, строка 54 · prototype

```
USDIMAGING_API HdDataSourceLocatorSet UsdImagingPlaneAdapter::InvalidateImagingSubprim(UsdPrim const & prim,TfToken const & subprim,TfTokenVector const & properties,UsdImagingPropertyInvalidationType invalidationType)
```

Реализация для этой записи пока не установлена.

<a id="sym-787552"></a>

## UsdImagingPlaneAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/planeAdapter.h, строка 65 · prototype

```
USDIMAGING_API SdfPath UsdImagingPlaneAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-787553"></a>

## UsdImagingPlaneAdapter::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/planeAdapter.h, строка 71 · prototype

```
USDIMAGING_API bool UsdImagingPlaneAdapter::IsSupported(UsdImagingIndexProxy const * index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787554"></a>

## UsdImagingPlaneAdapter::ProcessPropertyChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/planeAdapter.h, строка 74 · prototype

```
USDIMAGING_API HdDirtyBits UsdImagingPlaneAdapter::ProcessPropertyChange(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & propertyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-787555"></a>

## UsdImagingPlaneAdapter::TrackVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/planeAdapter.h, строка 84 · prototype

```
USDIMAGING_API void UsdImagingPlaneAdapter::TrackVariability(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits * timeVaryingBits,UsdImagingInstancerContext const * instancerContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787556"></a>

## UsdImagingPlaneAdapter::GetTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/planeAdapter.h, строка 96 · prototype

```
USDIMAGING_API VtValue UsdImagingPlaneAdapter::GetTopology(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787557"></a>

## UsdImagingPlaneAdapter::GetPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/planeAdapter.h, строка 103 · prototype

```
USDIMAGING_API VtValue UsdImagingPlaneAdapter::GetPoints(UsdPrim const & prim,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787558"></a>

## UsdImagingPlaneAdapter::GetMeshPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/planeAdapter.h, строка 109 · prototype

```
USDIMAGING_API VtValue UsdImagingPlaneAdapter::GetMeshPoints(UsdPrim const & prim,UsdTimeCode time)
```

Реализация для этой записи пока не установлена.

<a id="sym-787559"></a>

## UsdImagingPlaneAdapter::GetMeshTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/planeAdapter.h, строка 114 · prototype

```
USDIMAGING_API VtValue UsdImagingPlaneAdapter::GetMeshTopology()
```

Реализация для этой записи пока не установлена.

<a id="sym-787560"></a>

## UsdImagingPluginLightAdapter::UsdImagingPluginLightAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pluginLightAdapter.h, строка 29 · function

```
UsdImagingPluginLightAdapter::UsdImagingPluginLightAdapter()
```

AST · строки 29–31

```
30 Инициализирует — : UsdImagingLightAdapter()
31 Пустое тело функции.
```

<a id="sym-787561"></a>

## UsdImagingPluginLightAdapter::~UsdImagingPluginLightAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pluginLightAdapter.h, строка 34 · prototype

```
USDIMAGING_API UsdImagingPluginLightAdapter::~UsdImagingPluginLightAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-787562"></a>

## UsdImagingPluginLightAdapter::GetImagingSubprims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pluginLightAdapter.h, строка 41 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingPluginLightAdapter::GetImagingSubprims(UsdPrim const & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787563"></a>

## UsdImagingPluginLightAdapter::GetImagingSubprimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pluginLightAdapter.h, строка 44 · prototype

```
USDIMAGING_API TfToken UsdImagingPluginLightAdapter::GetImagingSubprimType(UsdPrim const & prim,TfToken const & subprim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787564"></a>

## UsdImagingPluginLightAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pluginLightAdapter.h, строка 50 · prototype

```
USDIMAGING_API SdfPath UsdImagingPluginLightAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-787565"></a>

## UsdImagingPluginLightAdapter::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pluginLightAdapter.h, строка 55 · prototype

```
USDIMAGING_API bool UsdImagingPluginLightAdapter::IsSupported(UsdImagingIndexProxy const * index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787566"></a>

## UsdImagingPluginLightAdapter::_RemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pluginLightAdapter.h, строка 58 · prototype

```
void UsdImagingPluginLightAdapter::_RemovePrim(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787567"></a>

## UsdImagingPluginLightFilterAdapter::UsdImagingPluginLightFilterAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pluginLightFilterAdapter.h, строка 29 · function

```
UsdImagingPluginLightFilterAdapter::UsdImagingPluginLightFilterAdapter()
```

AST · строки 29–31

```
30 Инициализирует — : UsdImagingLightFilterAdapter()
31 Пустое тело функции.
```

<a id="sym-787568"></a>

## UsdImagingPluginLightFilterAdapter::~UsdImagingPluginLightFilterAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pluginLightFilterAdapter.h, строка 34 · prototype

```
USDIMAGING_API UsdImagingPluginLightFilterAdapter::~UsdImagingPluginLightFilterAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-787569"></a>

## UsdImagingPluginLightFilterAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pluginLightFilterAdapter.h, строка 37 · prototype

```
USDIMAGING_API SdfPath UsdImagingPluginLightFilterAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-787570"></a>

## UsdImagingPluginLightFilterAdapter::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pluginLightFilterAdapter.h, строка 42 · prototype

```
USDIMAGING_API bool UsdImagingPluginLightFilterAdapter::IsSupported(UsdImagingIndexProxy const * index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787571"></a>

## UsdImagingPluginLightFilterAdapter::_RemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pluginLightFilterAdapter.h, строка 45 · prototype

```
void UsdImagingPluginLightFilterAdapter::_RemovePrim(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787572"></a>

## UsdImagingPointInstancerAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 34 · prototype

```
USDIMAGING_API SdfPath UsdImagingPointInstancerAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-787573"></a>

## UsdImagingPointInstancerAdapter::ShouldCullChildren

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 40 · prototype

```
USDIMAGING_API bool UsdImagingPointInstancerAdapter::ShouldCullChildren() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787574"></a>

## UsdImagingPointInstancerAdapter::IsInstancerAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 43 · prototype

```
USDIMAGING_API bool UsdImagingPointInstancerAdapter::IsInstancerAdapter() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787575"></a>

## UsdImagingPointInstancerAdapter::GetImagingSubprims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 50 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingPointInstancerAdapter::GetImagingSubprims(UsdPrim const & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787576"></a>

## UsdImagingPointInstancerAdapter::GetImagingSubprimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 53 · prototype

```
USDIMAGING_API TfToken UsdImagingPointInstancerAdapter::GetImagingSubprimType(UsdPrim const & prim,TfToken const & subprim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787577"></a>

## UsdImagingPointInstancerAdapter::GetImagingSubprimData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 58 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingPointInstancerAdapter::GetImagingSubprimData(UsdPrim const & prim,TfToken const & subprim,const UsdImagingDataSourceStageGlobals & stageGlobals)
```

Реализация для этой записи пока не установлена.

<a id="sym-787578"></a>

## UsdImagingPointInstancerAdapter::InvalidateImagingSubprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 64 · prototype

```
USDIMAGING_API HdDataSourceLocatorSet UsdImagingPointInstancerAdapter::InvalidateImagingSubprim(UsdPrim const & prim,TfToken const & subprim,TfTokenVector const & properties,UsdImagingPropertyInvalidationType invalidationType)
```

Реализация для этой записи пока не установлена.

<a id="sym-787579"></a>

## UsdImagingPointInstancerAdapter::TrackVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 75 · prototype

```
USDIMAGING_API void UsdImagingPointInstancerAdapter::TrackVariability(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits * timeVaryingBits,UsdImagingInstancerContext const * instancerContext=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787580"></a>

## UsdImagingPointInstancerAdapter::UpdateForTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 82 · prototype

```
USDIMAGING_API void UsdImagingPointInstancerAdapter::UpdateForTime(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time,HdDirtyBits requestedBits,UsdImagingInstancerContext const * instancerContext=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787581"></a>

## UsdImagingPointInstancerAdapter::ProcessPropertyChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 94 · prototype

```
USDIMAGING_API HdDirtyBits UsdImagingPointInstancerAdapter::ProcessPropertyChange(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & propertyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-787582"></a>

## UsdImagingPointInstancerAdapter::ProcessPrimResync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 100 · prototype

```
USDIMAGING_API void UsdImagingPointInstancerAdapter::ProcessPrimResync(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787583"></a>

## UsdImagingPointInstancerAdapter::ProcessPrimRemoval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 104 · prototype

```
USDIMAGING_API void UsdImagingPointInstancerAdapter::ProcessPrimRemoval(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787584"></a>

## UsdImagingPointInstancerAdapter::MarkDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 108 · prototype

```
USDIMAGING_API void UsdImagingPointInstancerAdapter::MarkDirty(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits dirty,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787585"></a>

## UsdImagingPointInstancerAdapter::MarkRefineLevelDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 114 · prototype

```
USDIMAGING_API void UsdImagingPointInstancerAdapter::MarkRefineLevelDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787586"></a>

## UsdImagingPointInstancerAdapter::MarkReprDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 119 · prototype

```
USDIMAGING_API void UsdImagingPointInstancerAdapter::MarkReprDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787587"></a>

## UsdImagingPointInstancerAdapter::MarkCullStyleDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 124 · prototype

```
USDIMAGING_API void UsdImagingPointInstancerAdapter::MarkCullStyleDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787588"></a>

## UsdImagingPointInstancerAdapter::MarkRenderTagDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 129 · prototype

```
USDIMAGING_API void UsdImagingPointInstancerAdapter::MarkRenderTagDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787589"></a>

## UsdImagingPointInstancerAdapter::MarkTransformDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 134 · prototype

```
USDIMAGING_API void UsdImagingPointInstancerAdapter::MarkTransformDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787590"></a>

## UsdImagingPointInstancerAdapter::MarkVisibilityDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 139 · prototype

```
USDIMAGING_API void UsdImagingPointInstancerAdapter::MarkVisibilityDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787591"></a>

## UsdImagingPointInstancerAdapter::MarkLightParamsDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 144 · prototype

```
USDIMAGING_API void UsdImagingPointInstancerAdapter::MarkLightParamsDirty(const UsdPrim & prim,const SdfPath & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787592"></a>

## UsdImagingPointInstancerAdapter::MarkCollectionsDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 150 · prototype

```
USDIMAGING_API void UsdImagingPointInstancerAdapter::MarkCollectionsDirty(const UsdPrim & prim,const SdfPath & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787593"></a>

## UsdImagingPointInstancerAdapter::GetInstancerTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 160 · prototype

```
USDIMAGING_API GfMatrix4d UsdImagingPointInstancerAdapter::GetInstancerTransform(UsdPrim const & instancerPrim,SdfPath const & instancerPath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787594"></a>

## UsdImagingPointInstancerAdapter::SampleInstancerTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 165 · prototype

```
USDIMAGING_API size_t UsdImagingPointInstancerAdapter::SampleInstancerTransform(UsdPrim const & instancerPrim,SdfPath const & instancerPath,UsdTimeCode time,size_t maxNumSamples,float * sampleTimes,GfMatrix4d * sampleValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-787595"></a>

## UsdImagingPointInstancerAdapter::GetInstancerId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 173 · prototype

```
USDIMAGING_API SdfPath UsdImagingPointInstancerAdapter::GetInstancerId(UsdPrim const & usdPrim,SdfPath const & cachePath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787596"></a>

## UsdImagingPointInstancerAdapter::GetInstancerPrototypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 178 · prototype

```
USDIMAGING_API SdfPathVector UsdImagingPointInstancerAdapter::GetInstancerPrototypes(UsdPrim const & usdPrim,SdfPath const & cachePath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787597"></a>

## UsdImagingPointInstancerAdapter::GetTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 183 · prototype

```
USDIMAGING_API GfMatrix4d UsdImagingPointInstancerAdapter::GetTransform(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time,bool ignoreRootTransform=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787598"></a>

## UsdImagingPointInstancerAdapter::SampleTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 189 · prototype

```
USDIMAGING_API size_t UsdImagingPointInstancerAdapter::SampleTransform(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time,size_t maxNumSamples,float * sampleTimes,GfMatrix4d * sampleValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-787599"></a>

## UsdImagingPointInstancerAdapter::SamplePrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 197 · prototype

```
USDIMAGING_API size_t UsdImagingPointInstancerAdapter::SamplePrimvar(UsdPrim const & usdPrim,SdfPath const & cachePath,TfToken const & key,UsdTimeCode time,size_t maxNumSamples,float * sampleTimes,VtValue * sampleValues,VtIntArray * sampleIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-787600"></a>

## UsdImagingPointInstancerAdapter::GetSubdivTags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 207 · prototype

```
USDIMAGING_API PxOsdSubdivTags UsdImagingPointInstancerAdapter::GetSubdivTags(UsdPrim const & usdPrim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787601"></a>

## UsdImagingPointInstancerAdapter::IsChildPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 212 · prototype

```
USDIMAGING_API bool UsdImagingPointInstancerAdapter::IsChildPath(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787602"></a>

## UsdImagingPointInstancerAdapter::GetVisible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 214 · prototype

```
bool UsdImagingPointInstancerAdapter::GetVisible(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787603"></a>

## UsdImagingPointInstancerAdapter::GetPurpose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 219 · prototype

```
USDIMAGING_API TfToken UsdImagingPointInstancerAdapter::GetPurpose(UsdPrim const & usdPrim,SdfPath const & cachePath,TfToken const & instanceInheritablePurpose) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787604"></a>

## UsdImagingPointInstancerAdapter::GetTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 225 · prototype

```
USDIMAGING_API VtValue UsdImagingPointInstancerAdapter::GetTopology(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787605"></a>

## UsdImagingPointInstancerAdapter::GetCullStyle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 230 · prototype

```
USDIMAGING_API HdCullStyle UsdImagingPointInstancerAdapter::GetCullStyle(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787606"></a>

## UsdImagingPointInstancerAdapter::GetExtent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 235 · prototype

```
USDIMAGING_API GfRange3d UsdImagingPointInstancerAdapter::GetExtent(UsdPrim const & usdPrim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787607"></a>

## UsdImagingPointInstancerAdapter::GetDoubleSided

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 240 · prototype

```
USDIMAGING_API bool UsdImagingPointInstancerAdapter::GetDoubleSided(UsdPrim const & usdPrim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787608"></a>

## UsdImagingPointInstancerAdapter::GetMaterialId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 246 · prototype

```
USDIMAGING_API SdfPath UsdImagingPointInstancerAdapter::GetMaterialId(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787609"></a>

## UsdImagingPointInstancerAdapter::GetLightParamValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 251 · prototype

```
USDIMAGING_API VtValue UsdImagingPointInstancerAdapter::GetLightParamValue(const UsdPrim & prim,const SdfPath & cachePath,const TfToken & paramName,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787610"></a>

## UsdImagingPointInstancerAdapter::GetMaterialResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 258 · prototype

```
USDIMAGING_API VtValue UsdImagingPointInstancerAdapter::GetMaterialResource(const UsdPrim & prim,const SdfPath & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787611"></a>

## UsdImagingPointInstancerAdapter::GetExtComputationInputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 265 · prototype

```
USDIMAGING_API HdExtComputationInputDescriptorVector UsdImagingPointInstancerAdapter::GetExtComputationInputs(UsdPrim const & prim,SdfPath const & cachePath,const UsdImagingInstancerContext * instancerContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787612"></a>

## UsdImagingPointInstancerAdapter::GetExtComputationOutputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 272 · prototype

```
USDIMAGING_API HdExtComputationOutputDescriptorVector UsdImagingPointInstancerAdapter::GetExtComputationOutputs(UsdPrim const & prim,SdfPath const & cachePath,const UsdImagingInstancerContext * instancerContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787613"></a>

## UsdImagingPointInstancerAdapter::GetExtComputationPrimvars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 279 · prototype

```
USDIMAGING_API HdExtComputationPrimvarDescriptorVector UsdImagingPointInstancerAdapter::GetExtComputationPrimvars(UsdPrim const & prim,SdfPath const & cachePath,HdInterpolation interpolation,const UsdImagingInstancerContext * instancerContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787614"></a>

## UsdImagingPointInstancerAdapter::GetExtComputationInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 287 · prototype

```
USDIMAGING_API VtValue UsdImagingPointInstancerAdapter::GetExtComputationInput(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & name,UsdTimeCode time,const UsdImagingInstancerContext * instancerContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787615"></a>

## UsdImagingPointInstancerAdapter::GetExtComputationKernel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 296 · prototype

```
USDIMAGING_API std::string UsdImagingPointInstancerAdapter::GetExtComputationKernel(UsdPrim const & prim,SdfPath const & cachePath,const UsdImagingInstancerContext * instancerContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787616"></a>

## UsdImagingPointInstancerAdapter::GetInstanceIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 303 · prototype

```
USDIMAGING_API VtValue UsdImagingPointInstancerAdapter::GetInstanceIndices(UsdPrim const & instancerPrim,SdfPath const & instancerCachePath,SdfPath const & prototypeCachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787617"></a>

## UsdImagingPointInstancerAdapter::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 309 · prototype

```
USDIMAGING_API VtValue UsdImagingPointInstancerAdapter::Get(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & key,UsdTimeCode time,VtIntArray * outIndices) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787618"></a>

## UsdImagingPointInstancerAdapter::GetRelativeInstancerTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 320 · prototype

```
USDIMAGING_API GfMatrix4d UsdImagingPointInstancerAdapter::GetRelativeInstancerTransform(SdfPath const & instancerPath,SdfPath const & protoInstancerPath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787619"></a>

## UsdImagingPointInstancerAdapter::GetScenePrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 330 · prototype

```
USDIMAGING_API SdfPath UsdImagingPointInstancerAdapter::GetScenePrimPath(SdfPath const & cachePath,int instanceIndex,HdInstancerContext * instancerContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787620"></a>

## UsdImagingPointInstancerAdapter::GetScenePrimPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 336 · prototype

```
USDIMAGING_API SdfPathVector UsdImagingPointInstancerAdapter::GetScenePrimPaths(SdfPath const & cachePath,std::vector<int> const & instanceIndices,std::vector<HdInstancerContext> * instancerCtxs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787621"></a>

## UsdImagingPointInstancerAdapter::PopulateSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 342 · prototype

```
USDIMAGING_API bool UsdImagingPointInstancerAdapter::PopulateSelection(HdSelection::HighlightMode const & highlightMode,SdfPath const & cachePath,UsdPrim const & usdPrim,int const hydraInstanceIndex,VtIntArray const & parentInstanceIndices,HdSelectionSharedPtr const & result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787622"></a>

## UsdImagingPointInstancerAdapter::GetVolumeFieldDescriptors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 356 · prototype

```
USDIMAGING_API HdVolumeFieldDescriptorVector UsdImagingPointInstancerAdapter::GetVolumeFieldDescriptors(UsdPrim const & usdPrim,SdfPath const & id,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787623"></a>

## UsdImagingPointInstancerAdapter::ResolveCachePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 375 · prototype

```
USDIMAGING_API SdfPath UsdImagingPointInstancerAdapter::ResolveCachePath(const SdfPath & usdPath,const UsdImagingInstancerContext * ctx=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787624"></a>

## UsdImagingPointInstancerAdapter::_RemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 380 · prototype

```
USDIMAGING_API void UsdImagingPointInstancerAdapter::_RemovePrim(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787625"></a>

## UsdImagingPointInstancerAdapter::_Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 387 · prototype

```
SdfPath UsdImagingPointInstancerAdapter::_Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-787626"></a>

## UsdImagingPointInstancerAdapter::_PopulatePrototype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 391 · prototype

```
void UsdImagingPointInstancerAdapter::_PopulatePrototype(int protoIndex,_InstancerData & instrData,UsdPrim const & protoRootPrim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-787627"></a>

## UsdImagingPointInstancerAdapter::_ProcessPrimRemoval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 399 · prototype

```
void UsdImagingPointInstancerAdapter::_ProcessPrimRemoval(SdfPath const & cachePath,UsdImagingIndexProxy * index,SdfPathVector * instancersToReload)
```

Комментарий исходника

```
Process prim removal and output a set of affected instancer paths is
provided.
```

<a id="sym-787628"></a>

## UsdImagingPointInstancerAdapter::_UnloadInstancer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 404 · prototype

```
void UsdImagingPointInstancerAdapter::_UnloadInstancer(SdfPath const & instancerPath,UsdImagingIndexProxy * index)
```

Комментарий исходника

```
Removes all instancer data, both locally and from the render index.
```

<a id="sym-787629"></a>

## UsdImagingPointInstancerAdapter::_UpdateInstancerVisibility

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 408 · prototype

```
void UsdImagingPointInstancerAdapter::_UpdateInstancerVisibility(SdfPath const & instancerPath,_InstancerData const & instrData,UsdTimeCode time) const
```

Комментарий исходника

```
Updates per-frame instancer visibility.
```

<a id="sym-787630"></a>

## UsdImagingPointInstancerAdapter::_GetInstancerVisible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 414 · prototype

```
bool UsdImagingPointInstancerAdapter::_GetInstancerVisible(SdfPath const & instancerPath,UsdTimeCode time) const
```

Комментарий исходника

```
Returns true if the instancer is visible, taking into account all
parent instancers visibilities.
```

<a id="sym-787631"></a>

## UsdImagingPointInstancerAdapter::_GetProtoPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 418 · prototype

```
_ProtoPrim const & UsdImagingPointInstancerAdapter::_GetProtoPrim(SdfPath const & instancerPath,SdfPath const & cachePath) const
```

Комментарий исходника

```
Gets the associated _ProtoPrim for the given instancer and cache path.
```

<a id="sym-787632"></a>

## UsdImagingPointInstancerAdapter::_GetProtoPrimForChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 426 · prototype

```
bool UsdImagingPointInstancerAdapter::_GetProtoPrimForChild(UsdPrim const & usdPrim,SdfPath const & cachePath,_ProtoPrim const ** proto,UsdImagingInstancerContext * ctx) const
```

Комментарий исходника

```
Gets the associated _ProtoPrim and instancerContext if cachePath is a
child path and returns \c true, otherwise returns \c false.

Note that the returned instancer context may not be as fully featured as
your needs may be.
```

<a id="sym-787633"></a>

## UsdImagingPointInstancerAdapter::_GetProtoUsdPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 433 · prototype

```
const UsdPrim UsdImagingPointInstancerAdapter::_GetProtoUsdPrim(_ProtoPrim const & proto) const
```

Комментарий исходника

```
Gets the UsdPrim to use from the given _ProtoPrim.
```

<a id="sym-787634"></a>

## UsdImagingPointInstancerAdapter::_CorrectTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 438 · prototype

```
GfMatrix4d UsdImagingPointInstancerAdapter::_CorrectTransform(UsdPrim const & instancer,UsdPrim const & proto,SdfPath const & cachePath,SdfPathVector const & protoPathChain,GfMatrix4d const & inTransform,UsdTimeCode time) const
```

Комментарий исходника

```
Takes the transform applies a corrective transform to 1) remove any
transforms above the model root (root proto path) and 2) apply the
instancer transform.
```

<a id="sym-787635"></a>

## UsdImagingPointInstancerAdapter::_ComputeProtoVisibility

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 448 · prototype

```
void UsdImagingPointInstancerAdapter::_ComputeProtoVisibility(UsdPrim const & protoRoot,UsdPrim const & protoGprim,UsdTimeCode time,bool * vis) const
```

Комментарий исходника

```
Similar to CorrectTransform, requires a visibility value exist in the
ValueCache, removes any visibility opinions above the model root (proto
root path) and applies the instancer visibility.
```

<a id="sym-787636"></a>

## UsdImagingPointInstancerAdapter::_ProtoPrim::_ProtoPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 471 · function

```
UsdImagingPointInstancerAdapter::_ProtoPrim::_ProtoPrim()
```

AST · строки 471–471

```
471 Инициализирует — : variabilityBits(0), visible(true)
471 Пустое тело функции.
```

<a id="sym-787637"></a>

## UsdImagingPointInstancerAdapter::_InstancerData::_InstancerData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointInstancerAdapter.h, строка 499 · function

```
UsdImagingPointInstancerAdapter::_InstancerData::_InstancerData()
```

AST · строки 499–499

```
499 Пустое тело функции.
```

<a id="sym-787638"></a>

## UsdImagingPointsAdapter::UsdImagingPointsAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointsAdapter.h, строка 29 · function

```
UsdImagingPointsAdapter::UsdImagingPointsAdapter()
```

AST · строки 29–31

```
30 Инициализирует — : UsdImagingGprimAdapter()
31 Пустое тело функции.
```

<a id="sym-787639"></a>

## UsdImagingPointsAdapter::~UsdImagingPointsAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointsAdapter.h, строка 34 · prototype

```
USDIMAGING_API UsdImagingPointsAdapter::~UsdImagingPointsAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-787640"></a>

## UsdImagingPointsAdapter::GetImagingSubprims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointsAdapter.h, строка 41 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingPointsAdapter::GetImagingSubprims(UsdPrim const & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787641"></a>

## UsdImagingPointsAdapter::GetImagingSubprimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointsAdapter.h, строка 44 · prototype

```
USDIMAGING_API TfToken UsdImagingPointsAdapter::GetImagingSubprimType(UsdPrim const & prim,TfToken const & subprim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787642"></a>

## UsdImagingPointsAdapter::GetImagingSubprimData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointsAdapter.h, строка 49 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingPointsAdapter::GetImagingSubprimData(UsdPrim const & prim,TfToken const & subprim,const UsdImagingDataSourceStageGlobals & stageGlobals)
```

Реализация для этой записи пока не установлена.

<a id="sym-787643"></a>

## UsdImagingPointsAdapter::InvalidateImagingSubprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointsAdapter.h, строка 55 · prototype

```
USDIMAGING_API HdDataSourceLocatorSet UsdImagingPointsAdapter::InvalidateImagingSubprim(UsdPrim const & prim,TfToken const & subprim,TfTokenVector const & properties,UsdImagingPropertyInvalidationType invalidationType)
```

Реализация для этой записи пока не установлена.

<a id="sym-787644"></a>

## UsdImagingPointsAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointsAdapter.h, строка 66 · prototype

```
USDIMAGING_API SdfPath UsdImagingPointsAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-787645"></a>

## UsdImagingPointsAdapter::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointsAdapter.h, строка 72 · prototype

```
USDIMAGING_API bool UsdImagingPointsAdapter::IsSupported(UsdImagingIndexProxy const * index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787646"></a>

## UsdImagingPointsAdapter::TrackVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointsAdapter.h, строка 80 · prototype

```
USDIMAGING_API void UsdImagingPointsAdapter::TrackVariability(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits * timeVaryingBits,UsdImagingInstancerContext const * instancerContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787647"></a>

## UsdImagingPointsAdapter::UpdateForTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointsAdapter.h, строка 89 · prototype

```
USDIMAGING_API void UsdImagingPointsAdapter::UpdateForTime(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time,HdDirtyBits requestedBits,UsdImagingInstancerContext const * instancerContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787648"></a>

## UsdImagingPointsAdapter::ProcessPropertyChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointsAdapter.h, строка 102 · prototype

```
USDIMAGING_API HdDirtyBits UsdImagingPointsAdapter::ProcessPropertyChange(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & propertyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-787649"></a>

## UsdImagingPointsAdapter::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointsAdapter.h, строка 111 · prototype

```
USDIMAGING_API VtValue UsdImagingPointsAdapter::Get(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & key,UsdTimeCode time,VtIntArray * outIndices) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787650"></a>

## UsdImagingPointsAdapter::_IsBuiltinPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/pointsAdapter.h, строка 119 · prototype

```
USDIMAGING_API bool UsdImagingPointsAdapter::_IsBuiltinPrimvar(TfToken const & primvarName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787651"></a>

## UsdImagingPortalLightAdapter::UsdImagingPortalLightAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/portalLightAdapter.h, строка 29 · function

```
UsdImagingPortalLightAdapter::UsdImagingPortalLightAdapter()
```

AST · строки 29–31

```
30 Инициализирует — : UsdImagingLightAdapter()
31 Пустое тело функции.
```

<a id="sym-787652"></a>

## UsdImagingPortalLightAdapter::~UsdImagingPortalLightAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/portalLightAdapter.h, строка 34 · prototype

```
USDIMAGING_API UsdImagingPortalLightAdapter::~UsdImagingPortalLightAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-787653"></a>

## UsdImagingPortalLightAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/portalLightAdapter.h, строка 37 · prototype

```
USDIMAGING_API SdfPath UsdImagingPortalLightAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-787654"></a>

## UsdImagingPortalLightAdapter::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/portalLightAdapter.h, строка 42 · prototype

```
USDIMAGING_API bool UsdImagingPortalLightAdapter::IsSupported(UsdImagingIndexProxy const * index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787655"></a>

## UsdImagingPortalLightAdapter::GetImagingSubprims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/portalLightAdapter.h, строка 49 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingPortalLightAdapter::GetImagingSubprims(UsdPrim const & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787656"></a>

## UsdImagingPortalLightAdapter::GetImagingSubprimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/portalLightAdapter.h, строка 52 · prototype

```
USDIMAGING_API TfToken UsdImagingPortalLightAdapter::GetImagingSubprimType(UsdPrim const & prim,TfToken const & subprim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787657"></a>

## UsdImagingPortalLightAdapter::_RemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/portalLightAdapter.h, строка 56 · prototype

```
void UsdImagingPortalLightAdapter::_RemovePrim(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787658"></a>

## UsdImagingPrimAdapter::~UsdImagingPrimAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 57 · prototype

```
USDIMAGING_API UsdImagingPrimAdapter::~UsdImagingPrimAdapter()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-787659"></a>

## UsdImagingPrimAdapter::GetImagingSubprims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 64 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingPrimAdapter::GetImagingSubprims(UsdPrim const & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787660"></a>

## UsdImagingPrimAdapter::GetImagingSubprimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 67 · prototype

```
USDIMAGING_API TfToken UsdImagingPrimAdapter::GetImagingSubprimType(UsdPrim const & prim,TfToken const & subprim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787661"></a>

## UsdImagingPrimAdapter::GetImagingSubprimData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 71 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingPrimAdapter::GetImagingSubprimData(UsdPrim const & prim,TfToken const & subprim,const UsdImagingDataSourceStageGlobals & stageGlobals)
```

Реализация для этой записи пока не установлена.

<a id="sym-787662"></a>

## UsdImagingPrimAdapter::InvalidateImagingSubprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 77 · prototype

```
USDIMAGING_API HdDataSourceLocatorSet UsdImagingPrimAdapter::InvalidateImagingSubprim(UsdPrim const & prim,TfToken const & subprim,TfTokenVector const & properties,UsdImagingPropertyInvalidationType invalidationType)
```

Реализация для этой записи пока не установлена.

<a id="sym-787663"></a>

## UsdImagingPrimAdapter::GetPopulationMode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 113 · prototype

```
USDIMAGING_API PopulationMode UsdImagingPrimAdapter::GetPopulationMode()
```

Реализация для этой записи пока не установлена.

<a id="sym-787664"></a>

## UsdImagingPrimAdapter::InvalidateImagingSubprimFromDescendent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 120 · prototype

```
USDIMAGING_API HdDataSourceLocatorSet UsdImagingPrimAdapter::InvalidateImagingSubprimFromDescendent(UsdPrim const & prim,UsdPrim const & descendentPrim,TfToken const & subprim,TfTokenVector const & properties,UsdImagingPropertyInvalidationType invalidationType)
```

Реализация для этой записи пока не установлена.

<a id="sym-787665"></a>

## UsdImagingPrimAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 134 · prototype

```
SdfPath UsdImagingPrimAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=nullptr)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-787666"></a>

## UsdImagingPrimAdapter::ShouldCullSubtree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 142 · prototype

```
USDIMAGING_API bool UsdImagingPrimAdapter::ShouldCullSubtree(UsdPrim const & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787667"></a>

## UsdImagingPrimAdapter::ShouldCullChildren

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 148 · prototype

```
USDIMAGING_API bool UsdImagingPrimAdapter::ShouldCullChildren() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787668"></a>

## UsdImagingPrimAdapter::ShouldIgnoreNativeInstanceSubtrees

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 153 · prototype

```
USDIMAGING_API bool UsdImagingPrimAdapter::ShouldIgnoreNativeInstanceSubtrees() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787669"></a>

## UsdImagingPrimAdapter::IsInstancerAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 159 · prototype

```
USDIMAGING_API bool UsdImagingPrimAdapter::IsInstancerAdapter() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787670"></a>

## UsdImagingPrimAdapter::CanPopulateUsdInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 190 · prototype

```
USDIMAGING_API bool UsdImagingPrimAdapter::CanPopulateUsdInstance() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787671"></a>

## UsdImagingPrimAdapter::TrackVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 201 · prototype

```
void UsdImagingPrimAdapter::TrackVariability(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits * timeVaryingBits,UsdImagingInstancerContext const * instancerContext=nullptr) const
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-787672"></a>

## UsdImagingPrimAdapter::UpdateForTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 211 · prototype

```
void UsdImagingPrimAdapter::UpdateForTime(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time,HdDirtyBits requestedBits,UsdImagingInstancerContext const * instancerContext=nullptr) const
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-787673"></a>

## UsdImagingPrimAdapter::ProcessPrimChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 233 · prototype

```
USDIMAGING_API HdDirtyBits UsdImagingPrimAdapter::ProcessPrimChange(UsdPrim const & prim,SdfPath const & cachePath,TfTokenVector const & changedFields)
```

Реализация для этой записи пока не установлена.

<a id="sym-787674"></a>

## UsdImagingPrimAdapter::ProcessPropertyChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 239 · prototype

```
HdDirtyBits UsdImagingPrimAdapter::ProcessPropertyChange(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & propertyName)
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-787675"></a>

## UsdImagingPrimAdapter::ProcessPrimResync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 247 · prototype

```
USDIMAGING_API void UsdImagingPrimAdapter::ProcessPrimResync(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787676"></a>

## UsdImagingPrimAdapter::ProcessPrimRemoval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 253 · prototype

```
USDIMAGING_API void UsdImagingPrimAdapter::ProcessPrimRemoval(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787677"></a>

## UsdImagingPrimAdapter::MarkDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 257 · prototype

```
void UsdImagingPrimAdapter::MarkDirty(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits dirty,UsdImagingIndexProxy * index)
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-787678"></a>

## UsdImagingPrimAdapter::MarkRefineLevelDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 263 · prototype

```
USDIMAGING_API void UsdImagingPrimAdapter::MarkRefineLevelDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787679"></a>

## UsdImagingPrimAdapter::MarkReprDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 268 · prototype

```
USDIMAGING_API void UsdImagingPrimAdapter::MarkReprDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787680"></a>

## UsdImagingPrimAdapter::MarkCullStyleDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 273 · prototype

```
USDIMAGING_API void UsdImagingPrimAdapter::MarkCullStyleDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787681"></a>

## UsdImagingPrimAdapter::MarkRenderTagDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 278 · prototype

```
USDIMAGING_API void UsdImagingPrimAdapter::MarkRenderTagDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787682"></a>

## UsdImagingPrimAdapter::MarkTransformDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 283 · prototype

```
USDIMAGING_API void UsdImagingPrimAdapter::MarkTransformDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787683"></a>

## UsdImagingPrimAdapter::MarkVisibilityDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 288 · prototype

```
USDIMAGING_API void UsdImagingPrimAdapter::MarkVisibilityDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787684"></a>

## UsdImagingPrimAdapter::MarkMaterialDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 293 · prototype

```
USDIMAGING_API void UsdImagingPrimAdapter::MarkMaterialDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787685"></a>

## UsdImagingPrimAdapter::MarkLightParamsDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 298 · prototype

```
USDIMAGING_API void UsdImagingPrimAdapter::MarkLightParamsDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787686"></a>

## UsdImagingPrimAdapter::MarkWindowPolicyDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 303 · prototype

```
USDIMAGING_API void UsdImagingPrimAdapter::MarkWindowPolicyDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787687"></a>

## UsdImagingPrimAdapter::MarkCollectionsDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 308 · prototype

```
USDIMAGING_API void UsdImagingPrimAdapter::MarkCollectionsDirty(UsdPrim const & prim,SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787688"></a>

## UsdImagingPrimAdapter::InvokeComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 316 · prototype

```
USDIMAGING_API void UsdImagingPrimAdapter::InvokeComputation(SdfPath const & cachePath,HdExtComputationContext * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-787689"></a>

## UsdImagingPrimAdapter::GetInstanceCategories

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 326 · prototype

```
USDIMAGING_API std::vector<VtArray<TfToken>> UsdImagingPrimAdapter::GetInstanceCategories(UsdPrim const & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787690"></a>

## UsdImagingPrimAdapter::GetInstancerTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 331 · prototype

```
USDIMAGING_API GfMatrix4d UsdImagingPrimAdapter::GetInstancerTransform(UsdPrim const & instancerPrim,SdfPath const & instancerPath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787691"></a>

## UsdImagingPrimAdapter::SampleInstancerTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 339 · prototype

```
USDIMAGING_API size_t UsdImagingPrimAdapter::SampleInstancerTransform(UsdPrim const & instancerPrim,SdfPath const & instancerPath,UsdTimeCode time,size_t maxNumSamples,float * sampleTimes,GfMatrix4d * sampleValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-787692"></a>

## UsdImagingPrimAdapter::GetInstancerId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 349 · prototype

```
USDIMAGING_API SdfPath UsdImagingPrimAdapter::GetInstancerId(UsdPrim const & usdPrim,SdfPath const & cachePath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787693"></a>

## UsdImagingPrimAdapter::GetInstancerPrototypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 355 · prototype

```
USDIMAGING_API SdfPathVector UsdImagingPrimAdapter::GetInstancerPrototypes(UsdPrim const & usdPrim,SdfPath const & cachePath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787694"></a>

## UsdImagingPrimAdapter::SamplePrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 366 · prototype

```
USDIMAGING_API size_t UsdImagingPrimAdapter::SamplePrimvar(UsdPrim const & usdPrim,SdfPath const & cachePath,TfToken const & key,UsdTimeCode time,size_t maxNumSamples,float * sampleTimes,VtValue * sampleValues,VtIntArray * sampleIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-787695"></a>

## UsdImagingPrimAdapter::GetSubdivTags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 377 · prototype

```
USDIMAGING_API PxOsdSubdivTags UsdImagingPrimAdapter::GetSubdivTags(UsdPrim const & usdPrim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787696"></a>

## UsdImagingPrimAdapter::GetRelativeInstancerTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 392 · prototype

```
USDIMAGING_API GfMatrix4d UsdImagingPrimAdapter::GetRelativeInstancerTransform(SdfPath const & instancerPath,SdfPath const & protoInstancerPath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787697"></a>

## UsdImagingPrimAdapter::GetScenePrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 403 · prototype

```
USDIMAGING_API SdfPath UsdImagingPrimAdapter::GetScenePrimPath(SdfPath const & cachePath,int instanceIndex,HdInstancerContext * instancerCtx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787698"></a>

## UsdImagingPrimAdapter::GetScenePrimPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 408 · prototype

```
USDIMAGING_API SdfPathVector UsdImagingPrimAdapter::GetScenePrimPaths(SdfPath const & cachePath,std::vector<int> const & instanceIndices,std::vector<HdInstancerContext> * instancerCtxs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787699"></a>

## UsdImagingPrimAdapter::PopulateSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 438 · prototype

```
USDIMAGING_API bool UsdImagingPrimAdapter::PopulateSelection(HdSelection::HighlightMode const & highlightMode,SdfPath const & cachePath,UsdPrim const & usdPrim,int const hydraInstanceIndex,VtIntArray const & parentInstanceIndices,HdSelectionSharedPtr const & result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787700"></a>

## UsdImagingPrimAdapter::GetVolumeFieldDescriptors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 452 · prototype

```
USDIMAGING_API HdVolumeFieldDescriptorVector UsdImagingPrimAdapter::GetVolumeFieldDescriptors(UsdPrim const & usdPrim,SdfPath const & id,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787701"></a>

## UsdImagingPrimAdapter::GetLightParamValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 461 · prototype

```
USDIMAGING_API VtValue UsdImagingPrimAdapter::GetLightParamValue(const UsdPrim & prim,const SdfPath & cachePath,const TfToken & paramName,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787702"></a>

## UsdImagingPrimAdapter::GetRootTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 473 · prototype

```
USDIMAGING_API GfMatrix4d UsdImagingPrimAdapter::GetRootTransform() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787703"></a>

## UsdImagingPrimAdapter::SetDelegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 477 · prototype

```
USDIMAGING_API void UsdImagingPrimAdapter::SetDelegate(UsdImagingDelegate * delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-787704"></a>

## UsdImagingPrimAdapter::IsChildPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 480 · prototype

```
USDIMAGING_API bool UsdImagingPrimAdapter::IsChildPath(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787705"></a>

## UsdImagingPrimAdapter::GetVisible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 486 · prototype

```
USDIMAGING_API bool UsdImagingPrimAdapter::GetVisible(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787706"></a>

## UsdImagingPrimAdapter::GetPurpose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 496 · prototype

```
USDIMAGING_API TfToken UsdImagingPrimAdapter::GetPurpose(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & instanceInheritablePurpose) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787707"></a>

## UsdImagingPrimAdapter::GetInheritablePurpose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 506 · prototype

```
USDIMAGING_API TfToken UsdImagingPrimAdapter::GetInheritablePurpose(UsdPrim const & prim) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787708"></a>

## UsdImagingPrimAdapter::GetTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 512 · prototype

```
USDIMAGING_API GfMatrix4d UsdImagingPrimAdapter::GetTransform(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time,bool ignoreRootTransform=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787709"></a>

## UsdImagingPrimAdapter::SampleTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 519 · prototype

```
USDIMAGING_API size_t UsdImagingPrimAdapter::SampleTransform(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time,size_t maxNumSamples,float * sampleTimes,GfMatrix4d * sampleValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-787710"></a>

## UsdImagingPrimAdapter::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 531 · prototype

```
USDIMAGING_API VtValue UsdImagingPrimAdapter::Get(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & key,UsdTimeCode time,VtIntArray * outIndices) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787711"></a>

## UsdImagingPrimAdapter::GetCullStyle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 539 · prototype

```
USDIMAGING_API HdCullStyle UsdImagingPrimAdapter::GetCullStyle(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787712"></a>

## UsdImagingPrimAdapter::GetMaterialUsdPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 546 · prototype

```
USDIMAGING_API SdfPath UsdImagingPrimAdapter::GetMaterialUsdPath(UsdPrim const & prim) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787713"></a>

## UsdImagingPrimAdapter::GetModelDrawMode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 551 · prototype

```
USDIMAGING_API TfToken UsdImagingPrimAdapter::GetModelDrawMode(UsdPrim const & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787714"></a>

## UsdImagingPrimAdapter::GetFullModelDrawMode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 556 · prototype

```
USDIMAGING_API HdModelDrawMode UsdImagingPrimAdapter::GetFullModelDrawMode(UsdPrim const & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787715"></a>

## UsdImagingPrimAdapter::GetPerPrototypeIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 564 · prototype

```
USDIMAGING_API VtArray<VtIntArray> UsdImagingPrimAdapter::GetPerPrototypeIndices(UsdPrim const & prim,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787716"></a>

## UsdImagingPrimAdapter::GetTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 572 · prototype

```
USDIMAGING_API VtValue UsdImagingPrimAdapter::GetTopology(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787717"></a>

## UsdImagingPrimAdapter::GetExtent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 579 · prototype

```
USDIMAGING_API GfRange3d UsdImagingPrimAdapter::GetExtent(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787718"></a>

## UsdImagingPrimAdapter::GetDoubleSided

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 585 · prototype

```
USDIMAGING_API bool UsdImagingPrimAdapter::GetDoubleSided(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787719"></a>

## UsdImagingPrimAdapter::GetMaterialId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 590 · prototype

```
USDIMAGING_API SdfPath UsdImagingPrimAdapter::GetMaterialId(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787720"></a>

## UsdImagingPrimAdapter::GetMaterialResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 595 · prototype

```
USDIMAGING_API VtValue UsdImagingPrimAdapter::GetMaterialResource(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787721"></a>

## UsdImagingPrimAdapter::GetExtComputationSceneInputNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 603 · prototype

```
USDIMAGING_API const TfTokenVector & UsdImagingPrimAdapter::GetExtComputationSceneInputNames(SdfPath const & cachePath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787722"></a>

## UsdImagingPrimAdapter::GetExtComputationInputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 608 · prototype

```
USDIMAGING_API HdExtComputationInputDescriptorVector UsdImagingPrimAdapter::GetExtComputationInputs(UsdPrim const & prim,SdfPath const & cachePath,const UsdImagingInstancerContext * instancerContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787723"></a>

## UsdImagingPrimAdapter::GetExtComputationOutputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 615 · prototype

```
USDIMAGING_API HdExtComputationOutputDescriptorVector UsdImagingPrimAdapter::GetExtComputationOutputs(UsdPrim const & prim,SdfPath const & cachePath,const UsdImagingInstancerContext * instancerContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787724"></a>

## UsdImagingPrimAdapter::GetExtComputationPrimvars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 622 · prototype

```
USDIMAGING_API HdExtComputationPrimvarDescriptorVector UsdImagingPrimAdapter::GetExtComputationPrimvars(UsdPrim const & prim,SdfPath const & cachePath,HdInterpolation interpolation,const UsdImagingInstancerContext * instancerContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787725"></a>

## UsdImagingPrimAdapter::GetExtComputationInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 630 · prototype

```
USDIMAGING_API VtValue UsdImagingPrimAdapter::GetExtComputationInput(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & name,UsdTimeCode time,const UsdImagingInstancerContext * instancerContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787726"></a>

## UsdImagingPrimAdapter::SampleExtComputationInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 639 · prototype

```
USDIMAGING_API size_t UsdImagingPrimAdapter::SampleExtComputationInput(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & name,UsdTimeCode time,const UsdImagingInstancerContext * instancerContext,size_t maxSampleCount,float * sampleTimes,VtValue * sampleValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-787727"></a>

## UsdImagingPrimAdapter::GetExtComputationKernel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 651 · prototype

```
USDIMAGING_API std::string UsdImagingPrimAdapter::GetExtComputationKernel(UsdPrim const & prim,SdfPath const & cachePath,const UsdImagingInstancerContext * instancerContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787728"></a>

## UsdImagingPrimAdapter::GetInstanceIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 658 · prototype

```
USDIMAGING_API VtValue UsdImagingPrimAdapter::GetInstanceIndices(UsdPrim const & instancerPrim,SdfPath const & instancerCachePath,SdfPath const & prototypeCachePath,UsdTimeCode time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787729"></a>

## UsdImagingPrimAdapter::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 668 · function

```
bool UsdImagingPrimAdapter::IsSupported(UsdImagingIndexProxy const * index) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 668–671

```
670 Возвращает true
```

<a id="sym-787730"></a>

## UsdImagingPrimAdapter::LookupLightParamAttribute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 679 · prototype

```
USDIMAGING_API UsdAttribute UsdImagingPrimAdapter::LookupLightParamAttribute(UsdPrim const & prim,TfToken const & paramName)
```

Реализация для этой записи пока не установлена.

<a id="sym-787731"></a>

## UsdImagingPrimAdapter::ResolveCachePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 694 · prototype

```
USDIMAGING_API SdfPath UsdImagingPrimAdapter::ResolveCachePath(const SdfPath & usdPath,const UsdImagingInstancerContext * instancerContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787732"></a>

## UsdImagingPrimAdapter::_Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 701 · function

```
T UsdImagingPrimAdapter::_Get(UsdPrim const & prim,TfToken const & attrToken,UsdTimeCode time) const
```

AST · строки 701–706

```
703 Объявляет — T value;
704 Вызывает prim.GetAttribute(attrToken).Get<T>(&value, time)
705 Возвращает value
```

<a id="sym-787733"></a>

## UsdImagingPrimAdapter::_GetPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 709 · function

```
void UsdImagingPrimAdapter::_GetPtr(UsdPrim const & prim,TfToken const & key,UsdTimeCode time,T * out) const
```

AST · строки 709–712

```
711 Вызывает prim.GetAttribute(key).Get<T>(out, time)
```

<a id="sym-787734"></a>

## UsdImagingPrimAdapter::_GetPrimvarDescCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 715 · prototype

```
USDIMAGING_API UsdImagingPrimvarDescCache * UsdImagingPrimAdapter::_GetPrimvarDescCache() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787735"></a>

## UsdImagingPrimAdapter::_GetNonlinearSampleCountCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 719 · prototype

```
USDIMAGING_API UsdImaging_NonlinearSampleCountCache * UsdImagingPrimAdapter::_GetNonlinearSampleCountCache() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787736"></a>

## UsdImagingPrimAdapter::_GetBlurScaleCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 723 · prototype

```
USDIMAGING_API UsdImaging_BlurScaleCache * UsdImagingPrimAdapter::_GetBlurScaleCache() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787737"></a>

## UsdImagingPrimAdapter::_GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 726 · prototype

```
USDIMAGING_API UsdPrim UsdImagingPrimAdapter::_GetPrim(SdfPath const & usdPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787738"></a>

## UsdImagingPrimAdapter::_GetPrimAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 734 · prototype

```
USDIMAGING_API const UsdImagingPrimAdapterSharedPtr & UsdImagingPrimAdapter::_GetPrimAdapter(UsdPrim const & prim,bool ignoreInstancing=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787739"></a>

## UsdImagingPrimAdapter::_GetAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 738 · prototype

```
USDIMAGING_API const UsdImagingPrimAdapterSharedPtr & UsdImagingPrimAdapter::_GetAdapter(TfToken const & adapterKey) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787740"></a>

## UsdImagingPrimAdapter::_GetPrimPathFromInstancerChain

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 747 · prototype

```
USDIMAGING_API SdfPath UsdImagingPrimAdapter::_GetPrimPathFromInstancerChain(SdfPathVector const & instancerChain) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787741"></a>

## UsdImagingPrimAdapter::_GetTimeWithOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 751 · prototype

```
USDIMAGING_API UsdTimeCode UsdImagingPrimAdapter::_GetTimeWithOffset(float offset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787742"></a>

## UsdImagingPrimAdapter::_ConvertCachePathToIndexPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 755 · prototype

```
USDIMAGING_API SdfPath UsdImagingPrimAdapter::_ConvertCachePathToIndexPath(SdfPath const & cachePath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787743"></a>

## UsdImagingPrimAdapter::_ConvertIndexPathToCachePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 759 · prototype

```
USDIMAGING_API SdfPath UsdImagingPrimAdapter::_ConvertIndexPathToCachePath(SdfPath const & indexPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787744"></a>

## UsdImagingPrimAdapter::_GetMaterialBindingPurpose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 763 · prototype

```
USDIMAGING_API TfToken UsdImagingPrimAdapter::_GetMaterialBindingPurpose() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787745"></a>

## UsdImagingPrimAdapter::_GetMaterialRenderContexts

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 767 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingPrimAdapter::_GetMaterialRenderContexts() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787746"></a>

## UsdImagingPrimAdapter::_GetRenderSettingsNamespaces

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 772 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingPrimAdapter::_GetRenderSettingsNamespaces() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787747"></a>

## UsdImagingPrimAdapter::_GetSceneMaterialsEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 776 · prototype

```
USDIMAGING_API bool UsdImagingPrimAdapter::_GetSceneMaterialsEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787748"></a>

## UsdImagingPrimAdapter::_GetSceneLightsEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 780 · prototype

```
USDIMAGING_API bool UsdImagingPrimAdapter::_GetSceneLightsEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787749"></a>

## UsdImagingPrimAdapter::_IsPrimvarFilteringNeeded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 785 · prototype

```
USDIMAGING_API bool UsdImagingPrimAdapter::_IsPrimvarFilteringNeeded() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787750"></a>

## UsdImagingPrimAdapter::_GetShaderSourceTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 789 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingPrimAdapter::_GetShaderSourceTypes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787751"></a>

## UsdImagingPrimAdapter::_IsInInvisedPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 794 · prototype

```
USDIMAGING_API bool UsdImagingPrimAdapter::_IsInInvisedPaths(SdfPath const & usdPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787752"></a>

## UsdImagingPrimAdapter::_IsVarying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 806 · prototype

```
USDIMAGING_API bool UsdImagingPrimAdapter::_IsVarying(UsdPrim prim,TfToken const & attrName,HdDirtyBits dirtyFlag,TfToken const & perfToken,HdDirtyBits * dirtyFlags,bool isInherited,bool * exists=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787753"></a>

## UsdImagingPrimAdapter::_IsTransformVarying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 818 · prototype

```
USDIMAGING_API bool UsdImagingPrimAdapter::_IsTransformVarying(UsdPrim prim,HdDirtyBits dirtyFlag,TfToken const & perfToken,HdDirtyBits * dirtyFlags) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787754"></a>

## UsdImagingPrimAdapter::_MergePrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 826 · prototype

```
USDIMAGING_API void UsdImagingPrimAdapter::_MergePrimvar(HdPrimvarDescriptorVector * vec,TfToken const & name,HdInterpolation interp,TfToken const & role=TfToken (),bool indexed=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787755"></a>

## UsdImagingPrimAdapter::_RemovePrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 835 · prototype

```
USDIMAGING_API void UsdImagingPrimAdapter::_RemovePrimvar(HdPrimvarDescriptorVector * vec,TfToken const & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787756"></a>

## UsdImagingPrimAdapter::_ComputeAndMergePrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 844 · prototype

```
USDIMAGING_API void UsdImagingPrimAdapter::_ComputeAndMergePrimvar(UsdPrim const & prim,UsdGeomPrimvar const & primvar,UsdTimeCode time,HdPrimvarDescriptorVector * primvarDescs,HdInterpolation * interpOverride=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787757"></a>

## UsdImagingPrimAdapter::_HasPrimvarsPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 853 · prototype

```
USDIMAGING_API bool UsdImagingPrimAdapter::_HasPrimvarsPrefix(TfToken const & propertyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-787758"></a>

## UsdImagingPrimAdapter::_ProcessNonPrefixedPrimvarPropertyChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 865 · prototype

```
USDIMAGING_API HdDirtyBits UsdImagingPrimAdapter::_ProcessNonPrefixedPrimvarPropertyChange(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & propertyName,TfToken const & primvarName,HdInterpolation const & primvarInterp,HdDirtyBits valueChangeDirtyBit=HdChangeTracker::DirtyPrimvar) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787759"></a>

## UsdImagingPrimAdapter::_ProcessPrefixedPrimvarPropertyChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 876 · prototype

```
USDIMAGING_API HdDirtyBits UsdImagingPrimAdapter::_ProcessPrefixedPrimvarPropertyChange(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & propertyName,HdDirtyBits valueChangeDirtyBit=HdChangeTracker::DirtyPrimvar,bool inherited=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787760"></a>

## UsdImagingPrimAdapter::_RemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 883 · prototype

```
void UsdImagingPrimAdapter::_RemovePrim(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Явное объявление · строки 883–883

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-787761"></a>

## UsdImagingPrimAdapter::_ResyncDependents

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 890 · prototype

```
USDIMAGING_API void UsdImagingPrimAdapter::_ResyncDependents(SdfPath const & usdPath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787762"></a>

## UsdImagingPrimAdapter::_GetCollectionCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 894 · prototype

```
USDIMAGING_API UsdImaging_CollectionCache & UsdImagingPrimAdapter::_GetCollectionCache() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787763"></a>

## UsdImagingPrimAdapter::_GetStage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 897 · prototype

```
USDIMAGING_API UsdStageRefPtr UsdImagingPrimAdapter::_GetStage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787764"></a>

## UsdImagingPrimAdapter::_GetCoordSysBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 901 · prototype

```
USDIMAGING_API UsdImaging_CoordSysBindingStrategy::value_type UsdImagingPrimAdapter::_GetCoordSysBindings(UsdPrim const & prim) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787765"></a>

## UsdImagingPrimAdapter::_GetInheritedPrimvars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 905 · prototype

```
USDIMAGING_API UsdImaging_InheritedPrimvarStrategy::value_type UsdImagingPrimAdapter::_GetInheritedPrimvars(UsdPrim const & prim) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787766"></a>

## UsdImagingPrimAdapter::_GetInheritedPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 909 · prototype

```
USDIMAGING_API UsdGeomPrimvar UsdImagingPrimAdapter::_GetInheritedPrimvar(UsdPrim const & prim,TfToken const & primvarName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787767"></a>

## UsdImagingPrimAdapter::_GetCurrentTimeSamplingInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 913 · prototype

```
USDIMAGING_API GfInterval UsdImagingPrimAdapter::_GetCurrentTimeSamplingInterval()
```

Реализация для этой записи пока не установлена.

<a id="sym-787768"></a>

## UsdImagingPrimAdapter::_GetDisplayPredicate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 916 · prototype

```
USDIMAGING_API Usd_PrimFlagsConjunction UsdImagingPrimAdapter::_GetDisplayPredicate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787769"></a>

## UsdImagingPrimAdapter::_GetDisplayPredicateForPrototypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 919 · prototype

```
USDIMAGING_API Usd_PrimFlagsConjunction UsdImagingPrimAdapter::_GetDisplayPredicateForPrototypes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787770"></a>

## UsdImagingPrimAdapter::_DoesDelegateSupportCoordSys

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 922 · prototype

```
USDIMAGING_API bool UsdImagingPrimAdapter::_DoesDelegateSupportCoordSys() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787771"></a>

## UsdImagingPrimAdapterFactoryBase::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 930 · prototype

```
UsdImagingPrimAdapterSharedPtr UsdImagingPrimAdapterFactoryBase::New() const
```

Явное объявление · строки 930–930

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-787772"></a>

## UsdImagingPrimAdapterFactory::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primAdapter.h, строка 936 · function

```
UsdImagingPrimAdapterSharedPtr UsdImagingPrimAdapterFactory::New() const
```

AST · строки 936–939

```
938 Возвращает std::make_shared<T>()
```

<a id="sym-787773"></a>

## UsdImagingPrimvarDescCache::UsdImagingPrimvarDescCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primvarDescCache.h, строка 33 · prototype

```
UsdImagingPrimvarDescCache::UsdImagingPrimvarDescCache(const UsdImagingPrimvarDescCache &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-787774"></a>

## UsdImagingPrimvarDescCache::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primvarDescCache.h, строка 34 · prototype

```
UsdImagingPrimvarDescCache & UsdImagingPrimvarDescCache::operator =(const UsdImagingPrimvarDescCache &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-787775"></a>

## UsdImagingPrimvarDescCache::Key::Key

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primvarDescCache.h, строка 44 · function

```
UsdImagingPrimvarDescCache::Key::Key(SdfPath const & path,TfToken const & attr)
```

AST · строки 44–47

```
45 Инициализирует — : _path(path) , _attribute(attr)
47 Пустое тело функции.
```

<a id="sym-787776"></a>

## UsdImagingPrimvarDescCache::Key::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primvarDescCache.h, строка 49 · function

```
bool UsdImagingPrimvarDescCache::Key::operator ==(Key const & rhs) const
```

AST · строки 49–51

```
50 Возвращает _path == rhs._path && _attribute == rhs._attribute
```

<a id="sym-787777"></a>

## UsdImagingPrimvarDescCache::Key::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primvarDescCache.h, строка 52 · function

```
bool UsdImagingPrimvarDescCache::Key::operator !=(Key const & rhs) const
```

AST · строки 52–54

```
53 Возвращает !(*this == rhs)
```

<a id="sym-787778"></a>

## UsdImagingPrimvarDescCache::Key::Hash::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primvarDescCache.h, строка 57 · function

```
size_t UsdImagingPrimvarDescCache::Key::Hash::operator ()(Key const & key) const
```

AST · строки 57–60

```
58 Возвращает TfHash::Combine(key._path.GetHash(), key._attribute.Hash())
```

<a id="sym-787779"></a>

## UsdImagingPrimvarDescCache::Key::Primvars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primvarDescCache.h, строка 64 · function

```
Key UsdImagingPrimvarDescCache::Key::Primvars(SdfPath const & path)
```

AST · строки 64–67

```
65 Объявляет — static TfToken attr("primvars");
66 Возвращает Key(path, attr)
```

<a id="sym-787780"></a>

## UsdImagingPrimvarDescCache::UsdImagingPrimvarDescCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primvarDescCache.h, строка 70 · function

```
UsdImagingPrimvarDescCache::UsdImagingPrimvarDescCache()
```

AST · строки 70–72

```
71 Инициализирует — : _locked(false)
72 Пустое тело функции.
```

<a id="sym-787781"></a>

## UsdImagingPrimvarDescCache::_Find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primvarDescCache.h, строка 90 · function

```
bool UsdImagingPrimvarDescCache::_Find(Key const & key,T * value) const
```

AST · строки 90–102

```
91 Операция — typedef _TypedCache<T> Cache_t;
93 Объявляет — Cache_t *cache = nullptr;
95 Вызывает _GetCache(&cache)
96 Объявляет — typename Cache_t::_MapConstIt it = cache->_map.find(key);
97 Если (it == cache->_map.end())
98   Возвращает false
100 Записывает в *value значение it->second
101 Возвращает true
```

<a id="sym-787782"></a>

## UsdImagingPrimvarDescCache::_Erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primvarDescCache.h, строка 107 · function

```
void UsdImagingPrimvarDescCache::_Erase(Key const & key)
```

AST · строки 107–117

```
108 Если (!TF_VERIFY(!_locked))
109   Завершает вызов без значения
112 Операция — typedef _TypedCache<T> Cache_t;
114 Объявляет — Cache_t *cache = nullptr;
115 Вызывает _GetCache(&cache)
116 Вызывает cache->_map.unsafe_erase(key)
```

<a id="sym-787783"></a>

## UsdImagingPrimvarDescCache::_Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primvarDescCache.h, строка 123 · function

```
T & UsdImagingPrimvarDescCache::_Get(Key const & key) const
```

Границы Ctags · строки 123–134

```
124 Операция — typedef _TypedCache<T> Cache_t;
126 Объявляет — Cache_t *cache = nullptr;
127 Вызывает _GetCache(&cache)
130 Объявляет — std::pair<typename Cache_t::_MapIt, bool> res = cache->_map.insert(std::make_pair(key, T()));
133 Возвращает res.first->second
```

<a id="sym-787784"></a>

## UsdImagingPrimvarDescCache::EnableMutation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primvarDescCache.h, строка 138 · function

```
void UsdImagingPrimvarDescCache::EnableMutation()
```

Выполняет присваивание _locked из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–138

```
138 Записывает в _locked значение false
```

<a id="sym-787785"></a>

## UsdImagingPrimvarDescCache::DisableMutation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primvarDescCache.h, строка 139 · function

```
void UsdImagingPrimvarDescCache::DisableMutation()
```

Выполняет присваивание _locked из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–139

```
139 Записывает в _locked значение true
```

<a id="sym-787786"></a>

## UsdImagingPrimvarDescCache::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primvarDescCache.h, строка 142 · function

```
void UsdImagingPrimvarDescCache::Clear(SdfPath const & path)
```

AST · строки 142–144

```
143 Вызывает _Erase<HdPrimvarDescriptorVector>(Key::Primvars(path))
```

<a id="sym-787787"></a>

## UsdImagingPrimvarDescCache::GetPrimvars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primvarDescCache.h, строка 146 · function

```
HdPrimvarDescriptorVector & UsdImagingPrimvarDescCache::GetPrimvars(SdfPath const & path) const
```

Границы Ctags · строки 146–148

```
147 Возвращает _Get<HdPrimvarDescriptorVector>(Key::Primvars(path))
```

<a id="sym-787788"></a>

## UsdImagingPrimvarDescCache::FindPrimvars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primvarDescCache.h, строка 150 · function

```
bool UsdImagingPrimvarDescCache::FindPrimvars(SdfPath const & path,HdPrimvarDescriptorVector * value) const
```

AST · строки 150–152

```
151 Возвращает _Find(Key::Primvars(path), value)
```

<a id="sym-787789"></a>

## UsdImagingPrimvarDescCache::_GetCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primvarDescCache.h, строка 160 · function

```
void UsdImagingPrimvarDescCache::_GetCache(_PviCache ** cache) const
```

AST · строки 160–162

```
161 Записывает в *cache значение &_pviCache
```

<a id="sym-787790"></a>

## UsdImagingUsdToHdRole

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primvarUtils.h, строка 21 · prototype

```
USDIMAGING_API TfToken UsdImagingUsdToHdRole(TfToken const & usdRole)
```

Реализация для этой записи пока не установлена.

<a id="sym-787791"></a>

## UsdImagingUsdToHdInterpolation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primvarUtils.h, строка 25 · prototype

```
USDIMAGING_API HdInterpolation UsdImagingUsdToHdInterpolation(TfToken const & usdInterp)
```

Реализация для этой записи пока не установлена.

<a id="sym-787792"></a>

## UsdImagingUsdToHdInterpolationToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/primvarUtils.h, строка 30 · prototype

```
USDIMAGING_API TfToken UsdImagingUsdToHdInterpolationToken(TfToken const & usdInterp)
```

Реализация для этой записи пока не установлена.

<a id="sym-787793"></a>

## UsdImaging_PrototypeSceneIndexUtils::IsRenderablePrimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/prototypeSceneIndexUtils.h, строка 19 · prototype

```
bool UsdImaging_PrototypeSceneIndexUtils::IsRenderablePrimType(const TfToken & primType)
```

Реализация для этой записи пока не установлена.

<a id="sym-787794"></a>

## UsdImagingRectLightAdapter::UsdImagingRectLightAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rectLightAdapter.h, строка 29 · function

```
UsdImagingRectLightAdapter::UsdImagingRectLightAdapter()
```

AST · строки 29–31

```
30 Инициализирует — : UsdImagingLightAdapter()
31 Пустое тело функции.
```

<a id="sym-787795"></a>

## UsdImagingRectLightAdapter::~UsdImagingRectLightAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rectLightAdapter.h, строка 34 · prototype

```
USDIMAGING_API UsdImagingRectLightAdapter::~UsdImagingRectLightAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-787796"></a>

## UsdImagingRectLightAdapter::GetImagingSubprims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rectLightAdapter.h, строка 42 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingRectLightAdapter::GetImagingSubprims(UsdPrim const & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787797"></a>

## UsdImagingRectLightAdapter::GetImagingSubprimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rectLightAdapter.h, строка 45 · prototype

```
USDIMAGING_API TfToken UsdImagingRectLightAdapter::GetImagingSubprimType(UsdPrim const & prim,TfToken const & subprim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787798"></a>

## UsdImagingRectLightAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rectLightAdapter.h, строка 51 · prototype

```
USDIMAGING_API SdfPath UsdImagingRectLightAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-787799"></a>

## UsdImagingRectLightAdapter::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rectLightAdapter.h, строка 56 · prototype

```
USDIMAGING_API bool UsdImagingRectLightAdapter::IsSupported(UsdImagingIndexProxy const * index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787800"></a>

## UsdImagingRectLightAdapter::_RemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rectLightAdapter.h, строка 59 · prototype

```
void UsdImagingRectLightAdapter::_RemovePrim(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787801"></a>

## UsdImagingRenderPassAdapter::UsdImagingRenderPassAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderPassAdapter.h, строка 27 · function

```
UsdImagingRenderPassAdapter::UsdImagingRenderPassAdapter()
```

AST · строки 27–29

```
28 Инициализирует — : UsdImagingPrimAdapter()
29 Пустое тело функции.
```

<a id="sym-787802"></a>

## UsdImagingRenderPassAdapter::~UsdImagingRenderPassAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderPassAdapter.h, строка 32 · prototype

```
USDIMAGING_API UsdImagingRenderPassAdapter::~UsdImagingRenderPassAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-787803"></a>

## UsdImagingRenderPassAdapter::GetImagingSubprims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderPassAdapter.h, строка 39 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingRenderPassAdapter::GetImagingSubprims(UsdPrim const & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787804"></a>

## UsdImagingRenderPassAdapter::GetImagingSubprimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderPassAdapter.h, строка 42 · prototype

```
USDIMAGING_API TfToken UsdImagingRenderPassAdapter::GetImagingSubprimType(UsdPrim const & prim,TfToken const & subprim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787805"></a>

## UsdImagingRenderPassAdapter::GetImagingSubprimData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderPassAdapter.h, строка 47 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingRenderPassAdapter::GetImagingSubprimData(UsdPrim const & prim,TfToken const & subprim,const UsdImagingDataSourceStageGlobals & stageGlobals)
```

Реализация для этой записи пока не установлена.

<a id="sym-787806"></a>

## UsdImagingRenderPassAdapter::InvalidateImagingSubprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderPassAdapter.h, строка 53 · prototype

```
USDIMAGING_API HdDataSourceLocatorSet UsdImagingRenderPassAdapter::InvalidateImagingSubprim(UsdPrim const & prim,TfToken const & subprim,TfTokenVector const & properties,UsdImagingPropertyInvalidationType invalidationType)
```

Реализация для этой записи пока не установлена.

<a id="sym-787807"></a>

## UsdImagingRenderPassAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderPassAdapter.h, строка 64 · prototype

```
USDIMAGING_API SdfPath UsdImagingRenderPassAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-787808"></a>

## UsdImagingRenderPassAdapter::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderPassAdapter.h, строка 70 · prototype

```
USDIMAGING_API bool UsdImagingRenderPassAdapter::IsSupported(UsdImagingIndexProxy const * index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787809"></a>

## UsdImagingRenderPassAdapter::TrackVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderPassAdapter.h, строка 78 · prototype

```
USDIMAGING_API void UsdImagingRenderPassAdapter::TrackVariability(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits * timeVaryingBits,UsdImagingInstancerContext const * instancerContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787810"></a>

## UsdImagingRenderPassAdapter::UpdateForTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderPassAdapter.h, строка 87 · prototype

```
USDIMAGING_API void UsdImagingRenderPassAdapter::UpdateForTime(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time,HdDirtyBits requestedBits,UsdImagingInstancerContext const * instancerContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787811"></a>

## UsdImagingRenderPassAdapter::ProcessPropertyChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderPassAdapter.h, строка 101 · prototype

```
USDIMAGING_API HdDirtyBits UsdImagingRenderPassAdapter::ProcessPropertyChange(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & propertyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-787812"></a>

## UsdImagingRenderPassAdapter::MarkDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderPassAdapter.h, строка 106 · prototype

```
USDIMAGING_API void UsdImagingRenderPassAdapter::MarkDirty(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits dirty,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787813"></a>

## UsdImagingRenderPassAdapter::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderPassAdapter.h, строка 116 · prototype

```
USDIMAGING_API VtValue UsdImagingRenderPassAdapter::Get(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & key,UsdTimeCode time,VtIntArray * outIndices) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787814"></a>

## UsdImagingRenderPassAdapter::_RemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderPassAdapter.h, строка 124 · prototype

```
USDIMAGING_API void UsdImagingRenderPassAdapter::_RemovePrim(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787815"></a>

## UsdImagingRenderProductAdapter::UsdImagingRenderProductAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderProductAdapter.h, строка 32 · function

```
UsdImagingRenderProductAdapter::UsdImagingRenderProductAdapter()
```

AST · строки 32–34

```
33 Инициализирует — : UsdImagingPrimAdapter()
34 Пустое тело функции.
```

<a id="sym-787816"></a>

## UsdImagingRenderProductAdapter::~UsdImagingRenderProductAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderProductAdapter.h, строка 37 · prototype

```
USDIMAGING_API UsdImagingRenderProductAdapter::~UsdImagingRenderProductAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-787817"></a>

## UsdImagingRenderProductAdapter::GetImagingSubprims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderProductAdapter.h, строка 44 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingRenderProductAdapter::GetImagingSubprims(UsdPrim const & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787818"></a>

## UsdImagingRenderProductAdapter::GetImagingSubprimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderProductAdapter.h, строка 47 · prototype

```
USDIMAGING_API TfToken UsdImagingRenderProductAdapter::GetImagingSubprimType(UsdPrim const & prim,TfToken const & subprim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787819"></a>

## UsdImagingRenderProductAdapter::GetImagingSubprimData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderProductAdapter.h, строка 52 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingRenderProductAdapter::GetImagingSubprimData(UsdPrim const & prim,TfToken const & subprim,const UsdImagingDataSourceStageGlobals & stageGlobals)
```

Реализация для этой записи пока не установлена.

<a id="sym-787820"></a>

## UsdImagingRenderProductAdapter::InvalidateImagingSubprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderProductAdapter.h, строка 58 · prototype

```
USDIMAGING_API HdDataSourceLocatorSet UsdImagingRenderProductAdapter::InvalidateImagingSubprim(UsdPrim const & prim,TfToken const & subprim,TfTokenVector const & properties,UsdImagingPropertyInvalidationType invalidationType)
```

Реализация для этой записи пока не установлена.

<a id="sym-787821"></a>

## UsdImagingRenderProductAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderProductAdapter.h, строка 69 · prototype

```
USDIMAGING_API SdfPath UsdImagingRenderProductAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-787822"></a>

## UsdImagingRenderProductAdapter::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderProductAdapter.h, строка 75 · prototype

```
USDIMAGING_API bool UsdImagingRenderProductAdapter::IsSupported(UsdImagingIndexProxy const * index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787823"></a>

## UsdImagingRenderProductAdapter::TrackVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderProductAdapter.h, строка 83 · prototype

```
USDIMAGING_API void UsdImagingRenderProductAdapter::TrackVariability(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits * timeVaryingBits,UsdImagingInstancerContext const * instancerContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787824"></a>

## UsdImagingRenderProductAdapter::UpdateForTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderProductAdapter.h, строка 92 · prototype

```
USDIMAGING_API void UsdImagingRenderProductAdapter::UpdateForTime(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time,HdDirtyBits requestedBits,UsdImagingInstancerContext const * instancerContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787825"></a>

## UsdImagingRenderProductAdapter::ProcessPropertyChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderProductAdapter.h, строка 106 · prototype

```
USDIMAGING_API HdDirtyBits UsdImagingRenderProductAdapter::ProcessPropertyChange(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & propertyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-787826"></a>

## UsdImagingRenderProductAdapter::MarkDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderProductAdapter.h, строка 111 · prototype

```
USDIMAGING_API void UsdImagingRenderProductAdapter::MarkDirty(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits dirty,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787827"></a>

## UsdImagingRenderProductAdapter::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderProductAdapter.h, строка 121 · prototype

```
USDIMAGING_API VtValue UsdImagingRenderProductAdapter::Get(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & key,UsdTimeCode time,VtIntArray * outIndices) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787828"></a>

## UsdImagingRenderProductAdapter::_RemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderProductAdapter.h, строка 129 · prototype

```
USDIMAGING_API void UsdImagingRenderProductAdapter::_RemovePrim(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787829"></a>

## UsdImagingRenderSettingsAdapter::UsdImagingRenderSettingsAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderSettingsAdapter.h, строка 29 · function

```
UsdImagingRenderSettingsAdapter::UsdImagingRenderSettingsAdapter()
```

AST · строки 29–31

```
30 Инициализирует — : UsdImagingPrimAdapter()
31 Пустое тело функции.
```

<a id="sym-787830"></a>

## UsdImagingRenderSettingsAdapter::~UsdImagingRenderSettingsAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderSettingsAdapter.h, строка 34 · prototype

```
USDIMAGING_API UsdImagingRenderSettingsAdapter::~UsdImagingRenderSettingsAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-787831"></a>

## UsdImagingRenderSettingsAdapter::GetImagingSubprims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderSettingsAdapter.h, строка 43 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingRenderSettingsAdapter::GetImagingSubprims(UsdPrim const & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787832"></a>

## UsdImagingRenderSettingsAdapter::GetImagingSubprimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderSettingsAdapter.h, строка 46 · prototype

```
USDIMAGING_API TfToken UsdImagingRenderSettingsAdapter::GetImagingSubprimType(UsdPrim const & prim,TfToken const & subprim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787833"></a>

## UsdImagingRenderSettingsAdapter::GetImagingSubprimData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderSettingsAdapter.h, строка 51 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingRenderSettingsAdapter::GetImagingSubprimData(UsdPrim const & prim,TfToken const & subprim,const UsdImagingDataSourceStageGlobals & stageGlobals)
```

Реализация для этой записи пока не установлена.

<a id="sym-787834"></a>

## UsdImagingRenderSettingsAdapter::InvalidateImagingSubprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderSettingsAdapter.h, строка 57 · prototype

```
USDIMAGING_API HdDataSourceLocatorSet UsdImagingRenderSettingsAdapter::InvalidateImagingSubprim(UsdPrim const & prim,TfToken const & subprim,TfTokenVector const & properties,UsdImagingPropertyInvalidationType invalidationType)
```

Реализация для этой записи пока не установлена.

<a id="sym-787835"></a>

## UsdImagingRenderSettingsAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderSettingsAdapter.h, строка 68 · prototype

```
USDIMAGING_API SdfPath UsdImagingRenderSettingsAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-787836"></a>

## UsdImagingRenderSettingsAdapter::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderSettingsAdapter.h, строка 74 · prototype

```
USDIMAGING_API bool UsdImagingRenderSettingsAdapter::IsSupported(UsdImagingIndexProxy const * index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787837"></a>

## UsdImagingRenderSettingsAdapter::TrackVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderSettingsAdapter.h, строка 82 · prototype

```
USDIMAGING_API void UsdImagingRenderSettingsAdapter::TrackVariability(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits * timeVaryingBits,UsdImagingInstancerContext const * instancerContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787838"></a>

## UsdImagingRenderSettingsAdapter::UpdateForTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderSettingsAdapter.h, строка 91 · prototype

```
USDIMAGING_API void UsdImagingRenderSettingsAdapter::UpdateForTime(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time,HdDirtyBits requestedBits,UsdImagingInstancerContext const * instancerContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787839"></a>

## UsdImagingRenderSettingsAdapter::ProcessPropertyChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderSettingsAdapter.h, строка 105 · prototype

```
USDIMAGING_API HdDirtyBits UsdImagingRenderSettingsAdapter::ProcessPropertyChange(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & propertyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-787840"></a>

## UsdImagingRenderSettingsAdapter::MarkDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderSettingsAdapter.h, строка 110 · prototype

```
USDIMAGING_API void UsdImagingRenderSettingsAdapter::MarkDirty(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits dirty,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787841"></a>

## UsdImagingRenderSettingsAdapter::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderSettingsAdapter.h, строка 120 · prototype

```
USDIMAGING_API VtValue UsdImagingRenderSettingsAdapter::Get(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & key,UsdTimeCode time,VtIntArray * outIndices) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787842"></a>

## UsdImagingRenderSettingsAdapter::_RemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderSettingsAdapter.h, строка 128 · prototype

```
USDIMAGING_API void UsdImagingRenderSettingsAdapter::_RemovePrim(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787843"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderSettingsFlatteningSceneIndex.h, строка 15 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_REF_PTRS(UsdImagingRenderSettingsFlatteningSceneIndex)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-787844"></a>

## UsdImagingRenderSettingsFlatteningSceneIndex::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderSettingsFlatteningSceneIndex.h, строка 30 · prototype

```
USDIMAGING_API UsdImagingRenderSettingsFlatteningSceneIndexRefPtr UsdImagingRenderSettingsFlatteningSceneIndex::New(const HdSceneIndexBaseRefPtr & inputSceneIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-787845"></a>

## UsdImagingRenderSettingsFlatteningSceneIndex::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderSettingsFlatteningSceneIndex.h, строка 33 · prototype

```
USDIMAGING_API HdSceneIndexPrim UsdImagingRenderSettingsFlatteningSceneIndex::GetPrim(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787846"></a>

## UsdImagingRenderSettingsFlatteningSceneIndex::GetChildPrimPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderSettingsFlatteningSceneIndex.h, строка 35 · prototype

```
USDIMAGING_API SdfPathVector UsdImagingRenderSettingsFlatteningSceneIndex::GetChildPrimPaths(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787847"></a>

## UsdImagingRenderSettingsFlatteningSceneIndex::UsdImagingRenderSettingsFlatteningSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderSettingsFlatteningSceneIndex.h, строка 38 · prototype

```
UsdImagingRenderSettingsFlatteningSceneIndex::UsdImagingRenderSettingsFlatteningSceneIndex(const HdSceneIndexBaseRefPtr & inputSceneIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-787848"></a>

## UsdImagingRenderSettingsFlatteningSceneIndex::_PrimsAdded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderSettingsFlatteningSceneIndex.h, строка 41 · prototype

```
void UsdImagingRenderSettingsFlatteningSceneIndex::_PrimsAdded(const HdSceneIndexBase & sender,const HdSceneIndexObserver::AddedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787849"></a>

## UsdImagingRenderSettingsFlatteningSceneIndex::_PrimsRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderSettingsFlatteningSceneIndex.h, строка 45 · prototype

```
void UsdImagingRenderSettingsFlatteningSceneIndex::_PrimsRemoved(const HdSceneIndexBase & sender,const HdSceneIndexObserver::RemovedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787850"></a>

## UsdImagingRenderSettingsFlatteningSceneIndex::_PrimsDirtied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderSettingsFlatteningSceneIndex.h, строка 49 · prototype

```
void UsdImagingRenderSettingsFlatteningSceneIndex::_PrimsDirtied(const HdSceneIndexBase & sender,const HdSceneIndexObserver::DirtiedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787851"></a>

## UsdImagingRenderVarAdapter::UsdImagingRenderVarAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderVarAdapter.h, строка 31 · function

```
UsdImagingRenderVarAdapter::UsdImagingRenderVarAdapter()
```

AST · строки 31–33

```
32 Инициализирует — : UsdImagingPrimAdapter()
33 Пустое тело функции.
```

<a id="sym-787852"></a>

## UsdImagingRenderVarAdapter::~UsdImagingRenderVarAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderVarAdapter.h, строка 36 · prototype

```
USDIMAGING_API UsdImagingRenderVarAdapter::~UsdImagingRenderVarAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-787853"></a>

## UsdImagingRenderVarAdapter::GetImagingSubprims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderVarAdapter.h, строка 43 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingRenderVarAdapter::GetImagingSubprims(UsdPrim const & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787854"></a>

## UsdImagingRenderVarAdapter::GetImagingSubprimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderVarAdapter.h, строка 46 · prototype

```
USDIMAGING_API TfToken UsdImagingRenderVarAdapter::GetImagingSubprimType(UsdPrim const & prim,TfToken const & subprim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787855"></a>

## UsdImagingRenderVarAdapter::GetImagingSubprimData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderVarAdapter.h, строка 51 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingRenderVarAdapter::GetImagingSubprimData(UsdPrim const & prim,TfToken const & subprim,const UsdImagingDataSourceStageGlobals & stageGlobals)
```

Реализация для этой записи пока не установлена.

<a id="sym-787856"></a>

## UsdImagingRenderVarAdapter::InvalidateImagingSubprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderVarAdapter.h, строка 57 · prototype

```
USDIMAGING_API HdDataSourceLocatorSet UsdImagingRenderVarAdapter::InvalidateImagingSubprim(UsdPrim const & prim,TfToken const & subprim,TfTokenVector const & properties,UsdImagingPropertyInvalidationType invalidationType)
```

Реализация для этой записи пока не установлена.

<a id="sym-787857"></a>

## UsdImagingRenderVarAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderVarAdapter.h, строка 68 · prototype

```
USDIMAGING_API SdfPath UsdImagingRenderVarAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-787858"></a>

## UsdImagingRenderVarAdapter::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderVarAdapter.h, строка 74 · prototype

```
USDIMAGING_API bool UsdImagingRenderVarAdapter::IsSupported(UsdImagingIndexProxy const * index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787859"></a>

## UsdImagingRenderVarAdapter::TrackVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderVarAdapter.h, строка 82 · prototype

```
USDIMAGING_API void UsdImagingRenderVarAdapter::TrackVariability(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits * timeVaryingBits,UsdImagingInstancerContext const * instancerContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787860"></a>

## UsdImagingRenderVarAdapter::UpdateForTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderVarAdapter.h, строка 91 · prototype

```
USDIMAGING_API void UsdImagingRenderVarAdapter::UpdateForTime(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time,HdDirtyBits requestedBits,UsdImagingInstancerContext const * instancerContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787861"></a>

## UsdImagingRenderVarAdapter::ProcessPropertyChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderVarAdapter.h, строка 105 · prototype

```
USDIMAGING_API HdDirtyBits UsdImagingRenderVarAdapter::ProcessPropertyChange(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & propertyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-787862"></a>

## UsdImagingRenderVarAdapter::MarkDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderVarAdapter.h, строка 110 · prototype

```
USDIMAGING_API void UsdImagingRenderVarAdapter::MarkDirty(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits dirty,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787863"></a>

## UsdImagingRenderVarAdapter::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderVarAdapter.h, строка 120 · prototype

```
USDIMAGING_API VtValue UsdImagingRenderVarAdapter::Get(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & key,UsdTimeCode time,VtIntArray * outIndices) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787864"></a>

## UsdImagingRenderVarAdapter::_RemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/renderVarAdapter.h, строка 128 · prototype

```
USDIMAGING_API void UsdImagingRenderVarAdapter::_RemovePrim(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-787865"></a>

## UsdImagingRepresentedByAncestorPrimAdapter::UsdImagingRepresentedByAncestorPrimAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/representedByAncestorPrimAdapter.h, строка 30 · function

```
UsdImagingRepresentedByAncestorPrimAdapter::UsdImagingRepresentedByAncestorPrimAdapter()
```

AST · строки 30–32

```
31 Инициализирует — : UsdImagingPrimAdapter()
32 Пустое тело функции.
```

<a id="sym-787866"></a>

## UsdImagingRepresentedByAncestorPrimAdapter::GetImagingSubprims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/representedByAncestorPrimAdapter.h, строка 38 · prototype

```
TfTokenVector UsdImagingRepresentedByAncestorPrimAdapter::GetImagingSubprims(UsdPrim const & prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-787867"></a>

## UsdImagingRepresentedByAncestorPrimAdapter::GetPopulationMode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/representedByAncestorPrimAdapter.h, строка 39 · prototype

```
PopulationMode UsdImagingRepresentedByAncestorPrimAdapter::GetPopulationMode()
```

Реализация для этой записи пока не установлена.

<a id="sym-787868"></a>

## UsdImagingRepresentedByAncestorPrimAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/representedByAncestorPrimAdapter.h, строка 45 · prototype

```
SdfPath UsdImagingRepresentedByAncestorPrimAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-787869"></a>

## UsdImagingRepresentedByAncestorPrimAdapter::TrackVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/representedByAncestorPrimAdapter.h, строка 51 · function

```
void UsdImagingRepresentedByAncestorPrimAdapter::TrackVariability(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits * timeVaryingBits,UsdImagingInstancerContext const * instancerContext=nullptr) const
```

AST · строки 51–57

```
57 Пустое тело функции.
```

<a id="sym-787870"></a>

## UsdImagingRepresentedByAncestorPrimAdapter::UpdateForTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/representedByAncestorPrimAdapter.h, строка 59 · function

```
void UsdImagingRepresentedByAncestorPrimAdapter::UpdateForTime(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time,HdDirtyBits requestedBits,UsdImagingInstancerContext const * instancerContext=nullptr) const
```

AST · строки 59–66

```
66 Пустое тело функции.
```

<a id="sym-787871"></a>

## UsdImagingRepresentedByAncestorPrimAdapter::ProcessPropertyChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/representedByAncestorPrimAdapter.h, строка 68 · prototype

```
HdDirtyBits UsdImagingRepresentedByAncestorPrimAdapter::ProcessPropertyChange(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & propertyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-787872"></a>

## UsdImagingRepresentedByAncestorPrimAdapter::MarkDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/representedByAncestorPrimAdapter.h, строка 73 · function

```
void UsdImagingRepresentedByAncestorPrimAdapter::MarkDirty(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits dirty,UsdImagingIndexProxy * index)
```

AST · строки 73–78

```
78 Пустое тело функции.
```

<a id="sym-787873"></a>

## UsdImagingRepresentedByAncestorPrimAdapter::_RemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/representedByAncestorPrimAdapter.h, строка 81 · function

```
void UsdImagingRepresentedByAncestorPrimAdapter::_RemovePrim(SdfPath const & cachePath,UsdImagingIndexProxy * index)
```

AST · строки 81–84

```
84 Пустое тело функции.
```

<a id="sym-787874"></a>

## UsdImagingRerootingContainerDataSource::HD_DECLARE_DATASOURCE

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rerootingContainerDataSource.h, строка 26 · prototype

```
UsdImagingRerootingContainerDataSource::HD_DECLARE_DATASOURCE(UsdImagingRerootingContainerDataSource)
```

[Одноимённые определения макроса](macros.md#macro-618)

<a id="sym-787875"></a>

## UsdImagingRerootingContainerDataSource::GetNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rerootingContainerDataSource.h, строка 32 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingRerootingContainerDataSource::GetNames()
```

Реализация для этой записи пока не установлена.

<a id="sym-787876"></a>

## UsdImagingRerootingContainerDataSource::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rerootingContainerDataSource.h, строка 35 · prototype

```
USDIMAGING_API HdDataSourceBaseHandle UsdImagingRerootingContainerDataSource::Get(const TfToken & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-787877"></a>

## UsdImagingRerootingContainerDataSource::UsdImagingRerootingContainerDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rerootingContainerDataSource.h, строка 39 · prototype

```
USDIMAGING_API UsdImagingRerootingContainerDataSource::UsdImagingRerootingContainerDataSource(HdContainerDataSourceHandle inputDataSource,const SdfPath & srcPrefix,const SdfPath & dstPrefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-787878"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rerootingSceneIndex.h, строка 16 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_REF_PTRS(UsdImagingRerootingSceneIndex)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-787879"></a>

## UsdImagingRerootingSceneIndex::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rerootingSceneIndex.h, строка 35 · function

```
UsdImagingRerootingSceneIndexRefPtr UsdImagingRerootingSceneIndex::New(HdSceneIndexBaseRefPtr const & inputScene,const SdfPath & srcPrefix,const SdfPath & dstPrefix)
```

AST · строки 35–43

```
40 Возвращает TfCreateRefPtr( new UsdImagingRerootingSceneIndex( inputScene, srcPrefix, dstPrefix))
```

<a id="sym-787880"></a>

## UsdImagingRerootingSceneIndex::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rerootingSceneIndex.h, строка 46 · prototype

```
USDIMAGING_API HdSceneIndexPrim UsdImagingRerootingSceneIndex::GetPrim(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787881"></a>

## UsdImagingRerootingSceneIndex::GetChildPrimPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rerootingSceneIndex.h, строка 49 · prototype

```
USDIMAGING_API SdfPathVector UsdImagingRerootingSceneIndex::GetChildPrimPaths(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787882"></a>

## UsdImagingRerootingSceneIndex::UsdImagingRerootingSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rerootingSceneIndex.h, строка 53 · prototype

```
USDIMAGING_API UsdImagingRerootingSceneIndex::UsdImagingRerootingSceneIndex(HdSceneIndexBaseRefPtr const & inputScene,const SdfPath & srcPrefix,const SdfPath & dstPrefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-787883"></a>

## UsdImagingRerootingSceneIndex::~UsdImagingRerootingSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rerootingSceneIndex.h, строка 59 · prototype

```
USDIMAGING_API UsdImagingRerootingSceneIndex::~UsdImagingRerootingSceneIndex()
```

Реализация для этой записи пока не установлена.

<a id="sym-787884"></a>

## UsdImagingRerootingSceneIndex::_PrimsAdded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rerootingSceneIndex.h, строка 62 · prototype

```
void UsdImagingRerootingSceneIndex::_PrimsAdded(const HdSceneIndexBase & sender,const HdSceneIndexObserver::AddedPrimEntries & entries)
```

Комментарий исходника

```
satisfying HdSingleInputFilteringSceneIndexBase
```

<a id="sym-787885"></a>

## UsdImagingRerootingSceneIndex::_PrimsRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rerootingSceneIndex.h, строка 66 · prototype

```
void UsdImagingRerootingSceneIndex::_PrimsRemoved(const HdSceneIndexBase & sender,const HdSceneIndexObserver::RemovedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787886"></a>

## UsdImagingRerootingSceneIndex::_PrimsDirtied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rerootingSceneIndex.h, строка 70 · prototype

```
void UsdImagingRerootingSceneIndex::_PrimsDirtied(const HdSceneIndexBase & sender,const HdSceneIndexObserver::DirtiedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787887"></a>

## UsdImagingRerootingSceneIndex::_SrcPathToDstPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rerootingSceneIndex.h, строка 75 · prototype

```
SdfPath UsdImagingRerootingSceneIndex::_SrcPathToDstPath(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787888"></a>

## UsdImagingRerootingSceneIndex::_DstPathToSrcPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rerootingSceneIndex.h, строка 76 · prototype

```
SdfPath UsdImagingRerootingSceneIndex::_DstPathToSrcPath(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787889"></a>

## UsdImaging_ResolvedAttributeCache::UsdImaging_ResolvedAttributeCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 64 · function

```
UsdImaging_ResolvedAttributeCache::UsdImaging_ResolvedAttributeCache(const UsdTimeCode time,ImplData * implData=nullptr,const ValueOverridesMap valueOverrides=ValueOverridesMap ())
```

AST · строки 64–74

```
68 Инициализирует — : _time(time) , _rootPath(SdfPath::AbsoluteRootPath()) , _cacheVersion(_GetInitialCacheVersion()) , _valueOverrides(valueOverrides) , _implData(implData)
73 Пустое тело функции.
```

<a id="sym-787890"></a>

## UsdImaging_ResolvedAttributeCache::UsdImaging_ResolvedAttributeCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 77 · function

```
UsdImaging_ResolvedAttributeCache::UsdImaging_ResolvedAttributeCache()
```

AST · строки 77–82

```
78 Инициализирует — : _time(UsdTimeCode::Default()) , _rootPath(SdfPath::AbsoluteRootPath()) , _cacheVersion(1)
81 Пустое тело функции.
```

<a id="sym-787891"></a>

## UsdImaging_ResolvedAttributeCache::~UsdImaging_ResolvedAttributeCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 84 · function

```
UsdImaging_ResolvedAttributeCache::~UsdImaging_ResolvedAttributeCache()
```

Передаёт управление WorkSwapDestroyAsync с аргументами _cache. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает WorkSwapDestroyAsync(_cache)
```

<a id="sym-787892"></a>

## UsdImaging_ResolvedAttributeCache::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 92 · function

```
value_type UsdImaging_ResolvedAttributeCache::GetValue(const UsdPrim & prim) const
```

AST · строки 92–104

```
94 Вызывает TRACE_FUNCTION()
95 Если (!prim.GetPath().HasPrefix(_rootPath) && !prim.IsInPrototype())
96   Вызывает TF_CODING_ERROR("Attempt to get value for: %s " "which is not within the specified root: %s", prim.GetPath().GetString().c_str(), _rootPath.GetString().c_str())
100   Возвращает Strategy::MakeDefault()
103 Возвращает *_GetValue(prim)
```

<a id="sym-787893"></a>

## UsdImaging_ResolvedAttributeCache::GetQuery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 110 · function

```
query_type const * UsdImaging_ResolvedAttributeCache::GetQuery(const UsdPrim & prim) const
```

AST · строки 110–112

```
111 Возвращает &_GetCacheEntryForPrim(prim)->query
```

<a id="sym-787894"></a>

## UsdImaging_ResolvedAttributeCache::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 115 · function

```
void UsdImaging_ResolvedAttributeCache::Clear()
```

AST · строки 115–118

```
116 Вызывает WorkSwapDestroyAsync(_cache)
117 Записывает в _cacheVersion значение _GetInitialCacheVersion()
```

<a id="sym-787895"></a>

## UsdImaging_ResolvedAttributeCache::SetTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 123 · function

```
void UsdImaging_ResolvedAttributeCache::SetTime(UsdTimeCode time)
```

AST · строки 123–136

```
124 Если (time == _time)
125   Завершает вызов без значения
127 Если (Strategy::ValueMightBeTimeVarying())
131   Обновляет _cacheVersion операцией += с 2
135 Записывает в _time значение time
```

<a id="sym-787896"></a>

## UsdImaging_ResolvedAttributeCache::GetTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 139 · function

```
UsdTimeCode UsdImaging_ResolvedAttributeCache::GetTime() const
```

AST · строки 139–139

```
139 Возвращает _time
```

<a id="sym-787897"></a>

## UsdImaging_ResolvedAttributeCache::SetRootPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 149 · function

```
void UsdImaging_ResolvedAttributeCache::SetRootPath(const SdfPath & rootPath)
```

AST · строки 149–161

```
150 Если (!rootPath.IsAbsolutePath())
151   Вызывает TF_CODING_ERROR("Invalid root path: %s", rootPath.GetString().c_str())
153   Завершает вызов без значения
156 Если (rootPath == _rootPath)
157   Завершает вызов без значения
159 Вызывает Clear()
160 Записывает в _rootPath значение rootPath
```

<a id="sym-787898"></a>

## UsdImaging_ResolvedAttributeCache::GetRootPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 165 · function

```
const SdfPath & UsdImaging_ResolvedAttributeCache::GetRootPath() const
```

Границы Ctags · строки 165–165

```
165 Возвращает _rootPath
```

<a id="sym-787899"></a>

## UsdImaging_ResolvedAttributeCache::UpdateValueOverrides

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 177 · function

```
void UsdImaging_ResolvedAttributeCache::UpdateValueOverrides(const ValueOverridesMap & valueOverrides,const std::vector<UsdPrim> & overridesToRemove,std::vector<SdfPath> * dirtySubtreeRoots)
```

AST · строки 177–263

```
181 Вызывает TRACE_FUNCTION()
183 Если (valueOverrides.empty() && overridesToRemove.empty())
184   Завершает вызов без значения
186 Объявляет — ValueOverridesMap valueOverridesToProcess;
187 Объявляет — SdfPathVector processedOverridePaths;
188 Вложенное определение — TF_FOR_ALL(it, valueOverrides) {
200 Вложенное определение — TF_FOR_ALL(it, valueOverridesToProcess) {
233 Перебор — for (const UsdPrim &prim : overridesToRemove)
236   Объявляет — size_t numErased = _valueOverrides.erase(prim);
239   Если (numErased == 0)
240     Переходит к следующей итерации — continue;
243   Объявляет — bool isDescendantOfProcessedOverride = false;
244   Перебор — for (const SdfPath &processedPath : processedOverridePaths)
245     Если (prim.GetPath().HasPrefix(processedPath))
246       Записывает в isDescendantOfProcessedOverride значение true
247       Выходит из ближайшего цикла или switch — break;
253   Если (!isDescendantOfProcessedOverride)
254     Перебор — for (UsdPrim descendant: UsdPrimRange(prim))
255       Если (_Entry* entry = _GetCacheEntryForPrim(descendant))
256         Записывает в entry->version значение _GetInvalidVersion()
259     Вызывает dirtySubtreeRoots->push_back(prim.GetPath())
260     Вызывает processedOverridePaths.push_back(prim.GetPath())
```

<a id="sym-787900"></a>

## UsdImaging_ResolvedAttributeCache::_Entry::_Entry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 270 · function

```
UsdImaging_ResolvedAttributeCache::_Entry::_Entry()
```

AST · строки 270–273

```
271 Инициализирует — : value(Strategy::MakeDefault()) , version(_GetInitialEntryVersion())
273 Пустое тело функции.
```

<a id="sym-787901"></a>

## UsdImaging_ResolvedAttributeCache::_Entry::_Entry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 275 · function

```
UsdImaging_ResolvedAttributeCache::_Entry::_Entry(const query_type & query_,const value_type & value_,unsigned version_)
```

AST · строки 275–281

```
278 Инициализирует — : query(query_) , value(value_) , version(version_)
281 Пустое тело функции.
```

<a id="sym-787902"></a>

## UsdImaging_ResolvedAttributeCache::_Entry::_Entry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 283 · function

```
UsdImaging_ResolvedAttributeCache::_Entry::_Entry(const _Entry & other)
```

AST · строки 283–288

```
284 Инициализирует — : query(other.query) , value(other.value)
287 Вызывает version.store(other.version.load())
```

<a id="sym-787903"></a>

## UsdImaging_ResolvedAttributeCache::_Entry::_Entry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 290 · function

```
UsdImaging_ResolvedAttributeCache::_Entry::_Entry(_Entry && other)
```

AST · строки 290–295

```
291 Инициализирует — : query(std::move(other.query)) , value(std::move(other.value))
294 Вызывает version.store(other.version.load())
```

<a id="sym-787904"></a>

## UsdImaging_ResolvedAttributeCache::_GetValidVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 303 · function

```
unsigned UsdImaging_ResolvedAttributeCache::_GetValidVersion() const
```

AST · строки 303–303

```
303 Возвращает _cacheVersion + 1
```

<a id="sym-787905"></a>

## UsdImaging_ResolvedAttributeCache::_GetInvalidVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 306 · function

```
unsigned UsdImaging_ResolvedAttributeCache::_GetInvalidVersion() const
```

AST · строки 306–306

```
306 Возвращает _cacheVersion - 1
```

<a id="sym-787906"></a>

## UsdImaging_ResolvedAttributeCache::_GetInitialCacheVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 309 · function

```
unsigned UsdImaging_ResolvedAttributeCache::_GetInitialCacheVersion()
```

AST · строки 309–309

```
309 Возвращает 1
```

<a id="sym-787907"></a>

## UsdImaging_ResolvedAttributeCache::_GetInitialEntryVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 310 · function

```
unsigned UsdImaging_ResolvedAttributeCache::_GetInitialEntryVersion()
```

AST · строки 310–312

```
311 Возвращает _GetInitialCacheVersion()-1
```

<a id="sym-787908"></a>

## UsdImaging_ResolvedAttributeCache::_GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 316 · prototype

```
value_type const * UsdImaging_ResolvedAttributeCache::_GetValue(const UsdPrim & prim) const
```

Комментарий исходника

```
Traverse the hierarchy (order is strategy dependent) and compute the
inherited value.
```

<a id="sym-787909"></a>

## UsdImaging_ResolvedAttributeCache::_GetCacheEntryForPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 319 · prototype

```
_Entry * UsdImaging_ResolvedAttributeCache::_GetCacheEntryForPrim(const UsdPrim & prim) const
```

Комментарий исходника

```
Helper function to get or create a new entry for a prim in the cache.
```

<a id="sym-787910"></a>

## UsdImaging_ResolvedAttributeCache::_SetCacheEntryForPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 324 · prototype

```
void UsdImaging_ResolvedAttributeCache::_SetCacheEntryForPrim(const UsdPrim & prim,value_type const & value,_Entry * entry) const
```

[Разбор связанной реализации](symbols-0788.md#sym-787911)

Комментарий исходника

```
Sets the value of the given cache entry. If multiple threads attempt to
set the same entry, the first in wins and other threads spin until the
new value is set.
```

<a id="sym-787911"></a>

## UsdImaging_ResolvedAttributeCache::_SetCacheEntryForPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 350 · function

```
void UsdImaging_ResolvedAttributeCache::_SetCacheEntryForPrim(const UsdPrim & prim,value_type const & value,_Entry * entry) const
```

AST · строки 350–371

```
356 Объявляет — unsigned v = entry->version;
357 Если (v < _cacheVersion && entry->version.compare_exchange_strong(v,_cacheVersion.load()))
360   Записывает в entry->value значение value
361   Записывает в entry->version значение _GetValidVersion()
362 Иначе
363   Цикл с условием — while (entry->version != _GetValidVersion())
```

<a id="sym-787912"></a>

## UsdImaging_ResolvedAttributeCache::_GetCacheEntryForPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 375 · function

```
UsdImaging_ResolvedAttributeCache<Strategy,ImplData>::_Entry * UsdImaging_ResolvedAttributeCache::_GetCacheEntryForPrim(const UsdPrim & prim) const
```

AST с фрагментами · строки 375–389

```
378 Объявляет — typename _CacheMap::iterator it = _cache.find(prim);
379 Если (it != _cache.end())
380   Возвращает &it->second
383 Объявляет — _Entry e;
384 Записывает в e.query значение Strategy::MakeQuery(prim, _implData)
385 Записывает в e.value значение Strategy::MakeDefault()
386 Записывает в e.version значение _GetInvalidVersion()
387 Возвращает &(_cache.insert( typename _CacheMap::value_type(prim, e)).first->second)
```

<a id="sym-787913"></a>

## UsdImaging_ResolvedAttributeCache::_GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 393 · function

```
UsdImaging_ResolvedAttributeCache<Strategy,ImplData>::value_type const * UsdImaging_ResolvedAttributeCache::_GetValue(const UsdPrim & prim) const
```

AST · строки 393–425

```
396 Объявляет — static value_type const default_ = Strategy::MakeDefault();
399 Если (!prim || prim.IsPrototype() || prim.GetPath() == _rootPath)
400   Возвращает &default_
402 Объявляет — _Entry* entry = _GetCacheEntryForPrim(prim);
403 Если (entry->version == _GetValidVersion())
405   Возвращает &entry->value
415 Объявляет — typename ValueOverridesMap::const_iterator it = _valueOverrides.find(prim);
417 Если (it != _valueOverrides.end())
418   Вызывает _SetCacheEntryForPrim(prim, it->second, entry)
419 Иначе
420   Вызывает _SetCacheEntryForPrim(prim, Strategy::Compute(this, prim, &entry->query), entry)
424 Возвращает &entry->value
```

<a id="sym-787914"></a>

## UsdImaging_XfStrategy::ValueMightBeTimeVarying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 446 · function

```
bool UsdImaging_XfStrategy::ValueMightBeTimeVarying()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 446–446

```
446 Возвращает true
```

<a id="sym-787915"></a>

## UsdImaging_XfStrategy::MakeDefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 448 · function

```
value_type UsdImaging_XfStrategy::MakeDefault()
```

Возвращает результат GfMatrix4d с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–448

```
448 Возвращает GfMatrix4d(1)
```

<a id="sym-787916"></a>

## UsdImaging_XfStrategy::MakeQuery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 451 · function

```
query_type UsdImaging_XfStrategy::MakeQuery(UsdPrim const & prim,bool *)
```

AST · строки 451–456

```
452 Если (const UsdGeomXformable xf = UsdGeomXformable(prim))
453   Возвращает query_type(xf)
455 Возвращает query_type()
```

<a id="sym-787917"></a>

## UsdImaging_XfStrategy::Compute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 460 · function

```
value_type UsdImaging_XfStrategy::Compute(UsdImaging_XformCache const * owner,UsdPrim const & prim,query_type const * query)
```

AST · строки 460–472

```
464 Объявляет — value_type xform = MakeDefault();
467 Вызывает query->GetLocalTransformation(&xform, owner->GetTime())
469 Возвращает !query->GetResetXformStack() ? (xform * (*owner->_GetValue(prim.GetParent()))) : xform
```

<a id="sym-787918"></a>

## UsdImaging_XfStrategy::ComputeTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 478 · function

```
value_type UsdImaging_XfStrategy::ComputeTransform(UsdPrim const & prim,SdfPath const & rootPath,UsdTimeCode time,const TfHashMap<SdfPath,GfMatrix4d,SdfPath::Hash> & ctmOverrides)
```

AST · строки 478–502

```
483 Объявляет — bool reset = false;
484 Объявляет — GfMatrix4d ctm(1.0);
485 Объявляет — GfMatrix4d localXf(1.0);
486 Объявляет — UsdPrim p = prim;
487 Цикл с условием — while (p && p.GetPath() != rootPath)
488   Объявляет — const auto &overIt = ctmOverrides.find(p.GetPath());
490   Если (overIt != ctmOverrides.end())
491     Обновляет ctm операцией *= с overIt->second
492     Выходит из ближайшего цикла или switch — break;
493   Иначе
493     Если (UsdGeomXformable xf = UsdGeomXformable(p))
494       Если (xf.GetLocalTransformation(&localXf, &reset, time))
495         Обновляет ctm операцией *= с localXf
496       Если (reset)
497         Выходит из ближайшего цикла или switch — break;
499   Записывает в p значение p.GetParent()
501 Возвращает ctm
```

<a id="sym-787919"></a>

## UsdImaging_VisStrategy::ValueMightBeTimeVarying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 529 · function

```
bool UsdImaging_VisStrategy::ValueMightBeTimeVarying()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 529–529

```
529 Возвращает true
```

<a id="sym-787920"></a>

## UsdImaging_VisStrategy::MakeDefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 532 · function

```
value_type UsdImaging_VisStrategy::MakeDefault()
```

AST · строки 532–532

```
532 Возвращает UsdGeomTokens->inherited
```

<a id="sym-787921"></a>

## UsdImaging_VisStrategy::MakeQuery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 535 · function

```
query_type UsdImaging_VisStrategy::MakeQuery(UsdPrim const & prim,bool *)
```

AST · строки 535–541

```
537 Если (const UsdGeomImageable xf = UsdGeomImageable(prim))
538   Возвращает query_type(xf.GetVisibilityAttr())
540 Возвращает query_type()
```

<a id="sym-787922"></a>

## UsdImaging_VisStrategy::Compute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 545 · function

```
value_type UsdImaging_VisStrategy::Compute(UsdImaging_VisCache const * owner,UsdPrim const & prim,query_type const * query)
```

AST · строки 545–562

```
549 Объявляет — value_type v = *owner->_GetValue(prim.GetParent());
553 Если (v == UsdGeomTokens->invisible)
554   Возвращает v
558 Если (*query)
559   Вызывает query->Get(&v, owner->GetTime())
561 Возвращает v
```

<a id="sym-787923"></a>

## UsdImaging_VisStrategy::ComputeVisibility

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 566 · function

```
value_type UsdImaging_VisStrategy::ComputeVisibility(UsdPrim const & prim,UsdTimeCode time)
```

AST · строки 566–569

```
568 Возвращает UsdGeomImageable(prim).ComputeVisibility(time)
```

<a id="sym-787924"></a>

## UsdImaging_PurposeStrategy::MakeDefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 588 · function

```
value_type UsdImaging_PurposeStrategy::MakeDefault()
```

Возвращает результат value_type с аргументами UsdGeomTokens->default_, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 588–591

```
590 Возвращает value_type(UsdGeomTokens->default_, false)
```

<a id="sym-787925"></a>

## UsdImaging_PurposeStrategy::MakeQuery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 594 · function

```
query_type UsdImaging_PurposeStrategy::MakeQuery(UsdPrim const & prim,bool *)
```

AST · строки 594–599

```
595 Если (const UsdGeomImageable im = UsdGeomImageable(prim))
596   Возвращает query_type(im.GetPurposeAttr())
598 Возвращает query_type()
```

<a id="sym-787926"></a>

## UsdImaging_PurposeStrategy::Compute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 603 · function

```
value_type UsdImaging_PurposeStrategy::Compute(UsdImaging_PurposeCache const * owner,UsdPrim const & prim,query_type const * query)
```

AST · строки 603–635

```
610 Если (!*query)
611   Возвращает *(owner->_GetValue(prim.GetParent()))
615 Если (query->HasAuthoredValue())
616   Объявляет — value_type info;
617   Вызывает query->Get(&info.purpose)
618   Записывает в info.isInheritable значение true
619   Возвращает info
625 Объявляет — const value_type *v = owner->_GetValue(prim.GetParent());
626 Если (v->isInheritable)
627   Возвращает *v
632 Объявляет — value_type info;
633 Вызывает query->Get(&info.purpose)
634 Возвращает info
```

<a id="sym-787927"></a>

## UsdImaging_PurposeStrategy::ComputePurposeInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 639 · function

```
value_type UsdImaging_PurposeStrategy::ComputePurposeInfo(UsdPrim const & prim)
```

AST · строки 639–642

```
641 Возвращает UsdGeomImageable(prim).ComputePurposeInfo()
```

<a id="sym-787928"></a>

## UsdImaging_MaterialBindingImplData::UsdImaging_MaterialBindingImplData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 659 · function

```
UsdImaging_MaterialBindingImplData::UsdImaging_MaterialBindingImplData(const TfToken & materialPurpose)
```

AST · строки 659–661

```
659 Инициализирует — : _materialPurpose(materialPurpose)
661 Пустое тело функции.
```

<a id="sym-787929"></a>

## UsdImaging_MaterialBindingImplData::~UsdImaging_MaterialBindingImplData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 665 · function

```
UsdImaging_MaterialBindingImplData::~UsdImaging_MaterialBindingImplData()
```

Передаёт управление ClearCaches без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 665–667

```
666 Вызывает ClearCaches()
```

<a id="sym-787930"></a>

## UsdImaging_MaterialBindingImplData::GetMaterialPurpose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 670 · function

```
const TfToken & UsdImaging_MaterialBindingImplData::GetMaterialPurpose() const
```

Границы Ctags · строки 670–672

```
671 Возвращает _materialPurpose
```

<a id="sym-787931"></a>

## UsdImaging_MaterialBindingImplData::GetBindingsCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 676 · function

```
UsdShadeMaterialBindingAPI::BindingsCache & UsdImaging_MaterialBindingImplData::GetBindingsCache()
```

Границы Ctags · строки 676–677

```
677 Возвращает _bindingsCache
```

<a id="sym-787932"></a>

## UsdImaging_MaterialBindingImplData::GetCollectionQueryCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 681 · function

```
UsdShadeMaterialBindingAPI::CollectionQueryCache & UsdImaging_MaterialBindingImplData::GetCollectionQueryCache()
```

Границы Ctags · строки 681–682

```
682 Возвращает _collQueryCache
```

<a id="sym-787933"></a>

## UsdImaging_MaterialBindingImplData::ClearCaches

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 685 · prototype

```
void UsdImaging_MaterialBindingImplData::ClearCaches()
```

Комментарий исходника

```
Clears all of the held caches.
```

<a id="sym-787934"></a>

## UsdImaging_MaterialStrategy::ValueMightBeTimeVarying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 712 · function

```
bool UsdImaging_MaterialStrategy::ValueMightBeTimeVarying()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 712–712

```
712 Возвращает false
```

<a id="sym-787935"></a>

## UsdImaging_MaterialStrategy::MakeDefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 714 · function

```
value_type UsdImaging_MaterialStrategy::MakeDefault()
```

Возвращает результат SdfPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 714–714

```
714 Возвращает SdfPath()
```

<a id="sym-787936"></a>

## UsdImaging_MaterialStrategy::MakeQuery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 717 · function

```
query_type UsdImaging_MaterialStrategy::MakeQuery(UsdPrim const & prim,ImplData * implData)
```

AST · строки 717–738

```
721 Объявляет — UsdRelationship bindingRel;
722 Объявляет — UsdShadeMaterial materialPrim = UsdShadeMaterialBindingAPI(prim).ComputeBoundMaterial( &implData->GetBindingsCache(), &implData->GetCollectionQueryCache(), implData->GetMaterialPurpose(), &bindingRel, true /*supportLegacyBindings*/);
730 Если (materialPrim)
731   Возвращает materialPrim.GetPath()
734 Объявляет — const SdfPath targetPath = UsdShadeMaterialBindingAPI::GetResolvedTargetPathFromBindingRel( bindingRel);
737 Возвращает targetPath
```

<a id="sym-787937"></a>

## UsdImaging_MaterialStrategy::Compute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 742 · function

```
value_type UsdImaging_MaterialStrategy::Compute(UsdImaging_MaterialBindingCache const * owner,UsdPrim const & prim,query_type const * query)
```

AST · строки 742–757

```
746 Вызывает TF_DEBUG(USDIMAGING_SHADERS).Msg("Looking for \"preview\" material " "binding for %s\n", prim.GetPath().GetText())
756 Возвращает *query
```

<a id="sym-787938"></a>

## UsdImaging_MaterialStrategy::ComputeMaterialPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 761 · function

```
value_type UsdImaging_MaterialStrategy::ComputeMaterialPath(UsdPrim const & prim,ImplData * implData)
```

AST · строки 761–778

```
764 Объявляет — UsdRelationship bindingRel;
765 Вызывает UsdShadeMaterialBindingAPI(prim).ComputeBoundMaterial( &implData->GetBindingsCache(), &implData->GetCollectionQueryCache(), implData->GetMaterialPurpose(), &bindingRel)
771 Объявляет — const SdfPath targetPath = UsdShadeMaterialBindingAPI::GetResolvedTargetPathFromBindingRel( bindingRel);
774 Если (!targetPath.IsEmpty())
775   Возвращает targetPath
777 Возвращает value_type()
```

<a id="sym-787939"></a>

## UsdImaging_DrawModeStrategy::ValueMightBeTimeVarying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 801 · function

```
bool UsdImaging_DrawModeStrategy::ValueMightBeTimeVarying()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 801–801

```
801 Возвращает false
```

<a id="sym-787940"></a>

## UsdImaging_DrawModeStrategy::MakeDefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 803 · function

```
value_type UsdImaging_DrawModeStrategy::MakeDefault()
```

AST · строки 803–803

```
803 Возвращает UsdGeomTokens->default_
```

<a id="sym-787941"></a>

## UsdImaging_DrawModeStrategy::MakeQuery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 806 · function

```
query_type UsdImaging_DrawModeStrategy::MakeQuery(UsdPrim const & prim,bool *)
```

AST · строки 806–811

```
807 Если (const UsdGeomModelAPI modelApi = UsdGeomModelAPI(prim))
808   Возвращает query_type(modelApi.GetModelDrawModeAttr())
810 Возвращает query_type()
```

<a id="sym-787942"></a>

## UsdImaging_DrawModeStrategy::Compute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 815 · function

```
value_type UsdImaging_DrawModeStrategy::Compute(UsdImaging_DrawModeCache const * owner,UsdPrim const & prim,query_type const * query)
```

AST · строки 815–835

```
823 Объявляет — value_type v = UsdGeomTokens->inherited;
824 Если (*query)
825   Вызывает query->Get(&v)
827 Если (v != UsdGeomTokens->inherited)
828   Возвращает v
830 Записывает в v значение *owner->_GetValue(prim.GetParent())
831 Если (v == UsdGeomTokens->inherited)
832   Возвращает UsdGeomTokens->default_
834 Возвращает v
```

<a id="sym-787943"></a>

## UsdImaging_DrawModeStrategy::ComputeDrawMode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 839 · function

```
value_type UsdImaging_DrawModeStrategy::ComputeDrawMode(UsdPrim const & prim)
```

AST · строки 839–842

```
841 Возвращает UsdGeomModelAPI(prim).ComputeModelDrawMode()
```

<a id="sym-787944"></a>

## UsdImaging_PointInstancerIndicesStrategy::ValueMightBeTimeVarying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 877 · function

```
bool UsdImaging_PointInstancerIndicesStrategy::ValueMightBeTimeVarying()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 877–877

```
877 Возвращает true
```

<a id="sym-787945"></a>

## UsdImaging_PointInstancerIndicesStrategy::MakeDefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 879 · function

```
value_type UsdImaging_PointInstancerIndicesStrategy::MakeDefault()
```

Возвращает результат value_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 879–879

```
879 Возвращает value_type()
```

<a id="sym-787946"></a>

## UsdImaging_PointInstancerIndicesStrategy::MakeQuery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 882 · function

```
query_type UsdImaging_PointInstancerIndicesStrategy::MakeQuery(UsdPrim const & prim,bool *)
```

AST · строки 882–884

```
883 Возвращает 0
```

<a id="sym-787947"></a>

## UsdImaging_PointInstancerIndicesStrategy::Compute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 888 · function

```
value_type UsdImaging_PointInstancerIndicesStrategy::Compute(UsdImaging_PointInstancerIndicesCache const * owner,UsdPrim const & prim,query_type const * query)
```

AST · строки 888–893

```
892 Возвращает ComputePerPrototypeIndices(prim, owner->GetTime())
```

<a id="sym-787948"></a>

## UsdImaging_PointInstancerIndicesStrategy::ComputePerPrototypeIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 897 · function

```
value_type UsdImaging_PointInstancerIndicesStrategy::ComputePerPrototypeIndices(UsdPrim const & prim,UsdTimeCode time)
```

AST · строки 897–923

```
899 Объявляет — value_type v;
901 Объявляет — UsdGeomPointInstancer pi(prim);
902 Объявляет — VtIntArray protoIndices;
903 Если (!pi.GetProtoIndicesAttr().Get(&protoIndices, time))
904   Вызывает TF_WARN("Failed to read point instancer protoIndices")
905   Возвращает v
908 Объявляет — std::vector<bool> mask = pi.ComputeMaskAtTime(time);
910 Цикл — for (size_t instanceId = 0; instanceId < protoIndices.size(); ++instanceId)
911   Объявляет — size_t protoIndex = protoIndices.AsConst()[instanceId];
913   Если (protoIndex >= v.size())
914     Вызывает v.resize(protoIndex + 1)
917   Если (mask.size() == 0 || mask[instanceId])
918     Вызывает v[protoIndex].push_back(instanceId)
922 Возвращает v
```

<a id="sym-787949"></a>

## UsdImaging_CoordSysBindingStrategy::ValueMightBeTimeVarying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 955 · function

```
bool UsdImaging_CoordSysBindingStrategy::ValueMightBeTimeVarying()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 955–955

```
955 Возвращает false
```

<a id="sym-787950"></a>

## UsdImaging_CoordSysBindingStrategy::MakeDefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 958 · function

```
value_type UsdImaging_CoordSysBindingStrategy::MakeDefault()
```

Возвращает результат value_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 958–960

```
959 Возвращает value_type()
```

<a id="sym-787951"></a>

## UsdImaging_CoordSysBindingStrategy::MakeQuery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 963 · function

```
query_type UsdImaging_CoordSysBindingStrategy::MakeQuery(UsdPrim const & prim,bool *)
```

AST · строки 963–965

```
964 Возвращает 0
```

<a id="sym-787952"></a>

## UsdImaging_CoordSysBindingStrategy::Compute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 969 · function

```
value_type UsdImaging_CoordSysBindingStrategy::Compute(UsdImaging_CoordSysBindingCache const * owner,UsdPrim const & prim,query_type const * query)
```

AST · строки 969–1033

```
973 Объявляет — value_type v;
976 Если (UsdPrim parentPrim = prim.GetParent())
977   Записывает в v значение *owner->_GetValue(parentPrim)
980 Объявляет — auto _IterateLocalBindings = [&prim](const UsdBindingVec &localBindings, SdfPathVector &hdIds, UsdBindingVec &usdBindings) { for (const UsdShadeCoordSysAPI::Binding &binding : localBindings) { if (!prim.GetStage()->GetPrimAtPath( binding.coordSysPrimPath).IsValid()) { // The target xform prim does not exist, so ignore this // coord sys binding. TF_WARN("UsdImaging: Ignore coordinate system binding to " "non-existent prim <%s>\n", binding.coordSysPrimPath.GetText()); continue; } bool found = false; for (size_t id = 0, n = hdIds.size(); id < n; ++id) { if (usdBindings[id].name == binding.name) { // Found an override -- replace this binding. usdBindings[id] = binding; hdIds[id] = binding.bindingRelPath; found = true; break; } } if (!found) { // New binding, so append. usdBindings.push_back(binding); hdIds.push_back(binding.bindingRelPath); } } };
1012 Объявляет — UsdShadeCoordSysAPI coordSysAPI = UsdShadeCoordSysAPI(prim, TfToken("noop"));
1014 Объявляет — bool hasLocalBindings = coordSysAPI.HasLocalBindings();
1015 Объявляет — UsdBindingVec localBindings = coordSysAPI.GetLocalBindings();
1018 Если (hasLocalBindings && !localBindings.empty())
1019   Объявляет — SdfPathVector hdIds;
1020   Объявляет — UsdBindingVec usdBindings;
1021   Если (v.idVecPtr)
1022     Записывает в hdIds значение *v.idVecPtr
1024   Если (v.usdBindingVecPtr)
1025     Записывает в usdBindings значение *v.usdBindingVecPtr
1027   Вызывает _IterateLocalBindings(localBindings, hdIds, usdBindings)
1028   Вызывает v.idVecPtr.reset(new SdfPathVector(std::move(hdIds)))
1029   Вызывает v.usdBindingVecPtr.reset(new UsdBindingVec(std::move(usdBindings)))
1032 Возвращает v
```

<a id="sym-787953"></a>

## UsdImaging_CoordSysBindingStrategy::Compute::__anonedc4b34e0102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 981 · function

```
UsdImaging_CoordSysBindingStrategy::Compute::__anonedc4b34e0102(const UsdBindingVec &localBindings, SdfPathVector &hdIds, UsdBindingVec &usdBindings)
```

Лямбда AST · строки 981–1008

```
980 Захват лямбды — [&prim]
982 Перебор — for (const UsdShadeCoordSysAPI::Binding &binding : localBindings)
983   Если (!prim.GetStage()->GetPrimAtPath( binding.coordSysPrimPath).IsValid())
987     Вызывает TF_WARN("UsdImaging: Ignore coordinate system binding to " "non-existent prim <%s>\n", binding.coordSysPrimPath.GetText())
990     Переходит к следующей итерации — continue;
992   Объявляет — bool found = false;
993   Цикл — for (size_t id = 0, n = hdIds.size(); id < n; ++id)
994     Если (usdBindings[id].name == binding.name)
996       Записывает в usdBindings[id] значение binding
997       Записывает в hdIds[id] значение binding.bindingRelPath
998       Записывает в found значение true
999       Выходит из ближайшего цикла или switch — break;
1002   Если (!found)
1004     Вызывает usdBindings.push_back(binding)
1005     Вызывает hdIds.push_back(binding.bindingRelPath)
```

<a id="sym-787954"></a>

## UsdImaging_NonlinearSampleCountStrategy::ValueMightBeTimeVarying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 1061 · function

```
bool UsdImaging_NonlinearSampleCountStrategy::ValueMightBeTimeVarying()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1061–1061

```
1061 Возвращает true
```

<a id="sym-787955"></a>

## UsdImaging_NonlinearSampleCountStrategy::MakeDefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 1064 · function

```
value_type UsdImaging_NonlinearSampleCountStrategy::MakeDefault()
```

AST · строки 1064–1066

```
1065 Возвращает invalidValue
```

<a id="sym-787956"></a>

## UsdImaging_NonlinearSampleCountStrategy::MakeQuery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 1069 · function

```
query_type UsdImaging_NonlinearSampleCountStrategy::MakeQuery(UsdPrim const & prim,bool *)
```

AST · строки 1069–1074

```
1070 Если (const UsdGeomMotionAPI motionAPI = UsdGeomMotionAPI(prim))
1071   Возвращает query_type(motionAPI.GetNonlinearSampleCountAttr())
1073 Возвращает query_type()
```

<a id="sym-787957"></a>

## UsdImaging_NonlinearSampleCountStrategy::Compute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 1078 · function

```
value_type UsdImaging_NonlinearSampleCountStrategy::Compute(UsdImaging_NonlinearSampleCountCache const * owner,UsdPrim const & prim,query_type const * query)
```

AST · строки 1078–1090

```
1082 Если (query->HasAuthoredValue())
1083   Объявляет — int value;
1084   Если (query->Get(&value, owner->GetTime()))
1085     Возвращает value
1089 Возвращает *owner->_GetValue(prim.GetParent())
```

<a id="sym-787958"></a>

## UsdImaging_NonlinearSampleCountStrategy::ComputeNonlinearSampleCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 1094 · function

```
value_type UsdImaging_NonlinearSampleCountStrategy::ComputeNonlinearSampleCount(UsdPrim const & prim,UsdTimeCode time)
```

AST · строки 1094–1097

```
1096 Возвращает UsdGeomMotionAPI(prim).ComputeNonlinearSampleCount(time)
```

<a id="sym-787959"></a>

## UsdImaging_BlurScaleStrategy::ValueMightBeTimeVarying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 1128 · function

```
bool UsdImaging_BlurScaleStrategy::ValueMightBeTimeVarying()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1128–1128

```
1128 Возвращает true
```

<a id="sym-787960"></a>

## UsdImaging_BlurScaleStrategy::MakeDefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 1131 · function

```
value_type UsdImaging_BlurScaleStrategy::MakeDefault()
```

AST · строки 1131–1133

```
1132 Возвращает invalidValue
```

<a id="sym-787961"></a>

## UsdImaging_BlurScaleStrategy::MakeQuery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 1136 · function

```
query_type UsdImaging_BlurScaleStrategy::MakeQuery(UsdPrim const & prim,bool *)
```

AST · строки 1136–1141

```
1137 Если (const UsdGeomMotionAPI motionAPI = UsdGeomMotionAPI(prim))
1138   Возвращает query_type(motionAPI.GetMotionBlurScaleAttr())
1140 Возвращает query_type()
```

<a id="sym-787962"></a>

## UsdImaging_BlurScaleStrategy::Compute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 1145 · function

```
value_type UsdImaging_BlurScaleStrategy::Compute(UsdImaging_BlurScaleCache const * owner,UsdPrim const & prim,query_type const * query)
```

AST · строки 1145–1157

```
1149 Если (query->HasAuthoredValue())
1150   Объявляет — float value;
1151   Если (query->Get(&value, owner->GetTime()))
1152     Возвращает { value, true }
1156 Возвращает *owner->_GetValue(prim.GetParent())
```

<a id="sym-787963"></a>

## UsdImaging_BlurScaleStrategy::ComputeBlurScale

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 1161 · function

```
value_type UsdImaging_BlurScaleStrategy::ComputeBlurScale(UsdPrim const & prim,UsdTimeCode time)
```

AST · строки 1161–1164

```
1163 Возвращает { UsdGeomMotionAPI(prim).ComputeMotionBlurScale(time), true }
```

<a id="sym-787964"></a>

## UsdImaging_InheritedPrimvarStrategy::ValueMightBeTimeVarying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 1193 · function

```
bool UsdImaging_InheritedPrimvarStrategy::ValueMightBeTimeVarying()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1193–1193

```
1193 Возвращает false
```

<a id="sym-787965"></a>

## UsdImaging_InheritedPrimvarStrategy::MakeDefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 1196 · function

```
value_type UsdImaging_InheritedPrimvarStrategy::MakeDefault()
```

Возвращает результат value_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1196–1198

```
1197 Возвращает value_type()
```

<a id="sym-787966"></a>

## UsdImaging_InheritedPrimvarStrategy::MakeQuery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 1201 · function

```
query_type UsdImaging_InheritedPrimvarStrategy::MakeQuery(UsdPrim const & prim,bool *)
```

AST · строки 1201–1203

```
1202 Возвращает query_type(UsdGeomPrimvarsAPI(prim))
```

<a id="sym-787967"></a>

## UsdImaging_InheritedPrimvarStrategy::Compute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/resolvedAttributeCache.h, строка 1206 · function

```
value_type UsdImaging_InheritedPrimvarStrategy::Compute(UsdImaging_InheritedPrimvarCache const * owner,UsdPrim const & prim,query_type const * query)
```

AST · строки 1206–1233

```
1210 Объявляет — value_type v;
1211 Если (*query)
1213   Если (UsdPrim parentPrim = prim.GetParent())
1214     Записывает в v значение *owner->_GetValue(parentPrim)
1217   Объявляет — std::vector<UsdGeomPrimvar> primvars = query->FindIncrementallyInheritablePrimvars( v ? v->primvars : std::vector<UsdGeomPrimvar>());
1220   Если (!primvars.empty())
1221     Записывает в v значение std::make_shared<PrimvarRecord>()
1222     Записывает в v->primvars значение std::move(primvars)
1223     Записывает в v->variable значение false
1224     Перебор — for (UsdGeomPrimvar const& pv : v->primvars)
1225       Если (pv.ValueMightBeTimeVarying())
1226         Записывает в v->variable значение true
1227         Выходит из ближайшего цикла или switch — break;
1232 Возвращает v
```

<a id="sym-787968"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rootOverridesSceneIndex.h, строка 16 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_REF_PTRS(UsdImagingRootOverridesSceneIndex)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-787969"></a>

## UsdImagingRootOverridesSceneIndex::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rootOverridesSceneIndex.h, строка 34 · prototype

```
USDIMAGING_API UsdImagingRootOverridesSceneIndexRefPtr UsdImagingRootOverridesSceneIndex::New(HdSceneIndexBaseRefPtr const & inputSceneIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-787970"></a>

## UsdImagingRootOverridesSceneIndex::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rootOverridesSceneIndex.h, строка 37 · prototype

```
USDIMAGING_API HdSceneIndexPrim UsdImagingRootOverridesSceneIndex::GetPrim(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787971"></a>

## UsdImagingRootOverridesSceneIndex::GetChildPrimPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rootOverridesSceneIndex.h, строка 40 · prototype

```
USDIMAGING_API SdfPathVector UsdImagingRootOverridesSceneIndex::GetChildPrimPaths(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787972"></a>

## UsdImagingRootOverridesSceneIndex::SetRootTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rootOverridesSceneIndex.h, строка 43 · prototype

```
USDIMAGING_API void UsdImagingRootOverridesSceneIndex::SetRootTransform(const GfMatrix4d &)
```

Реализация для этой записи пока не установлена.

<a id="sym-787973"></a>

## UsdImagingRootOverridesSceneIndex::GetRootTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rootOverridesSceneIndex.h, строка 46 · prototype

```
USDIMAGING_API const GfMatrix4d & UsdImagingRootOverridesSceneIndex::GetRootTransform() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787974"></a>

## UsdImagingRootOverridesSceneIndex::SetRootVisibility

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rootOverridesSceneIndex.h, строка 49 · prototype

```
USDIMAGING_API void UsdImagingRootOverridesSceneIndex::SetRootVisibility(bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-787975"></a>

## UsdImagingRootOverridesSceneIndex::GetRootVisibility

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rootOverridesSceneIndex.h, строка 52 · prototype

```
USDIMAGING_API const bool UsdImagingRootOverridesSceneIndex::GetRootVisibility() const
```

Реализация для этой записи пока не установлена.

<a id="sym-787976"></a>

## UsdImagingRootOverridesSceneIndex::_PrimsAdded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rootOverridesSceneIndex.h, строка 55 · prototype

```
void UsdImagingRootOverridesSceneIndex::_PrimsAdded(const HdSceneIndexBase &,const HdSceneIndexObserver::AddedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787977"></a>

## UsdImagingRootOverridesSceneIndex::_PrimsDirtied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rootOverridesSceneIndex.h, строка 58 · prototype

```
void UsdImagingRootOverridesSceneIndex::_PrimsDirtied(const HdSceneIndexBase &,const HdSceneIndexObserver::DirtiedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787978"></a>

## UsdImagingRootOverridesSceneIndex::_PrimsRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rootOverridesSceneIndex.h, строка 61 · prototype

```
void UsdImagingRootOverridesSceneIndex::_PrimsRemoved(const HdSceneIndexBase &,const HdSceneIndexObserver::RemovedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-787979"></a>

## UsdImagingRootOverridesSceneIndex::UsdImagingRootOverridesSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/rootOverridesSceneIndex.h, строка 65 · prototype

```
UsdImagingRootOverridesSceneIndex::UsdImagingRootOverridesSceneIndex(HdSceneIndexBaseRefPtr const & inputSceneIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-787980"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/sceneIndexPlugin.h, строка 23 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_REF_PTRS(HdSceneIndexBase)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-787981"></a>

## UsdImagingSceneIndexPlugin::AppendSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/sceneIndexPlugin.h, строка 55 · prototype

```
HdSceneIndexBaseRefPtr UsdImagingSceneIndexPlugin::AppendSceneIndex(HdSceneIndexBaseRefPtr const & inputScene)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-787982"></a>

## UsdImagingSceneIndexPlugin::FlattenedDataSourceProviders

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/sceneIndexPlugin.h, строка 67 · prototype

```
USDIMAGING_API HdContainerDataSourceHandle UsdImagingSceneIndexPlugin::FlattenedDataSourceProviders()
```

Реализация для этой записи пока не установлена.

<a id="sym-787983"></a>

## UsdImagingSceneIndexPlugin::InstanceDataSourceNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/sceneIndexPlugin.h, строка 83 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingSceneIndexPlugin::InstanceDataSourceNames()
```

Реализация для этой записи пока не установлена.

<a id="sym-787984"></a>

## UsdImagingSceneIndexPlugin::ProxyPathTranslationDataSourceNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/sceneIndexPlugin.h, строка 92 · prototype

```
USDIMAGING_API TfTokenVector UsdImagingSceneIndexPlugin::ProxyPathTranslationDataSourceNames()
```

Реализация для этой записи пока не установлена.

<a id="sym-787985"></a>

## UsdImagingSceneIndexPlugin::~UsdImagingSceneIndexPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/sceneIndexPlugin.h, строка 95 · prototype

```
USDIMAGING_API UsdImagingSceneIndexPlugin::~UsdImagingSceneIndexPlugin()
```

Реализация для этой записи пока не установлена.

<a id="sym-787986"></a>

## UsdImagingSceneIndexPlugin::FactoryBase::Create

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/sceneIndexPlugin.h, строка 100 · prototype

```
UsdImagingSceneIndexPluginUniquePtr UsdImagingSceneIndexPlugin::FactoryBase::Create()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-787987"></a>

## UsdImagingSceneIndexPlugin::FactoryBase::~FactoryBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/sceneIndexPlugin.h, строка 103 · prototype

```
USDIMAGING_API UsdImagingSceneIndexPlugin::FactoryBase::~FactoryBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-787988"></a>

## UsdImagingSceneIndexPlugin::Factory::Create

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/sceneIndexPlugin.h, строка 110 · function

```
UsdImagingSceneIndexPluginUniquePtr UsdImagingSceneIndexPlugin::Factory::Create()
```

AST · строки 110–112

```
111 Возвращает std::make_unique<T>()
```

<a id="sym-787989"></a>

## UsdImagingSceneIndexPlugin::Define

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/sceneIndexPlugin.h, строка 120 · function

```
void UsdImagingSceneIndexPlugin::Define()
```

AST · строки 120–124

```
122 Вызывает TfType::Define<T, TfType::Bases<UsdImagingSceneIndexPlugin>>() .template SetFactory<Factory<T>>()
```

<a id="sym-787990"></a>

## UsdImagingSceneIndexPlugin::GetAllSceneIndexPlugins

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/sceneIndexPlugin.h, строка 128 · prototype

```
std::vector<UsdImagingSceneIndexPluginUniquePtr> UsdImagingSceneIndexPlugin::GetAllSceneIndexPlugins()
```

Реализация для этой записи пока не установлена.

<a id="sym-787991"></a>

## UsdImagingSceneIndexPrimAdapter::UsdImagingSceneIndexPrimAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/sceneIndexPrimAdapter.h, строка 33 · prototype

```
USDIMAGING_API UsdImagingSceneIndexPrimAdapter::UsdImagingSceneIndexPrimAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-787992"></a>

## UsdImagingSceneIndexPrimAdapter::~UsdImagingSceneIndexPrimAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/sceneIndexPrimAdapter.h, строка 36 · prototype

```
USDIMAGING_API UsdImagingSceneIndexPrimAdapter::~UsdImagingSceneIndexPrimAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-787993"></a>

## UsdImagingSceneIndexPrimAdapter::GetImagingSubprims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/sceneIndexPrimAdapter.h, строка 42 · prototype

```
TfTokenVector UsdImagingSceneIndexPrimAdapter::GetImagingSubprims(UsdPrim const & prim)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-787994"></a>

## UsdImagingSceneIndexPrimAdapter::GetImagingSubprimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/sceneIndexPrimAdapter.h, строка 44 · prototype

```
TfToken UsdImagingSceneIndexPrimAdapter::GetImagingSubprimType(UsdPrim const & prim,TfToken const & subprim)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-787995"></a>

## UsdImagingSceneIndexPrimAdapter::GetImagingSubprimData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/sceneIndexPrimAdapter.h, строка 47 · prototype

```
HdContainerDataSourceHandle UsdImagingSceneIndexPrimAdapter::GetImagingSubprimData(UsdPrim const & prim,TfToken const & subprim,const UsdImagingDataSourceStageGlobals & stageGlobals)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-787996"></a>

## UsdImagingSceneIndexPrimAdapter::InvalidateImagingSubprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/sceneIndexPrimAdapter.h, строка 52 · prototype

```
HdDataSourceLocatorSet UsdImagingSceneIndexPrimAdapter::InvalidateImagingSubprim(UsdPrim const & prim,TfToken const & subprim,TfTokenVector const & properties,UsdImagingPropertyInvalidationType invalidationType)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-787997"></a>

## UsdImagingSceneIndexPrimAdapter::Populate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/sceneIndexPrimAdapter.h, строка 78 · prototype

```
USDIMAGING_API SdfPath UsdImagingSceneIndexPrimAdapter::Populate(UsdPrim const & prim,UsdImagingIndexProxy * index,UsdImagingInstancerContext const * instancerContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-787998"></a>

## UsdImagingSceneIndexPrimAdapter::TrackVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/sceneIndexPrimAdapter.h, строка 84 · prototype

```
USDIMAGING_API void UsdImagingSceneIndexPrimAdapter::TrackVariability(UsdPrim const & prim,SdfPath const & cachePath,HdDirtyBits * timeVaryingBits,UsdImagingInstancerContext const * instancerContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-787999"></a>

## UsdImagingSceneIndexPrimAdapter::UpdateForTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/sceneIndexPrimAdapter.h, строка 91 · prototype

```
USDIMAGING_API void UsdImagingSceneIndexPrimAdapter::UpdateForTime(UsdPrim const & prim,SdfPath const & cachePath,UsdTimeCode time,HdDirtyBits requestedBits,UsdImagingInstancerContext const * instancerContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-788000"></a>

## UsdImagingSceneIndexPrimAdapter::ProcessPropertyChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usdImaging/usdImaging/sceneIndexPrimAdapter.h, строка 99 · prototype

```
USDIMAGING_API HdDirtyBits UsdImagingSceneIndexPrimAdapter::ProcessPropertyChange(UsdPrim const & prim,SdfPath const & cachePath,TfToken const & propertyName)
```

Реализация для этой записи пока не установлена.

