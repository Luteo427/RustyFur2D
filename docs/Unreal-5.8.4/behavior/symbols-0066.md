# Записи 65001–66000

[По модулям](README.md) · [Предыдущий том](symbols-0065.md) · [Следующий том](symbols-0067.md)

<a id="sym-65001"></a>

## gs4::RawMeshRegionMembership::RawMeshRegionMembership

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1351 · function

```
gs4::RawMeshRegionMembership::RawMeshRegionMembership(MemoryResource * memRes)
```

AST · строки 1351–1354

```
1351 Инициализирует — : regionNames{memRes}, indices{memRes}
1353 Пустое тело функции.
```

<a id="sym-65002"></a>

## gs4::RawMeshRegionMembership::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1357 · function

```
void gs4::RawMeshRegionMembership::serialize(Archive & archive)
```

AST · строки 1357–1362

```
1358 Вызывает archive.label("regionNames")
1359 Вызывает archive(regionNames)
1360 Вызывает archive.label("indices")
1361 Вызывает archive(indices)
```

<a id="sym-65003"></a>

## gs4::RawMachineLearnedBehavior::RawMachineLearnedBehavior

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1371 · function

```
gs4::RawMachineLearnedBehavior::RawMachineLearnedBehavior(MemoryResource * memRes)
```

AST · строки 1371–1376

```
1371 Инициализирует — : mlControlNames{memRes}, lodNeuralNetworkMapping{memRes}, neuralNetworkToMeshRegion{memRes}, neuralNetworks{memRes}
1375 Пустое тело функции.
```

<a id="sym-65004"></a>

## gs4::RawMachineLearnedBehavior::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1379 · function

```
void gs4::RawMachineLearnedBehavior::serialize(Archive & archive)
```

AST · строки 1379–1388

```
1380 Вызывает archive.label("mlControlNames")
1381 Вызывает archive(mlControlNames)
1382 Вызывает archive.label("lodNeuralNetworkMapping")
1383 Вызывает archive(lodNeuralNetworkMapping)
1384 Вызывает archive.label("neuralNetworkToMeshRegion")
1385 Вызывает archive(neuralNetworkToMeshRegion)
1386 Вызывает archive.label("neuralNetworks")
1387 Вызывает archive(neuralNetworks)
```

<a id="sym-65005"></a>

## gs4::RawRBFPose::RawRBFPose

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1395 · function

```
gs4::RawRBFPose::RawRBFPose(MemoryResource * memRes)
```

AST · строки 1395–1398

```
1395 Инициализирует — : name{memRes}, scale{1.0f}
1397 Пустое тело функции.
```

<a id="sym-65006"></a>

## gs4::RawRBFPose::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1401 · function

```
void gs4::RawRBFPose::serialize(Archive & archive)
```

AST · строки 1401–1406

```
1402 Вызывает archive.label("name")
1403 Вызывает archive(name)
1404 Вызывает archive.label("scale")
1405 Вызывает archive(scale)
```

<a id="sym-65007"></a>

## gs4::RawRBFPoseExt::RawRBFPoseExt

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1414 · function

```
gs4::RawRBFPoseExt::RawRBFPoseExt(MemoryResource * memRes)
```

AST · строки 1414–1418

```
1414 Инициализирует — : inputControlIndices{memRes}, outputControlIndices{memRes}, outputControlWeights{memRes}
1417 Пустое тело функции.
```

<a id="sym-65008"></a>

## gs4::RawRBFPoseExt::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1421 · function

```
void gs4::RawRBFPoseExt::serialize(Archive & archive)
```

AST · строки 1421–1428

```
1422 Вызывает archive.label("inputControlIndices")
1423 Вызывает archive(inputControlIndices)
1424 Вызывает archive.label("outputControlIndices")
1425 Вызывает archive(outputControlIndices)
1426 Вызывает archive.label("outputControlWeights")
1427 Вызывает archive(outputControlWeights)
```

<a id="sym-65009"></a>

## gs4::RawRBFSolver::RawRBFSolver

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1448 · function

```
gs4::RawRBFSolver::RawRBFSolver(MemoryResource * memRes)
```

AST · строки 1448–1464

```
1448 Инициализирует — : size{}, baseMarker{}, name{memRes}, rawControlIndices{memRes}, poseIndices{memRes}, rawControlValues{memRes}, radius{}, weightThreshold{}, solverType{}, automaticRadius{}, distanceMethod{}, normalizeMethod{}, functionType{}, twistAxis{}, sizeMarker{size, baseMarker}
1463 Пустое тело функции.
```

<a id="sym-65010"></a>

## gs4::RawRBFSolver::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1467 · function

```
void gs4::RawRBFSolver::serialize(Archive & archive)
```

AST · строки 1467–1496

```
1468 Вызывает archive.label("size")
1469 Вызывает archive(size)
1470 Вызывает archive(baseMarker)
1471 Вызывает archive.label("name")
1472 Вызывает archive(name)
1473 Вызывает archive.label("rawControlIndices")
1474 Вызывает archive(rawControlIndices)
1475 Вызывает archive.label("poseIndices")
1476 Вызывает archive(poseIndices)
1477 Вызывает archive.label("rawControlValues")
1478 Вызывает archive(rawControlValues)
1479 Вызывает archive.label("radius")
1480 Вызывает archive(radius)
1481 Вызывает archive.label("weightThreshold")
1482 Вызывает archive(weightThreshold)
1483 Вызывает archive.label("solverType")
1484 Вызывает archive(solverType)
1485 Вызывает archive.label("automaticRadius")
1486 Вызывает archive(automaticRadius)
1487 Вызывает archive.label("distanceMethod")
1488 Вызывает archive(distanceMethod)
1489 Вызывает archive.label("normalizeMethod")
1490 Вызывает archive(normalizeMethod)
1491 Вызывает archive.label("functionType")
1492 Вызывает archive(functionType)
1493 Вызывает archive.label("twistAxis")
1494 Вызывает archive(twistAxis)
1495 Вызывает archive(sizeMarker)
```

<a id="sym-65011"></a>

## gs4::RawRBFBehavior::RawRBFBehavior

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1504 · function

```
gs4::RawRBFBehavior::RawRBFBehavior(MemoryResource * memRes)
```

AST · строки 1504–1508

```
1504 Инициализирует — : lodSolverMapping{memRes}, solvers{memRes}, poses{memRes}
1507 Пустое тело функции.
```

<a id="sym-65012"></a>

## gs4::RawRBFBehavior::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1511 · function

```
void gs4::RawRBFBehavior::serialize(Archive & archive)
```

AST · строки 1511–1518

```
1512 Вызывает archive.label("lodSolverMapping")
1513 Вызывает archive(lodSolverMapping)
1514 Вызывает archive.label("solvers")
1515 Вызывает archive(solvers)
1516 Вызывает archive.label("poses")
1517 Вызывает archive(poses)
```

<a id="sym-65013"></a>

## gs4::RawRBFBehaviorExt::RawRBFBehaviorExt

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1525 · function

```
gs4::RawRBFBehaviorExt::RawRBFBehaviorExt(MemoryResource * memRes)
```

AST · строки 1525–1528

```
1525 Инициализирует — : poseControlNames{memRes}, poses{memRes}
1527 Пустое тело функции.
```

<a id="sym-65014"></a>

## gs4::RawRBFBehaviorExt::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1531 · function

```
void gs4::RawRBFBehaviorExt::serialize(Archive & archive)
```

AST · строки 1531–1536

```
1532 Вызывает archive.label("poseControlNames")
1533 Вызывает archive(poseControlNames)
1534 Вызывает archive.label("poses")
1535 Вызывает archive(poses)
```

<a id="sym-65015"></a>

## gs4::RawJointRepresentation::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1545 · function

```
void gs4::RawJointRepresentation::serialize(Archive & archive)
```

AST · строки 1545–1552

```
1546 Вызывает archive.label("translation")
1547 Вызывает archive(translation)
1548 Вызывает archive.label("rotation")
1549 Вызывает archive(rotation)
1550 Вызывает archive.label("scale")
1551 Вызывает archive(scale)
```

<a id="sym-65016"></a>

## gs4::RawJointBehaviorMetadata::RawJointBehaviorMetadata

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1558 · function

```
gs4::RawJointBehaviorMetadata::RawJointBehaviorMetadata(MemoryResource * memRes)
```

AST · строки 1558–1560

```
1558 Инициализирует — : jointRepresentations{memRes}
1559 Пустое тело функции.
```

<a id="sym-65017"></a>

## gs4::RawJointBehaviorMetadata::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1563 · function

```
void gs4::RawJointBehaviorMetadata::serialize(Archive & archive)
```

AST · строки 1563–1566

```
1564 Вызывает archive.label("jointRepresentations")
1565 Вызывает archive(jointRepresentations)
```

<a id="sym-65018"></a>

## gs4::RawTwist::RawTwist

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1575 · function

```
gs4::RawTwist::RawTwist(MemoryResource * memRes)
```

AST · строки 1575–1580

```
1575 Инициализирует — : twistBlendWeights{memRes}, twistOutputJointIndices{memRes}, twistInputControlIndices{memRes}, twistAxis{}
1579 Пустое тело функции.
```

<a id="sym-65019"></a>

## gs4::RawTwist::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1583 · function

```
void gs4::RawTwist::serialize(Archive & archive)
```

AST · строки 1583–1592

```
1584 Вызывает archive.label("twistBlendWeights")
1585 Вызывает archive(twistBlendWeights)
1586 Вызывает archive.label("twistOutputJointIndices")
1587 Вызывает archive(twistOutputJointIndices)
1588 Вызывает archive.label("twistInputControlIndices")
1589 Вызывает archive(twistInputControlIndices)
1590 Вызывает archive.label("twistAxis")
1591 Вызывает archive(twistAxis)
```

<a id="sym-65020"></a>

## gs4::RawSwing::RawSwing

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1601 · function

```
gs4::RawSwing::RawSwing(MemoryResource * memRes)
```

AST · строки 1601–1606

```
1601 Инициализирует — : swingBlendWeights{memRes}, swingOutputJointIndices{memRes}, swingInputControlIndices{memRes}, twistAxis{}
1605 Пустое тело функции.
```

<a id="sym-65021"></a>

## gs4::RawSwing::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1609 · function

```
void gs4::RawSwing::serialize(Archive & archive)
```

AST · строки 1609–1618

```
1610 Вызывает archive.label("swingBlendWeights")
1611 Вызывает archive(swingBlendWeights)
1612 Вызывает archive.label("swingOutputJointIndices")
1613 Вызывает archive(swingOutputJointIndices)
1614 Вызывает archive.label("swingInputControlIndices")
1615 Вызывает archive(swingInputControlIndices)
1616 Вызывает archive.label("twistAxis")
1617 Вызывает archive(twistAxis)
```

<a id="sym-65022"></a>

## gs4::RawTwistSwingBehavior::RawTwistSwingBehavior

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1625 · function

```
gs4::RawTwistSwingBehavior::RawTwistSwingBehavior(MemoryResource * memRes)
```

AST · строки 1625–1628

```
1625 Инициализирует — : twists{memRes}, swings{memRes}
1627 Пустое тело функции.
```

<a id="sym-65023"></a>

## gs4::RawTwistSwingBehavior::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1631 · function

```
void gs4::RawTwistSwingBehavior::serialize(Archive & archive)
```

AST · строки 1631–1636

```
1632 Вызывает archive.label("twists")
1633 Вызывает archive(twists)
1634 Вызывает archive.label("swings")
1635 Вызывает archive(swings)
```

<a id="sym-65024"></a>

## gs4::RawMLOperation::RawMLOperation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1645 · function

```
gs4::RawMLOperation::RawMLOperation(MemoryResource * memRes)
```

AST · строки 1645–1650

```
1645 Инициализирует — : parameters{memRes}, mlOperationSetDependencyIndices{memRes}, mlOperationDependencyIndices{memRes}, operationType{}
1649 Пустое тело функции.
```

<a id="sym-65025"></a>

## gs4::RawMLOperation::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1653 · function

```
void gs4::RawMLOperation::serialize(Archive & archive)
```

AST · строки 1653–1662

```
1654 Вызывает archive.label("parameters")
1655 Вызывает archive(parameters)
1656 Вызывает archive.label("mlOperationSetDependencyIndices")
1657 Вызывает archive(mlOperationSetDependencyIndices)
1658 Вызывает archive.label("mlOperationDependencyIndices")
1659 Вызывает archive(mlOperationDependencyIndices)
1660 Вызывает archive.label("operationType")
1661 Вызывает archive(operationType)
```

<a id="sym-65026"></a>

## gs4::RawMachineLearnedBehaviorTypeData::RawMachineLearnedBehaviorTypeData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1669 · function

```
gs4::RawMachineLearnedBehaviorTypeData::RawMachineLearnedBehaviorTypeData(MemoryResource * memRes)
```

AST · строки 1669–1672

```
1669 Инициализирует — : lodMLOperationMappings{memRes}, operations{memRes}
1671 Пустое тело функции.
```

<a id="sym-65027"></a>

## gs4::RawMachineLearnedBehaviorTypeData::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1675 · function

```
void gs4::RawMachineLearnedBehaviorTypeData::serialize(Archive & archive)
```

AST · строки 1675–1680

```
1676 Вызывает archive.label("lodMLOperationMappings")
1677 Вызывает archive(lodMLOperationMappings)
1678 Вызывает archive.label("operations")
1679 Вызывает archive(operations)
```

<a id="sym-65028"></a>

## gs4::RawMachineLearnedBehaviorJoints::RawMachineLearnedBehaviorJoints

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1689 · function

```
gs4::RawMachineLearnedBehaviorJoints::RawMachineLearnedBehaviorJoints(MemoryResource * memRes)
```

AST · строки 1689–1694

```
1689 Инициализирует — : parameterKeys{memRes}, parameterValues{memRes}, inputIndices{memRes}, outputIndices{memRes}
1693 Пустое тело функции.
```

<a id="sym-65029"></a>

## gs4::RawMachineLearnedBehaviorJoints::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1697 · function

```
void gs4::RawMachineLearnedBehaviorJoints::serialize(Archive & archive)
```

AST · строки 1697–1706

```
1698 Вызывает archive.label("parameterKeys")
1699 Вызывает archive(parameterKeys)
1700 Вызывает archive.label("parameterValues")
1701 Вызывает archive(parameterValues)
1702 Вызывает archive.label("inputIndices")
1703 Вызывает archive(inputIndices)
1704 Вызывает archive.label("outputIndices")
1705 Вызывает archive(outputIndices)
```

<a id="sym-65030"></a>

## gs4::RawMachineLearnedBehaviorExt::RawMachineLearnedBehaviorExt

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1713 · function

```
gs4::RawMachineLearnedBehaviorExt::RawMachineLearnedBehaviorExt(MemoryResource * memRes)
```

AST · строки 1713–1716

```
1713 Инициализирует — : mlbTypeData{memRes}, mlbJoints{memRes}
1715 Пустое тело функции.
```

<a id="sym-65031"></a>

## gs4::RawMachineLearnedBehaviorExt::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1719 · function

```
void gs4::RawMachineLearnedBehaviorExt::serialize(Archive & archive)
```

AST · строки 1719–1724

```
1720 Вызывает archive.label("mlbTypeData")
1721 Вызывает archive(mlbTypeData)
1722 Вызывает archive.label("mlbJoints")
1723 Вызывает archive(mlbJoints)
```

<a id="sym-65032"></a>

## gs4::DNA::DNA

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1757 · function

```
gs4::DNA::DNA(UnknownLayerPolicy unknownPolicy,UpgradeFormatPolicy upgradePolicy,MemoryResource * memRes_)
```

AST · строки 1757–1785

```
1757 Инициализирует — : memRes{memRes_}, indexTable{memRes_}, descriptor{memRes}, definition{memRes}, behavior{memRes}, geometry{memRes}, machineLearnedBehavior{memRes}, rbfBehavior{memRes}, rbfBehaviorExt{memRes}, jointBehaviorMetadata{memRes}, twistSwingBehavior{memRes}, machineLearnedBehaviorExt{memRes}, descriptorExt{memRes}, layers{unknownPolicy, upgradePolicy, memRes, &descriptor, &definition, &behavior, &geometry, &machineLearnedBehavior, &rbfBehavior, &rbfBehaviorExt, &jointBehaviorMetadata, &twistSwingBehavior, &machineLearnedBehaviorExt, &descriptorExt}
1784 Пустое тело функции.
```

<a id="sym-65033"></a>

## gs4::DNA::DNA

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1787 · function

```
gs4::DNA::DNA(MemoryResource * memRes_)
```

AST · строки 1787–1789

```
1787 Инициализирует — : DNA{UnknownLayerPolicy::Preserve, UpgradeFormatPolicy::Allowed, memRes_}
1788 Пустое тело функции.
```

<a id="sym-65034"></a>

## gs4::DNA::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1792 · function

```
void gs4::DNA::serialize(Archive & archive)
```

AST · строки 1792–1807

```
1793 Вызывает archive.label("signature")
1794 Вызывает archive(signature)
1795 Вызывает archive.label("version")
1796 Вызывает archive(version)
1798 Если (!signature.matches())
1799   Завершает вызов без значения
1802 Объявляет — SerializationContext context{version, nullptr};
1803 Объявляет — auto oldUserData = archive.getUserData();
1804 Вызывает archive.setUserData(&context)
1805 Вызывает Dispatch()(archive, *this, version, true)
1806 Вызывает archive.setUserData(oldUserData)
```

<a id="sym-65035"></a>

## gs4::DNA::serialize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1810 · function

```
void gs4::DNA::serialize(Archive & archive,terse::Version<FileVersion::v21> v21)
```

AST · строки 1810–1836

```
1811 Объявляет — auto context = static_cast<SerializationContext*>(archive.getUserData());
1813 Объявляет — SectionLookupTable sections;
1814 Записывает в context->data значение &sections
1816 Вызывает archive.label("sections")
1817 Вызывает archive(sections)
1819 Вызывает archive.label("descriptor")
1820 Вызывает archive(terse::proxy(sections.descriptor))
1821 Вызывает archive(terse::versioned(static_cast<RawDescriptor&>(descriptor), v21))
1822 Вызывает archive.label("definition")
1823 Вызывает archive(terse::proxy(sections.definition))
1824 Вызывает archive(terse::versioned(static_cast<RawDefinition&>(definition), v21))
1825 Вызывает archive.label("behavior")
1826 Вызывает archive(terse::proxy(sections.behavior))
1827 Вызывает archive(terse::versioned(static_cast<RawBehavior&>(behavior), v21))
1828 Вызывает archive.label("geometry")
1829 Вызывает archive(terse::proxy(sections.geometry))
1830 Вызывает archive(terse::versioned(static_cast<RawGeometry&>(geometry), v21))
1832 Объявляет — Signature<3> eof{{'A', 'N', 'D'}};
1833 Вызывает archive(eof)
1835 Записывает в context->data значение nullptr
```

<a id="sym-65036"></a>

## gs4::DNA::load

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1839 · function

```
IfHigher<AnyVersion,FileVersion::v21> gs4::DNA::load(Archive & archive,AnyVersion)
```

AST · строки 1839–1862

```
1840 Объявляет — auto context = static_cast<SerializationContext*>(archive.getUserData());
1842 Вызывает archive.label("index")
1843 Вызывает archive(indexTable)
1845 Объявляет — std::size_t indexCount = indexTable.entries.size();
1846 Цикл — for (std::size_t i = {}; i < indexCount;)
1847   Объявляет — auto& index = indexTable.entries[i];
1848   Записывает в context->data значение &index
1849   Вызывает archive(terse::transparent(layers))
1851   Если (context->data == nullptr)
1852     Вызывает indexTable.destroy(index.id, index.version)
1853     Операция — --indexCount
1854   Иначе
1855     Операция — ++i
1859 Записывает в context->data значение nullptr
1861 Вызывает postLoadActions()
```

<a id="sym-65037"></a>

## gs4::DNA::save

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1865 · function

```
IfHigher<AnyVersion,FileVersion::v21> gs4::DNA::save(Archive & archive,AnyVersion)
```

AST · строки 1865–1878

```
1866 Объявляет — auto context = static_cast<SerializationContext*>(archive.getUserData());
1869 Вызывает layers.updateIndexTable(indexTable, context->version)
1871 Вызывает archive.label("index")
1872 Вызывает archive(indexTable)
1874 Перебор — for (auto& index : indexTable.entries)
1875   Записывает в context->data значение &index
1876   Вызывает archive(terse::transparent(layers))
```

<a id="sym-65038"></a>

## gs4::DNA::postLoadActions

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1880 · function

```
void gs4::DNA::postLoadActions()
```

AST · строки 1880–1894

```
1881 Если (rbfBehaviorExt.poses.empty() && !rbfBehavior.poses.empty())
1882   Вызывает rbfBehaviorExt.poses.resize(rbfBehavior.poses.size(), RawRBFPoseExt{memRes})
1883   Вызывает rbfBehaviorExt.poseControlNames.resize(rbfBehavior.poses.size())
1884   Объявляет — const auto controlOffset = (definition.rawControlNames.size() + behavior.controls.psdCount + machineLearnedBehavior.mlControlNames.size());
1886   Цикл — for (std::size_t pi = {}; pi < rbfBehaviorExt.poses.size(); ++pi)
1887     Записывает в rbfBehaviorExt.poseControlNames[pi] значение rbfBehavior.poses[pi].name
1888     Вызывает rbfBehaviorExt.poses[pi].outputControlIndices.resize(1ul)
1889     Вызывает rbfBehaviorExt.poses[pi].outputControlWeights.resize(1ul)
1890     Записывает в rbfBehaviorExt.poses[pi].outputControlIndices[0] значение static_cast<std::uint16_t>(controlOffset + pi)
1891     Записывает в rbfBehaviorExt.poses[pi].outputControlWeights[0] значение 1.0f
```

<a id="sym-65039"></a>

## gs4::DNA::unloadDefinition

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1896 · function

```
void gs4::DNA::unloadDefinition()
```

AST · строки 1896–1898

```
1897 Записывает в static_cast<RawDefinition&>(definition) значение RawDefinition{memRes}
```

<a id="sym-65040"></a>

## gs4::DNA::unloadBehavior

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1900 · function

```
void gs4::DNA::unloadBehavior()
```

AST · строки 1900–1902

```
1901 Записывает в static_cast<RawBehavior&>(behavior) значение RawBehavior{memRes}
```

<a id="sym-65041"></a>

## gs4::DNA::unloadGeometry

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1904 · function

```
void gs4::DNA::unloadGeometry()
```

AST · строки 1904–1906

```
1905 Записывает в static_cast<RawGeometry&>(geometry) значение RawGeometry{memRes}
```

<a id="sym-65042"></a>

## gs4::DNA::unloadMachineLearnedBehavior

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1908 · function

```
void gs4::DNA::unloadMachineLearnedBehavior()
```

AST · строки 1908–1911

```
1909 Записывает в static_cast<RawMachineLearnedBehavior&>(machineLearnedBehavior) значение RawMachineLearnedBehavior{memRes}
1910 Записывает в static_cast<RawMachineLearnedBehaviorExt&>(machineLearnedBehaviorExt) значение RawMachineLearnedBehaviorExt{memRes}
```

<a id="sym-65043"></a>

## gs4::DNA::unloadRBFBehavior

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1913 · function

```
void gs4::DNA::unloadRBFBehavior()
```

AST · строки 1913–1916

```
1914 Записывает в static_cast<RawRBFBehavior&>(rbfBehavior) значение RawRBFBehavior{memRes}
1915 Записывает в static_cast<RawRBFBehaviorExt&>(rbfBehaviorExt) значение RawRBFBehaviorExt{memRes}
```

<a id="sym-65044"></a>

## gs4::DNA::unloadJointBehaviorMetadata

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1918 · function

```
void gs4::DNA::unloadJointBehaviorMetadata()
```

AST · строки 1918–1920

```
1919 Записывает в static_cast<RawJointBehaviorMetadata&>(jointBehaviorMetadata) значение RawJointBehaviorMetadata{memRes}
```

<a id="sym-65045"></a>

## gs4::DNA::unloadTwistSwingBehavior

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DNA.h, строка 1922 · function

```
void gs4::DNA::unloadTwistSwingBehavior()
```

AST · строки 1922–1924

```
1923 Записывает в static_cast<RawTwistSwingBehavior&>(twistSwingBehavior) значение RawTwistSwingBehavior{memRes}
```

<a id="sym-65046"></a>

## gs4::DenormalizedData::DenormalizedData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DenormalizedData.h, строка 35 · function

```
gs4::DenormalizedData::DenormalizedData(MemoryResource * memRes)
```

AST · строки 35–45

```
35 Инициализирует — : jointVariableAttributeIndices{memRes}, meshBlendShapeMappingIndices{memRes}, rbfPoseJointOutputIndices{memRes}, rbfPoseJointOutputValues{memRes}, rbfBlendShapeChannelOutputIndices{memRes}, rbfAnimatedMapOutputIndices{memRes}, mlOperationParameters{memRes}, mlDependencyOperationSetIndices{memRes}, mlDependencyOperationIndices{memRes}
44 Пустое тело функции.
```

<a id="sym-65047"></a>

## gs4::DenormalizedData::populate

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DenormalizedData.h, строка 48 · function

```
void gs4::DenormalizedData::populate(const Reader * source)
```

AST · строки 48–58

```
49 Вызывает populateJointVariableAttributeIndices(source)
50 Вызывает populateMeshBlendShapeMappingIndices(source)
51 Вызывает populateRBFPoseJointOutputIndices(source)
52 Вызывает populateRBFPoseJointOutputValues(source)
53 Вызывает populateRBFBlendShapeOutputIndices(source)
54 Вызывает populateRBFAnimatedMapOutputIndices(source)
55 Вызывает populateMLOperationParameters(source)
56 Вызывает populateMLDependencyOperationSetIndices(source)
57 Вызывает populateMLDependencyOperationIndices(source)
```

<a id="sym-65048"></a>

## gs4::DenormalizedData::populateJointVariableAttributeIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DenormalizedData.h, строка 60 · function

```
void gs4::DenormalizedData::populateJointVariableAttributeIndices(const Reader * source)
```

AST · строки 60–171

```
62 Объявляет — const auto lodCount = source->getLODCount();
63 Вызывает jointVariableAttributeIndices.setLODCount(lodCount)
64 Объявляет — auto memRes = rbfPoseJointOutputIndices.get_allocator().getMemoryResource();
65 Объявляет — UnorderedSet<std::uint16_t> twswAttributeIndicesSet{memRes};
67 Цикл — for (std::uint16_t i = {}; i < source->getTwistCount(); ++i)
68   Объявляет — auto jointIndices = source->getTwistOutputJointIndices(i);
69   Перебор — for (const auto jointIndex : jointIndices)
70     Вызывает twswAttributeIndicesSet.emplace(static_cast<std::uint16_t>(jointIndex * 9u + 3u))
71     Вызывает twswAttributeIndicesSet.emplace(static_cast<std::uint16_t>(jointIndex * 9u + 4u))
72     Вызывает twswAttributeIndicesSet.emplace(static_cast<std::uint16_t>(jointIndex * 9u + 5u))
75 Цикл — for (std::uint16_t i = {}; i < source->getSwingCount(); ++i)
76   Объявляет — auto jointIndices = source->getSwingOutputJointIndices(i);
77   Перебор — for (const auto jointIndex : jointIndices)
78     Вызывает twswAttributeIndicesSet.emplace(static_cast<std::uint16_t>(jointIndex * 9u + 3u))
79     Вызывает twswAttributeIndicesSet.emplace(static_cast<std::uint16_t>(jointIndex * 9u + 4u))
80     Вызывает twswAttributeIndicesSet.emplace(static_cast<std::uint16_t>(jointIndex * 9u + 5u))
84 Объявляет — Vector<UnorderedSet<std::uint16_t>> mlAttributeIndicesSet{memRes};
85 Вызывает mlAttributeIndicesSet.resize(lodCount)
87 Объявляет — auto isJointInLOD = [source](std::uint16_t jointIndex, std::uint16_t lod) { const auto jointsInLOD = source->getJointIndicesForLOD(lod); return std::find(jointsInLOD.begin(), jointsInLOD.end(), jointIndex) != jointsInLOD.end(); };
92 Объявляет — auto getNumMLAttributesPerJoint = [source]() { const auto paramKeys = source->getMLJointsParameterKeys(); const auto paramValues = source->getMLJointsParameterValues(); std::uint32_t numMLAttributesPerJoint = 0u; for (std::size_t i = {}; i < paramKeys.size(); ++i) { if (paramKeys[i] == static_cast<std::uint16_t>(MachineLearnedBehaviorParameterKey::JointTranslationType)) { const auto translationType = static_cast<TranslationRepresentation>(paramValues[i]); if (translationType == TranslationRepresentation::Vector) { numMLAttributesPerJoint += 3u; } } if (paramKeys[i] == static_cast<std::uint16_t>(MachineLearnedBehaviorParameterKey::JointRotationType)) { const auto rotationType = static_cast<RotationRepresentation>(paramValues[i]); if (rotationType == RotationRepresentation::EulerAngles) { numMLAttributesPerJoint += 3u; } else if (rotationType == RotationRepresentation::Quaternion) { numMLAttributesPerJoint += 4u; } } if (paramKeys[i] == static_cast<std::uint16_t>(MachineLearnedBehaviorParameterKey::JointScaleType)) { const auto scaleType = static_cast<ScaleRepresentation>(paramValues[i]); if (scaleType == ScaleRepresentation::Vector) { numMLAttributesPerJoint += 3u; } } } return static_cast<std::uint16_t>(numMLAttributesPerJoint); };
121 Объявляет — const auto numAttributesPerJoint = 9u;
122 Объявляет — const auto numMLAttributesPerJoint = getNumMLAttributesPerJoint();
123 Объявляет — const auto delta = static_cast<std::int32_t>(numAttributesPerJoint) - static_cast<std::int32_t>(numMLAttributesPerJoint);
124 Объявляет — const auto mlJointsOutputIndices = source->getMLJointsOutputIndices();
125 Цикл — for (std::uint16_t i = 0; i < mlJointsOutputIndices.size(); ++i)
126   Объявляет — const auto outputAttrIndex = mlJointsOutputIndices[i];
128   Объявляет — const auto jointIndex = static_cast<std::uint16_t>(outputAttrIndex / numMLAttributesPerJoint);
129   Объявляет — const auto newAttrBase = static_cast<std::uint16_t>(jointIndex * numAttributesPerJoint);
130   Объявляет — const auto relAttrIndex = static_cast<std::uint16_t>(outputAttrIndex % numMLAttributesPerJoint);
132   Если (relAttrIndex == 6u)
133     Переходит к следующей итерации — continue;
135   Объявляет — const auto newRelAttrIndex = (relAttrIndex < 6u ? relAttrIndex : static_cast<std::uint16_t>(delta + relAttrIndex));
136   Объявляет — std::uint16_t remappedOutputIndex = static_cast<std::uint16_t>(newAttrBase + newRelAttrIndex);
138   Цикл — for (std::uint16_t lod = {}; lod < lodCount; ++lod)
139     Если (isJointInLOD(jointIndex, lod))
140       Вызывает mlAttributeIndicesSet[lod].emplace(remappedOutputIndex)
145 Объявляет — Vector<UnorderedSet<std::uint16_t>> distinctIndicesPerLOD{lodCount, twswAttributeIndicesSet, memRes};
148 Цикл — for (std::uint16_t lod = {}; lod < lodCount; ++lod)
149   Вызывает distinctIndicesPerLOD[lod].insert(mlAttributeIndicesSet[lod].begin(), mlAttributeIndicesSet[lod].end())
153 Цикл — for (std::uint16_t i = {}; i < source->getJointGroupCount(); ++i)
154   Объявляет — const auto outputIndices = source->getJointGroupOutputIndices(i);
155   Объявляет — const auto lodSizes = source->getJointGroupLODs(i);
156   Вызывает assert(lodSizes.size() == lodCount)
157   Цикл — for (std::uint16_t lod = {}; lod < lodCount; ++lod)
160     Цикл — for (std::uint16_t oi = {}; oi < lodSizes[lod]; ++oi)
161       Вызывает distinctIndicesPerLOD[lod].emplace(outputIndices[oi])
166 Цикл — for (std::uint16_t lod = {}; lod < lodCount; ++lod)
167   Вызывает jointVariableAttributeIndices.addIndices(lod, distinctIndicesPerLOD[lod].begin(), distinctIndicesPerLOD[lod].end())
168   Вызывает jointVariableAttributeIndices.associateLODWithIndices(lod, lod)
170 Вызывает jointVariableAttributeIndices.sortIndices()
```

<a id="sym-65049"></a>

## gs4::DenormalizedData::populateJointVariableAttributeIndices::__anone346ce360102

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DenormalizedData.h, строка 87 · function

```
gs4::DenormalizedData::populateJointVariableAttributeIndices::__anone346ce360102(std::uint16_t jointIndex, std::uint16_t lod)
```

Лямбда AST · строки 87–90

```
87 Захват лямбды — [source]
88 Объявляет — const auto jointsInLOD = source->getJointIndicesForLOD(lod);
89 Возвращает std::find(jointsInLOD.begin(), jointsInLOD.end(), jointIndex) != jointsInLOD.end()
```

<a id="sym-65050"></a>

## gs4::DenormalizedData::populateJointVariableAttributeIndices::__anone346ce360202

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DenormalizedData.h, строка 92 · function

```
gs4::DenormalizedData::populateJointVariableAttributeIndices::__anone346ce360202()
```

Лямбда AST · строки 92–119

```
92 Захват лямбды — [source]
93 Объявляет — const auto paramKeys = source->getMLJointsParameterKeys();
94 Объявляет — const auto paramValues = source->getMLJointsParameterValues();
95 Объявляет — std::uint32_t numMLAttributesPerJoint = 0u;
96 Цикл — for (std::size_t i = {}; i < paramKeys.size(); ++i)
97   Если (paramKeys[i] == static_cast<std::uint16_t>(MachineLearnedBehaviorParameterKey::JointTranslationType))
98     Объявляет — const auto translationType = static_cast<TranslationRepresentation>(paramValues[i]);
99     Если (translationType == TranslationRepresentation::Vector)
100       Обновляет numMLAttributesPerJoint операцией += с 3u
103   Если (paramKeys[i] == static_cast<std::uint16_t>(MachineLearnedBehaviorParameterKey::JointRotationType))
104     Объявляет — const auto rotationType = static_cast<RotationRepresentation>(paramValues[i]);
105     Если (rotationType == RotationRepresentation::EulerAngles)
106       Обновляет numMLAttributesPerJoint операцией += с 3u
107     Иначе
107       Если (rotationType == RotationRepresentation::Quaternion)
108         Обновляет numMLAttributesPerJoint операцией += с 4u
111   Если (paramKeys[i] == static_cast<std::uint16_t>(MachineLearnedBehaviorParameterKey::JointScaleType))
112     Объявляет — const auto scaleType = static_cast<ScaleRepresentation>(paramValues[i]);
113     Если (scaleType == ScaleRepresentation::Vector)
114       Обновляет numMLAttributesPerJoint операцией += с 3u
118 Возвращает static_cast<std::uint16_t>(numMLAttributesPerJoint)
```

<a id="sym-65051"></a>

## gs4::DenormalizedData::populateMeshBlendShapeMappingIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DenormalizedData.h, строка 173 · function

```
void gs4::DenormalizedData::populateMeshBlendShapeMappingIndices(const Reader * source)
```

AST · строки 173–200

```
175 Объявляет — const auto lodCount = source->getLODCount();
176 Вызывает meshBlendShapeMappingIndices.setLODCount(lodCount)
179 Цикл — for (std::uint16_t lod = {}; lod < lodCount; ++lod)
180   Объявляет — const auto meshIndices = source->getMeshIndicesForLOD(lod);
181   Объявляет — const auto blendShapeIndices = source->getBlendShapeChannelIndicesForLOD(lod);
183   Объявляет — auto isMappingNeeded = [&meshIndices, &blendShapeIndices](const MeshBlendShapeChannelMapping& mapping) { const bool meshNeeded = extd::contains(meshIndices, mapping.meshIndex); const bool blendShapeNeeded = extd::contains(blendShapeIndices, mapping.blendShapeChannelIndex); return (meshNeeded && blendShapeNeeded); };
189   Цикл — for (std::uint16_t i = {}; i < source->getMeshBlendShapeChannelMappingCount(); ++i)
190     Объявляет — const auto mapping = source->getMeshBlendShapeChannelMapping(i);
191     Если (isMappingNeeded(mapping))
194       Вызывает meshBlendShapeMappingIndices.addIndices(lod, &i, static_cast<std::uint16_t>(1))
198   Вызывает meshBlendShapeMappingIndices.associateLODWithIndices(lod, lod)
```

<a id="sym-65052"></a>

## gs4::DenormalizedData::populateMeshBlendShapeMappingIndices::__anone346ce360302

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DenormalizedData.h, строка 183 · function

```
gs4::DenormalizedData::populateMeshBlendShapeMappingIndices::__anone346ce360302(const MeshBlendShapeChannelMapping& mapping)
```

Лямбда AST · строки 183–187

```
183 Захват лямбды — [&meshIndices, &blendShapeIndices]
184 Объявляет — const bool meshNeeded = extd::contains(meshIndices, mapping.meshIndex);
185 Объявляет — const bool blendShapeNeeded = extd::contains(blendShapeIndices, mapping.blendShapeChannelIndex);
186 Возвращает (meshNeeded && blendShapeNeeded)
```

<a id="sym-65053"></a>

## gs4::DenormalizedData::populateRBFPoseJointOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DenormalizedData.h, строка 202 · function

```
void gs4::DenormalizedData::populateRBFPoseJointOutputIndices(const Reader * source)
```

AST · строки 202–226

```
203 Объявляет — const std::uint16_t poseCount = source->getRBFPoseCount();
204 Вызывает rbfPoseJointOutputIndices.resize(poseCount)
205 Цикл — for (std::uint16_t pi = {}; pi < poseCount; ++pi)
206   Объявляет — const auto poseControlIndices = source->getRBFPoseOutputControlIndices(pi);
207   Цикл — for (std::uint16_t gi = {}; gi < source->getJointGroupCount(); ++gi)
208     Объявляет — const auto inputIndices = source->getJointGroupInputIndices(gi);
209     Объявляет — const auto outputIndices = source->getJointGroupOutputIndices(gi);
210     Объявляет — const auto values = source->getJointGroupValues(gi);
211     Объявляет — const auto columnCount = inputIndices.size();
212     Объявляет — const auto rowCount = outputIndices.size();
213     Цикл — for (std::size_t columnIndex = {}; columnIndex < columnCount; ++columnIndex)
214       Объявляет — const auto inputIndex = inputIndices[columnIndex];
215       Если (std::find(poseControlIndices.begin(), poseControlIndices.end(), inputIndex) != poseControlIndices.end())
216         Вызывает rbfPoseJointOutputIndices[pi].reserve(rbfPoseJointOutputIndices[pi].size() + rowCount)
217         Цикл — for (std::uint16_t rowIndex = {}; rowIndex < rowCount; ++rowIndex)
218           Если (std::abs(values[rowIndex * columnCount + columnIndex]) > 0.0f)
219             Вызывает rbfPoseJointOutputIndices[pi].push_back(outputIndices[rowIndex])
```

<a id="sym-65054"></a>

## gs4::DenormalizedData::populateRBFPoseJointOutputValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DenormalizedData.h, строка 228 · function

```
void gs4::DenormalizedData::populateRBFPoseJointOutputValues(const Reader * source)
```

AST · строки 228–277

```
229 Объявляет — const std::uint16_t poseCount = source->getRBFPoseCount();
230 Вызывает rbfPoseJointOutputValues.resize(poseCount)
232 Объявляет — auto memRes = rbfPoseJointOutputValues.get_allocator().getMemoryResource();
233 Объявляет — auto jointIndexToJointGroupMap = [&]() { Vector<std::uint16_t> map{source->getJointCount(), {}, memRes}; const auto groupCount = source->getJointGroupCount(); for (std::uint16_t gi = {}; gi < groupCount; ++gi) { const auto jointIndices = source->getJointGroupJointIndices(gi); for (auto ji : jointIndices) { map[ji] = gi; } } return map; }();
245 Объявляет — const auto indexOf = [](ConstArrayView<std::uint16_t> container, std::uint16_t val) { const auto valIt = std::find(container.begin(), container.end(), val); return static_cast<size_t>(std::distance(container.begin(), valIt)); };
250 Цикл — for (std::uint16_t pi = {}; pi < poseCount; ++pi)
251   Объявляет — const auto poseControlIndices = source->getRBFPoseOutputControlIndices(pi);
252   Перебор — for (const auto inputIndex : poseControlIndices)
253     Объявляет — const auto jointOutputIndices = source->getRBFPoseJointOutputIndices(pi);
254     Объявляет — const auto jointOutputIndicesCount = jointOutputIndices.size();
255     Вызывает rbfPoseJointOutputValues[pi].resize(jointOutputIndices.size(), 0.0f)
256     Цикл — for (std::uint16_t oi = {}; oi < jointOutputIndicesCount; ++oi)
257       Объявляет — const auto outputIndex = jointOutputIndices[oi];
258       Объявляет — const auto jointIndex = static_cast<std::uint16_t>(outputIndex / 9);
259       Объявляет — const auto jointGroupIndex = jointIndexToJointGroupMap[jointIndex];
261       Объявляет — const auto jointGroupOutputIndices = source->getJointGroupOutputIndices(jointGroupIndex);
262       Объявляет — const auto rowCount = jointGroupOutputIndices.size();
264       Объявляет — const auto jointGroupInputIndices = source->getJointGroupInputIndices(jointGroupIndex);
265       Объявляет — const auto columnCount = jointGroupInputIndices.size();
267       Объявляет — const auto columnIndex = indexOf(jointGroupInputIndices, inputIndex);
268       Объявляет — const auto rowIndex = indexOf(jointGroupOutputIndices, outputIndex);
270       Если ((columnIndex < columnCount) && (rowIndex < rowCount))
271         Объявляет — const auto values = source->getJointGroupValues(jointGroupIndex);
272         Записывает в rbfPoseJointOutputValues[pi][oi] значение values[rowIndex * columnCount + columnIndex]
```

<a id="sym-65055"></a>

## gs4::DenormalizedData::populateRBFPoseJointOutputValues::__anone346ce360402

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DenormalizedData.h, строка 233 · function

```
gs4::DenormalizedData::populateRBFPoseJointOutputValues::__anone346ce360402()
```

Лямбда AST · строки 233–243

```
233 Захват лямбды — [&]
234 Объявляет — Vector<std::uint16_t> map{source->getJointCount(), {}, memRes};
235 Объявляет — const auto groupCount = source->getJointGroupCount();
236 Цикл — for (std::uint16_t gi = {}; gi < groupCount; ++gi)
237   Объявляет — const auto jointIndices = source->getJointGroupJointIndices(gi);
238   Перебор — for (auto ji : jointIndices)
239     Записывает в map[ji] значение gi
242 Возвращает map
```

<a id="sym-65056"></a>

## gs4::DenormalizedData::populateRBFPoseJointOutputValues::__anone346ce360502

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DenormalizedData.h, строка 245 · function

```
gs4::DenormalizedData::populateRBFPoseJointOutputValues::__anone346ce360502(ConstArrayView<std::uint16_t> container, std::uint16_t val)
```

Лямбда AST · строки 245–248

```
245 Захват лямбды — []
246 Объявляет — const auto valIt = std::find(container.begin(), container.end(), val);
247 Возвращает static_cast<size_t>(std::distance(container.begin(), valIt))
```

<a id="sym-65057"></a>

## gs4::DenormalizedData::populateRBFBlendShapeOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DenormalizedData.h, строка 279 · function

```
void gs4::DenormalizedData::populateRBFBlendShapeOutputIndices(const Reader * source)
```

AST · строки 279–297

```
280 Объявляет — const std::uint16_t solverCount = source->getRBFSolverCount();
281 Вызывает rbfBlendShapeChannelOutputIndices.resize(solverCount)
282 Объявляет — const auto bscInputIndices = source->getBlendShapeChannelInputIndices();
283 Объявляет — const auto bscOutputIndices = source->getBlendShapeChannelOutputIndices();
284 Объявляет — const auto bscCount = bscInputIndices.size();
285 Объявляет — const auto poseCount = source->getRBFPoseCount();
286 Вызывает rbfBlendShapeChannelOutputIndices.resize(poseCount)
287 Цикл — for (std::uint16_t pi = {}; pi < poseCount; ++pi)
288   Объявляет — const auto poseControlIndices = source->getRBFPoseOutputControlIndices(pi);
289   Перебор — for (const auto inputIndex : poseControlIndices)
290     Цикл — for (std::uint16_t bi = {}; bi < bscCount; ++bi)
291       Если (bscInputIndices[bi] == inputIndex)
292         Вызывает rbfBlendShapeChannelOutputIndices[pi].push_back(bscOutputIndices[bi])
```

<a id="sym-65058"></a>

## gs4::DenormalizedData::populateRBFAnimatedMapOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DenormalizedData.h, строка 299 · function

```
void gs4::DenormalizedData::populateRBFAnimatedMapOutputIndices(const Reader * source)
```

AST · строки 299–316

```
300 Объявляет — const std::uint16_t solverCount = source->getRBFSolverCount();
301 Вызывает rbfAnimatedMapOutputIndices.resize(solverCount)
302 Объявляет — const auto amInputIndices = source->getAnimatedMapInputIndices();
303 Объявляет — const auto amOutputIndices = source->getAnimatedMapOutputIndices();
304 Объявляет — const auto amCount = source->getAnimatedMapCount();
305 Объявляет — const auto poseCount = source->getRBFPoseCount();
306 Цикл — for (std::uint16_t pi = {}; pi < poseCount; ++pi)
307   Объявляет — const auto poseControlIndices = source->getRBFPoseOutputControlIndices(pi);
308   Перебор — for (const auto inputIndex : poseControlIndices)
309     Цикл — for (std::uint16_t ai = {}; ai < amCount; ++ai)
310       Если (amInputIndices[ai] == inputIndex)
311         Вызывает rbfAnimatedMapOutputIndices[pi].push_back(amOutputIndices[ai])
```

<a id="sym-65059"></a>

## gs4::DenormalizedData::populateMLOperationParameters

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DenormalizedData.h, строка 318 · function

```
void gs4::DenormalizedData::populateMLOperationParameters(const Reader * source)
```

AST · строки 318–331

```
319 Объявляет — const auto neuralNetCount = source->getNeuralNetworkCount();
320 Вызывает mlOperationParameters.resize(3)
321 Вызывает mlOperationParameters[0].resize(neuralNetCount)
322 Вызывает mlOperationParameters[1].resize(neuralNetCount)
323 Вызывает mlOperationParameters[2].resize(neuralNetCount)
324 Цикл — for (std::uint16_t i = {}; i < neuralNetCount; ++i)
325   Объявляет — const auto inputIndices = source->getNeuralNetworkInputIndices(i);
326   Объявляет — const auto outputIndices = source->getNeuralNetworkOutputIndices(i);
327   Вызывает mlOperationParameters[0][i].assign(inputIndices.begin(), inputIndices.end())
328   Вызывает mlOperationParameters[1][i].push_back(i)
329   Вызывает mlOperationParameters[2][i].assign(outputIndices.begin(), outputIndices.end())
```

<a id="sym-65060"></a>

## gs4::DenormalizedData::populateMLDependencyOperationSetIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DenormalizedData.h, строка 333 · function

```
void gs4::DenormalizedData::populateMLDependencyOperationSetIndices(const Reader * source)
```

AST · строки 333–343

```
334 Объявляет — const auto neuralNetCount = source->getNeuralNetworkCount();
335 Вызывает mlDependencyOperationSetIndices.resize(3)
337 Вызывает mlDependencyOperationSetIndices[1].resize(neuralNetCount)
338 Вызывает mlDependencyOperationSetIndices[2].resize(neuralNetCount)
339 Цикл — for (std::uint16_t i = {}; i < neuralNetCount; ++i)
340   Вызывает mlDependencyOperationSetIndices[1][i].push_back(0)
341   Вызывает mlDependencyOperationSetIndices[2][i].push_back(1)
```

<a id="sym-65061"></a>

## gs4::DenormalizedData::populateMLDependencyOperationIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/DenormalizedData.h, строка 345 · function

```
void gs4::DenormalizedData::populateMLDependencyOperationIndices(const Reader * source)
```

AST · строки 345–355

```
346 Объявляет — const auto neuralNetCount = source->getNeuralNetworkCount();
347 Вызывает mlDependencyOperationIndices.resize(3)
349 Вызывает mlDependencyOperationIndices[1].resize(neuralNetCount)
350 Вызывает mlDependencyOperationIndices[2].resize(neuralNetCount)
351 Цикл — for (std::uint16_t i = {}; i < neuralNetCount; ++i)
352   Вызывает mlDependencyOperationIndices[1][i].push_back(i)
353   Вызывает mlDependencyOperationIndices[2][i].push_back(i)
```

<a id="sym-65062"></a>

## extd::clamp

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/Extd.h, строка 31 · function

```
T extd::clamp(T value,T low,T high)
```

AST · строки 31–33

```
32 Возвращает std::min(std::max(value, low), high)
```

<a id="sym-65063"></a>

## extd::roundUp

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/Extd.h, строка 36 · function

```
T extd::roundUp(T number,T multiple)
```

AST · строки 36–38

```
37 Возвращает static_cast<T>(((number + multiple - 1) / multiple) * multiple)
```

<a id="sym-65064"></a>

## extd::interpolate

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/Extd.h, строка 41 · function

```
T extd::interpolate(T a,T b,T weight)
```

AST · строки 41–43

```
42 Возвращает a * (static_cast<T>(1) - weight) + b * weight
```

<a id="sym-65065"></a>

## extd::contains

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/Extd.h, строка 46 · function

```
bool extd::contains(TInputIterator first,TInputIterator last,const T & value)
```

AST · строки 46–48

```
47 Возвращает std::find(first, last, value) != last
```

<a id="sym-65066"></a>

## extd::contains

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/Extd.h, строка 51 · function

```
bool extd::contains(const TContainer & container,const T & value)
```

AST · строки 51–53

```
52 Возвращает contains(std::begin(container), std::end(container), value)
```

<a id="sym-65067"></a>

## extd::contains

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/Extd.h, строка 56 · function

```
bool extd::contains(const std::set<T> & container,const T & value)
```

AST · строки 56–58

```
57 Возвращает container.find(value) != container.end()
```

<a id="sym-65068"></a>

## extd::filter

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/Extd.h, строка 61 · function

```
void extd::filter(std::vector<T,Args...> & source,Predicate pred)
```

AST · строки 61–69

```
62 Вызывает source.erase(std::remove_if(std::begin(source), std::end(source), [&source, &pred](const T& value) { const auto index = static_cast<std::size_t>(&value - &(source.front())); return !pred(value, index); }), source.end())
```

<a id="sym-65069"></a>

## extd::filter::__anonb7667ab30102

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/Extd.h, строка 64 · function

```
extd::filter::__anonb7667ab30102(const T& value)
```

Лямбда AST · строки 64–67

```
64 Захват лямбды — [&source, &pred]
65 Объявляет — const auto index = static_cast<std::size_t>(&value - &(source.front()));
66 Возвращает !pred(value, index)
```

<a id="sym-65070"></a>

## extd::filter

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/Extd.h, строка 72 · function

```
void extd::filter(TContainer & source,Predicate pred)
```

AST · строки 72–80

```
73 Операция — using value_type = typename TContainer::value_type;
74 Объявляет — auto newEnd = std::remove_if(std::begin(source), std::end(source), [&source, &pred](const value_type& value) { const auto index = static_cast<std::size_t>(&value - source.data()); return !pred(value, index); });
78 Объявляет — const auto newSize = static_cast<std::size_t>(std::distance(source.begin(), newEnd));
79 Вызывает source.resize(newSize)
```

<a id="sym-65071"></a>

## extd::filter::__anonb7667ab30202

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/Extd.h, строка 74 · function

```
extd::filter::__anonb7667ab30202(const value_type& value)
```

Лямбда AST · строки 74–77

```
74 Захват лямбды — [&source, &pred]
75 Объявляет — const auto index = static_cast<std::size_t>(&value - source.data());
76 Возвращает !pred(value, index)
```

<a id="sym-65072"></a>

## extd::impl::LUTFilter::LUTFilter

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/Extd.h, строка 92 · function

```
extd::impl::LUTFilter::LUTFilter(const TLUT & lut_)
```

AST · строки 92–94

```
92 Инициализирует — : lut{lut_}
93 Пустое тело функции.
```

<a id="sym-65073"></a>

## extd::impl::LUTFilter::operator ()

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/Extd.h, строка 97 · function

```
std::enable_if<ChosenStrategy==LUTStrategy::ByValue,bool>::type extd::impl::LUTFilter::operator ()(const T & value,std::size_t)
```

Возвращает результат contains с аргументами lut, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает contains(lut, value)
```

<a id="sym-65074"></a>

## extd::impl::LUTFilter::operator ()

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/Extd.h, строка 103 · function

```
std::enable_if<ChosenStrategy==LUTStrategy::ByPosition,bool>::type extd::impl::LUTFilter::operator ()(const T &,std::size_t index)
```

Возвращает результат contains с аргументами lut, index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает contains(lut, index)
```

<a id="sym-65075"></a>

## extd::byValue

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/Extd.h, строка 115 · function

```
impl::LUTFilter<TLookUpTable,impl::LUTStrategy::ByValue> extd::byValue(const TLookUpTable & lookUpTable)
```

AST · строки 115–117

```
116 Возвращает impl::LUTFilter<TLookUpTable, impl::LUTStrategy::ByValue>{lookUpTable}
```

<a id="sym-65076"></a>

## extd::byPosition

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/Extd.h, строка 120 · function

```
impl::LUTFilter<TLookUpTable,impl::LUTStrategy::ByPosition> extd::byPosition(const TLookUpTable & lookUpTable)
```

AST · строки 120–122

```
121 Возвращает impl::LUTFilter<TLookUpTable, impl::LUTStrategy::ByPosition>{lookUpTable}
```

<a id="sym-65077"></a>

## extd::minOf

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/Extd.h, строка 125 · function

```
TContainer::value_type extd::minOf(const TContainer & container,TComparator && comparator)
```

AST · строки 125–129

```
126 Операция — using ValueType = typename TContainer::value_type;
127 Объявляет — const auto it = std::min_element(container.begin(), container.end(), comparator);
128 Возвращает (it == container.end() ? ValueType{} : *it)
```

<a id="sym-65078"></a>

## extd::minOf

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/Extd.h, строка 132 · function

```
TContainer::value_type extd::minOf(const TContainer & container)
```

AST · строки 132–136

```
133 Операция — using ValueType = typename TContainer::value_type;
134 Объявляет — const auto compare = [](const ValueType& lhs, const ValueType& rhs) { return lhs < rhs; };
135 Возвращает minOf(container, compare)
```

<a id="sym-65079"></a>

## extd::minOf::__anonb7667ab30302

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/Extd.h, строка 134 · function

```
extd::minOf::__anonb7667ab30302(const ValueType& lhs, const ValueType& rhs)
```

Лямбда AST · строки 134–134

```
134 Захват лямбды — []
134 Возвращает lhs < rhs
```

<a id="sym-65080"></a>

## extd::maxOf

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/Extd.h, строка 139 · function

```
TContainer::value_type extd::maxOf(const TContainer & container,TComparator && comparator)
```

AST · строки 139–143

```
140 Операция — using ValueType = typename TContainer::value_type;
141 Объявляет — const auto it = std::max_element(container.begin(), container.end(), comparator);
142 Возвращает (it == container.end() ? ValueType{} : *it)
```

<a id="sym-65081"></a>

## extd::maxOf

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/Extd.h, строка 146 · function

```
TContainer::value_type extd::maxOf(const TContainer & container)
```

AST · строки 146–150

```
147 Операция — using ValueType = typename TContainer::value_type;
148 Объявляет — const auto compare = [](const ValueType& lhs, const ValueType& rhs) { return lhs < rhs; };
149 Возвращает maxOf(container, compare)
```

<a id="sym-65082"></a>

## extd::maxOf::__anonb7667ab30402

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/Extd.h, строка 148 · function

```
extd::maxOf::__anonb7667ab30402(const ValueType& lhs, const ValueType& rhs)
```

Лямбда AST · строки 148–148

```
148 Захват лямбды — []
148 Возвращает lhs < rhs
```

<a id="sym-65083"></a>

## extd::copy

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/Extd.h, строка 153 · function

```
void extd::copy(const TSource & source,TDestination & destination)
```

AST · строки 153–155

```
154 Вызывает std::copy(std::begin(source), std::end(source), std::back_inserter(destination))
```

<a id="sym-65084"></a>

## extd::copy

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/Extd.h, строка 158 · function

```
void extd::copy(av::ArrayView<T> source,av::ArrayView<U> destination)
```

AST · строки 158–170

```
159 Ветка препроцессора — #if defined(_MSC_VER) && !defined(__clang__) && (_MSC_VER < 1938)
160   Ветка препроцессора — #if (_MSC_VER >= 1900) && (__cplusplus >= 202002L)
161     Вызывает std::copy(source.begin(), source.end(), std::span{destination.data(), destination.size()}.begin())
162     Ветка препроцессора — #else
163       Если ((source.data() != nullptr) || (destination.data() != nullptr))
164         Вызывает std::copy(source.begin(), source.end(), stdext::make_checked_array_iterator(destination.data(), destination.size()))
167   Ветка препроцессора — #else
168     Вызывает std::copy(source.begin(), source.end(), destination.begin())
```

<a id="sym-65085"></a>

## extd::advanced

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/Extd.h, строка 173 · function

```
TIterator extd::advanced(TIterator source,TDistance distance)
```

AST · строки 173–176

```
174 Вызывает std::advance(source, static_cast<typename std::iterator_traits<TIterator>::difference_type>(distance))
175 Возвращает source
```

<a id="sym-65086"></a>

## extd::advanceWhile

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/Extd.h, строка 179 · function

```
std::iterator_traits<TIterator>::difference_type extd::advanceWhile(TIterator & it,const TIterator & end,Predicate pred)
```

AST · строки 179–185

```
180 Объявляет — const auto start = it;
181 Цикл с условием — while (it != end && pred(*it))
182   Операция — ++it
184 Возвращает std::distance(start, it)
```

<a id="sym-65087"></a>

## gs4::LODConstraint::LODConstraint

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODConstraint.cpp, строка 20 · function

```
gs4::LODConstraint::LODConstraint(std::uint16_t maxLOD,std::uint16_t minLOD,MemoryResource * memRes)
```

AST · строки 20–25

```
20 Инициализирует — : lods{memRes}
22 Вызывает assert(maxLOD <= minLOD)
23 Вызывает lods.resize(static_cast<std::size_t>(minLOD - maxLOD) + 1ul)
24 Вызывает std::iota(lods.begin(), lods.end(), maxLOD)
```

<a id="sym-65088"></a>

## gs4::LODConstraint::LODConstraint

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODConstraint.cpp, строка 27 · function

```
gs4::LODConstraint::LODConstraint(ConstArrayView<std::uint16_t> lods_,MemoryResource * memRes)
```

AST · строки 27–30

```
27 Инициализирует — : lods{lods_.begin(), lods_.end(), memRes}
29 Вызывает std::sort(lods.begin(), lods.end())
```

<a id="sym-65089"></a>

## gs4::LODConstraint::hasImpactOn

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODConstraint.cpp, строка 32 · function

```
bool gs4::LODConstraint::hasImpactOn(std::uint16_t lodCount) const
```

AST · строки 32–38

```
33 Объявляет — std::uint16_t lod = {};
34 Цикл — for (auto it = lods.begin(); (it != lods.end()) && (lod < lodCount); ++it)
35   Записывает в lod значение static_cast<std::uint16_t>(lod + static_cast<std::uint16_t>(lod == *it))
37 Возвращает (lod != lodCount)
```

<a id="sym-65090"></a>

## gs4::LODConstraint::getMaxLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODConstraint.cpp, строка 40 · function

```
std::uint16_t gs4::LODConstraint::getMaxLOD() const
```

AST · строки 40–42

```
41 Возвращает (lods.empty() ? std::uint16_t{} : lods.front())
```

<a id="sym-65091"></a>

## gs4::LODConstraint::getMinLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODConstraint.cpp, строка 44 · function

```
std::uint16_t gs4::LODConstraint::getMinLOD() const
```

AST · строки 44–46

```
45 Возвращает (lods.empty() ? std::uint16_t{} : lods.back())
```

<a id="sym-65092"></a>

## gs4::LODConstraint::getLODCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODConstraint.cpp, строка 48 · function

```
std::uint16_t gs4::LODConstraint::getLODCount() const
```

AST · строки 48–50

```
49 Возвращает static_cast<std::uint16_t>(lods.size())
```

<a id="sym-65093"></a>

## gs4::LODConstraint::clampTo

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODConstraint.cpp, строка 52 · function

```
void gs4::LODConstraint::clampTo(std::uint16_t lodCount)
```

AST · строки 52–54

```
53 Вызывает extd::filter(lods, [lodCount](std::uint16_t lod, std::size_t /*unused*/) { return lod < lodCount; })
```

<a id="sym-65094"></a>

## gs4::LODConstraint::clampTo::__anon993fccfd0102

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODConstraint.cpp, строка 53 · function

```
gs4::LODConstraint::clampTo::__anon993fccfd0102(std::uint16_t lod, std::size_t )
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — [lodCount]
53 Возвращает lod < lodCount
```

<a id="sym-65095"></a>

## gs4::LODConstraint::applyTo

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODConstraint.cpp, строка 56 · function

```
void gs4::LODConstraint::applyTo(Vector<std::uint16_t> & unconstrainedLODs) const
```

AST · строки 56–58

```
57 Вызывает extd::filter(unconstrainedLODs, extd::byPosition(lods))
```

<a id="sym-65096"></a>

## gs4::LODConstraint::applyTo

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODConstraint.cpp, строка 60 · function

```
void gs4::LODConstraint::applyTo(DynArray<std::uint16_t> & unconstrainedLODs) const
```

AST · строки 60–62

```
61 Вызывает extd::filter(unconstrainedLODs, extd::byPosition(lods))
```

<a id="sym-65097"></a>

## gs4::LODConstraint::LODConstraint

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODConstraint.h, строка 13 · prototype

```
gs4::LODConstraint::LODConstraint(std::uint16_t maxLOD,std::uint16_t minLOD,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0066.md#sym-65087)

<a id="sym-65098"></a>

## gs4::LODConstraint::LODConstraint

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODConstraint.h, строка 14 · prototype

```
gs4::LODConstraint::LODConstraint(ConstArrayView<std::uint16_t> lods,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0066.md#sym-65088)

<a id="sym-65099"></a>

## gs4::LODConstraint::hasImpactOn

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODConstraint.h, строка 16 · prototype

```
bool gs4::LODConstraint::hasImpactOn(std::uint16_t lodCount) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65089)

<a id="sym-65100"></a>

## gs4::LODConstraint::getMaxLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODConstraint.h, строка 17 · prototype

```
std::uint16_t gs4::LODConstraint::getMaxLOD() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65090)

<a id="sym-65101"></a>

## gs4::LODConstraint::getMinLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODConstraint.h, строка 18 · prototype

```
std::uint16_t gs4::LODConstraint::getMinLOD() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65091)

<a id="sym-65102"></a>

## gs4::LODConstraint::getLODCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODConstraint.h, строка 19 · prototype

```
std::uint16_t gs4::LODConstraint::getLODCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65092)

<a id="sym-65103"></a>

## gs4::LODConstraint::clampTo

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODConstraint.h, строка 20 · prototype

```
void gs4::LODConstraint::clampTo(std::uint16_t lodCount)
```

[Разбор связанной реализации](symbols-0066.md#sym-65093)

<a id="sym-65104"></a>

## gs4::LODConstraint::applyTo

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODConstraint.h, строка 21 · prototype

```
void gs4::LODConstraint::applyTo(Vector<std::uint16_t> & unconstrainedLODs) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65095)

<a id="sym-65105"></a>

## gs4::LODConstraint::applyTo

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODConstraint.h, строка 22 · prototype

```
void gs4::LODConstraint::applyTo(DynArray<std::uint16_t> & unconstrainedLODs) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65096)

<a id="sym-65106"></a>

## gs4::LODMapping::LODMapping

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.cpp, строка 23 · function

```
gs4::LODMapping::LODMapping(MemoryResource * memRes_)
```

AST · строки 23–26

```
23 Инициализирует — : lods{memRes_}, indices{memRes_}
25 Пустое тело функции.
```

<a id="sym-65107"></a>

## gs4::LODMapping::getLODCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.cpp, строка 28 · function

```
std::uint16_t gs4::LODMapping::getLODCount() const
```

AST · строки 28–30

```
29 Возвращает static_cast<std::uint16_t>(lods.size())
```

<a id="sym-65108"></a>

## gs4::LODMapping::resetIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.cpp, строка 32 · function

```
void gs4::LODMapping::resetIndices()
```

Передаёт управление indices.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–34

```
33 Вызывает indices.clear()
```

<a id="sym-65109"></a>

## gs4::LODMapping::resetLODs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.cpp, строка 36 · function

```
void gs4::LODMapping::resetLODs()
```

Передаёт управление lods.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–38

```
37 Вызывает lods.clear()
```

<a id="sym-65110"></a>

## gs4::LODMapping::reset

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.cpp, строка 40 · function

```
void gs4::LODMapping::reset()
```

AST · строки 40–43

```
41 Вызывает lods.clear()
42 Вызывает indices.clear()
```

<a id="sym-65111"></a>

## gs4::LODMapping::setLODCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.cpp, строка 45 · function

```
void gs4::LODMapping::setLODCount(std::uint16_t lodCount)
```

AST · строки 45–49

```
46 Вызывает reset()
47 Вызывает lods.resize(lodCount)
48 Вызывает indices.resize(lodCount)
```

<a id="sym-65112"></a>

## gs4::LODMapping::discardLODs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.cpp, строка 51 · function

```
void gs4::LODMapping::discardLODs(const LODConstraint & lodConstraint)
```

AST · строки 51–54

```
52 Вызывает lodConstraint.applyTo(lods)
53 Вызывает cleanupIndices()
```

<a id="sym-65113"></a>

## gs4::LODMapping::cleanupIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.cpp, строка 56 · function

```
void gs4::LODMapping::cleanupIndices()
```

AST · строки 56–68

```
57 Цикл — for (std::size_t i = indices.size(); i > 0ul; --i)
58   Объявляет — const auto idx = (i - 1ul);
59   Если (std::find(lods.begin(), lods.end(), idx) == lods.end())
60     Вызывает indices.erase(extd::advanced(indices.begin(), idx))
61     Перебор — for (auto& l2i : lods)
62       Если (l2i > idx)
63         Операция — --l2i
```

<a id="sym-65114"></a>

## gs4::LODMapping::getIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.cpp, строка 70 · function

```
ConstArrayView<std::uint16_t> gs4::LODMapping::getIndices(std::uint16_t lod) const
```

AST · строки 70–77

```
71 Если (lod >= lods.size())
72   Возвращает {}
74 Вызывает assert(lods[lod] < indices.size())
75 Объявляет — const auto it = extd::advanced(indices.cbegin(), lods[lod]);
76 Возвращает (it == indices.cend() ? ConstArrayView<std::uint16_t>{} : ConstArrayView<std::uint16_t>{it->data(), it->size()})
```

<a id="sym-65115"></a>

## gs4::LODMapping::getIndexListCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.cpp, строка 79 · function

```
std::uint16_t gs4::LODMapping::getIndexListCount() const
```

AST · строки 79–81

```
80 Возвращает static_cast<std::uint16_t>(indices.size())
```

<a id="sym-65116"></a>

## gs4::LODMapping::clearIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.cpp, строка 83 · function

```
void gs4::LODMapping::clearIndices(std::uint16_t index)
```

AST · строки 83–89

```
84 Если (index < indices.size())
85   Вызывает indices[index].clear()
86 Иначе
87   Вызывает indices.resize(index + 1ul)
```

<a id="sym-65117"></a>

## gs4::LODMapping::addIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.cpp, строка 91 · function

```
void gs4::LODMapping::addIndices(std::uint16_t index,const std::uint16_t * source,std::uint16_t count)
```

AST · строки 91–97

```
92 Если (index >= indices.size())
93   Вызывает indices.resize(index + 1ul)
95 Вызывает indices[index].reserve(indices[index].size() + count)
96 Вызывает indices[index].insert(indices[index].end(), source, source + count)
```

<a id="sym-65118"></a>

## gs4::LODMapping::mapIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.cpp, строка 99 · function

```
void gs4::LODMapping::mapIndices(std::function<std::uint16_t (std::uint16_t)> mapper)
```

AST · строки 99–105

```
100 Перебор — for (auto& row : indices)
101   Перебор — for (auto& value : row)
102     Записывает в value значение mapper(value)
```

<a id="sym-65119"></a>

## gs4::LODMapping::filterIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.cpp, строка 107 · function

```
void gs4::LODMapping::filterIndices(std::function<bool (std::uint16_t)> filterer)
```

AST · строки 107–117

```
108 Перебор — for (auto& row : indices)
109   Цикл — for (auto it = row.begin(); it != row.end();)
110     Если (filterer(*it))
111       Операция — ++it
112     Иначе
113       Записывает в it значение row.erase(it)
```

<a id="sym-65120"></a>

## gs4::LODMapping::sortIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.cpp, строка 119 · function

```
void gs4::LODMapping::sortIndices()
```

AST · строки 119–123

```
120 Перебор — for (auto& row : indices)
121   Вызывает std::sort(row.begin(), row.end())
```

<a id="sym-65121"></a>

## gs4::LODMapping::associateLODWithIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.cpp, строка 125 · function

```
void gs4::LODMapping::associateLODWithIndices(std::uint16_t lod,std::uint16_t index)
```

AST · строки 125–133

```
126 Если (lod >= lods.size())
127   Вызывает lods.resize(lod + 1ul)
129 Если (index >= indices.size())
130   Вызывает indices.resize(index + 1ul)
132 Записывает в lods[lod] значение index
```

<a id="sym-65122"></a>

## gs4::LODMapping::getCombinedDistinctIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.cpp, строка 135 · function

```
UnorderedSet<std::uint16_t> gs4::LODMapping::getCombinedDistinctIndices(MemoryResource * memRes) const
```

AST · строки 135–141

```
136 Объявляет — UnorderedSet<std::uint16_t> distinctIndices{memRes};
137 Перебор — for (const auto& row : indices)
138   Вызывает distinctIndices.insert(row.begin(), row.end())
140 Возвращает distinctIndices
```

<a id="sym-65123"></a>

## gs4::LODMapping::LODMapping

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.h, строка 24 · prototype

```
gs4::LODMapping::LODMapping(MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0066.md#sym-65106)

<a id="sym-65124"></a>

## gs4::LODMapping::getLODCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.h, строка 26 · prototype

```
std::uint16_t gs4::LODMapping::getLODCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65107)

<a id="sym-65125"></a>

## gs4::LODMapping::resetIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.h, строка 27 · prototype

```
void gs4::LODMapping::resetIndices()
```

[Разбор связанной реализации](symbols-0066.md#sym-65108)

<a id="sym-65126"></a>

## gs4::LODMapping::resetLODs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.h, строка 28 · prototype

```
void gs4::LODMapping::resetLODs()
```

[Разбор связанной реализации](symbols-0066.md#sym-65109)

<a id="sym-65127"></a>

## gs4::LODMapping::reset

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.h, строка 29 · prototype

```
void gs4::LODMapping::reset()
```

[Разбор связанной реализации](symbols-0066.md#sym-65110)

<a id="sym-65128"></a>

## gs4::LODMapping::setLODCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.h, строка 30 · prototype

```
void gs4::LODMapping::setLODCount(std::uint16_t lodCount)
```

[Разбор связанной реализации](symbols-0066.md#sym-65111)

<a id="sym-65129"></a>

## gs4::LODMapping::discardLODs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.h, строка 31 · prototype

```
void gs4::LODMapping::discardLODs(const LODConstraint & lodConstraint)
```

[Разбор связанной реализации](symbols-0066.md#sym-65112)

<a id="sym-65130"></a>

## gs4::LODMapping::getIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.h, строка 32 · prototype

```
ConstArrayView<std::uint16_t> gs4::LODMapping::getIndices(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65114)

<a id="sym-65131"></a>

## gs4::LODMapping::getIndexListCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.h, строка 33 · prototype

```
std::uint16_t gs4::LODMapping::getIndexListCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65115)

<a id="sym-65132"></a>

## gs4::LODMapping::clearIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.h, строка 34 · prototype

```
void gs4::LODMapping::clearIndices(std::uint16_t index)
```

[Разбор связанной реализации](symbols-0066.md#sym-65116)

<a id="sym-65133"></a>

## gs4::LODMapping::addIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.h, строка 35 · prototype

```
void gs4::LODMapping::addIndices(std::uint16_t index,const std::uint16_t * source,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65117)

<a id="sym-65134"></a>

## gs4::LODMapping::addIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.h, строка 38 · function

```
void gs4::LODMapping::addIndices(std::uint16_t index,TIterator begin,TIterator end)
```

AST · строки 38–44

```
39 Если (index >= indices.size())
40   Вызывает indices.resize(index + 1ul)
42 Вызывает indices[index].reserve(indices[index].size() + static_cast<std::size_t>(std::distance(begin, end)))
43 Вызывает indices[index].insert(indices[index].end(), begin, end)
```

<a id="sym-65135"></a>

## gs4::LODMapping::associateLODWithIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.h, строка 46 · prototype

```
void gs4::LODMapping::associateLODWithIndices(std::uint16_t lod,std::uint16_t index)
```

[Разбор связанной реализации](symbols-0066.md#sym-65121)

<a id="sym-65136"></a>

## gs4::LODMapping::mapIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.h, строка 47 · prototype

```
void gs4::LODMapping::mapIndices(std::function<std::uint16_t (std::uint16_t)> mapper)
```

[Разбор связанной реализации](symbols-0066.md#sym-65118)

<a id="sym-65137"></a>

## gs4::LODMapping::filterIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.h, строка 48 · prototype

```
void gs4::LODMapping::filterIndices(std::function<bool (std::uint16_t)> filterer)
```

[Разбор связанной реализации](symbols-0066.md#sym-65119)

<a id="sym-65138"></a>

## gs4::LODMapping::sortIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.h, строка 49 · prototype

```
void gs4::LODMapping::sortIndices()
```

[Разбор связанной реализации](symbols-0066.md#sym-65120)

<a id="sym-65139"></a>

## gs4::LODMapping::getCombinedDistinctIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.h, строка 50 · prototype

```
UnorderedSet<std::uint16_t> gs4::LODMapping::getCombinedDistinctIndices(MemoryResource * memRes) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65122)

<a id="sym-65140"></a>

## gs4::LODMapping::cleanupIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/LODMapping.h, строка 53 · prototype

```
void gs4::LODMapping::cleanupIndices()
```

[Разбор связанной реализации](symbols-0066.md#sym-65113)

<a id="sym-65141"></a>

## gs4::ReaderImpl::ReaderImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 26 · prototype

```
gs4::ReaderImpl::ReaderImpl(MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0066.md#sym-65324)

<a id="sym-65142"></a>

## gs4::ReaderImpl::getFileFormatGeneration

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 29 · prototype

```
std::uint16_t gs4::ReaderImpl::getFileFormatGeneration() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65325)

Комментарий исходника

```
HeaderReader methods
```

<a id="sym-65143"></a>

## gs4::ReaderImpl::getFileFormatVersion

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 30 · prototype

```
std::uint16_t gs4::ReaderImpl::getFileFormatVersion() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65326)

<a id="sym-65144"></a>

## gs4::ReaderImpl::getName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 33 · prototype

```
StringView gs4::ReaderImpl::getName() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65327)

Комментарий исходника

```
DescriptorReader methods
```

<a id="sym-65145"></a>

## gs4::ReaderImpl::getArchetype

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 34 · prototype

```
Archetype gs4::ReaderImpl::getArchetype() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65328)

<a id="sym-65146"></a>

## gs4::ReaderImpl::getGender

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 35 · prototype

```
Gender gs4::ReaderImpl::getGender() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65329)

<a id="sym-65147"></a>

## gs4::ReaderImpl::getAge

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 36 · prototype

```
std::uint16_t gs4::ReaderImpl::getAge() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65330)

<a id="sym-65148"></a>

## gs4::ReaderImpl::getMetaDataCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 37 · prototype

```
std::uint32_t gs4::ReaderImpl::getMetaDataCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65331)

<a id="sym-65149"></a>

## gs4::ReaderImpl::getMetaDataKey

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 38 · prototype

```
StringView gs4::ReaderImpl::getMetaDataKey(std::uint32_t index) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65332)

<a id="sym-65150"></a>

## gs4::ReaderImpl::getMetaDataValue

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 39 · prototype

```
StringView gs4::ReaderImpl::getMetaDataValue(const char * key) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65333)

<a id="sym-65151"></a>

## gs4::ReaderImpl::getTranslationUnit

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 40 · prototype

```
TranslationUnit gs4::ReaderImpl::getTranslationUnit() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65334)

<a id="sym-65152"></a>

## gs4::ReaderImpl::getRotationUnit

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 41 · prototype

```
RotationUnit gs4::ReaderImpl::getRotationUnit() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65335)

<a id="sym-65153"></a>

## gs4::ReaderImpl::getCoordinateSystem

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 42 · prototype

```
CoordinateSystem gs4::ReaderImpl::getCoordinateSystem() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65336)

<a id="sym-65154"></a>

## gs4::ReaderImpl::getRotationSequence

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 43 · prototype

```
RotationSequence gs4::ReaderImpl::getRotationSequence() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65337)

<a id="sym-65155"></a>

## gs4::ReaderImpl::getRotationSign

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 44 · prototype

```
RotationSign gs4::ReaderImpl::getRotationSign() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65338)

<a id="sym-65156"></a>

## gs4::ReaderImpl::getFaceWindingOrder

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 45 · prototype

```
FaceWindingOrder gs4::ReaderImpl::getFaceWindingOrder() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65339)

<a id="sym-65157"></a>

## gs4::ReaderImpl::getLODCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 46 · prototype

```
std::uint16_t gs4::ReaderImpl::getLODCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65340)

<a id="sym-65158"></a>

## gs4::ReaderImpl::getDBMaxLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 47 · prototype

```
std::uint16_t gs4::ReaderImpl::getDBMaxLOD() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65341)

<a id="sym-65159"></a>

## gs4::ReaderImpl::getDBComplexity

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 48 · prototype

```
StringView gs4::ReaderImpl::getDBComplexity() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65342)

<a id="sym-65160"></a>

## gs4::ReaderImpl::getDBName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 49 · prototype

```
StringView gs4::ReaderImpl::getDBName() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65343)

<a id="sym-65161"></a>

## gs4::ReaderImpl::getGUIControlCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 52 · prototype

```
std::uint16_t gs4::ReaderImpl::getGUIControlCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65344)

Комментарий исходника

```
DefinitionReader methods
```

<a id="sym-65162"></a>

## gs4::ReaderImpl::getGUIControlName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 53 · prototype

```
StringView gs4::ReaderImpl::getGUIControlName(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65345)

<a id="sym-65163"></a>

## gs4::ReaderImpl::getRawControlCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 54 · prototype

```
std::uint16_t gs4::ReaderImpl::getRawControlCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65346)

<a id="sym-65164"></a>

## gs4::ReaderImpl::getRawControlName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 55 · prototype

```
StringView gs4::ReaderImpl::getRawControlName(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65347)

<a id="sym-65165"></a>

## gs4::ReaderImpl::getJointCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 56 · prototype

```
std::uint16_t gs4::ReaderImpl::getJointCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65348)

<a id="sym-65166"></a>

## gs4::ReaderImpl::getJointName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 57 · prototype

```
StringView gs4::ReaderImpl::getJointName(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65349)

<a id="sym-65167"></a>

## gs4::ReaderImpl::getJointIndexListCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 58 · prototype

```
std::uint16_t gs4::ReaderImpl::getJointIndexListCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65350)

<a id="sym-65168"></a>

## gs4::ReaderImpl::getJointIndicesForLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 59 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getJointIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65351)

<a id="sym-65169"></a>

## gs4::ReaderImpl::getJointParentIndex

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 60 · prototype

```
std::uint16_t gs4::ReaderImpl::getJointParentIndex(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65352)

<a id="sym-65170"></a>

## gs4::ReaderImpl::getBlendShapeChannelCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 61 · prototype

```
std::uint16_t gs4::ReaderImpl::getBlendShapeChannelCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65353)

<a id="sym-65171"></a>

## gs4::ReaderImpl::getBlendShapeChannelName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 62 · prototype

```
StringView gs4::ReaderImpl::getBlendShapeChannelName(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65354)

<a id="sym-65172"></a>

## gs4::ReaderImpl::getBlendShapeChannelIndexListCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 63 · prototype

```
std::uint16_t gs4::ReaderImpl::getBlendShapeChannelIndexListCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65355)

<a id="sym-65173"></a>

## gs4::ReaderImpl::getBlendShapeChannelIndicesForLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 64 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getBlendShapeChannelIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65356)

<a id="sym-65174"></a>

## gs4::ReaderImpl::getAnimatedMapCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 65 · prototype

```
std::uint16_t gs4::ReaderImpl::getAnimatedMapCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65357)

<a id="sym-65175"></a>

## gs4::ReaderImpl::getAnimatedMapName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 66 · prototype

```
StringView gs4::ReaderImpl::getAnimatedMapName(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65358)

<a id="sym-65176"></a>

## gs4::ReaderImpl::getAnimatedMapIndexListCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 67 · prototype

```
std::uint16_t gs4::ReaderImpl::getAnimatedMapIndexListCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65359)

<a id="sym-65177"></a>

## gs4::ReaderImpl::getAnimatedMapIndicesForLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 68 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getAnimatedMapIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65360)

<a id="sym-65178"></a>

## gs4::ReaderImpl::getMeshCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 69 · prototype

```
std::uint16_t gs4::ReaderImpl::getMeshCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65361)

<a id="sym-65179"></a>

## gs4::ReaderImpl::getMeshName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 70 · prototype

```
StringView gs4::ReaderImpl::getMeshName(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65362)

<a id="sym-65180"></a>

## gs4::ReaderImpl::getMeshIndexListCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 71 · prototype

```
std::uint16_t gs4::ReaderImpl::getMeshIndexListCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65363)

<a id="sym-65181"></a>

## gs4::ReaderImpl::getMeshIndicesForLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 72 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getMeshIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65364)

<a id="sym-65182"></a>

## gs4::ReaderImpl::getMeshBlendShapeChannelMappingCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 73 · prototype

```
std::uint16_t gs4::ReaderImpl::getMeshBlendShapeChannelMappingCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65365)

<a id="sym-65183"></a>

## gs4::ReaderImpl::getMeshBlendShapeChannelMapping

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 74 · prototype

```
MeshBlendShapeChannelMapping gs4::ReaderImpl::getMeshBlendShapeChannelMapping(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65366)

<a id="sym-65184"></a>

## gs4::ReaderImpl::getMeshBlendShapeChannelMappingIndicesForLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 75 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getMeshBlendShapeChannelMappingIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65367)

<a id="sym-65185"></a>

## gs4::ReaderImpl::getNeutralJointTranslation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 76 · prototype

```
Vector3 gs4::ReaderImpl::getNeutralJointTranslation(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65368)

<a id="sym-65186"></a>

## gs4::ReaderImpl::getNeutralJointTranslationXs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 77 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getNeutralJointTranslationXs() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65369)

<a id="sym-65187"></a>

## gs4::ReaderImpl::getNeutralJointTranslationYs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 78 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getNeutralJointTranslationYs() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65370)

<a id="sym-65188"></a>

## gs4::ReaderImpl::getNeutralJointTranslationZs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 79 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getNeutralJointTranslationZs() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65371)

<a id="sym-65189"></a>

## gs4::ReaderImpl::getNeutralJointRotation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 80 · prototype

```
Vector3 gs4::ReaderImpl::getNeutralJointRotation(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65372)

<a id="sym-65190"></a>

## gs4::ReaderImpl::getNeutralJointRotationXs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 81 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getNeutralJointRotationXs() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65373)

<a id="sym-65191"></a>

## gs4::ReaderImpl::getNeutralJointRotationYs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 82 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getNeutralJointRotationYs() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65374)

<a id="sym-65192"></a>

## gs4::ReaderImpl::getNeutralJointRotationZs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 83 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getNeutralJointRotationZs() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65375)

<a id="sym-65193"></a>

## gs4::ReaderImpl::getGUIToRawInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 86 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getGUIToRawInputIndices() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65376)

Комментарий исходника

```
BehaviorReader methods
```

<a id="sym-65194"></a>

## gs4::ReaderImpl::getGUIToRawOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 87 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getGUIToRawOutputIndices() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65377)

<a id="sym-65195"></a>

## gs4::ReaderImpl::getGUIToRawFromValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 88 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getGUIToRawFromValues() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65378)

<a id="sym-65196"></a>

## gs4::ReaderImpl::getGUIToRawToValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 89 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getGUIToRawToValues() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65379)

<a id="sym-65197"></a>

## gs4::ReaderImpl::getGUIToRawSlopeValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 90 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getGUIToRawSlopeValues() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65380)

<a id="sym-65198"></a>

## gs4::ReaderImpl::getGUIToRawCutValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 91 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getGUIToRawCutValues() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65381)

<a id="sym-65199"></a>

## gs4::ReaderImpl::getPSDCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 92 · prototype

```
std::uint16_t gs4::ReaderImpl::getPSDCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65382)

<a id="sym-65200"></a>

## gs4::ReaderImpl::getPSDRowIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 93 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getPSDRowIndices() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65383)

<a id="sym-65201"></a>

## gs4::ReaderImpl::getPSDColumnIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 94 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getPSDColumnIndices() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65384)

<a id="sym-65202"></a>

## gs4::ReaderImpl::getPSDValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 95 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getPSDValues() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65385)

<a id="sym-65203"></a>

## gs4::ReaderImpl::getJointRowCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 96 · prototype

```
std::uint16_t gs4::ReaderImpl::getJointRowCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65386)

<a id="sym-65204"></a>

## gs4::ReaderImpl::getJointColumnCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 97 · prototype

```
std::uint16_t gs4::ReaderImpl::getJointColumnCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65387)

<a id="sym-65205"></a>

## gs4::ReaderImpl::getJointVariableAttributeIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 98 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getJointVariableAttributeIndices(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65388)

<a id="sym-65206"></a>

## gs4::ReaderImpl::getJointGroupCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 99 · prototype

```
std::uint16_t gs4::ReaderImpl::getJointGroupCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65389)

<a id="sym-65207"></a>

## gs4::ReaderImpl::getJointGroupLODs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 100 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getJointGroupLODs(std::uint16_t jointGroupIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65390)

<a id="sym-65208"></a>

## gs4::ReaderImpl::getJointGroupInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 101 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getJointGroupInputIndices(std::uint16_t jointGroupIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65391)

<a id="sym-65209"></a>

## gs4::ReaderImpl::getJointGroupOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 102 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getJointGroupOutputIndices(std::uint16_t jointGroupIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65392)

<a id="sym-65210"></a>

## gs4::ReaderImpl::getJointGroupValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 103 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getJointGroupValues(std::uint16_t jointGroupIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65393)

<a id="sym-65211"></a>

## gs4::ReaderImpl::getJointGroupJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 104 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getJointGroupJointIndices(std::uint16_t jointGroupIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65394)

<a id="sym-65212"></a>

## gs4::ReaderImpl::getBlendShapeChannelLODs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 105 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getBlendShapeChannelLODs() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65395)

<a id="sym-65213"></a>

## gs4::ReaderImpl::getBlendShapeChannelOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 106 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getBlendShapeChannelOutputIndices() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65397)

<a id="sym-65214"></a>

## gs4::ReaderImpl::getBlendShapeChannelInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 107 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getBlendShapeChannelInputIndices() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65396)

<a id="sym-65215"></a>

## gs4::ReaderImpl::getAnimatedMapLODs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 108 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getAnimatedMapLODs() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65398)

<a id="sym-65216"></a>

## gs4::ReaderImpl::getAnimatedMapInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 109 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getAnimatedMapInputIndices() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65399)

<a id="sym-65217"></a>

## gs4::ReaderImpl::getAnimatedMapOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 110 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getAnimatedMapOutputIndices() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65400)

<a id="sym-65218"></a>

## gs4::ReaderImpl::getAnimatedMapFromValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 111 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getAnimatedMapFromValues() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65401)

<a id="sym-65219"></a>

## gs4::ReaderImpl::getAnimatedMapToValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 112 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getAnimatedMapToValues() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65402)

<a id="sym-65220"></a>

## gs4::ReaderImpl::getAnimatedMapSlopeValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 113 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getAnimatedMapSlopeValues() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65403)

<a id="sym-65221"></a>

## gs4::ReaderImpl::getAnimatedMapCutValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 114 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getAnimatedMapCutValues() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65404)

<a id="sym-65222"></a>

## gs4::ReaderImpl::getVertexPositionCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 117 · prototype

```
std::uint32_t gs4::ReaderImpl::getVertexPositionCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65405)

Комментарий исходника

```
GeometryReader methods
```

<a id="sym-65223"></a>

## gs4::ReaderImpl::getVertexPosition

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 118 · prototype

```
Position gs4::ReaderImpl::getVertexPosition(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65406)

<a id="sym-65224"></a>

## gs4::ReaderImpl::getVertexPositionXs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 119 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getVertexPositionXs(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65407)

<a id="sym-65225"></a>

## gs4::ReaderImpl::getVertexPositionYs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 120 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getVertexPositionYs(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65408)

<a id="sym-65226"></a>

## gs4::ReaderImpl::getVertexPositionZs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 121 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getVertexPositionZs(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65409)

<a id="sym-65227"></a>

## gs4::ReaderImpl::getVertexTextureCoordinateCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 122 · prototype

```
std::uint32_t gs4::ReaderImpl::getVertexTextureCoordinateCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65410)

<a id="sym-65228"></a>

## gs4::ReaderImpl::getVertexTextureCoordinate

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 123 · prototype

```
TextureCoordinate gs4::ReaderImpl::getVertexTextureCoordinate(std::uint16_t meshIndex,std::uint32_t textureCoordinateIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65411)

<a id="sym-65229"></a>

## gs4::ReaderImpl::getVertexTextureCoordinateUs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 124 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getVertexTextureCoordinateUs(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65412)

<a id="sym-65230"></a>

## gs4::ReaderImpl::getVertexTextureCoordinateVs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 125 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getVertexTextureCoordinateVs(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65413)

<a id="sym-65231"></a>

## gs4::ReaderImpl::getVertexNormalCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 126 · prototype

```
std::uint32_t gs4::ReaderImpl::getVertexNormalCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65414)

<a id="sym-65232"></a>

## gs4::ReaderImpl::getVertexNormal

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 127 · prototype

```
Normal gs4::ReaderImpl::getVertexNormal(std::uint16_t meshIndex,std::uint32_t normalIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65415)

<a id="sym-65233"></a>

## gs4::ReaderImpl::getVertexNormalXs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 128 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getVertexNormalXs(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65416)

<a id="sym-65234"></a>

## gs4::ReaderImpl::getVertexNormalYs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 129 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getVertexNormalYs(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65417)

<a id="sym-65235"></a>

## gs4::ReaderImpl::getVertexNormalZs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 130 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getVertexNormalZs(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65418)

<a id="sym-65236"></a>

## gs4::ReaderImpl::getFaceCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 131 · prototype

```
std::uint32_t gs4::ReaderImpl::getFaceCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65419)

<a id="sym-65237"></a>

## gs4::ReaderImpl::getFaceVertexLayoutIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 132 · prototype

```
ConstArrayView<std::uint32_t> gs4::ReaderImpl::getFaceVertexLayoutIndices(std::uint16_t meshIndex,std::uint32_t faceIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65420)

<a id="sym-65238"></a>

## gs4::ReaderImpl::getVertexLayoutCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 133 · prototype

```
std::uint32_t gs4::ReaderImpl::getVertexLayoutCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65421)

<a id="sym-65239"></a>

## gs4::ReaderImpl::getVertexLayout

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 134 · prototype

```
VertexLayout gs4::ReaderImpl::getVertexLayout(std::uint16_t meshIndex,std::uint32_t layoutIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65422)

<a id="sym-65240"></a>

## gs4::ReaderImpl::getVertexLayoutPositionIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 135 · prototype

```
ConstArrayView<std::uint32_t> gs4::ReaderImpl::getVertexLayoutPositionIndices(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65423)

<a id="sym-65241"></a>

## gs4::ReaderImpl::getVertexLayoutTextureCoordinateIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 136 · prototype

```
ConstArrayView<std::uint32_t> gs4::ReaderImpl::getVertexLayoutTextureCoordinateIndices(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65424)

<a id="sym-65242"></a>

## gs4::ReaderImpl::getVertexLayoutNormalIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 137 · prototype

```
ConstArrayView<std::uint32_t> gs4::ReaderImpl::getVertexLayoutNormalIndices(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65425)

<a id="sym-65243"></a>

## gs4::ReaderImpl::getMaximumInfluencePerVertex

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 138 · prototype

```
std::uint16_t gs4::ReaderImpl::getMaximumInfluencePerVertex(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65426)

<a id="sym-65244"></a>

## gs4::ReaderImpl::getSkinWeightsCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 139 · prototype

```
std::uint32_t gs4::ReaderImpl::getSkinWeightsCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65427)

<a id="sym-65245"></a>

## gs4::ReaderImpl::getSkinWeightsValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 140 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getSkinWeightsValues(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65428)

<a id="sym-65246"></a>

## gs4::ReaderImpl::getSkinWeightsJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 141 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getSkinWeightsJointIndices(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65429)

<a id="sym-65247"></a>

## gs4::ReaderImpl::getBlendShapeTargetCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 142 · prototype

```
std::uint16_t gs4::ReaderImpl::getBlendShapeTargetCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65430)

<a id="sym-65248"></a>

## gs4::ReaderImpl::getBlendShapeChannelIndex

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 143 · prototype

```
std::uint16_t gs4::ReaderImpl::getBlendShapeChannelIndex(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65431)

<a id="sym-65249"></a>

## gs4::ReaderImpl::getBlendShapeTargetDeltaCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 144 · prototype

```
std::uint32_t gs4::ReaderImpl::getBlendShapeTargetDeltaCount(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65432)

<a id="sym-65250"></a>

## gs4::ReaderImpl::getBlendShapeTargetDelta

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 145 · prototype

```
Delta gs4::ReaderImpl::getBlendShapeTargetDelta(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,std::uint32_t deltaIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65433)

<a id="sym-65251"></a>

## gs4::ReaderImpl::getBlendShapeTargetDeltaXs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 148 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getBlendShapeTargetDeltaXs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65434)

<a id="sym-65252"></a>

## gs4::ReaderImpl::getBlendShapeTargetDeltaYs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 149 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getBlendShapeTargetDeltaYs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65435)

<a id="sym-65253"></a>

## gs4::ReaderImpl::getBlendShapeTargetDeltaZs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 150 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getBlendShapeTargetDeltaZs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65436)

<a id="sym-65254"></a>

## gs4::ReaderImpl::getBlendShapeTargetVertexIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 151 · prototype

```
ConstArrayView<std::uint32_t> gs4::ReaderImpl::getBlendShapeTargetVertexIndices(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65437)

<a id="sym-65255"></a>

## gs4::ReaderImpl::getMLControlCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 154 · prototype

```
std::uint16_t gs4::ReaderImpl::getMLControlCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65438)

Комментарий исходника

```
MachineLearnedBehaviorReader methods
```

<a id="sym-65256"></a>

## gs4::ReaderImpl::getMLControlName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 155 · prototype

```
StringView gs4::ReaderImpl::getMLControlName(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65439)

<a id="sym-65257"></a>

## gs4::ReaderImpl::getNeuralNetworkCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 156 · prototype

```
std::uint16_t gs4::ReaderImpl::getNeuralNetworkCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65440)

<a id="sym-65258"></a>

## gs4::ReaderImpl::getNeuralNetworkIndexListCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 157 · prototype

```
std::uint16_t gs4::ReaderImpl::getNeuralNetworkIndexListCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65441)

<a id="sym-65259"></a>

## gs4::ReaderImpl::getNeuralNetworkIndicesForLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 158 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getNeuralNetworkIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65442)

<a id="sym-65260"></a>

## gs4::ReaderImpl::getMeshRegionCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 159 · prototype

```
std::uint16_t gs4::ReaderImpl::getMeshRegionCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65443)

<a id="sym-65261"></a>

## gs4::ReaderImpl::getMeshRegionName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 160 · prototype

```
StringView gs4::ReaderImpl::getMeshRegionName(std::uint16_t meshIndex,std::uint16_t regionIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65444)

<a id="sym-65262"></a>

## gs4::ReaderImpl::getNeuralNetworkIndicesForMeshRegion

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 161 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getNeuralNetworkIndicesForMeshRegion(std::uint16_t meshIndex,std::uint16_t regionIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65445)

<a id="sym-65263"></a>

## gs4::ReaderImpl::getNeuralNetworkInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 163 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getNeuralNetworkInputIndices(std::uint16_t netIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65446)

<a id="sym-65264"></a>

## gs4::ReaderImpl::getNeuralNetworkOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 164 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getNeuralNetworkOutputIndices(std::uint16_t netIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65447)

<a id="sym-65265"></a>

## gs4::ReaderImpl::getNeuralNetworkLayerCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 165 · prototype

```
std::uint16_t gs4::ReaderImpl::getNeuralNetworkLayerCount(std::uint16_t netIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65448)

<a id="sym-65266"></a>

## gs4::ReaderImpl::getNeuralNetworkLayerActivationFunction

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 166 · prototype

```
ActivationFunction gs4::ReaderImpl::getNeuralNetworkLayerActivationFunction(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65449)

<a id="sym-65267"></a>

## gs4::ReaderImpl::getNeuralNetworkLayerActivationFunctionParameters

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 167 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getNeuralNetworkLayerActivationFunctionParameters(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65450)

<a id="sym-65268"></a>

## gs4::ReaderImpl::getNeuralNetworkLayerBiases

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 169 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getNeuralNetworkLayerBiases(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65451)

<a id="sym-65269"></a>

## gs4::ReaderImpl::getNeuralNetworkLayerWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 170 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getNeuralNetworkLayerWeights(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65452)

<a id="sym-65270"></a>

## gs4::ReaderImpl::getRBFPoseCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 173 · prototype

```
std::uint16_t gs4::ReaderImpl::getRBFPoseCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65453)

Комментарий исходника

```
RBFBehaviorReader methods
```

<a id="sym-65271"></a>

## gs4::ReaderImpl::getRBFPoseName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 174 · prototype

```
StringView gs4::ReaderImpl::getRBFPoseName(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65454)

<a id="sym-65272"></a>

## gs4::ReaderImpl::getRBFPoseJointOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 175 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getRBFPoseJointOutputIndices(std::uint16_t poseIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65455)

<a id="sym-65273"></a>

## gs4::ReaderImpl::getRBFPoseBlendShapeChannelOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 176 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getRBFPoseBlendShapeChannelOutputIndices(std::uint16_t poseIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65456)

<a id="sym-65274"></a>

## gs4::ReaderImpl::getRBFPoseAnimatedMapOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 177 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getRBFPoseAnimatedMapOutputIndices(std::uint16_t poseIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65457)

<a id="sym-65275"></a>

## gs4::ReaderImpl::getRBFPoseJointOutputValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 178 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getRBFPoseJointOutputValues(std::uint16_t poseIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65458)

<a id="sym-65276"></a>

## gs4::ReaderImpl::getRBFPoseScale

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 179 · prototype

```
float gs4::ReaderImpl::getRBFPoseScale(std::uint16_t poseIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65459)

<a id="sym-65277"></a>

## gs4::ReaderImpl::getRBFPoseControlCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 180 · prototype

```
std::uint16_t gs4::ReaderImpl::getRBFPoseControlCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65460)

<a id="sym-65278"></a>

## gs4::ReaderImpl::getRBFPoseControlName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 181 · prototype

```
StringView gs4::ReaderImpl::getRBFPoseControlName(std::uint16_t poseControlIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65461)

<a id="sym-65279"></a>

## gs4::ReaderImpl::getRBFPoseInputControlIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 182 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getRBFPoseInputControlIndices(std::uint16_t poseIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65462)

<a id="sym-65280"></a>

## gs4::ReaderImpl::getRBFPoseOutputControlIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 183 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getRBFPoseOutputControlIndices(std::uint16_t poseIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65463)

<a id="sym-65281"></a>

## gs4::ReaderImpl::getRBFPoseOutputControlWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 184 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getRBFPoseOutputControlWeights(std::uint16_t poseIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65464)

<a id="sym-65282"></a>

## gs4::ReaderImpl::getRBFSolverCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 185 · prototype

```
std::uint16_t gs4::ReaderImpl::getRBFSolverCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65465)

<a id="sym-65283"></a>

## gs4::ReaderImpl::getRBFSolverIndexListCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 186 · prototype

```
std::uint16_t gs4::ReaderImpl::getRBFSolverIndexListCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65466)

<a id="sym-65284"></a>

## gs4::ReaderImpl::getRBFSolverIndicesForLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 187 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getRBFSolverIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65467)

<a id="sym-65285"></a>

## gs4::ReaderImpl::getRBFSolverName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 188 · prototype

```
StringView gs4::ReaderImpl::getRBFSolverName(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65468)

<a id="sym-65286"></a>

## gs4::ReaderImpl::getRBFSolverRawControlIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 189 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getRBFSolverRawControlIndices(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65469)

<a id="sym-65287"></a>

## gs4::ReaderImpl::getRBFSolverPoseIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 190 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getRBFSolverPoseIndices(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65470)

<a id="sym-65288"></a>

## gs4::ReaderImpl::getRBFSolverRawControlValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 191 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getRBFSolverRawControlValues(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65471)

<a id="sym-65289"></a>

## gs4::ReaderImpl::getRBFSolverType

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 192 · prototype

```
RBFSolverType gs4::ReaderImpl::getRBFSolverType(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65472)

<a id="sym-65290"></a>

## gs4::ReaderImpl::getRBFSolverRadius

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 193 · prototype

```
float gs4::ReaderImpl::getRBFSolverRadius(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65473)

<a id="sym-65291"></a>

## gs4::ReaderImpl::getRBFSolverAutomaticRadius

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 194 · prototype

```
AutomaticRadius gs4::ReaderImpl::getRBFSolverAutomaticRadius(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65474)

<a id="sym-65292"></a>

## gs4::ReaderImpl::getRBFSolverWeightThreshold

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 195 · prototype

```
float gs4::ReaderImpl::getRBFSolverWeightThreshold(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65475)

<a id="sym-65293"></a>

## gs4::ReaderImpl::getRBFSolverDistanceMethod

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 196 · prototype

```
RBFDistanceMethod gs4::ReaderImpl::getRBFSolverDistanceMethod(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65476)

<a id="sym-65294"></a>

## gs4::ReaderImpl::getRBFSolverNormalizeMethod

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 197 · prototype

```
RBFNormalizeMethod gs4::ReaderImpl::getRBFSolverNormalizeMethod(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65477)

<a id="sym-65295"></a>

## gs4::ReaderImpl::getRBFSolverFunctionType

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 198 · prototype

```
RBFFunctionType gs4::ReaderImpl::getRBFSolverFunctionType(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65478)

<a id="sym-65296"></a>

## gs4::ReaderImpl::getRBFSolverTwistAxis

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 199 · prototype

```
TwistAxis gs4::ReaderImpl::getRBFSolverTwistAxis(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65479)

<a id="sym-65297"></a>

## gs4::ReaderImpl::getJointTranslationRepresentation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 202 · prototype

```
TranslationRepresentation gs4::ReaderImpl::getJointTranslationRepresentation(std::uint16_t jointIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65480)

Комментарий исходника

```
JointBehaviorMetadataReader methods
```

<a id="sym-65298"></a>

## gs4::ReaderImpl::getJointRotationRepresentation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 203 · prototype

```
RotationRepresentation gs4::ReaderImpl::getJointRotationRepresentation(std::uint16_t jointIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65481)

<a id="sym-65299"></a>

## gs4::ReaderImpl::getJointScaleRepresentation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 204 · prototype

```
ScaleRepresentation gs4::ReaderImpl::getJointScaleRepresentation(std::uint16_t jointIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65482)

<a id="sym-65300"></a>

## gs4::ReaderImpl::getTwistCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 207 · prototype

```
std::uint16_t gs4::ReaderImpl::getTwistCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65483)

Комментарий исходника

```
TwistSwingBehaviorReader methods
```

<a id="sym-65301"></a>

## gs4::ReaderImpl::getTwistSetupTwistAxis

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 208 · prototype

```
TwistAxis gs4::ReaderImpl::getTwistSetupTwistAxis(std::uint16_t twistIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65484)

<a id="sym-65302"></a>

## gs4::ReaderImpl::getTwistInputControlIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 209 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getTwistInputControlIndices(std::uint16_t twistIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65485)

<a id="sym-65303"></a>

## gs4::ReaderImpl::getTwistOutputJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 210 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getTwistOutputJointIndices(std::uint16_t twistIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65486)

<a id="sym-65304"></a>

## gs4::ReaderImpl::getTwistBlendWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 211 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getTwistBlendWeights(std::uint16_t twistIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65487)

<a id="sym-65305"></a>

## gs4::ReaderImpl::getSwingCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 212 · prototype

```
std::uint16_t gs4::ReaderImpl::getSwingCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65488)

<a id="sym-65306"></a>

## gs4::ReaderImpl::getSwingSetupTwistAxis

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 213 · prototype

```
TwistAxis gs4::ReaderImpl::getSwingSetupTwistAxis(std::uint16_t swingIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65489)

<a id="sym-65307"></a>

## gs4::ReaderImpl::getSwingInputControlIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 214 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getSwingInputControlIndices(std::uint16_t swingIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65490)

<a id="sym-65308"></a>

## gs4::ReaderImpl::getSwingOutputJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 215 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getSwingOutputJointIndices(std::uint16_t swingIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65491)

<a id="sym-65309"></a>

## gs4::ReaderImpl::getSwingBlendWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 216 · prototype

```
ConstArrayView<float> gs4::ReaderImpl::getSwingBlendWeights(std::uint16_t swingIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65492)

<a id="sym-65310"></a>

## gs4::ReaderImpl::getMLTypeCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 219 · prototype

```
std::uint16_t gs4::ReaderImpl::getMLTypeCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65494)

Комментарий исходника

```
MachineLearnedBehaviorExtReader methods
```

<a id="sym-65311"></a>

## gs4::ReaderImpl::getMLOperationSetCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 220 · prototype

```
std::uint16_t gs4::ReaderImpl::getMLOperationSetCount(std::uint16_t mlTypeIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65495)

<a id="sym-65312"></a>

## gs4::ReaderImpl::getMLOperationCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 221 · prototype

```
std::uint16_t gs4::ReaderImpl::getMLOperationCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65496)

<a id="sym-65313"></a>

## gs4::ReaderImpl::getMLOperationType

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 222 · prototype

```
MachineLearnedBehaviorOperationType gs4::ReaderImpl::getMLOperationType(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65497)

<a id="sym-65314"></a>

## gs4::ReaderImpl::getMLOperationParameters

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 225 · prototype

```
ConstArrayView<std::uint32_t> gs4::ReaderImpl::getMLOperationParameters(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65498)

<a id="sym-65315"></a>

## gs4::ReaderImpl::getMLOperationDependencyOperationSetIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 228 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getMLOperationDependencyOperationSetIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65499)

<a id="sym-65316"></a>

## gs4::ReaderImpl::getMLOperationDependencyOperationIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 231 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getMLOperationDependencyOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65500)

<a id="sym-65317"></a>

## gs4::ReaderImpl::getMLOperationIndexListCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 234 · prototype

```
std::uint16_t gs4::ReaderImpl::getMLOperationIndexListCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65501)

<a id="sym-65318"></a>

## gs4::ReaderImpl::getMLOperationIndicesForLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 235 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getMLOperationIndicesForLOD(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65502)

<a id="sym-65319"></a>

## gs4::ReaderImpl::getMLJointsInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 238 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getMLJointsInputIndices() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65503)

<a id="sym-65320"></a>

## gs4::ReaderImpl::getMLJointsOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 239 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getMLJointsOutputIndices() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65504)

<a id="sym-65321"></a>

## gs4::ReaderImpl::getMLJointsParameterKeys

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 240 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getMLJointsParameterKeys() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65505)

<a id="sym-65322"></a>

## gs4::ReaderImpl::getMLJointsParameterValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 241 · prototype

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getMLJointsParameterValues() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65506)

<a id="sym-65323"></a>

## gs4::ReaderImpl::isMLExtLoaded

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 247 · prototype

```
bool gs4::ReaderImpl::isMLExtLoaded() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65493)

<a id="sym-65324"></a>

## gs4::ReaderImpl::ReaderImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 255 · function

```
gs4::ReaderImpl::ReaderImpl(MemoryResource * memRes_)
```

AST · строки 255–258

```
255 Инициализирует — : BaseImpl{memRes_}, cache{memRes_}
257 Пустое тело функции.
```

<a id="sym-65325"></a>

## gs4::ReaderImpl::getFileFormatGeneration

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 269 · function

```
std::uint16_t gs4::ReaderImpl::getFileFormatGeneration() const
```

AST · строки 269–271

```
270 Возвращает dna.version.generation
```

<a id="sym-65326"></a>

## gs4::ReaderImpl::getFileFormatVersion

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 274 · function

```
std::uint16_t gs4::ReaderImpl::getFileFormatVersion() const
```

AST · строки 274–276

```
275 Возвращает dna.version.version
```

<a id="sym-65327"></a>

## gs4::ReaderImpl::getName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 279 · function

```
StringView gs4::ReaderImpl::getName() const
```

AST · строки 279–281

```
280 Возвращает {dna.descriptor.name.data(), dna.descriptor.name.size()}
```

<a id="sym-65328"></a>

## gs4::ReaderImpl::getArchetype

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 284 · function

```
Archetype gs4::ReaderImpl::getArchetype() const
```

AST · строки 284–286

```
285 Возвращает static_cast<Archetype>(dna.descriptor.archetype)
```

<a id="sym-65329"></a>

## gs4::ReaderImpl::getGender

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 289 · function

```
Gender gs4::ReaderImpl::getGender() const
```

AST · строки 289–291

```
290 Возвращает static_cast<Gender>(dna.descriptor.gender)
```

<a id="sym-65330"></a>

## gs4::ReaderImpl::getAge

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 294 · function

```
std::uint16_t gs4::ReaderImpl::getAge() const
```

AST · строки 294–296

```
295 Возвращает dna.descriptor.age
```

<a id="sym-65331"></a>

## gs4::ReaderImpl::getMetaDataCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 299 · function

```
std::uint32_t gs4::ReaderImpl::getMetaDataCount() const
```

AST · строки 299–301

```
300 Возвращает static_cast<std::uint32_t>(dna.descriptor.metadata.size())
```

<a id="sym-65332"></a>

## gs4::ReaderImpl::getMetaDataKey

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 304 · function

```
StringView gs4::ReaderImpl::getMetaDataKey(std::uint32_t index) const
```

AST · строки 304–310

```
305 Если (index < dna.descriptor.metadata.size())
306   Объявляет — const auto& key = std::get<0>(dna.descriptor.metadata[index]);
307   Возвращает {key.data(), key.size()}
309 Возвращает {}
```

<a id="sym-65333"></a>

## gs4::ReaderImpl::getMetaDataValue

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 313 · function

```
StringView gs4::ReaderImpl::getMetaDataValue(const char * key) const
```

AST · строки 313–321

```
314 Перебор — for (const auto& data : dna.descriptor.metadata)
315   Если (std::get<0>(data) == key)
316     Объявляет — const auto& value = std::get<1>(data);
317     Возвращает {value.data(), value.size()}
320 Возвращает {}
```

<a id="sym-65334"></a>

## gs4::ReaderImpl::getTranslationUnit

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 324 · function

```
TranslationUnit gs4::ReaderImpl::getTranslationUnit() const
```

AST · строки 324–326

```
325 Возвращает static_cast<TranslationUnit>(dna.descriptor.translationUnit)
```

<a id="sym-65335"></a>

## gs4::ReaderImpl::getRotationUnit

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 329 · function

```
RotationUnit gs4::ReaderImpl::getRotationUnit() const
```

AST · строки 329–331

```
330 Возвращает static_cast<RotationUnit>(dna.descriptor.rotationUnit)
```

<a id="sym-65336"></a>

## gs4::ReaderImpl::getCoordinateSystem

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 334 · function

```
CoordinateSystem gs4::ReaderImpl::getCoordinateSystem() const
```

AST · строки 334–338

```
335 Возвращает {static_cast<Direction>(dna.descriptor.coordinateSystem.xAxis), static_cast<Direction>(dna.descriptor.coordinateSystem.yAxis), static_cast<Direction>(dna.descriptor.coordinateSystem.zAxis)}
```

<a id="sym-65337"></a>

## gs4::ReaderImpl::getRotationSequence

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 341 · function

```
RotationSequence gs4::ReaderImpl::getRotationSequence() const
```

AST · строки 341–343

```
342 Возвращает dna.descriptorExt.rotationSequence
```

<a id="sym-65338"></a>

## gs4::ReaderImpl::getRotationSign

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 346 · function

```
RotationSign gs4::ReaderImpl::getRotationSign() const
```

AST · строки 346–348

```
347 Возвращает dna.descriptorExt.rotationSign
```

<a id="sym-65339"></a>

## gs4::ReaderImpl::getFaceWindingOrder

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 351 · function

```
FaceWindingOrder gs4::ReaderImpl::getFaceWindingOrder() const
```

AST · строки 351–353

```
352 Возвращает dna.descriptorExt.faceWindingOrder
```

<a id="sym-65340"></a>

## gs4::ReaderImpl::getLODCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 356 · function

```
std::uint16_t gs4::ReaderImpl::getLODCount() const
```

AST · строки 356–358

```
357 Возвращает dna.descriptor.lodCount
```

<a id="sym-65341"></a>

## gs4::ReaderImpl::getDBMaxLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 361 · function

```
std::uint16_t gs4::ReaderImpl::getDBMaxLOD() const
```

AST · строки 361–363

```
362 Возвращает dna.descriptor.maxLOD
```

<a id="sym-65342"></a>

## gs4::ReaderImpl::getDBComplexity

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 366 · function

```
StringView gs4::ReaderImpl::getDBComplexity() const
```

AST · строки 366–368

```
367 Возвращает {dna.descriptor.complexity.data(), dna.descriptor.complexity.size()}
```

<a id="sym-65343"></a>

## gs4::ReaderImpl::getDBName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 371 · function

```
StringView gs4::ReaderImpl::getDBName() const
```

AST · строки 371–373

```
372 Возвращает {dna.descriptor.dbName.data(), dna.descriptor.dbName.size()}
```

<a id="sym-65344"></a>

## gs4::ReaderImpl::getGUIControlCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 376 · function

```
std::uint16_t gs4::ReaderImpl::getGUIControlCount() const
```

AST · строки 376–378

```
377 Возвращает static_cast<std::uint16_t>(dna.definition.guiControlNames.size())
```

<a id="sym-65345"></a>

## gs4::ReaderImpl::getGUIControlName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 381 · function

```
StringView gs4::ReaderImpl::getGUIControlName(std::uint16_t index) const
```

AST · строки 381–387

```
382 Если (index < dna.definition.guiControlNames.size())
383   Объявляет — const auto& guiControlName = dna.definition.guiControlNames[index];
384   Возвращает {guiControlName.data(), guiControlName.size()}
386 Возвращает {}
```

<a id="sym-65346"></a>

## gs4::ReaderImpl::getRawControlCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 390 · function

```
std::uint16_t gs4::ReaderImpl::getRawControlCount() const
```

AST · строки 390–392

```
391 Возвращает static_cast<std::uint16_t>(dna.definition.rawControlNames.size())
```

<a id="sym-65347"></a>

## gs4::ReaderImpl::getRawControlName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 395 · function

```
StringView gs4::ReaderImpl::getRawControlName(std::uint16_t index) const
```

AST · строки 395–401

```
396 Если (index < dna.definition.rawControlNames.size())
397   Объявляет — const auto& rawControlName = dna.definition.rawControlNames[index];
398   Возвращает {rawControlName.data(), rawControlName.size()}
400 Возвращает {}
```

<a id="sym-65348"></a>

## gs4::ReaderImpl::getJointCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 404 · function

```
std::uint16_t gs4::ReaderImpl::getJointCount() const
```

AST · строки 404–406

```
405 Возвращает static_cast<std::uint16_t>(dna.definition.jointNames.size())
```

<a id="sym-65349"></a>

## gs4::ReaderImpl::getJointName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 409 · function

```
StringView gs4::ReaderImpl::getJointName(std::uint16_t index) const
```

AST · строки 409–415

```
410 Если (index < dna.definition.jointNames.size())
411   Объявляет — const auto& jointName = dna.definition.jointNames[index];
412   Возвращает {jointName.data(), jointName.size()}
414 Возвращает {}
```

<a id="sym-65350"></a>

## gs4::ReaderImpl::getJointIndexListCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 418 · function

```
std::uint16_t gs4::ReaderImpl::getJointIndexListCount() const
```

Возвращает результат dna.definition.lodJointMapping.getIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–420

```
419 Возвращает dna.definition.lodJointMapping.getIndexListCount()
```

<a id="sym-65351"></a>

## gs4::ReaderImpl::getJointIndicesForLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 423 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getJointIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат dna.definition.lodJointMapping.getIndices с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–425

```
424 Возвращает dna.definition.lodJointMapping.getIndices(lod)
```

<a id="sym-65352"></a>

## gs4::ReaderImpl::getJointParentIndex

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 428 · function

```
std::uint16_t gs4::ReaderImpl::getJointParentIndex(std::uint16_t index) const
```

AST · строки 428–433

```
429 Если (index < dna.definition.jointHierarchy.size())
430   Возвращает dna.definition.jointHierarchy[index]
432 Возвращает std::numeric_limits<std::uint16_t>::max()
```

<a id="sym-65353"></a>

## gs4::ReaderImpl::getBlendShapeChannelCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 436 · function

```
std::uint16_t gs4::ReaderImpl::getBlendShapeChannelCount() const
```

AST · строки 436–438

```
437 Возвращает static_cast<std::uint16_t>(dna.definition.blendShapeChannelNames.size())
```

<a id="sym-65354"></a>

## gs4::ReaderImpl::getBlendShapeChannelName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 441 · function

```
StringView gs4::ReaderImpl::getBlendShapeChannelName(std::uint16_t index) const
```

AST · строки 441–447

```
442 Если (index < dna.definition.blendShapeChannelNames.size())
443   Объявляет — const auto& blendShapeName = dna.definition.blendShapeChannelNames[index];
444   Возвращает {blendShapeName.data(), blendShapeName.size()}
446 Возвращает {}
```

<a id="sym-65355"></a>

## gs4::ReaderImpl::getBlendShapeChannelIndexListCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 450 · function

```
std::uint16_t gs4::ReaderImpl::getBlendShapeChannelIndexListCount() const
```

Возвращает результат dna.definition.lodBlendShapeMapping.getIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–452

```
451 Возвращает dna.definition.lodBlendShapeMapping.getIndexListCount()
```

<a id="sym-65356"></a>

## gs4::ReaderImpl::getBlendShapeChannelIndicesForLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 455 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getBlendShapeChannelIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат dna.definition.lodBlendShapeMapping.getIndices с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–457

```
456 Возвращает dna.definition.lodBlendShapeMapping.getIndices(lod)
```

<a id="sym-65357"></a>

## gs4::ReaderImpl::getAnimatedMapCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 460 · function

```
std::uint16_t gs4::ReaderImpl::getAnimatedMapCount() const
```

AST · строки 460–462

```
461 Возвращает static_cast<std::uint16_t>(dna.definition.animatedMapNames.size())
```

<a id="sym-65358"></a>

## gs4::ReaderImpl::getAnimatedMapName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 465 · function

```
StringView gs4::ReaderImpl::getAnimatedMapName(std::uint16_t index) const
```

AST · строки 465–471

```
466 Если (index < dna.definition.animatedMapNames.size())
467   Объявляет — const auto& animatedMapName = dna.definition.animatedMapNames[index];
468   Возвращает {animatedMapName.data(), animatedMapName.size()}
470 Возвращает {}
```

<a id="sym-65359"></a>

## gs4::ReaderImpl::getAnimatedMapIndexListCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 474 · function

```
std::uint16_t gs4::ReaderImpl::getAnimatedMapIndexListCount() const
```

Возвращает результат dna.definition.lodAnimatedMapMapping.getIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–476

```
475 Возвращает dna.definition.lodAnimatedMapMapping.getIndexListCount()
```

<a id="sym-65360"></a>

## gs4::ReaderImpl::getAnimatedMapIndicesForLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 479 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getAnimatedMapIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат dna.definition.lodAnimatedMapMapping.getIndices с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–481

```
480 Возвращает dna.definition.lodAnimatedMapMapping.getIndices(lod)
```

<a id="sym-65361"></a>

## gs4::ReaderImpl::getMeshCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 484 · function

```
std::uint16_t gs4::ReaderImpl::getMeshCount() const
```

AST · строки 484–486

```
485 Возвращает static_cast<std::uint16_t>(dna.definition.meshNames.size())
```

<a id="sym-65362"></a>

## gs4::ReaderImpl::getMeshName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 489 · function

```
StringView gs4::ReaderImpl::getMeshName(std::uint16_t index) const
```

AST · строки 489–495

```
490 Если (index < dna.definition.meshNames.size())
491   Объявляет — const auto& meshName = dna.definition.meshNames[index];
492   Возвращает {meshName.data(), meshName.size()}
494 Возвращает {}
```

<a id="sym-65363"></a>

## gs4::ReaderImpl::getMeshIndexListCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 498 · function

```
std::uint16_t gs4::ReaderImpl::getMeshIndexListCount() const
```

Возвращает результат dna.definition.lodMeshMapping.getIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–500

```
499 Возвращает dna.definition.lodMeshMapping.getIndexListCount()
```

<a id="sym-65364"></a>

## gs4::ReaderImpl::getMeshIndicesForLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 503 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getMeshIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат dna.definition.lodMeshMapping.getIndices с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–505

```
504 Возвращает dna.definition.lodMeshMapping.getIndices(lod)
```

<a id="sym-65365"></a>

## gs4::ReaderImpl::getMeshBlendShapeChannelMappingCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 508 · function

```
std::uint16_t gs4::ReaderImpl::getMeshBlendShapeChannelMappingCount() const
```

AST · строки 508–510

```
509 Возвращает static_cast<std::uint16_t>(dna.definition.meshBlendShapeChannelMapping.size())
```

<a id="sym-65366"></a>

## gs4::ReaderImpl::getMeshBlendShapeChannelMapping

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 513 · function

```
MeshBlendShapeChannelMapping gs4::ReaderImpl::getMeshBlendShapeChannelMapping(std::uint16_t index) const
```

AST · строки 513–516

```
514 Объявляет — const auto mapping = dna.definition.meshBlendShapeChannelMapping.get(index);
515 Возвращает {mapping.from, mapping.to}
```

<a id="sym-65367"></a>

## gs4::ReaderImpl::getMeshBlendShapeChannelMappingIndicesForLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 520 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getMeshBlendShapeChannelMappingIndicesForLOD(std::uint16_t lod) const
```

AST · строки 520–525

```
521 Если (cache.meshBlendShapeMappingIndices.getLODCount() == static_cast<std::uint16_t>(0))
522   Вызывает cache.populateMeshBlendShapeMappingIndices(this)
524 Возвращает cache.meshBlendShapeMappingIndices.getIndices(lod)
```

<a id="sym-65368"></a>

## gs4::ReaderImpl::getNeutralJointTranslation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 528 · function

```
Vector3 gs4::ReaderImpl::getNeutralJointTranslation(std::uint16_t index) const
```

AST · строки 528–534

```
529 Объявляет — const auto& translations = dna.definition.neutralJointTranslations;
530 Если (index < translations.xs.size())
531   Возвращает {translations.xs[index], translations.ys[index], translations.zs[index]}
533 Возвращает {}
```

<a id="sym-65369"></a>

## gs4::ReaderImpl::getNeutralJointTranslationXs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 537 · function

```
ConstArrayView<float> gs4::ReaderImpl::getNeutralJointTranslationXs() const
```

AST · строки 537–540

```
538 Объявляет — const auto& xs = dna.definition.neutralJointTranslations.xs;
539 Возвращает {xs.data(), xs.size()}
```

<a id="sym-65370"></a>

## gs4::ReaderImpl::getNeutralJointTranslationYs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 543 · function

```
ConstArrayView<float> gs4::ReaderImpl::getNeutralJointTranslationYs() const
```

AST · строки 543–546

```
544 Объявляет — const auto& ys = dna.definition.neutralJointTranslations.ys;
545 Возвращает {ys.data(), ys.size()}
```

<a id="sym-65371"></a>

## gs4::ReaderImpl::getNeutralJointTranslationZs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 549 · function

```
ConstArrayView<float> gs4::ReaderImpl::getNeutralJointTranslationZs() const
```

AST · строки 549–552

```
550 Объявляет — const auto& zs = dna.definition.neutralJointTranslations.zs;
551 Возвращает {zs.data(), zs.size()}
```

<a id="sym-65372"></a>

## gs4::ReaderImpl::getNeutralJointRotation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 555 · function

```
Vector3 gs4::ReaderImpl::getNeutralJointRotation(std::uint16_t index) const
```

AST · строки 555–561

```
556 Объявляет — const auto& rotations = dna.definition.neutralJointRotations;
557 Если (index < rotations.size())
558   Возвращает {rotations.xs[index], rotations.ys[index], rotations.zs[index]}
560 Возвращает {}
```

<a id="sym-65373"></a>

## gs4::ReaderImpl::getNeutralJointRotationXs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 564 · function

```
ConstArrayView<float> gs4::ReaderImpl::getNeutralJointRotationXs() const
```

AST · строки 564–567

```
565 Объявляет — const auto& xs = dna.definition.neutralJointRotations.xs;
566 Возвращает {xs.data(), xs.size()}
```

<a id="sym-65374"></a>

## gs4::ReaderImpl::getNeutralJointRotationYs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 570 · function

```
ConstArrayView<float> gs4::ReaderImpl::getNeutralJointRotationYs() const
```

AST · строки 570–573

```
571 Объявляет — const auto& ys = dna.definition.neutralJointRotations.ys;
572 Возвращает {ys.data(), ys.size()}
```

<a id="sym-65375"></a>

## gs4::ReaderImpl::getNeutralJointRotationZs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 576 · function

```
ConstArrayView<float> gs4::ReaderImpl::getNeutralJointRotationZs() const
```

AST · строки 576–579

```
577 Объявляет — const auto& zs = dna.definition.neutralJointRotations.zs;
578 Возвращает {zs.data(), zs.size()}
```

<a id="sym-65376"></a>

## gs4::ReaderImpl::getGUIToRawInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 582 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getGUIToRawInputIndices() const
```

AST · строки 582–585

```
583 Объявляет — const auto& inputIndices = dna.behavior.controls.conditionals.inputIndices;
584 Возвращает {inputIndices.data(), inputIndices.size()}
```

<a id="sym-65377"></a>

## gs4::ReaderImpl::getGUIToRawOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 588 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getGUIToRawOutputIndices() const
```

AST · строки 588–591

```
589 Объявляет — const auto& outputIndices = dna.behavior.controls.conditionals.outputIndices;
590 Возвращает {outputIndices.data(), outputIndices.size()}
```

<a id="sym-65378"></a>

## gs4::ReaderImpl::getGUIToRawFromValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 594 · function

```
ConstArrayView<float> gs4::ReaderImpl::getGUIToRawFromValues() const
```

AST · строки 594–597

```
595 Объявляет — const auto& fromValues = dna.behavior.controls.conditionals.fromValues;
596 Возвращает {fromValues.data(), fromValues.size()}
```

<a id="sym-65379"></a>

## gs4::ReaderImpl::getGUIToRawToValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 600 · function

```
ConstArrayView<float> gs4::ReaderImpl::getGUIToRawToValues() const
```

AST · строки 600–603

```
601 Объявляет — const auto& toValues = dna.behavior.controls.conditionals.toValues;
602 Возвращает {toValues.data(), toValues.size()}
```

<a id="sym-65380"></a>

## gs4::ReaderImpl::getGUIToRawSlopeValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 606 · function

```
ConstArrayView<float> gs4::ReaderImpl::getGUIToRawSlopeValues() const
```

AST · строки 606–609

```
607 Объявляет — const auto& slopeValues = dna.behavior.controls.conditionals.slopeValues;
608 Возвращает {slopeValues.data(), slopeValues.size()}
```

<a id="sym-65381"></a>

## gs4::ReaderImpl::getGUIToRawCutValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 612 · function

```
ConstArrayView<float> gs4::ReaderImpl::getGUIToRawCutValues() const
```

AST · строки 612–615

```
613 Объявляет — const auto& cutValues = dna.behavior.controls.conditionals.cutValues;
614 Возвращает {cutValues.data(), cutValues.size()}
```

<a id="sym-65382"></a>

## gs4::ReaderImpl::getPSDCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 618 · function

```
std::uint16_t gs4::ReaderImpl::getPSDCount() const
```

AST · строки 618–620

```
619 Возвращает dna.behavior.controls.psdCount
```

<a id="sym-65383"></a>

## gs4::ReaderImpl::getPSDRowIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 623 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getPSDRowIndices() const
```

AST · строки 623–626

```
624 Объявляет — const auto& rows = dna.behavior.controls.psds.rows;
625 Возвращает {rows.data(), rows.size()}
```

<a id="sym-65384"></a>

## gs4::ReaderImpl::getPSDColumnIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 629 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getPSDColumnIndices() const
```

AST · строки 629–632

```
630 Объявляет — const auto& columns = dna.behavior.controls.psds.columns;
631 Возвращает {columns.data(), columns.size()}
```

<a id="sym-65385"></a>

## gs4::ReaderImpl::getPSDValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 635 · function

```
ConstArrayView<float> gs4::ReaderImpl::getPSDValues() const
```

AST · строки 635–638

```
636 Объявляет — const auto& values = dna.behavior.controls.psds.values;
637 Возвращает {values.data(), values.size()}
```

<a id="sym-65386"></a>

## gs4::ReaderImpl::getJointRowCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 641 · function

```
std::uint16_t gs4::ReaderImpl::getJointRowCount() const
```

AST · строки 641–643

```
642 Возвращает dna.behavior.joints.rowCount
```

<a id="sym-65387"></a>

## gs4::ReaderImpl::getJointColumnCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 646 · function

```
std::uint16_t gs4::ReaderImpl::getJointColumnCount() const
```

AST · строки 646–648

```
647 Возвращает dna.behavior.joints.colCount
```

<a id="sym-65388"></a>

## gs4::ReaderImpl::getJointVariableAttributeIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 651 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getJointVariableAttributeIndices(std::uint16_t lod) const
```

AST · строки 651–656

```
652 Если (cache.jointVariableAttributeIndices.getLODCount() == static_cast<std::uint16_t>(0))
653   Вызывает cache.populateJointVariableAttributeIndices(this)
655 Возвращает cache.jointVariableAttributeIndices.getIndices(lod)
```

<a id="sym-65389"></a>

## gs4::ReaderImpl::getJointGroupCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 659 · function

```
std::uint16_t gs4::ReaderImpl::getJointGroupCount() const
```

AST · строки 659–661

```
660 Возвращает static_cast<std::uint16_t>(dna.behavior.joints.jointGroups.size())
```

<a id="sym-65390"></a>

## gs4::ReaderImpl::getJointGroupLODs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 664 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getJointGroupLODs(std::uint16_t jointGroupIndex) const
```

AST · строки 664–670

```
665 Если (jointGroupIndex < dna.behavior.joints.jointGroups.size())
666   Объявляет — const auto& lods = dna.behavior.joints.jointGroups[jointGroupIndex].lods;
667   Возвращает {lods.data(), lods.size()}
669 Возвращает {}
```

<a id="sym-65391"></a>

## gs4::ReaderImpl::getJointGroupInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 673 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getJointGroupInputIndices(std::uint16_t jointGroupIndex) const
```

AST · строки 673–679

```
674 Если (jointGroupIndex < dna.behavior.joints.jointGroups.size())
675   Объявляет — const auto& inputIndices = dna.behavior.joints.jointGroups[jointGroupIndex].inputIndices;
676   Возвращает {inputIndices.data(), inputIndices.size()}
678 Возвращает {}
```

<a id="sym-65392"></a>

## gs4::ReaderImpl::getJointGroupOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 682 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getJointGroupOutputIndices(std::uint16_t jointGroupIndex) const
```

AST · строки 682–688

```
683 Если (jointGroupIndex < dna.behavior.joints.jointGroups.size())
684   Объявляет — const auto& outputIndices = dna.behavior.joints.jointGroups[jointGroupIndex].outputIndices;
685   Возвращает {outputIndices.data(), outputIndices.size()}
687 Возвращает {}
```

<a id="sym-65393"></a>

## gs4::ReaderImpl::getJointGroupValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 691 · function

```
ConstArrayView<float> gs4::ReaderImpl::getJointGroupValues(std::uint16_t jointGroupIndex) const
```

AST · строки 691–697

```
692 Если (jointGroupIndex < dna.behavior.joints.jointGroups.size())
693   Объявляет — const auto& values = dna.behavior.joints.jointGroups[jointGroupIndex].values;
694   Возвращает {values.data(), values.size()}
696 Возвращает {}
```

<a id="sym-65394"></a>

## gs4::ReaderImpl::getJointGroupJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 700 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getJointGroupJointIndices(std::uint16_t jointGroupIndex) const
```

AST · строки 700–706

```
701 Если (jointGroupIndex < dna.behavior.joints.jointGroups.size())
702   Объявляет — const auto& jointIndices = dna.behavior.joints.jointGroups[jointGroupIndex].jointIndices;
703   Возвращает {jointIndices.data(), jointIndices.size()}
705 Возвращает {}
```

<a id="sym-65395"></a>

## gs4::ReaderImpl::getBlendShapeChannelLODs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 709 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getBlendShapeChannelLODs() const
```

AST · строки 709–712

```
710 Объявляет — const auto& lods = dna.behavior.blendShapeChannels.lods;
711 Возвращает {lods.data(), lods.size()}
```

<a id="sym-65396"></a>

## gs4::ReaderImpl::getBlendShapeChannelInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 715 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getBlendShapeChannelInputIndices() const
```

AST · строки 715–718

```
716 Объявляет — const auto& inputIndices = dna.behavior.blendShapeChannels.inputIndices;
717 Возвращает {inputIndices.data(), inputIndices.size()}
```

<a id="sym-65397"></a>

## gs4::ReaderImpl::getBlendShapeChannelOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 721 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getBlendShapeChannelOutputIndices() const
```

AST · строки 721–724

```
722 Объявляет — const auto& outputIndices = dna.behavior.blendShapeChannels.outputIndices;
723 Возвращает {outputIndices.data(), outputIndices.size()}
```

<a id="sym-65398"></a>

## gs4::ReaderImpl::getAnimatedMapLODs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 727 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getAnimatedMapLODs() const
```

AST · строки 727–730

```
728 Объявляет — const auto& lods = dna.behavior.animatedMaps.lods;
729 Возвращает {lods.data(), lods.size()}
```

<a id="sym-65399"></a>

## gs4::ReaderImpl::getAnimatedMapInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 733 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getAnimatedMapInputIndices() const
```

AST · строки 733–736

```
734 Объявляет — const auto& inputIndices = dna.behavior.animatedMaps.conditionals.inputIndices;
735 Возвращает {inputIndices.data(), inputIndices.size()}
```

<a id="sym-65400"></a>

## gs4::ReaderImpl::getAnimatedMapOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 739 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getAnimatedMapOutputIndices() const
```

AST · строки 739–742

```
740 Объявляет — const auto& outputIndices = dna.behavior.animatedMaps.conditionals.outputIndices;
741 Возвращает {outputIndices.data(), outputIndices.size()}
```

<a id="sym-65401"></a>

## gs4::ReaderImpl::getAnimatedMapFromValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 745 · function

```
ConstArrayView<float> gs4::ReaderImpl::getAnimatedMapFromValues() const
```

AST · строки 745–748

```
746 Объявляет — const auto& fromValues = dna.behavior.animatedMaps.conditionals.fromValues;
747 Возвращает {fromValues.data(), fromValues.size()}
```

<a id="sym-65402"></a>

## gs4::ReaderImpl::getAnimatedMapToValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 751 · function

```
ConstArrayView<float> gs4::ReaderImpl::getAnimatedMapToValues() const
```

AST · строки 751–754

```
752 Объявляет — const auto& toValues = dna.behavior.animatedMaps.conditionals.toValues;
753 Возвращает {toValues.data(), toValues.size()}
```

<a id="sym-65403"></a>

## gs4::ReaderImpl::getAnimatedMapSlopeValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 757 · function

```
ConstArrayView<float> gs4::ReaderImpl::getAnimatedMapSlopeValues() const
```

AST · строки 757–760

```
758 Объявляет — const auto& slopeValues = dna.behavior.animatedMaps.conditionals.slopeValues;
759 Возвращает {slopeValues.data(), slopeValues.size()}
```

<a id="sym-65404"></a>

## gs4::ReaderImpl::getAnimatedMapCutValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 763 · function

```
ConstArrayView<float> gs4::ReaderImpl::getAnimatedMapCutValues() const
```

AST · строки 763–766

```
764 Объявляет — const auto& cutValues = dna.behavior.animatedMaps.conditionals.cutValues;
765 Возвращает {cutValues.data(), cutValues.size()}
```

<a id="sym-65405"></a>

## gs4::ReaderImpl::getVertexPositionCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 769 · function

```
std::uint32_t gs4::ReaderImpl::getVertexPositionCount(std::uint16_t meshIndex) const
```

AST · строки 769–774

```
770 Если (meshIndex < dna.geometry.meshes.size())
771   Возвращает static_cast<std::uint32_t>(dna.geometry.meshes[meshIndex].positions.xs.size())
773 Возвращает 0u
```

<a id="sym-65406"></a>

## gs4::ReaderImpl::getVertexPosition

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 777 · function

```
Position gs4::ReaderImpl::getVertexPosition(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

AST · строки 777–785

```
778 Если (meshIndex < dna.geometry.meshes.size())
779   Объявляет — const auto& positions = dna.geometry.meshes[meshIndex].positions;
780   Если (vertexIndex < positions.size())
781     Возвращает {positions.xs[vertexIndex], positions.ys[vertexIndex], positions.zs[vertexIndex]}
784 Возвращает {}
```

<a id="sym-65407"></a>

## gs4::ReaderImpl::getVertexPositionXs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 788 · function

```
ConstArrayView<float> gs4::ReaderImpl::getVertexPositionXs(std::uint16_t meshIndex) const
```

AST · строки 788–794

```
789 Если (meshIndex < dna.geometry.meshes.size())
790   Объявляет — const auto& xPositions = dna.geometry.meshes[meshIndex].positions.xs;
791   Возвращает {xPositions.data(), xPositions.size()}
793 Возвращает {}
```

<a id="sym-65408"></a>

## gs4::ReaderImpl::getVertexPositionYs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 797 · function

```
ConstArrayView<float> gs4::ReaderImpl::getVertexPositionYs(std::uint16_t meshIndex) const
```

AST · строки 797–803

```
798 Если (meshIndex < dna.geometry.meshes.size())
799   Объявляет — const auto& yPositions = dna.geometry.meshes[meshIndex].positions.ys;
800   Возвращает {yPositions.data(), yPositions.size()}
802 Возвращает {}
```

<a id="sym-65409"></a>

## gs4::ReaderImpl::getVertexPositionZs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 806 · function

```
ConstArrayView<float> gs4::ReaderImpl::getVertexPositionZs(std::uint16_t meshIndex) const
```

AST · строки 806–812

```
807 Если (meshIndex < dna.geometry.meshes.size())
808   Объявляет — const auto& zPositions = dna.geometry.meshes[meshIndex].positions.zs;
809   Возвращает {zPositions.data(), zPositions.size()}
811 Возвращает {}
```

<a id="sym-65410"></a>

## gs4::ReaderImpl::getVertexTextureCoordinateCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 815 · function

```
std::uint32_t gs4::ReaderImpl::getVertexTextureCoordinateCount(std::uint16_t meshIndex) const
```

AST · строки 815–820

```
816 Если (meshIndex < dna.geometry.meshes.size())
817   Возвращает static_cast<std::uint32_t>(dna.geometry.meshes[meshIndex].textureCoordinates.us.size())
819 Возвращает 0u
```

<a id="sym-65411"></a>

## gs4::ReaderImpl::getVertexTextureCoordinate

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 823 · function

```
TextureCoordinate gs4::ReaderImpl::getVertexTextureCoordinate(std::uint16_t meshIndex,std::uint32_t textureCoordinateIndex) const
```

AST · строки 823–832

```
825 Если (meshIndex < dna.geometry.meshes.size())
826   Объявляет — const auto& textureCoordinates = dna.geometry.meshes[meshIndex].textureCoordinates;
827   Если (textureCoordinateIndex < textureCoordinates.size())
828     Возвращает {textureCoordinates.us[textureCoordinateIndex], textureCoordinates.vs[textureCoordinateIndex]}
831 Возвращает {}
```

<a id="sym-65412"></a>

## gs4::ReaderImpl::getVertexTextureCoordinateUs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 835 · function

```
ConstArrayView<float> gs4::ReaderImpl::getVertexTextureCoordinateUs(std::uint16_t meshIndex) const
```

AST · строки 835–840

```
836 Если (meshIndex < dna.geometry.meshes.size())
837   Возвращает dna.geometry.meshes[meshIndex].textureCoordinates.us
839 Возвращает {}
```

<a id="sym-65413"></a>

## gs4::ReaderImpl::getVertexTextureCoordinateVs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 843 · function

```
ConstArrayView<float> gs4::ReaderImpl::getVertexTextureCoordinateVs(std::uint16_t meshIndex) const
```

AST · строки 843–848

```
844 Если (meshIndex < dna.geometry.meshes.size())
845   Возвращает dna.geometry.meshes[meshIndex].textureCoordinates.vs
847 Возвращает {}
```

<a id="sym-65414"></a>

## gs4::ReaderImpl::getVertexNormalCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 851 · function

```
std::uint32_t gs4::ReaderImpl::getVertexNormalCount(std::uint16_t meshIndex) const
```

AST · строки 851–856

```
852 Если (meshIndex < dna.geometry.meshes.size())
853   Возвращает static_cast<std::uint32_t>(dna.geometry.meshes[meshIndex].normals.xs.size())
855 Возвращает 0u
```

<a id="sym-65415"></a>

## gs4::ReaderImpl::getVertexNormal

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 859 · function

```
Normal gs4::ReaderImpl::getVertexNormal(std::uint16_t meshIndex,std::uint32_t normalIndex) const
```

AST · строки 859–867

```
860 Если (meshIndex < dna.geometry.meshes.size())
861   Объявляет — const auto& normals = dna.geometry.meshes[meshIndex].normals;
862   Если (normalIndex < normals.size())
863     Возвращает {normals.xs[normalIndex], normals.ys[normalIndex], normals.zs[normalIndex]}
866 Возвращает {}
```

<a id="sym-65416"></a>

## gs4::ReaderImpl::getVertexNormalXs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 870 · function

```
ConstArrayView<float> gs4::ReaderImpl::getVertexNormalXs(std::uint16_t meshIndex) const
```

AST · строки 870–876

```
871 Если (meshIndex < dna.geometry.meshes.size())
872   Объявляет — const auto& xNormals = dna.geometry.meshes[meshIndex].normals.xs;
873   Возвращает {xNormals.data(), xNormals.size()}
875 Возвращает {}
```

<a id="sym-65417"></a>

## gs4::ReaderImpl::getVertexNormalYs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 879 · function

```
ConstArrayView<float> gs4::ReaderImpl::getVertexNormalYs(std::uint16_t meshIndex) const
```

AST · строки 879–885

```
880 Если (meshIndex < dna.geometry.meshes.size())
881   Объявляет — const auto& yNormals = dna.geometry.meshes[meshIndex].normals.ys;
882   Возвращает {yNormals.data(), yNormals.size()}
884 Возвращает {}
```

<a id="sym-65418"></a>

## gs4::ReaderImpl::getVertexNormalZs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 888 · function

```
ConstArrayView<float> gs4::ReaderImpl::getVertexNormalZs(std::uint16_t meshIndex) const
```

AST · строки 888–894

```
889 Если (meshIndex < dna.geometry.meshes.size())
890   Объявляет — const auto& zNormals = dna.geometry.meshes[meshIndex].normals.zs;
891   Возвращает {zNormals.data(), zNormals.size()}
893 Возвращает {}
```

<a id="sym-65419"></a>

## gs4::ReaderImpl::getFaceCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 897 · function

```
std::uint32_t gs4::ReaderImpl::getFaceCount(std::uint16_t meshIndex) const
```

AST · строки 897–902

```
898 Если (meshIndex < dna.geometry.meshes.size())
899   Возвращает static_cast<std::uint32_t>(dna.geometry.meshes[meshIndex].faces.size())
901 Возвращает 0u
```

<a id="sym-65420"></a>

## gs4::ReaderImpl::getFaceVertexLayoutIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 905 · function

```
ConstArrayView<std::uint32_t> gs4::ReaderImpl::getFaceVertexLayoutIndices(std::uint16_t meshIndex,std::uint32_t faceIndex) const
```

AST · строки 905–913

```
907 Объявляет — const auto& meshes = dna.geometry.meshes;
908 Если ((meshIndex < meshes.size()) && (faceIndex < meshes[meshIndex].faces.size()))
909   Объявляет — const auto& layoutIndices = meshes[meshIndex].faces[faceIndex].layoutIndices;
910   Возвращает {layoutIndices.data(), layoutIndices.size()}
912 Возвращает {}
```

<a id="sym-65421"></a>

## gs4::ReaderImpl::getVertexLayoutCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 916 · function

```
std::uint32_t gs4::ReaderImpl::getVertexLayoutCount(std::uint16_t meshIndex) const
```

AST · строки 916–921

```
917 Если (meshIndex < dna.geometry.meshes.size())
918   Возвращает static_cast<std::uint32_t>(dna.geometry.meshes[meshIndex].layouts.positions.size())
920 Возвращает 0u
```

<a id="sym-65422"></a>

## gs4::ReaderImpl::getVertexLayout

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 924 · function

```
VertexLayout gs4::ReaderImpl::getVertexLayout(std::uint16_t meshIndex,std::uint32_t layoutIndex) const
```

AST · строки 924–932

```
925 Если (meshIndex < dna.geometry.meshes.size())
926   Объявляет — const auto& layouts = dna.geometry.meshes[meshIndex].layouts;
927   Если (layoutIndex < layouts.size())
928     Возвращает {layouts.positions[layoutIndex], layouts.textureCoordinates[layoutIndex], layouts.normals[layoutIndex]}
931 Возвращает {}
```

<a id="sym-65423"></a>

## gs4::ReaderImpl::getVertexLayoutPositionIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 935 · function

```
ConstArrayView<std::uint32_t> gs4::ReaderImpl::getVertexLayoutPositionIndices(std::uint16_t meshIndex) const
```

AST · строки 935–941

```
936 Если (meshIndex < dna.geometry.meshes.size())
937   Объявляет — const auto& positions = dna.geometry.meshes[meshIndex].layouts.positions;
938   Возвращает {positions.data(), positions.size()}
940 Возвращает {}
```

<a id="sym-65424"></a>

## gs4::ReaderImpl::getVertexLayoutTextureCoordinateIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 945 · function

```
ConstArrayView<std::uint32_t> gs4::ReaderImpl::getVertexLayoutTextureCoordinateIndices(std::uint16_t meshIndex) const
```

AST · строки 945–951

```
946 Если (meshIndex < dna.geometry.meshes.size())
947   Объявляет — const auto& textureCoordinated = dna.geometry.meshes[meshIndex].layouts.textureCoordinates;
948   Возвращает {textureCoordinated.data(), textureCoordinated.size()}
950 Возвращает {}
```

<a id="sym-65425"></a>

## gs4::ReaderImpl::getVertexLayoutNormalIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 954 · function

```
ConstArrayView<std::uint32_t> gs4::ReaderImpl::getVertexLayoutNormalIndices(std::uint16_t meshIndex) const
```

AST · строки 954–960

```
955 Если (meshIndex < dna.geometry.meshes.size())
956   Объявляет — const auto& normals = dna.geometry.meshes[meshIndex].layouts.normals;
957   Возвращает {normals.data(), normals.size()}
959 Возвращает {}
```

<a id="sym-65426"></a>

## gs4::ReaderImpl::getMaximumInfluencePerVertex

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 963 · function

```
std::uint16_t gs4::ReaderImpl::getMaximumInfluencePerVertex(std::uint16_t meshIndex) const
```

AST · строки 963–968

```
964 Если (meshIndex < dna.geometry.meshes.size())
965   Возвращает dna.geometry.meshes[meshIndex].maximumInfluencePerVertex
967 Возвращает {}
```

<a id="sym-65427"></a>

## gs4::ReaderImpl::getSkinWeightsCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 971 · function

```
std::uint32_t gs4::ReaderImpl::getSkinWeightsCount(std::uint16_t meshIndex) const
```

AST · строки 971–977

```
972 Объявляет — const auto& meshes = dna.geometry.meshes;
973 Если (meshIndex < meshes.size())
974   Возвращает static_cast<std::uint32_t>(meshes[meshIndex].skinWeights.size())
976 Возвращает {}
```

<a id="sym-65428"></a>

## gs4::ReaderImpl::getSkinWeightsValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 980 · function

```
ConstArrayView<float> gs4::ReaderImpl::getSkinWeightsValues(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

AST · строки 980–988

```
982 Объявляет — const auto& meshes = dna.geometry.meshes;
983 Если ((meshIndex < meshes.size()) && (vertexIndex < meshes[meshIndex].skinWeights.size()))
984   Объявляет — const auto& weights = meshes[meshIndex].skinWeights[vertexIndex].weights;
985   Возвращает {weights.data(), weights.size()}
987 Возвращает {}
```

<a id="sym-65429"></a>

## gs4::ReaderImpl::getSkinWeightsJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 991 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getSkinWeightsJointIndices(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

AST · строки 991–999

```
993 Объявляет — const auto& meshes = dna.geometry.meshes;
994 Если ((meshIndex < meshes.size()) && (vertexIndex < meshes[meshIndex].skinWeights.size()))
995   Объявляет — const auto& jointIndices = meshes[meshIndex].skinWeights[vertexIndex].jointIndices;
996   Возвращает {jointIndices.data(), jointIndices.size()}
998 Возвращает {}
```

<a id="sym-65430"></a>

## gs4::ReaderImpl::getBlendShapeTargetCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1002 · function

```
std::uint16_t gs4::ReaderImpl::getBlendShapeTargetCount(std::uint16_t meshIndex) const
```

AST · строки 1002–1007

```
1003 Если (meshIndex < dna.geometry.meshes.size())
1004   Возвращает static_cast<std::uint16_t>(dna.geometry.meshes[meshIndex].blendShapeTargets.size())
1006 Возвращает {}
```

<a id="sym-65431"></a>

## gs4::ReaderImpl::getBlendShapeChannelIndex

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1010 · function

```
std::uint16_t gs4::ReaderImpl::getBlendShapeChannelIndex(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 1010–1017

```
1012 Объявляет — const auto& meshes = dna.geometry.meshes;
1013 Если ((meshIndex < meshes.size()) && (blendShapeTargetIndex < meshes[meshIndex].blendShapeTargets.size()))
1014   Возвращает meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].blendShapeChannelIndex
1016 Возвращает {}
```

<a id="sym-65432"></a>

## gs4::ReaderImpl::getBlendShapeTargetDeltaCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1020 · function

```
std::uint32_t gs4::ReaderImpl::getBlendShapeTargetDeltaCount(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 1020–1027

```
1022 Объявляет — const auto& meshes = dna.geometry.meshes;
1023 Если ((meshIndex < meshes.size()) && (blendShapeTargetIndex < meshes[meshIndex].blendShapeTargets.size()))
1024   Возвращает static_cast<std::uint32_t>(meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].deltas.xs.size())
1026 Возвращает {}
```

<a id="sym-65433"></a>

## gs4::ReaderImpl::getBlendShapeTargetDelta

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1030 · function

```
Delta gs4::ReaderImpl::getBlendShapeTargetDelta(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,std::uint32_t deltaIndex) const
```

AST · строки 1030–1040

```
1033 Объявляет — const auto& meshes = dna.geometry.meshes;
1034 Если ((meshIndex < meshes.size()) && (blendShapeTargetIndex < meshes[meshIndex].blendShapeTargets.size()) && (deltaIndex < meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].deltas.size()))
1036   Объявляет — const auto& deltas = meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].deltas;
1037   Возвращает {deltas.xs[deltaIndex], deltas.ys[deltaIndex], deltas.zs[deltaIndex]}
1039 Возвращает {}
```

<a id="sym-65434"></a>

## gs4::ReaderImpl::getBlendShapeTargetDeltaXs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1043 · function

```
ConstArrayView<float> gs4::ReaderImpl::getBlendShapeTargetDeltaXs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 1043–1051

```
1045 Объявляет — const auto& meshes = dna.geometry.meshes;
1046 Если ((meshIndex < meshes.size()) && (blendShapeTargetIndex < meshes[meshIndex].blendShapeTargets.size()))
1047   Объявляет — const auto& xDeltas = meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].deltas.xs;
1048   Возвращает {xDeltas.data(), xDeltas.size()}
1050 Возвращает {}
```

<a id="sym-65435"></a>

## gs4::ReaderImpl::getBlendShapeTargetDeltaYs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1054 · function

```
ConstArrayView<float> gs4::ReaderImpl::getBlendShapeTargetDeltaYs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 1054–1062

```
1056 Объявляет — const auto& meshes = dna.geometry.meshes;
1057 Если ((meshIndex < meshes.size()) && (blendShapeTargetIndex < meshes[meshIndex].blendShapeTargets.size()))
1058   Объявляет — const auto& yDeltas = meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].deltas.ys;
1059   Возвращает {yDeltas.data(), yDeltas.size()}
1061 Возвращает {}
```

<a id="sym-65436"></a>

## gs4::ReaderImpl::getBlendShapeTargetDeltaZs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1065 · function

```
ConstArrayView<float> gs4::ReaderImpl::getBlendShapeTargetDeltaZs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 1065–1073

```
1067 Объявляет — const auto& meshes = dna.geometry.meshes;
1068 Если ((meshIndex < meshes.size()) && (blendShapeTargetIndex < meshes[meshIndex].blendShapeTargets.size()))
1069   Объявляет — const auto& zDeltas = meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].deltas.zs;
1070   Возвращает {zDeltas.data(), zDeltas.size()}
1072 Возвращает {}
```

<a id="sym-65437"></a>

## gs4::ReaderImpl::getBlendShapeTargetVertexIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1077 · function

```
ConstArrayView<std::uint32_t> gs4::ReaderImpl::getBlendShapeTargetVertexIndices(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 1077–1084

```
1078 Объявляет — const auto& meshes = dna.geometry.meshes;
1079 Если ((meshIndex < meshes.size()) && (blendShapeTargetIndex < meshes[meshIndex].blendShapeTargets.size()))
1080   Объявляет — const auto& vertexIndices = meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].vertexIndices;
1081   Возвращает {vertexIndices.data(), vertexIndices.size()}
1083 Возвращает {}
```

<a id="sym-65438"></a>

## gs4::ReaderImpl::getMLControlCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1087 · function

```
std::uint16_t gs4::ReaderImpl::getMLControlCount() const
```

AST · строки 1087–1089

```
1088 Возвращает static_cast<std::uint16_t>(dna.machineLearnedBehavior.mlControlNames.size())
```

<a id="sym-65439"></a>

## gs4::ReaderImpl::getMLControlName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1092 · function

```
StringView gs4::ReaderImpl::getMLControlName(std::uint16_t index) const
```

AST · строки 1092–1098

```
1093 Если (index < dna.machineLearnedBehavior.mlControlNames.size())
1094   Объявляет — const auto& mlControlName = dna.machineLearnedBehavior.mlControlNames[index];
1095   Возвращает {mlControlName.data(), mlControlName.size()}
1097 Возвращает {}
```

<a id="sym-65440"></a>

## gs4::ReaderImpl::getNeuralNetworkCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1101 · function

```
std::uint16_t gs4::ReaderImpl::getNeuralNetworkCount() const
```

AST · строки 1101–1103

```
1102 Возвращает static_cast<std::uint16_t>(dna.machineLearnedBehavior.neuralNetworks.size())
```

<a id="sym-65441"></a>

## gs4::ReaderImpl::getNeuralNetworkIndexListCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1106 · function

```
std::uint16_t gs4::ReaderImpl::getNeuralNetworkIndexListCount() const
```

Возвращает результат dna.machineLearnedBehavior.lodNeuralNetworkMapping.getIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1106–1108

```
1107 Возвращает dna.machineLearnedBehavior.lodNeuralNetworkMapping.getIndexListCount()
```

<a id="sym-65442"></a>

## gs4::ReaderImpl::getNeuralNetworkIndicesForLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1111 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getNeuralNetworkIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат dna.machineLearnedBehavior.lodNeuralNetworkMapping.getIndices с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1111–1113

```
1112 Возвращает dna.machineLearnedBehavior.lodNeuralNetworkMapping.getIndices(lod)
```

<a id="sym-65443"></a>

## gs4::ReaderImpl::getMeshRegionCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1116 · function

```
std::uint16_t gs4::ReaderImpl::getMeshRegionCount(std::uint16_t meshIndex) const
```

AST · строки 1116–1121

```
1117 Если (meshIndex < dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames.size())
1118   Возвращает static_cast<std::uint16_t>(dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames[meshIndex].size())
1120 Возвращает {}
```

<a id="sym-65444"></a>

## gs4::ReaderImpl::getMeshRegionName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1124 · function

```
StringView gs4::ReaderImpl::getMeshRegionName(std::uint16_t meshIndex,std::uint16_t regionIndex) const
```

AST · строки 1124–1130

```
1125 Если ((meshIndex < dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames.size()) && (regionIndex < dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames[meshIndex].size()))
1127   Возвращает StringView{dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames[meshIndex][regionIndex]}
1129 Возвращает {}
```

<a id="sym-65445"></a>

## gs4::ReaderImpl::getNeuralNetworkIndicesForMeshRegion

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1134 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getNeuralNetworkIndicesForMeshRegion(std::uint16_t meshIndex,std::uint16_t regionIndex) const
```

AST · строки 1134–1143

```
1135 Если (meshIndex < dna.machineLearnedBehavior.neuralNetworkToMeshRegion.indices.size())
1136   Объявляет — const auto& mesh = dna.machineLearnedBehavior.neuralNetworkToMeshRegion.indices[meshIndex];
1137   Если (regionIndex < mesh.size())
1138     Объявляет — const auto& region = mesh[regionIndex];
1139     Возвращает {region.data(), region.size()}
1142 Возвращает {}
```

<a id="sym-65446"></a>

## gs4::ReaderImpl::getNeuralNetworkInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1146 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getNeuralNetworkInputIndices(std::uint16_t netIndex) const
```

AST · строки 1146–1152

```
1147 Объявляет — const auto& neuralNets = dna.machineLearnedBehavior.neuralNetworks;
1148 Если (netIndex < neuralNets.size())
1149   Возвращает ConstArrayView<std::uint16_t>{neuralNets[netIndex].inputIndices}
1151 Возвращает {}
```

<a id="sym-65447"></a>

## gs4::ReaderImpl::getNeuralNetworkOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1155 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getNeuralNetworkOutputIndices(std::uint16_t netIndex) const
```

AST · строки 1155–1161

```
1156 Объявляет — const auto& neuralNets = dna.machineLearnedBehavior.neuralNetworks;
1157 Если (netIndex < neuralNets.size())
1158   Возвращает ConstArrayView<std::uint16_t>{neuralNets[netIndex].outputIndices}
1160 Возвращает {}
```

<a id="sym-65448"></a>

## gs4::ReaderImpl::getNeuralNetworkLayerCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1164 · function

```
std::uint16_t gs4::ReaderImpl::getNeuralNetworkLayerCount(std::uint16_t netIndex) const
```

AST · строки 1164–1170

```
1165 Объявляет — const auto& neuralNets = dna.machineLearnedBehavior.neuralNetworks;
1166 Если (netIndex < neuralNets.size())
1167   Возвращает static_cast<std::uint16_t>(neuralNets[netIndex].layers.size())
1169 Возвращает {}
```

<a id="sym-65449"></a>

## gs4::ReaderImpl::getNeuralNetworkLayerActivationFunction

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1173 · function

```
ActivationFunction gs4::ReaderImpl::getNeuralNetworkLayerActivationFunction(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

AST · строки 1173–1180

```
1175 Объявляет — const auto& neuralNets = dna.machineLearnedBehavior.neuralNetworks;
1176 Если ((netIndex < neuralNets.size()) && (layerIndex < neuralNets[netIndex].layers.size()))
1177   Возвращает static_cast<ActivationFunction>(neuralNets[netIndex].layers[layerIndex].activationFunction.functionId)
1179 Возвращает {}
```

<a id="sym-65450"></a>

## gs4::ReaderImpl::getNeuralNetworkLayerActivationFunctionParameters

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1184 · function

```
ConstArrayView<float> gs4::ReaderImpl::getNeuralNetworkLayerActivationFunctionParameters(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

AST · строки 1184–1191

```
1186 Объявляет — const auto& neuralNets = dna.machineLearnedBehavior.neuralNetworks;
1187 Если ((netIndex < neuralNets.size()) && (layerIndex < neuralNets[netIndex].layers.size()))
1188   Возвращает ConstArrayView<float>{neuralNets[netIndex].layers[layerIndex].activationFunction.parameters}
1190 Возвращает {}
```

<a id="sym-65451"></a>

## gs4::ReaderImpl::getNeuralNetworkLayerBiases

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1194 · function

```
ConstArrayView<float> gs4::ReaderImpl::getNeuralNetworkLayerBiases(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

AST · строки 1194–1201

```
1196 Объявляет — const auto& neuralNets = dna.machineLearnedBehavior.neuralNetworks;
1197 Если ((netIndex < neuralNets.size()) && (layerIndex < neuralNets[netIndex].layers.size()))
1198   Возвращает ConstArrayView<float>{neuralNets[netIndex].layers[layerIndex].biases}
1200 Возвращает {}
```

<a id="sym-65452"></a>

## gs4::ReaderImpl::getNeuralNetworkLayerWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1204 · function

```
ConstArrayView<float> gs4::ReaderImpl::getNeuralNetworkLayerWeights(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

AST · строки 1204–1211

```
1206 Объявляет — const auto& neuralNets = dna.machineLearnedBehavior.neuralNetworks;
1207 Если ((netIndex < neuralNets.size()) && (layerIndex < neuralNets[netIndex].layers.size()))
1208   Возвращает ConstArrayView<float>{neuralNets[netIndex].layers[layerIndex].weights}
1210 Возвращает {}
```

<a id="sym-65453"></a>

## gs4::ReaderImpl::getRBFPoseCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1214 · function

```
std::uint16_t gs4::ReaderImpl::getRBFPoseCount() const
```

AST · строки 1214–1216

```
1215 Возвращает static_cast<std::uint16_t>(dna.rbfBehavior.poses.size())
```

<a id="sym-65454"></a>

## gs4::ReaderImpl::getRBFPoseName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1219 · function

```
StringView gs4::ReaderImpl::getRBFPoseName(std::uint16_t poseIndex) const
```

AST · строки 1219–1225

```
1220 Объявляет — const auto& poses = dna.rbfBehavior.poses;
1221 Если (poseIndex < poses.size())
1222   Возвращает poses[poseIndex].name
1224 Возвращает {}
```

<a id="sym-65455"></a>

## gs4::ReaderImpl::getRBFPoseJointOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1228 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getRBFPoseJointOutputIndices(std::uint16_t poseIndex) const
```

AST · строки 1228–1237

```
1229 Объявляет — const auto& poses = dna.rbfBehavior.poses;
1230 Если (poseIndex < poses.size())
1231   Если (cache.rbfPoseJointOutputIndices.size() == 0)
1232     Вызывает cache.populateRBFPoseJointOutputIndices(this)
1234   Возвращает cache.rbfPoseJointOutputIndices[poseIndex]
1236 Возвращает {}
```

<a id="sym-65456"></a>

## gs4::ReaderImpl::getRBFPoseBlendShapeChannelOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1241 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getRBFPoseBlendShapeChannelOutputIndices(std::uint16_t poseIndex) const
```

AST · строки 1241–1250

```
1242 Объявляет — const auto& poses = dna.rbfBehavior.poses;
1243 Если (poseIndex < poses.size())
1244   Если (cache.rbfBlendShapeChannelOutputIndices.size() == 0)
1245     Вызывает cache.populateRBFBlendShapeOutputIndices(this)
1247   Возвращает cache.rbfBlendShapeChannelOutputIndices[poseIndex]
1249 Возвращает {}
```

<a id="sym-65457"></a>

## gs4::ReaderImpl::getRBFPoseAnimatedMapOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1253 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getRBFPoseAnimatedMapOutputIndices(std::uint16_t poseIndex) const
```

AST · строки 1253–1262

```
1254 Объявляет — const auto& poses = dna.rbfBehavior.poses;
1255 Если (poseIndex < poses.size())
1256   Если (cache.rbfAnimatedMapOutputIndices.size() == 0)
1257     Вызывает cache.populateRBFAnimatedMapOutputIndices(this)
1259   Возвращает cache.rbfAnimatedMapOutputIndices[poseIndex]
1261 Возвращает {}
```

<a id="sym-65458"></a>

## gs4::ReaderImpl::getRBFPoseJointOutputValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1265 · function

```
ConstArrayView<float> gs4::ReaderImpl::getRBFPoseJointOutputValues(std::uint16_t poseIndex) const
```

AST · строки 1265–1274

```
1266 Объявляет — const auto& poses = dna.rbfBehavior.poses;
1267 Если (poseIndex < poses.size())
1268   Если (cache.rbfPoseJointOutputValues.size() == 0)
1269     Вызывает cache.populateRBFPoseJointOutputValues(this)
1271   Возвращает cache.rbfPoseJointOutputValues[poseIndex]
1273 Возвращает {}
```

<a id="sym-65459"></a>

## gs4::ReaderImpl::getRBFPoseScale

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1277 · function

```
float gs4::ReaderImpl::getRBFPoseScale(std::uint16_t poseIndex) const
```

AST · строки 1277–1283

```
1278 Объявляет — const auto& poses = dna.rbfBehavior.poses;
1279 Если (poseIndex < poses.size())
1280   Возвращает poses[poseIndex].scale
1282 Возвращает 0.0f
```

<a id="sym-65460"></a>

## gs4::ReaderImpl::getRBFPoseControlCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1286 · function

```
std::uint16_t gs4::ReaderImpl::getRBFPoseControlCount() const
```

AST · строки 1286–1288

```
1287 Возвращает static_cast<std::uint16_t>(dna.rbfBehaviorExt.poseControlNames.size())
```

<a id="sym-65461"></a>

## gs4::ReaderImpl::getRBFPoseControlName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1291 · function

```
StringView gs4::ReaderImpl::getRBFPoseControlName(std::uint16_t poseControlIndex) const
```

AST · строки 1291–1297

```
1292 Если (poseControlIndex < dna.rbfBehaviorExt.poseControlNames.size())
1293   Объявляет — const auto& poseControlName = dna.rbfBehaviorExt.poseControlNames[poseControlIndex];
1294   Возвращает {poseControlName.data(), poseControlName.size()}
1296 Возвращает {}
```

<a id="sym-65462"></a>

## gs4::ReaderImpl::getRBFPoseInputControlIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1300 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getRBFPoseInputControlIndices(std::uint16_t poseIndex) const
```

AST · строки 1300–1306

```
1301 Объявляет — const auto& poses = dna.rbfBehaviorExt.poses;
1302 Если (poseIndex < poses.size())
1303   Возвращает poses[poseIndex].inputControlIndices
1305 Возвращает {}
```

<a id="sym-65463"></a>

## gs4::ReaderImpl::getRBFPoseOutputControlIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1309 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getRBFPoseOutputControlIndices(std::uint16_t poseIndex) const
```

AST · строки 1309–1315

```
1310 Объявляет — const auto& poses = dna.rbfBehaviorExt.poses;
1311 Если (poseIndex < poses.size())
1312   Возвращает poses[poseIndex].outputControlIndices
1314 Возвращает {}
```

<a id="sym-65464"></a>

## gs4::ReaderImpl::getRBFPoseOutputControlWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1318 · function

```
ConstArrayView<float> gs4::ReaderImpl::getRBFPoseOutputControlWeights(std::uint16_t poseIndex) const
```

AST · строки 1318–1324

```
1319 Объявляет — const auto& poses = dna.rbfBehaviorExt.poses;
1320 Если (poseIndex < poses.size())
1321   Возвращает poses[poseIndex].outputControlWeights
1323 Возвращает {}
```

<a id="sym-65465"></a>

## gs4::ReaderImpl::getRBFSolverCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1327 · function

```
std::uint16_t gs4::ReaderImpl::getRBFSolverCount() const
```

AST · строки 1327–1329

```
1328 Возвращает static_cast<std::uint16_t>(dna.rbfBehavior.solvers.size())
```

<a id="sym-65466"></a>

## gs4::ReaderImpl::getRBFSolverIndexListCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1332 · function

```
std::uint16_t gs4::ReaderImpl::getRBFSolverIndexListCount() const
```

Возвращает результат dna.rbfBehavior.lodSolverMapping.getIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1332–1334

```
1333 Возвращает dna.rbfBehavior.lodSolverMapping.getIndexListCount()
```

<a id="sym-65467"></a>

## gs4::ReaderImpl::getRBFSolverIndicesForLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1337 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getRBFSolverIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат dna.rbfBehavior.lodSolverMapping.getIndices с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1337–1339

```
1338 Возвращает dna.rbfBehavior.lodSolverMapping.getIndices(lod)
```

<a id="sym-65468"></a>

## gs4::ReaderImpl::getRBFSolverName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1342 · function

```
StringView gs4::ReaderImpl::getRBFSolverName(std::uint16_t solverIndex) const
```

AST · строки 1342–1347

```
1343 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1344   Возвращает dna.rbfBehavior.solvers[solverIndex].name
1346 Возвращает {}
```

<a id="sym-65469"></a>

## gs4::ReaderImpl::getRBFSolverRawControlIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1350 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getRBFSolverRawControlIndices(std::uint16_t solverIndex) const
```

AST · строки 1350–1355

```
1351 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1352   Возвращает dna.rbfBehavior.solvers[solverIndex].rawControlIndices
1354 Возвращает {}
```

<a id="sym-65470"></a>

## gs4::ReaderImpl::getRBFSolverPoseIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1358 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getRBFSolverPoseIndices(std::uint16_t solverIndex) const
```

AST · строки 1358–1363

```
1359 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1360   Возвращает dna.rbfBehavior.solvers[solverIndex].poseIndices
1362 Возвращает {}
```

<a id="sym-65471"></a>

## gs4::ReaderImpl::getRBFSolverRawControlValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1366 · function

```
ConstArrayView<float> gs4::ReaderImpl::getRBFSolverRawControlValues(std::uint16_t solverIndex) const
```

AST · строки 1366–1371

```
1367 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1368   Возвращает dna.rbfBehavior.solvers[solverIndex].rawControlValues
1370 Возвращает {}
```

<a id="sym-65472"></a>

## gs4::ReaderImpl::getRBFSolverType

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1374 · function

```
RBFSolverType gs4::ReaderImpl::getRBFSolverType(std::uint16_t solverIndex) const
```

AST · строки 1374–1379

```
1375 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1376   Возвращает static_cast<RBFSolverType>(dna.rbfBehavior.solvers[solverIndex].solverType)
1378 Возвращает {}
```

<a id="sym-65473"></a>

## gs4::ReaderImpl::getRBFSolverRadius

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1382 · function

```
float gs4::ReaderImpl::getRBFSolverRadius(std::uint16_t solverIndex) const
```

AST · строки 1382–1387

```
1383 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1384   Возвращает dna.rbfBehavior.solvers[solverIndex].radius
1386 Возвращает 0.0f
```

<a id="sym-65474"></a>

## gs4::ReaderImpl::getRBFSolverAutomaticRadius

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1390 · function

```
AutomaticRadius gs4::ReaderImpl::getRBFSolverAutomaticRadius(std::uint16_t solverIndex) const
```

AST · строки 1390–1395

```
1391 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1392   Возвращает static_cast<AutomaticRadius>(dna.rbfBehavior.solvers[solverIndex].automaticRadius)
1394 Возвращает {}
```

<a id="sym-65475"></a>

## gs4::ReaderImpl::getRBFSolverWeightThreshold

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1398 · function

```
float gs4::ReaderImpl::getRBFSolverWeightThreshold(std::uint16_t solverIndex) const
```

AST · строки 1398–1403

```
1399 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1400   Возвращает dna.rbfBehavior.solvers[solverIndex].weightThreshold
1402 Возвращает 0.0f
```

<a id="sym-65476"></a>

## gs4::ReaderImpl::getRBFSolverDistanceMethod

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1406 · function

```
RBFDistanceMethod gs4::ReaderImpl::getRBFSolverDistanceMethod(std::uint16_t solverIndex) const
```

AST · строки 1406–1411

```
1407 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1408   Возвращает static_cast<RBFDistanceMethod>(dna.rbfBehavior.solvers[solverIndex].distanceMethod)
1410 Возвращает {}
```

<a id="sym-65477"></a>

## gs4::ReaderImpl::getRBFSolverNormalizeMethod

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1414 · function

```
RBFNormalizeMethod gs4::ReaderImpl::getRBFSolverNormalizeMethod(std::uint16_t solverIndex) const
```

AST · строки 1414–1419

```
1415 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1416   Возвращает static_cast<RBFNormalizeMethod>(dna.rbfBehavior.solvers[solverIndex].normalizeMethod)
1418 Возвращает {}
```

<a id="sym-65478"></a>

## gs4::ReaderImpl::getRBFSolverFunctionType

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1422 · function

```
RBFFunctionType gs4::ReaderImpl::getRBFSolverFunctionType(std::uint16_t solverIndex) const
```

AST · строки 1422–1427

```
1423 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1424   Возвращает static_cast<RBFFunctionType>(dna.rbfBehavior.solvers[solverIndex].functionType)
1426 Возвращает {}
```

<a id="sym-65479"></a>

## gs4::ReaderImpl::getRBFSolverTwistAxis

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1430 · function

```
TwistAxis gs4::ReaderImpl::getRBFSolverTwistAxis(std::uint16_t solverIndex) const
```

AST · строки 1430–1435

```
1431 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1432   Возвращает static_cast<TwistAxis>(dna.rbfBehavior.solvers[solverIndex].twistAxis)
1434 Возвращает {}
```

<a id="sym-65480"></a>

## gs4::ReaderImpl::getJointTranslationRepresentation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1438 · function

```
TranslationRepresentation gs4::ReaderImpl::getJointTranslationRepresentation(std::uint16_t jointIndex) const
```

AST · строки 1438–1443

```
1439 Если (dna.jointBehaviorMetadata.jointRepresentations.size() > jointIndex)
1440   Возвращает static_cast<TranslationRepresentation>(dna.jointBehaviorMetadata.jointRepresentations[jointIndex].translation)
1442 Возвращает {}
```

<a id="sym-65481"></a>

## gs4::ReaderImpl::getJointRotationRepresentation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1446 · function

```
RotationRepresentation gs4::ReaderImpl::getJointRotationRepresentation(std::uint16_t jointIndex) const
```

AST · строки 1446–1451

```
1447 Если (dna.jointBehaviorMetadata.jointRepresentations.size() > jointIndex)
1448   Возвращает static_cast<RotationRepresentation>(dna.jointBehaviorMetadata.jointRepresentations[jointIndex].rotation)
1450 Возвращает {}
```

<a id="sym-65482"></a>

## gs4::ReaderImpl::getJointScaleRepresentation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1454 · function

```
ScaleRepresentation gs4::ReaderImpl::getJointScaleRepresentation(std::uint16_t jointIndex) const
```

AST · строки 1454–1459

```
1455 Если (dna.jointBehaviorMetadata.jointRepresentations.size() > jointIndex)
1456   Возвращает static_cast<ScaleRepresentation>(dna.jointBehaviorMetadata.jointRepresentations[jointIndex].scale)
1458 Возвращает {}
```

<a id="sym-65483"></a>

## gs4::ReaderImpl::getTwistCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1462 · function

```
std::uint16_t gs4::ReaderImpl::getTwistCount() const
```

AST · строки 1462–1464

```
1463 Возвращает static_cast<std::uint16_t>(dna.twistSwingBehavior.twists.size())
```

<a id="sym-65484"></a>

## gs4::ReaderImpl::getTwistSetupTwistAxis

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1467 · function

```
TwistAxis gs4::ReaderImpl::getTwistSetupTwistAxis(std::uint16_t twistIndex) const
```

AST · строки 1467–1472

```
1468 Если (dna.twistSwingBehavior.twists.size() > twistIndex)
1469   Возвращает static_cast<TwistAxis>(dna.twistSwingBehavior.twists[twistIndex].twistAxis)
1471 Возвращает {}
```

<a id="sym-65485"></a>

## gs4::ReaderImpl::getTwistInputControlIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1475 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getTwistInputControlIndices(std::uint16_t twistIndex) const
```

AST · строки 1475–1480

```
1476 Если (dna.twistSwingBehavior.twists.size() > twistIndex)
1477   Возвращает dna.twistSwingBehavior.twists[twistIndex].twistInputControlIndices
1479 Возвращает {}
```

<a id="sym-65486"></a>

## gs4::ReaderImpl::getTwistOutputJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1483 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getTwistOutputJointIndices(std::uint16_t twistIndex) const
```

AST · строки 1483–1488

```
1484 Если (dna.twistSwingBehavior.twists.size() > twistIndex)
1485   Возвращает dna.twistSwingBehavior.twists[twistIndex].twistOutputJointIndices
1487 Возвращает {}
```

<a id="sym-65487"></a>

## gs4::ReaderImpl::getTwistBlendWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1491 · function

```
ConstArrayView<float> gs4::ReaderImpl::getTwistBlendWeights(std::uint16_t twistIndex) const
```

AST · строки 1491–1496

```
1492 Если (dna.twistSwingBehavior.twists.size() > twistIndex)
1493   Возвращает dna.twistSwingBehavior.twists[twistIndex].twistBlendWeights
1495 Возвращает {}
```

<a id="sym-65488"></a>

## gs4::ReaderImpl::getSwingCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1499 · function

```
std::uint16_t gs4::ReaderImpl::getSwingCount() const
```

AST · строки 1499–1501

```
1500 Возвращает static_cast<std::uint16_t>(dna.twistSwingBehavior.swings.size())
```

<a id="sym-65489"></a>

## gs4::ReaderImpl::getSwingSetupTwistAxis

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1504 · function

```
TwistAxis gs4::ReaderImpl::getSwingSetupTwistAxis(std::uint16_t swingIndex) const
```

AST · строки 1504–1509

```
1505 Если (dna.twistSwingBehavior.swings.size() > swingIndex)
1506   Возвращает static_cast<TwistAxis>(dna.twistSwingBehavior.swings[swingIndex].twistAxis)
1508 Возвращает {}
```

<a id="sym-65490"></a>

## gs4::ReaderImpl::getSwingInputControlIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1512 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getSwingInputControlIndices(std::uint16_t swingIndex) const
```

AST · строки 1512–1517

```
1513 Если (dna.twistSwingBehavior.swings.size() > swingIndex)
1514   Возвращает dna.twistSwingBehavior.swings[swingIndex].swingInputControlIndices
1516 Возвращает {}
```

<a id="sym-65491"></a>

## gs4::ReaderImpl::getSwingOutputJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1520 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getSwingOutputJointIndices(std::uint16_t swingIndex) const
```

AST · строки 1520–1525

```
1521 Если (dna.twistSwingBehavior.swings.size() > swingIndex)
1522   Возвращает dna.twistSwingBehavior.swings[swingIndex].swingOutputJointIndices
1524 Возвращает {}
```

<a id="sym-65492"></a>

## gs4::ReaderImpl::getSwingBlendWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1528 · function

```
ConstArrayView<float> gs4::ReaderImpl::getSwingBlendWeights(std::uint16_t swingIndex) const
```

AST · строки 1528–1533

```
1529 Если (dna.twistSwingBehavior.swings.size() > swingIndex)
1530   Возвращает dna.twistSwingBehavior.swings[swingIndex].swingBlendWeights
1532 Возвращает {}
```

<a id="sym-65493"></a>

## gs4::ReaderImpl::isMLExtLoaded

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1536 · function

```
bool gs4::ReaderImpl::isMLExtLoaded() const
```

AST · строки 1536–1538

```
1537 Возвращает !dna.machineLearnedBehaviorExt.mlbTypeData.empty()
```

<a id="sym-65494"></a>

## gs4::ReaderImpl::getMLTypeCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1541 · function

```
std::uint16_t gs4::ReaderImpl::getMLTypeCount() const
```

AST · строки 1541–1546

```
1542 Если (!isMLExtLoaded())
1543   Возвращает dna.machineLearnedBehavior.neuralNetworks.empty() ? 0u : 1u
1545 Возвращает static_cast<std::uint16_t>(dna.machineLearnedBehaviorExt.mlbTypeData.size())
```

<a id="sym-65495"></a>

## gs4::ReaderImpl::getMLOperationSetCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1549 · function

```
std::uint16_t gs4::ReaderImpl::getMLOperationSetCount(std::uint16_t mlTypeIndex) const
```

AST · строки 1549–1557

```
1550 Если (!isMLExtLoaded())
1551   Возвращает dna.machineLearnedBehavior.neuralNetworks.empty() ? 0u : 3u
1553 Если (dna.machineLearnedBehaviorExt.mlbTypeData.size() > mlTypeIndex)
1554   Возвращает static_cast<std::uint16_t>(dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex].operations.size())
1556 Возвращает {}
```

<a id="sym-65496"></a>

## gs4::ReaderImpl::getMLOperationCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1560 · function

```
std::uint16_t gs4::ReaderImpl::getMLOperationCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

AST · строки 1560–1572

```
1562 Если (!isMLExtLoaded())
1563   Возвращает getNeuralNetworkCount()
1565 Если (mlTypeIndex < dna.machineLearnedBehaviorExt.mlbTypeData.size())
1566   Объявляет — const auto& mlbType = dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex];
1567   Если (mlOperationSetIndex < mlbType.operations.size())
1568     Возвращает static_cast<std::uint16_t>(mlbType.operations[mlOperationSetIndex].size())
1571 Возвращает {}
```

<a id="sym-65497"></a>

## gs4::ReaderImpl::getMLOperationType

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1575 · function

```
MachineLearnedBehaviorOperationType gs4::ReaderImpl::getMLOperationType(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

AST · строки 1575–1597

```
1578 Если (!isMLExtLoaded())
1579   Объявляет — static const MachineLearnedBehaviorOperationType types[] = {MachineLearnedBehaviorOperationType::Gather, MachineLearnedBehaviorOperationType::MLP, MachineLearnedBehaviorOperationType::Scatter};
1582   Если (mlOperationSetIndex < getMLOperationSetCount(mlTypeIndex))
1583     Возвращает types[mlOperationSetIndex]
1585   Возвращает {}
1587 Если (mlTypeIndex < dna.machineLearnedBehaviorExt.mlbTypeData.size())
1588   Объявляет — const auto& mlbType = dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex];
1589   Если (mlOperationSetIndex < mlbType.operations.size())
1590     Объявляет — const auto& mlOperations = mlbType.operations[mlOperationSetIndex];
1591     Если (mlOperationIndex < mlOperations.size())
1592       Возвращает static_cast<MachineLearnedBehaviorOperationType>(mlOperations[mlOperationIndex].operationType)
1596 Возвращает {}
```

<a id="sym-65498"></a>

## gs4::ReaderImpl::getMLOperationParameters

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1600 · function

```
ConstArrayView<std::uint32_t> gs4::ReaderImpl::getMLOperationParameters(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

AST · строки 1600–1624

```
1603 Если (!isMLExtLoaded())
1604   Если (cache.mlOperationParameters.empty())
1605     Вызывает cache.populateMLOperationParameters(this)
1607   Если (mlOperationSetIndex < cache.mlOperationParameters.size())
1608     Если (mlOperationIndex < cache.mlOperationParameters[mlOperationSetIndex].size())
1609       Возвращает cache.mlOperationParameters[mlOperationSetIndex][mlOperationIndex]
1612   Возвращает {}
1614 Если (mlTypeIndex < dna.machineLearnedBehaviorExt.mlbTypeData.size())
1615   Объявляет — const auto& mlbType = dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex];
1616   Если (mlOperationSetIndex < mlbType.operations.size())
1617     Объявляет — const auto& mlOperations = mlbType.operations[mlOperationSetIndex];
1618     Если (mlOperationIndex < mlOperations.size())
1619       Возвращает mlOperations[mlOperationIndex].parameters
1623 Возвращает {}
```

<a id="sym-65499"></a>

## gs4::ReaderImpl::getMLOperationDependencyOperationSetIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1628 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getMLOperationDependencyOperationSetIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

AST · строки 1628–1652

```
1631 Если (!isMLExtLoaded())
1632   Если (cache.mlDependencyOperationSetIndices.empty())
1633     Вызывает cache.populateMLDependencyOperationSetIndices(this)
1635   Если (mlOperationSetIndex < cache.mlDependencyOperationSetIndices.size())
1636     Если (mlOperationIndex < cache.mlDependencyOperationSetIndices[mlOperationSetIndex].size())
1637       Возвращает cache.mlDependencyOperationSetIndices[mlOperationSetIndex][mlOperationIndex]
1640   Возвращает {}
1642 Если (mlTypeIndex < dna.machineLearnedBehaviorExt.mlbTypeData.size())
1643   Объявляет — const auto& mlbType = dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex];
1644   Если (mlOperationSetIndex < mlbType.operations.size())
1645     Объявляет — const auto& mlOperations = mlbType.operations[mlOperationSetIndex];
1646     Если (mlOperationIndex < mlOperations.size())
1647       Возвращает mlOperations[mlOperationIndex].mlOperationSetDependencyIndices
1651 Возвращает {}
```

<a id="sym-65500"></a>

## gs4::ReaderImpl::getMLOperationDependencyOperationIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1656 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getMLOperationDependencyOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

AST · строки 1656–1680

```
1659 Если (!isMLExtLoaded())
1660   Если (cache.mlDependencyOperationIndices.empty())
1661     Вызывает cache.populateMLDependencyOperationIndices(this)
1663   Если (mlOperationSetIndex < cache.mlDependencyOperationIndices.size())
1664     Если (mlOperationIndex < cache.mlDependencyOperationIndices[mlOperationSetIndex].size())
1665       Возвращает cache.mlDependencyOperationIndices[mlOperationSetIndex][mlOperationIndex]
1668   Возвращает {}
1670 Если (mlTypeIndex < dna.machineLearnedBehaviorExt.mlbTypeData.size())
1671   Объявляет — const auto& mlbType = dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex];
1672   Если (mlOperationSetIndex < mlbType.operations.size())
1673     Объявляет — const auto& mlOperations = mlbType.operations[mlOperationSetIndex];
1674     Если (mlOperationIndex < mlOperations.size())
1675       Возвращает mlOperations[mlOperationIndex].mlOperationDependencyIndices
1679 Возвращает {}
```

<a id="sym-65501"></a>

## gs4::ReaderImpl::getMLOperationIndexListCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1683 · function

```
std::uint16_t gs4::ReaderImpl::getMLOperationIndexListCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

AST · строки 1683–1697

```
1685 Если (!isMLExtLoaded())
1686   Возвращает getNeuralNetworkIndexListCount()
1689 Если (mlTypeIndex < dna.machineLearnedBehaviorExt.mlbTypeData.size())
1690   Объявляет — const auto& mlbType = dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex];
1691   Если (mlOperationSetIndex < mlbType.lodMLOperationMappings.size())
1692     Возвращает mlbType.lodMLOperationMappings[mlOperationSetIndex].getIndexListCount()
1696 Возвращает {}
```

<a id="sym-65502"></a>

## gs4::ReaderImpl::getMLOperationIndicesForLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1700 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getMLOperationIndicesForLOD(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t lod) const
```

AST · строки 1700–1715

```
1703 Если (!isMLExtLoaded())
1704   Возвращает getNeuralNetworkIndicesForLOD(lod)
1707 Если (mlTypeIndex < dna.machineLearnedBehaviorExt.mlbTypeData.size())
1708   Объявляет — const auto& mlbType = dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex];
1709   Если (mlOperationSetIndex < mlbType.lodMLOperationMappings.size())
1710     Возвращает mlbType.lodMLOperationMappings[mlOperationSetIndex].getIndices(lod)
1714 Возвращает {}
```

<a id="sym-65503"></a>

## gs4::ReaderImpl::getMLJointsInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1718 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getMLJointsInputIndices() const
```

AST · строки 1718–1723

```
1719 Если (!isMLExtLoaded())
1720   Возвращает {}
1722 Возвращает dna.machineLearnedBehaviorExt.mlbJoints.inputIndices
```

<a id="sym-65504"></a>

## gs4::ReaderImpl::getMLJointsOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1726 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getMLJointsOutputIndices() const
```

AST · строки 1726–1731

```
1727 Если (!isMLExtLoaded())
1728   Возвращает {}
1730 Возвращает dna.machineLearnedBehaviorExt.mlbJoints.outputIndices
```

<a id="sym-65505"></a>

## gs4::ReaderImpl::getMLJointsParameterKeys

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1734 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getMLJointsParameterKeys() const
```

AST · строки 1734–1739

```
1735 Если (!isMLExtLoaded())
1736   Возвращает {}
1738 Возвращает dna.machineLearnedBehaviorExt.mlbJoints.parameterKeys
```

<a id="sym-65506"></a>

## gs4::ReaderImpl::getMLJointsParameterValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/ReaderImpl.h, строка 1742 · function

```
ConstArrayView<std::uint16_t> gs4::ReaderImpl::getMLJointsParameterValues() const
```

AST · строки 1742–1747

```
1743 Если (!isMLExtLoaded())
1744   Возвращает {}
1746 Возвращает dna.machineLearnedBehaviorExt.mlbJoints.parameterValues
```

<a id="sym-65507"></a>

## gs4::SurjectiveMapping::SurjectiveMapping

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/SurjectiveMapping.h, строка 28 · function

```
gs4::SurjectiveMapping::SurjectiveMapping(MemoryResource * memRes)
```

AST · строки 28–31

```
28 Инициализирует — : from{memRes}, to{memRes}
30 Пустое тело функции.
```

<a id="sym-65508"></a>

## gs4::SurjectiveMapping::get

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/SurjectiveMapping.h, строка 33 · function

```
Pair gs4::SurjectiveMapping::get(std::size_t index) const
```

AST · строки 33–36

```
34 Вызывает assert(index < size())
35 Возвращает {from[index], to[index]}
```

<a id="sym-65509"></a>

## gs4::SurjectiveMapping::add

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/SurjectiveMapping.h, строка 38 · function

```
void gs4::SurjectiveMapping::add(TFrom from_,TTo to_)
```

AST · строки 38–41

```
39 Вызывает from.push_back(from_)
40 Вызывает to.push_back(to_)
```

<a id="sym-65510"></a>

## gs4::SurjectiveMapping::set

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/SurjectiveMapping.h, строка 43 · function

```
void gs4::SurjectiveMapping::set(std::size_t index,TFrom from_,TTo to_)
```

AST · строки 43–50

```
44 Если (index >= size())
45   Вызывает from.resize(index + 1ul)
46   Вызывает to.resize(index + 1ul)
48 Записывает в from[index] значение from_
49 Записывает в to[index] значение to_
```

<a id="sym-65511"></a>

## gs4::SurjectiveMapping::removeIf

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/SurjectiveMapping.h, строка 52 · function

```
void gs4::SurjectiveMapping::removeIf(std::function<bool (const TFrom &,const TTo &)> predicate)
```

AST · строки 52–67

```
53 Вызывает assert(from.size() == to.size())
55 Объявляет — auto itFrom = from.begin();
56 Объявляет — auto itTo = to.begin();
58 Цикл с условием — while (itFrom != from.end())
59   Если (predicate(*itFrom, *itTo))
60     Записывает в itFrom значение from.erase(itFrom)
61     Записывает в itTo значение to.erase(itTo)
62   Иначе
63     Операция — ++itFrom
64     Операция — ++itTo
```

<a id="sym-65512"></a>

## gs4::SurjectiveMapping::updateFrom

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/SurjectiveMapping.h, строка 69 · function

```
void gs4::SurjectiveMapping::updateFrom(const UnorderedMap<TFrom,TFrom> & mapping)
```

Передаёт управление update с аргументами from, mapping. Сам вызов записан как отдельная инструкция.

AST · строки 69–71

```
70 Вызывает update(from, mapping)
```

<a id="sym-65513"></a>

## gs4::SurjectiveMapping::updateTo

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/SurjectiveMapping.h, строка 73 · function

```
void gs4::SurjectiveMapping::updateTo(const UnorderedMap<TTo,TTo> & mapping)
```

Передаёт управление update с аргументами to, mapping. Сам вызов записан как отдельная инструкция.

AST · строки 73–75

```
74 Вызывает update(to, mapping)
```

<a id="sym-65514"></a>

## gs4::SurjectiveMapping::size

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/SurjectiveMapping.h, строка 77 · function

```
std::size_t gs4::SurjectiveMapping::size() const
```

AST · строки 77–80

```
78 Вызывает assert(from.size() == to.size())
79 Возвращает from.size()
```

<a id="sym-65515"></a>

## gs4::SurjectiveMapping::clear

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/SurjectiveMapping.h, строка 82 · function

```
void gs4::SurjectiveMapping::clear()
```

AST · строки 82–85

```
83 Вызывает from.clear()
84 Вызывает to.clear()
```

<a id="sym-65516"></a>

## gs4::SurjectiveMapping::update

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/SurjectiveMapping.h, строка 89 · function

```
void gs4::SurjectiveMapping::update(Vector<U> & target,const UnorderedMap<U,U> & mapping)
```

AST · строки 89–91

```
90 Вызывает std::transform(target.begin(), target.end(), target.begin(), [&mapping](U oldValue) { return mapping.at(oldValue); })
```

<a id="sym-65517"></a>

## gs4::SurjectiveMapping::update::__anon6c65500e0102

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/SurjectiveMapping.h, строка 90 · function

```
gs4::SurjectiveMapping::update::__anon6c65500e0102(U oldValue)
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — [&mapping]
90 Возвращает mapping.at(oldValue)
```

<a id="sym-65518"></a>

## gs4::ensureHasSize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 28 · function

```
std::enable_if<std::is_constructible<typename TContainer::value_type,MemoryResource * >::value>::type gs4::ensureHasSize(TContainer & target,std::size_t size)
```

AST с фрагментами · строки 28–33

```
29 Вызывает target.reserve(size)
30 Цикл с условием — while (target.size() < size)
31   Вызывает target.push_back(typename TContainer::value_type(target.get_allocator().getMemoryResource()))
```

<a id="sym-65519"></a>

## gs4::ensureHasSize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 37 · function

```
std::enable_if<!std::is_constructible<typename TContainer::value_type,MemoryResource * >::value>::type gs4::ensureHasSize(TContainer & target,std::size_t size)
```

AST · строки 37–41

```
38 Если (target.size() < size)
39   Вызывает target.resize(size)
```

<a id="sym-65520"></a>

## gs4::getAt

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 44 · function

```
std::enable_if<std::is_integral<U>::value,typename TContainer::value_type &>::type gs4::getAt(TContainer & target,U index)
```

AST · строки 44–47

```
45 Вызывает ensureHasSize(target, index + 1ul)
46 Возвращает target[index]
```

<a id="sym-65521"></a>

## gs4::setAt

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 50 · function

```
std::enable_if<std::is_integral<TSize>::value>::type gs4::setAt(TContainer & target,TSize index,const TValue & value)
```

AST · строки 50–52

```
51 Записывает в getAt(target, index) значение value
```

<a id="sym-65522"></a>

## gs4::WriterImpl::WriterImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 57 · prototype

```
gs4::WriterImpl::WriterImpl(MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0066.md#sym-65696)

<a id="sym-65523"></a>

## gs4::WriterImpl::setFileFormatGeneration

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 60 · prototype

```
void gs4::WriterImpl::setFileFormatGeneration(std::uint16_t generation)
```

[Разбор связанной реализации](symbols-0066.md#sym-65697)

Комментарий исходника

```
HeaderWriter methods
```

<a id="sym-65524"></a>

## gs4::WriterImpl::setFileFormatVersion

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 61 · prototype

```
void gs4::WriterImpl::setFileFormatVersion(std::uint16_t version)
```

[Разбор связанной реализации](symbols-0066.md#sym-65698)

<a id="sym-65525"></a>

## gs4::WriterImpl::setName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 64 · prototype

```
void gs4::WriterImpl::setName(const char * name)
```

[Разбор связанной реализации](symbols-0066.md#sym-65699)

Комментарий исходника

```
DescriptorWriter methods
```

<a id="sym-65526"></a>

## gs4::WriterImpl::setArchetype

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 65 · prototype

```
void gs4::WriterImpl::setArchetype(Archetype archetype)
```

[Разбор связанной реализации](symbols-0066.md#sym-65700)

<a id="sym-65527"></a>

## gs4::WriterImpl::setGender

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 66 · prototype

```
void gs4::WriterImpl::setGender(Gender gender)
```

[Разбор связанной реализации](symbols-0066.md#sym-65701)

<a id="sym-65528"></a>

## gs4::WriterImpl::setAge

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 67 · prototype

```
void gs4::WriterImpl::setAge(std::uint16_t age)
```

[Разбор связанной реализации](symbols-0066.md#sym-65702)

<a id="sym-65529"></a>

## gs4::WriterImpl::clearMetaData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 68 · prototype

```
void gs4::WriterImpl::clearMetaData()
```

[Разбор связанной реализации](symbols-0066.md#sym-65703)

<a id="sym-65530"></a>

## gs4::WriterImpl::setMetaData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 69 · prototype

```
void gs4::WriterImpl::setMetaData(const char * key,const char * value)
```

[Разбор связанной реализации](symbols-0066.md#sym-65704)

<a id="sym-65531"></a>

## gs4::WriterImpl::setTranslationUnit

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 70 · prototype

```
void gs4::WriterImpl::setTranslationUnit(TranslationUnit unit)
```

[Разбор связанной реализации](symbols-0066.md#sym-65706)

<a id="sym-65532"></a>

## gs4::WriterImpl::setRotationUnit

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 71 · prototype

```
void gs4::WriterImpl::setRotationUnit(RotationUnit unit)
```

[Разбор связанной реализации](symbols-0066.md#sym-65707)

<a id="sym-65533"></a>

## gs4::WriterImpl::setCoordinateSystem

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 72 · prototype

```
void gs4::WriterImpl::setCoordinateSystem(CoordinateSystem system)
```

[Разбор связанной реализации](symbols-0066.md#sym-65708)

<a id="sym-65534"></a>

## gs4::WriterImpl::setRotationSequence

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 73 · prototype

```
void gs4::WriterImpl::setRotationSequence(RotationSequence rotationSequence)
```

[Разбор связанной реализации](symbols-0066.md#sym-65709)

<a id="sym-65535"></a>

## gs4::WriterImpl::setRotationSign

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 74 · prototype

```
void gs4::WriterImpl::setRotationSign(const RotationSign & rotationSign)
```

[Разбор связанной реализации](symbols-0066.md#sym-65710)

<a id="sym-65536"></a>

## gs4::WriterImpl::setFaceWindingOrder

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 75 · prototype

```
void gs4::WriterImpl::setFaceWindingOrder(FaceWindingOrder faceWindingOrder)
```

[Разбор связанной реализации](symbols-0066.md#sym-65711)

<a id="sym-65537"></a>

## gs4::WriterImpl::setLODCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 76 · prototype

```
void gs4::WriterImpl::setLODCount(std::uint16_t lodCount)
```

[Разбор связанной реализации](symbols-0066.md#sym-65712)

<a id="sym-65538"></a>

## gs4::WriterImpl::setDBMaxLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 77 · prototype

```
void gs4::WriterImpl::setDBMaxLOD(std::uint16_t lod)
```

[Разбор связанной реализации](symbols-0066.md#sym-65713)

<a id="sym-65539"></a>

## gs4::WriterImpl::setDBComplexity

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 78 · prototype

```
void gs4::WriterImpl::setDBComplexity(const char * name)
```

[Разбор связанной реализации](symbols-0066.md#sym-65714)

<a id="sym-65540"></a>

## gs4::WriterImpl::setDBName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 79 · prototype

```
void gs4::WriterImpl::setDBName(const char * name)
```

[Разбор связанной реализации](symbols-0066.md#sym-65715)

<a id="sym-65541"></a>

## gs4::WriterImpl::clearGUIControlNames

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 82 · prototype

```
void gs4::WriterImpl::clearGUIControlNames()
```

[Разбор связанной реализации](symbols-0066.md#sym-65716)

Комментарий исходника

```
DefinitionWriter methods
```

<a id="sym-65542"></a>

## gs4::WriterImpl::setGUIControlName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 83 · prototype

```
void gs4::WriterImpl::setGUIControlName(std::uint16_t index,const char * name)
```

[Разбор связанной реализации](symbols-0066.md#sym-65717)

<a id="sym-65543"></a>

## gs4::WriterImpl::clearRawControlNames

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 84 · prototype

```
void gs4::WriterImpl::clearRawControlNames()
```

[Разбор связанной реализации](symbols-0066.md#sym-65718)

<a id="sym-65544"></a>

## gs4::WriterImpl::setRawControlName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 85 · prototype

```
void gs4::WriterImpl::setRawControlName(std::uint16_t index,const char * name)
```

[Разбор связанной реализации](symbols-0066.md#sym-65719)

<a id="sym-65545"></a>

## gs4::WriterImpl::clearJointNames

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 86 · prototype

```
void gs4::WriterImpl::clearJointNames()
```

[Разбор связанной реализации](symbols-0066.md#sym-65720)

<a id="sym-65546"></a>

## gs4::WriterImpl::setJointName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 87 · prototype

```
void gs4::WriterImpl::setJointName(std::uint16_t index,const char * name)
```

[Разбор связанной реализации](symbols-0066.md#sym-65721)

<a id="sym-65547"></a>

## gs4::WriterImpl::clearJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 88 · prototype

```
void gs4::WriterImpl::clearJointIndices()
```

[Разбор связанной реализации](symbols-0066.md#sym-65722)

<a id="sym-65548"></a>

## gs4::WriterImpl::setJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 89 · prototype

```
void gs4::WriterImpl::setJointIndices(std::uint16_t index,const std::uint16_t * jointIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65723)

<a id="sym-65549"></a>

## gs4::WriterImpl::clearLODJointMappings

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 90 · prototype

```
void gs4::WriterImpl::clearLODJointMappings()
```

[Разбор связанной реализации](symbols-0066.md#sym-65724)

<a id="sym-65550"></a>

## gs4::WriterImpl::setLODJointMapping

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 91 · prototype

```
void gs4::WriterImpl::setLODJointMapping(std::uint16_t lod,std::uint16_t index)
```

[Разбор связанной реализации](symbols-0066.md#sym-65725)

<a id="sym-65551"></a>

## gs4::WriterImpl::clearBlendShapeChannelNames

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 92 · prototype

```
void gs4::WriterImpl::clearBlendShapeChannelNames()
```

[Разбор связанной реализации](symbols-0066.md#sym-65727)

<a id="sym-65552"></a>

## gs4::WriterImpl::setJointHierarchy

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 93 · prototype

```
void gs4::WriterImpl::setJointHierarchy(const std::uint16_t * jointIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65726)

<a id="sym-65553"></a>

## gs4::WriterImpl::setBlendShapeChannelName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 94 · prototype

```
void gs4::WriterImpl::setBlendShapeChannelName(std::uint16_t index,const char * name)
```

[Разбор связанной реализации](symbols-0066.md#sym-65728)

<a id="sym-65554"></a>

## gs4::WriterImpl::clearBlendShapeChannelIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 95 · prototype

```
void gs4::WriterImpl::clearBlendShapeChannelIndices()
```

[Разбор связанной реализации](symbols-0066.md#sym-65729)

<a id="sym-65555"></a>

## gs4::WriterImpl::setBlendShapeChannelIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 96 · prototype

```
void gs4::WriterImpl::setBlendShapeChannelIndices(std::uint16_t index,const std::uint16_t * blendShapeChannelIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65730)

<a id="sym-65556"></a>

## gs4::WriterImpl::clearLODBlendShapeChannelMappings

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 99 · prototype

```
void gs4::WriterImpl::clearLODBlendShapeChannelMappings()
```

[Разбор связанной реализации](symbols-0066.md#sym-65731)

<a id="sym-65557"></a>

## gs4::WriterImpl::setLODBlendShapeChannelMapping

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 100 · prototype

```
void gs4::WriterImpl::setLODBlendShapeChannelMapping(std::uint16_t lod,std::uint16_t index)
```

[Разбор связанной реализации](symbols-0066.md#sym-65732)

<a id="sym-65558"></a>

## gs4::WriterImpl::clearAnimatedMapNames

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 101 · prototype

```
void gs4::WriterImpl::clearAnimatedMapNames()
```

[Разбор связанной реализации](symbols-0066.md#sym-65733)

<a id="sym-65559"></a>

## gs4::WriterImpl::setAnimatedMapName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 102 · prototype

```
void gs4::WriterImpl::setAnimatedMapName(std::uint16_t index,const char * name)
```

[Разбор связанной реализации](symbols-0066.md#sym-65734)

<a id="sym-65560"></a>

## gs4::WriterImpl::clearAnimatedMapIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 103 · prototype

```
void gs4::WriterImpl::clearAnimatedMapIndices()
```

[Разбор связанной реализации](symbols-0066.md#sym-65735)

<a id="sym-65561"></a>

## gs4::WriterImpl::setAnimatedMapIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 104 · prototype

```
void gs4::WriterImpl::setAnimatedMapIndices(std::uint16_t index,const std::uint16_t * animatedMapIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65736)

<a id="sym-65562"></a>

## gs4::WriterImpl::clearLODAnimatedMapMappings

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 105 · prototype

```
void gs4::WriterImpl::clearLODAnimatedMapMappings()
```

[Разбор связанной реализации](symbols-0066.md#sym-65737)

<a id="sym-65563"></a>

## gs4::WriterImpl::setLODAnimatedMapMapping

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 106 · prototype

```
void gs4::WriterImpl::setLODAnimatedMapMapping(std::uint16_t lod,std::uint16_t index)
```

[Разбор связанной реализации](symbols-0066.md#sym-65738)

<a id="sym-65564"></a>

## gs4::WriterImpl::clearMeshNames

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 107 · prototype

```
void gs4::WriterImpl::clearMeshNames()
```

[Разбор связанной реализации](symbols-0066.md#sym-65739)

<a id="sym-65565"></a>

## gs4::WriterImpl::setMeshName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 108 · prototype

```
void gs4::WriterImpl::setMeshName(std::uint16_t index,const char * name)
```

[Разбор связанной реализации](symbols-0066.md#sym-65740)

<a id="sym-65566"></a>

## gs4::WriterImpl::clearMeshIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 109 · prototype

```
void gs4::WriterImpl::clearMeshIndices()
```

[Разбор связанной реализации](symbols-0066.md#sym-65741)

<a id="sym-65567"></a>

## gs4::WriterImpl::setMeshIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 110 · prototype

```
void gs4::WriterImpl::setMeshIndices(std::uint16_t index,const std::uint16_t * meshIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65742)

<a id="sym-65568"></a>

## gs4::WriterImpl::clearLODMeshMappings

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 111 · prototype

```
void gs4::WriterImpl::clearLODMeshMappings()
```

[Разбор связанной реализации](symbols-0066.md#sym-65743)

<a id="sym-65569"></a>

## gs4::WriterImpl::setLODMeshMapping

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 112 · prototype

```
void gs4::WriterImpl::setLODMeshMapping(std::uint16_t lod,std::uint16_t index)
```

[Разбор связанной реализации](symbols-0066.md#sym-65744)

<a id="sym-65570"></a>

## gs4::WriterImpl::clearMeshBlendShapeChannelMappings

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 113 · prototype

```
void gs4::WriterImpl::clearMeshBlendShapeChannelMappings()
```

[Разбор связанной реализации](symbols-0066.md#sym-65745)

<a id="sym-65571"></a>

## gs4::WriterImpl::setMeshBlendShapeChannelMapping

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 114 · prototype

```
void gs4::WriterImpl::setMeshBlendShapeChannelMapping(std::uint32_t index,std::uint16_t meshIndex,std::uint16_t blendShapeChannelIndex)
```

[Разбор связанной реализации](symbols-0066.md#sym-65746)

<a id="sym-65572"></a>

## gs4::WriterImpl::setNeutralJointTranslations

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 117 · prototype

```
void gs4::WriterImpl::setNeutralJointTranslations(const Vector3 * translations,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65747)

<a id="sym-65573"></a>

## gs4::WriterImpl::setNeutralJointRotations

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 118 · prototype

```
void gs4::WriterImpl::setNeutralJointRotations(const Vector3 * rotations,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65748)

<a id="sym-65574"></a>

## gs4::WriterImpl::setGUIToRawInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 121 · prototype

```
void gs4::WriterImpl::setGUIToRawInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65749)

Комментарий исходника

```
BehaviorWriter methods
```

<a id="sym-65575"></a>

## gs4::WriterImpl::setGUIToRawOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 122 · prototype

```
void gs4::WriterImpl::setGUIToRawOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65750)

<a id="sym-65576"></a>

## gs4::WriterImpl::setGUIToRawFromValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 123 · prototype

```
void gs4::WriterImpl::setGUIToRawFromValues(const float * fromValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65751)

<a id="sym-65577"></a>

## gs4::WriterImpl::setGUIToRawToValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 124 · prototype

```
void gs4::WriterImpl::setGUIToRawToValues(const float * toValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65752)

<a id="sym-65578"></a>

## gs4::WriterImpl::setGUIToRawSlopeValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 125 · prototype

```
void gs4::WriterImpl::setGUIToRawSlopeValues(const float * slopeValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65753)

<a id="sym-65579"></a>

## gs4::WriterImpl::setGUIToRawCutValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 126 · prototype

```
void gs4::WriterImpl::setGUIToRawCutValues(const float * cutValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65754)

<a id="sym-65580"></a>

## gs4::WriterImpl::setPSDCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 127 · prototype

```
void gs4::WriterImpl::setPSDCount(std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65755)

<a id="sym-65581"></a>

## gs4::WriterImpl::setPSDRowIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 128 · prototype

```
void gs4::WriterImpl::setPSDRowIndices(const std::uint16_t * rowIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65756)

<a id="sym-65582"></a>

## gs4::WriterImpl::setPSDColumnIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 129 · prototype

```
void gs4::WriterImpl::setPSDColumnIndices(const std::uint16_t * columnIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65757)

<a id="sym-65583"></a>

## gs4::WriterImpl::setPSDValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 130 · prototype

```
void gs4::WriterImpl::setPSDValues(const float * weights,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65758)

<a id="sym-65584"></a>

## gs4::WriterImpl::setJointRowCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 131 · prototype

```
void gs4::WriterImpl::setJointRowCount(std::uint16_t rowCount)
```

[Разбор связанной реализации](symbols-0066.md#sym-65759)

<a id="sym-65585"></a>

## gs4::WriterImpl::setJointColumnCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 132 · prototype

```
void gs4::WriterImpl::setJointColumnCount(std::uint16_t columnCount)
```

[Разбор связанной реализации](symbols-0066.md#sym-65760)

<a id="sym-65586"></a>

## gs4::WriterImpl::clearJointGroups

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 133 · prototype

```
void gs4::WriterImpl::clearJointGroups()
```

[Разбор связанной реализации](symbols-0066.md#sym-65761)

<a id="sym-65587"></a>

## gs4::WriterImpl::deleteJointGroup

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 134 · prototype

```
void gs4::WriterImpl::deleteJointGroup(std::uint16_t jointGroupIndex)
```

[Разбор связанной реализации](symbols-0066.md#sym-65762)

<a id="sym-65588"></a>

## gs4::WriterImpl::setJointGroupLODs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 135 · prototype

```
void gs4::WriterImpl::setJointGroupLODs(std::uint16_t jointGroupIndex,const std::uint16_t * lods,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65763)

<a id="sym-65589"></a>

## gs4::WriterImpl::setJointGroupInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 136 · prototype

```
void gs4::WriterImpl::setJointGroupInputIndices(std::uint16_t jointGroupIndex,const std::uint16_t * inputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65764)

<a id="sym-65590"></a>

## gs4::WriterImpl::setJointGroupOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 139 · prototype

```
void gs4::WriterImpl::setJointGroupOutputIndices(std::uint16_t jointGroupIndex,const std::uint16_t * outputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65765)

<a id="sym-65591"></a>

## gs4::WriterImpl::setJointGroupValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 142 · prototype

```
void gs4::WriterImpl::setJointGroupValues(std::uint16_t jointGroupIndex,const float * values,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65766)

<a id="sym-65592"></a>

## gs4::WriterImpl::setJointGroupJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 143 · prototype

```
void gs4::WriterImpl::setJointGroupJointIndices(std::uint16_t jointGroupIndex,const std::uint16_t * jointIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65767)

<a id="sym-65593"></a>

## gs4::WriterImpl::setBlendShapeChannelLODs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 146 · prototype

```
void gs4::WriterImpl::setBlendShapeChannelLODs(const std::uint16_t * lods,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65768)

<a id="sym-65594"></a>

## gs4::WriterImpl::setBlendShapeChannelInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 147 · prototype

```
void gs4::WriterImpl::setBlendShapeChannelInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65769)

<a id="sym-65595"></a>

## gs4::WriterImpl::setBlendShapeChannelOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 148 · prototype

```
void gs4::WriterImpl::setBlendShapeChannelOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65770)

<a id="sym-65596"></a>

## gs4::WriterImpl::setAnimatedMapLODs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 149 · prototype

```
void gs4::WriterImpl::setAnimatedMapLODs(const std::uint16_t * lods,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65771)

<a id="sym-65597"></a>

## gs4::WriterImpl::setAnimatedMapInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 150 · prototype

```
void gs4::WriterImpl::setAnimatedMapInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65772)

<a id="sym-65598"></a>

## gs4::WriterImpl::setAnimatedMapOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 151 · prototype

```
void gs4::WriterImpl::setAnimatedMapOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65773)

<a id="sym-65599"></a>

## gs4::WriterImpl::setAnimatedMapFromValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 152 · prototype

```
void gs4::WriterImpl::setAnimatedMapFromValues(const float * fromValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65774)

<a id="sym-65600"></a>

## gs4::WriterImpl::setAnimatedMapToValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 153 · prototype

```
void gs4::WriterImpl::setAnimatedMapToValues(const float * toValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65775)

<a id="sym-65601"></a>

## gs4::WriterImpl::setAnimatedMapSlopeValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 154 · prototype

```
void gs4::WriterImpl::setAnimatedMapSlopeValues(const float * slopeValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65776)

<a id="sym-65602"></a>

## gs4::WriterImpl::setAnimatedMapCutValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 155 · prototype

```
void gs4::WriterImpl::setAnimatedMapCutValues(const float * cutValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65777)

<a id="sym-65603"></a>

## gs4::WriterImpl::clearMeshes

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 158 · prototype

```
void gs4::WriterImpl::clearMeshes()
```

[Разбор связанной реализации](symbols-0066.md#sym-65778)

Комментарий исходника

```
GeometryWriter methods
```

<a id="sym-65604"></a>

## gs4::WriterImpl::deleteMesh

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 159 · prototype

```
void gs4::WriterImpl::deleteMesh(std::uint16_t meshIndex)
```

[Разбор связанной реализации](symbols-0066.md#sym-65779)

<a id="sym-65605"></a>

## gs4::WriterImpl::setVertexPositions

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 160 · prototype

```
void gs4::WriterImpl::setVertexPositions(std::uint16_t meshIndex,const Position * positions,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65780)

<a id="sym-65606"></a>

## gs4::WriterImpl::setVertexTextureCoordinates

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 161 · prototype

```
void gs4::WriterImpl::setVertexTextureCoordinates(std::uint16_t meshIndex,const TextureCoordinate * textureCoordinates,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65781)

<a id="sym-65607"></a>

## gs4::WriterImpl::setVertexNormals

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 164 · prototype

```
void gs4::WriterImpl::setVertexNormals(std::uint16_t meshIndex,const Normal * normals,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65782)

<a id="sym-65608"></a>

## gs4::WriterImpl::setVertexLayouts

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 165 · prototype

```
void gs4::WriterImpl::setVertexLayouts(std::uint16_t meshIndex,const VertexLayout * layouts,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65783)

<a id="sym-65609"></a>

## gs4::WriterImpl::clearFaceVertexLayoutIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 166 · prototype

```
void gs4::WriterImpl::clearFaceVertexLayoutIndices(std::uint16_t meshIndex)
```

[Разбор связанной реализации](symbols-0066.md#sym-65784)

<a id="sym-65610"></a>

## gs4::WriterImpl::setFaceVertexLayoutIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 167 · prototype

```
void gs4::WriterImpl::setFaceVertexLayoutIndices(std::uint16_t meshIndex,std::uint32_t faceIndex,const std::uint32_t * layoutIndices,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65785)

<a id="sym-65611"></a>

## gs4::WriterImpl::setMaximumInfluencePerVertex

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 171 · prototype

```
void gs4::WriterImpl::setMaximumInfluencePerVertex(std::uint16_t meshIndex,std::uint16_t maxInfluenceCount)
```

[Разбор связанной реализации](symbols-0066.md#sym-65786)

<a id="sym-65612"></a>

## gs4::WriterImpl::clearSkinWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 172 · prototype

```
void gs4::WriterImpl::clearSkinWeights(std::uint16_t meshIndex)
```

[Разбор связанной реализации](symbols-0066.md#sym-65787)

<a id="sym-65613"></a>

## gs4::WriterImpl::setSkinWeightsValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 173 · prototype

```
void gs4::WriterImpl::setSkinWeightsValues(std::uint16_t meshIndex,std::uint32_t vertexIndex,const float * weights,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65788)

<a id="sym-65614"></a>

## gs4::WriterImpl::setSkinWeightsJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 177 · prototype

```
void gs4::WriterImpl::setSkinWeightsJointIndices(std::uint16_t meshIndex,std::uint32_t vertexIndex,const std::uint16_t * jointIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65789)

<a id="sym-65615"></a>

## gs4::WriterImpl::clearBlendShapeTargets

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 181 · prototype

```
void gs4::WriterImpl::clearBlendShapeTargets(std::uint16_t meshIndex)
```

[Разбор связанной реализации](symbols-0066.md#sym-65790)

<a id="sym-65616"></a>

## gs4::WriterImpl::setBlendShapeChannelIndex

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 182 · prototype

```
void gs4::WriterImpl::setBlendShapeChannelIndex(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,std::uint16_t blendShapeChannelIndex)
```

[Разбор связанной реализации](symbols-0066.md#sym-65791)

<a id="sym-65617"></a>

## gs4::WriterImpl::setBlendShapeTargetDeltas

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 185 · prototype

```
void gs4::WriterImpl::setBlendShapeTargetDeltas(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,const Delta * deltas,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65792)

<a id="sym-65618"></a>

## gs4::WriterImpl::setBlendShapeTargetVertexIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 189 · prototype

```
void gs4::WriterImpl::setBlendShapeTargetVertexIndices(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,const std::uint32_t * vertexIndices,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65793)

<a id="sym-65619"></a>

## gs4::WriterImpl::clearMLControlNames

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 195 · prototype

```
void gs4::WriterImpl::clearMLControlNames()
```

[Разбор связанной реализации](symbols-0066.md#sym-65794)

Комментарий исходника

```
MachineLearnedBehaviorWriter methods
```

<a id="sym-65620"></a>

## gs4::WriterImpl::setMLControlName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 196 · prototype

```
void gs4::WriterImpl::setMLControlName(std::uint16_t index,const char * name)
```

[Разбор связанной реализации](symbols-0066.md#sym-65795)

<a id="sym-65621"></a>

## gs4::WriterImpl::clearNeuralNetworks

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 197 · prototype

```
void gs4::WriterImpl::clearNeuralNetworks()
```

[Разбор связанной реализации](symbols-0066.md#sym-65796)

<a id="sym-65622"></a>

## gs4::WriterImpl::clearNeuralNetworkIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 198 · prototype

```
void gs4::WriterImpl::clearNeuralNetworkIndices()
```

[Разбор связанной реализации](symbols-0066.md#sym-65797)

<a id="sym-65623"></a>

## gs4::WriterImpl::setNeuralNetworkIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 199 · prototype

```
void gs4::WriterImpl::setNeuralNetworkIndices(std::uint16_t index,const std::uint16_t * netIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65798)

<a id="sym-65624"></a>

## gs4::WriterImpl::clearMeshRegionNames

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 200 · prototype

```
void gs4::WriterImpl::clearMeshRegionNames()
```

[Разбор связанной реализации](symbols-0066.md#sym-65801)

<a id="sym-65625"></a>

## gs4::WriterImpl::clearMeshRegionNames

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 201 · prototype

```
void gs4::WriterImpl::clearMeshRegionNames(std::uint16_t meshIndex)
```

[Разбор связанной реализации](symbols-0066.md#sym-65802)

<a id="sym-65626"></a>

## gs4::WriterImpl::setMeshRegionName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 202 · prototype

```
void gs4::WriterImpl::setMeshRegionName(std::uint16_t meshIndex,std::uint16_t regionIndex,const char * name)
```

[Разбор связанной реализации](symbols-0066.md#sym-65803)

<a id="sym-65627"></a>

## gs4::WriterImpl::clearLODNeuralNetworkMappings

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 203 · prototype

```
void gs4::WriterImpl::clearLODNeuralNetworkMappings()
```

[Разбор связанной реализации](symbols-0066.md#sym-65799)

<a id="sym-65628"></a>

## gs4::WriterImpl::setLODNeuralNetworkMapping

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 204 · prototype

```
void gs4::WriterImpl::setLODNeuralNetworkMapping(std::uint16_t lod,std::uint16_t index)
```

[Разбор связанной реализации](symbols-0066.md#sym-65800)

<a id="sym-65629"></a>

## gs4::WriterImpl::clearNeuralNetworkIndicesPerMeshRegion

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 205 · prototype

```
void gs4::WriterImpl::clearNeuralNetworkIndicesPerMeshRegion()
```

[Разбор связанной реализации](symbols-0066.md#sym-65804)

<a id="sym-65630"></a>

## gs4::WriterImpl::setNeuralNetworkIndicesForMeshRegion

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 206 · prototype

```
void gs4::WriterImpl::setNeuralNetworkIndicesForMeshRegion(std::uint16_t meshIndex,std::uint16_t regionIndex,const std::uint16_t * netIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65805)

<a id="sym-65631"></a>

## gs4::WriterImpl::deleteNeuralNetwork

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 210 · prototype

```
void gs4::WriterImpl::deleteNeuralNetwork(std::uint16_t netIndex)
```

[Разбор связанной реализации](symbols-0066.md#sym-65806)

<a id="sym-65632"></a>

## gs4::WriterImpl::setNeuralNetworkInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 211 · prototype

```
void gs4::WriterImpl::setNeuralNetworkInputIndices(std::uint16_t netIndex,const std::uint16_t * inputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65807)

<a id="sym-65633"></a>

## gs4::WriterImpl::setNeuralNetworkOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 212 · prototype

```
void gs4::WriterImpl::setNeuralNetworkOutputIndices(std::uint16_t netIndex,const std::uint16_t * outputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65808)

<a id="sym-65634"></a>

## gs4::WriterImpl::clearNeuralNetworkLayers

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 213 · prototype

```
void gs4::WriterImpl::clearNeuralNetworkLayers(std::uint16_t netIndex)
```

[Разбор связанной реализации](symbols-0066.md#sym-65809)

<a id="sym-65635"></a>

## gs4::WriterImpl::setNeuralNetworkLayerActivationFunction

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 214 · prototype

```
void gs4::WriterImpl::setNeuralNetworkLayerActivationFunction(std::uint16_t netIndex,std::uint16_t layerIndex,ActivationFunction function)
```

[Разбор связанной реализации](symbols-0066.md#sym-65810)

<a id="sym-65636"></a>

## gs4::WriterImpl::setNeuralNetworkLayerActivationFunctionParameters

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 217 · prototype

```
void gs4::WriterImpl::setNeuralNetworkLayerActivationFunctionParameters(std::uint16_t netIndex,std::uint16_t layerIndex,const float * activationFunctionParameters,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65811)

<a id="sym-65637"></a>

## gs4::WriterImpl::setNeuralNetworkLayerBiases

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 221 · prototype

```
void gs4::WriterImpl::setNeuralNetworkLayerBiases(std::uint16_t netIndex,std::uint16_t layerIndex,const float * biases,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65812)

<a id="sym-65638"></a>

## gs4::WriterImpl::setNeuralNetworkLayerWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 225 · prototype

```
void gs4::WriterImpl::setNeuralNetworkLayerWeights(std::uint16_t netIndex,std::uint16_t layerIndex,const float * weights,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65813)

<a id="sym-65639"></a>

## gs4::WriterImpl::clearRBFPoses

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 231 · prototype

```
void gs4::WriterImpl::clearRBFPoses()
```

[Разбор связанной реализации](symbols-0066.md#sym-65814)

Комментарий исходника

```
RBFBehaviorWriter methods
```

<a id="sym-65640"></a>

## gs4::WriterImpl::setRBFPoseName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 232 · prototype

```
void gs4::WriterImpl::setRBFPoseName(std::uint16_t poseIndex,const char * name)
```

[Разбор связанной реализации](symbols-0066.md#sym-65815)

<a id="sym-65641"></a>

## gs4::WriterImpl::setRBFPoseScale

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 233 · prototype

```
void gs4::WriterImpl::setRBFPoseScale(std::uint16_t poseIndex,float scale)
```

[Разбор связанной реализации](symbols-0066.md#sym-65816)

<a id="sym-65642"></a>

## gs4::WriterImpl::clearRBFPoseControlNames

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 234 · prototype

```
void gs4::WriterImpl::clearRBFPoseControlNames()
```

[Разбор связанной реализации](symbols-0066.md#sym-65817)

<a id="sym-65643"></a>

## gs4::WriterImpl::setRBFPoseControlName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 235 · prototype

```
void gs4::WriterImpl::setRBFPoseControlName(std::uint16_t poseControlIndex,const char * name)
```

[Разбор связанной реализации](symbols-0066.md#sym-65818)

<a id="sym-65644"></a>

## gs4::WriterImpl::setRBFPoseInputControlIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 236 · prototype

```
void gs4::WriterImpl::setRBFPoseInputControlIndices(std::uint16_t poseIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

[Разбор связанной реализации](symbols-0066.md#sym-65819)

<a id="sym-65645"></a>

## gs4::WriterImpl::setRBFPoseOutputControlIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 239 · prototype

```
void gs4::WriterImpl::setRBFPoseOutputControlIndices(std::uint16_t poseIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

[Разбор связанной реализации](symbols-0066.md#sym-65820)

<a id="sym-65646"></a>

## gs4::WriterImpl::setRBFPoseOutputControlWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 242 · prototype

```
void gs4::WriterImpl::setRBFPoseOutputControlWeights(std::uint16_t poseIndex,const float * controlWeights,std::uint16_t controlWeightCount)
```

[Разбор связанной реализации](symbols-0066.md#sym-65821)

<a id="sym-65647"></a>

## gs4::WriterImpl::clearRBFSolvers

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 245 · prototype

```
void gs4::WriterImpl::clearRBFSolvers()
```

[Разбор связанной реализации](symbols-0066.md#sym-65822)

<a id="sym-65648"></a>

## gs4::WriterImpl::clearRBFSolverIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 246 · prototype

```
void gs4::WriterImpl::clearRBFSolverIndices()
```

[Разбор связанной реализации](symbols-0066.md#sym-65823)

<a id="sym-65649"></a>

## gs4::WriterImpl::setRBFSolverIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 247 · prototype

```
void gs4::WriterImpl::setRBFSolverIndices(std::uint16_t index,const std::uint16_t * solverIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65824)

<a id="sym-65650"></a>

## gs4::WriterImpl::clearLODRBFSolverMappings

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 248 · prototype

```
void gs4::WriterImpl::clearLODRBFSolverMappings()
```

[Разбор связанной реализации](symbols-0066.md#sym-65825)

<a id="sym-65651"></a>

## gs4::WriterImpl::setLODRBFSolverMapping

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 249 · prototype

```
void gs4::WriterImpl::setLODRBFSolverMapping(std::uint16_t lod,std::uint16_t index)
```

[Разбор связанной реализации](symbols-0066.md#sym-65826)

<a id="sym-65652"></a>

## gs4::WriterImpl::setRBFSolverName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 250 · prototype

```
void gs4::WriterImpl::setRBFSolverName(std::uint16_t solverIndex,const char * name)
```

[Разбор связанной реализации](symbols-0066.md#sym-65827)

<a id="sym-65653"></a>

## gs4::WriterImpl::setRBFSolverRawControlIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 251 · prototype

```
void gs4::WriterImpl::setRBFSolverRawControlIndices(std::uint16_t solverIndex,const std::uint16_t * inputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65828)

<a id="sym-65654"></a>

## gs4::WriterImpl::setRBFSolverPoseIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 254 · prototype

```
void gs4::WriterImpl::setRBFSolverPoseIndices(std::uint16_t solverIndex,const std::uint16_t * poseIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65829)

<a id="sym-65655"></a>

## gs4::WriterImpl::setRBFSolverRawControlValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 255 · prototype

```
void gs4::WriterImpl::setRBFSolverRawControlValues(std::uint16_t solverIndex,const float * values,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65830)

<a id="sym-65656"></a>

## gs4::WriterImpl::setRBFSolverType

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 256 · prototype

```
void gs4::WriterImpl::setRBFSolverType(std::uint16_t solverIndex,RBFSolverType type)
```

[Разбор связанной реализации](symbols-0066.md#sym-65831)

<a id="sym-65657"></a>

## gs4::WriterImpl::setRBFSolverRadius

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 257 · prototype

```
void gs4::WriterImpl::setRBFSolverRadius(std::uint16_t solverIndex,float radius)
```

[Разбор связанной реализации](symbols-0066.md#sym-65832)

<a id="sym-65658"></a>

## gs4::WriterImpl::setRBFSolverAutomaticRadius

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 258 · prototype

```
void gs4::WriterImpl::setRBFSolverAutomaticRadius(std::uint16_t solverIndex,AutomaticRadius automaticRadius)
```

[Разбор связанной реализации](symbols-0066.md#sym-65833)

<a id="sym-65659"></a>

## gs4::WriterImpl::setRBFSolverWeightThreshold

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 259 · prototype

```
void gs4::WriterImpl::setRBFSolverWeightThreshold(std::uint16_t solverIndex,float weightThreshold)
```

[Разбор связанной реализации](symbols-0066.md#sym-65834)

<a id="sym-65660"></a>

## gs4::WriterImpl::setRBFSolverDistanceMethod

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 260 · prototype

```
void gs4::WriterImpl::setRBFSolverDistanceMethod(std::uint16_t solverIndex,RBFDistanceMethod distanceMethod)
```

[Разбор связанной реализации](symbols-0066.md#sym-65835)

<a id="sym-65661"></a>

## gs4::WriterImpl::setRBFSolverNormalizeMethod

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 261 · prototype

```
void gs4::WriterImpl::setRBFSolverNormalizeMethod(std::uint16_t solverIndex,RBFNormalizeMethod normalizeMethod)
```

[Разбор связанной реализации](symbols-0066.md#sym-65836)

<a id="sym-65662"></a>

## gs4::WriterImpl::setRBFSolverFunctionType

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 262 · prototype

```
void gs4::WriterImpl::setRBFSolverFunctionType(std::uint16_t solverIndex,RBFFunctionType functionType)
```

[Разбор связанной реализации](symbols-0066.md#sym-65837)

<a id="sym-65663"></a>

## gs4::WriterImpl::setRBFSolverTwistAxis

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 263 · prototype

```
void gs4::WriterImpl::setRBFSolverTwistAxis(std::uint16_t solverIndex,TwistAxis twistAxis)
```

[Разбор связанной реализации](symbols-0066.md#sym-65838)

<a id="sym-65664"></a>

## gs4::WriterImpl::clearJointRepresentations

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 266 · prototype

```
void gs4::WriterImpl::clearJointRepresentations()
```

[Разбор связанной реализации](symbols-0066.md#sym-65839)

Комментарий исходника

```
JointBehaviorMetadataWriter
```

<a id="sym-65665"></a>

## gs4::WriterImpl::setJointTranslationRepresentation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 267 · prototype

```
void gs4::WriterImpl::setJointTranslationRepresentation(std::uint16_t jointIndex,TranslationRepresentation representation)
```

[Разбор связанной реализации](symbols-0066.md#sym-65840)

<a id="sym-65666"></a>

## gs4::WriterImpl::setJointRotationRepresentation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 268 · prototype

```
void gs4::WriterImpl::setJointRotationRepresentation(std::uint16_t jointIndex,RotationRepresentation representation)
```

[Разбор связанной реализации](symbols-0066.md#sym-65841)

<a id="sym-65667"></a>

## gs4::WriterImpl::setJointScaleRepresentation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 269 · prototype

```
void gs4::WriterImpl::setJointScaleRepresentation(std::uint16_t jointIndex,ScaleRepresentation representation)
```

[Разбор связанной реализации](symbols-0066.md#sym-65842)

<a id="sym-65668"></a>

## gs4::WriterImpl::clearTwists

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 272 · prototype

```
void gs4::WriterImpl::clearTwists()
```

[Разбор связанной реализации](symbols-0066.md#sym-65843)

Комментарий исходника

```
TwistSwingBehaviorWriter
```

<a id="sym-65669"></a>

## gs4::WriterImpl::deleteTwist

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 273 · prototype

```
void gs4::WriterImpl::deleteTwist(std::uint16_t twistIndex)
```

[Разбор связанной реализации](symbols-0066.md#sym-65844)

<a id="sym-65670"></a>

## gs4::WriterImpl::setTwistSetupTwistAxis

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 274 · prototype

```
void gs4::WriterImpl::setTwistSetupTwistAxis(std::uint16_t twistIndex,TwistAxis twistAxis)
```

[Разбор связанной реализации](symbols-0066.md#sym-65845)

<a id="sym-65671"></a>

## gs4::WriterImpl::setTwistInputControlIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 275 · prototype

```
void gs4::WriterImpl::setTwistInputControlIndices(std::uint16_t twistIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

[Разбор связанной реализации](symbols-0066.md#sym-65846)

<a id="sym-65672"></a>

## gs4::WriterImpl::setTwistOutputJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 278 · prototype

```
void gs4::WriterImpl::setTwistOutputJointIndices(std::uint16_t twistIndex,const std::uint16_t * jointIndices,std::uint16_t jointIndexCount)
```

[Разбор связанной реализации](symbols-0066.md#sym-65847)

<a id="sym-65673"></a>

## gs4::WriterImpl::setTwistBlendWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 281 · prototype

```
void gs4::WriterImpl::setTwistBlendWeights(std::uint16_t twistIndex,const float * blendWeights,std::uint16_t blendWeightCount)
```

[Разбор связанной реализации](symbols-0066.md#sym-65848)

<a id="sym-65674"></a>

## gs4::WriterImpl::clearSwings

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 282 · prototype

```
void gs4::WriterImpl::clearSwings()
```

[Разбор связанной реализации](symbols-0066.md#sym-65849)

<a id="sym-65675"></a>

## gs4::WriterImpl::deleteSwing

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 283 · prototype

```
void gs4::WriterImpl::deleteSwing(std::uint16_t swingIndex)
```

[Разбор связанной реализации](symbols-0066.md#sym-65850)

<a id="sym-65676"></a>

## gs4::WriterImpl::setSwingSetupTwistAxis

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 284 · prototype

```
void gs4::WriterImpl::setSwingSetupTwistAxis(std::uint16_t swingIndex,TwistAxis twistAxis)
```

[Разбор связанной реализации](symbols-0066.md#sym-65851)

<a id="sym-65677"></a>

## gs4::WriterImpl::setSwingInputControlIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 285 · prototype

```
void gs4::WriterImpl::setSwingInputControlIndices(std::uint16_t swingIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

[Разбор связанной реализации](symbols-0066.md#sym-65852)

<a id="sym-65678"></a>

## gs4::WriterImpl::setSwingOutputJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 288 · prototype

```
void gs4::WriterImpl::setSwingOutputJointIndices(std::uint16_t swingIndex,const std::uint16_t * jointIndices,std::uint16_t jointIndexCount)
```

[Разбор связанной реализации](symbols-0066.md#sym-65853)

<a id="sym-65679"></a>

## gs4::WriterImpl::setSwingBlendWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 291 · prototype

```
void gs4::WriterImpl::setSwingBlendWeights(std::uint16_t swingIndex,const float * blendWeights,std::uint16_t blendWeightCount)
```

[Разбор связанной реализации](symbols-0066.md#sym-65854)

<a id="sym-65680"></a>

## gs4::WriterImpl::clearMLExtData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 294 · prototype

```
void gs4::WriterImpl::clearMLExtData()
```

[Разбор связанной реализации](symbols-0066.md#sym-65855)

Комментарий исходника

```
MachineLearnedBehaviorExtWriter methods
```

<a id="sym-65681"></a>

## gs4::WriterImpl::clearMLOperationSets

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 295 · prototype

```
void gs4::WriterImpl::clearMLOperationSets(std::uint16_t mlTypeIndex)
```

[Разбор связанной реализации](symbols-0066.md#sym-65856)

<a id="sym-65682"></a>

## gs4::WriterImpl::clearMLOperations

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 296 · prototype

```
void gs4::WriterImpl::clearMLOperations(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex)
```

[Разбор связанной реализации](symbols-0066.md#sym-65857)

<a id="sym-65683"></a>

## gs4::WriterImpl::setMLOperationType

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 297 · prototype

```
void gs4::WriterImpl::setMLOperationType(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,MachineLearnedBehaviorOperationType operationType)
```

[Разбор связанной реализации](symbols-0066.md#sym-65858)

<a id="sym-65684"></a>

## gs4::WriterImpl::setMLOperationParameters

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 301 · prototype

```
void gs4::WriterImpl::setMLOperationParameters(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,const std::uint32_t * parameters,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65859)

<a id="sym-65685"></a>

## gs4::WriterImpl::setMLOperationDependencyOperationSetIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 306 · prototype

```
void gs4::WriterImpl::setMLOperationDependencyOperationSetIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,const std::uint16_t * indices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65860)

<a id="sym-65686"></a>

## gs4::WriterImpl::setMLOperationDependencyOperationIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 311 · prototype

```
void gs4::WriterImpl::setMLOperationDependencyOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,const std::uint16_t * indices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65861)

<a id="sym-65687"></a>

## gs4::WriterImpl::clearMLOperationIndicesAndLODMappings

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 316 · prototype

```
void gs4::WriterImpl::clearMLOperationIndicesAndLODMappings()
```

[Разбор связанной реализации](symbols-0066.md#sym-65862)

<a id="sym-65688"></a>

## gs4::WriterImpl::clearMLOperationIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 317 · prototype

```
void gs4::WriterImpl::clearMLOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex)
```

[Разбор связанной реализации](symbols-0066.md#sym-65863)

<a id="sym-65689"></a>

## gs4::WriterImpl::clearLODMLOperationMappings

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 318 · prototype

```
void gs4::WriterImpl::clearLODMLOperationMappings(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex)
```

[Разбор связанной реализации](symbols-0066.md#sym-65864)

<a id="sym-65690"></a>

## gs4::WriterImpl::setMLOperationIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 319 · prototype

```
void gs4::WriterImpl::setMLOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t index,const std::uint16_t * mlOperationIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65865)

<a id="sym-65691"></a>

## gs4::WriterImpl::setLODMLOperationMapping

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 324 · prototype

```
void gs4::WriterImpl::setLODMLOperationMapping(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t lod,std::uint16_t index)
```

[Разбор связанной реализации](symbols-0066.md#sym-65866)

<a id="sym-65692"></a>

## gs4::WriterImpl::setMLJointsParameterKeys

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 328 · prototype

```
void gs4::WriterImpl::setMLJointsParameterKeys(const std::uint16_t * parameterKeys,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65867)

<a id="sym-65693"></a>

## gs4::WriterImpl::setMLJointsParameterValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 329 · prototype

```
void gs4::WriterImpl::setMLJointsParameterValues(const std::uint16_t * parameterValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65868)

<a id="sym-65694"></a>

## gs4::WriterImpl::setMLJointsInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 330 · prototype

```
void gs4::WriterImpl::setMLJointsInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65869)

<a id="sym-65695"></a>

## gs4::WriterImpl::setMLJointsOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 331 · prototype

```
void gs4::WriterImpl::setMLJointsOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65870)

<a id="sym-65696"></a>

## gs4::WriterImpl::WriterImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 339 · function

```
gs4::WriterImpl::WriterImpl(MemoryResource * memRes_)
```

AST · строки 339–341

```
339 Инициализирует — : BaseImpl{memRes_}
340 Пустое тело функции.
```

<a id="sym-65697"></a>

## gs4::WriterImpl::setFileFormatGeneration

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 352 · function

```
void gs4::WriterImpl::setFileFormatGeneration(std::uint16_t generation)
```

Выполняет присваивание dna.version.generation из generation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 352–354

```
353 Записывает в dna.version.generation значение generation
```

<a id="sym-65698"></a>

## gs4::WriterImpl::setFileFormatVersion

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 357 · function

```
void gs4::WriterImpl::setFileFormatVersion(std::uint16_t version)
```

Выполняет присваивание dna.version.version из version. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 357–359

```
358 Записывает в dna.version.version значение version
```

<a id="sym-65699"></a>

## gs4::WriterImpl::setName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 362 · function

```
void gs4::WriterImpl::setName(const char * name)
```

Выполняет присваивание dna.descriptor.name из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 362–364

```
363 Записывает в dna.descriptor.name значение name
```

<a id="sym-65700"></a>

## gs4::WriterImpl::setArchetype

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 367 · function

```
void gs4::WriterImpl::setArchetype(Archetype archetype)
```

AST · строки 367–369

```
368 Записывает в dna.descriptor.archetype значение static_cast<std::uint16_t>(archetype)
```

<a id="sym-65701"></a>

## gs4::WriterImpl::setGender

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 372 · function

```
void gs4::WriterImpl::setGender(Gender gender)
```

AST · строки 372–374

```
373 Записывает в dna.descriptor.gender значение static_cast<std::uint16_t>(gender)
```

<a id="sym-65702"></a>

## gs4::WriterImpl::setAge

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 377 · function

```
void gs4::WriterImpl::setAge(std::uint16_t age)
```

Выполняет присваивание dna.descriptor.age из age. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 377–379

```
378 Записывает в dna.descriptor.age значение age
```

<a id="sym-65703"></a>

## gs4::WriterImpl::clearMetaData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 382 · function

```
void gs4::WriterImpl::clearMetaData()
```

Передаёт управление dna.descriptor.metadata.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 382–384

```
383 Вызывает dna.descriptor.metadata.clear()
```

<a id="sym-65704"></a>

## gs4::WriterImpl::setMetaData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 387 · function

```
void gs4::WriterImpl::setMetaData(const char * key,const char * value)
```

AST · строки 387–404

```
388 Операция — using CharStringPair = std::tuple<String<char>, String<char>>;
389 Объявляет — auto it = std::find_if(dna.descriptor.metadata.begin(), dna.descriptor.metadata.end(), [&key](const CharStringPair& kv) { auto& k = std::get<0>(kv); return (std::strlen(key) == k.size() && std::strncmp(k.data(), key, k.size()) == 0); });
393 Если (it == dna.descriptor.metadata.end())
394   Если (value != nullptr)
395     Вызывает dna.descriptor.metadata.emplace_back(String<char>{key, memRes}, String<char>{value, memRes})
397 Иначе
398   Если (value == nullptr)
399     Вызывает dna.descriptor.metadata.erase(it)
400   Иначе
401     Записывает в std::get<1>(*it) значение value
```

<a id="sym-65705"></a>

## gs4::WriterImpl::setMetaData::__anon223cf6cd0102

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 389 · function

```
gs4::WriterImpl::setMetaData::__anon223cf6cd0102(const CharStringPair& kv)
```

Лямбда AST · строки 389–392

```
389 Захват лямбды — [&key]
390 Объявляет — auto& k = std::get<0>(kv);
391 Возвращает (std::strlen(key) == k.size() && std::strncmp(k.data(), key, k.size()) == 0)
```

<a id="sym-65706"></a>

## gs4::WriterImpl::setTranslationUnit

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 407 · function

```
void gs4::WriterImpl::setTranslationUnit(TranslationUnit unit)
```

AST · строки 407–409

```
408 Записывает в dna.descriptor.translationUnit значение static_cast<std::uint16_t>(unit)
```

<a id="sym-65707"></a>

## gs4::WriterImpl::setRotationUnit

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 412 · function

```
void gs4::WriterImpl::setRotationUnit(RotationUnit unit)
```

AST · строки 412–414

```
413 Записывает в dna.descriptor.rotationUnit значение static_cast<std::uint16_t>(unit)
```

<a id="sym-65708"></a>

## gs4::WriterImpl::setCoordinateSystem

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 417 · function

```
void gs4::WriterImpl::setCoordinateSystem(CoordinateSystem system)
```

AST · строки 417–421

```
418 Записывает в dna.descriptor.coordinateSystem.xAxis значение static_cast<std::uint16_t>(system.x)
419 Записывает в dna.descriptor.coordinateSystem.yAxis значение static_cast<std::uint16_t>(system.y)
420 Записывает в dna.descriptor.coordinateSystem.zAxis значение static_cast<std::uint16_t>(system.z)
```

<a id="sym-65709"></a>

## gs4::WriterImpl::setRotationSequence

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 424 · function

```
void gs4::WriterImpl::setRotationSequence(RotationSequence rotationSequence)
```

Выполняет присваивание dna.descriptorExt.rotationSequence из rotationSequence. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 424–426

```
425 Записывает в dna.descriptorExt.rotationSequence значение rotationSequence
```

<a id="sym-65710"></a>

## gs4::WriterImpl::setRotationSign

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 429 · function

```
void gs4::WriterImpl::setRotationSign(const RotationSign & rotationSign)
```

Выполняет присваивание dna.descriptorExt.rotationSign из rotationSign. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 429–431

```
430 Записывает в dna.descriptorExt.rotationSign значение rotationSign
```

<a id="sym-65711"></a>

## gs4::WriterImpl::setFaceWindingOrder

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 434 · function

```
void gs4::WriterImpl::setFaceWindingOrder(FaceWindingOrder faceWindingOrder)
```

Выполняет присваивание dna.descriptorExt.faceWindingOrder из faceWindingOrder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 434–436

```
435 Записывает в dna.descriptorExt.faceWindingOrder значение faceWindingOrder
```

<a id="sym-65712"></a>

## gs4::WriterImpl::setLODCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 439 · function

```
void gs4::WriterImpl::setLODCount(std::uint16_t lodCount)
```

Выполняет присваивание dna.descriptor.lodCount из lodCount. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 439–441

```
440 Записывает в dna.descriptor.lodCount значение lodCount
```

<a id="sym-65713"></a>

## gs4::WriterImpl::setDBMaxLOD

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 444 · function

```
void gs4::WriterImpl::setDBMaxLOD(std::uint16_t lod)
```

Выполняет присваивание dna.descriptor.maxLOD из lod. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 444–446

```
445 Записывает в dna.descriptor.maxLOD значение lod
```

<a id="sym-65714"></a>

## gs4::WriterImpl::setDBComplexity

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 449 · function

```
void gs4::WriterImpl::setDBComplexity(const char * name)
```

Выполняет присваивание dna.descriptor.complexity из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 449–451

```
450 Записывает в dna.descriptor.complexity значение name
```

<a id="sym-65715"></a>

## gs4::WriterImpl::setDBName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 454 · function

```
void gs4::WriterImpl::setDBName(const char * name)
```

Выполняет присваивание dna.descriptor.dbName из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 454–456

```
455 Записывает в dna.descriptor.dbName значение name
```

<a id="sym-65716"></a>

## gs4::WriterImpl::clearGUIControlNames

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 459 · function

```
void gs4::WriterImpl::clearGUIControlNames()
```

Передаёт управление dna.definition.guiControlNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 459–461

```
460 Вызывает dna.definition.guiControlNames.clear()
```

<a id="sym-65717"></a>

## gs4::WriterImpl::setGUIControlName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 464 · function

```
void gs4::WriterImpl::setGUIControlName(std::uint16_t index,const char * name)
```

Передаёт управление setAt с аргументами dna.definition.guiControlNames, index, name. Сам вызов записан как отдельная инструкция.

AST · строки 464–466

```
465 Вызывает setAt(dna.definition.guiControlNames, index, name)
```

<a id="sym-65718"></a>

## gs4::WriterImpl::clearRawControlNames

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 469 · function

```
void gs4::WriterImpl::clearRawControlNames()
```

Передаёт управление dna.definition.rawControlNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 469–471

```
470 Вызывает dna.definition.rawControlNames.clear()
```

<a id="sym-65719"></a>

## gs4::WriterImpl::setRawControlName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 474 · function

```
void gs4::WriterImpl::setRawControlName(std::uint16_t index,const char * name)
```

Передаёт управление setAt с аргументами dna.definition.rawControlNames, index, name. Сам вызов записан как отдельная инструкция.

AST · строки 474–476

```
475 Вызывает setAt(dna.definition.rawControlNames, index, name)
```

<a id="sym-65720"></a>

## gs4::WriterImpl::clearJointNames

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 479 · function

```
void gs4::WriterImpl::clearJointNames()
```

Передаёт управление dna.definition.jointNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 479–481

```
480 Вызывает dna.definition.jointNames.clear()
```

<a id="sym-65721"></a>

## gs4::WriterImpl::setJointName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 484 · function

```
void gs4::WriterImpl::setJointName(std::uint16_t index,const char * name)
```

Передаёт управление setAt с аргументами dna.definition.jointNames, index, name. Сам вызов записан как отдельная инструкция.

AST · строки 484–486

```
485 Вызывает setAt(dna.definition.jointNames, index, name)
```

<a id="sym-65722"></a>

## gs4::WriterImpl::clearJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 489 · function

```
void gs4::WriterImpl::clearJointIndices()
```

Передаёт управление dna.definition.lodJointMapping.resetIndices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 489–491

```
490 Вызывает dna.definition.lodJointMapping.resetIndices()
```

<a id="sym-65723"></a>

## gs4::WriterImpl::setJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 494 · function

```
void gs4::WriterImpl::setJointIndices(std::uint16_t index,const std::uint16_t * jointIndices,std::uint16_t count)
```

AST · строки 494–499

```
497 Вызывает dna.definition.lodJointMapping.clearIndices(index)
498 Вызывает dna.definition.lodJointMapping.addIndices(index, jointIndices, count)
```

<a id="sym-65724"></a>

## gs4::WriterImpl::clearLODJointMappings

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 502 · function

```
void gs4::WriterImpl::clearLODJointMappings()
```

Передаёт управление dna.definition.lodJointMapping.resetLODs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 502–504

```
503 Вызывает dna.definition.lodJointMapping.resetLODs()
```

<a id="sym-65725"></a>

## gs4::WriterImpl::setLODJointMapping

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 507 · function

```
void gs4::WriterImpl::setLODJointMapping(std::uint16_t lod,std::uint16_t index)
```

Передаёт управление dna.definition.lodJointMapping.associateLODWithIndices с аргументами lod, index. Сам вызов записан как отдельная инструкция.

AST · строки 507–509

```
508 Вызывает dna.definition.lodJointMapping.associateLODWithIndices(lod, index)
```

<a id="sym-65726"></a>

## gs4::WriterImpl::setJointHierarchy

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 512 · function

```
void gs4::WriterImpl::setJointHierarchy(const std::uint16_t * jointIndices,std::uint16_t count)
```

Передаёт управление dna.definition.jointHierarchy.assign с аргументами jointIndices, jointIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 512–514

```
513 Вызывает dna.definition.jointHierarchy.assign(jointIndices, jointIndices + count)
```

<a id="sym-65727"></a>

## gs4::WriterImpl::clearBlendShapeChannelNames

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 517 · function

```
void gs4::WriterImpl::clearBlendShapeChannelNames()
```

Передаёт управление dna.definition.blendShapeChannelNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 517–519

```
518 Вызывает dna.definition.blendShapeChannelNames.clear()
```

<a id="sym-65728"></a>

## gs4::WriterImpl::setBlendShapeChannelName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 522 · function

```
void gs4::WriterImpl::setBlendShapeChannelName(std::uint16_t index,const char * name)
```

Передаёт управление setAt с аргументами dna.definition.blendShapeChannelNames, index, name. Сам вызов записан как отдельная инструкция.

AST · строки 522–524

```
523 Вызывает setAt(dna.definition.blendShapeChannelNames, index, name)
```

<a id="sym-65729"></a>

## gs4::WriterImpl::clearBlendShapeChannelIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 527 · function

```
void gs4::WriterImpl::clearBlendShapeChannelIndices()
```

Передаёт управление dna.definition.lodBlendShapeMapping.resetIndices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 527–529

```
528 Вызывает dna.definition.lodBlendShapeMapping.resetIndices()
```

<a id="sym-65730"></a>

## gs4::WriterImpl::setBlendShapeChannelIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 532 · function

```
void gs4::WriterImpl::setBlendShapeChannelIndices(std::uint16_t index,const std::uint16_t * blendShapeChannelIndices,std::uint16_t count)
```

AST · строки 532–537

```
535 Вызывает dna.definition.lodBlendShapeMapping.clearIndices(index)
536 Вызывает dna.definition.lodBlendShapeMapping.addIndices(index, blendShapeChannelIndices, count)
```

<a id="sym-65731"></a>

## gs4::WriterImpl::clearLODBlendShapeChannelMappings

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 540 · function

```
void gs4::WriterImpl::clearLODBlendShapeChannelMappings()
```

Передаёт управление dna.definition.lodBlendShapeMapping.resetLODs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 540–542

```
541 Вызывает dna.definition.lodBlendShapeMapping.resetLODs()
```

<a id="sym-65732"></a>

## gs4::WriterImpl::setLODBlendShapeChannelMapping

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 545 · function

```
void gs4::WriterImpl::setLODBlendShapeChannelMapping(std::uint16_t lod,std::uint16_t index)
```

Передаёт управление dna.definition.lodBlendShapeMapping.associateLODWithIndices с аргументами lod, index. Сам вызов записан как отдельная инструкция.

AST · строки 545–547

```
546 Вызывает dna.definition.lodBlendShapeMapping.associateLODWithIndices(lod, index)
```

<a id="sym-65733"></a>

## gs4::WriterImpl::clearAnimatedMapNames

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 550 · function

```
void gs4::WriterImpl::clearAnimatedMapNames()
```

Передаёт управление dna.definition.animatedMapNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 550–552

```
551 Вызывает dna.definition.animatedMapNames.clear()
```

<a id="sym-65734"></a>

## gs4::WriterImpl::setAnimatedMapName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 555 · function

```
void gs4::WriterImpl::setAnimatedMapName(std::uint16_t index,const char * name)
```

Передаёт управление setAt с аргументами dna.definition.animatedMapNames, index, name. Сам вызов записан как отдельная инструкция.

AST · строки 555–557

```
556 Вызывает setAt(dna.definition.animatedMapNames, index, name)
```

<a id="sym-65735"></a>

## gs4::WriterImpl::clearAnimatedMapIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 560 · function

```
void gs4::WriterImpl::clearAnimatedMapIndices()
```

Передаёт управление dna.definition.lodAnimatedMapMapping.resetIndices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 560–562

```
561 Вызывает dna.definition.lodAnimatedMapMapping.resetIndices()
```

<a id="sym-65736"></a>

## gs4::WriterImpl::setAnimatedMapIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 565 · function

```
void gs4::WriterImpl::setAnimatedMapIndices(std::uint16_t index,const std::uint16_t * animatedMapIndices,std::uint16_t count)
```

AST · строки 565–570

```
568 Вызывает dna.definition.lodAnimatedMapMapping.clearIndices(index)
569 Вызывает dna.definition.lodAnimatedMapMapping.addIndices(index, animatedMapIndices, count)
```

<a id="sym-65737"></a>

## gs4::WriterImpl::clearLODAnimatedMapMappings

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 573 · function

```
void gs4::WriterImpl::clearLODAnimatedMapMappings()
```

Передаёт управление dna.definition.lodAnimatedMapMapping.resetLODs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 573–575

```
574 Вызывает dna.definition.lodAnimatedMapMapping.resetLODs()
```

<a id="sym-65738"></a>

## gs4::WriterImpl::setLODAnimatedMapMapping

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 578 · function

```
void gs4::WriterImpl::setLODAnimatedMapMapping(std::uint16_t lod,std::uint16_t index)
```

Передаёт управление dna.definition.lodAnimatedMapMapping.associateLODWithIndices с аргументами lod, index. Сам вызов записан как отдельная инструкция.

AST · строки 578–580

```
579 Вызывает dna.definition.lodAnimatedMapMapping.associateLODWithIndices(lod, index)
```

<a id="sym-65739"></a>

## gs4::WriterImpl::clearMeshNames

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 583 · function

```
void gs4::WriterImpl::clearMeshNames()
```

Передаёт управление dna.definition.meshNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 583–585

```
584 Вызывает dna.definition.meshNames.clear()
```

<a id="sym-65740"></a>

## gs4::WriterImpl::setMeshName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 588 · function

```
void gs4::WriterImpl::setMeshName(std::uint16_t index,const char * name)
```

Передаёт управление setAt с аргументами dna.definition.meshNames, index, name. Сам вызов записан как отдельная инструкция.

AST · строки 588–590

```
589 Вызывает setAt(dna.definition.meshNames, index, name)
```

<a id="sym-65741"></a>

## gs4::WriterImpl::clearMeshIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 593 · function

```
void gs4::WriterImpl::clearMeshIndices()
```

Передаёт управление dna.definition.lodMeshMapping.resetIndices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 593–595

```
594 Вызывает dna.definition.lodMeshMapping.resetIndices()
```

<a id="sym-65742"></a>

## gs4::WriterImpl::setMeshIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 598 · function

```
void gs4::WriterImpl::setMeshIndices(std::uint16_t index,const std::uint16_t * meshIndices,std::uint16_t count)
```

AST · строки 598–601

```
599 Вызывает dna.definition.lodMeshMapping.clearIndices(index)
600 Вызывает dna.definition.lodMeshMapping.addIndices(index, meshIndices, count)
```

<a id="sym-65743"></a>

## gs4::WriterImpl::clearLODMeshMappings

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 604 · function

```
void gs4::WriterImpl::clearLODMeshMappings()
```

Передаёт управление dna.definition.lodMeshMapping.resetLODs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 604–606

```
605 Вызывает dna.definition.lodMeshMapping.resetLODs()
```

<a id="sym-65744"></a>

## gs4::WriterImpl::setLODMeshMapping

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 609 · function

```
void gs4::WriterImpl::setLODMeshMapping(std::uint16_t lod,std::uint16_t index)
```

Передаёт управление dna.definition.lodMeshMapping.associateLODWithIndices с аргументами lod, index. Сам вызов записан как отдельная инструкция.

AST · строки 609–611

```
610 Вызывает dna.definition.lodMeshMapping.associateLODWithIndices(lod, index)
```

<a id="sym-65745"></a>

## gs4::WriterImpl::clearMeshBlendShapeChannelMappings

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 614 · function

```
void gs4::WriterImpl::clearMeshBlendShapeChannelMappings()
```

Передаёт управление dna.definition.meshBlendShapeChannelMapping.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 614–616

```
615 Вызывает dna.definition.meshBlendShapeChannelMapping.clear()
```

<a id="sym-65746"></a>

## gs4::WriterImpl::setMeshBlendShapeChannelMapping

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 619 · function

```
void gs4::WriterImpl::setMeshBlendShapeChannelMapping(std::uint32_t index,std::uint16_t meshIndex,std::uint16_t blendShapeChannelIndex)
```

Передаёт управление dna.definition.meshBlendShapeChannelMapping.set с аргументами index, meshIndex, blendShapeChannelIndex. Сам вызов записан как отдельная инструкция.

AST · строки 619–623

```
622 Вызывает dna.definition.meshBlendShapeChannelMapping.set(index, meshIndex, blendShapeChannelIndex)
```

<a id="sym-65747"></a>

## gs4::WriterImpl::setNeutralJointTranslations

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 626 · function

```
void gs4::WriterImpl::setNeutralJointTranslations(const Vector3 * translations,std::uint16_t count)
```

Передаёт управление dna.definition.neutralJointTranslations.assign с аргументами translations, translations + count. Сам вызов записан как отдельная инструкция.

AST · строки 626–628

```
627 Вызывает dna.definition.neutralJointTranslations.assign(translations, translations + count)
```

<a id="sym-65748"></a>

## gs4::WriterImpl::setNeutralJointRotations

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 631 · function

```
void gs4::WriterImpl::setNeutralJointRotations(const Vector3 * rotations,std::uint16_t count)
```

Передаёт управление dna.definition.neutralJointRotations.assign с аргументами rotations, rotations + count. Сам вызов записан как отдельная инструкция.

AST · строки 631–633

```
632 Вызывает dna.definition.neutralJointRotations.assign(rotations, rotations + count)
```

<a id="sym-65749"></a>

## gs4::WriterImpl::setGUIToRawInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 636 · function

```
void gs4::WriterImpl::setGUIToRawInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

Передаёт управление dna.behavior.controls.conditionals.inputIndices.assign с аргументами inputIndices, inputIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 636–638

```
637 Вызывает dna.behavior.controls.conditionals.inputIndices.assign(inputIndices, inputIndices + count)
```

<a id="sym-65750"></a>

## gs4::WriterImpl::setGUIToRawOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 641 · function

```
void gs4::WriterImpl::setGUIToRawOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

Передаёт управление dna.behavior.controls.conditionals.outputIndices.assign с аргументами outputIndices, outputIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 641–643

```
642 Вызывает dna.behavior.controls.conditionals.outputIndices.assign(outputIndices, outputIndices + count)
```

<a id="sym-65751"></a>

## gs4::WriterImpl::setGUIToRawFromValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 646 · function

```
void gs4::WriterImpl::setGUIToRawFromValues(const float * fromValues,std::uint16_t count)
```

Передаёт управление dna.behavior.controls.conditionals.fromValues.assign с аргументами fromValues, fromValues + count. Сам вызов записан как отдельная инструкция.

AST · строки 646–648

```
647 Вызывает dna.behavior.controls.conditionals.fromValues.assign(fromValues, fromValues + count)
```

<a id="sym-65752"></a>

## gs4::WriterImpl::setGUIToRawToValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 651 · function

```
void gs4::WriterImpl::setGUIToRawToValues(const float * toValues,std::uint16_t count)
```

Передаёт управление dna.behavior.controls.conditionals.toValues.assign с аргументами toValues, toValues + count. Сам вызов записан как отдельная инструкция.

AST · строки 651–653

```
652 Вызывает dna.behavior.controls.conditionals.toValues.assign(toValues, toValues + count)
```

<a id="sym-65753"></a>

## gs4::WriterImpl::setGUIToRawSlopeValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 656 · function

```
void gs4::WriterImpl::setGUIToRawSlopeValues(const float * slopeValues,std::uint16_t count)
```

Передаёт управление dna.behavior.controls.conditionals.slopeValues.assign с аргументами slopeValues, slopeValues + count. Сам вызов записан как отдельная инструкция.

AST · строки 656–658

```
657 Вызывает dna.behavior.controls.conditionals.slopeValues.assign(slopeValues, slopeValues + count)
```

<a id="sym-65754"></a>

## gs4::WriterImpl::setGUIToRawCutValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 661 · function

```
void gs4::WriterImpl::setGUIToRawCutValues(const float * cutValues,std::uint16_t count)
```

Передаёт управление dna.behavior.controls.conditionals.cutValues.assign с аргументами cutValues, cutValues + count. Сам вызов записан как отдельная инструкция.

AST · строки 661–663

```
662 Вызывает dna.behavior.controls.conditionals.cutValues.assign(cutValues, cutValues + count)
```

<a id="sym-65755"></a>

## gs4::WriterImpl::setPSDCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 666 · function

```
void gs4::WriterImpl::setPSDCount(std::uint16_t count)
```

Выполняет присваивание dna.behavior.controls.psdCount из count. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 666–668

```
667 Записывает в dna.behavior.controls.psdCount значение count
```

<a id="sym-65756"></a>

## gs4::WriterImpl::setPSDRowIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 671 · function

```
void gs4::WriterImpl::setPSDRowIndices(const std::uint16_t * rowIndices,std::uint16_t count)
```

Передаёт управление dna.behavior.controls.psds.rows.assign с аргументами rowIndices, rowIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 671–673

```
672 Вызывает dna.behavior.controls.psds.rows.assign(rowIndices, rowIndices + count)
```

<a id="sym-65757"></a>

## gs4::WriterImpl::setPSDColumnIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 676 · function

```
void gs4::WriterImpl::setPSDColumnIndices(const std::uint16_t * columnIndices,std::uint16_t count)
```

Передаёт управление dna.behavior.controls.psds.columns.assign с аргументами columnIndices, columnIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 676–678

```
677 Вызывает dna.behavior.controls.psds.columns.assign(columnIndices, columnIndices + count)
```

<a id="sym-65758"></a>

## gs4::WriterImpl::setPSDValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 681 · function

```
void gs4::WriterImpl::setPSDValues(const float * weights,std::uint16_t count)
```

Передаёт управление dna.behavior.controls.psds.values.assign с аргументами weights, weights + count. Сам вызов записан как отдельная инструкция.

AST · строки 681–683

```
682 Вызывает dna.behavior.controls.psds.values.assign(weights, weights + count)
```

<a id="sym-65759"></a>

## gs4::WriterImpl::setJointRowCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 686 · function

```
void gs4::WriterImpl::setJointRowCount(std::uint16_t rowCount)
```

Выполняет присваивание dna.behavior.joints.rowCount из rowCount. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 686–688

```
687 Записывает в dna.behavior.joints.rowCount значение rowCount
```

<a id="sym-65760"></a>

## gs4::WriterImpl::setJointColumnCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 691 · function

```
void gs4::WriterImpl::setJointColumnCount(std::uint16_t columnCount)
```

Выполняет присваивание dna.behavior.joints.colCount из columnCount. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 691–693

```
692 Записывает в dna.behavior.joints.colCount значение columnCount
```

<a id="sym-65761"></a>

## gs4::WriterImpl::clearJointGroups

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 696 · function

```
void gs4::WriterImpl::clearJointGroups()
```

Передаёт управление dna.behavior.joints.jointGroups.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 696–698

```
697 Вызывает dna.behavior.joints.jointGroups.clear()
```

<a id="sym-65762"></a>

## gs4::WriterImpl::deleteJointGroup

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 701 · function

```
void gs4::WriterImpl::deleteJointGroup(std::uint16_t jointGroupIndex)
```

AST · строки 701–706

```
702 Если (jointGroupIndex < dna.behavior.joints.jointGroups.size())
703   Объявляет — auto it = extd::advanced(dna.behavior.joints.jointGroups.begin(), jointGroupIndex);
704   Вызывает dna.behavior.joints.jointGroups.erase(it)
```

<a id="sym-65763"></a>

## gs4::WriterImpl::setJointGroupLODs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 709 · function

```
void gs4::WriterImpl::setJointGroupLODs(std::uint16_t jointGroupIndex,const std::uint16_t * lods,std::uint16_t count)
```

AST · строки 709–714

```
712 Объявляет — auto& jointGroup = getAt(dna.behavior.joints.jointGroups, jointGroupIndex);
713 Вызывает jointGroup.lods.assign(lods, lods + count)
```

<a id="sym-65764"></a>

## gs4::WriterImpl::setJointGroupInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 717 · function

```
void gs4::WriterImpl::setJointGroupInputIndices(std::uint16_t jointGroupIndex,const std::uint16_t * inputIndices,std::uint16_t count)
```

AST · строки 717–722

```
720 Объявляет — auto& jointGroup = getAt(dna.behavior.joints.jointGroups, jointGroupIndex);
721 Вызывает jointGroup.inputIndices.assign(inputIndices, inputIndices + count)
```

<a id="sym-65765"></a>

## gs4::WriterImpl::setJointGroupOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 725 · function

```
void gs4::WriterImpl::setJointGroupOutputIndices(std::uint16_t jointGroupIndex,const std::uint16_t * outputIndices,std::uint16_t count)
```

AST · строки 725–730

```
728 Объявляет — auto& jointGroup = getAt(dna.behavior.joints.jointGroups, jointGroupIndex);
729 Вызывает jointGroup.outputIndices.assign(outputIndices, outputIndices + count)
```

<a id="sym-65766"></a>

## gs4::WriterImpl::setJointGroupValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 733 · function

```
void gs4::WriterImpl::setJointGroupValues(std::uint16_t jointGroupIndex,const float * values,std::uint32_t count)
```

AST · строки 733–738

```
736 Объявляет — auto& jointGroup = getAt(dna.behavior.joints.jointGroups, jointGroupIndex);
737 Вызывает jointGroup.values.assign(values, values + count)
```

<a id="sym-65767"></a>

## gs4::WriterImpl::setJointGroupJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 741 · function

```
void gs4::WriterImpl::setJointGroupJointIndices(std::uint16_t jointGroupIndex,const std::uint16_t * jointIndices,std::uint16_t count)
```

AST · строки 741–746

```
744 Объявляет — auto& jointGroup = getAt(dna.behavior.joints.jointGroups, jointGroupIndex);
745 Вызывает jointGroup.jointIndices.assign(jointIndices, jointIndices + count)
```

<a id="sym-65768"></a>

## gs4::WriterImpl::setBlendShapeChannelLODs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 749 · function

```
void gs4::WriterImpl::setBlendShapeChannelLODs(const std::uint16_t * lods,std::uint16_t count)
```

Передаёт управление dna.behavior.blendShapeChannels.lods.assign с аргументами lods, lods + count. Сам вызов записан как отдельная инструкция.

AST · строки 749–751

```
750 Вызывает dna.behavior.blendShapeChannels.lods.assign(lods, lods + count)
```

<a id="sym-65769"></a>

## gs4::WriterImpl::setBlendShapeChannelInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 754 · function

```
void gs4::WriterImpl::setBlendShapeChannelInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

Передаёт управление dna.behavior.blendShapeChannels.inputIndices.assign с аргументами inputIndices, inputIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 754–756

```
755 Вызывает dna.behavior.blendShapeChannels.inputIndices.assign(inputIndices, inputIndices + count)
```

<a id="sym-65770"></a>

## gs4::WriterImpl::setBlendShapeChannelOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 759 · function

```
void gs4::WriterImpl::setBlendShapeChannelOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

Передаёт управление dna.behavior.blendShapeChannels.outputIndices.assign с аргументами outputIndices, outputIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 759–761

```
760 Вызывает dna.behavior.blendShapeChannels.outputIndices.assign(outputIndices, outputIndices + count)
```

<a id="sym-65771"></a>

## gs4::WriterImpl::setAnimatedMapLODs

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 764 · function

```
void gs4::WriterImpl::setAnimatedMapLODs(const std::uint16_t * lods,std::uint16_t count)
```

Передаёт управление dna.behavior.animatedMaps.lods.assign с аргументами lods, lods + count. Сам вызов записан как отдельная инструкция.

AST · строки 764–766

```
765 Вызывает dna.behavior.animatedMaps.lods.assign(lods, lods + count)
```

<a id="sym-65772"></a>

## gs4::WriterImpl::setAnimatedMapInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 769 · function

```
void gs4::WriterImpl::setAnimatedMapInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

Передаёт управление dna.behavior.animatedMaps.conditionals.inputIndices.assign с аргументами inputIndices, inputIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 769–771

```
770 Вызывает dna.behavior.animatedMaps.conditionals.inputIndices.assign(inputIndices, inputIndices + count)
```

<a id="sym-65773"></a>

## gs4::WriterImpl::setAnimatedMapOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 774 · function

```
void gs4::WriterImpl::setAnimatedMapOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

Передаёт управление dna.behavior.animatedMaps.conditionals.outputIndices.assign с аргументами outputIndices, outputIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 774–776

```
775 Вызывает dna.behavior.animatedMaps.conditionals.outputIndices.assign(outputIndices, outputIndices + count)
```

<a id="sym-65774"></a>

## gs4::WriterImpl::setAnimatedMapFromValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 779 · function

```
void gs4::WriterImpl::setAnimatedMapFromValues(const float * fromValues,std::uint16_t count)
```

Передаёт управление dna.behavior.animatedMaps.conditionals.fromValues.assign с аргументами fromValues, fromValues + count. Сам вызов записан как отдельная инструкция.

AST · строки 779–781

```
780 Вызывает dna.behavior.animatedMaps.conditionals.fromValues.assign(fromValues, fromValues + count)
```

<a id="sym-65775"></a>

## gs4::WriterImpl::setAnimatedMapToValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 784 · function

```
void gs4::WriterImpl::setAnimatedMapToValues(const float * toValues,std::uint16_t count)
```

Передаёт управление dna.behavior.animatedMaps.conditionals.toValues.assign с аргументами toValues, toValues + count. Сам вызов записан как отдельная инструкция.

AST · строки 784–786

```
785 Вызывает dna.behavior.animatedMaps.conditionals.toValues.assign(toValues, toValues + count)
```

<a id="sym-65776"></a>

## gs4::WriterImpl::setAnimatedMapSlopeValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 789 · function

```
void gs4::WriterImpl::setAnimatedMapSlopeValues(const float * slopeValues,std::uint16_t count)
```

Передаёт управление dna.behavior.animatedMaps.conditionals.slopeValues.assign с аргументами slopeValues, slopeValues + count. Сам вызов записан как отдельная инструкция.

AST · строки 789–791

```
790 Вызывает dna.behavior.animatedMaps.conditionals.slopeValues.assign(slopeValues, slopeValues + count)
```

<a id="sym-65777"></a>

## gs4::WriterImpl::setAnimatedMapCutValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 794 · function

```
void gs4::WriterImpl::setAnimatedMapCutValues(const float * cutValues,std::uint16_t count)
```

Передаёт управление dna.behavior.animatedMaps.conditionals.cutValues.assign с аргументами cutValues, cutValues + count. Сам вызов записан как отдельная инструкция.

AST · строки 794–796

```
795 Вызывает dna.behavior.animatedMaps.conditionals.cutValues.assign(cutValues, cutValues + count)
```

<a id="sym-65778"></a>

## gs4::WriterImpl::clearMeshes

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 799 · function

```
void gs4::WriterImpl::clearMeshes()
```

Передаёт управление dna.geometry.meshes.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 799–801

```
800 Вызывает dna.geometry.meshes.clear()
```

<a id="sym-65779"></a>

## gs4::WriterImpl::deleteMesh

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 804 · function

```
void gs4::WriterImpl::deleteMesh(std::uint16_t meshIndex)
```

AST · строки 804–809

```
805 Если (meshIndex < dna.geometry.meshes.size())
806   Объявляет — auto it = extd::advanced(dna.geometry.meshes.begin(), meshIndex);
807   Вызывает dna.geometry.meshes.erase(it)
```

<a id="sym-65780"></a>

## gs4::WriterImpl::setVertexPositions

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 812 · function

```
void gs4::WriterImpl::setVertexPositions(std::uint16_t meshIndex,const Position * positions,std::uint32_t count)
```

AST · строки 812–815

```
813 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
814 Вызывает mesh.positions.assign(positions, positions + count)
```

<a id="sym-65781"></a>

## gs4::WriterImpl::setVertexTextureCoordinates

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 818 · function

```
void gs4::WriterImpl::setVertexTextureCoordinates(std::uint16_t meshIndex,const TextureCoordinate * textureCoordinates,std::uint32_t count)
```

AST · строки 818–830

```
821 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
822 Объявляет — auto& destination = mesh.textureCoordinates;
823 Вызывает destination.clear()
824 Вызывает destination.us.resize_uninitialized(count)
825 Вызывает destination.vs.resize_uninitialized(count)
826 Цикл — for (std::size_t i = 0ul; i < count; ++i)
827   Записывает в destination.us[i] значение textureCoordinates[i].u
828   Записывает в destination.vs[i] значение textureCoordinates[i].v
```

<a id="sym-65782"></a>

## gs4::WriterImpl::setVertexNormals

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 833 · function

```
void gs4::WriterImpl::setVertexNormals(std::uint16_t meshIndex,const Normal * normals,std::uint32_t count)
```

AST · строки 833–836

```
834 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
835 Вызывает mesh.normals.assign(normals, normals + count)
```

<a id="sym-65783"></a>

## gs4::WriterImpl::setVertexLayouts

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 839 · function

```
void gs4::WriterImpl::setVertexLayouts(std::uint16_t meshIndex,const VertexLayout * layouts,std::uint32_t count)
```

AST · строки 839–851

```
840 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
841 Объявляет — auto& destination = mesh.layouts;
842 Вызывает destination.clear()
843 Вызывает destination.positions.resize_uninitialized(count)
844 Вызывает destination.textureCoordinates.resize_uninitialized(count)
845 Вызывает destination.normals.resize_uninitialized(count)
846 Цикл — for (std::size_t i = 0ul; i < count; ++i)
847   Записывает в destination.positions[i] значение layouts[i].position
848   Записывает в destination.textureCoordinates[i] значение layouts[i].textureCoordinate
849   Записывает в destination.normals[i] значение layouts[i].normal
```

<a id="sym-65784"></a>

## gs4::WriterImpl::clearFaceVertexLayoutIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 854 · function

```
void gs4::WriterImpl::clearFaceVertexLayoutIndices(std::uint16_t meshIndex)
```

AST · строки 854–858

```
855 Если (meshIndex < dna.geometry.meshes.size())
856   Вызывает dna.geometry.meshes[meshIndex].faces.clear()
```

<a id="sym-65785"></a>

## gs4::WriterImpl::setFaceVertexLayoutIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 861 · function

```
void gs4::WriterImpl::setFaceVertexLayoutIndices(std::uint16_t meshIndex,std::uint32_t faceIndex,const std::uint32_t * layoutIndices,std::uint32_t count)
```

AST · строки 861–868

```
865 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
866 Объявляет — auto& face = getAt(mesh.faces, faceIndex);
867 Вызывает face.layoutIndices.assign(layoutIndices, layoutIndices + count)
```

<a id="sym-65786"></a>

## gs4::WriterImpl::setMaximumInfluencePerVertex

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 871 · function

```
void gs4::WriterImpl::setMaximumInfluencePerVertex(std::uint16_t meshIndex,std::uint16_t maxInfluenceCount)
```

AST · строки 871–874

```
872 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
873 Записывает в mesh.maximumInfluencePerVertex значение maxInfluenceCount
```

<a id="sym-65787"></a>

## gs4::WriterImpl::clearSkinWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 877 · function

```
void gs4::WriterImpl::clearSkinWeights(std::uint16_t meshIndex)
```

AST · строки 877–881

```
878 Если (meshIndex < dna.geometry.meshes.size())
879   Вызывает dna.geometry.meshes[meshIndex].skinWeights.clear()
```

<a id="sym-65788"></a>

## gs4::WriterImpl::setSkinWeightsValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 884 · function

```
void gs4::WriterImpl::setSkinWeightsValues(std::uint16_t meshIndex,std::uint32_t vertexIndex,const float * weights,std::uint16_t count)
```

AST · строки 884–891

```
888 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
889 Объявляет — auto& vertexSkinWeights = getAt(mesh.skinWeights, vertexIndex);
890 Вызывает vertexSkinWeights.weights.assign(weights, weights + count)
```

<a id="sym-65789"></a>

## gs4::WriterImpl::setSkinWeightsJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 894 · function

```
void gs4::WriterImpl::setSkinWeightsJointIndices(std::uint16_t meshIndex,std::uint32_t vertexIndex,const std::uint16_t * jointIndices,std::uint16_t count)
```

AST · строки 894–901

```
898 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
899 Объявляет — auto& vertexSkinWeights = getAt(mesh.skinWeights, vertexIndex);
900 Вызывает vertexSkinWeights.jointIndices.assign(jointIndices, jointIndices + count)
```

<a id="sym-65790"></a>

## gs4::WriterImpl::clearBlendShapeTargets

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 904 · function

```
void gs4::WriterImpl::clearBlendShapeTargets(std::uint16_t meshIndex)
```

AST · строки 904–908

```
905 Если (meshIndex < dna.geometry.meshes.size())
906   Вызывает dna.geometry.meshes[meshIndex].blendShapeTargets.clear()
```

<a id="sym-65791"></a>

## gs4::WriterImpl::setBlendShapeChannelIndex

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 911 · function

```
void gs4::WriterImpl::setBlendShapeChannelIndex(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,std::uint16_t blendShapeChannelIndex)
```

AST · строки 911–917

```
914 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
915 Объявляет — auto& blendShapeTarget = getAt(mesh.blendShapeTargets, blendShapeTargetIndex);
916 Записывает в blendShapeTarget.blendShapeChannelIndex значение blendShapeChannelIndex
```

<a id="sym-65792"></a>

## gs4::WriterImpl::setBlendShapeTargetDeltas

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 920 · function

```
void gs4::WriterImpl::setBlendShapeTargetDeltas(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,const Delta * deltas,std::uint32_t count)
```

AST · строки 920–927

```
924 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
925 Объявляет — auto& blendShapeTarget = getAt(mesh.blendShapeTargets, blendShapeTargetIndex);
926 Вызывает blendShapeTarget.deltas.assign(deltas, deltas + count)
```

<a id="sym-65793"></a>

## gs4::WriterImpl::setBlendShapeTargetVertexIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 930 · function

```
void gs4::WriterImpl::setBlendShapeTargetVertexIndices(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,const std::uint32_t * vertexIndices,std::uint32_t count)
```

AST · строки 930–937

```
934 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
935 Объявляет — auto& blendShapeTarget = getAt(mesh.blendShapeTargets, blendShapeTargetIndex);
936 Вызывает blendShapeTarget.vertexIndices.assign(vertexIndices, vertexIndices + count)
```

<a id="sym-65794"></a>

## gs4::WriterImpl::clearMLControlNames

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 940 · function

```
void gs4::WriterImpl::clearMLControlNames()
```

Передаёт управление dna.machineLearnedBehavior.mlControlNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 940–942

```
941 Вызывает dna.machineLearnedBehavior.mlControlNames.clear()
```

<a id="sym-65795"></a>

## gs4::WriterImpl::setMLControlName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 945 · function

```
void gs4::WriterImpl::setMLControlName(std::uint16_t index,const char * name)
```

Передаёт управление setAt с аргументами dna.machineLearnedBehavior.mlControlNames, index, name. Сам вызов записан как отдельная инструкция.

AST · строки 945–947

```
946 Вызывает setAt(dna.machineLearnedBehavior.mlControlNames, index, name)
```

<a id="sym-65796"></a>

## gs4::WriterImpl::clearNeuralNetworks

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 950 · function

```
void gs4::WriterImpl::clearNeuralNetworks()
```

Передаёт управление dna.machineLearnedBehavior.neuralNetworks.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 950–952

```
951 Вызывает dna.machineLearnedBehavior.neuralNetworks.clear()
```

<a id="sym-65797"></a>

## gs4::WriterImpl::clearNeuralNetworkIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 955 · function

```
void gs4::WriterImpl::clearNeuralNetworkIndices()
```

Передаёт управление dna.machineLearnedBehavior.lodNeuralNetworkMapping.resetIndices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 955–957

```
956 Вызывает dna.machineLearnedBehavior.lodNeuralNetworkMapping.resetIndices()
```

<a id="sym-65798"></a>

## gs4::WriterImpl::setNeuralNetworkIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 960 · function

```
void gs4::WriterImpl::setNeuralNetworkIndices(std::uint16_t index,const std::uint16_t * netIndices,std::uint16_t count)
```

AST · строки 960–965

```
963 Вызывает dna.machineLearnedBehavior.lodNeuralNetworkMapping.clearIndices(index)
964 Вызывает dna.machineLearnedBehavior.lodNeuralNetworkMapping.addIndices(index, netIndices, count)
```

<a id="sym-65799"></a>

## gs4::WriterImpl::clearLODNeuralNetworkMappings

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 968 · function

```
void gs4::WriterImpl::clearLODNeuralNetworkMappings()
```

Передаёт управление dna.machineLearnedBehavior.lodNeuralNetworkMapping.resetLODs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 968–970

```
969 Вызывает dna.machineLearnedBehavior.lodNeuralNetworkMapping.resetLODs()
```

<a id="sym-65800"></a>

## gs4::WriterImpl::setLODNeuralNetworkMapping

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 973 · function

```
void gs4::WriterImpl::setLODNeuralNetworkMapping(std::uint16_t lod,std::uint16_t index)
```

Передаёт управление dna.machineLearnedBehavior.lodNeuralNetworkMapping.associateLODWithIndices с аргументами lod, index. Сам вызов записан как отдельная инструкция.

AST · строки 973–975

```
974 Вызывает dna.machineLearnedBehavior.lodNeuralNetworkMapping.associateLODWithIndices(lod, index)
```

<a id="sym-65801"></a>

## gs4::WriterImpl::clearMeshRegionNames

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 978 · function

```
void gs4::WriterImpl::clearMeshRegionNames()
```

Передаёт управление dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 978–980

```
979 Вызывает dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames.clear()
```

<a id="sym-65802"></a>

## gs4::WriterImpl::clearMeshRegionNames

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 983 · function

```
void gs4::WriterImpl::clearMeshRegionNames(std::uint16_t meshIndex)
```

AST · строки 983–987

```
984 Если (meshIndex < dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames.size())
985   Вызывает dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames[meshIndex].clear()
```

<a id="sym-65803"></a>

## gs4::WriterImpl::setMeshRegionName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 990 · function

```
void gs4::WriterImpl::setMeshRegionName(std::uint16_t meshIndex,std::uint16_t regionIndex,const char * name)
```

AST · строки 990–993

```
991 Объявляет — auto& meshRegionNames = getAt(dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames, meshIndex);
992 Вызывает setAt(meshRegionNames, regionIndex, name)
```

<a id="sym-65804"></a>

## gs4::WriterImpl::clearNeuralNetworkIndicesPerMeshRegion

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 996 · function

```
void gs4::WriterImpl::clearNeuralNetworkIndicesPerMeshRegion()
```

Передаёт управление dna.machineLearnedBehavior.neuralNetworkToMeshRegion.indices.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 996–998

```
997 Вызывает dna.machineLearnedBehavior.neuralNetworkToMeshRegion.indices.clear()
```

<a id="sym-65805"></a>

## gs4::WriterImpl::setNeuralNetworkIndicesForMeshRegion

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1001 · function

```
void gs4::WriterImpl::setNeuralNetworkIndicesForMeshRegion(std::uint16_t meshIndex,std::uint16_t regionIndex,const std::uint16_t * netIndices,std::uint16_t count)
```

AST · строки 1001–1008

```
1005 Объявляет — auto& neuralNetworkToMeshRegionIndices = getAt(dna.machineLearnedBehavior.neuralNetworkToMeshRegion.indices, meshIndex);
1006 Объявляет — auto& region = getAt(neuralNetworkToMeshRegionIndices, regionIndex);
1007 Вызывает region.assign(netIndices, netIndices + count)
```

<a id="sym-65806"></a>

## gs4::WriterImpl::deleteNeuralNetwork

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1011 · function

```
void gs4::WriterImpl::deleteNeuralNetwork(std::uint16_t netIndex)
```

AST · строки 1011–1016

```
1012 Если (netIndex < dna.machineLearnedBehavior.neuralNetworks.size())
1013   Объявляет — auto it = extd::advanced(dna.machineLearnedBehavior.neuralNetworks.begin(), netIndex);
1014   Вызывает dna.machineLearnedBehavior.neuralNetworks.erase(it)
```

<a id="sym-65807"></a>

## gs4::WriterImpl::setNeuralNetworkInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1019 · function

```
void gs4::WriterImpl::setNeuralNetworkInputIndices(std::uint16_t netIndex,const std::uint16_t * inputIndices,std::uint16_t count)
```

AST · строки 1019–1024

```
1022 Объявляет — auto& neuralNet = getAt(dna.machineLearnedBehavior.neuralNetworks, netIndex);
1023 Вызывает neuralNet.inputIndices.assign(inputIndices, inputIndices + count)
```

<a id="sym-65808"></a>

## gs4::WriterImpl::setNeuralNetworkOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1027 · function

```
void gs4::WriterImpl::setNeuralNetworkOutputIndices(std::uint16_t netIndex,const std::uint16_t * outputIndices,std::uint16_t count)
```

AST · строки 1027–1032

```
1030 Объявляет — auto& neuralNet = getAt(dna.machineLearnedBehavior.neuralNetworks, netIndex);
1031 Вызывает neuralNet.outputIndices.assign(outputIndices, outputIndices + count)
```

<a id="sym-65809"></a>

## gs4::WriterImpl::clearNeuralNetworkLayers

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1035 · function

```
void gs4::WriterImpl::clearNeuralNetworkLayers(std::uint16_t netIndex)
```

AST · строки 1035–1038

```
1036 Объявляет — auto& neuralNet = getAt(dna.machineLearnedBehavior.neuralNetworks, netIndex);
1037 Вызывает neuralNet.layers.clear()
```

<a id="sym-65810"></a>

## gs4::WriterImpl::setNeuralNetworkLayerActivationFunction

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1041 · function

```
void gs4::WriterImpl::setNeuralNetworkLayerActivationFunction(std::uint16_t netIndex,std::uint16_t layerIndex,ActivationFunction function)
```

AST · строки 1041–1047

```
1044 Объявляет — auto& neuralNet = getAt(dna.machineLearnedBehavior.neuralNetworks, netIndex);
1045 Объявляет — auto& layer = getAt(neuralNet.layers, layerIndex);
1046 Записывает в layer.activationFunction.functionId значение static_cast<std::uint16_t>(function)
```

<a id="sym-65811"></a>

## gs4::WriterImpl::setNeuralNetworkLayerActivationFunctionParameters

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1050 · function

```
void gs4::WriterImpl::setNeuralNetworkLayerActivationFunctionParameters(std::uint16_t netIndex,std::uint16_t layerIndex,const float * activationFunctionParameters,std::uint16_t count)
```

AST · строки 1050–1057

```
1054 Объявляет — auto& neuralNet = getAt(dna.machineLearnedBehavior.neuralNetworks, netIndex);
1055 Объявляет — auto& layer = getAt(neuralNet.layers, layerIndex);
1056 Вызывает layer.activationFunction.parameters.assign(activationFunctionParameters, activationFunctionParameters + count)
```

<a id="sym-65812"></a>

## gs4::WriterImpl::setNeuralNetworkLayerBiases

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1060 · function

```
void gs4::WriterImpl::setNeuralNetworkLayerBiases(std::uint16_t netIndex,std::uint16_t layerIndex,const float * biases,std::uint32_t count)
```

AST · строки 1060–1067

```
1064 Объявляет — auto& neuralNet = getAt(dna.machineLearnedBehavior.neuralNetworks, netIndex);
1065 Объявляет — auto& layer = getAt(neuralNet.layers, layerIndex);
1066 Вызывает layer.biases.assign(biases, biases + count)
```

<a id="sym-65813"></a>

## gs4::WriterImpl::setNeuralNetworkLayerWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1070 · function

```
void gs4::WriterImpl::setNeuralNetworkLayerWeights(std::uint16_t netIndex,std::uint16_t layerIndex,const float * weights,std::uint32_t count)
```

AST · строки 1070–1077

```
1074 Объявляет — auto& neuralNet = getAt(dna.machineLearnedBehavior.neuralNetworks, netIndex);
1075 Объявляет — auto& layer = getAt(neuralNet.layers, layerIndex);
1076 Вызывает layer.weights.assign(weights, weights + count)
```

<a id="sym-65814"></a>

## gs4::WriterImpl::clearRBFPoses

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1080 · function

```
void gs4::WriterImpl::clearRBFPoses()
```

AST · строки 1080–1083

```
1081 Вызывает dna.rbfBehavior.poses.clear()
1082 Вызывает dna.rbfBehaviorExt.poses.clear()
```

<a id="sym-65815"></a>

## gs4::WriterImpl::setRBFPoseName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1086 · function

```
void gs4::WriterImpl::setRBFPoseName(std::uint16_t poseIndex,const char * name)
```

AST · строки 1086–1089

```
1087 Объявляет — auto& pose = getAt(dna.rbfBehavior.poses, poseIndex);
1088 Записывает в pose.name значение name
```

<a id="sym-65816"></a>

## gs4::WriterImpl::setRBFPoseScale

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1092 · function

```
void gs4::WriterImpl::setRBFPoseScale(std::uint16_t poseIndex,float scale)
```

AST · строки 1092–1095

```
1093 Объявляет — auto& pose = getAt(dna.rbfBehavior.poses, poseIndex);
1094 Записывает в pose.scale значение scale
```

<a id="sym-65817"></a>

## gs4::WriterImpl::clearRBFPoseControlNames

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1098 · function

```
void gs4::WriterImpl::clearRBFPoseControlNames()
```

Передаёт управление dna.rbfBehaviorExt.poseControlNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1098–1100

```
1099 Вызывает dna.rbfBehaviorExt.poseControlNames.clear()
```

<a id="sym-65818"></a>

## gs4::WriterImpl::setRBFPoseControlName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1103 · function

```
void gs4::WriterImpl::setRBFPoseControlName(std::uint16_t poseControlIndex,const char * name)
```

Передаёт управление setAt с аргументами dna.rbfBehaviorExt.poseControlNames, poseControlIndex, name. Сам вызов записан как отдельная инструкция.

AST · строки 1103–1105

```
1104 Вызывает setAt(dna.rbfBehaviorExt.poseControlNames, poseControlIndex, name)
```

<a id="sym-65819"></a>

## gs4::WriterImpl::setRBFPoseInputControlIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1108 · function

```
void gs4::WriterImpl::setRBFPoseInputControlIndices(std::uint16_t poseIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

AST · строки 1108–1113

```
1111 Объявляет — auto& pose = getAt(dna.rbfBehaviorExt.poses, poseIndex);
1112 Вызывает pose.inputControlIndices.assign(controlIndices, controlIndices + controlIndexCount)
```

<a id="sym-65820"></a>

## gs4::WriterImpl::setRBFPoseOutputControlIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1116 · function

```
void gs4::WriterImpl::setRBFPoseOutputControlIndices(std::uint16_t poseIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

AST · строки 1116–1121

```
1119 Объявляет — auto& pose = getAt(dna.rbfBehaviorExt.poses, poseIndex);
1120 Вызывает pose.outputControlIndices.assign(controlIndices, controlIndices + controlIndexCount)
```

<a id="sym-65821"></a>

## gs4::WriterImpl::setRBFPoseOutputControlWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1124 · function

```
void gs4::WriterImpl::setRBFPoseOutputControlWeights(std::uint16_t poseIndex,const float * controlWeights,std::uint16_t controlWeightCount)
```

AST · строки 1124–1129

```
1127 Объявляет — auto& pose = getAt(dna.rbfBehaviorExt.poses, poseIndex);
1128 Вызывает pose.outputControlWeights.assign(controlWeights, controlWeights + controlWeightCount)
```

<a id="sym-65822"></a>

## gs4::WriterImpl::clearRBFSolvers

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1132 · function

```
void gs4::WriterImpl::clearRBFSolvers()
```

Передаёт управление dna.rbfBehavior.solvers.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1132–1134

```
1133 Вызывает dna.rbfBehavior.solvers.clear()
```

<a id="sym-65823"></a>

## gs4::WriterImpl::clearRBFSolverIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1137 · function

```
void gs4::WriterImpl::clearRBFSolverIndices()
```

Передаёт управление dna.rbfBehavior.lodSolverMapping.resetIndices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1137–1139

```
1138 Вызывает dna.rbfBehavior.lodSolverMapping.resetIndices()
```

<a id="sym-65824"></a>

## gs4::WriterImpl::setRBFSolverIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1142 · function

```
void gs4::WriterImpl::setRBFSolverIndices(std::uint16_t index,const std::uint16_t * solverIndices,std::uint16_t count)
```

AST · строки 1142–1147

```
1145 Вызывает dna.rbfBehavior.lodSolverMapping.clearIndices(index)
1146 Вызывает dna.rbfBehavior.lodSolverMapping.addIndices(index, solverIndices, count)
```

<a id="sym-65825"></a>

## gs4::WriterImpl::clearLODRBFSolverMappings

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1150 · function

```
void gs4::WriterImpl::clearLODRBFSolverMappings()
```

Передаёт управление dna.rbfBehavior.lodSolverMapping.resetLODs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1150–1152

```
1151 Вызывает dna.rbfBehavior.lodSolverMapping.resetLODs()
```

<a id="sym-65826"></a>

## gs4::WriterImpl::setLODRBFSolverMapping

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1155 · function

```
void gs4::WriterImpl::setLODRBFSolverMapping(std::uint16_t lod,std::uint16_t index)
```

Передаёт управление dna.rbfBehavior.lodSolverMapping.associateLODWithIndices с аргументами lod, index. Сам вызов записан как отдельная инструкция.

AST · строки 1155–1157

```
1156 Вызывает dna.rbfBehavior.lodSolverMapping.associateLODWithIndices(lod, index)
```

<a id="sym-65827"></a>

## gs4::WriterImpl::setRBFSolverName

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1160 · function

```
void gs4::WriterImpl::setRBFSolverName(std::uint16_t solverIndex,const char * name)
```

AST · строки 1160–1163

```
1161 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1162 Записывает в solver.name значение name
```

<a id="sym-65828"></a>

## gs4::WriterImpl::setRBFSolverRawControlIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1166 · function

```
void gs4::WriterImpl::setRBFSolverRawControlIndices(std::uint16_t solverIndex,const std::uint16_t * rawControlIndices,std::uint16_t count)
```

AST · строки 1166–1171

```
1169 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1170 Вызывает solver.rawControlIndices.assign(rawControlIndices, rawControlIndices + count)
```

<a id="sym-65829"></a>

## gs4::WriterImpl::setRBFSolverPoseIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1174 · function

```
void gs4::WriterImpl::setRBFSolverPoseIndices(std::uint16_t solverIndex,const std::uint16_t * poseIndices,std::uint16_t count)
```

AST · строки 1174–1179

```
1177 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1178 Вызывает solver.poseIndices.assign(poseIndices, poseIndices + count)
```

<a id="sym-65830"></a>

## gs4::WriterImpl::setRBFSolverRawControlValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1182 · function

```
void gs4::WriterImpl::setRBFSolverRawControlValues(std::uint16_t solverIndex,const float * values,std::uint16_t count)
```

AST · строки 1182–1187

```
1185 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1186 Вызывает solver.rawControlValues.assign(values, values + count)
```

<a id="sym-65831"></a>

## gs4::WriterImpl::setRBFSolverType

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1190 · function

```
void gs4::WriterImpl::setRBFSolverType(std::uint16_t solverIndex,RBFSolverType type)
```

AST · строки 1190–1193

```
1191 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1192 Записывает в solver.solverType значение static_cast<std::uint16_t>(type)
```

<a id="sym-65832"></a>

## gs4::WriterImpl::setRBFSolverRadius

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1196 · function

```
void gs4::WriterImpl::setRBFSolverRadius(std::uint16_t solverIndex,float radius)
```

AST · строки 1196–1199

```
1197 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1198 Записывает в solver.radius значение radius
```

<a id="sym-65833"></a>

## gs4::WriterImpl::setRBFSolverAutomaticRadius

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1202 · function

```
void gs4::WriterImpl::setRBFSolverAutomaticRadius(std::uint16_t solverIndex,AutomaticRadius automaticRadius)
```

AST · строки 1202–1205

```
1203 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1204 Записывает в solver.automaticRadius значение static_cast<std::uint16_t>(automaticRadius)
```

<a id="sym-65834"></a>

## gs4::WriterImpl::setRBFSolverWeightThreshold

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1208 · function

```
void gs4::WriterImpl::setRBFSolverWeightThreshold(std::uint16_t solverIndex,float weightThreshold)
```

AST · строки 1208–1211

```
1209 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1210 Записывает в solver.weightThreshold значение weightThreshold
```

<a id="sym-65835"></a>

## gs4::WriterImpl::setRBFSolverDistanceMethod

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1214 · function

```
void gs4::WriterImpl::setRBFSolverDistanceMethod(std::uint16_t solverIndex,RBFDistanceMethod distanceMethod)
```

AST · строки 1214–1217

```
1215 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1216 Записывает в solver.distanceMethod значение static_cast<std::uint16_t>(distanceMethod)
```

<a id="sym-65836"></a>

## gs4::WriterImpl::setRBFSolverNormalizeMethod

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1220 · function

```
void gs4::WriterImpl::setRBFSolverNormalizeMethod(std::uint16_t solverIndex,RBFNormalizeMethod normalizeMethod)
```

AST · строки 1220–1223

```
1221 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1222 Записывает в solver.normalizeMethod значение static_cast<std::uint16_t>(normalizeMethod)
```

<a id="sym-65837"></a>

## gs4::WriterImpl::setRBFSolverFunctionType

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1226 · function

```
void gs4::WriterImpl::setRBFSolverFunctionType(std::uint16_t solverIndex,RBFFunctionType functionType)
```

AST · строки 1226–1229

```
1227 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1228 Записывает в solver.functionType значение static_cast<std::uint16_t>(functionType)
```

<a id="sym-65838"></a>

## gs4::WriterImpl::setRBFSolverTwistAxis

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1232 · function

```
void gs4::WriterImpl::setRBFSolverTwistAxis(std::uint16_t solverIndex,TwistAxis twistAxis)
```

AST · строки 1232–1235

```
1233 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1234 Записывает в solver.twistAxis значение static_cast<std::uint16_t>(twistAxis)
```

<a id="sym-65839"></a>

## gs4::WriterImpl::clearJointRepresentations

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1238 · function

```
void gs4::WriterImpl::clearJointRepresentations()
```

Передаёт управление dna.jointBehaviorMetadata.jointRepresentations.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1238–1240

```
1239 Вызывает dna.jointBehaviorMetadata.jointRepresentations.clear()
```

<a id="sym-65840"></a>

## gs4::WriterImpl::setJointTranslationRepresentation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1243 · function

```
void gs4::WriterImpl::setJointTranslationRepresentation(std::uint16_t jointIndex,TranslationRepresentation representation)
```

AST · строки 1243–1247

```
1245 Объявляет — auto& jointRepresentation = getAt(dna.jointBehaviorMetadata.jointRepresentations, jointIndex);
1246 Записывает в jointRepresentation.translation значение static_cast<std::uint16_t>(representation)
```

<a id="sym-65841"></a>

## gs4::WriterImpl::setJointRotationRepresentation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1250 · function

```
void gs4::WriterImpl::setJointRotationRepresentation(std::uint16_t jointIndex,RotationRepresentation representation)
```

AST · строки 1250–1254

```
1252 Объявляет — auto& jointRepresentation = getAt(dna.jointBehaviorMetadata.jointRepresentations, jointIndex);
1253 Записывает в jointRepresentation.rotation значение static_cast<std::uint16_t>(representation)
```

<a id="sym-65842"></a>

## gs4::WriterImpl::setJointScaleRepresentation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1257 · function

```
void gs4::WriterImpl::setJointScaleRepresentation(std::uint16_t jointIndex,ScaleRepresentation representation)
```

AST · строки 1257–1260

```
1258 Объявляет — auto& jointRepresentation = getAt(dna.jointBehaviorMetadata.jointRepresentations, jointIndex);
1259 Записывает в jointRepresentation.scale значение static_cast<std::uint16_t>(representation)
```

<a id="sym-65843"></a>

## gs4::WriterImpl::clearTwists

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1263 · function

```
void gs4::WriterImpl::clearTwists()
```

Передаёт управление dna.twistSwingBehavior.twists.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1263–1265

```
1264 Вызывает dna.twistSwingBehavior.twists.clear()
```

<a id="sym-65844"></a>

## gs4::WriterImpl::deleteTwist

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1268 · function

```
void gs4::WriterImpl::deleteTwist(std::uint16_t twistIndex)
```

AST · строки 1268–1273

```
1269 Если (twistIndex < dna.twistSwingBehavior.twists.size())
1270   Объявляет — auto it = extd::advanced(dna.twistSwingBehavior.twists.begin(), twistIndex);
1271   Вызывает dna.twistSwingBehavior.twists.erase(it)
```

<a id="sym-65845"></a>

## gs4::WriterImpl::setTwistSetupTwistAxis

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1276 · function

```
void gs4::WriterImpl::setTwistSetupTwistAxis(std::uint16_t twistIndex,TwistAxis twistAxis)
```

AST · строки 1276–1279

```
1277 Объявляет — auto& twist = getAt(dna.twistSwingBehavior.twists, twistIndex);
1278 Записывает в twist.twistAxis значение static_cast<std::uint16_t>(twistAxis)
```

<a id="sym-65846"></a>

## gs4::WriterImpl::setTwistInputControlIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1282 · function

```
void gs4::WriterImpl::setTwistInputControlIndices(std::uint16_t twistIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

AST · строки 1282–1287

```
1285 Объявляет — auto& twist = getAt(dna.twistSwingBehavior.twists, twistIndex);
1286 Вызывает twist.twistInputControlIndices.assign(controlIndices, controlIndices + controlIndexCount)
```

<a id="sym-65847"></a>

## gs4::WriterImpl::setTwistOutputJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1290 · function

```
void gs4::WriterImpl::setTwistOutputJointIndices(std::uint16_t twistIndex,const std::uint16_t * jointIndices,std::uint16_t jointIndexCount)
```

AST · строки 1290–1295

```
1293 Объявляет — auto& twist = getAt(dna.twistSwingBehavior.twists, twistIndex);
1294 Вызывает twist.twistOutputJointIndices.assign(jointIndices, jointIndices + jointIndexCount)
```

<a id="sym-65848"></a>

## gs4::WriterImpl::setTwistBlendWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1298 · function

```
void gs4::WriterImpl::setTwistBlendWeights(std::uint16_t twistIndex,const float * blendWeights,std::uint16_t blendWeightCount)
```

AST · строки 1298–1303

```
1301 Объявляет — auto& twist = getAt(dna.twistSwingBehavior.twists, twistIndex);
1302 Вызывает twist.twistBlendWeights.assign(blendWeights, blendWeights + blendWeightCount)
```

<a id="sym-65849"></a>

## gs4::WriterImpl::clearSwings

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1306 · function

```
void gs4::WriterImpl::clearSwings()
```

Передаёт управление dna.twistSwingBehavior.swings.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1306–1308

```
1307 Вызывает dna.twistSwingBehavior.swings.clear()
```

<a id="sym-65850"></a>

## gs4::WriterImpl::deleteSwing

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1311 · function

```
void gs4::WriterImpl::deleteSwing(std::uint16_t swingIndex)
```

AST · строки 1311–1316

```
1312 Если (swingIndex < dna.twistSwingBehavior.swings.size())
1313   Объявляет — auto it = extd::advanced(dna.twistSwingBehavior.swings.begin(), swingIndex);
1314   Вызывает dna.twistSwingBehavior.swings.erase(it)
```

<a id="sym-65851"></a>

## gs4::WriterImpl::setSwingSetupTwistAxis

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1319 · function

```
void gs4::WriterImpl::setSwingSetupTwistAxis(std::uint16_t swingIndex,TwistAxis twistAxis)
```

AST · строки 1319–1322

```
1320 Объявляет — auto& swing = getAt(dna.twistSwingBehavior.swings, swingIndex);
1321 Записывает в swing.twistAxis значение static_cast<std::uint16_t>(twistAxis)
```

<a id="sym-65852"></a>

## gs4::WriterImpl::setSwingInputControlIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1325 · function

```
void gs4::WriterImpl::setSwingInputControlIndices(std::uint16_t swingIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

AST · строки 1325–1330

```
1328 Объявляет — auto& swing = getAt(dna.twistSwingBehavior.swings, swingIndex);
1329 Вызывает swing.swingInputControlIndices.assign(controlIndices, controlIndices + controlIndexCount)
```

<a id="sym-65853"></a>

## gs4::WriterImpl::setSwingOutputJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1333 · function

```
void gs4::WriterImpl::setSwingOutputJointIndices(std::uint16_t swingIndex,const std::uint16_t * jointIndices,std::uint16_t jointIndexCount)
```

AST · строки 1333–1338

```
1336 Объявляет — auto& swing = getAt(dna.twistSwingBehavior.swings, swingIndex);
1337 Вызывает swing.swingOutputJointIndices.assign(jointIndices, jointIndices + jointIndexCount)
```

<a id="sym-65854"></a>

## gs4::WriterImpl::setSwingBlendWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1341 · function

```
void gs4::WriterImpl::setSwingBlendWeights(std::uint16_t swingIndex,const float * blendWeights,std::uint16_t blendWeightCount)
```

AST · строки 1341–1346

```
1344 Объявляет — auto& swing = getAt(dna.twistSwingBehavior.swings, swingIndex);
1345 Вызывает swing.swingBlendWeights.assign(blendWeights, blendWeights + blendWeightCount)
```

<a id="sym-65855"></a>

## gs4::WriterImpl::clearMLExtData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1349 · function

```
void gs4::WriterImpl::clearMLExtData()
```

AST · строки 1349–1355

```
1350 Вызывает dna.machineLearnedBehaviorExt.mlbTypeData.clear()
1351 Вызывает dna.machineLearnedBehaviorExt.mlbJoints.parameterKeys.clear()
1352 Вызывает dna.machineLearnedBehaviorExt.mlbJoints.parameterValues.clear()
1353 Вызывает dna.machineLearnedBehaviorExt.mlbJoints.inputIndices.clear()
1354 Вызывает dna.machineLearnedBehaviorExt.mlbJoints.outputIndices.clear()
```

<a id="sym-65856"></a>

## gs4::WriterImpl::clearMLOperationSets

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1358 · function

```
void gs4::WriterImpl::clearMLOperationSets(std::uint16_t mlTypeIndex)
```

AST · строки 1358–1362

```
1359 Если (mlTypeIndex < dna.machineLearnedBehaviorExt.mlbTypeData.size())
1360   Вызывает dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex].operations.clear()
```

<a id="sym-65857"></a>

## gs4::WriterImpl::clearMLOperations

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1365 · function

```
void gs4::WriterImpl::clearMLOperations(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex)
```

AST · строки 1365–1372

```
1366 Если (mlTypeIndex < dna.machineLearnedBehaviorExt.mlbTypeData.size())
1367   Объявляет — auto& mlbTypeData = dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex];
1368   Если (mlOperationSetIndex < mlbTypeData.operations.size())
1369     Вызывает mlbTypeData.operations[mlOperationSetIndex].clear()
```

<a id="sym-65858"></a>

## gs4::WriterImpl::setMLOperationType

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1375 · function

```
void gs4::WriterImpl::setMLOperationType(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,MachineLearnedBehaviorOperationType operationType)
```

AST · строки 1375–1383

```
1379 Объявляет — auto& mlbTypeData = getAt(dna.machineLearnedBehaviorExt.mlbTypeData, mlTypeIndex);
1380 Объявляет — auto& operationSet = getAt(mlbTypeData.operations, mlOperationSetIndex);
1381 Объявляет — auto& operation = getAt(operationSet, mlOperationIndex);
1382 Записывает в operation.operationType значение static_cast<std::uint16_t>(operationType)
```

<a id="sym-65859"></a>

## gs4::WriterImpl::setMLOperationParameters

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1386 · function

```
void gs4::WriterImpl::setMLOperationParameters(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,const std::uint32_t * parameters,std::uint16_t count)
```

AST · строки 1386–1395

```
1391 Объявляет — auto& mlbTypeData = getAt(dna.machineLearnedBehaviorExt.mlbTypeData, mlTypeIndex);
1392 Объявляет — auto& operationSet = getAt(mlbTypeData.operations, mlOperationSetIndex);
1393 Объявляет — auto& operation = getAt(operationSet, mlOperationIndex);
1394 Вызывает operation.parameters.assign(parameters, parameters + count)
```

<a id="sym-65860"></a>

## gs4::WriterImpl::setMLOperationDependencyOperationSetIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1398 · function

```
void gs4::WriterImpl::setMLOperationDependencyOperationSetIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,const std::uint16_t * indices,std::uint16_t count)
```

AST · строки 1398–1407

```
1403 Объявляет — auto& mlbTypeData = getAt(dna.machineLearnedBehaviorExt.mlbTypeData, mlTypeIndex);
1404 Объявляет — auto& operationSet = getAt(mlbTypeData.operations, mlOperationSetIndex);
1405 Объявляет — auto& operation = getAt(operationSet, mlOperationIndex);
1406 Вызывает operation.mlOperationSetDependencyIndices.assign(indices, indices + count)
```

<a id="sym-65861"></a>

## gs4::WriterImpl::setMLOperationDependencyOperationIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1410 · function

```
void gs4::WriterImpl::setMLOperationDependencyOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,const std::uint16_t * indices,std::uint16_t count)
```

AST · строки 1410–1419

```
1415 Объявляет — auto& mlbTypeData = getAt(dna.machineLearnedBehaviorExt.mlbTypeData, mlTypeIndex);
1416 Объявляет — auto& operationSet = getAt(mlbTypeData.operations, mlOperationSetIndex);
1417 Объявляет — auto& operation = getAt(operationSet, mlOperationIndex);
1418 Вызывает operation.mlOperationDependencyIndices.assign(indices, indices + count)
```

<a id="sym-65862"></a>

## gs4::WriterImpl::clearMLOperationIndicesAndLODMappings

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1422 · function

```
void gs4::WriterImpl::clearMLOperationIndicesAndLODMappings()
```

AST · строки 1422–1426

```
1423 Перебор — for (auto& typeData : dna.machineLearnedBehaviorExt.mlbTypeData)
1424   Вызывает typeData.lodMLOperationMappings.clear()
```

<a id="sym-65863"></a>

## gs4::WriterImpl::clearMLOperationIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1429 · function

```
void gs4::WriterImpl::clearMLOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex)
```

AST · строки 1429–1435

```
1430 Если (mlTypeIndex < dna.machineLearnedBehaviorExt.mlbTypeData.size())
1431   Если (mlOperationSetIndex < dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex].lodMLOperationMappings.size())
1432     Вызывает dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex].lodMLOperationMappings[mlOperationSetIndex].resetIndices()
```

<a id="sym-65864"></a>

## gs4::WriterImpl::clearLODMLOperationMappings

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1438 · function

```
void gs4::WriterImpl::clearLODMLOperationMappings(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex)
```

AST · строки 1438–1444

```
1439 Если (mlTypeIndex < dna.machineLearnedBehaviorExt.mlbTypeData.size())
1440   Если (mlOperationSetIndex < dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex].lodMLOperationMappings.size())
1441     Вызывает dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex].lodMLOperationMappings[mlOperationSetIndex].resetLODs()
```

<a id="sym-65865"></a>

## gs4::WriterImpl::setMLOperationIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1447 · function

```
void gs4::WriterImpl::setMLOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t index,const std::uint16_t * mlOperationIndices,std::uint16_t count)
```

AST · строки 1447–1456

```
1452 Объявляет — auto& mlbTypeData = getAt(dna.machineLearnedBehaviorExt.mlbTypeData, mlTypeIndex);
1453 Объявляет — auto& mapping = getAt(mlbTypeData.lodMLOperationMappings, mlOperationSetIndex);
1454 Вызывает mapping.clearIndices(index)
1455 Вызывает mapping.addIndices(index, mlOperationIndices, count)
```

<a id="sym-65866"></a>

## gs4::WriterImpl::setLODMLOperationMapping

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1459 · function

```
void gs4::WriterImpl::setLODMLOperationMapping(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t lod,std::uint16_t index)
```

AST · строки 1459–1466

```
1463 Объявляет — auto& mlbTypeData = getAt(dna.machineLearnedBehaviorExt.mlbTypeData, mlTypeIndex);
1464 Объявляет — auto& mapping = getAt(mlbTypeData.lodMLOperationMappings, mlOperationSetIndex);
1465 Вызывает mapping.associateLODWithIndices(lod, index)
```

<a id="sym-65867"></a>

## gs4::WriterImpl::setMLJointsParameterKeys

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1469 · function

```
void gs4::WriterImpl::setMLJointsParameterKeys(const std::uint16_t * parameterKeys,std::uint16_t count)
```

Передаёт управление dna.machineLearnedBehaviorExt.mlbJoints.parameterKeys.assign с аргументами parameterKeys, parameterKeys + count. Сам вызов записан как отдельная инструкция.

AST · строки 1469–1471

```
1470 Вызывает dna.machineLearnedBehaviorExt.mlbJoints.parameterKeys.assign(parameterKeys, parameterKeys + count)
```

<a id="sym-65868"></a>

## gs4::WriterImpl::setMLJointsParameterValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1474 · function

```
void gs4::WriterImpl::setMLJointsParameterValues(const std::uint16_t * parameterValues,std::uint16_t count)
```

Передаёт управление dna.machineLearnedBehaviorExt.mlbJoints.parameterValues.assign с аргументами parameterValues, parameterValues + count. Сам вызов записан как отдельная инструкция.

AST · строки 1474–1476

```
1475 Вызывает dna.machineLearnedBehaviorExt.mlbJoints.parameterValues.assign(parameterValues, parameterValues + count)
```

<a id="sym-65869"></a>

## gs4::WriterImpl::setMLJointsInputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1479 · function

```
void gs4::WriterImpl::setMLJointsInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

Передаёт управление dna.machineLearnedBehaviorExt.mlbJoints.inputIndices.assign с аргументами inputIndices, inputIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 1479–1481

```
1480 Вызывает dna.machineLearnedBehaviorExt.mlbJoints.inputIndices.assign(inputIndices, inputIndices + count)
```

<a id="sym-65870"></a>

## gs4::WriterImpl::setMLJointsOutputIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/dna/WriterImpl.h, строка 1484 · function

```
void gs4::WriterImpl::setMLJointsOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

Передаёт управление dna.machineLearnedBehaviorExt.mlbJoints.outputIndices.assign с аргументами outputIndices, outputIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 1484–1486

```
1485 Вызывает dna.machineLearnedBehaviorExt.mlbJoints.outputIndices.assign(outputIndices, outputIndices + count)
```

<a id="sym-65871"></a>

## gs4::NeutralMeshSplicer::splice

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/geometrysplicer/NeutralMeshSplicer.cpp, строка 20 · function

```
void gs4::NeutralMeshSplicer::splice(const SpliceDataInterface * spliceData,GeneSplicerDNAReader * output_)
```

AST · строки 20–52

```
21 Объявляет — auto output = static_cast<GeneSplicerDNAReaderImpl*>(output_);
22 Объявляет — auto outputMemRes = output->getMemoryResource();
24 Объявляет — const auto& baseArch = spliceData->getBaseArchetype();
25 Объявляет — const auto& baseArchMeshes = baseArch.getNeutralMeshes();
27 Объявляет — auto neutralMeshPredicate = [](const RawGenes& baseArchetype, const PoolSpliceParamsImpl* pool, std::uint16_t meshIndex) { return baseArchetype.getNeutralMeshes()[meshIndex].size() == pool->getGenePool()->getVertexPositionCount(meshIndex); };
30 Объявляет — auto poolsToSplicePerMesh = filterPoolSpliceParamsPerMesh(spliceData, neutralMeshPredicate, outputMemRes);
32 Цикл — for (std::uint16_t meshIdx = 0u; meshIdx < poolsToSplicePerMesh.rowCount(); meshIdx++)
34   Объявляет — const auto& baseArchMesh = baseArchMeshes[meshIdx];
35   Объявляет — RawVector3Vector resultingVertices = constructWithPadding(baseArchMesh, outputMemRes);
37   Перебор — for (auto poolParams : poolsToSplicePerMesh[meshIdx])
38     Объявляет — auto genePool = poolParams->getGenePool();
39     Объявляет — const auto& vertexWeights = poolParams->getVertexWeightsData();
40     Объявляет — const auto& neutralMeshes = genePool->getNeutralMeshes();
41     Объявляет — float scale = poolParams->getScale();
43     Вызывает BlockSplicer<CT>::splice(Matrix2DView<const XYZBlock<16u>>{neutralMeshes[meshIdx]}, Matrix2DView<const VBlock<16u>>{vertexWeights[meshIdx]}, poolParams->getDNAIndices(), resultingVertices, scale)
49   Вызывает resultingVertices.resize(output->getVertexPositionCount(meshIdx))
50   Вызывает output->setVertexPositions(meshIdx, std::move(resultingVertices))
```

<a id="sym-65872"></a>

## gs4::NeutralMeshSplicer::splice::__anon130a687e0102

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/geometrysplicer/NeutralMeshSplicer.cpp, строка 27 · function

```
gs4::NeutralMeshSplicer::splice::__anon130a687e0102(const RawGenes& baseArchetype, const PoolSpliceParamsImpl* pool, std::uint16_t meshIndex)
```

Лямбда AST · строки 27–29

```
27 Захват лямбды — []
28 Возвращает baseArchetype.getNeutralMeshes()[meshIndex].size() == pool->getGenePool()->getVertexPositionCount(meshIndex)
```

<a id="sym-65873"></a>

## gs4::NeutralMeshSplicer::splice

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/geometrysplicer/NeutralMeshSplicer.h, строка 21 · prototype

```
void gs4::NeutralMeshSplicer::splice(const SpliceDataInterface * spliceData,GeneSplicerDNAReader * output)
```

[Разбор связанной реализации](symbols-0066.md#sym-65871)

<a id="sym-65874"></a>

## gs4::__anona45e03320111::OutputIndexSplicer::splice

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/jointbehaviorsplicer/JointBehaviorSplicer.cpp, строка 33 · function

```
void gs4::__anona45e03320111::OutputIndexSplicer::splice(ConstArrayView<std::uint16_t> dnaIndices,const TiledMatrix2D<16> & outputIndicesValueBlocks,std::uint8_t vBlockRemainder,std::uint8_t jointOffset,ConstArrayView<VBlock<16u>> blockWeights,float * dest,float scale=1.0f)
```

AST · строки 33–73

```
40 Операция — using TF256 = typename GetTF256<CT>::type;
41 Объявляет — static constexpr auto blockSize = 16u;
42 Объявляет — auto vBlockCount = static_cast<std::uint16_t>(outputIndicesValueBlocks.rowCount());
43 Объявляет — auto endIdx = static_cast<std::uint16_t>(vBlockCount - (1u && vBlockRemainder));
45 Объявляет — TF256 scale256(scale);
47 Цикл — for (std::uint16_t vBlockIndex = 0u; vBlockIndex < endIdx; vBlockIndex++)
48   Объявляет — const auto& vBlockDNAs = outputIndicesValueBlocks[vBlockIndex];
49   Объявляет — auto result0 = TF256::fromUnalignedSource(dest + 0u);
50   Объявляет — auto result1 = TF256::fromUnalignedSource(dest + 8u);
52   Перебор — for (std::uint16_t dnaIdx : dnaIndices)
53     Объявляет — auto weight = TF256(*(blockWeights[dnaIdx].v + jointOffset)) * scale256;
54     Объявляет — const auto& vBlock = vBlockDNAs[dnaIdx];
55     Объявляет — const auto dna0 = TF256::fromAlignedSource(vBlock.v + 0u);
56     Объявляет — const auto dna1 = TF256::fromAlignedSource(vBlock.v + 8u);
57     Обновляет result0 операцией += с dna0 * weight
58     Обновляет result1 операцией += с dna1 * weight
60   Вызывает result0.unalignedStore(dest + 0u)
61   Вызывает result1.unalignedStore(dest + 8u)
62   Обновляет dest операцией += с blockSize
64 Если (endIdx < vBlockCount)
65   Объявляет — const auto& vBlockDNAs = outputIndicesValueBlocks[endIdx];
66   Перебор — for (std::uint16_t dnaIdx : dnaIndices)
67     Объявляет — const auto& weight = blockWeights[dnaIdx].v[jointOffset] * scale;
68     Цикл — for (std::uint16_t i = 0u; i < vBlockRemainder; i++)
69       Обновляет dest[i] операцией += с weight * vBlockDNAs[dnaIdx].v[i]
```

<a id="sym-65875"></a>

## gs4::__anona45e03320111::OutputIndexSplicer::splice

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/jointbehaviorsplicer/JointBehaviorSplicer.cpp, строка 78 · function

```
void gs4::__anona45e03320111::OutputIndexSplicer::splice(ConstArrayView<std::uint16_t> dnaIndices,const TiledMatrix2D<16> & outputIndicesValueBlocks,std::uint8_t vBlockRemainder,std::uint8_t jointOffset,ConstArrayView<VBlock<16u>> blockWeights,float * dest,float scale=1.0f)
```

AST · строки 78–126

```
85 Операция — using TF128 = typename GetTF128<CalculationType::SSE>::type;
86 Объявляет — static constexpr auto blockSize = 16u;
87 Объявляет — const auto vBlockCount = static_cast<std::uint16_t>(outputIndicesValueBlocks.rowCount());
88 Объявляет — const auto endIdx = static_cast<std::uint16_t>(vBlockCount - (1u && vBlockRemainder));
90 Объявляет — const TF128 scale128(scale);
92 Цикл — for (std::uint16_t vBlockIndex = 0u; vBlockIndex < endIdx; vBlockIndex++)
93   Объявляет — const auto& vBlockDNAs = outputIndicesValueBlocks[vBlockIndex];
94   Объявляет — auto result0 = TF128::fromUnalignedSource(dest + 0u);
95   Объявляет — auto result1 = TF128::fromUnalignedSource(dest + 4u);
96   Объявляет — auto result2 = TF128::fromUnalignedSource(dest + 8u);
97   Объявляет — auto result3 = TF128::fromUnalignedSource(dest + 12u);
99   Перебор — for (std::uint16_t dnaIdx : dnaIndices)
100     Объявляет — const auto weight = TF128(*(blockWeights[dnaIdx].v + jointOffset)) * scale128;
101     Объявляет — const auto& vBlock = vBlockDNAs[dnaIdx];
102     Объявляет — const auto dna0 = TF128::fromAlignedSource(vBlock.v + 0u);
103     Объявляет — const auto dna1 = TF128::fromAlignedSource(vBlock.v + 4u);
104     Объявляет — const auto dna2 = TF128::fromAlignedSource(vBlock.v + 8u);
105     Объявляет — const auto dna3 = TF128::fromAlignedSource(vBlock.v + 12u);
106     Обновляет result0 операцией += с dna0 * weight
107     Обновляет result1 операцией += с dna1 * weight
108     Обновляет result2 операцией += с dna2 * weight
109     Обновляет result3 операцией += с dna3 * weight
111   Вызывает result0.unalignedStore(dest + 0u)
112   Вызывает result1.unalignedStore(dest + 4u)
113   Вызывает result2.unalignedStore(dest + 8u)
114   Вызывает result3.unalignedStore(dest + 12u)
115   Обновляет dest операцией += с blockSize
117 Если (endIdx < vBlockCount)
118   Объявляет — const auto& vBlockDNAs = outputIndicesValueBlocks[endIdx];
119   Перебор — for (std::uint16_t dnaIdx : dnaIndices)
120     Объявляет — const auto& weight = blockWeights[dnaIdx].v[jointOffset] * scale;
121     Цикл — for (std::uint16_t i = 0u; i < vBlockRemainder; i++)
122       Обновляет dest[i] операцией += с weight * vBlockDNAs[dnaIdx].v[i]
```

<a id="sym-65876"></a>

## gs4::JointBehaviorSplicer::splice

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/jointbehaviorsplicer/JointBehaviorSplicer.cpp, строка 132 · function

```
void gs4::JointBehaviorSplicer::splice(const SpliceDataInterface * spliceData,GeneSplicerDNAReader * output_)
```

AST · строки 132–206

```
133 Объявляет — auto output = static_cast<GeneSplicerDNAReaderImpl*>(output_);
134 Объявляет — auto outputMemRes = output->getMemoryResource();
136 Объявляет — const auto& baseArchJointGroups = spliceData->getBaseArchetype().getJointGroups();
137 Объявляет — Vector<RawJointGroup> resultingJointGroups{baseArchJointGroups.begin(), baseArchJointGroups.end(), outputMemRes};
138 Объявляет — auto pools = spliceData->getAllPoolParams();
140 Объявляет — std::uint16_t jointCount = spliceData->getBaseArchetype().getJointCount();
141 Объявляет — Vector<std::uint16_t> jointToGroupMapping{jointCount, {}, outputMemRes};
143 Цикл — for (std::uint16_t jointGroupIdx = 0u; jointGroupIdx < resultingJointGroups.size(); jointGroupIdx++)
144   Перебор — for (auto jointIndex : resultingJointGroups[jointGroupIdx].jointIndices)
145     Записывает в jointToGroupMapping[jointIndex] значение jointGroupIdx
149 Перебор — for (auto poolParams : pools)
150   Объявляет — auto genePool = poolParams->getGenePool();
151   Если ((genePool->getJointGroupCount() == 0) || (genePool->getJointGroupCount() != resultingJointGroups.size()))
152     Переходит к следующей итерации — continue;
154   Объявляет — const auto& jointValues = genePool->getJointBehaviorValues();
155   Объявляет — const auto& jointWeightsData = poolParams->getJointWeightsData();
156   Объявляет — auto dnaIndices = poolParams->getDNAIndices();
157   Объявляет — float scale = poolParams->getScale();
159   Объявляет — const auto& outputIndexTargetOffsets = poolParams->getJointBehaviorOutputIndexTargetOffsets();
161   Объявляет — static constexpr auto blockSize = 16u;
163   Цикл — for (std::uint16_t jntIdx = 0u; jntIdx < jointCount; jntIdx++)
165     Объявляет — auto jointOutputTargetOffsets = outputIndexTargetOffsets[jntIdx];
166     Объявляет — auto jointOutputOffsets = jointValues[jntIdx].getOutputOffsets();
168     Объявляет — const auto& outputIndicesValueBlocks = jointValues[jntIdx].getValues();
169     Объявляет — auto blockIndex = static_cast<std::uint16_t>(jntIdx / blockSize);
170     Объявляет — auto blockWeights = jointWeightsData[blockIndex];
171     Объявляет — auto jntOffset = static_cast<std::uint8_t>(jntIdx % blockSize);
173     Объявляет — std::uint16_t jntGroupIdx = jointToGroupMapping[jntIdx];
174     Объявляет — auto& resultingJointGroup = resultingJointGroups[jntGroupIdx];
176     Объявляет — const auto inputCount = resultingJointGroup.inputIndices.size();
177     Объявляет — auto vBlockRemainder = static_cast<uint8_t>(inputCount % blockSize);
179     Объявляет — auto dest = resultingJointGroup.values.data();
181     Объявляет — std::uint8_t i = 0u;
182     Объявляет — std::uint8_t translationCount = jointValues[jntIdx].getTranslationCount();
183     Цикл — for (; i < translationCount; i++)
184       Объявляет — std::uint8_t outputOffset = jointOutputOffsets[i];
185       Вызывает OutputIndexSplicer<CT>::splice(dnaIndices, outputIndicesValueBlocks[outputOffset], vBlockRemainder, jntOffset, blockWeights, dest + jointOutputTargetOffsets[outputOffset] * inputCount, scale)
194     Цикл — for (; i < jointOutputOffsets.size(); i++)
195       Объявляет — std::uint8_t outputOffset = jointOutputOffsets[i];
196       Вызывает OutputIndexSplicer<CT>::splice(dnaIndices, outputIndicesValueBlocks[outputOffset], vBlockRemainder, jntOffset, blockWeights, dest + jointOutputTargetOffsets[outputOffset] * inputCount)
205 Вызывает output->setJointGroups(std::move(resultingJointGroups))
```

<a id="sym-65877"></a>

## gs4::JointBehaviorSplicer::splice

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/jointbehaviorsplicer/JointBehaviorSplicer.h, строка 17 · prototype

```
void gs4::JointBehaviorSplicer::splice(const SpliceDataInterface * spliceData,GeneSplicerDNAReader * output)
```

[Разбор связанной реализации](symbols-0066.md#sym-65876)

<a id="sym-65878"></a>

## gs4::getJointAttributeValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/neutraljointsplicer/JointAttributeSpecialization.h, строка 13 · prototype

```
FORCE_INLINE ConstVec3VectorView gs4::getJointAttributeValues(const Reader * const reader)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0066.md#sym-65879) · [вариант 2](symbols-0066.md#sym-65880)

<a id="sym-65879"></a>

## gs4::getJointAttributeValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/neutraljointsplicer/JointAttributeSpecialization.h, строка 16 · function

```
FORCE_INLINE ConstVec3VectorView gs4::getJointAttributeValues(const Reader * const reader)
```

Границы Ctags · строки 16–20

```
17 Возвращает ConstVec3VectorView{reader->getNeutralJointTranslationXs(), reader->getNeutralJointTranslationYs(), reader->getNeutralJointTranslationZs()}
```

<a id="sym-65880"></a>

## gs4::getJointAttributeValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/neutraljointsplicer/JointAttributeSpecialization.h, строка 23 · function

```
FORCE_INLINE ConstVec3VectorView gs4::getJointAttributeValues(const Reader * const reader)
```

Границы Ctags · строки 23–27

```
24 Возвращает ConstVec3VectorView{reader->getNeutralJointRotationXs(), reader->getNeutralJointRotationYs(), reader->getNeutralJointRotationZs()}
```

<a id="sym-65881"></a>

## gs4::getJointAttributeValue

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/neutraljointsplicer/JointAttributeSpecialization.h, строка 30 · prototype

```
FORCE_INLINE Vec3 gs4::getJointAttributeValue(const Reader * const reader,std::uint16_t jointIndex)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0066.md#sym-65882) · [вариант 2](symbols-0066.md#sym-65883)

<a id="sym-65882"></a>

## gs4::getJointAttributeValue

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/neutraljointsplicer/JointAttributeSpecialization.h, строка 33 · function

```
FORCE_INLINE Vec3 gs4::getJointAttributeValue(const Reader * const reader,std::uint16_t jointIndex)
```

Возвращает результат reader->getNeutralJointTranslation с аргументами jointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–35

```
34 Возвращает reader->getNeutralJointTranslation(jointIndex)
```

<a id="sym-65883"></a>

## gs4::getJointAttributeValue

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/neutraljointsplicer/JointAttributeSpecialization.h, строка 38 · function

```
FORCE_INLINE Vec3 gs4::getJointAttributeValue(const Reader * const reader,std::uint16_t jointIndex)
```

Возвращает результат reader->getNeutralJointRotation с аргументами jointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–40

```
39 Возвращает reader->getNeutralJointRotation(jointIndex)
```

<a id="sym-65884"></a>

## gs4::setJointAttributeValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/neutraljointsplicer/JointAttributeSpecialization.h, строка 43 · prototype

```
FORCE_INLINE void gs4::setJointAttributeValues(GeneSplicerDNAReaderImpl * output,RawVector3Vector & result)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0066.md#sym-65885) · [вариант 2](symbols-0066.md#sym-65886)

<a id="sym-65885"></a>

## gs4::setJointAttributeValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/neutraljointsplicer/JointAttributeSpecialization.h, строка 46 · function

```
FORCE_INLINE void gs4::setJointAttributeValues(GeneSplicerDNAReaderImpl * output,RawVector3Vector & result)
```

AST · строки 46–49

```
48 Вызывает output->setNeutralJointTranslations(std::move(result))
```

<a id="sym-65886"></a>

## gs4::setJointAttributeValues

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/neutraljointsplicer/JointAttributeSpecialization.h, строка 52 · function

```
FORCE_INLINE void gs4::setJointAttributeValues(GeneSplicerDNAReaderImpl * output,RawVector3Vector & result)
```

AST · строки 52–54

```
53 Вызывает output->setNeutralJointRotations(std::move(result))
```

<a id="sym-65887"></a>

## gs4::NeutralJointSplicer::splice

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/neutraljointsplicer/NeutralJointSplicer.cpp, строка 30 · function

```
void gs4::NeutralJointSplicer::splice(const SpliceDataInterface * spliceData,GeneSplicerDNAReader * output_)
```

AST · строки 30–78

```
31 Объявляет — auto output = static_cast<GeneSplicerDNAReaderImpl*>(output_);
32 Объявляет — auto splice = [spliceData, output](JointAttribute jointAttribute, std::function<float(const PoolSpliceParamsImpl* poolParams)> scaleGetter) { auto outputMemRes = output->getMemoryResource(); const auto& baseArch = spliceData->getBaseArchetype(); auto poolParams = spliceData->getAllPoolParams(); const auto& baseArchJoints = baseArch.getNeutralJoints(jointAttribute); RawVector3Vector resultingJoints = constructWithPadding(baseArchJoints, outputMemRes); for (auto pool : poolParams) { auto genePool = pool->getGenePool(); if (genePool->getNeutralJointCount() != baseArch.getJointCount()) { continue; } const auto& neutralJoints = genePool->getNeutralJoints(jointAttribute); const auto& jointWeights = pool->getJointWeightsData(); auto dnaIndices = pool->getDNAIndices(); BlockSplicer<CT>::splice(Matrix2DView<const XYZBlock<16u>>{neutralJoints}, Matrix2DView<const VBlock<16u>>{jointWeights}, dnaIndices, resultingJoints, scaleGetter(pool)); } resultingJoints.resize(baseArch.getJointCount()); return resultingJoints; };
57 Объявляет — RawNeutralJoints neutralJoints{output->getMemoryResource()};
58 Записывает в neutralJoints.translations значение splice(JointAttribute::Translation, [](const PoolSpliceParamsImpl* poolParams) { return poolParams->getScale(); })
61 Записывает в neutralJoints.rotations значение splice(JointAttribute::Rotation, [](const PoolSpliceParamsImpl* /*unused*/) { return 1.0f; })
62 Записывает в neutralJoints.coordinateSystem значение output->getCoordinateSystem()
63 Записывает в neutralJoints.rotationSequence значение output->getRotationSequence()
64 Записывает в neutralJoints.rotationSigns значение output->getRotationSign()
65 Объявляет — auto getJointParentIndex = std::bind(&dna::DefinitionReader::getJointParentIndex, output_, std::placeholders::_1);
67 Вызывает toLocalSpace(getJointParentIndex, neutralJoints)
69 Объявляет — auto toDegrees = [](float& angle) { angle = tdm::degrees(angle); };
71 Объявляет — auto& rotations = neutralJoints.rotations;
72 Вызывает std::for_each(rotations.xs.begin(), rotations.xs.end(), toDegrees)
73 Вызывает std::for_each(rotations.ys.begin(), rotations.ys.end(), toDegrees)
74 Вызывает std::for_each(rotations.zs.begin(), rotations.zs.end(), toDegrees)
76 Вызывает output->setNeutralJointTranslations(std::move(neutralJoints.translations))
77 Вызывает output->setNeutralJointRotations(std::move(neutralJoints.rotations))
```

<a id="sym-65888"></a>

## gs4::NeutralJointSplicer::splice::__anond0baffa80102

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/neutraljointsplicer/NeutralJointSplicer.cpp, строка 33 · function

```
gs4::NeutralJointSplicer::splice::__anond0baffa80102(JointAttribute jointAttribute, std::function<float(const PoolSpliceParamsImpl* poolParams)> scaleGetter)
```

Лямбда AST · строки 33–56

```
32 Захват лямбды — [spliceData, output]
34 Объявляет — auto outputMemRes = output->getMemoryResource();
35 Объявляет — const auto& baseArch = spliceData->getBaseArchetype();
36 Объявляет — auto poolParams = spliceData->getAllPoolParams();
37 Объявляет — const auto& baseArchJoints = baseArch.getNeutralJoints(jointAttribute);
38 Объявляет — RawVector3Vector resultingJoints = constructWithPadding(baseArchJoints, outputMemRes);
40 Перебор — for (auto pool : poolParams)
41   Объявляет — auto genePool = pool->getGenePool();
42   Если (genePool->getNeutralJointCount() != baseArch.getJointCount())
43     Переходит к следующей итерации — continue;
45   Объявляет — const auto& neutralJoints = genePool->getNeutralJoints(jointAttribute);
46   Объявляет — const auto& jointWeights = pool->getJointWeightsData();
47   Объявляет — auto dnaIndices = pool->getDNAIndices();
48   Вызывает BlockSplicer<CT>::splice(Matrix2DView<const XYZBlock<16u>>{neutralJoints}, Matrix2DView<const VBlock<16u>>{jointWeights}, dnaIndices, resultingJoints, scaleGetter(pool))
54 Вызывает resultingJoints.resize(baseArch.getJointCount())
55 Возвращает resultingJoints
```

<a id="sym-65889"></a>

## gs4::NeutralJointSplicer::splice::__anond0baffa80202

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/neutraljointsplicer/NeutralJointSplicer.cpp, строка 59 · function

```
gs4::NeutralJointSplicer::splice::__anond0baffa80202(const PoolSpliceParamsImpl* poolParams)
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — []
59 Возвращает poolParams->getScale()
```

<a id="sym-65890"></a>

## gs4::NeutralJointSplicer::splice::__anond0baffa80302

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/neutraljointsplicer/NeutralJointSplicer.cpp, строка 61 · function

```
gs4::NeutralJointSplicer::splice::__anond0baffa80302(const PoolSpliceParamsImpl* )
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — []
61 Возвращает 1.0f
```

<a id="sym-65891"></a>

## gs4::NeutralJointSplicer::splice::__anond0baffa80402

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/neutraljointsplicer/NeutralJointSplicer.cpp, строка 69 · function

```
gs4::NeutralJointSplicer::splice::__anond0baffa80402(float& angle)
```

Лямбда AST · строки 69–69

```
69 Захват лямбды — []
69 Записывает в angle значение tdm::degrees(angle)
```

<a id="sym-65892"></a>

## gs4::NeutralJointSplicer::splice

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/neutraljointsplicer/NeutralJointSplicer.h, строка 18 · prototype

```
void gs4::NeutralJointSplicer::splice(const SpliceDataInterface * spliceData,GeneSplicerDNAReader * output)
```

[Разбор связанной реализации](symbols-0066.md#sym-65887)

<a id="sym-65893"></a>

## gs4::SkinWeightMeshSplicer::SkinWeightMeshSplicer

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/skinweightsplicer/SkinWeightMeshSplicer.cpp, строка 17 · function

```
gs4::SkinWeightMeshSplicer::SkinWeightMeshSplicer(ConstArrayView<const PoolSpliceParamsImpl * > poolSpliceParams,std::uint16_t meshIndex,MemoryResource * memRes)
```

AST · строки 17–34

```
19 Инициализирует — : genePools{memRes}, jointIndices{}, skinWeightCount{}, maximumInfluences{}
24 Если (poolSpliceParams.size() > 0)
25   Объявляет — auto genePool = poolSpliceParams[0]->getGenePool();
26   Записывает в jointIndices значение &genePool->getSkinWeightJointIndices()[meshIndex]
27   Записывает в maximumInfluences значение genePool->getMaximumInfluencesPerVertex(meshIndex)
28   Записывает в skinWeightCount значение genePool->getSkinWeightsCount(meshIndex)
29   Вызывает genePools.reserve(poolSpliceParams.size())
30   Перебор — for (auto pool : poolSpliceParams)
31     Вызывает genePools.push_back(GenePoolDetails{pool, meshIndex})
```

<a id="sym-65894"></a>

## gs4::SkinWeightMeshSplicer::getJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/skinweightsplicer/SkinWeightMeshSplicer.cpp, строка 37 · function

```
ConstArrayView<std::uint16_t> gs4::SkinWeightMeshSplicer::getJointIndices(std::uint32_t vertexIndex) const
```

AST · строки 37–39

```
38 Возвращает (*jointIndices)[vertexIndex]
```

<a id="sym-65895"></a>

## gs4::SkinWeightMeshSplicer::getMemoryResource

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/skinweightsplicer/SkinWeightMeshSplicer.cpp, строка 42 · function

```
MemoryResource * gs4::SkinWeightMeshSplicer::getMemoryResource() const
```

AST · строки 42–44

```
43 Возвращает genePools.get_allocator().getMemoryResource()
```

<a id="sym-65896"></a>

## gs4::SkinWeightMeshSplicer::GenePoolDetails::GenePoolDetails

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/skinweightsplicer/SkinWeightMeshSplicer.cpp, строка 47 · function

```
gs4::SkinWeightMeshSplicer::GenePoolDetails::GenePoolDetails(const PoolSpliceParamsImpl * pool,std::uint16_t meshIndex)
```

Границы Ctags · строки 47–51

```
50 Пустое тело функции.
```

<a id="sym-65897"></a>

## gs4::SkinWeightMeshSplicer::spliceMesh

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/skinweightsplicer/SkinWeightMeshSplicer.cpp, строка 54 · function

```
Vector<RawVertexSkinWeights> gs4::SkinWeightMeshSplicer::spliceMesh(const Vector<RawVertexSkinWeights> & baseArchSkinWeights,MemoryResource * outputMemRes) const
```

AST · строки 54–68

```
56 Объявляет — Vector<RawVertexSkinWeights> outputSkinWeights{baseArchSkinWeights.begin(), baseArchSkinWeights.end(), outputMemRes};
57 Объявляет — const std::size_t blockCount = getBlockCount(skinWeightCount);
58 Объявляет — constexpr std::uint16_t blockCapacity = 16u;
59 Если (blockCount > 0)
60   Объявляет — std::uint32_t blockIndex = 0u;
61   Цикл — for (; blockIndex < blockCount - 1u; ++blockIndex)
62     Вызывает spliceBlock(blockIndex, {outputSkinWeights.data() + blockIndex * blockCapacity, blockCapacity})
64   Объявляет — const auto blockSize = skinWeightCount - blockIndex * blockCapacity;
65   Вызывает spliceBlock(blockIndex, {outputSkinWeights.data() + blockIndex * blockCapacity, blockSize})
67 Возвращает outputSkinWeights
```

<a id="sym-65898"></a>

## gs4::SkinWeightMeshSplicer::spliceBlock

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/skinweightsplicer/SkinWeightMeshSplicer.cpp, строка 71 · function

```
void gs4::SkinWeightMeshSplicer::spliceBlock(std::uint32_t blockIndex,ArrayView<RawVertexSkinWeights> outputBlock) const
```

AST · строки 71–94

```
72 Объявляет — auto maximumJointCount = static_cast<std::uint16_t>(genePools[0].meshDNABlocks[blockIndex].columnCount());
73 Объявляет — AlignedVBlock16Vector weights{maximumJointCount, {}, getMemoryResource()};
74 Объявляет — const auto weightSum = spliceAndNormalize(blockIndex, weights);
76 Объявляет — constexpr std::uint16_t blockSize = 16u;
77 Объявляет — std::uint32_t vtxIndex = blockIndex * blockSize;
78 Цикл — for (std::uint32_t vtxOffset = 0; vtxOffset < outputBlock.size(); vtxOffset++)
79   Если (weightSum[vtxOffset] == 0.0f)
80     Переходит к следующей итерации — continue;
82   Объявляет — auto& vtxRes = outputBlock[vtxOffset];
83   Объявляет — auto vtxJointIndices = getJointIndices(vtxIndex + vtxOffset);
84   Вызывает vtxRes.jointIndices.assign(vtxJointIndices.begin(), vtxJointIndices.end())
85   Вызывает vtxRes.weights.resize(vtxRes.jointIndices.size())
87   Цикл — for (std::uint16_t jntPos = 0; jntPos < vtxRes.jointIndices.size(); jntPos++)
88     Записывает в vtxRes.weights[jntPos] значение weights[jntPos][vtxOffset]
90   Если (vtxRes.jointIndices.size() > maximumInfluences)
91     Вызывает prune(vtxRes)
```

<a id="sym-65899"></a>

## gs4::SkinWeightMeshSplicer::spliceAndNormalize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/skinweightsplicer/SkinWeightMeshSplicer.cpp, строка 97 · function

```
VBlock<16u> gs4::SkinWeightMeshSplicer::spliceAndNormalize(std::uint32_t blockIndex,AlignedVBlock16Vector & blockResult) const
```

AST · строки 97–143

```
98 Операция — using TF256 = typename GetTF256<CT>::type;
99 Объявляет — alignas(64) VBlock<16> totalSumBlock{};
100 Объявляет — TF256 totalSum0{};
101 Объявляет — TF256 totalSum1{};
103 Перебор — for (const auto& genePool : genePools)
104   Объявляет — const auto& weights = genePool.meshWeights[blockIndex];
105   Объявляет — const auto& dnas = genePool.meshDNABlocks[blockIndex];
106   Перебор — for (std::uint16_t dnaIdx : genePool.dnaIndices)
107     Объявляет — const auto weight0 = trimd::abs(TF256::fromAlignedSource(weights[dnaIdx].v + 0u));
108     Объявляет — const auto weight1 = trimd::abs(TF256::fromAlignedSource(weights[dnaIdx].v + 8u));
110     Цикл — for (std::size_t jntPos = 0; jntPos < blockResult.size(); jntPos++)
111       Объявляет — auto res0 = TF256::fromAlignedSource(blockResult[jntPos].v + 0u);
112       Объявляет — auto res1 = TF256::fromAlignedSource(blockResult[jntPos].v + 8u);
114       Объявляет — const auto dna0 = TF256::fromAlignedSource(dnas[dnaIdx][jntPos].v + 0u) * weight0;
115       Объявляет — const auto dna1 = TF256::fromAlignedSource(dnas[dnaIdx][jntPos].v + 8u) * weight1;
117       Обновляет res0 операцией += с dna0
118       Обновляет res1 операцией += с dna1
120       Обновляет totalSum0 операцией += с dna0
121       Обновляет totalSum1 операцией += с dna1
123       Вызывает res0.alignedStore(blockResult[jntPos].v + 0u)
124       Вызывает res1.alignedStore(blockResult[jntPos].v + 8u)
128 Вызывает totalSum0.alignedStore(totalSumBlock.v + 0u)
129 Вызывает totalSum1.alignedStore(totalSumBlock.v + 8u)
131 Объявляет — TF256 mmOnes{1.0f};
132 Записывает в totalSum0 значение mmOnes / totalSum0
133 Записывает в totalSum1 значение mmOnes / totalSum1
135 Цикл — for (std::size_t jntPos = 0; jntPos < blockResult.size(); jntPos++)
136   Объявляет — const auto res0 = TF256::fromAlignedSource(blockResult[jntPos].v + 0u) * totalSum0;
137   Объявляет — const auto res1 = TF256::fromAlignedSource(blockResult[jntPos].v + 8u) * totalSum1;
139   Вызывает res0.alignedStore(blockResult[jntPos].v + 0u)
140   Вызывает res1.alignedStore(blockResult[jntPos].v + 8u)
142 Возвращает totalSumBlock
```

<a id="sym-65900"></a>

## gs4::SkinWeightMeshSplicer::SSE::spliceAndNormalize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/skinweightsplicer/SkinWeightMeshSplicer.cpp, строка 146 · function

```
VBlock<16u> gs4::SkinWeightMeshSplicer::SSE::spliceAndNormalize(std::uint32_t blockIndex,AlignedVBlock16Vector & blockResult) const
```

AST · строки 146–215

```
148 Операция — using TF128 = typename GetTF128<CalculationType::SSE>::type;
149 Объявляет — alignas(64) VBlock<16> totalSumBlock{};
150 Объявляет — TF128 totalSum0{};
151 Объявляет — TF128 totalSum1{};
152 Объявляет — TF128 totalSum2{};
153 Объявляет — TF128 totalSum3{};
155 Перебор — for (const auto& genePool : genePools)
156   Объявляет — const auto& weights = genePool.meshWeights[blockIndex];
157   Объявляет — const auto& dnas = genePool.meshDNABlocks[blockIndex];
158   Перебор — for (std::uint16_t dnaIdx : genePool.dnaIndices)
159     Объявляет — const auto weight0 = (TF128::fromAlignedSource(weights[dnaIdx].v + 0u));
160     Объявляет — const auto weight1 = (TF128::fromAlignedSource(weights[dnaIdx].v + 4u));
161     Объявляет — const auto weight2 = (TF128::fromAlignedSource(weights[dnaIdx].v + 8u));
162     Объявляет — const auto weight3 = (TF128::fromAlignedSource(weights[dnaIdx].v + 12u));
164     Цикл — for (std::size_t jntPos = 0; jntPos < blockResult.size(); jntPos++)
165       Объявляет — auto res0 = TF128::fromAlignedSource(blockResult[jntPos].v + 0u);
166       Объявляет — auto res1 = TF128::fromAlignedSource(blockResult[jntPos].v + 4u);
167       Объявляет — auto res2 = TF128::fromAlignedSource(blockResult[jntPos].v + 8u);
168       Объявляет — auto res3 = TF128::fromAlignedSource(blockResult[jntPos].v + 12u);
170       Объявляет — const auto dna0 = TF128::fromAlignedSource(dnas[dnaIdx][jntPos].v + 0u) * weight0;
171       Объявляет — const auto dna1 = TF128::fromAlignedSource(dnas[dnaIdx][jntPos].v + 4u) * weight1;
172       Объявляет — const auto dna2 = TF128::fromAlignedSource(dnas[dnaIdx][jntPos].v + 8u) * weight2;
173       Объявляет — const auto dna3 = TF128::fromAlignedSource(dnas[dnaIdx][jntPos].v + 12u) * weight3;
175       Обновляет res0 операцией += с dna0
176       Обновляет res1 операцией += с dna1
177       Обновляет res2 операцией += с dna2
178       Обновляет res3 операцией += с dna3
180       Обновляет totalSum0 операцией += с dna0
181       Обновляет totalSum1 операцией += с dna1
182       Обновляет totalSum2 операцией += с dna2
183       Обновляет totalSum3 операцией += с dna3
185       Вызывает res0.alignedStore(blockResult[jntPos].v + 0u)
186       Вызывает res1.alignedStore(blockResult[jntPos].v + 4u)
187       Вызывает res2.alignedStore(blockResult[jntPos].v + 8u)
188       Вызывает res3.alignedStore(blockResult[jntPos].v + 12u)
192 Вызывает totalSum0.alignedStore(totalSumBlock.v + 0u)
193 Вызывает totalSum1.alignedStore(totalSumBlock.v + 4u)
194 Вызывает totalSum2.alignedStore(totalSumBlock.v + 8u)
195 Вызывает totalSum3.alignedStore(totalSumBlock.v + 12u)
197 Объявляет — const TF128 ones{1.0f};
198 Записывает в totalSum0 значение ones / totalSum0
199 Записывает в totalSum1 значение ones / totalSum1
200 Записывает в totalSum2 значение ones / totalSum2
201 Записывает в totalSum3 значение ones / totalSum3
203 Цикл — for (std::size_t jntPos = 0; jntPos < blockResult.size(); jntPos++)
204   Объявляет — const auto res0 = TF128::fromAlignedSource(blockResult[jntPos].v + 0u) * totalSum0;
205   Объявляет — const auto res1 = TF128::fromAlignedSource(blockResult[jntPos].v + 4u) * totalSum1;
206   Объявляет — const auto res2 = TF128::fromAlignedSource(blockResult[jntPos].v + 8u) * totalSum2;
207   Объявляет — const auto res3 = TF128::fromAlignedSource(blockResult[jntPos].v + 12u) * totalSum3;
209   Вызывает res0.alignedStore(blockResult[jntPos].v + 0u)
210   Вызывает res1.alignedStore(blockResult[jntPos].v + 4u)
211   Вызывает res2.alignedStore(blockResult[jntPos].v + 8u)
212   Вызывает res3.alignedStore(blockResult[jntPos].v + 12u)
214 Возвращает totalSumBlock
```

<a id="sym-65901"></a>

## gs4::SkinWeightMeshSplicer::prune

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/skinweightsplicer/SkinWeightMeshSplicer.cpp, строка 218 · function

```
void gs4::SkinWeightMeshSplicer::prune(RawVertexSkinWeights & vtxRes) const
```

AST · строки 218–247

```
219 Объявляет — auto& weights = vtxRes.weights;
220 Объявляет — auto& jntIndices = vtxRes.jointIndices;
221 Объявляет — auto pruningSize = static_cast<std::uint32_t>(jntIndices.size() - maximumInfluences);
223 Цикл — for (std::uint32_t i = pruningSize; i < weights.size(); i++)
224   Цикл — for (std::uint32_t j = i - pruningSize; j < i; j++)
225     Если (weights[j] < weights[i])
226       Вызывает std::swap(weights[j], weights[i])
227       Вызывает std::swap(jntIndices[j], jntIndices[i])
228       Выходит из ближайшего цикла или switch — break;
240 Объявляет — const int distance = static_cast<int>(pruningSize) * -1;
241 Объявляет — const float normRatio = 1.0f / (1.0f - std::accumulate(std::next(weights.end(), distance), weights.end(), 0.0f));
242 Вызывает weights.resize(maximumInfluences)
243 Вызывает jntIndices.resize(maximumInfluences)
244 Перебор — for (auto& weight : weights)
245   Обновляет weight операцией *= с normRatio
```

<a id="sym-65902"></a>

## gs4::SkinWeightMeshSplicer::GenePoolDetails::GenePoolDetails

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/skinweightsplicer/SkinWeightMeshSplicer.h, строка 26 · prototype

```
gs4::SkinWeightMeshSplicer::GenePoolDetails::GenePoolDetails(const PoolSpliceParamsImpl * pool,std::uint16_t meshIndex)
```

[Разбор связанной реализации](symbols-0066.md#sym-65896)

<a id="sym-65903"></a>

## gs4::SkinWeightMeshSplicer::SkinWeightMeshSplicer

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/skinweightsplicer/SkinWeightMeshSplicer.h, строка 33 · prototype

```
gs4::SkinWeightMeshSplicer::SkinWeightMeshSplicer(ConstArrayView<const PoolSpliceParamsImpl * > pools,std::uint16_t meshIndex,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0066.md#sym-65893)

<a id="sym-65904"></a>

## gs4::SkinWeightMeshSplicer::spliceMesh

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/skinweightsplicer/SkinWeightMeshSplicer.h, строка 34 · prototype

```
Vector<RawVertexSkinWeights> gs4::SkinWeightMeshSplicer::spliceMesh(const Vector<RawVertexSkinWeights> & baseArchetypeMeshSkinWeights,MemoryResource * outputMemRes) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65897)

<a id="sym-65905"></a>

## gs4::SkinWeightMeshSplicer::getJointIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/skinweightsplicer/SkinWeightMeshSplicer.h, строка 38 · prototype

```
ConstArrayView<std::uint16_t> gs4::SkinWeightMeshSplicer::getJointIndices(std::uint32_t vertexIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65894)

<a id="sym-65906"></a>

## gs4::SkinWeightMeshSplicer::getMemoryResource

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/skinweightsplicer/SkinWeightMeshSplicer.h, строка 39 · prototype

```
MemoryResource * gs4::SkinWeightMeshSplicer::getMemoryResource() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65895)

<a id="sym-65907"></a>

## gs4::SkinWeightMeshSplicer::prune

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/skinweightsplicer/SkinWeightMeshSplicer.h, строка 41 · prototype

```
void gs4::SkinWeightMeshSplicer::prune(RawVertexSkinWeights & vtxRes) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65901)

<a id="sym-65908"></a>

## gs4::SkinWeightMeshSplicer::spliceAndNormalize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/skinweightsplicer/SkinWeightMeshSplicer.h, строка 42 · prototype

```
VBlock<16> gs4::SkinWeightMeshSplicer::spliceAndNormalize(std::uint32_t blockIndex,AlignedVBlock16Vector & blockResult) const
```

Реализация для этой записи пока не установлена.

<a id="sym-65909"></a>

## gs4::SkinWeightMeshSplicer::spliceBlock

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/skinweightsplicer/SkinWeightMeshSplicer.h, строка 44 · prototype

```
void gs4::SkinWeightMeshSplicer::spliceBlock(std::uint32_t blockIndex,ArrayView<RawVertexSkinWeights> outputBlock) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65898)

<a id="sym-65910"></a>

## gs4::SkinWeightSplicer::splice

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/skinweightsplicer/SkinWeightSplicer.cpp, строка 36 · function

```
void gs4::SkinWeightSplicer::splice(const SpliceDataInterface * spliceData,GeneSplicerDNAReader * output_)
```

AST · строки 36–53

```
37 Объявляет — auto output = static_cast<GeneSplicerDNAReaderImpl*>(output_);
38 Объявляет — auto outputMemRes = output->getMemoryResource();
40 Объявляет — const auto& baseArch = spliceData->getBaseArchetype();
42 Объявляет — auto skinWeightPredicate = [](const RawGenes& baseArchetype, const PoolSpliceParamsImpl* pool, std::uint16_t meshIndex) { return baseArchetype.getSkinWeightsCount(meshIndex) == pool->getGenePool()->getSkinWeightsCount(meshIndex); };
45 Объявляет — auto poolsToSplice = filterPoolSpliceParamsPerMesh(spliceData, skinWeightPredicate, outputMemRes);
47 Цикл — for (std::uint16_t meshIdx = 0u; meshIdx < baseArch.getMeshCount(); meshIdx++)
48   Объявляет — auto baseArchSkinWeights = baseArch.getSkinWeights();
49   Объявляет — SkinWeightMeshSplicer<CT> meshSkinWeightPoolViewer{poolsToSplice[meshIdx], meshIdx, outputMemRes};
50   Объявляет — auto meshResult = meshSkinWeightPoolViewer.spliceMesh(baseArchSkinWeights[meshIdx], outputMemRes);
51   Вызывает output->setSkinWeights(meshIdx, std::move(meshResult))
```

<a id="sym-65911"></a>

## gs4::SkinWeightSplicer::splice::__anond26038e40102

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/skinweightsplicer/SkinWeightSplicer.cpp, строка 42 · function

```
gs4::SkinWeightSplicer::splice::__anond26038e40102(const RawGenes& baseArchetype, const PoolSpliceParamsImpl* pool, std::uint16_t meshIndex)
```

Лямбда AST · строки 42–44

```
42 Захват лямбды — []
43 Возвращает baseArchetype.getSkinWeightsCount(meshIndex) == pool->getGenePool()->getSkinWeightsCount(meshIndex)
```

<a id="sym-65912"></a>

## gs4::SkinWeightSplicer::splice

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/skinweightsplicer/SkinWeightSplicer.h, строка 17 · prototype

```
void gs4::SkinWeightSplicer::splice(const SpliceDataInterface * spliceData,GeneSplicerDNAReader * output)
```

[Разбор связанной реализации](symbols-0066.md#sym-65910)

<a id="sym-65913"></a>

## gs4::operator ~

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/GenePoolMask.cpp, строка 9 · function

```
GenePoolMask gs4::operator ~(GenePoolMask a)
```

AST · строки 9–11

```
10 Возвращает static_cast<GenePoolMask>(~static_cast<std::uint32_t>(a))
```

<a id="sym-65914"></a>

## gs4::operator |

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/GenePoolMask.cpp, строка 13 · function

```
GenePoolMask gs4::operator |(GenePoolMask a,GenePoolMask b)
```

AST · строки 13–15

```
14 Возвращает static_cast<GenePoolMask>(static_cast<std::uint32_t>(a) | static_cast<std::uint32_t>(b))
```

<a id="sym-65915"></a>

## gs4::operator &

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/GenePoolMask.cpp, строка 17 · function

```
GenePoolMask gs4::operator &(GenePoolMask a,GenePoolMask b)
```

AST · строки 17–19

```
18 Возвращает static_cast<GenePoolMask>(static_cast<std::uint32_t>(a) & static_cast<std::uint32_t>(b))
```

<a id="sym-65916"></a>

## gs4::JointWeights::JointWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/JointWeights.cpp, строка 13 · function

```
gs4::JointWeights::JointWeights(const JointRegionAffiliationReader * regionAffiliationReader,MemoryResource * memRes)
```

AST · строки 13–23

```
13 Инициализирует — : weights{0ul, 0ul, memRes}, regionAffiliations{memRes}
16 Объявляет — std::uint16_t jointCount = regionAffiliationReader->getJointCount();
17 Вызывает regionAffiliations.reserve(jointCount)
18 Цикл — for (std::uint16_t jointIdx = 0; jointIdx < jointCount; jointIdx++)
19   Объявляет — const auto indices = regionAffiliationReader->getJointRegionIndices(jointIdx);
20   Объявляет — const auto values = regionAffiliationReader->getJointRegionAffiliation(jointIdx);
21   Вызывает regionAffiliations.emplace_back(indices, values, memRes)
```

<a id="sym-65917"></a>

## gs4::JointWeights::empty

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/JointWeights.cpp, строка 25 · function

```
bool gs4::JointWeights::empty() const
```

AST · строки 25–27

```
26 Возвращает weights.size() == 0ul
```

<a id="sym-65918"></a>

## gs4::JointWeights::clear

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/JointWeights.cpp, строка 29 · function

```
void gs4::JointWeights::clear()
```

AST · строки 29–32

```
30 Объявляет — auto memRes = weights.getAllocator().getMemoryResource();
31 Записывает в weights значение TiledMatrix2D<16u>{0u, 0u, memRes}
```

<a id="sym-65919"></a>

## gs4::JointWeights::compute

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/JointWeights.cpp, строка 34 · function

```
void gs4::JointWeights::compute(const SpliceWeights & spliceWeights,ConstArrayView<std::uint16_t> dnaIndices)
```

AST · строки 34–75

```
35 Вызывает clear()
36 Объявляет — auto memRes = weights.getAllocator().getMemoryResource();
37 Объявляет — const auto spliceWeightsData = spliceWeights.getData();
38 Объявляет — const auto jointCount = static_cast<std::uint16_t>(regionAffiliations.size());
39 Объявляет — std::uint16_t dnaCount = spliceWeights.getDNACount();
41 Объявляет — constexpr auto blockSize = TiledMatrix2D<16u>::value_type::size();
42 Объявляет — const auto endIdx = static_cast<std::uint16_t>(jointCount / blockSize);
43 Объявляет — const auto remainder = static_cast<std::uint16_t>(jointCount % blockSize);
44 Объявляет — const auto blockCount = static_cast<std::uint16_t>(endIdx + (1u && remainder));
46 Записывает в weights значение TiledMatrix2D<16u>{blockCount, dnaCount, memRes}
47 Если (jointCount == 0)
48   Завершает вызов без значения
51 Цикл — for (std::uint16_t blockIdx = 0u; blockIdx < endIdx; ++blockIdx)
53   Перебор — for (std::uint16_t dnaIdx : dnaIndices)
54     Объявляет — const auto spliceWeightsPerRegion = spliceWeightsData[dnaIdx];
55     Объявляет — auto& block = weights[blockIdx][dnaIdx];
56     Объявляет — auto jntIdx = static_cast<std::uint16_t>(blockIdx * blockSize);
58     Цикл — for (std::size_t i = 0; i < blockSize; i += 4u)
59       Объявляет — const auto targetIndex = static_cast<std::uint16_t>(jntIdx + i);
60       Записывает в block[i] значение regionAffiliations[targetIndex].totalWeightAcrossRegions(spliceWeightsPerRegion)
61       Записывает в block[i + 1u] значение regionAffiliations[targetIndex + 1u].totalWeightAcrossRegions(spliceWeightsPerRegion)
62       Записывает в block[i + 2u] значение regionAffiliations[targetIndex + 2u].totalWeightAcrossRegions(spliceWeightsPerRegion)
63       Записывает в block[i + 3u] значение regionAffiliations[targetIndex + 3u].totalWeightAcrossRegions(spliceWeightsPerRegion)
67 Объявляет — auto lastBlock = weights[blockCount - 1u];
68 Объявляет — auto jntIdx = static_cast<std::uint16_t>(jointCount - remainder);
69 Цикл — for (std::uint16_t i = 0; i < remainder; i++)
70   Перебор — for (std::uint16_t dnaIdx : dnaIndices)
71     Записывает в lastBlock[dnaIdx][i] значение regionAffiliations[jntIdx].totalWeightAcrossRegions(spliceWeightsData[dnaIdx])
73   Операция — jntIdx++
```

<a id="sym-65920"></a>

## gs4::JointWeights::getData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/JointWeights.cpp, строка 78 · function

```
const TiledMatrix2D<16u> & gs4::JointWeights::getData() const
```

Границы Ctags · строки 78–80

```
79 Возвращает weights
```

<a id="sym-65921"></a>

## gs4::JointWeights::JointWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/JointWeights.h, строка 18 · prototype

```
gs4::JointWeights::JointWeights(const JointRegionAffiliationReader * jointRegionAffiliation,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0066.md#sym-65916)

<a id="sym-65922"></a>

## gs4::JointWeights::compute

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/JointWeights.h, строка 20 · prototype

```
void gs4::JointWeights::compute(const SpliceWeights & spliceWeights,ConstArrayView<std::uint16_t> dnaIndices)
```

[Разбор связанной реализации](symbols-0066.md#sym-65919)

<a id="sym-65923"></a>

## gs4::JointWeights::empty

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/JointWeights.h, строка 22 · prototype

```
bool gs4::JointWeights::empty() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65917)

<a id="sym-65924"></a>

## gs4::JointWeights::clear

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/JointWeights.h, строка 23 · prototype

```
void gs4::JointWeights::clear()
```

[Разбор связанной реализации](symbols-0066.md#sym-65918)

<a id="sym-65925"></a>

## gs4::JointWeights::getData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/JointWeights.h, строка 24 · prototype

```
const TiledMatrix2D<16u> & gs4::JointWeights::getData() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65920)

<a id="sym-65926"></a>

## gs4::filterPoolSpliceParamsPerMesh

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsFilter.h, строка 13 · function

```
VariableWidthMatrix<const PoolSpliceParamsImpl * > gs4::filterPoolSpliceParamsPerMesh(const SpliceDataInterface * spliceData,TFilter predicate,MemoryResource * memRes)
```

AST · строки 13–32

```
16 Объявляет — const auto& baseArchetype = spliceData->getBaseArchetype();
17 Объявляет — VariableWidthMatrix<const PoolSpliceParamsImpl*> poolParams{memRes};
18 Объявляет — auto pools = spliceData->getAllPoolParams();
19 Объявляет — const std::uint16_t meshCount = baseArchetype.getMeshCount();
20 Вызывает poolParams.reserve(meshCount, meshCount * pools.size())
22 Цикл — for (std::uint16_t meshIdx = 0; meshIdx < meshCount; meshIdx++)
23   Вызывает poolParams.appendRow(0u)
24   Перебор — for (auto pool : pools)
25     Если (pool->isMeshEnabled(meshIdx) && predicate(baseArchetype, pool, meshIdx))
26       Вызывает poolParams.append(meshIdx, pool)
30 Вызывает poolParams.shrinkToFit()
31 Возвращает poolParams
```

<a id="sym-65927"></a>

## gs4::PoolSpliceParams::~PoolSpliceParams

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.cpp, строка 31 · prototype

```
gs4::PoolSpliceParams::~PoolSpliceParams()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-65928"></a>

## gs4::PoolSpliceParamsImpl::compatible

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.cpp, строка 41 · function

```
bool gs4::PoolSpliceParamsImpl::compatible(const RegionAffiliationReader * regionAffiliationReader,const GenePool * genePool_,MemoryResource * memRes)
```

AST · строки 41–85

```
45 Вызывает status.reset()
46 Объявляет — auto genePool = PImplExtractor<GenePool>::get(genePool_);
47 Если (genePool == nullptr)
48   Вызывает status.set(PoolSpliceParams::GenePoolIncompatible, "GenePool is std::moved and thus nullptr")
49   Возвращает false
52 Объявляет — auto addReport = [memRes](String<char>& message, std::uint32_t genePoolCount, std::uint32_t rafCount) { message += String<char>{" GenePool has ", memRes} + String<char>{std::to_string(genePoolCount).c_str(), memRes} + String<char>{", RegionAffilation has ", memRes} + String<char>{std::to_string(rafCount).c_str(), memRes}; };
56 Объявляет — const std::uint16_t genePoolMeshCount = genePool->getMeshCount();
57 Объявляет — const std::uint16_t rafMeshCount = regionAffiliationReader->getMeshCount();
58 Если (genePoolMeshCount != rafMeshCount)
59   Объявляет — String<char> errorMessage{"Mesh count:", memRes};
60   Вызывает addReport(errorMessage, genePoolMeshCount, rafMeshCount)
61   Вызывает status.set(PoolSpliceParams::GenePoolIncompatible, errorMessage.c_str())
62   Возвращает false
64 Цикл — for (std::uint16_t meshIdx = 0; meshIdx < genePoolMeshCount; meshIdx++)
65   Объявляет — const std::uint32_t genePoolVertexCount = genePool->getVertexCount(meshIdx);
66   Объявляет — const std::uint32_t rafVertexCount = regionAffiliationReader->getVertexCount(meshIdx);
68   Если (genePoolVertexCount != rafVertexCount)
69     Объявляет — String<char> errorMessage = String<char>{"Vertex count at mesh index ", memRes} + std::to_string(meshIdx).c_str() + ":";
71     Вызывает addReport(errorMessage, genePoolVertexCount, rafVertexCount)
72     Вызывает status.set(PoolSpliceParams::GenePoolIncompatible, errorMessage.c_str())
73     Возвращает false
76 Объявляет — const std::uint16_t genePoolJointCount = genePool->getJointCount();
77 Объявляет — const std::uint16_t rafJointCount = regionAffiliationReader->getJointCount();
78 Если (genePoolJointCount != rafJointCount)
79   Объявляет — String<char> errorMessage{"Joint count:", memRes};
80   Вызывает addReport(errorMessage, genePoolJointCount, rafJointCount)
81   Вызывает status.set(PoolSpliceParams::GenePoolIncompatible, errorMessage.c_str())
82   Возвращает false
84 Возвращает true
```

<a id="sym-65929"></a>

## gs4::PoolSpliceParamsImpl::compatible::__anon7d765d700102

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.cpp, строка 52 · function

```
gs4::PoolSpliceParamsImpl::compatible::__anon7d765d700102(String<char>& message, std::uint32_t genePoolCount, std::uint32_t rafCount)
```

Лямбда AST · строки 52–55

```
52 Захват лямбды — [memRes]
53 Обновляет message операцией += с String<char>{" GenePool has ", memRes} + String<char>{std::to_string(genePoolCount).c_str(), memRes} + String<char>{", RegionAffilation has ", memRes} + String<char>{std::to_string(rafCount).c_str(), memRes}
```

<a id="sym-65930"></a>

## gs4::PoolSpliceParamsImpl::create

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.cpp, строка 87 · function

```
PoolSpliceParamsImpl * gs4::PoolSpliceParamsImpl::create(const RegionAffiliationReader * regionAffiliationReader,const GenePool * genePool,MemoryResource * memRes)
```

AST · строки 87–95

```
90 Объявляет — PolyAllocator<PoolSpliceParamsImpl> alloc{memRes};
91 Если (compatible(regionAffiliationReader, genePool, memRes))
92   Возвращает alloc.newObject(regionAffiliationReader, PImplExtractor<GenePool>::get(genePool), memRes)
94 Возвращает nullptr
```

<a id="sym-65931"></a>

## gs4::PoolSpliceParamsImpl::destroy

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.cpp, строка 97 · function

```
void gs4::PoolSpliceParamsImpl::destroy(PoolSpliceParamsImpl * instance)
```

AST · строки 97–100

```
98 Объявляет — PolyAllocator<PoolSpliceParamsImpl> alloc{instance->memRes};
99 Вызывает alloc.deleteObject(instance)
```

<a id="sym-65932"></a>

## gs4::PoolSpliceParamsImpl::PoolSpliceParamsImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.cpp, строка 102 · function

```
gs4::PoolSpliceParamsImpl::PoolSpliceParamsImpl(const RegionAffiliationReader * regionAffiliationReader_,const GenePoolInterface * genePool_,MemoryResource * memRes_)
```

AST · строки 102–116

```
104 Инициализирует — : memRes{memRes_}, genePool{genePool_}, spliceWeights{genePool->getDNACount(), regionAffiliationReader_->getRegionCount(), memRes_}, vertexWeights{regionAffiliationReader_, memRes_}, jointWeights{regionAffiliationReader_, memRes_}, dnaIndices{genePool->getDNACount(), {}, memRes}, meshIndices{regionAffiliationReader_->getMeshCount(), {}, memRes_}, jointBehaviorOutputIndexTargets{genePool->getJointCount(), memRes}, scale{1.0f}
114 Вызывает std::iota(meshIndices.begin(), meshIndices.end(), static_cast<std::uint16_t>(0u))
115 Вызывает std::iota(dnaIndices.begin(), dnaIndices.end(), static_cast<std::uint16_t>(0u))
```

<a id="sym-65933"></a>

## gs4::PoolSpliceParamsImpl::getSpliceWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.cpp, строка 118 · function

```
ConstArrayView<float> gs4::PoolSpliceParamsImpl::getSpliceWeights(std::uint16_t dnaIndex) const
```

Возвращает результат spliceWeights.get с аргументами dnaIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–120

```
119 Возвращает spliceWeights.get(dnaIndex)
```

<a id="sym-65934"></a>

## gs4::PoolSpliceParamsImpl::setSpliceWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.cpp, строка 122 · function

```
void gs4::PoolSpliceParamsImpl::setSpliceWeights(std::uint16_t dnaStartIndex,const float * weights,std::uint32_t count)
```

AST · строки 122–125

```
123 Вызывает clearAll()
124 Вызывает spliceWeights.set(dnaStartIndex, ConstArrayView<float>{weights, count})
```

<a id="sym-65935"></a>

## gs4::PoolSpliceParamsImpl::getVertexWeightsData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.cpp, строка 130 · function

```
const Vector<TiledMatrix2D<16u>> & gs4::PoolSpliceParamsImpl::getVertexWeightsData() const
```

Границы Ctags · строки 130–135

```
131 Если (vertexWeights.empty())
132   Вызывает vertexWeights.compute(spliceWeights, getMeshIndices(), getDNAIndices())
134 Возвращает vertexWeights.getData()
```

<a id="sym-65936"></a>

## gs4::PoolSpliceParamsImpl::getJointWeightsData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.cpp, строка 137 · function

```
const TiledMatrix2D<16u> & gs4::PoolSpliceParamsImpl::getJointWeightsData() const
```

Границы Ctags · строки 137–142

```
138 Если (jointWeights.empty())
139   Вызывает jointWeights.compute(spliceWeights, getDNAIndices())
141 Возвращает jointWeights.getData()
```

<a id="sym-65937"></a>

## gs4::PoolSpliceParamsImpl::getSpliceWeightsData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.cpp, строка 144 · function

```
const Matrix2D<float> & gs4::PoolSpliceParamsImpl::getSpliceWeightsData() const
```

Возвращает результат spliceWeights.getData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 144–146

```
145 Возвращает spliceWeights.getData()
```

<a id="sym-65938"></a>

## gs4::PoolSpliceParamsImpl::setMeshFilter

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.cpp, строка 148 · function

```
void gs4::PoolSpliceParamsImpl::setMeshFilter(const std::uint16_t * meshIndices_,std::uint16_t count)
```

AST · строки 148–151

```
149 Вызывает meshIndices.assign(meshIndices_, meshIndices_ + count)
150 Вызывает clearAll()
```

<a id="sym-65939"></a>

## gs4::PoolSpliceParamsImpl::setDNAFilter

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.cpp, строка 153 · function

```
void gs4::PoolSpliceParamsImpl::setDNAFilter(const std::uint16_t * dnaIndices_,std::uint16_t count)
```

AST · строки 153–157

```
154 Вызывает dnaIndices.assign(dnaIndices_, dnaIndices_ + count)
155 Вызывает std::sort(dnaIndices.begin(), dnaIndices.end())
156 Вызывает clearAll()
```

<a id="sym-65940"></a>

## gs4::PoolSpliceParamsImpl::clearFilters

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.cpp, строка 159 · function

```
void gs4::PoolSpliceParamsImpl::clearFilters()
```

AST · строки 159–167

```
160 Объявляет — std::uint16_t meshCount = genePool->getMeshCount();
161 Вызывает meshIndices.resize(meshCount)
162 Вызывает std::iota(meshIndices.begin(), meshIndices.end(), std::uint16_t{})
163 Объявляет — std::uint16_t dnaCount = genePool->getDNACount();
164 Вызывает dnaIndices.resize(dnaCount)
165 Вызывает std::iota(dnaIndices.begin(), dnaIndices.end(), std::uint16_t{})
166 Вызывает clearAll()
```

<a id="sym-65941"></a>

## gs4::PoolSpliceParamsImpl::getMeshIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.cpp, строка 169 · function

```
ConstArrayView<std::uint16_t> gs4::PoolSpliceParamsImpl::getMeshIndices() const
```

AST · строки 169–171

```
170 Возвращает ConstArrayView<std::uint16_t>{meshIndices}
```

<a id="sym-65942"></a>

## gs4::PoolSpliceParamsImpl::getDNAIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.cpp, строка 173 · function

```
ConstArrayView<std::uint16_t> gs4::PoolSpliceParamsImpl::getDNAIndices() const
```

AST · строки 173–175

```
174 Возвращает {dnaIndices.data(), dnaIndices.size()}
```

<a id="sym-65943"></a>

## gs4::PoolSpliceParamsImpl::isMeshEnabled

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.cpp, строка 177 · function

```
bool gs4::PoolSpliceParamsImpl::isMeshEnabled(std::uint16_t meshIndex) const
```

AST · строки 177–179

```
178 Возвращает std::find(meshIndices.begin(), meshIndices.end(), meshIndex) != meshIndices.end()
```

<a id="sym-65944"></a>

## gs4::PoolSpliceParamsImpl::getGenePool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.cpp, строка 181 · function

```
const GenePoolInterface * gs4::PoolSpliceParamsImpl::getGenePool() const
```

AST · строки 181–183

```
182 Возвращает genePool
```

<a id="sym-65945"></a>

## gs4::PoolSpliceParamsImpl::generateJointBehaviorOutputIndexTargetOffsets

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.cpp, строка 185 · function

```
void gs4::PoolSpliceParamsImpl::generateJointBehaviorOutputIndexTargetOffsets(const RawGenes & baseArchetype)
```

AST · строки 185–196

```
186 Объявляет — const auto& jointBehaviorPoolOutput = genePool->getJointBehaviorOutputIndices();
187 Объявляет — auto baseArchJointBehavior = baseArchetype.getJointGroups();
188 Объявляет — const auto jointGroupCount = static_cast<std::uint16_t>(baseArchJointBehavior.size());
189 Если (jointBehaviorPoolOutput.rowCount() == jointGroupCount)
190   Цикл — for (std::uint16_t jointGroupIdx = 0u; jointGroupIdx < jointGroupCount; jointGroupIdx++)
191     Вызывает jointBehaviorOutputIndexTargets.mapJointGroup( jointBehaviorPoolOutput[jointGroupIdx], ConstArrayView<std::uint16_t>{baseArchJointBehavior[jointGroupIdx].outputIndices})
```

<a id="sym-65946"></a>

## gs4::PoolSpliceParamsImpl::getJointBehaviorOutputIndexTargetOffsets

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.cpp, строка 198 · function

```
const Matrix2D<std::uint8_t> & gs4::PoolSpliceParamsImpl::getJointBehaviorOutputIndexTargetOffsets() const
```

Возвращает результат jointBehaviorOutputIndexTargets.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 198–200

```
199 Возвращает jointBehaviorOutputIndexTargets.get()
```

<a id="sym-65947"></a>

## gs4::PoolSpliceParamsImpl::setScale

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.cpp, строка 202 · function

```
void gs4::PoolSpliceParamsImpl::setScale(float scale_)
```

Выполняет присваивание scale из scale_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 202–204

```
203 Записывает в scale значение scale_
```

<a id="sym-65948"></a>

## gs4::PoolSpliceParamsImpl::getScale

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.cpp, строка 206 · function

```
float gs4::PoolSpliceParamsImpl::getScale() const
```

AST · строки 206–208

```
207 Возвращает scale
```

<a id="sym-65949"></a>

## gs4::PoolSpliceParamsImpl::clearAll

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.cpp, строка 210 · function

```
void gs4::PoolSpliceParamsImpl::clearAll()
```

AST · строки 210–213

```
211 Вызывает vertexWeights.clear()
212 Вызывает jointWeights.clear()
```

<a id="sym-65950"></a>

## gs4::PoolSpliceParamsImpl::cacheAll

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.cpp, строка 215 · function

```
void gs4::PoolSpliceParamsImpl::cacheAll()
```

AST · строки 215–218

```
216 Вызывает vertexWeights.compute(spliceWeights, getMeshIndices(), getDNAIndices())
217 Вызывает jointWeights.compute(spliceWeights, getDNAIndices())
```

<a id="sym-65951"></a>

## gs4::PoolSpliceParamsImpl::getDNACount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.cpp, строка 220 · function

```
std::uint16_t gs4::PoolSpliceParamsImpl::getDNACount() const
```

Возвращает результат spliceWeights.getDNACount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–222

```
221 Возвращает spliceWeights.getDNACount()
```

<a id="sym-65952"></a>

## gs4::PoolSpliceParamsImpl::getRegionCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.cpp, строка 224 · function

```
std::uint16_t gs4::PoolSpliceParamsImpl::getRegionCount() const
```

Возвращает результат spliceWeights.getRegionCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–226

```
225 Возвращает spliceWeights.getRegionCount()
```

<a id="sym-65953"></a>

## gs4::PoolSpliceParamsImpl::create

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.h, строка 25 · prototype

```
PoolSpliceParamsImpl * gs4::PoolSpliceParamsImpl::create(const RegionAffiliationReader * regionAffiliationReader,const GenePool * genePool,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0066.md#sym-65930)

<a id="sym-65954"></a>

## gs4::PoolSpliceParamsImpl::destroy

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.h, строка 28 · prototype

```
void gs4::PoolSpliceParamsImpl::destroy(PoolSpliceParamsImpl * instance)
```

[Разбор связанной реализации](symbols-0066.md#sym-65931)

<a id="sym-65955"></a>

## gs4::PoolSpliceParamsImpl::compatible

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.h, строка 31 · prototype

```
bool gs4::PoolSpliceParamsImpl::compatible(const RegionAffiliationReader * regionAffiliationReader,const GenePool * genePool,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0066.md#sym-65928)

<a id="sym-65956"></a>

## gs4::PoolSpliceParamsImpl::PoolSpliceParamsImpl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.h, строка 36 · prototype

```
gs4::PoolSpliceParamsImpl::PoolSpliceParamsImpl(const RegionAffiliationReader * regionAffiliationReader,const GenePoolInterface * genePool,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0066.md#sym-65932)

<a id="sym-65957"></a>

## gs4::PoolSpliceParamsImpl::setSpliceWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.h, строка 40 · prototype

```
void gs4::PoolSpliceParamsImpl::setSpliceWeights(std::uint16_t dnaStartIndex,const float * weights,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65934)

<a id="sym-65958"></a>

## gs4::PoolSpliceParamsImpl::setMeshFilter

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.h, строка 41 · prototype

```
void gs4::PoolSpliceParamsImpl::setMeshFilter(const std::uint16_t * meshIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65938)

<a id="sym-65959"></a>

## gs4::PoolSpliceParamsImpl::setDNAFilter

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.h, строка 42 · prototype

```
void gs4::PoolSpliceParamsImpl::setDNAFilter(const std::uint16_t * dnaIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0066.md#sym-65939)

<a id="sym-65960"></a>

## gs4::PoolSpliceParamsImpl::clearFilters

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.h, строка 43 · prototype

```
void gs4::PoolSpliceParamsImpl::clearFilters()
```

[Разбор связанной реализации](symbols-0066.md#sym-65940)

<a id="sym-65961"></a>

## gs4::PoolSpliceParamsImpl::setScale

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.h, строка 44 · prototype

```
void gs4::PoolSpliceParamsImpl::setScale(float scale)
```

[Разбор связанной реализации](symbols-0066.md#sym-65947)

<a id="sym-65962"></a>

## gs4::PoolSpliceParamsImpl::generateJointBehaviorOutputIndexTargetOffsets

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.h, строка 46 · prototype

```
void gs4::PoolSpliceParamsImpl::generateJointBehaviorOutputIndexTargetOffsets(const RawGenes & baseArchetype)
```

[Разбор связанной реализации](symbols-0066.md#sym-65945)

<a id="sym-65963"></a>

## gs4::PoolSpliceParamsImpl::getJointBehaviorOutputIndexTargetOffsets

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.h, строка 47 · prototype

```
const Matrix2D<std::uint8_t> & gs4::PoolSpliceParamsImpl::getJointBehaviorOutputIndexTargetOffsets() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65946)

<a id="sym-65964"></a>

## gs4::PoolSpliceParamsImpl::getSpliceWeights

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.h, строка 49 · prototype

```
ConstArrayView<float> gs4::PoolSpliceParamsImpl::getSpliceWeights(std::uint16_t dnaIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65933)

<a id="sym-65965"></a>

## gs4::PoolSpliceParamsImpl::getMeshIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.h, строка 50 · prototype

```
ConstArrayView<std::uint16_t> gs4::PoolSpliceParamsImpl::getMeshIndices() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65941)

<a id="sym-65966"></a>

## gs4::PoolSpliceParamsImpl::getDNAIndices

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.h, строка 51 · prototype

```
ConstArrayView<std::uint16_t> gs4::PoolSpliceParamsImpl::getDNAIndices() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65942)

<a id="sym-65967"></a>

## gs4::PoolSpliceParamsImpl::isMeshEnabled

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.h, строка 53 · prototype

```
bool gs4::PoolSpliceParamsImpl::isMeshEnabled(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0066.md#sym-65943)

<a id="sym-65968"></a>

## gs4::PoolSpliceParamsImpl::getSpliceWeightsData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.h, строка 55 · prototype

```
const Matrix2D<float> & gs4::PoolSpliceParamsImpl::getSpliceWeightsData() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65937)

<a id="sym-65969"></a>

## gs4::PoolSpliceParamsImpl::getVertexWeightsData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.h, строка 56 · prototype

```
const Vector<TiledMatrix2D<16u>> & gs4::PoolSpliceParamsImpl::getVertexWeightsData() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65935)

<a id="sym-65970"></a>

## gs4::PoolSpliceParamsImpl::getJointWeightsData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.h, строка 57 · prototype

```
const TiledMatrix2D<16u> & gs4::PoolSpliceParamsImpl::getJointWeightsData() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65936)

<a id="sym-65971"></a>

## gs4::PoolSpliceParamsImpl::getGenePool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.h, строка 58 · prototype

```
const GenePoolInterface * gs4::PoolSpliceParamsImpl::getGenePool() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65944)

<a id="sym-65972"></a>

## gs4::PoolSpliceParamsImpl::getScale

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.h, строка 59 · prototype

```
float gs4::PoolSpliceParamsImpl::getScale() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65948)

<a id="sym-65973"></a>

## gs4::PoolSpliceParamsImpl::getDNACount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.h, строка 60 · prototype

```
std::uint16_t gs4::PoolSpliceParamsImpl::getDNACount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65951)

<a id="sym-65974"></a>

## gs4::PoolSpliceParamsImpl::getRegionCount

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.h, строка 61 · prototype

```
std::uint16_t gs4::PoolSpliceParamsImpl::getRegionCount() const
```

[Разбор связанной реализации](symbols-0066.md#sym-65952)

<a id="sym-65975"></a>

## gs4::PoolSpliceParamsImpl::cacheAll

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.h, строка 63 · prototype

```
void gs4::PoolSpliceParamsImpl::cacheAll()
```

[Разбор связанной реализации](symbols-0066.md#sym-65950)

<a id="sym-65976"></a>

## gs4::PoolSpliceParamsImpl::clearAll

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/PoolSpliceParamsImpl.h, строка 64 · prototype

```
void gs4::PoolSpliceParamsImpl::clearAll()
```

[Разбор связанной реализации](symbols-0066.md#sym-65949)

<a id="sym-65977"></a>

## gs4::RegionAffiliation::firstNSize

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/RegionAffiliation.h, строка 28 · function

```
std::size_t gs4::RegionAffiliation::firstNSize()
```

AST · строки 28–30

```
29 Возвращает N
```

<a id="sym-65978"></a>

## gs4::RegionAffiliation::RegionAffiliation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/RegionAffiliation.h, строка 32 · function

```
gs4::RegionAffiliation::RegionAffiliation(MemoryResource * memRes)
```

AST · строки 32–35

```
32 Инициализирует — : rest{memRes}, firstN{}
34 Пустое тело функции.
```

<a id="sym-65979"></a>

## gs4::RegionAffiliation::RegionAffiliation

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/RegionAffiliation.h, строка 37 · function

```
gs4::RegionAffiliation::RegionAffiliation(ConstArrayView<std::uint16_t> regionIndices,ConstArrayView<float> values,MemoryResource * memRes)
```

AST · строки 37–60

```
37 Инициализирует — : rest{memRes}, firstN{}
41 Вызывает assert(regionIndices.size() == values.size())
42 Вызывает ASSUME_TRUE(regionIndices.size() == values.size())
44 Объявляет — const std::size_t firstNLimit = std::min(firstNSize(), regionIndices.size());
45 Ветка препроцессора — #ifdef _MSC_VER
46   Операция — #pragma warning(push)
47   Операция — #pragma warning(disable : 28020)
49 Цикл — for (std::size_t i = 0u; i < firstNLimit; i++)
50   Записывает в firstN[i] значение IndexValue{values[i], regionIndices[i]}
52 Ветка препроцессора — #ifdef _MSC_VER
53   Операция — #pragma warning(pop)
56 Вызывает rest.reserve(regionIndices.size() - firstNLimit)
57 Цикл — for (std::size_t i = firstNLimit; i < regionIndices.size(); i++)
58   Вызывает rest.push_back(IndexValue{values[i], regionIndices[i]})
```

<a id="sym-65980"></a>

## gs4::RegionAffiliation::totalWeightAcrossRegions

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/RegionAffiliation.h, строка 62 · function

```
float gs4::RegionAffiliation::totalWeightAcrossRegions(ConstArrayView<float> weightsPerRegion) const
```

AST · строки 62–79

```
63 Объявляет — float weight = 0;
64 Ветка препроцессора — #ifdef _MSC_VER
65   Операция — #pragma warning(push)
66   Операция — #pragma warning(disable : 28020)
68 Цикл — for (std::size_t i = 0u; i < firstNSize(); i++)
69   Обновляет weight операцией += с firstN[i].value * weightsPerRegion[firstN[i].index]
71 Ветка препроцессора — #ifdef _MSC_VER
72   Операция — #pragma warning(pop)
75 Цикл — for (std::size_t i = 0; i < rest.size(); i++)
76   Обновляет weight операцией += с rest[i].value * weightsPerRegion[rest[i].index]
78 Возвращает weight
```

<a id="sym-65981"></a>

## gs4::__anoncf5eca2c0111::getStringView

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.cpp, строка 30 · function

```
StringView gs4::__anoncf5eca2c0111::getStringView(const char * array)
```

AST · строки 30–36

```
31 Объявляет — auto end_array = array;
32 Цикл с условием — while (*end_array != '\0')
33   Операция — end_array++
35 Возвращает StringView{array, static_cast<std::size_t>(end_array - array)}
```

<a id="sym-65982"></a>

## gs4::SpliceData::~SpliceData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.cpp, строка 40 · prototype

```
gs4::SpliceData::~SpliceData()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-65983"></a>

## gs4::SpliceData::SpliceData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.cpp, строка 42 · prototype

```
gs4::SpliceData::SpliceData(SpliceData && rhs)
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-65984"></a>

## gs4::SpliceData::operator =

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.cpp, строка 43 · prototype

```
SpliceData & gs4::SpliceData::operator =(SpliceData && rhs)
```

Явное объявление · строки 43–43

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-65985"></a>

## gs4::SpliceData::SpliceData

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.cpp, строка 45 · function

```
gs4::SpliceData::SpliceData(MemoryResource * memRes)
```

AST · строки 45–47

```
45 Инициализирует — : pImpl{makePImpl<Impl>(memRes)}
46 Пустое тело функции.
```

<a id="sym-65986"></a>

## gs4::SpliceData::registerGenePool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.cpp, строка 49 · function

```
void gs4::SpliceData::registerGenePool(const char * name,const RegionAffiliationReader * reader,const GenePool * genePool)
```

AST · строки 49–51

```
50 Вызывает pImpl->registerGenePool(getStringView(name), reader, genePool)
```

<a id="sym-65987"></a>

## gs4::SpliceData::unregisterGenePool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.cpp, строка 53 · function

```
void gs4::SpliceData::unregisterGenePool(const char * name)
```

AST · строки 53–55

```
54 Вызывает pImpl->unregisterGenePool(getStringView(name))
```

<a id="sym-65988"></a>

## gs4::SpliceData::getPoolParams

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.cpp, строка 57 · function

```
PoolSpliceParams * gs4::SpliceData::getPoolParams(const char * name)
```

AST · строки 57–59

```
58 Возвращает pImpl->getPoolParams(getStringView(name))
```

<a id="sym-65989"></a>

## gs4::SpliceData::setBaseArchetype

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.cpp, строка 61 · function

```
void gs4::SpliceData::setBaseArchetype(const dna::Reader * baseArchetype)
```

Передаёт управление pImpl->setBaseArchetype с аргументами baseArchetype. Сам вызов записан как отдельная инструкция.

AST · строки 61–63

```
62 Вызывает pImpl->setBaseArchetype(baseArchetype)
```

<a id="sym-65990"></a>

## gs4::SpliceData::Impl::create

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.cpp, строка 67 · function

```
SpliceData::Impl * gs4::SpliceData::Impl::create(MemoryResource * memRes)
```

Границы Ctags · строки 67–70

```
68 Объявляет — PolyAllocator<Impl> alloc{memRes};
69 Возвращает alloc.newObject(memRes)
```

<a id="sym-65991"></a>

## gs4::SpliceData::Impl::destroy

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.cpp, строка 72 · function

```
void gs4::SpliceData::Impl::destroy(SpliceData::Impl * instance)
```

Границы Ctags · строки 72–75

```
73 Объявляет — PolyAllocator<Impl> alloc{instance->memRes};
74 Вызывает alloc.deleteObject(instance)
```

<a id="sym-65992"></a>

## gs4::SpliceData::Impl::Impl

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.cpp, строка 77 · function

```
gs4::SpliceData::Impl::Impl(MemoryResource * memRes_)
```

Границы Ctags · строки 77–81

```
80 Пустое тело функции.
```

<a id="sym-65993"></a>

## gs4::SpliceData::Impl::registerGenePool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.cpp, строка 83 · function

```
void gs4::SpliceData::Impl::registerGenePool(StringView nameView,const RegionAffiliationReader * reader,const GenePool * genePool)
```

Границы Ctags · строки 83–90

```
84 Объявляет — auto poolSpliceParams = makeScoped<PoolSpliceParamsImpl>(reader, genePool, memRes);
85 Если (poolSpliceParams)
86   Объявляет — std::string poolName{nameView.c_str()};
87   Записывает в pools[poolName] значение std::move(poolSpliceParams)
88   Вызывает accustimizePoolsAndBaseArch()
```

<a id="sym-65994"></a>

## gs4::SpliceData::Impl::unregisterGenePool

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.cpp, строка 92 · function

```
void gs4::SpliceData::Impl::unregisterGenePool(StringView nameView)
```

Границы Ctags · строки 92–98

```
93 Объявляет — std::string poolName{nameView.c_str()};
94 Объявляет — auto it = pools.find(poolName);
95 Если (it != pools.end())
96   Вызывает pools.erase(it)
```

<a id="sym-65995"></a>

## gs4::SpliceData::Impl::getPoolParams

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.cpp, строка 100 · function

```
PoolSpliceParams * gs4::SpliceData::Impl::getPoolParams(StringView nameView)
```

Границы Ctags · строки 100–107

```
101 Объявляет — std::string poolName{nameView.c_str()};
102 Объявляет — auto it = pools.find(poolName);
103 Если (it != pools.end())
104   Возвращает it->second.get()
106 Возвращает nullptr
```

<a id="sym-65996"></a>

## gs4::SpliceData::Impl::setBaseArchetype

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.cpp, строка 109 · function

```
void gs4::SpliceData::Impl::setBaseArchetype(const dna::Reader * baseArchetypeReader)
```

Границы Ctags · строки 109–112

```
110 Вызывает baseArchetype.set(baseArchetypeReader)
111 Вызывает accustimizePoolsAndBaseArch()
```

<a id="sym-65997"></a>

## gs4::SpliceData::Impl::accustimizePoolsAndBaseArch

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.cpp, строка 114 · function

```
void gs4::SpliceData::Impl::accustimizePoolsAndBaseArch()
```

Границы Ctags · строки 114–121

```
115 Перебор — for (const auto& it : pools)
116   Вызывает baseArchetype.accustomize(it.second->getGenePool())
118 Перебор — for (const auto& it : pools)
119   Вызывает it.second->generateJointBehaviorOutputIndexTargetOffsets(baseArchetype)
```

<a id="sym-65998"></a>

## gs4::SpliceData::Impl::getAllPoolParams

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.cpp, строка 123 · function

```
Vector<const PoolSpliceParamsImpl * > gs4::SpliceData::Impl::getAllPoolParams() const
```

Границы Ctags · строки 123–131

```
124 Объявляет — Vector<const PoolSpliceParamsImpl*> poolParams{memRes};
125 Вызывает poolParams.reserve(pools.size())
126 Перебор — for (const auto& it : pools)
127   Вызывает poolParams.push_back(it.second.get())
129 Вызывает poolParams.shrink_to_fit()
130 Возвращает poolParams
```

<a id="sym-65999"></a>

## gs4::SpliceData::Impl::getBaseArchetype

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.cpp, строка 133 · function

```
const RawGenes & gs4::SpliceData::Impl::getBaseArchetype() const
```

Границы Ctags · строки 133–135

```
134 Возвращает baseArchetype
```

<a id="sym-66000"></a>

## gs4::SpliceData::Impl::cacheAll

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/Private/genesplicer/splicedata/SpliceDataImpl.cpp, строка 137 · function

```
void gs4::SpliceData::Impl::cacheAll()
```

Границы Ctags · строки 137–141

```
138 Перебор — for (auto& it : pools)
139   Вызывает it.second->cacheAll()
```

