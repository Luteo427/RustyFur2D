# Записи 1871001–1872000

[По модулям](README.md) · [Предыдущий том](symbols-1871.md) · [Следующий том](symbols-1873.md)

<a id="sym-1871001"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConvertPointDataGridGroupOp::convert

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 312 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConvertPointDataGridGroupOp::convert(IterT & iter,const GroupAttributeArray & groupArray,Index64 & offset) const
```

AST · строки 312–332

```
314 Объявляет — const auto bitmask = static_cast<GroupType>(1 << mIndex.second);
316 Если (groupArray.isUniform())
317   Если (groupArray.get(0) & bitmask)
318     Цикл — for (; iter; ++iter)
319       Вызывает mGroup.setOffsetOn(static_cast<Index>(offset))
320       Операция — offset++
324 Иначе
325   Цикл — for (; iter; ++iter)
326     Если (groupArray.get(*iter) & bitmask)
327       Вызывает mGroup.setOffsetOn(static_cast<Index>(offset))
329     Операция — offset++
```

<a id="sym-1871002"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConvertPointDataGridGroupOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 334 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConvertPointDataGridGroupOp::operator ()(const LeafRangeT & range) const
```

AST · строки 334–359

```
336 Цикл — for (auto leaf = range.begin(); leaf; ++leaf)
338   Вызывает OPENVDB_ASSERT(leaf.pos() < mPointOffsets.size())
340   Если (mInCoreOnly && leaf->buffer().isOutOfCore())
340     Переходит к следующей итерации — continue;
342   Объявляет — Index64 offset = mStartOffset;
344   Если (leaf.pos() > 0)
344     Обновляет offset операцией += с mPointOffsets[leaf.pos() - 1]
346   Объявляет — const AttributeArray& array = leaf->constAttributeArray(mIndex.first);
347   Вызывает OPENVDB_ASSERT(isGroup(array))
348   Объявляет — const GroupAttributeArray& groupArray = GroupAttributeArray::cast(array);
350   Если (mFilter.state() == index::ALL)
351     Объявляет — auto iter = leaf->beginIndexOn();
352     Вызывает convert(iter, groupArray, offset)
354   Иначе
355     Объявляет — auto iter = leaf->beginIndexOn(mFilter);
356     Вызывает convert(iter, groupArray, offset)
```

<a id="sym-1871003"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::CalculatePositionBounds::CalculatePositionBounds

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 374 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::CalculatePositionBounds::CalculatePositionBounds(const PositionArrayT & positions,const math::Mat4d & inverse)
```

AST · строки 374–379

```
376 Инициализирует — : mPositions(positions) , mInverseMat(inverse) , mMin(std::numeric_limits<Real>::max()) , mMax(-std::numeric_limits<Real>::max())
379 Пустое тело функции.
```

<a id="sym-1871004"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::CalculatePositionBounds::CalculatePositionBounds

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 381 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::CalculatePositionBounds::CalculatePositionBounds(const CalculatePositionBounds & other,tbb::split)
```

AST · строки 381–385

```
382 Инициализирует — : mPositions(other.mPositions) , mInverseMat(other.mInverseMat) , mMin(std::numeric_limits<Real>::max()) , mMax(-std::numeric_limits<Real>::max())
385 Пустое тело функции.
```

<a id="sym-1871005"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::CalculatePositionBounds::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 387 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::CalculatePositionBounds::operator ()(const tbb::blocked_range<size_t> & range)
```

AST · строки 387–395

```
388 Объявляет — VecT pos;
389 Цикл — for (size_t n = range.begin(), N = range.end(); n != N; ++n)
390   Вызывает mPositions.getPos(n, pos)
391   Записывает в pos значение mInverseMat.transform(pos)
392   Записывает в mMin значение math::minComponent(mMin, pos)
393   Записывает в mMax значение math::maxComponent(mMax, pos)
```

<a id="sym-1871006"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::CalculatePositionBounds::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 397 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::CalculatePositionBounds::join(const CalculatePositionBounds & other)
```

AST · строки 397–400

```
398 Записывает в mMin значение math::minComponent(mMin, other.mMin)
399 Записывает в mMax значение math::maxComponent(mMax, other.mMax)
```

<a id="sym-1871007"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::CalculatePositionBounds::getBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 402 · function

```
BBoxd openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::CalculatePositionBounds::getBoundingBox() const
```

Возвращает результат BBoxd с аргументами mMin, mMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–404

```
403 Возвращает BBoxd(mMin, mMax)
```

<a id="sym-1871008"></a>

## openvdb::OPENVDB_VERSION_NAME::points::createPointDataGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 421 · function

```
PointDataGridT::Ptr openvdb::OPENVDB_VERSION_NAME::points::createPointDataGrid(const PointIndexGridT & pointIndexGrid,const PositionArrayT & positions,const math::Transform & xform,const Metadata * positionDefaultValue)
```

AST с фрагментами · строки 421–518

```
426 Операция — using PointDataTreeT = typename PointDataGridT::TreeType;
427 Операция — using LeafT = typename PointDataTreeT::LeafNodeType;
428 Операция — using PointIndexLeafT = typename PointIndexGridT::TreeType::LeafNodeType;
429 Операция — using PointIndexT = typename PointIndexLeafT::ValueType;
430 Операция — using LeafManagerT = typename tree::LeafManager<PointDataTreeT>;
431 Операция — using PositionAttributeT = TypedAttributeArray<Vec3f, CompressionT>;
433 Объявляет — const NamePair positionType = PositionAttributeT::attributeType();
437 Объявляет — const auto& pointIndexTree = pointIndexGrid.tree();
438 Объявляет — typename PointDataTreeT::Ptr treePtr(new PointDataTreeT(pointIndexTree));
442 Объявляет — auto descriptor = AttributeSet::Descriptor::create(positionType);
446 Если (positionDefaultValue)
446   Вызывает descriptor->setDefaultValue("P", *positionDefaultValue)
450 Объявляет — const size_t positionIndex = descriptor->find("P");
451 Вызывает OPENVDB_ASSERT(positionIndex != AttributeSet::INVALID_POS)
455 Объявляет — AttributeArray::ScopedRegistryLock lock;
459 Объявляет — LeafManagerT leafManager(*treePtr);
460 Вызывает leafManager.foreach( [&](LeafT& leaf, size_t /*idx*/) { // obtain the PointIndexLeafNode (using the origin of the current leaf) const auto* pointIndexLeaf = pointIndexTree.probeConstLeaf(leaf.origin()); OPENVDB_ASSERT(pointIndexLeaf); // initialise the attribute storage Index pointCount(static_cast<Index>(pointIndexLeaf->indices().size())); leaf.initializeAttributes(descriptor, pointCount, &lock); // create write handle for position auto attributeWriteHandle = AttributeWriteHandle<Vec3f, CompressionT>::create( leaf.attributeArray(positionIndex)); Index index = 0; const PointIndexT *begin = static_cast<PointIndexT*>(nullptr), *end = static_cast<PointIndexT*>(nullptr); // iterator over every active voxel in the point index leaf for (auto iter = pointIndexLeaf->cbeginValueOn(); iter; ++iter) { // find the voxel center const Coord& ijk = iter.getCoord(); const Vec3d& positionCellCenter(ijk.asVec3d()); // obtain pointers for this voxel from begin to end in the indices array pointIndexLeaf->getIndices(ijk, begin, end); while (begin < end) { typename PositionArrayT::value_type positionWorldSpace; positions.getPos(*begin, positionWorldSpace); // compute the index-space position and then subtract the voxel center const Vec3d positionIndexSpace = xform.worldToIndex(positionWorldSpace); const Vec3f positionVoxelSpace(positionIndexSpace - positionCellCenter); attributeWriteHandle->set(index++, positionVoxelSpace); ++begin; } } }, /*threaded=*/true)
515 Объявляет — auto grid = PointDataGridT::create(treePtr);
516 Вызывает grid->setTransform(xform.copy())
517 Возвращает grid
```

<a id="sym-1871009"></a>

## openvdb::OPENVDB_VERSION_NAME::points::createPointDataGrid::__anon41e393d70102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 461 · function

```
openvdb::OPENVDB_VERSION_NAME::points::createPointDataGrid::__anon41e393d70102(LeafT& leaf, size_t )
```

Лямбда AST с фрагментами · строки 461–512

```
461 Захват лямбды — [&]
465 Объявляет — const auto* pointIndexLeaf = pointIndexTree.probeConstLeaf(leaf.origin());
466 Вызывает OPENVDB_ASSERT(pointIndexLeaf)
470 Объявляет — Index pointCount(static_cast<Index>(pointIndexLeaf->indices().size()));
471 Вызывает leaf.initializeAttributes(descriptor, pointCount, &lock)
475 Объявляет — auto attributeWriteHandle = AttributeWriteHandle<Vec3f, CompressionT>::create( leaf.attributeArray(positionIndex));
478 Объявляет — Index index = 0;
480 Объявляет — const PointIndexT *begin = static_cast<PointIndexT*>(nullptr), *end = static_cast<PointIndexT*>(nullptr);
486 Цикл — for (auto iter = pointIndexLeaf->cbeginValueOn(); iter; ++iter)
490   Объявляет — const Coord& ijk = iter.getCoord();
491   Объявляет — const Vec3d& positionCellCenter(ijk.asVec3d());
495   Вызывает pointIndexLeaf->getIndices(ijk, begin, end)
497   Цикл с условием — while (begin < end)
499     Объявляет — typename PositionArrayT::value_type positionWorldSpace;
500     Вызывает positions.getPos(*begin, positionWorldSpace)
504     Объявляет — const Vec3d positionIndexSpace = xform.worldToIndex(positionWorldSpace);
505     Объявляет — const Vec3f positionVoxelSpace(positionIndexSpace - positionCellCenter);
507     Вызывает attributeWriteHandle->set(index++, positionVoxelSpace)
509     Операция — ++begin
```

<a id="sym-1871010"></a>

## openvdb::OPENVDB_VERSION_NAME::points::createPointDataGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 526 · function

```
PointDataGridT::Ptr openvdb::OPENVDB_VERSION_NAME::points::createPointDataGrid(const std::vector<ValueT> & positions,const math::Transform & xform,const Metadata * positionDefaultValue)
```

AST · строки 526–536

```
530 Объявляет — const PointAttributeVector<ValueT> pointList(positions);
532 Объявляет — tools::PointIndexGrid::Ptr pointIndexGrid = tools::createPointIndexGrid<tools::PointIndexGrid>(pointList, xform);
534 Возвращает createPointDataGrid<CompressionT, PointDataGridT>( *pointIndexGrid, pointList, xform, positionDefaultValue)
```

<a id="sym-1871011"></a>

## openvdb::OPENVDB_VERSION_NAME::points::populateAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 544 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::populateAttribute(PointDataTreeT & tree,const PointIndexTreeT & pointIndexTree,const openvdb::Name & attributeName,const PointArrayT & data,const Index stride,const bool insertMetadata)
```

AST · строки 544–573

```
548 Объявляет — using point_conversion_internal::PopulateAttributeOp;
549 Операция — using ValueType = typename PointArrayT::value_type;
551 Объявляет — auto iter = tree.cbeginLeaf();
553 Если (!iter)
553   Завершает вызов без значения
555 Объявляет — const size_t index = iter->attributeSet().find(attributeName);
557 Если (index == AttributeSet::INVALID_POS)
558   Вызывает OPENVDB_THROW(KeyError, "Attribute not found to populate - " << attributeName << ".")
561 Если (insertMetadata)
562   Вызывает point_attribute_internal::MetadataStorage<PointDataTreeT, ValueType>::add(tree, data)
567 Объявляет — typename tree::LeafManager<PointDataTreeT> leafManager(tree);
569 Объявляет — PopulateAttributeOp<PointDataTreeT, PointIndexTreeT, PointArrayT> populate(pointIndexTree, data, index, stride);
572 Вызывает tbb::parallel_for(leafManager.leafRange(), populate)
```

<a id="sym-1871012"></a>

## openvdb::OPENVDB_VERSION_NAME::points::convertPointDataGridPosition

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 581 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::convertPointDataGridPosition(PositionAttribute & positionAttribute,const PointDataGridT & grid,const std::vector<Index64> & pointOffsets,const Index64 startOffset,const FilterT & filter,const bool inCoreOnly)
```

AST · строки 581–607

```
588 Операция — using TreeType = typename PointDataGridT::TreeType;
589 Операция — using LeafManagerT = typename tree::LeafManager<const TreeType>;
591 Объявляет — using point_conversion_internal::ConvertPointDataGridPositionOp;
593 Объявляет — const TreeType& tree = grid.tree();
594 Объявляет — auto iter = tree.cbeginLeaf();
596 Если (!iter)
596   Завершает вызов без значения
598 Объявляет — const size_t positionIndex = iter->attributeSet().find("P");
600 Вызывает positionAttribute.expand()
601 Объявляет — LeafManagerT leafManager(tree);
602 Объявляет — ConvertPointDataGridPositionOp<TreeType, PositionAttribute, FilterT> convert( positionAttribute, pointOffsets, startOffset, grid.transform(), positionIndex, filter, inCoreOnly);
605 Вызывает tbb::parallel_for(leafManager.leafRange(), convert)
606 Вызывает positionAttribute.compact()
```

<a id="sym-1871013"></a>

## openvdb::OPENVDB_VERSION_NAME::points::convertPointDataGridAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 615 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::convertPointDataGridAttribute(TypedAttribute & attribute,const PointDataTreeT & tree,const std::vector<Index64> & pointOffsets,const Index64 startOffset,const unsigned arrayIndex,const Index stride,const FilterT & filter,const bool inCoreOnly)
```

AST · строки 615–639

```
624 Операция — using LeafManagerT = typename tree::LeafManager<const PointDataTreeT>;
626 Объявляет — using point_conversion_internal::ConvertPointDataGridAttributeOp;
628 Объявляет — auto iter = tree.cbeginLeaf();
630 Если (!iter)
630   Завершает вызов без значения
632 Вызывает attribute.expand()
633 Объявляет — LeafManagerT leafManager(tree);
634 Объявляет — ConvertPointDataGridAttributeOp<PointDataTreeT, TypedAttribute, FilterT> convert( attribute, pointOffsets, startOffset, arrayIndex, stride, filter, inCoreOnly);
637 Вызывает tbb::parallel_for(leafManager.leafRange(), convert)
638 Вызывает attribute.compact()
```

<a id="sym-1871014"></a>

## openvdb::OPENVDB_VERSION_NAME::points::convertPointDataGridGroup

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 647 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::convertPointDataGridGroup(Group & group,const PointDataTreeT & tree,const std::vector<Index64> & pointOffsets,const Index64 startOffset,const AttributeSet::Descriptor::GroupIndex index,const FilterT & filter,const bool inCoreOnly)
```

AST · строки 647–671

```
655 Операция — using LeafManagerT= typename tree::LeafManager<const PointDataTreeT>;
657 Объявляет — using point_conversion_internal::ConvertPointDataGridGroupOp;
659 Объявляет — auto iter = tree.cbeginLeaf();
660 Если (!iter)
660   Завершает вызов без значения
662 Объявляет — LeafManagerT leafManager(tree);
663 Объявляет — ConvertPointDataGridGroupOp<PointDataTreeT, Group, FilterT> convert( group, pointOffsets, startOffset, index, filter, inCoreOnly);
666 Вызывает tbb::parallel_for(leafManager.leafRange(), convert)
670 Вызывает group.finalize()
```

<a id="sym-1871015"></a>

## openvdb::OPENVDB_VERSION_NAME::points::computeVoxelSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 675 · function

```
float openvdb::OPENVDB_VERSION_NAME::points::computeVoxelSize(const PositionWrapper & positions,const uint32_t pointsPerVoxel,const math::Mat4d transform,const Index decimalPlaces,InterrupterT * const interrupter)
```

AST · строки 675–839

```
681 Объявляет — using namespace point_conversion_internal;
683 Операция — struct Local { static bool voxelSizeFromVolume(const double volume, const size_t estimatedVoxelCount, float& voxelSize) { // dictated by the math::ScaleMap limit static const double minimumVoxelVolume(3e-15); static const double maximumVoxelVolume(std::numeric_limits<float>::max()); double voxelVolume = volume / static_cast<double>(estimatedVoxelCount); bool valid = true; if (voxelVolume < minimumVoxelVolume) { voxelVolume = minimumVoxelVolume; valid = false; } else if (voxelVolume > maximumVoxelVolume) { voxelVolume = maximumVoxelVolume; valid = false; } voxelSize = static_cast<float>(math::Pow(voxelVolume, 1.0/3.0)); return valid; } static float truncate(const float voxelSize, Index decPlaces) { float truncatedVoxelSize = voxelSize; // attempt to truncate from decPlaces -> 11 for (int i = decPlaces; i < 11; i++) { truncatedVoxelSize = static_cast<float>(math::Truncate(double(voxelSize), i)); if (truncatedVoxelSize != 0.0f) break; } return truncatedVoxelSize; } }
723 Если (pointsPerVoxel == 0)
723   Вызывает OPENVDB_THROW(ValueError, "Points per voxel cannot be zero.")
727 Объявляет — float voxelSize(0.1f);
729 Объявляет — const size_t numPoints = positions.size();
733 Если (numPoints <= 1)
733   Возвращает voxelSize
735 Объявляет — size_t targetVoxelCount(numPoints / size_t(pointsPerVoxel));
736 Если (targetVoxelCount == 0)
736   Операция — targetVoxelCount++
740 Объявляет — math::Mat4d inverseTransform = transform.inverse();
741 Записывает в inverseTransform значение math::unit(inverseTransform)
743 Объявляет — tbb::blocked_range<size_t> range(0, numPoints);
744 Объявляет — CalculatePositionBounds<PositionWrapper, VecT> calculateBounds(positions, inverseTransform);
745 Вызывает tbb::parallel_reduce(range, calculateBounds)
747 Объявляет — BBoxd bbox = calculateBounds.getBoundingBox();
751 Если (bbox.min() == bbox.max())
751   Возвращает voxelSize
753 Объявляет — double volume = bbox.volume();
757 Если (math::isApproxZero(volume))
758   Объявляет — Vec3d extents = bbox.extents().sorted().reversed();
759   Если (math::isApproxZero(extents[1]))
761     Записывает в volume значение extents[0]*extents[0]*extents[0]
763   Иначе
765     Записывает в volume значение extents[0]*extents[1]*extents[1]
769 Объявляет — double previousVolume = volume;
771 Если (!Local::voxelSizeFromVolume(volume, targetVoxelCount, voxelSize))
772   Вызывает OPENVDB_LOG_DEBUG("Out of range, clamping voxel size.")
773   Возвращает voxelSize
776 Объявляет — size_t previousVoxelCount(0);
777 Объявляет — size_t voxelCount(1);
779 Если (interrupter)
779   Вызывает interrupter->start("Computing voxel size")
781 Цикл с условием — while (voxelCount > previousVoxelCount)
783   Объявляет — math::Transform::Ptr newTransform;
785   Если (!math::isIdentity(transform))
790     Объявляет — math::Mat4d matrix(transform);
791     Вызывает matrix.preScale(Vec3d(voxelSize) / math::getScale(matrix))
792     Записывает в newTransform значение math::Transform::createLinearTransform(matrix)
794   Иначе
796     Записывает в newTransform значение math::Transform::createLinearTransform(voxelSize)
803   Объявляет — MaskGrid::Ptr mask = createGrid<MaskGrid>(false);
804   Вызывает mask->setTransform(newTransform)
805   Объявляет — tools::PointsToMask<MaskGrid, InterrupterT> pointMaskOp(*mask, interrupter);
806   Вызывает pointMaskOp.template addPoints<PositionWrapper, VecT>(positions)
808   Если (interrupter && util::wasInterrupted(interrupter))
808     Выходит из ближайшего цикла или switch — break;
810   Записывает в previousVoxelCount значение voxelCount
811   Записывает в voxelCount значение mask->activeVoxelCount()
812   Записывает в volume значение math::Pow3(voxelSize) * static_cast<float>(voxelCount)
816   Если (volume >= previousVolume)
816     Выходит из ближайшего цикла или switch — break;
817   Записывает в previousVolume значение volume
819   Объявляет — const float previousVoxelSize = voxelSize;
823   Если (!Local::voxelSizeFromVolume(volume, targetVoxelCount, voxelSize))
824     Записывает в voxelSize значение previousVoxelSize
825     Выходит из ближайшего цикла или switch — break;
831   Если (voxelSize / previousVoxelSize > 0.9f)
831     Выходит из ближайшего цикла или switch — break;
834 Если (interrupter)
834   Вызывает interrupter->end()
838 Возвращает Local::truncate(voxelSize, decimalPlaces)
```

<a id="sym-1871016"></a>

## openvdb::OPENVDB_VERSION_NAME::points::computeVoxelSize::Local::voxelSizeFromVolume

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 685 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::computeVoxelSize::Local::voxelSizeFromVolume(const double volume,const size_t estimatedVoxelCount,float & voxelSize)
```

AST · строки 685–707

```
690 Объявляет — static const double minimumVoxelVolume(3e-15);
691 Объявляет — static const double maximumVoxelVolume(std::numeric_limits<float>::max());
693 Объявляет — double voxelVolume = volume / static_cast<double>(estimatedVoxelCount);
694 Объявляет — bool valid = true;
696 Если (voxelVolume < minimumVoxelVolume)
697   Записывает в voxelVolume значение minimumVoxelVolume
698   Записывает в valid значение false
700 Иначе
700   Если (voxelVolume > maximumVoxelVolume)
701     Записывает в voxelVolume значение maximumVoxelVolume
702     Записывает в valid значение false
705 Записывает в voxelSize значение static_cast<float>(math::Pow(voxelVolume, 1.0/3.0))
706 Возвращает valid
```

<a id="sym-1871017"></a>

## openvdb::OPENVDB_VERSION_NAME::points::computeVoxelSize::Local::truncate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 709 · function

```
float openvdb::OPENVDB_VERSION_NAME::points::computeVoxelSize::Local::truncate(const float voxelSize,Index decPlaces)
```

AST · строки 709–720

```
711 Объявляет — float truncatedVoxelSize = voxelSize;
714 Цикл — for (int i = decPlaces; i < 11; i++)
715   Записывает в truncatedVoxelSize значение static_cast<float>(math::Truncate(double(voxelSize), i))
716   Если (truncatedVoxelSize != 0.0f)
716     Выходит из ближайшего цикла или switch — break;
719 Возвращает truncatedVoxelSize
```

<a id="sym-1871018"></a>

## openvdb::OPENVDB_VERSION_NAME::points::pointCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointCountImpl.h, строка 18 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::points::pointCount(const PointDataTreeT & tree,const FilterT & filter,const bool inCoreOnly,const bool threaded)
```

AST · строки 18–48

```
23 Операция — using LeafManagerT = tree::LeafManager<const PointDataTreeT>;
24 Операция — using LeafRangeT = typename LeafManagerT::LeafRange;
26 Объявляет — auto countLambda = [&filter, &inCoreOnly] (const LeafRangeT& range, Index64 sum) -> Index64 { for (const auto& leaf : range) { if (inCoreOnly && leaf.buffer().isOutOfCore()) continue; auto state = filter.state(leaf); if (state == index::ALL) { sum += leaf.pointCount(); } else if (state != index::NONE) { sum += iterCount(leaf.beginIndexAll(filter)); } } return sum; };
40 Объявляет — LeafManagerT leafManager(tree);
41 Если (threaded)
42   Возвращает tbb::parallel_reduce(leafManager.leafRange(), Index64(0), countLambda, [] (Index64 n, Index64 m) -> Index64 { return n + m; })
45 Иначе
46   Возвращает countLambda(leafManager.leafRange(), Index64(0))
```

<a id="sym-1871019"></a>

## openvdb::OPENVDB_VERSION_NAME::points::pointCount::__anoncaeb41fa0102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointCountImpl.h, строка 27 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::points::pointCount::__anoncaeb41fa0102(const LeafRangeT& range, Index64 sum)
```

Лямбда AST · строки 27–38

```
27 Захват лямбды — [&filter, &inCoreOnly]
28 Перебор — for (const auto& leaf : range)
29   Если (inCoreOnly && leaf.buffer().isOutOfCore())
29     Переходит к следующей итерации — continue;
30   Объявляет — auto state = filter.state(leaf);
31   Если (state == index::ALL)
32     Обновляет sum операцией += с leaf.pointCount()
33   Иначе
33     Если (state != index::NONE)
34       Обновляет sum операцией += с iterCount(leaf.beginIndexAll(filter))
37 Возвращает sum
```

<a id="sym-1871020"></a>

## openvdb::OPENVDB_VERSION_NAME::points::pointCount::__anoncaeb41fa0202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointCountImpl.h, строка 43 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::points::pointCount::__anoncaeb41fa0202(Index64 n, Index64 m)
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — []
43 Возвращает n + m
```

<a id="sym-1871021"></a>

## openvdb::OPENVDB_VERSION_NAME::points::pointOffsets

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointCountImpl.h, строка 52 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::points::pointOffsets(std::vector<Index64> & pointOffsets,const PointDataTreeT & tree,const FilterT & filter,const bool inCoreOnly,const bool threaded)
```

AST · строки 52–90

```
58 Операция — using LeafT = typename PointDataTreeT::LeafNodeType;
59 Операция — using LeafManagerT = typename tree::LeafManager<const PointDataTreeT>;
63 Вызывает pointOffsets.assign(tree.leafCount(), Index64(0))
64 Если (pointOffsets.empty())
64   Возвращает 0
68 Объявляет — LeafManagerT leafManager(tree);
69 Вызывает leafManager.foreach( [&pointOffsets, &filter, &inCoreOnly](const LeafT& leaf, size_t pos) { if (inCoreOnly && leaf.buffer().isOutOfCore()) return; auto state = filter.state(leaf); if (state == index::ALL) { pointOffsets[pos] = leaf.pointCount(); } else if (state != index::NONE) { pointOffsets[pos] = iterCount(leaf.beginIndexAll(filter)); } }, threaded)
83 Объявляет — Index64 pointOffset(pointOffsets[0]);
84 Цикл — for (size_t n = 1; n < pointOffsets.size(); n++)
85   Обновляет pointOffset операцией += с pointOffsets[n]
86   Записывает в pointOffsets[n] значение pointOffset
89 Возвращает pointOffset
```

<a id="sym-1871022"></a>

## openvdb::OPENVDB_VERSION_NAME::points::pointOffsets::__anoncaeb41fa0302

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointCountImpl.h, строка 70 · function

```
openvdb::OPENVDB_VERSION_NAME::points::pointOffsets::__anoncaeb41fa0302(const LeafT& leaf, size_t pos)
```

Лямбда AST · строки 70–78

```
70 Захват лямбды — [&pointOffsets, &filter, &inCoreOnly]
71 Если (inCoreOnly && leaf.buffer().isOutOfCore())
71   Завершает вызов без значения
72 Объявляет — auto state = filter.state(leaf);
73 Если (state == index::ALL)
74   Записывает в pointOffsets[pos] значение leaf.pointCount()
75 Иначе
75   Если (state != index::NONE)
76     Записывает в pointOffsets[pos] значение iterCount(leaf.beginIndexAll(filter))
```

<a id="sym-1871023"></a>

## openvdb::OPENVDB_VERSION_NAME::points::pointCountGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointCountImpl.h, строка 95 · function

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::points::pointCountGrid(const PointDataGridT & points,const FilterT & filter)
```

AST · строки 95–112

```
98 Операция — static_assert(std::is_integral<typename GridT::ValueType>::value || std::is_floating_point<typename GridT::ValueType>::value, "openvdb::points::pointCountGrid must return an integer or floating-point scalar grid");
102 Операция — using PointDataTreeT = typename PointDataGridT::TreeType;
103 Операция — using TreeT = typename GridT::TreeType;
105 Объявляет — typename TreeT::Ptr tree = point_mask_internal::convertPointsToScalar<TreeT, PointDataTreeT, FilterT> (points.tree(), filter);
109 Объявляет — typename GridT::Ptr grid(new GridT(tree));
110 Вызывает grid->setTransform(points.transform().copy())
111 Возвращает grid
```

<a id="sym-1871024"></a>

## openvdb::OPENVDB_VERSION_NAME::points::pointCountGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointCountImpl.h, строка 117 · function

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::points::pointCountGrid(const PointDataGridT & points,const openvdb::math::Transform & transform,const FilterT & filter)
```

AST · строки 117–132

```
121 Операция — static_assert( std::is_integral<typename GridT::ValueType>::value || std::is_floating_point<typename GridT::ValueType>::value, "openvdb::points::pointCountGrid must return an integer or floating-point scalar grid");
126 Операция — using AdapterT = TreeAdapter<typename PointDataGridT::TreeType>;
127 Объявляет — auto& nonConstPoints = const_cast<typename AdapterT::NonConstGridType&>(points);
129 Объявляет — NullDeformer deformer;
130 Возвращает point_mask_internal::convertPointsToScalar<GridT>( nonConstPoints, transform, filter, deformer)
```

<a id="sym-1871025"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_delete_internal::VectorWrapper::VectorWrapper

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointDeleteImpl.h, строка 25 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_delete_internal::VectorWrapper::VectorWrapper(const T & _data)
```

AST · строки 25–25

```
25 Инициализирует — : data(_data)
25 Пустое тело функции.
```

<a id="sym-1871026"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_delete_internal::VectorWrapper::operator bool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointDeleteImpl.h, строка 26 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_delete_internal::VectorWrapper::operator bool() const
```

Границы Ctags · строки 26–26

```
26 Возвращает index < data.size()
```

<a id="sym-1871027"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_delete_internal::VectorWrapper::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointDeleteImpl.h, строка 27 · function

```
VectorWrapper & openvdb::OPENVDB_VERSION_NAME::points::point_delete_internal::VectorWrapper::operator ++()
```

Границы Ctags · строки 27–27

```
27 Операция — index++
27 Возвращает *this
```

<a id="sym-1871028"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_delete_internal::VectorWrapper::sourceIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointDeleteImpl.h, строка 28 · function

```
Index openvdb::OPENVDB_VERSION_NAME::points::point_delete_internal::VectorWrapper::sourceIndex() const
```

AST · строки 28–28

```
28 Вызывает OPENVDB_ASSERT(*this)
28 Возвращает data[index].first
```

<a id="sym-1871029"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_delete_internal::VectorWrapper::targetIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointDeleteImpl.h, строка 29 · function

```
Index openvdb::OPENVDB_VERSION_NAME::points::point_delete_internal::VectorWrapper::targetIndex() const
```

AST · строки 29–29

```
29 Вызывает OPENVDB_ASSERT(*this)
29 Возвращает data[index].second
```

<a id="sym-1871030"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_delete_internal::DeleteByFilterOp::DeleteByFilterOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointDeleteImpl.h, строка 45 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_delete_internal::DeleteByFilterOp::DeleteByFilterOp(const FilterT & filter,const AttributeArray::ScopedRegistryLock * lock)
```

AST · строки 45–48

```
47 Инициализирует — : mFilter(filter) , mLock(lock)
48 Пустое тело функции.
```

<a id="sym-1871031"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_delete_internal::DeleteByFilterOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointDeleteImpl.h, строка 50 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_delete_internal::DeleteByFilterOp::operator ()(const LeafRangeT & range) const
```

AST · строки 50–122

```
52 Цикл — for (auto leaf = range.begin(); leaf != range.end(); ++leaf)
54   Объявляет — const size_t newSize = iterCount(leaf->template beginIndexAll<FilterT>(mFilter));
58   Если (newSize == 0)
59     Вызывает leaf->clearAttributes(/*updateValueMask=*/true, mLock)
60     Переходит к следующей итерации — continue;
65   Объявляет — const size_t currentSize = leaf->getLastValue();
66   Если (newSize == currentSize)
66     Переходит к следующей итерации — continue;
68   Объявляет — const AttributeSet& existingAttributeSet = leaf->attributeSet();
69   Объявляет — AttributeSet* newAttributeSet = new AttributeSet( existingAttributeSet, static_cast<Index>(newSize), mLock);
71   Объявляет — const size_t attributeSetSize = existingAttributeSet.size();
75   Объявляет — std::vector<AttributeArray*> newAttributeArrays;
76   Объявляет — std::vector<const AttributeArray*> existingAttributeArrays;
78   Цикл — for (size_t i = 0; i < attributeSetSize; i++)
79     Объявляет — AttributeArray* newArray = newAttributeSet->get(i);
80     Объявляет — const AttributeArray* existingArray = existingAttributeSet.getConst(i);
82     Если (!newArray->hasConstantStride() || !existingArray->hasConstantStride())
83       Вызывает OPENVDB_THROW(openvdb::NotImplementedError, "Transfer of attribute values for dynamic arrays not currently supported.")
87     Если (newArray->stride() != existingArray->stride())
88       Вызывает OPENVDB_THROW(openvdb::LookupError, "Cannot transfer attribute values with mis-matching strides.")
92     Вызывает newAttributeArrays.push_back(newArray)
93     Вызывает existingAttributeArrays.push_back(existingArray)
96   Объявляет — Index attributeIndex = 0;
97   Объявляет — std::vector<ValueType> endOffsets;
99   Вызывает endOffsets.reserve(LeafNodeT::NUM_VALUES)
103   Объявляет — std::vector<std::pair<Index, Index>> indexMapping;
104   Вызывает indexMapping.reserve(newSize)
106   Цикл — for (auto voxel = leaf->cbeginValueAll(); voxel; ++voxel)
107     Цикл — for (auto iter = leaf->beginIndexVoxel(voxel.getCoord(), mFilter); iter; ++iter)
109       Вызывает indexMapping.emplace_back(*iter, attributeIndex++)
111     Вызывает endOffsets.push_back(static_cast<ValueType>(attributeIndex))
114   Цикл — for (size_t i = 0; i < attributeSetSize; i++)
115     Объявляет — VectorWrapper indexMappingWrapper(indexMapping);
116     Вызывает newAttributeArrays[i]->copyValues(*(existingAttributeArrays[i]), indexMappingWrapper)
119   Вызывает leaf->replaceAttributeSet(newAttributeSet)
120   Вызывает leaf->setOffsets(endOffsets)
```

<a id="sym-1871032"></a>

## openvdb::OPENVDB_VERSION_NAME::points::deleteFromGroups

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointDeleteImpl.h, строка 136 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::deleteFromGroups(PointDataTreeT & pointTree,const std::vector<std::string> & groups,bool invert,bool drop)
```

AST · строки 136–188

```
141 Объявляет — const typename PointDataTreeT::LeafCIter leafIter = pointTree.cbeginLeaf();
143 Если (!leafIter)
143   Завершает вызов без значения
145 Объявляет — const openvdb::points::AttributeSet& attributeSet = leafIter->attributeSet();
146 Объявляет — const AttributeSet::Descriptor& descriptor = attributeSet.descriptor();
147 Объявляет — std::vector<std::string> availableGroups;
152 Перебор — for (const auto& groupName : groups)
153   Если (descriptor.hasGroup(groupName))
154     Вызывает availableGroups.push_back(groupName)
158 Если (availableGroups.empty())
158   Завершает вызов без значения
160 Объявляет — std::vector<std::string> empty;
161 Объявляет — std::unique_ptr<MultiGroupFilter> filter;
162 Если (invert)
163   Вызывает filter.reset(new MultiGroupFilter(groups, empty, leafIter->attributeSet()))
165 Иначе
166   Вызывает filter.reset(new MultiGroupFilter(empty, groups, leafIter->attributeSet()))
171 Объявляет — AttributeArray::ScopedRegistryLock lock;
173 Объявляет — tree::LeafManager<PointDataTreeT> leafManager(pointTree);
174 Объявляет — point_delete_internal::DeleteByFilterOp<PointDataTreeT, MultiGroupFilter> deleteOp( *filter, &lock);
176 Вызывает tbb::parallel_for(leafManager.leafRange(), deleteOp)
181 Вызывает tools::pruneInactive(pointTree)
185 Если (drop && !invert)
186   Вызывает dropGroups(pointTree, availableGroups)
```

<a id="sym-1871033"></a>

## openvdb::OPENVDB_VERSION_NAME::points::deleteFromGroup

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointDeleteImpl.h, строка 191 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::deleteFromGroup(PointDataTreeT & pointTree,const std::string & group,bool invert,bool drop)
```

AST · строки 191–199

```
196 Объявляет — std::vector<std::string> groups(1, group);
198 Вызывает deleteFromGroups(pointTree, groups, invert, drop)
```

<a id="sym-1871034"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_group_internal::CopyGroupOp::CopyGroupOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointGroupImpl.h, строка 30 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_group_internal::CopyGroupOp::CopyGroupOp(const GroupIndex & targetIndex,const GroupIndex & sourceIndex)
```

AST · строки 30–33

```
32 Инициализирует — : mTargetIndex(targetIndex) , mSourceIndex(sourceIndex)
33 Пустое тело функции.
```

<a id="sym-1871035"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_group_internal::CopyGroupOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointGroupImpl.h, строка 35 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_group_internal::CopyGroupOp::operator ()(const typename LeafManagerT::LeafRange & range) const
```

AST · строки 35–47

```
37 Цикл — for (auto leaf = range.begin(); leaf; ++leaf)
39   Объявляет — GroupHandle sourceGroup = leaf->groupHandle(mSourceIndex);
40   Объявляет — GroupWriteHandle targetGroup = leaf->groupWriteHandle(mTargetIndex);
42   Цикл — for (auto iter = leaf->beginIndexAll(); iter; ++iter)
43     Объявляет — const bool groupOn = sourceGroup.get(*iter);
44     Вызывает targetGroup.set(*iter, groupOn)
```

<a id="sym-1871036"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_group_internal::SetGroupOp::SetGroupOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointGroupImpl.h, строка 63 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_group_internal::SetGroupOp::SetGroupOp(const AttributeSet::Descriptor::GroupIndex & index)
```

AST · строки 63–64

```
64 Инициализирует — : mIndex(index)
64 Пустое тело функции.
```

<a id="sym-1871037"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_group_internal::SetGroupOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointGroupImpl.h, строка 66 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_group_internal::SetGroupOp::operator ()(const typename LeafManagerT::LeafRange & range) const
```

AST · строки 66–78

```
68 Цикл — for (auto leaf = range.begin(); leaf; ++leaf)
72   Объявляет — GroupWriteHandle group(leaf->groupWriteHandle(mIndex));
76   Вызывает group.collapse(Member)
```

<a id="sym-1871038"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_group_internal::SetGroupFromIndexOp::SetGroupFromIndexOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointGroupImpl.h, строка 96 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_group_internal::SetGroupFromIndexOp::SetGroupFromIndexOp(const PointIndexTreeT & indexTree,const MembershipArray & membership,const GroupIndex & index)
```

AST · строки 96–101

```
99 Инициализирует — : mIndexTree(indexTree) , mMembership(membership) , mIndex(index)
101 Пустое тело функции.
```

<a id="sym-1871039"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_group_internal::SetGroupFromIndexOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointGroupImpl.h, строка 103 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_group_internal::SetGroupFromIndexOp::operator ()(const typename LeafManagerT::LeafRange & range) const
```

AST · строки 103–136

```
105 Цикл — for (auto leaf = range.begin(); leaf; ++leaf)
109   Объявляет — const PointIndexLeafNode* pointIndexLeaf = mIndexTree.probeConstLeaf(leaf->origin());
111   Если (!pointIndexLeaf)
111     Переходит к следующей итерации — continue;
115   Объявляет — GroupWriteHandle group(leaf->groupWriteHandle(mIndex));
119   Объявляет — Index64 index = 0;
121   Объявляет — const IndexArray& indices = pointIndexLeaf->indices();
123   Перебор — for (const Index64 i: indices)
124     Если (Remove)
125       Вызывает group.set(static_cast<Index>(index), mMembership[i])
126     Иначе
126       Если (mMembership[i] == short(1))
127         Вызывает group.set(static_cast<Index>(index), short(1))
129     Операция — index++
134   Вызывает group.compact()
```

<a id="sym-1871040"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_group_internal::SetGroupByFilterOp::SetGroupByFilterOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointGroupImpl.h, строка 154 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_group_internal::SetGroupByFilterOp::SetGroupByFilterOp(const GroupIndex & index,const FilterT & filter)
```

AST · строки 154–156

```
155 Инициализирует — : mIndex(index) , mFilter(filter)
156 Пустое тело функции.
```

<a id="sym-1871041"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_group_internal::SetGroupByFilterOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointGroupImpl.h, строка 158 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_group_internal::SetGroupByFilterOp::operator ()(const typename LeafManagerT::LeafRange & range) const
```

AST · строки 158–176

```
160 Цикл — for (auto leaf = range.begin(); leaf; ++leaf)
164   Объявляет — GroupWriteHandle group(leaf->groupWriteHandle(mIndex));
166   Объявляет — auto iter = leaf->template beginIndex<IterT, FilterT>(mFilter);
168   Цикл — for (; iter; ++iter)
169     Вызывает group.set(*iter, true)
174   Вызывает group.compact()
```

<a id="sym-1871042"></a>

## openvdb::OPENVDB_VERSION_NAME::points::deleteMissingPointGroups

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointGroupImpl.h, строка 195 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::deleteMissingPointGroups(std::vector<std::string> & groups,const AttributeSet::Descriptor & descriptor)
```

AST · строки 195–202

```
198 Цикл — for (auto it = groups.begin(); it != groups.end();)
199   Если (!descriptor.hasGroup(*it))
199     Записывает в it значение groups.erase(it)
200   Иначе
200     Операция — ++it
```

<a id="sym-1871043"></a>

## openvdb::OPENVDB_VERSION_NAME::points::appendGroup

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointGroupImpl.h, строка 209 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::appendGroup(PointDataTreeT & tree,const Name & group)
```

AST · строки 209–273

```
211 Если (group.empty())
212   Вызывает OPENVDB_THROW(KeyError, "Cannot use an empty group name as a key.")
215 Объявляет — auto iter = tree.cbeginLeaf();
217 Если (!iter)
217   Завершает вызов без значения
219 Объявляет — const AttributeSet& attributeSet = iter->attributeSet();
220 Объявляет — auto descriptor = attributeSet.descriptorPtr();
224 Если (descriptor->hasGroup(group))
224   Завершает вызов без значения
226 Объявляет — const bool hasUnusedGroup = descriptor->unusedGroups() > 0;
230 Если (!hasUnusedGroup)
234   Объявляет — const Name groupName = descriptor->uniqueName("__group");
236   Записывает в descriptor значение descriptor->duplicateAppend(groupName, GroupAttributeArray::attributeType())
237   Объявляет — const size_t pos = descriptor->find(groupName);
241   Объявляет — tree::LeafManager<PointDataTreeT> leafManager(tree);
242   Вызывает leafManager.foreach( [&](typename PointDataTreeT::LeafNodeType& leaf, size_t /*idx*/) { auto expected = leaf.attributeSet().descriptorPtr(); leaf.appendAttribute(*expected, descriptor, pos); }, /*threaded=*/true )
249 Иначе
252   Вызывает makeDescriptorUnique(tree)
253   Записывает в descriptor значение attributeSet.descriptorPtr()
258 Вызывает OPENVDB_ASSERT(descriptor->unusedGroups() > 0)
262 Объявляет — const size_t offset = descriptor->unusedGroupOffset();
266 Вызывает descriptor->setGroup(group, offset)
272 Если (hasUnusedGroup)
272   Вызывает setGroup(tree, group, false)
```

<a id="sym-1871044"></a>

## openvdb::OPENVDB_VERSION_NAME::points::appendGroup::__anon7377037e0102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointGroupImpl.h, строка 243 · function

```
openvdb::OPENVDB_VERSION_NAME::points::appendGroup::__anon7377037e0102(typename PointDataTreeT::LeafNodeType& leaf, size_t )
```

Лямбда AST · строки 243–246

```
243 Захват лямбды — [&]
244 Объявляет — auto expected = leaf.attributeSet().descriptorPtr();
245 Вызывает leaf.appendAttribute(*expected, descriptor, pos)
```

<a id="sym-1871045"></a>

## openvdb::OPENVDB_VERSION_NAME::points::appendGroups

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointGroupImpl.h, строка 280 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::appendGroups(PointDataTreeT & tree,const std::vector<Name> & groups)
```

AST · строки 280–289

```
286 Перебор — for (const Name& name : groups)
287   Вызывает appendGroup(tree, name)
```

<a id="sym-1871046"></a>

## openvdb::OPENVDB_VERSION_NAME::points::dropGroup

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointGroupImpl.h, строка 296 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::dropGroup(PointDataTreeT & tree,const Name & group,const bool compact)
```

AST · строки 296–322

```
298 Операция — using Descriptor = AttributeSet::Descriptor;
300 Если (group.empty())
301   Вызывает OPENVDB_THROW(KeyError, "Cannot use an empty group name as a key.")
304 Объявляет — auto iter = tree.cbeginLeaf();
306 Если (!iter)
306   Завершает вызов без значения
308 Объявляет — const AttributeSet& attributeSet = iter->attributeSet();
312 Вызывает makeDescriptorUnique(tree)
313 Объявляет — Descriptor::Ptr descriptor = attributeSet.descriptorPtr();
317 Вызывает descriptor->dropGroup(group)
319 Если (compact)
320   Вызывает compactGroups(tree)
```

<a id="sym-1871047"></a>

## openvdb::OPENVDB_VERSION_NAME::points::dropGroups

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointGroupImpl.h, строка 329 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::dropGroups(PointDataTreeT & tree,const std::vector<Name> & groups)
```

AST · строки 329–339

```
332 Перебор — for (const Name& name : groups)
333   Вызывает dropGroup(tree, name, /*compact=*/false)
338 Вызывает compactGroups(tree)
```

<a id="sym-1871048"></a>

## openvdb::OPENVDB_VERSION_NAME::points::dropGroups

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointGroupImpl.h, строка 346 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::dropGroups(PointDataTreeT & tree)
```

AST · строки 346–370

```
348 Операция — using Descriptor = AttributeSet::Descriptor;
350 Объявляет — auto iter = tree.cbeginLeaf();
352 Если (!iter)
352   Завершает вызов без значения
354 Объявляет — const AttributeSet& attributeSet = iter->attributeSet();
358 Вызывает makeDescriptorUnique(tree)
359 Объявляет — Descriptor::Ptr descriptor = attributeSet.descriptorPtr();
361 Вызывает descriptor->clearGroups()
365 Объявляет — std::vector<size_t> indices = attributeSet.groupAttributeIndices();
369 Вызывает dropAttributes(tree, indices)
```

<a id="sym-1871049"></a>

## openvdb::OPENVDB_VERSION_NAME::points::compactGroups

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointGroupImpl.h, строка 377 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::compactGroups(PointDataTreeT & tree)
```

AST · строки 377–431

```
379 Операция — using Descriptor = AttributeSet::Descriptor;
380 Операция — using GroupIndex = Descriptor::GroupIndex;
381 Операция — using LeafManagerT = typename tree::template LeafManager<PointDataTreeT>;
383 Объявляет — using point_group_internal::CopyGroupOp;
385 Объявляет — auto iter = tree.cbeginLeaf();
387 Если (!iter)
387   Завершает вызов без значения
389 Объявляет — const AttributeSet& attributeSet = iter->attributeSet();
393 Если (!attributeSet.descriptor().canCompactGroups())
393   Завершает вызов без значения
397 Вызывает makeDescriptorUnique(tree)
398 Объявляет — Descriptor::Ptr descriptor = attributeSet.descriptorPtr();
404 Объявляет — Name sourceName;
405 Объявляет — size_t sourceOffset, targetOffset;
407 Цикл с условием — while (descriptor->requiresGroupMove(sourceName, sourceOffset, targetOffset))
409   Объявляет — const GroupIndex sourceIndex = attributeSet.groupIndex(sourceOffset);
410   Объявляет — const GroupIndex targetIndex = attributeSet.groupIndex(targetOffset);
412   Объявляет — CopyGroupOp<PointDataTreeT> copy(targetIndex, sourceIndex);
413   Объявляет — LeafManagerT leafManager(tree);
414   Вызывает tbb::parallel_for(leafManager.leafRange(), copy)
416   Вызывает descriptor->setGroup(sourceName, targetOffset)
421 Объявляет — const std::vector<size_t> indices = attributeSet.groupAttributeIndices();
423 Объявляет — const size_t totalAttributesToDrop = descriptor->unusedGroups() / descriptor->groupBits();
425 Вызывает OPENVDB_ASSERT(totalAttributesToDrop <= indices.size())
427 Объявляет — const std::vector<size_t> indicesToDrop(indices.end() - totalAttributesToDrop, indices.end());
430 Вызывает dropAttributes(tree, indicesToDrop)
```

<a id="sym-1871050"></a>

## openvdb::OPENVDB_VERSION_NAME::points::setGroup

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointGroupImpl.h, строка 438 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::setGroup(PointDataTreeT & tree,const PointIndexTreeT & indexTree,const std::vector<short> & membership,const Name & group,const bool remove)
```

AST · строки 438–501

```
444 Операция — using Descriptor = AttributeSet::Descriptor;
445 Операция — using LeafManagerT = typename tree::LeafManager<PointDataTreeT>;
446 Объявляет — using point_group_internal::SetGroupFromIndexOp;
448 Объявляет — auto iter = tree.cbeginLeaf();
449 Если (!iter)
449   Завершает вызов без значения
451 Объявляет — const AttributeSet& attributeSet = iter->attributeSet();
452 Объявляет — const Descriptor& descriptor = attributeSet.descriptor();
454 Если (!descriptor.hasGroup(group))
455   Вызывает OPENVDB_THROW(LookupError, "Group must exist on Tree before defining membership.")
464 Операция — using IndexTreeManager = tree::LeafManager<const PointIndexTreeT>;
465 Объявляет — IndexTreeManager leafManager(indexTree);
467 Объявляет — const int64_t max = tbb::parallel_reduce(leafManager.leafRange(), -1, [](const typename IndexTreeManager::LeafRange& range, int64_t value) -> int64_t { for (auto leaf = range.begin(); leaf; ++leaf) { auto it = std::max_element(leaf->indices().begin(), leaf->indices().end()); value = std::max(value, static_cast<int64_t>(*it)); } return value; }, [](const int64_t a, const int64_t b) { return std::max(a, b); } );
480 Если (max != -1 && membership.size() <= static_cast<size_t>(max))
481   Вызывает OPENVDB_THROW(IndexError, "Group membership vector size must be larger than " " the maximum index within the provided index tree.")
486 Объявляет — const Descriptor::GroupIndex index = attributeSet.groupIndex(group);
487 Объявляет — LeafManagerT leafManager(tree);
491 Если (remove)
492   Объявляет — SetGroupFromIndexOp<PointDataTreeT, PointIndexTreeT, true> set(indexTree, membership, index);
494   Вызывает tbb::parallel_for(leafManager.leafRange(), set)
496 Иначе
497   Объявляет — SetGroupFromIndexOp<PointDataTreeT, PointIndexTreeT, false> set(indexTree, membership, index);
499   Вызывает tbb::parallel_for(leafManager.leafRange(), set)
```

<a id="sym-1871051"></a>

## openvdb::OPENVDB_VERSION_NAME::points::setGroup::__anon7377037e0202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointGroupImpl.h, строка 468 · function

```
int64_t openvdb::OPENVDB_VERSION_NAME::points::setGroup::__anon7377037e0202(const typename IndexTreeManager::LeafRange& range, int64_t value)
```

Лямбда AST · строки 468–474

```
468 Захват лямбды — []
469 Цикл — for (auto leaf = range.begin(); leaf; ++leaf)
470   Объявляет — auto it = std::max_element(leaf->indices().begin(), leaf->indices().end());
471   Записывает в value значение std::max(value, static_cast<int64_t>(*it))
473 Возвращает value
```

<a id="sym-1871052"></a>

## openvdb::OPENVDB_VERSION_NAME::points::setGroup::__anon7377037e0302

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointGroupImpl.h, строка 475 · function

```
openvdb::OPENVDB_VERSION_NAME::points::setGroup::__anon7377037e0302(const int64_t a, const int64_t b)
```

Лямбда AST · строки 475–477

```
475 Захват лямбды — []
476 Возвращает std::max(a, b)
```

<a id="sym-1871053"></a>

## openvdb::OPENVDB_VERSION_NAME::points::setGroup

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointGroupImpl.h, строка 508 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::setGroup(PointDataTreeT & tree,const Name & group,const bool member)
```

AST · строки 508–535

```
512 Операция — using Descriptor = AttributeSet::Descriptor;
513 Операция — using LeafManagerT = typename tree::LeafManager<PointDataTreeT>;
515 Объявляет — using point_group_internal::SetGroupOp;
517 Объявляет — auto iter = tree.cbeginLeaf();
519 Если (!iter)
519   Завершает вызов без значения
521 Объявляет — const AttributeSet& attributeSet = iter->attributeSet();
522 Объявляет — const Descriptor& descriptor = attributeSet.descriptor();
524 Если (!descriptor.hasGroup(group))
525   Вызывает OPENVDB_THROW(LookupError, "Group must exist on Tree before defining membership.")
528 Объявляет — const Descriptor::GroupIndex index = attributeSet.groupIndex(group);
529 Объявляет — LeafManagerT leafManager(tree);
533 Если (member)
533   Вызывает tbb::parallel_for(leafManager.leafRange(), SetGroupOp<PointDataTreeT, true>(index))
534 Иначе
534   Вызывает tbb::parallel_for(leafManager.leafRange(), SetGroupOp<PointDataTreeT, false>(index))
```

<a id="sym-1871054"></a>

## openvdb::OPENVDB_VERSION_NAME::points::setGroupByFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointGroupImpl.h, строка 542 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::setGroupByFilter(PointDataTreeT & tree,const Name & group,const FilterT & filter)
```

AST · строки 542–570

```
546 Операция — using Descriptor = AttributeSet::Descriptor;
547 Операция — using LeafManagerT = typename tree::LeafManager<PointDataTreeT>;
549 Объявляет — using point_group_internal::SetGroupByFilterOp;
551 Объявляет — auto iter = tree.cbeginLeaf();
553 Если (!iter)
553   Завершает вызов без значения
555 Объявляет — const AttributeSet& attributeSet = iter->attributeSet();
556 Объявляет — const Descriptor& descriptor = attributeSet.descriptor();
558 Если (!descriptor.hasGroup(group))
559   Вызывает OPENVDB_THROW(LookupError, "Group must exist on Tree before defining membership.")
562 Объявляет — const Descriptor::GroupIndex index = attributeSet.groupIndex(group);
566 Объявляет — SetGroupByFilterOp<PointDataTreeT, FilterT> set(index, filter);
567 Объявляет — LeafManagerT leafManager(tree);
569 Вызывает tbb::parallel_for(leafManager.leafRange(), set)
```

<a id="sym-1871055"></a>

## openvdb::OPENVDB_VERSION_NAME::points::setGroupByRandomTarget

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointGroupImpl.h, строка 577 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::setGroupByRandomTarget(PointDataTreeT & tree,const Name & group,const Index64 targetPoints,const unsigned int seed=0)
```

AST · строки 577–587

```
582 Операция — using RandomFilter = RandomLeafFilter<PointDataTreeT, std::mt19937>;
584 Объявляет — RandomFilter filter(tree, targetPoints, seed);
586 Вызывает setGroupByFilter<PointDataTreeT, RandomFilter>(tree, group, filter)
```

<a id="sym-1871056"></a>

## openvdb::OPENVDB_VERSION_NAME::points::setGroupByRandomPercentage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointGroupImpl.h, строка 594 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::setGroupByRandomPercentage(PointDataTreeT & tree,const Name & group,const float percentage=10.0f,const unsigned int seed=0)
```

AST · строки 594–607

```
599 Операция — using RandomFilter = RandomLeafFilter<PointDataTreeT, std::mt19937>;
601 Объявляет — const int currentPoints = static_cast<int>(pointCount(tree));
602 Объявляет — const int targetPoints = int(math::Round((percentage * float(currentPoints))/100.0f));
604 Объявляет — RandomFilter filter(tree, targetPoints, seed);
606 Вызывает setGroupByFilter<PointDataTreeT, RandomFilter>(tree, group, filter)
```

<a id="sym-1871057"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_mask_internal::voxelSum

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMaskImpl.h, строка 22 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_mask_internal::voxelSum(LeafT & leaf,const Index offset,const typename LeafT::ValueType & value)
```

AST · строки 22–25

```
24 Вызывает leaf.modifyValue(offset, tools::valxform::SumOp<typename LeafT::ValueType>(value))
```

<a id="sym-1871058"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_mask_internal::voxelSum

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMaskImpl.h, строка 31 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_mask_internal::voxelSum(PointDataLeafNode<T,Log2Dim> & leaf,const Index offset,const typename PointDataLeafNode<T,Log2Dim>::ValueType & value)
```

AST · строки 31–35

```
34 Вызывает leaf.setOffsetOn(offset, leaf.getValue(offset) + value)
```

<a id="sym-1871059"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_mask_internal::GridCombinerOp::GridCombinerOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMaskImpl.h, строка 50 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_mask_internal::GridCombinerOp::GridCombinerOp(GridT & grid)
```

AST · строки 50–51

```
51 Инициализирует — : mTree(grid.tree())
51 Пустое тело функции.
```

<a id="sym-1871060"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_mask_internal::GridCombinerOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMaskImpl.h, строка 53 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_mask_internal::GridCombinerOp::operator ()(const GridT & grid)
```

AST · строки 53–70

```
55 Цикл — for (auto leaf = grid.tree().beginLeaf(); leaf; ++leaf)
56   Объявляет — auto* newLeaf = mTree.probeLeaf(leaf->origin());
57   Если (!newLeaf)
59     Объявляет — auto& tree = const_cast<GridT&>(grid).tree();
60     Вызывает mTree.addLeaf(tree.template stealNode<LeafT>(leaf->origin(), zeroVal<ValueType>(), false))
63   Иначе
65     Цикл — for (auto iter = leaf->cbeginValueOn(); iter; ++iter)
66       Вызывает voxelSum(*newLeaf, iter.offset(), ValueType(*iter))
```

<a id="sym-1871061"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_mask_internal::PointsToScalarOp::PointsToScalarOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMaskImpl.h, строка 87 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_mask_internal::PointsToScalarOp::PointsToScalarOp(const PointDataTreeT & tree,const FilterT & filter)
```

AST · строки 87–90

```
89 Инициализирует — : mPointDataAccessor(tree) , mFilter(filter)
90 Пустое тело функции.
```

<a id="sym-1871062"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_mask_internal::PointsToScalarOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMaskImpl.h, строка 92 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_mask_internal::PointsToScalarOp::operator ()(LeafT & leaf,size_t) const
```

AST · строки 92–110

```
95 Объявляет — const auto* const pointLeaf = mPointDataAccessor.probeConstLeaf(leaf.origin());
97 Вызывает OPENVDB_ASSERT(pointLeaf)
99 Цикл — for (auto value = leaf.beginValueOn(); value; ++value)
100   Объявляет — const auto iter = pointLeaf->beginIndexVoxel(value.getCoord(), mFilter);
101   Если (IsBool)
102     Если (!iter)
102       Вызывает value.setValueOn(false)
104   Иначе
105     Объявляет — const Index64 count = points::iterCount(iter);
106     Если (count > Index64(0))
106       Вызывает value.setValue(ValueT(count))
107     Иначе
107       Вызывает value.setValueOn(false)
```

<a id="sym-1871063"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_mask_internal::PointsToTransformedScalarOp::PointsToTransformedScalarOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMaskImpl.h, строка 128 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_mask_internal::PointsToTransformedScalarOp::PointsToTransformedScalarOp(const math::Transform & targetTransform,const math::Transform & sourceTransform,const FilterT & filter,const DeformerT & deformer,CombinableT & combinable)
```

AST · строки 128–137

```
133 Инициализирует — : mTargetTransform(targetTransform) , mSourceTransform(sourceTransform) , mFilter(filter) , mDeformer(deformer) , mCombinable(combinable)
137 Пустое тело функции.
```

<a id="sym-1871064"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_mask_internal::PointsToTransformedScalarOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMaskImpl.h, строка 139 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_mask_internal::PointsToTransformedScalarOp::operator ()(const PointDataLeafT & leaf,size_t idx) const
```

AST · строки 139–179

```
141 Объявляет — DeformerT deformer(mDeformer);
143 Объявляет — auto& grid = mCombinable.local();
144 Объявляет — auto& countTree = grid.tree();
145 Объявляет — tree::ValueAccessor<typename GridT::TreeType> accessor(countTree);
147 Вызывает deformer.reset(leaf, idx)
149 Объявляет — auto handle = HandleT::create(leaf.constAttributeArray("P"));
151 Цикл — for (auto iter = leaf.beginIndexOn(mFilter); iter; iter++)
155   Объявляет — Vec3d position = handle->get(*iter) + iter.getCoord().asVec3d();
160   Если (DeformerTraits<DeformerT>::IndexSpace)
161     Вызывает deformer.template apply<decltype(iter)>(position, iter)
162     Записывает в position значение mSourceTransform.indexToWorld(position)
164   Иначе
165     Записывает в position значение mSourceTransform.indexToWorld(position)
166     Вызывает deformer.template apply<decltype(iter)>(position, iter)
171   Объявляет — const Coord ijk = mTargetTransform.worldToIndexCellCentered(position);
175   Объявляет — auto* newLeaf = accessor.touchLeaf(ijk);
176   Вызывает OPENVDB_ASSERT(newLeaf)
177   Вызывает voxelSum(*newLeaf, newLeaf->coordToOffset(ijk), ValueT(1))
```

<a id="sym-1871065"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_mask_internal::convertPointsToScalar

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMaskImpl.h, строка 191 · function

```
TreeT::Ptr openvdb::OPENVDB_VERSION_NAME::points::point_mask_internal::convertPointsToScalar(const PointDataTreeT & points,const FilterT & filter,bool threaded=true)
```

AST · строки 191–230

```
196 Объявляет — using point_mask_internal::PointsToScalarOp;
198 Операция — using ValueT = typename TreeT::ValueType;
202 Объявляет — typename TreeT::Ptr tree(new TreeT(/*background=*/false));
203 Вызывает tree->topologyUnion(points)
207 Если (points.leafCount() == 0)
207   Возвращает tree
211 Если (std::is_same<ValueT, bool>::value && filter.state() == index::ALL)
211   Возвращает tree
215 Объявляет — tree::LeafManager<TreeT> leafManager(*tree);
217 Если (filter.state() == index::ALL)
218   Объявляет — NullFilter nullFilter;
219   Объявляет — PointsToScalarOp<TreeT, PointDataTreeT, NullFilter> pointsToScalarOp( points, nullFilter);
221   Вызывает leafManager.foreach(pointsToScalarOp, threaded)
222 Иначе
224   Объявляет — PointsToScalarOp<TreeT, PointDataTreeT, FilterT> pointsToScalarOp( points, filter);
226   Вызывает leafManager.foreach(pointsToScalarOp, threaded)
229 Возвращает tree
```

<a id="sym-1871066"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_mask_internal::convertPointsToScalar

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMaskImpl.h, строка 234 · function

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::points::point_mask_internal::convertPointsToScalar(PointDataGridT & points,const math::Transform & transform,const FilterT & filter,const DeformerT & deformer,bool threaded=true)
```

AST · строки 234–289

```
241 Объявляет — using point_mask_internal::PointsToTransformedScalarOp;
242 Объявляет — using point_mask_internal::GridCombinerOp;
244 Операция — using CombinerOpT = GridCombinerOp<GridT>;
245 Операция — using CombinableT = typename GridCombinerOp<GridT>::CombinableT;
247 Объявляет — typename GridT::Ptr grid = GridT::create();
248 Вызывает grid->setTransform(transform.copy())
252 Объявляет — const math::Transform& pointsTransform = points.constTransform();
254 Если (transform == pointsTransform && std::is_same<NullDeformer, DeformerT>())
255   Операция — using TreeT = typename GridT::TreeType;
256   Объявляет — typename TreeT::Ptr tree = convertPointsToScalar<TreeT>(points.tree(), filter, threaded);
258   Вызывает grid->setTree(tree)
259   Возвращает grid
264 Если (points.constTree().leafCount() == 0)
264   Возвращает grid
268 Объявляет — CombinableT combiner;
270 Объявляет — tree::LeafManager<typename PointDataGridT::TreeType> leafManager(points.tree());
272 Если (filter.state() == index::ALL)
273   Объявляет — NullFilter nullFilter;
274   Объявляет — PointsToTransformedScalarOp<GridT, PointDataGridT, NullFilter, DeformerT> pointsToScalarOp( transform, pointsTransform, nullFilter, deformer, combiner);
276   Вызывает leafManager.foreach(pointsToScalarOp, threaded)
277 Иначе
278   Объявляет — PointsToTransformedScalarOp<GridT, PointDataGridT, FilterT, DeformerT> pointsToScalarOp( transform, pointsTransform, filter, deformer, combiner);
280   Вызывает leafManager.foreach(pointsToScalarOp, threaded)
285 Объявляет — CombinerOpT combineOp(*grid);
286 Вызывает combiner.combine_each(combineOp)
288 Возвращает grid
```

<a id="sym-1871067"></a>

## openvdb::OPENVDB_VERSION_NAME::points::convertPointsToMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMaskImpl.h, строка 302 · function

```
openvdb::OPENVDB_VERSION_NAME::points::convertPointsToMask(const PointDataTreeT & tree,const FilterT & filter,bool threaded)
```

AST · строки 302–308

```
306 Возвращает point_mask_internal::convertPointsToScalar<MaskTreeT>( tree, filter, threaded)
```

<a id="sym-1871068"></a>

## openvdb::OPENVDB_VERSION_NAME::points::convertPointsToMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMaskImpl.h, строка 314 · function

```
openvdb::OPENVDB_VERSION_NAME::points::convertPointsToMask(const PointDataGridT & points,const FilterT & filter,bool threaded)
```

AST · строки 314–329

```
319 Операция — using PointDataTreeT = typename PointDataGridT::TreeType;
320 Операция — using MaskTreeT = typename MaskGridT::TreeType;
322 Объявляет — typename MaskTreeT::Ptr tree = convertPointsToMask<PointDataTreeT, MaskTreeT, FilterT> (points.tree(), filter, threaded);
326 Объявляет — typename MaskGridT::Ptr grid(new MaskGridT(tree));
327 Вызывает grid->setTransform(points.transform().copy())
328 Возвращает grid
```

<a id="sym-1871069"></a>

## openvdb::OPENVDB_VERSION_NAME::points::convertPointsToMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMaskImpl.h, строка 335 · function

```
std::enable_if<std::is_same<typename MaskT::ValueType,bool>::value,typename MaskT::Ptr>::type openvdb::OPENVDB_VERSION_NAME::points::convertPointsToMask(const PointDataGridT & points,const openvdb::math::Transform & transform,const FilterT & filter,bool threaded)
```

AST · строки 335–348

```
342 Операция — using AdapterT = TreeAdapter<typename PointDataGridT::TreeType>;
343 Объявляет — auto& nonConstPoints = const_cast<typename AdapterT::NonConstGridType&>(points);
345 Объявляет — NullDeformer deformer;
346 Возвращает point_mask_internal::convertPointsToScalar<MaskT>( nonConstPoints, transform, filter, deformer, threaded)
```

<a id="sym-1871070"></a>

## openvdb::OPENVDB_VERSION_NAME::points::CachedDeformer::Cache::Leaf::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 39 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::CachedDeformer::Cache::Leaf::clear()
```

AST · строки 39–43

```
40 Вызывает vecData.clear()
41 Вызывает mapData.clear()
42 Записывает в totalSize значение 0
```

<a id="sym-1871071"></a>

## openvdb::OPENVDB_VERSION_NAME::points::CachedDeformer::CachedDeformer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 54 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::CachedDeformer::CachedDeformer(Cache & cache)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871102)

Комментарий исходника

```
Cache is expected to be persistent for the lifetime of the CachedDeformer
```

<a id="sym-1871072"></a>

## openvdb::OPENVDB_VERSION_NAME::points::CachedDeformer::evaluate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 62 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::CachedDeformer::evaluate(PointDataGridT & grid,DeformerT & deformer,const FilterT & filter,bool threaded=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871103)

Комментарий исходника

```
Caches the result of evaluating the supplied point grid using the deformer and filter
@param grid         the points to be moved
@param deformer     the deformer to apply to the points
@param filter       the point filter to use when evaluating the points
@param threaded     enable or disable threading  (threading is enabled by default)
```

<a id="sym-1871073"></a>

## openvdb::OPENVDB_VERSION_NAME::points::CachedDeformer::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 68 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::CachedDeformer::reset(const LeafT & leaf,size_t idx)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871105)

Комментарий исходника

```
Stores pointers to the vector or map and optionally expands the map into a vector
@throw IndexError if idx is out-of-range of the leafs in the cache
```

<a id="sym-1871074"></a>

## openvdb::OPENVDB_VERSION_NAME::points::CachedDeformer::apply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 72 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::CachedDeformer::apply(Vec3d & position,const IndexIterT & iter) const
```

[Разбор связанной реализации](symbols-1872.md#sym-1871106)

Комментарий исходника

```
Retrieve the new position from the cache
```

<a id="sym-1871075"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::BuildMoveMapsOp::BuildMoveMapsOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 111 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::BuildMoveMapsOp::BuildMoveMapsOp(const DeformerT & deformer,GlobalPointIndexMap & globalMoveLeafMap,LocalPointIndexMap & localMoveLeafMap,const LeafMap & targetLeafMap,const math::Transform & targetTransform,const math::Transform & sourceTransform,const FilterT & filter)
```

AST · строки 111–124

```
118 Инициализирует — : mDeformer(deformer) , mGlobalMoveLeafMap(globalMoveLeafMap) , mLocalMoveLeafMap(localMoveLeafMap) , mTargetLeafMap(targetLeafMap) , mTargetTransform(targetTransform) , mSourceTransform(sourceTransform) , mFilter(filter)
124 Пустое тело функции.
```

<a id="sym-1871076"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::BuildMoveMapsOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 126 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::BuildMoveMapsOp::operator ()(LeafT & leaf,size_t idx) const
```

AST · строки 126–185

```
128 Объявляет — DeformerT deformer(mDeformer);
129 Вызывает deformer.reset(leaf, idx)
133 Объявляет — Coord sourceLeafOrigin = leaf.origin();
135 Объявляет — auto sourceHandle = AttributeWriteHandle<Vec3f>::create(leaf.attributeArray("P"));
137 Цикл — for (auto iter = leaf.beginIndexOn(mFilter); iter; iter++)
139   Объявляет — const bool useIndexSpace = DeformerTraits<DeformerT>::IndexSpace;
143   Объявляет — Vec3d positionIS = sourceHandle->get(*iter) + iter.getCoord().asVec3d();
144   Если (useIndexSpace)
145     Вызывает deformer.apply(positionIS, iter)
150   Объявляет — Vec3d positionWS = mSourceTransform.indexToWorld(positionIS);
151   Если (!useIndexSpace)
152     Вызывает deformer.apply(positionWS, iter)
157   Записывает в positionIS значение mTargetTransform.worldToIndex(positionWS)
161   Объявляет — Coord targetVoxel = Coord::round(positionIS);
162   Объявляет — Index targetOffset = LeafT::coordToOffset(targetVoxel);
166   Объявляет — Vec3d voxelPosition(positionIS - targetVoxel.asVec3d());
167   Вызывает sourceHandle->set(*iter, voxelPosition)
171   Объявляет — Coord targetLeafOrigin = targetVoxel & ~(LeafT::DIM - 1);
172   Вызывает OPENVDB_ASSERT(mTargetLeafMap.find(targetLeafOrigin) != mTargetLeafMap.end())
173   Объявляет — const LeafIndex targetLeafOffset(mTargetLeafMap.at(targetLeafOrigin));
177   Если (targetLeafOrigin == sourceLeafOrigin)
178     Вызывает mLocalMoveLeafMap[targetLeafOffset].emplace_back(targetOffset, *iter)
180   Иначе
181     Вызывает mGlobalMoveLeafMap[targetLeafOffset].push_back(IndexTriple( LeafIndex(static_cast<LeafIndex>(idx)), targetOffset, *iter))
```

<a id="sym-1871077"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::indexOffsetFromVoxel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 199 · function

```
Index openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::indexOffsetFromVoxel(const Index voxelOffset,const LeafT & leaf,IndexArray & offsets)
```

AST · строки 199–210

```
205 Объявляет — Index targetOffset = offsets[voxelOffset]++;
206 Если (voxelOffset > 0)
207   Обновляет targetOffset операцией += с static_cast<Index>(leaf.getValue(voxelOffset - 1))
209 Возвращает targetOffset
```

<a id="sym-1871078"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::GlobalMovePointsOp::GlobalMovePointsOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 221 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::GlobalMovePointsOp::GlobalMovePointsOp(LeafOffsetArray & offsetMap,LeafManagerT & sourceLeafManager,const Index attributeIndex,const GlobalPointIndexMap & moveLeafMap,const GlobalPointIndexIndices & moveLeafIndices)
```

AST · строки 221–230

```
226 Инициализирует — : mOffsetMap(offsetMap) , mSourceLeafManager(sourceLeafManager) , mAttributeIndex(attributeIndex) , mMoveLeafMap(moveLeafMap) , mMoveLeafIndices(moveLeafIndices)
230 Пустое тело функции.
```

<a id="sym-1871079"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::GlobalMovePointsOp::CopyIterator::CopyIterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 236 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::GlobalMovePointsOp::CopyIterator::CopyIterator(const LeafT & leaf,const IndexArray & sortedIndices,const IndexTripleArray & moveIndices,IndexArray & offsets)
```

AST · строки 236–241

```
238 Инициализирует — : mLeaf(leaf) , mSortedIndices(sortedIndices) , mMoveIndices(moveIndices) , mOffsets(offsets)
241 Пустое тело функции.
```

<a id="sym-1871080"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::GlobalMovePointsOp::CopyIterator::operator bool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 243 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::GlobalMovePointsOp::CopyIterator::operator bool() const
```

Возвращает результат bool с аргументами mIt. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 243–243

```
243 Возвращает bool(mIt)
```

<a id="sym-1871081"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::GlobalMovePointsOp::CopyIterator::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 245 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::GlobalMovePointsOp::CopyIterator::reset(Index startIndex,Index endIndex)
```

AST · строки 245–250

```
247 Записывает в mIndex значение startIndex
248 Записывает в mEndIndex значение endIndex
249 Вызывает this->advance()
```

<a id="sym-1871082"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::GlobalMovePointsOp::CopyIterator::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 252 · function

```
CopyIterator & openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::GlobalMovePointsOp::CopyIterator::operator ++()
```

Границы Ctags · строки 252–256

```
254 Вызывает this->advance()
255 Возвращает *this
```

<a id="sym-1871083"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::GlobalMovePointsOp::CopyIterator::leafIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 258 · function

```
Index openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::GlobalMovePointsOp::CopyIterator::leafIndex(Index i) const
```

AST · строки 258–264

```
260 Если (i < mSortedIndices.size())
261   Возвращает std::get<0>(this->leafIndexTriple(i))
263 Возвращает std::numeric_limits<Index>::max()
```

<a id="sym-1871084"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::GlobalMovePointsOp::CopyIterator::sourceIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 266 · function

```
Index openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::GlobalMovePointsOp::CopyIterator::sourceIndex() const
```

AST · строки 266–270

```
268 Вызывает OPENVDB_ASSERT(mIt)
269 Возвращает std::get<2>(*mIt)
```

<a id="sym-1871085"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::GlobalMovePointsOp::CopyIterator::targetIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 272 · function

```
Index openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::GlobalMovePointsOp::CopyIterator::targetIndex() const
```

AST · строки 272–276

```
274 Вызывает OPENVDB_ASSERT(mIt)
275 Возвращает indexOffsetFromVoxel(std::get<1>(*mIt), mLeaf, mOffsets)
```

<a id="sym-1871086"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::GlobalMovePointsOp::CopyIterator::advance

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 279 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::GlobalMovePointsOp::CopyIterator::advance()
```

AST · строки 279–288

```
281 Если (mIndex >= mEndIndex || mIndex >= mSortedIndices.size())
282   Записывает в mIt значение nullptr
284 Иначе
285   Записывает в mIt значение &this->leafIndexTriple(mIndex)
287 Операция — ++mIndex
```

<a id="sym-1871087"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::GlobalMovePointsOp::CopyIterator::leafIndexTriple

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 290 · function

```
const IndexTriple & openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::GlobalMovePointsOp::CopyIterator::leafIndexTriple(Index i) const
```

Границы Ctags · строки 290–293

```
292 Возвращает mMoveIndices[mSortedIndices[i]]
```

<a id="sym-1871088"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::GlobalMovePointsOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 305 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::GlobalMovePointsOp::operator ()(LeafT & leaf,size_t idx) const
```

AST · строки 305–351

```
307 Объявляет — const IndexTripleArray& moveIndices = mMoveLeafMap[idx];
308 Если (moveIndices.empty())
308   Завершает вызов без значения
309 Объявляет — const IndexArray& sortedIndices = mMoveLeafIndices[idx];
313 Объявляет — LeafIndexArray& offsets = mOffsetMap[idx];
317 Объявляет — auto& targetArray = leaf.attributeArray(mAttributeIndex);
318 Вызывает targetArray.loadData()
319 Вызывает targetArray.expand()
323 Объявляет — CopyIterator copyIterator(leaf, sortedIndices, moveIndices, offsets);
327 Объявляет — Index sourceLeafIndex = copyIterator.leafIndex(0);
328 Объявляет — Index startIndex = 0;
330 Цикл — for (size_t i = 1; i <= sortedIndices.size(); i++)
331   Объявляет — Index endIndex = static_cast<Index>(i);
332   Объявляет — Index newSourceLeafIndex = copyIterator.leafIndex(endIndex);
338   Если (newSourceLeafIndex > sourceLeafIndex)
339     Вызывает copyIterator.reset(startIndex, endIndex)
341     Объявляет — const LeafT& sourceLeaf = mSourceLeafManager.leaf(sourceLeafIndex);
342     Объявляет — const auto& sourceArray = sourceLeaf.constAttributeArray(mAttributeIndex);
343     Вызывает sourceArray.loadData()
345     Вызывает targetArray.copyValuesUnsafe(sourceArray, copyIterator)
347     Записывает в sourceLeafIndex значение newSourceLeafIndex
348     Записывает в startIndex значение endIndex
```

<a id="sym-1871089"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::LocalMovePointsOp::LocalMovePointsOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 370 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::LocalMovePointsOp::LocalMovePointsOp(LeafOffsetArray & offsetMap,const LeafIndexArray & sourceIndices,LeafManagerT & sourceLeafManager,const Index attributeIndex,const LocalPointIndexMap & moveLeafMap)
```

AST · строки 370–379

```
375 Инициализирует — : mOffsetMap(offsetMap) , mSourceIndices(sourceIndices) , mSourceLeafManager(sourceLeafManager) , mAttributeIndex(attributeIndex) , mMoveLeafMap(moveLeafMap)
379 Пустое тело функции.
```

<a id="sym-1871090"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::LocalMovePointsOp::CopyIterator::CopyIterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 385 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::LocalMovePointsOp::CopyIterator::CopyIterator(const LeafT & leaf,const IndexPairArray & indices,IndexArray & offsets)
```

AST · строки 385–388

```
386 Инициализирует — : mLeaf(leaf) , mIndices(indices) , mOffsets(offsets)
388 Пустое тело функции.
```

<a id="sym-1871091"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::LocalMovePointsOp::CopyIterator::operator bool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 390 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::LocalMovePointsOp::CopyIterator::operator bool() const
```

Границы Ctags · строки 390–390

```
390 Возвращает mIndex < static_cast<int>(mIndices.size())
```

<a id="sym-1871092"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::LocalMovePointsOp::CopyIterator::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 392 · function

```
CopyIterator & openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::LocalMovePointsOp::CopyIterator::operator ++()
```

Границы Ctags · строки 392–392

```
392 Операция — ++mIndex
392 Возвращает *this
```

<a id="sym-1871093"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::LocalMovePointsOp::CopyIterator::sourceIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 394 · function

```
Index openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::LocalMovePointsOp::CopyIterator::sourceIndex() const
```

AST · строки 394–397

```
396 Возвращает mIndices[mIndex].second
```

<a id="sym-1871094"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::LocalMovePointsOp::CopyIterator::targetIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 399 · function

```
Index openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::LocalMovePointsOp::CopyIterator::targetIndex() const
```

Возвращает результат indexOffsetFromVoxel с аргументами mIndices[mIndex].first, mLeaf, mOffsets. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–402

```
401 Возвращает indexOffsetFromVoxel(mIndices[mIndex].first, mLeaf, mOffsets)
```

<a id="sym-1871095"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::LocalMovePointsOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 411 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_move_internal::LocalMovePointsOp::operator ()(LeafT & leaf,size_t idx) const
```

AST · строки 411–438

```
413 Объявляет — const IndexPairArray& moveIndices = mMoveLeafMap[idx];
414 Если (moveIndices.empty())
414   Завершает вызов без значения
418 Объявляет — LeafIndexArray& offsets = mOffsetMap[idx];
422 Вызывает OPENVDB_ASSERT(idx < mSourceIndices.size())
423 Объявляет — const Index sourceLeafOffset(mSourceIndices[idx]);
424 Объявляет — LeafT& sourceLeaf = mSourceLeafManager.leaf(sourceLeafOffset);
425 Объявляет — const auto& sourceArray = sourceLeaf.constAttributeArray(mAttributeIndex);
426 Вызывает sourceArray.loadData()
430 Объявляет — auto& targetArray = leaf.attributeArray(mAttributeIndex);
431 Вызывает targetArray.loadData()
432 Вызывает targetArray.expand()
436 Объявляет — CopyIterator copyIterator(leaf, moveIndices, offsets);
437 Вызывает targetArray.copyValuesUnsafe(sourceArray, copyIterator)
```

<a id="sym-1871096"></a>

## openvdb::OPENVDB_VERSION_NAME::points::movePoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 456 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::movePoints(PointDataGridT & points,const math::Transform & transform,DeformerT & deformer,const FilterT & filter,future::Advect * objectNotInUse,bool threaded)
```

AST · строки 456–615

```
463 Операция — using LeafIndex = point_move_internal::LeafIndex;
464 Операция — using PointDataTreeT = typename PointDataGridT::TreeType;
465 Операция — using LeafT = typename PointDataTreeT::LeafNodeType;
466 Операция — using LeafManagerT = typename tree::LeafManager<PointDataTreeT>;
468 Объявляет — using namespace point_move_internal;
471 Вызывает OPENVDB_ASSERT(!objectNotInUse)
472 Операция — (void)objectNotInUse
474 Объявляет — PointDataTreeT& tree = points.tree();
478 Объявляет — auto iter = tree.cbeginLeaf();
480 Если (!iter)
480   Завершает вызов без значения
484 Объявляет — auto newPoints = point_mask_internal::convertPointsToScalar<PointDataGridT>( points, transform, filter, deformer, threaded);
486 Объявляет — auto& newTree = newPoints->tree();
490 Объявляет — LeafManagerT sourceLeafManager(tree);
491 Объявляет — LeafManagerT targetLeafManager(newTree);
494 Объявляет — const auto& existingAttributeSet = points.tree().cbeginLeaf()->attributeSet();
499 Объявляет — LeafMap targetLeafMap;
500 Объявляет — LeafIndexArray sourceIndices(targetLeafManager.leafCount(), std::numeric_limits<LeafIndex>::max());
503 Объявляет — LeafOffsetArray offsetMap(targetLeafManager.leafCount());
506 Объявляет — LeafMap sourceLeafMap;
507 Объявляет — auto sourceRange = sourceLeafManager.leafRange();
508 Цикл — for (auto leaf = sourceRange.begin(); leaf; ++leaf)
509   Вызывает sourceLeafMap.insert({leaf->origin(), LeafIndex(static_cast<LeafIndex>(leaf.pos()))})
511 Объявляет — auto targetRange = targetLeafManager.leafRange();
512 Цикл — for (auto leaf = targetRange.begin(); leaf; ++leaf)
513   Вызывает targetLeafMap.insert({leaf->origin(), LeafIndex(static_cast<LeafIndex>(leaf.pos()))})
518 Объявляет — AttributeArray::ScopedRegistryLock lock;
521 Вызывает targetLeafManager.foreach( [&](LeafT& leaf, size_t idx) { // map frequency => cumulative histogram auto* buffer = leaf.buffer().data(); for (Index i = 1; i < leaf.buffer().size(); i++) { buffer[i] = buffer[i-1] + buffer[i]; } // replace attribute set with a copy of the existing one leaf.replaceAttributeSet( new AttributeSet(existingAttributeSet, leaf.getLastValue(), &lock), /*allowMismatchingDescriptors=*/true); // store the index of the source leaf in a corresponding target leaf array const auto it = sourceLeafMap.find(leaf.origin()); if (it != sourceLeafMap.end()) { sourceIndices[idx] = it->second; } // allocate offset maps offsetMap[idx].resize(LeafT::SIZE); }, threaded)
545 Объявляет — GlobalPointIndexMap globalMoveLeafMap(targetLeafManager.leafCount());
546 Объявляет — LocalPointIndexMap localMoveLeafMap(targetLeafManager.leafCount());
550 Если (filter.state() == index::ALL)
551   Объявляет — NullFilter nullFilter;
552   Объявляет — BuildMoveMapsOp<DeformerT, PointDataTreeT, NullFilter> op(deformer, globalMoveLeafMap, localMoveLeafMap, targetLeafMap, transform, points.transform(), nullFilter);
555   Вызывает sourceLeafManager.foreach(op, threaded)
556 Иначе
557   Объявляет — BuildMoveMapsOp<DeformerT, PointDataTreeT, FilterT> op(deformer, globalMoveLeafMap, localMoveLeafMap, targetLeafMap, transform, points.transform(), filter);
560   Вызывает sourceLeafManager.foreach(op, threaded)
567 Объявляет — GlobalPointIndexIndices globalMoveLeafIndices(globalMoveLeafMap.size());
569 Вызывает targetLeafManager.foreach( [&](LeafT& /*leaf*/, size_t idx) { const IndexTripleArray& moveIndices = globalMoveLeafMap[idx]; if (moveIndices.empty()) return; IndexArray& sortedIndices = globalMoveLeafIndices[idx]; sortedIndices.resize(moveIndices.size()); std::iota(std::begin(sortedIndices), std::end(sortedIndices), 0); std::sort(std::begin(sortedIndices), std::end(sortedIndices), [&](int i, int j) { const Index& indexI0(std::get<0>(moveIndices[i])); const Index& indexJ0(std::get<0>(moveIndices[j])); if (indexI0 < indexJ0) return true; if (indexI0 > indexJ0) return false; return std::get<2>(moveIndices[i]) < std::get<2>(moveIndices[j]); } ); }, threaded)
590 Перебор — for (const auto& it : existingAttributeSet.descriptor().map())
592   Объявляет — const Index attributeIndex = static_cast<Index>(it.second);
595   Вызывает targetLeafManager.foreach( [&offsetMap](const LeafT& /*leaf*/, size_t idx) { std::fill(offsetMap[idx].begin(), offsetMap[idx].end(), 0); }, threaded)
603   Объявляет — GlobalMovePointsOp<PointDataTreeT> globalMoveOp(offsetMap, sourceLeafManager, attributeIndex, globalMoveLeafMap, globalMoveLeafIndices);
605   Вызывает targetLeafManager.foreach(globalMoveOp, threaded)
609   Объявляет — LocalMovePointsOp<PointDataTreeT> localMoveOp(offsetMap, sourceIndices, sourceLeafManager, attributeIndex, localMoveLeafMap);
611   Вызывает targetLeafManager.foreach(localMoveOp, threaded)
614 Вызывает points.setTree(newPoints->treePtr())
```

<a id="sym-1871097"></a>

## openvdb::OPENVDB_VERSION_NAME::points::movePoints::__anonecfee0280102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 522 · function

```
openvdb::OPENVDB_VERSION_NAME::points::movePoints::__anonecfee0280102(LeafT& leaf, size_t idx)
```

Лямбда AST · строки 522–539

```
522 Захват лямбды — [&]
524 Объявляет — auto* buffer = leaf.buffer().data();
525 Цикл — for (Index i = 1; i < leaf.buffer().size(); i++)
526   Записывает в buffer[i] значение buffer[i-1] + buffer[i]
529 Вызывает leaf.replaceAttributeSet( new AttributeSet(existingAttributeSet, leaf.getLastValue(), &lock), /*allowMismatchingDescriptors=*/true)
533 Объявляет — const auto it = sourceLeafMap.find(leaf.origin());
534 Если (it != sourceLeafMap.end())
535   Записывает в sourceIndices[idx] значение it->second
538 Вызывает offsetMap[idx].resize(LeafT::SIZE)
```

<a id="sym-1871098"></a>

## openvdb::OPENVDB_VERSION_NAME::points::movePoints::__anonecfee0280202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 570 · function

```
openvdb::OPENVDB_VERSION_NAME::points::movePoints::__anonecfee0280202(LeafT& , size_t idx)
```

Лямбда AST · строки 570–587

```
570 Захват лямбды — [&]
571 Объявляет — const IndexTripleArray& moveIndices = globalMoveLeafMap[idx];
572 Если (moveIndices.empty())
572   Завершает вызов без значения
574 Объявляет — IndexArray& sortedIndices = globalMoveLeafIndices[idx];
575 Вызывает sortedIndices.resize(moveIndices.size())
576 Вызывает std::iota(std::begin(sortedIndices), std::end(sortedIndices), 0)
577 Вызывает std::sort(std::begin(sortedIndices), std::end(sortedIndices), [&](int i, int j) { const Index& indexI0(std::get<0>(moveIndices[i])); const Index& indexJ0(std::get<0>(moveIndices[j])); if (indexI0 < indexJ0) return true; if (indexI0 > indexJ0) return false; return std::get<2>(moveIndices[i]) < std::get<2>(moveIndices[j]); } )
```

<a id="sym-1871099"></a>

## openvdb::OPENVDB_VERSION_NAME::points::movePoints::__anonecfee0280202::__anonecfee0280302

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 579 · function

```
openvdb::OPENVDB_VERSION_NAME::points::movePoints::__anonecfee0280202::__anonecfee0280302(int i, int j)
```

Лямбда AST · строки 579–585

```
578 Захват лямбды — [&]
580 Объявляет — const Index& indexI0(std::get<0>(moveIndices[i]));
581 Объявляет — const Index& indexJ0(std::get<0>(moveIndices[j]));
582 Если (indexI0 < indexJ0)
582   Возвращает true
583 Если (indexI0 > indexJ0)
583   Возвращает false
584 Возвращает std::get<2>(moveIndices[i]) < std::get<2>(moveIndices[j])
```

<a id="sym-1871100"></a>

## openvdb::OPENVDB_VERSION_NAME::points::movePoints::__anonecfee0280402

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 596 · function

```
openvdb::OPENVDB_VERSION_NAME::points::movePoints::__anonecfee0280402(const LeafT& , size_t idx)
```

Лямбда AST · строки 596–598

```
596 Захват лямбды — [&offsetMap]
597 Вызывает std::fill(offsetMap[idx].begin(), offsetMap[idx].end(), 0)
```

<a id="sym-1871101"></a>

## openvdb::OPENVDB_VERSION_NAME::points::movePoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 619 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::movePoints(PointDataGridT & points,DeformerT & deformer,const FilterT & filter,future::Advect * objectNotInUse,bool threaded)
```

AST · строки 619–626

```
625 Вызывает movePoints(points, points.transform(), deformer, filter, objectNotInUse, threaded)
```

<a id="sym-1871102"></a>

## openvdb::OPENVDB_VERSION_NAME::points::CachedDeformer::CachedDeformer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 633 · function

```
openvdb::OPENVDB_VERSION_NAME::points::CachedDeformer::CachedDeformer(Cache & cache)
```

AST · строки 633–634

```
634 Инициализирует — : mCache(cache)
634 Пустое тело функции.
```

<a id="sym-1871103"></a>

## openvdb::OPENVDB_VERSION_NAME::points::CachedDeformer::evaluate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 639 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::CachedDeformer::evaluate(PointDataGridT & grid,DeformerT & deformer,const FilterT & filter,bool threaded)
```

AST · строки 639–715

```
642 Операция — using TreeT = typename PointDataGridT::TreeType;
643 Операция — using LeafT = typename TreeT::LeafNodeType;
644 Операция — using LeafManagerT = typename tree::LeafManager<TreeT>;
645 Объявляет — LeafManagerT leafManager(grid.tree());
648 Объявляет — auto& leafs = mCache.leafs;
649 Вызывает leafs.resize(leafManager.leafCount())
651 Объявляет — const auto& transform = grid.transform();
655 Объявляет — auto cachePositionsOp = [&](const LeafT& leaf, size_t idx) { const Index64 totalPointCount = leaf.pointCount(); if (totalPointCount == 0) return; // deformer is copied to ensure that it is unique per-thread DeformerT newDeformer(deformer); newDeformer.reset(leaf, idx); auto handle = AttributeHandle<Vec3f>::create(leaf.constAttributeArray("P")); auto& cache = leafs[idx]; cache.clear(); // only insert into a vector directly if the filter evaluates all points // and all points are stored in active voxels const bool useVector = filter.state() == index::ALL && (leaf.isDense() || (leaf.onPointCount() == leaf.pointCount())); if (useVector) { cache.vecData.resize(totalPointCount); } for (auto iter = leaf.beginIndexOn(filter); iter; iter++) { // extract index-space position and apply index-space deformation (if defined) Vec3d position = handle->get(*iter) + iter.getCoord().asVec3d(); // if deformer is designed to be used in index-space, perform deformation prior // to transforming position to world-space, otherwise perform deformation afterwards if (DeformerTraits<DeformerT>::IndexSpace) { newDeformer.apply(position, iter); position = transform.indexToWorld(position); } else { position = transform.indexToWorld(position); newDeformer.apply(position, iter); } // insert new position into the cache if (useVector) { cache.vecData[*iter] = static_cast<Vec3T>(position); } else { cache.mapData.insert({*iter, static_cast<Vec3T>(position)}); } } // store the total number of points to allow use of an expanded vector on access if (!cache.mapData.empty()) { cache.totalSize = static_cast<Index>(totalPointCount); } };
714 Вызывает leafManager.foreach(cachePositionsOp, threaded)
```

<a id="sym-1871104"></a>

## openvdb::OPENVDB_VERSION_NAME::points::CachedDeformer::evaluate::__anonecfee0280502

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 655 · function

```
openvdb::OPENVDB_VERSION_NAME::points::CachedDeformer::evaluate::__anonecfee0280502(const LeafT& leaf, size_t idx)
```

Лямбда AST · строки 655–712

```
655 Захват лямбды — [&]
657 Объявляет — const Index64 totalPointCount = leaf.pointCount();
658 Если (totalPointCount == 0)
658   Завершает вызов без значения
662 Объявляет — DeformerT newDeformer(deformer);
664 Вызывает newDeformer.reset(leaf, idx)
666 Объявляет — auto handle = AttributeHandle<Vec3f>::create(leaf.constAttributeArray("P"));
668 Объявляет — auto& cache = leafs[idx];
669 Вызывает cache.clear()
673 Объявляет — const bool useVector = filter.state() == index::ALL && (leaf.isDense() || (leaf.onPointCount() == leaf.pointCount()));
675 Если (useVector)
676   Вызывает cache.vecData.resize(totalPointCount)
679 Цикл — for (auto iter = leaf.beginIndexOn(filter); iter; iter++)
683   Объявляет — Vec3d position = handle->get(*iter) + iter.getCoord().asVec3d();
688   Если (DeformerTraits<DeformerT>::IndexSpace)
689     Вызывает newDeformer.apply(position, iter)
690     Записывает в position значение transform.indexToWorld(position)
692   Иначе
693     Записывает в position значение transform.indexToWorld(position)
694     Вызывает newDeformer.apply(position, iter)
699   Если (useVector)
700     Записывает в cache.vecData[*iter] значение static_cast<Vec3T>(position)
702   Иначе
703     Вызывает cache.mapData.insert({*iter, static_cast<Vec3T>(position)})
709 Если (!cache.mapData.empty())
710   Записывает в cache.totalSize значение static_cast<Index>(totalPointCount)
```

<a id="sym-1871105"></a>

## openvdb::OPENVDB_VERSION_NAME::points::CachedDeformer::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 720 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::CachedDeformer::reset(const LeafT &,size_t idx)
```

AST · строки 720–738

```
722 Если (idx >= mCache.leafs.size())
723   Если (mCache.leafs.empty())
724     Выбрасывает исключение — throw IndexError("No leafs in cache, perhaps CachedDeformer has not been evaluated?");
725   Иначе
726     Выбрасывает исключение — throw IndexError("Leaf index is out-of-range of cache leafs.");
729 Объявляет — auto& cache = mCache.leafs[idx];
730 Если (!cache.mapData.empty())
731   Записывает в mLeafMap значение &cache.mapData
732   Записывает в mLeafVec значение nullptr
734 Иначе
735   Записывает в mLeafVec значение &cache.vecData
736   Записывает в mLeafMap значение nullptr
```

<a id="sym-1871106"></a>

## openvdb::OPENVDB_VERSION_NAME::points::CachedDeformer::apply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointMoveImpl.h, строка 743 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::CachedDeformer::apply(Vec3d & position,const IndexIterT & iter) const
```

AST · строки 743–759

```
745 Вызывает OPENVDB_ASSERT(*iter >= 0)
747 Если (mLeafMap)
748   Объявляет — auto it = mLeafMap->find(*iter);
749   Если (it == mLeafMap->end())
749     Завершает вызов без значения
750   Записывает в position значение static_cast<openvdb::Vec3d>(it->second)
752 Иначе
753   Вызывает OPENVDB_ASSERT(mLeafVec)
755   Если (mLeafVec->empty())
755     Завершает вызов без значения
756   Вызывает OPENVDB_ASSERT(*iter < mLeafVec->size())
757   Записывает в position значение static_cast<openvdb::Vec3d>((*mLeafVec)[*iter])
```

<a id="sym-1871107"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterGroupTraits::resolve

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 27 · function

```
NewFilterT openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterGroupTraits::resolve(const FilterT & filter,const points::AttributeSet &)
```

AST · строки 27–30

```
29 Возвращает filter
```

<a id="sym-1871108"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterGroupTraits::resolve

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 38 · function

```
NewFilterT openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterGroupTraits::resolve(const RasterGroups & groups,const points::AttributeSet & attributeSet)
```

Возвращает результат NewFilterT с аргументами groups.includeNames, groups.excludeNames, attributeSet. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает NewFilterT(groups.includeNames, groups.excludeNames, attributeSet)
```

<a id="sym-1871109"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::TrueOp::TrueOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 53 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::TrueOp::TrueOp(double scale)
```

AST · строки 53–53

```
53 Инициализирует — : mOn(scale > 0.0)
53 Пустое тело функции.
```

<a id="sym-1871110"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::TrueOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 55 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::TrueOp::operator ()(ValueType & v) const
```

AST · строки 55–55

```
55 Записывает в v значение static_cast<ValueType>(mOn)
```

<a id="sym-1871111"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::castValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 61 · function

```
std::enable_if<std::is_integral<typename ValueTraits<ValueT>::ElementType>::value,ValueT>::type openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::castValue(const double value)
```

AST · строки 61–64

```
63 Возвращает ValueT(math::Ceil(value))
```

<a id="sym-1871112"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::castValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 69 · function

```
std::enable_if<!std::is_integral<typename ValueTraits<ValueT>::ElementType>::value,ValueT>::type openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::castValue(const double value)
```

AST · строки 69–72

```
71 Возвращает static_cast<ValueT>(value)
```

<a id="sym-1871113"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::greaterThan

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 77 · function

```
std::enable_if<!ValueTraits<ValueT>::IsVec,bool>::type openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::greaterThan(const ValueT & value,const float threshold)
```

AST · строки 77–80

```
79 Возвращает value >= static_cast<ValueT>(threshold)
```

<a id="sym-1871114"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::greaterThan

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 85 · function

```
std::enable_if<ValueTraits<ValueT>::IsVec,bool>::type openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::greaterThan(const ValueT & value,const float threshold)
```

AST · строки 85–88

```
87 Возвращает static_cast<double>(value.lengthSqr()) >= threshold*threshold
```

<a id="sym-1871115"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::getAttributeScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 93 · function

```
std::enable_if<!ValueTraits<AttributeT>::IsVec,AttributeT>::type openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::getAttributeScale(HandleT & handlePtr,StridedHandleT &,Index index)
```

AST · строки 93–99

```
95 Если (handlePtr)
96   Возвращает handlePtr->get(index)
98 Возвращает AttributeT(1)
```

<a id="sym-1871116"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::getAttributeScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 104 · function

```
std::enable_if<ValueTraits<AttributeT>::IsVec,AttributeT>::type openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::getAttributeScale(HandleT & handlePtr,StridedHandleT & stridedHandlePtr,Index index)
```

AST · строки 104–115

```
106 Если (handlePtr)
107   Возвращает handlePtr->get(index)
108 Иначе
108   Если (stridedHandlePtr)
109     Возвращает AttributeT( stridedHandlePtr->get(index, 0), stridedHandlePtr->get(index, 1), stridedHandlePtr->get(index, 2))
114 Возвращает AttributeT(1)
```

<a id="sym-1871117"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::MultiplyOp::mul

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 122 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::MultiplyOp::mul(const ValueT & a,const AttributeT & b)
```

AST · строки 122–125

```
124 Возвращает a * b
```

<a id="sym-1871118"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::MultiplyOp::mul

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 132 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::MultiplyOp::mul(const bool & a,const AttributeT & b)
```

AST · строки 132–135

```
134 Возвращает a && (b != zeroVal<AttributeT>())
```

<a id="sym-1871119"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterizeOp::RasterizeOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 157 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterizeOp::RasterizeOp(const PointDataGridT & grid,const std::vector<Index64> & offsets,const size_t attributeIndex,const Name & velocityAttribute,const Name & radiusAttribute,CombinableT & combinable,CombinableT * weightCombinable,const bool dropBuffers,const float scale,const FilterT & filter,const bool computeMax,const bool alignedTransform,const bool staticCamera,const FrustumRasterizerSettings & settings,const FrustumRasterizerMask & mask,util::NullInterrupter * interrupt)
```

AST · строки 157–189

```
174 Инициализирует — : mGrid(grid) , mOffsets(offsets) , mAttributeIndex(attributeIndex) , mVelocityAttribute(velocityAttribute) , mRadiusAttribute(radiusAttribute) , mCombinable(combinable) , mWeightCombinable(weightCombinable) , mDropBuffers(dropBuffers) , mScale(scale) , mFilter(filter) , mComputeMax(computeMax) , mAlignedTransform(alignedTransform) , mStaticCamera(staticCamera) , mSettings(settings) , mMask(mask) , mInterrupter(interrupt)
189 Пустое тело функции.
```

<a id="sym-1871120"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterizeOp::rasterPoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 192 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterizeOp::rasterPoint(const Coord & ijk,const double scale,const AttributeT & attributeScale,PointOpT & op)
```

Передаёт управление op с аргументами ijk, scale, attributeScale. Сам вызов записан как отдельная инструкция.

AST · строки 192–196

```
195 Вызывает op(ijk, scale, attributeScale)
```

<a id="sym-1871121"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterizeOp::rasterPoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 199 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterizeOp::rasterPoint(const Vec3d & position,const double scale,const AttributeT & attributeScale,PointOpT & op)
```

AST · строки 199–204

```
202 Объявляет — Coord ijk = Coord::round(position);
203 Вызывает op(ijk, scale, attributeScale)
```

<a id="sym-1871122"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterizeOp::rasterVoxelSphere

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 207 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterizeOp::rasterVoxelSphere(const Vec3d & position,const double scale,const AttributeT & attributeScale,const float radius,util::NullInterrupter * interrupter,SphereOpT & op)
```

AST · строки 207–231

```
210 Вызывает OPENVDB_ASSERT(radius > 0.0f)
211 Объявляет — Coord ijk = Coord::round(position);
212 Объявляет — int &i = ijk[0], &j = ijk[1], &k = ijk[2];
213 Объявляет — const int imin=math::Floor(position[0]-radius), imax=math::Ceil(position[0]+radius);
214 Объявляет — const int jmin=math::Floor(position[1]-radius), jmax=math::Ceil(position[1]+radius);
215 Объявляет — const int kmin=math::Floor(position[2]-radius), kmax=math::Ceil(position[2]+radius);
217 Объявляет — const bool interrupt = interrupter && (imax-imin)*(jmax-jmin)*(kmax-kmin) > interruptThreshold;
219 Цикл — for (i = imin; i <= imax; ++i)
220   Если (interrupt && interrupter->wasInterrupted())
220     Выходит из ближайшего цикла или switch — break;
221   Объявляет — const auto x2 = math::Pow2(i - position[0]);
222   Цикл — for (j = jmin; j <= jmax; ++j)
223     Если (interrupt && interrupter->wasInterrupted())
223       Выходит из ближайшего цикла или switch — break;
224     Объявляет — const auto x2y2 = math::Pow2(j - position[1]) + x2;
225     Цикл — for (k = kmin; k <= kmax; ++k)
226       Объявляет — const auto x2y2z2 = x2y2 + math::Pow2(k - position[2]);
227       Вызывает op(ijk, scale, attributeScale, x2y2z2, radius*radius)
```

<a id="sym-1871123"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterizeOp::rasterApproximateFrustumSphere

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 234 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterizeOp::rasterApproximateFrustumSphere(const Vec3d & position,const double scale,const AttributeT & attributeScale,const float radiusWS,const math::Transform & frustum,const CoordBBox * clipBBox,util::NullInterrupter * interrupter,SphereOpT & op)
```

AST · строки 234–276

```
239 Объявляет — Vec3d voxelSize = frustum.voxelSize(position);
240 Объявляет — Vec3d radius = Vec3d(radiusWS)/voxelSize;
241 Объявляет — CoordBBox frustumBBox(Coord::floor(position-radius), Coord::ceil(position+radius));
244 Если (clipBBox)
245   Вызывает frustumBBox.intersect(*clipBBox)
248 Объявляет — Vec3i outMin = frustumBBox.min().asVec3i();
249 Объявляет — Vec3i outMax = frustumBBox.max().asVec3i();
251 Объявляет — const bool interrupt = interrupter && frustumBBox.volume() > interruptThreshold;
254 Объявляет — Vec3R xyz;
255 Объявляет — Coord outXYZ;
256 Объявляет — int &x = outXYZ.x(), &y = outXYZ.y(), &z = outXYZ.z();
257 Цикл — for (x = outMin.x(); x <= outMax.x(); ++x)
258   Если (interrupt && interrupter->wasInterrupted())
258     Выходит из ближайшего цикла или switch — break;
259   Записывает в xyz.x() значение x
260   Цикл — for (y = outMin.y(); y <= outMax.y(); ++y)
261     Если (interrupt && interrupter->wasInterrupted())
261       Выходит из ближайшего цикла или switch — break;
262     Записывает в xyz.y() значение y
263     Цикл — for (z = outMin.z(); z <= outMax.z(); ++z)
264       Записывает в xyz.z() значение z
268       Объявляет — Vec3d offset = (xyz - position) * voxelSize;
270       Объявляет — double distanceSqr = offset.dot(offset);
272       Вызывает op(outXYZ, scale, attributeScale, distanceSqr, radiusWS*radiusWS)
```

<a id="sym-1871124"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterizeOp::rasterFrustumSphere

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 279 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterizeOp::rasterFrustumSphere(const Vec3d & position,const double scale,const AttributeT & attributeScale,const float radiusWS,const math::Transform & frustum,const CoordBBox * clipBBox,util::NullInterrupter * interrupter,SphereOpT & op)
```

AST · строки 279–329

```
284 Объявляет — const Vec3d positionWS = frustum.indexToWorld(position);
286 Объявляет — BBoxd inputBBoxWS(positionWS-radiusWS, positionWS+radiusWS);
289 Объявляет — Vec3R frustumMin;
290 Объявляет — Vec3R frustumMax;
291 Вызывает math::calculateBounds(frustum, inputBBoxWS.min(), inputBBoxWS.max(), frustumMin, frustumMax)
293 Объявляет — CoordBBox frustumBBox(Coord::floor(frustumMin), Coord::ceil(frustumMax));
296 Если (clipBBox)
297   Вызывает frustumBBox.intersect(*clipBBox)
300 Объявляет — Vec3i outMin = frustumBBox.min().asVec3i();
301 Объявляет — Vec3i outMax = frustumBBox.max().asVec3i();
303 Объявляет — const bool interrupt = interrupter && frustumBBox.volume() > interruptThreshold;
306 Объявляет — Vec3R xyz;
307 Объявляет — Coord outXYZ;
308 Объявляет — int &x = outXYZ.x(), &y = outXYZ.y(), &z = outXYZ.z();
309 Цикл — for (x = outMin.x(); x <= outMax.x(); ++x)
310   Если (interrupt && interrupter->wasInterrupted())
310     Выходит из ближайшего цикла или switch — break;
311   Записывает в xyz.x() значение x
312   Цикл — for (y = outMin.y(); y <= outMax.y(); ++y)
313     Если (interrupt && interrupter->wasInterrupted())
313       Выходит из ближайшего цикла или switch — break;
314     Записывает в xyz.y() значение y
315     Цикл — for (z = outMin.z(); z <= outMax.z(); ++z)
316       Записывает в xyz.z() значение z
318       Объявляет — Vec3R xyzWS = frustum.indexToWorld(xyz);
320       Объявляет — double xDist = xyzWS.x() - positionWS.x();
321       Объявляет — double yDist = xyzWS.y() - positionWS.y();
322       Объявляет — double zDist = xyzWS.z() - positionWS.z();
324       Объявляет — double distanceSqr = xDist*xDist+yDist*yDist+zDist*zDist;
325       Вызывает op(outXYZ, scale, attributeScale, distanceSqr, radiusWS*radiusWS)
```

<a id="sym-1871125"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterizeOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 331 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterizeOp::operator ()(const PointLeafT & leaf,size_t) const
```

AST · строки 331–770

```
333 Если (mInterrupter && mInterrupter->wasInterrupted())
334   Вызывает thread::cancelGroupExecution()
335   Завершает вызов без значения
338 Операция — using AccessorT = tree::ValueAccessor<typename GridT::TreeType>;
339 Операция — using MaskAccessorT = tree::ValueAccessor<const MaskTree>;
341 Объявляет — constexpr bool isBool = BoolTraits<ValueT>::IsBool;
342 Объявляет — const bool isFrustum = !mSettings.transform->isLinear();
344 Объявляет — const bool useRaytrace = mSettings.velocityMotionBlur || !mStaticCamera;
345 Объявляет — const bool useRadius = mSettings.useRadius;
346 Объявляет — const float radiusScale = mSettings.radiusScale;
347 Объявляет — const float radiusThreshold = std::sqrt(3.0f);
349 Объявляет — const float threshold = mSettings.threshold;
350 Объявляет — const bool scaleByVoxelVolume = !useRadius && mSettings.scaleByVoxelVolume;
352 Объявляет — const float shutterStartDt = mSettings.camera.shutterStart()/mSettings.framesPerSecond;
353 Объявляет — const float shutterEndDt = mSettings.camera.shutterEnd()/mSettings.framesPerSecond;
354 Объявляет — const int motionSteps = std::max(1, mSettings.motionSamples-1);
356 Объявляет — std::vector<Vec3d> motionPositions(motionSteps+1, Vec3d());
357 Объявляет — std::vector<Vec2s> frustumRadiusSizes(motionSteps+1, Vec2s());
359 Объявляет — const auto& pointsTransform = mGrid.constTransform();
361 Объявляет — const float voxelSize = static_cast<float>(mSettings.transform->voxelSize()[0]);
363 Объявляет — auto& grid = mCombinable.local();
364 Объявляет — auto& tree = grid.tree();
365 Объявляет — const auto& transform = *(mSettings.transform);
367 Вызывает grid.setTransform(mSettings.transform->copy())
369 Объявляет — AccessorT valueAccessor(tree);
371 Объявляет — std::unique_ptr<MaskAccessorT> maskAccessor;
372 Объявляет — auto maskTree = mMask.getTreePtr();
373 Если (maskTree)
373   Вызывает maskAccessor.reset(new MaskAccessorT(*maskTree))
375 Объявляет — const CoordBBox* clipBBox = !mMask.clipBBox().empty() ? &mMask.clipBBox() : nullptr;
377 Объявляет — std::unique_ptr<AccessorT> weightAccessor;
378 Если (mWeightCombinable)
379   Объявляет — auto& weightGrid = mWeightCombinable->local();
380   Объявляет — auto& weightTree = weightGrid.tree();
381   Вызывает weightAccessor.reset(new AccessorT(weightTree))
387 Объявляет — std::unique_ptr<TreeT> tempTree;
388 Объявляет — std::unique_ptr<TreeT> tempWeightTree;
389 Объявляет — std::unique_ptr<AccessorT> tempValueAccessor;
390 Объявляет — std::unique_ptr<AccessorT> tempWeightAccessor;
391 Если (useRadius && !mComputeMax)
392   Вызывает tempTree.reset(new TreeT(tree.background()))
393   Вызывает tempValueAccessor.reset(new AccessorT(*tempTree))
394   Если (weightAccessor)
395     Вызывает tempWeightTree.reset(new TreeT(weightAccessor->tree().background()))
396     Вызывает tempWeightAccessor.reset(new AccessorT(*tempWeightTree))
403 Объявляет — auto doModifyVoxelOp = [&](const Coord& ijk, const double scale, const AttributeT& attributeScale, const bool isTemp, const bool forceSum) { if (mMask && !mMask.valid(ijk, maskAccessor.get())) return; if (isBool) { // only modify the voxel if the attributeScale is positive and non-zero if (!math::isZero<AttributeT>(attributeScale) && !math::isNegative<AttributeT>(attributeScale)) { valueAccessor.modifyValue(ijk, TrueOp(scale)); } } else { ValueT weightValue = castValue<ValueT>(scale); ValueT newValue = MultiplyOp<ValueT>::mul(weightValue, attributeScale); if (scaleByVoxelVolume) { newValue /= static_cast<ValueT>(transform.voxelSize(ijk.asVec3d()).product()); } if (point_rasterize_internal::greaterThan(newValue, threshold)) { if (isTemp) { tempValueAccessor->modifyValue(ijk, MaxOpT(newValue)); if (tempWeightAccessor) { tempWeightAccessor->modifyValue(ijk, MaxOpT(weightValue)); } } else { if (mComputeMax && !forceSum) { valueAccessor.modifyValue(ijk, MaxOpT(newValue)); } else { valueAccessor.modifyValue(ijk, SumOpT(newValue)); } if (weightAccessor) { weightAccessor->modifyValue(ijk, SumOpT(weightValue)); } } } } };
439 Объявляет — auto modifyVoxelOp = [&](const Coord& ijk, const double scale, const AttributeT& attributeScale) { doModifyVoxelOp(ijk, scale, attributeScale, /*isTemp=*/false, /*forceSum=*/false); };
445 Объявляет — auto sumVoxelOp = [&](const Coord& ijk, const double scale, const AttributeT& attributeScale) { doModifyVoxelOp(ijk, scale, attributeScale, /*isTemp=*/false, /*forceSum=*/true); };
453 Объявляет — auto doModifyVoxelByDistanceOp = [&](const Coord& ijk, const double scale, const AttributeT& attributeScale, const double distanceSqr, const double radiusSqr, const bool isTemp) { if (distanceSqr >= radiusSqr) return; if (isBool) { valueAccessor.modifyValue(ijk, TrueOp(scale)); } else { double distance = std::sqrt(distanceSqr); double radius = std::sqrt(radiusSqr); double result = 1.0 - distance/radius; doModifyVoxelOp(ijk, result * scale, attributeScale, isTemp, /*forceSum=*/false); } };
468 Объявляет — auto modifyVoxelByDistanceOp = [&](const Coord& ijk, const double scale, const AttributeT& attributeScale, const double distanceSqr, const double radiusSqr) { doModifyVoxelByDistanceOp(ijk, scale, attributeScale, distanceSqr, radiusSqr, /*isTemp=*/false); };
475 Объявляет — auto modifyTempVoxelByDistanceOp = [&](const Coord& ijk, const double scale, const AttributeT& attributeScale, const double distanceSqr, const double radiusSqr) { doModifyVoxelByDistanceOp(ijk, scale, attributeScale, distanceSqr, radiusSqr, /*isTemp=*/true); };
481 Объявляет — typename points::AttributeHandle<AttributeT>::Ptr attributeHandle;
482 Операция — using ElementT = typename ValueTraits<AttributeT>::ElementType;
483 Объявляет — typename points::AttributeHandle<ElementT>::Ptr stridedAttributeHandle;
485 Если (mAttributeIndex != points::AttributeSet::INVALID_POS)
486   Объявляет — const auto& attributeArray = leaf.constAttributeArray(mAttributeIndex);
487   Если (attributeArray.stride() == 3)
488     Записывает в stridedAttributeHandle значение points::AttributeHandle<ElementT>::create(attributeArray)
489   Иначе
490     Записывает в attributeHandle значение points::AttributeHandle<AttributeT>::create(attributeArray)
494 Объявляет — size_t positionIndex = leaf.attributeSet().find("P");
495 Объявляет — size_t velocityIndex = leaf.attributeSet().find(mVelocityAttribute);
496 Объявляет — size_t radiusIndex = leaf.attributeSet().find(mRadiusAttribute);
498 Объявляет — auto positionHandle = PositionHandleT::create( leaf.constAttributeArray(positionIndex));
500 Объявляет — auto velocityHandle = (useRaytrace && leaf.hasAttribute(velocityIndex)) ? VelocityHandleT::create(leaf.constAttributeArray(velocityIndex)) : VelocityHandleT::Ptr();
503 Объявляет — auto radiusHandle = (useRadius && leaf.hasAttribute(radiusIndex)) ? RadiusHandleT::create(leaf.constAttributeArray(radiusIndex)) : RadiusHandleT::Ptr();
507 Цикл — for (auto iter = leaf.beginIndexOn(mFilter); iter; ++iter)
512   Объявляет — const AttributeT attributeScale = getAttributeScale<AttributeT>( attributeHandle, stridedAttributeHandle, *iter);
515   Объявляет — float radiusWS = 1.0f, radius = 1.0f;
516   Если (useRadius)
517     Обновляет radiusWS операцией *= с radiusScale
518     Если (radiusHandle)
518       Обновляет radiusWS операцией *= с radiusHandle->get(*iter)
519     Если (isFrustum)
520       Записывает в radius значение radiusWS
521     Иначе
521       Если (voxelSize > 0.0f)
522         Записывает в radius значение radiusWS / voxelSize
528   Объявляет — bool doRadius = useRadius;
529   Если (!isFrustum && radius < radiusThreshold)
530     Записывает в doRadius значение false
533   Объявляет — float increment = shutterEndDt - shutterStartDt;
537   Объявляет — openvdb::Vec3f velocity(0.0f);
538   Объявляет — bool doRaytrace = useRaytrace;
539   Если (doRaytrace)
540     Если (increment < openvdb::math::Delta<float>::value())
541       Записывает в doRaytrace значение false
542     Иначе
543       Если (velocityHandle)
543         Записывает в velocity значение velocityHandle->get(*iter)
544       Если (mStaticCamera && velocity.lengthSqr() < openvdb::math::Delta<float>::value())
545         Записывает в doRaytrace значение false
550   Если (motionSteps > 1)
550     Обновляет increment операцией /= с float(motionSteps)
552   Объявляет — Vec3d position = positionHandle->get(*iter) + iter.getCoord().asVec3d();
554   Если (doRaytrace)
556     Записывает в position значение pointsTransform.indexToWorld(position)
558     Цикл — for (int motionStep = 0; motionStep <= motionSteps; motionStep++)
560       Объявляет — float offset = motionStep == motionSteps ? shutterEndDt : (shutterStartDt + increment * static_cast<float>(motionStep));
562       Объявляет — Vec3d samplePosition = position + velocity * offset;
564       Объявляет — const math::Transform* sampleTransform = &transform;
565       Если (!mSettings.camera.isStatic())
566         Записывает в sampleTransform значение &mSettings.camera.transform(motionStep)
567         Если (mSettings.camera.hasWeight(motionStep))
568           Объявляет — const float weight = mSettings.camera.weight(motionStep);
569           Объявляет — const Vec3d referencePosition = transform.worldToIndex(samplePosition);
570           Объявляет — const Vec3d adjustedPosition = sampleTransform->worldToIndex(samplePosition);
571           Записывает в motionPositions[motionStep] значение referencePosition + (adjustedPosition - referencePosition) * weight
572         Иначе
573           Записывает в motionPositions[motionStep] значение sampleTransform->worldToIndex(samplePosition)
575       Иначе
576         Записывает в motionPositions[motionStep] значение sampleTransform->worldToIndex(samplePosition)
578       Если (doRadius && isFrustum)
579         Объявляет — Vec3d left = sampleTransform->worldToIndex(samplePosition - Vec3d(radiusWS, 0, 0));
580         Объявляет — Vec3d right = sampleTransform->worldToIndex(samplePosition + Vec3d(radiusWS, 0, 0));
581         Объявляет — float width = static_cast<float>((right - left).length());
582         Объявляет — Vec3d top = sampleTransform->worldToIndex(samplePosition + Vec3d(0, radiusWS, 0));
583         Объявляет — Vec3d bottom = sampleTransform->worldToIndex(samplePosition - Vec3d(0, radiusWS, 0));
584         Объявляет — float height = static_cast<float>((top - bottom).length());
585         Записывает в frustumRadiusSizes[motionStep].x() значение width
586         Записывает в frustumRadiusSizes[motionStep].y() значение height
590     Объявляет — double totalDistance = 0.0;
591     Цикл — for (size_t i = 0; i < motionPositions.size()-1; i++)
592       Объявляет — Vec3d direction = motionPositions[i+1] - motionPositions[i];
593       Объявляет — double distance = direction.length();
594       Обновляет totalDistance операцией += с distance
597     Объявляет — double distanceWeight = totalDistance > 0.0 ? 1.0 / totalDistance : 1.0;
599     Если (doRadius && !mComputeMax)
601       Цикл — for (auto leaf = tempTree->beginLeaf(); leaf; ++leaf)
602         Вызывает leaf->setValuesOff()
604       Если (tempWeightAccessor)
605         Цикл — for (auto leaf = tempWeightTree->beginLeaf(); leaf; ++leaf)
606           Вызывает leaf->setValuesOff()
611     Цикл — for (int motionStep = 0; motionStep < motionSteps; motionStep++)
613       Объявляет — Vec3d startPosition = motionPositions[motionStep];
614       Объявляет — Vec3d endPosition = motionPositions[motionStep+1];
616       Объявляет — Vec3d direction(endPosition - startPosition);
617       Объявляет — double distance = direction.length();
622       Объявляет — float maxRadius = radius;
624       Если (doRadius && isFrustum)
625         Объявляет — const Vec2s& startRadius = frustumRadiusSizes[motionStep];
626         Объявляет — const Vec2s& endRadius = frustumRadiusSizes[motionStep+1];
628         Если (startRadius[0] < radiusThreshold && startRadius[1] < radiusThreshold && endRadius[0] < radiusThreshold && endRadius[1] < radiusThreshold)
630           Записывает в doRadius значение false
631         Иначе
634           Записывает в maxRadius значение std::max(startRadius[0], startRadius[1])
635           Записывает в maxRadius значение std::max(maxRadius, endRadius[0])
636           Записывает в maxRadius значение std::max(maxRadius, endRadius[1])
640       Если (doRadius)
641         Записывает в distanceWeight значение std::min(distanceWeight, 1.0)
648         Объявляет — double spherePacking = mSettings.accurateSphereMotionBlur ? 4.0 : 2.0;
650         Объявляет — const int steps = std::max(2, math::Ceil(distance * spherePacking / double(maxRadius)) + 1);
652         Объявляет — Vec3d sample(startPosition);
653         Объявляет — const Vec3d offset(direction / (steps-1));
655         Цикл — for (int step = 0; step < steps; step++)
656           Если (isFrustum)
657             Если (mComputeMax)
658               Если (mSettings.accurateFrustumRadius)
659                 Вызывает this->rasterFrustumSphere(sample, mScale * distanceWeight, attributeScale, radiusWS, transform, clipBBox, mInterrupter, modifyVoxelByDistanceOp)
661               Иначе
662                 Вызывает this->rasterApproximateFrustumSphere(sample, mScale * distanceWeight, attributeScale, radiusWS, transform, clipBBox, mInterrupter, modifyVoxelByDistanceOp)
665             Иначе
666               Если (mSettings.accurateFrustumRadius)
667                 Вызывает this->rasterFrustumSphere(sample, mScale * distanceWeight, attributeScale, radiusWS, transform, clipBBox, mInterrupter, modifyTempVoxelByDistanceOp)
669               Иначе
670                 Вызывает this->rasterApproximateFrustumSphere(sample, mScale * distanceWeight, attributeScale, radiusWS, transform, clipBBox, mInterrupter, modifyTempVoxelByDistanceOp)
674           Иначе
675             Если (mComputeMax)
676               Вызывает this->rasterVoxelSphere(sample, mScale * distanceWeight, attributeScale, radius, mInterrupter, modifyVoxelByDistanceOp)
678             Иначе
679               Вызывает this->rasterVoxelSphere(sample, mScale * distanceWeight, attributeScale, radius, mInterrupter, modifyTempVoxelByDistanceOp)
683           Если (step < (steps-1))
683             Обновляет sample операцией += с offset
684           Иначе
684             Записывает в sample значение endPosition
686       Иначе
688         Вызывает mDdaRay.setMinTime(math::Delta<double>::value())
689         Вызывает mDdaRay.setMaxTime(std::max(distance, math::Delta<double>::value()*2.0))
692         Вызывает direction.normalize()
693         Вызывает mDdaRay.setDir(direction)
696         Вызывает mDdaRay.setEye(startPosition + Vec3d(0.5))
699         Если (clipBBox)
700           Вызывает mDdaRay.clip(*clipBBox)
705         Объявляет — bool forceSum = motionStep > 0;
707         Вызывает mDda.init(mDdaRay)
708         Цикл с условием — while (true)
709           Объявляет — const Coord& voxel = mDda.voxel();
710           Объявляет — double delta = (mDda.next() - mDda.time()) * distanceWeight;
711           Если (forceSum)
712             Вызывает this->rasterPoint(voxel, mScale * delta, attributeScale, sumVoxelOp)
714             Записывает в forceSum значение false
715           Иначе
716             Вызывает this->rasterPoint(voxel, mScale * delta, attributeScale, modifyVoxelOp)
719           Если (!mDda.step())
719             Выходит из ближайшего цикла или switch — break;
724     Если (doRadius && !mComputeMax)
726       Цикл — for (auto iter = tempTree->cbeginValueOn(); iter; ++iter)
727         Вызывает valueAccessor.modifyValue(iter.getCoord(), SumOpT(*iter))
731       Если (weightAccessor)
732         Цикл — for (auto iter = tempWeightTree->cbeginValueOn(); iter; ++iter)
733           Вызывает weightAccessor->modifyValue(iter.getCoord(), SumOpT(*iter))
738   Иначе
739     Если (!mAlignedTransform)
740       Записывает в position значение transform.worldToIndex( pointsTransform.indexToWorld(position))
744     Если (doRadius)
745       Если (isFrustum)
746         Если (mSettings.accurateFrustumRadius)
747           Вызывает this->rasterFrustumSphere(position, mScale, attributeScale, radiusWS, transform, clipBBox, mInterrupter, modifyVoxelByDistanceOp)
749         Иначе
750           Вызывает this->rasterApproximateFrustumSphere(position, mScale, attributeScale, radiusWS, transform, clipBBox, mInterrupter, modifyVoxelByDistanceOp)
753       Иначе
754         Вызывает this->rasterVoxelSphere(position, mScale, attributeScale, radius, mInterrupter, modifyVoxelByDistanceOp)
757     Иначе
758       Вызывает this->rasterPoint(position, mScale, attributeScale, modifyVoxelOp)
766 Если (mDropBuffers)
767   Объявляет — typename PointLeafT::Buffer emptyBuffer(PartialCreate(), zeroVal<PointIndexT>());
768   Вызывает (const_cast<PointLeafT&>(leaf)).swap(emptyBuffer)
```

<a id="sym-1871126"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterizeOp::operator ()::__anon2d3408a00102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 405 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterizeOp::operator ()::__anon2d3408a00102(const Coord& ijk, const double scale, const AttributeT& attributeScale, const bool isTemp, const bool forceSum)
```

Лямбда AST · строки 405–436

```
403 Захват лямбды — [&]
406 Если (mMask && !mMask.valid(ijk, maskAccessor.get()))
406   Завершает вызов без значения
407 Если (isBool)
409   Если (!math::isZero<AttributeT>(attributeScale) && !math::isNegative<AttributeT>(attributeScale))
410     Вызывает valueAccessor.modifyValue(ijk, TrueOp(scale))
412 Иначе
413   Объявляет — ValueT weightValue = castValue<ValueT>(scale);
414   Объявляет — ValueT newValue = MultiplyOp<ValueT>::mul(weightValue, attributeScale);
415   Если (scaleByVoxelVolume)
416     Обновляет newValue операцией /= с static_cast<ValueT>(transform.voxelSize(ijk.asVec3d()).product())
418   Если (point_rasterize_internal::greaterThan(newValue, threshold))
419     Если (isTemp)
420       Вызывает tempValueAccessor->modifyValue(ijk, MaxOpT(newValue))
421       Если (tempWeightAccessor)
422         Вызывает tempWeightAccessor->modifyValue(ijk, MaxOpT(weightValue))
424     Иначе
425       Если (mComputeMax && !forceSum)
426         Вызывает valueAccessor.modifyValue(ijk, MaxOpT(newValue))
427       Иначе
428         Вызывает valueAccessor.modifyValue(ijk, SumOpT(newValue))
430       Если (weightAccessor)
431         Вызывает weightAccessor->modifyValue(ijk, SumOpT(weightValue))
```

<a id="sym-1871127"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterizeOp::operator ()::__anon2d3408a00202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 440 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterizeOp::operator ()::__anon2d3408a00202(const Coord& ijk, const double scale, const AttributeT& attributeScale)
```

Лямбда AST · строки 440–442

```
439 Захват лямбды — [&]
441 Вызывает doModifyVoxelOp(ijk, scale, attributeScale, /*isTemp=*/false, /*forceSum=*/false)
```

<a id="sym-1871128"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterizeOp::operator ()::__anon2d3408a00302

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 446 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterizeOp::operator ()::__anon2d3408a00302(const Coord& ijk, const double scale, const AttributeT& attributeScale)
```

Лямбда AST · строки 446–448

```
445 Захват лямбды — [&]
447 Вызывает doModifyVoxelOp(ijk, scale, attributeScale, /*isTemp=*/false, /*forceSum=*/true)
```

<a id="sym-1871129"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterizeOp::operator ()::__anon2d3408a00402

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 455 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterizeOp::operator ()::__anon2d3408a00402(const Coord& ijk, const double scale, const AttributeT& attributeScale, const double distanceSqr, const double radiusSqr, const bool isTemp)
```

Лямбда AST · строки 455–465

```
453 Захват лямбды — [&]
456 Если (distanceSqr >= radiusSqr)
456   Завершает вызов без значения
457 Если (isBool)
458   Вызывает valueAccessor.modifyValue(ijk, TrueOp(scale))
459 Иначе
460   Объявляет — double distance = std::sqrt(distanceSqr);
461   Объявляет — double radius = std::sqrt(radiusSqr);
462   Объявляет — double result = 1.0 - distance/radius;
463   Вызывает doModifyVoxelOp(ijk, result * scale, attributeScale, isTemp, /*forceSum=*/false)
```

<a id="sym-1871130"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterizeOp::operator ()::__anon2d3408a00502

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 470 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterizeOp::operator ()::__anon2d3408a00502(const Coord& ijk, const double scale, const AttributeT& attributeScale, const double distanceSqr, const double radiusSqr)
```

Лямбда AST · строки 470–472

```
468 Захват лямбды — [&]
471 Вызывает doModifyVoxelByDistanceOp(ijk, scale, attributeScale, distanceSqr, radiusSqr, /*isTemp=*/false)
```

<a id="sym-1871131"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterizeOp::operator ()::__anon2d3408a00602

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 477 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::RasterizeOp::operator ()::__anon2d3408a00602(const Coord& ijk, const double scale, const AttributeT& attributeScale, const double distanceSqr, const double radiusSqr)
```

Лямбда AST · строки 477–479

```
475 Захват лямбды — [&]
478 Вызывает doModifyVoxelByDistanceOp(ijk, scale, attributeScale, distanceSqr, radiusSqr, /*isTemp=*/true)
```

<a id="sym-1871132"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::GridCombinerOp::GridCombinerOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 809 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::GridCombinerOp::GridCombinerOp(GridT & grid,bool sum)
```

AST · строки 809–811

```
810 Инициализирует — : mTree(grid.tree()) , mSum(sum)
811 Пустое тело функции.
```

<a id="sym-1871133"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::GridCombinerOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 813 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::GridCombinerOp::operator ()(const GridT & grid)
```

AST · строки 813–836

```
815 Цикл — for (auto leaf = grid.tree().beginLeaf(); leaf; ++leaf)
816   Объявляет — auto* newLeaf = mTree.probeLeaf(leaf->origin());
817   Если (!newLeaf)
819     Объявляет — auto& tree = const_cast<GridT&>(grid).tree();
820     Вызывает mTree.addLeaf(tree.template stealNode<LeafT>(leaf->origin(), zeroVal<ValueType>(), false))
823   Иначе
825     Если (mSum)
826       Цикл — for (auto iter = leaf->cbeginValueOn(); iter; ++iter)
827         Вызывает newLeaf->modifyValue(iter.offset(), SumOpT(ValueType(*iter)))
829     Иначе
830       Цикл — for (auto iter = leaf->cbeginValueOn(); iter; ++iter)
831         Вызывает newLeaf->modifyValue(iter.offset(), MaxOpT(ValueType(*iter)))
```

<a id="sym-1871134"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::GridToRasterize::GridToRasterize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 860 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::GridToRasterize::GridToRasterize(GridPtr & grid,bool stream,const FrustumRasterizerSettings & settings,const FrustumRasterizerMask & mask)
```

AST · строки 860–866

```
863 Инициализирует — : mGrid(grid) , mStream(stream) , mSettings(settings) , mMask(mask)
866 Пустое тело функции.
```

<a id="sym-1871135"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::GridToRasterize::GridToRasterize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 868 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::GridToRasterize::GridToRasterize(GridConstPtr & grid,const FrustumRasterizerSettings & settings,const FrustumRasterizerMask & mask)
```

AST · строки 868–873

```
870 Инициализирует — : mGrid(ConstPtrCast<PointDataGridT>(grid)) , mStream(false) , mSettings(settings) , mMask(mask)
873 Пустое тело функции.
```

<a id="sym-1871136"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::GridToRasterize::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 875 · function

```
const typename PointDataGridT::TreeType & openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::GridToRasterize::tree() const
```

Возвращает результат mGrid->constTree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 875–878

```
877 Возвращает mGrid->constTree()
```

<a id="sym-1871137"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::GridToRasterize::setLeafPercentage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 880 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::GridToRasterize::setLeafPercentage(int percentage)
```

AST · строки 880–883

```
882 Записывает в mLeafPercentage значение math::Clamp(percentage, 0, 100)
```

<a id="sym-1871138"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::GridToRasterize::leafPercentage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 885 · function

```
int openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::GridToRasterize::leafPercentage() const
```

AST · строки 885–888

```
887 Возвращает mLeafPercentage
```

<a id="sym-1871139"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::GridToRasterize::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 890 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::GridToRasterize::memUsage() const
```

AST · строки 890–893

```
892 Возвращает mGrid->memUsage() + mLeafOffsets.capacity()
```

<a id="sym-1871140"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::GridToRasterize::rasterize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 896 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::GridToRasterize::rasterize(const Name & attribute,typename CombinableTraits<GridT>::T & combiner,typename CombinableTraits<GridT>::T * weightCombiner,const float scale,const FilterT & groupFilter,const bool computeMax,const bool reduceMemory,util::NullInterrupter * interrupter)
```

AST · строки 896–1008

```
901 Объявляет — using point_rasterize_internal::RasterizeOp;
903 Объявляет — const auto& velocityAttribute = mSettings.velocityMotionBlur ? mSettings.velocityAttribute : "";
905 Объявляет — const auto& radiusAttribute = mSettings.useRadius ? mSettings.radiusAttribute : "";
908 Объявляет — bool isPositionAttribute = attribute == "P";
909 Объявляет — bool isVelocityAttribute = attribute == mSettings.velocityAttribute;
910 Объявляет — bool isRadiusAttribute = attribute == mSettings.radiusAttribute;
913 Объявляет — const auto& attributeSet = mGrid->constTree().cbeginLeaf()->attributeSet();
914 Объявляет — const size_t attributeIndex = attributeSet.find(attribute);
915 Объявляет — const bool attributeExists = attributeIndex != points::AttributeSet::INVALID_POS;
917 Если (attributeExists)
920   Объявляет — const auto* attributeArray = attributeSet.getConst(attributeIndex);
921   Объявляет — const Index stride = bool(attributeArray) ? attributeArray->stride() : Index(1);
922   Объявляет — const auto& actualValueType = attributeSet.descriptor().valueType(attributeIndex);
923   Объявляет — const auto requestedValueType = Name(typeNameAsString<AttributeT>());
924   Объявляет — const bool packVector = stride == 3 && ((actualValueType == typeNameAsString<float>() && requestedValueType == typeNameAsString<Vec3f>()) || (actualValueType == typeNameAsString<double>() && requestedValueType == typeNameAsString<Vec3d>()) || (actualValueType == typeNameAsString<int32_t>() && requestedValueType == typeNameAsString<Vec3I>()));
931   Если (!packVector && actualValueType != requestedValueType)
932     Вызывает OPENVDB_THROW(TypeError, "Attribute type requested for rasterization \"" << requestedValueType << "\"" " must match attribute value type \"" << actualValueType << "\"")
938 Объявляет — tree::LeafManager<PointDataTreeT> leafManager(mGrid->tree());
941 Объявляет — const bool dropBuffers = mStream && reduceMemory;
944 Операция — using ResolvedFilterT = typename point_rasterize_internal::RasterGroupTraits<FilterT>::NewFilterT;
945 Объявляет — auto resolvedFilter = point_rasterize_internal::RasterGroupTraits<FilterT>::resolve( groupFilter, attributeSet);
949 Если (mLeafOffsets.empty())
950   Вызывает openvdb::points::pointOffsets(mLeafOffsets, mGrid->constTree(), resolvedFilter, /*inCoreOnly=*/false, mSettings.threaded)
955 Если (mStream)
956   Если (attributeExists && !isPositionAttribute && !isVelocityAttribute && !isRadiusAttribute)
957     Вызывает leafManager.foreach( [&](PointDataLeafT& leaf, size_t /*idx*/) { leaf.attributeArray(attributeIndex).setStreaming(true); }, mSettings.threaded)
964   Если (reduceMemory)
965     Объявляет — size_t positionIndex = attributeSet.find("P");
966     Вызывает leafManager.foreach( [&](PointDataLeafT& leaf, size_t /*idx*/) { leaf.attributeArray(positionIndex).setStreaming(true); }, mSettings.threaded)
971     Если (mSettings.velocityMotionBlur || !mSettings.camera.isStatic())
972       Объявляет — size_t velocityIndex = attributeSet.find(velocityAttribute);
973       Если (velocityIndex != points::AttributeSet::INVALID_POS)
974         Вызывает leafManager.foreach( [&](PointDataLeafT& leaf, size_t /*idx*/) { leaf.attributeArray(velocityIndex).setStreaming(true); }, mSettings.threaded)
981     Если (mSettings.useRadius)
982       Объявляет — size_t radiusIndex = attributeSet.find(radiusAttribute);
983       Если (radiusIndex != points::AttributeSet::INVALID_POS)
984         Вызывает leafManager.foreach( [&](PointDataLeafT& leaf, size_t /*idx*/) { leaf.attributeArray(radiusIndex).setStreaming(true); }, mSettings.threaded)
994 Объявляет — const bool alignedTransform = *(mSettings.transform) == mGrid->constTransform();
996 Объявляет — RasterizeOp<PointDataGridT, AttributeT, GridT, ResolvedFilterT> rasterizeOp( *mGrid, mLeafOffsets, attributeIndex, velocityAttribute, radiusAttribute, combiner, weightCombiner, dropBuffers, scale, resolvedFilter, computeMax, alignedTransform, mSettings.camera.isStatic(), mSettings, mMask, interrupter);
1000 Вызывает leafManager.foreach(rasterizeOp, mSettings.threaded)
1003 Если (reduceMemory && !mLeafOffsets.empty())
1004   Вызывает mLeafOffsets.clear()
1006   Вызывает mLeafOffsets.shrink_to_fit()
```

<a id="sym-1871141"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::GridToRasterize::rasterize::__anon2d3408a00702

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 958 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::GridToRasterize::rasterize::__anon2d3408a00702(PointDataLeafT& leaf, size_t )
```

Лямбда AST · строки 958–960

```
958 Захват лямбды — [&]
959 Вызывает leaf.attributeArray(attributeIndex).setStreaming(true)
```

<a id="sym-1871142"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::GridToRasterize::rasterize::__anon2d3408a00802

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 967 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::GridToRasterize::rasterize::__anon2d3408a00802(PointDataLeafT& leaf, size_t )
```

Лямбда AST · строки 967–969

```
967 Захват лямбды — [&]
968 Вызывает leaf.attributeArray(positionIndex).setStreaming(true)
```

<a id="sym-1871143"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::GridToRasterize::rasterize::__anon2d3408a00902

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 975 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::GridToRasterize::rasterize::__anon2d3408a00902(PointDataLeafT& leaf, size_t )
```

Лямбда AST · строки 975–977

```
975 Захват лямбды — [&]
976 Вызывает leaf.attributeArray(velocityIndex).setStreaming(true)
```

<a id="sym-1871144"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::GridToRasterize::rasterize::__anon2d3408a00a02

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 985 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::GridToRasterize::rasterize::__anon2d3408a00a02(PointDataLeafT& leaf, size_t )
```

Лямбда AST · строки 985–987

```
985 Захват лямбды — [&]
986 Вызывает leaf.attributeArray(radiusIndex).setStreaming(true)
```

<a id="sym-1871145"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::computeWeightedValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1022 · function

```
std::enable_if<!ValueTraits<ValueT>::IsVec,ValueT>::type openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::computeWeightedValue(const ValueT & value,const ValueT & weight)
```

AST · строки 1022–1032

```
1024 Объявляет — constexpr bool isSignedInt = std::is_integral<ValueT>() && std::is_signed<ValueT>();
1026 Если (!math::isFinite(weight) || math::isApproxZero(weight) || (isSignedInt && math::isNegative(weight)))
1028   Возвращает zeroVal<ValueT>()
1029 Иначе
1030   Возвращает value / weight
```

<a id="sym-1871146"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::computeWeightedValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1037 · function

```
std::enable_if<ValueTraits<ValueT>::IsVec,ValueT>::type openvdb::OPENVDB_VERSION_NAME::points::point_rasterize_internal::computeWeightedValue(const ValueT & value,const ValueT & weight)
```

AST · строки 1037–1053

```
1039 Операция — using ElementT = typename ValueTraits<ValueT>::ElementType;
1041 Объявляет — constexpr bool isSignedInt = std::is_integral<ElementT>() && std::is_signed<ElementT>();
1043 Объявляет — ValueT result(value);
1044 Цикл — for (int i=0; i<ValueTraits<ValueT>::Size; ++i)
1045   Если (!math::isFinite(weight[i]) || math::isApproxZero(weight[i]) || (isSignedInt && math::isNegative(weight[i])))
1047     Записывает в result[i] значение zeroVal<ElementT>()
1048   Иначе
1049     Записывает в result[i] значение value[i] / weight[i]
1052 Возвращает result
```

<a id="sym-1871147"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::RasterCamera

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1063 · function

```
openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::RasterCamera(const math::Transform & transform)
```

AST · строки 1063–1065

```
1064 Инициализирует — : mTransforms{transform} , mWeights{1}
1065 Пустое тело функции.
```

<a id="sym-1871148"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::isStatic

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1067 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::isStatic() const
```

AST · строки 1067–1070

```
1069 Возвращает mTransforms.size() <= 1
```

<a id="sym-1871149"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1072 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::clear()
```

AST · строки 1072–1076

```
1074 Вызывает mTransforms.clear()
1075 Вызывает mWeights.clear()
```

<a id="sym-1871150"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::appendTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1078 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::appendTransform(const math::Transform & transform,float weight)
```

AST · строки 1078–1082

```
1080 Вызывает mTransforms.push_back(transform)
1081 Вызывает mWeights.push_back(weight)
```

<a id="sym-1871151"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1084 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::size() const
```

Возвращает результат mTransforms.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1084–1087

```
1086 Возвращает mTransforms.size()
```

<a id="sym-1871152"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::simplify

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1089 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::simplify()
```

AST · строки 1089–1117

```
1092 Если (mTransforms.size() >= 2)
1093   Объявляет — const auto& transform = mTransforms.front();
1094   Объявляет — bool isStatic = true;
1095   Перебор — for (const auto& testTransform : mTransforms)
1096     Если (transform != testTransform)
1097       Записывает в isStatic значение false
1100   Если (isStatic)
1101     Цикл с условием — while (mTransforms.size() > 1)
1102       Вызывает mTransforms.pop_back()
1107 Если (!mWeights.empty())
1108   Объявляет — bool hasWeight = false;
1109   Цикл — for (Index i = 0; i < mWeights.size(); i++)
1110     Если (this->hasWeight(i))
1111       Записывает в hasWeight значение true
1112       Выходит из ближайшего цикла или switch — break;
1115   Если (!hasWeight)
1115     Вызывает mWeights.clear()
```

<a id="sym-1871153"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::hasWeight

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1119 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::hasWeight(Index i) const
```

AST · строки 1119–1124

```
1121 Если (mWeights.empty())
1121   Возвращает false
1122 Вызывает OPENVDB_ASSERT(i < mWeights.size())
1123 Возвращает !openvdb::math::isApproxEqual(mWeights[i], 1.0f, 1e-3f)
```

<a id="sym-1871154"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::weight

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1126 · function

```
float openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::weight(Index i) const
```

AST · строки 1126–1134

```
1128 Если (mWeights.empty())
1129   Возвращает 1.0f
1130 Иначе
1131   Вызывает OPENVDB_ASSERT(i < mWeights.size())
1132   Возвращает mWeights[i]
```

<a id="sym-1871155"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::transform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1136 · function

```
const math::Transform & openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::transform(Index i) const
```

Границы Ctags · строки 1136–1144

```
1138 Если (mTransforms.size() == 1)
1139   Возвращает mTransforms.front()
1140 Иначе
1141   Вызывает OPENVDB_ASSERT(i < mTransforms.size())
1142   Возвращает mTransforms[i]
```

<a id="sym-1871156"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::firstTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1146 · function

```
const math::Transform & openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::firstTransform() const
```

Границы Ctags · строки 1146–1150

```
1148 Вызывает OPENVDB_ASSERT(!mTransforms.empty())
1149 Возвращает mTransforms.front()
```

<a id="sym-1871157"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::lastTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1152 · function

```
const math::Transform & openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::lastTransform() const
```

Границы Ctags · строки 1152–1156

```
1154 Вызывает OPENVDB_ASSERT(!mTransforms.empty())
1155 Возвращает mTransforms.back()
```

<a id="sym-1871158"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::setShutter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1158 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::setShutter(float start,float end)
```

AST · строки 1158–1162

```
1160 Записывает в mShutterStart значение start
1161 Записывает в mShutterEnd значение end
```

<a id="sym-1871159"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::shutterStart

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1164 · function

```
float openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::shutterStart() const
```

AST · строки 1164–1167

```
1166 Возвращает mShutterStart
```

<a id="sym-1871160"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::shutterEnd

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1169 · function

```
float openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::shutterEnd() const
```

AST · строки 1169–1172

```
1171 Возвращает mShutterEnd
```

<a id="sym-1871161"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizerMask::FrustumRasterizerMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1178 · function

```
openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizerMask::FrustumRasterizerMask(const math::Transform & transform,const MaskGrid * mask,const BBoxd & bbox,const bool clipToFrustum,const bool invertMask)
```

AST · строки 1178–1232

```
1183 Инициализирует — : mMask() , mClipBBox() , mInvert(invertMask)
1193 Если (mask)
1195   Записывает в mMask значение MaskGrid::create()
1196   Вызывает mMask->setTransform(transform.copy())
1197   Вызывает tools::resampleToMatch<tools::PointSampler>(*mask, *mMask)
1200   Вызывает tools::prune(mMask->tree())
1204 Если (!bbox.empty())
1206   Объявляет — MaskGrid::Ptr tempMask = MaskGrid::create();
1207   Объявляет — CoordBBox coordBBox(Coord::floor(bbox.min()), Coord::ceil(bbox.max()));
1209   Вызывает tempMask->sparseFill(coordBBox, true, true)
1212   Объявляет — MaskGrid::Ptr bboxMask = MaskGrid::create();
1213   Вызывает bboxMask->setTransform(mMask ? mMask->transformPtr() : transform.copy())
1214   Вызывает tools::resampleToMatch<tools::PointSampler>(*tempMask, *bboxMask)
1217   Если (mMask)
1218     Вызывает mMask->topologyUnion(*bboxMask)
1219   Иначе
1220     Записывает в mMask значение bboxMask
1224 Если (clipToFrustum)
1225   Объявляет — auto frustumMap = transform.template constMap<math::NonlinearFrustumMap>();
1226   Если (frustumMap)
1227     Объявляет — const auto& frustumBBox = frustumMap->getBBox();
1228     Вызывает mClipBBox.reset(Coord::floor(frustumBBox.min()), Coord::ceil(frustumBBox.max()))
```

<a id="sym-1871162"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizerMask::operator bool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1234 · function

```
openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizerMask::operator bool() const
```

Границы Ctags · строки 1234–1237

```
1236 Возвращает mMask || !mClipBBox.empty()
```

<a id="sym-1871163"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizerMask::getTreePtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1240 · function

```
MaskTree::ConstPtr openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizerMask::getTreePtr() const
```

AST · строки 1240–1243

```
1242 Возвращает mMask ? mMask->treePtr() : MaskTree::ConstPtr()
```

<a id="sym-1871164"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizerMask::clipBBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1246 · function

```
const CoordBBox & openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizerMask::clipBBox() const
```

AST · строки 1246–1249

```
1248 Возвращает mClipBBox
```

<a id="sym-1871165"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizerMask::valid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1252 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizerMask::valid(const Coord & ijk,const tree::ValueAccessor<const MaskTree> * acc) const
```

AST · строки 1252–1258

```
1254 Объявляет — const bool maskValue = acc ? acc->isValueOn(ijk) : true;
1255 Объявляет — const bool insideMask = mInvert ? !maskValue : maskValue;
1256 Объявляет — const bool insideFrustum = mClipBBox.empty() ? true : mClipBBox.isInside(ijk);
1257 Возвращает insideMask && insideFrustum
```

<a id="sym-1871166"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::FrustumRasterizer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1265 · function

```
openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::FrustumRasterizer(const FrustumRasterizerSettings & settings,const FrustumRasterizerMask & mask,util::NullInterrupter * interrupt)
```

AST · строки 1265–1276

```
1268 Инициализирует — : mSettings(settings) , mMask(mask) , mInterrupter(interrupt)
1272 Если (mSettings.velocityAttribute.empty() && mSettings.velocityMotionBlur)
1273   Вызывает OPENVDB_THROW(ValueError, "Using velocity motion blur during rasterization requires a velocity attribute.")
```

<a id="sym-1871167"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::addPoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1280 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::addPoints(GridConstPtr & grid)
```

AST · строки 1280–1287

```
1283 Если (!grid || grid->tree().empty())
1283   Завершает вызов без значения
1286 Вызывает mPointGrids.emplace_back(grid, mSettings, mMask)
```

<a id="sym-1871168"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::addPoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1291 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::addPoints(GridPtr & grid,bool stream)
```

AST · строки 1291–1297

```
1294 Если (!grid || grid->tree().empty())
1294   Завершает вызов без значения
1296 Вызывает mPointGrids.emplace_back(grid, stream, mSettings, mMask)
```

<a id="sym-1871169"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1301 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::clear()
```

Передаёт управление mPointGrids.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1301–1304

```
1303 Вызывает mPointGrids.clear()
```

<a id="sym-1871170"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1308 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::size() const
```

Возвращает результат mPointGrids.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1308–1311

```
1310 Возвращает mPointGrids.size()
```

<a id="sym-1871171"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1315 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::memUsage() const
```

AST · строки 1315–1322

```
1317 Объявляет — size_t mem = sizeof(*this) + sizeof(mPointGrids);
1318 Перебор — for (const auto& grid : mPointGrids)
1319   Обновляет mem операцией += с grid.memUsage()
1321 Возвращает mem
```

<a id="sym-1871172"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::rasterizeUniformDensity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1327 · function

```
FloatGrid::Ptr openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::rasterizeUniformDensity(RasterMode mode,bool reduceMemory,float scale,const FilterT & filter)
```

AST · строки 1327–1335

```
1331 Объявляет — auto density = rasterizeAttribute<FloatGrid, float>("", mode, reduceMemory, scale, filter);
1333 Вызывает density->setName("density")
1334 Возвращает density
```

<a id="sym-1871173"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::rasterizeDensity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1340 · function

```
FloatGrid::Ptr openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::rasterizeDensity(const openvdb::Name & attribute,RasterMode mode,bool reduceMemory,float scale,const FilterT & filter)
```

AST · строки 1340–1347

```
1343 Объявляет — auto density = rasterizeAttribute<FloatGrid, float>(attribute, mode, reduceMemory, scale, filter);
1345 Вызывает density->setName("density")
1346 Возвращает density
```

<a id="sym-1871174"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::rasterizeAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1352 · function

```
GridBase::Ptr openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::rasterizeAttribute(const Name & attribute,RasterMode mode,bool reduceMemory,float scale,const FilterT & filter)
```

AST с фрагментами · строки 1352–1416

```
1357 Объявляет — Name sourceType;
1358 Объявляет — Index stride(0);
1359 Перебор — for (const auto& points : mPointGrids)
1360   Объявляет — auto leaf = points.tree().cbeginLeaf();
1361   Объявляет — const auto& descriptor = leaf->attributeSet().descriptor();
1362   Объявляет — const size_t targetIndex = descriptor.find(attribute);
1364   Если (targetIndex == points::AttributeSet::INVALID_POS)
1364     Переходит к следующей итерации — continue;
1365   Объявляет — const auto* attributeArray = leaf->attributeSet().getConst(attribute);
1366   Если (!attributeArray)
1366     Переходит к следующей итерации — continue;
1367   Записывает в stride значение attributeArray->stride()
1368   Записывает в sourceType значение descriptor.valueType(targetIndex)
1369   Если (!sourceType.empty())
1369     Выходит из ближайшего цикла или switch — break;
1374 Если (sourceType.empty())
1374   Возвращает {}
1376 Если (stride == 1 && sourceType == typeNameAsString<float>())
1377   Операция — using GridT = typename PointDataGridT::template ValueConverter<float>::Type;
1378   Возвращает rasterizeAttribute<GridT, float>(attribute, mode, reduceMemory, scale, filter)
1381   Ветка препроцессора — #ifndef ONLY_RASTER_FLOAT
1382 Иначе
1382   Если ( sourceType == typeNameAsString<Vec3f>() || (stride == 3 && sourceType == typeNameAsString<float>()))
1384     Операция — using GridT = typename PointDataGridT::template ValueConverter<Vec3f>::Type;
1385     Возвращает rasterizeAttribute<GridT, Vec3f>(attribute, mode, reduceMemory, scale, filter)
1386   Иначе
1386     Если ( sourceType == typeNameAsString<Vec3d>() || (stride == 3 && sourceType == typeNameAsString<double>()))
1388       Операция — using GridT = typename PointDataGridT::template ValueConverter<Vec3d>::Type;
1389       Возвращает rasterizeAttribute<GridT, Vec3d>(attribute, mode, reduceMemory, scale, filter)
1390     Иначе
1390       Если ( sourceType == typeNameAsString<Vec3i>() || (stride == 3 && sourceType == typeNameAsString<int32_t>()))
1392         Операция — using GridT = typename PointDataGridT::template ValueConverter<Vec3i>::Type;
1393         Возвращает rasterizeAttribute<GridT, Vec3i>(attribute, mode, reduceMemory, scale, filter)
1394       Иначе
1394         Если (stride == 1 && sourceType == typeNameAsString<int16_t>())
1395           Операция — using GridT = typename PointDataGridT::template ValueConverter<Int32>::Type;
1396           Возвращает rasterizeAttribute<GridT, int16_t>(attribute, mode, reduceMemory, scale, filter)
1397         Иначе
1397           Если (stride == 1 && sourceType == typeNameAsString<int32_t>())
1398             Операция — using GridT = typename PointDataGridT::template ValueConverter<Int32>::Type;
1399             Возвращает rasterizeAttribute<GridT, int32_t>(attribute, mode, reduceMemory, scale, filter)
1400           Иначе
1400             Если (stride == 1 && sourceType == typeNameAsString<int64_t>())
1401               Операция — using GridT = typename PointDataGridT::template ValueConverter<Int64>::Type;
1402               Возвращает rasterizeAttribute<GridT, int64_t>(attribute, mode, reduceMemory, scale, filter)
1403             Иначе
1403               Если (stride == 1 && sourceType == typeNameAsString<double>())
1404                 Операция — using GridT = typename PointDataGridT::template ValueConverter<double>::Type;
1405                 Возвращает rasterizeAttribute<GridT, double>(attribute, mode, reduceMemory, scale, filter)
1406               Иначе
1406                 Если (stride == 1 && sourceType == typeNameAsString<bool>())
1407                   Операция — using GridT = typename PointDataGridT::template ValueConverter<bool>::Type;
1408                   Возвращает rasterizeAttribute<GridT, bool>(attribute, mode, reduceMemory, true, filter)
1409                   Операция — #endif
1410                 Иначе
1411                   Объявляет — std::ostringstream ostr;
1412                   Операция — ostr << "Cannot rasterize attribute of type - " << sourceType
1413                   Если (stride > 1)
1413                     Операция — ostr << " x " << stride
1414                   Вызывает OPENVDB_THROW(TypeError, ostr.str())
```

<a id="sym-1871175"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::rasterizeAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1421 · function

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::rasterizeAttribute(const Name & attribute,RasterMode mode,bool reduceMemory,float scale,const FilterT & filter)
```

AST с фрагментами · строки 1421–1435

```
1424 Если (attribute == "P")
1425   Вызывает OPENVDB_THROW(ValueError, "Cannot rasterize position attribute.")
1428 Объявляет — auto grid = GridT::create();
1429 Вызывает grid->setName(attribute)
1430 Вызывает grid->setTransform(mSettings.transform->copy())
1432 Вызывает this->performRasterization<AttributeT>(*grid, mode, attribute, reduceMemory, scale, filter)
1434 Возвращает grid
```

<a id="sym-1871176"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::rasterizeMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1440 · function

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::rasterizeMask(bool reduceMemory,const FilterT & filter)
```

AST · строки 1440–1451

```
1442 Операция — using ValueT = typename GridT::ValueType;
1444 Операция — static_assert(point_rasterize_internal::BoolTraits<ValueT>::IsBool, "Value type of mask to be rasterized must be bool or ValueMask.");
1447 Объявляет — auto grid = rasterizeAttribute<GridT, ValueT>("", RasterMode::ACCUMULATE, reduceMemory, true, filter);
1448 Вызывает grid->setName("mask")
1450 Возвращает grid
```

<a id="sym-1871177"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::performRasterization

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1456 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::performRasterization(GridT & grid,RasterMode mode,const openvdb::Name & attribute,bool reduceMemory,float scale,const FilterT & filter)
```

AST · строки 1456–1573

```
1460 Объявляет — using openvdb::points::point_mask_internal::GridCombinerOp;
1461 Объявляет — using point_rasterize_internal::computeWeightedValue;
1463 Операция — using TreeT = typename GridT::TreeType;
1464 Операция — using LeafT = typename TreeT::LeafNodeType;
1465 Операция — using ValueT = typename TreeT::ValueType;
1466 Операция — using CombinerOpT = typename point_rasterize_internal::CombinableTraits<GridT>::OpT;
1467 Операция — using CombinableT = typename point_rasterize_internal::CombinableTraits<GridT>::T;
1470 Если (mInterrupter)
1471   Объявляет — std::stringstream ss;
1472   Операция — ss << "Rasterizing Points "
1473   Если (!mSettings.camera.isStatic() || mSettings.velocityMotionBlur)
1474     Операция — ss << "with Motion Blur "
1476   Если (mSettings.transform->isLinear())
1477     Операция — ss << "to Linear Volume"
1478   Иначе
1479     Операция — ss << "to Frustum Volume"
1481   Вызывает mInterrupter->start(ss.str().c_str())
1484 Объявляет — const bool useMaximum = mode == RasterMode::MAXIMUM;
1485 Объявляет — const bool useWeight = mode == RasterMode::AVERAGE;
1487 Если (useMaximum && VecTraits<ValueT>::IsVec)
1488   Вызывает OPENVDB_THROW(ValueError, "Cannot use maximum mode when rasterizing vector attributes.")
1492 Если ((useMaximum || useWeight) && point_rasterize_internal::BoolTraits<ValueT>::IsBool)
1493   Вызывает OPENVDB_THROW(ValueError, "Cannot use maximum or average modes when rasterizing bool attributes.")
1497 Объявляет — CombinableT combiner;
1498 Объявляет — CombinableT weightCombiner;
1499 Объявляет — CombinableT* weightCombinerPtr = useWeight ? &weightCombiner : nullptr;
1504 Если (mInterrupter)
1505   Если (mPointGrids.size() == 1)
1506     Вызывает mPointGrids[0].setLeafPercentage(100)
1508   Иначе
1510     Объявляет — Index64 leafCount(0);
1511     Объявляет — std::vector<Index64> leafCounts;
1512     Вызывает leafCounts.reserve(mPointGrids.size())
1513     Перебор — for (auto& points : mPointGrids)
1514       Обновляет leafCount операцией += с points.tree().leafCount()
1515       Вызывает leafCounts.push_back(leafCount)
1519     Если (leafCount == Index64(0))
1519       Операция — leafCount++
1522     Цикл — for (size_t i = 0; i < leafCounts.size(); i++)
1523       Объявляет — int percentage = static_cast<int>(math::Round((static_cast<float>(leafCounts[i]))/ static_cast<float>(leafCount)));
1525       Вызывает mPointGrids[i].setLeafPercentage(percentage)
1532 Перебор — for (auto& points : mPointGrids)
1534   Вызывает points.template rasterize<AttributeT, GridT>( attribute, combiner, weightCombinerPtr, scale, filter, mode == RasterMode::MAXIMUM, reduceMemory, mInterrupter)
1541   Если (mInterrupter && mInterrupter->wasInterrupted(points.leafPercentage()))
1543     Выходит из ближайшего цикла или switch — break;
1549 Объявляет — CombinerOpT combineOp(grid, mode != RasterMode::MAXIMUM);
1550 Вызывает combiner.combine_each(combineOp)
1552 Если (useWeight)
1556   Объявляет — auto weightGrid = GridT::create(ValueT(1));
1557   Объявляет — CombinerOpT weightCombineOp(*weightGrid, /*sum=*/true);
1558   Вызывает weightCombiner.combine_each(weightCombineOp)
1560   Объявляет — tree::LeafManager<TreeT> leafManager(grid.tree());
1561   Вызывает leafManager.foreach( [&](LeafT& leaf, size_t /*idx*/) { auto weightAccessor = weightGrid->getConstAccessor(); for (auto iter = leaf.beginValueOn(); iter; ++iter) { auto weight = weightAccessor.getValue(iter.getCoord()); iter.setValue(computeWeightedValue(iter.getValue(), weight)); } }, mSettings.threaded)
1572 Если (mInterrupter)
1572   Вызывает mInterrupter->end()
```

<a id="sym-1871178"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::performRasterization::__anon2d3408a00b02

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeFrustumImpl.h, строка 1562 · function

```
openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::performRasterization::__anon2d3408a00b02(LeafT& leaf, size_t )
```

Лямбда AST · строки 1562–1568

```
1562 Захват лямбды — [&]
1563 Объявляет — auto weightAccessor = weightGrid->getConstAccessor();
1564 Цикл — for (auto iter = leaf.beginValueOn(); iter; ++iter)
1565   Объявляет — auto weight = weightAccessor.getValue(iter.getCoord());
1566   Вызывает iter.setValue(computeWeightedValue(iter.getValue(), weight))
```

<a id="sym-1871179"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedRadius::FixedRadius

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 29 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedRadius::FixedRadius(const ValueT ris)
```

AST · строки 29–29

```
29 Инициализирует — : mR(ris)
29 Пустое тело функции.
```

<a id="sym-1871180"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedRadius::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 30 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedRadius::reset(const PointDataTree::LeafNodeType &) const
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1871181"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedRadius::eval

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 31 · function

```
const FixedRadius & openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedRadius::eval(const Index) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 31–31

```
31 Возвращает *this
```

<a id="sym-1871182"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedRadius::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 32 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedRadius::get() const
```

AST · строки 32–32

```
32 Возвращает mR
```

<a id="sym-1871183"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedBandRadius::FixedBandRadius

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 47 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedBandRadius::FixedBandRadius(const ValueT ris,const float hb)
```

AST · строки 47–53

```
48 Инициализирует — : FixedRadius<ValueT>(ris) , mMinSearchIS(math::Max(ValueT(0.0), ris - ValueT(hb))) , mMaxSearchIS(ris + ValueT(hb)) , mMinSearchSqIS(mMinSearchIS*mMinSearchIS) , mMaxSearchSqIS(mMaxSearchIS*mMaxSearchIS) , mHalfBand(hb)
53 Пустое тело функции.
```

<a id="sym-1871184"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedBandRadius::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 55 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedBandRadius::reset(const PointDataTree::LeafNodeType &) const
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1871185"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedBandRadius::eval

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 57 · function

```
const FixedBandRadius openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedBandRadius::eval(const Index,const ValueT scale) const
```

AST · строки 57–61

```
59 Если (scale == 1.0)
59   Возвращает *this
60 Возвращает FixedBandRadius(this->get() * scale, this->halfband())
```

<a id="sym-1871186"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedBandRadius::eval

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 63 · function

```
const FixedBandRadius & openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedBandRadius::eval(const Index) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 63–63

```
63 Возвращает *this
```

<a id="sym-1871187"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedBandRadius::halfband

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 64 · function

```
float openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedBandRadius::halfband() const
```

AST · строки 64–64

```
64 Возвращает mHalfBand
```

<a id="sym-1871188"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedBandRadius::min

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 66 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedBandRadius::min() const
```

AST · строки 66–66

```
66 Возвращает mMinSearchIS
```

<a id="sym-1871189"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedBandRadius::minSq

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 67 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedBandRadius::minSq() const
```

AST · строки 67–67

```
67 Возвращает mMinSearchSqIS
```

<a id="sym-1871190"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedBandRadius::max

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 68 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedBandRadius::max() const
```

AST · строки 68–68

```
68 Возвращает mMaxSearchIS
```

<a id="sym-1871191"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedBandRadius::maxSq

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 69 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedBandRadius::maxSq() const
```

AST · строки 69–69

```
69 Возвращает mMaxSearchSqIS
```

<a id="sym-1871192"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedBandRadius::FixedBandRadius

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 85 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedBandRadius::FixedBandRadius(const Vec3f ris,const float hb)
```

AST · строки 85–87

```
86 Инициализирует — : FixedRadius<Vec3f>(ris) , mHalfBand(hb)
87 Пустое тело функции.
```

<a id="sym-1871193"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedBandRadius::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 88 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedBandRadius::reset(const PointDataTree::LeafNodeType &) const
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-1871194"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedBandRadius::eval

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 89 · function

```
const FixedBandRadius & openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedBandRadius::eval(const Index) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 89–89

```
89 Возвращает *this
```

<a id="sym-1871195"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedBandRadius::halfband

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 90 · function

```
float openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedBandRadius::halfband() const
```

AST · строки 90–90

```
90 Возвращает mHalfBand
```

<a id="sym-1871196"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VaryingRadius::VaryingRadius

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 103 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VaryingRadius::VaryingRadius(const size_t ridx,const ScaleT scale=ScaleT (1.0))
```

AST · строки 103–104

```
104 Инициализирует — : mRIdx(ridx), mRHandle(), mScale(scale)
104 Пустое тело функции.
```

<a id="sym-1871197"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VaryingRadius::VaryingRadius

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 105 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VaryingRadius::VaryingRadius(const VaryingRadius & other)
```

AST · строки 105–106

```
106 Инициализирует — : mRIdx(other.mRIdx), mRHandle(), mScale(other.mScale)
106 Пустое тело функции.
```

<a id="sym-1871198"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VaryingRadius::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 108 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VaryingRadius::size() const
```

Возвращает результат mRHandle->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает mRHandle->size()
```

<a id="sym-1871199"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VaryingRadius::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 110 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VaryingRadius::reset(const PointDataTree::LeafNodeType & leaf)
```

AST · строки 110–113

```
112 Вызывает mRHandle.reset(new RadiusHandleT(leaf.constAttributeArray(mRIdx)))
```

<a id="sym-1871200"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VaryingRadius::eval

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 116 · function

```
auto openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VaryingRadius::eval(const Index id,const ScaleT scale=ScaleT (1.0)) const
```

AST · строки 116–121

```
118 Вызывает OPENVDB_ASSERT(mRHandle)
119 Объявляет — auto x = mRHandle->get(id) * mScale * scale;
120 Возвращает FixedRadius<decltype(x)>(x)
```

<a id="sym-1871201"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VaryingBandRadius::VaryingBandRadius

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 137 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VaryingBandRadius::VaryingBandRadius(const size_t ridx,const float halfband,const ScaleT scale=ScaleT (1.0))
```

AST · строки 137–139

```
139 Инициализирует — : BaseT(ridx, scale), mHalfBand(halfband)
139 Пустое тело функции.
```

<a id="sym-1871202"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VaryingBandRadius::halfband

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 141 · function

```
float openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VaryingBandRadius::halfband() const
```

AST · строки 141–141

```
141 Возвращает mHalfBand
```

<a id="sym-1871203"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VaryingBandRadius::eval

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 142 · function

```
auto openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VaryingBandRadius::eval(const Index id,const ScaleT scale=ScaleT (1.0)) const
```

AST · строки 142–146

```
144 Объявляет — auto r = this->BaseT::eval(id, scale).get();
145 Возвращает FixedBandRadius<decltype(r)>(r, mHalfBand)
```

<a id="sym-1871204"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SignedDistanceFieldTransfer::range

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 181 · function

```
Vec3i openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SignedDistanceFieldTransfer::range(const Coord &,size_t) const
```

AST · строки 181–181

```
181 Возвращает mMaxKernelWidth
```

<a id="sym-1871205"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SignedDistanceFieldTransfer::initialize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 183 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SignedDistanceFieldTransfer::initialize(const Coord & origin,const size_t idx,const CoordBBox & bounds)
```

AST · строки 183–187

```
185 Вызывает VolumeTransferT::initialize(origin, idx, bounds)
186 Вызывает FilteredTransferT::initialize(origin, idx, bounds)
```

<a id="sym-1871206"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SignedDistanceFieldTransfer::startPointLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 189 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SignedDistanceFieldTransfer::startPointLeaf(const PointDataTree::LeafNodeType & leaf)
```

AST · строки 189–197

```
191 Вызывает FilteredTransferT::startPointLeaf(leaf)
192 Записывает в mPosition значение std::make_unique<PositionHandleT>(leaf.constAttributeArray(mPIdx))
193 Вызывает mRadius.reset(leaf)
195 Если (CPG)
195   Записывает в mPLeafMask значение (Index64(mIds->find(&leaf)->second) << 32)
196 Возвращает true
```

<a id="sym-1871207"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SignedDistanceFieldTransfer::SignedDistanceFieldTransfer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 202 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SignedDistanceFieldTransfer::SignedDistanceFieldTransfer(const size_t pidx,const Vec3i width,const RadiusType & rt,const math::Transform & source,const FilterT & filter,util::NullInterrupter * interrupt,SdfT & surface,Int64Tree * cpg,const std::unordered_map<const PointDataTree::LeafNodeType *,Index> * ids,typename std::enable_if<EnableT>::type * =0)
```

AST · строки 202–225

```
212 Инициализирует — : TransformTransfer(source, surface.transform()) , FilteredTransferT(filter) , InterruptableTransfer(interrupt) , VolumeTransferT(&(surface.tree()), cpg) , mPIdx(pidx) , mPosition() , mMaxKernelWidth(width) , mRadius(rt) , mBackground(surface.background()) , mDx(surface.voxelSize()[0]) , mIds(ids) , mPLeafMask(0)
224 Вызывает OPENVDB_ASSERT(cpg && ids)
```

<a id="sym-1871208"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SignedDistanceFieldTransfer::SignedDistanceFieldTransfer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 229 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SignedDistanceFieldTransfer::SignedDistanceFieldTransfer(const size_t pidx,const Vec3i width,const RadiusType & rt,const math::Transform & source,const FilterT & filter,util::NullInterrupter * interrupt,SdfT & surface,Int64Tree *,const std::unordered_map<const PointDataTree::LeafNodeType *,Index> *,typename std::enable_if<!EnableT>::type * =0)
```

AST · строки 229–250

```
239 Инициализирует — : TransformTransfer(source, surface.transform()) , FilteredTransferT(filter) , InterruptableTransfer(interrupt) , VolumeTransferT(surface.tree()) , mPIdx(pidx) , mPosition() , mMaxKernelWidth(width) , mRadius(rt) , mBackground(surface.background()) , mDx(surface.voxelSize()[0]) , mIds(nullptr) , mPLeafMask(0)
250 Пустое тело функции.
```

<a id="sym-1871209"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SignedDistanceFieldTransfer::SignedDistanceFieldTransfer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 252 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SignedDistanceFieldTransfer::SignedDistanceFieldTransfer(const SignedDistanceFieldTransfer & other)
```

AST · строки 252–264

```
253 Инициализирует — : TransformTransfer(other) , FilteredTransferT(other) , InterruptableTransfer(other) , VolumeTransferT(other) , mPIdx(other.mPIdx) , mPosition() , mMaxKernelWidth(other.mMaxKernelWidth) , mRadius(other.mRadius) , mBackground(other.mBackground) , mDx(other.mDx) , mIds(other.mIds) , mPLeafMask(0)
264 Пустое тело функции.
```

<a id="sym-1871210"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SphericalTransfer::SphericalTransfer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 297 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SphericalTransfer::SphericalTransfer(const size_t pidx,const size_t width,const RadiusType & rt,const math::Transform & source,const FilterT & filter,util::NullInterrupter * interrupt,SdfT & surface,Int64Tree * cpg=nullptr,const std::unordered_map<const PointDataTree::LeafNodeType *,Index> * ids=nullptr)
```

AST · строки 297–306

```
306 Инициализирует — : SphericalTransfer(pidx, Vec3i(width), rt, source, filter, interrupt, surface, cpg, ids)
306 Пустое тело функции.
```

<a id="sym-1871211"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SphericalTransfer::rasterizePoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 312 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SphericalTransfer::rasterizePoint(const Coord & ijk,const Index id,const CoordBBox & bounds)
```

AST · строки 312–329

```
316 Если (!BaseT::filter(id))
316   Завершает вызов без значения
319 Ветка препроцессора — #if defined(__GNUC__) && !defined(__clang__)
320   Операция — #pragma GCC diagnostic push
321   Операция — #pragma GCC diagnostic ignored "-Wmaybe-uninitialized"
323 Объявляет — Vec3d P = ijk.asVec3d() + Vec3d(this->mPosition->get(id));
324 Ветка препроцессора — #if defined(__GNUC__) && !defined(__clang__)
325   Операция — #pragma GCC diagnostic pop
327 Записывает в P значение this->transformSourceToTarget(P)
328 Вызывает this->rasterizePoint(P, id, bounds, this->mRadius.eval(id))
```

<a id="sym-1871212"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SphericalTransfer::endPointLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 333 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SphericalTransfer::endPointLeaf(const PointDataTree::LeafNodeType &)
```

AST · строки 333–337

```
336 Возвращает !(this->template mask<0>()->isOff())
```

<a id="sym-1871213"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SphericalTransfer::finalize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 339 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SphericalTransfer::finalize(const Coord &,const size_t)
```

AST · строки 339–352

```
344 Объявляет — auto& mask = *(this->template mask<0>());
345 Объявляет — auto* const data = this->template buffer<0>();
346 Цикл — for (auto iter = mask.beginOn(); iter; ++iter)
347   Если (data[iter.pos()] == this->mBackground)
347     Вызывает mask.setOff(iter.pos())
350 Если (CPG)
350   Записывает в *(this->template mask<CPG ? 1 : 0>()) значение mask
351 Возвращает true
```

<a id="sym-1871214"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SphericalTransfer::SphericalTransfer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 359 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SphericalTransfer::SphericalTransfer(const size_t pidx,const Vec3i width,const RadiusType & rt,const math::Transform & source,const FilterT & filter,util::NullInterrupter * interrupt,SdfT & surface,Int64Tree * cpg=nullptr,const std::unordered_map<const PointDataTree::LeafNodeType *,Index> * ids=nullptr)
```

AST · строки 359–368

```
368 Инициализирует — : BaseT(pidx, width, rt, source, filter, interrupt, surface, cpg, ids)
368 Пустое тело функции.
```

<a id="sym-1871215"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SphericalTransfer::rasterizePoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 377 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SphericalTransfer::rasterizePoint(const Vec3d & P,const Index id,const CoordBBox & bounds,const FixedBandRadius<ElemT> & r)
```

AST с фрагментами · строки 377–443

```
382 Объявляет — const RealT max = r.max();
383 Объявляет — CoordBBox intersectBox(Coord::round(P - max), Coord::round(P + max));
384 Вызывает intersectBox.intersect(bounds)
385 Если (intersectBox.empty())
385   Завершает вызов без значения
387 Объявляет — auto* const data = this->template buffer<0>();
388 Объявляет — auto* const cpg = CPG ? this->template buffer<CPG ? 1 : 0>() : nullptr;
389 Объявляет — auto& mask = *(this->template mask<0>());
399 Объявляет — const RealT min2 = r.minSq() == 0.0 ? -1.0 : r.minSq();
400 Объявляет — const RealT max2 = r.maxSq();
402 Объявляет — const Coord& a(intersectBox.min());
403 Объявляет — const Coord& b(intersectBox.max());
404 Цикл — for (Coord c = a; c.x() <= b.x(); ++c.x())
405   Объявляет — const RealT x2 = static_cast<RealT>(math::Pow2(c.x() - P[0]));
406   Объявляет — const Index i = ((c.x() & (DIM-1u)) << 2*LOG2DIM);
407   Цикл — for (c.y() = a.y(); c.y() <= b.y(); ++c.y())
408     Объявляет — const RealT x2y2 = static_cast<RealT>(x2 + math::Pow2(c.y() - P[1]));
409     Объявляет — const Index ij = i + ((c.y() & (DIM-1u)) << LOG2DIM);
410     Цикл — for (c.z() = a.z(); c.z() <= b.z(); ++c.z())
411       Объявляет — const Index offset = ij + /*k*/(c.z() & (DIM-1u));
412       Если (!mask.isOn(offset))
412         Переходит к следующей итерации — continue;
414       Объявляет — const RealT x2y2z2 = static_cast<RealT>(x2y2 + math::Pow2(c.z() - P[2]));
415       Если (x2y2z2 >= max2)
415         Переходит к следующей итерации — continue;
416       Если (x2y2z2 <= min2)
417         Записывает в data[offset] значение -(this->mBackground)
418         Вызывает mask.setOff(offset)
419         Переходит к следующей итерации — continue;
422       Объявляет — const ValueT d = ValueT(this->mDx * (math::Sqrt(x2y2z2) - r.get()));
423       Объявляет — ValueT& v = data[offset];
424       Если (d < v)
425         Записывает в v значение d
426         Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN if (CPG) cpg[offset] = Int64(this->mPLeafMask | Index64(id));
428         Операция — OPENVDB_NO_TYPE_CONVERSION_WARNING_END
```

<a id="sym-1871216"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::AveragePositionTransfer::PosRadPair::addP

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 472 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::AveragePositionTransfer::PosRadPair::addP(const math::Vec3<S> & v)
```

AST · строки 472–472

```
472 Обновляет P операцией += с v
```

<a id="sym-1871217"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::AveragePositionTransfer::PosRadPair::addR

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 473 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::AveragePositionTransfer::PosRadPair::addR(const S r)
```

AST · строки 473–473

```
473 Обновляет R операцией += с r
```

<a id="sym-1871218"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::AveragePositionTransfer::PosRadPair::multR

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 474 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::AveragePositionTransfer::PosRadPair::multR(const S w)
```

AST · строки 474–474

```
474 Обновляет R операцией *= с w
```

<a id="sym-1871219"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::AveragePositionTransfer::PosRadPair::multP

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 475 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::AveragePositionTransfer::PosRadPair::multP(const S w)
```

AST · строки 475–475

```
475 Обновляет P операцией *= с w
```

<a id="sym-1871220"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::AveragePositionTransfer::PosRadPair::length

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 476 · function

```
RealT openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::AveragePositionTransfer::PosRadPair::length() const
```

AST · строки 476–476

```
476 Возвращает P.length() - R
```

<a id="sym-1871221"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::AveragePositionTransfer::AveragePositionTransfer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 481 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::AveragePositionTransfer::AveragePositionTransfer(const size_t pidx,const size_t width,const RadiusType & rt,const RealT search,const math::Transform & source,const FilterT & filter,util::NullInterrupter * interrupt,SdfT & surface,Int64Tree * cpg=nullptr,const std::unordered_map<const PointDataTree::LeafNodeType *,Index> * ids=nullptr)
```

AST · строки 481–491

```
491 Инициализирует — : AveragePositionTransfer(pidx, Vec3i(width), rt, search, source, filter, interrupt, surface, cpg, ids)
491 Пустое тело функции.
```

<a id="sym-1871222"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::AveragePositionTransfer::AveragePositionTransfer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 493 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::AveragePositionTransfer::AveragePositionTransfer(const AveragePositionTransfer & other)
```

AST · строки 493–498

```
494 Инициализирует — : BaseT(other) , mMaxSearchIS(other.mMaxSearchIS) , mMaxSearchSqIS(other.mMaxSearchSqIS) , mWeights() , mDist()
498 Пустое тело функции.
```

<a id="sym-1871223"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::AveragePositionTransfer::initialize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 500 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::AveragePositionTransfer::initialize(const Coord & origin,const size_t idx,const CoordBBox & bounds)
```

AST · строки 500–521

```
503 Вызывает this->BaseT::initialize(origin, idx, bounds)
504 Вызывает mWeights.assign(NUM_VALUES, PosRadPair())
505 Если (CPG)
505   Вызывает mDist.assign(NUM_VALUES, std::numeric_limits<float>::max())
516 Объявляет — auto* const data = this->template buffer<0>();
517 Объявляет — const auto& mask = *(this->template mask<0>());
518 Цикл — for (auto iter = mask.beginOn(); iter; ++iter)
519   Записывает в data[iter.pos()] значение ValueT(0)
```

<a id="sym-1871224"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::AveragePositionTransfer::rasterizePoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 523 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::AveragePositionTransfer::rasterizePoint(const Coord & ijk,const Index id,const CoordBBox & bounds)
```

AST с фрагментами · строки 523–601

```
527 Если (!BaseT::filter(id))
527   Завершает вызов без значения
529 Ветка препроцессора — #if defined(__GNUC__) && !defined(__clang__)
530   Операция — #pragma GCC diagnostic push
531   Операция — #pragma GCC diagnostic ignored "-Wmaybe-uninitialized"
533 Объявляет — const Vec3d PWS = this->sourceTransform().indexToWorld(ijk.asVec3d() + Vec3d(this->mPosition->get(id)));
534 Ветка препроцессора — #if defined(__GNUC__) && !defined(__clang__)
535   Операция — #pragma GCC diagnostic pop
537 Объявляет — const Vec3d P = this->targetTransform().worldToIndex(PWS);
539 Объявляет — CoordBBox intersectBox(Coord::round(P - mMaxSearchIS), Coord::round(P + mMaxSearchIS));
540 Вызывает intersectBox.intersect(bounds)
541 Если (intersectBox.empty())
541   Завершает вызов без значения
543 Объявляет — auto* const data = this->template buffer<0>();
544 Объявляет — auto* const cpg = CPG ? this->template buffer<CPG ? 1 : 0>() : nullptr;
545 Объявляет — const auto& mask = *(this->template mask<0>());
548 Объявляет — const auto& r = this->mRadius.eval(id);
549 Объявляет — const RealT rad = r.get();
550 Объявляет — const RealT invsq = 1.0 / mMaxSearchSqIS;
552 Объявляет — const Coord& a(intersectBox.min());
553 Объявляет — const Coord& b(intersectBox.max());
554 Цикл — for (Coord c = a; c.x() <= b.x(); ++c.x())
555   Объявляет — const RealT x2 = static_cast<RealT>(math::Pow2(c.x() - P[0]));
556   Объявляет — const Index i = ((c.x() & (DIM-1u)) << 2*LOG2DIM);
557   Цикл — for (c.y() = a.y(); c.y() <= b.y(); ++c.y())
558     Объявляет — const RealT x2y2 = static_cast<RealT>(x2 + math::Pow2(c.y() - P[1]));
559     Объявляет — const Index ij = i + ((c.y() & (DIM-1u)) << LOG2DIM);
560     Цикл — for (c.z() = a.z(); c.z() <= b.z(); ++c.z())
561       Объявляет — RealT x2y2z2 = static_cast<RealT>(x2y2 + math::Pow2(c.z() - P[2]));
562       Если (x2y2z2 >= mMaxSearchSqIS)
562         Переходит к следующей итерации — continue;
563       Объявляет — const Index offset = ij + /*k*/(c.z() & (DIM-1u));
564       Если (!mask.isOn(offset))
564         Переходит к следующей итерации — continue;
570       Если (CPG)
575         Объявляет — const float dist = static_cast<float>(math::Sqrt(x2y2z2) - r.get());
576         Объявляет — auto& d = mDist[offset];
577         Если (dist < d)
578           Записывает в d значение dist
579           Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN cpg[offset] = Int64(this->mPLeafMask | Index64(id));
581           Операция — OPENVDB_NO_TYPE_CONVERSION_WARNING_END
585       Обновляет x2y2z2 операцией *= с invsq
588       Записывает в x2y2z2 значение math::Pow3(1.0 - x2y2z2)
589       Вызывает OPENVDB_ASSERT(x2y2z2 >= 0.0)
592       Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN data[offset] += x2y2z2;
594       Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_END auto& wt = mWeights[offset];
596       Вызывает wt.addP(PWS * x2y2z2)
597       Вызывает wt.addR(rad * x2y2z2)
```

<a id="sym-1871225"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::AveragePositionTransfer::endPointLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 603 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::AveragePositionTransfer::endPointLeaf(const PointDataTree::LeafNodeType &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 603–603

```
603 Возвращает true
```

<a id="sym-1871226"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::AveragePositionTransfer::finalize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 605 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::AveragePositionTransfer::finalize(const Coord & origin,const size_t)
```

AST · строки 605–639

```
607 Объявляет — auto& mask = *(this->template mask<0>());
608 Объявляет — auto* const data = this->template buffer<0>();
610 Цикл — for (auto iter = mask.beginOn(); iter; ++iter)
611   Объявляет — const Index idx = iter.pos();
612   Объявляет — auto& w = data[idx];
615   Если (w == 0.0f)
616     Вызывает mask.setOff(idx)
617     Записывает в w значение this->mBackground
619   Иначе
620     Объявляет — const Coord ijk = origin + TreeT::LeafNodeType::offsetToLocalCoord(idx);
621     Объявляет — const Vec3d ws = this->targetTransform().indexToWorld(ijk);
622     Объявляет — const RealT wi = RealT(1.0) / RealT(w);
623     Объявляет — auto& wt = mWeights[idx];
624     Вызывает wt.multP(wi)
625     Вызывает wt.multR(wi * this->mDx)
626     Вызывает wt.addP(-ws)
627     Записывает в w значение static_cast<typename SdfT::ValueType>(wt.length())
629     Если (std::fabs(w) >= this->mBackground)
630       Записывает в w значение std::copysign(this->mBackground, w)
631       Вызывает mask.setOff(idx)
637 Если (CPG)
637   Записывает в *(this->template mask<CPG ? 1 : 0>()) значение mask
638 Возвращает true
```

<a id="sym-1871227"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::AveragePositionTransfer::AveragePositionTransfer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 646 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::AveragePositionTransfer::AveragePositionTransfer(const size_t pidx,const Vec3i width,const RadiusType & rt,const RealT search,const math::Transform & source,const FilterT & filter,util::NullInterrupter * interrupt,SdfT & surface,Int64Tree * cpg=nullptr,const std::unordered_map<const PointDataTree::LeafNodeType *,Index> * ids=nullptr)
```

AST · строки 646–660

```
656 Инициализирует — : BaseT(pidx, width, rt, source, filter, interrupt, surface, cpg, ids) , mMaxSearchIS(search) , mMaxSearchSqIS(search*search) , mWeights() , mDist()
660 Пустое тело функции.
```

<a id="sym-1871228"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SurfaceMaskOp::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 673 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SurfaceMaskOp::join(SurfaceMaskOp & other)
```

AST · строки 673–692

```
675 Если (mMask->leafCount() > other.mMask->leafCount())
676   Вызывает mMask->topologyUnion(*other.mMask)
677   Вызывает other.mMask.reset()
679 Иначе
680   Вызывает other.mMask->topologyUnion(*mMask)
681   Вызывает mMask.reset(other.mMask.release())
684 Если (mMaskOff->leafCount() > other.mMaskOff->leafCount())
685   Вызывает mMaskOff->topologyUnion(*other.mMaskOff)
686   Вызывает other.mMaskOff.reset()
688 Иначе
689   Вызывает other.mMaskOff->topologyUnion(*mMaskOff)
690   Вызывает mMaskOff.reset(other.mMaskOff.release())
```

<a id="sym-1871229"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SurfaceMaskOp::mask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 694 · function

```
std::unique_ptr<MaskTreeT> openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SurfaceMaskOp::mask()
```

Возвращает результат std::move с аргументами mMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 694–694

```
694 Возвращает std::move(mMask)
```

<a id="sym-1871230"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SurfaceMaskOp::maskoff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 695 · function

```
std::unique_ptr<MaskTreeT> openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SurfaceMaskOp::maskoff()
```

Возвращает результат std::move с аргументами mMaskOff. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 695–695

```
695 Возвращает std::move(mMaskOff)
```

<a id="sym-1871231"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SurfaceMaskOp::SurfaceMaskOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 698 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SurfaceMaskOp::SurfaceMaskOp(const math::Transform & points,const math::Transform & surface,const CoordBBox * const maxClipBounds=nullptr,util::NullInterrupter * interrupter=nullptr)
```

AST · строки 698–709

```
704 Инициализирует — : mMask(new MaskTreeT) , mMaskOff(new MaskTreeT) , mPointsTransform(points) , mSurfaceTransform(surface) , mMaxClipBounds(maxClipBounds ? this->toSurfaceBounds(*maxClipBounds) : CoordBBox::inf()) , mInterrupter(interrupter)
709 Пустое тело функции.
```

<a id="sym-1871232"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SurfaceMaskOp::SurfaceMaskOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 711 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SurfaceMaskOp::SurfaceMaskOp(const SurfaceMaskOp & other)
```

AST · строки 711–717

```
712 Инициализирует — : mMask(new MaskTreeT) , mMaskOff(new MaskTreeT) , mPointsTransform(other.mPointsTransform) , mSurfaceTransform(other.mSurfaceTransform) , mMaxClipBounds(other.mMaxClipBounds) , mInterrupter(other.mInterrupter)
717 Пустое тело функции.
```

<a id="sym-1871233"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SurfaceMaskOp::activate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 726 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SurfaceMaskOp::activate(const LeafT & leaf,const int32_t dist)
```

AST · строки 726–734

```
728 Объявляет — CoordBBox bounds = this->toSurfaceBounds(this->getActiveBoundingBox(leaf));
729 Если (bounds.empty())
729   Возвращает false
731 Вызывает bounds.expand(dist)
732 Вызывает this->activate(bounds)
733 Возвращает true
```

<a id="sym-1871234"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SurfaceMaskOp::activate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 737 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SurfaceMaskOp::activate(const LeafT & leaf,const Vec3i dist)
```

AST · строки 737–746

```
739 Объявляет — CoordBBox bounds = this->toSurfaceBounds(this->getActiveBoundingBox(leaf));
740 Если (bounds.empty())
740   Возвращает false
742 Обновляет bounds.min() операцией -= с Coord(dist)
743 Обновляет bounds.max() операцией += с Coord(dist)
744 Вызывает this->activate(bounds)
745 Возвращает true
```

<a id="sym-1871235"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SurfaceMaskOp::deactivate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 749 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SurfaceMaskOp::deactivate(const LeafT & leaf,const int32_t dist)
```

AST · строки 749–758

```
751 Вызывает OPENVDB_ASSERT((dist % MaskTreeT::LeafNodeType::DIM) == 0)
754 Объявляет — CoordBBox bounds = this->toSurfaceBounds(leaf.getNodeBoundingBox());
756 Вызывает bounds.expand(dist)
757 Вызывает this->deactivate(bounds)
```

<a id="sym-1871236"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SurfaceMaskOp::activate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 760 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SurfaceMaskOp::activate(CoordBBox & bounds)
```

AST · строки 760–764

```
762 Вызывает bounds.intersect(mMaxClipBounds)
763 Вызывает mMask->sparseFill(bounds, true, true)
```

<a id="sym-1871237"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SurfaceMaskOp::deactivate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 766 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SurfaceMaskOp::deactivate(const CoordBBox & bounds)
```

Передаёт управление mMaskOff->sparseFill с аргументами bounds, true, true. Сам вызов записан как отдельная инструкция.

AST · строки 766–769

```
768 Вызывает mMaskOff->sparseFill(bounds, true, true)
```

<a id="sym-1871238"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SurfaceMaskOp::interrupted

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 771 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SurfaceMaskOp::interrupted()
```

AST · строки 771–778

```
773 Если (util::wasInterrupted(mInterrupter))
774   Вызывает thread::cancelGroupExecution()
775   Возвращает true
777 Возвращает false
```

<a id="sym-1871239"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SurfaceMaskOp::getActiveBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 783 · function

```
CoordBBox openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SurfaceMaskOp::getActiveBoundingBox(const LeafT & leaf) const
```

AST · строки 783–799

```
785 Объявляет — CoordBBox bounds;
786 Объявляет — const auto& mask = leaf.getValueMask();
787 Если (mask.isOn())
789   Записывает в bounds значение leaf.getNodeBoundingBox()
791 Иначе
792   Цикл — for (auto iter = mask.beginOn(); iter; ++iter)
793     Вызывает bounds.expand(leaf.offsetToLocalCoord(iter.pos()))
795   Если (bounds.empty())
795     Возвращает bounds
796   Вызывает bounds.translate(leaf.origin())
798 Возвращает bounds
```

<a id="sym-1871240"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SurfaceMaskOp::toSurfaceBounds

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 805 · function

```
CoordBBox openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::SurfaceMaskOp::toSurfaceBounds(const CoordBBox & bounds) const
```

AST · строки 805–817

```
807 Если (bounds.empty())
807   Возвращает bounds
812 Объявляет — const BBoxd wsbounds( bounds.min().asVec3d() - 0.5, bounds.max().asVec3d() + 0.5);
815 Возвращает mSurfaceTransform.worldToIndexCellCentered( mPointsTransform.indexToWorld(wsbounds))
```

<a id="sym-1871241"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedSurfaceMaskOp::FixedSurfaceMaskOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 837 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedSurfaceMaskOp::FixedSurfaceMaskOp(const math::Transform & points,const math::Transform & surface,const double minBandRadius,const double maxBandRadius,const CoordBBox * const maxClipBounds,util::NullInterrupter * interrupter=nullptr)
```

AST · строки 837–866

```
843 Инициализирует — : BaseT(points, surface, maxClipBounds, interrupter) , mMin(), mMax()
850 Объявляет — const Real halfside = ((2.0 * minBandRadius) / std::sqrt(3.0)) / 2.0;
851 Вызывает OPENVDB_ASSERT(halfside >= 0.0)
853 Объявляет — const int32_t min = static_cast<int32_t>(std::max(0.0, halfside));
861 Объявляет — const int32_t nodes = min / MaskTreeT::LeafNodeType::DIM;
862 Вызывает OPENVDB_ASSERT(nodes >= 0)
864 Записывает в mMin значение (nodes-1) * MaskTreeT::LeafNodeType::DIM
865 Записывает в mMax значение static_cast<int32_t>(math::Round(maxBandRadius))
```

<a id="sym-1871242"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedSurfaceMaskOp::FixedSurfaceMaskOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 868 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedSurfaceMaskOp::FixedSurfaceMaskOp(const FixedSurfaceMaskOp & other,tbb::split)
```

AST · строки 868–869

```
869 Инициализирует — : BaseT(other), mMin(other.mMin), mMax(other.mMax)
869 Пустое тело функции.
```

<a id="sym-1871243"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedSurfaceMaskOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 871 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::FixedSurfaceMaskOp::operator ()(const typename LeafManagerT::LeafRange & range)
```

AST · строки 871–881

```
873 Если (this->interrupted())
873   Завершает вызов без значения
874 Цикл — for (auto leaf = range.begin(); leaf; ++leaf)
875   Вызывает this->activate(*leaf, mMax)
877 Если (mMin < 0)
877   Завершает вызов без значения
878 Цикл — for (auto leaf = range.begin(); leaf; ++leaf)
879   Вызывает this->deactivate(*leaf, mMin)
```

<a id="sym-1871244"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VariableSurfaceMaskOp::VariableSurfaceMaskOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 896 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VariableSurfaceMaskOp::VariableSurfaceMaskOp(const math::Transform & pointsTransform,const math::Transform & surfaceTransform,const RadiusTreeT * const min,const RadiusTreeT & max,const Real minScale,const Real maxScale,const Real halfband,const CoordBBox * const maxClipBounds,util::NullInterrupter * interrupter=nullptr)
```

AST · строки 896–907

```
905 Инициализирует — : BaseT(pointsTransform, surfaceTransform, maxClipBounds, interrupter) , mMin(min), mMax(max), mMinScale(minScale), mMaxScale(maxScale) , mHalfband(halfband)
907 Пустое тело функции.
```

<a id="sym-1871245"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VariableSurfaceMaskOp::VariableSurfaceMaskOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 909 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VariableSurfaceMaskOp::VariableSurfaceMaskOp(const VariableSurfaceMaskOp &)
```

Явное объявление · строки 909–909

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1871246"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VariableSurfaceMaskOp::VariableSurfaceMaskOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 910 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VariableSurfaceMaskOp::VariableSurfaceMaskOp(const VariableSurfaceMaskOp & other,tbb::split)
```

AST · строки 910–911

```
911 Инициализирует — : VariableSurfaceMaskOp(other)
911 Пустое тело функции.
```

<a id="sym-1871247"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VariableSurfaceMaskOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 913 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VariableSurfaceMaskOp::operator ()(const typename LeafManagerT::LeafRange & range)
```

AST · строки 913–929

```
915 Если (this->interrupted())
915   Завершает вызов без значения
916 Объявляет — const tree::ValueAccessor<const RadiusTreeT> maxacc(mMax);
917 Цикл — for (auto leafIter = range.begin(); leafIter; ++leafIter)
918   Объявляет — const int32_t max = this->maxDist(maxacc.getValue(leafIter->origin()));
919   Вызывает this->activate(*leafIter, max)
922 Если (!mMin)
922   Завершает вызов без значения
923 Объявляет — const tree::ValueAccessor<const RadiusTreeT> minacc(*mMin);
924 Цикл — for (auto leafIter = range.begin(); leafIter; ++leafIter)
925   Объявляет — const int32_t min = this->minDist(minacc.getValue(leafIter->origin()));
926   Если (min < 0)
926     Переходит к следующей итерации — continue;
927   Вызывает this->deactivate(*leafIter, min)
```

<a id="sym-1871248"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VariableSurfaceMaskOp::maxDist

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 932 · function

```
int32_t openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VariableSurfaceMaskOp::maxDist(const typename RadiusTreeT::ValueType & maxRadiusWs) const
```

AST · строки 932–937

```
935 Объявляет — const Real maxBandRadius = (Real(maxRadiusWs) * mMaxScale) + mHalfband;
936 Возвращает static_cast<int32_t>(math::Round(maxBandRadius))
```

<a id="sym-1871249"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VariableSurfaceMaskOp::minDist

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 939 · function

```
int32_t openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::VariableSurfaceMaskOp::minDist(const typename RadiusTreeT::ValueType & minRadiusWs) const
```

AST · строки 939–961

```
942 Объявляет — Real minBandRadius = math::Max(0.0, (Real(minRadiusWs) * mMinScale) - mHalfband);
947 Объявляет — const Real halfside = ((2.0 * minBandRadius) / std::sqrt(3.0)) / 2.0;
948 Вызывает OPENVDB_ASSERT(halfside >= 0.0)
950 Объявляет — const int32_t min = static_cast<int32_t>(std::max(0.0, halfside));
957 Объявляет — const int32_t nodes = min / MaskTreeT::LeafNodeType::DIM;
958 Вызывает OPENVDB_ASSERT(nodes >= 0)
960 Возвращает (nodes-1) * MaskTreeT::LeafNodeType::DIM
```

<a id="sym-1871250"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::initSdfFromMasks

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 971 · function

```
SdfT::Ptr openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::initSdfFromMasks(math::Transform::Ptr & transform,const typename SdfT::ValueType bg,std::unique_ptr<MaskTreeT> on,std::unique_ptr<MaskTreeT> off)
```

AST · строки 971–1003

```
976 Объявляет — typename SdfT::Ptr surface = SdfT::create(bg);
977 Вызывает surface->setTransform(transform)
978 Вызывает surface->setGridClass(GRID_LEVEL_SET)
980 Если (!off->empty())
981   Вызывает on->topologyDifference(*off)
983   Вызывает tools::pruneInactive(*on)
984   Вызывает surface->tree().topologyUnion(*on)
986   Объявляет — tree::ValueAccessor<const MaskTreeT> acc(*off);
987   Объявляет — auto setOffOp = [acc](auto& iter) { if (acc.isValueOn(iter.getCoord())) { iter.modifyValue([](auto& v) { v = -v; }); } };
992   Вызывает tools::foreach(surface->beginValueOff(), setOffOp, /*thread=*/true, /*shared=*/false)
995 Иначе
996   Вызывает surface->tree().topologyUnion(*on)
999 Вызывает on.reset()
1000 Вызывает off.reset()
1001 Вызывает surface->tree().voxelizeActiveTiles()
1002 Возвращает surface
```

<a id="sym-1871251"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::initSdfFromMasks::__anonf8e5ff070102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 987 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::initSdfFromMasks::__anonf8e5ff070102(auto& iter)
```

Лямбда AST · строки 987–991

```
987 Захват лямбды — [acc]
988 Если (acc.isValueOn(iter.getCoord()))
989   Вызывает iter.modifyValue([](auto& v) { v = -v; })
```

<a id="sym-1871252"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::initSdfFromMasks::__anonf8e5ff070102::__anonf8e5ff070202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 989 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::initSdfFromMasks::__anonf8e5ff070102::__anonf8e5ff070202(auto& v)
```

Лямбда AST · строки 989–989

```
989 Захват лямбды — []
989 Записывает в v значение -v
```

<a id="sym-1871253"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::initFixedSdf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 1007 · function

```
SdfT::Ptr openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::initFixedSdf(const PointDataGridT & points,math::Transform::Ptr transform,const typename SdfT::ValueType bg,const double minBandRadius,const double maxBandRadius,util::NullInterrupter * interrupter)
```

AST · строки 1007–1030

```
1014 Операция — using LeafManagerT = tree::LeafManager<const typename PointDataGridT::TreeType>;
1015 Операция — using MaskTreeT = typename SdfT::TreeType::template ValueConverter<ValueMask>::Type;
1017 Если (interrupter)
1017   Вызывает interrupter->start("Generating uniform surface topology")
1019 Объявляет — FixedSurfaceMaskOp<MaskTreeT> op(points.transform(), *transform, minBandRadius, maxBandRadius, /*clipbounds=*/nullptr, interrupter);
1022 Объявляет — LeafManagerT manager(points.tree());
1023 Вызывает tbb::parallel_reduce(manager.leafRange(), op)
1025 Объявляет — typename SdfT::Ptr surface = initSdfFromMasks<SdfT, MaskTreeT>(transform, bg, op.mask(), op.maskoff());
1028 Если (interrupter)
1028   Вызывает interrupter->end()
1029 Возвращает surface
```

<a id="sym-1871254"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::initVariableSdf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 1036 · function

```
SdfT::Ptr openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::initVariableSdf(const PointDataGridT & points,math::Transform::Ptr transform,const typename SdfT::ValueType bg,const RadiusTreeT & min,const RadiusTreeT & max,const Real scale,const Real halfband,util::NullInterrupter * interrupter)
```

AST · строки 1036–1062

```
1045 Операция — using LeafManagerT = tree::LeafManager<const typename PointDataGridT::TreeType>;
1046 Операция — using MaskTreeT = typename SdfT::TreeType::template ValueConverter<ValueMask>::Type;
1048 Если (interrupter)
1048   Вызывает interrupter->start("Generating variable surface topology")
1050 Объявляет — VariableSurfaceMaskOp<RadiusTreeT, MaskTreeT> op(points.transform(), *transform, &min, max, scale, scale, halfband, /*clipbounds=*/nullptr, interrupter);
1054 Объявляет — LeafManagerT manager(points.tree());
1055 Вызывает tbb::parallel_reduce(manager.leafRange(), op)
1057 Объявляет — typename SdfT::Ptr surface = initSdfFromMasks<SdfT, MaskTreeT>(transform, bg, op.mask(), op.maskoff());
1060 Если (interrupter)
1060   Вызывает interrupter->end()
1061 Возвращает surface
```

<a id="sym-1871255"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::initFixedSmoothSdf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 1066 · function

```
SdfT::Ptr openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::initFixedSmoothSdf(const PointDataGridT & points,math::Transform::Ptr transform,const typename SdfT::ValueType bg,const Real maxBandRadius,const CoordBBox & bounds,util::NullInterrupter * interrupter)
```

AST · строки 1066–1091

```
1073 Операция — using LeafManagerT = tree::LeafManager<const typename PointDataGridT::TreeType>;
1074 Операция — using MaskTreeT = typename SdfT::TreeType::template ValueConverter<ValueMask>::Type;
1076 Если (interrupter)
1076   Вызывает interrupter->start("Generating uniform surface topology")
1080 Объявляет — FixedSurfaceMaskOp<MaskTreeT> op(points.transform(), *transform, /*minBandRadius=*/0.0, maxBandRadius, &bounds, interrupter);
1083 Объявляет — LeafManagerT manager(points.tree());
1084 Вызывает tbb::parallel_reduce(manager.leafRange(), op)
1086 Объявляет — typename SdfT::Ptr surface = initSdfFromMasks<SdfT, MaskTreeT>(transform, bg, op.mask(), op.maskoff());
1089 Если (interrupter)
1089   Вызывает interrupter->end()
1090 Возвращает surface
```

<a id="sym-1871256"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::initVariableSmoothSdf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 1097 · function

```
SdfT::Ptr openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::initVariableSmoothSdf(const PointDataGridT & points,math::Transform::Ptr transform,const typename SdfT::ValueType bg,const RadiusTreeT & maxTree,const Real scale,const Real halfband,const CoordBBox & bounds,util::NullInterrupter * interrupter)
```

AST · строки 1097–1125

```
1106 Операция — using LeafManagerT = tree::LeafManager<const typename PointDataGridT::TreeType>;
1107 Операция — using MaskTreeT = typename SdfT::TreeType::template ValueConverter<ValueMask>::Type;
1109 Если (interrupter)
1109   Вызывает interrupter->start("Generating variable surface topology")
1113 Объявляет — VariableSurfaceMaskOp<RadiusTreeT, MaskTreeT> op(points.transform(), *transform, nullptr, maxTree, /*minscale=*/1.0, scale, halfband, &bounds, interrupter);
1117 Объявляет — LeafManagerT manager(points.tree());
1118 Вызывает tbb::parallel_reduce(manager.leafRange(), op)
1120 Объявляет — typename SdfT::Ptr surface = initSdfFromMasks<SdfT, MaskTreeT>(transform, bg, op.mask(), op.maskoff());
1123 Если (interrupter)
1123   Вызывает interrupter->end()
1124 Возвращает surface
```

<a id="sym-1871257"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::transferAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 1130 · function

```
GridPtrVec openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::transferAttributes(const tree::LeafManager<const PointDataTreeT> & manager,const std::vector<std::string> & attributes,const Int64Tree & cpg,const math::Transform::Ptr transform)
```

AST · строки 1130–1214

```
1135 Вызывает OPENVDB_ASSERT(manager.leafCount() != 0)
1139 Вызывает OPENVDB_ASSERT(manager.leafCount() < size_t(std::numeric_limits<Index>::max()))
1143 Объявляет — const tree::LeafManager<const Int64Tree> cpmanager(cpg);
1145 Объявляет — auto transfer = [&](auto& tree, const size_t attrIdx) { using TreeType = typename std::decay<decltype(tree)>::type; using HandleT = AttributeHandle<typename TreeType::ValueType>; // init topology tree.topologyUnion(cpg); tree::LeafManager<TreeType> lm(tree); // init values lm.foreach([&manager, &cpmanager, attrIdx] (auto& leaf, const size_t idx) { auto voxel = leaf.beginValueOn(); if (!voxel) return; auto* data = leaf.buffer().data(); const Int64* ids = cpmanager.leaf(idx).buffer().data(); Index prev = Index(ids[voxel.pos()] >> 32); typename HandleT::UniquePtr handle = std::make_unique<HandleT>(manager.leaf(prev).constAttributeArray(attrIdx)); for (; voxel; ++voxel) { const Int64 hash = ids[voxel.pos()]; const Index lfid = Index(hash >> 32); // upper 32 bits to leaf id const Index ptid = static_cast<Index>(hash); // lower if (lfid != prev) { handle = std::make_unique<HandleT>(manager.leaf(lfid).constAttributeArray(attrIdx)); prev = lfid; } data[voxel.pos()] = handle->get(ptid); } }); };
1178 Объявляет — GridPtrVec grids;
1179 Вызывает grids.reserve(attributes.size())
1180 Объявляет — const auto& attrSet = manager.leaf(0).attributeSet();
1181 Объявляет — tbb::task_group tasks;
1183 Перебор — for (const auto& name : attributes)
1184   Объявляет — const size_t attrIdx = attrSet.find(name);
1185   Если (attrIdx == points::AttributeSet::INVALID_POS)
1185     Переходит к следующей итерации — continue;
1186   Если (attrSet.get(attrIdx)->stride() != 1)
1187     Вызывает OPENVDB_THROW(RuntimeError, "Transfer of attribute " + name + " not supported since it is strided")
1191   Объявляет — const std::string& type = attrSet.descriptor().valueType(attrIdx);
1192   Объявляет — GridBase::Ptr grid = nullptr;
1193   Вызывает AttributeTypes::foreach([&](const auto& v) { using ValueType = typename std::remove_const<typename std::decay<decltype(v)>::type>::type; using TreeT = typename PointDataTreeT::template ValueConverter<ValueType>::Type; if (!grid && typeNameAsString<ValueType>() == type) { auto typed = Grid<TreeT>::create(); grid = typed; typed->setName(name); typed->setTransform(transform); tasks.run([typed, attrIdx, transfer] { transfer(typed->tree(), attrIdx); }); grids.emplace_back(grid); } })
1206   Если (!grid)
1207     Вызывает OPENVDB_THROW(RuntimeError, "No support for attribute type " + type + " built during closest point surface transfer")
1212 Вызывает tasks.wait()
1213 Возвращает grids
```

<a id="sym-1871258"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::transferAttributes::__anonf8e5ff070302

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 1145 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::transferAttributes::__anonf8e5ff070302(auto& tree, const size_t attrIdx)
```

Лямбда AST · строки 1145–1176

```
1145 Захват лямбды — [&]
1146 Операция — using TreeType = typename std::decay<decltype(tree)>::type;
1147 Операция — using HandleT = AttributeHandle<typename TreeType::ValueType>;
1150 Вызывает tree.topologyUnion(cpg)
1151 Объявляет — tree::LeafManager<TreeType> lm(tree);
1154 Вызывает lm.foreach([&manager, &cpmanager, attrIdx] (auto& leaf, const size_t idx) { auto voxel = leaf.beginValueOn(); if (!voxel) return; auto* data = leaf.buffer().data(); const Int64* ids = cpmanager.leaf(idx).buffer().data(); Index prev = Index(ids[voxel.pos()] >> 32); typename HandleT::UniquePtr handle = std::make_unique<HandleT>(manager.leaf(prev).constAttributeArray(attrIdx)); for (; voxel; ++voxel) { const Int64 hash = ids[voxel.pos()]; const Index lfid = Index(hash >> 32); // upper 32 bits to leaf id const Index ptid = static_cast<Index>(hash); // lower if (lfid != prev) { handle = std::make_unique<HandleT>(manager.leaf(lfid).constAttributeArray(attrIdx)); prev = lfid; } data[voxel.pos()] = handle->get(ptid); } })
```

<a id="sym-1871259"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::transferAttributes::__anonf8e5ff070302::__anonf8e5ff070402

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 1155 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::transferAttributes::__anonf8e5ff070302::__anonf8e5ff070402(auto& leaf, const size_t idx)
```

Лямбда AST · строки 1155–1175

```
1154 Захват лямбды — [&manager, &cpmanager, attrIdx]
1156 Объявляет — auto voxel = leaf.beginValueOn();
1157 Если (!voxel)
1157   Завершает вызов без значения
1159 Объявляет — auto* data = leaf.buffer().data();
1160 Объявляет — const Int64* ids = cpmanager.leaf(idx).buffer().data();
1161 Объявляет — Index prev = Index(ids[voxel.pos()] >> 32);
1162 Объявляет — typename HandleT::UniquePtr handle = std::make_unique<HandleT>(manager.leaf(prev).constAttributeArray(attrIdx));
1165 Цикл — for (; voxel; ++voxel)
1166   Объявляет — const Int64 hash = ids[voxel.pos()];
1167   Объявляет — const Index lfid = Index(hash >> 32);
1168   Объявляет — const Index ptid = static_cast<Index>(hash);
1169   Если (lfid != prev)
1170     Записывает в handle значение std::make_unique<HandleT>(manager.leaf(lfid).constAttributeArray(attrIdx))
1171     Записывает в prev значение lfid
1173   Записывает в data[voxel.pos()] значение handle->get(ptid)
```

<a id="sym-1871260"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::transferAttributes::__anonf8e5ff070502

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 1193 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::transferAttributes::__anonf8e5ff070502(const auto& v)
```

Лямбда AST · строки 1193–1204

```
1193 Захват лямбды — [&]
1194 Операция — using ValueType = typename std::remove_const<typename std::decay<decltype(v)>::type>::type;
1195 Операция — using TreeT = typename PointDataTreeT::template ValueConverter<ValueType>::Type;
1196 Если (!grid && typeNameAsString<ValueType>() == type)
1197   Объявляет — auto typed = Grid<TreeT>::create();
1198   Записывает в grid значение typed
1199   Вызывает typed->setName(name)
1200   Вызывает typed->setTransform(transform)
1201   Вызывает tasks.run([typed, attrIdx, transfer] { transfer(typed->tree(), attrIdx); })
1202   Вызывает grids.emplace_back(grid)
```

<a id="sym-1871261"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::transferAttributes::__anonf8e5ff070502::__anonf8e5ff070602

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 1201 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::transferAttributes::__anonf8e5ff070502::__anonf8e5ff070602
```

Лямбда AST · строки 1201–1201

```
1201 Захват лямбды — [typed, attrIdx, transfer]
1201 Вызывает transfer(typed->tree(), attrIdx)
```

<a id="sym-1871262"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::doRasterizeSurface

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 1223 · function

```
GridPtrVec openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::doRasterizeSurface(const PointDataGridT & points,const std::vector<std::string> & attributes,SdfT & surface,Args &&...args)
```

AST · строки 1223–1285

```
1228 Операция — using RadRefT = typename std::tuple_element<1, std::tuple<Args...>>::type;
1229 Операция — using RadT = typename std::remove_reference<RadRefT>::type;
1231 Объявляет — GridPtrVec grids;
1232 Объявляет — const auto leaf = points.constTree().cbeginLeaf();
1233 Если (!leaf)
1233   Возвращает grids
1235 Объявляет — const size_t pidx = leaf->attributeSet().find("P");
1236 Если (pidx == AttributeSet::INVALID_POS)
1237   Вызывает OPENVDB_THROW(RuntimeError, "Failed to find position attribute")
1242 Объявляет — const NamePair& ptype = leaf->attributeSet().descriptor().type(pidx);
1244 Если (attributes.empty())
1245   Если (ptype.second == NullCodec::name())
1246     Операция — using TransferT = TransferInterfaceT<SdfT, NullCodec, RadT, FilterT, false>;
1247     Объявляет — TransferT transfer(pidx, args...);
1248     Вызывает rasterize<PointDataGridT, TransferT>(points, transfer)
1250   Иначе
1251     Операция — using TransferT = TransferInterfaceT<SdfT, UnknownCodec, RadT, FilterT, false>;
1252     Объявляет — TransferT transfer(pidx, args...);
1253     Вызывает rasterize<PointDataGridT, TransferT>(points, transfer)
1256 Иначе
1257   Объявляет — Int64Tree cpg;
1258   Вызывает cpg.topologyUnion(surface.tree())
1259   Объявляет — tree::LeafManager<const PointDataTree> manager(points.tree());
1262   Объявляет — std::unordered_map<const PointDataTree::LeafNodeType*, Index> ids;
1263   Вызывает manager.foreach([&](auto& leafnode, size_t idx) { ids[&leafnode] = Index(idx); }, false)
1265   Если (ptype.second == NullCodec::name())
1266     Операция — using TransferT = TransferInterfaceT<SdfT, NullCodec, RadT, FilterT, true>;
1267     Объявляет — TransferT transfer(pidx, args..., &cpg, &ids);
1268     Вызывает rasterize<PointDataGridT, TransferT>(points, transfer)
1270   Иначе
1271     Операция — using TransferT = TransferInterfaceT<SdfT, UnknownCodec, RadT, FilterT, true>;
1272     Объявляет — TransferT transfer(pidx, args..., &cpg, &ids);
1273     Вызывает rasterize<PointDataGridT, TransferT>(points, transfer)
1276   Вызывает ids.clear()
1277   Вызывает tools::pruneInactive(cpg)
1279   Записывает в grids значение transferAttributes <typename PointDataGrid::TreeType, AttributeTypes> (manager, attributes, cpg, surface.transformPtr())
1284 Возвращает grids
```

<a id="sym-1871263"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::doRasterizeSurface::__anonf8e5ff070702

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 1263 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::doRasterizeSurface::__anonf8e5ff070702(auto& leafnode, size_t idx)
```

Лямбда AST · строки 1263–1263

```
1263 Захват лямбды — [&]
1263 Записывает в ids[&leafnode] значение Index(idx)
```

<a id="sym-1871264"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::rasterizeSpheres

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 1291 · function

```
GridPtrVec openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::rasterizeSpheres(const PointDataGridT & points,const SettingsT & settings,const typename SettingsT::FilterType & filter)
```

AST · строки 1291–1374

```
1295 Операция — static_assert(IsSpecializationOf<PointDataGridT, Grid>::value);
1296 Операция — static_assert(IsSpecializationOf<SettingsT, SphereSettings>::value);
1298 Операция — using AttributeTypes = typename SettingsT::AttributeTypes;
1299 Операция — using FilterT = typename SettingsT::FilterType;
1301 Объявляет — const std::vector<std::string>& attributes = settings.attributes;
1302 Объявляет — const Real halfband = settings.halfband;
1303 Объявляет — auto* interrupter = settings.interrupter;
1305 Объявляет — math::Transform::Ptr transform = settings.transform;
1306 Если (!transform)
1306   Записывает в transform значение points.transform().copy()
1307 Объявляет — const Real vs = transform->voxelSize()[0];
1308 Объявляет — const typename SdfT::ValueType background = static_cast<typename SdfT::ValueType>(vs * halfband);
1311 Объявляет — typename SdfT::Ptr surface;
1312 Объявляет — GridPtrVec grids;
1314 Если (settings.radius.empty())
1316   Объявляет — const Real radiusIndexSpace = settings.radiusScale / vs;
1317   Объявляет — const FixedBandRadius<Real> rad(radiusIndexSpace, float(halfband));
1318   Объявляет — const Real minBandRadius = rad.min();
1319   Объявляет — const Real maxBandRadius = rad.max();
1320   Объявляет — const size_t width = static_cast<size_t>(math::RoundUp(maxBandRadius));
1322   Записывает в surface значение initFixedSdf<SdfT> (points, transform, background, minBandRadius, maxBandRadius, interrupter)
1325   Если (interrupter)
1325     Вызывает interrupter->start("Rasterizing particles to level set using constant Spheres")
1327   Записывает в grids значение doRasterizeSurface<SdfT, SphericalTransfer, AttributeTypes, FilterT> (points, attributes, *surface, width, rad, points.transform(), filter, interrupter, *surface)
1331 Иначе
1332   Операция — using RadiusT = typename SettingsT::RadiusAttributeType;
1333   Операция — using PointDataTreeT = typename PointDataGridT::TreeType;
1334   Операция — using RadTreeT = typename PointDataTreeT::template ValueConverter<RadiusT>::Type;
1336   Объявляет — RadiusT min(0), max(0);
1337   Объявляет — typename RadTreeT::Ptr mintree(new RadTreeT), maxtree(new RadTreeT);
1338   Вызывает points::evalMinMax<RadiusT, UnknownCodec> (points.tree(), settings.radius, min, max, filter, mintree.get(), maxtree.get())
1342   Объявляет — const RadiusT indexSpaceScale = RadiusT(settings.radiusScale / vs);
1343   Записывает в surface значение initVariableSdf<SdfT> (points, transform, background, *mintree, *maxtree, indexSpaceScale, halfband, interrupter)
1346   Вызывает mintree.reset()
1347   Вызывает maxtree.reset()
1349   Объявляет — const auto leaf = points.constTree().cbeginLeaf();
1350   Если (!leaf)
1350     Возвращает GridPtrVec(1, surface)
1353   Объявляет — const size_t width = static_cast<size_t> (math::RoundUp((Real(max) * indexSpaceScale) + Real(halfband)));
1356   Объявляет — const size_t ridx = leaf->attributeSet().find(settings.radius);
1357   Если (ridx == AttributeSet::INVALID_POS)
1358     Вызывает OPENVDB_THROW(RuntimeError, "Failed to find radius attribute \"" + settings.radius + "\"")
1360   Объявляет — VaryingBandRadius<RadiusT> rad(ridx, RadiusT(halfband), indexSpaceScale);
1362   Если (interrupter)
1362     Вызывает interrupter->start("Rasterizing particles to level set using variable Spheres")
1364   Записывает в grids значение doRasterizeSurface<SdfT, SphericalTransfer, AttributeTypes, FilterT> (points, attributes, *surface, width, rad, points.transform(), filter, interrupter, *surface)
1369 Если (interrupter)
1369   Вызывает interrupter->end()
1371 Вызывает tools::pruneLevelSet(surface->tree())
1372 Вызывает grids.insert(grids.begin(), surface)
1373 Возвращает grids
```

<a id="sym-1871265"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::rasterizeSmoothSpheres

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 1381 · function

```
GridPtrVec openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::rasterizeSmoothSpheres(const PointDataGridT & points,const SettingsT & settings,const typename SettingsT::FilterType & filter)
```

AST · строки 1381–1508

```
1385 Операция — static_assert(IsSpecializationOf<PointDataGridT, Grid>::value);
1386 Операция — static_assert(IsSpecializationOf<SettingsT, SmoothSphereSettings>::value);
1388 Операция — using AttributeTypes = typename SettingsT::AttributeTypes;
1389 Операция — using FilterT = typename SettingsT::FilterType;
1391 Объявляет — const std::vector<std::string>& attributes = settings.attributes;
1392 Объявляет — const Real halfband = settings.halfband;
1393 Объявляет — auto* interrupter = settings.interrupter;
1395 Объявляет — math::Transform::Ptr transform = settings.transform;
1396 Если (!transform)
1396   Записывает в transform значение points.transform().copy()
1397 Объявляет — const Real vs = transform->voxelSize()[0];
1398 Объявляет — const typename SdfT::ValueType background = static_cast<typename SdfT::ValueType>(vs * halfband);
1401 Объявляет — const Real indexSpaceSearch = settings.searchRadius / vs;
1403 Объявляет — const size_t width = static_cast<size_t>(math::RoundUp(indexSpaceSearch));
1411 Объявляет — const Real maxActivationRadius = std::max(settings.searchRadius, settings.radiusScale) / vs;
1412 Объявляет — const auto leaf = points.constTree().cbeginLeaf();
1418 Объявляет — CoordBBox bounds;
1419 Вызывает points.tree().evalLeafBoundingBox(bounds)
1421 Объявляет — typename SdfT::Ptr surface;
1422 Объявляет — GridPtrVec grids;
1424 Если (settings.radius.empty())
1428   Объявляет — const FixedBandRadius<Real> bands(maxActivationRadius, float(halfband));
1429   Объявляет — const Real max = bands.max();
1432   Вызывает bounds.expand(static_cast<Coord::ValueType>(halfband + math::Round(settings.radiusScale / vs)))
1434   Записывает в surface значение initFixedSmoothSdf<SdfT> (points, transform, background, max, bounds, interrupter)
1437   Если (!leaf)
1437     Возвращает GridPtrVec(1, surface)
1439   Объявляет — const FixedRadius<Real> rad(settings.radiusScale / vs);
1440   Если (interrupter)
1440     Вызывает interrupter->start("Rasterizing particles to level set using constant Zhu-Bridson")
1442   Записывает в grids значение doRasterizeSurface<SdfT, AveragePositionTransfer, AttributeTypes, FilterT> (points, attributes, *surface, width, rad, indexSpaceSearch, points.transform(), filter, interrupter, *surface)
1446 Иначе
1447   Операция — using RadiusT = typename SettingsT::RadiusAttributeType;
1448   Операция — using PointDataTreeT = typename PointDataGridT::TreeType;
1449   Операция — using RadTreeT = typename PointDataTreeT::template ValueConverter<RadiusT>::Type;
1454   Объявляет — RadiusT min(0), max(0);
1455   Объявляет — typename RadTreeT::Ptr maxtree(new RadTreeT);
1456   Вызывает points::evalMinMax<RadiusT, UnknownCodec> (points.tree(), settings.radius, min, max, filter, nullptr, maxtree.get())
1459   Если ((settings.searchRadius > settings.radiusScale) && (min < settings.searchRadius))
1465     Вызывает tools::foreach(maxtree->beginValueOn(), [&](auto& iter) { iter.modifyValue([&](auto& r) { if (r < settings.searchRadius) { // initVariableSmoothSdf scales radii by (settings.radiusScale/vs). // We don't want to scale the search radii by the radius scale, so // cancel it out here. r = static_cast<RadiusT>(settings.searchRadius / settings.radiusScale); } }); }, /*thread=*/true, /*shared=*/true)
1478   Объявляет — const RadiusT indexSpaceScale = RadiusT(settings.radiusScale / vs);
1480   Вызывает bounds.expand(static_cast<Coord::ValueType>(halfband + math::Round(max * indexSpaceScale)))
1483   Записывает в surface значение initVariableSmoothSdf<SdfT> (points, transform, background, *maxtree, indexSpaceScale, halfband, bounds, interrupter)
1486   Вызывает maxtree.reset()
1488   Если (!leaf)
1488     Возвращает GridPtrVec(1, surface)
1490   Объявляет — const size_t ridx = leaf->attributeSet().find(settings.radius);
1491   Если (ridx == AttributeSet::INVALID_POS)
1492     Вызывает OPENVDB_THROW(RuntimeError, "Failed to find radius attribute")
1495   Объявляет — VaryingRadius<RadiusT> rad(ridx, indexSpaceScale);
1496   Если (interrupter)
1496     Вызывает interrupter->start("Rasterizing particles to level set using variable Zhu-Bridson")
1498   Записывает в grids значение doRasterizeSurface<SdfT, AveragePositionTransfer, AttributeTypes, FilterT> (points, attributes, *surface, width, rad, indexSpaceSearch, points.transform(), filter, interrupter, *surface)
1503 Если (interrupter)
1503   Вызывает interrupter->end()
1505 Вызывает tools::pruneInactive(surface->tree())
1506 Вызывает grids.insert(grids.begin(), surface)
1507 Возвращает grids
```

<a id="sym-1871266"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::rasterizeSmoothSpheres::__anonf8e5ff070802

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 1466 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::rasterizeSmoothSpheres::__anonf8e5ff070802(auto& iter)
```

Лямбда AST · строки 1466–1475

```
1466 Захват лямбды — [&]
1467 Вызывает iter.modifyValue([&](auto& r) { if (r < settings.searchRadius) { // initVariableSmoothSdf scales radii by (settings.radiusScale/vs). // We don't want to scale the search radii by the radius scale, so // cancel it out here. r = static_cast<RadiusT>(settings.searchRadius / settings.radiusScale); } })
```

<a id="sym-1871267"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::rasterizeSmoothSpheres::__anonf8e5ff070802::__anonf8e5ff070902

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 1467 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::rasterizeSmoothSpheres::__anonf8e5ff070802::__anonf8e5ff070902(auto& r)
```

Лямбда AST · строки 1467–1474

```
1467 Захват лямбды — [&]
1468 Если (r < settings.searchRadius)
1472   Записывает в r значение static_cast<RadiusT>(settings.searchRadius / settings.radiusScale)
```

<a id="sym-1871268"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::rasterizeEllipsoids

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 1512 · prototype

```
GridPtrVec openvdb::OPENVDB_VERSION_NAME::points::rasterize_sdf_internal::rasterizeEllipsoids(const PointDataGridT &,const SettingsT &,const typename SettingsT::FilterType &)
```

Комментарий исходника

```
@brief  prototype - definition lives in impl/PointRasterizeEllipsoidsSDF.h
```

<a id="sym-1871269"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterizeSdf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 1525 · function

```
GridPtrVec openvdb::OPENVDB_VERSION_NAME::points::rasterizeSdf(const PointDataGridT & points,const SettingsT & settings)
```

AST · строки 1525–1563

```
1527 Объявляет — const typename SettingsT::FilterType* filter = settings.filter;
1529 Если (!std::is_same<typename SettingsT::FilterType, NullFilter>::value)
1534   Если (!filter)
1535     Вызывает OPENVDB_THROW(RuntimeError, "A nullptr for a custom point-filter cannot be passed to rasterizeSdf().")
1539 Иначе
1540   Если (!filter)
1543     Объявляет — static const NullFilter sNullFilter;
1544     Записывает в filter значение &sNullFilter
1547 Вызывает OPENVDB_ASSERT(filter)
1549 Если (IsSpecializationOf<SettingsT, SphereSettings>::value)
1550   Возвращает rasterize_sdf_internal::rasterizeSpheres<PointDataGridT, SdfT, SettingsT>(points, settings, *filter)
1552 Иначе
1552   Если (IsSpecializationOf<SettingsT, SmoothSphereSettings>::value)
1553     Возвращает rasterize_sdf_internal::rasterizeSmoothSpheres<PointDataGridT, SdfT, SettingsT>(points, settings, *filter)
1555   Иначе
1555     Если (IsSpecializationOf<SettingsT, EllipsoidSettings>::value)
1556       Возвращает rasterize_sdf_internal::rasterizeEllipsoids<PointDataGridT, SdfT, SettingsT>(points, settings, *filter)
1558     Иначе
1559       Операция — static_assert(!sizeof(SettingsT), "No valid implementation for provided rasterization settings exists.");
1561       Возвращает GridPtrVec()
```

<a id="sym-1871270"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterizeSpheres

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 1578 · function

```
SdfT::Ptr openvdb::OPENVDB_VERSION_NAME::points::rasterizeSpheres(const PointDataGridT & points,const Real radius,const Real halfband=LEVEL_SET_HALF_WIDTH,math::Transform::Ptr transform=nullptr,const FilterT & filter=NullFilter (),util::NullInterrupter * interrupter=nullptr)
```

AST · строки 1578–1589

```
1585 Объявляет — auto grids = rasterizeSpheres<PointDataGridT, TypeList<>, SdfT, FilterT> (points, radius, {}, halfband, transform, filter, interrupter);
1588 Возвращает StaticPtrCast<SdfT>(grids.front())
```

<a id="sym-1871271"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterizeSpheres

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 1596 · function

```
SdfT::Ptr openvdb::OPENVDB_VERSION_NAME::points::rasterizeSpheres(const PointDataGridT & points,const std::string & radius,const Real scale=1.0,const Real halfband=LEVEL_SET_HALF_WIDTH,math::Transform::Ptr transform=nullptr,const FilterT & filter=NullFilter (),util::NullInterrupter * interrupter=nullptr)
```

AST · строки 1596–1608

```
1604 Объявляет — auto grids = rasterizeSpheres<PointDataGridT, TypeList<>, RadiusT, SdfT, FilterT> (points, radius, {}, scale, halfband, transform, filter, interrupter);
1607 Возвращает StaticPtrCast<SdfT>(grids.front())
```

<a id="sym-1871272"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterizeSpheres

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 1615 · function

```
GridPtrVec openvdb::OPENVDB_VERSION_NAME::points::rasterizeSpheres(const PointDataGridT & points,const Real radius,const std::vector<std::string> & attributes,const Real halfband=LEVEL_SET_HALF_WIDTH,math::Transform::Ptr transform=nullptr,const FilterT & filter=NullFilter (),util::NullInterrupter * interrupter=nullptr)
```

AST · строки 1615–1632

```
1623 Объявляет — SphereSettings<AttributeTypes, float, FilterT> s;
1624 Записывает в s.radius значение ""
1625 Записывает в s.radiusScale значение radius
1626 Записывает в s.halfband значение halfband
1627 Записывает в s.attributes значение attributes
1628 Записывает в s.transform значение transform
1629 Записывает в s.filter значение &filter
1630 Записывает в s.interrupter значение interrupter
1631 Возвращает rasterizeSdf<PointDataGridT, SdfT>(points, s)
```

<a id="sym-1871273"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterizeSpheres

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 1640 · function

```
GridPtrVec openvdb::OPENVDB_VERSION_NAME::points::rasterizeSpheres(const PointDataGridT & points,const std::string & radius,const std::vector<std::string> & attributes,const Real scale=1.0,const Real halfband=LEVEL_SET_HALF_WIDTH,math::Transform::Ptr transform=nullptr,const FilterT & filter=NullFilter (),util::NullInterrupter * interrupter=nullptr)
```

AST · строки 1640–1666

```
1651 Если (auto leaf = points.constTree().cbeginLeaf())
1652   Объявляет — const size_t ridx = leaf->attributeSet().find(radius);
1653   Если (ridx == AttributeSet::INVALID_POS)
1654     Вызывает OPENVDB_THROW(RuntimeError, "Failed to find radius attribute \"" + radius + "\"")
1657 Объявляет — SphereSettings<AttributeTypes, RadiusT, FilterT> s;
1658 Записывает в s.radius значение radius
1659 Записывает в s.radiusScale значение scale
1660 Записывает в s.halfband значение halfband
1661 Записывает в s.attributes значение attributes
1662 Записывает в s.transform значение transform
1663 Записывает в s.filter значение &filter
1664 Записывает в s.interrupter значение interrupter
1665 Возвращает rasterizeSdf<PointDataGridT, SdfT>(points, s)
```

<a id="sym-1871274"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterizeSmoothSpheres

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 1674 · function

```
SdfT::Ptr openvdb::OPENVDB_VERSION_NAME::points::rasterizeSmoothSpheres(const PointDataGridT & points,const Real radius,const Real searchRadius,const Real halfband=LEVEL_SET_HALF_WIDTH,math::Transform::Ptr transform=nullptr,const FilterT & filter=NullFilter (),util::NullInterrupter * interrupter=nullptr)
```

AST · строки 1674–1686

```
1682 Объявляет — auto grids = rasterizeSmoothSpheres<PointDataGridT, TypeList<>, SdfT, FilterT> (points, radius, searchRadius, {}, halfband, transform, filter, interrupter);
1685 Возвращает StaticPtrCast<SdfT>(grids.front())
```

<a id="sym-1871275"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterizeSmoothSpheres

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 1693 · function

```
SdfT::Ptr openvdb::OPENVDB_VERSION_NAME::points::rasterizeSmoothSpheres(const PointDataGridT & points,const std::string & radius,const Real radiusScale,const Real searchRadius,const Real halfband=LEVEL_SET_HALF_WIDTH,math::Transform::Ptr transform=nullptr,const FilterT & filter=NullFilter (),util::NullInterrupter * interrupter=nullptr)
```

AST · строки 1693–1706

```
1702 Объявляет — auto grids = rasterizeSmoothSpheres<PointDataGridT, TypeList<>, RadiusT, SdfT, FilterT> (points, radius, radiusScale, searchRadius, {}, halfband, transform, filter, interrupter);
1705 Возвращает StaticPtrCast<SdfT>(grids.front())
```

<a id="sym-1871276"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterizeSmoothSpheres

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 1713 · function

```
GridPtrVec openvdb::OPENVDB_VERSION_NAME::points::rasterizeSmoothSpheres(const PointDataGridT & points,const Real radius,const Real searchRadius,const std::vector<std::string> & attributes,const Real halfband=LEVEL_SET_HALF_WIDTH,math::Transform::Ptr transform=nullptr,const FilterT & filter=NullFilter (),util::NullInterrupter * interrupter=nullptr)
```

AST · строки 1713–1732

```
1722 Объявляет — SmoothSphereSettings<AttributeTypes, float, FilterT> s;
1723 Записывает в s.radius значение ""
1724 Записывает в s.radiusScale значение radius
1725 Записывает в s.halfband значение halfband
1726 Записывает в s.attributes значение attributes
1727 Записывает в s.transform значение transform
1728 Записывает в s.filter значение &filter
1729 Записывает в s.interrupter значение interrupter
1730 Записывает в s.searchRadius значение searchRadius
1731 Возвращает rasterizeSdf<PointDataGridT, SdfT>(points, s)
```

<a id="sym-1871277"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterizeSmoothSpheres

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeSDFImpl.h, строка 1740 · function

```
GridPtrVec openvdb::OPENVDB_VERSION_NAME::points::rasterizeSmoothSpheres(const PointDataGridT & points,const std::string & radius,const Real radiusScale,const Real searchRadius,const std::vector<std::string> & attributes,const Real halfband=LEVEL_SET_HALF_WIDTH,math::Transform::Ptr transform=nullptr,const FilterT & filter=NullFilter (),util::NullInterrupter * interrupter=nullptr)
```

AST · строки 1740–1768

```
1752 Если (auto leaf = points.constTree().cbeginLeaf())
1753   Объявляет — const size_t ridx = leaf->attributeSet().find(radius);
1754   Если (ridx == AttributeSet::INVALID_POS)
1755     Вызывает OPENVDB_THROW(RuntimeError, "Failed to find radius attribute \"" + radius + "\"")
1758 Объявляет — SmoothSphereSettings<AttributeTypes, RadiusT, FilterT> s;
1759 Записывает в s.radius значение radius
1760 Записывает в s.radiusScale значение radiusScale
1761 Записывает в s.halfband значение halfband
1762 Записывает в s.attributes значение attributes
1763 Записывает в s.transform значение transform
1764 Записывает в s.filter значение &filter
1765 Записывает в s.interrupter значение interrupter
1766 Записывает в s.searchRadius значение searchRadius
1767 Возвращает rasterizeSdf<PointDataGridT, SdfT>(points, s)
```

<a id="sym-1871278"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::TrilinearTransfer::TrilinearTransfer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeTrilinearImpl.h, строка 46 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::TrilinearTransfer::TrilinearTransfer(const size_t pidx,const size_t sidx,const FilterT & filter,TreeType & tree)
```

AST · строки 46–56

```
50 Инициализирует — : BaseT(tree) , FilterTransferT(filter) , mPIdx(pidx) , mSIdx(sidx) , mPHandle() , mSHandle() , mWeights()
56 Пустое тело функции.
```

<a id="sym-1871279"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::TrilinearTransfer::TrilinearTransfer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeTrilinearImpl.h, строка 58 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::TrilinearTransfer::TrilinearTransfer(const TrilinearTransfer & other)
```

AST · строки 58–65

```
59 Инициализирует — : BaseT(other) , FilterTransferT(other) , mPIdx(other.mPIdx) , mSIdx(other.mSIdx) , mPHandle() , mSHandle() , mWeights()
65 Пустое тело функции.
```

<a id="sym-1871280"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::TrilinearTransfer::value

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeTrilinearImpl.h, строка 68 · function

```
RealT openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::TrilinearTransfer::value(const RealT x)
```

AST · строки 68–73

```
70 Объявляет — const RealT abs_x = std::fabs(x);
71 Если (abs_x < RealT(1.0))
71   Возвращает RealT(1.0) - abs_x
72 Возвращает RealT(0.0)
```

<a id="sym-1871281"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::TrilinearTransfer::range

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeTrilinearImpl.h, строка 75 · function

```
Int32 openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::TrilinearTransfer::range()
```

AST · строки 75–75

```
75 Возвращает 1
```

<a id="sym-1871282"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::TrilinearTransfer::range

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeTrilinearImpl.h, строка 76 · function

```
Int32 openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::TrilinearTransfer::range(const Coord &,size_t) const
```

Возвращает результат this->range без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает this->range()
```

<a id="sym-1871283"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::TrilinearTransfer::initialize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeTrilinearImpl.h, строка 78 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::TrilinearTransfer::initialize(const Coord & origin,const size_t idx,const CoordBBox & bounds)
```

AST · строки 78–83

```
80 Вызывает this->BaseT::initialize(origin, idx, bounds)
81 Вызывает this->FilterTransferT::initialize(origin, idx, bounds)
82 Вызывает mWeights.fill(openvdb::zeroVal<WeightT>())
```

<a id="sym-1871284"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::TrilinearTransfer::startPointLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeTrilinearImpl.h, строка 85 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::TrilinearTransfer::startPointLeaf(const PointDataTree::LeafNodeType & leaf)
```

AST · строки 85–91

```
87 Вызывает this->FilterTransferT::startPointLeaf(leaf)
88 Вызывает mPHandle.reset(new PositionHandleT(leaf.constAttributeArray(mPIdx)))
89 Вызывает mSHandle.reset(new SourceHandleT(leaf.constAttributeArray(mSIdx)))
90 Возвращает true
```

<a id="sym-1871285"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::TrilinearTransfer::endPointLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeTrilinearImpl.h, строка 93 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::TrilinearTransfer::endPointLeaf(const PointDataTree::LeafNodeType &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 93–93

```
93 Возвращает true
```

<a id="sym-1871286"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::StaggeredTransfer::StaggeredTransfer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeTrilinearImpl.h, строка 121 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::StaggeredTransfer::StaggeredTransfer(const size_t pidx,const size_t sidx,const FilterT & filter,TreeType & tree)
```

AST · строки 121–125

```
125 Инициализирует — : BaseT(pidx, sidx, filter, tree)
125 Пустое тело функции.
```

<a id="sym-1871287"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::StaggeredTransfer::rasterizePoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeTrilinearImpl.h, строка 127 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::StaggeredTransfer::rasterizePoint(const Coord & ijk,const Index id,const CoordBBox & bounds)
```

AST с фрагментами · строки 127–179

```
131 Если (!BaseT::filter(id))
131   Завершает вызов без значения
133 Объявляет — CoordBBox intersectBox(ijk.offsetBy(-1), ijk.offsetBy(1));
134 Вызывает intersectBox.intersect(bounds)
135 Если (intersectBox.empty())
135   Завершает вызов без значения
137 Объявляет — auto* const data = this->buffer();
138 Объявляет — const auto& mask = *(this->mask());
140 Объявляет — const math::Vec3<RealT> P(this->mPHandle->get(id));
141 Объявляет — const SourceValueT s(this->mSHandle->get(id));
143 Объявляет — math::Vec3<RealT> centerw, macw;
145 Объявляет — const Coord& a(intersectBox.min());
146 Объявляет — const Coord& b(intersectBox.max());
147 Цикл — for (Coord c = a; c.x() <= b.x(); ++c.x())
149   Объявляет — const Index i = ((c.x() & (DIM-1u)) << 2*LOG2DIM);
150   Объявляет — const RealT x = static_cast<RealT>(c.x()-ijk.x());
151   Записывает в centerw[0] значение value(P.x() - x)
152   Записывает в macw.x() значение value(P.x() - (x-RealT(0.5)))
154   Цикл — for (c.y() = a.y(); c.y() <= b.y(); ++c.y())
155     Объявляет — const Index ij = i + ((c.y() & (DIM-1u)) << LOG2DIM);
156     Объявляет — const RealT y = static_cast<RealT>(c.y()-ijk.y());
157     Записывает в centerw[1] значение value(P.y() - y)
158     Записывает в macw.y() значение value(P.y() - (y-RealT(0.5)))
160     Цикл — for (c.z() = a.z(); c.z() <= b.z(); ++c.z())
161       Вызывает OPENVDB_ASSERT(bounds.isInside(c))
162       Объявляет — const Index offset = ij + /*k*/(c.z() & (DIM-1u));
163       Если (!mask.isOn(offset))
163         Переходит к следующей итерации — continue;
164       Объявляет — const RealT z = static_cast<RealT>(c.z()-ijk.z());
165       Записывает в centerw[2] значение value(P.z() - z)
166       Записывает в macw.z() значение value(P.z() - (z-RealT(0.5)))
168       Объявляет — const math::Vec3<RealT> r { (macw[0] * centerw[1] * centerw[2]), (macw[1] * centerw[0] * centerw[2]), (macw[2] * centerw[0] * centerw[1]) };
174       Обновляет data[offset] операцией += с s * r
175       Обновляет this->mWeights[offset] операцией += с r
```

<a id="sym-1871288"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::StaggeredTransfer::finalize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeTrilinearImpl.h, строка 181 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::StaggeredTransfer::finalize(const Coord &,const size_t)
```

AST · строки 181–196

```
183 Объявляет — auto* const data = this->buffer();
184 Объявляет — const auto& mask = *(this->mask());
186 Цикл — for (auto iter = mask.beginOn(); iter; ++iter)
187   Объявляет — const Index offset = iter.pos();
188   Объявляет — const auto& w = this->mWeights[offset];
189   Объявляет — auto& v = data[offset];
190   Если (!math::isZero(w[0]))
190     Обновляет v[0] операцией /= с w[0]
191   Если (!math::isZero(w[1]))
191     Обновляет v[1] операцией /= с w[1]
192   Если (!math::isZero(w[2]))
192     Обновляет v[2] операцией /= с w[2]
195 Возвращает true
```

<a id="sym-1871289"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::CellCenteredTransfer::CellCenteredTransfer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeTrilinearImpl.h, строка 214 · function

```
openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::CellCenteredTransfer::CellCenteredTransfer(const size_t pidx,const size_t sidx,const FilterT & filter,TreeType & tree)
```

AST · строки 214–218

```
218 Инициализирует — : BaseT(pidx, sidx, filter, tree)
218 Пустое тело функции.
```

<a id="sym-1871290"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::CellCenteredTransfer::rasterizePoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeTrilinearImpl.h, строка 220 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::CellCenteredTransfer::rasterizePoint(const Coord & ijk,const Index id,const CoordBBox & bounds)
```

AST с фрагментами · строки 220–276

```
224 Если (!BaseT::filter(id))
224   Завершает вызов без значения
226 Объявляет — const Vec3f P(this->mPHandle->get(id));
229 Объявляет — CoordBBox intersectBox(ijk, ijk);
230 Если (P.x() < 0.0f)
230   Обновляет intersectBox.min().x() операцией -= с 1
231 Иначе
231   Обновляет intersectBox.max().x() операцией += с 1
232 Если (P.y() < 0.0f)
232   Обновляет intersectBox.min().y() операцией -= с 1
233 Иначе
233   Обновляет intersectBox.max().y() операцией += с 1
234 Если (P.z() < 0.0f)
234   Обновляет intersectBox.min().z() операцией -= с 1
235 Иначе
235   Обновляет intersectBox.max().z() операцией += с 1
236 Вызывает OPENVDB_ASSERT(intersectBox.volume() == 8)
238 Вызывает intersectBox.intersect(bounds)
239 Если (intersectBox.empty())
239   Завершает вызов без значения
241 Объявляет — auto* const data = this->buffer();
242 Объявляет — const auto& mask = *(this->mask());
244 Объявляет — const SourceValueT s(this->mSHandle->get(id));
245 Объявляет — math::Vec3<RealT> centerw;
247 Объявляет — const Coord& a(intersectBox.min());
248 Объявляет — const Coord& b(intersectBox.max());
249 Цикл — for (Coord c = a; c.x() <= b.x(); ++c.x())
250   Объявляет — const Index i = ((c.x() & (DIM-1u)) << 2*LOG2DIM);
251   Объявляет — const RealT x = static_cast<RealT>(c.x()-ijk.x());
252   Записывает в centerw[0] значение value(P.x() - x)
254   Цикл — for (c.y() = a.y(); c.y() <= b.y(); ++c.y())
255     Объявляет — const Index ij = i + ((c.y() & (DIM-1u)) << LOG2DIM);
256     Объявляет — const RealT y = static_cast<RealT>(c.y()-ijk.y());
257     Записывает в centerw[1] значение value(P.y() - y)
259     Цикл — for (c.z() = a.z(); c.z() <= b.z(); ++c.z())
260       Вызывает OPENVDB_ASSERT(bounds.isInside(c))
261       Объявляет — const Index offset = ij + /*k*/(c.z() & (DIM-1u));
262       Если (!mask.isOn(offset))
262         Переходит к следующей итерации — continue;
263       Объявляет — const RealT z = static_cast<RealT>(c.z()-ijk.z());
264       Записывает в centerw[2] значение value(P.z() - z)
266       Вызывает OPENVDB_ASSERT(centerw[0] >= 0.0f && centerw[0] <= 1.0f)
267       Вызывает OPENVDB_ASSERT(centerw[1] >= 0.0f && centerw[1] <= 1.0f)
268       Вызывает OPENVDB_ASSERT(centerw[2] >= 0.0f && centerw[2] <= 1.0f)
270       Объявляет — const RealT weight = centerw.product();
271       Обновляет data[offset] операцией += с s * weight
272       Обновляет this->mWeights[offset] операцией += с weight
```

<a id="sym-1871291"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::CellCenteredTransfer::finalize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeTrilinearImpl.h, строка 278 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::CellCenteredTransfer::finalize(const Coord &,const size_t)
```

AST · строки 278–290

```
280 Объявляет — auto* const data = this->buffer();
281 Объявляет — const auto& mask = *(this->mask());
283 Цикл — for (auto iter = mask.beginOn(); iter; ++iter)
284   Объявляет — const Index offset = iter.pos();
285   Объявляет — const auto& w = this->mWeights[offset];
286   Объявляет — auto& v = data[offset];
287   Если (!math::isZero(w))
287     Обновляет v операцией /= с w
289 Возвращает true
```

<a id="sym-1871292"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::rasterizeTrilinear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeTrilinearImpl.h, строка 309 · function

```
TrilinearTraits<ValueT,Staggered>::TreeT::Ptr openvdb::OPENVDB_VERSION_NAME::points::rasterize_trilinear_internal::rasterizeTrilinear(const PointDataTreeT & points,const size_t pidx,const size_t sidx,const FilterT & filter)
```

AST · строки 309–337

```
314 Операция — using TraitsT = TrilinearTraits<ValueT, Staggered>;
315 Операция — using TargetTreeT = typename TraitsT::template TreeT<PointDataTree>;
316 Операция — using TransferT = typename std::conditional<Staggered, StaggeredTransfer<TargetTreeT, PositionCodecT, ValueT, CodecT, FilterT>, CellCenteredTransfer<TargetTreeT, PositionCodecT, ValueT, CodecT, FilterT> >::type;
321 Объявляет — typename TargetTreeT::Ptr tree = std::make_shared<TargetTreeT>();
322 Если (std::is_same<FilterT, NullFilter>::value)
323   Вызывает tree->topologyUnion(points)
325 Иначе
326   Операция — using MaskTreeT = typename PointDataTreeT::template ValueConverter<ValueMask>::Type;
327   Объявляет — auto mask = convertPointsToMask<PointDataTreeT, MaskTreeT>(points, filter);
328   Вызывает tree->topologyUnion(*mask)
331 Объявляет — TransferT transfer(pidx, sidx, filter, *tree);
332 Вызывает tools::dilateActiveValues(*tree, transfer.range(), tools::NN_FACE_EDGE_VERTEX, tools::EXPAND_TILES)
335 Вызывает rasterize<PointDataTreeT, TransferT>(points, transfer)
336 Возвращает tree
```

<a id="sym-1871293"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterizeTrilinear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointRasterizeTrilinearImpl.h, строка 350 · function

```
auto openvdb::OPENVDB_VERSION_NAME::points::rasterizeTrilinear(const PointDataTreeT & points,const std::string & attribute,const FilterT & filter)
```

AST с фрагментами · строки 350–396

```
354 Операция — using TraitsT = TrilinearTraits<ValueT, Staggered>;
355 Операция — using TargetTreeT = typename TraitsT::template TreeT<PointDataTree>;
357 Объявляет — const auto iter = points.cbeginLeaf();
358 Если (!iter)
358   Возвращает typename TargetTreeT::Ptr(new TargetTreeT)
360 Объявляет — const AttributeSet::Descriptor& descriptor = iter->attributeSet().descriptor();
361 Объявляет — const size_t pidx = descriptor.find("P");
362 Объявляет — const size_t sidx = descriptor.find(attribute);
363 Если (pidx == AttributeSet::INVALID_POS)
364   Вызывает OPENVDB_THROW(RuntimeError, "Failed to find position attribute")
366 Если (sidx == AttributeSet::INVALID_POS)
367   Вызывает OPENVDB_THROW(RuntimeError, "Failed to find source attribute")
370 Объявляет — const NamePair& ptype = descriptor.type(pidx);
371 Объявляет — const NamePair& stype = descriptor.type(sidx);
372 Если (ptype.second == NullCodec::name())
373   Если (stype.second == NullCodec::name())
374     Возвращает rasterize_trilinear_internal::rasterizeTrilinear <Staggered, ValueT, NullCodec, NullCodec> (points, pidx, sidx, filter)
378   Иначе
379     Возвращает rasterize_trilinear_internal::rasterizeTrilinear <Staggered, ValueT, UnknownCodec, NullCodec> (points, pidx, sidx, filter)
384 Иначе
385   Если (stype.second == NullCodec::name())
386     Возвращает rasterize_trilinear_internal::rasterizeTrilinear <Staggered, ValueT, NullCodec, UnknownCodec> (points, pidx, sidx, filter)
390   Иначе
391     Возвращает rasterize_trilinear_internal::rasterizeTrilinear <Staggered, ValueT, UnknownCodec, UnknownCodec> (points, pidx, sidx, filter)
```

<a id="sym-1871294"></a>

## openvdb::OPENVDB_VERSION_NAME::points::replicate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointReplicateImpl.h, строка 19 · function

```
PointDataGridT::Ptr openvdb::OPENVDB_VERSION_NAME::points::replicate(const PointDataGridT & source,const Index multiplier,const std::vector<std::string> & attributes,const std::string & scaleAttribute,const std::string & replicationIndex)
```

AST с фрагментами · строки 19–258

```
27 Фрагмент с неоднозначным синтаксисом — struct CopyIter { #ifdef __clang__ // Silence incorrect clang warning _Pragma("clang diagnostic push") _Pragma("clang diagnostic ignored \"-Wunused-local-typedef\"")
33 Операция — using GetIncrementCB = std::function<Index(const Index)>;
34 Фрагмент с неоднозначным синтаксисом — _Pragma("clang diagnostic pop") #else
36 Операция — using GetIncrementCB = std::function<Index(const Index)>;
37 Операция — #endif
39 Вложенное определение — CopyIter(const Index end, const GetIncrementCB& cb)
44 Вложенное определение — operator bool() const { return mSource < mSourceEnd; }
46 Вложенное определение — CopyIter& operator++()
61 Вложенное определение — Index sourceIndex() const { OPENVDB_ASSERT(*this); return mSource; }
62 Вложенное определение — Index targetIndex() const { OPENVDB_ASSERT(*this); return mIt; }
64 Операция — private: Index mIt, mEnd, mSource;
66 Объявляет — const Index mSourceEnd;
67 Объявляет — const GetIncrementCB mCallback;
```

<a id="sym-1871295"></a>

## openvdb::OPENVDB_VERSION_NAME::points::replicate::CopyIter::CopyIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointReplicateImpl.h, строка 39 · function

```
openvdb::OPENVDB_VERSION_NAME::points::replicate::CopyIter::CopyIter(const Index end,const GetIncrementCB & cb)
```

AST · строки 39–42

```
40 Инициализирует — : mIt(0), mEnd(0), mSource(0), mSourceEnd(end), mCallback(cb)
41 Записывает в mEnd значение mCallback(mSource)
```

<a id="sym-1871296"></a>

## openvdb::OPENVDB_VERSION_NAME::points::replicate::CopyIter::operator bool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointReplicateImpl.h, строка 44 · function

```
openvdb::OPENVDB_VERSION_NAME::points::replicate::CopyIter::operator bool() const
```

Результат определяет оператор < для левого операнда mSource и правого операнда mSourceEnd.

Границы Ctags · строки 44–44

```
44 Возвращает mSource < mSourceEnd
```

<a id="sym-1871297"></a>

## openvdb::OPENVDB_VERSION_NAME::points::replicate::CopyIter::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointReplicateImpl.h, строка 46 · function

```
CopyIter & openvdb::OPENVDB_VERSION_NAME::points::replicate::CopyIter::operator ++()
```

Границы Ctags · строки 46–59

```
48 Операция — ++mIt
52 Цикл с условием — while (mIt >= mEnd)
53   Операция — ++mSource
54   Если (*this)
54     Обновляет mEnd операцией += с mCallback(mSource)
55   Иначе
55     Возвращает *this
58 Возвращает *this
```

<a id="sym-1871298"></a>

## openvdb::OPENVDB_VERSION_NAME::points::replicate::CopyIter::sourceIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointReplicateImpl.h, строка 61 · function

```
Index openvdb::OPENVDB_VERSION_NAME::points::replicate::CopyIter::sourceIndex() const
```

AST · строки 61–61

```
61 Вызывает OPENVDB_ASSERT(*this)
61 Возвращает mSource
```

<a id="sym-1871299"></a>

## openvdb::OPENVDB_VERSION_NAME::points::replicate::CopyIter::targetIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointReplicateImpl.h, строка 62 · function

```
Index openvdb::OPENVDB_VERSION_NAME::points::replicate::CopyIter::targetIndex() const
```

AST · строки 62–62

```
62 Вызывает OPENVDB_ASSERT(*this)
62 Возвращает mIt
```

<a id="sym-1871300"></a>

## openvdb::OPENVDB_VERSION_NAME::points::replicate::__anon5241442a0102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointReplicateImpl.h, строка 129 · function

```
openvdb::OPENVDB_VERSION_NAME::points::replicate::__anon5241442a0102(PointDataTree::LeafNodeType& leaf, size_t pos)
```

Лямбда AST · строки 129–251

```
128 Захват лямбды — [&]
130 Операция — using ValueType = PointDataTree::ValueType;
132 Объявляет — const auto& sourceLeaf = sourceManager.leaf(pos);
135 Вызывает OPENVDB_ASSERT(sourceLeaf.pointCount() < Index64(std::numeric_limits<Index>::max()))
136 Объявляет — const Index sourceCount = static_cast<Index>(sourceLeaf.pointCount());
138 Объявляет — Index uniformMultiplier = multiplier;
139 Объявляет — AttributeHandle<float>::UniquePtr scaleHandle(nullptr);
140 Объявляет — bool useScale = scaleIdx != AttributeSet::INVALID_POS;
141 Если (useScale)
142   Записывает в scaleHandle значение std::make_unique<AttributeHandle<float>> (sourceLeaf.constAttributeArray(scaleIdx))
148 Объявляет — auto getPointsToGenerate = [&](const Index index) -> Index { const float scale = std::max(0.0f, scaleHandle->get(index)); return static_cast<Index> (math::Round(static_cast<float>(multiplier) * scale)); };
156 Если (useScale && scaleHandle->isUniform())
157   Записывает в uniformMultiplier значение getPointsToGenerate(0)
158   Вызывает scaleHandle.reset()
159   Записывает в useScale значение false
166 Объявляет — Index total = 0;
168 Если (useScale)
169   Цикл — for (auto iter = sourceLeaf.cbeginValueAll(); iter; ++iter)
170     Цикл — for (auto piter = sourceLeaf.beginIndexVoxel(iter.getCoord()); piter; ++piter)
171       Обновляет total операцией += с getPointsToGenerate(*piter)
172     Вызывает leaf.setOffsetOnly(iter.pos(), total)
175 Иначе
176   Записывает в total значение uniformMultiplier * sourceCount
179   Объявляет — auto* data = leaf.buffer().data();
180   Цикл — for (size_t i = 0; i < leaf.buffer().size(); ++i)
181     Объявляет — const ValueType::IntType value = data[i];
182     Записывает в data[i] значение value * uniformMultiplier
187 Вызывает leaf.updateValueMask()
188 Объявляет — const AttributeSet& sourceSet = sourceLeaf.attributeSet();
190 Объявляет — std::unique_ptr<openvdb::points::AttributeSet> newSet (new AttributeSet(*set, total));
193 Объявляет — auto copy = [&](const std::string& name) { const auto* sourceArray = sourceSet.getConst(name); OPENVDB_ASSERT(sourceArray); // manually expand so that copyValues() doesn't expand and fill the array -
            // we don't want to unnecessarily zero initialize the target values as we know // we're going to write to all of them. auto* array = newSet->get(name); OPENVDB_ASSERT(array); array->expand(/*fill*/false); if (useScale) { const CopyIter iter(sourceCount, [&](const Index i) { return getPointsToGenerate(i); }); array->copyValues(*sourceArray, iter); } else { const CopyIter iter(sourceCount, [&](const Index) { return uniformMultiplier; }); array->copyValues(*sourceArray, iter); } };
215 Вызывает copy("P")
216 Перебор — for (const auto& iter : descriptor->map())
217   Если (iter.first == "P")
217     Переходит к следующей итерации — continue;
218   Если (iter.first == replicationIndex)
218     Переходит к следующей итерации — continue;
219   Вызывает copy(iter.first)
224 Если (replicationIdx != AttributeSet::INVALID_POS && total > 0)
225   Объявляет — AttributeWriteHandle<int32_t> idxHandle(*newSet->get(replicationIdx), /*expand*/false);
227   Вызывает idxHandle.expand(/*fill*/false)
228   Вызывает OPENVDB_ASSERT(idxHandle.size() == total)
231   Объявляет — Index offset = 0;
233   Если (useScale)
234     Цикл — for (Index i = 0; i < sourceCount; ++i)
235       Объявляет — const Index pointRepCount = getPointsToGenerate(i);
236       Цикл — for (Index j = 0; j < pointRepCount; ++j)
237         Вызывает idxHandle.set(offset++, j)
241   Иначе
242     Цикл с условием — while (offset < total)
243       Цикл — for (Index j = 0; j < uniformMultiplier; ++j)
244         Вызывает idxHandle.set(offset++, j)
250 Вызывает leaf.replaceAttributeSet(newSet.release(), /*mismatch*/true)
```

<a id="sym-1871301"></a>

## openvdb::OPENVDB_VERSION_NAME::points::replicate::__anon5241442a0102::__anon5241442a0202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointReplicateImpl.h, строка 148 · function

```
Index openvdb::OPENVDB_VERSION_NAME::points::replicate::__anon5241442a0102::__anon5241442a0202(const Index index)
```

Лямбда AST · строки 148–152

```
148 Захват лямбды — [&]
149 Объявляет — const float scale = std::max(0.0f, scaleHandle->get(index));
150 Возвращает static_cast<Index> (math::Round(static_cast<float>(multiplier) * scale))
```

<a id="sym-1871302"></a>

## openvdb::OPENVDB_VERSION_NAME::points::replicate::__anon5241442a0102::__anon5241442a0302

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointReplicateImpl.h, строка 194 · function

```
openvdb::OPENVDB_VERSION_NAME::points::replicate::__anon5241442a0102::__anon5241442a0302(const std::string& name)
```

Лямбда AST · строки 194–213

```
193 Захват лямбды — [&]
195 Объявляет — const auto* sourceArray = sourceSet.getConst(name);
196 Вызывает OPENVDB_ASSERT(sourceArray)
201 Объявляет — auto* array = newSet->get(name);
202 Вызывает OPENVDB_ASSERT(array)
203 Вызывает array->expand(/*fill*/false)
205 Если (useScale)
206   Объявляет — const CopyIter iter(sourceCount, [&](const Index i) { return getPointsToGenerate(i); });
207   Вызывает array->copyValues(*sourceArray, iter)
209 Иначе
210   Объявляет — const CopyIter iter(sourceCount, [&](const Index) { return uniformMultiplier; });
211   Вызывает array->copyValues(*sourceArray, iter)
```

<a id="sym-1871303"></a>

## openvdb::OPENVDB_VERSION_NAME::points::replicate::__anon5241442a0102::__anon5241442a0302::__anon5241442a0402

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointReplicateImpl.h, строка 206 · function

```
openvdb::OPENVDB_VERSION_NAME::points::replicate::__anon5241442a0102::__anon5241442a0302::__anon5241442a0402(const Index i)
```

Лямбда AST · строки 206–206

```
206 Захват лямбды — [&]
206 Возвращает getPointsToGenerate(i)
```

<a id="sym-1871304"></a>

## openvdb::OPENVDB_VERSION_NAME::points::replicate::__anon5241442a0102::__anon5241442a0302::__anon5241442a0502

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointReplicateImpl.h, строка 210 · function

```
openvdb::OPENVDB_VERSION_NAME::points::replicate::__anon5241442a0102::__anon5241442a0302::__anon5241442a0502(const Index)
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — [&]
210 Возвращает uniformMultiplier
```

<a id="sym-1871305"></a>

## openvdb::OPENVDB_VERSION_NAME::points::replicate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointReplicateImpl.h, строка 262 · function

```
PointDataGridT::Ptr openvdb::OPENVDB_VERSION_NAME::points::replicate(const PointDataGridT & source,const Index multiplier,const std::string & scaleAttribute,const std::string & replicationIndex)
```

AST · строки 262–280

```
267 Объявляет — auto iter = source.tree().cbeginLeaf();
268 Если (!iter)
268   Возвращает source.deepCopy()
270 Объявляет — const openvdb::points::AttributeSet::Descriptor& sourceDescriptor = iter->attributeSet().descriptor();
273 Объявляет — std::vector<std::string> attribs;
274 Вызывает attribs.reserve(sourceDescriptor.map().size())
275 Перебор — for (const auto& namepos : sourceDescriptor.map())
276   Вызывает attribs.emplace_back(namepos.first)
279 Возвращает replicate(source, multiplier, attribs, scaleAttribute, replicationIndex)
```

<a id="sym-1871306"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::SampleWithRoundingOp::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointSampleImpl.h, строка 65 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::SampleWithRoundingOp::sample(ValueT &,const AccessorT &,const Vec3d &)
```

AST · строки 65–71

```
67 Объявляет — std::ostringstream ostr;
68 Операция — ostr << "Cannot sample a " << typeNameAsString<typename AccessorT::ValueType>() << " grid on to a " << typeNameAsString<ValueT>() << " attribute"
70 Вызывает OPENVDB_THROW(TypeError, ostr.str())
```

<a id="sym-1871307"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::SampleWithRoundingOp::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointSampleImpl.h, строка 77 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::SampleWithRoundingOp::sample(ValueT & value,const AccessorT & accessor,const Vec3d & position)
```

AST · строки 77–80

```
79 Записывает в value значение ValueT(math::Round(SamplerT::sample(accessor, position)))
```

<a id="sym-1871308"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::SampleWithRoundingOp::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointSampleImpl.h, строка 86 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::SampleWithRoundingOp::sample(ValueT & value,const AccessorT & accessor,const Vec3d & position)
```

AST · строки 86–89

```
88 Записывает в value значение ValueT(SamplerT::sample(accessor, position))
```

<a id="sym-1871309"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::PointDataSampler::PointDataSampler

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointSampleImpl.h, строка 97 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::PointDataSampler::PointDataSampler(size_t order,PointDataGridT & points,const SamplerT & sampler,const FilterT & filter,InterrupterT * const interrupter,const bool threaded)
```

AST · строки 97–108

```
103 Инициализирует — : mOrder(order) , mPoints(points) , mSampler(sampler) , mFilter(filter) , mInterrupter(interrupter) , mThreaded(threaded)
108 Пустое тело функции.
```

<a id="sym-1871310"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::PointDataSampler::AlignedTransform::transform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointSampleImpl.h, строка 114 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::PointDataSampler::AlignedTransform::transform(const Vec3d & position) const
```

AST · строки 114–114

```
114 Возвращает position
```

<a id="sym-1871311"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::PointDataSampler::NonAlignedTransform::NonAlignedTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointSampleImpl.h, строка 120 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::PointDataSampler::NonAlignedTransform::NonAlignedTransform(const math::Transform & source,const math::Transform & target)
```

AST · строки 120–122

```
121 Инициализирует — : mSource(source) , mTarget(target)
122 Пустое тело функции.
```

<a id="sym-1871312"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::PointDataSampler::NonAlignedTransform::transform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointSampleImpl.h, строка 124 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::PointDataSampler::NonAlignedTransform::transform(const Vec3d & position) const
```

AST · строки 124–127

```
126 Возвращает mSource.worldToIndex(mTarget.indexToWorld(position))
```

<a id="sym-1871313"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::PointDataSampler::SamplerWrapper::SamplerWrapper

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointSampleImpl.h, строка 148 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::PointDataSampler::SamplerWrapper::SamplerWrapper(const SourceGridT & sourceGrid,const SamplerT & sampler)
```

AST · строки 148–150

```
149 Инициализирует — : mAccessor(sourceGrid.getConstAccessor()) , mSampler(sampler)
150 Пустое тело функции.
```

<a id="sym-1871314"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::PointDataSampler::SamplerWrapper::SamplerWrapper

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointSampleImpl.h, строка 154 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::PointDataSampler::SamplerWrapper::SamplerWrapper(const SamplerWrapper & other)
```

AST · строки 154–156

```
155 Инициализирует — : mAccessor(other.mAccessor.tree()) , mSampler(other.mSampler)
156 Пустое тело функции.
```

<a id="sym-1871315"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::PointDataSampler::SamplerWrapper::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointSampleImpl.h, строка 160 · function

```
std::enable_if<IsValidT,ValueT>::type openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::PointDataSampler::SamplerWrapper::sample(const Vec3d & position) const
```

AST · строки 160–163

```
161 Возвращает mSampler.template sample<ValueT, GridSamplerT, SourceAccessorT>( mAccessor, position)
```

<a id="sym-1871316"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::PointDataSampler::SamplerWrapper::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointSampleImpl.h, строка 167 · function

```
std::enable_if<!IsValidT,ValueT>::type openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::PointDataSampler::SamplerWrapper::sample(const Vec3d &) const
```

Передаёт управление OPENVDB_THROW с аргументами RuntimeError, "Cannot sample bool grid with BoxSampler or QuadraticSampler.". Сам вызов записан как отдельная инструкция.

AST · строки 167–169

```
168 Вызывает OPENVDB_THROW(RuntimeError, "Cannot sample bool grid with BoxSampler or QuadraticSampler.")
```

<a id="sym-1871317"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::PointDataSampler::doSample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointSampleImpl.h, строка 177 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::PointDataSampler::doSample(const SamplerWrapperT & sampleWrapper,const Index targetIndex,const TransformerT & transformer)
```

AST · строки 177–214

```
180 Операция — using PointDataTreeT = typename PointDataGridT::TreeType;
181 Операция — using LeafT = typename PointDataTreeT::LeafNodeType;
182 Операция — using LeafManagerT = typename tree::LeafManager<PointDataTreeT>;
184 Объявляет — const auto& filter(mFilter);
185 Объявляет — const auto& interrupter(mInterrupter);
187 Объявляет — auto sampleLambda = [targetIndex, &sampleWrapper, &transformer, &filter, &interrupter]( LeafT& leaf, size_t /*idx*/) { using TargetHandleT = AttributeWriteHandle<typename SamplerWrapperT::ValueType>; if (util::wasInterrupted(interrupter)) { thread::cancelGroupExecution(); return; } SamplerWrapperT newSampleWrapper(sampleWrapper); auto positionHandle = AttributeHandle<Vec3f>::create(leaf.constAttributeArray("P")); auto targetHandle = TargetHandleT::create(leaf.attributeArray(targetIndex)); for (auto iter = leaf.beginIndexOn(filter); iter; ++iter) { const Vec3d position = transformer.transform( positionHandle->get(*iter) + iter.getCoord().asVec3d()); targetHandle->set(*iter, newSampleWrapper.sample(position)); } };
207 Объявляет — LeafManagerT leafManager(mPoints.tree());
209 Если (mInterrupter)
209   Вызывает mInterrupter->start()
211 Вызывает leafManager.foreach(sampleLambda, mThreaded)
213 Если (mInterrupter)
213   Вызывает mInterrupter->end()
```

<a id="sym-1871318"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::PointDataSampler::doSample::__anon6a3ef6d30d02

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointSampleImpl.h, строка 189 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::PointDataSampler::doSample::__anon6a3ef6d30d02( LeafT& leaf, size_t )
```

Лямбда AST · строки 189–205

```
187 Захват лямбды — [targetIndex, &sampleWrapper, &transformer, &filter, &interrupter]
190 Операция — using TargetHandleT = AttributeWriteHandle<typename SamplerWrapperT::ValueType>;
192 Если (util::wasInterrupted(interrupter))
193   Вызывает thread::cancelGroupExecution()
194   Завершает вызов без значения
197 Объявляет — SamplerWrapperT newSampleWrapper(sampleWrapper);
198 Объявляет — auto positionHandle = AttributeHandle<Vec3f>::create(leaf.constAttributeArray("P"));
199 Объявляет — auto targetHandle = TargetHandleT::create(leaf.attributeArray(targetIndex));
200 Цикл — for (auto iter = leaf.beginIndexOn(filter); iter; ++iter)
201   Объявляет — const Vec3d position = transformer.transform( positionHandle->get(*iter) + iter.getCoord().asVec3d());
203   Вызывает targetHandle->set(*iter, newSampleWrapper.sample(position))
```

<a id="sym-1871319"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::PointDataSampler::resolveTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointSampleImpl.h, строка 217 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::PointDataSampler::resolveTransform(const SourceGridT & sourceGrid,const SamplerWrapperT & sampleWrapper,const Index targetIndex)
```

AST · строки 217–230

```
220 Объявляет — const auto& sourceTransform = sourceGrid.constTransform();
221 Объявляет — const auto& pointsTransform = mPoints.constTransform();
223 Если (sourceTransform == pointsTransform)
224   Объявляет — AlignedTransform transformer;
225   Вызывает doSample(sampleWrapper, targetIndex, transformer)
226 Иначе
227   Объявляет — NonAlignedTransform transformer(sourceTransform, pointsTransform);
228   Вызывает doSample(sampleWrapper, targetIndex, transformer)
```

<a id="sym-1871320"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::PointDataSampler::resolveStaggered

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointSampleImpl.h, строка 233 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::PointDataSampler::resolveStaggered(const SourceGridT & sourceGrid,const Index targetIndex)
```

AST · строки 233–246

```
235 Операция — using SamplerWrapperT = SamplerWrapper<TargetValueT, SourceGridT, tools::Sampler<Order, false>>;
236 Операция — using StaggeredSamplerWrapperT = SamplerWrapper<TargetValueT, SourceGridT, tools::Sampler<Order, true>>;
238 Операция — using SourceValueType = typename SourceGridT::ValueType;
239 Если (VecTraits<SourceValueType>::Size == 3 && sourceGrid.getGridClass() == GRID_STAGGERED)
240   Объявляет — StaggeredSamplerWrapperT sampleWrapper(sourceGrid, mSampler);
241   Вызывает resolveTransform(sourceGrid, sampleWrapper, targetIndex)
242 Иначе
243   Объявляет — SamplerWrapperT sampleWrapper(sourceGrid, mSampler);
244   Вызывает resolveTransform(sourceGrid, sampleWrapper, targetIndex)
```

<a id="sym-1871321"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::PointDataSampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointSampleImpl.h, строка 250 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::PointDataSampler::sample(const SourceGridT & sourceGrid,Index targetIndex)
```

AST · строки 250–263

```
252 Операция — using SourceValueType = typename SourceGridT::ValueType;
253 Объявляет — static const bool SourceIsMask = std::is_same<SourceValueType, bool>::value || std::is_same<SourceValueType, ValueMask>::value;
256 Если (SourceIsMask || mOrder == 0)
257   Вызывает resolveStaggered<SourceGridT, TargetValueT, 0>(sourceGrid, targetIndex)
258 Иначе
258   Если (mOrder == 1)
259     Вызывает resolveStaggered<SourceGridT, TargetValueT, 1>(sourceGrid, targetIndex)
260   Иначе
260     Если (mOrder == 2)
261       Вызывает resolveStaggered<SourceGridT, TargetValueT, 2>(sourceGrid, targetIndex)
```

<a id="sym-1871322"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::AppendAttributeOp::append

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointSampleImpl.h, строка 278 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::AppendAttributeOp::append(PointDataGridT & points,const Name & attribute)
```

AST · строки 278–281

```
280 Вызывает appendAttribute<ValueT>(points.tree(), attribute)
```

<a id="sym-1871323"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::AppendAttributeOp::append

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointSampleImpl.h, строка 287 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_sample_internal::AppendAttributeOp::append(PointDataGridT &,const Name &)
```

AST · строки 287–287

```
287 Пустое тело функции.
```

<a id="sym-1871324"></a>

## openvdb::OPENVDB_VERSION_NAME::points::SampleWithRounding::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointSampleImpl.h, строка 298 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::points::SampleWithRounding::sample(const AccessorT & accessor,const Vec3d & position) const
```

AST · строки 298–311

```
300 Объявляет — using namespace point_sample_internal;
301 Операция — using SourceValueT = typename AccessorT::ValueType;
302 Объявляет — static const bool staggered = SamplerTraits<SamplerT>::Staggered;
303 Объявляет — static const bool compatible = CompatibleTypes</*from=*/SourceValueT, /*to=*/ValueT>::value && (!staggered || (staggered && VecTraits<SourceValueT>::Size == 3));
305 Объявляет — static const bool round = std::is_floating_point<SourceValueT>::value && std::is_integral<ValueT>::value;
307 Объявляет — ValueT value;
308 Вызывает SampleWithRoundingOp<ValueT, SamplerT, AccessorT, round, compatible>::sample( value, accessor, position)
310 Возвращает value
```

<a id="sym-1871325"></a>

## openvdb::OPENVDB_VERSION_NAME::points::sampleGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointSampleImpl.h, строка 319 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::sampleGrid(size_t order,PointDataGridT & points,const SourceGridT & sourceGrid,const Name & targetAttribute,const FilterT & filter,const SamplerT & sampler,InterrupterT * const interrupter,const bool threaded)
```

AST · строки 319–414

```
328 Объявляет — using point_sample_internal::AppendAttributeOp;
329 Объявляет — using point_sample_internal::PointDataSampler;
332 Объявляет — Name attribute(targetAttribute);
333 Если (targetAttribute.empty())
334   Записывает в attribute значение sourceGrid.getName()
338 Если (attribute == "P")
339   Вызывает OPENVDB_THROW(RuntimeError, "Cannot sample onto the \"P\" attribute")
342 Объявляет — auto leaf = points.tree().cbeginLeaf();
343 Если (!leaf)
343   Завершает вызов без значения
345 Объявляет — PointDataSampler<PointDataGridT, SamplerT, FilterT, InterrupterT> pointDataSampler( order, points, sampler, filter, interrupter, threaded);
348 Объявляет — const auto& descriptor = leaf->attributeSet().descriptor();
349 Объявляет — size_t targetIndex = descriptor.find(attribute);
350 Объявляет — const bool attributeExists = targetIndex != AttributeSet::INVALID_POS;
352 Если (std::is_same<TargetValueT, DummySampleType>::value)
353   Если (!attributeExists)
355     Вызывает appendAttribute<typename SourceGridT::ValueType>(points.tree(), attribute)
356     Записывает в targetIndex значение leaf->attributeSet().descriptor().find(attribute)
357     Вызывает OPENVDB_ASSERT(targetIndex != AttributeSet::INVALID_POS)
360     Вызывает pointDataSampler.template sample<SourceGridT>(sourceGrid, Index(targetIndex))
361   Иначе
362     Объявляет — auto targetIdx = static_cast<Index>(targetIndex);
364     Объявляет — const Name& targetType = descriptor.valueType(targetIndex);
365     Если (targetType == typeNameAsString<Vec3f>())
366       Вызывает pointDataSampler.template sample<SourceGridT, Vec3f>(sourceGrid, targetIdx)
367     Иначе
367       Если (targetType == typeNameAsString<Vec3d>())
368         Вызывает pointDataSampler.template sample<SourceGridT, Vec3d>(sourceGrid, targetIdx)
369       Иначе
369         Если (targetType == typeNameAsString<Vec3i>())
370           Вызывает pointDataSampler.template sample<SourceGridT, Vec3i>(sourceGrid, targetIdx)
371         Иначе
371           Если (targetType == typeNameAsString<int8_t>())
372             Вызывает pointDataSampler.template sample<SourceGridT, int8_t>(sourceGrid, targetIdx)
373           Иначе
373             Если (targetType == typeNameAsString<int16_t>())
374               Вызывает pointDataSampler.template sample<SourceGridT, int16_t>(sourceGrid, targetIdx)
375             Иначе
375               Если (targetType == typeNameAsString<int32_t>())
376                 Вызывает pointDataSampler.template sample<SourceGridT, int32_t>(sourceGrid, targetIdx)
377               Иначе
377                 Если (targetType == typeNameAsString<int64_t>())
378                   Вызывает pointDataSampler.template sample<SourceGridT, int64_t>(sourceGrid, targetIdx)
379                 Иначе
379                   Если (targetType == typeNameAsString<float>())
380                     Вызывает pointDataSampler.template sample<SourceGridT, float>(sourceGrid, targetIdx)
381                   Иначе
381                     Если (targetType == typeNameAsString<double>())
382                       Вызывает pointDataSampler.template sample<SourceGridT, double>(sourceGrid, targetIdx)
383                     Иначе
383                       Если (targetType == typeNameAsString<bool>())
384                         Вызывает pointDataSampler.template sample<SourceGridT, bool>(sourceGrid, targetIdx)
385                       Иначе
386                         Объявляет — std::ostringstream ostr;
387                         Операция — ostr << "Cannot sample attribute of type - " << targetType
388                         Вызывает OPENVDB_THROW(TypeError, ostr.str())
391 Иначе
392   Если (!attributeExists)
395     Вызывает AppendAttributeOp<PointDataGridT, TargetValueT>::append(points, attribute)
396     Записывает в targetIndex значение leaf->attributeSet().descriptor().find(attribute)
397     Вызывает OPENVDB_ASSERT(targetIndex != AttributeSet::INVALID_POS)
399   Иначе
400     Объявляет — const Name targetType = typeNameAsString<TargetValueT>();
401     Объявляет — const Name attributeType = descriptor.valueType(targetIndex);
402     Если (targetType != attributeType)
403       Объявляет — std::ostringstream ostr;
404       Операция — ostr << "Requested attribute type " << targetType << " for sampling " << " does not match existing attribute type " << attributeType
406       Вызывает OPENVDB_THROW(TypeError, ostr.str())
411   Вызывает pointDataSampler.template sample<SourceGridT, TargetValueT>( sourceGrid, static_cast<Index>(targetIndex))
```

<a id="sym-1871326"></a>

## openvdb::OPENVDB_VERSION_NAME::points::pointSample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointSampleImpl.h, строка 417 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::pointSample(PointDataGridT & points,const SourceGridT & sourceGrid,const Name & targetAttribute,const FilterT & filter,InterrupterT * const interrupter)
```

AST · строки 417–425

```
423 Объявляет — SampleWithRounding sampler;
424 Вызывает sampleGrid(/*order=*/0, points, sourceGrid, targetAttribute, filter, sampler, interrupter)
```

<a id="sym-1871327"></a>

## openvdb::OPENVDB_VERSION_NAME::points::boxSample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointSampleImpl.h, строка 428 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::boxSample(PointDataGridT & points,const SourceGridT & sourceGrid,const Name & targetAttribute,const FilterT & filter,InterrupterT * const interrupter)
```

AST · строки 428–436

```
434 Объявляет — SampleWithRounding sampler;
435 Вызывает sampleGrid(/*order=*/1, points, sourceGrid, targetAttribute, filter, sampler, interrupter)
```

<a id="sym-1871328"></a>

## openvdb::OPENVDB_VERSION_NAME::points::quadraticSample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointSampleImpl.h, строка 439 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::quadraticSample(PointDataGridT & points,const SourceGridT & sourceGrid,const Name & targetAttribute,const FilterT & filter,InterrupterT * const interrupter)
```

AST · строки 439–447

```
445 Объявляет — SampleWithRounding sampler;
446 Вызывает sampleGrid(/*order=*/2, points, sourceGrid, targetAttribute, filter, sampler, interrupter)
```

<a id="sym-1871329"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_scatter_internal::initialisePointTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointScatterImpl.h, строка 27 · function

```
PointDataGridT::Ptr openvdb::OPENVDB_VERSION_NAME::points::point_scatter_internal::initialisePointTopology(const GridT & grid)
```

AST · строки 27–37

```
29 Объявляет — typename PointDataGridT::Ptr points(new PointDataGridT);
30 Вызывает points->setTransform(grid.transform().copy())
31 Вызывает points->topologyUnion(grid)
32 Если (points->tree().hasActiveTiles())
33   Вызывает points->tree().voxelizeActiveTiles()
36 Возвращает points
```

<a id="sym-1871330"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_scatter_internal::generatePositions

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointScatterImpl.h, строка 51 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_scatter_internal::generatePositions(LeafNodeT & leaf,const AttributeSet::Descriptor::Ptr & descriptor,const Index64 & count,const float spread,RandGenT & rand01)
```

AST · строки 51–76

```
57 Операция — using PositionTraits = VecTraits<PositionType>;
58 Операция — using ValueType = typename PositionTraits::ElementType;
59 Операция — using PositionWriteHandle = AttributeWriteHandle<PositionType, CodecT>;
61 Вызывает leaf.initializeAttributes(descriptor, static_cast<Index>(count))
65 Объявляет — auto& array = leaf.attributeArray(0);
66 Вызывает array.expand(/*fill*/false)
68 Объявляет — PositionWriteHandle pHandle(array, /*expand*/false);
69 Объявляет — PositionType P;
70 Цикл — for (Index64 index = 0; index < count; ++index)
71   Записывает в P[0] значение (spread * (rand01() - ValueType(0.5)))
72   Записывает в P[1] значение (spread * (rand01() - ValueType(0.5)))
73   Записывает в P[2] значение (spread * (rand01() - ValueType(0.5)))
74   Вызывает pHandle.set(static_cast<Index>(index), P)
```

<a id="sym-1871331"></a>

## openvdb::OPENVDB_VERSION_NAME::points::uniformPointScatter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointScatterImpl.h, строка 92 · function

```
PointDataGridT::Ptr openvdb::OPENVDB_VERSION_NAME::points::uniformPointScatter(const GridT & grid,const Index64 count,const unsigned int seed,const float spread,InterrupterT * interrupter)
```

AST · строки 92–251

```
98 Операция — using PositionType = typename PositionArrayT::ValueType;
99 Операция — using PositionTraits = VecTraits<PositionType>;
100 Операция — using ValueType = typename PositionTraits::ElementType;
101 Операция — using CodecType = typename PositionArrayT::Codec;
103 Операция — using RandomGenerator = math::Rand01<ValueType, RandGenT>;
105 Операция — using TreeType = typename PointDataGridT::TreeType;
106 Операция — using LeafNodeType = typename TreeType::LeafNodeType;
107 Операция — using LeafManagerT = tree::LeafManager<TreeType>;
109 Операция — struct Local { /// @brief Get the prefixed voxel counts for each leaf node with an /// additional value to represent the end voxel count. /// See also LeafManager::getPrefixSum() static void getPrefixSum(LeafManagerT& leafManager, std::vector<Index64>& offsets) { Index64 offset = 0; offsets.reserve(leafManager.leafCount() + 1); offsets.push_back(0); const auto leafRange = leafManager.leafRange(); for (auto leaf = leafRange.begin(); leaf; ++leaf) { offset += leaf->onVoxelCount(); offsets.push_back(offset); } } }
128 Операция — static_assert(PositionTraits::IsVec && PositionTraits::Size == 3, "Invalid Position Array type.");
131 Если (spread < 0.0f || spread > 1.0f)
132   Вызывает OPENVDB_THROW(ValueError, "Spread must be between 0 and 1.")
135 Если (interrupter)
135   Вызывает interrupter->start("Uniform scattering with fixed point count")
137 Объявляет — typename PointDataGridT::Ptr points = point_scatter_internal::initialisePointTopology<PointDataGridT>(grid);
139 Объявляет — TreeType& tree = points->tree();
140 Если (!tree.cbeginLeaf())
140   Возвращает points
142 Объявляет — LeafManagerT leafManager(tree);
143 Объявляет — const Index64 voxelCount = leafManager.activeLeafVoxelCount();
144 Вызывает OPENVDB_ASSERT(voxelCount != 0)
146 Объявляет — const double pointsPerVolume = double(count) / double(voxelCount);
147 Объявляет — const Index32 pointsPerVoxel = static_cast<Index32>(math::RoundDown(pointsPerVolume));
148 Объявляет — const Index64 remainder = count - (pointsPerVoxel * voxelCount);
150 Если (remainder == 0)
151   Возвращает denseUniformPointScatter< GridT, RandGenT, PositionArrayT, PointDataGridT, InterrupterT>( grid, float(pointsPerVoxel), seed, spread, interrupter)
156 Объявляет — std::vector<Index64> voxelOffsets, values;
157 Объявляет — std::thread worker(&Local::getPrefixSum, std::ref(leafManager), std::ref(voxelOffsets));
160 Объявляет — math::RandInt<Index64, RandGenT> gen(seed, 0, voxelCount-1);
161 Вызывает values.reserve(remainder)
162 Цикл — for (Index64 i = 0; i < remainder; ++i)
162   Вызывает values.emplace_back(gen())
165 Вызывает worker.join()
167 Если (util::wasInterrupted<InterrupterT>(interrupter))
168   Вызывает tree.clear()
169   Возвращает points
172 Вызывает tbb::parallel_sort(values.begin(), values.end())
173 Объявляет — const bool fractionalOnly(pointsPerVoxel == 0);
175 Вызывает leafManager.foreach([&voxelOffsets, &values, fractionalOnly] (LeafNodeType& leaf, const size_t idx) { const Index64 lowerOffset = voxelOffsets[idx]; // inclusive const Index64 upperOffset = voxelOffsets[idx + 1]; // exclusive OPENVDB_ASSERT(upperOffset > lowerOffset); const auto valuesEnd = values.end(); auto lower = std::lower_bound(values.begin(), valuesEnd, lowerOffset); auto* const data = leaf.buffer().data(); auto iter = leaf.beginValueOn(); Index32 currentOffset(0); bool addedPoints(!fractionalOnly); while (lower != valuesEnd) { const Index64 vId = *lower; if (vId >= upperOffset) break; const Index32 nextOffset = Index32(vId - lowerOffset); iter.increment(nextOffset - currentOffset); currentOffset = nextOffset; OPENVDB_ASSERT(iter); auto& value = data[iter.pos()]; value = value + 1; // no += operator support addedPoints = true; ++lower; } // deactivate this leaf if no points were added. This will speed up // the unthreaded rng if (!addedPoints) leaf.setValuesOff(); })
210 Вызывает voxelOffsets.clear()
211 Вызывает values.clear()
213 Если (fractionalOnly)
214   Вызывает tools::pruneInactive(tree)
215   Вызывает leafManager.rebuild()
218 Объявляет — const AttributeSet::Descriptor::Ptr descriptor = AttributeSet::Descriptor::create(PositionArrayT::attributeType());
220 Объявляет — RandomGenerator rand01(seed);
222 Объявляет — const auto leafRange = leafManager.leafRange();
223 Объявляет — auto leaf = leafRange.begin();
224 Цикл — for (; leaf; ++leaf)
225   Если (util::wasInterrupted<InterrupterT>(interrupter))
225     Выходит из ближайшего цикла или switch — break;
226   Объявляет — Index32 offset(0);
227   Цикл — for (auto iter = leaf->beginValueAll(); iter; ++iter)
228     Если (iter.isValueOn())
229       Объявляет — const Index32 value = Index32(pointsPerVolume + Index32(*iter));
230       Если (value == 0)
230         Вызывает leaf->setValueOff(iter.pos())
231       Иначе
231         Обновляет offset операцией += с value
234     Вызывает leaf->setOffsetOnly(iter.pos(), offset)
238   Вызывает OPENVDB_ASSERT(offset != 0)
239   Вызывает point_scatter_internal::generatePositions<PositionType, CodecType> (*leaf, descriptor, offset, spread, rand01)
244 Если (leaf)
245   Цикл — for (; leaf; ++leaf)
245     Вызывает leaf->setValuesOff()
246   Вызывает tools::pruneInactive(tree)
249 Если (interrupter)
249   Вызывает interrupter->end()
250 Возвращает points
```

<a id="sym-1871332"></a>

## openvdb::OPENVDB_VERSION_NAME::points::uniformPointScatter::Local::getPrefixSum

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointScatterImpl.h, строка 114 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::uniformPointScatter::Local::getPrefixSum(LeafManagerT & leafManager,std::vector<Index64> & offsets)
```

AST · строки 114–125

```
117 Объявляет — Index64 offset = 0;
118 Вызывает offsets.reserve(leafManager.leafCount() + 1)
119 Вызывает offsets.push_back(0)
120 Объявляет — const auto leafRange = leafManager.leafRange();
121 Цикл — for (auto leaf = leafRange.begin(); leaf; ++leaf)
122   Обновляет offset операцией += с leaf->onVoxelCount()
123   Вызывает offsets.push_back(offset)
```

<a id="sym-1871333"></a>

## openvdb::OPENVDB_VERSION_NAME::points::uniformPointScatter::__anon87a0c6670102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointScatterImpl.h, строка 177 · function

```
openvdb::OPENVDB_VERSION_NAME::points::uniformPointScatter::__anon87a0c6670102(LeafNodeType& leaf, const size_t idx)
```

Лямбда AST · строки 177–208

```
175 Захват лямбды — [&voxelOffsets, &values, fractionalOnly]
178 Объявляет — const Index64 lowerOffset = voxelOffsets[idx];
179 Объявляет — const Index64 upperOffset = voxelOffsets[idx + 1];
180 Вызывает OPENVDB_ASSERT(upperOffset > lowerOffset)
182 Объявляет — const auto valuesEnd = values.end();
183 Объявляет — auto lower = std::lower_bound(values.begin(), valuesEnd, lowerOffset);
185 Объявляет — auto* const data = leaf.buffer().data();
186 Объявляет — auto iter = leaf.beginValueOn();
188 Объявляет — Index32 currentOffset(0);
189 Объявляет — bool addedPoints(!fractionalOnly);
190 Цикл с условием — while (lower != valuesEnd)
191   Объявляет — const Index64 vId = *lower;
192   Если (vId >= upperOffset)
192     Выходит из ближайшего цикла или switch — break;
194   Объявляет — const Index32 nextOffset = Index32(vId - lowerOffset);
195   Вызывает iter.increment(nextOffset - currentOffset)
196   Записывает в currentOffset значение nextOffset
197   Вызывает OPENVDB_ASSERT(iter)
199   Объявляет — auto& value = data[iter.pos()];
200   Записывает в value значение value + 1
201   Записывает в addedPoints значение true
202   Операция — ++lower
207 Если (!addedPoints)
207   Вызывает leaf.setValuesOff()
```

<a id="sym-1871334"></a>

## openvdb::OPENVDB_VERSION_NAME::points::denseUniformPointScatter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointScatterImpl.h, строка 264 · function

```
PointDataGridT::Ptr openvdb::OPENVDB_VERSION_NAME::points::denseUniformPointScatter(const GridT & grid,const float pointsPerVoxel,const unsigned int seed,const float spread,InterrupterT * interrupter)
```

AST · строки 264–333

```
270 Операция — using PositionType = typename PositionArrayT::ValueType;
271 Операция — using PositionTraits = VecTraits<PositionType>;
272 Операция — using ValueType = typename PositionTraits::ElementType;
273 Операция — using CodecType = typename PositionArrayT::Codec;
275 Операция — using RandomGenerator = math::Rand01<ValueType, RandGenT>;
277 Операция — using TreeType = typename PointDataGridT::TreeType;
279 Операция — static_assert(PositionTraits::IsVec && PositionTraits::Size == 3, "Invalid Position Array type.");
282 Если (pointsPerVoxel < 0.0f)
283   Вызывает OPENVDB_THROW(ValueError, "Points per voxel must not be less than zero.")
286 Если (spread < 0.0f || spread > 1.0f)
287   Вызывает OPENVDB_THROW(ValueError, "Spread must be between 0 and 1.")
290 Если (interrupter)
290   Вызывает interrupter->start("Dense uniform scattering with fixed point count")
292 Объявляет — typename PointDataGridT::Ptr points = point_scatter_internal::initialisePointTopology<PointDataGridT>(grid);
294 Объявляет — TreeType& tree = points->tree();
295 Объявляет — auto leafIter = tree.beginLeaf();
296 Если (!leafIter)
296   Возвращает points
298 Объявляет — const Index32 pointsPerVoxelInt = math::Floor(pointsPerVoxel);
299 Объявляет — const double delta = pointsPerVoxel - float(pointsPerVoxelInt);
300 Объявляет — const bool fractional = !math::isApproxZero(delta, 1.0e-6);
301 Объявляет — const bool fractionalOnly = pointsPerVoxelInt == 0;
303 Объявляет — const AttributeSet::Descriptor::Ptr descriptor = AttributeSet::Descriptor::create(PositionArrayT::attributeType());
305 Объявляет — RandomGenerator rand01(seed);
307 Цикл — for (; leafIter; ++leafIter)
308   Если (util::wasInterrupted<InterrupterT>(interrupter))
308     Выходит из ближайшего цикла или switch — break;
309   Объявляет — Index32 offset(0);
310   Цикл — for (auto iter = leafIter->beginValueAll(); iter; ++iter)
311     Если (iter.isValueOn())
312       Обновляет offset операцией += с pointsPerVoxelInt
313       Если (fractional && rand01() < delta)
313         Операция — ++offset
314       Иначе
314         Если (fractionalOnly)
314           Вызывает leafIter->setValueOff(iter.pos())
317     Вызывает leafIter->setOffsetOnly(iter.pos(), offset)
320   Если (offset != 0)
321     Вызывает point_scatter_internal::generatePositions<PositionType, CodecType> (*leafIter, descriptor, offset, spread, rand01)
327 Объявляет — const bool prune(leafIter || fractionalOnly);
328 Цикл — for (; leafIter; ++leafIter)
328   Вызывает leafIter->setValuesOff()
330 Если (prune)
330   Вызывает tools::pruneInactive(tree)
331 Если (interrupter)
331   Вызывает interrupter->end()
332 Возвращает points
```

<a id="sym-1871335"></a>

## openvdb::OPENVDB_VERSION_NAME::points::nonUniformPointScatter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointScatterImpl.h, строка 346 · function

```
PointDataGridT::Ptr openvdb::OPENVDB_VERSION_NAME::points::nonUniformPointScatter(const GridT & grid,const float pointsPerVoxel,const unsigned int seed,const float spread,InterrupterT * interrupter)
```

AST · строки 346–416

```
352 Операция — using PositionType = typename PositionArrayT::ValueType;
353 Операция — using PositionTraits = VecTraits<PositionType>;
354 Операция — using ValueType = typename PositionTraits::ElementType;
355 Операция — using CodecType = typename PositionArrayT::Codec;
357 Операция — using RandomGenerator = math::Rand01<ValueType, RandGenT>;
359 Операция — using TreeType = typename PointDataGridT::TreeType;
361 Операция — static_assert(PositionTraits::IsVec && PositionTraits::Size == 3, "Invalid Position Array type.");
363 Операция — static_assert(std::is_arithmetic<typename GridT::ValueType>::value, "Scalar grid type required for weighted voxel scattering.");
366 Если (pointsPerVoxel < 0.0f)
367   Вызывает OPENVDB_THROW(ValueError, "Points per voxel must not be less than zero.")
370 Если (spread < 0.0f || spread > 1.0f)
371   Вызывает OPENVDB_THROW(ValueError, "Spread must be between 0 and 1.")
374 Если (interrupter)
374   Вызывает interrupter->start("Non-uniform scattering with local point density")
376 Объявляет — typename PointDataGridT::Ptr points = point_scatter_internal::initialisePointTopology<PointDataGridT>(grid);
378 Объявляет — TreeType& tree = points->tree();
379 Объявляет — auto leafIter = tree.beginLeaf();
380 Если (!leafIter)
380   Возвращает points
382 Объявляет — const AttributeSet::Descriptor::Ptr descriptor = AttributeSet::Descriptor::create(PositionArrayT::attributeType());
384 Объявляет — RandomGenerator rand01(seed);
385 Объявляет — const auto accessor = grid.getConstAccessor();
387 Цикл — for (; leafIter; ++leafIter)
388   Если (util::wasInterrupted<InterrupterT>(interrupter))
388     Выходит из ближайшего цикла или switch — break;
389   Объявляет — Index32 offset(0);
390   Цикл — for (auto iter = leafIter->beginValueAll(); iter; ++iter)
391     Если (iter.isValueOn())
392       Объявляет — double fractional = double(accessor.getValue(iter.getCoord())) * pointsPerVoxel;
394       Записывает в fractional значение std::max(0.0, fractional)
395       Объявляет — int count = int(fractional);
396       Если (rand01() < (fractional - double(count)))
396         Операция — ++count
397       Иначе
397         Если (count == 0)
397           Вызывает leafIter->setValueOff(iter.pos())
398       Обновляет offset операцией += с count
401     Вызывает leafIter->setOffsetOnly(iter.pos(), offset)
404   Если (offset != 0)
405     Вызывает point_scatter_internal::generatePositions<PositionType, CodecType> (*leafIter, descriptor, offset, spread, rand01)
411 Цикл — for (; leafIter; ++leafIter)
411   Вызывает leafIter->setValuesOff()
413 Вызывает tools::pruneInactive(points->tree())
414 Если (interrupter)
414   Вызывает interrupter->end()
415 Возвращает points
```

<a id="sym-1871336"></a>

## openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::ScalarMinMax::ScalarMinMax

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 28 · function

```
openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::ScalarMinMax::ScalarMinMax(const ValueT & init)
```

AST · строки 28–28

```
28 Инициализирует — : mMinMax(init, init)
28 Пустое тело функции.
```

<a id="sym-1871337"></a>

## openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::ScalarMinMax::ScalarMinMax

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 29 · function

```
openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::ScalarMinMax::ScalarMinMax(const ExtentT & init)
```

AST · строки 29–29

```
29 Инициализирует — : mMinMax(init)
29 Пустое тело функции.
```

<a id="sym-1871338"></a>

## openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::ScalarMinMax::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 30 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::ScalarMinMax::operator ()(const ValueT & b)
```

AST · строки 30–34

```
32 Записывает в mMinMax.first значение std::min(mMinMax.first, b)
33 Записывает в mMinMax.second значение std::max(mMinMax.second, b)
```

<a id="sym-1871339"></a>

## openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::ScalarMinMax::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 35 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::ScalarMinMax::operator ()(const ExtentT & b)
```

AST · строки 35–39

```
37 Записывает в mMinMax.first значение std::min(mMinMax.first, b.first)
38 Записывает в mMinMax.second значение std::max(mMinMax.second, b.second)
```

<a id="sym-1871340"></a>

## openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::ScalarMinMax::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 40 · function

```
const ExtentT & openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::ScalarMinMax::get() const
```

Границы Ctags · строки 40–40

```
40 Возвращает mMinMax
```

<a id="sym-1871341"></a>

## openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::MagnitudeExtent::MagnitudeExtent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 54 · function

```
openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::MagnitudeExtent::MagnitudeExtent(const VecT & init)
```

AST · строки 54–54

```
54 Инициализирует — : BaseT(init.lengthSqr())
54 Пустое тело функции.
```

<a id="sym-1871342"></a>

## openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::MagnitudeExtent::MagnitudeExtent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 55 · function

```
openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::MagnitudeExtent::MagnitudeExtent(const ExtentT & init)
```

AST · строки 55–55

```
55 Инициализирует — : BaseT(init)
55 Пустое тело функции.
```

<a id="sym-1871343"></a>

## openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::MagnitudeExtent::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 56 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::MagnitudeExtent::operator ()(const VecT & b)
```

AST с фрагментами · строки 56–56

```
56 Вызывает this->BaseT::operator()(b.lengthSqr()
```

<a id="sym-1871344"></a>

## openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::MagnitudeExtent::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 57 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::MagnitudeExtent::operator ()(const ExtentT & b)
```

AST с фрагментами · строки 57–57

```
57 Вызывает this->BaseT::operator()(b)
```

<a id="sym-1871345"></a>

## openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::MagnitudeExtent::MagnitudeExtent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 67 · function

```
openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::MagnitudeExtent::MagnitudeExtent(const VecT & init)
```

AST · строки 67–71

```
68 Инициализирует — : mLengths(), mMinMax(init, init)
69 Записывает в mLengths.first значение init.lengthSqr()
70 Записывает в mLengths.second значение mLengths.first
```

<a id="sym-1871346"></a>

## openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::MagnitudeExtent::MagnitudeExtent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 72 · function

```
openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::MagnitudeExtent::MagnitudeExtent(const ExtentT & init)
```

AST · строки 72–76

```
73 Инициализирует — : mLengths(), mMinMax(init)
74 Записывает в mLengths.first значение init.first.lengthSqr()
75 Записывает в mLengths.second значение init.second.lengthSqr()
```

<a id="sym-1871347"></a>

## openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::MagnitudeExtent::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 77 · function

```
const ExtentT & openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::MagnitudeExtent::get() const
```

Границы Ctags · строки 77–77

```
77 Возвращает mMinMax
```

<a id="sym-1871348"></a>

## openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::MagnitudeExtent::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 78 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::MagnitudeExtent::operator ()(const VecT & b)
```

AST · строки 78–89

```
80 Объявляет — const ElementT l = b.lengthSqr();
81 Если (l < mLengths.first)
82   Записывает в mLengths.first значение l
83   Записывает в mMinMax.first значение b
85 Иначе
85   Если (l > mLengths.second)
86     Записывает в mLengths.second значение l
87     Записывает в mMinMax.second значение b
```

<a id="sym-1871349"></a>

## openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::MagnitudeExtent::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 90 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::MagnitudeExtent::operator ()(const ExtentT & b)
```

AST · строки 90–102

```
92 Объявляет — ElementT l = b.first.lengthSqr();
93 Если (l < mLengths.first)
94   Записывает в mLengths.first значение l
95   Записывает в mMinMax.first значение b.first
97 Записывает в l значение b.second.lengthSqr()
98 Если (l > mLengths.second)
99   Записывает в mLengths.second значение l
100   Записывает в mMinMax.second значение b.second
```

<a id="sym-1871350"></a>

## openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::ComponentExtent::ComponentExtent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 115 · function

```
openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::ComponentExtent::ComponentExtent(const VecT & init)
```

AST · строки 115–115

```
115 Инициализирует — : mMinMax(init, init)
115 Пустое тело функции.
```

<a id="sym-1871351"></a>

## openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::ComponentExtent::ComponentExtent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 116 · function

```
openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::ComponentExtent::ComponentExtent(const ExtentT & init)
```

AST · строки 116–116

```
116 Инициализирует — : mMinMax(init)
116 Пустое тело функции.
```

<a id="sym-1871352"></a>

## openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::ComponentExtent::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 117 · function

```
const ExtentT & openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::ComponentExtent::get() const
```

Границы Ctags · строки 117–117

```
117 Возвращает mMinMax
```

<a id="sym-1871353"></a>

## openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::ComponentExtent::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 118 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::ComponentExtent::operator ()(const VecT & b)
```

AST · строки 118–122

```
120 Записывает в mMinMax.first значение math::minComponent(mMinMax.first, b)
121 Записывает в mMinMax.second значение math::maxComponent(mMinMax.second, b)
```

<a id="sym-1871354"></a>

## openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::ComponentExtent::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 123 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::ComponentExtent::operator ()(const ExtentT & b)
```

AST · строки 123–127

```
125 Записывает в mMinMax.first значение math::minComponent(mMinMax.first, b.first)
126 Записывает в mMinMax.second значение math::maxComponent(mMinMax.second, b.second)
```

<a id="sym-1871355"></a>

## openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::evalExtents

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 137 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::evalExtents(const PointDataTreeT & points,const std::string & attribute,typename ExtentOp::ExtentT & ext,const FilterT & filter,typename PointDataTreeT::template ValueConverter<typename ExtentOp::ExtentT::first_type>::Type * const minTree=nullptr,typename PointDataTreeT::template ValueConverter<typename ExtentOp::ExtentT::second_type>::Type * const maxTree=nullptr)
```

AST · строки 137–229

```
146 Операция — static_assert(std::is_base_of<TreeBase, PointDataTreeT>::value, "PointDataTreeT in instantiation of evalExtents is not an openvdb Tree type");
149 Операция — struct ResultType { typename ExtentOp::ExtentT ext; bool data = false; }
154 Объявляет — tree::LeafManager<const PointDataTreeT> manager(points);
155 Если (manager.leafCount() == 0)
155   Возвращает false
156 Объявляет — const size_t idx = manager.leaf(0).attributeSet().find(attribute);
157 Если (idx == AttributeSet::INVALID_POS)
157   Возвращает false
160 Объявляет — std::vector<std::unique_ptr<typename ExtentOp::ExtentT>> values;
161 Если (minTree || maxTree)
161   Вызывает values.resize(manager.leafCount())
163 Объявляет — const ResultType result = tbb::parallel_reduce(manager.leafRange(), ResultType(), [idx, &filter, &values] (const auto& range, ResultType in) -> ResultType { for (auto leaf = range.begin(); leaf; ++leaf) { AttributeHandle<ValueT, CodecT> handle(leaf->constAttributeArray(idx)); if (handle.size() == 0) continue; if (filter.state() == index::ALL) { const size_t size = handle.isUniform() ? 1 : handle.size(); ExtentOp op(handle.get(0)); for (size_t i = 1; i < size; ++i) { OPENVDB_ASSERT(i < size_t(std::numeric_limits<Index>::max())); op(handle.get(Index(i))); } if (!values.empty()) { values[leaf.pos()].reset(new typename ExtentOp::ExtentT(op.get())); } if (in.data) op(in.ext); in.data = true; in.ext = op.get(); } else { auto iter = leaf->beginIndexOn(filter); if (!iter) continue; ExtentOp op(handle.get(*iter)); ++iter; for (; iter; ++iter) op(handle.get(*iter)); if (!values.empty()) { values[leaf.pos()].reset(new typename ExtentOp::ExtentT(op.get())); } if (in.data) op(in.ext); in.data = true; in.ext = op.get(); } } return in; }, [](const ResultType& a, const ResultType& b) -> ResultType { if (!b.data) return a; if (!a.data) return b; ExtentOp op(a.ext); op(b.ext); ResultType t; t.ext = op.get(); t.data = true; return t; });
216 Если (minTree || maxTree)
217   Вызывает manager.foreach([minTree, maxTree, &values] (const auto& leaf, const size_t idx) { const auto& v = values[idx]; if (v == nullptr) return; const Coord& origin = leaf.origin(); if (minTree) minTree->addTile(1, origin, v->first, true); if (maxTree) maxTree->addTile(1, origin, v->second, true); }, false)
227 Если (result.data)
227   Записывает в ext значение result.ext
228 Возвращает result.data
```

<a id="sym-1871356"></a>

## openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::evalExtents::__anon4f9c079c0102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 167 · function

```
ResultType openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::evalExtents::__anon4f9c079c0102(const auto& range, ResultType in)
```

Лямбда AST · строки 167–201

```
165 Захват лямбды — [idx, &filter, &values]
168 Цикл — for (auto leaf = range.begin(); leaf; ++leaf)
169   Объявляет — AttributeHandle<ValueT, CodecT> handle(leaf->constAttributeArray(idx));
170   Если (handle.size() == 0)
170     Переходит к следующей итерации — continue;
171   Если (filter.state() == index::ALL)
172     Объявляет — const size_t size = handle.isUniform() ? 1 : handle.size();
173     Объявляет — ExtentOp op(handle.get(0));
174     Цикл — for (size_t i = 1; i < size; ++i)
175       Вызывает OPENVDB_ASSERT(i < size_t(std::numeric_limits<Index>::max()))
176       Вызывает op(handle.get(Index(i)))
178     Если (!values.empty())
179       Вызывает values[leaf.pos()].reset(new typename ExtentOp::ExtentT(op.get()))
181     Если (in.data)
181       Вызывает op(in.ext)
182     Записывает в in.data значение true
183     Записывает в in.ext значение op.get()
185   Иначе
186     Объявляет — auto iter = leaf->beginIndexOn(filter);
187     Если (!iter)
187       Переходит к следующей итерации — continue;
188     Объявляет — ExtentOp op(handle.get(*iter));
189     Операция — ++iter
190     Цикл — for (; iter; ++iter)
190       Вызывает op(handle.get(*iter))
191     Если (!values.empty())
192       Вызывает values[leaf.pos()].reset(new typename ExtentOp::ExtentT(op.get()))
194     Если (in.data)
194       Вызывает op(in.ext)
195     Записывает в in.data значение true
196     Записывает в in.ext значение op.get()
200 Возвращает in
```

<a id="sym-1871357"></a>

## openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::evalExtents::__anon4f9c079c0202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 202 · function

```
ResultType openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::evalExtents::__anon4f9c079c0202(const ResultType& a, const ResultType& b)
```

Лямбда AST · строки 202–210

```
202 Захват лямбды — []
203 Если (!b.data)
203   Возвращает a
204 Если (!a.data)
204   Возвращает b
205 Объявляет — ExtentOp op(a.ext);
205 Вызывает op(b.ext)
206 Объявляет — ResultType t;
207 Записывает в t.ext значение op.get()
208 Записывает в t.data значение true
209 Возвращает t
```

<a id="sym-1871358"></a>

## openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::evalExtents::__anon4f9c079c0302

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 218 · function

```
openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::evalExtents::__anon4f9c079c0302(const auto& leaf, const size_t idx)
```

Лямбда AST · строки 218–224

```
217 Захват лямбды — [minTree, maxTree, &values]
219 Объявляет — const auto& v = values[idx];
220 Если (v == nullptr)
220   Завершает вызов без значения
221 Объявляет — const Coord& origin = leaf.origin();
222 Если (minTree)
222   Вызывает minTree->addTile(1, origin, v->first, true)
223 Если (maxTree)
223   Вызывает maxTree->addTile(1, origin, v->second, true)
```

<a id="sym-1871359"></a>

## openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::evalExtents

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 236 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::evalExtents(const PointDataTreeT & points,const std::string & attribute,ValueT & min,ValueT & max,const FilterT & filter,typename PointDataTreeT::template ValueConverter<ValueT>::Type * minTree,typename PointDataTreeT::template ValueConverter<ValueT>::Type * maxTree)
```

AST · строки 236–250

```
244 Объявляет — typename ComponentExtent<ValueT>::ExtentT ext;
245 Объявляет — const bool s = evalExtents<ValueT, CodecT, FilterT, ComponentExtent<ValueT>, PointDataTreeT> (points, attribute, ext, filter, minTree, maxTree);
248 Если (s)
248   Операция — min = ext.first, max = ext.second
249 Возвращает s
```

<a id="sym-1871360"></a>

## openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::evalExtents

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 257 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::statistics_internal::evalExtents(const PointDataTreeT & points,const std::string & attribute,ValueT & min,ValueT & max,const FilterT & filter,typename PointDataTreeT::template ValueConverter<ValueT>::Type * minTree,typename PointDataTreeT::template ValueConverter<ValueT>::Type * maxTree)
```

AST · строки 257–271

```
265 Объявляет — typename ScalarMinMax<ValueT>::ExtentT ext;
266 Объявляет — const bool s = evalExtents<ValueT, CodecT, FilterT, ScalarMinMax<ValueT>, PointDataTreeT> (points, attribute, ext, filter, minTree, maxTree);
269 Если (s)
269   Операция — min = ext.first, max = ext.second
270 Возвращает s
```

<a id="sym-1871361"></a>

## openvdb::OPENVDB_VERSION_NAME::points::evalMinMax

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 281 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::evalMinMax(const PointDataTreeT & points,const std::string & attribute,ValueT & min,ValueT & max,const FilterT & filter,typename PointDataTreeT::template ValueConverter<ValueT>::Type * minTree,typename PointDataTreeT::template ValueConverter<ValueT>::Type * maxTree)
```

AST · строки 281–291

```
289 Возвращает statistics_internal::evalExtents<ValueT, CodecT, FilterT, PointDataTreeT> (points, attribute, min, max, filter, minTree, maxTree)
```

<a id="sym-1871362"></a>

## openvdb::OPENVDB_VERSION_NAME::points::evalAverage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 298 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::evalAverage(const PointDataTreeT & points,const std::string & attribute,typename ConvertElementType<ValueT,double>::Type & average,const FilterT & filter,typename PointDataTreeT::template ValueConverter<ResultTreeT>::Type * averageTree)
```

AST · строки 298–402

```
304 Операция — using ResultT = typename ConvertElementType<ValueT, double>::Type;
306 Операция — struct Sample { Sample(const ResultT& _avg, size_t _size) : avg(_avg), size(_size) {} void add(const ResultT& val) { ++size; const ResultT delta = val - avg; avg = avg + (delta / static_cast<double>(size)); } void add(const Sample& other) { OPENVDB_ASSERT(other.size > 0); const double denom = 1.0 / static_cast<double>(size + other.size); const ResultT delta = other.avg - avg; avg = avg + (denom * delta * static_cast<double>(other.size)); size += other.size; } ResultT avg; size_t size; }
329 Операция — static_assert(std::is_base_of<TreeBase, PointDataTreeT>::value, "PointDataTreeT in instantiation of evalAverage is not an openvdb Tree type");
331 Операция — static_assert(std::is_constructible<ResultT, ValueT>::value, "Target value in points::evalAverage is not constructible from the source value type.");
334 Объявляет — tree::LeafManager<const PointDataTreeT> manager(points);
335 Если (manager.leafCount() == 0)
335   Возвращает false
336 Объявляет — const size_t idx = manager.leaf(0).attributeSet().find(attribute);
337 Если (idx == AttributeSet::INVALID_POS)
337   Возвращает false
339 Объявляет — std::vector<std::unique_ptr<Sample>> values;
340 Вызывает values.resize(manager.leafCount())
341 Вызывает tbb::parallel_for(manager.leafRange(), [idx, &filter, &values] (const auto& range) { for (auto leaf = range.begin(); leaf; ++leaf) { AttributeHandle<ValueT, CodecT> handle(leaf->constAttributeArray(idx)); size_t size = handle.size(); if (size == 0) continue; if (filter.state() == index::ALL) { std::unique_ptr<Sample> S(new Sample(ResultT(handle.get(0)), 1)); if (handle.isUniform()) { S->avg = S->avg / static_cast<double>(size); S->size = size; } else { for (size_t i = 1; i < size; ++i) { OPENVDB_ASSERT(i < size_t(std::numeric_limits<Index>::max())); S->add(ResultT(handle.get(Index(i)))); } } values[leaf.pos()] = std::move(S); } else { auto iter = leaf->beginIndexOn(filter); if (!iter) continue; std::unique_ptr<Sample> S(new Sample(ResultT(handle.get(*iter)), 1)); ++iter; for (; iter; ++iter, ++size) { S->add(ResultT(handle.get(*iter))); } values[leaf.pos()] = std::move(S); } } })
374 Объявляет — auto iter = values.cbegin();
375 Цикл с условием — while (iter != values.cend() && !(*iter))
375   Операция — ++iter
376 Если (iter == values.cend())
376   Возвращает false
377 Вызывает OPENVDB_ASSERT(*iter)
380 Объявляет — Sample S = **iter;
381 Операция — ++iter
382 Цикл — for (; iter != values.cend(); ++iter)
383   Если (*iter)
383     Вызывает S.add(**iter)
385 Записывает в average значение S.avg
391 Если (averageTree)
392   Вызывает manager.foreach([averageTree, &values] (const auto& leaf, const size_t idx) { const auto& S = values[idx]; if (S == nullptr) return; const Coord& origin = leaf.origin(); averageTree->addTile(1, origin, S->avg, true); }, false)
401 Возвращает true
```

<a id="sym-1871363"></a>

## openvdb::OPENVDB_VERSION_NAME::points::evalAverage::Sample::Sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 308 · function

```
openvdb::OPENVDB_VERSION_NAME::points::evalAverage::Sample::Sample(const ResultT & _avg,size_t _size)
```

AST · строки 308–308

```
308 Инициализирует — : avg(_avg), size(_size)
308 Пустое тело функции.
```

<a id="sym-1871364"></a>

## openvdb::OPENVDB_VERSION_NAME::points::evalAverage::Sample::add

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 310 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::evalAverage::Sample::add(const ResultT & val)
```

AST · строки 310–315

```
312 Операция — ++size
313 Объявляет — const ResultT delta = val - avg;
314 Записывает в avg значение avg + (delta / static_cast<double>(size))
```

<a id="sym-1871365"></a>

## openvdb::OPENVDB_VERSION_NAME::points::evalAverage::Sample::add

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 317 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::evalAverage::Sample::add(const Sample & other)
```

AST · строки 317–324

```
319 Вызывает OPENVDB_ASSERT(other.size > 0)
320 Объявляет — const double denom = 1.0 / static_cast<double>(size + other.size);
321 Объявляет — const ResultT delta = other.avg - avg;
322 Записывает в avg значение avg + (denom * delta * static_cast<double>(other.size))
323 Обновляет size операцией += с other.size
```

<a id="sym-1871366"></a>

## openvdb::OPENVDB_VERSION_NAME::points::evalAverage::__anon4f9c079c0402

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 342 · function

```
openvdb::OPENVDB_VERSION_NAME::points::evalAverage::__anon4f9c079c0402(const auto& range)
```

Лямбда AST · строки 342–372

```
342 Захват лямбды — [idx, &filter, &values]
343 Цикл — for (auto leaf = range.begin(); leaf; ++leaf)
344   Объявляет — AttributeHandle<ValueT, CodecT> handle(leaf->constAttributeArray(idx));
345   Объявляет — size_t size = handle.size();
346   Если (size == 0)
346     Переходит к следующей итерации — continue;
347   Если (filter.state() == index::ALL)
348     Объявляет — std::unique_ptr<Sample> S(new Sample(ResultT(handle.get(0)), 1));
349     Если (handle.isUniform())
350       Записывает в S->avg значение S->avg / static_cast<double>(size)
351       Записывает в S->size значение size
353     Иначе
354       Цикл — for (size_t i = 1; i < size; ++i)
355         Вызывает OPENVDB_ASSERT(i < size_t(std::numeric_limits<Index>::max()))
356         Вызывает S->add(ResultT(handle.get(Index(i))))
359     Записывает в values[leaf.pos()] значение std::move(S)
361   Иначе
362     Объявляет — auto iter = leaf->beginIndexOn(filter);
363     Если (!iter)
363       Переходит к следующей итерации — continue;
364     Объявляет — std::unique_ptr<Sample> S(new Sample(ResultT(handle.get(*iter)), 1));
365     Операция — ++iter
366     Цикл — for (; iter; ++iter, ++size)
367       Вызывает S->add(ResultT(handle.get(*iter)))
369     Записывает в values[leaf.pos()] значение std::move(S)
```

<a id="sym-1871367"></a>

## openvdb::OPENVDB_VERSION_NAME::points::evalAverage::__anon4f9c079c0502

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 393 · function

```
openvdb::OPENVDB_VERSION_NAME::points::evalAverage::__anon4f9c079c0502(const auto& leaf, const size_t idx)
```

Лямбда AST · строки 393–398

```
392 Захват лямбды — [averageTree, &values]
394 Объявляет — const auto& S = values[idx];
395 Если (S == nullptr)
395   Завершает вызов без значения
396 Объявляет — const Coord& origin = leaf.origin();
397 Вызывает averageTree->addTile(1, origin, S->avg, true)
```

<a id="sym-1871368"></a>

## openvdb::OPENVDB_VERSION_NAME::points::accumulate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 409 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::accumulate(const PointDataTreeT & points,const std::string & attribute,typename PromoteType<ValueT>::Highest & total,const FilterT & filter,typename PointDataTreeT::template ValueConverter<ResultTreeT>::Type * totalTree)
```

AST · строки 409–491

```
415 Операция — using ResultT = typename PromoteType<ValueT>::Highest;
416 Операция — using ElementT = typename ValueTraits<ResultT>::ElementType;
418 Операция — static_assert(std::is_base_of<TreeBase, PointDataTreeT>::value, "PointDataTreeT in instantiation of accumulate is not an openvdb Tree type");
420 Операция — static_assert(std::is_constructible<ResultT, ValueT>::value, "Target value in points::accumulate is not constructible from the source value type.");
423 Объявляет — tree::LeafManager<const PointDataTreeT> manager(points);
424 Если (manager.leafCount() == 0)
424   Возвращает false
425 Объявляет — const size_t idx = manager.leaf(0).attributeSet().find(attribute);
426 Если (idx == AttributeSet::INVALID_POS)
426   Возвращает false
428 Объявляет — std::vector<std::unique_ptr<ResultT>> values;
429 Вызывает values.resize(manager.leafCount())
430 Вызывает tbb::parallel_for(manager.leafRange(), [idx, &filter, &values](const auto& range) { for (auto leaf = range.begin(); leaf; ++leaf) { AttributeHandle<ValueT, CodecT> handle(leaf->constAttributeArray(idx)); if (handle.size() == 0) continue; if (filter.state() == index::ALL) { const size_t size = handle.isUniform() ? 1 : handle.size(); auto total = ResultT(handle.get(0)); for (size_t i = 1; i < size; ++i) { OPENVDB_ASSERT(i < size_t(std::numeric_limits<Index>::max())); total += ResultT(handle.get(Index(i))); } values[leaf.pos()].reset(new ResultT(total)); } else { auto iter = leaf->beginIndexOn(filter); if (!iter) continue; auto total = ResultT(handle.get(*iter)); ++iter; for (; iter; ++iter) total += ResultT(handle.get(*iter)); values[leaf.pos()].reset(new ResultT(total)); } } })
455 Объявляет — auto iter = values.cbegin();
456 Цикл с условием — while (iter != values.cend() && !(*iter))
456   Операция — ++iter
457 Если (iter == values.cend())
457   Возвращает false
458 Вызывает OPENVDB_ASSERT(*iter)
459 Записывает в total значение **iter
459 Операция — ++iter
461 Если (std::is_integral<ElementT>::value)
462   Операция — using RangeT = tbb::blocked_range<const std::unique_ptr<ResultT>*>;
464   Записывает в total значение tbb::parallel_reduce(RangeT(&(*iter), (&values.back())+1, 32), total, [](const RangeT& range, ResultT p) -> ResultT { for (const auto& r : range) if (r) p += *r; return p; }, std::plus<ResultT>())
470 Иначе
471   Цикл — for (; iter != values.cend(); ++iter)
472     Если (*iter)
472       Обновляет total операцией += с (**iter)
480 Если (totalTree)
481   Вызывает manager.foreach([totalTree, &values] (const auto& leaf, const size_t idx) { const auto& v = values[idx]; if (v == nullptr) return; const Coord& origin = leaf.origin(); totalTree->addTile(1, origin, *v, true); }, false)
490 Возвращает true
```

<a id="sym-1871369"></a>

## openvdb::OPENVDB_VERSION_NAME::points::accumulate::__anon4f9c079c0602

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 431 · function

```
openvdb::OPENVDB_VERSION_NAME::points::accumulate::__anon4f9c079c0602(const auto& range)
```

Лямбда AST · строки 431–453

```
431 Захват лямбды — [idx, &filter, &values]
432 Цикл — for (auto leaf = range.begin(); leaf; ++leaf)
433   Объявляет — AttributeHandle<ValueT, CodecT> handle(leaf->constAttributeArray(idx));
434   Если (handle.size() == 0)
434     Переходит к следующей итерации — continue;
435   Если (filter.state() == index::ALL)
436     Объявляет — const size_t size = handle.isUniform() ? 1 : handle.size();
437     Объявляет — auto total = ResultT(handle.get(0));
438     Цикл — for (size_t i = 1; i < size; ++i)
439       Вызывает OPENVDB_ASSERT(i < size_t(std::numeric_limits<Index>::max()))
440       Обновляет total операцией += с ResultT(handle.get(Index(i)))
442     Вызывает values[leaf.pos()].reset(new ResultT(total))
444   Иначе
445     Объявляет — auto iter = leaf->beginIndexOn(filter);
446     Если (!iter)
446       Переходит к следующей итерации — continue;
447     Объявляет — auto total = ResultT(handle.get(*iter));
448     Операция — ++iter
449     Цикл — for (; iter; ++iter)
449       Обновляет total операцией += с ResultT(handle.get(*iter))
450     Вызывает values[leaf.pos()].reset(new ResultT(total))
```

<a id="sym-1871370"></a>

## openvdb::OPENVDB_VERSION_NAME::points::accumulate::__anon4f9c079c0702

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 465 · function

```
ResultT openvdb::OPENVDB_VERSION_NAME::points::accumulate::__anon4f9c079c0702(const RangeT& range, ResultT p)
```

Лямбда AST · строки 465–468

```
465 Захват лямбды — []
466 Перебор — for (const auto& r : range)
466   Если (r)
466     Обновляет p операцией += с *r
467 Возвращает p
```

<a id="sym-1871371"></a>

## openvdb::OPENVDB_VERSION_NAME::points::accumulate::__anon4f9c079c0802

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 482 · function

```
openvdb::OPENVDB_VERSION_NAME::points::accumulate::__anon4f9c079c0802(const auto& leaf, const size_t idx)
```

Лямбда AST · строки 482–487

```
481 Захват лямбды — [totalTree, &values]
483 Объявляет — const auto& v = values[idx];
484 Если (v == nullptr)
484   Завершает вызов без значения
485 Объявляет — const Coord& origin = leaf.origin();
486 Вызывает totalTree->addTile(1, origin, *v, true)
```

<a id="sym-1871372"></a>

## openvdb::OPENVDB_VERSION_NAME::points::evalMinMax

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 498 · function

```
std::pair<ValueT,ValueT> openvdb::OPENVDB_VERSION_NAME::points::evalMinMax(const PointDataTreeT & points,const std::string & attribute,const FilterT & filter)
```

AST · строки 498–508

```
502 Объявляет — std::pair<ValueT, ValueT> results { zeroVal<ValueT>(), zeroVal<ValueT>() };
505 Вызывает evalMinMax<ValueT, CodecT, FilterT, PointDataTreeT> (points, attribute, results.first, results.second, filter)
507 Возвращает results
```

<a id="sym-1871373"></a>

## openvdb::OPENVDB_VERSION_NAME::points::evalAverage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 515 · function

```
ConvertElementType<ValueT,double>::Type openvdb::OPENVDB_VERSION_NAME::points::evalAverage(const PointDataTreeT & points,const std::string & attribute,const FilterT & filter)
```

AST · строки 515–523

```
519 Операция — using ConvertedT = typename ConvertElementType<ValueT, double>::Type;
520 Объявляет — ConvertedT result = zeroVal<ConvertedT>();
521 Вызывает evalAverage<ValueT, CodecT, FilterT, PointDataTreeT>(points, attribute, result, filter)
522 Возвращает result
```

<a id="sym-1871374"></a>

## openvdb::OPENVDB_VERSION_NAME::points::accumulate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointStatisticsImpl.h, строка 530 · function

```
PromoteType<ValueT>::Highest openvdb::OPENVDB_VERSION_NAME::points::accumulate(const PointDataTreeT & points,const std::string & attribute,const FilterT & filter)
```

AST · строки 530–538

```
534 Операция — using PromotedT = typename PromoteType<ValueT>::Highest;
535 Объявляет — PromotedT result = zeroVal<PromotedT>();
536 Вызывает accumulate<ValueT, CodecT, FilterT, PointDataTreeT>(points, attribute, result, filter)
537 Возвращает result
```

<a id="sym-1871375"></a>

## openvdb::OPENVDB_VERSION_NAME::thread::cancelGroupExecution

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/thread/Threading.h, строка 33 · function

```
OPENVDB_UBSAN_SUPPRESS ("vptr")bool openvdb::OPENVDB_VERSION_NAME::thread::cancelGroupExecution()
```

AST · строки 33–43

```
37 Ветка препроцессора — #if TBB_INTERFACE_VERSION >= 12002
38   Объявляет — auto ctx = tbb::task::current_context();
39   Возвращает ctx ? ctx->cancel_group_execution() : false
40   Ветка препроцессора — #else
41     Возвращает tbb::task::self().cancel_group_execution()
```

<a id="sym-1871376"></a>

## openvdb::OPENVDB_VERSION_NAME::thread::isGroupExecutionCancelled

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/thread/Threading.h, строка 46 · function

```
OPENVDB_UBSAN_SUPPRESS ("vptr")bool openvdb::OPENVDB_VERSION_NAME::thread::isGroupExecutionCancelled()
```

AST · строки 46–56

```
50 Ветка препроцессора — #if TBB_INTERFACE_VERSION >= 12002
51   Объявляет — auto ctx = tbb::task::current_context();
52   Возвращает ctx ? ctx->is_group_execution_cancelled() : false
53   Ветка препроцессора — #else
54     Возвращает tbb::task::self().is_cancelled()
```

<a id="sym-1871377"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::activate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Activate.h, строка 30 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::activate(GridOrTree &,const typename GridOrTree::ValueType & value,const typename GridOrTree::ValueType & tolerance=zeroVal<typename GridOrTree::ValueType> (),const bool threaded=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871389)

Комментарий исходника

```
@brief Mark as active any inactive tiles or voxels in the given grid or tree
whose values are equal to @a value (optionally to within the given @a tolerance).
```

<a id="sym-1871378"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::deactivate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Activate.h, строка 41 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::deactivate(GridOrTree &,const typename GridOrTree::ValueType & value,const typename GridOrTree::ValueType & tolerance=zeroVal<typename GridOrTree::ValueType> (),const bool threaded=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871390)

Комментарий исходника

```
@brief Mark as inactive any active tiles or voxels in the given grid or tree
whose values are equal to @a value (optionally to within the given @a tolerance).
```

<a id="sym-1871379"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::activate_internal::ActivateOp::ActivateOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Activate.h, строка 64 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::activate_internal::ActivateOp::ActivateOp(const ValueT & value,const ValueT & tolerance=zeroVal<ValueT> ())
```

AST · строки 64–67

```
66 Инициализирует — : mValue(value) , mTolerance(tolerance)
67 Пустое тело функции.
```

<a id="sym-1871380"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::activate_internal::ActivateOp::check

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Activate.h, строка 69 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::activate_internal::ActivateOp::check(const ValueT & value) const
```

AST · строки 69–74

```
72 Если (IgnoreTolerance)
72   Возвращает value == mValue
73 Возвращает math::isApproxEqual(value, mValue, mTolerance)
```

<a id="sym-1871381"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::activate_internal::ActivateOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Activate.h, строка 76 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::activate_internal::ActivateOp::operator ()(RootT & root,size_t) const
```

AST · строки 76–82

```
78 Цикл — for (auto it = root.beginValueOff(); it; ++it)
79   Если (check(*it))
79     Вызывает it.setValueOn(/*on=*/true)
81 Возвращает true
```

<a id="sym-1871382"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::activate_internal::ActivateOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Activate.h, строка 85 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::activate_internal::ActivateOp::operator ()(NodeT & node,size_t) const
```

AST · строки 85–99

```
88 Если (!node.isValueMaskOn())
89   Цикл — for (auto it = node.beginValueOff(); it; ++it)
93     Если (node.isChildMaskOn(it.pos()))
93       Переходит к следующей итерации — continue;
94     Если (check(*it))
94       Вызывает it.setValueOn(/*on=*/true)
98 Возвращает !node.isChildMaskOff()
```

<a id="sym-1871383"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::activate_internal::ActivateOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Activate.h, строка 101 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::activate_internal::ActivateOp::operator ()(LeafT & leaf,size_t) const
```

AST · строки 101–109

```
104 Если (leaf.isValueMaskOn())
104   Возвращает true
105 Цикл — for (auto it = leaf.beginValueOff(); it; ++it)
106   Если (check(*it))
106     Вызывает it.setValueOn(/*on=*/true)
108 Возвращает true
```

<a id="sym-1871384"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::activate_internal::DeactivateOp::DeactivateOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Activate.h, строка 124 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::activate_internal::DeactivateOp::DeactivateOp(const ValueT & value,const ValueT & tolerance=zeroVal<ValueT> ())
```

AST · строки 124–127

```
126 Инициализирует — : mValue(value) , mTolerance(tolerance)
127 Пустое тело функции.
```

<a id="sym-1871385"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::activate_internal::DeactivateOp::check

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Activate.h, строка 129 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::activate_internal::DeactivateOp::check(const ValueT & value) const
```

AST · строки 129–132

```
130 Если (IgnoreTolerance)
130   Возвращает value == mValue
131 Возвращает math::isApproxEqual(value, mValue, mTolerance)
```

<a id="sym-1871386"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::activate_internal::DeactivateOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Activate.h, строка 134 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::activate_internal::DeactivateOp::operator ()(RootT & root,size_t) const
```

AST · строки 134–140

```
136 Цикл — for (auto it = root.beginValueOn(); it; ++it)
137   Если (check(*it))
137     Вызывает it.setValueOn(/*on=*/false)
139 Возвращает true
```

<a id="sym-1871387"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::activate_internal::DeactivateOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Activate.h, строка 143 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::activate_internal::DeactivateOp::operator ()(NodeT & node,size_t) const
```

AST · строки 143–153

```
146 Если (!node.isValueMaskOff())
147   Цикл — for (auto it = node.beginValueOn(); it; ++it)
148     Если (check(*it))
148       Вызывает it.setValueOn(/*on=*/false)
152 Возвращает !node.isChildMaskOff()
```

<a id="sym-1871388"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::activate_internal::DeactivateOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Activate.h, строка 155 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::activate_internal::DeactivateOp::operator ()(LeafT & leaf,size_t) const
```

AST · строки 155–163

```
158 Если (leaf.isValueMaskOff())
158   Возвращает true
159 Цикл — for (auto it = leaf.beginValueOn(); it; ++it)
160   Если (check(*it))
160     Вызывает it.setValueOn(/*on=*/false)
162 Возвращает true
```

<a id="sym-1871389"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::activate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Activate.h, строка 179 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::activate(GridOrTree & gridOrTree,const typename GridOrTree::ValueType & value,const typename GridOrTree::ValueType & tolerance,const bool threaded)
```

AST · строки 179–199

```
184 Операция — using Adapter = TreeAdapter<GridOrTree>;
185 Операция — using TreeType = typename Adapter::TreeType;
186 Операция — using ValueType = typename TreeType::ValueType;
188 Объявляет — TreeType& tree = Adapter::tree(gridOrTree);
190 Объявляет — tree::DynamicNodeManager<TreeType> nodeManager(tree);
192 Если (tolerance == zeroVal<ValueType>())
193   Объявляет — activate_internal::ActivateOp<TreeType, /*IgnoreTolerance=*/true> op(value);
194   Вызывает nodeManager.foreachTopDown(op, threaded)
195 Иначе
196   Объявляет — activate_internal::ActivateOp<TreeType> op(value, tolerance);
197   Вызывает nodeManager.foreachTopDown(op, threaded)
```

<a id="sym-1871390"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::deactivate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Activate.h, строка 203 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::deactivate(GridOrTree & gridOrTree,const typename GridOrTree::ValueType & value,const typename GridOrTree::ValueType & tolerance,const bool threaded)
```

AST · строки 203–223

```
208 Операция — using Adapter = TreeAdapter<GridOrTree>;
209 Операция — using TreeType = typename Adapter::TreeType;
210 Операция — using ValueType = typename TreeType::ValueType;
212 Объявляет — TreeType& tree = Adapter::tree(gridOrTree);
214 Объявляет — tree::DynamicNodeManager<TreeType> nodeManager(tree);
216 Если (tolerance == zeroVal<ValueType>())
217   Объявляет — activate_internal::DeactivateOp<TreeType, /*IgnoreTolerance=*/true> op(value);
218   Вызывает nodeManager.foreachTopDown(op, threaded)
219 Иначе
220   Объявляет — activate_internal::DeactivateOp<TreeType> op(value, tolerance);
221   Вызывает nodeManager.foreachTopDown(op, threaded)
```

<a id="sym-1871391"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::changeBackground

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ChangeBackground.h, строка 38 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::changeBackground(TreeOrLeafManagerT & tree,const typename TreeOrLeafManagerT::ValueType & background,bool threaded=true,size_t grainSize=32)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871404)

<a id="sym-1871392"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::changeLevelSetBackground

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ChangeBackground.h, строка 64 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::changeLevelSetBackground(TreeOrLeafManagerT & tree,const typename TreeOrLeafManagerT::ValueType & halfWidth,bool threaded=true,size_t grainSize=32)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871406)

<a id="sym-1871393"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::changeAsymmetricLevelSetBackground

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ChangeBackground.h, строка 92 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::changeAsymmetricLevelSetBackground(TreeOrLeafManagerT & tree,const typename TreeOrLeafManagerT::ValueType & outsideWidth,const typename TreeOrLeafManagerT::ValueType & insideWidth,bool threaded=true,size_t grainSize=32)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871405)

<a id="sym-1871394"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ChangeBackgroundOp::ChangeBackgroundOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ChangeBackground.h, строка 113 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ChangeBackgroundOp::ChangeBackgroundOp(const TreeOrLeafManagerT & tree,const ValueT & newValue)
```

AST · строки 113–117

```
114 Инициализирует — : mOldValue(tree.root().background()) , mNewValue(newValue)
116 Пустое тело функции.
```

<a id="sym-1871395"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ChangeBackgroundOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ChangeBackground.h, строка 118 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ChangeBackgroundOp::operator ()(RootT & root) const
```

AST · строки 118–122

```
120 Цикл — for (typename RootT::ValueOffIter it = root.beginValueOff(); it; ++it)
120   Вызывает this->set(it)
121 Вызывает root.setBackground(mNewValue, false)
```

<a id="sym-1871396"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ChangeBackgroundOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ChangeBackground.h, строка 123 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ChangeBackgroundOp::operator ()(LeafT & node) const
```

AST · строки 123–126

```
125 Цикл — for (typename LeafT::ValueOffIter it = node.beginValueOff(); it; ++it)
125   Вызывает this->set(it)
```

<a id="sym-1871397"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ChangeBackgroundOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ChangeBackground.h, строка 128 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ChangeBackgroundOp::operator ()(NodeT & node) const
```

AST · строки 128–132

```
130 Объявляет — typename NodeT::NodeMaskType mask = node.getValueOffMask();
131 Цикл — for (typename NodeT::ValueOnIter it(mask.beginOn(), &node); it; ++it)
131   Вызывает this->set(it)
```

<a id="sym-1871398"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ChangeBackgroundOp::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ChangeBackground.h, строка 136 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ChangeBackgroundOp::set(IterT & iter) const
```

AST · строки 136–143

```
138 Если (math::isApproxEqual(*iter, mOldValue))
139   Вызывает iter.setValue(mNewValue)
140 Иначе
140   Если (math::isApproxEqual(*iter, math::negative(mOldValue)))
141     Вызывает iter.setValue(math::negative(mNewValue))
```

<a id="sym-1871399"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ChangeLevelSetBackgroundOp::ChangeLevelSetBackgroundOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ChangeBackground.h, строка 161 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ChangeLevelSetBackgroundOp::ChangeLevelSetBackgroundOp(const ValueT & outside,const ValueT & inside)
```

AST · строки 161–173

```
162 Инициализирует — : mOutside(outside) , mInside(inside)
165 Если (math::isNegative(mOutside))
166   Вызывает OPENVDB_THROW(ValueError, "ChangeLevelSetBackgroundOp: the outside value cannot be negative!")
169 Если (!math::isNegative(mInside))
170   Вызывает OPENVDB_THROW(ValueError, "ChangeLevelSetBackgroundOp: the inside value must be negative!")
```

<a id="sym-1871400"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ChangeLevelSetBackgroundOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ChangeBackground.h, строка 174 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ChangeLevelSetBackgroundOp::operator ()(RootT & root) const
```

AST · строки 174–178

```
176 Цикл — for (typename RootT::ValueOffIter it = root.beginValueOff(); it; ++it)
176   Вызывает this->set(it)
177 Вызывает root.setBackground(mOutside, false)
```

<a id="sym-1871401"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ChangeLevelSetBackgroundOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ChangeBackground.h, строка 179 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ChangeLevelSetBackgroundOp::operator ()(LeafT & node) const
```

AST · строки 179–182

```
181 Цикл — for(typename LeafT::ValueOffIter it = node.beginValueOff(); it; ++it)
181   Вызывает this->set(it)
```

<a id="sym-1871402"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ChangeLevelSetBackgroundOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ChangeBackground.h, строка 184 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ChangeLevelSetBackgroundOp::operator ()(NodeT & node) const
```

AST · строки 184–188

```
186 Операция — typedef typename NodeT::ValueOffIter IterT;
187 Цикл — for (IterT it(node.getChildMask().beginOff(), &node); it; ++it)
187   Вызывает this->set(it)
```

<a id="sym-1871403"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ChangeLevelSetBackgroundOp::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ChangeBackground.h, строка 192 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ChangeLevelSetBackgroundOp::set(IterT & iter) const
```

AST · строки 192–197

```
195 Объявляет — ValueT& v = const_cast<ValueT&>(*iter);
196 Записывает в v значение v < 0 ? mInside : mOutside
```

<a id="sym-1871404"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::changeBackground

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ChangeBackground.h, строка 204 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::changeBackground(TreeOrLeafManagerT & tree,const typename TreeOrLeafManagerT::ValueType & background,bool threaded,size_t grainSize)
```

AST · строки 204–213

```
210 Объявляет — tree::NodeManager<TreeOrLeafManagerT> linearTree(tree);
211 Объявляет — ChangeBackgroundOp<TreeOrLeafManagerT> op(tree, background);
212 Вызывает linearTree.foreachTopDown(op, threaded, grainSize)
```

<a id="sym-1871405"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::changeAsymmetricLevelSetBackground

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ChangeBackground.h, строка 218 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::changeAsymmetricLevelSetBackground(TreeOrLeafManagerT & tree,const typename TreeOrLeafManagerT::ValueType & outsideValue,const typename TreeOrLeafManagerT::ValueType & insideValue,bool threaded,size_t grainSize)
```

AST · строки 218–228

```
225 Объявляет — tree::NodeManager<TreeOrLeafManagerT> linearTree(tree);
226 Объявляет — ChangeLevelSetBackgroundOp<TreeOrLeafManagerT> op(outsideValue, insideValue);
227 Вызывает linearTree.foreachTopDown(op, threaded, grainSize)
```

<a id="sym-1871406"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::changeLevelSetBackground

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/ChangeBackground.h, строка 234 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::changeLevelSetBackground(TreeOrLeafManagerT & tree,const typename TreeOrLeafManagerT::ValueType & background,bool threaded,size_t grainSize)
```

AST · строки 234–242

```
240 Вызывает changeAsymmetricLevelSetBackground( tree, background, math::negative(background), threaded, grainSize)
```

<a id="sym-1871407"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 40 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::clip(const GridType & grid,const BBoxd & bbox,bool keepInterior=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871432)

<a id="sym-1871408"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 51 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::clip(const GridType & grid,const math::NonlinearFrustumMap & frustum,bool keepInterior=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871434)

<a id="sym-1871409"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 67 · prototype

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::clip(const GridType & grid,const Grid<MaskTreeType> & mask,bool keepInterior=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1871410"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::MaskInteriorVoxels::MaskInteriorVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 89 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::MaskInteriorVoxels::MaskInteriorVoxels(const TreeT & tree)
```

AST · строки 89–89

```
89 Инициализирует — : mAcc(tree)
89 Пустое тело функции.
```

<a id="sym-1871411"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::MaskInteriorVoxels::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 92 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::MaskInteriorVoxels::operator ()(LeafNodeType & leaf,size_t) const
```

AST · строки 92–101

```
94 Объявляет — const auto* refLeaf = mAcc.probeConstLeaf(leaf.origin());
95 Если (refLeaf)
96   Цикл — for (auto iter = leaf.beginValueOff(); iter; ++iter)
97     Объявляет — const auto pos = iter.pos();
98     Вызывает leaf.setActiveState(pos, math::isNegative(refLeaf->getValue(pos)))
```

<a id="sym-1871412"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::CopyLeafNodes::CopyLeafNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 118 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::CopyLeafNodes::CopyLeafNodes(const TreeT &,const MaskLeafManagerT &)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871418)

<a id="sym-1871413"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::CopyLeafNodes::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 120 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::CopyLeafNodes::run(bool threaded=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871420)

<a id="sym-1871414"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::CopyLeafNodes::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 122 · function

```
TreeT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::CopyLeafNodes::tree() const
```

AST · строки 122–122

```
122 Возвращает mNewTree
```

<a id="sym-1871415"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::CopyLeafNodes::CopyLeafNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 124 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::CopyLeafNodes::CopyLeafNodes(CopyLeafNodes &,tbb::split)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871419)

<a id="sym-1871416"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::CopyLeafNodes::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 125 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::CopyLeafNodes::operator ()(const tbb::blocked_range<size_t> &)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871421)

<a id="sym-1871417"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::CopyLeafNodes::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 126 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::CopyLeafNodes::join(const CopyLeafNodes & rhs)
```

Передаёт управление mNewTree->merge с аргументами *rhs.mNewTree. Сам вызов записан как отдельная инструкция.

AST · строки 126–126

```
126 Вызывает mNewTree->merge(*rhs.mNewTree)
```

<a id="sym-1871418"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::CopyLeafNodes::CopyLeafNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 137 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::CopyLeafNodes::CopyLeafNodes(const TreeT & tree,const MaskLeafManagerT & leafNodes)
```

AST · строки 137–142

```
138 Инициализирует — : mTree(&tree) , mLeafNodes(&leafNodes) , mNewTree(new TreeT(mTree->background()))
141 Пустое тело функции.
```

<a id="sym-1871419"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::CopyLeafNodes::CopyLeafNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 146 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::CopyLeafNodes::CopyLeafNodes(CopyLeafNodes & rhs,tbb::split)
```

AST · строки 146–151

```
147 Инициализирует — : mTree(rhs.mTree) , mLeafNodes(rhs.mLeafNodes) , mNewTree(new TreeT(mTree->background()))
150 Пустое тело функции.
```

<a id="sym-1871420"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::CopyLeafNodes::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 156 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::CopyLeafNodes::run(bool threaded)
```

AST · строки 156–160

```
158 Если (threaded)
158   Вызывает tbb::parallel_reduce(mLeafNodes->getRange(), *this)
159 Иначе
159   Вызывает (*this)(mLeafNodes->getRange())
```

<a id="sym-1871421"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::CopyLeafNodes::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 165 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::CopyLeafNodes::operator ()(const tbb::blocked_range<size_t> & range)
```

AST · строки 165–194

```
167 Объявляет — tree::ValueAccessor<TreeT> acc(*mNewTree);
168 Объявляет — tree::ValueAccessor<const TreeT> refAcc(*mTree);
170 Цикл — for (auto n = range.begin(); n != range.end(); ++n)
171   Объявляет — const auto& maskLeaf = mLeafNodes->leaf(n);
172   Объявляет — const auto& ijk = maskLeaf.origin();
173   Объявляет — const auto* refLeaf = refAcc.probeConstLeaf(ijk);
175   Объявляет — auto* newLeaf = acc.touchLeaf(ijk);
177   Если (refLeaf)
178     Цикл — for (auto it = maskLeaf.cbeginValueOn(); it; ++it)
179       Объявляет — const auto pos = it.pos();
180       Вызывает newLeaf->setValueOnly(pos, refLeaf->getValue(pos))
181       Вызывает newLeaf->setActiveState(pos, refLeaf->isValueOn(pos))
183   Иначе
184     Объявляет — typename TreeT::ValueType value;
185     Объявляет — bool isActive = refAcc.probeValue(ijk, value);
187     Цикл — for (auto it = maskLeaf.cbeginValueOn(); it; ++it)
188       Объявляет — const auto pos = it.pos();
189       Вызывает newLeaf->setValueOnly(pos, value)
190       Вызывает newLeaf->setActiveState(pos, isActive)
```

<a id="sym-1871422"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::BoolSampler::name

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 202 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::BoolSampler::name()
```

AST · строки 202–202

```
202 Возвращает "bin"
```

<a id="sym-1871423"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::BoolSampler::radius

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 203 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::BoolSampler::radius()
```

AST · строки 203–203

```
203 Возвращает 2
```

<a id="sym-1871424"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::BoolSampler::mipmap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 204 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::BoolSampler::mipmap()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 204–204

```
204 Возвращает false
```

<a id="sym-1871425"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::BoolSampler::consistent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 205 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::BoolSampler::consistent()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 205–205

```
205 Возвращает true
```

<a id="sym-1871426"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::BoolSampler::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 208 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::BoolSampler::sample(const TreeT & inTree,const Vec3R & inCoord,typename TreeT::ValueType & result)
```

AST · строки 208–212

```
211 Возвращает inTree.probeValue(Coord::floor(inCoord), result)
```

<a id="sym-1871427"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::ConvertGrid::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 225 · function

```
ToGridPtrT openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::ConvertGrid::operator ()(const FromGridCPtrT & grid)
```

AST · строки 225–225

```
225 Возвращает ToGridPtrT(new ToGridT(*grid))
```

<a id="sym-1871428"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::ConvertGrid::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 234 · function

```
GridCPtrT openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::ConvertGrid::operator ()(const GridCPtrT & grid)
```

AST · строки 234–234

```
234 Возвращает grid
```

<a id="sym-1871429"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::convertToMaskGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 247 · function

```
std::enable_if<!std::is_same<MaskValueType,typename GridT::BuildType>::value,typename GridT::ValueConverter::Type::Ptr>::type openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::convertToMaskGrid(const GridT & grid)
```

AST · строки 247–254

```
249 Операция — using MaskGridT = typename GridT::template ValueConverter<MaskValueType>::Type;
250 Объявляет — auto mask = MaskGridT::create(/*background=*/false);
251 Вызывает mask->topologyUnion(grid)
252 Вызывает mask->setTransform(grid.constTransform().copy())
253 Возвращает mask
```

<a id="sym-1871430"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::convertToMaskGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 261 · function

```
std::enable_if<std::is_same<MaskValueType,typename GridT::BuildType>::value,typename GridT::ConstPtr>::type openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::convertToMaskGrid(const GridT & grid)
```

Возвращает результат grid.copy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает grid.copy()
```

<a id="sym-1871431"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::doClip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 273 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::clip_internal::doClip(const GridType & grid,const typename GridType::template ValueConverter<MaskValueType>::Type & clipMask,bool keepInterior)
```

AST · строки 273–339

```
278 Операция — using TreeT = typename GridType::TreeType;
279 Операция — using MaskTreeT = typename GridType::TreeType::template ValueConverter<MaskValueType>::Type;
281 Объявляет — const auto gridClass = grid.getGridClass();
282 Объявляет — const auto& tree = grid.tree();
284 Объявляет — MaskTreeT gridMask(false);
285 Вызывает gridMask.topologyUnion(tree)
287 Если (gridClass == GRID_LEVEL_SET)
288   Объявляет — tree::LeafManager<MaskTreeT> leafNodes(gridMask);
289   Вызывает leafNodes.foreach(MaskInteriorVoxels<TreeT>(tree))
291   Объявляет — tree::ValueAccessor<const TreeT> acc(tree);
293   Объявляет — typename MaskTreeT::ValueAllIter iter(gridMask);
294   Вызывает iter.setMaxDepth(MaskTreeT::ValueAllIter::LEAF_DEPTH - 1)
296   Цикл — for ( ; iter; ++iter)
297     Вызывает iter.setActiveState(math::isNegative(acc.getValue(iter.getCoord())))
301 Если (keepInterior)
302   Вызывает gridMask.topologyIntersection(clipMask.constTree())
303 Иначе
304   Вызывает gridMask.topologyDifference(clipMask.constTree())
307 Объявляет — auto outGrid = grid.copyWithNewTree();
310 Объявляет — tree::LeafManager<const MaskTreeT> leafNodes(gridMask);
311 Объявляет — CopyLeafNodes<TreeT> maskOp(tree, leafNodes);
312 Вызывает maskOp.run()
313 Вызывает outGrid->setTree(maskOp.tree())
317 Объявляет — tree::ValueAccessor<const TreeT> refAcc(tree);
318 Объявляет — tree::ValueAccessor<const MaskTreeT> maskAcc(gridMask);
320 Объявляет — typename TreeT::ValueAllIter it(outGrid->tree());
321 Вызывает it.setMaxDepth(TreeT::ValueAllIter::LEAF_DEPTH - 1)
322 Цикл — for ( ; it; ++it)
323   Объявляет — Coord ijk = it.getCoord();
325   Если (maskAcc.isValueOn(ijk))
326     Объявляет — typename TreeT::ValueType value;
327     Объявляет — bool isActive = refAcc.probeValue(ijk, value);
329     Вызывает it.setValue(value)
330     Если (!isActive)
330       Вызывает it.setValueOff()
335 Вызывает outGrid->setTransform(grid.transform().copy())
336 Если (gridClass != GRID_LEVEL_SET)
336   Вызывает outGrid->setGridClass(gridClass)
338 Возвращает outGrid
```

<a id="sym-1871432"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 352 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::clip(const GridType & grid,const BBoxd & bbox,bool keepInterior)
```

AST · строки 352–367

```
354 Операция — using MaskValueT = clip_internal::MaskValueType;
355 Операция — using MaskGridT = typename GridType::template ValueConverter<MaskValueT>::Type;
358 Объявляет — Vec3d idxMin, idxMax;
359 Вызывает math::calculateBounds(grid.constTransform(), bbox.min(), bbox.max(), idxMin, idxMax)
360 Объявляет — CoordBBox region(Coord::floor(idxMin), Coord::floor(idxMax));
363 Объявляет — MaskGridT clipMask(/*background=*/false);
364 Вызывает clipMask.fill(region, /*value=*/true, /*active=*/true)
366 Возвращает clip_internal::doClip(grid, clipMask, keepInterior)
```

<a id="sym-1871433"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 373 · function

```
SrcGridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::clip(const SrcGridType & srcGrid,const Grid<ClipTreeType> & clipGrid,bool keepInterior)
```

AST · строки 373–398

```
375 Операция — using MaskValueT = clip_internal::MaskValueType;
376 Операция — using ClipGridType = Grid<ClipTreeType>;
377 Операция — using SrcMaskGridType = typename SrcGridType::template ValueConverter<MaskValueT>::Type;
378 Операция — using ClipMaskGridType = typename ClipGridType::template ValueConverter<MaskValueT>::Type;
381 Объявляет — auto maskGrid = clip_internal::convertToMaskGrid(clipGrid);
384 Если (srcGrid.constTransform() != maskGrid->constTransform())
385   Объявляет — auto resampledMask = ClipMaskGridType::create(/*background=*/false);
386   Вызывает resampledMask->setTransform(srcGrid.constTransform().copy())
387   Вызывает tools::resampleToMatch<clip_internal::BoolSampler>(*maskGrid, *resampledMask)
388   Вызывает tools::prune(resampledMask->tree())
389   Записывает в maskGrid значение resampledMask
393 Объявляет — auto clipMask = clip_internal::ConvertGrid< /*from=*/ClipMaskGridType, /*to=*/SrcMaskGridType>()(maskGrid);
397 Возвращает clip_internal::doClip(srcGrid, *clipMask, keepInterior)
```

<a id="sym-1871434"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 404 · function

```
GridType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::clip(const GridType & inGrid,const math::NonlinearFrustumMap & frustumMap,bool keepInterior)
```

AST · строки 404–565

```
406 Операция — using ValueT = typename GridType::ValueType;
407 Операция — using TreeT = typename GridType::TreeType;
408 Операция — using LeafT = typename TreeT::LeafNodeType;
410 Объявляет — const auto& gridXform = inGrid.transform();
411 Объявляет — const auto frustumIndexBBox = frustumMap.getBBox();
414 Объявляет — auto frustumContainsCoord = [&](const Coord& ijk) -> bool { auto xyz = gridXform.indexToWorld(ijk); xyz = frustumMap.applyInverseMap(xyz); return frustumIndexBBox.isInside(xyz); };
422 Объявляет — auto toFrustumIndexSpace = [&](const CoordBBox& inBBox) -> BBoxd { const Coord bounds[2] = { inBBox.min(), inBBox.max() }; Coord ijk; BBoxd outBBox; for (int i = 0; i < 8; ++i) { ijk[0] = bounds[(i & 1) >> 0][0]; ijk[1] = bounds[(i & 2) >> 1][1]; ijk[2] = bounds[(i & 4) >> 2][2]; auto xyz = gridXform.indexToWorld(ijk); xyz = frustumMap.applyInverseMap(xyz); outBBox.expand(xyz); } return outBBox; };
438 Объявляет — auto outGrid = inGrid.copyWithNewTree();
439 Если (outGrid->getGridClass() == GRID_LEVEL_SET)
441   Вызывает outGrid->setGridClass(GRID_UNKNOWN)
444 Объявляет — const auto& bg = outGrid->background();
446 Объявляет — auto outAcc = outGrid->getAccessor();
452 Объявляет — auto tileIter = inGrid.beginValueAll();
453 Вызывает tileIter.setMaxDepth(GridType::ValueAllIter::LEAF_DEPTH - 1)
454 Объявляет — CoordBBox tileBBox;
455 Цикл — for ( ; tileIter; ++tileIter)
456   Объявляет — const bool tileActive = tileIter.isValueOn();
457   Объявляет — const auto& tileValue = tileIter.getValue();
460   Если (!tileActive && math::isApproxEqual(tileValue, bg))
460     Переходит к следующей итерации — continue;
463   Вызывает tileIter.getBoundingBox(tileBBox)
464   Объявляет — const auto tileFrustumBBox = toFrustumIndexSpace(tileBBox);
467   Операция — enum class CopyTile { kNone, kPartial, kFull }
468   Объявляет — auto copyTile = CopyTile::kNone;
469   Если (keepInterior)
470     Если (frustumIndexBBox.isInside(tileFrustumBBox))
471       Записывает в copyTile значение CopyTile::kFull
472     Иначе
472       Если (frustumIndexBBox.hasOverlap(tileFrustumBBox))
473         Записывает в copyTile значение CopyTile::kPartial
475   Иначе
476     Если (!frustumIndexBBox.hasOverlap(tileFrustumBBox))
477       Записывает в copyTile значение CopyTile::kFull
478     Иначе
478       Если (!frustumIndexBBox.isInside(tileFrustumBBox))
479         Записывает в copyTile значение CopyTile::kPartial
482   Выбор ветви — switch (copyTile)
483     Ветка CopyTile::kNone
484       Выходит из ближайшего цикла или switch — break;
485     Ветка CopyTile::kFull
487       Вызывает outAcc.addTile(tileIter.getLevel(), tileBBox.min(), tileValue, tileActive)
488       Выходит из ближайшего цикла или switch — break;
489     Ветка CopyTile::kPartial
491       Цикл — for (std::vector<CoordBBox> bboxVec = { tileBBox }; !bboxVec.empty(); )
496         Если (bboxVec.back().volume() > 64 && bboxVec.back().is_divisible())
498           Вызывает bboxVec.emplace_back(bboxVec.back(), tbb::split{})
499           Переходит к следующей итерации — continue;
501         Объявляет — auto subBBox = bboxVec.back();
502         Вызывает bboxVec.pop_back()
505         Если (keepInterior)
506           Если (!frustumIndexBBox.hasOverlap(toFrustumIndexSpace(subBBox)))
506             Переходит к следующей итерации — continue;
507         Иначе
508           Если (frustumIndexBBox.isInside(toFrustumIndexSpace(subBBox)))
508             Переходит к следующей итерации — continue;
512         Перебор — for (const auto& ijk: subBBox)
513           Если (frustumContainsCoord(ijk) == keepInterior)
514             Если (tileActive)
515               Вызывает outAcc.setValueOn(ijk, tileValue)
516             Иначе
517               Вызывает outAcc.setValueOff(ijk, tileValue)
522       Выходит из ближайшего цикла или switch — break;
525 Вызывает tools::prune(outGrid->tree())
530 Цикл — for (auto leafIter = inGrid.constTree().beginLeaf(); leafIter; ++leafIter)
531   Объявляет — const auto leafBBox = leafIter->getNodeBoundingBox();
532   Объявляет — const auto leafFrustumBBox = toFrustumIndexSpace(leafBBox);
533   Если (keepInterior)
534     Если (frustumIndexBBox.hasOverlap(leafFrustumBBox))
535       Вызывает outAcc.touchLeaf(leafBBox.min())
537   Иначе
538     Если (!frustumIndexBBox.hasOverlap(leafFrustumBBox) || !frustumIndexBBox.isInside(leafFrustumBBox))
541       Вызывает outAcc.touchLeaf(leafBBox.min())
548 Объявляет — tree::LeafManager<TreeT> outLeafNodes{outGrid->tree()};
549 Вызывает outLeafNodes.foreach( [&](LeafT& leaf, size_t /*idx*/) { auto inAcc = inGrid.getConstAccessor(); ValueT val; for (auto voxelIter = leaf.beginValueAll(); voxelIter; ++voxelIter) { const auto ijk = voxelIter.getCoord(); if (frustumContainsCoord(ijk) == keepInterior) { const bool active = inAcc.probeValue(ijk, val); voxelIter.setValue(val); voxelIter.setValueOn(active); } } } )
564 Возвращает outGrid
```

<a id="sym-1871435"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip::__anonf60f69900102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 414 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::clip::__anonf60f69900102(const Coord& ijk)
```

Лямбда AST · строки 414–418

```
414 Захват лямбды — [&]
415 Объявляет — auto xyz = gridXform.indexToWorld(ijk);
416 Записывает в xyz значение frustumMap.applyInverseMap(xyz)
417 Возвращает frustumIndexBBox.isInside(xyz)
```

<a id="sym-1871436"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip::__anonf60f69900202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 422 · function

```
BBoxd openvdb::OPENVDB_VERSION_NAME::tools::clip::__anonf60f69900202(const CoordBBox& inBBox)
```

Лямбда AST · строки 422–435

```
422 Захват лямбды — [&]
423 Объявляет — const Coord bounds[2] = { inBBox.min(), inBBox.max() };
424 Объявляет — Coord ijk;
425 Объявляет — BBoxd outBBox;
426 Цикл — for (int i = 0; i < 8; ++i)
427   Записывает в ijk[0] значение bounds[(i & 1) >> 0][0]
428   Записывает в ijk[1] значение bounds[(i & 2) >> 1][1]
429   Записывает в ijk[2] значение bounds[(i & 4) >> 2][2]
430   Объявляет — auto xyz = gridXform.indexToWorld(ijk);
431   Записывает в xyz значение frustumMap.applyInverseMap(xyz)
432   Вызывает outBBox.expand(xyz)
434 Возвращает outBBox
```

<a id="sym-1871437"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::clip::__anonf60f69900302

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Clip.h, строка 550 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::clip::__anonf60f69900302(LeafT& leaf, size_t )
```

Лямбда AST · строки 550–561

```
550 Захват лямбды — [&]
551 Объявляет — auto inAcc = inGrid.getConstAccessor();
552 Объявляет — ValueT val;
553 Цикл — for (auto voxelIter = leaf.beginValueAll(); voxelIter; ++voxelIter)
554   Объявляет — const auto ijk = voxelIter.getCoord();
555   Если (frustumContainsCoord(ijk) == keepInterior)
556     Объявляет — const bool active = inAcc.probeValue(ijk, val);
557     Вызывает voxelIter.setValue(val)
558     Вызывает voxelIter.setValueOn(active)
```

<a id="sym-1871438"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::csgUnion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 42 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::csgUnion(GridOrTreeT & a,GridOrTreeT & b,bool prune=true,bool pruneCancelledTiles=false)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871506)

Комментарий исходника

```
@brief Given two level set grids, replace the A grid with the union of A and B.
@throw ValueError if the background value of either grid is not greater than zero.
@note This operation always leaves the B grid empty.
@note cancelled tiles only pruned if pruning is also enabled.
```

<a id="sym-1871439"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::csgIntersection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 48 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::csgIntersection(GridOrTreeT & a,GridOrTreeT & b,bool prune=true,bool pruneCancelledTiles=false)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871507)

Комментарий исходника

```
@brief Given two level set grids, replace the A grid with the intersection of A and B.
@throw ValueError if the background value of either grid is not greater than zero.
@note This operation always leaves the B grid empty.
@note cancelled tiles only pruned if pruning is also enabled.
```

<a id="sym-1871440"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::csgDifference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 54 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::csgDifference(GridOrTreeT & a,GridOrTreeT & b,bool prune=true,bool pruneCancelledTiles=false)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871508)

Комментарий исходника

```
@brief Given two level set grids, replace the A grid with the difference A / B.
@throw ValueError if the background value of either grid is not greater than zero.
@note This operation always leaves the B grid empty.
@note cancelled tiles only pruned if pruning is also enabled.
```

<a id="sym-1871441"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::csgUnionCopy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 60 · prototype

```
GridOrTreeT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::csgUnionCopy(const GridOrTreeT & a,const GridOrTreeT & b)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871509)

Комментарий исходника

```
@brief  Threaded CSG union operation that produces a new grid or tree from
immutable inputs.
@return The CSG union of the @a and @b level set inputs.
```

<a id="sym-1871442"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::csgIntersectionCopy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 65 · prototype

```
GridOrTreeT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::csgIntersectionCopy(const GridOrTreeT & a,const GridOrTreeT & b)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871510)

Комментарий исходника

```
@brief  Threaded CSG intersection operation that produces a new grid or tree from
immutable inputs.
@return The CSG intersection of the @a and @b level set inputs.
```

<a id="sym-1871443"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::csgDifferenceCopy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 70 · prototype

```
GridOrTreeT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::csgDifferenceCopy(const GridOrTreeT & a,const GridOrTreeT & b)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871511)

Комментарий исходника

```
@brief  Threaded CSG difference operation that produces a new grid or tree from
immutable inputs.
@return The CSG difference of the @a and @b level set inputs.
```

<a id="sym-1871444"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::compMax

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 75 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::compMax(GridOrTreeT & a,GridOrTreeT & b)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871492)

Комментарий исходника

```
@brief Given grids A and B, compute max(a, b) per voxel (using sparse traversal).
Store the result in the A grid and leave the B grid empty.
```

<a id="sym-1871445"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::compMin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 79 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::compMin(GridOrTreeT & a,GridOrTreeT & b)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871494)

Комментарий исходника

```
@brief Given grids A and B, compute min(a, b) per voxel (using sparse traversal).
Store the result in the A grid and leave the B grid empty.
```

<a id="sym-1871446"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::compSum

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 83 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::compSum(GridOrTreeT & a,GridOrTreeT & b)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871496)

Комментарий исходника

```
@brief Given grids A and B, compute a + b per voxel (using sparse traversal).
Store the result in the A grid and leave the B grid empty.
```

<a id="sym-1871447"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::compMul

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 87 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::compMul(GridOrTreeT & a,GridOrTreeT & b)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871498)

Комментарий исходника

```
@brief Given grids A and B, compute a * b per voxel (using sparse traversal).
Store the result in the A grid and leave the B grid empty.
```

<a id="sym-1871448"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::compDiv

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 91 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::compDiv(GridOrTreeT & a,GridOrTreeT & b)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871500)

Комментарий исходника

```
@brief Given grids A and B, compute a / b per voxel (using sparse traversal).
Store the result in the A grid and leave the B grid empty.
```

<a id="sym-1871449"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::compReplace

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 95 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::compReplace(GridOrTreeT & a,const GridOrTreeT & b)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871505)

Комментарий исходника

```
Copy the active voxels of B into A.
```

<a id="sym-1871450"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::min

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 106 · function

```
const typename std::enable_if<!VecTraits<T>::IsVec,T>::type & openvdb::OPENVDB_VERSION_NAME::tools::composite::min(const T & a,const T & b)
```

Возвращает результат std::min с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает std::min(a, b)
```

<a id="sym-1871451"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::max

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 110 · function

```
const typename std::enable_if<!VecTraits<T>::IsVec,T>::type & openvdb::OPENVDB_VERSION_NAME::tools::composite::max(const T & a,const T & b)
```

Возвращает результат std::max с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает std::max(a, b)
```

<a id="sym-1871452"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::min

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 116 · function

```
const typename std::enable_if<VecTraits<T>::IsVec,T>::type & openvdb::OPENVDB_VERSION_NAME::tools::composite::min(const T & a,const T & b)
```

AST · строки 116–120

```
118 Объявляет — const typename T::ValueType aMag = a.lengthSqr(), bMag = b.lengthSqr();
119 Возвращает (aMag < bMag ? a : (bMag < aMag ? b : std::min(a, b)))
```

<a id="sym-1871453"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::max

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 124 · function

```
const typename std::enable_if<VecTraits<T>::IsVec,T>::type & openvdb::OPENVDB_VERSION_NAME::tools::composite::max(const T & a,const T & b)
```

AST · строки 124–128

```
126 Объявляет — const typename T::ValueType aMag = a.lengthSqr(), bMag = b.lengthSqr();
127 Возвращает (aMag < bMag ? b : (bMag < aMag ? a : std::max(a, b)))
```

<a id="sym-1871454"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::divide

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 133 · function

```
std::enable_if<!std::is_integral<T>::value,T>::type openvdb::OPENVDB_VERSION_NAME::tools::composite::divide(const T & a,const T & b)
```

AST · строки 133–133

```
133 Возвращает a / b
```

<a id="sym-1871455"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::divide

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 137 · function

```
std::enable_if<std::is_integral<T>::value,T>::type openvdb::OPENVDB_VERSION_NAME::tools::composite::divide(const T & a,const T & b)
```

AST · строки 137–143

```
139 Объявляет — const T zero(0);
140 Если (b != zero)
140   Возвращает a / b
141 Если (a == zero)
141   Возвращает 0
142 Возвращает (a > 0 ? std::numeric_limits<T>::max() : -std::numeric_limits<T>::max())
```

<a id="sym-1871456"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::divide

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 148 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::composite::divide(bool a,bool)
```

AST · строки 148–148

```
148 Возвращает a
```

<a id="sym-1871457"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildPrimarySegment::BuildPrimarySegment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 166 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildPrimarySegment::BuildPrimarySegment(const TreeType & lhs,const TreeType & rhs)
```

AST · строки 166–171

```
167 Инициализирует — : mSegment(new TreeType(lhs.background())) , mLhsTree(&lhs) , mRhsTree(&rhs)
170 Пустое тело функции.
```

<a id="sym-1871458"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildPrimarySegment::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 173 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildPrimarySegment::operator ()() const
```

AST · строки 173–187

```
175 Объявляет — std::vector<const LeafNodeType*> leafNodes;
178 Объявляет — std::vector<const InternalNodeType*> internalNodes;
179 Вызывает mLhsTree->getNodes(internalNodes)
181 Объявляет — ProcessInternalNodes op(internalNodes, *mRhsTree, *mSegment, leafNodes);
182 Вызывает tbb::parallel_reduce(tbb::blocked_range<size_t>(0, internalNodes.size()), op)
185 Объявляет — ProcessLeafNodes op(leafNodes, *mRhsTree, *mSegment);
186 Вызывает tbb::parallel_reduce(tbb::blocked_range<size_t>(0, leafNodes.size()), op)
```

<a id="sym-1871459"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildPrimarySegment::segment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 189 · function

```
TreePtrType & openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildPrimarySegment::segment()
```

Границы Ctags · строки 189–189

```
189 Возвращает mSegment
```

<a id="sym-1871460"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildPrimarySegment::ProcessInternalNodes::ProcessInternalNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 195 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildPrimarySegment::ProcessInternalNodes::ProcessInternalNodes(std::vector<const InternalNodeType * > & lhsNodes,const TreeType & rhsTree,TreeType & outputTree,std::vector<const LeafNodeType * > & outputLeafNodes)
```

AST · строки 195–205

```
198 Инициализирует — : mLhsNodes(lhsNodes.empty() ? nullptr : &lhsNodes.front()) , mRhsTree(&rhsTree) , mLocalTree(mRhsTree->background()) , mOutputTree(&outputTree) , mLocalLeafNodes() , mOutputLeafNodes(&outputLeafNodes)
204 Пустое тело функции.
```

<a id="sym-1871461"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildPrimarySegment::ProcessInternalNodes::ProcessInternalNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 207 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildPrimarySegment::ProcessInternalNodes::ProcessInternalNodes(ProcessInternalNodes & other,tbb::split)
```

AST · строки 207–215

```
208 Инициализирует — : mLhsNodes(other.mLhsNodes) , mRhsTree(other.mRhsTree) , mLocalTree(mRhsTree->background()) , mOutputTree(&mLocalTree) , mLocalLeafNodes() , mOutputLeafNodes(&mLocalLeafNodes)
214 Пустое тело функции.
```

<a id="sym-1871462"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildPrimarySegment::ProcessInternalNodes::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 217 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildPrimarySegment::ProcessInternalNodes::join(ProcessInternalNodes & other)
```

AST · строки 217–222

```
219 Вызывает mOutputTree->merge(*other.mOutputTree)
220 Вызывает mOutputLeafNodes->insert(mOutputLeafNodes->end(), other.mOutputLeafNodes->begin(), other.mOutputLeafNodes->end())
```

<a id="sym-1871463"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildPrimarySegment::ProcessInternalNodes::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 224 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildPrimarySegment::ProcessInternalNodes::operator ()(const tbb::blocked_range<size_t> & range)
```

AST · строки 224–260

```
226 Объявляет — tree::ValueAccessor<const TreeType> rhsAcc(*mRhsTree);
227 Объявляет — tree::ValueAccessor<TreeType> outputAcc(*mOutputTree);
229 Объявляет — std::vector<const LeafNodeType*> tmpLeafNodes;
231 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
233   Объявляет — const InternalNodeType& lhsNode = *mLhsNodes[n];
234   Объявляет — const Coord& ijk = lhsNode.origin();
235   Объявляет — const InternalNodeType * rhsNode = rhsAcc.template probeConstNode<InternalNodeType>(ijk);
238   Если (rhsNode)
239     Вызывает lhsNode.getNodes(*mOutputLeafNodes)
240   Иначе
241     Если (Operation == CSG_INTERSECTION)
242       Если (rhsAcc.getValue(ijk) < ValueType(0.0))
243         Вызывает tmpLeafNodes.clear()
244         Вызывает lhsNode.getNodes(tmpLeafNodes)
245         Цикл — for (size_t i = 0, I = tmpLeafNodes.size(); i < I; ++i)
246           Вызывает outputAcc.addLeaf(new LeafNodeType(*tmpLeafNodes[i]))
249     Иначе
250       Если (!(rhsAcc.getValue(ijk) < ValueType(0.0)))
251         Вызывает tmpLeafNodes.clear()
252         Вызывает lhsNode.getNodes(tmpLeafNodes)
253         Цикл — for (size_t i = 0, I = tmpLeafNodes.size(); i < I; ++i)
254           Вызывает outputAcc.addLeaf(new LeafNodeType(*tmpLeafNodes[i]))
```

<a id="sym-1871464"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildPrimarySegment::ProcessLeafNodes::ProcessLeafNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 273 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildPrimarySegment::ProcessLeafNodes::ProcessLeafNodes(std::vector<const LeafNodeType * > & lhsNodes,const TreeType & rhsTree,TreeType & output)
```

AST · строки 273–280

```
275 Инициализирует — : mLhsNodes(lhsNodes.empty() ? nullptr : &lhsNodes.front()) , mRhsTree(&rhsTree) , mLocalTree(mRhsTree->background()) , mOutputTree(&output)
279 Пустое тело функции.
```

<a id="sym-1871465"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildPrimarySegment::ProcessLeafNodes::ProcessLeafNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 282 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildPrimarySegment::ProcessLeafNodes::ProcessLeafNodes(ProcessLeafNodes & other,tbb::split)
```

AST · строки 282–288

```
283 Инициализирует — : mLhsNodes(other.mLhsNodes) , mRhsTree(other.mRhsTree) , mLocalTree(mRhsTree->background()) , mOutputTree(&mLocalTree)
287 Пустое тело функции.
```

<a id="sym-1871466"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildPrimarySegment::ProcessLeafNodes::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 290 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildPrimarySegment::ProcessLeafNodes::join(ProcessLeafNodes & rhs)
```

Передаёт управление mOutputTree->merge с аргументами *rhs.mOutputTree. Сам вызов записан как отдельная инструкция.

AST · строки 290–290

```
290 Вызывает mOutputTree->merge(*rhs.mOutputTree)
```

<a id="sym-1871467"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildPrimarySegment::ProcessLeafNodes::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 292 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildPrimarySegment::ProcessLeafNodes::operator ()(const tbb::blocked_range<size_t> & range)
```

AST · строки 292–349

```
294 Объявляет — tree::ValueAccessor<const TreeType> rhsAcc(*mRhsTree);
295 Объявляет — tree::ValueAccessor<TreeType> outputAcc(*mOutputTree);
297 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
299   Объявляет — const LeafNodeType& lhsNode = *mLhsNodes[n];
300   Объявляет — const Coord& ijk = lhsNode.origin();
302   Объявляет — const LeafNodeType* rhsNodePt = rhsAcc.probeConstLeaf(ijk);
304   Если (rhsNodePt)
306     Объявляет — LeafNodeType* outputNode = outputAcc.touchLeaf(ijk);
307     Объявляет — ValueType * outputData = outputNode->buffer().data();
308     Объявляет — NodeMaskType& outputMask = outputNode->getValueMask();
310     Объявляет — const ValueType * lhsData = lhsNode.buffer().data();
311     Объявляет — const NodeMaskType& lhsMask = lhsNode.getValueMask();
313     Объявляет — const ValueType * rhsData = rhsNodePt->buffer().data();
314     Объявляет — const NodeMaskType& rhsMask = rhsNodePt->getValueMask();
316     Если (Operation == CSG_INTERSECTION)
317       Цикл — for (Index pos = 0; pos < LeafNodeType::SIZE; ++pos)
318         Объявляет — const bool fromRhs = lhsData[pos] < rhsData[pos];
319         Записывает в outputData[pos] значение fromRhs ? rhsData[pos] : lhsData[pos]
320         Вызывает outputMask.set(pos, fromRhs ? rhsMask.isOn(pos) : lhsMask.isOn(pos))
322     Иначе
322       Если (Operation == CSG_DIFFERENCE)
323         Цикл — for (Index pos = 0; pos < LeafNodeType::SIZE; ++pos)
324           Объявляет — const ValueType rhsVal = math::negative(rhsData[pos]);
325           Объявляет — const bool fromRhs = lhsData[pos] < rhsVal;
326           Записывает в outputData[pos] значение fromRhs ? rhsVal : lhsData[pos]
327           Вызывает outputMask.set(pos, fromRhs ? rhsMask.isOn(pos) : lhsMask.isOn(pos))
329       Иначе
330         Цикл — for (Index pos = 0; pos < LeafNodeType::SIZE; ++pos)
331           Объявляет — const bool fromRhs = lhsData[pos] > rhsData[pos];
332           Записывает в outputData[pos] значение fromRhs ? rhsData[pos] : lhsData[pos]
333           Вызывает outputMask.set(pos, fromRhs ? rhsMask.isOn(pos) : lhsMask.isOn(pos))
337   Иначе
338     Если (Operation == CSG_INTERSECTION)
339       Если (rhsAcc.getValue(ijk) < ValueType(0.0))
340         Вызывает outputAcc.addLeaf(new LeafNodeType(lhsNode))
342     Иначе
343       Если (!(rhsAcc.getValue(ijk) < ValueType(0.0)))
344         Вызывает outputAcc.addLeaf(new LeafNodeType(lhsNode))
```

<a id="sym-1871468"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildSecondarySegment::BuildSecondarySegment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 374 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildSecondarySegment::BuildSecondarySegment(const TreeType & lhs,const TreeType & rhs)
```

AST · строки 374–379

```
375 Инициализирует — : mSegment(new TreeType(lhs.background())) , mLhsTree(&lhs) , mRhsTree(&rhs)
378 Пустое тело функции.
```

<a id="sym-1871469"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildSecondarySegment::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 381 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildSecondarySegment::operator ()() const
```

AST · строки 381–395

```
383 Объявляет — std::vector<const LeafNodeType*> leafNodes;
386 Объявляет — std::vector<const InternalNodeType*> internalNodes;
387 Вызывает mRhsTree->getNodes(internalNodes)
389 Объявляет — ProcessInternalNodes op(internalNodes, *mLhsTree, *mSegment, leafNodes);
390 Вызывает tbb::parallel_reduce(tbb::blocked_range<size_t>(0, internalNodes.size()), op)
393 Объявляет — ProcessLeafNodes op(leafNodes, *mLhsTree, *mSegment);
394 Вызывает tbb::parallel_reduce(tbb::blocked_range<size_t>(0, leafNodes.size()), op)
```

<a id="sym-1871470"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildSecondarySegment::segment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 397 · function

```
TreePtrType & openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildSecondarySegment::segment()
```

Границы Ctags · строки 397–397

```
397 Возвращает mSegment
```

<a id="sym-1871471"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildSecondarySegment::ProcessInternalNodes::ProcessInternalNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 403 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildSecondarySegment::ProcessInternalNodes::ProcessInternalNodes(std::vector<const InternalNodeType * > & rhsNodes,const TreeType & lhsTree,TreeType & outputTree,std::vector<const LeafNodeType * > & outputLeafNodes)
```

AST · строки 403–413

```
406 Инициализирует — : mRhsNodes(rhsNodes.empty() ? nullptr : &rhsNodes.front()) , mLhsTree(&lhsTree) , mLocalTree(mLhsTree->background()) , mOutputTree(&outputTree) , mLocalLeafNodes() , mOutputLeafNodes(&outputLeafNodes)
412 Пустое тело функции.
```

<a id="sym-1871472"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildSecondarySegment::ProcessInternalNodes::ProcessInternalNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 415 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildSecondarySegment::ProcessInternalNodes::ProcessInternalNodes(ProcessInternalNodes & other,tbb::split)
```

AST · строки 415–423

```
416 Инициализирует — : mRhsNodes(other.mRhsNodes) , mLhsTree(other.mLhsTree) , mLocalTree(mLhsTree->background()) , mOutputTree(&mLocalTree) , mLocalLeafNodes() , mOutputLeafNodes(&mLocalLeafNodes)
422 Пустое тело функции.
```

<a id="sym-1871473"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildSecondarySegment::ProcessInternalNodes::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 425 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildSecondarySegment::ProcessInternalNodes::join(ProcessInternalNodes & other)
```

AST · строки 425–430

```
427 Вызывает mOutputTree->merge(*other.mOutputTree)
428 Вызывает mOutputLeafNodes->insert(mOutputLeafNodes->end(), other.mOutputLeafNodes->begin(), other.mOutputLeafNodes->end())
```

<a id="sym-1871474"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildSecondarySegment::ProcessInternalNodes::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 432 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildSecondarySegment::ProcessInternalNodes::operator ()(const tbb::blocked_range<size_t> & range)
```

AST · строки 432–478

```
434 Объявляет — tree::ValueAccessor<const TreeType> lhsAcc(*mLhsTree);
435 Объявляет — tree::ValueAccessor<TreeType> outputAcc(*mOutputTree);
437 Объявляет — std::vector<const LeafNodeType*> tmpLeafNodes;
439 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
441   Объявляет — const InternalNodeType& rhsNode = *mRhsNodes[n];
442   Объявляет — const Coord& ijk = rhsNode.origin();
443   Объявляет — const InternalNodeType * lhsNode = lhsAcc.template probeConstNode<InternalNodeType>(ijk);
446   Если (lhsNode)
447     Вызывает rhsNode.getNodes(*mOutputLeafNodes)
448   Иначе
449     Если (Operation == CSG_INTERSECTION)
450       Если (lhsAcc.getValue(ijk) < ValueType(0.0))
451         Вызывает tmpLeafNodes.clear()
452         Вызывает rhsNode.getNodes(tmpLeafNodes)
453         Цикл — for (size_t i = 0, I = tmpLeafNodes.size(); i < I; ++i)
454           Вызывает outputAcc.addLeaf(new LeafNodeType(*tmpLeafNodes[i]))
457     Иначе
457       Если (Operation == CSG_DIFFERENCE)
458         Если (lhsAcc.getValue(ijk) < ValueType(0.0))
459           Вызывает tmpLeafNodes.clear()
460           Вызывает rhsNode.getNodes(tmpLeafNodes)
461           Цикл — for (size_t i = 0, I = tmpLeafNodes.size(); i < I; ++i)
462             Объявляет — LeafNodeType* outputNode = new LeafNodeType(*tmpLeafNodes[i]);
463             Вызывает outputNode->negate()
464             Вызывает outputAcc.addLeaf(outputNode)
467       Иначе
468         Если (!(lhsAcc.getValue(ijk) < ValueType(0.0)))
469           Вызывает tmpLeafNodes.clear()
470           Вызывает rhsNode.getNodes(tmpLeafNodes)
471           Цикл — for (size_t i = 0, I = tmpLeafNodes.size(); i < I; ++i)
472             Вызывает outputAcc.addLeaf(new LeafNodeType(*tmpLeafNodes[i]))
```

<a id="sym-1871475"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildSecondarySegment::ProcessLeafNodes::ProcessLeafNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 491 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildSecondarySegment::ProcessLeafNodes::ProcessLeafNodes(std::vector<const LeafNodeType * > & rhsNodes,const TreeType & lhsTree,TreeType & output)
```

AST · строки 491–498

```
493 Инициализирует — : mRhsNodes(rhsNodes.empty() ? nullptr : &rhsNodes.front()) , mLhsTree(&lhsTree) , mLocalTree(mLhsTree->background()) , mOutputTree(&output)
497 Пустое тело функции.
```

<a id="sym-1871476"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildSecondarySegment::ProcessLeafNodes::ProcessLeafNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 500 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildSecondarySegment::ProcessLeafNodes::ProcessLeafNodes(ProcessLeafNodes & rhs,tbb::split)
```

AST · строки 500–506

```
501 Инициализирует — : mRhsNodes(rhs.mRhsNodes) , mLhsTree(rhs.mLhsTree) , mLocalTree(mLhsTree->background()) , mOutputTree(&mLocalTree)
505 Пустое тело функции.
```

<a id="sym-1871477"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildSecondarySegment::ProcessLeafNodes::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 508 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildSecondarySegment::ProcessLeafNodes::join(ProcessLeafNodes & rhs)
```

Передаёт управление mOutputTree->merge с аргументами *rhs.mOutputTree. Сам вызов записан как отдельная инструкция.

AST · строки 508–508

```
508 Вызывает mOutputTree->merge(*rhs.mOutputTree)
```

<a id="sym-1871478"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildSecondarySegment::ProcessLeafNodes::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 510 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::composite::BuildSecondarySegment::ProcessLeafNodes::operator ()(const tbb::blocked_range<size_t> & range)
```

AST · строки 510–540

```
512 Объявляет — tree::ValueAccessor<const TreeType> lhsAcc(*mLhsTree);
513 Объявляет — tree::ValueAccessor<TreeType> outputAcc(*mOutputTree);
515 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
517   Объявляет — const LeafNodeType& rhsNode = *mRhsNodes[n];
518   Объявляет — const Coord& ijk = rhsNode.origin();
520   Объявляет — const LeafNodeType* lhsNode = lhsAcc.probeConstLeaf(ijk);
522   Если (!lhsNode)
523     Если (Operation == CSG_INTERSECTION)
524       Если (lhsAcc.getValue(ijk) < ValueType(0.0))
525         Вызывает outputAcc.addLeaf(new LeafNodeType(rhsNode))
527     Иначе
527       Если (Operation == CSG_DIFFERENCE)
528         Если (lhsAcc.getValue(ijk) < ValueType(0.0))
529           Объявляет — LeafNodeType* outputNode = new LeafNodeType(rhsNode);
530           Вызывает outputNode->negate()
531           Вызывает outputAcc.addLeaf(outputNode)
533       Иначе
534         Если (!(lhsAcc.getValue(ijk) < ValueType(0.0)))
535           Вызывает outputAcc.addLeaf(new LeafNodeType(rhsNode))
```

<a id="sym-1871479"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::doCSGCopy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 556 · function

```
TreeType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::composite::doCSGCopy(const TreeType & lhs,const TreeType & rhs)
```

AST · строки 556–573

```
558 Объявляет — BuildPrimarySegment<TreeType, Operation> primary(lhs, rhs);
559 Объявляет — BuildSecondarySegment<TreeType, Operation> secondary(lhs, rhs);
562 Объявляет — tbb::task_group tasks;
563 Вызывает tasks.run(primary)
564 Вызывает tasks.run(secondary)
565 Вызывает tasks.wait()
567 Вызывает primary.segment()->merge(*secondary.segment())
570 Вызывает tools::signedFloodFill(*primary.segment(), /*threaded=*/true, /*grainSize=*/1, /*minLevel=*/1)
572 Возвращает primary.segment()
```

<a id="sym-1871480"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::GridOrTreeConstructor::construct

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 583 · function

```
TreeTypePtr openvdb::OPENVDB_VERSION_NAME::tools::composite::GridOrTreeConstructor::construct(const TreeType &,TreeTypePtr & tree)
```

AST · строки 583–583

```
583 Возвращает tree
```

<a id="sym-1871481"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::GridOrTreeConstructor::construct

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 594 · function

```
GridTypePtr openvdb::OPENVDB_VERSION_NAME::tools::composite::GridOrTreeConstructor::construct(const GridType & grid,TreeTypePtr & tree)
```

AST · строки 594–599

```
595 Объявляет — GridTypePtr maskGrid(GridType::create(tree));
596 Вызывает maskGrid->setTransform(grid.transform().copy())
597 Вызывает maskGrid->insertMeta(grid)
598 Возвращает maskGrid
```

<a id="sym-1871482"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::transferLeafNodes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 614 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::composite::transferLeafNodes(TreeT & srcTree,TreeT & dstTree,LeafPairList<typename TreeT::LeafNodeType> & overlapping)
```

AST · строки 614–631

```
617 Операция — using LeafT = typename TreeT::LeafNodeType;
618 Объявляет — tree::ValueAccessor<TreeT> acc(dstTree);
619 Объявляет — std::vector<LeafT*> srcLeafNodes;
620 Вызывает srcLeafNodes.reserve(srcTree.leafCount())
621 Вызывает srcTree.stealNodes(srcLeafNodes)
622 Вызывает srcTree.clear()
623 Перебор — for (LeafT *srcLeaf : srcLeafNodes)
624   Объявляет — LeafT *dstLeaf = acc.probeLeaf(srcLeaf->origin());
625   Если (dstLeaf)
626     Вызывает overlapping.emplace_back(dstLeaf, srcLeaf)
627   Иначе
628     Вызывает acc.addLeaf(srcLeaf)
```

<a id="sym-1871483"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::doCompActiveLeafVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 641 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::composite::doCompActiveLeafVoxels(TreeT & srcTree,TreeT & dstTree,OpT op)
```

AST · строки 641–657

```
643 Операция — using LeafT = typename TreeT::LeafNodeType;
644 Объявляет — LeafPairList<LeafT> overlapping;
645 Вызывает transferLeafNodes(srcTree, dstTree, overlapping)
647 Операция — using RangeT = tbb::blocked_range<size_t>;
648 Вызывает tbb::parallel_for(RangeT(0, overlapping.size()), [op, &overlapping](const RangeT& r) { for (auto i = r.begin(); i != r.end(); ++i) { LeafT *dstLeaf = overlapping[i].first, *srcLeaf = overlapping[i].second; dstLeaf->getValueMask() |= srcLeaf->getValueMask(); auto *ptr = dstLeaf->buffer().data(); for (auto v = srcLeaf->cbeginValueOn(); v; ++v) op(ptr[v.pos()], *v); delete srcLeaf; } })
```

<a id="sym-1871484"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::doCompActiveLeafVoxels::__anondff0e3bb0102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 648 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::composite::doCompActiveLeafVoxels::__anondff0e3bb0102(const RangeT& r)
```

Лямбда AST · строки 648–656

```
648 Захват лямбды — [op, &overlapping]
649 Цикл — for (auto i = r.begin(); i != r.end(); ++i)
650   Объявляет — LeafT *dstLeaf = overlapping[i].first, *srcLeaf = overlapping[i].second;
651   Обновляет dstLeaf->getValueMask() операцией |= с srcLeaf->getValueMask()
652   Объявляет — auto *ptr = dstLeaf->buffer().data();
653   Цикл — for (auto v = srcLeaf->cbeginValueOn(); v; ++v)
653     Вызывает op(ptr[v.pos()], *v)
654   Операция — delete srcLeaf
```

<a id="sym-1871485"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::doCompActiveLeafVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 665 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::composite::doCompActiveLeafVoxels(TreeT & srcTree,TreeT & dstTree,OpT)
```

AST · строки 665–678

```
667 Операция — using LeafT = typename TreeT::LeafNodeType;
668 Объявляет — LeafPairList<LeafT> overlapping;
669 Вызывает transferLeafNodes(srcTree, dstTree, overlapping)
671 Операция — using RangeT = tbb::blocked_range<size_t>;
672 Вызывает tbb::parallel_for(RangeT(0, overlapping.size()), [&overlapping](const RangeT& r) { for (auto i = r.begin(); i != r.end(); ++i) { overlapping[i].first->getValueMask() |= overlapping[i].second->getValueMask(); delete overlapping[i].second; } })
```

<a id="sym-1871486"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::doCompActiveLeafVoxels::__anondff0e3bb0202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 672 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::composite::doCompActiveLeafVoxels::__anondff0e3bb0202(const RangeT& r)
```

Лямбда AST · строки 672–677

```
672 Захват лямбды — [&overlapping]
673 Цикл — for (auto i = r.begin(); i != r.end(); ++i)
674   Обновляет overlapping[i].first->getValueMask() операцией |= с overlapping[i].second->getValueMask()
675   Операция — delete overlapping[i].second
```

<a id="sym-1871487"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::doCompActiveLeafVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 686 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::composite::doCompActiveLeafVoxels(TreeT & srcTree,TreeT & dstTree,OpT op)
```

AST · строки 686–709

```
688 Операция — using LeafT = typename TreeT::LeafNodeType;
689 Объявляет — LeafPairList<LeafT> overlapping;
690 Вызывает transferLeafNodes(srcTree, dstTree, overlapping)
692 Операция — using RangeT = tbb::blocked_range<size_t>;
693 Операция — using WordT = typename LeafT::Buffer::WordType;
694 Вызывает tbb::parallel_for(RangeT(0, overlapping.size()), [op, &overlapping](const RangeT& r) { for (auto i = r.begin(); i != r.end(); ++i) { LeafT *dstLeaf = overlapping[i].first, *srcLeaf = overlapping[i].second; WordT *w1 = dstLeaf->buffer().data(); const WordT *w2 = srcLeaf->buffer().data(); const WordT *w3 = &(srcLeaf->getValueMask().template getWord<WordT>(0)); for (Index32 n = LeafT::Buffer::WORD_COUNT; n--; ++w1) { WordT tmp = *w1, state = *w3++; op (tmp, *w2++); *w1 = (state & tmp) | (~state & *w1);//inactive values are unchanged } dstLeaf->getValueMask() |= srcLeaf->getValueMask(); delete srcLeaf; } })
```

<a id="sym-1871488"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::doCompActiveLeafVoxels::__anondff0e3bb0302

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 694 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::composite::doCompActiveLeafVoxels::__anondff0e3bb0302(const RangeT& r)
```

Лямбда AST · строки 694–708

```
694 Захват лямбды — [op, &overlapping]
695 Цикл — for (auto i = r.begin(); i != r.end(); ++i)
696   Объявляет — LeafT *dstLeaf = overlapping[i].first, *srcLeaf = overlapping[i].second;
697   Объявляет — WordT *w1 = dstLeaf->buffer().data();
698   Объявляет — const WordT *w2 = srcLeaf->buffer().data();
699   Объявляет — const WordT *w3 = &(srcLeaf->getValueMask().template getWord<WordT>(0));
700   Цикл — for (Index32 n = LeafT::Buffer::WORD_COUNT; n--; ++w1)
701     Объявляет — WordT tmp = *w1, state = *w3++;
702     Вызывает op (tmp, *w2++)
703     Записывает в *w1 значение (state & tmp) | (~state & *w1)
705   Обновляет dstLeaf->getValueMask() операцией |= с srcLeaf->getValueMask()
706   Операция — delete srcLeaf
```

<a id="sym-1871489"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::CopyOp::CopyOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 716 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::composite::CopyOp::CopyOp()
```

Явное объявление · строки 716–716

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1871490"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::CopyOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 717 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::composite::CopyOp::operator ()(ValueT & dst,const ValueT & src) const
```

Выполняет присваивание dst из src. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 717–717

```
717 Записывает в dst значение src
```

<a id="sym-1871491"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::composite::validateLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 721 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::composite::validateLevelSet(const TreeT & tree,const std::string & gridName=std::string (""))
```

AST · строки 721–739

```
723 Операция — using ValueT = typename TreeT::ValueType;
724 Объявляет — const ValueT zero = zeroVal<ValueT>();
725 Если (!(tree.background() > zero))
726   Объявляет — std::stringstream ss;
727   Операция — ss << "expected grid "
728   Если (!gridName.empty())
728     Операция — ss << gridName << " "
729   Операция — ss << "outside value > 0, got " << tree.background()
730   Вызывает OPENVDB_THROW(ValueError, ss.str())
732 Если (!(-tree.background() < zero))
733   Объявляет — std::stringstream ss;
734   Операция — ss << "expected grid "
735   Если (!gridName.empty())
735     Операция — ss << gridName << " "
736   Операция — ss << "inside value < 0, got " << -tree.background()
737   Вызывает OPENVDB_THROW(ValueError, ss.str())
```

<a id="sym-1871492"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::compMax

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 748 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::compMax(GridOrTreeT & aTree,GridOrTreeT & bTree)
```

AST · строки 748–759

```
750 Операция — using Adapter = TreeAdapter<GridOrTreeT>;
751 Операция — using TreeT = typename Adapter::TreeType;
752 Операция — using ValueT = typename TreeT::ValueType;
753 Операция — struct Local { static inline void op(CombineArgs<ValueT>& args) { args.setResult(composite::max(args.a(), args.b())); } }
758 Вызывает Adapter::tree(aTree).combineExtended(Adapter::tree(bTree), Local::op, /*prune=*/false)
```

<a id="sym-1871493"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::compMax::Local::op

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 754 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::compMax::Local::op(CombineArgs<ValueT> & args)
```

AST · строки 754–756

```
755 Вызывает args.setResult(composite::max(args.a(), args.b()))
```

<a id="sym-1871494"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::compMin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 764 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::compMin(GridOrTreeT & aTree,GridOrTreeT & bTree)
```

AST · строки 764–775

```
766 Операция — using Adapter = TreeAdapter<GridOrTreeT>;
767 Операция — using TreeT = typename Adapter::TreeType;
768 Операция — using ValueT = typename TreeT::ValueType;
769 Операция — struct Local { static inline void op(CombineArgs<ValueT>& args) { args.setResult(composite::min(args.a(), args.b())); } }
774 Вызывает Adapter::tree(aTree).combineExtended(Adapter::tree(bTree), Local::op, /*prune=*/false)
```

<a id="sym-1871495"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::compMin::Local::op

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 770 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::compMin::Local::op(CombineArgs<ValueT> & args)
```

AST · строки 770–772

```
771 Вызывает args.setResult(composite::min(args.a(), args.b()))
```

<a id="sym-1871496"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::compSum

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 780 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::compSum(GridOrTreeT & aTree,GridOrTreeT & bTree)
```

AST · строки 780–790

```
782 Операция — using Adapter = TreeAdapter<GridOrTreeT>;
783 Операция — using TreeT = typename Adapter::TreeType;
784 Операция — struct Local { static inline void op(CombineArgs<typename TreeT::ValueType>& args) { args.setResult(args.a() + args.b()); } }
789 Вызывает Adapter::tree(aTree).combineExtended(Adapter::tree(bTree), Local::op, /*prune=*/false)
```

<a id="sym-1871497"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::compSum::Local::op

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 785 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::compSum::Local::op(CombineArgs<typename TreeT::ValueType> & args)
```

AST · строки 785–787

```
786 Вызывает args.setResult(args.a() + args.b())
```

<a id="sym-1871498"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::compMul

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 795 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::compMul(GridOrTreeT & aTree,GridOrTreeT & bTree)
```

AST · строки 795–810

```
797 Операция — using Adapter = TreeAdapter<GridOrTreeT>;
798 Операция — using TreeT = typename Adapter::TreeType;
799 Операция — using ValueT = typename GridOrTreeT::ValueType;
800 Операция — struct Local { static inline void op(CombineArgs<typename TreeT::ValueType>& args) { if constexpr(std::is_same<ValueT, bool>::value) { args.setResult(args.a() && args.b()); } else { args.setResult(args.a() * args.b()); } } }
809 Вызывает Adapter::tree(aTree).combineExtended(Adapter::tree(bTree), Local::op, /*prune=*/false)
```

<a id="sym-1871499"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::compMul::Local::op

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 801 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::compMul::Local::op(CombineArgs<typename TreeT::ValueType> & args)
```

AST · строки 801–807

```
802 Если (std::is_same<ValueT, bool>::value)
803   Вызывает args.setResult(args.a() && args.b())
804 Иначе
805   Вызывает args.setResult(args.a() * args.b())
```

<a id="sym-1871500"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::compDiv

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 815 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::compDiv(GridOrTreeT & aTree,GridOrTreeT & bTree)
```

AST · строки 815–825

```
817 Операция — using Adapter = TreeAdapter<GridOrTreeT>;
818 Операция — using TreeT = typename Adapter::TreeType;
819 Операция — struct Local { static inline void op(CombineArgs<typename TreeT::ValueType>& args) { args.setResult(composite::divide(args.a(), args.b())); } }
824 Вызывает Adapter::tree(aTree).combineExtended(Adapter::tree(bTree), Local::op, /*prune=*/false)
```

<a id="sym-1871501"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::compDiv::Local::op

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 820 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::compDiv::Local::op(CombineArgs<typename TreeT::ValueType> & args)
```

AST · строки 820–822

```
821 Вызывает args.setResult(composite::divide(args.a(), args.b()))
```

<a id="sym-1871502"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CompReplaceOp::CompReplaceOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 836 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CompReplaceOp::CompReplaceOp(TreeT & _aTree)
```

AST · строки 836–836

```
836 Инициализирует — : aTree(&_aTree)
836 Пустое тело функции.
```

<a id="sym-1871503"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CompReplaceOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 839 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::CompReplaceOp::operator ()(const typename TreeT::ValueOnCIter & iter) const
```

AST · строки 839–844

```
841 Объявляет — CoordBBox bbox;
842 Вызывает iter.getBoundingBox(bbox)
843 Вызывает aTree->fill(bbox, *iter)
```

<a id="sym-1871504"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CompReplaceOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 846 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::CompReplaceOp::operator ()(const typename TreeT::LeafCIter & leafIter) const
```

AST · строки 846–854

```
848 Объявляет — tree::ValueAccessor<TreeT> acc(*aTree);
849 Цикл — for (typename TreeT::LeafCIter::LeafNodeT::ValueOnCIter iter = leafIter->cbeginValueOn(); iter; ++iter)
852   Вызывает acc.setValue(iter.getCoord(), *iter)
```

<a id="sym-1871505"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::compReplace

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 860 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::compReplace(GridOrTreeT & aTree,const GridOrTreeT & bTree)
```

AST · строки 860–878

```
862 Операция — using Adapter = TreeAdapter<GridOrTreeT>;
863 Операция — using TreeT = typename Adapter::TreeType;
864 Операция — using ValueOnCIterT = typename TreeT::ValueOnCIter;
867 Вызывает Adapter::tree(aTree).topologyUnion(Adapter::tree(bTree))
869 Объявляет — CompReplaceOp<TreeT> op(Adapter::tree(aTree));
872 Объявляет — ValueOnCIterT iter = bTree.cbeginValueOn();
873 Вызывает iter.setMaxDepth(iter.getLeafDepth() - 1)
874 Вызывает foreach(iter, op, /*threaded=*/false)
877 Вызывает foreach(Adapter::tree(bTree).cbeginLeaf(), op)
```

<a id="sym-1871506"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::csgUnion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 886 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::csgUnion(GridOrTreeT & a,GridOrTreeT & b,bool prune,bool pruneCancelledTiles)
```

AST · строки 886–898

```
888 Операция — using Adapter = TreeAdapter<GridOrTreeT>;
889 Операция — using TreeT = typename Adapter::TreeType;
890 Объявляет — TreeT &aTree = Adapter::tree(a), &bTree = Adapter::tree(b);
891 Вызывает composite::validateLevelSet(aTree, "A")
892 Вызывает composite::validateLevelSet(bTree, "B")
893 Объявляет — CsgUnionOp<TreeT> op(bTree, Steal());
894 Вызывает op.setPruneCancelledTiles(prune && pruneCancelledTiles)
895 Объявляет — tree::DynamicNodeManager<TreeT> nodeManager(aTree);
896 Вызывает nodeManager.foreachTopDown(op)
897 Если (prune)
897   Вызывает tools::pruneLevelSet(aTree)
```

<a id="sym-1871507"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::csgIntersection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 902 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::csgIntersection(GridOrTreeT & a,GridOrTreeT & b,bool prune,bool pruneCancelledTiles)
```

AST · строки 902–914

```
904 Операция — using Adapter = TreeAdapter<GridOrTreeT>;
905 Операция — using TreeT = typename Adapter::TreeType;
906 Объявляет — TreeT &aTree = Adapter::tree(a), &bTree = Adapter::tree(b);
907 Вызывает composite::validateLevelSet(aTree, "A")
908 Вызывает composite::validateLevelSet(bTree, "B")
909 Объявляет — CsgIntersectionOp<TreeT> op(bTree, Steal());
910 Вызывает op.setPruneCancelledTiles(prune && pruneCancelledTiles)
911 Объявляет — tree::DynamicNodeManager<TreeT> nodeManager(aTree);
912 Вызывает nodeManager.foreachTopDown(op)
913 Если (prune)
913   Вызывает tools::pruneLevelSet(aTree)
```

<a id="sym-1871508"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::csgDifference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 918 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::csgDifference(GridOrTreeT & a,GridOrTreeT & b,bool prune,bool pruneCancelledTiles)
```

AST · строки 918–930

```
920 Операция — using Adapter = TreeAdapter<GridOrTreeT>;
921 Операция — using TreeT = typename Adapter::TreeType;
922 Объявляет — TreeT &aTree = Adapter::tree(a), &bTree = Adapter::tree(b);
923 Вызывает composite::validateLevelSet(aTree, "A")
924 Вызывает composite::validateLevelSet(bTree, "B")
925 Объявляет — CsgDifferenceOp<TreeT> op(bTree, Steal());
926 Вызывает op.setPruneCancelledTiles(prune && pruneCancelledTiles)
927 Объявляет — tree::DynamicNodeManager<TreeT> nodeManager(aTree);
928 Вызывает nodeManager.foreachTopDown(op)
929 Если (prune)
929   Вызывает tools::pruneLevelSet(aTree)
```

<a id="sym-1871509"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::csgUnionCopy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 935 · function

```
GridOrTreeT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::csgUnionCopy(const GridOrTreeT & a,const GridOrTreeT & b)
```

AST · строки 935–944

```
937 Операция — using Adapter = TreeAdapter<GridOrTreeT>;
938 Операция — using TreePtrT = typename Adapter::TreeType::Ptr;
940 Объявляет — TreePtrT output = composite::doCSGCopy<composite::CSG_UNION>( Adapter::tree(a), Adapter::tree(b));
943 Возвращает composite::GridOrTreeConstructor<GridOrTreeT>::construct(a, output)
```

<a id="sym-1871510"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::csgIntersectionCopy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 949 · function

```
GridOrTreeT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::csgIntersectionCopy(const GridOrTreeT & a,const GridOrTreeT & b)
```

AST · строки 949–958

```
951 Операция — using Adapter = TreeAdapter<GridOrTreeT>;
952 Операция — using TreePtrT = typename Adapter::TreeType::Ptr;
954 Объявляет — TreePtrT output = composite::doCSGCopy<composite::CSG_INTERSECTION>( Adapter::tree(a), Adapter::tree(b));
957 Возвращает composite::GridOrTreeConstructor<GridOrTreeT>::construct(a, output)
```

<a id="sym-1871511"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::csgDifferenceCopy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 963 · function

```
GridOrTreeT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::csgDifferenceCopy(const GridOrTreeT & a,const GridOrTreeT & b)
```

AST · строки 963–972

```
965 Операция — using Adapter = TreeAdapter<GridOrTreeT>;
966 Операция — using TreePtrT = typename Adapter::TreeType::Ptr;
968 Объявляет — TreePtrT output = composite::doCSGCopy<composite::CSG_DIFFERENCE>( Adapter::tree(a), Adapter::tree(b));
971 Возвращает composite::GridOrTreeConstructor<GridOrTreeT>::construct(a, output)
```

<a id="sym-1871512"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::compActiveLeafVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Composite.h, строка 999 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::compActiveLeafVoxels(TreeT & srcTree,TreeT & dstTree,OpT op=composite::CopyOp<TreeT> ())
```

AST · строки 999–1002

```
1001 Вызывает composite::doCompActiveLeafVoxels<TreeT, OpT>(srcTree, dstTree, op)
```

<a id="sym-1871513"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::countActiveVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 27 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::countActiveVoxels(const TreeT & tree,bool threaded=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871556)

Комментарий исходника

```
@brief Return the total number of active voxels in the tree.
```

<a id="sym-1871514"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::countActiveVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 33 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::countActiveVoxels(const TreeT & tree,const CoordBBox & bbox,bool threaded=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871557)

Комментарий исходника

```
@brief Return the total number of active voxels in the tree that intersects
a bounding box.
```

<a id="sym-1871515"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::countActiveLeafVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 38 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::countActiveLeafVoxels(const TreeT & tree,bool threaded=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871558)

Комментарий исходника

```
@brief Return the total number of active voxels stored in leaf nodes.
```

<a id="sym-1871516"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::countActiveLeafVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 44 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::countActiveLeafVoxels(const TreeT & tree,const CoordBBox & bbox,bool threaded=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871559)

Комментарий исходника

```
@brief Return the total number of active voxels stored in leaf nodes that intersects
a bounding box.
```

<a id="sym-1871517"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::countInactiveVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 49 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::countInactiveVoxels(const TreeT & tree,bool threaded=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871560)

Комментарий исходника

```
@brief Return the total number of inactive voxels in the tree.
```

<a id="sym-1871518"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::countInactiveLeafVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 54 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::countInactiveLeafVoxels(const TreeT & tree,bool threaded=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871561)

Комментарий исходника

```
@brief Return the total number of inactive voxels stored in leaf nodes.
```

<a id="sym-1871519"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::countActiveTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 59 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::countActiveTiles(const TreeT & tree,bool threaded=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871562)

Комментарий исходника

```
@brief Return the total number of active tiles in the tree.
```

<a id="sym-1871520"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 68 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::memUsage(const TreeT & tree,bool threaded=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871563)

Комментарий исходника

```
@brief Return the total amount of memory in bytes occupied by this tree.
@details  This method returns the total in-core memory usage which can be
different to the maximum possible memory usage for trees which have not
been fully deserialized (via delay-loading). Thus, this is the current
true memory consumption.
```

<a id="sym-1871521"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::memUsageIfLoaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 75 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::memUsageIfLoaded(const TreeT & tree,bool threaded=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871564)

Комментарий исходника

```
@brief Return the deserialized memory usage of this tree. This is not
necessarily equal to the current memory usage (returned by tools::memUsage)
if delay-loading is enabled. See File::open.
```

<a id="sym-1871522"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::minMax

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 81 · prototype

```
math::MinMax<typename TreeT::ValueType> openvdb::OPENVDB_VERSION_NAME::tools::minMax(const TreeT & tree,bool threaded=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871565)

Комментарий исходника

```
@brief Return the minimum and maximum active values in this tree.
@note  Returns zeroVal<ValueType> for empty trees.
```

<a id="sym-1871523"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveVoxelCountOp::ActiveVoxelCountOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 96 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveVoxelCountOp::ActiveVoxelCountOp()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1871524"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveVoxelCountOp::ActiveVoxelCountOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 97 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveVoxelCountOp::ActiveVoxelCountOp(const ActiveVoxelCountOp &,tbb::split)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1871525"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveVoxelCountOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 101 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveVoxelCountOp::operator ()(const NodeT & node,size_t)
```

AST · строки 101–107

```
103 Цикл — for (auto iter = node.cbeginValueOn(); iter; ++iter)
104   Обновляет count операцией += с NodeT::ChildNodeType::NUM_VOXELS
106 Возвращает true
```

<a id="sym-1871526"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveVoxelCountOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 110 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveVoxelCountOp::operator ()(const LeafT & leaf,size_t)
```

AST · строки 110–114

```
112 Обновляет count операцией += с leaf.onVoxelCount()
113 Возвращает false
```

<a id="sym-1871527"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveVoxelCountOp::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 116 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveVoxelCountOp::join(const ActiveVoxelCountOp & other)
```

AST · строки 116–119

```
118 Обновляет count операцией += с other.count
```

<a id="sym-1871528"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveVoxelCountBBoxOp::ActiveVoxelCountBBoxOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 131 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveVoxelCountBBoxOp::ActiveVoxelCountBBoxOp(const CoordBBox & bbox)
```

AST · строки 131–132

```
132 Инициализирует — : mBBox(bbox)
132 Пустое тело функции.
```

<a id="sym-1871529"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveVoxelCountBBoxOp::ActiveVoxelCountBBoxOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 133 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveVoxelCountBBoxOp::ActiveVoxelCountBBoxOp(const ActiveVoxelCountBBoxOp & other,tbb::split)
```

AST · строки 133–134

```
134 Инициализирует — : mBBox(other.mBBox)
134 Пустое тело функции.
```

<a id="sym-1871530"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveVoxelCountBBoxOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 138 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveVoxelCountBBoxOp::operator ()(const NodeT & node,size_t)
```

AST · строки 138–169

```
140 Если (!mBBox.hasOverlap(node.getNodeBoundingBox()))
140   Возвращает false
143 Цикл — for (auto iter = node.cbeginValueOn(); iter; ++iter)
144   Объявляет — CoordBBox bbox(CoordBBox::createCube(iter.getCoord(), NodeT::ChildNodeType::DIM));
146   Если (!bbox.hasOverlap(mBBox))
148     Переходит к следующей итерации — continue;
149   Иначе
149     Если (bbox.isInside(mBBox))
151       Обновляет count операцией += с mBBox.volume()
152     Иначе
152       Если (mBBox.isInside(bbox))
154         Обновляет count операцией += с bbox.volume()
155       Иначе
157         Вызывает bbox.intersect(mBBox)
158         Обновляет count операцией += с bbox.volume()
163 Цикл — for (auto iter = node.cbeginChildOn(); iter; ++iter)
164   Если (mBBox.hasOverlap(iter->getNodeBoundingBox()))
164     Возвращает true
168 Возвращает false
```

<a id="sym-1871531"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveVoxelCountBBoxOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 172 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveVoxelCountBBoxOp::operator ()(const LeafT & leaf,size_t)
```

AST · строки 172–195

```
176 Объявляет — CoordBBox bbox = leaf.getNodeBoundingBox();
178 Если (mBBox.isInside(bbox))
180   Обновляет count операцией += с leaf.onVoxelCount()
181 Иначе
181   Если (!bbox.hasOverlap(mBBox))
183     Возвращает false
184   Иначе
184     Если (leaf.isDense())
186       Вызывает bbox.intersect(mBBox)
187       Обновляет count операцией += с bbox.volume()
188     Иначе
190       Цикл — for (auto i = leaf.cbeginValueOn(); i; ++i)
191         Если (mBBox.isInside(i.getCoord()))
191           Операция — ++count
194 Возвращает false
```

<a id="sym-1871532"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveVoxelCountBBoxOp::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 197 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveVoxelCountBBoxOp::join(const ActiveVoxelCountBBoxOp & other)
```

AST · строки 197–200

```
199 Обновляет count операцией += с other.count
```

<a id="sym-1871533"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::InactiveVoxelCountOp::InactiveVoxelCountOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 214 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::count_internal::InactiveVoxelCountOp::InactiveVoxelCountOp()
```

Явное объявление · строки 214–214

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1871534"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::InactiveVoxelCountOp::InactiveVoxelCountOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 215 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::count_internal::InactiveVoxelCountOp::InactiveVoxelCountOp(const InactiveVoxelCountOp &,tbb::split)
```

AST · строки 215–215

```
215 Пустое тело функции.
```

<a id="sym-1871535"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::InactiveVoxelCountOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 218 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::count_internal::InactiveVoxelCountOp::operator ()(const RootT & root,size_t)
```

AST · строки 218–227

```
220 Цикл — for (auto iter = root.cbeginValueOff(); iter; ++iter)
222   Если (!math::isApproxEqual(*iter, root.background()))
223     Обновляет count операцией += с RootT::ChildNodeType::NUM_VOXELS
226 Возвращает true
```

<a id="sym-1871536"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::InactiveVoxelCountOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 231 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::count_internal::InactiveVoxelCountOp::operator ()(const NodeT & node,size_t)
```

AST · строки 231–239

```
233 Цикл — for (auto iter = node.cbeginValueOff(); iter; ++iter)
234   Если (node.isChildMaskOff(iter.pos()))
235     Обновляет count операцией += с NodeT::ChildNodeType::NUM_VOXELS
238 Возвращает true
```

<a id="sym-1871537"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::InactiveVoxelCountOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 242 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::count_internal::InactiveVoxelCountOp::operator ()(const LeafT & leaf,size_t)
```

AST · строки 242–246

```
244 Обновляет count операцией += с leaf.offVoxelCount()
245 Возвращает false
```

<a id="sym-1871538"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::InactiveVoxelCountOp::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 248 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::count_internal::InactiveVoxelCountOp::join(const InactiveVoxelCountOp & other)
```

AST · строки 248–251

```
250 Обновляет count операцией += с other.count
```

<a id="sym-1871539"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveTileCountOp::ActiveTileCountOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 263 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveTileCountOp::ActiveTileCountOp()
```

Явное объявление · строки 263–263

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1871540"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveTileCountOp::ActiveTileCountOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 264 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveTileCountOp::ActiveTileCountOp(const ActiveTileCountOp &,tbb::split)
```

AST · строки 264–264

```
264 Пустое тело функции.
```

<a id="sym-1871541"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveTileCountOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 267 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveTileCountOp::operator ()(const RootT & root,size_t)
```

AST · строки 267–271

```
269 Цикл — for (auto iter = root.cbeginValueOn(); iter; ++iter)
269   Операция — count++
270 Возвращает true
```

<a id="sym-1871542"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveTileCountOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 275 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveTileCountOp::operator ()(const NodeT & node,size_t)
```

AST · строки 275–279

```
277 Обновляет count операцией += с node.getValueMask().countOn()
278 Возвращает true
```

<a id="sym-1871543"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveTileCountOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 282 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveTileCountOp::operator ()(const LeafT &,size_t)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 282–285

```
284 Возвращает false
```

<a id="sym-1871544"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveTileCountOp::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 287 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::count_internal::ActiveTileCountOp::join(const ActiveTileCountOp & other)
```

AST · строки 287–290

```
289 Обновляет count операцией += с other.count
```

<a id="sym-1871545"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::MemUsageOp::MemUsageOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 302 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::count_internal::MemUsageOp::MemUsageOp(const bool inCoreOnly)
```

AST · строки 302–302

```
302 Инициализирует — : mInCoreOnly(inCoreOnly)
302 Пустое тело функции.
```

<a id="sym-1871546"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::MemUsageOp::MemUsageOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 303 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::count_internal::MemUsageOp::MemUsageOp(const MemUsageOp & other)
```

AST · строки 303–303

```
303 Инициализирует — : mCount(0), mInCoreOnly(other.mInCoreOnly)
303 Пустое тело функции.
```

<a id="sym-1871547"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::MemUsageOp::MemUsageOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 304 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::count_internal::MemUsageOp::MemUsageOp(const MemUsageOp & other,tbb::split)
```

AST · строки 304–304

```
304 Инициализирует — : MemUsageOp(other)
304 Пустое тело функции.
```

<a id="sym-1871548"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::MemUsageOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 307 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::count_internal::MemUsageOp::operator ()(const RootT & root,size_t)
```

AST · строки 307–311

```
309 Обновляет mCount операцией += с sizeof(root)
310 Возвращает true
```

<a id="sym-1871549"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::MemUsageOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 315 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::count_internal::MemUsageOp::operator ()(const NodeT & node,size_t)
```

AST · строки 315–321

```
317 Обновляет mCount операцией += с NodeT::NUM_VALUES * sizeof(typename NodeT::UnionType) + node.getChildMask().memUsage() + node.getValueMask().memUsage() + sizeof(Coord)
320 Возвращает true
```

<a id="sym-1871550"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::MemUsageOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 324 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::count_internal::MemUsageOp::operator ()(const LeafT & leaf,size_t)
```

AST · строки 324–329

```
326 Если (mInCoreOnly)
326   Обновляет mCount операцией += с leaf.memUsage()
327 Иначе
327   Обновляет mCount операцией += с leaf.memUsageIfLoaded()
328 Возвращает false
```

<a id="sym-1871551"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::MemUsageOp::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 331 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::count_internal::MemUsageOp::join(const MemUsageOp & other)
```

AST · строки 331–334

```
333 Обновляет mCount операцией += с other.mCount
```

<a id="sym-1871552"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::MinMaxValuesOp::MinMaxValuesOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 346 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::count_internal::MinMaxValuesOp::MinMaxValuesOp()
```

AST · строки 346–349

```
347 Инициализирует — : min(zeroVal<ValueT>()) , max(zeroVal<ValueT>()) , seen_value(false)
349 Пустое тело функции.
```

<a id="sym-1871553"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::MinMaxValuesOp::MinMaxValuesOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 351 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::count_internal::MinMaxValuesOp::MinMaxValuesOp(const MinMaxValuesOp &,tbb::split)
```

AST · строки 351–352

```
352 Инициализирует — : MinMaxValuesOp()
352 Пустое тело функции.
```

<a id="sym-1871554"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::MinMaxValuesOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 355 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::count_internal::MinMaxValuesOp::operator ()(NodeType & node,size_t)
```

AST · строки 355–376

```
357 Если (auto iter = node.cbeginValueOn())
358   Если (!seen_value)
359     Записывает в seen_value значение true
360     Записывает в min значение max = *iter
361     Операция — ++iter
364   Цикл — for (; iter; ++iter)
365     Объявляет — const ValueT val = *iter;
367     Если (math::cwiseLessThan(val, min))
368       Записывает в min значение val
370     Если (math::cwiseGreaterThan(val, max))
371       Записывает в max значение val
375 Возвращает true
```

<a id="sym-1871555"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::count_internal::MinMaxValuesOp::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 378 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::count_internal::MinMaxValuesOp::join(const MinMaxValuesOp & other)
```

AST · строки 378–395

```
380 Если (!other.seen_value)
380   Возвращает true
382 Если (!seen_value)
383   Записывает в min значение other.min
384   Записывает в max значение other.max
386 Иначе
387   Если (math::cwiseLessThan(other.min, min))
388     Записывает в min значение other.min
389   Если (math::cwiseGreaterThan(other.max, max))
390     Записывает в max значение other.max
393 Записывает в seen_value значение true
394 Возвращает true
```

<a id="sym-1871556"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::countActiveVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 413 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::countActiveVoxels(const TreeT & tree,bool threaded)
```

AST · строки 413–419

```
415 Объявляет — count_internal::ActiveVoxelCountOp<TreeT> op;
416 Объявляет — tree::DynamicNodeManager<const TreeT> nodeManager(tree);
417 Вызывает nodeManager.reduceTopDown(op, threaded)
418 Возвращает op.count
```

<a id="sym-1871557"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::countActiveVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 423 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::countActiveVoxels(const TreeT & tree,const CoordBBox & bbox,bool threaded)
```

AST · строки 423–432

```
425 Если (bbox.empty())
425   Возвращает Index64(0)
426 Иначе
426   Если (bbox == CoordBBox::inf())
426     Возвращает countActiveVoxels(tree, threaded)
428 Объявляет — count_internal::ActiveVoxelCountBBoxOp<TreeT> op(bbox);
429 Объявляет — tree::DynamicNodeManager<const TreeT> nodeManager(tree);
430 Вызывает nodeManager.reduceTopDown(op, threaded)
431 Возвращает op.count
```

<a id="sym-1871558"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::countActiveLeafVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 436 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::countActiveLeafVoxels(const TreeT & tree,bool threaded)
```

AST · строки 436–443

```
438 Объявляет — count_internal::ActiveVoxelCountOp<TreeT> op;
440 Объявляет — tree::LeafManager<const TreeT> leafManager(tree);
441 Вызывает leafManager.reduce(op, threaded)
442 Возвращает op.count
```

<a id="sym-1871559"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::countActiveLeafVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 447 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::countActiveLeafVoxels(const TreeT & tree,const CoordBBox & bbox,bool threaded)
```

AST · строки 447–457

```
449 Если (bbox.empty())
449   Возвращает Index64(0)
450 Иначе
450   Если (bbox == CoordBBox::inf())
450     Возвращает countActiveLeafVoxels(tree, threaded)
452 Объявляет — count_internal::ActiveVoxelCountBBoxOp<TreeT> op(bbox);
454 Объявляет — tree::LeafManager<const TreeT> leafManager(tree);
455 Вызывает leafManager.reduce(op, threaded)
456 Возвращает op.count
```

<a id="sym-1871560"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::countInactiveVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 461 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::countInactiveVoxels(const TreeT & tree,bool threaded)
```

AST · строки 461–467

```
463 Объявляет — count_internal::InactiveVoxelCountOp<TreeT> op;
464 Объявляет — tree::DynamicNodeManager<const TreeT> nodeManager(tree);
465 Вызывает nodeManager.reduceTopDown(op, threaded)
466 Возвращает op.count
```

<a id="sym-1871561"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::countInactiveLeafVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 471 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::countInactiveLeafVoxels(const TreeT & tree,bool threaded)
```

AST · строки 471–478

```
473 Объявляет — count_internal::InactiveVoxelCountOp<TreeT> op;
475 Объявляет — tree::LeafManager<const TreeT> leafManager(tree);
476 Вызывает leafManager.reduce(op, threaded)
477 Возвращает op.count
```

<a id="sym-1871562"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::countActiveTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 482 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::countActiveTiles(const TreeT & tree,bool threaded)
```

AST · строки 482–489

```
484 Объявляет — count_internal::ActiveTileCountOp<TreeT> op;
486 Объявляет — tree::DynamicNodeManager<const TreeT, TreeT::DEPTH-2> nodeManager(tree);
487 Вызывает nodeManager.reduceTopDown(op, threaded)
488 Возвращает op.count
```

<a id="sym-1871563"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 493 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::memUsage(const TreeT & tree,bool threaded)
```

AST · строки 493–499

```
495 Объявляет — count_internal::MemUsageOp<TreeT> op(true);
496 Объявляет — tree::DynamicNodeManager<const TreeT> nodeManager(tree);
497 Вызывает nodeManager.reduceTopDown(op, threaded)
498 Возвращает op.mCount + sizeof(tree)
```

<a id="sym-1871564"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::memUsageIfLoaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 502 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::memUsageIfLoaded(const TreeT & tree,bool threaded)
```

AST · строки 502–513

```
509 Объявляет — count_internal::MemUsageOp<TreeT> op(false);
510 Объявляет — tree::DynamicNodeManager<const TreeT> nodeManager(tree);
511 Вызывает nodeManager.reduceTopDown(op, threaded)
512 Возвращает op.mCount + sizeof(tree)
```

<a id="sym-1871565"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::minMax

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Count.h, строка 516 · function

```
math::MinMax<typename TreeT::ValueType> openvdb::OPENVDB_VERSION_NAME::tools::minMax(const TreeT & tree,bool threaded)
```

AST · строки 516–525

```
518 Операция — using ValueT = typename TreeT::ValueType;
520 Объявляет — count_internal::MinMaxValuesOp<TreeT> op;
521 Объявляет — tree::DynamicNodeManager<const TreeT> nodeManager(tree);
522 Вызывает nodeManager.reduceTopDown(op, threaded)
524 Возвращает math::MinMax<ValueT>(op.min, op.max)
```

<a id="sym-1871566"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::copyToDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 38 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::copyToDense(const GridOrTreeT & sparse,DenseT & dense,bool serial=false)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871608)

<a id="sym-1871567"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::copyFromDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 52 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::copyFromDense(const DenseT & dense,GridOrTreeT & sparse,const typename GridOrTreeT::ValueType & tolerance,bool serial=false)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871614)

<a id="sym-1871568"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DenseBase::coordToOffset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 89 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::DenseBase::coordToOffset(size_t i,size_t j,size_t k) const
```

AST · строки 89–89

```
89 Возвращает i*mX + j*mY + k
```

<a id="sym-1871569"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DenseBase::offsetToLocalCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 95 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::tools::DenseBase::offsetToLocalCoord(size_t n) const
```

AST · строки 95–101

```
97 Объявляет — const size_t x = n / mX;
98 Обновляет n операцией -= с mX*x
99 Объявляет — const size_t y = n / mY;
100 Возвращает Coord(Coord::ValueType(x), Coord::ValueType(y), Coord::ValueType(n - mY*y))
```

<a id="sym-1871570"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DenseBase::xStride

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 105 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::DenseBase::xStride() const
```

AST · строки 105–105

```
105 Возвращает mX
```

<a id="sym-1871571"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DenseBase::yStride

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 109 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::DenseBase::yStride() const
```

AST · строки 109–109

```
109 Возвращает mY
```

<a id="sym-1871572"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DenseBase::zStride

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 113 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::DenseBase::zStride()
```

AST · строки 113–113

```
113 Возвращает 1
```

<a id="sym-1871573"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DenseBase::DenseBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 117 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::DenseBase::DenseBase(const CoordBBox & bbox)
```

AST · строки 117–117

```
117 Инициализирует — : mBBox(bbox), mY(bbox.dim()[2]), mX(mY*bbox.dim()[1])
117 Пустое тело функции.
```

<a id="sym-1871574"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DenseBase::coordToOffset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 136 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::DenseBase::coordToOffset(size_t i,size_t j,size_t k) const
```

AST · строки 136–136

```
136 Возвращает i + j*mY + k*mZ
```

<a id="sym-1871575"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DenseBase::offsetToLocalCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 142 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::tools::DenseBase::offsetToLocalCoord(size_t n) const
```

AST · строки 142–148

```
144 Объявляет — const size_t z = n / mZ;
145 Обновляет n операцией -= с mZ*z
146 Объявляет — const size_t y = n / mY;
147 Возвращает Coord(Coord::ValueType(n - mY*y), Coord::ValueType(y), Coord::ValueType(z))
```

<a id="sym-1871576"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DenseBase::xStride

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 152 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::DenseBase::xStride()
```

AST · строки 152–152

```
152 Возвращает 1
```

<a id="sym-1871577"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DenseBase::yStride

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 156 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::DenseBase::yStride() const
```

AST · строки 156–156

```
156 Возвращает mY
```

<a id="sym-1871578"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DenseBase::zStride

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 160 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::DenseBase::zStride() const
```

AST · строки 160–160

```
160 Возвращает mZ
```

<a id="sym-1871579"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DenseBase::DenseBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 164 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::DenseBase::DenseBase(const CoordBBox & bbox)
```

AST · строки 164–164

```
164 Инициализирует — : mBBox(bbox), mY(bbox.dim()[0]), mZ(mY*bbox.dim()[1])
164 Пустое тело функции.
```

<a id="sym-1871580"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Dense::Dense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 196 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Dense::Dense(const CoordBBox & bbox)
```

AST · строки 196–196

```
196 Инициализирует — : BaseT(bbox)
196 Вызывает this->init()
```

<a id="sym-1871581"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Dense::Dense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 204 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Dense::Dense(const CoordBBox & bbox,const ValueT & value)
```

AST · строки 204–208

```
204 Инициализирует — : BaseT(bbox)
206 Вызывает this->init()
207 Вызывает this->fill(value)
```

<a id="sym-1871582"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Dense::Dense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 219 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Dense::Dense(const CoordBBox & bbox,ValueT * data)
```

AST · строки 219–224

```
219 Инициализирует — : BaseT(bbox), mData(data)
221 Если (BaseT::mBBox.empty())
222   Вызывает OPENVDB_THROW(ValueError, "can't construct a dense grid with an empty bounding box")
```

<a id="sym-1871583"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Dense::Dense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 233 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Dense::Dense(const Coord & dim,const Coord & min=Coord (0))
```

AST · строки 233–237

```
234 Инициализирует — : BaseT(CoordBBox(min, min+dim.offsetBy(-1)))
236 Вызывает this->init()
```

<a id="sym-1871584"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Dense::memoryLayout

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 240 · function

```
MemoryLayout openvdb::OPENVDB_VERSION_NAME::tools::Dense::memoryLayout()
```

AST · строки 240–240

```
240 Возвращает Layout
```

<a id="sym-1871585"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Dense::data

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 244 · function

```
ValueT * openvdb::OPENVDB_VERSION_NAME::tools::Dense::data()
```

AST · строки 244–244

```
244 Возвращает mData
```

<a id="sym-1871586"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Dense::data

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 248 · function

```
const ValueT * openvdb::OPENVDB_VERSION_NAME::tools::Dense::data() const
```

AST · строки 248–248

```
248 Возвращает mData
```

<a id="sym-1871587"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Dense::bbox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 252 · function

```
const CoordBBox & openvdb::OPENVDB_VERSION_NAME::tools::Dense::bbox() const
```

Границы Ctags · строки 252–252

```
252 Возвращает BaseT::mBBox
```

<a id="sym-1871588"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Dense::origin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 255 · function

```
const Coord & openvdb::OPENVDB_VERSION_NAME::tools::Dense::origin() const
```

Возвращает результат BaseT::mBBox.min без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 255–255

```
255 Возвращает BaseT::mBBox.min()
```

<a id="sym-1871589"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Dense::valueCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 258 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::Dense::valueCount() const
```

Возвращает результат BaseT::mBBox.volume без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–258

```
258 Возвращает BaseT::mBBox.volume()
```

<a id="sym-1871590"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Dense::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 261 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Dense::setValue(size_t offset,const ValueT & value)
```

AST · строки 261–261

```
261 Записывает в mData[offset] значение value
```

<a id="sym-1871591"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Dense::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 264 · function

```
const ValueT & openvdb::OPENVDB_VERSION_NAME::tools::Dense::getValue(size_t offset) const
```

Возвращает результат индексирования mData значением offset. Проверка допустимости индекса внутри оператора [] зависит от типа mData.

Границы Ctags · строки 264–264

```
264 Возвращает mData[offset]
```

<a id="sym-1871592"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Dense::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 267 · function

```
ValueT & openvdb::OPENVDB_VERSION_NAME::tools::Dense::getValue(size_t offset)
```

Возвращает результат индексирования mData значением offset. Проверка допустимости индекса внутри оператора [] зависит от типа mData.

Границы Ctags · строки 267–267

```
267 Возвращает mData[offset]
```

<a id="sym-1871593"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Dense::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 271 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Dense::setValue(size_t i,size_t j,size_t k,const ValueT & value)
```

AST · строки 271–274

```
273 Записывает в mData[BaseT::coordToOffset(i,j,k)] значение value
```

<a id="sym-1871594"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Dense::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 279 · function

```
const ValueT & openvdb::OPENVDB_VERSION_NAME::tools::Dense::getValue(size_t i,size_t j,size_t k) const
```

Границы Ctags · строки 279–282

```
281 Возвращает mData[BaseT::coordToOffset(i,j,k)]
```

<a id="sym-1871595"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Dense::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 287 · function

```
ValueT & openvdb::OPENVDB_VERSION_NAME::tools::Dense::getValue(size_t i,size_t j,size_t k)
```

Границы Ctags · строки 287–290

```
289 Возвращает mData[BaseT::coordToOffset(i,j,k)]
```

<a id="sym-1871596"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Dense::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 294 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Dense::setValue(const Coord & xyz,const ValueT & value)
```

AST · строки 294–297

```
296 Записывает в mData[this->coordToOffset(xyz)] значение value
```

<a id="sym-1871597"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Dense::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 301 · function

```
const ValueT & openvdb::OPENVDB_VERSION_NAME::tools::Dense::getValue(const Coord & xyz) const
```

Границы Ctags · строки 301–304

```
303 Возвращает mData[this->coordToOffset(xyz)]
```

<a id="sym-1871598"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Dense::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 309 · function

```
ValueT & openvdb::OPENVDB_VERSION_NAME::tools::Dense::getValue(const Coord & xyz)
```

Границы Ctags · строки 309–312

```
311 Возвращает mData[this->coordToOffset(xyz)]
```

<a id="sym-1871599"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Dense::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 315 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Dense::fill(const ValueT & value)
```

AST · строки 315–320

```
317 Объявляет — size_t size = this->valueCount();
318 Объявляет — ValueT* a = mData;
319 Цикл с условием — while(size--)
319   Записывает в *a++ значение value
```

<a id="sym-1871600"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Dense::coordToOffset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 328 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::Dense::coordToOffset(const Coord & xyz) const
```

AST · строки 328–334

```
330 Вызывает OPENVDB_ASSERT(BaseT::mBBox.isInside(xyz))
331 Возвращает BaseT::coordToOffset(size_t(xyz[0]-BaseT::mBBox.min()[0]), size_t(xyz[1]-BaseT::mBBox.min()[1]), size_t(xyz[2]-BaseT::mBBox.min()[2]))
```

<a id="sym-1871601"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Dense::offsetToCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 337 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::tools::Dense::offsetToCoord(size_t n) const
```

AST · строки 337–340

```
339 Возвращает this->offsetToLocalCoord(n) + BaseT::mBBox.min()
```

<a id="sym-1871602"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Dense::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 343 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::Dense::memUsage() const
```

AST · строки 343–346

```
345 Возвращает sizeof(*this) + BaseT::mBBox.volume() * sizeof(ValueType)
```

<a id="sym-1871603"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Dense::print

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 350 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Dense::print(const std::string & name="",std::ostream & os=std::cout) const
```

AST · строки 350–361

```
352 Объявляет — const Coord dim = BaseT::mBBox.dim();
353 Операция — os << "Dense Grid"
354 Если (!name.empty())
354   Операция — os << " \"" << name << "\""
355 Вызывает util::printBytes(os, this->memUsage(), ":\n  Memory footprint:     ")
356 Операция — os << "  Dimensions of grid  :   " << dim[0] << " x " << dim[1] << " x " << dim[2] << "\n"
357 Операция — os << "  Number of voxels:       " << util::formattedInt(this->valueCount()) << "\n"
358 Операция — os << "  Bounding box of voxels: " << BaseT::mBBox << "\n"
359 Операция — os << "  Memory layout:          " << (Layout == LayoutZYX ? "ZYX (" : "XYZ (dis") << "similar to VDB)\n"
```

<a id="sym-1871604"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Dense::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 365 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Dense::init()
```

AST · строки 365–372

```
367 Если (BaseT::mBBox.empty())
368   Вызывает OPENVDB_THROW(ValueError, "can't construct a dense grid with an empty bounding box")
370 Вызывает mArray.reset(new ValueT[BaseT::mBBox.volume()])
371 Записывает в mData значение mArray.get()
```

<a id="sym-1871605"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CopyToDense::CopyToDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 395 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CopyToDense::CopyToDense(const TreeT & tree,DenseT & dense)
```

AST · строки 395–396

```
396 Инициализирует — : mRoot(&(tree.root())), mDense(&dense)
396 Пустое тело функции.
```

<a id="sym-1871606"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CopyToDense::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 398 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::CopyToDense::copy(bool serial=false) const
```

AST · строки 398–405

```
400 Если (serial)
401   Вызывает mRoot->copyToDense(mDense->bbox(), *mDense)
402 Иначе
403   Вызывает tbb::parallel_for(mDense->bbox(), *this)
```

<a id="sym-1871607"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CopyToDense::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 408 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::CopyToDense::operator ()(const CoordBBox & bbox) const
```

Передаёт управление mRoot->copyToDense с аргументами bbox, *mDense. Сам вызов записан как отдельная инструкция.

AST · строки 408–411

```
410 Вызывает mRoot->copyToDense(bbox, *mDense)
```

<a id="sym-1871608"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::copyToDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 422 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::copyToDense(const GridOrTreeT & sparse,DenseT & dense,bool serial)
```

AST · строки 422–429

```
424 Операция — using Adapter = TreeAdapter<GridOrTreeT>;
425 Операция — using TreeT = typename Adapter::TreeType;
427 Объявляет — CopyToDense<TreeT, DenseT> op(Adapter::constTree(sparse), dense);
428 Вызывает op.copy(serial)
```

<a id="sym-1871609"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CopyFromDense::CopyFromDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 454 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CopyFromDense::CopyFromDense(const DenseT & dense,TreeT & tree,const ValueT & tolerance)
```

AST · строки 454–461

```
455 Инициализирует — : mDense(&dense), mTree(&tree), mBlocks(nullptr), mTolerance(tolerance), mAccessor(tree.empty() ? nullptr : new AccessorT(tree))
460 Пустое тело функции.
```

<a id="sym-1871610"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CopyFromDense::CopyFromDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 462 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CopyFromDense::CopyFromDense(const CopyFromDense & other)
```

AST · строки 462–469

```
463 Инициализирует — : mDense(other.mDense), mTree(other.mTree), mBlocks(other.mBlocks), mTolerance(other.mTolerance), mAccessor(other.mAccessor.get() == nullptr ? nullptr : new AccessorT(*mTree))
468 Пустое тело функции.
```

<a id="sym-1871611"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CopyFromDense::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 472 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::CopyFromDense::copy(bool serial=false)
```

AST · строки 472–512

```
474 Записывает в mBlocks значение new std::vector<Block>()
475 Объявляет — const CoordBBox& bbox = mDense->bbox();
477 Цикл — for (CoordBBox sub=bbox; sub.min()[0] <= bbox.max()[0]; sub.min()[0] = sub.max()[0] + 1)
478   Цикл — for (sub.min()[1] = bbox.min()[1]; sub.min()[1] <= bbox.max()[1]; sub.min()[1] = sub.max()[1] + 1)
481     Цикл — for (sub.min()[2] = bbox.min()[2]; sub.min()[2] <= bbox.max()[2]; sub.min()[2] = sub.max()[2] + 1)
484       Записывает в sub.max() значение Coord::minComponent(bbox.max(), (sub.min()&(~(LeafT::DIM-1u))).offsetBy(LeafT::DIM-1u))
486       Вызывает mBlocks->push_back(Block(sub))
492 Если (serial)
493   Вызывает (*this)(tbb::blocked_range<size_t>(0, mBlocks->size()))
494 Иначе
495   Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, mBlocks->size()), *this)
499 Объявляет — tree::ValueAccessor<TreeT> acc(*mTree);
500 Цикл — for (size_t m=0, size = mBlocks->size(); m<size; ++m)
501   Объявляет — Block& block = (*mBlocks)[m];
502   Если (block.leaf)
503     Вызывает acc.addLeaf(block.leaf)
504   Иначе
504     Если (block.tile.second)
505       Вызывает acc.addTile(1, block.bbox.min(), block.tile.first, true)
508 Операция — delete mBlocks
509 Записывает в mBlocks значение nullptr
511 Вызывает tools::pruneTiles(*mTree, mTolerance)
```

<a id="sym-1871612"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CopyFromDense::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 516 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::CopyFromDense::operator ()(const tbb::blocked_range<size_t> & r) const
```

AST · строки 516–548

```
518 Вызывает OPENVDB_ASSERT(mBlocks)
519 Объявляет — LeafT* leaf = new LeafT();
521 Цикл — for (size_t m=r.begin(), n=0, end = r.end(); m != end; ++m, ++n)
523   Объявляет — Block& block = (*mBlocks)[m];
524   Объявляет — const CoordBBox &bbox = block.bbox;
526   Если (mAccessor.get() == nullptr)
527     Вызывает leaf->fill(mTree->background(), false)
528   Иначе
529     Если (const LeafT* target = mAccessor->probeConstLeaf(bbox.min()))
530       Записывает в (*leaf) значение (*target)
531     Иначе
532       Объявляет — ValueT value = zeroVal<ValueT>();
533       Объявляет — bool state = mAccessor->probeValue(bbox.min(), value);
534       Вызывает leaf->fill(value, state)
538   Вызывает leaf->copyFromDense(bbox, *mDense, mTree->background(), mTolerance)
540   Если (!leaf->isConstant(block.tile.first, block.tile.second, mTolerance))
541     Вызывает leaf->setOrigin(bbox.min() & (~(LeafT::DIM - 1)))
542     Записывает в block.leaf значение leaf
543     Записывает в leaf значение new LeafT()
547 Операция — delete leaf
```

<a id="sym-1871613"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CopyFromDense::Block::Block

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 555 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CopyFromDense::Block::Block(const CoordBBox & b)
```

AST · строки 555–555

```
555 Инициализирует — : bbox(b), leaf(nullptr)
555 Пустое тело функции.
```

<a id="sym-1871614"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::copyFromDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Dense.h, строка 569 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::copyFromDense(const DenseT & dense,GridOrTreeT & sparse,const typename GridOrTreeT::ValueType & tolerance,bool serial)
```

AST · строки 569–577

```
572 Операция — using Adapter = TreeAdapter<GridOrTreeT>;
573 Операция — using TreeT = typename Adapter::TreeType;
575 Объявляет — CopyFromDense<TreeT, DenseT> op(dense, Adapter::tree(sparse), tolerance);
576 Вызывает op.copy(serial)
```

<a id="sym-1871615"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::extractSparseTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 91 · prototype

```
OpType::ResultTreeType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::extractSparseTree(const DenseType & dense,const OpType & functor,const typename OpType::ResultValueType & background,bool threaded=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871625)

<a id="sym-1871616"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::extractSparseTreeWithMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 117 · prototype

```
DSConverter<DenseType,MaskTreeType>::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::extractSparseTreeWithMask(const DenseType & dense,const MaskTreeType & mask,const typename DenseType::ValueType & background,bool threaded=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871632)

<a id="sym-1871617"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::transformDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 144 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::transformDense(Dense<ValueT,openvdb::tools::LayoutZYX> & dense,const openvdb::CoordBBox & bbox,const OpType & op,bool parallel=true)
```

Комментарий исходника

```
Apply a point-wise functor to the intersection of a dense grid and a given bounding box
@param dense A dense grid to be transformed
@param bbox  Index space bounding box, define region where the transformation is applied
@param op    A functor that acts on the dense grid value type
@param parallel Used to select multithreaded or single threaded
Minimally, the @c op class has to support a @c operator() method,
@code
// Square values in a grid
struct Op
{
ValueT operator()(const ValueT& in) const
{
// do work
ValueT result = in * in;

return result;
}
};
@endcode
NB: only Dense grids with memory layout zxy are supported
```

<a id="sym-1871618"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::compositeToDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 161 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::compositeToDense(Dense<typename TreeT::ValueType,LayoutZYX> & dense,const TreeT & source,const TreeT & alpha,const typename TreeT::ValueType beta,const typename TreeT::ValueType strength,bool threaded=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871661)

Комментарий исходника

```
@brief Composite data from a sparse tree into a dense array of the same value type.
@param dense    Dense grid to be altered by the operation
@param source   Sparse data to composite into @c dense
@param alpha    Sparse Alpha mask used in compositing operations.
@param beta     Constant multiplier on src
@param strength Constant multiplier on alpha
@param threaded Enable threading for this operation.
```

<a id="sym-1871619"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SparseExtractor::SparseExtractor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 196 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::SparseExtractor::SparseExtractor(const DenseType & dense,const OpType & functor,const ResultValueType background)
```

AST · строки 196–203

```
197 Инициализирует — : mDense(dense), mFunctor(functor), mBackground(background), mBBox(dense.bbox()), mWidth(ResultLeafNodeType::DIM), mMask( new ResultTreeType(mBackground))
203 Пустое тело функции.
```

<a id="sym-1871620"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SparseExtractor::SparseExtractor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 205 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::SparseExtractor::SparseExtractor(const DenseType & dense,const openvdb::math::CoordBBox & bbox,const OpType & functor,const ResultValueType background)
```

AST · строки 205–219

```
208 Инициализирует — : mDense(dense), mFunctor(functor), mBackground(background), mBBox(bbox), mWidth(ResultLeafNodeType::DIM), mMask( new ResultTreeType(mBackground))
216 Если (!dense.bbox().isInside(mBBox))
217   Вызывает OPENVDB_THROW(ValueError, "Data extraction window out of bound")
```

<a id="sym-1871621"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SparseExtractor::SparseExtractor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 221 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::SparseExtractor::SparseExtractor(SparseExtractor & other,tbb::split)
```

AST · строки 221–227

```
221 Инициализирует — : mDense(other.mDense), mFunctor(other.mFunctor), mBackground(other.mBackground), mBBox(other.mBBox), mWidth(other.mWidth), mMask(new ResultTreeType(mBackground)), mMin(other.mMin)
227 Пустое тело функции.
```

<a id="sym-1871622"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SparseExtractor::extract

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 229 · function

```
ResultTreeType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::SparseExtractor::extract(bool threaded=true)
```

AST · строки 229–269

```
236 Объявляет — openvdb::math::Coord padded_min = mBBox.min();
237 Объявляет — openvdb::math::Coord padded_max = mBBox.max();
240 Обновляет padded_min операцией &= с ~(mWidth - 1)
241 Обновляет padded_max операцией &= с ~(mWidth - 1)
243 Обновляет padded_max[0] операцией += с mWidth - 1
244 Обновляет padded_max[1] операцией += с mWidth - 1
245 Обновляет padded_max[2] операцией += с mWidth - 1
251 Объявляет — const Index xleafCount = ( padded_max.x() - padded_min.x() + 1 ) / mWidth;
252 Объявляет — const Index yleafCount = ( padded_max.y() - padded_min.y() + 1 ) / mWidth;
253 Объявляет — const Index zleafCount = ( padded_max.z() - padded_min.z() + 1 ) / mWidth;
255 Записывает в mMin значение padded_min
257 Объявляет — Range3d leafRange(0, xleafCount, 1, 0, yleafCount, 1, 0, zleafCount, 1);
262 Если (threaded)
263   Вызывает tbb::parallel_reduce(leafRange, *this)
264 Иначе
265   Вызывает (*this)(leafRange)
268 Возвращает mMask
```

<a id="sym-1871623"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SparseExtractor::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 271 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::SparseExtractor::operator ()(const Range3d & range)
```

AST · строки 271–375

```
273 Объявляет — ResultLeafNodeType* leaf = nullptr;
276 Объявляет — const Index imin = range.pages().begin();
277 Объявляет — const Index imax = range.pages().end();
279 Объявляет — const Index jmin = range.rows().begin();
280 Объявляет — const Index jmax = range.rows().end();
282 Объявляет — const Index kmin = range.cols().begin();
283 Объявляет — const Index kmax = range.cols().end();
289 Цикл — for (Index i = imin; i < imax; ++i)
290   Цикл — for (Index j = jmin; j < jmax; ++j)
291     Цикл — for (Index k = kmin; k < kmax; ++k)
294       Объявляет — const openvdb::math::Coord origin = mMin + openvdb::math::Coord(mWidth * i, mWidth * j, mWidth * k );
299       Если (leaf == nullptr)
300         Записывает в leaf значение new ResultLeafNodeType(origin, mBackground)
301       Иначе
302         Вызывает leaf->setOrigin(origin)
303         Вызывает leaf->fill(mBackground)
304         Вызывает leaf->setValuesOff()
309       Объявляет — openvdb::math::CoordBBox localBBox = leaf->getNodeBoundingBox();
314       Вызывает localBBox.intersect(mBBox)
318       Если (localBBox.empty())
318         Переходит к следующей итерации — continue;
321       Объявляет — const openvdb::math::Coord start = localBBox.getStart();
322       Объявляет — const openvdb::math::Coord end = localBBox.getEnd();
327       Если (mDense.memoryLayout() == openvdb::tools::LayoutZYX)
329         Объявляет — openvdb::math::Coord ijk;
330         Объявляет — Index offset;
331         Объявляет — const DenseValueType* dp;
332         Цикл — for (ijk[0] = start.x(); ijk[0] < end.x(); ++ijk[0] )
333           Цикл — for (ijk[1] = start.y(); ijk[1] < end.y(); ++ijk[1] )
334             Цикл — for (ijk[2] = start.z(), offset = ResultLeafNodeType::coordToOffset(ijk), dp = &mDense.getValue(ijk); ijk[2] < end.z(); ++ijk[2], ++offset, ++dp)
339               Вызывает mFunctor(*dp, offset, leaf)
344       Иначе
346         Объявляет — openvdb::math::Coord ijk;
347         Объявляет — const DenseValueType* dp;
348         Цикл — for (ijk[2] = start.z(); ijk[2] < end.z(); ++ijk[2])
349           Цикл — for (ijk[1] = start.y(); ijk[1] < end.y(); ++ijk[1])
350             Цикл — for (ijk[0] = start.x(), dp = &mDense.getValue(ijk); ijk[0] < end.x(); ++ijk[0], ++dp)
354               Вызывает mFunctor(*dp, ijk, leaf)
363       Если (!leaf->isEmpty())
364         Вызывает mMask->addLeaf(leaf)
365         Записывает в leaf значение nullptr
374 Операция — delete leaf
```

<a id="sym-1871624"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SparseExtractor::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 377 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::SparseExtractor::join(SparseExtractor & rhs)
```

Передаёт управление mMask->merge с аргументами *rhs.mMask. Сам вызов записан как отдельная инструкция.

AST · строки 377–379

```
378 Вызывает mMask->merge(*rhs.mMask)
```

<a id="sym-1871625"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::extractSparseTree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 385 · function

```
OpType::ResultTreeType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::extractSparseTree(const DenseType & dense,const OpType & functor,const typename OpType::ResultValueType & background,bool threaded)
```

AST · строки 385–396

```
393 Объявляет — SparseExtractor<OpType, DenseType> extractor(dense, functor, background);
395 Возвращает extractor.extract(threaded)
```

<a id="sym-1871626"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SparseMaskedExtractor::SparseMaskedExtractor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 417 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::SparseMaskedExtractor::SparseMaskedExtractor(const DenseType & dense,const ResultValueType & background,const MaskLeafVec & leafVec)
```

AST · строки 417–424

```
420 Инициализирует — : mDense(dense), mBackground(background), mBBox(dense.bbox()), mLeafVec(leafVec), mResult(new ResultTreeType(mBackground))
424 Пустое тело функции.
```

<a id="sym-1871627"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SparseMaskedExtractor::SparseMaskedExtractor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 426 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::SparseMaskedExtractor::SparseMaskedExtractor(const SparseMaskedExtractor & other,tbb::split)
```

AST · строки 426–429

```
426 Инициализирует — : mDense(other.mDense), mBackground(other.mBackground), mBBox(other.mBBox), mLeafVec(other.mLeafVec), mResult( new ResultTreeType(mBackground))
429 Пустое тело функции.
```

<a id="sym-1871628"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SparseMaskedExtractor::extract

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 431 · function

```
ResultTreeType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::SparseMaskedExtractor::extract(bool threaded=true)
```

AST · строки 431–442

```
433 Объявляет — tbb::blocked_range<size_t> range(0, mLeafVec.size());
435 Если (threaded)
436   Вызывает tbb::parallel_reduce(range, *this)
437 Иначе
438   Вызывает (*this)(range)
441 Возвращает mResult
```

<a id="sym-1871629"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SparseMaskedExtractor::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 446 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::SparseMaskedExtractor::operator ()(const tbb::blocked_range<size_t> & range)
```

AST · строки 446–534

```
448 Объявляет — ResultLeafNodeType* leaf = nullptr;
453 Цикл — for (size_t idx = range.begin(); idx < range.end(); ++ idx)
455   Объявляет — const typename MaskTree::LeafNodeType* maskLeaf = mLeafVec[idx];
459   Объявляет — openvdb::math::CoordBBox localBBox = maskLeaf->getNodeBoundingBox();
463   Вызывает localBBox.intersect(mBBox)
467   Если (localBBox.empty())
467     Переходит к следующей итерации — continue;
471   Если (leaf == nullptr)
472     Записывает в leaf значение new ResultLeafNodeType(maskLeaf->origin(), mBackground)
473   Иначе
474     Вызывает leaf->setOrigin(maskLeaf->origin())
475     Вызывает leaf->fill(mBackground)
476     Вызывает leaf->setValuesOff()
482   Объявляет — const openvdb::math::Coord start = localBBox.getStart();
483   Объявляет — const openvdb::math::Coord end = localBBox.getEnd();
485   Объявляет — openvdb::math::Coord ijk;
487   Если (mDense.memoryLayout() == openvdb::tools::LayoutZYX && maskLeaf->isDense())
490     Объявляет — Index offset;
491     Объявляет — const DenseValueType* src;
492     Цикл — for (ijk[0] = start.x(); ijk[0] < end.x(); ++ijk[0] )
493       Цикл — for (ijk[1] = start.y(); ijk[1] < end.y(); ++ijk[1] )
494         Цикл — for (ijk[2] = start.z(), offset = ResultLeafNodeType::coordToOffset(ijk), src = &mDense.getValue(ijk); ijk[2] < end.z(); ++ijk[2], ++offset, ++src)
500           Вызывает leaf->setValueOn(offset, *src)
506   Иначе
508     Объявляет — Index offset;
509     Цикл — for (ijk[0] = start.x(); ijk[0] < end.x(); ++ijk[0] )
510       Цикл — for (ijk[1] = start.y(); ijk[1] < end.y(); ++ijk[1] )
511         Цикл — for (ijk[2] = start.z(), offset = ResultLeafNodeType::coordToOffset(ijk); ijk[2] < end.z(); ++ijk[2], ++offset)
515           Если (maskLeaf->isValueOn(offset))
516             Объявляет — const ResultValueType denseValue = mDense.getValue(ijk);
517             Вызывает leaf->setValueOn(offset, denseValue)
525   Если (!leaf->isEmpty())
526     Вызывает mResult->addLeaf(leaf)
527     Записывает в leaf значение nullptr
533 Операция — delete leaf
```

<a id="sym-1871630"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SparseMaskedExtractor::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 536 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::SparseMaskedExtractor::join(SparseMaskedExtractor & rhs)
```

Передаёт управление mResult->merge с аргументами *rhs.mResult. Сам вызов записан как отдельная инструкция.

AST · строки 536–538

```
537 Вызывает mResult->merge(*rhs.mResult)
```

<a id="sym-1871631"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ExtractAll::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 560 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ExtractAll::operator ()(const DenseValueType & a,const CoordOrIndex & offset,ResultLeafNodeType * leaf) const
```

Передаёт управление leaf->setValueOn с аргументами offset, a. Сам вызов записан как отдельная инструкция.

AST · строки 560–563

```
562 Вызывает leaf->setValueOn(offset, a)
```

<a id="sym-1871632"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::extractSparseTreeWithMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 569 · function

```
DSConverter<DenseType,MaskTreeType>::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::extractSparseTreeWithMask(const DenseType & dense,const MaskTreeType & maskProxy,const typename DenseType::ValueType & background,bool threaded)
```

AST · строки 569–637

```
574 Операция — using LeafExtractor = SparseMaskedExtractor<DenseType, MaskTreeType>;
575 Операция — using DenseValueType = typename LeafExtractor::DenseValueType;
576 Операция — using ResultTreeType = typename LeafExtractor::ResultTreeType;
577 Операция — using MaskLeafVec = typename LeafExtractor::MaskLeafVec;
578 Операция — using MaskTree = typename LeafExtractor::MaskTree;
579 Операция — using MaskLeafCIter = typename LeafExtractor::MaskLeafCIter;
580 Операция — using ExtractionRule = ExtractAll<ResultTreeType, DenseValueType>;
584 Объявляет — MaskTree maskTree(maskProxy, false, TopologyCopy());
588 Объявляет — const size_t leafCount = maskTree.leafCount();
589 Объявляет — MaskLeafVec leafarray(leafCount);
590 Объявляет — MaskLeafCIter leafiter = maskTree.cbeginLeaf();
591 Цикл — for (size_t n = 0; n != leafCount; ++n, ++leafiter)
592   Записывает в leafarray[n] значение leafiter.getLeaf()
598 Объявляет — LeafExtractor leafextractor(dense, background, leafarray);
599 Объявляет — typename ResultTreeType::Ptr resultTree = leafextractor.extract(threaded);
609 Объявляет — typename MaskTreeType::ValueOnCIter tileIter(maskProxy);
610 Вызывает tileIter.setMaxDepth(MaskTreeType::ValueOnCIter::LEAF_DEPTH - 1)
614 Если (!tileIter)
614   Возвращает resultTree
616 Объявляет — ExtractionRule allrule;
621 Объявляет — CoordBBox bbox;
622 Цикл — for ( ; tileIter; ++tileIter)
626   Вызывает tileIter.getBoundingBox(bbox)
627   Вызывает bbox.intersect(dense.bbox())
629   Если (bbox.empty())
629     Переходит к следующей итерации — continue;
631   Объявляет — SparseExtractor<ExtractionRule, DenseType> copyData(dense, bbox, allrule, background);
632   Объявляет — typename ResultTreeType::Ptr fromTileTree = copyData.extract(threaded);
633   Вызывает resultTree->merge(*fromTileTree)
636 Возвращает resultTree
```

<a id="sym-1871633"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DenseTransformer::DenseTransformer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 658 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::DenseTransformer::DenseTransformer(DenseT & dense,const openvdb::math::CoordBBox & bbox,const OpType & functor)
```

AST · строки 658–664

```
658 Инициализирует — : mDense(dense), mOp(functor), mBBox(dense.bbox())
663 Вызывает mBBox.intersect(bbox)
```

<a id="sym-1871634"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DenseTransformer::DenseTransformer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 666 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::DenseTransformer::DenseTransformer(const DenseTransformer & other)
```

AST · строки 666–667

```
666 Инициализирует — : mDense(other.mDense), mOp(other.mOp), mBBox(other.mBBox)
667 Пустое тело функции.
```

<a id="sym-1871635"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DenseTransformer::apply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 669 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::DenseTransformer::apply(bool threaded=true)
```

AST · строки 669–688

```
673 Если (mBBox.empty())
673   Завершает вызов без значения
676 Объявляет — const openvdb::math::Coord start = mBBox.getStart();
677 Объявляет — const openvdb::math::Coord end = mBBox.getEnd();
680 Объявляет — const RangeType range(start.x(), end.x(), 1, start.y(), end.y(), 1);
683 Если (threaded)
684   Вызывает tbb::parallel_for(range, *this)
685 Иначе
686   Вызывает (*this)(range)
```

<a id="sym-1871636"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::DenseTransformer::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 690 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::DenseTransformer::operator ()(const RangeType & range) const
```

AST · строки 690–710

```
695 Объявляет — const size_t zlength = size_t(mBBox.max().z() - mBBox.min().z() + 1);
697 Объявляет — const IntType imin = range.rows().begin();
698 Объявляет — const IntType imax = range.rows().end();
699 Объявляет — const IntType jmin = range.cols().begin();
700 Объявляет — const IntType jmax = range.cols().end();
703 Объявляет — openvdb::math::Coord xyz(imin, jmin, mBBox.min().z());
704 Цикл — for (xyz[0] = imin; xyz[0] != imax; ++xyz[0])
705   Цикл — for (xyz[1] = jmin; xyz[1] != jmax; ++xyz[1])
707     Вызывает mOp.transform(mDense, xyz, zlength)
```

<a id="sym-1871637"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ContiguousOp::ContiguousOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 720 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::ContiguousOp::ContiguousOp(const PointWiseOp & op)
```

AST · строки 720–720

```
720 Инициализирует — : mOp(op)
720 Пустое тело функции.
```

<a id="sym-1871638"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ContiguousOp::transform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 723 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::ContiguousOp::transform(DenseT & dense,openvdb::math::Coord & ijk,size_t size) const
```

AST · строки 723–730

```
725 Объявляет — ValueT* dp = const_cast<ValueT*>(&dense.getValue(ijk));
727 Цикл — for (size_t offset = 0; offset < size; ++offset)
728   Записывает в dp[offset] значение mOp(dp[offset])
```

<a id="sym-1871639"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::transformDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 739 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::transformDense(Dense<ValueT,openvdb::tools::LayoutZYX> & dense,const openvdb::CoordBBox & bbox,const PointwiseOpT & functor,bool parallel)
```

AST · строки 739–752

```
743 Операция — using OpT = ContiguousOp<ValueT, PointwiseOpT>;
747 Объявляет — OpT op(functor);
750 Объявляет — DenseTransformer<ValueT, OpT> transformer(dense, bbox, op);
751 Вызывает transformer.apply(parallel)
```

<a id="sym-1871640"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::SparseToDenseCompositor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 768 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::SparseToDenseCompositor(DenseT & dense,const TreeT & source,const TreeT & alpha,const ValueT beta,const ValueT strength)
```

AST · строки 768–771

```
769 Инициализирует — : mDense(dense), mSource(source), mAlpha(alpha), mBeta(beta), mStrength(strength)
771 Пустое тело функции.
```

<a id="sym-1871641"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::SparseToDenseCompositor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 773 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::SparseToDenseCompositor(const SparseToDenseCompositor & other)
```

AST · строки 773–775

```
773 Инициализирует — : mDense(other.mDense), mSource(other.mSource), mAlpha(other.mAlpha), mBeta(other.mBeta), mStrength(other.mStrength)
775 Пустое тело функции.
```

<a id="sym-1871642"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::sparseComposite

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 778 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::sparseComposite(bool threaded)
```

AST · строки 778–830

```
780 Объявляет — const ValueT beta = mBeta;
781 Объявляет — const ValueT strength = mStrength;
785 Объявляет — MaskTreeT maskTree(mSource, false /*background*/, openvdb::TopologyCopy());
786 Вызывает maskTree.topologyUnion(mAlpha)
791 Объявляет — openvdb::tree::LeafManager<const MaskTreeT> maskLeafs(maskTree);
792 Вызывает maskLeafs.foreach(*this, threaded)
797 Объявляет — typename MaskTreeT::ValueOnCIter citer = maskTree.cbeginValueOn();
798 Вызывает citer.setMaxDepth(MaskTreeT::ValueOnCIter::LEAF_DEPTH - 1)
800 Если (!citer)
800   Завершает вызов без значения
802 Объявляет — typename tree::ValueAccessor<const TreeT> alphaAccessor(mAlpha);
803 Объявляет — typename tree::ValueAccessor<const TreeT> sourceAccessor(mSource);
805 Цикл — for (; citer; ++citer)
807   Объявляет — const openvdb::math::Coord org = citer.getCoord();
811   Объявляет — const ValueT alphaValue = alphaAccessor.getValue(org);
812   Объявляет — const ValueT sourceValue = sourceAccessor.getValue(org);
814   Если (openvdb::math::isZero(alphaValue) && openvdb::math::isZero(sourceValue))
815     Переходит к следующей итерации — continue;
819   Объявляет — openvdb::math::CoordBBox localBBox = citer.getBoundingBox();
820   Вызывает localBBox.intersect(mDense.bbox())
824   Если (localBBox.empty())
824     Переходит к следующей итерации — continue;
827   Вызывает compositeFromTile(mDense, localBBox, sourceValue, alphaValue, beta, strength, threaded)
```

<a id="sym-1871643"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 834 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::operator ()(const MaskLeafT & maskLeaf,size_t) const
```

AST · строки 834–879

```
836 Операция — using ULeaf = UniformLeaf;
837 Объявляет — openvdb::math::CoordBBox localBBox = maskLeaf.getNodeBoundingBox();
838 Вызывает localBBox.intersect(mDense.bbox())
842 Если (localBBox.empty())
842   Завершает вызов без значения
844 Объявляет — const openvdb::math::Coord org = maskLeaf.origin();
845 Объявляет — const LeafT* alphaLeaf = mAlpha.probeLeaf(org);
846 Объявляет — const LeafT* sourceLeaf = mSource.probeLeaf(org);
848 Если (!sourceLeaf)
851   Объявляет — ULeaf uniformSource(mSource.getValue(org));
853   Если (!alphaLeaf)
856     Объявляет — ULeaf uniformAlpha(mAlpha.getValue(org));
858     Вызывает compositeFromLeaf(mDense, localBBox, uniformSource, uniformAlpha, mBeta, mStrength)
860   Иначе
862     Вызывает compositeFromLeaf(mDense, localBBox, uniformSource, *alphaLeaf, mBeta, mStrength)
865 Иначе
866   Если (!alphaLeaf)
869     Объявляет — ULeaf uniformAlpha(mAlpha.getValue(org));
871     Вызывает compositeFromLeaf(mDense, localBBox, *sourceLeaf, uniformAlpha, mBeta, mStrength)
873   Иначе
875     Вызывает compositeFromLeaf(mDense, localBBox, *sourceLeaf, *alphaLeaf, mBeta, mStrength)
```

<a id="sym-1871644"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::compositeFromLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 883 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::compositeFromLeaf(DenseT & dense,const openvdb::math::CoordBBox & bbox,const LeafT1 & source,const LeafT2 & alpha,const ValueT beta,const ValueT strength)
```

AST · строки 883–927

```
887 Операция — using IntType = openvdb::math::Coord::ValueType;
889 Объявляет — const ValueT sbeta = strength * beta;
890 Объявляет — openvdb::math::Coord ijk = bbox.min();
893 Если (alpha.isDense() /*all active values*/)
896   Объявляет — const IntType size = bbox.max().z() + 1 - bbox.min().z();
898   Цикл — for (ijk[0] = bbox.min().x(); ijk[0] < bbox.max().x() + 1; ++ijk[0])
899     Цикл — for (ijk[1] = bbox.min().y(); ijk[1] < bbox.max().y() + 1; ++ijk[1])
901       Объявляет — ValueT* d = const_cast<ValueT*>(&dense.getValue(ijk));
902       Объявляет — const ValueT* a = &alpha.getValue(ijk);
903       Объявляет — const ValueT* s = &source.getValue(ijk);
905       Цикл — for (IntType idx = 0; idx < size; ++idx)
906         Записывает в d[idx] значение CompositeMethod::apply(d[idx], a[idx], s[idx], strength, beta, sbeta)
911 Иначе
915   Цикл — for (ijk[0] = bbox.min().x(); ijk[0] < bbox.max().x() + 1; ++ijk[0])
916     Цикл — for (ijk[1] = bbox.min().y(); ijk[1] < bbox.max().y() + 1; ++ijk[1])
917       Цикл — for (ijk[2] = bbox.min().z(); ijk[2] < bbox.max().z() + 1; ++ijk[2])
919         Если (alpha.isValueOn(ijk))
920           Вызывает dense.setValue(ijk, CompositeMethod::apply(dense.getValue(ijk), alpha.getValue(ijk), source.getValue(ijk), strength, beta, sbeta))
```

<a id="sym-1871645"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::compositeFromTile

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 929 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::compositeFromTile(DenseT & dense,openvdb::math::CoordBBox & bbox,const ValueT & sourceValue,const ValueT & alphaValue,const ValueT & beta,const ValueT & strength,bool threaded)
```

AST · строки 929–940

```
934 Операция — using TileTransformer = UniformTransformer;
935 Объявляет — TileTransformer functor(sourceValue, alphaValue, beta, strength);
939 Вызывает transformDense(dense, bbox, functor, threaded)
```

<a id="sym-1871646"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::denseComposite

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 942 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::denseComposite(bool threaded)
```

AST · строки 942–960

```
946 Объявляет — const openvdb::math::CoordBBox& bbox = mDense.bbox();
948 Объявляет — Range3d range(bbox.min().x(), bbox.max().x(), LeafT::DIM, bbox.min().y(), bbox.max().y(), LeafT::DIM, bbox.min().z(), bbox.max().z(), LeafT::DIM);
955 Если (threaded)
956   Вызывает tbb::parallel_for(range, *this)
957 Иначе
958   Вызывает (*this)(range)
```

<a id="sym-1871647"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 964 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::operator ()(const Range3d & range) const
```

AST · строки 964–998

```
968 Объявляет — typename tree::ValueAccessor<const TreeT> alphaAccessor(mAlpha);
969 Объявляет — typename tree::ValueAccessor<const TreeT> sourceAccessor(mSource);
971 Объявляет — const ValueT strength = mStrength;
972 Объявляет — const ValueT beta = mBeta;
973 Объявляет — const ValueT sbeta = strength * beta;
976 Объявляет — const Index imin = range.pages().begin();
977 Объявляет — const Index imax = range.pages().end();
979 Объявляет — const Index jmin = range.rows().begin();
980 Объявляет — const Index jmax = range.rows().end();
982 Объявляет — const Index kmin = range.cols().begin();
983 Объявляет — const Index kmax = range.cols().end();
985 Объявляет — openvdb::Coord ijk;
986 Цикл — for (ijk[0] = imin; ijk[0] < imax; ++ijk[0])
987   Цикл — for (ijk[1] = jmin; ijk[1] < jmax; ++ijk[1])
988     Цикл — for (ijk[2] = kmin; ijk[2] < kmax; ++ijk[2])
989       Объявляет — const ValueT d_old = mDense.getValue(ijk);
990       Объявляет — const ValueT& alpha = alphaAccessor.getValue(ijk);
991       Объявляет — const ValueT& src = sourceAccessor.getValue(ijk);
993       Вызывает mDense.setValue(ijk, CompositeMethod::apply(d_old, alpha, src, strength, beta, sbeta))
```

<a id="sym-1871648"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::UniformTransformer::UniformTransformer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 1007 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::UniformTransformer::UniformTransformer(const ValueT & source,const ValueT & alpha,const ValueT & _beta,const ValueT & _strength)
```

AST · строки 1007–1011

```
1008 Инициализирует — : mSource(source), mAlpha(alpha), mBeta(_beta), mStrength(_strength), mSBeta(_strength * _beta)
1011 Пустое тело функции.
```

<a id="sym-1871649"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::UniformTransformer::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 1013 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::UniformTransformer::operator ()(const ValueT & input) const
```

Возвращает результат CompositeMethod::apply с аргументами input, mAlpha, mSource, mStrength, mBeta, mSBeta. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1013–1016

```
1015 Возвращает CompositeMethod::apply(input, mAlpha, mSource, mStrength, mBeta, mSBeta)
```

<a id="sym-1871650"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::UniformLeaf::UniformLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 1037 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::UniformLeaf::UniformLeaf(const ValueT & value)
```

AST · строки 1037–1037

```
1037 Инициализирует — : BaseT(init(value))
1037 Пустое тело функции.
```

<a id="sym-1871651"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::UniformLeaf::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 1039 · function

```
const BaseT openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::UniformLeaf::init(const ValueT & value)
```

AST · строки 1039–1045

```
1040 Объявляет — BaseT tmp;
1041 Цикл — for (openvdb::Index i = 0; i < LeafT::DIM; ++i)
1042   Записывает в tmp.mValues[i] значение value
1044 Возвращает tmp
```

<a id="sym-1871652"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::UniformLeaf::isDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 1047 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::UniformLeaf::isDense() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1047–1047

```
1047 Возвращает true
```

<a id="sym-1871653"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::UniformLeaf::isValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 1048 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::UniformLeaf::isValueOn(openvdb::math::Coord &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1048–1048

```
1048 Возвращает true
```

<a id="sym-1871654"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::UniformLeaf::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 1050 · function

```
const ValueT & openvdb::OPENVDB_VERSION_NAME::tools::SparseToDenseCompositor::UniformLeaf::getValue(const openvdb::math::Coord &) const
```

Возвращает результат индексирования BaseT::mValues значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа BaseT::mValues.

Границы Ctags · строки 1050–1050

```
1050 Возвращает BaseT::mValues[0]
```

<a id="sym-1871655"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ds::OpOver::apply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 1069 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ds::OpOver::apply(const ValueT u,const ValueT alpha,const ValueT v,const ValueT strength,const ValueT beta,const ValueT)
```

AST · строки 1069–1074

```
1074 Возвращает (u + strength * alpha * (beta * v - u))
```

<a id="sym-1871656"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ds::OpAdd::apply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 1080 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ds::OpAdd::apply(const ValueT u,const ValueT alpha,const ValueT v,const ValueT,const ValueT,const ValueT sbeta)
```

AST · строки 1080–1085

```
1085 Возвращает (u + sbeta * alpha * v)
```

<a id="sym-1871657"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ds::OpSub::apply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 1091 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ds::OpSub::apply(const ValueT u,const ValueT alpha,const ValueT v,const ValueT,const ValueT,const ValueT sbeta)
```

AST · строки 1091–1096

```
1096 Возвращает (u - sbeta * alpha * v)
```

<a id="sym-1871658"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ds::OpMin::apply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 1102 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ds::OpMin::apply(const ValueT u,const ValueT alpha,const ValueT v,const ValueT s,const ValueT beta,const ValueT)
```

AST · строки 1102–1107

```
1107 Возвращает ( ( 1 - s * alpha) * u + s * alpha * std::min(u, beta * v) )
```

<a id="sym-1871659"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ds::OpMax::apply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 1113 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ds::OpMax::apply(const ValueT u,const ValueT alpha,const ValueT v,const ValueT s,const ValueT beta,const ValueT)
```

AST · строки 1113–1118

```
1118 Возвращает ( ( 1 - s * alpha ) * u + s * alpha * std::min(u, beta * v) )
```

<a id="sym-1871660"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::ds::OpMult::apply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 1124 · function

```
ValueT openvdb::OPENVDB_VERSION_NAME::tools::ds::OpMult::apply(const ValueT u,const ValueT alpha,const ValueT v,const ValueT s,const ValueT,const ValueT sbeta)
```

AST · строки 1124–1129

```
1129 Возвращает ( ( 1 + alpha * (sbeta * v - s)) * u )
```

<a id="sym-1871661"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::compositeToDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/DenseSparseTools.h, строка 1162 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::compositeToDense(Dense<typename TreeT::ValueType,LayoutZYX> & dense,const TreeT & source,const TreeT & alpha,const typename TreeT::ValueType beta,const typename TreeT::ValueType strength,bool threaded)
```

AST · строки 1162–1186

```
1169 Операция — using ValueT = typename TreeT::ValueType;
1170 Операция — using Translator = ds::CompositeFunctorTranslator<OpT, ValueT>;
1171 Операция — using Method = typename Translator::OpT;
1173 Если (openvdb::math::isZero(strength))
1173   Завершает вызов без значения
1175 Объявляет — SparseToDenseCompositor<Method, TreeT> tool(dense, source, alpha, beta, strength);
1177 Если (openvdb::math::isZero(alpha.background()) && openvdb::math::isZero(source.background()))
1181   Вызывает tool.sparseComposite(threaded)
1182 Иначе
1184   Вызывает tool.denseComposite(threaded)
```

<a id="sym-1871662"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::checkLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 67 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::checkLevelSet(const GridType & grid,size_t number=9)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871761)

<a id="sym-1871663"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::checkFogVolume

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 91 · prototype

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::checkFogVolume(const GridType & grid,size_t number=6)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871778)

<a id="sym-1871664"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::uniqueInactiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 103 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::uniqueInactiveValues(const GridType & grid,std::vector<typename GridType::ValueType> & values,size_t numValues)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871807)

<a id="sym-1871665"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckNan::CheckNan

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 120 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CheckNan::CheckNan()
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-1871666"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckNan::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 123 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckNan::operator ()(const ElementType & v) const
```

Возвращает результат std::isnan с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает std::isnan(v)
```

<a id="sym-1871667"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckNan::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 128 · function

```
std::enable_if<VecTraits<T>::IsVec,bool>::type openvdb::OPENVDB_VERSION_NAME::tools::CheckNan::operator ()(const T & v) const
```

AST · строки 128–132

```
130 Цикл — for (int i=0; i<VecTraits<T>::Size; ++i)
130   Если ((*this)(v[i]))
130     Возвращает true
131 Возвращает false
```

<a id="sym-1871668"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckNan::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 135 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckNan::operator ()(const TreeIterT & iter) const
```

AST · строки 135–135

```
135 Возвращает (*this)(*iter)
```

<a id="sym-1871669"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckNan::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 138 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckNan::operator ()(const VoxelIterT & iter) const
```

AST · строки 138–138

```
138 Возвращает (*this)(*iter)
```

<a id="sym-1871670"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckNan::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 141 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::CheckNan::str() const
```

AST · строки 141–141

```
141 Возвращает "NaN"
```

<a id="sym-1871671"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckInf::CheckInf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 159 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CheckInf::CheckInf()
```

AST · строки 159–159

```
159 Пустое тело функции.
```

<a id="sym-1871672"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckInf::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 162 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckInf::operator ()(const ElementType & v) const
```

Возвращает результат std::isinf с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–162

```
162 Возвращает std::isinf(v)
```

<a id="sym-1871673"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckInf::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 167 · function

```
std::enable_if<VecTraits<T>::IsVec,bool>::type openvdb::OPENVDB_VERSION_NAME::tools::CheckInf::operator ()(const T & v) const
```

AST · строки 167–171

```
169 Цикл — for (int i=0; i<VecTraits<T>::Size; ++i)
169   Если ((*this)(v[i]))
169     Возвращает true
170 Возвращает false
```

<a id="sym-1871674"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckInf::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 174 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckInf::operator ()(const TreeIterT & iter) const
```

AST · строки 174–174

```
174 Возвращает (*this)(*iter)
```

<a id="sym-1871675"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckInf::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 177 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckInf::operator ()(const VoxelIterT & iter) const
```

AST · строки 177–177

```
177 Возвращает (*this)(*iter)
```

<a id="sym-1871676"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckInf::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 180 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::CheckInf::str() const
```

AST · строки 180–180

```
180 Возвращает "infinite"
```

<a id="sym-1871677"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckFinite::CheckFinite

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 197 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CheckFinite::CheckFinite()
```

AST · строки 197–197

```
197 Пустое тело функции.
```

<a id="sym-1871678"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckFinite::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 200 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckFinite::operator ()(const ElementType & v) const
```

AST · строки 200–200

```
200 Возвращает !std::isfinite(v)
```

<a id="sym-1871679"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckFinite::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 205 · function

```
std::enable_if<VecTraits<T>::IsVec,bool>::type openvdb::OPENVDB_VERSION_NAME::tools::CheckFinite::operator ()(const T & v) const
```

AST · строки 205–208

```
206 Цикл — for (int i=0; i<VecTraits<T>::Size; ++i)
206   Если ((*this)(v[i]))
206     Возвращает true
207 Возвращает false
```

<a id="sym-1871680"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckFinite::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 211 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckFinite::operator ()(const TreeIterT & iter) const
```

AST · строки 211–211

```
211 Возвращает (*this)(*iter)
```

<a id="sym-1871681"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckFinite::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 214 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckFinite::operator ()(const VoxelIterT & iter) const
```

AST · строки 214–214

```
214 Возвращает (*this)(*iter)
```

<a id="sym-1871682"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckFinite::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 217 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::CheckFinite::str() const
```

AST · строки 217–217

```
217 Возвращает "not finite"
```

<a id="sym-1871683"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckMagnitude::CheckMagnitude

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 235 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CheckMagnitude::CheckMagnitude(const ElementType & a,const ElementType & t=math::Tolerance<ElementType>::value ())
```

AST · строки 235–239

```
237 Инициализирует — : absVal(math::Abs(a)), tolVal(math::Abs(t))
238 Пустое тело функции.
```

<a id="sym-1871684"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckMagnitude::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 243 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckMagnitude::operator ()(const ElementType & v) const
```

AST · строки 243–246

```
245 Возвращает math::Abs(math::Abs(v) - absVal) > tolVal
```

<a id="sym-1871685"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckMagnitude::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 251 · function

```
std::enable_if<VecTraits<T>::IsVec,bool>::type openvdb::OPENVDB_VERSION_NAME::tools::CheckMagnitude::operator ()(const T & v) const
```

AST · строки 251–255

```
253 Цикл — for (int i=0; i<VecTraits<T>::Size; ++i)
253   Если ((*this)(v[i]))
253     Возвращает true
254 Возвращает false
```

<a id="sym-1871686"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckMagnitude::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 258 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckMagnitude::operator ()(const TreeIterT & iter) const
```

AST · строки 258–258

```
258 Возвращает (*this)(*iter)
```

<a id="sym-1871687"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckMagnitude::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 261 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckMagnitude::operator ()(const VoxelIterT & iter) const
```

AST · строки 261–261

```
261 Возвращает (*this)(*iter)
```

<a id="sym-1871688"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckMagnitude::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 264 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::CheckMagnitude::str() const
```

AST · строки 264–269

```
266 Объявляет — std::ostringstream ss;
267 Операция — ss << "not equal to +/-"<<absVal<<" with a tolerance of "<<tolVal
268 Возвращает ss.str()
```

<a id="sym-1871689"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckRange::CheckRange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 290 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CheckRange::CheckRange(const ElementType & _min,const ElementType & _max)
```

AST · строки 290–295

```
290 Инициализирует — : minVal(_min), maxVal(_max)
292 Если (minVal > maxVal)
293   Вызывает OPENVDB_THROW(ValueError, "CheckRange: Invalid range (min > max)")
```

<a id="sym-1871690"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckRange::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 298 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckRange::operator ()(const ElementType & v) const
```

AST · строки 298–302

```
300 Возвращает (MinInclusive ? v<minVal : v<=minVal) || (MaxInclusive ? v>maxVal : v>=maxVal)
```

<a id="sym-1871691"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckRange::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 307 · function

```
std::enable_if<VecTraits<T>::IsVec,bool>::type openvdb::OPENVDB_VERSION_NAME::tools::CheckRange::operator ()(const T & v) const
```

AST · строки 307–310

```
308 Цикл — for (int i=0; i<VecTraits<T>::Size; ++i)
308   Если ((*this)(v[i]))
308     Возвращает true
309 Возвращает false
```

<a id="sym-1871692"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckRange::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 313 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckRange::operator ()(const TreeIterT & iter) const
```

AST · строки 313–313

```
313 Возвращает (*this)(*iter)
```

<a id="sym-1871693"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckRange::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 316 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckRange::operator ()(const VoxelIterT & iter) const
```

AST · строки 316–316

```
316 Возвращает (*this)(*iter)
```

<a id="sym-1871694"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckRange::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 319 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::CheckRange::str() const
```

AST · строки 319–325

```
321 Объявляет — std::ostringstream ss;
322 Операция — ss << "outside the value range " << (MinInclusive ? "[" : "]") << minVal << "," << maxVal << (MaxInclusive ? "]" : "[")
324 Возвращает ss.str()
```

<a id="sym-1871695"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckMin::CheckMin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 344 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CheckMin::CheckMin(const ElementType & _min)
```

AST · строки 344–344

```
344 Инициализирует — : minVal(_min)
344 Пустое тело функции.
```

<a id="sym-1871696"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckMin::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 347 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckMin::operator ()(const ElementType & v) const
```

Результат определяет оператор < для левого операнда v и правого операнда minVal.

AST · строки 347–347

```
347 Возвращает v<minVal
```

<a id="sym-1871697"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckMin::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 352 · function

```
std::enable_if<VecTraits<T>::IsVec,bool>::type openvdb::OPENVDB_VERSION_NAME::tools::CheckMin::operator ()(const T & v) const
```

AST · строки 352–355

```
353 Цикл — for (int i=0; i<VecTraits<T>::Size; ++i)
353   Если ((*this)(v[i]))
353     Возвращает true
354 Возвращает false
```

<a id="sym-1871698"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckMin::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 358 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckMin::operator ()(const TreeIterT & iter) const
```

AST · строки 358–358

```
358 Возвращает (*this)(*iter)
```

<a id="sym-1871699"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckMin::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 361 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckMin::operator ()(const VoxelIterT & iter) const
```

AST · строки 361–361

```
361 Возвращает (*this)(*iter)
```

<a id="sym-1871700"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckMin::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 364 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::CheckMin::str() const
```

AST · строки 364–369

```
366 Объявляет — std::ostringstream ss;
367 Операция — ss << "smaller than "<<minVal
368 Возвращает ss.str()
```

<a id="sym-1871701"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckMax::CheckMax

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 388 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CheckMax::CheckMax(const ElementType & _max)
```

AST · строки 388–388

```
388 Инициализирует — : maxVal(_max)
388 Пустое тело функции.
```

<a id="sym-1871702"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckMax::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 391 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckMax::operator ()(const ElementType & v) const
```

Результат определяет оператор > для левого операнда v и правого операнда maxVal.

AST · строки 391–391

```
391 Возвращает v>maxVal
```

<a id="sym-1871703"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckMax::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 396 · function

```
std::enable_if<VecTraits<T>::IsVec,bool>::type openvdb::OPENVDB_VERSION_NAME::tools::CheckMax::operator ()(const T & v) const
```

AST · строки 396–399

```
397 Цикл — for (int i=0; i<VecTraits<T>::Size; ++i)
397   Если ((*this)(v[i]))
397     Возвращает true
398 Возвращает false
```

<a id="sym-1871704"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckMax::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 402 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckMax::operator ()(const TreeIterT & iter) const
```

AST · строки 402–402

```
402 Возвращает (*this)(*iter)
```

<a id="sym-1871705"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckMax::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 405 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckMax::operator ()(const VoxelIterT & iter) const
```

AST · строки 405–405

```
405 Возвращает (*this)(*iter)
```

<a id="sym-1871706"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckMax::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 408 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::CheckMax::str() const
```

AST · строки 408–413

```
410 Объявляет — std::ostringstream ss;
411 Операция — ss << "larger than "<<maxVal
412 Возвращает ss.str()
```

<a id="sym-1871707"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckNormGrad::CheckNormGrad

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 440 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CheckNormGrad::CheckNormGrad(const GridT & grid,const ValueType & _min,const ValueType & _max)
```

AST · строки 440–452

```
441 Инициализирует — : acc(grid.getConstAccessor()) , invdx2(ValueType(1.0/math::Pow2(grid.voxelSize()[0]))) , minVal2(_min*_min) , maxVal2(_max*_max)
446 Если ( !grid.hasUniformVoxels() )
447   Вызывает OPENVDB_THROW(ValueError, "CheckNormGrad: The transform must have uniform scale")
449 Если (_min > _max)
450   Вызывает OPENVDB_THROW(ValueError, "CheckNormGrad: Invalid range (min > max)")
```

<a id="sym-1871708"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckNormGrad::CheckNormGrad

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 454 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CheckNormGrad::CheckNormGrad(const CheckNormGrad & other)
```

AST · строки 454–460

```
455 Инициализирует — : acc(other.acc.tree()) , invdx2(other.invdx2) , minVal2(other.minVal2) , maxVal2(other.maxVal2)
459 Пустое тело функции.
```

<a id="sym-1871709"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckNormGrad::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 463 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckNormGrad::operator ()(const ValueType & v) const
```

AST · строки 463–463

```
463 Возвращает v<minVal2 || v>maxVal2
```

<a id="sym-1871710"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckNormGrad::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 467 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckNormGrad::operator ()(const TreeIterT &) const
```

AST · строки 467–467

```
467 Возвращает (*this)(ValueType(0))
```

<a id="sym-1871711"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckNormGrad::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 471 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckNormGrad::operator ()(const VoxelIterT & iter) const
```

AST · строки 471–475

```
473 Объявляет — const Coord ijk = iter.getCoord();
474 Возвращает (*this)(invdx2 * math::ISGradientNormSqrd<GradScheme>::result(acc, ijk))
```

<a id="sym-1871712"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckNormGrad::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 478 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::CheckNormGrad::str() const
```

AST · строки 478–483

```
480 Объявляет — std::ostringstream ss;
481 Операция — ss << "outside the range of NormGrad ["<<math::Sqrt(minVal2)<<","<<math::Sqrt(maxVal2)<<"]"
482 Возвращает ss.str()
```

<a id="sym-1871713"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckEikonal::CheckEikonal

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 509 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CheckEikonal::CheckEikonal(const GridT & grid,const ValueType & _min,const ValueType & _max)
```

AST · строки 509–518

```
510 Инициализирует — : stencil(grid), minVal(_min), maxVal(_max)
512 Если ( !grid.hasUniformVoxels() )
513   Вызывает OPENVDB_THROW(ValueError, "CheckEikonal: The transform must have uniform scale")
515 Если (minVal > maxVal)
516   Вызывает OPENVDB_THROW(ValueError, "CheckEikonal: Invalid range (min > max)")
```

<a id="sym-1871714"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckEikonal::CheckEikonal

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 520 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CheckEikonal::CheckEikonal(const CheckEikonal & other)
```

AST · строки 520–523

```
521 Инициализирует — : stencil(other.stencil.grid()), minVal(other.minVal), maxVal(other.maxVal)
522 Пустое тело функции.
```

<a id="sym-1871715"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckEikonal::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 526 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckEikonal::operator ()(const ValueType & v) const
```

AST · строки 526–526

```
526 Возвращает v<minVal || v>maxVal
```

<a id="sym-1871716"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckEikonal::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 530 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckEikonal::operator ()(const TreeIterT &) const
```

AST · строки 530–530

```
530 Возвращает (*this)(ValueType(0))
```

<a id="sym-1871717"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckEikonal::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 534 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckEikonal::operator ()(const VoxelIterT & iter) const
```

AST · строки 534–539

```
536 Вызывает stencil.moveTo(iter)
537 Если (!stencil.zeroCrossing())
537   Возвращает false
538 Возвращает (*this)(stencil.normSqGrad())
```

<a id="sym-1871718"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckEikonal::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 542 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::CheckEikonal::str() const
```

AST · строки 542–547

```
544 Объявляет — std::ostringstream ss;
545 Операция — ss << "outside the range of NormGrad ["<<minVal<<","<<maxVal<<"]"
546 Возвращает ss.str()
```

<a id="sym-1871719"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckDivergence::CheckDivergence

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 572 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CheckDivergence::CheckDivergence(const GridT & grid,const ValueType & _min,const ValueType & _max)
```

AST · строки 572–586

```
575 Инициализирует — : acc(grid.getConstAccessor()) , invdx(ValueType(1.0/grid.voxelSize()[0])) , minVal(_min) , maxVal(_max)
580 Если ( !grid.hasUniformVoxels() )
581   Вызывает OPENVDB_THROW(ValueError, "CheckDivergence: The transform must have uniform scale")
583 Если (minVal > maxVal)
584   Вызывает OPENVDB_THROW(ValueError, "CheckDivergence: Invalid range (min > max)")
```

<a id="sym-1871720"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckDivergence::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 588 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckDivergence::operator ()(const ElementType & v) const
```

AST · строки 588–588

```
588 Возвращает v<minVal || v>maxVal
```

<a id="sym-1871721"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckDivergence::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 592 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckDivergence::operator ()(const TreeIterT &) const
```

AST · строки 592–592

```
592 Возвращает (*this)(ElementType(0))
```

<a id="sym-1871722"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckDivergence::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 596 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::CheckDivergence::operator ()(const VoxelIterT & iter) const
```

AST · строки 596–600

```
598 Объявляет — const Coord ijk = iter.getCoord();
599 Возвращает (*this)(invdx * math::ISDivergence<DiffScheme>::result(acc, ijk))
```

<a id="sym-1871723"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckDivergence::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 603 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::CheckDivergence::str() const
```

AST · строки 603–608

```
605 Объявляет — std::ostringstream ss;
606 Операция — ss << "outside the range of divergence ["<<minVal<<","<<maxVal<<"]"
607 Возвращает ss.str()
```

<a id="sym-1871724"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::Diagnose

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 624 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::Diagnose(const GridT & grid)
```

AST · строки 624–627

```
624 Инициализирует — : mGrid(&grid), mMask(new MaskType()), mCount(0)
626 Вызывает mMask->setTransform(grid.transformPtr()->copy())
```

<a id="sym-1871725"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::check

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 630 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::check(const CheckT & check,bool updateMask=false,bool checkVoxels=true,bool checkTiles=true,bool checkBackground=true)
```

AST · строки 630–644

```
636 Объявляет — typename MaskType::TreeType* mask = updateMask ? &(mMask->tree()) : nullptr;
637 Объявляет — CheckValues<CheckT> cc(mask, mGrid, check);
638 Объявляет — std::ostringstream ss;
639 Если (checkBackground)
639   Операция — ss << cc.checkBackground()
640 Если (checkTiles)
640   Операция — ss << cc.checkTiles()
641 Если (checkVoxels)
641   Операция — ss << cc.checkVoxels()
642 Обновляет mCount операцией += с cc.mCount
643 Возвращает ss.str()
```

<a id="sym-1871726"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::mask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 650 · function

```
MaskType::ConstPtr openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::mask() const
```

AST · строки 650–650

```
650 Возвращает mMask
```

<a id="sym-1871727"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::mask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 651 · function

```
MaskType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::mask()
```

AST · строки 651–651

```
651 Возвращает mMask
```

<a id="sym-1871728"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::valueCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 656 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::valueCount() const
```

Возвращает результат mMask->activeVoxelCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 656–656

```
656 Возвращает mMask->activeVoxelCount()
```

<a id="sym-1871729"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::failureCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 661 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::failureCount() const
```

AST · строки 661–661

```
661 Возвращает mCount
```

<a id="sym-1871730"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 664 · function

```
const GridT & openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::grid() const
```

Границы Ctags · строки 664–664

```
664 Возвращает *mGrid
```

<a id="sym-1871731"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 667 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::clear()
```

AST · строки 667–667

```
667 Записывает в mMask значение new MaskType()
667 Записывает в mCount значение 0
```

<a id="sym-1871732"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::Diagnose

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 671 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::Diagnose(const Diagnose &)
```

Комментарий исходника

```
disallow copy construction and copy by assignment!
```

<a id="sym-1871733"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 672 · prototype

```
Diagnose & openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::operator =(const Diagnose &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1871734"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::CheckValues::CheckValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 691 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::CheckValues::CheckValues(MaskT * mask,const GridT * grid,const CheckT & check)
```

AST · строки 691–698

```
692 Инициализирует — : mOwnsMask(false) , mMask(mask) , mGrid(grid) , mCheck(check) , mCount(0)
697 Пустое тело функции.
```

<a id="sym-1871735"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::CheckValues::CheckValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 699 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::CheckValues::CheckValues(CheckValues & other,tbb::split)
```

AST · строки 699–706

```
700 Инициализирует — : mOwnsMask(true) , mMask(other.mMask ? new MaskT() : nullptr) , mGrid(other.mGrid) , mCheck(other.mCheck) , mCount(0)
705 Пустое тело функции.
```

<a id="sym-1871736"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::CheckValues::~CheckValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 707 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::CheckValues::~CheckValues()
```

AST · строки 707–707

```
707 Если (mOwnsMask)
707   Операция — delete mMask
```

<a id="sym-1871737"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::CheckValues::checkBackground

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 709 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::CheckValues::checkBackground()
```

AST · строки 709–717

```
711 Объявляет — std::ostringstream ss;
712 Если (mCheck(mGrid->background()))
713   Операция — ++mCount
714   Операция — ss << "Background is " + mCheck.str() << std::endl
716 Возвращает ss.str()
```

<a id="sym-1871738"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::CheckValues::checkTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 719 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::CheckValues::checkTiles()
```

AST · строки 719–734

```
721 Объявляет — std::ostringstream ss;
722 Объявляет — const Index64 n = mCount;
723 Объявляет — typename CheckT::TileIterT i(mGrid->tree());
724 Цикл — for (i.setMaxDepth(GridT::TreeType::RootNodeType::LEVEL - 1); i; ++i)
725   Если (mCheck(i))
726     Операция — ++mCount
727     Если (mMask)
727       Вызывает mMask->fill(i.getBoundingBox(), true, true)
730 Если (const Index64 m = mCount - n)
731   Операция — ss << m << " tile" << (m==1 ? " is " : "s are ") + mCheck.str() << std::endl
733 Возвращает ss.str()
```

<a id="sym-1871739"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::CheckValues::checkVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 736 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::CheckValues::checkVoxels()
```

AST · строки 736–746

```
738 Объявляет — std::ostringstream ss;
739 Объявляет — LeafManagerT leafs(mGrid->tree());
740 Объявляет — const Index64 n = mCount;
741 Вызывает tbb::parallel_reduce(leafs.leafRange(), *this)
742 Если (const Index64 m = mCount - n)
743   Операция — ss << m << " voxel" << (m==1 ? " is " : "s are ") + mCheck.str() << std::endl
745 Возвращает ss.str()
```

<a id="sym-1871740"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::CheckValues::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 748 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::CheckValues::operator ()(const typename LeafManagerT::LeafRange & r)
```

AST · строки 748–769

```
750 Операция — using VoxelIterT = typename CheckT::VoxelIterT;
751 Если (mMask)
752   Цикл — for (typename LeafManagerT::LeafRange::Iterator i=r.begin(); i; ++i)
753     Объявляет — typename MaskT::LeafNodeType* maskLeaf = nullptr;
754     Цикл — for (VoxelIterT j = tree::IterTraits<LeafT, VoxelIterT>::begin(*i); j; ++j)
755       Если (mCheck(j))
756         Операция — ++mCount
757         Если (maskLeaf == nullptr)
757           Записывает в maskLeaf значение mMask->touchLeaf(j.getCoord())
758         Вызывает maskLeaf->setValueOn(j.pos(), true)
762 Иначе
763   Цикл — for (typename LeafManagerT::LeafRange::Iterator i=r.begin(); i; ++i)
764     Цикл — for (VoxelIterT j = tree::IterTraits<LeafT, VoxelIterT>::begin(*i); j; ++j)
765       Если (mCheck(j))
765         Операция — ++mCount
```

<a id="sym-1871741"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::CheckValues::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 770 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Diagnose::CheckValues::join(const CheckValues & other)
```

AST · строки 770–774

```
772 Если (mMask)
772   Вызывает mMask->merge(*(other.mMask), openvdb::MERGE_ACTIVE_STATES_AND_NODES)
773 Обновляет mCount операцией += с other.mCount
```

<a id="sym-1871742"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::CheckLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 792 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::CheckLevelSet(const GridType & grid)
```

AST · строки 792–792

```
792 Инициализирует — : mDiagnose(grid)
792 Пустое тело функции.
```

<a id="sym-1871743"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::mask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 798 · function

```
MaskType::ConstPtr openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::mask() const
```

Возвращает результат mDiagnose.mask без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 798–798

```
798 Возвращает mDiagnose.mask()
```

<a id="sym-1871744"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::mask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 799 · function

```
MaskType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::mask()
```

Возвращает результат mDiagnose.mask без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 799–799

```
799 Возвращает mDiagnose.mask()
```

<a id="sym-1871745"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::valueCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 804 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::valueCount() const
```

Возвращает результат mDiagnose.valueCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 804–804

```
804 Возвращает mDiagnose.valueCount()
```

<a id="sym-1871746"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::failureCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 809 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::failureCount() const
```

Возвращает результат mDiagnose.failureCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 809–809

```
809 Возвращает mDiagnose.failureCount()
```

<a id="sym-1871747"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 812 · function

```
const GridType & openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::grid() const
```

Возвращает результат mDiagnose.grid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 812–812

```
812 Возвращает mDiagnose.grid()
```

<a id="sym-1871748"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 815 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::clear()
```

Передаёт управление mDiagnose.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 815–815

```
815 Вызывает mDiagnose.clear()
```

<a id="sym-1871749"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::checkValueType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 820 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::checkValueType()
```

AST · строки 820–824

```
822 Объявляет — static const bool test = std::is_floating_point<ValueType>::value;
823 Возвращает test ? "" : "Value type is not floating point\n"
```

<a id="sym-1871750"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::checkClassType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 829 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::checkClassType() const
```

AST · строки 829–833

```
831 Объявляет — const bool test = mDiagnose.grid().getGridClass() == GRID_LEVEL_SET;
832 Возвращает test ? "" : "Class type is not \"GRID_LEVEL_SET\"\n"
```

<a id="sym-1871751"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::checkTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 838 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::checkTransform() const
```

AST · строки 838–841

```
840 Возвращает mDiagnose.grid().hasUniformVoxels() ? "" : "Does not have uniform voxels\n"
```

<a id="sym-1871752"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::checkBackground

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 847 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::checkBackground(Real halfWidth=LEVEL_SET_HALF_WIDTH) const
```

AST · строки 847–857

```
849 Объявляет — const Real w = mDiagnose.grid().background() / mDiagnose.grid().voxelSize()[0];
850 Если (w < halfWidth)
851   Объявляет — std::ostringstream ss;
852   Операция — ss << "The background value ("<< mDiagnose.grid().background()<<") is less than " << halfWidth << " voxel units\n"
854   Возвращает ss.str()
856 Возвращает ""
```

<a id="sym-1871753"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::checkTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 862 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::checkTiles() const
```

AST · строки 862–866

```
864 Объявляет — const bool test = mDiagnose.grid().tree().hasActiveTiles();
865 Возвращает test ? "Has active tile values\n" : ""
```

<a id="sym-1871754"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::checkFinite

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 871 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::checkFinite(bool updateMask=false)
```

AST · строки 871–875

```
873 Объявляет — CheckFinite<GridType,typename GridType::ValueAllCIter> c;
874 Возвращает mDiagnose.check(c, updateMask, /*voxel*/true, /*tiles*/true, /*background*/true)
```

<a id="sym-1871755"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::checkRange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 880 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::checkRange(bool updateMask=false)
```

AST · строки 880–885

```
882 Объявляет — const ValueType& background = mDiagnose.grid().background();
883 Объявляет — CheckRange<GridType> c(-background, background);
884 Возвращает mDiagnose.check(c, updateMask, /*voxel*/true, /*tiles*/false, /*background*/false)
```

<a id="sym-1871756"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::checkInactiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 891 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::checkInactiveValues(bool updateMask=false)
```

AST · строки 891–896

```
893 Объявляет — const ValueType& background = mDiagnose.grid().background();
894 Объявляет — CheckMagnitude<GridType, typename GridType::ValueOffCIter> c(background);
895 Возвращает mDiagnose.check(c, updateMask, /*voxel*/true, /*tiles*/true, /*background*/false)
```

<a id="sym-1871757"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::checkEikonal

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 902 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::checkEikonal(bool updateMask=false,ValueType minV=0.5,ValueType maxV=1.5)
```

AST · строки 902–906

```
904 Объявляет — CheckEikonal<GridType> c(mDiagnose.grid(), minV, maxV);
905 Возвращает mDiagnose.check(c, updateMask, /*voxel*/true, /*tiles*/false, /*background*/false)
```

<a id="sym-1871758"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::check

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 925 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::check(size_t n=9,bool updateMask=false)
```

AST · строки 925–937

```
927 Объявляет — std::string str = this->checkValueType();
928 Если (str.empty() && n>1)
928   Записывает в str значение this->checkClassType()
929 Если (str.empty() && n>2)
929   Записывает в str значение this->checkTransform()
930 Если (str.empty() && n>3)
930   Записывает в str значение this->checkBackground()
931 Если (str.empty() && n>4)
931   Записывает в str значение this->checkTiles()
932 Если (str.empty() && n>5)
932   Записывает в str значение this->checkFinite(updateMask)
933 Если (str.empty() && n>6)
933   Записывает в str значение this->checkRange(updateMask)
934 Если (str.empty() && n>7)
934   Записывает в str значение this->checkInactiveValues(updateMask)
935 Если (str.empty() && n>8)
935   Записывает в str значение this->checkEikonal(updateMask)
936 Возвращает str
```

<a id="sym-1871759"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::CheckLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 941 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::CheckLevelSet(const CheckLevelSet &)
```

Комментарий исходника

```
disallow copy construction and copy by assignment!
```

<a id="sym-1871760"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 942 · prototype

```
CheckLevelSet & openvdb::OPENVDB_VERSION_NAME::tools::CheckLevelSet::operator =(const CheckLevelSet &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1871761"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::checkLevelSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 950 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::checkLevelSet(const GridType & grid,size_t n)
```

AST · строки 950–954

```
952 Объявляет — CheckLevelSet<GridType> c(grid);
953 Возвращает c.check(n, false)
```

<a id="sym-1871762"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::CheckFogVolume

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 968 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::CheckFogVolume(const GridType & grid)
```

AST · строки 968–968

```
968 Инициализирует — : mDiagnose(grid)
968 Пустое тело функции.
```

<a id="sym-1871763"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::mask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 974 · function

```
MaskType::ConstPtr openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::mask() const
```

Возвращает результат mDiagnose.mask без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 974–974

```
974 Возвращает mDiagnose.mask()
```

<a id="sym-1871764"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::mask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 975 · function

```
MaskType::Ptr openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::mask()
```

Возвращает результат mDiagnose.mask без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 975–975

```
975 Возвращает mDiagnose.mask()
```

<a id="sym-1871765"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::valueCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 980 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::valueCount() const
```

Возвращает результат mDiagnose.valueCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 980–980

```
980 Возвращает mDiagnose.valueCount()
```

<a id="sym-1871766"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::failureCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 985 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::failureCount() const
```

Возвращает результат mDiagnose.failureCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 985–985

```
985 Возвращает mDiagnose.failureCount()
```

<a id="sym-1871767"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 988 · function

```
const GridType & openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::grid() const
```

Возвращает результат mDiagnose.grid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 988–988

```
988 Возвращает mDiagnose.grid()
```

<a id="sym-1871768"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 991 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::clear()
```

Передаёт управление mDiagnose.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 991–991

```
991 Вызывает mDiagnose.clear()
```

<a id="sym-1871769"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::checkValueType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 996 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::checkValueType()
```

AST · строки 996–1000

```
998 Объявляет — static const bool test = std::is_floating_point<ValueType>::value;
999 Возвращает test ? "" : "Value type is not floating point"
```

<a id="sym-1871770"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::checkClassType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1005 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::checkClassType() const
```

AST · строки 1005–1009

```
1007 Объявляет — const bool test = mDiagnose.grid().getGridClass() == GRID_FOG_VOLUME;
1008 Возвращает test ? "" : "Class type is not \"GRID_LEVEL_SET\""
```

<a id="sym-1871771"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::checkBackground

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1014 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::checkBackground() const
```

AST · строки 1014–1022

```
1016 Если (!math::isApproxZero(mDiagnose.grid().background()))
1017   Объявляет — std::ostringstream ss;
1018   Операция — ss << "The background value ("<< mDiagnose.grid().background()<<") is not zero"
1019   Возвращает ss.str()
1021 Возвращает ""
```

<a id="sym-1871772"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::checkFinite

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1027 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::checkFinite(bool updateMask=false)
```

AST · строки 1027–1031

```
1029 Объявляет — CheckFinite<GridType,typename GridType::ValueAllCIter> c;
1030 Возвращает mDiagnose.check(c, updateMask, /*voxel*/true, /*tiles*/true, /*background*/true)
```

<a id="sym-1871773"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::checkInactiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1036 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::checkInactiveValues(bool updateMask=false)
```

AST · строки 1036–1040

```
1038 Объявляет — CheckMagnitude<GridType, typename GridType::ValueOffCIter> c(0);
1039 Возвращает mDiagnose.check(c, updateMask, /*voxel*/true, /*tiles*/true, /*background*/true)
```

<a id="sym-1871774"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::checkRange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1046 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::checkRange(bool updateMask=false)
```

AST · строки 1046–1050

```
1048 Объявляет — CheckRange<GridType> c(0, 1);
1049 Возвращает mDiagnose.check(c, updateMask, /*voxel*/true, /*tiles*/true, /*background*/false)
```

<a id="sym-1871775"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::check

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1064 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::check(size_t n=6,bool updateMask=false)
```

AST · строки 1064–1073

```
1066 Объявляет — std::string str = this->checkValueType();
1067 Если (str.empty() && n>1)
1067   Записывает в str значение this->checkClassType()
1068 Если (str.empty() && n>2)
1068   Записывает в str значение this->checkBackground()
1069 Если (str.empty() && n>3)
1069   Записывает в str значение this->checkFinite(updateMask)
1070 Если (str.empty() && n>4)
1070   Записывает в str значение this->checkInactiveValues(updateMask)
1071 Если (str.empty() && n>5)
1071   Записывает в str значение this->checkRange(updateMask)
1072 Возвращает str
```

<a id="sym-1871776"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::CheckFogVolume

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1077 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::CheckFogVolume(const CheckFogVolume &)
```

Комментарий исходника

```
disallow copy construction and copy by assignment!
```

<a id="sym-1871777"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1078 · prototype

```
CheckFogVolume & openvdb::OPENVDB_VERSION_NAME::tools::CheckFogVolume::operator =(const CheckFogVolume &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1871778"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::checkFogVolume

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1086 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::tools::checkFogVolume(const GridType & grid,size_t n)
```

AST · строки 1086–1090

```
1088 Объявляет — CheckFogVolume<GridType> c(grid);
1089 Возвращает c.check(n, false)
```

<a id="sym-1871779"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::InactiveVoxelValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1110 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::InactiveVoxelValues(LeafArray &,size_t numValues)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871786)

<a id="sym-1871780"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::runParallel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1112 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::runParallel()
```

[Разбор связанной реализации](symbols-1872.md#sym-1871788)

<a id="sym-1871781"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::runSerial

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1113 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::runSerial()
```

[Разбор связанной реализации](symbols-1872.md#sym-1871789)

<a id="sym-1871782"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::getInactiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1115 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::getInactiveValues(SetType &) const
```

[Разбор связанной реализации](symbols-1872.md#sym-1871792)

<a id="sym-1871783"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::InactiveVoxelValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1117 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::InactiveVoxelValues(const InactiveVoxelValues<TreeType> &,tbb::split)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871787)

<a id="sym-1871784"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1118 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::operator ()(const tbb::blocked_range<size_t> &)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871790)

<a id="sym-1871785"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1119 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::join(const InactiveVoxelValues<TreeType> &)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871791)

<a id="sym-1871786"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::InactiveVoxelValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1128 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::InactiveVoxelValues(LeafArray & leafs,size_t numValues)
```

AST · строки 1128–1133

```
1129 Инициализирует — : mLeafArray(leafs) , mInactiveValues() , mNumValues(numValues)
1132 Пустое тело функции.
```

<a id="sym-1871787"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::InactiveVoxelValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1137 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::InactiveVoxelValues(const InactiveVoxelValues<TreeType> & rhs,tbb::split)
```

AST · строки 1137–1143

```
1139 Инициализирует — : mLeafArray(rhs.mLeafArray) , mInactiveValues() , mNumValues(rhs.mNumValues)
1142 Пустое тело функции.
```

<a id="sym-1871788"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::runParallel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1147 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::runParallel()
```

AST · строки 1147–1150

```
1149 Вызывает tbb::parallel_reduce(mLeafArray.getRange(), *this)
```

<a id="sym-1871789"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::runSerial

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1155 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::runSerial()
```

AST · строки 1155–1158

```
1157 Вызывает (*this)(mLeafArray.getRange())
```

<a id="sym-1871790"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1163 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::operator ()(const tbb::blocked_range<size_t> & range)
```

AST · строки 1163–1176

```
1165 Объявляет — typename TreeType::LeafNodeType::ValueOffCIter iter;
1167 Цикл — for (size_t n = range.begin(); n < range.end() && !thread::isGroupExecutionCancelled(); ++n)
1168   Цикл — for (iter = mLeafArray.leaf(n).cbeginValueOff(); iter; ++iter)
1169     Вызывает mInactiveValues.insert(iter.getValue())
1172   Если (mInactiveValues.size() > mNumValues)
1173     Вызывает thread::cancelGroupExecution()
```

<a id="sym-1871791"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1180 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::join(const InactiveVoxelValues<TreeType> & rhs)
```

AST · строки 1180–1183

```
1182 Вызывает mInactiveValues.insert(rhs.mInactiveValues.begin(), rhs.mInactiveValues.end())
```

<a id="sym-1871792"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::getInactiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1187 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveVoxelValues::getInactiveValues(SetType & values) const
```

AST · строки 1187–1190

```
1189 Вызывает values.insert(mInactiveValues.begin(), mInactiveValues.end())
```

<a id="sym-1871793"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::InactiveTileValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1204 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::InactiveTileValues(size_t numValues)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871800)

<a id="sym-1871794"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::runParallel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1206 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::runParallel(IterRange &)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871802)

<a id="sym-1871795"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::runSerial

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1207 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::runSerial(IterRange &)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871803)

<a id="sym-1871796"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::getInactiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1209 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::getInactiveValues(SetType &) const
```

[Разбор связанной реализации](symbols-1872.md#sym-1871806)

<a id="sym-1871797"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::InactiveTileValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1211 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::InactiveTileValues(const InactiveTileValues<TreeType> &,tbb::split)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871801)

<a id="sym-1871798"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1212 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::operator ()(const IterRange &)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871804)

<a id="sym-1871799"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1213 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::join(const InactiveTileValues<TreeType> &)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871805)

<a id="sym-1871800"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::InactiveTileValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1222 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::InactiveTileValues(size_t numValues)
```

AST · строки 1222–1226

```
1223 Инициализирует — : mInactiveValues() , mNumValues(numValues)
1225 Пустое тело функции.
```

<a id="sym-1871801"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::InactiveTileValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1230 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::InactiveTileValues(const InactiveTileValues<TreeType> & rhs,tbb::split)
```

AST · строки 1230–1235

```
1232 Инициализирует — : mInactiveValues() , mNumValues(rhs.mNumValues)
1234 Пустое тело функции.
```

<a id="sym-1871802"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::runParallel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1239 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::runParallel(IterRange & range)
```

Передаёт управление tbb::parallel_reduce с аргументами range, *this. Сам вызов записан как отдельная инструкция.

AST · строки 1239–1242

```
1241 Вызывает tbb::parallel_reduce(range, *this)
```

<a id="sym-1871803"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::runSerial

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1247 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::runSerial(IterRange & range)
```

AST · строки 1247–1250

```
1249 Вызывает (*this)(range)
```

<a id="sym-1871804"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1255 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::operator ()(const IterRange & range)
```

AST · строки 1255–1267

```
1257 Цикл — for (IterRange it(range); it.test() && !thread::isGroupExecutionCancelled(); ++it)
1258   Объявляет — typename TreeType::ValueOffCIter iter = it.iterator();
1259   Цикл — for (; iter; ++iter)
1260     Вызывает mInactiveValues.insert(iter.getValue())
1263   Если (mInactiveValues.size() > mNumValues)
1264     Вызывает thread::cancelGroupExecution()
```

<a id="sym-1871805"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1271 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::join(const InactiveTileValues<TreeType> & rhs)
```

AST · строки 1271–1274

```
1273 Вызывает mInactiveValues.insert(rhs.mInactiveValues.begin(), rhs.mInactiveValues.end())
```

<a id="sym-1871806"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::getInactiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1278 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::diagnostics_internal::InactiveTileValues::getInactiveValues(SetType & values) const
```

AST · строки 1278–1281

```
1280 Вызывает values.insert(mInactiveValues.begin(), mInactiveValues.end())
```

<a id="sym-1871807"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::uniqueInactiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Diagnostics.h, строка 1292 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::uniqueInactiveValues(const GridType & grid,std::vector<typename GridType::ValueType> & values,size_t numValues)
```

AST · строки 1292–1330

```
1295 Операция — using TreeType = typename GridType::TreeType;
1296 Операция — using ValueType = typename GridType::ValueType;
1297 Операция — using SetType = std::set<ValueType>;
1299 Объявляет — SetType uniqueValues;
1302 Объявляет — TreeType& tree = const_cast<TreeType&>(grid.tree());
1303 Объявляет — tree::LeafManager<TreeType> leafs(tree);
1304 Объявляет — diagnostics_internal::InactiveVoxelValues<TreeType> voxelOp(leafs, numValues);
1305 Вызывает voxelOp.runParallel()
1306 Вызывает voxelOp.getInactiveValues(uniqueValues)
1310 Если (uniqueValues.size() <= numValues)
1311   Объявляет — typename TreeType::ValueOffCIter iter(grid.tree());
1312   Вызывает iter.setMaxDepth(TreeType::ValueAllIter::LEAF_DEPTH - 1)
1313   Объявляет — diagnostics_internal::InactiveTileValues<TreeType> tileOp(numValues);
1315   Объявляет — tree::IteratorRange<typename TreeType::ValueOffCIter> range(iter);
1316   Вызывает tileOp.runParallel(range)
1318   Вызывает tileOp.getInactiveValues(uniqueValues)
1321 Вызывает values.clear()
1322 Вызывает values.reserve(uniqueValues.size())
1324 Объявляет — typename SetType::iterator it = uniqueValues.begin();
1325 Цикл — for ( ; it != uniqueValues.end(); ++it)
1326   Вызывает values.push_back(*it)
1329 Возвращает values.size() <= numValues
```

<a id="sym-1871808"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::fogToSdf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 106 · prototype

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::fogToSdf(const GridT & fogGrid,typename GridT::ValueType isoValue,int nIter=1)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871907)

<a id="sym-1871809"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::sdfToSdf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 139 · prototype

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::sdfToSdf(const GridT & sdfGrid,typename GridT::ValueType isoValue=0,int nIter=1)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871908)

<a id="sym-1871810"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::fogToExt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 195 · prototype

```
FogGridT::ValueConverter::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::fogToExt(const FogGridT & fogGrid,const ExtOpT & op,const ExtValueT & background,typename FogGridT::ValueType isoValue,int nIter=1,FastSweepingDomain mode=FastSweepingDomain::SWEEP_ALL,const typename FogGridT::template ValueConverter<ExtValueT>::Type::ConstPtr extGrid=nullptr)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871909)

<a id="sym-1871811"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::sdfToExt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 253 · prototype

```
SdfGridT::ValueConverter::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::sdfToExt(const SdfGridT & sdfGrid,const ExtOpT & op,const ExtValueT & background,typename SdfGridT::ValueType isoValue=0,int nIter=1,FastSweepingDomain mode=FastSweepingDomain::SWEEP_ALL,const typename SdfGridT::template ValueConverter<ExtValueT>::Type::ConstPtr extGrid=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1871812"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::fogToSdfAndExt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 316 · prototype

```
std::pair<typename FogGridT::Ptr,typename FogGridT::ValueConverter::Type::Ptr> openvdb::OPENVDB_VERSION_NAME::tools::fogToSdfAndExt(const FogGridT & fogGrid,const ExtOpT & op,const ExtValueT & background,typename FogGridT::ValueType isoValue,int nIter=1,FastSweepingDomain mode=FastSweepingDomain::SWEEP_ALL,const typename FogGridT::template ValueConverter<ExtValueT>::Type::ConstPtr extGrid=nullptr)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871911)

<a id="sym-1871813"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::sdfToSdfAndExt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 379 · prototype

```
std::pair<typename SdfGridT::Ptr,typename SdfGridT::ValueConverter::Type::Ptr> openvdb::OPENVDB_VERSION_NAME::tools::sdfToSdfAndExt(const SdfGridT & sdfGrid,const ExtOpT & op,const ExtValueT & background,typename SdfGridT::ValueType isoValue=0,int nIter=1,FastSweepingDomain mode=FastSweepingDomain::SWEEP_ALL,const typename SdfGridT::template ValueConverter<ExtValueT>::Type::ConstPtr extGrid=nullptr)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871912)

<a id="sym-1871814"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::dilateSdf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 417 · prototype

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::dilateSdf(const GridT & sdfGrid,int dilation,NearestNeighbors nn=NN_FACE,int nIter=1,FastSweepingDomain mode=FastSweepingDomain::SWEEP_ALL)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871913)

<a id="sym-1871815"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::maskSdf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 443 · prototype

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::maskSdf(const GridT & sdfGrid,const Grid<MaskTreeT> & mask,bool ignoreActiveTiles=false,int nIter=1)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871914)

<a id="sym-1871816"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::FastSweeping

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 483 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::FastSweeping()
```

[Разбор связанной реализации](symbols-1872.md#sym-1871835)

Комментарий исходника

```
@brief Constructor
```

<a id="sym-1871817"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::~FastSweeping

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 486 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::~FastSweeping()
```

Передаёт управление this->clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 486–486

```
486 Вызывает this->clear()
```

<a id="sym-1871818"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::FastSweeping

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 489 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::FastSweeping(const FastSweeping &)
```

Явное объявление · строки 489–489

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1871819"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 492 · prototype

```
FastSweeping & openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::operator =(const FastSweeping &)
```

Явное объявление · строки 492–492

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1871820"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::sdfGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 500 · function

```
SdfGridT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::sdfGrid()
```

AST · строки 500–500

```
500 Возвращает mSdfGrid
```

<a id="sym-1871821"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::extGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 508 · function

```
ExtGridT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::extGrid()
```

AST · строки 508–508

```
508 Возвращает mExtGrid
```

<a id="sym-1871822"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::extGridInput

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 516 · function

```
ExtGridT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::extGridInput()
```

AST · строки 516–516

```
516 Возвращает mExtGridInput
```

<a id="sym-1871823"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::initSdf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 538 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::initSdf(const SdfGridT & sdfGrid,SdfValueT isoValue,bool isInputSdf)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871839)

Комментарий исходника

```
@brief Initializer for input grids that are either a signed distance
field or a scalar fog volume.

@return True if the initialization succeeded.

@param sdfGrid Input scalar grid that represents an existing signed distance
field or a fog volume (signified by @a isInputSdf).

@param isoValue Iso-value to be used to define the Dirichlet boundary condition
of the fast sweeping algorithm (typically 0 for sdfs and a
positive value for fog volumes).

@param isInputSdf Used to determine if @a sdfGrid is a sigend distance field (true)
or a scalar fog volume (false).

@details This, or any of ther other initialization methods, should be called
before any call to sweep(). Failure to do so will throw a RuntimeError.

@warning Note, if this method fails, i.e. returns false, a subsequent call
to sweep will trow a RuntimeError. Instead call clear and try again.
```

<a id="sym-1871824"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::initExt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 587 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::initExt(const SdfGridT & sdfGrid,const ExtOpT & op,const ExtValueT & background,SdfValueT isoValue,bool isInputSdf,FastSweepingDomain mode=FastSweepingDomain::SWEEP_ALL,const typename ExtGridT::ConstPtr extGrid=nullptr)
```

Комментарий исходника

```
@brief Initializer used whenever velocity extension is performed in addition
to the computation of signed distance fields.

@return True if the initialization succeeded.


@param sdfGrid Input scalar grid that represents an existing signed distance
field or a fog volume (signified by @a isInputSdf).

@param op Functor with signature [](const Vec3R &xyz)->ExtValueT that
defines the Dirichlet boundary condition, on the iso-surface,
of the field to be extended. Strictly the return type of this functor
is only required to be convertible to ExtValueT!

@param background Background value of return grid with the extension field.

@param isoValue Iso-value to be used for the boundary condition of the fast
sweeping algorithm (typically 0 for sdfs and a positive value
for fog volumes).

@param isInputSdf Used to determine if @a sdfGrid is a sigend distance field (true)
or a scalar fog volume (false).

@param mode     Determines the mode of updating the extension field. SWEEP_ALL
will update all voxels of the extension field affected by the
fast sweeping algorithm. SWEEP_GREATER_THAN_ISOVALUE will update
all voxels corresponding to fog values that are greater than a given
isovalue. SWEEP_LESS_THAN_ISOVALUE will update all voxels corresponding
to fog values that are less than a given isovalue. If a mode other
than SWEEP_ALL is chosen, a user needs to supply @a extGrid.

@param extGrid  Optional parameter required to supply a default value for the extension
field when SWEEP_GREATER_THAN_ISOVALUE or SWEEP_LESS_THAN_ISOVALUE
mode is picked for @a mode. When SWEEP_GREATER_THAN_ISOVALUE is supplied
as an argument for @a mode, the extension field voxel will default
to the value of the @a extGrid in that position if it corresponds to a level-set
value that is less than the isovalue. Otherwise, the extension
field voxel value will be computed by the Fast Sweeping algorithm.
The opposite convention is implemented when SWEEP_LESS_THAN_ISOVALUE
is supplied as an argument for @a mode.

@details This, or any of ther other initialization methods, should be called
before any call to sweep(). Failure to do so will throw a RuntimeError.

@warning Note, if this method fails, i.e. returns false, a subsequent call
to sweep will trow a RuntimeError. Instead call clear and try again.
```

<a id="sym-1871825"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::initDilate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 616 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::initDilate(const SdfGridT & sdfGrid,int dilation,NearestNeighbors nn=NN_FACE,FastSweepingDomain mode=FastSweepingDomain::SWEEP_ALL)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871841)

Комментарий исходника

```
@brief Initializer used when dilating an existing signed distance field.

@return True if the initialization succeeded.

@param sdfGrid  Input signed distance field to to be dilated.

@param dilation Numer of voxels that the input SDF will be dilated.

@param nn       Stencil-pattern used for dilation

@param mode     Determines the direction of the dilation. SWEEP_ALL
will dilate in both sides of the signed distance function,
SWEEP_GREATER_THAN_ISOVALUE will dilate in the positive
side of the iso-surface, SWEEP_LESS_THAN_ISOVALUE will dilate
in the negative side of the iso-surface.

@details This, or any of ther other initialization methods, should be called
before any call to sweep(). Failure to do so will throw a RuntimeError.

@warning Note, if this method fails, i.e. returns false, a subsequent call
to sweep will trow a RuntimeError. Instead call clear and try again.
```

<a id="sym-1871826"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::initMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 640 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::initMask(const SdfGridT & sdfGrid,const Grid<MaskTreeT> & mask,bool ignoreActiveTiles=false)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871842)

Комментарий исходника

```
@brief Initializer used for the extension of an existing signed distance field
into the active values of an input mask of arbitrary value type.

@return True if the initialization succeeded.

@param sdfGrid  Input signed distance field to be extended into the mask.

@param mask     Mask used to identify the topology of the output SDF.
Note this mask is assume to overlap with the sdfGrid.

@param ignoreActiveTiles If false, active tiles in the mask are treated
as active voxels. Else they are ignored.

@details This, or any of ther other initialization methods, should be called
before any call to sweep(). Failure to do so will throw a RuntimeError.

@warning Note, if this method fails, i.e. returns false, a subsequent call
to sweep will trow a RuntimeError. Instead call clear and try again.
```

<a id="sym-1871827"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::sweep

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 654 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::sweep(int nIter=1,bool finalize=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871843)

Комментарий исходника

```
@brief Perform @a nIter iterations of the fast sweeping algorithm.

@param nIter Number of iterations of the fast sweeping algorithm.
Each iteration performs 2^3 = 8 individual sweeps.

@param finalize If true the (possibly asymmetric) inside and outside values of the
resulting signed distance field are properly set. Unless you're
an expert this should remain true!

@throw RuntimeError if sweepingVoxelCount() or boundaryVoxelCount() return zero.
This might happen if none of the initialization methods above were called
or if that initialization failed.
```

<a id="sym-1871828"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 658 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::clear()
```

[Разбор связанной реализации](symbols-1872.md#sym-1871836)

Комментарий исходника

```
@brief Clears all the grids and counters so initialization can be called again.
```

<a id="sym-1871829"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::sweepingVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 661 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::sweepingVoxelCount() const
```

AST · строки 661–661

```
661 Возвращает mSweepingVoxelCount
```

<a id="sym-1871830"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::boundaryVoxelCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 664 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::boundaryVoxelCount() const
```

AST · строки 664–664

```
664 Возвращает mBoundaryVoxelCount
```

<a id="sym-1871831"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::isValid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 667 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::isValid() const
```

AST · строки 667–667

```
667 Возвращает mSweepingVoxelCount > 0 && mBoundaryVoxelCount > 0
```

<a id="sym-1871832"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::sweepDirection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 675 · function

```
FastSweepingDomain openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::sweepDirection() const
```

AST · строки 675–675

```
675 Возвращает mSweepDirection
```

<a id="sym-1871833"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::isInputSdf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 678 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::isInputSdf()
```

AST · строки 678–678

```
678 Возвращает mIsInputSdf
```

<a id="sym-1871834"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::computeSweepMaskLeafOrigins

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 683 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::computeSweepMaskLeafOrigins()
```

[Разбор связанной реализации](symbols-1872.md#sym-1871837)

Комментарий исходника

```
@brief Private method to prune the sweep mask and cache leaf origins.
```

<a id="sym-1871835"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::FastSweeping

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 719 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::FastSweeping()
```

AST · строки 719–722

```
720 Инициализирует — : mSdfGrid(nullptr), mExtGrid(nullptr), mSweepingVoxelCount(0), mBoundaryVoxelCount(0), mSweepDirection(FastSweepingDomain::SWEEP_ALL), mIsInputSdf(true)
721 Пустое тело функции.
```

<a id="sym-1871836"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 725 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::clear()
```

AST · строки 725–734

```
727 Вызывает mSdfGrid.reset()
728 Вызывает mExtGrid.reset()
729 Вызывает mSweepMask.clear()
730 Если (mExtGridInput)
730   Вызывает mExtGridInput.reset()
731 Записывает в mSweepingVoxelCount значение mBoundaryVoxelCount = 0
732 Записывает в mSweepDirection значение FastSweepingDomain::SWEEP_ALL
733 Записывает в mIsInputSdf значение true
```

<a id="sym-1871837"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::computeSweepMaskLeafOrigins

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 737 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::computeSweepMaskLeafOrigins()
```

AST · строки 737–763

```
741 Вызывает pruneInactive(mSweepMask)
742 Вызывает mSweepMask.voxelizeActiveTiles()
744 Операция — using LeafManagerT = tree::LeafManager<SweepMaskTreeT>;
745 Операция — using LeafT = typename SweepMaskTreeT::LeafNodeType;
746 Объявляет — LeafManagerT leafManager(mSweepMask);
748 Вызывает mSweepMaskLeafOrigins.resize(leafManager.leafCount())
749 Объявляет — std::atomic<size_t> sweepingVoxelCount{0};
750 Объявляет — auto kernel = [&](const LeafT& leaf, size_t leafIdx) { mSweepMaskLeafOrigins[leafIdx] = leaf.origin(); sweepingVoxelCount += leaf.onVoxelCount(); };
754 Вызывает leafManager.foreach(kernel, /*threaded=*/true, /*grainsize=*/1024)
756 Записывает в mBoundaryVoxelCount значение 0
757 Записывает в mSweepingVoxelCount значение sweepingVoxelCount
758 Если (mSdfGrid)
759   Объявляет — const size_t totalCount = mSdfGrid->constTree().activeVoxelCount();
760   Вызывает OPENVDB_ASSERT( totalCount >= mSweepingVoxelCount )
761   Записывает в mBoundaryVoxelCount значение totalCount - mSweepingVoxelCount
```

<a id="sym-1871838"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::computeSweepMaskLeafOrigins::__anon777827f80102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 750 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::computeSweepMaskLeafOrigins::__anon777827f80102(const LeafT& leaf, size_t leafIdx)
```

Лямбда AST · строки 750–753

```
750 Захват лямбды — [&]
751 Записывает в mSweepMaskLeafOrigins[leafIdx] значение leaf.origin()
752 Обновляет sweepingVoxelCount операцией += с leaf.onVoxelCount()
```

<a id="sym-1871839"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::initSdf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 766 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::initSdf(const SdfGridT & fogGrid,SdfValueT isoValue,bool isInputSdf)
```

AST · строки 766–774

```
768 Вызывает this->clear()
769 Записывает в mSdfGrid значение fogGrid.deepCopy()
770 Записывает в mIsInputSdf значение isInputSdf
771 Объявляет — InitSdf kernel(*this);
772 Вызывает kernel.run(isoValue)
773 Возвращает this->isValid()
```

<a id="sym-1871840"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::initExt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 778 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::initExt(const SdfGridT & fogGrid,const OpT & op,const ExtValueT & background,SdfValueT isoValue,bool isInputSdf,FastSweepingDomain mode,const typename ExtGridT::ConstPtr extGrid)
```

AST · строки 778–799

```
780 Если (mode != FastSweepingDomain::SWEEP_ALL)
781   Если (!extGrid)
782     Вызывает OPENVDB_THROW(RuntimeError, "FastSweeping::initExt Calling initExt with mode != SWEEP_ALL requires an extension grid!")
783   Если (extGrid->transform() != fogGrid.transform())
784     Вызывает OPENVDB_THROW(RuntimeError, "FastSweeping::initExt extension grid input should have the same transform as Fog/SDF grid!")
787 Вызывает this->clear()
788 Записывает в mSdfGrid значение fogGrid.deepCopy()
789 Записывает в mExtGrid значение createGrid<ExtGridT>( background )
790 Записывает в mSweepDirection значение mode
791 Записывает в mIsInputSdf значение isInputSdf
792 Если (mSweepDirection != FastSweepingDomain::SWEEP_ALL)
793   Записывает в mExtGridInput значение extGrid->deepCopy()
795 Вызывает mExtGrid->topologyUnion( *mSdfGrid )
796 Объявляет — InitExt<OpT> kernel(*this);
797 Вызывает kernel.run(isoValue, op)
798 Возвращает this->isValid()
```

<a id="sym-1871841"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::initDilate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 803 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::initDilate(const SdfGridT & sdfGrid,int dilate,NearestNeighbors nn,FastSweepingDomain mode)
```

AST · строки 803–811

```
805 Вызывает this->clear()
806 Записывает в mSdfGrid значение sdfGrid.deepCopy()
807 Записывает в mSweepDirection значение mode
808 Объявляет — DilateKernel kernel(*this);
809 Вызывает kernel.run(dilate, nn)
810 Возвращает this->isValid()
```

<a id="sym-1871842"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::initMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 815 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::initMask(const SdfGridT & sdfGrid,const Grid<MaskTreeT> & mask,bool ignoreActiveTiles)
```

AST · строки 815–843

```
817 Вызывает this->clear()
818 Записывает в mSdfGrid значение sdfGrid.deepCopy()
820 Если (mSdfGrid->transform() != mask.transform())
821   Вызывает OPENVDB_THROW(RuntimeError, "FastSweeping: Mask not aligned with the grid!")
824 Если (mask.getGridClass() == GRID_LEVEL_SET)
825   Операция — using T = typename MaskTreeT::template ValueConverter<bool>::Type;
826   Объявляет — typename Grid<T>::Ptr tmp = sdfInteriorMask(mask);
827   Вызывает tmp->tree().voxelizeActiveTiles()
828   Объявляет — MaskKernel<T> kernel(*this);
829   Вызывает kernel.run(tmp->tree())
830 Иначе
831   Если (ignoreActiveTiles || !mask.tree().hasActiveTiles())
832     Объявляет — MaskKernel<MaskTreeT> kernel(*this);
833     Вызывает kernel.run(mask.tree())
834   Иначе
835     Операция — using T = typename MaskTreeT::template ValueConverter<ValueMask>::Type;
836     Объявляет — T tmp(mask.tree(), false, TopologyCopy());
837     Вызывает tmp.voxelizeActiveTiles(true)
838     Объявляет — MaskKernel<T> kernel(*this);
839     Вызывает kernel.run(tmp)
842 Возвращает this->isValid()
```

<a id="sym-1871843"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::sweep

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 846 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::sweep(int nIter,bool finalize)
```

AST · строки 846–910

```
848 Если (!mSdfGrid)
849   Вызывает OPENVDB_THROW(RuntimeError, "FastSweeping::sweep called before initialization!")
851 Если (mExtGrid && mSweepDirection != FastSweepingDomain::SWEEP_ALL && !mExtGridInput)
852   Вызывает OPENVDB_THROW(RuntimeError, "FastSweeping: Trying to extend a field in one direction needs" " a non-null reference extension grid input.")
855 Если (this->boundaryVoxelCount() == 0)
856   Вызывает OPENVDB_THROW(RuntimeError, "FastSweeping: No boundary voxels found!")
857 Иначе
857   Если (this->sweepingVoxelCount() == 0)
858     Вызывает OPENVDB_THROW(RuntimeError, "FastSweeping: No computing voxels found!")
862 Объявляет — std::deque<SweepingKernel> kernels;
863 Цикл — for (int i = 0; i < 4; i++)
863   Вызывает kernels.emplace_back(*this)
866 Ветка препроцессора — #ifdef BENCHMARK_FAST_SWEEPING
867   Объявляет — util::CpuTimer timer("Computing voxel slices");
871 Объявляет — tbb::task_group tasks;
872 Вызывает tasks.run([&] { kernels[0].computeVoxelSlices([](const Coord &a){ return a[0]+a[1]+a[2]; });/*+++ & ---*/ })
873 Вызывает tasks.run([&] { kernels[1].computeVoxelSlices([](const Coord &a){ return a[0]+a[1]-a[2]; });/*++- & --+*/ })
874 Вызывает tasks.run([&] { kernels[2].computeVoxelSlices([](const Coord &a){ return a[0]-a[1]+a[2]; });/*+-+ & -+-*/ })
875 Вызывает tasks.run([&] { kernels[3].computeVoxelSlices([](const Coord &a){ return a[0]-a[1]-a[2]; });/*+-- & -++*/ })
876 Вызывает tasks.wait()
878 Ветка препроцессора — #ifdef BENCHMARK_FAST_SWEEPING
879   Вызывает timer.stop()
884 Цикл — for (int i = 0; i < nIter; ++i)
885   Перебор — for (SweepingKernel& kernel : kernels)
885     Вызывает kernel.sweep()
888 Если (finalize)
889   Ветка препроцессора — #ifdef BENCHMARK_FAST_SWEEPING
890     Объявляет — util::CpuTimer timer("Computing extrema values");
892   Объявляет — MinMaxKernel kernel;
893   Объявляет — auto e = kernel.run(*mSdfGrid);
895   Если (kernel.mFltMinExists || kernel.mFltMaxExists)
896     Объявляет — tree::NodeManager<SdfTreeT> nodeManager(mSdfGrid->tree());
897     Объявляет — PruneMinMaxFltKernel op(e.min(), e.max());
898     Вызывает nodeManager.foreachTopDown(op, true /* = threaded*/, 1 /* = grainSize*/)
900   Ветка препроцессора — #ifdef BENCHMARK_FAST_SWEEPING
901     Операция — std::cerr << "Min = " << e.min() << " Max = " << e.max() << std::endl
902     Вызывает timer.restart("Changing asymmetric background value")
904   Вызывает changeAsymmetricLevelSetBackground(mSdfGrid->tree(), e.max(), e.min())
906   Ветка препроцессора — #ifdef BENCHMARK_FAST_SWEEPING
907     Вызывает timer.stop()
```

<a id="sym-1871844"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::sweep::__anon777827f80202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 872 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::sweep::__anon777827f80202
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1871844)

<a id="sym-1871845"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::sweep::__anon777827f80202::__anon777827f80302

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 872 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::sweep::__anon777827f80202::__anon777827f80302(const Coord &a)
```

Лямбда AST · строки 872–872

```
872 Захват лямбды — []
872 Возвращает a[0]+a[1]+a[2]
```

<a id="sym-1871846"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::sweep::__anon777827f80402

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 873 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::sweep::__anon777827f80402
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1871846)

<a id="sym-1871847"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::sweep::__anon777827f80402::__anon777827f80502

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 873 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::sweep::__anon777827f80402::__anon777827f80502(const Coord &a)
```

Лямбда AST · строки 873–873

```
873 Захват лямбды — []
873 Возвращает a[0]+a[1]-a[2]
```

<a id="sym-1871848"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::sweep::__anon777827f80602

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 874 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::sweep::__anon777827f80602
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1871848)

<a id="sym-1871849"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::sweep::__anon777827f80602::__anon777827f80702

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 874 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::sweep::__anon777827f80602::__anon777827f80702(const Coord &a)
```

Лямбда AST · строки 874–874

```
874 Захват лямбды — []
874 Возвращает a[0]-a[1]+a[2]
```

<a id="sym-1871850"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::sweep::__anon777827f80802

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 875 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::sweep::__anon777827f80802
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1871850)

<a id="sym-1871851"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::sweep::__anon777827f80802::__anon777827f80902

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 875 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::sweep::__anon777827f80802::__anon777827f80902(const Coord &a)
```

Лямбда AST · строки 875–875

```
875 Захват лямбды — []
875 Возвращает a[0]-a[1]-a[2]
```

<a id="sym-1871852"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::MinMaxKernel::MinMaxKernel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 922 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::MinMaxKernel::MinMaxKernel()
```

AST · строки 922–922

```
922 Инициализирует — : mMin(std::numeric_limits<SdfValueT>::max()), mMax(-mMin), mFltMinExists(false), mFltMaxExists(true)
922 Пустое тело функции.
```

<a id="sym-1871853"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::MinMaxKernel::MinMaxKernel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 923 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::MinMaxKernel::MinMaxKernel(MinMaxKernel & other,tbb::split)
```

AST · строки 923–923

```
923 Инициализирует — : mMin(other.mMin), mMax(other.mMax), mFltMinExists(other.mFltMinExists), mFltMaxExists(other.mFltMaxExists)
923 Пустое тело функции.
```

<a id="sym-1871854"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::MinMaxKernel::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 925 · function

```
math::MinMax<SdfValueT> openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::MinMaxKernel::run(const SdfGridT & grid)
```

AST · строки 925–930

```
927 Объявляет — LeafMgr mgr(grid.tree());
928 Вызывает tbb::parallel_reduce(mgr.leafRange(), *this)
929 Возвращает math::MinMax<SdfValueT>(mMin, mMax)
```

<a id="sym-1871855"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::MinMaxKernel::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 932 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::MinMaxKernel::operator ()(const LeafRange & r)
```

AST · строки 932–945

```
934 Цикл — for (auto leafIter = r.begin(); leafIter; ++leafIter)
935   Цикл — for (auto voxelIter = leafIter->beginValueOn(); voxelIter; ++voxelIter)
936     Объявляет — const SdfValueT v = *voxelIter;
937     Объявляет — const bool vEqFltMin = v == -std::numeric_limits<SdfValueT>::max();
938     Объявляет — const bool vEqFltMax = v == std::numeric_limits<SdfValueT>::max();
939     Если (v < mMin && !vEqFltMin)
939       Записывает в mMin значение v
940     Если (v > mMax && !vEqFltMax)
940       Записывает в mMax значение v
941     Если (vEqFltMin)
941       Записывает в mFltMinExists значение true
942     Если (vEqFltMax)
942       Записывает в mFltMaxExists значение true
```

<a id="sym-1871856"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::MinMaxKernel::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 947 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::MinMaxKernel::join(const MinMaxKernel & other)
```

AST · строки 947–953

```
949 Если (other.mMin < mMin)
949   Записывает в mMin значение other.mMin
950 Если (other.mMax > mMax)
950   Записывает в mMax значение other.mMax
951 Записывает в mFltMinExists значение other.mFltMinExists || mFltMinExists
952 Записывает в mFltMaxExists значение other.mFltMaxExists || mFltMaxExists
```

<a id="sym-1871857"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::PruneMinMaxFltKernel::PruneMinMaxFltKernel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 963 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::PruneMinMaxFltKernel::PruneMinMaxFltKernel(SdfValueT min,SdfValueT max)
```

AST · строки 963–963

```
963 Инициализирует — : mMin(min), mMax(max)
963 Пустое тело функции.
```

<a id="sym-1871858"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::PruneMinMaxFltKernel::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 966 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::PruneMinMaxFltKernel::operator ()(typename SdfTreeT::RootNodeType & node,size_t=1) const
```

AST · строки 966–975

```
967 Цикл — for (auto iter = node.beginValueAll(); iter; ++iter)
968   Если (*iter == -std::numeric_limits<SdfValueT>::max())
969     Вызывает iter.setValue(mMin)
971   Если (*iter == std::numeric_limits<SdfValueT>::max())
972     Вызывает iter.setValue(mMax)
```

<a id="sym-1871859"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::PruneMinMaxFltKernel::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 979 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::PruneMinMaxFltKernel::operator ()(NodeT & node,size_t=1) const
```

AST · строки 979–989

```
981 Цикл — for (auto iter = node.beginValueAll(); iter; ++iter)
982   Если (*iter == -std::numeric_limits<SdfValueT>::max())
983     Вызывает iter.setValue(mMin)
985   Если (*iter == std::numeric_limits<SdfValueT>::max())
986     Вызывает iter.setValue(mMax)
```

<a id="sym-1871860"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::PruneMinMaxFltKernel::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 992 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::PruneMinMaxFltKernel::operator ()(typename SdfTreeT::LeafNodeType & leaf,size_t=1) const
```

AST · строки 992–1002

```
994 Цикл — for (auto iter = leaf.beginValueOn(); iter; ++iter)
995   Если (*iter == -std::numeric_limits<SdfValueT>::max())
996     Вызывает iter.setValue(mMin)
998   Если (*iter == std::numeric_limits<SdfValueT>::max())
999     Вызывает iter.setValue(mMax)
```

<a id="sym-1871861"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::DilateKernel::DilateKernel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1013 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::DilateKernel::DilateKernel(FastSweeping & parent)
```

AST · строки 1013–1018

```
1014 Инициализирует — : mParent(&parent), mBackground(parent.mSdfGrid->background())
1017 Записывает в mSdfGridInput значение mParent->mSdfGrid->deepCopy()
```

<a id="sym-1871862"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::DilateKernel::DilateKernel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1019 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::DilateKernel::DilateKernel(const DilateKernel & parent)
```

Явное объявление · строки 1019–1019

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1871863"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::DilateKernel::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1020 · prototype

```
DilateKernel & openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::DilateKernel::operator =(const DilateKernel &)
```

Явное объявление · строки 1020–1020

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1871864"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::DilateKernel::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1022 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::DilateKernel::run(int dilation,NearestNeighbors nn)
```

AST · строки 1022–1109

```
1024 Ветка препроцессора — #ifdef BENCHMARK_FAST_SWEEPING
1025   Объявляет — util::CpuTimer timer("Construct LeafManager");
1027 Объявляет — tree::LeafManager<SdfTreeT> mgr(mParent->mSdfGrid->tree());
1029 Ветка препроцессора — #ifdef BENCHMARK_FAST_SWEEPING
1030   Вызывает timer.restart("Changing background value")
1032 Объявляет — static const SdfValueT Unknown = std::numeric_limits<SdfValueT>::max();
1033 Вызывает changeLevelSetBackground(mgr, Unknown)
1035 Ветка препроцессора — #ifdef BENCHMARK_FAST_SWEEPING
1036   Вызывает timer.restart("Dilating and updating mgr (parallel)")
1040 Объявляет — const int delta = 5;
1041 Цикл — for (int i=0, d = dilation/delta; i<d; ++i)
1041   Вызывает dilateActiveValues(mgr, delta, nn, IGNORE_TILES)
1042 Вызывает dilateActiveValues(mgr, dilation % delta, nn, IGNORE_TILES)
1046 Ветка препроцессора — #ifdef BENCHMARK_FAST_SWEEPING
1047   Вызывает timer.restart("Initializing grid and sweep mask")
1050 Вызывает mParent->mSweepMask.clear()
1051 Вызывает mParent->mSweepMask.topologyUnion(mParent->mSdfGrid->constTree())
1053 Операция — using LeafManagerT = tree::LeafManager<typename SdfGridT::TreeType>;
1054 Операция — using LeafT = typename SdfGridT::TreeType::LeafNodeType;
1056 Объявляет — const FastSweepingDomain mode = mParent->mSweepDirection;
1058 Объявляет — LeafManagerT leafManager(mParent->mSdfGrid->tree());
1060 Объявляет — auto kernel = [&](LeafT& leaf, size_t /*leafIdx*/) { static const SdfValueT Unknown = std::numeric_limits<SdfValueT>::max(); const SdfValueT background = mBackground;//local copy auto* maskLeaf = mParent->mSweepMask.probeLeaf(leaf.origin()); SdfConstAccT sdfInputAcc(mSdfGridInput->tree()); OPENVDB_ASSERT(maskLeaf); for (auto voxelIter = leaf.beginValueOn(); voxelIter; ++voxelIter) { const SdfValueT value = *voxelIter; SdfValueT inputValue; const Coord ijk = voxelIter.getCoord(); if (math::Abs(value) < background) {// disable boundary voxels from the mask tree maskLeaf->setValueOff(voxelIter.pos()); } else { switch (mode) { case FastSweepingDomain::SWEEP_ALL : voxelIter.setValue(value > 0 ? Unknown : -Unknown); break; case FastSweepingDomain::SWEEP_GREATER_THAN_ISOVALUE : if (value > 0) voxelIter.setValue(Unknown); else { maskLeaf->setValueOff(voxelIter.pos()); bool isInputOn = sdfInputAcc.probeValue(ijk, inputValue); if ( !isInputOn ) voxelIter.setValueOff(); else voxelIter.setValue(inputValue); } break; case FastSweepingDomain::SWEEP_LESS_THAN_ISOVALUE : if (value < 0) voxelIter.setValue(-Unknown); else { maskLeaf->setValueOff(voxelIter.pos()); bool isInputOn = sdfInputAcc.probeValue(ijk, inputValue); if ( !isInputOn ) voxelIter.setValueOff(); else voxelIter.setValue(inputValue); } break; } } } };
1101 Вызывает leafManager.foreach( kernel )
1104 Вызывает mParent->computeSweepMaskLeafOrigins()
1106 Ветка препроцессора — #ifdef BENCHMARK_FAST_SWEEPING
1107   Вызывает timer.stop()
```

<a id="sym-1871865"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::DilateKernel::run::__anon777827f80a02

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1060 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::DilateKernel::run::__anon777827f80a02(LeafT& leaf, size_t )
```

Лямбда AST · строки 1060–1099

```
1060 Захват лямбды — [&]
1061 Объявляет — static const SdfValueT Unknown = std::numeric_limits<SdfValueT>::max();
1062 Объявляет — const SdfValueT background = mBackground;
1063 Объявляет — auto* maskLeaf = mParent->mSweepMask.probeLeaf(leaf.origin());
1064 Объявляет — SdfConstAccT sdfInputAcc(mSdfGridInput->tree());
1065 Вызывает OPENVDB_ASSERT(maskLeaf)
1066 Цикл — for (auto voxelIter = leaf.beginValueOn(); voxelIter; ++voxelIter)
1067   Объявляет — const SdfValueT value = *voxelIter;
1068   Объявляет — SdfValueT inputValue;
1069   Объявляет — const Coord ijk = voxelIter.getCoord();
1071   Если (math::Abs(value) < background)
1072     Вызывает maskLeaf->setValueOff(voxelIter.pos())
1073   Иначе
1074     Выбор ветви — switch (mode)
1075       Ветка FastSweepingDomain::SWEEP_ALL
1076         Вызывает voxelIter.setValue(value > 0 ? Unknown : -Unknown)
1077         Выходит из ближайшего цикла или switch — break;
1078       Ветка FastSweepingDomain::SWEEP_GREATER_THAN_ISOVALUE
1079         Если (value > 0)
1079           Вызывает voxelIter.setValue(Unknown)
1080         Иначе
1081           Вызывает maskLeaf->setValueOff(voxelIter.pos())
1082           Объявляет — bool isInputOn = sdfInputAcc.probeValue(ijk, inputValue);
1083           Если ( !isInputOn )
1083             Вызывает voxelIter.setValueOff()
1084           Иначе
1084             Вызывает voxelIter.setValue(inputValue)
1086         Выходит из ближайшего цикла или switch — break;
1087       Ветка FastSweepingDomain::SWEEP_LESS_THAN_ISOVALUE
1088         Если (value < 0)
1088           Вызывает voxelIter.setValue(-Unknown)
1089         Иначе
1090           Вызывает maskLeaf->setValueOff(voxelIter.pos())
1091           Объявляет — bool isInputOn = sdfInputAcc.probeValue(ijk, inputValue);
1092           Если ( !isInputOn )
1092             Вызывает voxelIter.setValueOff()
1093           Иначе
1093             Вызывает voxelIter.setValue(inputValue)
1095         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1871866"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitSdf::InitSdf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1123 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitSdf::InitSdf(FastSweeping & parent)
```

AST · строки 1123–1124

```
1123 Инициализирует — : mParent(&parent), mSdfGrid(parent.mSdfGrid.get()), mIsoValue(0), mAboveSign(0)
1124 Пустое тело функции.
```

<a id="sym-1871867"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitSdf::InitSdf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1125 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitSdf::InitSdf(const InitSdf &)
```

Явное объявление · строки 1125–1125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1871868"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitSdf::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1126 · prototype

```
InitSdf & openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitSdf::operator =(const InitSdf &)
```

Явное объявление · строки 1126–1126

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1871869"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitSdf::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1128 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitSdf::run(SdfValueT isoValue)
```

AST · строки 1128–1163

```
1130 Записывает в mIsoValue значение isoValue
1131 Записывает в mAboveSign значение mParent->mIsInputSdf ? SdfValueT(1) : SdfValueT(-1)
1132 Объявляет — SdfTreeT &tree = mSdfGrid->tree();
1133 Объявляет — const bool hasActiveTiles = tree.hasActiveTiles();
1135 Если (mParent->mIsInputSdf && hasActiveTiles)
1136   Вызывает OPENVDB_THROW(RuntimeError, "FastSweeping: A SDF should not have active tiles!")
1139 Ветка препроцессора — #ifdef BENCHMARK_FAST_SWEEPING
1140   Объявляет — util::CpuTimer timer("Initialize voxels");
1142 Вызывает mParent->mSweepMask.clear()
1143 Вызывает mParent->mSweepMask.topologyUnion(mParent->mSdfGrid->constTree())
1146 Объявляет — tree::LeafManager<SdfTreeT> mgr(tree, 1);
1147 Вызывает tbb::parallel_for(mgr.leafRange(32), *this)
1148 Вызывает mgr.swapLeafBuffer(1)
1151 Ветка препроцессора — #ifdef BENCHMARK_FAST_SWEEPING
1152   Вызывает timer.restart("Initialize tiles - new")
1155 Объявляет — tree::NodeManager<SdfTreeT, SdfTreeT::RootNodeType::LEVEL-1> mgr(tree);
1156 Вызывает mgr.foreachBottomUp(*this)
1157 Вызывает tree.root().setBackground(std::numeric_limits<SdfValueT>::max(), false)
1158 Если (hasActiveTiles)
1158   Вызывает tree.voxelizeActiveTiles()
1162 Вызывает mParent->computeSweepMaskLeafOrigins()
```

<a id="sym-1871870"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitSdf::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1165 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitSdf::operator ()(const LeafRange & r) const
```

AST · строки 1165–1207

```
1167 Объявляет — SweepMaskAccT sweepMaskAcc(mParent->mSweepMask);
1168 Объявляет — math::GradStencil<SdfGridT, false> stencil(*mSdfGrid);
1169 Объявляет — const SdfValueT isoValue = mIsoValue, above = mAboveSign*std::numeric_limits<SdfValueT>::max();
1170 Объявляет — const SdfValueT h = mAboveSign*static_cast<SdfValueT>(mSdfGrid->voxelSize()[0]);
1171 Цикл — for (auto leafIter = r.begin(); leafIter; ++leafIter)
1172   Объявляет — SdfValueT* sdf = leafIter.buffer(1).data();
1173   Цикл — for (auto voxelIter = leafIter->beginValueAll(); voxelIter; ++voxelIter)
1174     Объявляет — const SdfValueT value = *voxelIter;
1175     Объявляет — const bool isAbove = value > isoValue;
1176     Если (!voxelIter.isValueOn())
1177       Записывает в sdf[voxelIter.pos()] значение isAbove ? above : -above
1178     Иначе
1179       Объявляет — const Coord ijk = voxelIter.getCoord();
1180       Вызывает stencil.moveTo(ijk, value)
1181       Объявляет — const auto mask = stencil.intersectionMask( isoValue );
1182       Если (mask.none())
1183         Записывает в sdf[voxelIter.pos()] значение isAbove ? above : -above
1184       Иначе
1186         Вызывает sweepMaskAcc.setValueOff(ijk)
1187         Объявляет — const SdfValueT delta = value - isoValue;
1188         Если (math::isApproxZero(delta))
1189           Записывает в sdf[voxelIter.pos()] значение 0
1190         Иначе
1191           Объявляет — SdfValueT sum = 0;
1192           Цикл — for (int i=0; i<6;)
1193             Объявляет — SdfValueT d = std::numeric_limits<SdfValueT>::max(), d2;
1194             Если (mask.test(i++))
1194               Записывает в d значение math::Abs(delta/(value-stencil.getValue(i)))
1195             Если (mask.test(i++))
1196               Записывает в d2 значение math::Abs(delta/(value-stencil.getValue(i)))
1197               Если (d2 < d)
1197                 Записывает в d значение d2
1199             Если (d < std::numeric_limits<SdfValueT>::max())
1199               Обновляет sum операцией += с 1/(d*d)
1201           Записывает в sdf[voxelIter.pos()] значение isAbove ? h / math::Sqrt(sum) : -h / math::Sqrt(sum)
```

<a id="sym-1871871"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitSdf::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1210 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitSdf::operator ()(const RootOrInternalNodeT & node) const
```

AST · строки 1210–1217

```
1212 Объявляет — const SdfValueT isoValue = mIsoValue, above = mAboveSign*std::numeric_limits<SdfValueT>::max();
1213 Цикл — for (auto it = node.cbeginValueAll(); it; ++it)
1214   Объявляет — SdfValueT& v = const_cast<SdfValueT&>(*it);
1215   Записывает в v значение v > isoValue ? above : -above
```

<a id="sym-1871872"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitExt::InitExt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1234 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitExt::InitExt(FastSweeping & parent)
```

AST · строки 1234–1236

```
1234 Инициализирует — : mParent(&parent), mOpPool(nullptr), mSdfGrid(parent.mSdfGrid.get()), mExtGrid(parent.mExtGrid.get()), mIsoValue(0), mAboveSign(0)
1236 Пустое тело функции.
```

<a id="sym-1871873"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitExt::InitExt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1237 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitExt::InitExt(const InitExt &)
```

Явное объявление · строки 1237–1237

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1871874"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitExt::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1238 · prototype

```
InitExt & openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitExt::operator =(const InitExt &)
```

Явное объявление · строки 1238–1238

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1871875"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitExt::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1239 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitExt::run(SdfValueT isoValue,const OpT & opPrototype)
```

AST · строки 1239–1296

```
1241 Операция — static_assert(std::is_convertible<decltype(opPrototype(Vec3d(0))),ExtValueT>::value, "Invalid return type of functor");
1242 Если (!mExtGrid)
1243   Вызывает OPENVDB_THROW(RuntimeError, "FastSweeping::InitExt expected an extension grid!")
1246 Записывает в mAboveSign значение mParent->mIsInputSdf ? SdfValueT(1) : SdfValueT(-1)
1247 Записывает в mIsoValue значение isoValue
1248 Объявляет — auto &tree1 = mSdfGrid->tree();
1249 Объявляет — auto &tree2 = mExtGrid->tree();
1250 Объявляет — const bool hasActiveTiles = tree1.hasActiveTiles();
1252 Если (mParent->mIsInputSdf && hasActiveTiles)
1253   Вызывает OPENVDB_THROW(RuntimeError, "FastSweeping: A SDF should not have active tiles!")
1256 Ветка препроцессора — #ifdef BENCHMARK_FAST_SWEEPING
1257   Объявляет — util::CpuTimer timer("Initialize voxels");
1260 Вызывает mParent->mSweepMask.clear()
1261 Вызывает mParent->mSweepMask.topologyUnion(mParent->mSdfGrid->constTree())
1265 Объявляет — OpPoolT opPool(opPrototype);
1266 Записывает в mOpPool значение &opPool
1268 Объявляет — tree::LeafManager<SdfTreeT> mgr(tree1, 1);
1269 Вызывает tbb::parallel_for(mgr.leafRange(32), *this)
1270 Вызывает mgr.swapLeafBuffer(1)
1273 Ветка препроцессора — #ifdef BENCHMARK_FAST_SWEEPING
1274   Вызывает timer.restart("Initialize tiles")
1277 Объявляет — tree::NodeManager<SdfTreeT, SdfTreeT::RootNodeType::LEVEL-1> mgr(tree1);
1278 Вызывает mgr.foreachBottomUp(*this)
1279 Вызывает tree1.root().setBackground(std::numeric_limits<SdfValueT>::max(), false)
1280 Если (hasActiveTiles)
1281   Ветка препроцессора — #ifdef BENCHMARK_FAST_SWEEPING
1282     Вызывает timer.restart("Voxelizing active tiles")
1284   Вызывает tree1.voxelizeActiveTiles()
1285   Вызывает tree2.voxelizeActiveTiles()
1291 Вызывает mParent->computeSweepMaskLeafOrigins()
1293 Ветка препроцессора — #ifdef BENCHMARK_FAST_SWEEPING
1294   Вызывает timer.stop()
```

<a id="sym-1871876"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitExt::sumHelper

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1300 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitExt::sumHelper(ExtT & sum2,ExtT ext,bool update,const SdfT &) const
```

AST · строки 1300–1300

```
1300 Если (update)
1300   Записывает в sum2 значение ext
```

<a id="sym-1871877"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitExt::sumHelper

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1304 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitExt::sumHelper(ExtT & sum2,ExtT ext,bool,const SdfT & d2) const
```

AST · строки 1304–1304

```
1304 Обновляет sum2 операцией += с static_cast<ExtValueT>(d2 * ext)
```

<a id="sym-1871878"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitExt::extValHelper

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1307 · function

```
ExtT openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitExt::extValHelper(ExtT extSum,const SdfT &) const
```

AST · строки 1307–1307

```
1307 Возвращает extSum
```

<a id="sym-1871879"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitExt::extValHelper

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1310 · function

```
ExtT openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitExt::extValHelper(ExtT extSum,const SdfT & sdfSum) const
```

AST · строки 1310–1310

```
1310 Возвращает ExtT((SdfT(1) / sdfSum) * extSum)
```

<a id="sym-1871880"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitExt::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1312 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitExt::operator ()(const LeafRange & r) const
```

AST · строки 1312–1382

```
1314 Объявляет — ExtAccT acc(mExtGrid->tree());
1315 Объявляет — SweepMaskAccT sweepMaskAcc(mParent->mSweepMask);
1316 Объявляет — math::GradStencil<SdfGridT, false> stencil(*mSdfGrid);
1317 Объявляет — const math::Transform& xform = mExtGrid->transform();
1318 Объявляет — typename OpPoolT::reference op = mOpPool->local();
1319 Объявляет — const SdfValueT isoValue = mIsoValue, above = mAboveSign*std::numeric_limits<SdfValueT>::max();
1320 Объявляет — const SdfValueT h = mAboveSign*static_cast<SdfValueT>(mSdfGrid->voxelSize()[0]);
1321 Цикл — for (auto leafIter = r.begin(); leafIter; ++leafIter)
1322   Объявляет — SdfValueT *sdf = leafIter.buffer(1).data();
1323   Объявляет — ExtValueT *ext = acc.probeLeaf(leafIter->origin())->buffer().data();
1324   Цикл — for (auto voxelIter = leafIter->beginValueAll(); voxelIter; ++voxelIter)
1325     Объявляет — const SdfValueT value = *voxelIter;
1326     Объявляет — const bool isAbove = value > isoValue;
1327     Если (!voxelIter.isValueOn())
1328       Записывает в sdf[voxelIter.pos()] значение isAbove ? above : -above
1329     Иначе
1330       Объявляет — const Coord ijk = voxelIter.getCoord();
1331       Вызывает stencil.moveTo(ijk, value)
1332       Объявляет — const auto mask = stencil.intersectionMask( isoValue );
1333       Если (mask.none())
1334         Записывает в sdf[voxelIter.pos()] значение isAbove ? above : -above
1336       Иначе
1338         Вызывает sweepMaskAcc.setValueOff(ijk)
1339         Объявляет — const SdfValueT delta = value - isoValue;
1340         Если (math::isApproxZero(delta))
1341           Записывает в sdf[voxelIter.pos()] значение 0
1342           Записывает в ext[voxelIter.pos()] значение ExtValueT(op(xform.indexToWorld(ijk)))
1343         Иначе
1344           Объявляет — SdfValueT sum1 = 0;
1345           Объявляет — ExtValueT sum2 = zeroVal<ExtValueT>();
1350           Объявляет — SdfValueT minD = std::numeric_limits<SdfValueT>::max();
1351           Цикл — for (int n=0, i=0; i<6;)
1352             Объявляет — SdfValueT d = std::numeric_limits<SdfValueT>::max(), d2;
1353             Если (mask.test(i++))
1354               Записывает в d значение math::Abs(delta/(value-stencil.getValue(i)))
1355               Записывает в n значение i - 1
1357             Если (mask.test(i++))
1358               Записывает в d2 значение math::Abs(delta/(value-stencil.getValue(i)))
1359               Если (d2 < d)
1360                 Записывает в d значение d2
1361                 Записывает в n значение i - 1
1364             Если (d < std::numeric_limits<SdfValueT>::max())
1365               Записывает в d2 значение 1/(d*d)
1366               Обновляет sum1 операцией += с d2
1367               Объявляет — const Vec3R xyz(static_cast<SdfValueT>(ijk[0])+d*static_cast<SdfValueT>(FastSweeping::mOffset[n][0]), static_cast<SdfValueT>(ijk[1])+d*static_cast<SdfValueT>(FastSweeping::mOffset[n][1]), static_cast<SdfValueT>(ijk[2])+d*static_cast<SdfValueT>(FastSweeping::mOffset[n][2]));
1371               Вызывает sumHelper(sum2, ExtValueT(op(xform.indexToWorld(xyz))), d < minD, d2)
1372               Если (d < minD)
1372                 Записывает в minD значение d
1375           Записывает в ext[voxelIter.pos()] значение extValHelper(sum2, sum1)
1376           Записывает в sdf[voxelIter.pos()] значение isAbove ? h / math::Sqrt(sum1) : -h / math::Sqrt(sum1)
```

<a id="sym-1871881"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitExt::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1385 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::InitExt::operator ()(const RootOrInternalNodeT & node) const
```

AST · строки 1385–1392

```
1387 Объявляет — const SdfValueT isoValue = mIsoValue, above = mAboveSign*std::numeric_limits<SdfValueT>::max();
1388 Цикл — for (auto it = node.cbeginValueAll(); it; ++it)
1389   Объявляет — SdfValueT& v = const_cast<SdfValueT&>(*it);
1390   Записывает в v значение v > isoValue ? above : -above
```

<a id="sym-1871882"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::MaskKernel::MaskKernel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1408 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::MaskKernel::MaskKernel(FastSweeping & parent)
```

AST · строки 1408–1409

```
1408 Инициализирует — : mParent(&parent), mSdfGrid(parent.mSdfGrid.get())
1409 Пустое тело функции.
```

<a id="sym-1871883"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::MaskKernel::MaskKernel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1410 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::MaskKernel::MaskKernel(const MaskKernel & parent)
```

Явное объявление · строки 1410–1410

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1871884"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::MaskKernel::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1411 · prototype

```
MaskKernel & openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::MaskKernel::operator =(const MaskKernel &)
```

Явное объявление · строки 1411–1411

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1871885"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::MaskKernel::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1413 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::MaskKernel::run(const MaskTreeT & mask)
```

AST · строки 1413–1467

```
1415 Ветка препроцессора — #ifdef BENCHMARK_FAST_SWEEPING
1416   Объявляет — util::CpuTimer timer;
1418 Объявляет — auto &lsTree = mSdfGrid->tree();
1420 Объявляет — static const SdfValueT Unknown = std::numeric_limits<SdfValueT>::max();
1422 Ветка препроцессора — #ifdef BENCHMARK_FAST_SWEEPING
1423   Вызывает timer.restart("Changing background value")
1425 Вызывает changeLevelSetBackground(lsTree, Unknown)
1427 Ветка препроцессора — #ifdef BENCHMARK_FAST_SWEEPING
1428   Вызывает timer.restart("Union with mask")
1430 Вызывает lsTree.topologyUnion(mask)
1433 Объявляет — tree::LeafManager<const MaskTreeT> mgr(mask);
1435 Ветка препроцессора — #ifdef BENCHMARK_FAST_SWEEPING
1436   Вызывает timer.restart("Initializing grid and sweep mask")
1439 Вызывает mParent->mSweepMask.clear()
1440 Вызывает mParent->mSweepMask.topologyUnion(mParent->mSdfGrid->constTree())
1442 Операция — using LeafManagerT = tree::LeafManager<SweepMaskTreeT>;
1443 Операция — using LeafT = typename SweepMaskTreeT::LeafNodeType;
1444 Объявляет — LeafManagerT leafManager(mParent->mSweepMask);
1446 Объявляет — auto kernel = [&](LeafT& leaf, size_t /*leafIdx*/) { static const SdfValueT Unknown = std::numeric_limits<SdfValueT>::max(); SdfAccT acc(mSdfGrid->tree()); // The following hack is safe due to the topology union in // init and the fact that SdfValueT is known to be a floating point! SdfValueT *data = acc.probeLeaf(leaf.origin())->buffer().data(); for (auto voxelIter = leaf.beginValueOn(); voxelIter; ++voxelIter) {// mask voxels if (math::Abs( data[voxelIter.pos()] ) < Unknown ) { // disable boundary voxels from the mask tree voxelIter.setValue(false); } } };
1459 Вызывает leafManager.foreach( kernel )
1462 Вызывает mParent->computeSweepMaskLeafOrigins()
1464 Ветка препроцессора — #ifdef BENCHMARK_FAST_SWEEPING
1465   Вызывает timer.stop()
```

<a id="sym-1871886"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::MaskKernel::run::__anon777827f80b02

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1446 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::MaskKernel::run::__anon777827f80b02(LeafT& leaf, size_t )
```

Лямбда AST · строки 1446–1458

```
1446 Захват лямбды — [&]
1447 Объявляет — static const SdfValueT Unknown = std::numeric_limits<SdfValueT>::max();
1448 Объявляет — SdfAccT acc(mSdfGrid->tree());
1451 Объявляет — SdfValueT *data = acc.probeLeaf(leaf.origin())->buffer().data();
1452 Цикл — for (auto voxelIter = leaf.beginValueOn(); voxelIter; ++voxelIter)
1453   Если (math::Abs( data[voxelIter.pos()] ) < Unknown )
1455     Вызывает voxelIter.setValue(false)
```

<a id="sym-1871887"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::SweepingKernel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1478 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::SweepingKernel(FastSweeping & parent)
```

AST · строки 1478–1478

```
1478 Инициализирует — : mParent(&parent)
1478 Пустое тело функции.
```

<a id="sym-1871888"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::SweepingKernel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1479 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::SweepingKernel(const SweepingKernel &)
```

Явное объявление · строки 1479–1479

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1871889"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1480 · prototype

```
SweepingKernel & openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::operator =(const SweepingKernel &)
```

Явное объявление · строки 1480–1480

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1871890"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::computeVoxelSlices

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1484 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::computeVoxelSlices(HashOp hash)
```

AST · строки 1484–1591

```
1486 Ветка препроцессора — #ifdef BENCHMARK_FAST_SWEEPING
1487   Объявляет — util::CpuTimer timer;
1491 Объявляет — const SweepMaskTreeT& maskTree = mParent->mSweepMask;
1493 Операция — using LeafManagerT = typename tree::LeafManager<const SweepMaskTreeT>;
1494 Операция — using LeafT = typename SweepMaskTreeT::LeafNodeType;
1495 Объявляет — LeafManagerT leafManager(maskTree);
1502 Объявляет — constexpr int maskOffset = LeafT::DIM * 3;
1503 Объявляет — constexpr int maskRange = maskOffset * 2;
1506 Объявляет — std::vector<int8_t> leafSliceMasks(leafManager.leafCount()*maskRange);
1507 Объявляет — auto kernel1 = [&](const LeafT& leaf, size_t leafIdx) { const size_t leafOffset = leafIdx * maskRange; for (auto voxelIter = leaf.cbeginValueOn(); voxelIter; ++voxelIter) { const Coord ijk = LeafT::offsetToLocalCoord(voxelIter.pos()); leafSliceMasks[leafOffset + hash(ijk) + maskOffset] = uint8_t(1); } };
1514 Вызывает leafManager.foreach( kernel1 )
1519 Операция — using ThreadLocalMap = std::unordered_map</*voxelSliceKey=*/int64_t, /*leafIdx=*/std::deque<size_t>>;
1520 Объявляет — tbb::enumerable_thread_specific<ThreadLocalMap> pool;
1521 Объявляет — auto kernel2 = [&](const LeafT& leaf, size_t leafIdx) { ThreadLocalMap& map = pool.local(); const Coord& origin = leaf.origin(); const int64_t leafKey = hash(origin); const size_t leafOffset = leafIdx * maskRange; for (int sliceIdx = 0; sliceIdx < maskRange; sliceIdx++) { if (leafSliceMasks[leafOffset + sliceIdx] == uint8_t(1)) { const int64_t voxelSliceKey = leafKey+sliceIdx-maskOffset; map[voxelSliceKey].emplace_back(leafIdx); } } };
1533 Вызывает leafManager.foreach( kernel2 )
1538 Цикл — for (auto poolIt = pool.begin(); poolIt != pool.end(); ++poolIt)
1539   Объявляет — const ThreadLocalMap& map = *poolIt;
1540   Перебор — for (const auto& it : map)
1541     Перебор — for (const size_t leafIdx : it.second)
1542       Вызывает mVoxelSliceMap[it.first].emplace_back(leafIdx, NodeMaskPtrT())
1548 Вызывает mVoxelSliceKeys.reserve(mVoxelSliceMap.size())
1549 Перебор — for (const auto& it : mVoxelSliceMap)
1550   Вызывает mVoxelSliceKeys.push_back(it.first)
1554 Объявляет — auto kernel3 = [&](tbb::blocked_range<size_t>& range) { for (size_t i = range.begin(); i < range.end(); i++) { const int64_t key = mVoxelSliceKeys[i]; for (auto& it : mVoxelSliceMap[key]) { it.second = std::make_unique<NodeMaskT>(); } } };
1562 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, mVoxelSliceKeys.size()), kernel3)
1569 Объявляет — auto kernel4 = [&](tbb::blocked_range<size_t>& range) { for (size_t i = range.begin(); i < range.end(); i++) { const int64_t voxelSliceKey = mVoxelSliceKeys[i]; LeafSliceArray& leafSliceArray = mVoxelSliceMap[voxelSliceKey]; for (LeafSlice& leafSlice : leafSliceArray) { const size_t leafIdx = leafSlice.first; NodeMaskPtrT& nodeMask = leafSlice.second; const LeafT& leaf = leafManager.leaf(leafIdx); const Coord& origin = leaf.origin(); const int64_t leafKey = hash(origin); for (auto voxelIter = leaf.cbeginValueOn(); voxelIter; ++voxelIter) { const Index voxelIdx = voxelIter.pos(); const Coord ijk = LeafT::offsetToLocalCoord(voxelIdx); const int64_t key = leafKey + hash(ijk); if (key == voxelSliceKey) { nodeMask->setOn(voxelIdx); } } } } };
1590 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, mVoxelSliceKeys.size()), kernel4)
```

<a id="sym-1871891"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::computeVoxelSlices::__anon777827f80c02

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1507 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::computeVoxelSlices::__anon777827f80c02(const LeafT& leaf, size_t leafIdx)
```

Лямбда AST · строки 1507–1513

```
1507 Захват лямбды — [&]
1508 Объявляет — const size_t leafOffset = leafIdx * maskRange;
1509 Цикл — for (auto voxelIter = leaf.cbeginValueOn(); voxelIter; ++voxelIter)
1510   Объявляет — const Coord ijk = LeafT::offsetToLocalCoord(voxelIter.pos());
1511   Записывает в leafSliceMasks[leafOffset + hash(ijk) + maskOffset] значение uint8_t(1)
```

<a id="sym-1871892"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::computeVoxelSlices::__anon777827f80d02

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1521 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::computeVoxelSlices::__anon777827f80d02(const LeafT& leaf, size_t leafIdx)
```

Лямбда AST · строки 1521–1532

```
1521 Захват лямбды — [&]
1522 Объявляет — ThreadLocalMap& map = pool.local();
1523 Объявляет — const Coord& origin = leaf.origin();
1524 Объявляет — const int64_t leafKey = hash(origin);
1525 Объявляет — const size_t leafOffset = leafIdx * maskRange;
1526 Цикл — for (int sliceIdx = 0; sliceIdx < maskRange; sliceIdx++)
1527   Если (leafSliceMasks[leafOffset + sliceIdx] == uint8_t(1))
1528     Объявляет — const int64_t voxelSliceKey = leafKey+sliceIdx-maskOffset;
1529     Вызывает map[voxelSliceKey].emplace_back(leafIdx)
```

<a id="sym-1871893"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::computeVoxelSlices::__anon777827f80e02

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1554 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::computeVoxelSlices::__anon777827f80e02(tbb::blocked_range<size_t>& range)
```

Лямбда AST · строки 1554–1561

```
1554 Захват лямбды — [&]
1555 Цикл — for (size_t i = range.begin(); i < range.end(); i++)
1556   Объявляет — const int64_t key = mVoxelSliceKeys[i];
1557   Перебор — for (auto& it : mVoxelSliceMap[key])
1558     Записывает в it.second значение std::make_unique<NodeMaskT>()
```

<a id="sym-1871894"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::computeVoxelSlices::__anon777827f80f02

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1569 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::computeVoxelSlices::__anon777827f80f02(tbb::blocked_range<size_t>& range)
```

Лямбда AST · строки 1569–1589

```
1569 Захват лямбды — [&]
1570 Цикл — for (size_t i = range.begin(); i < range.end(); i++)
1571   Объявляет — const int64_t voxelSliceKey = mVoxelSliceKeys[i];
1572   Объявляет — LeafSliceArray& leafSliceArray = mVoxelSliceMap[voxelSliceKey];
1573   Перебор — for (LeafSlice& leafSlice : leafSliceArray)
1574     Объявляет — const size_t leafIdx = leafSlice.first;
1575     Объявляет — NodeMaskPtrT& nodeMask = leafSlice.second;
1576     Объявляет — const LeafT& leaf = leafManager.leaf(leafIdx);
1577     Объявляет — const Coord& origin = leaf.origin();
1578     Объявляет — const int64_t leafKey = hash(origin);
1579     Цикл — for (auto voxelIter = leaf.cbeginValueOn(); voxelIter; ++voxelIter)
1580       Объявляет — const Index voxelIdx = voxelIter.pos();
1581       Объявляет — const Coord ijk = LeafT::offsetToLocalCoord(voxelIdx);
1582       Объявляет — const int64_t key = leafKey + hash(ijk);
1583       Если (key == voxelSliceKey)
1584         Вызывает nodeMask->setOn(voxelIdx)
```

<a id="sym-1871895"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::NN::ijk

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1597 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::NN::ijk(const Coord & p,int i)
```

AST · строки 1597–1597

```
1597 Возвращает p + FastSweeping::mOffset[i]
```

<a id="sym-1871896"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::NN::NN

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1598 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::NN::NN()
```

AST · строки 1598–1598

```
1598 Инициализирует — : v(), n()
1598 Пустое тело функции.
```

<a id="sym-1871897"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::NN::NN

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1599 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::NN::NN(const SdfAccT & a,const Coord & p,int i)
```

AST · строки 1599–1599

```
1599 Инициализирует — : v(math::Abs(a.getValue(ijk(p,i)))), n(i)
1599 Пустое тело функции.
```

<a id="sym-1871898"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::NN::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1600 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::NN::operator ()(const Coord & p) const
```

Возвращает результат ijk с аргументами p, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1600–1600

```
1600 Возвращает ijk(p, n)
```

<a id="sym-1871899"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::NN::operator <

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1601 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::NN::operator <(const NN & rhs) const
```

Результат определяет оператор < для левого операнда v и правого операнда rhs.v.

AST · строки 1601–1601

```
1601 Возвращает v < rhs.v
```

<a id="sym-1871900"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::NN::operator bool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1602 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::NN::operator bool() const
```

Границы Ctags · строки 1602–1602

```
1602 Возвращает v < SdfValueT(1000)
```

<a id="sym-1871901"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::twoNghbr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1607 · function

```
ExtT openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::twoNghbr(const NN & d1,const NN & d2,const SdfT &,const ExtT & v1,const ExtT & v2) const
```

AST · строки 1607–1607

```
1607 Возвращает d1.v < d2.v ? v1 : v2
```

<a id="sym-1871902"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::twoNghbr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1611 · function

```
ExtT openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::twoNghbr(const NN & d1,const NN & d2,const SdfT & w,const ExtT & v1,const ExtT & v2) const
```

AST · строки 1611–1611

```
1611 Возвращает ExtT(w*(d1.v*v1 + d2.v*v2))
```

<a id="sym-1871903"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::threeNghbr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1615 · function

```
ExtT openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::threeNghbr(const NN & d1,const NN & d2,const NN & d3,const SdfT &,const ExtT & v1,const ExtT & v2,const ExtT & v3) const
```

AST · строки 1615–1619

```
1616 Объявляет — math::Vec3<SdfT> d(d1.v, d2.v, d3.v);
1617 Объявляет — math::Vec3<ExtT> v(v1, v2, v3);
1618 Возвращает v[static_cast<int>(math::MinIndex(d))]
```

<a id="sym-1871904"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::threeNghbr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1623 · function

```
ExtT openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::threeNghbr(const NN & d1,const NN & d2,const NN & d3,const SdfT & w,const ExtT & v1,const ExtT & v2,const ExtT & v3) const
```

AST · строки 1623–1625

```
1624 Возвращает ExtT(w*(d1.v*v1 + d2.v*v2 + d3.v*v3))
```

<a id="sym-1871905"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::sweep

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1627 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::sweep()
```

AST · строки 1627–1817

```
1629 Объявляет — typename ExtGridT::TreeType *tree2 = mParent->mExtGrid ? &mParent->mExtGrid->tree() : nullptr;
1630 Объявляет — typename ExtGridT::TreeType *tree3 = mParent->mExtGridInput ? &mParent->mExtGridInput->tree() : nullptr;
1632 Объявляет — const SdfValueT h = static_cast<SdfValueT>(mParent->mSdfGrid->voxelSize()[0]);
1633 Объявляет — const SdfValueT sqrt2h = math::Sqrt(SdfValueT(2))*h;
1634 Объявляет — const FastSweepingDomain mode = mParent->mSweepDirection;
1635 Объявляет — const bool isInputSdf = mParent->mIsInputSdf;
1640 Если (tree2 && mode != FastSweepingDomain::SWEEP_ALL)
1640   Вызывает OPENVDB_ASSERT(tree3)
1642 Объявляет — const std::vector<Coord>& leafNodeOrigins = mParent->mSweepMaskLeafOrigins;
1644 Объявляет — int64_t voxelSliceIndex(0);
1646 Объявляет — auto kernel = [&](const tbb::blocked_range<size_t>& range) { using LeafT = typename SdfGridT::TreeType::LeafNodeType; SdfAccT acc1(mParent->mSdfGrid->tree()); auto acc2 = std::unique_ptr<ExtAccT>(tree2 ? new ExtAccT(*tree2) : nullptr); auto acc3 = std::unique_ptr<ExtAccT>(tree3 ? new ExtAccT(*tree3) : nullptr); SdfValueT absV, sign, update, D; NN d1, d2, d3;//distance values and coordinates of closest neighbor points const LeafSliceArray& leafSliceArray = mVoxelSliceMap[voxelSliceIndex]; // Solves Godunov's scheme: [x-d1]^2 + [x-d2]^2 + [x-d3]^2 = h^2 // where [X] = (X>0?X:0) and ai=min(di+1,di-1) for (size_t i = range.begin(); i < range.end(); ++i) { // iterate over all leafs in the slice and extract the leaf // and node mask for each slice pattern const LeafSlice& leafSlice = leafSliceArray[i]; const size_t leafIdx = leafSlice.first; const NodeMaskPtrT& nodeMask = leafSlice.second; const Coord& origin = leafNodeOrigins[leafIdx]; Coord ijk; for (auto indexIter = nodeMask->beginOn(); indexIter; ++indexIter) { // Get coordinate of center point of the FD stencil ijk = origin + LeafT::offsetToLocalCoord(indexIter.pos()); // Find the closes neighbors in the three axial directions d1 = std::min(NN(acc1, ijk, 0), NN(acc1, ijk, 1)); d2 = std::min(NN(acc1, ijk, 2), NN(acc1, ijk, 3)); d3 = std::min(NN(acc1, ijk, 4), NN(acc1, ijk, 5)); if (!(d1 || d2 || d3)) continue;//no valid neighbors // Get the center point of the FD stencil (assumed to be an active voxel) // Note this const_cast is normally unsafe but by design we know the tree // to be static, of floating-point type and containing active voxels only! SdfValueT &value = const_cast<SdfValueT&>(acc1.getValue(ijk)); // Extract the sign sign = value >= SdfValueT(0) ? SdfValueT(1) : SdfValueT(-1); // Absolute value absV = math::Abs(value); // sort values so d1 <= d2 <= d3 if (d2 < d1) std::swap(d1, d2); if (d3 < d2) std::swap(d2, d3); if (d2 < d1) std::swap(d1, d2); // Test if there is a solution depending on ONE of the neighboring voxels // if d2 - d1 >= h => d2 >= d1 + h then: // (x-d1)^2=h^2 => x = d1 + h update = d1.v + h; if (update <= d2.v) { if (update < absV) { value = sign * update; if (acc2) { // There is an assert upstream to check if mExtGridInput exists if mode != SWEEP_ALL ExtValueT updateExt = acc2->getValue(d1(ijk)); if (mode == FastSweepingDomain::SWEEP_GREATER_THAN_ISOVALUE) { if (isInputSdf) updateExt = (value >= SdfValueT(0)) ? acc2->getValue(d1(ijk)) : acc3->getValue(ijk); else updateExt = (value <= SdfValueT(0)) ? acc2->getValue(d1(ijk)) : acc3->getValue(ijk); } // SWEEP_GREATER_THAN_ISOVALUE else if (mode == FastSweepingDomain::SWEEP_LESS_THAN_ISOVALUE) { if (isInputSdf) updateExt = (value <= SdfValueT(0)) ? acc2->getValue(d1(ijk)) : acc3->getValue(ijk); else updateExt = (value >= SdfValueT(0)) ? acc2->getValue(d1(ijk)) : acc3->getValue(ijk); } // SWEEP_LESS_THAN_ISOVALUE acc2->setValue(ijk, updateExt); }//update ext? }//update sdf? continue; }// one neighbor case // Test if there is a solution depending on TWO of the neighboring voxels // (x-d1)^2 + (x-d2)^2 = h^2 //D = SdfValueT(2) * h * h - math::Pow2(d1.v - d2.v);// = 2h^2-(d1-d2)^2 //if (D >= SdfValueT(0)) {// non-negative discriminant if (d2.v <= sqrt2h + d1.v) { D = SdfValueT(2) * h * h - math::Pow2(d1.v - d2.v);// = 2h^2-(d1-d2)^2 update = SdfValueT(0.5) * (d1.v + d2.v + std::sqrt(D)); if (update > d2.v && update <= d3.v) { if (update < absV) { value = sign * update; if (acc2) { d1.v -= update; d2.v -= update; // affine combination of two neighboring extension values const SdfValueT w = SdfValueT(1)/(d1.v+d2.v); const ExtValueT v1 = acc2->getValue(d1(ijk)); const ExtValueT v2 = acc2->getValue(d2(ijk)); const ExtValueT extVal = twoNghbr(d1, d2, w, v1, v2); ExtValueT updateExt = extVal; if (mode == FastSweepingDomain::SWEEP_GREATER_THAN_ISOVALUE) { if (isInputSdf) updateExt = (value >= SdfValueT(0)) ? extVal : acc3->getValue(ijk); else updateExt = (value <= SdfValueT(0)) ? extVal : acc3->getValue(ijk); } // SWEEP_GREATER_THAN_ISOVALUE else if (mode == FastSweepingDomain::SWEEP_LESS_THAN_ISOVALUE) { if (isInputSdf) updateExt = (value <= SdfValueT(0)) ? extVal : acc3->getValue(ijk); else updateExt = (value >= SdfValueT(0)) ? extVal : acc3->getValue(ijk); } // SWEEP_LESS_THAN_ISOVALUE acc2->setValue(ijk, updateExt); }//update ext? }//update sdf? continue; }//test for two neighbor case }//test for non-negative determinant // Test if there is a solution depending on THREE of the neighboring voxels // (x-d1)^2 + (x-d2)^2 + (x-d3)^2 = h^2 // 3x^2 - 2(d1 + d2 + d3)x + d1^2 + d2^2 + d3^2 = h^2 // ax^2 + bx + c=0, a=3, b=-2(d1+d2+d3), c=d1^2 + d2^2 + d3^2 - h^2 const SdfValueT d123 = d1.v + d2.v + d3.v; D = d123*d123 - SdfValueT(3)*(d1.v*d1.v + d2.v*d2.v + d3.v*d3.v - h * h); if (D >= SdfValueT(0)) {// non-negative discriminant update = SdfValueT(1.0/3.0) * (d123 + std::sqrt(D));//always passes test //if (update > d3.v) {//disabled due to round-off errors if (update < absV) { value = sign * update; if (acc2) { d1.v -= update; d2.v -= update; d3.v -= update; // affine combination of three neighboring extension values const SdfValueT w = SdfValueT(1)/(d1.v+d2.v+d3.v); const ExtValueT v1 = acc2->getValue(d1(ijk)); const ExtValueT v2 = acc2->getValue(d2(ijk)); const ExtValueT v3 = acc2->getValue(d3(ijk)); const ExtValueT extVal = threeNghbr(d1, d2, d3, w, v1, v2, v3); ExtValueT updateExt = extVal; if (mode == FastSweepingDomain::SWEEP_GREATER_THAN_ISOVALUE) { if (isInputSdf) updateExt = (value >= SdfValueT(0)) ? extVal : acc3->getValue(ijk); else updateExt = (value <= SdfValueT(0)) ? extVal : acc3->getValue(ijk); } // SWEEP_GREATER_THAN_ISOVALUE else if (mode == FastSweepingDomain::SWEEP_LESS_THAN_ISOVALUE) { if (isInputSdf) updateExt = (value <= SdfValueT(0)) ? extVal : acc3->getValue(ijk); else updateExt = (value >= SdfValueT(0)) ? extVal : acc3->getValue(ijk); } // SWEEP_LESS_THAN_ISOVALUE acc2->setValue(ijk, updateExt); }//update ext? }//update sdf? }//test for non-negative determinant }//loop over coordinates } };
1797 Ветка препроцессора — #ifdef BENCHMARK_FAST_SWEEPING
1798   Объявляет — util::CpuTimer timer("Forward  sweep");
1801 Цикл — for (size_t i = 0; i < mVoxelSliceKeys.size(); i++)
1802   Записывает в voxelSliceIndex значение mVoxelSliceKeys[i]
1803   Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, mVoxelSliceMap[voxelSliceIndex].size()), kernel)
1806 Ветка препроцессора — #ifdef BENCHMARK_FAST_SWEEPING
1807   Вызывает timer.restart("Backward sweeps")
1809 Цикл — for (size_t i = mVoxelSliceKeys.size(); i > 0; i--)
1810   Записывает в voxelSliceIndex значение mVoxelSliceKeys[i-1]
1811   Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, mVoxelSliceMap[voxelSliceIndex].size()), kernel)
1814 Ветка препроцессора — #ifdef BENCHMARK_FAST_SWEEPING
1815   Вызывает timer.stop()
```

<a id="sym-1871906"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::sweep::__anon777827f81002

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1646 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FastSweeping::SweepingKernel::sweep::__anon777827f81002(const tbb::blocked_range<size_t>& range)
```

Лямбда AST · строки 1646–1795

```
1646 Захват лямбды — [&]
1647 Операция — using LeafT = typename SdfGridT::TreeType::LeafNodeType;
1649 Объявляет — SdfAccT acc1(mParent->mSdfGrid->tree());
1650 Объявляет — auto acc2 = std::unique_ptr<ExtAccT>(tree2 ? new ExtAccT(*tree2) : nullptr);
1651 Объявляет — auto acc3 = std::unique_ptr<ExtAccT>(tree3 ? new ExtAccT(*tree3) : nullptr);
1652 Объявляет — SdfValueT absV, sign, update, D;
1653 Объявляет — NN d1, d2, d3;
1655 Объявляет — const LeafSliceArray& leafSliceArray = mVoxelSliceMap[voxelSliceIndex];
1659 Цикл — for (size_t i = range.begin(); i < range.end(); ++i)
1664   Объявляет — const LeafSlice& leafSlice = leafSliceArray[i];
1665   Объявляет — const size_t leafIdx = leafSlice.first;
1666   Объявляет — const NodeMaskPtrT& nodeMask = leafSlice.second;
1668   Объявляет — const Coord& origin = leafNodeOrigins[leafIdx];
1670   Объявляет — Coord ijk;
1671   Цикл — for (auto indexIter = nodeMask->beginOn(); indexIter; ++indexIter)
1674     Записывает в ijk значение origin + LeafT::offsetToLocalCoord(indexIter.pos())
1677     Записывает в d1 значение std::min(NN(acc1, ijk, 0), NN(acc1, ijk, 1))
1678     Записывает в d2 значение std::min(NN(acc1, ijk, 2), NN(acc1, ijk, 3))
1679     Записывает в d3 значение std::min(NN(acc1, ijk, 4), NN(acc1, ijk, 5))
1681     Если (!(d1 || d2 || d3))
1681       Переходит к следующей итерации — continue;
1686     Объявляет — SdfValueT &value = const_cast<SdfValueT&>(acc1.getValue(ijk));
1689     Записывает в sign значение value >= SdfValueT(0) ? SdfValueT(1) : SdfValueT(-1)
1692     Записывает в absV значение math::Abs(value)
1695     Если (d2 < d1)
1695       Вызывает std::swap(d1, d2)
1696     Если (d3 < d2)
1696       Вызывает std::swap(d2, d3)
1697     Если (d2 < d1)
1697       Вызывает std::swap(d1, d2)
1702     Записывает в update значение d1.v + h
1703     Если (update <= d2.v)
1704       Если (update < absV)
1705         Записывает в value значение sign * update
1706         Если (acc2)
1708           Объявляет — ExtValueT updateExt = acc2->getValue(d1(ijk));
1709           Если (mode == FastSweepingDomain::SWEEP_GREATER_THAN_ISOVALUE)
1710             Если (isInputSdf)
1710               Записывает в updateExt значение (value >= SdfValueT(0)) ? acc2->getValue(d1(ijk)) : acc3->getValue(ijk)
1711             Иначе
1711               Записывает в updateExt значение (value <= SdfValueT(0)) ? acc2->getValue(d1(ijk)) : acc3->getValue(ijk)
1713           Иначе
1713             Если (mode == FastSweepingDomain::SWEEP_LESS_THAN_ISOVALUE)
1714               Если (isInputSdf)
1714                 Записывает в updateExt значение (value <= SdfValueT(0)) ? acc2->getValue(d1(ijk)) : acc3->getValue(ijk)
1715               Иначе
1715                 Записывает в updateExt значение (value >= SdfValueT(0)) ? acc2->getValue(d1(ijk)) : acc3->getValue(ijk)
1717           Вызывает acc2->setValue(ijk, updateExt)
1720       Переходит к следующей итерации — continue;
1727     Если (d2.v <= sqrt2h + d1.v)
1728       Записывает в D значение SdfValueT(2) * h * h - math::Pow2(d1.v - d2.v)
1729       Записывает в update значение SdfValueT(0.5) * (d1.v + d2.v + std::sqrt(D))
1730       Если (update > d2.v && update <= d3.v)
1731         Если (update < absV)
1732           Записывает в value значение sign * update
1733           Если (acc2)
1734             Обновляет d1.v операцией -= с update
1735             Обновляет d2.v операцией -= с update
1737             Объявляет — const SdfValueT w = SdfValueT(1)/(d1.v+d2.v);
1738             Объявляет — const ExtValueT v1 = acc2->getValue(d1(ijk));
1739             Объявляет — const ExtValueT v2 = acc2->getValue(d2(ijk));
1740             Объявляет — const ExtValueT extVal = twoNghbr(d1, d2, w, v1, v2);
1742             Объявляет — ExtValueT updateExt = extVal;
1743             Если (mode == FastSweepingDomain::SWEEP_GREATER_THAN_ISOVALUE)
1744               Если (isInputSdf)
1744                 Записывает в updateExt значение (value >= SdfValueT(0)) ? extVal : acc3->getValue(ijk)
1745               Иначе
1745                 Записывает в updateExt значение (value <= SdfValueT(0)) ? extVal : acc3->getValue(ijk)
1747             Иначе
1747               Если (mode == FastSweepingDomain::SWEEP_LESS_THAN_ISOVALUE)
1748                 Если (isInputSdf)
1748                   Записывает в updateExt значение (value <= SdfValueT(0)) ? extVal : acc3->getValue(ijk)
1749                 Иначе
1749                   Записывает в updateExt значение (value >= SdfValueT(0)) ? extVal : acc3->getValue(ijk)
1751             Вызывает acc2->setValue(ijk, updateExt)
1754         Переходит к следующей итерации — continue;
1762     Объявляет — const SdfValueT d123 = d1.v + d2.v + d3.v;
1763     Записывает в D значение d123*d123 - SdfValueT(3)*(d1.v*d1.v + d2.v*d2.v + d3.v*d3.v - h * h)
1764     Если (D >= SdfValueT(0))
1765       Записывает в update значение SdfValueT(1.0/3.0) * (d123 + std::sqrt(D))
1767       Если (update < absV)
1768         Записывает в value значение sign * update
1769         Если (acc2)
1770           Обновляет d1.v операцией -= с update
1771           Обновляет d2.v операцией -= с update
1772           Обновляет d3.v операцией -= с update
1774           Объявляет — const SdfValueT w = SdfValueT(1)/(d1.v+d2.v+d3.v);
1775           Объявляет — const ExtValueT v1 = acc2->getValue(d1(ijk));
1776           Объявляет — const ExtValueT v2 = acc2->getValue(d2(ijk));
1777           Объявляет — const ExtValueT v3 = acc2->getValue(d3(ijk));
1778           Объявляет — const ExtValueT extVal = threeNghbr(d1, d2, d3, w, v1, v2, v3);
1780           Объявляет — ExtValueT updateExt = extVal;
1781           Если (mode == FastSweepingDomain::SWEEP_GREATER_THAN_ISOVALUE)
1782             Если (isInputSdf)
1782               Записывает в updateExt значение (value >= SdfValueT(0)) ? extVal : acc3->getValue(ijk)
1783             Иначе
1783               Записывает в updateExt значение (value <= SdfValueT(0)) ? extVal : acc3->getValue(ijk)
1785           Иначе
1785             Если (mode == FastSweepingDomain::SWEEP_LESS_THAN_ISOVALUE)
1786               Если (isInputSdf)
1786                 Записывает в updateExt значение (value <= SdfValueT(0)) ? extVal : acc3->getValue(ijk)
1787               Иначе
1787                 Записывает в updateExt значение (value >= SdfValueT(0)) ? extVal : acc3->getValue(ijk)
1789           Вызывает acc2->setValue(ijk, updateExt)
```

<a id="sym-1871907"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::fogToSdf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1838 · function

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::fogToSdf(const GridT & fogGrid,typename GridT::ValueType isoValue,int nIter)
```

AST · строки 1838–1845

```
1842 Объявляет — FastSweeping<GridT> fs;
1843 Если (fs.initSdf(fogGrid, isoValue, /*isInputSdf*/false))
1843   Вызывает fs.sweep(nIter)
1844 Возвращает fs.sdfGrid()
```

<a id="sym-1871908"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::sdfToSdf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1849 · function

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::sdfToSdf(const GridT & sdfGrid,typename GridT::ValueType isoValue,int nIter)
```

AST · строки 1849–1856

```
1853 Объявляет — FastSweeping<GridT> fs;
1854 Если (fs.initSdf(sdfGrid, isoValue, /*isInputSdf*/true))
1854   Вызывает fs.sweep(nIter)
1855 Возвращает fs.sdfGrid()
```

<a id="sym-1871909"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::fogToExt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1860 · function

```
FogGridT::ValueConverter::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::fogToExt(const FogGridT & fogGrid,const ExtOpT & op,const ExtValueT & background,typename FogGridT::ValueType isoValue,int nIter,FastSweepingDomain mode,const typename FogGridT::template ValueConverter<ExtValueT>::Type::ConstPtr extGrid)
```

AST · строки 1860–1872

```
1868 Объявляет — FastSweeping<FogGridT, ExtValueT> fs;
1869 Если (fs.initExt(fogGrid, op, background, isoValue, /*isInputSdf*/false, mode, extGrid))
1870   Вызывает fs.sweep(nIter, /*finalize*/true)
1871 Возвращает fs.extGrid()
```

<a id="sym-1871910"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::sdfToExt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1876 · function

```
SdfGridT::ValueConverter::Type::Ptr openvdb::OPENVDB_VERSION_NAME::tools::sdfToExt(const SdfGridT & sdfGrid,const OpT & op,const ExtValueT & background,typename SdfGridT::ValueType isoValue,int nIter,FastSweepingDomain mode,const typename SdfGridT::template ValueConverter<ExtValueT>::Type::ConstPtr extGrid)
```

AST · строки 1876–1888

```
1884 Объявляет — FastSweeping<SdfGridT, ExtValueT> fs;
1885 Если (fs.initExt(sdfGrid, op, background, isoValue, /*isInputSdf*/true, mode, extGrid))
1886   Вызывает fs.sweep(nIter, /*finalize*/true)
1887 Возвращает fs.extGrid()
```

<a id="sym-1871911"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::fogToSdfAndExt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1892 · function

```
std::pair<typename FogGridT::Ptr,typename FogGridT::ValueConverter::Type::Ptr> openvdb::OPENVDB_VERSION_NAME::tools::fogToSdfAndExt(const FogGridT & fogGrid,const ExtOpT & op,const ExtValueT & background,typename FogGridT::ValueType isoValue,int nIter,FastSweepingDomain mode,const typename FogGridT::template ValueConverter<ExtValueT>::Type::ConstPtr extGrid)
```

AST · строки 1892–1904

```
1900 Объявляет — FastSweeping<FogGridT, ExtValueT> fs;
1901 Если (fs.initExt(fogGrid, op, background, isoValue, /*isInputSdf*/false, mode, extGrid))
1902   Вызывает fs.sweep(nIter, /*finalize*/true)
1903 Возвращает std::make_pair(fs.sdfGrid(), fs.extGrid())
```

<a id="sym-1871912"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::sdfToSdfAndExt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1908 · function

```
std::pair<typename SdfGridT::Ptr,typename SdfGridT::ValueConverter::Type::Ptr> openvdb::OPENVDB_VERSION_NAME::tools::sdfToSdfAndExt(const SdfGridT & sdfGrid,const ExtOpT & op,const ExtValueT & background,typename SdfGridT::ValueType isoValue,int nIter,FastSweepingDomain mode,const typename SdfGridT::template ValueConverter<ExtValueT>::Type::ConstPtr extGrid)
```

AST · строки 1908–1920

```
1916 Объявляет — FastSweeping<SdfGridT, ExtValueT> fs;
1917 Если (fs.initExt(sdfGrid, op, background, isoValue, /*isInputSdf*/true, mode, extGrid))
1918   Вызывает fs.sweep(nIter, /*finalize*/true)
1919 Возвращает std::make_pair(fs.sdfGrid(), fs.extGrid())
```

<a id="sym-1871913"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::dilateSdf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1924 · function

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::dilateSdf(const GridT & sdfGrid,int dilation,NearestNeighbors nn,int nIter,FastSweepingDomain mode)
```

AST · строки 1924–1933

```
1930 Объявляет — FastSweeping<GridT> fs;
1931 Если (fs.initDilate(sdfGrid, dilation, nn, /*sweep direction*/ mode))
1931   Вызывает fs.sweep(nIter)
1932 Возвращает fs.sdfGrid()
```

<a id="sym-1871914"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::maskSdf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FastSweeping.h, строка 1937 · function

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::tools::maskSdf(const GridT & sdfGrid,const Grid<MaskTreeT> & mask,bool ignoreActiveTiles,int nIter)
```

AST · строки 1937–1945

```
1942 Объявляет — FastSweeping<GridT> fs;
1943 Если (fs.initMask(sdfGrid, mask, ignoreActiveTiles))
1943   Вызывает fs.sweep(nIter)
1944 Возвращает fs.sdfGrid()
```

<a id="sym-1871915"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::Filter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 64 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Filter::Filter(GridT & grid,InterruptT * interrupt=nullptr)
```

AST · строки 64–73

```
65 Инициализирует — : mGrid(&grid) , mTask(nullptr) , mInterrupter(interrupt) , mMask(nullptr) , mGrainSize(1) , mMinMask(0) , mMaxMask(1) , mInvertMask(false) , mTiles(false)
73 Пустое тело функции.
```

<a id="sym-1871916"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::Filter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 78 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Filter::Filter(const Filter & other)
```

AST · строки 78–87

```
79 Инициализирует — : mGrid(other.mGrid) , mTask(other.mTask) , mInterrupter(other.mInterrupter) , mMask(other.mMask) , mGrainSize(other.mGrainSize) , mMinMask(other.mMinMask) , mMaxMask(other.mMaxMask) , mInvertMask(other.mInvertMask) , mTiles(other.mTiles)
87 Пустое тело функции.
```

<a id="sym-1871917"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::getGrainSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 90 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::Filter::getGrainSize() const
```

AST · строки 90–90

```
90 Возвращает mGrainSize
```

<a id="sym-1871918"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::setGrainSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 93 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Filter::setGrainSize(int grainsize)
```

Выполняет присваивание mGrainSize из grainsize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–93

```
93 Записывает в mGrainSize значение grainsize
```

<a id="sym-1871919"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::getProcessTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 96 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::Filter::getProcessTiles() const
```

AST · строки 96–96

```
96 Возвращает mTiles
```

<a id="sym-1871920"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::setProcessTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 103 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Filter::setProcessTiles(bool flag)
```

Выполняет присваивание mTiles из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–103

```
103 Записывает в mTiles значение flag
```

<a id="sym-1871921"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::minMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 107 · function

```
AlphaType openvdb::OPENVDB_VERSION_NAME::tools::Filter::minMask() const
```

AST · строки 107–107

```
107 Возвращает mMinMask
```

<a id="sym-1871922"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::maxMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 110 · function

```
AlphaType openvdb::OPENVDB_VERSION_NAME::tools::Filter::maxMask() const
```

AST · строки 110–110

```
110 Возвращает mMaxMask
```

<a id="sym-1871923"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::setMaskRange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 117 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Filter::setMaskRange(AlphaType min,AlphaType max)
```

AST · строки 117–122

```
119 Если (!(min < max))
119   Вызывает OPENVDB_THROW(ValueError, "Invalid mask range (expects min < max)")
120 Записывает в mMinMask значение min
121 Записывает в mMaxMask значение max
```

<a id="sym-1871924"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::isMaskInverted

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 126 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::Filter::isMaskInverted() const
```

AST · строки 126–126

```
126 Возвращает mInvertMask
```

<a id="sym-1871925"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::invertMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 129 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Filter::invertMask(bool invert=true)
```

Выполняет присваивание mInvertMask из invert. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–129

```
129 Записывает в mInvertMask значение invert
```

<a id="sym-1871926"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::mean

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 135 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::Filter::mean(int width=1,int iterations=1,const MaskType * mask=nullptr)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871958)

Комментарий исходника

```
@brief One iteration of a fast separable mean-value (i.e. box) filter.
@param width The width of the mean-value filter is 2*width+1 voxels.
@param iterations Number of times the mean-value filter is applied.
@param mask Optional alpha mask.
```

<a id="sym-1871927"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::gaussian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 144 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::Filter::gaussian(int width=1,int iterations=1,const MaskType * mask=nullptr)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871959)

Комментарий исходника

```
@brief One iteration of a fast separable Gaussian filter.

@note This is approximated as 4 iterations of a separable mean filter
which typically leads an approximation that's better than 95%!
@param width The width of the mean-value filter is 2*width+1 voxels.
@param iterations Number of times the mean-value filter is applied.
@param mask Optional alpha mask.
```

<a id="sym-1871928"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::median

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 152 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::Filter::median(int width=1,int iterations=1,const MaskType * mask=nullptr)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871960)

Комментарий исходника

```
@brief One iteration of a median-value filter

@note This filter is not separable and is hence relatively slow!
@param width The width of the mean-value filter is 2*width+1 voxels.
@param iterations Number of times the mean-value filter is applied.
@param mask Optional alpha mask.
```

<a id="sym-1871929"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::offset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 157 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::Filter::offset(ValueType offset,const MaskType * mask=nullptr)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871961)

Комментарий исходника

```
Offsets (i.e. adds) a constant value to all active voxels.
@param offset Offset in the same units as the grid.
@param mask Optional alpha mask.
```

<a id="sym-1871930"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 163 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Filter::operator ()(const RangeType & range) const
```

AST · строки 163–167

```
165 Если (mTask)
165   Вызывает mTask(const_cast<Filter*>(this), range)
166 Иначе
166   Вызывает OPENVDB_THROW(ValueError, "task is undefined - call median(), mean(), etc.")
```

<a id="sym-1871931"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::cook

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 177 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::Filter::cook(LeafManagerType & leafs)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871966)

<a id="sym-1871932"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::Avg::Avg

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 181 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Filter::Avg::Avg(const GridT * grid,Int32 w)
```

AST · строки 181–181

```
181 Инициализирует — : acc(grid->tree()), width(w), frac(1.f/float(2*w+1))
181 Пустое тело функции.
```

<a id="sym-1871933"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::Avg::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 182 · prototype

```
ValueType openvdb::OPENVDB_VERSION_NAME::tools::Filter::Avg::operator ()(Coord xyz)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871957)

<a id="sym-1871934"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::doBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 190 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::Filter::doBox(const RangeType & r,Int32 w)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871967)

Комментарий исходника

```
Private filter methods called by tbb::parallel_for threads
```

<a id="sym-1871935"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::doBoxX

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 191 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Filter::doBoxX(const RangeType & r,Int32 w)
```

AST · строки 191–191

```
191 Вызывает this->doBox<Avg<0> >(r,w)
```

<a id="sym-1871936"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::doBoxY

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 192 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Filter::doBoxY(const RangeType & r,Int32 w)
```

AST · строки 192–192

```
192 Вызывает this->doBox<Avg<1> >(r,w)
```

<a id="sym-1871937"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::doBoxZ

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 193 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Filter::doBoxZ(const RangeType & r,Int32 w)
```

AST · строки 193–193

```
193 Вызывает this->doBox<Avg<2> >(r,w)
```

<a id="sym-1871938"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::doMedian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 194 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::Filter::doMedian(const RangeType &,int)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871968)

<a id="sym-1871939"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::doOffset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 195 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::Filter::doOffset(const RangeType &,ValueType)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871969)

<a id="sym-1871940"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::wasInterrupted

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 197 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::Filter::wasInterrupted()
```

[Разбор связанной реализации](symbols-1872.md#sym-1871970)

Комментарий исходника

```
@return true if the process was interrupted
```

<a id="sym-1871941"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::Voxelizer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 224 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::Voxelizer(TreeT & tree,const bool allNeighbors,const size_t grainSize)
```

AST · строки 224–228

```
225 Инициализирует — : mVoxelTopology() , mManager(nullptr) , mGrainSize(grainSize) , mOp(tree, mVoxelTopology, allNeighbors ? 26 : 6)
228 Пустое тело функции.
```

<a id="sym-1871942"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::run

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 236 · function

```
int openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::run(const int width)
```

AST · строки 236–247

```
238 Если (!mOp.tree().hasActiveTiles())
238   Возвращает 0
239 Вызывает this->init()
240 Объявляет — int count = 0;
241 Цикл — for (int i = 0; i < width; i += int(TreeT::LeafNodeType::DIM), ++count)
242   Если (i > 0)
242     Вызывает mManager->rebuild()
243   Вызывает mManager->foreachBottomUp(mOp, mGrainSize > 0, mGrainSize)
244   Вызывает mOp.tree().topologyUnion(mVoxelTopology)
246 Возвращает count
```

<a id="sym-1871943"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 250 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::init()
```

AST · строки 250–261

```
252 Если (mManager)
253   Вызывает mManager->rebuild()
255 Иначе
258   Вызывает mVoxelTopology.topologyUnion(mOp.tree())
259   Вызывает mManager.reset(new NodeManagerT(mOp.tree()))
```

<a id="sym-1871944"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::CreateVoxelMask::CreateVoxelMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 268 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::CreateVoxelMask::CreateVoxelMask(TreeT & tree,MaskT & mask,const size_t NN)
```

AST · строки 268–269

```
269 Инициализирует — : mTree(tree), mVoxelTopology(mask), mNeighbors(NN)
269 Пустое тело функции.
```

<a id="sym-1871945"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::CreateVoxelMask::tree

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 271 · function

```
TreeT & openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::CreateVoxelMask::tree()
```

Границы Ctags · строки 271–271

```
271 Возвращает mTree
```

<a id="sym-1871946"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::CreateVoxelMask::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 275 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::CreateVoxelMask::operator ()(const LeafT &) const
```

Передаёт управление OPENVDB_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 275–275

```
275 Вызывает OPENVDB_ASSERT(false)
```

<a id="sym-1871947"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::CreateVoxelMask::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 277 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::CreateVoxelMask::operator ()(const RootT & node) const
```

AST · строки 277–321

```
279 Операция — using ChildT = typename RootT::ChildNodeType;
280 Объявляет — static constexpr Int32 CHILDDIM = Int32(ChildT::DIM);
281 Объявляет — static constexpr Int32 LEAFDIM = Int32(LeafT::DIM);
282 Объявляет — const Tester op(mTree, mNeighbors);
284 Объявляет — auto step = [&](const Coord& ijk, const size_t axis1, const size_t axis2, const auto& val) { Coord offset(0); Int32& a = offset[axis1]; Int32& b = offset[axis2]; for (a = 0; a < CHILDDIM; a+=LEAFDIM) { for (b = 0; b < CHILDDIM; b+=LEAFDIM) { const Coord childijk = ijk + offset; if (op.test(childijk, val)) { mVoxelTopology.touchLeaf(childijk); } } } offset.reset(CHILDDIM-1); for (a = 0; a < CHILDDIM; a+=LEAFDIM) { for (b = 0; b < CHILDDIM; b+=LEAFDIM) { const Coord childijk = ijk + offset; if (op.test(childijk, val)) { mVoxelTopology.touchLeaf(childijk); } } } };
313 Цикл — for (auto iter = node.cbeginValueOn(); iter; ++iter)
314   Объявляет — const Coord& ijk = iter.getCoord();
317   Вызывает step(ijk, 0, 1, *iter)
318   Вызывает step(ijk, 0, 2, *iter)
319   Вызывает step(ijk, 1, 2, *iter)
```

<a id="sym-1871948"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::CreateVoxelMask::operator ()::__anon9ccd0b8e0102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 289 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::CreateVoxelMask::operator ()::__anon9ccd0b8e0102(const Coord& ijk, const size_t axis1, const size_t axis2, const auto& val)
```

Лямбда AST · строки 289–311

```
285 Захват лямбды — [&]
290 Объявляет — Coord offset(0);
291 Объявляет — Int32& a = offset[axis1];
292 Объявляет — Int32& b = offset[axis2];
293 Цикл — for (a = 0; a < CHILDDIM; a+=LEAFDIM)
294   Цикл — for (b = 0; b < CHILDDIM; b+=LEAFDIM)
295     Объявляет — const Coord childijk = ijk + offset;
296     Если (op.test(childijk, val))
297       Вызывает mVoxelTopology.touchLeaf(childijk)
302 Вызывает offset.reset(CHILDDIM-1)
303 Цикл — for (a = 0; a < CHILDDIM; a+=LEAFDIM)
304   Цикл — for (b = 0; b < CHILDDIM; b+=LEAFDIM)
305     Объявляет — const Coord childijk = ijk + offset;
306     Если (op.test(childijk, val))
307       Вызывает mVoxelTopology.touchLeaf(childijk)
```

<a id="sym-1871949"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::CreateVoxelMask::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 324 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::CreateVoxelMask::operator ()(const NodeT & node) const
```

AST · строки 324–446

```
326 Операция — using ChildT = typename NodeT::ChildNodeType;
327 Объявляет — static constexpr Int32 CHILDDIM = Int32(ChildT::DIM);
328 Объявляет — static constexpr Int32 LEAFDIM = Int32(LeafT::DIM);
330 Объявляет — static auto step = [](const Tester& op, const Coord& ijk, const size_t axis1, const size_t axis2, const auto& val, std::vector<Coord>& coords) { Coord offset(0); Int32& a = offset[axis1]; Int32& b = offset[axis2]; for (a = 0; a < CHILDDIM; a+=LEAFDIM) { for (b = 0; b < CHILDDIM; b+=LEAFDIM) { const Coord childijk = ijk + offset; if (op.test(childijk, val)) { coords.emplace_back(childijk); } } } offset.reset(CHILDDIM-1); for (a = 0; a < CHILDDIM; a+=LEAFDIM) { for (b = 0; b < CHILDDIM; b+=LEAFDIM) { const Coord childijk = ijk + offset; if (op.test(childijk, val)) { coords.emplace_back(childijk); } } } };
381 Если (CHILDDIM == LEAFDIM)
389   Объявляет — std::vector<char> flags(NodeT::NUM_VALUES, char(0));
390   Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, NodeT::NUM_VALUES), [&](const tbb::blocked_range<size_t>& range) { const Tester op(mTree, mNeighbors); for (size_t n = range.begin(), N = range.end(); n < N; ++n) { if (node.isValueMaskOn(Index(n))) { // if index is a tile, search its neighbors const Coord ijk = node.offsetToGlobalCoord(Index(n)); flags[n] = op.test(ijk, node.getValue(ijk)); } } })
403   Объявляет — Index idx = 0;
404   Цикл — for (auto iter = flags.begin(); iter != flags.end(); ++iter, ++idx)
405     Если (*iter)
405       Вызывает mVoxelTopology.touchLeaf(node.offsetToGlobalCoord(idx))
408 Иначе
415   Объявляет — tbb::concurrent_vector<Coord> nodes;
416   Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, NodeT::NUM_VALUES), [&](const tbb::blocked_range<size_t>& range) { const Tester op(mTree, mNeighbors); std::vector<Coord> coords; for (size_t n = range.begin(), N = range.end(); n < N; ++n) { if (!node.isValueMaskOn(Index(n))) continue; const Coord ijk = node.offsetToGlobalCoord(Index(n)); const auto& val = node.getValue(ijk); // @todo step only needs to search if a given direction // depending on the face step(op, ijk, 0, 1, val, coords); step(op, ijk, 0, 2, val, coords); step(op, ijk, 1, 2, val, coords); } if (!coords.empty()) { std::copy(coords.begin(), coords.end(), nodes.grow_by(coords.size())); } })
442   Перебор — for (const auto& coord : nodes)
443     Вызывает mVoxelTopology.touchLeaf(coord)
```

<a id="sym-1871950"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::CreateVoxelMask::operator ()::__anon9ccd0b8e0202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 337 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::CreateVoxelMask::operator ()::__anon9ccd0b8e0202(const Tester& op, const Coord& ijk, const size_t axis1, const size_t axis2, const auto& val, std::vector<Coord>& coords)
```

Лямбда AST · строки 337–359

```
331 Захват лямбды — []
338 Объявляет — Coord offset(0);
339 Объявляет — Int32& a = offset[axis1];
340 Объявляет — Int32& b = offset[axis2];
341 Цикл — for (a = 0; a < CHILDDIM; a+=LEAFDIM)
342   Цикл — for (b = 0; b < CHILDDIM; b+=LEAFDIM)
343     Объявляет — const Coord childijk = ijk + offset;
344     Если (op.test(childijk, val))
345       Вызывает coords.emplace_back(childijk)
350 Вызывает offset.reset(CHILDDIM-1)
351 Цикл — for (a = 0; a < CHILDDIM; a+=LEAFDIM)
352   Цикл — for (b = 0; b < CHILDDIM; b+=LEAFDIM)
353     Объявляет — const Coord childijk = ijk + offset;
354     Если (op.test(childijk, val))
355       Вызывает coords.emplace_back(childijk)
```

<a id="sym-1871951"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::CreateVoxelMask::operator ()::__anon9ccd0b8e0302

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 391 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::CreateVoxelMask::operator ()::__anon9ccd0b8e0302(const tbb::blocked_range<size_t>& range)
```

Лямбда AST · строки 391–400

```
391 Захват лямбды — [&]
392 Объявляет — const Tester op(mTree, mNeighbors);
393 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
394   Если (node.isValueMaskOn(Index(n)))
396     Объявляет — const Coord ijk = node.offsetToGlobalCoord(Index(n));
397     Записывает в flags[n] значение op.test(ijk, node.getValue(ijk))
```

<a id="sym-1871952"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::CreateVoxelMask::operator ()::__anon9ccd0b8e0402

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 418 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::CreateVoxelMask::operator ()::__anon9ccd0b8e0402(const tbb::blocked_range<size_t>& range)
```

Лямбда AST · строки 418–438

```
417 Захват лямбды — [&]
419 Объявляет — const Tester op(mTree, mNeighbors);
420 Объявляет — std::vector<Coord> coords;
422 Цикл — for (size_t n = range.begin(), N = range.end(); n < N; ++n)
423   Если (!node.isValueMaskOn(Index(n)))
423     Переходит к следующей итерации — continue;
425   Объявляет — const Coord ijk = node.offsetToGlobalCoord(Index(n));
426   Объявляет — const auto& val = node.getValue(ijk);
429   Вызывает step(op, ijk, 0, 1, val, coords)
430   Вызывает step(op, ijk, 0, 2, val, coords)
431   Вызывает step(op, ijk, 1, 2, val, coords)
434 Если (!coords.empty())
435   Вызывает std::copy(coords.begin(), coords.end(), nodes.grow_by(coords.size()))
```

<a id="sym-1871953"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::CreateVoxelMask::Tester::Tester

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 451 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::CreateVoxelMask::Tester::Tester(const TreeT & tree,const size_t NN)
```

AST · строки 451–452

```
452 Инициализирует — : mAcc(tree), mNeighbors(NN)
452 Пустое тело функции.
```

<a id="sym-1871954"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::CreateVoxelMask::Tester::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 454 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::Voxelizer::CreateVoxelMask::Tester::test(const Coord & ijk,const typename TreeT::ValueType & val) const
```

AST · строки 454–472

```
457 Объявляет — static constexpr Int32 LEAFDIM = Int32(LeafT::DIM);
458 Объявляет — const Coord* NN = util::COORD_OFFSETS;
459 Цикл — for (size_t i = 0; i < mNeighbors; ++i, ++NN)
460   Объявляет — Coord neighbor(*NN);
461   Обновляет neighbor.x() операцией *= с LEAFDIM
462   Обновляет neighbor.y() операцией *= с LEAFDIM
463   Обновляет neighbor.z() операцией *= с LEAFDIM
464   Обновляет neighbor операцией += с ijk
466   Если (mAcc.getValue(neighbor) != val || mAcc.probeConstLeaf(neighbor))
468     Возвращает true
471 Возвращает false
```

<a id="sym-1871955"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::accum

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 492 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::accum(T & sum,T addend)
```

AST · строки 492–492

```
492 Обновляет sum операцией += с addend
```

<a id="sym-1871956"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::accum

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 494 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::filter_internal::accum(bool & sum,bool addend)
```

AST · строки 494–494

```
494 Записывает в sum значение sum || addend
```

<a id="sym-1871957"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::Avg::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 506 · function

```
GridT::ValueType openvdb::OPENVDB_VERSION_NAME::tools::Filter::Avg::operator ()(Coord xyz)
```

Границы Ctags с фрагментами · строки 506–519

```
508 Объявляет — ValueType sum = zeroVal<ValueType>();
509 Объявляет — Int32 &i = xyz[Axis], j = i + width;
510 Цикл — for (i -= width; i <= j; ++i)
510   Вызывает filter_internal::accum(sum, acc.getValue(xyz))
511 Если (std::is_same<ValueType, bool>::value)
512   Возвращает sum && frac > 0.0f
513 Иначе
514   Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN ValueType value = static_cast<ValueType>(sum * frac);
516   Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_END return value;
```

<a id="sym-1871958"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::mean

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 527 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Filter::mean(int width,int iterations,const MaskType * mask)
```

AST · строки 527–576

```
529 Если (iterations <= 0)
529   Завершает вызов без значения
530 Записывает в mMask значение mask
531 Объявляет — const int w = std::max(1, width);
532 Объявляет — const bool serial = mGrainSize == 0;
534 Если (mInterrupter)
534   Вызывает mInterrupter->start("Applying mean filter")
536 Объявляет — std::unique_ptr<filter_internal::Voxelizer<TreeType>> voxelizer;
537 Если (this->getProcessTiles())
540   Объявляет — const bool allNeighbors = iterations > 1;
543   Вызывает voxelizer.reset(new filter_internal::Voxelizer<TreeType> (mGrid->tree(), allNeighbors, mGrainSize))
545   Если (!voxelizer->run(w))
545     Вызывает voxelizer.reset()
548 Объявляет — LeafManagerType leafs(mGrid->tree(), 1, serial);
550 Объявляет — int iter = 1;
551 Объявляет — int dist = w;
552 Цикл — for (int i=0; i<iterations && !this->wasInterrupted(); ++i, dist+=w)
553   Если (i > 0 && voxelizer)
556     Объявляет — const int remain = dist - iter * int(TreeType::LeafNodeType::DIM);
557     Если (remain > 0)
558       Объявляет — const int searches = voxelizer->run(remain);
559       Если (searches == 0)
559         Вызывает voxelizer.reset()
560       Иначе
560         Вызывает leafs.rebuild(serial)
561       Обновляет iter операцией += с searches
565   Записывает в mTask значение std::bind(&Filter::doBoxX, std::placeholders::_1, std::placeholders::_2, w)
566   Вызывает this->cook(leafs)
569   Записывает в mTask значение std::bind(&Filter::doBoxZ, std::placeholders::_1, std::placeholders::_2, w)
570   Вызывает this->cook(leafs)
571   Записывает в mTask значение std::bind(&Filter::doBoxY, std::placeholders::_1, std::placeholders::_2, w)
572   Вызывает this->cook(leafs)
575 Если (mInterrupter)
575   Вызывает mInterrupter->end()
```

<a id="sym-1871959"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::gaussian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 581 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Filter::gaussian(int width,int iterations,const MaskType * mask)
```

AST · строки 581–633

```
583 Если (iterations <= 0)
583   Завершает вызов без значения
584 Записывает в mMask значение mask
585 Объявляет — const int w = std::max(1, width);
586 Объявляет — const bool serial = mGrainSize == 0;
588 Если (mInterrupter)
588   Вызывает mInterrupter->start("Applying Gaussian filter")
590 Объявляет — std::unique_ptr<filter_internal::Voxelizer<TreeType>> voxelizer;
591 Если (this->getProcessTiles())
594   Объявляет — const bool allNeighbors = iterations > 1;
598   Вызывает voxelizer.reset(new filter_internal::Voxelizer<TreeType> (mGrid->tree(), allNeighbors, mGrainSize))
600   Если (!voxelizer->run(w*4))
600     Вызывает voxelizer.reset()
603 Объявляет — LeafManagerType leafs(mGrid->tree(), 1, serial);
605 Объявляет — int iter = 1;
606 Объявляет — int dist = w*4;
607 Цикл — for (int i=0; i<iterations; ++i, dist+=(w*4))
608   Если (i > 0 && voxelizer)
611     Объявляет — const int remain = dist - iter * int(TreeType::LeafNodeType::DIM);
612     Если (remain > 0)
613       Объявляет — const int searches = voxelizer->run(remain);
614       Если (searches == 0)
614         Вызывает voxelizer.reset()
615       Иначе
615         Вызывает leafs.rebuild(serial)
616       Обновляет iter операцией += с searches
620   Цикл — for (int n=0; n<4 && !this->wasInterrupted(); ++n)
621     Записывает в mTask значение std::bind(&Filter::doBoxX, std::placeholders::_1, std::placeholders::_2, w)
622     Вызывает this->cook(leafs)
625     Записывает в mTask значение std::bind(&Filter::doBoxZ, std::placeholders::_1, std::placeholders::_2, w)
626     Вызывает this->cook(leafs)
627     Записывает в mTask значение std::bind(&Filter::doBoxY, std::placeholders::_1, std::placeholders::_2, w)
628     Вызывает this->cook(leafs)
632 Если (mInterrupter)
632   Вызывает mInterrupter->end()
```

<a id="sym-1871960"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::median

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 638 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Filter::median(int width,int iterations,const MaskType * mask)
```

AST · строки 638–679

```
640 Если (iterations <= 0)
640   Завершает вызов без значения
641 Записывает в mMask значение mask
642 Объявляет — const int w = std::max(1, width);
643 Объявляет — const bool serial = mGrainSize == 0;
645 Если (mInterrupter)
645   Вызывает mInterrupter->start("Applying median filter")
647 Объявляет — std::unique_ptr<filter_internal::Voxelizer<TreeType>> voxelizer;
648 Если (this->getProcessTiles())
651   Вызывает voxelizer.reset(new filter_internal::Voxelizer<TreeType> (mGrid->tree(), /*allNeighbors*/true, mGrainSize))
653   Если (!voxelizer->run(w))
653     Вызывает voxelizer.reset()
656 Объявляет — LeafManagerType leafs(mGrid->tree(), 1, serial);
658 Записывает в mTask значение std::bind(&Filter::doMedian, std::placeholders::_1, std::placeholders::_2, w)
660 Объявляет — int iter = 1;
661 Объявляет — int dist = w;
662 Цикл — for (int i=0; i<iterations && !this->wasInterrupted(); ++i, dist+=w)
663   Если (i > 0 && voxelizer)
666     Объявляет — const int remain = dist - iter * int(TreeType::LeafNodeType::DIM);
667     Если (remain > 0)
668       Объявляет — const int searches = voxelizer->run(remain);
669       Если (searches == 0)
669         Вызывает voxelizer.reset()
670       Иначе
670         Вызывает leafs.rebuild(serial)
671       Обновляет iter операцией += с searches
675   Вызывает this->cook(leafs)
678 Если (mInterrupter)
678   Вызывает mInterrupter->end()
```

<a id="sym-1871961"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::offset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 684 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Filter::offset(ValueType value,const MaskType * mask)
```

AST с фрагментами · строки 684–724

```
686 Записывает в mMask значение mask
688 Если (mInterrupter)
688   Вызывает mInterrupter->start("Applying offset")
690 Если (this->getProcessTiles())
693   Операция — using NodeManagerT = tree::NodeManager<TreeType, TreeType::RootNodeType::LEVEL-1>;
694   Объявляет — NodeManagerT manager(mGrid->tree());
696   Если (mask)
697     Вызывает manager.foreachBottomUp([&](auto& node) { this->wasInterrupted(); AlphaMaskT alpha(*mGrid, *mMask, mMinMask, mMaxMask, mInvertMask); typename AlphaMaskT::FloatType a, b; for (auto iter = node.beginValueOn(); iter; ++iter) { if (!alpha(iter.getCoord(), a, b)) continue; OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN iter.modifyValue([&](ValueType& v) { v += a*value; }); OPENVDB_NO_TYPE_CONVERSION_WARNING_END } })
709   Иначе
710     Вызывает manager.foreachBottomUp([&](auto& node) { this->wasInterrupted(); for (auto iter = node.beginValueOn(); iter; ++iter) { iter.modifyValue([&](ValueType& v) { v += value; }); } })
719 Объявляет — LeafManagerType leafs(mGrid->tree(), 0, mGrainSize==0);
720 Записывает в mTask значение std::bind(&Filter::doOffset, std::placeholders::_1, std::placeholders::_2, value)
721 Вызывает this->cook(leafs)
723 Если (mInterrupter)
723   Вызывает mInterrupter->end()
```

<a id="sym-1871962"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::offset::__anon9ccd0b8e0502

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 697 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Filter::offset::__anon9ccd0b8e0502(auto& node)
```

Лямбда AST с фрагментами · строки 697–707

```
697 Захват лямбды — [&]
698 Вызывает this->wasInterrupted()
699 Объявляет — AlphaMaskT alpha(*mGrid, *mMask, mMinMask, mMaxMask, mInvertMask);
700 Объявляет — typename AlphaMaskT::FloatType a, b;
701 Цикл — for (auto iter = node.beginValueOn(); iter; ++iter)
702   Если (!alpha(iter.getCoord(), a, b))
702     Переходит к следующей итерации — continue;
703   Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN iter.modifyValue([&](ValueType& v) { v += a*value; });
705   Операция — OPENVDB_NO_TYPE_CONVERSION_WARNING_END
```

<a id="sym-1871963"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::offset::__anon9ccd0b8e0502::__anon9ccd0b8e0602

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 704 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Filter::offset::__anon9ccd0b8e0502::__anon9ccd0b8e0602(ValueType& v)
```

Лямбда AST · строки 704–704

```
704 Захват лямбды — [&]
704 Обновляет v операцией += с a*value
```

<a id="sym-1871964"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::offset::__anon9ccd0b8e0702

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 710 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Filter::offset::__anon9ccd0b8e0702(auto& node)
```

Лямбда AST · строки 710–715

```
710 Захват лямбды — [&]
711 Вызывает this->wasInterrupted()
712 Цикл — for (auto iter = node.beginValueOn(); iter; ++iter)
713   Вызывает iter.modifyValue([&](ValueType& v) { v += value; })
```

<a id="sym-1871965"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::offset::__anon9ccd0b8e0702::__anon9ccd0b8e0802

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 713 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::Filter::offset::__anon9ccd0b8e0702::__anon9ccd0b8e0802(ValueType& v)
```

Лямбда AST · строки 713–713

```
713 Захват лямбды — [&]
713 Обновляет v операцией += с value
```

<a id="sym-1871966"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::cook

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 734 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Filter::cook(LeafManagerType & leafs)
```

AST · строки 734–742

```
736 Если (mGrainSize>0)
737   Вызывает tbb::parallel_for(leafs.leafRange(mGrainSize), *this)
738 Иначе
739   Вызывает (*this)(leafs.leafRange())
741 Вызывает leafs.swapLeafBuffer(1, mGrainSize==0)
```

<a id="sym-1871967"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::doBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 749 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Filter::doBox(const RangeType & range,Int32 w)
```

AST с фрагментами · строки 749–776

```
751 Вызывает this->wasInterrupted()
752 Объявляет — AvgT avg(mGrid, w);
753 Если (mMask)
754   Объявляет — typename AlphaMaskT::FloatType a, b;
755   Объявляет — AlphaMaskT alpha(*mGrid, *mMask, mMinMask, mMaxMask, mInvertMask);
756   Цикл — for (LeafIterT leafIter=range.begin(); leafIter; ++leafIter)
757     Объявляет — BufferT& buffer = leafIter.buffer(1);
758     Цикл — for (VoxelCIterT iter = leafIter->cbeginValueOn(); iter; ++iter)
759       Объявляет — const Coord xyz = iter.getCoord();
760       Если (alpha(xyz, a, b))
761         Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN const ValueType value(b*(*iter) + a*avg(xyz));
763         Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_END buffer.setValue(iter.pos(), value);
768 Иначе
769   Цикл — for (LeafIterT leafIter=range.begin(); leafIter; ++leafIter)
770     Объявляет — BufferT& buffer = leafIter.buffer(1);
771     Цикл — for (VoxelCIterT iter = leafIter->cbeginValueOn(); iter; ++iter)
772       Вызывает buffer.setValue(iter.pos(), avg(iter.getCoord()))
```

<a id="sym-1871968"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::doMedian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 782 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Filter::doMedian(const RangeType & range,int width)
```

AST с фрагментами · строки 782–810

```
784 Вызывает this->wasInterrupted()
785 Объявляет — typename math::DenseStencil<GridType> stencil(*mGrid, width);
786 Если (mMask)
787   Объявляет — typename AlphaMaskT::FloatType a, b;
788   Объявляет — AlphaMaskT alpha(*mGrid, *mMask, mMinMask, mMaxMask, mInvertMask);
789   Цикл — for (LeafIterT leafIter=range.begin(); leafIter; ++leafIter)
790     Объявляет — BufferT& buffer = leafIter.buffer(1);
791     Цикл — for (VoxelCIterT iter = leafIter->cbeginValueOn(); iter; ++iter)
792       Если (alpha(iter.getCoord(), a, b))
793         Вызывает stencil.moveTo(iter)
794         Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN ValueType value(b*(*iter) + a*stencil.median());
796         Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_END buffer.setValue(iter.pos(), value);
801 Иначе
802   Цикл — for (LeafIterT leafIter=range.begin(); leafIter; ++leafIter)
803     Объявляет — BufferT& buffer = leafIter.buffer(1);
804     Цикл — for (VoxelCIterT iter = leafIter->cbeginValueOn(); iter; ++iter)
805       Вызывает stencil.moveTo(iter)
806       Вызывает buffer.setValue(iter.pos(), stencil.median())
```

<a id="sym-1871969"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::doOffset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 816 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::Filter::doOffset(const RangeType & range,ValueType offset)
```

AST с фрагментами · строки 816–839

```
818 Вызывает this->wasInterrupted()
819 Если (mMask)
820   Объявляет — typename AlphaMaskT::FloatType a, b;
821   Объявляет — AlphaMaskT alpha(*mGrid, *mMask, mMinMask, mMaxMask, mInvertMask);
822   Цикл — for (LeafIterT leafIter=range.begin(); leafIter; ++leafIter)
823     Цикл — for (VoxelIterT iter = leafIter->beginValueOn(); iter; ++iter)
824       Если (alpha(iter.getCoord(), a, b))
825         Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN ValueType value(*iter + a*offset);
827         Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_END iter.setValue(value);
832 Иначе
833   Цикл — for (LeafIterT leafIter=range.begin(); leafIter; ++leafIter)
834     Цикл — for (VoxelIterT iter = leafIter->beginValueOn(); iter; ++iter)
835       Вызывает iter.setValue(*iter + offset)
```

<a id="sym-1871970"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::Filter::wasInterrupted

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/Filter.h, строка 844 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::Filter::wasInterrupted()
```

AST · строки 844–851

```
846 Если (util::wasInterrupted(mInterrupter))
847   Вызывает thread::cancelGroupExecution()
848   Возвращает true
850 Возвращает false
```

<a id="sym-1871971"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::anyActiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 60 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::anyActiveValues(const TreeT & tree,const CoordBBox & bbox)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872027)

<a id="sym-1871972"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::anyActiveVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 76 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::anyActiveVoxels(const TreeT & tree,const CoordBBox & bbox)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872028)

<a id="sym-1871973"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::anyActiveTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 89 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::anyActiveTiles(const TreeT & tree,const CoordBBox & bbox)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872029)

<a id="sym-1871974"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::noActiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 102 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::noActiveValues(const TreeT & tree,const CoordBBox & bbox)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872030)

<a id="sym-1871975"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::countActiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 115 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::countActiveValues(const TreeT & tree,const CoordBBox & bbox)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872031)

<a id="sym-1871976"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::activeTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 128 · prototype

```
std::vector<TileData<typename TreeT::ValueType>> openvdb::OPENVDB_VERSION_NAME::tools::activeTiles(const TreeT & tree,const CoordBBox & bbox)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872032)

<a id="sym-1871977"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::FindActiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 147 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::FindActiveValues(const TreeT & tree)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871999)

Комментарий исходника

```
@brief Constructor from a const tree, which is assumed not to be modified after construction.
```

<a id="sym-1871978"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::~FindActiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 150 · prototype

```
openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::~FindActiveValues()
```

[Разбор связанной реализации](symbols-1872.md#sym-1872000)

Комментарий исходника

```
@brief Default destructor
```

<a id="sym-1871979"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::update

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 153 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::update(const TreeT & tree)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872001)

Комментарий исходника

```
@brief Initiate this class with a new (or modified) tree.
```

<a id="sym-1871980"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 160 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveValues(const CoordBBox & bbox,bool useAccessor=false) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872004)

Комментарий исходника

```
@brief Returns true if the specified bounding box intersects any active values.

@warning Using a ValueAccessor (i.e. useAccessor = true) can improve performance for especially
small bounding boxes, but at the cost of no thread-safety. So if multiple threads are
calling this method concurrently use the default setting, useAccessor = false.
```

<a id="sym-1871981"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 163 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveVoxels(const CoordBBox & bbox) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872005)

Комментарий исходника

```
@brief Returns true if the specified bounding box intersects any active tiles only.
```

<a id="sym-1871982"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 166 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveTiles(const CoordBBox & bbox) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872006)

Комментарий исходника

```
@brief Returns true if the specified bounding box intersects any active tiles only.
```

<a id="sym-1871983"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::noActiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 173 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::noActiveValues(const CoordBBox & bbox,bool useAccessor=false) const
```

AST · строки 173–173

```
173 Возвращает !this->anyActiveValues(bbox, useAccessor)
```

<a id="sym-1871984"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::count

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 176 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::count(const CoordBBox & bbox) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872007)

Комментарий исходника

```
@brief Returns the number of active voxels intersected by the specified bounding box.
```

<a id="sym-1871985"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::activeTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 180 · prototype

```
std::vector<TileDataT> openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::activeTiles(const CoordBBox & bbox) const
```

Комментарий исходника

```
@brief Return a vector with bounding boxes that represents all the intersections
between active tiles in the tree and the specified bounding box.
```

<a id="sym-1871986"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 185 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::clear()
```

[Разбор связанной реализации](symbols-1873.md#sym-1872002)

Комментарий исходника

```
Cleans up internal data structures
```

<a id="sym-1871987"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 188 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::init(const TreeT & tree)
```

[Разбор связанной реализации](symbols-1873.md#sym-1872003)

Комментарий исходника

```
builds internal data structures
```

<a id="sym-1871988"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::getBBoxMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 191 · prototype

```
NodeT::NodeMaskType openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::getBBoxMask(const CoordBBox & bbox,const NodeT * node) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872009)

<a id="sym-1871989"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 194 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveValues(const typename TreeT::LeafNodeType * leaf,const CoordBBox & bbox) const
```

Возвращает результат this->anyActiveVoxels с аргументами leaf, bbox. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает this->anyActiveVoxels(leaf, bbox)
```

<a id="sym-1871990"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 195 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveVoxels(const typename TreeT::LeafNodeType * leaf,const CoordBBox & bbox) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872012)

<a id="sym-1871991"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 196 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveTiles(const typename TreeT::LeafNodeType *,const CoordBBox &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 196–196

```
196 Возвращает false
```

<a id="sym-1871992"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::activeTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 197 · function

```
void openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::activeTiles(const typename TreeT::LeafNodeType *,const CoordBBox &,std::vector<TileDataT> &) const
```

AST · строки 197–197

```
197 Операция — ;
```

<a id="sym-1871993"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::count

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 198 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::count(const typename TreeT::LeafNodeType * leaf,const CoordBBox & bbox) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872014)

<a id="sym-1871994"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 202 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveValues(const NodeT * node,const CoordBBox & bbox) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872010)

Комментарий исходника

```
process internal nodes
```

<a id="sym-1871995"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveVoxels

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 204 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveVoxels(const NodeT * node,const CoordBBox & bbox) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872011)

<a id="sym-1871996"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 206 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::anyActiveTiles(const NodeT * node,const CoordBBox & bbox) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872013)

<a id="sym-1871997"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::activeTiles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 208 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::activeTiles(const NodeT * node,const CoordBBox & bbox,std::vector<TileDataT> & tiles) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872020)

<a id="sym-1871998"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::count

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 210 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::count(const NodeT * node,const CoordBBox & bbox) const
```

[Разбор связанной реализации](symbols-1873.md#sym-1872015)

<a id="sym-1871999"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::FindActiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 226 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::FindActiveValues(const TreeT & tree)
```

AST · строки 226–229

```
226 Инициализирует — : mAcc(tree), mRootTiles(), mRootNodes()
228 Вызывает this->init(tree)
```

<a id="sym-1872000"></a>

## openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::~FindActiveValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tools/FindActiveValues.h, строка 232 · function

```
openvdb::OPENVDB_VERSION_NAME::tools::FindActiveValues::~FindActiveValues()
```

Передаёт управление this->clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает this->clear()
```

