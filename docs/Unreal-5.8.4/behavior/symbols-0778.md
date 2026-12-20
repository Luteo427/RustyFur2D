# Записи 777001–778000

[По модулям](README.md) · [Предыдущий том](symbols-0777.md) · [Следующий том](symbols-0779.md)

<a id="sym-777001"></a>

## PcpLifeboat::PcpLifeboat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 189 · prototype

```
PcpLifeboat::PcpLifeboat()
```

Реализация для этой записи пока не установлена.

<a id="sym-777002"></a>

## PcpLifeboat::~PcpLifeboat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 190 · prototype

```
PcpLifeboat::~PcpLifeboat()
```

Реализация для этой записи пока не установлена.

<a id="sym-777003"></a>

## PcpLifeboat::Retain

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 193 · prototype

```
void PcpLifeboat::Retain(const SdfLayerRefPtr & layer)
```

Комментарий исходника

```
Ensure that \p layer exists until this object is destroyed.
```

<a id="sym-777004"></a>

## PcpLifeboat::Retain

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 196 · prototype

```
void PcpLifeboat::Retain(const PcpLayerStackRefPtr & layerStack)
```

Комментарий исходника

```
Ensure that \p layerStack exists until this object is destroyed.
```

<a id="sym-777005"></a>

## PcpLifeboat::GetLayerStacks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 200 · prototype

```
const std::set<PcpLayerStackRefPtr> & PcpLifeboat::GetLayerStacks() const
```

Комментарий исходника

```
Returns reference to the set of layer stacks currently being held
in the lifeboat.
```

<a id="sym-777006"></a>

## PcpLifeboat::Swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 203 · prototype

```
void PcpLifeboat::Swap(PcpLifeboat & other)
```

Комментарий исходника

```
Swap the contents of this and \p other.
```

<a id="sym-777007"></a>

## PcpChanges::PcpChanges

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 221 · prototype

```
PCP_API PcpChanges::PcpChanges()
```

Реализация для этой записи пока не установлена.

<a id="sym-777008"></a>

## PcpChanges::~PcpChanges

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 222 · prototype

```
PCP_API PcpChanges::~PcpChanges()
```

Реализация для этой записи пока не установлена.

<a id="sym-777009"></a>

## PcpChanges::DidChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 232 · prototype

```
PCP_API void PcpChanges::DidChange(const PcpCache * cache,const SdfLayerChangeListVec & changes)
```

Реализация для этой записи пока не установлена.

<a id="sym-777010"></a>

## PcpChanges::DidMaybeFixSublayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 240 · prototype

