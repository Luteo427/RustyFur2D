# Записи 1873001–1874000

[По модулям](README.md) · [Предыдущий том](symbols-1873.md) · [Следующий том](symbols-1875.md)

<a id="sym-1873001"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::traceExteriorBoundaries

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3049 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::traceExteriorBoundaries(FloatTreeT & tree)
```

AST · строки 3049–3140

```
3051 Операция — using ConnectivityTable = mesh_to_volume_internal::LeafNodeConnectivityTable<FloatTreeT>;
3056 Объявляет — ConnectivityTable nodeConnectivity(tree);
3058 Объявляет — std::vector<size_t> zStartNodes, yStartNodes, xStartNodes;
3063 Цикл — for (size_t n = 0; n < nodeConnectivity.size(); ++n)
3064   Если (ConnectivityTable::INVALID_OFFSET == nodeConnectivity.offsetsPrevX()[n])
3065     Вызывает xStartNodes.push_back(n)
3068   Если (ConnectivityTable::INVALID_OFFSET == nodeConnectivity.offsetsPrevY()[n])
3069     Вызывает yStartNodes.push_back(n)
3072   Если (ConnectivityTable::INVALID_OFFSET == nodeConnectivity.offsetsPrevZ()[n])
3073     Вызывает zStartNodes.push_back(n)
3077 Операция — using SweepingOp = mesh_to_volume_internal::SweepExteriorSign<FloatTreeT>;
3082 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, zStartNodes.size()), SweepingOp(SweepingOp::Z_AXIS, zStartNodes, nodeConnectivity))
3085 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, yStartNodes.size()), SweepingOp(SweepingOp::Y_AXIS, yStartNodes, nodeConnectivity))
3088 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, xStartNodes.size()), SweepingOp(SweepingOp::X_AXIS, xStartNodes, nodeConnectivity))
3091 Объявляет — const size_t numLeafNodes = nodeConnectivity.size();
3092 Объявляет — const size_t numVoxels = numLeafNodes * FloatTreeT::LeafNodeType::SIZE;
3094 Объявляет — std::unique_ptr<bool[]> changedNodeMaskA{new bool[numLeafNodes]};
3095 Объявляет — std::unique_ptr<bool[]> changedNodeMaskB{new bool[numLeafNodes]};
3096 Объявляет — std::unique_ptr<bool[]> changedVoxelMask{new bool[numVoxels]};
3098 Вызывает mesh_to_volume_internal::fillArray(changedNodeMaskA.get(), true, numLeafNodes)
3099 Вызывает mesh_to_volume_internal::fillArray(changedNodeMaskB.get(), false, numLeafNodes)
3100 Вызывает mesh_to_volume_internal::fillArray(changedVoxelMask.get(), false, numVoxels)
3102 Объявляет — const tbb::blocked_range<size_t> nodeRange(0, numLeafNodes);
3104 Объявляет — bool nodesUpdated = false;
3105 Тело цикла — do
3109   Вызывает tbb::parallel_for(nodeRange, mesh_to_volume_internal::SeedFillExteriorSign<FloatTreeT>( nodeConnectivity.nodes(), changedNodeMaskA.get()))
3118   Вызывает tbb::parallel_for(nodeRange, mesh_to_volume_internal::SeedPoints<FloatTreeT>( nodeConnectivity, changedNodeMaskA.get(), changedNodeMaskB.get(), changedVoxelMask.get()))
3124   Вызывает changedNodeMaskA.swap(changedNodeMaskB)
3126   Записывает в nodesUpdated значение false
3127   Цикл — for (size_t n = 0; n < numLeafNodes; ++n)
3128     Обновляет nodesUpdated операцией |= с changedNodeMaskA[n]
3129     Если (nodesUpdated)
3129       Выходит из ближайшего цикла или switch — break;
3134   Если (nodesUpdated)
3135     Вызывает tbb::parallel_for(nodeRange, mesh_to_volume_internal::SyncVoxelMask<FloatTreeT>( nodeConnectivity.nodes(), changedNodeMaskA.get(), changedVoxelMask.get()))
3105 Условие продолжения — (nodesUpdated)
```

<a id="sym-1873002"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::floodFillLeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3147 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::floodFillLeafNode(tree::LeafNode<T,Log2Dim> & leafNode,const InteriorTest & interiorTest)
```

AST · строки 3147–3229

```
3161 Операция — enum VoxelState { NOT_VISITED = 0, POSITIVE = 1, NEGATIVE = 2, NOT_ASSIGNED = 3 }
3168 Объявляет — const auto DIM = leafNode.DIM;
3169 Объявляет — const auto SIZE = leafNode.SIZE;
3171 Объявляет — std::vector<VoxelState> voxelState(SIZE, NOT_VISITED);
3173 Объявляет — std::vector<std::pair<Index, VoxelState>> offsetStack;
3174 Вызывает offsetStack.reserve(SIZE)
3176 Цикл — for (Index offset=0; offset<SIZE; offset++)
3177   Объявляет — const auto value = leafNode.getValue(offset);
3181   Если (std::abs(value) <= 0.75)
3182     Записывает в voxelState[offset] значение NOT_ASSIGNED
3183   Иначе
3183     Если (voxelState[offset] == NOT_VISITED)
3185       Объявляет — auto coord = leafNode.offsetToGlobalCoord(offset);
3187       Если (interiorTest(coord))
3190         Вызывает offsetStack.push_back({offset, POSITIVE})
3191         Записывает в voxelState[offset] значение POSITIVE
3192       Иначе
3193         Вызывает offsetStack.push_back({offset, NEGATIVE})
3194         Записывает в voxelState[offset] значение NEGATIVE
3197       Цикл с условием — while(!offsetStack.empty())
3199         Объявляет — auto [off, state] = offsetStack[offsetStack.size()-1];
3200         Вызывает offsetStack.pop_back()
3202         Если (state == NEGATIVE)
3203           Вызывает leafNode.setValueOnly(off, -leafNode.getValue(off))
3209         Цикл — for (int dim=2; dim>=0; dim--)
3210           Цикл — for (int i = -1; i <=1; ++(++i))
3211             Объявляет — int dimIdx = (off >> dim * Log2Dim) % DIM;
3212             Объявляет — auto neighOff = off + (1 << dim * Log2Dim) * i;
3213             Если ((0 < dimIdx) && (dimIdx < (int)DIM - 1) && (voxelState[neighOff] == NOT_VISITED))
3217               Если (std::abs(leafNode.getValue(neighOff)) <= 0.75)
3218                 Записывает в voxelState[neighOff] значение NOT_ASSIGNED
3219               Иначе
3220                 Вызывает offsetStack.push_back({neighOff, state})
3221                 Записывает в voxelState[neighOff] значение state
```

<a id="sym-1873003"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::evaluateInteriorTest

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3253 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::evaluateInteriorTest(FloatTreeT & tree,InteriorTest interiorTest,InteriorTestStrategy interiorTestStrategy)
```

AST · строки 3253–3311

```
3255 Операция — static_assert(std::is_invocable_r<bool, InteriorTest, Coord>::value, "InteriorTest has to be a function `Coord -> bool`!");
3257 Операция — static_assert(std::is_copy_constructible_v<InteriorTest>, "InteriorTest has to be copyable!");
3260 Операция — using LeafT = typename FloatTreeT::LeafNodeType;
3262 Если (interiorTestStrategy == EVAL_EVERY_VOXEL)
3264   Объявляет — auto op = [interiorTest](auto& node) { using Node = std::decay_t<decltype(node)>; if constexpr (std::is_same_v<Node, LeafT>) { for (auto iter = node.beginValueAll(); iter; ++iter) { if (!interiorTest(iter.getCoord())) { iter.setValue(-*iter); } } } else { for (auto iter = node.beginChildOff(); iter; ++iter) { if (!interiorTest(iter.getCoord())) { iter.setValue(-*iter); } } } };
3284   Объявляет — openvdb::tree::NodeManager nodes(tree);
3285   Вызывает nodes.foreachBottomUp(op)
3288 Если (interiorTestStrategy == EVAL_EVERY_TILE)
3290   Объявляет — auto op = [interiorTest](auto& node) { using Node = std::decay_t<decltype(node)>; if constexpr (std::is_same_v<Node, LeafT>) { // // leaf node LeafT& leaf = static_cast<LeafT&>(node); floodFillLeafNode(leaf, interiorTest); } else { for (auto iter = node.beginChildOff(); iter; ++iter) { if (!interiorTest(iter.getCoord())) { iter.setValue(-*iter); } } } };
3308   Объявляет — openvdb::tree::NodeManager nodes(tree);
3309   Вызывает nodes.foreachBottomUp(op)
```

<a id="sym-1873004"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::evaluateInteriorTest::__anon94f340700402

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3264 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::evaluateInteriorTest::__anon94f340700402(auto& node)
```

Лямбда AST · строки 3264–3282

```
3264 Захват лямбды — [interiorTest]
3265 Операция — using Node = std::decay_t<decltype(node)>;
3267 Если (std::is_same_v<Node, LeafT>)
3269   Цикл — for (auto iter = node.beginValueAll(); iter; ++iter)
3270     Если (!interiorTest(iter.getCoord()))
3271       Вызывает iter.setValue(-*iter)
3275 Иначе
3276   Цикл — for (auto iter = node.beginChildOff(); iter; ++iter)
3277     Если (!interiorTest(iter.getCoord()))
3278       Вызывает iter.setValue(-*iter)
```

<a id="sym-1873005"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::evaluateInteriorTest::__anon94f340700502

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3290 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::evaluateInteriorTest::__anon94f340700502(auto& node)
```

Лямбда AST · строки 3290–3306

```
3290 Захват лямбды — [interiorTest]
3291 Операция — using Node = std::decay_t<decltype(node)>;
3293 Если (std::is_same_v<Node, LeafT>)
3295   Объявляет — LeafT& leaf = static_cast<LeafT&>(node);
3297   Вызывает floodFillLeafNode(leaf, interiorTest)
3299 Иначе
3300   Цикл — for (auto iter = node.beginChildOff(); iter; ++iter)
3301     Если (!interiorTest(iter.getCoord()))
3302       Вызывает iter.setValue(-*iter)
```

<a id="sym-1873006"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meshToVolume

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3318 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meshToVolume(Interrupter & interrupter,const MeshDataAdapter & mesh,const math::Transform & transform,float exteriorBandWidth,float interiorBandWidth,int flags,typename GridType::template ValueConverter<Int32>::Type * polygonIndexGrid,InteriorTest interiorTest,InteriorTestStrategy interiorTestStrat)
```

AST · строки 3318–3633

```
3329 Операция — using GridTypePtr = typename GridType::Ptr;
3330 Операция — using TreeType = typename GridType::TreeType;
3331 Операция — using LeafNodeType = typename TreeType::LeafNodeType;
3332 Операция — using ValueType = typename GridType::ValueType;
3334 Операция — using Int32GridType = typename GridType::template ValueConverter<Int32>::Type;
3335 Операция — using Int32TreeType = typename Int32GridType::TreeType;
3337 Операция — using BoolTreeType = typename TreeType::template ValueConverter<bool>::Type;
3343 Объявляет — GridTypePtr distGrid(new GridType(std::numeric_limits<ValueType>::max()));
3344 Вызывает distGrid->setTransform(transform.copy())
3346 Объявляет — ValueType exteriorWidth = ValueType(exteriorBandWidth);
3347 Объявляет — ValueType interiorWidth = ValueType(interiorBandWidth);
3351 Если (!std::isfinite(exteriorWidth) || std::isnan(interiorWidth))
3352   Объявляет — std::stringstream msg;
3353   Операция — msg << "Illegal narrow band width: exterior = " << exteriorWidth << ", interior = " << interiorWidth
3355   Вызывает OPENVDB_LOG_DEBUG(msg.str())
3356   Возвращает distGrid
3359 Объявляет — const ValueType voxelSize = ValueType(transform.voxelSize()[0]);
3361 Если (!std::isfinite(voxelSize) || math::isZero(voxelSize))
3362   Объявляет — std::stringstream msg;
3363   Операция — msg << "Illegal transform, voxel size = " << voxelSize
3364   Вызывает OPENVDB_LOG_DEBUG(msg.str())
3365   Возвращает distGrid
3369 Обновляет exteriorWidth операцией *= с voxelSize
3372 Если (interiorWidth < std::numeric_limits<ValueType>::max())
3373   Обновляет interiorWidth операцией *= с voxelSize
3376 Объявляет — const bool computeSignedDistanceField = (flags & UNSIGNED_DISTANCE_FIELD) == 0;
3377 Объявляет — const bool removeIntersectingVoxels = (flags & DISABLE_INTERSECTING_VOXEL_REMOVAL) == 0;
3378 Объявляет — const bool renormalizeValues = (flags & DISABLE_RENORMALIZATION) == 0;
3379 Объявляет — const bool trimNarrowBand = (flags & DISABLE_NARROW_BAND_TRIMMING) == 0;
3381 Объявляет — Int32GridType* indexGrid = nullptr;
3383 Объявляет — typename Int32GridType::Ptr temporaryIndexGrid;
3385 Если (polygonIndexGrid)
3386   Записывает в indexGrid значение polygonIndexGrid
3387 Иначе
3388   Вызывает temporaryIndexGrid.reset(new Int32GridType(Int32(util::INVALID_IDX)))
3389   Записывает в indexGrid значение temporaryIndexGrid.get()
3392 Вызывает indexGrid->newTree()
3393 Вызывает indexGrid->setTransform(transform.copy())
3395 Если (computeSignedDistanceField)
3396   Вызывает distGrid->setGridClass(GRID_LEVEL_SET)
3397 Иначе
3398   Вызывает distGrid->setGridClass(GRID_UNKNOWN)
3399   Записывает в interiorWidth значение ValueType(0.0)
3402 Объявляет — TreeType& distTree = distGrid->tree();
3403 Объявляет — Int32TreeType& indexTree = indexGrid->tree();
3411 Операция — using VoxelizationDataType = mesh_to_volume_internal::VoxelizationData<TreeType>;
3412 Операция — using DataTable = tbb::enumerable_thread_specific<typename VoxelizationDataType::Ptr>;
3414 Объявляет — DataTable data;
3415 Операция — using Voxelizer = mesh_to_volume_internal::VoxelizePolygons<TreeType, MeshDataAdapter, Interrupter>;
3418 Объявляет — const tbb::blocked_range<size_t> polygonRange(0, mesh.polygonCount());
3420 Вызывает tbb::parallel_for(polygonRange, Voxelizer(data, mesh, &interrupter))
3422 Цикл — for (typename DataTable::iterator i = data.begin(); i != data.end(); ++i)
3423   Объявляет — VoxelizationDataType& dataItem = **i;
3424   Вызывает mesh_to_volume_internal::combineData( distTree, indexTree, dataItem.distTree, dataItem.indexTree)
3431 Если (interrupter.wasInterrupted(30))
3431   Возвращает distGrid
3438 Если (computeSignedDistanceField)
3441   Если (std::is_same_v<InteriorTest, std::nullptr_t>)
3443     Операция — (void) interiorTest
3444     Вызывает traceExteriorBoundaries(distTree)
3445   Иначе
3446     Вызывает evaluateInteriorTest(distTree, interiorTest, interiorTestStrat)
3450   Объявляет — bool signInitializedForEveryVoxel = /// interior test was provided i.e. not null !std::is_same_v<InteriorTest, std::nullptr_t> && /// interior test was evaluated for every voxel interiorTestStrat == EVAL_EVERY_VOXEL;
3456   Если (!signInitializedForEveryVoxel)
3458     Объявляет — std::vector<LeafNodeType*> nodes;
3459     Вызывает nodes.reserve(distTree.leafCount())
3460     Вызывает distTree.getNodes(nodes)
3462     Объявляет — const tbb::blocked_range<size_t> nodeRange(0, nodes.size());
3464     Операция — using SignOp = mesh_to_volume_internal::ComputeIntersectingVoxelSign<TreeType, MeshDataAdapter>;
3467     Вызывает tbb::parallel_for(nodeRange, SignOp(nodes, distTree, indexTree, mesh))
3469     Если (interrupter.wasInterrupted(45))
3469       Возвращает distGrid
3472     Если (removeIntersectingVoxels)
3474       Вызывает tbb::parallel_for(nodeRange, mesh_to_volume_internal::ValidateIntersectingVoxels<TreeType>(distTree, nodes))
3477       Вызывает tbb::parallel_for(nodeRange, mesh_to_volume_internal::RemoveSelfIntersectingSurface<TreeType>( nodes, distTree, indexTree))
3481       Вызывает tools::pruneInactive(distTree, /*threading=*/true)
3482       Вызывает tools::pruneInactive(indexTree, /*threading=*/true)
3487 Если (interrupter.wasInterrupted(50))
3487   Возвращает distGrid
3489 Если (distTree.activeVoxelCount() == 0)
3490   Вызывает distTree.clear()
3491   Вызывает distTree.root().setBackground(exteriorWidth, /*updateChildNodes=*/false)
3492   Возвращает distGrid
3497 Объявляет — std::vector<LeafNodeType*> nodes;
3498 Вызывает nodes.reserve(distTree.leafCount())
3499 Вызывает distTree.getNodes(nodes)
3501 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, nodes.size()), mesh_to_volume_internal::TransformValues<TreeType>( nodes, voxelSize, !computeSignedDistanceField))
3507 Если (computeSignedDistanceField)
3508   Вызывает distTree.root().setBackground(exteriorWidth, /*updateChildNodes=*/false)
3509   Вызывает tools::signedFloodFillWithValues(distTree, exteriorWidth, -interiorWidth)
3510 Иначе
3511   Вызывает tools::changeBackground(distTree, exteriorWidth)
3514 Если (interrupter.wasInterrupted(54))
3514   Возвращает distGrid
3521 Объявляет — const ValueType minBandWidth = voxelSize * ValueType(2.0);
3523 Если (interiorWidth > minBandWidth || exteriorWidth > minBandWidth)
3526   Объявляет — BoolTreeType maskTree(false);
3529   Объявляет — std::vector<LeafNodeType*> nodes;
3530   Вызывает nodes.reserve(distTree.leafCount())
3531   Вызывает distTree.getNodes(nodes)
3533   Объявляет — mesh_to_volume_internal::ConstructVoxelMask<TreeType> op(maskTree, distTree, nodes);
3534   Вызывает tbb::parallel_reduce(tbb::blocked_range<size_t>(0, nodes.size()), op)
3538   Объявляет — unsigned maxIterations = std::numeric_limits<unsigned>::max();
3540   Объявляет — float progress = 54.0f, step = 0.0f;
3541   Объявляет — double estimated = 2.0 * std::ceil((std::max(interiorWidth, exteriorWidth) - minBandWidth) / voxelSize);
3544   Если (estimated < double(maxIterations))
3545     Записывает в maxIterations значение unsigned(estimated)
3546     Записывает в step значение 40.0f / float(maxIterations)
3549   Объявляет — std::vector<typename BoolTreeType::LeafNodeType*> maskNodes;
3551   Объявляет — unsigned count = 0;
3552   Цикл с условием — while (true)
3554     Если (interrupter.wasInterrupted(int(progress)))
3554       Возвращает distGrid
3556     Объявляет — const size_t maskNodeCount = maskTree.leafCount();
3557     Если (maskNodeCount == 0)
3557       Выходит из ближайшего цикла или switch — break;
3559     Вызывает maskNodes.clear()
3560     Вызывает maskNodes.reserve(maskNodeCount)
3561     Вызывает maskTree.getNodes(maskNodes)
3563     Объявляет — const tbb::blocked_range<size_t> range(0, maskNodes.size());
3565     Вызывает tbb::parallel_for(range, mesh_to_volume_internal::DiffLeafNodeMask<TreeType>(distTree, maskNodes))
3568     Вызывает mesh_to_volume_internal::expandNarrowband(distTree, indexTree, maskTree, maskNodes, mesh, exteriorWidth, interiorWidth, voxelSize)
3571     Если ((++count) >= maxIterations)
3571       Выходит из ближайшего цикла или switch — break;
3572     Обновляет progress операцией += с step
3576 Если (interrupter.wasInterrupted(94))
3576   Возвращает distGrid
3578 Если (!polygonIndexGrid)
3578   Вызывает indexGrid->clear()
3586 Если (computeSignedDistanceField && renormalizeValues)
3588   Объявляет — std::vector<LeafNodeType*> nodes;
3589   Вызывает nodes.reserve(distTree.leafCount())
3590   Вызывает distTree.getNodes(nodes)
3592   Объявляет — std::unique_ptr<ValueType[]> buffer{new ValueType[LeafNodeType::SIZE * nodes.size()]};
3594   Объявляет — const ValueType offset = ValueType(0.8 * voxelSize);
3596   Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, nodes.size()), mesh_to_volume_internal::OffsetValues<TreeType>(nodes, -offset))
3599   Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, nodes.size()), mesh_to_volume_internal::Renormalize<TreeType>( distTree, nodes, buffer.get(), voxelSize))
3603   Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, nodes.size()), mesh_to_volume_internal::MinCombine<TreeType>(nodes, buffer.get()))
3606   Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, nodes.size()), mesh_to_volume_internal::OffsetValues<TreeType>( nodes, offset - mesh_to_volume_internal::Tolerance<ValueType>::epsilon()))
3611 Если (interrupter.wasInterrupted(99))
3611   Возвращает distGrid
3618 Если (trimNarrowBand && std::min(interiorWidth, exteriorWidth) < voxelSize * ValueType(4.0))
3620   Объявляет — std::vector<LeafNodeType*> nodes;
3621   Вызывает nodes.reserve(distTree.leafCount())
3622   Вызывает distTree.getNodes(nodes)
3624   Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, nodes.size()), mesh_to_volume_internal::InactivateValues<TreeType>( nodes, exteriorWidth, computeSignedDistanceField ? interiorWidth : exteriorWidth))
3628   Вызывает tools::pruneLevelSet( distTree, exteriorWidth, computeSignedDistanceField ? -interiorWidth : -exteriorWidth)
3632 Возвращает distGrid
```

<a id="sym-1873007"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meshToVolume

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3638 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meshToVolume(const MeshDataAdapter & mesh,const math::Transform & transform,float exteriorBandWidth,float interiorBandWidth,int flags,typename GridType::template ValueConverter<Int32>::Type * polygonIndexGrid,InteriorTest,InteriorTestStrategy)
```

AST · строки 3638–3651

```
3648 Объявляет — util::NullInterrupter nullInterrupter;
3649 Возвращает meshToVolume<GridType>(nullInterrupter, mesh, transform, exteriorBandWidth, interiorBandWidth, flags, polygonIndexGrid)
```

<a id="sym-1873008"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::doMeshConversion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3664 · function

```
std::enable_if<std::is_floating_point<typename GridType::ValueType>::value,typename GridType::Ptr>::type openvdb::OPENVDB_VERSION_NAME::tools::doMeshConversion(Interrupter & interrupter,const openvdb::math::Transform & xform,const std::vector<Vec3s> & points,const std::vector<Vec3I> & triangles,const std::vector<Vec4I> & quads,float exBandWidth,float inBandWidth,bool unsignedDistanceField=false)
```

AST с фрагментами · строки 3664–3729

```
3674 Если (points.empty())
3675   Возвращает typename GridType::Ptr(new GridType(typename GridType::ValueType(exBandWidth)))
3678 Объявляет — const size_t numPoints = points.size();
3679 Объявляет — std::unique_ptr<Vec3s[]> indexSpacePoints{new Vec3s[numPoints]};
3682 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, numPoints), mesh_to_volume_internal::TransformPoints<Vec3s>( &points[0], indexSpacePoints.get(), xform))
3686 Объявляет — const int conversionFlags = unsignedDistanceField ? UNSIGNED_DISTANCE_FIELD : 0;
3688 Если (quads.empty())
3690   Объявляет — QuadAndTriangleDataAdapter<Vec3s, Vec3I> mesh(indexSpacePoints.get(), numPoints, &triangles[0], triangles.size());
3693   Возвращает meshToVolume<GridType>( interrupter, mesh, xform, exBandWidth, inBandWidth, conversionFlags)
3696 Иначе
3696   Если (triangles.empty())
3698     Объявляет — QuadAndTriangleDataAdapter<Vec3s, Vec4I> mesh(indexSpacePoints.get(), numPoints, &quads[0], quads.size());
3701     Возвращает meshToVolume<GridType>( interrupter, mesh, xform, exBandWidth, inBandWidth, conversionFlags)
3707 Объявляет — const size_t numPrimitives = triangles.size() + quads.size();
3708 Объявляет — std::unique_ptr<Vec4I[]> prims{new Vec4I[numPrimitives]};
3710 Цикл — for (size_t n = 0, N = triangles.size(); n < N; ++n)
3711   Объявляет — const Vec3I& triangle = triangles[n];
3712   Объявляет — Vec4I& prim = prims[n];
3713   Записывает в prim[0] значение triangle[0]
3714   Записывает в prim[1] значение triangle[1]
3715   Записывает в prim[2] значение triangle[2]
3716   Записывает в prim[3] значение util::INVALID_IDX
3719 Объявляет — const size_t offset = triangles.size();
3720 Цикл — for (size_t n = 0, N = quads.size(); n < N; ++n)
3721   Записывает в prims[offset + n] значение quads[n]
3724 Объявляет — QuadAndTriangleDataAdapter<Vec3s, Vec4I> mesh(indexSpacePoints.get(), numPoints, prims.get(), numPrimitives);
3727 Возвращает meshToVolume<GridType>(interrupter, mesh, xform, exBandWidth, inBandWidth, conversionFlags)
```

<a id="sym-1873009"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::doMeshConversion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3737 · function

```
std::enable_if<!std::is_floating_point<typename GridType::ValueType>::value,typename GridType::Ptr>::type openvdb::OPENVDB_VERSION_NAME::tools::doMeshConversion(Interrupter &,const math::Transform &,const std::vector<Vec3s> &,const std::vector<Vec3I> &,const std::vector<Vec4I> &,float,float,bool=false)
```

Передаёт управление OPENVDB_THROW с аргументами TypeError, "mesh to volume conversion is supported only for scalar floating-point grids". Сам вызов записан как отдельная инструкция.

AST · строки 3737–3749

```
3747 Вызывает OPENVDB_THROW(TypeError, "mesh to volume conversion is supported only for scalar floating-point grids")
```

<a id="sym-1873010"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meshToLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3760 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meshToLevelSet(const openvdb::math::Transform & xform,const std::vector<Vec3s> & points,const std::vector<Vec3I> & triangles,float halfWidth)
```

AST · строки 3760–3768

```
3766 Объявляет — util::NullInterrupter nullInterrupter;
3767 Возвращает meshToLevelSet<GridType>(nullInterrupter, xform, points, triangles, halfWidth)
```

<a id="sym-1873011"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meshToLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3773 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meshToLevelSet(Interrupter & interrupter,const openvdb::math::Transform & xform,const std::vector<Vec3s> & points,const std::vector<Vec3I> & triangles,float halfWidth)
```

AST · строки 3773–3783

```
3780 Объявляет — std::vector<Vec4I> quads(0);
3781 Возвращает doMeshConversion<GridType>(interrupter, xform, points, triangles, quads, halfWidth, halfWidth)
```

<a id="sym-1873012"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meshToLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3788 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meshToLevelSet(const openvdb::math::Transform & xform,const std::vector<Vec3s> & points,const std::vector<Vec4I> & quads,float halfWidth)
```

AST · строки 3788–3796

```
3794 Объявляет — util::NullInterrupter nullInterrupter;
3795 Возвращает meshToLevelSet<GridType>(nullInterrupter, xform, points, quads, halfWidth)
```

<a id="sym-1873013"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meshToLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3801 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meshToLevelSet(Interrupter & interrupter,const openvdb::math::Transform & xform,const std::vector<Vec3s> & points,const std::vector<Vec4I> & quads,float halfWidth)
```

AST · строки 3801–3811

```
3808 Объявляет — std::vector<Vec3I> triangles(0);
3809 Возвращает doMeshConversion<GridType>(interrupter, xform, points, triangles, quads, halfWidth, halfWidth)
```

<a id="sym-1873014"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meshToLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3816 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meshToLevelSet(const openvdb::math::Transform & xform,const std::vector<Vec3s> & points,const std::vector<Vec3I> & triangles,const std::vector<Vec4I> & quads,float halfWidth)
```

AST · строки 3816–3826

```
3823 Объявляет — util::NullInterrupter nullInterrupter;
3824 Возвращает meshToLevelSet<GridType>( nullInterrupter, xform, points, triangles, quads, halfWidth)
```

<a id="sym-1873015"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meshToLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3831 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meshToLevelSet(Interrupter & interrupter,const openvdb::math::Transform & xform,const std::vector<Vec3s> & points,const std::vector<Vec3I> & triangles,const std::vector<Vec4I> & quads,float halfWidth)
```

AST · строки 3831–3841

```
3839 Возвращает doMeshConversion<GridType>(interrupter, xform, points, triangles, quads, halfWidth, halfWidth)
```

<a id="sym-1873016"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meshToSignedDistanceField

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3846 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meshToSignedDistanceField(const openvdb::math::Transform & xform,const std::vector<Vec3s> & points,const std::vector<Vec3I> & triangles,const std::vector<Vec4I> & quads,float exBandWidth,float inBandWidth)
```

AST · строки 3846–3857

```
3854 Объявляет — util::NullInterrupter nullInterrupter;
3855 Возвращает meshToSignedDistanceField<GridType>( nullInterrupter, xform, points, triangles, quads, exBandWidth, inBandWidth)
```

<a id="sym-1873017"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meshToSignedDistanceField

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3862 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meshToSignedDistanceField(Interrupter & interrupter,const openvdb::math::Transform & xform,const std::vector<Vec3s> & points,const std::vector<Vec3I> & triangles,const std::vector<Vec4I> & quads,float exBandWidth,float inBandWidth)
```

AST · строки 3862–3873

```
3871 Возвращает doMeshConversion<GridType>(interrupter, xform, points, triangles, quads, exBandWidth, inBandWidth)
```

<a id="sym-1873018"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meshToUnsignedDistanceField

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3878 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meshToUnsignedDistanceField(const openvdb::math::Transform & xform,const std::vector<Vec3s> & points,const std::vector<Vec3I> & triangles,const std::vector<Vec4I> & quads,float bandWidth)
```

AST · строки 3878–3888

```
3885 Объявляет — util::NullInterrupter nullInterrupter;
3886 Возвращает meshToUnsignedDistanceField<GridType>( nullInterrupter, xform, points, triangles, quads, bandWidth)
```

<a id="sym-1873019"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::meshToUnsignedDistanceField

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3893 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::meshToUnsignedDistanceField(Interrupter & interrupter,const openvdb::math::Transform & xform,const std::vector<Vec3s> & points,const std::vector<Vec3I> & triangles,const std::vector<Vec4I> & quads,float bandWidth)
```

AST · строки 3893–3903

```
3901 Возвращает doMeshConversion<GridType>(interrupter, xform, points, triangles, quads, bandWidth, bandWidth, true)
```

<a id="sym-1873020"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::operator <<

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3911 · function

```
std::ostream & openvdb::OPENVDB_VERSION_NAME::tools::operator <<(std::ostream & ostr,const MeshToVoxelEdgeData::EdgeData & rhs)
```

AST · строки 3911–3917

```
3913 Операция — ostr << "{[ " << rhs.mXPrim << ", " << rhs.mXDist << "]"
3914 Операция — ostr << " [ " << rhs.mYPrim << ", " << rhs.mYDist << "]"
3915 Операция — ostr << " [ " << rhs.mZPrim << ", " << rhs.mZDist << "]}"
3916 Возвращает ostr
```

<a id="sym-1873021"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Abs

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3921 · function

```
MeshToVoxelEdgeData::EdgeData openvdb::OPENVDB_VERSION_NAME::tools::Abs(const MeshToVoxelEdgeData::EdgeData & x)
```

AST · строки 3921–3924

```
3923 Возвращает x
```

<a id="sym-1873022"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::GenEdgeData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3934 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::GenEdgeData(const std::vector<Vec3s> & pointList,const std::vector<Vec4I> & polygonList)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873032)

<a id="sym-1873023"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3938 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::run(bool threaded=true)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873034)

<a id="sym-1873024"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::GenEdgeData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3940 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::GenEdgeData(GenEdgeData & rhs,tbb::split)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873033)

<a id="sym-1873025"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::operator () 

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3941 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::operator () (const tbb::blocked_range<size_t> & range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1873026"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3942 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::join(GenEdgeData & rhs)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873035)

<a id="sym-1873027"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3944 · function

```
TreeType & openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::tree()
```

Границы Ctags · строки 3944–3944

```
3944 Возвращает mTree
```

<a id="sym-1873028"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3947 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::operator =(const GenEdgeData &)
```

AST · строки 3947–3947

```
3947 Пустое тело функции.
```

<a id="sym-1873029"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::voxelize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3952 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::voxelize(const Primitive &)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873037)

<a id="sym-1873030"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::evalPrimitive

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3955 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::evalPrimitive(const Coord &,const Primitive &)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873038)

<a id="sym-1873031"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::rayTriangleIntersection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3957 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::rayTriangleIntersection(const Vec3d & origin,const Vec3d & dir,const Vec3d & a,const Vec3d & b,const Vec3d & c,double & t)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873039)

<a id="sym-1873032"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::GenEdgeData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3975 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::GenEdgeData(const std::vector<Vec3s> & pointList,const std::vector<Vec4I> & polygonList)
```

Границы Ctags · строки 3975–3985

```
3984 Пустое тело функции.
```

<a id="sym-1873033"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::GenEdgeData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 3989 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::GenEdgeData(GenEdgeData & rhs,tbb::split)
```

Границы Ctags · строки 3989–3997

```
3996 Пустое тело функции.
```

<a id="sym-1873034"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 4001 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::run(bool threaded)
```

Границы Ctags · строки 4001–4008

```
4003 Если (threaded)
4004   Вызывает tbb::parallel_reduce(tbb::blocked_range<size_t>(0, mPolygonList.size()), *this)
4005 Иначе
4006   Вызывает (*this)(tbb::blocked_range<size_t>(0, mPolygonList.size()))
```

<a id="sym-1873035"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 4012 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::join(GenEdgeData & rhs)
```

Границы Ctags · строки 4012–4070

```
4014 Операция — using RootNodeType = TreeType::RootNodeType;
4015 Операция — using NodeChainType = RootNodeType::NodeChainType;
4016 Операция — static_assert(NodeChainType::Size > 1, "expected tree height > 1");
4017 Операция — using InternalNodeType = typename NodeChainType::template Get<1>;
4019 Объявляет — Coord ijk;
4020 Объявляет — Index offset;
4022 Вызывает rhs.mTree.clearAllAccessors()
4024 Объявляет — TreeType::LeafIter leafIt = rhs.mTree.beginLeaf();
4025 Цикл — for ( ; leafIt; ++leafIt)
4026   Записывает в ijk значение leafIt->origin()
4028   Объявляет — TreeType::LeafNodeType* lhsLeafPt = mTree.probeLeaf(ijk);
4030   Если (!lhsLeafPt)
4032     Вызывает mAccessor.addLeaf(rhs.mAccessor.probeLeaf(ijk))
4033     Объявляет — InternalNodeType* node = rhs.mAccessor.getNode<InternalNodeType>();
4034     Вызывает node->stealNode<TreeType::LeafNodeType>(ijk, EdgeData(), false)
4035     Вызывает rhs.mAccessor.clear()
4037   Иначе
4039     Объявляет — TreeType::LeafNodeType::ValueOnCIter it = leafIt->cbeginValueOn();
4040     Цикл — for ( ; it; ++it)
4042       Записывает в offset значение it.pos()
4043       Объявляет — const EdgeData& rhsValue = it.getValue();
4045       Если (!lhsLeafPt->isValueOn(offset))
4046         Вызывает lhsLeafPt->setValueOn(offset, rhsValue)
4047       Иначе
4049         Объявляет — EdgeData& lhsValue = const_cast<EdgeData&>(lhsLeafPt->getValue(offset));
4051         Если (rhsValue.mXDist < lhsValue.mXDist)
4052           Записывает в lhsValue.mXDist значение rhsValue.mXDist
4053           Записывает в lhsValue.mXPrim значение rhsValue.mXPrim
4056         Если (rhsValue.mYDist < lhsValue.mYDist)
4057           Записывает в lhsValue.mYDist значение rhsValue.mYDist
4058           Записывает в lhsValue.mYPrim значение rhsValue.mYPrim
4061         Если (rhsValue.mZDist < lhsValue.mZDist)
4062           Записывает в lhsValue.mZDist значение rhsValue.mZDist
4063           Записывает в lhsValue.mZPrim значение rhsValue.mZPrim
```

<a id="sym-1873036"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 4074 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::operator ()(const tbb::blocked_range<size_t> & range)
```

Границы Ctags · строки 4074–4094

```
4076 Объявляет — Primitive prim;
4078 Цикл — for (size_t n = range.begin(); n < range.end(); ++n)
4080   Объявляет — const Vec4I& verts = mPolygonList[n];
4082   Записывает в prim.index значение Int32(n)
4083   Записывает в prim.a значение Vec3d(mPointList[verts[0]])
4084   Записывает в prim.b значение Vec3d(mPointList[verts[1]])
4085   Записывает в prim.c значение Vec3d(mPointList[verts[2]])
4087   Если (util::INVALID_IDX != verts[3])
4088     Записывает в prim.d значение Vec3d(mPointList[verts[3]])
4089     Вызывает voxelize<true>(prim)
4090   Иначе
4091     Вызывает voxelize<false>(prim)
```

<a id="sym-1873037"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::voxelize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 4099 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::voxelize(const Primitive & prim)
```

Границы Ctags · строки 4099–4123

```
4101 Объявляет — std::deque<Coord> coordList;
4102 Объявляет — Coord ijk, nijk;
4104 Записывает в ijk значение Coord::floor(prim.a)
4105 Вызывает coordList.push_back(ijk)
4107 Вызывает evalPrimitive<IsQuad>(ijk, prim)
4109 Цикл с условием — while (!coordList.empty())
4111   Записывает в ijk значение coordList.back()
4112   Вызывает coordList.pop_back()
4114   Цикл — for (Int32 i = 0; i < 26; ++i)
4115     Записывает в nijk значение ijk + util::COORD_OFFSETS[i]
4117     Если (prim.index != mLastPrimAccessor.getValue(nijk))
4118       Вызывает mLastPrimAccessor.setValue(nijk, prim.index)
4119       Если (evalPrimitive<IsQuad>(nijk, prim))
4119         Вызывает coordList.push_back(nijk)
```

<a id="sym-1873038"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::evalPrimitive

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 4128 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::evalPrimitive(const Coord & ijk,const Primitive & prim)
```

Границы Ctags · строки 4128–4200

```
4130 Объявляет — Vec3d uvw, org(ijk[0], ijk[1], ijk[2]);
4131 Объявляет — bool intersecting = false;
4132 Объявляет — double t;
4134 Объявляет — EdgeData edgeData;
4135 Вызывает mAccessor.probeValue(ijk, edgeData)
4138 Объявляет — double dist = (org - closestPointOnTriangleToPoint(prim.a, prim.c, prim.b, org, uvw)).lengthSqr();
4141 Если (rayTriangleIntersection(org, Vec3d(1.0, 0.0, 0.0), prim.a, prim.c, prim.b, t))
4142   Если (t < edgeData.mXDist)
4143     Записывает в edgeData.mXDist значение float(t)
4144     Записывает в edgeData.mXPrim значение prim.index
4145     Записывает в intersecting значение true
4149 Если (rayTriangleIntersection(org, Vec3d(0.0, 1.0, 0.0), prim.a, prim.c, prim.b, t))
4150   Если (t < edgeData.mYDist)
4151     Записывает в edgeData.mYDist значение float(t)
4152     Записывает в edgeData.mYPrim значение prim.index
4153     Записывает в intersecting значение true
4157 Если (rayTriangleIntersection(org, Vec3d(0.0, 0.0, 1.0), prim.a, prim.c, prim.b, t))
4158   Если (t < edgeData.mZDist)
4159     Записывает в edgeData.mZDist значение float(t)
4160     Записывает в edgeData.mZPrim значение prim.index
4161     Записывает в intersecting значение true
4165 Если (IsQuad)
4167   Объявляет — double secondDist = (org - closestPointOnTriangleToPoint(prim.a, prim.d, prim.c, org, uvw)).lengthSqr();
4170   Если (secondDist < dist)
4170     Записывает в dist значение secondDist
4172   Если (rayTriangleIntersection(org, Vec3d(1.0, 0.0, 0.0), prim.a, prim.d, prim.c, t))
4173     Если (t < edgeData.mXDist)
4174       Записывает в edgeData.mXDist значение float(t)
4175       Записывает в edgeData.mXPrim значение prim.index
4176       Записывает в intersecting значение true
4180   Если (rayTriangleIntersection(org, Vec3d(0.0, 1.0, 0.0), prim.a, prim.d, prim.c, t))
4181     Если (t < edgeData.mYDist)
4182       Записывает в edgeData.mYDist значение float(t)
4183       Записывает в edgeData.mYPrim значение prim.index
4184       Записывает в intersecting значение true
4188   Если (rayTriangleIntersection(org, Vec3d(0.0, 0.0, 1.0), prim.a, prim.d, prim.c, t))
4189     Если (t < edgeData.mZDist)
4190       Записывает в edgeData.mZDist значение float(t)
4191       Записывает в edgeData.mZPrim значение prim.index
4192       Записывает в intersecting значение true
4197 Если (intersecting)
4197   Вызывает mAccessor.setValue(ijk, edgeData)
4199 Возвращает (dist < 0.86602540378443861)
```

<a id="sym-1873039"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::rayTriangleIntersection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 4204 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::GenEdgeData::rayTriangleIntersection(const Vec3d & origin,const Vec3d & dir,const Vec3d & a,const Vec3d & b,const Vec3d & c,double & t)
```

Границы Ctags · строки 4204–4235

```
4211 Объявляет — Vec3d e1 = b - a;
4212 Объявляет — Vec3d e2 = c - a;
4213 Объявляет — Vec3d s1 = dir.cross(e2);
4215 Объявляет — double divisor = s1.dot(e1);
4216 Если (!(std::abs(divisor) > 0.0))
4216   Возвращает false
4220 Объявляет — double inv_divisor = 1.0 / divisor;
4221 Объявляет — Vec3d d = origin - a;
4222 Объявляет — double b1 = d.dot(s1) * inv_divisor;
4224 Если (b1 < 0.0 || b1 > 1.0)
4224   Возвращает false
4226 Объявляет — Vec3d s2 = d.cross(e1);
4227 Объявляет — double b2 = dir.dot(s2) * inv_divisor;
4229 Если (b2 < 0.0 || (b1 + b2) > 1.0)
4229   Возвращает false
4233 Записывает в t значение e2.dot(s2) * inv_divisor
4234 Возвращает (t < 0.0) ? false : true
```

<a id="sym-1873040"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::MeshToVoxelEdgeData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 4242 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::MeshToVoxelEdgeData()
```

AST · строки 4242–4245

```
4243 Инициализирует — : mTree(EdgeData())
4244 Пустое тело функции.
```

<a id="sym-1873041"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::convert

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 4249 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::convert(const std::vector<Vec3s> & pointList,const std::vector<Vec4I> & polygonList)
```

AST · строки 4249–4258

```
4253 Объявляет — GenEdgeData converter(pointList, polygonList);
4254 Вызывает converter.run()
4256 Вызывает mTree.clear()
4257 Вызывает mTree.merge(converter.tree())
```

<a id="sym-1873042"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::getEdgeData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 4262 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::MeshToVoxelEdgeData::getEdgeData(Accessor & acc,const Coord & ijk,std::vector<Vec3d> & points,std::vector<Index32> & primitives)
```

AST · строки 4262–4414

```
4268 Объявляет — EdgeData data;
4269 Объявляет — Vec3d point;
4271 Объявляет — Coord coord = ijk;
4273 Если (acc.probeValue(coord, data))
4275   Если (data.mXPrim != util::INVALID_IDX)
4276     Записывает в point[0] значение double(coord[0]) + data.mXDist
4277     Записывает в point[1] значение double(coord[1])
4278     Записывает в point[2] значение double(coord[2])
4280     Вызывает points.push_back(point)
4281     Вызывает primitives.push_back(data.mXPrim)
4284   Если (data.mYPrim != util::INVALID_IDX)
4285     Записывает в point[0] значение double(coord[0])
4286     Записывает в point[1] значение double(coord[1]) + data.mYDist
4287     Записывает в point[2] значение double(coord[2])
4289     Вызывает points.push_back(point)
4290     Вызывает primitives.push_back(data.mYPrim)
4293   Если (data.mZPrim != util::INVALID_IDX)
4294     Записывает в point[0] значение double(coord[0])
4295     Записывает в point[1] значение double(coord[1])
4296     Записывает в point[2] значение double(coord[2]) + data.mZDist
4298     Вызывает points.push_back(point)
4299     Вызывает primitives.push_back(data.mZPrim)
4304 Обновляет coord[0] операцией += с 1
4306 Если (acc.probeValue(coord, data))
4308   Если (data.mYPrim != util::INVALID_IDX)
4309     Записывает в point[0] значение double(coord[0])
4310     Записывает в point[1] значение double(coord[1]) + data.mYDist
4311     Записывает в point[2] значение double(coord[2])
4313     Вызывает points.push_back(point)
4314     Вызывает primitives.push_back(data.mYPrim)
4317   Если (data.mZPrim != util::INVALID_IDX)
4318     Записывает в point[0] значение double(coord[0])
4319     Записывает в point[1] значение double(coord[1])
4320     Записывает в point[2] значение double(coord[2]) + data.mZDist
4322     Вызывает points.push_back(point)
4323     Вызывает primitives.push_back(data.mZPrim)
4327 Обновляет coord[2] операцией += с 1
4329 Если (acc.probeValue(coord, data))
4330   Если (data.mYPrim != util::INVALID_IDX)
4331     Записывает в point[0] значение double(coord[0])
4332     Записывает в point[1] значение double(coord[1]) + data.mYDist
4333     Записывает в point[2] значение double(coord[2])
4335     Вызывает points.push_back(point)
4336     Вызывает primitives.push_back(data.mYPrim)
4340 Обновляет coord[0] операцией -= с 1
4342 Если (acc.probeValue(coord, data))
4344   Если (data.mXPrim != util::INVALID_IDX)
4345     Записывает в point[0] значение double(coord[0]) + data.mXDist
4346     Записывает в point[1] значение double(coord[1])
4347     Записывает в point[2] значение double(coord[2])
4349     Вызывает points.push_back(point)
4350     Вызывает primitives.push_back(data.mXPrim)
4353   Если (data.mYPrim != util::INVALID_IDX)
4354     Записывает в point[0] значение double(coord[0])
4355     Записывает в point[1] значение double(coord[1]) + data.mYDist
4356     Записывает в point[2] значение double(coord[2])
4358     Вызывает points.push_back(point)
4359     Вызывает primitives.push_back(data.mYPrim)
4364 Обновляет coord[1] операцией += с 1
4366 Если (acc.probeValue(coord, data))
4368   Если (data.mXPrim != util::INVALID_IDX)
4369     Записывает в point[0] значение double(coord[0]) + data.mXDist
4370     Записывает в point[1] значение double(coord[1])
4371     Записывает в point[2] значение double(coord[2])
4373     Вызывает points.push_back(point)
4374     Вызывает primitives.push_back(data.mXPrim)
4378 Обновляет coord[2] операцией -= с 1
4380 Если (acc.probeValue(coord, data))
4382   Если (data.mXPrim != util::INVALID_IDX)
4383     Записывает в point[0] значение double(coord[0]) + data.mXDist
4384     Записывает в point[1] значение double(coord[1])
4385     Записывает в point[2] значение double(coord[2])
4387     Вызывает points.push_back(point)
4388     Вызывает primitives.push_back(data.mXPrim)
4391   Если (data.mZPrim != util::INVALID_IDX)
4392     Записывает в point[0] значение double(coord[0])
4393     Записывает в point[1] значение double(coord[1])
4394     Записывает в point[2] значение double(coord[2]) + data.mZDist
4396     Вызывает points.push_back(point)
4397     Вызывает primitives.push_back(data.mZPrim)
4401 Обновляет coord[0] операцией += с 1
4403 Если (acc.probeValue(coord, data))
4405   Если (data.mZPrim != util::INVALID_IDX)
4406     Записывает в point[0] значение double(coord[0])
4407     Записывает в point[1] значение double(coord[1])
4408     Записывает в point[2] значение double(coord[2]) + data.mZDist
4410     Вызывает points.push_back(point)
4411     Вызывает primitives.push_back(data.mZPrim)
```

<a id="sym-1873043"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MeshToVolume.h, строка 4419 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createLevelSetBox(const math::BBox<VecType> & bbox,const openvdb::math::Transform & xform,typename VecType::ValueType halfWidth)
```

AST · строки 4419–4447

```
4423 Объявляет — const Vec3s pmin = Vec3s(xform.worldToIndex(bbox.min()));
4424 Объявляет — const Vec3s pmax = Vec3s(xform.worldToIndex(bbox.max()));
4426 Объявляет — Vec3s points[8];
4427 Записывает в points[0] значение Vec3s(pmin[0], pmin[1], pmin[2])
4428 Записывает в points[1] значение Vec3s(pmin[0], pmin[1], pmax[2])
4429 Записывает в points[2] значение Vec3s(pmax[0], pmin[1], pmax[2])
4430 Записывает в points[3] значение Vec3s(pmax[0], pmin[1], pmin[2])
4431 Записывает в points[4] значение Vec3s(pmin[0], pmax[1], pmin[2])
4432 Записывает в points[5] значение Vec3s(pmin[0], pmax[1], pmax[2])
4433 Записывает в points[6] значение Vec3s(pmax[0], pmax[1], pmax[2])
4434 Записывает в points[7] значение Vec3s(pmax[0], pmax[1], pmin[2])
4436 Объявляет — Vec4I faces[6];
4437 Записывает в faces[0] значение Vec4I(0, 1, 2, 3)
4438 Записывает в faces[1] значение Vec4I(7, 6, 5, 4)
4439 Записывает в faces[2] значение Vec4I(4, 5, 1, 0)
4440 Записывает в faces[3] значение Vec4I(6, 7, 3, 2)
4441 Записывает в faces[4] значение Vec4I(0, 3, 7, 4)
4442 Записывает в faces[5] значение Vec4I(1, 5, 6, 2)
4444 Объявляет — QuadAndTriangleDataAdapter<Vec3s, Vec4I> mesh(points, 8, faces, 6);
4446 Возвращает meshToVolume<GridType>(mesh, xform, static_cast<float>(halfWidth), static_cast<float>(halfWidth))
```

<a id="sym-1873044"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::dilateActiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 110 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::dilateActiveValues(TreeOrLeafManagerT & tree,const int iterations=1,const NearestNeighbors nn=NN_FACE,const TilePolicy mode=PRESERVE_TILES,const bool threaded=true)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873105)

Комментарий исходника

```
@brief Topologically dilate all active values (i.e. both voxels
and tiles) in a tree using one of three nearest neighbor
connectivity patterns.
@details If the input is *not* a MaskTree OR if tiles are being
preserved, this algorithm will copy the input tree topology onto a
MaskTree, performs the dilation on the mask and copies the resulting
topology back. This algorithm guarantees topology preservation
(non-pruned leaf nodes will persists) EXCEPT for direct MaskTree
dilation. MaskTree dilation is optimised for performance and may
replace existing leaf nodes i.e. any held leaf node pointers may
become invalid. See the Morphology class for more granular control.
@note This method is fully multi-threaded and support active tiles,
however only the PRESERVE_TILES policy ensures a pruned topology.
The values of any voxels are unchanged.

@param tree          tree or leaf manager to be dilated. The leaf
manager will be synchronized with the result.
@param iterations    number of iterations to apply the dilation
@param nn            connectivity pattern of the dilation: either
face-adjacent (6 nearest neighbors), face- and edge-adjacent
(18 nearest neighbors) or face-, edge- and vertex-adjacent (26
nearest neighbors).
@param mode          Defined the policy for handling active tiles
(see above for details)
@param threaded      Whether to multi-thread execution
```

<a id="sym-1873045"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::erodeActiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 141 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::erodeActiveValues(TreeOrLeafManagerT & tree,const int iterations=1,const NearestNeighbors nn=NN_FACE,const TilePolicy mode=PRESERVE_TILES,const bool threaded=true)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873106)

Комментарий исходника

```
@brief Topologically erode all active values (i.e. both voxels
and tiles) in a tree using one of three nearest neighbor
connectivity patterns.
@details If tiles are being preserve, this algorithm will copy the input
tree topology onto a MaskTree, performs the erosion on the mask and
intersects the resulting topology back. This algorithm guarantees
topology preservation (non-pruned leaf nodes will persists). See the
Morphology class for more granular control.
@note This method is fully multi-threaded and support active tiles,
however only the PRESERVE_TILES policy ensures a pruned topology.
The values of any voxels are unchanged. Erosion by NN_FACE neighbors
is usually faster than other neighbor schemes. NN_FACE_EDGE and
NN_FACE_EDGE_VERTEX operate at comparable dilation speeds.

@param tree          tree or leaf manager to be eroded. The leaf
manager will be synchronized with the result.
@param iterations    number of iterations to apply the erosion
@param nn            connectivity pattern of the erosion: either
face-adjacent (6 nearest neighbors), face- and edge-adjacent
(18 nearest neighbors) or face-, edge- and vertex-adjacent (26
nearest neighbors).
@param mode          Defined the policy for handling active tiles
(see above for details)
@param threaded      Whether to multi-thread execution
```

<a id="sym-1873046"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::Morphology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 165 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::Morphology(TreeType & tree)
```

AST · строки 165–168

```
166 Инициализирует — : mManagerPtr(new tree::LeafManager<TreeType>(tree)) , mManager(*mManagerPtr) , mThreaded(true)
168 Пустое тело функции.
```

<a id="sym-1873047"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::Morphology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 170 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::Morphology(tree::LeafManager<TreeType> & tree)
```

AST · строки 170–173

```
171 Инициализирует — : mManagerPtr(nullptr) , mManager(tree) , mThreaded(true)
173 Пустое тело функции.
```

<a id="sym-1873048"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::getThreaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 176 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::getThreaded() const
```

AST · строки 176–176

```
176 Возвращает mThreaded
```

<a id="sym-1873049"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::setThreaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 179 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::setThreaded(const bool threaded)
```

Выполняет присваивание mThreaded из threaded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 179–179

```
179 Записывает в mThreaded значение threaded
```

<a id="sym-1873050"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::leafManager

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 182 · function

```
const tree::LeafManager<TreeType> & openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::leafManager() const
```

Границы Ctags · строки 182–182

```
182 Возвращает mManager
```

<a id="sym-1873051"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::erodeVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 191 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::erodeVoxels(const size_t iter,const NearestNeighbors nn,const bool prune=false)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873081)

Комментарий исходника

```
@brief Topologically erode all voxels by the provided nearest neighbor
scheme and optionally collapse constant leaf nodes
@details Inactive Tiles contribute to the erosion but active tiles are
not modified.
@param iter Number of erosion iterations
@param nn Connectivity pattern of the erosion
@param prune Whether to collapse constant leaf nodes after the erosion
```

<a id="sym-1873052"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::dilateVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 206 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::dilateVoxels(const size_t iter,const NearestNeighbors nn,const bool prune=false,const bool preserveMaskLeafNodes=false)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873088)

Комментарий исходника

```
@brief Topologically dilate all voxels by the provided nearest neighbor
scheme and optionally collapse constant leaf nodes
@details Voxel values are unchanged and only leaf nodes are used to
propagate the dilation.
@param iter Number of dilation iterations
@param nn Connectivity pattern of the dilation
@param prune Whether to collapse constant leaf nodes after the dilation
@param preserveMaskLeafNodes When dilating mask trees, the default behaviour
chooses to steal the mask nodes rather than copy them. Although faster,
this means that leaf nodes may be re-allocated. Set this to true if you
need the original topology pointers to be preserved.
```

<a id="sym-1873053"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::copyMasks

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 215 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::copyMasks(std::vector<MaskType> & masks) const
```

AST · строки 215–234

```
217 Если (masks.size() < mManager.leafCount())
218   Вызывает masks.resize(mManager.leafCount())
221 Если (this->getThreaded())
223   Вызывает tbb::parallel_for(mManager.getRange(), [&](const tbb::blocked_range<size_t>& r){ for (size_t idx = r.begin(); idx < r.end(); ++idx) masks[idx] = mManager.leaf(idx).getValueMask(); })
229 Иначе
230   Цикл — for (size_t idx = 0; idx < mManager.leafCount(); ++idx)
231     Записывает в masks[idx] значение mManager.leaf(idx).getValueMask()
```

<a id="sym-1873054"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::copyMasks::__anon38b561780102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 224 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::copyMasks::__anon38b561780102(const tbb::blocked_range<size_t>& r)
```

Лямбда AST · строки 224–227

```
224 Захват лямбды — [&]
225 Цикл — for (size_t idx = r.begin(); idx < r.end(); ++idx)
226   Записывает в masks[idx] значение mManager.leaf(idx).getValueMask()
```

<a id="sym-1873055"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::NodeMaskOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 257 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::NodeMaskOp(AccessorType & accessor,const NearestNeighbors op)
```

AST · строки 257–264

```
259 Инициализирует — : mOrigin(nullptr) , mNeighbors(NodeMaskOp::ksize(op), nullptr) , mAccessor(&accessor) , mOnTile(true) , mOffTile(false) , mOp(op)
264 Пустое тело функции.
```

<a id="sym-1873056"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::dilate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 274 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::dilate(LeafType & leaf)
```

AST · строки 274–279

```
277 Объявляет — const MaskType mask = leaf.getValueMask();
278 Вызывает this->dilate(leaf, mask)
```

<a id="sym-1873057"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::dilate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 293 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::dilate(LeafType & leaf,const MaskType & mask)
```

AST · строки 293–306

```
295 Вызывает this->clear()
296 Записывает в mNeighbors[0] значение &(leaf.getValueMask())
297 Вызывает this->setOrigin(leaf.origin())
298 Выбор ветви — switch (mOp)
299   Ветка NN_FACE_EDGE
299     Вызывает this->dilate18(mask)
299     Завершает вызов без значения
300   Ветка NN_FACE_EDGE_VERTEX
300     Вызывает this->dilate26(mask)
300     Завершает вызов без значения
301   Ветка NN_FACE
301     Вызывает this->dilate6(mask)
301     Завершает вызов без значения
302   Ветка default
303     Вызывает OPENVDB_ASSERT(false && "Unknown op during dilation.")
303     Завершает вызов без значения
```

<a id="sym-1873058"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::erode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 318 · function

```
MaskType openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::erode(const LeafType & leaf)
```

AST · строки 318–324

```
321 Объявляет — MaskType mask = leaf.getValueMask();
322 Вызывает this->erode(leaf, mask)
323 Возвращает mask
```

<a id="sym-1873059"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::erode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 338 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::erode(const LeafType & leaf,MaskType & mask)
```

AST · строки 338–352

```
340 Вызывает this->clear()
342 Записывает в mNeighbors[0] значение const_cast<MaskType*>(&leaf.getValueMask())
343 Вызывает this->setOrigin(leaf.origin())
344 Выбор ветви — switch (mOp)
345   Ветка NN_FACE_EDGE
345     Вызывает this->erode18(mask)
345     Завершает вызов без значения
346   Ветка NN_FACE_EDGE_VERTEX
346     Вызывает this->erode26(mask)
346     Завершает вызов без значения
347   Ветка NN_FACE
347     Вызывает this->erode6(mask)
347     Завершает вызов без значения
348   Ветка default
349     Вызывает OPENVDB_ASSERT(false && "Unknown op during erosion.")
349     Завершает вызов без значения
```

<a id="sym-1873060"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::ksize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 355 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::ksize(const NearestNeighbors op)
```

AST · строки 355–362

```
356 Выбор ветви — switch (op)
357   Ветка NN_FACE_EDGE
357     Возвращает 19
358   Ветка NN_FACE_EDGE_VERTEX
358     Возвращает 27
359   Ветка NN_FACE
359     Возвращает 7
360   Ветка default
360     Возвращает 7
```

<a id="sym-1873061"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::dilate6

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 364 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::dilate6(const MaskType & mask)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873094)

<a id="sym-1873062"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::dilate18

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 365 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::dilate18(const MaskType & mask)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873095)

<a id="sym-1873063"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::dilate26

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 366 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::dilate26(const MaskType & mask)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873096)

<a id="sym-1873064"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::erode6

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 367 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::erode6(MaskType & mask)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873093)

<a id="sym-1873065"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::erode18

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 373 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::erode18(MaskType &)
```

Передаёт управление OPENVDB_THROW с аргументами NotImplementedError, "erode18 is not implemented yet!". Сам вызов записан как отдельная инструкция.

AST · строки 373–373

```
373 Вызывает OPENVDB_THROW(NotImplementedError, "erode18 is not implemented yet!")
```

<a id="sym-1873066"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::erode26

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 374 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::erode26(MaskType &)
```

Передаёт управление OPENVDB_THROW с аргументами NotImplementedError, "erode26 is not implemented yet!". Сам вызов записан как отдельная инструкция.

AST · строки 374–374

```
374 Вызывает OPENVDB_THROW(NotImplementedError, "erode26 is not implemented yet!")
```

<a id="sym-1873067"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::setOrigin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 376 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::setOrigin(const Coord & origin)
```

AST · строки 376–376

```
376 Записывает в mOrigin значение &origin
```

<a id="sym-1873068"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::getOrigin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 377 · function

```
const Coord & openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::getOrigin() const
```

Границы Ctags · строки 377–377

```
377 Возвращает *mOrigin
```

<a id="sym-1873069"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 378 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::clear()
```

AST · строки 378–378

```
378 Вызывает std::fill(mNeighbors.begin(), mNeighbors.end(), nullptr)
```

<a id="sym-1873070"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::scatter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 380 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::scatter(size_t n,int indx)
```

AST · строки 380–386

```
382 Вызывает OPENVDB_ASSERT(n < mNeighbors.size())
383 Вызывает OPENVDB_ASSERT(mNeighbors[n])
384 Обновляет mNeighbors[n]->template getWord<Word>(indx) операцией |= с mWord
```

<a id="sym-1873071"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::scatter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 388 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::scatter(size_t n,int indx)
```

AST · строки 388–396

```
390 Вызывает OPENVDB_ASSERT(n < mNeighbors.size())
391 Если (!mNeighbors[n])
392   Записывает в mNeighbors[n] значение this->getNeighbor<DX,DY,DZ,true>()
394 Вызывает OPENVDB_ASSERT(mNeighbors[n])
395 Вызывает this->scatter(n, indx - (DIM - 1)*(DY + DX*DIM))
```

<a id="sym-1873072"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::gather

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 397 · function

```
Word openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::gather(size_t n,int indx)
```

AST · строки 397–401

```
399 Вызывает OPENVDB_ASSERT(n < mNeighbors.size())
400 Возвращает mNeighbors[n]->template getWord<Word>(indx)
```

<a id="sym-1873073"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::gather

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 403 · function

```
Word openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::gather(size_t n,int indx)
```

AST · строки 403–410

```
405 Вызывает OPENVDB_ASSERT(n < mNeighbors.size())
406 Если (!mNeighbors[n])
407   Записывает в mNeighbors[n] значение this->getNeighbor<DX,DY,DZ,false>()
409 Возвращает this->gather(n, indx - (DIM -1)*(DY + DX*DIM))
```

<a id="sym-1873074"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::scatterFacesXY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 412 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::scatterFacesXY(int x,int y,int i1,int n,int i2)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873097)

<a id="sym-1873075"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::scatterEdgesXY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 413 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::scatterEdgesXY(int x,int y,int i1,int n,int i2)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873098)

<a id="sym-1873076"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::gatherFacesXY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 414 · prototype

```
Word openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::gatherFacesXY(int x,int y,int i1,int n,int i2)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873099)

<a id="sym-1873077"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::gatherEdgesXY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 416 · prototype

```
Word openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::gatherEdgesXY(int x,int y,int i1,int n,int i2)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873100)

Комментарий исходника

```
@note Currently unused
```

<a id="sym-1873078"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::getNeighbor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 419 · function

```
MaskType * openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::getNeighbor()
```

AST · строки 419–428

```
421 Объявляет — const Coord xyz = mOrigin->offsetBy(DX*DIM, DY*DIM, DZ*DIM);
422 Объявляет — auto* leaf = mAccessor->probeLeaf(xyz);
423 Если (leaf)
423   Возвращает &(leaf->getValueMask())
424 Если (mAccessor->isValueOn(xyz))
424   Возвращает &mOnTile
425 Если (!Create)
425   Возвращает &mOffTile
426 Записывает в leaf значение mAccessor->touchLeaf(xyz)
427 Возвращает &(leaf->getValueMask())
```

<a id="sym-1873079"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::getMaskTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 449 · function

```
std::enable_if<std::is_same<TreeT,typename TreeT::ValueConverter::Type>::value,typename TreeT::ValueConverter::Type * >::type openvdb::OPENVDB_VERSION_NAME::tools::morphology::getMaskTree(TreeT & tree)
```

Применяет унарный оператор & к tree и возвращает результат.

AST · строки 449–449

```
449 Возвращает &tree
```

<a id="sym-1873080"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::getMaskTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 454 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::morphology::getMaskTree(TreeT &)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 454–454

```
454 Возвращает nullptr
```

<a id="sym-1873081"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::erodeVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 458 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::erodeVoxels(const size_t iter,const NearestNeighbors nn,const bool prune)
```

AST · строки 458–610

```
462 Если (iter == 0)
462   Завершает вызов без значения
463 Объявляет — const size_t leafCount = mManager.leafCount();
464 Если (leafCount == 0)
464   Завершает вызов без значения
465 Объявляет — auto& tree = mManager.tree();
469 Если (nn != NN_FACE)
480   Объявляет — MaskTreeT mask(tree, false, TopologyCopy());
483   Объявляет — tree::LeafManager<MaskTreeT> manager(mask);
484   Объявляет — Morphology<MaskTreeT> m(manager);
485   Вызывает m.setThreaded(this->getThreaded())
490   Вызывает m.dilateVoxels(1, nn, /*prune=*/false)
495   Объявляет — auto computeWavefront = [&](const size_t idx) { auto& leaf = manager.leaf(idx); auto& nodemask = leaf.getValueMask(); if (const auto* original = tree.probeConstLeaf(leaf.origin())) { nodemask ^= original->getValueMask(); } else { // should never have a dense leaf if it didn't exist in the // original tree (it was previous possible when dilateVoxels() // called topologyUnion without the preservation of active // tiles) OPENVDB_ASSERT(!nodemask.isOn()); } };
510   Если (this->getThreaded())
511     Вызывает tbb::parallel_for(manager.getRange(), [&](const tbb::blocked_range<size_t>& r){ for (size_t idx = r.begin(); idx < r.end(); ++idx) { computeWavefront(idx); } })
518   Иначе
519     Цикл — for (size_t idx = 0; idx < manager.leafCount(); ++idx)
520       Вызывает computeWavefront(idx)
525   Вызывает m.dilateVoxels(iter, nn, /*prune=*/false)
528   Объявляет — auto subtractTopology = [&](const size_t idx) { auto& leaf = mManager.leaf(idx); const auto* maskleaf = mask.probeConstLeaf(leaf.origin()); OPENVDB_ASSERT(maskleaf); leaf.getValueMask() -= maskleaf->getValueMask(); };
535   Если (this->getThreaded())
536     Вызывает tbb::parallel_for(mManager.getRange(), [&](const tbb::blocked_range<size_t>& r){ for (size_t idx = r.begin(); idx < r.end(); ++idx) { subtractTopology(idx); } })
543   Иначе
544     Цикл — for (size_t idx = 0; idx < leafCount; ++idx)
545       Вызывает subtractTopology(idx)
549 Иначе
553   Объявляет — std::vector<MaskType> nodeMasks;
554   Вызывает this->copyMasks(nodeMasks)
556   Если (this->getThreaded())
557     Объявляет — const auto range = mManager.getRange();
558     Цикл — for (size_t i = 0; i < iter; ++i)
561       Вызывает tbb::parallel_for(range, [&](const tbb::blocked_range<size_t>& r) { AccessorType accessor(tree); NodeMaskOp cache(accessor, nn); for (size_t idx = r.begin(); idx < r.end(); ++idx) { const auto& leaf = mManager.leaf(idx); if (leaf.isEmpty()) continue; // original bit-mask of current leaf node MaskType& newMask = nodeMasks[idx]; cache.erode(leaf, newMask); } })
575       Вызывает tbb::parallel_for(range, [&](const tbb::blocked_range<size_t>& r){ for (size_t idx = r.begin(); idx < r.end(); ++idx) mManager.leaf(idx).setValueMask(nodeMasks[idx]); })
582   Иначе
583     Объявляет — AccessorType accessor(tree);
584     Объявляет — NodeMaskOp cache(accessor, nn);
585     Цикл — for (size_t i = 0; i < iter; ++i)
588       Цикл — for (size_t idx = 0; idx < leafCount; ++idx)
589         Объявляет — const auto& leaf = mManager.leaf(idx);
590         Если (leaf.isEmpty())
590           Переходит к следующей итерации — continue;
592         Объявляет — MaskType& newMask = nodeMasks[idx];
593         Вызывает cache.erode(leaf, newMask)
596       Цикл — for (size_t idx = 0; idx < leafCount; ++idx)
597         Вызывает mManager.leaf(idx).setValueMask(nodeMasks[idx])
604 Если (prune)
605   Вызывает tools::prune(mManager.tree(), zeroVal<typename TreeType::ValueType>(), this->getThreaded())
608   Вызывает mManager.rebuild(!this->getThreaded())
```

<a id="sym-1873082"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::erodeVoxels::__anon38b561780202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 495 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::erodeVoxels::__anon38b561780202(const size_t idx)
```

Лямбда AST · строки 495–508

```
495 Захват лямбды — [&]
496 Объявляет — auto& leaf = manager.leaf(idx);
497 Объявляет — auto& nodemask = leaf.getValueMask();
498 Если (const auto* original = tree.probeConstLeaf(leaf.origin()))
499   Обновляет nodemask операцией ^= с original->getValueMask()
501 Иначе
506   Вызывает OPENVDB_ASSERT(!nodemask.isOn())
```

<a id="sym-1873083"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::erodeVoxels::__anon38b561780302

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 512 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::erodeVoxels::__anon38b561780302(const tbb::blocked_range<size_t>& r)
```

Лямбда AST · строки 512–516

```
512 Захват лямбды — [&]
513 Цикл — for (size_t idx = r.begin(); idx < r.end(); ++idx)
514   Вызывает computeWavefront(idx)
```

<a id="sym-1873084"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::erodeVoxels::__anon38b561780402

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 528 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::erodeVoxels::__anon38b561780402(const size_t idx)
```

Лямбда AST · строки 528–533

```
528 Захват лямбды — [&]
529 Объявляет — auto& leaf = mManager.leaf(idx);
530 Объявляет — const auto* maskleaf = mask.probeConstLeaf(leaf.origin());
531 Вызывает OPENVDB_ASSERT(maskleaf)
532 Обновляет leaf.getValueMask() операцией -= с maskleaf->getValueMask()
```

<a id="sym-1873085"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::erodeVoxels::__anon38b561780502

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 537 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::erodeVoxels::__anon38b561780502(const tbb::blocked_range<size_t>& r)
```

Лямбда AST · строки 537–541

```
537 Захват лямбды — [&]
538 Цикл — for (size_t idx = r.begin(); idx < r.end(); ++idx)
539   Вызывает subtractTopology(idx)
```

<a id="sym-1873086"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::erodeVoxels::__anon38b561780602

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 562 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::erodeVoxels::__anon38b561780602(const tbb::blocked_range<size_t>& r)
```

Лямбда AST · строки 562–572

```
562 Захват лямбды — [&]
563 Объявляет — AccessorType accessor(tree);
564 Объявляет — NodeMaskOp cache(accessor, nn);
565 Цикл — for (size_t idx = r.begin(); idx < r.end(); ++idx)
566   Объявляет — const auto& leaf = mManager.leaf(idx);
567   Если (leaf.isEmpty())
567     Переходит к следующей итерации — continue;
569   Объявляет — MaskType& newMask = nodeMasks[idx];
570   Вызывает cache.erode(leaf, newMask)
```

<a id="sym-1873087"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::erodeVoxels::__anon38b561780702

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 576 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::erodeVoxels::__anon38b561780702(const tbb::blocked_range<size_t>& r)
```

Лямбда AST · строки 576–579

```
576 Захват лямбды — [&]
577 Цикл — for (size_t idx = r.begin(); idx < r.end(); ++idx)
578   Вызывает mManager.leaf(idx).setValueMask(nodeMasks[idx])
```

<a id="sym-1873088"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::dilateVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 613 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::dilateVoxels(const size_t iter,const NearestNeighbors nn,const bool prune,const bool preserveMaskLeafNodes)
```

AST · строки 613–765

```
618 Если (iter == 0)
618   Завершает вызов без значения
620 Объявляет — const bool threaded = this->getThreaded();
626 Объявляет — auto dilate = [iter, nn, threaded](auto& manager, const bool collapse) { using LeafManagerT = typename std::decay<decltype(manager)>::type; using TreeT = typename LeafManagerT::TreeType; using ValueT = typename TreeT::ValueType; using LeafT = typename TreeT::LeafNodeType; // this is only used for the impl of copyMasks Morphology<TreeT> m(manager); m.setThreaded(threaded); TreeT& tree = manager.tree(); tree::ValueAccessor<TreeT> accessor(tree); // build cache objects typename Morphology<TreeT>::NodeMaskOp cache(accessor, nn); std::vector<MaskType> nodeMasks; std::vector<std::unique_ptr<LeafT>> nodes; const ValueT& bg = tree.background(); const bool steal = iter > 1; for (size_t i = 0; i < iter; ++i) { if (i > 0) manager.rebuild(!threaded); // If the leaf count is zero, we can stop dilation const size_t leafCount = manager.leafCount(); if (leafCount == 0) return; // Copy the masks. This only resizes if necessary. As we're stealing/replacing
            // dense nodes, it's possible we don't need to re-allocate the cache. m.copyMasks(nodeMasks); // For each node, dilate the mask into itself and neighboring leaf nodes. // If the node was originally dense (all active), steal/replace it so // subsequent iterations are faster manager.foreach([&](auto& leaf, const size_t idx) { // original bit-mask of current leaf node const MaskType& oldMask = nodeMasks[idx]; const bool dense = oldMask.isOn(); cache.dilate(leaf, oldMask); if (!dense) return; // This node does not need to be visited again - replace or steal if (collapse) { // if collapse, replace this dense leaf with an active background tile accessor.addTile(1, leaf.origin(), bg, true); } else if (steal) { // otherwise, temporarily steal this node nodes.emplace_back( tree.template stealNode<LeafT>(leaf.origin(), zeroVal<ValueT>(), true)); } }, false); } if (nodes.empty()) return; // Add back all dense nodes for (auto& node : nodes) { accessor.addLeaf(node.release()); } };
689 Если (!threaded)
692   Объявляет — constexpr bool isMask = std::is_same<TreeType, MaskTreeT>::value;
693   Вызывает dilate(mManager, isMask && prune)
694   Если (!isMask && prune)
695     Вызывает tools::prune(mManager.tree(), zeroVal<typename TreeType::ValueType>(), threaded)
700 Иначе
708   Объявляет — std::vector<MaskLeafT*> array;
709   Объявляет — MaskTreeT* mask = getMaskTree(mManager.tree());
711   Если (!mask)
712     Объявляет — MaskTreeT topology;
713     Вызывает topology.topologyUnion(mManager.tree())
714     Вызывает array.reserve(mManager.leafCount())
715     Вызывает topology.stealNodes(array)
717   Иначе
717     Если (preserveMaskLeafNodes)
718       Записывает в mask значение nullptr
719       Вызывает array.resize(mManager.leafCount())
720       Вызывает tbb::parallel_for(mManager.getRange(), [&](const tbb::blocked_range<size_t>& r){ for (size_t idx = r.begin(); idx < r.end(); ++idx) { array[idx] = new MaskLeafT(mManager.leaf(idx)); } })
727     Иначе
728       Вызывает array.reserve(mManager.leafCount())
729       Вызывает mask->stealNodes(array)
733   Объявляет — const size_t numThreads = size_t(tbb::this_task_arena::max_concurrency());
734   Объявляет — const size_t subTreeSize = math::Max(size_t(1), array.size()/(2*numThreads));
737   Объявляет — tbb::enumerable_thread_specific<std::unique_ptr<MaskTreeT>> pool;
738   Объявляет — MaskLeafT** start = array.data();
739   Вызывает tbb::parallel_for(tbb::blocked_range<MaskLeafT**>(start, start + array.size(), subTreeSize), [&](const tbb::blocked_range<MaskLeafT**>& range) { std::unique_ptr<MaskTreeT> mask(new MaskTreeT); for (MaskLeafT** it = range.begin(); it != range.end(); ++it) mask->addLeaf(*it); tree::LeafManager<MaskTreeT> manager(*mask, range.begin(), range.end()); dilate(manager, prune); auto& subtree = pool.local(); if (!subtree) subtree = std::move(mask); else subtree->merge(*mask, MERGE_ACTIVE_STATES); })
750   Если (!pool.empty())
751     Объявляет — auto piter = pool.begin();
752     Объявляет — MaskTreeT& subtree = mask ? *mask : **piter++;
753     Цикл — for (; piter != pool.end(); ++piter)
753       Вызывает subtree.merge(**piter)
756     Если (prune)
756       Вызывает tools::prune(subtree, zeroVal<typename MaskTreeT::ValueType>(), threaded)
759     Если (!mask)
759       Вызывает mManager.tree().topologyUnion(subtree, /*preserve-active-tiles*/true)
764 Вызывает mManager.rebuild(!threaded)
```

<a id="sym-1873089"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::dilateVoxels::__anon38b561780802

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 626 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::dilateVoxels::__anon38b561780802(auto& manager, const bool collapse)
```

Лямбда AST · строки 626–685

```
626 Захват лямбды — [iter, nn, threaded]
628 Операция — using LeafManagerT = typename std::decay<decltype(manager)>::type;
629 Операция — using TreeT = typename LeafManagerT::TreeType;
630 Операция — using ValueT = typename TreeT::ValueType;
631 Операция — using LeafT = typename TreeT::LeafNodeType;
634 Объявляет — Morphology<TreeT> m(manager);
635 Вызывает m.setThreaded(threaded)
637 Объявляет — TreeT& tree = manager.tree();
638 Объявляет — tree::ValueAccessor<TreeT> accessor(tree);
641 Объявляет — typename Morphology<TreeT>::NodeMaskOp cache(accessor, nn);
642 Объявляет — std::vector<MaskType> nodeMasks;
643 Объявляет — std::vector<std::unique_ptr<LeafT>> nodes;
644 Объявляет — const ValueT& bg = tree.background();
645 Объявляет — const bool steal = iter > 1;
647 Цикл — for (size_t i = 0; i < iter; ++i)
648   Если (i > 0)
648     Вызывает manager.rebuild(!threaded)
650   Объявляет — const size_t leafCount = manager.leafCount();
651   Если (leafCount == 0)
651     Завершает вызов без значения
655   Вызывает m.copyMasks(nodeMasks)
660   Вызывает manager.foreach([&](auto& leaf, const size_t idx) { // original bit-mask of current leaf node const MaskType& oldMask = nodeMasks[idx]; const bool dense = oldMask.isOn(); cache.dilate(leaf, oldMask); if (!dense) return; // This node does not need to be visited again - replace or steal if (collapse) { // if collapse, replace this dense leaf with an active background tile accessor.addTile(1, leaf.origin(), bg, true); } else if (steal) { // otherwise, temporarily steal this node nodes.emplace_back( tree.template stealNode<LeafT>(leaf.origin(), zeroVal<ValueT>(), true)); } }, false)
680 Если (nodes.empty())
680   Завершает вызов без значения
682 Перебор — for (auto& node : nodes)
683   Вызывает accessor.addLeaf(node.release())
```

<a id="sym-1873090"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::dilateVoxels::__anon38b561780802::__anon38b561780902

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 660 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::dilateVoxels::__anon38b561780802::__anon38b561780902(auto& leaf, const size_t idx)
```

Лямбда AST · строки 660–677

```
660 Захват лямбды — [&]
662 Объявляет — const MaskType& oldMask = nodeMasks[idx];
663 Объявляет — const bool dense = oldMask.isOn();
664 Вызывает cache.dilate(leaf, oldMask)
665 Если (!dense)
665   Завершает вызов без значения
667 Если (collapse)
669   Вызывает accessor.addTile(1, leaf.origin(), bg, true)
671 Иначе
671   Если (steal)
673     Вызывает nodes.emplace_back( tree.template stealNode<LeafT>(leaf.origin(), zeroVal<ValueT>(), true))
```

<a id="sym-1873091"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::dilateVoxels::__anon38b561780a02

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 721 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::dilateVoxels::__anon38b561780a02(const tbb::blocked_range<size_t>& r)
```

Лямбда AST · строки 721–725

```
721 Захват лямбды — [&]
722 Цикл — for (size_t idx = r.begin(); idx < r.end(); ++idx)
723   Записывает в array[idx] значение new MaskLeafT(mManager.leaf(idx))
```

<a id="sym-1873092"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::dilateVoxels::__anon38b561780b02

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 740 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::dilateVoxels::__anon38b561780b02(const tbb::blocked_range<MaskLeafT**>& range)
```

Лямбда AST · строки 740–748

```
740 Захват лямбды — [&]
741 Объявляет — std::unique_ptr<MaskTreeT> mask(new MaskTreeT);
742 Цикл — for (MaskLeafT** it = range.begin(); it != range.end(); ++it)
742   Вызывает mask->addLeaf(*it)
743 Объявляет — tree::LeafManager<MaskTreeT> manager(*mask, range.begin(), range.end());
744 Вызывает dilate(manager, prune)
745 Объявляет — auto& subtree = pool.local();
746 Если (!subtree)
746   Записывает в subtree значение std::move(mask)
747 Иначе
747   Вызывает subtree->merge(*mask, MERGE_ACTIVE_STATES)
```

<a id="sym-1873093"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::erode6

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 770 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::erode6(MaskType & mask)
```

Границы Ctags · строки 770–784

```
772 Цикл — for (int x = 0; x < DIM; ++x)
773   Цикл — for (int y = 0, n = (x << LOG2DIM); y < DIM; ++y, ++n)
775     Если (Word& w = mask.template getWord<Word>(n))
777       Записывает в w значение Word(w & (Word(w<<1 | (this->template gather<0,0,-1>(1, n)>>(DIM-1))) & Word(w>>1 | (this->template gather<0,0, 1>(2, n)<<(DIM-1)))))
780       Записывает в w значение Word(w & this->gatherFacesXY(x, y, 0, n, 3))
```

<a id="sym-1873094"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::dilate6

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 788 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::dilate6(const MaskType & mask)
```

Границы Ctags · строки 788–812

```
790 Цикл — for (int x = 0; x < DIM; ++x )
791   Цикл — for (int y = 0, n = (x << LOG2DIM); y < DIM; ++y, ++n)
794     Если (const Word w = mask.template getWord<Word>(n))
796       Записывает в this->mWord значение Word(w | (w>>1) | (w<<1))
797       Вызывает this->scatter(0, n)
799       Если ( (this->mWord = Word(w<<(DIM-1))) )
800         Вызывает this->template scatter< 0, 0,-1>(1, n)
803       Если ( (this->mWord = Word(w>>(DIM-1))) )
804         Вызывает this->template scatter< 0, 0, 1>(2, n)
807       Записывает в this->mWord значение w
808       Вызывает this->scatterFacesXY(x, y, 0, n, 3)
```

<a id="sym-1873095"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::dilate18

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 816 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::dilate18(const MaskType & mask)
```

Границы Ctags · строки 816–848

```
819 Объявляет — const Coord origin = this->getOrigin();
820 Объявляет — const Coord orig_mz = origin.offsetBy(0, 0, -DIM);
821 Объявляет — const Coord orig_pz = origin.offsetBy(0, 0, DIM);
822 Цикл — for (int x = 0; x < DIM; ++x )
823   Цикл — for (int y = 0, n = (x << LOG2DIM); y < DIM; ++y, ++n)
824     Если (const Word w = mask.template getWord<Word>(n))
826       Записывает в this->mWord значение Word(w | (w>>1) | (w<<1))
827       Вызывает this->setOrigin(origin)
828       Вызывает this->scatter(0, n)
829       Вызывает this->scatterFacesXY(x, y, 0, n, 3)
830       Записывает в this->mWord значение w
831       Вызывает this->scatterEdgesXY(x, y, 0, n, 3)
833       Если ( (this->mWord = Word(w<<(DIM-1))) )
834         Вызывает this->setOrigin(origin)
835         Вызывает this->template scatter< 0, 0,-1>(1, n)
836         Вызывает this->setOrigin(orig_mz)
837         Вызывает this->scatterFacesXY(x, y, 1, n, 11)
839       Если ( (this->mWord = Word(w>>(DIM-1))) )
840         Вызывает this->setOrigin(origin)
841         Вызывает this->template scatter< 0, 0, 1>(2, n)
842         Вызывает this->setOrigin(orig_pz)
843         Вызывает this->scatterFacesXY(x, y, 2, n, 15)
```

<a id="sym-1873096"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::dilate26

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 853 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::dilate26(const MaskType & mask)
```

Границы Ctags · строки 853–886

```
856 Объявляет — const Coord origin = this->getOrigin();
857 Объявляет — const Coord orig_mz = origin.offsetBy(0, 0, -DIM);
858 Объявляет — const Coord orig_pz = origin.offsetBy(0, 0, DIM);
859 Цикл — for (int x = 0; x < DIM; ++x)
860   Цикл — for (int y = 0, n = (x << LOG2DIM); y < DIM; ++y, ++n)
861     Если (const Word w = mask.template getWord<Word>(n))
863       Записывает в this->mWord значение Word(w | (w>>1) | (w<<1))
864       Вызывает this->setOrigin(origin)
865       Вызывает this->scatter(0, n)
866       Вызывает this->scatterFacesXY(x, y, 0, n, 3)
867       Вызывает this->scatterEdgesXY(x, y, 0, n, 3)
869       Если ( (this->mWord = Word(w<<(DIM-1))) )
870         Вызывает this->setOrigin(origin)
871         Вызывает this->template scatter< 0, 0,-1>(1, n)
872         Вызывает this->setOrigin(orig_mz)
873         Вызывает this->scatterFacesXY(x, y, 1, n, 11)
874         Вызывает this->scatterEdgesXY(x, y, 1, n, 11)
876       Если ( (this->mWord = Word(w>>(DIM-1))) )
877         Вызывает this->setOrigin(origin)
878         Вызывает this->template scatter< 0, 0, 1>(2, n)
879         Вызывает this->setOrigin(orig_pz)
880         Вызывает this->scatterFacesXY(x, y, 2, n, 19)
881         Вызывает this->scatterEdgesXY(x, y, 2, n, 19)
```

<a id="sym-1873097"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::scatterFacesXY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 890 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::scatterFacesXY(int x,int y,int i1,int n,int i2)
```

Границы Ctags · строки 890–916

```
893 Если (x > 0)
894   Вызывает this->scatter(i1, n-DIM)
895 Иначе
896   Вызывает this->template scatter<-1, 0, 0>(i2, n)
899 Если (x < DIM-1)
900   Вызывает this->scatter(i1, n+DIM)
901 Иначе
902   Вызывает this->template scatter< 1, 0, 0>(i2+1, n)
905 Если (y > 0)
906   Вызывает this->scatter(i1, n-1)
907 Иначе
908   Вызывает this->template scatter< 0,-1, 0>(i2+2, n)
911 Если (y < DIM-1)
912   Вызывает this->scatter(i1, n+1)
913 Иначе
914   Вызывает this->template scatter< 0, 1, 0>(i2+3, n)
```

<a id="sym-1873098"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::scatterEdgesXY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 921 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::scatterEdgesXY(int x,int y,int i1,int n,int i2)
```

Границы Ctags · строки 921–969

```
923 Если (x > 0)
924   Если (y > 0)
925     Вызывает this->scatter(i1, n-DIM-1)
926   Иначе
927     Вызывает this->template scatter< 0,-1, 0>(i2+2, n-DIM)
929   Если (y < DIM-1)
930     Вызывает this->scatter(i1, n-DIM+1)
931   Иначе
932     Вызывает this->template scatter< 0, 1, 0>(i2+3, n-DIM)
934 Иначе
935   Если (y < DIM-1)
936     Вызывает this->template scatter<-1, 0, 0>(i2 , n+1)
937   Иначе
938     Вызывает this->template scatter<-1, 1, 0>(i2+7, n )
940   Если (y > 0)
941     Вызывает this->template scatter<-1, 0, 0>(i2 , n-1)
942   Иначе
943     Вызывает this->template scatter<-1,-1, 0>(i2+4, n )
946 Если (x < DIM-1)
947   Если (y > 0)
948     Вызывает this->scatter(i1, n+DIM-1)
949   Иначе
950     Вызывает this->template scatter< 0,-1, 0>(i2+2, n+DIM)
952   Если (y < DIM-1)
953     Вызывает this->scatter(i1, n+DIM+1)
954   Иначе
955     Вызывает this->template scatter< 0, 1, 0>(i2+3, n+DIM)
957 Иначе
958   Если (y > 0)
959     Вызывает this->template scatter< 1, 0, 0>(i2+1, n-1)
960   Иначе
961     Вызывает this->template scatter< 1,-1, 0>(i2+6, n )
963   Если (y < DIM-1)
964     Вызывает this->template scatter< 1, 0, 0>(i2+1, n+1)
965   Иначе
966     Вызывает this->template scatter< 1, 1, 0>(i2+5, n )
```

<a id="sym-1873099"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::gatherFacesXY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 974 · function

```
Morphology<TreeType>::NodeMaskOp::Word openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::gatherFacesXY(int x,int y,int i1,int n,int i2)
```

Границы Ctags · строки 974–997

```
977 Объявляет — Word w = x > 0 ? this->gather(i1, n - DIM) : this->template gather<-1,0,0>(i2, n);
982 Записывает в w значение Word(w & (x < DIM - 1 ? this->gather(i1, n + DIM) : this->template gather<1,0,0>(i2 + 1, n)))
987 Записывает в w значение Word(w & (y > 0 ? this->gather(i1, n - 1) : this->template gather<0,-1,0>(i2 + 2, n)))
992 Записывает в w значение Word(w & (y < DIM - 1 ? this->gather(i1, n + 1) : this->template gather<0,1,0>(i2+3, n)))
996 Возвращает w
```

<a id="sym-1873100"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::gatherEdgesXY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 1002 · function

```
Morphology<TreeType>::NodeMaskOp::Word openvdb::OPENVDB_VERSION_NAME::tools::morphology::Morphology::NodeMaskOp::gatherEdgesXY(int x,int y,int i1,int n,int i2)
```

Границы Ctags · строки 1002–1030

```
1004 Объявляет — Word w = ~Word(0);
1006 Если (x > 0)
1007   Обновляет w операцией &= с y > 0 ? this->gather(i1, n-DIM-1) : this->template gather< 0,-1, 0>(i2+2, n-DIM)
1009   Обновляет w операцией &= с y < DIM-1 ? this->gather(i1, n-DIM+1) : this->template gather< 0, 1, 0>(i2+3, n-DIM)
1011 Иначе
1012   Обновляет w операцией &= с y < DIM-1 ? this->template gather<-1, 0, 0>(i2 , n+1): this->template gather<-1, 1, 0>(i2+7, n )
1014   Обновляет w операцией &= с y > 0 ? this->template gather<-1, 0, 0>(i2 , n-1): this->template gather<-1,-1, 0>(i2+4, n )
1017 Если (x < DIM-1)
1018   Обновляет w операцией &= с y > 0 ? this->gather(i1, n+DIM-1) : this->template gather< 0,-1, 0>(i2+2, n+DIM)
1020   Обновляет w операцией &= с y < DIM-1 ? this->gather(i1, n+DIM+1) : this->template gather< 0, 1, 0>(i2+3, n+DIM)
1022 Иначе
1023   Обновляет w операцией &= с y > 0 ? this->template gather< 1, 0, 0>(i2+1, n-1): this->template gather< 1,-1, 0>(i2+6, n )
1025   Обновляет w операцией &= с y < DIM-1 ? this->template gather< 1, 0, 0>(i2+1, n+1): this->template gather< 1, 1, 0>(i2+5, n )
1029 Возвращает w
```

<a id="sym-1873101"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morph_internal::Adapter::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 1043 · function

```
TreeType & openvdb::OPENVDB_VERSION_NAME::tools::morph_internal::Adapter::get(T & tree)
```

Границы Ctags · строки 1043–1043

```
1043 Возвращает tree
```

<a id="sym-1873102"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morph_internal::Adapter::sync

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 1044 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::morph_internal::Adapter::sync(T &)
```

AST · строки 1044–1044

```
1044 Пустое тело функции.
```

<a id="sym-1873103"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morph_internal::Adapter::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 1049 · function

```
TreeType & openvdb::OPENVDB_VERSION_NAME::tools::morph_internal::Adapter::get(openvdb::tree::LeafManager<T> & M)
```

Возвращает результат M.tree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1049–1049

```
1049 Возвращает M.tree()
```

<a id="sym-1873104"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::morph_internal::Adapter::sync

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 1050 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::morph_internal::Adapter::sync(openvdb::tree::LeafManager<T> & M)
```

Передаёт управление M.rebuild без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1050–1050

```
1050 Вызывает M.rebuild()
```

<a id="sym-1873105"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::dilateActiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 1057 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::dilateActiveValues(TreeOrLeafManagerT & treeOrLeafM,const int iterations,const NearestNeighbors nn,const TilePolicy mode,const bool threaded)
```

AST · строки 1057–1130

```
1063 Операция — using AdapterT = morph_internal::Adapter<TreeOrLeafManagerT>;
1064 Операция — using TreeT = typename AdapterT::TreeType;
1065 Операция — using MaskT = typename TreeT::template ValueConverter<ValueMask>::Type;
1067 Если (iterations <= 0)
1067   Завершает вызов без значения
1069 Если (mode == IGNORE_TILES)
1070   Объявляет — morphology::Morphology<TreeT> morph(treeOrLeafM);
1071   Вызывает morph.setThreaded(threaded)
1073   Вызывает morph.dilateVoxels(static_cast<size_t>(iterations), nn, /*prune=*/false)
1074   Завершает вызов без значения
1080 Объявляет — auto& tree = AdapterT::get(treeOrLeafM);
1085 Объявляет — constexpr bool isMask = std::is_same<TreeT, MaskT>::value;
1087 Если (isMask || mode == EXPAND_TILES)
1088   Вызывает tree.voxelizeActiveTiles()
1089   Вызывает AdapterT::sync(treeOrLeafM)
1090   Объявляет — morphology::Morphology<TreeT> morph(treeOrLeafM);
1091   Вызывает morph.setThreaded(threaded)
1093   Если (mode == PRESERVE_TILES)
1094     Вызывает morph.dilateVoxels(static_cast<size_t>(iterations), nn, /*prune=*/true)
1096   Иначе
1097     Вызывает OPENVDB_ASSERT(mode == EXPAND_TILES)
1098     Вызывает morph.dilateVoxels(static_cast<size_t>(iterations), nn, /*prune=*/false)
1100   Завершает вызов без значения
1112 Вызывает OPENVDB_ASSERT(mode == PRESERVE_TILES)
1114 Объявляет — MaskT topology;
1115 Вызывает topology.topologyUnion(tree)
1116 Вызывает topology.voxelizeActiveTiles()
1118 Объявляет — morphology::Morphology<MaskT> morph(topology);
1119 Вызывает morph.setThreaded(threaded)
1120 Вызывает morph.dilateVoxels(static_cast<size_t>(iterations), nn, /*prune=*/true)
1122 Вызывает tree.topologyUnion(topology, /*preserve-tiles*/true)
1123 Вызывает topology.clear()
1128 Вызывает tools::prune(tree, zeroVal<typename TreeT::ValueType>(), threaded)
1129 Вызывает AdapterT::sync(treeOrLeafM)
```

<a id="sym-1873106"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::erodeActiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Morphology.h, строка 1134 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::erodeActiveValues(TreeOrLeafManagerT & treeOrLeafM,const int iterations,const NearestNeighbors nn,const TilePolicy mode,const bool threaded)
```

AST · строки 1134–1183

```
1140 Операция — using AdapterT = morph_internal::Adapter<TreeOrLeafManagerT>;
1141 Операция — using TreeT = typename AdapterT::TreeType;
1142 Операция — using MaskT = typename TreeT::template ValueConverter<ValueMask>::Type;
1144 Если (iterations <= 0)
1144   Завершает вызов без значения
1149 Если (mode == PRESERVE_TILES)
1150   Объявляет — auto& tree = AdapterT::get(treeOrLeafM);
1151   Объявляет — MaskT topology;
1152   Вызывает topology.topologyUnion(tree)
1153   Вызывает topology.voxelizeActiveTiles()
1156   Объявляет — morphology::Morphology<MaskT> morph(topology);
1157   Вызывает morph.setThreaded(threaded)
1158   Вызывает morph.erodeVoxels(static_cast<size_t>(iterations), nn, /*prune=*/false)
1163   Вызывает tools::prune(topology, zeroVal<typename MaskT::ValueType>(), threaded)
1164   Вызывает tree.topologyIntersection(topology)
1165   Вызывает AdapterT::sync(treeOrLeafM)
1166   Завершает вызов без значения
1169 Если (mode == EXPAND_TILES)
1172   Объявляет — auto& tree = AdapterT::get(treeOrLeafM);
1173   Если (tree.hasActiveTiles())
1174     Вызывает tree.voxelizeActiveTiles()
1175     Вызывает AdapterT::sync(treeOrLeafM)
1180 Объявляет — morphology::Morphology<TreeT> morph(treeOrLeafM);
1181 Вызывает morph.setThreaded(threaded)
1182 Вызывает morph.erodeVoxels(static_cast<size_t>(iterations), nn, /*prune=*/false)
```

<a id="sym-1873107"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::MultiResGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 82 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::MultiResGrid(size_t levels,ValueType background,double voxelSize=1.0)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873154)

Комментарий исходника

```
@brief Constructor of empty grids
@param levels The number of trees in this MultiResGrid
@param background Background value
@param voxelSize Size of a (uniform voxel). Defaults to one.
@note The multiple grids are all empty.
```

<a id="sym-1873108"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::MultiResGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 92 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::MultiResGrid(size_t levels,const Grid<TreeType> & grid,bool useInjection=false)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873155)

Комментарий исходника

```
@brief Given an initial high-resolution grid this constructor
generates all the coarser grids by means of restriction.
@param levels The number of trees in this MultiResGrid
@param grid High-resolution input grid
@param useInjection Use restriction by injection, vs
full-weighting. It defaults to false and should rarely be used.
@note This constructor will perform a deep copy of the input
grid and use it as the highest level grid.
```

<a id="sym-1873109"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::MultiResGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 102 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::MultiResGrid(size_t levels,GridPtr grid,bool useInjection=false)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873156)

Комментарий исходника

```
@brief Given an initial high-resolution grid this constructor
generates all the coarser grids by means of restriction.
@param levels The number of trees in this MultiResGrid
@param grid High-resolution input grid
@param useInjection Use restriction by injection, vs
full-weighting. It defaults to false and should rarely be used.
@note This constructor will steal the input grid and use it
as the highest level grid. On output the grid is empty.
```

<a id="sym-1873110"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::numLevels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 109 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::numLevels() const
```

Возвращает результат mTrees.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает mTrees.size()
```

<a id="sym-1873111"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::finestLevel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 112 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::finestLevel()
```

AST · строки 112–112

```
112 Возвращает 0
```

<a id="sym-1873112"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::coarsestLevel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 115 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::coarsestLevel() const
```

AST · строки 115–115

```
115 Возвращает mTrees.size()-1
```

<a id="sym-1873113"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 122 · prototype

```
TreeType & openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::tree(size_t level)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873157)

Комментарий исходника

```
@brief Return a reference to the tree at the specified level
@param level The level of the tree to be returned
@note Level 0 is by definition the finest tree.
```

<a id="sym-1873114"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::constTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 127 · prototype

```
const TreeType & openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::constTree(size_t level) const
```

[Разбор связанной реализации](symbols-1874.md#sym-1873158)

Комментарий исходника

```
@brief Return a const reference to the tree at the specified level
@param level The level of the tree to be returned
@note Level 0 is by definition the finest tree.
```

<a id="sym-1873115"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::treePtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 132 · prototype

```
TreePtr openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::treePtr(size_t level)
```

Комментарий исходника

```
@brief Return a shared pointer to the tree at the specified level
@param level The level of the tree to be returned
@note Level 0 is by definition the finest tree.
```

<a id="sym-1873116"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::constTreePtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 137 · prototype

```
ConstTreePtr openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::constTreePtr(size_t level) const
```

Комментарий исходника

```
@brief Return a const shared pointer to the tree at the specified level
@param level The level of the tree to be returned
@note Level 0 is by definition the finest tree.
```

<a id="sym-1873117"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::finestTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 140 · function

```
TreeType & openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::finestTree()
```

Границы Ctags · строки 140–140

```
140 Возвращает *mTrees.front()
```

<a id="sym-1873118"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::finestConstTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 143 · function

```
const TreeType & openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::finestConstTree() const
```

Границы Ctags · строки 143–143

```
143 Возвращает *mTrees.front()
```

<a id="sym-1873119"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::finestTreePtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 146 · function

```
TreePtr openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::finestTreePtr()
```

Возвращает результат mTrees.front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–146

```
146 Возвращает mTrees.front()
```

<a id="sym-1873120"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::finestConstTreePtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 149 · function

```
ConstTreePtr openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::finestConstTreePtr() const
```

Возвращает результат mTrees.front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает mTrees.front()
```

<a id="sym-1873121"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::coarsestTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 152 · function

```
TreeType & openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::coarsestTree()
```

Границы Ctags · строки 152–152

```
152 Возвращает *mTrees.back()
```

<a id="sym-1873122"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::coarsestConstTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 155 · function

```
const TreeType & openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::coarsestConstTree() const
```

Границы Ctags · строки 155–155

```
155 Возвращает *mTrees.back()
```

<a id="sym-1873123"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::coarsestTreePtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 158 · function

```
TreePtr openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::coarsestTreePtr()
```

Возвращает результат mTrees.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает mTrees.back()
```

<a id="sym-1873124"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::coarsestConstTreePtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 161 · function

```
ConstTreePtr openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::coarsestConstTreePtr() const
```

Возвращает результат mTrees.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает mTrees.back()
```

<a id="sym-1873125"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 168 · prototype

```
GridPtr openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::grid(size_t level)
```

Комментарий исходника

```
@brief Return a shared pointer to the grid at the specified integer level
@param level Integer level of the grid to be returned
@note Level 0 is by definition the finest grid.
```

<a id="sym-1873126"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 173 · prototype

```
ConstGridPtr openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::grid(size_t level) const
```

Комментарий исходника

```
@brief Return a const shared pointer to the grid at the specified level
@param level The level of the grid to be returned
@note Level 0 is by definition the finest grid.
```

<a id="sym-1873127"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::createGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 183 · prototype

```
GridPtr openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::createGrid(float level,size_t grainSize=1) const
```

Комментарий исходника

```
@brief Return a shared pointer to a new grid at the specified
floating-point level.
@param level Floating-point level of the grid to be returned
@param grainSize Grain size for the multi-threading
@details Interpolation of the specified order is performed
between the bracketing integer levels.
@note Level 0 is by definition the finest grid.
```

<a id="sym-1873128"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::grids

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 188 · prototype

```
GridPtrVecPtr openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::grids()
```

[Разбор связанной реализации](symbols-1874.md#sym-1873164)

Комментарий исходника

```
@brief Return a shared pointer to a vector of all the base
grids in this instance of the MultiResGrid.
@brief This method is useful for I/O
```

<a id="sym-1873129"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::grids

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 193 · prototype

```
GridCPtrVecPtr openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::grids() const
```

[Разбор связанной реализации](symbols-1874.md#sym-1873165)

Комментарий исходника

```
@brief Return a const shared pointer to a vector of all the base
grids in this instance of the MultiResGrid.
@brief This method is useful for I/O
```

<a id="sym-1873130"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::transform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 203 · function

```
math::Transform & openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::transform()
```

Границы Ctags · строки 203–203

```
203 Возвращает *mTransform
```

<a id="sym-1873131"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::transform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 204 · function

```
const math::Transform & openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::transform() const
```

Границы Ctags · строки 204–204

```
204 Возвращает *mTransform
```

<a id="sym-1873132"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::constTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 205 · function

```
const math::Transform & openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::constTransform() const
```

Границы Ctags · строки 205–205

```
205 Возвращает *mTransform
```

<a id="sym-1873133"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::xyz

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 213 · prototype

```
Vec3R openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::xyz(const Coord & in_ijk,size_t in_level,size_t out_level)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873166)

Комментарий исходника

```
@{
@brief Return the floating-point index coordinate at out_level given
the index coordinate in_xyz at in_level.
```

<a id="sym-1873134"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::xyz

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 214 · prototype

```
Vec3R openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::xyz(const Vec3R & in_xyz,size_t in_level,size_t out_level)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873167)

<a id="sym-1873135"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::xyz

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 215 · prototype

```
Vec3R openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::xyz(const Vec3R & in_xyz,double in_level,double out_level)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873168)

<a id="sym-1873136"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::sampleValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 233 · prototype

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::sampleValue(const Coord & in_ijk,size_t in_level,size_t out_level) const
```

[Разбор связанной реализации](symbols-1874.md#sym-1873169)

Комментарий исходника

```
@{
@brief Return the value at the specified  coordinate position using
interpolation of the specified order into the tree at the out_level.

@details First in_ijk is mapped from index space at in_level to
out_level, and then a value is interpolated from the tree at out_level.

@param in_ijk Index coordinate position relative to tree at in_level
@param in_level Integer level of the input coordinate in_ijk
@param out_level Integer level of the interpolated value
```

<a id="sym-1873137"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::sampleValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 235 · prototype

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::sampleValue(const Vec3R & in_ijk,size_t in_level,size_t out_level) const
```

[Разбор связанной реализации](symbols-1874.md#sym-1873170)

<a id="sym-1873138"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::sampleValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 245 · prototype

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::sampleValue(const Coord & ijk,double level) const
```

[Разбор связанной реализации](symbols-1874.md#sym-1873171)

Комментарий исходника

```
@brief Return the value at the specified integer coordinate position
and level using interpolation of the specified order.
@param ijk Integer coordinate position relative to the highest level (=0) grid
@param level Floating-point level from which to interpolate the value.
@brief Non-integer values of the level will use linear-interpolation
between the neighboring integer levels.
```

<a id="sym-1873139"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::sampleValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 255 · prototype

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::sampleValue(const Vec3R & xyz,double level) const
```

[Разбор связанной реализации](symbols-1874.md#sym-1873172)

Комментарий исходника

```
@brief Return the value at the specified floating-point coordinate position
and level using interpolation of the specified order.
@param xyz Floating-point coordinate position relative to the highest level grid
@param level Floating-point level from which to interpolate
the value.
@brief Non-integer values of the level will use linear-interpolation
between the neighboring integer levels.
```

<a id="sym-1873140"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::prolongateVoxel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 265 · prototype

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::prolongateVoxel(const Coord & coords,const size_t level) const
```

[Разбор связанной реализации](symbols-1874.md#sym-1873173)

Комментарий исходника

```
@brief Return the value at coordinate location in @a level tree
from the coarser tree at @a level+1 using trilinear interpolation
@param coords input coords relative to the fine tree at level
@param level The fine level to receive values from the coarser
level-1
@note Prolongation means to interpolation from coarse -> fine
```

<a id="sym-1873141"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::prolongateActiveVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 271 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::prolongateActiveVoxels(size_t destlevel,size_t grainSize=1)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873174)

Комментарий исходника

```
(coarse->fine) Populates all the active voxel values in a fine (@a level) tree
from the coarse (@a level+1) tree using linear interpolation
This transforms multiple values of the tree in parallel
```

<a id="sym-1873142"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::restrictVoxel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 279 · prototype

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::restrictVoxel(Coord ijk,const size_t level,bool useInjection=false) const
```

[Разбор связанной реализации](symbols-1874.md#sym-1873175)

Комментарий исходника

```
Populate a coordinate location in @a level (coarse) tree
from the @a level-1 (fine) tree using trilinear interpolation
input coords are relative to the mTree[level] (coarse)
@note Restriction means remapping from fine -> coarse
```

<a id="sym-1873143"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::restrictActiveVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 287 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::restrictActiveVoxels(size_t destlevel,size_t grainSize=1)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873176)

Комментарий исходника

```
(fine->coarse) Populates all the active voxel values in the coarse (@a level) tree
from the fine (@a level-1) tree using trilinear interpolation.
For cell-centered data, this is equivalent to an average
For vertex-centered data this is equivalent to transferring the data
from the fine vertex directly above the coarse vertex.
This transforms multiple values of the tree in parallel
```

<a id="sym-1873144"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::print

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 290 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::print(std::ostream &=std::cout,int verboseLevel=1) const
```

[Разбор связанной реализации](symbols-1874.md#sym-1873177)

Комментарий исходника

```
Output a human-readable description of this MultiResGrid
```

<a id="sym-1873145"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::getName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 293 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::getName() const
```

AST · строки 293–297

```
295 Если (Metadata::ConstPtr meta = (*this)[GridBase::META_GRID_NAME])
295   Возвращает meta->str()
296 Возвращает ""
```

<a id="sym-1873146"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::setName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 300 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::setName(const std::string & name)
```

AST · строки 300–304

```
302 Вызывает this->removeMeta(GridBase::META_GRID_NAME)
303 Вызывает this->insertMeta(GridBase::META_GRID_NAME, StringMetadata(name))
```

<a id="sym-1873147"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::getGridClass

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 307 · function

```
GridClass openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::getGridClass() const
```

AST · строки 307–312

```
309 Объявляет — typename StringMetadata::ConstPtr s = this->getMetadata<StringMetadata>(GridBase::META_GRID_CLASS);
311 Возвращает s ? GridBase::stringToGridClass(s->value()) : GRID_UNKNOWN
```

<a id="sym-1873148"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::setGridClass

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 315 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::setGridClass(GridClass cls)
```

AST · строки 315–318

```
317 Вызывает this->insertMeta(GridBase::META_GRID_CLASS, StringMetadata(GridBase::gridClassToString(cls)))
```

<a id="sym-1873149"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::clearGridClass

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 321 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::clearGridClass()
```

Передаёт управление this->removeMeta с аргументами GridBase::META_GRID_CLASS. Сам вызов записан как отдельная инструкция.

AST · строки 321–321

```
321 Вызывает this->removeMeta(GridBase::META_GRID_CLASS)
```

<a id="sym-1873150"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::MultiResGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 325 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::MultiResGrid(const MultiResGrid & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1873151"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 326 · prototype

```
MultiResGrid & openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::operator =(const MultiResGrid & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1873152"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::topDownRestrict

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 332 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::topDownRestrict(bool useInjection)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873179)

<a id="sym-1873153"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::initMeta

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 334 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::initMeta()
```

[Разбор связанной реализации](symbols-1874.md#sym-1873178)

<a id="sym-1873154"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::MultiResGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 361 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::MultiResGrid(size_t levels,ValueType background,double voxelSize)
```

AST · строки 361–367

```
362 Инициализирует — : mTrees(levels) , mTransform(math::Transform::createLinearTransform( voxelSize ))
365 Вызывает this->initMeta()
366 Цикл — for (size_t i=0; i<levels; ++i)
366   Записывает в mTrees[i] значение TreePtr(new TreeType(background))
```

<a id="sym-1873155"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::MultiResGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 371 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::MultiResGrid(size_t levels,const Grid<TreeType> & grid,bool useInjection)
```

AST · строки 371–380

```
372 Инициализирует — : MetaMap(grid) , mTrees(levels) , mTransform( grid.transform().copy() )
376 Вызывает this->initMeta()
377 Вызывает mTrees[0].reset( new TreeType( grid.tree() ) )
378 Вызывает mTrees[0]->voxelizeActiveTiles()
379 Вызывает this->topDownRestrict(useInjection)
```

<a id="sym-1873156"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::MultiResGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 384 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::MultiResGrid(size_t levels,GridPtr grid,bool useInjection)
```

AST · строки 384–394

```
385 Инициализирует — : MetaMap(*grid) , mTrees(levels) , mTransform( grid->transform().copy() )
389 Вызывает this->initMeta()
390 Записывает в mTrees[0] значение grid->treePtr()
391 Вызывает mTrees[0]->voxelizeActiveTiles()
392 Вызывает grid->newTree()
393 Вызывает this->topDownRestrict(useInjection)
```

<a id="sym-1873157"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 398 · function

```
TreeType & openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::tree(size_t level)
```

AST · строки 398–402

```
400 Вызывает OPENVDB_ASSERT( level < mTrees.size() )
401 Возвращает *mTrees[level]
```

<a id="sym-1873158"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::constTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 406 · function

```
const TreeType & openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::constTree(size_t level) const
```

AST · строки 406–410

```
408 Вызывает OPENVDB_ASSERT( level < mTrees.size() )
409 Возвращает *mTrees[level]
```

<a id="sym-1873159"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::treePtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 414 · function

```
TreeType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::treePtr(size_t level)
```

AST · строки 414–418

```
416 Вызывает OPENVDB_ASSERT( level < mTrees.size() )
417 Возвращает mTrees[level]
```

<a id="sym-1873160"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::constTreePtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 422 · function

```
TreeType::ConstPtr openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::constTreePtr(size_t level) const
```

AST · строки 422–426

```
424 Вызывает OPENVDB_ASSERT( level < mTrees.size() )
425 Возвращает mTrees[level]
```

<a id="sym-1873161"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 430 · function

```
Grid<TreeType>::Ptr openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::grid(size_t level)
```

AST · строки 430–442

```
432 Объявляет — typename Grid<TreeType>::Ptr grid = Grid<TreeType>::create(this->treePtr(level));
433 Объявляет — math::Transform::Ptr xform = mTransform->copy();
434 Если (level>0)
434   Вызывает xform->preScale( Real(1 << level) )
435 Вызывает grid->setTransform( xform )
436 Вызывает grid->insertMeta( *this->copyMeta() )
437 Вызывает grid->insertMeta( "MultiResGrid_Level", Int64Metadata(level))
438 Объявляет — std::stringstream ss;
439 Операция — ss << this->getName() << "_level_" << level
440 Вызывает grid->setName( ss.str() )
441 Возвращает grid
```

<a id="sym-1873162"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 446 · function

```
Grid<TreeType>::ConstPtr openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::grid(size_t level) const
```

AST · строки 446–449

```
448 Возвращает const_cast<MultiResGrid*>(this)->grid(level)
```

<a id="sym-1873163"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::createGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 454 · function

```
Grid<TreeType>::Ptr openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::createGrid(float level,size_t grainSize) const
```

AST · строки 454–479

```
456 Вызывает OPENVDB_ASSERT( level >= 0.0f && level <= float(mTrees.size()-1) )
458 Объявляет — typename Grid<TreeType>::Ptr grid(new Grid<TreeType>(this->constTree(0).background()));
459 Объявляет — math::Transform::Ptr xform = mTransform->copy();
460 Вызывает xform->preScale( math::Pow(2.0f, level) )
461 Вызывает grid->setTransform( xform )
462 Вызывает grid->insertMeta( *(this->copyMeta()) )
463 Вызывает grid->insertMeta( "MultiResGrid_Level", FloatMetadata(level) )
464 Объявляет — std::stringstream ss;
465 Операция — ss << this->getName() << "_level_" << level
466 Вызывает grid->setName( ss.str() )
468 Если ( size_t(floorf(level)) == size_t(ceilf(level)) )
469   Вызывает grid->setTree( this->constTree( size_t(floorf(level))).copy() )
470 Иначе
471   Объявляет — FractionOp<Order> tmp(*this, grid->tree(), level, grainSize);
472   Если ( grid->getGridClass() == GRID_LEVEL_SET )
473     Вызывает signedFloodFill( grid->tree() )
474     Вызывает pruneLevelSet( grid->tree() )
478 Возвращает grid
```

<a id="sym-1873164"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::grids

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 483 · function

```
GridPtrVecPtr openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::grids()
```

AST · строки 483–488

```
485 Объявляет — GridPtrVecPtr grids( new GridPtrVec );
486 Цикл — for (size_t level=0; level<mTrees.size(); ++level)
486   Вызывает grids->push_back(this->grid(level))
487 Возвращает grids
```

<a id="sym-1873165"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::grids

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 492 · function

```
GridCPtrVecPtr openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::grids() const
```

AST · строки 492–497

```
494 Объявляет — GridCPtrVecPtr grids( new GridCPtrVec );
495 Цикл — for (size_t level=0; level<mTrees.size(); ++level)
495   Вызывает grids->push_back(this->grid(level))
496 Возвращает grids
```

<a id="sym-1873166"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::xyz

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 501 · function

```
Vec3R openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::xyz(const Coord & in_ijk,size_t in_level,size_t out_level)
```

AST · строки 501–504

```
503 Возвращает Vec3R( in_ijk.data() ) * Real(1 << in_level) / Real(1 << out_level)
```

<a id="sym-1873167"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::xyz

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 508 · function

```
Vec3R openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::xyz(const Vec3R & in_xyz,size_t in_level,size_t out_level)
```

AST · строки 508–511

```
510 Возвращает in_xyz * Real(1 << in_level) / Real(1 << out_level)
```

<a id="sym-1873168"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::xyz

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 515 · function

```
Vec3R openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::xyz(const Vec3R & in_xyz,double in_level,double out_level)
```

AST · строки 515–519

```
517 Возвращает in_xyz * math::Pow(2.0, in_level - out_level)
```

<a id="sym-1873169"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::sampleValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 524 · function

```
TreeType::ValueType openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::sampleValue(const Coord & in_ijk,size_t in_level,size_t out_level) const
```

AST · строки 524–530

```
526 Вызывает OPENVDB_ASSERT( in_level < mTrees.size() )
527 Вызывает OPENVDB_ASSERT( out_level < mTrees.size() )
528 Объявляет — const ConstAccessor acc(*mTrees[out_level]);
529 Возвращает tools::Sampler<Order>::sample( acc, this->xyz(in_ijk, in_level, out_level) )
```

<a id="sym-1873170"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::sampleValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 535 · function

```
TreeType::ValueType openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::sampleValue(const Vec3R & in_xyz,size_t in_level,size_t out_level) const
```

AST · строки 535–541

```
537 Вызывает OPENVDB_ASSERT( in_level < mTrees.size() )
538 Вызывает OPENVDB_ASSERT( out_level < mTrees.size() )
539 Объявляет — const ConstAccessor acc(*mTrees[out_level]);
540 Возвращает tools::Sampler<Order>::sample( acc, this->xyz(in_xyz, in_level, out_level) )
```

<a id="sym-1873171"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::sampleValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 546 · function

```
TreeType::ValueType openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::sampleValue(const Coord & ijk,double level) const
```

AST с фрагментами · строки 546–558

```
548 Вызывает OPENVDB_ASSERT( level >= 0.0 && level <= double(mTrees.size()-1) )
549 Объявляет — const size_t level0 = size_t(floor(level)), level1 = size_t(ceil(level));
550 Объявляет — const ValueType v0 = this->template sampleValue<Order>( ijk, 0, level0 );
551 Если ( level0 == level1 )
551   Возвращает v0
552 Вызывает OPENVDB_ASSERT( level1 - level0 == 1 )
553 Объявляет — const ValueType v1 = this->template sampleValue<Order>( ijk, 0, level1 );
554 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN const ValueType a = ValueType(level1 - level);
556 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_END return a * v0
557 Операция — + (ValueType(1) - a) * v1
```

<a id="sym-1873172"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::sampleValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 563 · function

```
TreeType::ValueType openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::sampleValue(const Vec3R & xyz,double level) const
```

AST с фрагментами · строки 563–575

```
565 Вызывает OPENVDB_ASSERT( level >= 0.0 && level <= double(mTrees.size()-1) )
566 Объявляет — const size_t level0 = size_t(floor(level)), level1 = size_t(ceil(level));
567 Объявляет — const ValueType v0 = this->template sampleValue<Order>( xyz, 0, level0 );
568 Если ( level0 == level1 )
568   Возвращает v0
569 Вызывает OPENVDB_ASSERT( level1 - level0 == 1 )
570 Объявляет — const ValueType v1 = this->template sampleValue<Order>( xyz, 0, level1 );
571 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN const ValueType a = ValueType(level1 - level);
573 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_END return a * v0
574 Операция — + (ValueType(1) - a) * v1
```

<a id="sym-1873173"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::prolongateVoxel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 579 · function

```
TreeType::ValueType openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::prolongateVoxel(const Coord & ijk,const size_t level) const
```

AST · строки 579–584

```
581 Вызывает OPENVDB_ASSERT( level+1 < mTrees.size() )
582 Объявляет — const ConstAccessor acc(*mTrees[level + 1]);
583 Возвращает ProlongateOp::run(ijk, acc)
```

<a id="sym-1873174"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::prolongateActiveVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 588 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::prolongateActiveVoxels(size_t destlevel,size_t grainSize)
```

AST · строки 588–594

```
590 Вызывает OPENVDB_ASSERT( destlevel < mTrees.size()-1 )
591 Объявляет — TreeType &fineTree = *mTrees[ destlevel ];
592 Объявляет — const TreeType &coarseTree = *mTrees[ destlevel+1 ];
593 Объявляет — CookOp<ProlongateOp> tmp( coarseTree, fineTree, grainSize );
```

<a id="sym-1873175"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::restrictVoxel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 598 · function

```
TreeType::ValueType openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::restrictVoxel(Coord ijk,const size_t destlevel,bool useInjection) const
```

AST · строки 598–605

```
600 Вызывает OPENVDB_ASSERT( destlevel > 0 && destlevel < mTrees.size() )
601 Объявляет — const TreeType &fineTree = *mTrees[ destlevel-1 ];
602 Если ( useInjection )
602   Возвращает fineTree.getValue(ijk<<1)
603 Объявляет — const ConstAccessor acc( fineTree );
604 Возвращает RestrictOp::run( ijk, acc)
```

<a id="sym-1873176"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::restrictActiveVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 609 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::restrictActiveVoxels(size_t destlevel,size_t grainSize)
```

AST · строки 609–615

```
611 Вызывает OPENVDB_ASSERT( destlevel > 0 && destlevel < mTrees.size() )
612 Объявляет — const TreeType &fineTree = *mTrees[ destlevel-1 ];
613 Объявляет — TreeType &coarseTree = *mTrees[ destlevel ];
614 Объявляет — CookOp<RestrictOp> tmp( fineTree, coarseTree, grainSize );
```

<a id="sym-1873177"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::print

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 619 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::print(std::ostream & os,int verboseLevel) const
```

AST · строки 619–642

```
621 Операция — os << "MultiResGrid with " << mTrees.size() << " levels\n"
622 Цикл — for (size_t i=0; i<mTrees.size(); ++i)
623   Операция — os << "Level " << i << ": "
624   Вызывает mTrees[i]->print(os, verboseLevel)
627 Если ( MetaMap::metaCount() > 0)
628   Операция — os << "Additional metadata:" << std::endl
629   Цикл — for (ConstMetaIterator it = beginMeta(), end = endMeta(); it != end; ++it)
630     Операция — os << "  " << it->first
631     Если (it->second)
632       Объявляет — const std::string value = it->second->str();
633       Если (!value.empty())
633         Операция — os << ": " << value
635     Операция — os << "\n"
639 Операция — os << "Transform:" << std::endl
640 Вызывает transform().print(os, /*indent=*/"  ")
641 Операция — os << std::endl
```

<a id="sym-1873178"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::initMeta

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 646 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::initMeta()
```

AST · строки 646–653

```
648 Объявляет — const size_t levels = this->numLevels();
649 Если (levels < 2)
650   Вызывает OPENVDB_THROW(ValueError, "MultiResGrid: at least two levels are required")
652 Вызывает this->insertMeta("MultiResGrid_Levels", Int64Metadata( levels ) )
```

<a id="sym-1873179"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::topDownRestrict

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 657 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::topDownRestrict(bool useInjection)
```

AST · строки 657–679

```
659 Объявляет — const bool isLevelSet = this->getGridClass() == GRID_LEVEL_SET;
660 Цикл — for (size_t n=1; n<mTrees.size(); ++n)
661   Объявляет — const TreeType &fineTree = *mTrees[n-1];
662   Записывает в mTrees[n] значение TreePtr(new TreeType( fineTree.background() ) )
663   Объявляет — TreeType &coarseTree = *mTrees[n];
664   Если (useInjection)
665     Цикл — for (ValueOnCIter it = fineTree.cbeginValueOn(); it; ++it)
666       Объявляет — const Coord ijk = it.getCoord();
667       Если ( (ijk[0] & 1) || (ijk[1] & 1) || (ijk[2] & 1) )
667         Переходит к следующей итерации — continue;
668       Вызывает coarseTree.setValue( ijk >> 1, *it )
670   Иначе
671     Объявляет — MaskOp tmp(fineTree, coarseTree, 128);
672     Вызывает this->restrictActiveVoxels(n, 64)
674   Если ( isLevelSet )
675     Вызывает tools::signedFloodFill( coarseTree )
676     Вызывает tools::pruneLevelSet( coarseTree )
```

<a id="sym-1873180"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::MaskOp::MaskOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 690 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::MaskOp::MaskOp(const TreeType & fineTree,TreeType & coarseTree,size_t grainSize=1)
```

AST · строки 690–709

```
691 Инициализирует — : mPool(new PoolType( coarseTree ) )
693 Вызывает OPENVDB_ASSERT( coarseTree.empty() )
696 Объявляет — MaskT mask(fineTree, false, true, TopologyCopy() );
699 Вызывает tools::dilateActiveValues(mask, 1, NN_FACE_EDGE_VERTEX, EXPAND_TILES)
702 Объявляет — ManagerT leafs( mask );
703 Вызывает tbb::parallel_for(leafs.leafRange( grainSize ), *this)
706 Операция — using IterT = typename PoolType::const_iterator;
707 Цикл — for (IterT it=mPool->begin(); it!=mPool->end(); ++it)
707   Вызывает coarseTree.topologyUnion( *it )
708 Операция — delete mPool
```

<a id="sym-1873181"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::MaskOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 710 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::MaskOp::operator ()(const RangeT & range) const
```

AST · строки 710–720

```
712 Объявляет — Accessor coarseAcc( mPool->local() );
713 Цикл — for (typename RangeT::Iterator leafIter = range.begin(); leafIter; ++leafIter)
714   Цикл — for (VoxelIterT voxelIter = leafIter->cbeginValueOn(); voxelIter; ++voxelIter)
715     Объявляет — Coord ijk = voxelIter.getCoord();
716     Если ( (ijk[2] & 1) || (ijk[1] & 1) || (ijk[0] & 1) )
716       Переходит к следующей итерации — continue;
717     Вызывает coarseAcc.setValueOn( ijk >> 1 )
```

<a id="sym-1873182"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::FractionOp::FractionOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 736 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::FractionOp::FractionOp(const MultiResGrid & parent,TreeType & midTree,float level,size_t grainSize=1)
```

AST · строки 736–768

```
740 Инициализирует — : mLevel( level ) , mPool(nullptr) , mTree0( &*(parent.mTrees[size_t(floorf(level))]) )//high-resolution , mTree1( &*(parent.mTrees[size_t(ceilf(level))]) )
745 Вызывает OPENVDB_ASSERT( midTree.empty() )
746 Вызывает OPENVDB_ASSERT( mTree0 != mTree1 )
749 Объявляет — MaskT examplar( false );
750 Записывает в mPool значение new PoolType( examplar )
753 Объявляет — tree::LeafManager<const TreeType> manager( *mTree1 );
754 Вызывает tbb::parallel_for( manager.leafRange(grainSize), *this )
758 Вызывает tbb::parallel_for(tbb::blocked_range<PoolIterT>(mPool->begin(),mPool->end(),1), *this)
761 Цикл — for (PoolIterT it=mPool->begin(); it!=mPool->end(); ++it)
761   Вызывает midTree.topologyUnion( *it )
762 Операция — delete mPool
765 Объявляет — Manager2 manager( midTree );
766 Вызывает tbb::parallel_for(manager.leafRange(grainSize), *this)
```

<a id="sym-1873183"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::FractionOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 769 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::FractionOp::operator ()(const Range1 & range) const
```

AST с фрагментами · строки 769–797

```
771 Операция — using VoxelIter = typename Manager1::LeafNodeType::ValueOnCIter;
780 Объявляет — const float scale = math::Pow(2.0f, 1.0f - math::FractionalPart(mLevel));
781 Объявляет — tree::ValueAccessor<MaskT, false> acc( mPool->local() );
782 Цикл — for (typename Range1::Iterator leafIter = range.begin(); leafIter; ++leafIter)
783   Цикл — for (VoxelIter voxelIter = leafIter->cbeginValueOn(); voxelIter; ++voxelIter)
784     Объявляет — Coord ijk = voxelIter.getCoord();
785     Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN const auto value0 = ijk[0] * scale;
787     Объявляет — const auto value1 = ijk[1] * scale;
788     Объявляет — const auto value2 = ijk[2] * scale;
789     Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_END ijk[0] = int(math::Round(value0));
791     Записывает в ijk[1] значение int(math::Round(value1))
792     Записывает в ijk[2] значение int(math::Round(value2))
794     Вызывает acc.setValueOn( ijk )
```

<a id="sym-1873184"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::FractionOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 798 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::FractionOp::operator ()(const tbb::blocked_range<PoolIterT> & range) const
```

AST · строки 798–803

```
800 Цикл — for (PoolIterT it=range.begin(); it!=range.end(); ++it)
801   Вызывает tools::dilateActiveValues(*it, 1, tools::NN_FACE_EDGE_VERTEX, tools::IGNORE_TILES)
```

<a id="sym-1873185"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::FractionOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 804 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::FractionOp::operator ()(const Range2 & r) const
```

AST с фрагментами · строки 804–835

```
806 Операция — using VoxelIter = typename TreeType::LeafNodeType::ValueOnIter;
819 Объявляет — const float b = math::FractionalPart(mLevel), a = 1.0f - b;
820 Объявляет — const float scale0 = math::Pow( 2.0f, b );
821 Объявляет — const float scale1 = math::Pow( 2.0f,-a );
822 Объявляет — ConstAccessor acc0( *mTree0 ), acc1( *mTree1 );
823 Цикл — for (typename Range2::Iterator leafIter = r.begin(); leafIter; ++leafIter)
824   Цикл — for (VoxelIter voxelIter = leafIter->beginValueOn(); voxelIter; ++voxelIter)
825     Объявляет — const Vec3R xyz = Vec3R( voxelIter.getCoord().data() );
826     Объявляет — const ValueType v0 = tools::Sampler<Order>::sample( acc0, xyz * scale0 );
827     Объявляет — const ValueType v1 = tools::Sampler<Order>::sample( acc1, xyz * scale1 );
828     Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN const auto value0 = a*v0;
830     Объявляет — const auto value1 = b*v1;
831     Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_END voxelIter.setValue( ValueType(value0 + value1) );
```

<a id="sym-1873186"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::CookOp::CookOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 849 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::CookOp::CookOp(const TreeType & srcTree,TreeType & dstTree,size_t grainSize)
```

AST · строки 849–853

```
849 Инициализирует — : acc(srcTree)
851 Объявляет — ManagerT leafs(dstTree);
852 Вызывает tbb::parallel_for(leafs.leafRange(grainSize), *this)
```

<a id="sym-1873187"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::CookOp::CookOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 854 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::CookOp::CookOp(const CookOp & other)
```

AST · строки 854–854

```
854 Инициализирует — : acc(other.acc.tree())
854 Пустое тело функции.
```

<a id="sym-1873188"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::CookOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 856 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::CookOp::operator ()(const RangeT & range) const
```

AST · строки 856–864

```
858 Цикл — for (auto leafIt = range.begin(); leafIt; ++leafIt)
859   Объявляет — auto& phi = leafIt.buffer(0);
860   Цикл — for (auto voxelIt = leafIt->beginValueOn(); voxelIt; ++voxelIt)
861     Вызывает phi.setValue(voxelIt.pos(), OperatorType::run(voxelIt.getCoord(), acc))
```

<a id="sym-1873189"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::RestrictOp::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 876 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::RestrictOp::run(Coord ijk,const ConstAccessor & acc)
```

AST · строки 876–900

```
878 Обновляет ijk операцией <<= с 1
880 Объявляет — ValueType v = 8*acc.getValue(ijk);
882 Обновляет v операцией += с 4*(acc.getValue(ijk.offsetBy(-1, 0, 0)) + acc.getValue(ijk.offsetBy( 1, 0, 0)) +// x acc.getValue(ijk.offsetBy( 0,-1, 0)) + acc.getValue(ijk.offsetBy( 0, 1, 0)) +// y acc.getValue(ijk.offsetBy( 0, 0,-1)) + acc.getValue(ijk.offsetBy( 0, 0, 1)))
886 Обновляет v операцией += с 2*(acc.getValue(ijk.offsetBy(-1,-1, 0)) + acc.getValue(ijk.offsetBy(-1, 1, 0)) +// xy acc.getValue(ijk.offsetBy( 1,-1, 0)) + acc.getValue(ijk.offsetBy( 1, 1, 0)) +// xy acc.getValue(ijk.offsetBy(-1, 0,-1)) + acc.getValue(ijk.offsetBy(-1, 0, 1)) +// xz acc.getValue(ijk.offsetBy( 1, 0,-1)) + acc.getValue(ijk.offsetBy( 1, 0, 1)) +// xz acc.getValue(ijk.offsetBy( 0,-1,-1)) + acc.getValue(ijk.offsetBy( 0,-1, 1)) +// yz acc.getValue(ijk.offsetBy( 0, 1,-1)) + acc.getValue(ijk.offsetBy( 0, 1, 1)))
893 Цикл — for (int i=-1; i<=1; i+=2)
894   Цикл — for (int j=-1; j<=1; j+=2)
895     Цикл — for (int k=-1; k<=1; k+=2)
895       Обновляет v операцией += с acc.getValue(ijk.offsetBy(i,j,k))
898 Обновляет v операцией *= с ValueType(1.0f/64.0f)
899 Возвращает v
```

<a id="sym-1873190"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::ProlongateOp::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/MultiResGrid.h, строка 909 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::MultiResGrid::ProlongateOp::run(const Coord & ijk,const ConstAccessor & acc)
```

AST · строки 909–947

```
911 Выбор ветви — switch ( (ijk[0] & 1) | ((ijk[1] & 1) << 1) | ((ijk[2] & 1) << 2) )
912   Ветка 0
913     Возвращает acc.getValue(ijk>>1)
914   Ветка 1
915     Возвращает ValueType(0.5)*(acc.getValue(ijk.offsetBy(-1,0,0)>>1) + acc.getValue(ijk.offsetBy( 1,0,0)>>1))
917   Ветка 2
918     Возвращает ValueType(0.5)*(acc.getValue(ijk.offsetBy(0,-1,0)>>1) + acc.getValue(ijk.offsetBy(0, 1,0)>>1))
920   Ветка 3
921     Возвращает ValueType(0.25)*(acc.getValue(ijk.offsetBy(-1,-1,0)>>1) + acc.getValue(ijk.offsetBy(-1, 1,0)>>1) + acc.getValue(ijk.offsetBy( 1,-1,0)>>1) + acc.getValue(ijk.offsetBy( 1, 1,0)>>1))
925   Ветка 4
926     Возвращает ValueType(0.5)*(acc.getValue(ijk.offsetBy(0,0,-1)>>1) + acc.getValue(ijk.offsetBy(0,0, 1)>>1))
928   Ветка 5
929     Возвращает ValueType(0.25)*(acc.getValue(ijk.offsetBy(-1,0,-1)>>1) + acc.getValue(ijk.offsetBy(-1,0, 1)>>1) + acc.getValue(ijk.offsetBy( 1,0,-1)>>1) + acc.getValue(ijk.offsetBy( 1,0, 1)>>1))
933   Ветка 6
934     Возвращает ValueType(0.25)*(acc.getValue(ijk.offsetBy(0,-1,-1)>>1) + acc.getValue(ijk.offsetBy(0,-1, 1)>>1) + acc.getValue(ijk.offsetBy(0, 1,-1)>>1) + acc.getValue(ijk.offsetBy(0, 1, 1)>>1))
940 Объявляет — ValueType v = zeroVal<ValueType>();
941 Цикл — for (int i=-1; i<=1; i+=2)
942   Цикл — for (int j=-1; j<=1; j+=2)
943     Цикл — for (int k=-1; k<=1; k+=2)
943       Обновляет v операцией += с acc.getValue(ijk.offsetBy(i,j,k)>>1)
946 Возвращает ValueType(0.125) * v
```

<a id="sym-1873191"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::visitNodesDepthFirst

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/NodeVisitor.h, строка 176 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::visitNodesDepthFirst(TreeT & tree,OpT & op,size_t idx=0)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873194)

Комментарий исходника

```
@brief Visit all nodes in the tree depth-first and apply a user-supplied
functor to each node.

@param tree      tree to be visited.
@param op        user-supplied functor, see examples for interface details.
@param idx       optional offset to start sequential node indexing from a
non-zero index.

@warning This method is single-threaded. Use the NodeManager or
DynamicNodeManager for much greater threaded performance.

@par Example:
@code
Functor to offset all the active values of a tree.
struct OffsetOp
{
OffsetOp(float v): mOffset(v) { }

template<typename NodeT>
void operator()(NodeT& node, size_t) const
{
for (auto iter = node.beginValueOn(); iter; ++iter) {
iter.setValue(iter.getValue() + mOffset);
}
}
private:
const float mOffset;
};

// usage:
OffsetOp op(3.0f);
visitNodesDepthFirst(tree, op);

// Functor to offset all the active values of a tree. Note
// this implementation also illustrates how different
// computation can be applied to the different node types.
template<typename TreeT>
struct OffsetByLevelOp
{
using ValueT = typename TreeT::ValueType;
using RootT = typename TreeT::RootNodeType;
using LeafT = typename TreeT::LeafNodeType;
OffsetByLevelOp(const ValueT& v) : mOffset(v) {}
// Processes the root node.
void operator()(RootT& root, size_t) const
{
for (auto iter = root.beginValueOn(); iter; ++iter) {
iter.setValue(iter.getValue() + mOffset);
}
}
// Processes the leaf nodes.
void operator()(LeafT& leaf, size_t) const
{
for (auto iter = leaf.beginValueOn(); iter; ++iter) {
iter.setValue(iter.getValue() + mOffset);
}
}
// Processes the internal nodes.
template<typename NodeT>
void operator()(NodeT& node, size_t) const
{
for (auto iter = node.beginValueOn(); iter; ++iter) {
iter.setValue(iter.getValue() + mOffset);
}
}
private:
const ValueT mOffset;
};

// usage:
OffsetByLevelOp<FloatTree> op(3.0f);
visitNodesDepthFirst(tree, op);

@endcode

@par Here is an example when migrating from using the deprecated Tree::visit()
method. The main difference between the Tree::visit() method and this new
method is that the Tree::visit() method expected an object that can visit
tiles, values and nodes. In contrast, the visitNodesDepthFirst() method
visits only nodes and expects you to provide iteration over tiles and
voxels.

@par Tree::visit() operator methods:

@code
template <typename IterT>
bool operator()(IterT &iter)
{
typename IterT::NonConstValueType value;
typename IterT::ChildNodeType *child = iter.probeChild(value);

if (child)
{
// If it is a leaf, process it now
if (child->getLevel() == 0)
{
processNode(*child);
return true;
}
// Otherwise, we want to keep digging down
return false;
}

// No child, this is a constant node!
if (iter.isValueOn())
{
openvdb::CoordBBox  b;
b.min() = iter.getCoord();
b.max() = b.min().offsetBy(IterT::ChildNodeType::DIM);

processNodeBlock(b);
}

// No need to dig further as there is no child.
return true;
}

bool operator()(typename GridType::TreeType::LeafNodeType::ChildAllIter &)
{ return true; }
bool operator()(typename GridType::TreeType::LeafNodeType::ChildAllCIter &)
{ return true; }

@endcode

@par tools::visitNodesDepthFirst() operator methods:

@code
using LeafT = typename GridType::TreeType::LeafNodeType;

template <typename NodeT>
void operator()(const NodeT &node, size_t)
{
// iterate over active tiles
for (auto iter = node.beginValueOn(); iter; ++iter)
{
openvdb::CoordBBox  b;
b.min() = iter.getCoord();
b.max() = b.min().offsetBy(NodeT::ChildNodeType::DIM);

processNodeBlock(b);
}
}

void operator()(const LeafT &leaf, size_t)
{
processNode(leaf);
}

@endcode
```

<a id="sym-1873192"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DepthFirstNodeVisitor::visit

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/NodeVisitor.h, строка 202 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::DepthFirstNodeVisitor::visit(NodeT & node,OpT & op,size_t idx=0)
```

AST · строки 202–211

```
204 Объявляет — size_t offset = 0;
205 Вызывает op(node, idx + offset++)
206 Цикл — for (auto iter = node.beginChildOn(); iter; ++iter)
207   Обновляет offset операцией += с DepthFirstNodeVisitor<ChildNodeType>::visit( *iter, op, idx + offset)
210 Возвращает offset
```

<a id="sym-1873193"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DepthFirstNodeVisitor::visit

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/NodeVisitor.h, строка 220 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::DepthFirstNodeVisitor::visit(NodeT & node,OpT & op,size_t idx=0)
```

AST · строки 220–224

```
222 Вызывает op(node, idx)
223 Возвращает size_t(1)
```

<a id="sym-1873194"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::visitNodesDepthFirst

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/NodeVisitor.h, строка 229 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::visitNodesDepthFirst(TreeT & tree,OpT & op,size_t idx)
```

AST · строки 229–235

```
231 Операция — using NonConstRootNodeType = typename TreeT::RootNodeType;
232 Операция — using RootNodeType = typename CopyConstness<TreeT, NonConstRootNodeType>::Type;
234 Возвращает DepthFirstNodeVisitor<RootNodeType>::visit(tree.root(), op, idx)
```

<a id="sym-1873195"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::ParticleAtlas

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 95 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::ParticleAtlas()
```

AST · строки 95–95

```
95 Инициализирует — : mIndexGridArray(), mMinRadiusArray(), mMaxRadiusArray()
95 Пустое тело функции.
```

<a id="sym-1873196"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::construct

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 103 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::construct(const ParticleArrayType & particles,double minVoxelSize,size_t maxLevels=50)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873258)

Комментарий исходника

```
@brief Partitions particle indices

@param particles        container conforming to the ParticleArray interface
@param minVoxelSize     minimum voxel size limit
@param maxLevels        maximum number of resolution levels
```

<a id="sym-1873197"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 111 · prototype

```
Ptr openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::create(const ParticleArrayType & particles,double minVoxelSize,size_t maxLevels=50)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873259)

Комментарий исходника

```
@brief Create a new @c ParticleAtlas from the given @a particles.

@param particles        container conforming to the ParticleArray interface
@param minVoxelSize     minimum voxel size limit
@param maxLevels        maximum number of resolution levels
```

<a id="sym-1873198"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::levels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 115 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::levels() const
```

Возвращает результат mIndexGridArray.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает mIndexGridArray.size()
```

<a id="sym-1873199"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::empty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 117 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::empty() const
```

Возвращает результат mIndexGridArray.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает mIndexGridArray.empty()
```

<a id="sym-1873200"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::minRadius

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 120 · function

```
double openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::minRadius(size_t n) const
```

Возвращает результат индексирования mMinRadiusArray значением n. Проверка допустимости индекса внутри оператора [] зависит от типа mMinRadiusArray.

AST · строки 120–120

```
120 Возвращает mMinRadiusArray[n]
```

<a id="sym-1873201"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::maxRadius

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 122 · function

```
double openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::maxRadius(size_t n) const
```

Возвращает результат индексирования mMaxRadiusArray значением n. Проверка допустимости индекса внутри оператора [] зависит от типа mMaxRadiusArray.

AST · строки 122–122

```
122 Возвращает mMaxRadiusArray[n]
```

<a id="sym-1873202"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::pointIndexGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 125 · function

```
PointIndexGridType & openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::pointIndexGrid(size_t n)
```

Границы Ctags · строки 125–125

```
125 Возвращает *mIndexGridArray[n]
```

<a id="sym-1873203"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::pointIndexGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 127 · function

```
const PointIndexGridType & openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::pointIndexGrid(size_t n) const
```

Границы Ctags · строки 127–127

```
127 Возвращает *mIndexGridArray[n]
```

<a id="sym-1873204"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::ParticleAtlas

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 131 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::ParticleAtlas(const ParticleAtlas &)
```

Комментарий исходника

```
Disallow copying
```

<a id="sym-1873205"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 132 · prototype

```
ParticleAtlas & openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::operator =(const ParticleAtlas &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1873206"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::Iterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 160 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::Iterator(const ParticleAtlas & atlas)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873260)

Комментарий исходника

```
@brief Construct an iterator from the given @a atlas.
```

<a id="sym-1873207"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::worldSpaceSearchAndUpdate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 168 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::worldSpaceSearchAndUpdate(const Vec3d & center,double radius,const ParticleArrayType & particles)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873267)

Комментарий исходника

```
@brief Clear the iterator and update it with the result of the given
world-space radial query.
@param center    world-space center
@param radius    world-space search radius
@param particles container conforming to the ParticleArray interface
```

<a id="sym-1873208"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::worldSpaceSearchAndUpdate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 176 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::worldSpaceSearchAndUpdate(const BBoxd & bbox,const ParticleArrayType & particles)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873268)

Комментарий исходника

```
@brief Clear the iterator and update it with the result of the given
world-space radial query.
@param bbox      world-space bounding box
@param particles container conforming to the ParticleArray interface
```

<a id="sym-1873209"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::levels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 179 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::levels() const
```

Возвращает результат mAtlas->levels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает mAtlas->levels()
```

<a id="sym-1873210"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::updateFromLevel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 183 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::updateFromLevel(size_t level)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873266)

Комментарий исходника

```
@brief Clear the iterator and update it with all particles that reside
at the given resolution @a level.
```

<a id="sym-1873211"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 186 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::reset()
```

[Разбор связанной реализации](symbols-1874.md#sym-1873261)

Комментарий исходника

```
Reset the iterator to point to the first item.
```

<a id="sym-1873212"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 189 · function

```
const IndexType & openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::operator *() const
```

Границы Ctags · строки 189–189

```
189 Возвращает *mRange.first
```

<a id="sym-1873213"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 193 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::test() const
```

AST · строки 193–193

```
193 Возвращает mRange.first < mRange.second || mIter != mRangeList.end()
```

<a id="sym-1873214"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::operator bool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 194 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::operator bool() const
```

Возвращает результат this->test без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 194–194

```
194 Возвращает this->test()
```

<a id="sym-1873215"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::increment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 198 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::increment()
```

[Разбор связанной реализации](symbols-1874.md#sym-1873262)

Комментарий исходника

```
Advance iterator to next item.
```

<a id="sym-1873216"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 201 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::operator ++()
```

Передаёт управление this->increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 201–201

```
201 Вызывает this->increment()
```

<a id="sym-1873217"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::next

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 205 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::next()
```

[Разбор связанной реализации](symbols-1874.md#sym-1873263)

Комментарий исходника

```
@brief Advance iterator to next item.
@return @c true if this iterator is not yet exhausted.
```

<a id="sym-1873218"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 208 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::size() const
```

[Разбор связанной реализации](symbols-1874.md#sym-1873264)

Комментарий исходника

```
Return the number of point indices in the iterator range.
```

<a id="sym-1873219"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 211 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::operator ==(const Iterator & p) const
```

Результат определяет оператор == для левого операнда mRange.first и правого операнда p.mRange.first.

AST · строки 211–211

```
211 Возвращает mRange.first == p.mRange.first
```

<a id="sym-1873220"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 212 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::operator !=(const Iterator & p) const
```

AST с фрагментами · строки 212–212

```
212 Возвращает !this->operator==(p)
```

<a id="sym-1873221"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::Iterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 215 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::Iterator(const Iterator & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1873222"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 216 · prototype

```
Iterator & openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::operator =(const Iterator & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1873223"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 218 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::clear()
```

[Разбор связанной реализации](symbols-1874.md#sym-1873265)

<a id="sym-1873224"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::ComputeExtremas::ComputeExtremas

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 253 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::ComputeExtremas::ComputeExtremas(const ParticleArrayT & particles)
```

AST · строки 253–258

```
254 Инициализирует — : particleArray(&particles) , minRadius(std::numeric_limits<ScalarType>::max()) , maxRadius(-std::numeric_limits<ScalarType>::max())
257 Пустое тело функции.
```

<a id="sym-1873225"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::ComputeExtremas::ComputeExtremas

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 260 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::ComputeExtremas::ComputeExtremas(ComputeExtremas & rhs,tbb::split)
```

AST · строки 260–265

```
261 Инициализирует — : particleArray(rhs.particleArray) , minRadius(std::numeric_limits<ScalarType>::max()) , maxRadius(-std::numeric_limits<ScalarType>::max())
264 Пустое тело функции.
```

<a id="sym-1873226"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::ComputeExtremas::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 267 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::ComputeExtremas::operator ()(const tbb::blocked_range<size_t> & range)
```

AST · строки 267–279

```
269 Объявляет — ScalarType radius, tmpMin = minRadius, tmpMax = maxRadius;
271 Цикл — for (size_t n = range.begin(), N = range.end(); n != N; ++n)
272   Вызывает particleArray->getRadius(n, radius)
273   Записывает в tmpMin значение std::min(radius, tmpMin)
274   Записывает в tmpMax значение std::max(radius, tmpMax)
277 Записывает в minRadius значение std::min(minRadius, tmpMin)
278 Записывает в maxRadius значение std::max(maxRadius, tmpMax)
```

<a id="sym-1873227"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::ComputeExtremas::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 281 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::ComputeExtremas::join(const ComputeExtremas & rhs)
```

AST · строки 281–284

```
282 Записывает в minRadius значение std::min(minRadius, rhs.minRadius)
283 Записывает в maxRadius значение std::max(maxRadius, rhs.maxRadius)
```

<a id="sym-1873228"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::SplittableParticleArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 301 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::SplittableParticleArray(const ParticleArrayT & particles)
```

AST · строки 301–305

```
302 Инициализирует — : mIndexMap(), mParticleArray(&particles), mSize(particles.size())
304 Вызывает updateExtremas()
```

<a id="sym-1873229"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::SplittableParticleArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 307 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::SplittableParticleArray(const ParticleArrayT & particles,double minR,double maxR)
```

AST · строки 307–312

```
308 Инициализирует — : mIndexMap(), mParticleArray(&particles), mSize(particles.size())
310 Записывает в mMinRadius значение ScalarType(minR)
311 Записывает в mMaxRadius значение ScalarType(maxR)
```

<a id="sym-1873230"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::particleArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 314 · function

```
const ParticleArrayT & openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::particleArray() const
```

Границы Ctags · строки 314–314

```
314 Возвращает *mParticleArray
```

<a id="sym-1873231"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 316 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::size() const
```

AST · строки 316–316

```
316 Возвращает mSize
```

<a id="sym-1873232"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::getPos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 318 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::getPos(size_t n,PosType & xyz) const
```

AST · строки 318–319

```
319 Возвращает mParticleArray->getPos(getGlobalIndex(n), xyz)
```

<a id="sym-1873233"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::getRadius

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 320 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::getRadius(size_t n,ScalarType & radius) const
```

AST · строки 320–321

```
321 Возвращает mParticleArray->getRadius(getGlobalIndex(n), radius)
```

<a id="sym-1873234"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::minRadius

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 323 · function

```
ScalarType openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::minRadius() const
```

AST · строки 323–323

```
323 Возвращает mMinRadius
```

<a id="sym-1873235"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::maxRadius

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 324 · function

```
ScalarType openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::maxRadius() const
```

AST · строки 324–324

```
324 Возвращает mMaxRadius
```

<a id="sym-1873236"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::getGlobalIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 326 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::getGlobalIndex(size_t n) const
```

AST · строки 326–326

```
326 Возвращает mIndexMap ? size_t(mIndexMap[n]) : n
```

<a id="sym-1873237"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::split

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 330 · function

```
Ptr openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::split(ScalarType maxRadiusLimit)
```

AST · строки 330–356

```
332 Если (mMaxRadius < maxRadiusLimit)
332   Возвращает Ptr()
334 Объявляет — std::unique_ptr<bool[]> mask{new bool[mSize]};
336 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, mSize), MaskParticles(*this, mask, maxRadiusLimit))
339 Объявляет — Ptr output(new SplittableParticleArray(*this, mask));
340 Если (output->size() == 0)
340   Возвращает Ptr()
342 Объявляет — size_t newSize = 0;
343 Цикл — for (size_t n = 0, N = mSize; n < N; ++n)
344   Обновляет newSize операцией += с size_t(!mask[n])
347 Объявляет — std::unique_ptr<PointIndex[]> newIndexMap{new PointIndex[newSize]};
349 Вызывает setIndexMap(newIndexMap, mask, false)
351 Записывает в mSize значение newSize
352 Вызывает mIndexMap.swap(newIndexMap)
353 Вызывает updateExtremas()
355 Возвращает output
```

<a id="sym-1873238"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::SplittableParticleArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 361 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::SplittableParticleArray(const SplittableParticleArray &)
```

Комментарий исходника

```
Disallow copying
```

<a id="sym-1873239"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 362 · prototype

```
SplittableParticleArray & openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::operator =(const SplittableParticleArray &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1873240"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::SplittableParticleArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 365 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::SplittableParticleArray(const SplittableParticleArray & other,const std::unique_ptr<bool[]> & mask)
```

AST · строки 365–379

```
367 Инициализирует — : mIndexMap(), mParticleArray(&other.particleArray()), mSize(0)
369 Цикл — for (size_t n = 0, N = other.size(); n < N; ++n)
370   Обновляет mSize операцией += с size_t(mask[n])
373 Если (mSize != 0)
374   Вызывает mIndexMap.reset(new PointIndex[mSize])
375   Вызывает other.setIndexMap(mIndexMap, mask, true)
378 Вызывает updateExtremas()
```

<a id="sym-1873241"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::MaskParticles::MaskParticles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 382 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::MaskParticles::MaskParticles(const SplittableParticleArray & particles,const std::unique_ptr<bool[]> & mask,ScalarType radius)
```

AST · строки 382–388

```
384 Инициализирует — : particleArray(&particles) , particleMask(mask.get()) , radiusLimit(radius)
387 Пустое тело функции.
```

<a id="sym-1873242"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::MaskParticles::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 390 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::MaskParticles::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 390–397

```
391 Объявляет — const ScalarType maxRadius = radiusLimit;
392 Объявляет — ScalarType radius;
393 Цикл — for (size_t n = range.begin(), N = range.end(); n != N; ++n)
394   Вызывает particleArray->getRadius(n, radius)
395   Записывает в particleMask[n] значение !(radius < maxRadius)
```

<a id="sym-1873243"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::updateExtremas

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 404 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::updateExtremas()
```

AST · строки 404–409

```
405 Объявляет — ComputeExtremas<SplittableParticleArray> op(*this);
406 Вызывает tbb::parallel_reduce(tbb::blocked_range<size_t>(0, mSize), op)
407 Записывает в mMinRadius значение op.minRadius
408 Записывает в mMaxRadius значение op.maxRadius
```

<a id="sym-1873244"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::setIndexMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 411 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::SplittableParticleArray::setIndexMap(std::unique_ptr<PointIndex[]> & newIndexMap,const std::unique_ptr<bool[]> & mask,bool maskValue) const
```

AST · строки 411–426

```
414 Если (mIndexMap.get() != nullptr)
415   Объявляет — const PointIndex* indices = mIndexMap.get();
416   Цикл — for (size_t idx = 0, n = 0, N = mSize; n < N; ++n)
417     Если (mask[n] == maskValue)
417       Записывает в newIndexMap[idx++] значение indices[n]
419 Иначе
420   Цикл — for (size_t idx = 0, n = 0, N = mSize; n < N; ++n)
421     Если (mask[n] == maskValue)
422       Записывает в newIndexMap[idx++] значение PointIndex(static_cast<typename PointIndex::IntType>(n))
```

<a id="sym-1873245"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::RemapIndices::RemapIndices

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 441 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::RemapIndices::RemapIndices(const ParticleArrayType & particles,std::vector<PointIndexLeafNodeType * > & nodes)
```

AST · строки 441–445

```
442 Инициализирует — : mParticles(&particles) , mNodes(nodes.empty() ? nullptr : &nodes.front())
444 Пустое тело функции.
```

<a id="sym-1873246"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::RemapIndices::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 447 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::RemapIndices::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 447–466

```
449 Операция — using PointIndexType = typename PointIndexLeafNodeType::ValueType;
450 Цикл — for (size_t n = range.begin(), N = range.end(); n != N; ++n)
452   Объявляет — PointIndexLeafNodeType& node = *mNodes[n];
453   Объявляет — const size_t numIndices = node.indices().size();
455   Если (numIndices > 0)
456     Объявляет — PointIndexType* begin = &node.indices().front();
457     Объявляет — const PointIndexType* end = begin + numIndices;
459     Цикл с условием — while (begin < end)
460       Записывает в *begin значение PointIndexType(static_cast<typename PointIndexType::IntType>( mParticles->getGlobalIndex(*begin)))
462       Операция — ++begin
```

<a id="sym-1873247"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::RadialRangeFilter::RadialRangeFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 483 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::RadialRangeFilter::RadialRangeFilter(RangeDeque & ranges,IndexDeque & indices,const PosType & xyz,ScalarType radius,const ParticleArrayType & particles,bool hasUniformRadius=false)
```

AST · строки 483–498

```
485 Инициализирует — : mRanges(ranges) , mIndices(indices) , mCenter(xyz) , mRadius(radius) , mParticles(&particles) , mHasUniformRadius(hasUniformRadius)
492 Если (mHasUniformRadius)
493   Объявляет — ScalarType uniformRadius;
494   Вызывает mParticles->getRadius(0, uniformRadius)
495   Записывает в mRadius значение mRadius + uniformRadius
496   Обновляет mRadius операцией *= с mRadius
```

<a id="sym-1873248"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::RadialRangeFilter::filterLeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 501 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::RadialRangeFilter::filterLeafNode(const LeafNodeType & leaf)
```

AST · строки 501–508

```
503 Объявляет — const size_t numIndices = leaf.indices().size();
504 Если (numIndices > 0)
505   Объявляет — const IndexT* begin = &leaf.indices().front();
506   Вызывает filterVoxel(leaf.origin(), begin, begin + numIndices)
```

<a id="sym-1873249"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::RadialRangeFilter::filterVoxel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 510 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::RadialRangeFilter::filterVoxel(const Coord &,const IndexT * begin,const IndexT * end)
```

AST · строки 510–546

```
512 Объявляет — PosType pos;
514 Если (mHasUniformRadius)
516   Объявляет — const ScalarType searchRadiusSqr = mRadius;
518   Цикл с условием — while (begin < end)
519     Вызывает mParticles->getPos(size_t(*begin), pos)
520     Объявляет — const ScalarType distSqr = (mCenter - pos).lengthSqr();
521     Если (distSqr < searchRadiusSqr)
522       Вызывает mIndices.push_back(*begin)
524     Операция — ++begin
526 Иначе
527   Цикл с условием — while (begin < end)
528     Объявляет — const size_t idx = size_t(*begin);
529     Вызывает mParticles->getPos(idx, pos)
531     Объявляет — ScalarType radius;
532     Вызывает mParticles->getRadius(idx, radius)
534     Объявляет — ScalarType searchRadiusSqr = mRadius + radius;
535     Обновляет searchRadiusSqr операцией *= с searchRadiusSqr
537     Объявляет — const ScalarType distSqr = (mCenter - pos).lengthSqr();
539     Если (distSqr < searchRadiusSqr)
540       Вызывает mIndices.push_back(*begin)
543     Операция — ++begin
```

<a id="sym-1873250"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::RadialRangeFilter::RadialRangeFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 549 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::RadialRangeFilter::RadialRangeFilter(const RadialRangeFilter &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1873251"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::RadialRangeFilter::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 550 · prototype

```
RadialRangeFilter & openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::RadialRangeFilter::operator =(const RadialRangeFilter &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1873252"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::BBoxFilter::BBoxFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 571 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::BBoxFilter::BBoxFilter(RangeDeque & ranges,IndexDeque & indices,const BBoxd & bbox,const ParticleArrayType & particles,bool hasUniformRadius=false)
```

AST · строки 571–585

```
573 Инициализирует — : mRanges(ranges) , mIndices(indices) , mBBox(PosType(bbox.min()), PosType(bbox.max())) , mCenter(mBBox.getCenter()) , mParticles(&particles) , mHasUniformRadius(hasUniformRadius) , mUniformRadiusSqr(ScalarType(0.0))
581 Если (mHasUniformRadius)
582   Вызывает mParticles->getRadius(0, mUniformRadiusSqr)
583   Обновляет mUniformRadiusSqr операцией *= с mUniformRadiusSqr
```

<a id="sym-1873253"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::BBoxFilter::filterLeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 588 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::BBoxFilter::filterLeafNode(const LeafNodeType & leaf)
```

AST · строки 588–595

```
590 Объявляет — const size_t numIndices = leaf.indices().size();
591 Если (numIndices > 0)
592   Объявляет — const IndexT* begin = &leaf.indices().front();
593   Вызывает filterVoxel(leaf.origin(), begin, begin + numIndices)
```

<a id="sym-1873254"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::BBoxFilter::filterVoxel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 597 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::BBoxFilter::filterVoxel(const Coord &,const IndexT * begin,const IndexT * end)
```

AST · строки 597–640

```
599 Объявляет — PosType pos;
601 Если (mHasUniformRadius)
602   Объявляет — const ScalarType radiusSqr = mUniformRadiusSqr;
604   Цикл с условием — while (begin < end)
606     Вызывает mParticles->getPos(size_t(*begin), pos)
607     Если (mBBox.isInside(pos))
608       Вызывает mIndices.push_back(*begin++)
609       Переходит к следующей итерации — continue;
612     Объявляет — const ScalarType distSqr = pointToBBoxDistSqr(pos);
613     Если (!(distSqr > radiusSqr))
614       Вызывает mIndices.push_back(*begin)
617     Операция — ++begin
620 Иначе
621   Цикл с условием — while (begin < end)
623     Объявляет — const size_t idx = size_t(*begin);
624     Вызывает mParticles->getPos(idx, pos)
625     Если (mBBox.isInside(pos))
626       Вызывает mIndices.push_back(*begin++)
627       Переходит к следующей итерации — continue;
630     Объявляет — ScalarType radius;
631     Вызывает mParticles->getRadius(idx, radius)
632     Объявляет — const ScalarType distSqr = pointToBBoxDistSqr(pos);
633     Если (!(distSqr > (radius * radius)))
634       Вызывает mIndices.push_back(*begin)
637     Операция — ++begin
```

<a id="sym-1873255"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::BBoxFilter::BBoxFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 643 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::BBoxFilter::BBoxFilter(const BBoxFilter &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1873256"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::BBoxFilter::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 644 · prototype

```
BBoxFilter & openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::BBoxFilter::operator =(const BBoxFilter &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1873257"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::BBoxFilter::pointToBBoxDistSqr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 646 · function

```
ScalarType openvdb::OPENVDB_VERSION_NAME::tools::particle_atlas_internal::BBoxFilter::pointToBBoxDistSqr(const PosType & pos) const
```

AST · строки 646–668

```
648 Объявляет — ScalarType distSqr = ScalarType(0.0);
650 Цикл — for (int i = 0; i < 3; ++i)
652   Объявляет — const ScalarType a = pos[i];
654   Объявляет — ScalarType b = mBBox.min()[i];
655   Если (a < b)
656     Объявляет — ScalarType delta = b - a;
657     Обновляет distSqr операцией += с delta * delta
660   Записывает в b значение mBBox.max()[i]
661   Если (a > b)
662     Объявляет — ScalarType delta = a - b;
663     Обновляет distSqr операцией += с delta * delta
667 Возвращает distSqr
```

<a id="sym-1873258"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::construct

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 690 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::construct(const ParticleArrayType & particles,double minVoxelSize,size_t maxLevels)
```

AST · строки 690–764

```
693 Операция — using SplittableParticleArray = typename particle_atlas_internal::SplittableParticleArray<ParticleArrayType, IndexType>;
695 Операция — using SplittableParticleArrayPtr = typename SplittableParticleArray::Ptr;
696 Операция — using ScalarType = typename ParticleArrayType::ScalarType;
700 Объявляет — particle_atlas_internal::ComputeExtremas<ParticleArrayType> extremas(particles);
701 Вызывает tbb::parallel_reduce(tbb::blocked_range<size_t>(0, particles.size()), extremas)
702 Объявляет — const double firstMin = extremas.minRadius;
703 Объявляет — const double firstMax = extremas.maxRadius;
704 Объявляет — const double firstVoxelSize = std::max(minVoxelSize, firstMin);
706 Если (!(firstMax < (firstVoxelSize * double(2.0))) && maxLevels > 1)
708   Объявляет — std::vector<SplittableParticleArrayPtr> levels;
709   Вызывает levels.push_back(SplittableParticleArrayPtr( new SplittableParticleArray(particles, firstMin, firstMax)))
712   Объявляет — std::vector<double> voxelSizeArray;
713   Вызывает voxelSizeArray.push_back(firstVoxelSize)
715   Цикл — for (size_t n = 0; n < maxLevels; ++n)
717     Объявляет — const double maxParticleRadius = double(levels.back()->maxRadius());
718     Объявляет — const double particleRadiusLimit = voxelSizeArray.back() * double(2.0);
719     Если (maxParticleRadius < particleRadiusLimit)
719       Выходит из ближайшего цикла или switch — break;
721     Объявляет — SplittableParticleArrayPtr newLevel = levels.back()->split(ScalarType(particleRadiusLimit));
723     Если (!newLevel)
723       Выходит из ближайшего цикла или switch — break;
725     Вызывает levels.push_back(newLevel)
726     Вызывает voxelSizeArray.push_back(double(newLevel->minRadius()))
729   Объявляет — size_t numPoints = 0;
731   Операция — using PointIndexTreeType = typename PointIndexGridType::TreeType;
732   Операция — using PointIndexLeafNodeType = typename PointIndexTreeType::LeafNodeType;
734   Объявляет — std::vector<PointIndexLeafNodeType*> nodes;
736   Цикл — for (size_t n = 0, N = levels.size(); n < N; ++n)
738     Объявляет — const SplittableParticleArray& particleArray = *levels[n];
740     Обновляет numPoints операцией += с particleArray.size()
742     Вызывает mMinRadiusArray.push_back(double(particleArray.minRadius()))
743     Вызывает mMaxRadiusArray.push_back(double(particleArray.maxRadius()))
745     Объявляет — PointIndexGridPtr grid = createPointIndexGrid<PointIndexGridType>(particleArray, voxelSizeArray[n]);
748     Вызывает nodes.clear()
749     Вызывает grid->tree().getNodes(nodes)
751     Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, nodes.size()), particle_atlas_internal::RemapIndices<SplittableParticleArray, PointIndexLeafNodeType>(particleArray, nodes))
755     Вызывает mIndexGridArray.push_back(grid)
758 Иначе
759   Вызывает mMinRadiusArray.push_back(firstMin)
760   Вызывает mMaxRadiusArray.push_back(firstMax)
761   Вызывает mIndexGridArray.push_back( createPointIndexGrid<PointIndexGridType>(particles, firstVoxelSize))
```

<a id="sym-1873259"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 770 · function

```
ParticleAtlas<PointIndexGridType>::Ptr openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::create(const ParticleArrayType & particles,double minVoxelSize,size_t maxLevels)
```

AST · строки 770–776

```
773 Объявляет — Ptr ret(new ParticleAtlas());
774 Вызывает ret->construct(particles, minVoxelSize, maxLevels)
775 Возвращает ret
```

<a id="sym-1873260"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::Iterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 785 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::Iterator(const ParticleAtlas & atlas)
```

Границы Ctags · строки 785–801

```
795 Если (mAccessorListSize > 0)
796   Вызывает mAccessorList.reset(new ConstAccessorPtr[mAccessorListSize])
797   Цикл — for (size_t n = 0, N = mAccessorListSize; n < N; ++n)
798     Вызывает mAccessorList[n].reset(new ConstAccessor(atlas.pointIndexGrid(n).tree()))
```

<a id="sym-1873261"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 806 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::reset()
```

Границы Ctags · строки 806–818

```
808 Записывает в mIter значение mRangeList.begin()
809 Если (!mRangeList.empty())
810   Записывает в mRange значение mRangeList.front()
811 Иначе
811   Если (mIndexArray)
812     Записывает в mRange.first значение mIndexArray.get()
813     Записывает в mRange.second значение mRange.first + mIndexArraySize
814   Иначе
815     Записывает в mRange.first значение static_cast<IndexType*>(nullptr)
816     Записывает в mRange.second значение static_cast<IndexType*>(nullptr)
```

<a id="sym-1873262"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::increment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 823 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::increment()
```

Границы Ctags · строки 823–835

```
825 Операция — ++mRange.first
826 Если (mRange.first >= mRange.second && mIter != mRangeList.end())
827   Операция — ++mIter
828   Если (mIter != mRangeList.end())
829     Записывает в mRange значение *mIter
830   Иначе
830     Если (mIndexArray)
831       Записывает в mRange.first значение mIndexArray.get()
832       Записывает в mRange.second значение mRange.first + mIndexArraySize
```

<a id="sym-1873263"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::next

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 840 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::next()
```

Границы Ctags · строки 840–845

```
842 Если (!this->test())
842   Возвращает false
843 Вызывает this->increment()
844 Возвращает this->test()
```

<a id="sym-1873264"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 850 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::size() const
```

Границы Ctags · строки 850–861

```
852 Объявляет — size_t count = 0;
853 Объявляет — typename RangeDeque::const_iterator it = mRangeList.begin(), end = mRangeList.end();
856 Цикл — for ( ; it != end; ++it)
857   Обновляет count операцией += с it->second - it->first
860 Возвращает count + mIndexArraySize
```

<a id="sym-1873265"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 866 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::clear()
```

Границы Ctags · строки 866–874

```
868 Записывает в mRange.first значение static_cast<IndexType*>(nullptr)
869 Записывает в mRange.second значение static_cast<IndexType*>(nullptr)
870 Вызывает mRangeList.clear()
871 Записывает в mIter значение mRangeList.end()
872 Вызывает mIndexArray.reset()
873 Записывает в mIndexArraySize значение 0
```

<a id="sym-1873266"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::updateFromLevel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 879 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::updateFromLevel(size_t level)
```

Границы Ctags · строки 879–907

```
881 Операция — using TreeT = typename PointIndexGridType::TreeType;
882 Операция — using LeafNodeType = typename TreeType::LeafNodeType;
884 Вызывает this->clear()
886 Если (mAccessorListSize > 0)
887   Объявляет — const size_t levelIdx = std::min(mAccessorListSize - 1, level);
889   Объявляет — const TreeT& tree = mAtlas->pointIndexGrid(levelIdx).tree();
891   Объявляет — std::vector<const LeafNodeType*> nodes;
892   Вызывает tree.getNodes(nodes)
894   Цикл — for (size_t n = 0, N = nodes.size(); n < N; ++n)
896     Объявляет — const LeafNodeType& node = *nodes[n];
897     Объявляет — const size_t numIndices = node.indices().size();
899     Если (numIndices > 0)
900       Объявляет — const IndexType* begin = &node.indices().front();
901       Вызывает mRangeList.push_back(Range(begin, (begin + numIndices)))
906 Вызывает this->reset()
```

<a id="sym-1873267"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::worldSpaceSearchAndUpdate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 913 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::worldSpaceSearchAndUpdate(const Vec3d & center,double radius,const ParticleArrayType & particles)
```

Границы Ctags · строки 913–976

```
916 Операция — using PosType = typename ParticleArrayType::PosType;
917 Операция — using ScalarType = typename ParticleArrayType::ScalarType;
921 Вызывает this->clear()
923 Объявляет — std::deque<IndexType> filteredIndices;
924 Объявляет — std::vector<CoordBBox> searchRegions;
926 Объявляет — const double iRadius = radius * double(1.0 / std::sqrt(3.0));
928 Объявляет — const Vec3d ibMin(center[0] - iRadius, center[1] - iRadius, center[2] - iRadius);
929 Объявляет — const Vec3d ibMax(center[0] + iRadius, center[1] + iRadius, center[2] + iRadius);
931 Объявляет — const Vec3d bMin(center[0] - radius, center[1] - radius, center[2] - radius);
932 Объявляет — const Vec3d bMax(center[0] + radius, center[1] + radius, center[2] + radius);
934 Объявляет — const PosType pos = PosType(center);
935 Объявляет — const ScalarType dist = ScalarType(radius);
937 Цикл — for (size_t n = 0, N = mAccessorListSize; n < N; ++n)
939   Объявляет — const double maxRadius = mAtlas->maxRadius(n);
940   Объявляет — const bool uniformRadius = math::isApproxEqual(mAtlas->minRadius(n), maxRadius);
942   Объявляет — const openvdb::math::Transform& xform = mAtlas->pointIndexGrid(n).transform();
944   Объявляет — ConstAccessor& acc = *mAccessorList[n];
946   Объявляет — openvdb::CoordBBox inscribedRegion( xform.worldToIndexCellCentered(ibMin), xform.worldToIndexCellCentered(ibMax));
950   Вызывает inscribedRegion.expand(-1)
953   Вызывает point_index_grid_internal::pointIndexSearch(mRangeList, acc, inscribedRegion)
955   Вызывает searchRegions.clear()
957   Объявляет — const openvdb::CoordBBox region( xform.worldToIndexCellCentered(bMin - maxRadius), xform.worldToIndexCellCentered(bMax + maxRadius));
961   Вызывает inscribedRegion.expand(1)
962   Вызывает point_index_grid_internal::constructExclusiveRegions( searchRegions, region, inscribedRegion)
965   Операция — using FilterType = particle_atlas_internal::RadialRangeFilter<ParticleArrayType, IndexType>;
966   Объявляет — FilterType filter(mRangeList, filteredIndices, pos, dist, particles, uniformRadius);
968   Цикл — for (size_t i = 0, I = searchRegions.size(); i < I; ++i)
969     Вызывает point_index_grid_internal::filteredPointIndexSearch(filter, acc, searchRegions[i])
973 Вызывает point_index_grid_internal::dequeToArray(filteredIndices, mIndexArray, mIndexArraySize)
975 Вызывает this->reset()
```

<a id="sym-1873268"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::worldSpaceSearchAndUpdate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticleAtlas.h, строка 982 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticleAtlas::Iterator::worldSpaceSearchAndUpdate(const BBoxd & bbox,const ParticleArrayType & particles)
```

Границы Ctags · строки 982–1028

```
985 Вызывает this->clear()
987 Объявляет — std::deque<IndexType> filteredIndices;
988 Объявляет — std::vector<CoordBBox> searchRegions;
990 Цикл — for (size_t n = 0, N = mAccessorListSize; n < N; ++n)
992   Объявляет — const double maxRadius = mAtlas->maxRadius(n);
993   Объявляет — const bool uniformRadius = math::isApproxEqual(mAtlas->minRadius(n), maxRadius);
994   Объявляет — const openvdb::math::Transform& xform = mAtlas->pointIndexGrid(n).transform();
996   Объявляет — ConstAccessor& acc = *mAccessorList[n];
998   Объявляет — openvdb::CoordBBox inscribedRegion( xform.worldToIndexCellCentered(bbox.min()), xform.worldToIndexCellCentered(bbox.max()));
1002   Вызывает inscribedRegion.expand(-1)
1005   Вызывает point_index_grid_internal::pointIndexSearch(mRangeList, acc, inscribedRegion)
1007   Вызывает searchRegions.clear()
1009   Объявляет — const openvdb::CoordBBox region( xform.worldToIndexCellCentered(bbox.min() - maxRadius), xform.worldToIndexCellCentered(bbox.max() + maxRadius));
1013   Вызывает inscribedRegion.expand(1)
1014   Вызывает point_index_grid_internal::constructExclusiveRegions( searchRegions, region, inscribedRegion)
1017   Операция — using FilterType = particle_atlas_internal::BBoxFilter<ParticleArrayType, IndexType>;
1018   Объявляет — FilterType filter(mRangeList, filteredIndices, bbox, particles, uniformRadius);
1020   Цикл — for (size_t i = 0, I = searchRegions.size(); i < I; ++i)
1021     Вызывает point_index_grid_internal::filteredPointIndexSearch(filter, acc, searchRegions[i])
1025 Вызывает point_index_grid_internal::dequeToArray(filteredIndices, mIndexArray, mIndexArraySize)
1027 Вызывает this->reset()
```

<a id="sym-1873269"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particlesToSdf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 99 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::particlesToSdf(const ParticleListT &,GridT &,InterrupterT * =nullptr)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873336)

Комментарий исходника

```
@brief Populate a scalar, floating-point grid with CSG-unioned level set spheres
described by the given particle positions and radii.
@details For more control over the output, including attribute transfer,
use the ParticlesToLevelSet class directly.
```

<a id="sym-1873270"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particlesToSdf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 106 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::particlesToSdf(const ParticleListT &,GridT &,Real radius,InterrupterT * =nullptr)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873337)

Комментарий исходника

```
@brief Populate a scalar, floating-point grid with fixed-size, CSG-unioned
level set spheres described by the given particle positions and the specified radius.
@details For more control over the output, including attribute transfer,
use the ParticlesToLevelSet class directly.
```

<a id="sym-1873271"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particleTrailsToSdf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 116 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::particleTrailsToSdf(const ParticleListT &,GridT &,Real delta=1,InterrupterT * =nullptr)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873338)

Комментарий исходника

```
@brief Populate a scalar, floating-point grid with CSG-unioned trails
of level set spheres with decreasing radius, where the starting position and radius
and the direction of each trail is given by particle attributes.
@details For more control over the output, including attribute transfer,
use the ParticlesToLevelSet class directly.
@note The @a delta parameter controls the distance between spheres in a trail.
Be careful not to use too small a value.
```

<a id="sym-1873272"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particlesToMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 123 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::particlesToMask(const ParticleListT &,GridT &,InterrupterT * =nullptr)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873339)

Комментарий исходника

```
@brief Activate a boolean grid wherever it intersects the spheres
described by the given particle positions and radii.
@details For more control over the output, including attribute transfer,
use the ParticlesToLevelSet class directly.
```

<a id="sym-1873273"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particlesToMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 130 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::particlesToMask(const ParticleListT &,GridT &,Real radius,InterrupterT * =nullptr)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873340)

Комментарий исходника

```
@brief Activate a boolean grid wherever it intersects the fixed-size spheres
described by the given particle positions and the specified radius.
@details For more control over the output, including attribute transfer,
use the ParticlesToLevelSet class directly.
```

<a id="sym-1873274"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particleTrailsToMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 140 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::particleTrailsToMask(const ParticleListT &,GridT &,Real delta=1,InterrupterT * =nullptr)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873341)

Комментарий исходника

```
@brief Activate a boolean grid wherever it intersects trails of spheres
with decreasing radius, where the starting position and radius and the direction
of each trail is given by particle attributes.
@details For more control over the output, including attribute transfer,
use the ParticlesToLevelSet class directly.
@note The @a delta parameter controls the distance between spheres in a trail.
Be careful not to use too small a value.
```

<a id="sym-1873275"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::ParticlesToLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 192 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::ParticlesToLevelSet(SdfGridT & grid,InterrupterT * interrupt=nullptr)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873293)

Комментарий исходника

```
@brief Constructor using an existing boolean or narrow-band level set grid

@param grid       grid into which particles are rasterized
@param interrupt  callback to interrupt a long-running process

@details If the input grid is already populated with signed distances,
particles are unioned onto the existing level set surface.

@details The width in voxel units of the generated narrow band level set
is given by 2&times;<I>background</I>/<I>dx</I>, where @a background
is the background value stored in the grid and @a dx is the voxel size
derived from the transform associated with the grid.
Also note that &minus;<I>background</I> corresponds to the constant value
inside the generated narrow-band level set.

@note If attribute transfer is enabled, i.e., if @c AttributeT is not @c void,
attributes are generated only for voxels that overlap with particles,
not for any other preexisting voxels (for which no attributes exist!).
```

<a id="sym-1873276"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::~ParticlesToLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 194 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::~ParticlesToLevelSet()
```

AST · строки 194–194

```
194 Операция — delete mBlindGrid
```

<a id="sym-1873277"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::finalize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 204 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::finalize(bool prune=false)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873297)

Комментарий исходника

```
@brief This method syncs up the level set and attribute grids
and therefore needs to be called before any of those grids are
used and after the last call to any of the rasterizer methods.
@details It has no effect or overhead if attribute transfer is disabled
(i.e., if @c AttributeT is @c void) and @a prune is @c false.

@note Avoid calling this method more than once, and call it only after
all the particles have been rasterized.
```

<a id="sym-1873278"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::attributeGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 209 · function

```
AttGridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::attributeGrid()
```

AST · строки 209–209

```
209 Возвращает mAttGrid
```

<a id="sym-1873279"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::getVoxelSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 212 · function

```
Real openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::getVoxelSize() const
```

AST · строки 212–212

```
212 Возвращает mDx
```

<a id="sym-1873280"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::getHalfWidth

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 215 · function

```
Real openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::getHalfWidth() const
```

AST · строки 215–215

```
215 Возвращает mHalfWidth
```

<a id="sym-1873281"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::getRmin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 218 · function

```
Real openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::getRmin() const
```

AST · строки 218–218

```
218 Возвращает mRmin
```

<a id="sym-1873282"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::setRmin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 220 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::setRmin(Real Rmin)
```

AST · строки 220–220

```
220 Записывает в mRmin значение math::Max(Real(0),Rmin)
```

<a id="sym-1873283"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::getRmax

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 223 · function

```
Real openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::getRmax() const
```

AST · строки 223–223

```
223 Возвращает mRmax
```

<a id="sym-1873284"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::setRmax

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 225 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::setRmax(Real Rmax)
```

AST · строки 225–225

```
225 Записывает в mRmax значение math::Max(mRmin,Rmax)
```

<a id="sym-1873285"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::ignoredParticles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 228 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::ignoredParticles() const
```

AST · строки 228–228

```
228 Возвращает mMinCount>0 || mMaxCount>0
```

<a id="sym-1873286"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::getMinCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 231 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::getMinCount() const
```

AST · строки 231–231

```
231 Возвращает mMinCount
```

<a id="sym-1873287"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::getMaxCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 234 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::getMaxCount() const
```

AST · строки 234–234

```
234 Возвращает mMaxCount
```

<a id="sym-1873288"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::getGrainSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 237 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::getGrainSize() const
```

AST · строки 237–237

```
237 Возвращает mGrainSize
```

<a id="sym-1873289"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::setGrainSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 240 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::setGrainSize(int grainSize)
```

Выполняет присваивание mGrainSize из grainSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 240–240

```
240 Записывает в mGrainSize значение grainSize
```

<a id="sym-1873290"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::rasterizeSpheres

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 245 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::rasterizeSpheres(const ParticleListT & pa)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873294)

Комментарий исходника

```
@brief Rasterize each particle as a sphere with the particle's position and radius.
@details For level set output, all spheres are CSG-unioned.
```

<a id="sym-1873291"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::rasterizeSpheres

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 254 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::rasterizeSpheres(const ParticleListT & pa,Real radius)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873295)

Комментарий исходника

```
@brief Rasterize each particle as a sphere with the particle's position
and a fixed radius.
@details For level set output, all spheres are CSG-unioned.

@param pa      particles with positions
@param radius  fixed sphere radius in world units.
```

<a id="sym-1873292"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::rasterizeTrails

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 272 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::rasterizeTrails(const ParticleListT & pa,Real delta=1.0)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873296)

Комментарий исходника

```
@brief Rasterize each particle as a trail comprising the CSG union
of spheres of decreasing radius.

@param pa     particles with position, radius and velocity.
@param delta  controls the distance between sphere instances

@warning Be careful not to use too small values for @a delta,
since this can lead to excessive computation per trail (which the
interrupter can't stop).

@note The direction of a trail is opposite to that of the velocity vector,
and its length is given by the magnitude of the velocity.
The radius at the head of the trail is given by the radius of the particle,
and the radius at the tail is @a Rmin voxel units, which has
a default value of 1.5 corresponding to the Nyquist frequency!
```

<a id="sym-1873293"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::ParticlesToLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 294 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::ParticlesToLevelSet(SdfGridT & grid,InterrupterT * interrupter)
```

AST · строки 294–313

```
294 Инициализирует — : mSdfGrid(&grid), mBlindGrid(nullptr), mInterrupter(interrupter), mDx(grid.voxelSize()[0]), mHalfWidth(grid.background()/mDx), mRmin(1.5),// corresponds to the Nyquist grid sampling frequency mRmax(100.0),// corresponds to a huge particle (probably too large!) mMinCount(0), mMaxCount(0), mGrainSize(1)
306 Если (!mSdfGrid->hasUniformVoxels())
307   Вызывает OPENVDB_THROW(RuntimeError, "ParticlesToLevelSet only supports uniform voxels!")
309 Если (!DisableT::value)
310   Записывает в mBlindGrid значение new BlindGridType(BlindType(grid.background()))
311   Вызывает mBlindGrid->setTransform(mSdfGrid->transform().copy())
```

<a id="sym-1873294"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::rasterizeSpheres

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 318 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::rasterizeSpheres(const ParticleListT & pa)
```

AST · строки 318–327

```
320 Если (DisableT::value)
321   Объявляет — Raster<ParticleListT, SdfGridT> r(*this, mSdfGrid, pa);
322   Вызывает r.rasterizeSpheres()
323 Иначе
324   Объявляет — Raster<ParticleListT, BlindGridType> r(*this, mBlindGrid, pa);
325   Вызывает r.rasterizeSpheres()
```

<a id="sym-1873295"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::rasterizeSpheres

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 332 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::rasterizeSpheres(const ParticleListT & pa,Real radius)
```

AST · строки 332–341

```
334 Если (DisableT::value)
335   Объявляет — Raster<ParticleListT, SdfGridT> r(*this, mSdfGrid, pa);
336   Вызывает r.rasterizeSpheres(radius/mDx)
337 Иначе
338   Объявляет — Raster<ParticleListT, BlindGridType> r(*this, mBlindGrid, pa);
339   Вызывает r.rasterizeSpheres(radius/mDx)
```

<a id="sym-1873296"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::rasterizeTrails

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 346 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::rasterizeTrails(const ParticleListT & pa,Real delta)
```

AST · строки 346–355

```
348 Если (DisableT::value)
349   Объявляет — Raster<ParticleListT, SdfGridT> r(*this, mSdfGrid, pa);
350   Вызывает r.rasterizeTrails(delta)
351 Иначе
352   Объявляет — Raster<ParticleListT, BlindGridType> r(*this, mBlindGrid, pa);
353   Вызывает r.rasterizeTrails(delta)
```

<a id="sym-1873297"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::finalize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 360 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::finalize(bool prune)
```

AST с фрагментами · строки 360–461

```
362 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN if (!mBlindGrid)
365 Если (prune)
366   Если (OutputIsMask)
367     Вызывает tools::prune(mSdfGrid->tree())
368   Иначе
369     Вызывает tools::pruneLevelSet(mSdfGrid->tree())
372 Завершает вызов без значения
375 Если (prune)
375   Вызывает tools::prune(mBlindGrid->tree())
377 Операция — using AttTreeT = typename AttGridType::TreeType;
378 Операция — using AttLeafT = typename AttTreeT::LeafNodeType;
379 Операция — using BlindTreeT = typename BlindGridType::TreeType;
380 Операция — using BlindLeafIterT = typename BlindTreeT::LeafCIter;
381 Операция — using BlindLeafT = typename BlindTreeT::LeafNodeType;
382 Операция — using SdfTreeT = typename SdfGridType::TreeType;
383 Операция — using SdfLeafT = typename SdfTreeT::LeafNodeType;
386 Объявляет — const BlindTreeT& blindTree = mBlindGrid->tree();
389 Объявляет — typename AttTreeT::Ptr attTree(new AttTreeT( blindTree, blindTree.background().blind(), openvdb::TopologyCopy()));
392 Обновляет mAttGrid операцией = typename с AttGridType::Ptr(new AttGridType(attTree))
393 Вызывает mAttGrid->setTransform(mBlindGrid->transform().copy())
395 Объявляет — typename SdfTreeT::Ptr sdfTree;
398 Если (OutputIsMask)
399   Вызывает sdfTree.reset(new SdfTreeT(blindTree, /*off=*/SdfType(0), /*on=*/SdfType(1), TopologyCopy()))
403   Объявляет — tree::LeafManager<AttTreeT> leafNodes(*attTree);
404   Вызывает leafNodes.foreach([&](AttLeafT& attLeaf, size_t /*leafIndex*/) { if (const auto* blindLeaf = blindTree.probeConstLeaf(attLeaf.origin())) { for (auto iter = attLeaf.beginValueOn(); iter; ++iter) { const auto pos = iter.pos(); attLeaf.setValueOnly(pos, blindLeaf->getValue(pos).blind()); } } })
413   Объявляет — const auto blindAcc = mBlindGrid->getConstAccessor();
414   Объявляет — auto iter = attTree->beginValueOn();
415   Вызывает iter.setMaxDepth(AttTreeT::ValueOnIter::LEAF_DEPTH - 1)
416   Цикл — for ( ; iter; ++iter)
417     Вызывает iter.modifyValue([&](AttType& v) { v = blindAcc.getValue(iter.getCoord()).blind(); })
419 Иначе
422   Вызывает sdfTree.reset(new SdfTreeT(blindTree, blindTree.background().visible(), TopologyCopy()))
423   Цикл — for (BlindLeafIterT n = blindTree.cbeginLeaf(); n; ++n)
424     Объявляет — const BlindLeafT& leaf = *n;
425     Объявляет — const openvdb::Coord xyz = leaf.origin();
427     Объявляет — SdfLeafT* sdfLeaf = sdfTree->probeLeaf(xyz);
428     Объявляет — AttLeafT* attLeaf = attTree->probeLeaf(xyz);
430     Объявляет — typename BlindLeafT::ValueOnCIter m=leaf.cbeginValueOn();
431     Если (!m)
432       Цикл — for (openvdb::Index k = 0; k!=BlindLeafT::SIZE; ++k)
433         Объявляет — const BlindType& v = leaf.getValue(k);
434         Вызывает sdfLeaf->setValueOnly(k, v.visible())
435         Вызывает attLeaf->setValueOnly(k, v.blind())
437     Иначе
438       Цикл — for(; m; ++m)
439         Объявляет — const openvdb::Index k = m.pos();
440         Объявляет — const BlindType& v = *m;
441         Вызывает sdfLeaf->setValueOnly(k, v.visible())
442         Вызывает attLeaf->setValueOnly(k, v.blind())
446   Вызывает tools::signedFloodFill(*sdfTree)
449 Если (mSdfGrid->empty())
450   Вызывает mSdfGrid->setTree(sdfTree)
451 Иначе
452   Если (OutputIsMask)
453     Вызывает mSdfGrid->tree().topologyUnion(*sdfTree)
454     Вызывает tools::prune(mSdfGrid->tree())
455   Иначе
456     Вызывает tools::csgUnion(mSdfGrid->tree(), *sdfTree, /*prune=*/true)
460 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1873298"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::finalize::__anon385484560102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 404 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::finalize::__anon385484560102(AttLeafT& attLeaf, size_t )
```

Лямбда AST · строки 404–411

```
404 Захват лямбды — [&]
405 Если (const auto* blindLeaf = blindTree.probeConstLeaf(attLeaf.origin()))
406   Цикл — for (auto iter = attLeaf.beginValueOn(); iter; ++iter)
407     Объявляет — const auto pos = iter.pos();
408     Вызывает attLeaf.setValueOnly(pos, blindLeaf->getValue(pos).blind())
```

<a id="sym-1873299"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::finalize::__anon385484560202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 417 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::finalize::__anon385484560202(AttType& v)
```

Лямбда AST · строки 417–417

```
417 Захват лямбды — [&]
417 Записывает в v значение blindAcc.getValue(iter.getCoord()).blind()
```

<a id="sym-1873300"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::Raster

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 486 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::Raster(ParticlesToLevelSetT & parent,GridT * grid,const ParticleListT & particles)
```

AST · строки 486–497

```
487 Инициализирует — : mParent(parent) , mParticles(particles) , mGrid(grid) , mMap(*(mGrid->transform().baseMap())) , mMinCount(0) , mMaxCount(0) , mIsCopy(false)
495 Записывает в mPointPartitioner значение new PointPartitionerT
496 Вызывает mPointPartitioner->construct(particles, mGrid->transform())
```

<a id="sym-1873301"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::Raster

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 500 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::Raster(Raster & other,tbb::split)
```

AST · строки 500–512

```
501 Инициализирует — : mParent(other.mParent) , mParticles(other.mParticles) , mGrid(new GridT(*other.mGrid, openvdb::ShallowCopy())) , mMap(other.mMap) , mMinCount(0) , mMaxCount(0) , mTask(other.mTask) , mIsCopy(true) , mPointPartitioner(other.mPointPartitioner)
511 Вызывает mGrid->newTree()
```

<a id="sym-1873302"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::~Raster

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 514 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::~Raster()
```

AST · строки 514–523

```
518 Если (mIsCopy)
519   Операция — delete mGrid
520 Иначе
521   Операция — delete mPointPartitioner
```

<a id="sym-1873303"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::rasterizeSpheres

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 525 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::rasterizeSpheres()
```

AST · строки 525–534

```
527 Записывает в mMinCount значение mMaxCount = 0
528 Если (mParent.mInterrupter)
529   Вызывает mParent.mInterrupter->start("Rasterizing particles to level set using spheres")
531 Записывает в mTask значение std::bind(&Raster::rasterSpheres, std::placeholders::_1, std::placeholders::_2)
532 Вызывает this->cook()
533 Если (mParent.mInterrupter)
533   Вызывает mParent.mInterrupter->end()
```

<a id="sym-1873304"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::rasterizeSpheres

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 536 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::rasterizeSpheres(Real radius)
```

AST · строки 536–553

```
538 Записывает в mMinCount значение radius < mParent.mRmin ? mParticles.size() : 0
539 Записывает в mMaxCount значение radius > mParent.mRmax ? mParticles.size() : 0
540 Если (mMinCount>0 || mMaxCount>0)
541   Записывает в mParent.mMinCount значение mMinCount
542   Записывает в mParent.mMaxCount значение mMaxCount
543 Иначе
544   Если (mParent.mInterrupter)
545     Вызывает mParent.mInterrupter->start( "Rasterizing particles to level set using const spheres")
548   Записывает в mTask значение std::bind(&Raster::rasterFixedSpheres, std::placeholders::_1, std::placeholders::_2, radius)
550   Вызывает this->cook()
551   Если (mParent.mInterrupter)
551     Вызывает mParent.mInterrupter->end()
```

<a id="sym-1873305"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::rasterizeTrails

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 555 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::rasterizeTrails(Real delta=1.0)
```

AST · строки 555–565

```
557 Записывает в mMinCount значение mMaxCount = 0
558 Если (mParent.mInterrupter)
559   Вызывает mParent.mInterrupter->start("Rasterizing particles to level set using trails")
561 Записывает в mTask значение std::bind(&Raster::rasterTrails, std::placeholders::_1, std::placeholders::_2, delta)
563 Вызывает this->cook()
564 Если (mParent.mInterrupter)
564   Вызывает mParent.mInterrupter->end()
```

<a id="sym-1873306"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 568 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::operator ()(const tbb::blocked_range<size_t> & r)
```

AST · строки 568–574

```
570 Вызывает OPENVDB_ASSERT(mTask)
571 Вызывает mTask(this, r)
572 Записывает в mParent.mMinCount значение mMinCount
573 Записывает в mParent.mMaxCount значение mMaxCount
```

<a id="sym-1873307"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 577 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::join(Raster & other)
```

AST с фрагментами · строки 577–592

```
579 Вложенное определение — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN
586 Операция — else { tools::csgUnion(*mGrid, *other.mGrid, /*prune=*/true)
```

<a id="sym-1873308"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 596 · function

```
Raster & openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::operator =(const Raster &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 596–596

```
596 Возвращает *this
```

<a id="sym-1873309"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::ignoreParticle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 599 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::ignoreParticle(Real R)
```

AST · строки 599–610

```
601 Если (R < mParent.mRmin)
602   Операция — ++mMinCount
603   Возвращает true
605 Если (R > mParent.mRmax)
606   Операция — ++mMaxCount
607   Возвращает true
609 Возвращает false
```

<a id="sym-1873310"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::rasterSpheres

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 614 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::rasterSpheres(const tbb::blocked_range<size_t> & r)
```

AST · строки 614–637

```
616 Объявляет — AccessorT acc = mGrid->getAccessor();
617 Объявляет — bool run = true;
618 Объявляет — const Real invDx = 1 / mParent.mDx;
619 Объявляет — AttT att;
620 Объявляет — Vec3R pos;
621 Объявляет — Real rad;
624 Цикл — for (size_t n = r.begin(), N = r.end(); n < N; ++n)
626   Объявляет — typename PointPartitionerT::IndexIterator iter = mPointPartitioner->indices(n);
627   Цикл — for ( ; run && iter; ++iter)
628     Объявляет — const Index32& id = *iter;
629     Вызывает mParticles.getPosRad(id, pos, rad)
630     Объявляет — const Real R = invDx * rad;
631     Если (this->ignoreParticle(R))
631       Переходит к следующей итерации — continue;
632     Объявляет — const Vec3R P = mMap.applyInverseMap(pos);
633     Вызывает this->getAtt<DisableT>(id, att)
634     Записывает в run значение this->makeSphere(P, R, att, acc)
```

<a id="sym-1873311"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::rasterFixedSpheres

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 642 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::rasterFixedSpheres(const tbb::blocked_range<size_t> & r,Real R)
```

AST · строки 642–659

```
644 Объявляет — AccessorT acc = mGrid->getAccessor();
645 Объявляет — AttT att;
646 Объявляет — Vec3R pos;
649 Цикл — for (size_t n = r.begin(), N = r.end(); n < N; ++n)
651   Цикл — for (auto iter = mPointPartitioner->indices(n); iter; ++iter)
652     Объявляет — const Index32& id = *iter;
653     Вызывает this->getAtt<DisableT>(id, att)
654     Вызывает mParticles.getPos(id, pos)
655     Объявляет — const Vec3R P = mMap.applyInverseMap(pos);
656     Вызывает this->makeSphere(P, R, att, acc)
```

<a id="sym-1873312"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::rasterTrails

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 664 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::rasterTrails(const tbb::blocked_range<size_t> & r,Real delta)
```

AST · строки 664–698

```
666 Объявляет — AccessorT acc = mGrid->getAccessor();
667 Объявляет — bool run = true;
668 Объявляет — AttT att;
669 Объявляет — Vec3R pos, vel;
670 Объявляет — Real rad;
671 Объявляет — const Vec3R origin = mMap.applyInverseMap(Vec3R(0,0,0));
672 Объявляет — const Real Rmin = mParent.mRmin, invDx = 1 / mParent.mDx;
675 Цикл — for (size_t n = r.begin(), N = r.end(); n < N; ++n)
677   Объявляет — typename PointPartitionerT::IndexIterator iter = mPointPartitioner->indices(n);
678   Цикл — for ( ; run && iter; ++iter)
679     Объявляет — const Index32& id = *iter;
680     Вызывает mParticles.getPosRadVel(id, pos, rad, vel)
681     Объявляет — const Real R0 = invDx * rad;
682     Если (this->ignoreParticle(R0))
682       Переходит к следующей итерации — continue;
683     Вызывает this->getAtt<DisableT>(id, att)
684     Объявляет — const Vec3R P0 = mMap.applyInverseMap(pos);
685     Объявляет — const Vec3R V = mMap.applyInverseMap(vel) - origin;
686     Объявляет — const Real speed = V.length(), invSpeed = 1.0 / speed;
687     Объявляет — const Vec3R Nrml = -V * invSpeed;
688     Объявляет — Vec3R P = P0;
689     Объявляет — Real R = R0, d = 0;
690     Цикл с условием — while (run && d <= speed)
691       Записывает в run значение this->makeSphere(P, R, att, acc)
692       Обновляет P операцией += с 0.5 * delta * R * Nrml
693       Записывает в d значение (P - P0).length()
694       Записывает в R значение R0 - (R0 - Rmin) * d * invSpeed
```

<a id="sym-1873313"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::cook

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 700 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::cook()
```

AST · строки 700–711

```
703 Объявляет — const Index32 bucketCount = Index32(mPointPartitioner->size());
705 Если (mParent.mGrainSize>0)
706   Вызывает tbb::parallel_reduce( tbb::blocked_range<size_t>(0, bucketCount, mParent.mGrainSize), *this)
708 Иначе
709   Вызывает (*this)(tbb::blocked_range<size_t>(0, bucketCount))
```

<a id="sym-1873314"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::makeSphere

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 729 · function

```
std::enable_if<!IsMaskT,bool>::type openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::makeSphere(const Vec3R & P,Real R,const AttT & att,AccessorT & acc)
```

AST с фрагментами · строки 729–777

```
731 Объявляет — const Real dx = mParent.mDx, w = mParent.mHalfWidth, max = R + w, // maximum distance in voxel units max2 = math::Pow2(max), // square of maximum distance in voxel units min2 = math::Pow2(math::Max(Real(0), R - w));
738 Объявляет — const Coord lo(math::Floor(P[0]-max),math::Floor(P[1]-max),math::Floor(P[2]-max)), hi(math::Ceil( P[0]+max),math::Ceil( P[1]+max),math::Ceil( P[2]+max));
741 Объявляет — const ValueT inside = -mGrid->background();
743 Объявляет — ValueT v;
744 Объявляет — size_t count = 0;
745 Цикл — for (Coord c = lo; c.x() <= hi.x(); ++c.x())
747   Если (!(count++ & ((1<<5)-1)) && util::wasInterrupted(mParent.mInterrupter))
748     Вызывает thread::cancelGroupExecution()
749     Возвращает false
751   Объявляет — const Real x2 = math::Pow2(c.x() - P[0]);
752   Цикл — for (c.y() = lo.y(); c.y() <= hi.y(); ++c.y())
753     Объявляет — const Real x2y2 = x2 + math::Pow2(c.y() - P[1]);
754     Цикл — for (c.z() = lo.z(); c.z() <= hi.z(); ++c.z())
755       Объявляет — const Real x2y2z2 = x2y2 + math::Pow2(c.z()-P[2]);
756       Ветка препроцессора — #if defined __INTEL_COMPILER
757         Вызывает _Pragma("warning (push)")
758         Вызывает _Pragma("warning (disable:186)")
760       Если (x2y2z2 >= max2 || (!acc.probeValue(c, v) && (v < ValueT(0))))
761         Переходит к следующей итерации — continue;
762       Ветка препроцессора — #if defined __INTEL_COMPILER
763         Вызывает _Pragma("warning (pop)")
765       Если (x2y2z2 <= min2)
766         Вызывает acc.setValueOff(c, inside)
767         Переходит к следующей итерации — continue;
771       Объявляет — const ValueT d = Merge(static_cast<SdfT>(dx*(math::Sqrt(x2y2z2)-R)), att);
772       Если (d < v)
772         Вызывает acc.setValue(c, d)
776 Возвращает true
```

<a id="sym-1873315"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::makeSphere

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 783 · function

```
std::enable_if<IsMaskT,bool>::type openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::makeSphere(const Vec3R & p,Real r,const AttT & att,AccessorT & acc)
```

AST · строки 783–834

```
785 Объявляет — const Real rSquared = r * r, // sphere radius squared, in voxel units inW = r / math::Sqrt(6.0);
788 Объявляет — const Coord // Bounding box of the sphere outLo(math::Floor(p[0] - r), math::Floor(p[1] - r), math::Floor(p[2] - r)), outHi(math::Ceil(p[0] + r), math::Ceil(p[1] + r), math::Ceil(p[2] + r)), // Bounds of the inscribed cube inLo(math::Ceil(p[0] - inW), math::Ceil(p[1] - inW), math::Ceil(p[2] - inW)), inHi(math::Floor(p[0] + inW), math::Floor(p[1] + inW), math::Floor(p[2] + inW));
797 Объявляет — const std::vector<CoordBBox> padding{ CoordBBox(outLo.x(), outLo.y(), outLo.z(), inLo.x()-1, outHi.y(), outHi.z()), CoordBBox(inHi.x()+1, outLo.y(), outLo.z(), outHi.x(), outHi.y(), outHi.z()), CoordBBox(outLo.x(), outLo.y(), outLo.z(), outHi.x(), inLo.y()-1, outHi.z()), CoordBBox(outLo.x(), inHi.y()+1, outLo.z(), outHi.x(), outHi.y(), outHi.z()), CoordBBox(outLo.x(), outLo.y(), outLo.z(), outHi.x(), outHi.y(), inLo.z()-1), CoordBBox(outLo.x(), outLo.y(), inHi.z()+1, outHi.x(), outHi.y(), outHi.z()), };
805 Объявляет — const ValueT onValue = Merge(SdfT(1), att);
809 Вызывает acc.tree().sparseFill(CoordBBox(inLo, inHi), onValue)
812 Перебор — for (const auto& bbox: padding)
813   Если (util::wasInterrupted(mParent.mInterrupter))
814     Вызывает thread::cancelGroupExecution()
815     Возвращает false
817   Объявляет — const Coord &bmin = bbox.min(), &bmax = bbox.max();
818   Объявляет — Coord c;
819   Объявляет — Real cx, cy, cz;
820   Цикл — for (c = bmin, cx = c.x(); c.x() <= bmax.x(); ++c.x(), cx += 1)
821     Объявляет — const Real x2 = math::Pow2(cx - p[0]);
822     Цикл — for (c.y() = bmin.y(), cy = c.y(); c.y() <= bmax.y(); ++c.y(), cy += 1)
823       Объявляет — const Real x2y2 = x2 + math::Pow2(cy - p[1]);
824       Цикл — for (c.z() = bmin.z(), cz = c.z(); c.z() <= bmax.z(); ++c.z(), cz += 1)
825         Объявляет — const Real x2y2z2 = x2y2 + math::Pow2(cz - p[2]);
826         Если (x2y2z2 < rSquared)
827           Вызывает acc.setValue(c, onValue)
833 Возвращает true
```

<a id="sym-1873316"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::getAtt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 840 · function

```
std::enable_if<DisableType::value>::type openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::getAtt(size_t,AttT &) const
```

AST · строки 840–840

```
840 Пустое тело функции.
```

<a id="sym-1873317"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::getAtt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 844 · function

```
std::enable_if<!DisableType::value>::type openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::getAtt(size_t n,AttT & a) const
```

Передаёт управление mParticles.getAtt с аргументами n, a. Сам вызов записан как отдельная инструкция.

AST · строки 844–844

```
844 Вызывает mParticles.getAtt(n, a)
```

<a id="sym-1873318"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::Merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 848 · function

```
std::enable_if<std::is_same<T,ValueT>::value,ValueT>::type openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::Merge(T s,const AttT &) const
```

AST · строки 848–848

```
848 Возвращает s
```

<a id="sym-1873319"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::Merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 852 · function

```
std::enable_if<!std::is_same<T,ValueT>::value,ValueT>::type openvdb::OPENVDB_VERSION_NAME::tools::ParticlesToLevelSet::Raster::Merge(T s,const AttT & a) const
```

Возвращает результат ValueT с аргументами s,a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 852–852

```
852 Возвращает ValueT(s,a)
```

<a id="sym-1873320"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::BlindData::BlindData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 883 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::BlindData::BlindData()
```

AST · строки 883–883

```
883 Пустое тело функции.
```

<a id="sym-1873321"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::BlindData::BlindData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 884 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::BlindData::BlindData(VisibleT v)
```

AST · строки 884–884

```
884 Инициализирует — : mVisible(v), mBlind(zeroVal<BlindType>())
884 Пустое тело функции.
```

<a id="sym-1873322"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::BlindData::BlindData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 885 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::BlindData::BlindData(VisibleT v,BlindT b)
```

AST · строки 885–885

```
885 Инициализирует — : mVisible(v), mBlind(b)
885 Пустое тело функции.
```

<a id="sym-1873323"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::BlindData::BlindData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 886 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::BlindData::BlindData(const BlindData &)
```

Явное объявление · строки 886–886

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1873324"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::BlindData::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 887 · prototype

```
BlindData & openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::BlindData::operator =(const BlindData &)
```

Явное объявление · строки 887–887

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1873325"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::BlindData::visible

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 888 · function

```
const VisibleT & openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::BlindData::visible() const
```

Границы Ctags · строки 888–888

```
888 Возвращает mVisible
```

<a id="sym-1873326"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::BlindData::blind

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 889 · function

```
const BlindT & openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::BlindData::blind() const
```

Границы Ctags · строки 889–889

```
889 Возвращает mBlind
```

<a id="sym-1873327"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::BlindData::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 891 · function

```
OPENVDB_NO_FP_EQUALITY_WARNING_BEGIN bool openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::BlindData::operator ==(const BlindData & rhs) const
```

Результат определяет оператор == для левого операнда mVisible и правого операнда rhs.mVisible.

AST · строки 891–891

```
891 Возвращает mVisible == rhs.mVisible
```

<a id="sym-1873328"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::BlindData::operator <

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 893 · function

```
OPENVDB_NO_FP_EQUALITY_WARNING_END bool openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::BlindData::operator <(const BlindData & rhs) const
```

Результат определяет оператор < для левого операнда mVisible и правого операнда rhs.mVisible.

AST · строки 893–893

```
893 Возвращает mVisible < rhs.mVisible
```

<a id="sym-1873329"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::BlindData::operator >

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 894 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::BlindData::operator >(const BlindData & rhs) const
```

Результат определяет оператор > для левого операнда mVisible и правого операнда rhs.mVisible.

AST · строки 894–894

```
894 Возвращает mVisible > rhs.mVisible
```

<a id="sym-1873330"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::BlindData::operator +

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 895 · function

```
BlindData openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::BlindData::operator +(const BlindData & rhs) const
```

Возвращает результат BlindData с аргументами mVisible + rhs.mVisible. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 895–895

```
895 Возвращает BlindData(mVisible + rhs.mVisible)
```

<a id="sym-1873331"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::BlindData::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 896 · function

```
BlindData openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::BlindData::operator -(const BlindData & rhs) const
```

Возвращает результат BlindData с аргументами mVisible - rhs.mVisible. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 896–896

```
896 Возвращает BlindData(mVisible - rhs.mVisible)
```

<a id="sym-1873332"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::BlindData::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 897 · function

```
BlindData openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::BlindData::operator -() const
```

Возвращает результат BlindData с аргументами -mVisible, mBlind. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 897–897

```
897 Возвращает BlindData(-mVisible, mBlind)
```

<a id="sym-1873333"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::operator <<

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 907 · function

```
std::ostream & openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::operator <<(std::ostream & ostr,const BlindData<VisibleT,BlindT> & rhs)
```

Границы Ctags · строки 907–911

```
909 Операция — ostr << rhs.visible()
910 Возвращает ostr
```

<a id="sym-1873334"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::Abs

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 916 · function

```
BlindData<VisibleT,BlindT> openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::Abs(const BlindData<VisibleT,BlindT> & x)
```

AST · строки 916–919

```
918 Возвращает BlindData<VisibleT, BlindT>(math::Abs(x.visible()), x.blind())
```

<a id="sym-1873335"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::operator +

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 925 · function

```
BlindData<VisibleT,BlindT> openvdb::OPENVDB_VERSION_NAME::tools::p2ls_internal::operator +(const BlindData<VisibleT,BlindT> & x,const T & rhs)
```

AST · строки 925–928

```
927 Возвращает BlindData<VisibleT, BlindT>(x.visible() + static_cast<VisibleT>(rhs), x.blind())
```

<a id="sym-1873336"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particlesToSdf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 941 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::particlesToSdf(const ParticleListT & plist,GridT & grid,InterrupterT * interrupt)
```

AST · строки 941–954

```
943 Операция — static_assert(std::is_floating_point<typename GridT::ValueType>::value, "particlesToSdf requires an SDF grid with floating-point values");
946 Если (grid.getGridClass() != GRID_LEVEL_SET)
947   Вызывает OPENVDB_LOG_WARN("particlesToSdf requires a level set grid;" " try Grid::setGridClass(openvdb::GRID_LEVEL_SET)")
951 Объявляет — ParticlesToLevelSet<GridT> p2ls(grid, interrupt);
952 Вызывает p2ls.rasterizeSpheres(plist)
953 Вызывает tools::pruneLevelSet(grid.tree())
```

<a id="sym-1873337"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particlesToSdf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 958 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::particlesToSdf(const ParticleListT & plist,GridT & grid,Real radius,InterrupterT * interrupt)
```

AST · строки 958–971

```
960 Операция — static_assert(std::is_floating_point<typename GridT::ValueType>::value, "particlesToSdf requires an SDF grid with floating-point values");
963 Если (grid.getGridClass() != GRID_LEVEL_SET)
964   Вызывает OPENVDB_LOG_WARN("particlesToSdf requires a level set grid;" " try Grid::setGridClass(openvdb::GRID_LEVEL_SET)")
968 Объявляет — ParticlesToLevelSet<GridT> p2ls(grid, interrupt);
969 Вызывает p2ls.rasterizeSpheres(plist, radius)
970 Вызывает tools::pruneLevelSet(grid.tree())
```

<a id="sym-1873338"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particleTrailsToSdf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 975 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::particleTrailsToSdf(const ParticleListT & plist,GridT & grid,Real delta,InterrupterT * interrupt)
```

AST · строки 975–988

```
977 Операция — static_assert(std::is_floating_point<typename GridT::ValueType>::value, "particleTrailsToSdf requires an SDF grid with floating-point values");
980 Если (grid.getGridClass() != GRID_LEVEL_SET)
981   Вызывает OPENVDB_LOG_WARN("particlesToSdf requires a level set grid;" " try Grid::setGridClass(openvdb::GRID_LEVEL_SET)")
985 Объявляет — ParticlesToLevelSet<GridT> p2ls(grid, interrupt);
986 Вызывает p2ls.rasterizeTrails(plist, delta)
987 Вызывает tools::pruneLevelSet(grid.tree())
```

<a id="sym-1873339"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particlesToMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 992 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::particlesToMask(const ParticleListT & plist,GridT & grid,InterrupterT * interrupt)
```

AST · строки 992–999

```
994 Операция — static_assert(std::is_same<bool, typename GridT::ValueType>::value, "particlesToMask requires a boolean-valued grid");
996 Объявляет — ParticlesToLevelSet<GridT> p2ls(grid, interrupt);
997 Вызывает p2ls.rasterizeSpheres(plist)
998 Вызывает tools::prune(grid.tree())
```

<a id="sym-1873340"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particlesToMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 1003 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::particlesToMask(const ParticleListT & plist,GridT & grid,Real radius,InterrupterT * interrupt)
```

AST · строки 1003–1010

```
1005 Операция — static_assert(std::is_same<bool, typename GridT::ValueType>::value, "particlesToMask requires a boolean-valued grid");
1007 Объявляет — ParticlesToLevelSet<GridT> p2ls(grid, interrupt);
1008 Вызывает p2ls.rasterizeSpheres(plist, radius)
1009 Вызывает tools::prune(grid.tree())
```

<a id="sym-1873341"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::particleTrailsToMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ParticlesToLevelSet.h, строка 1014 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::particleTrailsToMask(const ParticleListT & plist,GridT & grid,Real delta,InterrupterT * interrupt)
```

AST · строки 1014–1021

```
1016 Операция — static_assert(std::is_same<bool, typename GridT::ValueType>::value, "particleTrailsToMask requires a boolean-valued grid");
1018 Объявляет — ParticlesToLevelSet<GridT> p2ls(grid, interrupt);
1019 Вызывает p2ls.rasterizeTrails(plist, delta)
1020 Вызывает tools::prune(grid.tree())
```

<a id="sym-1873342"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ClosestPointProjector::ClosestPointProjector

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointAdvect.h, строка 44 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ClosestPointProjector::ClosestPointProjector()
```

AST · строки 44–47

```
44 Инициализирует — : mCptIterations(0)
46 Пустое тело функции.
```

<a id="sym-1873343"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ClosestPointProjector::ClosestPointProjector

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointAdvect.h, строка 48 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ClosestPointProjector::ClosestPointProjector(const CptGridType & cptGrid,int n)
```

AST · строки 48–53

```
48 Инициализирует — : mCptGrid(&cptGrid), mCptAccessor(cptGrid.getAccessor()), mCptIterations(n)
52 Пустое тело функции.
```

<a id="sym-1873344"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ClosestPointProjector::ClosestPointProjector

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointAdvect.h, строка 54 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ClosestPointProjector::ClosestPointProjector(const ClosestPointProjector & other)
```

AST · строки 54–59

```
54 Инициализирует — : mCptGrid(other.mCptGrid), mCptAccessor(mCptGrid->getAccessor()), mCptIterations(other.mCptIterations)
58 Пустое тело функции.
```

<a id="sym-1873345"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ClosestPointProjector::setConstraintIterations

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointAdvect.h, строка 60 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ClosestPointProjector::setConstraintIterations(unsigned int cptIterations)
```

Выполняет присваивание mCptIterations из cptIterations. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–60

```
60 Записывает в mCptIterations значение cptIterations
```

<a id="sym-1873346"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ClosestPointProjector::numIterations

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointAdvect.h, строка 61 · function

```
unsigned int openvdb::OPENVDB_VERSION_NAME::tools::ClosestPointProjector::numIterations()
```

AST · строки 61–61

```
61 Возвращает mCptIterations
```

<a id="sym-1873347"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ClosestPointProjector::projectToConstraintSurface

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointAdvect.h, строка 65 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ClosestPointProjector::projectToConstraintSurface(LocationType & W) const
```

AST · строки 65–79

```
71 Объявляет — CptValueType result(W[0], W[1],W[2]);
72 Цикл — for (unsigned int i = 0; i < mCptIterations; ++i)
73   Объявляет — const Vec3R location = mCptGrid->worldToIndex(Vec3R(result[0], result[1], result[2]));
74   Вызывает BoxSampler::sample<CptAccessor>(mCptAccessor, location, result)
76 Записывает в W[0] значение result[0]
77 Записывает в W[1] значение result[1]
78 Записывает в W[2] значение result[2]
```

<a id="sym-1873348"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointAdvect::PointAdvect

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointAdvect.h, строка 123 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::PointAdvect::PointAdvect(const GridT & velGrid,InterrupterType * interrupter=nullptr)
```

AST · строки 123–130

```
123 Инициализирует — : mVelGrid(&velGrid), mPoints(nullptr), mIntegrationOrder(1), mThreaded(true), mInterrupter(interrupter)
129 Пустое тело функции.
```

<a id="sym-1873349"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointAdvect::PointAdvect

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointAdvect.h, строка 131 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::PointAdvect::PointAdvect(const PointAdvect & other)
```

AST · строки 131–140

```
131 Инициализирует — : mVelGrid(other.mVelGrid), mPoints(other.mPoints), mDt(other.mDt), mAdvIterations(other.mAdvIterations), mIntegrationOrder(other.mIntegrationOrder), mThreaded(other.mThreaded), mInterrupter(other.mInterrupter)
139 Пустое тело функции.
```

<a id="sym-1873350"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointAdvect::~PointAdvect

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointAdvect.h, строка 141 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::PointAdvect::~PointAdvect()
```

AST · строки 141–143

```
142 Пустое тело функции.
```

<a id="sym-1873351"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointAdvect::earlyOut

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointAdvect.h, строка 145 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointAdvect::earlyOut() const
```

AST · строки 145–145

```
145 Возвращает (mIntegrationOrder==0)
```

<a id="sym-1873352"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointAdvect::setThreaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointAdvect.h, строка 147 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointAdvect::setThreaded(bool threaded)
```

Выполняет присваивание mThreaded из threaded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–147

```
147 Записывает в mThreaded значение threaded
```

<a id="sym-1873353"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointAdvect::getThreaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointAdvect.h, строка 148 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointAdvect::getThreaded()
```

AST · строки 148–148

```
148 Возвращает mThreaded
```

<a id="sym-1873354"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointAdvect::setIntegrationOrder

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointAdvect.h, строка 149 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointAdvect::setIntegrationOrder(unsigned int order)
```

Выполняет присваивание mIntegrationOrder из order. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–149

```
149 Записывает в mIntegrationOrder значение order
```

<a id="sym-1873355"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointAdvect::advect

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointAdvect.h, строка 152 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointAdvect::advect(PointListT & points,float dt,unsigned int advIterations=1)
```

AST · строки 152–166

```
154 Если (this->earlyOut())
154   Завершает вызов без значения
155 Записывает в mPoints значение &points
156 Записывает в mDt значение dt
157 Записывает в mAdvIterations значение advIterations
159 Если (mInterrupter)
159   Вызывает mInterrupter->start("Advecting points by OpenVDB velocity field: ")
160 Если (mThreaded)
161   Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, mPoints->size()), *this)
162 Иначе
163   Вызывает (*this)(tbb::blocked_range<size_t>(0, mPoints->size()))
165 Если (mInterrupter)
165   Вызывает mInterrupter->end()
```

<a id="sym-1873356"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointAdvect::operator () 

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointAdvect.h, строка 169 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointAdvect::operator () (const tbb::blocked_range<size_t> & range) const
```

AST · строки 169–222

```
171 Если (mInterrupter && mInterrupter->wasInterrupted())
172   Вызывает thread::cancelGroupExecution()
175 Объявляет — VelocityFieldIntegrator velField(*mVelGrid);
176 Выбор ветви — switch (mIntegrationOrder)
177   Ветка 1
179     Цикл — for (size_t n = range.begin(); n != range.end(); ++n)
180       Объявляет — LocationType& X0 = (*mPoints)[n];
182       Цикл — for (unsigned int i = 0; i < mAdvIterations; ++i)
183         Вызывает velField.template rungeKutta<1>(mDt, X0)
187     Выходит из ближайшего цикла или switch — break;
188   Ветка 2
190     Цикл — for (size_t n = range.begin(); n != range.end(); ++n)
191       Объявляет — LocationType& X0 = (*mPoints)[n];
193       Цикл — for (unsigned int i = 0; i < mAdvIterations; ++i)
194         Вызывает velField.template rungeKutta<2>(mDt, X0)
198     Выходит из ближайшего цикла или switch — break;
199   Ветка 3
201     Цикл — for (size_t n = range.begin(); n != range.end(); ++n)
202       Объявляет — LocationType& X0 = (*mPoints)[n];
204       Цикл — for (unsigned int i = 0; i < mAdvIterations; ++i)
205         Вызывает velField.template rungeKutta<3>(mDt, X0)
209     Выходит из ближайшего цикла или switch — break;
210   Ветка 4
212     Цикл — for (size_t n = range.begin(); n != range.end(); ++n)
213       Объявляет — LocationType& X0 = (*mPoints)[n];
215       Цикл — for (unsigned int i = 0; i < mAdvIterations; ++i)
216         Вызывает velField.template rungeKutta<4>(mDt, X0)
220     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1873357"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConstrainedPointAdvect::ConstrainedPointAdvect

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointAdvect.h, строка 257 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ConstrainedPointAdvect::ConstrainedPointAdvect(const GridType & velGrid,const GridType & cptGrid,int cptn,InterrupterType * interrupter=nullptr)
```

AST · строки 257–264

```
258 Инициализирует — : mVelGrid(&velGrid), mCptGrid(&cptGrid), mCptIter(cptn), mInterrupter(interrupter)
263 Пустое тело функции.
```

<a id="sym-1873358"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConstrainedPointAdvect::ConstrainedPointAdvect

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointAdvect.h, строка 265 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ConstrainedPointAdvect::ConstrainedPointAdvect(const ConstrainedPointAdvect & other)
```

AST · строки 265–276

```
265 Инициализирует — : mVelGrid(other.mVelGrid), mCptGrid(other.mCptGrid), mCptIter(other.mCptIter), mPoints(other.mPoints), mDt(other.mDt), mAdvIterations(other.mAdvIterations), mIntegrationOrder(other.mIntegrationOrder), mThreaded(other.mThreaded), mInterrupter(other.mInterrupter)
275 Пустое тело функции.
```

<a id="sym-1873359"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConstrainedPointAdvect::~ConstrainedPointAdvect

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointAdvect.h, строка 277 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ConstrainedPointAdvect::~ConstrainedPointAdvect()
```

AST · строки 277–277

```
277 Пустое тело функции.
```

<a id="sym-1873360"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConstrainedPointAdvect::setConstraintIterations

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointAdvect.h, строка 279 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConstrainedPointAdvect::setConstraintIterations(unsigned int cptIter)
```

Выполняет присваивание mCptIter из cptIter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 279–279

```
279 Записывает в mCptIter значение cptIter
```

<a id="sym-1873361"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConstrainedPointAdvect::setIntegrationOrder

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointAdvect.h, строка 280 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConstrainedPointAdvect::setIntegrationOrder(unsigned int order)
```

Выполняет присваивание mIntegrationOrder из order. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 280–280

```
280 Записывает в mIntegrationOrder значение order
```

<a id="sym-1873362"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConstrainedPointAdvect::setThreaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointAdvect.h, строка 282 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConstrainedPointAdvect::setThreaded(bool threaded)
```

Выполняет присваивание mThreaded из threaded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 282–282

```
282 Записывает в mThreaded значение threaded
```

<a id="sym-1873363"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConstrainedPointAdvect::getThreaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointAdvect.h, строка 283 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::ConstrainedPointAdvect::getThreaded()
```

AST · строки 283–283

```
283 Возвращает mThreaded
```

<a id="sym-1873364"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConstrainedPointAdvect::advect

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointAdvect.h, строка 286 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConstrainedPointAdvect::advect(PointListT & points,float dt,unsigned int advIterations=1)
```

AST · строки 286–305

```
288 Записывает в mPoints значение &points
289 Записывает в mDt значение dt
291 Если (mIntegrationOrder==0 && mCptIter == 0)
292   Завершает вызов без значения
294 Операция — (mIntegrationOrder>0) ? mAdvIterations = advIterations : mAdvIterations = 1
296 Если (mInterrupter)
296   Вызывает mInterrupter->start("Advecting points by OpenVDB velocity field: ")
297 Объявляет — const size_t N = mPoints->size();
299 Если (mThreaded)
300   Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, N), *this)
301 Иначе
302   Вызывает (*this)(tbb::blocked_range<size_t>(0, N))
304 Если (mInterrupter)
304   Вызывает mInterrupter->end()
```

<a id="sym-1873365"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ConstrainedPointAdvect::operator () 

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointAdvect.h, строка 309 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ConstrainedPointAdvect::operator () (const tbb::blocked_range<size_t> & range) const
```

AST · строки 309–374

```
311 Если (mInterrupter && mInterrupter->wasInterrupted())
312   Вызывает thread::cancelGroupExecution()
315 Объявляет — VelocityIntegratorType velField(*mVelGrid);
316 Объявляет — ClosestPointProjectorType cptField(*mCptGrid, mCptIter);
317 Выбор ветви — switch (mIntegrationOrder)
318   Ветка 0
320     Цикл — for (size_t n = range.begin(); n != range.end(); ++n)
321       Объявляет — LocationType& X0 = (*mPoints)[n];
322       Цикл — for (unsigned int i = 0; i < mAdvIterations; ++i)
323         Вызывает cptField.projectToConstraintSurface(X0)
327     Выходит из ближайшего цикла или switch — break;
328   Ветка 1
330     Цикл — for (size_t n = range.begin(); n != range.end(); ++n)
331       Объявляет — LocationType& X0 = (*mPoints)[n];
332       Цикл — for (unsigned int i = 0; i < mAdvIterations; ++i)
333         Вызывает velField.template rungeKutta<1>(mDt, X0)
334         Вызывает cptField.projectToConstraintSurface(X0)
338     Выходит из ближайшего цикла или switch — break;
339   Ветка 2
341     Цикл — for (size_t n = range.begin(); n != range.end(); ++n)
342       Объявляет — LocationType& X0 = (*mPoints)[n];
343       Цикл — for (unsigned int i = 0; i < mAdvIterations; ++i)
344         Вызывает velField.template rungeKutta<2>(mDt, X0)
345         Вызывает cptField.projectToConstraintSurface(X0)
349     Выходит из ближайшего цикла или switch — break;
351   Ветка 3
353     Цикл — for (size_t n = range.begin(); n != range.end(); ++n)
354       Объявляет — LocationType& X0 = (*mPoints)[n];
355       Цикл — for (unsigned int i = 0; i < mAdvIterations; ++i)
356         Вызывает velField.template rungeKutta<3>(mDt, X0)
357         Вызывает cptField.projectToConstraintSurface(X0)
361     Выходит из ближайшего цикла или switch — break;
362   Ветка 4
364     Цикл — for (size_t n = range.begin(); n != range.end(); ++n)
365       Объявляет — LocationType& X0 = (*mPoints)[n];
366       Цикл — for (unsigned int i = 0; i < mAdvIterations; ++i)
367         Вызывает velField.template rungeKutta<4>(mDt, X0)
368         Вызывает cptField.projectToConstraintSurface(X0)
372     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1873366"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createPointIndexGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 95 · prototype

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createPointIndexGrid(const PointArrayT & points,double voxelSize)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873433)

<a id="sym-1873367"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createPointIndexGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 105 · prototype

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createPointIndexGrid(const PointArrayT & points,const math::Transform & xform)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873432)

<a id="sym-1873368"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::isValidPartition

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 115 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::isValidPartition(const PointArrayT & points,const GridT & grid)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873434)

<a id="sym-1873369"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::getValidPointIndexGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 121 · prototype

```
GridT::ConstPtr openvdb::OPENVDB_VERSION_NAME::tools::getValidPointIndexGrid(const PointArrayT & points,const typename GridT::ConstPtr & grid)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873435)

<a id="sym-1873370"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::getValidPointIndexGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 126 · prototype

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::getValidPointIndexGrid(const PointArrayT & points,const typename GridT::Ptr & grid)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873436)

<a id="sym-1873371"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::PointIndexIterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 141 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::PointIndexIterator()
```

[Разбор связанной реализации](symbols-1874.md#sym-1873413)

<a id="sym-1873372"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::PointIndexIterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 142 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::PointIndexIterator(const PointIndexIterator & rhs)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873414)

<a id="sym-1873373"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 143 · prototype

```
PointIndexIterator & openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::operator =(const PointIndexIterator & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1873374"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::PointIndexIterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 149 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::PointIndexIterator(const Coord & ijk,ConstAccessor & acc)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873416)

Комментарий исходника

```
@brief Construct an iterator over the indices of the points contained in voxel (i, j, k).
@param ijk  the voxel containing the points over which to iterate
@param acc  an accessor for the grid or tree that holds the point indices
```

<a id="sym-1873375"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::PointIndexIterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 158 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::PointIndexIterator(const CoordBBox & bbox,ConstAccessor & acc)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873417)

Комментарий исходника

```
@brief Construct an iterator over the indices of the points contained in
the given bounding box.
@param bbox  the bounding box of the voxels containing the points over which to iterate
@param acc   an accessor for the grid or tree that holds the point indices
@note  The range of the @a bbox is inclusive. Thus, a bounding box with
min = max is not empty but rather encloses a single voxel.
```

<a id="sym-1873376"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::searchAndUpdate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 164 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::searchAndUpdate(const Coord & ijk,ConstAccessor & acc)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873423)

Комментарий исходника

```
@brief Clear the iterator and update it with the result of the given voxel query.
@param ijk  the voxel containing the points over which to iterate
@param acc  an accessor for the grid or tree that holds the point indices
```

<a id="sym-1873377"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::searchAndUpdate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 172 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::searchAndUpdate(const CoordBBox & bbox,ConstAccessor & acc)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873424)

Комментарий исходника

```
@brief Clear the iterator and update it with the result of the given voxel region query.
@param bbox  the bounding box of the voxels containing the points over which to iterate
@param acc   an accessor for the grid or tree that holds the point indices
@note  The range of the @a bbox is inclusive. Thus, a bounding box with
min = max is not empty but rather encloses a single voxel.
```

<a id="sym-1873378"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::searchAndUpdate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 182 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::searchAndUpdate(const BBoxd & bbox,ConstAccessor & acc,const PointArray & points,const math::Transform & xform)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873425)

Комментарий исходника

```
@brief Clear the iterator and update it with the result of the given
index-space bounding box query.
@param bbox     index-space bounding box
@param acc      an accessor for the grid or tree that holds the point indices
@param points   world-space point array conforming to the PointArray interface
@param xform    linear, uniform-scale transform (i.e., cubical voxels)
```

<a id="sym-1873379"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::searchAndUpdate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 197 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::searchAndUpdate(const Vec3d & center,double radius,ConstAccessor & acc,const PointArray & points,const math::Transform & xform,bool subvoxelAccuracy=true)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873426)

Комментарий исходника

```
@brief Clear the iterator and update it with the result of the given
index-space radial query.
@param center   index-space center
@param radius   index-space radius
@param acc      an accessor for the grid or tree that holds the point indices
@param points   world-space point array conforming to the PointArray interface
@param xform    linear, uniform-scale transform (i.e., cubical voxels)
@param subvoxelAccuracy  if true, check individual points against the search region,
otherwise return all points that reside in voxels that are inside
or intersect the search region
```

<a id="sym-1873380"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::worldSpaceSearchAndUpdate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 208 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::worldSpaceSearchAndUpdate(const BBoxd & bbox,ConstAccessor & acc,const PointArray & points,const math::Transform & xform)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873427)

Комментарий исходника

```
@brief Clear the iterator and update it with the result of the given
world-space bounding box query.
@param bbox     world-space bounding box
@param acc      an accessor for the grid or tree that holds the point indices
@param points   world-space point array conforming to the PointArray interface
@param xform    linear, uniform-scale transform (i.e., cubical voxels)
```

<a id="sym-1873381"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::worldSpaceSearchAndUpdate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 223 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::worldSpaceSearchAndUpdate(const Vec3d & center,double radius,ConstAccessor & acc,const PointArray & points,const math::Transform & xform,bool subvoxelAccuracy=true)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873428)

Комментарий исходника

```
@brief Clear the iterator and update it with the result of the given
world-space radial query.
@param center   world-space center
@param radius   world-space radius
@param acc      an accessor for the grid or tree that holds the point indices
@param points   world-space point array conforming to the PointArray interface
@param xform    linear, uniform-scale transform (i.e., cubical voxels)
@param subvoxelAccuracy  if true, check individual points against the search region,
otherwise return all points that reside in voxels that are inside
or intersect the search region
```

<a id="sym-1873382"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 228 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::reset()
```

[Разбор связанной реализации](symbols-1874.md#sym-1873418)

Комментарий исходника

```
Reset the iterator to point to the first item.
```

<a id="sym-1873383"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 231 · function

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::operator *() const
```

Границы Ctags · строки 231–231

```
231 Возвращает *mRange.first
```

<a id="sym-1873384"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 235 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::test() const
```

AST · строки 235–235

```
235 Возвращает mRange.first < mRange.second || mIter != mRangeList.end()
```

<a id="sym-1873385"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::operator bool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 236 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::operator bool() const
```

Возвращает результат this->test без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 236–236

```
236 Возвращает this->test()
```

<a id="sym-1873386"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::increment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 240 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::increment()
```

[Разбор связанной реализации](symbols-1874.md#sym-1873419)

Комментарий исходника

```
Advance iterator to next item.
```

<a id="sym-1873387"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 243 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::operator ++()
```

Передаёт управление this->increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 243–243

```
243 Вызывает this->increment()
```

<a id="sym-1873388"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::next

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 248 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::next()
```

[Разбор связанной реализации](symbols-1874.md#sym-1873420)

Комментарий исходника

```
@brief Advance iterator to next item.
@return @c true if this iterator is not yet exhausted.
```

<a id="sym-1873389"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 251 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::size() const
```

[Разбор связанной реализации](symbols-1874.md#sym-1873421)

Комментарий исходника

```
Return the number of point indices in the iterator range.
```

<a id="sym-1873390"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 254 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::operator ==(const PointIndexIterator & p) const
```

Результат определяет оператор == для левого операнда mRange.first и правого операнда p.mRange.first.

AST · строки 254–254

```
254 Возвращает mRange.first == p.mRange.first
```

<a id="sym-1873391"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 255 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::operator !=(const PointIndexIterator & p) const
```

AST с фрагментами · строки 255–255

```
255 Возвращает !this->operator==(p)
```

<a id="sym-1873392"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 264 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::clear()
```

[Разбор связанной реализации](symbols-1874.md#sym-1873422)

<a id="sym-1873393"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexFilter::PointIndexFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 316 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::PointIndexFilter::PointIndexFilter(const PointArray & points,const TreeType & tree,const math::Transform & xform)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873429)

Комментарий исходника

```
@brief Constructor
@param points   world-space point array conforming to the PointArray interface
@param tree     a point index tree
@param xform    linear, uniform-scale transform (i.e., cubical voxels)
```

<a id="sym-1873394"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexFilter::PointIndexFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 319 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::PointIndexFilter::PointIndexFilter(const PointIndexFilter & rhs)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873430)

Комментарий исходника

```
Thread safe copy constructor
```

<a id="sym-1873395"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexFilter::searchAndApply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 327 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexFilter::searchAndApply(const PosType & center,ScalarType radius,FilterType & op)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873431)

Комментарий исходника

```
@brief  Perform a radial search query and apply the given filter
operator to the selected points.
@param center  world-space center
@param radius  world-space radius
@param op      custom filter operator (see the FilterType example for interface details)
```

<a id="sym-1873396"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::ValidPartitioningOp::ValidPartitioningOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 349 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::ValidPartitioningOp::ValidPartitioningOp(std::atomic<bool> & hasChanged,const PointArrayT & points,const math::Transform & xform)
```

AST · строки 349–355

```
351 Инициализирует — : mPoints(&points) , mTransform(&xform) , mHasChanged(&hasChanged)
354 Пустое тело функции.
```

<a id="sym-1873397"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::ValidPartitioningOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 358 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::ValidPartitioningOp::operator ()(LeafT & leaf,size_t) const
```

AST · строки 358–395

```
360 Если ((*mHasChanged))
361   Вызывает thread::cancelGroupExecution()
362   Завершает вызов без значения
365 Операция — using IndexArrayT = typename LeafT::IndexArray;
366 Операция — using IndexT = typename IndexArrayT::value_type;
367 Операция — using PosType = typename PointArrayT::PosType;
369 Объявляет — typename LeafT::ValueOnCIter iter;
370 Объявляет — Coord voxelCoord;
371 Объявляет — PosType point;
373 Объявляет — const IndexT *begin = static_cast<IndexT*>(nullptr), *end = static_cast<IndexT*>(nullptr);
377 Цикл — for (iter = leaf.cbeginValueOn(); iter; ++iter)
379   Если ((*mHasChanged))
379     Выходит из ближайшего цикла или switch — break;
381   Записывает в voxelCoord значение iter.getCoord()
382   Вызывает leaf.getIndices(iter.pos(), begin, end)
384   Цикл с условием — while (begin < end)
386     Вызывает mPoints->getPos(*begin, point)
387     Если (voxelCoord != mTransform->worldToIndexCellCentered(point))
388       Вызывает mHasChanged->store(true)
389       Выходит из ближайшего цикла или switch — break;
392     Операция — ++begin
```

<a id="sym-1873398"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::PopulateLeafNodesOp::PopulateLeafNodesOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 410 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::PopulateLeafNodesOp::PopulateLeafNodesOp(std::unique_ptr<LeafNodeT * []> & leafNodes,const Partitioner & partitioner)
```

AST · строки 410–415

```
412 Инициализирует — : mLeafNodes(leafNodes.get()) , mPartitioner(&partitioner)
414 Пустое тело функции.
```

<a id="sym-1873399"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::PopulateLeafNodesOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 417 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::PopulateLeafNodesOp::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 417–481

```
419 Операция — using VoxelOffsetT = typename Partitioner::VoxelOffsetType;
421 Объявляет — size_t maxPointCount = 0;
422 Цикл — for (size_t n = range.begin(), N = range.end(); n != N; ++n)
423   Записывает в maxPointCount значение std::max(maxPointCount, mPartitioner->indices(n).size())
426 Объявляет — const IndexT voxelCount = LeafNodeT::SIZE;
429 Объявляет — std::unique_ptr<VoxelOffsetT[]> offsets{new VoxelOffsetT[maxPointCount]};
430 Объявляет — std::unique_ptr<IndexT[]> histogram{new IndexT[voxelCount]};
432 Объявляет — VoxelOffsetT const * const voxelOffsets = mPartitioner->voxelOffsets().get();
434 Цикл — for (size_t n = range.begin(), N = range.end(); n != N; ++n)
436   Объявляет — LeafNodeT* node = new LeafNodeT();
437   Вызывает node->setOrigin(mPartitioner->origin(n))
439   Объявляет — typename Partitioner::IndexIterator it = mPartitioner->indices(n);
441   Объявляет — const size_t pointCount = it.size();
442   Объявляет — IndexT const * const indices = &*it;
445   Цикл — for (IndexT i = 0; i < pointCount; ++i)
446     Записывает в offsets[i] значение voxelOffsets[ indices[i] ]
450   Вызывает memset(&histogram[0], 0, voxelCount * sizeof(IndexT))
451   Цикл — for (IndexT i = 0; i < pointCount; ++i)
452     Операция — ++histogram[ offsets[i] ]
455   Объявляет — typename LeafNodeT::NodeMaskType& mask = node->getValueMask();
456   Объявляет — typename LeafNodeT::Buffer& buffer = node->buffer();
459   Объявляет — IndexT count = 0, startOffset;
460   Цикл — for (int i = 0; i < int(voxelCount); ++i)
461     Если (histogram[i] > 0)
462       Записывает в startOffset значение count
463       Обновляет count операцией += с histogram[i]
464       Записывает в histogram[i] значение startOffset
465       Вызывает mask.setOn(i)
467     Вызывает buffer.setValue(i, count)
471   Вызывает node->indices().resize(pointCount)
472   Объявляет — typename LeafNodeT::ValueType * const orderedIndices = node->indices().data();
475   Цикл — for (IndexT i = 0; i < pointCount; ++i)
476     Записывает в orderedIndices[ histogram[ offsets[i] ]++ ] значение indices[i]
479   Записывает в mLeafNodes[n] значение node
```

<a id="sym-1873400"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::constructPointTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 493 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::constructPointTree(TreeType & tree,const math::Transform & xform,const PointArray & points)
```

AST с фрагментами · строки 493–523

```
495 Операция — using LeafType = typename TreeType::LeafNodeType;
497 Объявляет — std::unique_ptr<LeafType*[]> leafNodes;
498 Объявляет — size_t leafNodeCount = 0;
504 Объявляет — PointPartitioner<uint32_t, LeafType::LOG2DIM> partitioner;
505 Вызывает partitioner.construct(points, xform, /*voxelOrder=*/false, /*recordVoxelOffsets=*/true)
507 Если (!partitioner.usingCellCenteredTransform())
508   Вызывает OPENVDB_THROW(LookupError, "The PointIndexGrid requires a " "cell-centered transform.")
512 Записывает в leafNodeCount значение partitioner.size()
513 Вызывает leafNodes.reset(new LeafType*[leafNodeCount])
515 Объявляет — const tbb::blocked_range<size_t> range(0, leafNodeCount);
516 Вызывает tbb::parallel_for(range, PopulateLeafNodesOp<LeafType>(leafNodes, partitioner))
519 Объявляет — tree::ValueAccessor<TreeType> acc(tree);
520 Цикл — for (size_t n = 0; n < leafNodeCount; ++n)
521   Вызывает acc.addLeaf(leafNodes[n])
```

<a id="sym-1873401"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::dequeToArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 531 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::dequeToArray(const std::deque<T> & d,std::unique_ptr<T[]> & a,size_t & size)
```

AST · строки 531–538

```
533 Записывает в size значение d.size()
534 Вызывает a.reset(new T[size])
535 Объявляет — typename std::deque<T>::const_iterator it = d.begin(), itEnd = d.end();
536 Объявляет — T* item = a.get();
537 Цикл — for ( ; it != itEnd; ++it, ++item)
537   Записывает в *item значение *it
```

<a id="sym-1873402"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::constructExclusiveRegions

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 542 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::constructExclusiveRegions(std::vector<CoordBBox> & regions,const CoordBBox & bbox,const CoordBBox & ibox)
```

AST · строки 542–589

```
545 Вызывает regions.clear()
546 Вызывает regions.reserve(6)
547 Объявляет — Coord cmin = ibox.min();
548 Объявляет — Coord cmax = ibox.max();
551 Вызывает regions.push_back(bbox)
552 Записывает в regions.back().max().z() значение cmin.z()
555 Вызывает regions.push_back(bbox)
556 Записывает в regions.back().min().z() значение cmax.z()
558 Операция — --cmax.z()
559 Операция — ++cmin.z()
562 Вызывает regions.push_back(bbox)
563 Объявляет — CoordBBox* lastRegion = &regions.back();
564 Записывает в lastRegion->min().z() значение cmin.z()
565 Записывает в lastRegion->max().z() значение cmax.z()
566 Записывает в lastRegion->max().x() значение cmin.x()
569 Вызывает regions.push_back(*lastRegion)
570 Записывает в lastRegion значение &regions.back()
571 Записывает в lastRegion->min().x() значение cmax.x()
572 Записывает в lastRegion->max().x() значение bbox.max().x()
574 Операция — --cmax.x()
575 Операция — ++cmin.x()
578 Вызывает regions.push_back(*lastRegion)
579 Записывает в lastRegion значение &regions.back()
580 Записывает в lastRegion->min().x() значение cmin.x()
581 Записывает в lastRegion->max().x() значение cmax.x()
582 Записывает в lastRegion->max().y() значение cmin.y()
585 Вызывает regions.push_back(*lastRegion)
586 Записывает в lastRegion значение &regions.back()
587 Записывает в lastRegion->min().y() значение cmax.y()
588 Записывает в lastRegion->max().y() значение bbox.max().y()
```

<a id="sym-1873403"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::BBoxFilter::BBoxFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 601 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::BBoxFilter::BBoxFilter(RangeDeque & ranges,IndexDeque & indices,const BBoxd & bbox,const PointArray & points,const math::Transform & xform)
```

AST · строки 601–609

```
603 Инициализирует — : mRanges(ranges) , mIndices(indices) , mRegion(bbox) , mPoints(points) , mMap(*xform.baseMap())
608 Пустое тело функции.
```

<a id="sym-1873404"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::BBoxFilter::filterLeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 612 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::BBoxFilter::filterLeafNode(const LeafNodeType & leaf)
```

AST · строки 612–622

```
614 Объявляет — typename LeafNodeType::ValueOnCIter iter;
615 Объявляет — const IndexT *begin = static_cast<IndexT*>(nullptr), *end = static_cast<IndexT*>(nullptr);
618 Цикл — for (iter = leaf.cbeginValueOn(); iter; ++iter)
619   Вызывает leaf.getIndices(iter.pos(), begin, end)
620   Вызывает filterVoxel(iter.getCoord(), begin, end)
```

<a id="sym-1873405"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::BBoxFilter::filterVoxel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 624 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::BBoxFilter::filterVoxel(const Coord &,const IndexT * begin,const IndexT * end)
```

AST · строки 624–635

```
626 Объявляет — PosType vec;
628 Цикл — for (; begin < end; ++begin)
629   Вызывает mPoints.getPos(*begin, vec)
631   Если (mRegion.isInside(mMap.applyInverseMap(vec)))
632     Вызывает mIndices.push_back(*begin)
```

<a id="sym-1873406"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::RadialRangeFilter::RadialRangeFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 655 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::RadialRangeFilter::RadialRangeFilter(RangeDeque & ranges,IndexDeque & indices,const Vec3d & xyz,double radius,const PointArray & points,const math::Transform & xform,const double leafNodeDim,const bool subvoxelAccuracy)
```

AST · строки 655–689

```
658 Инициализирует — : mRanges(ranges) , mIndices(indices) , mCenter(xyz) , mWSCenter(xform.indexToWorld(xyz)) , mVoxelDist1(ScalarType(0.0)) , mVoxelDist2(ScalarType(0.0)) , mLeafNodeDist1(ScalarType(0.0)) , mLeafNodeDist2(ScalarType(0.0)) , mWSRadiusSqr(ScalarType(radius * xform.voxelSize()[0])) , mPoints(points) , mSubvoxelAccuracy(subvoxelAccuracy)
670 Объявляет — const ScalarType voxelRadius = ScalarType(std::sqrt(3.0) * 0.5);
671 Записывает в mVoxelDist1 значение voxelRadius + ScalarType(radius)
672 Обновляет mVoxelDist1 операцией *= с mVoxelDist1
674 Если (radius > voxelRadius)
675   Записывает в mVoxelDist2 значение ScalarType(radius) - voxelRadius
676   Обновляет mVoxelDist2 операцией *= с mVoxelDist2
679 Объявляет — const ScalarType leafNodeRadius = ScalarType(leafNodeDim * std::sqrt(3.0) * 0.5);
680 Записывает в mLeafNodeDist1 значение leafNodeRadius + ScalarType(radius)
681 Обновляет mLeafNodeDist1 операцией *= с mLeafNodeDist1
683 Если (radius > leafNodeRadius)
684   Записывает в mLeafNodeDist2 значение ScalarType(radius) - leafNodeRadius
685   Обновляет mLeafNodeDist2 операцией *= с mLeafNodeDist2
688 Обновляет mWSRadiusSqr операцией *= с mWSRadiusSqr
```

<a id="sym-1873407"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::RadialRangeFilter::filterLeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 692 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::RadialRangeFilter::filterLeafNode(const LeafNodeType & leaf)
```

AST · строки 692–721

```
695 Объявляет — const Coord& ijk = leaf.origin();
696 Объявляет — PosType vec;
697 Записывает в vec[0] значение ScalarType(ijk[0])
698 Записывает в vec[1] значение ScalarType(ijk[1])
699 Записывает в vec[2] значение ScalarType(ijk[2])
700 Обновляет vec операцией += с ScalarType(LeafNodeType::DIM - 1) * 0.5
701 Обновляет vec операцией -= с mCenter
703 Объявляет — const ScalarType dist = vec.lengthSqr();
704 Если (dist > mLeafNodeDist1)
704   Завершает вызов без значения
706 Если (mLeafNodeDist2 > 0.0 && dist < mLeafNodeDist2)
707   Объявляет — const IndexT* begin = &leaf.indices().front();
708   Вызывает mRanges.push_back(Range(begin, begin + leaf.indices().size()))
709   Завершает вызов без значения
713 Объявляет — typename LeafNodeType::ValueOnCIter iter;
714 Объявляет — const IndexT *begin = static_cast<IndexT*>(nullptr), *end = static_cast<IndexT*>(nullptr);
717 Цикл — for (iter = leaf.cbeginValueOn(); iter; ++iter)
718   Вызывает leaf.getIndices(iter.pos(), begin, end)
719   Вызывает filterVoxel(iter.getCoord(), begin, end)
```

<a id="sym-1873408"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::RadialRangeFilter::filterVoxel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 723 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::RadialRangeFilter::filterVoxel(const Coord & ijk,const IndexT * begin,const IndexT * end)
```

AST · строки 723–755

```
725 Объявляет — PosType vec;
728 Записывает в vec[0] значение mCenter[0] - ScalarType(ijk[0])
729 Записывает в vec[1] значение mCenter[1] - ScalarType(ijk[1])
730 Записывает в vec[2] значение mCenter[2] - ScalarType(ijk[2])
732 Объявляет — const ScalarType dist = vec.lengthSqr();
733 Если (dist > mVoxelDist1)
733   Завершает вызов без значения
735 Если (!mSubvoxelAccuracy || (mVoxelDist2 > 0.0 && dist < mVoxelDist2))
736   Если (!mRanges.empty() && mRanges.back().second == begin)
737     Записывает в mRanges.back().second значение end
738   Иначе
739     Вызывает mRanges.push_back(Range(begin, end))
741   Завершает вызов без значения
746 Цикл с условием — while (begin < end)
747   Вызывает mPoints.getPos(*begin, vec)
748   Записывает в vec значение mWSCenter - vec
750   Если (vec.lengthSqr() < mWSRadiusSqr)
751     Вызывает mIndices.push_back(*begin)
753   Операция — ++begin
```

<a id="sym-1873409"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::filteredPointIndexSearchVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 772 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::filteredPointIndexSearchVoxels(RangeFilterType & filter,const LeafNodeType & leaf,const Coord & min,const Coord & max)
```

AST · строки 772–798

```
775 Операция — using PointIndexT = typename LeafNodeType::ValueType;
776 Объявляет — Index xPos(0), yPos(0), pos(0);
777 Объявляет — Coord ijk(0);
779 Объявляет — const PointIndexT* dataPtr = &leaf.indices().front();
780 Объявляет — PointIndexT beginOffset, endOffset;
782 Цикл — for (ijk[0] = min[0]; ijk[0] <= max[0]; ++ijk[0])
783   Записывает в xPos значение (ijk[0] & (LeafNodeType::DIM - 1u)) << (2 * LeafNodeType::LOG2DIM)
784   Цикл — for (ijk[1] = min[1]; ijk[1] <= max[1]; ++ijk[1])
785     Записывает в yPos значение xPos + ((ijk[1] & (LeafNodeType::DIM - 1u)) << LeafNodeType::LOG2DIM)
786     Цикл — for (ijk[2] = min[2]; ijk[2] <= max[2]; ++ijk[2])
787       Записывает в pos значение yPos + (ijk[2] & (LeafNodeType::DIM - 1u))
789       Записывает в beginOffset значение (pos == 0 ? PointIndexT(0) : leaf.getValue(pos - 1))
790       Записывает в endOffset значение leaf.getValue(pos)
792       Если (endOffset > beginOffset)
793         Вызывает filter.filterVoxel(ijk, dataPtr + beginOffset, dataPtr + endOffset)
```

<a id="sym-1873410"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::filteredPointIndexSearch

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 803 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::filteredPointIndexSearch(RangeFilterType & filter,ConstAccessor & acc,const CoordBBox & bbox)
```

AST · строки 803–831

```
805 Операция — using LeafNodeType = typename ConstAccessor::TreeType::LeafNodeType;
806 Объявляет — Coord ijk(0), ijkMax(0), ijkA(0), ijkB(0);
807 Объявляет — const Coord leafMin = bbox.min() & ~(LeafNodeType::DIM - 1);
808 Объявляет — const Coord leafMax = bbox.max() & ~(LeafNodeType::DIM - 1);
810 Цикл — for (ijk[0] = leafMin[0]; ijk[0] <= leafMax[0]; ijk[0] += LeafNodeType::DIM)
811   Цикл — for (ijk[1] = leafMin[1]; ijk[1] <= leafMax[1]; ijk[1] += LeafNodeType::DIM)
812     Цикл — for (ijk[2] = leafMin[2]; ijk[2] <= leafMax[2]; ijk[2] += LeafNodeType::DIM)
814       Если (const LeafNodeType* leaf = acc.probeConstLeaf(ijk))
815         Записывает в ijkMax значение ijk
816         Вызывает ijkMax.offset(LeafNodeType::DIM - 1)
819         Записывает в ijkA значение Coord::maxComponent(bbox.min(), ijk)
820         Записывает в ijkB значение Coord::minComponent(bbox.max(), ijkMax)
822         Если (ijkA != ijk || ijkB != ijkMax)
823           Вызывает filteredPointIndexSearchVoxels(filter, *leaf, ijkA, ijkB)
824         Иначе
825           Вызывает filter.filterLeafNode(*leaf)
```

<a id="sym-1873411"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::pointIndexSearchVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 839 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::pointIndexSearchVoxels(RangeDeque & rangeList,const LeafNodeType & leaf,const Coord & min,const Coord & max)
```

AST · строки 839–874

```
842 Операция — using PointIndexT = typename LeafNodeType::ValueType;
843 Операция — using IntT = typename PointIndexT::IntType;
844 Операция — using Range = typename RangeDeque::value_type;
846 Объявляет — Index xPos(0), pos(0), zStride = Index(max[2] - min[2]);
847 Объявляет — const PointIndexT* dataPtr = &leaf.indices().front();
848 Объявляет — PointIndexT beginOffset(0), endOffset(0), previousOffset(static_cast<IntT>(leaf.indices().size() + 1u));
850 Объявляет — Coord ijk(0);
852 Цикл — for (ijk[0] = min[0]; ijk[0] <= max[0]; ++ijk[0])
853   Записывает в xPos значение (ijk[0] & (LeafNodeType::DIM - 1u)) << (2 * LeafNodeType::LOG2DIM)
855   Цикл — for (ijk[1] = min[1]; ijk[1] <= max[1]; ++ijk[1])
856     Записывает в pos значение xPos + ((ijk[1] & (LeafNodeType::DIM - 1u)) << LeafNodeType::LOG2DIM)
857     Обновляет pos операцией += с (min[2] & (LeafNodeType::DIM - 1u))
859     Записывает в beginOffset значение (pos == 0 ? PointIndexT(0) : leaf.getValue(pos - 1))
860     Записывает в endOffset значение leaf.getValue(pos+zStride)
862     Если (endOffset > beginOffset)
864       Если (beginOffset == previousOffset)
865         Записывает в rangeList.back().second значение dataPtr + endOffset
866       Иначе
867         Вызывает rangeList.push_back(Range(dataPtr + beginOffset, dataPtr + endOffset))
870       Записывает в previousOffset значение endOffset
```

<a id="sym-1873412"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::pointIndexSearch

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 879 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::point_index_grid_internal::pointIndexSearch(RangeDeque & rangeList,ConstAccessor & acc,const CoordBBox & bbox)
```

AST · строки 879–912

```
881 Операция — using LeafNodeType = typename ConstAccessor::TreeType::LeafNodeType;
882 Операция — using PointIndexT = typename LeafNodeType::ValueType;
883 Операция — using Range = typename RangeDeque::value_type;
885 Объявляет — Coord ijk(0), ijkMax(0), ijkA(0), ijkB(0);
886 Объявляет — const Coord leafMin = bbox.min() & ~(LeafNodeType::DIM - 1);
887 Объявляет — const Coord leafMax = bbox.max() & ~(LeafNodeType::DIM - 1);
889 Цикл — for (ijk[0] = leafMin[0]; ijk[0] <= leafMax[0]; ijk[0] += LeafNodeType::DIM)
890   Цикл — for (ijk[1] = leafMin[1]; ijk[1] <= leafMax[1]; ijk[1] += LeafNodeType::DIM)
891     Цикл — for (ijk[2] = leafMin[2]; ijk[2] <= leafMax[2]; ijk[2] += LeafNodeType::DIM)
893       Если (const LeafNodeType* leaf = acc.probeConstLeaf(ijk))
894         Записывает в ijkMax значение ijk
895         Вызывает ijkMax.offset(LeafNodeType::DIM - 1)
898         Записывает в ijkA значение Coord::maxComponent(bbox.min(), ijk)
899         Записывает в ijkB значение Coord::minComponent(bbox.max(), ijkMax)
901         Если (ijkA != ijk || ijkB != ijkMax)
902           Вызывает pointIndexSearchVoxels(rangeList, *leaf, ijkA, ijkB)
903         Иначе
905           Объявляет — const PointIndexT* begin = &leaf->indices().front();
906           Вызывает rangeList.push_back(Range(begin, (begin + leaf->indices().size())))
```

<a id="sym-1873413"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::PointIndexIterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 923 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::PointIndexIterator()
```

AST · строки 923–930

```
924 Инициализирует — : mRange(static_cast<ValueType*>(nullptr), static_cast<ValueType*>(nullptr)) , mRangeList() , mIter(mRangeList.begin()) , mIndexArray() , mIndexArraySize(0)
929 Пустое тело функции.
```

<a id="sym-1873414"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::PointIndexIterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 935 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::PointIndexIterator(const PointIndexIterator & rhs)
```

AST · строки 935–946

```
936 Инициализирует — : mRange(rhs.mRange) , mRangeList(rhs.mRangeList) , mIter(mRangeList.begin()) , mIndexArray() , mIndexArraySize(rhs.mIndexArraySize)
942 Если (rhs.mIndexArray)
943   Вызывает mIndexArray.reset(new ValueType[mIndexArraySize])
944   Вызывает memcpy(mIndexArray.get(), rhs.mIndexArray.get(), mIndexArraySize * sizeof(ValueType))
```

<a id="sym-1873415"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 951 · function

```
PointIndexIterator<TreeType> & openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::operator =(const PointIndexIterator & rhs)
```

AST · строки 951–966

```
953 Если (&rhs != this)
954   Записывает в mRange значение rhs.mRange
955   Записывает в mRangeList значение rhs.mRangeList
956   Записывает в mIter значение mRangeList.begin()
957   Вызывает mIndexArray.reset()
958   Записывает в mIndexArraySize значение rhs.mIndexArraySize
960   Если (rhs.mIndexArray)
961     Вызывает mIndexArray.reset(new ValueType[mIndexArraySize])
962     Вызывает memcpy(mIndexArray.get(), rhs.mIndexArray.get(), mIndexArraySize * sizeof(ValueType))
965 Возвращает *this
```

<a id="sym-1873416"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::PointIndexIterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 971 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::PointIndexIterator(const Coord & ijk,ConstAccessor & acc)
```

AST · строки 971–983

```
972 Инициализирует — : mRange(static_cast<ValueType*>(nullptr), static_cast<ValueType*>(nullptr)) , mRangeList() , mIter(mRangeList.begin()) , mIndexArray() , mIndexArraySize(0)
978 Объявляет — const LeafNodeType* leaf = acc.probeConstLeaf(ijk);
979 Если (leaf && leaf->getIndices(ijk, mRange.first, mRange.second))
980   Вызывает mRangeList.push_back(mRange)
981   Записывает в mIter значение mRangeList.begin()
```

<a id="sym-1873417"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::PointIndexIterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 988 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::PointIndexIterator(const CoordBBox & bbox,ConstAccessor & acc)
```

AST · строки 988–1001

```
989 Инициализирует — : mRange(static_cast<ValueType*>(nullptr), static_cast<ValueType*>(nullptr)) , mRangeList() , mIter(mRangeList.begin()) , mIndexArray() , mIndexArraySize(0)
995 Вызывает point_index_grid_internal::pointIndexSearch(mRangeList, acc, bbox)
997 Если (!mRangeList.empty())
998   Записывает в mIter значение mRangeList.begin()
999   Записывает в mRange значение mRangeList.front()
```

<a id="sym-1873418"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1006 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::reset()
```

AST · строки 1006–1018

```
1008 Записывает в mIter значение mRangeList.begin()
1009 Если (!mRangeList.empty())
1010   Записывает в mRange значение mRangeList.front()
1011 Иначе
1011   Если (mIndexArray)
1012     Записывает в mRange.first значение mIndexArray.get()
1013     Записывает в mRange.second значение mRange.first + mIndexArraySize
1014   Иначе
1015     Записывает в mRange.first значение static_cast<ValueType*>(nullptr)
1016     Записывает в mRange.second значение static_cast<ValueType*>(nullptr)
```

<a id="sym-1873419"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::increment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1023 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::increment()
```

AST · строки 1023–1035

```
1025 Операция — ++mRange.first
1026 Если (mRange.first >= mRange.second && mIter != mRangeList.end())
1027   Операция — ++mIter
1028   Если (mIter != mRangeList.end())
1029     Записывает в mRange значение *mIter
1030   Иначе
1030     Если (mIndexArray)
1031       Записывает в mRange.first значение mIndexArray.get()
1032       Записывает в mRange.second значение mRange.first + mIndexArraySize
```

<a id="sym-1873420"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::next

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1040 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::next()
```

AST · строки 1040–1045

```
1042 Если (!this->test())
1042   Возвращает false
1043 Вызывает this->increment()
1044 Возвращает this->test()
```

<a id="sym-1873421"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1050 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::size() const
```

AST · строки 1050–1060

```
1052 Объявляет — size_t count = 0;
1053 Объявляет — typename RangeDeque::const_iterator it = mRangeList.begin();
1055 Цикл — for ( ; it != mRangeList.end(); ++it)
1056   Обновляет count операцией += с it->second - it->first
1059 Возвращает count + mIndexArraySize
```

<a id="sym-1873422"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1065 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::clear()
```

AST · строки 1065–1073

```
1067 Записывает в mRange.first значение static_cast<ValueType*>(nullptr)
1068 Записывает в mRange.second значение static_cast<ValueType*>(nullptr)
1069 Вызывает mRangeList.clear()
1070 Записывает в mIter значение mRangeList.end()
1071 Вызывает mIndexArray.reset()
1072 Записывает в mIndexArraySize значение 0
```

<a id="sym-1873423"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::searchAndUpdate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1078 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::searchAndUpdate(const Coord & ijk,ConstAccessor & acc)
```

AST · строки 1078–1086

```
1080 Вызывает this->clear()
1081 Объявляет — const LeafNodeType* leaf = acc.probeConstLeaf(ijk);
1082 Если (leaf && leaf->getIndices(ijk, mRange.first, mRange.second))
1083   Вызывает mRangeList.push_back(mRange)
1084   Записывает в mIter значение mRangeList.begin()
```

<a id="sym-1873424"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::searchAndUpdate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1091 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::searchAndUpdate(const CoordBBox & bbox,ConstAccessor & acc)
```

AST · строки 1091–1100

```
1093 Вызывает this->clear()
1094 Вызывает point_index_grid_internal::pointIndexSearch(mRangeList, acc, bbox)
1096 Если (!mRangeList.empty())
1097   Записывает в mIter значение mRangeList.begin()
1098   Записывает в mRange значение mRangeList.front()
```

<a id="sym-1873425"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::searchAndUpdate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1106 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::searchAndUpdate(const BBoxd & bbox,ConstAccessor & acc,const PointArray & points,const math::Transform & xform)
```

AST · строки 1106–1143

```
1109 Вызывает this->clear()
1111 Объявляет — std::vector<CoordBBox> searchRegions;
1112 Объявляет — CoordBBox region(Coord::round(bbox.min()), Coord::round(bbox.max()));
1114 Объявляет — const Coord dim = region.dim();
1115 Объявляет — const int minExtent = std::min(dim[0], std::min(dim[1], dim[2]));
1117 Если (minExtent > 2)
1119   Объявляет — CoordBBox ibox = region;
1120   Вызывает ibox.expand(-1)
1122   Вызывает point_index_grid_internal::pointIndexSearch(mRangeList, acc, ibox)
1125   Вызывает ibox.expand(1)
1126   Вызывает point_index_grid_internal::constructExclusiveRegions(searchRegions, region, ibox)
1127 Иначе
1128   Вызывает searchRegions.push_back(region)
1132 Объявляет — std::deque<ValueType> filteredIndices;
1133 Объявляет — point_index_grid_internal::BBoxFilter<PointArray, ValueType> filter(mRangeList, filteredIndices, bbox, points, xform);
1136 Цикл — for (size_t n = 0, N = searchRegions.size(); n < N; ++n)
1137   Вызывает point_index_grid_internal::filteredPointIndexSearch(filter, acc, searchRegions[n])
1140 Вызывает point_index_grid_internal::dequeToArray(filteredIndices, mIndexArray, mIndexArraySize)
1142 Вызывает this->reset()
```

<a id="sym-1873426"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::searchAndUpdate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1149 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::searchAndUpdate(const Vec3d & center,double radius,ConstAccessor & acc,const PointArray & points,const math::Transform & xform,bool subvoxelAccuracy)
```

AST · строки 1149–1195

```
1153 Вызывает this->clear()
1154 Объявляет — std::vector<CoordBBox> searchRegions;
1157 Объявляет — CoordBBox bbox( Coord::round(Vec3d(center[0] - radius, center[1] - radius, center[2] - radius)), Coord::round(Vec3d(center[0] + radius, center[1] + radius, center[2] + radius)));
1160 Вызывает bbox.expand(1)
1162 Объявляет — const double iRadius = radius * double(1.0 / std::sqrt(3.0));
1163 Если (iRadius > 2.0)
1165   Объявляет — CoordBBox ibox( Coord::round(Vec3d(center[0] - iRadius, center[1] - iRadius, center[2] - iRadius)), Coord::round(Vec3d(center[0] + iRadius, center[1] + iRadius, center[2] + iRadius)));
1168   Вызывает ibox.expand(-1)
1171   Вызывает point_index_grid_internal::pointIndexSearch(mRangeList, acc, ibox)
1173   Вызывает ibox.expand(1)
1174   Вызывает point_index_grid_internal::constructExclusiveRegions(searchRegions, bbox, ibox)
1175 Иначе
1176   Вызывает searchRegions.push_back(bbox)
1180 Объявляет — std::deque<ValueType> filteredIndices;
1181 Объявляет — const double leafNodeDim = double(TreeType::LeafNodeType::DIM);
1183 Операция — using FilterT = point_index_grid_internal::RadialRangeFilter<PointArray, ValueType>;
1185 Объявляет — FilterT filter(mRangeList, filteredIndices, center, radius, points, xform, leafNodeDim, subvoxelAccuracy);
1188 Цикл — for (size_t n = 0, N = searchRegions.size(); n < N; ++n)
1189   Вызывает point_index_grid_internal::filteredPointIndexSearch(filter, acc, searchRegions[n])
1192 Вызывает point_index_grid_internal::dequeToArray(filteredIndices, mIndexArray, mIndexArraySize)
1194 Вызывает this->reset()
```

<a id="sym-1873427"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::worldSpaceSearchAndUpdate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1201 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::worldSpaceSearchAndUpdate(const BBoxd & bbox,ConstAccessor & acc,const PointArray & points,const math::Transform & xform)
```

AST · строки 1201–1206

```
1204 Вызывает this->searchAndUpdate( BBoxd(xform.worldToIndex(bbox.min()), xform.worldToIndex(bbox.max())), acc, points, xform)
```

<a id="sym-1873428"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::worldSpaceSearchAndUpdate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1212 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexIterator::worldSpaceSearchAndUpdate(const Vec3d & center,double radius,ConstAccessor & acc,const PointArray & points,const math::Transform & xform,bool subvoxelAccuracy)
```

AST · строки 1212–1218

```
1216 Вызывает this->searchAndUpdate(xform.worldToIndex(center), (radius / xform.voxelSize()[0]), acc, points, xform, subvoxelAccuracy)
```

<a id="sym-1873429"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexFilter::PointIndexFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1227 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::PointIndexFilter::PointIndexFilter(const PointArray & points,const TreeType & tree,const math::Transform & xform)
```

AST · строки 1227–1231

```
1229 Инициализирует — : mPoints(&points), mAcc(tree), mXform(xform), mInvVoxelSize(1.0/xform.voxelSize()[0])
1230 Пустое тело функции.
```

<a id="sym-1873430"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexFilter::PointIndexFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1236 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::PointIndexFilter::PointIndexFilter(const PointIndexFilter & rhs)
```

AST · строки 1236–1242

```
1237 Инициализирует — : mPoints(rhs.mPoints) , mAcc(rhs.mAcc.tree()) , mXform(rhs.mXform) , mInvVoxelSize(rhs.mInvVoxelSize)
1241 Пустое тело функции.
```

<a id="sym-1873431"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexFilter::searchAndApply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1248 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexFilter::searchAndApply(const PosType & center,ScalarType radius,FilterType & op)
```

AST · строки 1248–1272

```
1251 Если (radius * mInvVoxelSize < ScalarType(8.0))
1252   Вызывает mIter.searchAndUpdate(openvdb::CoordBBox( mXform.worldToIndexCellCentered(center - radius), mXform.worldToIndexCellCentered(center + radius)), mAcc)
1255 Иначе
1256   Вызывает mIter.worldSpaceSearchAndUpdate( center, radius, mAcc, *mPoints, mXform, /*subvoxelAccuracy=*/false)
1260 Объявляет — const ScalarType radiusSqr = radius * radius;
1261 Объявляет — ScalarType distSqr = 0.0;
1262 Объявляет — PosType pos;
1263 Цикл — for (; mIter; ++mIter)
1264   Вызывает mPoints->getPos(*mIter, pos)
1265   Обновляет pos операцией -= с center
1266   Записывает в distSqr значение pos.lengthSqr()
1268   Если (distSqr < radiusSqr)
1269     Вызывает op(distSqr, *mIter)
```

<a id="sym-1873432"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createPointIndexGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1280 · function

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createPointIndexGrid(const PointArrayT & points,const math::Transform & xform)
```

AST с фрагментами · строки 1280–1291

```
1282 Объявляет — typename GridT::Ptr grid = GridT::create(typename GridT::ValueType(0));
1283 Вызывает grid->setTransform(xform.copy())
1285 Если (points.size() > 0)
1286   Вызывает point_index_grid_internal::constructPointTree( grid->tree(), grid->transform(), points)
1290 Возвращает grid
```

<a id="sym-1873433"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createPointIndexGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1296 · function

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createPointIndexGrid(const PointArrayT & points,double voxelSize)
```

AST · строки 1296–1300

```
1298 Объявляет — math::Transform::Ptr xform = math::Transform::createLinearTransform(voxelSize);
1299 Возвращает createPointIndexGrid<GridT>(points, *xform)
```

<a id="sym-1873434"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::isValidPartition

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1305 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::isValidPartition(const PointArrayT & points,const GridT & grid)
```

AST · строки 1305–1327

```
1307 Объявляет — tree::LeafManager<const typename GridT::TreeType> leafs(grid.tree());
1309 Объявляет — size_t pointCount = 0;
1310 Цикл — for (size_t n = 0, N = leafs.leafCount(); n < N; ++n)
1311   Обновляет pointCount операцией += с leafs.leaf(n).indices().size()
1314 Если (points.size() != pointCount)
1315   Возвращает false
1318 Объявляет — std::atomic<bool> changed;
1319 Записывает в changed значение false
1321 Объявляет — point_index_grid_internal::ValidPartitioningOp<PointArrayT> op(changed, points, grid.transform());
1324 Вызывает leafs.foreach(op)
1326 Возвращает !bool(changed)
```

<a id="sym-1873435"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::getValidPointIndexGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1332 · function

```
GridT::ConstPtr openvdb::OPENVDB_VERSION_NAME::tools::getValidPointIndexGrid(const PointArrayT & points,const typename GridT::ConstPtr & grid)
```

AST · строки 1332–1339

```
1334 Если (isValidPartition(points, *grid))
1335   Возвращает grid
1338 Возвращает createPointIndexGrid<GridT>(points, grid->transform())
```

<a id="sym-1873436"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::getValidPointIndexGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1344 · function

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::getValidPointIndexGrid(const PointArrayT & points,const typename GridT::Ptr & grid)
```

AST · строки 1344–1351

```
1346 Если (isValidPartition(points, *grid))
1347   Возвращает grid
1350 Возвращает createPointIndexGrid<GridT>(points, grid->transform())
```

<a id="sym-1873437"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::indices

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1367 · function

```
IndexArray & openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::indices()
```

Границы Ctags · строки 1367–1367

```
1367 Возвращает mIndices
```

<a id="sym-1873438"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::indices

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1368 · function

```
const IndexArray & openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::indices() const
```

Границы Ctags · строки 1368–1368

```
1368 Возвращает mIndices
```

<a id="sym-1873439"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::getIndices

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1370 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::getIndices(const Coord & ijk,const ValueType * & begin,const ValueType * & end) const
```

[Разбор связанной реализации](symbols-1874.md#sym-1873538)

<a id="sym-1873440"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::getIndices

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1371 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::getIndices(Index offset,const ValueType * & begin,const ValueType * & end) const
```

[Разбор связанной реализации](symbols-1874.md#sym-1873539)

<a id="sym-1873441"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setOffsetOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1373 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setOffsetOn(Index offset,const ValueType & val)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873540)

<a id="sym-1873442"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setOffsetOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1374 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setOffsetOnly(Index offset,const ValueType & val)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873541)

<a id="sym-1873443"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::isEmpty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1376 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::isEmpty(const CoordBBox & bbox) const
```

[Разбор связанной реализации](symbols-1874.md#sym-1873542)

<a id="sym-1873444"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::PointIndexLeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1399 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::PointIndexLeafNode()
```

AST · строки 1399–1399

```
1399 Инициализирует — : BaseLeaf(), mIndices()
1399 Пустое тело функции.
```

<a id="sym-1873445"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::PointIndexLeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1402 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::PointIndexLeafNode(const Coord & coords,const T & value=zeroVal<T> (),bool active=false)
```

AST · строки 1402–1406

```
1403 Инициализирует — : BaseLeaf(coords, value, active) , mIndices()
1405 Пустое тело функции.
```

<a id="sym-1873446"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::PointIndexLeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1408 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::PointIndexLeafNode(PartialCreate,const Coord & coords,const T & value=zeroVal<T> (),bool active=false)
```

AST · строки 1408–1413

```
1410 Инициализирует — : BaseLeaf(PartialCreate(), coords, value, active) , mIndices()
1412 Пустое тело функции.
```

<a id="sym-1873447"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::PointIndexLeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1416 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::PointIndexLeafNode(const PointIndexLeafNode & rhs)
```

AST · строки 1416–1416

```
1416 Инициализирует — : BaseLeaf(rhs), mIndices(rhs.mIndices)
1416 Пустое тело функции.
```

<a id="sym-1873448"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::hasSameTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1421 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::hasSameTopology(const PointIndexLeafNode<OtherType,OtherLog2Dim> * other) const
```

Возвращает результат BaseLeaf::hasSameTopology с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1421–1423

```
1422 Возвращает BaseLeaf::hasSameTopology(other)
```

<a id="sym-1873449"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1426 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::operator ==(const PointIndexLeafNode & other) const
```

AST · строки 1426–1426

```
1426 Возвращает BaseLeaf::operator==(other)
```

<a id="sym-1873450"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1428 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::operator !=(const PointIndexLeafNode & other) const
```

AST · строки 1428–1428

```
1428 Возвращает !(other == *this)
```

<a id="sym-1873451"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1430 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::merge(const PointIndexLeafNode & rhs)
```

AST · строки 1430–1432

```
1431 Вызывает BaseLeaf::template merge<Policy>(rhs)
```

<a id="sym-1873452"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1433 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::merge(const ValueType & tileValue,bool tileActive)
```

AST · строки 1433–1435

```
1434 Вызывает BaseLeaf::template merge<Policy>(tileValue, tileActive)
```

<a id="sym-1873453"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1438 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::merge(const PointIndexLeafNode & other,const ValueType &,const ValueType &)
```

AST · строки 1438–1442

```
1441 Вызывает BaseLeaf::template merge<Policy>(other)
```

<a id="sym-1873454"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::addLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1444 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::addLeaf(PointIndexLeafNode *)
```

AST · строки 1444–1444

```
1444 Пустое тело функции.
```

<a id="sym-1873455"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::addLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1446 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::addLeafAndCache(PointIndexLeafNode *,AccessorT &)
```

AST · строки 1446–1446

```
1446 Пустое тело функции.
```

<a id="sym-1873456"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::touchLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1450 · function

```
PointIndexLeafNode * openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::touchLeaf(const Coord &)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1450–1450

```
1450 Возвращает this
```

<a id="sym-1873457"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::touchLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1452 · function

```
PointIndexLeafNode * openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::touchLeafAndCache(const Coord &,AccessorT &)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1452–1452

```
1452 Возвращает this
```

<a id="sym-1873458"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::probeNodeAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1455 · function

```
NodeT * openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::probeNodeAndCache(const Coord &,AccessorT &)
```

AST с фрагментами · строки 1455–1461

```
1457 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN if (!(std::is_same<NodeT, PointIndexLeafNode>::value))
1458 Возвращает nullptr
1459 Возвращает reinterpret_cast<NodeT*>(this)
1460 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1873459"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::probeLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1462 · function

```
PointIndexLeafNode * openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::probeLeaf(const Coord &)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1462–1462

```
1462 Возвращает this
```

<a id="sym-1873460"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::probeLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1464 · function

```
PointIndexLeafNode * openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::probeLeafAndCache(const Coord &,AccessorT &)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1464–1464

```
1464 Возвращает this
```

<a id="sym-1873461"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::probeConstLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1469 · function

```
const PointIndexLeafNode * openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::probeConstLeaf(const Coord &) const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1469–1469

```
1469 Возвращает this
```

<a id="sym-1873462"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::probeConstLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1471 · function

```
const PointIndexLeafNode * openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::probeConstLeafAndCache(const Coord &,AccessorT &) const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1471–1471

```
1471 Возвращает this
```

<a id="sym-1873463"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::probeLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1473 · function

```
const PointIndexLeafNode * openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::probeLeafAndCache(const Coord &,AccessorT &) const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1473–1473

```
1473 Возвращает this
```

<a id="sym-1873464"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::probeLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1474 · function

```
const PointIndexLeafNode * openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::probeLeaf(const Coord &) const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1474–1474

```
1474 Возвращает this
```

<a id="sym-1873465"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::probeConstNodeAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1476 · function

```
const NodeT * openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::probeConstNodeAndCache(const Coord &,AccessorT &) const
```

AST с фрагментами · строки 1476–1482

```
1478 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN if (!(std::is_same<NodeT, PointIndexLeafNode>::value))
1479 Возвращает nullptr
1480 Возвращает reinterpret_cast<const NodeT*>(this)
1481 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1873466"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1488 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::readBuffers(std::istream & is,bool fromHalf=false)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873543)

<a id="sym-1873467"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1489 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::readBuffers(std::istream & is,const CoordBBox &,bool fromHalf=false)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873544)

<a id="sym-1873468"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::writeBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1490 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::writeBuffers(std::ostream & os,bool toHalf=false) const
```

[Разбор связанной реализации](symbols-1874.md#sym-1873545)

<a id="sym-1873469"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1493 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::memUsage() const
```

[Разбор связанной реализации](symbols-1874.md#sym-1873546)

<a id="sym-1873470"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::memUsageIfLoaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1494 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::memUsageIfLoaded() const
```

[Разбор связанной реализации](symbols-1874.md#sym-1873547)

<a id="sym-1873471"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::assertNonmodifiable

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1502 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::assertNonmodifiable()
```

Передаёт управление OPENVDB_ASSERT с аргументами false && "Cannot modify voxel values in a PointIndexTree.". Сам вызов записан как отдельная инструкция.

AST · строки 1502–1504

```
1503 Вызывает OPENVDB_ASSERT(false && "Cannot modify voxel values in a PointIndexTree.")
```

<a id="sym-1873472"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1506 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setActiveState(const Coord &,bool)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1506–1506

```
1506 Вызывает assertNonmodifiable()
```

<a id="sym-1873473"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1507 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setActiveState(Index,bool)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1507–1507

```
1507 Вызывает assertNonmodifiable()
```

<a id="sym-1873474"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValueOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1509 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValueOnly(const Coord &,const ValueType &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1509–1509

```
1509 Вызывает assertNonmodifiable()
```

<a id="sym-1873475"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValueOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1510 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValueOnly(Index,const ValueType &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1510–1510

```
1510 Вызывает assertNonmodifiable()
```

<a id="sym-1873476"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1512 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValueOff(const Coord &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1512–1512

```
1512 Вызывает assertNonmodifiable()
```

<a id="sym-1873477"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1513 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValueOff(Index)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1513–1513

```
1513 Вызывает assertNonmodifiable()
```

<a id="sym-1873478"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1515 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValueOff(const Coord &,const ValueType &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1515–1515

```
1515 Вызывает assertNonmodifiable()
```

<a id="sym-1873479"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1516 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValueOff(Index,const ValueType &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1516–1516

```
1516 Вызывает assertNonmodifiable()
```

<a id="sym-1873480"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1518 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValueOn(const Coord &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1518–1518

```
1518 Вызывает assertNonmodifiable()
```

<a id="sym-1873481"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1519 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValueOn(Index)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1519–1519

```
1519 Вызывает assertNonmodifiable()
```

<a id="sym-1873482"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1521 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValueOn(const Coord &,const ValueType &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1521–1521

```
1521 Вызывает assertNonmodifiable()
```

<a id="sym-1873483"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1522 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValueOn(Index,const ValueType &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1522–1522

```
1522 Вызывает assertNonmodifiable()
```

<a id="sym-1873484"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1524 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValue(const Coord &,const ValueType &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1524–1524

```
1524 Вызывает assertNonmodifiable()
```

<a id="sym-1873485"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValuesOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1526 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValuesOn()
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1526–1526

```
1526 Вызывает assertNonmodifiable()
```

<a id="sym-1873486"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValuesOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1527 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValuesOff()
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1527–1527

```
1527 Вызывает assertNonmodifiable()
```

<a id="sym-1873487"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1530 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::modifyValue(Index,const ModifyOp &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1530–1530

```
1530 Вызывает assertNonmodifiable()
```

<a id="sym-1873488"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1533 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::modifyValue(const Coord &,const ModifyOp &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1533–1533

```
1533 Вызывает assertNonmodifiable()
```

<a id="sym-1873489"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::modifyValueAndActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1536 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::modifyValueAndActiveState(const Coord &,const ModifyOp &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1536–1536

```
1536 Вызывает assertNonmodifiable()
```

<a id="sym-1873490"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::clip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1538 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::clip(const CoordBBox &,const ValueType &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1538–1538

```
1538 Вызывает assertNonmodifiable()
```

<a id="sym-1873491"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1540 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::fill(const CoordBBox &,const ValueType &,bool)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1540–1540

```
1540 Вызывает assertNonmodifiable()
```

<a id="sym-1873492"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1541 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::fill(const ValueType &)
```

AST · строки 1541–1541

```
1541 Пустое тело функции.
```

<a id="sym-1873493"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1542 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::fill(const ValueType &,bool)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1542–1542

```
1542 Вызывает assertNonmodifiable()
```

<a id="sym-1873494"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValueOnlyAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1545 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValueOnlyAndCache(const Coord &,const ValueType &,AccessorT &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1545–1545

```
1545 Вызывает assertNonmodifiable()
```

<a id="sym-1873495"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::modifyValueAndActiveStateAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1548 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::modifyValueAndActiveStateAndCache(const Coord &,const ModifyOp &,AccessorT &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1548–1550

```
1549 Вызывает assertNonmodifiable()
```

<a id="sym-1873496"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValueOffAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1553 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setValueOffAndCache(const Coord &,const ValueType &,AccessorT &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1553–1553

```
1553 Вызывает assertNonmodifiable()
```

<a id="sym-1873497"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setActiveStateAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1556 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setActiveStateAndCache(const Coord &,bool,AccessorT &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1556–1556

```
1556 Вызывает assertNonmodifiable()
```

<a id="sym-1873498"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::resetBackground

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1558 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::resetBackground(const ValueType &,const ValueType &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1558–1558

```
1558 Вызывает assertNonmodifiable()
```

<a id="sym-1873499"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::signedFloodFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1560 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::signedFloodFill(const ValueType &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1560–1560

```
1560 Вызывает assertNonmodifiable()
```

<a id="sym-1873500"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::signedFloodFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1561 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::signedFloodFill(const ValueType &,const ValueType &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1561–1561

```
1561 Вызывает assertNonmodifiable()
```

<a id="sym-1873501"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::negate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1563 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::negate()
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1563–1563

```
1563 Вызывает assertNonmodifiable()
```

<a id="sym-1873502"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::cbeginValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1612 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::cbeginValueOn() const
```

AST · строки 1612–1612

```
1612 Возвращает ValueOnCIter(VMASK_.beginOn(), this)
```

<a id="sym-1873503"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::beginValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1613 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::beginValueOn() const
```

AST · строки 1613–1613

```
1613 Возвращает ValueOnCIter(VMASK_.beginOn(), this)
```

<a id="sym-1873504"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::beginValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1614 · function

```
ValueOnIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::beginValueOn()
```

AST · строки 1614–1614

```
1614 Возвращает ValueOnIter(VMASK_.beginOn(), this)
```

<a id="sym-1873505"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::cbeginValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1615 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::cbeginValueOff() const
```

AST · строки 1615–1615

```
1615 Возвращает ValueOffCIter(VMASK_.beginOff(), this)
```

<a id="sym-1873506"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::beginValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1616 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::beginValueOff() const
```

AST · строки 1616–1616

```
1616 Возвращает ValueOffCIter(VMASK_.beginOff(), this)
```

<a id="sym-1873507"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::beginValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1617 · function

```
ValueOffIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::beginValueOff()
```

AST · строки 1617–1617

```
1617 Возвращает ValueOffIter(VMASK_.beginOff(), this)
```

<a id="sym-1873508"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::cbeginValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1618 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::cbeginValueAll() const
```

AST · строки 1618–1618

```
1618 Возвращает ValueAllCIter(VMASK_.beginDense(), this)
```

<a id="sym-1873509"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::beginValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1619 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::beginValueAll() const
```

AST · строки 1619–1619

```
1619 Возвращает ValueAllCIter(VMASK_.beginDense(), this)
```

<a id="sym-1873510"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::beginValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1620 · function

```
ValueAllIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::beginValueAll()
```

AST · строки 1620–1620

```
1620 Возвращает ValueAllIter(VMASK_.beginDense(), this)
```

<a id="sym-1873511"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::cendValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1622 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::cendValueOn() const
```

AST · строки 1622–1622

```
1622 Возвращает ValueOnCIter(VMASK_.endOn(), this)
```

<a id="sym-1873512"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::endValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1623 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::endValueOn() const
```

AST · строки 1623–1623

```
1623 Возвращает ValueOnCIter(VMASK_.endOn(), this)
```

<a id="sym-1873513"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::endValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1624 · function

```
ValueOnIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::endValueOn()
```

AST · строки 1624–1624

```
1624 Возвращает ValueOnIter(VMASK_.endOn(), this)
```

<a id="sym-1873514"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::cendValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1625 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::cendValueOff() const
```

AST · строки 1625–1625

```
1625 Возвращает ValueOffCIter(VMASK_.endOff(), this)
```

<a id="sym-1873515"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::endValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1626 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::endValueOff() const
```

AST · строки 1626–1626

```
1626 Возвращает ValueOffCIter(VMASK_.endOff(), this)
```

<a id="sym-1873516"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::endValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1627 · function

```
ValueOffIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::endValueOff()
```

AST · строки 1627–1627

```
1627 Возвращает ValueOffIter(VMASK_.endOff(), this)
```

<a id="sym-1873517"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::cendValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1628 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::cendValueAll() const
```

AST · строки 1628–1628

```
1628 Возвращает ValueAllCIter(VMASK_.endDense(), this)
```

<a id="sym-1873518"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::endValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1629 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::endValueAll() const
```

AST · строки 1629–1629

```
1629 Возвращает ValueAllCIter(VMASK_.endDense(), this)
```

<a id="sym-1873519"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::endValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1630 · function

```
ValueAllIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::endValueAll()
```

AST · строки 1630–1630

```
1630 Возвращает ValueAllIter(VMASK_.endDense(), this)
```

<a id="sym-1873520"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::cbeginChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1632 · function

```
ChildOnCIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::cbeginChildOn() const
```

AST · строки 1632–1632

```
1632 Возвращает ChildOnCIter(VMASK_.endOn(), this)
```

<a id="sym-1873521"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::beginChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1633 · function

```
ChildOnCIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::beginChildOn() const
```

AST · строки 1633–1633

```
1633 Возвращает ChildOnCIter(VMASK_.endOn(), this)
```

<a id="sym-1873522"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::beginChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1634 · function

```
ChildOnIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::beginChildOn()
```

AST · строки 1634–1634

```
1634 Возвращает ChildOnIter(VMASK_.endOn(), this)
```

<a id="sym-1873523"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::cbeginChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1635 · function

```
ChildOffCIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::cbeginChildOff() const
```

AST · строки 1635–1635

```
1635 Возвращает ChildOffCIter(VMASK_.endOff(), this)
```

<a id="sym-1873524"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::beginChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1636 · function

```
ChildOffCIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::beginChildOff() const
```

AST · строки 1636–1636

```
1636 Возвращает ChildOffCIter(VMASK_.endOff(), this)
```

<a id="sym-1873525"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::beginChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1637 · function

```
ChildOffIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::beginChildOff()
```

AST · строки 1637–1637

```
1637 Возвращает ChildOffIter(VMASK_.endOff(), this)
```

<a id="sym-1873526"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::cbeginChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1638 · function

```
ChildAllCIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::cbeginChildAll() const
```

AST · строки 1638–1638

```
1638 Возвращает ChildAllCIter(VMASK_.beginDense(), this)
```

<a id="sym-1873527"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::beginChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1639 · function

```
ChildAllCIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::beginChildAll() const
```

AST · строки 1639–1639

```
1639 Возвращает ChildAllCIter(VMASK_.beginDense(), this)
```

<a id="sym-1873528"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::beginChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1640 · function

```
ChildAllIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::beginChildAll()
```

AST · строки 1640–1640

```
1640 Возвращает ChildAllIter(VMASK_.beginDense(), this)
```

<a id="sym-1873529"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::cendChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1642 · function

```
ChildOnCIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::cendChildOn() const
```

AST · строки 1642–1642

```
1642 Возвращает ChildOnCIter(VMASK_.endOn(), this)
```

<a id="sym-1873530"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::endChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1643 · function

```
ChildOnCIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::endChildOn() const
```

AST · строки 1643–1643

```
1643 Возвращает ChildOnCIter(VMASK_.endOn(), this)
```

<a id="sym-1873531"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::endChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1644 · function

```
ChildOnIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::endChildOn()
```

AST · строки 1644–1644

```
1644 Возвращает ChildOnIter(VMASK_.endOn(), this)
```

<a id="sym-1873532"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::cendChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1645 · function

```
ChildOffCIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::cendChildOff() const
```

AST · строки 1645–1645

```
1645 Возвращает ChildOffCIter(VMASK_.endOff(), this)
```

<a id="sym-1873533"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::endChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1646 · function

```
ChildOffCIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::endChildOff() const
```

AST · строки 1646–1646

```
1646 Возвращает ChildOffCIter(VMASK_.endOff(), this)
```

<a id="sym-1873534"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::endChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1647 · function

```
ChildOffIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::endChildOff()
```

AST · строки 1647–1647

```
1647 Возвращает ChildOffIter(VMASK_.endOff(), this)
```

<a id="sym-1873535"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::cendChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1648 · function

```
ChildAllCIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::cendChildAll() const
```

AST · строки 1648–1648

```
1648 Возвращает ChildAllCIter(VMASK_.endDense(), this)
```

<a id="sym-1873536"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::endChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1649 · function

```
ChildAllCIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::endChildAll() const
```

AST · строки 1649–1649

```
1649 Возвращает ChildAllCIter(VMASK_.endDense(), this)
```

<a id="sym-1873537"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::endChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1650 · function

```
ChildAllIter openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::endChildAll()
```

AST · строки 1650–1650

```
1650 Возвращает ChildAllIter(VMASK_.endDense(), this)
```

<a id="sym-1873538"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::getIndices

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1657 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::getIndices(const Coord & ijk,const ValueType * & begin,const ValueType * & end) const
```

AST · строки 1657–1661

```
1660 Возвращает getIndices(LeafNodeType::coordToOffset(ijk), begin, end)
```

<a id="sym-1873539"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::getIndices

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1666 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::getIndices(Index offset,const ValueType * & begin,const ValueType * & end) const
```

AST · строки 1666–1676

```
1669 Если (this->isValueMaskOn(offset))
1670   Объявляет — const ValueType* dataPtr = &mIndices.front();
1671   Записывает в begin значение dataPtr + (offset == 0 ? ValueType(0) : this->buffer()[offset - 1])
1672   Записывает в end значение dataPtr + this->buffer()[offset]
1673   Возвращает true
1675 Возвращает false
```

<a id="sym-1873540"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setOffsetOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1681 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setOffsetOn(Index offset,const ValueType & val)
```

AST · строки 1681–1685

```
1683 Вызывает this->buffer().setValue(offset, val)
1684 Вызывает this->setValueMaskOn(offset)
```

<a id="sym-1873541"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setOffsetOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1690 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::setOffsetOnly(Index offset,const ValueType & val)
```

AST · строки 1690–1693

```
1692 Вызывает this->buffer().setValue(offset, val)
```

<a id="sym-1873542"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::isEmpty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1698 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::isEmpty(const CoordBBox & bbox) const
```

AST · строки 1698–1717

```
1700 Объявляет — Index xPos, pos, zStride = Index(bbox.max()[2] - bbox.min()[2]);
1701 Объявляет — Coord ijk;
1703 Цикл — for (ijk[0] = bbox.min()[0]; ijk[0] <= bbox.max()[0]; ++ijk[0])
1704   Записывает в xPos значение (ijk[0] & (DIM - 1u)) << (2 * LOG2DIM)
1706   Цикл — for (ijk[1] = bbox.min()[1]; ijk[1] <= bbox.max()[1]; ++ijk[1])
1707     Записывает в pos значение xPos + ((ijk[1] & (DIM - 1u)) << LOG2DIM)
1708     Обновляет pos операцией += с (bbox.min()[2] & (DIM - 1u))
1710     Если (this->buffer()[pos+zStride] > (pos == 0 ? T(0) : this->buffer()[pos - 1]))
1711       Возвращает false
1716 Возвращает true
```

<a id="sym-1873543"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1722 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::readBuffers(std::istream & is,bool fromHalf)
```

AST · строки 1722–1731

```
1724 Вызывает BaseLeaf::readBuffers(is, fromHalf)
1726 Объявляет — Index64 numIndices = Index64(0);
1727 Вызывает is.read(reinterpret_cast<char*>(&numIndices), sizeof(Index64))
1729 Вызывает mIndices.resize(size_t(numIndices))
1730 Вызывает is.read(reinterpret_cast<char*>(mIndices.data()), numIndices * sizeof(T))
```

<a id="sym-1873544"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1736 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::readBuffers(std::istream & is,const CoordBBox & bbox,bool fromHalf)
```

AST · строки 1736–1766

```
1739 Вызывает BaseLeaf::readBuffers(is, bbox, fromHalf)
1741 Объявляет — Index64 numIndices = Index64(0);
1742 Вызывает is.read(reinterpret_cast<char*>(&numIndices), sizeof(Index64))
1744 Объявляет — const Index64 numBytes = numIndices * sizeof(T);
1746 Если (bbox.hasOverlap(this->getNodeBoundingBox()))
1747   Вызывает mIndices.resize(size_t(numIndices))
1748   Вызывает is.read(reinterpret_cast<char*>(mIndices.data()), numBytes)
1752 Иначе
1754   Объявляет — std::unique_ptr<char[]> buf{new char[numBytes]};
1755   Вызывает is.read(buf.get(), numBytes)
1759 Объявляет — Index64 auxDataBytes = Index64(0);
1760 Вызывает is.read(reinterpret_cast<char*>(&auxDataBytes), sizeof(Index64))
1761 Если (auxDataBytes > 0)
1763   Объявляет — std::unique_ptr<char[]> auxData{new char[auxDataBytes]};
1764   Вызывает is.read(auxData.get(), auxDataBytes)
```

<a id="sym-1873545"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::writeBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1771 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::writeBuffers(std::ostream & os,bool toHalf) const
```

AST · строки 1771–1782

```
1773 Вызывает BaseLeaf::writeBuffers(os, toHalf)
1775 Объявляет — Index64 numIndices = Index64(mIndices.size());
1776 Вызывает os.write(reinterpret_cast<const char*>(&numIndices), sizeof(Index64))
1777 Вызывает os.write(reinterpret_cast<const char*>(mIndices.data()), numIndices * sizeof(T))
1780 Объявляет — const Index64 auxDataBytes = Index64(0);
1781 Вызывает os.write(reinterpret_cast<const char*>(&auxDataBytes), sizeof(Index64))
```

<a id="sym-1873546"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1787 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::memUsage() const
```

AST · строки 1787–1790

```
1789 Возвращает BaseLeaf::memUsage() + Index64((sizeof(T)*mIndices.capacity()) + sizeof(mIndices))
```

<a id="sym-1873547"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::memUsageIfLoaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointIndexGrid.h, строка 1794 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::PointIndexLeafNode::memUsageIfLoaded() const
```

AST · строки 1794–1797

```
1796 Возвращает BaseLeaf::memUsageIfLoaded() + Index64((sizeof(T)*mIndices.capacity()) + sizeof(mIndices))
```

<a id="sym-1873548"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::PointPartitioner

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 98 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::PointPartitioner()
```

[Разбор связанной реализации](symbols-1874.md#sym-1873601)

<a id="sym-1873549"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::construct

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 110 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::construct(const PointArray & points,const math::Transform & xform,bool voxelOrder=false,bool recordVoxelOffsets=false,bool cellCenteredTransform=true)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873605)

Комментарий исходника

```
@brief  Partitions point indices into @c BucketLog2Dim aligned buckets.

@param points                 list of world space points.
@param xform                  world to index space transform.
@param voxelOrder             sort point indices by local voxel offsets.
@param recordVoxelOffsets     construct local voxel offsets
@param cellCenteredTransform  toggle the cell-centered interpretation that imagines world
space as divided into discrete cells (e.g., cubes) centered
on the image of the index-space lattice points.
```

<a id="sym-1873550"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 125 · prototype

```
Ptr openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::create(const PointArray & points,const math::Transform & xform,bool voxelOrder=false,bool recordVoxelOffsets=false,bool cellCenteredTransform=true)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873606)

Комментарий исходника

```
@brief  Partitions point indices into @c BucketLog2Dim aligned buckets.

@param points                 list of world space points.
@param xform                  world to index space transform.
@param voxelOrder             sort point indices by local voxel offsets.
@param recordVoxelOffsets     construct local voxel offsets
@param cellCenteredTransform  toggle the cell-centered interpretation that imagines world
space as divided into discrete cells (e.g., cubes) centered
on the image of the index-space lattice points.
```

<a id="sym-1873551"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 131 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::size() const
```

AST · строки 131–131

```
131 Возвращает mPageCount
```

<a id="sym-1873552"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::empty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 134 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::empty() const
```

Результат определяет оператор == для левого операнда mPageCount и правого операнда 0.

AST · строки 134–134

```
134 Возвращает mPageCount == 0
```

<a id="sym-1873553"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 137 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::clear()
```

[Разбор связанной реализации](symbols-1874.md#sym-1873602)

Комментарий исходника

```
@brief Removes all data and frees up memory.
```

<a id="sym-1873554"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::swap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 140 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::swap(PointPartitioner &)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873603)

Комментарий исходника

```
@brief Exchanges the content of the container by another.
```

<a id="sym-1873555"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::indices

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 143 · prototype

```
IndexIterator openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::indices(size_t n) const
```

[Разбор связанной реализации](symbols-1874.md#sym-1873604)

Комментарий исходника

```
@brief Returns the point indices for bucket @a n
```

<a id="sym-1873556"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::getBBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 146 · function

```
CoordBBox openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::getBBox(size_t n) const
```

AST · строки 146–148

```
147 Возвращает CoordBBox::createCube(mPageCoordinates[n], (1u << BucketLog2Dim))
```

<a id="sym-1873557"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::origin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 151 · function

```
const Coord & openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::origin(size_t n) const
```

Возвращает результат индексирования mPageCoordinates значением n. Проверка допустимости индекса внутри оператора [] зависит от типа mPageCoordinates.

Границы Ctags · строки 151–151

```
151 Возвращает mPageCoordinates[n]
```

<a id="sym-1873558"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::voxelOffsets

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 155 · function

```
const VoxelOffsetArray & openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::voxelOffsets() const
```

Границы Ctags · строки 155–155

```
155 Возвращает mVoxelOffsets
```

<a id="sym-1873559"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::usingCellCenteredTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 160 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::usingCellCenteredTransform() const
```

AST · строки 160–160

```
160 Возвращает mUsingCellCenteredTransform
```

<a id="sym-1873560"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::PointPartitioner

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 164 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::PointPartitioner(const PointPartitioner &)
```

Комментарий исходника

```
Disallow copying
```

<a id="sym-1873561"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 165 · prototype

```
PointPartitioner & openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::operator =(const PointPartitioner &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1873562"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::IndexIterator::IndexIterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 186 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::IndexIterator::IndexIterator(IndexType * begin=nullptr,IndexType * end=nullptr)
```

AST · строки 186–187

```
187 Инициализирует — : mBegin(begin), mEnd(end), mItem(begin)
187 Пустое тело функции.
```

<a id="sym-1873563"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::IndexIterator::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 190 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::IndexIterator::reset()
```

Выполняет присваивание mItem из mBegin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 190–190

```
190 Записывает в mItem значение mBegin
```

<a id="sym-1873564"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::IndexIterator::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 193 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::IndexIterator::size() const
```

AST · строки 193–193

```
193 Возвращает mEnd - mBegin
```

<a id="sym-1873565"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::IndexIterator::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 196 · function

```
IndexType & openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::IndexIterator::operator *()
```

Границы Ctags · строки 196–196

```
196 Вызывает OPENVDB_ASSERT(mItem != nullptr)
196 Возвращает *mItem
```

<a id="sym-1873566"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::IndexIterator::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 197 · function

```
const IndexType & openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::IndexIterator::operator *() const
```

Границы Ctags · строки 197–197

```
197 Вызывает OPENVDB_ASSERT(mItem != nullptr)
197 Возвращает *mItem
```

<a id="sym-1873567"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::IndexIterator::operator bool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 200 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::IndexIterator::operator bool() const
```

Результат определяет оператор < для левого операнда mItem и правого операнда mEnd.

Границы Ctags · строки 200–200

```
200 Возвращает mItem < mEnd
```

<a id="sym-1873568"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::IndexIterator::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 201 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::IndexIterator::test() const
```

Результат определяет оператор < для левого операнда mItem и правого операнда mEnd.

AST · строки 201–201

```
201 Возвращает mItem < mEnd
```

<a id="sym-1873569"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::IndexIterator::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 204 · function

```
IndexIterator & openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::IndexIterator::operator ++()
```

Границы Ctags · строки 204–204

```
204 Вызывает OPENVDB_ASSERT(this->test())
204 Операция — ++mItem
204 Возвращает *this
```

<a id="sym-1873570"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::IndexIterator::next

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 207 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::IndexIterator::next()
```

AST с фрагментами · строки 207–207

```
207 Вызывает this->operator++()
207 Возвращает this->test()
```

<a id="sym-1873571"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::IndexIterator::increment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 208 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::IndexIterator::increment()
```

AST · строки 208–208

```
208 Вызывает this->next()
208 Возвращает this->test()
```

<a id="sym-1873572"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::IndexIterator::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 211 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::IndexIterator::operator ==(const IndexIterator & other) const
```

Результат определяет оператор == для левого операнда mItem и правого операнда other.mItem.

AST · строки 211–211

```
211 Возвращает mItem == other.mItem
```

<a id="sym-1873573"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::IndexIterator::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 212 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::IndexIterator::operator !=(const IndexIterator & other) const
```

AST с фрагментами · строки 212–212

```
212 Возвращает !this->operator==(other)
```

<a id="sym-1873574"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::ComputePointOrderOp::ComputePointOrderOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 233 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::ComputePointOrderOp::ComputePointOrderOp(PointIndexType * pointOrder,const PointIndexType * bucketCounters,const PointIndexType * bucketOffsets)
```

AST · строки 233–239

```
235 Инициализирует — : mPointOrder(pointOrder) , mBucketCounters(bucketCounters) , mBucketOffsets(bucketOffsets)
238 Пустое тело функции.
```

<a id="sym-1873575"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::ComputePointOrderOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 241 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::ComputePointOrderOp::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 241–245

```
242 Цикл — for (size_t n = range.begin(), N = range.end(); n != N; ++n)
243   Обновляет mPointOrder[n] операцией += с mBucketCounters[mBucketOffsets[n]]
```

<a id="sym-1873576"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::CreateOrderedPointIndexArrayOp::CreateOrderedPointIndexArrayOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 256 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::CreateOrderedPointIndexArrayOp::CreateOrderedPointIndexArrayOp(PointIndexType * orderedIndexArray,const PointIndexType * pointOrder,const PointIndexType * indices)
```

AST · строки 256–262

```
258 Инициализирует — : mOrderedIndexArray(orderedIndexArray) , mPointOrder(pointOrder) , mIndices(indices)
261 Пустое тело функции.
```

<a id="sym-1873577"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::CreateOrderedPointIndexArrayOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 264 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::CreateOrderedPointIndexArrayOp::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 264–268

```
265 Цикл — for (size_t n = range.begin(), N = range.end(); n != N; ++n)
266   Записывает в mOrderedIndexArray[mPointOrder[n]] значение mIndices[n]
```

<a id="sym-1873578"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::VoxelOrderOp::VoxelOrderOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 287 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::VoxelOrderOp::VoxelOrderOp(IndexArray & indices,const IndexArray & pages,const VoxelOffsetArray & offsets)
```

AST · строки 287–292

```
288 Инициализирует — : mIndices(indices.get()) , mPages(pages.get()) , mVoxelOffsets(offsets.get())
291 Пустое тело функции.
```

<a id="sym-1873579"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::VoxelOrderOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 294 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::VoxelOrderOp::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 294–342

```
296 Объявляет — PointIndexType pointCount = 0;
297 Цикл — for (size_t n(range.begin()), N(range.end()); n != N; ++n)
298   Записывает в pointCount значение std::max(pointCount, (mPages[n + 1] - mPages[n]))
301 Объявляет — const PointIndexType voxelCount = 1 << (3 * BucketLog2Dim);
304 Объявляет — std::unique_ptr<VoxelOffsetType[]> offsets(new VoxelOffsetType[pointCount]);
305 Объявляет — std::unique_ptr<PointIndexType[]> sortedIndices(new PointIndexType[pointCount]);
306 Объявляет — std::unique_ptr<PointIndexType[]> histogram(new PointIndexType[voxelCount]);
308 Цикл — for (size_t n(range.begin()), N(range.end()); n != N; ++n)
310   Объявляет — PointIndexType * const indices = mIndices + mPages[n];
311   Записывает в pointCount значение mPages[n + 1] - mPages[n]
314   Цикл — for (PointIndexType i = 0; i < pointCount; ++i)
315     Записывает в offsets[i] значение mVoxelOffsets[ indices[i] ]
319   Вызывает memset(&histogram[0], 0, voxelCount * sizeof(PointIndexType))
322   Цикл — for (PointIndexType i = 0; i < pointCount; ++i)
323     Операция — ++histogram[ offsets[i] ]
326   Объявляет — PointIndexType count = 0, startOffset;
327   Цикл — for (int i = 0; i < int(voxelCount); ++i)
328     Если (histogram[i] > 0)
329       Записывает в startOffset значение count
330       Обновляет count операцией += с histogram[i]
331       Записывает в histogram[i] значение startOffset
336   Цикл — for (PointIndexType i = 0; i < pointCount; ++i)
337     Записывает в sortedIndices[ histogram[ offsets[i] ]++ ] значение indices[i]
340   Вызывает memcpy(&indices[0], &sortedIndices[0], sizeof(PointIndexType) * pointCount)
```

<a id="sym-1873580"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::Array::Array

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 358 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::Array::Array(size_t size)
```

AST · строки 358–358

```
358 Инициализирует — : mSize(size), mData(new T[size])
358 Пустое тело функции.
```

<a id="sym-1873581"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::Array::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 360 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::Array::size() const
```

AST · строки 360–360

```
360 Возвращает mSize
```

<a id="sym-1873582"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::Array::data

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 362 · function

```
T * openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::Array::data()
```

Возвращает результат mData.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–362

```
362 Возвращает mData.get()
```

<a id="sym-1873583"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::Array::data

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 363 · function

```
const T * openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::Array::data() const
```

Возвращает результат mData.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–363

```
363 Возвращает mData.get()
```

<a id="sym-1873584"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::Array::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 365 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::Array::clear()
```

AST · строки 365–365

```
365 Записывает в mSize значение 0
365 Вызывает mData.reset()
```

<a id="sym-1873585"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::MoveSegmentDataOp::MoveSegmentDataOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 378 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::MoveSegmentDataOp::MoveSegmentDataOp(std::vector<PointIndexType * > & indexLists,SegmentPtr * segments)
```

AST · строки 378–381

```
379 Инициализирует — : mIndexLists(&indexLists[0]), mSegments(segments)
380 Пустое тело функции.
```

<a id="sym-1873586"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::MoveSegmentDataOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 383 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::MoveSegmentDataOp::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 383–393

```
384 Цикл — for (size_t n(range.begin()), N(range.end()); n != N; ++n)
385   Объявляет — PointIndexType* indices = mIndexLists[n];
386   Объявляет — SegmentPtr& segment = mSegments[n];
388   Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, segment->size()), CopyData(indices, segment->data()))
391   Вызывает segment.reset()
```

<a id="sym-1873587"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::MoveSegmentDataOp::CopyData::CopyData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 399 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::MoveSegmentDataOp::CopyData::CopyData(PointIndexType * lhs,const PointIndexType * rhs)
```

AST · строки 399–399

```
399 Инициализирует — : mLhs(lhs), mRhs(rhs)
399 Пустое тело функции.
```

<a id="sym-1873588"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::MoveSegmentDataOp::CopyData::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 401 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::MoveSegmentDataOp::CopyData::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 401–405

```
402 Цикл — for (size_t n = range.begin(), N = range.end(); n != N; ++n)
403   Записывает в mLhs[n] значение mRhs[n]
```

<a id="sym-1873589"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::MergeBinsOp::MergeBinsOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 428 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::MergeBinsOp::MergeBinsOp(IndexPairListMapPtr * bins,SegmentPtr * indexSegments,SegmentPtr * offsetSegments,Coord * coords,size_t numSegments)
```

AST · строки 428–439

```
433 Инициализирует — : mBins(bins) , mIndexSegments(indexSegments) , mOffsetSegments(offsetSegments) , mCoords(coords) , mNumSegments(numSegments)
438 Пустое тело функции.
```

<a id="sym-1873590"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::MergeBinsOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 441 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::MergeBinsOp::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 441–485

```
443 Объявляет — std::vector<IndexPairListPtr*> data;
444 Объявляет — std::vector<PointIndexType> arrayOffsets;
446 Цикл — for (size_t n = range.begin(), N = range.end(); n != N; ++n)
448   Объявляет — const Coord& ijk = mCoords[n];
449   Объявляет — size_t numIndices = 0;
451   Вызывает data.clear()
453   Цикл — for (size_t i = 0, I = mNumSegments; i < I; ++i)
455     Объявляет — IndexPairListMap& idxMap = *mBins[i];
456     Объявляет — typename IndexPairListMap::iterator iter = idxMap.find(ijk);
458     Если (iter != idxMap.end() && iter->second)
459       Объявляет — IndexPairListPtr& idxListPtr = iter->second;
461       Вызывает data.push_back(&idxListPtr)
462       Обновляет numIndices операцией += с idxListPtr->size()
466   Если (data.empty() || numIndices == 0)
466     Переходит к следующей итерации — continue;
468   Объявляет — SegmentPtr& indexSegment = mIndexSegments[n];
469   Объявляет — SegmentPtr& offsetSegment = mOffsetSegments[n];
471   Вызывает indexSegment.reset(new Segment(numIndices))
472   Вызывает offsetSegment.reset(new Segment(numIndices))
474   Вызывает arrayOffsets.clear()
475   Вызывает arrayOffsets.reserve(data.size())
477   Цикл — for (size_t i = 0, count = 0, I = data.size(); i < I; ++i)
478     Вызывает arrayOffsets.push_back(PointIndexType(count))
479     Обновляет count операцией += с (*data[i])->size()
482   Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, data.size()), CopyData(&data[0], &arrayOffsets[0], indexSegment->data(), offsetSegment->data()))
```

<a id="sym-1873591"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::MergeBinsOp::CopyData::CopyData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 491 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::MergeBinsOp::CopyData::CopyData(IndexPairListPtr ** indexLists,const PointIndexType * arrayOffsets,PointIndexType * indices,PointIndexType * offsets)
```

AST · строки 491–500

```
495 Инициализирует — : mIndexLists(indexLists) , mArrayOffsets(arrayOffsets) , mIndices(indices) , mOffsets(offsets)
499 Пустое тело функции.
```

<a id="sym-1873592"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::MergeBinsOp::CopyData::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 502 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::MergeBinsOp::CopyData::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 502–522

```
504 Операция — using CIter = typename IndexPairList::const_iterator;
506 Цикл — for (size_t n = range.begin(), N = range.end(); n != N; ++n)
508   Объявляет — const PointIndexType arrayOffset = mArrayOffsets[n];
509   Объявляет — PointIndexType* indexPtr = &mIndices[arrayOffset];
510   Объявляет — PointIndexType* offsetPtr = &mOffsets[arrayOffset];
512   Объявляет — IndexPairListPtr& list = *mIndexLists[n];
514   Цикл — for (CIter it = list->begin(), end = list->end(); it != end; ++it)
515     Объявляет — const IndexPair& data = *it;
516     Записывает в *indexPtr++ значение data.first
517     Записывает в *offsetPtr++ значение data.second
520   Вызывает list.reset()
```

<a id="sym-1873593"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::BinPointIndicesOp::BinPointIndicesOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 548 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::BinPointIndicesOp::BinPointIndicesOp(IndexPairListMapPtr * data,const PointArray & points,VoxelOffsetType * voxelOffsets,const math::Transform & m,Index binLog2Dim,Index bucketLog2Dim,size_t numSegments,bool cellCenteredTransform)
```

AST · строки 548–565

```
556 Инициализирует — : mData(data) , mPoints(&points) , mVoxelOffsets(voxelOffsets) , mXForm(m) , mBinLog2Dim(binLog2Dim) , mBucketLog2Dim(bucketLog2Dim) , mNumSegments(numSegments) , mCellCenteredTransform(cellCenteredTransform)
564 Пустое тело функции.
```

<a id="sym-1873594"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::BinPointIndicesOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 567 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::BinPointIndicesOp::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 567–645

```
569 Объявляет — const Index log2dim = mBucketLog2Dim;
570 Объявляет — const Index log2dim2 = 2 * log2dim;
571 Объявляет — const Index bucketMask = (1u << log2dim) - 1u;
573 Объявляет — const Index binLog2dim = mBinLog2Dim;
574 Объявляет — const Index binLog2dim2 = 2 * binLog2dim;
576 Объявляет — const Index binMask = (1u << (log2dim + binLog2dim)) - 1u;
577 Объявляет — const Index invBinMask = ~binMask;
579 Объявляет — IndexPairList * idxList = nullptr;
580 Объявляет — Coord ijk(0, 0, 0), loc(0, 0, 0), binCoord(0, 0, 0), lastBinCoord(1, 2, 3);
581 Объявляет — PosType pos;
583 Объявляет — PointIndexType bucketOffset = 0;
584 Объявляет — VoxelOffsetType voxelOffset = 0;
586 Объявляет — const bool cellCentered = mCellCenteredTransform;
588 Объявляет — const size_t numPoints = mPoints->size();
589 Объявляет — const size_t segmentSize = numPoints / mNumSegments;
591 Цикл — for (size_t n = range.begin(), N = range.end(); n != N; ++n)
593   Объявляет — IndexPairListMapPtr& dataPtr = mData[n];
594   Если (!dataPtr)
594     Вызывает dataPtr.reset(new IndexPairListMap())
595   Объявляет — IndexPairListMap& idxMap = *dataPtr;
597   Объявляет — const bool isLastSegment = (n + 1) >= mNumSegments;
599   Объявляет — const size_t start = n * segmentSize;
600   Объявляет — const size_t end = isLastSegment ? numPoints : (start + segmentSize);
602   Цикл — for (size_t i = start; i != end; ++i)
604     Вызывает mPoints->getPos(i, pos)
606     Если (std::isfinite(pos[0]) && std::isfinite(pos[1]) && std::isfinite(pos[2]))
607       Записывает в ijk значение cellCentered ? mXForm.worldToIndexCellCentered(pos) : mXForm.worldToIndexNodeCentered(pos)
610       Если (mVoxelOffsets)
611         Записывает в loc[0] значение ijk[0] & bucketMask
612         Записывает в loc[1] значение ijk[1] & bucketMask
613         Записывает в loc[2] значение ijk[2] & bucketMask
614         Записывает в voxelOffset значение VoxelOffsetType( (loc[0] << log2dim2) + (loc[1] << log2dim) + loc[2])
618       Записывает в binCoord[0] значение ijk[0] & invBinMask
619       Записывает в binCoord[1] значение ijk[1] & invBinMask
620       Записывает в binCoord[2] значение ijk[2] & invBinMask
622       Обновляет ijk[0] операцией &= с binMask
623       Обновляет ijk[1] операцией &= с binMask
624       Обновляет ijk[2] операцией &= с binMask
626       Обновляет ijk[0] операцией >>= с log2dim
627       Обновляет ijk[1] операцией >>= с log2dim
628       Обновляет ijk[2] операцией >>= с log2dim
630       Записывает в bucketOffset значение PointIndexType( (ijk[0] << binLog2dim2) + (ijk[1] << binLog2dim) + ijk[2])
633       Если (lastBinCoord != binCoord)
634         Записывает в lastBinCoord значение binCoord
635         Объявляет — IndexPairListPtr& idxListPtr = idxMap[lastBinCoord];
636         Если (!idxListPtr)
636           Вызывает idxListPtr.reset(new IndexPairList())
637         Записывает в idxList значение idxListPtr.get()
640       Вызывает idxList->push_back(IndexPair(PointIndexType(i), bucketOffset))
641       Если (mVoxelOffsets)
641         Записывает в mVoxelOffsets[i] значение voxelOffset
```

<a id="sym-1873595"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::OrderSegmentsOp::OrderSegmentsOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 664 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::OrderSegmentsOp::OrderSegmentsOp(SegmentPtr * indexSegments,SegmentPtr * offsetSegments,IndexArray * pageOffsetArrays,IndexArray * pageIndexArrays,Index binVolume)
```

AST · строки 664–672

```
666 Инициализирует — : mIndexSegments(indexSegments) , mOffsetSegments(offsetSegments) , mPageOffsetArrays(pageOffsetArrays) , mPageIndexArrays(pageIndexArrays) , mBinVolume(binVolume)
671 Пустое тело функции.
```

<a id="sym-1873596"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::OrderSegmentsOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 674 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::OrderSegmentsOp::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 674–737

```
676 Объявляет — const size_t bucketCountersSize = size_t(mBinVolume);
677 Объявляет — IndexArray bucketCounters(new PointIndexType[bucketCountersSize]);
679 Объявляет — size_t maxSegmentSize = 0;
680 Цикл — for (size_t n = range.begin(), N = range.end(); n != N; ++n)
681   Записывает в maxSegmentSize значение std::max(maxSegmentSize, mIndexSegments[n]->size())
684 Объявляет — IndexArray bucketIndices(new PointIndexType[maxSegmentSize]);
686 Цикл — for (size_t n = range.begin(), N = range.end(); n != N; ++n)
688   Вызывает memset(bucketCounters.get(), 0, sizeof(PointIndexType) * bucketCountersSize)
690   Объявляет — const size_t segmentSize = mOffsetSegments[n]->size();
691   Объявляет — PointIndexType* offsets = mOffsetSegments[n]->data();
695   Цикл — for (size_t i = 0; i < segmentSize; ++i)
696     Записывает в bucketIndices[i] значение bucketCounters[offsets[i]]++
699   Объявляет — PointIndexType nonemptyBucketCount = 0;
700   Цикл — for (size_t i = 0; i < bucketCountersSize; ++i)
701     Обновляет nonemptyBucketCount операцией += с static_cast<PointIndexType>(bucketCounters[i] != 0)
705   Объявляет — IndexArray& pageOffsets = mPageOffsetArrays[n];
706   Вызывает pageOffsets.reset(new PointIndexType[nonemptyBucketCount + 1])
707   Записывает в pageOffsets[0] значение nonemptyBucketCount + 1
709   Объявляет — IndexArray& pageIndices = mPageIndexArrays[n];
710   Вызывает pageIndices.reset(new PointIndexType[nonemptyBucketCount])
713   Объявляет — PointIndexType count = 0, idx = 0;
714   Цикл — for (size_t i = 0; i < bucketCountersSize; ++i)
715     Если (bucketCounters[i] != 0)
716       Записывает в pageIndices[idx] значение static_cast<PointIndexType>(i)
717       Записывает в pageOffsets[idx+1] значение bucketCounters[i]
718       Записывает в bucketCounters[i] значение count
719       Обновляет count операцией += с pageOffsets[idx+1]
720       Операция — ++idx
724   Объявляет — PointIndexType* indices = mIndexSegments[n]->data();
725   Объявляет — const tbb::blocked_range<size_t> segmentRange(0, segmentSize);
729   Вызывает tbb::parallel_for(segmentRange, ComputePointOrderOp<PointIndexType>( bucketIndices.get(), bucketCounters.get(), offsets))
732   Вызывает tbb::parallel_for(segmentRange, CreateOrderedPointIndexArrayOp<PointIndexType>( offsets, bucketIndices.get(), indices))
735   Вызывает mIndexSegments[n]->clear()
```

<a id="sym-1873597"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::binAndSegment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 752 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::binAndSegment(const PointArray & points,const math::Transform & xform,std::unique_ptr<typename Array<PointIndexType>::Ptr[]> & indexSegments,std::unique_ptr<typename Array<PointIndexType>::Ptr[]> & offsetSegments,std::vector<Coord> & coords,const Index binLog2Dim,const Index bucketLog2Dim,VoxelOffsetType * voxelOffsets=nullptr,bool cellCenteredTransform=true)
```

AST · строки 752–804

```
763 Операция — using IndexPair = std::pair<PointIndexType, PointIndexType>;
764 Операция — using IndexPairList = std::deque<IndexPair>;
765 Операция — using IndexPairListPtr = std::shared_ptr<IndexPairList>;
766 Операция — using IndexPairListMap = std::map<Coord, IndexPairListPtr>;
767 Операция — using IndexPairListMapPtr = std::shared_ptr<IndexPairListMap>;
769 Объявляет — size_t numTasks = 1, numThreads = size_t(tbb::this_task_arena::max_concurrency());
770 Если (points.size() > (numThreads * 2))
770   Записывает в numTasks значение numThreads * 2
771 Иначе
771   Если (points.size() > numThreads)
771     Записывает в numTasks значение numThreads
773 Объявляет — std::unique_ptr<IndexPairListMapPtr[]> bins(new IndexPairListMapPtr[numTasks]);
775 Операция — using BinOp = BinPointIndicesOp<PointArray, PointIndexType, VoxelOffsetType>;
777 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, numTasks), BinOp(bins.get(), points, voxelOffsets, xform, binLog2Dim, bucketLog2Dim, numTasks, cellCenteredTransform))
781 Объявляет — std::set<Coord> uniqueCoords;
783 Цикл — for (size_t i = 0; i < numTasks; ++i)
784   Объявляет — IndexPairListMap& idxMap = *bins[i];
785   Цикл — for (typename IndexPairListMap::iterator it = idxMap.begin(); it != idxMap.end(); ++it)
786     Вызывает uniqueCoords.insert(it->first)
790 Вызывает coords.assign(uniqueCoords.begin(), uniqueCoords.end())
791 Вызывает uniqueCoords.clear()
793 Объявляет — size_t segmentCount = coords.size();
795 Операция — using SegmentPtr = typename Array<PointIndexType>::Ptr;
797 Вызывает indexSegments.reset(new SegmentPtr[segmentCount])
798 Вызывает offsetSegments.reset(new SegmentPtr[segmentCount])
800 Операция — using MergeOp = MergeBinsOp<PointIndexType>;
802 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, segmentCount), MergeOp(bins.get(), indexSegments.get(), offsetSegments.get(), &coords[0], numTasks))
```

<a id="sym-1873598"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::partition

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 808 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::partition(const PointArray & points,const math::Transform & xform,const Index bucketLog2Dim,std::unique_ptr<PointIndexType[]> & pointIndices,std::unique_ptr<PointIndexType[]> & pageOffsets,std::unique_ptr<Coord[]> & pageCoordinates,PointIndexType & pageCount,std::unique_ptr<VoxelOffsetType[]> & voxelOffsets,bool recordVoxelOffsets,bool cellCenteredTransform)
```

AST · строки 808–934

```
820 Операция — using SegmentPtr = typename Array<PointIndexType>::Ptr;
822 Если (recordVoxelOffsets)
822   Вызывает voxelOffsets.reset(new VoxelOffsetType[points.size()])
823 Иначе
823   Вызывает voxelOffsets.reset()
825 Объявляет — const Index binLog2Dim = 5u;
831 Объявляет — std::vector<Coord> segmentCoords;
833 Объявляет — std::unique_ptr<SegmentPtr[]> indexSegments;
834 Объявляет — std::unique_ptr<SegmentPtr[]> offsetSegments;
836 Вызывает binAndSegment<PointIndexType, VoxelOffsetType, PointArray>(points, xform, indexSegments, offsetSegments, segmentCoords, binLog2Dim, bucketLog2Dim, voxelOffsets.get(), cellCenteredTransform)
840 Объявляет — size_t numSegments = segmentCoords.size();
842 Объявляет — const tbb::blocked_range<size_t> segmentRange(0, numSegments);
844 Операция — using IndexArray = std::unique_ptr<PointIndexType[]>;
845 Объявляет — std::unique_ptr<IndexArray[]> pageOffsetArrays(new IndexArray[numSegments]);
846 Объявляет — std::unique_ptr<IndexArray[]> pageIndexArrays(new IndexArray[numSegments]);
848 Объявляет — const Index binVolume = 1u << (3u * binLog2Dim);
850 Вызывает tbb::parallel_for(segmentRange, OrderSegmentsOp<PointIndexType> (indexSegments.get(), offsetSegments.get(), pageOffsetArrays.get(), pageIndexArrays.get(), binVolume))
854 Вызывает indexSegments.reset()
856 Объявляет — std::vector<Index> segmentOffsets;
857 Вызывает segmentOffsets.reserve(numSegments)
859 Записывает в pageCount значение 0
860 Цикл — for (size_t n = 0; n < numSegments; ++n)
861   Вызывает segmentOffsets.push_back(pageCount)
862   Обновляет pageCount операцией += с pageOffsetArrays[n][0] - 1
865 Вызывает pageOffsets.reset(new PointIndexType[pageCount + 1])
867 Объявляет — PointIndexType count = 0;
868 Цикл — for (size_t n = 0, idx = 0; n < numSegments; ++n)
870   Объявляет — PointIndexType* offsets = pageOffsetArrays[n].get();
871   Объявляет — size_t size = size_t(offsets[0]);
873   Цикл — for (size_t i = 1; i < size; ++i)
874     Записывает в pageOffsets[idx++] значение count
875     Обновляет count операцией += с offsets[i]
879 Записывает в pageOffsets[pageCount] значение count
881 Вызывает pointIndices.reset(new PointIndexType[points.size()])
883 Объявляет — std::vector<PointIndexType*> indexArray;
884 Вызывает indexArray.reserve(numSegments)
886 Объявляет — PointIndexType* index = pointIndices.get();
887 Цикл — for (size_t n = 0; n < numSegments; ++n)
888   Вызывает indexArray.push_back(index)
889   Обновляет index операцией += с offsetSegments[n]->size()
894 Вызывает pageCoordinates.reset(new Coord[pageCount])
896 Вызывает tbb::parallel_for(segmentRange, [&](tbb::blocked_range<size_t>& range) { for (size_t n = range.begin(); n < range.end(); n++) { Index segmentOffset = segmentOffsets[n]; PointIndexType* indices = pageIndexArrays[n].get(); const Coord& segmentCoord = segmentCoords[n]; // segment size stored in the first value of the offset array const size_t segmentSize = pageOffsetArrays[n][0] - 1; tbb::blocked_range<size_t> copyRange(0, segmentSize); tbb::parallel_for(copyRange, [&](tbb::blocked_range<size_t>& r) { for (size_t i = r.begin(); i < r.end(); i++) { Index pageIndex = indices[i]; Coord& ijk = pageCoordinates[segmentOffset+i]; ijk[0] = pageIndex >> (2 * binLog2Dim); Index pageIndexModulo = pageIndex - (ijk[0] << (2 * binLog2Dim)); ijk[1] = pageIndexModulo >> binLog2Dim; ijk[2] = pageIndexModulo - (ijk[1] << binLog2Dim); ijk = (ijk << bucketLog2Dim) + segmentCoord; } } ); } } )
932 Вызывает tbb::parallel_for(segmentRange, MoveSegmentDataOp<PointIndexType>(indexArray, offsetSegments.get()))
```

<a id="sym-1873599"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::partition::__anona766aea30202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 898 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::partition::__anona766aea30202(tbb::blocked_range<size_t>& range)
```

Лямбда AST · строки 898–927

```
897 Захват лямбды — [&]
899 Цикл — for (size_t n = range.begin(); n < range.end(); n++)
901   Объявляет — Index segmentOffset = segmentOffsets[n];
902   Объявляет — PointIndexType* indices = pageIndexArrays[n].get();
904   Объявляет — const Coord& segmentCoord = segmentCoords[n];
907   Объявляет — const size_t segmentSize = pageOffsetArrays[n][0] - 1;
908   Объявляет — tbb::blocked_range<size_t> copyRange(0, segmentSize);
909   Вызывает tbb::parallel_for(copyRange, [&](tbb::blocked_range<size_t>& r) { for (size_t i = r.begin(); i < r.end(); i++) { Index pageIndex = indices[i]; Coord& ijk = pageCoordinates[segmentOffset+i]; ijk[0] = pageIndex >> (2 * binLog2Dim); Index pageIndexModulo = pageIndex - (ijk[0] << (2 * binLog2Dim)); ijk[1] = pageIndexModulo >> binLog2Dim; ijk[2] = pageIndexModulo - (ijk[1] << binLog2Dim); ijk = (ijk << bucketLog2Dim) + segmentCoord; } } )
```

<a id="sym-1873600"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::partition::__anona766aea30202::__anona766aea30302

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 911 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::point_partitioner_internal::partition::__anona766aea30202::__anona766aea30302(tbb::blocked_range<size_t>& r)
```

Лямбда AST · строки 911–924

```
910 Захват лямбды — [&]
912 Цикл — for (size_t i = r.begin(); i < r.end(); i++)
914   Объявляет — Index pageIndex = indices[i];
915   Объявляет — Coord& ijk = pageCoordinates[segmentOffset+i];
917   Записывает в ijk[0] значение pageIndex >> (2 * binLog2Dim)
918   Объявляет — Index pageIndexModulo = pageIndex - (ijk[0] << (2 * binLog2Dim));
919   Записывает в ijk[1] значение pageIndexModulo >> binLog2Dim
920   Записывает в ijk[2] значение pageIndexModulo - (ijk[1] << binLog2Dim)
922   Записывает в ijk значение (ijk << bucketLog2Dim) + segmentCoord
```

<a id="sym-1873601"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::PointPartitioner

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 945 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::PointPartitioner()
```

AST · строки 945–953

```
946 Инициализирует — : mPointIndices(nullptr) , mVoxelOffsets(nullptr) , mPageOffsets(nullptr) , mPageCoordinates(nullptr) , mPageCount(0) , mUsingCellCenteredTransform(true)
952 Пустое тело функции.
```

<a id="sym-1873602"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 958 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::clear()
```

AST · строки 958–966

```
960 Записывает в mPageCount значение 0
961 Записывает в mUsingCellCenteredTransform значение true
962 Вызывает mPointIndices.reset()
963 Вызывает mVoxelOffsets.reset()
964 Вызывает mPageOffsets.reset()
965 Вызывает mPageCoordinates.reset()
```

<a id="sym-1873603"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::swap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 971 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::swap(PointPartitioner & rhs)
```

AST · строки 971–985

```
973 Объявляет — const IndexType tmpLhsPageCount = mPageCount;
974 Записывает в mPageCount значение rhs.mPageCount
975 Записывает в rhs.mPageCount значение tmpLhsPageCount
977 Вызывает mPointIndices.swap(rhs.mPointIndices)
978 Вызывает mVoxelOffsets.swap(rhs.mVoxelOffsets)
979 Вызывает mPageOffsets.swap(rhs.mPageOffsets)
980 Вызывает mPageCoordinates.swap(rhs.mPageCoordinates)
982 Объявляет — bool lhsCellCenteredTransform = mUsingCellCenteredTransform;
983 Записывает в mUsingCellCenteredTransform значение rhs.mUsingCellCenteredTransform
984 Записывает в rhs.mUsingCellCenteredTransform значение lhsCellCenteredTransform
```

<a id="sym-1873604"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::indices

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 990 · function

```
PointPartitioner<PointIndexType,BucketLog2Dim>::IndexIterator openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::indices(size_t n) const
```

AST · строки 990–996

```
992 Вызывает OPENVDB_ASSERT(bool(mPointIndices) && bool(mPageCount))
993 Возвращает IndexIterator( mPointIndices.get() + mPageOffsets[n], mPointIndices.get() + mPageOffsets[n + 1])
```

<a id="sym-1873605"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::construct

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 1002 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::construct(const PointArray & points,const math::Transform & xform,bool voxelOrder,bool recordVoxelOffsets,bool cellCenteredTransform)
```

AST · строки 1002–1025

```
1009 Записывает в mUsingCellCenteredTransform значение cellCenteredTransform
1011 Вызывает point_partitioner_internal::partition(points, xform, BucketLog2Dim, mPointIndices, mPageOffsets, mPageCoordinates, mPageCount, mVoxelOffsets, (voxelOrder || recordVoxelOffsets), cellCenteredTransform)
1015 Объявляет — const tbb::blocked_range<size_t> pageRange(0, mPageCount);
1017 Если (mVoxelOffsets && voxelOrder)
1018   Вызывает tbb::parallel_for(pageRange, point_partitioner_internal::VoxelOrderOp< IndexType, BucketLog2Dim>(mPointIndices, mPageOffsets, mVoxelOffsets))
1022 Если (mVoxelOffsets && !recordVoxelOffsets)
1023   Вызывает mVoxelOffsets.reset()
```

<a id="sym-1873606"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointPartitioner.h, строка 1031 · function

```
PointPartitioner<PointIndexType,BucketLog2Dim>::Ptr openvdb::OPENVDB_VERSION_NAME::tools::PointPartitioner::create(const PointArray & points,const math::Transform & xform,bool voxelOrder,bool recordVoxelOffsets,bool cellCenteredTransform)
```

AST · строки 1031–1041

```
1038 Объявляет — Ptr ret(new PointPartitioner());
1039 Вызывает ret->construct(points, xform, voxelOrder, recordVoxelOffsets, cellCenteredTransform)
1040 Возвращает ret
```

<a id="sym-1873607"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::UniformPointScatter::UniformPointScatter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointScatter.h, строка 94 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::UniformPointScatter::UniformPointScatter(PointAccessorType & points,Index64 pointCount,RandomGenerator & randGen,double spread=1.0,InterruptType * interrupt=nullptr)
```

AST · строки 94–103

```
99 Инициализирует — : BaseT(points, randGen, spread, interrupt) , mTargetPointCount(pointCount) , mPointsPerVolume(0.0f)
102 Пустое тело функции.
```

<a id="sym-1873608"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::UniformPointScatter::UniformPointScatter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointScatter.h, строка 104 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::UniformPointScatter::UniformPointScatter(PointAccessorType & points,float pointsPerVolume,RandomGenerator & randGen,double spread=1.0,InterruptType * interrupt=nullptr)
```

AST · строки 104–113

```
109 Инициализирует — : BaseT(points, randGen, spread, interrupt) , mTargetPointCount(0) , mPointsPerVolume(pointsPerVolume)
112 Пустое тело функции.
```

<a id="sym-1873609"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::UniformPointScatter::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointScatter.h, строка 117 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::UniformPointScatter::operator ()(const GridT & grid)
```

AST · строки 117–160

```
119 Записывает в mVoxelCount значение grid.activeVoxelCount()
120 Если (mVoxelCount == 0)
120   Возвращает false
122 Объявляет — const auto voxelVolume = grid.transform().voxelVolume();
123 Если (mPointsPerVolume > 0)
124   Вызывает BaseT::start("Uniform scattering with fixed point density")
125   Записывает в mTargetPointCount значение Index64(mPointsPerVolume * voxelVolume * double(mVoxelCount))
126 Иначе
126   Если (mTargetPointCount > 0)
127     Вызывает BaseT::start("Uniform scattering with fixed point count")
128     Записывает в mPointsPerVolume значение float(mTargetPointCount) / float(voxelVolume * double(mVoxelCount))
129   Иначе
130     Возвращает false
133 Объявляет — std::unique_ptr<Index64[]> idList{new Index64[mTargetPointCount]};
134 Объявляет — math::RandInt<Index64, RandomGenerator> rand(BaseT::mRand01.engine(), 0, mVoxelCount-1);
135 Цикл — for (Index64 i=0; i<mTargetPointCount; ++i)
135   Записывает в idList[i] значение rand()
136 Вызывает tbb::parallel_sort(idList.get(), idList.get() + mTargetPointCount)
138 Объявляет — CoordBBox bbox;
139 Объявляет — const Vec3R offset(0.5, 0.5, 0.5);
140 Объявляет — typename GridT::ValueOnCIter valueIter = grid.cbeginValueOn();
142 Цикл — for (Index64 i=0, n=valueIter.getVoxelCount() ; i != mTargetPointCount; ++i)
143   Если (BaseT::interrupt())
143     Возвращает false
144   Объявляет — const Index64 voxelId = idList[i];
145   Цикл с условием — while ( n <= voxelId )
146     Операция — ++valueIter
147     Обновляет n операцией += с valueIter.getVoxelCount()
149   Если (valueIter.isVoxelValue())
150     Вызывает BaseT::addPoint(grid, valueIter.getCoord() - offset)
151   Иначе
152     Вызывает valueIter.getBoundingBox(bbox)
153     Вызывает BaseT::addPoint(grid, bbox.min() - offset, bbox.extents())
158 Вызывает BaseT::end()
159 Возвращает true
```

<a id="sym-1873610"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::UniformPointScatter::print

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointScatter.h, строка 164 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::UniformPointScatter::print(const std::string & name,std::ostream & os=std::cout) const
```

AST · строки 164–169

```
166 Операция — os << "Uniformly scattered " << mPointCount << " points into " << mVoxelCount << " active voxels in \"" << name << "\" corresponding to " << mPointsPerVolume << " points per volume." << std::endl
```

<a id="sym-1873611"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::UniformPointScatter::getPointsPerVolume

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointScatter.h, строка 171 · function

```
float openvdb::OPENVDB_VERSION_NAME::tools::UniformPointScatter::getPointsPerVolume() const
```

AST · строки 171–171

```
171 Возвращает mPointsPerVolume
```

<a id="sym-1873612"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::UniformPointScatter::getTargetPointCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointScatter.h, строка 172 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::UniformPointScatter::getTargetPointCount() const
```

AST · строки 172–172

```
172 Возвращает mTargetPointCount
```

<a id="sym-1873613"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DenseUniformPointScatter::DenseUniformPointScatter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointScatter.h, строка 195 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::DenseUniformPointScatter::DenseUniformPointScatter(PointAccessorType & points,float pointsPerVoxel,RandomGenerator & randGen,double spread=1.0,InterruptType * interrupt=nullptr)
```

AST · строки 195–203

```
200 Инициализирует — : BaseT(points, randGen, spread, interrupt) , mPointsPerVoxel(pointsPerVoxel)
202 Пустое тело функции.
```

<a id="sym-1873614"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DenseUniformPointScatter::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointScatter.h, строка 207 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::DenseUniformPointScatter::operator ()(const GridT & grid)
```

AST · строки 207–240

```
209 Операция — using ValueIter = typename GridT::ValueOnCIter;
210 Если (mPointsPerVoxel < 1.0e-6)
210   Возвращает false
211 Записывает в mVoxelCount значение grid.activeVoxelCount()
212 Если (mVoxelCount == 0)
212   Возвращает false
213 Вызывает BaseT::start("Dense uniform scattering with fixed point count")
214 Объявляет — CoordBBox bbox;
215 Объявляет — const Vec3R offset(0.5, 0.5, 0.5);
217 Объявляет — const int ppv = math::Floor(mPointsPerVoxel);
218 Объявляет — const double delta = mPointsPerVoxel - float(ppv);
219 Объявляет — const bool fractional = !math::isApproxZero(delta, 1.0e-6);
221 Цикл — for (ValueIter iter = grid.cbeginValueOn(); iter; ++iter)
222   Если (BaseT::interrupt())
222     Возвращает false
223   Если (iter.isVoxelValue())
224     Объявляет — const Vec3R dmin = iter.getCoord() - offset;
225     Цикл — for (int n = 0; n != ppv; ++n)
225       Вызывает BaseT::addPoint(grid, dmin)
226     Если (fractional && BaseT::getRand01() < delta)
226       Вызывает BaseT::addPoint(grid, dmin)
227   Иначе
228     Вызывает iter.getBoundingBox(bbox)
229     Объявляет — const Coord size(bbox.extents());
230     Объявляет — const Vec3R dmin = bbox.min() - offset;
231     Объявляет — const double d = mPointsPerVoxel * float(iter.getVoxelCount());
232     Объявляет — const int m = math::Floor(d);
233     Цикл — for (int n = 0; n != m; ++n)
233       Вызывает BaseT::addPoint(grid, dmin, size)
234     Если (BaseT::getRand01() < d - m)
234       Вызывает BaseT::addPoint(grid, dmin, size)
238 Вызывает BaseT::end()
239 Возвращает true
```

<a id="sym-1873615"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DenseUniformPointScatter::print

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointScatter.h, строка 244 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::DenseUniformPointScatter::print(const std::string & name,std::ostream & os=std::cout) const
```

AST · строки 244–249

```
246 Операция — os << "Dense uniformly scattered " << mPointCount << " points into " << mVoxelCount << " active voxels in \"" << name << "\" corresponding to " << mPointsPerVoxel << " points per voxel." << std::endl
```

<a id="sym-1873616"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DenseUniformPointScatter::getPointsPerVoxel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointScatter.h, строка 251 · function

```
float openvdb::OPENVDB_VERSION_NAME::tools::DenseUniformPointScatter::getPointsPerVoxel() const
```

AST · строки 251–251

```
251 Возвращает mPointsPerVoxel
```

<a id="sym-1873617"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::NonUniformPointScatter::NonUniformPointScatter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointScatter.h, строка 277 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::NonUniformPointScatter::NonUniformPointScatter(PointAccessorType & points,float pointsPerVolume,RandomGenerator & randGen,double spread=1.0,InterruptType * interrupt=nullptr)
```

AST · строки 277–286

```
282 Инициализирует — : BaseT(points, randGen, spread, interrupt) , mPointsPerVolume(pointsPerVolume)
285 Пустое тело функции.
```

<a id="sym-1873618"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::NonUniformPointScatter::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointScatter.h, строка 290 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::NonUniformPointScatter::operator ()(const GridT & grid)
```

AST · строки 290–319

```
292 Если (mPointsPerVolume <= 0.0f)
292   Возвращает false
293 Записывает в mVoxelCount значение grid.activeVoxelCount()
294 Если (mVoxelCount == 0)
294   Возвращает false
295 Вызывает BaseT::start("Non-uniform scattering with local point density")
296 Объявляет — const Vec3d dim = grid.voxelSize();
297 Объявляет — const double volumePerVoxel = dim[0]*dim[1]*dim[2], pointsPerVoxel = mPointsPerVolume * volumePerVoxel;
299 Объявляет — CoordBBox bbox;
300 Объявляет — const Vec3R offset(0.5, 0.5, 0.5);
301 Цикл — for (typename GridT::ValueOnCIter iter = grid.cbeginValueOn(); iter; ++iter)
302   Если (BaseT::interrupt())
302     Возвращает false
303   Объявляет — const double d = double(*iter) * pointsPerVoxel * double(iter.getVoxelCount());
304   Объявляет — const int n = int(d);
305   Если (iter.isVoxelValue())
306     Объявляет — const Vec3R dmin =iter.getCoord() - offset;
307     Цикл — for (int i = 0; i < n; ++i)
307       Вызывает BaseT::addPoint(grid, dmin)
308     Если (BaseT::getRand01() < (d - n))
308       Вызывает BaseT::addPoint(grid, dmin)
309   Иначе
310     Вызывает iter.getBoundingBox(bbox)
311     Объявляет — const Coord size(bbox.extents());
312     Объявляет — const Vec3R dmin = bbox.min() - offset;
313     Цикл — for (int i = 0; i < n; ++i)
313       Вызывает BaseT::addPoint(grid, dmin, size)
314     Если (BaseT::getRand01() < (d - n))
314       Вызывает BaseT::addPoint(grid, dmin, size)
317 Вызывает BaseT::end()
318 Возвращает true
```

<a id="sym-1873619"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::NonUniformPointScatter::print

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointScatter.h, строка 323 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::NonUniformPointScatter::print(const std::string & name,std::ostream & os=std::cout) const
```

AST · строки 323–327

```
325 Операция — os << "Non-uniformly scattered " << mPointCount << " points into " << mVoxelCount << " active voxels in \"" << name << "\"." << std::endl
```

<a id="sym-1873620"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::NonUniformPointScatter::getPointPerVolume

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointScatter.h, строка 329 · function

```
float openvdb::OPENVDB_VERSION_NAME::tools::NonUniformPointScatter::getPointPerVolume() const
```

AST · строки 329–329

```
329 Возвращает mPointsPerVolume
```

<a id="sym-1873621"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BasePointScatter::getPointCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointScatter.h, строка 346 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::BasePointScatter::getPointCount() const
```

AST · строки 346–346

```
346 Возвращает mPointCount
```

<a id="sym-1873622"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BasePointScatter::getVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointScatter.h, строка 347 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::BasePointScatter::getVoxelCount() const
```

AST · строки 347–347

```
347 Возвращает mVoxelCount
```

<a id="sym-1873623"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BasePointScatter::BasePointScatter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointScatter.h, строка 360 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::BasePointScatter::BasePointScatter(PointAccessorType & points,RandomGenerator & randGen,double spread,InterruptType * interrupt=nullptr)
```

AST · строки 360–372

```
364 Инициализирует — : mPoints(points) , mInterrupter(interrupt) , mPointCount(0) , mVoxelCount(0) , mInterruptCount(0) , mSpread(math::Clamp01(spread)) , mRand01(randGen)
371 Пустое тело функции.
```

<a id="sym-1873624"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BasePointScatter::start

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointScatter.h, строка 374 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::BasePointScatter::start(const char * name)
```

AST · строки 374–377

```
376 Если (mInterrupter)
376   Вызывает mInterrupter->start(name)
```

<a id="sym-1873625"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BasePointScatter::end

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointScatter.h, строка 379 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::BasePointScatter::end()
```

AST · строки 379–382

```
381 Если (mInterrupter)
381   Вызывает mInterrupter->end()
```

<a id="sym-1873626"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BasePointScatter::interrupt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointScatter.h, строка 384 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::BasePointScatter::interrupt()
```

AST · строки 384–388

```
387 Возвращает !(mInterruptCount++ & ((1<<5)-1)) && util::wasInterrupted(mInterrupter)
```

<a id="sym-1873627"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BasePointScatter::getRand01

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointScatter.h, строка 391 · function

```
double openvdb::OPENVDB_VERSION_NAME::tools::BasePointScatter::getRand01()
```

Возвращает результат mRand01 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–391

```
391 Возвращает mRand01()
```

<a id="sym-1873628"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BasePointScatter::getRand

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointScatter.h, строка 394 · function

```
double openvdb::OPENVDB_VERSION_NAME::tools::BasePointScatter::getRand()
```

AST · строки 394–394

```
394 Возвращает 0.5 + mSpread * (mRand01() - 0.5)
```

<a id="sym-1873629"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BasePointScatter::addPoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointScatter.h, строка 397 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::BasePointScatter::addPoint(const GridT & grid,const Vec3R & dmin)
```

AST · строки 397–404

```
399 Объявляет — const Vec3R pos(dmin[0] + this->getRand(), dmin[1] + this->getRand(), dmin[2] + this->getRand());
402 Вызывает mPoints.add(grid.indexToWorld(pos))
403 Операция — ++mPointCount
```

<a id="sym-1873630"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BasePointScatter::addPoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointScatter.h, строка 407 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::BasePointScatter::addPoint(const GridT & grid,const Vec3R & dmin,const Coord & size)
```

AST · строки 407–414

```
409 Объявляет — const Vec3R pos(dmin[0] + size[0]*this->getRand(), dmin[1] + size[1]*this->getRand(), dmin[2] + size[2]*this->getRand());
412 Вызывает mPoints.add(grid.indexToWorld(pos))
413 Операция — ++mPointCount
```

<a id="sym-1873631"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::maskPoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointsToMask.h, строка 79 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::maskPoints(const PointListT & points,GridT & grid)
```

AST · строки 79–83

```
81 Объявляет — PointsToMask<GridT, util::NullInterrupter> tmp(grid, nullptr);
82 Вызывает tmp.addPoints(points)
```

<a id="sym-1873632"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createPointMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointsToMask.h, строка 94 · function

```
MaskGrid::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createPointMask(const PointListT & points,const math::Transform & xform)
```

AST · строки 94–100

```
96 Объявляет — MaskGrid::Ptr grid = createGrid<MaskGrid>( false );
97 Вызывает grid->setTransform( xform.copy() )
98 Вызывает maskPoints( points, *grid )
99 Возвращает grid
```

<a id="sym-1873633"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointsToMask::PointsToMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointsToMask.h, строка 115 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::PointsToMask::PointsToMask(GridT & grid,InterrupterT * interrupter=nullptr)
```

AST · строки 115–119

```
116 Инициализирует — : mGrid(&grid) , mInterrupter(interrupter)
118 Пустое тело функции.
```

<a id="sym-1873634"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointsToMask::addPoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointsToMask.h, строка 127 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointsToMask::addPoints(const PointListT & points,size_t grainSize=1024)
```

AST · строки 127–147

```
129 Если (mInterrupter)
129   Вызывает mInterrupter->start("PointsToMask: adding points")
130 Если (grainSize > 0)
131   Объявляет — typename GridT::Ptr examplar = mGrid->copyWithNewTree();
132   Объявляет — PoolType pool( *examplar );
133   Объявляет — AddPoints<PointListT, VecT> tmp(points, pool, grainSize, *this );
134   Если ( this->interrupt() )
134     Завершает вызов без значения
135   Объявляет — ReducePool reducePool(pool, mGrid, size_t(0));
136 Иначе
137   Объявляет — const math::Transform& xform = mGrid->transform();
138   Объявляет — typename GridT::Accessor acc = mGrid->getAccessor();
139   Объявляет — VecT wPos;
140   Цикл — for (size_t i = 0, n = points.size(); i < n; ++i)
141     Если ( this->interrupt() )
141       Выходит из ближайшего цикла или switch — break;
142     Вызывает points.getPos(i, wPos)
143     Вызывает acc.setValueOn( xform.worldToIndexCellCentered( wPos ) )
146 Если (mInterrupter)
146   Вызывает mInterrupter->end()
```

<a id="sym-1873635"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointsToMask::PointsToMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointsToMask.h, строка 151 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::PointsToMask::PointsToMask(const PointsToMask &)
```

Комментарий исходника

```
Disallow copy construction and copy by assignment!
```

<a id="sym-1873636"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointsToMask::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointsToMask.h, строка 152 · prototype

```
PointsToMask & openvdb::OPENVDB_VERSION_NAME::tools::PointsToMask::operator =(const PointsToMask &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1873637"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointsToMask::interrupt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointsToMask.h, строка 154 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::PointsToMask::interrupt() const
```

AST · строки 154–161

```
156 Если (mInterrupter && util::wasInterrupted(mInterrupter))
157   Вызывает thread::cancelGroupExecution()
158   Возвращает true
160 Возвращает false
```

<a id="sym-1873638"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointsToMask::AddPoints::AddPoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointsToMask.h, строка 181 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::PointsToMask::AddPoints::AddPoints(const PointListT & points,PoolType & pool,size_t grainSize,const PointsToMask & parent)
```

AST · строки 181–190

```
185 Инициализирует — : mPoints(&points) , mParent(&parent) , mPool(&pool)
189 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, mPoints->size(), grainSize), *this)
```

<a id="sym-1873639"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointsToMask::AddPoints::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointsToMask.h, строка 191 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointsToMask::AddPoints::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 191–202

```
193 Если (mParent->interrupt())
193   Завершает вызов без значения
194 Объявляет — GridT& grid = mPool->local();
195 Объявляет — const math::Transform& xform = grid.transform();
196 Объявляет — typename GridT::Accessor acc = grid.getAccessor();
197 Объявляет — VecT wPos;
198 Цикл — for (size_t i=range.begin(), n=range.end(); i!=n; ++i)
199   Вызывает mPoints->getPos(i, wPos)
200   Вызывает acc.setValueOn( xform.worldToIndexCellCentered( wPos ) )
```

<a id="sym-1873640"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointsToMask::ReducePool::ReducePool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointsToMask.h, строка 217 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::PointsToMask::ReducePool::ReducePool(PoolType & pool,GridT * grid,size_t grainSize=1)
```

AST · строки 217–231

```
218 Инициализирует — : mOwnsGrid(false) , mGrid(grid)
221 Если (grainSize == 0)
222   Цикл — for (typename PoolType::const_iterator i = pool.begin(); i != pool.end(); ++i)
223     Вызывает mGrid->topologyUnion(*i)
225 Иначе
226   Объявляет — VecT grids( pool.size() );
227   Объявляет — typename PoolType::iterator i = pool.begin();
228   Цикл — for (size_t j=0; j != pool.size(); ++i, ++j)
228     Записывает в grids[j] значение &(*i)
229   Вызывает tbb::parallel_reduce( RangeT( grids.begin(), grids.end(), grainSize ), *this )
```

<a id="sym-1873641"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointsToMask::ReducePool::ReducePool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointsToMask.h, строка 233 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::PointsToMask::ReducePool::ReducePool(const ReducePool &,tbb::split)
```

AST · строки 233–237

```
234 Инициализирует — : mOwnsGrid(true) , mGrid(new GridT())
236 Пустое тело функции.
```

<a id="sym-1873642"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointsToMask::ReducePool::~ReducePool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointsToMask.h, строка 239 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::PointsToMask::ReducePool::~ReducePool()
```

AST · строки 239–239

```
239 Если (mOwnsGrid)
239   Операция — delete mGrid
```

<a id="sym-1873643"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointsToMask::ReducePool::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointsToMask.h, строка 241 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointsToMask::ReducePool::operator ()(const RangeT & r)
```

AST · строки 241–244

```
243 Цикл — for (IterT i=r.begin(); i!=r.end(); ++i)
243   Вызывает mGrid->topologyUnion( *(*i) )
```

<a id="sym-1873644"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PointsToMask::ReducePool::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PointsToMask.h, строка 246 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::PointsToMask::ReducePool::join(ReducePool & other)
```

Передаёт управление mGrid->topologyUnion с аргументами *other.mGrid. Сам вызов записан как отдельная инструкция.

AST · строки 246–246

```
246 Вызывает mGrid->topologyUnion(*other.mGrid)
```

<a id="sym-1873645"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::solve

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 103 · prototype

```
TreeType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::poisson::solve(const TreeType &,math::pcg::State &,bool staggered=false)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873675)

<a id="sym-1873646"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::solve

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 107 · prototype

```
TreeType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::poisson::solve(const TreeType &,math::pcg::State &,Interrupter &,bool staggered=false)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873676)

<a id="sym-1873647"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::solveWithBoundaryConditions

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 144 · prototype

```
TreeType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::poisson::solveWithBoundaryConditions(const TreeType &,const BoundaryOp &,math::pcg::State &,Interrupter &,bool staggered=false)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873677)

<a id="sym-1873648"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::solveWithBoundaryConditionsAndPreconditioner

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 157 · prototype

```
TreeType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::poisson::solveWithBoundaryConditionsAndPreconditioner(const TreeType &,const BoundaryOp &,math::pcg::State &,Interrupter &,bool staggered=false)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873678)

<a id="sym-1873649"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::solveWithBoundaryConditionsAndPreconditioner

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 171 · prototype

```
TreeType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::poisson::solveWithBoundaryConditionsAndPreconditioner(const TreeType &,const DomainTreeType &,const BoundaryOp &,math::pcg::State &,Interrupter &,bool staggered=false)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873679)

<a id="sym-1873650"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::populateIndexTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 188 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::poisson::populateIndexTree(VIndexTreeType &)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873661)

Комментарий исходника

```
@brief Overwrite each active voxel in the given scalar tree
with a sequential index, starting from zero.
```

<a id="sym-1873651"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::createIndexTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 195 · prototype

```
TreeType::ValueConverter::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::poisson::createIndexTree(const TreeType &)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873662)

<a id="sym-1873652"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::createVectorFromTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 206 · prototype

```
math::pcg::Vector<VectorValueType>::Ptr openvdb::OPENVDB_VERSION_NAME::tools::poisson::createVectorFromTree(const SourceTreeType & source,const typename SourceTreeType::template ValueConverter<VIndex>::Type & index)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873665)

<a id="sym-1873653"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::createTreeFromVector

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 220 · prototype

```
VIndexTreeType::ValueConverter::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::poisson::createTreeFromVector(const math::pcg::Vector<VectorValueType> & values,const VIndexTreeType & index,const TreeValueType & background)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873668)

<a id="sym-1873654"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::createISLaplacian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 232 · prototype

```
LaplacianMatrix::Ptr openvdb::OPENVDB_VERSION_NAME::tools::poisson::createISLaplacian(const typename BoolTreeType::template ValueConverter<VIndex>::Type & vectorIndexTree,const BoolTreeType & interiorMask,bool staggered=false)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873673)

<a id="sym-1873655"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::createISLaplacianWithBoundaryConditions

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 259 · prototype

```
LaplacianMatrix::Ptr openvdb::OPENVDB_VERSION_NAME::tools::poisson::createISLaplacianWithBoundaryConditions(const typename BoolTreeType::template ValueConverter<VIndex>::Type & vectorIndexTree,const BoolTreeType & interiorMask,const BoundaryOp & boundaryOp,typename math::pcg::Vector<LaplacianMatrix::ValueType> & source,bool staggered=false)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873674)

<a id="sym-1873656"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::DirichletBoundaryOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 272 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::poisson::DirichletBoundaryOp::operator ()(const Coord &,const Coord &,ValueType &,ValueType & diag) const
```

AST · строки 272–276

```
275 Обновляет diag операцией -= с 1
```

<a id="sym-1873657"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::internal::LeafCountOp::LeafCountOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 294 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::poisson::internal::LeafCountOp::LeafCountOp(VIndex * count_)
```

AST · строки 294–294

```
294 Инициализирует — : count(count_)
294 Пустое тело функции.
```

<a id="sym-1873658"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::internal::LeafCountOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 295 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::poisson::internal::LeafCountOp::operator ()(const LeafType & leaf,size_t leafIdx) const
```

AST · строки 295–297

```
296 Записывает в count[leafIdx] значение static_cast<VIndex>(leaf.onVoxelCount())
```

<a id="sym-1873659"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::internal::LeafIndexOp::LeafIndexOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 307 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::poisson::internal::LeafIndexOp::LeafIndexOp(const VIndex * count_)
```

AST · строки 307–307

```
307 Инициализирует — : count(count_)
307 Пустое тело функции.
```

<a id="sym-1873660"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::internal::LeafIndexOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 308 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::poisson::internal::LeafIndexOp::operator ()(LeafType & leaf,size_t leafIdx) const
```

AST · строки 308–313

```
309 Объявляет — VIndex idx = (leafIdx == 0) ? 0 : count[leafIdx - 1];
310 Цикл — for (typename LeafType::ValueOnIter it = leaf.beginValueOn(); it; ++it)
311   Вызывает it.setValue(idx++)
```

<a id="sym-1873661"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::populateIndexTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 322 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::poisson::populateIndexTree(VIndexTreeType & result)
```

AST · строки 322–350

```
324 Операция — using LeafT = typename VIndexTreeType::LeafNodeType;
325 Операция — using LeafMgrT = typename tree::LeafManager<VIndexTreeType>;
328 Объявляет — LeafMgrT leafManager(result);
329 Объявляет — const size_t leafCount = leafManager.leafCount();
331 Если (leafCount == 0)
331   Завершает вызов без значения
334 Объявляет — std::unique_ptr<VIndex[]> perLeafCount(new VIndex[leafCount]);
335 Объявляет — VIndex* perLeafCountPtr = perLeafCount.get();
336 Вызывает leafManager.foreach(internal::LeafCountOp<LeafT>(perLeafCountPtr))
340 Цикл — for (size_t i = 1; i < leafCount; ++i)
341   Обновляет perLeafCount[i] операцией += с perLeafCount[i - 1]
345 Вызывает OPENVDB_ASSERT(Index64(perLeafCount[leafCount-1]) == result.activeVoxelCount())
349 Вызывает leafManager.foreach(internal::LeafIndexOp<LeafT>(perLeafCountPtr))
```

<a id="sym-1873662"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::createIndexTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 355 · function

```
TreeType::ValueConverter::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::poisson::createIndexTree(const TreeType & tree)
```

AST · строки 355–370

```
357 Операция — using VIdxTreeT = typename TreeType::template ValueConverter<VIndex>::Type;
360 Объявляет — const VIndex invalidIdx = -1;
361 Объявляет — typename VIdxTreeT::Ptr result( new VIdxTreeT(tree, /*background=*/invalidIdx, TopologyCopy()));
365 Вызывает result->voxelizeActiveTiles()
367 Вызывает populateIndexTree(*result)
369 Возвращает result
```

<a id="sym-1873663"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::internal::CopyToVecOp::CopyToVecOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 393 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::poisson::internal::CopyToVecOp::CopyToVecOp(const SourceTreeType & t,VectorT & v)
```

AST · строки 393–393

```
393 Инициализирует — : tree(&t), vector(&v)
393 Пустое тело функции.
```

<a id="sym-1873664"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::internal::CopyToVecOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 395 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::poisson::internal::CopyToVecOp::operator ()(const VIdxLeafT & idxLeaf,size_t) const
```

AST · строки 395–412

```
397 Объявляет — VectorT& vec = *vector;
398 Если (const LeafT* leaf = tree->probeLeaf(idxLeaf.origin()))
401   Цикл — for (typename VIdxLeafT::ValueOnCIter it = idxLeaf.cbeginValueOn(); it; ++it)
402     Записывает в vec[*it] значение leaf->getValue(it.pos())
404 Иначе
407   Объявляет — const TreeValueT& value = tree->getValue(idxLeaf.origin());
408   Цикл — for (typename VIdxLeafT::ValueOnCIter it = idxLeaf.cbeginValueOn(); it; ++it)
409     Записывает в vec[*it] значение value
```

<a id="sym-1873665"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::createVectorFromTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 421 · function

```
math::pcg::Vector<VectorValueType>::Ptr openvdb::OPENVDB_VERSION_NAME::tools::poisson::createVectorFromTree(const SourceTreeType & tree,const typename SourceTreeType::template ValueConverter<VIndex>::Type & idxTree)
```

AST · строки 421–438

```
424 Операция — using VIdxTreeT = typename SourceTreeType::template ValueConverter<VIndex>::Type;
425 Операция — using VIdxLeafMgrT = tree::LeafManager<const VIdxTreeT>;
426 Операция — using VectorT = typename math::pcg::Vector<VectorValueType>;
429 Объявляет — const size_t numVoxels = idxTree.activeVoxelCount();
430 Объявляет — typename VectorT::Ptr result(new VectorT(static_cast<math::pcg::SizeType>(numVoxels)));
434 Объявляет — VIdxLeafMgrT leafManager(idxTree);
435 Вызывает leafManager.foreach(internal::CopyToVecOp<VectorValueType, SourceTreeType>(tree, *result))
437 Возвращает result
```

<a id="sym-1873666"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::internal::CopyFromVecOp::CopyFromVecOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 460 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::poisson::internal::CopyFromVecOp::CopyFromVecOp(const VectorT & v,OutTreeT & t)
```

AST · строки 460–460

```
460 Инициализирует — : vector(&v), tree(&t)
460 Пустое тело функции.
```

<a id="sym-1873667"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::internal::CopyFromVecOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 462 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::poisson::internal::CopyFromVecOp::operator ()(const VIdxLeafT & idxLeaf,size_t) const
```

AST · строки 462–470

```
464 Объявляет — const VectorT& vec = *vector;
465 Объявляет — OutLeafT* leaf = tree->probeLeaf(idxLeaf.origin());
466 Вызывает OPENVDB_ASSERT(leaf != nullptr)
467 Цикл — for (typename VIdxLeafT::ValueOnCIter it = idxLeaf.cbeginValueOn(); it; ++it)
468   Вызывает leaf->setValueOnly(it.pos(), static_cast<TreeValueType>(vec[*it]))
```

<a id="sym-1873668"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::createTreeFromVector

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 479 · function

```
VIndexTreeType::ValueConverter::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::poisson::createTreeFromVector(const math::pcg::Vector<VectorValueType> & vector,const VIndexTreeType & idxTree,const TreeValueType & background)
```

AST · строки 479–498

```
484 Операция — using OutTreeT = typename VIndexTreeType::template ValueConverter<TreeValueType>::Type;
485 Операция — using VIdxLeafMgrT = typename tree::LeafManager<const VIndexTreeType>;
488 Объявляет — typename OutTreeT::Ptr result(new OutTreeT(idxTree, background, TopologyCopy()));
489 Объявляет — OutTreeT& tree = *result;
493 Объявляет — VIdxLeafMgrT leafManager(idxTree);
494 Вызывает leafManager.foreach( internal::CopyFromVecOp<TreeValueType, VIndexTreeType, VectorValueType>(vector, tree))
497 Возвращает result
```

<a id="sym-1873669"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::internal::ISStaggeredLaplacianOp::ISStaggeredLaplacianOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 522 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::poisson::internal::ISStaggeredLaplacianOp::ISStaggeredLaplacianOp(LaplacianMatrix & m,const VIdxTreeT & idx,const BoolTreeType & mask,const BoundaryOp & op,VectorT & src)
```

AST · строки 522–524

```
523 Инициализирует — : laplacian(&m), idxTree(&idx), interiorMask(&mask), boundaryOp(op), source(&src)
524 Пустое тело функции.
```

<a id="sym-1873670"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::internal::ISStaggeredLaplacianOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 526 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::poisson::internal::ISStaggeredLaplacianOp::operator ()(const VIdxLeafT & idxLeaf,size_t) const
```

AST · строки 526–615

```
529 Объявляет — typename tree::ValueAccessor<const BoolTreeType> interior(*interiorMask);
530 Объявляет — typename tree::ValueAccessor<const VIdxTreeT> vectorIdx(*idxTree);
532 Объявляет — Coord ijk;
533 Объявляет — VIndex column;
534 Объявляет — const ValueT diagonal = -6.f, offDiagonal = 1.f;
537 Цикл — for (typename VIdxLeafT::ValueOnCIter it = idxLeaf.cbeginValueOn(); it; ++it)
538   Вызывает OPENVDB_ASSERT(it.getValue() > -1)
539   Объявляет — const math::pcg::SizeType rowNum = static_cast<math::pcg::SizeType>(it.getValue());
541   Объявляет — LaplacianMatrix::RowEditor row = laplacian->getRowEditor(rowNum);
543   Записывает в ijk значение it.getCoord()
544   Если (interior.isValueOn(ijk))
549     Вызывает row.setValue(vectorIdx.getValue(ijk.offsetBy(-1, 0, 0)), offDiagonal)
551     Вызывает row.setValue(vectorIdx.getValue(ijk.offsetBy(0, -1, 0)), offDiagonal)
553     Вызывает row.setValue(vectorIdx.getValue(ijk.offsetBy(0, 0, -1)), offDiagonal)
555     Вызывает row.setValue(rowNum, diagonal)
557     Вызывает row.setValue(vectorIdx.getValue(ijk.offsetBy(0, 0, 1)), offDiagonal)
559     Вызывает row.setValue(vectorIdx.getValue(ijk.offsetBy(0, 1, 0)), offDiagonal)
561     Вызывает row.setValue(vectorIdx.getValue(ijk.offsetBy(1, 0, 0)), offDiagonal)
563   Иначе
567     Объявляет — ValueT modifiedDiagonal = 0.f;
570     Если (vectorIdx.probeValue(ijk.offsetBy(-1, 0, 0), column))
571       Вызывает row.setValue(column, offDiagonal)
572       Обновляет modifiedDiagonal операцией -= с 1
573     Иначе
574       Вызывает boundaryOp(ijk, ijk.offsetBy(-1, 0, 0), source->at(rowNum), modifiedDiagonal)
577     Если (vectorIdx.probeValue(ijk.offsetBy(0, -1, 0), column))
578       Вызывает row.setValue(column, offDiagonal)
579       Обновляет modifiedDiagonal операцией -= с 1
580     Иначе
581       Вызывает boundaryOp(ijk, ijk.offsetBy(0, -1, 0), source->at(rowNum), modifiedDiagonal)
584     Если (vectorIdx.probeValue(ijk.offsetBy(0, 0, -1), column))
585       Вызывает row.setValue(column, offDiagonal)
586       Обновляет modifiedDiagonal операцией -= с 1
587     Иначе
588       Вызывает boundaryOp(ijk, ijk.offsetBy(0, 0, -1), source->at(rowNum), modifiedDiagonal)
591     Если (vectorIdx.probeValue(ijk.offsetBy(0, 0, 1), column))
592       Вызывает row.setValue(column, offDiagonal)
593       Обновляет modifiedDiagonal операцией -= с 1
594     Иначе
595       Вызывает boundaryOp(ijk, ijk.offsetBy(0, 0, 1), source->at(rowNum), modifiedDiagonal)
598     Если (vectorIdx.probeValue(ijk.offsetBy(0, 1, 0), column))
599       Вызывает row.setValue(column, offDiagonal)
600       Обновляет modifiedDiagonal операцией -= с 1
601     Иначе
602       Вызывает boundaryOp(ijk, ijk.offsetBy(0, 1, 0), source->at(rowNum), modifiedDiagonal)
605     Если (vectorIdx.probeValue(ijk.offsetBy(1, 0, 0), column))
606       Вызывает row.setValue(column, offDiagonal)
607       Обновляет modifiedDiagonal операцией -= с 1
608     Иначе
609       Вызывает boundaryOp(ijk, ijk.offsetBy(1, 0, 0), source->at(rowNum), modifiedDiagonal)
612     Вызывает row.setValue(rowNum, modifiedDiagonal)
```

<a id="sym-1873671"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::internal::ISLaplacianOp::ISLaplacianOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 637 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::poisson::internal::ISLaplacianOp::ISLaplacianOp(LaplacianMatrix & m,const VIdxTreeT & idx,const BoundaryOp & op,VectorT & src)
```

AST · строки 637–638

```
637 Инициализирует — : laplacian(&m), idxTree(&idx), boundaryOp(op), source(&src)
638 Пустое тело функции.
```

<a id="sym-1873672"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::internal::ISLaplacianOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 640 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::poisson::internal::ISLaplacianOp::operator ()(const VIdxLeafT & idxLeaf,size_t) const
```

AST с фрагментами · строки 640–691

```
642 Объявляет — typename tree::ValueAccessor<const VIdxTreeT> vectorIdx(*idxTree);
644 Объявляет — const int kNumOffsets = 6;
645 Объявляет — const Coord ijkOffset[kNumOffsets] = { #if OPENVDB_TOOLS_POISSON_LAPLACIAN_STENCIL == 1 Coord(-1,0,0), Coord(1,0,0), Coord(0,-1,0), Coord(0,1,0), Coord(0,0,-1), Coord(0,0,1) #else Coord(-2,0,0), Coord(2,0,0), Coord(0,-2,0), Coord(0,2,0), Coord(0,0,-2), Coord(0,0,2) #endif };
654 Цикл — for (typename VIdxLeafT::ValueOnCIter it = idxLeaf.cbeginValueOn(); it; ++it)
655   Вызывает OPENVDB_ASSERT(it.getValue() > -1)
657   Объявляет — const Coord ijk = it.getCoord();
658   Объявляет — const math::pcg::SizeType rowNum = static_cast<math::pcg::SizeType>(it.getValue());
660   Объявляет — LaplacianMatrix::RowEditor row = laplacian->getRowEditor(rowNum);
662   Объявляет — ValueT modifiedDiagonal = 0.f;
665   Цикл — for (int dir = 0; dir < kNumOffsets; ++dir)
666     Объявляет — const Coord neighbor = ijk + ijkOffset[dir];
667     Объявляет — VIndex column;
671     Ветка препроцессора — #if OPENVDB_TOOLS_POISSON_LAPLACIAN_STENCIL == 1
672       Объявляет — const bool ijkIsInterior = (vectorIdx.probeValue(neighbor + ijkOffset[dir], column) && vectorIdx.isValueOn(neighbor));
674       Ветка препроцессора — #else
675         Объявляет — const bool ijkIsInterior = vectorIdx.probeValue(neighbor, column);
677     Если (ijkIsInterior)
680       Вызывает row.setValue(column, 1.f)
681       Обновляет modifiedDiagonal операцией -= с 1.f
682     Иначе
685       Вызывает boundaryOp(ijk, neighbor, source->at(rowNum), modifiedDiagonal)
689   Вызывает row.setValue(rowNum, modifiedDiagonal)
```

<a id="sym-1873673"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::createISLaplacian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 701 · function

```
LaplacianMatrix::Ptr openvdb::OPENVDB_VERSION_NAME::tools::poisson::createISLaplacian(const typename BoolTreeType::template ValueConverter<VIndex>::Type & idxTree,const BoolTreeType & interiorMask,bool staggered)
```

AST · строки 701–709

```
704 Операция — using ValueT = LaplacianMatrix::ValueType;
705 Объявляет — math::pcg::Vector<ValueT> unused( static_cast<math::pcg::SizeType>(idxTree.activeVoxelCount()));
707 Объявляет — DirichletBoundaryOp<ValueT> op;
708 Возвращает createISLaplacianWithBoundaryConditions(idxTree, interiorMask, op, unused, staggered)
```

<a id="sym-1873674"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::createISLaplacianWithBoundaryConditions

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 714 · function

```
LaplacianMatrix::Ptr openvdb::OPENVDB_VERSION_NAME::tools::poisson::createISLaplacianWithBoundaryConditions(const typename BoolTreeType::template ValueConverter<VIndex>::Type & idxTree,const BoolTreeType & interiorMask,const BoundaryOp & boundaryOp,typename math::pcg::Vector<LaplacianMatrix::ValueType> & source,bool staggered)
```

AST · строки 714–743

```
721 Операция — using VIdxTreeT = typename BoolTreeType::template ValueConverter<VIndex>::Type;
722 Операция — using VIdxLeafMgrT = typename tree::LeafManager<const VIdxTreeT>;
725 Объявляет — const Index64 numDoF = idxTree.activeVoxelCount();
728 Объявляет — LaplacianMatrix::Ptr laplacianPtr( new LaplacianMatrix(static_cast<math::pcg::SizeType>(numDoF)));
730 Объявляет — LaplacianMatrix& laplacian = *laplacianPtr;
733 Объявляет — VIdxLeafMgrT idxLeafManager(idxTree);
734 Если (staggered)
735   Вызывает idxLeafManager.foreach(internal::ISStaggeredLaplacianOp<BoolTreeType, BoundaryOp>( laplacian, idxTree, interiorMask, boundaryOp, source))
737 Иначе
738   Вызывает idxLeafManager.foreach(internal::ISLaplacianOp<VIdxTreeT, BoundaryOp>( laplacian, idxTree, boundaryOp, source))
742 Возвращает laplacianPtr
```

<a id="sym-1873675"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::solve

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 751 · function

```
TreeType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::poisson::solve(const TreeType & inTree,math::pcg::State & state,bool staggered)
```

AST · строки 751–755

```
753 Объявляет — util::NullInterrupter interrupter;
754 Возвращает solve(inTree, state, interrupter, staggered)
```

<a id="sym-1873676"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::solve

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 760 · function

```
TreeType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::poisson::solve(const TreeType & inTree,math::pcg::State & state,Interrupter & interrupter,bool staggered)
```

AST · строки 760–764

```
762 Объявляет — DirichletBoundaryOp<LaplacianMatrix::ValueType> boundaryOp;
763 Возвращает solveWithBoundaryConditions(inTree, boundaryOp, state, interrupter, staggered)
```

<a id="sym-1873677"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::solveWithBoundaryConditions

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 769 · function

```
TreeType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::poisson::solveWithBoundaryConditions(const TreeType & inTree,const BoundaryOp & boundaryOp,math::pcg::State & state,Interrupter & interrupter,bool staggered)
```

AST · строки 769–775

```
772 Операция — using DefaultPrecondT = math::pcg::IncompleteCholeskyPreconditioner<LaplacianMatrix>;
773 Возвращает solveWithBoundaryConditionsAndPreconditioner<DefaultPrecondT>( inTree, boundaryOp, state, interrupter, staggered)
```

<a id="sym-1873678"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::solveWithBoundaryConditionsAndPreconditioner

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 784 · function

```
TreeType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::poisson::solveWithBoundaryConditionsAndPreconditioner(const TreeType & inTree,const BoundaryOp & boundaryOp,math::pcg::State & state,Interrupter & interrupter,bool staggered)
```

AST · строки 784–793

```
791 Возвращает solveWithBoundaryConditionsAndPreconditioner<PreconditionerType>( /*source=*/inTree, /*domain mask=*/inTree, boundaryOp, state, interrupter, staggered)
```

<a id="sym-1873679"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::poisson::solveWithBoundaryConditionsAndPreconditioner

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PoissonSolver.h, строка 802 · function

```
TreeType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::poisson::solveWithBoundaryConditionsAndPreconditioner(const TreeType & inTree,const DomainTreeType & domainMask,const BoundaryOp & boundaryOp,math::pcg::State & state,Interrupter & interrupter,bool staggered)
```

AST · строки 802–847

```
810 Операция — using TreeValueT = typename TreeType::ValueType;
811 Операция — using VecValueT = LaplacianMatrix::ValueType;
812 Операция — using VectorT = typename math::pcg::Vector<VecValueT>;
813 Операция — using VIdxTreeT = typename TreeType::template ValueConverter<VIndex>::Type;
814 Операция — using MaskTreeT = typename TreeType::template ValueConverter<bool>::Type;
817 Объявляет — typename VIdxTreeT::ConstPtr idxTree = createIndexTree(domainMask);
820 Объявляет — typename VectorT::Ptr b = createVectorFromTree<VecValueT>(inTree, *idxTree);
824 Объявляет — typename MaskTreeT::Ptr interiorMask( new MaskTreeT(*idxTree, /*background=*/false, TopologyCopy()));
826 Вызывает tools::erodeActiveValues(*interiorMask, /*iterations=*/1, tools::NN_FACE, tools::IGNORE_TILES)
829 Объявляет — LaplacianMatrix::Ptr laplacian = createISLaplacianWithBoundaryConditions( *idxTree, *interiorMask, boundaryOp, *b, staggered);
833 Вызывает laplacian->scale(-1.0)
834 Вызывает b->scale(-1.0)
835 Объявляет — typename VectorT::Ptr x(new VectorT(b->size(), zeroVal<VecValueT>()));
836 Объявляет — typename math::pcg::Preconditioner<VecValueT>::Ptr precond( new PreconditionerType(*laplacian));
838 Если (!precond->isValid())
839   Вызывает precond.reset(new math::pcg::JacobiPreconditioner<LaplacianMatrix>(*laplacian))
842 Записывает в state значение math::pcg::solve(*laplacian, *b, *x, *precond, interrupter, state)
846 Возвращает createTreeFromVector<TreeValueT>(*x, *idxTree, /*background=*/zeroVal<TreeValueT>())
```

<a id="sym-1873680"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createPotentialFlowMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PotentialFlow.h, строка 44 · prototype

```
MaskT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createPotentialFlowMask(const GridT & grid,int dilation=5)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873690)

<a id="sym-1873681"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createPotentialFlowNeumannVelocities

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PotentialFlow.h, строка 58 · prototype

```
GridT::ValueConverter::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createPotentialFlowNeumannVelocities(const GridT & collider,const MaskT & domain,const typename GridT::template ValueConverter<Vec3T>::Type::ConstPtr boundaryVelocity,const Vec3T & backgroundVelocity)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873691)

<a id="sym-1873682"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::computeScalarPotential

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PotentialFlow.h, строка 76 · prototype

```
VectorToScalarGrid<Vec3GridT>::Ptr openvdb::OPENVDB_VERSION_NAME::tools::computeScalarPotential(const MaskT & domain,const Vec3GridT & neumann,math::pcg::State & state,InterrupterT * interrupter=nullptr)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873692)

<a id="sym-1873683"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::computePotentialFlow

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PotentialFlow.h, строка 88 · prototype

```
Vec3GridT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::computePotentialFlow(const typename VectorToScalarGrid<Vec3GridT>::Type & potential,const Vec3GridT & neumann,const typename Vec3GridT::ValueType backgroundVelocity=zeroVal<typename Vec3GridT::TreeType::ValueType> ())
```

[Разбор связанной реализации](symbols-1874.md#sym-1873693)

<a id="sym-1873684"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::potential_flow_internal::extractOuterVoxelMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PotentialFlow.h, строка 105 · function

```
GridT::TreeType::ValueConverter::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::potential_flow_internal::extractOuterVoxelMask(GridT & inGrid)
```

AST · строки 105–115

```
107 Операция — using MaskTreeT = typename GridT::TreeType::template ValueConverter<ValueMask>::Type;
108 Объявляет — typename MaskTreeT::Ptr interiorMask(new MaskTreeT(inGrid.tree(), false, TopologyCopy()));
109 Объявляет — typename MaskTreeT::Ptr boundaryMask(new MaskTreeT(inGrid.tree(), false, TopologyCopy()));
111 Вызывает tools::erodeActiveValues(*interiorMask, /*iterations=*/1, tools::NN_FACE, tools::IGNORE_TILES)
112 Вызывает tools::pruneInactive(*interiorMask)
113 Вызывает boundaryMask->topologyDifference(*interiorMask)
114 Возвращает boundaryMask
```

<a id="sym-1873685"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::potential_flow_internal::ComputeNeumannVelocityOp::ComputeNeumannVelocityOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PotentialFlow.h, строка 128 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::potential_flow_internal::ComputeNeumannVelocityOp::ComputeNeumannVelocityOp(const GradientT & gradient,const Vec3GridT & velocity,const ValueT & backgroundVelocity)
```

AST · строки 128–133

```
131 Инициализирует — : mGradient(gradient) , mVelocity(&velocity) , mBackgroundVelocity(backgroundVelocity)
133 Пустое тело функции.
```

<a id="sym-1873686"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::potential_flow_internal::ComputeNeumannVelocityOp::ComputeNeumannVelocityOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PotentialFlow.h, строка 135 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::potential_flow_internal::ComputeNeumannVelocityOp::ComputeNeumannVelocityOp(const GradientT & gradient,const ValueT & backgroundVelocity)
```

AST · строки 135–138

```
137 Инициализирует — : mGradient(gradient) , mBackgroundVelocity(backgroundVelocity)
138 Пустое тело функции.
```

<a id="sym-1873687"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::potential_flow_internal::ComputeNeumannVelocityOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PotentialFlow.h, строка 140 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::potential_flow_internal::ComputeNeumannVelocityOp::operator ()(typename Vec3GridT::TreeType::LeafNodeType & leaf,size_t) const
```

AST · строки 140–165

```
141 Объявляет — auto gradientAccessor = mGradient.getConstAccessor();
143 Объявляет — std::unique_ptr<VelocityAccessor> velocityAccessor;
144 Объявляет — std::unique_ptr<VelocitySamplerT> velocitySampler;
145 Если (mVelocity)
146   Вызывает velocityAccessor.reset(new VelocityAccessor(mVelocity->getConstAccessor()))
147   Вызывает velocitySampler.reset(new VelocitySamplerT(*velocityAccessor, mVelocity->transform()))
150 Цикл — for (auto it = leaf.beginValueOn(); it; ++it)
151   Объявляет — Coord ijk = it.getCoord();
152   Объявляет — auto gradient = gradientAccessor.getValue(ijk);
153   Если (gradient.normalize())
154     Объявляет — const Vec3d xyz = mGradient.transform().indexToWorld(ijk);
155     Объявляет — const ValueT sampledVelocity = velocitySampler ? velocitySampler->wsSample(xyz) : zeroVal<ValueT>();
157     Объявляет — auto velocity = sampledVelocity + mBackgroundVelocity;
158     Объявляет — auto value = gradient.dot(velocity) * gradient;
159     Вызывает it.setValue(value)
161   Иначе
162     Вызывает it.setValueOff()
```

<a id="sym-1873688"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::potential_flow_internal::SolveBoundaryOp::SolveBoundaryOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PotentialFlow.h, строка 178 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::potential_flow_internal::SolveBoundaryOp::SolveBoundaryOp(const Vec3GridT & velGrid,const MaskT & domainGrid)
```

AST · строки 178–182

```
179 Инициализирует — : mVoxelSize(domainGrid.voxelSize()[0]) , mVelGrid(velGrid) , mDomainGrid(domainGrid)
182 Пустое тело функции.
```

<a id="sym-1873689"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::potential_flow_internal::SolveBoundaryOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PotentialFlow.h, строка 184 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::potential_flow_internal::SolveBoundaryOp::operator ()(const Coord & ijk,const Coord & neighbor,double & source,double & diagonal) const
```

AST · строки 184–199

```
187 Объявляет — typename Vec3GridT::ConstAccessor velGridAccessor = mVelGrid.getAccessor();
188 Объявляет — const Coord diff = (ijk - neighbor);
190 Если (velGridAccessor.isValueOn(ijk))
191   Объявляет — const typename Vec3GridT::ValueType& sampleVel = velGridAccessor.getValue(ijk);
192   Обновляет source операцией += с mVoxelSize*diff[0]*sampleVel[0]
193   Обновляет source операцией += с mVoxelSize*diff[1]*sampleVel[1]
194   Обновляет source операцией += с mVoxelSize*diff[2]*sampleVel[2]
195 Иначе
196   Обновляет diagonal операцией -= с 1
```

<a id="sym-1873690"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createPotentialFlowMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PotentialFlow.h, строка 215 · function

```
MaskT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createPotentialFlowMask(const GridT & grid,int dilation)
```

AST · строки 215–237

```
217 Операция — using MaskTreeT = typename MaskT::TreeType;
219 Если (!grid.hasUniformVoxels())
220   Вызывает OPENVDB_THROW(ValueError, "Transform must have uniform voxels for Potential Flow mask.")
224 Объявляет — auto interior = interiorMask(grid);
227 Объявляет — typename MaskTreeT::Ptr maskTree(new MaskTreeT(interior->tree(), false, TopologyCopy()));
228 Объявляет — typename MaskT::Ptr mask = MaskT::create(maskTree);
229 Вызывает mask->setTransform(grid.transform().copy())
231 Вызывает dilateActiveValues(*maskTree, dilation, NN_FACE_EDGE)
234 Вызывает mask->tree().topologyDifference(interior->tree())
236 Возвращает mask
```

<a id="sym-1873691"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::createPotentialFlowNeumannVelocities

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PotentialFlow.h, строка 241 · function

```
GridT::ValueConverter::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::createPotentialFlowNeumannVelocities(const GridT & collider,const MaskT & domain,const typename GridT::template ValueConverter<Vec3T>::Type::ConstPtr boundaryVelocity,const Vec3T & backgroundVelocity)
```

AST · строки 241–300

```
247 Операция — using Vec3GridT = typename GridT::template ValueConverter<Vec3T>::Type;
248 Операция — using TreeT = typename Vec3GridT::TreeType;
249 Операция — using ValueT = typename TreeT::ValueType;
250 Операция — using GradientT = typename ScalarToVectorConverter<GridT>::Type;
252 Объявляет — using potential_flow_internal::ComputeNeumannVelocityOp;
256 Если (collider.getGridClass() != GRID_LEVEL_SET || !std::is_floating_point<typename GridT::TreeType::ValueType>::value)
258   Вызывает OPENVDB_THROW(TypeError, "Potential Flow expecting the collider to be a level set.")
262 Если (backgroundVelocity == zeroVal<Vec3T>() && (!boundaryVelocity || boundaryVelocity->empty()))
264   Объявляет — auto neumann = Vec3GridT::create();
265   Вызывает neumann->setTransform(collider.transform().copy())
266   Возвращает neumann
270 Операция — using MaskTreeT = typename GridT::TreeType::template ValueConverter<ValueMask>::Type;
271 Объявляет — typename MaskTreeT::Ptr boundary(new MaskTreeT(domain.tree(), false, TopologyCopy()));
272 Вызывает boundary->topologyIntersection(collider.tree())
274 Объявляет — typename TreeT::Ptr neumannTree(new TreeT(*boundary, zeroVal<ValueT>(), TopologyCopy()));
275 Вызывает neumannTree->voxelizeActiveTiles()
278 Объявляет — const typename GradientT::Ptr gradient = tools::gradient(collider);
280 Объявляет — typename tree::LeafManager<TreeT> leafManager(*neumannTree);
282 Если (boundaryVelocity && !boundaryVelocity->empty())
283   Объявляет — ComputeNeumannVelocityOp<Vec3GridT, GradientT> neumannOp(*gradient, *boundaryVelocity, backgroundVelocity);
285   Вызывает leafManager.foreach(neumannOp, false)
287 Иначе
288   Объявляет — ComputeNeumannVelocityOp<Vec3GridT, GradientT> neumannOp(*gradient, backgroundVelocity);
290   Вызывает leafManager.foreach(neumannOp, false)
294 Вызывает tools::pruneInactive(*neumannTree)
296 Объявляет — typename Vec3GridT::Ptr neumann(Vec3GridT::create(neumannTree));
297 Вызывает neumann->setTransform(collider.transform().copy())
299 Возвращает neumann
```

<a id="sym-1873692"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::computeScalarPotential

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PotentialFlow.h, строка 305 · function

```
VectorToScalarGrid<Vec3GridT>::Ptr openvdb::OPENVDB_VERSION_NAME::tools::computeScalarPotential(const MaskT & domain,const Vec3GridT & neumann,math::pcg::State & state,InterrupterT * interrupter)
```

AST · строки 305–330

```
308 Операция — using ScalarT = typename Vec3GridT::ValueType::value_type;
309 Операция — using ScalarTreeT = typename Vec3GridT::TreeType::template ValueConverter<ScalarT>::Type;
310 Операция — using ScalarGridT = typename Vec3GridT::template ValueConverter<ScalarT>::Type;
312 Объявляет — using potential_flow_internal::SolveBoundaryOp;
315 Объявляет — ScalarTreeT solveTree(domain.tree(), zeroVal<ScalarT>(), TopologyCopy());
316 Вызывает solveTree.voxelizeActiveTiles()
318 Объявляет — util::NullInterrupter nullInterrupt;
319 Если (!interrupter)
319   Записывает в interrupter значение &nullInterrupt
322 Объявляет — SolveBoundaryOp<Vec3GridT, MaskT> solve(neumann, domain);
323 Объявляет — typename ScalarTreeT::Ptr potentialTree = poisson::solveWithBoundaryConditions(solveTree, solve, state, *interrupter, true);
326 Объявляет — auto potential = ScalarGridT::create(potentialTree);
327 Вызывает potential->setTransform(domain.transform().copy())
329 Возвращает potential
```

<a id="sym-1873693"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::computePotentialFlow

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PotentialFlow.h, строка 335 · function

```
Vec3GridT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::computePotentialFlow(const typename VectorToScalarGrid<Vec3GridT>::Type & potential,const Vec3GridT & neumann,const typename Vec3GridT::ValueType backgroundVelocity)
```

AST · строки 335–389

```
339 Операция — using Vec3T = const typename Vec3GridT::ValueType;
340 Объявляет — using potential_flow_internal::extractOuterVoxelMask;
351 Объявляет — auto gradient = tools::gradient(potential);
355 Объявляет — auto applyNeumann = [&gradient, &neumann] ( const MaskGrid::TreeType::LeafNodeType& leaf, size_t) { typename Vec3GridT::Accessor gradientAccessor = gradient->getAccessor(); typename Vec3GridT::ConstAccessor neumannAccessor = neumann.getAccessor(); for (auto it = leaf.beginValueOn(); it; ++it) { const Coord ijk = it.getCoord(); typename Vec3GridT::ValueType value; if (neumannAccessor.probeValue(ijk, value)) { gradientAccessor.setValue(ijk, value); } } };
369 Объявляет — const MaskGrid::TreeType::Ptr boundary = extractOuterVoxelMask(*gradient);
370 Объявляет — typename tree::LeafManager<const typename MaskGrid::TreeType> leafManager(*boundary);
371 Вызывает leafManager.foreach(applyNeumann)
375 Если (backgroundVelocity != zeroVal<Vec3T>())
376   Объявляет — auto applyBackgroundVelocity = [&backgroundVelocity] ( typename Vec3GridT::TreeType::LeafNodeType& leaf, size_t) { for (auto it = leaf.beginValueOn(); it; ++it) { it.setValue(it.getValue() - backgroundVelocity); } };
384   Объявляет — typename tree::LeafManager<typename Vec3GridT::TreeType> leafManager2(gradient->tree());
385   Вызывает leafManager2.foreach(applyBackgroundVelocity)
388 Возвращает gradient
```

<a id="sym-1873694"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::computePotentialFlow::__anon15cce3900102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PotentialFlow.h, строка 357 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::computePotentialFlow::__anon15cce3900102( const MaskGrid::TreeType::LeafNodeType& leaf, size_t)
```

Лямбда AST · строки 357–367

```
355 Захват лямбды — [&gradient, &neumann]
358 Объявляет — typename Vec3GridT::Accessor gradientAccessor = gradient->getAccessor();
359 Объявляет — typename Vec3GridT::ConstAccessor neumannAccessor = neumann.getAccessor();
360 Цикл — for (auto it = leaf.beginValueOn(); it; ++it)
361   Объявляет — const Coord ijk = it.getCoord();
362   Объявляет — typename Vec3GridT::ValueType value;
363   Если (neumannAccessor.probeValue(ijk, value))
364     Вызывает gradientAccessor.setValue(ijk, value)
```

<a id="sym-1873695"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::computePotentialFlow::__anon15cce3900202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/PotentialFlow.h, строка 378 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::computePotentialFlow::__anon15cce3900202( typename Vec3GridT::TreeType::LeafNodeType& leaf, size_t)
```

Лямбда AST · строки 378–382

```
376 Захват лямбды — [&backgroundVelocity]
379 Цикл — for (auto it = leaf.beginValueOn(); it; ++it)
380   Вызывает it.setValue(it.getValue() - backgroundVelocity)
```

<a id="sym-1873696"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::prune

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 39 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::prune(TreeT & tree,typename TreeT::ValueType tolerance=zeroVal<typename TreeT::ValueType> (),bool threaded=true,size_t grainSize=1)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873722)

<a id="sym-1873697"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::pruneTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 55 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::pruneTiles(TreeT & tree,typename TreeT::ValueType tolerance=zeroVal<typename TreeT::ValueType> (),bool threaded=true,size_t grainSize=1)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873723)

<a id="sym-1873698"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::pruneInactive

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 69 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::pruneInactive(TreeT & tree,bool threaded=true,size_t grainSize=1)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873724)

<a id="sym-1873699"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::pruneInactiveWithValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 81 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::pruneInactiveWithValue(TreeT & tree,const typename TreeT::ValueType & value,bool threaded=true,size_t grainSize=1)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873725)

<a id="sym-1873700"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::pruneLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 102 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::pruneLevelSet(TreeT & tree,bool threaded=true,size_t grainSize=1)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873727)

<a id="sym-1873701"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::pruneLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 125 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::pruneLevelSet(TreeT & tree,const typename TreeT::ValueType & outsideWidth,const typename TreeT::ValueType & insideWidth,bool threaded=true,size_t grainSize=1)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873726)

<a id="sym-1873702"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::InactivePruneOp::InactivePruneOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 144 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::InactivePruneOp::InactivePruneOp(TreeT & tree)
```

AST · строки 144–147

```
144 Инициализирует — : mValue(tree.background())
146 Вызывает tree.clearAllAccessors()
```

<a id="sym-1873703"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::InactivePruneOp::InactivePruneOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 149 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::InactivePruneOp::InactivePruneOp(TreeT & tree,const ValueT & v)
```

AST · строки 149–152

```
149 Инициализирует — : mValue(v)
151 Вызывает tree.clearAllAccessors()
```

<a id="sym-1873704"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::InactivePruneOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 155 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::InactivePruneOp::operator ()(LeafT &) const
```

AST · строки 155–155

```
155 Пустое тело функции.
```

<a id="sym-1873705"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::InactivePruneOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 159 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::InactivePruneOp::operator ()(NodeT & node) const
```

AST · строки 159–166

```
161 Если (NodeT::LEVEL > TerminationLevel)
162   Цикл — for (typename NodeT::ChildOnIter it=node.beginChildOn(); it; ++it)
163     Если (it->isInactive())
163       Вызывает node.addTile(it.pos(), mValue, false)
```

<a id="sym-1873706"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::InactivePruneOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 169 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::InactivePruneOp::operator ()(RootT & root) const
```

AST · строки 169–175

```
171 Цикл — for (typename RootT::ChildOnIter it = root.beginChildOn(); it; ++it)
172   Если (it->isInactive())
172     Вызывает root.addTile(it.getCoord(), mValue, false)
174 Вызывает root.eraseBackgroundTiles()
```

<a id="sym-1873707"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TolerancePruneOp::TolerancePruneOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 191 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::TolerancePruneOp::TolerancePruneOp(TreeT & tree,const ValueT & tol)
```

AST · строки 191–194

```
191 Инициализирует — : mTolerance(tol)
193 Вызывает tree.clearAllAccessors()
```

<a id="sym-1873708"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TolerancePruneOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 197 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::TolerancePruneOp::operator ()(RootT & root) const
```

AST · строки 197–205

```
199 Объявляет — ValueT value;
200 Объявляет — bool state;
201 Цикл — for (typename RootT::ChildOnIter it = root.beginChildOn(); it; ++it)
202   Если (this->isConstant(*it, value, state))
202     Вызывает root.addTile(it.getCoord(), value, state)
204 Вызывает root.eraseBackgroundTiles()
```

<a id="sym-1873709"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TolerancePruneOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 209 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::TolerancePruneOp::operator ()(NodeT & node) const
```

AST · строки 209–218

```
211 Если (NodeT::LEVEL > TerminationLevel)
212   Объявляет — ValueT value;
213   Объявляет — bool state;
214   Цикл — for (typename NodeT::ChildOnIter it=node.beginChildOn(); it; ++it)
215     Если (this->isConstant(*it, value, state))
215       Вызывает node.addTile(it.pos(), value, state)
```

<a id="sym-1873710"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TolerancePruneOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 221 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::TolerancePruneOp::operator ()(LeafT &) const
```

AST · строки 221–221

```
221 Пустое тело функции.
```

<a id="sym-1873711"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TolerancePruneOp::median

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 225 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::TolerancePruneOp::median(LeafT & leaf) const
```

AST · строки 225–225

```
225 Возвращает leaf.medianAll(leaf.buffer().data())
```

<a id="sym-1873712"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TolerancePruneOp::median

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 229 · function

```
NodeT::ValueType openvdb::OPENVDB_VERSION_NAME::tools::TolerancePruneOp::median(NodeT & node) const
```

AST · строки 229–237

```
231 Операция — using UnionT = typename NodeT::UnionType;
232 Объявляет — UnionT* data = const_cast<UnionT*>(node.getTable());
233 Объявляет — static const size_t midpoint = (NodeT::NUM_VALUES - 1) >> 1;
234 Объявляет — auto op = [](const UnionT& a, const UnionT& b){return a.getValue() < b.getValue();};
235 Вызывает std::nth_element(data, data + midpoint, data + NodeT::NUM_VALUES, op)
236 Возвращает data[midpoint].getValue()
```

<a id="sym-1873713"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TolerancePruneOp::median::__anonaf8995520102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 234 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::TolerancePruneOp::median::__anonaf8995520102(const UnionT& a, const UnionT& b)
```

Лямбда AST · строки 234–234

```
234 Захват лямбды — []
234 Возвращает a.getValue() < b.getValue()
```

<a id="sym-1873714"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TolerancePruneOp::isConstant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 243 · function

```
std::enable_if<std::is_same<bool,typename NodeT::ValueType>::value,bool>::type openvdb::OPENVDB_VERSION_NAME::tools::TolerancePruneOp::isConstant(NodeT & node,bool & value,bool & state) const
```

Возвращает результат node.isConstant с аргументами value, state, mTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает node.isConstant(value, state, mTolerance)
```

<a id="sym-1873715"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::TolerancePruneOp::isConstant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 252 · function

```
std::enable_if<!std::is_same<bool,typename NodeT::ValueType>::value,bool>::type openvdb::OPENVDB_VERSION_NAME::tools::TolerancePruneOp::isConstant(NodeT & node,ValueT & value,bool & state) const
```

AST · строки 252–258

```
254 Объявляет — ValueT tmp;
255 Объявляет — const bool test = node.isConstant(value, tmp, state, mTolerance);
256 Если (test)
256   Записывает в value значение this->median(node)
257 Возвращает test
```

<a id="sym-1873716"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetPruneOp::LevelSetPruneOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 273 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetPruneOp::LevelSetPruneOp(TreeT & tree)
```

AST · строки 273–282

```
274 Инициализирует — : mOutside(tree.background()) , mInside(math::negative(mOutside))
277 Если (math::isNegative(mOutside))
278   Вызывает OPENVDB_THROW(ValueError, "LevelSetPruneOp: the background value cannot be negative!")
281 Вызывает tree.clearAllAccessors()
```

<a id="sym-1873717"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetPruneOp::LevelSetPruneOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 284 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetPruneOp::LevelSetPruneOp(TreeT & tree,const ValueT & outside,const ValueT & inside)
```

AST · строки 284–297

```
285 Инициализирует — : mOutside(outside) , mInside(inside)
288 Если (math::isNegative(mOutside))
289   Вызывает OPENVDB_THROW(ValueError, "LevelSetPruneOp: the outside value cannot be negative!")
292 Если (!math::isNegative(mInside))
293   Вызывает OPENVDB_THROW(ValueError, "LevelSetPruneOp: the inside value must be negative!")
296 Вызывает tree.clearAllAccessors()
```

<a id="sym-1873718"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetPruneOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 300 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetPruneOp::operator ()(LeafT &) const
```

AST · строки 300–300

```
300 Пустое тело функции.
```

<a id="sym-1873719"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetPruneOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 304 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetPruneOp::operator ()(NodeT & node) const
```

AST · строки 304–311

```
306 Если (NodeT::LEVEL > TerminationLevel)
307   Цикл — for (typename NodeT::ChildOnIter it=node.beginChildOn(); it; ++it)
308     Если (it->isInactive())
308       Вызывает node.addTile(it.pos(), this->getTileValue(it), false)
```

<a id="sym-1873720"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetPruneOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 314 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetPruneOp::operator ()(RootT & root) const
```

AST · строки 314–320

```
316 Цикл — for (typename RootT::ChildOnIter it = root.beginChildOn(); it; ++it)
317   Если (it->isInactive())
317     Вызывает root.addTile(it.getCoord(), this->getTileValue(it), false)
319 Вызывает root.eraseBackgroundTiles()
```

<a id="sym-1873721"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetPruneOp::getTileValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 324 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::LevelSetPruneOp::getTileValue(const IterT & iter) const
```

AST · строки 324–327

```
326 Возвращает math::isNegative(iter->getFirstValue()) ? mInside : mOutside
```

<a id="sym-1873722"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::prune

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 335 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::prune(TreeT & tree,typename TreeT::ValueType tol,bool threaded,size_t grainSize)
```

AST · строки 335–340

```
337 Объявляет — tree::NodeManager<TreeT, TreeT::DEPTH-2> nodes(tree);
338 Объявляет — TolerancePruneOp<TreeT> op(tree, tol);
339 Вызывает nodes.foreachBottomUp(op, threaded, grainSize)
```

<a id="sym-1873723"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::pruneTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 345 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::pruneTiles(TreeT & tree,typename TreeT::ValueType tol,bool threaded,size_t grainSize)
```

AST · строки 345–350

```
347 Объявляет — tree::NodeManager<TreeT, TreeT::DEPTH-3> nodes(tree);
348 Объявляет — TolerancePruneOp<TreeT> op(tree, tol);
349 Вызывает nodes.foreachBottomUp(op, threaded, grainSize)
```

<a id="sym-1873724"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::pruneInactive

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 355 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::pruneInactive(TreeT & tree,bool threaded,size_t grainSize)
```

AST · строки 355–360

```
357 Объявляет — tree::NodeManager<TreeT, TreeT::DEPTH-2> nodes(tree);
358 Объявляет — InactivePruneOp<TreeT> op(tree);
359 Вызывает nodes.foreachBottomUp(op, threaded, grainSize)
```

<a id="sym-1873725"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::pruneInactiveWithValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 365 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::pruneInactiveWithValue(TreeT & tree,const typename TreeT::ValueType & v,bool threaded,size_t grainSize)
```

AST · строки 365–371

```
368 Объявляет — tree::NodeManager<TreeT, TreeT::DEPTH-2> nodes(tree);
369 Объявляет — InactivePruneOp<TreeT> op(tree, v);
370 Вызывает nodes.foreachBottomUp(op, threaded, grainSize)
```

<a id="sym-1873726"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::pruneLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 376 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::pruneLevelSet(TreeT & tree,const typename TreeT::ValueType & outside,const typename TreeT::ValueType & inside,bool threaded,size_t grainSize)
```

AST · строки 376–385

```
382 Объявляет — tree::NodeManager<TreeT, TreeT::DEPTH-2> nodes(tree);
383 Объявляет — LevelSetPruneOp<TreeT> op(tree, outside, inside);
384 Вызывает nodes.foreachBottomUp(op, threaded, grainSize)
```

<a id="sym-1873727"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::pruneLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Prune.h, строка 390 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::pruneLevelSet(TreeT & tree,bool threaded,size_t grainSize)
```

AST · строки 390–395

```
392 Объявляет — tree::NodeManager<TreeT, TreeT::DEPTH-2> nodes(tree);
393 Объявляет — LevelSetPruneOp<TreeT> op(tree);
394 Вызывает nodes.foreachBottomUp(op, threaded, grainSize)
```

<a id="sym-1873728"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayIntersector::LevelSetRayIntersector

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 100 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayIntersector::LevelSetRayIntersector(const GridT & grid,const ValueT & isoValue=zeroVal<ValueT> ())
```

AST · строки 100–112

```
101 Инициализирует — : mTester(grid, isoValue)
103 Если (!grid.hasUniformVoxels() )
104   Вызывает OPENVDB_THROW(RuntimeError, "LevelSetRayIntersector only supports uniform voxels!")
107 Если (grid.getGridClass() != GRID_LEVEL_SET)
108   Вызывает OPENVDB_THROW(RuntimeError, "LevelSetRayIntersector only supports level sets!" "\nUse Grid::setGridClass(openvdb::GRID_LEVEL_SET)")
```

<a id="sym-1873729"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayIntersector::getIsoValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 115 · function

```
const ValueT & openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayIntersector::getIsoValue() const
```

Возвращает результат mTester.getIsoValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 115–115

```
115 Возвращает mTester.getIsoValue()
```

<a id="sym-1873730"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayIntersector::intersectsIS

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 119 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayIntersector::intersectsIS(const RayType & iRay) const
```

AST · строки 119–123

```
121 Если (!mTester.setIndexRay(iRay))
121   Возвращает false
122 Возвращает math::LevelSetHDDA<TreeT, NodeLevel>::test(mTester)
```

<a id="sym-1873731"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayIntersector::intersectsIS

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 129 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayIntersector::intersectsIS(const RayType & iRay,RealType & iTime) const
```

AST · строки 129–135

```
131 Если (!mTester.setIndexRay(iRay))
131   Возвращает false
132 Если (!math::LevelSetHDDA<TreeT, NodeLevel>::test(mTester))
132   Возвращает false
133 Записывает в iTime значение mTester.getIndexTime()
134 Возвращает true
```

<a id="sym-1873732"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayIntersector::intersectsIS

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 141 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayIntersector::intersectsIS(const RayType & iRay,Vec3Type & xyz) const
```

AST · строки 141–147

```
143 Если (!mTester.setIndexRay(iRay))
143   Возвращает false
144 Если (!math::LevelSetHDDA<TreeT, NodeLevel>::test(mTester))
144   Возвращает false
145 Вызывает mTester.getIndexPos(xyz)
146 Возвращает true
```

<a id="sym-1873733"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayIntersector::intersectsIS

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 155 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayIntersector::intersectsIS(const RayType & iRay,Vec3Type & xyz,RealType & iTime) const
```

AST · строки 155–162

```
157 Если (!mTester.setIndexRay(iRay))
157   Возвращает false
158 Если (!math::LevelSetHDDA<TreeT, NodeLevel>::test(mTester))
158   Возвращает false
159 Вызывает mTester.getIndexPos(xyz)
160 Записывает в iTime значение mTester.getIndexTime()
161 Возвращает true
```

<a id="sym-1873734"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayIntersector::intersectsWS

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 166 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayIntersector::intersectsWS(const RayType & wRay) const
```

AST · строки 166–170

```
168 Если (!mTester.setWorldRay(wRay))
168   Возвращает false
169 Возвращает math::LevelSetHDDA<TreeT, NodeLevel>::test(mTester)
```

<a id="sym-1873735"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayIntersector::intersectsWS

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 176 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayIntersector::intersectsWS(const RayType & wRay,RealType & wTime) const
```

AST · строки 176–182

```
178 Если (!mTester.setWorldRay(wRay))
178   Возвращает false
179 Если (!math::LevelSetHDDA<TreeT, NodeLevel>::test(mTester))
179   Возвращает false
180 Записывает в wTime значение mTester.getWorldTime()
181 Возвращает true
```

<a id="sym-1873736"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayIntersector::intersectsWS

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 188 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayIntersector::intersectsWS(const RayType & wRay,Vec3Type & world) const
```

AST · строки 188–194

```
190 Если (!mTester.setWorldRay(wRay))
190   Возвращает false
191 Если (!math::LevelSetHDDA<TreeT, NodeLevel>::test(mTester))
191   Возвращает false
192 Вызывает mTester.getWorldPos(world)
193 Возвращает true
```

<a id="sym-1873737"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayIntersector::intersectsWS

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 202 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayIntersector::intersectsWS(const RayType & wRay,Vec3Type & world,RealType & wTime) const
```

AST · строки 202–209

```
204 Если (!mTester.setWorldRay(wRay))
204   Возвращает false
205 Если (!math::LevelSetHDDA<TreeT, NodeLevel>::test(mTester))
205   Возвращает false
206 Вызывает mTester.getWorldPos(world)
207 Записывает в wTime значение mTester.getWorldTime()
208 Возвращает true
```

<a id="sym-1873738"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayIntersector::intersectsWS

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 217 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayIntersector::intersectsWS(const RayType & wRay,Vec3Type & world,Vec3Type & normal) const
```

AST · строки 217–223

```
219 Если (!mTester.setWorldRay(wRay))
219   Возвращает false
220 Если (!math::LevelSetHDDA<TreeT, NodeLevel>::test(mTester))
220   Возвращает false
221 Вызывает mTester.getWorldPosAndNml(world, normal)
222 Возвращает true
```

<a id="sym-1873739"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayIntersector::intersectsWS

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 233 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayIntersector::intersectsWS(const RayType & wRay,Vec3Type & world,Vec3Type & normal,RealType & wTime) const
```

AST · строки 233–240

```
235 Если (!mTester.setWorldRay(wRay))
235   Возвращает false
236 Если (!math::LevelSetHDDA<TreeT, NodeLevel>::test(mTester))
236   Возвращает false
237 Вызывает mTester.getWorldPosAndNml(world, normal)
238 Записывает в wTime значение mTester.getWorldTime()
239 Возвращает true
```

<a id="sym-1873740"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::VolumeRayIntersector

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 299 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::VolumeRayIntersector(const GridT & grid,int dilationCount=0)
```

AST · строки 299–319

```
300 Инициализирует — : mIsMaster(true) , mTree(new TreeT(grid.tree(), false, TopologyCopy())) , mGrid(&grid) , mAccessor(*mTree)
305 Если (!grid.hasUniformVoxels() )
306   Вызывает OPENVDB_THROW(RuntimeError, "VolumeRayIntersector only supports uniform voxels!")
309 Если ( grid.empty() )
310   Вызывает OPENVDB_THROW(RuntimeError, "LinearSearchImpl does not supports empty grids")
314 Вызывает tools::dilateActiveValues(*mTree, dilationCount, tools::NN_FACE, tools::IGNORE_TILES)
316 Вызывает mTree->root().evalActiveBoundingBox(mBBox, /*visit individual voxels*/false)
318 Вызывает mBBox.max().offset(1)
```

<a id="sym-1873741"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::VolumeRayIntersector

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 328 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::VolumeRayIntersector(const GridT & grid,const math::CoordBBox & bbox)
```

AST · строки 328–342

```
329 Инициализирует — : mIsMaster(true) , mTree(new TreeT(grid.tree(), false, TopologyCopy())) , mGrid(&grid) , mAccessor(*mTree) , mBBox(bbox)
335 Если (!grid.hasUniformVoxels() )
336   Вызывает OPENVDB_THROW(RuntimeError, "VolumeRayIntersector only supports uniform voxels!")
339 Если ( grid.empty() )
340   Вызывает OPENVDB_THROW(RuntimeError, "LinearSearchImpl does not supports empty grids")
```

<a id="sym-1873742"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::VolumeRayIntersector

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 349 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::VolumeRayIntersector(const VolumeRayIntersector & other)
```

AST · строки 349–358

```
350 Инициализирует — : mIsMaster(false) , mTree(other.mTree)//shallow copy , mGrid(other.mGrid)//shallow copy , mAccessor(*mTree)//initialize new (vs deep copy) , mRay(other.mRay)//deep copy , mTmax(other.mTmax)//deep copy , mBBox(other.mBBox)
357 Пустое тело функции.
```

<a id="sym-1873743"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::~VolumeRayIntersector

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 361 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::~VolumeRayIntersector()
```

AST · строки 361–361

```
361 Если (mIsMaster)
361   Операция — delete mTree
```

<a id="sym-1873744"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::setIndexRay

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 368 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::setIndexRay(const RayT & iRay)
```

AST · строки 368–374

```
370 Записывает в mRay значение iRay
371 Объявляет — const bool hit = mRay.clip(mBBox);
372 Если (hit)
372   Записывает в mTmax значение mRay.t1()
373 Возвращает hit
```

<a id="sym-1873745"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::setWorldRay

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 387 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::setWorldRay(const RayT & wRay)
```

AST · строки 387–390

```
389 Возвращает this->setIndexRay(wRay.worldToIndex(*mGrid))
```

<a id="sym-1873746"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::march

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 392 · function

```
RayT::TimeSpan openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::march()
```

AST · строки 392–397

```
394 Объявляет — const typename RayT::TimeSpan t = mHDDA.march(mRay, mAccessor);
395 Если (t.t1>0)
395   Вызывает mRay.setTimes(t.t1 + math::Delta<RealType>::value(), mTmax)
396 Возвращает t
```

<a id="sym-1873747"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::march

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 413 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::march(RealType & t0,RealType & t1)
```

AST · строки 413–418

```
415 Объявляет — const typename RayT::TimeSpan t = this->march();
416 Вызывает t.get(t0, t1)
417 Возвращает t.valid()
```

<a id="sym-1873748"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::hits

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 429 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::hits(ListType & list)
```

Передаёт управление mHDDA.hits с аргументами mRay, mAccessor, list. Сам вызов записан как отдельная инструкция.

AST · строки 429–432

```
431 Вызывает mHDDA.hits(mRay, mAccessor, list)
```

<a id="sym-1873749"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::getIndexPos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 436 · function

```
Vec3R openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::getIndexPos(RealType time) const
```

Возвращает результат mRay с аргументами time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–436

```
436 Возвращает mRay(time)
```

<a id="sym-1873750"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::getWorldPos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 440 · function

```
Vec3R openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::getWorldPos(RealType time) const
```

AST · строки 440–440

```
440 Возвращает mGrid->indexToWorld(mRay(time))
```

<a id="sym-1873751"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::getWorldTime

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 442 · function

```
RealType openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::getWorldTime(RealType time) const
```

AST · строки 442–445

```
444 Возвращает time*mGrid->transform().baseMap()->applyJacobian(mRay.dir()).length()
```

<a id="sym-1873752"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 448 · function

```
const GridT & openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::grid() const
```

Границы Ctags · строки 448–448

```
448 Возвращает *mGrid
```

<a id="sym-1873753"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 452 · function

```
const TreeT & openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::tree() const
```

Границы Ctags · строки 452–452

```
452 Возвращает *mTree
```

<a id="sym-1873754"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::bbox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 455 · function

```
const math::CoordBBox & openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::bbox() const
```

Границы Ctags · строки 455–455

```
455 Возвращает mBBox
```

<a id="sym-1873755"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::print

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 461 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeRayIntersector::print(std::ostream & os=std::cout,int verboseLevel=1)
```

AST · строки 461–471

```
463 Если (verboseLevel>0)
464   Операция — os << "BBox: " << mBBox << std::endl
465   Если (verboseLevel==2)
466     Вызывает mTree->print(os, 1)
467   Иначе
467     Если (verboseLevel>2)
468       Вызывает mTree->print(os, 2)
```

<a id="sym-1873756"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::LinearSearchImpl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 527 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::LinearSearchImpl(const GridT & grid,const ValueT & isoValue=zeroVal<ValueT> ())
```

AST · строки 527–541

```
528 Инициализирует — : mStencil(grid), mIsoValue(isoValue), mMinValue(isoValue - ValueT(2 * grid.voxelSize()[0])), mMaxValue(isoValue + ValueT(2 * grid.voxelSize()[0]))
533 Если ( grid.empty() )
534   Вызывает OPENVDB_THROW(RuntimeError, "LinearSearchImpl does not supports empty grids")
536 Если (mIsoValue<= -grid.background() || mIsoValue>= grid.background() )
538   Вызывает OPENVDB_THROW(ValueError, "The iso-value must be inside the narrow-band!")
540 Вызывает grid.tree().root().evalActiveBoundingBox(mBBox, /*visit individual voxels*/false)
```

<a id="sym-1873757"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::getIsoValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 544 · function

```
const ValueT & openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::getIsoValue() const
```

Границы Ctags · строки 544–544

```
544 Возвращает mIsoValue
```

<a id="sym-1873758"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::setIndexRay

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 549 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::setIndexRay(const RayT & iRay)
```

AST · строки 549–553

```
551 Записывает в mRay значение iRay
552 Возвращает mRay.clip(mBBox)
```

<a id="sym-1873759"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::setWorldRay

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 558 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::setWorldRay(const RayT & wRay)
```

AST · строки 558–562

```
560 Записывает в mRay значение wRay.worldToIndex(mStencil.grid())
561 Возвращает mRay.clip(mBBox)
```

<a id="sym-1873760"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::getIndexPos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 566 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::getIndexPos(VecT & xyz) const
```

AST · строки 566–566

```
566 Записывает в xyz значение mRay(mTime)
```

<a id="sym-1873761"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::getWorldPos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 570 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::getWorldPos(VecT & xyz) const
```

AST · строки 570–570

```
570 Записывает в xyz значение mStencil.grid().indexToWorld(mRay(mTime))
```

<a id="sym-1873762"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::getWorldPosAndNml

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 575 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::getWorldPosAndNml(VecT & xyz,VecT & nml)
```

AST · строки 575–582

```
577 Вызывает this->getIndexPos(xyz)
578 Вызывает mStencil.moveTo(xyz)
579 Записывает в nml значение mStencil.gradient(xyz)
580 Вызывает nml.normalize()
581 Записывает в xyz значение mStencil.grid().indexToWorld(xyz)
```

<a id="sym-1873763"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::getIndexTime

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 585 · function

```
RealT openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::getIndexTime() const
```

AST · строки 585–585

```
585 Возвращает mTime
```

<a id="sym-1873764"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::getWorldTime

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 588 · function

```
RealT openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::getWorldTime() const
```

AST · строки 588–591

```
590 Возвращает mTime*mStencil.grid().transform().baseMap()->applyJacobian(mRay.dir()).length()
```

<a id="sym-1873765"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 597 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::init(RealT t0)
```

AST · строки 597–601

```
599 Записывает в mT[0] значение t0
600 Записывает в mV[0] значение static_cast<ValueT>(this->interpValue(t0))
```

<a id="sym-1873766"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::setRange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 603 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::setRange(RealT t0,RealT t1)
```

Передаёт управление mRay.setTimes с аргументами t0, t1. Сам вызов записан как отдельная инструкция.

AST · строки 603–603

```
603 Вызывает mRay.setTimes(t0, t1)
```

<a id="sym-1873767"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::ray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 606 · function

```
const RayT & openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::ray() const
```

Границы Ctags · строки 606–606

```
606 Возвращает mRay
```

<a id="sym-1873768"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::hasNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 610 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::hasNode(const Coord & ijk)
```

AST · строки 610–613

```
612 Возвращает mStencil.accessor().template probeConstNode<NodeT>(ijk) != nullptr
```

<a id="sym-1873769"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 620 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::operator ()(const Coord & ijk,RealT time)
```

AST с фрагментами · строки 620–644

```
622 Объявляет — ValueT V;
623 Если (mStencil.accessor().probeValue(ijk, V) &&//within narrow band V>mMinValue && V<mMaxValue)
625   Записывает в mT[1] значение time
626   Записывает в mV[1] значение static_cast<ValueT>(this->interpValue(time))
627   Если (math::ZeroCrossing(mV[0], mV[1]))
628     Записывает в mTime значение this->interpTime()
629     Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN for (int n=0;
630     Операция — Iterations>0 && n<Iterations
630     Фрагмент с неоднозначным синтаксисом — ++n)
631     Записывает в V значение static_cast<ValueT>(this->interpValue(mTime))
632     Объявляет — const int m = math::ZeroCrossing(mV[0], V) ? 1 : 0;
633     Записывает в mV[m] значение V
634     Записывает в mT[m] значение mTime
635     Записывает в mTime значение this->interpTime()
637     Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END return true;
640   Записывает в mT[0] значение mT[1]
641   Записывает в mV[0] значение mV[1]
643 Возвращает false
```

<a id="sym-1873770"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::interpTime

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 646 · function

```
RealT openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::interpTime()
```

AST · строки 646–650

```
648 Вызывает OPENVDB_ASSERT( math::isApproxLarger(mT[1], mT[0], RealT(1e-6) ) )
649 Возвращает mT[0]+(mT[1]-mT[0])*mV[0]/(mV[0]-mV[1])
```

<a id="sym-1873771"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::interpValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayIntersector.h, строка 652 · function

```
RealT openvdb::OPENVDB_VERSION_NAME::tools::LinearSearchImpl::interpValue(RealT time)
```

AST · строки 652–657

```
654 Объявляет — const VecT pos = mRay(time);
655 Вызывает mStencil.moveTo(pos)
656 Возвращает mStencil.interpolation(pos) - mIsoValue
```

<a id="sym-1873772"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::rayTrace

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 49 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::rayTrace(const GridT &,const BaseShader &,BaseCamera &,size_t pixelSamples=1,unsigned int seed=0,bool threaded=true)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873883)

Комментарий исходника

```
@brief Ray-trace a volume.
```

<a id="sym-1873773"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::rayTrace

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 58 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::rayTrace(const GridT &,const IntersectorT &,const BaseShader &,BaseCamera &,size_t pixelSamples=1,unsigned int seed=0,bool threaded=true)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873884)

Комментарий исходника

```
@brief Ray-trace a volume using a given ray intersector.
```

<a id="sym-1873774"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::LevelSetRayTracer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 80 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::LevelSetRayTracer(const GridT & grid,const BaseShader & shader,BaseCamera & camera,size_t pixelSamples=1,unsigned int seed=0)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873885)

Комментарий исходника

```
@brief Constructor based on an instance of the grid to be rendered.
```

<a id="sym-1873775"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::LevelSetRayTracer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 88 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::LevelSetRayTracer(const IntersectorT & inter,const BaseShader & shader,BaseCamera & camera,size_t pixelSamples=1,unsigned int seed=0)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873886)

Комментарий исходника

```
@brief Constructor based on an instance of the intersector
performing the ray-intersections.
```

<a id="sym-1873776"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::LevelSetRayTracer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 95 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::LevelSetRayTracer(const LevelSetRayTracer & other)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873887)

Комментарий исходника

```
@brief Copy constructor
```

<a id="sym-1873777"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::~LevelSetRayTracer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 98 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::~LevelSetRayTracer()
```

[Разбор связанной реализации](symbols-1874.md#sym-1873888)

Комментарий исходника

```
@brief Destructor
```

<a id="sym-1873778"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::setGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 101 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::setGrid(const GridT & grid)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873889)

Комментарий исходника

```
@brief Set the level set grid to be ray-traced
```

<a id="sym-1873779"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::setIntersector

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 105 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::setIntersector(const IntersectorT & inter)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873890)

Комментарий исходника

```
@brief Set the intersector that performs the actual
intersection of the rays against the narrow-band level set.
```

<a id="sym-1873780"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::setShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 114 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::setShader(const BaseShader & shader)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873891)

Комментарий исходника

```
@brief Set the shader derived from the abstract BaseShader class.

@note The shader is not assumed to be thread-safe so each
thread will get its only deep copy. For instance it could
contains a ValueAccessor into another grid with auxiliary
shading information. Thus, make sure it is relatively
light-weight and efficient to copy (which is the case for ValueAccesors).
```

<a id="sym-1873781"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::setCamera

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 117 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::setCamera(BaseCamera & camera)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873892)

Комментарий исходника

```
@brief Set the camera derived from the abstract BaseCamera class.
```

<a id="sym-1873782"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::setPixelSamples

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 123 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::setPixelSamples(size_t pixelSamples,unsigned int seed=0)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873893)

Комментарий исходника

```
@brief Set the number of pixel samples and the seed for
jittered sub-rays. A value larger than one implies
anti-aliasing by jittered super-sampling.
@throw ValueError if pixelSamples is equal to zero.
```

<a id="sym-1873783"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::render

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 126 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::render(bool threaded=true) const
```

[Разбор связанной реализации](symbols-1874.md#sym-1873894)

Комментарий исходника

```
@brief Perform the actual (potentially multithreaded) ray-tracing.
```

<a id="sym-1873784"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 130 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::operator ()(const tbb::blocked_range<size_t> & range) const
```

[Разбор связанной реализации](symbols-1874.md#sym-1873895)

Комментарий исходника

```
@brief Public method required by tbb::parallel_for.
@warning Never call it directly.
```

<a id="sym-1873785"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::VolumeRender

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 162 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::VolumeRender(const IntersectorT & inter,BaseCamera & camera)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873896)

Комментарий исходника

```
@brief Constructor taking an intersector and a base camera.
```

<a id="sym-1873786"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::VolumeRender

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 165 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::VolumeRender(const VolumeRender & other)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873897)

Комментарий исходника

```
@brief Copy constructor which creates a thread-safe clone
```

<a id="sym-1873787"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::render

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 168 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::render(bool threaded=true) const
```

[Разбор связанной реализации](symbols-1874.md#sym-1873900)

Комментарий исходника

```
@brief Perform the actual (potentially multithreaded) volume rendering.
```

<a id="sym-1873788"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::setCamera

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 171 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::setCamera(BaseCamera & camera)
```

AST · строки 171–171

```
171 Записывает в mCamera значение &camera
```

<a id="sym-1873789"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::setIntersector

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 175 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::setIntersector(const IntersectorT & inter)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873899)

Комментарий исходника

```
@brief Set the intersector that performs the actual
intersection of the rays against the volume.
```

<a id="sym-1873790"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::setLightDir

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 179 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::setLightDir(Real x,Real y,Real z)
```

AST · строки 179–179

```
179 Записывает в mLightDir значение Vec3R(x,y,z).unit()
```

<a id="sym-1873791"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::setLightColor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 182 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::setLightColor(Real r,Real g,Real b)
```

AST · строки 182–182

```
182 Записывает в mLightColor значение Vec3R(r,g,b)
```

<a id="sym-1873792"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::setPrimaryStep

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 185 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::setPrimaryStep(Real primaryStep)
```

Выполняет присваивание mPrimaryStep из primaryStep. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 185–185

```
185 Записывает в mPrimaryStep значение primaryStep
```

<a id="sym-1873793"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::setShadowStep

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 188 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::setShadowStep(Real shadowStep)
```

Выполняет присваивание mShadowStep из shadowStep. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 188–188

```
188 Записывает в mShadowStep значение shadowStep
```

<a id="sym-1873794"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::setScattering

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 191 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::setScattering(Real x,Real y,Real z)
```

AST · строки 191–191

```
191 Записывает в mScattering значение Vec3R(x,y,z)
```

<a id="sym-1873795"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::setAbsorption

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 194 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::setAbsorption(Real x,Real y,Real z)
```

AST · строки 194–194

```
194 Записывает в mAbsorption значение Vec3R(x,y,z)
```

<a id="sym-1873796"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::setLightGain

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 198 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::setLightGain(Real gain)
```

Выполняет присваивание mLightGain из gain. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–198

```
198 Записывает в mLightGain значение gain
```

<a id="sym-1873797"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::setCutOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 201 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::setCutOff(Real cutOff)
```

Выполняет присваивание mCutOff из cutOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 201–201

```
201 Записывает в mCutOff значение cutOff
```

<a id="sym-1873798"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::print

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 207 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::print(std::ostream & os=std::cout,int verboseLevel=1)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873898)

Комментарий исходника

```
@brief Print parameters, statistics, memory usage and other information.
@param os            a stream to which to write textual information
@param verboseLevel  1: print parameters only; 2: include grid
statistics; 3: include memory usage
```

<a id="sym-1873799"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 211 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::operator ()(const tbb::blocked_range<size_t> & range) const
```

[Разбор связанной реализации](symbols-1874.md#sym-1873901)

Комментарий исходника

```
@brief Public method required by tbb::parallel_for.
@warning Never call it directly.
```

<a id="sym-1873800"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Film::RGBA::RGBA

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 235 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Film::RGBA::RGBA()
```

AST · строки 235–235

```
235 Инициализирует — : r(0), g(0), b(0), a(1)
235 Пустое тело функции.
```

<a id="sym-1873801"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Film::RGBA::RGBA

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 236 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Film::RGBA::RGBA(ValueT intensity)
```

AST · строки 236–236

```
236 Инициализирует — : r(intensity), g(intensity), b(intensity), a(1)
236 Пустое тело функции.
```

<a id="sym-1873802"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Film::RGBA::RGBA

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 237 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Film::RGBA::RGBA(ValueT _r,ValueT _g,ValueT _b,ValueT _a=static_cast<ValueT> (1.0))
```

AST · строки 237–239

```
237 Инициализирует — : r(_r), g(_g), b(_b), a(_a)
239 Пустое тело функции.
```

<a id="sym-1873803"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Film::RGBA::RGBA

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 240 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Film::RGBA::RGBA(double _r,double _g,double _b,double _a=1.0)
```

AST · строки 240–245

```
241 Инициализирует — : r(static_cast<ValueT>(_r)) , g(static_cast<ValueT>(_g)) , b(static_cast<ValueT>(_b)) , a(static_cast<ValueT>(_a))
245 Пустое тело функции.
```

<a id="sym-1873804"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Film::RGBA::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 247 · function

```
RGBA openvdb::OPENVDB_VERSION_NAME::tools::Film::RGBA::operator *(ValueT scale) const
```

Возвращает результат RGBA с аргументами r*scale, g*scale, b*scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–247

```
247 Возвращает RGBA(r*scale, g*scale, b*scale)
```

<a id="sym-1873805"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Film::RGBA::operator +

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 248 · function

```
RGBA openvdb::OPENVDB_VERSION_NAME::tools::Film::RGBA::operator +(const RGBA & rhs) const
```

Возвращает результат RGBA с аргументами r+rhs.r, g+rhs.g, b+rhs.b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–248

```
248 Возвращает RGBA(r+rhs.r, g+rhs.g, b+rhs.b)
```

<a id="sym-1873806"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Film::RGBA::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 249 · function

```
RGBA openvdb::OPENVDB_VERSION_NAME::tools::Film::RGBA::operator *(const RGBA & rhs) const
```

Возвращает результат RGBA с аргументами r*rhs.r, g*rhs.g, b*rhs.b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–249

```
249 Возвращает RGBA(r*rhs.r, g*rhs.g, b*rhs.b)
```

<a id="sym-1873807"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Film::RGBA::operator +=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 250 · function

```
RGBA & openvdb::OPENVDB_VERSION_NAME::tools::Film::RGBA::operator +=(const RGBA & rhs)
```

Границы Ctags · строки 250–250

```
250 Обновляет r операцией += с rhs.r
250 Обновляет g операцией += с rhs.g
250 Обновляет b операцией += с rhs.b
250 Обновляет a операцией += с rhs.a
250 Возвращает *this
```

<a id="sym-1873808"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Film::RGBA::over

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 252 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Film::RGBA::over(const RGBA & rhs)
```

AST · строки 252–259

```
254 Объявляет — const float s = rhs.a*(1.0f-a);
255 Записывает в r значение a*r+s*rhs.r
256 Записывает в g значение a*g+s*rhs.g
257 Записывает в b значение a*b+s*rhs.b
258 Записывает в a значение a + s
```

<a id="sym-1873809"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Film::Film

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 265 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Film::Film(size_t width,size_t height)
```

AST · строки 265–268

```
266 Инициализирует — : mWidth(width), mHeight(height), mSize(width*height), mPixels(new RGBA[mSize])
267 Пустое тело функции.
```

<a id="sym-1873810"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Film::Film

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 269 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Film::Film(size_t width,size_t height,const RGBA & bg)
```

AST · строки 269–273

```
270 Инициализирует — : mWidth(width), mHeight(height), mSize(width*height), mPixels(new RGBA[mSize])
272 Вызывает this->fill(bg)
```

<a id="sym-1873811"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Film::pixel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 275 · function

```
const RGBA & openvdb::OPENVDB_VERSION_NAME::tools::Film::pixel(size_t w,size_t h) const
```

Границы Ctags · строки 275–280

```
277 Вызывает OPENVDB_ASSERT(w < mWidth)
278 Вызывает OPENVDB_ASSERT(h < mHeight)
279 Возвращает mPixels[w + h*mWidth]
```

<a id="sym-1873812"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Film::pixel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 282 · function

```
RGBA & openvdb::OPENVDB_VERSION_NAME::tools::Film::pixel(size_t w,size_t h)
```

Границы Ctags · строки 282–287

```
284 Вызывает OPENVDB_ASSERT(w < mWidth)
285 Вызывает OPENVDB_ASSERT(h < mHeight)
286 Возвращает mPixels[w + h*mWidth]
```

<a id="sym-1873813"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Film::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 289 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Film::fill(const RGBA & rgb=RGBA (0))
```

AST · строки 289–289

```
289 Цикл — for (size_t i=0; i<mSize; ++i)
289   Записывает в mPixels[i] значение rgb
```

<a id="sym-1873814"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Film::checkerboard

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 290 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Film::checkerboard(const RGBA & c1=RGBA (0.3f),const RGBA & c2=RGBA (0.6f),size_t size=32)
```

AST · строки 290–298

```
292 Объявляет — RGBA *p = mPixels.get();
293 Цикл — for (size_t j = 0; j < mHeight; ++j)
294   Цикл — for (size_t i = 0; i < mWidth; ++i, ++p)
295     Записывает в *p значение ((i & size) ^ (j & size)) ? c1 : c2
```

<a id="sym-1873815"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Film::convertToBitBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 301 · function

```
std::unique_ptr<Type[]> openvdb::OPENVDB_VERSION_NAME::tools::Film::convertToBitBuffer(const bool alpha=true) const
```

AST · строки 301–317

```
303 Объявляет — const size_t totalSize = mSize * (alpha ? 4 : 3);
304 Объявляет — std::unique_ptr<Type[]> buffer(new Type[totalSize]);
305 Объявляет — Type *q = buffer.get();
306 Объявляет — const RGBA* p = this->pixels();
307 Объявляет — size_t n = mSize;
308 Цикл с условием — while (n--)
309   Записывает в *q++ значение static_cast<Type>(255.0f*(*p).r)
310   Записывает в *q++ значение static_cast<Type>(255.0f*(*p).g)
311   Записывает в *q++ значение static_cast<Type>(255.0f*(*p).b)
312   Если (alpha)
313     Записывает в *q++ значение static_cast<Type>(255.0f*(*p).a)
314   Операция — ++p
316 Возвращает buffer
```

<a id="sym-1873816"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Film::savePPM

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 319 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Film::savePPM(const std::string & fileName)
```

AST · строки 319–335

```
321 Объявляет — std::string name(fileName);
322 Если (name.find_last_of(".") == std::string::npos)
322   Вызывает name.append(".ppm")
324 Объявляет — std::ofstream os(name.c_str(), std::ios_base::binary);
325 Если (!os.is_open())
326   Операция — std::cerr << "Error opening PPM file \"" << name << "\"" << std::endl
327   Завершает вызов без значения
330 Объявляет — auto buf = this->convertToBitBuffer<unsigned char>(/*alpha=*/false);
331 Объявляет — unsigned char* tmp = buf.get();
333 Операция — os << "P6\n" << mWidth << " " << mHeight << "\n255\n"
334 Вызывает os.write(reinterpret_cast<const char*>(&(*tmp)), 3 * mSize * sizeof(unsigned char))
```

<a id="sym-1873817"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Film::width

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 337 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::Film::width() const
```

AST · строки 337–337

```
337 Возвращает mWidth
```

<a id="sym-1873818"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Film::height

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 338 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::Film::height() const
```

AST · строки 338–338

```
338 Возвращает mHeight
```

<a id="sym-1873819"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Film::numPixels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 339 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::Film::numPixels() const
```

AST · строки 339–339

```
339 Возвращает mSize
```

<a id="sym-1873820"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Film::pixels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 340 · function

```
const RGBA * openvdb::OPENVDB_VERSION_NAME::tools::Film::pixels() const
```

Возвращает результат mPixels.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–340

```
340 Возвращает mPixels.get()
```

<a id="sym-1873821"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BaseCamera::BaseCamera

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 354 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::BaseCamera::BaseCamera(Film & film,const Vec3R & rotation,const Vec3R & translation,double frameWidth,double nearPlane,double farPlane)
```

AST · строки 354–366

```
356 Инициализирует — : mFilm(&film) , mScaleWidth(frameWidth) , mScaleHeight(frameWidth * double(film.height()) / double(film.width()))
360 Вызывает OPENVDB_ASSERT(nearPlane > 0 && farPlane > nearPlane)
361 Вызывает mScreenToWorld.accumPostRotation(math::X_AXIS, rotation[0] * math::pi<double>() / 180.0)
362 Вызывает mScreenToWorld.accumPostRotation(math::Y_AXIS, rotation[1] * math::pi<double>() / 180.0)
363 Вызывает mScreenToWorld.accumPostRotation(math::Z_AXIS, rotation[2] * math::pi<double>() / 180.0)
364 Вызывает mScreenToWorld.accumPostTranslation(translation)
365 Вызывает this->initRay(nearPlane, farPlane)
```

<a id="sym-1873822"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BaseCamera::~BaseCamera

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 368 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::BaseCamera::~BaseCamera()
```

AST · строки 368–368

```
368 Пустое тело функции.
```

<a id="sym-1873823"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BaseCamera::pixel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 370 · function

```
Film::RGBA & openvdb::OPENVDB_VERSION_NAME::tools::BaseCamera::pixel(size_t i,size_t j)
```

Возвращает результат mFilm->pixel с аргументами i, j. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 370–370

```
370 Возвращает mFilm->pixel(i, j)
```

<a id="sym-1873824"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BaseCamera::width

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 372 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::BaseCamera::width() const
```

Возвращает результат mFilm->width без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–372

```
372 Возвращает mFilm->width()
```

<a id="sym-1873825"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BaseCamera::height

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 373 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::BaseCamera::height() const
```

Возвращает результат mFilm->height без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–373

```
373 Возвращает mFilm->height()
```

<a id="sym-1873826"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BaseCamera::lookAt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 379 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::BaseCamera::lookAt(const Vec3R & xyz,const Vec3R & up=Vec3R (0.0,1.0,0.0))
```

AST · строки 379–389

```
381 Объявляет — const Vec3R orig = mScreenToWorld.applyMap(Vec3R(0.0));
382 Объявляет — const Vec3R dir = orig - xyz;
383 Защищённый блок — try
384   Объявляет — Mat4d xform = math::aim<Mat4d>(dir, up);
385   Вызывает xform.postTranslate(orig)
386   Записывает в mScreenToWorld значение math::AffineMap(xform)
387   Вызывает this->initRay(mRay.t0(), mRay.t1())
388   Обработчик исключения — catch (...)
```

<a id="sym-1873827"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BaseCamera::rasterToScreen

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 391 · function

```
Vec3R openvdb::OPENVDB_VERSION_NAME::tools::BaseCamera::rasterToScreen(double i,double j,double z) const
```

AST · строки 391–395

```
393 Возвращает Vec3R( (2 * i / double(mFilm->width()) - 1) * mScaleWidth, (1 - 2 * j / double(mFilm->height())) * mScaleHeight, z )
```

<a id="sym-1873828"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BaseCamera::getRay

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 400 · prototype

```
math::Ray<double> openvdb::OPENVDB_VERSION_NAME::tools::BaseCamera::getRay(size_t i,size_t j,double iOffset=0.5,double jOffset=0.5) const
```

Явное объявление · строки 400–400

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1873829"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BaseCamera::initRay

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 404 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::BaseCamera::initRay(double t0,double t1)
```

AST · строки 404–409

```
406 Вызывает mRay.setTimes(t0, t1)
407 Вызывает mRay.setEye(mScreenToWorld.applyMap(Vec3R(0.0)))
408 Вызывает mRay.setDir(mScreenToWorld.applyJacobian(Vec3R(0.0, 0.0, -1.0)))
```

<a id="sym-1873830"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PerspectiveCamera::PerspectiveCamera

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 436 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::PerspectiveCamera::PerspectiveCamera(Film & film,const Vec3R & rotation=Vec3R (0.0),const Vec3R & translation=Vec3R (0.0),double focalLength=50.0,double aperture=41.2136,double nearPlane=1e-3,double farPlane=std::numeric_limits<double>::max ())
```

AST · строки 436–445

```
443 Инициализирует — : BaseCamera(film, rotation, translation, 0.5*aperture/focalLength, nearPlane, farPlane)
444 Пустое тело функции.
```

<a id="sym-1873831"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PerspectiveCamera::~PerspectiveCamera

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 447 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::PerspectiveCamera::~PerspectiveCamera()
```

Явное объявление · строки 447–447

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1873832"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PerspectiveCamera::getRay

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 452 · function

```
math::Ray<double> openvdb::OPENVDB_VERSION_NAME::tools::PerspectiveCamera::getRay(size_t i,size_t j,double iOffset=0.5,double jOffset=0.5) const
```

AST · строки 452–462

```
455 Объявляет — math::Ray<double> ray(mRay);
456 Объявляет — Vec3R dir = BaseCamera::rasterToScreen(Real(i) + iOffset, Real(j) + jOffset, -1.0);
457 Записывает в dir значение BaseCamera::mScreenToWorld.applyJacobian(dir)
458 Вызывает dir.normalize()
459 Вызывает ray.scaleTimes(1.0/dir.dot(ray.dir()))
460 Вызывает ray.setDir(dir)
461 Возвращает ray
```

<a id="sym-1873833"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PerspectiveCamera::focalLengthToFieldOfView

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 466 · function

```
double openvdb::OPENVDB_VERSION_NAME::tools::PerspectiveCamera::focalLengthToFieldOfView(double length,double aperture)
```

AST · строки 466–469

```
468 Возвращает 360.0 / math::pi<double>() * atan(aperture/(2.0*length))
```

<a id="sym-1873834"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PerspectiveCamera::fieldOfViewToFocalLength

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 472 · function

```
double openvdb::OPENVDB_VERSION_NAME::tools::PerspectiveCamera::fieldOfViewToFocalLength(double fov,double aperture)
```

AST · строки 472–475

```
474 Возвращает aperture/(2.0*(tan(fov * math::pi<double>() / 360.0)))
```

<a id="sym-1873835"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::OrthographicCamera::OrthographicCamera

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 494 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::OrthographicCamera::OrthographicCamera(Film & film,const Vec3R & rotation=Vec3R (0.0),const Vec3R & translation=Vec3R (0.0),double frameWidth=1.0,double nearPlane=1e-3,double farPlane=std::numeric_limits<double>::max ())
```

AST · строки 494–502

```
500 Инициализирует — : BaseCamera(film, rotation, translation, 0.5*frameWidth, nearPlane, farPlane)
501 Пустое тело функции.
```

<a id="sym-1873836"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::OrthographicCamera::~OrthographicCamera

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 503 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::OrthographicCamera::~OrthographicCamera()
```

Явное объявление · строки 503–503

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1873837"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::OrthographicCamera::getRay

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 505 · function

```
math::Ray<double> openvdb::OPENVDB_VERSION_NAME::tools::OrthographicCamera::getRay(size_t i,size_t j,double iOffset=0.5,double jOffset=0.5) const
```

AST · строки 505–512

```
508 Объявляет — math::Ray<double> ray(mRay);
509 Объявляет — Vec3R eye = BaseCamera::rasterToScreen(Real(i) + iOffset, Real(j) + jOffset, 0.0);
510 Вызывает ray.setEye(BaseCamera::mScreenToWorld.applyMap(eye))
511 Возвращает ray
```

<a id="sym-1873838"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BaseShader::BaseShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 524 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::BaseShader::BaseShader()
```

AST · строки 524–524

```
524 Пустое тело функции.
```

<a id="sym-1873839"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BaseShader::BaseShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 525 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::BaseShader::BaseShader(const BaseShader &)
```

Явное объявление · строки 525–525

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1873840"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BaseShader::~BaseShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 526 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::BaseShader::~BaseShader()
```

Явное объявление · строки 526–526

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1873841"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BaseShader::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 531 · prototype

```
Film::RGBA openvdb::OPENVDB_VERSION_NAME::tools::BaseShader::operator ()(const Vec3R & xyz,const Vec3R & nml,const Vec3R & dir) const
```

Явное объявление · строки 531–531

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1873842"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::BaseShader::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 532 · prototype

```
BaseShader * openvdb::OPENVDB_VERSION_NAME::tools::BaseShader::copy() const
```

Явное объявление · строки 532–532

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1873843"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MatteShader::MatteShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 547 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::MatteShader::MatteShader(const GridT & grid)
```

AST · строки 547–547

```
547 Инициализирует — : mAcc(grid.getAccessor()), mXform(&grid.transform())
547 Пустое тело функции.
```

<a id="sym-1873844"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MatteShader::MatteShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 548 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::MatteShader::MatteShader(const MatteShader &)
```

Явное объявление · строки 548–548

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1873845"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MatteShader::~MatteShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 549 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::MatteShader::~MatteShader()
```

Явное объявление · строки 549–549

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1873846"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MatteShader::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 550 · function

```
Film::RGBA openvdb::OPENVDB_VERSION_NAME::tools::MatteShader::operator ()(const Vec3R & xyz,const Vec3R &,const Vec3R &) const
```

AST · строки 550–555

```
552 Объявляет — typename GridT::ValueType v = zeroVal<typename GridT::ValueType>();
553 Вызывает SamplerType::sample(mAcc, mXform->worldToIndex(xyz), v)
554 Возвращает Film::RGBA(v[0], v[1], v[2])
```

<a id="sym-1873847"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MatteShader::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 556 · function

```
BaseShader * openvdb::OPENVDB_VERSION_NAME::tools::MatteShader::copy() const
```

AST · строки 556–556

```
556 Возвращает new MatteShader<GridT, SamplerType>(*this)
```

<a id="sym-1873848"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MatteShader::MatteShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 568 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::MatteShader::MatteShader(const Film::RGBA & c=Film::RGBA (1.0f))
```

AST · строки 568–568

```
568 Инициализирует — : mRGBA(c)
568 Пустое тело функции.
```

<a id="sym-1873849"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MatteShader::MatteShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 569 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::MatteShader::MatteShader(const MatteShader &)
```

Явное объявление · строки 569–569

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1873850"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MatteShader::~MatteShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 570 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::MatteShader::~MatteShader()
```

Явное объявление · строки 570–570

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1873851"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MatteShader::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 571 · function

```
Film::RGBA openvdb::OPENVDB_VERSION_NAME::tools::MatteShader::operator ()(const Vec3R &,const Vec3R &,const Vec3R &) const
```

AST · строки 571–574

```
573 Возвращает mRGBA
```

<a id="sym-1873852"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::MatteShader::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 575 · function

```
BaseShader * openvdb::OPENVDB_VERSION_NAME::tools::MatteShader::copy() const
```

AST · строки 575–575

```
575 Возвращает new MatteShader<Film::RGBA, SamplerType>(*this)
```

<a id="sym-1873853"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::NormalShader::NormalShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 594 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::NormalShader::NormalShader(const GridT & grid)
```

AST · строки 594–594

```
594 Инициализирует — : mAcc(grid.getAccessor()), mXform(&grid.transform())
594 Пустое тело функции.
```

<a id="sym-1873854"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::NormalShader::NormalShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 595 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::NormalShader::NormalShader(const NormalShader &)
```

Явное объявление · строки 595–595

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1873855"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::NormalShader::~NormalShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 596 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::NormalShader::~NormalShader()
```

Явное объявление · строки 596–596

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1873856"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::NormalShader::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 597 · function

```
Film::RGBA openvdb::OPENVDB_VERSION_NAME::tools::NormalShader::operator ()(const Vec3R & xyz,const Vec3R & normal,const Vec3R &) const
```

AST · строки 597–602

```
599 Объявляет — typename GridT::ValueType v = zeroVal<typename GridT::ValueType>();
600 Вызывает SamplerType::sample(mAcc, mXform->worldToIndex(xyz), v)
601 Возвращает Film::RGBA(v[0]*(normal[0]+1.0), v[1]*(normal[1]+1.0), v[2]*(normal[2]+1.0))
```

<a id="sym-1873857"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::NormalShader::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 603 · function

```
BaseShader * openvdb::OPENVDB_VERSION_NAME::tools::NormalShader::copy() const
```

AST · строки 603–603

```
603 Возвращает new NormalShader<GridT, SamplerType>(*this)
```

<a id="sym-1873858"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::NormalShader::NormalShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 615 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::NormalShader::NormalShader(const Film::RGBA & c=Film::RGBA (1.0f))
```

AST · строки 615–615

```
615 Инициализирует — : mRGBA(c*0.5f)
615 Пустое тело функции.
```

<a id="sym-1873859"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::NormalShader::NormalShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 616 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::NormalShader::NormalShader(const NormalShader &)
```

Явное объявление · строки 616–616

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1873860"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::NormalShader::~NormalShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 617 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::NormalShader::~NormalShader()
```

Явное объявление · строки 617–617

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1873861"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::NormalShader::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 618 · function

```
Film::RGBA openvdb::OPENVDB_VERSION_NAME::tools::NormalShader::operator ()(const Vec3R &,const Vec3R & normal,const Vec3R &) const
```

AST · строки 618–621

```
620 Возвращает mRGBA * Film::RGBA(normal[0] + 1.0, normal[1] + 1.0, normal[2] + 1.0)
```

<a id="sym-1873862"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::NormalShader::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 622 · function

```
BaseShader * openvdb::OPENVDB_VERSION_NAME::tools::NormalShader::copy() const
```

AST · строки 622–622

```
622 Возвращает new NormalShader<Film::RGBA, SamplerType>(*this)
```

<a id="sym-1873863"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PositionShader::PositionShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 641 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::PositionShader::PositionShader(const math::BBox<Vec3R> & bbox,const GridT & grid)
```

AST · строки 641–647

```
642 Инициализирует — : mMin(bbox.min()) , mInvDim(1.0/bbox.extents()) , mAcc(grid.getAccessor()) , mXform(&grid.transform())
646 Пустое тело функции.
```

<a id="sym-1873864"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PositionShader::PositionShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 648 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::PositionShader::PositionShader(const PositionShader &)
```

Явное объявление · строки 648–648

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1873865"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PositionShader::~PositionShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 649 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::PositionShader::~PositionShader()
```

Явное объявление · строки 649–649

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1873866"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PositionShader::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 650 · function

```
Film::RGBA openvdb::OPENVDB_VERSION_NAME::tools::PositionShader::operator ()(const Vec3R & xyz,const Vec3R &,const Vec3R &) const
```

AST · строки 650–656

```
652 Объявляет — typename GridT::ValueType v = zeroVal<typename GridT::ValueType>();
653 Вызывает SamplerType::sample(mAcc, mXform->worldToIndex(xyz), v)
654 Объявляет — const Vec3R rgb = (xyz - mMin) * mInvDim;
655 Возвращает Film::RGBA(v[0],v[1],v[2]) * Film::RGBA(rgb[0], rgb[1], rgb[2])
```

<a id="sym-1873867"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PositionShader::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 657 · function

```
BaseShader * openvdb::OPENVDB_VERSION_NAME::tools::PositionShader::copy() const
```

AST · строки 657–657

```
657 Возвращает new PositionShader<GridT, SamplerType>(*this)
```

<a id="sym-1873868"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PositionShader::PositionShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 670 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::PositionShader::PositionShader(const math::BBox<Vec3R> & bbox,const Film::RGBA & c=Film::RGBA (1.0f))
```

AST · строки 670–671

```
671 Инициализирует — : mMin(bbox.min()), mInvDim(1.0/bbox.extents()), mRGBA(c)
671 Пустое тело функции.
```

<a id="sym-1873869"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PositionShader::PositionShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 672 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::PositionShader::PositionShader(const PositionShader &)
```

Явное объявление · строки 672–672

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1873870"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PositionShader::~PositionShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 673 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::PositionShader::~PositionShader()
```

Явное объявление · строки 673–673

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1873871"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PositionShader::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 674 · function

```
Film::RGBA openvdb::OPENVDB_VERSION_NAME::tools::PositionShader::operator ()(const Vec3R & xyz,const Vec3R &,const Vec3R &) const
```

AST · строки 674–678

```
676 Объявляет — const Vec3R rgb = (xyz - mMin)*mInvDim;
677 Возвращает mRGBA*Film::RGBA(rgb[0], rgb[1], rgb[2])
```

<a id="sym-1873872"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::PositionShader::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 679 · function

```
BaseShader * openvdb::OPENVDB_VERSION_NAME::tools::PositionShader::copy() const
```

AST · строки 679–679

```
679 Возвращает new PositionShader<Film::RGBA, SamplerType>(*this)
```

<a id="sym-1873873"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DiffuseShader::DiffuseShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 701 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::DiffuseShader::DiffuseShader(const GridT & grid)
```

AST · строки 701–701

```
701 Инициализирует — : mAcc(grid.getAccessor()), mXform(&grid.transform())
701 Пустое тело функции.
```

<a id="sym-1873874"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DiffuseShader::DiffuseShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 702 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::DiffuseShader::DiffuseShader(const DiffuseShader &)
```

Явное объявление · строки 702–702

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1873875"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DiffuseShader::~DiffuseShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 703 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::DiffuseShader::~DiffuseShader()
```

Явное объявление · строки 703–703

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1873876"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DiffuseShader::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 704 · function

```
Film::RGBA openvdb::OPENVDB_VERSION_NAME::tools::DiffuseShader::operator ()(const Vec3R & xyz,const Vec3R & normal,const Vec3R & rayDir) const
```

AST · строки 704–712

```
706 Объявляет — typename GridT::ValueType v = zeroVal<typename GridT::ValueType>();
707 Вызывает SamplerType::sample(mAcc, mXform->worldToIndex(xyz), v)
710 Возвращает Film::RGBA(v[0],v[1],v[2]) * static_cast<Film::RGBA::ValueT>(math::Abs(normal.dot(rayDir)))
```

<a id="sym-1873877"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DiffuseShader::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 713 · function

```
BaseShader * openvdb::OPENVDB_VERSION_NAME::tools::DiffuseShader::copy() const
```

AST · строки 713–713

```
713 Возвращает new DiffuseShader<GridT, SamplerType>(*this)
```

<a id="sym-1873878"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DiffuseShader::DiffuseShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 725 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::DiffuseShader::DiffuseShader(const Film::RGBA & d=Film::RGBA (1.0f))
```

AST · строки 725–725

```
725 Инициализирует — : mRGBA(d)
725 Пустое тело функции.
```

<a id="sym-1873879"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DiffuseShader::DiffuseShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 726 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::DiffuseShader::DiffuseShader(const DiffuseShader &)
```

Явное объявление · строки 726–726

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1873880"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DiffuseShader::~DiffuseShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 727 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::DiffuseShader::~DiffuseShader()
```

Явное объявление · строки 727–727

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1873881"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DiffuseShader::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 728 · function

```
Film::RGBA openvdb::OPENVDB_VERSION_NAME::tools::DiffuseShader::operator ()(const Vec3R &,const Vec3R & normal,const Vec3R & rayDir) const
```

AST · строки 728–740

```
739 Возвращает mRGBA * static_cast<Film::RGBA::ValueT>(math::Abs(normal.dot(rayDir)))
```

<a id="sym-1873882"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DiffuseShader::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 741 · function

```
BaseShader * openvdb::OPENVDB_VERSION_NAME::tools::DiffuseShader::copy() const
```

AST · строки 741–741

```
741 Возвращает new DiffuseShader<Film::RGBA, SamplerType>(*this)
```

<a id="sym-1873883"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::rayTrace

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 751 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::rayTrace(const GridT & grid,const BaseShader & shader,BaseCamera & camera,size_t pixelSamples,unsigned int seed,bool threaded)
```

AST · строки 751–761

```
758 Объявляет — LevelSetRayTracer<GridT, tools::LevelSetRayIntersector<GridT> > tracer(grid, shader, camera, pixelSamples, seed);
760 Вызывает tracer.render(threaded)
```

<a id="sym-1873884"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::rayTrace

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 765 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::rayTrace(const GridT &,const IntersectorT & inter,const BaseShader & shader,BaseCamera & camera,size_t pixelSamples,unsigned int seed,bool threaded)
```

AST · строки 765–775

```
773 Объявляет — LevelSetRayTracer<GridT, IntersectorT> tracer(inter, shader, camera, pixelSamples, seed);
774 Вызывает tracer.render(threaded)
```

<a id="sym-1873885"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::LevelSetRayTracer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 783 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::LevelSetRayTracer(const GridT & grid,const BaseShader & shader,BaseCamera & camera,size_t pixelSamples,unsigned int seed)
```

AST · строки 783–795

```
788 Инициализирует — : mIsMaster(true), mRand(nullptr), mInter(grid), mShader(shader.copy()), mCamera(&camera)
794 Вызывает this->setPixelSamples(pixelSamples, seed)
```

<a id="sym-1873886"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::LevelSetRayTracer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 799 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::LevelSetRayTracer(const IntersectorT & inter,const BaseShader & shader,BaseCamera & camera,size_t pixelSamples,unsigned int seed)
```

AST · строки 799–811

```
804 Инициализирует — : mIsMaster(true), mRand(nullptr), mInter(inter), mShader(shader.copy()), mCamera(&camera)
810 Вызывает this->setPixelSamples(pixelSamples, seed)
```

<a id="sym-1873887"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::LevelSetRayTracer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 815 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::LevelSetRayTracer(const LevelSetRayTracer & other)
```

AST · строки 815–823

```
815 Инициализирует — : mIsMaster(false), mRand(other.mRand), mInter(other.mInter), mShader(other.mShader->copy()), mCamera(other.mCamera), mSubPixels(other.mSubPixels)
822 Пустое тело функции.
```

<a id="sym-1873888"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::~LevelSetRayTracer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 827 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::~LevelSetRayTracer()
```

AST · строки 827–830

```
829 Если (mIsMaster)
829   Операция — delete [] mRand
```

<a id="sym-1873889"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::setGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 834 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::setGrid(const GridT & grid)
```

AST · строки 834–838

```
836 Вызывает OPENVDB_ASSERT(mIsMaster)
837 Записывает в mInter значение IntersectorT(grid)
```

<a id="sym-1873890"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::setIntersector

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 842 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::setIntersector(const IntersectorT & inter)
```

AST · строки 842–846

```
844 Вызывает OPENVDB_ASSERT(mIsMaster)
845 Записывает в mInter значение inter
```

<a id="sym-1873891"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::setShader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 850 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::setShader(const BaseShader & shader)
```

AST · строки 850–854

```
852 Вызывает OPENVDB_ASSERT(mIsMaster)
853 Вызывает mShader.reset(shader.copy())
```

<a id="sym-1873892"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::setCamera

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 858 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::setCamera(BaseCamera & camera)
```

AST · строки 858–862

```
860 Вызывает OPENVDB_ASSERT(mIsMaster)
861 Записывает в mCamera значение &camera
```

<a id="sym-1873893"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::setPixelSamples

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 866 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::setPixelSamples(size_t pixelSamples,unsigned int seed)
```

AST · строки 866–881

```
868 Вызывает OPENVDB_ASSERT(mIsMaster)
869 Если (pixelSamples == 0)
870   Вызывает OPENVDB_THROW(ValueError, "pixelSamples must be larger than zero!")
872 Записывает в mSubPixels значение pixelSamples - 1
873 Операция — delete [] mRand
874 Если (mSubPixels > 0)
875   Записывает в mRand значение new double[16]
876   Объявляет — math::Rand01<double> rand(seed);
877   Цикл — for (size_t i=0; i<16; ++i)
877     Записывает в mRand[i] значение rand()
878 Иначе
879   Записывает в mRand значение nullptr
```

<a id="sym-1873894"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::render

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 885 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::render(bool threaded) const
```

AST · строки 885–889

```
887 Объявляет — tbb::blocked_range<size_t> range(0, mCamera->height());
888 Операция — threaded ? tbb::parallel_for(range, *this) : (*this)(range)
```

<a id="sym-1873895"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 893 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::LevelSetRayTracer::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 893–910

```
895 Объявляет — const BaseShader& shader = *mShader;
896 Объявляет — Vec3Type xyz, nml;
897 Объявляет — const float frac = 1.0f / (1.0f + float(mSubPixels));
898 Цикл — for (size_t j=range.begin(), n=0, je = range.end(); j<je; ++j)
899   Цикл — for (size_t i=0, ie = mCamera->width(); i<ie; ++i)
900     Объявляет — Film::RGBA& bg = mCamera->pixel(i,j);
901     Объявляет — RayType ray = mCamera->getRay(i, j);
902     Объявляет — Film::RGBA c = mInter.intersectsWS(ray, xyz, nml) ? shader(xyz, nml, ray.dir()) : bg;
903     Цикл — for (size_t k=0; k<mSubPixels; ++k, n +=2 )
904       Записывает в ray значение mCamera->getRay(i, j, mRand[n & 15], mRand[(n+1) & 15])
905       Обновляет c операцией += с mInter.intersectsWS(ray, xyz, nml) ? shader(xyz, nml, ray.dir()) : bg
907     Записывает в bg значение c*frac
```

<a id="sym-1873896"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::VolumeRender

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 916 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::VolumeRender(const IntersectorT & inter,BaseCamera & camera)
```

AST · строки 916–930

```
917 Инициализирует — : mAccessor(inter.grid().getConstAccessor()) , mCamera(&camera) , mPrimary(new IntersectorT(inter)) , mShadow(new IntersectorT(inter)) , mPrimaryStep(1.0) , mShadowStep(3.0) , mCutOff(0.005) , mLightGain(0.2) , mLightDir(Vec3R(0.3, 0.3, 0).unit()) , mLightColor(0.7, 0.7, 0.7) , mAbsorption(0.1) , mScattering(1.5)
929 Пустое тело функции.
```

<a id="sym-1873897"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::VolumeRender

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 934 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::VolumeRender(const VolumeRender & other)
```

AST · строки 934–948

```
935 Инициализирует — : mAccessor(other.mAccessor) , mCamera(other.mCamera) , mPrimary(new IntersectorT(*(other.mPrimary))) , mShadow(new IntersectorT(*(other.mShadow))) , mPrimaryStep(other.mPrimaryStep) , mShadowStep(other.mShadowStep) , mCutOff(other.mCutOff) , mLightGain(other.mLightGain) , mLightDir(other.mLightDir) , mLightColor(other.mLightColor) , mAbsorption(other.mAbsorption) , mScattering(other.mScattering)
947 Пустое тело функции.
```

<a id="sym-1873898"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::print

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 952 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::print(std::ostream & os,int verboseLevel)
```

AST · строки 952–965

```
954 Если (verboseLevel>0)
955   Операция — os << "\nPrimary step: " << mPrimaryStep << "\nShadow step: " << mShadowStep << "\nCutoff: " << mCutOff << "\nLightGain: " << mLightGain << "\nLightDir: " << mLightDir << "\nLightColor: " << mLightColor << "\nAbsorption: " << mAbsorption << "\nScattering: " << mScattering << std::endl
964 Вызывает mPrimary->print(os, verboseLevel)
```

<a id="sym-1873899"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::setIntersector

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 969 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::setIntersector(const IntersectorT & inter)
```

AST · строки 969–973

```
971 Вызывает mPrimary.reset(new IntersectorT(inter))
972 Вызывает mShadow.reset( new IntersectorT(inter))
```

<a id="sym-1873900"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::render

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 977 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::render(bool threaded) const
```

AST · строки 977–981

```
979 Объявляет — tbb::blocked_range<size_t> range(0, mCamera->height());
980 Операция — threaded ? tbb::parallel_for(range, *this) : (*this)(range)
```

<a id="sym-1873901"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 985 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::VolumeRender::operator ()(const tbb::blocked_range<size_t> & range) const
```

Текст тела в диапазоне Ctags · строки 985–1062

```
987 Строка реализации — SamplerType sampler(mAccessor, mShadow->grid().transform());//light-weight wrapper
990 Строка реализации — const Vec3R extinction = -mScattering-mAbsorption, One(1.0);
991 Строка реализации — const Vec3R albedo = mLightColor*mScattering/(mScattering+mAbsorption);//single scattering
992 Строка реализации — const Real sGain = mLightGain;//in-scattering along shadow ray
993 Строка реализации — const Real pStep = mPrimaryStep;//Integration step along primary ray in voxel units
994 Строка реализации — const Real sStep = mShadowStep;//Integration step along shadow ray in voxel units
995 Строка реализации — const Real cutoff = mCutOff;//Cutoff for density and transmittance
1002 Директива препроцессора — #define USE_HITS
1003 Директива препроцессора — #ifdef USE_HITS
1004 Строка реализации — std::vector<typename RayType::TimeSpan> pTS, sTS;
1006 Директива препроцессора — #endif
1008 Строка реализации — RayType sRay(Vec3R(0), mLightDir);//Shadow ray
1009 Цикл — for (size_t j=range.begin(), je = range.end(); j<je; ++j) {
1010 Цикл — for (size_t i=0, ie = mCamera->width(); i<ie; ++i) {
1011 Строка реализации — Film::RGBA& bg = mCamera->pixel(i, j);
1012 Строка реализации — bg.a = bg.r = bg.g = bg.b = 0;
1013 Строка реализации — RayType pRay = mCamera->getRay(i, j);// Primary ray
1014 Условие в исходнике — if( !mPrimary->setWorldRay(pRay)) continue;
1015 Строка реализации — Vec3R pTrans(1.0), pLumi(0.0);
1016 Директива препроцессора — #ifndef USE_HITS
1017 Строка реализации — Real pT0, pT1;
1018 Условие цикла — while (mPrimary->march(pT0, pT1)) {
1019 Цикл — for (Real pT = pStep*ceil(pT0/pStep); pT <= pT1; pT += pStep) {
1020 Директива препроцессора — #else
1021 Строка реализации — mPrimary->hits(pTS);
1022 Цикл — for (size_t k=0; k<pTS.size(); ++k) {
1023 Строка реализации — Real pT = pStep*ceil(pTS[k].t0/pStep), pT1=pTS[k].t1;
1024 Цикл — for (; pT <= pT1; pT += pStep) {
1025 Директива препроцессора — #endif
1026 Строка реализации — Vec3R pPos = mPrimary->getWorldPos(pT);
1027 Строка реализации — const Real density = sampler.wsSample(pPos);
1028 Условие в исходнике — if (density < cutoff) continue;
1029 Строка реализации — const Vec3R dT = math::Exp(extinction * density * pStep);
1030 Строка реализации — Vec3R sTrans(1.0);
1031 Строка реализации — sRay.setEye(pPos);
1032 Условие в исходнике — if( !mShadow->setWorldRay(sRay)) continue;
1033 Директива препроцессора — #ifndef USE_HITS
1034 Строка реализации — Real sT0, sT1;
1035 Условие цикла — while (mShadow->march(sT0, sT1)) {
1036 Цикл — for (Real sT = sStep*ceil(sT0/sStep); sT <= sT1; sT+= sStep) {
1037 Директива препроцессора — #else
1038 Строка реализации — mShadow->hits(sTS);
1039 Цикл — for (size_t l=0; l<sTS.size(); ++l) {
1040 Строка реализации — Real sT = sStep*ceil(sTS[l].t0/sStep), sT1=sTS[l].t1;
1041 Цикл — for (; sT <= sT1; sT+= sStep) {
1042 Директива препроцессора — #endif
1043 Строка реализации — const Real d = sampler.wsSample(mShadow->getWorldPos(sT));
1044 Условие в исходнике — if (d < cutoff) continue;
1045 Строка реализации — sTrans *= math::Exp(extinction * d * sStep/(1.0+sT*sGain));
1046 Условие в исходнике — if (sTrans.lengthSqr()<cutoff) goto Luminance;//Terminate sRay
1047 Строка реализации — }//Integration over shadow segment
1048 Строка реализации — }// Shadow ray march
1049 Строка реализации — Luminance:
1050 Строка реализации — pLumi += albedo * sTrans * pTrans * (One-dT);
1051 Строка реализации — pTrans *= dT;
1052 Условие в исходнике — if (pTrans.lengthSqr()<cutoff) goto Pixel;  // Terminate Ray
1053 Строка реализации — }//Integration over primary segment
1054 Строка реализации — }// Primary ray march
1055 Строка реализации — Pixel:
1056 Строка реализации — bg.r = static_cast<Film::RGBA::ValueT>(pLumi[0]);
1057 Строка реализации — bg.g = static_cast<Film::RGBA::ValueT>(pLumi[1]);
1058 Строка реализации — bg.b = static_cast<Film::RGBA::ValueT>(pLumi[2]);
1059 Строка реализации — bg.a = static_cast<Film::RGBA::ValueT>(1.0f - pTrans.sum()/3.0f);
1060 Строка реализации — }//Horizontal pixel scan
1061 Строка реализации — }//Vertical pixel scan
```

<a id="sym-1873902"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::OPENVDB_REAL_TREE_INSTANTIATE

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/RayTracer.h, строка 1083 · prototype

```
_FUNCTION openvdb::OPENVDB_VERSION_NAME::tools::OPENVDB_REAL_TREE_INSTANTIATE(_FUNCTION)
```

[Одноимённые определения макроса](macros.md#macro-1611)

<a id="sym-1873903"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::signedFloodFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/SignedFloodFill.h, строка 45 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::signedFloodFill(TreeOrLeafManagerT & tree,bool threaded=true,size_t grainSize=1,Index minLevel=0)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873913)

<a id="sym-1873904"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::signedFloodFillWithValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/SignedFloodFill.h, строка 69 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::signedFloodFillWithValues(TreeOrLeafManagerT & tree,const typename TreeOrLeafManagerT::ValueType & outsideWidth,const typename TreeOrLeafManagerT::ValueType & insideWidth,bool threaded=true,size_t grainSize=1,Index minLevel=0)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873912)

<a id="sym-1873905"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SignedFloodFillOp::SignedFloodFillOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/SignedFloodFill.h, строка 91 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::SignedFloodFillOp::SignedFloodFillOp(const TreeOrLeafManagerT & tree,Index minLevel=0)
```

AST · строки 91–96

```
92 Инициализирует — : mOutside(ValueT(math::Abs(tree.background()))) , mInside(ValueT(math::negative(mOutside))) , mMinLevel(minLevel)
95 Пустое тело функции.
```

<a id="sym-1873906"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SignedFloodFillOp::SignedFloodFillOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/SignedFloodFill.h, строка 98 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::SignedFloodFillOp::SignedFloodFillOp(ValueT outsideValue,ValueT insideValue,Index minLevel=0)
```

AST · строки 98–103

```
99 Инициализирует — : mOutside(ValueT(math::Abs(outsideValue))) , mInside(ValueT(math::negative(math::Abs(insideValue)))) , mMinLevel(minLevel)
102 Пустое тело функции.
```

<a id="sym-1873907"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SignedFloodFillOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/SignedFloodFill.h, строка 106 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::SignedFloodFillOp::operator ()(LeafT & leaf) const
```

AST · строки 106–141

```
108 Если (LeafT::LEVEL < mMinLevel)
108   Завершает вызов без значения
110 Если (!leaf.allocate())
110   Завершает вызов без значения
112 Объявляет — const typename LeafT::NodeMaskType& valueMask = leaf.getValueMask();
114 Объявляет — typename LeafT::ValueType* buffer = const_cast<typename LeafT::ValueType*>(&(leaf.getFirstValue()));
117 Объявляет — const Index first = valueMask.findFirstOn();
118 Если (first < LeafT::SIZE)
119   Объявляет — bool xInside = buffer[first]<0, yInside = xInside, zInside = xInside;
120   Цикл — for (Index x = 0; x != (1 << LeafT::LOG2DIM); ++x)
121     Объявляет — const Index x00 = x << (2 * LeafT::LOG2DIM);
122     Если (valueMask.isOn(x00))
122       Записывает в xInside значение buffer[x00] < 0
123     Записывает в yInside значение xInside
124     Цикл — for (Index y = 0; y != (1 << LeafT::LOG2DIM); ++y)
125       Объявляет — const Index xy0 = x00 + (y << LeafT::LOG2DIM);
126       Если (valueMask.isOn(xy0))
126         Записывает в yInside значение buffer[xy0] < 0
127       Записывает в zInside значение yInside
128       Цикл — for (Index z = 0; z != (1 << LeafT::LOG2DIM); ++z)
129         Объявляет — const Index xyz = xy0 + z;
130         Если (valueMask.isOn(xyz))
131           Записывает в zInside значение buffer[xyz] < 0
132         Иначе
133           Записывает в buffer[xyz] значение zInside ? mInside : mOutside
138 Иначе
139   Вызывает leaf.fill(buffer[0] < 0 ? mInside : mOutside)
```

<a id="sym-1873908"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SignedFloodFillOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/SignedFloodFill.h, строка 145 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::SignedFloodFillOp::operator ()(NodeT & node) const
```

AST · строки 145–179

```
147 Если (NodeT::LEVEL < mMinLevel)
147   Завершает вызов без значения
149 Объявляет — const typename NodeT::NodeMaskType& childMask = node.getChildMask();
151 Объявляет — typename NodeT::UnionType* table = const_cast<typename NodeT::UnionType*>(node.getTable());
153 Объявляет — const Index first = childMask.findFirstOn();
154 Если (first < NodeT::NUM_VALUES)
155   Объявляет — bool xInside = table[first].getChild()->getFirstValue()<0;
156   Объявляет — bool yInside = xInside, zInside = xInside;
157   Цикл — for (Index x = 0; x != (1 << NodeT::LOG2DIM); ++x)
158     Объявляет — const int x00 = x << (2 * NodeT::LOG2DIM);
159     Если (childMask.isOn(x00))
159       Записывает в xInside значение table[x00].getChild()->getLastValue()<0
160     Записывает в yInside значение xInside
161     Цикл — for (Index y = 0; y != (1 << NodeT::LOG2DIM); ++y)
162       Объявляет — const Index xy0 = x00 + (y << NodeT::LOG2DIM);
163       Если (childMask.isOn(xy0))
163         Записывает в yInside значение table[xy0].getChild()->getLastValue()<0
164       Записывает в zInside значение yInside
165       Цикл — for (Index z = 0; z != (1 << NodeT::LOG2DIM); ++z)
166         Объявляет — const Index xyz = xy0 + z;
167         Если (childMask.isOn(xyz))
168           Записывает в zInside значение table[xyz].getChild()->getLastValue()<0
169         Иначе
170           Вызывает table[xyz].setValue(zInside ? mInside : mOutside)
175 Иначе
176   Объявляет — const ValueT v = table[0].getValue()<0 ? mInside : mOutside;
177   Цикл — for (Index i = 0; i < NodeT::NUM_VALUES; ++i)
177     Вызывает table[i].setValue(v)
```

<a id="sym-1873909"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SignedFloodFillOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/SignedFloodFill.h, строка 182 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::SignedFloodFillOp::operator ()(RootT & root) const
```

AST · строки 182–205

```
184 Если (RootT::LEVEL < mMinLevel)
184   Завершает вызов без значения
185 Операция — using ChildT = typename RootT::ChildNodeType;
187 Объявляет — std::map<Coord, ChildT*> nodeKeys;
188 Объявляет — typename RootT::ChildOnIter it = root.beginChildOn();
189 Цикл — for (; it; ++it)
189   Вызывает nodeKeys.insert(std::pair<Coord, ChildT*>(it.getCoord(), &(*it)))
190 Объявляет — static const Index DIM = RootT::ChildNodeType::DIM;
194 Объявляет — typename std::map<Coord, ChildT*>::const_iterator b = nodeKeys.begin(), e = nodeKeys.end();
195 Если ( b == e )
195   Завершает вызов без значения
196 Цикл — for (typename std::map<Coord, ChildT*>::const_iterator a = b++; b != e; ++a, ++b)
197   Объявляет — Coord d = b->first - a->first;
198   Если (d[0]!=0 || d[1]!=0 || d[2]==Int32(DIM))
198     Переходит к следующей итерации — continue;
199   Объявляет — const ValueT fill[] = { a->second->getLastValue(), b->second->getFirstValue() };
200   Если (!(fill[0] < 0) || !(fill[1] < 0))
200     Переходит к следующей итерации — continue;
201   Объявляет — Coord c = a->first + Coord(0u, 0u, DIM);
202   Цикл — for (; c[2] != b->first[2]; c[2] += DIM)
202     Вызывает root.addTile(c, mInside, false)
204 Вызывает root.setBackground(mOutside, /*updateChildNodes=*/false)
```

<a id="sym-1873910"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::doSignedFloodFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/SignedFloodFill.h, строка 219 · function

```
std::enable_if<std::is_signed<typename TreeOrLeafManagerT::ValueType>::value,void>::type openvdb::OPENVDB_VERSION_NAME::tools::doSignedFloodFill(TreeOrLeafManagerT & tree,typename TreeOrLeafManagerT::ValueType outsideValue,typename TreeOrLeafManagerT::ValueType insideValue,bool threaded,size_t grainSize,Index minLevel)
```

AST · строки 219–229

```
226 Объявляет — tree::NodeManager<TreeOrLeafManagerT> nodes(tree);
227 Объявляет — SignedFloodFillOp<TreeOrLeafManagerT> op(outsideValue, insideValue, minLevel);
228 Вызывает nodes.foreachBottomUp(op, threaded, grainSize)
```

<a id="sym-1873911"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::doSignedFloodFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/SignedFloodFill.h, строка 235 · function

```
std::enable_if<!std::is_signed<typename TreeOrLeafManagerT::ValueType>::value,void>::type openvdb::OPENVDB_VERSION_NAME::tools::doSignedFloodFill(TreeOrLeafManagerT &,const typename TreeOrLeafManagerT::ValueType &,const typename TreeOrLeafManagerT::ValueType &,bool,size_t,Index)
```

Передаёт управление OPENVDB_THROW с аргументами TypeError, "signedFloodFill is supported only for signed value grids". Сам вызов записан как отдельная инструкция.

AST · строки 235–244

```
242 Вызывает OPENVDB_THROW(TypeError, "signedFloodFill is supported only for signed value grids")
```

<a id="sym-1873912"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::signedFloodFillWithValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/SignedFloodFill.h, строка 253 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::signedFloodFillWithValues(TreeOrLeafManagerT & tree,const typename TreeOrLeafManagerT::ValueType & outsideValue,const typename TreeOrLeafManagerT::ValueType & insideValue,bool threaded,size_t grainSize,Index minLevel)
```

Передаёт управление doSignedFloodFill с аргументами tree, outsideValue, insideValue, threaded, grainSize, minLevel. Сам вызов записан как отдельная инструкция.

AST · строки 253–262

```
261 Вызывает doSignedFloodFill(tree, outsideValue, insideValue, threaded, grainSize, minLevel)
```

<a id="sym-1873913"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::signedFloodFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/SignedFloodFill.h, строка 267 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::signedFloodFill(TreeOrLeafManagerT & tree,bool threaded,size_t grainSize,Index minLevel)
```

AST · строки 267–274

```
272 Объявляет — const typename TreeOrLeafManagerT::ValueType v = tree.root().background();
273 Вызывает doSignedFloodFill(tree, v, math::negative(v), threaded, grainSize, minLevel)
```

<a id="sym-1873914"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::histogram

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Statistics.h, строка 34 · prototype

```
math::Histogram openvdb::OPENVDB_VERSION_NAME::tools::histogram(const IterT & iter,double minVal,double maxVal,size_t numBins=10,bool threaded=true)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873934)

<a id="sym-1873915"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::extrema

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Statistics.h, строка 45 · prototype

```
math::Extrema openvdb::OPENVDB_VERSION_NAME::tools::extrema(const IterT & iter,bool threaded=true)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873935)

<a id="sym-1873916"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::statistics

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Statistics.h, строка 55 · prototype

```
math::Stats openvdb::OPENVDB_VERSION_NAME::tools::statistics(const IterT & iter,bool threaded=true)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873936)

<a id="sym-1873917"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::extrema

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Statistics.h, строка 88 · prototype

```
math::Extrema openvdb::OPENVDB_VERSION_NAME::tools::extrema(const IterT & iter,const ValueOp & op,bool threaded)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873937)

<a id="sym-1873918"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::statistics

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Statistics.h, строка 121 · prototype

```
math::Stats openvdb::OPENVDB_VERSION_NAME::tools::statistics(const IterT & iter,const ValueOp & op,bool threaded)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873938)

<a id="sym-1873919"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::opStatistics

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Statistics.h, строка 188 · prototype

```
math::Stats openvdb::OPENVDB_VERSION_NAME::tools::opStatistics(const IterT & iter,const OperatorT & op=OperatorT (),bool threaded=true)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873940)

<a id="sym-1873920"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::opExtrema

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Statistics.h, строка 193 · prototype

```
math::Extrema openvdb::OPENVDB_VERSION_NAME::tools::opExtrema(const IterT & iter,const OperatorT & op=OperatorT (),bool threaded=true)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873939)

<a id="sym-1873921"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::stats_internal::GetValImpl::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Statistics.h, строка 221 · function

```
double openvdb::OPENVDB_VERSION_NAME::tools::stats_internal::GetValImpl::get(const T & val)
```

Возвращает результат double с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–221

```
221 Возвращает double(val)
```

<a id="sym-1873922"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::stats_internal::GetValImpl::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Statistics.h, строка 226 · function

```
double openvdb::OPENVDB_VERSION_NAME::tools::stats_internal::GetValImpl::get(const T & val)
```

Возвращает результат val.length без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–226

```
226 Возвращает val.length()
```

<a id="sym-1873923"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::stats_internal::GetVal::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Statistics.h, строка 239 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::stats_internal::GetVal::operator ()(const IterT & iter,StatsT & stats) const
```

AST · строки 239–242

```
240 Если (iter.isVoxelValue())
240   Вызывает stats.add(ImplT::get(*iter))
241 Иначе
241   Вызывает stats.add(ImplT::get(*iter), iter.getVoxelCount())
```

<a id="sym-1873924"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::stats_internal::StatsOp::StatsOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Statistics.h, строка 250 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::stats_internal::StatsOp::StatsOp(const ValueOp & op)
```

AST · строки 250–250

```
250 Инициализирует — : getValue(op)
250 Пустое тело функции.
```

<a id="sym-1873925"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::stats_internal::StatsOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Statistics.h, строка 253 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::stats_internal::StatsOp::operator ()(const IterT & iter)
```

Передаёт управление getValue с аргументами iter, stats. Сам вызов записан как отдельная инструкция.

AST · строки 253–253

```
253 Вызывает getValue(iter, stats)
```

<a id="sym-1873926"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::stats_internal::StatsOp::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Statistics.h, строка 256 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::stats_internal::StatsOp::join(StatsOp & other)
```

Передаёт управление stats.add с аргументами other.stats. Сам вызов записан как отдельная инструкция.

AST · строки 256–256

```
256 Вызывает stats.add(other.stats)
```

<a id="sym-1873927"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::stats_internal::HistOp::HistOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Statistics.h, строка 268 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::stats_internal::HistOp::HistOp(const ValueOp & op,double vmin,double vmax,size_t bins)
```

AST · строки 268–270

```
268 Инициализирует — : hist(vmin, vmax, bins), getValue(op)
270 Пустое тело функции.
```

<a id="sym-1873928"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::stats_internal::HistOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Statistics.h, строка 273 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::stats_internal::HistOp::operator ()(const IterT & iter)
```

Передаёт управление getValue с аргументами iter, hist. Сам вызов записан как отдельная инструкция.

AST · строки 273–273

```
273 Вызывает getValue(iter, hist)
```

<a id="sym-1873929"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::stats_internal::HistOp::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Statistics.h, строка 276 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::stats_internal::HistOp::join(HistOp & other)
```

Передаёт управление hist.add с аргументами other.hist. Сам вызов записан как отдельная инструкция.

AST · строки 276–276

```
276 Вызывает hist.add(other.hist)
```

<a id="sym-1873930"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::stats_internal::MathOp::THROW_IF_NULL

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Statistics.h, строка 299 · function

```
TreeT * openvdb::OPENVDB_VERSION_NAME::tools::stats_internal::MathOp::THROW_IF_NULL(TreeT * ptr)
```

AST · строки 299–302

```
300 Если (ptr == nullptr)
300   Вызывает OPENVDB_THROW(ValueError, "iterator references a null tree")
301 Возвращает ptr
```

<a id="sym-1873931"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::stats_internal::MathOp::MathOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Statistics.h, строка 304 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::stats_internal::MathOp::MathOp(const IterT & iter,const OpT & op)
```

AST · строки 304–306

```
304 Инициализирует — : mAcc(*THROW_IF_NULL(iter.getTree())), mOp(op)
306 Пустое тело функции.
```

<a id="sym-1873932"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::stats_internal::MathOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Statistics.h, строка 309 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::stats_internal::MathOp::operator ()(const IterT & it)
```

AST · строки 309–331

```
311 Если (it.isVoxelValue())
313   Вызывает mStats.add(mOp.result(mAcc, it.getCoord()))
314 Иначе
320   Объявляет — CoordBBox bbox = it.getBoundingBox();
321   Объявляет — Coord xyz;
322   Объявляет — int &x = xyz.x(), &y = xyz.y(), &z = xyz.z();
323   Цикл — for (x = bbox.min().x(); x <= bbox.max().x(); ++x)
324     Цикл — for (y = bbox.min().y(); y <= bbox.max().y(); ++y)
325       Цикл — for (z = bbox.min().z(); z <= bbox.max().z(); ++z)
326         Вызывает mStats.add(mOp.result(mAcc, it.getCoord()))
```

<a id="sym-1873933"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::stats_internal::MathOp::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Statistics.h, строка 334 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::stats_internal::MathOp::join(MathOp & other)
```

Передаёт управление mStats.add с аргументами other.mStats. Сам вызов записан как отдельная инструкция.

AST · строки 334–334

```
334 Вызывает mStats.add(other.mStats)
```

<a id="sym-1873934"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::histogram

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Statistics.h, строка 343 · function

```
math::Histogram openvdb::OPENVDB_VERSION_NAME::tools::histogram(const IterT & iter,double vmin,double vmax,size_t numBins,bool threaded)
```

AST · строки 343–350

```
345 Операция — using ValueOp = stats_internal::GetVal<IterT, math::Histogram>;
346 Объявляет — ValueOp valOp;
347 Объявляет — stats_internal::HistOp<IterT, ValueOp> op(valOp, vmin, vmax, numBins);
348 Вызывает tools::accumulate(iter, op, threaded)
349 Возвращает op.hist
```

<a id="sym-1873935"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::extrema

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Statistics.h, строка 354 · function

```
math::Extrema openvdb::OPENVDB_VERSION_NAME::tools::extrema(const IterT & iter,bool threaded)
```

AST · строки 354–358

```
356 Объявляет — stats_internal::GetVal<IterT, math::Extrema> valOp;
357 Возвращает extrema(iter, valOp, threaded)
```

<a id="sym-1873936"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::statistics

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Statistics.h, строка 362 · function

```
math::Stats openvdb::OPENVDB_VERSION_NAME::tools::statistics(const IterT & iter,bool threaded)
```

AST · строки 362–366

```
364 Объявляет — stats_internal::GetVal<IterT, math::Stats> valOp;
365 Возвращает statistics(iter, valOp, threaded)
```

<a id="sym-1873937"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::extrema

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Statistics.h, строка 370 · function

```
math::Extrema openvdb::OPENVDB_VERSION_NAME::tools::extrema(const IterT & iter,const ValueOp & valOp,bool threaded)
```

AST · строки 370–375

```
372 Объявляет — stats_internal::StatsOp<IterT, const ValueOp, math::Extrema> op(valOp);
373 Вызывает tools::accumulate(iter, op, threaded)
374 Возвращает op.stats
```

<a id="sym-1873938"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::statistics

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Statistics.h, строка 379 · function

```
math::Stats openvdb::OPENVDB_VERSION_NAME::tools::statistics(const IterT & iter,const ValueOp & valOp,bool threaded)
```

AST · строки 379–384

```
381 Объявляет — stats_internal::StatsOp<IterT, const ValueOp, math::Stats> op(valOp);
382 Вызывает tools::accumulate(iter, op, threaded)
383 Возвращает op.stats
```

<a id="sym-1873939"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::opExtrema

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Statistics.h, строка 389 · function

```
math::Extrema openvdb::OPENVDB_VERSION_NAME::tools::opExtrema(const IterT & iter,const OperatorT & op,bool threaded)
```

AST · строки 389–394

```
391 Объявляет — stats_internal::MathOp<IterT, OperatorT, math::Extrema> func(iter, op);
392 Вызывает tools::accumulate(iter, func, threaded)
393 Возвращает func.mStats
```

<a id="sym-1873940"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::opStatistics

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Statistics.h, строка 398 · function

```
math::Stats openvdb::OPENVDB_VERSION_NAME::tools::opStatistics(const IterT & iter,const OperatorT & op,bool threaded)
```

AST · строки 398–403

```
400 Объявляет — stats_internal::MathOp<IterT, OperatorT, math::Stats> func(iter, op);
401 Вызывает tools::accumulate(iter, func, threaded)
402 Возвращает func.mStats
```

<a id="sym-1873941"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::topologyToLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/TopologyToLevelSet.h, строка 51 · prototype

```
GridT::ValueConverter::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::topologyToLevelSet(const GridT & grid,int halfWidth=3,int closingSteps=1,int dilation=0,int smoothingSteps=0)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873950)

<a id="sym-1873942"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::topologyToLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/TopologyToLevelSet.h, строка 73 · prototype

```
GridT::ValueConverter::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::topologyToLevelSet(const GridT & grid,int halfWidth=3,int closingSteps=1,int dilation=0,int smoothingSteps=0,InterrupterT * interrupt=nullptr)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873947)

<a id="sym-1873943"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ttls_internal::OffsetAndMinComp::OffsetAndMinComp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/TopologyToLevelSet.h, строка 94 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ttls_internal::OffsetAndMinComp::OffsetAndMinComp(std::vector<LeafNodeType * > & lhsNodes,const TreeType & rhsTree,ValueType offset)
```

AST · строки 94–99

```
97 Инициализирует — : mLhsNodes(lhsNodes) , mRhsTree(rhsTree) , mOffset(offset)
99 Пустое тело функции.
```

<a id="sym-1873944"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ttls_internal::OffsetAndMinComp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/TopologyToLevelSet.h, строка 101 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ttls_internal::OffsetAndMinComp::operator ()(const tbb::blocked_range<size_t> & range) const
```

AST · строки 101–120

```
103 Операция — using Iterator = typename LeafNodeType::ValueOnIter;
105 Объявляет — tree::ValueAccessor<const TreeType> rhsAcc(mRhsTree);
106 Объявляет — const ValueType offset = mOffset;
108 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
110   Объявляет — LeafNodeType& lhsNode = *mLhsNodes[n];
111   Объявляет — const LeafNodeType* rhsNodePt = rhsAcc.probeConstLeaf(lhsNode.origin());
112   Если (!rhsNodePt)
112     Переходит к следующей итерации — continue;
114   Объявляет — auto* const data = lhsNode.buffer().data();
115   Цикл — for (Iterator it = lhsNode.beginValueOn(); it; ++it)
116     Объявляет — ValueType& val = data[it.pos()];
117     Записывает в val значение std::min(val, offset + rhsNodePt->getValue(it.pos()))
```

<a id="sym-1873945"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ttls_internal::normalizeLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/TopologyToLevelSet.h, строка 131 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ttls_internal::normalizeLevelSet(GridType & grid,const int halfWidthInVoxels,InterrupterType * interrupt=nullptr)
```

AST · строки 131–138

```
133 Объявляет — LevelSetFilter<GridType, GridType, InterrupterType> filter(grid, interrupt);
134 Вызывает filter.setSpatialScheme(math::FIRST_BIAS)
135 Вызывает filter.setNormCount(halfWidthInVoxels)
136 Вызывает filter.normalize()
137 Вызывает filter.prune()
```

<a id="sym-1873946"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ttls_internal::smoothLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/TopologyToLevelSet.h, строка 143 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ttls_internal::smoothLevelSet(GridType & grid,int iterations,int halfBandWidthInVoxels,InterrupterType * interrupt=nullptr)
```

AST · строки 143–170

```
146 Операция — using ValueType = typename GridType::ValueType;
147 Операция — using TreeType = typename GridType::TreeType;
148 Операция — using LeafNodeType = typename TreeType::LeafNodeType;
150 Объявляет — GridType filterGrid(grid);
152 Объявляет — LevelSetFilter<GridType, GridType, InterrupterType> filter(filterGrid, interrupt);
153 Вызывает filter.setSpatialScheme(math::FIRST_BIAS)
155 Цикл — for (int n = 0; n < iterations; ++n)
156   Если (interrupt && interrupt->wasInterrupted())
156     Выходит из ближайшего цикла или switch — break;
157   Вызывает filter.mean(1)
160 Объявляет — std::vector<LeafNodeType*> nodes;
161 Вызывает grid.tree().getNodes(nodes)
163 Объявляет — const ValueType offset = ValueType(double(0.5) * grid.transform().voxelSize()[0]);
165 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, nodes.size()), OffsetAndMinComp<TreeType>(nodes, filterGrid.tree(), -offset))
169 Вызывает normalizeLevelSet(grid, halfBandWidthInVoxels, interrupt)
```

<a id="sym-1873947"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::topologyToLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/TopologyToLevelSet.h, строка 178 · function

```
GridT::ValueConverter::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::topologyToLevelSet(const GridT & grid,int halfWidth,int closingSteps,int dilation,int smoothingSteps,InterrupterT * interrupt)
```

AST · строки 178–240

```
181 Операция — using MaskTreeT = typename GridT::TreeType::template ValueConverter<ValueMask>::Type;
182 Операция — using FloatTreeT = typename GridT::TreeType::template ValueConverter<float>::Type;
183 Операция — using FloatGridT = Grid<FloatTreeT>;
187 Записывает в halfWidth значение std::max(halfWidth, 1)
188 Записывает в closingSteps значение std::max(closingSteps, 0)
189 Записывает в dilation значение std::max(dilation, 0)
191 Если (!grid.hasUniformVoxels())
192   Вызывает OPENVDB_THROW(ValueError, "Non-uniform voxels are not supported!")
196 Объявляет — MaskTreeT maskTree(grid.tree(), false/*background*/, openvdb::TopologyCopy());
199 Вызывает tools::dilateActiveValues(maskTree, closingSteps + dilation, tools::NN_FACE, tools::PRESERVE_TILES)
200 Вызывает tools::erodeActiveValues(maskTree, /*iterations=*/closingSteps, tools::NN_FACE, tools::PRESERVE_TILES)
201 Вызывает tools::pruneInactive(maskTree)
205 Объявляет — const float background = float(grid.voxelSize()[0]) * float(halfWidth);
206 Объявляет — typename FloatTreeT::Ptr lsTree( new FloatTreeT(maskTree, /*out=*/background, /*in=*/-background, openvdb::TopologyCopy()));
209 Объявляет — tbb::task_group pool;
210 Вызывает pool.run([&]() { tools::erodeActiveValues(maskTree, /*iterations=*/halfWidth, tools::NN_FACE, tools::PRESERVE_TILES); tools::pruneInactive(maskTree); })
214 Вызывает pool.run([&]() { tools::dilateActiveValues(*lsTree, /*iterations=*/halfWidth, tools::NN_FACE, tools::PRESERVE_TILES); })
217 Вызывает pool.wait()
219 Вызывает lsTree->topologyDifference(maskTree)
220 Вызывает maskTree.clear()
222 Вызывает lsTree->voxelizeActiveTiles()
223 Вызывает tools::pruneLevelSet(*lsTree, /*threading=*/true)
226 Объявляет — typename FloatGridT::Ptr lsGrid = FloatGridT::create(lsTree);
227 Вызывает lsGrid->setTransform(grid.transform().copy())
228 Вызывает lsGrid->setGridClass(openvdb::GRID_LEVEL_SET)
232 Вызывает ttls_internal::normalizeLevelSet(*lsGrid, 3*halfWidth, interrupt)
235 Если (smoothingSteps > 0)
236   Вызывает ttls_internal::smoothLevelSet(*lsGrid, smoothingSteps, halfWidth, interrupt)
239 Возвращает lsGrid
```

<a id="sym-1873948"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::topologyToLevelSet::__anonb2607e0c0102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/TopologyToLevelSet.h, строка 210 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::topologyToLevelSet::__anonb2607e0c0102()
```

Лямбда AST · строки 210–213

```
210 Захват лямбды — [&]
211 Вызывает tools::erodeActiveValues(maskTree, /*iterations=*/halfWidth, tools::NN_FACE, tools::PRESERVE_TILES)
212 Вызывает tools::pruneInactive(maskTree)
```

<a id="sym-1873949"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::topologyToLevelSet::__anonb2607e0c0202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/TopologyToLevelSet.h, строка 214 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::topologyToLevelSet::__anonb2607e0c0202()
```

Лямбда AST · строки 214–216

```
214 Захват лямбды — [&]
215 Вызывает tools::dilateActiveValues(*lsTree, /*iterations=*/halfWidth, tools::NN_FACE, tools::PRESERVE_TILES)
```

<a id="sym-1873950"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::topologyToLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/TopologyToLevelSet.h, строка 245 · function

```
GridT::ValueConverter::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::topologyToLevelSet(const GridT & grid,int halfWidth,int closingSteps,int dilation,int smoothingSteps)
```

AST · строки 245–249

```
247 Объявляет — util::NullInterrupter interrupt;
248 Возвращает topologyToLevelSet(grid, halfWidth, closingSteps, dilation, smoothingSteps, &interrupt)
```

<a id="sym-1873951"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::foreach

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 89 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::foreach(const IterT & iter,XformOp & op,bool threaded=true,bool shareOp=true)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873983)

Комментарий исходника

```
Iterate over a grid and at each step call @c op(iter).
@param iter      an iterator over a grid or its tree (@c Grid::ValueOnCIter,
@c Tree::NodeIter, etc.)
@param op        a functor of the form <tt>void op(const IterT&)</tt>, where @c IterT is
the type of @a iter
@param threaded  if true, transform multiple values of the grid in parallel
@param shareOp   if true and @a threaded is true, all threads use the same functor;
otherwise, each thread gets its own copy of the @e original functor

@par Example:
Multiply all values (both set and unset) of a scalar, floating-point grid by two.
@code
struct Local {
static inline void op(const FloatGrid::ValueAllIter& iter) {
iter.setValue(*iter * 2);
}
};
FloatGrid grid = ...;
tools::foreach(grid.beginValueAll(), Local::op);
@endcode

@par Example:
Rotate all active vectors of a vector grid by 45 degrees about the y axis.
@code
namespace {
struct MatMul {
math::Mat3s M;
MatMul(const math::Mat3s& mat): M(mat) {}
inline void operator()(const VectorGrid::ValueOnIter& iter) const {
iter.setValue(M.transform(*iter));
}
};
}
{
VectorGrid grid = ...;
tools::foreach(grid.beginValueOn(),
MatMul(math::rotation<math::Mat3s>(math::Y, openvdb::math::pi<double>()/4.0)));
}
@endcode

@note For more complex operations that require finer control over threading,
consider using @c tbb::parallel_for() or @c tbb::parallel_reduce() in conjunction
with a tree::IteratorRange that wraps a grid or tree iterator.
```

<a id="sym-1873952"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::foreach

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 93 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::foreach(const IterT & iter,const XformOp & op,bool threaded=true,bool shareOp=true)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873984)

<a id="sym-1873953"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::transformValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 139 · prototype

```
OPENVDB_UBSAN_SUPPRESS ("undefined")void openvdb::OPENVDB_VERSION_NAME::tools::transformValues(const InIterT & inIter,OutGridT & outGrid,XformOp & op,bool threaded=true,bool shareOp=true,MergePolicy merge=MERGE_ACTIVE_STATES)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873997)

<a id="sym-1873954"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::transformValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 145 · prototype

```
OPENVDB_UBSAN_SUPPRESS ("undefined")void openvdb::OPENVDB_VERSION_NAME::tools::transformValues(const InIterT & inIter,OutGridT & outGrid,const XformOp & op,bool threaded=true,bool shareOp=true,MergePolicy merge=MERGE_ACTIVE_STATES)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873998)

<a id="sym-1873955"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::accumulate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 195 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::accumulate(const IterT & iter,XformOp & op,bool threaded=true)
```

[Разбор связанной реализации](symbols-1875.md#sym-1874005)

Комментарий исходника

```
Iterate over a grid and at each step call @c op(iter).  If threading is enabled,
call @c op.join(otherOp) to accumulate intermediate results from pairs of threads.
@param iter      an iterator over a grid or its tree (@c Grid::ValueOnCIter,
@c Tree::NodeIter, etc.)
@param op        a functor with a join method of the form <tt>void join(XformOp&)</tt>
and a call method of the form <tt>void op(const IterT&)</tt>,
where @c IterT is the type of @a iter
@param threaded  if true, transform multiple values of the grid in parallel
@note If @a threaded is true, each thread gets its own copy of the @e original functor.
The order in which threads are joined is unspecified.
@note If @a threaded is false, the join method is never called.

@par Example:
Compute the average of the active values of a scalar, floating-point grid
using the math::Stats class.
@code
namespace {
struct Average {
math::Stats stats;

// Accumulate voxel and tile values into this functor's Stats object.
inline void operator()(const FloatGrid::ValueOnCIter& iter) {
if (iter.isVoxelValue()) stats.add(*iter);
else stats.add(*iter, iter.getVoxelCount());
}

// Accumulate another functor's Stats object into this functor's.
inline void join(Average& other) { stats.add(other.stats); }

// Return the cumulative result.
inline double average() const { return stats.mean(); }
};
}
{
FloatGrid grid = ...;
Average op;
tools::accumulate(grid.cbeginValueOn(), op);
double average = op.average();
}
@endcode

@note For more complex operations that require finer control over threading,
consider using @c tbb::parallel_for() or @c tbb::parallel_reduce() in conjunction
with a tree::IteratorRange that wraps a grid or tree iterator.
```

<a id="sym-1873956"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::setValueOnMin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 204 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::setValueOnMin(TreeT & tree,const Coord & xyz,const typename TreeT::ValueType & value)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873972)

Комментарий исходника

```
@brief Set the value of the voxel at the given coordinates in @a tree to
the minimum of its current value and @a value, and mark the voxel as active.
@details This is typically significantly faster than calling getValue()
followed by setValueOn().
@note @a TreeT can be either a Tree or a ValueAccessor.
```

<a id="sym-1873957"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::setValueOnMax

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 212 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::setValueOnMax(TreeT & tree,const Coord & xyz,const typename TreeT::ValueType & value)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873973)

Комментарий исходника

```
@brief Set the value of the voxel at the given coordinates in @a tree to
the maximum of its current value and @a value, and mark the voxel as active.
@details This is typically significantly faster than calling getValue()
followed by setValueOn().
@note @a TreeT can be either a Tree or a ValueAccessor.
```

<a id="sym-1873958"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::setValueOnSum

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 220 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::setValueOnSum(TreeT & tree,const Coord & xyz,const typename TreeT::ValueType & value)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873974)

Комментарий исходника

```
@brief Set the value of the voxel at the given coordinates in @a tree to
the sum of its current value and @a value, and mark the voxel as active.
@details This is typically significantly faster than calling getValue()
followed by setValueOn().
@note @a TreeT can be either a Tree or a ValueAccessor.
```

<a id="sym-1873959"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::setValueOnMult

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 228 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::setValueOnMult(TreeT & tree,const Coord & xyz,const typename TreeT::ValueType & value)
```

[Разбор связанной реализации](symbols-1874.md#sym-1873975)

Комментарий исходника

```
@brief Set the value of the voxel at the given coordinates in @a tree to
the product of its current value and @a value, and mark the voxel as active.
@details This is typically significantly faster than calling getValue()
followed by setValueOn().
@note @a TreeT can be either a Tree or a ValueAccessor.
```

<a id="sym-1873960"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::MinOp::MinOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 239 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::valxform::MinOp::MinOp(const ValueType & v)
```

AST · строки 239–239

```
239 Инициализирует — : val(v)
239 Пустое тело функции.
```

<a id="sym-1873961"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::MinOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 240 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::valxform::MinOp::operator ()(ValueType & v) const
```

AST · строки 240–240

```
240 Записывает в v значение std::min<ValueType>(v, val)
```

<a id="sym-1873962"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::MaxOp::MaxOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 246 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::valxform::MaxOp::MaxOp(const ValueType & v)
```

AST · строки 246–246

```
246 Инициализирует — : val(v)
246 Пустое тело функции.
```

<a id="sym-1873963"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::MaxOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 247 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::valxform::MaxOp::operator ()(ValueType & v) const
```

AST · строки 247–247

```
247 Записывает в v значение std::max<ValueType>(v, val)
```

<a id="sym-1873964"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::SumOp::SumOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 253 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::valxform::SumOp::SumOp(const ValueType & v)
```

AST · строки 253–253

```
253 Инициализирует — : val(v)
253 Пустое тело функции.
```

<a id="sym-1873965"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::SumOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 254 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::valxform::SumOp::operator ()(ValueType & v) const
```

AST · строки 254–254

```
254 Обновляет v операцией += с val
```

<a id="sym-1873966"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::SumOp::SumOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 261 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::valxform::SumOp::SumOp(const ValueType & v)
```

AST · строки 261–261

```
261 Инициализирует — : val(v)
261 Пустое тело функции.
```

<a id="sym-1873967"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::SumOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 262 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::valxform::SumOp::operator ()(ValueType & v) const
```

AST · строки 262–262

```
262 Записывает в v значение v || val
```

<a id="sym-1873968"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::MultOp::MultOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 268 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::valxform::MultOp::MultOp(const ValueType & v)
```

AST · строки 268–268

```
268 Инициализирует — : val(v)
268 Пустое тело функции.
```

<a id="sym-1873969"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::MultOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 269 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::valxform::MultOp::operator ()(ValueType & v) const
```

AST · строки 269–269

```
269 Обновляет v операцией *= с val
```

<a id="sym-1873970"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::MultOp::MultOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 276 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::valxform::MultOp::MultOp(const ValueType & v)
```

AST · строки 276–276

```
276 Инициализирует — : val(v)
276 Пустое тело функции.
```

<a id="sym-1873971"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::MultOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 277 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::valxform::MultOp::operator ()(ValueType & v) const
```

AST · строки 277–277

```
277 Записывает в v значение v && val
```

<a id="sym-1873972"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::setValueOnMin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 285 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::setValueOnMin(TreeT & tree,const Coord & xyz,const typename TreeT::ValueType & value)
```

AST · строки 285–288

```
287 Вызывает tree.modifyValue(xyz, valxform::MinOp<typename TreeT::ValueType>(value))
```

<a id="sym-1873973"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::setValueOnMax

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 293 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::setValueOnMax(TreeT & tree,const Coord & xyz,const typename TreeT::ValueType & value)
```

AST · строки 293–296

```
295 Вызывает tree.modifyValue(xyz, valxform::MaxOp<typename TreeT::ValueType>(value))
```

<a id="sym-1873974"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::setValueOnSum

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 301 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::setValueOnSum(TreeT & tree,const Coord & xyz,const typename TreeT::ValueType & value)
```

AST · строки 301–304

```
303 Вызывает tree.modifyValue(xyz, valxform::SumOp<typename TreeT::ValueType>(value))
```

<a id="sym-1873975"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::setValueOnMult

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 309 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::setValueOnMult(TreeT & tree,const Coord & xyz,const typename TreeT::ValueType & value)
```

AST · строки 309–312

```
311 Вызывает tree.modifyValue(xyz, valxform::MultOp<typename TreeT::ValueType>(value))
```

<a id="sym-1873976"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::SharedOpApplier::SharedOpApplier

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 326 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::valxform::SharedOpApplier::SharedOpApplier(const IterT & iter,OpT & op)
```

AST · строки 326–326

```
326 Инициализирует — : mIter(iter), mOp(op)
326 Пустое тело функции.
```

<a id="sym-1873977"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::SharedOpApplier::process

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 328 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::valxform::SharedOpApplier::process(bool threaded=true)
```

AST · строки 328–336

```
330 Объявляет — IterRange range(mIter);
331 Если (threaded)
332   Вызывает tbb::parallel_for(range, *this)
333 Иначе
334   Вызывает (*this)(range)
```

<a id="sym-1873978"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::SharedOpApplier::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 338 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::valxform::SharedOpApplier::operator ()(IterRange & r) const
```

AST · строки 338–338

```
338 Цикл — for ( ; r; ++r)
338   Вызывает mOp(r.iterator())
```

<a id="sym-1873979"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::CopyableOpApplier::CopyableOpApplier

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 352 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::valxform::CopyableOpApplier::CopyableOpApplier(const IterT & iter,const OpT & op)
```

AST · строки 352–352

```
352 Инициализирует — : mIter(iter), mOp(op), mOrigOp(&op)
352 Пустое тело функции.
```

<a id="sym-1873980"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::CopyableOpApplier::CopyableOpApplier

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 356 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::valxform::CopyableOpApplier::CopyableOpApplier(const CopyableOpApplier & other)
```

AST · строки 356–357

```
356 Инициализирует — : mIter(other.mIter), mOp(*other.mOrigOp), mOrigOp(other.mOrigOp)
357 Пустое тело функции.
```

<a id="sym-1873981"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::CopyableOpApplier::process

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 359 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::valxform::CopyableOpApplier::process(bool threaded=true)
```

AST · строки 359–367

```
361 Объявляет — IterRange range(mIter);
362 Если (threaded)
363   Вызывает tbb::parallel_for(range, *this)
364 Иначе
365   Вызывает (*this)(range)
```

<a id="sym-1873982"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::CopyableOpApplier::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 369 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::valxform::CopyableOpApplier::operator ()(IterRange & r) const
```

AST · строки 369–369

```
369 Цикл — for ( ; r; ++r)
369   Вызывает mOp(r.iterator())
```

<a id="sym-1873983"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::foreach

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 382 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::foreach(const IterT & iter,XformOp & op,bool threaded,bool shared)
```

AST · строки 382–392

```
384 Если (shared)
385   Объявляет — typename valxform::SharedOpApplier<IterT, XformOp> proc(iter, op);
386   Вызывает proc.process(threaded)
387 Иначе
388   Операция — using Processor = typename valxform::CopyableOpApplier<IterT, XformOp>;
389   Объявляет — Processor proc(iter, op);
390   Вызывает proc.process(threaded)
```

<a id="sym-1873984"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::foreach

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 396 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::foreach(const IterT & iter,const XformOp & op,bool threaded,bool)
```

AST · строки 396–401

```
399 Объявляет — typename valxform::SharedOpApplier<IterT, const XformOp> proc(iter, op);
400 Вызывает proc.process(threaded)
```

<a id="sym-1873985"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::SharedOpTransformer::SharedOpTransformer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 417 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::valxform::SharedOpTransformer::SharedOpTransformer(const InIterT & inIter,OutTreeT & outTree,OpT & op,MergePolicy merge)
```

AST · строки 417–429

```
417 Инициализирует — : mIsRoot(true), mInputIter(inIter), mInputTree(inIter.getTree()), mOutputTree(&outTree), mOp(op), mMergePolicy(merge)
425 Если (static_cast<const void*>(mInputTree) == static_cast<void*>(mOutputTree))
426   Вызывает OPENVDB_LOG_INFO("use tools::foreach(), not transformValues()," " to transform a grid in place")
```

<a id="sym-1873986"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::SharedOpTransformer::SharedOpTransformer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 432 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::valxform::SharedOpTransformer::SharedOpTransformer(SharedOpTransformer & other,tbb::split)
```

AST · строки 432–439

```
432 Инициализирует — : mIsRoot(false), mInputIter(other.mInputIter), mInputTree(other.mInputTree), mOutputTree(new OutTreeT(zeroVal<OutValueT>())), mOp(other.mOp), mMergePolicy(other.mMergePolicy)
439 Пустое тело функции.
```

<a id="sym-1873987"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::SharedOpTransformer::~SharedOpTransformer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 441 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::valxform::SharedOpTransformer::~SharedOpTransformer()
```

AST · строки 441–449

```
445 Если (!mIsRoot)
446   Операция — delete mOutputTree
447   Записывает в mOutputTree значение nullptr
```

<a id="sym-1873988"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::SharedOpTransformer::process

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 451 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::valxform::SharedOpTransformer::process(bool threaded=true)
```

AST · строки 451–464

```
453 Если (!mInputTree || !mOutputTree)
453   Завершает вызов без значения
455 Объявляет — IterRange range(mInputIter);
459 Если (threaded)
460   Вызывает tbb::parallel_reduce(range, *this)
461 Иначе
462   Вызывает (*this)(range)
```

<a id="sym-1873989"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::SharedOpTransformer::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 467 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::valxform::SharedOpTransformer::operator ()(const IterRange & range) const
```

AST · строки 467–475

```
469 Если (!mOutputTree)
469   Завершает вызов без значения
470 Объявляет — IterRange r(range);
471 Объявляет — typename tree::ValueAccessor<OutTreeT> outAccessor(*mOutputTree);
472 Цикл — for ( ; r; ++r)
473   Вызывает mOp(r.iterator(), outAccessor)
```

<a id="sym-1873990"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::SharedOpTransformer::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 477 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::valxform::SharedOpTransformer::join(const SharedOpTransformer & other)
```

AST · строки 477–482

```
479 Если (mOutputTree && other.mOutputTree)
480   Вызывает mOutputTree->merge(*other.mOutputTree, mMergePolicy)
```

<a id="sym-1873991"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::CopyableOpTransformer::CopyableOpTransformer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 502 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::valxform::CopyableOpTransformer::CopyableOpTransformer(const InIterT & inIter,OutTreeT & outTree,const OpT & op,MergePolicy merge)
```

AST · строки 502–516

```
503 Инициализирует — : mIsRoot(true), mInputIter(inIter), mInputTree(inIter.getTree()), mOutputTree(&outTree), mOp(op), mOrigOp(&op), mMergePolicy(merge)
512 Если (static_cast<const void*>(mInputTree) == static_cast<void*>(mOutputTree))
513   Вызывает OPENVDB_LOG_INFO("use tools::foreach(), not transformValues()," " to transform a grid in place")
```

<a id="sym-1873992"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::CopyableOpTransformer::CopyableOpTransformer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 520 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::valxform::CopyableOpTransformer::CopyableOpTransformer(CopyableOpTransformer & other,tbb::split)
```

AST · строки 520–528

```
520 Инициализирует — : mIsRoot(false), mInputIter(other.mInputIter), mInputTree(other.mInputTree), mOutputTree(new OutTreeT(zeroVal<OutValueT>())), mOp(*other.mOrigOp), mOrigOp(other.mOrigOp), mMergePolicy(other.mMergePolicy)
528 Пустое тело функции.
```

<a id="sym-1873993"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::CopyableOpTransformer::~CopyableOpTransformer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 530 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::valxform::CopyableOpTransformer::~CopyableOpTransformer()
```

AST · строки 530–538

```
534 Если (!mIsRoot)
535   Операция — delete mOutputTree
536   Записывает в mOutputTree значение nullptr
```

<a id="sym-1873994"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::CopyableOpTransformer::process

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 540 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::valxform::CopyableOpTransformer::process(bool threaded=true)
```

AST · строки 540–553

```
542 Если (!mInputTree || !mOutputTree)
542   Завершает вызов без значения
544 Объявляет — IterRange range(mInputIter);
548 Если (threaded)
549   Вызывает tbb::parallel_reduce(range, *this)
550 Иначе
551   Вызывает (*this)(range)
```

<a id="sym-1873995"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::CopyableOpTransformer::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 556 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::valxform::CopyableOpTransformer::operator ()(const IterRange & range)
```

AST · строки 556–564

```
558 Если (!mOutputTree)
558   Завершает вызов без значения
559 Объявляет — IterRange r(range);
560 Объявляет — typename tree::ValueAccessor<OutTreeT> outAccessor(*mOutputTree);
561 Цикл — for ( ; r; ++r)
562   Вызывает mOp(r.iterator(), outAccessor)
```

<a id="sym-1873996"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::CopyableOpTransformer::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 566 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::valxform::CopyableOpTransformer::join(const CopyableOpTransformer & other)
```

AST · строки 566–571

```
568 Если (mOutputTree && other.mOutputTree)
569   Вызывает mOutputTree->merge(*other.mOutputTree, mMergePolicy)
```

<a id="sym-1873997"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::transformValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 591 · function

```
OPENVDB_UBSAN_SUPPRESS ("undefined")void openvdb::OPENVDB_VERSION_NAME::tools::transformValues(const InIterT & inIter,OutGridT & outGrid,XformOp & op,bool threaded,bool shared,MergePolicy merge)
```

AST · строки 591–605

```
594 Операция — using Adapter = TreeAdapter<OutGridT>;
595 Операция — using OutTreeT = typename Adapter::TreeType;
596 Если (shared)
597   Операция — using Processor = typename valxform::SharedOpTransformer<InIterT, OutTreeT, XformOp>;
598   Объявляет — Processor proc(inIter, Adapter::tree(outGrid), op, merge);
599   Вызывает proc.process(threaded)
600 Иначе
601   Операция — using Processor = typename valxform::CopyableOpTransformer<InIterT, OutTreeT, XformOp>;
602   Объявляет — Processor proc(inIter, Adapter::tree(outGrid), op, merge);
603   Вызывает proc.process(threaded)
```

<a id="sym-1873998"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::transformValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 609 · function

```
OPENVDB_UBSAN_SUPPRESS ("undefined")void openvdb::OPENVDB_VERSION_NAME::tools::transformValues(const InIterT & inIter,OutGridT & outGrid,const XformOp & op,bool threaded,bool,MergePolicy merge)
```

AST · строки 609–618

```
612 Операция — using Adapter = TreeAdapter<OutGridT>;
613 Операция — using OutTreeT = typename Adapter::TreeType;
615 Операция — using Processor = typename valxform::SharedOpTransformer<InIterT, OutTreeT, const XformOp>;
616 Объявляет — Processor proc(inIter, Adapter::tree(outGrid), op, merge);
617 Вызывает proc.process(threaded)
```

<a id="sym-1873999"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::OpAccumulator::OpAccumulator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 636 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::valxform::OpAccumulator::OpAccumulator(const IterT & iter,OpT & op)
```

AST · строки 636–641

```
636 Инициализирует — : mIsRoot(true), mIter(iter), mOp(&op), mOrigOp(new OpT(op))
641 Пустое тело функции.
```

<a id="sym-1874000"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::valxform::OpAccumulator::OpAccumulator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ValueTransformer.h, строка 645 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::valxform::OpAccumulator::OpAccumulator(OpAccumulator & other,tbb::split)
```

AST · строки 645–650

```
645 Инициализирует — : mIsRoot(false), mIter(other.mIter), mOp(new OpT(*other.mOrigOp)), mOrigOp(other.mOrigOp)
650 Пустое тело функции.
```

