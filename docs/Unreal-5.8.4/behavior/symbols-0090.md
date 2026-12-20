# Записи 89001–90000

[По модулям](README.md) · [Предыдущий том](symbols-0089.md) · [Следующий том](symbols-0091.md)

<a id="sym-89001"></a>

## dna::ReaderImpl::getTwistCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1462 · function

```
std::uint16_t dna::ReaderImpl::getTwistCount() const
```

AST · строки 1462–1464

```
1463 Возвращает static_cast<std::uint16_t>(dna.twistSwingBehavior.twists.size())
```

<a id="sym-89002"></a>

## dna::ReaderImpl::getTwistSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1467 · function

```
TwistAxis dna::ReaderImpl::getTwistSetupTwistAxis(std::uint16_t twistIndex) const
```

AST · строки 1467–1472

```
1468 Если (dna.twistSwingBehavior.twists.size() > twistIndex)
1469   Возвращает static_cast<TwistAxis>(dna.twistSwingBehavior.twists[twistIndex].twistAxis)
1471 Возвращает {}
```

<a id="sym-89003"></a>

## dna::ReaderImpl::getTwistInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1475 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getTwistInputControlIndices(std::uint16_t twistIndex) const
```

AST · строки 1475–1480

```
1476 Если (dna.twistSwingBehavior.twists.size() > twistIndex)
1477   Возвращает dna.twistSwingBehavior.twists[twistIndex].twistInputControlIndices
1479 Возвращает {}
```

<a id="sym-89004"></a>

## dna::ReaderImpl::getTwistOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1483 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getTwistOutputJointIndices(std::uint16_t twistIndex) const
```

AST · строки 1483–1488

```
1484 Если (dna.twistSwingBehavior.twists.size() > twistIndex)
1485   Возвращает dna.twistSwingBehavior.twists[twistIndex].twistOutputJointIndices
1487 Возвращает {}
```

<a id="sym-89005"></a>

## dna::ReaderImpl::getTwistBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1491 · function

```
ConstArrayView<float> dna::ReaderImpl::getTwistBlendWeights(std::uint16_t twistIndex) const
```

AST · строки 1491–1496

```
1492 Если (dna.twistSwingBehavior.twists.size() > twistIndex)
1493   Возвращает dna.twistSwingBehavior.twists[twistIndex].twistBlendWeights
1495 Возвращает {}
```

<a id="sym-89006"></a>

## dna::ReaderImpl::getSwingCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1499 · function

```
std::uint16_t dna::ReaderImpl::getSwingCount() const
```

AST · строки 1499–1501

```
1500 Возвращает static_cast<std::uint16_t>(dna.twistSwingBehavior.swings.size())
```

<a id="sym-89007"></a>

## dna::ReaderImpl::getSwingSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1504 · function

```
TwistAxis dna::ReaderImpl::getSwingSetupTwistAxis(std::uint16_t swingIndex) const
```

AST · строки 1504–1509

```
1505 Если (dna.twistSwingBehavior.swings.size() > swingIndex)
1506   Возвращает static_cast<TwistAxis>(dna.twistSwingBehavior.swings[swingIndex].twistAxis)
1508 Возвращает {}
```

<a id="sym-89008"></a>

## dna::ReaderImpl::getSwingInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1512 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getSwingInputControlIndices(std::uint16_t swingIndex) const
```

AST · строки 1512–1517

```
1513 Если (dna.twistSwingBehavior.swings.size() > swingIndex)
1514   Возвращает dna.twistSwingBehavior.swings[swingIndex].swingInputControlIndices
1516 Возвращает {}
```

<a id="sym-89009"></a>

## dna::ReaderImpl::getSwingOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1520 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getSwingOutputJointIndices(std::uint16_t swingIndex) const
```

AST · строки 1520–1525

```
1521 Если (dna.twistSwingBehavior.swings.size() > swingIndex)
1522   Возвращает dna.twistSwingBehavior.swings[swingIndex].swingOutputJointIndices
1524 Возвращает {}
```

<a id="sym-89010"></a>

## dna::ReaderImpl::getSwingBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1528 · function

```
ConstArrayView<float> dna::ReaderImpl::getSwingBlendWeights(std::uint16_t swingIndex) const
```

AST · строки 1528–1533

```
1529 Если (dna.twistSwingBehavior.swings.size() > swingIndex)
1530   Возвращает dna.twistSwingBehavior.swings[swingIndex].swingBlendWeights
1532 Возвращает {}
```

<a id="sym-89011"></a>

## dna::ReaderImpl::isMLExtLoaded

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1536 · function

```
bool dna::ReaderImpl::isMLExtLoaded() const
```

AST · строки 1536–1538

```
1537 Возвращает !dna.machineLearnedBehaviorExt.mlbTypeData.empty()
```

<a id="sym-89012"></a>

## dna::ReaderImpl::getMLTypeCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1541 · function

```
std::uint16_t dna::ReaderImpl::getMLTypeCount() const
```

AST · строки 1541–1546

```
1542 Если (!isMLExtLoaded())
1543   Возвращает dna.machineLearnedBehavior.neuralNetworks.empty() ? 0u : 1u
1545 Возвращает static_cast<std::uint16_t>(dna.machineLearnedBehaviorExt.mlbTypeData.size())
```

<a id="sym-89013"></a>

## dna::ReaderImpl::getMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1549 · function

```
std::uint16_t dna::ReaderImpl::getMLOperationSetCount(std::uint16_t mlTypeIndex) const
```

AST · строки 1549–1557

```
1550 Если (!isMLExtLoaded())
1551   Возвращает dna.machineLearnedBehavior.neuralNetworks.empty() ? 0u : 3u
1553 Если (dna.machineLearnedBehaviorExt.mlbTypeData.size() > mlTypeIndex)
1554   Возвращает static_cast<std::uint16_t>(dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex].operations.size())
1556 Возвращает {}
```

<a id="sym-89014"></a>

## dna::ReaderImpl::getMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1560 · function

```
std::uint16_t dna::ReaderImpl::getMLOperationCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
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

<a id="sym-89015"></a>

## dna::ReaderImpl::getMLOperationType

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1575 · function

```
MachineLearnedBehaviorOperationType dna::ReaderImpl::getMLOperationType(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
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

<a id="sym-89016"></a>

## dna::ReaderImpl::getMLOperationParameters

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1600 · function

```
ConstArrayView<std::uint32_t> dna::ReaderImpl::getMLOperationParameters(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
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

<a id="sym-89017"></a>

## dna::ReaderImpl::getMLOperationDependencyOperationSetIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1628 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getMLOperationDependencyOperationSetIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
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

<a id="sym-89018"></a>

## dna::ReaderImpl::getMLOperationDependencyOperationIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1656 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getMLOperationDependencyOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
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

<a id="sym-89019"></a>

## dna::ReaderImpl::getMLOperationIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1683 · function

```
std::uint16_t dna::ReaderImpl::getMLOperationIndexListCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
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

<a id="sym-89020"></a>

## dna::ReaderImpl::getMLOperationIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1700 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getMLOperationIndicesForLOD(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t lod) const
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

<a id="sym-89021"></a>

## dna::ReaderImpl::getMLJointsInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1718 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getMLJointsInputIndices() const
```

AST · строки 1718–1723

```
1719 Если (!isMLExtLoaded())
1720   Возвращает {}
1722 Возвращает dna.machineLearnedBehaviorExt.mlbJoints.inputIndices
```

<a id="sym-89022"></a>

## dna::ReaderImpl::getMLJointsOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1726 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getMLJointsOutputIndices() const
```

AST · строки 1726–1731

```
1727 Если (!isMLExtLoaded())
1728   Возвращает {}
1730 Возвращает dna.machineLearnedBehaviorExt.mlbJoints.outputIndices
```

<a id="sym-89023"></a>

## dna::ReaderImpl::getMLJointsParameterKeys

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1734 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getMLJointsParameterKeys() const
```

AST · строки 1734–1739

```
1735 Если (!isMLExtLoaded())
1736   Возвращает {}
1738 Возвращает dna.machineLearnedBehaviorExt.mlbJoints.parameterKeys
```

<a id="sym-89024"></a>

## dna::ReaderImpl::getMLJointsParameterValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1742 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getMLJointsParameterValues() const
```

AST · строки 1742–1747

```
1743 Если (!isMLExtLoaded())
1744   Возвращает {}
1746 Возвращает dna.machineLearnedBehaviorExt.mlbJoints.parameterValues
```

<a id="sym-89025"></a>

## dna::SurjectiveMapping::SurjectiveMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/SurjectiveMapping.h, строка 28 · function

```
dna::SurjectiveMapping::SurjectiveMapping(MemoryResource * memRes)
```

AST · строки 28–31

```
28 Инициализирует — : from{memRes}, to{memRes}
30 Пустое тело функции.
```

<a id="sym-89026"></a>

## dna::SurjectiveMapping::get

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/SurjectiveMapping.h, строка 33 · function

```
Pair dna::SurjectiveMapping::get(std::size_t index) const
```

AST · строки 33–36

```
34 Вызывает assert(index < size())
35 Возвращает {from[index], to[index]}
```

<a id="sym-89027"></a>

## dna::SurjectiveMapping::add

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/SurjectiveMapping.h, строка 38 · function

```
void dna::SurjectiveMapping::add(TFrom from_,TTo to_)
```

AST · строки 38–41

```
39 Вызывает from.push_back(from_)
40 Вызывает to.push_back(to_)
```

<a id="sym-89028"></a>

## dna::SurjectiveMapping::set

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/SurjectiveMapping.h, строка 43 · function

```
void dna::SurjectiveMapping::set(std::size_t index,TFrom from_,TTo to_)
```

AST · строки 43–50

```
44 Если (index >= size())
45   Вызывает from.resize(index + 1ul)
46   Вызывает to.resize(index + 1ul)
48 Записывает в from[index] значение from_
49 Записывает в to[index] значение to_
```

<a id="sym-89029"></a>

## dna::SurjectiveMapping::removeIf

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/SurjectiveMapping.h, строка 52 · function

```
void dna::SurjectiveMapping::removeIf(std::function<bool (const TFrom &,const TTo &)> predicate)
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

<a id="sym-89030"></a>

## dna::SurjectiveMapping::updateFrom

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/SurjectiveMapping.h, строка 69 · function

```
void dna::SurjectiveMapping::updateFrom(const UnorderedMap<TFrom,TFrom> & mapping)
```

Передаёт управление update с аргументами from, mapping. Сам вызов записан как отдельная инструкция.

AST · строки 69–71

```
70 Вызывает update(from, mapping)
```

<a id="sym-89031"></a>

## dna::SurjectiveMapping::updateTo

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/SurjectiveMapping.h, строка 73 · function

```
void dna::SurjectiveMapping::updateTo(const UnorderedMap<TTo,TTo> & mapping)
```

Передаёт управление update с аргументами to, mapping. Сам вызов записан как отдельная инструкция.

AST · строки 73–75

```
74 Вызывает update(to, mapping)
```

<a id="sym-89032"></a>

## dna::SurjectiveMapping::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/SurjectiveMapping.h, строка 77 · function

```
std::size_t dna::SurjectiveMapping::size() const
```

AST · строки 77–80

```
78 Вызывает assert(from.size() == to.size())
79 Возвращает from.size()
```

<a id="sym-89033"></a>

## dna::SurjectiveMapping::clear

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/SurjectiveMapping.h, строка 82 · function

```
void dna::SurjectiveMapping::clear()
```

AST · строки 82–85

```
83 Вызывает from.clear()
84 Вызывает to.clear()
```

<a id="sym-89034"></a>

## dna::SurjectiveMapping::update

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/SurjectiveMapping.h, строка 89 · function

```
void dna::SurjectiveMapping::update(Vector<U> & target,const UnorderedMap<U,U> & mapping)
```

AST · строки 89–91

```
90 Вызывает std::transform(target.begin(), target.end(), target.begin(), [&mapping](U oldValue) { return mapping.at(oldValue); })
```

<a id="sym-89035"></a>

## dna::SurjectiveMapping::update::__anon9cc9b6ac0102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/SurjectiveMapping.h, строка 90 · function

```
dna::SurjectiveMapping::update::__anon9cc9b6ac0102(U oldValue)
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — [&mapping]
90 Возвращает mapping.at(oldValue)
```

<a id="sym-89036"></a>

## dna::HeaderWriter::~HeaderWriter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 29 · prototype

```
dna::HeaderWriter::~HeaderWriter()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-89037"></a>

## dna::DescriptorWriter::~DescriptorWriter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 30 · prototype

```
dna::DescriptorWriter::~DescriptorWriter()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-89038"></a>

## dna::DefinitionWriter::~DefinitionWriter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 31 · prototype

```
dna::DefinitionWriter::~DefinitionWriter()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-89039"></a>

## dna::BehaviorWriter::~BehaviorWriter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 32 · prototype

```
dna::BehaviorWriter::~BehaviorWriter()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-89040"></a>

## dna::GeometryWriter::~GeometryWriter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 33 · prototype

```
dna::GeometryWriter::~GeometryWriter()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-89041"></a>

## dna::MachineLearnedBehaviorWriter::~MachineLearnedBehaviorWriter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 34 · prototype

```
dna::MachineLearnedBehaviorWriter::~MachineLearnedBehaviorWriter()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-89042"></a>

## dna::RBFBehaviorWriter::~RBFBehaviorWriter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 35 · prototype

```
dna::RBFBehaviorWriter::~RBFBehaviorWriter()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-89043"></a>

## dna::TwistSwingBehaviorWriter::~TwistSwingBehaviorWriter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 36 · prototype

```
dna::TwistSwingBehaviorWriter::~TwistSwingBehaviorWriter()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-89044"></a>

## dna::JointBehaviorMetadataWriter::~JointBehaviorMetadataWriter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 37 · prototype

```
dna::JointBehaviorMetadataWriter::~JointBehaviorMetadataWriter()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-89045"></a>

## dna::MachineLearnedBehaviorExtWriter::~MachineLearnedBehaviorExtWriter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 38 · prototype

```
dna::MachineLearnedBehaviorExtWriter::~MachineLearnedBehaviorExtWriter()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-89046"></a>

## dna::Writer::~Writer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 39 · prototype

```
dna::Writer::~Writer()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-89047"></a>

## dna::collect_n

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 42 · function

```
TVector dna::collect_n(std::size_t count,TGetter getter,MemoryResource * memRes)
```

AST · строки 42–49

```
43 Объявляет — TVector retval{memRes};
44 Вызывает retval.reserve(count)
45 Цикл — for (std::size_t i = 0ul; i < count; ++i)
46   Вызывает retval.push_back(getter(i))
48 Возвращает retval
```

<a id="sym-89048"></a>

## dna::copyHeader

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 51 · function

```
void dna::copyHeader(const HeaderReader * source,HeaderWriter * destination,MemoryResource *)
```

AST · строки 51–54

```
52 Вызывает destination->setFileFormatGeneration(source->getFileFormatGeneration())
53 Вызывает destination->setFileFormatVersion(source->getFileFormatVersion())
```

<a id="sym-89049"></a>

## dna::copyDescriptor

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 56 · function

```
void dna::copyDescriptor(const DescriptorReader * source,DescriptorWriter * destination,MemoryResource *)
```

AST · строки 56–77

```
57 Вызывает destination->setName(source->getName())
58 Вызывает destination->setArchetype(source->getArchetype())
59 Вызывает destination->setGender(source->getGender())
60 Вызывает destination->setAge(source->getAge())
61 Вызывает destination->clearMetaData()
62 Цикл — for (std::uint32_t i = {}; i < source->getMetaDataCount(); ++i)
63   Объявляет — const auto key = source->getMetaDataKey(i);
64   Объявляет — const auto value = source->getMetaDataValue(key);
65   Вызывает destination->setMetaData(key, value)
67 Вызывает destination->setTranslationUnit(source->getTranslationUnit())
68 Вызывает destination->setRotationUnit(source->getRotationUnit())
69 Вызывает destination->setCoordinateSystem(source->getCoordinateSystem())
70 Вызывает destination->setRotationSequence(source->getRotationSequence())
71 Вызывает destination->setRotationSign(source->getRotationSign())
72 Вызывает destination->setFaceWindingOrder(source->getFaceWindingOrder())
73 Вызывает destination->setLODCount(source->getLODCount())
74 Вызывает destination->setDBMaxLOD(source->getDBMaxLOD())
75 Вызывает destination->setDBComplexity(source->getDBComplexity())
76 Вызывает destination->setDBName(source->getDBName())
```

<a id="sym-89050"></a>

## dna::findIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 79 · function

```
std::pair<bool,std::uint16_t> dna::findIndices(const Matrix<std::uint16_t> & source,ConstArrayView<std::uint16_t> indices)
```

AST · строки 79–90

```
81 Цикл — for (std::size_t i = 0ul; i < source.size(); ++i)
82   Объявляет — ConstArrayView<std::uint16_t> candidate{source[i].data(), source[i].size()};
83   Если (indices == candidate)
86     Возвращает {true, static_cast<std::uint16_t>(i)}
89 Возвращает {false, static_cast<std::uint16_t>(0)}
```

<a id="sym-89051"></a>

## dna::copyLODIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 96 · function

```
void dna::copyLODIndices(IndicesGetter getIndices,IndicesSetter setIndices,LODMappingSetter setLODMapping,std::uint16_t lodCount,MemoryResource * memRes)
```

AST · строки 96–117

```
101 Объявляет — Matrix<std::uint16_t> allIndices{memRes};
102 Объявляет — std::uint16_t index = {};
103 Цикл — for (std::uint16_t lod = {}; lod < lodCount; ++lod)
104   Объявляет — auto indices = getIndices(lod);
106   Объявляет — auto found = findIndices(allIndices, indices);
107   Если (!found.first)
108     Вызывает setIndices(index, indices.data(), static_cast<std::uint16_t>(indices.size()))
109     Вызывает setLODMapping(lod, index)
110     Вызывает allIndices.emplace_back(indices.begin(), indices.end())
111     Операция — ++index
112   Иначе
114     Вызывает setLODMapping(lod, found.second)
```

<a id="sym-89052"></a>

## dna::copyDefinition

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 119 · function

```
void dna::copyDefinition(const DefinitionReader * source,DefinitionWriter * destination,MemoryResource * memRes)
```

AST · строки 119–210

```
120 Вызывает destination->clearGUIControlNames()
121 Вызывает destination->clearRawControlNames()
122 Вызывает destination->clearJointNames()
123 Вызывает destination->clearBlendShapeChannelNames()
124 Вызывает destination->clearAnimatedMapNames()
125 Вызывает destination->clearMeshNames()
126 Вызывает destination->clearJointIndices()
127 Вызывает destination->clearLODJointMappings()
128 Вызывает destination->clearBlendShapeChannelIndices()
129 Вызывает destination->clearLODBlendShapeChannelMappings()
130 Вызывает destination->clearAnimatedMapIndices()
131 Вызывает destination->clearLODAnimatedMapMappings()
132 Вызывает destination->clearMeshIndices()
133 Вызывает destination->clearLODMeshMappings()
134 Вызывает destination->clearMeshBlendShapeChannelMappings()
136 Объявляет — const auto lodCount = source->getLODCount();
138 Цикл — for (std::uint16_t i = source->getGUIControlCount(); i > 0u; --i)
139   Объявляет — const auto idx = static_cast<std::uint16_t>(i - 1u);
140   Вызывает destination->setGUIControlName(idx, source->getGUIControlName(idx).data())
142 Цикл — for (std::uint16_t i = source->getRawControlCount(); i > 0u; --i)
143   Объявляет — const auto idx = static_cast<std::uint16_t>(i - 1u);
144   Вызывает destination->setRawControlName(idx, source->getRawControlName(idx).data())
146 Цикл — for (std::uint16_t i = source->getJointCount(); i > 0u; --i)
147   Объявляет — const auto idx = static_cast<std::uint16_t>(i - 1u);
148   Вызывает destination->setJointName(idx, source->getJointName(idx).data())
150 Цикл — for (std::uint16_t i = source->getBlendShapeChannelCount(); i > 0u; --i)
151   Объявляет — const auto idx = static_cast<std::uint16_t>(i - 1u);
152   Вызывает destination->setBlendShapeChannelName(idx, source->getBlendShapeChannelName(idx).data())
154 Цикл — for (std::uint16_t i = source->getAnimatedMapCount(); i > 0u; --i)
155   Объявляет — const auto idx = static_cast<std::uint16_t>(i - 1u);
156   Вызывает destination->setAnimatedMapName(idx, source->getAnimatedMapName(idx))
158 Цикл — for (std::uint16_t i = source->getMeshCount(); i > 0u; --i)
159   Объявляет — const auto idx = static_cast<std::uint16_t>(i - 1u);
160   Вызывает destination->setMeshName(idx, source->getMeshName(idx).data())
163 Объявляет — using namespace std::placeholders;
164 Вызывает copyLODIndices(std::bind(&DefinitionReader::getJointIndicesForLOD, source, _1), std::bind(&DefinitionWriter::setJointIndices, destination, _1, _2, _3), std::bind(&DefinitionWriter::setLODJointMapping, destination, _1, _2), lodCount, memRes)
169 Вызывает copyLODIndices(std::bind(&DefinitionReader::getBlendShapeChannelIndicesForLOD, source, _1), std::bind(&DefinitionWriter::setBlendShapeChannelIndices, destination, _1, _2, _3), std::bind(&DefinitionWriter::setLODBlendShapeChannelMapping, destination, _1, _2), lodCount, memRes)
174 Вызывает copyLODIndices(std::bind(&DefinitionReader::getAnimatedMapIndicesForLOD, source, _1), std::bind(&DefinitionWriter::setAnimatedMapIndices, destination, _1, _2, _3), std::bind(&DefinitionWriter::setLODAnimatedMapMapping, destination, _1, _2), lodCount, memRes)
179 Вызывает copyLODIndices(std::bind(&DefinitionReader::getMeshIndicesForLOD, source, _1), std::bind(&DefinitionWriter::setMeshIndices, destination, _1, _2, _3), std::bind(&DefinitionWriter::setLODMeshMapping, destination, _1, _2), lodCount, memRes)
185 Объявляет — Vector<std::uint16_t> jointHierarchy{memRes};
186 Вызывает jointHierarchy.reserve(source->getJointCount())
187 Цикл — for (std::uint16_t i = {}; i < source->getJointCount(); ++i)
188   Вызывает jointHierarchy.push_back(source->getJointParentIndex(i))
190 Вызывает destination->setJointHierarchy(jointHierarchy.data(), static_cast<std::uint16_t>(jointHierarchy.size()))
192 Цикл — for (std::uint16_t i = {}; i < source->getMeshBlendShapeChannelMappingCount(); ++i)
193   Объявляет — auto mapping = source->getMeshBlendShapeChannelMapping(i);
194   Вызывает destination->setMeshBlendShapeChannelMapping(i, mapping.meshIndex, mapping.blendShapeChannelIndex)
197 Объявляет — auto jointCount = source->getJointCount();
199 Объявляет — auto translations = collect_n<Vector3Vector>( jointCount, [source](std::size_t index) { return source->getNeutralJointTranslation(static_cast<std::uint16_t>(index)); }, memRes);
203 Вызывает destination->setNeutralJointTranslations(translations.data(), static_cast<std::uint16_t>(translations.size()))
205 Объявляет — auto rotations = collect_n<Vector3Vector>( jointCount, [source](std::size_t index) { return source->getNeutralJointRotation(static_cast<std::uint16_t>(index)); }, memRes);
209 Вызывает destination->setNeutralJointRotations(rotations.data(), static_cast<std::uint16_t>(rotations.size()))
```

<a id="sym-89053"></a>

## dna::copyDefinition::__anon38467ad40202

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 201 · function

```
dna::copyDefinition::__anon38467ad40202(std::size_t index)
```

Лямбда AST · строки 201–201

```
201 Захват лямбды — [source]
201 Возвращает source->getNeutralJointTranslation(static_cast<std::uint16_t>(index))
```

<a id="sym-89054"></a>

## dna::copyDefinition::__anon38467ad40302

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 207 · function

```
dna::copyDefinition::__anon38467ad40302(std::size_t index)
```

Лямбда AST · строки 207–207

```
207 Захват лямбды — [source]
207 Возвращает source->getNeutralJointRotation(static_cast<std::uint16_t>(index))
```

<a id="sym-89055"></a>

## dna::copyBehavior

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 212 · function

```
void dna::copyBehavior(const BehaviorReader * source,BehaviorWriter * destination,MemoryResource *)
```

AST · строки 212–309

```
213 Вызывает destination->clearJointGroups()
215 Объявляет — auto guiToRawInputIndices = source->getGUIToRawInputIndices();
216 Вызывает destination->setGUIToRawInputIndices(guiToRawInputIndices.data(), static_cast<std::uint16_t>(guiToRawInputIndices.size()))
218 Объявляет — auto guiToRawOutputIndices = source->getGUIToRawOutputIndices();
219 Вызывает destination->setGUIToRawOutputIndices(guiToRawOutputIndices.data(), static_cast<std::uint16_t>(guiToRawOutputIndices.size()))
221 Объявляет — auto guiToRawFromValues = source->getGUIToRawFromValues();
222 Вызывает destination->setGUIToRawFromValues(guiToRawFromValues.data(), static_cast<std::uint16_t>(guiToRawFromValues.size()))
224 Объявляет — auto guiToRawToValues = source->getGUIToRawToValues();
225 Вызывает destination->setGUIToRawToValues(guiToRawToValues.data(), static_cast<std::uint16_t>(guiToRawToValues.size()))
227 Объявляет — auto guiToRawSlopeValues = source->getGUIToRawSlopeValues();
228 Вызывает destination->setGUIToRawSlopeValues(guiToRawSlopeValues.data(), static_cast<std::uint16_t>(guiToRawSlopeValues.size()))
230 Объявляет — auto guiToRawCutValues = source->getGUIToRawCutValues();
231 Вызывает destination->setGUIToRawCutValues(guiToRawCutValues.data(), static_cast<std::uint16_t>(guiToRawCutValues.size()))
233 Вызывает destination->setPSDCount(source->getPSDCount())
235 Объявляет — auto psdRowIndices = source->getPSDRowIndices();
236 Вызывает destination->setPSDRowIndices(psdRowIndices.data(), static_cast<std::uint16_t>(psdRowIndices.size()))
238 Объявляет — auto psdColumnIndices = source->getPSDColumnIndices();
239 Вызывает destination->setPSDColumnIndices(psdColumnIndices.data(), static_cast<std::uint16_t>(psdColumnIndices.size()))
241 Объявляет — auto psdValues = source->getPSDValues();
242 Вызывает destination->setPSDValues(psdValues.data(), static_cast<std::uint16_t>(psdValues.size()))
244 Вызывает destination->setJointRowCount(source->getJointRowCount())
245 Вызывает destination->setJointColumnCount(source->getJointColumnCount())
247 Цикл — for (std::uint16_t jointGroupIndexPlusOne = source->getJointGroupCount(); jointGroupIndexPlusOne > 0u; --jointGroupIndexPlusOne)
249   Объявляет — const auto jointGroupIndex = static_cast<std::uint16_t>(jointGroupIndexPlusOne - 1u);
251   Объявляет — auto jointGroupLODs = source->getJointGroupLODs(jointGroupIndex);
252   Вызывает destination->setJointGroupLODs(jointGroupIndex, jointGroupLODs.data(), static_cast<std::uint16_t>(jointGroupLODs.size()))
254   Объявляет — auto jointGroupInputIndices = source->getJointGroupInputIndices(jointGroupIndex);
255   Вызывает destination->setJointGroupInputIndices(jointGroupIndex, jointGroupInputIndices.data(), static_cast<std::uint16_t>(jointGroupInputIndices.size()))
259   Объявляет — auto jointGroupOutputIndices = source->getJointGroupOutputIndices(jointGroupIndex);
260   Вызывает destination->setJointGroupOutputIndices(jointGroupIndex, jointGroupOutputIndices.data(), static_cast<std::uint16_t>(jointGroupOutputIndices.size()))
264   Объявляет — auto jointGroupValues = source->getJointGroupValues(jointGroupIndex);
265   Вызывает destination->setJointGroupValues(jointGroupIndex, jointGroupValues.data(), static_cast<std::uint32_t>(jointGroupValues.size()))
269   Объявляет — auto jointGroupJointIndices = source->getJointGroupJointIndices(jointGroupIndex);
270   Вызывает destination->setJointGroupJointIndices(jointGroupIndex, jointGroupJointIndices.data(), static_cast<std::uint16_t>(jointGroupJointIndices.size()))
275 Объявляет — auto blendShapeLODs = source->getBlendShapeChannelLODs();
276 Вызывает destination->setBlendShapeChannelLODs(blendShapeLODs.data(), static_cast<std::uint16_t>(blendShapeLODs.size()))
278 Объявляет — auto blendShapeInputIndices = source->getBlendShapeChannelInputIndices();
279 Вызывает destination->setBlendShapeChannelInputIndices(blendShapeInputIndices.data(), static_cast<std::uint16_t>(blendShapeInputIndices.size()))
282 Объявляет — auto blendShapeOutputIndices = source->getBlendShapeChannelOutputIndices();
283 Вызывает destination->setBlendShapeChannelOutputIndices(blendShapeOutputIndices.data(), static_cast<std::uint16_t>(blendShapeOutputIndices.size()))
286 Объявляет — auto animatedMapLODs = source->getAnimatedMapLODs();
287 Вызывает destination->setAnimatedMapLODs(animatedMapLODs.data(), static_cast<std::uint16_t>(animatedMapLODs.size()))
289 Объявляет — auto animatedMapInputIndices = source->getAnimatedMapInputIndices();
290 Вызывает destination->setAnimatedMapInputIndices(animatedMapInputIndices.data(), static_cast<std::uint16_t>(animatedMapInputIndices.size()))
293 Объявляет — auto animatedMapOutputIndices = source->getAnimatedMapOutputIndices();
294 Вызывает destination->setAnimatedMapOutputIndices(animatedMapOutputIndices.data(), static_cast<std::uint16_t>(animatedMapOutputIndices.size()))
297 Объявляет — auto animatedMapFromValues = source->getAnimatedMapFromValues();
298 Вызывает destination->setAnimatedMapFromValues(animatedMapFromValues.data(), static_cast<std::uint16_t>(animatedMapFromValues.size()))
300 Объявляет — auto animatedMapToValues = source->getAnimatedMapToValues();
301 Вызывает destination->setAnimatedMapToValues(animatedMapToValues.data(), static_cast<std::uint16_t>(animatedMapToValues.size()))
303 Объявляет — auto animatedMapSlopeValues = source->getAnimatedMapSlopeValues();
304 Вызывает destination->setAnimatedMapSlopeValues(animatedMapSlopeValues.data(), static_cast<std::uint16_t>(animatedMapSlopeValues.size()))
307 Объявляет — auto animatedMapCutValues = source->getAnimatedMapCutValues();
308 Вызывает destination->setAnimatedMapCutValues(animatedMapCutValues.data(), static_cast<std::uint16_t>(animatedMapCutValues.size()))
```

<a id="sym-89056"></a>

## dna::hasGeometry

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 311 · function

```
bool dna::hasGeometry(const GeometryReader * source)
```

AST · строки 311–328

```
314 Объявляет — std::uint32_t totalVertexCount = {};
315 Объявляет — std::uint32_t totalVertexNormalCount = {};
316 Объявляет — std::uint32_t totalTextureCoordCount = {};
317 Объявляет — std::uint32_t totalVertexLayoutCount = {};
318 Объявляет — std::uint32_t totalSkinWeightCount = {};
319 Цикл — for (std::uint16_t meshIndex = {}; meshIndex < source->getMeshCount(); ++meshIndex)
320   Обновляет totalVertexCount операцией += с source->getVertexPositionCount(meshIndex)
321   Обновляет totalVertexNormalCount операцией += с source->getVertexNormalCount(meshIndex)
322   Обновляет totalTextureCoordCount операцией += с source->getVertexTextureCoordinateCount(meshIndex)
323   Обновляет totalVertexLayoutCount операцией += с source->getVertexLayoutCount(meshIndex)
324   Обновляет totalSkinWeightCount операцией += с source->getSkinWeightsCount(meshIndex)
326 Возвращает ((totalVertexCount != 0u) || (totalVertexNormalCount != 0u) || (totalTextureCoordCount != 0u) || (totalVertexLayoutCount != 0u) || (totalSkinWeightCount != 0u))
```

<a id="sym-89057"></a>

## dna::copyGeometry

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 330 · function

```
void dna::copyGeometry(const GeometryReader * source,GeometryWriter * destination,MemoryResource * memRes)
```

AST · строки 330–405

```
331 Вызывает destination->clearMeshes()
333 Если (!hasGeometry(source))
335   Завершает вызов без значения
338 Цикл — for (std::uint16_t meshIndexPlusOne = source->getMeshCount(); meshIndexPlusOne > 0u; --meshIndexPlusOne)
339   Объявляет — const auto meshIndex = static_cast<std::uint16_t>(meshIndexPlusOne - 1u);
340   Объявляет — auto vertexCount = source->getVertexPositionCount(meshIndex);
341   Объявляет — auto positions = collect_n<Vector3Vector>( vertexCount, [source, meshIndex](std::size_t index) { return source->getVertexPosition(meshIndex, static_cast<std::uint32_t>(index)); }, memRes);
347   Вызывает destination->setVertexPositions(meshIndex, positions.data(), static_cast<std::uint32_t>(positions.size()))
349   Объявляет — auto textureCoordinateCount = source->getVertexTextureCoordinateCount(meshIndex);
350   Объявляет — auto textureCoordinates = collect_n<TextureCoordinateVector>( textureCoordinateCount, [source, meshIndex](std::size_t index) { return source->getVertexTextureCoordinate(meshIndex, static_cast<std::uint32_t>(index)); }, memRes);
356   Вызывает destination->setVertexTextureCoordinates(meshIndex, textureCoordinates.data(), static_cast<std::uint32_t>(textureCoordinates.size()))
360   Объявляет — auto normalCount = source->getVertexNormalCount(meshIndex);
361   Объявляет — auto normals = collect_n<Vector3Vector>( normalCount, [source, meshIndex](std::size_t index) { return source->getVertexNormal(meshIndex, static_cast<std::uint32_t>(index)); }, memRes);
367   Вызывает destination->setVertexNormals(meshIndex, normals.data(), static_cast<std::uint32_t>(normals.size()))
369   Объявляет — auto layoutCount = source->getVertexLayoutCount(meshIndex);
370   Объявляет — auto layouts = collect_n<VertexLayoutVector>( layoutCount, [source, meshIndex](std::size_t index) { return source->getVertexLayout(meshIndex, static_cast<std::uint32_t>(index)); }, memRes);
376   Вызывает destination->setVertexLayouts(meshIndex, layouts.data(), static_cast<std::uint32_t>(layouts.size()))
378   Цикл — for (std::uint32_t faceIndexPlusOne = source->getFaceCount(meshIndex); faceIndexPlusOne > 0u; --faceIndexPlusOne)
379     Объявляет — const auto faceIndex = faceIndexPlusOne - 1u;
380     Объявляет — auto faceVertices = source->getFaceVertexLayoutIndices(meshIndex, faceIndex);
381     Вызывает destination->setFaceVertexLayoutIndices(meshIndex, faceIndex, faceVertices.data(), static_cast<std::uint32_t>(faceVertices.size()))
387   Вызывает destination->setMaximumInfluencePerVertex(meshIndex, source->getMaximumInfluencePerVertex(meshIndex))
389   Объявляет — const auto skinWeightsCount = source->getSkinWeightsCount(meshIndex);
390   Цикл — for (std::uint32_t skinWeightsIndexPlusOne = skinWeightsCount; skinWeightsIndexPlusOne > 0u; --skinWeightsIndexPlusOne)
391     Объявляет — const auto skinWeightsIndex = skinWeightsIndexPlusOne - 1u;
392     Объявляет — auto skinWeights = source->getSkinWeightsValues(meshIndex, skinWeightsIndex);
393     Вызывает destination->setSkinWeightsValues(meshIndex, skinWeightsIndex, skinWeights.data(), static_cast<std::uint16_t>(skinWeights.size()))
398     Объявляет — auto skinWeightsJoints = source->getSkinWeightsJointIndices(meshIndex, skinWeightsIndex);
399     Вызывает destination->setSkinWeightsJointIndices(meshIndex, skinWeightsIndex, skinWeightsJoints.data(), static_cast<std::uint16_t>(skinWeightsJoints.size()))
```

<a id="sym-89058"></a>

## dna::copyGeometry::__anon38467ad40402

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 343 · function

```
dna::copyGeometry::__anon38467ad40402(std::size_t index)
```

Лямбда AST · строки 343–345

```
343 Захват лямбды — [source, meshIndex]
344 Возвращает source->getVertexPosition(meshIndex, static_cast<std::uint32_t>(index))
```

<a id="sym-89059"></a>

## dna::copyGeometry::__anon38467ad40502

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 352 · function

```
dna::copyGeometry::__anon38467ad40502(std::size_t index)
```

Лямбда AST · строки 352–354

```
352 Захват лямбды — [source, meshIndex]
353 Возвращает source->getVertexTextureCoordinate(meshIndex, static_cast<std::uint32_t>(index))
```

<a id="sym-89060"></a>

## dna::copyGeometry::__anon38467ad40602

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 363 · function

```
dna::copyGeometry::__anon38467ad40602(std::size_t index)
```

Лямбда AST · строки 363–365

```
363 Захват лямбды — [source, meshIndex]
364 Возвращает source->getVertexNormal(meshIndex, static_cast<std::uint32_t>(index))
```

<a id="sym-89061"></a>

## dna::copyGeometry::__anon38467ad40702

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 372 · function

```
dna::copyGeometry::__anon38467ad40702(std::size_t index)
```

Лямбда AST · строки 372–374

```
372 Захват лямбды — [source, meshIndex]
373 Возвращает source->getVertexLayout(meshIndex, static_cast<std::uint32_t>(index))
```

<a id="sym-89062"></a>

## dna::hasBlendShapeTargets

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 407 · function

```
bool dna::hasBlendShapeTargets(const GeometryReader * source)
```

AST · строки 407–415

```
410 Объявляет — std::uint32_t totalBlendShapeTargetCount = {};
411 Цикл — for (std::uint16_t meshIndex = {}; meshIndex < source->getMeshCount(); ++meshIndex)
412   Обновляет totalBlendShapeTargetCount операцией += с source->getBlendShapeTargetCount(meshIndex)
414 Возвращает (totalBlendShapeTargetCount != 0u)
```

<a id="sym-89063"></a>

## dna::copyBlendShapeTargets

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 417 · function

```
void dna::copyBlendShapeTargets(const GeometryReader * source,GeometryWriter * destination,MemoryResource * memRes)
```

AST · строки 417–450

```
418 Если (!hasBlendShapeTargets(source))
420   Завершает вызов без значения
423 Цикл — for (std::uint16_t meshIndexPlusOne = source->getMeshCount(); meshIndexPlusOne > 0u; --meshIndexPlusOne)
424   Объявляет — const auto meshIndex = static_cast<std::uint16_t>(meshIndexPlusOne - 1u);
425   Цикл — for (std::uint16_t blendShapeTargetIndexPlusOne = source->getBlendShapeTargetCount(meshIndex); blendShapeTargetIndexPlusOne > 0u; --blendShapeTargetIndexPlusOne)
428     Объявляет — const auto blendShapeTargetIndex = static_cast<std::uint16_t>(blendShapeTargetIndexPlusOne - 1u);
429     Объявляет — auto channelIndex = source->getBlendShapeChannelIndex(meshIndex, blendShapeTargetIndex);
430     Вызывает destination->setBlendShapeChannelIndex(meshIndex, blendShapeTargetIndex, channelIndex)
431     Объявляет — auto deltaCount = source->getBlendShapeTargetDeltaCount(meshIndex, blendShapeTargetIndex);
432     Объявляет — auto deltas = collect_n<Vector3Vector>( deltaCount, [source, meshIndex, blendShapeTargetIndex](std::size_t index) { return source->getBlendShapeTargetDelta(meshIndex, blendShapeTargetIndex, static_cast<std::uint32_t>(index)); }, memRes);
438     Вызывает destination->setBlendShapeTargetDeltas(meshIndex, blendShapeTargetIndex, deltas.data(), static_cast<std::uint32_t>(deltas.size()))
443     Объявляет — auto deltasVertices = source->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex);
444     Вызывает destination->setBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex, deltasVertices.data(), static_cast<std::uint32_t>(deltasVertices.size()))
```

<a id="sym-89064"></a>

## dna::copyBlendShapeTargets::__anon38467ad40802

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 434 · function

```
dna::copyBlendShapeTargets::__anon38467ad40802(std::size_t index)
```

Лямбда AST · строки 434–436

```
434 Захват лямбды — [source, meshIndex, blendShapeTargetIndex]
435 Возвращает source->getBlendShapeTargetDelta(meshIndex, blendShapeTargetIndex, static_cast<std::uint32_t>(index))
```

<a id="sym-89065"></a>

## dna::hasMachineLearnedBehavior

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 452 · function

```
bool dna::hasMachineLearnedBehavior(const MachineLearnedBehaviorReader * source)
```

AST · строки 452–455

```
454 Возвращает (source->getMLControlCount() != 0u) || (source->getNeuralNetworkCount() != 0u)
```

<a id="sym-89066"></a>

## dna::copyMachineLearnedBehavior

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 457 · function

```
void dna::copyMachineLearnedBehavior(const MachineLearnedBehaviorReader * source,MachineLearnedBehaviorWriter * destination,MemoryResource * memRes)
```

AST · строки 457–534

```
460 Вызывает destination->clearMLControlNames()
461 Вызывает destination->clearMeshRegionNames()
462 Вызывает destination->clearNeuralNetworks()
463 Вызывает destination->clearNeuralNetworkIndices()
464 Вызывает destination->clearNeuralNetworkIndicesPerMeshRegion()
466 Если (!hasMachineLearnedBehavior(source))
468   Завершает вызов без значения
471 Цикл — for (std::uint16_t i = source->getMLControlCount(); i > 0u; --i)
472   Объявляет — const auto idx = static_cast<std::uint16_t>(i - 1u);
473   Вызывает destination->setMLControlName(idx, source->getMLControlName(idx).data())
476 Объявляет — using namespace std::placeholders;
477 Вызывает copyLODIndices(std::bind(&MachineLearnedBehaviorReader::getNeuralNetworkIndicesForLOD, source, _1), std::bind(&MachineLearnedBehaviorWriter::setNeuralNetworkIndices, destination, _1, _2, _3), std::bind(&MachineLearnedBehaviorWriter::setLODNeuralNetworkMapping, destination, _1, _2), source->getLODCount(), memRes)
483 Цикл — for (std::uint16_t meshIndexPlusOne = source->getMeshCount(); meshIndexPlusOne > 0u; --meshIndexPlusOne)
484   Объявляет — const auto meshIndex = static_cast<std::uint16_t>(meshIndexPlusOne - 1u);
485   Цикл — for (std::uint16_t regionIndexPlusOne = source->getMeshRegionCount(meshIndex); regionIndexPlusOne > 0u; --regionIndexPlusOne)
487     Объявляет — const auto regionIndex = static_cast<std::uint16_t>(regionIndexPlusOne - 1u);
488     Вызывает destination->setMeshRegionName(meshIndex, regionIndex, source->getMeshRegionName(meshIndex, regionIndex))
489     Объявляет — const auto netIndices = source->getNeuralNetworkIndicesForMeshRegion(meshIndex, regionIndex);
490     Вызывает destination->setNeuralNetworkIndicesForMeshRegion(meshIndex, regionIndex, netIndices.data(), static_cast<std::uint16_t>(netIndices.size()))
497 Цикл — for (std::uint16_t netIndexPlusOne = source->getNeuralNetworkCount(); netIndexPlusOne > 0u; --netIndexPlusOne)
498   Объявляет — const auto netIndex = static_cast<std::uint16_t>(netIndexPlusOne - 1u);
499   Объявляет — const auto inputIndices = source->getNeuralNetworkInputIndices(netIndex);
500   Вызывает destination->setNeuralNetworkInputIndices(netIndex, inputIndices.data(), static_cast<std::uint16_t>(inputIndices.size()))
502   Объявляет — const auto outputIndices = source->getNeuralNetworkOutputIndices(netIndex);
503   Вызывает destination->setNeuralNetworkOutputIndices(netIndex, outputIndices.data(), static_cast<std::uint16_t>(outputIndices.size()))
507   Объявляет — const auto layerCount = source->getNeuralNetworkLayerCount(netIndex);
508   Цикл — for (std::uint16_t layerIndexPlusOne = layerCount; layerIndexPlusOne > 0u; --layerIndexPlusOne)
509     Объявляет — const auto layerIndex = static_cast<std::uint16_t>(layerIndexPlusOne - 1u);
511     Объявляет — const auto activationFunction = source->getNeuralNetworkLayerActivationFunction(netIndex, layerIndex);
512     Вызывает destination->setNeuralNetworkLayerActivationFunction(netIndex, layerIndex, activationFunction)
514     Объявляет — const auto activationFunctionParams = source->getNeuralNetworkLayerActivationFunctionParameters(netIndex, layerIndex);
515     Вызывает destination->setNeuralNetworkLayerActivationFunctionParameters( netIndex, layerIndex, activationFunctionParams.data(), static_cast<std::uint16_t>(activationFunctionParams.size()))
521     Объявляет — const auto biases = source->getNeuralNetworkLayerBiases(netIndex, layerIndex);
522     Вызывает destination->setNeuralNetworkLayerBiases(netIndex, layerIndex, biases.data(), static_cast<std::uint32_t>(biases.size()))
527     Объявляет — const auto weights = source->getNeuralNetworkLayerWeights(netIndex, layerIndex);
528     Вызывает destination->setNeuralNetworkLayerWeights(netIndex, layerIndex, weights.data(), static_cast<std::uint32_t>(weights.size()))
```

<a id="sym-89067"></a>

## dna::hasRBFBehavior

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 536 · function

```
bool dna::hasRBFBehavior(const RBFBehaviorReader * source)
```

AST · строки 536–539

```
538 Возвращает (source->getRBFPoseCount() != 0u) || (source->getRBFSolverCount() != 0u)
```

<a id="sym-89068"></a>

## dna::copyRBFBehavior

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 541 · function

```
void dna::copyRBFBehavior(const RBFBehaviorReader * source,RBFBehaviorWriter * destination,MemoryResource * memRes)
```

AST · строки 541–603

```
542 Вызывает destination->clearRBFPoses()
543 Вызывает destination->clearRBFSolverIndices()
544 Вызывает destination->clearRBFSolvers()
546 Если (!hasRBFBehavior(source))
548   Завершает вызов без значения
551 Объявляет — using namespace std::placeholders;
552 Вызывает copyLODIndices(std::bind(&RBFBehaviorReader::getRBFSolverIndicesForLOD, source, _1), std::bind(&RBFBehaviorWriter::setRBFSolverIndices, destination, _1, _2, _3), std::bind(&RBFBehaviorWriter::setLODRBFSolverMapping, destination, _1, _2), source->getLODCount(), memRes)
558 Цикл — for (std::uint16_t pciPlusOne = source->getRBFPoseControlCount(); pciPlusOne > 0u; --pciPlusOne)
559   Объявляет — const auto pci = static_cast<std::uint16_t>(pciPlusOne - 1u);
560   Вызывает destination->setRBFPoseControlName(pci, source->getRBFPoseControlName(pci).data())
563 Цикл — for (std::uint16_t posePlusOne = source->getRBFPoseCount(); posePlusOne > 0u; --posePlusOne)
564   Объявляет — const auto pi = static_cast<std::uint16_t>(posePlusOne - 1u);
565   Вызывает destination->setRBFPoseName(pi, source->getRBFPoseName(pi).data())
566   Вызывает destination->setRBFPoseScale(pi, source->getRBFPoseScale(pi))
567   Объявляет — const auto inputControlIndices = source->getRBFPoseInputControlIndices(pi);
568   Вызывает destination->setRBFPoseInputControlIndices(pi, inputControlIndices.data(), static_cast<std::uint16_t>(inputControlIndices.size()))
571   Объявляет — const auto outputControlIndices = source->getRBFPoseOutputControlIndices(pi);
572   Вызывает destination->setRBFPoseOutputControlIndices(pi, outputControlIndices.data(), static_cast<std::uint16_t>(outputControlIndices.size()))
575   Объявляет — const auto outputControlWeights = source->getRBFPoseOutputControlWeights(pi);
576   Вызывает destination->setRBFPoseOutputControlWeights(pi, outputControlWeights.data(), static_cast<std::uint16_t>(outputControlWeights.size()))
581 Цикл — for (std::uint16_t solverPlusOne = source->getRBFSolverCount(); solverPlusOne > 0u; --solverPlusOne)
582   Объявляет — const auto si = static_cast<std::uint16_t>(solverPlusOne - 1u);
583   Вызывает destination->setRBFSolverName(si, source->getRBFSolverName(si).data())
584   Объявляет — const auto rawControlIndices = source->getRBFSolverRawControlIndices(si);
585   Вызывает destination->setRBFSolverRawControlIndices(si, rawControlIndices.data(), static_cast<std::uint16_t>(rawControlIndices.size()))
588   Объявляет — const auto poseIndices = source->getRBFSolverPoseIndices(si);
589   Вызывает destination->setRBFSolverPoseIndices(si, poseIndices.data(), static_cast<std::uint16_t>(poseIndices.size()))
590   Объявляет — const auto rawControlValues = source->getRBFSolverRawControlValues(si);
591   Вызывает destination->setRBFSolverRawControlValues(si, rawControlValues.data(), static_cast<std::uint16_t>(rawControlValues.size()))
594   Вызывает destination->setRBFSolverType(si, source->getRBFSolverType(si))
595   Вызывает destination->setRBFSolverRadius(si, source->getRBFSolverRadius(si))
596   Вызывает destination->setRBFSolverAutomaticRadius(si, source->getRBFSolverAutomaticRadius(si))
597   Вызывает destination->setRBFSolverWeightThreshold(si, source->getRBFSolverWeightThreshold(si))
598   Вызывает destination->setRBFSolverDistanceMethod(si, source->getRBFSolverDistanceMethod(si))
599   Вызывает destination->setRBFSolverNormalizeMethod(si, source->getRBFSolverNormalizeMethod(si))
600   Вызывает destination->setRBFSolverFunctionType(si, source->getRBFSolverFunctionType(si))
601   Вызывает destination->setRBFSolverTwistAxis(si, source->getRBFSolverTwistAxis(si))
```

<a id="sym-89069"></a>

## dna::copyJointBehaviorMetaData

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 605 · function

```
void dna::copyJointBehaviorMetaData(const JointBehaviorMetadataReader * source,JointBehaviorMetadataWriter * destination,MemoryResource *)
```

AST · строки 605–616

```
608 Вызывает destination->clearJointRepresentations()
610 Цикл — for (std::uint16_t jointPlusOne = source->getJointCount(); jointPlusOne > 0u; --jointPlusOne)
611   Объявляет — const auto ji = static_cast<std::uint16_t>(jointPlusOne - 1u);
612   Вызывает destination->setJointTranslationRepresentation(ji, source->getJointTranslationRepresentation(ji))
613   Вызывает destination->setJointRotationRepresentation(ji, source->getJointRotationRepresentation(ji))
614   Вызывает destination->setJointScaleRepresentation(ji, source->getJointScaleRepresentation(ji))
```

<a id="sym-89070"></a>

## dna::hasTwistSwingBehavior

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 618 · function

```
bool dna::hasTwistSwingBehavior(const TwistSwingBehaviorReader * source)
```

AST · строки 618–621

```
620 Возвращает (source->getTwistCount() != 0u) || (source->getSwingCount() != 0u)
```

<a id="sym-89071"></a>

## dna::copyTwistSwingBehavior

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 623 · function

```
void dna::copyTwistSwingBehavior(const TwistSwingBehaviorReader * source,TwistSwingBehaviorWriter * destination,MemoryResource *)
```

AST · строки 623–663

```
626 Вызывает destination->clearTwists()
627 Вызывает destination->clearSwings()
629 Если (!hasTwistSwingBehavior(source))
631   Завершает вызов без значения
634 Цикл — for (std::uint16_t twistIndexPlusOne = source->getTwistCount(); twistIndexPlusOne > 0u; --twistIndexPlusOne)
635   Объявляет — const auto ti = static_cast<std::uint16_t>(twistIndexPlusOne - 1u);
636   Вызывает destination->setTwistSetupTwistAxis(ti, source->getTwistSetupTwistAxis(ti))
637   Объявляет — const auto twistInputControlIndices = source->getTwistInputControlIndices(ti);
638   Вызывает destination->setTwistInputControlIndices(ti, twistInputControlIndices.data(), static_cast<std::uint16_t>(twistInputControlIndices.size()))
641   Объявляет — const auto twistOutputJointIndices = source->getTwistOutputJointIndices(ti);
642   Вызывает destination->setTwistOutputJointIndices(ti, twistOutputJointIndices.data(), static_cast<std::uint16_t>(twistOutputJointIndices.size()))
645   Объявляет — const auto twistBlendWeights = source->getTwistBlendWeights(ti);
646   Вызывает destination->setTwistBlendWeights(ti, twistBlendWeights.data(), static_cast<std::uint16_t>(twistBlendWeights.size()))
649 Цикл — for (std::uint16_t swingIndexPlusOne = source->getSwingCount(); swingIndexPlusOne > 0u; --swingIndexPlusOne)
650   Объявляет — const auto si = static_cast<std::uint16_t>(swingIndexPlusOne - 1u);
651   Вызывает destination->setSwingSetupTwistAxis(si, source->getSwingSetupTwistAxis(si))
652   Объявляет — const auto swingInputControlIndices = source->getSwingInputControlIndices(si);
653   Вызывает destination->setSwingInputControlIndices(si, swingInputControlIndices.data(), static_cast<std::uint16_t>(swingInputControlIndices.size()))
656   Объявляет — const auto swingOutputJointIndices = source->getSwingOutputJointIndices(si);
657   Вызывает destination->setSwingOutputJointIndices(si, swingOutputJointIndices.data(), static_cast<std::uint16_t>(swingOutputJointIndices.size()))
660   Объявляет — const auto swingBlendWeights = source->getSwingBlendWeights(si);
661   Вызывает destination->setSwingBlendWeights(si, swingBlendWeights.data(), static_cast<std::uint16_t>(swingBlendWeights.size()))
```

<a id="sym-89072"></a>

## dna::hasMachineLearnedBehaviorExt

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 665 · function

```
bool dna::hasMachineLearnedBehaviorExt(const MachineLearnedBehaviorExtReader * source)
```

AST · строки 665–685

```
667 Объявляет — const auto mlTypeCount = source->getMLTypeCount();
668 Объявляет — const auto neuralNetCount = source->getNeuralNetworkCount();
671 Если (mlTypeCount == 1u)
672   Объявляет — const auto mlOperationSetCount = source->getMLOperationSetCount(0u);
673   Если (mlOperationSetCount == 3u)
674     Объявляет — const auto mlOperationCount1 = source->getMLOperationCount(0u, 0u);
675     Объявляет — const auto mlOperationCount2 = source->getMLOperationCount(0u, 1u);
676     Объявляет — const auto mlOperationCount3 = source->getMLOperationCount(0u, 2u);
677     Если ((mlOperationCount1 == neuralNetCount) && (mlOperationCount2 == neuralNetCount) && (mlOperationCount3 == neuralNetCount))
679       Возвращает false
684 Возвращает (mlTypeCount > 0u)
```

<a id="sym-89073"></a>

## dna::copyMachineLearnedBehaviorExt

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 687 · function

```
void dna::copyMachineLearnedBehaviorExt(const MachineLearnedBehaviorExtReader * source,MachineLearnedBehaviorExtWriter * destination,MemoryResource * memRes)
```

AST · строки 687–756

```
690 Вызывает destination->clearMLExtData()
691 Если (!hasMachineLearnedBehaviorExt(source))
693   Завершает вызов без значения
696 Объявляет — using namespace std::placeholders;
697 Цикл — for (std::uint16_t mlTypeIndex = 0; mlTypeIndex < source->getMLTypeCount(); ++mlTypeIndex)
698   Цикл — for (std::uint16_t i = source->getMLOperationSetCount(mlTypeIndex); i > 0u; --i)
699     Объявляет — const auto opSetIdx = static_cast<std::uint16_t>(i - 1u);
701     Вызывает copyLODIndices( std::bind(&MachineLearnedBehaviorExtReader::getMLOperationIndicesForLOD, source, mlTypeIndex, opSetIdx, _1), std::bind(&MachineLearnedBehaviorExtWriter::setMLOperationIndices, destination, mlTypeIndex, opSetIdx, _1, _2, _3), std::bind(&MachineLearnedBehaviorExtWriter::setLODMLOperationMapping, destination, mlTypeIndex, opSetIdx, _1, _2), source->getLODCount(), memRes)
714     Цикл — for (std::uint16_t j = source->getMLOperationCount(mlTypeIndex, opSetIdx); j > 0u; --j)
715       Объявляет — const auto opIdx = static_cast<std::uint16_t>(j - 1u);
716       Вызывает destination->setMLOperationType(mlTypeIndex, opSetIdx, opIdx, source->getMLOperationType(mlTypeIndex, opSetIdx, opIdx))
721       Объявляет — const auto parameters = source->getMLOperationParameters(mlTypeIndex, opSetIdx, opIdx);
722       Вызывает destination->setMLOperationParameters(mlTypeIndex, opSetIdx, opIdx, parameters.data(), static_cast<std::uint16_t>(parameters.size()))
728       Объявляет — const auto depOpSetIndices = source->getMLOperationDependencyOperationSetIndices(mlTypeIndex, opSetIdx, opIdx);
729       Вызывает destination->setMLOperationDependencyOperationSetIndices(mlTypeIndex, opSetIdx, opIdx, depOpSetIndices.data(), static_cast<std::uint16_t>(depOpSetIndices.size()))
735       Объявляет — const auto depOpIndices = source->getMLOperationDependencyOperationIndices(mlTypeIndex, opSetIdx, opIdx);
736       Вызывает destination->setMLOperationDependencyOperationIndices(mlTypeIndex, opSetIdx, opIdx, depOpIndices.data(), static_cast<std::uint16_t>(depOpIndices.size()))
745 Объявляет — const auto parameterKeys = source->getMLJointsParameterKeys();
746 Вызывает destination->setMLJointsParameterKeys(parameterKeys.data(), static_cast<std::uint16_t>(parameterKeys.size()))
748 Объявляет — const auto parameterValues = source->getMLJointsParameterValues();
749 Вызывает destination->setMLJointsParameterValues(parameterValues.data(), static_cast<std::uint16_t>(parameterValues.size()))
751 Объявляет — const auto inputIndices = source->getMLJointsInputIndices();
752 Вызывает destination->setMLJointsInputIndices(inputIndices.data(), static_cast<std::uint16_t>(inputIndices.size()))
754 Объявляет — const auto outputIndices = source->getMLJointsOutputIndices();
755 Вызывает destination->setMLJointsOutputIndices(outputIndices.data(), static_cast<std::uint16_t>(outputIndices.size()))
```

<a id="sym-89074"></a>

## dna::Writer::setFrom

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Writer.cpp, строка 758 · function

```
void dna::Writer::setFrom(const Reader * source,DataLayer layer,UnknownLayerPolicy,MemoryResource * memRes)
```

AST · строки 758–792

```
760 Если (source == nullptr)
761   Завершает вызов без значения
764 Объявляет — const auto bitmask = computeDataLayerBitmask(layer);
765 Вызывает copyHeader(source, this, memRes)
766 Вызывает copyDescriptor(source, this, memRes)
767 Если (contains(bitmask, DataLayerBitmask::Definition))
768   Вызывает copyDefinition(source, this, memRes)
770 Если (contains(bitmask, DataLayerBitmask::Behavior))
771   Вызывает copyBehavior(source, this, memRes)
773 Если (contains(bitmask, DataLayerBitmask::GeometryRest))
774   Вызывает copyGeometry(source, this, memRes)
776 Если (contains(bitmask, DataLayerBitmask::GeometryBlendShapesOnly))
777   Вызывает copyBlendShapeTargets(source, this, memRes)
779 Если (contains(bitmask, DataLayerBitmask::MachineLearnedBehavior))
780   Вызывает copyMachineLearnedBehavior(source, this, memRes)
781   Вызывает copyMachineLearnedBehaviorExt(source, this, memRes)
783 Если (contains(bitmask, DataLayerBitmask::RBFBehavior))
784   Вызывает copyRBFBehavior(source, this, memRes)
786 Если (contains(bitmask, DataLayerBitmask::JointBehaviorMetadata))
787   Вызывает copyJointBehaviorMetaData(source, this, memRes)
789 Если (contains(bitmask, DataLayerBitmask::TwistSwingBehavior))
790   Вызывает copyTwistSwingBehavior(source, this, memRes)
```

<a id="sym-89075"></a>

## dna::ensureHasSize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 28 · function

```
std::enable_if<std::is_constructible<typename TContainer::value_type,MemoryResource * >::value>::type dna::ensureHasSize(TContainer & target,std::size_t size)
```

AST с фрагментами · строки 28–33

```
29 Вызывает target.reserve(size)
30 Цикл с условием — while (target.size() < size)
31   Вызывает target.push_back(typename TContainer::value_type(target.get_allocator().getMemoryResource()))
```

<a id="sym-89076"></a>

## dna::ensureHasSize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 37 · function

```
std::enable_if<!std::is_constructible<typename TContainer::value_type,MemoryResource * >::value>::type dna::ensureHasSize(TContainer & target,std::size_t size)
```

AST · строки 37–41

```
38 Если (target.size() < size)
39   Вызывает target.resize(size)
```

<a id="sym-89077"></a>

## dna::getAt

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 44 · function

```
std::enable_if<std::is_integral<U>::value,typename TContainer::value_type &>::type dna::getAt(TContainer & target,U index)
```

AST · строки 44–47

```
45 Вызывает ensureHasSize(target, index + 1ul)
46 Возвращает target[index]
```

<a id="sym-89078"></a>

## dna::setAt

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 50 · function

```
std::enable_if<std::is_integral<TSize>::value>::type dna::setAt(TContainer & target,TSize index,const TValue & value)
```

AST · строки 50–52

```
51 Записывает в getAt(target, index) значение value
```

<a id="sym-89079"></a>

## dna::WriterImpl::WriterImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 57 · prototype

```
dna::WriterImpl::WriterImpl(MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0090.md#sym-89253)

<a id="sym-89080"></a>

## dna::WriterImpl::setFileFormatGeneration

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 60 · prototype

```
void dna::WriterImpl::setFileFormatGeneration(std::uint16_t generation)
```

[Разбор связанной реализации](symbols-0090.md#sym-89254)

Комментарий исходника

```
HeaderWriter methods
```

<a id="sym-89081"></a>

## dna::WriterImpl::setFileFormatVersion

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 61 · prototype

```
void dna::WriterImpl::setFileFormatVersion(std::uint16_t version)
```

[Разбор связанной реализации](symbols-0090.md#sym-89255)

<a id="sym-89082"></a>

## dna::WriterImpl::setName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 64 · prototype

```
void dna::WriterImpl::setName(const char * name)
```

[Разбор связанной реализации](symbols-0090.md#sym-89256)

Комментарий исходника

```
DescriptorWriter methods
```

<a id="sym-89083"></a>

## dna::WriterImpl::setArchetype

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 65 · prototype

```
void dna::WriterImpl::setArchetype(Archetype archetype)
```

[Разбор связанной реализации](symbols-0090.md#sym-89257)

<a id="sym-89084"></a>

## dna::WriterImpl::setGender

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 66 · prototype

```
void dna::WriterImpl::setGender(Gender gender)
```

[Разбор связанной реализации](symbols-0090.md#sym-89258)

<a id="sym-89085"></a>

## dna::WriterImpl::setAge

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 67 · prototype

```
void dna::WriterImpl::setAge(std::uint16_t age)
```

[Разбор связанной реализации](symbols-0090.md#sym-89259)

<a id="sym-89086"></a>

## dna::WriterImpl::clearMetaData

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 68 · prototype

```
void dna::WriterImpl::clearMetaData()
```

[Разбор связанной реализации](symbols-0090.md#sym-89260)

<a id="sym-89087"></a>

## dna::WriterImpl::setMetaData

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 69 · prototype

```
void dna::WriterImpl::setMetaData(const char * key,const char * value)
```

[Разбор связанной реализации](symbols-0090.md#sym-89261)

<a id="sym-89088"></a>

## dna::WriterImpl::setTranslationUnit

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 70 · prototype

```
void dna::WriterImpl::setTranslationUnit(TranslationUnit unit)
```

[Разбор связанной реализации](symbols-0090.md#sym-89263)

<a id="sym-89089"></a>

## dna::WriterImpl::setRotationUnit

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 71 · prototype

```
void dna::WriterImpl::setRotationUnit(RotationUnit unit)
```

[Разбор связанной реализации](symbols-0090.md#sym-89264)

<a id="sym-89090"></a>

## dna::WriterImpl::setCoordinateSystem

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 72 · prototype

```
void dna::WriterImpl::setCoordinateSystem(CoordinateSystem system)
```

[Разбор связанной реализации](symbols-0090.md#sym-89265)

<a id="sym-89091"></a>

## dna::WriterImpl::setRotationSequence

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 73 · prototype

```
void dna::WriterImpl::setRotationSequence(RotationSequence rotationSequence)
```

[Разбор связанной реализации](symbols-0090.md#sym-89266)

<a id="sym-89092"></a>

## dna::WriterImpl::setRotationSign

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 74 · prototype

```
void dna::WriterImpl::setRotationSign(const RotationSign & rotationSign)
```

[Разбор связанной реализации](symbols-0090.md#sym-89267)

<a id="sym-89093"></a>

## dna::WriterImpl::setFaceWindingOrder

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 75 · prototype

```
void dna::WriterImpl::setFaceWindingOrder(FaceWindingOrder faceWindingOrder)
```

[Разбор связанной реализации](symbols-0090.md#sym-89268)

<a id="sym-89094"></a>

## dna::WriterImpl::setLODCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 76 · prototype

```
void dna::WriterImpl::setLODCount(std::uint16_t lodCount)
```

[Разбор связанной реализации](symbols-0090.md#sym-89269)

<a id="sym-89095"></a>

## dna::WriterImpl::setDBMaxLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 77 · prototype

```
void dna::WriterImpl::setDBMaxLOD(std::uint16_t lod)
```

[Разбор связанной реализации](symbols-0090.md#sym-89270)

<a id="sym-89096"></a>

## dna::WriterImpl::setDBComplexity

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 78 · prototype

```
void dna::WriterImpl::setDBComplexity(const char * name)
```

[Разбор связанной реализации](symbols-0090.md#sym-89271)

<a id="sym-89097"></a>

## dna::WriterImpl::setDBName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 79 · prototype

```
void dna::WriterImpl::setDBName(const char * name)
```

[Разбор связанной реализации](symbols-0090.md#sym-89272)

<a id="sym-89098"></a>

## dna::WriterImpl::clearGUIControlNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 82 · prototype

```
void dna::WriterImpl::clearGUIControlNames()
```

[Разбор связанной реализации](symbols-0090.md#sym-89273)

Комментарий исходника

```
DefinitionWriter methods
```

<a id="sym-89099"></a>

## dna::WriterImpl::setGUIControlName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 83 · prototype

```
void dna::WriterImpl::setGUIControlName(std::uint16_t index,const char * name)
```

[Разбор связанной реализации](symbols-0090.md#sym-89274)

<a id="sym-89100"></a>

## dna::WriterImpl::clearRawControlNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 84 · prototype

```
void dna::WriterImpl::clearRawControlNames()
```

[Разбор связанной реализации](symbols-0090.md#sym-89275)

<a id="sym-89101"></a>

## dna::WriterImpl::setRawControlName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 85 · prototype

```
void dna::WriterImpl::setRawControlName(std::uint16_t index,const char * name)
```

[Разбор связанной реализации](symbols-0090.md#sym-89276)

<a id="sym-89102"></a>

## dna::WriterImpl::clearJointNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 86 · prototype

```
void dna::WriterImpl::clearJointNames()
```

[Разбор связанной реализации](symbols-0090.md#sym-89277)

<a id="sym-89103"></a>

## dna::WriterImpl::setJointName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 87 · prototype

```
void dna::WriterImpl::setJointName(std::uint16_t index,const char * name)
```

[Разбор связанной реализации](symbols-0090.md#sym-89278)

<a id="sym-89104"></a>

## dna::WriterImpl::clearJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 88 · prototype

```
void dna::WriterImpl::clearJointIndices()
```

[Разбор связанной реализации](symbols-0090.md#sym-89279)

<a id="sym-89105"></a>

## dna::WriterImpl::setJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 89 · prototype

```
void dna::WriterImpl::setJointIndices(std::uint16_t index,const std::uint16_t * jointIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89280)

<a id="sym-89106"></a>

## dna::WriterImpl::clearLODJointMappings

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 90 · prototype

```
void dna::WriterImpl::clearLODJointMappings()
```

[Разбор связанной реализации](symbols-0090.md#sym-89281)

<a id="sym-89107"></a>

## dna::WriterImpl::setLODJointMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 91 · prototype

```
void dna::WriterImpl::setLODJointMapping(std::uint16_t lod,std::uint16_t index)
```

[Разбор связанной реализации](symbols-0090.md#sym-89282)

<a id="sym-89108"></a>

## dna::WriterImpl::clearBlendShapeChannelNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 92 · prototype

```
void dna::WriterImpl::clearBlendShapeChannelNames()
```

[Разбор связанной реализации](symbols-0090.md#sym-89284)

<a id="sym-89109"></a>

## dna::WriterImpl::setJointHierarchy

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 93 · prototype

```
void dna::WriterImpl::setJointHierarchy(const std::uint16_t * jointIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89283)

<a id="sym-89110"></a>

## dna::WriterImpl::setBlendShapeChannelName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 94 · prototype

```
void dna::WriterImpl::setBlendShapeChannelName(std::uint16_t index,const char * name)
```

[Разбор связанной реализации](symbols-0090.md#sym-89285)

<a id="sym-89111"></a>

## dna::WriterImpl::clearBlendShapeChannelIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 95 · prototype

```
void dna::WriterImpl::clearBlendShapeChannelIndices()
```

[Разбор связанной реализации](symbols-0090.md#sym-89286)

<a id="sym-89112"></a>

## dna::WriterImpl::setBlendShapeChannelIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 96 · prototype

```
void dna::WriterImpl::setBlendShapeChannelIndices(std::uint16_t index,const std::uint16_t * blendShapeChannelIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89287)

<a id="sym-89113"></a>

## dna::WriterImpl::clearLODBlendShapeChannelMappings

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 99 · prototype

```
void dna::WriterImpl::clearLODBlendShapeChannelMappings()
```

[Разбор связанной реализации](symbols-0090.md#sym-89288)

<a id="sym-89114"></a>

## dna::WriterImpl::setLODBlendShapeChannelMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 100 · prototype

```
void dna::WriterImpl::setLODBlendShapeChannelMapping(std::uint16_t lod,std::uint16_t index)
```

[Разбор связанной реализации](symbols-0090.md#sym-89289)

<a id="sym-89115"></a>

## dna::WriterImpl::clearAnimatedMapNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 101 · prototype

```
void dna::WriterImpl::clearAnimatedMapNames()
```

[Разбор связанной реализации](symbols-0090.md#sym-89290)

<a id="sym-89116"></a>

## dna::WriterImpl::setAnimatedMapName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 102 · prototype

```
void dna::WriterImpl::setAnimatedMapName(std::uint16_t index,const char * name)
```

[Разбор связанной реализации](symbols-0090.md#sym-89291)

<a id="sym-89117"></a>

## dna::WriterImpl::clearAnimatedMapIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 103 · prototype

```
void dna::WriterImpl::clearAnimatedMapIndices()
```

[Разбор связанной реализации](symbols-0090.md#sym-89292)

<a id="sym-89118"></a>

## dna::WriterImpl::setAnimatedMapIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 104 · prototype

```
void dna::WriterImpl::setAnimatedMapIndices(std::uint16_t index,const std::uint16_t * animatedMapIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89293)

<a id="sym-89119"></a>

## dna::WriterImpl::clearLODAnimatedMapMappings

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 105 · prototype

```
void dna::WriterImpl::clearLODAnimatedMapMappings()
```

[Разбор связанной реализации](symbols-0090.md#sym-89294)

<a id="sym-89120"></a>

## dna::WriterImpl::setLODAnimatedMapMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 106 · prototype

```
void dna::WriterImpl::setLODAnimatedMapMapping(std::uint16_t lod,std::uint16_t index)
```

[Разбор связанной реализации](symbols-0090.md#sym-89295)

<a id="sym-89121"></a>

## dna::WriterImpl::clearMeshNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 107 · prototype

```
void dna::WriterImpl::clearMeshNames()
```

[Разбор связанной реализации](symbols-0090.md#sym-89296)

<a id="sym-89122"></a>

## dna::WriterImpl::setMeshName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 108 · prototype

```
void dna::WriterImpl::setMeshName(std::uint16_t index,const char * name)
```

[Разбор связанной реализации](symbols-0090.md#sym-89297)

<a id="sym-89123"></a>

## dna::WriterImpl::clearMeshIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 109 · prototype

```
void dna::WriterImpl::clearMeshIndices()
```

[Разбор связанной реализации](symbols-0090.md#sym-89298)

<a id="sym-89124"></a>

## dna::WriterImpl::setMeshIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 110 · prototype

```
void dna::WriterImpl::setMeshIndices(std::uint16_t index,const std::uint16_t * meshIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89299)

<a id="sym-89125"></a>

## dna::WriterImpl::clearLODMeshMappings

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 111 · prototype

```
void dna::WriterImpl::clearLODMeshMappings()
```

[Разбор связанной реализации](symbols-0090.md#sym-89300)

<a id="sym-89126"></a>

## dna::WriterImpl::setLODMeshMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 112 · prototype

```
void dna::WriterImpl::setLODMeshMapping(std::uint16_t lod,std::uint16_t index)
```

[Разбор связанной реализации](symbols-0090.md#sym-89301)

<a id="sym-89127"></a>

## dna::WriterImpl::clearMeshBlendShapeChannelMappings

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 113 · prototype

```
void dna::WriterImpl::clearMeshBlendShapeChannelMappings()
```

[Разбор связанной реализации](symbols-0090.md#sym-89302)

<a id="sym-89128"></a>

## dna::WriterImpl::setMeshBlendShapeChannelMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 114 · prototype

```
void dna::WriterImpl::setMeshBlendShapeChannelMapping(std::uint32_t index,std::uint16_t meshIndex,std::uint16_t blendShapeChannelIndex)
```

[Разбор связанной реализации](symbols-0090.md#sym-89303)

<a id="sym-89129"></a>

## dna::WriterImpl::setNeutralJointTranslations

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 117 · prototype

```
void dna::WriterImpl::setNeutralJointTranslations(const Vector3 * translations,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89304)

<a id="sym-89130"></a>

## dna::WriterImpl::setNeutralJointRotations

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 118 · prototype

```
void dna::WriterImpl::setNeutralJointRotations(const Vector3 * rotations,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89305)

<a id="sym-89131"></a>

## dna::WriterImpl::setGUIToRawInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 121 · prototype

```
void dna::WriterImpl::setGUIToRawInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89306)

Комментарий исходника

```
BehaviorWriter methods
```

<a id="sym-89132"></a>

## dna::WriterImpl::setGUIToRawOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 122 · prototype

```
void dna::WriterImpl::setGUIToRawOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89307)

<a id="sym-89133"></a>

## dna::WriterImpl::setGUIToRawFromValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 123 · prototype

```
void dna::WriterImpl::setGUIToRawFromValues(const float * fromValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89308)

<a id="sym-89134"></a>

## dna::WriterImpl::setGUIToRawToValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 124 · prototype

```
void dna::WriterImpl::setGUIToRawToValues(const float * toValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89309)

<a id="sym-89135"></a>

## dna::WriterImpl::setGUIToRawSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 125 · prototype

```
void dna::WriterImpl::setGUIToRawSlopeValues(const float * slopeValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89310)

<a id="sym-89136"></a>

## dna::WriterImpl::setGUIToRawCutValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 126 · prototype

```
void dna::WriterImpl::setGUIToRawCutValues(const float * cutValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89311)

<a id="sym-89137"></a>

## dna::WriterImpl::setPSDCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 127 · prototype

```
void dna::WriterImpl::setPSDCount(std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89312)

<a id="sym-89138"></a>

## dna::WriterImpl::setPSDRowIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 128 · prototype

```
void dna::WriterImpl::setPSDRowIndices(const std::uint16_t * rowIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89313)

<a id="sym-89139"></a>

## dna::WriterImpl::setPSDColumnIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 129 · prototype

```
void dna::WriterImpl::setPSDColumnIndices(const std::uint16_t * columnIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89314)

<a id="sym-89140"></a>

## dna::WriterImpl::setPSDValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 130 · prototype

```
void dna::WriterImpl::setPSDValues(const float * weights,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89315)

<a id="sym-89141"></a>

## dna::WriterImpl::setJointRowCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 131 · prototype

```
void dna::WriterImpl::setJointRowCount(std::uint16_t rowCount)
```

[Разбор связанной реализации](symbols-0090.md#sym-89316)

<a id="sym-89142"></a>

## dna::WriterImpl::setJointColumnCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 132 · prototype

```
void dna::WriterImpl::setJointColumnCount(std::uint16_t columnCount)
```

[Разбор связанной реализации](symbols-0090.md#sym-89317)

<a id="sym-89143"></a>

## dna::WriterImpl::clearJointGroups

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 133 · prototype

```
void dna::WriterImpl::clearJointGroups()
```

[Разбор связанной реализации](symbols-0090.md#sym-89318)

<a id="sym-89144"></a>

## dna::WriterImpl::deleteJointGroup

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 134 · prototype

```
void dna::WriterImpl::deleteJointGroup(std::uint16_t jointGroupIndex)
```

[Разбор связанной реализации](symbols-0090.md#sym-89319)

<a id="sym-89145"></a>

## dna::WriterImpl::setJointGroupLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 135 · prototype

```
void dna::WriterImpl::setJointGroupLODs(std::uint16_t jointGroupIndex,const std::uint16_t * lods,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89320)

<a id="sym-89146"></a>

## dna::WriterImpl::setJointGroupInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 136 · prototype

```
void dna::WriterImpl::setJointGroupInputIndices(std::uint16_t jointGroupIndex,const std::uint16_t * inputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89321)

<a id="sym-89147"></a>

## dna::WriterImpl::setJointGroupOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 139 · prototype

```
void dna::WriterImpl::setJointGroupOutputIndices(std::uint16_t jointGroupIndex,const std::uint16_t * outputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89322)

<a id="sym-89148"></a>

## dna::WriterImpl::setJointGroupValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 142 · prototype

```
void dna::WriterImpl::setJointGroupValues(std::uint16_t jointGroupIndex,const float * values,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89323)

<a id="sym-89149"></a>

## dna::WriterImpl::setJointGroupJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 143 · prototype

```
void dna::WriterImpl::setJointGroupJointIndices(std::uint16_t jointGroupIndex,const std::uint16_t * jointIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89324)

<a id="sym-89150"></a>

## dna::WriterImpl::setBlendShapeChannelLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 146 · prototype

```
void dna::WriterImpl::setBlendShapeChannelLODs(const std::uint16_t * lods,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89325)

<a id="sym-89151"></a>

## dna::WriterImpl::setBlendShapeChannelInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 147 · prototype

```
void dna::WriterImpl::setBlendShapeChannelInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89326)

<a id="sym-89152"></a>

## dna::WriterImpl::setBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 148 · prototype

```
void dna::WriterImpl::setBlendShapeChannelOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89327)

<a id="sym-89153"></a>

## dna::WriterImpl::setAnimatedMapLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 149 · prototype

```
void dna::WriterImpl::setAnimatedMapLODs(const std::uint16_t * lods,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89328)

<a id="sym-89154"></a>

## dna::WriterImpl::setAnimatedMapInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 150 · prototype

```
void dna::WriterImpl::setAnimatedMapInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89329)

<a id="sym-89155"></a>

## dna::WriterImpl::setAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 151 · prototype

```
void dna::WriterImpl::setAnimatedMapOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89330)

<a id="sym-89156"></a>

## dna::WriterImpl::setAnimatedMapFromValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 152 · prototype

```
void dna::WriterImpl::setAnimatedMapFromValues(const float * fromValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89331)

<a id="sym-89157"></a>

## dna::WriterImpl::setAnimatedMapToValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 153 · prototype

```
void dna::WriterImpl::setAnimatedMapToValues(const float * toValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89332)

<a id="sym-89158"></a>

## dna::WriterImpl::setAnimatedMapSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 154 · prototype

```
void dna::WriterImpl::setAnimatedMapSlopeValues(const float * slopeValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89333)

<a id="sym-89159"></a>

## dna::WriterImpl::setAnimatedMapCutValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 155 · prototype

```
void dna::WriterImpl::setAnimatedMapCutValues(const float * cutValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89334)

<a id="sym-89160"></a>

## dna::WriterImpl::clearMeshes

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 158 · prototype

```
void dna::WriterImpl::clearMeshes()
```

[Разбор связанной реализации](symbols-0090.md#sym-89335)

Комментарий исходника

```
GeometryWriter methods
```

<a id="sym-89161"></a>

## dna::WriterImpl::deleteMesh

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 159 · prototype

```
void dna::WriterImpl::deleteMesh(std::uint16_t meshIndex)
```

[Разбор связанной реализации](symbols-0090.md#sym-89336)

<a id="sym-89162"></a>

## dna::WriterImpl::setVertexPositions

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 160 · prototype

```
void dna::WriterImpl::setVertexPositions(std::uint16_t meshIndex,const Position * positions,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89337)

<a id="sym-89163"></a>

## dna::WriterImpl::setVertexTextureCoordinates

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 161 · prototype

```
void dna::WriterImpl::setVertexTextureCoordinates(std::uint16_t meshIndex,const TextureCoordinate * textureCoordinates,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89338)

<a id="sym-89164"></a>

## dna::WriterImpl::setVertexNormals

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 164 · prototype

```
void dna::WriterImpl::setVertexNormals(std::uint16_t meshIndex,const Normal * normals,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89339)

<a id="sym-89165"></a>

## dna::WriterImpl::setVertexLayouts

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 165 · prototype

```
void dna::WriterImpl::setVertexLayouts(std::uint16_t meshIndex,const VertexLayout * layouts,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89340)

<a id="sym-89166"></a>

## dna::WriterImpl::clearFaceVertexLayoutIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 166 · prototype

```
void dna::WriterImpl::clearFaceVertexLayoutIndices(std::uint16_t meshIndex)
```

[Разбор связанной реализации](symbols-0090.md#sym-89341)

<a id="sym-89167"></a>

## dna::WriterImpl::setFaceVertexLayoutIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 167 · prototype

```
void dna::WriterImpl::setFaceVertexLayoutIndices(std::uint16_t meshIndex,std::uint32_t faceIndex,const std::uint32_t * layoutIndices,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89342)

<a id="sym-89168"></a>

## dna::WriterImpl::setMaximumInfluencePerVertex

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 171 · prototype

```
void dna::WriterImpl::setMaximumInfluencePerVertex(std::uint16_t meshIndex,std::uint16_t maxInfluenceCount)
```

[Разбор связанной реализации](symbols-0090.md#sym-89343)

<a id="sym-89169"></a>

## dna::WriterImpl::clearSkinWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 172 · prototype

```
void dna::WriterImpl::clearSkinWeights(std::uint16_t meshIndex)
```

[Разбор связанной реализации](symbols-0090.md#sym-89344)

<a id="sym-89170"></a>

## dna::WriterImpl::setSkinWeightsValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 173 · prototype

```
void dna::WriterImpl::setSkinWeightsValues(std::uint16_t meshIndex,std::uint32_t vertexIndex,const float * weights,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89345)

<a id="sym-89171"></a>

## dna::WriterImpl::setSkinWeightsJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 177 · prototype

```
void dna::WriterImpl::setSkinWeightsJointIndices(std::uint16_t meshIndex,std::uint32_t vertexIndex,const std::uint16_t * jointIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89346)

<a id="sym-89172"></a>

## dna::WriterImpl::clearBlendShapeTargets

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 181 · prototype

```
void dna::WriterImpl::clearBlendShapeTargets(std::uint16_t meshIndex)
```

[Разбор связанной реализации](symbols-0090.md#sym-89347)

<a id="sym-89173"></a>

## dna::WriterImpl::setBlendShapeChannelIndex

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 182 · prototype

```
void dna::WriterImpl::setBlendShapeChannelIndex(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,std::uint16_t blendShapeChannelIndex)
```

[Разбор связанной реализации](symbols-0090.md#sym-89348)

<a id="sym-89174"></a>

## dna::WriterImpl::setBlendShapeTargetDeltas

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 185 · prototype

```
void dna::WriterImpl::setBlendShapeTargetDeltas(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,const Delta * deltas,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89349)

<a id="sym-89175"></a>

## dna::WriterImpl::setBlendShapeTargetVertexIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 189 · prototype

```
void dna::WriterImpl::setBlendShapeTargetVertexIndices(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,const std::uint32_t * vertexIndices,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89350)

<a id="sym-89176"></a>

## dna::WriterImpl::clearMLControlNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 195 · prototype

```
void dna::WriterImpl::clearMLControlNames()
```

[Разбор связанной реализации](symbols-0090.md#sym-89351)

Комментарий исходника

```
MachineLearnedBehaviorWriter methods
```

<a id="sym-89177"></a>

## dna::WriterImpl::setMLControlName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 196 · prototype

```
void dna::WriterImpl::setMLControlName(std::uint16_t index,const char * name)
```

[Разбор связанной реализации](symbols-0090.md#sym-89352)

<a id="sym-89178"></a>

## dna::WriterImpl::clearNeuralNetworks

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 197 · prototype

```
void dna::WriterImpl::clearNeuralNetworks()
```

[Разбор связанной реализации](symbols-0090.md#sym-89353)

<a id="sym-89179"></a>

## dna::WriterImpl::clearNeuralNetworkIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 198 · prototype

```
void dna::WriterImpl::clearNeuralNetworkIndices()
```

[Разбор связанной реализации](symbols-0090.md#sym-89354)

<a id="sym-89180"></a>

## dna::WriterImpl::setNeuralNetworkIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 199 · prototype

```
void dna::WriterImpl::setNeuralNetworkIndices(std::uint16_t index,const std::uint16_t * netIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89355)

<a id="sym-89181"></a>

## dna::WriterImpl::clearMeshRegionNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 200 · prototype

```
void dna::WriterImpl::clearMeshRegionNames()
```

[Разбор связанной реализации](symbols-0090.md#sym-89358)

<a id="sym-89182"></a>

## dna::WriterImpl::clearMeshRegionNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 201 · prototype

```
void dna::WriterImpl::clearMeshRegionNames(std::uint16_t meshIndex)
```

[Разбор связанной реализации](symbols-0090.md#sym-89359)

<a id="sym-89183"></a>

## dna::WriterImpl::setMeshRegionName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 202 · prototype

```
void dna::WriterImpl::setMeshRegionName(std::uint16_t meshIndex,std::uint16_t regionIndex,const char * name)
```

[Разбор связанной реализации](symbols-0090.md#sym-89360)

<a id="sym-89184"></a>

## dna::WriterImpl::clearLODNeuralNetworkMappings

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 203 · prototype

```
void dna::WriterImpl::clearLODNeuralNetworkMappings()
```

[Разбор связанной реализации](symbols-0090.md#sym-89356)

<a id="sym-89185"></a>

## dna::WriterImpl::setLODNeuralNetworkMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 204 · prototype

```
void dna::WriterImpl::setLODNeuralNetworkMapping(std::uint16_t lod,std::uint16_t index)
```

[Разбор связанной реализации](symbols-0090.md#sym-89357)

<a id="sym-89186"></a>

## dna::WriterImpl::clearNeuralNetworkIndicesPerMeshRegion

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 205 · prototype

```
void dna::WriterImpl::clearNeuralNetworkIndicesPerMeshRegion()
```

[Разбор связанной реализации](symbols-0090.md#sym-89361)

<a id="sym-89187"></a>

## dna::WriterImpl::setNeuralNetworkIndicesForMeshRegion

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 206 · prototype

```
void dna::WriterImpl::setNeuralNetworkIndicesForMeshRegion(std::uint16_t meshIndex,std::uint16_t regionIndex,const std::uint16_t * netIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89362)

<a id="sym-89188"></a>

## dna::WriterImpl::deleteNeuralNetwork

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 210 · prototype

```
void dna::WriterImpl::deleteNeuralNetwork(std::uint16_t netIndex)
```

[Разбор связанной реализации](symbols-0090.md#sym-89363)

<a id="sym-89189"></a>

## dna::WriterImpl::setNeuralNetworkInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 211 · prototype

```
void dna::WriterImpl::setNeuralNetworkInputIndices(std::uint16_t netIndex,const std::uint16_t * inputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89364)

<a id="sym-89190"></a>

## dna::WriterImpl::setNeuralNetworkOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 212 · prototype

```
void dna::WriterImpl::setNeuralNetworkOutputIndices(std::uint16_t netIndex,const std::uint16_t * outputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89365)

<a id="sym-89191"></a>

## dna::WriterImpl::clearNeuralNetworkLayers

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 213 · prototype

```
void dna::WriterImpl::clearNeuralNetworkLayers(std::uint16_t netIndex)
```

[Разбор связанной реализации](symbols-0090.md#sym-89366)

<a id="sym-89192"></a>

## dna::WriterImpl::setNeuralNetworkLayerActivationFunction

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 214 · prototype

```
void dna::WriterImpl::setNeuralNetworkLayerActivationFunction(std::uint16_t netIndex,std::uint16_t layerIndex,ActivationFunction function)
```

[Разбор связанной реализации](symbols-0090.md#sym-89367)

<a id="sym-89193"></a>

## dna::WriterImpl::setNeuralNetworkLayerActivationFunctionParameters

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 217 · prototype

```
void dna::WriterImpl::setNeuralNetworkLayerActivationFunctionParameters(std::uint16_t netIndex,std::uint16_t layerIndex,const float * activationFunctionParameters,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89368)

<a id="sym-89194"></a>

## dna::WriterImpl::setNeuralNetworkLayerBiases

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 221 · prototype

```
void dna::WriterImpl::setNeuralNetworkLayerBiases(std::uint16_t netIndex,std::uint16_t layerIndex,const float * biases,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89369)

<a id="sym-89195"></a>

## dna::WriterImpl::setNeuralNetworkLayerWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 225 · prototype

```
void dna::WriterImpl::setNeuralNetworkLayerWeights(std::uint16_t netIndex,std::uint16_t layerIndex,const float * weights,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89370)

<a id="sym-89196"></a>

## dna::WriterImpl::clearRBFPoses

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 231 · prototype

```
void dna::WriterImpl::clearRBFPoses()
```

[Разбор связанной реализации](symbols-0090.md#sym-89371)

Комментарий исходника

```
RBFBehaviorWriter methods
```

<a id="sym-89197"></a>

## dna::WriterImpl::setRBFPoseName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 232 · prototype

```
void dna::WriterImpl::setRBFPoseName(std::uint16_t poseIndex,const char * name)
```

[Разбор связанной реализации](symbols-0090.md#sym-89372)

<a id="sym-89198"></a>

## dna::WriterImpl::setRBFPoseScale

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 233 · prototype

```
void dna::WriterImpl::setRBFPoseScale(std::uint16_t poseIndex,float scale)
```

[Разбор связанной реализации](symbols-0090.md#sym-89373)

<a id="sym-89199"></a>

## dna::WriterImpl::clearRBFPoseControlNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 234 · prototype

```
void dna::WriterImpl::clearRBFPoseControlNames()
```

[Разбор связанной реализации](symbols-0090.md#sym-89374)

<a id="sym-89200"></a>

## dna::WriterImpl::setRBFPoseControlName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 235 · prototype

```
void dna::WriterImpl::setRBFPoseControlName(std::uint16_t poseControlIndex,const char * name)
```

[Разбор связанной реализации](symbols-0090.md#sym-89375)

<a id="sym-89201"></a>

## dna::WriterImpl::setRBFPoseInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 236 · prototype

```
void dna::WriterImpl::setRBFPoseInputControlIndices(std::uint16_t poseIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

[Разбор связанной реализации](symbols-0090.md#sym-89376)

<a id="sym-89202"></a>

## dna::WriterImpl::setRBFPoseOutputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 239 · prototype

```
void dna::WriterImpl::setRBFPoseOutputControlIndices(std::uint16_t poseIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

[Разбор связанной реализации](symbols-0090.md#sym-89377)

<a id="sym-89203"></a>

## dna::WriterImpl::setRBFPoseOutputControlWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 242 · prototype

```
void dna::WriterImpl::setRBFPoseOutputControlWeights(std::uint16_t poseIndex,const float * controlWeights,std::uint16_t controlWeightCount)
```

[Разбор связанной реализации](symbols-0090.md#sym-89378)

<a id="sym-89204"></a>

## dna::WriterImpl::clearRBFSolvers

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 245 · prototype

```
void dna::WriterImpl::clearRBFSolvers()
```

[Разбор связанной реализации](symbols-0090.md#sym-89379)

<a id="sym-89205"></a>

## dna::WriterImpl::clearRBFSolverIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 246 · prototype

```
void dna::WriterImpl::clearRBFSolverIndices()
```

[Разбор связанной реализации](symbols-0090.md#sym-89380)

<a id="sym-89206"></a>

## dna::WriterImpl::setRBFSolverIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 247 · prototype

```
void dna::WriterImpl::setRBFSolverIndices(std::uint16_t index,const std::uint16_t * solverIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89381)

<a id="sym-89207"></a>

## dna::WriterImpl::clearLODRBFSolverMappings

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 248 · prototype

```
void dna::WriterImpl::clearLODRBFSolverMappings()
```

[Разбор связанной реализации](symbols-0090.md#sym-89382)

<a id="sym-89208"></a>

## dna::WriterImpl::setLODRBFSolverMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 249 · prototype

```
void dna::WriterImpl::setLODRBFSolverMapping(std::uint16_t lod,std::uint16_t index)
```

[Разбор связанной реализации](symbols-0090.md#sym-89383)

<a id="sym-89209"></a>

## dna::WriterImpl::setRBFSolverName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 250 · prototype

```
void dna::WriterImpl::setRBFSolverName(std::uint16_t solverIndex,const char * name)
```

[Разбор связанной реализации](symbols-0090.md#sym-89384)

<a id="sym-89210"></a>

## dna::WriterImpl::setRBFSolverRawControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 251 · prototype

```
void dna::WriterImpl::setRBFSolverRawControlIndices(std::uint16_t solverIndex,const std::uint16_t * inputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89385)

<a id="sym-89211"></a>

## dna::WriterImpl::setRBFSolverPoseIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 254 · prototype

```
void dna::WriterImpl::setRBFSolverPoseIndices(std::uint16_t solverIndex,const std::uint16_t * poseIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89386)

<a id="sym-89212"></a>

## dna::WriterImpl::setRBFSolverRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 255 · prototype

```
void dna::WriterImpl::setRBFSolverRawControlValues(std::uint16_t solverIndex,const float * values,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89387)

<a id="sym-89213"></a>

## dna::WriterImpl::setRBFSolverType

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 256 · prototype

```
void dna::WriterImpl::setRBFSolverType(std::uint16_t solverIndex,RBFSolverType type)
```

[Разбор связанной реализации](symbols-0090.md#sym-89388)

<a id="sym-89214"></a>

## dna::WriterImpl::setRBFSolverRadius

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 257 · prototype

```
void dna::WriterImpl::setRBFSolverRadius(std::uint16_t solverIndex,float radius)
```

[Разбор связанной реализации](symbols-0090.md#sym-89389)

<a id="sym-89215"></a>

## dna::WriterImpl::setRBFSolverAutomaticRadius

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 258 · prototype

```
void dna::WriterImpl::setRBFSolverAutomaticRadius(std::uint16_t solverIndex,AutomaticRadius automaticRadius)
```

[Разбор связанной реализации](symbols-0090.md#sym-89390)

<a id="sym-89216"></a>

## dna::WriterImpl::setRBFSolverWeightThreshold

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 259 · prototype

```
void dna::WriterImpl::setRBFSolverWeightThreshold(std::uint16_t solverIndex,float weightThreshold)
```

[Разбор связанной реализации](symbols-0090.md#sym-89391)

<a id="sym-89217"></a>

## dna::WriterImpl::setRBFSolverDistanceMethod

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 260 · prototype

```
void dna::WriterImpl::setRBFSolverDistanceMethod(std::uint16_t solverIndex,RBFDistanceMethod distanceMethod)
```

[Разбор связанной реализации](symbols-0090.md#sym-89392)

<a id="sym-89218"></a>

## dna::WriterImpl::setRBFSolverNormalizeMethod

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 261 · prototype

```
void dna::WriterImpl::setRBFSolverNormalizeMethod(std::uint16_t solverIndex,RBFNormalizeMethod normalizeMethod)
```

[Разбор связанной реализации](symbols-0090.md#sym-89393)

<a id="sym-89219"></a>

## dna::WriterImpl::setRBFSolverFunctionType

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 262 · prototype

```
void dna::WriterImpl::setRBFSolverFunctionType(std::uint16_t solverIndex,RBFFunctionType functionType)
```

[Разбор связанной реализации](symbols-0090.md#sym-89394)

<a id="sym-89220"></a>

## dna::WriterImpl::setRBFSolverTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 263 · prototype

```
void dna::WriterImpl::setRBFSolverTwistAxis(std::uint16_t solverIndex,TwistAxis twistAxis)
```

[Разбор связанной реализации](symbols-0090.md#sym-89395)

<a id="sym-89221"></a>

## dna::WriterImpl::clearJointRepresentations

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 266 · prototype

```
void dna::WriterImpl::clearJointRepresentations()
```

[Разбор связанной реализации](symbols-0090.md#sym-89396)

Комментарий исходника

```
JointBehaviorMetadataWriter
```

<a id="sym-89222"></a>

## dna::WriterImpl::setJointTranslationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 267 · prototype

```
void dna::WriterImpl::setJointTranslationRepresentation(std::uint16_t jointIndex,TranslationRepresentation representation)
```

[Разбор связанной реализации](symbols-0090.md#sym-89397)

<a id="sym-89223"></a>

## dna::WriterImpl::setJointRotationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 268 · prototype

```
void dna::WriterImpl::setJointRotationRepresentation(std::uint16_t jointIndex,RotationRepresentation representation)
```

[Разбор связанной реализации](symbols-0090.md#sym-89398)

<a id="sym-89224"></a>

## dna::WriterImpl::setJointScaleRepresentation

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 269 · prototype

```
void dna::WriterImpl::setJointScaleRepresentation(std::uint16_t jointIndex,ScaleRepresentation representation)
```

[Разбор связанной реализации](symbols-0090.md#sym-89399)

<a id="sym-89225"></a>

## dna::WriterImpl::clearTwists

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 272 · prototype

```
void dna::WriterImpl::clearTwists()
```

[Разбор связанной реализации](symbols-0090.md#sym-89400)

Комментарий исходника

```
TwistSwingBehaviorWriter
```

<a id="sym-89226"></a>

## dna::WriterImpl::deleteTwist

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 273 · prototype

```
void dna::WriterImpl::deleteTwist(std::uint16_t twistIndex)
```

[Разбор связанной реализации](symbols-0090.md#sym-89401)

<a id="sym-89227"></a>

## dna::WriterImpl::setTwistSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 274 · prototype

```
void dna::WriterImpl::setTwistSetupTwistAxis(std::uint16_t twistIndex,TwistAxis twistAxis)
```

[Разбор связанной реализации](symbols-0090.md#sym-89402)

<a id="sym-89228"></a>

## dna::WriterImpl::setTwistInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 275 · prototype

```
void dna::WriterImpl::setTwistInputControlIndices(std::uint16_t twistIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

[Разбор связанной реализации](symbols-0090.md#sym-89403)

<a id="sym-89229"></a>

## dna::WriterImpl::setTwistOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 278 · prototype

```
void dna::WriterImpl::setTwistOutputJointIndices(std::uint16_t twistIndex,const std::uint16_t * jointIndices,std::uint16_t jointIndexCount)
```

[Разбор связанной реализации](symbols-0090.md#sym-89404)

<a id="sym-89230"></a>

## dna::WriterImpl::setTwistBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 281 · prototype

```
void dna::WriterImpl::setTwistBlendWeights(std::uint16_t twistIndex,const float * blendWeights,std::uint16_t blendWeightCount)
```

[Разбор связанной реализации](symbols-0090.md#sym-89405)

<a id="sym-89231"></a>

## dna::WriterImpl::clearSwings

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 282 · prototype

```
void dna::WriterImpl::clearSwings()
```

[Разбор связанной реализации](symbols-0090.md#sym-89406)

<a id="sym-89232"></a>

## dna::WriterImpl::deleteSwing

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 283 · prototype

```
void dna::WriterImpl::deleteSwing(std::uint16_t swingIndex)
```

[Разбор связанной реализации](symbols-0090.md#sym-89407)

<a id="sym-89233"></a>

## dna::WriterImpl::setSwingSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 284 · prototype

```
void dna::WriterImpl::setSwingSetupTwistAxis(std::uint16_t swingIndex,TwistAxis twistAxis)
```

[Разбор связанной реализации](symbols-0090.md#sym-89408)

<a id="sym-89234"></a>

## dna::WriterImpl::setSwingInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 285 · prototype

```
void dna::WriterImpl::setSwingInputControlIndices(std::uint16_t swingIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

[Разбор связанной реализации](symbols-0090.md#sym-89409)

<a id="sym-89235"></a>

## dna::WriterImpl::setSwingOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 288 · prototype

```
void dna::WriterImpl::setSwingOutputJointIndices(std::uint16_t swingIndex,const std::uint16_t * jointIndices,std::uint16_t jointIndexCount)
```

[Разбор связанной реализации](symbols-0090.md#sym-89410)

<a id="sym-89236"></a>

## dna::WriterImpl::setSwingBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 291 · prototype

```
void dna::WriterImpl::setSwingBlendWeights(std::uint16_t swingIndex,const float * blendWeights,std::uint16_t blendWeightCount)
```

[Разбор связанной реализации](symbols-0090.md#sym-89411)

<a id="sym-89237"></a>

## dna::WriterImpl::clearMLExtData

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 294 · prototype

```
void dna::WriterImpl::clearMLExtData()
```

[Разбор связанной реализации](symbols-0090.md#sym-89412)

Комментарий исходника

```
MachineLearnedBehaviorExtWriter methods
```

<a id="sym-89238"></a>

## dna::WriterImpl::clearMLOperationSets

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 295 · prototype

```
void dna::WriterImpl::clearMLOperationSets(std::uint16_t mlTypeIndex)
```

[Разбор связанной реализации](symbols-0090.md#sym-89413)

<a id="sym-89239"></a>

## dna::WriterImpl::clearMLOperations

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 296 · prototype

```
void dna::WriterImpl::clearMLOperations(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex)
```

[Разбор связанной реализации](symbols-0090.md#sym-89414)

<a id="sym-89240"></a>

## dna::WriterImpl::setMLOperationType

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 297 · prototype

```
void dna::WriterImpl::setMLOperationType(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,MachineLearnedBehaviorOperationType operationType)
```

[Разбор связанной реализации](symbols-0090.md#sym-89415)

<a id="sym-89241"></a>

## dna::WriterImpl::setMLOperationParameters

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 301 · prototype

```
void dna::WriterImpl::setMLOperationParameters(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,const std::uint32_t * parameters,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89416)

<a id="sym-89242"></a>

## dna::WriterImpl::setMLOperationDependencyOperationSetIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 306 · prototype

```
void dna::WriterImpl::setMLOperationDependencyOperationSetIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,const std::uint16_t * indices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89417)

<a id="sym-89243"></a>

## dna::WriterImpl::setMLOperationDependencyOperationIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 311 · prototype

```
void dna::WriterImpl::setMLOperationDependencyOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,const std::uint16_t * indices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89418)

<a id="sym-89244"></a>

## dna::WriterImpl::clearMLOperationIndicesAndLODMappings

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 316 · prototype

```
void dna::WriterImpl::clearMLOperationIndicesAndLODMappings()
```

[Разбор связанной реализации](symbols-0090.md#sym-89419)

<a id="sym-89245"></a>

## dna::WriterImpl::clearMLOperationIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 317 · prototype

```
void dna::WriterImpl::clearMLOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex)
```

[Разбор связанной реализации](symbols-0090.md#sym-89420)

<a id="sym-89246"></a>

## dna::WriterImpl::clearLODMLOperationMappings

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 318 · prototype

```
void dna::WriterImpl::clearLODMLOperationMappings(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex)
```

[Разбор связанной реализации](symbols-0090.md#sym-89421)

<a id="sym-89247"></a>

## dna::WriterImpl::setMLOperationIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 319 · prototype

```
void dna::WriterImpl::setMLOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t index,const std::uint16_t * mlOperationIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89422)

<a id="sym-89248"></a>

## dna::WriterImpl::setLODMLOperationMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 324 · prototype

```
void dna::WriterImpl::setLODMLOperationMapping(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t lod,std::uint16_t index)
```

[Разбор связанной реализации](symbols-0090.md#sym-89423)

<a id="sym-89249"></a>

## dna::WriterImpl::setMLJointsParameterKeys

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 328 · prototype

```
void dna::WriterImpl::setMLJointsParameterKeys(const std::uint16_t * parameterKeys,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89424)

<a id="sym-89250"></a>

## dna::WriterImpl::setMLJointsParameterValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 329 · prototype

```
void dna::WriterImpl::setMLJointsParameterValues(const std::uint16_t * parameterValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89425)

<a id="sym-89251"></a>

## dna::WriterImpl::setMLJointsInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 330 · prototype

```
void dna::WriterImpl::setMLJointsInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89426)

<a id="sym-89252"></a>

## dna::WriterImpl::setMLJointsOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 331 · prototype

```
void dna::WriterImpl::setMLJointsOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0090.md#sym-89427)

<a id="sym-89253"></a>

## dna::WriterImpl::WriterImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 339 · function

```
dna::WriterImpl::WriterImpl(MemoryResource * memRes_)
```

AST · строки 339–341

```
339 Инициализирует — : BaseImpl{memRes_}
340 Пустое тело функции.
```

<a id="sym-89254"></a>

## dna::WriterImpl::setFileFormatGeneration

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 352 · function

```
void dna::WriterImpl::setFileFormatGeneration(std::uint16_t generation)
```

Выполняет присваивание dna.version.generation из generation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 352–354

```
353 Записывает в dna.version.generation значение generation
```

<a id="sym-89255"></a>

## dna::WriterImpl::setFileFormatVersion

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 357 · function

```
void dna::WriterImpl::setFileFormatVersion(std::uint16_t version)
```

Выполняет присваивание dna.version.version из version. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 357–359

```
358 Записывает в dna.version.version значение version
```

<a id="sym-89256"></a>

## dna::WriterImpl::setName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 362 · function

```
void dna::WriterImpl::setName(const char * name)
```

Выполняет присваивание dna.descriptor.name из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 362–364

```
363 Записывает в dna.descriptor.name значение name
```

<a id="sym-89257"></a>

## dna::WriterImpl::setArchetype

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 367 · function

```
void dna::WriterImpl::setArchetype(Archetype archetype)
```

AST · строки 367–369

```
368 Записывает в dna.descriptor.archetype значение static_cast<std::uint16_t>(archetype)
```

<a id="sym-89258"></a>

## dna::WriterImpl::setGender

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 372 · function

```
void dna::WriterImpl::setGender(Gender gender)
```

AST · строки 372–374

```
373 Записывает в dna.descriptor.gender значение static_cast<std::uint16_t>(gender)
```

<a id="sym-89259"></a>

## dna::WriterImpl::setAge

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 377 · function

```
void dna::WriterImpl::setAge(std::uint16_t age)
```

Выполняет присваивание dna.descriptor.age из age. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 377–379

```
378 Записывает в dna.descriptor.age значение age
```

<a id="sym-89260"></a>

## dna::WriterImpl::clearMetaData

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 382 · function

```
void dna::WriterImpl::clearMetaData()
```

Передаёт управление dna.descriptor.metadata.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 382–384

```
383 Вызывает dna.descriptor.metadata.clear()
```

<a id="sym-89261"></a>

## dna::WriterImpl::setMetaData

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 387 · function

```
void dna::WriterImpl::setMetaData(const char * key,const char * value)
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

<a id="sym-89262"></a>

## dna::WriterImpl::setMetaData::__anona380b32b0102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 389 · function

```
dna::WriterImpl::setMetaData::__anona380b32b0102(const CharStringPair& kv)
```

Лямбда AST · строки 389–392

```
389 Захват лямбды — [&key]
390 Объявляет — auto& k = std::get<0>(kv);
391 Возвращает (std::strlen(key) == k.size() && std::strncmp(k.data(), key, k.size()) == 0)
```

<a id="sym-89263"></a>

## dna::WriterImpl::setTranslationUnit

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 407 · function

```
void dna::WriterImpl::setTranslationUnit(TranslationUnit unit)
```

AST · строки 407–409

```
408 Записывает в dna.descriptor.translationUnit значение static_cast<std::uint16_t>(unit)
```

<a id="sym-89264"></a>

## dna::WriterImpl::setRotationUnit

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 412 · function

```
void dna::WriterImpl::setRotationUnit(RotationUnit unit)
```

AST · строки 412–414

```
413 Записывает в dna.descriptor.rotationUnit значение static_cast<std::uint16_t>(unit)
```

<a id="sym-89265"></a>

## dna::WriterImpl::setCoordinateSystem

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 417 · function

```
void dna::WriterImpl::setCoordinateSystem(CoordinateSystem system)
```

AST · строки 417–421

```
418 Записывает в dna.descriptor.coordinateSystem.xAxis значение static_cast<std::uint16_t>(system.x)
419 Записывает в dna.descriptor.coordinateSystem.yAxis значение static_cast<std::uint16_t>(system.y)
420 Записывает в dna.descriptor.coordinateSystem.zAxis значение static_cast<std::uint16_t>(system.z)
```

<a id="sym-89266"></a>

## dna::WriterImpl::setRotationSequence

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 424 · function

```
void dna::WriterImpl::setRotationSequence(RotationSequence rotationSequence)
```

Выполняет присваивание dna.descriptorExt.rotationSequence из rotationSequence. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 424–426

```
425 Записывает в dna.descriptorExt.rotationSequence значение rotationSequence
```

<a id="sym-89267"></a>

## dna::WriterImpl::setRotationSign

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 429 · function

```
void dna::WriterImpl::setRotationSign(const RotationSign & rotationSign)
```

Выполняет присваивание dna.descriptorExt.rotationSign из rotationSign. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 429–431

```
430 Записывает в dna.descriptorExt.rotationSign значение rotationSign
```

<a id="sym-89268"></a>

## dna::WriterImpl::setFaceWindingOrder

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 434 · function

```
void dna::WriterImpl::setFaceWindingOrder(FaceWindingOrder faceWindingOrder)
```

Выполняет присваивание dna.descriptorExt.faceWindingOrder из faceWindingOrder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 434–436

```
435 Записывает в dna.descriptorExt.faceWindingOrder значение faceWindingOrder
```

<a id="sym-89269"></a>

## dna::WriterImpl::setLODCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 439 · function

```
void dna::WriterImpl::setLODCount(std::uint16_t lodCount)
```

Выполняет присваивание dna.descriptor.lodCount из lodCount. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 439–441

```
440 Записывает в dna.descriptor.lodCount значение lodCount
```

<a id="sym-89270"></a>

## dna::WriterImpl::setDBMaxLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 444 · function

```
void dna::WriterImpl::setDBMaxLOD(std::uint16_t lod)
```

Выполняет присваивание dna.descriptor.maxLOD из lod. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 444–446

```
445 Записывает в dna.descriptor.maxLOD значение lod
```

<a id="sym-89271"></a>

## dna::WriterImpl::setDBComplexity

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 449 · function

```
void dna::WriterImpl::setDBComplexity(const char * name)
```

Выполняет присваивание dna.descriptor.complexity из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 449–451

```
450 Записывает в dna.descriptor.complexity значение name
```

<a id="sym-89272"></a>

## dna::WriterImpl::setDBName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 454 · function

```
void dna::WriterImpl::setDBName(const char * name)
```

Выполняет присваивание dna.descriptor.dbName из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 454–456

```
455 Записывает в dna.descriptor.dbName значение name
```

<a id="sym-89273"></a>

## dna::WriterImpl::clearGUIControlNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 459 · function

```
void dna::WriterImpl::clearGUIControlNames()
```

Передаёт управление dna.definition.guiControlNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 459–461

```
460 Вызывает dna.definition.guiControlNames.clear()
```

<a id="sym-89274"></a>

## dna::WriterImpl::setGUIControlName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 464 · function

```
void dna::WriterImpl::setGUIControlName(std::uint16_t index,const char * name)
```

Передаёт управление setAt с аргументами dna.definition.guiControlNames, index, name. Сам вызов записан как отдельная инструкция.

AST · строки 464–466

```
465 Вызывает setAt(dna.definition.guiControlNames, index, name)
```

<a id="sym-89275"></a>

## dna::WriterImpl::clearRawControlNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 469 · function

```
void dna::WriterImpl::clearRawControlNames()
```

Передаёт управление dna.definition.rawControlNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 469–471

```
470 Вызывает dna.definition.rawControlNames.clear()
```

<a id="sym-89276"></a>

## dna::WriterImpl::setRawControlName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 474 · function

```
void dna::WriterImpl::setRawControlName(std::uint16_t index,const char * name)
```

Передаёт управление setAt с аргументами dna.definition.rawControlNames, index, name. Сам вызов записан как отдельная инструкция.

AST · строки 474–476

```
475 Вызывает setAt(dna.definition.rawControlNames, index, name)
```

<a id="sym-89277"></a>

## dna::WriterImpl::clearJointNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 479 · function

```
void dna::WriterImpl::clearJointNames()
```

Передаёт управление dna.definition.jointNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 479–481

```
480 Вызывает dna.definition.jointNames.clear()
```

<a id="sym-89278"></a>

## dna::WriterImpl::setJointName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 484 · function

```
void dna::WriterImpl::setJointName(std::uint16_t index,const char * name)
```

Передаёт управление setAt с аргументами dna.definition.jointNames, index, name. Сам вызов записан как отдельная инструкция.

AST · строки 484–486

```
485 Вызывает setAt(dna.definition.jointNames, index, name)
```

<a id="sym-89279"></a>

## dna::WriterImpl::clearJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 489 · function

```
void dna::WriterImpl::clearJointIndices()
```

Передаёт управление dna.definition.lodJointMapping.resetIndices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 489–491

```
490 Вызывает dna.definition.lodJointMapping.resetIndices()
```

<a id="sym-89280"></a>

## dna::WriterImpl::setJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 494 · function

```
void dna::WriterImpl::setJointIndices(std::uint16_t index,const std::uint16_t * jointIndices,std::uint16_t count)
```

AST · строки 494–499

```
497 Вызывает dna.definition.lodJointMapping.clearIndices(index)
498 Вызывает dna.definition.lodJointMapping.addIndices(index, jointIndices, count)
```

<a id="sym-89281"></a>

## dna::WriterImpl::clearLODJointMappings

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 502 · function

```
void dna::WriterImpl::clearLODJointMappings()
```

Передаёт управление dna.definition.lodJointMapping.resetLODs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 502–504

```
503 Вызывает dna.definition.lodJointMapping.resetLODs()
```

<a id="sym-89282"></a>

## dna::WriterImpl::setLODJointMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 507 · function

```
void dna::WriterImpl::setLODJointMapping(std::uint16_t lod,std::uint16_t index)
```

Передаёт управление dna.definition.lodJointMapping.associateLODWithIndices с аргументами lod, index. Сам вызов записан как отдельная инструкция.

AST · строки 507–509

```
508 Вызывает dna.definition.lodJointMapping.associateLODWithIndices(lod, index)
```

<a id="sym-89283"></a>

## dna::WriterImpl::setJointHierarchy

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 512 · function

```
void dna::WriterImpl::setJointHierarchy(const std::uint16_t * jointIndices,std::uint16_t count)
```

Передаёт управление dna.definition.jointHierarchy.assign с аргументами jointIndices, jointIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 512–514

```
513 Вызывает dna.definition.jointHierarchy.assign(jointIndices, jointIndices + count)
```

<a id="sym-89284"></a>

## dna::WriterImpl::clearBlendShapeChannelNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 517 · function

```
void dna::WriterImpl::clearBlendShapeChannelNames()
```

Передаёт управление dna.definition.blendShapeChannelNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 517–519

```
518 Вызывает dna.definition.blendShapeChannelNames.clear()
```

<a id="sym-89285"></a>

## dna::WriterImpl::setBlendShapeChannelName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 522 · function

```
void dna::WriterImpl::setBlendShapeChannelName(std::uint16_t index,const char * name)
```

Передаёт управление setAt с аргументами dna.definition.blendShapeChannelNames, index, name. Сам вызов записан как отдельная инструкция.

AST · строки 522–524

```
523 Вызывает setAt(dna.definition.blendShapeChannelNames, index, name)
```

<a id="sym-89286"></a>

## dna::WriterImpl::clearBlendShapeChannelIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 527 · function

```
void dna::WriterImpl::clearBlendShapeChannelIndices()
```

Передаёт управление dna.definition.lodBlendShapeMapping.resetIndices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 527–529

```
528 Вызывает dna.definition.lodBlendShapeMapping.resetIndices()
```

<a id="sym-89287"></a>

## dna::WriterImpl::setBlendShapeChannelIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 532 · function

```
void dna::WriterImpl::setBlendShapeChannelIndices(std::uint16_t index,const std::uint16_t * blendShapeChannelIndices,std::uint16_t count)
```

AST · строки 532–537

```
535 Вызывает dna.definition.lodBlendShapeMapping.clearIndices(index)
536 Вызывает dna.definition.lodBlendShapeMapping.addIndices(index, blendShapeChannelIndices, count)
```

<a id="sym-89288"></a>

## dna::WriterImpl::clearLODBlendShapeChannelMappings

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 540 · function

```
void dna::WriterImpl::clearLODBlendShapeChannelMappings()
```

Передаёт управление dna.definition.lodBlendShapeMapping.resetLODs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 540–542

```
541 Вызывает dna.definition.lodBlendShapeMapping.resetLODs()
```

<a id="sym-89289"></a>

## dna::WriterImpl::setLODBlendShapeChannelMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 545 · function

```
void dna::WriterImpl::setLODBlendShapeChannelMapping(std::uint16_t lod,std::uint16_t index)
```

Передаёт управление dna.definition.lodBlendShapeMapping.associateLODWithIndices с аргументами lod, index. Сам вызов записан как отдельная инструкция.

AST · строки 545–547

```
546 Вызывает dna.definition.lodBlendShapeMapping.associateLODWithIndices(lod, index)
```

<a id="sym-89290"></a>

## dna::WriterImpl::clearAnimatedMapNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 550 · function

```
void dna::WriterImpl::clearAnimatedMapNames()
```

Передаёт управление dna.definition.animatedMapNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 550–552

```
551 Вызывает dna.definition.animatedMapNames.clear()
```

<a id="sym-89291"></a>

## dna::WriterImpl::setAnimatedMapName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 555 · function

```
void dna::WriterImpl::setAnimatedMapName(std::uint16_t index,const char * name)
```

Передаёт управление setAt с аргументами dna.definition.animatedMapNames, index, name. Сам вызов записан как отдельная инструкция.

AST · строки 555–557

```
556 Вызывает setAt(dna.definition.animatedMapNames, index, name)
```

<a id="sym-89292"></a>

## dna::WriterImpl::clearAnimatedMapIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 560 · function

```
void dna::WriterImpl::clearAnimatedMapIndices()
```

Передаёт управление dna.definition.lodAnimatedMapMapping.resetIndices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 560–562

```
561 Вызывает dna.definition.lodAnimatedMapMapping.resetIndices()
```

<a id="sym-89293"></a>

## dna::WriterImpl::setAnimatedMapIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 565 · function

```
void dna::WriterImpl::setAnimatedMapIndices(std::uint16_t index,const std::uint16_t * animatedMapIndices,std::uint16_t count)
```

AST · строки 565–570

```
568 Вызывает dna.definition.lodAnimatedMapMapping.clearIndices(index)
569 Вызывает dna.definition.lodAnimatedMapMapping.addIndices(index, animatedMapIndices, count)
```

<a id="sym-89294"></a>

## dna::WriterImpl::clearLODAnimatedMapMappings

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 573 · function

```
void dna::WriterImpl::clearLODAnimatedMapMappings()
```

Передаёт управление dna.definition.lodAnimatedMapMapping.resetLODs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 573–575

```
574 Вызывает dna.definition.lodAnimatedMapMapping.resetLODs()
```

<a id="sym-89295"></a>

## dna::WriterImpl::setLODAnimatedMapMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 578 · function

```
void dna::WriterImpl::setLODAnimatedMapMapping(std::uint16_t lod,std::uint16_t index)
```

Передаёт управление dna.definition.lodAnimatedMapMapping.associateLODWithIndices с аргументами lod, index. Сам вызов записан как отдельная инструкция.

AST · строки 578–580

```
579 Вызывает dna.definition.lodAnimatedMapMapping.associateLODWithIndices(lod, index)
```

<a id="sym-89296"></a>

## dna::WriterImpl::clearMeshNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 583 · function

```
void dna::WriterImpl::clearMeshNames()
```

Передаёт управление dna.definition.meshNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 583–585

```
584 Вызывает dna.definition.meshNames.clear()
```

<a id="sym-89297"></a>

## dna::WriterImpl::setMeshName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 588 · function

```
void dna::WriterImpl::setMeshName(std::uint16_t index,const char * name)
```

Передаёт управление setAt с аргументами dna.definition.meshNames, index, name. Сам вызов записан как отдельная инструкция.

AST · строки 588–590

```
589 Вызывает setAt(dna.definition.meshNames, index, name)
```

<a id="sym-89298"></a>

## dna::WriterImpl::clearMeshIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 593 · function

```
void dna::WriterImpl::clearMeshIndices()
```

Передаёт управление dna.definition.lodMeshMapping.resetIndices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 593–595

```
594 Вызывает dna.definition.lodMeshMapping.resetIndices()
```

<a id="sym-89299"></a>

## dna::WriterImpl::setMeshIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 598 · function

```
void dna::WriterImpl::setMeshIndices(std::uint16_t index,const std::uint16_t * meshIndices,std::uint16_t count)
```

AST · строки 598–601

```
599 Вызывает dna.definition.lodMeshMapping.clearIndices(index)
600 Вызывает dna.definition.lodMeshMapping.addIndices(index, meshIndices, count)
```

<a id="sym-89300"></a>

## dna::WriterImpl::clearLODMeshMappings

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 604 · function

```
void dna::WriterImpl::clearLODMeshMappings()
```

Передаёт управление dna.definition.lodMeshMapping.resetLODs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 604–606

```
605 Вызывает dna.definition.lodMeshMapping.resetLODs()
```

<a id="sym-89301"></a>

## dna::WriterImpl::setLODMeshMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 609 · function

```
void dna::WriterImpl::setLODMeshMapping(std::uint16_t lod,std::uint16_t index)
```

Передаёт управление dna.definition.lodMeshMapping.associateLODWithIndices с аргументами lod, index. Сам вызов записан как отдельная инструкция.

AST · строки 609–611

```
610 Вызывает dna.definition.lodMeshMapping.associateLODWithIndices(lod, index)
```

<a id="sym-89302"></a>

## dna::WriterImpl::clearMeshBlendShapeChannelMappings

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 614 · function

```
void dna::WriterImpl::clearMeshBlendShapeChannelMappings()
```

Передаёт управление dna.definition.meshBlendShapeChannelMapping.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 614–616

```
615 Вызывает dna.definition.meshBlendShapeChannelMapping.clear()
```

<a id="sym-89303"></a>

## dna::WriterImpl::setMeshBlendShapeChannelMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 619 · function

```
void dna::WriterImpl::setMeshBlendShapeChannelMapping(std::uint32_t index,std::uint16_t meshIndex,std::uint16_t blendShapeChannelIndex)
```

Передаёт управление dna.definition.meshBlendShapeChannelMapping.set с аргументами index, meshIndex, blendShapeChannelIndex. Сам вызов записан как отдельная инструкция.

AST · строки 619–623

```
622 Вызывает dna.definition.meshBlendShapeChannelMapping.set(index, meshIndex, blendShapeChannelIndex)
```

<a id="sym-89304"></a>

## dna::WriterImpl::setNeutralJointTranslations

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 626 · function

```
void dna::WriterImpl::setNeutralJointTranslations(const Vector3 * translations,std::uint16_t count)
```

Передаёт управление dna.definition.neutralJointTranslations.assign с аргументами translations, translations + count. Сам вызов записан как отдельная инструкция.

AST · строки 626–628

```
627 Вызывает dna.definition.neutralJointTranslations.assign(translations, translations + count)
```

<a id="sym-89305"></a>

## dna::WriterImpl::setNeutralJointRotations

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 631 · function

```
void dna::WriterImpl::setNeutralJointRotations(const Vector3 * rotations,std::uint16_t count)
```

Передаёт управление dna.definition.neutralJointRotations.assign с аргументами rotations, rotations + count. Сам вызов записан как отдельная инструкция.

AST · строки 631–633

```
632 Вызывает dna.definition.neutralJointRotations.assign(rotations, rotations + count)
```

<a id="sym-89306"></a>

## dna::WriterImpl::setGUIToRawInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 636 · function

```
void dna::WriterImpl::setGUIToRawInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

Передаёт управление dna.behavior.controls.conditionals.inputIndices.assign с аргументами inputIndices, inputIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 636–638

```
637 Вызывает dna.behavior.controls.conditionals.inputIndices.assign(inputIndices, inputIndices + count)
```

<a id="sym-89307"></a>

## dna::WriterImpl::setGUIToRawOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 641 · function

```
void dna::WriterImpl::setGUIToRawOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

Передаёт управление dna.behavior.controls.conditionals.outputIndices.assign с аргументами outputIndices, outputIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 641–643

```
642 Вызывает dna.behavior.controls.conditionals.outputIndices.assign(outputIndices, outputIndices + count)
```

<a id="sym-89308"></a>

## dna::WriterImpl::setGUIToRawFromValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 646 · function

```
void dna::WriterImpl::setGUIToRawFromValues(const float * fromValues,std::uint16_t count)
```

Передаёт управление dna.behavior.controls.conditionals.fromValues.assign с аргументами fromValues, fromValues + count. Сам вызов записан как отдельная инструкция.

AST · строки 646–648

```
647 Вызывает dna.behavior.controls.conditionals.fromValues.assign(fromValues, fromValues + count)
```

<a id="sym-89309"></a>

## dna::WriterImpl::setGUIToRawToValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 651 · function

```
void dna::WriterImpl::setGUIToRawToValues(const float * toValues,std::uint16_t count)
```

Передаёт управление dna.behavior.controls.conditionals.toValues.assign с аргументами toValues, toValues + count. Сам вызов записан как отдельная инструкция.

AST · строки 651–653

```
652 Вызывает dna.behavior.controls.conditionals.toValues.assign(toValues, toValues + count)
```

<a id="sym-89310"></a>

## dna::WriterImpl::setGUIToRawSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 656 · function

```
void dna::WriterImpl::setGUIToRawSlopeValues(const float * slopeValues,std::uint16_t count)
```

Передаёт управление dna.behavior.controls.conditionals.slopeValues.assign с аргументами slopeValues, slopeValues + count. Сам вызов записан как отдельная инструкция.

AST · строки 656–658

```
657 Вызывает dna.behavior.controls.conditionals.slopeValues.assign(slopeValues, slopeValues + count)
```

<a id="sym-89311"></a>

## dna::WriterImpl::setGUIToRawCutValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 661 · function

```
void dna::WriterImpl::setGUIToRawCutValues(const float * cutValues,std::uint16_t count)
```

Передаёт управление dna.behavior.controls.conditionals.cutValues.assign с аргументами cutValues, cutValues + count. Сам вызов записан как отдельная инструкция.

AST · строки 661–663

```
662 Вызывает dna.behavior.controls.conditionals.cutValues.assign(cutValues, cutValues + count)
```

<a id="sym-89312"></a>

## dna::WriterImpl::setPSDCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 666 · function

```
void dna::WriterImpl::setPSDCount(std::uint16_t count)
```

Выполняет присваивание dna.behavior.controls.psdCount из count. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 666–668

```
667 Записывает в dna.behavior.controls.psdCount значение count
```

<a id="sym-89313"></a>

## dna::WriterImpl::setPSDRowIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 671 · function

```
void dna::WriterImpl::setPSDRowIndices(const std::uint16_t * rowIndices,std::uint16_t count)
```

Передаёт управление dna.behavior.controls.psds.rows.assign с аргументами rowIndices, rowIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 671–673

```
672 Вызывает dna.behavior.controls.psds.rows.assign(rowIndices, rowIndices + count)
```

<a id="sym-89314"></a>

## dna::WriterImpl::setPSDColumnIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 676 · function

```
void dna::WriterImpl::setPSDColumnIndices(const std::uint16_t * columnIndices,std::uint16_t count)
```

Передаёт управление dna.behavior.controls.psds.columns.assign с аргументами columnIndices, columnIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 676–678

```
677 Вызывает dna.behavior.controls.psds.columns.assign(columnIndices, columnIndices + count)
```

<a id="sym-89315"></a>

## dna::WriterImpl::setPSDValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 681 · function

```
void dna::WriterImpl::setPSDValues(const float * weights,std::uint16_t count)
```

Передаёт управление dna.behavior.controls.psds.values.assign с аргументами weights, weights + count. Сам вызов записан как отдельная инструкция.

AST · строки 681–683

```
682 Вызывает dna.behavior.controls.psds.values.assign(weights, weights + count)
```

<a id="sym-89316"></a>

## dna::WriterImpl::setJointRowCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 686 · function

```
void dna::WriterImpl::setJointRowCount(std::uint16_t rowCount)
```

Выполняет присваивание dna.behavior.joints.rowCount из rowCount. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 686–688

```
687 Записывает в dna.behavior.joints.rowCount значение rowCount
```

<a id="sym-89317"></a>

## dna::WriterImpl::setJointColumnCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 691 · function

```
void dna::WriterImpl::setJointColumnCount(std::uint16_t columnCount)
```

Выполняет присваивание dna.behavior.joints.colCount из columnCount. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 691–693

```
692 Записывает в dna.behavior.joints.colCount значение columnCount
```

<a id="sym-89318"></a>

## dna::WriterImpl::clearJointGroups

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 696 · function

```
void dna::WriterImpl::clearJointGroups()
```

Передаёт управление dna.behavior.joints.jointGroups.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 696–698

```
697 Вызывает dna.behavior.joints.jointGroups.clear()
```

<a id="sym-89319"></a>

## dna::WriterImpl::deleteJointGroup

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 701 · function

```
void dna::WriterImpl::deleteJointGroup(std::uint16_t jointGroupIndex)
```

AST · строки 701–706

```
702 Если (jointGroupIndex < dna.behavior.joints.jointGroups.size())
703   Объявляет — auto it = extd::advanced(dna.behavior.joints.jointGroups.begin(), jointGroupIndex);
704   Вызывает dna.behavior.joints.jointGroups.erase(it)
```

<a id="sym-89320"></a>

## dna::WriterImpl::setJointGroupLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 709 · function

```
void dna::WriterImpl::setJointGroupLODs(std::uint16_t jointGroupIndex,const std::uint16_t * lods,std::uint16_t count)
```

AST · строки 709–714

```
712 Объявляет — auto& jointGroup = getAt(dna.behavior.joints.jointGroups, jointGroupIndex);
713 Вызывает jointGroup.lods.assign(lods, lods + count)
```

<a id="sym-89321"></a>

## dna::WriterImpl::setJointGroupInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 717 · function

```
void dna::WriterImpl::setJointGroupInputIndices(std::uint16_t jointGroupIndex,const std::uint16_t * inputIndices,std::uint16_t count)
```

AST · строки 717–722

```
720 Объявляет — auto& jointGroup = getAt(dna.behavior.joints.jointGroups, jointGroupIndex);
721 Вызывает jointGroup.inputIndices.assign(inputIndices, inputIndices + count)
```

<a id="sym-89322"></a>

## dna::WriterImpl::setJointGroupOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 725 · function

```
void dna::WriterImpl::setJointGroupOutputIndices(std::uint16_t jointGroupIndex,const std::uint16_t * outputIndices,std::uint16_t count)
```

AST · строки 725–730

```
728 Объявляет — auto& jointGroup = getAt(dna.behavior.joints.jointGroups, jointGroupIndex);
729 Вызывает jointGroup.outputIndices.assign(outputIndices, outputIndices + count)
```

<a id="sym-89323"></a>

## dna::WriterImpl::setJointGroupValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 733 · function

```
void dna::WriterImpl::setJointGroupValues(std::uint16_t jointGroupIndex,const float * values,std::uint32_t count)
```

AST · строки 733–738

```
736 Объявляет — auto& jointGroup = getAt(dna.behavior.joints.jointGroups, jointGroupIndex);
737 Вызывает jointGroup.values.assign(values, values + count)
```

<a id="sym-89324"></a>

## dna::WriterImpl::setJointGroupJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 741 · function

```
void dna::WriterImpl::setJointGroupJointIndices(std::uint16_t jointGroupIndex,const std::uint16_t * jointIndices,std::uint16_t count)
```

AST · строки 741–746

```
744 Объявляет — auto& jointGroup = getAt(dna.behavior.joints.jointGroups, jointGroupIndex);
745 Вызывает jointGroup.jointIndices.assign(jointIndices, jointIndices + count)
```

<a id="sym-89325"></a>

## dna::WriterImpl::setBlendShapeChannelLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 749 · function

```
void dna::WriterImpl::setBlendShapeChannelLODs(const std::uint16_t * lods,std::uint16_t count)
```

Передаёт управление dna.behavior.blendShapeChannels.lods.assign с аргументами lods, lods + count. Сам вызов записан как отдельная инструкция.

AST · строки 749–751

```
750 Вызывает dna.behavior.blendShapeChannels.lods.assign(lods, lods + count)
```

<a id="sym-89326"></a>

## dna::WriterImpl::setBlendShapeChannelInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 754 · function

```
void dna::WriterImpl::setBlendShapeChannelInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

Передаёт управление dna.behavior.blendShapeChannels.inputIndices.assign с аргументами inputIndices, inputIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 754–756

```
755 Вызывает dna.behavior.blendShapeChannels.inputIndices.assign(inputIndices, inputIndices + count)
```

<a id="sym-89327"></a>

## dna::WriterImpl::setBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 759 · function

```
void dna::WriterImpl::setBlendShapeChannelOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

Передаёт управление dna.behavior.blendShapeChannels.outputIndices.assign с аргументами outputIndices, outputIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 759–761

```
760 Вызывает dna.behavior.blendShapeChannels.outputIndices.assign(outputIndices, outputIndices + count)
```

<a id="sym-89328"></a>

## dna::WriterImpl::setAnimatedMapLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 764 · function

```
void dna::WriterImpl::setAnimatedMapLODs(const std::uint16_t * lods,std::uint16_t count)
```

Передаёт управление dna.behavior.animatedMaps.lods.assign с аргументами lods, lods + count. Сам вызов записан как отдельная инструкция.

AST · строки 764–766

```
765 Вызывает dna.behavior.animatedMaps.lods.assign(lods, lods + count)
```

<a id="sym-89329"></a>

## dna::WriterImpl::setAnimatedMapInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 769 · function

```
void dna::WriterImpl::setAnimatedMapInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

Передаёт управление dna.behavior.animatedMaps.conditionals.inputIndices.assign с аргументами inputIndices, inputIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 769–771

```
770 Вызывает dna.behavior.animatedMaps.conditionals.inputIndices.assign(inputIndices, inputIndices + count)
```

<a id="sym-89330"></a>

## dna::WriterImpl::setAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 774 · function

```
void dna::WriterImpl::setAnimatedMapOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

Передаёт управление dna.behavior.animatedMaps.conditionals.outputIndices.assign с аргументами outputIndices, outputIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 774–776

```
775 Вызывает dna.behavior.animatedMaps.conditionals.outputIndices.assign(outputIndices, outputIndices + count)
```

<a id="sym-89331"></a>

## dna::WriterImpl::setAnimatedMapFromValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 779 · function

```
void dna::WriterImpl::setAnimatedMapFromValues(const float * fromValues,std::uint16_t count)
```

Передаёт управление dna.behavior.animatedMaps.conditionals.fromValues.assign с аргументами fromValues, fromValues + count. Сам вызов записан как отдельная инструкция.

AST · строки 779–781

```
780 Вызывает dna.behavior.animatedMaps.conditionals.fromValues.assign(fromValues, fromValues + count)
```

<a id="sym-89332"></a>

## dna::WriterImpl::setAnimatedMapToValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 784 · function

```
void dna::WriterImpl::setAnimatedMapToValues(const float * toValues,std::uint16_t count)
```

Передаёт управление dna.behavior.animatedMaps.conditionals.toValues.assign с аргументами toValues, toValues + count. Сам вызов записан как отдельная инструкция.

AST · строки 784–786

```
785 Вызывает dna.behavior.animatedMaps.conditionals.toValues.assign(toValues, toValues + count)
```

<a id="sym-89333"></a>

## dna::WriterImpl::setAnimatedMapSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 789 · function

```
void dna::WriterImpl::setAnimatedMapSlopeValues(const float * slopeValues,std::uint16_t count)
```

Передаёт управление dna.behavior.animatedMaps.conditionals.slopeValues.assign с аргументами slopeValues, slopeValues + count. Сам вызов записан как отдельная инструкция.

AST · строки 789–791

```
790 Вызывает dna.behavior.animatedMaps.conditionals.slopeValues.assign(slopeValues, slopeValues + count)
```

<a id="sym-89334"></a>

## dna::WriterImpl::setAnimatedMapCutValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 794 · function

```
void dna::WriterImpl::setAnimatedMapCutValues(const float * cutValues,std::uint16_t count)
```

Передаёт управление dna.behavior.animatedMaps.conditionals.cutValues.assign с аргументами cutValues, cutValues + count. Сам вызов записан как отдельная инструкция.

AST · строки 794–796

```
795 Вызывает dna.behavior.animatedMaps.conditionals.cutValues.assign(cutValues, cutValues + count)
```

<a id="sym-89335"></a>

## dna::WriterImpl::clearMeshes

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 799 · function

```
void dna::WriterImpl::clearMeshes()
```

Передаёт управление dna.geometry.meshes.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 799–801

```
800 Вызывает dna.geometry.meshes.clear()
```

<a id="sym-89336"></a>

## dna::WriterImpl::deleteMesh

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 804 · function

```
void dna::WriterImpl::deleteMesh(std::uint16_t meshIndex)
```

AST · строки 804–809

```
805 Если (meshIndex < dna.geometry.meshes.size())
806   Объявляет — auto it = extd::advanced(dna.geometry.meshes.begin(), meshIndex);
807   Вызывает dna.geometry.meshes.erase(it)
```

<a id="sym-89337"></a>

## dna::WriterImpl::setVertexPositions

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 812 · function

```
void dna::WriterImpl::setVertexPositions(std::uint16_t meshIndex,const Position * positions,std::uint32_t count)
```

AST · строки 812–815

```
813 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
814 Вызывает mesh.positions.assign(positions, positions + count)
```

<a id="sym-89338"></a>

## dna::WriterImpl::setVertexTextureCoordinates

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 818 · function

```
void dna::WriterImpl::setVertexTextureCoordinates(std::uint16_t meshIndex,const TextureCoordinate * textureCoordinates,std::uint32_t count)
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

<a id="sym-89339"></a>

## dna::WriterImpl::setVertexNormals

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 833 · function

```
void dna::WriterImpl::setVertexNormals(std::uint16_t meshIndex,const Normal * normals,std::uint32_t count)
```

AST · строки 833–836

```
834 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
835 Вызывает mesh.normals.assign(normals, normals + count)
```

<a id="sym-89340"></a>

## dna::WriterImpl::setVertexLayouts

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 839 · function

```
void dna::WriterImpl::setVertexLayouts(std::uint16_t meshIndex,const VertexLayout * layouts,std::uint32_t count)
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

<a id="sym-89341"></a>

## dna::WriterImpl::clearFaceVertexLayoutIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 854 · function

```
void dna::WriterImpl::clearFaceVertexLayoutIndices(std::uint16_t meshIndex)
```

AST · строки 854–858

```
855 Если (meshIndex < dna.geometry.meshes.size())
856   Вызывает dna.geometry.meshes[meshIndex].faces.clear()
```

<a id="sym-89342"></a>

## dna::WriterImpl::setFaceVertexLayoutIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 861 · function

```
void dna::WriterImpl::setFaceVertexLayoutIndices(std::uint16_t meshIndex,std::uint32_t faceIndex,const std::uint32_t * layoutIndices,std::uint32_t count)
```

AST · строки 861–868

```
865 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
866 Объявляет — auto& face = getAt(mesh.faces, faceIndex);
867 Вызывает face.layoutIndices.assign(layoutIndices, layoutIndices + count)
```

<a id="sym-89343"></a>

## dna::WriterImpl::setMaximumInfluencePerVertex

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 871 · function

```
void dna::WriterImpl::setMaximumInfluencePerVertex(std::uint16_t meshIndex,std::uint16_t maxInfluenceCount)
```

AST · строки 871–874

```
872 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
873 Записывает в mesh.maximumInfluencePerVertex значение maxInfluenceCount
```

<a id="sym-89344"></a>

## dna::WriterImpl::clearSkinWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 877 · function

```
void dna::WriterImpl::clearSkinWeights(std::uint16_t meshIndex)
```

AST · строки 877–881

```
878 Если (meshIndex < dna.geometry.meshes.size())
879   Вызывает dna.geometry.meshes[meshIndex].skinWeights.clear()
```

<a id="sym-89345"></a>

## dna::WriterImpl::setSkinWeightsValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 884 · function

```
void dna::WriterImpl::setSkinWeightsValues(std::uint16_t meshIndex,std::uint32_t vertexIndex,const float * weights,std::uint16_t count)
```

AST · строки 884–891

```
888 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
889 Объявляет — auto& vertexSkinWeights = getAt(mesh.skinWeights, vertexIndex);
890 Вызывает vertexSkinWeights.weights.assign(weights, weights + count)
```

<a id="sym-89346"></a>

## dna::WriterImpl::setSkinWeightsJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 894 · function

```
void dna::WriterImpl::setSkinWeightsJointIndices(std::uint16_t meshIndex,std::uint32_t vertexIndex,const std::uint16_t * jointIndices,std::uint16_t count)
```

AST · строки 894–901

```
898 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
899 Объявляет — auto& vertexSkinWeights = getAt(mesh.skinWeights, vertexIndex);
900 Вызывает vertexSkinWeights.jointIndices.assign(jointIndices, jointIndices + count)
```

<a id="sym-89347"></a>

## dna::WriterImpl::clearBlendShapeTargets

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 904 · function

```
void dna::WriterImpl::clearBlendShapeTargets(std::uint16_t meshIndex)
```

AST · строки 904–908

```
905 Если (meshIndex < dna.geometry.meshes.size())
906   Вызывает dna.geometry.meshes[meshIndex].blendShapeTargets.clear()
```

<a id="sym-89348"></a>

## dna::WriterImpl::setBlendShapeChannelIndex

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 911 · function

```
void dna::WriterImpl::setBlendShapeChannelIndex(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,std::uint16_t blendShapeChannelIndex)
```

AST · строки 911–917

```
914 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
915 Объявляет — auto& blendShapeTarget = getAt(mesh.blendShapeTargets, blendShapeTargetIndex);
916 Записывает в blendShapeTarget.blendShapeChannelIndex значение blendShapeChannelIndex
```

<a id="sym-89349"></a>

## dna::WriterImpl::setBlendShapeTargetDeltas

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 920 · function

```
void dna::WriterImpl::setBlendShapeTargetDeltas(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,const Delta * deltas,std::uint32_t count)
```

AST · строки 920–927

```
924 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
925 Объявляет — auto& blendShapeTarget = getAt(mesh.blendShapeTargets, blendShapeTargetIndex);
926 Вызывает blendShapeTarget.deltas.assign(deltas, deltas + count)
```

<a id="sym-89350"></a>

## dna::WriterImpl::setBlendShapeTargetVertexIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 930 · function

```
void dna::WriterImpl::setBlendShapeTargetVertexIndices(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,const std::uint32_t * vertexIndices,std::uint32_t count)
```

AST · строки 930–937

```
934 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
935 Объявляет — auto& blendShapeTarget = getAt(mesh.blendShapeTargets, blendShapeTargetIndex);
936 Вызывает blendShapeTarget.vertexIndices.assign(vertexIndices, vertexIndices + count)
```

<a id="sym-89351"></a>

## dna::WriterImpl::clearMLControlNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 940 · function

```
void dna::WriterImpl::clearMLControlNames()
```

Передаёт управление dna.machineLearnedBehavior.mlControlNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 940–942

```
941 Вызывает dna.machineLearnedBehavior.mlControlNames.clear()
```

<a id="sym-89352"></a>

## dna::WriterImpl::setMLControlName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 945 · function

```
void dna::WriterImpl::setMLControlName(std::uint16_t index,const char * name)
```

Передаёт управление setAt с аргументами dna.machineLearnedBehavior.mlControlNames, index, name. Сам вызов записан как отдельная инструкция.

AST · строки 945–947

```
946 Вызывает setAt(dna.machineLearnedBehavior.mlControlNames, index, name)
```

<a id="sym-89353"></a>

## dna::WriterImpl::clearNeuralNetworks

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 950 · function

```
void dna::WriterImpl::clearNeuralNetworks()
```

Передаёт управление dna.machineLearnedBehavior.neuralNetworks.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 950–952

```
951 Вызывает dna.machineLearnedBehavior.neuralNetworks.clear()
```

<a id="sym-89354"></a>

## dna::WriterImpl::clearNeuralNetworkIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 955 · function

```
void dna::WriterImpl::clearNeuralNetworkIndices()
```

Передаёт управление dna.machineLearnedBehavior.lodNeuralNetworkMapping.resetIndices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 955–957

```
956 Вызывает dna.machineLearnedBehavior.lodNeuralNetworkMapping.resetIndices()
```

<a id="sym-89355"></a>

## dna::WriterImpl::setNeuralNetworkIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 960 · function

```
void dna::WriterImpl::setNeuralNetworkIndices(std::uint16_t index,const std::uint16_t * netIndices,std::uint16_t count)
```

AST · строки 960–965

```
963 Вызывает dna.machineLearnedBehavior.lodNeuralNetworkMapping.clearIndices(index)
964 Вызывает dna.machineLearnedBehavior.lodNeuralNetworkMapping.addIndices(index, netIndices, count)
```

<a id="sym-89356"></a>

## dna::WriterImpl::clearLODNeuralNetworkMappings

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 968 · function

```
void dna::WriterImpl::clearLODNeuralNetworkMappings()
```

Передаёт управление dna.machineLearnedBehavior.lodNeuralNetworkMapping.resetLODs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 968–970

```
969 Вызывает dna.machineLearnedBehavior.lodNeuralNetworkMapping.resetLODs()
```

<a id="sym-89357"></a>

## dna::WriterImpl::setLODNeuralNetworkMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 973 · function

```
void dna::WriterImpl::setLODNeuralNetworkMapping(std::uint16_t lod,std::uint16_t index)
```

Передаёт управление dna.machineLearnedBehavior.lodNeuralNetworkMapping.associateLODWithIndices с аргументами lod, index. Сам вызов записан как отдельная инструкция.

AST · строки 973–975

```
974 Вызывает dna.machineLearnedBehavior.lodNeuralNetworkMapping.associateLODWithIndices(lod, index)
```

<a id="sym-89358"></a>

## dna::WriterImpl::clearMeshRegionNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 978 · function

```
void dna::WriterImpl::clearMeshRegionNames()
```

Передаёт управление dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 978–980

```
979 Вызывает dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames.clear()
```

<a id="sym-89359"></a>

## dna::WriterImpl::clearMeshRegionNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 983 · function

```
void dna::WriterImpl::clearMeshRegionNames(std::uint16_t meshIndex)
```

AST · строки 983–987

```
984 Если (meshIndex < dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames.size())
985   Вызывает dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames[meshIndex].clear()
```

<a id="sym-89360"></a>

## dna::WriterImpl::setMeshRegionName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 990 · function

```
void dna::WriterImpl::setMeshRegionName(std::uint16_t meshIndex,std::uint16_t regionIndex,const char * name)
```

AST · строки 990–993

```
991 Объявляет — auto& meshRegionNames = getAt(dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames, meshIndex);
992 Вызывает setAt(meshRegionNames, regionIndex, name)
```

<a id="sym-89361"></a>

## dna::WriterImpl::clearNeuralNetworkIndicesPerMeshRegion

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 996 · function

```
void dna::WriterImpl::clearNeuralNetworkIndicesPerMeshRegion()
```

Передаёт управление dna.machineLearnedBehavior.neuralNetworkToMeshRegion.indices.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 996–998

```
997 Вызывает dna.machineLearnedBehavior.neuralNetworkToMeshRegion.indices.clear()
```

<a id="sym-89362"></a>

## dna::WriterImpl::setNeuralNetworkIndicesForMeshRegion

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1001 · function

```
void dna::WriterImpl::setNeuralNetworkIndicesForMeshRegion(std::uint16_t meshIndex,std::uint16_t regionIndex,const std::uint16_t * netIndices,std::uint16_t count)
```

AST · строки 1001–1008

```
1005 Объявляет — auto& neuralNetworkToMeshRegionIndices = getAt(dna.machineLearnedBehavior.neuralNetworkToMeshRegion.indices, meshIndex);
1006 Объявляет — auto& region = getAt(neuralNetworkToMeshRegionIndices, regionIndex);
1007 Вызывает region.assign(netIndices, netIndices + count)
```

<a id="sym-89363"></a>

## dna::WriterImpl::deleteNeuralNetwork

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1011 · function

```
void dna::WriterImpl::deleteNeuralNetwork(std::uint16_t netIndex)
```

AST · строки 1011–1016

```
1012 Если (netIndex < dna.machineLearnedBehavior.neuralNetworks.size())
1013   Объявляет — auto it = extd::advanced(dna.machineLearnedBehavior.neuralNetworks.begin(), netIndex);
1014   Вызывает dna.machineLearnedBehavior.neuralNetworks.erase(it)
```

<a id="sym-89364"></a>

## dna::WriterImpl::setNeuralNetworkInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1019 · function

```
void dna::WriterImpl::setNeuralNetworkInputIndices(std::uint16_t netIndex,const std::uint16_t * inputIndices,std::uint16_t count)
```

AST · строки 1019–1024

```
1022 Объявляет — auto& neuralNet = getAt(dna.machineLearnedBehavior.neuralNetworks, netIndex);
1023 Вызывает neuralNet.inputIndices.assign(inputIndices, inputIndices + count)
```

<a id="sym-89365"></a>

## dna::WriterImpl::setNeuralNetworkOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1027 · function

```
void dna::WriterImpl::setNeuralNetworkOutputIndices(std::uint16_t netIndex,const std::uint16_t * outputIndices,std::uint16_t count)
```

AST · строки 1027–1032

```
1030 Объявляет — auto& neuralNet = getAt(dna.machineLearnedBehavior.neuralNetworks, netIndex);
1031 Вызывает neuralNet.outputIndices.assign(outputIndices, outputIndices + count)
```

<a id="sym-89366"></a>

## dna::WriterImpl::clearNeuralNetworkLayers

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1035 · function

```
void dna::WriterImpl::clearNeuralNetworkLayers(std::uint16_t netIndex)
```

AST · строки 1035–1038

```
1036 Объявляет — auto& neuralNet = getAt(dna.machineLearnedBehavior.neuralNetworks, netIndex);
1037 Вызывает neuralNet.layers.clear()
```

<a id="sym-89367"></a>

## dna::WriterImpl::setNeuralNetworkLayerActivationFunction

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1041 · function

```
void dna::WriterImpl::setNeuralNetworkLayerActivationFunction(std::uint16_t netIndex,std::uint16_t layerIndex,ActivationFunction function)
```

AST · строки 1041–1047

```
1044 Объявляет — auto& neuralNet = getAt(dna.machineLearnedBehavior.neuralNetworks, netIndex);
1045 Объявляет — auto& layer = getAt(neuralNet.layers, layerIndex);
1046 Записывает в layer.activationFunction.functionId значение static_cast<std::uint16_t>(function)
```

<a id="sym-89368"></a>

## dna::WriterImpl::setNeuralNetworkLayerActivationFunctionParameters

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1050 · function

```
void dna::WriterImpl::setNeuralNetworkLayerActivationFunctionParameters(std::uint16_t netIndex,std::uint16_t layerIndex,const float * activationFunctionParameters,std::uint16_t count)
```

AST · строки 1050–1057

```
1054 Объявляет — auto& neuralNet = getAt(dna.machineLearnedBehavior.neuralNetworks, netIndex);
1055 Объявляет — auto& layer = getAt(neuralNet.layers, layerIndex);
1056 Вызывает layer.activationFunction.parameters.assign(activationFunctionParameters, activationFunctionParameters + count)
```

<a id="sym-89369"></a>

## dna::WriterImpl::setNeuralNetworkLayerBiases

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1060 · function

```
void dna::WriterImpl::setNeuralNetworkLayerBiases(std::uint16_t netIndex,std::uint16_t layerIndex,const float * biases,std::uint32_t count)
```

AST · строки 1060–1067

```
1064 Объявляет — auto& neuralNet = getAt(dna.machineLearnedBehavior.neuralNetworks, netIndex);
1065 Объявляет — auto& layer = getAt(neuralNet.layers, layerIndex);
1066 Вызывает layer.biases.assign(biases, biases + count)
```

<a id="sym-89370"></a>

## dna::WriterImpl::setNeuralNetworkLayerWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1070 · function

```
void dna::WriterImpl::setNeuralNetworkLayerWeights(std::uint16_t netIndex,std::uint16_t layerIndex,const float * weights,std::uint32_t count)
```

AST · строки 1070–1077

```
1074 Объявляет — auto& neuralNet = getAt(dna.machineLearnedBehavior.neuralNetworks, netIndex);
1075 Объявляет — auto& layer = getAt(neuralNet.layers, layerIndex);
1076 Вызывает layer.weights.assign(weights, weights + count)
```

<a id="sym-89371"></a>

## dna::WriterImpl::clearRBFPoses

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1080 · function

```
void dna::WriterImpl::clearRBFPoses()
```

AST · строки 1080–1083

```
1081 Вызывает dna.rbfBehavior.poses.clear()
1082 Вызывает dna.rbfBehaviorExt.poses.clear()
```

<a id="sym-89372"></a>

## dna::WriterImpl::setRBFPoseName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1086 · function

```
void dna::WriterImpl::setRBFPoseName(std::uint16_t poseIndex,const char * name)
```

AST · строки 1086–1089

```
1087 Объявляет — auto& pose = getAt(dna.rbfBehavior.poses, poseIndex);
1088 Записывает в pose.name значение name
```

<a id="sym-89373"></a>

## dna::WriterImpl::setRBFPoseScale

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1092 · function

```
void dna::WriterImpl::setRBFPoseScale(std::uint16_t poseIndex,float scale)
```

AST · строки 1092–1095

```
1093 Объявляет — auto& pose = getAt(dna.rbfBehavior.poses, poseIndex);
1094 Записывает в pose.scale значение scale
```

<a id="sym-89374"></a>

## dna::WriterImpl::clearRBFPoseControlNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1098 · function

```
void dna::WriterImpl::clearRBFPoseControlNames()
```

Передаёт управление dna.rbfBehaviorExt.poseControlNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1098–1100

```
1099 Вызывает dna.rbfBehaviorExt.poseControlNames.clear()
```

<a id="sym-89375"></a>

## dna::WriterImpl::setRBFPoseControlName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1103 · function

```
void dna::WriterImpl::setRBFPoseControlName(std::uint16_t poseControlIndex,const char * name)
```

Передаёт управление setAt с аргументами dna.rbfBehaviorExt.poseControlNames, poseControlIndex, name. Сам вызов записан как отдельная инструкция.

AST · строки 1103–1105

```
1104 Вызывает setAt(dna.rbfBehaviorExt.poseControlNames, poseControlIndex, name)
```

<a id="sym-89376"></a>

## dna::WriterImpl::setRBFPoseInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1108 · function

```
void dna::WriterImpl::setRBFPoseInputControlIndices(std::uint16_t poseIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

AST · строки 1108–1113

```
1111 Объявляет — auto& pose = getAt(dna.rbfBehaviorExt.poses, poseIndex);
1112 Вызывает pose.inputControlIndices.assign(controlIndices, controlIndices + controlIndexCount)
```

<a id="sym-89377"></a>

## dna::WriterImpl::setRBFPoseOutputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1116 · function

```
void dna::WriterImpl::setRBFPoseOutputControlIndices(std::uint16_t poseIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

AST · строки 1116–1121

```
1119 Объявляет — auto& pose = getAt(dna.rbfBehaviorExt.poses, poseIndex);
1120 Вызывает pose.outputControlIndices.assign(controlIndices, controlIndices + controlIndexCount)
```

<a id="sym-89378"></a>

## dna::WriterImpl::setRBFPoseOutputControlWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1124 · function

```
void dna::WriterImpl::setRBFPoseOutputControlWeights(std::uint16_t poseIndex,const float * controlWeights,std::uint16_t controlWeightCount)
```

AST · строки 1124–1129

```
1127 Объявляет — auto& pose = getAt(dna.rbfBehaviorExt.poses, poseIndex);
1128 Вызывает pose.outputControlWeights.assign(controlWeights, controlWeights + controlWeightCount)
```

<a id="sym-89379"></a>

## dna::WriterImpl::clearRBFSolvers

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1132 · function

```
void dna::WriterImpl::clearRBFSolvers()
```

Передаёт управление dna.rbfBehavior.solvers.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1132–1134

```
1133 Вызывает dna.rbfBehavior.solvers.clear()
```

<a id="sym-89380"></a>

## dna::WriterImpl::clearRBFSolverIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1137 · function

```
void dna::WriterImpl::clearRBFSolverIndices()
```

Передаёт управление dna.rbfBehavior.lodSolverMapping.resetIndices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1137–1139

```
1138 Вызывает dna.rbfBehavior.lodSolverMapping.resetIndices()
```

<a id="sym-89381"></a>

## dna::WriterImpl::setRBFSolverIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1142 · function

```
void dna::WriterImpl::setRBFSolverIndices(std::uint16_t index,const std::uint16_t * solverIndices,std::uint16_t count)
```

AST · строки 1142–1147

```
1145 Вызывает dna.rbfBehavior.lodSolverMapping.clearIndices(index)
1146 Вызывает dna.rbfBehavior.lodSolverMapping.addIndices(index, solverIndices, count)
```

<a id="sym-89382"></a>

## dna::WriterImpl::clearLODRBFSolverMappings

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1150 · function

```
void dna::WriterImpl::clearLODRBFSolverMappings()
```

Передаёт управление dna.rbfBehavior.lodSolverMapping.resetLODs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1150–1152

```
1151 Вызывает dna.rbfBehavior.lodSolverMapping.resetLODs()
```

<a id="sym-89383"></a>

## dna::WriterImpl::setLODRBFSolverMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1155 · function

```
void dna::WriterImpl::setLODRBFSolverMapping(std::uint16_t lod,std::uint16_t index)
```

Передаёт управление dna.rbfBehavior.lodSolverMapping.associateLODWithIndices с аргументами lod, index. Сам вызов записан как отдельная инструкция.

AST · строки 1155–1157

```
1156 Вызывает dna.rbfBehavior.lodSolverMapping.associateLODWithIndices(lod, index)
```

<a id="sym-89384"></a>

## dna::WriterImpl::setRBFSolverName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1160 · function

```
void dna::WriterImpl::setRBFSolverName(std::uint16_t solverIndex,const char * name)
```

AST · строки 1160–1163

```
1161 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1162 Записывает в solver.name значение name
```

<a id="sym-89385"></a>

## dna::WriterImpl::setRBFSolverRawControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1166 · function

```
void dna::WriterImpl::setRBFSolverRawControlIndices(std::uint16_t solverIndex,const std::uint16_t * rawControlIndices,std::uint16_t count)
```

AST · строки 1166–1171

```
1169 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1170 Вызывает solver.rawControlIndices.assign(rawControlIndices, rawControlIndices + count)
```

<a id="sym-89386"></a>

## dna::WriterImpl::setRBFSolverPoseIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1174 · function

```
void dna::WriterImpl::setRBFSolverPoseIndices(std::uint16_t solverIndex,const std::uint16_t * poseIndices,std::uint16_t count)
```

AST · строки 1174–1179

```
1177 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1178 Вызывает solver.poseIndices.assign(poseIndices, poseIndices + count)
```

<a id="sym-89387"></a>

## dna::WriterImpl::setRBFSolverRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1182 · function

```
void dna::WriterImpl::setRBFSolverRawControlValues(std::uint16_t solverIndex,const float * values,std::uint16_t count)
```

AST · строки 1182–1187

```
1185 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1186 Вызывает solver.rawControlValues.assign(values, values + count)
```

<a id="sym-89388"></a>

## dna::WriterImpl::setRBFSolverType

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1190 · function

```
void dna::WriterImpl::setRBFSolverType(std::uint16_t solverIndex,RBFSolverType type)
```

AST · строки 1190–1193

```
1191 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1192 Записывает в solver.solverType значение static_cast<std::uint16_t>(type)
```

<a id="sym-89389"></a>

## dna::WriterImpl::setRBFSolverRadius

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1196 · function

```
void dna::WriterImpl::setRBFSolverRadius(std::uint16_t solverIndex,float radius)
```

AST · строки 1196–1199

```
1197 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1198 Записывает в solver.radius значение radius
```

<a id="sym-89390"></a>

## dna::WriterImpl::setRBFSolverAutomaticRadius

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1202 · function

```
void dna::WriterImpl::setRBFSolverAutomaticRadius(std::uint16_t solverIndex,AutomaticRadius automaticRadius)
```

AST · строки 1202–1205

```
1203 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1204 Записывает в solver.automaticRadius значение static_cast<std::uint16_t>(automaticRadius)
```

<a id="sym-89391"></a>

## dna::WriterImpl::setRBFSolverWeightThreshold

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1208 · function

```
void dna::WriterImpl::setRBFSolverWeightThreshold(std::uint16_t solverIndex,float weightThreshold)
```

AST · строки 1208–1211

```
1209 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1210 Записывает в solver.weightThreshold значение weightThreshold
```

<a id="sym-89392"></a>

## dna::WriterImpl::setRBFSolverDistanceMethod

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1214 · function

```
void dna::WriterImpl::setRBFSolverDistanceMethod(std::uint16_t solverIndex,RBFDistanceMethod distanceMethod)
```

AST · строки 1214–1217

```
1215 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1216 Записывает в solver.distanceMethod значение static_cast<std::uint16_t>(distanceMethod)
```

<a id="sym-89393"></a>

## dna::WriterImpl::setRBFSolverNormalizeMethod

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1220 · function

```
void dna::WriterImpl::setRBFSolverNormalizeMethod(std::uint16_t solverIndex,RBFNormalizeMethod normalizeMethod)
```

AST · строки 1220–1223

```
1221 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1222 Записывает в solver.normalizeMethod значение static_cast<std::uint16_t>(normalizeMethod)
```

<a id="sym-89394"></a>

## dna::WriterImpl::setRBFSolverFunctionType

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1226 · function

```
void dna::WriterImpl::setRBFSolverFunctionType(std::uint16_t solverIndex,RBFFunctionType functionType)
```

AST · строки 1226–1229

```
1227 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1228 Записывает в solver.functionType значение static_cast<std::uint16_t>(functionType)
```

<a id="sym-89395"></a>

## dna::WriterImpl::setRBFSolverTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1232 · function

```
void dna::WriterImpl::setRBFSolverTwistAxis(std::uint16_t solverIndex,TwistAxis twistAxis)
```

AST · строки 1232–1235

```
1233 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1234 Записывает в solver.twistAxis значение static_cast<std::uint16_t>(twistAxis)
```

<a id="sym-89396"></a>

## dna::WriterImpl::clearJointRepresentations

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1238 · function

```
void dna::WriterImpl::clearJointRepresentations()
```

Передаёт управление dna.jointBehaviorMetadata.jointRepresentations.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1238–1240

```
1239 Вызывает dna.jointBehaviorMetadata.jointRepresentations.clear()
```

<a id="sym-89397"></a>

## dna::WriterImpl::setJointTranslationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1243 · function

```
void dna::WriterImpl::setJointTranslationRepresentation(std::uint16_t jointIndex,TranslationRepresentation representation)
```

AST · строки 1243–1247

```
1245 Объявляет — auto& jointRepresentation = getAt(dna.jointBehaviorMetadata.jointRepresentations, jointIndex);
1246 Записывает в jointRepresentation.translation значение static_cast<std::uint16_t>(representation)
```

<a id="sym-89398"></a>

## dna::WriterImpl::setJointRotationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1250 · function

```
void dna::WriterImpl::setJointRotationRepresentation(std::uint16_t jointIndex,RotationRepresentation representation)
```

AST · строки 1250–1254

```
1252 Объявляет — auto& jointRepresentation = getAt(dna.jointBehaviorMetadata.jointRepresentations, jointIndex);
1253 Записывает в jointRepresentation.rotation значение static_cast<std::uint16_t>(representation)
```

<a id="sym-89399"></a>

## dna::WriterImpl::setJointScaleRepresentation

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1257 · function

```
void dna::WriterImpl::setJointScaleRepresentation(std::uint16_t jointIndex,ScaleRepresentation representation)
```

AST · строки 1257–1260

```
1258 Объявляет — auto& jointRepresentation = getAt(dna.jointBehaviorMetadata.jointRepresentations, jointIndex);
1259 Записывает в jointRepresentation.scale значение static_cast<std::uint16_t>(representation)
```

<a id="sym-89400"></a>

## dna::WriterImpl::clearTwists

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1263 · function

```
void dna::WriterImpl::clearTwists()
```

Передаёт управление dna.twistSwingBehavior.twists.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1263–1265

```
1264 Вызывает dna.twistSwingBehavior.twists.clear()
```

<a id="sym-89401"></a>

## dna::WriterImpl::deleteTwist

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1268 · function

```
void dna::WriterImpl::deleteTwist(std::uint16_t twistIndex)
```

AST · строки 1268–1273

```
1269 Если (twistIndex < dna.twistSwingBehavior.twists.size())
1270   Объявляет — auto it = extd::advanced(dna.twistSwingBehavior.twists.begin(), twistIndex);
1271   Вызывает dna.twistSwingBehavior.twists.erase(it)
```

<a id="sym-89402"></a>

## dna::WriterImpl::setTwistSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1276 · function

```
void dna::WriterImpl::setTwistSetupTwistAxis(std::uint16_t twistIndex,TwistAxis twistAxis)
```

AST · строки 1276–1279

```
1277 Объявляет — auto& twist = getAt(dna.twistSwingBehavior.twists, twistIndex);
1278 Записывает в twist.twistAxis значение static_cast<std::uint16_t>(twistAxis)
```

<a id="sym-89403"></a>

## dna::WriterImpl::setTwistInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1282 · function

```
void dna::WriterImpl::setTwistInputControlIndices(std::uint16_t twistIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

AST · строки 1282–1287

```
1285 Объявляет — auto& twist = getAt(dna.twistSwingBehavior.twists, twistIndex);
1286 Вызывает twist.twistInputControlIndices.assign(controlIndices, controlIndices + controlIndexCount)
```

<a id="sym-89404"></a>

## dna::WriterImpl::setTwistOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1290 · function

```
void dna::WriterImpl::setTwistOutputJointIndices(std::uint16_t twistIndex,const std::uint16_t * jointIndices,std::uint16_t jointIndexCount)
```

AST · строки 1290–1295

```
1293 Объявляет — auto& twist = getAt(dna.twistSwingBehavior.twists, twistIndex);
1294 Вызывает twist.twistOutputJointIndices.assign(jointIndices, jointIndices + jointIndexCount)
```

<a id="sym-89405"></a>

## dna::WriterImpl::setTwistBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1298 · function

```
void dna::WriterImpl::setTwistBlendWeights(std::uint16_t twistIndex,const float * blendWeights,std::uint16_t blendWeightCount)
```

AST · строки 1298–1303

```
1301 Объявляет — auto& twist = getAt(dna.twistSwingBehavior.twists, twistIndex);
1302 Вызывает twist.twistBlendWeights.assign(blendWeights, blendWeights + blendWeightCount)
```

<a id="sym-89406"></a>

## dna::WriterImpl::clearSwings

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1306 · function

```
void dna::WriterImpl::clearSwings()
```

Передаёт управление dna.twistSwingBehavior.swings.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1306–1308

```
1307 Вызывает dna.twistSwingBehavior.swings.clear()
```

<a id="sym-89407"></a>

## dna::WriterImpl::deleteSwing

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1311 · function

```
void dna::WriterImpl::deleteSwing(std::uint16_t swingIndex)
```

AST · строки 1311–1316

```
1312 Если (swingIndex < dna.twistSwingBehavior.swings.size())
1313   Объявляет — auto it = extd::advanced(dna.twistSwingBehavior.swings.begin(), swingIndex);
1314   Вызывает dna.twistSwingBehavior.swings.erase(it)
```

<a id="sym-89408"></a>

## dna::WriterImpl::setSwingSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1319 · function

```
void dna::WriterImpl::setSwingSetupTwistAxis(std::uint16_t swingIndex,TwistAxis twistAxis)
```

AST · строки 1319–1322

```
1320 Объявляет — auto& swing = getAt(dna.twistSwingBehavior.swings, swingIndex);
1321 Записывает в swing.twistAxis значение static_cast<std::uint16_t>(twistAxis)
```

<a id="sym-89409"></a>

## dna::WriterImpl::setSwingInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1325 · function

```
void dna::WriterImpl::setSwingInputControlIndices(std::uint16_t swingIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

AST · строки 1325–1330

```
1328 Объявляет — auto& swing = getAt(dna.twistSwingBehavior.swings, swingIndex);
1329 Вызывает swing.swingInputControlIndices.assign(controlIndices, controlIndices + controlIndexCount)
```

<a id="sym-89410"></a>

## dna::WriterImpl::setSwingOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1333 · function

```
void dna::WriterImpl::setSwingOutputJointIndices(std::uint16_t swingIndex,const std::uint16_t * jointIndices,std::uint16_t jointIndexCount)
```

AST · строки 1333–1338

```
1336 Объявляет — auto& swing = getAt(dna.twistSwingBehavior.swings, swingIndex);
1337 Вызывает swing.swingOutputJointIndices.assign(jointIndices, jointIndices + jointIndexCount)
```

<a id="sym-89411"></a>

## dna::WriterImpl::setSwingBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1341 · function

```
void dna::WriterImpl::setSwingBlendWeights(std::uint16_t swingIndex,const float * blendWeights,std::uint16_t blendWeightCount)
```

AST · строки 1341–1346

```
1344 Объявляет — auto& swing = getAt(dna.twistSwingBehavior.swings, swingIndex);
1345 Вызывает swing.swingBlendWeights.assign(blendWeights, blendWeights + blendWeightCount)
```

<a id="sym-89412"></a>

## dna::WriterImpl::clearMLExtData

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1349 · function

```
void dna::WriterImpl::clearMLExtData()
```

AST · строки 1349–1355

```
1350 Вызывает dna.machineLearnedBehaviorExt.mlbTypeData.clear()
1351 Вызывает dna.machineLearnedBehaviorExt.mlbJoints.parameterKeys.clear()
1352 Вызывает dna.machineLearnedBehaviorExt.mlbJoints.parameterValues.clear()
1353 Вызывает dna.machineLearnedBehaviorExt.mlbJoints.inputIndices.clear()
1354 Вызывает dna.machineLearnedBehaviorExt.mlbJoints.outputIndices.clear()
```

<a id="sym-89413"></a>

## dna::WriterImpl::clearMLOperationSets

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1358 · function

```
void dna::WriterImpl::clearMLOperationSets(std::uint16_t mlTypeIndex)
```

AST · строки 1358–1362

```
1359 Если (mlTypeIndex < dna.machineLearnedBehaviorExt.mlbTypeData.size())
1360   Вызывает dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex].operations.clear()
```

<a id="sym-89414"></a>

## dna::WriterImpl::clearMLOperations

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1365 · function

```
void dna::WriterImpl::clearMLOperations(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex)
```

AST · строки 1365–1372

```
1366 Если (mlTypeIndex < dna.machineLearnedBehaviorExt.mlbTypeData.size())
1367   Объявляет — auto& mlbTypeData = dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex];
1368   Если (mlOperationSetIndex < mlbTypeData.operations.size())
1369     Вызывает mlbTypeData.operations[mlOperationSetIndex].clear()
```

<a id="sym-89415"></a>

## dna::WriterImpl::setMLOperationType

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1375 · function

```
void dna::WriterImpl::setMLOperationType(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,MachineLearnedBehaviorOperationType operationType)
```

AST · строки 1375–1383

```
1379 Объявляет — auto& mlbTypeData = getAt(dna.machineLearnedBehaviorExt.mlbTypeData, mlTypeIndex);
1380 Объявляет — auto& operationSet = getAt(mlbTypeData.operations, mlOperationSetIndex);
1381 Объявляет — auto& operation = getAt(operationSet, mlOperationIndex);
1382 Записывает в operation.operationType значение static_cast<std::uint16_t>(operationType)
```

<a id="sym-89416"></a>

## dna::WriterImpl::setMLOperationParameters

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1386 · function

```
void dna::WriterImpl::setMLOperationParameters(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,const std::uint32_t * parameters,std::uint16_t count)
```

AST · строки 1386–1395

```
1391 Объявляет — auto& mlbTypeData = getAt(dna.machineLearnedBehaviorExt.mlbTypeData, mlTypeIndex);
1392 Объявляет — auto& operationSet = getAt(mlbTypeData.operations, mlOperationSetIndex);
1393 Объявляет — auto& operation = getAt(operationSet, mlOperationIndex);
1394 Вызывает operation.parameters.assign(parameters, parameters + count)
```

<a id="sym-89417"></a>

## dna::WriterImpl::setMLOperationDependencyOperationSetIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1398 · function

```
void dna::WriterImpl::setMLOperationDependencyOperationSetIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,const std::uint16_t * indices,std::uint16_t count)
```

AST · строки 1398–1407

```
1403 Объявляет — auto& mlbTypeData = getAt(dna.machineLearnedBehaviorExt.mlbTypeData, mlTypeIndex);
1404 Объявляет — auto& operationSet = getAt(mlbTypeData.operations, mlOperationSetIndex);
1405 Объявляет — auto& operation = getAt(operationSet, mlOperationIndex);
1406 Вызывает operation.mlOperationSetDependencyIndices.assign(indices, indices + count)
```

<a id="sym-89418"></a>

## dna::WriterImpl::setMLOperationDependencyOperationIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1410 · function

```
void dna::WriterImpl::setMLOperationDependencyOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,const std::uint16_t * indices,std::uint16_t count)
```

AST · строки 1410–1419

```
1415 Объявляет — auto& mlbTypeData = getAt(dna.machineLearnedBehaviorExt.mlbTypeData, mlTypeIndex);
1416 Объявляет — auto& operationSet = getAt(mlbTypeData.operations, mlOperationSetIndex);
1417 Объявляет — auto& operation = getAt(operationSet, mlOperationIndex);
1418 Вызывает operation.mlOperationDependencyIndices.assign(indices, indices + count)
```

<a id="sym-89419"></a>

## dna::WriterImpl::clearMLOperationIndicesAndLODMappings

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1422 · function

```
void dna::WriterImpl::clearMLOperationIndicesAndLODMappings()
```

AST · строки 1422–1426

```
1423 Перебор — for (auto& typeData : dna.machineLearnedBehaviorExt.mlbTypeData)
1424   Вызывает typeData.lodMLOperationMappings.clear()
```

<a id="sym-89420"></a>

## dna::WriterImpl::clearMLOperationIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1429 · function

```
void dna::WriterImpl::clearMLOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex)
```

AST · строки 1429–1435

```
1430 Если (mlTypeIndex < dna.machineLearnedBehaviorExt.mlbTypeData.size())
1431   Если (mlOperationSetIndex < dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex].lodMLOperationMappings.size())
1432     Вызывает dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex].lodMLOperationMappings[mlOperationSetIndex].resetIndices()
```

<a id="sym-89421"></a>

## dna::WriterImpl::clearLODMLOperationMappings

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1438 · function

```
void dna::WriterImpl::clearLODMLOperationMappings(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex)
```

AST · строки 1438–1444

```
1439 Если (mlTypeIndex < dna.machineLearnedBehaviorExt.mlbTypeData.size())
1440   Если (mlOperationSetIndex < dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex].lodMLOperationMappings.size())
1441     Вызывает dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex].lodMLOperationMappings[mlOperationSetIndex].resetLODs()
```

<a id="sym-89422"></a>

## dna::WriterImpl::setMLOperationIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1447 · function

```
void dna::WriterImpl::setMLOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t index,const std::uint16_t * mlOperationIndices,std::uint16_t count)
```

AST · строки 1447–1456

```
1452 Объявляет — auto& mlbTypeData = getAt(dna.machineLearnedBehaviorExt.mlbTypeData, mlTypeIndex);
1453 Объявляет — auto& mapping = getAt(mlbTypeData.lodMLOperationMappings, mlOperationSetIndex);
1454 Вызывает mapping.clearIndices(index)
1455 Вызывает mapping.addIndices(index, mlOperationIndices, count)
```

<a id="sym-89423"></a>

## dna::WriterImpl::setLODMLOperationMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1459 · function

```
void dna::WriterImpl::setLODMLOperationMapping(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t lod,std::uint16_t index)
```

AST · строки 1459–1466

```
1463 Объявляет — auto& mlbTypeData = getAt(dna.machineLearnedBehaviorExt.mlbTypeData, mlTypeIndex);
1464 Объявляет — auto& mapping = getAt(mlbTypeData.lodMLOperationMappings, mlOperationSetIndex);
1465 Вызывает mapping.associateLODWithIndices(lod, index)
```

<a id="sym-89424"></a>

## dna::WriterImpl::setMLJointsParameterKeys

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1469 · function

```
void dna::WriterImpl::setMLJointsParameterKeys(const std::uint16_t * parameterKeys,std::uint16_t count)
```

Передаёт управление dna.machineLearnedBehaviorExt.mlbJoints.parameterKeys.assign с аргументами parameterKeys, parameterKeys + count. Сам вызов записан как отдельная инструкция.

AST · строки 1469–1471

```
1470 Вызывает dna.machineLearnedBehaviorExt.mlbJoints.parameterKeys.assign(parameterKeys, parameterKeys + count)
```

<a id="sym-89425"></a>

## dna::WriterImpl::setMLJointsParameterValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1474 · function

```
void dna::WriterImpl::setMLJointsParameterValues(const std::uint16_t * parameterValues,std::uint16_t count)
```

Передаёт управление dna.machineLearnedBehaviorExt.mlbJoints.parameterValues.assign с аргументами parameterValues, parameterValues + count. Сам вызов записан как отдельная инструкция.

AST · строки 1474–1476

```
1475 Вызывает dna.machineLearnedBehaviorExt.mlbJoints.parameterValues.assign(parameterValues, parameterValues + count)
```

<a id="sym-89426"></a>

## dna::WriterImpl::setMLJointsInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1479 · function

```
void dna::WriterImpl::setMLJointsInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

Передаёт управление dna.machineLearnedBehaviorExt.mlbJoints.inputIndices.assign с аргументами inputIndices, inputIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 1479–1481

```
1480 Вызывает dna.machineLearnedBehaviorExt.mlbJoints.inputIndices.assign(inputIndices, inputIndices + count)
```

<a id="sym-89427"></a>

## dna::WriterImpl::setMLJointsOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/WriterImpl.h, строка 1484 · function

```
void dna::WriterImpl::setMLJointsOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

Передаёт управление dna.machineLearnedBehaviorExt.mlbJoints.outputIndices.assign с аргументами outputIndices, outputIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 1484–1486

```
1485 Вызывает dna.machineLearnedBehaviorExt.mlbJoints.outputIndices.assign(outputIndices, outputIndices + count)
```

<a id="sym-89428"></a>

## dna::AnimatedMapFilter::AnimatedMapFilter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/AnimatedMapFilter.cpp, строка 12 · function

```
dna::AnimatedMapFilter::AnimatedMapFilter(MemoryResource * memRes_)
```

AST · строки 12–16

```
12 Инициализирует — : memRes{memRes_}, passingIndices{memRes}, remappedIndices{memRes}
15 Пустое тело функции.
```

<a id="sym-89429"></a>

## dna::AnimatedMapFilter::configure

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/AnimatedMapFilter.cpp, строка 18 · function

```
void dna::AnimatedMapFilter::configure(std::uint16_t animatedMapCount,UnorderedSet<std::uint16_t> allowedAnimatedMapIndices)
```

AST · строки 18–23

```
19 Записывает в passingIndices значение std::move(allowedAnimatedMapIndices)
21 Вызывает remappedIndices.clear()
22 Вызывает remap(animatedMapCount, passingIndices, remappedIndices)
```

<a id="sym-89430"></a>

## dna::AnimatedMapFilter::apply

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/AnimatedMapFilter.cpp, строка 25 · function

```
void dna::AnimatedMapFilter::apply(RawDefinition & dest)
```

AST · строки 25–31

```
28 Вызывает dest.lodAnimatedMapMapping.mapIndices([this](std::uint16_t value) { return remappedIndices.at(value); })
30 Вызывает extd::filter(dest.animatedMapNames, extd::byPosition(passingIndices))
```

<a id="sym-89431"></a>

## dna::AnimatedMapFilter::apply::__anond087dd660102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/AnimatedMapFilter.cpp, строка 28 · function

```
dna::AnimatedMapFilter::apply::__anond087dd660102(std::uint16_t value)
```

Лямбда AST · строки 28–28

```
28 Захват лямбды — [this]
28 Возвращает remappedIndices.at(value)
```

<a id="sym-89432"></a>

## dna::AnimatedMapFilter::passes

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/AnimatedMapFilter.cpp, строка 33 · function

```
bool dna::AnimatedMapFilter::passes(std::uint16_t index) const
```

Возвращает результат extd::contains с аргументами passingIndices, index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–35

```
34 Возвращает extd::contains(passingIndices, index)
```

<a id="sym-89433"></a>

## dna::AnimatedMapFilter::AnimatedMapFilter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/AnimatedMapFilter.h, строка 15 · prototype

```
dna::AnimatedMapFilter::AnimatedMapFilter(MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0090.md#sym-89428)

<a id="sym-89434"></a>

## dna::AnimatedMapFilter::configure

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/AnimatedMapFilter.h, строка 16 · prototype

```
void dna::AnimatedMapFilter::configure(std::uint16_t animatedMapCount,UnorderedSet<std::uint16_t> allowedAnimatedMapIndices)
```

[Разбор связанной реализации](symbols-0090.md#sym-89429)

<a id="sym-89435"></a>

## dna::AnimatedMapFilter::apply

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/AnimatedMapFilter.h, строка 17 · prototype

```
void dna::AnimatedMapFilter::apply(RawDefinition & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89430)

<a id="sym-89436"></a>

## dna::AnimatedMapFilter::passes

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/AnimatedMapFilter.h, строка 18 · prototype

```
bool dna::AnimatedMapFilter::passes(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89432)

<a id="sym-89437"></a>

## dna::BlendShapeFilter::BlendShapeFilter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/BlendShapeFilter.cpp, строка 12 · function

```
dna::BlendShapeFilter::BlendShapeFilter(MemoryResource * memRes_)
```

AST · строки 12–16

```
12 Инициализирует — : memRes{memRes_}, passingIndices{memRes}, remappedIndices{memRes}
15 Пустое тело функции.
```

<a id="sym-89438"></a>

## dna::BlendShapeFilter::configure

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/BlendShapeFilter.cpp, строка 18 · function

```
void dna::BlendShapeFilter::configure(std::uint16_t blendShapeCount,UnorderedSet<std::uint16_t> allowedBlendShapeIndices)
```

AST · строки 18–23

```
19 Записывает в passingIndices значение std::move(allowedBlendShapeIndices)
21 Вызывает remappedIndices.clear()
22 Вызывает remap(blendShapeCount, passingIndices, remappedIndices)
```

<a id="sym-89439"></a>

## dna::BlendShapeFilter::apply

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/BlendShapeFilter.cpp, строка 25 · function

```
void dna::BlendShapeFilter::apply(RawDefinition & dest)
```

AST · строки 25–37

```
28 Вызывает dest.lodBlendShapeMapping.mapIndices([this](std::uint16_t value) { return remappedIndices.at(value); })
30 Вызывает extd::filter(dest.blendShapeChannelNames, extd::byPosition(passingIndices))
32 Объявляет — auto ignoredByLODConstraint = [this](std::uint16_t /*unused*/, std::uint16_t blendShapeIndex) { return !extd::contains(passingIndices, blendShapeIndex); };
35 Вызывает dest.meshBlendShapeChannelMapping.removeIf(ignoredByLODConstraint)
36 Вызывает dest.meshBlendShapeChannelMapping.updateTo(remappedIndices)
```

<a id="sym-89440"></a>

## dna::BlendShapeFilter::apply::__anon8947c5db0102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/BlendShapeFilter.cpp, строка 28 · function

```
dna::BlendShapeFilter::apply::__anon8947c5db0102(std::uint16_t value)
```

Лямбда AST · строки 28–28

```
28 Захват лямбды — [this]
28 Возвращает remappedIndices.at(value)
```

<a id="sym-89441"></a>

## dna::BlendShapeFilter::apply::__anon8947c5db0202

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/BlendShapeFilter.cpp, строка 32 · function

```
dna::BlendShapeFilter::apply::__anon8947c5db0202(std::uint16_t , std::uint16_t blendShapeIndex)
```

Лямбда AST · строки 32–34

```
32 Захват лямбды — [this]
33 Возвращает !extd::contains(passingIndices, blendShapeIndex)
```

<a id="sym-89442"></a>

## dna::BlendShapeFilter::apply

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/BlendShapeFilter.cpp, строка 39 · function

```
void dna::BlendShapeFilter::apply(RawMesh & dest)
```

AST · строки 39–49

```
41 Вызывает extd::filter(dest.blendShapeTargets, [this](const RawBlendShapeTarget& bsTarget, std::size_t /*unused*/) { return passes(bsTarget.blendShapeChannelIndex); })
46 Перебор — for (auto& bsTarget : dest.blendShapeTargets)
47   Записывает в bsTarget.blendShapeChannelIndex значение remapped(bsTarget.blendShapeChannelIndex)
```

<a id="sym-89443"></a>

## dna::BlendShapeFilter::apply::__anon8947c5db0302

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/BlendShapeFilter.cpp, строка 41 · function

```
dna::BlendShapeFilter::apply::__anon8947c5db0302(const RawBlendShapeTarget& bsTarget, std::size_t )
```

Лямбда AST · строки 41–43

```
41 Захват лямбды — [this]
42 Возвращает passes(bsTarget.blendShapeChannelIndex)
```

<a id="sym-89444"></a>

## dna::BlendShapeFilter::passes

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/BlendShapeFilter.cpp, строка 51 · function

```
bool dna::BlendShapeFilter::passes(std::uint16_t index) const
```

Возвращает результат extd::contains с аргументами passingIndices, index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–53

```
52 Возвращает extd::contains(passingIndices, index)
```

<a id="sym-89445"></a>

## dna::BlendShapeFilter::remapped

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/BlendShapeFilter.cpp, строка 55 · function

```
std::uint16_t dna::BlendShapeFilter::remapped(std::uint16_t index) const
```

Возвращает результат remappedIndices.at с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–57

```
56 Возвращает remappedIndices.at(index)
```

<a id="sym-89446"></a>

## dna::BlendShapeFilter::BlendShapeFilter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/BlendShapeFilter.h, строка 16 · prototype

```
dna::BlendShapeFilter::BlendShapeFilter(MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0090.md#sym-89437)

<a id="sym-89447"></a>

## dna::BlendShapeFilter::configure

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/BlendShapeFilter.h, строка 17 · prototype

```
void dna::BlendShapeFilter::configure(std::uint16_t blendShapeCount,UnorderedSet<std::uint16_t> allowedBlendShapeIndices)
```

[Разбор связанной реализации](symbols-0090.md#sym-89438)

<a id="sym-89448"></a>

## dna::BlendShapeFilter::apply

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/BlendShapeFilter.h, строка 18 · prototype

```
void dna::BlendShapeFilter::apply(RawDefinition & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89439)

<a id="sym-89449"></a>

## dna::BlendShapeFilter::apply

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/BlendShapeFilter.h, строка 19 · prototype

```
void dna::BlendShapeFilter::apply(RawMesh & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89442)

<a id="sym-89450"></a>

## dna::BlendShapeFilter::passes

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/BlendShapeFilter.h, строка 20 · prototype

```
bool dna::BlendShapeFilter::passes(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89444)

<a id="sym-89451"></a>

## dna::BlendShapeFilter::remapped

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/BlendShapeFilter.h, строка 21 · prototype

```
std::uint16_t dna::BlendShapeFilter::remapped(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89445)

<a id="sym-89452"></a>

## dna::JointFilter::JointFilter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.cpp, строка 14 · function

```
dna::JointFilter::JointFilter(MemoryResource * memRes_)
```

AST · строки 14–20

```
14 Инициализирует — : memRes{memRes_}, passingIndices{memRes_}, remappedIndices{memRes_}, option{Option::All}, rootJointIndex{}
19 Пустое тело функции.
```

<a id="sym-89453"></a>

## dna::JointFilter::configure

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.cpp, строка 22 · function

```
void dna::JointFilter::configure(std::uint16_t jointCount,UnorderedSet<std::uint16_t> allowedJointIndices,Option option_)
```

AST · строки 22–28

```
23 Записывает в option значение option_
24 Записывает в passingIndices значение std::move(allowedJointIndices)
26 Вызывает remappedIndices.clear()
27 Вызывает remap(jointCount, passingIndices, remappedIndices)
```

<a id="sym-89454"></a>

## dna::JointFilter::apply

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.cpp, строка 30 · function

```
void dna::JointFilter::apply(RawDefinition & dest)
```

AST · строки 30–58

```
31 Если (option != Option::All)
32   Завершает вызов без значения
36 Вызывает dest.lodJointMapping.mapIndices([this](std::uint16_t value) { return remappedIndices.at(value); })
38 Вызывает extd::filter(dest.jointNames, extd::byPosition(passingIndices))
39 Вызывает extd::filter(dest.jointHierarchy, extd::byPosition(passingIndices))
41 Перебор — for (auto& jntIdx : dest.jointHierarchy)
42   Записывает в jntIdx значение remappedIndices[jntIdx]
45 Цикл — for (std::uint16_t jointIdx = {}; jointIdx < dest.jointHierarchy.size(); ++jointIdx)
46   Если (dest.jointHierarchy[jointIdx] == jointIdx)
47     Записывает в rootJointIndex значение jointIdx
48     Выходит из ближайшего цикла или switch — break;
52 Вызывает extd::filter(dest.neutralJointTranslations.xs, extd::byPosition(passingIndices))
53 Вызывает extd::filter(dest.neutralJointTranslations.ys, extd::byPosition(passingIndices))
54 Вызывает extd::filter(dest.neutralJointTranslations.zs, extd::byPosition(passingIndices))
55 Вызывает extd::filter(dest.neutralJointRotations.xs, extd::byPosition(passingIndices))
56 Вызывает extd::filter(dest.neutralJointRotations.ys, extd::byPosition(passingIndices))
57 Вызывает extd::filter(dest.neutralJointRotations.zs, extd::byPosition(passingIndices))
```

<a id="sym-89455"></a>

## dna::JointFilter::apply::__anon566629090102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.cpp, строка 36 · function

```
dna::JointFilter::apply::__anon566629090102(std::uint16_t value)
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — [this]
36 Возвращает remappedIndices.at(value)
```

<a id="sym-89456"></a>

## dna::JointFilter::apply

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.cpp, строка 60 · function

```
void dna::JointFilter::apply(RawBehavior & dest)
```

AST · строки 60–115

```
61 Объявляет — static constexpr std::uint16_t jointAttributeCount = 9u;
63 Перебор — for (auto& jointGroup : dest.joints.jointGroups)
64   Если (option == Option::All)
66     Вызывает extd::filter(jointGroup.jointIndices, [this](std::uint16_t jntIdx, std::size_t /*unused*/) { return passes(jntIdx); })
68     Перебор — for (auto& jntIdx : jointGroup.jointIndices)
69       Записывает в jntIdx значение remapped(jntIdx)
73   Объявляет — UnorderedSet<std::size_t> rowsToDelete(memRes);
75   Вызывает extd::filter(jointGroup.outputIndices, [this, &rowsToDelete](std::uint16_t outputIndex, std::size_t rowIndex) { const auto jointIndex = static_cast<std::uint16_t>(outputIndex / jointAttributeCount); if (!passes(jointIndex)) { rowsToDelete.insert(rowIndex); return false; } return true; })
84   Если (option == Option::All)
86     Перебор — for (auto& attrIdx : jointGroup.outputIndices)
87       Объявляет — const auto jntIdx = static_cast<std::uint16_t>(attrIdx / jointAttributeCount);
88       Объявляет — const auto relAttrIdx = attrIdx - (jntIdx * jointAttributeCount);
89       Записывает в attrIdx значение static_cast<std::uint16_t>(remapped(jntIdx) * jointAttributeCount + relAttrIdx)
94   Объявляет — const auto jointGroupColumnCount = static_cast<std::uint16_t>(jointGroup.inputIndices.size());
95   Если (jointGroup.outputIndices.empty())
96     Вызывает jointGroup.inputIndices.clear()
100   Вызывает extd::filter(jointGroup.values, [&rowsToDelete, jointGroupColumnCount](float /*unused*/, std::size_t index) { const std::uint16_t rowIndex = static_cast<std::uint16_t>(index / jointGroupColumnCount); return (rowsToDelete.find(rowIndex) == rowsToDelete.end()); })
105   Перебор — for (auto& lod : jointGroup.lods)
106     Объявляет — std::uint16_t decrementBy = {};
107     Перебор — for (const auto rowIndex : rowsToDelete)
108       Если (rowIndex < lod)
109         Операция — ++decrementBy
112     Записывает в lod значение static_cast<std::uint16_t>(lod - decrementBy)
```

<a id="sym-89457"></a>

## dna::JointFilter::apply::__anon566629090202

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.cpp, строка 67 · function

```
dna::JointFilter::apply::__anon566629090202(std::uint16_t jntIdx, std::size_t )
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — [this]
67 Возвращает passes(jntIdx)
```

<a id="sym-89458"></a>

## dna::JointFilter::apply::__anon566629090302

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.cpp, строка 75 · function

```
dna::JointFilter::apply::__anon566629090302(std::uint16_t outputIndex, std::size_t rowIndex)
```

Лямбда AST · строки 75–82

```
75 Захват лямбды — [this, &rowsToDelete]
76 Объявляет — const auto jointIndex = static_cast<std::uint16_t>(outputIndex / jointAttributeCount);
77 Если (!passes(jointIndex))
78   Вызывает rowsToDelete.insert(rowIndex)
79   Возвращает false
81 Возвращает true
```

<a id="sym-89459"></a>

## dna::JointFilter::apply::__anon566629090402

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.cpp, строка 100 · function

```
dna::JointFilter::apply::__anon566629090402(float , std::size_t index)
```

Лямбда AST · строки 100–103

```
100 Захват лямбды — [&rowsToDelete, jointGroupColumnCount]
101 Объявляет — const std::uint16_t rowIndex = static_cast<std::uint16_t>(index / jointGroupColumnCount);
102 Возвращает (rowsToDelete.find(rowIndex) == rowsToDelete.end())
```

<a id="sym-89460"></a>

## dna::JointFilter::apply

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.cpp, строка 117 · function

```
void dna::JointFilter::apply(RawVertexSkinWeights & dest)
```

AST · строки 117–167

```
118 Если (option != Option::All)
119   Завершает вызов без значения
122 Объявляет — auto itWeightSrc = dest.weights.begin();
123 Объявляет — auto itWeightDst = itWeightSrc;
124 Объявляет — auto itJointSrc = dest.jointIndices.begin();
125 Объявляет — auto itJointDst = itJointSrc;
126 Объявляет — float discardedWeights = 0.0f;
127 Цикл с условием — while (itJointSrc != dest.jointIndices.end())
128   Если (passes(*itJointSrc))
129     Записывает в *itJointDst значение *itJointSrc
130     Операция — ++itJointSrc
131     Операция — ++itJointDst
133     Записывает в *itWeightDst значение *itWeightSrc
134     Операция — ++itWeightSrc
135     Операция — ++itWeightDst
136   Иначе
137     Обновляет discardedWeights операцией += с *itWeightSrc
138     Операция — ++itJointSrc
139     Операция — ++itWeightSrc
142 Вызывает dest.jointIndices.resize(static_cast<std::size_t>(std::distance(dest.jointIndices.begin(), itJointDst)))
143 Вызывает dest.weights.resize(static_cast<std::size_t>(std::distance(dest.weights.begin(), itWeightDst)))
144 Вызывает assert(dest.jointIndices.size() == dest.weights.size())
146 Если (passingIndices.empty())
147   Завершает вызов без значения
150 Если (dest.jointIndices.empty())
152   Вызывает dest.jointIndices.resize_uninitialized(1ul)
153   Записывает в dest.jointIndices[0ul] значение rootJointIndex
154   Вызывает dest.weights.resize_uninitialized(1ul)
155   Записывает в dest.weights[0ul] значение 1.0f
156 Иначе
158   Перебор — for (auto& jntIdx : dest.jointIndices)
159     Записывает в jntIdx значение remapped(jntIdx)
162   Объявляет — const float normalizationRatio = 1.0f / (1.0f - discardedWeights);
163   Перебор — for (auto& weight : dest.weights)
164     Обновляет weight операцией *= с normalizationRatio
```

<a id="sym-89461"></a>

## dna::JointFilter::apply

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.cpp, строка 169 · function

```
void dna::JointFilter::apply(RawJointBehaviorMetadata & dest)
```

AST · строки 169–179

```
170 Объявляет — const auto jointCount = static_cast<std::uint16_t>(dest.jointRepresentations.size());
171 Объявляет — std::uint16_t newCount = {};
172 Цикл — for (std::uint16_t ji = {}; ji < jointCount; ++ji)
173   Если (passes(ji))
174     Записывает в dest.jointRepresentations[remapped(ji)] значение dest.jointRepresentations[ji]
175     Операция — newCount++
178 Вызывает dest.jointRepresentations.resize(newCount)
```

<a id="sym-89462"></a>

## dna::JointFilter::apply

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.cpp, строка 181 · function

```
void dna::JointFilter::apply(RawTwistSwingBehavior & dest)
```

AST · строки 181–254

```
182 Если (option != Option::All)
183   Завершает вызов без значения
186 Объявляет — auto filterTwists = [this](RawTwistSwingBehavior& tsbh) { auto& twists = tsbh.twists; const auto twistCount = static_cast<std::uint16_t>(twists.size()); std::uint16_t di = {}; for (std::uint16_t ti = {}; ti < twistCount; ++ti) { const auto& src = twists[ti]; auto& dst = twists[di]; dst.twistAxis = src.twistAxis; dst.twistInputControlIndices = src.twistInputControlIndices; const auto outputIndicesCount = static_cast<std::uint16_t>(src.twistOutputJointIndices.size()); dst.twistOutputJointIndices.resize(outputIndicesCount); dst.twistBlendWeights.resize(outputIndicesCount); std::uint16_t doi = {}; for (std::uint16_t soi = {}; soi < outputIndicesCount; ++soi) { const auto srcJointIndex = src.twistOutputJointIndices[soi]; if (passes(srcJointIndex)) { dst.twistOutputJointIndices[doi] = remapped(srcJointIndex); dst.twistBlendWeights[doi] = src.twistBlendWeights[soi]; doi++; } } if (doi != 0u) { dst.twistBlendWeights.resize(doi); dst.twistOutputJointIndices.resize(doi); di++; } } twists.resize(di, RawTwist{memRes}); };
219 Объявляет — auto filterSwings = [this](RawTwistSwingBehavior& tsbh) { auto& swings = tsbh.swings; const auto swingCount = static_cast<std::uint16_t>(swings.size()); std::uint16_t di = {}; for (std::uint16_t si = {}; si < swingCount; ++si) { const auto& src = swings[si]; auto& dst = swings[di]; dst.twistAxis = src.twistAxis; dst.swingInputControlIndices = src.swingInputControlIndices; const auto outputIndicesCount = static_cast<std::uint16_t>(src.swingOutputJointIndices.size()); dst.swingOutputJointIndices.resize(outputIndicesCount); dst.swingBlendWeights.resize(outputIndicesCount); std::uint16_t doi = {}; for (std::uint16_t soi = {}; soi < outputIndicesCount; ++soi) { const auto srcJointIndex = src.swingOutputJointIndices[soi]; if (passes(srcJointIndex)) { dst.swingOutputJointIndices[doi] = remapped(srcJointIndex); dst.swingBlendWeights[doi] = src.swingBlendWeights[soi]; doi++; } } if (doi != 0u) { dst.swingBlendWeights.resize(doi); dst.swingOutputJointIndices.resize(doi); di++; } } swings.resize(di, RawSwing{memRes}); };
252 Вызывает filterTwists(dest)
253 Вызывает filterSwings(dest)
```

<a id="sym-89463"></a>

## dna::JointFilter::apply::__anon566629090502

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.cpp, строка 186 · function

```
dna::JointFilter::apply::__anon566629090502(RawTwistSwingBehavior& tsbh)
```

Лямбда AST · строки 186–217

```
186 Захват лямбды — [this]
187 Объявляет — auto& twists = tsbh.twists;
188 Объявляет — const auto twistCount = static_cast<std::uint16_t>(twists.size());
189 Объявляет — std::uint16_t di = {};
190 Цикл — for (std::uint16_t ti = {}; ti < twistCount; ++ti)
191   Объявляет — const auto& src = twists[ti];
192   Объявляет — auto& dst = twists[di];
194   Записывает в dst.twistAxis значение src.twistAxis
195   Записывает в dst.twistInputControlIndices значение src.twistInputControlIndices
197   Объявляет — const auto outputIndicesCount = static_cast<std::uint16_t>(src.twistOutputJointIndices.size());
198   Вызывает dst.twistOutputJointIndices.resize(outputIndicesCount)
199   Вызывает dst.twistBlendWeights.resize(outputIndicesCount)
200   Объявляет — std::uint16_t doi = {};
201   Цикл — for (std::uint16_t soi = {}; soi < outputIndicesCount; ++soi)
202     Объявляет — const auto srcJointIndex = src.twistOutputJointIndices[soi];
203     Если (passes(srcJointIndex))
204       Записывает в dst.twistOutputJointIndices[doi] значение remapped(srcJointIndex)
205       Записывает в dst.twistBlendWeights[doi] значение src.twistBlendWeights[soi]
206       Операция — doi++
210   Если (doi != 0u)
211     Вызывает dst.twistBlendWeights.resize(doi)
212     Вызывает dst.twistOutputJointIndices.resize(doi)
213     Операция — di++
216 Вызывает twists.resize(di, RawTwist{memRes})
```

<a id="sym-89464"></a>

## dna::JointFilter::apply::__anon566629090602

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.cpp, строка 219 · function

```
dna::JointFilter::apply::__anon566629090602(RawTwistSwingBehavior& tsbh)
```

Лямбда AST · строки 219–250

```
219 Захват лямбды — [this]
220 Объявляет — auto& swings = tsbh.swings;
221 Объявляет — const auto swingCount = static_cast<std::uint16_t>(swings.size());
222 Объявляет — std::uint16_t di = {};
223 Цикл — for (std::uint16_t si = {}; si < swingCount; ++si)
224   Объявляет — const auto& src = swings[si];
225   Объявляет — auto& dst = swings[di];
227   Записывает в dst.twistAxis значение src.twistAxis
228   Записывает в dst.swingInputControlIndices значение src.swingInputControlIndices
230   Объявляет — const auto outputIndicesCount = static_cast<std::uint16_t>(src.swingOutputJointIndices.size());
231   Вызывает dst.swingOutputJointIndices.resize(outputIndicesCount)
232   Вызывает dst.swingBlendWeights.resize(outputIndicesCount)
233   Объявляет — std::uint16_t doi = {};
234   Цикл — for (std::uint16_t soi = {}; soi < outputIndicesCount; ++soi)
235     Объявляет — const auto srcJointIndex = src.swingOutputJointIndices[soi];
236     Если (passes(srcJointIndex))
237       Записывает в dst.swingOutputJointIndices[doi] значение remapped(srcJointIndex)
238       Записывает в dst.swingBlendWeights[doi] значение src.swingBlendWeights[soi]
239       Операция — doi++
243   Если (doi != 0u)
244     Вызывает dst.swingBlendWeights.resize(doi)
245     Вызывает dst.swingOutputJointIndices.resize(doi)
246     Операция — di++
249 Вызывает swings.resize(di, RawSwing{memRes})
```

<a id="sym-89465"></a>

## dna::JointFilter::apply

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.cpp, строка 256 · function

```
void dna::JointFilter::apply(RawMachineLearnedBehaviorJoints & dest)
```

AST · строки 256–312

```
257 Если (option != Option::All)
258   Завершает вызов без значения
261 Объявляет — auto getNumMLAttributesPerJoint = [&dest]() { std::uint32_t numMLAttributesPerJoint = 0u; for (std::size_t i = {}; i < dest.parameterKeys.size(); ++i) { if (dest.parameterKeys[i] == static_cast<std::uint16_t>(MachineLearnedBehaviorParameterKey::JointTranslationType)) { const auto translationType = static_cast<TranslationRepresentation>(dest.parameterValues[i]); if (translationType == TranslationRepresentation::Vector) { numMLAttributesPerJoint += 3u; } } if (dest.parameterKeys[i] == static_cast<std::uint16_t>(MachineLearnedBehaviorParameterKey::JointRotationType)) { const auto rotationType = static_cast<RotationRepresentation>(dest.parameterValues[i]); if (rotationType == RotationRepresentation::EulerAngles) { numMLAttributesPerJoint += 3u; } else if (rotationType == RotationRepresentation::Quaternion) { numMLAttributesPerJoint += 4u; } } if (dest.parameterKeys[i] == static_cast<std::uint16_t>(MachineLearnedBehaviorParameterKey::JointScaleType)) { const auto scaleType = static_cast<ScaleRepresentation>(dest.parameterValues[i]); if (scaleType == ScaleRepresentation::Vector) { numMLAttributesPerJoint += 3u; } } } return static_cast<std::uint16_t>(numMLAttributesPerJoint); };
288 Объявляет — const auto jointAttributeCount = getNumMLAttributesPerJoint();
289 Если (jointAttributeCount == 0u)
290   Завершает вызов без значения
293 Объявляет — UnorderedSet<std::size_t> inputIndicesToKeep(memRes);
295 Вызывает extd::filter(dest.outputIndices, [this, jointAttributeCount, &inputIndicesToKeep](std::uint16_t outputIndex, std::size_t position) { const auto jointIndex = static_cast<std::uint16_t>(outputIndex / jointAttributeCount); if (passes(jointIndex)) { inputIndicesToKeep.insert(position); return true; } return false; })
305 Перебор — for (auto& attrIdx : dest.outputIndices)
306   Объявляет — const auto jntIdx = static_cast<std::uint16_t>(attrIdx / jointAttributeCount);
307   Объявляет — const auto relAttrIdx = static_cast<std::uint16_t>(attrIdx % jointAttributeCount);
308   Записывает в attrIdx значение static_cast<std::uint16_t>(remapped(jntIdx) * jointAttributeCount + relAttrIdx)
311 Вызывает extd::filter(dest.inputIndices, extd::byPosition(inputIndicesToKeep))
```

<a id="sym-89466"></a>

## dna::JointFilter::apply::__anon566629090702

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.cpp, строка 261 · function

```
dna::JointFilter::apply::__anon566629090702()
```

Лямбда AST · строки 261–286

```
261 Захват лямбды — [&dest]
262 Объявляет — std::uint32_t numMLAttributesPerJoint = 0u;
263 Цикл — for (std::size_t i = {}; i < dest.parameterKeys.size(); ++i)
264   Если (dest.parameterKeys[i] == static_cast<std::uint16_t>(MachineLearnedBehaviorParameterKey::JointTranslationType))
265     Объявляет — const auto translationType = static_cast<TranslationRepresentation>(dest.parameterValues[i]);
266     Если (translationType == TranslationRepresentation::Vector)
267       Обновляет numMLAttributesPerJoint операцией += с 3u
270   Если (dest.parameterKeys[i] == static_cast<std::uint16_t>(MachineLearnedBehaviorParameterKey::JointRotationType))
271     Объявляет — const auto rotationType = static_cast<RotationRepresentation>(dest.parameterValues[i]);
272     Если (rotationType == RotationRepresentation::EulerAngles)
273       Обновляет numMLAttributesPerJoint операцией += с 3u
274     Иначе
274       Если (rotationType == RotationRepresentation::Quaternion)
275         Обновляет numMLAttributesPerJoint операцией += с 4u
278   Если (dest.parameterKeys[i] == static_cast<std::uint16_t>(MachineLearnedBehaviorParameterKey::JointScaleType))
279     Объявляет — const auto scaleType = static_cast<ScaleRepresentation>(dest.parameterValues[i]);
280     Если (scaleType == ScaleRepresentation::Vector)
281       Обновляет numMLAttributesPerJoint операцией += с 3u
285 Возвращает static_cast<std::uint16_t>(numMLAttributesPerJoint)
```

<a id="sym-89467"></a>

## dna::JointFilter::apply::__anon566629090802

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.cpp, строка 296 · function

```
dna::JointFilter::apply::__anon566629090802(std::uint16_t outputIndex, std::size_t position)
```

Лямбда AST · строки 296–303

```
296 Захват лямбды — [this, jointAttributeCount, &inputIndicesToKeep]
297 Объявляет — const auto jointIndex = static_cast<std::uint16_t>(outputIndex / jointAttributeCount);
298 Если (passes(jointIndex))
299   Вызывает inputIndicesToKeep.insert(position)
300   Возвращает true
302 Возвращает false
```

<a id="sym-89468"></a>

## dna::JointFilter::passes

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.cpp, строка 314 · function

```
bool dna::JointFilter::passes(std::uint16_t index) const
```

Возвращает результат extd::contains с аргументами passingIndices, index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–316

```
315 Возвращает extd::contains(passingIndices, index)
```

<a id="sym-89469"></a>

## dna::JointFilter::remapped

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.cpp, строка 318 · function

```
std::uint16_t dna::JointFilter::remapped(std::uint16_t oldIndex) const
```

Возвращает результат remappedIndices.at с аргументами oldIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–320

```
319 Возвращает remappedIndices.at(oldIndex)
```

<a id="sym-89470"></a>

## dna::JointFilter::filteredJointCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.cpp, строка 322 · function

```
std::uint16_t dna::JointFilter::filteredJointCount() const
```

AST · строки 322–324

```
323 Возвращает static_cast<std::uint16_t>(passingIndices.size())
```

<a id="sym-89471"></a>

## dna::JointFilter::JointFilter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.h, строка 27 · prototype

```
dna::JointFilter::JointFilter(MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0090.md#sym-89452)

<a id="sym-89472"></a>

## dna::JointFilter::configure

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.h, строка 28 · prototype

```
void dna::JointFilter::configure(std::uint16_t jointCount,UnorderedSet<std::uint16_t> allowedJointIndices,Option option_=Option::All)
```

[Разбор связанной реализации](symbols-0090.md#sym-89453)

<a id="sym-89473"></a>

## dna::JointFilter::apply

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.h, строка 29 · prototype

```
void dna::JointFilter::apply(RawDefinition & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89454)

<a id="sym-89474"></a>

## dna::JointFilter::apply

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.h, строка 30 · prototype

```
void dna::JointFilter::apply(RawBehavior & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89456)

<a id="sym-89475"></a>

## dna::JointFilter::apply

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.h, строка 31 · prototype

```
void dna::JointFilter::apply(RawVertexSkinWeights & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89460)

<a id="sym-89476"></a>

## dna::JointFilter::apply

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.h, строка 32 · prototype

```
void dna::JointFilter::apply(RawJointBehaviorMetadata & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89461)

<a id="sym-89477"></a>

## dna::JointFilter::apply

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.h, строка 33 · prototype

```
void dna::JointFilter::apply(RawTwistSwingBehavior & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89462)

<a id="sym-89478"></a>

## dna::JointFilter::apply

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.h, строка 34 · prototype

```
void dna::JointFilter::apply(RawMachineLearnedBehaviorJoints & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89465)

<a id="sym-89479"></a>

## dna::JointFilter::passes

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.h, строка 35 · prototype

```
bool dna::JointFilter::passes(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89468)

<a id="sym-89480"></a>

## dna::JointFilter::remapped

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.h, строка 36 · prototype

```
std::uint16_t dna::JointFilter::remapped(std::uint16_t oldIndex) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89469)

<a id="sym-89481"></a>

## dna::JointFilter::filteredJointCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/JointFilter.h, строка 37 · prototype

```
std::uint16_t dna::JointFilter::filteredJointCount() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89470)

<a id="sym-89482"></a>

## dna::MeshFilter::MeshFilter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/MeshFilter.cpp, строка 12 · function

```
dna::MeshFilter::MeshFilter(MemoryResource * memRes_)
```

AST · строки 12–16

```
12 Инициализирует — : memRes{memRes_}, passingIndices{memRes}, remappedIndices{memRes}
15 Пустое тело функции.
```

<a id="sym-89483"></a>

## dna::MeshFilter::configure

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/MeshFilter.cpp, строка 18 · function

```
void dna::MeshFilter::configure(std::uint16_t meshCount,UnorderedSet<std::uint16_t> allowedMeshIndices)
```

AST · строки 18–23

```
19 Записывает в passingIndices значение std::move(allowedMeshIndices)
21 Вызывает remappedIndices.clear()
22 Вызывает remap(meshCount, passingIndices, remappedIndices)
```

<a id="sym-89484"></a>

## dna::MeshFilter::apply

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/MeshFilter.cpp, строка 25 · function

```
void dna::MeshFilter::apply(RawDefinition & dest)
```

AST · строки 25–37

```
28 Вызывает dest.lodMeshMapping.mapIndices([this](std::uint16_t value) { return remappedIndices.at(value); })
30 Вызывает extd::filter(dest.meshNames, extd::byPosition(passingIndices))
32 Объявляет — auto ignoredByLODConstraint = [this](std::uint16_t meshIndex, std::uint16_t /*unused*/) { return !extd::contains(passingIndices, meshIndex); };
35 Вызывает dest.meshBlendShapeChannelMapping.removeIf(ignoredByLODConstraint)
36 Вызывает dest.meshBlendShapeChannelMapping.updateFrom(remappedIndices)
```

<a id="sym-89485"></a>

## dna::MeshFilter::apply::__anon4464e7f20102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/MeshFilter.cpp, строка 28 · function

```
dna::MeshFilter::apply::__anon4464e7f20102(std::uint16_t value)
```

Лямбда AST · строки 28–28

```
28 Захват лямбды — [this]
28 Возвращает remappedIndices.at(value)
```

<a id="sym-89486"></a>

## dna::MeshFilter::apply::__anon4464e7f20202

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/MeshFilter.cpp, строка 32 · function

```
dna::MeshFilter::apply::__anon4464e7f20202(std::uint16_t meshIndex, std::uint16_t )
```

Лямбда AST · строки 32–34

```
32 Захват лямбды — [this]
33 Возвращает !extd::contains(passingIndices, meshIndex)
```

<a id="sym-89487"></a>

## dna::MeshFilter::apply

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/MeshFilter.cpp, строка 39 · function

```
void dna::MeshFilter::apply(RawMachineLearnedBehavior & dest)
```

AST · строки 39–43

```
41 Вызывает extd::filter(dest.neuralNetworkToMeshRegion.regionNames, extd::byPosition(passingIndices))
42 Вызывает extd::filter(dest.neuralNetworkToMeshRegion.indices, extd::byPosition(passingIndices))
```

<a id="sym-89488"></a>

## dna::MeshFilter::passes

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/MeshFilter.cpp, строка 45 · function

```
bool dna::MeshFilter::passes(std::uint16_t index) const
```

Возвращает результат extd::contains с аргументами passingIndices, index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–47

```
46 Возвращает extd::contains(passingIndices, index)
```

<a id="sym-89489"></a>

## dna::MeshFilter::MeshFilter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/MeshFilter.h, строка 16 · prototype

```
dna::MeshFilter::MeshFilter(MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0090.md#sym-89482)

<a id="sym-89490"></a>

## dna::MeshFilter::configure

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/MeshFilter.h, строка 17 · prototype

```
void dna::MeshFilter::configure(std::uint16_t meshCount,UnorderedSet<std::uint16_t> allowedMeshIndices)
```

[Разбор связанной реализации](symbols-0090.md#sym-89483)

<a id="sym-89491"></a>

## dna::MeshFilter::apply

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/MeshFilter.h, строка 18 · prototype

```
void dna::MeshFilter::apply(RawDefinition & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89484)

<a id="sym-89492"></a>

## dna::MeshFilter::apply

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/MeshFilter.h, строка 19 · prototype

```
void dna::MeshFilter::apply(RawMachineLearnedBehavior & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89487)

<a id="sym-89493"></a>

## dna::MeshFilter::passes

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/MeshFilter.h, строка 20 · prototype

```
bool dna::MeshFilter::passes(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89488)

<a id="sym-89494"></a>

## dna::remap

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/filters/Remap.h, строка 11 · function

```
void dna::remap(T originalCount,const UnorderedSet<T> & keptIndices,UnorderedMap<T,T> & mapping)
```

AST · строки 11–18

```
12 Цикл — for (T oldIndex{}, newIndex{}; oldIndex < originalCount; ++oldIndex)
13   Если (extd::contains(keptIndices, oldIndex))
14     Вызывает mapping.insert({oldIndex, newIndex})
15     Операция — ++newIndex
```

<a id="sym-89495"></a>

## dna::createLODConstraintFromConfig

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/BinaryStreamReaderImpl.cpp, строка 30 · function

```
LODConstraint dna::createLODConstraintFromConfig(const Configuration & config,MemoryResource * memRes)
```

AST · строки 30–32

```
31 Возвращает (config.lods.size() != 0ul) ? LODConstraint(config.lods, memRes) : LODConstraint(config.maxLOD, config.minLOD, memRes)
```

<a id="sym-89496"></a>

## dna::BinaryStreamReader::~BinaryStreamReader

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/BinaryStreamReaderImpl.cpp, строка 34 · prototype

```
dna::BinaryStreamReader::~BinaryStreamReader()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-89497"></a>

## dna::BinaryStreamReader::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/BinaryStreamReaderImpl.cpp, строка 36 · function

```
BinaryStreamReader * dna::BinaryStreamReader::create(BoundedIOStream * stream,DataLayer layer,UnknownLayerPolicy policy,std::uint16_t maxLOD,MemoryResource * memRes)
```

AST · строки 36–46

```
41 Объявляет — Configuration config = {};
42 Записывает в config.layer значение layer
43 Записывает в config.unknownLayerPolicy значение policy
44 Записывает в config.maxLOD значение maxLOD
45 Возвращает create(stream, config, memRes)
```

<a id="sym-89498"></a>

## dna::BinaryStreamReader::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/BinaryStreamReaderImpl.cpp, строка 48 · function

```
BinaryStreamReader * dna::BinaryStreamReader::create(BoundedIOStream * stream,DataLayer layer,UnknownLayerPolicy policy,std::uint16_t maxLOD,std::uint16_t minLOD,MemoryResource * memRes)
```

AST · строки 48–60

```
54 Объявляет — Configuration config = {};
55 Записывает в config.layer значение layer
56 Записывает в config.unknownLayerPolicy значение policy
57 Записывает в config.maxLOD значение maxLOD
58 Записывает в config.minLOD значение minLOD
59 Возвращает create(stream, config, memRes)
```

<a id="sym-89499"></a>

## dna::BinaryStreamReader::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/BinaryStreamReaderImpl.cpp, строка 62 · function

```
BinaryStreamReader * dna::BinaryStreamReader::create(BoundedIOStream * stream,DataLayer layer,UnknownLayerPolicy policy,std::uint16_t * lods,std::uint16_t lodCount,MemoryResource * memRes)
```

AST · строки 62–73

```
68 Объявляет — Configuration config = {};
69 Записывает в config.layer значение layer
70 Записывает в config.unknownLayerPolicy значение policy
71 Записывает в config.lods значение {lods, lodCount}
72 Возвращает create(stream, config, memRes)
```

<a id="sym-89500"></a>

## dna::BinaryStreamReader::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/BinaryStreamReaderImpl.cpp, строка 75 · function

```
BinaryStreamReader * dna::BinaryStreamReader::create(BoundedIOStream * stream,const Configuration & config,MemoryResource * memRes)
```

AST · строки 75–78

```
76 Объявляет — PolyAllocator<BinaryStreamReaderImpl> alloc{memRes};
77 Возвращает alloc.newObject(stream, config, memRes)
```

<a id="sym-89501"></a>

## dna::BinaryStreamReader::destroy

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/BinaryStreamReaderImpl.cpp, строка 80 · function

```
void dna::BinaryStreamReader::destroy(BinaryStreamReader * instance)
```

AST · строки 80–85

```
82 Объявляет — auto reader = static_cast<BinaryStreamReaderImpl*>(instance);
83 Объявляет — PolyAllocator<BinaryStreamReaderImpl> alloc{reader->getMemoryResource()};
84 Вызывает alloc.deleteObject(reader)
```

<a id="sym-89502"></a>

## dna::BinaryStreamReaderImpl::BinaryStreamReaderImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/BinaryStreamReaderImpl.cpp, строка 87 · function

```
dna::BinaryStreamReaderImpl::BinaryStreamReaderImpl(BoundedIOStream * stream_,const Configuration & config_,MemoryResource * memRes_)
```

AST · строки 87–94

```
87 Инициализирует — : BaseImpl{config_.unknownLayerPolicy, UpgradeFormatPolicy::Disallowed, memRes_}, ReaderImpl{memRes_}, stream{stream_}, archive{stream_, config_.layer, createLODConstraintFromConfig(config_, memRes), memRes_}, config{config_}, lodConstrained{(config.maxLOD != LODLimits::max()) || (config.minLOD != LODLimits::min()) || (config.lods.size() != 0ul)}
93 Пустое тело функции.
```

<a id="sym-89503"></a>

## dna::BinaryStreamReaderImpl::isLODConstrained

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/BinaryStreamReaderImpl.cpp, строка 96 · function

```
bool dna::BinaryStreamReaderImpl::isLODConstrained() const
```

AST · строки 96–98

```
97 Возвращает lodConstrained
```

<a id="sym-89504"></a>

## dna::BinaryStreamReaderImpl::unload

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/BinaryStreamReaderImpl.cpp, строка 100 · function

```
void dna::BinaryStreamReaderImpl::unload(DataLayer layer)
```

AST · строки 100–125

```
101 Если ((layer == DataLayer::All) || (layer == DataLayer::Descriptor))
102   Записывает в dna значение DNA{dna.layers.unknownPolicy, dna.layers.upgradePolicy, memRes}
103 Иначе
103   Если (layer == DataLayer::TwistSwingBehavior)
104     Вызывает dna.unloadTwistSwingBehavior()
105   Иначе
105     Если (layer == DataLayer::RBFBehavior)
106       Вызывает dna.unloadRBFBehavior()
107     Иначе
107       Если (layer == DataLayer::JointBehaviorMetadata)
108         Вызывает dna.unloadJointBehaviorMetadata()
109       Иначе
109         Если (layer == DataLayer::MachineLearnedBehavior)
110           Вызывает dna.unloadMachineLearnedBehavior()
111         Иначе
111           Если ((layer == DataLayer::Geometry) || (layer == DataLayer::GeometryWithoutBlendShapes))
112             Вызывает dna.unloadGeometry()
113           Иначе
113             Если (layer == DataLayer::Behavior)
114               Вызывает dna.unloadRBFBehavior()
115               Вызывает dna.unloadBehavior()
116             Иначе
116               Если (layer == DataLayer::Definition)
117                 Вызывает dna.unloadJointBehaviorMetadata()
118                 Вызывает dna.unloadTwistSwingBehavior()
119                 Вызывает dna.unloadRBFBehavior()
120                 Вызывает dna.unloadMachineLearnedBehavior()
121                 Вызывает dna.unloadGeometry()
122                 Вызывает dna.unloadBehavior()
123                 Вызывает dna.unloadDefinition()
```

<a id="sym-89505"></a>

## dna::BinaryStreamReaderImpl::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/BinaryStreamReaderImpl.cpp, строка 127 · function

```
void dna::BinaryStreamReaderImpl::read()
```

AST · строки 127–167

```
130 Вызывает status.reset()
132 Объявляет — trio::StreamScope scope{stream};
133 Если (!sc::Status::isOk())
134   Завершает вызов без значения
137 Операция — archive >> dna
138 Если (!archive.isOk())
139   Вызывает status.set(InvalidDataError)
140   Завершает вызов без значения
143 Если (!dna.signature.matches())
144   Вызывает status.set(SignatureMismatchError, dna.signature.value.expected.data(), dna.signature.value.got.data())
145   Завершает вызов без значения
147 Если (!dna.version.supported())
148   Вызывает status.set(VersionMismatchError, dna.version.generation, dna.version.version)
149   Завершает вызов без значения
152 Объявляет — const bool isSameCoordSys = (dna.descriptor.coordinateSystem == config.coordinateSystem) && (dna.descriptorExt.rotationSequence == config.rotationSequence) && (dna.descriptorExt.rotationSign == config.rotationSign) && (dna.descriptorExt.faceWindingOrder == config.faceWindingOrder);
156 Если ((config.coordinateSystemTransformPolicy == CoordinateSystemTransformPolicy::Transform) && !isSameCoordSys)
157   Объявляет — CoordinateSystemConverter csc{config.coordinateSystem, config.rotationSequence, config.rotationSign, config.faceWindingOrder, memRes};
162   Вызывает csc.convert(dna)
166 Вызывает cache.populate(this)
```

<a id="sym-89506"></a>

## dna::BinaryStreamReaderImpl::BinaryStreamReaderImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/BinaryStreamReaderImpl.h, строка 17 · prototype

```
dna::BinaryStreamReaderImpl::BinaryStreamReaderImpl(BoundedIOStream * stream_,const Configuration & config_,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0090.md#sym-89502)

<a id="sym-89507"></a>

## dna::BinaryStreamReaderImpl::unload

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/BinaryStreamReaderImpl.h, строка 19 · prototype

```
void dna::BinaryStreamReaderImpl::unload(DataLayer layer)
```

[Разбор связанной реализации](symbols-0090.md#sym-89504)

<a id="sym-89508"></a>

## dna::BinaryStreamReaderImpl::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/BinaryStreamReaderImpl.h, строка 20 · prototype

```
void dna::BinaryStreamReaderImpl::read()
```

[Разбор связанной реализации](symbols-0090.md#sym-89505)

<a id="sym-89509"></a>

## dna::BinaryStreamReaderImpl::isLODConstrained

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/BinaryStreamReaderImpl.h, строка 21 · prototype

```
bool dna::BinaryStreamReaderImpl::isLODConstrained() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89503)

<a id="sym-89510"></a>

## dna::BinaryStreamWriter::~BinaryStreamWriter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/BinaryStreamWriterImpl.cpp, строка 28 · prototype

```
dna::BinaryStreamWriter::~BinaryStreamWriter()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-89511"></a>

## dna::BinaryStreamWriter::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/BinaryStreamWriterImpl.cpp, строка 30 · function

```
BinaryStreamWriter * dna::BinaryStreamWriter::create(BoundedIOStream * stream,MemoryResource * memRes)
```

AST · строки 30–33

```
31 Объявляет — PolyAllocator<BinaryStreamWriterImpl> alloc{memRes};
32 Возвращает alloc.newObject(stream, memRes)
```

<a id="sym-89512"></a>

## dna::BinaryStreamWriter::destroy

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/BinaryStreamWriterImpl.cpp, строка 35 · function

```
void dna::BinaryStreamWriter::destroy(BinaryStreamWriter * instance)
```

AST · строки 35–40

```
37 Объявляет — auto writer = static_cast<BinaryStreamWriterImpl*>(instance);
38 Объявляет — PolyAllocator<BinaryStreamWriterImpl> alloc{writer->getMemoryResource()};
39 Вызывает alloc.deleteObject(writer)
```

<a id="sym-89513"></a>

## dna::BinaryStreamWriterImpl::BinaryStreamWriterImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/BinaryStreamWriterImpl.cpp, строка 42 · function

```
dna::BinaryStreamWriterImpl::BinaryStreamWriterImpl(BoundedIOStream * stream_,MemoryResource * memRes_)
```

AST · строки 42–47

```
42 Инициализирует — : BaseImpl{UnknownLayerPolicy::Preserve, UpgradeFormatPolicy::Allowed, memRes_}, WriterImpl{memRes_}, stream{stream_}, archive{stream_}
46 Пустое тело функции.
```

<a id="sym-89514"></a>

## dna::BinaryStreamWriterImpl::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/BinaryStreamWriterImpl.cpp, строка 49 · function

```
void dna::BinaryStreamWriterImpl::write()
```

AST · строки 49–54

```
50 Вызывает stream->open()
51 Операция — archive << dna
52 Вызывает archive.sync()
53 Вызывает stream->close()
```

<a id="sym-89515"></a>

## dna::BinaryStreamWriterImpl::setFrom

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/BinaryStreamWriterImpl.cpp, строка 56 · function

```
void dna::BinaryStreamWriterImpl::setFrom(const BinaryStreamReader * source,DataLayer layer,UnknownLayerPolicy policy,MemoryResource * memRes_)
```

AST · строки 56–62

```
60 Объявляет — auto reader = const_cast<BinaryStreamReaderImpl*>(static_cast<const BinaryStreamReaderImpl*>(source));
61 Вызывает reader->rawCopyInto(dna, layer, policy, memRes_)
```

<a id="sym-89516"></a>

## dna::BinaryStreamWriterImpl::setFrom

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/BinaryStreamWriterImpl.cpp, строка 65 · function

```
void dna::BinaryStreamWriterImpl::setFrom(const JSONStreamReader * source,DataLayer layer,UnknownLayerPolicy policy,MemoryResource * memRes_)
```

AST · строки 65–71

```
69 Объявляет — auto reader = const_cast<JSONStreamReaderImpl*>(static_cast<const JSONStreamReaderImpl*>(source));
70 Вызывает reader->rawCopyInto(dna, layer, policy, memRes_)
```

<a id="sym-89517"></a>

## dna::BinaryStreamWriterImpl::BinaryStreamWriterImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/BinaryStreamWriterImpl.h, строка 18 · prototype

```
dna::BinaryStreamWriterImpl::BinaryStreamWriterImpl(BoundedIOStream * stream_,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0090.md#sym-89513)

<a id="sym-89518"></a>

## dna::BinaryStreamWriterImpl::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/BinaryStreamWriterImpl.h, строка 20 · prototype

```
void dna::BinaryStreamWriterImpl::write()
```

[Разбор связанной реализации](symbols-0090.md#sym-89514)

<a id="sym-89519"></a>

## dna::BinaryStreamWriterImpl::setFrom

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/BinaryStreamWriterImpl.h, строка 23 · prototype

```
void dna::BinaryStreamWriterImpl::setFrom(const BinaryStreamReader * source,DataLayer layer,UnknownLayerPolicy policy,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0090.md#sym-89515)

<a id="sym-89520"></a>

## dna::BinaryStreamWriterImpl::setFrom

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/BinaryStreamWriterImpl.h, строка 25 · prototype

```
void dna::BinaryStreamWriterImpl::setFrom(const JSONStreamReader * source,DataLayer layer,UnknownLayerPolicy policy,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0090.md#sym-89516)

<a id="sym-89521"></a>

## dna::removeByIndex

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 33 · function

```
void dna::removeByIndex(TContainer & container,std::size_t index)
```

AST · строки 33–39

```
34 Вызывает assert(index < container.size())
35 Цикл — for (std::size_t i = index; i < (container.size() - 1ul); ++i)
36   Записывает в container[i] значение container[i + 1ul]
38 Вызывает container.resize(container.size() - 1ul)
```

<a id="sym-89522"></a>

## dna::FilteredBinaryInputArchive::FilteredBinaryInputArchive

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 41 · function

```
dna::FilteredBinaryInputArchive::FilteredBinaryInputArchive(BoundedIOStream * stream_,DataLayer layer_,LODConstraint && lodConstraint_,MemoryResource * memRes_)
```

AST · строки 41–57

```
44 Инициализирует — : AnimatedMapFilter{memRes_}, BlendShapeFilter{memRes_}, JointFilter{memRes_}, MeshFilter{memRes_}, BaseArchive{this, stream_}, stream{stream_}, memRes{memRes_}, layerBitmask{computeDataLayerBitmask(layer_)}, lodConstraint{std::move(lodConstraint_)}, loadedControls(memRes), unconstrainedLODCount{}, malformed{false}
56 Пустое тело функции.
```

<a id="sym-89523"></a>

## dna::FilteredBinaryInputArchive::isOk

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 59 · function

```
bool dna::FilteredBinaryInputArchive::isOk()
```

AST · строки 59–61

```
60 Возвращает !malformed && sc::Status::isOk()
```

<a id="sym-89524"></a>

## dna::FilteredBinaryInputArchive::boundSize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 63 · function

```
std::size_t dna::FilteredBinaryInputArchive::boundSize(std::size_t size)
```

AST · строки 63–76

```
64 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
65   Операция — #pragma GCC diagnostic push
66   Операция — #pragma GCC diagnostic ignored "-Wuseless-cast"
68 Если (static_cast<std::uint64_t>(size) > stream->size())
69   Записывает в malformed значение true
70   Возвращает 0ul
72 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
73   Операция — #pragma GCC diagnostic pop
75 Возвращает size
```

<a id="sym-89525"></a>

## dna::FilteredBinaryInputArchive::processSubset

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 79 · function

```
void dna::FilteredBinaryInputArchive::processSubset(TContainer & dest,std::size_t offset,std::size_t size)
```

AST · строки 79–90

```
80 Операция — using ElementType = typename TContainer::value_type;
81 Объявляет — const auto availableSize = processSize();
82 Вызывает assert(offset + size <= availableSize)
83 Объявляет — const auto startPosition = stream->tell();
85 Вызывает stream->seek(startPosition + offset * sizeof(ElementType))
87 Вызывает BaseArchive::processElements(dest, size)
89 Вызывает stream->seek(startPosition + availableSize * sizeof(ElementType))
```

<a id="sym-89526"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 92 · function

```
void dna::FilteredBinaryInputArchive::process(RawDescriptor & dest)
```

AST · строки 92–103

```
93 Вызывает BaseArchive::process(dest)
94 Записывает в malformed значение malformed || (dest.lodCount > LODLimits::count())
95 Если (malformed)
96   Завершает вызов без значения
99 Вызывает lodConstraint.clampTo(dest.lodCount)
100 Записывает в unconstrainedLODCount значение dest.lodCount
101 Записывает в dest.maxLOD значение static_cast<std::uint16_t>(dest.maxLOD + lodConstraint.getMaxLOD())
102 Записывает в dest.lodCount значение lodConstraint.getLODCount()
```

<a id="sym-89527"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 105 · function

```
void dna::FilteredBinaryInputArchive::process(RawDefinition & dest)
```

AST · строки 105–152

```
106 Если (malformed)
107   Завершает вызов без значения
110 Если (!contains(layerBitmask, DataLayerBitmask::Definition))
111   Завершает вызов без значения
114 Вызывает BaseArchive::process(dest)
116 Вызывает loadedControls.resize(dest.rawControlNames.size(), true)
119 Если (!lodConstraint.hasImpactOn(unconstrainedLODCount))
120   Завершает вызов без значения
125 Объявляет — Vector<std::uint16_t> jointsNotInLOD0{memRes};
126 Объявляет — const auto jointIndicesForLOD0 = dest.lodJointMapping.getIndices(0);
127 Цикл — for (std::uint16_t idx = 0; idx < dest.jointNames.size(); ++idx)
128   Если (std::find(jointIndicesForLOD0.begin(), jointIndicesForLOD0.end(), idx) == jointIndicesForLOD0.end())
129     Вызывает jointsNotInLOD0.push_back(idx)
134 Вызывает dest.lodMeshMapping.discardLODs(lodConstraint)
135 Вызывает dest.lodJointMapping.discardLODs(lodConstraint)
136 Вызывает dest.lodBlendShapeMapping.discardLODs(lodConstraint)
137 Вызывает dest.lodAnimatedMapMapping.discardLODs(lodConstraint)
138 Вызывает MeshFilter::configure(static_cast<std::uint16_t>(dest.meshNames.size()), dest.lodMeshMapping.getCombinedDistinctIndices(memRes))
140 Вызывает MeshFilter::apply(dest)
141 Объявляет — auto allowedJointIndices = dest.lodJointMapping.getCombinedDistinctIndices(memRes);
143 Вызывает allowedJointIndices.insert(jointsNotInLOD0.begin(), jointsNotInLOD0.end())
144 Вызывает JointFilter::configure(static_cast<std::uint16_t>(dest.jointNames.size()), allowedJointIndices)
145 Вызывает JointFilter::apply(dest)
146 Вызывает BlendShapeFilter::configure(static_cast<std::uint16_t>(dest.blendShapeChannelNames.size()), dest.lodBlendShapeMapping.getCombinedDistinctIndices(memRes))
148 Вызывает BlendShapeFilter::apply(dest)
149 Вызывает AnimatedMapFilter::configure(static_cast<std::uint16_t>(dest.animatedMapNames.size()), dest.lodAnimatedMapMapping.getCombinedDistinctIndices(memRes))
151 Вызывает AnimatedMapFilter::apply(dest)
```

<a id="sym-89528"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 154 · function

```
void dna::FilteredBinaryInputArchive::process(RawControls & dest)
```

AST · строки 154–157

```
155 Вызывает BaseArchive::process(dest)
156 Вызывает loadedControls.resize(loadedControls.size() + dest.psdCount, true)
```

<a id="sym-89529"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 159 · function

```
void dna::FilteredBinaryInputArchive::process(RawJoints & dest)
```

AST · строки 159–203

```
160 Вызывает process(dest.rowCount)
161 Вызывает process(dest.colCount)
162 Если (!lodConstraint.hasImpactOn(unconstrainedLODCount))
163   Вызывает process(dest.jointGroups)
164   Завершает вызов без значения
167 Объявляет — const auto jointGroupCount = processSize();
168 Вызывает dest.jointGroups.reserve(jointGroupCount)
169 Цикл — for (std::size_t i = 0ul; i < jointGroupCount; ++i)
170   Объявляет — RawJointGroup jointGroup{memRes};
171   Вызывает process(jointGroup.lods)
173   Вызывает lodConstraint.applyTo(jointGroup.lods)
175   Объявляет — const auto jointGroupRowCount = (jointGroup.lods.empty() ? static_cast<std::uint16_t>(0) : jointGroup.lods[0]);
176   Если (jointGroupRowCount != 0u)
177     Вызывает process(jointGroup.inputIndices)
178   Иначе
179     Вызывает processSubset(jointGroup.inputIndices, 0ul, 0ul)
181   Объявляет — const auto jointGroupColumnCount = jointGroup.inputIndices.size();
183   Вызывает processSubset(jointGroup.outputIndices, 0ul, jointGroupRowCount)
185   Перебор — for (auto& attrIdx : jointGroup.outputIndices)
186     Объявляет — const auto jntIdx = static_cast<std::uint16_t>(attrIdx / jointAttributeCount);
187     Объявляет — const auto relAttrIdx = attrIdx - (jntIdx * jointAttributeCount);
188     Записывает в attrIdx значение static_cast<std::uint16_t>(JointFilter::remapped(jntIdx) * jointAttributeCount + relAttrIdx)
191   Вызывает processSubset(jointGroup.values, 0ul, jointGroupRowCount * jointGroupColumnCount)
193   Вызывает process(jointGroup.jointIndices)
194   Вызывает extd::filter(jointGroup.jointIndices, [this](std::uint16_t jntIdx, std::size_t /*unused*/) { return JointFilter::passes(jntIdx); })
196   Перебор — for (auto& jntIdx : jointGroup.jointIndices)
197     Записывает в jntIdx значение JointFilter::remapped(jntIdx)
200   Вызывает dest.jointGroups.push_back(std::move(jointGroup))
202 Записывает в dest.rowCount значение static_cast<std::uint16_t>(JointFilter::filteredJointCount() * jointAttributeCount)
```

<a id="sym-89530"></a>

## dna::FilteredBinaryInputArchive::process::__anon328235b80102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 195 · function

```
dna::FilteredBinaryInputArchive::process::__anon328235b80102(std::uint16_t jntIdx, std::size_t )
```

Лямбда AST · строки 195–195

```
195 Захват лямбды — [this]
195 Возвращает JointFilter::passes(jntIdx)
```

<a id="sym-89531"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 205 · function

```
void dna::FilteredBinaryInputArchive::process(RawBlendShapeChannels & dest)
```

AST · строки 205–217

```
206 Вызывает process(dest.lods)
207 Если (!lodConstraint.hasImpactOn(unconstrainedLODCount))
208   Вызывает process(dest.inputIndices)
209   Вызывает process(dest.outputIndices)
210   Завершает вызов без значения
213 Вызывает lodConstraint.applyTo(dest.lods)
214 Объявляет — const auto count = (dest.lods.empty() ? static_cast<std::uint16_t>(0) : dest.lods[0]);
215 Вызывает processSubset(dest.inputIndices, 0ul, count)
216 Вызывает processSubset(dest.outputIndices, 0ul, count)
```

<a id="sym-89532"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 219 · function

```
void dna::FilteredBinaryInputArchive::process(RawAnimatedMaps & dest)
```

AST · строки 219–234

```
220 Вызывает process(dest.lods)
221 Если (!lodConstraint.hasImpactOn(unconstrainedLODCount))
222   Вызывает process(dest.conditionals)
223   Завершает вызов без значения
226 Вызывает lodConstraint.applyTo(dest.lods)
227 Объявляет — const auto rowCount = (dest.lods.empty() ? static_cast<std::uint16_t>(0) : dest.lods[0]);
228 Вызывает processSubset(dest.conditionals.inputIndices, 0ul, rowCount)
229 Вызывает processSubset(dest.conditionals.outputIndices, 0ul, rowCount)
230 Вызывает processSubset(dest.conditionals.fromValues, 0ul, rowCount)
231 Вызывает processSubset(dest.conditionals.toValues, 0ul, rowCount)
232 Вызывает processSubset(dest.conditionals.slopeValues, 0ul, rowCount)
233 Вызывает processSubset(dest.conditionals.cutValues, 0ul, rowCount)
```

<a id="sym-89533"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 236 · function

```
void dna::FilteredBinaryInputArchive::process(terse::Versioned<RawGeometry,terse::Version<FileVersion::v21>> && dest)
```

Передаёт управление process с аргументами dest. Сам вызов записан как отдельная инструкция.

AST · строки 236–238

```
237 Вызывает process(dest)
```

<a id="sym-89534"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 240 · function

```
void dna::FilteredBinaryInputArchive::process(terse::Versioned<RawGeometry,terse::Version<FileVersion::v21>> & dest)
```

AST · строки 240–282

```
241 Если (malformed)
242   Завершает вызов без значения
245 Если (!contains(layerBitmask, DataLayerBitmask::GeometryRest))
250   Объявляет — const auto meshCount = processSize();
251   Объявляет — decltype(RawMesh::offset) meshOffset{};
252   Объявляет — decltype(RawMesh::offsetMarker) meshMarker{meshOffset};
253   Цикл — for (std::uint16_t i = {}; i < meshCount; ++i)
254     Вызывает process(meshOffset)
255     Вызывает process(meshMarker)
257   Завершает вызов без значения
260 Если (!lodConstraint.hasImpactOn(unconstrainedLODCount))
261   Вызывает process(dest.data.meshes)
262   Завершает вызов без значения
266 Объявляет — const auto meshCount = processSize();
267 Вызывает dest.data.meshes.reserve(meshCount)
268 Цикл — for (std::uint16_t i = {}; i < meshCount; ++i)
270   Если (MeshFilter::passes(i))
271     Объявляет — RawMesh mesh{memRes};
272     Вызывает process(mesh)
273     Вызывает dest.data.meshes.push_back(std::move(mesh))
274   Иначе
276     Объявляет — decltype(RawMesh::offset) meshOffset{};
277     Объявляет — decltype(RawMesh::offsetMarker) meshOffsetMarker{meshOffset};
278     Вызывает process(meshOffset)
279     Вызывает process(meshOffsetMarker)
```

<a id="sym-89535"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 284 · function

```
void dna::FilteredBinaryInputArchive::process(terse::Versioned<RawGeometry,terse::Version<FileVersion::v22>> && dest)
```

Передаёт управление process с аргументами dest. Сам вызов записан как отдельная инструкция.

AST · строки 284–286

```
285 Вызывает process(dest)
```

<a id="sym-89536"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 288 · function

```
void dna::FilteredBinaryInputArchive::process(terse::Versioned<RawGeometry,terse::Version<FileVersion::v22>> & dest)
```

AST · строки 288–320

```
289 Если (malformed)
290   Завершает вызов без значения
293 Если (!contains(layerBitmask, DataLayerBitmask::GeometryRest))
294   Завершает вызов без значения
297 Если (!lodConstraint.hasImpactOn(unconstrainedLODCount))
298   Вызывает process(dest.data.meshes)
299   Завершает вызов без значения
302 Объявляет — const auto meshCount = processSize();
303 Вызывает dest.data.meshes.reserve(meshCount)
304 Цикл — for (std::uint16_t i = {}; i < meshCount; ++i)
306   Если (MeshFilter::passes(i))
307     Объявляет — RawMesh mesh{memRes};
308     Вызывает process(mesh)
309     Вызывает dest.data.meshes.push_back(std::move(mesh))
310   Иначе
312     Объявляет — decltype(RawMesh::size) meshSize{};
313     Объявляет — decltype(RawMesh::baseMarker) meshBase{};
314     Объявляет — decltype(RawMesh::sizeMarker) meshSizeMarker{meshSize, meshBase};
315     Вызывает process(meshSize)
316     Вызывает process(meshBase)
317     Вызывает process(meshSizeMarker)
```

<a id="sym-89537"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 322 · function

```
void dna::FilteredBinaryInputArchive::process(Vector<RawBlendShapeTarget> & dest)
```

AST · строки 322–331

```
323 Если (contains(layerBitmask, DataLayerBitmask::GeometryBlendShapesOnly))
324   Вызывает BaseArchive::process(dest)
325   Если (lodConstraint.hasImpactOn(unconstrainedLODCount))
326     Вызывает extd::filter(dest, [this](const RawBlendShapeTarget& bst, std::size_t /*unused*/) { return BlendShapeFilter::passes(bst.blendShapeChannelIndex); })
```

<a id="sym-89538"></a>

## dna::FilteredBinaryInputArchive::process::__anon328235b80202

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 326 · function

```
dna::FilteredBinaryInputArchive::process::__anon328235b80202(const RawBlendShapeTarget& bst, std::size_t )
```

Лямбда AST · строки 326–328

```
326 Захват лямбды — [this]
327 Возвращает BlendShapeFilter::passes(bst.blendShapeChannelIndex)
```

<a id="sym-89539"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 333 · function

```
void dna::FilteredBinaryInputArchive::process(RawVertexSkinWeights & dest)
```

AST · строки 333–341

```
334 Вызывает process(dest.weights)
335 Вызывает process(dest.jointIndices)
337 Если (lodConstraint.hasImpactOn(unconstrainedLODCount))
338   Вызывает assert(dest.weights.size() == dest.jointIndices.size())
339   Вызывает JointFilter::apply(dest)
```

<a id="sym-89540"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 343 · function

```
void dna::FilteredBinaryInputArchive::process(RawMachineLearnedBehavior & dest)
```

AST · строки 343–405

```
344 Если (malformed)
345   Завершает вызов без значения
348 Если (contains(layerBitmask, DataLayerBitmask::MachineLearnedBehavior))
349   Вызывает process(dest.mlControlNames)
350   Вызывает process(dest.lodNeuralNetworkMapping)
351   Вызывает process(dest.neuralNetworkToMeshRegion)
353   Вызывает loadedControls.resize(loadedControls.size() + dest.mlControlNames.size(), true)
355   Если (!lodConstraint.hasImpactOn(unconstrainedLODCount))
356     Вызывает process(dest.neuralNetworks)
357     Завершает вызов без значения
361   Вызывает MeshFilter::apply(dest)
364   Объявляет — const auto neuralNetCount = static_cast<std::uint16_t>(processSize());
366   Вызывает dest.lodNeuralNetworkMapping.discardLODs(lodConstraint)
367   Объявляет — const auto passingNetIndices = dest.lodNeuralNetworkMapping.getCombinedDistinctIndices(memRes);
368   Объявляет — UnorderedMap<std::uint16_t, std::uint16_t> remappedIndicesLocal{memRes};
369   Вызывает remap(neuralNetCount, passingNetIndices, remappedIndicesLocal)
370   Вызывает dest.lodNeuralNetworkMapping.mapIndices( [&remappedIndicesLocal](std::uint16_t value) { return remappedIndicesLocal.at(value); })
374   Перебор — for (auto& mesh : dest.neuralNetworkToMeshRegion.indices)
375     Перебор — for (auto& region : mesh)
376       Вызывает extd::filter(region, extd::byValue(passingNetIndices))
377       Перебор — for (auto& netIndex : region)
378         Записывает в netIndex значение remappedIndicesLocal.at(netIndex)
383   Вызывает dest.neuralNetworks.reserve(passingNetIndices.size())
384   Цикл — for (std::uint16_t i = {}; i < neuralNetCount; ++i)
387     Если (extd::contains(passingNetIndices, i))
388       Объявляет — RawNeuralNetwork neuralNetwork{memRes};
389       Вызывает process(neuralNetwork)
390       Вызывает dest.neuralNetworks.push_back(std::move(neuralNetwork))
391     Иначе
393       Объявляет — decltype(RawNeuralNetwork::size) netSize{};
394       Объявляет — decltype(RawNeuralNetwork::baseMarker) netBase{};
395       Объявляет — decltype(RawNeuralNetwork::sizeMarker) netSizeMarker{netSize, netBase};
396       Вызывает process(netSize)
397       Вызывает process(netBase)
398       Вызывает process(netSizeMarker)
401 Иначе
402   Объявляет — const auto mlControlCount = processSize();
403   Вызывает loadedControls.resize(loadedControls.size() + mlControlCount, false)
```

<a id="sym-89541"></a>

## dna::FilteredBinaryInputArchive::process::__anon328235b80302

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 371 · function

```
dna::FilteredBinaryInputArchive::process::__anon328235b80302(std::uint16_t value)
```

Лямбда AST · строки 371–371

```
371 Захват лямбды — [&remappedIndicesLocal]
371 Возвращает remappedIndicesLocal.at(value)
```

<a id="sym-89542"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 407 · function

```
void dna::FilteredBinaryInputArchive::process(RawMachineLearnedBehaviorExt & dest)
```

AST · строки 407–462

```
408 Если (malformed)
409   Завершает вызов без значения
412 Если (contains(layerBitmask, DataLayerBitmask::MachineLearnedBehavior))
413   Вызывает process(dest.mlbTypeData)
414   Вызывает process(dest.mlbJoints)
416   Если (!lodConstraint.hasImpactOn(unconstrainedLODCount))
417     Завершает вызов без значения
420   Перебор — for (auto& mlbType : dest.mlbTypeData)
421     Вызывает assert(mlbType.operations.size() == mlbType.lodMLOperationMappings.size())
422     Цикл — for (std::size_t mlOperationSetIndex = {}; mlOperationSetIndex < mlbType.operations.size(); ++mlOperationSetIndex)
423       Объявляет — auto& lodMapping = mlbType.lodMLOperationMappings[mlOperationSetIndex];
424       Объявляет — auto& mlOperations = mlbType.operations[mlOperationSetIndex];
426       Объявляет — const auto mlOperationCount = static_cast<std::uint16_t>(mlOperations.size());
427       Вызывает lodMapping.discardLODs(lodConstraint)
428       Объявляет — const auto distinctIndices = lodMapping.getCombinedDistinctIndices(memRes);
429       Объявляет — UnorderedMap<std::uint16_t, std::uint16_t> remappedIndicesLocal{memRes};
430       Вызывает remap(mlOperationCount, distinctIndices, remappedIndicesLocal)
431       Вызывает lodMapping.mapIndices([&remappedIndicesLocal](std::uint16_t value) { return remappedIndicesLocal.at(value); })
433       Вызывает extd::filter(mlOperations, [&distinctIndices](const RawMLOperation& operation, std::size_t index) { if (!extd::contains(distinctIndices, index)) { if (operation.operationType == static_cast<std::uint16_t>(MachineLearnedBehaviorOperationType::MLP)) { assert(operation.parameters.size() == 1ul); } return false; } return true; })
443       Цикл — for (std::size_t mlNextOperationSetIndex = mlOperationSetIndex + 1; mlNextOperationSetIndex < mlbType.operations.size(); ++mlNextOperationSetIndex)
446         Перебор — for (auto& operation : mlbType.operations[mlNextOperationSetIndex])
447           Цикл — for (std::size_t i = {}; i < operation.mlOperationDependencyIndices.size(); ++i)
448             Если (operation.mlOperationSetDependencyIndices[i] == mlOperationSetIndex)
449               Объявляет — auto it = remappedIndicesLocal.find(operation.mlOperationDependencyIndices[i]);
450               Если (it != remappedIndicesLocal.end())
451                 Записывает в operation.mlOperationDependencyIndices[i] значение it->second
460   Вызывает JointFilter::apply(dest.mlbJoints)
```

<a id="sym-89543"></a>

## dna::FilteredBinaryInputArchive::process::__anon328235b80402

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 431 · function

```
dna::FilteredBinaryInputArchive::process::__anon328235b80402(std::uint16_t value)
```

Лямбда AST · строки 431–431

```
431 Захват лямбды — [&remappedIndicesLocal]
431 Возвращает remappedIndicesLocal.at(value)
```

<a id="sym-89544"></a>

## dna::FilteredBinaryInputArchive::process::__anon328235b80502

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 433 · function

```
dna::FilteredBinaryInputArchive::process::__anon328235b80502(const RawMLOperation& operation, std::size_t index)
```

Лямбда AST · строки 433–441

```
433 Захват лямбды — [&distinctIndices]
434 Если (!extd::contains(distinctIndices, index))
435   Если (operation.operationType == static_cast<std::uint16_t>(MachineLearnedBehaviorOperationType::MLP))
436     Вызывает assert(operation.parameters.size() == 1ul)
438   Возвращает false
440 Возвращает true
```

<a id="sym-89545"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 464 · function

```
void dna::FilteredBinaryInputArchive::process(DNA & dest)
```

AST · строки 464–470

```
465 Вызывает BaseArchive::process(dest)
467 Если ((dest.layers.unknownPolicy == UnknownLayerPolicy::Ignore) && (!loadedControls.empty()))
468   Вызывает removeUnreferencedBlendShapes(dest)
```

<a id="sym-89546"></a>

## dna::FilteredBinaryInputArchive::removeUnreferencedBlendShapes

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 472 · function

```
void dna::FilteredBinaryInputArchive::removeUnreferencedBlendShapes(DNA & dest)
```

AST · строки 472–510

```
473 Объявляет — auto& bsc = dest.behavior.blendShapeChannels;
475 Объявляет — const auto originalLODs = bsc.lods;
476 Объявляет — Vector<std::uint16_t> unreferencedChannels{memRes};
477 Цикл — for (std::size_t iPlusOne = bsc.inputIndices.size(); iPlusOne > 0ul; --iPlusOne)
478   Объявляет — const auto i = iPlusOne - 1ul;
479   Объявляет — const auto controlIndex = bsc.inputIndices[i];
480   Если ((controlIndex > loadedControls.size()) || (!loadedControls[controlIndex]))
481     Вызывает unreferencedChannels.push_back(bsc.outputIndices[i])
483     Вызывает removeByIndex(bsc.inputIndices, i)
484     Вызывает removeByIndex(bsc.outputIndices, i)
485     Цикл — for (std::uint16_t lod = {}; lod < bsc.lods.size(); ++lod)
486       Если (i < originalLODs[lod])
487         Операция — --bsc.lods[lod]
494 Вызывает dest.definition.lodBlendShapeMapping.filterIndices( [&unreferencedChannels](std::uint16_t index) { return !extd::contains(unreferencedChannels, index); })
497 Вызывает BlendShapeFilter::configure(static_cast<std::uint16_t>(dest.definition.blendShapeChannelNames.size()), dest.definition.lodBlendShapeMapping.getCombinedDistinctIndices(memRes))
499 Вызывает BlendShapeFilter::apply(dest.definition)
502 Перебор — for (auto& outputIdx : bsc.outputIndices)
503   Записывает в outputIdx значение BlendShapeFilter::remapped(outputIdx)
507 Перебор — for (auto& mesh : dest.geometry.meshes)
508   Вызывает BlendShapeFilter::apply(mesh)
```

<a id="sym-89547"></a>

## dna::FilteredBinaryInputArchive::removeUnreferencedBlendShapes::__anon328235b80602

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 495 · function

```
dna::FilteredBinaryInputArchive::removeUnreferencedBlendShapes::__anon328235b80602(std::uint16_t index)
```

Лямбда AST · строки 495–495

```
495 Захват лямбды — [&unreferencedChannels]
495 Возвращает !extd::contains(unreferencedChannels, index)
```

<a id="sym-89548"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 512 · function

```
void dna::FilteredBinaryInputArchive::process(RawRBFBehavior & dest)
```

AST · строки 512–556

```
513 Если (malformed)
514   Завершает вызов без значения
517 Если (!contains(layerBitmask, DataLayerBitmask::RBFBehavior))
518   Завершает вызов без значения
521 Вызывает process(dest.lodSolverMapping)
522 Если (!lodConstraint.hasImpactOn(unconstrainedLODCount))
523   Вызывает process(dest.solvers)
524   Вызывает process(dest.poses)
525   Завершает вызов без значения
529 Объявляет — const auto solverCount = static_cast<std::uint16_t>(processSize());
530 Вызывает dest.lodSolverMapping.discardLODs(lodConstraint)
532 Объявляет — const auto passingSolverIndices = dest.lodSolverMapping.getCombinedDistinctIndices(memRes);
533 Объявляет — UnorderedMap<std::uint16_t, std::uint16_t> remappedIndicesLocal{memRes};
534 Вызывает remap(solverCount, passingSolverIndices, remappedIndicesLocal)
535 Вызывает dest.lodSolverMapping.mapIndices([&remappedIndicesLocal](std::uint16_t value) { return remappedIndicesLocal.at(value); })
537 Вызывает dest.solvers.reserve(passingSolverIndices.size())
538 Цикл — for (std::uint16_t i = {}; i < solverCount; ++i)
541   Если (extd::contains(passingSolverIndices, i))
542     Объявляет — RawRBFSolver solver{memRes};
543     Вызывает process(solver)
544     Вызывает dest.solvers.push_back(std::move(solver))
545   Иначе
547     Объявляет — decltype(RawRBFSolver::size) solverSize{};
548     Объявляет — decltype(RawRBFSolver::baseMarker) solverBase{};
549     Объявляет — decltype(RawRBFSolver::sizeMarker) solverSizeMarker{solverSize, solverBase};
550     Вызывает process(solverSize)
551     Вызывает process(solverBase)
552     Вызывает process(solverSizeMarker)
555 Вызывает process(dest.poses)
```

<a id="sym-89549"></a>

## dna::FilteredBinaryInputArchive::process::__anon328235b80702

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 535 · function

```
dna::FilteredBinaryInputArchive::process::__anon328235b80702(std::uint16_t value)
```

Лямбда AST · строки 535–535

```
535 Захват лямбды — [&remappedIndicesLocal]
535 Возвращает remappedIndicesLocal.at(value)
```

<a id="sym-89550"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 558 · function

```
void dna::FilteredBinaryInputArchive::process(RawRBFBehaviorExt & dest)
```

AST · строки 558–571

```
559 Если (malformed)
560   Завершает вызов без значения
563 Если (contains(layerBitmask, DataLayerBitmask::RBFBehavior))
564   Вызывает process(dest.poseControlNames)
565   Вызывает process(dest.poses)
566   Вызывает loadedControls.resize(loadedControls.size() + dest.poseControlNames.size(), true)
567 Иначе
568   Объявляет — const auto poseControlCount = processSize();
569   Вызывает loadedControls.resize(loadedControls.size() + poseControlCount, false)
```

<a id="sym-89551"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 573 · function

```
void dna::FilteredBinaryInputArchive::process(RawJointBehaviorMetadata & dest)
```

AST · строки 573–587

```
574 Если (malformed)
575   Завершает вызов без значения
577 Если (!contains(layerBitmask, DataLayerBitmask::JointBehaviorMetadata))
578   Завершает вызов без значения
581 Вызывает BaseArchive::process(dest)
583 Если (!lodConstraint.hasImpactOn(unconstrainedLODCount))
584   Завершает вызов без значения
586 Вызывает JointFilter::apply(dest)
```

<a id="sym-89552"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.cpp, строка 589 · function

```
void dna::FilteredBinaryInputArchive::process(RawTwistSwingBehavior & dest)
```

AST · строки 589–603

```
590 Если (malformed)
591   Завершает вызов без значения
593 Если (!contains(layerBitmask, DataLayerBitmask::TwistSwingBehavior))
594   Завершает вызов без значения
597 Вызывает BaseArchive::process(dest)
599 Если (!lodConstraint.hasImpactOn(unconstrainedLODCount))
600   Завершает вызов без значения
602 Вызывает JointFilter::apply(dest)
```

<a id="sym-89553"></a>

## dna::FilteredBinaryInputArchive::FilteredBinaryInputArchive

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 39 · prototype

```
dna::FilteredBinaryInputArchive::FilteredBinaryInputArchive(BoundedIOStream * stream_,DataLayer layer_,LODConstraint && lodConstraint,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0090.md#sym-89522)

<a id="sym-89554"></a>

## dna::FilteredBinaryInputArchive::isOk

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 44 · prototype

```
bool dna::FilteredBinaryInputArchive::isOk()
```

[Разбор связанной реализации](symbols-0090.md#sym-89523)

<a id="sym-89555"></a>

## dna::FilteredBinaryInputArchive::boundSize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 46 · prototype

```
std::size_t dna::FilteredBinaryInputArchive::boundSize(std::size_t size)
```

[Разбор связанной реализации](symbols-0090.md#sym-89524)

<a id="sym-89556"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 49 · prototype

```
void dna::FilteredBinaryInputArchive::process(RawDescriptor & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89526)

<a id="sym-89557"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 50 · prototype

```
void dna::FilteredBinaryInputArchive::process(RawDefinition & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89527)

<a id="sym-89558"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 53 · function

```
void dna::FilteredBinaryInputArchive::process(terse::Versioned<RawBehavior,AnyVersion> & dest)
```

AST · строки 53–61

```
54 Если (malformed)
55   Завершает вызов без значения
58 Если (contains(layerBitmask, DataLayerBitmask::Behavior))
59   Вызывает BaseArchive::process(std::move(dest))
```

<a id="sym-89559"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 64 · function

```
void dna::FilteredBinaryInputArchive::process(terse::Versioned<RawBehavior,AnyVersion> && dest)
```

Передаёт управление process с аргументами dest. Сам вызов записан как отдельная инструкция.

AST · строки 64–66

```
65 Вызывает process(dest)
```

<a id="sym-89560"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 68 · prototype

```
void dna::FilteredBinaryInputArchive::process(RawControls & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89528)

<a id="sym-89561"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 69 · prototype

```
void dna::FilteredBinaryInputArchive::process(RawJoints & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89529)

<a id="sym-89562"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 70 · prototype

```
void dna::FilteredBinaryInputArchive::process(RawBlendShapeChannels & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89531)

<a id="sym-89563"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 71 · prototype

```
void dna::FilteredBinaryInputArchive::process(RawAnimatedMaps & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89532)

<a id="sym-89564"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 72 · prototype

```
void dna::FilteredBinaryInputArchive::process(terse::Versioned<RawGeometry,terse::Version<FileVersion::v21>> & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89534)

<a id="sym-89565"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 73 · prototype

```
void dna::FilteredBinaryInputArchive::process(terse::Versioned<RawGeometry,terse::Version<FileVersion::v21>> && dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89533)

<a id="sym-89566"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 74 · prototype

```
void dna::FilteredBinaryInputArchive::process(terse::Versioned<RawGeometry,terse::Version<FileVersion::v22>> & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89536)

<a id="sym-89567"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 75 · prototype

```
void dna::FilteredBinaryInputArchive::process(terse::Versioned<RawGeometry,terse::Version<FileVersion::v22>> && dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89535)

<a id="sym-89568"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 78 · function

```
void dna::FilteredBinaryInputArchive::process(terse::Versioned<RawGeometry,AnyVersion> & dest)
```

AST · строки 78–80

```
79 Вызывает process(terse::versioned(dest.data, terse::Version<FileVersion::v22>{}))
```

<a id="sym-89569"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 83 · function

```
void dna::FilteredBinaryInputArchive::process(terse::Versioned<RawGeometry,AnyVersion> && dest)
```

Передаёт управление process с аргументами dest. Сам вызов записан как отдельная инструкция.

AST · строки 83–85

```
84 Вызывает process(dest)
```

<a id="sym-89570"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 87 · prototype

```
void dna::FilteredBinaryInputArchive::process(Vector<RawBlendShapeTarget> & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89537)

<a id="sym-89571"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 88 · prototype

```
void dna::FilteredBinaryInputArchive::process(RawVertexSkinWeights & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89539)

<a id="sym-89572"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 89 · prototype

```
void dna::FilteredBinaryInputArchive::process(RawMachineLearnedBehavior & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89540)

<a id="sym-89573"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 90 · prototype

```
void dna::FilteredBinaryInputArchive::process(RawRBFBehavior & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89548)

<a id="sym-89574"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 91 · prototype

```
void dna::FilteredBinaryInputArchive::process(RawRBFBehaviorExt & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89550)

<a id="sym-89575"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 92 · prototype

```
void dna::FilteredBinaryInputArchive::process(RawJointBehaviorMetadata & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89551)

<a id="sym-89576"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 93 · prototype

```
void dna::FilteredBinaryInputArchive::process(RawTwistSwingBehavior & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89552)

<a id="sym-89577"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 94 · prototype

```
void dna::FilteredBinaryInputArchive::process(RawMachineLearnedBehaviorExt & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89542)

<a id="sym-89578"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 96 · prototype

```
void dna::FilteredBinaryInputArchive::process(DNA & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89545)

<a id="sym-89579"></a>

## dna::FilteredBinaryInputArchive::removeUnreferencedBlendShapes

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 97 · prototype

```
void dna::FilteredBinaryInputArchive::removeUnreferencedBlendShapes(DNA & dest)
```

[Разбор связанной реализации](symbols-0090.md#sym-89546)

<a id="sym-89580"></a>

## dna::FilteredBinaryInputArchive::process

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 100 · function

```
void dna::FilteredBinaryInputArchive::process(Args &&...args)
```

AST · строки 100–102

```
101 Вызывает BaseArchive::process(std::forward<Args>(args)...)
```

<a id="sym-89581"></a>

## dna::FilteredBinaryInputArchive::processSubset

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/FilteredBinaryInputArchive.h, строка 105 · prototype

```
void dna::FilteredBinaryInputArchive::processSubset(TContainer & dest,std::size_t offset,std::size_t size)
```

[Разбор связанной реализации](symbols-0090.md#sym-89525)

<a id="sym-89582"></a>

## dna::JSONStreamReader::~JSONStreamReader

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/JSONStreamReaderImpl.cpp, строка 30 · prototype

```
dna::JSONStreamReader::~JSONStreamReader()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-89583"></a>

## dna::JSONStreamReader::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/JSONStreamReaderImpl.cpp, строка 32 · function

```
JSONStreamReader * dna::JSONStreamReader::create(BoundedIOStream * stream,MemoryResource * memRes)
```

AST · строки 32–35

```
33 Объявляет — PolyAllocator<JSONStreamReaderImpl> alloc{memRes};
34 Возвращает alloc.newObject(stream, memRes)
```

<a id="sym-89584"></a>

## dna::JSONStreamReader::destroy

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/JSONStreamReaderImpl.cpp, строка 37 · function

```
void dna::JSONStreamReader::destroy(JSONStreamReader * instance)
```

AST · строки 37–42

```
39 Объявляет — auto reader = static_cast<JSONStreamReaderImpl*>(instance);
40 Объявляет — PolyAllocator<JSONStreamReaderImpl> alloc{reader->getMemoryResource()};
41 Вызывает alloc.deleteObject(reader)
```

<a id="sym-89585"></a>

## dna::JSONStreamReaderImpl::JSONStreamReaderImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/JSONStreamReaderImpl.cpp, строка 44 · function

```
dna::JSONStreamReaderImpl::JSONStreamReaderImpl(BoundedIOStream * stream_,MemoryResource * memRes_)
```

AST · строки 44–49

```
44 Инициализирует — : BaseImpl{UnknownLayerPolicy::Preserve, UpgradeFormatPolicy::Disallowed, memRes_}, ReaderImpl{memRes_}, stream{stream_}, archive{stream_}
48 Пустое тело функции.
```

<a id="sym-89586"></a>

## dna::JSONStreamReaderImpl::unload

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/JSONStreamReaderImpl.cpp, строка 51 · function

```
void dna::JSONStreamReaderImpl::unload(DataLayer layer)
```

AST · строки 51–76

```
52 Если ((layer == DataLayer::All) || (layer == DataLayer::Descriptor))
53   Записывает в dna значение DNA{dna.layers.unknownPolicy, dna.layers.upgradePolicy, memRes}
54 Иначе
54   Если (layer == DataLayer::TwistSwingBehavior)
55     Вызывает dna.unloadTwistSwingBehavior()
56   Иначе
56     Если (layer == DataLayer::RBFBehavior)
57       Вызывает dna.unloadRBFBehavior()
58     Иначе
58       Если (layer == DataLayer::JointBehaviorMetadata)
59         Вызывает dna.unloadJointBehaviorMetadata()
60       Иначе
60         Если (layer == DataLayer::MachineLearnedBehavior)
61           Вызывает dna.unloadMachineLearnedBehavior()
62         Иначе
62           Если ((layer == DataLayer::Geometry) || (layer == DataLayer::GeometryWithoutBlendShapes))
63             Вызывает dna.unloadGeometry()
64           Иначе
64             Если (layer == DataLayer::Behavior)
65               Вызывает dna.unloadRBFBehavior()
66               Вызывает dna.unloadBehavior()
67             Иначе
67               Если (layer == DataLayer::Definition)
68                 Вызывает dna.unloadJointBehaviorMetadata()
69                 Вызывает dna.unloadTwistSwingBehavior()
70                 Вызывает dna.unloadRBFBehavior()
71                 Вызывает dna.unloadMachineLearnedBehavior()
72                 Вызывает dna.unloadGeometry()
73                 Вызывает dna.unloadBehavior()
74                 Вызывает dna.unloadDefinition()
```

<a id="sym-89587"></a>

## dna::JSONStreamReaderImpl::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/JSONStreamReaderImpl.cpp, строка 78 · function

```
void dna::JSONStreamReaderImpl::read()
```

AST · строки 78–102

```
81 Вызывает status.reset()
83 Объявляет — trio::StreamScope scope{stream};
84 Если (!sc::Status::isOk())
85   Завершает вызов без значения
88 Операция — archive >> dna
89 Если (!archive.isOk())
90   Вызывает status.set(InvalidDataError)
91   Завершает вызов без значения
94 Если (!dna.signature.matches())
95   Вызывает status.set(SignatureMismatchError, dna.signature.value.expected.data(), dna.signature.value.got.data())
96   Завершает вызов без значения
98 Если (!dna.version.supported())
99   Вызывает status.set(VersionMismatchError, dna.version.generation, dna.version.version)
100   Завершает вызов без значения
```

<a id="sym-89588"></a>

## dna::JSONStreamReaderImpl::JSONStreamReaderImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/JSONStreamReaderImpl.h, строка 20 · prototype

```
dna::JSONStreamReaderImpl::JSONStreamReaderImpl(BoundedIOStream * stream_,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0090.md#sym-89585)

<a id="sym-89589"></a>

## dna::JSONStreamReaderImpl::unload

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/JSONStreamReaderImpl.h, строка 22 · prototype

```
void dna::JSONStreamReaderImpl::unload(DataLayer layer)
```

[Разбор связанной реализации](symbols-0090.md#sym-89586)

<a id="sym-89590"></a>

## dna::JSONStreamReaderImpl::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/JSONStreamReaderImpl.h, строка 23 · prototype

```
void dna::JSONStreamReaderImpl::read()
```

[Разбор связанной реализации](symbols-0090.md#sym-89587)

<a id="sym-89591"></a>

## dna::JSONStreamWriter::~JSONStreamWriter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/JSONStreamWriterImpl.cpp, строка 30 · prototype

```
dna::JSONStreamWriter::~JSONStreamWriter()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-89592"></a>

## dna::JSONStreamWriter::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/JSONStreamWriterImpl.cpp, строка 32 · function

```
JSONStreamWriter * dna::JSONStreamWriter::create(BoundedIOStream * stream,std::uint32_t indentWidth,MemoryResource * memRes)
```

AST · строки 32–35

```
33 Объявляет — PolyAllocator<JSONStreamWriterImpl> alloc{memRes};
34 Возвращает alloc.newObject(stream, indentWidth, memRes)
```

<a id="sym-89593"></a>

## dna::JSONStreamWriter::destroy

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/JSONStreamWriterImpl.cpp, строка 37 · function

```
void dna::JSONStreamWriter::destroy(JSONStreamWriter * instance)
```

AST · строки 37–42

```
39 Объявляет — auto writer = static_cast<JSONStreamWriterImpl*>(instance);
40 Объявляет — PolyAllocator<JSONStreamWriterImpl> alloc{writer->getMemoryResource()};
41 Вызывает alloc.deleteObject(writer)
```

<a id="sym-89594"></a>

## dna::JSONStreamWriterImpl::JSONStreamWriterImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/JSONStreamWriterImpl.cpp, строка 44 · function

```
dna::JSONStreamWriterImpl::JSONStreamWriterImpl(BoundedIOStream * stream_,std::uint32_t indentWidth,MemoryResource * memRes_)
```

AST · строки 44–49

```
44 Инициализирует — : BaseImpl{UnknownLayerPolicy::Preserve, UpgradeFormatPolicy::Allowed, memRes_}, WriterImpl{memRes_}, stream{stream_}, archive{stream_, indentWidth}
48 Пустое тело функции.
```

<a id="sym-89595"></a>

## dna::JSONStreamWriterImpl::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/JSONStreamWriterImpl.cpp, строка 51 · function

```
void dna::JSONStreamWriterImpl::write()
```

AST · строки 51–56

```
52 Вызывает stream->open()
53 Операция — archive << dna
54 Вызывает archive.sync()
55 Вызывает stream->close()
```

<a id="sym-89596"></a>

## dna::JSONStreamWriterImpl::setFrom

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/JSONStreamWriterImpl.cpp, строка 58 · function

```
void dna::JSONStreamWriterImpl::setFrom(const BinaryStreamReader * source,DataLayer layer,UnknownLayerPolicy policy,MemoryResource * memRes_)
```

AST · строки 58–64

```
62 Объявляет — auto reader = const_cast<BinaryStreamReaderImpl*>(static_cast<const BinaryStreamReaderImpl*>(source));
63 Вызывает reader->rawCopyInto(dna, layer, policy, memRes_)
```

<a id="sym-89597"></a>

## dna::JSONStreamWriterImpl::setFrom

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/JSONStreamWriterImpl.cpp, строка 66 · function

```
void dna::JSONStreamWriterImpl::setFrom(const JSONStreamReader * source,DataLayer layer,UnknownLayerPolicy policy,MemoryResource * memRes_)
```

AST · строки 66–72

```
70 Объявляет — auto reader = const_cast<JSONStreamReaderImpl*>(static_cast<const JSONStreamReaderImpl*>(source));
71 Вызывает reader->rawCopyInto(dna, layer, policy, memRes_)
```

<a id="sym-89598"></a>

## dna::JSONStreamWriterImpl::JSONStreamWriterImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/JSONStreamWriterImpl.h, строка 21 · prototype

```
dna::JSONStreamWriterImpl::JSONStreamWriterImpl(BoundedIOStream * stream_,std::uint32_t indentWidth,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0090.md#sym-89594)

<a id="sym-89599"></a>

## dna::JSONStreamWriterImpl::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/JSONStreamWriterImpl.h, строка 23 · prototype

```
void dna::JSONStreamWriterImpl::write()
```

[Разбор связанной реализации](symbols-0090.md#sym-89595)

<a id="sym-89600"></a>

## dna::JSONStreamWriterImpl::setFrom

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/JSONStreamWriterImpl.h, строка 26 · prototype

```
void dna::JSONStreamWriterImpl::setFrom(const BinaryStreamReader * source,DataLayer layer,UnknownLayerPolicy policy,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0090.md#sym-89596)

<a id="sym-89601"></a>

## dna::JSONStreamWriterImpl::setFrom

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/JSONStreamWriterImpl.h, строка 27 · prototype

```
void dna::JSONStreamWriterImpl::setFrom(const JSONStreamReader * source,DataLayer layer,UnknownLayerPolicy policy,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0090.md#sym-89597)

<a id="sym-89602"></a>

## dna::StreamReader::~StreamReader

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/StreamReader.cpp, строка 16 · prototype

```
dna::StreamReader::~StreamReader()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-89603"></a>

## dna::StreamWriter::~StreamWriter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/stream/StreamWriter.cpp, строка 7 · prototype

```
dna::StreamWriter::~StreamWriter()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-89604"></a>

## dna::fromAngles

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.cpp, строка 22 · function

```
tdm::frad dna::fromAngles(float angle,RotationUnit rotationUnit)
```

AST · строки 22–24

```
23 Возвращает (rotationUnit == RotationUnit::degrees) ? tdm::frad{tdm::fdeg{angle}} : tdm::frad{angle}
```

<a id="sym-89605"></a>

## dna::toAngles

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.cpp, строка 26 · function

```
float dna::toAngles(tdm::frad angle,dna::RotationUnit rotationUnit)
```

AST · строки 26–28

```
27 Возвращает (rotationUnit == RotationUnit::degrees) ? tdm::fdeg{angle}.value : angle.value
```

<a id="sym-89606"></a>

## dna::defragmentJointGroup

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.cpp, строка 30 · function

```
void dna::defragmentJointGroup(AlignedDynArray<float> & values,DynArray<std::uint16_t> & inputIndices,DynArray<std::uint16_t> & outputIndices,DynArray<std::uint16_t> & lods)
```

AST · строки 30–106

```
34 Объявляет — auto hasNonZeroDeltasInColumnUntilRow = [&](std::uint32_t col, std::uint32_t colCount, std::uint32_t rowCount) { for (std::uint32_t ri = {}; ri < rowCount; ++ri) { if (values[ri * colCount + col] != 0.0f) { return true; } } return false; };
43 Объявляет — auto hasNonZeroDeltasInRowUntilColumn = [&](std::uint32_t row, std::uint32_t /*unused*/, std::uint32_t colCount) { for (std::uint32_t ci = {}; ci < colCount; ++ci) { if (values[row * colCount + ci] != 0.0f) { return true; } } return false; };
52 Объявляет — auto deleteColumn = [&values, &inputIndices](std::uint32_t column) { const auto colCount = static_cast<std::uint32_t>(inputIndices.size()); const auto rowCount = static_cast<std::uint32_t>(values.size() / colCount); std::uint32_t dstIndex = {}; for (std::uint32_t ri = {}; ri < rowCount; ++ri) { for (std::uint32_t ci = {}; ci < colCount; ++ci) { if (ci != column) { const auto i = ri * colCount + ci; values[dstIndex++] = values[i]; } } } values.resize(values.size() - rowCount); extd::filter(inputIndices, [column](std::uint16_t /*unused*/, std::size_t index) { return index != column; }); };
68 Объявляет — auto deleteRow = [&values, &inputIndices, &outputIndices](std::uint32_t row) { const auto colCount = static_cast<std::uint32_t>(inputIndices.size()); for (std::uint32_t i = (row * colCount); i < (values.size() - colCount); ++i) { values[i] = values[i + colCount]; } values.resize(values.size() - colCount); extd::filter(outputIndices, [row](std::uint16_t /*unused*/, std::size_t index) { return index != row; }); };
77 Объявляет — auto purgeEmptyColumns = [&]() { auto colCount = static_cast<std::uint32_t>(inputIndices.size()); const auto rowCount = static_cast<std::uint32_t>(values.size() / std::max(colCount, 1u)); for (std::uint32_t col = (colCount - 1u); col != static_cast<std::uint32_t>(-1); --col) { if (!hasNonZeroDeltasInColumnUntilRow(col, colCount, rowCount)) { deleteColumn(col); --colCount; } } };
88 Объявляет — auto purgeEmptyRows = [&]() { const auto colCount = static_cast<std::uint32_t>(inputIndices.size()); auto rowCount = static_cast<std::uint32_t>(values.size() / std::max(colCount, 1u)); for (std::uint32_t row = (rowCount - 1u); row != static_cast<std::uint32_t>(-1); --row) { if (!hasNonZeroDeltasInRowUntilColumn(row, rowCount, colCount)) { deleteRow(row); --rowCount; for (std::uint16_t lod = {}; lod < static_cast<std::uint16_t>(lods.size()); ++lod) { if (row < lods[lod]) { --lods[lod]; } } } } };
104 Вызывает purgeEmptyRows()
105 Вызывает purgeEmptyColumns()
```

<a id="sym-89607"></a>

## dna::defragmentJointGroup::__anone23711800102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.cpp, строка 34 · function

```
dna::defragmentJointGroup::__anone23711800102(std::uint32_t col, std::uint32_t colCount, std::uint32_t rowCount)
```

Лямбда AST · строки 34–41

```
34 Захват лямбды — [&]
35 Цикл — for (std::uint32_t ri = {}; ri < rowCount; ++ri)
36   Если (values[ri * colCount + col] != 0.0f)
37     Возвращает true
40 Возвращает false
```

<a id="sym-89608"></a>

## dna::defragmentJointGroup::__anone23711800202

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.cpp, строка 43 · function

```
dna::defragmentJointGroup::__anone23711800202(std::uint32_t row, std::uint32_t , std::uint32_t colCount)
```

Лямбда AST · строки 43–50

```
43 Захват лямбды — [&]
44 Цикл — for (std::uint32_t ci = {}; ci < colCount; ++ci)
45   Если (values[row * colCount + ci] != 0.0f)
46     Возвращает true
49 Возвращает false
```

<a id="sym-89609"></a>

## dna::defragmentJointGroup::__anone23711800302

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.cpp, строка 52 · function

```
dna::defragmentJointGroup::__anone23711800302(std::uint32_t column)
```

Лямбда AST · строки 52–66

```
52 Захват лямбды — [&values, &inputIndices]
53 Объявляет — const auto colCount = static_cast<std::uint32_t>(inputIndices.size());
54 Объявляет — const auto rowCount = static_cast<std::uint32_t>(values.size() / colCount);
55 Объявляет — std::uint32_t dstIndex = {};
56 Цикл — for (std::uint32_t ri = {}; ri < rowCount; ++ri)
57   Цикл — for (std::uint32_t ci = {}; ci < colCount; ++ci)
58     Если (ci != column)
59       Объявляет — const auto i = ri * colCount + ci;
60       Записывает в values[dstIndex++] значение values[i]
64 Вызывает values.resize(values.size() - rowCount)
65 Вызывает extd::filter(inputIndices, [column](std::uint16_t /*unused*/, std::size_t index) { return index != column; })
```

<a id="sym-89610"></a>

## dna::defragmentJointGroup::__anone23711800302::__anone23711800402

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.cpp, строка 65 · function

```
dna::defragmentJointGroup::__anone23711800302::__anone23711800402(std::uint16_t , std::size_t index)
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — [column]
65 Возвращает index != column
```

<a id="sym-89611"></a>

## dna::defragmentJointGroup::__anone23711800502

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.cpp, строка 68 · function

```
dna::defragmentJointGroup::__anone23711800502(std::uint32_t row)
```

Лямбда AST · строки 68–75

```
68 Захват лямбды — [&values, &inputIndices, &outputIndices]
69 Объявляет — const auto colCount = static_cast<std::uint32_t>(inputIndices.size());
70 Цикл — for (std::uint32_t i = (row * colCount); i < (values.size() - colCount); ++i)
71   Записывает в values[i] значение values[i + colCount]
73 Вызывает values.resize(values.size() - colCount)
74 Вызывает extd::filter(outputIndices, [row](std::uint16_t /*unused*/, std::size_t index) { return index != row; })
```

<a id="sym-89612"></a>

## dna::defragmentJointGroup::__anone23711800502::__anone23711800602

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.cpp, строка 74 · function

```
dna::defragmentJointGroup::__anone23711800502::__anone23711800602(std::uint16_t , std::size_t index)
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — [row]
74 Возвращает index != row
```

<a id="sym-89613"></a>

## dna::defragmentJointGroup::__anone23711800702

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.cpp, строка 77 · function

```
dna::defragmentJointGroup::__anone23711800702()
```

Лямбда AST · строки 77–86

```
77 Захват лямбды — [&]
78 Объявляет — auto colCount = static_cast<std::uint32_t>(inputIndices.size());
79 Объявляет — const auto rowCount = static_cast<std::uint32_t>(values.size() / std::max(colCount, 1u));
80 Цикл — for (std::uint32_t col = (colCount - 1u); col != static_cast<std::uint32_t>(-1); --col)
81   Если (!hasNonZeroDeltasInColumnUntilRow(col, colCount, rowCount))
82     Вызывает deleteColumn(col)
83     Операция — --colCount
```

<a id="sym-89614"></a>

## dna::defragmentJointGroup::__anone23711800802

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.cpp, строка 88 · function

```
dna::defragmentJointGroup::__anone23711800802()
```

Лямбда AST · строки 88–102

```
88 Захват лямбды — [&]
89 Объявляет — const auto colCount = static_cast<std::uint32_t>(inputIndices.size());
90 Объявляет — auto rowCount = static_cast<std::uint32_t>(values.size() / std::max(colCount, 1u));
91 Цикл — for (std::uint32_t row = (rowCount - 1u); row != static_cast<std::uint32_t>(-1); --row)
92   Если (!hasNonZeroDeltasInRowUntilColumn(row, rowCount, colCount))
93     Вызывает deleteRow(row)
94     Операция — --rowCount
95     Цикл — for (std::uint16_t lod = {}; lod < static_cast<std::uint16_t>(lods.size()); ++lod)
96       Если (row < lods[lod])
97         Операция — --lods[lod]
```

<a id="sym-89615"></a>

## dna::CoordinateSystemConverter::CoordinateSystemConverter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.cpp, строка 108 · function

```
dna::CoordinateSystemConverter::CoordinateSystemConverter(const CoordinateSystem & dstCoordinateSystem_,RotationSequence dstRotationSequence_,const RotationSign & dstRotationSigns_,FaceWindingOrder dstFaceWindingOrder_,MemoryResource * memRes_)
```

AST · строки 108–118

```
112 Инициализирует — : dstCoordinateSystem{dstCoordinateSystem_}, dstRotationSequence{dstRotationSequence_}, dstRotationSigns{dstRotationSigns_}, dstFaceWindingOrder{dstFaceWindingOrder_}, memRes{memRes_}
117 Пустое тело функции.
```

<a id="sym-89616"></a>

## dna::CoordinateSystemConverter::convertNeutralJointTranslations

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.cpp, строка 120 · function

```
void dna::CoordinateSystemConverter::convertNeutralJointTranslations(DNA & dna,const CoordinateSystem & srcCoordinateSystem,RotationSequence srcRotationSequence,const RotationSign & srcRotationSigns,FaceWindingOrder srcFaceWindingOrder)
```

AST · строки 120–139

```
125 Вызывает UNUSED(srcRotationSequence)
126 Вызывает UNUSED(srcRotationSigns)
127 Вызывает UNUSED(srcFaceWindingOrder)
128 Объявляет — auto& xs = dna.definition.neutralJointTranslations.xs;
129 Объявляет — auto& ys = dna.definition.neutralJointTranslations.ys;
130 Объявляет — auto& zs = dna.definition.neutralJointTranslations.zs;
131 Объявляет — const tdm::fmat3 changeOfBasis = tdm::change_of_basis<float>(srcCoordinateSystem, dstCoordinateSystem);
132 Цикл — for (std::size_t jointIndex = {}; jointIndex < xs.size(); ++jointIndex)
133   Объявляет — const tdm::fvec3 srcTranslation{xs[jointIndex], ys[jointIndex], zs[jointIndex]};
134   Объявляет — const tdm::fvec3 dstTranslation = tdm::convert_position(srcTranslation, changeOfBasis);
135   Записывает в xs[jointIndex] значение dstTranslation[0]
136   Записывает в ys[jointIndex] значение dstTranslation[1]
137   Записывает в zs[jointIndex] значение dstTranslation[2]
```

<a id="sym-89617"></a>

## dna::CoordinateSystemConverter::convertNeutralJointRotations

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.cpp, строка 141 · function

```
void dna::CoordinateSystemConverter::convertNeutralJointRotations(DNA & dna,const CoordinateSystem & srcCoordinateSystem,RotationSequence srcRotationSequence,const RotationSign & srcRotationSigns,FaceWindingOrder srcFaceWindingOrder)
```

AST · строки 141–166

```
146 Вызывает UNUSED(srcFaceWindingOrder)
147 Объявляет — const auto rotationUnit = static_cast<dna::RotationUnit>(dna.descriptor.rotationUnit);
148 Объявляет — auto& xs = dna.definition.neutralJointRotations.xs;
149 Объявляет — auto& ys = dna.definition.neutralJointRotations.ys;
150 Объявляет — auto& zs = dna.definition.neutralJointRotations.zs;
151 Объявляет — const tdm::fmat3 changeOfBasis = tdm::change_of_basis<float>(srcCoordinateSystem, dstCoordinateSystem);
152 Цикл — for (std::size_t jointIndex = {}; jointIndex < xs.size(); ++jointIndex)
153   Объявляет — const tdm::frad3 src = {fromAngles(xs[jointIndex], rotationUnit), fromAngles(ys[jointIndex], rotationUnit), fromAngles(zs[jointIndex], rotationUnit)};
156   Объявляет — const tdm::frad3 dst = tdm::convert_rotation(src, changeOfBasis, srcRotationSequence, srcRotationSigns, dstRotationSequence, dstRotationSigns);
162   Записывает в xs[jointIndex] значение toAngles(dst[0], rotationUnit)
163   Записывает в ys[jointIndex] значение toAngles(dst[1], rotationUnit)
164   Записывает в zs[jointIndex] значение toAngles(dst[2], rotationUnit)
```

<a id="sym-89618"></a>

## dna::CoordinateSystemConverter::convertJointDeltas

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.cpp, строка 168 · function

```
void dna::CoordinateSystemConverter::convertJointDeltas(DNA & dna,const CoordinateSystem & srcCoordinateSystem,RotationSequence srcRotationSequence,const RotationSign & srcRotationSigns,FaceWindingOrder srcFaceWindingOrder)
```

AST · строки 168–281

```
173 Вызывает UNUSED(srcFaceWindingOrder)
174 Объявляет — static constexpr auto jointAttrCount = 9ul;
175 Объявляет — const auto jointGroupCount = static_cast<std::uint16_t>(dna.behavior.joints.jointGroups.size());
176 Объявляет — const auto rotationUnit = static_cast<dna::RotationUnit>(dna.descriptor.rotationUnit);
178 Цикл — for (std::uint16_t jgIndex = {}; jgIndex < jointGroupCount; ++jgIndex)
179   Объявляет — const auto& originalInputIndices = dna.behavior.joints.jointGroups[jgIndex].inputIndices;
180   Объявляет — const auto& originalOutputIndices = dna.behavior.joints.jointGroups[jgIndex].outputIndices;
181   Объявляет — const auto& originalLODs = dna.behavior.joints.jointGroups[jgIndex].lods;
182   Объявляет — const auto& originalValues = dna.behavior.joints.jointGroups[jgIndex].values;
183   Объявляет — const auto colCount = originalInputIndices.size();
184   Объявляет — const auto rowCount = originalOutputIndices.size();
185   Объявляет — const auto jointCount = [&]() { UnorderedSet<std::uint16_t> jointIndices{memRes}; for (std::size_t row = {}; row < rowCount; ++row) { jointIndices.insert(static_cast<std::uint16_t>(originalOutputIndices[row] / jointAttrCount)); } return jointIndices.size(); }();
193   Объявляет — dna::DynArray<std::uint16_t> newLODs{originalLODs.size(), {}, memRes};
194   Объявляет — dna::DynArray<std::uint16_t> newInputIndices{originalInputIndices.size(), {}, memRes};
195   Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
196     Операция — #pragma GCC diagnostic push
197     Операция — #pragma GCC diagnostic ignored "-Wuseless-cast"
199   Объявляет — dna::DynArray<std::uint16_t> newOutputIndices{static_cast<std::size_t>(jointCount * jointAttrCount), {}, memRes};
200   Объявляет — dna::AlignedDynArray<float> newValues{static_cast<std::size_t>(jointCount * jointAttrCount * colCount), {}, memRes};
201   Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
202     Операция — #pragma GCC diagnostic pop
204   Вызывает newInputIndices.assign(originalInputIndices.begin(), originalInputIndices.end())
206   Объявляет — const tdm::fmat3 changeOfBasis = tdm::change_of_basis<float>(srcCoordinateSystem, dstCoordinateSystem);
207   Цикл — for (std::size_t col = {}; col < colCount; ++col)
208     Объявляет — std::size_t newRowIndex = {};
209     Цикл — for (std::size_t row = {}; row < rowCount && newRowIndex < newOutputIndices.size();)
210       Объявляет — tdm::fvec3 srcTranslation;
211       Объявляет — tdm::frad3 srcRotation;
212       Объявляет — tdm::fvec3 srcScale;
213       Объявляет — const std::size_t jointIndex = originalOutputIndices[row] / jointAttrCount;
214       Цикл с условием — while ((row < rowCount) && (jointIndex == (originalOutputIndices[row] / jointAttrCount)))
215         Объявляет — const auto relAttrIndex = static_cast<std::uint16_t>(originalOutputIndices[row] % jointAttrCount);
216         Объявляет — const auto componentIndex = static_cast<std::uint16_t>(relAttrIndex % 3u);
217         Если (relAttrIndex < 3)
218           Записывает в srcTranslation[componentIndex] значение originalValues[row * colCount + col]
219         Иначе
219           Если (relAttrIndex < 6)
220             Записывает в srcRotation[componentIndex] значение fromAngles(originalValues[row * colCount + col], rotationUnit)
221           Иначе
222             Записывает в srcScale[componentIndex] значение originalValues[row * colCount + col]
224         Операция — ++row
227       Объявляет — const tdm::fvec3 dstTranslation = tdm::convert_position(srcTranslation, changeOfBasis);
228       Объявляет — const tdm::frad3 dstRotation = tdm::convert_rotation(srcRotation, changeOfBasis, srcRotationSequence, srcRotationSigns, dstRotationSequence, dstRotationSigns);
236       Объявляет — const tdm::fvec3 dstScale = tdm::convert_scale(srcScale, changeOfBasis, tdm::sign_policy::preserve);
238       Записывает в newValues[(newRowIndex + 0) * colCount + col] значение dstTranslation[0]
239       Записывает в newValues[(newRowIndex + 1) * colCount + col] значение dstTranslation[1]
240       Записывает в newValues[(newRowIndex + 2) * colCount + col] значение dstTranslation[2]
242       Записывает в newValues[(newRowIndex + 3) * colCount + col] значение toAngles(dstRotation[0], rotationUnit)
243       Записывает в newValues[(newRowIndex + 4) * colCount + col] значение toAngles(dstRotation[1], rotationUnit)
244       Записывает в newValues[(newRowIndex + 5) * colCount + col] значение toAngles(dstRotation[2], rotationUnit)
246       Записывает в newValues[(newRowIndex + 6) * colCount + col] значение dstScale[0]
247       Записывает в newValues[(newRowIndex + 7) * colCount + col] значение dstScale[1]
248       Записывает в newValues[(newRowIndex + 8) * colCount + col] значение dstScale[2]
251       Цикл — for (std::uint16_t ri = {}; ri < jointAttrCount; ++ri)
252         Записывает в newOutputIndices[newRowIndex + ri] значение static_cast<std::uint16_t>(jointIndex * jointAttrCount + ri)
255       Обновляет newRowIndex операцией += с jointAttrCount
259   Записывает в newLODs[0] значение static_cast<std::uint16_t>(newOutputIndices.size())
262   Цикл — for (std::uint16_t li = 1; li < newLODs.size(); ++li)
263     Объявляет — const std::uint16_t originalRowCount = originalLODs[li];
264     Если (originalRowCount > 0)
265       Объявляет — const auto jointIndex = originalOutputIndices[static_cast<std::uint16_t>(originalRowCount - 1)] / jointAttrCount;
267       Объявляет — const auto lastAttrPos = std::distance(newOutputIndices.begin(), std::find(newOutputIndices.begin(), newOutputIndices.end(), jointIndex * jointAttrCount + (jointAttrCount - 1)));
271       Записывает в newLODs[li] значение static_cast<std::uint16_t>(lastAttrPos + 1)
275   Вызывает defragmentJointGroup(newValues, newInputIndices, newOutputIndices, newLODs)
276   Записывает в dna.behavior.joints.jointGroups[jgIndex].values значение std::move(newValues)
277   Записывает в dna.behavior.joints.jointGroups[jgIndex].inputIndices значение std::move(newInputIndices)
278   Записывает в dna.behavior.joints.jointGroups[jgIndex].outputIndices значение std::move(newOutputIndices)
279   Записывает в dna.behavior.joints.jointGroups[jgIndex].lods значение std::move(newLODs)
```

<a id="sym-89619"></a>

## dna::CoordinateSystemConverter::convertJointDeltas::__anone23711800902

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.cpp, строка 185 · function

```
dna::CoordinateSystemConverter::convertJointDeltas::__anone23711800902()
```

Лямбда AST · строки 185–191

```
185 Захват лямбды — [&]
186 Объявляет — UnorderedSet<std::uint16_t> jointIndices{memRes};
187 Цикл — for (std::size_t row = {}; row < rowCount; ++row)
188   Вызывает jointIndices.insert(static_cast<std::uint16_t>(originalOutputIndices[row] / jointAttrCount))
190 Возвращает jointIndices.size()
```

<a id="sym-89620"></a>

## dna::CoordinateSystemConverter::convertVertexPositions

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.cpp, строка 283 · function

```
void dna::CoordinateSystemConverter::convertVertexPositions(DNA & dna,const CoordinateSystem & srcCoordinateSystem,RotationSequence srcRotationSequence,const RotationSign & srcRotationSigns,FaceWindingOrder srcFaceWindingOrder)
```

AST · строки 283–302

```
288 Вызывает UNUSED(srcRotationSequence)
289 Вызывает UNUSED(srcRotationSigns)
290 Вызывает UNUSED(srcFaceWindingOrder)
291 Объявляет — const tdm::fmat3 changeOfBasis = tdm::change_of_basis<float>(srcCoordinateSystem, dstCoordinateSystem);
292 Цикл — for (std::size_t meshIndex = {}; meshIndex < dna.geometry.meshes.size(); ++meshIndex)
293   Объявляет — auto& vertices = dna.geometry.meshes[meshIndex].positions;
294   Цикл — for (std::size_t vertexIndex = {}; vertexIndex < vertices.xs.size(); ++vertexIndex)
295     Объявляет — const tdm::fvec3 srcPosition{vertices.xs[vertexIndex], vertices.ys[vertexIndex], vertices.zs[vertexIndex]};
296     Объявляет — const tdm::fvec3 dstPosition = tdm::convert_position(srcPosition, changeOfBasis);
297     Записывает в vertices.xs[vertexIndex] значение dstPosition[0]
298     Записывает в vertices.ys[vertexIndex] значение dstPosition[1]
299     Записывает в vertices.zs[vertexIndex] значение dstPosition[2]
```

<a id="sym-89621"></a>

## dna::CoordinateSystemConverter::convertVertexNormals

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.cpp, строка 304 · function

```
void dna::CoordinateSystemConverter::convertVertexNormals(DNA & dna,const CoordinateSystem & srcCoordinateSystem,RotationSequence srcRotationSequence,const RotationSign & srcRotationSigns,FaceWindingOrder srcFaceWindingOrder)
```

AST · строки 304–323

```
309 Вызывает UNUSED(srcRotationSequence)
310 Вызывает UNUSED(srcRotationSigns)
311 Вызывает UNUSED(srcFaceWindingOrder)
312 Объявляет — const tdm::fmat3 changeOfBasis = tdm::change_of_basis<float>(srcCoordinateSystem, dstCoordinateSystem);
313 Цикл — for (std::size_t meshIndex = {}; meshIndex < dna.geometry.meshes.size(); ++meshIndex)
314   Объявляет — auto& normals = dna.geometry.meshes[meshIndex].normals;
315   Цикл — for (std::size_t normalIndex = {}; normalIndex < normals.xs.size(); ++normalIndex)
316     Объявляет — const tdm::fvec3 srcNormal{normals.xs[normalIndex], normals.ys[normalIndex], normals.zs[normalIndex]};
317     Объявляет — const tdm::fvec3 dstNormal = tdm::convert_direction(srcNormal, changeOfBasis, false);
318     Записывает в normals.xs[normalIndex] значение dstNormal[0]
319     Записывает в normals.ys[normalIndex] значение dstNormal[1]
320     Записывает в normals.zs[normalIndex] значение dstNormal[2]
```

<a id="sym-89622"></a>

## dna::CoordinateSystemConverter::convertBlendShapeDeltas

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.cpp, строка 325 · function

```
void dna::CoordinateSystemConverter::convertBlendShapeDeltas(DNA & dna,const CoordinateSystem & srcCoordinateSystem,RotationSequence srcRotationSequence,const RotationSign & srcRotationSigns,FaceWindingOrder srcFaceWindingOrder)
```

AST · строки 325–347

```
330 Вызывает UNUSED(srcRotationSequence)
331 Вызывает UNUSED(srcRotationSigns)
332 Вызывает UNUSED(srcFaceWindingOrder)
333 Объявляет — const tdm::fmat3 changeOfBasis = tdm::change_of_basis<float>(srcCoordinateSystem, dstCoordinateSystem);
334 Цикл — for (std::size_t meshIndex = {}; meshIndex < dna.geometry.meshes.size(); ++meshIndex)
335   Объявляет — auto& mesh = dna.geometry.meshes[meshIndex];
336   Цикл — for (std::size_t bsTargetIndex = {}; bsTargetIndex < mesh.blendShapeTargets.size(); ++bsTargetIndex)
337     Объявляет — auto& deltas = mesh.blendShapeTargets[bsTargetIndex].deltas;
338     Цикл — for (std::size_t deltaIndex = {}; deltaIndex < deltas.xs.size(); ++deltaIndex)
339       Объявляет — const tdm::fvec3 srcDelta{deltas.xs[deltaIndex], deltas.ys[deltaIndex], deltas.zs[deltaIndex]};
340       Объявляет — const tdm::fvec3 dstDelta = tdm::convert_position(srcDelta, changeOfBasis);
341       Записывает в deltas.xs[deltaIndex] значение dstDelta[0]
342       Записывает в deltas.ys[deltaIndex] значение dstDelta[1]
343       Записывает в deltas.zs[deltaIndex] значение dstDelta[2]
```

<a id="sym-89623"></a>

## dna::CoordinateSystemConverter::convertRBFSolverRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.cpp, строка 349 · function

```
void dna::CoordinateSystemConverter::convertRBFSolverRawControlValues(DNA & dna,const CoordinateSystem & srcCoordinateSystem,RotationSequence srcRotationSequence,const RotationSign & srcRotationSigns,FaceWindingOrder srcFaceWindingOrder)
```

AST · строки 349–377

```
354 Вызывает UNUSED(srcRotationSequence)
355 Вызывает UNUSED(srcRotationSigns)
356 Вызывает UNUSED(srcFaceWindingOrder)
357 Объявляет — const tdm::fmat3 changeOfBasis = tdm::change_of_basis<float>(srcCoordinateSystem, dstCoordinateSystem);
362 Объявляет — const float chirality = tdm::determinant(changeOfBasis);
363 Цикл — for (std::size_t solverIndex = {}; solverIndex < dna.rbfBehavior.solvers.size(); ++solverIndex)
364   Объявляет — auto& rawControlValues = dna.rbfBehavior.solvers[solverIndex].rawControlValues;
365   Если (rawControlValues.size() % 4ul == 0ul)
366     Цикл — for (std::size_t offset = {}; offset < rawControlValues.size(); offset += 4ul)
367       Объявляет — const tdm::fvec3 srcImaginary{rawControlValues[offset + 0ul], rawControlValues[offset + 1ul], rawControlValues[offset + 2ul]};
370       Объявляет — const tdm::fvec3 dstImaginary = tdm::convert_direction(srcImaginary, changeOfBasis, false) * chirality;
371       Записывает в rawControlValues[offset + 0] значение dstImaginary[0]
372       Записывает в rawControlValues[offset + 1] значение dstImaginary[1]
373       Записывает в rawControlValues[offset + 2] значение dstImaginary[2]
```

<a id="sym-89624"></a>

## dna::CoordinateSystemConverter::convertTwistAxes

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.cpp, строка 379 · function

```
void dna::CoordinateSystemConverter::convertTwistAxes(DNA & dna,const CoordinateSystem & srcCoordinateSystem,RotationSequence srcRotationSequence,const RotationSign & srcRotationSigns,FaceWindingOrder srcFaceWindingOrder)
```

AST · строки 379–417

```
384 Вызывает UNUSED(srcRotationSequence)
385 Вызывает UNUSED(srcRotationSigns)
386 Вызывает UNUSED(srcFaceWindingOrder)
388 Объявляет — const tdm::fmat3 changeOfBasis = tdm::change_of_basis<float>(srcCoordinateSystem, dstCoordinateSystem);
390 Объявляет — auto remapTwistAxis = [&changeOfBasis](TwistAxis srcTwistAxis) { if (srcTwistAxis > TwistAxis::Z) { return srcTwistAxis; } tdm::fvec3 srcAxis{}; srcAxis[static_cast<tdm::dim_t>(srcTwistAxis)] = 1.0f; const tdm::fvec3 dstAxis = tdm::convert_direction(srcAxis, changeOfBasis, false); tdm::dim_t dominant = {}; for (tdm::dim_t ci = 1u; ci < 3u; ++ci) { if (std::fabs(dstAxis[ci]) > std::fabs(dstAxis[dominant])) { dominant = ci; } } return static_cast<TwistAxis>(dominant); };
406 Перебор — for (auto& solver : dna.rbfBehavior.solvers)
407   Записывает в solver.twistAxis значение static_cast<std::uint16_t>(remapTwistAxis(static_cast<TwistAxis>(solver.twistAxis)))
410 Перебор — for (auto& twist : dna.twistSwingBehavior.twists)
411   Записывает в twist.twistAxis значение static_cast<std::uint16_t>(remapTwistAxis(static_cast<TwistAxis>(twist.twistAxis)))
414 Перебор — for (auto& swing : dna.twistSwingBehavior.swings)
415   Записывает в swing.twistAxis значение static_cast<std::uint16_t>(remapTwistAxis(static_cast<TwistAxis>(swing.twistAxis)))
```

<a id="sym-89625"></a>

## dna::CoordinateSystemConverter::convertTwistAxes::__anone23711800a02

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.cpp, строка 390 · function

```
dna::CoordinateSystemConverter::convertTwistAxes::__anone23711800a02(TwistAxis srcTwistAxis)
```

Лямбда AST · строки 390–404

```
390 Захват лямбды — [&changeOfBasis]
391 Если (srcTwistAxis > TwistAxis::Z)
392   Возвращает srcTwistAxis
394 Объявляет — tdm::fvec3 srcAxis{};
395 Записывает в srcAxis[static_cast<tdm::dim_t>(srcTwistAxis)] значение 1.0f
396 Объявляет — const tdm::fvec3 dstAxis = tdm::convert_direction(srcAxis, changeOfBasis, false);
397 Объявляет — tdm::dim_t dominant = {};
398 Цикл — for (tdm::dim_t ci = 1u; ci < 3u; ++ci)
399   Если (std::fabs(dstAxis[ci]) > std::fabs(dstAxis[dominant]))
400     Записывает в dominant значение ci
403 Возвращает static_cast<TwistAxis>(dominant)
```

<a id="sym-89626"></a>

## dna::CoordinateSystemConverter::convertFaceWinding

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.cpp, строка 419 · function

```
void dna::CoordinateSystemConverter::convertFaceWinding(DNA & dna,const CoordinateSystem & srcCoordinateSystem,RotationSequence srcRotationSequence,const RotationSign & srcRotationSigns,FaceWindingOrder srcFaceWindingOrder)
```

AST · строки 419–447

```
424 Вызывает UNUSED(srcRotationSequence)
425 Вызывает UNUSED(srcRotationSigns)
435 Объявляет — const auto invertWinding = [](FaceWindingOrder fwo) { return (fwo == FaceWindingOrder::ccw) ? FaceWindingOrder::cw : FaceWindingOrder::ccw; };
438 Объявляет — const bool basisPreservesOrientation = (srcCoordinateSystem.handedness<float>() == dstCoordinateSystem.handedness<float>());
439 Объявляет — const FaceWindingOrder srcWindingInDst = basisPreservesOrientation ? srcFaceWindingOrder : invertWinding(srcFaceWindingOrder);
440 Если (srcWindingInDst != dstFaceWindingOrder)
441   Перебор — for (auto& mesh : dna.geometry.meshes)
442     Перебор — for (auto& face : mesh.faces)
443       Вызывает std::reverse(face.layoutIndices.begin(), face.layoutIndices.end())
```

<a id="sym-89627"></a>

## dna::CoordinateSystemConverter::convertFaceWinding::__anone23711800b02

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.cpp, строка 435 · function

```
dna::CoordinateSystemConverter::convertFaceWinding::__anone23711800b02(FaceWindingOrder fwo)
```

Лямбда AST · строки 435–437

```
435 Захват лямбды — []
436 Возвращает (fwo == FaceWindingOrder::ccw) ? FaceWindingOrder::cw : FaceWindingOrder::ccw
```

<a id="sym-89628"></a>

## dna::CoordinateSystemConverter::convert

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.cpp, строка 449 · function

```
void dna::CoordinateSystemConverter::convert(DNA & dna)
```

AST · строки 449–502

```
450 Объявляет — const auto srcX = dna.descriptor.coordinateSystem.xAxis;
451 Объявляет — const auto srcY = dna.descriptor.coordinateSystem.yAxis;
452 Объявляет — const auto srcZ = dna.descriptor.coordinateSystem.zAxis;
453 Объявляет — const tdm::coord_sys& srcCoordinateSystem = {static_cast<tdm::axis_dir>(srcX), static_cast<tdm::axis_dir>(srcY), static_cast<tdm::axis_dir>(srcZ)};
456 Объявляет — const tdm::rot_seq srcRotationSequence = dna.descriptorExt.rotationSequence;
457 Объявляет — const tdm::rot_sign srcRotationSigns = dna.descriptorExt.rotationSign;
458 Объявляет — const FaceWindingOrder srcFaceWindingOrder = dna.descriptorExt.faceWindingOrder;
460 Вызывает convertNeutralJointTranslations(dna, srcCoordinateSystem, srcRotationSequence, srcRotationSigns, srcFaceWindingOrder)
461 Вызывает convertNeutralJointRotations(dna, srcCoordinateSystem, srcRotationSequence, srcRotationSigns, srcFaceWindingOrder)
462 Вызывает convertJointDeltas(dna, srcCoordinateSystem, srcRotationSequence, srcRotationSigns, srcFaceWindingOrder)
463 Вызывает convertVertexPositions(dna, srcCoordinateSystem, srcRotationSequence, srcRotationSigns, srcFaceWindingOrder)
464 Вызывает convertVertexNormals(dna, srcCoordinateSystem, srcRotationSequence, srcRotationSigns, srcFaceWindingOrder)
465 Вызывает convertBlendShapeDeltas(dna, srcCoordinateSystem, srcRotationSequence, srcRotationSigns, srcFaceWindingOrder)
466 Вызывает convertRBFSolverRawControlValues(dna, srcCoordinateSystem, srcRotationSequence, srcRotationSigns, srcFaceWindingOrder)
467 Вызывает convertTwistAxes(dna, srcCoordinateSystem, srcRotationSequence, srcRotationSigns, srcFaceWindingOrder)
468 Вызывает convertFaceWinding(dna, srcCoordinateSystem, srcRotationSequence, srcRotationSigns, srcFaceWindingOrder)
470 Записывает в dna.descriptor.coordinateSystem.xAxis значение static_cast<std::uint16_t>(dstCoordinateSystem.x)
471 Записывает в dna.descriptor.coordinateSystem.yAxis значение static_cast<std::uint16_t>(dstCoordinateSystem.y)
472 Записывает в dna.descriptor.coordinateSystem.zAxis значение static_cast<std::uint16_t>(dstCoordinateSystem.z)
473 Записывает в dna.descriptorExt.rotationSequence значение dstRotationSequence
474 Записывает в dna.descriptorExt.rotationSign значение dstRotationSigns
475 Записывает в dna.descriptorExt.faceWindingOrder значение dstFaceWindingOrder
481 Если (dna.version.matches(FileVersion::v21))
482   Вызывает dna.ensureLayerIndexed(dna.descriptor.layerId(), dna.descriptor.layerVersion())
483   Вызывает dna.ensureLayerIndexed(dna.definition.layerId(), dna.definition.layerVersion())
484   Вызывает dna.ensureLayerIndexed(dna.behavior.layerId(), dna.behavior.layerVersion())
485   Вызывает dna.ensureLayerIndexed(dna.geometry.layerId(), dna.geometry.layerVersion())
490 Объявляет — constexpr std::uint16_t minDNAGeneration = high16(static_cast<std::uint32_t>(FileVersion::v28));
491 Объявляет — constexpr std::uint16_t minDNAVersion = low16(static_cast<std::uint32_t>(FileVersion::v28));
492 Если ((dna.version.generation == minDNAGeneration) && (dna.version.version < minDNAVersion))
495   Записывает в dna.version.version значение minDNAVersion
501 Вызывает dna.ensureLayerIndexed(dna.descriptorExt.layerId(), dna.descriptorExt.layerVersion())
```

<a id="sym-89629"></a>

## dna::CoordinateSystemConverter::CoordinateSystemConverter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.h, строка 13 · prototype

```
dna::CoordinateSystemConverter::CoordinateSystemConverter(const CoordinateSystem & dstCoordinateSystem_,RotationSequence dstRotationSequence_,const RotationSign & dstRotationSigns_,FaceWindingOrder dstFaceWindingOrder_,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0090.md#sym-89615)

<a id="sym-89630"></a>

## dna::CoordinateSystemConverter::convert

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.h, строка 18 · prototype

```
void dna::CoordinateSystemConverter::convert(DNA & dna)
```

[Разбор связанной реализации](symbols-0090.md#sym-89628)

<a id="sym-89631"></a>

## dna::CoordinateSystemConverter::convertNeutralJointTranslations

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.h, строка 21 · prototype

```
void dna::CoordinateSystemConverter::convertNeutralJointTranslations(DNA & dna,const CoordinateSystem & srcCoordinateSystem,RotationSequence srcRotationSequence,const RotationSign & srcRotationSigns,FaceWindingOrder srcFaceWindingOrder)
```

[Разбор связанной реализации](symbols-0090.md#sym-89616)

<a id="sym-89632"></a>

## dna::CoordinateSystemConverter::convertNeutralJointRotations

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.h, строка 26 · prototype

```
void dna::CoordinateSystemConverter::convertNeutralJointRotations(DNA & dna,const CoordinateSystem & srcCoordinateSystem,RotationSequence srcRotationSequence,const RotationSign & srcRotationSigns,FaceWindingOrder srcFaceWindingOrder)
```

[Разбор связанной реализации](symbols-0090.md#sym-89617)

<a id="sym-89633"></a>

## dna::CoordinateSystemConverter::convertJointDeltas

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.h, строка 31 · prototype

```
void dna::CoordinateSystemConverter::convertJointDeltas(DNA & dna,const CoordinateSystem & srcCoordinateSystem,RotationSequence srcRotationSequence,const RotationSign & srcRotationSigns,FaceWindingOrder srcFaceWindingOrder)
```

[Разбор связанной реализации](symbols-0090.md#sym-89618)

<a id="sym-89634"></a>

## dna::CoordinateSystemConverter::convertVertexPositions

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.h, строка 36 · prototype

```
void dna::CoordinateSystemConverter::convertVertexPositions(DNA & dna,const CoordinateSystem & srcCoordinateSystem,RotationSequence srcRotationSequence,const RotationSign & srcRotationSigns,FaceWindingOrder srcFaceWindingOrder)
```

[Разбор связанной реализации](symbols-0090.md#sym-89620)

<a id="sym-89635"></a>

## dna::CoordinateSystemConverter::convertVertexNormals

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.h, строка 41 · prototype

```
void dna::CoordinateSystemConverter::convertVertexNormals(DNA & dna,const CoordinateSystem & srcCoordinateSystem,RotationSequence srcRotationSequence,const RotationSign & srcRotationSigns,FaceWindingOrder srcFaceWindingOrder)
```

[Разбор связанной реализации](symbols-0090.md#sym-89621)

<a id="sym-89636"></a>

## dna::CoordinateSystemConverter::convertBlendShapeDeltas

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.h, строка 46 · prototype

```
void dna::CoordinateSystemConverter::convertBlendShapeDeltas(DNA & dna,const CoordinateSystem & srcCoordinateSystem,RotationSequence srcRotationSequence,const RotationSign & srcRotationSigns,FaceWindingOrder srcFaceWindingOrder)
```

[Разбор связанной реализации](symbols-0090.md#sym-89622)

<a id="sym-89637"></a>

## dna::CoordinateSystemConverter::convertRBFSolverRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.h, строка 51 · prototype

```
void dna::CoordinateSystemConverter::convertRBFSolverRawControlValues(DNA & dna,const CoordinateSystem & srcCoordinateSystem,RotationSequence srcRotationSequence,const RotationSign & srcRotationSigns,FaceWindingOrder srcFaceWindingOrder)
```

[Разбор связанной реализации](symbols-0090.md#sym-89623)

<a id="sym-89638"></a>

## dna::CoordinateSystemConverter::convertTwistAxes

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.h, строка 56 · prototype

```
void dna::CoordinateSystemConverter::convertTwistAxes(DNA & dna,const CoordinateSystem & srcCoordinateSystem,RotationSequence srcRotationSequence,const RotationSign & srcRotationSigns,FaceWindingOrder srcFaceWindingOrder)
```

[Разбор связанной реализации](symbols-0090.md#sym-89624)

<a id="sym-89639"></a>

## dna::CoordinateSystemConverter::convertFaceWinding

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/CoordinateSystemConverter.h, строка 61 · prototype

```
void dna::CoordinateSystemConverter::convertFaceWinding(DNA & dna,const CoordinateSystem & srcCoordinateSystem,RotationSequence srcRotationSequence,const RotationSign & srcRotationSigns,FaceWindingOrder srcFaceWindingOrder)
```

[Разбор связанной реализации](symbols-0090.md#sym-89626)

<a id="sym-89640"></a>

## dna::LODLimits::max

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/Limits.h, строка 10 · function

```
std::uint16_t dna::LODLimits::max()
```

AST · строки 10–12

```
11 Возвращает 0u
```

<a id="sym-89641"></a>

## dna::LODLimits::min

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/Limits.h, строка 14 · function

```
std::uint16_t dna::LODLimits::min()
```

AST · строки 14–16

```
15 Возвращает 32u
```

<a id="sym-89642"></a>

## dna::LODLimits::count

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/types/Limits.h, строка 18 · function

```
std::uint16_t dna::LODLimits::count()
```

AST · строки 18–21

```
19 Операция — static_assert(min() >= max(), "Min LOD value cannot be lower than Max LOD value.");
20 Возвращает static_cast<std::uint16_t>(min() - max() + 1)
```

<a id="sym-89643"></a>

## extd::clamp

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/Extd.h, строка 31 · function

```
T extd::clamp(T value,T low,T high)
```

AST · строки 31–33

```
32 Возвращает std::min(std::max(value, low), high)
```

<a id="sym-89644"></a>

## extd::roundUp

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/Extd.h, строка 36 · function

```
T extd::roundUp(T number,T multiple)
```

AST · строки 36–38

```
37 Возвращает static_cast<T>(((number + multiple - 1) / multiple) * multiple)
```

<a id="sym-89645"></a>

## extd::interpolate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/Extd.h, строка 41 · function

```
T extd::interpolate(T a,T b,T weight)
```

AST · строки 41–43

```
42 Возвращает a * (static_cast<T>(1) - weight) + b * weight
```

<a id="sym-89646"></a>

## extd::contains

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/Extd.h, строка 46 · function

```
bool extd::contains(TInputIterator first,TInputIterator last,const T & value)
```

AST · строки 46–48

```
47 Возвращает std::find(first, last, value) != last
```

<a id="sym-89647"></a>

## extd::contains

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/Extd.h, строка 51 · function

```
bool extd::contains(const TContainer & container,const T & value)
```

AST · строки 51–53

```
52 Возвращает contains(std::begin(container), std::end(container), value)
```

<a id="sym-89648"></a>

## extd::contains

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/Extd.h, строка 56 · function

```
bool extd::contains(const std::set<T> & container,const T & value)
```

AST · строки 56–58

```
57 Возвращает container.find(value) != container.end()
```

<a id="sym-89649"></a>

## extd::filter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/Extd.h, строка 61 · function

```
void extd::filter(std::vector<T,Args...> & source,Predicate pred)
```

AST · строки 61–69

```
62 Вызывает source.erase(std::remove_if(std::begin(source), std::end(source), [&source, &pred](const T& value) { const auto index = static_cast<std::size_t>(&value - &(source.front())); return !pred(value, index); }), source.end())
```

<a id="sym-89650"></a>

## extd::filter::__anon846bbf510102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/Extd.h, строка 64 · function

```
extd::filter::__anon846bbf510102(const T& value)
```

Лямбда AST · строки 64–67

```
64 Захват лямбды — [&source, &pred]
65 Объявляет — const auto index = static_cast<std::size_t>(&value - &(source.front()));
66 Возвращает !pred(value, index)
```

<a id="sym-89651"></a>

## extd::filter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/Extd.h, строка 72 · function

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

<a id="sym-89652"></a>

## extd::filter::__anon846bbf510202

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/Extd.h, строка 74 · function

```
extd::filter::__anon846bbf510202(const value_type& value)
```

Лямбда AST · строки 74–77

```
74 Захват лямбды — [&source, &pred]
75 Объявляет — const auto index = static_cast<std::size_t>(&value - source.data());
76 Возвращает !pred(value, index)
```

<a id="sym-89653"></a>

## extd::impl::LUTFilter::LUTFilter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/Extd.h, строка 92 · function

```
extd::impl::LUTFilter::LUTFilter(const TLUT & lut_)
```

AST · строки 92–94

```
92 Инициализирует — : lut{lut_}
93 Пустое тело функции.
```

<a id="sym-89654"></a>

## extd::impl::LUTFilter::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/Extd.h, строка 97 · function

```
std::enable_if<ChosenStrategy==LUTStrategy::ByValue,bool>::type extd::impl::LUTFilter::operator ()(const T & value,std::size_t)
```

Возвращает результат contains с аргументами lut, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает contains(lut, value)
```

<a id="sym-89655"></a>

## extd::impl::LUTFilter::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/Extd.h, строка 103 · function

```
std::enable_if<ChosenStrategy==LUTStrategy::ByPosition,bool>::type extd::impl::LUTFilter::operator ()(const T &,std::size_t index)
```

Возвращает результат contains с аргументами lut, index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает contains(lut, index)
```

<a id="sym-89656"></a>

## extd::byValue

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/Extd.h, строка 115 · function

```
impl::LUTFilter<TLookUpTable,impl::LUTStrategy::ByValue> extd::byValue(const TLookUpTable & lookUpTable)
```

AST · строки 115–117

```
116 Возвращает impl::LUTFilter<TLookUpTable, impl::LUTStrategy::ByValue>{lookUpTable}
```

<a id="sym-89657"></a>

## extd::byPosition

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/Extd.h, строка 120 · function

```
impl::LUTFilter<TLookUpTable,impl::LUTStrategy::ByPosition> extd::byPosition(const TLookUpTable & lookUpTable)
```

AST · строки 120–122

```
121 Возвращает impl::LUTFilter<TLookUpTable, impl::LUTStrategy::ByPosition>{lookUpTable}
```

<a id="sym-89658"></a>

## extd::minOf

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/Extd.h, строка 125 · function

```
TContainer::value_type extd::minOf(const TContainer & container,TComparator && comparator)
```

AST · строки 125–129

```
126 Операция — using ValueType = typename TContainer::value_type;
127 Объявляет — const auto it = std::min_element(container.begin(), container.end(), comparator);
128 Возвращает (it == container.end() ? ValueType{} : *it)
```

<a id="sym-89659"></a>

## extd::minOf

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/Extd.h, строка 132 · function

```
TContainer::value_type extd::minOf(const TContainer & container)
```

AST · строки 132–136

```
133 Операция — using ValueType = typename TContainer::value_type;
134 Объявляет — const auto compare = [](const ValueType& lhs, const ValueType& rhs) { return lhs < rhs; };
135 Возвращает minOf(container, compare)
```

<a id="sym-89660"></a>

## extd::minOf::__anon846bbf510302

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/Extd.h, строка 134 · function

```
extd::minOf::__anon846bbf510302(const ValueType& lhs, const ValueType& rhs)
```

Лямбда AST · строки 134–134

```
134 Захват лямбды — []
134 Возвращает lhs < rhs
```

<a id="sym-89661"></a>

## extd::maxOf

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/Extd.h, строка 139 · function

```
TContainer::value_type extd::maxOf(const TContainer & container,TComparator && comparator)
```

AST · строки 139–143

```
140 Операция — using ValueType = typename TContainer::value_type;
141 Объявляет — const auto it = std::max_element(container.begin(), container.end(), comparator);
142 Возвращает (it == container.end() ? ValueType{} : *it)
```

<a id="sym-89662"></a>

## extd::maxOf

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/Extd.h, строка 146 · function

```
TContainer::value_type extd::maxOf(const TContainer & container)
```

AST · строки 146–150

```
147 Операция — using ValueType = typename TContainer::value_type;
148 Объявляет — const auto compare = [](const ValueType& lhs, const ValueType& rhs) { return lhs < rhs; };
149 Возвращает maxOf(container, compare)
```

<a id="sym-89663"></a>

## extd::maxOf::__anon846bbf510402

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/Extd.h, строка 148 · function

```
extd::maxOf::__anon846bbf510402(const ValueType& lhs, const ValueType& rhs)
```

Лямбда AST · строки 148–148

```
148 Захват лямбды — []
148 Возвращает lhs < rhs
```

<a id="sym-89664"></a>

## extd::copy

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/Extd.h, строка 153 · function

```
void extd::copy(const TSource & source,TDestination & destination)
```

AST · строки 153–155

```
154 Вызывает std::copy(std::begin(source), std::end(source), std::back_inserter(destination))
```

<a id="sym-89665"></a>

## extd::copy

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/Extd.h, строка 158 · function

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

<a id="sym-89666"></a>

## extd::advanced

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/Extd.h, строка 173 · function

```
TIterator extd::advanced(TIterator source,TDistance distance)
```

AST · строки 173–176

```
174 Вызывает std::advance(source, static_cast<typename std::iterator_traits<TIterator>::difference_type>(distance))
175 Возвращает source
```

<a id="sym-89667"></a>

## extd::advanceWhile

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/Extd.h, строка 179 · function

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

<a id="sym-89668"></a>

## dna::operator &

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/ScopedEnumEx.h, строка 10 · function

```
std::enable_if<std::is_enum<TEnum>::value,TEnum>::type dna::operator &(TEnum lhs,TEnum rhs)
```

AST · строки 10–13

```
11 Операция — using Underlying = typename std::underlying_type<TEnum>::type;
12 Возвращает static_cast<TEnum>(static_cast<Underlying>(lhs) & static_cast<Underlying>(rhs))
```

<a id="sym-89669"></a>

## dna::operator |

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/ScopedEnumEx.h, строка 16 · function

```
std::enable_if<std::is_enum<TEnum>::value,TEnum>::type dna::operator |(TEnum lhs,TEnum rhs)
```

AST · строки 16–19

```
17 Операция — using Underlying = typename std::underlying_type<TEnum>::type;
18 Возвращает static_cast<TEnum>(static_cast<Underlying>(lhs) | static_cast<Underlying>(rhs))
```

<a id="sym-89670"></a>

## dna::operator ^

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/ScopedEnumEx.h, строка 22 · function

```
std::enable_if<std::is_enum<TEnum>::value,TEnum>::type dna::operator ^(TEnum lhs,TEnum rhs)
```

AST · строки 22–25

```
23 Операция — using Underlying = typename std::underlying_type<TEnum>::type;
24 Возвращает static_cast<TEnum>(static_cast<Underlying>(lhs) ^ static_cast<Underlying>(rhs))
```

<a id="sym-89671"></a>

## dna::operator ~

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/ScopedEnumEx.h, строка 28 · function

```
std::enable_if<std::is_enum<TEnum>::value,TEnum>::type dna::operator ~(TEnum value)
```

AST · строки 28–31

```
29 Операция — using Underlying = typename std::underlying_type<TEnum>::type;
30 Возвращает static_cast<TEnum>(~static_cast<Underlying>(value))
```

<a id="sym-89672"></a>

## dna::operator &=

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/ScopedEnumEx.h, строка 34 · function

```
std::enable_if<std::is_enum<TEnum>::value,TEnum>::type dna::operator &=(TEnum & lhs,TEnum rhs)
```

AST · строки 34–36

```
35 Возвращает lhs = (lhs & rhs)
```

<a id="sym-89673"></a>

## dna::operator |=

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/ScopedEnumEx.h, строка 39 · function

```
std::enable_if<std::is_enum<TEnum>::value,TEnum>::type dna::operator |=(TEnum & lhs,TEnum rhs)
```

AST · строки 39–41

```
40 Возвращает lhs = (lhs | rhs)
```

<a id="sym-89674"></a>

## dna::operator ^=

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/ScopedEnumEx.h, строка 44 · function

```
std::enable_if<std::is_enum<TEnum>::value,TEnum>::type dna::operator ^=(TEnum & lhs,TEnum rhs)
```

AST · строки 44–46

```
45 Возвращает lhs = (lhs ^ rhs)
```

<a id="sym-89675"></a>

## dna::contains

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/utils/ScopedEnumEx.h, строка 49 · function

```
std::enable_if<std::is_enum<TEnum>::value,bool>::type dna::contains(TEnum lhs,TEnum rhs)
```

AST · строки 49–51

```
50 Возвращает (lhs & rhs) == rhs
```

<a id="sym-89676"></a>

## dna::VersionInfo::getMajorVersion

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/version/DNAVersionInfo.cpp, строка 20 · function

```
int dna::VersionInfo::getMajorVersion()
```

AST · строки 20–22

```
21 Возвращает majorVersion
```

<a id="sym-89677"></a>

## dna::VersionInfo::getMinorVersion

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/version/DNAVersionInfo.cpp, строка 24 · function

```
int dna::VersionInfo::getMinorVersion()
```

AST · строки 24–26

```
25 Возвращает minorVersion
```

<a id="sym-89678"></a>

## dna::VersionInfo::getPatchVersion

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/version/DNAVersionInfo.cpp, строка 28 · function

```
int dna::VersionInfo::getPatchVersion()
```

AST · строки 28–30

```
29 Возвращает patchVersion
```

<a id="sym-89679"></a>

## dna::VersionInfo::getVersionString

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/version/DNAVersionInfo.cpp, строка 32 · function

```
StringView dna::VersionInfo::getVersionString()
```

AST · строки 32–34

```
33 Возвращает {versionString, std::strlen(versionString)}
```

<a id="sym-89680"></a>

## pma::MemoryResource::~MemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/MemoryResource.cpp, строка 7 · prototype

```
pma::MemoryResource::~MemoryResource()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-89681"></a>

## alignAddress

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/AlignedMemoryResource.cpp, строка 33 · function

```
std::uintptr_t alignAddress(std::uintptr_t address,std::size_t alignment)
```

AST · строки 33–37

```
34 Объявляет — const std::size_t mask = alignment - 1ul;
35 Вызывает assert((alignment & mask) == 0ul)
36 Возвращает (address + mask) & ~mask
```

<a id="sym-89682"></a>

## alignPointer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/AlignedMemoryResource.cpp, строка 40 · function

```
T * alignPointer(T * ptr,std::size_t alignment)
```

AST · строки 40–44

```
41 Объявляет — const std::uintptr_t address = reinterpret_cast<std::uintptr_t>(ptr);
42 Объявляет — const std::uintptr_t aligned = alignAddress(address, alignment);
43 Возвращает reinterpret_cast<T*>(aligned)
```

<a id="sym-89683"></a>

## alignedAlloc

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/AlignedMemoryResource.cpp, строка 46 · function

```
void * alignedAlloc(std::size_t size,std::size_t alignment)
```

AST · строки 46–63

```
47 Объявляет — const std::size_t actualSize = size + alignment;
48 Объявляет — char* pUnalignedChunk = new char[actualSize];
49 Объявляет — char* pAlignedChunk = alignPointer(pUnalignedChunk, alignment);
50 Если (pAlignedChunk == pUnalignedChunk)
53   Обновляет pAlignedChunk операцией += с alignment
58 Объявляет — std::ptrdiff_t shift = pAlignedChunk - pUnalignedChunk;
60 Вызывает assert(shift > 0 && shift <= 256)
61 Записывает в pAlignedChunk[-1] значение static_cast<char>(shift & 0xFF)
62 Возвращает static_cast<void*>(pAlignedChunk)
```

<a id="sym-89684"></a>

## alignedFree

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/AlignedMemoryResource.cpp, строка 65 · function

```
void alignedFree(void * ptr)
```

AST · строки 65–77

```
66 Если (ptr)
67   Объявляет — auto pAlignedChunk = reinterpret_cast<char*>(ptr);
68   Объявляет — std::ptrdiff_t shift = pAlignedChunk[-1];
70   Если (shift == 0)
71     Записывает в shift значение 256
74   Объявляет — auto pUnalignedChunk = pAlignedChunk - shift;
75   Операция — delete[] pUnalignedChunk
```

<a id="sym-89685"></a>

## pma::AlignedMemoryResource::allocate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/AlignedMemoryResource.cpp, строка 85 · function

```
void * pma::AlignedMemoryResource::allocate(std::size_t size,std::size_t alignment)
```

AST · строки 85–89

```
86 Объявляет — void* ptr;
87 Вызывает ALIGNED_ALLOC(ptr, alignment, size)
88 Возвращает ptr
```

<a id="sym-89686"></a>

## pma::AlignedMemoryResource::deallocate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/AlignedMemoryResource.cpp, строка 91 · function

```
void pma::AlignedMemoryResource::deallocate(void * ptr,std::size_t,std::size_t)
```

Передаёт управление ALIGNED_FREE с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает ALIGNED_FREE(ptr)
```

<a id="sym-89687"></a>

## pma::alignAddress

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/ArenaMemoryResource.cpp, строка 15 · function

```
std::uintptr_t pma::alignAddress(std::uintptr_t address,std::size_t alignment)
```

AST · строки 15–19

```
16 Объявляет — const std::size_t mask = alignment - 1ul;
17 Вызывает assert((alignment & mask) == 0ul)
18 Возвращает (address + mask) & ~mask
```

<a id="sym-89688"></a>

## pma::alignPointer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/ArenaMemoryResource.cpp, строка 22 · function

```
T * pma::alignPointer(T * ptr,std::size_t alignment)
```

AST · строки 22–26

```
23 Объявляет — const std::uintptr_t address = reinterpret_cast<std::uintptr_t>(ptr);
24 Объявляет — const std::uintptr_t aligned = alignAddress(address, alignment);
25 Возвращает reinterpret_cast<T*>(aligned)
```

<a id="sym-89689"></a>

## pma::ArenaMemoryResource::Impl::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/ArenaMemoryResource.cpp, строка 30 · function

```
Impl * pma::ArenaMemoryResource::Impl::create(std::size_t initialSize_,std::size_t regionSize_,float growthFactor_,MemoryResource * upstream_)
```

AST · строки 30–36

```
31 Если (upstream_ == nullptr)
32   Возвращает nullptr
34 Объявляет — PolyAllocator<Impl> alloc{upstream_};
35 Возвращает alloc.newObject(initialSize_, regionSize_, growthFactor_, upstream_)
```

<a id="sym-89690"></a>

## pma::ArenaMemoryResource::Impl::destroy

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/ArenaMemoryResource.cpp, строка 38 · function

```
void pma::ArenaMemoryResource::Impl::destroy(Impl * instance)
```

AST · строки 38–41

```
39 Объявляет — PolyAllocator<Impl> alloc{instance->upstream};
40 Вызывает alloc.deleteObject(instance)
```

<a id="sym-89691"></a>

## pma::ArenaMemoryResource::Impl::Impl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/ArenaMemoryResource.cpp, строка 43 · function

```
pma::ArenaMemoryResource::Impl::Impl(std::size_t initialSize_,std::size_t regionSize_,float growthFactor_,MemoryResource * upstream_)
```

AST · строки 43–51

```
43 Инициализирует — : arenas{upstream_}, regionSize{regionSize_}, growthFactor{growthFactor_}, upstream{upstream_}, ptr{nullptr}
49 Вызывает assert(upstream != nullptr)
50 Вызывает allocateArena(initialSize_)
```

<a id="sym-89692"></a>

## pma::ArenaMemoryResource::Impl::~Impl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/ArenaMemoryResource.cpp, строка 53 · function

```
pma::ArenaMemoryResource::Impl::~Impl()
```

AST · строки 53–58

```
54 Цикл — for (auto it = arenas.rbegin(); it != arenas.rend(); ++it)
55   Вызывает upstream->deallocate(it->memory, it->size, alignof(std::max_align_t))
57 Вызывает arenas.clear()
```

<a id="sym-89693"></a>

## pma::ArenaMemoryResource::Impl::Impl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/ArenaMemoryResource.cpp, строка 60 · prototype

```
pma::ArenaMemoryResource::Impl::Impl(const Impl &)
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-89694"></a>

## pma::ArenaMemoryResource::Impl::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/ArenaMemoryResource.cpp, строка 61 · prototype

```
Impl & pma::ArenaMemoryResource::Impl::operator =(const Impl &)
```

Явное объявление · строки 61–61

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-89695"></a>

## pma::ArenaMemoryResource::Impl::Impl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/ArenaMemoryResource.cpp, строка 63 · prototype

```
pma::ArenaMemoryResource::Impl::Impl(Impl &&)
```

Явное объявление · строки 63–63

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-89696"></a>

## pma::ArenaMemoryResource::Impl::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/ArenaMemoryResource.cpp, строка 64 · prototype

```
Impl & pma::ArenaMemoryResource::Impl::operator =(Impl &&)
```

Явное объявление · строки 64–64

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-89697"></a>

## pma::ArenaMemoryResource::Impl::allocate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/ArenaMemoryResource.cpp, строка 66 · function

```
void * pma::ArenaMemoryResource::Impl::allocate(std::size_t size,std::size_t alignment)
```

AST · строки 66–91

```
67 Объявляет — auto pAligned = alignPointer(ptr, alignment);
70 Объявляет — const auto alignmentCorrection = static_cast<std::size_t>(static_cast<char*>(pAligned) - static_cast<char*>(ptr));
71 Объявляет — const auto neededSize = size + alignmentCorrection;
73 Вызывает assert(!arenas.empty())
74 Объявляет — const auto& currentArena = arenas.back();
75 Если ((static_cast<char*>(ptr) + neededSize) > (static_cast<char*>(currentArena.memory) + currentArena.size))
79   Объявляет — const bool isFirstAdditional = (arenas.size() == 1ul);
80   Объявляет — const std::size_t newArenaSize = (isFirstAdditional ? regionSize : static_cast<std::size_t>(std::lroundf(static_cast<float>(currentArena.size) * growthFactor)));
84   Вызывает allocateArena(newArenaSize)
86   Возвращает allocate(size, alignment)
89 Записывает в ptr значение static_cast<void*>(static_cast<char*>(ptr) + neededSize)
90 Возвращает pAligned
```

<a id="sym-89698"></a>

## pma::ArenaMemoryResource::Impl::getUpstreamMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/ArenaMemoryResource.cpp, строка 93 · function

```
MemoryResource * pma::ArenaMemoryResource::Impl::getUpstreamMemoryResource() const
```

AST · строки 93–95

```
94 Возвращает upstream
```

<a id="sym-89699"></a>

## pma::ArenaMemoryResource::Impl::allocateArena

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/ArenaMemoryResource.cpp, строка 98 · function

```
void pma::ArenaMemoryResource::Impl::allocateArena(std::size_t size)
```

AST · строки 98–109

```
99 Если (!arenas.empty() && (arenas.back().memory == ptr))
103   Объявляет — auto unusedArena = arenas.back();
104   Вызывает arenas.pop_back()
105   Вызывает upstream->deallocate(unusedArena.memory, unusedArena.size, alignof(std::max_align_t))
107 Вызывает arenas.push_back({upstream->allocate(size, alignof(std::max_align_t)), size})
108 Записывает в ptr значение arenas.back().memory
```

<a id="sym-89700"></a>

## pma::ArenaMemoryResource::ArenaMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/ArenaMemoryResource.cpp, строка 124 · function

```
pma::ArenaMemoryResource::ArenaMemoryResource(std::size_t initialSize,std::size_t regionSize,float growthFactor,MemoryResource * upstream)
```

AST · строки 124–129

```
127 Инициализирует — : pImpl{makeScoped<Impl, FactoryCreate, FactoryDestroy>(initialSize, regionSize, growthFactor, upstream)}
128 Пустое тело функции.
```

<a id="sym-89701"></a>

## pma::ArenaMemoryResource::ArenaMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/ArenaMemoryResource.cpp, строка 131 · function

```
pma::ArenaMemoryResource::ArenaMemoryResource(std::size_t regionSize,float growthFactor,MemoryResource * upstream)
```

AST · строки 131–133

```
131 Инициализирует — : ArenaMemoryResource{regionSize, regionSize, growthFactor, upstream}
132 Пустое тело функции.
```

<a id="sym-89702"></a>

## pma::ArenaMemoryResource::ArenaMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/ArenaMemoryResource.cpp, строка 135 · function

```
pma::ArenaMemoryResource::ArenaMemoryResource(std::size_t regionSize,MemoryResource * upstream)
```

AST · строки 135–137

```
135 Инициализирует — : ArenaMemoryResource{regionSize, regionSize, 1.0f, upstream}
136 Пустое тело функции.
```

<a id="sym-89703"></a>

## pma::ArenaMemoryResource::~ArenaMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/ArenaMemoryResource.cpp, строка 139 · prototype

```
pma::ArenaMemoryResource::~ArenaMemoryResource()
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-89704"></a>

## pma::ArenaMemoryResource::ArenaMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/ArenaMemoryResource.cpp, строка 140 · prototype

```
pma::ArenaMemoryResource::ArenaMemoryResource(ArenaMemoryResource &&)
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-89705"></a>

## pma::ArenaMemoryResource::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/ArenaMemoryResource.cpp, строка 141 · prototype

```
ArenaMemoryResource & pma::ArenaMemoryResource::operator =(ArenaMemoryResource &&)
```

Явное объявление · строки 141–141

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-89706"></a>

## pma::ArenaMemoryResource::allocate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/ArenaMemoryResource.cpp, строка 143 · function

```
void * pma::ArenaMemoryResource::allocate(std::size_t size,std::size_t alignment)
```

Возвращает результат pImpl->allocate с аргументами size, alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–145

```
144 Возвращает pImpl->allocate(size, alignment)
```

<a id="sym-89707"></a>

## pma::ArenaMemoryResource::deallocate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/ArenaMemoryResource.cpp, строка 147 · function

```
void pma::ArenaMemoryResource::deallocate(void *,std::size_t,std::size_t)
```

AST · строки 147–149

```
147 Пустое тело функции.
```

<a id="sym-89708"></a>

## pma::ArenaMemoryResource::getUpstreamMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/ArenaMemoryResource.cpp, строка 151 · function

```
MemoryResource * pma::ArenaMemoryResource::getUpstreamMemoryResource() const
```

Возвращает результат pImpl->getUpstreamMemoryResource без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–153

```
152 Возвращает pImpl->getUpstreamMemoryResource()
```

<a id="sym-89709"></a>

## pma::DefaultMemoryResource::allocate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/DefaultMemoryResource.cpp, строка 10 · function

```
void * pma::DefaultMemoryResource::allocate(std::size_t size,std::size_t)
```

Возвращает результат std::malloc с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает std::malloc(size)
```

<a id="sym-89710"></a>

## pma::DefaultMemoryResource::deallocate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/pma/resources/DefaultMemoryResource.cpp, строка 15 · function

```
void pma::DefaultMemoryResource::deallocate(void * ptr,std::size_t,std::size_t)
```

Передаёт управление std::free с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает std::free(ptr)
```

<a id="sym-89711"></a>

## tdm::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/TypeDefs.h, строка 30 · function

```
void tdm::load(Archive & archive,tdm::fmat3 & value)
```

AST · строки 30–39

```
31 Вызывает archive.label("value")
32 Вызывает value.apply([archive](tdm::fmat3::row_type& row, tdm::dim_t ri) mutable { row.apply([archive, ri](tdm::fmat3::value_type& v, tdm::dim_t ci) mutable { RL_UNUSED(ri); RL_UNUSED(ci); archive(v); }); })
```

<a id="sym-89712"></a>

## tdm::load::__anon90f2d9dd0102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/TypeDefs.h, строка 32 · function

```
tdm::load::__anon90f2d9dd0102(tdm::fmat3::row_type& row, tdm::dim_t ri)
```

Лямбда AST · строки 32–38

```
32 Захват лямбды — [archive]
33 Вызывает row.apply([archive, ri](tdm::fmat3::value_type& v, tdm::dim_t ci) mutable { RL_UNUSED(ri); RL_UNUSED(ci); archive(v); })
```

<a id="sym-89713"></a>

## tdm::load::__anon90f2d9dd0102::__anon90f2d9dd0202

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/TypeDefs.h, строка 33 · function

```
tdm::load::__anon90f2d9dd0102::__anon90f2d9dd0202(tdm::fmat3::value_type& v, tdm::dim_t ci)
```

Лямбда AST · строки 33–37

```
33 Захват лямбды — [archive, ri]
34 Вызывает RL_UNUSED(ri)
35 Вызывает RL_UNUSED(ci)
36 Вызывает archive(v)
```

<a id="sym-89714"></a>

## tdm::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/TypeDefs.h, строка 42 · function

```
void tdm::save(Archive & archive,tdm::fmat3 & value)
```

AST · строки 42–51

```
43 Вызывает archive.label("value")
44 Вызывает value.apply([archive](tdm::fmat3::row_type& row, tdm::dim_t ri) mutable { row.apply([archive, ri](tdm::fmat3::value_type& v, tdm::dim_t ci) mutable { RL_UNUSED(ri); RL_UNUSED(ci); archive(v); }); })
```

<a id="sym-89715"></a>

## tdm::save::__anon90f2d9dd0302

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/TypeDefs.h, строка 44 · function

```
tdm::save::__anon90f2d9dd0302(tdm::fmat3::row_type& row, tdm::dim_t ri)
```

Лямбда AST · строки 44–50

```
44 Захват лямбды — [archive]
45 Вызывает row.apply([archive, ri](tdm::fmat3::value_type& v, tdm::dim_t ci) mutable { RL_UNUSED(ri); RL_UNUSED(ci); archive(v); })
```

<a id="sym-89716"></a>

## tdm::save::__anon90f2d9dd0302::__anon90f2d9dd0402

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/TypeDefs.h, строка 45 · function

```
tdm::save::__anon90f2d9dd0302::__anon90f2d9dd0402(tdm::fmat3::value_type& v, tdm::dim_t ci)
```

Лямбда AST · строки 45–49

```
45 Захват лямбды — [archive, ri]
46 Вызывает RL_UNUSED(ri)
47 Вызывает RL_UNUSED(ci)
48 Вызывает archive(v)
```

<a id="sym-89717"></a>

## tdm::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/TypeDefs.h, строка 63 · function

```
void tdm::load(Archive & archive,tdm::coord_sys & value)
```

AST · строки 63–77

```
64 Объявляет — std::uint32_t tmp = {};
66 Вызывает archive.label("x")
67 Вызывает archive(tmp)
68 Записывает в value.x значение static_cast<tdm::axis_dir>(tmp)
70 Вызывает archive.label("y")
71 Вызывает archive(tmp)
72 Записывает в value.y значение static_cast<tdm::axis_dir>(tmp)
74 Вызывает archive.label("z")
75 Вызывает archive(tmp)
76 Записывает в value.z значение static_cast<tdm::axis_dir>(tmp)
```

<a id="sym-89718"></a>

## tdm::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/TypeDefs.h, строка 80 · function

```
void tdm::save(Archive & archive,tdm::coord_sys & value)
```

AST · строки 80–89

```
81 Вызывает archive.label("x")
82 Вызывает archive(static_cast<std::uint32_t>(value.x))
84 Вызывает archive.label("y")
85 Вызывает archive(static_cast<std::uint32_t>(value.y))
87 Вызывает archive.label("z")
88 Вызывает archive(static_cast<std::uint32_t>(value.z))
```

<a id="sym-89719"></a>

## tdm::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/TypeDefs.h, строка 97 · function

```
void tdm::load(Archive & archive,tdm::rot_seq & value)
```

AST · строки 97–102

```
98 Вызывает archive.label("value")
99 Объявляет — std::uint32_t tmp = {};
100 Вызывает archive(tmp)
101 Записывает в value значение static_cast<tdm::rot_seq>(tmp)
```

<a id="sym-89720"></a>

## tdm::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/TypeDefs.h, строка 105 · function

```
void tdm::save(Archive & archive,tdm::rot_seq & value)
```

AST · строки 105–108

```
106 Вызывает archive.label("value")
107 Вызывает archive(static_cast<std::uint32_t>(value))
```

<a id="sym-89721"></a>

## tdm::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/TypeDefs.h, строка 116 · function

```
void tdm::load(Archive & archive,tdm::rot_sign & value)
```

AST · строки 116–130

```
117 Объявляет — std::uint32_t tmp = {};
119 Вызывает archive.label("x")
120 Вызывает archive(tmp)
121 Записывает в value.x значение static_cast<tdm::rot_dir>(tmp)
123 Вызывает archive.label("y")
124 Вызывает archive(tmp)
125 Записывает в value.y значение static_cast<tdm::rot_dir>(tmp)
127 Вызывает archive.label("z")
128 Вызывает archive(tmp)
129 Записывает в value.z значение static_cast<tdm::rot_dir>(tmp)
```

<a id="sym-89722"></a>

## tdm::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/TypeDefs.h, строка 133 · function

```
void tdm::save(Archive & archive,tdm::rot_sign & value)
```

AST · строки 133–142

```
134 Вызывает archive.label("x")
135 Вызывает archive(static_cast<std::uint32_t>(value.x))
137 Вызывает archive.label("y")
138 Вызывает archive(static_cast<std::uint32_t>(value.y))
140 Вызывает archive.label("z")
141 Вызывает archive(static_cast<std::uint32_t>(value.z))
```

<a id="sym-89723"></a>

## rl4::AnimatedMaps::~AnimatedMaps

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMaps.cpp, строка 7 · prototype

```
rl4::AnimatedMaps::~AnimatedMaps()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-89724"></a>

## rl4::AnimatedMaps::~AnimatedMaps

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMaps.h, строка 19 · prototype

```
rl4::AnimatedMaps::~AnimatedMaps()
```

[Разбор связанной реализации](symbols-0090.md#sym-89723)

<a id="sym-89725"></a>

## rl4::AnimatedMaps::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMaps.h, строка 22 · prototype

```
AnimatedMapsOutputInstance::Pointer rl4::AnimatedMaps::createInstance(MemoryResource * memRes) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89726"></a>

## rl4::AnimatedMaps::getAnimatedMapIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMaps.h, строка 23 · prototype

```
ConstArrayView<std::uint16_t> rl4::AnimatedMaps::getAnimatedMapIndicesForLOD(std::uint16_t) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89727"></a>

## rl4::AnimatedMaps::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMaps.h, строка 24 · prototype

```
void rl4::AnimatedMaps::calculate(const ControlsInputInstance * inputs,AnimatedMapsOutputInstance * outputs,std::uint16_t lod) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89728"></a>

## rl4::AnimatedMaps::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMaps.h, строка 25 · prototype

```
void rl4::AnimatedMaps::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89729"></a>

## rl4::AnimatedMaps::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMaps.h, строка 26 · prototype

```
void rl4::AnimatedMaps::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89730"></a>

## rl4::createAnimatedMapsOutputInstanceFactory

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsFactory.cpp, строка 21 · function

```
AnimatedMapsOutputInstance::Factory rl4::createAnimatedMapsOutputInstanceFactory(const Configuration &,std::uint16_t animatedMapCount)
```

AST · строки 21–27

```
23 Возвращает [=](MemoryResource* memRes) { return UniqueInstance<AnimatedMapsImplOutputInstance, AnimatedMapsOutputInstance>::with(memRes).create(animatedMapCount, memRes); }
```

<a id="sym-89731"></a>

## rl4::createAnimatedMapsOutputInstanceFactory::__anon292e6a030102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsFactory.cpp, строка 23 · function

```
rl4::createAnimatedMapsOutputInstanceFactory::__anon292e6a030102(MemoryResource* memRes)
```

Лямбда AST · строки 23–26

```
23 Захват лямбды — [=]
24 Возвращает UniqueInstance<AnimatedMapsImplOutputInstance, AnimatedMapsOutputInstance>::with(memRes).create(animatedMapCount, memRes)
```

<a id="sym-89732"></a>

## rl4::AnimatedMapsFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsFactory.cpp, строка 29 · function

```
AnimatedMaps::Pointer rl4::AnimatedMapsFactory::create(const Configuration & config,RigMetadata * meta,MemoryResource * memRes)
```

AST · строки 29–41

```
30 Объявляет — const EvaluatorType type = meta->popFrontEvaluator();
32 Если (type == EvaluatorType::Null)
33   Вызывает meta->pushBackEvaluator(EvaluatorType::Null)
34   Возвращает UniqueInstance<AnimatedMapsNull, AnimatedMaps>::with(memRes).create()
37 Вызывает meta->pushBackEvaluator(EvaluatorType::Concrete)
38 Объявляет — auto instanceFactory = createAnimatedMapsOutputInstanceFactory(config, meta->animatedMapCount);
39 Объявляет — auto moduleFactory = UniqueInstance<AnimatedMapsImpl, AnimatedMaps>::with(memRes);
40 Возвращает moduleFactory.create(Vector<std::uint16_t>{memRes}, ConditionalTable{memRes}, instanceFactory)
```

<a id="sym-89733"></a>

## rl4::AnimatedMapsFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsFactory.cpp, строка 43 · function

```
AnimatedMaps::Pointer rl4::AnimatedMapsFactory::create(const Configuration & config,RigMetadata * meta,const dna::Reader * reader,Controls * controls,MemoryResource * memRes)
```

AST · строки 43–98

```
48 Если (!config.loadAnimatedMaps || (reader->getLODCount() == 0u) || (reader->getAnimatedMapLODs().size() == 0u))
49   Вызывает meta->pushBackEvaluator(EvaluatorType::Null)
50   Возвращает UniqueInstance<AnimatedMapsNull, AnimatedMaps>::with(memRes).create()
53 Вызывает meta->pushBackEvaluator(EvaluatorType::Concrete)
54 Объявляет — Vector<std::uint16_t> lods{memRes};
55 Объявляет — Vector<std::uint16_t> inputIndices{memRes};
56 Объявляет — Vector<std::uint16_t> outputIndices{memRes};
57 Объявляет — Vector<float> fromValues{memRes};
58 Объявляет — Vector<float> toValues{memRes};
59 Объявляет — Vector<float> slopeValues{memRes};
60 Объявляет — Vector<float> cutValues{memRes};
62 Вызывает extd::copy(reader->getAnimatedMapLODs(), lods)
63 Вызывает extd::copy(reader->getAnimatedMapInputIndices(), inputIndices)
64 Вызывает extd::copy(reader->getAnimatedMapOutputIndices(), outputIndices)
65 Вызывает extd::copy(reader->getAnimatedMapFromValues(), fromValues)
66 Вызывает extd::copy(reader->getAnimatedMapToValues(), toValues)
67 Вызывает extd::copy(reader->getAnimatedMapSlopeValues(), slopeValues)
68 Вызывает extd::copy(reader->getAnimatedMapCutValues(), cutValues)
71 Вызывает assert(fromValues.size() == toValues.size())
72 Цикл — for (std::size_t i = 0ul; i < fromValues.size(); ++i)
73   Если (fromValues[i] > toValues[i])
74     Вызывает std::swap(fromValues[i], toValues[i])
78 Цикл — for (std::uint16_t lod = {}; lod < static_cast<std::uint16_t>(lods.size()); ++lod)
79   Объявляет — ConstArrayView<std::uint16_t> inputIndicesForLOD(inputIndices.data(), lods[lod]);
80   Вызывает controls->registerControls(lod, inputIndicesForLOD)
83 Объявляет — const auto inputCount = static_cast<std::uint16_t>(reader->getRawControlCount() + reader->getPSDCount());
84 Объявляет — const auto outputCount = reader->getAnimatedMapCount();
85 Объявляет — ConditionalTable conditionals{std::move(inputIndices), std::move(outputIndices), std::move(fromValues), std::move(toValues), std::move(slopeValues), std::move(cutValues), inputCount, outputCount, memRes};
95 Объявляет — auto instanceFactory = createAnimatedMapsOutputInstanceFactory(config, outputCount);
96 Объявляет — auto moduleFactory = UniqueInstance<AnimatedMapsImpl, AnimatedMaps>::with(memRes);
97 Возвращает moduleFactory.create(std::move(lods), std::move(conditionals), instanceFactory)
```

<a id="sym-89734"></a>

## rl4::AnimatedMapsFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsFactory.h, строка 16 · prototype

```
AnimatedMaps::Pointer rl4::AnimatedMapsFactory::create(const Configuration & config,RigMetadata * meta,const dna::Reader * reader,Controls * controls,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0090.md#sym-89733)

<a id="sym-89735"></a>

## rl4::AnimatedMapsFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsFactory.h, строка 17 · prototype

```
AnimatedMaps::Pointer rl4::AnimatedMapsFactory::create(const Configuration & config,RigMetadata * meta,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0090.md#sym-89732)

<a id="sym-89736"></a>

## rl4::AnimatedMapsImpl::AnimatedMapsImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsImpl.cpp, строка 15 · function

```
rl4::AnimatedMapsImpl::AnimatedMapsImpl(Vector<std::uint16_t> && lods_,ConditionalTable && conditionals_,AnimatedMapsOutputInstance::Factory instanceFactory_)
```

AST · строки 15–21

```
17 Инициализирует — : lods{std::move(lods_)}, conditionals{std::move(conditionals_)}, instanceFactory{instanceFactory_}
20 Пустое тело функции.
```

<a id="sym-89737"></a>

## rl4::AnimatedMapsImpl::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsImpl.cpp, строка 23 · function

```
AnimatedMapsOutputInstance::Pointer rl4::AnimatedMapsImpl::createInstance(MemoryResource * instanceMemRes) const
```

Возвращает результат instanceFactory с аргументами instanceMemRes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–25

```
24 Возвращает instanceFactory(instanceMemRes)
```

<a id="sym-89738"></a>

## rl4::AnimatedMapsImpl::getAnimatedMapIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsImpl.cpp, строка 27 · function

```
ConstArrayView<std::uint16_t> rl4::AnimatedMapsImpl::getAnimatedMapIndicesForLOD(std::uint16_t lod) const
```

AST · строки 27–31

```
28 Вызывает assert(lod < lods.size())
29 Объявляет — const auto outputIndices = conditionals.getOutputIndices();
30 Возвращает outputIndices.subview(0ul, lods[lod])
```

<a id="sym-89739"></a>

## rl4::AnimatedMapsImpl::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsImpl.cpp, строка 33 · function

```
void rl4::AnimatedMapsImpl::calculate(const ControlsInputInstance * inputs,AnimatedMapsOutputInstance * outputs,std::uint16_t lod) const
```

AST · строки 33–38

```
36 Вызывает assert(lod < lods.size())
37 Вызывает conditionals.calculateForward(inputs->getInputBuffer().data(), outputs->getOutputBuffer().data(), lods[lod])
```

<a id="sym-89740"></a>

## rl4::AnimatedMapsImpl::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsImpl.cpp, строка 40 · function

```
void rl4::AnimatedMapsImpl::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

Передаёт управление archive с аргументами lods, conditionals. Сам вызов записан как отдельная инструкция.

AST · строки 40–42

```
41 Вызывает archive(lods, conditionals)
```

<a id="sym-89741"></a>

## rl4::AnimatedMapsImpl::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsImpl.cpp, строка 44 · function

```
void rl4::AnimatedMapsImpl::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

Передаёт управление archive с аргументами lods, conditionals. Сам вызов записан как отдельная инструкция.

AST · строки 44–46

```
45 Вызывает archive(lods, conditionals)
```

<a id="sym-89742"></a>

## rl4::AnimatedMapsImpl::AnimatedMapsImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsImpl.h, строка 18 · prototype

```
rl4::AnimatedMapsImpl::AnimatedMapsImpl(Vector<std::uint16_t> && lods_,ConditionalTable && conditionals_,AnimatedMapsOutputInstance::Factory instanceFactory_)
```

[Разбор связанной реализации](symbols-0090.md#sym-89736)

<a id="sym-89743"></a>

## rl4::AnimatedMapsImpl::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsImpl.h, строка 21 · prototype

```
AnimatedMapsOutputInstance::Pointer rl4::AnimatedMapsImpl::createInstance(MemoryResource * instanceMemRes) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89737)

<a id="sym-89744"></a>

## rl4::AnimatedMapsImpl::getAnimatedMapIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsImpl.h, строка 22 · prototype

```
ConstArrayView<std::uint16_t> rl4::AnimatedMapsImpl::getAnimatedMapIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89738)

<a id="sym-89745"></a>

## rl4::AnimatedMapsImpl::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsImpl.h, строка 23 · prototype

```
void rl4::AnimatedMapsImpl::calculate(const ControlsInputInstance * inputs,AnimatedMapsOutputInstance * outputs,std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89739)

<a id="sym-89746"></a>

## rl4::AnimatedMapsImpl::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsImpl.h, строка 24 · prototype

```
void rl4::AnimatedMapsImpl::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

[Разбор связанной реализации](symbols-0090.md#sym-89740)

<a id="sym-89747"></a>

## rl4::AnimatedMapsImpl::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsImpl.h, строка 25 · prototype

```
void rl4::AnimatedMapsImpl::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

[Разбор связанной реализации](symbols-0090.md#sym-89741)

<a id="sym-89748"></a>

## rl4::AnimatedMapsImplOutputInstance::AnimatedMapsImplOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsImplOutputInstance.cpp, строка 19 · function

```
rl4::AnimatedMapsImplOutputInstance::AnimatedMapsImplOutputInstance(std::uint16_t animatedMapCount,MemoryResource * memRes)
```

AST · строки 19–21

```
19 Инициализирует — : outputBuffer{animatedMapCount, {}, memRes}
20 Пустое тело функции.
```

<a id="sym-89749"></a>

## rl4::AnimatedMapsImplOutputInstance::getOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsImplOutputInstance.cpp, строка 23 · function

```
ArrayView<float> rl4::AnimatedMapsImplOutputInstance::getOutputBuffer()
```

AST · строки 23–25

```
24 Возвращает ArrayView<float>{outputBuffer}
```

<a id="sym-89750"></a>

## rl4::AnimatedMapsImplOutputInstance::resetOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsImplOutputInstance.cpp, строка 27 · function

```
void rl4::AnimatedMapsImplOutputInstance::resetOutputBuffer()
```

AST · строки 27–29

```
28 Вызывает std::fill(outputBuffer.begin(), outputBuffer.end(), 0.0f)
```

<a id="sym-89751"></a>

## rl4::AnimatedMapsImplOutputInstance::AnimatedMapsImplOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsImplOutputInstance.h, строка 14 · prototype

```
rl4::AnimatedMapsImplOutputInstance::AnimatedMapsImplOutputInstance(std::uint16_t animatedMapCount,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0090.md#sym-89748)

<a id="sym-89752"></a>

## rl4::AnimatedMapsImplOutputInstance::getOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsImplOutputInstance.h, строка 15 · prototype

```
ArrayView<float> rl4::AnimatedMapsImplOutputInstance::getOutputBuffer()
```

[Разбор связанной реализации](symbols-0090.md#sym-89749)

<a id="sym-89753"></a>

## rl4::AnimatedMapsImplOutputInstance::resetOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsImplOutputInstance.h, строка 16 · prototype

```
void rl4::AnimatedMapsImplOutputInstance::resetOutputBuffer()
```

[Разбор связанной реализации](symbols-0090.md#sym-89750)

<a id="sym-89754"></a>

## rl4::AnimatedMapsNull::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsNull.cpp, строка 9 · function

```
AnimatedMapsOutputInstance::Pointer rl4::AnimatedMapsNull::createInstance(MemoryResource * instanceMemRes) const
```

AST · строки 9–11

```
10 Возвращает UniqueInstance<AnimatedMapsNullOutputInstance, AnimatedMapsOutputInstance>::with(instanceMemRes).create()
```

<a id="sym-89755"></a>

## rl4::AnimatedMapsNull::getAnimatedMapIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsNull.cpp, строка 13 · function

```
ConstArrayView<std::uint16_t> rl4::AnimatedMapsNull::getAnimatedMapIndicesForLOD(std::uint16_t) const
```

AST · строки 13–15

```
14 Возвращает {}
```

<a id="sym-89756"></a>

## rl4::AnimatedMapsNull::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsNull.cpp, строка 17 · function

```
void rl4::AnimatedMapsNull::calculate(const ControlsInputInstance *,AnimatedMapsOutputInstance *,std::uint16_t) const
```

AST · строки 17–20

```
19 Пустое тело функции.
```

<a id="sym-89757"></a>

## rl4::AnimatedMapsNull::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsNull.cpp, строка 22 · function

```
void rl4::AnimatedMapsNull::load(terse::BinaryInputArchive<BoundedIOStream> &)
```

AST · строки 22–23

```
22 Пустое тело функции.
```

<a id="sym-89758"></a>

## rl4::AnimatedMapsNull::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsNull.cpp, строка 25 · function

```
void rl4::AnimatedMapsNull::save(terse::BinaryOutputArchive<BoundedIOStream> &)
```

AST · строки 25–26

```
25 Пустое тело функции.
```

<a id="sym-89759"></a>

## rl4::AnimatedMapsNull::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsNull.h, строка 18 · prototype

```
AnimatedMapsOutputInstance::Pointer rl4::AnimatedMapsNull::createInstance(MemoryResource * instanceMemRes) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89754)

<a id="sym-89760"></a>

## rl4::AnimatedMapsNull::getAnimatedMapIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsNull.h, строка 19 · prototype

```
ConstArrayView<std::uint16_t> rl4::AnimatedMapsNull::getAnimatedMapIndicesForLOD(std::uint16_t) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89755)

<a id="sym-89761"></a>

## rl4::AnimatedMapsNull::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsNull.h, строка 20 · prototype

```
void rl4::AnimatedMapsNull::calculate(const ControlsInputInstance *,AnimatedMapsOutputInstance *,std::uint16_t) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89756)

<a id="sym-89762"></a>

## rl4::AnimatedMapsNull::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsNull.h, строка 23 · prototype

```
void rl4::AnimatedMapsNull::load(terse::BinaryInputArchive<BoundedIOStream> &)
```

[Разбор связанной реализации](symbols-0090.md#sym-89757)

<a id="sym-89763"></a>

## rl4::AnimatedMapsNull::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsNull.h, строка 24 · prototype

```
void rl4::AnimatedMapsNull::save(terse::BinaryOutputArchive<BoundedIOStream> &)
```

[Разбор связанной реализации](symbols-0090.md#sym-89758)

<a id="sym-89764"></a>

## rl4::AnimatedMapsNullOutputInstance::getOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsNullOutputInstance.cpp, строка 9 · function

```
ArrayView<float> rl4::AnimatedMapsNullOutputInstance::getOutputBuffer()
```

AST · строки 9–11

```
10 Возвращает {}
```

<a id="sym-89765"></a>

## rl4::AnimatedMapsNullOutputInstance::resetOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsNullOutputInstance.cpp, строка 13 · function

```
void rl4::AnimatedMapsNullOutputInstance::resetOutputBuffer()
```

AST · строки 13–14

```
13 Пустое тело функции.
```

<a id="sym-89766"></a>

## rl4::AnimatedMapsNullOutputInstance::getOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsNullOutputInstance.h, строка 12 · prototype

```
ArrayView<float> rl4::AnimatedMapsNullOutputInstance::getOutputBuffer()
```

[Разбор связанной реализации](symbols-0090.md#sym-89764)

<a id="sym-89767"></a>

## rl4::AnimatedMapsNullOutputInstance::resetOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsNullOutputInstance.h, строка 13 · prototype

```
void rl4::AnimatedMapsNullOutputInstance::resetOutputBuffer()
```

[Разбор связанной реализации](symbols-0090.md#sym-89765)

<a id="sym-89768"></a>

## rl4::AnimatedMapsOutputInstance::~AnimatedMapsOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsOutputInstance.cpp, строка 7 · prototype

```
rl4::AnimatedMapsOutputInstance::~AnimatedMapsOutputInstance()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-89769"></a>

## rl4::AnimatedMapsOutputInstance::~AnimatedMapsOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsOutputInstance.h, строка 24 · prototype

```
rl4::AnimatedMapsOutputInstance::~AnimatedMapsOutputInstance()
```

[Разбор связанной реализации](symbols-0090.md#sym-89768)

<a id="sym-89770"></a>

## rl4::AnimatedMapsOutputInstance::getOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsOutputInstance.h, строка 25 · prototype

```
ArrayView<float> rl4::AnimatedMapsOutputInstance::getOutputBuffer()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89771"></a>

## rl4::AnimatedMapsOutputInstance::resetOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/animatedmaps/AnimatedMapsOutputInstance.h, строка 26 · prototype

```
void rl4::AnimatedMapsOutputInstance::resetOutputBuffer()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89772"></a>

## rl4::BlendShapes::~BlendShapes

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapes.cpp, строка 7 · prototype

```
rl4::BlendShapes::~BlendShapes()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-89773"></a>

## rl4::BlendShapes::~BlendShapes

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapes.h, строка 19 · prototype

```
rl4::BlendShapes::~BlendShapes()
```

[Разбор связанной реализации](symbols-0090.md#sym-89772)

<a id="sym-89774"></a>

## rl4::BlendShapes::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapes.h, строка 22 · prototype

```
BlendShapesOutputInstance::Pointer rl4::BlendShapes::createInstance(MemoryResource * instanceMemRes) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89775"></a>

## rl4::BlendShapes::getBlendShapeChannelIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapes.h, строка 23 · prototype

```
ConstArrayView<std::uint16_t> rl4::BlendShapes::getBlendShapeChannelIndicesForLOD(std::uint16_t lod) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89776"></a>

## rl4::BlendShapes::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapes.h, строка 24 · prototype

```
void rl4::BlendShapes::calculate(const ControlsInputInstance * inputs,BlendShapesOutputInstance * outputs,std::uint16_t lod) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89777"></a>

## rl4::BlendShapes::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapes.h, строка 25 · prototype

```
void rl4::BlendShapes::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89778"></a>

## rl4::BlendShapes::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapes.h, строка 26 · prototype

```
void rl4::BlendShapes::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89779"></a>

## rl4::createBlendShapesOutputInstanceFactory

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesFactory.cpp, строка 27 · function

```
BlendShapesOutputInstance::Factory rl4::createBlendShapesOutputInstanceFactory(const Configuration &,std::uint16_t blendShapeCount)
```

AST · строки 27–33

```
29 Возвращает [=](MemoryResource* memRes) { return UniqueInstance<BlendShapesImplOutputInstance, BlendShapesOutputInstance>::with(memRes).create(blendShapeCount, memRes); }
```

<a id="sym-89780"></a>

## rl4::createBlendShapesOutputInstanceFactory::__anon2a2fbf4d0102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesFactory.cpp, строка 29 · function

```
rl4::createBlendShapesOutputInstanceFactory::__anon2a2fbf4d0102(MemoryResource* memRes)
```

Лямбда AST · строки 29–32

```
29 Захват лямбды — [=]
30 Возвращает UniqueInstance<BlendShapesImplOutputInstance, BlendShapesOutputInstance>::with(memRes).create(blendShapeCount, memRes)
```

<a id="sym-89781"></a>

## rl4::BlendShapesFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesFactory.cpp, строка 35 · function

```
BlendShapes::Pointer rl4::BlendShapesFactory::create(const Configuration & config,RigMetadata * meta,MemoryResource * memRes)
```

AST · строки 35–50

```
36 Объявляет — const EvaluatorType type = meta->popFrontEvaluator();
38 Если (type == EvaluatorType::Null)
39   Вызывает meta->pushBackEvaluator(EvaluatorType::Null)
40   Возвращает UniqueInstance<BlendShapesNull, BlendShapes>::with(memRes).create()
43 Вызывает meta->pushBackEvaluator(EvaluatorType::Concrete)
44 Объявляет — auto instanceFactory = createBlendShapesOutputInstanceFactory(config, meta->blendShapeCount);
45 Объявляет — auto moduleFactory = UniqueInstance<BlendShapesImpl, BlendShapes>::with(memRes);
46 Возвращает moduleFactory.create(Vector<std::uint16_t>{memRes}, Vector<std::uint16_t>{memRes}, Vector<std::uint16_t>{memRes}, instanceFactory)
```

<a id="sym-89782"></a>

## rl4::BlendShapesFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesFactory.cpp, строка 52 · function

```
BlendShapes::Pointer rl4::BlendShapesFactory::create(const Configuration & config,RigMetadata * meta,const dna::Reader * reader,Controls * controls,MemoryResource * memRes)
```

AST · строки 52–79

```
57 Если (!config.loadBlendShapes || (reader->getLODCount() == 0u) || (reader->getBlendShapeChannelLODs().size() == 0u))
58   Вызывает meta->pushBackEvaluator(EvaluatorType::Null)
59   Возвращает UniqueInstance<BlendShapesNull, BlendShapes>::with(memRes).create()
62 Вызывает meta->pushBackEvaluator(EvaluatorType::Concrete)
63 Объявляет — Vector<std::uint16_t> lods{memRes};
64 Объявляет — Vector<std::uint16_t> inputIndices{memRes};
65 Объявляет — Vector<std::uint16_t> outputIndices{memRes};
67 Вызывает extd::copy(reader->getBlendShapeChannelLODs(), lods)
68 Вызывает extd::copy(reader->getBlendShapeChannelInputIndices(), inputIndices)
69 Вызывает extd::copy(reader->getBlendShapeChannelOutputIndices(), outputIndices)
71 Цикл — for (std::uint16_t lod = {}; lod < static_cast<std::uint16_t>(lods.size()); ++lod)
72   Объявляет — ConstArrayView<std::uint16_t> inputIndicesForLOD(inputIndices.data(), lods[lod]);
73   Вызывает controls->registerControls(lod, inputIndicesForLOD)
76 Объявляет — auto instanceFactory = createBlendShapesOutputInstanceFactory(config, reader->getBlendShapeChannelCount());
77 Объявляет — auto moduleFactory = UniqueInstance<BlendShapesImpl, BlendShapes>::with(memRes);
78 Возвращает moduleFactory.create(std::move(lods), std::move(inputIndices), std::move(outputIndices), instanceFactory)
```

<a id="sym-89783"></a>

## rl4::BlendShapesFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesFactory.h, строка 16 · prototype

```
BlendShapes::Pointer rl4::BlendShapesFactory::create(const Configuration & config,RigMetadata * meta,const dna::Reader * reader,Controls * controls,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0090.md#sym-89782)

<a id="sym-89784"></a>

## rl4::BlendShapesFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesFactory.h, строка 17 · prototype

```
BlendShapes::Pointer rl4::BlendShapesFactory::create(const Configuration & config,RigMetadata * meta,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0090.md#sym-89781)

<a id="sym-89785"></a>

## rl4::BlendShapesImpl::BlendShapesImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesImpl.cpp, строка 14 · function

```
rl4::BlendShapesImpl::BlendShapesImpl(Vector<std::uint16_t> && lods_,Vector<std::uint16_t> && inputIndices_,Vector<std::uint16_t> && outputIndices_,BlendShapesOutputInstance::Factory instanceFactory_)
```

AST · строки 14–22

```
17 Инициализирует — : lods{std::move(lods_)}, inputIndices{std::move(inputIndices_)}, outputIndices{std::move(outputIndices_)}, instanceFactory{instanceFactory_}
21 Пустое тело функции.
```

<a id="sym-89786"></a>

## rl4::BlendShapesImpl::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesImpl.cpp, строка 24 · function

```
BlendShapesOutputInstance::Pointer rl4::BlendShapesImpl::createInstance(MemoryResource * instanceMemRes) const
```

Возвращает результат instanceFactory с аргументами instanceMemRes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–26

```
25 Возвращает instanceFactory(instanceMemRes)
```

<a id="sym-89787"></a>

## rl4::BlendShapesImpl::getBlendShapeChannelIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesImpl.cpp, строка 28 · function

```
ConstArrayView<std::uint16_t> rl4::BlendShapesImpl::getBlendShapeChannelIndicesForLOD(std::uint16_t lod) const
```

AST · строки 28–31

```
29 Вызывает assert(lod < lods.size())
30 Возвращает {outputIndices.data(), lods[lod]}
```

<a id="sym-89788"></a>

## rl4::BlendShapesImpl::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesImpl.cpp, строка 33 · function

```
void rl4::BlendShapesImpl::calculate(const ControlsInputInstance * inputs,BlendShapesOutputInstance * outputs,std::uint16_t lod) const
```

AST · строки 33–43

```
36 Вызывает assert(lod < lods.size())
37 Объявляет — const auto inputBuffer = inputs->getInputBuffer();
38 Объявляет — auto outputBuffer = outputs->getOutputBuffer();
39 Вызывает std::fill(outputBuffer.begin(), outputBuffer.end(), 0.0f)
40 Цикл — for (std::uint16_t i = 0u; i < lods[lod]; ++i)
41   Записывает в outputBuffer[outputIndices[i]] значение inputBuffer[inputIndices[i]]
```

<a id="sym-89789"></a>

## rl4::BlendShapesImpl::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesImpl.cpp, строка 45 · function

```
void rl4::BlendShapesImpl::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

Передаёт управление archive с аргументами lods, inputIndices, outputIndices. Сам вызов записан как отдельная инструкция.

AST · строки 45–47

```
46 Вызывает archive(lods, inputIndices, outputIndices)
```

<a id="sym-89790"></a>

## rl4::BlendShapesImpl::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesImpl.cpp, строка 49 · function

```
void rl4::BlendShapesImpl::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

Передаёт управление archive с аргументами lods, inputIndices, outputIndices. Сам вызов записан как отдельная инструкция.

AST · строки 49–51

```
50 Вызывает archive(lods, inputIndices, outputIndices)
```

<a id="sym-89791"></a>

## rl4::BlendShapesImpl::BlendShapesImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesImpl.h, строка 17 · prototype

```
rl4::BlendShapesImpl::BlendShapesImpl(Vector<std::uint16_t> && lods_,Vector<std::uint16_t> && inputIndices_,Vector<std::uint16_t> && outputIndices_,BlendShapesOutputInstance::Factory instanceFactory_)
```

[Разбор связанной реализации](symbols-0090.md#sym-89785)

<a id="sym-89792"></a>

## rl4::BlendShapesImpl::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesImpl.h, строка 21 · prototype

```
BlendShapesOutputInstance::Pointer rl4::BlendShapesImpl::createInstance(MemoryResource * instanceMemRes) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89786)

<a id="sym-89793"></a>

## rl4::BlendShapesImpl::getBlendShapeChannelIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesImpl.h, строка 22 · prototype

```
ConstArrayView<std::uint16_t> rl4::BlendShapesImpl::getBlendShapeChannelIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89787)

<a id="sym-89794"></a>

## rl4::BlendShapesImpl::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesImpl.h, строка 23 · prototype

```
void rl4::BlendShapesImpl::calculate(const ControlsInputInstance * inputs,BlendShapesOutputInstance * outputs,std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89788)

<a id="sym-89795"></a>

## rl4::BlendShapesImpl::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesImpl.h, строка 24 · prototype

```
void rl4::BlendShapesImpl::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

[Разбор связанной реализации](symbols-0090.md#sym-89789)

<a id="sym-89796"></a>

## rl4::BlendShapesImpl::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesImpl.h, строка 25 · prototype

```
void rl4::BlendShapesImpl::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

[Разбор связанной реализации](symbols-0090.md#sym-89790)

<a id="sym-89797"></a>

## rl4::BlendShapesImplOutputInstance::BlendShapesImplOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesImplOutputInstance.cpp, строка 17 · function

```
rl4::BlendShapesImplOutputInstance::BlendShapesImplOutputInstance(std::uint16_t blendShapeCount,MemoryResource * memRes)
```

AST · строки 17–19

```
17 Инициализирует — : outputBuffer{blendShapeCount, {}, memRes}
18 Пустое тело функции.
```

<a id="sym-89798"></a>

## rl4::BlendShapesImplOutputInstance::getOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesImplOutputInstance.cpp, строка 21 · function

```
ArrayView<float> rl4::BlendShapesImplOutputInstance::getOutputBuffer()
```

AST · строки 21–23

```
22 Возвращает ArrayView<float>{outputBuffer}
```

<a id="sym-89799"></a>

## rl4::BlendShapesImplOutputInstance::resetOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesImplOutputInstance.cpp, строка 25 · function

```
void rl4::BlendShapesImplOutputInstance::resetOutputBuffer()
```

AST · строки 25–27

```
26 Вызывает std::fill(outputBuffer.begin(), outputBuffer.end(), 0.0f)
```

<a id="sym-89800"></a>

## rl4::BlendShapesImplOutputInstance::BlendShapesImplOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesImplOutputInstance.h, строка 14 · prototype

```
rl4::BlendShapesImplOutputInstance::BlendShapesImplOutputInstance(std::uint16_t blendShapeCount,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0090.md#sym-89797)

<a id="sym-89801"></a>

## rl4::BlendShapesImplOutputInstance::getOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesImplOutputInstance.h, строка 15 · prototype

```
ArrayView<float> rl4::BlendShapesImplOutputInstance::getOutputBuffer()
```

[Разбор связанной реализации](symbols-0090.md#sym-89798)

<a id="sym-89802"></a>

## rl4::BlendShapesImplOutputInstance::resetOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesImplOutputInstance.h, строка 16 · prototype

```
void rl4::BlendShapesImplOutputInstance::resetOutputBuffer()
```

[Разбор связанной реализации](symbols-0090.md#sym-89799)

<a id="sym-89803"></a>

## rl4::BlendShapesNull::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesNull.cpp, строка 9 · function

```
BlendShapesOutputInstance::Pointer rl4::BlendShapesNull::createInstance(MemoryResource * instanceMemRes) const
```

AST · строки 9–11

```
10 Возвращает UniqueInstance<BlendShapesNullOutputInstance, BlendShapesOutputInstance>::with(instanceMemRes).create()
```

<a id="sym-89804"></a>

## rl4::BlendShapesNull::getBlendShapeChannelIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesNull.cpp, строка 13 · function

```
ConstArrayView<std::uint16_t> rl4::BlendShapesNull::getBlendShapeChannelIndicesForLOD(std::uint16_t) const
```

AST · строки 13–15

```
14 Возвращает {}
```

<a id="sym-89805"></a>

## rl4::BlendShapesNull::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesNull.cpp, строка 17 · function

```
void rl4::BlendShapesNull::calculate(const ControlsInputInstance *,BlendShapesOutputInstance *,std::uint16_t) const
```

AST · строки 17–20

```
19 Пустое тело функции.
```

<a id="sym-89806"></a>

## rl4::BlendShapesNull::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesNull.cpp, строка 22 · function

```
void rl4::BlendShapesNull::load(terse::BinaryInputArchive<BoundedIOStream> &)
```

AST · строки 22–23

```
22 Пустое тело функции.
```

<a id="sym-89807"></a>

## rl4::BlendShapesNull::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesNull.cpp, строка 25 · function

```
void rl4::BlendShapesNull::save(terse::BinaryOutputArchive<BoundedIOStream> &)
```

AST · строки 25–26

```
25 Пустое тело функции.
```

<a id="sym-89808"></a>

## rl4::BlendShapesNull::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesNull.h, строка 17 · prototype

```
BlendShapesOutputInstance::Pointer rl4::BlendShapesNull::createInstance(MemoryResource * instanceMemRes) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89803)

<a id="sym-89809"></a>

## rl4::BlendShapesNull::getBlendShapeChannelIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesNull.h, строка 18 · prototype

```
ConstArrayView<std::uint16_t> rl4::BlendShapesNull::getBlendShapeChannelIndicesForLOD(std::uint16_t) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89804)

<a id="sym-89810"></a>

## rl4::BlendShapesNull::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesNull.h, строка 19 · prototype

```
void rl4::BlendShapesNull::calculate(const ControlsInputInstance *,BlendShapesOutputInstance *,std::uint16_t) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89805)

<a id="sym-89811"></a>

## rl4::BlendShapesNull::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesNull.h, строка 22 · prototype

```
void rl4::BlendShapesNull::load(terse::BinaryInputArchive<BoundedIOStream> &)
```

[Разбор связанной реализации](symbols-0090.md#sym-89806)

<a id="sym-89812"></a>

## rl4::BlendShapesNull::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesNull.h, строка 23 · prototype

```
void rl4::BlendShapesNull::save(terse::BinaryOutputArchive<BoundedIOStream> &)
```

[Разбор связанной реализации](symbols-0090.md#sym-89807)

<a id="sym-89813"></a>

## rl4::BlendShapesNullOutputInstance::getOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesNullOutputInstance.cpp, строка 9 · function

```
ArrayView<float> rl4::BlendShapesNullOutputInstance::getOutputBuffer()
```

AST · строки 9–11

```
10 Возвращает {}
```

<a id="sym-89814"></a>

## rl4::BlendShapesNullOutputInstance::resetOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesNullOutputInstance.cpp, строка 13 · function

```
void rl4::BlendShapesNullOutputInstance::resetOutputBuffer()
```

AST · строки 13–14

```
13 Пустое тело функции.
```

<a id="sym-89815"></a>

## rl4::BlendShapesNullOutputInstance::getOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesNullOutputInstance.h, строка 12 · prototype

```
ArrayView<float> rl4::BlendShapesNullOutputInstance::getOutputBuffer()
```

[Разбор связанной реализации](symbols-0090.md#sym-89813)

<a id="sym-89816"></a>

## rl4::BlendShapesNullOutputInstance::resetOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesNullOutputInstance.h, строка 13 · prototype

```
void rl4::BlendShapesNullOutputInstance::resetOutputBuffer()
```

[Разбор связанной реализации](symbols-0090.md#sym-89814)

<a id="sym-89817"></a>

## rl4::BlendShapesOutputInstance::~BlendShapesOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesOutputInstance.cpp, строка 7 · prototype

```
rl4::BlendShapesOutputInstance::~BlendShapesOutputInstance()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-89818"></a>

## rl4::BlendShapesOutputInstance::~BlendShapesOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesOutputInstance.h, строка 25 · prototype

```
rl4::BlendShapesOutputInstance::~BlendShapesOutputInstance()
```

[Разбор связанной реализации](symbols-0090.md#sym-89817)

<a id="sym-89819"></a>

## rl4::BlendShapesOutputInstance::getOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesOutputInstance.h, строка 26 · prototype

```
ArrayView<float> rl4::BlendShapesOutputInstance::getOutputBuffer()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89820"></a>

## rl4::BlendShapesOutputInstance::resetOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/blendshapes/BlendShapesOutputInstance.h, строка 27 · prototype

```
void rl4::BlendShapesOutputInstance::resetOutputBuffer()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89821"></a>

## rl4::__anon460120db0111::buildIntervalSkipMap

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.cpp, строка 27 · function

```
Vector<std::uint16_t> rl4::__anon460120db0111::buildIntervalSkipMap(ConstArrayView<std::uint16_t> inputIndices,ConstArrayView<std::uint16_t> outputIndices,MemoryResource * memRes)
```

AST · строки 27–46

```
30 Вызывает assert(inputIndices.size() == outputIndices.size())
31 Объявляет — Vector<std::uint16_t> intervalsRemaining{inputIndices.size(), {}, memRes};
32 Цикл — for (std::size_t i = {}; i < inputIndices.size();)
33   Объявляет — std::uint16_t intervalCount = 1u;
34   Объявляет — const std::uint16_t currentInputIndex = inputIndices[i];
35   Объявляет — const std::uint16_t currentOutputIndex = outputIndices[i];
36   Цикл — for (std::size_t j = i + 1ul; (j < inputIndices.size()) && (currentInputIndex == inputIndices[j]) && (currentOutputIndex == outputIndices[j]); ++j)
39     Записывает в intervalsRemaining[j] значение intervalCount++
41   Объявляет — auto start = intervalsRemaining.data() + i;
42   Вызывает std::reverse(start, start + intervalCount)
43   Обновляет i операцией += с intervalCount
45 Возвращает intervalsRemaining
```

<a id="sym-89822"></a>

## rl4::__anon460120db0111::buildRangeMap

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.cpp, строка 48 · function

```
Vector<RangeMap> rl4::__anon460120db0111::buildRangeMap(ConstArrayView<std::uint16_t> inputIndices,ConstArrayView<float> fromValues,ConstArrayView<float> toValues,MemoryResource * memRes)
```

AST · строки 48–64

```
52 Объявляет — const std::size_t maxIndex = extd::maxOf(inputIndices);
53 Объявляет — const std::size_t rangeMapCount = (maxIndex + 1ul);
54 Объявляет — Vector<RangeMap> rangeMaps{rangeMapCount, RangeMap{memRes}, memRes};
56 Цикл — for (std::size_t i = {}; i < inputIndices.size(); ++i)
57   Объявляет — const std::size_t ri = inputIndices[i];
58   Объявляет — auto& map = rangeMaps[ri];
59   Объявляет — auto range = map.addRange(fromValues[i], toValues[i]);
60   Вызывает range->rows.push_back(static_cast<std::uint16_t>(i))
63 Возвращает rangeMaps
```

<a id="sym-89823"></a>

## rl4::ConditionalTable::ConditionalTable

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.cpp, строка 68 · function

```
rl4::ConditionalTable::ConditionalTable(MemoryResource * memRes)
```

AST · строки 68–79

```
68 Инициализирует — : rangeMaps{memRes}, intervalsRemaining{memRes}, inputIndices{memRes}, outputIndices{memRes}, fromValues{memRes}, toValues{memRes}, slopeValues{memRes}, cutValues{memRes}, inputCount{}, outputCount{}
78 Пустое тело функции.
```

<a id="sym-89824"></a>

## rl4::ConditionalTable::ConditionalTable

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.cpp, строка 81 · function

```
rl4::ConditionalTable::ConditionalTable(Vector<std::uint16_t> && inputIndices_,Vector<std::uint16_t> && outputIndices_,Vector<float> && fromValues_,Vector<float> && toValues_,Vector<float> && slopeValues_,Vector<float> && cutValues_,std::uint16_t inputCount_,std::uint16_t outputCount_,MemoryResource * memRes)
```

AST · строки 81–105

```
89 Инициализирует — : rangeMaps{buildRangeMap(ConstArrayView<std::uint16_t>{inputIndices_}, ConstArrayView<float>{fromValues_}, ConstArrayView<float>{toValues_}, memRes)}, intervalsRemaining{buildIntervalSkipMap(ConstArrayView<std::uint16_t>{inputIndices_}, ConstArrayView<std::uint16_t>{outputIndices_}, memRes)}, inputIndices{std::move(inputIndices_)}, outputIndices{std::move(outputIndices_)}, fromValues{std::move(fromValues_)}, toValues{std::move(toValues_)}, slopeValues{std::move(slopeValues_)}, cutValues{std::move(cutValues_)}, inputCount{inputCount_}, outputCount{outputCount_}
104 Пустое тело функции.
```

<a id="sym-89825"></a>

## rl4::ConditionalTable::getRowCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.cpp, строка 107 · function

```
std::uint16_t rl4::ConditionalTable::getRowCount() const
```

AST · строки 107–109

```
108 Возвращает static_cast<std::uint16_t>(inputIndices.size())
```

<a id="sym-89826"></a>

## rl4::ConditionalTable::getInputCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.cpp, строка 111 · function

```
std::uint16_t rl4::ConditionalTable::getInputCount() const
```

AST · строки 111–113

```
112 Возвращает inputCount
```

<a id="sym-89827"></a>

## rl4::ConditionalTable::getOutputCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.cpp, строка 115 · function

```
std::uint16_t rl4::ConditionalTable::getOutputCount() const
```

AST · строки 115–117

```
116 Возвращает outputCount
```

<a id="sym-89828"></a>

## rl4::ConditionalTable::getInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.cpp, строка 119 · function

```
ConstArrayView<std::uint16_t> rl4::ConditionalTable::getInputIndices() const
```

AST · строки 119–121

```
120 Возвращает inputIndices
```

<a id="sym-89829"></a>

## rl4::ConditionalTable::getOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.cpp, строка 123 · function

```
ConstArrayView<std::uint16_t> rl4::ConditionalTable::getOutputIndices() const
```

AST · строки 123–125

```
124 Возвращает outputIndices
```

<a id="sym-89830"></a>

## rl4::ConditionalTable::calculateForward

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.cpp, строка 127 · function

```
void rl4::ConditionalTable::calculateForward(const float * inputs,float * outputs,std::uint16_t rowCount) const
```

AST · строки 127–146

```
128 Вызывает std::fill_n(outputs, outputCount, 0.0f)
130 Цикл — for (std::uint16_t row = {}; row < rowCount; ++row)
131   Объявляет — const float inValue = inputs[inputIndices[row]];
132   Объявляет — const float from = fromValues[row];
133   Объявляет — const float to = toValues[row];
134   Если ((from <= inValue) && (inValue <= to))
135     Объявляет — const std::uint16_t outIndex = outputIndices[row];
136     Объявляет — const float slope = slopeValues[row];
137     Объявляет — const float cut = cutValues[row];
138     Обновляет outputs[outIndex] операцией += с (slope * inValue + cut)
139     Записывает в row значение static_cast<std::uint16_t>(row + intervalsRemaining[row])
143 Цикл — for (std::size_t i = 0ul; i < outputCount; ++i)
144   Записывает в outputs[i] значение extd::clamp(outputs[i], clampMin, clampMax)
```

<a id="sym-89831"></a>

## rl4::ConditionalTable::calculateForward

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.cpp, строка 148 · function

```
void rl4::ConditionalTable::calculateForward(const float * inputs,float * outputs) const
```

AST · строки 148–150

```
149 Вызывает calculateForward(inputs, outputs, static_cast<std::uint16_t>(outputIndices.size()))
```

<a id="sym-89832"></a>

## rl4::ConditionalTable::calculateReverse

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.cpp, строка 152 · function

```
void rl4::ConditionalTable::calculateReverse(float * inputs,const float * outputs,std::uint16_t rowCount) const
```

AST · строки 152–221

```
153 Вызывает std::fill_n(inputs, inputCount, 0.0f)
155 Объявляет — auto isValidOutput = [this, outputs, rowCount](std::uint16_t row) { if (row >= rowCount) { return false; } const std::uint16_t outIndex = outputIndices[row]; const float from = fromValues[row]; const float to = toValues[row]; const float slope = slopeValues[row]; const float cut = cutValues[row]; const float outValue = outputs[outIndex]; const float inValue = (outValue - cut) / slope; return (outValue != 0.0f) && ((from <= inValue) && (inValue <= to)); };
169 Объявляет — auto findRangeWithMostSolutions = [isValidOutput](ConstArrayView<Range> ranges) { // In reverse mapping, there is some ambiguity about finding out which row was utilized to calculate an output, // as by looking purely at the values, the same output value can be mapped back to different input values through // multiple rows in some cases. // To resolve this ambiguity and get the original input values back, the whole table is partitioned into groups, // where a group is made up of all the rows that rely on the same input index. // Within a single group, rows are further partitioned into even smaller groups based on the range (from, to) of // input values that they accept. // When a single group (containing all rows that map back to the same input index) is being reverse mapped, each // from-to range, within the group is checked for how many valid solutions they generate by the rows they contain. // The from-to range with the largest number of valid solutions is chosen as the most likely candidate that was // used in the original forward mapping, and so the reverse calculation is performed on the first row that gives // a valid input value back within this winning range (rows retain their relative order within these groups, so // because the first matching row is picked as the winner in forward calculations, the same is done in reverse). std::size_t maxSolutionIndex = {}; std::size_t maxSolutionCount = {}; for (std::size_t i = {}; i < ranges.size(); ++i) { const auto& range = ranges[i]; const auto solutionCount = static_cast<std::size_t>(std::count_if(range.rows.begin(), range.rows.end(), isValidOutput)); if (solutionCount > maxSolutionCount) { maxSolutionCount = solutionCount; maxSolutionIndex = i; } } return maxSolutionIndex; };
197 Объявляет — auto solveInput = [this, inputs, outputs, rowCount](ConstArrayView<std::uint16_t> rows) { for (auto row : rows) { if (row < rowCount) { const std::uint16_t inIndex = inputIndices[row]; const std::uint16_t outIndex = outputIndices[row]; const float from = fromValues[row]; const float to = toValues[row]; const float slope = slopeValues[row]; const float cut = cutValues[row]; const float outValue = outputs[outIndex]; const float inValue = (outValue - cut) / slope; if ((from <= inValue) && (inValue <= to)) { inputs[inIndex] = inValue; return true; } } } return false; };
217 Перебор — for (const auto& map : rangeMaps)
218   Объявляет — const auto rangeIndex = findRangeWithMostSolutions(ConstArrayView<Range>{map.ranges});
219   Вызывает solveInput(ConstArrayView<std::uint16_t>{map.ranges[rangeIndex].rows})
```

<a id="sym-89833"></a>

## rl4::ConditionalTable::calculateReverse::__anon460120db0202

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.cpp, строка 155 · function

```
rl4::ConditionalTable::calculateReverse::__anon460120db0202(std::uint16_t row)
```

Лямбда AST · строки 155–167

```
155 Захват лямбды — [this, outputs, rowCount]
156 Если (row >= rowCount)
157   Возвращает false
159 Объявляет — const std::uint16_t outIndex = outputIndices[row];
160 Объявляет — const float from = fromValues[row];
161 Объявляет — const float to = toValues[row];
162 Объявляет — const float slope = slopeValues[row];
163 Объявляет — const float cut = cutValues[row];
164 Объявляет — const float outValue = outputs[outIndex];
165 Объявляет — const float inValue = (outValue - cut) / slope;
166 Возвращает (outValue != 0.0f) && ((from <= inValue) && (inValue <= to))
```

<a id="sym-89834"></a>

## rl4::ConditionalTable::calculateReverse::__anon460120db0302

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.cpp, строка 169 · function

```
rl4::ConditionalTable::calculateReverse::__anon460120db0302(ConstArrayView<Range> ranges)
```

Лямбда AST · строки 169–195

```
169 Захват лямбды — [isValidOutput]
183 Объявляет — std::size_t maxSolutionIndex = {};
184 Объявляет — std::size_t maxSolutionCount = {};
185 Цикл — for (std::size_t i = {}; i < ranges.size(); ++i)
186   Объявляет — const auto& range = ranges[i];
187   Объявляет — const auto solutionCount = static_cast<std::size_t>(std::count_if(range.rows.begin(), range.rows.end(), isValidOutput));
189   Если (solutionCount > maxSolutionCount)
190     Записывает в maxSolutionCount значение solutionCount
191     Записывает в maxSolutionIndex значение i
194 Возвращает maxSolutionIndex
```

<a id="sym-89835"></a>

## rl4::ConditionalTable::calculateReverse::__anon460120db0402

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.cpp, строка 197 · function

```
rl4::ConditionalTable::calculateReverse::__anon460120db0402(ConstArrayView<std::uint16_t> rows)
```

Лямбда AST · строки 197–215

```
197 Захват лямбды — [this, inputs, outputs, rowCount]
198 Перебор — for (auto row : rows)
199   Если (row < rowCount)
200     Объявляет — const std::uint16_t inIndex = inputIndices[row];
201     Объявляет — const std::uint16_t outIndex = outputIndices[row];
202     Объявляет — const float from = fromValues[row];
203     Объявляет — const float to = toValues[row];
204     Объявляет — const float slope = slopeValues[row];
205     Объявляет — const float cut = cutValues[row];
206     Объявляет — const float outValue = outputs[outIndex];
207     Объявляет — const float inValue = (outValue - cut) / slope;
208     Если ((from <= inValue) && (inValue <= to))
209       Записывает в inputs[inIndex] значение inValue
210       Возвращает true
214 Возвращает false
```

<a id="sym-89836"></a>

## rl4::ConditionalTable::calculateReverse

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.cpp, строка 223 · function

```
void rl4::ConditionalTable::calculateReverse(float * inputs,const float * outputs) const
```

AST · строки 223–225

```
224 Вызывает calculateReverse(inputs, outputs, static_cast<std::uint16_t>(outputIndices.size()))
```

<a id="sym-89837"></a>

## rl4::Range::Range

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.h, строка 16 · function

```
rl4::Range::Range(MemoryResource * memRes)
```

AST · строки 16–20

```
16 Инициализирует — : from{}, to{}, rows{memRes}
19 Пустое тело функции.
```

<a id="sym-89838"></a>

## rl4::Range::Range

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.h, строка 22 · function

```
rl4::Range::Range(float from_,float to_,MemoryResource * memRes)
```

AST · строки 22–26

```
22 Инициализирует — : from{from_}, to{to_}, rows{memRes}
25 Пустое тело функции.
```

<a id="sym-89839"></a>

## rl4::Range::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.h, строка 28 · function

```
std::size_t rl4::Range::size() const
```

Возвращает результат rows.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–30

```
29 Возвращает rows.size()
```

<a id="sym-89840"></a>

## rl4::Range::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.h, строка 33 · function

```
void rl4::Range::serialize(Archive & archive)
```

Передаёт управление archive с аргументами from, to, rows. Сам вызов записан как отдельная инструкция.

AST · строки 33–35

```
34 Вызывает archive(from, to, rows)
```

<a id="sym-89841"></a>

## rl4::RangeMap::RangeMap

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.h, строка 41 · function

```
rl4::RangeMap::RangeMap(MemoryResource * memRes)
```

AST · строки 41–43

```
41 Инициализирует — : ranges{memRes}
42 Пустое тело функции.
```

<a id="sym-89842"></a>

## rl4::RangeMap::findRange

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.h, строка 45 · function

```
Range * rl4::RangeMap::findRange(float from,float to)
```

AST · строки 45–50

```
46 Объявляет — auto it = std::find_if(ranges.begin(), ranges.end(), [from, to](const Range& range) { return ((range.from == from) && (range.to == to)); });
49 Возвращает (it == ranges.end() ? nullptr : &(*it))
```

<a id="sym-89843"></a>

## rl4::RangeMap::findRange::__anonc90e57400102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.h, строка 46 · function

```
rl4::RangeMap::findRange::__anonc90e57400102(const Range& range)
```

Лямбда AST · строки 46–48

```
46 Захват лямбды — [from, to]
47 Возвращает ((range.from == from) && (range.to == to))
```

<a id="sym-89844"></a>

## rl4::RangeMap::addRange

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.h, строка 52 · function

```
Range * rl4::RangeMap::addRange(float from,float to)
```

AST · строки 52–59

```
53 Объявляет — Range* range = findRange(from, to);
54 Если (range != nullptr)
55   Возвращает range
57 Вызывает ranges.emplace_back(from, to, ranges.get_allocator().getMemoryResource())
58 Возвращает &ranges.back()
```

<a id="sym-89845"></a>

## rl4::RangeMap::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.h, строка 62 · function

```
void rl4::RangeMap::serialize(Archive & archive)
```

Передаёт управление archive с аргументами ranges. Сам вызов записан как отдельная инструкция.

AST · строки 62–64

```
63 Вызывает archive(ranges)
```

<a id="sym-89846"></a>

## rl4::ConditionalTable::ConditionalTable

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.h, строка 69 · prototype

```
rl4::ConditionalTable::ConditionalTable(MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0090.md#sym-89823)

<a id="sym-89847"></a>

## rl4::ConditionalTable::ConditionalTable

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.h, строка 70 · prototype

```
rl4::ConditionalTable::ConditionalTable(Vector<std::uint16_t> && inputIndices_,Vector<std::uint16_t> && outputIndices_,Vector<float> && fromValues_,Vector<float> && toValues_,Vector<float> && slopeValues_,Vector<float> && cutValues_,std::uint16_t inputCount_,std::uint16_t outputCount_,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0090.md#sym-89824)

<a id="sym-89848"></a>

## rl4::ConditionalTable::getRowCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.h, строка 80 · prototype

```
std::uint16_t rl4::ConditionalTable::getRowCount() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89825)

<a id="sym-89849"></a>

## rl4::ConditionalTable::getInputCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.h, строка 81 · prototype

```
std::uint16_t rl4::ConditionalTable::getInputCount() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89826)

<a id="sym-89850"></a>

## rl4::ConditionalTable::getOutputCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.h, строка 82 · prototype

```
std::uint16_t rl4::ConditionalTable::getOutputCount() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89827)

<a id="sym-89851"></a>

## rl4::ConditionalTable::getInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.h, строка 83 · prototype

```
ConstArrayView<std::uint16_t> rl4::ConditionalTable::getInputIndices() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89828)

<a id="sym-89852"></a>

## rl4::ConditionalTable::getOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.h, строка 84 · prototype

```
ConstArrayView<std::uint16_t> rl4::ConditionalTable::getOutputIndices() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89829)

<a id="sym-89853"></a>

## rl4::ConditionalTable::calculateForward

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.h, строка 85 · prototype

```
void rl4::ConditionalTable::calculateForward(const float * inputs,float * outputs) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89831)

<a id="sym-89854"></a>

## rl4::ConditionalTable::calculateForward

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.h, строка 86 · prototype

```
void rl4::ConditionalTable::calculateForward(const float * inputs,float * outputs,std::uint16_t rowCount) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89830)

<a id="sym-89855"></a>

## rl4::ConditionalTable::calculateReverse

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.h, строка 87 · prototype

```
void rl4::ConditionalTable::calculateReverse(float * inputs,const float * outputs) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89836)

<a id="sym-89856"></a>

## rl4::ConditionalTable::calculateReverse

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.h, строка 88 · prototype

```
void rl4::ConditionalTable::calculateReverse(float * inputs,const float * outputs,std::uint16_t rowCount) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89832)

<a id="sym-89857"></a>

## rl4::ConditionalTable::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/conditionaltable/ConditionalTable.h, строка 91 · function

```
void rl4::ConditionalTable::serialize(Archive & archive)
```

Передаёт управление archive с аргументами rangeMaps, intervalsRemaining, inputIndices, outputIndices, fromValues, toValues, slopeValues, cutValues, inputCount, outputCount. Сам вызов записан как отдельная инструкция.

AST · строки 91–102

```
92 Вызывает archive(rangeMaps, intervalsRemaining, inputIndices, outputIndices, fromValues, toValues, slopeValues, cutValues, inputCount, outputCount)
```

<a id="sym-89858"></a>

## rl4::Controls::Controls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/Controls.cpp, строка 13 · function

```
rl4::Controls::Controls(ConditionalTable && guiToRawMapping_,Vector<ControlInitializer> && initialValues_,ControlsInputInstance::Factory instanceFactory_,std::uint16_t lodCount,MemoryResource * memRes)
```

AST · строки 13–22

```
17 Инициализирует — : registeredControls{lodCount, Vector<std::uint16_t>{memRes}, memRes}, guiToRawMapping{std::move(guiToRawMapping_)}, initialValues{std::move(initialValues_)}, instanceFactory{instanceFactory_}
21 Пустое тело функции.
```

<a id="sym-89859"></a>

## rl4::Controls::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/Controls.cpp, строка 24 · function

```
ControlsInputInstance::Pointer rl4::Controls::createInstance(MemoryResource * instanceMemRes) const
```

Возвращает результат instanceFactory с аргументами initialValues, instanceMemRes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–26

```
25 Возвращает instanceFactory(initialValues, instanceMemRes)
```

<a id="sym-89860"></a>

## rl4::Controls::registerControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/Controls.cpp, строка 28 · function

```
void rl4::Controls::registerControls(std::uint16_t lod,ConstArrayView<std::uint16_t> controlIndices)
```

AST · строки 28–34

```
29 Вызывает assert(lod < registeredControls.size())
30 Объявляет — auto& controlsForLOD = registeredControls[lod];
31 Вызывает controlsForLOD.insert(controlsForLOD.end(), controlIndices.begin(), controlIndices.end())
32 Вызывает std::sort(controlsForLOD.begin(), controlsForLOD.end())
33 Вызывает controlsForLOD.erase(std::unique(controlsForLOD.begin(), controlsForLOD.end()), controlsForLOD.end())
```

<a id="sym-89861"></a>

## rl4::Controls::getRegisteredControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/Controls.cpp, строка 36 · function

```
ConstArrayView<std::uint16_t> rl4::Controls::getRegisteredControls(std::uint16_t lod) const
```

AST · строки 36–39

```
37 Вызывает assert(lod < registeredControls.size())
38 Возвращает registeredControls[lod]
```

<a id="sym-89862"></a>

## rl4::Controls::mapGUIToRaw

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/Controls.cpp, строка 41 · function

```
void rl4::Controls::mapGUIToRaw(ControlsInputInstance * instance) const
```

AST · строки 41–46

```
42 Объявляет — auto guiControlBuffer = instance->getGUIControlBuffer();
43 Вызывает assert(guiControlBuffer.size() == guiToRawMapping.getInputCount())
44 Объявляет — auto inputBuffer = instance->getInputBuffer();
45 Вызывает guiToRawMapping.calculateForward(guiControlBuffer.data(), inputBuffer.data())
```

<a id="sym-89863"></a>

## rl4::Controls::mapRawToGUI

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/Controls.cpp, строка 48 · function

```
void rl4::Controls::mapRawToGUI(ControlsInputInstance * instance) const
```

AST · строки 48–53

```
49 Объявляет — auto guiControlBuffer = instance->getGUIControlBuffer();
50 Вызывает assert(guiControlBuffer.size() == guiToRawMapping.getInputCount())
51 Объявляет — auto inputBuffer = instance->getInputBuffer();
52 Вызывает guiToRawMapping.calculateReverse(guiControlBuffer.data(), inputBuffer.data())
```

<a id="sym-89864"></a>

## rl4::Controls::Controls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/Controls.h, строка 18 · prototype

```
rl4::Controls::Controls(ConditionalTable && guiToRawMapping_,Vector<ControlInitializer> && initialValues_,ControlsInputInstance::Factory instanceFactory_,std::uint16_t lodCount,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0090.md#sym-89858)

<a id="sym-89865"></a>

## rl4::Controls::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/Controls.h, строка 24 · prototype

```
ControlsInputInstance::Pointer rl4::Controls::createInstance(MemoryResource * instanceMemRes) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89859)

<a id="sym-89866"></a>

## rl4::Controls::registerControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/Controls.h, строка 25 · prototype

```
void rl4::Controls::registerControls(std::uint16_t lod,ConstArrayView<std::uint16_t> controlIndices)
```

[Разбор связанной реализации](symbols-0090.md#sym-89860)

<a id="sym-89867"></a>

## rl4::Controls::getRegisteredControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/Controls.h, строка 26 · prototype

```
ConstArrayView<std::uint16_t> rl4::Controls::getRegisteredControls(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89861)

<a id="sym-89868"></a>

## rl4::Controls::mapGUIToRaw

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/Controls.h, строка 27 · prototype

```
void rl4::Controls::mapGUIToRaw(ControlsInputInstance * instance) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89862)

<a id="sym-89869"></a>

## rl4::Controls::mapRawToGUI

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/Controls.h, строка 28 · prototype

```
void rl4::Controls::mapRawToGUI(ControlsInputInstance * instance) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89863)

<a id="sym-89870"></a>

## rl4::Controls::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/Controls.h, строка 31 · function

```
void rl4::Controls::serialize(Archive & archive)
```

Передаёт управление archive с аргументами registeredControls, guiToRawMapping, initialValues. Сам вызов записан как отдельная инструкция.

AST · строки 31–33

```
32 Вызывает archive(registeredControls, guiToRawMapping, initialValues)
```

<a id="sym-89871"></a>

## rl4::createConditionalTable

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/ControlsFactory.cpp, строка 17 · function

```
ConditionalTable rl4::createConditionalTable(const dna::Reader * reader,MemoryResource * memRes)
```

AST · строки 17–51

```
18 Объявляет — Vector<std::uint16_t> inputIndices{memRes};
19 Объявляет — Vector<std::uint16_t> outputIndices{memRes};
20 Объявляет — Vector<float> fromValues{memRes};
21 Объявляет — Vector<float> toValues{memRes};
22 Объявляет — Vector<float> slopeValues{memRes};
23 Объявляет — Vector<float> cutValues{memRes};
24 Вызывает extd::copy(reader->getGUIToRawInputIndices(), inputIndices)
25 Вызывает extd::copy(reader->getGUIToRawOutputIndices(), outputIndices)
26 Вызывает extd::copy(reader->getGUIToRawFromValues(), fromValues)
27 Вызывает extd::copy(reader->getGUIToRawToValues(), toValues)
28 Вызывает extd::copy(reader->getGUIToRawSlopeValues(), slopeValues)
29 Вызывает extd::copy(reader->getGUIToRawCutValues(), cutValues)
32 Вызывает assert(fromValues.size() == toValues.size())
33 Цикл — for (std::size_t i = 0ul; i < fromValues.size(); ++i)
34   Если (fromValues[i] > toValues[i])
35     Вызывает std::swap(fromValues[i], toValues[i])
39 Объявляет — const auto guiControlCount = reader->getGUIControlCount();
40 Объявляет — const auto rawControlCount = reader->getRawControlCount();
42 Возвращает ConditionalTable{std::move(inputIndices), std::move(outputIndices), std::move(fromValues), std::move(toValues), std::move(slopeValues), std::move(cutValues), guiControlCount, rawControlCount, memRes}
```

<a id="sym-89872"></a>

## rl4::createInitialControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/ControlsFactory.cpp, строка 53 · function

```
Vector<ControlInitializer> rl4::createInitialControlValues(const dna::Reader * reader,MemoryResource * memRes)
```

AST · строки 53–107

```
54 Объявляет — auto endsWith = [](StringView str, StringView suffix) { #if __cplusplus >= 201402L || (defined(_MSC_VER) && _MSC_VER >= 1900) return (suffix.size() <= str.size()) && std::equal(extd::advanced(str.begin(), str.size() - suffix.size()), str.end(), suffix.begin(), suffix.end()); #else return (suffix.size() <= str.size()) && std::equal(extd::advanced(str.begin(), str.size() - suffix.size()), str.end(), suffix.begin()); #endif };
63 Объявляет — auto makeSuffix = [](const char* str) { return StringView{str, std::strlen(str)}; };
64 Объявляет — const auto wSuffix = makeSuffix(".w");
65 Объявляет — const auto qwSuffix = makeSuffix(".qw");
66 Объявляет — const auto rawControlCount = static_cast<std::size_t>(reader->getRawControlCount());
67 Объявляет — const auto psdControlCount = static_cast<std::size_t>(reader->getPSDCount());
68 Объявляет — const auto mlControlCount = static_cast<std::size_t>(reader->getMLControlCount());
69 Объявляет — const auto rbfControlCount = static_cast<std::size_t>(reader->getRBFPoseControlCount());
70 Объявляет — const auto controlCount = rawControlCount + psdControlCount + mlControlCount + rbfControlCount;
71 Объявляет — Vector<ControlInitializer> initialValues{memRes};
72 Вызывает initialValues.reserve(controlCount - rawControlCount)
74 Объявляет — const auto addQuaternionRawControls = [&](ConstArrayView<std::uint16_t> rawControlIndices) { for (const auto rawControlIndex : rawControlIndices) { const auto rawControlName = reader->getRawControlName(rawControlIndex); if (endsWith(rawControlName, wSuffix) || endsWith(rawControlName, qwSuffix)) { initialValues.push_back({rawControlIndex, 1.0f}); } } };
83 Цикл — for (std::uint16_t solverIndex = {}; solverIndex < reader->getRBFSolverCount(); ++solverIndex)
84   Объявляет — const auto solverRawControlIndices = reader->getRBFSolverRawControlIndices(solverIndex);
85   Вызывает addQuaternionRawControls(solverRawControlIndices)
88 Цикл — for (std::uint16_t twistIndex = {}; twistIndex < reader->getTwistCount(); ++twistIndex)
89   Объявляет — const auto twistInputIndices = reader->getTwistInputControlIndices(twistIndex);
90   Вызывает addQuaternionRawControls(twistInputIndices)
93 Цикл — for (std::uint16_t swingIndex = {}; swingIndex < reader->getSwingCount(); ++swingIndex)
94   Объявляет — const auto swingInputIndices = reader->getSwingInputControlIndices(swingIndex);
95   Вызывает addQuaternionRawControls(swingInputIndices)
98 Объявляет — const auto mlCtrlOffset = rawControlCount + psdControlCount;
99 Цикл — for (std::uint16_t mlCtrlIndex = {}; mlCtrlIndex < reader->getMLControlCount(); ++mlCtrlIndex)
100   Объявляет — const auto mlControlName = reader->getMLControlName(mlCtrlIndex);
101   Если (endsWith(mlControlName, wSuffix) || endsWith(mlControlName, qwSuffix))
102     Вызывает initialValues.push_back({static_cast<std::uint32_t>(mlCtrlOffset + mlCtrlIndex), 1.0f})
106 Возвращает initialValues
```

<a id="sym-89873"></a>

## rl4::createInitialControlValues::__anond8a927a30102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/ControlsFactory.cpp, строка 54 · function

```
rl4::createInitialControlValues::__anond8a927a30102(StringView str, StringView suffix)
```

Лямбда AST · строки 54–62

```
54 Захват лямбды — []
55 Ветка препроцессора — #if __cplusplus >= 201402L || (defined(_MSC_VER) && _MSC_VER >= 1900)
56   Возвращает (suffix.size() <= str.size()) && std::equal(extd::advanced(str.begin(), str.size() - suffix.size()), str.end(), suffix.begin(), suffix.end())
58   Ветка препроцессора — #else
59     Возвращает (suffix.size() <= str.size()) && std::equal(extd::advanced(str.begin(), str.size() - suffix.size()), str.end(), suffix.begin())
```

<a id="sym-89874"></a>

## rl4::createInitialControlValues::__anond8a927a30202

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/ControlsFactory.cpp, строка 63 · function

```
rl4::createInitialControlValues::__anond8a927a30202(const char* str)
```

Лямбда AST · строки 63–63

```
63 Захват лямбды — []
63 Возвращает StringView{str, std::strlen(str)}
```

<a id="sym-89875"></a>

## rl4::createInitialControlValues::__anond8a927a30302

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/ControlsFactory.cpp, строка 74 · function

```
rl4::createInitialControlValues::__anond8a927a30302(ConstArrayView<std::uint16_t> rawControlIndices)
```

Лямбда AST · строки 74–81

```
74 Захват лямбды — [&]
75 Перебор — for (const auto rawControlIndex : rawControlIndices)
76   Объявляет — const auto rawControlName = reader->getRawControlName(rawControlIndex);
77   Если (endsWith(rawControlName, wSuffix) || endsWith(rawControlName, qwSuffix))
78     Вызывает initialValues.push_back({rawControlIndex, 1.0f})
```

<a id="sym-89876"></a>

## rl4::createInstanceFactory

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/ControlsFactory.cpp, строка 109 · function

```
ControlsInputInstance::Factory rl4::createInstanceFactory(const Configuration &,std::uint16_t guiControlCount,std::uint16_t rawControlCount,std::uint16_t psdControlCount,std::uint16_t mlControlCount,std::uint16_t rbfControlCount)
```

AST · строки 109–120

```
115 Возвращает [=](ConstArrayView<ControlInitializer> initialValues, MemoryResource* memRes) { auto factory = UniqueInstance<StandardControlsInputInstance, ControlsInputInstance>::with(memRes); return factory .create(guiControlCount, rawControlCount, psdControlCount, mlControlCount, rbfControlCount, initialValues, memRes); }
```

<a id="sym-89877"></a>

## rl4::createInstanceFactory::__anond8a927a30402

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/ControlsFactory.cpp, строка 115 · function

```
rl4::createInstanceFactory::__anond8a927a30402(ConstArrayView<ControlInitializer> initialValues, MemoryResource* memRes)
```

Лямбда AST · строки 115–119

```
115 Захват лямбды — [=]
116 Объявляет — auto factory = UniqueInstance<StandardControlsInputInstance, ControlsInputInstance>::with(memRes);
117 Возвращает factory .create(guiControlCount, rawControlCount, psdControlCount, mlControlCount, rbfControlCount, initialValues, memRes)
```

<a id="sym-89878"></a>

## rl4::ControlsFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/ControlsFactory.cpp, строка 122 · function

```
Controls::Pointer rl4::ControlsFactory::create(const Configuration & config,RigMetadata * meta,MemoryResource * memRes)
```

AST · строки 122–134

```
123 Объявляет — auto instanceFactory = createInstanceFactory(config, meta->guiControlCount, meta->rawControlCount, meta->psdControlCount, meta->mlControlCount, meta->rbfControlCount);
129 Возвращает UniqueInstance<Controls>::with(memRes).create(ConditionalTable{memRes}, Vector<ControlInitializer>{memRes}, instanceFactory, meta->lodCount, memRes)
```

<a id="sym-89879"></a>

## rl4::ControlsFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/ControlsFactory.cpp, строка 136 · function

```
Controls::Pointer rl4::ControlsFactory::create(const Configuration & config,RigMetadata * meta,const dna::Reader * reader,MemoryResource * memRes)
```

AST · строки 136–159

```
140 Вызывает RL_UNUSED(meta)
142 Объявляет — const auto guiControlCount = reader->getGUIControlCount();
143 Объявляет — const auto rawControlCount = reader->getRawControlCount();
144 Объявляет — const auto psdControlCount = reader->getPSDCount();
145 Объявляет — const auto mlControlCount = reader->getMLControlCount();
146 Объявляет — const auto rbfControlCount = reader->getRBFPoseControlCount();
147 Объявляет — const auto lodCount = reader->getLODCount();
149 Объявляет — ConditionalTable conditionals = createConditionalTable(reader, memRes);
150 Объявляет — Vector<ControlInitializer> initialValues = createInitialControlValues(reader, memRes);
151 Объявляет — auto instanceFactory = createInstanceFactory(config, guiControlCount, rawControlCount, psdControlCount, mlControlCount, rbfControlCount);
154 Возвращает UniqueInstance<Controls>::with(memRes).create(std::move(conditionals), std::move(initialValues), instanceFactory, lodCount, memRes)
```

<a id="sym-89880"></a>

## rl4::ControlsFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/ControlsFactory.h, строка 14 · prototype

```
Controls::Pointer rl4::ControlsFactory::create(const Configuration & config,RigMetadata * meta,const dna::Reader * reader,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0090.md#sym-89879)

<a id="sym-89881"></a>

## rl4::ControlsFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/ControlsFactory.h, строка 18 · prototype

```
Controls::Pointer rl4::ControlsFactory::create(const Configuration & config,RigMetadata * meta,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0090.md#sym-89878)

<a id="sym-89882"></a>

## rl4::ControlsInputInstance::~ControlsInputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/ControlsInputInstance.cpp, строка 7 · prototype

```
rl4::ControlsInputInstance::~ControlsInputInstance()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-89883"></a>

## rl4::ControlInitializer::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/ControlsInputInstance.h, строка 23 · function

```
void rl4::ControlInitializer::serialize(Archive & archive)
```

Передаёт управление archive с аргументами index, value. Сам вызов записан как отдельная инструкция.

AST · строки 23–25

```
24 Вызывает archive(index, value)
```

<a id="sym-89884"></a>

## rl4::ControlsInputInstance::~ControlsInputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/ControlsInputInstance.h, строка 34 · prototype

```
rl4::ControlsInputInstance::~ControlsInputInstance()
```

[Разбор связанной реализации](symbols-0090.md#sym-89882)

<a id="sym-89885"></a>

## rl4::ControlsInputInstance::resetInputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/ControlsInputInstance.h, строка 35 · prototype

```
void rl4::ControlsInputInstance::resetInputBuffer()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89886"></a>

## rl4::ControlsInputInstance::getGUIControlBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/ControlsInputInstance.h, строка 36 · prototype

```
ArrayView<float> rl4::ControlsInputInstance::getGUIControlBuffer()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89887"></a>

## rl4::ControlsInputInstance::getInputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/ControlsInputInstance.h, строка 37 · prototype

```
ArrayView<float> rl4::ControlsInputInstance::getInputBuffer()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89888"></a>

## rl4::ControlsInputInstance::getGUIControlBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/ControlsInputInstance.h, строка 38 · prototype

```
ConstArrayView<float> rl4::ControlsInputInstance::getGUIControlBuffer() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89889"></a>

## rl4::ControlsInputInstance::getInputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/ControlsInputInstance.h, строка 39 · prototype

```
ConstArrayView<float> rl4::ControlsInputInstance::getInputBuffer() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89890"></a>

## rl4::ControlsInputInstance::getGUIControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/ControlsInputInstance.h, строка 40 · prototype

```
std::uint16_t rl4::ControlsInputInstance::getGUIControlCount() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89891"></a>

## rl4::ControlsInputInstance::getRawControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/ControlsInputInstance.h, строка 41 · prototype

```
std::uint16_t rl4::ControlsInputInstance::getRawControlCount() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89892"></a>

## rl4::ControlsInputInstance::getPSDControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/ControlsInputInstance.h, строка 42 · prototype

```
std::uint16_t rl4::ControlsInputInstance::getPSDControlCount() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89893"></a>

## rl4::ControlsInputInstance::getMLControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/ControlsInputInstance.h, строка 43 · prototype

```
std::uint16_t rl4::ControlsInputInstance::getMLControlCount() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89894"></a>

## rl4::ControlsInputInstance::getRBFControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/ControlsInputInstance.h, строка 44 · prototype

```
std::uint16_t rl4::ControlsInputInstance::getRBFControlCount() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89895"></a>

## rl4::StandardControlsInputInstance::StandardControlsInputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/instances/StandardControlsInputInstance.cpp, строка 21 · function

```
rl4::StandardControlsInputInstance::StandardControlsInputInstance(std::uint16_t guiControlCount_,std::uint16_t rawControlCount_,std::uint16_t psdControlCount_,std::uint16_t mlControlCount_,std::uint16_t rbfControlCount_,ConstArrayView<ControlInitializer> initialValues_,MemoryResource * memRes)
```

AST · строки 21–41

```
27 Инициализирует — : guiControlBuffer{guiControlCount_, {}, memRes}, inputBuffer{memRes}, initialValues{initialValues_.begin(), initialValues_.end(), memRes}, guiControlCount{guiControlCount_}, rawControlCount{rawControlCount_}, psdControlCount{psdControlCount_}, mlControlCount{mlControlCount_}, rbfControlCount{rbfControlCount_}
37 Объявляет — const auto controlCount = static_cast<std::size_t>(rawControlCount_) + static_cast<std::size_t>(psdControlCount_) + static_cast<std::size_t>(mlControlCount_) + static_cast<std::size_t>(rbfControlCount_);
39 Вызывает inputBuffer.resize(controlCount)
40 Вызывает resetInputBuffer()
```

<a id="sym-89896"></a>

## rl4::StandardControlsInputInstance::resetInputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/instances/StandardControlsInputInstance.cpp, строка 43 · function

```
void rl4::StandardControlsInputInstance::resetInputBuffer()
```

AST · строки 43–48

```
44 Вызывает std::fill(extd::advanced(inputBuffer.begin(), rawControlCount), inputBuffer.end(), 0.0f)
45 Перебор — for (const auto& initializer : initialValues)
46   Записывает в inputBuffer[initializer.index] значение initializer.value
```

<a id="sym-89897"></a>

## rl4::StandardControlsInputInstance::getGUIControlBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/instances/StandardControlsInputInstance.cpp, строка 50 · function

```
ArrayView<float> rl4::StandardControlsInputInstance::getGUIControlBuffer()
```

AST · строки 50–52

```
51 Возвращает ArrayView<float>{guiControlBuffer}
```

<a id="sym-89898"></a>

## rl4::StandardControlsInputInstance::getInputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/instances/StandardControlsInputInstance.cpp, строка 54 · function

```
ArrayView<float> rl4::StandardControlsInputInstance::getInputBuffer()
```

AST · строки 54–56

```
55 Возвращает inputBuffer
```

<a id="sym-89899"></a>

## rl4::StandardControlsInputInstance::getGUIControlBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/instances/StandardControlsInputInstance.cpp, строка 58 · function

```
ConstArrayView<float> rl4::StandardControlsInputInstance::getGUIControlBuffer() const
```

AST · строки 58–60

```
59 Возвращает ConstArrayView<float>{guiControlBuffer}
```

<a id="sym-89900"></a>

## rl4::StandardControlsInputInstance::getInputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/instances/StandardControlsInputInstance.cpp, строка 62 · function

```
ConstArrayView<float> rl4::StandardControlsInputInstance::getInputBuffer() const
```

AST · строки 62–64

```
63 Возвращает inputBuffer
```

<a id="sym-89901"></a>

## rl4::StandardControlsInputInstance::getGUIControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/instances/StandardControlsInputInstance.cpp, строка 66 · function

```
std::uint16_t rl4::StandardControlsInputInstance::getGUIControlCount() const
```

AST · строки 66–68

```
67 Возвращает guiControlCount
```

<a id="sym-89902"></a>

## rl4::StandardControlsInputInstance::getRawControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/instances/StandardControlsInputInstance.cpp, строка 70 · function

```
std::uint16_t rl4::StandardControlsInputInstance::getRawControlCount() const
```

AST · строки 70–72

```
71 Возвращает rawControlCount
```

<a id="sym-89903"></a>

## rl4::StandardControlsInputInstance::getPSDControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/instances/StandardControlsInputInstance.cpp, строка 74 · function

```
std::uint16_t rl4::StandardControlsInputInstance::getPSDControlCount() const
```

AST · строки 74–76

```
75 Возвращает psdControlCount
```

<a id="sym-89904"></a>

## rl4::StandardControlsInputInstance::getMLControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/instances/StandardControlsInputInstance.cpp, строка 78 · function

```
std::uint16_t rl4::StandardControlsInputInstance::getMLControlCount() const
```

AST · строки 78–80

```
79 Возвращает mlControlCount
```

<a id="sym-89905"></a>

## rl4::StandardControlsInputInstance::getRBFControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/instances/StandardControlsInputInstance.cpp, строка 82 · function

```
std::uint16_t rl4::StandardControlsInputInstance::getRBFControlCount() const
```

AST · строки 82–84

```
83 Возвращает rbfControlCount
```

<a id="sym-89906"></a>

## rl4::StandardControlsInputInstance::StandardControlsInputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/instances/StandardControlsInputInstance.h, строка 14 · prototype

```
rl4::StandardControlsInputInstance::StandardControlsInputInstance(std::uint16_t guiControlCount_,std::uint16_t rawControlCount_,std::uint16_t psdControlCount_,std::uint16_t mlControlCount_,std::uint16_t rbfControlCount_,ConstArrayView<ControlInitializer> initialValues_,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0090.md#sym-89895)

<a id="sym-89907"></a>

## rl4::StandardControlsInputInstance::resetInputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/instances/StandardControlsInputInstance.h, строка 22 · prototype

```
void rl4::StandardControlsInputInstance::resetInputBuffer()
```

[Разбор связанной реализации](symbols-0090.md#sym-89896)

<a id="sym-89908"></a>

## rl4::StandardControlsInputInstance::getGUIControlBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/instances/StandardControlsInputInstance.h, строка 23 · prototype

```
ArrayView<float> rl4::StandardControlsInputInstance::getGUIControlBuffer()
```

[Разбор связанной реализации](symbols-0090.md#sym-89897)

<a id="sym-89909"></a>

## rl4::StandardControlsInputInstance::getInputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/instances/StandardControlsInputInstance.h, строка 24 · prototype

```
ArrayView<float> rl4::StandardControlsInputInstance::getInputBuffer()
```

[Разбор связанной реализации](symbols-0090.md#sym-89898)

<a id="sym-89910"></a>

## rl4::StandardControlsInputInstance::getGUIControlBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/instances/StandardControlsInputInstance.h, строка 25 · prototype

```
ConstArrayView<float> rl4::StandardControlsInputInstance::getGUIControlBuffer() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89899)

<a id="sym-89911"></a>

## rl4::StandardControlsInputInstance::getInputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/instances/StandardControlsInputInstance.h, строка 26 · prototype

```
ConstArrayView<float> rl4::StandardControlsInputInstance::getInputBuffer() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89900)

<a id="sym-89912"></a>

## rl4::StandardControlsInputInstance::getGUIControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/instances/StandardControlsInputInstance.h, строка 27 · prototype

```
std::uint16_t rl4::StandardControlsInputInstance::getGUIControlCount() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89901)

<a id="sym-89913"></a>

## rl4::StandardControlsInputInstance::getRawControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/instances/StandardControlsInputInstance.h, строка 28 · prototype

```
std::uint16_t rl4::StandardControlsInputInstance::getRawControlCount() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89902)

<a id="sym-89914"></a>

## rl4::StandardControlsInputInstance::getPSDControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/instances/StandardControlsInputInstance.h, строка 29 · prototype

```
std::uint16_t rl4::StandardControlsInputInstance::getPSDControlCount() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89903)

<a id="sym-89915"></a>

## rl4::StandardControlsInputInstance::getMLControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/instances/StandardControlsInputInstance.h, строка 30 · prototype

```
std::uint16_t rl4::StandardControlsInputInstance::getMLControlCount() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89904)

<a id="sym-89916"></a>

## rl4::StandardControlsInputInstance::getRBFControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/controls/instances/StandardControlsInputInstance.h, строка 31 · prototype

```
std::uint16_t rl4::StandardControlsInputInstance::getRBFControlCount() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89905)

<a id="sym-89917"></a>

## rl4::JointBehaviorFilter::JointBehaviorFilter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.cpp, строка 21 · function

```
rl4::JointBehaviorFilter::JointBehaviorFilter(const dna::Reader * reader_,MemoryResource * memRes)
```

AST · строки 21–24

```
21 Инициализирует — : reader{reader_}, filters{memRes}
23 Пустое тело функции.
```

<a id="sym-89918"></a>

## rl4::JointBehaviorFilter::include

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.cpp, строка 26 · function

```
JointBehaviorFilter & rl4::JointBehaviorFilter::include(dna::TranslationRepresentation translationType)
```

Границы Ctags · строки 26–33

```
27 Объявляет — const FilterType includable{static_cast<std::uint8_t>(JointFilterAttributeType::Translation), static_cast<std::uint8_t>(translationType)};
29 Если (std::find(filters.begin(), filters.end(), includable) == filters.end())
30   Вызывает filters.push_back(includable)
32 Возвращает *this
```

<a id="sym-89919"></a>

## rl4::JointBehaviorFilter::include

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.cpp, строка 35 · function

```
JointBehaviorFilter & rl4::JointBehaviorFilter::include(dna::RotationRepresentation rotationType)
```

Границы Ctags · строки 35–42

```
36 Объявляет — const FilterType includable{static_cast<std::uint8_t>(JointFilterAttributeType::Rotation), static_cast<std::uint8_t>(rotationType)};
38 Если (std::find(filters.begin(), filters.end(), includable) == filters.end())
39   Вызывает filters.push_back(includable)
41 Возвращает *this
```

<a id="sym-89920"></a>

## rl4::JointBehaviorFilter::include

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.cpp, строка 44 · function

```
JointBehaviorFilter & rl4::JointBehaviorFilter::include(dna::ScaleRepresentation scaleType)
```

Границы Ctags · строки 44–50

```
45 Объявляет — const FilterType includable{static_cast<std::uint8_t>(JointFilterAttributeType::Scale), static_cast<std::uint8_t>(scaleType)};
46 Если (std::find(filters.begin(), filters.end(), includable) == filters.end())
47   Вызывает filters.push_back(includable)
49 Возвращает *this
```

<a id="sym-89921"></a>

## rl4::JointBehaviorFilter::exclude

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.cpp, строка 52 · function

```
JointBehaviorFilter & rl4::JointBehaviorFilter::exclude(dna::TranslationRepresentation translationType)
```

Границы Ctags · строки 52–60

```
53 Объявляет — const FilterType excludable{static_cast<std::uint8_t>(JointFilterAttributeType::Translation), static_cast<std::uint8_t>(translationType)};
55 Объявляет — auto it = std::find(filters.begin(), filters.end(), excludable);
56 Если (it != filters.end())
57   Вызывает filters.erase(it)
59 Возвращает *this
```

<a id="sym-89922"></a>

## rl4::JointBehaviorFilter::exclude

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.cpp, строка 62 · function

```
JointBehaviorFilter & rl4::JointBehaviorFilter::exclude(dna::RotationRepresentation rotationType)
```

Границы Ctags · строки 62–70

```
63 Объявляет — const FilterType excludable{static_cast<std::uint8_t>(JointFilterAttributeType::Rotation), static_cast<std::uint8_t>(rotationType)};
65 Объявляет — auto it = std::find(filters.begin(), filters.end(), excludable);
66 Если (it != filters.end())
67   Вызывает filters.erase(it)
69 Возвращает *this
```

<a id="sym-89923"></a>

## rl4::JointBehaviorFilter::exclude

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.cpp, строка 72 · function

```
JointBehaviorFilter & rl4::JointBehaviorFilter::exclude(dna::ScaleRepresentation scaleType)
```

Границы Ctags · строки 72–79

```
73 Объявляет — const FilterType excludable{static_cast<std::uint8_t>(JointFilterAttributeType::Scale), static_cast<std::uint8_t>(scaleType)};
74 Объявляет — auto it = std::find(filters.begin(), filters.end(), excludable);
75 Если (it != filters.end())
76   Вызывает filters.erase(it)
78 Возвращает *this
```

<a id="sym-89924"></a>

## rl4::JointBehaviorFilter::isAttributeEnabled

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.cpp, строка 81 · function

```
bool rl4::JointBehaviorFilter::isAttributeEnabled(std::uint16_t absAttrIndex) const
```

AST · строки 81–103

```
82 Объявляет — static constexpr std::uint16_t relAttrCount = 9;
83 Объявляет — static constexpr std::uint32_t attrTypeCount = 3;
84 Объявляет — const auto jointIndex = static_cast<std::uint16_t>(absAttrIndex / relAttrCount);
85 Объявляет — const auto relAttrIndex = static_cast<std::uint16_t>(absAttrIndex % relAttrCount);
86 Объявляет — const auto attrType = relAttrIndex / attrTypeCount;
87 Перебор — for (const auto& f : filters)
88   Если (attrType == f.attr)
89     Если (static_cast<JointFilterAttributeType>(f.attr) == JointFilterAttributeType::Translation)
90       Возвращает static_cast<dna::TranslationRepresentation>(f.repr) == reader->getJointTranslationRepresentation(jointIndex)
93     Если (static_cast<JointFilterAttributeType>(f.attr) == JointFilterAttributeType::Rotation)
94       Возвращает static_cast<dna::RotationRepresentation>(f.repr) == reader->getJointRotationRepresentation(jointIndex)
96     Если (static_cast<JointFilterAttributeType>(f.attr) == JointFilterAttributeType::Scale)
97       Возвращает static_cast<dna::ScaleRepresentation>(f.repr) == reader->getJointScaleRepresentation(jointIndex)
102 Возвращает false
```

<a id="sym-89925"></a>

## rl4::JointBehaviorFilter::getTranslationUnit

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.cpp, строка 105 · function

```
dna::TranslationUnit rl4::JointBehaviorFilter::getTranslationUnit() const
```

Возвращает результат reader->getTranslationUnit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–107

```
106 Возвращает reader->getTranslationUnit()
```

<a id="sym-89926"></a>

## rl4::JointBehaviorFilter::getRotationUnit

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.cpp, строка 109 · function

```
dna::RotationUnit rl4::JointBehaviorFilter::getRotationUnit() const
```

Возвращает результат reader->getRotationUnit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–111

```
110 Возвращает reader->getRotationUnit()
```

<a id="sym-89927"></a>

## rl4::JointBehaviorFilter::getLODCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.cpp, строка 113 · function

```
std::uint16_t rl4::JointBehaviorFilter::getLODCount() const
```

Возвращает результат reader->getLODCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–115

```
114 Возвращает reader->getLODCount()
```

<a id="sym-89928"></a>

## rl4::JointBehaviorFilter::getControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.cpp, строка 117 · function

```
std::uint16_t rl4::JointBehaviorFilter::getControlCount() const
```

AST · строки 117–123

```
118 Объявляет — std::size_t controlCount = reader->getRawControlCount();
119 Обновляет controlCount операцией += с reader->getPSDCount()
120 Обновляет controlCount операцией += с reader->getMLControlCount()
121 Обновляет controlCount операцией += с reader->getRBFPoseControlCount()
122 Возвращает static_cast<std::uint16_t>(controlCount)
```

<a id="sym-89929"></a>

## rl4::JointBehaviorFilter::getJointCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.cpp, строка 125 · function

```
std::uint16_t rl4::JointBehaviorFilter::getJointCount() const
```

Возвращает результат reader->getJointCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–127

```
126 Возвращает reader->getJointCount()
```

<a id="sym-89930"></a>

## rl4::JointBehaviorFilter::getRowCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.cpp, строка 129 · function

```
std::uint16_t rl4::JointBehaviorFilter::getRowCount() const
```

Возвращает результат reader->getJointRowCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–131

```
130 Возвращает reader->getJointRowCount()
```

<a id="sym-89931"></a>

## rl4::JointBehaviorFilter::getColumnCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.cpp, строка 133 · function

```
std::uint16_t rl4::JointBehaviorFilter::getColumnCount() const
```

Возвращает результат reader->getJointColumnCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–135

```
134 Возвращает reader->getJointColumnCount()
```

<a id="sym-89932"></a>

## rl4::JointBehaviorFilter::getJointGroupCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.cpp, строка 137 · function

```
std::uint16_t rl4::JointBehaviorFilter::getJointGroupCount() const
```

Возвращает результат reader->getJointGroupCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–139

```
138 Возвращает reader->getJointGroupCount()
```

<a id="sym-89933"></a>

## rl4::JointBehaviorFilter::copyInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.cpp, строка 141 · function

```
void rl4::JointBehaviorFilter::copyInputIndices(std::uint16_t jointGroupIndex,ArrayView<std::uint16_t> dest) const
```

AST · строки 141–144

```
142 Объявляет — const auto inputIndices = reader->getJointGroupInputIndices(jointGroupIndex);
143 Вызывает extd::copy(inputIndices, dest)
```

<a id="sym-89934"></a>

## rl4::JointBehaviorFilter::copyOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.cpp, строка 146 · function

```
void rl4::JointBehaviorFilter::copyOutputIndices(std::uint16_t jointGroupIndex,ArrayView<std::uint16_t> dest) const
```

AST · строки 146–154

```
147 Объявляет — const auto outputIndices = reader->getJointGroupOutputIndices(jointGroupIndex);
148 Объявляет — std::uint16_t* pDst = dest.data();
149 Перебор — for (auto outputIndex : outputIndices)
150   Если (isAttributeEnabled(outputIndex))
151     Записывает в *pDst++ значение outputIndex
```

<a id="sym-89935"></a>

## rl4::JointBehaviorFilter::copyValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.cpp, строка 156 · function

```
void rl4::JointBehaviorFilter::copyValues(std::uint16_t jointGroupIndex,ArrayView<float> dest) const
```

AST · строки 156–169

```
157 Объявляет — const auto values = reader->getJointGroupValues(jointGroupIndex);
158 Объявляет — const auto outputIndices = reader->getJointGroupOutputIndices(jointGroupIndex);
159 Объявляет — const auto rowCount = outputIndices.size();
160 Объявляет — const auto colCount = reader->getJointGroupInputIndices(jointGroupIndex).size();
161 Объявляет — float* pDst = dest.data();
162 Цикл — for (std::size_t row = {}; row < rowCount; ++row)
163   Если (isAttributeEnabled(outputIndices[row]))
164     Объявляет — const auto rowOfValues = values.subview(row * colCount, colCount);
165     Вызывает extd::copy(rowOfValues, ArrayView<float>(pDst, colCount))
166     Обновляет pDst операцией += с rowOfValues.size()
```

<a id="sym-89936"></a>

## rl4::JointBehaviorFilter::getRowCountForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.cpp, строка 171 · function

```
std::uint16_t rl4::JointBehaviorFilter::getRowCountForLOD(std::uint16_t jointGroupIndex,std::uint16_t lod) const
```

AST · строки 171–187

```
172 Объявляет — const auto lods = reader->getJointGroupLODs(jointGroupIndex);
173 Вызывает assert(lods.size() == reader->getLODCount())
175 Объявляет — std::uint16_t rowCount = {};
176 Если (lod >= lods.size())
177   Возвращает rowCount
180 Объявляет — const auto outputIndices = reader->getJointGroupOutputIndices(jointGroupIndex);
181 Цикл — for (std::size_t row = {}; row < lods[lod]; ++row)
182   Если (isAttributeEnabled(outputIndices[row]))
183     Операция — ++rowCount
186 Возвращает rowCount
```

<a id="sym-89937"></a>

## rl4::JointBehaviorFilter::getRowCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.cpp, строка 189 · function

```
std::uint16_t rl4::JointBehaviorFilter::getRowCount(std::uint16_t jointGroupIndex) const
```

Возвращает результат getRowCountForLOD с аргументами jointGroupIndex, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–191

```
190 Возвращает getRowCountForLOD(jointGroupIndex, 0)
```

<a id="sym-89938"></a>

## rl4::JointBehaviorFilter::getColumnCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.cpp, строка 193 · function

```
std::uint16_t rl4::JointBehaviorFilter::getColumnCount(std::uint16_t jointGroupIndex) const
```

AST · строки 193–195

```
194 Возвращает static_cast<std::uint16_t>(reader->getJointGroupInputIndices(jointGroupIndex).size())
```

<a id="sym-89939"></a>

## rl4::JointBehaviorFilter::getReader

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.cpp, строка 197 · function

```
const dna::Reader * rl4::JointBehaviorFilter::getReader() const
```

AST · строки 197–199

```
198 Возвращает reader
```

<a id="sym-89940"></a>

## rl4::JointBehaviorFilter::FilterType::operator ==

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.h, строка 15 · function

```
bool rl4::JointBehaviorFilter::FilterType::operator ==(const JointBehaviorFilter::FilterType & rhs)
```

AST · строки 15–17

```
16 Возвращает (attr == rhs.attr) && (repr == rhs.repr)
```

<a id="sym-89941"></a>

## rl4::JointBehaviorFilter::JointBehaviorFilter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.h, строка 21 · prototype

```
rl4::JointBehaviorFilter::JointBehaviorFilter(const dna::Reader * reader_,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0090.md#sym-89917)

<a id="sym-89942"></a>

## rl4::JointBehaviorFilter::include

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.h, строка 23 · prototype

```
JointBehaviorFilter & rl4::JointBehaviorFilter::include(dna::TranslationRepresentation translationType)
```

[Разбор связанной реализации](symbols-0090.md#sym-89918)

<a id="sym-89943"></a>

## rl4::JointBehaviorFilter::include

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.h, строка 24 · prototype

```
JointBehaviorFilter & rl4::JointBehaviorFilter::include(dna::RotationRepresentation rotationType)
```

[Разбор связанной реализации](symbols-0090.md#sym-89919)

<a id="sym-89944"></a>

## rl4::JointBehaviorFilter::include

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.h, строка 25 · prototype

```
JointBehaviorFilter & rl4::JointBehaviorFilter::include(dna::ScaleRepresentation scaleType)
```

[Разбор связанной реализации](symbols-0090.md#sym-89920)

<a id="sym-89945"></a>

## rl4::JointBehaviorFilter::exclude

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.h, строка 26 · prototype

```
JointBehaviorFilter & rl4::JointBehaviorFilter::exclude(dna::TranslationRepresentation translationType)
```

[Разбор связанной реализации](symbols-0090.md#sym-89921)

<a id="sym-89946"></a>

## rl4::JointBehaviorFilter::exclude

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.h, строка 27 · prototype

```
JointBehaviorFilter & rl4::JointBehaviorFilter::exclude(dna::RotationRepresentation rotationType)
```

[Разбор связанной реализации](symbols-0090.md#sym-89922)

<a id="sym-89947"></a>

## rl4::JointBehaviorFilter::exclude

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.h, строка 28 · prototype

```
JointBehaviorFilter & rl4::JointBehaviorFilter::exclude(dna::ScaleRepresentation scaleType)
```

[Разбор связанной реализации](symbols-0090.md#sym-89923)

<a id="sym-89948"></a>

## rl4::JointBehaviorFilter::included

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.h, строка 31 · function

```
JointBehaviorFilter rl4::JointBehaviorFilter::included(TAttr...attrTypes) const
```

AST · строки 31–36

```
32 Объявляет — JointBehaviorFilter filtered{*this};
33 Операция — using expander = int[];
34 Вызывает static_cast<void>(expander{0, (static_cast<void>(filtered.include(attrTypes)), 0)...})
35 Возвращает filtered
```

<a id="sym-89949"></a>

## rl4::JointBehaviorFilter::excluded

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.h, строка 39 · function

```
JointBehaviorFilter rl4::JointBehaviorFilter::excluded(TAttr...attrTypes) const
```

AST · строки 39–44

```
40 Объявляет — JointBehaviorFilter filtered{*this};
41 Операция — using expander = int[];
42 Вызывает static_cast<void>(expander{0, (static_cast<void>(filtered.exclude(attrTypes)), 0)...})
43 Возвращает filtered
```

<a id="sym-89950"></a>

## rl4::JointBehaviorFilter::only

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.h, строка 47 · function

```
JointBehaviorFilter rl4::JointBehaviorFilter::only(TAttr...attrTypes) const
```

AST · строки 47–50

```
48 Объявляет — JointBehaviorFilter filtered{reader, filters.get_allocator().getMemoryResource()};
49 Возвращает filtered.included(attrTypes...)
```

<a id="sym-89951"></a>

## rl4::JointBehaviorFilter::getTranslationUnit

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.h, строка 52 · prototype

```
dna::TranslationUnit rl4::JointBehaviorFilter::getTranslationUnit() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89925)

<a id="sym-89952"></a>

## rl4::JointBehaviorFilter::getRotationUnit

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.h, строка 53 · prototype

```
dna::RotationUnit rl4::JointBehaviorFilter::getRotationUnit() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89926)

<a id="sym-89953"></a>

## rl4::JointBehaviorFilter::getLODCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.h, строка 54 · prototype

```
std::uint16_t rl4::JointBehaviorFilter::getLODCount() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89927)

<a id="sym-89954"></a>

## rl4::JointBehaviorFilter::getControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.h, строка 55 · prototype

```
std::uint16_t rl4::JointBehaviorFilter::getControlCount() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89928)

<a id="sym-89955"></a>

## rl4::JointBehaviorFilter::getJointCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.h, строка 56 · prototype

```
std::uint16_t rl4::JointBehaviorFilter::getJointCount() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89929)

<a id="sym-89956"></a>

## rl4::JointBehaviorFilter::getRowCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.h, строка 57 · prototype

```
std::uint16_t rl4::JointBehaviorFilter::getRowCount() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89930)

<a id="sym-89957"></a>

## rl4::JointBehaviorFilter::getColumnCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.h, строка 58 · prototype

```
std::uint16_t rl4::JointBehaviorFilter::getColumnCount() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89931)

<a id="sym-89958"></a>

## rl4::JointBehaviorFilter::getJointGroupCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.h, строка 59 · prototype

```
std::uint16_t rl4::JointBehaviorFilter::getJointGroupCount() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89932)

<a id="sym-89959"></a>

## rl4::JointBehaviorFilter::getRowCountForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.h, строка 60 · prototype

```
std::uint16_t rl4::JointBehaviorFilter::getRowCountForLOD(std::uint16_t jointGroupIndex,std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89936)

<a id="sym-89960"></a>

## rl4::JointBehaviorFilter::getRowCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.h, строка 61 · prototype

```
std::uint16_t rl4::JointBehaviorFilter::getRowCount(std::uint16_t jointGroupIndex) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89937)

<a id="sym-89961"></a>

## rl4::JointBehaviorFilter::getColumnCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.h, строка 62 · prototype

```
std::uint16_t rl4::JointBehaviorFilter::getColumnCount(std::uint16_t jointGroupIndex) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89938)

<a id="sym-89962"></a>

## rl4::JointBehaviorFilter::copyInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.h, строка 63 · prototype

```
void rl4::JointBehaviorFilter::copyInputIndices(std::uint16_t jointGroupIndex,ArrayView<std::uint16_t> dest) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89933)

<a id="sym-89963"></a>

## rl4::JointBehaviorFilter::copyOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.h, строка 64 · prototype

```
void rl4::JointBehaviorFilter::copyOutputIndices(std::uint16_t jointGroupIndex,ArrayView<std::uint16_t> dest) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89934)

<a id="sym-89964"></a>

## rl4::JointBehaviorFilter::copyValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.h, строка 65 · prototype

```
void rl4::JointBehaviorFilter::copyValues(std::uint16_t jointGroupIndex,ArrayView<float> dest) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89935)

<a id="sym-89965"></a>

## rl4::JointBehaviorFilter::getReader

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.h, строка 67 · prototype

```
const dna::Reader * rl4::JointBehaviorFilter::getReader() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89939)

<a id="sym-89966"></a>

## rl4::JointBehaviorFilter::isAttributeEnabled

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointBehaviorFilter.h, строка 70 · prototype

```
bool rl4::JointBehaviorFilter::isAttributeEnabled(std::uint16_t absAttrIndex) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89924)

<a id="sym-89967"></a>

## rl4::Joints::Joints

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/Joints.cpp, строка 13 · function

```
rl4::Joints::Joints(JointsEvaluator::Pointer evaluator_,RigMetadata * meta,MemoryResource * memRes)
```

AST · строки 13–22

```
13 Инициализирует — : evaluator{std::move(evaluator_)}, neutralValues{memRes}, variableAttributeIndices{memRes}, jointIndices{memRes}, jointGroupCount{}
20 Вызывает variableAttributeIndices.resize(meta->lodCount)
21 Вызывает jointIndices.resize(meta->lodCount)
```

<a id="sym-89968"></a>

## rl4::Joints::Joints

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/Joints.cpp, строка 24 · function

```
rl4::Joints::Joints(JointsEvaluator::Pointer evaluator_,Vector<float> && neutralValues_,Matrix<std::uint16_t> && variableAttributeIndices_,Matrix<std::uint16_t> && jointIndices_,std::uint16_t jointGroupCount_)
```

AST · строки 24–34

```
28 Инициализирует — : evaluator{std::move(evaluator_)}, neutralValues{std::move(neutralValues_)}, variableAttributeIndices{std::move(variableAttributeIndices_)}, jointIndices{std::move(jointIndices_)}, jointGroupCount{jointGroupCount_}
33 Пустое тело функции.
```

<a id="sym-89969"></a>

## rl4::Joints::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/Joints.cpp, строка 36 · function

```
JointsOutputInstance::Pointer rl4::Joints::createInstance(MemoryResource * instanceMemRes) const
```

Возвращает результат evaluator->createInstance с аргументами instanceMemRes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–38

```
37 Возвращает evaluator->createInstance(instanceMemRes)
```

<a id="sym-89970"></a>

## rl4::Joints::getJointIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/Joints.cpp, строка 40 · function

```
ConstArrayView<std::uint16_t> rl4::Joints::getJointIndicesForLOD(std::uint16_t lod) const
```

AST · строки 40–43

```
41 Вызывает assert(lod < jointIndices.size())
42 Возвращает jointIndices[lod]
```

<a id="sym-89971"></a>

## rl4::Joints::getJointDeltaValueCountForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/Joints.cpp, строка 45 · function

```
std::uint32_t rl4::Joints::getJointDeltaValueCountForLOD(std::uint16_t lod) const
```

Возвращает результат evaluator->getJointDeltaValueCountForLOD с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–47

```
46 Возвращает evaluator->getJointDeltaValueCountForLOD(lod)
```

<a id="sym-89972"></a>

## rl4::Joints::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/Joints.cpp, строка 49 · function

```
void rl4::Joints::calculate(ControlsInputInstance * inputs,JointsOutputInstance * outputs,std::uint16_t lod) const
```

Передаёт управление evaluator->calculate с аргументами inputs, outputs, lod. Сам вызов записан как отдельная инструкция.

AST · строки 49–51

```
50 Вызывает evaluator->calculate(inputs, outputs, lod)
```

<a id="sym-89973"></a>

## rl4::Joints::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/Joints.cpp, строка 53 · function

```
void rl4::Joints::calculate(ControlsInputInstance * inputs,JointsOutputInstance * outputs,std::uint16_t lod,std::uint16_t jointGroupIndex) const
```

Передаёт управление evaluator->calculate с аргументами inputs, outputs, lod, jointGroupIndex. Сам вызов записан как отдельная инструкция.

AST · строки 53–58

```
57 Вызывает evaluator->calculate(inputs, outputs, lod, jointGroupIndex)
```

<a id="sym-89974"></a>

## rl4::Joints::getNeutralValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/Joints.cpp, строка 60 · function

```
ConstArrayView<float> rl4::Joints::getNeutralValues() const
```

AST · строки 60–62

```
61 Возвращает ConstArrayView<float>{neutralValues}
```

<a id="sym-89975"></a>

## rl4::Joints::getJointGroupCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/Joints.cpp, строка 64 · function

```
std::uint16_t rl4::Joints::getJointGroupCount() const
```

AST · строки 64–66

```
65 Возвращает jointGroupCount
```

<a id="sym-89976"></a>

## rl4::Joints::getVariableAttributeIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/Joints.cpp, строка 68 · function

```
ConstArrayView<std::uint16_t> rl4::Joints::getVariableAttributeIndices(std::uint16_t lod) const
```

AST · строки 68–71

```
69 Вызывает assert(lod < variableAttributeIndices.size())
70 Возвращает variableAttributeIndices[lod]
```

<a id="sym-89977"></a>

## rl4::Joints::Joints

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/Joints.h, строка 22 · prototype

```
rl4::Joints::Joints(JointsEvaluator::Pointer evaluator_,RigMetadata * meta,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0090.md#sym-89967)

<a id="sym-89978"></a>

## rl4::Joints::Joints

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/Joints.h, строка 23 · prototype

```
rl4::Joints::Joints(JointsEvaluator::Pointer evaluator_,Vector<float> && neutralValues_,Matrix<std::uint16_t> && variableAttributeIndices_,Matrix<std::uint16_t> && jointIndices_,std::uint16_t jointGroupCount_)
```

[Разбор связанной реализации](symbols-0090.md#sym-89968)

<a id="sym-89979"></a>

## rl4::Joints::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/Joints.h, строка 29 · prototype

```
JointsOutputInstance::Pointer rl4::Joints::createInstance(MemoryResource * instanceMemRes) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89969)

<a id="sym-89980"></a>

## rl4::Joints::getJointIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/Joints.h, строка 30 · prototype

```
ConstArrayView<std::uint16_t> rl4::Joints::getJointIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89970)

<a id="sym-89981"></a>

## rl4::Joints::getJointDeltaValueCountForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/Joints.h, строка 31 · prototype

```
std::uint32_t rl4::Joints::getJointDeltaValueCountForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89971)

<a id="sym-89982"></a>

## rl4::Joints::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/Joints.h, строка 32 · prototype

```
void rl4::Joints::calculate(ControlsInputInstance * inputs,JointsOutputInstance * outputs,std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89972)

<a id="sym-89983"></a>

## rl4::Joints::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/Joints.h, строка 33 · prototype

```
void rl4::Joints::calculate(ControlsInputInstance * inputs,JointsOutputInstance * outputs,std::uint16_t lod,std::uint16_t jointGroupIndex) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89973)

<a id="sym-89984"></a>

## rl4::Joints::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/Joints.h, строка 39 · function

```
void rl4::Joints::load(Archive & archive)
```

AST · строки 39–42

```
40 Вызывает evaluator->load(archive)
41 Операция — archive >> neutralValues >> variableAttributeIndices >> jointIndices >> jointGroupCount
```

<a id="sym-89985"></a>

## rl4::Joints::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/Joints.h, строка 45 · function

```
void rl4::Joints::save(Archive & archive)
```

AST · строки 45–48

```
46 Вызывает evaluator->save(archive)
47 Операция — archive << neutralValues << variableAttributeIndices << jointIndices << jointGroupCount
```

<a id="sym-89986"></a>

## rl4::Joints::getJointGroupCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/Joints.h, строка 50 · prototype

```
std::uint16_t rl4::Joints::getJointGroupCount() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89975)

<a id="sym-89987"></a>

## rl4::Joints::getNeutralValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/Joints.h, строка 51 · prototype

```
ConstArrayView<float> rl4::Joints::getNeutralValues() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89974)

<a id="sym-89988"></a>

## rl4::Joints::getVariableAttributeIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/Joints.h, строка 52 · prototype

```
ConstArrayView<std::uint16_t> rl4::Joints::getVariableAttributeIndices(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89976)

<a id="sym-89989"></a>

## rl4::JointsBuilder::~JointsBuilder

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsBuilder.cpp, строка 10 · prototype

```
rl4::JointsBuilder::~JointsBuilder()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-89990"></a>

## rl4::JointsBuilder::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsBuilder.cpp, строка 12 · function

```
JointsBuilder::Pointer rl4::JointsBuilder::create(const Configuration & config,RigMetadata * meta,MemoryResource * memRes)
```

AST · строки 12–14

```
13 Возвращает UniqueInstance<CPUJointsBuilder, JointsBuilder>::with(memRes).create(config, meta, memRes)
```

<a id="sym-89991"></a>

## rl4::JointsBuilder::~JointsBuilder

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsBuilder.h, строка 20 · prototype

```
rl4::JointsBuilder::~JointsBuilder()
```

[Разбор связанной реализации](symbols-0090.md#sym-89989)

<a id="sym-89992"></a>

## rl4::JointsBuilder::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsBuilder.h, строка 22 · prototype

```
Pointer rl4::JointsBuilder::create(const Configuration & config,RigMetadata * meta,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0090.md#sym-89990)

<a id="sym-89993"></a>

## rl4::JointsBuilder::computeStorageRequirements

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsBuilder.h, строка 24 · prototype

```
void rl4::JointsBuilder::computeStorageRequirements()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89994"></a>

## rl4::JointsBuilder::computeStorageRequirements

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsBuilder.h, строка 25 · prototype

```
void rl4::JointsBuilder::computeStorageRequirements(const JointBehaviorFilter & source)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89995"></a>

## rl4::JointsBuilder::allocateStorage

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsBuilder.h, строка 26 · prototype

```
void rl4::JointsBuilder::allocateStorage(const JointBehaviorFilter & source)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89996"></a>

## rl4::JointsBuilder::fillStorage

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsBuilder.h, строка 27 · prototype

```
void rl4::JointsBuilder::fillStorage(const JointBehaviorFilter & source)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89997"></a>

## rl4::JointsBuilder::registerControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsBuilder.h, строка 28 · prototype

```
void rl4::JointsBuilder::registerControls(Controls * controls)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89998"></a>

## rl4::JointsBuilder::build

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsBuilder.h, строка 29 · prototype

```
JointsEvaluator::Pointer rl4::JointsBuilder::build()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-89999"></a>

## rl4::JointsEvaluator::~JointsEvaluator

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsEvaluator.cpp, строка 7 · prototype

```
rl4::JointsEvaluator::~JointsEvaluator()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90000"></a>

## rl4::JointsEvaluator::~JointsEvaluator

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsEvaluator.h, строка 19 · prototype

```
rl4::JointsEvaluator::~JointsEvaluator()
```

[Разбор связанной реализации](symbols-0090.md#sym-89999)