```
PCP_API void PcpChanges::DidMaybeFixSublayer(const PcpCache * cache,const SdfLayerHandle & layer,const std::string & assetPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-777011"></a>

## PcpChanges::DidMaybeFixAsset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 247 · prototype

```
PCP_API void PcpChanges::DidMaybeFixAsset(const PcpCache * cache,const PcpSite & site,const SdfLayerHandle & srcLayer,const std::string & assetPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-777012"></a>

## PcpChanges::_DidMuteLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 254 · prototype

```
PCP_API void PcpChanges::_DidMuteLayer(const PcpCache * cache,const std::string & layerId)
```

Реализация для этой записи пока не установлена.

<a id="sym-777013"></a>

## PcpChanges::_DidUnmuteLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 258 · prototype

```
PCP_API void PcpChanges::_DidUnmuteLayer(const PcpCache * cache,const std::string & layerId)
```

Реализация для этой записи пока не установлена.

<a id="sym-777014"></a>

## PcpChanges::DidMuteAndUnmuteLayers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 265 · prototype

```
void PcpChanges::DidMuteAndUnmuteLayers(const PcpCache * cache,const std::vector<std::string> & layersToMute,const std::vector<std::string> & layersToUnmute)
```

Комментарий исходника

```
Sets the list of layers that will ultimately be muted and unmuted for
this round of changes.  This is used as hints for various change
processing methods.  Note that identifiers passed into this function
will be opened and placed in the lifeboat associated with this
PcpChanges object.
```

<a id="sym-777015"></a>

## PcpChanges::DidChangeSignificantly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 274 · prototype

```
PCP_API void PcpChanges::DidChangeSignificantly(const PcpCache * cache,const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-777016"></a>

## PcpChanges::DidChangeSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 287 · prototype

```
PCP_API void PcpChanges::DidChangeSpecs(const PcpCache * cache,const SdfPath & path,const SdfLayerHandle & changedLayer,const SdfPath & changedPath,ChangeSpecsType changeType)
```

Реализация для этой записи пока не установлена.

<a id="sym-777017"></a>

## PcpChanges::DidChangeSpecStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 294 · prototype

```
PCP_API void PcpChanges::DidChangeSpecStack(const PcpCache * cache,const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-777018"></a>

## PcpChanges::DidChangeTargets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 299 · prototype

```
PCP_API void PcpChanges::DidChangeTargets(const PcpCache * cache,const SdfPath & path,PcpCacheChanges::TargetType targetType)
```

Реализация для этой записи пока не установлена.

<a id="sym-777019"></a>

## PcpChanges::DidChangePaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 308 · prototype

```
PCP_API void PcpChanges::DidChangePaths(const PcpCache * cache,const SdfPath & oldPath,const SdfPath & newPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-777020"></a>

## PcpChanges::DidDestroyCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 313 · prototype

```
PCP_API void PcpChanges::DidDestroyCache(const PcpCache * cache)
```

Реализация для этой записи пока не установлена.

<a id="sym-777021"></a>

## PcpChanges::DidChangeAssetResolver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 320 · prototype

```
PCP_API void PcpChanges::DidChangeAssetResolver(const PcpCache * cache)
```

Реализация для этой записи пока не установлена.

<a id="sym-777022"></a>

## PcpChanges::Swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 324 · prototype

```
PCP_API void PcpChanges::Swap(PcpChanges & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-777023"></a>

## PcpChanges::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 328 · prototype

```
PCP_API bool PcpChanges::IsEmpty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777024"></a>

## PcpChanges::GetLayerStackChanges

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 336 · prototype

```
PCP_API const LayerStackChanges & PcpChanges::GetLayerStackChanges() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777025"></a>

## PcpChanges::GetCacheChanges

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 340 · prototype

```
PCP_API const CacheChanges & PcpChanges::GetCacheChanges() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777026"></a>

## PcpChanges::GetLifeboat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 347 · prototype

```
PCP_API const PcpLifeboat & PcpChanges::GetLifeboat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777027"></a>

## PcpChanges::Apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 351 · prototype

```
PCP_API void PcpChanges::Apply() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777028"></a>

## PcpChanges::FindSiteDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 359 · prototype

```
PCP_API PcpDependencyVector PcpChanges::FindSiteDependencies(const PcpCache * cache,const SdfLayerHandle & siteLayer,const SdfPath & sitePath,PcpDependencyFlags depMask,bool recurseOnSite,bool recurseOnIndex,bool filterForExistingCachesOnly) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777029"></a>

## PcpChanges::FindAllLayerStacksUsingLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 373 · prototype

```
PCP_API const PcpLayerStackPtrVector & PcpChanges::FindAllLayerStacksUsingLayer(const PcpCache * cache,const SdfLayerHandle & layer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777030"></a>

## PcpChanges::_GetLayerStackChanges

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 382 · prototype

```
PcpLayerStackChanges & PcpChanges::_GetLayerStackChanges(const PcpLayerStackPtr &)
```

Комментарий исходника

```
Returns the PcpLayerStackChanges for the given layer stack.
```

<a id="sym-777031"></a>

## PcpChanges::_GetCacheChanges

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 385 · prototype

```
PcpCacheChanges & PcpChanges::_GetCacheChanges(const PcpCache * cache)
```

Комментарий исходника

```
Returns the PcpCacheChanges for the given cache.
```

<a id="sym-777032"></a>

## PcpChanges::_GetRenameChanges

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 388 · prototype

```
_PathEditMap & PcpChanges::_GetRenameChanges(const PcpCache * cache)
```

Комментарий исходника

```
Returns the _PathEditMap for the given cache.
```

<a id="sym-777033"></a>

## PcpChanges::_Optimize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 392 · prototype

```
void PcpChanges::_Optimize() const
```

Комментарий исходника

```
Optimize the changes.
```

<a id="sym-777034"></a>

## PcpChanges::_Optimize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 395 · prototype

```
void PcpChanges::_Optimize()
```

Комментарий исходника

```
Optimize the changes.
```

<a id="sym-777035"></a>

## PcpChanges::_Optimize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 398 · prototype

```
void PcpChanges::_Optimize(PcpCacheChanges *)
```

Комментарий исходника

```
Optimize the changes for a given cache.
```

<a id="sym-777036"></a>

## PcpChanges::_OptimizePathChanges

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 401 · prototype

```
void PcpChanges::_OptimizePathChanges(const PcpCache * cache,PcpCacheChanges * changes,const _PathEditMap * pathChanges)
```

Комментарий исходника

```
Optimize path changes.
```

<a id="sym-777037"></a>

## PcpChanges::_LoadSublayerForChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 412 · prototype

```
SdfLayerRefPtr PcpChanges::_LoadSublayerForChange(const PcpCache * cache,const SdfLayerHandle & layer,const std::string & sublayerPath,_SublayerChangeType changeType) const
```

Комментарий исходника

```
Helper function for loading a sublayer of \p layer at \p sublayerPath
for processing changes described by \p sublayerChange.
```

<a id="sym-777038"></a>

## PcpChanges::_LoadSublayerForChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 419 · prototype

```
SdfLayerRefPtr PcpChanges::_LoadSublayerForChange(const PcpCache * cache,const std::string & sublayerPath,_SublayerChangeType changeType) const
```

Комментарий исходника

```
Helper function for loading a sublayer at \p sublayerPath
for processing changes described by \p sublayerChange.
```

<a id="sym-777039"></a>

## PcpChanges::_DidChangeSublayerAndLayerStacks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 426 · prototype

```
void PcpChanges::_DidChangeSublayerAndLayerStacks(const PcpCache * cache,const PcpLayerStackPtrVector & stacks,const std::string & sublayerPath,const SdfLayerHandle & sublayer,_SublayerChangeType sublayerChange,std::string * debugSummary)
```

Комментарий исходника

```
Propagates changes to \p sublayer specified by \p sublayerChange to
the dependents of that sublayer.  This includes all layer stacks
that include the sublayer.
```

<a id="sym-777040"></a>

## PcpChanges::_DidChangeSublayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 435 · prototype

```
void PcpChanges::_DidChangeSublayer(const PcpCache * cache,const PcpLayerStackPtrVector & layerStacks,const std::string & sublayerPath,const SdfLayerHandle & sublayer,_SublayerChangeType sublayerChange,std::string * debugSummary,bool * significant)
```

Комментарий исходника

```
Propagates changes to \p sublayer specified by \p sublayerChange to
the dependents of that sublayer.
```

<a id="sym-777041"></a>

## PcpChanges::_DidAddOrRemoveSublayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 445 · prototype

```
void PcpChanges::_DidAddOrRemoveSublayer(const PcpCache * cache,const PcpLayerStackPtrVector & layerStacks,const SdfLayerHandle & layer,const std::string & sublayerPath,_SublayerChangeType sublayerChange,std::string * debugSummary,std::vector<bool> * significant)
```

Комментарий исходника

```
Propagates changes due to the addition/removal of the sublayer
at the given \p sublayerPath to/from the parent \p layer.
```

<a id="sym-777042"></a>

## PcpChanges::_DidChangeLayerStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 454 · prototype

```
void PcpChanges::_DidChangeLayerStack(const PcpCache * cache,const PcpLayerStackPtr & layerStack,bool requiresLayerStackChange,bool requiresLayerStackOffsetsChange,bool requiresSignificantChange)
```

Комментарий исходника

```
Mark the layer stack as having changed.
```

<a id="sym-777043"></a>

## PcpChanges::_DidChangeLayerStackRelocations

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 465 · prototype

```
void PcpChanges::_DidChangeLayerStackRelocations(const PcpCache * cache,const PcpLayerStackPtr & layerStack,std::string * debugSummary)
```

Комментарий исходника

```
Mark the layer stack's relocations as having changed.
Recompute the new relocations, storing the result in the Changes,
so that change-processing can determine which other caches it
needs to invalidate.
```

<a id="sym-777044"></a>

## PcpChanges::_DidChangeLayerStackResolvedPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 472 · prototype

```
void PcpChanges::_DidChangeLayerStackResolvedPath(const PcpCache * cache,const PcpLayerStackPtr & layerStack,bool requiresLayerStackChange,std::string * debugSummary)
```

Комментарий исходника

```
Register changes to any prim indexes in \p caches that are affected
by a change to a layer's resolved path used by \p layerStack.
```

<a id="sym-777045"></a>

## PcpChanges::_DidChangeLayerStackExpressionVariables

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 481 · prototype

```
void PcpChanges::_DidChangeLayerStackExpressionVariables(const PcpCache * cache,const PcpLayerStackPtr & layerStack,std::string * debugSummary)
```

Комментарий исходника

```
Register changes to layer stacks and prim indexes in \p cache that are
affected by a change to a layer's expression variables used by
\p layerStack.
```

<a id="sym-777046"></a>

## PcpChanges::_DidChangeSpecStackInternal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 489 · prototype

```
void PcpChanges::_DidChangeSpecStackInternal(const PcpCache * cache,const SdfPath & path)
```

Комментарий исходника

```
The spec stack for the prim or property index at \p path must be
recomputed due to a change that affects only the internal representation
of the stack and not its contents.
```

<a id="sym-777047"></a>

## PcpChanges::_DidChangeSpecStackAndChildrenInternal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 492 · prototype

```
void PcpChanges::_DidChangeSpecStackAndChildrenInternal(const PcpCache * cache,const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-777048"></a>

## PcpChanges::_ProcessLayerStackAndDependencyChanges

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 498 · prototype

```
void PcpChanges::_ProcessLayerStackAndDependencyChanges(const PcpCache * cache,const PcpLayerStackPtrVector & layerStacks)
```

Комментарий исходника

```
This method is used when processing layer operations.  It ensures that
affected layer stacks and their dependent spec stacks are marked as
changed.
```

<a id="sym-777049"></a>

## PcpChanges::_MarkReferencingSitesAsSignificantlyChanged

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/changes.h, строка 507 · prototype

```
void PcpChanges::_MarkReferencingSitesAsSignificantlyChanged(const PcpCache * cache,const PcpLayerStackPtrVector & layerStacks)
```

Комментарий исходника

```
When muting or unmuting a layer that is being referenced or payloaded,
we need to ensure that all the relevant sites are recomposed.  This
function searches site dependencies of the provided layer stacks and
marks those that are introduced via reference or payload arcs as
significantly changed.
```

<a id="sym-777050"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 54 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_AND_REF_PTRS(PcpLayerStack)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-777051"></a>

## PcpComposeSiteReferences

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 77 · prototype

```
PCP_API void PcpComposeSiteReferences(PcpLayerStackRefPtr const & layerStack,SdfPath const & path,SdfReferenceVector * result,PcpArcInfoVector * info,std::unordered_set<std::string> * exprVarDependencies,PcpErrorVector * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-777052"></a>

## PcpComposeSiteReferences

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 86 · function

```
void PcpComposeSiteReferences(PcpLayerStackRefPtr const & layerStack,SdfPath const & path,SdfReferenceVector * result,PcpArcInfoVector * info)
```

Возвращает результат PcpComposeSiteReferences с аргументами  layerStack, path, result, info, nullptr , nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–94

```
92 Возвращает PcpComposeSiteReferences( layerStack, path, result, info, nullptr , nullptr)
```

<a id="sym-777053"></a>

## PcpComposeSiteReferences

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 97 · function

```
void PcpComposeSiteReferences(PcpNodeRef const & node,SdfReferenceVector * result,PcpArcInfoVector * info,std::unordered_set<std::string> * exprVarDependencies,PcpErrorVector * errors)
```

AST · строки 97–107

```
104 Возвращает PcpComposeSiteReferences( node.GetLayerStack(), node.GetPath(), result, info, exprVarDependencies, errors)
```

<a id="sym-777054"></a>

## PcpComposeSiteReferences

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 110 · function

```
void PcpComposeSiteReferences(PcpNodeRef const & node,SdfReferenceVector * result,PcpArcInfoVector * info)
```

AST · строки 110–117

```
115 Возвращает PcpComposeSiteReferences( node.GetLayerStack(), node.GetPath(), result, info, nullptr, nullptr)
```

<a id="sym-777055"></a>

## PcpComposeSitePayloads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 122 · prototype

```
PCP_API void PcpComposeSitePayloads(PcpLayerStackRefPtr const & layerStack,SdfPath const & path,SdfPayloadVector * result,PcpArcInfoVector * info,std::unordered_set<std::string> * exprVarDependencies,PcpErrorVector * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-777056"></a>

## PcpComposeSitePayloads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 131 · function

```
void PcpComposeSitePayloads(PcpLayerStackRefPtr const & layerStack,SdfPath const & path,SdfPayloadVector * result,PcpArcInfoVector * info)
```

Возвращает результат PcpComposeSitePayloads с аргументами  layerStack, path, result, info, nullptr, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–139

```
137 Возвращает PcpComposeSitePayloads( layerStack, path, result, info, nullptr, nullptr)
```

<a id="sym-777057"></a>

## PcpComposeSitePayloads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 142 · function

```
void PcpComposeSitePayloads(PcpNodeRef const & node,SdfPayloadVector * result,PcpArcInfoVector * info,std::unordered_set<std::string> * exprVarDependencies,PcpErrorVector * errors)
```

AST · строки 142–152

```
149 Возвращает PcpComposeSitePayloads( node.GetLayerStack(), node.GetPath(), result, info, exprVarDependencies, errors)
```

<a id="sym-777058"></a>

## PcpComposeSitePayloads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 155 · function

```
void PcpComposeSitePayloads(PcpNodeRef const & node,SdfPayloadVector * result,PcpArcInfoVector * info)
```

AST · строки 155–162

```
160 Возвращает PcpComposeSitePayloads( node.GetLayerStack(), node.GetPath(), result, info, nullptr, nullptr)
```

<a id="sym-777059"></a>

## PcpComposeSitePermission

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 167 · prototype

```
PCP_API SdfPermission PcpComposeSitePermission(PcpLayerStackRefPtr const & layerStack,SdfPath const & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-777060"></a>

## PcpComposeSitePermission

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 171 · function

```
SdfPermission PcpComposeSitePermission(PcpNodeRef const & node)
```

AST · строки 171–174

```
173 Возвращает PcpComposeSitePermission(node.GetLayerStack(), node.GetPath())
```

<a id="sym-777061"></a>

## PcpComposeSitePrimSites

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 179 · prototype

```
PCP_API void PcpComposeSitePrimSites(PcpLayerStackRefPtr const & layerStack,SdfPath const & path,SdfSiteVector * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-777062"></a>

## PcpComposeSitePrimSites

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 184 · function

```
void PcpComposeSitePrimSites(PcpNodeRef const & node,SdfSiteVector * result)
```

AST · строки 184–188

```
186 Возвращает PcpComposeSitePrimSites( node.GetLayerStack(), node.GetPath(), result)
```

<a id="sym-777063"></a>

## PcpComposeSiteHasSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 193 · prototype

```
PCP_API bool PcpComposeSiteHasSpecs(PcpLayerStackRefPtr const & layerStack,SdfPath const & path,const std::unordered_set<SdfLayerHandle,TfHash> & layersToIgnore)
```

Реализация для этой записи пока не установлена.

<a id="sym-777064"></a>

## PcpComposeSiteHasSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 200 · prototype

```
PCP_API bool PcpComposeSiteHasSpecs(PcpLayerStackRefPtr const & layerStack,SdfPath const & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-777065"></a>

## PcpComposeSiteHasSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 204 · function

```
bool PcpComposeSiteHasSpecs(PcpNodeRef const & node)
```

AST · строки 204–207

```
206 Возвращает PcpComposeSiteHasSpecs(node.GetLayerStack(), node.GetPath())
```

<a id="sym-777066"></a>

## PcpComposeSiteHasPrimSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 211 · function

```
bool PcpComposeSiteHasPrimSpecs(PcpLayerStackRefPtr const & layerStack,SdfPath const & path,const std::unordered_set<SdfLayerHandle,TfHash> & layersToIgnore)
```

Возвращает результат PcpComposeSiteHasSpecs с аргументами layerStack, path, layersToIgnore. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–217

```
216 Возвращает PcpComposeSiteHasSpecs(layerStack, path, layersToIgnore)
```

<a id="sym-777067"></a>

## PcpComposeSiteHasPrimSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 221 · function

```
bool PcpComposeSiteHasPrimSpecs(PcpLayerStackRefPtr const & layerStack,SdfPath const & path)
```

Возвращает результат PcpComposeSiteHasSpecs с аргументами layerStack, path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–225

```
224 Возвращает PcpComposeSiteHasSpecs(layerStack, path)
```

<a id="sym-777068"></a>

## PcpComposeSiteHasPrimSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 229 · function

```
bool PcpComposeSiteHasPrimSpecs(PcpNodeRef const & node)
```

AST · строки 229–232

```
231 Возвращает PcpComposeSiteHasSpecs(node.GetLayerStack(), node.GetPath())
```

<a id="sym-777069"></a>

## PcpComposeSiteHasSymmetry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 237 · prototype

```
PCP_API bool PcpComposeSiteHasSymmetry(PcpLayerStackRefPtr const & layerStack,SdfPath const & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-777070"></a>

## PcpComposeSiteHasSymmetry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 240 · function

```
bool PcpComposeSiteHasSymmetry(PcpNodeRef const & node)
```

AST · строки 240–243

```
242 Возвращает PcpComposeSiteHasSymmetry(node.GetLayerStack(), node.GetPath())
```

<a id="sym-777071"></a>

## PcpComposeSiteHasValueClips

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 248 · prototype

```
PCP_API bool PcpComposeSiteHasValueClips(PcpLayerStackRefPtr const & layerStack,SdfPath const & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-777072"></a>

## PcpComposeSiteHasValueClips

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 252 · function

```
PCP_API bool PcpComposeSiteHasValueClips(PcpNodeRef const & node)
```

AST · строки 252–255

```
254 Возвращает PcpComposeSiteHasValueClips(node.GetLayerStack(), node.GetPath())
```

<a id="sym-777073"></a>

## PcpComposeSiteInherits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 260 · prototype

```
PCP_API void PcpComposeSiteInherits(PcpLayerStackRefPtr const & layerStack,SdfPath const & path,SdfPathVector * result,PcpArcInfoVector * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-777074"></a>

## PcpComposeSiteInherits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 266 · prototype

```
PCP_API void PcpComposeSiteInherits(PcpLayerStackRefPtr const & layerStack,SdfPath const & path,SdfPathVector * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-777075"></a>

## PcpComposeSiteInherits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 270 · function

```
void PcpComposeSiteInherits(PcpNodeRef const & node,SdfPathVector * result)
```

AST · строки 270–273

```
272 Возвращает PcpComposeSiteInherits(node.GetLayerStack(), node.GetPath(), result)
```

<a id="sym-777076"></a>

## PcpComposeSiteSpecializes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 278 · prototype

```
PCP_API void PcpComposeSiteSpecializes(PcpLayerStackRefPtr const & layerStack,SdfPath const & path,SdfPathVector * result,PcpArcInfoVector * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-777077"></a>

## PcpComposeSiteSpecializes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 284 · prototype

```
PCP_API void PcpComposeSiteSpecializes(PcpLayerStackRefPtr const & layerStack,SdfPath const & path,SdfPathVector * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-777078"></a>

## PcpComposeSiteSpecializes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 288 · function

```
void PcpComposeSiteSpecializes(PcpNodeRef const & node,SdfPathVector * result)
```

AST · строки 288–292

```
290 Возвращает PcpComposeSiteSpecializes( node.GetLayerStack(), node.GetPath(), result)
```

<a id="sym-777079"></a>

## PcpComposeSiteVariantSets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 297 · prototype

```
PCP_API void PcpComposeSiteVariantSets(PcpLayerStackRefPtr const & layerStack,SdfPath const & path,std::vector<std::string> * result,PcpArcInfoVector * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-777080"></a>

## PcpComposeSiteVariantSets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 304 · prototype

```
PCP_API void PcpComposeSiteVariantSets(PcpLayerStackRefPtr const & layerStack,SdfPath const & path,std::vector<std::string> * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-777081"></a>

## PcpComposeSiteVariantSets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 308 · function

```
void PcpComposeSiteVariantSets(PcpNodeRef const & node,std::vector<std::string> * result)
```

AST · строки 308–312

```
310 Возвращает PcpComposeSiteVariantSets( node.GetLayerStack(), node.GetPath(), result)
```

<a id="sym-777082"></a>

## PcpComposeSiteVariantSetOptions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 317 · prototype

```
PCP_API void PcpComposeSiteVariantSetOptions(PcpLayerStackRefPtr const & layerStack,SdfPath const & path,std::string const & vsetName,std::set<std::string> * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-777083"></a>

## PcpComposeSiteVariantSetOptions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 322 · function

```
void PcpComposeSiteVariantSetOptions(PcpNodeRef const & node,std::string const & vsetName,std::set<std::string> * result)
```

AST · строки 322–328

```
326 Возвращает PcpComposeSiteVariantSetOptions( node.GetLayerStack(), node.GetPath(), vsetName, result)
```

<a id="sym-777084"></a>

## PcpComposeSiteVariantSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 333 · prototype

```
PCP_API bool PcpComposeSiteVariantSelection(PcpLayerStackRefPtr const & layerStack,SdfPath const & path,std::string const & vsetName,std::string * result,std::unordered_set<std::string> * exprVarDependencies,PcpErrorVector * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-777085"></a>

## PcpComposeSiteVariantSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 342 · function

```
bool PcpComposeSiteVariantSelection(PcpLayerStackRefPtr const & layerStack,SdfPath const & path,std::string const & vsetName,std::string * result)
```

Возвращает результат PcpComposeSiteVariantSelection с аргументами  layerStack, path, vsetName, result, nullptr, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–350

```
348 Возвращает PcpComposeSiteVariantSelection( layerStack, path, vsetName, result, nullptr, nullptr)
```

<a id="sym-777086"></a>

## PcpComposeSiteVariantSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 353 · function

```
bool PcpComposeSiteVariantSelection(PcpNodeRef const & node,std::string const & vsetName,std::string * result)
```

AST · строки 353–359

```
357 Возвращает PcpComposeSiteVariantSelection( node.GetLayerStack(), node.GetPath(), vsetName, result)
```

<a id="sym-777087"></a>

## PcpComposeSiteVariantSelections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 364 · prototype

```
PCP_API void PcpComposeSiteVariantSelections(PcpLayerStackRefPtr const & layerStack,SdfPath const & path,SdfVariantSelectionMap * result,std::unordered_set<std::string> * exprVarDependencies,PcpErrorVector * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-777088"></a>

## PcpComposeSiteVariantSelections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 372 · function

```
void PcpComposeSiteVariantSelections(PcpLayerStackRefPtr const & layerStack,SdfPath const & path,SdfVariantSelectionMap * result)
```

Возвращает результат PcpComposeSiteVariantSelections с аргументами  layerStack, path, result, nullptr, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–379

```
377 Возвращает PcpComposeSiteVariantSelections( layerStack, path, result, nullptr, nullptr)
```

<a id="sym-777089"></a>

## PcpComposeSiteVariantSelections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 382 · function

```
void PcpComposeSiteVariantSelections(PcpNodeRef const & node,SdfVariantSelectionMap * result)
```

AST · строки 382–387

```
385 Возвращает PcpComposeSiteVariantSelections( node.GetLayerStack(), node.GetPath(), result)
```

<a id="sym-777090"></a>

## PcpComposeSiteHasVariantSelections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 391 · prototype

```
PCP_API bool PcpComposeSiteHasVariantSelections(PcpLayerStackRefPtr const & layerStack,SdfPath const & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-777091"></a>

## PcpComposeSiteChildNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/composeSite.h, строка 399 · prototype

```
PCP_API void PcpComposeSiteChildNames(SdfLayerRefPtrVector const & layers,SdfPath const & path,const TfToken & namesField,TfTokenVector * nameOrder,PcpTokenSet * nameSet,const TfToken * orderField=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-777092"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dependency.h, строка 22 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_AND_REF_PTRS(PcpLayerStack)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-777093"></a>

## PcpDependency::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dependency.h, строка 105 · function

```
bool PcpDependency::operator ==(const PcpDependency & rhs) const
```

AST · строки 105–109

```
106 Возвращает indexPath == rhs.indexPath && sitePath == rhs.sitePath && mapFunc == rhs.mapFunc
```

<a id="sym-777094"></a>

## PcpDependency::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dependency.h, строка 110 · function

```
bool PcpDependency::operator !=(const PcpDependency & rhs) const
```

AST · строки 110–112

```
111 Возвращает !(*this == rhs)
```

<a id="sym-777095"></a>

## PcpNodeIntroducesDependency

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dependency.h, строка 145 · prototype

```
PCP_API bool PcpNodeIntroducesDependency(const PcpNodeRef & n)
```

Реализация для этой записи пока не установлена.

<a id="sym-777096"></a>

## PcpClassifyNodeDependency

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dependency.h, строка 151 · prototype

```
PCP_API PcpDependencyFlags PcpClassifyNodeDependency(const PcpNodeRef & n)
```

Реализация для этой записи пока не установлена.

<a id="sym-777097"></a>

## PcpDependencyFlagsToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dependency.h, строка 154 · prototype

```
PCP_API std::string PcpDependencyFlagsToString(const PcpDependencyFlags flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-777098"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dependentNamespaceEditUtils.h, строка 25 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE SDF_DECLARE_HANDLES(SdfLayer)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-777099"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dependentNamespaceEditUtils.h, строка 26 · prototype

```
TF_DECLARE_REF_PTRS(PcpLayerStack)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-777100"></a>

## PcpGatherDependentNamespaceEdits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dependentNamespaceEditUtils.h, строка 103 · prototype

```
PCP_API PcpDependentNamespaceEdits PcpGatherDependentNamespaceEdits(const SdfPath & oldPath,const SdfPath & newPath,const SdfLayerHandleVector & affectedLayers,const PcpLayerStackRefPtr & addRelocatesToLayerStack,const SdfLayerHandle & addRelocatesToLayerStackEditLayer,const std::vector<const PcpCache * > & dependentCaches)
```

Реализация для этой записи пока не установлена.

<a id="sym-777101"></a>

## PcpGatherLayersToEditForSpecMove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dependentNamespaceEditUtils.h, строка 119 · prototype

```
PCP_API SdfLayerHandleVector PcpGatherLayersToEditForSpecMove(const PcpLayerStackRefPtr & layerStack,const SdfPath & oldSpecPath,const SdfPath & newSpecPath,std::vector<std::string> * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-777102"></a>

## PcpDynamicFileFormatContext::~PcpDynamicFileFormatContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dynamicFileFormatContext.h, строка 32 · prototype

```
PCP_API PcpDynamicFileFormatContext::~PcpDynamicFileFormatContext()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-777103"></a>

## PcpDynamicFileFormatContext::ComposeValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dynamicFileFormatContext.h, строка 39 · prototype

```
PCP_API bool PcpDynamicFileFormatContext::ComposeValue(const TfToken & field,VtValue * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777104"></a>

## PcpDynamicFileFormatContext::ComposeValueStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dynamicFileFormatContext.h, строка 51 · prototype

```
PCP_API bool PcpDynamicFileFormatContext::ComposeValueStack(const TfToken & field,VtValueVector * values) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777105"></a>

## PcpDynamicFileFormatContext::ComposeAttributeDefaultValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dynamicFileFormatContext.h, строка 58 · prototype

```
PCP_API bool PcpDynamicFileFormatContext::ComposeAttributeDefaultValue(const TfToken & attributeName,VtValue * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777106"></a>

## PcpDynamicFileFormatContext::PcpDynamicFileFormatContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dynamicFileFormatContext.h, строка 68 · prototype

```
PcpDynamicFileFormatContext::PcpDynamicFileFormatContext(const PcpNodeRef & parentNode,const SdfPath & pathInNode,int arcNum,PcpPrimIndex_StackFrame * previousFrame,TfToken::Set * composedFieldNames,TfToken::Set * composedAttributeNames)
```

Комментарий исходника

```
Constructs a context.
\p parentNode and \p previousFrame are used to traverse the
current state of the prim index graph when composing the opinions on
fields. \p composedFieldNames is the set of field names that is
to be updated with the names of fields that ComposeValue and
ComposeValueStack are called on for dependency tracking.
```

<a id="sym-777107"></a>

## PcpDynamicFileFormatContext::_IsAllowedFieldForArguments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dynamicFileFormatContext.h, строка 84 · prototype

```
bool PcpDynamicFileFormatContext::_IsAllowedFieldForArguments(const TfToken & field,bool * fieldValueIsDictionary=nullptr) const
```

Комментарий исходника

```
Returns whether the given \p field is allowed to be used to generate
file format arguments. It can also return whether the value type of
the field is a dictionary if needed.
```

<a id="sym-777108"></a>

## TF_DECLARE_WEAK_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dynamicFileFormatDependencyData.h, строка 23 · prototype

```
TF_DECLARE_WEAK_PTRS(SdfFileFormat)
```

[Одноимённые определения макроса](macros.md#macro-1867)

<a id="sym-777109"></a>

## PcpDynamicFileFormatDependencyData::PcpDynamicFileFormatDependencyData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dynamicFileFormatDependencyData.h, строка 38 · prototype

```
PCP_API PcpDynamicFileFormatDependencyData::PcpDynamicFileFormatDependencyData()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-777110"></a>

## PcpDynamicFileFormatDependencyData::PcpDynamicFileFormatDependencyData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dynamicFileFormatDependencyData.h, строка 42 · prototype

```
PCP_API PcpDynamicFileFormatDependencyData::PcpDynamicFileFormatDependencyData(PcpDynamicFileFormatDependencyData &&)
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-777111"></a>

## PcpDynamicFileFormatDependencyData::PcpDynamicFileFormatDependencyData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dynamicFileFormatDependencyData.h, строка 47 · prototype

```
PCP_API PcpDynamicFileFormatDependencyData::PcpDynamicFileFormatDependencyData(const PcpDynamicFileFormatDependencyData & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-777112"></a>

## PcpDynamicFileFormatDependencyData::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dynamicFileFormatDependencyData.h, строка 51 · function

```
PcpDynamicFileFormatDependencyData & PcpDynamicFileFormatDependencyData::operator =(PcpDynamicFileFormatDependencyData && rhs)
```

Границы Ctags · строки 51–55

```
53 Вызывает Swap(rhs)
54 Возвращает *this
```

<a id="sym-777113"></a>

## PcpDynamicFileFormatDependencyData::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dynamicFileFormatDependencyData.h, строка 58 · function

```
PcpDynamicFileFormatDependencyData & PcpDynamicFileFormatDependencyData::operator =(const PcpDynamicFileFormatDependencyData & rhs)
```

Границы Ctags · строки 58–62

```
60 Вызывает PcpDynamicFileFormatDependencyData(rhs).Swap(*this)
61 Возвращает *this
```

<a id="sym-777114"></a>

## PcpDynamicFileFormatDependencyData::Swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dynamicFileFormatDependencyData.h, строка 65 · function

```
void PcpDynamicFileFormatDependencyData::Swap(PcpDynamicFileFormatDependencyData & rhs)
```

Передаёт управление _data.swap с аргументами rhs._data. Сам вызов записан как отдельная инструкция.

AST · строки 65–67

```
66 Вызывает _data.swap(rhs._data)
```

<a id="sym-777115"></a>

## PcpDynamicFileFormatDependencyData::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dynamicFileFormatDependencyData.h, строка 70 · function

```
void PcpDynamicFileFormatDependencyData::swap(PcpDynamicFileFormatDependencyData & rhs)
```

Передаёт управление Swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 70–70

```
70 Вызывает Swap(rhs)
```

<a id="sym-777116"></a>

## PcpDynamicFileFormatDependencyData::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dynamicFileFormatDependencyData.h, строка 73 · function

```
bool PcpDynamicFileFormatDependencyData::IsEmpty() const
```

Возвращает результат применения оператора ! к _data.

AST · строки 73–75

```
74 Возвращает !_data
```

<a id="sym-777117"></a>

## PcpDynamicFileFormatDependencyData::AddDependencyContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dynamicFileFormatDependencyData.h, строка 84 · prototype

```
PCP_API void PcpDynamicFileFormatDependencyData::AddDependencyContext(const PcpDynamicFileFormatInterface * dynamicFileFormat,VtValue && dependencyContextData,TfToken::Set && composedFieldNames,TfToken::Set && composedAttributeNames)
```

Реализация для этой записи пока не установлена.

<a id="sym-777118"></a>

## PcpDynamicFileFormatDependencyData::AppendDependencyData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dynamicFileFormatDependencyData.h, строка 93 · prototype

```
PCP_API void PcpDynamicFileFormatDependencyData::AppendDependencyData(PcpDynamicFileFormatDependencyData && dependencyData)
```

Реализация для этой записи пока не установлена.

<a id="sym-777119"></a>

## PcpDynamicFileFormatDependencyData::GetRelevantFieldNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dynamicFileFormatDependencyData.h, строка 99 · prototype

```
PCP_API const TfToken::Set & PcpDynamicFileFormatDependencyData::GetRelevantFieldNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777120"></a>

## PcpDynamicFileFormatDependencyData::GetRelevantAttributeNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dynamicFileFormatDependencyData.h, строка 104 · prototype

```
PCP_API const TfToken::Set & PcpDynamicFileFormatDependencyData::GetRelevantAttributeNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777121"></a>

## PcpDynamicFileFormatDependencyData::CanFieldChangeAffectFileFormatArguments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dynamicFileFormatDependencyData.h, строка 111 · prototype

```
PCP_API bool PcpDynamicFileFormatDependencyData::CanFieldChangeAffectFileFormatArguments(const TfToken & fieldName,const VtValue & oldValue,const VtValue & newValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777122"></a>

## PcpDynamicFileFormatDependencyData::CanAttributeDefaultValueChangeAffectFileFormatArguments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dynamicFileFormatDependencyData.h, строка 121 · prototype

```
PCP_API bool PcpDynamicFileFormatDependencyData::CanAttributeDefaultValueChangeAffectFileFormatArguments(const TfToken & attributeName,const VtValue & oldValue,const VtValue & newValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777123"></a>

## PcpDynamicFileFormatDependencyData::_Data::_AddRelevantFieldNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dynamicFileFormatDependencyData.h, строка 140 · prototype

```
void PcpDynamicFileFormatDependencyData::_Data::_AddRelevantFieldNames(TfToken::Set && fieldNames)
```

Комментарий исходника

```
Helper for adding relevant fields. We avoid copying by taking the
input set if our set is empty.
```

<a id="sym-777124"></a>

## PcpDynamicFileFormatDependencyData::_Data::_AddRelevantAttributeNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dynamicFileFormatDependencyData.h, строка 144 · prototype

```
void PcpDynamicFileFormatDependencyData::_Data::_AddRelevantAttributeNames(TfToken::Set && attributeNames)
```

Комментарий исходника

```
Helper for adding relevant attributes. We avoid copying by taking the
input set if our set is empty.
```

<a id="sym-777125"></a>

## PcpDynamicFileFormatInterface::~PcpDynamicFileFormatInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dynamicFileFormatInterface.h, строка 35 · prototype

```
PCP_API PcpDynamicFileFormatInterface::~PcpDynamicFileFormatInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-777126"></a>

## PcpDynamicFileFormatInterface::ComposeFieldsForFileFormatArguments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dynamicFileFormatInterface.h, строка 57 · prototype

```
PCP_API void PcpDynamicFileFormatInterface::ComposeFieldsForFileFormatArguments(const std::string & assetPath,const PcpDynamicFileFormatContext & context,SdfFileFormat::FileFormatArguments * args,VtValue * dependencyContextData) const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777127"></a>

## PcpDynamicFileFormatInterface::CanFieldChangeAffectFileFormatArguments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dynamicFileFormatInterface.h, строка 83 · prototype

```
PCP_API bool PcpDynamicFileFormatInterface::CanFieldChangeAffectFileFormatArguments(const TfToken & field,const VtValue & oldValue,const VtValue & newValue,const VtValue & dependencyContextData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777128"></a>

## PcpDynamicFileFormatInterface::CanAttributeDefaultValueChangeAffectFileFormatArguments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/dynamicFileFormatInterface.h, строка 109 · prototype

```
PCP_API bool PcpDynamicFileFormatInterface::CanAttributeDefaultValueChangeAffectFileFormatArguments(const TfToken & attributeName,const VtValue & oldValue,const VtValue & newValue,const VtValue & dependencyContextData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777129"></a>

## PcpErrorBase::~PcpErrorBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 74 · prototype

```
PCP_API PcpErrorBase::~PcpErrorBase()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777130"></a>

## PcpErrorBase::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 76 · prototype

```
std::string PcpErrorBase::ToString() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777131"></a>

## PcpErrorBase::PcpErrorBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 89 · prototype

```
PcpErrorBase::PcpErrorBase(PcpErrorType errorType)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-777132"></a>

## PcpErrorArcCycle::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 105 · prototype

```
PcpErrorArcCyclePtr PcpErrorArcCycle::New()
```

Комментарий исходника

```
Returns a new error object.
```

<a id="sym-777133"></a>

## PcpErrorArcCycle::~PcpErrorArcCycle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 107 · prototype

```
PCP_API PcpErrorArcCycle::~PcpErrorArcCycle()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777134"></a>

## PcpErrorArcCycle::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 109 · prototype

```
PCP_API std::string PcpErrorArcCycle::ToString() const
```

Комментарий исходника

```
Converts error to string message.
```

<a id="sym-777135"></a>

## PcpErrorArcCycle::PcpErrorArcCycle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 115 · prototype

```
PcpErrorArcCycle::PcpErrorArcCycle()
```

Комментарий исходника

```
Constructor is private. Use New() instead.
```

<a id="sym-777136"></a>

## PcpErrorArcPermissionDenied::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 133 · prototype

```
PcpErrorArcPermissionDeniedPtr PcpErrorArcPermissionDenied::New()
```

Комментарий исходника

```
Returns a new error object.
```

<a id="sym-777137"></a>

## PcpErrorArcPermissionDenied::~PcpErrorArcPermissionDenied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 135 · prototype

```
PCP_API PcpErrorArcPermissionDenied::~PcpErrorArcPermissionDenied()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777138"></a>

## PcpErrorArcPermissionDenied::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 137 · prototype

```
PCP_API std::string PcpErrorArcPermissionDenied::ToString() const
```

Комментарий исходника

```
Converts error to string message.
```

<a id="sym-777139"></a>

## PcpErrorArcPermissionDenied::PcpErrorArcPermissionDenied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 148 · prototype

```
PcpErrorArcPermissionDenied::PcpErrorArcPermissionDenied()
```

Комментарий исходника

```
Constructor is private. Use New() instead.
```

<a id="sym-777140"></a>

## PcpErrorArcToProhibitedChild::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 166 · prototype

```
PcpErrorArcToProhibitedChildPtr PcpErrorArcToProhibitedChild::New()
```

Комментарий исходника

```
Returns a new error object.
```

<a id="sym-777141"></a>

## PcpErrorArcToProhibitedChild::~PcpErrorArcToProhibitedChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 168 · prototype

```
PCP_API PcpErrorArcToProhibitedChild::~PcpErrorArcToProhibitedChild()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777142"></a>

## PcpErrorArcToProhibitedChild::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 170 · prototype

```
PCP_API std::string PcpErrorArcToProhibitedChild::ToString() const
```

Комментарий исходника

```
Converts error to string message.
```

<a id="sym-777143"></a>

## PcpErrorArcToProhibitedChild::PcpErrorArcToProhibitedChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 184 · prototype

```
PcpErrorArcToProhibitedChild::PcpErrorArcToProhibitedChild()
```

Комментарий исходника

```
Constructor is private. Use New() instead.
```

<a id="sym-777144"></a>

## PcpErrorCapacityExceeded::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 200 · prototype

```
PcpErrorCapacityExceededPtr PcpErrorCapacityExceeded::New(PcpErrorType errorType)
```

Комментарий исходника

```
Returns a new error object.
```

<a id="sym-777145"></a>

## PcpErrorCapacityExceeded::~PcpErrorCapacityExceeded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 202 · prototype

```
PCP_API PcpErrorCapacityExceeded::~PcpErrorCapacityExceeded()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777146"></a>

## PcpErrorCapacityExceeded::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 204 · prototype

```
PCP_API std::string PcpErrorCapacityExceeded::ToString() const
```

Комментарий исходника

```
Converts error to string message.
```

<a id="sym-777147"></a>

## PcpErrorCapacityExceeded::PcpErrorCapacityExceeded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 208 · prototype

```
PcpErrorCapacityExceeded::PcpErrorCapacityExceeded(PcpErrorType errorType)
```

Комментарий исходника

```
Constructor is private. Use New() instead.
```

<a id="sym-777148"></a>

## PcpErrorInconsistentPropertyBase::~PcpErrorInconsistentPropertyBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 216 · prototype

```
PCP_API PcpErrorInconsistentPropertyBase::~PcpErrorInconsistentPropertyBase()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777149"></a>

## PcpErrorInconsistentPropertyBase::PcpErrorInconsistentPropertyBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 230 · prototype

```
PcpErrorInconsistentPropertyBase::PcpErrorInconsistentPropertyBase(PcpErrorType errorType)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-777150"></a>

## PcpErrorInconsistentPropertyType::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 248 · prototype

```
PcpErrorInconsistentPropertyTypePtr PcpErrorInconsistentPropertyType::New()
```

Комментарий исходника

```
Returns a new error object.
```

<a id="sym-777151"></a>

## PcpErrorInconsistentPropertyType::~PcpErrorInconsistentPropertyType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 250 · prototype

```
PCP_API PcpErrorInconsistentPropertyType::~PcpErrorInconsistentPropertyType()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777152"></a>

## PcpErrorInconsistentPropertyType::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 252 · prototype

```
PCP_API std::string PcpErrorInconsistentPropertyType::ToString() const
```

Комментарий исходника

```
Converts error to string message.
```

<a id="sym-777153"></a>

## PcpErrorInconsistentPropertyType::PcpErrorInconsistentPropertyType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 261 · prototype

```
PcpErrorInconsistentPropertyType::PcpErrorInconsistentPropertyType()
```

Комментарий исходника

```
Constructor is private. Use New() instead.
```

<a id="sym-777154"></a>

## PcpErrorInconsistentAttributeType::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 279 · prototype

```
PcpErrorInconsistentAttributeTypePtr PcpErrorInconsistentAttributeType::New()
```

Комментарий исходника

```
Returns a new error object.
```

<a id="sym-777155"></a>

## PcpErrorInconsistentAttributeType::~PcpErrorInconsistentAttributeType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 281 · prototype

```
PCP_API PcpErrorInconsistentAttributeType::~PcpErrorInconsistentAttributeType()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777156"></a>

## PcpErrorInconsistentAttributeType::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 283 · prototype

```
PCP_API std::string PcpErrorInconsistentAttributeType::ToString() const
```

Комментарий исходника

```
Converts error to string message.
```

<a id="sym-777157"></a>

## PcpErrorInconsistentAttributeType::PcpErrorInconsistentAttributeType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 292 · prototype

```
PcpErrorInconsistentAttributeType::PcpErrorInconsistentAttributeType()
```

Комментарий исходника

```
Constructor is private. Use New() instead.
```

<a id="sym-777158"></a>

## PcpErrorInconsistentAttributeVariability::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 310 · prototype

```
PcpErrorInconsistentAttributeVariabilityPtr PcpErrorInconsistentAttributeVariability::New()
```

Комментарий исходника

```
Returns a new error object.
```

<a id="sym-777159"></a>

## PcpErrorInconsistentAttributeVariability::~PcpErrorInconsistentAttributeVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 312 · prototype

```
PCP_API PcpErrorInconsistentAttributeVariability::~PcpErrorInconsistentAttributeVariability()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777160"></a>

## PcpErrorInconsistentAttributeVariability::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 314 · prototype

```
PCP_API std::string PcpErrorInconsistentAttributeVariability::ToString() const
```

Комментарий исходника

```
Converts error to string message.
```

<a id="sym-777161"></a>

## PcpErrorInconsistentAttributeVariability::PcpErrorInconsistentAttributeVariability

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 323 · prototype

```
PcpErrorInconsistentAttributeVariability::PcpErrorInconsistentAttributeVariability()
```

Комментарий исходника

```
Constructor is private. Use New() instead.
```

<a id="sym-777162"></a>

## PcpErrorInvalidPrimPath::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 340 · prototype

```
PcpErrorInvalidPrimPathPtr PcpErrorInvalidPrimPath::New()
```

Комментарий исходника

```
Returns a new error object.
```

<a id="sym-777163"></a>

## PcpErrorInvalidPrimPath::~PcpErrorInvalidPrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 342 · prototype

```
PCP_API PcpErrorInvalidPrimPath::~PcpErrorInvalidPrimPath()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777164"></a>

## PcpErrorInvalidPrimPath::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 344 · prototype

```
PCP_API std::string PcpErrorInvalidPrimPath::ToString() const
```

Комментарий исходника

```
Converts error to string message.
```

<a id="sym-777165"></a>

## PcpErrorInvalidPrimPath::PcpErrorInvalidPrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 360 · prototype

```
PcpErrorInvalidPrimPath::PcpErrorInvalidPrimPath()
```

Комментарий исходника

```
Constructor is private. Use New() instead.
```

<a id="sym-777166"></a>

## PcpErrorInvalidAssetPathBase::~PcpErrorInvalidAssetPathBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 373 · prototype

```
PCP_API PcpErrorInvalidAssetPathBase::~PcpErrorInvalidAssetPathBase()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777167"></a>

## PcpErrorInvalidAssetPathBase::PcpErrorInvalidAssetPathBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 398 · prototype

```
PcpErrorInvalidAssetPathBase::PcpErrorInvalidAssetPathBase(PcpErrorType errorType)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-777168"></a>

## PcpErrorInvalidAssetPath::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 415 · prototype

```
PcpErrorInvalidAssetPathPtr PcpErrorInvalidAssetPath::New()
```

Комментарий исходника

```
Returns a new error object.
```

<a id="sym-777169"></a>

## PcpErrorInvalidAssetPath::~PcpErrorInvalidAssetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 417 · prototype

```
PCP_API PcpErrorInvalidAssetPath::~PcpErrorInvalidAssetPath()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777170"></a>

## PcpErrorInvalidAssetPath::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 419 · prototype

```
PCP_API std::string PcpErrorInvalidAssetPath::ToString() const
```

Комментарий исходника

```
Converts error to string message.
```

<a id="sym-777171"></a>

## PcpErrorInvalidAssetPath::PcpErrorInvalidAssetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 423 · prototype

```
PcpErrorInvalidAssetPath::PcpErrorInvalidAssetPath()
```

Комментарий исходника

```
Constructor is private. Use New() instead.
```

<a id="sym-777172"></a>

## PcpErrorMutedAssetPath::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 440 · prototype

```
PcpErrorMutedAssetPathPtr PcpErrorMutedAssetPath::New()
```

Комментарий исходника

```
Returns a new error object.
```

<a id="sym-777173"></a>

## PcpErrorMutedAssetPath::~PcpErrorMutedAssetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 442 · prototype

```
PCP_API PcpErrorMutedAssetPath::~PcpErrorMutedAssetPath()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777174"></a>

## PcpErrorMutedAssetPath::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 444 · prototype

```
PCP_API std::string PcpErrorMutedAssetPath::ToString() const
```

Комментарий исходника

```
Converts error to string message.
```

<a id="sym-777175"></a>

## PcpErrorMutedAssetPath::PcpErrorMutedAssetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 448 · prototype

```
PcpErrorMutedAssetPath::PcpErrorMutedAssetPath()
```

Комментарий исходника

```
Constructor is private. Use New() instead.
```

<a id="sym-777176"></a>

## PcpErrorTargetPathBase::~PcpErrorTargetPathBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 465 · prototype

```
PCP_API PcpErrorTargetPathBase::~PcpErrorTargetPathBase()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777177"></a>

## PcpErrorTargetPathBase::PcpErrorTargetPathBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 483 · prototype

```
PcpErrorTargetPathBase::PcpErrorTargetPathBase(PcpErrorType errorType)
```

Реализация для этой записи пока не установлена.

<a id="sym-777178"></a>

## PcpErrorInvalidInstanceTargetPath::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 501 · prototype

```
PcpErrorInvalidInstanceTargetPathPtr PcpErrorInvalidInstanceTargetPath::New()
```

Комментарий исходника

```
Returns a new error object.
```

<a id="sym-777179"></a>

## PcpErrorInvalidInstanceTargetPath::~PcpErrorInvalidInstanceTargetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 503 · prototype

```
PCP_API PcpErrorInvalidInstanceTargetPath::~PcpErrorInvalidInstanceTargetPath()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777180"></a>

## PcpErrorInvalidInstanceTargetPath::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 505 · prototype

```
PCP_API std::string PcpErrorInvalidInstanceTargetPath::ToString() const
```

Комментарий исходника

```
Converts error to string message.
```

<a id="sym-777181"></a>

## PcpErrorInvalidInstanceTargetPath::PcpErrorInvalidInstanceTargetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 509 · prototype

```
PcpErrorInvalidInstanceTargetPath::PcpErrorInvalidInstanceTargetPath()
```

Комментарий исходника

```
Constructor is private. Use New() instead.
```

<a id="sym-777182"></a>

## PcpErrorInvalidExternalTargetPath::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 527 · prototype

```
PcpErrorInvalidExternalTargetPathPtr PcpErrorInvalidExternalTargetPath::New()
```

Комментарий исходника

```
Returns a new error object.
```

<a id="sym-777183"></a>

## PcpErrorInvalidExternalTargetPath::~PcpErrorInvalidExternalTargetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 529 · prototype

```
PCP_API PcpErrorInvalidExternalTargetPath::~PcpErrorInvalidExternalTargetPath()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777184"></a>

## PcpErrorInvalidExternalTargetPath::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 531 · prototype

```
PCP_API std::string PcpErrorInvalidExternalTargetPath::ToString() const
```

Комментарий исходника

```
Converts error to string message.
```

<a id="sym-777185"></a>

## PcpErrorInvalidExternalTargetPath::PcpErrorInvalidExternalTargetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 538 · prototype

```
PcpErrorInvalidExternalTargetPath::PcpErrorInvalidExternalTargetPath()
```

Комментарий исходника

```
Constructor is private. Use New() instead.
```

<a id="sym-777186"></a>

## PcpErrorInvalidTargetPath::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 555 · prototype

```
PcpErrorInvalidTargetPathPtr PcpErrorInvalidTargetPath::New()
```

Комментарий исходника

```
Returns a new error object.
```

<a id="sym-777187"></a>

## PcpErrorInvalidTargetPath::~PcpErrorInvalidTargetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 557 · prototype

```
PCP_API PcpErrorInvalidTargetPath::~PcpErrorInvalidTargetPath()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777188"></a>

## PcpErrorInvalidTargetPath::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 559 · prototype

```
PCP_API std::string PcpErrorInvalidTargetPath::ToString() const
```

Комментарий исходника

```
Converts error to string message.
```

<a id="sym-777189"></a>

## PcpErrorInvalidTargetPath::PcpErrorInvalidTargetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 563 · prototype

```
PcpErrorInvalidTargetPath::PcpErrorInvalidTargetPath()
```

Комментарий исходника

```
Constructor is private. Use New() instead.
```

<a id="sym-777190"></a>

## PcpErrorInvalidSublayerOffset::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 580 · prototype

```
PcpErrorInvalidSublayerOffsetPtr PcpErrorInvalidSublayerOffset::New()
```

Комментарий исходника

```
Returns a new error object.
```

<a id="sym-777191"></a>

## PcpErrorInvalidSublayerOffset::~PcpErrorInvalidSublayerOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 582 · prototype

```
PCP_API PcpErrorInvalidSublayerOffset::~PcpErrorInvalidSublayerOffset()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777192"></a>

## PcpErrorInvalidSublayerOffset::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 584 · prototype

```
PCP_API std::string PcpErrorInvalidSublayerOffset::ToString() const
```

Комментарий исходника

```
Converts error to string message.
```

<a id="sym-777193"></a>

## PcpErrorInvalidSublayerOffset::PcpErrorInvalidSublayerOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 592 · prototype

```
PcpErrorInvalidSublayerOffset::PcpErrorInvalidSublayerOffset()
```

Комментарий исходника

```
Constructor is private. Use New() instead.
```

<a id="sym-777194"></a>

## PcpErrorInvalidReferenceOffset::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 609 · prototype

```
PcpErrorInvalidReferenceOffsetPtr PcpErrorInvalidReferenceOffset::New()
```

Комментарий исходника

```
Returns a new error object.
```

<a id="sym-777195"></a>

## PcpErrorInvalidReferenceOffset::~PcpErrorInvalidReferenceOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 611 · prototype

```
PCP_API PcpErrorInvalidReferenceOffset::~PcpErrorInvalidReferenceOffset()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777196"></a>

## PcpErrorInvalidReferenceOffset::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 613 · prototype

```
PCP_API std::string PcpErrorInvalidReferenceOffset::ToString() const
```

Комментарий исходника

```
Converts error to string message.
```

<a id="sym-777197"></a>

## PcpErrorInvalidReferenceOffset::PcpErrorInvalidReferenceOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 634 · prototype

```
PcpErrorInvalidReferenceOffset::PcpErrorInvalidReferenceOffset()
```

Комментарий исходника

```
Constructor is private. Use New() instead.
```

<a id="sym-777198"></a>

## PcpErrorInvalidSublayerOwnership::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 651 · prototype

```
PcpErrorInvalidSublayerOwnershipPtr PcpErrorInvalidSublayerOwnership::New()
```

Комментарий исходника

```
Returns a new error object.
```

<a id="sym-777199"></a>

## PcpErrorInvalidSublayerOwnership::~PcpErrorInvalidSublayerOwnership

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 653 · prototype

```
PCP_API PcpErrorInvalidSublayerOwnership::~PcpErrorInvalidSublayerOwnership()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777200"></a>

## PcpErrorInvalidSublayerOwnership::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 655 · prototype

```
PCP_API std::string PcpErrorInvalidSublayerOwnership::ToString() const
```

Комментарий исходника

```
Converts error to string message.
```

<a id="sym-777201"></a>

## PcpErrorInvalidSublayerOwnership::PcpErrorInvalidSublayerOwnership

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 663 · prototype

```
PcpErrorInvalidSublayerOwnership::PcpErrorInvalidSublayerOwnership()
```

Комментарий исходника

```
Constructor is private. Use New() instead.
```

<a id="sym-777202"></a>

## PcpErrorInvalidSublayerPath::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 680 · prototype

```
PcpErrorInvalidSublayerPathPtr PcpErrorInvalidSublayerPath::New()
```

Комментарий исходника

```
Returns a new error object.
```

<a id="sym-777203"></a>

## PcpErrorInvalidSublayerPath::~PcpErrorInvalidSublayerPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 682 · prototype

```
PCP_API PcpErrorInvalidSublayerPath::~PcpErrorInvalidSublayerPath()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777204"></a>

## PcpErrorInvalidSublayerPath::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 684 · prototype

```
PCP_API std::string PcpErrorInvalidSublayerPath::ToString() const
```

Комментарий исходника

```
Converts error to string message.
```

<a id="sym-777205"></a>

## PcpErrorInvalidSublayerPath::PcpErrorInvalidSublayerPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 692 · prototype

```
PcpErrorInvalidSublayerPath::PcpErrorInvalidSublayerPath()
```

Комментарий исходника

```
Constructor is private. Use New() instead.
```

<a id="sym-777206"></a>

## PcpErrorRelocationBase::~PcpErrorRelocationBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 709 · prototype

```
PCP_API PcpErrorRelocationBase::~PcpErrorRelocationBase()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777207"></a>

## PcpErrorRelocationBase::PcpErrorRelocationBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 712 · prototype

```
PcpErrorRelocationBase::PcpErrorRelocationBase(PcpErrorType errorType)
```

Реализация для этой записи пока не установлена.

<a id="sym-777208"></a>

## PcpErrorInvalidAuthoredRelocation::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 729 · prototype

```
PcpErrorInvalidAuthoredRelocationPtr PcpErrorInvalidAuthoredRelocation::New()
```

Комментарий исходника

```
Returns a new error object.
```

<a id="sym-777209"></a>

## PcpErrorInvalidAuthoredRelocation::~PcpErrorInvalidAuthoredRelocation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 731 · prototype

```
PCP_API PcpErrorInvalidAuthoredRelocation::~PcpErrorInvalidAuthoredRelocation()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777210"></a>

## PcpErrorInvalidAuthoredRelocation::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 733 · prototype

```
PCP_API std::string PcpErrorInvalidAuthoredRelocation::ToString() const
```

Комментарий исходника

```
Converts error to string message.
```

<a id="sym-777211"></a>

## PcpErrorInvalidAuthoredRelocation::PcpErrorInvalidAuthoredRelocation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 748 · prototype

```
PcpErrorInvalidAuthoredRelocation::PcpErrorInvalidAuthoredRelocation()
```

Реализация для этой записи пока не установлена.

<a id="sym-777212"></a>

## PcpErrorInvalidConflictingRelocation::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 765 · prototype

```
PcpErrorInvalidConflictingRelocationPtr PcpErrorInvalidConflictingRelocation::New()
```

Комментарий исходника

```
Returns a new error object.
```

<a id="sym-777213"></a>

## PcpErrorInvalidConflictingRelocation::~PcpErrorInvalidConflictingRelocation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 767 · prototype

```
PCP_API PcpErrorInvalidConflictingRelocation::~PcpErrorInvalidConflictingRelocation()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777214"></a>

## PcpErrorInvalidConflictingRelocation::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 769 · prototype

```
PCP_API std::string PcpErrorInvalidConflictingRelocation::ToString() const
```

Комментарий исходника

```
Converts error to string message.
```

<a id="sym-777215"></a>

## PcpErrorInvalidConflictingRelocation::PcpErrorInvalidConflictingRelocation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 802 · prototype

```
PcpErrorInvalidConflictingRelocation::PcpErrorInvalidConflictingRelocation()
```

Реализация для этой записи пока не установлена.

<a id="sym-777216"></a>

## PcpErrorInvalidSameTargetRelocations::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 819 · prototype

```
PcpErrorInvalidSameTargetRelocationsPtr PcpErrorInvalidSameTargetRelocations::New()
```

Комментарий исходника

```
Returns a new error object.
```

<a id="sym-777217"></a>

## PcpErrorInvalidSameTargetRelocations::~PcpErrorInvalidSameTargetRelocations

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 821 · prototype

```
PCP_API PcpErrorInvalidSameTargetRelocations::~PcpErrorInvalidSameTargetRelocations()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777218"></a>

## PcpErrorInvalidSameTargetRelocations::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 823 · prototype

```
PCP_API std::string PcpErrorInvalidSameTargetRelocations::ToString() const
```

Комментарий исходника

```
Converts error to string message.
```

<a id="sym-777219"></a>

## PcpErrorInvalidSameTargetRelocations::PcpErrorInvalidSameTargetRelocations

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 842 · prototype

```
PcpErrorInvalidSameTargetRelocations::PcpErrorInvalidSameTargetRelocations()
```

Реализация для этой записи пока не установлена.

<a id="sym-777220"></a>

## PcpErrorOpinionAtRelocationSource::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 859 · prototype

```
PcpErrorOpinionAtRelocationSourcePtr PcpErrorOpinionAtRelocationSource::New()
```

Комментарий исходника

```
Returns a new error object.
```

<a id="sym-777221"></a>

## PcpErrorOpinionAtRelocationSource::~PcpErrorOpinionAtRelocationSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 861 · prototype

```
PCP_API PcpErrorOpinionAtRelocationSource::~PcpErrorOpinionAtRelocationSource()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777222"></a>

## PcpErrorOpinionAtRelocationSource::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 863 · prototype

```
PCP_API std::string PcpErrorOpinionAtRelocationSource::ToString() const
```

Комментарий исходника

```
Converts error to string message.
```

<a id="sym-777223"></a>

## PcpErrorOpinionAtRelocationSource::PcpErrorOpinionAtRelocationSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 870 · prototype

```
PcpErrorOpinionAtRelocationSource::PcpErrorOpinionAtRelocationSource()
```

Комментарий исходника

```
Constructor is private. Use New() instead.
```

<a id="sym-777224"></a>

## PcpErrorPrimPermissionDenied::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 887 · prototype

```
PcpErrorPrimPermissionDeniedPtr PcpErrorPrimPermissionDenied::New()
```

Комментарий исходника

```
Returns a new error object.
```

<a id="sym-777225"></a>

## PcpErrorPrimPermissionDenied::~PcpErrorPrimPermissionDenied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 889 · prototype

```
PCP_API PcpErrorPrimPermissionDenied::~PcpErrorPrimPermissionDenied()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777226"></a>

## PcpErrorPrimPermissionDenied::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 891 · prototype

```
PCP_API std::string PcpErrorPrimPermissionDenied::ToString() const
```

Комментарий исходника

```
Converts error to string message.
```

<a id="sym-777227"></a>

## PcpErrorPrimPermissionDenied::PcpErrorPrimPermissionDenied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 900 · prototype

```
PcpErrorPrimPermissionDenied::PcpErrorPrimPermissionDenied()
```

Комментарий исходника

```
Constructor is private. Use New() instead.
```

<a id="sym-777228"></a>

## PcpErrorPropertyPermissionDenied::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 917 · prototype

```
PcpErrorPropertyPermissionDeniedPtr PcpErrorPropertyPermissionDenied::New()
```

Комментарий исходника

```
Returns a new error object.
```

<a id="sym-777229"></a>

## PcpErrorPropertyPermissionDenied::~PcpErrorPropertyPermissionDenied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 919 · prototype

```
PCP_API PcpErrorPropertyPermissionDenied::~PcpErrorPropertyPermissionDenied()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777230"></a>

## PcpErrorPropertyPermissionDenied::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 921 · prototype

```
PCP_API std::string PcpErrorPropertyPermissionDenied::ToString() const
```

Комментарий исходника

```
Converts error to string message.
```

<a id="sym-777231"></a>

## PcpErrorPropertyPermissionDenied::PcpErrorPropertyPermissionDenied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 929 · prototype

```
PcpErrorPropertyPermissionDenied::PcpErrorPropertyPermissionDenied()
```

Комментарий исходника

```
Constructor is private. Use New() instead.
```

<a id="sym-777232"></a>

## PcpErrorSublayerCycle::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 945 · prototype

```
PcpErrorSublayerCyclePtr PcpErrorSublayerCycle::New()
```

Комментарий исходника

```
Returns a new error object.
```

<a id="sym-777233"></a>

## PcpErrorSublayerCycle::~PcpErrorSublayerCycle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 947 · prototype

```
PCP_API PcpErrorSublayerCycle::~PcpErrorSublayerCycle()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777234"></a>

## PcpErrorSublayerCycle::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 949 · prototype

```
PCP_API std::string PcpErrorSublayerCycle::ToString() const
```

Комментарий исходника

```
Converts error to string message.
```

<a id="sym-777235"></a>

## PcpErrorSublayerCycle::PcpErrorSublayerCycle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 956 · prototype

```
PcpErrorSublayerCycle::PcpErrorSublayerCycle()
```

Комментарий исходника

```
Constructor is private. Use New() instead.
```

<a id="sym-777236"></a>

## PcpErrorTargetPermissionDenied::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 973 · prototype

```
PcpErrorTargetPermissionDeniedPtr PcpErrorTargetPermissionDenied::New()
```

Комментарий исходника

```
Returns a new error object.
```

<a id="sym-777237"></a>

## PcpErrorTargetPermissionDenied::~PcpErrorTargetPermissionDenied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 975 · prototype

```
PCP_API PcpErrorTargetPermissionDenied::~PcpErrorTargetPermissionDenied()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777238"></a>

## PcpErrorTargetPermissionDenied::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 977 · prototype

```
PCP_API std::string PcpErrorTargetPermissionDenied::ToString() const
```

Комментарий исходника

```
Converts error to string message.
```

<a id="sym-777239"></a>

## PcpErrorTargetPermissionDenied::PcpErrorTargetPermissionDenied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 981 · prototype

```
PcpErrorTargetPermissionDenied::PcpErrorTargetPermissionDenied()
```

Комментарий исходника

```
Constructor is private. Use New() instead.
```

<a id="sym-777240"></a>

## PcpErrorUnresolvedPrimPath::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 998 · prototype

```
PcpErrorUnresolvedPrimPathPtr PcpErrorUnresolvedPrimPath::New()
```

Комментарий исходника

```
Returns a new error object.
```

<a id="sym-777241"></a>

## PcpErrorUnresolvedPrimPath::~PcpErrorUnresolvedPrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 1000 · prototype

```
PCP_API PcpErrorUnresolvedPrimPath::~PcpErrorUnresolvedPrimPath()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-777242"></a>

## PcpErrorUnresolvedPrimPath::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 1002 · prototype

```
PCP_API std::string PcpErrorUnresolvedPrimPath::ToString() const
```

Комментарий исходника

```
Converts error to string message.
```

<a id="sym-777243"></a>

## PcpErrorUnresolvedPrimPath::PcpErrorUnresolvedPrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 1021 · prototype

```
PcpErrorUnresolvedPrimPath::PcpErrorUnresolvedPrimPath()
```

Комментарий исходника

```
Constructor is private. Use New() instead.
```

<a id="sym-777244"></a>

## PcpErrorVariableExpressionError::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 1037 · prototype

```
PcpErrorVariableExpressionErrorPtr PcpErrorVariableExpressionError::New()
```

Реализация для этой записи пока не установлена.

<a id="sym-777245"></a>

## PcpErrorVariableExpressionError::~PcpErrorVariableExpressionError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 1039 · prototype

```
PCP_API PcpErrorVariableExpressionError::~PcpErrorVariableExpressionError()
```

Реализация для этой записи пока не установлена.

<a id="sym-777246"></a>

## PcpErrorVariableExpressionError::ToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 1041 · prototype

```
PCP_API std::string PcpErrorVariableExpressionError::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777247"></a>

## PcpErrorVariableExpressionError::PcpErrorVariableExpressionError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 1062 · prototype

```
PcpErrorVariableExpressionError::PcpErrorVariableExpressionError()
```

Комментарий исходника

```
Constructor is private. Use New() instead.
```

<a id="sym-777248"></a>

## PcpRaiseErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/errors.h, строка 1069 · prototype

```
PCP_API void PcpRaiseErrors(const PcpErrorVector & errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-777249"></a>

## PcpExpressionVariables::Compute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariables.h, строка 36 · prototype

```
PCP_API PcpExpressionVariables PcpExpressionVariables::Compute(const PcpLayerStackIdentifier & sourceLayerStackId,const PcpLayerStackIdentifier & rootLayerStackId,const PcpExpressionVariables * overrideExpressionVars=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-777250"></a>

## PcpExpressionVariables::PcpExpressionVariables

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariables.h, строка 43 · prototype

```
PcpExpressionVariables::PcpExpressionVariables()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-777251"></a>

## PcpExpressionVariables::PcpExpressionVariables

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariables.h, строка 47 · function

```
PcpExpressionVariables::PcpExpressionVariables(const PcpExpressionVariablesSource & source,const VtDictionary & expressionVariables)
```

AST · строки 47–53

```
50 Инициализирует — : PcpExpressionVariables( PcpExpressionVariablesSource(source), VtDictionary(expressionVariables))
53 Пустое тело функции.
```

<a id="sym-777252"></a>

## PcpExpressionVariables::PcpExpressionVariables

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariables.h, строка 57 · function

```
PcpExpressionVariables::PcpExpressionVariables(PcpExpressionVariablesSource && source,VtDictionary && expressionVariables)
```

AST · строки 57–62

```
60 Инициализирует — : _source(std::move(source)) , _expressionVariables(std::move(expressionVariables))
62 Пустое тело функции.
```

<a id="sym-777253"></a>

## PcpExpressionVariables::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariables.h, строка 66 · function

```
bool PcpExpressionVariables::operator ==(const PcpExpressionVariables & rhs) const
```

AST · строки 66–71

```
68 Возвращает (this == &rhs) || (std::tie(_source, _expressionVariables) == std::tie(rhs._source, rhs._expressionVariables))
```

<a id="sym-777254"></a>

## PcpExpressionVariables::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariables.h, строка 73 · function

```
bool PcpExpressionVariables::operator !=(const PcpExpressionVariables & rhs) const
```

AST · строки 73–76

```
75 Возвращает !(*this == rhs)
```

<a id="sym-777255"></a>

## PcpExpressionVariables::GetSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariables.h, строка 80 · function

```
const PcpExpressionVariablesSource & PcpExpressionVariables::GetSource() const
```

Границы Ctags · строки 80–81

```
81 Возвращает _source
```

<a id="sym-777256"></a>

## PcpExpressionVariables::GetVariables

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariables.h, строка 84 · function

```
const VtDictionary & PcpExpressionVariables::GetVariables() const
```

Границы Ctags · строки 84–85

```
85 Возвращает _expressionVariables
```

<a id="sym-777257"></a>

## PcpExpressionVariables::SetVariables

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariables.h, строка 88 · function

```
void PcpExpressionVariables::SetVariables(const VtDictionary & variables)
```

Выполняет присваивание _expressionVariables из variables. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–89

```
89 Записывает в _expressionVariables значение variables
```

<a id="sym-777258"></a>

## PcpExpressionVariableCachingComposer::PcpExpressionVariableCachingComposer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariables.h, строка 108 · prototype

```
PCP_API PcpExpressionVariableCachingComposer::PcpExpressionVariableCachingComposer(const PcpLayerStackIdentifier & rootLayerStackIdentifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-777259"></a>

## PcpExpressionVariableCachingComposer::ComputeExpressionVariables

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariables.h, строка 116 · prototype

```
PCP_API const PcpExpressionVariables & PcpExpressionVariableCachingComposer::ComputeExpressionVariables(const PcpLayerStackIdentifier & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-777260"></a>

## TF_DECLARE_WEAK_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariablesDependencyData.h, строка 21 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_PTRS(PcpLayerStack)
```

[Одноимённые определения макроса](macros.md#macro-1867)

<a id="sym-777261"></a>

## PcpExpressionVariablesDependencyData::PcpExpressionVariablesDependencyData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariablesDependencyData.h, строка 31 · prototype

```
PCP_API PcpExpressionVariablesDependencyData::PcpExpressionVariablesDependencyData()
```

Реализация для этой записи пока не установлена.

<a id="sym-777262"></a>

## PcpExpressionVariablesDependencyData::PcpExpressionVariablesDependencyData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariablesDependencyData.h, строка 34 · prototype

```
PCP_API PcpExpressionVariablesDependencyData::PcpExpressionVariablesDependencyData(PcpExpressionVariablesDependencyData &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-777263"></a>

## PcpExpressionVariablesDependencyData::~PcpExpressionVariablesDependencyData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariablesDependencyData.h, строка 38 · prototype

```
PCP_API PcpExpressionVariablesDependencyData::~PcpExpressionVariablesDependencyData()
```

Реализация для этой записи пока не установлена.

<a id="sym-777264"></a>

## PcpExpressionVariablesDependencyData::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariablesDependencyData.h, строка 41 · prototype

```
PCP_API PcpExpressionVariablesDependencyData & PcpExpressionVariablesDependencyData::operator =(PcpExpressionVariablesDependencyData &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-777265"></a>

## PcpExpressionVariablesDependencyData::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariablesDependencyData.h, строка 46 · prototype

```
PCP_API bool PcpExpressionVariablesDependencyData::IsEmpty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777266"></a>

## PcpExpressionVariablesDependencyData::AppendDependencyData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariablesDependencyData.h, строка 51 · prototype

```
PCP_API void PcpExpressionVariablesDependencyData::AppendDependencyData(PcpExpressionVariablesDependencyData && data)
```

Реализация для этой записи пока не установлена.

<a id="sym-777267"></a>

## PcpExpressionVariablesDependencyData::AddDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariablesDependencyData.h, строка 56 · prototype

```
PCP_API void PcpExpressionVariablesDependencyData::AddDependencies(const PcpLayerStackPtr & layerStack,std::unordered_set<std::string> && exprVarDependencies)
```

Реализация для этой записи пока не установлена.

<a id="sym-777268"></a>

## PcpExpressionVariablesDependencyData::ForEachDependency

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariablesDependencyData.h, строка 68 · function

```
void PcpExpressionVariablesDependencyData::ForEachDependency(const Callback & callback) const
```

AST · строки 68–72

```
70 Объявляет — _ForEachFunctionRef fn(callback);
71 Вызывает _ForEachDependency(fn)
```

<a id="sym-777269"></a>

## PcpExpressionVariablesDependencyData::GetDependenciesForLayerStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariablesDependencyData.h, строка 79 · prototype

```
PCP_API const std::unordered_set<std::string> * PcpExpressionVariablesDependencyData::GetDependenciesForLayerStack(const PcpLayerStackPtr & layerStack) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777270"></a>

## PcpExpressionVariablesDependencyData::_ForEachDependency

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariablesDependencyData.h, строка 86 · prototype

```
PCP_API void PcpExpressionVariablesDependencyData::_ForEachDependency(const _ForEachFunctionRef & fn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777271"></a>

## PcpExpressionVariablesDependencyData::_GetData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariablesDependencyData.h, строка 89 · prototype

```
const _Data * PcpExpressionVariablesDependencyData::_GetData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777272"></a>

## PcpExpressionVariablesDependencyData::_GetWritableData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariablesDependencyData.h, строка 90 · prototype

```
_Data & PcpExpressionVariablesDependencyData::_GetWritableData()
```

Реализация для этой записи пока не установлена.

<a id="sym-777273"></a>

## PcpExpressionVariablesSource::PcpExpressionVariablesSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariablesSource.h, строка 30 · prototype

```
PCP_API PcpExpressionVariablesSource::PcpExpressionVariablesSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-777274"></a>

## PcpExpressionVariablesSource::PcpExpressionVariablesSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariablesSource.h, строка 37 · prototype

```
PCP_API PcpExpressionVariablesSource::PcpExpressionVariablesSource(const PcpLayerStackIdentifier & layerStackIdentifier,const PcpLayerStackIdentifier & rootLayerStackIdentifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-777275"></a>

## PcpExpressionVariablesSource::~PcpExpressionVariablesSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariablesSource.h, строка 42 · prototype

```
PCP_API PcpExpressionVariablesSource::~PcpExpressionVariablesSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-777276"></a>

## PcpExpressionVariablesSource::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariablesSource.h, строка 47 · prototype

```
PCP_API bool PcpExpressionVariablesSource::operator ==(const PcpExpressionVariablesSource & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777277"></a>

## PcpExpressionVariablesSource::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariablesSource.h, строка 50 · prototype

```
PCP_API bool PcpExpressionVariablesSource::operator !=(const PcpExpressionVariablesSource & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777278"></a>

## PcpExpressionVariablesSource::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariablesSource.h, строка 53 · prototype

```
PCP_API bool PcpExpressionVariablesSource::operator <(const PcpExpressionVariablesSource & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777279"></a>

## PcpExpressionVariablesSource::GetHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariablesSource.h, строка 58 · prototype

```
PCP_API size_t PcpExpressionVariablesSource::GetHash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777280"></a>

## PcpExpressionVariablesSource::IsRootLayerStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariablesSource.h, строка 63 · function

```
bool PcpExpressionVariablesSource::IsRootLayerStack() const
```

AST · строки 63–66

```
65 Возвращает !static_cast<bool>(_identifier)
```

<a id="sym-777281"></a>

## PcpExpressionVariablesSource::GetLayerStackIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariablesSource.h, строка 72 · function

```
const PcpLayerStackIdentifier * PcpExpressionVariablesSource::GetLayerStackIdentifier() const
```

AST · строки 72–75

```
74 Возвращает _identifier ? _identifier.get() : nullptr
```

<a id="sym-777282"></a>

## PcpExpressionVariablesSource::ResolveLayerStackIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariablesSource.h, строка 82 · prototype

```
PCP_API const PcpLayerStackIdentifier & PcpExpressionVariablesSource::ResolveLayerStackIdentifier(const PcpLayerStackIdentifier & rootLayerStackIdentifier) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777283"></a>

## PcpExpressionVariablesSource::ResolveLayerStackIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariablesSource.h, строка 88 · prototype

```
PCP_API const PcpLayerStackIdentifier & PcpExpressionVariablesSource::ResolveLayerStackIdentifier(const PcpCache & cache) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777284"></a>

## PcpExpressionVariablesSource::ResolveLayerStackIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariablesSource.h, строка 92 · prototype

```
const PcpLayerStackIdentifier & PcpExpressionVariablesSource::ResolveLayerStackIdentifier(PcpLayerStackIdentifier &&) const
```

Явное объявление · строки 92–92

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-777285"></a>

## PcpExpressionVariablesSource::ResolveLayerStackIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariablesSource.h, строка 94 · prototype

```
const PcpLayerStackIdentifier & PcpExpressionVariablesSource::ResolveLayerStackIdentifier(PcpCache &&) const
```

Явное объявление · строки 94–94

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-777286"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/expressionVariablesSource.h, строка 105 · function

```
void TfHashAppend(HashState & h,const PcpExpressionVariablesSource & x)
```

AST · строки 105–108

```
107 Вызывает h.Append(x.GetHash())
```

<a id="sym-777287"></a>

## PcpInstanceKey::PcpInstanceKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/instanceKey.h, строка 40 · prototype

```
PCP_API PcpInstanceKey::PcpInstanceKey()
```

Реализация для этой записи пока не установлена.

<a id="sym-777288"></a>

## PcpInstanceKey::PcpInstanceKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/instanceKey.h, строка 44 · prototype

```
PCP_API PcpInstanceKey::PcpInstanceKey(const PcpPrimIndex & primIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-777289"></a>

## PcpInstanceKey::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/instanceKey.h, строка 48 · prototype

```
PCP_API bool PcpInstanceKey::operator ==(const PcpInstanceKey & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777290"></a>

## PcpInstanceKey::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/instanceKey.h, строка 50 · prototype

```
PCP_API bool PcpInstanceKey::operator !=(const PcpInstanceKey & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777291"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/instanceKey.h, строка 54 · function

```
void TfHashAppend(HashState & h,const PcpInstanceKey & key)
```

Передаёт управление h.Append с аргументами key._hash. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает h.Append(key._hash)
```

<a id="sym-777292"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/instanceKey.h, строка 59 · function

```
size_t hash_value(const PcpInstanceKey & key)
```

AST · строки 59–62

```
61 Возвращает key._hash
```

<a id="sym-777293"></a>

## PcpInstanceKey::Hash::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/instanceKey.h, строка 69 · function

```
size_t PcpInstanceKey::Hash::operator ()(const PcpInstanceKey & key) const
```

AST · строки 69–72

```
71 Возвращает key._hash
```

<a id="sym-777294"></a>

## PcpInstanceKey::GetString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/instanceKey.h, строка 78 · prototype

```
PCP_API std::string PcpInstanceKey::GetString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777295"></a>

## PcpInstanceKey::_Arc::_Arc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/instanceKey.h, строка 85 · function

```
PcpInstanceKey::_Arc::_Arc(const PcpNodeRef & node)
```

AST · строки 85–90

```
86 Инициализирует — : _arcType(node.GetArcType()) , _sourceSite(node.GetSite()) , _timeOffset(node.GetMapToRoot().GetTimeOffset())
89 Пустое тело функции.
```

<a id="sym-777296"></a>

## PcpInstanceKey::_Arc::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/instanceKey.h, строка 92 · function

```
bool PcpInstanceKey::_Arc::operator ==(const _Arc & rhs) const
```

AST · строки 92–97

```
94 Возвращает _arcType == rhs._arcType && _sourceSite == rhs._sourceSite && _timeOffset == rhs._timeOffset
```

<a id="sym-777297"></a>

## PcpInstanceKey::TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/instanceKey.h, строка 100 · function

```
void PcpInstanceKey::TfHashAppend(HashState & h,const _Arc & arc)
```

AST · строки 100–104

```
101 Вызывает h.Append(arc._arcType)
102 Вызывает h.Append(arc._sourceSite)
103 Вызывает h.Append(arc._timeOffset)
```

<a id="sym-777298"></a>

## PcpNodeIterator::_PtrProxy::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 37 · function

```
PcpNodeRef * PcpNodeIterator::_PtrProxy::operator ->()
```

Применяет унарный оператор & к _nodeRef и возвращает результат.

AST · строки 37–37

```
37 Возвращает &_nodeRef
```

<a id="sym-777299"></a>

## PcpNodeIterator::_PtrProxy::_PtrProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 40 · function

```
PcpNodeIterator::_PtrProxy::_PtrProxy(const PcpNodeRef & nodeRef)
```

AST · строки 40–40

```
40 Инициализирует — : _nodeRef(nodeRef)
40 Пустое тело функции.
```

<a id="sym-777300"></a>

## PcpNodeIterator::PcpNodeIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 51 · prototype

```
PcpNodeIterator::PcpNodeIterator()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-777301"></a>

## PcpNodeIterator::GetCompressedSdSite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 54 · function

```
Pcp_CompressedSdSite PcpNodeIterator::GetCompressedSdSite(size_t layerIndex) const
```

Возвращает результат Pcp_CompressedSdSite с аргументами _nodeIdx, layerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает Pcp_CompressedSdSite(_nodeIdx, layerIndex)
```

<a id="sym-777302"></a>

## PcpNodeIterator::MoveToNextSubtree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 65 · prototype

```
PCP_API PcpNodeIterator & PcpNodeIterator::MoveToNextSubtree()
```

Комментарий исходника

```
If the current node has a direct sibling, move this iterator to
that node. Otherwise, move this iterator to the next sibling of
the nearest ancestor node with siblings. If no such node exists,
(i.e., the current node is the weakest node in the index), this
iterator will become the end of the range of all nodes in the
prim index.
```

<a id="sym-777303"></a>

## PcpNodeIterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 67 · function

```
reference PcpNodeIterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает dereference()
```

<a id="sym-777304"></a>

## PcpNodeIterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 68 · function

```
pointer PcpNodeIterator::operator ->() const
```

AST · строки 68–68

```
68 Возвращает pointer(dereference())
```

<a id="sym-777305"></a>

## PcpNodeIterator::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 69 · function

```
reference PcpNodeIterator::operator [](const difference_type index) const
```

AST · строки 69–73

```
70 Объявляет — PcpNodeIterator advanced(*this);
71 Вызывает advanced.advance(index)
72 Возвращает advanced.dereference()
```

<a id="sym-777306"></a>

## PcpNodeIterator::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 75 · function

```
difference_type PcpNodeIterator::operator -(const PcpNodeIterator & other) const
```

AST · строки 75–77

```
76 Возвращает -distance_to(other)
```

<a id="sym-777307"></a>

## PcpNodeIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 79 · function

```
PcpNodeIterator & PcpNodeIterator::operator ++()
```

Границы Ctags · строки 79–82

```
80 Вызывает increment()
81 Возвращает *this
```

<a id="sym-777308"></a>

## PcpNodeIterator::operator --

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 84 · function

```
PcpNodeIterator & PcpNodeIterator::operator --()
```

Границы Ctags · строки 84–87

```
85 Вызывает decrement()
86 Возвращает *this
```

<a id="sym-777309"></a>

## PcpNodeIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 89 · function

```
PcpNodeIterator PcpNodeIterator::operator ++(int)
```

AST · строки 89–93

```
90 Объявляет — PcpNodeIterator result(*this);
91 Вызывает increment()
92 Возвращает result
```

<a id="sym-777310"></a>

## PcpNodeIterator::operator --

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 95 · function

```
PcpNodeIterator PcpNodeIterator::operator --(int)
```

AST · строки 95–99

```
96 Объявляет — PcpNodeIterator result(*this);
97 Вызывает decrement()
98 Возвращает result
```

<a id="sym-777311"></a>

## PcpNodeIterator::operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 101 · function

```
PcpNodeIterator PcpNodeIterator::operator +(const difference_type increment) const
```

AST · строки 101–105

```
102 Объявляет — PcpNodeIterator result(*this);
103 Вызывает result.advance(increment)
104 Возвращает result
```

<a id="sym-777312"></a>

## PcpNodeIterator::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 107 · function

```
PcpNodeIterator PcpNodeIterator::operator -(const difference_type decrement) const
```

AST · строки 107–111

```
108 Объявляет — PcpNodeIterator result(*this);
109 Вызывает result.advance(-decrement)
110 Возвращает result
```

<a id="sym-777313"></a>

## PcpNodeIterator::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 113 · function

```
PcpNodeIterator & PcpNodeIterator::operator +=(const difference_type increment)
```

Границы Ctags · строки 113–116

```
114 Вызывает advance(increment)
115 Возвращает *this
```

<a id="sym-777314"></a>

## PcpNodeIterator::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 118 · function

```
PcpNodeIterator & PcpNodeIterator::operator -=(const difference_type decrement)
```

Границы Ctags · строки 118–121

```
119 Вызывает advance(-decrement)
120 Возвращает *this
```

<a id="sym-777315"></a>

## PcpNodeIterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 123 · function

```
bool PcpNodeIterator::operator ==(const PcpNodeIterator & other) const
```

Возвращает результат equal с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–125

```
124 Возвращает equal(other)
```

<a id="sym-777316"></a>

## PcpNodeIterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 127 · function

```
bool PcpNodeIterator::operator !=(const PcpNodeIterator & other) const
```

AST · строки 127–129

```
128 Возвращает !equal(other)
```

<a id="sym-777317"></a>

## PcpNodeIterator::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 131 · function

```
bool PcpNodeIterator::operator <(const PcpNodeIterator & other) const
```

AST · строки 131–134

```
132 Вызывает TF_DEV_AXIOM(_graph == other._graph)
133 Возвращает _nodeIdx < other._nodeIdx
```

<a id="sym-777318"></a>

## PcpNodeIterator::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 136 · function

```
bool PcpNodeIterator::operator <=(const PcpNodeIterator & other) const
```

AST · строки 136–139

```
137 Вызывает TF_DEV_AXIOM(_graph == other._graph)
138 Возвращает _nodeIdx <= other._nodeIdx
```

<a id="sym-777319"></a>

## PcpNodeIterator::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 141 · function

```
bool PcpNodeIterator::operator >(const PcpNodeIterator & other) const
```

AST · строки 141–144

```
142 Вызывает TF_DEV_AXIOM(_graph == other._graph)
143 Возвращает _nodeIdx > other._nodeIdx
```

<a id="sym-777320"></a>

## PcpNodeIterator::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 146 · function

```
bool PcpNodeIterator::operator >=(const PcpNodeIterator & other) const
```

AST · строки 146–149

```
147 Вызывает TF_DEV_AXIOM(_graph == other._graph)
148 Возвращает _nodeIdx >= other._nodeIdx
```

<a id="sym-777321"></a>

## PcpNodeIterator::PcpNodeIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 153 · function

```
PcpNodeIterator::PcpNodeIterator(PcpPrimIndex_Graph * graph,size_t nodeIdx)
```

AST · строки 153–154

```
153 Инициализирует — : _graph(graph), _nodeIdx(nodeIdx)
154 Пустое тело функции.
```

<a id="sym-777322"></a>

## PcpNodeIterator::increment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 156 · function

```
void PcpNodeIterator::increment()
```

AST · строки 156–156

```
156 Операция — ++_nodeIdx
```

<a id="sym-777323"></a>

## PcpNodeIterator::decrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 157 · function

```
void PcpNodeIterator::decrement()
```

AST · строки 157–157

```
157 Операция — --_nodeIdx
```

<a id="sym-777324"></a>

## PcpNodeIterator::advance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 158 · function

```
void PcpNodeIterator::advance(difference_type n)
```

AST · строки 158–158

```
158 Обновляет _nodeIdx операцией += с n
```

<a id="sym-777325"></a>

## PcpNodeIterator::distance_to

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 159 · function

```
difference_type PcpNodeIterator::distance_to(const PcpNodeIterator & other) const
```

AST · строки 159–161

```
160 Возвращает (difference_type)(other._nodeIdx) - _nodeIdx
```

<a id="sym-777326"></a>

## PcpNodeIterator::equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 162 · function

```
bool PcpNodeIterator::equal(const PcpNodeIterator & other) const
```

AST · строки 162–164

```
163 Возвращает (_graph == other._graph) & (_nodeIdx == other._nodeIdx)
```

<a id="sym-777327"></a>

## PcpNodeIterator::dereference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 165 · function

```
reference PcpNodeIterator::dereference() const
```

Возвращает результат PcpNodeRef с аргументами _graph, _nodeIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–167

```
166 Возвращает PcpNodeRef(_graph, _nodeIdx)
```

<a id="sym-777328"></a>

## PcpNodeReverseIterator::PcpNodeReverseIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 183 · function

```
PcpNodeReverseIterator::PcpNodeReverseIterator()
```

AST · строки 183–183

```
183 Пустое тело функции.
```

<a id="sym-777329"></a>

## PcpNodeReverseIterator::PcpNodeReverseIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 184 · function

```
PcpNodeReverseIterator::PcpNodeReverseIterator(const PcpNodeIterator & iter)
```

AST · строки 184–185

```
185 Инициализирует — : Tf_ProxyReferenceReverseIterator<PcpNodeIterator>(iter)
185 Пустое тело функции.
```

<a id="sym-777330"></a>

## PcpPrimIterator::_PtrProxy::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 197 · function

```
SdfSite * PcpPrimIterator::_PtrProxy::operator ->()
```

Применяет унарный оператор & к _site и возвращает результат.

AST · строки 197–197

```
197 Возвращает &_site
```

<a id="sym-777331"></a>

## PcpPrimIterator::_PtrProxy::_PtrProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 200 · function

```
PcpPrimIterator::_PtrProxy::_PtrProxy(const SdfSite & site)
```

AST · строки 200–200

```
200 Инициализирует — : _site(site)
200 Пустое тело функции.
```

<a id="sym-777332"></a>

## PcpPrimIterator::PcpPrimIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 212 · prototype

```
PCP_API PcpPrimIterator::PcpPrimIterator()
```

Реализация для этой записи пока не установлена.

<a id="sym-777333"></a>

## PcpPrimIterator::PcpPrimIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 217 · prototype

```
PCP_API PcpPrimIterator::PcpPrimIterator(const PcpPrimIndex * primIndex,size_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-777334"></a>

## PcpPrimIterator::GetNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 221 · prototype

```
PCP_API PcpNodeRef PcpPrimIterator::GetNode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777335"></a>

## PcpPrimIterator::_GetSiteRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 226 · prototype

```
PCP_API Pcp_SdSiteRef PcpPrimIterator::_GetSiteRef() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777336"></a>

## PcpPrimIterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 228 · function

```
reference PcpPrimIterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает dereference()
```

<a id="sym-777337"></a>

## PcpPrimIterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 229 · function

```
pointer PcpPrimIterator::operator ->() const
```

AST · строки 229–229

```
229 Возвращает pointer(dereference())
```

<a id="sym-777338"></a>

## PcpPrimIterator::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 230 · function

```
reference PcpPrimIterator::operator [](const difference_type index) const
```

AST · строки 230–234

```
231 Объявляет — PcpPrimIterator advanced(*this);
232 Вызывает advanced.advance(index)
233 Возвращает advanced.dereference()
```

<a id="sym-777339"></a>

## PcpPrimIterator::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 236 · function

```
difference_type PcpPrimIterator::operator -(const PcpPrimIterator & other) const
```

AST · строки 236–238

```
237 Возвращает -distance_to(other)
```

<a id="sym-777340"></a>

## PcpPrimIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 240 · function

```
PcpPrimIterator & PcpPrimIterator::operator ++()
```

Границы Ctags · строки 240–243

```
241 Вызывает increment()
242 Возвращает *this
```

<a id="sym-777341"></a>

## PcpPrimIterator::operator --

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 245 · function

```
PcpPrimIterator & PcpPrimIterator::operator --()
```

Границы Ctags · строки 245–248

```
246 Вызывает decrement()
247 Возвращает *this
```

<a id="sym-777342"></a>

## PcpPrimIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 250 · function

```
PcpPrimIterator PcpPrimIterator::operator ++(int)
```

AST · строки 250–254

```
251 Объявляет — PcpPrimIterator result(*this);
252 Вызывает increment()
253 Возвращает result
```

<a id="sym-777343"></a>

## PcpPrimIterator::operator --

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 256 · function

```
PcpPrimIterator PcpPrimIterator::operator --(int)
```

AST · строки 256–260

```
257 Объявляет — PcpPrimIterator result(*this);
258 Вызывает decrement()
259 Возвращает result
```

<a id="sym-777344"></a>

## PcpPrimIterator::operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 262 · function

```
PcpPrimIterator PcpPrimIterator::operator +(const difference_type increment) const
```

AST · строки 262–266

```
263 Объявляет — PcpPrimIterator result(*this);
264 Вызывает result.advance(increment)
265 Возвращает result
```

<a id="sym-777345"></a>

## PcpPrimIterator::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 268 · function

```
PcpPrimIterator PcpPrimIterator::operator -(const difference_type decrement) const
```

AST · строки 268–272

```
269 Объявляет — PcpPrimIterator result(*this);
270 Вызывает result.advance(-decrement)
271 Возвращает result
```

<a id="sym-777346"></a>

## PcpPrimIterator::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 274 · function

```
PcpPrimIterator & PcpPrimIterator::operator +=(const difference_type increment)
```

Границы Ctags · строки 274–277

```
275 Вызывает advance(increment)
276 Возвращает *this
```

<a id="sym-777347"></a>

## PcpPrimIterator::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 279 · function

```
PcpPrimIterator & PcpPrimIterator::operator -=(const difference_type decrement)
```

Границы Ctags · строки 279–282

```
280 Вызывает advance(-decrement)
281 Возвращает *this
```

<a id="sym-777348"></a>

## PcpPrimIterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 284 · function

```
bool PcpPrimIterator::operator ==(const PcpPrimIterator & other) const
```

Возвращает результат equal с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–286

```
285 Возвращает equal(other)
```

<a id="sym-777349"></a>

## PcpPrimIterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 288 · function

```
bool PcpPrimIterator::operator !=(const PcpPrimIterator & other) const
```

AST · строки 288–290

```
289 Возвращает !equal(other)
```

<a id="sym-777350"></a>

## PcpPrimIterator::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 292 · function

```
bool PcpPrimIterator::operator <(const PcpPrimIterator & other) const
```

AST · строки 292–295

```
293 Вызывает TF_DEV_AXIOM(_primIndex == other._primIndex)
294 Возвращает _pos < other._pos
```

<a id="sym-777351"></a>

## PcpPrimIterator::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 297 · function

```
bool PcpPrimIterator::operator <=(const PcpPrimIterator & other) const
```

AST · строки 297–300

```
298 Вызывает TF_DEV_AXIOM(_primIndex == other._primIndex)
299 Возвращает _pos <= other._pos
```

<a id="sym-777352"></a>

## PcpPrimIterator::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 302 · function

```
bool PcpPrimIterator::operator >(const PcpPrimIterator & other) const
```

AST · строки 302–305

```
303 Вызывает TF_DEV_AXIOM(_primIndex == other._primIndex)
304 Возвращает _pos > other._pos
```

<a id="sym-777353"></a>

## PcpPrimIterator::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 307 · function

```
bool PcpPrimIterator::operator >=(const PcpPrimIterator & other) const
```

AST · строки 307–310

```
308 Вызывает TF_DEV_AXIOM(_primIndex == other._primIndex)
309 Возвращает _pos >= other._pos
```

<a id="sym-777354"></a>

## PcpPrimIterator::increment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 314 · prototype

```
PCP_API void PcpPrimIterator::increment()
```

Реализация для этой записи пока не установлена.

<a id="sym-777355"></a>

## PcpPrimIterator::decrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 316 · prototype

```
PCP_API void PcpPrimIterator::decrement()
```

Реализация для этой записи пока не установлена.

<a id="sym-777356"></a>

## PcpPrimIterator::advance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 318 · prototype

```
PCP_API void PcpPrimIterator::advance(difference_type n)
```

Реализация для этой записи пока не установлена.

<a id="sym-777357"></a>

## PcpPrimIterator::distance_to

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 320 · prototype

```
PCP_API difference_type PcpPrimIterator::distance_to(const PcpPrimIterator & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777358"></a>

## PcpPrimIterator::equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 322 · prototype

```
PCP_API bool PcpPrimIterator::equal(const PcpPrimIterator & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777359"></a>

## PcpPrimIterator::dereference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 324 · prototype

```
PCP_API reference PcpPrimIterator::dereference() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777360"></a>

## PcpPrimReverseIterator::PcpPrimReverseIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 340 · function

```
PcpPrimReverseIterator::PcpPrimReverseIterator()
```

AST · строки 340–340

```
340 Пустое тело функции.
```

<a id="sym-777361"></a>

## PcpPrimReverseIterator::PcpPrimReverseIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 341 · function

```
PcpPrimReverseIterator::PcpPrimReverseIterator(const PcpPrimIterator & iter)
```

AST · строки 341–342

```
342 Инициализирует — : Tf_ProxyReferenceReverseIterator<PcpPrimIterator>(iter)
342 Пустое тело функции.
```

<a id="sym-777362"></a>

## PcpPrimReverseIterator::GetNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 344 · function

```
PcpNodeRef PcpPrimReverseIterator::GetNode() const
```

AST · строки 344–348

```
346 Объявляет — PcpPrimIterator tmp = base();
347 Возвращает (--tmp).GetNode()
```

<a id="sym-777363"></a>

## PcpPrimReverseIterator::_GetSiteRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 350 · function

```
Pcp_SdSiteRef PcpPrimReverseIterator::_GetSiteRef() const
```

AST · строки 350–354

```
352 Объявляет — PcpPrimIterator tmp = base();
353 Возвращает (--tmp)._GetSiteRef()
```

<a id="sym-777364"></a>

## PcpPropertyIterator::PcpPropertyIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 373 · prototype

```
PCP_API PcpPropertyIterator::PcpPropertyIterator()
```

Реализация для этой записи пока не установлена.

<a id="sym-777365"></a>

## PcpPropertyIterator::PcpPropertyIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 378 · prototype

```
PCP_API PcpPropertyIterator::PcpPropertyIterator(const PcpPropertyIndex & index,size_t pos=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-777366"></a>

## PcpPropertyIterator::GetNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 382 · prototype

```
PCP_API PcpNodeRef PcpPropertyIterator::GetNode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777367"></a>

## PcpPropertyIterator::IsLocal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 387 · prototype

```
PCP_API bool PcpPropertyIterator::IsLocal() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777368"></a>

## PcpPropertyIterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 389 · function

```
reference PcpPropertyIterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–389

```
389 Возвращает dereference()
```

<a id="sym-777369"></a>

## PcpPropertyIterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 390 · function

```
pointer PcpPropertyIterator::operator ->() const
```

AST · строки 390–390

```
390 Возвращает &(dereference())
```

<a id="sym-777370"></a>

## PcpPropertyIterator::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 391 · function

```
reference PcpPropertyIterator::operator [](const difference_type index) const
```

AST · строки 391–395

```
392 Объявляет — PcpPropertyIterator advanced(*this);
393 Вызывает advanced.advance(index)
394 Возвращает advanced.dereference()
```

<a id="sym-777371"></a>

## PcpPropertyIterator::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 397 · function

```
difference_type PcpPropertyIterator::operator -(const PcpPropertyIterator & other) const
```

AST · строки 397–399

```
398 Возвращает -distance_to(other)
```

<a id="sym-777372"></a>

## PcpPropertyIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 401 · function

```
PcpPropertyIterator & PcpPropertyIterator::operator ++()
```

Границы Ctags · строки 401–404

```
402 Вызывает increment()
403 Возвращает *this
```

<a id="sym-777373"></a>

## PcpPropertyIterator::operator --

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 406 · function

```
PcpPropertyIterator & PcpPropertyIterator::operator --()
```

Границы Ctags · строки 406–409

```
407 Вызывает decrement()
408 Возвращает *this
```

<a id="sym-777374"></a>

## PcpPropertyIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 411 · function

```
PcpPropertyIterator PcpPropertyIterator::operator ++(int)
```

AST · строки 411–415

```
412 Объявляет — PcpPropertyIterator result(*this);
413 Вызывает increment()
414 Возвращает result
```

<a id="sym-777375"></a>

## PcpPropertyIterator::operator --

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 417 · function

```
PcpPropertyIterator PcpPropertyIterator::operator --(int)
```

AST · строки 417–421

```
418 Объявляет — PcpPropertyIterator result(*this);
419 Вызывает decrement()
420 Возвращает result
```

<a id="sym-777376"></a>

## PcpPropertyIterator::operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 423 · function

```
PcpPropertyIterator PcpPropertyIterator::operator +(const difference_type increment) const
```

AST · строки 423–427

```
424 Объявляет — PcpPropertyIterator result(*this);
425 Вызывает result.advance(increment)
426 Возвращает result
```

<a id="sym-777377"></a>

## PcpPropertyIterator::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 429 · function

```
PcpPropertyIterator PcpPropertyIterator::operator -(const difference_type decrement) const
```

AST · строки 429–433

```
430 Объявляет — PcpPropertyIterator result(*this);
431 Вызывает result.advance(-decrement)
432 Возвращает result
```

<a id="sym-777378"></a>

## PcpPropertyIterator::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 435 · function

```
PcpPropertyIterator & PcpPropertyIterator::operator +=(const difference_type increment)
```

Границы Ctags · строки 435–438

```
436 Вызывает advance(increment)
437 Возвращает *this
```

<a id="sym-777379"></a>

## PcpPropertyIterator::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 440 · function

```
PcpPropertyIterator & PcpPropertyIterator::operator -=(const difference_type decrement)
```

Границы Ctags · строки 440–443

```
441 Вызывает advance(-decrement)
442 Возвращает *this
```

<a id="sym-777380"></a>

## PcpPropertyIterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 445 · function

```
bool PcpPropertyIterator::operator ==(const PcpPropertyIterator & other) const
```

Возвращает результат equal с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–447

```
446 Возвращает equal(other)
```

<a id="sym-777381"></a>

## PcpPropertyIterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 449 · function

```
bool PcpPropertyIterator::operator !=(const PcpPropertyIterator & other) const
```

AST · строки 449–451

```
450 Возвращает !equal(other)
```

<a id="sym-777382"></a>

## PcpPropertyIterator::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 453 · function

```
bool PcpPropertyIterator::operator <(const PcpPropertyIterator & other) const
```

AST · строки 453–456

```
454 Вызывает TF_DEV_AXIOM(_propertyIndex == other._propertyIndex)
455 Возвращает _pos < other._pos
```

<a id="sym-777383"></a>

## PcpPropertyIterator::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 458 · function

```
bool PcpPropertyIterator::operator <=(const PcpPropertyIterator & other) const
```

AST · строки 458–461

```
459 Вызывает TF_DEV_AXIOM(_propertyIndex == other._propertyIndex)
460 Возвращает _pos <= other._pos
```

<a id="sym-777384"></a>

## PcpPropertyIterator::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 463 · function

```
bool PcpPropertyIterator::operator >(const PcpPropertyIterator & other) const
```

AST · строки 463–466

```
464 Вызывает TF_DEV_AXIOM(_propertyIndex == other._propertyIndex)
465 Возвращает _pos > other._pos
```

<a id="sym-777385"></a>

## PcpPropertyIterator::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 468 · function

```
bool PcpPropertyIterator::operator >=(const PcpPropertyIterator & other) const
```

AST · строки 468–471

```
469 Вызывает TF_DEV_AXIOM(_propertyIndex == other._propertyIndex)
470 Возвращает _pos >= other._pos
```

<a id="sym-777386"></a>

## PcpPropertyIterator::increment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 475 · prototype

```
PCP_API void PcpPropertyIterator::increment()
```

Реализация для этой записи пока не установлена.

<a id="sym-777387"></a>

## PcpPropertyIterator::decrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 477 · prototype

```
PCP_API void PcpPropertyIterator::decrement()
```

Реализация для этой записи пока не установлена.

<a id="sym-777388"></a>

## PcpPropertyIterator::advance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 479 · prototype

```
PCP_API void PcpPropertyIterator::advance(difference_type n)
```

Реализация для этой записи пока не установлена.

<a id="sym-777389"></a>

## PcpPropertyIterator::distance_to

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 481 · prototype

```
PCP_API difference_type PcpPropertyIterator::distance_to(const PcpPropertyIterator & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777390"></a>

## PcpPropertyIterator::equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 483 · prototype

```
PCP_API bool PcpPropertyIterator::equal(const PcpPropertyIterator & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777391"></a>

## PcpPropertyIterator::dereference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 485 · prototype

```
PCP_API reference PcpPropertyIterator::dereference() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777392"></a>

## PcpPropertyReverseIterator::PcpPropertyReverseIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 501 · function

```
PcpPropertyReverseIterator::PcpPropertyReverseIterator()
```

AST · строки 501–501

```
501 Пустое тело функции.
```

<a id="sym-777393"></a>

## PcpPropertyReverseIterator::PcpPropertyReverseIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 502 · function

```
PcpPropertyReverseIterator::PcpPropertyReverseIterator(const PcpPropertyIterator & iter)
```

AST · строки 502–503

```
503 Инициализирует — : std::reverse_iterator<PcpPropertyIterator>(iter)
503 Пустое тело функции.
```

<a id="sym-777394"></a>

## PcpPropertyReverseIterator::GetNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 505 · function

```
PcpNodeRef PcpPropertyReverseIterator::GetNode() const
```

AST · строки 505–509

```
507 Объявляет — PcpPropertyIterator tmp = base();
508 Возвращает (--tmp).GetNode()
```

<a id="sym-777395"></a>

## PcpPropertyReverseIterator::IsLocal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 511 · function

```
bool PcpPropertyReverseIterator::IsLocal() const
```

AST · строки 511–515

```
513 Объявляет — PcpPropertyIterator tmp = base();
514 Возвращает (--tmp).IsLocal()
```

<a id="sym-777396"></a>

## PCP_DEFINE_RANGE

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 567 · prototype

```
PCP_DEFINE_RANGE(PcpNodeRange,PcpNodeIterator,PcpNodeReverseIterator)
```

[Одноимённые определения макроса](macros.md#macro-1640)

<a id="sym-777397"></a>

## PCP_DEFINE_RANGE

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 568 · prototype

```
PCP_DEFINE_RANGE(PcpPrimRange,PcpPrimIterator,PcpPrimReverseIterator)
```

[Одноимённые определения макроса](macros.md#macro-1640)

<a id="sym-777398"></a>

## PCP_DEFINE_RANGE

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/iterator.h, строка 569 · prototype

```
PCP_DEFINE_RANGE(PcpPropertyRange,PcpPropertyIterator,PcpPropertyReverseIterator)
```

[Одноимённые определения макроса](macros.md#macro-1640)

<a id="sym-777399"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerRelocatesEditBuilder.h, строка 24 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE SDF_DECLARE_HANDLES(SdfLayer)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-777400"></a>

## TF_DECLARE_WEAK_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerRelocatesEditBuilder.h, строка 25 · prototype

```
TF_DECLARE_WEAK_PTRS(PcpLayerStack)
```

[Одноимённые определения макроса](macros.md#macro-1867)

<a id="sym-777401"></a>

## PcpLayerRelocatesEditBuilder::PcpLayerRelocatesEditBuilder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerRelocatesEditBuilder.h, строка 60 · prototype

```
PCP_API PcpLayerRelocatesEditBuilder::PcpLayerRelocatesEditBuilder(const PcpLayerStackPtr & layerStack,const SdfLayerHandle & addNewRelocatesLayer=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-777402"></a>

## PcpLayerRelocatesEditBuilder::Relocate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerRelocatesEditBuilder.h, строка 134 · prototype

```
PCP_API bool PcpLayerRelocatesEditBuilder::Relocate(const SdfPath & sourcePath,const SdfPath & targetPath,std::string * whyNot=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-777403"></a>

## PcpLayerRelocatesEditBuilder::RemoveRelocate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerRelocatesEditBuilder.h, строка 152 · prototype

```
PCP_API bool PcpLayerRelocatesEditBuilder::RemoveRelocate(const SdfPath & sourcePath,std::string * whyNot=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-777404"></a>

## PcpLayerRelocatesEditBuilder::GetEdits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerRelocatesEditBuilder.h, строка 177 · prototype

```
PCP_API LayerRelocatesEdits PcpLayerRelocatesEditBuilder::GetEdits() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777405"></a>

## PcpLayerRelocatesEditBuilder::GetEditedRelocatesMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerRelocatesEditBuilder.h, строка 181 · prototype

```
PCP_API const SdfRelocatesMap & PcpLayerRelocatesEditBuilder::GetEditedRelocatesMap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777406"></a>

## PcpLayerRelocatesEditBuilder::_UpdateExistingRelocates

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerRelocatesEditBuilder.h, строка 184 · prototype

```
void PcpLayerRelocatesEditBuilder::_UpdateExistingRelocates(const SdfPath & source,const SdfPath & target)
```

Реализация для этой записи пока не установлена.

<a id="sym-777407"></a>

## PcpLayerRelocatesEditBuilder::_RemoveRelocatesWithErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerRelocatesEditBuilder.h, строка 187 · prototype

```
void PcpLayerRelocatesEditBuilder::_RemoveRelocatesWithErrors(const PcpErrorVector & errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-777408"></a>

## Pcp_ModifyRelocates

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerRelocatesEditBuilder.h, строка 204 · prototype

```
bool Pcp_ModifyRelocates(SdfRelocates * relocates,const SdfPath & oldPath,const SdfPath & newPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-777409"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 29 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_REF_PTRS(SdfLayer)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-777410"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 30 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(PcpLayerStack)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-777411"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 31 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(Pcp_LayerStackRegistry)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-777412"></a>

## PcpLayerStack::PcpLayerStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 51 · prototype

```
PcpLayerStack::PcpLayerStack(const PcpLayerStack &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-777413"></a>

## PcpLayerStack::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 52 · prototype

```
PcpLayerStack & PcpLayerStack::operator =(const PcpLayerStack &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-777414"></a>

## PcpLayerStack::~PcpLayerStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 57 · prototype

```
PCP_API PcpLayerStack::~PcpLayerStack()
```

Реализация для этой записи пока не установлена.

<a id="sym-777415"></a>

## PcpLayerStack::GetIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 61 · prototype

```
PCP_API const PcpLayerStackIdentifier & PcpLayerStack::GetIdentifier() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777416"></a>

## PcpLayerStack::IsUsd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 64 · function

```
bool PcpLayerStack::IsUsd() const
```

AST · строки 64–66

```
65 Возвращает _isUsd
```

<a id="sym-777417"></a>

## PcpLayerStack::GetLayers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 72 · prototype

```
PCP_API const SdfLayerRefPtrVector & PcpLayerStack::GetLayers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777418"></a>

## PcpLayerStack::GetSessionLayers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 77 · prototype

```
PCP_API SdfLayerHandleVector PcpLayerStack::GetSessionLayers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777419"></a>

## PcpLayerStack::GetLayerTree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 82 · prototype

```
PCP_API const SdfLayerTreeHandle & PcpLayerStack::GetLayerTree() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777420"></a>

## PcpLayerStack::GetSessionLayerTree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 87 · prototype

```
PCP_API const SdfLayerTreeHandle & PcpLayerStack::GetSessionLayerTree() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777421"></a>

## PcpLayerStack::GetLayerOffsetForLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 92 · prototype

```
PCP_API const SdfLayerOffset * PcpLayerStack::GetLayerOffsetForLayer(const SdfLayerHandle &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777422"></a>

## PcpLayerStack::GetLayerOffsetForLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 97 · prototype

```
PCP_API const SdfLayerOffset * PcpLayerStack::GetLayerOffsetForLayer(const SdfLayerRefPtr &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777423"></a>

## PcpLayerStack::GetLayerOffsetForLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 102 · prototype

```
PCP_API const SdfLayerOffset * PcpLayerStack::GetLayerOffsetForLayer(size_t layerIdx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777424"></a>

## PcpLayerStack::GetMutedLayers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 107 · prototype

```
PCP_API const std::set<std::string> & PcpLayerStack::GetMutedLayers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777425"></a>

## PcpLayerStack::GetLocalErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 110 · function

```
PcpErrorVector PcpLayerStack::GetLocalErrors() const
```

AST · строки 110–112

```
111 Возвращает _localErrors ? *_localErrors.get() : PcpErrorVector()
```

<a id="sym-777426"></a>

## PcpLayerStack::HasLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 117 · prototype

```
PCP_API bool PcpLayerStack::HasLayer(const SdfLayerHandle & layer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777427"></a>

## PcpLayerStack::HasLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 119 · prototype

```
PCP_API bool PcpLayerStack::HasLayer(const SdfLayerRefPtr & layer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777428"></a>

## PcpLayerStack::GetExpressionVariables

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 122 · function

```
const PcpExpressionVariables & PcpLayerStack::GetExpressionVariables() const
```

Границы Ctags · строки 122–123

```
123 Возвращает *_expressionVariables
```

<a id="sym-777429"></a>

## PcpLayerStack::GetExpressionVariableDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 129 · function

```
const std::unordered_set<std::string> & PcpLayerStack::GetExpressionVariableDependencies() const
```

AST · строки 129–130

```
130 Возвращает _expressionVariableDependencies
```

<a id="sym-777430"></a>

## PcpLayerStack::GetTimeCodesPerSecond

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 135 · function

```
double PcpLayerStack::GetTimeCodesPerSecond() const
```

AST · строки 135–135

```
135 Возвращает _timeCodesPerSecond
```

<a id="sym-777431"></a>

## PcpLayerStack::GetRelocatesSourceToTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 147 · prototype

```
PCP_API const SdfRelocatesMap & PcpLayerStack::GetRelocatesSourceToTarget() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777432"></a>

## PcpLayerStack::GetRelocatesTargetToSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 153 · prototype

```
PCP_API const SdfRelocatesMap & PcpLayerStack::GetRelocatesTargetToSource() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777433"></a>

## PcpLayerStack::GetIncrementalRelocatesSourceToTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 164 · prototype

```
PCP_API const SdfRelocatesMap & PcpLayerStack::GetIncrementalRelocatesSourceToTarget() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777434"></a>

## PcpLayerStack::GetIncrementalRelocatesTargetToSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 171 · prototype

```
PCP_API const SdfRelocatesMap & PcpLayerStack::GetIncrementalRelocatesTargetToSource() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777435"></a>

## PcpLayerStack::GetPathsToPrimsWithRelocates

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 176 · prototype

```
PCP_API const SdfPathVector & PcpLayerStack::GetPathsToPrimsWithRelocates() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777436"></a>

## PcpLayerStack::Apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 198 · prototype

```
PCP_API void PcpLayerStack::Apply(const PcpLayerStackChanges & changes,PcpLifeboat * lifeboat)
```

Реализация для этой записи пока не установлена.

<a id="sym-777437"></a>

## PcpLayerStack::GetExpressionForRelocatesAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 206 · prototype

```
PCP_API PcpMapExpression PcpLayerStack::GetExpressionForRelocatesAtPath(const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-777438"></a>

## PcpLayerStack::HasRelocates

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 211 · prototype

```
PCP_API bool PcpLayerStack::HasRelocates() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777439"></a>

## PcpLayerStack::PcpLayerStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 225 · prototype

```
PcpLayerStack::PcpLayerStack(const PcpLayerStackIdentifier & identifier,const Pcp_LayerStackRegistry & registry)
```

Комментарий исходника

```
Construct a layer stack for the given \p identifier that will be
installed into \p registry. This installation is managed by
\p registry and does not occur within the c'tor. See comments on
_registry for more details.
```

<a id="sym-777440"></a>

## PcpLayerStack::_BlowLayers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 228 · prototype

```
void PcpLayerStack::_BlowLayers()
```

Реализация для этой записи пока не установлена.

<a id="sym-777441"></a>

## PcpLayerStack::_BlowRelocations

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 229 · prototype

```
void PcpLayerStack::_BlowRelocations()
```

Реализация для этой записи пока не установлена.

<a id="sym-777442"></a>

## PcpLayerStack::_Compute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 230 · prototype

```
void PcpLayerStack::_Compute(const std::string & fileFormatTarget,const Pcp_MutedLayers & mutedLayers)
```

Реализация для этой записи пока не установлена.

<a id="sym-777443"></a>

## PcpLayerStack::_BuildLayerStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 233 · prototype

```
SdfLayerTreeHandle PcpLayerStack::_BuildLayerStack(const SdfLayerHandle & layer,const SdfLayerOffset & offset,double layerTcps,const ArResolverContext & pathResolverContext,const SdfLayer::FileFormatArguments & layerArgs,const std::string & sessionOwner,const Pcp_MutedLayers & mutedLayers,SdfLayerHandleSet * seenLayers,PcpErrorVector * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-777444"></a>

## PcpLayerStack::_SublayerSourceInfo::_SublayerSourceInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 285 · prototype

```
PcpLayerStack::_SublayerSourceInfo::_SublayerSourceInfo()
```

Явное объявление · строки 285–285

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-777445"></a>

## PcpLayerStack::_SublayerSourceInfo::_SublayerSourceInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 286 · function

```
PcpLayerStack::_SublayerSourceInfo::_SublayerSourceInfo(const SdfLayerHandle & layer_,const std::string & authoredSublayerPath_,const std::string & computedSublayerPath_)
```

AST · строки 286–292

```
290 Инициализирует — : layer(layer_) , authoredSublayerPath(authoredSublayerPath_) , computedSublayerPath(computedSublayerPath_)
292 Пустое тело функции.
```

<a id="sym-777446"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 337 · prototype

```
PCP_API std::ostream & operator <<(std::ostream &,const PcpLayerStackPtr &)
```

Реализация для этой записи пока не установлена.

<a id="sym-777447"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 339 · prototype

```
PCP_API std::ostream & operator <<(std::ostream &,const PcpLayerStackRefPtr &)
```

Реализация для этой записи пока не установлена.

<a id="sym-777448"></a>

## Pcp_IsValidRelocatesEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 346 · prototype

```
bool Pcp_IsValidRelocatesEntry(const SdfPath & source,const SdfPath & target,std::string * errorMessage)
```

Реализация для этой записи пока не установлена.

<a id="sym-777449"></a>

## Pcp_BuildRelocateMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 351 · prototype

```
void Pcp_BuildRelocateMap(const std::vector<std::pair<SdfLayerHandle,SdfRelocates>> & layerRelocates,SdfRelocatesMap * relocatesMap,PcpErrorVector * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-777450"></a>

## Pcp_ComputeRelocationsForLayerStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 360 · prototype

```
void Pcp_ComputeRelocationsForLayerStack(const PcpLayerStack & layerStack,SdfRelocatesMap * relocatesSourceToTarget,SdfRelocatesMap * relocatesTargetToSource,SdfRelocatesMap * incrementalRelocatesSourceToTarget,SdfRelocatesMap * incrementalRelocatesTargetToSource,SdfPathVector * relocatesPrimPaths,PcpErrorVector * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-777451"></a>

## Pcp_NeedToRecomputeDueToAssetPathChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 375 · prototype

```
bool Pcp_NeedToRecomputeDueToAssetPathChange(const PcpLayerStackPtr & layerStack)
```

Реализация для этой записи пока не установлена.

<a id="sym-777452"></a>

## Pcp_NeedToRecomputeLayerStackTimeCodesPerSecond

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStack.h, строка 381 · prototype

```
bool Pcp_NeedToRecomputeLayerStackTimeCodesPerSecond(const PcpLayerStackPtr & layerStack,const SdfLayerHandle & changedLayer)
```

Реализация для этой записи пока не установлена.

<a id="sym-777453"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStackIdentifier.h, строка 23 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE SDF_DECLARE_HANDLES(SdfLayer)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-777454"></a>

## PcpLayerStackIdentifier::PcpLayerStackIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStackIdentifier.h, строка 37 · prototype

```
PCP_API PcpLayerStackIdentifier::PcpLayerStackIdentifier()
```

Реализация для этой записи пока не установлена.

<a id="sym-777455"></a>

## PcpLayerStackIdentifier::PcpLayerStackIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStackIdentifier.h, строка 42 · prototype

```
PCP_API PcpLayerStackIdentifier::PcpLayerStackIdentifier(const SdfLayerHandle & rootLayer,const SdfLayerHandle & sessionLayer=TfNullPtr,const ArResolverContext & pathResolverContext=ArResolverContext (),const PcpExpressionVariablesSource & expressionVariablesOverrideSource=PcpExpressionVariablesSource ())
```

Реализация для этой записи пока не установлена.

<a id="sym-777456"></a>

## PcpLayerStackIdentifier::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStackIdentifier.h, строка 52 · prototype

```
PCP_API PcpLayerStackIdentifier & PcpLayerStackIdentifier::operator =(const PcpLayerStackIdentifier &)
```

Реализация для этой записи пока не установлена.

<a id="sym-777457"></a>

## PcpLayerStackIdentifier::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStackIdentifier.h, строка 56 · prototype

```
PCP_API PcpLayerStackIdentifier::operator bool() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777458"></a>

## PcpLayerStackIdentifier::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStackIdentifier.h, строка 60 · prototype

```
PCP_API bool PcpLayerStackIdentifier::operator ==(const This & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777459"></a>

## PcpLayerStackIdentifier::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStackIdentifier.h, строка 61 · function

```
bool PcpLayerStackIdentifier::operator !=(const This & rhs) const
```

AST · строки 61–64

```
63 Возвращает !(rhs == *this)
```

<a id="sym-777460"></a>

## PcpLayerStackIdentifier::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStackIdentifier.h, строка 67 · prototype

```
PCP_API bool PcpLayerStackIdentifier::operator <(const This & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777461"></a>

## PcpLayerStackIdentifier::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStackIdentifier.h, строка 68 · function

```
bool PcpLayerStackIdentifier::operator <=(const This & rhs) const
```

AST · строки 68–71

```
70 Возвращает !(rhs < *this)
```

<a id="sym-777462"></a>

## PcpLayerStackIdentifier::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStackIdentifier.h, строка 72 · function

```
bool PcpLayerStackIdentifier::operator >(const This & rhs) const
```

AST · строки 72–75

```
74 Возвращает rhs < *this
```

<a id="sym-777463"></a>

## PcpLayerStackIdentifier::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStackIdentifier.h, строка 76 · function

```
bool PcpLayerStackIdentifier::operator >=(const This & rhs) const
```

AST · строки 76–79

```
78 Возвращает !(*this < rhs)
```

<a id="sym-777464"></a>

## PcpLayerStackIdentifier::Hash::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStackIdentifier.h, строка 83 · function

```
size_t PcpLayerStackIdentifier::Hash::operator ()(const This & x) const
```

Возвращает результат x.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает x.GetHash()
```

<a id="sym-777465"></a>

## PcpLayerStackIdentifier::GetHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStackIdentifier.h, строка 88 · function

```
size_t PcpLayerStackIdentifier::GetHash() const
```

AST · строки 88–91

```
90 Возвращает _hash
```

<a id="sym-777466"></a>

## PcpLayerStackIdentifier::_ComputeHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStackIdentifier.h, строка 108 · prototype

```
size_t PcpLayerStackIdentifier::_ComputeHash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777467"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStackIdentifier.h, строка 116 · function

```
void TfHashAppend(HashState & h,const PcpLayerStackIdentifier & x)
```

AST · строки 116–119

```
118 Вызывает h.Append(x.GetHash())
```

<a id="sym-777468"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStackIdentifier.h, строка 123 · function

```
size_t hash_value(const PcpLayerStackIdentifier & x)
```

AST · строки 123–126

```
125 Возвращает TfHash{}(x)
```

<a id="sym-777469"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStackIdentifier.h, строка 129 · prototype

```
PCP_API std::ostream & operator <<(std::ostream &,const PcpLayerStackIdentifier &)
```

Реализация для этой записи пока не установлена.

<a id="sym-777470"></a>

## PcpIdentifierFormatBaseName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStackIdentifier.h, строка 135 · prototype

```
PCP_API std::ostream & PcpIdentifierFormatBaseName(std::ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-777471"></a>

## PcpIdentifierFormatRealPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStackIdentifier.h, строка 141 · prototype

```
PCP_API std::ostream & PcpIdentifierFormatRealPath(std::ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-777472"></a>

## PcpIdentifierFormatIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/layerStackIdentifier.h, строка 148 · prototype

```
PCP_API std::ostream & PcpIdentifierFormatIdentifier(std::ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-777473"></a>

## PcpMapExpression::Evaluate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 49 · prototype

```
PCP_API const Value & PcpMapExpression::Evaluate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777474"></a>

## PcpMapExpression::PcpMapExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 52 · prototype

```
PcpMapExpression::PcpMapExpression()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-777475"></a>

## PcpMapExpression::~PcpMapExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 54 · prototype

```
PcpMapExpression::~PcpMapExpression()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-777476"></a>

## PcpMapExpression::Swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 57 · function

```
void PcpMapExpression::Swap(PcpMapExpression & other)
```

Передаёт управление _node.swap с аргументами other._node. Сам вызов записан как отдельная инструкция.

AST · строки 57–59

```
58 Вызывает _node.swap(other._node)
```

<a id="sym-777477"></a>

## PcpMapExpression::IsNull

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 62 · function

```
bool PcpMapExpression::IsNull() const
```

Возвращает результат применения оператора ! к _node.

AST · строки 62–64

```
63 Возвращает !_node
```

<a id="sym-777478"></a>

## PcpMapExpression::Identity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 71 · prototype

```
PCP_API PcpMapExpression PcpMapExpression::Identity()
```

Реализация для этой записи пока не установлена.

<a id="sym-777479"></a>

## PcpMapExpression::Constant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 75 · prototype

```
PCP_API PcpMapExpression PcpMapExpression::Constant(const Value & constValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-777480"></a>

## PcpMapExpression::Variable::Variable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 81 · prototype

```
PcpMapExpression::Variable::Variable(Variable const &)
```

Явное объявление · строки 81–81

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-777481"></a>

## PcpMapExpression::Variable::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 82 · prototype

```
Variable & PcpMapExpression::Variable::operator =(Variable const &)
```

Явное объявление · строки 82–82

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-777482"></a>

## PcpMapExpression::Variable::Variable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 84 · prototype

```
PcpMapExpression::Variable::Variable()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-777483"></a>

## PcpMapExpression::Variable::~Variable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 85 · prototype

```
PcpMapExpression::Variable::~Variable()
```

Реализация для этой записи пока не установлена.

<a id="sym-777484"></a>

## PcpMapExpression::Variable::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 87 · prototype

```
const Value & PcpMapExpression::Variable::GetValue() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777485"></a>

## PcpMapExpression::Variable::SetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 90 · prototype

```
void PcpMapExpression::Variable::SetValue(Value && value)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777486"></a>

## PcpMapExpression::Variable::GetExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 93 · prototype

```
PcpMapExpression PcpMapExpression::Variable::GetExpression() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777487"></a>

## PcpMapExpression::NewVariable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 106 · prototype

```
PCP_API VariableUniquePtr PcpMapExpression::NewVariable(Value && initialValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-777488"></a>

## PcpMapExpression::Compose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 111 · prototype

```
PCP_API PcpMapExpression PcpMapExpression::Compose(const PcpMapExpression & f) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777489"></a>

## PcpMapExpression::Inverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 115 · prototype

```
PCP_API PcpMapExpression PcpMapExpression::Inverse() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777490"></a>

## PcpMapExpression::AddRootIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 120 · prototype

```
PCP_API PcpMapExpression PcpMapExpression::AddRootIdentity() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777491"></a>

## PcpMapExpression::IsConstantIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 123 · function

```
bool PcpMapExpression::IsConstantIdentity() const
```

AST · строки 123–126

```
124 Возвращает _node && _node->key.op == _OpConstant && _node->key.valueForConstant.IsIdentity()
```

<a id="sym-777492"></a>

## PcpMapExpression::IsIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 137 · function

```
bool PcpMapExpression::IsIdentity() const
```

AST · строки 137–139

```
138 Возвращает Evaluate().IsIdentity()
```

<a id="sym-777493"></a>

## PcpMapExpression::MapSourceToTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 143 · function

```
SdfPath PcpMapExpression::MapSourceToTarget(const SdfPath & path) const
```

AST · строки 143–145

```
144 Возвращает Evaluate().MapSourceToTarget(path)
```

<a id="sym-777494"></a>

## PcpMapExpression::MapTargetToSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 149 · function

```
SdfPath PcpMapExpression::MapTargetToSource(const SdfPath & path) const
```

AST · строки 149–151

```
150 Возвращает Evaluate().MapTargetToSource(path)
```

<a id="sym-777495"></a>

## PcpMapExpression::GetTimeOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 154 · function

```
const SdfLayerOffset & PcpMapExpression::GetTimeOffset() const
```

Границы Ctags · строки 154–156

```
155 Возвращает Evaluate().GetTimeOffset()
```

<a id="sym-777496"></a>

## PcpMapExpression::GetString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 160 · function

```
std::string PcpMapExpression::GetString() const
```

AST · строки 160–162

```
161 Возвращает Evaluate().GetString()
```

<a id="sym-777497"></a>

## PcpMapExpression::PcpMapExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 174 · function

```
PcpMapExpression::PcpMapExpression(const _NodeRefPtr & node)
```

AST · строки 174–174

```
174 Инициализирует — : _node(node)
174 Пустое тело функции.
```

<a id="sym-777498"></a>

## PcpMapExpression::_Node::_Node

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 186 · prototype

```
PcpMapExpression::_Node::_Node(const _Node &)
```

Явное объявление · строки 186–186

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-777499"></a>

## PcpMapExpression::_Node::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 187 · prototype

```
_Node & PcpMapExpression::_Node::operator =(const _Node &)
```

Явное объявление · строки 187–187

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-777500"></a>

## PcpMapExpression::_Node::Key::Key

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 201 · function

```
PcpMapExpression::_Node::Key::Key(_Op op_,const _NodeRefPtr & arg1_,const _NodeRefPtr & arg2_,const Value & valueForConstant_)
```

AST · строки 201–209

```
205 Инициализирует — : op(op_) , arg1(arg1_) , arg2(arg2_) , valueForConstant(valueForConstant_)
209 Пустое тело функции.
```

<a id="sym-777501"></a>

## PcpMapExpression::_Node::Key::GetHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 210 · prototype

```
size_t PcpMapExpression::_Node::Key::GetHash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777502"></a>

## PcpMapExpression::_Node::Key::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 211 · prototype

```
bool PcpMapExpression::_Node::Key::operator ==(const Key & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777503"></a>

## PcpMapExpression::_Node::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 223 · prototype

```
_NodeRefPtr PcpMapExpression::_Node::New(_Op op,const _NodeRefPtr & arg1=_NodeRefPtr (),const _NodeRefPtr & arg2=_NodeRefPtr (),const Value & valueForConstant=Value ())
```

Реализация для этой записи пока не установлена.

<a id="sym-777504"></a>

## PcpMapExpression::_Node::~_Node

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 227 · prototype

```
PcpMapExpression::_Node::~_Node()
```

Реализация для этой записи пока не установлена.

<a id="sym-777505"></a>

## PcpMapExpression::_Node::EvaluateAndCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 230 · prototype

```
const Value & PcpMapExpression::_Node::EvaluateAndCache() const
```

Комментарий исходника

```
Evaluate (and internally cache) the value of this node.
```

<a id="sym-777506"></a>

## PcpMapExpression::_Node::SetValueForVariable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 233 · prototype

```
void PcpMapExpression::_Node::SetValueForVariable(Value && newValue)
```

Комментарий исходника

```
For _OpVariable nodes, sets the variable's value.
```

<a id="sym-777507"></a>

## PcpMapExpression::_Node::GetValueForVariable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 236 · function

```
const Value & PcpMapExpression::_Node::GetValueForVariable() const
```

Границы Ctags · строки 236–238

```
237 Возвращает _valueForVariable
```

<a id="sym-777508"></a>

## PcpMapExpression::_Node::_Node

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 241 · prototype

```
PcpMapExpression::_Node::_Node(const Key & key_)
```

Реализация для этой записи пока не установлена.

<a id="sym-777509"></a>

## PcpMapExpression::_Node::_Invalidate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 242 · prototype

```
void PcpMapExpression::_Node::_Invalidate()
```

Реализация для этой записи пока не установлена.

<a id="sym-777510"></a>

## PcpMapExpression::_Node::_EvaluateUncached

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 243 · prototype

```
Value PcpMapExpression::_Node::_EvaluateUncached() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777511"></a>

## PcpMapExpression::_Node::_ExpressionTreeAlwaysHasIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapExpression.h, строка 247 · prototype

```
bool PcpMapExpression::_Node::_ExpressionTreeAlwaysHasIdentity(const Key & key)
```

Комментарий исходника

```
Helper to determine if the expression tree indicated by key
will always contains the root identity.
```

<a id="sym-777512"></a>

## PcpMapFunction::PcpMapFunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 73 · prototype

```
PcpMapFunction::PcpMapFunction()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-777513"></a>

## PcpMapFunction::Create

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 83 · prototype

```
PCP_API PcpMapFunction PcpMapFunction::Create(const PathMap & sourceToTargetMap,const SdfLayerOffset & offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-777514"></a>

## PcpMapFunction::Identity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 88 · prototype

```
PCP_API const PcpMapFunction & PcpMapFunction::Identity()
```

Реализация для этой записи пока не установлена.

<a id="sym-777515"></a>

## PcpMapFunction::IdentityPathMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 92 · prototype

```
PCP_API const PathMap & PcpMapFunction::IdentityPathMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-777516"></a>

## PcpMapFunction::Swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 96 · prototype

```
PCP_API void PcpMapFunction::Swap(PcpMapFunction & map)
```

Реализация для этой записи пока не установлена.

<a id="sym-777517"></a>

## PcpMapFunction::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 97 · function

```
void PcpMapFunction::swap(PcpMapFunction & map)
```

Передаёт управление Swap с аргументами map. Сам вызов записан как отдельная инструкция.

AST · строки 97–97

```
97 Вызывает Swap(map)
```

<a id="sym-777518"></a>

## PcpMapFunction::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 101 · prototype

```
PCP_API bool PcpMapFunction::operator ==(const PcpMapFunction & map) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777519"></a>

## PcpMapFunction::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 105 · prototype

```
PCP_API bool PcpMapFunction::operator !=(const PcpMapFunction & map) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777520"></a>

## PcpMapFunction::IsNull

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 110 · prototype

```
PCP_API bool PcpMapFunction::IsNull() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777521"></a>

## PcpMapFunction::IsIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 115 · prototype

```
PCP_API bool PcpMapFunction::IsIdentity() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777522"></a>

## PcpMapFunction::IsIdentityPathMapping

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 121 · prototype

```
PCP_API bool PcpMapFunction::IsIdentityPathMapping() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777523"></a>

## PcpMapFunction::HasRootIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 125 · function

```
bool PcpMapFunction::HasRootIdentity() const
```

AST · строки 125–125

```
125 Возвращает _data.hasRootIdentity
```

<a id="sym-777524"></a>

## PcpMapFunction::MapSourceToTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 130 · prototype

```
PCP_API SdfPath PcpMapFunction::MapSourceToTarget(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777525"></a>

## PcpMapFunction::MapTargetToSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 135 · prototype

```
PCP_API SdfPath PcpMapFunction::MapTargetToSource(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777526"></a>

## PcpMapFunction::MapSourceToTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 152 · prototype

```
PCP_API SdfPathExpression PcpMapFunction::MapSourceToTarget(const SdfPathExpression & pathExpr,std::vector<SdfPathExpression::PathPattern> * unmappedPatterns=nullptr,std::vector<SdfPathExpression::ExpressionReference> * unmappedRefs=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777527"></a>

## PcpMapFunction::MapTargetToSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 175 · prototype

```
PCP_API SdfPathExpression PcpMapFunction::MapTargetToSource(const SdfPathExpression & pathExpr,std::vector<SdfPathExpression::PathPattern> * unmappedPatterns=nullptr,std::vector<SdfPathExpression::ExpressionReference> * unmappedRefs=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777528"></a>

## PcpMapFunction::Compose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 187 · prototype

```
PCP_API PcpMapFunction PcpMapFunction::Compose(const PcpMapFunction & f) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777529"></a>

## PcpMapFunction::ComposeOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 193 · prototype

```
PCP_API PcpMapFunction PcpMapFunction::ComposeOffset(const SdfLayerOffset & newOffset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777530"></a>

## PcpMapFunction::GetInverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 199 · prototype

```
PCP_API PcpMapFunction PcpMapFunction::GetInverse() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777531"></a>

## PcpMapFunction::GetSourceToTargetMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 203 · prototype

```
PCP_API PathMap PcpMapFunction::GetSourceToTargetMap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777532"></a>

## PcpMapFunction::GetTimeOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 206 · function

```
const SdfLayerOffset & PcpMapFunction::GetTimeOffset() const
```

Границы Ctags · строки 206–206

```
206 Возвращает _offset
```

<a id="sym-777533"></a>

## PcpMapFunction::GetString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 211 · prototype

```
PCP_API std::string PcpMapFunction::GetString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777534"></a>

## PcpMapFunction::Hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 215 · prototype

```
PCP_API size_t PcpMapFunction::Hash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777535"></a>

## PcpMapFunction::PcpMapFunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 220 · prototype

```
PCP_API PcpMapFunction::PcpMapFunction(PathPair const * sourceToTargetBegin,PathPair const * sourceToTargetEnd,SdfLayerOffset offset,bool hasRootIdentity)
```

Реализация для этой записи пока не установлена.

<a id="sym-777536"></a>

## PcpMapFunction::_MapPathExpressionImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 227 · prototype

```
PCP_API SdfPathExpression PcpMapFunction::_MapPathExpressionImpl(bool invert,const SdfPathExpression & pathExpr,std::vector<SdfPathExpression::PathPattern> * unmappedPatterns,std::vector<SdfPathExpression::ExpressionReference> * unmappedRefs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777537"></a>

## PcpMapFunction::_Data::_Data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 239 · function

```
PcpMapFunction::_Data::_Data()
```

AST · строки 239–239

```
239 Пустое тело функции.
```

<a id="sym-777538"></a>

## PcpMapFunction::_Data::_Data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 241 · function

```
PcpMapFunction::_Data::_Data(PathPair const * begin,PathPair const * end,bool hasRootIdentity)
```

AST · строки 241–254

```
242 Инициализирует — : numPairs(end-begin) , hasRootIdentity(hasRootIdentity)
244 Если (numPairs == 0)
245   Завершает вызов без значения
246 Если (numPairs <= _MaxLocalPairs)
247   Вызывает std::uninitialized_copy(begin, end, localPairs)
249 Иначе
250   Операция — new (&remotePairs) std::shared_ptr<PathPair>( new PathPair[numPairs], std::default_delete<PathPair[]>())
252   Вызывает std::copy(begin, end, remotePairs.get())
```

<a id="sym-777539"></a>

## PcpMapFunction::_Data::_Data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 256 · function

```
PcpMapFunction::_Data::_Data(_Data const & other)
```

AST · строки 256–267

```
257 Инициализирует — : numPairs(other.numPairs) , hasRootIdentity(other.hasRootIdentity)
259 Если (numPairs <= _MaxLocalPairs)
260   Вызывает std::uninitialized_copy( other.localPairs, other.localPairs + other.numPairs, localPairs)
264 Иначе
265   Операция — new (&remotePairs) std::shared_ptr<PathPair>(other.remotePairs)
```

<a id="sym-777540"></a>

## PcpMapFunction::_Data::_Data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 268 · function

```
PcpMapFunction::_Data::_Data(_Data && other)
```

AST · строки 268–284

```
269 Инициализирует — : numPairs(other.numPairs) , hasRootIdentity(other.hasRootIdentity)
271 Если (numPairs <= _MaxLocalPairs)
272   Объявляет — PathPair *dst = localPairs;
273   Объявляет — PathPair *src = other.localPairs;
274   Объявляет — PathPair *srcEnd = other.localPairs + other.numPairs;
275   Цикл — for (; src != srcEnd; ++src, ++dst)
276     Операция — ::new (static_cast<void*>(std::addressof(*dst))) PathPair(std::move(*src))
280 Иначе
281   Операция — new (&remotePairs) std::shared_ptr<PathPair>(std::move(other.remotePairs))
```

<a id="sym-777541"></a>

## PcpMapFunction::_Data::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 285 · function

```
_Data & PcpMapFunction::_Data::operator =(_Data const & other)
```

Границы Ctags · строки 285–291

```
286 Если (this != &other)
287   Вызывает this->~_Data()
288   Операция — new (this) _Data(other)
290 Возвращает *this
```

<a id="sym-777542"></a>

## PcpMapFunction::_Data::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 292 · function

```
_Data & PcpMapFunction::_Data::operator =(_Data && other)
```

Границы Ctags · строки 292–298

```
293 Если (this != &other)
294   Вызывает this->~_Data()
295   Операция — new (this) _Data(std::move(other))
297 Возвращает *this
```

<a id="sym-777543"></a>

## PcpMapFunction::_Data::~_Data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 299 · function

```
PcpMapFunction::_Data::~_Data()
```

AST с фрагментами · строки 299–308

```
300 Если (numPairs <= _MaxLocalPairs)
301   Цикл — for (PathPair *p = localPairs; numPairs--; ++p)
302     Вызывает p->~PathPair()
305 Иначе
306   Операция — remotePairs.~shared_ptr<PathPair>()
```

<a id="sym-777544"></a>

## PcpMapFunction::_Data::IsNull

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 310 · function

```
bool PcpMapFunction::_Data::IsNull() const
```

AST · строки 310–312

```
311 Возвращает numPairs == 0 && !hasRootIdentity
```

<a id="sym-777545"></a>

## PcpMapFunction::_Data::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 314 · function

```
PathPair const * PcpMapFunction::_Data::begin() const
```

AST · строки 314–316

```
315 Возвращает numPairs <= _MaxLocalPairs ? localPairs : remotePairs.get()
```

<a id="sym-777546"></a>

## PcpMapFunction::_Data::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 318 · function

```
PathPair const * PcpMapFunction::_Data::end() const
```

AST · строки 318–320

```
319 Возвращает begin() + numPairs
```

<a id="sym-777547"></a>

## PcpMapFunction::_Data::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 322 · function

```
bool PcpMapFunction::_Data::operator ==(_Data const & other) const
```

AST · строки 322–326

```
323 Возвращает numPairs == other.numPairs && hasRootIdentity == other.hasRootIdentity && std::equal(begin(), end(), other.begin())
```

<a id="sym-777548"></a>

## PcpMapFunction::_Data::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 328 · function

```
bool PcpMapFunction::_Data::operator !=(_Data const & other) const
```

AST · строки 328–330

```
329 Возвращает !(*this == other)
```

<a id="sym-777549"></a>

## PcpMapFunction::TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 333 · function

```
void PcpMapFunction::TfHashAppend(HashState & h,_Data const & data)
```

AST · строки 333–337

```
334 Вызывает h.Append(data.hasRootIdentity)
335 Вызывает h.Append(data.numPairs)
336 Вызывает h.AppendRange(std::begin(data), std::end(data))
```

<a id="sym-777550"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 351 · function

```
void TfHashAppend(HashState & h,const PcpMapFunction & x)
```

AST · строки 351–354

```
352 Вызывает h.Append(x._data)
353 Вызывает h.Append(x._offset)
```

<a id="sym-777551"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/mapFunction.h, строка 362 · function

```
size_t hash_value(const PcpMapFunction & x)
```

AST · строки 362–365

```
364 Возвращает TfHash{}(x)
```

<a id="sym-777552"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/namespaceEdits.h, строка 29 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(PcpLayerStack)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-777553"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/namespaceEdits.h, строка 30 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(Pcp_LayerStackRegistry)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-777554"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/namespaceEdits.h, строка 31 · prototype

```
SDF_DECLARE_HANDLES(SdfSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-777555"></a>

## PcpNamespaceEdits::Swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/namespaceEdits.h, строка 47 · function

```
void PcpNamespaceEdits::Swap(PcpNamespaceEdits & rhs)
```

AST · строки 47–52

```
49 Вызывает cacheSites.swap(rhs.cacheSites)
50 Вызывает layerStackSites.swap(rhs.layerStackSites)
51 Вызывает invalidLayerStackSites.swap(rhs.invalidLayerStackSites)
```

<a id="sym-777556"></a>

## PcpComputeNamespaceEdits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/namespaceEdits.h, строка 121 · prototype

```
PCP_API PcpNamespaceEdits PcpComputeNamespaceEdits(const PcpCache * primaryCache,const std::vector<PcpCache * > & caches,const SdfPath & curPath,const SdfPath & newPath,const SdfLayerHandle & relocatesLayer)
```

Реализация для этой записи пока не установлена.

<a id="sym-777557"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 28 · prototype

```
TF_DECLARE_REF_PTRS(PcpPrimIndex_Graph)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-777558"></a>

## PcpNodeRef::PcpNodeRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 56 · function

```
PcpNodeRef::PcpNodeRef()
```

AST · строки 56–56

```
56 Инициализирует — : _graph(0), _nodeIdx(PCP_INVALID_INDEX)
56 Пустое тело функции.
```

<a id="sym-777559"></a>

## PcpNodeRef::operator UnspecifiedBoolType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 63 · function

```
PcpNodeRef::operator UnspecifiedBoolType() const
```

Границы Ctags · строки 63–65

```
64 Возвращает (_graph && _nodeIdx != PCP_INVALID_INDEX) ? &PcpNodeRef::_nodeIdx : 0
```

<a id="sym-777560"></a>

## PcpNodeRef::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 68 · function

```
bool PcpNodeRef::operator ==(const PcpNodeRef & rhs) const
```

AST · строки 68–70

```
69 Возвращает _nodeIdx == rhs._nodeIdx && _graph == rhs._graph
```

<a id="sym-777561"></a>

## PcpNodeRef::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 74 · function

```
bool PcpNodeRef::operator !=(const PcpNodeRef & rhs) const
```

AST · строки 74–76

```
75 Возвращает !(*this == rhs)
```

<a id="sym-777562"></a>

## PcpNodeRef::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 82 · prototype

```
PCP_API bool PcpNodeRef::operator <(const PcpNodeRef & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777563"></a>

## PcpNodeRef::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 86 · function

```
bool PcpNodeRef::operator <=(const PcpNodeRef & rhs) const
```

AST · строки 86–88

```
87 Возвращает !(rhs < *this)
```

<a id="sym-777564"></a>

## PcpNodeRef::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 92 · function

```
bool PcpNodeRef::operator >(const PcpNodeRef & rhs) const
```

AST · строки 92–94

```
93 Возвращает rhs < *this
```

<a id="sym-777565"></a>

## PcpNodeRef::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 98 · function

```
bool PcpNodeRef::operator >=(const PcpNodeRef & rhs) const
```

AST · строки 98–100

```
99 Возвращает !(*this < rhs)
```

<a id="sym-777566"></a>

## PcpNodeRef::Hash::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 104 · function

```
size_t PcpNodeRef::Hash::operator ()(const PcpNodeRef & rhs) const
```

AST · строки 104–105

```
105 Возвращает (size_t)rhs.GetUniqueIdentifier()
```

<a id="sym-777567"></a>

## PcpNodeRef::GetOwningGraph

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 109 · function

```
PcpPrimIndex_Graph * PcpNodeRef::GetOwningGraph() const
```

AST · строки 109–111

```
110 Возвращает _graph
```

<a id="sym-777568"></a>

## PcpNodeRef::GetUniqueIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 115 · prototype

```
PCP_API void * PcpNodeRef::GetUniqueIdentifier() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777569"></a>

## PcpNodeRef::GetArcType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 126 · prototype

```
PCP_API PcpArcType PcpNodeRef::GetArcType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777570"></a>

## PcpNodeRef::GetParentNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 131 · prototype

```
PCP_API PcpNodeRef PcpNodeRef::GetParentNode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777571"></a>

## PcpNodeRef::GetChildrenRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 136 · prototype

```
PCP_API child_const_range PcpNodeRef::GetChildrenRange() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777572"></a>

## PcpNodeRef::GetChildrenReverseRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 141 · prototype

```
PCP_API child_const_reverse_range PcpNodeRef::GetChildrenReverseRange() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777573"></a>

## PcpNodeRef::InsertChild

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 146 · prototype

```
PCP_API PcpNodeRef PcpNodeRef::InsertChild(const PcpLayerStackSite & site,const PcpArc & arc,PcpErrorBasePtr * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-777574"></a>

## PcpNodeRef::InsertChildSubgraph

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 152 · prototype

```
PCP_API PcpNodeRef PcpNodeRef::InsertChildSubgraph(const PcpPrimIndex_GraphRefPtr & subgraph,const PcpArc & arc,PcpErrorBasePtr * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-777575"></a>

## PcpNodeRef::GetOriginNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 161 · prototype

```
PCP_API PcpNodeRef PcpNodeRef::GetOriginNode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777576"></a>

## PcpNodeRef::GetOriginRootNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 168 · prototype

```
PCP_API PcpNodeRef PcpNodeRef::GetOriginRootNode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777577"></a>

## PcpNodeRef::GetRootNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 172 · prototype

```
PCP_API PcpNodeRef PcpNodeRef::GetRootNode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777578"></a>

## PcpNodeRef::GetMapToParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 177 · prototype

```
PCP_API const PcpMapExpression & PcpNodeRef::GetMapToParent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777579"></a>

## PcpNodeRef::GetMapToRoot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 182 · prototype

```
PCP_API const PcpMapExpression & PcpNodeRef::GetMapToRoot() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777580"></a>

## PcpNodeRef::GetSiblingNumAtOrigin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 187 · prototype

```
PCP_API int PcpNodeRef::GetSiblingNumAtOrigin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777581"></a>

## PcpNodeRef::GetNamespaceDepth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 192 · prototype

```
PCP_API int PcpNodeRef::GetNamespaceDepth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777582"></a>

## PcpNodeRef::GetDepthBelowIntroduction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 197 · prototype

```
PCP_API int PcpNodeRef::GetDepthBelowIntroduction() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777583"></a>

## PcpNodeRef::GetPathAtIntroduction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 201 · prototype

```
PCP_API SdfPath PcpNodeRef::GetPathAtIntroduction() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777584"></a>

## PcpNodeRef::GetIntroPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 209 · prototype

```
PCP_API SdfPath PcpNodeRef::GetIntroPath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777585"></a>

## PcpNodeRef::GetPathAtOriginRootIntroduction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 223 · prototype

```
PCP_API SdfPath PcpNodeRef::GetPathAtOriginRootIntroduction() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777586"></a>

## PcpNodeRef::GetSite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 234 · prototype

```
PCP_API PcpLayerStackSite PcpNodeRef::GetSite() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777587"></a>

## PcpNodeRef::GetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 238 · prototype

```
PCP_API const SdfPath & PcpNodeRef::GetPath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777588"></a>

## PcpNodeRef::GetLayerStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 242 · prototype

```
PCP_API const PcpLayerStackRefPtr & PcpNodeRef::GetLayerStack() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777589"></a>

## PcpNodeRef::IsRootNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 246 · prototype

```
PCP_API bool PcpNodeRef::IsRootNode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777590"></a>

## PcpNodeRef::SetIsDueToAncestor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 251 · prototype

```
PCP_API void PcpNodeRef::SetIsDueToAncestor(bool isDueToAncestor)
```

Реализация для этой записи пока не установлена.

<a id="sym-777591"></a>

## PcpNodeRef::IsDueToAncestor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 253 · prototype

```
PCP_API bool PcpNodeRef::IsDueToAncestor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777592"></a>

## PcpNodeRef::SetHasTransitiveDirectDependency

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 258 · prototype

```
PCP_API void PcpNodeRef::SetHasTransitiveDirectDependency(bool hasDep)
```

Реализация для этой записи пока не установлена.

<a id="sym-777593"></a>

## PcpNodeRef::HasTransitiveDirectDependency

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 260 · prototype

```
PCP_API bool PcpNodeRef::HasTransitiveDirectDependency() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777594"></a>

## PcpNodeRef::SetHasTransitiveAncestralDependency

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 265 · prototype

```
PCP_API void PcpNodeRef::SetHasTransitiveAncestralDependency(bool hasDep)
```

Реализация для этой записи пока не установлена.

<a id="sym-777595"></a>

## PcpNodeRef::HasTransitiveAncestralDependency

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 267 · prototype

```
PCP_API bool PcpNodeRef::HasTransitiveAncestralDependency() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777596"></a>

## PcpNodeRef::SetHasSymmetry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 272 · prototype

```
PCP_API void PcpNodeRef::SetHasSymmetry(bool hasSymmetry)
```

Реализация для этой записи пока не установлена.

<a id="sym-777597"></a>

## PcpNodeRef::HasSymmetry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 274 · prototype

```
PCP_API bool PcpNodeRef::HasSymmetry() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777598"></a>

## PcpNodeRef::SetPermission

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 279 · prototype

```
PCP_API void PcpNodeRef::SetPermission(SdfPermission perm)
```

Реализация для этой записи пока не установлена.

<a id="sym-777599"></a>

## PcpNodeRef::GetPermission

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 281 · prototype

```
PCP_API SdfPermission PcpNodeRef::GetPermission() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777600"></a>

## PcpNodeRef::SetInert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 288 · prototype

```
PCP_API void PcpNodeRef::SetInert(bool inert)
```

Реализация для этой записи пока не установлена.

<a id="sym-777601"></a>

## PcpNodeRef::IsInert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 290 · prototype

```
PCP_API bool PcpNodeRef::IsInert() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777602"></a>

## PcpNodeRef::SetCulled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 296 · prototype

```
PCP_API void PcpNodeRef::SetCulled(bool culled)
```

Реализация для этой записи пока не установлена.

<a id="sym-777603"></a>

## PcpNodeRef::IsCulled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 298 · prototype

```
PCP_API bool PcpNodeRef::IsCulled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777604"></a>

## PcpNodeRef::SetRestricted

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 303 · prototype

```
PCP_API void PcpNodeRef::SetRestricted(bool restricted)
```

Реализация для этой записи пока не установлена.

<a id="sym-777605"></a>

## PcpNodeRef::IsRestricted

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 305 · prototype

```
PCP_API bool PcpNodeRef::IsRestricted() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777606"></a>

## PcpNodeRef::CanContributeSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 310 · prototype

```
PCP_API bool PcpNodeRef::CanContributeSpecs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777607"></a>

## PcpNodeRef::GetSpecContributionRestrictedDepth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 320 · prototype

```
PCP_API size_t PcpNodeRef::GetSpecContributionRestrictedDepth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777608"></a>

## PcpNodeRef::SetSpecContributionRestrictedDepth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 328 · prototype

```
PCP_API void PcpNodeRef::SetSpecContributionRestrictedDepth(size_t depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-777609"></a>

## PcpNodeRef::SetHasSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 333 · prototype

```
PCP_API void PcpNodeRef::SetHasSpecs(bool hasSpecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-777610"></a>

## PcpNodeRef::HasSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 335 · prototype

```
PCP_API bool PcpNodeRef::HasSpecs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777611"></a>

## PcpNodeRef::SetHasValueClips

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 340 · prototype

```
PCP_API void PcpNodeRef::SetHasValueClips(bool hasValueClips)
```

Реализация для этой записи пока не установлена.

<a id="sym-777612"></a>

## PcpNodeRef::HasValueClips

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 342 · prototype

```
PCP_API bool PcpNodeRef::HasValueClips() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777613"></a>

## PcpNodeRef::GetCompressedSdSite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 347 · function

```
Pcp_CompressedSdSite PcpNodeRef::GetCompressedSdSite(size_t layerIndex) const
```

Возвращает результат Pcp_CompressedSdSite с аргументами _nodeIdx, layerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–350

```
349 Возвращает Pcp_CompressedSdSite(_nodeIdx, layerIndex)
```

<a id="sym-777614"></a>

## PcpNodeRef::PcpNodeRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 367 · function

```
PcpNodeRef::PcpNodeRef(PcpPrimIndex_Graph * graph,size_t idx)
```

AST · строки 367–369

```
368 Инициализирует — : _graph(graph), _nodeIdx(idx)
369 Пустое тело функции.
```

<a id="sym-777615"></a>

## PcpNodeRef::_GetNodeIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 371 · function

```
size_t PcpNodeRef::_GetNodeIndex() const
```

AST · строки 371–371

```
371 Возвращает _nodeIdx
```

<a id="sym-777616"></a>

## PcpNodeRef::_GetParentIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 373 · prototype

```
size_t PcpNodeRef::_GetParentIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777617"></a>

## PcpNodeRef::_GetOriginIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 374 · prototype

```
size_t PcpNodeRef::_GetOriginIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777618"></a>

## PcpNodeRef::_SetInert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 376 · prototype

```
void PcpNodeRef::_SetInert(bool inert)
```

Реализация для этой записи пока не установлена.

<a id="sym-777619"></a>

## PcpNodeRef::_SetRestricted

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 377 · prototype

```
void PcpNodeRef::_SetRestricted(bool restricted)
```

Реализация для этой записи пока не установлена.

<a id="sym-777620"></a>

## PcpNodeRef::_RecordRestrictionDepth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 380 · prototype

```
void PcpNodeRef::_RecordRestrictionDepth(_Restricted isRestricted)
```

Реализация для этой записи пока не установлена.

<a id="sym-777621"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 391 · function

```
void TfHashAppend(HashState & h,const PcpNodeRef & x)
```

AST · строки 391–393

```
392 Вызывает h.Append((size_t)(x.GetUniqueIdentifier()))
```

<a id="sym-777622"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 396 · function

```
size_t hash_value(const PcpNodeRef & x)
```

AST · строки 396–399

```
398 Возвращает TfHash{}(x)
```

<a id="sym-777623"></a>

## PcpNodeRef_PtrProxy::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 406 · function

```
PcpNodeRef * PcpNodeRef_PtrProxy::operator ->()
```

Применяет унарный оператор & к _nodeRef и возвращает результат.

AST · строки 406–406

```
406 Возвращает &_nodeRef
```

<a id="sym-777624"></a>

## PcpNodeRef_PtrProxy::PcpNodeRef_PtrProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 410 · function

```
PcpNodeRef_PtrProxy::PcpNodeRef_PtrProxy(const PcpNodeRef & nodeRef)
```

AST · строки 410–410

```
410 Инициализирует — : _nodeRef(nodeRef)
410 Пустое тело функции.
```

<a id="sym-777625"></a>

## PcpNodeRef_ChildrenIterator::PcpNodeRef_ChildrenIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 430 · prototype

```
PCP_API PcpNodeRef_ChildrenIterator::PcpNodeRef_ChildrenIterator()
```

Реализация для этой записи пока не установлена.

<a id="sym-777626"></a>

## PcpNodeRef_ChildrenIterator::PcpNodeRef_ChildrenIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 435 · prototype

```
PCP_API PcpNodeRef_ChildrenIterator::PcpNodeRef_ChildrenIterator(const PcpNodeRef & node,bool end=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-777627"></a>

## PcpNodeRef_ChildrenIterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 437 · function

```
reference PcpNodeRef_ChildrenIterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 437–437

```
437 Возвращает dereference()
```

<a id="sym-777628"></a>

## PcpNodeRef_ChildrenIterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 438 · function

```
pointer PcpNodeRef_ChildrenIterator::operator ->() const
```

AST · строки 438–438

```
438 Возвращает pointer(dereference())
```

<a id="sym-777629"></a>

## PcpNodeRef_ChildrenIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 440 · function

```
PcpNodeRef_ChildrenIterator & PcpNodeRef_ChildrenIterator::operator ++()
```

Границы Ctags · строки 440–443

```
441 Вызывает increment()
442 Возвращает *this
```

<a id="sym-777630"></a>

## PcpNodeRef_ChildrenIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 445 · function

```
PcpNodeRef_ChildrenIterator PcpNodeRef_ChildrenIterator::operator ++(int)
```

AST · строки 445–449

```
446 Объявляет — const PcpNodeRef_ChildrenIterator result = *this;
447 Вызывает increment()
448 Возвращает result
```

<a id="sym-777631"></a>

## PcpNodeRef_ChildrenIterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 451 · function

```
bool PcpNodeRef_ChildrenIterator::operator ==(const PcpNodeRef_ChildrenIterator & other) const
```

Возвращает результат equal с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–453

```
452 Возвращает equal(other)
```

<a id="sym-777632"></a>

## PcpNodeRef_ChildrenIterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 455 · function

```
bool PcpNodeRef_ChildrenIterator::operator !=(const PcpNodeRef_ChildrenIterator & other) const
```

AST · строки 455–457

```
456 Возвращает !equal(other)
```

<a id="sym-777633"></a>

## PcpNodeRef_ChildrenIterator::increment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 461 · prototype

```
PCP_API void PcpNodeRef_ChildrenIterator::increment()
```

Реализация для этой записи пока не установлена.

<a id="sym-777634"></a>

## PcpNodeRef_ChildrenIterator::equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 462 · function

```
bool PcpNodeRef_ChildrenIterator::equal(const PcpNodeRef_ChildrenIterator & other) const
```

AST · строки 462–467

```
466 Возвращает (_node == other._node && _index == other._index)
```

<a id="sym-777635"></a>

## PcpNodeRef_ChildrenIterator::dereference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 468 · function

```
reference PcpNodeRef_ChildrenIterator::dereference() const
```

Возвращает результат reference с аргументами _node._graph, _index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 468–471

```
470 Возвращает reference(_node._graph, _index)
```

<a id="sym-777636"></a>

## PcpNodeRef_ChildrenReverseIterator::PcpNodeRef_ChildrenReverseIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 499 · prototype

```
PCP_API PcpNodeRef_ChildrenReverseIterator::PcpNodeRef_ChildrenReverseIterator()
```

Реализация для этой записи пока не установлена.

<a id="sym-777637"></a>

## PcpNodeRef_ChildrenReverseIterator::PcpNodeRef_ChildrenReverseIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 503 · prototype

```
PCP_API PcpNodeRef_ChildrenReverseIterator::PcpNodeRef_ChildrenReverseIterator(const PcpNodeRef_ChildrenIterator &)
```

Реализация для этой записи пока не установлена.

<a id="sym-777638"></a>

## PcpNodeRef_ChildrenReverseIterator::PcpNodeRef_ChildrenReverseIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 508 · prototype

```
PCP_API PcpNodeRef_ChildrenReverseIterator::PcpNodeRef_ChildrenReverseIterator(const PcpNodeRef & node,bool end=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-777639"></a>

## PcpNodeRef_ChildrenReverseIterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 510 · function

```
reference PcpNodeRef_ChildrenReverseIterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 510–510

```
510 Возвращает dereference()
```

<a id="sym-777640"></a>

## PcpNodeRef_ChildrenReverseIterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 511 · function

```
pointer PcpNodeRef_ChildrenReverseIterator::operator ->() const
```

AST · строки 511–511

```
511 Возвращает pointer(dereference())
```

<a id="sym-777641"></a>

## PcpNodeRef_ChildrenReverseIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 513 · function

```
PcpNodeRef_ChildrenReverseIterator & PcpNodeRef_ChildrenReverseIterator::operator ++()
```

Границы Ctags · строки 513–516

```
514 Вызывает increment()
515 Возвращает *this
```

<a id="sym-777642"></a>

## PcpNodeRef_ChildrenReverseIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 518 · function

```
PcpNodeRef_ChildrenReverseIterator PcpNodeRef_ChildrenReverseIterator::operator ++(int)
```

AST · строки 518–522

```
519 Объявляет — const PcpNodeRef_ChildrenReverseIterator result = *this;
520 Вызывает increment()
521 Возвращает result
```

<a id="sym-777643"></a>

## PcpNodeRef_ChildrenReverseIterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 524 · function

```
bool PcpNodeRef_ChildrenReverseIterator::operator ==(const PcpNodeRef_ChildrenReverseIterator & other) const
```

Возвращает результат equal с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 524–526

```
525 Возвращает equal(other)
```

<a id="sym-777644"></a>

## PcpNodeRef_ChildrenReverseIterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 528 · function

```
bool PcpNodeRef_ChildrenReverseIterator::operator !=(const PcpNodeRef_ChildrenReverseIterator & other) const
```

AST · строки 528–530

```
529 Возвращает !equal(other)
```

<a id="sym-777645"></a>

## PcpNodeRef_ChildrenReverseIterator::increment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 534 · prototype

```
PCP_API void PcpNodeRef_ChildrenReverseIterator::increment()
```

Реализация для этой записи пока не установлена.

<a id="sym-777646"></a>

## PcpNodeRef_ChildrenReverseIterator::equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 535 · function

```
bool PcpNodeRef_ChildrenReverseIterator::equal(const PcpNodeRef_ChildrenReverseIterator & other) const
```

AST · строки 535–540

```
539 Возвращает (_node == other._node && _index == other._index)
```

<a id="sym-777647"></a>

## PcpNodeRef_ChildrenReverseIterator::dereference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 541 · function

```
reference PcpNodeRef_ChildrenReverseIterator::dereference() const
```

Возвращает результат reference с аргументами _node._graph, _index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 541–544

```
543 Возвращает reference(_node._graph, _index)
```

<a id="sym-777648"></a>

## Tf_IteratorInterface::Begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 557 · function

```
IteratorType Tf_IteratorInterface::Begin(PcpNodeRef::child_const_range const & c)
```

AST · строки 557–560

```
559 Возвращает c.first
```

<a id="sym-777649"></a>

## Tf_IteratorInterface::End

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 561 · function

```
IteratorType Tf_IteratorInterface::End(PcpNodeRef::child_const_range const & c)
```

AST · строки 561–564

```
563 Возвращает c.second
```

<a id="sym-777650"></a>

## Tf_IteratorInterface::Begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 570 · function

```
IteratorType Tf_IteratorInterface::Begin(PcpNodeRef::child_const_range const & c)
```

AST · строки 570–573

```
572 Возвращает c.second
```

<a id="sym-777651"></a>

## Tf_IteratorInterface::End

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 574 · function

```
IteratorType Tf_IteratorInterface::End(PcpNodeRef::child_const_range const & c)
```

AST · строки 574–577

```
576 Возвращает c.first
```

<a id="sym-777652"></a>

## begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 587 · function

```
PcpNodeRef_ChildrenIterator begin(const PcpNodeRef::child_const_range & r)
```

AST · строки 587–590

```
589 Возвращает r.first
```

<a id="sym-777653"></a>

## end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 595 · function

```
PcpNodeRef_ChildrenIterator end(const PcpNodeRef::child_const_range & r)
```

AST · строки 595–598

```
597 Возвращает r.second
```

<a id="sym-777654"></a>

## begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 603 · function

```
PcpNodeRef_ChildrenReverseIterator begin(const PcpNodeRef::child_const_reverse_range & r)
```

AST · строки 603–606

```
605 Возвращает r.first
```

<a id="sym-777655"></a>

## end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 611 · function

```
PcpNodeRef_ChildrenReverseIterator end(const PcpNodeRef::child_const_reverse_range & r)
```

AST · строки 611–614

```
613 Возвращает r.second
```

<a id="sym-777656"></a>

## PcpNode_GetNonVariantPathElementCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/node.h, строка 619 · prototype

```
int PcpNode_GetNonVariantPathElementCount(const SdfPath & path)
```

Комментарий исходника

```
Helper to count the non-variant path components of a path; equivalent
to path.StripAllVariantSelections().GetPathElementCount() except
this method avoids constructing a new SdfPath value.
```

<a id="sym-777657"></a>

## PcpTranslatePathFromNodeToRoot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/pathTranslation.h, строка 39 · prototype

```
PCP_API SdfPath PcpTranslatePathFromNodeToRoot(const PcpNodeRef & sourceNode,const SdfPath & pathInNodeNamespace,bool * pathWasTranslated=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-777658"></a>

## PcpTranslatePathFromRootToNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/pathTranslation.h, строка 61 · prototype

```
PCP_API SdfPath PcpTranslatePathFromRootToNode(const PcpNodeRef & destNode,const SdfPath & pathInRootNamespace,bool * pathWasTranslated=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-777659"></a>

## PcpTranslateTargetPathFromRootToNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/pathTranslation.h, строка 74 · prototype

```
PCP_API SdfPath PcpTranslateTargetPathFromRootToNode(const PcpNodeRef & destNode,const SdfPath & pathInRootNamespace,bool * pathWasTranslated=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-777660"></a>

## PcpTranslatePathFromRootToNodeUsingFunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/pathTranslation.h, строка 83 · prototype

```
PCP_API SdfPath PcpTranslatePathFromRootToNodeUsingFunction(const PcpMapFunction & mapToRoot,const SdfPath & pathInRootNamespace,bool * pathWasTranslated=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-777661"></a>

## PcpTranslatePathFromNodeToRootUsingFunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/pathTranslation.h, строка 92 · prototype

```
PCP_API SdfPath PcpTranslatePathFromNodeToRootUsingFunction(const PcpMapFunction & mapToRoot,const SdfPath & pathInNodeNamespace,bool * pathWasTranslated=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-777662"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 35 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE SDF_DECLARE_HANDLES(SdfLayer)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-777663"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 36 · prototype

```
SDF_DECLARE_HANDLES(SdfPrimSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-777664"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 38 · prototype

```
TF_DECLARE_REF_PTRS(PcpLayerStack)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-777665"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 39 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(PcpPrimIndex_Graph)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-777666"></a>

## PcpPrimIndex::PcpPrimIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 66 · prototype

```
PCP_API PcpPrimIndex::PcpPrimIndex()
```

Реализация для этой записи пока не установлена.

<a id="sym-777667"></a>

## PcpPrimIndex::PcpPrimIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 70 · prototype

```
PCP_API PcpPrimIndex::PcpPrimIndex(const PcpPrimIndex & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-777668"></a>

## PcpPrimIndex::PcpPrimIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 73 · prototype

```
PcpPrimIndex::PcpPrimIndex(PcpPrimIndex && rhs)
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-777669"></a>

## PcpPrimIndex::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 76 · function

```
PcpPrimIndex & PcpPrimIndex::operator =(const PcpPrimIndex & rhs)
```

Границы Ctags · строки 76–79

```
77 Вызывает PcpPrimIndex(rhs).Swap(*this)
78 Возвращает *this
```

<a id="sym-777670"></a>

## PcpPrimIndex::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 82 · prototype

```
PcpPrimIndex & PcpPrimIndex::operator =(PcpPrimIndex && rhs)
```

Явное объявление · строки 82–82

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-777671"></a>

## PcpPrimIndex::Swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 86 · prototype

```
PCP_API void PcpPrimIndex::Swap(PcpPrimIndex & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-777672"></a>

## PcpPrimIndex::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 89 · function

```
void PcpPrimIndex::swap(PcpPrimIndex & rhs)
```

Передаёт управление Swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 89–89

```
89 Вызывает Swap(rhs)
```

<a id="sym-777673"></a>

## PcpPrimIndex::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 93 · function

```
bool PcpPrimIndex::IsValid() const
```

Возвращает результат bool с аргументами _graph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает bool(_graph)
```

<a id="sym-777674"></a>

## PcpPrimIndex::SetGraph

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 95 · function

```
void PcpPrimIndex::SetGraph(const PcpPrimIndex_GraphRefPtr & graph)
```

Выполняет присваивание _graph из graph. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–97

```
96 Записывает в _graph значение graph
```

<a id="sym-777675"></a>

## PcpPrimIndex::AddChildPrimIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 107 · prototype

```
PcpNodeRef PcpPrimIndex::AddChildPrimIndex(const PcpArc & arcToParent,PcpPrimIndex && childPrimIndex,PcpErrorBasePtr * error)
```

Комментарий исходника

```
Add the nodes in \p childPrimIndex to this prim index; \p arcToParent
specifies the node in this prim index where the root node of \p
childPrimIndex will be added, along with other information about the
composition arc connecting the two prim indexes.

Return the node in this prim index corresponding to the root node
of \p childPrimIndex.
```

<a id="sym-777676"></a>

## PcpPrimIndex::GetGraph

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 112 · function

```
const PcpPrimIndex_GraphRefPtr & PcpPrimIndex::GetGraph() const
```

Границы Ctags · строки 112–114

```
113 Возвращает _graph
```

<a id="sym-777677"></a>

## PcpPrimIndex::GetRootNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 118 · prototype

```
PCP_API PcpNodeRef PcpPrimIndex::GetRootNode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777678"></a>

## PcpPrimIndex::GetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 123 · prototype

```
PCP_API const SdfPath & PcpPrimIndex::GetPath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777679"></a>

## PcpPrimIndex::HasSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 128 · prototype

```
PCP_API bool PcpPrimIndex::HasSpecs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777680"></a>

## PcpPrimIndex::HasAnyPayloads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 135 · prototype

```
PCP_API bool PcpPrimIndex::HasAnyPayloads() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777681"></a>

## PcpPrimIndex::IsUsd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 140 · prototype

```
PCP_API bool PcpPrimIndex::IsUsd() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777682"></a>

## PcpPrimIndex::IsInstanceable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 148 · prototype

```
PCP_API bool PcpPrimIndex::IsInstanceable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777683"></a>

## PcpPrimIndex::GetNodeRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 159 · prototype

```
PCP_API PcpNodeRange PcpPrimIndex::GetNodeRange(PcpRangeType rangeType=PcpRangeTypeAll) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777684"></a>

## PcpPrimIndex::GetNodeIteratorAtNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 166 · prototype

```
PCP_API PcpNodeIterator PcpPrimIndex::GetNodeIteratorAtNode(const PcpNodeRef & node) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777685"></a>

## PcpPrimIndex::GetNodeSubtreeRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 171 · prototype

```
PCP_API PcpNodeRange PcpPrimIndex::GetNodeSubtreeRange(const PcpNodeRef & node) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777686"></a>

## PcpPrimIndex::GetPrimRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 176 · prototype

```
PCP_API PcpPrimRange PcpPrimIndex::GetPrimRange(PcpRangeType rangeType=PcpRangeTypeAll) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777687"></a>

## PcpPrimIndex::GetPrimRangeForNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 181 · prototype

```
PCP_API PcpPrimRange PcpPrimIndex::GetPrimRangeForNode(const PcpNodeRef & node) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777688"></a>

## PcpPrimIndex::GetNodeProvidingSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 191 · prototype

```
PCP_API PcpNodeRef PcpPrimIndex::GetNodeProvidingSpec(const SdfPrimSpecHandle & primSpec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777689"></a>

## PcpPrimIndex::GetNodeProvidingSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 197 · prototype

```
PCP_API PcpNodeRef PcpPrimIndex::GetNodeProvidingSpec(const SdfLayerHandle & layer,const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777690"></a>

## PcpPrimIndex::GetLocalErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 206 · function

```
PcpErrorVector PcpPrimIndex::GetLocalErrors() const
```

AST · строки 206–208

```
207 Возвращает _localErrors ? *_localErrors.get() : PcpErrorVector()
```

<a id="sym-777691"></a>

## PcpPrimIndex::PrintStatistics

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 212 · prototype

```
PCP_API void PcpPrimIndex::PrintStatistics() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777692"></a>

## PcpPrimIndex::DumpToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 221 · prototype

```
PCP_API std::string PcpPrimIndex::DumpToString(bool includeInheritOriginInfo=true,bool includeMaps=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777693"></a>

## PcpPrimIndex::DumpToDotGraph

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 228 · prototype

```
PCP_API void PcpPrimIndex::DumpToDotGraph(const std::string & filename,bool includeInheritOriginInfo=true,bool includeMaps=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777694"></a>

## PcpPrimIndex::ComputePrimChildNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 242 · prototype

```
PCP_API void PcpPrimIndex::ComputePrimChildNames(TfTokenVector * nameOrder,PcpTokenSet * prohibitedNameSet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777695"></a>

## PcpPrimIndex::ComputePrimChildNamesInSubtree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 248 · prototype

```
PCP_API void PcpPrimIndex::ComputePrimChildNamesInSubtree(const PcpNodeRef & subtreeRootNode,TfTokenVector * nameOrder,PcpTokenSet * prohibitedNameSet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777696"></a>

## PcpPrimIndex::ComputePrimPropertyNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 257 · prototype

```
PCP_API void PcpPrimIndex::ComputePrimPropertyNames(TfTokenVector * nameOrder) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777697"></a>

## PcpPrimIndex::ComposeAuthoredVariantSelections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 267 · prototype

```
PCP_API SdfVariantSelectionMap PcpPrimIndex::ComposeAuthoredVariantSelections() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777698"></a>

## PcpPrimIndex::GetSelectionAppliedForVariantSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 274 · prototype

```
PCP_API std::string PcpPrimIndex::GetSelectionAppliedForVariantSet(const std::string & variantSet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777699"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 299 · function

```
void swap(PcpPrimIndex & l,PcpPrimIndex & r)
```

Передаёт управление l.swap с аргументами r. Сам вызов записан как отдельная инструкция.

AST · строки 299–299

```
299 Вызывает l.swap(r)
```

<a id="sym-777700"></a>

## PcpPrimIndexOutputs::Append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 346 · prototype

```
PcpNodeRef PcpPrimIndexOutputs::Append(PcpPrimIndexOutputs && childOutputs,const PcpArc & arcToParent,PcpErrorBasePtr * error)
```

Комментарий исходника

```
Appends the outputs from \p childOutputs to this object, using
\p arcToParent to connect \p childOutputs' prim index to this object's
prim index.

Returns the node in this object's prim index corresponding to the root
node of \p childOutputs' prim index.
```

<a id="sym-777701"></a>

## PcpPrimIndexInputs::PcpPrimIndexInputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 357 · function

```
PcpPrimIndexInputs::PcpPrimIndexInputs()
```

AST · строки 357–365

```
358 Инициализирует — : cache(nullptr) , variantFallbacks(nullptr) , includedPayloads(nullptr) , includedPayloadsMutex(nullptr) , parentIndex(nullptr) , cull(true) , usd(false)
365 Пустое тело функции.
```

<a id="sym-777702"></a>

## PcpPrimIndexInputs::IsEquivalentTo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 369 · prototype

```
bool PcpPrimIndexInputs::IsEquivalentTo(const PcpPrimIndexInputs & params) const
```

Комментарий исходника

```
Returns true if prim index computations using this parameters object
would be equivalent to computations using \p params.
```

<a id="sym-777703"></a>

## PcpPrimIndexInputs::Cache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 373 · function

```
PcpPrimIndexInputs & PcpPrimIndexInputs::Cache(PcpCache * cache_)
```

Границы Ctags · строки 373–374

```
374 Записывает в cache значение cache_
374 Возвращает *this
```

<a id="sym-777704"></a>

## PcpPrimIndexInputs::VariantFallbacks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 378 · function

```
PcpPrimIndexInputs & PcpPrimIndexInputs::VariantFallbacks(const PcpVariantFallbackMap * map)
```

Границы Ctags · строки 378–379

```
379 Записывает в variantFallbacks значение map
379 Возвращает *this
```

<a id="sym-777705"></a>

## PcpPrimIndexInputs::IncludedPayloads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 384 · function

```
PcpPrimIndexInputs & PcpPrimIndexInputs::IncludedPayloads(const PayloadSet * payloadSet)
```

Границы Ctags · строки 384–385

```
385 Записывает в includedPayloads значение payloadSet
385 Возвращает *this
```

<a id="sym-777706"></a>

## PcpPrimIndexInputs::IncludedPayloadsMutex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 388 · function

```
PcpPrimIndexInputs & PcpPrimIndexInputs::IncludedPayloadsMutex(tbb::spin_rw_mutex * mutex)
```

Границы Ctags · строки 388–389

```
389 Записывает в includedPayloadsMutex значение mutex
389 Возвращает *this
```

<a id="sym-777707"></a>

## PcpPrimIndexInputs::IncludePayloadPredicate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 395 · function

```
PcpPrimIndexInputs & PcpPrimIndexInputs::IncludePayloadPredicate(std::function<bool (const SdfPath &)> predicate)
```

Границы Ctags · строки 395–397

```
397 Записывает в includePayloadPredicate значение predicate
397 Возвращает *this
```

<a id="sym-777708"></a>

## PcpPrimIndexInputs::Cull

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 401 · function

```
PcpPrimIndexInputs & PcpPrimIndexInputs::Cull(bool doCulling=true)
```

Границы Ctags · строки 401–402

```
402 Записывает в cull значение doCulling
402 Возвращает *this
```

<a id="sym-777709"></a>

## PcpPrimIndexInputs::USD

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 407 · function

```
PcpPrimIndexInputs & PcpPrimIndexInputs::USD(bool doUSD=true)
```

Границы Ctags · строки 407–408

```
408 Записывает в usd значение doUSD
408 Возвращает *this
```

<a id="sym-777710"></a>

## PcpPrimIndexInputs::FileFormatTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 412 · function

```
PcpPrimIndexInputs & PcpPrimIndexInputs::FileFormatTarget(const std::string & target)
```

Границы Ctags · строки 412–413

```
413 Записывает в fileFormatTarget значение target
413 Возвращает *this
```

<a id="sym-777711"></a>

## PcpComputePrimIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 431 · prototype

```
PCP_API void PcpComputePrimIndex(const SdfPath & primPath,const PcpLayerStackPtr & layerStack,const PcpPrimIndexInputs & inputs,PcpPrimIndexOutputs * outputs,ArResolver * pathResolver=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-777712"></a>

## PcpComputePrimStackForPrimIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 445 · prototype

```
PCP_API SdfPrimSpecHandleVector PcpComputePrimStackForPrimIndex(const PcpPrimIndex & primIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-777713"></a>

## Pcp_NeedToRecomputeDueToAssetPathChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/primIndex.h, строка 453 · prototype

```
bool Pcp_NeedToRecomputeDueToAssetPathChange(const PcpPrimIndex & index)
```

Реализация для этой записи пока не установлена.

<a id="sym-777714"></a>

## Pcp_PropertyInfo::Pcp_PropertyInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/propertyIndex.h, строка 34 · function

```
Pcp_PropertyInfo::Pcp_PropertyInfo()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-777715"></a>

## Pcp_PropertyInfo::Pcp_PropertyInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/propertyIndex.h, строка 35 · function

```
Pcp_PropertyInfo::Pcp_PropertyInfo(const SdfPropertySpecHandle & prop,const PcpNodeRef & node)
```

AST · строки 35–36

```
36 Инициализирует — : propertySpec(prop), originatingNode(node)
36 Пустое тело функции.
```

<a id="sym-777716"></a>

## PcpPropertyIndex::PcpPropertyIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/propertyIndex.h, строка 53 · prototype

```
PCP_API PcpPropertyIndex::PcpPropertyIndex()
```

Реализация для этой записи пока не установлена.

<a id="sym-777717"></a>

## PcpPropertyIndex::PcpPropertyIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/propertyIndex.h, строка 57 · prototype

```
PCP_API PcpPropertyIndex::PcpPropertyIndex(const PcpPropertyIndex & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-777718"></a>

## PcpPropertyIndex::Swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/propertyIndex.h, строка 61 · prototype

```
PCP_API void PcpPropertyIndex::Swap(PcpPropertyIndex & index)
```

Реализация для этой записи пока не установлена.

<a id="sym-777719"></a>

## PcpPropertyIndex::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/propertyIndex.h, строка 66 · prototype

```
PCP_API bool PcpPropertyIndex::IsEmpty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777720"></a>

## PcpPropertyIndex::GetPropertyRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/propertyIndex.h, строка 75 · prototype

```
PCP_API PcpPropertyRange PcpPropertyIndex::GetPropertyRange(bool localOnly=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777721"></a>

## PcpPropertyIndex::GetLocalErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/propertyIndex.h, строка 78 · function

```
PcpErrorVector PcpPropertyIndex::GetLocalErrors() const
```

AST · строки 78–80

```
79 Возвращает _localErrors ? *_localErrors.get() : PcpErrorVector()
```

<a id="sym-777722"></a>

## PcpPropertyIndex::GetNumLocalSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/propertyIndex.h, строка 84 · prototype

```
PCP_API size_t PcpPropertyIndex::GetNumLocalSpecs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777723"></a>

## PcpBuildPropertyIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/propertyIndex.h, строка 104 · prototype

```
PCP_API void PcpBuildPropertyIndex(const SdfPath & propertyPath,PcpCache * cache,PcpPropertyIndex * propertyIndex,PcpErrorVector * allErrors)
```

Реализация для этой записи пока не установлена.

<a id="sym-777724"></a>

## PcpBuildPrimPropertyIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/propertyIndex.h, строка 113 · prototype

```
PCP_API void PcpBuildPrimPropertyIndex(const SdfPath & propertyPath,const PcpCache & cache,const PcpPrimIndex & owningPrimIndex,PcpPropertyIndex * propertyIndex,PcpErrorVector * allErrors)
```

Реализация для этой записи пока не установлена.

<a id="sym-777725"></a>

## PcpVariantFallbackMapFromPython

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/pyUtils.h, строка 24 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE PCP_API bool PcpVariantFallbackMapFromPython(const pxr_boost::python::dict & dict,PcpVariantFallbackMap * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-777726"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/site.h, строка 21 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_AND_REF_PTRS(PcpLayerStack)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-777727"></a>

## PcpSite::PcpSite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/site.h, строка 35 · prototype

```
PCP_API PcpSite::PcpSite()
```

Реализация для этой записи пока не установлена.

<a id="sym-777728"></a>

## PcpSite::PcpSite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/site.h, строка 38 · prototype

```
PCP_API PcpSite::PcpSite(const PcpLayerStackIdentifier &,const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-777729"></a>

## PcpSite::PcpSite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/site.h, строка 40 · prototype

```
PCP_API PcpSite::PcpSite(const PcpLayerStackPtr &,const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-777730"></a>

## PcpSite::PcpSite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/site.h, строка 42 · prototype

```
PCP_API PcpSite::PcpSite(const SdfLayerHandle &,const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-777731"></a>

## PcpSite::PcpSite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/site.h, строка 44 · prototype

```
PCP_API PcpSite::PcpSite(const PcpLayerStackSite &)
```

Реализация для этой записи пока не установлена.

<a id="sym-777732"></a>

## PcpSite::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/site.h, строка 47 · prototype

```
PCP_API bool PcpSite::operator ==(const PcpSite & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777733"></a>

## PcpSite::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/site.h, строка 49 · function

```
bool PcpSite::operator !=(const PcpSite & rhs) const
```

AST · строки 49–51

```
50 Возвращает !(*this == rhs)
```

<a id="sym-777734"></a>

## PcpSite::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/site.h, строка 54 · prototype

```
PCP_API bool PcpSite::operator <(const PcpSite & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777735"></a>

## PcpSite::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/site.h, строка 56 · function

```
bool PcpSite::operator <=(const PcpSite & rhs) const
```

AST · строки 56–58

```
57 Возвращает !(rhs < *this)
```

<a id="sym-777736"></a>

## PcpSite::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/site.h, строка 60 · function

```
bool PcpSite::operator >(const PcpSite & rhs) const
```

AST · строки 60–62

```
61 Возвращает rhs < *this
```

<a id="sym-777737"></a>

## PcpSite::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/site.h, строка 64 · function

```
bool PcpSite::operator >=(const PcpSite & rhs) const
```

AST · строки 64–66

```
65 Возвращает !(*this < rhs)
```

<a id="sym-777738"></a>

## PcpSite::Hash::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/site.h, строка 70 · prototype

```
PCP_API size_t PcpSite::Hash::operator ()(const PcpSite &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777739"></a>

## PcpLayerStackSite::PcpLayerStackSite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/site.h, строка 85 · prototype

```
PCP_API PcpLayerStackSite::PcpLayerStackSite()
```

Реализация для этой записи пока не установлена.

<a id="sym-777740"></a>

## PcpLayerStackSite::PcpLayerStackSite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/site.h, строка 88 · prototype

```
PCP_API PcpLayerStackSite::PcpLayerStackSite(const PcpLayerStackRefPtr &,const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-777741"></a>

## PcpLayerStackSite::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/site.h, строка 91 · prototype

```
PCP_API bool PcpLayerStackSite::operator ==(const PcpLayerStackSite & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777742"></a>

## PcpLayerStackSite::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/site.h, строка 93 · function

```
bool PcpLayerStackSite::operator !=(const PcpLayerStackSite & rhs) const
```

AST · строки 93–95

```
94 Возвращает !(*this == rhs)
```

<a id="sym-777743"></a>

## PcpLayerStackSite::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/site.h, строка 98 · prototype

```
PCP_API bool PcpLayerStackSite::operator <(const PcpLayerStackSite & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777744"></a>

## PcpLayerStackSite::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/site.h, строка 100 · function

```
bool PcpLayerStackSite::operator <=(const PcpLayerStackSite & rhs) const
```

AST · строки 100–102

```
101 Возвращает !(rhs < *this)
```

<a id="sym-777745"></a>

## PcpLayerStackSite::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/site.h, строка 104 · function

```
bool PcpLayerStackSite::operator >(const PcpLayerStackSite & rhs) const
```

AST · строки 104–106

```
105 Возвращает rhs < *this
```

<a id="sym-777746"></a>

## PcpLayerStackSite::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/site.h, строка 108 · function

```
bool PcpLayerStackSite::operator >=(const PcpLayerStackSite & rhs) const
```

AST · строки 108–110

```
109 Возвращает !(*this < rhs)
```

<a id="sym-777747"></a>

## PcpLayerStackSite::Hash::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/site.h, строка 115 · prototype

```
PCP_API size_t PcpLayerStackSite::Hash::operator ()(const PcpLayerStackSite &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777748"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/site.h, строка 120 · prototype

```
PCP_API std::ostream & operator <<(std::ostream &,const PcpSite &)
```

Реализация для этой записи пока не установлена.

<a id="sym-777749"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/site.h, строка 122 · prototype

```
PCP_API std::ostream & operator <<(std::ostream &,const PcpLayerStackSite &)
```

Реализация для этой записи пока не установлена.

<a id="sym-777750"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/site.h, строка 126 · function

```
size_t hash_value(const PcpSite & site)
```

AST · строки 126–129

```
128 Возвращает PcpSite::Hash()(site)
```

<a id="sym-777751"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/site.h, строка 133 · function

```
size_t hash_value(const PcpLayerStackSite & site)
```

AST · строки 133–136

```
135 Возвращает PcpLayerStackSite::Hash()(site)
```

<a id="sym-777752"></a>

## PcpCompareSiblingNodeStrength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/strengthOrdering.h, строка 25 · prototype

```
PCP_API int PcpCompareSiblingNodeStrength(const PcpNodeRef & a,const PcpNodeRef & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-777753"></a>

## PcpCompareNodeStrength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/strengthOrdering.h, строка 36 · prototype

```
PCP_API int PcpCompareNodeStrength(const PcpNodeRef & a,const PcpNodeRef & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-777754"></a>

## PcpCompareSiblingPayloadNodeStrength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/strengthOrdering.h, строка 47 · prototype

```
PCP_API int PcpCompareSiblingPayloadNodeStrength(const PcpNodeRef & payloadParent,int payloadArcNum,const PcpNodeRef & siblingNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-777755"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/targetIndex.h, строка 18 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE SDF_DECLARE_HANDLES(SdfSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-777756"></a>

## PcpBuildTargetIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/targetIndex.h, строка 48 · prototype

```
PCP_API void PcpBuildTargetIndex(const PcpSite & propSite,const PcpPropertyIndex & propIndex,const SdfSpecType relOrAttrType,PcpTargetIndex * targetIndex,PcpErrorVector * allErrors)
```

Реализация для этой записи пока не установлена.

<a id="sym-777757"></a>

## PcpBuildFilteredTargetIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/targetIndex.h, строка 77 · prototype

```
PCP_API void PcpBuildFilteredTargetIndex(const PcpSite & propSite,const PcpPropertyIndex & propIndex,const SdfSpecType relOrAttrType,const bool localOnly,const SdfSpecHandle & stopProperty,const bool includeStopProperty,PcpCache * cacheForValidation,PcpTargetIndex * targetIndex,SdfPathVector * deletedPaths,PcpErrorVector * allErrors)
```

Реализация для этой записи пока не установлена.

<a id="sym-777758"></a>

## PcpIsInheritArc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/types.h, строка 72 · function

```
bool PcpIsInheritArc(PcpArcType arcType)
```

AST · строки 72–75

```
74 Возвращает (arcType == PcpArcTypeInherit)
```

<a id="sym-777759"></a>

## PcpIsSpecializeArc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/types.h, строка 80 · function

```
bool PcpIsSpecializeArc(PcpArcType arcType)
```

AST · строки 80–83

```
82 Возвращает (arcType == PcpArcTypeSpecialize)
```

<a id="sym-777760"></a>

## PcpIsClassBasedArc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/types.h, строка 92 · function

```
bool PcpIsClassBasedArc(PcpArcType arcType)
```

AST · строки 92–95

```
94 Возвращает PcpIsInheritArc(arcType) || PcpIsSpecializeArc(arcType)
```

<a id="sym-777761"></a>

## Pcp_SdSiteRef::Pcp_SdSiteRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/types.h, строка 115 · function

```
Pcp_SdSiteRef::Pcp_SdSiteRef(const SdfLayerRefPtr & layer_,const SdfPath & path_)
```

AST · строки 115–119

```
115 Инициализирует — : layer(layer_), path(path_)
117 Пустое тело функции.
```

<a id="sym-777762"></a>

## Pcp_SdSiteRef::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/types.h, строка 121 · function

```
bool Pcp_SdSiteRef::operator ==(const Pcp_SdSiteRef & other) const
```

AST · строки 121–124

```
123 Возвращает layer == other.layer && path == other.path
```

<a id="sym-777763"></a>

## Pcp_SdSiteRef::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/types.h, строка 126 · function

```
bool Pcp_SdSiteRef::operator !=(const Pcp_SdSiteRef & other) const
```

AST · строки 126–129

```
128 Возвращает !(*this == other)
```

<a id="sym-777764"></a>

## Pcp_SdSiteRef::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/types.h, строка 131 · function

```
bool Pcp_SdSiteRef::operator <(const Pcp_SdSiteRef & other) const
```

AST · строки 131–135

```
133 Возвращает layer < other.layer || (!(other.layer < layer) && path < other.path)
```

<a id="sym-777765"></a>

## Pcp_SdSiteRef::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/types.h, строка 137 · function

```
bool Pcp_SdSiteRef::operator <=(const Pcp_SdSiteRef & other) const
```

AST · строки 137–140

```
139 Возвращает !(other < *this)
```

<a id="sym-777766"></a>

## Pcp_SdSiteRef::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/types.h, строка 142 · function

```
bool Pcp_SdSiteRef::operator >(const Pcp_SdSiteRef & other) const
```

AST · строки 142–145

```
144 Возвращает other < *this
```

<a id="sym-777767"></a>

## Pcp_SdSiteRef::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/types.h, строка 147 · function

```
bool Pcp_SdSiteRef::operator >=(const Pcp_SdSiteRef & other) const
```

AST · строки 147–150

```
149 Возвращает !(*this < other)
```

<a id="sym-777768"></a>

## Pcp_CompressedSdSite::Pcp_CompressedSdSite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/pcp/types.h, строка 160 · function

```
Pcp_CompressedSdSite::Pcp_CompressedSdSite(size_t nodeIndex_,size_t layerIndex_)
```

AST · строки 160–166

```
160 Инициализирует — : nodeIndex(static_cast<uint16_t>(nodeIndex_)), layerIndex(static_cast<uint16_t>(layerIndex_))
164 Вызывает TF_VERIFY(nodeIndex_ < (size_t(1) << 16))
165 Вызывает TF_VERIFY(layerIndex_ < (size_t(1) << 16))
```

<a id="sym-777769"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 27 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_AND_REF_PTRS(SdfAbstractData)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-777770"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 36 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(SdfDataTokens,SDF_API,SDF_DATA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-777771"></a>

## SdfAbstractData::SdfAbstractData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 59 · function

```
SdfAbstractData::SdfAbstractData()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-777772"></a>

## SdfAbstractData::~SdfAbstractData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 61 · prototype

```
SDF_API SdfAbstractData::~SdfAbstractData()
```

Реализация для этой записи пока не установлена.

<a id="sym-777773"></a>

## SdfAbstractData::CopyFrom

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 68 · prototype

```
SDF_API void SdfAbstractData::CopyFrom(const SdfAbstractDataConstPtr & source)
```

Реализация для этой записи пока не установлена.

<a id="sym-777774"></a>

## SdfAbstractData::StreamsData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 78 · prototype

```
SDF_API bool SdfAbstractData::StreamsData() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777775"></a>

## SdfAbstractData::IsDetached

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 99 · prototype

```
SDF_API bool SdfAbstractData::IsDetached() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777776"></a>

## SdfAbstractData::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 106 · prototype

```
SDF_API bool SdfAbstractData::IsEmpty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777777"></a>

## SdfAbstractData::Equals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 116 · prototype

```
SDF_API bool SdfAbstractData::Equals(const SdfAbstractDataRefPtr & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777778"></a>

## SdfAbstractData::WriteToStream

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 123 · prototype

```
SDF_API void SdfAbstractData::WriteToStream(std::ostream & out) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777779"></a>

## SdfAbstractData::CreateSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 131 · prototype

```
SDF_API void SdfAbstractData::CreateSpec(const SdfPath & path,SdfSpecType specType)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777780"></a>

## SdfAbstractData::HasSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 136 · prototype

```
SDF_API bool SdfAbstractData::HasSpec(const SdfPath & path) const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777781"></a>

## SdfAbstractData::EraseSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 141 · prototype

```
SDF_API void SdfAbstractData::EraseSpec(const SdfPath & path)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777782"></a>

## SdfAbstractData::MoveSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 146 · prototype

```
SDF_API void SdfAbstractData::MoveSpec(const SdfPath & oldPath,const SdfPath & newPath)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777783"></a>

## SdfAbstractData::GetSpecType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 151 · prototype

```
SdfSpecType SdfAbstractData::GetSpecType(const SdfPath & path) const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777784"></a>

## SdfAbstractData::VisitSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 158 · prototype

```
SDF_API void SdfAbstractData::VisitSpecs(SdfAbstractDataSpecVisitor * visitor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777785"></a>

## SdfAbstractData::Has

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 168 · prototype

```
SDF_API bool SdfAbstractData::Has(const SdfPath & path,const TfToken & fieldName,SdfAbstractDataValue * value) const
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777786"></a>

## SdfAbstractData::Has

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 174 · prototype

```
SDF_API bool SdfAbstractData::Has(const SdfPath & path,const TfToken & fieldName,VtValue * value=NULL) const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777787"></a>

## SdfAbstractData::HasSpecAndField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 189 · prototype

```
SDF_API bool SdfAbstractData::HasSpecAndField(const SdfPath & path,const TfToken & fieldName,SdfAbstractDataValue * value,SdfSpecType * specType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777788"></a>

## SdfAbstractData::HasSpecAndField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 204 · prototype

```
SDF_API bool SdfAbstractData::HasSpecAndField(const SdfPath & path,const TfToken & fieldName,VtValue * value,SdfSpecType * specType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777789"></a>

## SdfAbstractData::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 210 · prototype

```
SDF_API VtValue SdfAbstractData::Get(const SdfPath & path,const TfToken & fieldName) const
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777790"></a>

## SdfAbstractData::GetTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 223 · prototype

```
SDF_API std::type_info const & SdfAbstractData::GetTypeid(const SdfPath & path,const TfToken & fieldName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777791"></a>

## SdfAbstractData::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 230 · prototype

```
SDF_API void SdfAbstractData::Set(const SdfPath & path,const TfToken & fieldName,const VtValue & value)
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777792"></a>

## SdfAbstractData::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 237 · prototype

```
SDF_API void SdfAbstractData::Set(const SdfPath & path,const TfToken & fieldName,const SdfAbstractDataConstValue & value)
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777793"></a>

## SdfAbstractData::Erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 242 · prototype

```
SDF_API void SdfAbstractData::Erase(const SdfPath & path,const TfToken & fieldName)
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777794"></a>

## SdfAbstractData::List

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 247 · prototype

```
SDF_API std::vector<TfToken> SdfAbstractData::List(const SdfPath & path) const
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777795"></a>

## SdfAbstractData::GetAs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 252 · prototype

```
T SdfAbstractData::GetAs(const SdfPath & path,const TfToken & fieldName,const T & defaultValue=T ()) const
```

[Разбор связанной реализации](symbols-0778.md#sym-777815)

Комментарий исходника

```
Return the value for the given \a path and \a fieldName. Returns the
provided \a defaultValue value if none is set.
```

<a id="sym-777796"></a>

## SdfAbstractData::HasDictKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 267 · prototype

```
SDF_API bool SdfAbstractData::HasDictKey(const SdfPath & path,const TfToken & fieldName,const TfToken & keyPath,SdfAbstractDataValue * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777797"></a>

## SdfAbstractData::HasDictKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 272 · prototype

```
SDF_API bool SdfAbstractData::HasDictKey(const SdfPath & path,const TfToken & fieldName,const TfToken & keyPath,VtValue * value=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777798"></a>

## SdfAbstractData::GetDictValueByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 279 · prototype

```
SDF_API VtValue SdfAbstractData::GetDictValueByKey(const SdfPath & path,const TfToken & fieldName,const TfToken & keyPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777799"></a>

## SdfAbstractData::SetDictValueByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 289 · prototype

```
SDF_API void SdfAbstractData::SetDictValueByKey(const SdfPath & path,const TfToken & fieldName,const TfToken & keyPath,const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-777800"></a>

## SdfAbstractData::SetDictValueByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 294 · prototype

```
SDF_API void SdfAbstractData::SetDictValueByKey(const SdfPath & path,const TfToken & fieldName,const TfToken & keyPath,const SdfAbstractDataConstValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-777801"></a>

## SdfAbstractData::EraseDictValueByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 303 · prototype

```
SDF_API void SdfAbstractData::EraseDictValueByKey(const SdfPath & path,const TfToken & fieldName,const TfToken & keyPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-777802"></a>

## SdfAbstractData::ListDictKeys

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 311 · prototype

```
SDF_API std::vector<TfToken> SdfAbstractData::ListDictKeys(const SdfPath & path,const TfToken & fieldName,const TfToken & keyPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777803"></a>

## SdfAbstractData::ListAllTimeSamples

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 331 · prototype

```
SDF_API std::set<double> SdfAbstractData::ListAllTimeSamples() const
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777804"></a>

## SdfAbstractData::ListTimeSamplesForPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 335 · prototype

```
SDF_API std::set<double> SdfAbstractData::ListTimeSamplesForPath(const SdfPath & path) const
```

Явное объявление · строки 335–335

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777805"></a>

## SdfAbstractData::GetBracketingTimeSamples

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 339 · prototype

```
SDF_API bool SdfAbstractData::GetBracketingTimeSamples(double time,double * tLower,double * tUpper) const
```

Явное объявление · строки 339–339

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777806"></a>

## SdfAbstractData::GetNumTimeSamplesForPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 344 · prototype

```
SDF_API size_t SdfAbstractData::GetNumTimeSamplesForPath(const SdfPath & path) const
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777807"></a>

## SdfAbstractData::GetBracketingTimeSamplesForPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 348 · prototype

```
SDF_API bool SdfAbstractData::GetBracketingTimeSamplesForPath(const SdfPath & path,double time,double * tLower,double * tUpper) const
```

Явное объявление · строки 348–348

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777808"></a>

## SdfAbstractData::GetPreviousTimeSampleForPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 366 · prototype

```
SDF_API bool SdfAbstractData::GetPreviousTimeSampleForPath(const SdfPath & path,double time,double * tPrevious) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777809"></a>

## SdfAbstractData::QueryTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 371 · prototype

```
SDF_API bool SdfAbstractData::QueryTimeSample(const SdfPath & path,double time,VtValue * optionalValue=NULL) const
```

Явное объявление · строки 371–371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777810"></a>

## SdfAbstractData::QueryTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 375 · prototype

```
SDF_API bool SdfAbstractData::QueryTimeSample(const SdfPath & path,double time,SdfAbstractDataValue * optionalValue) const
```

Явное объявление · строки 375–375

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777811"></a>

## SdfAbstractData::QueryTimeSampleTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 387 · prototype

```
SDF_API const std::type_info & SdfAbstractData::QueryTimeSampleTypeid(const SdfPath & path,double time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777812"></a>

## SdfAbstractData::SetTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 391 · prototype

```
SDF_API void SdfAbstractData::SetTimeSample(const SdfPath & path,double time,const VtValue & value)
```

Явное объявление · строки 391–391

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777813"></a>

## SdfAbstractData::EraseTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 396 · prototype

```
SDF_API void SdfAbstractData::EraseTimeSample(const SdfPath & path,double time)
```

Явное объявление · строки 396–396

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777814"></a>

## SdfAbstractData::_VisitSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 407 · prototype

```
SDF_API void SdfAbstractData::_VisitSpecs(SdfAbstractDataSpecVisitor * visitor) const
```

Явное объявление · строки 407–407

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777815"></a>

## SdfAbstractData::GetAs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 411 · function

```
T SdfAbstractData::GetAs(const SdfPath & path,const TfToken & field,const T & defaultVal) const
```

AST · строки 411–420

```
415 Объявляет — VtValue val = Get(path, field);
416 Если (val.IsHolding<T>())
417   Возвращает val.UncheckedGet<T>()
419 Возвращает defaultVal
```

<a id="sym-777816"></a>

## SdfAbstractDataValue::StoreValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 431 · function

```
bool SdfAbstractDataValue::StoreValue(T && v)
```

AST · строки 431–456

```
434 Операция — using Type = std::remove_cv_t<std::remove_reference_t<T>>;
436 Если (std::is_same_v<Type, VtValue>)
437   Возвращает _StoreVtValue(std::forward<T>(v))
440 Записывает в isValueBlock значение false
441 Записывает в isAnimationBlock значение false
442 Записывает в typeMismatch значение false
443 Если (std::is_same_v<Type, SdfValueBlock>)
444   Записывает в isValueBlock значение true
445   Возвращает true
446 Иначе
446   Если (std::is_same_v<Type, SdfAnimationBlock>)
447     Записывает в isAnimationBlock значение true
448     Возвращает true
450 Если (TfSafeTypeCompare(typeid(Type), valueType))
451   Записывает в *static_cast<Type*>(value) значение std::forward<T>(v)
452   Возвращает true
454 Записывает в typeMismatch значение true
455 Возвращает false
```

<a id="sym-777817"></a>

## SdfAbstractDataValue::SdfAbstractDataValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 465 · function

```
SdfAbstractDataValue::SdfAbstractDataValue(void * value_,const std::type_info & valueType_)
```

AST · строки 465–471

```
466 Инициализирует — : value(value_) , valueType(valueType_) , isValueBlock(false) , isAnimationBlock(false) , typeMismatch(false)
471 Пустое тело функции.
```

<a id="sym-777818"></a>

## SdfAbstractDataValue::_StoreVtValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 474 · prototype

```
bool SdfAbstractDataValue::_StoreVtValue(const VtValue & value)
```

Явное объявление · строки 474–474

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777819"></a>

## SdfAbstractDataValue::_StoreVtValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 475 · prototype

```
bool SdfAbstractDataValue::_StoreVtValue(VtValue && value)
```

Явное объявление · строки 475–475

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777820"></a>

## SdfAbstractDataTypedValue::SdfAbstractDataTypedValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 495 · function

```
SdfAbstractDataTypedValue::SdfAbstractDataTypedValue(T * value)
```

AST · строки 495–497

```
496 Инициализирует — : SdfAbstractDataValue(value, typeid(T))
497 Пустое тело функции.
```

<a id="sym-777821"></a>

## SdfAbstractDataTypedValue::_Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 500 · function

```
T const & SdfAbstractDataTypedValue::_Get(const VtValue & v)
```

Границы Ctags · строки 500–502

```
501 Возвращает v.UncheckedGet<T>()
```

<a id="sym-777822"></a>

## SdfAbstractDataTypedValue::_Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 504 · function

```
T SdfAbstractDataTypedValue::_Get(VtValue && v)
```

AST · строки 504–506

```
505 Возвращает v.UncheckedRemove<T>()
```

<a id="sym-777823"></a>

## SdfAbstractDataTypedValue::_StoreVtValueImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 509 · function

```
bool SdfAbstractDataTypedValue::_StoreVtValueImpl(Value && v)
```

AST · строки 509–536

```
510 Записывает в typeMismatch значение false
511 Записывает в isValueBlock значение false
512 Записывает в isAnimationBlock значение false
513 Если (ARCH_LIKELY(std::forward<Value>(v).template IsHolding<T>()))
514   Записывает в *static_cast<T*>(value) значение _Get(std::forward<Value>(v))
515   Если (std::is_same_v<T, SdfValueBlock>)
516     Записывает в isValueBlock значение true
517   Иначе
517     Если (std::is_same_v<T, SdfAnimationBlock>)
518       Записывает в isAnimationBlock значение true
520   Возвращает true
523 Если (std::forward<Value>(v).template IsHolding<SdfValueBlock>())
524   Записывает в isValueBlock значение true
525   Возвращает true
527 Иначе
527   Если (std::forward<Value>(v).template IsHolding<SdfAnimationBlock>())
529     Записывает в isAnimationBlock значение true
530     Возвращает true
533 Записывает в typeMismatch значение true
535 Возвращает false
```

<a id="sym-777824"></a>

## SdfAbstractDataTypedValue::_StoreVtValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 539 · function

```
bool SdfAbstractDataTypedValue::_StoreVtValue(const VtValue & v)
```

Возвращает результат _StoreVtValueImpl с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 539–541

```
540 Возвращает _StoreVtValueImpl(v)
```

<a id="sym-777825"></a>

## SdfAbstractDataTypedValue::_StoreVtValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 544 · function

```
bool SdfAbstractDataTypedValue::_StoreVtValue(VtValue && v)
```

Возвращает результат _StoreVtValueImpl с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 544–546

```
545 Возвращает _StoreVtValueImpl(v)
```

<a id="sym-777826"></a>

## SdfAbstractDataConstValue::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 557 · prototype

```
bool SdfAbstractDataConstValue::GetValue(VtValue * value) const
```

Явное объявление · строки 557–557

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777827"></a>

## SdfAbstractDataConstValue::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 559 · function

```
bool SdfAbstractDataConstValue::GetValue(T * v) const
```

AST · строки 559–566

```
561 Если (TfSafeTypeCompare(typeid(T), valueType))
562   Записывает в *v значение *static_cast<const T*>(value)
563   Возвращает true
565 Возвращает false
```

<a id="sym-777828"></a>

## SdfAbstractDataConstValue::IsEqual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 568 · prototype

```
bool SdfAbstractDataConstValue::IsEqual(const VtValue & value) const
```

Явное объявление · строки 568–568

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777829"></a>

## SdfAbstractDataConstValue::SdfAbstractDataConstValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 576 · function

```
SdfAbstractDataConstValue::SdfAbstractDataConstValue(const void * value_,const std::type_info & valueType_,const bool isArrayEdit_,const std::type_info & elementValueType_)
```

AST · строки 576–585

```
580 Инициализирует — : value(value_) , valueType(valueType_) , isArrayEdit(isArrayEdit_) , elementValueType(elementValueType_)
584 Пустое тело функции.
```

<a id="sym-777830"></a>

## SdfAbstractDataConstTypedValue::_GetElementType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 605 · function

```
std::type_info const & SdfAbstractDataConstTypedValue::_GetElementType()
```

Границы Ctags с фрагментами · строки 605–612

```
606 Если (VtIsArrayEdit<T>::value)
607   Возвращает typeid(typename T::ElementType)
609 Иначе
610   Возвращает typeid(void)
```

<a id="sym-777831"></a>

## SdfAbstractDataConstTypedValue::SdfAbstractDataConstTypedValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 614 · function

```
SdfAbstractDataConstTypedValue::SdfAbstractDataConstTypedValue(const T * value)
```

AST · строки 614–617

```
615 Инициализирует — : SdfAbstractDataConstValue( value, typeid(T), VtIsArrayEdit<T>::value, this->_GetElementType())
617 Пустое тело функции.
```

<a id="sym-777832"></a>

## SdfAbstractDataConstTypedValue::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 619 · function

```
bool SdfAbstractDataConstTypedValue::GetValue(VtValue * v) const
```

AST · строки 619–623

```
621 Записывает в *v значение _GetValue()
622 Возвращает true
```

<a id="sym-777833"></a>

## SdfAbstractDataConstTypedValue::IsEqual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 625 · function

```
bool SdfAbstractDataConstTypedValue::IsEqual(const VtValue & v) const
```

AST · строки 625–628

```
627 Возвращает (v.IsHolding<T>() && v.UncheckedGet<T>() == _GetValue())
```

<a id="sym-777834"></a>

## SdfAbstractDataConstTypedValue::_GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 631 · function

```
const T & SdfAbstractDataConstTypedValue::_GetValue() const
```

Границы Ctags · строки 631–634

```
633 Возвращает *static_cast<const T*>(value)
```

<a id="sym-777835"></a>

## SdfAbstractDataConstTypedValue::SdfAbstractDataConstTypedValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 645 · function

```
SdfAbstractDataConstTypedValue::SdfAbstractDataConstTypedValue(const CharArray * value)
```

AST · строки 645–648

```
646 Инициализирует — : SdfAbstractDataConstTypedValue<std::string>(&_str) , _str(*value)
648 Пустое тело функции.
```

<a id="sym-777836"></a>

## SdfAbstractDataSpecVisitor::~SdfAbstractDataSpecVisitor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 663 · prototype

```
SDF_API SdfAbstractDataSpecVisitor::~SdfAbstractDataSpecVisitor()
```

Реализация для этой записи пока не установлена.

<a id="sym-777837"></a>

## SdfAbstractDataSpecVisitor::VisitSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 669 · prototype

```
SDF_API bool SdfAbstractDataSpecVisitor::VisitSpec(const SdfAbstractData & data,const SdfPath & path)
```

Явное объявление · строки 669–669

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777838"></a>

## SdfAbstractDataSpecVisitor::Done

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/abstractData.h, строка 675 · prototype

```
SDF_API void SdfAbstractDataSpecVisitor::Done(const SdfAbstractData & data)
```

Явное объявление · строки 675–675

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-777839"></a>

## Sdf_AccessorHelpers::GetSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/accessorHelpers.h, строка 204 · function

```
const SdfSchemaBase & Sdf_AccessorHelpers::GetSchema(const T * spec)
```

Возвращает результат spec->GetSchema без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 204–205

```
205 Возвращает spec->GetSchema()
```

<a id="sym-777840"></a>

## Sdf_AccessorHelpers::GetField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/accessorHelpers.h, строка 207 · function

```
VtValue Sdf_AccessorHelpers::GetField(const T * spec,const TfToken & key)
```

Возвращает результат spec->GetField с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–208

```
208 Возвращает spec->GetField(key)
```

<a id="sym-777841"></a>

## Sdf_AccessorHelpers::SetField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/accessorHelpers.h, строка 211 · function

```
bool Sdf_AccessorHelpers::SetField(T * spec,const TfToken & key,const V & value)
```

Возвращает результат spec->SetField с аргументами key, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–212

```
212 Возвращает spec->SetField(key, value)
```

<a id="sym-777842"></a>

## Sdf_AccessorHelpers::HasField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/accessorHelpers.h, строка 214 · function

```
bool Sdf_AccessorHelpers::HasField(const T * spec,const TfToken & key)
```

Возвращает результат spec->HasField с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–215

```
215 Возвращает spec->HasField(key)
```

<a id="sym-777843"></a>

## Sdf_AccessorHelpers::ClearField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/accessorHelpers.h, строка 217 · function

```
void Sdf_AccessorHelpers::ClearField(T * spec,const TfToken & key)
```

Передаёт управление spec->ClearField с аргументами key. Сам вызов записан как отдельная инструкция.

AST · строки 217–218

```
218 Вызывает spec->ClearField(key)
```

<a id="sym-777844"></a>

## Sdf_AccessorHelpers::GetSpecHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/accessorHelpers.h, строка 220 · function

```
SdfSpecHandle Sdf_AccessorHelpers::GetSpecHandle(const T * spec)
```

Возвращает результат SdfCreateNonConstHandle с аргументами spec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–221

```
221 Возвращает SdfCreateNonConstHandle(spec)
```

<a id="sym-777845"></a>

## Sdf_AccessorHelpers::GetSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/accessorHelpers.h, строка 227 · function

```
const SdfSchemaBase & Sdf_AccessorHelpers::GetSchema(const T * spec)
```

Границы Ctags · строки 227–228

```
228 Возвращает spec->_GetSpec().GetSchema()
```

<a id="sym-777846"></a>

## Sdf_AccessorHelpers::GetField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/accessorHelpers.h, строка 230 · function

```
VtValue Sdf_AccessorHelpers::GetField(const T * spec,const TfToken & key)
```

AST · строки 230–231

```
231 Возвращает spec->_GetSpec().GetField(key)
```

<a id="sym-777847"></a>

## Sdf_AccessorHelpers::SetField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/accessorHelpers.h, строка 234 · function

```
bool Sdf_AccessorHelpers::SetField(T * spec,const TfToken & key,const V & value)
```

AST · строки 234–235

```
235 Возвращает spec->_GetSpec().SetField(key, value)
```

<a id="sym-777848"></a>

## Sdf_AccessorHelpers::HasField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/accessorHelpers.h, строка 237 · function

```
bool Sdf_AccessorHelpers::HasField(const T * spec,const TfToken & key)
```

AST · строки 237–238

```
238 Возвращает spec->_GetSpec().HasField(key)
```

<a id="sym-777849"></a>

## Sdf_AccessorHelpers::ClearField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/accessorHelpers.h, строка 240 · function

```
void Sdf_AccessorHelpers::ClearField(T * spec,const TfToken & key)
```

AST · строки 240–241

```
241 Вызывает spec->_GetSpec().ClearField(key)
```

<a id="sym-777850"></a>

## Sdf_AccessorHelpers::GetSpecHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/accessorHelpers.h, строка 243 · function

```
SdfSpecHandle Sdf_AccessorHelpers::GetSpecHandle(const T * spec)
```

AST · строки 243–244

```
244 Возвращает SdfCreateNonConstHandle(&(spec->_GetSpec()))
```

<a id="sym-777851"></a>

## SdfAllowed::SdfAllowed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/allowed.h, строка 37 · function

```
SdfAllowed::SdfAllowed()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-777852"></a>

## SdfAllowed::SdfAllowed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/allowed.h, строка 39 · function

```
SdfAllowed::SdfAllowed(bool x)
```

Передаёт управление TF_AXIOM с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 39–39

```
39 Вызывает TF_AXIOM(x)
```

<a id="sym-777853"></a>

## SdfAllowed::SdfAllowed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/allowed.h, строка 41 · function

```
SdfAllowed::SdfAllowed(const char * whyNot)
```

AST · строки 41–41

```
41 Инициализирует — : _state(std::string(whyNot))
41 Пустое тело функции.
```

<a id="sym-777854"></a>

## SdfAllowed::SdfAllowed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/allowed.h, строка 43 · function

```
SdfAllowed::SdfAllowed(const std::string & whyNot)
```

AST · строки 43–43

```
43 Инициализирует — : _state(whyNot)
43 Пустое тело функции.
```

<a id="sym-777855"></a>

## SdfAllowed::SdfAllowed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/allowed.h, строка 45 · function

```
SdfAllowed::SdfAllowed(bool condition,const char * whyNot)
```

AST · строки 45–46

```
45 Инициализирует — : SdfAllowed(condition, std::string(whyNot))
46 Пустое тело функции.
```

<a id="sym-777856"></a>

## SdfAllowed::SdfAllowed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/allowed.h, строка 48 · function

```
SdfAllowed::SdfAllowed(bool condition,const std::string & whyNot)
```

AST · строки 48–50

```
48 Инициализирует — : _state(condition ? std::nullopt : std::make_optional(whyNot))
50 Пустое тело функции.
```

<a id="sym-777857"></a>

## SdfAllowed::SdfAllowed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/allowed.h, строка 52 · function

```
SdfAllowed::SdfAllowed(const Pair & x)
```

AST · строки 52–52

```
52 Инициализирует — : SdfAllowed(x.first, x.second)
52 Пустое тело функции.
```

<a id="sym-777858"></a>

## SdfAllowed::~SdfAllowed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/allowed.h, строка 53 · function

```
SdfAllowed::~SdfAllowed()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-777859"></a>

## SdfAllowed::operator UnspecifiedBoolType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/allowed.h, строка 60 · function

```
SdfAllowed::operator UnspecifiedBoolType() const
```

Границы Ctags · строки 60–63

```
62 Возвращает _state ? NULL : &SdfAllowed::_state
```

<a id="sym-777860"></a>

## SdfAllowed::operator !

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/allowed.h, строка 66 · function

```
bool SdfAllowed::operator !() const
```

AST · строки 66–69

```
68 Возвращает static_cast<bool>(_state)
```

<a id="sym-777861"></a>

## SdfAllowed::operator const std::string&

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/allowed.h, строка 73 · function

```
SdfAllowed::operator const std::string&() const
```

Возвращает результат GetWhyNot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 73–76

```
75 Возвращает GetWhyNot()
```

<a id="sym-777862"></a>

## SdfAllowed::GetWhyNot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/allowed.h, строка 80 · prototype

```
SDF_API const std::string & SdfAllowed::GetWhyNot() const
```

Комментарий исходника

```
Returns the reason why the operation is not allowed.  If the
operation is allowed this returns the empty string.
```

<a id="sym-777863"></a>

## SdfAllowed::IsAllowed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/allowed.h, строка 84 · function

```
bool SdfAllowed::IsAllowed(std::string * whyNot) const
```

AST · строки 84–90

```
86 Если (whyNot && _state)
87   Записывает в *whyNot значение *_state
89 Возвращает !_state
```

<a id="sym-777864"></a>

## SdfAllowed::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/allowed.h, строка 94 · function

```
bool SdfAllowed::operator ==(const SdfAllowed & other) const
```

Результат определяет оператор == для левого операнда _state и правого операнда other._state.

AST · строки 94–97

```
96 Возвращает _state == other._state
```

<a id="sym-777865"></a>

## SdfAllowed::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/allowed.h, строка 99 · function

```
bool SdfAllowed::operator !=(const SdfAllowed & other) const
```

AST · строки 99–102

```
101 Возвращает !(*this == other)
```

<a id="sym-777866"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 27 · prototype

```
SDF_DECLARE_HANDLES(SdfLayer)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-777867"></a>

## SdfAssetPathParams::Authored

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 44 · function

```
SdfAssetPathParams & SdfAssetPathParams::Authored(const std::string & authoredPath_)
```

Границы Ctags · строки 44–47

```
45 Записывает в authoredPath значение authoredPath_
46 Возвращает *this
```

<a id="sym-777868"></a>

## SdfAssetPathParams::Evaluated

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 49 · function

```
SdfAssetPathParams & SdfAssetPathParams::Evaluated(const std::string & evaluatedPath_)
```

Границы Ctags · строки 49–52

```
50 Записывает в evaluatedPath значение evaluatedPath_
51 Возвращает *this
```

<a id="sym-777869"></a>

## SdfAssetPathParams::Resolved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 54 · function

```
SdfAssetPathParams & SdfAssetPathParams::Resolved(const std::string & resolvedPath_)
```

Границы Ctags · строки 54–57

```
55 Записывает в resolvedPath значение resolvedPath_
56 Возвращает *this
```

<a id="sym-777870"></a>

## SdfAssetPath::SdfAssetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 86 · prototype

```
SDF_API SdfAssetPath::SdfAssetPath()
```

Комментарий исходника

```
Construct an empty asset path.
```

<a id="sym-777871"></a>

## SdfAssetPath::~SdfAssetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 92 · prototype

```
SDF_API SdfAssetPath::~SdfAssetPath()
```

Комментарий исходника

```
XXX(Epic Games):
We explicitly declare, define, and export a destructor for SdfAssetPaths
so that allocations of its member strings can be tracked and deallocated
using the correct deallocator.
```

<a id="sym-777872"></a>

## SdfAssetPath::SdfAssetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 100 · prototype

```
SDF_API SdfAssetPath::SdfAssetPath(const std::string & authoredPath)
```

Комментарий исходника

```
Construct an asset path with \p authoredPath and no associated
evaluated or resolved path.

If the passed \p authoredPath is not valid UTF-8 or contains C0 or C1
control characters, raise a TfError and return the default-constructed
empty asset path.
```

<a id="sym-777873"></a>

## SdfAssetPath::SdfAssetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 109 · prototype

```
SDF_API SdfAssetPath::SdfAssetPath(const std::string & authoredPath,const std::string & resolvedPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-777874"></a>

## SdfAssetPath::SdfAssetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 118 · prototype

```
SDF_API SdfAssetPath::SdfAssetPath(const SdfAssetPathParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-777875"></a>

## SdfAssetPath::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 126 · function

```
bool SdfAssetPath::operator ==(const SdfAssetPath & rhs) const
```

AST · строки 126–130

```
127 Возвращает _authoredPath == rhs._authoredPath && _evaluatedPath == rhs._evaluatedPath && _resolvedPath == rhs._resolvedPath
```

<a id="sym-777876"></a>

## SdfAssetPath::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 134 · function

```
bool SdfAssetPath::operator !=(const SdfAssetPath & rhs) const
```

AST · строки 134–136

```
135 Возвращает !(*this == rhs)
```

<a id="sym-777877"></a>

## SdfAssetPath::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 139 · prototype

```
SDF_API bool SdfAssetPath::operator <(const SdfAssetPath & rhs) const
```

Комментарий исходника

```
Ordering first by asset path, resolved path, then by evaluated path.
```

<a id="sym-777878"></a>

## SdfAssetPath::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 143 · function

```
bool SdfAssetPath::operator <=(const SdfAssetPath & rhs) const
```

AST · строки 143–145

```
144 Возвращает !(rhs < *this)
```

<a id="sym-777879"></a>

## SdfAssetPath::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 149 · function

```
bool SdfAssetPath::operator >(const SdfAssetPath & rhs) const
```

AST · строки 149–151

```
150 Возвращает rhs < *this
```

<a id="sym-777880"></a>

## SdfAssetPath::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 155 · function

```
bool SdfAssetPath::operator >=(const SdfAssetPath & rhs) const
```

AST · строки 155–157

```
156 Возвращает !(*this < rhs)
```

<a id="sym-777881"></a>

## SdfAssetPath::GetHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 160 · function

```
size_t SdfAssetPath::GetHash() const
```

Возвращает результат TfHash::Combine с аргументами _authoredPath, _evaluatedPath, _resolvedPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–162

```
161 Возвращает TfHash::Combine(_authoredPath, _evaluatedPath, _resolvedPath)
```

<a id="sym-777882"></a>

## SdfAssetPath::Hash::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 167 · function

```
size_t SdfAssetPath::Hash::operator ()(const SdfAssetPath & ap) const
```

Возвращает результат ap.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–169

```
168 Возвращает ap.GetHash()
```

<a id="sym-777883"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 172 · function

```
size_t hash_value(const SdfAssetPath & ap)
```

Возвращает результат ap.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает ap.GetHash()
```

<a id="sym-777884"></a>

## SdfAssetPath::GetAuthoredPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 181 · function

```
const std::string & SdfAssetPath::GetAuthoredPath() const
```

Границы Ctags · строки 181–183

```
182 Возвращает _authoredPath
```

<a id="sym-777885"></a>

## SdfAssetPath::GetAuthoredPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 186 · function

```
std::string SdfAssetPath::GetAuthoredPath() const
```

Возвращает результат std::move с аргументами _authoredPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–188

```
187 Возвращает std::move(_authoredPath)
```

<a id="sym-777886"></a>

## SdfAssetPath::GetEvaluatedPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 198 · function

```
const std::string & SdfAssetPath::GetEvaluatedPath() const
```

Границы Ctags · строки 198–200

```
199 Возвращает _evaluatedPath
```

<a id="sym-777887"></a>

## SdfAssetPath::GetEvaluatedPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 203 · function

```
std::string SdfAssetPath::GetEvaluatedPath() const
```

Возвращает результат std::move с аргументами _evaluatedPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–205

```
204 Возвращает std::move(_evaluatedPath)
```

<a id="sym-777888"></a>

## SdfAssetPath::GetAssetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 211 · function

```
const std::string & SdfAssetPath::GetAssetPath() const
```

Границы Ctags · строки 211–213

```
212 Возвращает _evaluatedPath.empty() ? _authoredPath : _evaluatedPath
```

<a id="sym-777889"></a>

## SdfAssetPath::GetAssetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 216 · function

```
std::string SdfAssetPath::GetAssetPath() const
```

AST · строки 216–219

```
217 Возвращает std::move( _evaluatedPath.empty() ? _authoredPath : _evaluatedPath)
```

<a id="sym-777890"></a>

## SdfAssetPath::GetResolvedPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 227 · function

```
const std::string & SdfAssetPath::GetResolvedPath() const
```

Границы Ctags · строки 227–229

```
228 Возвращает _resolvedPath
```

<a id="sym-777891"></a>

## SdfAssetPath::GetResolvedPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 232 · function

```
std::string SdfAssetPath::GetResolvedPath() const
```

Возвращает результат std::move с аргументами _resolvedPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–234

```
233 Возвращает std::move(_resolvedPath)
```

<a id="sym-777892"></a>

## SdfAssetPath::SetAuthoredPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 243 · function

```
void SdfAssetPath::SetAuthoredPath(const std::string & authoredPath)
```

Выполняет присваивание _authoredPath из authoredPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 243–245

```
244 Записывает в _authoredPath значение authoredPath
```

<a id="sym-777893"></a>

## SdfAssetPath::SetEvaluatedPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 249 · function

```
void SdfAssetPath::SetEvaluatedPath(const std::string & evaluatedPath)
```

Выполняет присваивание _evaluatedPath из evaluatedPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 249–251

```
250 Записывает в _evaluatedPath значение evaluatedPath
```

<a id="sym-777894"></a>

## SdfAssetPath::SetResolvedPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 254 · function

```
void SdfAssetPath::SetResolvedPath(const std::string & resolvedPath)
```

Выполняет присваивание _resolvedPath из resolvedPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 254–256

```
255 Записывает в _resolvedPath значение resolvedPath
```

<a id="sym-777895"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 261 · function

```
void swap(SdfAssetPath & lhs,SdfAssetPath & rhs)
```

AST · строки 261–265

```
262 Вызывает lhs._authoredPath.swap(rhs._authoredPath)
263 Вызывает lhs._evaluatedPath.swap(rhs._evaluatedPath)
264 Вызывает lhs._resolvedPath.swap(rhs._resolvedPath)
```

<a id="sym-777896"></a>

## VT_VALUE_TYPE_CAN_TRANSFORM

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 277 · prototype

```
VT_VALUE_TYPE_CAN_TRANSFORM(SdfAssetPath)
```

[Одноимённые определения макроса](macros.md#macro-2029)

Комментарий исходника

```
SdfAssetPath supports value transforms.
```

<a id="sym-777897"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 288 · prototype

```
SDF_API std::ostream & operator <<(std::ostream & out,const SdfAssetPath & ap)
```

Комментарий исходника

```
Stream insertion operator for the string representation of this assetPath.

\note This always encodes only the result of GetAssetPath().  The resolved
path is ignored for the purpose of this operator.  This means that
two SdfAssetPath s that do not compare equal may produce
indistinguishable ostream output.
```

<a id="sym-777898"></a>

## SdfAnchorAssetPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 295 · prototype

```
SDF_API void SdfAnchorAssetPaths(const SdfLayerHandle & anchor,const VtDictionary & exprVars,TfSpan<SdfAssetPath> assetPaths,std::vector<std::string> * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-777899"></a>

## SdfResolveAssetPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/assetPath.h, строка 304 · prototype

```
SDF_API void SdfResolveAssetPaths(const SdfLayerHandle & anchor,const VtDictionary & exprVars,TfSpan<SdfAssetPath> assetPaths,std::vector<std::string> * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-777900"></a>

## SdfAttributeSpec::SDF_DECLARE_SPEC

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 43 · prototype

```
SdfAttributeSpec::SDF_DECLARE_SPEC(SdfAttributeSpec,SdfPropertySpec)
```

[Одноимённые определения макроса](macros.md#macro-1770)

<a id="sym-777901"></a>

## SdfAttributeSpec::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 59 · prototype

```
SDF_API SdfAttributeSpecHandle SdfAttributeSpec::New(const SdfPrimSpecHandle & owner,const std::string & name,const SdfValueTypeName & typeName,SdfVariability variability=SdfVariabilityVarying,bool custom=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-777902"></a>

## SdfAttributeSpec::GetConnectionPathList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 74 · prototype

```
SDF_API SdfConnectionsProxy SdfAttributeSpec::GetConnectionPathList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777903"></a>

## SdfAttributeSpec::HasConnectionPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 78 · prototype

```
SDF_API bool SdfAttributeSpec::HasConnectionPaths() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777904"></a>

## SdfAttributeSpec::ClearConnectionPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 82 · prototype

```
SDF_API void SdfAttributeSpec::ClearConnectionPaths()
```

Реализация для этой записи пока не установлена.

<a id="sym-777905"></a>

## SdfAttributeSpec::GetAllowedTokens

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 94 · prototype

```
SDF_API VtTokenArray SdfAttributeSpec::GetAllowedTokens() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777906"></a>

## SdfAttributeSpec::SetAllowedTokens

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 98 · prototype

```
SDF_API void SdfAttributeSpec::SetAllowedTokens(const VtTokenArray & allowedTokens)
```

Реализация для этой записи пока не установлена.

<a id="sym-777907"></a>

## SdfAttributeSpec::HasAllowedTokens

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 102 · prototype

```
SDF_API bool SdfAttributeSpec::HasAllowedTokens() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777908"></a>

## SdfAttributeSpec::ClearAllowedTokens

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 106 · prototype

```
SDF_API void SdfAttributeSpec::ClearAllowedTokens()
```

Реализация для этой записи пока не установлена.

<a id="sym-777909"></a>

## SdfAttributeSpec::GetLimits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 110 · prototype

```
SDF_API VtDictionary SdfAttributeSpec::GetLimits() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777910"></a>

## SdfAttributeSpec::SetLimits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 114 · prototype

```
SDF_API void SdfAttributeSpec::SetLimits(const VtDictionary & limits)
```

Реализация для этой записи пока не установлена.

<a id="sym-777911"></a>

## SdfAttributeSpec::HasLimits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 118 · prototype

```
SDF_API bool SdfAttributeSpec::HasLimits() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777912"></a>

## SdfAttributeSpec::ClearLimits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 122 · prototype

```
SDF_API void SdfAttributeSpec::ClearLimits()
```

Реализация для этой записи пока не установлена.

<a id="sym-777913"></a>

## SdfAttributeSpec::GetDisplayUnit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 126 · prototype

```
SDF_API TfEnum SdfAttributeSpec::GetDisplayUnit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777914"></a>

## SdfAttributeSpec::SetDisplayUnit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 130 · prototype

```
SDF_API void SdfAttributeSpec::SetDisplayUnit(const TfEnum & displayUnit)
```

Реализация для этой записи пока не установлена.

<a id="sym-777915"></a>

## SdfAttributeSpec::HasDisplayUnit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 134 · prototype

```
SDF_API bool SdfAttributeSpec::HasDisplayUnit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777916"></a>

## SdfAttributeSpec::ClearDisplayUnit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 138 · prototype

```
SDF_API void SdfAttributeSpec::ClearDisplayUnit()
```

Реализация для этой записи пока не установлена.

<a id="sym-777917"></a>

## SdfAttributeSpec::GetColorSpace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 144 · prototype

```
SDF_API TfToken SdfAttributeSpec::GetColorSpace() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777918"></a>

## SdfAttributeSpec::SetColorSpace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 149 · prototype

```
SDF_API void SdfAttributeSpec::SetColorSpace(const TfToken & colorSpace)
```

Реализация для этой записи пока не установлена.

<a id="sym-777919"></a>

## SdfAttributeSpec::HasColorSpace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 153 · prototype

```
SDF_API bool SdfAttributeSpec::HasColorSpace() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777920"></a>

## SdfAttributeSpec::ClearColorSpace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 157 · prototype

```
SDF_API void SdfAttributeSpec::ClearColorSpace()
```

Реализация для этой записи пока не установлена.

<a id="sym-777921"></a>

## SdfAttributeSpec::GetArraySizeConstraint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 172 · prototype

```
SDF_API int64_t SdfAttributeSpec::GetArraySizeConstraint() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777922"></a>

## SdfAttributeSpec::SetArraySizeConstraint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 178 · prototype

```
SDF_API void SdfAttributeSpec::SetArraySizeConstraint(int64_t constraint)
```

Реализация для этой записи пока не установлена.

<a id="sym-777923"></a>

## SdfAttributeSpec::HasArraySizeConstraint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 183 · prototype

```
SDF_API bool SdfAttributeSpec::HasArraySizeConstraint() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777924"></a>

## SdfAttributeSpec::ClearArraySizeConstraint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 187 · prototype

```
SDF_API void SdfAttributeSpec::ClearArraySizeConstraint()
```

Реализация для этой записи пока не установлена.

<a id="sym-777925"></a>

## SdfAttributeSpec::GetRoleName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 197 · prototype

```
SDF_API TfToken SdfAttributeSpec::GetRoleName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777926"></a>

## SdfAttributeSpec::HasSpline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 205 · prototype

```
SDF_API bool SdfAttributeSpec::HasSpline() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777927"></a>

## SdfAttributeSpec::GetSpline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 210 · prototype

```
SDF_API TsSpline SdfAttributeSpec::GetSpline() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777928"></a>

## SdfAttributeSpec::SetSpline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 214 · prototype

```
SDF_API void SdfAttributeSpec::SetSpline(const TsSpline & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-777929"></a>

## SdfAttributeSpec::ClearSpline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 218 · prototype

```
SDF_API void SdfAttributeSpec::ClearSpline()
```

Реализация для этой записи пока не установлена.

<a id="sym-777930"></a>

## SdfAttributeSpec::GetTimeSampleMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 226 · prototype

```
SDF_API SdfTimeSampleMap SdfAttributeSpec::GetTimeSampleMap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777931"></a>

## SdfAttributeSpec::ListTimeSamples

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 229 · prototype

```
SDF_API std::set<double> SdfAttributeSpec::ListTimeSamples() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777932"></a>

## SdfAttributeSpec::GetNumTimeSamples

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 232 · prototype

```
SDF_API size_t SdfAttributeSpec::GetNumTimeSamples() const
```

Реализация для этой записи пока не установлена.

<a id="sym-777933"></a>

## SdfAttributeSpec::GetBracketingTimeSamples

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 235 · prototype

```
SDF_API bool SdfAttributeSpec::GetBracketingTimeSamples(double time,double * tLower,double * tUpper) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777934"></a>

## SdfAttributeSpec::QueryTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 239 · prototype

```
SDF_API bool SdfAttributeSpec::QueryTimeSample(double time,VtValue * value=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777935"></a>

## SdfAttributeSpec::QueryTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 241 · prototype

```
SDF_API bool SdfAttributeSpec::QueryTimeSample(double time,SdfAbstractDataValue * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777936"></a>

## SdfAttributeSpec::QueryTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 244 · function

```
bool SdfAttributeSpec::QueryTimeSample(double time,T * data) const
```

AST · строки 244–259

```
246 Если (!data)
247   Возвращает QueryTimeSample(time)
250 Объявляет — SdfAbstractDataTypedValue<T> outValue(data);
251 Объявляет — const bool hasValue = QueryTimeSample( time, static_cast<SdfAbstractDataValue *>(&outValue));
254 Если (std::is_same<T, SdfValueBlock>::value)
255   Возвращает hasValue && outValue.isValueBlock
258 Возвращает hasValue && (!outValue.isValueBlock)
```

<a id="sym-777937"></a>

## SdfAttributeSpec::SetTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 262 · prototype

```
SDF_API void SdfAttributeSpec::SetTimeSample(double time,const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-777938"></a>

## SdfAttributeSpec::SetTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 264 · prototype

```
SDF_API void SdfAttributeSpec::SetTimeSample(double time,const SdfAbstractDataConstValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-777939"></a>

## SdfAttributeSpec::SetTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 267 · function

```
void SdfAttributeSpec::SetTimeSample(double time,const T & value)
```

AST · строки 267–272

```
269 Объявляет — const SdfAbstractDataConstTypedValue<T> inValue(&value);
270 Объявляет — const SdfAbstractDataConstValue& untypedInValue = inValue;
271 Возвращает SetTimeSample(time, untypedInValue)
```

<a id="sym-777940"></a>

## SdfAttributeSpec::EraseTimeSample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 275 · prototype

```
SDF_API void SdfAttributeSpec::EraseTimeSample(double time)
```

Реализация для этой записи пока не установлена.

<a id="sym-777941"></a>

## SdfCreatePrimAttributeInLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 293 · prototype

```
SDF_API SdfAttributeSpecHandle SdfCreatePrimAttributeInLayer(const SdfLayerHandle & layer,const SdfPath & attrPath,const SdfValueTypeName & typeName,SdfVariability variability=SdfVariabilityVarying,bool isCustom=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-777942"></a>

## SdfJustCreatePrimAttributeInLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/attributeSpec.h, строка 315 · prototype

```
SDF_API bool SdfJustCreatePrimAttributeInLayer(const SdfLayerHandle & layer,const SdfPath & attrPath,const SdfValueTypeName & typeName,SdfVariability variability=SdfVariabilityVarying,bool isCustom=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-777943"></a>

## SdfBooleanExpression::SdfBooleanExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/booleanExpression.h, строка 32 · prototype

```
SdfBooleanExpression::SdfBooleanExpression()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-777944"></a>

## SdfBooleanExpression::SdfBooleanExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/booleanExpression.h, строка 37 · prototype

```
SDF_API SdfBooleanExpression::SdfBooleanExpression(std::string const & text)
```

Комментарий исходника

```
Constructs an expression by parsing a string representation. If an error
occurs while parsing the string, the result will be an empty expression.
See also GetParseError().
```

<a id="sym-777945"></a>

## SdfBooleanExpression::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/booleanExpression.h, строка 41 · prototype

```
SDF_API bool SdfBooleanExpression::IsEmpty() const
```

Комментарий исходника

```
An expression is empty if it was default constructed or if there
was a problem parsing its string representation.
```

<a id="sym-777946"></a>

## SdfBooleanExpression::GetText

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/booleanExpression.h, строка 47 · prototype

```
SDF_API std::string SdfBooleanExpression::GetText() const
```

Комментарий исходника

```
Provides a string representation that can be parsed by
SdfBooleanExpression(std::string const&).
If the expression was constructed from a string, the existing formatting
will be preserved.
```

<a id="sym-777947"></a>

## SdfBooleanExpression::GetParseError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/booleanExpression.h, строка 51 · prototype

```
SDF_API std::string const & SdfBooleanExpression::GetParseError() const
```

Комментарий исходника

```
Return parsing errors as a string if this expression was constructed
from a string and parse errors were encountered.
```

<a id="sym-777948"></a>

## SdfBooleanExpression::GetVariableNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/booleanExpression.h, строка 54 · prototype

```
SDF_API std::set<TfToken> SdfBooleanExpression::GetVariableNames() const
```

Комментарий исходника

```
Provides the collection of variable names referenced by the expression.
```

<a id="sym-777949"></a>

## SdfBooleanExpression::MakeVariable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/booleanExpression.h, строка 60 · prototype

```
SDF_API SdfBooleanExpression SdfBooleanExpression::MakeVariable(TfToken const & variableName)
```

Реализация для этой записи пока не установлена.

<a id="sym-777950"></a>

## SdfBooleanExpression::MakeConstant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/booleanExpression.h, строка 66 · prototype

```
SDF_API SdfBooleanExpression SdfBooleanExpression::MakeConstant(VtValue const & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-777951"></a>

## SdfBooleanExpression::MakeBinaryOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/booleanExpression.h, строка 107 · prototype

```
SDF_API SdfBooleanExpression SdfBooleanExpression::MakeBinaryOp(SdfBooleanExpression lhs,BinaryOperator op,SdfBooleanExpression rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-777952"></a>

## SdfBooleanExpression::MakeUnaryOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/booleanExpression.h, строка 129 · prototype

```
SDF_API SdfBooleanExpression SdfBooleanExpression::MakeUnaryOp(SdfBooleanExpression expression,UnaryOperator op)
```

Реализация для этой записи пока не установлена.

<a id="sym-777953"></a>

## SdfBooleanExpression::Visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/booleanExpression.h, строка 172 · prototype

```
SDF_API void SdfBooleanExpression::Visit(VariableVisitor variable,ConstantVisitor constant,BinaryVisitor binary,UnaryVisitor unary) const
```

Комментарий исходника

```
Invokes one of the given callbacks based on the type of the expression.
```

<a id="sym-777954"></a>

## SdfBooleanExpression::Evaluate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/booleanExpression.h, строка 183 · prototype

```
SDF_API bool SdfBooleanExpression::Evaluate(VariableCallback const & variableCallback) const
```

Комментарий исходника

```
Evaluates the expression. If the expression contains any variables,
\p variableCallback will be invoked to determine their current values.
```

<a id="sym-777955"></a>

## SdfBooleanExpression::RenameVariables

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/booleanExpression.h, строка 192 · prototype

```
SDF_API SdfBooleanExpression SdfBooleanExpression::RenameVariables(NameTransform const & transform) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777956"></a>

## SdfBooleanExpression::Validate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/booleanExpression.h, строка 199 · prototype

```
SDF_API bool SdfBooleanExpression::Validate(std::string const & expression,std::string * errorMessage=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-777957"></a>

## SdfBooleanExpression::TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/booleanExpression.h, строка 204 · prototype

```
SdfBooleanExpression::TF_DECLARE_REF_PTRS(_Node)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-777958"></a>

## SdfBooleanExpression::SdfBooleanExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/booleanExpression.h, строка 207 · prototype

```
SdfBooleanExpression::SdfBooleanExpression(_NodeRefPtr const & node)
```

Вхождение вызова · строки 207–207

```
207 В теле другой функции вызывается SdfBooleanExpression(_NodeRefPtr const& node). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-777959"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/booleanExpression.h, строка 218 · prototype

```
SDF_API std::ostream & operator <<(std::ostream & os,SdfBooleanExpression::BinaryOperator const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-777960"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/booleanExpression.h, строка 221 · prototype

```
SDF_API std::ostream & operator <<(std::ostream & os,SdfBooleanExpression::UnaryOperator const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-777961"></a>

## SdfChangeBlock::SdfChangeBlock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeBlock.h, строка 59 · prototype

```
SDF_API SdfChangeBlock::SdfChangeBlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-777962"></a>

## SdfChangeBlock::~SdfChangeBlock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeBlock.h, строка 60 · function

```
SdfChangeBlock::~SdfChangeBlock()
```

AST · строки 60–64

```
61 Если (_key)
62   Вызывает _CloseChangeBlock(_key)
```

<a id="sym-777963"></a>

## SdfChangeBlock::_CloseChangeBlock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeBlock.h, строка 67 · prototype

```
SDF_API void SdfChangeBlock::_CloseChangeBlock(void const * key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777964"></a>

## SdfChangeList::SdfChangeList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 39 · prototype

```
SdfChangeList::SdfChangeList()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-777965"></a>

## SdfChangeList::SdfChangeList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 40 · prototype

```
SDF_API SdfChangeList::SdfChangeList(SdfChangeList const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-777966"></a>

## SdfChangeList::SdfChangeList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 41 · prototype

```
SdfChangeList::SdfChangeList(SdfChangeList &&)
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-777967"></a>

## SdfChangeList::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 42 · prototype

```
SDF_API SdfChangeList & SdfChangeList::operator =(SdfChangeList const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-777968"></a>

## SdfChangeList::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 43 · prototype

```
SdfChangeList & SdfChangeList::operator =(SdfChangeList &&)
```

Явное объявление · строки 43–43

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-777969"></a>

## SdfChangeList::DidReplaceLayerContent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 51 · prototype

```
SDF_API void SdfChangeList::DidReplaceLayerContent()
```

Реализация для этой записи пока не установлена.

<a id="sym-777970"></a>

## SdfChangeList::DidReloadLayerContent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 52 · prototype

```
SDF_API void SdfChangeList::DidReloadLayerContent()
```

Реализация для этой записи пока не установлена.

<a id="sym-777971"></a>

## SdfChangeList::DidChangeLayerResolvedPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 53 · prototype

```
SDF_API void SdfChangeList::DidChangeLayerResolvedPath()
```

Реализация для этой записи пока не установлена.

<a id="sym-777972"></a>

## SdfChangeList::DidChangeLayerIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 54 · prototype

```
SDF_API void SdfChangeList::DidChangeLayerIdentifier(const std::string & oldIdentifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-777973"></a>

## SdfChangeList::DidChangeSublayerPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 55 · prototype

```
SDF_API void SdfChangeList::DidChangeSublayerPaths(const std::string & subLayerPath,SubLayerChangeType changeType)
```

Реализация для этой записи пока не установлена.

<a id="sym-777974"></a>

## SdfChangeList::DidAddPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 58 · prototype

```
SDF_API void SdfChangeList::DidAddPrim(const SdfPath & primPath,bool inert)
```

Реализация для этой записи пока не установлена.

<a id="sym-777975"></a>

## SdfChangeList::DidRemovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 59 · prototype

```
SDF_API void SdfChangeList::DidRemovePrim(const SdfPath & primPath,bool inert)
```

Реализация для этой записи пока не установлена.

<a id="sym-777976"></a>

## SdfChangeList::DidMovePrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 60 · prototype

```
SDF_API void SdfChangeList::DidMovePrim(const SdfPath & oldPath,const SdfPath & newPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-777977"></a>

## SdfChangeList::DidReorderPrims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 61 · prototype

```
SDF_API void SdfChangeList::DidReorderPrims(const SdfPath & parentPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-777978"></a>

## SdfChangeList::DidChangePrimName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 62 · prototype

```
SDF_API void SdfChangeList::DidChangePrimName(const SdfPath & oldPath,const SdfPath & newPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-777979"></a>

## SdfChangeList::DidChangePrimVariantSets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 63 · prototype

```
SDF_API void SdfChangeList::DidChangePrimVariantSets(const SdfPath & primPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-777980"></a>

## SdfChangeList::DidChangePrimInheritPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 64 · prototype

```
SDF_API void SdfChangeList::DidChangePrimInheritPaths(const SdfPath & primPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-777981"></a>

## SdfChangeList::DidChangePrimReferences

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 65 · prototype

```
SDF_API void SdfChangeList::DidChangePrimReferences(const SdfPath & primPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-777982"></a>

## SdfChangeList::DidChangePrimSpecializes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 66 · prototype

```
SDF_API void SdfChangeList::DidChangePrimSpecializes(const SdfPath & primPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-777983"></a>

## SdfChangeList::DidAddProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 68 · prototype

```
SDF_API void SdfChangeList::DidAddProperty(const SdfPath & propPath,bool hasOnlyRequiredFields)
```

Реализация для этой записи пока не установлена.

<a id="sym-777984"></a>

## SdfChangeList::DidRemoveProperty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 69 · prototype

```
SDF_API void SdfChangeList::DidRemoveProperty(const SdfPath & propPath,bool hasOnlyRequiredFields)
```

Реализация для этой записи пока не установлена.

<a id="sym-777985"></a>

## SdfChangeList::DidReorderProperties

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 70 · prototype

```
SDF_API void SdfChangeList::DidReorderProperties(const SdfPath & propPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-777986"></a>

## SdfChangeList::DidChangePropertyName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 71 · prototype

```
SDF_API void SdfChangeList::DidChangePropertyName(const SdfPath & oldPath,const SdfPath & newPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-777987"></a>

## SdfChangeList::DidChangeAttributeTimeSamples

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 73 · prototype

```
SDF_API void SdfChangeList::DidChangeAttributeTimeSamples(const SdfPath & attrPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-777988"></a>

## SdfChangeList::DidChangeAttributeConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 74 · prototype

```
SDF_API void SdfChangeList::DidChangeAttributeConnection(const SdfPath & attrPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-777989"></a>

## SdfChangeList::DidChangeRelationshipTargets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 75 · prototype

```
SDF_API void SdfChangeList::DidChangeRelationshipTargets(const SdfPath & relPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-777990"></a>

## SdfChangeList::DidAddTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 76 · prototype

```
SDF_API void SdfChangeList::DidAddTarget(const SdfPath & targetPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-777991"></a>

## SdfChangeList::DidRemoveTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 77 · prototype

```
SDF_API void SdfChangeList::DidRemoveTarget(const SdfPath & targetPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-777992"></a>

## SdfChangeList::DidChangeInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 79 · prototype

```
SDF_API void SdfChangeList::DidChangeInfo(const SdfPath & path,const TfToken & key,VtValue && oldValue,const VtValue & newValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-777993"></a>

## SdfChangeList::Entry::FindInfoChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 111 · function

```
InfoChangeVec::const_iterator SdfChangeList::Entry::FindInfoChange(TfToken const & key) const
```

AST · строки 111–120

```
112 Объявляет — InfoChangeVec::const_iterator iter = infoChanged.begin();
113 Цикл — for (InfoChangeVec::const_iterator end = infoChanged.end(); iter != end; ++iter)
115   Если (iter->first == key)
116     Выходит из ближайшего цикла или switch — break;
119 Возвращает iter
```

<a id="sym-777994"></a>

## SdfChangeList::Entry::HasInfoChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 124 · function

```
bool SdfChangeList::Entry::HasInfoChange(TfToken const & key) const
```

AST · строки 124–126

```
125 Возвращает FindInfoChange(key) != infoChanged.end()
```

<a id="sym-777995"></a>

## SdfChangeList::Entry::_Flags::_Flags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 139 · function

```
SdfChangeList::Entry::_Flags::_Flags()
```

AST · строки 139–141

```
140 Вызывает memset(this, 0, sizeof(*this))
```

<a id="sym-777996"></a>

## SdfChangeList::GetEntryList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 191 · function

```
const EntryList & SdfChangeList::GetEntryList() const
```

Границы Ctags · строки 191–191

```
191 Возвращает _entries
```

<a id="sym-777997"></a>

## SdfChangeList::GetEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 195 · prototype

```
SDF_API Entry const & SdfChangeList::GetEntry(const SdfPath &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777998"></a>

## SdfChangeList::FindEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 200 · prototype

```
SDF_API const_iterator SdfChangeList::FindEntry(SdfPath const &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-777999"></a>

## SdfChangeList::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 202 · function

```
const_iterator SdfChangeList::begin() const
```

Возвращает результат _entries.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–204

```
203 Возвращает _entries.begin()
```

<a id="sym-778000"></a>

## SdfChangeList::cbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/changeList.h, строка 206 · function

```
const_iterator SdfChangeList::cbegin() const
```

Возвращает результат _entries.cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–208

```
207 Возвращает _entries.cbegin()
```

