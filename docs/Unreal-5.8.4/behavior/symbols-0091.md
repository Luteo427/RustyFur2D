# Записи 90001–91000

[По модулям](README.md) · [Предыдущий том](symbols-0090.md) · [Следующий том](symbols-0092.md)

<a id="sym-90001"></a>

## rl4::JointsEvaluator::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsEvaluator.h, строка 22 · prototype

```
JointsOutputInstance::Pointer rl4::JointsEvaluator::createInstance(MemoryResource * instanceMemRes) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90002"></a>

## rl4::JointsEvaluator::getJointDeltaValueCountForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsEvaluator.h, строка 23 · prototype

```
std::uint32_t rl4::JointsEvaluator::getJointDeltaValueCountForLOD(std::uint16_t lod) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90003"></a>

## rl4::JointsEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsEvaluator.h, строка 24 · prototype

```
void rl4::JointsEvaluator::calculate(ControlsInputInstance * inputs,JointsOutputInstance * outputs,std::uint16_t lod) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90004"></a>

## rl4::JointsEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsEvaluator.h, строка 25 · prototype

```
void rl4::JointsEvaluator::calculate(ControlsInputInstance * inputs,JointsOutputInstance * outputs,std::uint16_t lod,std::uint16_t jointGroupIndex) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90005"></a>

## rl4::JointsEvaluator::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsEvaluator.h, строка 29 · prototype

```
void rl4::JointsEvaluator::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90006"></a>

## rl4::JointsEvaluator::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsEvaluator.h, строка 30 · prototype

```
void rl4::JointsEvaluator::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90007"></a>

## rl4::scatter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsFactory.cpp, строка 31 · function

```
void rl4::scatter(const TSource & source,TDestination & destination,std::size_t stride,std::size_t offset)
```

AST · строки 31–36

```
32 Объявляет — const auto size = static_cast<std::size_t>(std::distance(std::begin(source), std::end(source)));
33 Цикл — for (std::size_t i = 0ul; i < size; ++i)
34   Записывает в destination[i * stride + offset] значение source[i]
```

<a id="sym-90008"></a>

## rl4::copyNeutralValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsFactory.cpp, строка 38 · function

```
Vector<float> rl4::copyNeutralValues(const Configuration & config,RigMetadata * meta,const dna::Reader * reader,MemoryResource * memRes)
```

AST · строки 38–75

```
42 Объявляет — Vector<float> neutralValues{memRes};
43 Объявляет — const auto numAttrsPerJoint = static_cast<std::size_t>(static_cast<std::uint8_t>(config.translationType) + static_cast<std::uint8_t>(config.rotationType) + static_cast<std::uint8_t>(config.scaleType));
46 Вызывает neutralValues.resize(reader->getJointCount() * numAttrsPerJoint, 1.0f)
47 Вызывает scatter(reader->getNeutralJointTranslationXs(), neutralValues, numAttrsPerJoint, 0ul)
48 Вызывает scatter(reader->getNeutralJointTranslationYs(), neutralValues, numAttrsPerJoint, 1ul)
49 Вызывает scatter(reader->getNeutralJointTranslationZs(), neutralValues, numAttrsPerJoint, 2ul)
51 Если (config.rotationType == RotationType::EulerAngles)
52   Вызывает scatter(reader->getNeutralJointRotationXs(), neutralValues, numAttrsPerJoint, 3ul)
53   Вызывает scatter(reader->getNeutralJointRotationYs(), neutralValues, numAttrsPerJoint, 4ul)
54   Вызывает scatter(reader->getNeutralJointRotationZs(), neutralValues, numAttrsPerJoint, 5ul)
55 Иначе
56   Объявляет — const auto rotationXs = reader->getNeutralJointRotationXs();
57   Объявляет — const auto rotationYs = reader->getNeutralJointRotationYs();
58   Объявляет — const auto rotationZs = reader->getNeutralJointRotationZs();
59   Объявляет — const auto rotationUnit = reader->getRotationUnit();
60   Объявляет — auto toRad = [rotationUnit](float x) { return (rotationUnit == dna::RotationUnit::radians) ? tdm::frad{x} : tdm::frad{tdm::fdeg{x}}; };
63   Цикл — for (std::size_t jointIndex = {}; jointIndex < rotationXs.size(); ++jointIndex)
64     Объявляет — const std::size_t absAttrIndexBase = jointIndex * numAttrsPerJoint;
65     Объявляет — const tdm::frad3 euler{toRad(rotationXs[jointIndex]), toRad(rotationYs[jointIndex]), toRad(rotationZs[jointIndex])};
66     Объявляет — const tdm::fquat q{euler, meta->rotationSequence, meta->rotationSigns};
67     Записывает в neutralValues[absAttrIndexBase + 3ul] значение q.x
68     Записывает в neutralValues[absAttrIndexBase + 4ul] значение q.y
69     Записывает в neutralValues[absAttrIndexBase + 5ul] значение q.z
70     Записывает в neutralValues[absAttrIndexBase + 6ul] значение q.w
74 Возвращает neutralValues
```

<a id="sym-90009"></a>

## rl4::copyNeutralValues::__anon78a49b890102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsFactory.cpp, строка 60 · function

```
rl4::copyNeutralValues::__anon78a49b890102(float x)
```

Лямбда AST · строки 60–62

```
60 Захват лямбды — [rotationUnit]
61 Возвращает (rotationUnit == dna::RotationUnit::radians) ? tdm::frad{x} : tdm::frad{tdm::fdeg{x}}
```

<a id="sym-90010"></a>

## rl4::copyVariableAttributeIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsFactory.cpp, строка 77 · function

```
Matrix<std::uint16_t> rl4::copyVariableAttributeIndices(const Configuration & config,const dna::Reader * reader,MemoryResource * memRes)
```

AST · строки 77–130

```
80 Объявляет — Matrix<std::uint16_t> variableAttributeIndices{memRes};
81 Вызывает variableAttributeIndices.resize(reader->getLODCount())
83 Если (config.rotationType == RotationType::EulerAngles)
84   Цикл — for (std::uint16_t lod = 0u; lod < reader->getLODCount(); ++lod)
85     Объявляет — const auto indices = reader->getJointVariableAttributeIndices(lod);
86     Вызывает variableAttributeIndices[lod].assign(indices.begin(), indices.end())
88 Иначе
89   Объявляет — const auto translationOffset = static_cast<std::uint8_t>(0);
90   Объявляет — const auto rotationOffset = translationOffset + static_cast<std::uint8_t>(config.translationType);
91   Объявляет — const auto scaleOffset = rotationOffset + static_cast<std::uint8_t>(config.rotationType);
92   Объявляет — const auto numAttrsPerJoint = static_cast<std::size_t>(static_cast<std::uint8_t>(config.translationType) + static_cast<std::uint8_t>(config.rotationType) + static_cast<std::uint8_t>(config.scaleType));
95   Цикл — for (std::uint16_t lod = 0u; lod < reader->getLODCount(); ++lod)
96     Объявляет — const auto indices = reader->getJointVariableAttributeIndices(lod);
97     Вызывает variableAttributeIndices[lod].reserve(indices.size())
98     Объявляет — Vector<bool> markers(reader->getJointCount(), false, memRes);
99     Перебор — for (const auto absAttrIndex : indices)
100       Объявляет — const auto jointIndex = static_cast<std::uint16_t>(absAttrIndex / 9);
101       Объявляет — const auto relAttrIndex = static_cast<std::uint8_t>(absAttrIndex % 9);
102       Объявляет — const auto remappedBaseIndex = static_cast<std::uint16_t>(jointIndex * numAttrsPerJoint);
104       Если (relAttrIndex < 3)
105         Объявляет — const auto remapped = static_cast<std::uint16_t>(remappedBaseIndex + translationOffset + (relAttrIndex % 3));
106         Вызывает variableAttributeIndices[lod].push_back(remapped)
107       Иначе
107         Если (relAttrIndex < 6)
110           Если (!markers[jointIndex])
111             Объявляет — const auto attrBase = static_cast<std::uint16_t>(remappedBaseIndex + rotationOffset);
112             Объявляет — std::uint16_t attrIndices[4] = {attrBase, static_cast<std::uint16_t>(attrBase + 1), static_cast<std::uint16_t>(attrBase + 2), static_cast<std::uint16_t>(attrBase + 3)};
116             Вызывает variableAttributeIndices[lod].insert(variableAttributeIndices[lod].end(), std::begin(attrIndices), std::end(attrIndices))
119             Записывает в markers[jointIndex] значение true
121         Иначе
122           Объявляет — const auto remapped = static_cast<std::uint16_t>(remappedBaseIndex + scaleOffset + (relAttrIndex % 3));
123           Вызывает variableAttributeIndices[lod].push_back(remapped)
129 Возвращает variableAttributeIndices
```

<a id="sym-90011"></a>

## rl4::copyJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsFactory.cpp, строка 132 · function

```
Matrix<std::uint16_t> rl4::copyJointIndices(const Configuration &,const dna::Reader * reader,MemoryResource * memRes)
```

AST · строки 132–142

```
135 Объявляет — Matrix<std::uint16_t> jointIndices{memRes};
136 Вызывает jointIndices.resize(reader->getLODCount())
137 Цикл — for (std::uint16_t lod = {}; lod < reader->getLODCount(); ++lod)
138   Объявляет — const auto indicesForLOD = reader->getJointIndicesForLOD(lod);
139   Вызывает jointIndices[lod].assign(indicesForLOD.begin(), indicesForLOD.end())
141 Возвращает jointIndices
```

<a id="sym-90012"></a>

## rl4::JointsFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsFactory.cpp, строка 144 · function

```
Joints::Pointer rl4::JointsFactory::create(const Configuration & config,RigMetadata * meta,const dna::Reader * reader,Controls * controls,MemoryResource * memRes)
```

AST · строки 144–174

```
149 Если (!config.loadJoints || (reader->getLODCount() == 0u) || (reader->getJointCount() == 0u))
150   Объявляет — auto evaluator = UniqueInstance<JointsNullEvaluator, JointsEvaluator>::with(memRes).create();
151   Возвращает UniqueInstance<Joints>::with(memRes).create(std::move(evaluator), meta, memRes)
154 Объявляет — JointBehaviorFilter filter{reader, memRes};
155 Вызывает filter.include(dna::TranslationRepresentation::Vector)
156 Вызывает filter.include(dna::RotationRepresentation::EulerAngles)
157 Вызывает filter.include(dna::RotationRepresentation::Quaternion)
158 Вызывает filter.include(dna::ScaleRepresentation::Vector)
160 Объявляет — auto builder = JointsBuilder::create(config, meta, memRes);
161 Вызывает builder->computeStorageRequirements(filter)
162 Вызывает builder->allocateStorage(filter)
163 Вызывает builder->fillStorage(filter)
164 Вызывает builder->registerControls(controls)
165 Объявляет — auto evaluator = builder->build();
166 Объявляет — auto neutralValues = copyNeutralValues(config, meta, reader, memRes);
167 Объявляет — auto variableAttributeIndices = copyVariableAttributeIndices(config, reader, memRes);
168 Объявляет — auto jointIndices = copyJointIndices(config, reader, memRes);
169 Возвращает UniqueInstance<Joints>::with(memRes).create(std::move(evaluator), std::move(neutralValues), std::move(variableAttributeIndices), std::move(jointIndices), filter.getJointGroupCount())
```

<a id="sym-90013"></a>

## rl4::JointsFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsFactory.cpp, строка 176 · function

```
Joints::Pointer rl4::JointsFactory::create(const Configuration & config,RigMetadata * meta,MemoryResource * memRes)
```

AST · строки 176–186

```
177 Если (!config.loadJoints || (meta->lodCount == 0u) || (meta->jointAttributeCount == 0u))
178   Объявляет — auto evaluator = UniqueInstance<JointsNullEvaluator, JointsEvaluator>::with(memRes).create();
179   Возвращает UniqueInstance<Joints>::with(memRes).create(std::move(evaluator), meta, memRes)
182 Объявляет — auto builder = JointsBuilder::create(config, meta, memRes);
183 Вызывает builder->computeStorageRequirements()
184 Объявляет — auto evaluator = builder->build();
185 Возвращает UniqueInstance<Joints>::with(memRes).create(std::move(evaluator), meta, memRes)
```

<a id="sym-90014"></a>

## rl4::JointsFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsFactory.h, строка 16 · prototype

```
Joints::Pointer rl4::JointsFactory::create(const Configuration & config,RigMetadata * meta,const dna::Reader * reader,Controls * controls,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90012)

<a id="sym-90015"></a>

## rl4::JointsFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsFactory.h, строка 17 · prototype

```
Joints::Pointer rl4::JointsFactory::create(const Configuration & config,RigMetadata * meta,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90013)

<a id="sym-90016"></a>

## rl4::JointsNullEvaluator::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsNullEvaluator.cpp, строка 7 · function

```
JointsOutputInstance::Pointer rl4::JointsNullEvaluator::createInstance(MemoryResource * instanceMemRes) const
```

AST · строки 7–9

```
8 Возвращает UniqueInstance<JointsNullOutputInstance, JointsOutputInstance>::with(instanceMemRes).create()
```

<a id="sym-90017"></a>

## rl4::JointsNullEvaluator::getJointDeltaValueCountForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsNullEvaluator.cpp, строка 11 · function

```
std::uint32_t rl4::JointsNullEvaluator::getJointDeltaValueCountForLOD(std::uint16_t) const
```

AST · строки 11–13

```
12 Возвращает {}
```

<a id="sym-90018"></a>

## rl4::JointsNullEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsNullEvaluator.cpp, строка 15 · function

```
void rl4::JointsNullEvaluator::calculate(ControlsInputInstance *,JointsOutputInstance *,std::uint16_t) const
```

AST · строки 15–18

```
17 Пустое тело функции.
```

<a id="sym-90019"></a>

## rl4::JointsNullEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsNullEvaluator.cpp, строка 20 · function

```
void rl4::JointsNullEvaluator::calculate(ControlsInputInstance *,JointsOutputInstance *,std::uint16_t,std::uint16_t) const
```

AST · строки 20–24

```
23 Пустое тело функции.
```

<a id="sym-90020"></a>

## rl4::JointsNullEvaluator::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsNullEvaluator.cpp, строка 26 · function

```
void rl4::JointsNullEvaluator::load(terse::BinaryInputArchive<BoundedIOStream> &)
```

AST · строки 26–27

```
26 Пустое тело функции.
```

<a id="sym-90021"></a>

## rl4::JointsNullEvaluator::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsNullEvaluator.cpp, строка 29 · function

```
void rl4::JointsNullEvaluator::save(terse::BinaryOutputArchive<BoundedIOStream> &)
```

AST · строки 29–30

```
29 Пустое тело функции.
```

<a id="sym-90022"></a>

## rl4::JointsNullEvaluator::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsNullEvaluator.h, строка 16 · prototype

```
JointsOutputInstance::Pointer rl4::JointsNullEvaluator::createInstance(MemoryResource * instanceMemRes) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90016)

<a id="sym-90023"></a>

## rl4::JointsNullEvaluator::getJointDeltaValueCountForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsNullEvaluator.h, строка 17 · prototype

```
std::uint32_t rl4::JointsNullEvaluator::getJointDeltaValueCountForLOD(std::uint16_t) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90017)

<a id="sym-90024"></a>

## rl4::JointsNullEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsNullEvaluator.h, строка 18 · prototype

```
void rl4::JointsNullEvaluator::calculate(ControlsInputInstance *,JointsOutputInstance *,std::uint16_t) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90018)

<a id="sym-90025"></a>

## rl4::JointsNullEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsNullEvaluator.h, строка 19 · prototype

```
void rl4::JointsNullEvaluator::calculate(ControlsInputInstance *,JointsOutputInstance *,std::uint16_t,std::uint16_t) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90019)

<a id="sym-90026"></a>

## rl4::JointsNullEvaluator::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsNullEvaluator.h, строка 23 · prototype

```
void rl4::JointsNullEvaluator::load(terse::BinaryInputArchive<BoundedIOStream> &)
```

[Разбор связанной реализации](symbols-0091.md#sym-90020)

<a id="sym-90027"></a>

## rl4::JointsNullEvaluator::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsNullEvaluator.h, строка 24 · prototype

```
void rl4::JointsNullEvaluator::save(terse::BinaryOutputArchive<BoundedIOStream> &)
```

[Разбор связанной реализации](symbols-0091.md#sym-90021)

<a id="sym-90028"></a>

## rl4::JointsNullOutputInstance::getOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsNullOutputInstance.cpp, строка 7 · function

```
ArrayView<float> rl4::JointsNullOutputInstance::getOutputBuffer()
```

AST · строки 7–9

```
8 Возвращает {}
```

<a id="sym-90029"></a>

## rl4::JointsNullOutputInstance::resetOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsNullOutputInstance.cpp, строка 11 · function

```
void rl4::JointsNullOutputInstance::resetOutputBuffer()
```

AST · строки 11–12

```
11 Пустое тело функции.
```

<a id="sym-90030"></a>

## rl4::JointsNullOutputInstance::getOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsNullOutputInstance.h, строка 11 · prototype

```
ArrayView<float> rl4::JointsNullOutputInstance::getOutputBuffer()
```

[Разбор связанной реализации](symbols-0091.md#sym-90028)

<a id="sym-90031"></a>

## rl4::JointsNullOutputInstance::resetOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsNullOutputInstance.h, строка 12 · prototype

```
void rl4::JointsNullOutputInstance::resetOutputBuffer()
```

[Разбор связанной реализации](symbols-0091.md#sym-90029)

<a id="sym-90032"></a>

## rl4::JointsOutputInstance::~JointsOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsOutputInstance.cpp, строка 7 · prototype

```
rl4::JointsOutputInstance::~JointsOutputInstance()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90033"></a>

## rl4::JointsOutputInstance::~JointsOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsOutputInstance.h, строка 24 · prototype

```
rl4::JointsOutputInstance::~JointsOutputInstance()
```

[Разбор связанной реализации](symbols-0091.md#sym-90032)

<a id="sym-90034"></a>

## rl4::JointsOutputInstance::getOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsOutputInstance.h, строка 27 · prototype

```
ArrayView<float> rl4::JointsOutputInstance::getOutputBuffer()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90035"></a>

## rl4::JointsOutputInstance::resetOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/JointsOutputInstance.h, строка 28 · prototype

```
void rl4::JointsOutputInstance::resetOutputBuffer()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90036"></a>

## rl4::CPUJointsBuilder::CPUJointsBuilder

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsBuilder.cpp, строка 17 · function

```
rl4::CPUJointsBuilder::CPUJointsBuilder(const Configuration & config_,RigMetadata * meta_,MemoryResource * memRes_)
```

AST · строки 17–34

```
17 Инициализирует — : memRes{memRes_}, config{config_}, meta{meta_}, bpcmBuilder{}, quaternionBuilder{}, twistSwingBuilder{}, mlBuilder{}, numAttrsPerJoint{}
27 Записывает в numAttrsPerJoint значение static_cast<std::uint16_t>(static_cast<std::uint8_t>(config.translationType) + static_cast<std::uint8_t>(config.rotationType) + static_cast<std::uint8_t>(config.scaleType))
30 Записывает в bpcmBuilder значение BPCMJointsBuilderFactory::create(config, meta, memRes)
31 Записывает в quaternionBuilder значение QuaternionJointsBuilderFactory::create(config, meta, memRes)
32 Записывает в twistSwingBuilder значение TwistSwingJointsBuilderFactory::create(config, meta, memRes)
33 Записывает в mlBuilder значение MLJointsBuilderFactory::create(config, meta, memRes)
```

<a id="sym-90037"></a>

## rl4::CPUJointsBuilder::computeStorageRequirements

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsBuilder.cpp, строка 36 · function

```
void rl4::CPUJointsBuilder::computeStorageRequirements()
```

AST · строки 36–41

```
37 Вызывает bpcmBuilder->computeStorageRequirements()
38 Вызывает quaternionBuilder->computeStorageRequirements()
39 Вызывает twistSwingBuilder->computeStorageRequirements()
40 Вызывает mlBuilder->computeStorageRequirements()
```

<a id="sym-90038"></a>

## rl4::CPUJointsBuilder::computeStorageRequirements

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsBuilder.cpp, строка 43 · function

```
void rl4::CPUJointsBuilder::computeStorageRequirements(const JointBehaviorFilter & source)
```

AST · строки 43–48

```
44 Вызывает bpcmBuilder->computeStorageRequirements(source.excluded(dna::RotationRepresentation::Quaternion))
45 Вызывает quaternionBuilder->computeStorageRequirements(source.only(dna::RotationRepresentation::Quaternion))
46 Вызывает twistSwingBuilder->computeStorageRequirements(source)
47 Вызывает mlBuilder->computeStorageRequirements(source)
```

<a id="sym-90039"></a>

## rl4::CPUJointsBuilder::allocateStorage

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsBuilder.cpp, строка 50 · function

```
void rl4::CPUJointsBuilder::allocateStorage(const JointBehaviorFilter & source)
```

AST · строки 50–55

```
51 Вызывает bpcmBuilder->allocateStorage(source.excluded(dna::RotationRepresentation::Quaternion))
52 Вызывает quaternionBuilder->allocateStorage(source.only(dna::RotationRepresentation::Quaternion))
53 Вызывает twistSwingBuilder->allocateStorage(source)
54 Вызывает mlBuilder->allocateStorage(source)
```

<a id="sym-90040"></a>

## rl4::CPUJointsBuilder::fillStorage

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsBuilder.cpp, строка 57 · function

```
void rl4::CPUJointsBuilder::fillStorage(const JointBehaviorFilter & source)
```

AST · строки 57–62

```
58 Вызывает bpcmBuilder->fillStorage(source.excluded(dna::RotationRepresentation::Quaternion))
59 Вызывает quaternionBuilder->fillStorage(source.only(dna::RotationRepresentation::Quaternion))
60 Вызывает twistSwingBuilder->fillStorage(source)
61 Вызывает mlBuilder->fillStorage(source)
```

<a id="sym-90041"></a>

## rl4::CPUJointsBuilder::registerControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsBuilder.cpp, строка 64 · function

```
void rl4::CPUJointsBuilder::registerControls(Controls * controls)
```

AST · строки 64–69

```
65 Вызывает bpcmBuilder->registerControls(controls)
66 Вызывает quaternionBuilder->registerControls(controls)
67 Вызывает twistSwingBuilder->registerControls(controls)
68 Вызывает mlBuilder->registerControls(controls)
```

<a id="sym-90042"></a>

## rl4::CPUJointsBuilder::build

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsBuilder.cpp, строка 71 · function

```
JointsEvaluator::Pointer rl4::CPUJointsBuilder::build()
```

AST · строки 71–90

```
72 Объявляет — const auto jointAttributeCount = meta->jointAttributeCount;
73 Объявляет — const auto translationType = config.translationType;
74 Объявляет — const auto rotationType = config.rotationType;
75 Объявляет — const auto scaleType = config.scaleType;
76 Объявляет — auto instanceFactory = [jointAttributeCount, translationType, rotationType, scaleType](MemoryResource* instanceMemRes) { return UniqueInstance<CPUJointsOutputInstance, JointsOutputInstance>::with(instanceMemRes) .create(jointAttributeCount, translationType, rotationType, scaleType, instanceMemRes); };
80 Объявляет — auto bpcmEvaluator = bpcmBuilder->build();
81 Объявляет — auto quaternionEvaluator = quaternionBuilder->build();
82 Объявляет — auto twistSwingEvaluator = twistSwingBuilder->build();
83 Объявляет — auto mlEvaluator = mlBuilder->build();
84 Объявляет — auto factory = UniqueInstance<CPUJointsEvaluator, JointsEvaluator>::with(memRes);
85 Возвращает factory.create(std::move(bpcmEvaluator), std::move(quaternionEvaluator), std::move(twistSwingEvaluator), std::move(mlEvaluator), instanceFactory)
```

<a id="sym-90043"></a>

## rl4::CPUJointsBuilder::build::__anonb3ca57570102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsBuilder.cpp, строка 76 · function

```
rl4::CPUJointsBuilder::build::__anonb3ca57570102(MemoryResource* instanceMemRes)
```

Лямбда AST · строки 76–79

```
76 Захват лямбды — [jointAttributeCount, translationType, rotationType, scaleType]
77 Возвращает UniqueInstance<CPUJointsOutputInstance, JointsOutputInstance>::with(instanceMemRes) .create(jointAttributeCount, translationType, rotationType, scaleType, instanceMemRes)
```

<a id="sym-90044"></a>

## rl4::CPUJointsBuilder::CPUJointsBuilder

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsBuilder.h, строка 19 · prototype

```
rl4::CPUJointsBuilder::CPUJointsBuilder(const Configuration & config_,RigMetadata * meta_,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0091.md#sym-90036)

<a id="sym-90045"></a>

## rl4::CPUJointsBuilder::computeStorageRequirements

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsBuilder.h, строка 20 · prototype

```
void rl4::CPUJointsBuilder::computeStorageRequirements()
```

[Разбор связанной реализации](symbols-0091.md#sym-90037)

<a id="sym-90046"></a>

## rl4::CPUJointsBuilder::computeStorageRequirements

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsBuilder.h, строка 21 · prototype

```
void rl4::CPUJointsBuilder::computeStorageRequirements(const JointBehaviorFilter & source)
```

[Разбор связанной реализации](symbols-0091.md#sym-90038)

<a id="sym-90047"></a>

## rl4::CPUJointsBuilder::allocateStorage

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsBuilder.h, строка 22 · prototype

```
void rl4::CPUJointsBuilder::allocateStorage(const JointBehaviorFilter & source)
```

[Разбор связанной реализации](symbols-0091.md#sym-90039)

<a id="sym-90048"></a>

## rl4::CPUJointsBuilder::fillStorage

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsBuilder.h, строка 23 · prototype

```
void rl4::CPUJointsBuilder::fillStorage(const JointBehaviorFilter & source)
```

[Разбор связанной реализации](symbols-0091.md#sym-90040)

<a id="sym-90049"></a>

## rl4::CPUJointsBuilder::registerControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsBuilder.h, строка 24 · prototype

```
void rl4::CPUJointsBuilder::registerControls(Controls * controls)
```

[Разбор связанной реализации](symbols-0091.md#sym-90041)

<a id="sym-90050"></a>

## rl4::CPUJointsBuilder::build

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsBuilder.h, строка 25 · prototype

```
JointsEvaluator::Pointer rl4::CPUJointsBuilder::build()
```

[Разбор связанной реализации](symbols-0091.md#sym-90042)

<a id="sym-90051"></a>

## rl4::CPUJointsEvaluator::CPUJointsEvaluator

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsEvaluator.cpp, строка 9 · function

```
rl4::CPUJointsEvaluator::CPUJointsEvaluator(JointsEvaluator::Pointer bpcmEvaluator_,JointsEvaluator::Pointer quaternionEvaluator_,JointsEvaluator::Pointer twistSwingEvaluator_,JointsEvaluator::Pointer mlEvaluator_,JointsOutputInstance::Factory instanceFactory_)
```

AST · строки 9–19

```
13 Инициализирует — : bpcmEvaluator{std::move(bpcmEvaluator_)}, quaternionEvaluator{std::move(quaternionEvaluator_)}, twistSwingEvaluator{std::move(twistSwingEvaluator_)}, mlEvaluator{std::move(mlEvaluator_)}, instanceFactory{instanceFactory_}
18 Пустое тело функции.
```

<a id="sym-90052"></a>

## rl4::CPUJointsEvaluator::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsEvaluator.cpp, строка 21 · function

```
JointsOutputInstance::Pointer rl4::CPUJointsEvaluator::createInstance(MemoryResource * instanceMemRes) const
```

Возвращает результат instanceFactory с аргументами instanceMemRes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–23

```
22 Возвращает instanceFactory(instanceMemRes)
```

<a id="sym-90053"></a>

## rl4::CPUJointsEvaluator::getJointDeltaValueCountForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsEvaluator.cpp, строка 25 · function

```
std::uint32_t rl4::CPUJointsEvaluator::getJointDeltaValueCountForLOD(std::uint16_t lod) const
```

AST · строки 25–29

```
26 Объявляет — const auto bpcmDeltaCount = bpcmEvaluator->getJointDeltaValueCountForLOD(lod);
27 Объявляет — const auto quaternionDeltaCount = quaternionEvaluator->getJointDeltaValueCountForLOD(lod);
28 Возвращает bpcmDeltaCount + quaternionDeltaCount
```

<a id="sym-90054"></a>

## rl4::CPUJointsEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsEvaluator.cpp, строка 31 · function

```
void rl4::CPUJointsEvaluator::calculate(ControlsInputInstance * inputs,JointsOutputInstance * outputs,std::uint16_t lod) const
```

AST · строки 31–37

```
32 Вызывает outputs->resetOutputBuffer()
33 Вызывает bpcmEvaluator->calculate(inputs, outputs, lod)
34 Вызывает quaternionEvaluator->calculate(inputs, outputs, lod)
35 Вызывает twistSwingEvaluator->calculate(inputs, outputs, lod)
36 Вызывает mlEvaluator->calculate(inputs, outputs, lod)
```

<a id="sym-90055"></a>

## rl4::CPUJointsEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsEvaluator.cpp, строка 39 · function

```
void rl4::CPUJointsEvaluator::calculate(ControlsInputInstance * inputs,JointsOutputInstance * outputs,std::uint16_t lod,std::uint16_t jointGroupIndex) const
```

AST · строки 39–46

```
43 Вызывает bpcmEvaluator->calculate(inputs, outputs, lod, jointGroupIndex)
44 Вызывает quaternionEvaluator->calculate(inputs, outputs, lod, jointGroupIndex)
```

<a id="sym-90056"></a>

## rl4::CPUJointsEvaluator::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsEvaluator.cpp, строка 48 · function

```
void rl4::CPUJointsEvaluator::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

AST · строки 48–53

```
49 Вызывает bpcmEvaluator->load(archive)
50 Вызывает quaternionEvaluator->load(archive)
51 Вызывает twistSwingEvaluator->load(archive)
52 Вызывает mlEvaluator->load(archive)
```

<a id="sym-90057"></a>

## rl4::CPUJointsEvaluator::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsEvaluator.cpp, строка 55 · function

```
void rl4::CPUJointsEvaluator::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

AST · строки 55–60

```
56 Вызывает bpcmEvaluator->save(archive)
57 Вызывает quaternionEvaluator->save(archive)
58 Вызывает twistSwingEvaluator->save(archive)
59 Вызывает mlEvaluator->save(archive)
```

<a id="sym-90058"></a>

## rl4::CPUJointsEvaluator::CPUJointsEvaluator

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsEvaluator.h, строка 20 · prototype

```
rl4::CPUJointsEvaluator::CPUJointsEvaluator(JointsEvaluator::Pointer bpcmEvaluator_,JointsEvaluator::Pointer quaternionEvaluator_,JointsEvaluator::Pointer twistSwingEvaluator_,JointsEvaluator::Pointer mlEvaluator_,JointsOutputInstance::Factory instanceFactory_)
```

[Разбор связанной реализации](symbols-0091.md#sym-90051)

<a id="sym-90059"></a>

## rl4::CPUJointsEvaluator::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsEvaluator.h, строка 25 · prototype

```
JointsOutputInstance::Pointer rl4::CPUJointsEvaluator::createInstance(MemoryResource * instanceMemRes) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90052)

<a id="sym-90060"></a>

## rl4::CPUJointsEvaluator::getJointDeltaValueCountForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsEvaluator.h, строка 26 · prototype

```
std::uint32_t rl4::CPUJointsEvaluator::getJointDeltaValueCountForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90053)

<a id="sym-90061"></a>

## rl4::CPUJointsEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsEvaluator.h, строка 27 · prototype

```
void rl4::CPUJointsEvaluator::calculate(ControlsInputInstance * inputs,JointsOutputInstance * outputs,std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90054)

<a id="sym-90062"></a>

## rl4::CPUJointsEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsEvaluator.h, строка 28 · prototype

```
void rl4::CPUJointsEvaluator::calculate(ControlsInputInstance * inputs,JointsOutputInstance * outputs,std::uint16_t lod,std::uint16_t jointGroupIndex) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90055)

<a id="sym-90063"></a>

## rl4::CPUJointsEvaluator::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsEvaluator.h, строка 32 · prototype

```
void rl4::CPUJointsEvaluator::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

[Разбор связанной реализации](symbols-0091.md#sym-90056)

<a id="sym-90064"></a>

## rl4::CPUJointsEvaluator::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsEvaluator.h, строка 33 · prototype

```
void rl4::CPUJointsEvaluator::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

[Разбор связанной реализации](symbols-0091.md#sym-90057)

<a id="sym-90065"></a>

## rl4::CPUJointsOutputInstance::CPUJointsOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsOutputInstance.cpp, строка 20 · function

```
rl4::CPUJointsOutputInstance::CPUJointsOutputInstance(std::uint16_t jointAttributeCount,TranslationType translationType,RotationType rotationType,ScaleType scaleType,MemoryResource * memRes)
```

AST · строки 20–44

```
24 Инициализирует — : outputBuffer{jointAttributeCount, {}, memRes}
27 Если (rotationType == RotationType::Quaternions)
28   Объявляет — const auto numAttrsPerJoint = static_cast<std::size_t>(static_cast<std::uint8_t>(translationType) + static_cast<std::uint8_t>(rotationType) + static_cast<std::uint8_t>(scaleType));
31   Записывает в resetBuffer значение [numAttrsPerJoint, translationType](ArrayView<float> buffer) { // For quaternions, set the w component to 1.0, so the empty buffer will contain identity quaternions const auto qwOffset = static_cast<std::size_t>(static_cast<std::uint8_t>(translationType) + 3u); std::fill(buffer.begin(), buffer.end(), 0.0f); for (std::size_t i = qwOffset; i < buffer.size(); i += numAttrsPerJoint) { buffer[i] = 1.0f; } }
39 Иначе
40   Записывает в resetBuffer значение [](ArrayView<float> buffer) { std::fill(buffer.begin(), buffer.end(), 0.0f); }
43 Вызывает resetBuffer(outputBuffer)
```

<a id="sym-90066"></a>

## rl4::CPUJointsOutputInstance::CPUJointsOutputInstance::__anon734367360102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsOutputInstance.cpp, строка 31 · function

```
rl4::CPUJointsOutputInstance::CPUJointsOutputInstance::__anon734367360102(ArrayView<float> buffer)
```

Лямбда AST · строки 31–38

```
31 Захват лямбды — [numAttrsPerJoint, translationType]
33 Объявляет — const auto qwOffset = static_cast<std::size_t>(static_cast<std::uint8_t>(translationType) + 3u);
34 Вызывает std::fill(buffer.begin(), buffer.end(), 0.0f)
35 Цикл — for (std::size_t i = qwOffset; i < buffer.size(); i += numAttrsPerJoint)
36   Записывает в buffer[i] значение 1.0f
```

<a id="sym-90067"></a>

## rl4::CPUJointsOutputInstance::CPUJointsOutputInstance::__anon734367360202

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsOutputInstance.cpp, строка 40 · function

```
rl4::CPUJointsOutputInstance::CPUJointsOutputInstance::__anon734367360202(ArrayView<float> buffer)
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — []
40 Вызывает std::fill(buffer.begin(), buffer.end(), 0.0f)
```

<a id="sym-90068"></a>

## rl4::CPUJointsOutputInstance::getOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsOutputInstance.cpp, строка 46 · function

```
ArrayView<float> rl4::CPUJointsOutputInstance::getOutputBuffer()
```

AST · строки 46–48

```
47 Возвращает outputBuffer
```

<a id="sym-90069"></a>

## rl4::CPUJointsOutputInstance::resetOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsOutputInstance.cpp, строка 50 · function

```
void rl4::CPUJointsOutputInstance::resetOutputBuffer()
```

Передаёт управление resetBuffer с аргументами outputBuffer. Сам вызов записан как отдельная инструкция.

AST · строки 50–52

```
51 Вызывает resetBuffer(outputBuffer)
```

<a id="sym-90070"></a>

## rl4::CPUJointsOutputInstance::CPUJointsOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsOutputInstance.h, строка 23 · prototype

```
rl4::CPUJointsOutputInstance::CPUJointsOutputInstance(std::uint16_t jointAttributeCount,TranslationType translationType,RotationType rotationType,ScaleType scaleType,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90065)

<a id="sym-90071"></a>

## rl4::CPUJointsOutputInstance::getOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsOutputInstance.h, строка 28 · prototype

```
ArrayView<float> rl4::CPUJointsOutputInstance::getOutputBuffer()
```

[Разбор связанной реализации](symbols-0091.md#sym-90068)

<a id="sym-90072"></a>

## rl4::CPUJointsOutputInstance::resetOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/CPUJointsOutputInstance.h, строка 29 · prototype

```
void rl4::CPUJointsOutputInstance::resetOutputBuffer()
```

[Разбор связанной реализации](symbols-0091.md#sym-90069)

<a id="sym-90073"></a>

## rl4::bpcm::JointGroupLinearCalculationStrategy::~JointGroupLinearCalculationStrategy

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMCalculationStrategy.cpp, строка 9 · prototype

```
rl4::bpcm::JointGroupLinearCalculationStrategy::~JointGroupLinearCalculationStrategy()
```

Явное объявление · строки 9–9

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90074"></a>

## rl4::bpcm::processBlocks8x1

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMCalculationStrategy.h, строка 46 · function

```
FORCE_INLINE void rl4::bpcm::processBlocks8x1(const std::uint16_t * inputIndicesEndAlignedTo4,const std::uint16_t * inputIndicesEnd,ConstArrayView<float> inputs,const T * values,TFVec & sum1,TFVec & sum2)
```

AST · строки 46–60

```
52 Цикл — for (const std::uint16_t* inputIndices = inputIndicesEndAlignedTo4; inputIndices < inputIndicesEnd; ++inputIndices, values += (2ul * TFVec::size()))
54   Объявляет — const TFVec inputVec{inputs[*inputIndices]};
55   Объявляет — const TFVec blk1 = TFVec::fromAlignedSource(values);
56   Объявляет — const TFVec blk2 = TFVec::fromAlignedSource(values + TFVec::size());
57   Обновляет sum1 операцией += с (blk1 * inputVec)
58   Обновляет sum2 операцией += с (blk2 * inputVec)
```

<a id="sym-90075"></a>

## rl4::bpcm::processBlocks8x4

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMCalculationStrategy.h, строка 88 · function

```
FORCE_INLINE void rl4::bpcm::processBlocks8x4(const std::uint16_t * inputIndicesStart,const std::uint16_t * inputIndicesEndAlignedTo4,const std::uint16_t * inputIndicesEnd,ConstArrayView<float> inputs,const T * values,float * outbuf)
```

AST · строки 88–137

```
94 Объявляет — TFVec sum1{};
95 Объявляет — TFVec sum2{};
96 Объявляет — TFVec sum3{};
97 Объявляет — TFVec sum4{};
98 Объявляет — TFVec sum5{};
99 Объявляет — TFVec sum6{};
100 Объявляет — TFVec sum7{};
101 Объявляет — TFVec sum8{};
102 Цикл — for (const std::uint16_t* inputIndices = inputIndicesStart; inputIndices < inputIndicesEndAlignedTo4; inputIndices += 4ul, values += (8ul * TFVec::size()))
104   Объявляет — const TFVec inputVec1{inputs[inputIndices[0]]};
105   Объявляет — const TFVec inputVec2{inputs[inputIndices[1]]};
106   Объявляет — const TFVec inputVec3{inputs[inputIndices[2]]};
107   Объявляет — const TFVec inputVec4{inputs[inputIndices[3]]};
108   Объявляет — const TFVec blk1 = TFVec::fromAlignedSource(values);
109   Объявляет — const TFVec blk2 = TFVec::fromAlignedSource(values + TFVec::size());
110   Объявляет — const TFVec blk3 = TFVec::fromAlignedSource(values + TFVec::size() * 2);
111   Объявляет — const TFVec blk4 = TFVec::fromAlignedSource(values + TFVec::size() * 3);
112   Объявляет — const TFVec blk5 = TFVec::fromAlignedSource(values + TFVec::size() * 4);
113   Объявляет — const TFVec blk6 = TFVec::fromAlignedSource(values + TFVec::size() * 5);
114   Объявляет — const TFVec blk7 = TFVec::fromAlignedSource(values + TFVec::size() * 6);
115   Объявляет — const TFVec blk8 = TFVec::fromAlignedSource(values + TFVec::size() * 7);
116   Обновляет sum1 операцией += с (blk1 * inputVec1)
117   Обновляет sum2 операцией += с (blk2 * inputVec1)
118   Обновляет sum3 операцией += с (blk3 * inputVec2)
119   Обновляет sum4 операцией += с (blk4 * inputVec2)
120   Обновляет sum5 операцией += с (blk5 * inputVec3)
121   Обновляет sum6 операцией += с (blk6 * inputVec3)
122   Обновляет sum7 операцией += с (blk7 * inputVec4)
123   Обновляет sum8 операцией += с (blk8 * inputVec4)
126 Вызывает processBlocks8x1(inputIndicesEndAlignedTo4, inputIndicesEnd, inputs, values, sum1, sum2)
128 Обновляет sum1 операцией += с sum3
129 Обновляет sum2 операцией += с sum4
130 Обновляет sum5 операцией += с sum7
131 Обновляет sum6 операцией += с sum8
132 Обновляет sum1 операцией += с sum5
133 Обновляет sum2 операцией += с sum6
135 Вызывает sum1.alignedStore(outbuf)
136 Вызывает sum2.alignedStore(outbuf + TFVec::size())
```

<a id="sym-90076"></a>

## rl4::bpcm::processBlocks4x1

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMCalculationStrategy.h, строка 166 · function

```
FORCE_INLINE void rl4::bpcm::processBlocks4x1(const std::uint16_t * inputIndicesEndAlignedTo8,const std::uint16_t * inputIndicesEnd,ConstArrayView<float> inputs,const T * values,TFVec & sum1)
```

AST · строки 166–177

```
171 Цикл — for (const std::uint16_t* inputIndices = inputIndicesEndAlignedTo8; inputIndices < inputIndicesEnd; ++inputIndices, values += TFVec::size())
173   Объявляет — const TFVec inputVec{inputs[*inputIndices]};
174   Объявляет — const TFVec blk = TFVec::fromAlignedSource(values);
175   Обновляет sum1 операцией += с (blk * inputVec)
```

<a id="sym-90077"></a>

## rl4::bpcm::processBlocks4x8

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMCalculationStrategy.h, строка 208 · function

```
FORCE_INLINE void rl4::bpcm::processBlocks4x8(const std::uint16_t * inputIndicesStart,const std::uint16_t * inputIndicesEndAlignedTo8,const std::uint16_t * inputIndicesEnd,ConstArrayView<float> inputs,const T * values,float * outbuf)
```

AST · строки 208–261

```
214 Объявляет — TFVec sum1{};
215 Объявляет — TFVec sum2{};
216 Объявляет — TFVec sum3{};
217 Объявляет — TFVec sum4{};
218 Объявляет — TFVec sum5{};
219 Объявляет — TFVec sum6{};
220 Объявляет — TFVec sum7{};
221 Объявляет — TFVec sum8{};
222 Цикл — for (const std::uint16_t* inputIndices = inputIndicesStart; inputIndices < inputIndicesEndAlignedTo8; inputIndices += 8ul, values += (TFVec::size() * 8ul))
224   Объявляет — const TFVec inputVec1{inputs[inputIndices[0]]};
225   Объявляет — const TFVec inputVec2{inputs[inputIndices[1]]};
226   Объявляет — const TFVec inputVec3{inputs[inputIndices[2]]};
227   Объявляет — const TFVec inputVec4{inputs[inputIndices[3]]};
228   Объявляет — const TFVec inputVec5{inputs[inputIndices[4]]};
229   Объявляет — const TFVec inputVec6{inputs[inputIndices[5]]};
230   Объявляет — const TFVec inputVec7{inputs[inputIndices[6]]};
231   Объявляет — const TFVec inputVec8{inputs[inputIndices[7]]};
232   Объявляет — const TFVec blk1 = TFVec::fromAlignedSource(values);
233   Объявляет — const TFVec blk2 = TFVec::fromAlignedSource(values + TFVec::size());
234   Объявляет — const TFVec blk3 = TFVec::fromAlignedSource(values + TFVec::size() * 2);
235   Объявляет — const TFVec blk4 = TFVec::fromAlignedSource(values + TFVec::size() * 3);
236   Объявляет — const TFVec blk5 = TFVec::fromAlignedSource(values + TFVec::size() * 4);
237   Объявляет — const TFVec blk6 = TFVec::fromAlignedSource(values + TFVec::size() * 5);
238   Объявляет — const TFVec blk7 = TFVec::fromAlignedSource(values + TFVec::size() * 6);
239   Объявляет — const TFVec blk8 = TFVec::fromAlignedSource(values + TFVec::size() * 7);
240   Обновляет sum1 операцией += с (blk1 * inputVec1)
241   Обновляет sum2 операцией += с (blk2 * inputVec2)
242   Обновляет sum3 операцией += с (blk3 * inputVec3)
243   Обновляет sum4 операцией += с (blk4 * inputVec4)
244   Обновляет sum5 операцией += с (blk5 * inputVec5)
245   Обновляет sum6 операцией += с (blk6 * inputVec6)
246   Обновляет sum7 операцией += с (blk7 * inputVec7)
247   Обновляет sum8 операцией += с (blk8 * inputVec8)
250 Вызывает processBlocks4x1(inputIndicesEndAlignedTo8, inputIndicesEnd, inputs, values, sum1)
252 Обновляет sum1 операцией += с sum2
253 Обновляет sum3 операцией += с sum4
254 Обновляет sum5 операцией += с sum6
255 Обновляет sum7 операцией += с sum8
256 Обновляет sum1 операцией += с sum3
257 Обновляет sum5 операцией += с sum7
258 Обновляет sum1 операцией += с sum5
260 Вызывает sum1.alignedStore(outbuf)
```

<a id="sym-90078"></a>

## rl4::bpcm::processJointGroupBlock4

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMCalculationStrategy.h, строка 267 · function

```
FORCE_INLINE void rl4::bpcm::processJointGroupBlock4(const JointGroupView & jointGroup,ConstArrayView<float> inputs,ArrayView<float> outputs,std::uint16_t lod)
```

AST · строки 267–331

```
271 Объявляет — const T* values = static_cast<const T*>(jointGroup.values);
272 Объявляет — const LODRegion& lodRegion = jointGroup.lods[lod];
273 Объявляет — const std::uint16_t* const inputIndices = jointGroup.inputIndices;
274 Объявляет — const std::uint16_t* const inputIndicesEnd = inputIndices + lodRegion.inputLODs.size;
275 Объявляет — const std::uint16_t* const inputIndicesEndAlignedTo4 = inputIndices + lodRegion.inputLODs.sizeAlignedTo4;
276 Объявляет — const std::uint16_t* const inputIndicesEndAlignedTo8 = inputIndices + lodRegion.inputLODs.sizeAlignedTo8;
277 Объявляет — const std::uint16_t* outputIndices = jointGroup.outputIndices;
278 Объявляет — const std::uint16_t* const outputIndicesEnd = outputIndices + lodRegion.outputLODs.size;
279 Объявляет — const std::uint16_t* const outputIndicesEndPaddedToLastFullBlock = outputIndices + lodRegion.outputLODs.sizePaddedToLastFullBlock;
281 Объявляет — const std::uint16_t* const outputIndicesEndPaddedToSecondLastFullBlock = outputIndices + lodRegion.outputLODs.sizePaddedToSecondLastFullBlock;
283 Объявляет — constexpr std::size_t halfBlockHeight = TFVec::size();
284 Объявляет — constexpr std::size_t fullBlockHeight = 2ul * TFVec::size();
285 Объявляет — const std::size_t halfBlockSize = jointGroup.colCount * halfBlockHeight;
286 Объявляет — const std::size_t fullBlockSize = jointGroup.colCount * fullBlockHeight;
288 Цикл — for (; outputIndices < outputIndicesEndPaddedToSecondLastFullBlock; outputIndices += fullBlockHeight, values += fullBlockSize)
290   Объявляет — alignas(TFVec::alignment()) float outbuf[fullBlockHeight];
291   Вызывает processBlocks8x4<TFVec>(inputIndices, inputIndicesEndAlignedTo4, inputIndicesEnd, inputs, values, static_cast<float*>(outbuf))
297   Цикл — for (std::size_t i = 0ul; i < fullBlockHeight; ++i)
298     Записывает в outputs[outputIndices[i]] значение outbuf[i]
303 Цикл — for (; outputIndices < outputIndicesEndPaddedToLastFullBlock; outputIndices += fullBlockHeight, values += fullBlockSize)
304   Объявляет — alignas(TFVec::alignment()) float outbuf[fullBlockHeight];
305   Вызывает processBlocks8x4<TFVec>(inputIndices, inputIndicesEndAlignedTo4, inputIndicesEnd, inputs, values, static_cast<float*>(outbuf))
312   Цикл — for (std::size_t i = 0ul; i < (lodRegion.outputLODs.size % fullBlockHeight); ++i)
313     Записывает в outputs[outputIndices[i]] значение outbuf[i]
317 Цикл — for (; outputIndices < outputIndicesEnd; outputIndices += halfBlockHeight, values += halfBlockSize)
318   Объявляет — alignas(TFVec::alignment()) float outbuf[halfBlockHeight];
319   Вызывает processBlocks4x8<TFVec>(inputIndices, inputIndicesEndAlignedTo8, inputIndicesEnd, inputs, values, static_cast<float*>(outbuf))
326   Объявляет — auto maskOffStart = static_cast<std::size_t>(outputIndicesEnd - outputIndices);
327   Цикл — for (std::size_t i = 0; i < maskOffStart; ++i)
328     Записывает в outputs[outputIndices[i]] значение outbuf[i]
```

<a id="sym-90079"></a>

## rl4::bpcm::JointGroupLinearCalculationStrategy::~JointGroupLinearCalculationStrategy

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMCalculationStrategy.h, строка 334 · prototype

```
rl4::bpcm::JointGroupLinearCalculationStrategy::~JointGroupLinearCalculationStrategy()
```

[Разбор связанной реализации](symbols-0091.md#sym-90073)

<a id="sym-90080"></a>

## rl4::bpcm::JointGroupLinearCalculationStrategy::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMCalculationStrategy.h, строка 336 · prototype

```
void rl4::bpcm::JointGroupLinearCalculationStrategy::calculate(const JointGroupView & jointGroup,ConstArrayView<float> inputs,ArrayView<float> outputs,std::uint16_t lod) const
```

Явное объявление · строки 336–336

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90081"></a>

## rl4::bpcm::VectorizedJointGroupLinearCalculationStrategy::VectorizedJointGroupLinearCalculationStrategy

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMCalculationStrategy.h, строка 346 · function

```
rl4::bpcm::VectorizedJointGroupLinearCalculationStrategy::VectorizedJointGroupLinearCalculationStrategy(TRotationAdapter && rotationAdapter_)
```

AST · строки 346–348

```
346 Инициализирует — : rotationAdapter{std::move(rotationAdapter_)}
347 Пустое тело функции.
```

<a id="sym-90082"></a>

## rl4::bpcm::VectorizedJointGroupLinearCalculationStrategy::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMCalculationStrategy.h, строка 350 · function

```
void rl4::bpcm::VectorizedJointGroupLinearCalculationStrategy::calculate(const JointGroupView & jointGroup,ConstArrayView<float> inputs,ArrayView<float> outputs,std::uint16_t lod) const
```

AST · строки 350–356

```
354 Вызывает processJointGroupBlock4<TFVec, T>(jointGroup, inputs, outputs, lod)
355 Вызывает rotationAdapter.forward(jointGroup, outputs, lod)
```

<a id="sym-90083"></a>

## rl4::bpcm::BlockHeight

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.cpp, строка 44 · function

```
std::uint32_t rl4::bpcm::BlockHeight()
```

AST · строки 44–46

```
45 Возвращает static_cast<std::uint32_t>(TFVec::size() * 2ul)
```

<a id="sym-90084"></a>

## rl4::bpcm::PadTo

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.cpp, строка 49 · function

```
std::uint32_t rl4::bpcm::PadTo()
```

AST · строки 49–51

```
50 Возвращает static_cast<std::uint32_t>(TFVec::size())
```

<a id="sym-90085"></a>

## rl4::bpcm::Stride

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.cpp, строка 54 · function

```
std::uint32_t rl4::bpcm::Stride()
```

AST · строки 54–56

```
55 Возвращает 1u
```

<a id="sym-90086"></a>

## rl4::bpcm::remapOutputIndicesForQuaternions

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.cpp, строка 59 · function

```
void rl4::bpcm::remapOutputIndicesForQuaternions(TIterator begin,TIterator end)
```

AST · строки 59–69

```
60 Цикл — for (auto it = begin; it != end; ++it)
61   Объявляет — const auto absAttrIndex = *it;
62   Объявляет — const auto jointIndex = static_cast<std::uint16_t>(absAttrIndex / 9u);
63   Объявляет — const auto relAttrIndex = static_cast<std::uint16_t>(absAttrIndex % 9u);
64   Объявляет — const auto newAttrBase = static_cast<std::uint16_t>(jointIndex * 10u);
66   Объявляет — const auto newRelAttrIndex = (relAttrIndex < 6u ? relAttrIndex : static_cast<std::uint16_t>(relAttrIndex + 1u));
67   Записывает в *it значение static_cast<std::uint16_t>(newAttrBase + newRelAttrIndex)
```

<a id="sym-90087"></a>

## rl4::bpcm::DetectVectorizationParameters::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.cpp, строка 80 · function

```
VectorizationParameters rl4::bpcm::DetectVectorizationParameters::operator ()()
```

AST · строки 80–87

```
81 Операция — using TFVec = TBPCMVec<TF256, TF128>;
82 Объявляет — VectorizationParameters params = {};
83 Записывает в params.blockHeight значение BlockHeight<TFVec>()
84 Записывает в params.padTo значение PadTo<TFVec>()
85 Записывает в params.stride значение Stride<TFVec>()
86 Возвращает params
```

<a id="sym-90088"></a>

## rl4::bpcm::MatrixOptimizer::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.cpp, строка 93 · function

```
std::uint32_t rl4::bpcm::MatrixOptimizer::operator ()(ConstArrayView<float> src,Extent srcDims,Extent dstDims,FloatArray & dst,std::uint32_t offset)
```

AST · строки 93–98

```
94 Вызывает dst.resize<T>(dst.size<T>() + dstDims.size())
95 Операция — using TFVec = TBPCMVec<TF256, TF128>;
96 Операция — using BPCMOptimizer = bpcm::Optimizer<TFVec, BlockHeight<TFVec>(), PadTo<TFVec>(), Stride<TFVec>()>;
97 Возвращает BPCMOptimizer::optimize(dst.data<T>() + offset, src.data(), srcDims)
```

<a id="sym-90089"></a>

## rl4::bpcm::JointGroupLinearStrategyFactory::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.cpp, строка 105 · function

```
BasePointer rl4::bpcm::JointGroupLinearStrategyFactory::operator ()(RotationType rotationType,tdm::rot_seq rotationSequence,const tdm::rot_sign & rotationSigns,dna::RotationUnit rotationUnit,MemoryResource * memRes)
```

AST · строки 105–216

```
111 Операция — using TFVec = TBPCMVec<TF256, TF128>;
113 Если (rotationType == RotationType::EulerAngles)
114   Операция — using CalculationStrategy = VectorizedJointGroupLinearCalculationStrategy<T, TFVec, NoopAdapter>;
115   Возвращает UniqueInstance<CalculationStrategy, JointGroupLinearCalculationStrategy>::with(memRes).create( NoopAdapter{rotationSigns})
119 Ветка препроцессора — #ifdef RL_BUILD_WITH_XYZ_ROTATION_ORDER
120   Если (rotationSequence == tdm::rot_seq::xyz)
121     Если (rotationUnit == dna::RotationUnit::degrees)
122       Операция — using E2Q = EulerAnglesToQuaternions<tdm::fdeg, tdm::rot_seq::xyz>;
123       Операция — using CalculationStrategy = VectorizedJointGroupLinearCalculationStrategy<T, TFVec, E2Q>;
124       Возвращает UniqueInstance<CalculationStrategy, JointGroupLinearCalculationStrategy>::with(memRes).create( E2Q{rotationSigns})
126     Иначе
127       Операция — using E2Q = EulerAnglesToQuaternions<tdm::frad, tdm::rot_seq::xyz>;
128       Операция — using CalculationStrategy = VectorizedJointGroupLinearCalculationStrategy<T, TFVec, E2Q>;
129       Возвращает UniqueInstance<CalculationStrategy, JointGroupLinearCalculationStrategy>::with(memRes).create( E2Q{rotationSigns})
135 Ветка препроцессора — #ifdef RL_BUILD_WITH_XZY_ROTATION_ORDER
136   Если (rotationSequence == tdm::rot_seq::xzy)
137     Если (rotationUnit == dna::RotationUnit::degrees)
138       Операция — using E2Q = EulerAnglesToQuaternions<tdm::fdeg, tdm::rot_seq::xzy>;
139       Операция — using CalculationStrategy = VectorizedJointGroupLinearCalculationStrategy<T, TFVec, E2Q>;
140       Возвращает UniqueInstance<CalculationStrategy, JointGroupLinearCalculationStrategy>::with(memRes).create( E2Q{rotationSigns})
142     Иначе
143       Операция — using E2Q = EulerAnglesToQuaternions<tdm::frad, tdm::rot_seq::xzy>;
144       Операция — using CalculationStrategy = VectorizedJointGroupLinearCalculationStrategy<T, TFVec, E2Q>;
145       Возвращает UniqueInstance<CalculationStrategy, JointGroupLinearCalculationStrategy>::with(memRes).create( E2Q{rotationSigns})
151 Ветка препроцессора — #ifdef RL_BUILD_WITH_YXZ_ROTATION_ORDER
152   Если (rotationSequence == tdm::rot_seq::yxz)
153     Если (rotationUnit == dna::RotationUnit::degrees)
154       Операция — using E2Q = EulerAnglesToQuaternions<tdm::fdeg, tdm::rot_seq::yxz>;
155       Операция — using CalculationStrategy = VectorizedJointGroupLinearCalculationStrategy<T, TFVec, E2Q>;
156       Возвращает UniqueInstance<CalculationStrategy, JointGroupLinearCalculationStrategy>::with(memRes).create( E2Q{rotationSigns})
158     Иначе
159       Операция — using E2Q = EulerAnglesToQuaternions<tdm::frad, tdm::rot_seq::yxz>;
160       Операция — using CalculationStrategy = VectorizedJointGroupLinearCalculationStrategy<T, TFVec, E2Q>;
161       Возвращает UniqueInstance<CalculationStrategy, JointGroupLinearCalculationStrategy>::with(memRes).create( E2Q{rotationSigns})
167 Ветка препроцессора — #ifdef RL_BUILD_WITH_YZX_ROTATION_ORDER
168   Если (rotationSequence == tdm::rot_seq::yzx)
169     Если (rotationUnit == dna::RotationUnit::degrees)
170       Операция — using E2Q = EulerAnglesToQuaternions<tdm::fdeg, tdm::rot_seq::yzx>;
171       Операция — using CalculationStrategy = VectorizedJointGroupLinearCalculationStrategy<T, TFVec, E2Q>;
172       Возвращает UniqueInstance<CalculationStrategy, JointGroupLinearCalculationStrategy>::with(memRes).create( E2Q{rotationSigns})
174     Иначе
175       Операция — using E2Q = EulerAnglesToQuaternions<tdm::frad, tdm::rot_seq::yzx>;
176       Операция — using CalculationStrategy = VectorizedJointGroupLinearCalculationStrategy<T, TFVec, E2Q>;
177       Возвращает UniqueInstance<CalculationStrategy, JointGroupLinearCalculationStrategy>::with(memRes).create( E2Q{rotationSigns})
183 Ветка препроцессора — #ifdef RL_BUILD_WITH_ZXY_ROTATION_ORDER
184   Если (rotationSequence == tdm::rot_seq::zxy)
185     Если (rotationUnit == dna::RotationUnit::degrees)
186       Операция — using E2Q = EulerAnglesToQuaternions<tdm::fdeg, tdm::rot_seq::zxy>;
187       Операция — using CalculationStrategy = VectorizedJointGroupLinearCalculationStrategy<T, TFVec, E2Q>;
188       Возвращает UniqueInstance<CalculationStrategy, JointGroupLinearCalculationStrategy>::with(memRes).create( E2Q{rotationSigns})
190     Иначе
191       Операция — using E2Q = EulerAnglesToQuaternions<tdm::frad, tdm::rot_seq::zxy>;
192       Операция — using CalculationStrategy = VectorizedJointGroupLinearCalculationStrategy<T, TFVec, E2Q>;
193       Возвращает UniqueInstance<CalculationStrategy, JointGroupLinearCalculationStrategy>::with(memRes).create( E2Q{rotationSigns})
199 Ветка препроцессора — #ifdef RL_BUILD_WITH_ZYX_ROTATION_ORDER
200   Если (rotationSequence == tdm::rot_seq::zyx)
201     Если (rotationUnit == dna::RotationUnit::degrees)
202       Операция — using E2Q = EulerAnglesToQuaternions<tdm::fdeg, tdm::rot_seq::zyx>;
203       Операция — using CalculationStrategy = VectorizedJointGroupLinearCalculationStrategy<T, TFVec, E2Q>;
204       Возвращает UniqueInstance<CalculationStrategy, JointGroupLinearCalculationStrategy>::with(memRes).create( E2Q{rotationSigns})
206     Иначе
207       Операция — using E2Q = EulerAnglesToQuaternions<tdm::frad, tdm::rot_seq::zyx>;
208       Операция — using CalculationStrategy = VectorizedJointGroupLinearCalculationStrategy<T, TFVec, E2Q>;
209       Возвращает UniqueInstance<CalculationStrategy, JointGroupLinearCalculationStrategy>::with(memRes).create( E2Q{rotationSigns})
215 Возвращает nullptr
```

<a id="sym-90090"></a>

## rl4::bpcm::BPCMJointsBuilder::BPCMJointsBuilder

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.cpp, строка 219 · function

```
rl4::bpcm::BPCMJointsBuilder::BPCMJointsBuilder(const Configuration & config_,RigMetadata * meta_,MemoryResource * memRes_)
```

AST · строки 219–226

```
219 Инициализирует — : config{config_}, meta{meta_}, memRes{memRes_}, storage{memRes}, rotationUnit{}, lodCount{}
225 Пустое тело функции.
```

<a id="sym-90091"></a>

## rl4::bpcm::BPCMJointsBuilder::computeStorageRequirements

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.cpp, строка 228 · function

```
void rl4::bpcm::BPCMJointsBuilder::computeStorageRequirements()
```

AST · строки 228–229

```
228 Пустое тело функции.
```

<a id="sym-90092"></a>

## rl4::bpcm::BPCMJointsBuilder::computeStorageRequirements

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.cpp, строка 231 · function

```
void rl4::bpcm::BPCMJointsBuilder::computeStorageRequirements(const JointBehaviorFilter &)
```

AST · строки 231–232

```
231 Пустое тело функции.
```

<a id="sym-90093"></a>

## rl4::bpcm::BPCMJointsBuilder::allocateStorage

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.cpp, строка 234 · function

```
void rl4::bpcm::BPCMJointsBuilder::allocateStorage(const JointBehaviorFilter & source)
```

AST · строки 234–241

```
235 Записывает в lodCount значение source.getLODCount()
236 Вызывает storage.jointGroups.resize(source.getJointGroupCount())
237 Вызывает storage.lodRegions.resize(storage.jointGroups.size() * static_cast<std::size_t>(lodCount))
238 Если (config.rotationType == RotationType::Quaternions)
239   Вызывает storage.outputRotationLODs.resize(storage.lodRegions.size())
```

<a id="sym-90094"></a>

## rl4::bpcm::BPCMJointsBuilder::fillStorage

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.cpp, строка 243 · function

```
void rl4::bpcm::BPCMJointsBuilder::fillStorage(const JointBehaviorFilter & source)
```

AST · строки 243–321

```
244 Записывает в rotationUnit значение source.getRotationUnit()
246 Объявляет — Vector<float> values{memRes};
247 Объявляет — Vector<std::uint16_t> inputIndices{memRes};
248 Объявляет — Vector<std::uint16_t> outputIndices{memRes};
249 Объявляет — std::uint32_t valueOffset = {};
250 Объявляет — std::uint32_t inputOffset = {};
251 Объявляет — std::uint32_t outputOffset = {};
252 Объявляет — std::uint32_t lodOffset = {};
253 Цикл — for (std::uint16_t i = {}; i < source.getJointGroupCount(); ++i)
254   Объявляет — const auto colCount = static_cast<std::uint32_t>(source.getColumnCount(i));
255   Объявляет — const auto rowCount = static_cast<std::uint32_t>(source.getRowCount(i));
257   Вызывает values.resize(rowCount * colCount)
258   Вызывает source.copyValues(i, values)
260   Вызывает inputIndices.resize(colCount)
261   Вызывает source.copyInputIndices(i, inputIndices)
263   Вызывает outputIndices.resize(rowCount)
264   Вызывает source.copyOutputIndices(i, outputIndices)
267   Объявляет — ArrayView<LODRegion> lods{storage.lodRegions.data() + lodOffset, source.getLODCount()};
268   Вызывает JointGroupOptimizer::defragment(source, i, values, inputIndices, outputIndices, lods, config.translationPruningThreshold, config.rotationPruningThreshold, config.scalePruningThreshold)
277   Объявляет — const auto optimizedColCount = static_cast<std::uint32_t>(inputIndices.size());
278   Объявляет — const auto optimizedRowCount = static_cast<std::uint32_t>(outputIndices.size());
280   Объявляет — RuntimeTemplateInstantiator instantiator{&config};
281   Объявляет — VectorizationParameters vecParams = instantiator.invoke<DetectVectorizationParameters, VectorizationParameters>();
283   Объявляет — const auto padding = extd::roundUp(optimizedRowCount, vecParams.padTo) - optimizedRowCount;
284   Объявляет — const auto paddedRowCount = optimizedRowCount + padding;
286   Записывает в storage.jointGroups[i].valuesSize значение optimizedColCount * paddedRowCount
287   Вызывает storage.inputIndices.resize(storage.inputIndices.size() + inputIndices.size())
288   Вызывает storage.outputIndices.resize(storage.outputIndices.size() + paddedRowCount)
291   Объявляет — const Extent srcDims{optimizedRowCount, optimizedColCount};
292   Объявляет — const Extent dstDims{paddedRowCount, optimizedColCount};
293   Записывает в storage.jointGroups[i].valuesOffset значение valueOffset
294   Обновляет valueOffset операцией += с instantiator.invoke<MatrixOptimizer, std::uint32_t>(values, srcDims, dstDims, storage.values, valueOffset)
296   Вызывает std::copy(inputIndices.begin(), inputIndices.end(), extd::advanced(storage.inputIndices.begin(), inputOffset))
297   Записывает в storage.jointGroups[i].inputIndicesOffset значение inputOffset
298   Обновляет inputOffset операцией += с optimizedColCount
300   Вызывает std::copy(outputIndices.begin(), outputIndices.end(), extd::advanced(storage.outputIndices.begin(), outputOffset))
301   Записывает в storage.jointGroups[i].outputIndicesOffset значение outputOffset
302   Обновляет outputOffset операцией += с paddedRowCount
304   Цикл — for (std::uint16_t lod = {}; lod < lodCount; ++lod)
305     Объявляет — auto& lodRegion = lods[lod];
306     Записывает в lodRegion.outputLODs значение RowLOD(lodRegion.outputLODs.size, paddedRowCount, vecParams.blockHeight, vecParams.padTo)
309   Записывает в storage.jointGroups[i].lodsOffset значение lodOffset
310   Обновляет lodOffset операцией += с source.getLODCount()
311   Записывает в storage.jointGroups[i].colCount значение optimizedColCount
312   Записывает в storage.jointGroups[i].rowCount значение paddedRowCount
315 Если (config.rotationType == RotationType::Quaternions)
317   Вызывает remapOutputIndicesForQuaternions(storage.outputIndices.begin(), storage.outputIndices.end())
318   Объявляет — const JointBehaviorFilter filtered = source.only(dna::RotationRepresentation::EulerAngles);
319   Вызывает setOutputRotationIndices(filtered)
```

<a id="sym-90095"></a>

## rl4::bpcm::BPCMJointsBuilder::registerControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.cpp, строка 323 · function

```
void rl4::bpcm::BPCMJointsBuilder::registerControls(Controls * controls)
```

AST · строки 323–332

```
324 Перебор — for (const auto& group : storage.jointGroups)
325   Объявляет — ConstArrayView<LODRegion> lods{storage.lodRegions.data() + group.lodsOffset, lodCount};
326   Цикл — for (std::uint16_t lod = {}; lod < lodCount; ++lod)
327     Объявляет — ConstArrayView<std::uint16_t> inputIndicesForLOD(storage.inputIndices.data() + group.inputIndicesOffset, lods[lod].inputLODs.size);
329     Вызывает controls->registerControls(lod, inputIndicesForLOD)
```

<a id="sym-90096"></a>

## rl4::bpcm::BPCMJointsBuilder::setOutputRotationIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.cpp, строка 334 · function

```
void rl4::bpcm::BPCMJointsBuilder::setOutputRotationIndices(const JointBehaviorFilter & source)
```

AST · строки 334–395

```
335 Объявляет — std::uint32_t outputOffset = {};
336 Цикл — for (std::uint16_t jgi = {}; jgi < source.getJointGroupCount(); ++jgi)
337   Объявляет — auto colCount = static_cast<std::uint32_t>(source.getColumnCount(jgi));
338   Объявляет — auto rowCount = static_cast<std::uint32_t>(source.getRowCount(jgi));
340   Объявляет — Vector<float> values{rowCount * colCount, {}, memRes};
341   Вызывает source.copyValues(jgi, values)
343   Объявляет — Vector<std::uint16_t> inputIndices{colCount, {}, memRes};
344   Вызывает source.copyInputIndices(jgi, inputIndices)
346   Объявляет — Vector<std::uint16_t> outputRotationIndices{rowCount, {}, memRes};
347   Вызывает source.copyOutputIndices(jgi, outputRotationIndices)
349   Объявляет — Vector<LODRegion> lods{source.getLODCount(), {}, memRes};
350   Цикл — for (std::uint16_t lod = {}; lod < source.getLODCount(); ++lod)
351     Записывает в lods[lod].outputLODs.size значение source.getRowCountForLOD(jgi, lod)
353   Вызывает JointGroupOptimizer::defragment(source, jgi, values, inputIndices, outputRotationIndices, lods, config.translationPruningThreshold, config.rotationPruningThreshold, config.scalePruningThreshold)
364   Вызывает remapOutputIndicesForQuaternions(outputRotationIndices.begin(), outputRotationIndices.end())
366   Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
367     Операция — #pragma GCC diagnostic push
368     Операция — #pragma GCC diagnostic ignored "-Wattributes"
370   Объявляет — auto deduplicate = [this](Vector<std::uint16_t>& v) { UnorderedSet<std::uint16_t> deduplicator{memRes}; v.erase(v.rend().base(), std::remove_if(v.rbegin(), v.rend(), [&deduplicator](const std::uint16_t value) { return !deduplicator.insert(value).second; }).base()); };
376   Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
377     Операция — #pragma GCC diagnostic pop
379   Объявляет — Vector<std::uint16_t> outputRotationBaseIndices{memRes};
380   Вызывает outputRotationBaseIndices.reserve(outputRotationIndices.size() / 3ul)
381   Вызывает std::transform(outputRotationIndices.begin(), outputRotationIndices.end(), std::back_inserter(outputRotationBaseIndices), [](std::uint16_t outputIndex) { return static_cast<std::uint16_t>((outputIndex / 10) * 10 + 3); })
385   Вызывает deduplicate(outputRotationBaseIndices)
387   Вызывает std::copy(outputRotationBaseIndices.begin(), outputRotationBaseIndices.end(), std::back_inserter(storage.outputRotationIndices))
390   Записывает в storage.jointGroups[jgi].outputRotationIndicesOffset значение outputOffset
392   Вызывает setOutputRotationLODs(lods, outputRotationIndices, outputOffset, jgi)
393   Обновляет outputOffset операцией += с static_cast<std::uint32_t>(outputRotationBaseIndices.size())
```

<a id="sym-90097"></a>

## rl4::bpcm::BPCMJointsBuilder::setOutputRotationIndices::__anonc45e8d020102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.cpp, строка 370 · function

```
rl4::bpcm::BPCMJointsBuilder::setOutputRotationIndices::__anonc45e8d020102(Vector<std::uint16_t>& v)
```

Лямбда AST · строки 370–375

```
370 Захват лямбды — [this]
371 Объявляет — UnorderedSet<std::uint16_t> deduplicator{memRes};
372 Вызывает v.erase(v.rend().base(), std::remove_if(v.rbegin(), v.rend(), [&deduplicator](const std::uint16_t value) { return !deduplicator.insert(value).second; }).base())
```

<a id="sym-90098"></a>

## rl4::bpcm::BPCMJointsBuilder::setOutputRotationIndices::__anonc45e8d020102::__anonc45e8d020202

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.cpp, строка 372 · function

```
rl4::bpcm::BPCMJointsBuilder::setOutputRotationIndices::__anonc45e8d020102::__anonc45e8d020202(const std::uint16_t value)
```

Лямбда AST · строки 372–374

```
372 Захват лямбды — [&deduplicator]
373 Возвращает !deduplicator.insert(value).second
```

<a id="sym-90099"></a>

## rl4::bpcm::BPCMJointsBuilder::setOutputRotationIndices::__anonc45e8d020302

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.cpp, строка 384 · function

```
rl4::bpcm::BPCMJointsBuilder::setOutputRotationIndices::__anonc45e8d020302(std::uint16_t outputIndex)
```

Лямбда AST · строки 384–384

```
384 Захват лямбды — []
384 Возвращает static_cast<std::uint16_t>((outputIndex / 10) * 10 + 3)
```

<a id="sym-90100"></a>

## rl4::bpcm::BPCMJointsBuilder::setOutputRotationLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.cpp, строка 397 · function

```
void rl4::bpcm::BPCMJointsBuilder::setOutputRotationLODs(ConstArrayView<LODRegion> lods,ConstArrayView<std::uint16_t> outputRotationIndices,std::uint32_t outputOffset,std::uint16_t jointGroupIndex)
```

AST · строки 397–418

```
401 Объявляет — const auto offset = static_cast<std::uint32_t>(jointGroupIndex * lodCount);
402 Цикл — for (std::uint16_t lod = {}; lod < lodCount; ++lod)
403   Объявляет — const auto oldLODRowCount = lods[lod].outputLODs.size;
404   Если (oldLODRowCount == 0)
405     Записывает в storage.outputRotationLODs[offset + lod] значение 0
406     Переходит к следующей итерации — continue;
409   Вызывает assert(oldLODRowCount <= outputRotationIndices.size())
410   Объявляет — const auto qxRotationIndexAtOldLODRowCount = (outputRotationIndices[oldLODRowCount - 1ul] / 10) * 10 + 3;
411   Объявляет — auto start = extd::advanced(storage.outputRotationIndices.begin(), outputOffset);
412   Объявляет — auto it = std::find(start, storage.outputRotationIndices.end(), qxRotationIndexAtOldLODRowCount);
413   Вызывает assert(it != storage.outputRotationIndices.end())
414   Объявляет — const auto newLODRowCount = static_cast<std::uint16_t>(std::distance(start, it) + 1);
415   Записывает в storage.outputRotationLODs[offset + lod] значение newLODRowCount
417 Записывает в storage.jointGroups[jointGroupIndex].outputRotationLODsOffset значение offset
```

<a id="sym-90101"></a>

## rl4::bpcm::BPCMJointsBuilder::build

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.cpp, строка 420 · function

```
JointsEvaluator::Pointer rl4::bpcm::BPCMJointsBuilder::build()
```

AST · строки 420–455

```
421 Объявляет — const EvaluatorType type = (meta->initializationMethod == InitializationMethod::Restore) ? meta->popFrontEvaluator() : EvaluatorType::Auto;
424 Объявляет — auto jointGroupsEmpty = [this]() { for (std::size_t i = {}; i < storage.jointGroups.size(); ++i) { if (storage.jointGroups[i].rowCount != 0u) { return false; } } return true; };
433 Если ((type == EvaluatorType::Null) || ((type == EvaluatorType::Auto) && jointGroupsEmpty()))
434   Вызывает meta->pushBackEvaluator(EvaluatorType::Null)
435   Возвращает UniqueInstance<JointsNullEvaluator, JointsEvaluator>::with(memRes).create()
438 Объявляет — RuntimeTemplateInstantiator instantiator{&config};
439 Операция — using StrategyPointer = UniqueInstance<JointGroupLinearCalculationStrategy>::PointerType;
440 Объявляет — auto strategy = instantiator.invoke<JointGroupLinearStrategyFactory, StrategyPointer>(config.rotationType, meta->rotationSequence, meta->rotationSigns, rotationUnit, memRes);
446 Если (strategy == nullptr)
447   Вызывает meta->pushBackEvaluator(EvaluatorType::Null)
448   Возвращает UniqueInstance<JointsNullEvaluator, JointsEvaluator>::with(memRes).create()
451 Вызывает meta->pushBackEvaluator(EvaluatorType::Concrete)
452 Объявляет — auto jointGroups = instantiator.invoke<StorageSnapshot, Vector<JointGroupView>>(storage, memRes);
453 Объявляет — auto factory = UniqueInstance<Evaluator, JointsEvaluator>::with(memRes);
454 Возвращает factory.create(std::move(storage), std::move(jointGroups), std::move(strategy), nullptr, memRes)
```

<a id="sym-90102"></a>

## rl4::bpcm::BPCMJointsBuilder::build::__anonc45e8d020402

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.cpp, строка 424 · function

```
rl4::bpcm::BPCMJointsBuilder::build::__anonc45e8d020402()
```

Лямбда AST · строки 424–431

```
424 Захват лямбды — [this]
425 Цикл — for (std::size_t i = {}; i < storage.jointGroups.size(); ++i)
426   Если (storage.jointGroups[i].rowCount != 0u)
427     Возвращает false
430 Возвращает true
```

<a id="sym-90103"></a>

## rl4::bpcm::BPCMJointsBuilder::BPCMJointsBuilder

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.h, строка 20 · prototype

```
rl4::bpcm::BPCMJointsBuilder::BPCMJointsBuilder(const Configuration & config_,RigMetadata * meta_,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0091.md#sym-90090)

<a id="sym-90104"></a>

## rl4::bpcm::BPCMJointsBuilder::computeStorageRequirements

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.h, строка 22 · prototype

```
void rl4::bpcm::BPCMJointsBuilder::computeStorageRequirements()
```

[Разбор связанной реализации](symbols-0091.md#sym-90091)

<a id="sym-90105"></a>

## rl4::bpcm::BPCMJointsBuilder::computeStorageRequirements

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.h, строка 23 · prototype

```
void rl4::bpcm::BPCMJointsBuilder::computeStorageRequirements(const JointBehaviorFilter &)
```

[Разбор связанной реализации](symbols-0091.md#sym-90092)

<a id="sym-90106"></a>

## rl4::bpcm::BPCMJointsBuilder::allocateStorage

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.h, строка 24 · prototype

```
void rl4::bpcm::BPCMJointsBuilder::allocateStorage(const JointBehaviorFilter & source)
```

[Разбор связанной реализации](symbols-0091.md#sym-90093)

<a id="sym-90107"></a>

## rl4::bpcm::BPCMJointsBuilder::fillStorage

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.h, строка 25 · prototype

```
void rl4::bpcm::BPCMJointsBuilder::fillStorage(const JointBehaviorFilter & source)
```

[Разбор связанной реализации](symbols-0091.md#sym-90094)

<a id="sym-90108"></a>

## rl4::bpcm::BPCMJointsBuilder::registerControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.h, строка 26 · prototype

```
void rl4::bpcm::BPCMJointsBuilder::registerControls(Controls * controls)
```

[Разбор связанной реализации](symbols-0091.md#sym-90095)

<a id="sym-90109"></a>

## rl4::bpcm::BPCMJointsBuilder::build

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.h, строка 27 · prototype

```
JointsEvaluator::Pointer rl4::bpcm::BPCMJointsBuilder::build()
```

[Разбор связанной реализации](symbols-0091.md#sym-90101)

<a id="sym-90110"></a>

## rl4::bpcm::BPCMJointsBuilder::setOutputRotationIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.h, строка 30 · prototype

```
void rl4::bpcm::BPCMJointsBuilder::setOutputRotationIndices(const JointBehaviorFilter & source)
```

[Разбор связанной реализации](symbols-0091.md#sym-90096)

<a id="sym-90111"></a>

## rl4::bpcm::BPCMJointsBuilder::setOutputRotationLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilder.h, строка 31 · prototype

```
void rl4::bpcm::BPCMJointsBuilder::setOutputRotationLODs(ConstArrayView<LODRegion> lods,ConstArrayView<std::uint16_t> outputRotationIndices,std::uint32_t outputOffset,std::uint16_t jointGroupIndex)
```

[Разбор связанной реализации](symbols-0091.md#sym-90100)

<a id="sym-90112"></a>

## rl4::BPCMJointsBuilderFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilderFactory.cpp, строка 9 · function

```
UniqueInstance<JointsBuilder>::PointerType rl4::BPCMJointsBuilderFactory::create(const Configuration & config,RigMetadata * meta,MemoryResource * memRes)
```

AST · строки 9–13

```
12 Возвращает UniqueInstance<bpcm::BPCMJointsBuilder, JointsBuilder>::with(memRes).create(config, meta, memRes)
```

<a id="sym-90113"></a>

## rl4::BPCMJointsBuilderFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsBuilderFactory.h, строка 12 · prototype

```
UniqueInstance<JointsBuilder>::PointerType rl4::BPCMJointsBuilderFactory::create(const Configuration & config,RigMetadata * meta,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90112)

<a id="sym-90114"></a>

## rl4::bpcm::Evaluator::Evaluator

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsEvaluator.cpp, строка 11 · function

```
rl4::bpcm::Evaluator::Evaluator(JointStorage && storage_,Vector<JointGroupView> && jointGroups_,CalculationStrategyPointer strategy_,JointsOutputInstance::Factory instanceFactory_,MemoryResource * memRes_)
```

AST · строки 11–21

```
15 Инициализирует — : memRes{memRes_}, storage{std::move(storage_)}, jointGroups{std::move(jointGroups_)}, strategy{std::move(strategy_)}, instanceFactory{instanceFactory_}
20 Пустое тело функции.
```

<a id="sym-90115"></a>

## rl4::bpcm::Evaluator::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsEvaluator.cpp, строка 23 · function

```
JointsOutputInstance::Pointer rl4::bpcm::Evaluator::createInstance(MemoryResource * instanceMemRes) const
```

Возвращает результат instanceFactory с аргументами instanceMemRes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–25

```
24 Возвращает instanceFactory(instanceMemRes)
```

<a id="sym-90116"></a>

## rl4::bpcm::Evaluator::getJointDeltaValueCountForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsEvaluator.cpp, строка 27 · function

```
std::uint32_t rl4::bpcm::Evaluator::getJointDeltaValueCountForLOD(std::uint16_t lod) const
```

AST · строки 27–33

```
28 Объявляет — std::uint32_t deltaCount = {};
29 Перебор — for (const auto& group : jointGroups)
30   Обновляет deltaCount операцией += с (group.lods[lod].inputLODs.size * group.lods[lod].outputLODs.size)
32 Возвращает deltaCount
```

<a id="sym-90117"></a>

## rl4::bpcm::Evaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsEvaluator.cpp, строка 35 · function

```
void rl4::bpcm::Evaluator::calculate(ControlsInputInstance * inputs,JointsOutputInstance * outputs,std::uint16_t lod) const
```

AST · строки 35–39

```
36 Цикл — for (std::size_t i = {}; i < storage.jointGroups.size(); ++i)
37   Вызывает calculate(inputs, outputs, lod, static_cast<std::uint16_t>(i))
```

<a id="sym-90118"></a>

## rl4::bpcm::Evaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsEvaluator.cpp, строка 41 · function

```
void rl4::bpcm::Evaluator::calculate(ControlsInputInstance * inputs,JointsOutputInstance * outputs,std::uint16_t lod,std::uint16_t jointGroupIndex) const
```

AST · строки 41–50

```
45 Вызывает assert(strategy != nullptr)
46 Объявляет — const auto& jointGroup = jointGroups[jointGroupIndex];
47 Если (jointGroup.rowCount != 0u)
48   Вызывает strategy->calculate(jointGroup, inputs->getInputBuffer(), outputs->getOutputBuffer(), lod)
```

<a id="sym-90119"></a>

## rl4::bpcm::Evaluator::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsEvaluator.cpp, строка 52 · function

```
void rl4::bpcm::Evaluator::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

AST · строки 52–57

```
53 Вызывает archive(storage)
54 Объявляет — const Configuration* config = static_cast<Configuration*>(archive.getUserData());
55 Объявляет — RuntimeTemplateInstantiator instantiator{config};
56 Записывает в jointGroups значение instantiator.invoke<StorageSnapshot, Vector<JointGroupView>>(storage, memRes)
```

<a id="sym-90120"></a>

## rl4::bpcm::Evaluator::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsEvaluator.cpp, строка 59 · function

```
void rl4::bpcm::Evaluator::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

Передаёт управление archive с аргументами storage. Сам вызов записан как отдельная инструкция.

AST · строки 59–61

```
60 Вызывает archive(storage)
```

<a id="sym-90121"></a>

## rl4::bpcm::Evaluator::Evaluator

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsEvaluator.h, строка 27 · prototype

```
rl4::bpcm::Evaluator::Evaluator(JointStorage && storage_,Vector<JointGroupView> && jointGroups_,CalculationStrategyPointer strategy_,JointsOutputInstance::Factory instanceFactory_,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0091.md#sym-90114)

<a id="sym-90122"></a>

## rl4::bpcm::Evaluator::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsEvaluator.h, строка 33 · prototype

```
JointsOutputInstance::Pointer rl4::bpcm::Evaluator::createInstance(MemoryResource * instanceMemRes) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90115)

<a id="sym-90123"></a>

## rl4::bpcm::Evaluator::getJointDeltaValueCountForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsEvaluator.h, строка 34 · prototype

```
std::uint32_t rl4::bpcm::Evaluator::getJointDeltaValueCountForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90116)

<a id="sym-90124"></a>

## rl4::bpcm::Evaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsEvaluator.h, строка 35 · prototype

```
void rl4::bpcm::Evaluator::calculate(ControlsInputInstance * inputs,JointsOutputInstance * outputs,std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90117)

<a id="sym-90125"></a>

## rl4::bpcm::Evaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsEvaluator.h, строка 36 · prototype

```
void rl4::bpcm::Evaluator::calculate(ControlsInputInstance * inputs,JointsOutputInstance * outputs,std::uint16_t lod,std::uint16_t jointGroupIndex) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90118)

<a id="sym-90126"></a>

## rl4::bpcm::Evaluator::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsEvaluator.h, строка 40 · prototype

```
void rl4::bpcm::Evaluator::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

[Разбор связанной реализации](symbols-0091.md#sym-90119)

<a id="sym-90127"></a>

## rl4::bpcm::Evaluator::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/BPCMJointsEvaluator.h, строка 41 · prototype

```
void rl4::bpcm::Evaluator::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

[Разбор связанной реализации](symbols-0091.md#sym-90120)

<a id="sym-90128"></a>

## rl4::bpcm::JointGroup::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/JointGroup.h, строка 33 · function

```
void rl4::bpcm::JointGroup::serialize(Archive & archive)
```

Передаёт управление archive с аргументами valuesOffset, inputIndicesOffset, outputIndicesOffset, lodsOffset, outputRotationIndicesOffset, outputRotationLODsOffset, valuesSize, colCount, rowCount. Сам вызов записан как отдельная инструкция.

AST · строки 33–43

```
34 Вызывает archive(valuesOffset, inputIndicesOffset, outputIndicesOffset, lodsOffset, outputRotationIndicesOffset, outputRotationLODsOffset, valuesSize, colCount, rowCount)
```

<a id="sym-90129"></a>

## rl4::bpcm::NoopAdapter::forward

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/RotationAdapters.h, строка 19 · function

```
FORCE_INLINE void rl4::bpcm::NoopAdapter::forward(const JointGroupView &,ArrayView<float>,std::uint16_t) const
```

AST · строки 19–20

```
19 Пустое тело функции.
```

<a id="sym-90130"></a>

## rl4::bpcm::NoopAdapter::reverse

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/RotationAdapters.h, строка 22 · function

```
FORCE_INLINE void rl4::bpcm::NoopAdapter::reverse(const JointGroupView &,ArrayView<float>,std::uint16_t) const
```

AST · строки 22–23

```
22 Пустое тело функции.
```

<a id="sym-90131"></a>

## rl4::bpcm::EulerAnglesToQuaternions::forward

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/RotationAdapters.h, строка 33 · function

```
FORCE_INLINE void rl4::bpcm::EulerAnglesToQuaternions::forward(const JointGroupView & jointGroup,ArrayView<float> outputs,std::uint16_t lod) const
```

AST · строки 33–45

```
34 Цикл — for (std::size_t row = {}; row < jointGroup.outputRotationLODs[lod]; ++row)
35   Объявляет — const auto rotationStartIndex = jointGroup.outputRotationIndices[row];
36   Объявляет — tdm::frad3 euler{tdm::frad{TAngle{outputs[rotationStartIndex + 0ul]}}, tdm::frad{TAngle{outputs[rotationStartIndex + 1ul]}}, tdm::frad{TAngle{outputs[rotationStartIndex + 2ul]}}};
39   Объявляет — const tdm::fquat q = tdm::fquat::from_euler<Order>(euler, rotSigns);
40   Записывает в outputs[rotationStartIndex + 0ul] значение q.x
41   Записывает в outputs[rotationStartIndex + 1ul] значение q.y
42   Записывает в outputs[rotationStartIndex + 2ul] значение q.z
43   Записывает в outputs[rotationStartIndex + 3ul] значение q.w
```

<a id="sym-90132"></a>

## rl4::bpcm::EulerAnglesToQuaternions::reverse

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/RotationAdapters.h, строка 47 · function

```
FORCE_INLINE void rl4::bpcm::EulerAnglesToQuaternions::reverse(const JointGroupView & jointGroup,ArrayView<float> outputs,std::uint16_t lod) const
```

AST · строки 47–59

```
48 Цикл — for (std::size_t row = {}; row < jointGroup.outputRotationLODs[lod]; ++row)
49   Объявляет — const auto rotationStartIndex = jointGroup.outputRotationIndices[row];
50   Объявляет — const tdm::fquat q{outputs[rotationStartIndex + 0ul], outputs[rotationStartIndex + 1ul], outputs[rotationStartIndex + 2ul], outputs[rotationStartIndex + 3ul]};
54   Объявляет — const tdm::frad3 e = q.euler<Order>(rotSigns);
55   Записывает в outputs[rotationStartIndex + 0ul] значение TAngle{e[0]}.value
56   Записывает в outputs[rotationStartIndex + 1ul] значение TAngle{e[1]}.value
57   Записывает в outputs[rotationStartIndex + 2ul] значение TAngle{e[2]}.value
```

<a id="sym-90133"></a>

## rl4::bpcm::JointStorage::JointStorage

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/Storage.h, строка 31 · function

```
rl4::bpcm::JointStorage::JointStorage(MemoryResource * memRes)
```

AST · строки 31–39

```
31 Инициализирует — : values{memRes}, inputIndices{memRes}, outputIndices{memRes}, lodRegions{memRes}, outputRotationIndices{memRes}, outputRotationLODs{memRes}, jointGroups{memRes}
38 Пустое тело функции.
```

<a id="sym-90134"></a>

## rl4::bpcm::JointStorage::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/Storage.h, строка 42 · function

```
void rl4::bpcm::JointStorage::serialize(Archive & archive)
```

Передаёт управление archive с аргументами values, inputIndices, outputIndices, lodRegions, outputRotationIndices, outputRotationLODs, jointGroups. Сам вызов записан как отдельная инструкция.

AST · строки 42–44

```
43 Вызывает archive(values, inputIndices, outputIndices, lodRegions, outputRotationIndices, outputRotationLODs, jointGroups)
```

<a id="sym-90135"></a>

## rl4::bpcm::StorageSnapshot::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/bpcm/Storage.h, строка 61 · function

```
Vector<JointGroupView> rl4::bpcm::StorageSnapshot::operator ()(JointStorage & storage,MemoryResource * memRes)
```

AST · строки 61–75

```
62 Объявляет — Vector<JointGroupView> snapshot{storage.jointGroups.size(), {}, memRes};
63 Цикл — for (std::size_t i = 0ul; i < storage.jointGroups.size(); ++i)
64   Объявляет — const auto& jointGroup = storage.jointGroups[i];
65   Записывает в snapshot[i].values значение storage.values.data<T>() + jointGroup.valuesOffset
66   Записывает в snapshot[i].colCount значение jointGroup.colCount
67   Записывает в snapshot[i].rowCount значение jointGroup.rowCount
68   Записывает в snapshot[i].inputIndices значение storage.inputIndices.data() + jointGroup.inputIndicesOffset
69   Записывает в snapshot[i].outputIndices значение storage.outputIndices.data() + jointGroup.outputIndicesOffset
70   Записывает в snapshot[i].outputRotationIndices значение storage.outputRotationIndices.data() + jointGroup.outputRotationIndicesOffset
71   Записывает в snapshot[i].outputRotationLODs значение storage.outputRotationLODs.data() + jointGroup.outputRotationLODsOffset
72   Записывает в snapshot[i].lods значение storage.lodRegions.data() + jointGroup.lodsOffset
74 Возвращает snapshot
```

<a id="sym-90136"></a>

## rl4::ml::NoopTransformer::transform

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/CoordinateSystemTransformer.h, строка 14 · function

```
FORCE_INLINE void rl4::ml::NoopTransformer::transform(ArrayView<float> values,ConstArrayView<std::uint16_t> baseIndices,const tdm::fmat3 & changeOfBasis,tdm::rot_seq srcSeq,const tdm::rot_sign & srcSigns,tdm::rot_seq dstSeq,const tdm::rot_sign & dstSigns)
```

AST · строки 14–28

```
21 Вызывает RL_UNUSED(values)
22 Вызывает RL_UNUSED(baseIndices)
23 Вызывает RL_UNUSED(changeOfBasis)
24 Вызывает RL_UNUSED(srcSeq)
25 Вызывает RL_UNUSED(srcSigns)
26 Вызывает RL_UNUSED(dstSeq)
27 Вызывает RL_UNUSED(dstSigns)
```

<a id="sym-90137"></a>

## rl4::ml::TranslationTransformer::transform

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/CoordinateSystemTransformer.h, строка 33 · function

```
FORCE_INLINE void rl4::ml::TranslationTransformer::transform(ArrayView<float> values,ConstArrayView<std::uint16_t> baseIndices,const tdm::fmat3 & changeOfBasis,tdm::rot_seq srcSeq,const tdm::rot_sign & srcSigns,tdm::rot_seq dstSeq,const tdm::rot_sign & dstSigns)
```

AST · строки 33–52

```
40 Вызывает RL_UNUSED(srcSeq)
41 Вызывает RL_UNUSED(srcSigns)
42 Вызывает RL_UNUSED(dstSeq)
43 Вызывает RL_UNUSED(dstSigns)
44 Цикл — for (std::size_t i = {}; i < baseIndices.size(); ++i)
45   Объявляет — const auto baseIndex = baseIndices[i];
46   Объявляет — const tdm::fvec3 src{values[baseIndex + 0ul], values[baseIndex + 1ul], values[baseIndex + 2ul]};
47   Объявляет — const tdm::fvec3 dst = tdm::convert_position(src, changeOfBasis);
48   Записывает в values[baseIndex + 0ul] значение dst[0]
49   Записывает в values[baseIndex + 1ul] значение dst[1]
50   Записывает в values[baseIndex + 2ul] значение dst[2]
```

<a id="sym-90138"></a>

## rl4::ml::QuaternionTransformer::transform

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/CoordinateSystemTransformer.h, строка 57 · function

```
FORCE_INLINE void rl4::ml::QuaternionTransformer::transform(ArrayView<float> values,ConstArrayView<std::uint16_t> baseIndices,const tdm::fmat3 & changeOfBasis,tdm::rot_seq srcSeq,const tdm::rot_sign & srcSigns,tdm::rot_seq dstSeq,const tdm::rot_sign & dstSigns)
```

AST · строки 57–79

```
64 Цикл — for (std::size_t i = {}; i < baseIndices.size(); ++i)
65   Объявляет — const auto baseIndex = baseIndices[i];
66   Объявляет — const tdm::fquat q{values[baseIndex + 0ul], values[baseIndex + 1ul], values[baseIndex + 2ul], values[baseIndex + 3ul]};
70   Объявляет — const tdm::fquat nq = tdm::normalize(q);
71   Объявляет — const tdm::frad3 srcEuler = nq.euler(srcSeq, srcSigns);
72   Объявляет — const tdm::frad3 dstEuler = tdm::convert_rotation(srcEuler, changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns);
73   Объявляет — const tdm::fquat dq = tdm::fquat(dstEuler, dstSeq, dstSigns);
74   Записывает в values[baseIndex + 0ul] значение dq.x
75   Записывает в values[baseIndex + 1ul] значение dq.y
76   Записывает в values[baseIndex + 2ul] значение dq.z
77   Записывает в values[baseIndex + 3ul] значение dq.w
```

<a id="sym-90139"></a>

## rl4::ml::EulerAnglesTransformer::transform

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/CoordinateSystemTransformer.h, строка 88 · function

```
FORCE_INLINE void rl4::ml::EulerAnglesTransformer::transform(ArrayView<float> values,ConstArrayView<std::uint16_t> baseIndices,const tdm::fmat3 & changeOfBasis,tdm::rot_seq srcSeq,const tdm::rot_sign & srcSigns,tdm::rot_seq dstSeq,const tdm::rot_sign & dstSigns)
```

AST · строки 88–105

```
95 Цикл — for (std::size_t i = {}; i < baseIndices.size(); ++i)
96   Объявляет — const auto baseIndex = baseIndices[i];
97   Объявляет — const tdm::frad3 srcEuler{tdm::frad{TAngle{values[baseIndex + 0ul]}}, tdm::frad{TAngle{values[baseIndex + 1ul]}}, tdm::frad{TAngle{values[baseIndex + 2ul]}}};
100   Объявляет — const tdm::frad3 dstEuler = tdm::convert_rotation(srcEuler, changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns);
101   Записывает в values[baseIndex + 0ul] значение TAngle{dstEuler[0]}.value
102   Записывает в values[baseIndex + 1ul] значение TAngle{dstEuler[1]}.value
103   Записывает в values[baseIndex + 2ul] значение TAngle{dstEuler[2]}.value
```

<a id="sym-90140"></a>

## rl4::ml::ScaleTransformer::transform

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/CoordinateSystemTransformer.h, строка 110 · function

```
FORCE_INLINE void rl4::ml::ScaleTransformer::transform(ArrayView<float> values,ConstArrayView<std::uint16_t> baseIndices,const tdm::fmat3 & changeOfBasis,tdm::rot_seq srcSeq,const tdm::rot_sign & srcSigns,tdm::rot_seq dstSeq,const tdm::rot_sign & dstSigns)
```

AST · строки 110–131

```
117 Вызывает RL_UNUSED(srcSeq)
118 Вызывает RL_UNUSED(srcSigns)
119 Вызывает RL_UNUSED(dstSeq)
120 Вызывает RL_UNUSED(dstSigns)
121 Цикл — for (std::size_t i = {}; i < baseIndices.size(); ++i)
122   Объявляет — const auto baseIndex = baseIndices[i];
123   Объявляет — const tdm::fvec3 src{values[baseIndex + 0ul], values[baseIndex + 1ul], values[baseIndex + 2ul]};
126   Объявляет — const tdm::fvec3 dst = tdm::convert_scale(src, changeOfBasis, tdm::sign_policy::preserve);
127   Записывает в values[baseIndex + 0ul] значение dst[0]
128   Записывает в values[baseIndex + 1ul] значение dst[1]
129   Записывает в values[baseIndex + 2ul] значение dst[2]
```

<a id="sym-90141"></a>

## rl4::ml::MLJointsBuilder::MLJointsBuilder

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.cpp, строка 21 · function

```
rl4::ml::MLJointsBuilder::MLJointsBuilder(const Configuration & config_,RigMetadata * meta_,MemoryResource * memRes_)
```

AST · строки 21–47

```
21 Инициализирует — : memRes{memRes_}, config{config_}, meta{meta_}, inputIndices{memRes}, outputIndices{memRes}, inputRotationBaseIndices{memRes}, outputRotationBaseIndices{memRes}, uniqueTranslationBaseIndices{memRes}, uniqueRotationBaseIndices{memRes}, uniqueScaleBaseIndices{memRes}, changeOfBasis{tdm::fmat3::identity()}, srcSeq{meta->rotationSequence}, srcSigns{meta->rotationSigns}, dstSeq{meta->rotationSequence}, dstSigns{meta->rotationSigns}, inputJointAttrCount{}, outputJointAttrCount{}, rotationUnit{}, mlTranslationType{config.translationType}, mlRotationType{config.rotationType}, mlScaleType{config.scaleType}
44 Записывает в outputJointAttrCount значение static_cast<std::uint16_t>(static_cast<std::uint8_t>(config.translationType) + static_cast<std::uint8_t>(config.rotationType) + static_cast<std::uint8_t>(config.scaleType))
```

<a id="sym-90142"></a>

## rl4::ml::MLJointsBuilder::computeStorageRequirements

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.cpp, строка 49 · function

```
void rl4::ml::MLJointsBuilder::computeStorageRequirements()
```

AST · строки 49–50

```
49 Пустое тело функции.
```

<a id="sym-90143"></a>

## rl4::ml::MLJointsBuilder::computeStorageRequirements

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.cpp, строка 52 · function

```
void rl4::ml::MLJointsBuilder::computeStorageRequirements(const JointBehaviorFilter & source)
```

Передаёт управление RL_UNUSED с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 52–54

```
53 Вызывает RL_UNUSED(source)
```

<a id="sym-90144"></a>

## rl4::ml::MLJointsBuilder::allocateStorage

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.cpp, строка 56 · function

```
void rl4::ml::MLJointsBuilder::allocateStorage(const JointBehaviorFilter & source)
```

Передаёт управление RL_UNUSED с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 56–58

```
57 Вызывает RL_UNUSED(source)
```

<a id="sym-90145"></a>

## rl4::ml::MLJointsBuilder::remapIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.cpp, строка 60 · function

```
void rl4::ml::MLJointsBuilder::remapIndices(std::uint16_t lod)
```

AST · строки 60–94

```
61 Объявляет — auto remap = [this](ArrayView<std::uint16_t> indices) { for (auto& absAttrIndex : indices) { const auto jointIndex = static_cast<std::uint16_t>(absAttrIndex / inputJointAttrCount); const auto relAttrIndex = static_cast<std::uint16_t>(absAttrIndex % inputJointAttrCount); const auto newAttrBase = static_cast<std::uint16_t>(jointIndex * outputJointAttrCount); const auto delta = static_cast<std::int32_t>(outputJointAttrCount) - static_cast<std::int32_t>(inputJointAttrCount); // Only the relative attribute indices for scale are offset by one when output is in quaternions const auto newRelAttrIndex = (relAttrIndex < 6u ? relAttrIndex : static_cast<std::uint16_t>(delta + relAttrIndex)); absAttrIndex = static_cast<std::uint16_t>(newAttrBase + newRelAttrIndex); } };
72 Вызывает remap(outputIndices[lod])
73 Вызывает remap(outputRotationBaseIndices[lod])
76 Перебор — for (auto& rotationIndex : outputRotationBaseIndices[lod])
77   Записывает в rotationIndex значение static_cast<std::uint16_t>((rotationIndex / outputJointAttrCount) * outputJointAttrCount + static_cast<std::uint16_t>(mlTranslationType))
81 Объявляет — auto& inputRotationIndices = inputRotationBaseIndices[lod];
82 Объявляет — auto& outputRotationIndices = outputRotationBaseIndices[lod];
84 Объявляет — UnorderedSet<std::uint16_t> deduplicator{memRes};
85 Вызывает deduplicator.reserve(outputRotationIndices.size())
86 Цикл — for (std::size_t i = {}; i < outputRotationIndices.size();)
87   Если (!deduplicator.insert(outputRotationIndices[i]).second)
88     Вызывает outputRotationIndices.erase(extd::advanced(outputRotationIndices.begin(), i))
89     Вызывает inputRotationIndices.erase(extd::advanced(inputRotationIndices.begin(), i))
90   Иначе
91     Операция — ++i
```

<a id="sym-90146"></a>

## rl4::ml::MLJointsBuilder::remapIndices::__anonc64fe6d00102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.cpp, строка 61 · function

```
rl4::ml::MLJointsBuilder::remapIndices::__anonc64fe6d00102(ArrayView<std::uint16_t> indices)
```

Лямбда AST · строки 61–71

```
61 Захват лямбды — [this]
62 Перебор — for (auto& absAttrIndex : indices)
63   Объявляет — const auto jointIndex = static_cast<std::uint16_t>(absAttrIndex / inputJointAttrCount);
64   Объявляет — const auto relAttrIndex = static_cast<std::uint16_t>(absAttrIndex % inputJointAttrCount);
65   Объявляет — const auto newAttrBase = static_cast<std::uint16_t>(jointIndex * outputJointAttrCount);
66   Объявляет — const auto delta = static_cast<std::int32_t>(outputJointAttrCount) - static_cast<std::int32_t>(inputJointAttrCount);
68   Объявляет — const auto newRelAttrIndex = (relAttrIndex < 6u ? relAttrIndex : static_cast<std::uint16_t>(delta + relAttrIndex));
69   Записывает в absAttrIndex значение static_cast<std::uint16_t>(newAttrBase + newRelAttrIndex)
```

<a id="sym-90147"></a>

## rl4::ml::MLJointsBuilder::fillStorage

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.cpp, строка 96 · function

```
void rl4::ml::MLJointsBuilder::fillStorage(const JointBehaviorFilter & source)
```

AST · строки 96–282

```
97 Объявляет — const auto reader = source.getReader();
98 Объявляет — const auto lodCount = reader->getLODCount();
99 Записывает в rotationUnit значение reader->getRotationUnit()
101 Если (reader->getMLTypeCount() == 0)
102   Завершает вызов без значения
105 Объявляет — auto findMLRotationType = [this, reader]() { const auto paramKeys = reader->getMLJointsParameterKeys(); const auto paramValues = reader->getMLJointsParameterValues(); for (std::size_t i = {}; i < paramKeys.size(); ++i) { if (paramKeys[i] == static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointRotationType)) { const auto rotationType = static_cast<dna::RotationRepresentation>(paramValues[i]); if (rotationType == dna::RotationRepresentation::EulerAngles) { return RotationType::EulerAngles; } else if (rotationType == dna::RotationRepresentation::Quaternion) { return RotationType::Quaternions; } } } return config.rotationType; };
121 Объявляет — auto getCoordinateSystem = [reader]() { const auto paramKeys = reader->getMLJointsParameterKeys(); const auto paramValues = reader->getMLJointsParameterValues(); tdm::coord_sys coordSys = {}; for (std::size_t i = {}; i < paramKeys.size(); ++i) { const auto xAxis = static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointCoordinateSystemAxisX); const auto yAxis = static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointCoordinateSystemAxisY); const auto zAxis = static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointCoordinateSystemAxisZ); if (paramKeys[i] == xAxis) { coordSys.x = static_cast<tdm::axis_dir>(paramValues[i]); } else if (paramKeys[i] == yAxis) { coordSys.y = static_cast<tdm::axis_dir>(paramValues[i]); } else if (paramKeys[i] == zAxis) { coordSys.z = static_cast<tdm::axis_dir>(paramValues[i]); } } return coordSys; };
140 Объявляет — auto getRotationSigns = [reader]() { const auto paramKeys = reader->getMLJointsParameterKeys(); const auto paramValues = reader->getMLJointsParameterValues(); tdm::rot_sign rotSigns = {}; for (std::size_t i = {}; i < paramKeys.size(); ++i) { const auto xAxis = static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointRotationSignAxisX); const auto yAxis = static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointRotationSignAxisY); const auto zAxis = static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointRotationSignAxisZ); if (paramKeys[i] == xAxis) { rotSigns.x = (paramValues[i] == 1 ? tdm::rot_dir::positive : tdm::rot_dir::negative); } else if (paramKeys[i] == yAxis) { rotSigns.y = (paramValues[i] == 1 ? tdm::rot_dir::positive : tdm::rot_dir::negative); } else if (paramKeys[i] == zAxis) { rotSigns.z = (paramValues[i] == 1 ? tdm::rot_dir::positive : tdm::rot_dir::negative); } } return rotSigns; };
159 Объявляет — auto getRotationSequence = [reader]() { const auto paramKeys = reader->getMLJointsParameterKeys(); const auto paramValues = reader->getMLJointsParameterValues(); for (std::size_t i = {}; i < paramKeys.size(); ++i) { if (paramKeys[i] == static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointRotationSequence)) { return static_cast<tdm::rot_seq>(paramValues[i]); } } return tdm::rot_seq{}; };
170 Объявляет — const bool isCoordinateSystemSpecified = [reader]() { const auto paramKeys = reader->getMLJointsParameterKeys(); bool isCoordSysSpecified = true; const std::uint16_t expectedKeys[] = { static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointCoordinateSystemAxisX), static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointCoordinateSystemAxisY), static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointCoordinateSystemAxisZ), static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointRotationSignAxisX), static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointRotationSignAxisY), static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointRotationSignAxisZ), static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointRotationSequence)}; for (std::size_t i = {}; i < sizeof(expectedKeys) / sizeof(*expectedKeys); ++i) { isCoordSysSpecified = isCoordSysSpecified && extd::contains(paramKeys, expectedKeys[i]); } return isCoordSysSpecified; }();
187 Если (isCoordinateSystemSpecified)
188   Записывает в changeOfBasis значение tdm::change_of_basis<float>(getCoordinateSystem(), meta->coordinateSystem)
189   Записывает в srcSeq значение getRotationSequence()
190   Записывает в srcSigns значение getRotationSigns()
191   Записывает в dstSeq значение meta->rotationSequence
192   Записывает в dstSigns значение meta->rotationSigns
195 Записывает в mlRotationType значение findMLRotationType()
196 Записывает в inputJointAttrCount значение static_cast<std::uint16_t>(static_cast<std::uint8_t>(mlTranslationType) + static_cast<std::uint8_t>(mlRotationType) + static_cast<std::uint8_t>(mlScaleType))
200 Вызывает inputIndices.resize(lodCount)
201 Вызывает outputIndices.resize(lodCount)
202 Вызывает inputRotationBaseIndices.resize(lodCount)
203 Вызывает outputRotationBaseIndices.resize(lodCount)
204 Вызывает uniqueTranslationBaseIndices.resize(lodCount)
205 Вызывает uniqueRotationBaseIndices.resize(lodCount)
206 Вызывает uniqueScaleBaseIndices.resize(lodCount)
208 Объявляет — auto isBaseTranslationAttribute = [this](std::uint16_t outputIndex) { const auto relTranslationStartIndex = static_cast<std::uint16_t>(0); const auto relAttrIndex = outputIndex % inputJointAttrCount; return (relAttrIndex == relTranslationStartIndex); };
214 Объявляет — auto isRotationAttribute = [this](std::uint16_t outputIndex) { const auto relRotationStartIndex = static_cast<std::uint16_t>(mlTranslationType); const auto relRotationEndIndex = static_cast<std::uint16_t>(relRotationStartIndex + static_cast<std::uint16_t>(mlRotationType)); const auto relAttrIndex = outputIndex % inputJointAttrCount; return (relAttrIndex >= relRotationStartIndex) && (relAttrIndex < relRotationEndIndex); };
222 Объявляет — auto isBaseScaleAttribute = [this](std::uint16_t outputIndex) { const auto relScaleStartIndex = static_cast<std::uint16_t>(static_cast<std::uint16_t>(mlTranslationType) + static_cast<std::uint16_t>(mlRotationType)); const auto relAttrIndex = outputIndex % inputJointAttrCount; return (relAttrIndex == relScaleStartIndex); };
229 Объявляет — auto isJointInLOD = [](std::uint16_t outputIndex, std::uint16_t attrCount, ConstArrayView<std::uint16_t> jointIndices) { const auto jointIndex = outputIndex / attrCount; return std::find(jointIndices.begin(), jointIndices.end(), jointIndex) != jointIndices.end(); };
234 Объявляет — auto deduplicate = [](Vector<std::uint16_t>& indices) { std::sort(indices.begin(), indices.end()); indices.erase(std::unique(indices.begin(), indices.end()), indices.end()); };
239 Цикл — for (std::uint16_t lod = {}; lod < lodCount; ++lod)
240   Объявляет — const auto jointIndices = reader->getJointIndicesForLOD(lod);
241   Объявляет — const auto mlJointsInputIndices = reader->getMLJointsInputIndices();
242   Объявляет — const auto mlJointsOutputIndices = reader->getMLJointsOutputIndices();
243   Вызывает assert(mlJointsInputIndices.size() == mlJointsOutputIndices.size())
245   Вызывает inputIndices[lod].reserve(mlJointsInputIndices.size())
246   Вызывает outputIndices[lod].reserve(mlJointsOutputIndices.size())
247   Вызывает inputRotationBaseIndices[lod].reserve(mlJointsInputIndices.size())
248   Вызывает outputRotationBaseIndices[lod].reserve(mlJointsOutputIndices.size())
249   Вызывает uniqueTranslationBaseIndices[lod].reserve(mlJointsInputIndices.size())
250   Вызывает uniqueRotationBaseIndices[lod].reserve(mlJointsInputIndices.size())
251   Вызывает uniqueScaleBaseIndices[lod].reserve(mlJointsInputIndices.size())
253   Цикл — for (std::size_t mi = {}; mi < mlJointsOutputIndices.size(); ++mi)
254     Объявляет — const auto outputControlIndex = mlJointsInputIndices[mi];
255     Объявляет — const auto jointAttrIndex = mlJointsOutputIndices[mi];
256     Если (isJointInLOD(jointAttrIndex, inputJointAttrCount, jointIndices))
257       Если (isRotationAttribute(jointAttrIndex))
258         Вызывает inputRotationBaseIndices[lod].push_back(outputControlIndex)
259         Вызывает outputRotationBaseIndices[lod].push_back(jointAttrIndex)
260       Иначе
261         Вызывает inputIndices[lod].push_back(outputControlIndex)
262         Вызывает outputIndices[lod].push_back(jointAttrIndex)
263         Если (isCoordinateSystemSpecified)
264           Если (isBaseTranslationAttribute(jointAttrIndex))
265             Вызывает uniqueTranslationBaseIndices[lod].push_back(outputControlIndex)
266           Иначе
266             Если (isBaseScaleAttribute(jointAttrIndex))
267               Вызывает uniqueScaleBaseIndices[lod].push_back(outputControlIndex)
274   Вызывает remapIndices(lod)
275   Если (isCoordinateSystemSpecified)
276     Записывает в uniqueRotationBaseIndices[lod] значение inputRotationBaseIndices[lod]
277     Вызывает deduplicate(uniqueRotationBaseIndices[lod])
278     Вызывает deduplicate(uniqueTranslationBaseIndices[lod])
279     Вызывает deduplicate(uniqueScaleBaseIndices[lod])
```

<a id="sym-90148"></a>

## rl4::ml::MLJointsBuilder::fillStorage::__anonc64fe6d00202

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.cpp, строка 105 · function

```
rl4::ml::MLJointsBuilder::fillStorage::__anonc64fe6d00202()
```

Лямбда AST · строки 105–119

```
105 Захват лямбды — [this, reader]
106 Объявляет — const auto paramKeys = reader->getMLJointsParameterKeys();
107 Объявляет — const auto paramValues = reader->getMLJointsParameterValues();
108 Цикл — for (std::size_t i = {}; i < paramKeys.size(); ++i)
109   Если (paramKeys[i] == static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointRotationType))
110     Объявляет — const auto rotationType = static_cast<dna::RotationRepresentation>(paramValues[i]);
111     Если (rotationType == dna::RotationRepresentation::EulerAngles)
112       Возвращает RotationType::EulerAngles
113     Иначе
113       Если (rotationType == dna::RotationRepresentation::Quaternion)
114         Возвращает RotationType::Quaternions
118 Возвращает config.rotationType
```

<a id="sym-90149"></a>

## rl4::ml::MLJointsBuilder::fillStorage::__anonc64fe6d00302

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.cpp, строка 121 · function

```
rl4::ml::MLJointsBuilder::fillStorage::__anonc64fe6d00302()
```

Лямбда AST · строки 121–138

```
121 Захват лямбды — [reader]
122 Объявляет — const auto paramKeys = reader->getMLJointsParameterKeys();
123 Объявляет — const auto paramValues = reader->getMLJointsParameterValues();
124 Объявляет — tdm::coord_sys coordSys = {};
125 Цикл — for (std::size_t i = {}; i < paramKeys.size(); ++i)
126   Объявляет — const auto xAxis = static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointCoordinateSystemAxisX);
127   Объявляет — const auto yAxis = static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointCoordinateSystemAxisY);
128   Объявляет — const auto zAxis = static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointCoordinateSystemAxisZ);
129   Если (paramKeys[i] == xAxis)
130     Записывает в coordSys.x значение static_cast<tdm::axis_dir>(paramValues[i])
131   Иначе
131     Если (paramKeys[i] == yAxis)
132       Записывает в coordSys.y значение static_cast<tdm::axis_dir>(paramValues[i])
133     Иначе
133       Если (paramKeys[i] == zAxis)
134         Записывает в coordSys.z значение static_cast<tdm::axis_dir>(paramValues[i])
137 Возвращает coordSys
```

<a id="sym-90150"></a>

## rl4::ml::MLJointsBuilder::fillStorage::__anonc64fe6d00402

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.cpp, строка 140 · function

```
rl4::ml::MLJointsBuilder::fillStorage::__anonc64fe6d00402()
```

Лямбда AST · строки 140–157

```
140 Захват лямбды — [reader]
141 Объявляет — const auto paramKeys = reader->getMLJointsParameterKeys();
142 Объявляет — const auto paramValues = reader->getMLJointsParameterValues();
143 Объявляет — tdm::rot_sign rotSigns = {};
144 Цикл — for (std::size_t i = {}; i < paramKeys.size(); ++i)
145   Объявляет — const auto xAxis = static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointRotationSignAxisX);
146   Объявляет — const auto yAxis = static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointRotationSignAxisY);
147   Объявляет — const auto zAxis = static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointRotationSignAxisZ);
148   Если (paramKeys[i] == xAxis)
149     Записывает в rotSigns.x значение (paramValues[i] == 1 ? tdm::rot_dir::positive : tdm::rot_dir::negative)
150   Иначе
150     Если (paramKeys[i] == yAxis)
151       Записывает в rotSigns.y значение (paramValues[i] == 1 ? tdm::rot_dir::positive : tdm::rot_dir::negative)
152     Иначе
152       Если (paramKeys[i] == zAxis)
153         Записывает в rotSigns.z значение (paramValues[i] == 1 ? tdm::rot_dir::positive : tdm::rot_dir::negative)
156 Возвращает rotSigns
```

<a id="sym-90151"></a>

## rl4::ml::MLJointsBuilder::fillStorage::__anonc64fe6d00502

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.cpp, строка 159 · function

```
rl4::ml::MLJointsBuilder::fillStorage::__anonc64fe6d00502()
```

Лямбда AST · строки 159–168

```
159 Захват лямбды — [reader]
160 Объявляет — const auto paramKeys = reader->getMLJointsParameterKeys();
161 Объявляет — const auto paramValues = reader->getMLJointsParameterValues();
162 Цикл — for (std::size_t i = {}; i < paramKeys.size(); ++i)
163   Если (paramKeys[i] == static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointRotationSequence))
164     Возвращает static_cast<tdm::rot_seq>(paramValues[i])
167 Возвращает tdm::rot_seq{}
```

<a id="sym-90152"></a>

## rl4::ml::MLJointsBuilder::fillStorage::__anonc64fe6d00602

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.cpp, строка 170 · function

```
rl4::ml::MLJointsBuilder::fillStorage::__anonc64fe6d00602()
```

Лямбда AST · строки 170–185

```
170 Захват лямбды — [reader]
171 Объявляет — const auto paramKeys = reader->getMLJointsParameterKeys();
172 Объявляет — bool isCoordSysSpecified = true;
173 Объявляет — const std::uint16_t expectedKeys[] = { static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointCoordinateSystemAxisX), static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointCoordinateSystemAxisY), static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointCoordinateSystemAxisZ), static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointRotationSignAxisX), static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointRotationSignAxisY), static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointRotationSignAxisZ), static_cast<std::uint16_t>(dna::MachineLearnedBehaviorParameterKey::JointRotationSequence)};
181 Цикл — for (std::size_t i = {}; i < sizeof(expectedKeys) / sizeof(*expectedKeys); ++i)
182   Записывает в isCoordSysSpecified значение isCoordSysSpecified && extd::contains(paramKeys, expectedKeys[i])
184 Возвращает isCoordSysSpecified
```

<a id="sym-90153"></a>

## rl4::ml::MLJointsBuilder::fillStorage::__anonc64fe6d00702

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.cpp, строка 208 · function

```
rl4::ml::MLJointsBuilder::fillStorage::__anonc64fe6d00702(std::uint16_t outputIndex)
```

Лямбда AST · строки 208–212

```
208 Захват лямбды — [this]
209 Объявляет — const auto relTranslationStartIndex = static_cast<std::uint16_t>(0);
210 Объявляет — const auto relAttrIndex = outputIndex % inputJointAttrCount;
211 Возвращает (relAttrIndex == relTranslationStartIndex)
```

<a id="sym-90154"></a>

## rl4::ml::MLJointsBuilder::fillStorage::__anonc64fe6d00802

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.cpp, строка 214 · function

```
rl4::ml::MLJointsBuilder::fillStorage::__anonc64fe6d00802(std::uint16_t outputIndex)
```

Лямбда AST · строки 214–220

```
214 Захват лямбды — [this]
215 Объявляет — const auto relRotationStartIndex = static_cast<std::uint16_t>(mlTranslationType);
216 Объявляет — const auto relRotationEndIndex = static_cast<std::uint16_t>(relRotationStartIndex + static_cast<std::uint16_t>(mlRotationType));
218 Объявляет — const auto relAttrIndex = outputIndex % inputJointAttrCount;
219 Возвращает (relAttrIndex >= relRotationStartIndex) && (relAttrIndex < relRotationEndIndex)
```

<a id="sym-90155"></a>

## rl4::ml::MLJointsBuilder::fillStorage::__anonc64fe6d00902

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.cpp, строка 222 · function

```
rl4::ml::MLJointsBuilder::fillStorage::__anonc64fe6d00902(std::uint16_t outputIndex)
```

Лямбда AST · строки 222–227

```
222 Захват лямбды — [this]
223 Объявляет — const auto relScaleStartIndex = static_cast<std::uint16_t>(static_cast<std::uint16_t>(mlTranslationType) + static_cast<std::uint16_t>(mlRotationType));
225 Объявляет — const auto relAttrIndex = outputIndex % inputJointAttrCount;
226 Возвращает (relAttrIndex == relScaleStartIndex)
```

<a id="sym-90156"></a>

## rl4::ml::MLJointsBuilder::fillStorage::__anonc64fe6d00a02

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.cpp, строка 229 · function

```
rl4::ml::MLJointsBuilder::fillStorage::__anonc64fe6d00a02(std::uint16_t outputIndex, std::uint16_t attrCount, ConstArrayView<std::uint16_t> jointIndices)
```

Лямбда AST · строки 229–232

```
229 Захват лямбды — []
230 Объявляет — const auto jointIndex = outputIndex / attrCount;
231 Возвращает std::find(jointIndices.begin(), jointIndices.end(), jointIndex) != jointIndices.end()
```

<a id="sym-90157"></a>

## rl4::ml::MLJointsBuilder::fillStorage::__anonc64fe6d00b02

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.cpp, строка 234 · function

```
rl4::ml::MLJointsBuilder::fillStorage::__anonc64fe6d00b02(Vector<std::uint16_t>& indices)
```

Лямбда AST · строки 234–237

```
234 Захват лямбды — []
235 Вызывает std::sort(indices.begin(), indices.end())
236 Вызывает indices.erase(std::unique(indices.begin(), indices.end()), indices.end())
```

<a id="sym-90158"></a>

## rl4::ml::MLJointsBuilder::registerControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.cpp, строка 284 · function

```
void rl4::ml::MLJointsBuilder::registerControls(Controls * controls)
```

AST · строки 284–289

```
285 Цикл — for (std::uint16_t lod = {}; lod < static_cast<std::uint16_t>(inputIndices.size()); ++lod)
286   Вызывает controls->registerControls(lod, inputIndices[lod])
287   Вызывает controls->registerControls(lod, inputRotationBaseIndices[lod])
```

<a id="sym-90159"></a>

## rl4::ml::MLJointsEvaluatorFactory::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.cpp, строка 293 · function

```
JointsEvaluator::Pointer rl4::ml::MLJointsEvaluatorFactory::operator ()(RotationType targetRotationType,RotationType mlRotationType,tdm::rot_seq rotationSequence,dna::RotationUnit rotationUnit,Matrix<std::uint16_t> && inputIndices,Matrix<std::uint16_t> && outputIndices,Matrix<std::uint16_t> && inputRotationBaseIndices,Matrix<std::uint16_t> && outputRotationBaseIndices,Matrix<std::uint16_t> && uniqueTranslationBaseIndices,Matrix<std::uint16_t> && uniqueRotationBaseIndices,Matrix<std::uint16_t> && uniqueScaleBaseIndices,tdm::fmat3 changeOfBasis,tdm::rot_seq srcSeq,tdm::rot_sign srcSigns,tdm::rot_seq dstSeq,tdm::rot_sign dstSigns,MemoryResource * memRes)
```

AST · строки 293–1356

```
311 Объявляет — const bool isCoordSysTransformed = !(changeOfBasis == tdm::fmat3::identity() && srcSeq == dstSeq && srcSigns == dstSigns);
313 Если (targetRotationType == mlRotationType)
314   Если (isCoordSysTransformed)
315     Если (targetRotationType == RotationType::EulerAngles)
316       Если (rotationUnit == dna::RotationUnit::degrees)
317         Операция — using MLJE = MLJointsEvaluator<TranslationTransformer, EulerAnglesTransformer<tdm::fdeg>, ScaleTransformer, NoopAdapter>;
321         Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
322         Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, NoopAdapter{dstSigns}, nullptr)
336       Иначе
337         Операция — using MLJE = MLJointsEvaluator<TranslationTransformer, EulerAnglesTransformer<tdm::frad>, ScaleTransformer, NoopAdapter>;
341         Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
342         Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, NoopAdapter{dstSigns}, nullptr)
357     Иначе
358       Операция — using MLJE = MLJointsEvaluator<TranslationTransformer, QuaternionTransformer, ScaleTransformer, NoopAdapter>;
359       Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
360       Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, NoopAdapter{dstSigns}, nullptr)
375   Иначе
376     Операция — using MLJE = MLJointsEvaluator<NoopTransformer, NoopTransformer, NoopTransformer, NoopAdapter>;
377     Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
378     Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, NoopAdapter{dstSigns}, nullptr)
395 Ветка препроцессора — #ifdef RL_BUILD_WITH_XYZ_ROTATION_ORDER
396   Если (rotationSequence == tdm::rot_seq::xyz)
397     Если (rotationUnit == dna::RotationUnit::degrees)
398       Если (targetRotationType == RotationType::EulerAngles)
399         Операция — using Q2E = QuaternionsToEulerAngles<tdm::fdeg, tdm::rot_seq::xyz>;
400         Если (isCoordSysTransformed)
401           Операция — using MLJE = MLJointsEvaluator<TranslationTransformer, QuaternionTransformer, ScaleTransformer, Q2E>;
402           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
403           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, Q2E{dstSigns}, nullptr)
417         Иначе
418           Операция — using MLJE = MLJointsEvaluator<NoopTransformer, NoopTransformer, NoopTransformer, Q2E>;
419           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
420           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, Q2E{dstSigns}, nullptr)
435       Иначе
436         Операция — using E2Q = EulerAnglesToQuaternions<tdm::fdeg, tdm::rot_seq::xyz>;
437         Если (isCoordSysTransformed)
438           Операция — using MLJE = MLJointsEvaluator<TranslationTransformer, EulerAnglesTransformer<tdm::fdeg>, ScaleTransformer, E2Q>;
440           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
441           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, E2Q{dstSigns}, nullptr)
455         Иначе
456           Операция — using MLJE = MLJointsEvaluator<NoopTransformer, NoopTransformer, NoopTransformer, E2Q>;
457           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
458           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, E2Q{dstSigns}, nullptr)
474     Иначе
475       Если (targetRotationType == RotationType::EulerAngles)
476         Операция — using Q2E = QuaternionsToEulerAngles<tdm::frad, tdm::rot_seq::xyz>;
477         Если (isCoordSysTransformed)
478           Операция — using MLJE = MLJointsEvaluator<TranslationTransformer, QuaternionTransformer, ScaleTransformer, Q2E>;
479           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
480           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, Q2E{dstSigns}, nullptr)
494         Иначе
495           Операция — using MLJE = MLJointsEvaluator<NoopTransformer, NoopTransformer, NoopTransformer, Q2E>;
496           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
497           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, Q2E{dstSigns}, nullptr)
512       Иначе
513         Операция — using E2Q = EulerAnglesToQuaternions<tdm::frad, tdm::rot_seq::xyz>;
514         Если (isCoordSysTransformed)
515           Операция — using MLJE = MLJointsEvaluator<TranslationTransformer, EulerAnglesTransformer<tdm::frad>, ScaleTransformer, E2Q>;
517           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
518           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, E2Q{dstSigns}, nullptr)
532         Иначе
533           Операция — using MLJE = MLJointsEvaluator<NoopTransformer, NoopTransformer, NoopTransformer, E2Q>;
534           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
535           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, E2Q{dstSigns}, nullptr)
555 Ветка препроцессора — #ifdef RL_BUILD_WITH_XZY_ROTATION_ORDER
556   Если (rotationSequence == tdm::rot_seq::xzy)
557     Если (rotationUnit == dna::RotationUnit::degrees)
558       Если (targetRotationType == RotationType::EulerAngles)
559         Операция — using Q2E = QuaternionsToEulerAngles<tdm::fdeg, tdm::rot_seq::xzy>;
560         Если (isCoordSysTransformed)
561           Операция — using MLJE = MLJointsEvaluator<TranslationTransformer, QuaternionTransformer, ScaleTransformer, Q2E>;
562           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
563           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, Q2E{dstSigns}, nullptr)
577         Иначе
578           Операция — using MLJE = MLJointsEvaluator<NoopTransformer, NoopTransformer, NoopTransformer, Q2E>;
579           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
580           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, Q2E{dstSigns}, nullptr)
595       Иначе
596         Операция — using E2Q = EulerAnglesToQuaternions<tdm::fdeg, tdm::rot_seq::xzy>;
597         Если (isCoordSysTransformed)
598           Операция — using MLJE = MLJointsEvaluator<TranslationTransformer, EulerAnglesTransformer<tdm::fdeg>, ScaleTransformer, E2Q>;
600           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
601           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, E2Q{dstSigns}, nullptr)
615         Иначе
616           Операция — using MLJE = MLJointsEvaluator<NoopTransformer, NoopTransformer, NoopTransformer, E2Q>;
617           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
618           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, E2Q{dstSigns}, nullptr)
634     Иначе
635       Если (targetRotationType == RotationType::EulerAngles)
636         Операция — using Q2E = QuaternionsToEulerAngles<tdm::frad, tdm::rot_seq::xzy>;
637         Если (isCoordSysTransformed)
638           Операция — using MLJE = MLJointsEvaluator<TranslationTransformer, QuaternionTransformer, ScaleTransformer, Q2E>;
639           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
640           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, Q2E{dstSigns}, nullptr)
654         Иначе
655           Операция — using MLJE = MLJointsEvaluator<NoopTransformer, NoopTransformer, NoopTransformer, Q2E>;
656           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
657           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, Q2E{dstSigns}, nullptr)
672       Иначе
673         Операция — using E2Q = EulerAnglesToQuaternions<tdm::frad, tdm::rot_seq::xzy>;
674         Если (isCoordSysTransformed)
675           Операция — using MLJE = MLJointsEvaluator<TranslationTransformer, EulerAnglesTransformer<tdm::frad>, ScaleTransformer, E2Q>;
677           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
678           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, E2Q{dstSigns}, nullptr)
692         Иначе
693           Операция — using MLJE = MLJointsEvaluator<NoopTransformer, NoopTransformer, NoopTransformer, E2Q>;
694           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
695           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, E2Q{dstSigns}, nullptr)
715 Ветка препроцессора — #ifdef RL_BUILD_WITH_YXZ_ROTATION_ORDER
716   Если (rotationSequence == tdm::rot_seq::yxz)
717     Если (rotationUnit == dna::RotationUnit::degrees)
718       Если (targetRotationType == RotationType::EulerAngles)
719         Операция — using Q2E = QuaternionsToEulerAngles<tdm::fdeg, tdm::rot_seq::yxz>;
720         Если (isCoordSysTransformed)
721           Операция — using MLJE = MLJointsEvaluator<TranslationTransformer, QuaternionTransformer, ScaleTransformer, Q2E>;
722           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
723           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, Q2E{dstSigns}, nullptr)
737         Иначе
738           Операция — using MLJE = MLJointsEvaluator<NoopTransformer, NoopTransformer, NoopTransformer, Q2E>;
739           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
740           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, Q2E{dstSigns}, nullptr)
755       Иначе
756         Операция — using E2Q = EulerAnglesToQuaternions<tdm::fdeg, tdm::rot_seq::yxz>;
757         Если (isCoordSysTransformed)
758           Операция — using MLJE = MLJointsEvaluator<TranslationTransformer, EulerAnglesTransformer<tdm::fdeg>, ScaleTransformer, E2Q>;
760           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
761           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, E2Q{dstSigns}, nullptr)
775         Иначе
776           Операция — using MLJE = MLJointsEvaluator<NoopTransformer, NoopTransformer, NoopTransformer, E2Q>;
777           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
778           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, E2Q{dstSigns}, nullptr)
794     Иначе
795       Если (targetRotationType == RotationType::EulerAngles)
796         Операция — using Q2E = QuaternionsToEulerAngles<tdm::frad, tdm::rot_seq::yxz>;
797         Если (isCoordSysTransformed)
798           Операция — using MLJE = MLJointsEvaluator<TranslationTransformer, QuaternionTransformer, ScaleTransformer, Q2E>;
799           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
800           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, Q2E{dstSigns}, nullptr)
814         Иначе
815           Операция — using MLJE = MLJointsEvaluator<NoopTransformer, NoopTransformer, NoopTransformer, Q2E>;
816           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
817           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, Q2E{dstSigns}, nullptr)
832       Иначе
833         Операция — using E2Q = EulerAnglesToQuaternions<tdm::frad, tdm::rot_seq::yxz>;
834         Если (isCoordSysTransformed)
835           Операция — using MLJE = MLJointsEvaluator<TranslationTransformer, EulerAnglesTransformer<tdm::frad>, ScaleTransformer, E2Q>;
837           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
838           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, E2Q{dstSigns}, nullptr)
852         Иначе
853           Операция — using MLJE = MLJointsEvaluator<NoopTransformer, NoopTransformer, NoopTransformer, E2Q>;
854           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
855           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, E2Q{dstSigns}, nullptr)
875 Ветка препроцессора — #ifdef RL_BUILD_WITH_YZX_ROTATION_ORDER
876   Если (rotationSequence == tdm::rot_seq::yzx)
877     Если (rotationUnit == dna::RotationUnit::degrees)
878       Если (targetRotationType == RotationType::EulerAngles)
879         Операция — using Q2E = QuaternionsToEulerAngles<tdm::fdeg, tdm::rot_seq::yzx>;
880         Если (isCoordSysTransformed)
881           Операция — using MLJE = MLJointsEvaluator<TranslationTransformer, QuaternionTransformer, ScaleTransformer, Q2E>;
882           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
883           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, Q2E{dstSigns}, nullptr)
897         Иначе
898           Операция — using MLJE = MLJointsEvaluator<NoopTransformer, NoopTransformer, NoopTransformer, Q2E>;
899           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
900           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, Q2E{dstSigns}, nullptr)
915       Иначе
916         Операция — using E2Q = EulerAnglesToQuaternions<tdm::fdeg, tdm::rot_seq::yzx>;
917         Если (isCoordSysTransformed)
918           Операция — using MLJE = MLJointsEvaluator<TranslationTransformer, EulerAnglesTransformer<tdm::fdeg>, ScaleTransformer, E2Q>;
920           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
921           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, E2Q{dstSigns}, nullptr)
935         Иначе
936           Операция — using MLJE = MLJointsEvaluator<NoopTransformer, NoopTransformer, NoopTransformer, E2Q>;
937           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
938           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, E2Q{dstSigns}, nullptr)
954     Иначе
955       Если (targetRotationType == RotationType::EulerAngles)
956         Операция — using Q2E = QuaternionsToEulerAngles<tdm::frad, tdm::rot_seq::yzx>;
957         Если (isCoordSysTransformed)
958           Операция — using MLJE = MLJointsEvaluator<TranslationTransformer, QuaternionTransformer, ScaleTransformer, Q2E>;
959           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
960           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, Q2E{dstSigns}, nullptr)
974         Иначе
975           Операция — using MLJE = MLJointsEvaluator<NoopTransformer, NoopTransformer, NoopTransformer, Q2E>;
976           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
977           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, Q2E{dstSigns}, nullptr)
992       Иначе
993         Операция — using E2Q = EulerAnglesToQuaternions<tdm::frad, tdm::rot_seq::yzx>;
994         Если (isCoordSysTransformed)
995           Операция — using MLJE = MLJointsEvaluator<TranslationTransformer, EulerAnglesTransformer<tdm::frad>, ScaleTransformer, E2Q>;
997           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
998           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, E2Q{dstSigns}, nullptr)
1012         Иначе
1013           Операция — using MLJE = MLJointsEvaluator<NoopTransformer, NoopTransformer, NoopTransformer, E2Q>;
1014           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
1015           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, E2Q{dstSigns}, nullptr)
1035 Ветка препроцессора — #ifdef RL_BUILD_WITH_ZXY_ROTATION_ORDER
1036   Если (rotationSequence == tdm::rot_seq::zxy)
1037     Если (rotationUnit == dna::RotationUnit::degrees)
1038       Если (targetRotationType == RotationType::EulerAngles)
1039         Операция — using Q2E = QuaternionsToEulerAngles<tdm::fdeg, tdm::rot_seq::zxy>;
1040         Если (isCoordSysTransformed)
1041           Операция — using MLJE = MLJointsEvaluator<TranslationTransformer, QuaternionTransformer, ScaleTransformer, Q2E>;
1042           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
1043           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, Q2E{dstSigns}, nullptr)
1057         Иначе
1058           Операция — using MLJE = MLJointsEvaluator<NoopTransformer, NoopTransformer, NoopTransformer, Q2E>;
1059           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
1060           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, Q2E{dstSigns}, nullptr)
1075       Иначе
1076         Операция — using E2Q = EulerAnglesToQuaternions<tdm::fdeg, tdm::rot_seq::zxy>;
1077         Если (isCoordSysTransformed)
1078           Операция — using MLJE = MLJointsEvaluator<TranslationTransformer, EulerAnglesTransformer<tdm::fdeg>, ScaleTransformer, E2Q>;
1080           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
1081           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, E2Q{dstSigns}, nullptr)
1095         Иначе
1096           Операция — using MLJE = MLJointsEvaluator<NoopTransformer, NoopTransformer, NoopTransformer, E2Q>;
1097           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
1098           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, E2Q{dstSigns}, nullptr)
1114     Иначе
1115       Если (targetRotationType == RotationType::EulerAngles)
1116         Операция — using Q2E = QuaternionsToEulerAngles<tdm::frad, tdm::rot_seq::zxy>;
1117         Если (isCoordSysTransformed)
1118           Операция — using MLJE = MLJointsEvaluator<TranslationTransformer, QuaternionTransformer, ScaleTransformer, Q2E>;
1119           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
1120           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, Q2E{dstSigns}, nullptr)
1134         Иначе
1135           Операция — using MLJE = MLJointsEvaluator<NoopTransformer, NoopTransformer, NoopTransformer, Q2E>;
1136           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
1137           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, Q2E{dstSigns}, nullptr)
1152       Иначе
1153         Операция — using E2Q = EulerAnglesToQuaternions<tdm::frad, tdm::rot_seq::zxy>;
1154         Если (isCoordSysTransformed)
1155           Операция — using MLJE = MLJointsEvaluator<TranslationTransformer, EulerAnglesTransformer<tdm::frad>, ScaleTransformer, E2Q>;
1157           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
1158           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, E2Q{dstSigns}, nullptr)
1172         Иначе
1173           Операция — using MLJE = MLJointsEvaluator<NoopTransformer, NoopTransformer, NoopTransformer, E2Q>;
1174           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
1175           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, E2Q{dstSigns}, nullptr)
1195 Ветка препроцессора — #ifdef RL_BUILD_WITH_ZYX_ROTATION_ORDER
1196   Если (rotationSequence == tdm::rot_seq::zyx)
1197     Если (rotationUnit == dna::RotationUnit::degrees)
1198       Если (targetRotationType == RotationType::EulerAngles)
1199         Операция — using Q2E = QuaternionsToEulerAngles<tdm::fdeg, tdm::rot_seq::zyx>;
1200         Если (isCoordSysTransformed)
1201           Операция — using MLJE = MLJointsEvaluator<TranslationTransformer, QuaternionTransformer, ScaleTransformer, Q2E>;
1202           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
1203           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, Q2E{dstSigns}, nullptr)
1217         Иначе
1218           Операция — using MLJE = MLJointsEvaluator<NoopTransformer, NoopTransformer, NoopTransformer, Q2E>;
1219           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
1220           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, Q2E{dstSigns}, nullptr)
1235       Иначе
1236         Операция — using E2Q = EulerAnglesToQuaternions<tdm::fdeg, tdm::rot_seq::zyx>;
1237         Если (isCoordSysTransformed)
1238           Операция — using MLJE = MLJointsEvaluator<TranslationTransformer, EulerAnglesTransformer<tdm::fdeg>, ScaleTransformer, E2Q>;
1240           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
1241           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, E2Q{dstSigns}, nullptr)
1255         Иначе
1256           Операция — using MLJE = MLJointsEvaluator<NoopTransformer, NoopTransformer, NoopTransformer, E2Q>;
1257           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
1258           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, E2Q{dstSigns}, nullptr)
1274     Иначе
1275       Если (targetRotationType == RotationType::EulerAngles)
1276         Операция — using Q2E = QuaternionsToEulerAngles<tdm::frad, tdm::rot_seq::zyx>;
1277         Если (isCoordSysTransformed)
1278           Операция — using MLJE = MLJointsEvaluator<TranslationTransformer, QuaternionTransformer, ScaleTransformer, Q2E>;
1279           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
1280           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, Q2E{dstSigns}, nullptr)
1294         Иначе
1295           Операция — using MLJE = MLJointsEvaluator<NoopTransformer, NoopTransformer, NoopTransformer, Q2E>;
1296           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
1297           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, Q2E{dstSigns}, nullptr)
1312       Иначе
1313         Операция — using E2Q = EulerAnglesToQuaternions<tdm::frad, tdm::rot_seq::zyx>;
1314         Если (isCoordSysTransformed)
1315           Операция — using MLJE = MLJointsEvaluator<TranslationTransformer, EulerAnglesTransformer<tdm::frad>, ScaleTransformer, E2Q>;
1317           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
1318           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, E2Q{dstSigns}, nullptr)
1332         Иначе
1333           Операция — using MLJE = MLJointsEvaluator<NoopTransformer, NoopTransformer, NoopTransformer, E2Q>;
1334           Объявляет — auto factory = UniqueInstance<MLJE, JointsEvaluator>::with(memRes);
1335           Возвращает factory.create(std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, E2Q{dstSigns}, nullptr)
1355 Возвращает nullptr
```

<a id="sym-90160"></a>

## rl4::ml::MLJointsBuilder::build

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.cpp, строка 1359 · function

```
JointsEvaluator::Pointer rl4::ml::MLJointsBuilder::build()
```

AST · строки 1359–1403

```
1360 Объявляет — const auto targetRotationType = config.rotationType;
1361 Объявляет — const EvaluatorType type = (meta->initializationMethod == InitializationMethod::Restore) ? meta->popFrontEvaluator() : EvaluatorType::Auto;
1364 Объявляет — const bool isMLDataEmpty = [this]() { assert(inputIndices.size() == outputIndices.size()); bool empty = true; for (std::size_t lod = {}; lod < inputIndices.size(); ++lod) { empty = empty && (inputIndices[lod].empty() && outputIndices[lod].empty()); } return empty; }();
1373 Если ((type == EvaluatorType::Null) || ((type == EvaluatorType::Auto) && isMLDataEmpty))
1374   Вызывает meta->pushBackEvaluator(EvaluatorType::Null)
1375   Возвращает UniqueInstance<JointsNullEvaluator, JointsEvaluator>::with(memRes).create()
1378 Объявляет — auto evaluator = MLJointsEvaluatorFactory()(targetRotationType, mlRotationType, meta->rotationSequence, rotationUnit, std::move(inputIndices), std::move(outputIndices), std::move(inputRotationBaseIndices), std::move(outputRotationBaseIndices), std::move(uniqueTranslationBaseIndices), std::move(uniqueRotationBaseIndices), std::move(uniqueScaleBaseIndices), changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns, memRes);
1396 Если (evaluator == nullptr)
1397   Вызывает meta->pushBackEvaluator(EvaluatorType::Null)
1398   Возвращает UniqueInstance<JointsNullEvaluator, JointsEvaluator>::with(memRes).create()
1401 Вызывает meta->pushBackEvaluator(EvaluatorType::Concrete)
1402 Возвращает evaluator
```

<a id="sym-90161"></a>

## rl4::ml::MLJointsBuilder::build::__anonc64fe6d00c02

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.cpp, строка 1364 · function

```
rl4::ml::MLJointsBuilder::build::__anonc64fe6d00c02()
```

Лямбда AST · строки 1364–1371

```
1364 Захват лямбды — [this]
1365 Вызывает assert(inputIndices.size() == outputIndices.size())
1366 Объявляет — bool empty = true;
1367 Цикл — for (std::size_t lod = {}; lod < inputIndices.size(); ++lod)
1368   Записывает в empty значение empty && (inputIndices[lod].empty() && outputIndices[lod].empty())
1370 Возвращает empty
```

<a id="sym-90162"></a>

## rl4::ml::MLJointsBuilder::MLJointsBuilder

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.h, строка 21 · prototype

```
rl4::ml::MLJointsBuilder::MLJointsBuilder(const Configuration & config_,RigMetadata * meta_,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0091.md#sym-90141)

<a id="sym-90163"></a>

## rl4::ml::MLJointsBuilder::computeStorageRequirements

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.h, строка 22 · prototype

```
void rl4::ml::MLJointsBuilder::computeStorageRequirements()
```

[Разбор связанной реализации](symbols-0091.md#sym-90142)

<a id="sym-90164"></a>

## rl4::ml::MLJointsBuilder::computeStorageRequirements

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.h, строка 23 · prototype

```
void rl4::ml::MLJointsBuilder::computeStorageRequirements(const JointBehaviorFilter & source)
```

[Разбор связанной реализации](symbols-0091.md#sym-90143)

<a id="sym-90165"></a>

## rl4::ml::MLJointsBuilder::allocateStorage

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.h, строка 24 · prototype

```
void rl4::ml::MLJointsBuilder::allocateStorage(const JointBehaviorFilter & source)
```

[Разбор связанной реализации](symbols-0091.md#sym-90144)

<a id="sym-90166"></a>

## rl4::ml::MLJointsBuilder::fillStorage

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.h, строка 25 · prototype

```
void rl4::ml::MLJointsBuilder::fillStorage(const JointBehaviorFilter & source)
```

[Разбор связанной реализации](symbols-0091.md#sym-90147)

<a id="sym-90167"></a>

## rl4::ml::MLJointsBuilder::registerControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.h, строка 26 · prototype

```
void rl4::ml::MLJointsBuilder::registerControls(Controls * controls)
```

[Разбор связанной реализации](symbols-0091.md#sym-90158)

<a id="sym-90168"></a>

## rl4::ml::MLJointsBuilder::build

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.h, строка 27 · prototype

```
JointsEvaluator::Pointer rl4::ml::MLJointsBuilder::build()
```

[Разбор связанной реализации](symbols-0091.md#sym-90160)

<a id="sym-90169"></a>

## rl4::ml::MLJointsBuilder::remapIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilder.h, строка 30 · prototype

```
void rl4::ml::MLJointsBuilder::remapIndices(std::uint16_t lod)
```

[Разбор связанной реализации](symbols-0091.md#sym-90145)

<a id="sym-90170"></a>

## rl4::MLJointsBuilderFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilderFactory.cpp, строка 10 · function

```
UniqueInstance<JointsBuilder>::PointerType rl4::MLJointsBuilderFactory::create(const Configuration & config,RigMetadata * meta,MemoryResource * memRes)
```

AST · строки 10–14

```
13 Возвращает UniqueInstance<ml::MLJointsBuilder, JointsBuilder>::with(memRes).create(config, meta, memRes)
```

<a id="sym-90171"></a>

## rl4::MLJointsBuilderFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsBuilderFactory.h, строка 12 · prototype

```
UniqueInstance<JointsBuilder>::PointerType rl4::MLJointsBuilderFactory::create(const Configuration & config,RigMetadata * meta,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90170)

<a id="sym-90172"></a>

## rl4::ml::MLJointsEvaluator::MLJointsEvaluator

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsEvaluator.h, строка 23 · function

```
rl4::ml::MLJointsEvaluator::MLJointsEvaluator(Matrix<std::uint16_t> && inputIndices_,Matrix<std::uint16_t> && outputIndices_,Matrix<std::uint16_t> && inputRotationBaseIndices_,Matrix<std::uint16_t> && outputRotationBaseIndices_,Matrix<std::uint16_t> && uniqueTranslationBaseIndices_,Matrix<std::uint16_t> && uniqueRotationBaseIndices_,Matrix<std::uint16_t> && uniqueScaleBaseIndices_,const tdm::fmat3 & changeOfBasis_,tdm::rot_seq srcSeq_,tdm::rot_sign srcSigns_,tdm::rot_seq dstSeq_,tdm::rot_sign dstSigns_,TRotationAdapter && rotationAdapter_,JointsOutputInstance::Factory instanceFactory_)
```

AST · строки 23–51

```
36 Инициализирует — : inputIndices{std::move(inputIndices_)}, outputIndices{std::move(outputIndices_)}, inputRotationBaseIndices{std::move(inputRotationBaseIndices_)}, outputRotationBaseIndices{std::move(outputRotationBaseIndices_)}, uniqueTranslationBaseIndices{std::move(uniqueTranslationBaseIndices_)}, uniqueRotationBaseIndices{std::move(uniqueRotationBaseIndices_)}, uniqueScaleBaseIndices{std::move(uniqueScaleBaseIndices_)}, changeOfBasis{std::move(changeOfBasis_)}, srcSeq{std::move(srcSeq_)}, srcSigns{std::move(srcSigns_)}, dstSeq{std::move(dstSeq_)}, dstSigns{std::move(dstSigns_)}, rotationAdapter{std::move(rotationAdapter_)}, instanceFactory{instanceFactory_}
50 Пустое тело функции.
```

<a id="sym-90173"></a>

## rl4::ml::MLJointsEvaluator::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsEvaluator.h, строка 53 · function

```
JointsOutputInstance::Pointer rl4::ml::MLJointsEvaluator::createInstance(MemoryResource * instanceMemRes) const
```

Возвращает результат instanceFactory с аргументами instanceMemRes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–55

```
54 Возвращает instanceFactory(instanceMemRes)
```

<a id="sym-90174"></a>

## rl4::ml::MLJointsEvaluator::getJointDeltaValueCountForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsEvaluator.h, строка 57 · function

```
std::uint32_t rl4::ml::MLJointsEvaluator::getJointDeltaValueCountForLOD(std::uint16_t lod) const
```

AST · строки 57–60

```
58 Вызывает RL_UNUSED(lod)
59 Возвращает {}
```

<a id="sym-90175"></a>

## rl4::ml::MLJointsEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsEvaluator.h, строка 62 · function

```
void rl4::ml::MLJointsEvaluator::calculate(ControlsInputInstance * inputs,JointsOutputInstance * outputs,std::uint16_t lod) const
```

AST · строки 62–107

```
63 Вызывает assert(lod < inputIndices.size())
64 Вызывает assert(lod < outputIndices.size())
65 Вызывает assert(lod < inputRotationBaseIndices.size())
66 Вызывает assert(lod < outputRotationBaseIndices.size())
67 Вызывает assert(lod < uniqueTranslationBaseIndices.size())
68 Вызывает assert(lod < uniqueRotationBaseIndices.size())
69 Вызывает assert(lod < uniqueScaleBaseIndices.size())
70 Объявляет — const auto& inputIndicesForLOD = inputIndices[lod];
71 Объявляет — const auto& outputIndicesForLOD = outputIndices[lod];
72 Объявляет — const auto& inputRotationBaseIndicesForLOD = inputRotationBaseIndices[lod];
73 Объявляет — const auto& outputRotationBaseIndicesForLOD = outputRotationBaseIndices[lod];
74 Объявляет — const auto& uniqueTranslationBaseIndicesForLOD = uniqueTranslationBaseIndices[lod];
75 Объявляет — const auto& uniqueRotationBaseIndicesForLOD = uniqueRotationBaseIndices[lod];
76 Объявляет — const auto& uniqueScaleBaseIndicesForLOD = uniqueScaleBaseIndices[lod];
77 Объявляет — auto inputBuffer = inputs->getInputBuffer();
78 Объявляет — auto outputBuffer = outputs->getOutputBuffer();
80 Вызывает TTranslationTransformer::transform(inputBuffer, uniqueTranslationBaseIndicesForLOD, changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns)
87 Вызывает TRotationTransformer::transform(inputBuffer, uniqueRotationBaseIndicesForLOD, changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns)
94 Вызывает TScaleTransformer::transform(inputBuffer, uniqueScaleBaseIndicesForLOD, changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns)
102 Цикл — for (std::size_t i = {}; i < inputIndicesForLOD.size(); ++i)
103   Обновляет outputBuffer[outputIndicesForLOD[i]] операцией += с inputBuffer[inputIndicesForLOD[i]]
106 Вызывает rotationAdapter.adapt(inputBuffer, outputBuffer, inputRotationBaseIndicesForLOD, outputRotationBaseIndicesForLOD)
```

<a id="sym-90176"></a>

## rl4::ml::MLJointsEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsEvaluator.h, строка 109 · function

```
void rl4::ml::MLJointsEvaluator::calculate(ControlsInputInstance * inputs,JointsOutputInstance * outputs,std::uint16_t lod,std::uint16_t jointGroupIndex) const
```

AST · строки 109–116

```
114 Вызывает RL_UNUSED(jointGroupIndex)
115 Вызывает calculate(inputs, outputs, lod)
```

<a id="sym-90177"></a>

## rl4::ml::MLJointsEvaluator::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsEvaluator.h, строка 118 · function

```
void rl4::ml::MLJointsEvaluator::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

Передаёт управление archive с аргументами inputIndices, outputIndices, inputRotationBaseIndices, outputRotationBaseIndices, uniqueTranslationBaseIndices, uniqueRotationBaseIndices, uniqueScaleBaseIndices, changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns. Сам вызов записан как отдельная инструкция.

AST · строки 118–131

```
119 Вызывает archive(inputIndices, outputIndices, inputRotationBaseIndices, outputRotationBaseIndices, uniqueTranslationBaseIndices, uniqueRotationBaseIndices, uniqueScaleBaseIndices, changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns)
```

<a id="sym-90178"></a>

## rl4::ml::MLJointsEvaluator::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/MLJointsEvaluator.h, строка 133 · function

```
void rl4::ml::MLJointsEvaluator::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

Передаёт управление archive с аргументами inputIndices, outputIndices, inputRotationBaseIndices, outputRotationBaseIndices, uniqueTranslationBaseIndices, uniqueRotationBaseIndices, uniqueScaleBaseIndices, changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns. Сам вызов записан как отдельная инструкция.

AST · строки 133–146

```
134 Вызывает archive(inputIndices, outputIndices, inputRotationBaseIndices, outputRotationBaseIndices, uniqueTranslationBaseIndices, uniqueRotationBaseIndices, uniqueScaleBaseIndices, changeOfBasis, srcSeq, srcSigns, dstSeq, dstSigns)
```

<a id="sym-90179"></a>

## rl4::ml::NoopAdapter::adapt

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/RotationAdapters.h, строка 17 · function

```
FORCE_INLINE void rl4::ml::NoopAdapter::adapt(ConstArrayView<float> inputs,ArrayView<float> outputs,ConstArrayView<std::uint16_t> inputRotationBaseIndices,ConstArrayView<std::uint16_t> outputRotationBaseIndices) const
```

AST · строки 17–39

```
21 Цикл — for (std::size_t i = {}; i < inputRotationBaseIndices.size(); ++i)
22   Объявляет — const auto inputBaseIndex = inputRotationBaseIndices[i];
23   Объявляет — const auto outputBaseIndex = outputRotationBaseIndices[i];
24   Объявляет — const tdm::fquat q{inputs[inputBaseIndex + 0ul], inputs[inputBaseIndex + 1ul], inputs[inputBaseIndex + 2ul], inputs[inputBaseIndex + 3ul]};
28   Объявляет — const tdm::fquat nq = tdm::normalize(q);
29   Объявляет — const tdm::fquat oq{outputs[outputBaseIndex + 0ul], outputs[outputBaseIndex + 1ul], outputs[outputBaseIndex + 2ul], outputs[outputBaseIndex + 3ul]};
33   Объявляет — const tdm::fquat cq = nq * oq;
34   Записывает в outputs[outputBaseIndex + 0ul] значение cq.x
35   Записывает в outputs[outputBaseIndex + 1ul] значение cq.y
36   Записывает в outputs[outputBaseIndex + 2ul] значение cq.z
37   Записывает в outputs[outputBaseIndex + 3ul] значение cq.w
```

<a id="sym-90180"></a>

## rl4::ml::QuaternionsToEulerAngles::adapt

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/RotationAdapters.h, строка 49 · function

```
FORCE_INLINE void rl4::ml::QuaternionsToEulerAngles::adapt(ConstArrayView<float> inputs,ArrayView<float> outputs,ConstArrayView<std::uint16_t> inputRotationBaseIndices,ConstArrayView<std::uint16_t> outputRotationBaseIndices) const
```

AST · строки 49–66

```
53 Цикл — for (std::size_t i = {}; i < inputRotationBaseIndices.size(); ++i)
54   Объявляет — const auto inputBaseIndex = inputRotationBaseIndices[i];
55   Объявляет — const auto outputBaseIndex = outputRotationBaseIndices[i];
56   Объявляет — const tdm::fquat q{inputs[inputBaseIndex + 0ul], inputs[inputBaseIndex + 1ul], inputs[inputBaseIndex + 2ul], inputs[inputBaseIndex + 3ul]};
60   Объявляет — const tdm::fquat nq = tdm::normalize(q);
61   Объявляет — const tdm::frad3 e = nq.euler<Order>(rotationSigns);
62   Обновляет outputs[outputBaseIndex + 0ul] операцией += с TAngle{e[0]}.value
63   Обновляет outputs[outputBaseIndex + 1ul] операцией += с TAngle{e[1]}.value
64   Обновляет outputs[outputBaseIndex + 2ul] операцией += с TAngle{e[2]}.value
```

<a id="sym-90181"></a>

## rl4::ml::EulerAnglesToQuaternions::adapt

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/ml/RotationAdapters.h, строка 76 · function

```
FORCE_INLINE void rl4::ml::EulerAnglesToQuaternions::adapt(ConstArrayView<float> inputs,ArrayView<float> outputs,ConstArrayView<std::uint16_t> inputRotationBaseIndices,ConstArrayView<std::uint16_t> outputRotationBaseIndices) const
```

AST · строки 76–97

```
80 Цикл — for (std::size_t i = {}; i < inputRotationBaseIndices.size(); ++i)
81   Объявляет — const auto inputBaseIndex = inputRotationBaseIndices[i];
82   Объявляет — const auto outputBaseIndex = outputRotationBaseIndices[i];
83   Объявляет — tdm::frad3 euler{tdm::frad{TAngle{inputs[inputBaseIndex + 0ul]}}, tdm::frad{TAngle{inputs[inputBaseIndex + 1ul]}}, tdm::frad{TAngle{inputs[inputBaseIndex + 2ul]}}};
86   Объявляет — const tdm::fquat q = tdm::fquat::from_euler<Order>(euler, rotationSigns);
87   Объявляет — const tdm::fquat oq{outputs[outputBaseIndex + 0ul], outputs[outputBaseIndex + 1ul], outputs[outputBaseIndex + 2ul], outputs[outputBaseIndex + 3ul]};
91   Объявляет — const tdm::fquat cq = q * oq;
92   Записывает в outputs[outputBaseIndex + 0ul] значение cq.x
93   Записывает в outputs[outputBaseIndex + 1ul] значение cq.y
94   Записывает в outputs[outputBaseIndex + 2ul] значение cq.z
95   Записывает в outputs[outputBaseIndex + 3ul] значение cq.w
```

<a id="sym-90182"></a>

## rl4::JointGroup::JointGroup

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/JointGroup.h, строка 26 · function

```
rl4::JointGroup::JointGroup(MemoryResource * memRes)
```

AST · строки 26–33

```
26 Инициализирует — : values{memRes}, inputIndices{memRes}, outputIndices{memRes}, lods{memRes}, colCount{}, rowCount{}
32 Пустое тело функции.
```

<a id="sym-90183"></a>

## rl4::JointGroup::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/JointGroup.h, строка 36 · function

```
void rl4::JointGroup::serialize(Archive & archive)
```

Передаёт управление archive с аргументами values, inputIndices, outputIndices, lods, colCount, rowCount. Сам вызов записан как отдельная инструкция.

AST · строки 36–38

```
37 Вызывает archive(values, inputIndices, outputIndices, lods, colCount, rowCount)
```

<a id="sym-90184"></a>

## rl4::JointGroupQuaternionCalculationStrategy::~JointGroupQuaternionCalculationStrategy

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionCalculationStrategy.cpp, строка 7 · prototype

```
rl4::JointGroupQuaternionCalculationStrategy::~JointGroupQuaternionCalculationStrategy()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90185"></a>

## rl4::fastlerpWithIdentity

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionCalculationStrategy.h, строка 107 · function

```
FORCE_INLINE void rl4::fastlerpWithIdentity(TFVec & qxACEG,TFVec & qyACEG,TFVec & qzACEG,TFVec & qwACEG,const TFVec & weight)
```

AST · строки 107–118

```
108 Объявляет — const TFVec negOne{-1.0f};
109 Объявляет — const TFVec one{1.0f};
110 Объявляет — const TFVec oneMinusWeight = one - weight;
111 Объявляет — const TFVec mask = (qwACEG >= TFVec{0.0f});
112 Объявляет — const TFVec bias = trimd::andnot(mask, negOne) | (one & mask);
113 Объявляет — const TFVec aws = bias * oneMinusWeight;
114 Записывает в qxACEG значение qxACEG * weight
115 Записывает в qyACEG значение qyACEG * weight
116 Записывает в qzACEG значение qzACEG * weight
117 Записывает в qwACEG значение qwACEG * weight + aws
```

<a id="sym-90186"></a>

## rl4::normalize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionCalculationStrategy.h, строка 186 · function

```
FORCE_INLINE void rl4::normalize(TFVec & qxACEG,TFVec & qyACEG,TFVec & qzACEG,TFVec & qwACEG)
```

AST · строки 186–197

```
187 Объявляет — const TFVec xsSquared = qxACEG * qxACEG;
188 Объявляет — const TFVec ysSquared = qyACEG * qyACEG;
189 Объявляет — const TFVec zsSquared = qzACEG * qzACEG;
190 Объявляет — const TFVec wsSquared = qwACEG * qwACEG;
191 Объявляет — const TFVec sSum = xsSquared + ysSquared + zsSquared + wsSquared;
192 Объявляет — const TFVec rSqrtSum = trimd::rsqrt(sSum);
193 Обновляет qxACEG операцией *= с rSqrtSum
194 Обновляет qyACEG операцией *= с rSqrtSum
195 Обновляет qzACEG операцией *= с rSqrtSum
196 Обновляет qwACEG операцией *= с rSqrtSum
```

<a id="sym-90187"></a>

## rl4::blendQuaternions

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionCalculationStrategy.h, строка 256 · function

```
FORCE_INLINE void rl4::blendQuaternions(const T * quaternions,ConstArrayView<std::uint16_t> inputIndices,ConstArrayView<float> inputs,float * outbuf)
```

AST · строки 256–288

```
261 Объявляет — TFVec qxBDFH{0.0f};
262 Объявляет — TFVec qyBDFH{0.0f};
263 Объявляет — TFVec qzBDFH{0.0f};
264 Объявляет — TFVec qwBDFH{1.0f};
265 Цикл — for (std::size_t col = {}; col < inputIndices.size(); ++col, quaternions += (TFVec::size() * 4))
266   Объявляет — TFVec qxACEG = TFVec::fromAlignedSource(quaternions);
267   Объявляет — TFVec qyACEG = TFVec::fromAlignedSource(quaternions + TFVec::size());
268   Объявляет — TFVec qzACEG = TFVec::fromAlignedSource(quaternions + TFVec::size() * 2);
269   Объявляет — TFVec qwACEG = TFVec::fromAlignedSource(quaternions + TFVec::size() * 3);
271   Объявляет — const TFVec weights{inputs[inputIndices[col]]};
272   Вызывает fastlerpWithIdentity(qxACEG, qyACEG, qzACEG, qwACEG, weights)
273   Вызывает normalize(qxACEG, qyACEG, qzACEG, qwACEG)
275   Объявляет — const TFVec qxTmp = (qwACEG * qxBDFH) + (qxACEG * qwBDFH) + (qyACEG * qzBDFH) - (qzACEG * qyBDFH);
276   Объявляет — const TFVec qyTmp = (qwACEG * qyBDFH) - (qxACEG * qzBDFH) + (qyACEG * qwBDFH) + (qzACEG * qxBDFH);
277   Объявляет — const TFVec qzTmp = (qwACEG * qzBDFH) + (qxACEG * qyBDFH) - (qyACEG * qxBDFH) + (qzACEG * qwBDFH);
278   Объявляет — const TFVec qwTmp = (qwACEG * qwBDFH) - (qxACEG * qxBDFH) - (qyACEG * qyBDFH) - (qzACEG * qzBDFH);
279   Записывает в qxBDFH значение qxTmp
280   Записывает в qyBDFH значение qyTmp
281   Записывает в qzBDFH значение qzTmp
282   Записывает в qwBDFH значение qwTmp
284 Вызывает qxBDFH.alignedStore(outbuf)
285 Вызывает qyBDFH.alignedStore(outbuf + TFVec::size())
286 Вызывает qzBDFH.alignedStore(outbuf + TFVec::size() * 2)
287 Вызывает qwBDFH.alignedStore(outbuf + TFVec::size() * 3)
```

<a id="sym-90188"></a>

## rl4::JointGroupQuaternionCalculationStrategy::~JointGroupQuaternionCalculationStrategy

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionCalculationStrategy.h, строка 291 · prototype

```
rl4::JointGroupQuaternionCalculationStrategy::~JointGroupQuaternionCalculationStrategy()
```

[Разбор связанной реализации](symbols-0091.md#sym-90184)

<a id="sym-90189"></a>

## rl4::JointGroupQuaternionCalculationStrategy::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionCalculationStrategy.h, строка 292 · prototype

```
void rl4::JointGroupQuaternionCalculationStrategy::calculate(const JointGroup & jointGroup,ConstArrayView<float> inputs,ArrayView<float> outputs,std::uint16_t lod) const
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90190"></a>

## rl4::VectorizedJointGroupQuaternionCalculationStrategy::VectorizedJointGroupQuaternionCalculationStrategy

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionCalculationStrategy.h, строка 302 · function

```
rl4::VectorizedJointGroupQuaternionCalculationStrategy::VectorizedJointGroupQuaternionCalculationStrategy(TRotationAdapter && rotationAdapter_)
```

AST · строки 302–304

```
302 Инициализирует — : rotationAdapter{std::move(rotationAdapter_)}
303 Пустое тело функции.
```

<a id="sym-90191"></a>

## rl4::VectorizedJointGroupQuaternionCalculationStrategy::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionCalculationStrategy.h, строка 306 · function

```
void rl4::VectorizedJointGroupQuaternionCalculationStrategy::calculate(const JointGroup & jointGroup,ConstArrayView<float> inputs,ArrayView<float> outputs,std::uint16_t lod) const
```

AST · строки 306–345

```
310 Объявляет — const T* quaternions = jointGroup.values.data<T>();
311 Объявляет — const LODRegion& lodRegion = jointGroup.lods[lod];
312 Объявляет — ConstArrayView<std::uint16_t> inputIndices{jointGroup.inputIndices.data(), lodRegion.inputLODs.size};
313 Объявляет — const std::uint16_t* outputIndices = jointGroup.outputIndices.data();
314 Объявляет — const std::uint16_t* const outputIndicesEnd = outputIndices + lodRegion.outputLODs.size;
315 Объявляет — const std::uint16_t* const outputIndicesEndPaddedToLastFullBlock = outputIndices + lodRegion.outputLODs.sizePaddedToLastFullBlock;
317 Объявляет — const std::uint16_t* const outputIndicesEndPaddedToSecondLastFullBlock = outputIndices + lodRegion.outputLODs.sizePaddedToSecondLastFullBlock;
319 Объявляет — const std::size_t fullBlockSize = (TFVec256::size() * 4) * jointGroup.colCount;
320 Объявляет — const std::size_t halfBlockSize = (TFVec128::size() * 4) * jointGroup.colCount;
322 Цикл — for (; outputIndices < outputIndicesEndPaddedToSecondLastFullBlock; outputIndices += (TFVec256::size() * 4), quaternions += fullBlockSize)
324   Объявляет — alignas(TFVec256::alignment()) float outbuf[TFVec256::size() * 4];
325   Вызывает blendQuaternions<TFVec256>(quaternions, inputIndices, inputs, static_cast<float*>(outbuf))
326   Вызывает rotationAdapter.forward(outbuf, TFVec256::size(), TFVec256::size(), outputIndices, outputs)
329 Цикл — for (; outputIndices < outputIndicesEndPaddedToLastFullBlock; outputIndices += (TFVec256::size() * 4), quaternions += fullBlockSize)
331   Объявляет — alignas(TFVec256::alignment()) float outbuf[TFVec256::size() * 4];
332   Вызывает blendQuaternions<TFVec256>(quaternions, inputIndices, inputs, static_cast<float*>(outbuf))
334   Объявляет — const auto quaternionCount = (lodRegion.outputLODs.size % (TFVec256::size() * 4)) / 4;
335   Вызывает rotationAdapter.forward(outbuf, quaternionCount, TFVec256::size(), outputIndices, outputs)
338 Цикл — for (; outputIndices < outputIndicesEnd; outputIndices += (TFVec128::size() * 4), quaternions += halfBlockSize)
339   Объявляет — alignas(TFVec128::alignment()) float outbuf[TFVec128::size() * 4];
340   Вызывает blendQuaternions<TFVec128>(quaternions, inputIndices, inputs, static_cast<float*>(outbuf))
342   Объявляет — const auto quaternionCount = static_cast<std::size_t>(outputIndicesEnd - outputIndices) / 4;
343   Вызывает rotationAdapter.forward(outbuf, quaternionCount, TFVec128::size(), outputIndices, outputs)
```

<a id="sym-90192"></a>

## rl4::MatrixOptimizer::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.cpp, строка 35 · function

```
void rl4::MatrixOptimizer::operator ()(ConstArrayView<float> src,Extent srcDims,Extent dstDims,FloatArray & dst)
```

AST · строки 35–39

```
36 Вызывает dst.resize<T>(dstDims.size())
37 Операция — using BPCMOptimizer = bpcm::Optimizer<TF256, qjc::BlockHeight, qjc::PadTo, qjc::Stride>;
38 Вызывает BPCMOptimizer::optimize(dst.data<T>(), src.data(), srcDims)
```

<a id="sym-90193"></a>

## rl4::JointGroupQuaternionStrategyFactory::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.cpp, строка 46 · function

```
BasePointer rl4::JointGroupQuaternionStrategyFactory::operator ()(RotationType rotationType,tdm::rot_seq rotationSequence,tdm::rot_sign rotationSigns,dna::RotationUnit rotationUnit,MemoryResource * memRes)
```

AST · строки 46–155

```
52 Если (rotationType == RotationType::Quaternions)
53   Операция — using CalculationStrategy = VectorizedJointGroupQuaternionCalculationStrategy<T, TF256, TF128, PassthroughAdapter>;
54   Возвращает UniqueInstance<CalculationStrategy, JointGroupQuaternionCalculationStrategy>::with(memRes).create( PassthroughAdapter{rotationSigns})
58 Ветка препроцессора — #ifdef RL_BUILD_WITH_XYZ_ROTATION_ORDER
59   Если (rotationSequence == tdm::rot_seq::xyz)
60     Если (rotationUnit == dna::RotationUnit::degrees)
61       Операция — using Q2E = QuaternionsToEulerAngles<tdm::fdeg, tdm::rot_seq::xyz>;
62       Операция — using CalculationStrategy = VectorizedJointGroupQuaternionCalculationStrategy<T, TF256, TF128, Q2E>;
63       Возвращает UniqueInstance<CalculationStrategy, JointGroupQuaternionCalculationStrategy>::with(memRes).create( Q2E{rotationSigns})
65     Иначе
66       Операция — using Q2E = QuaternionsToEulerAngles<tdm::frad, tdm::rot_seq::xyz>;
67       Операция — using CalculationStrategy = VectorizedJointGroupQuaternionCalculationStrategy<T, TF256, TF128, Q2E>;
68       Возвращает UniqueInstance<CalculationStrategy, JointGroupQuaternionCalculationStrategy>::with(memRes).create( Q2E{rotationSigns})
74 Ветка препроцессора — #ifdef RL_BUILD_WITH_XZY_ROTATION_ORDER
75   Если (rotationSequence == tdm::rot_seq::xzy)
76     Если (rotationUnit == dna::RotationUnit::degrees)
77       Операция — using Q2E = QuaternionsToEulerAngles<tdm::fdeg, tdm::rot_seq::xzy>;
78       Операция — using CalculationStrategy = VectorizedJointGroupQuaternionCalculationStrategy<T, TF256, TF128, Q2E>;
79       Возвращает UniqueInstance<CalculationStrategy, JointGroupQuaternionCalculationStrategy>::with(memRes).create( Q2E{rotationSigns})
81     Иначе
82       Операция — using Q2E = QuaternionsToEulerAngles<tdm::frad, tdm::rot_seq::xzy>;
83       Операция — using CalculationStrategy = VectorizedJointGroupQuaternionCalculationStrategy<T, TF256, TF128, Q2E>;
84       Возвращает UniqueInstance<CalculationStrategy, JointGroupQuaternionCalculationStrategy>::with(memRes).create( Q2E{rotationSigns})
90 Ветка препроцессора — #ifdef RL_BUILD_WITH_YXZ_ROTATION_ORDER
91   Если (rotationSequence == tdm::rot_seq::yxz)
92     Если (rotationUnit == dna::RotationUnit::degrees)
93       Операция — using Q2E = QuaternionsToEulerAngles<tdm::fdeg, tdm::rot_seq::yxz>;
94       Операция — using CalculationStrategy = VectorizedJointGroupQuaternionCalculationStrategy<T, TF256, TF128, Q2E>;
95       Возвращает UniqueInstance<CalculationStrategy, JointGroupQuaternionCalculationStrategy>::with(memRes).create( Q2E{rotationSigns})
97     Иначе
98       Операция — using Q2E = QuaternionsToEulerAngles<tdm::frad, tdm::rot_seq::yxz>;
99       Операция — using CalculationStrategy = VectorizedJointGroupQuaternionCalculationStrategy<T, TF256, TF128, Q2E>;
100       Возвращает UniqueInstance<CalculationStrategy, JointGroupQuaternionCalculationStrategy>::with(memRes).create( Q2E{rotationSigns})
106 Ветка препроцессора — #ifdef RL_BUILD_WITH_YZX_ROTATION_ORDER
107   Если (rotationSequence == tdm::rot_seq::yzx)
108     Если (rotationUnit == dna::RotationUnit::degrees)
109       Операция — using Q2E = QuaternionsToEulerAngles<tdm::fdeg, tdm::rot_seq::yzx>;
110       Операция — using CalculationStrategy = VectorizedJointGroupQuaternionCalculationStrategy<T, TF256, TF128, Q2E>;
111       Возвращает UniqueInstance<CalculationStrategy, JointGroupQuaternionCalculationStrategy>::with(memRes).create( Q2E{rotationSigns})
113     Иначе
114       Операция — using Q2E = QuaternionsToEulerAngles<tdm::frad, tdm::rot_seq::yzx>;
115       Операция — using CalculationStrategy = VectorizedJointGroupQuaternionCalculationStrategy<T, TF256, TF128, Q2E>;
116       Возвращает UniqueInstance<CalculationStrategy, JointGroupQuaternionCalculationStrategy>::with(memRes).create( Q2E{rotationSigns})
122 Ветка препроцессора — #ifdef RL_BUILD_WITH_ZXY_ROTATION_ORDER
123   Если (rotationSequence == tdm::rot_seq::zxy)
124     Если (rotationUnit == dna::RotationUnit::degrees)
125       Операция — using Q2E = QuaternionsToEulerAngles<tdm::fdeg, tdm::rot_seq::zxy>;
126       Операция — using CalculationStrategy = VectorizedJointGroupQuaternionCalculationStrategy<T, TF256, TF128, Q2E>;
127       Возвращает UniqueInstance<CalculationStrategy, JointGroupQuaternionCalculationStrategy>::with(memRes).create( Q2E{rotationSigns})
129     Иначе
130       Операция — using Q2E = QuaternionsToEulerAngles<tdm::frad, tdm::rot_seq::zxy>;
131       Операция — using CalculationStrategy = VectorizedJointGroupQuaternionCalculationStrategy<T, TF256, TF128, Q2E>;
132       Возвращает UniqueInstance<CalculationStrategy, JointGroupQuaternionCalculationStrategy>::with(memRes).create( Q2E{rotationSigns})
138 Ветка препроцессора — #ifdef RL_BUILD_WITH_ZYX_ROTATION_ORDER
139   Если (rotationSequence == tdm::rot_seq::zyx)
140     Если (rotationUnit == dna::RotationUnit::degrees)
141       Операция — using Q2E = QuaternionsToEulerAngles<tdm::fdeg, tdm::rot_seq::zyx>;
142       Операция — using CalculationStrategy = VectorizedJointGroupQuaternionCalculationStrategy<T, TF256, TF128, Q2E>;
143       Возвращает UniqueInstance<CalculationStrategy, JointGroupQuaternionCalculationStrategy>::with(memRes).create( Q2E{rotationSigns})
145     Иначе
146       Операция — using Q2E = QuaternionsToEulerAngles<tdm::frad, tdm::rot_seq::zyx>;
147       Операция — using CalculationStrategy = VectorizedJointGroupQuaternionCalculationStrategy<T, TF256, TF128, Q2E>;
148       Возвращает UniqueInstance<CalculationStrategy, JointGroupQuaternionCalculationStrategy>::with(memRes).create( Q2E{rotationSigns})
154 Возвращает nullptr
```

<a id="sym-90194"></a>

## rl4::QuaternionJointsBuilder::QuaternionJointsBuilder

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.cpp, строка 158 · function

```
rl4::QuaternionJointsBuilder::QuaternionJointsBuilder(const Configuration & config_,RigMetadata * meta_,MemoryResource * memRes_)
```

AST · строки 158–164

```
158 Инициализирует — : config{config_}, meta{meta_}, memRes{memRes_}, jointGroups{memRes_}, rotationUnit{}
163 Пустое тело функции.
```

<a id="sym-90195"></a>

## rl4::QuaternionJointsBuilder::computeStorageRequirements

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.cpp, строка 166 · function

```
void rl4::QuaternionJointsBuilder::computeStorageRequirements()
```

AST · строки 166–167

```
166 Пустое тело функции.
```

<a id="sym-90196"></a>

## rl4::QuaternionJointsBuilder::computeStorageRequirements

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.cpp, строка 169 · function

```
void rl4::QuaternionJointsBuilder::computeStorageRequirements(const JointBehaviorFilter &)
```

AST · строки 169–170

```
169 Пустое тело функции.
```

<a id="sym-90197"></a>

## rl4::QuaternionJointsBuilder::allocateStorage

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.cpp, строка 172 · function

```
void rl4::QuaternionJointsBuilder::allocateStorage(const JointBehaviorFilter & source)
```

AST · строки 172–177

```
173 Вызывает jointGroups.resize(source.getJointGroupCount(), JointGroup{memRes})
174 Перебор — for (auto& group : jointGroups)
175   Вызывает group.lods.resize(source.getLODCount())
```

<a id="sym-90198"></a>

## rl4::QuaternionJointsBuilder::setInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.cpp, строка 179 · function

```
void rl4::QuaternionJointsBuilder::setInputIndices(JointGroup & group,ConstArrayView<std::uint16_t> inputIndices)
```

AST · строки 179–181

```
180 Вызывает group.inputIndices.assign(inputIndices.begin(), inputIndices.end())
```

<a id="sym-90199"></a>

## rl4::QuaternionJointsBuilder::setOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.cpp, строка 183 · function

```
void rl4::QuaternionJointsBuilder::setOutputIndices(JointGroup & group,ConstArrayView<std::uint16_t> outputIndices)
```

AST · строки 183–216

```
185 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
186   Операция — #pragma GCC diagnostic push
187   Операция — #pragma GCC diagnostic ignored "-Wattributes"
189 Объявляет — auto deduplicate = [this](Vector<std::uint16_t>& v) { UnorderedSet<std::uint16_t> deduplicator{memRes}; v.erase(v.rend().base(), std::remove_if(v.rbegin(), v.rend(), [&deduplicator](const std::uint16_t value) { return !deduplicator.insert(value).second; }).base()); };
195 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
196   Операция — #pragma GCC diagnostic pop
198 Объявляет — Vector<std::uint16_t> outputRotationBaseIndices{memRes};
199 Вызывает outputRotationBaseIndices.reserve(outputIndices.size() / 3ul)
200 Вызывает std::transform(outputIndices.begin(), outputIndices.end(), std::back_inserter(outputRotationBaseIndices), [](std::uint16_t outputIndex) { return static_cast<std::uint16_t>((outputIndex / 9) * 9); })
204 Вызывает deduplicate(outputRotationBaseIndices)
206 Вызывает group.outputIndices.reserve(outputRotationBaseIndices.size() * static_cast<std::uint8_t>(RotationType::Quaternions))
207 Перебор — for (const auto baseIndex : outputRotationBaseIndices)
209   Объявляет — const auto jointIndex = static_cast<std::uint16_t>(baseIndex / 9u);
210   Объявляет — const auto remappedBaseIndex = static_cast<std::uint16_t>(jointIndex * 10u);
211   Вызывает group.outputIndices.push_back(static_cast<std::uint16_t>(remappedBaseIndex + 3))
212   Вызывает group.outputIndices.push_back(static_cast<std::uint16_t>(remappedBaseIndex + 4))
213   Вызывает group.outputIndices.push_back(static_cast<std::uint16_t>(remappedBaseIndex + 5))
214   Вызывает group.outputIndices.push_back(static_cast<std::uint16_t>(remappedBaseIndex + 6))
```

<a id="sym-90200"></a>

## rl4::QuaternionJointsBuilder::setOutputIndices::__anoncccece5d0102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.cpp, строка 189 · function

```
rl4::QuaternionJointsBuilder::setOutputIndices::__anoncccece5d0102(Vector<std::uint16_t>& v)
```

Лямбда AST · строки 189–194

```
189 Захват лямбды — [this]
190 Объявляет — UnorderedSet<std::uint16_t> deduplicator{memRes};
191 Вызывает v.erase(v.rend().base(), std::remove_if(v.rbegin(), v.rend(), [&deduplicator](const std::uint16_t value) { return !deduplicator.insert(value).second; }).base())
```

<a id="sym-90201"></a>

## rl4::QuaternionJointsBuilder::setOutputIndices::__anoncccece5d0102::__anoncccece5d0202

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.cpp, строка 191 · function

```
rl4::QuaternionJointsBuilder::setOutputIndices::__anoncccece5d0102::__anoncccece5d0202(const std::uint16_t value)
```

Лямбда AST · строки 191–193

```
191 Захват лямбды — [&deduplicator]
192 Возвращает !deduplicator.insert(value).second
```

<a id="sym-90202"></a>

## rl4::QuaternionJointsBuilder::setOutputIndices::__anoncccece5d0302

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.cpp, строка 203 · function

```
rl4::QuaternionJointsBuilder::setOutputIndices::__anoncccece5d0302(std::uint16_t outputIndex)
```

Лямбда AST · строки 203–203

```
203 Захват лямбды — []
203 Возвращает static_cast<std::uint16_t>((outputIndex / 9) * 9)
```

<a id="sym-90203"></a>

## rl4::QuaternionJointsBuilder::setValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.cpp, строка 218 · function

```
void rl4::QuaternionJointsBuilder::setValues(JointGroup & group,ConstArrayView<float> eulers,ConstArrayView<std::uint16_t> inputIndices,ConstArrayView<std::uint16_t> outputIndices)
```

AST · строки 218–263

```
223 Объявляет — std::function<tdm::frad(float)> angConv;
224 Если (rotationUnit == dna::RotationUnit::degrees)
225   Записывает в angConv значение [](float angle) { return tdm::frad{tdm::fdeg{angle}}; }
226 Иначе
227   Записывает в angConv значение [](float angle) { return tdm::frad{angle}; }
230 Объявляет — const auto colCount = static_cast<std::uint16_t>(inputIndices.size());
231 Объявляет — const auto rowCount = static_cast<std::uint16_t>(outputIndices.size());
233 Объявляет — Vector<float> quaternions(group.outputIndices.size() * colCount, {}, memRes);
234 Цикл — for (std::size_t col = {}; col < colCount; ++col)
235   Цикл — for (std::size_t row = {}, quatIndex = {}; row < rowCount; ++quatIndex)
236     Объявляет — tdm::frad3 angles;
237     Объявляет — const std::uint16_t jointIndex = static_cast<std::uint16_t>(outputIndices[row] / 9u);
238     Цикл с условием — while ((row < rowCount) && (jointIndex == static_cast<std::uint16_t>(outputIndices[row] / 9u)))
239       Объявляет — const auto relAttrIndex = static_cast<std::uint16_t>(outputIndices[row] % 9u);
241       Объявляет — const auto relRotAttrIndex = static_cast<std::uint16_t>(relAttrIndex % 3u);
242       Записывает в angles[relRotAttrIndex] значение angConv(eulers[row * colCount + col])
243       Операция — ++row
245     Объявляет — tdm::fquat q{angles, meta->rotationSequence, meta->rotationSigns};
246     Записывает в quaternions[((quatIndex * 4) + 0ul) * colCount + col] значение q.x
247     Записывает в quaternions[((quatIndex * 4) + 1ul) * colCount + col] значение q.y
248     Записывает в quaternions[((quatIndex * 4) + 2ul) * colCount + col] значение q.z
249     Записывает в quaternions[((quatIndex * 4) + 3ul) * colCount + col] значение q.w
254 Объявляет — const auto newRowCount = static_cast<std::uint32_t>(group.outputIndices.size());
255 Объявляет — const auto paddedRowCount = extd::roundUp(newRowCount, qjc::PadTo);
257 Записывает в group.colCount значение colCount
258 Записывает в group.rowCount значение paddedRowCount
259 Объявляет — RuntimeTemplateInstantiator instantiator{&config};
260 Объявляет — Extent srcDims{newRowCount, colCount};
261 Объявляет — Extent dstDims{paddedRowCount, colCount};
262 Вызывает instantiator.invoke<MatrixOptimizer, void>(quaternions, srcDims, dstDims, group.values)
```

<a id="sym-90204"></a>

## rl4::QuaternionJointsBuilder::setValues::__anoncccece5d0402

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.cpp, строка 225 · function

```
rl4::QuaternionJointsBuilder::setValues::__anoncccece5d0402(float angle)
```

Лямбда AST · строки 225–225

```
225 Захват лямбды — []
225 Возвращает tdm::frad{tdm::fdeg{angle}}
```

<a id="sym-90205"></a>

## rl4::QuaternionJointsBuilder::setValues::__anoncccece5d0502

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.cpp, строка 227 · function

```
rl4::QuaternionJointsBuilder::setValues::__anoncccece5d0502(float angle)
```

Лямбда AST · строки 227–227

```
227 Захват лямбды — []
227 Возвращает tdm::frad{angle}
```

<a id="sym-90206"></a>

## rl4::QuaternionJointsBuilder::setLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.cpp, строка 265 · function

```
void rl4::QuaternionJointsBuilder::setLODs(JointGroup & group,ConstArrayView<std::uint16_t> outputIndices)
```

AST · строки 265–289

```
266 Объявляет — const auto maxRemappedRotationIndex = [](std::uint16_t absRotAttrIndex) { const auto jointIndex = static_cast<std::uint16_t>(absRotAttrIndex / 9u); const auto newAttrBase = static_cast<std::uint16_t>(jointIndex * 10u); // Only rotation indices are inputs, and since the goal is to find the maximum rotation index, // the last quaternion attribute index is used, which is 6 based on [tx, ty, tz, qx, qy, qz, qw, sx, sy, sz] return static_cast<std::uint16_t>(newAttrBase + 6); };
274 Объявляет — const auto newRowCount = static_cast<std::uint32_t>(group.outputIndices.size());
275 Объявляет — const auto paddedRowCount = extd::roundUp(newRowCount, qjc::PadTo);
276 Объявляет — const auto lodCount = static_cast<std::uint16_t>(group.lods.size());
277 Цикл — for (std::uint16_t lod = {}; lod < lodCount; ++lod)
278   Объявляет — const std::uint32_t oldLODRowCount = group.lods[lod].outputLODs.size;
279   Объявляет — std::uint32_t newLODRowCount = {};
280   Если (oldLODRowCount != 0)
281     Объявляет — const auto qwRotationIndexAtOldLODRowCount = maxRemappedRotationIndex(outputIndices[oldLODRowCount - 1ul]);
282     Объявляет — auto it = std::find(group.outputIndices.begin(), group.outputIndices.end(), qwRotationIndexAtOldLODRowCount);
283     Вызывает assert(it != group.outputIndices.end())
284     Записывает в newLODRowCount значение static_cast<std::uint16_t>(std::distance(group.outputIndices.begin(), it) + 1)
286   Объявляет — RowLOD outputLOD{newLODRowCount, paddedRowCount, qjc::BlockHeight, qjc::PadTo};
287   Записывает в group.lods[lod].outputLODs значение outputLOD
```

<a id="sym-90207"></a>

## rl4::QuaternionJointsBuilder::setLODs::__anoncccece5d0602

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.cpp, строка 266 · function

```
rl4::QuaternionJointsBuilder::setLODs::__anoncccece5d0602(std::uint16_t absRotAttrIndex)
```

Лямбда AST · строки 266–272

```
266 Захват лямбды — []
267 Объявляет — const auto jointIndex = static_cast<std::uint16_t>(absRotAttrIndex / 9u);
268 Объявляет — const auto newAttrBase = static_cast<std::uint16_t>(jointIndex * 10u);
271 Возвращает static_cast<std::uint16_t>(newAttrBase + 6)
```

<a id="sym-90208"></a>

## rl4::QuaternionJointsBuilder::remapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.cpp, строка 291 · function

```
void rl4::QuaternionJointsBuilder::remapOutputIndices(JointGroup & group)
```

AST · строки 291–300

```
292 Перебор — for (auto& outputIndex : group.outputIndices)
293   Объявляет — const auto jointIndex = static_cast<std::uint16_t>(outputIndex / 10u);
294   Объявляет — const auto relAttrIndex = static_cast<std::uint16_t>(outputIndex % 10u);
295   Объявляет — const auto newAttrBase = static_cast<std::uint16_t>(jointIndex * 9u);
298   Записывает в outputIndex значение (relAttrIndex == 6) ? std::uint16_t{} : static_cast<std::uint16_t>(newAttrBase + relAttrIndex)
```

<a id="sym-90209"></a>

## rl4::QuaternionJointsBuilder::fillStorage

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.cpp, строка 302 · function

```
void rl4::QuaternionJointsBuilder::fillStorage(const JointBehaviorFilter & source)
```

AST · строки 302–344

```
303 Записывает в rotationUnit значение source.getRotationUnit()
305 Цикл — for (std::uint16_t jgi = {}; jgi < static_cast<std::uint16_t>(jointGroups.size()); ++jgi)
306   Объявляет — auto rowCount = source.getRowCount(jgi);
307   Объявляет — auto colCount = source.getColumnCount(jgi);
308   Если ((rowCount == 0u) || (colCount == 0u))
309     Переходит к следующей итерации — continue;
312   Объявляет — JointGroup& group = jointGroups[jgi];
314   Объявляет — Vector<float> eulers(static_cast<std::size_t>(rowCount) * static_cast<std::size_t>(colCount), {}, memRes);
315   Вызывает source.copyValues(jgi, eulers)
317   Объявляет — Vector<std::uint16_t> inputIndices{colCount, {}, memRes};
318   Вызывает source.copyInputIndices(jgi, inputIndices)
320   Объявляет — Vector<std::uint16_t> outputIndices{rowCount, {}, memRes};
321   Вызывает source.copyOutputIndices(jgi, outputIndices)
323   Вызывает JointGroupOptimizer::defragment(source, jgi, eulers, inputIndices, outputIndices, group.lods, config.translationPruningThreshold, config.rotationPruningThreshold, config.scalePruningThreshold)
333   Вызывает setInputIndices(group, inputIndices)
334   Вызывает setOutputIndices(group, outputIndices)
335   Вызывает setValues(group, eulers, inputIndices, outputIndices)
336   Вызывает setLODs(group, outputIndices)
340   Если (config.rotationType == RotationType::EulerAngles)
341     Вызывает remapOutputIndices(group)
```

<a id="sym-90210"></a>

## rl4::QuaternionJointsBuilder::registerControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.cpp, строка 346 · function

```
void rl4::QuaternionJointsBuilder::registerControls(Controls * controls)
```

AST · строки 346–353

```
347 Перебор — for (const auto& group : jointGroups)
348   Цикл — for (std::uint16_t lod = {}; lod < static_cast<std::uint16_t>(group.lods.size()); ++lod)
349     Объявляет — ConstArrayView<std::uint16_t> inputIndicesForLOD(group.inputIndices.data(), group.lods[lod].inputLODs.size);
350     Вызывает controls->registerControls(lod, inputIndicesForLOD)
```

<a id="sym-90211"></a>

## rl4::QuaternionJointsBuilder::build

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.cpp, строка 355 · function

```
JointsEvaluator::Pointer rl4::QuaternionJointsBuilder::build()
```

AST · строки 355–389

```
356 Объявляет — const EvaluatorType type = (meta->initializationMethod == InitializationMethod::Restore) ? meta->popFrontEvaluator() : EvaluatorType::Auto;
359 Объявляет — auto jointGroupsEmpty = [this]() { for (std::size_t i = {}; i < jointGroups.size(); ++i) { if (jointGroups[i].rowCount != 0u) { return false; } } return true; };
368 Если ((type == EvaluatorType::Null) || ((type == EvaluatorType::Auto) && jointGroupsEmpty()))
369   Вызывает meta->pushBackEvaluator(EvaluatorType::Null)
370   Возвращает UniqueInstance<JointsNullEvaluator, JointsEvaluator>::with(memRes).create()
373 Объявляет — RuntimeTemplateInstantiator instantiator{&config};
374 Операция — using StrategyPointer = UniqueInstance<JointGroupQuaternionCalculationStrategy>::PointerType;
375 Объявляет — auto strategy = instantiator.invoke<JointGroupQuaternionStrategyFactory, StrategyPointer>(config.rotationType, meta->rotationSequence, meta->rotationSigns, rotationUnit, memRes);
381 Если (strategy == nullptr)
382   Вызывает meta->pushBackEvaluator(EvaluatorType::Null)
383   Возвращает UniqueInstance<JointsNullEvaluator, JointsEvaluator>::with(memRes).create()
386 Вызывает meta->pushBackEvaluator(EvaluatorType::Concrete)
387 Объявляет — auto factory = UniqueInstance<QuaternionJointsEvaluator, JointsEvaluator>::with(memRes);
388 Возвращает factory.create(std::move(strategy), std::move(jointGroups), nullptr, memRes)
```

<a id="sym-90212"></a>

## rl4::QuaternionJointsBuilder::build::__anoncccece5d0702

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.cpp, строка 359 · function

```
rl4::QuaternionJointsBuilder::build::__anoncccece5d0702()
```

Лямбда AST · строки 359–366

```
359 Захват лямбды — [this]
360 Цикл — for (std::size_t i = {}; i < jointGroups.size(); ++i)
361   Если (jointGroups[i].rowCount != 0u)
362     Возвращает false
365 Возвращает true
```

<a id="sym-90213"></a>

## rl4::QuaternionJointsBuilder::QuaternionJointsBuilder

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.h, строка 18 · prototype

```
rl4::QuaternionJointsBuilder::QuaternionJointsBuilder(const Configuration & config_,RigMetadata * meta_,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0091.md#sym-90194)

<a id="sym-90214"></a>

## rl4::QuaternionJointsBuilder::computeStorageRequirements

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.h, строка 20 · prototype

```
void rl4::QuaternionJointsBuilder::computeStorageRequirements()
```

[Разбор связанной реализации](symbols-0091.md#sym-90195)

<a id="sym-90215"></a>

## rl4::QuaternionJointsBuilder::computeStorageRequirements

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.h, строка 21 · prototype

```
void rl4::QuaternionJointsBuilder::computeStorageRequirements(const JointBehaviorFilter & source)
```

[Разбор связанной реализации](symbols-0091.md#sym-90196)

<a id="sym-90216"></a>

## rl4::QuaternionJointsBuilder::allocateStorage

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.h, строка 22 · prototype

```
void rl4::QuaternionJointsBuilder::allocateStorage(const JointBehaviorFilter & source)
```

[Разбор связанной реализации](symbols-0091.md#sym-90197)

<a id="sym-90217"></a>

## rl4::QuaternionJointsBuilder::fillStorage

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.h, строка 23 · prototype

```
void rl4::QuaternionJointsBuilder::fillStorage(const JointBehaviorFilter & source)
```

[Разбор связанной реализации](symbols-0091.md#sym-90209)

<a id="sym-90218"></a>

## rl4::QuaternionJointsBuilder::registerControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.h, строка 24 · prototype

```
void rl4::QuaternionJointsBuilder::registerControls(Controls * controls)
```

[Разбор связанной реализации](symbols-0091.md#sym-90210)

<a id="sym-90219"></a>

## rl4::QuaternionJointsBuilder::build

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.h, строка 25 · prototype

```
JointsEvaluator::Pointer rl4::QuaternionJointsBuilder::build()
```

[Разбор связанной реализации](symbols-0091.md#sym-90211)

<a id="sym-90220"></a>

## rl4::QuaternionJointsBuilder::setInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.h, строка 28 · prototype

```
void rl4::QuaternionJointsBuilder::setInputIndices(JointGroup & group,ConstArrayView<std::uint16_t> inputIndices)
```

[Разбор связанной реализации](symbols-0091.md#sym-90198)

<a id="sym-90221"></a>

## rl4::QuaternionJointsBuilder::setOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.h, строка 29 · prototype

```
void rl4::QuaternionJointsBuilder::setOutputIndices(JointGroup & group,ConstArrayView<std::uint16_t> outputIndices)
```

[Разбор связанной реализации](symbols-0091.md#sym-90199)

<a id="sym-90222"></a>

## rl4::QuaternionJointsBuilder::setValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.h, строка 30 · prototype

```
void rl4::QuaternionJointsBuilder::setValues(JointGroup & group,ConstArrayView<float> eulers,ConstArrayView<std::uint16_t> inputIndices,ConstArrayView<std::uint16_t> outputIndices)
```

[Разбор связанной реализации](symbols-0091.md#sym-90203)

<a id="sym-90223"></a>

## rl4::QuaternionJointsBuilder::setLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.h, строка 34 · prototype

```
void rl4::QuaternionJointsBuilder::setLODs(JointGroup & group,ConstArrayView<std::uint16_t> outputIndices)
```

[Разбор связанной реализации](symbols-0091.md#sym-90206)

<a id="sym-90224"></a>

## rl4::QuaternionJointsBuilder::remapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilder.h, строка 35 · prototype

```
void rl4::QuaternionJointsBuilder::remapOutputIndices(JointGroup & group)
```

[Разбор связанной реализации](symbols-0091.md#sym-90208)

<a id="sym-90225"></a>

## rl4::QuaternionJointsBuilderFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilderFactory.cpp, строка 9 · function

```
UniqueInstance<JointsBuilder>::PointerType rl4::QuaternionJointsBuilderFactory::create(const Configuration & config,RigMetadata * meta,MemoryResource * memRes)
```

AST · строки 9–13

```
12 Возвращает UniqueInstance<QuaternionJointsBuilder, JointsBuilder>::with(memRes).create(config, meta, memRes)
```

<a id="sym-90226"></a>

## rl4::QuaternionJointsBuilderFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsBuilderFactory.h, строка 12 · prototype

```
UniqueInstance<JointsBuilder>::PointerType rl4::QuaternionJointsBuilderFactory::create(const Configuration & config,RigMetadata * meta,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90225)

<a id="sym-90227"></a>

## rl4::QuaternionJointsEvaluator::QuaternionJointsEvaluator

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsEvaluator.cpp, строка 7 · function

```
rl4::QuaternionJointsEvaluator::QuaternionJointsEvaluator(CalculationStrategyPointer strategy_,Vector<JointGroup> && jointGroups_,JointsOutputInstance::Factory instanceFactory_,MemoryResource *)
```

AST · строки 7–14

```
10 Инициализирует — : strategy{std::move(strategy_)}, jointGroups{std::move(jointGroups_)}, instanceFactory{instanceFactory_}
13 Пустое тело функции.
```

<a id="sym-90228"></a>

## rl4::QuaternionJointsEvaluator::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsEvaluator.cpp, строка 16 · function

```
JointsOutputInstance::Pointer rl4::QuaternionJointsEvaluator::createInstance(MemoryResource * instanceMemRes) const
```

Возвращает результат instanceFactory с аргументами instanceMemRes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–18

```
17 Возвращает instanceFactory(instanceMemRes)
```

<a id="sym-90229"></a>

## rl4::QuaternionJointsEvaluator::getJointDeltaValueCountForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsEvaluator.cpp, строка 20 · function

```
std::uint32_t rl4::QuaternionJointsEvaluator::getJointDeltaValueCountForLOD(std::uint16_t lod) const
```

AST · строки 20–27

```
21 Объявляет — std::uint32_t deltaCount = {};
22 Перебор — for (const auto& group : jointGroups)
23   Вызывает assert(lod < group.lods.size())
24   Обновляет deltaCount операцией += с (group.lods[lod].inputLODs.size * group.lods[lod].outputLODs.size)
26 Возвращает deltaCount
```

<a id="sym-90230"></a>

## rl4::QuaternionJointsEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsEvaluator.cpp, строка 29 · function

```
void rl4::QuaternionJointsEvaluator::calculate(ControlsInputInstance * inputs,JointsOutputInstance * outputs,std::uint16_t lod) const
```

AST · строки 29–33

```
30 Цикл — for (std::size_t i = {}; i < jointGroups.size(); ++i)
31   Вызывает calculate(inputs, outputs, lod, static_cast<std::uint16_t>(i))
```

<a id="sym-90231"></a>

## rl4::QuaternionJointsEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsEvaluator.cpp, строка 35 · function

```
void rl4::QuaternionJointsEvaluator::calculate(ControlsInputInstance * inputs,JointsOutputInstance * outputs,std::uint16_t lod,std::uint16_t jointGroupIndex) const
```

AST · строки 35–43

```
39 Объявляет — const auto& jointGroup = jointGroups[jointGroupIndex];
40 Если (jointGroup.rowCount != 0u)
41   Вызывает strategy->calculate(jointGroup, inputs->getInputBuffer(), outputs->getOutputBuffer(), lod)
```

<a id="sym-90232"></a>

## rl4::QuaternionJointsEvaluator::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsEvaluator.cpp, строка 45 · function

```
void rl4::QuaternionJointsEvaluator::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

Передаёт управление archive с аргументами jointGroups. Сам вызов записан как отдельная инструкция.

AST · строки 45–47

```
46 Вызывает archive(jointGroups)
```

<a id="sym-90233"></a>

## rl4::QuaternionJointsEvaluator::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsEvaluator.cpp, строка 49 · function

```
void rl4::QuaternionJointsEvaluator::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

Передаёт управление archive с аргументами jointGroups. Сам вызов записан как отдельная инструкция.

AST · строки 49–51

```
50 Вызывает archive(jointGroups)
```

<a id="sym-90234"></a>

## rl4::QuaternionJointsEvaluator::QuaternionJointsEvaluator

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsEvaluator.h, строка 25 · prototype

```
rl4::QuaternionJointsEvaluator::QuaternionJointsEvaluator(CalculationStrategyPointer strategy_,Vector<JointGroup> && jointGroups_,JointsOutputInstance::Factory instanceFactory_,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90227)

<a id="sym-90235"></a>

## rl4::QuaternionJointsEvaluator::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsEvaluator.h, строка 30 · prototype

```
JointsOutputInstance::Pointer rl4::QuaternionJointsEvaluator::createInstance(MemoryResource * instanceMemRes) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90228)

<a id="sym-90236"></a>

## rl4::QuaternionJointsEvaluator::getJointDeltaValueCountForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsEvaluator.h, строка 31 · prototype

```
std::uint32_t rl4::QuaternionJointsEvaluator::getJointDeltaValueCountForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90229)

<a id="sym-90237"></a>

## rl4::QuaternionJointsEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsEvaluator.h, строка 32 · prototype

```
void rl4::QuaternionJointsEvaluator::calculate(ControlsInputInstance * inputs,JointsOutputInstance * outputs,std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90230)

<a id="sym-90238"></a>

## rl4::QuaternionJointsEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsEvaluator.h, строка 33 · prototype

```
void rl4::QuaternionJointsEvaluator::calculate(ControlsInputInstance * inputs,JointsOutputInstance * outputs,std::uint16_t lod,std::uint16_t jointGroupIndex) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90231)

<a id="sym-90239"></a>

## rl4::QuaternionJointsEvaluator::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsEvaluator.h, строка 37 · prototype

```
void rl4::QuaternionJointsEvaluator::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

[Разбор связанной реализации](symbols-0091.md#sym-90232)

<a id="sym-90240"></a>

## rl4::QuaternionJointsEvaluator::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/QuaternionJointsEvaluator.h, строка 38 · prototype

```
void rl4::QuaternionJointsEvaluator::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

[Разбор связанной реализации](symbols-0091.md#sym-90233)

<a id="sym-90241"></a>

## rl4::PassthroughAdapter::forward

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/RotationAdapters.h, строка 16 · function

```
FORCE_INLINE void rl4::PassthroughAdapter::forward(const float * quaternions,std::size_t count,std::size_t stride,const std::uint16_t * outputIndices,ArrayView<float> outputs)
```

AST · строки 16–29

```
23 Цикл — for (std::size_t qi = {}; qi < count; ++qi)
24   Записывает в outputs[outputIndices[qi * 4 + 0]] значение quaternions[stride * 0 + qi]
25   Записывает в outputs[outputIndices[qi * 4 + 1]] значение quaternions[stride * 1 + qi]
26   Записывает в outputs[outputIndices[qi * 4 + 2]] значение quaternions[stride * 2 + qi]
27   Записывает в outputs[outputIndices[qi * 4 + 3]] значение quaternions[stride * 3 + qi]
```

<a id="sym-90242"></a>

## rl4::PassthroughAdapter::reverse

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/RotationAdapters.h, строка 31 · function

```
FORCE_INLINE void rl4::PassthroughAdapter::reverse(float * quaternions,std::size_t count,std::size_t stride,const std::uint16_t * outputIndices,ConstArrayView<float> outputs)
```

AST · строки 31–44

```
38 Цикл — for (std::size_t qi = {}; qi < count; ++qi)
39   Записывает в quaternions[stride * 0 + qi] значение outputs[outputIndices[qi * 4 + 0]]
40   Записывает в quaternions[stride * 1 + qi] значение outputs[outputIndices[qi * 4 + 1]]
41   Записывает в quaternions[stride * 2 + qi] значение outputs[outputIndices[qi * 4 + 2]]
42   Записывает в quaternions[stride * 3 + qi] значение outputs[outputIndices[qi * 4 + 3]]
```

<a id="sym-90243"></a>

## rl4::QuaternionsToEulerAngles::forward

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/RotationAdapters.h, строка 51 · function

```
FORCE_INLINE void rl4::QuaternionsToEulerAngles::forward(const float * quaternions,std::size_t count,std::size_t stride,const std::uint16_t * outputIndices,ArrayView<float> outputs) const
```

AST · строки 51–69

```
58 Цикл — for (std::size_t qi = {}; qi < count; ++qi)
59   Объявляет — const tdm::fquat q{quaternions[stride * 0 + qi], quaternions[stride * 1 + qi], quaternions[stride * 2 + qi], quaternions[stride * 3 + qi]};
63   Объявляет — const tdm::frad3 e = q.euler<Order>(rotationSigns);
64   Записывает в outputs[outputIndices[qi * 4 + 0]] значение TAngle{e[0]}.value
65   Записывает в outputs[outputIndices[qi * 4 + 1]] значение TAngle{e[1]}.value
66   Записывает в outputs[outputIndices[qi * 4 + 2]] значение TAngle{e[2]}.value
```

<a id="sym-90244"></a>

## rl4::QuaternionsToEulerAngles::reverse

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/quaternions/RotationAdapters.h, строка 71 · function

```
FORCE_INLINE void rl4::QuaternionsToEulerAngles::reverse(float * quaternions,std::size_t count,std::size_t stride,const std::uint16_t * outputIndices,ConstArrayView<float> outputs) const
```

AST · строки 71–89

```
78 Цикл — for (std::size_t qi = {}; qi < count; ++qi)
79   Объявляет — const tdm::frad3 e{tdm::frad{TAngle{outputs[outputIndices[qi * 4 + 0]]}}, tdm::frad{TAngle{outputs[outputIndices[qi * 4 + 1]]}}, tdm::frad{TAngle{outputs[outputIndices[qi * 4 + 2]]}}};
83   Объявляет — const tdm::fquat q = tdm::fquat::from_euler<Order>(e, rotationSigns);
84   Записывает в quaternions[stride * 0 + qi] значение q.x
85   Записывает в quaternions[stride * 1 + qi] значение q.y
86   Записывает в quaternions[stride * 2 + qi] значение q.z
87   Записывает в quaternions[stride * 3 + qi] значение q.w
```

<a id="sym-90245"></a>

## rl4::containersEqual

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsBuilder.h, строка 18 · function

```
bool rl4::containersEqual(const TContainer & lhs,const UContainer & rhs)
```

AST · строки 18–28

```
19 Если (lhs.size() != rhs.size())
20   Возвращает false
23 Ветка препроцессора — #if __cplusplus >= 201402L || (defined(_MSC_VER) && _MSC_VER >= 1900)
24   Возвращает std::equal(lhs.begin(), lhs.end(), rhs.begin(), rhs.end())
25   Ветка препроцессора — #else
26     Возвращает std::equal(lhs.begin(), lhs.end(), rhs.begin())
```

<a id="sym-90246"></a>

## rl4::TwistSwingJointsBuilder::TwistSwingJointsBuilder

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsBuilder.h, строка 33 · prototype

```
rl4::TwistSwingJointsBuilder::TwistSwingJointsBuilder(const Configuration & config_,RigMetadata * meta_,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0091.md#sym-90253)

<a id="sym-90247"></a>

## rl4::TwistSwingJointsBuilder::computeStorageRequirements

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsBuilder.h, строка 35 · prototype

```
void rl4::TwistSwingJointsBuilder::computeStorageRequirements()
```

[Разбор связанной реализации](symbols-0091.md#sym-90254)

<a id="sym-90248"></a>

## rl4::TwistSwingJointsBuilder::computeStorageRequirements

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsBuilder.h, строка 36 · prototype

```
void rl4::TwistSwingJointsBuilder::computeStorageRequirements(const JointBehaviorFilter & source)
```

[Разбор связанной реализации](symbols-0091.md#sym-90255)

<a id="sym-90249"></a>

## rl4::TwistSwingJointsBuilder::allocateStorage

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsBuilder.h, строка 37 · prototype

```
void rl4::TwistSwingJointsBuilder::allocateStorage(const JointBehaviorFilter & source)
```

[Разбор связанной реализации](symbols-0091.md#sym-90256)

<a id="sym-90250"></a>

## rl4::TwistSwingJointsBuilder::fillStorage

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsBuilder.h, строка 38 · prototype

```
void rl4::TwistSwingJointsBuilder::fillStorage(const JointBehaviorFilter & source)
```

[Разбор связанной реализации](symbols-0091.md#sym-90257)

<a id="sym-90251"></a>

## rl4::TwistSwingJointsBuilder::registerControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsBuilder.h, строка 39 · prototype

```
void rl4::TwistSwingJointsBuilder::registerControls(Controls * controls)
```

[Разбор связанной реализации](symbols-0091.md#sym-90260)

<a id="sym-90252"></a>

## rl4::TwistSwingJointsBuilder::build

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsBuilder.h, строка 40 · prototype

```
JointsEvaluator::Pointer rl4::TwistSwingJointsBuilder::build()
```

[Разбор связанной реализации](symbols-0091.md#sym-90262)

<a id="sym-90253"></a>

## rl4::TwistSwingJointsBuilder::TwistSwingJointsBuilder

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsBuilder.h, строка 51 · function

```
rl4::TwistSwingJointsBuilder::TwistSwingJointsBuilder(const Configuration & config_,RigMetadata * meta_,MemoryResource * memRes_)
```

AST · строки 51–59

```
53 Инициализирует — : config{config_}, meta{meta_}, memRes{memRes_}, setups{memRes_}, rotationUnit{}
58 Пустое тело функции.
```

<a id="sym-90254"></a>

## rl4::TwistSwingJointsBuilder::computeStorageRequirements

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsBuilder.h, строка 62 · function

```
void rl4::TwistSwingJointsBuilder::computeStorageRequirements()
```

AST · строки 62–63

```
62 Пустое тело функции.
```

<a id="sym-90255"></a>

## rl4::TwistSwingJointsBuilder::computeStorageRequirements

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsBuilder.h, строка 66 · function

```
void rl4::TwistSwingJointsBuilder::computeStorageRequirements(const JointBehaviorFilter &)
```

AST · строки 66–67

```
66 Пустое тело функции.
```

<a id="sym-90256"></a>

## rl4::TwistSwingJointsBuilder::allocateStorage

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsBuilder.h, строка 70 · function

```
void rl4::TwistSwingJointsBuilder::allocateStorage(const JointBehaviorFilter &)
```

AST · строки 70–71

```
70 Пустое тело функции.
```

<a id="sym-90257"></a>

## rl4::TwistSwingJointsBuilder::fillStorage

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsBuilder.h, строка 74 · function

```
void rl4::TwistSwingJointsBuilder::fillStorage(const JointBehaviorFilter & source)
```

AST · строки 74–167

```
75 Записывает в rotationUnit значение source.getRotationUnit()
76 Объявляет — const dna::Reader* reader = source.getReader();
77 Объявляет — const auto swingCount = reader->getSwingCount();
78 Объявляет — const auto twistCount = reader->getTwistCount();
80 Если (!config.loadTwistSwingBehavior || ((twistCount == 0u) && (swingCount == 0u)))
81   Завершает вызов без значения
84 Вызывает setups.reserve(std::max(twistCount, swingCount))
86 Цикл — for (std::uint16_t si = {}; si < swingCount; ++si)
87   Объявляет — TwistSwingSetup setup{memRes};
89   Объявляет — const auto swingTwistAxis = reader->getSwingSetupTwistAxis(si);
90   Объявляет — const auto swingInputIndices = reader->getSwingInputControlIndices(si);
91   Объявляет — const auto swingOutputIndices = reader->getSwingOutputJointIndices(si);
92   Объявляет — const auto swingBlendWeights = reader->getSwingBlendWeights(si);
94   Вызывает assert(swingInputIndices.size() == 4ul)
95   Вызывает assert(swingBlendWeights.size() == swingOutputIndices.size())
97   Записывает в setup.swingTwistAxis значение swingTwistAxis
98   Вызывает setup.swingInputIndices.assign(swingInputIndices.begin(), swingInputIndices.end())
99   Вызывает setup.swingBlendWeights.assign(swingBlendWeights.begin(), swingBlendWeights.end())
100   Вызывает setup.swingOutputIndices.reserve(swingOutputIndices.size() * 10ul)
101   Если (config.rotationType == RotationType::EulerAngles)
102     Перебор — for (const auto jointIndex : swingOutputIndices)
103       Объявляет — const auto absBaseAttrIndex = jointIndex * 9ul;
104       Вызывает setup.swingOutputIndices.push_back(static_cast<std::uint16_t>(absBaseAttrIndex + 3u))
105       Вызывает setup.swingOutputIndices.push_back(static_cast<std::uint16_t>(absBaseAttrIndex + 4u))
106       Вызывает setup.swingOutputIndices.push_back(static_cast<std::uint16_t>(absBaseAttrIndex + 5u))
107       Вызывает setup.swingOutputIndices.push_back(static_cast<std::uint16_t>(0))
109   Иначе
110     Перебор — for (const auto jointIndex : swingOutputIndices)
111       Объявляет — const auto absBaseAttrIndex = jointIndex * 10ul;
112       Вызывает setup.swingOutputIndices.push_back(static_cast<std::uint16_t>(absBaseAttrIndex + 3u))
113       Вызывает setup.swingOutputIndices.push_back(static_cast<std::uint16_t>(absBaseAttrIndex + 4u))
114       Вызывает setup.swingOutputIndices.push_back(static_cast<std::uint16_t>(absBaseAttrIndex + 5u))
115       Вызывает setup.swingOutputIndices.push_back(static_cast<std::uint16_t>(absBaseAttrIndex + 6u))
119   Вызывает setups.push_back(std::move(setup))
122 Цикл — for (std::uint16_t ti = {}; ti < twistCount; ++ti)
123   Объявляет — const auto twistInputIndices = reader->getTwistInputControlIndices(ti);
124   Объявляет — const auto twistOutputIndices = reader->getTwistOutputJointIndices(ti);
125   Объявляет — const auto twistBlendWeights = reader->getTwistBlendWeights(ti);
126   Объявляет — const auto twistTwistAxis = reader->getTwistSetupTwistAxis(ti);
128   Вызывает assert(twistInputIndices.size() == 4ul)
129   Вызывает assert(twistBlendWeights.size() == twistOutputIndices.size())
131   Объявляет — auto fillSetup = [this, twistInputIndices, twistOutputIndices, twistBlendWeights, twistTwistAxis](TwistSwingSetup& setup) { setup.twistTwistAxis = twistTwistAxis; setup.twistInputIndices.assign(twistInputIndices.begin(), twistInputIndices.end()); setup.twistBlendWeights.assign(twistBlendWeights.begin(), twistBlendWeights.end()); setup.twistOutputIndices.reserve(twistOutputIndices.size() * 10ul); if (config.rotationType == RotationType::EulerAngles) { for (const auto jointIndex : twistOutputIndices) { const auto absBaseAttrIndex = jointIndex * 9ul; setup.twistOutputIndices.push_back(static_cast<std::uint16_t>(absBaseAttrIndex + 3u)); setup.twistOutputIndices.push_back(static_cast<std::uint16_t>(absBaseAttrIndex + 4u)); setup.twistOutputIndices.push_back(static_cast<std::uint16_t>(absBaseAttrIndex + 5u)); setup.twistOutputIndices.push_back(static_cast<std::uint16_t>(0)); } } else { for (const auto jointIndex : twistOutputIndices) { const auto absBaseAttrIndex = jointIndex * 10ul; setup.twistOutputIndices.push_back(static_cast<std::uint16_t>(absBaseAttrIndex + 3u)); setup.twistOutputIndices.push_back(static_cast<std::uint16_t>(absBaseAttrIndex + 4u)); setup.twistOutputIndices.push_back(static_cast<std::uint16_t>(absBaseAttrIndex + 5u)); setup.twistOutputIndices.push_back(static_cast<std::uint16_t>(absBaseAttrIndex + 6u)); } } };
156   Объявляет — auto it = std::find_if(setups.begin(), setups.end(), [twistInputIndices](const TwistSwingSetup& setup) { return containersEqual(setup.swingInputIndices, twistInputIndices); });
159   Если (it == setups.end())
160     Объявляет — TwistSwingSetup setup{memRes};
161     Вызывает fillSetup(setup)
162     Вызывает setups.push_back(std::move(setup))
163   Иначе
164     Вызывает fillSetup(*it)
```

<a id="sym-90258"></a>

## rl4::TwistSwingJointsBuilder::fillStorage::__anona995db890102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsBuilder.h, строка 132 · function

```
rl4::TwistSwingJointsBuilder::fillStorage::__anona995db890102(TwistSwingSetup& setup)
```

Лямбда AST · строки 132–154

```
132 Захват лямбды — [this, twistInputIndices, twistOutputIndices, twistBlendWeights, twistTwistAxis]
133 Записывает в setup.twistTwistAxis значение twistTwistAxis
134 Вызывает setup.twistInputIndices.assign(twistInputIndices.begin(), twistInputIndices.end())
135 Вызывает setup.twistBlendWeights.assign(twistBlendWeights.begin(), twistBlendWeights.end())
136 Вызывает setup.twistOutputIndices.reserve(twistOutputIndices.size() * 10ul)
137 Если (config.rotationType == RotationType::EulerAngles)
138   Перебор — for (const auto jointIndex : twistOutputIndices)
139     Объявляет — const auto absBaseAttrIndex = jointIndex * 9ul;
140     Вызывает setup.twistOutputIndices.push_back(static_cast<std::uint16_t>(absBaseAttrIndex + 3u))
141     Вызывает setup.twistOutputIndices.push_back(static_cast<std::uint16_t>(absBaseAttrIndex + 4u))
142     Вызывает setup.twistOutputIndices.push_back(static_cast<std::uint16_t>(absBaseAttrIndex + 5u))
143     Вызывает setup.twistOutputIndices.push_back(static_cast<std::uint16_t>(0))
145 Иначе
146   Перебор — for (const auto jointIndex : twistOutputIndices)
147     Объявляет — const auto absBaseAttrIndex = jointIndex * 10ul;
148     Вызывает setup.twistOutputIndices.push_back(static_cast<std::uint16_t>(absBaseAttrIndex + 3u))
149     Вызывает setup.twistOutputIndices.push_back(static_cast<std::uint16_t>(absBaseAttrIndex + 4u))
150     Вызывает setup.twistOutputIndices.push_back(static_cast<std::uint16_t>(absBaseAttrIndex + 5u))
151     Вызывает setup.twistOutputIndices.push_back(static_cast<std::uint16_t>(absBaseAttrIndex + 6u))
```

<a id="sym-90259"></a>

## rl4::TwistSwingJointsBuilder::fillStorage::__anona995db890202

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsBuilder.h, строка 156 · function

```
rl4::TwistSwingJointsBuilder::fillStorage::__anona995db890202(const TwistSwingSetup& setup)
```

Лямбда AST · строки 156–158

```
156 Захват лямбды — [twistInputIndices]
157 Возвращает containersEqual(setup.swingInputIndices, twistInputIndices)
```

<a id="sym-90260"></a>

## rl4::TwistSwingJointsBuilder::registerControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsBuilder.h, строка 170 · function

```
void rl4::TwistSwingJointsBuilder::registerControls(Controls *)
```

AST · строки 170–171

```
170 Пустое тело функции.
```

<a id="sym-90261"></a>

## rl4::TwistSwingJointsEvaluatorFactory::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsBuilder.h, строка 176 · function

```
JointsEvaluator::Pointer rl4::TwistSwingJointsEvaluatorFactory::operator ()(RotationType rotationType,tdm::rot_seq rotationSequence,tdm::rot_sign rotationSigns,dna::RotationUnit rotationUnit,Vector<TwistSwingSetup> setups,MemoryResource * memRes)
```

AST · строки 176–311

```
182 Если (rotationType == RotationType::Quaternions)
183   Операция — using TSJEvaluator = TwistSwingJointsEvaluator<TValue, TFVec256, TFVec128, PassthroughAdapter>;
184   Возвращает UniqueInstance<TSJEvaluator, JointsEvaluator>::with(memRes).create(std::move(setups), PassthroughAdapter{}, nullptr, memRes)
190 Ветка препроцессора — #ifdef RL_BUILD_WITH_XYZ_ROTATION_ORDER
191   Если (rotationSequence == tdm::rot_seq::xyz)
192     Если (rotationUnit == dna::RotationUnit::degrees)
193       Операция — using Q2E = QuaternionsToEulerAngles<tdm::fdeg, tdm::rot_seq::xyz>;
194       Операция — using TSJEvaluator = TwistSwingJointsEvaluator<TValue, TFVec256, TFVec128, Q2E>;
195       Возвращает UniqueInstance<TSJEvaluator, JointsEvaluator>::with(memRes).create(std::move(setups), Q2E{rotationSigns}, nullptr, memRes)
199     Иначе
200       Операция — using Q2E = QuaternionsToEulerAngles<tdm::frad, tdm::rot_seq::xyz>;
201       Операция — using TSJEvaluator = TwistSwingJointsEvaluator<TValue, TFVec256, TFVec128, Q2E>;
202       Возвращает UniqueInstance<TSJEvaluator, JointsEvaluator>::with(memRes).create(std::move(setups), Q2E{rotationSigns}, nullptr, memRes)
210 Ветка препроцессора — #ifdef RL_BUILD_WITH_XZY_ROTATION_ORDER
211   Если (rotationSequence == tdm::rot_seq::xzy)
212     Если (rotationUnit == dna::RotationUnit::degrees)
213       Операция — using Q2E = QuaternionsToEulerAngles<tdm::fdeg, tdm::rot_seq::xzy>;
214       Операция — using TSJEvaluator = TwistSwingJointsEvaluator<TValue, TFVec256, TFVec128, Q2E>;
215       Возвращает UniqueInstance<TSJEvaluator, JointsEvaluator>::with(memRes).create(std::move(setups), Q2E{rotationSigns}, nullptr, memRes)
219     Иначе
220       Операция — using Q2E = QuaternionsToEulerAngles<tdm::frad, tdm::rot_seq::xzy>;
221       Операция — using TSJEvaluator = TwistSwingJointsEvaluator<TValue, TFVec256, TFVec128, Q2E>;
222       Возвращает UniqueInstance<TSJEvaluator, JointsEvaluator>::with(memRes).create(std::move(setups), Q2E{rotationSigns}, nullptr, memRes)
230 Ветка препроцессора — #ifdef RL_BUILD_WITH_YXZ_ROTATION_ORDER
231   Если (rotationSequence == tdm::rot_seq::yxz)
232     Если (rotationUnit == dna::RotationUnit::degrees)
233       Операция — using Q2E = QuaternionsToEulerAngles<tdm::fdeg, tdm::rot_seq::yxz>;
234       Операция — using TSJEvaluator = TwistSwingJointsEvaluator<TValue, TFVec256, TFVec128, Q2E>;
235       Возвращает UniqueInstance<TSJEvaluator, JointsEvaluator>::with(memRes).create(std::move(setups), Q2E{rotationSigns}, nullptr, memRes)
239     Иначе
240       Операция — using Q2E = QuaternionsToEulerAngles<tdm::frad, tdm::rot_seq::yxz>;
241       Операция — using TSJEvaluator = TwistSwingJointsEvaluator<TValue, TFVec256, TFVec128, Q2E>;
242       Возвращает UniqueInstance<TSJEvaluator, JointsEvaluator>::with(memRes).create(std::move(setups), Q2E{rotationSigns}, nullptr, memRes)
250 Ветка препроцессора — #ifdef RL_BUILD_WITH_YZX_ROTATION_ORDER
251   Если (rotationSequence == tdm::rot_seq::yzx)
252     Если (rotationUnit == dna::RotationUnit::degrees)
253       Операция — using Q2E = QuaternionsToEulerAngles<tdm::fdeg, tdm::rot_seq::yzx>;
254       Операция — using TSJEvaluator = TwistSwingJointsEvaluator<TValue, TFVec256, TFVec128, Q2E>;
255       Возвращает UniqueInstance<TSJEvaluator, JointsEvaluator>::with(memRes).create(std::move(setups), Q2E{rotationSigns}, nullptr, memRes)
259     Иначе
260       Операция — using Q2E = QuaternionsToEulerAngles<tdm::frad, tdm::rot_seq::yzx>;
261       Операция — using TSJEvaluator = TwistSwingJointsEvaluator<TValue, TFVec256, TFVec128, Q2E>;
262       Возвращает UniqueInstance<TSJEvaluator, JointsEvaluator>::with(memRes).create(std::move(setups), Q2E{rotationSigns}, nullptr, memRes)
270 Ветка препроцессора — #ifdef RL_BUILD_WITH_ZXY_ROTATION_ORDER
271   Если (rotationSequence == tdm::rot_seq::zxy)
272     Если (rotationUnit == dna::RotationUnit::degrees)
273       Операция — using Q2E = QuaternionsToEulerAngles<tdm::fdeg, tdm::rot_seq::zxy>;
274       Операция — using TSJEvaluator = TwistSwingJointsEvaluator<TValue, TFVec256, TFVec128, Q2E>;
275       Возвращает UniqueInstance<TSJEvaluator, JointsEvaluator>::with(memRes).create(std::move(setups), Q2E{rotationSigns}, nullptr, memRes)
279     Иначе
280       Операция — using Q2E = QuaternionsToEulerAngles<tdm::frad, tdm::rot_seq::zxy>;
281       Операция — using TSJEvaluator = TwistSwingJointsEvaluator<TValue, TFVec256, TFVec128, Q2E>;
282       Возвращает UniqueInstance<TSJEvaluator, JointsEvaluator>::with(memRes).create(std::move(setups), Q2E{rotationSigns}, nullptr, memRes)
290 Ветка препроцессора — #ifdef RL_BUILD_WITH_ZYX_ROTATION_ORDER
291   Если (rotationSequence == tdm::rot_seq::zyx)
292     Если (rotationUnit == dna::RotationUnit::degrees)
293       Операция — using Q2E = QuaternionsToEulerAngles<tdm::fdeg, tdm::rot_seq::zyx>;
294       Операция — using TSJEvaluator = TwistSwingJointsEvaluator<TValue, TFVec256, TFVec128, Q2E>;
295       Возвращает UniqueInstance<TSJEvaluator, JointsEvaluator>::with(memRes).create(std::move(setups), Q2E{rotationSigns}, nullptr, memRes)
299     Иначе
300       Операция — using Q2E = QuaternionsToEulerAngles<tdm::frad, tdm::rot_seq::zyx>;
301       Операция — using TSJEvaluator = TwistSwingJointsEvaluator<TValue, TFVec256, TFVec128, Q2E>;
302       Возвращает UniqueInstance<TSJEvaluator, JointsEvaluator>::with(memRes).create(std::move(setups), Q2E{rotationSigns}, nullptr, memRes)
310 Возвращает nullptr
```

<a id="sym-90262"></a>

## rl4::TwistSwingJointsBuilder::build

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsBuilder.h, строка 315 · function

```
JointsEvaluator::Pointer rl4::TwistSwingJointsBuilder::build()
```

AST · строки 315–335

```
316 Объявляет — const EvaluatorType type = (meta->initializationMethod == InitializationMethod::Restore) ? meta->popFrontEvaluator() : EvaluatorType::Auto;
319 Если ((type == EvaluatorType::Null) || ((type == EvaluatorType::Auto) && setups.empty()))
320   Вызывает meta->pushBackEvaluator(EvaluatorType::Null)
321   Возвращает UniqueInstance<JointsNullEvaluator, JointsEvaluator>::with(memRes).create()
324 Объявляет — TwistSwingJointsEvaluatorFactory<TValue, TFVec256, TFVec128> factory;
325 Объявляет — auto evaluator = factory(config.rotationType, meta->rotationSequence, meta->rotationSigns, rotationUnit, std::move(setups), memRes);
328 Если (evaluator == nullptr)
329   Вызывает meta->pushBackEvaluator(EvaluatorType::Null)
330   Возвращает UniqueInstance<JointsNullEvaluator, JointsEvaluator>::with(memRes).create()
333 Вызывает meta->pushBackEvaluator(EvaluatorType::Concrete)
334 Возвращает evaluator
```

<a id="sym-90263"></a>

## rl4::TwistSwingJointsBuilderFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsBuilderFactory.cpp, строка 10 · function

```
UniqueInstance<JointsBuilder>::PointerType rl4::TwistSwingJointsBuilderFactory::create(const Configuration & config,RigMetadata * meta,MemoryResource * memRes)
```

AST · строки 10–66

```
64 Операция — using ScalarTwistSwingJointsBuilder = TwistSwingJointsBuilder<float, trimd::scalar::F256, trimd::scalar::F128>;
65 Возвращает UniqueInstance<ScalarTwistSwingJointsBuilder, JointsBuilder>::with(memRes).create(config, meta, memRes)
```

<a id="sym-90264"></a>

## rl4::TwistSwingJointsBuilderFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsBuilderFactory.h, строка 12 · prototype

```
UniqueInstance<JointsBuilder>::PointerType rl4::TwistSwingJointsBuilderFactory::create(const Configuration & config,RigMetadata * meta,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90263)

<a id="sym-90265"></a>

## rl4::separateTwistComponentByAxisX

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsEvaluator.h, строка 19 · function

```
tdm::fquat rl4::separateTwistComponentByAxisX(const tdm::fquat & input)
```

AST · строки 19–22

```
20 Объявляет — const tdm::fquat twist{input.x, 0.0f, 0.0f, input.w};
21 Возвращает (twist.length2() == 0.0f) ? tdm::fquat{} : tdm::normalize(twist)
```

<a id="sym-90266"></a>

## rl4::separateTwistComponentByAxisY

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsEvaluator.h, строка 24 · function

```
tdm::fquat rl4::separateTwistComponentByAxisY(const tdm::fquat & input)
```

AST · строки 24–27

```
25 Объявляет — const tdm::fquat twist{0.0f, input.y, 0.0f, input.w};
26 Возвращает (twist.length2() == 0.0f) ? tdm::fquat{} : tdm::normalize(twist)
```

<a id="sym-90267"></a>

## rl4::separateTwistComponentByAxisZ

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsEvaluator.h, строка 29 · function

```
tdm::fquat rl4::separateTwistComponentByAxisZ(const tdm::fquat & input)
```

AST · строки 29–32

```
30 Объявляет — const tdm::fquat twist{0.0f, 0.0f, input.z, input.w};
31 Возвращает (twist.length2() == 0.0f) ? tdm::fquat{} : tdm::normalize(twist)
```

<a id="sym-90268"></a>

## rl4::TwistSwingJointsEvaluator::TwistSwingJointsEvaluator

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsEvaluator.h, строка 41 · prototype

```
rl4::TwistSwingJointsEvaluator::TwistSwingJointsEvaluator(Vector<TwistSwingSetup> && setups_,TRotationAdapter && rotationAdapter_,JointsOutputInstance::Factory instanceFactory_,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90275)

<a id="sym-90269"></a>

## rl4::TwistSwingJointsEvaluator::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsEvaluator.h, строка 46 · prototype

```
JointsOutputInstance::Pointer rl4::TwistSwingJointsEvaluator::createInstance(MemoryResource * instanceMemRes) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90276)

<a id="sym-90270"></a>

## rl4::TwistSwingJointsEvaluator::getJointDeltaValueCountForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsEvaluator.h, строка 47 · prototype

```
std::uint32_t rl4::TwistSwingJointsEvaluator::getJointDeltaValueCountForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90277)

<a id="sym-90271"></a>

## rl4::TwistSwingJointsEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsEvaluator.h, строка 48 · prototype

```
void rl4::TwistSwingJointsEvaluator::calculate(ControlsInputInstance * inputs,JointsOutputInstance * outputs,std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90278)

<a id="sym-90272"></a>

## rl4::TwistSwingJointsEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsEvaluator.h, строка 49 · prototype

```
void rl4::TwistSwingJointsEvaluator::calculate(ControlsInputInstance * inputs,JointsOutputInstance * outputs,std::uint16_t lod,std::uint16_t jointGroupIndex) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90279)

<a id="sym-90273"></a>

## rl4::TwistSwingJointsEvaluator::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsEvaluator.h, строка 53 · prototype

```
void rl4::TwistSwingJointsEvaluator::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

[Разбор связанной реализации](symbols-0091.md#sym-90280)

<a id="sym-90274"></a>

## rl4::TwistSwingJointsEvaluator::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsEvaluator.h, строка 54 · prototype

```
void rl4::TwistSwingJointsEvaluator::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

[Разбор связанной реализации](symbols-0091.md#sym-90281)

<a id="sym-90275"></a>

## rl4::TwistSwingJointsEvaluator::TwistSwingJointsEvaluator

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsEvaluator.h, строка 63 · function

```
rl4::TwistSwingJointsEvaluator::TwistSwingJointsEvaluator(Vector<TwistSwingSetup> && setups_,TRotationAdapter && rotationAdapter_,JointsOutputInstance::Factory instanceFactory_,MemoryResource *)
```

AST · строки 63–71

```
67 Инициализирует — : setups{std::move(setups_)}, rotationAdapter{std::move(rotationAdapter_)}, instanceFactory{std::move(instanceFactory_)}
70 Пустое тело функции.
```

<a id="sym-90276"></a>

## rl4::TwistSwingJointsEvaluator::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsEvaluator.h, строка 75 · function

```
JointsOutputInstance::Pointer rl4::TwistSwingJointsEvaluator::createInstance(MemoryResource * instanceMemRes) const
```

Возвращает результат instanceFactory с аргументами instanceMemRes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает instanceFactory(instanceMemRes)
```

<a id="sym-90277"></a>

## rl4::TwistSwingJointsEvaluator::getJointDeltaValueCountForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsEvaluator.h, строка 81 · function

```
std::uint32_t rl4::TwistSwingJointsEvaluator::getJointDeltaValueCountForLOD(std::uint16_t) const
```

AST · строки 81–84

```
83 Возвращает {}
```

<a id="sym-90278"></a>

## rl4::TwistSwingJointsEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsEvaluator.h, строка 87 · function

```
void rl4::TwistSwingJointsEvaluator::calculate(ControlsInputInstance * inputs,JointsOutputInstance * outputs,std::uint16_t) const
```

AST · строки 87–148

```
90 Объявляет — const auto inputBuffer = inputs->getInputBuffer();
91 Объявляет — auto outputBuffer = outputs->getOutputBuffer();
93 Объявляет — const tdm::fquat identity;
95 Объявляет — static constexpr decltype(separateTwistComponentByAxisX)* separateTwistComponent[] = {separateTwistComponentByAxisX, separateTwistComponentByAxisY, separateTwistComponentByAxisZ};
99 Перебор — for (const auto& setup : setups)
100   Объявляет — tdm::fquat invTwist;
104   Если (!setup.swingInputIndices.empty())
105     Объявляет — const tdm::fquat swingInput{inputBuffer[setup.swingInputIndices[0]], inputBuffer[setup.swingInputIndices[1]], inputBuffer[setup.swingInputIndices[2]], inputBuffer[setup.swingInputIndices[3]]};
109     Объявляет — const tdm::fquat twist = separateTwistComponent[static_cast<std::size_t>(setup.swingTwistAxis)](swingInput);
110     Записывает в invTwist значение tdm::inverse(twist)
111     Объявляет — const tdm::fquat swing = swingInput * invTwist;
112     Объявляет — const tdm::fquat invSwing = tdm::inverse(swing);
114     Цикл — for (std::size_t si = {}; si < setup.swingBlendWeights.size(); ++si)
115       Объявляет — const float swingBlendWeight = setup.swingBlendWeights[si];
116       Объявляет — const tdm::fquat invSwingFraction = tdm::slerp(invSwing, identity, swingBlendWeight);
117       Объявляет — const tdm::fquat swingOutput = invTwist * invSwingFraction;
118       Объявляет — const std::uint16_t* outputIndices = &setup.swingOutputIndices[si * 4ul];
119       Объявляет — const float outbuf[] = {swingOutput.x, swingOutput.y, swingOutput.z, swingOutput.w};
120       Вызывает rotationAdapter.forward(outbuf, 1ul, 1ul, outputIndices, outputBuffer)
124   Если (!setup.twistInputIndices.empty() && setup.swingInputIndices.empty())
131     Объявляет — const tdm::fquat twistInput{inputBuffer[setup.twistInputIndices[0]], inputBuffer[setup.twistInputIndices[1]], inputBuffer[setup.twistInputIndices[2]], inputBuffer[setup.twistInputIndices[3]]};
135     Объявляет — const tdm::fquat twist = separateTwistComponent[static_cast<std::size_t>(setup.twistTwistAxis)](twistInput);
136     Записывает в invTwist значение twist
139   Вызывает assert((setup.twistBlendWeights.size() * 4) == setup.twistOutputIndices.size())
140   Цикл — for (std::size_t ti = {}; ti < setup.twistBlendWeights.size(); ++ti)
141     Объявляет — const float twistBlendWeight = setup.twistBlendWeights[ti];
142     Объявляет — const tdm::fquat twistOutput = tdm::slerp(invTwist, identity, twistBlendWeight);
143     Объявляет — const float outbuf[] = {twistOutput.x, twistOutput.y, twistOutput.z, twistOutput.w};
144     Объявляет — const std::uint16_t* outputIndices = &setup.twistOutputIndices[ti * 4ul];
145     Вызывает rotationAdapter.forward(outbuf, 1ul, 1ul, outputIndices, outputBuffer)
```

<a id="sym-90279"></a>

## rl4::TwistSwingJointsEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsEvaluator.h, строка 151 · function

```
void rl4::TwistSwingJointsEvaluator::calculate(ControlsInputInstance *,JointsOutputInstance *,std::uint16_t,std::uint16_t) const
```

AST · строки 151–155

```
154 Пустое тело функции.
```

<a id="sym-90280"></a>

## rl4::TwistSwingJointsEvaluator::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsEvaluator.h, строка 158 · function

```
void rl4::TwistSwingJointsEvaluator::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

Передаёт управление archive с аргументами setups. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает archive(setups)
```

<a id="sym-90281"></a>

## rl4::TwistSwingJointsEvaluator::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingJointsEvaluator.h, строка 164 · function

```
void rl4::TwistSwingJointsEvaluator::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

Передаёт управление archive с аргументами setups. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает archive(setups)
```

<a id="sym-90282"></a>

## rl4::TwistSwingSetup::TwistSwingSetup

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingSetup.h, строка 19 · function

```
rl4::TwistSwingSetup::TwistSwingSetup(MemoryResource * memRes)
```

AST · строки 19–28

```
19 Инициализирует — : twistTwistAxis{}, twistBlendWeights{memRes}, twistOutputIndices{memRes}, twistInputIndices{memRes}, swingTwistAxis{}, swingBlendWeights{memRes}, swingOutputIndices{memRes}, swingInputIndices{memRes}
27 Пустое тело функции.
```

<a id="sym-90283"></a>

## rl4::TwistSwingSetup::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/twistswing/TwistSwingSetup.h, строка 31 · function

```
void rl4::TwistSwingSetup::serialize(Archive & archive)
```

AST · строки 31–40

```
32 Вызывает archive(twistTwistAxis)
33 Вызывает archive(twistBlendWeights)
34 Вызывает archive(twistOutputIndices)
35 Вызывает archive(twistInputIndices)
36 Вызывает archive(swingTwistAxis)
37 Вызывает archive(swingBlendWeights)
38 Вызывает archive(swingOutputIndices)
39 Вызывает archive(swingInputIndices)
```

<a id="sym-90284"></a>

## rl4::JointGroupOptimizer::defragment

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/utils/JointGroupOptimizer.cpp, строка 27 · function

```
void rl4::JointGroupOptimizer::defragment(const JointBehaviorFilter & source,std::uint16_t jointGroupIndex,Vector<float> & values,Vector<std::uint16_t> & inputIndices,Vector<std::uint16_t> & outputIndices,ArrayView<LODRegion> lodRegions,float translationPruningThreshold,float rotationPruningThreshold,float scalePruningThreshold)
```

AST · строки 27–157

```
37 Объявляет — auto getPruningThreshold = [&](std::uint16_t outputIndex) { const std::uint16_t attrIndex = (outputIndex % 9u) / 3u; const float thresholds[] = {translationPruningThreshold, rotationPruningThreshold, scalePruningThreshold}; return thresholds[attrIndex]; };
43 Объявляет — auto hasNonZeroDeltasInColumnUntilRow = [&](std::uint32_t col, std::uint32_t colCount, std::uint32_t rowCount) { for (std::uint32_t ri = {}; ri < rowCount; ++ri) { if (std::fabs(values[ri * colCount + col]) > getPruningThreshold(outputIndices[ri])) { return true; } } return false; };
52 Объявляет — auto hasNonZeroDeltasInRowUntilColumn = [&](std::uint32_t row, std::uint32_t /*unused*/, std::uint32_t colCount) { const float threshold = getPruningThreshold(outputIndices[row]); for (std::uint32_t ci = {}; ci < colCount; ++ci) { if (std::fabs(values[row * colCount + ci]) > threshold) { return true; } } return false; };
62 Объявляет — auto findNextColumnInReverseOrder = [&hasNonZeroDeltasInColumnUntilRow](std::uint32_t startColumn, std::uint32_t columnCount, std::uint32_t rowCountForLOD) { for (std::uint32_t column = startColumn; column != static_cast<std::uint32_t>(-1); --column) { if (!hasNonZeroDeltasInColumnUntilRow(column, columnCount, rowCountForLOD)) { return ColumnMatch{true, column}; } } return ColumnMatch{}; };
72 Объявляет — auto swapColumns = [&values, &inputIndices](std::uint32_t col1, std::uint32_t col2) { const auto colCount = static_cast<std::uint32_t>(inputIndices.size()); const auto rowCount = static_cast<std::uint32_t>(values.size() / colCount); for (std::uint32_t ri = {}; ri < rowCount; ++ri) { std::swap(values[ri * colCount + col1], values[ri * colCount + col2]); } std::swap(inputIndices[col1], inputIndices[col2]); };
81 Объявляет — auto deleteColumn = [&values, &inputIndices](std::uint32_t column) { const auto colCount = static_cast<std::uint32_t>(inputIndices.size()); const auto rowCount = static_cast<std::uint32_t>(values.size() / colCount); std::uint32_t dstIndex = {}; for (std::uint32_t ri = {}; ri < rowCount; ++ri) { for (std::uint32_t ci = {}; ci < colCount; ++ci) { if (ci != column) { const auto i = ri * colCount + ci; values[dstIndex++] = values[i]; } } } values.resize(values.size() - rowCount); extd::filter(inputIndices, [column](std::uint16_t /*unused*/, std::size_t index) { return index != column; }); };
97 Объявляет — auto deleteRow = [&values, &inputIndices, &outputIndices](std::uint32_t row) { const auto colCount = static_cast<std::uint32_t>(inputIndices.size()); for (std::uint32_t i = (row * colCount); i < (values.size() - colCount); ++i) { values[i] = values[i + colCount]; } values.resize(values.size() - colCount); extd::filter(outputIndices, [row](std::uint16_t /*unused*/, std::size_t index) { return index != row; }); };
106 Объявляет — auto purgeEmptyColumns = [&]() { auto colCount = static_cast<std::uint32_t>(inputIndices.size()); const auto rowCount = static_cast<std::uint32_t>(values.size() / std::max(colCount, 1u)); for (std::uint32_t col = (colCount - 1u); col != static_cast<std::uint32_t>(-1); --col) { if (!hasNonZeroDeltasInColumnUntilRow(col, colCount, rowCount)) { deleteColumn(col); --colCount; } } };
117 Объявляет — auto purgeEmptyRows = [&]() { const auto colCount = static_cast<std::uint32_t>(inputIndices.size()); auto rowCount = static_cast<std::uint32_t>(values.size() / std::max(colCount, 1u)); for (std::uint32_t row = (rowCount - 1u); row != static_cast<std::uint32_t>(-1); --row) { if (!hasNonZeroDeltasInRowUntilColumn(row, rowCount, colCount)) { deleteRow(row); --rowCount; for (std::uint16_t lod = {}; lod < static_cast<std::uint16_t>(lodRegions.size()); ++lod) { if (row < lodRegions[lod].outputLODs.size) { lodRegions[lod].outputLODs.size -= 1u; } } } } };
133 Объявляет — const auto lodCount = static_cast<std::uint32_t>(source.getLODCount());
134 Цикл — for (std::uint16_t lod = {}; lod < lodCount; ++lod)
135   Объявляет — const auto rowCountForLOD = source.getRowCountForLOD(jointGroupIndex, lod);
136   Записывает в lodRegions[lod].outputLODs.size значение rowCountForLOD
139 Вызывает purgeEmptyRows()
140 Вызывает purgeEmptyColumns()
142 Объявляет — const auto colCount = static_cast<std::uint32_t>(inputIndices.size());
143 Объявляет — constexpr auto endColumn = static_cast<std::uint32_t>(-1);
144 Цикл — for (std::uint32_t startColumn = (colCount - 1u), lod = {}; (startColumn != endColumn) && (lod < lodCount);)
145   Объявляет — const auto rowCountForLOD = lodRegions[lod].outputLODs.size;
146   Объявляет — const auto match = findNextColumnInReverseOrder(startColumn, colCount, rowCountForLOD);
147   Если (match.found)
148     Если (match.column != startColumn)
149       Вызывает swapColumns(startColumn, match.column)
151     Операция — --startColumn
152   Иначе
153     Записывает в lodRegions[lod].inputLODs значение ColumnLOD{startColumn + 1u}
154     Операция — ++lod
```

<a id="sym-90285"></a>

## rl4::JointGroupOptimizer::defragment::__anon158c4d850202

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/utils/JointGroupOptimizer.cpp, строка 37 · function

```
rl4::JointGroupOptimizer::defragment::__anon158c4d850202(std::uint16_t outputIndex)
```

Лямбда AST · строки 37–41

```
37 Захват лямбды — [&]
38 Объявляет — const std::uint16_t attrIndex = (outputIndex % 9u) / 3u;
39 Объявляет — const float thresholds[] = {translationPruningThreshold, rotationPruningThreshold, scalePruningThreshold};
40 Возвращает thresholds[attrIndex]
```

<a id="sym-90286"></a>

## rl4::JointGroupOptimizer::defragment::__anon158c4d850302

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/utils/JointGroupOptimizer.cpp, строка 43 · function

```
rl4::JointGroupOptimizer::defragment::__anon158c4d850302(std::uint32_t col, std::uint32_t colCount, std::uint32_t rowCount)
```

Лямбда AST · строки 43–50

```
43 Захват лямбды — [&]
44 Цикл — for (std::uint32_t ri = {}; ri < rowCount; ++ri)
45   Если (std::fabs(values[ri * colCount + col]) > getPruningThreshold(outputIndices[ri]))
46     Возвращает true
49 Возвращает false
```

<a id="sym-90287"></a>

## rl4::JointGroupOptimizer::defragment::__anon158c4d850402

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/utils/JointGroupOptimizer.cpp, строка 52 · function

```
rl4::JointGroupOptimizer::defragment::__anon158c4d850402(std::uint32_t row, std::uint32_t , std::uint32_t colCount)
```

Лямбда AST · строки 52–60

```
52 Захват лямбды — [&]
53 Объявляет — const float threshold = getPruningThreshold(outputIndices[row]);
54 Цикл — for (std::uint32_t ci = {}; ci < colCount; ++ci)
55   Если (std::fabs(values[row * colCount + ci]) > threshold)
56     Возвращает true
59 Возвращает false
```

<a id="sym-90288"></a>

## rl4::JointGroupOptimizer::defragment::__anon158c4d850502

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/utils/JointGroupOptimizer.cpp, строка 63 · function

```
rl4::JointGroupOptimizer::defragment::__anon158c4d850502(std::uint32_t startColumn, std::uint32_t columnCount, std::uint32_t rowCountForLOD)
```

Лямбда AST · строки 63–70

```
63 Захват лямбды — [&hasNonZeroDeltasInColumnUntilRow]
64 Цикл — for (std::uint32_t column = startColumn; column != static_cast<std::uint32_t>(-1); --column)
65   Если (!hasNonZeroDeltasInColumnUntilRow(column, columnCount, rowCountForLOD))
66     Возвращает ColumnMatch{true, column}
69 Возвращает ColumnMatch{}
```

<a id="sym-90289"></a>

## rl4::JointGroupOptimizer::defragment::__anon158c4d850602

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/utils/JointGroupOptimizer.cpp, строка 72 · function

```
rl4::JointGroupOptimizer::defragment::__anon158c4d850602(std::uint32_t col1, std::uint32_t col2)
```

Лямбда AST · строки 72–79

```
72 Захват лямбды — [&values, &inputIndices]
73 Объявляет — const auto colCount = static_cast<std::uint32_t>(inputIndices.size());
74 Объявляет — const auto rowCount = static_cast<std::uint32_t>(values.size() / colCount);
75 Цикл — for (std::uint32_t ri = {}; ri < rowCount; ++ri)
76   Вызывает std::swap(values[ri * colCount + col1], values[ri * colCount + col2])
78 Вызывает std::swap(inputIndices[col1], inputIndices[col2])
```

<a id="sym-90290"></a>

## rl4::JointGroupOptimizer::defragment::__anon158c4d850702

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/utils/JointGroupOptimizer.cpp, строка 81 · function

```
rl4::JointGroupOptimizer::defragment::__anon158c4d850702(std::uint32_t column)
```

Лямбда AST · строки 81–95

```
81 Захват лямбды — [&values, &inputIndices]
82 Объявляет — const auto colCount = static_cast<std::uint32_t>(inputIndices.size());
83 Объявляет — const auto rowCount = static_cast<std::uint32_t>(values.size() / colCount);
84 Объявляет — std::uint32_t dstIndex = {};
85 Цикл — for (std::uint32_t ri = {}; ri < rowCount; ++ri)
86   Цикл — for (std::uint32_t ci = {}; ci < colCount; ++ci)
87     Если (ci != column)
88       Объявляет — const auto i = ri * colCount + ci;
89       Записывает в values[dstIndex++] значение values[i]
93 Вызывает values.resize(values.size() - rowCount)
94 Вызывает extd::filter(inputIndices, [column](std::uint16_t /*unused*/, std::size_t index) { return index != column; })
```

<a id="sym-90291"></a>

## rl4::JointGroupOptimizer::defragment::__anon158c4d850702::__anon158c4d850802

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/utils/JointGroupOptimizer.cpp, строка 94 · function

```
rl4::JointGroupOptimizer::defragment::__anon158c4d850702::__anon158c4d850802(std::uint16_t , std::size_t index)
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — [column]
94 Возвращает index != column
```

<a id="sym-90292"></a>

## rl4::JointGroupOptimizer::defragment::__anon158c4d850902

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/utils/JointGroupOptimizer.cpp, строка 97 · function

```
rl4::JointGroupOptimizer::defragment::__anon158c4d850902(std::uint32_t row)
```

Лямбда AST · строки 97–104

```
97 Захват лямбды — [&values, &inputIndices, &outputIndices]
98 Объявляет — const auto colCount = static_cast<std::uint32_t>(inputIndices.size());
99 Цикл — for (std::uint32_t i = (row * colCount); i < (values.size() - colCount); ++i)
100   Записывает в values[i] значение values[i + colCount]
102 Вызывает values.resize(values.size() - colCount)
103 Вызывает extd::filter(outputIndices, [row](std::uint16_t /*unused*/, std::size_t index) { return index != row; })
```

<a id="sym-90293"></a>

## rl4::JointGroupOptimizer::defragment::__anon158c4d850902::__anon158c4d850a02

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/utils/JointGroupOptimizer.cpp, строка 103 · function

```
rl4::JointGroupOptimizer::defragment::__anon158c4d850902::__anon158c4d850a02(std::uint16_t , std::size_t index)
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — [row]
103 Возвращает index != row
```

<a id="sym-90294"></a>

## rl4::JointGroupOptimizer::defragment::__anon158c4d850b02

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/utils/JointGroupOptimizer.cpp, строка 106 · function

```
rl4::JointGroupOptimizer::defragment::__anon158c4d850b02()
```

Лямбда AST · строки 106–115

```
106 Захват лямбды — [&]
107 Объявляет — auto colCount = static_cast<std::uint32_t>(inputIndices.size());
108 Объявляет — const auto rowCount = static_cast<std::uint32_t>(values.size() / std::max(colCount, 1u));
109 Цикл — for (std::uint32_t col = (colCount - 1u); col != static_cast<std::uint32_t>(-1); --col)
110   Если (!hasNonZeroDeltasInColumnUntilRow(col, colCount, rowCount))
111     Вызывает deleteColumn(col)
112     Операция — --colCount
```

<a id="sym-90295"></a>

## rl4::JointGroupOptimizer::defragment::__anon158c4d850c02

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/utils/JointGroupOptimizer.cpp, строка 117 · function

```
rl4::JointGroupOptimizer::defragment::__anon158c4d850c02()
```

Лямбда AST · строки 117–131

```
117 Захват лямбды — [&]
118 Объявляет — const auto colCount = static_cast<std::uint32_t>(inputIndices.size());
119 Объявляет — auto rowCount = static_cast<std::uint32_t>(values.size() / std::max(colCount, 1u));
120 Цикл — for (std::uint32_t row = (rowCount - 1u); row != static_cast<std::uint32_t>(-1); --row)
121   Если (!hasNonZeroDeltasInRowUntilColumn(row, rowCount, colCount))
122     Вызывает deleteRow(row)
123     Операция — --rowCount
124     Цикл — for (std::uint16_t lod = {}; lod < static_cast<std::uint16_t>(lodRegions.size()); ++lod)
125       Если (row < lodRegions[lod].outputLODs.size)
126         Обновляет lodRegions[lod].outputLODs.size операцией -= с 1u
```

<a id="sym-90296"></a>

## rl4::JointGroupOptimizer::defragment

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/utils/JointGroupOptimizer.h, строка 13 · prototype

```
void rl4::JointGroupOptimizer::defragment(const JointBehaviorFilter & source,std::uint16_t jointGroupIndex,Vector<float> & values,Vector<std::uint16_t> & inputIndices,Vector<std::uint16_t> & outputIndices,ArrayView<LODRegion> lodRegions,float translationPruningThreshold,float rotationPruningThreshold,float scalePruningThreshold)
```

[Разбор связанной реализации](symbols-0091.md#sym-90284)

<a id="sym-90297"></a>

## rl4::ColumnLOD::ColumnLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/utils/LODRegion.h, строка 16 · prototype

```
rl4::ColumnLOD::ColumnLOD()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90298"></a>

## rl4::ColumnLOD::ColumnLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/utils/LODRegion.h, строка 17 · function

```
rl4::ColumnLOD::ColumnLOD(std::uint32_t size_)
```

AST · строки 17–21

```
17 Инициализирует — : size{size_}, sizeAlignedTo4{size - (size % 4u)}, sizeAlignedTo8{size - (size % 8u)}
20 Пустое тело функции.
```

<a id="sym-90299"></a>

## rl4::ColumnLOD::ColumnLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/utils/LODRegion.h, строка 23 · function

```
rl4::ColumnLOD::ColumnLOD(std::uint32_t size_,std::uint32_t sizeAlignedTo4_,std::uint32_t sizeAlignedTo8_)
```

AST · строки 23–27

```
23 Инициализирует — : size{size_}, sizeAlignedTo4{sizeAlignedTo4_}, sizeAlignedTo8{sizeAlignedTo8_}
26 Пустое тело функции.
```

<a id="sym-90300"></a>

## rl4::ColumnLOD::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/utils/LODRegion.h, строка 30 · function

```
void rl4::ColumnLOD::serialize(Archive & archive)
```

Передаёт управление archive с аргументами size, sizeAlignedTo4, sizeAlignedTo8. Сам вызов записан как отдельная инструкция.

AST · строки 30–32

```
31 Вызывает archive(size, sizeAlignedTo4, sizeAlignedTo8)
```

<a id="sym-90301"></a>

## rl4::LODRegion::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/joints/cpu/utils/LODRegion.h, строка 42 · function

```
void rl4::LODRegion::serialize(Archive & archive)
```

Передаёт управление archive с аргументами inputLODs, outputLODs. Сам вызов записан как отдельная инструкция.

AST · строки 42–44

```
43 Вызывает archive(inputLODs, outputLODs)
```

<a id="sym-90302"></a>

## rl4::MachineLearnedBehavior::MachineLearnedBehavior

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehavior.cpp, строка 18 · function

```
rl4::MachineLearnedBehavior::MachineLearnedBehavior(MachineLearnedBehaviorEvaluator::Pointer evaluator_,MemoryResource * memRes)
```

AST · строки 18–21

```
18 Инициализирует — : evaluator{std::move(evaluator_)}, meshRegionCounts{memRes}
20 Пустое тело функции.
```

<a id="sym-90303"></a>

## rl4::MachineLearnedBehavior::MachineLearnedBehavior

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehavior.cpp, строка 23 · function

```
rl4::MachineLearnedBehavior::MachineLearnedBehavior(MachineLearnedBehaviorEvaluator::Pointer evaluator_,Vector<std::uint16_t> && meshRegionCounts_)
```

AST · строки 23–27

```
24 Инициализирует — : evaluator{std::move(evaluator_)}, meshRegionCounts{std::move(meshRegionCounts_)}
26 Пустое тело функции.
```

<a id="sym-90304"></a>

## rl4::MachineLearnedBehavior::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehavior.cpp, строка 29 · function

```
MachineLearnedBehaviorOutputInstance::Pointer rl4::MachineLearnedBehavior::createInstance(MemoryResource * instanceMemRes) const
```

Возвращает результат evaluator->createInstance с аргументами instanceMemRes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–31

```
30 Возвращает evaluator->createInstance(instanceMemRes)
```

<a id="sym-90305"></a>

## rl4::MachineLearnedBehavior::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehavior.cpp, строка 33 · function

```
void rl4::MachineLearnedBehavior::calculate(ControlsInputInstance * inputs,MachineLearnedBehaviorOutputInstance * intermediateOutputs,std::uint16_t lod) const
```

Передаёт управление evaluator->calculate с аргументами inputs, intermediateOutputs, lod. Сам вызов записан как отдельная инструкция.

AST · строки 33–37

```
36 Вызывает evaluator->calculate(inputs, intermediateOutputs, lod)
```

<a id="sym-90306"></a>

## rl4::MachineLearnedBehavior::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehavior.cpp, строка 39 · function

```
void rl4::MachineLearnedBehavior::calculate(ControlsInputInstance * inputs,MachineLearnedBehaviorOutputInstance * intermediateOutputs,std::uint16_t lod,std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

Передаёт управление evaluator->calculate с аргументами inputs, intermediateOutputs, lod, mlTypeIndex, mlOperationSetIndex, mlOperationIndex. Сам вызов записан как отдельная инструкция.

AST · строки 39–46

```
45 Вызывает evaluator->calculate(inputs, intermediateOutputs, lod, mlTypeIndex, mlOperationSetIndex, mlOperationIndex)
```

<a id="sym-90307"></a>

## rl4::MachineLearnedBehavior::getMeshCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehavior.cpp, строка 48 · function

```
std::uint16_t rl4::MachineLearnedBehavior::getMeshCount() const
```

AST · строки 48–50

```
49 Возвращает static_cast<std::uint16_t>(meshRegionCounts.size())
```

<a id="sym-90308"></a>

## rl4::MachineLearnedBehavior::getMeshRegionCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehavior.cpp, строка 52 · function

```
std::uint16_t rl4::MachineLearnedBehavior::getMeshRegionCount(std::uint16_t meshIndex) const
```

AST · строки 52–55

```
53 Вызывает assert(meshIndex < meshRegionCounts.size())
54 Возвращает meshRegionCounts[meshIndex]
```

<a id="sym-90309"></a>

## rl4::MachineLearnedBehavior::getMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehavior.cpp, строка 57 · function

```
std::uint16_t rl4::MachineLearnedBehavior::getMLOperationSetCount(std::uint16_t mlTypeIndex) const
```

Возвращает результат evaluator->getMLOperationSetCount с аргументами mlTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–59

```
58 Возвращает evaluator->getMLOperationSetCount(mlTypeIndex)
```

<a id="sym-90310"></a>

## rl4::MachineLearnedBehavior::getMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehavior.cpp, строка 61 · function

```
std::uint16_t rl4::MachineLearnedBehavior::getMLOperationCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

Возвращает результат evaluator->getMLOperationCount с аргументами mlTypeIndex, mlOperationSetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–63

```
62 Возвращает evaluator->getMLOperationCount(mlTypeIndex, mlOperationSetIndex)
```

<a id="sym-90311"></a>

## rl4::MachineLearnedBehavior::getMLOperationIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehavior.cpp, строка 65 · function

```
ConstArrayView<std::uint16_t> rl4::MachineLearnedBehavior::getMLOperationIndicesForLOD(std::uint16_t lod,std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

Возвращает результат evaluator->getMLOperationIndicesForLOD с аргументами lod, mlTypeIndex, mlOperationSetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–69

```
68 Возвращает evaluator->getMLOperationIndicesForLOD(lod, mlTypeIndex, mlOperationSetIndex)
```

<a id="sym-90312"></a>

## rl4::MachineLearnedBehavior::MachineLearnedBehavior

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehavior.h, строка 22 · prototype

```
rl4::MachineLearnedBehavior::MachineLearnedBehavior(MachineLearnedBehaviorEvaluator::Pointer evaluator_,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90302)

<a id="sym-90313"></a>

## rl4::MachineLearnedBehavior::MachineLearnedBehavior

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehavior.h, строка 23 · prototype

```
rl4::MachineLearnedBehavior::MachineLearnedBehavior(MachineLearnedBehaviorEvaluator::Pointer evaluator_,Vector<std::uint16_t> && meshRegionCounts_)
```

[Разбор связанной реализации](symbols-0091.md#sym-90303)

<a id="sym-90314"></a>

## rl4::MachineLearnedBehavior::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehavior.h, строка 25 · prototype

```
MachineLearnedBehaviorOutputInstance::Pointer rl4::MachineLearnedBehavior::createInstance(MemoryResource * instanceMemRes) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90304)

<a id="sym-90315"></a>

## rl4::MachineLearnedBehavior::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehavior.h, строка 26 · prototype

```
void rl4::MachineLearnedBehavior::calculate(ControlsInputInstance * inputs,MachineLearnedBehaviorOutputInstance * intermediateOutputs,std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90305)

<a id="sym-90316"></a>

## rl4::MachineLearnedBehavior::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehavior.h, строка 29 · prototype

```
void rl4::MachineLearnedBehavior::calculate(ControlsInputInstance * inputs,MachineLearnedBehaviorOutputInstance * intermediateOutputs,std::uint16_t lod,std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90306)

<a id="sym-90317"></a>

## rl4::MachineLearnedBehavior::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehavior.h, строка 37 · function

```
void rl4::MachineLearnedBehavior::load(Archive & archive)
```

AST · строки 37–40

```
38 Вызывает evaluator->load(archive)
39 Операция — archive >> meshRegionCounts
```

<a id="sym-90318"></a>

## rl4::MachineLearnedBehavior::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehavior.h, строка 43 · function

```
void rl4::MachineLearnedBehavior::save(Archive & archive)
```

AST · строки 43–46

```
44 Вызывает evaluator->save(archive)
45 Операция — archive << meshRegionCounts
```

<a id="sym-90319"></a>

## rl4::MachineLearnedBehavior::getMeshCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehavior.h, строка 48 · prototype

```
std::uint16_t rl4::MachineLearnedBehavior::getMeshCount() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90307)

<a id="sym-90320"></a>

## rl4::MachineLearnedBehavior::getMeshRegionCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehavior.h, строка 49 · prototype

```
std::uint16_t rl4::MachineLearnedBehavior::getMeshRegionCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90308)

<a id="sym-90321"></a>

## rl4::MachineLearnedBehavior::getMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehavior.h, строка 50 · prototype

```
std::uint16_t rl4::MachineLearnedBehavior::getMLOperationSetCount(std::uint16_t mlTypeIndex) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90309)

<a id="sym-90322"></a>

## rl4::MachineLearnedBehavior::getMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehavior.h, строка 51 · prototype

```
std::uint16_t rl4::MachineLearnedBehavior::getMLOperationCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90310)

<a id="sym-90323"></a>

## rl4::MachineLearnedBehavior::getMLOperationIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehavior.h, строка 52 · prototype

```
ConstArrayView<std::uint16_t> rl4::MachineLearnedBehavior::getMLOperationIndicesForLOD(std::uint16_t lod,std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90311)

<a id="sym-90324"></a>

## rl4::MachineLearnedBehaviorEvaluator::~MachineLearnedBehaviorEvaluator

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorEvaluator.cpp, строка 7 · prototype

```
rl4::MachineLearnedBehaviorEvaluator::~MachineLearnedBehaviorEvaluator()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90325"></a>

## rl4::MachineLearnedBehaviorEvaluator::~MachineLearnedBehaviorEvaluator

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorEvaluator.h, строка 17 · prototype

```
rl4::MachineLearnedBehaviorEvaluator::~MachineLearnedBehaviorEvaluator()
```

[Разбор связанной реализации](symbols-0091.md#sym-90324)

<a id="sym-90326"></a>

## rl4::MachineLearnedBehaviorEvaluator::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorEvaluator.h, строка 20 · prototype

```
MachineLearnedBehaviorOutputInstance::Pointer rl4::MachineLearnedBehaviorEvaluator::createInstance(MemoryResource * instanceMemRes) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90327"></a>

## rl4::MachineLearnedBehaviorEvaluator::getMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorEvaluator.h, строка 21 · prototype

```
std::uint16_t rl4::MachineLearnedBehaviorEvaluator::getMLOperationSetCount(std::uint16_t mlTypeIndex) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90328"></a>

## rl4::MachineLearnedBehaviorEvaluator::getMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorEvaluator.h, строка 22 · prototype

```
std::uint16_t rl4::MachineLearnedBehaviorEvaluator::getMLOperationCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90329"></a>

## rl4::MachineLearnedBehaviorEvaluator::getMLOperationIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorEvaluator.h, строка 23 · prototype

```
ConstArrayView<std::uint16_t> rl4::MachineLearnedBehaviorEvaluator::getMLOperationIndicesForLOD(std::uint16_t lod,std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90330"></a>

## rl4::MachineLearnedBehaviorEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorEvaluator.h, строка 26 · prototype

```
void rl4::MachineLearnedBehaviorEvaluator::calculate(ControlsInputInstance * inputs,MachineLearnedBehaviorOutputInstance * intermediateOutputs,std::uint16_t lod) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90331"></a>

## rl4::MachineLearnedBehaviorEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorEvaluator.h, строка 29 · prototype

```
void rl4::MachineLearnedBehaviorEvaluator::calculate(ControlsInputInstance * inputs,MachineLearnedBehaviorOutputInstance * intermediateOutputs,std::uint16_t lod,std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90332"></a>

## rl4::MachineLearnedBehaviorEvaluator::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorEvaluator.h, строка 35 · prototype

```
void rl4::MachineLearnedBehaviorEvaluator::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90333"></a>

## rl4::MachineLearnedBehaviorEvaluator::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorEvaluator.h, строка 36 · prototype

```
void rl4::MachineLearnedBehaviorEvaluator::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90334"></a>

## rl4::createMLEvaluator

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorFactory.cpp, строка 17 · function

```
MachineLearnedBehaviorEvaluator::Pointer rl4::createMLEvaluator(const Configuration & config,RigMetadata * meta,const dna::Reader * reader,MemoryResource * memRes)
```

Возвращает результат ml::cpu::Factory::create с аргументами config, meta, reader, memRes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–22

```
21 Возвращает ml::cpu::Factory::create(config, meta, reader, memRes)
```

<a id="sym-90335"></a>

## rl4::MachineLearnedBehaviorFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorFactory.cpp, строка 24 · function

```
MachineLearnedBehavior::Pointer rl4::MachineLearnedBehaviorFactory::create(const Configuration & config,RigMetadata * meta,const dna::Reader * reader,MemoryResource * memRes)
```

AST · строки 24–45

```
28 Объявляет — auto moduleFactory = UniqueInstance<MachineLearnedBehavior>::with(memRes);
29 Если (!config.loadMachineLearnedBehavior || (meta->lodCount == 0u) || (meta->mlTypeCount == 0u))
30   Вызывает meta->pushBackEvaluator(EvaluatorType::Null)
31   Объявляет — auto evaluator = UniqueInstance<MachineLearnedBehaviorNullEvaluator, MachineLearnedBehaviorEvaluator>::with(memRes).create();
33   Возвращает moduleFactory.create(std::move(evaluator), memRes)
36 Вызывает meta->pushBackEvaluator(EvaluatorType::Concrete)
38 Объявляет — Vector<std::uint16_t> meshRegionCount{memRes};
39 Вызывает meshRegionCount.resize(reader->getMeshCount())
40 Цикл — for (std::uint16_t meshIdx = {}; meshIdx < meshRegionCount.size(); ++meshIdx)
41   Записывает в meshRegionCount[meshIdx] значение reader->getMeshRegionCount(meshIdx)
44 Возвращает moduleFactory.create(createMLEvaluator(config, meta, reader, memRes), std::move(meshRegionCount))
```

<a id="sym-90336"></a>

## rl4::MachineLearnedBehaviorFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorFactory.cpp, строка 47 · function

```
MachineLearnedBehavior::Pointer rl4::MachineLearnedBehaviorFactory::create(const Configuration & config,RigMetadata * meta,MemoryResource * memRes)
```

AST · строки 47–62

```
50 Объявляет — auto moduleFactory = UniqueInstance<MachineLearnedBehavior>::with(memRes);
51 Объявляет — const EvaluatorType type = meta->popFrontEvaluator();
53 Если (type == EvaluatorType::Null)
54   Вызывает meta->pushBackEvaluator(EvaluatorType::Null)
55   Объявляет — auto evaluator = UniqueInstance<MachineLearnedBehaviorNullEvaluator, MachineLearnedBehaviorEvaluator>::with(memRes).create();
57   Возвращает moduleFactory.create(std::move(evaluator), memRes)
60 Вызывает meta->pushBackEvaluator(EvaluatorType::Concrete)
61 Возвращает moduleFactory.create(createMLEvaluator(config, meta, nullptr, memRes), memRes)
```

<a id="sym-90337"></a>

## rl4::MachineLearnedBehaviorFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorFactory.h, строка 14 · prototype

```
MachineLearnedBehavior::Pointer rl4::MachineLearnedBehaviorFactory::create(const Configuration & config,RigMetadata * meta,const dna::Reader * reader,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90335)

<a id="sym-90338"></a>

## rl4::MachineLearnedBehaviorFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorFactory.h, строка 18 · prototype

```
MachineLearnedBehavior::Pointer rl4::MachineLearnedBehaviorFactory::create(const Configuration & config,RigMetadata * meta,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90336)

<a id="sym-90339"></a>

## rl4::MachineLearnedBehaviorNullEvaluator::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorNullEvaluator.cpp, строка 9 · function

```
MachineLearnedBehaviorOutputInstance::Pointer rl4::MachineLearnedBehaviorNullEvaluator::createInstance(MemoryResource * instanceMemRes) const
```

AST · строки 9–13

```
11 Возвращает UniqueInstance<MachineLearnedBehaviorNullOutputInstance, MachineLearnedBehaviorOutputInstance>::with(instanceMemRes) .create()
```

<a id="sym-90340"></a>

## rl4::MachineLearnedBehaviorNullEvaluator::getMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorNullEvaluator.cpp, строка 15 · function

```
std::uint16_t rl4::MachineLearnedBehaviorNullEvaluator::getMLOperationSetCount(std::uint16_t) const
```

AST · строки 15–17

```
16 Возвращает {}
```

<a id="sym-90341"></a>

## rl4::MachineLearnedBehaviorNullEvaluator::getMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorNullEvaluator.cpp, строка 19 · function

```
std::uint16_t rl4::MachineLearnedBehaviorNullEvaluator::getMLOperationCount(std::uint16_t,std::uint16_t) const
```

AST · строки 19–21

```
20 Возвращает {}
```

<a id="sym-90342"></a>

## rl4::MachineLearnedBehaviorNullEvaluator::getMLOperationIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorNullEvaluator.cpp, строка 23 · function

```
ConstArrayView<std::uint16_t> rl4::MachineLearnedBehaviorNullEvaluator::getMLOperationIndicesForLOD(std::uint16_t,std::uint16_t,std::uint16_t) const
```

AST · строки 23–27

```
26 Возвращает {}
```

<a id="sym-90343"></a>

## rl4::MachineLearnedBehaviorNullEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorNullEvaluator.cpp, строка 29 · function

```
void rl4::MachineLearnedBehaviorNullEvaluator::calculate(ControlsInputInstance *,MachineLearnedBehaviorOutputInstance *,std::uint16_t) const
```

AST · строки 29–32

```
31 Пустое тело функции.
```

<a id="sym-90344"></a>

## rl4::MachineLearnedBehaviorNullEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorNullEvaluator.cpp, строка 34 · function

```
void rl4::MachineLearnedBehaviorNullEvaluator::calculate(ControlsInputInstance *,MachineLearnedBehaviorOutputInstance *,std::uint16_t,std::uint16_t,std::uint16_t,std::uint16_t) const
```

AST · строки 34–40

```
39 Пустое тело функции.
```

<a id="sym-90345"></a>

## rl4::MachineLearnedBehaviorNullEvaluator::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorNullEvaluator.cpp, строка 42 · function

```
void rl4::MachineLearnedBehaviorNullEvaluator::load(terse::BinaryInputArchive<BoundedIOStream> &)
```

AST · строки 42–43

```
42 Пустое тело функции.
```

<a id="sym-90346"></a>

## rl4::MachineLearnedBehaviorNullEvaluator::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorNullEvaluator.cpp, строка 45 · function

```
void rl4::MachineLearnedBehaviorNullEvaluator::save(terse::BinaryOutputArchive<BoundedIOStream> &)
```

AST · строки 45–46

```
45 Пустое тело функции.
```

<a id="sym-90347"></a>

## rl4::MachineLearnedBehaviorNullEvaluator::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorNullEvaluator.h, строка 15 · prototype

```
MachineLearnedBehaviorOutputInstance::Pointer rl4::MachineLearnedBehaviorNullEvaluator::createInstance(MemoryResource * instanceMemRes) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90339)

<a id="sym-90348"></a>

## rl4::MachineLearnedBehaviorNullEvaluator::getMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorNullEvaluator.h, строка 16 · prototype

```
std::uint16_t rl4::MachineLearnedBehaviorNullEvaluator::getMLOperationSetCount(std::uint16_t) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90340)

<a id="sym-90349"></a>

## rl4::MachineLearnedBehaviorNullEvaluator::getMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorNullEvaluator.h, строка 17 · prototype

```
std::uint16_t rl4::MachineLearnedBehaviorNullEvaluator::getMLOperationCount(std::uint16_t,std::uint16_t) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90341)

<a id="sym-90350"></a>

## rl4::MachineLearnedBehaviorNullEvaluator::getMLOperationIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorNullEvaluator.h, строка 18 · prototype

```
ConstArrayView<std::uint16_t> rl4::MachineLearnedBehaviorNullEvaluator::getMLOperationIndicesForLOD(std::uint16_t,std::uint16_t,std::uint16_t) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90342)

<a id="sym-90351"></a>

## rl4::MachineLearnedBehaviorNullEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorNullEvaluator.h, строка 21 · prototype

```
void rl4::MachineLearnedBehaviorNullEvaluator::calculate(ControlsInputInstance *,MachineLearnedBehaviorOutputInstance *,std::uint16_t) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90343)

<a id="sym-90352"></a>

## rl4::MachineLearnedBehaviorNullEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorNullEvaluator.h, строка 24 · prototype

```
void rl4::MachineLearnedBehaviorNullEvaluator::calculate(ControlsInputInstance *,MachineLearnedBehaviorOutputInstance *,std::uint16_t,std::uint16_t,std::uint16_t,std::uint16_t) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90344)

<a id="sym-90353"></a>

## rl4::MachineLearnedBehaviorNullEvaluator::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorNullEvaluator.h, строка 30 · prototype

```
void rl4::MachineLearnedBehaviorNullEvaluator::load(terse::BinaryInputArchive<BoundedIOStream> &)
```

[Разбор связанной реализации](symbols-0091.md#sym-90345)

<a id="sym-90354"></a>

## rl4::MachineLearnedBehaviorNullEvaluator::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorNullEvaluator.h, строка 31 · prototype

```
void rl4::MachineLearnedBehaviorNullEvaluator::save(terse::BinaryOutputArchive<BoundedIOStream> &)
```

[Разбор связанной реализации](symbols-0091.md#sym-90346)

<a id="sym-90355"></a>

## rl4::MachineLearnedBehaviorNullOutputInstance::getMaskBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorNullOutputInstance.cpp, строка 7 · function

```
ArrayView<float> rl4::MachineLearnedBehaviorNullOutputInstance::getMaskBuffer()
```

AST · строки 7–9

```
8 Возвращает {}
```

<a id="sym-90356"></a>

## rl4::MachineLearnedBehaviorNullOutputInstance::getMaskBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorNullOutputInstance.cpp, строка 11 · function

```
ConstArrayView<float> rl4::MachineLearnedBehaviorNullOutputInstance::getMaskBuffer() const
```

AST · строки 11–13

```
12 Возвращает {}
```

<a id="sym-90357"></a>

## rl4::MachineLearnedBehaviorNullOutputInstance::getMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorNullOutputInstance.cpp, строка 15 · function

```
std::uint16_t rl4::MachineLearnedBehaviorNullOutputInstance::getMLOperationSetCount(std::uint16_t) const
```

AST · строки 15–17

```
16 Возвращает {}
```

<a id="sym-90358"></a>

## rl4::MachineLearnedBehaviorNullOutputInstance::getMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorNullOutputInstance.cpp, строка 19 · function

```
std::uint16_t rl4::MachineLearnedBehaviorNullOutputInstance::getMLOperationCount(std::uint16_t,std::uint16_t) const
```

AST · строки 19–22

```
21 Возвращает {}
```

<a id="sym-90359"></a>

## rl4::MachineLearnedBehaviorNullOutputInstance::getMaskBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorNullOutputInstance.h, строка 11 · prototype

```
ArrayView<float> rl4::MachineLearnedBehaviorNullOutputInstance::getMaskBuffer()
```

[Разбор связанной реализации](symbols-0091.md#sym-90355)

<a id="sym-90360"></a>

## rl4::MachineLearnedBehaviorNullOutputInstance::getMaskBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorNullOutputInstance.h, строка 12 · prototype

```
ConstArrayView<float> rl4::MachineLearnedBehaviorNullOutputInstance::getMaskBuffer() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90356)

<a id="sym-90361"></a>

## rl4::MachineLearnedBehaviorNullOutputInstance::getMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorNullOutputInstance.h, строка 13 · prototype

```
std::uint16_t rl4::MachineLearnedBehaviorNullOutputInstance::getMLOperationSetCount(std::uint16_t) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90357)

<a id="sym-90362"></a>

## rl4::MachineLearnedBehaviorNullOutputInstance::getMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorNullOutputInstance.h, строка 14 · prototype

```
std::uint16_t rl4::MachineLearnedBehaviorNullOutputInstance::getMLOperationCount(std::uint16_t,std::uint16_t) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90358)

<a id="sym-90363"></a>

## rl4::MachineLearnedBehaviorOutputInstance::~MachineLearnedBehaviorOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorOutputInstance.cpp, строка 7 · prototype

```
rl4::MachineLearnedBehaviorOutputInstance::~MachineLearnedBehaviorOutputInstance()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90364"></a>

## rl4::MachineLearnedBehaviorOutputInstance::~MachineLearnedBehaviorOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorOutputInstance.h, строка 14 · prototype

```
rl4::MachineLearnedBehaviorOutputInstance::~MachineLearnedBehaviorOutputInstance()
```

[Разбор связанной реализации](symbols-0091.md#sym-90363)

<a id="sym-90365"></a>

## rl4::MachineLearnedBehaviorOutputInstance::getMaskBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorOutputInstance.h, строка 15 · prototype

```
ArrayView<float> rl4::MachineLearnedBehaviorOutputInstance::getMaskBuffer()
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90366"></a>

## rl4::MachineLearnedBehaviorOutputInstance::getMaskBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorOutputInstance.h, строка 16 · prototype

```
ConstArrayView<float> rl4::MachineLearnedBehaviorOutputInstance::getMaskBuffer() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90367"></a>

## rl4::MachineLearnedBehaviorOutputInstance::getMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorOutputInstance.h, строка 17 · prototype

```
std::uint16_t rl4::MachineLearnedBehaviorOutputInstance::getMLOperationSetCount(std::uint16_t mlTypeIndex) const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90368"></a>

## rl4::MachineLearnedBehaviorOutputInstance::getMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/MachineLearnedBehaviorOutputInstance.h, строка 18 · prototype

```
std::uint16_t rl4::MachineLearnedBehaviorOutputInstance::getMLOperationCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90369"></a>

## rl4::ml::cpu::Evaluator::Evaluator

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorEvaluator.cpp, строка 28 · function

```
rl4::ml::cpu::Evaluator::Evaluator(const Configuration & config_,Matrix<LODSpec<std::uint16_t>> && lods_,Matrix<OperationSet::Pointer> && mlOperations_,Vector<Matrix<std::uint16_t>> && bufferSizes_,std::uint32_t meshRegionCount_,OutputInstance::Factory instanceFactory_)
```

AST · строки 28–40

```
33 Инициализирует — : config{&config_}, lods{std::move(lods_)}, mlOperations{std::move(mlOperations_)}, bufferSizes{std::move(bufferSizes_)}, meshRegionCount{meshRegionCount_}, instanceFactory{instanceFactory_}
39 Пустое тело функции.
```

<a id="sym-90370"></a>

## rl4::ml::cpu::Evaluator::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorEvaluator.cpp, строка 42 · function

```
MachineLearnedBehaviorOutputInstance::Pointer rl4::ml::cpu::Evaluator::createInstance(MemoryResource * instanceMemRes) const
```

Возвращает результат instanceFactory с аргументами bufferSizes, meshRegionCount, instanceMemRes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–44

```
43 Возвращает instanceFactory(bufferSizes, meshRegionCount, instanceMemRes)
```

<a id="sym-90371"></a>

## rl4::ml::cpu::Evaluator::getMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorEvaluator.cpp, строка 46 · function

```
std::uint16_t rl4::ml::cpu::Evaluator::getMLOperationSetCount(std::uint16_t mlTypeIndex) const
```

AST · строки 46–48

```
47 Возвращает static_cast<std::uint16_t>(mlOperations[mlTypeIndex].size())
```

<a id="sym-90372"></a>

## rl4::ml::cpu::Evaluator::getMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorEvaluator.cpp, строка 50 · function

```
std::uint16_t rl4::ml::cpu::Evaluator::getMLOperationCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

AST · строки 50–54

```
51 Вызывает assert(mlTypeIndex < lods.size())
52 Вызывает assert(mlOperationSetIndex < lods[mlTypeIndex].size())
53 Возвращает static_cast<std::uint16_t>(lods[mlTypeIndex][mlOperationSetIndex].count)
```

<a id="sym-90373"></a>

## rl4::ml::cpu::Evaluator::getMLOperationIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorEvaluator.cpp, строка 56 · function

```
ConstArrayView<std::uint16_t> rl4::ml::cpu::Evaluator::getMLOperationIndicesForLOD(std::uint16_t lod,std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

AST · строки 56–63

```
59 Вызывает assert(mlTypeIndex < lods.size())
60 Вызывает assert(mlOperationSetIndex < lods[mlTypeIndex].size())
61 Вызывает assert(lod < lods[mlTypeIndex][mlOperationSetIndex].indicesPerLOD.size())
62 Возвращает lods[mlTypeIndex][mlOperationSetIndex].indicesPerLOD[lod]
```

<a id="sym-90374"></a>

## rl4::ml::cpu::Evaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorEvaluator.cpp, строка 65 · function

```
void rl4::ml::cpu::Evaluator::calculate(ControlsInputInstance * inputs,MachineLearnedBehaviorOutputInstance * intermediateOutputs,std::uint16_t lod,std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

AST · строки 65–86

```
71 Объявляет — auto* out = static_cast<OutputInstance*>(intermediateOutputs);
72 Объявляет — const auto masks = out->getMaskBuffer();
73 Объявляет — auto inputBuffer = inputs->getInputBuffer();
74 Объявляет — const auto allWorkPtrs = out->getWorkBufferPtrs(mlTypeIndex);
75 Объявляет — const auto allWorkHalfSizes = out->getWorkBufferHalfSizes(mlTypeIndex);
76 Объявляет — const auto setOffsets = out->getWorkBufferOffsetsPerOperationSet(mlTypeIndex);
77 Объявляет — const auto opSetWorkBufferOffset = setOffsets[mlOperationSetIndex];
78 Вызывает mlOperations[mlTypeIndex][mlOperationSetIndex]->execute(ConstArrayView<std::uint16_t>(&mlOperationIndex, 1ul), lod, masks, inputBuffer, opSetWorkBufferOffset, allWorkPtrs, allWorkHalfSizes, setOffsets)
```

<a id="sym-90375"></a>

## rl4::ml::cpu::Evaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorEvaluator.cpp, строка 88 · function

```
void rl4::ml::cpu::Evaluator::calculate(ControlsInputInstance * inputs,MachineLearnedBehaviorOutputInstance * intermediateOutputs,std::uint16_t lod) const
```

AST · строки 88–114

```
91 Объявляет — auto* out = static_cast<OutputInstance*>(intermediateOutputs);
92 Объявляет — const auto masks = out->getMaskBuffer();
93 Объявляет — auto inputBuffer = inputs->getInputBuffer();
94 Цикл — for (std::uint16_t typeIdx = {}; typeIdx < static_cast<std::uint16_t>(mlOperations.size()); ++typeIdx)
95   Объявляет — const auto& lodsPerType = lods[typeIdx];
96   Объявляет — const auto& opsPerType = mlOperations[typeIdx];
97   Объявляет — const auto allWorkPtrs = out->getWorkBufferPtrs(typeIdx);
98   Объявляет — const auto allWorkHalfSizes = out->getWorkBufferHalfSizes(typeIdx);
99   Объявляет — const auto setOffsets = out->getWorkBufferOffsetsPerOperationSet(typeIdx);
100   Объявляет — const auto opSetCount = static_cast<std::uint16_t>(mlOperations[typeIdx].size());
101   Цикл — for (std::uint16_t opSetIdx = {}; opSetIdx < opSetCount; ++opSetIdx)
102     Объявляет — const auto& activeOpIndices = lodsPerType[opSetIdx].indicesPerLOD[lod];
103     Объявляет — const auto opSetWorkBufferOffset = setOffsets[opSetIdx];
104     Вызывает opsPerType[opSetIdx]->execute(activeOpIndices, lod, masks, inputBuffer, opSetWorkBufferOffset, allWorkPtrs, allWorkHalfSizes, setOffsets)
```

<a id="sym-90376"></a>

## rl4::ml::cpu::Evaluator::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorEvaluator.cpp, строка 116 · function

```
void rl4::ml::cpu::Evaluator::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

AST · строки 116–147

```
117 Вызывает archive(lods)
119 Объявляет — auto memRes = mlOperations.get_allocator().getMemoryResource();
121 Объявляет — std::uint32_t mlTypeCount = {};
122 Вызывает archive(mlTypeCount)
123 Вызывает mlOperations.resize(mlTypeCount)
125 Операция — using BasePointer = UniqueInstance<OperationSet>::PointerType;
126 Объявляет — RuntimeTemplateInstantiator instantiator{config};
128 Цикл — for (std::uint32_t typeIdx = {}; typeIdx < mlTypeCount; ++typeIdx)
129   Объявляет — std::uint32_t mlSetCount = {};
130   Вызывает archive(mlSetCount)
131   Вызывает mlOperations[typeIdx].resize(mlSetCount)
133   Цикл — for (std::uint32_t opSetIdx = {}; opSetIdx < mlSetCount; ++opSetIdx)
134     Объявляет — OperationSetType setType = {};
135     Вызывает archive(setType)
137     Объявляет — OperationSetData opSetData{memRes};
138     Записывает в opSetData.type значение setType
139     Объявляет — auto opSet = instantiator.invoke<OperationSetFactory, BasePointer>(std::move(opSetData), memRes);
140     Вызывает opSet->load(archive)
141     Записывает в mlOperations[typeIdx][opSetIdx] значение std::move(opSet)
145 Вызывает archive(bufferSizes)
146 Вызывает archive(meshRegionCount)
```

<a id="sym-90377"></a>

## rl4::ml::cpu::Evaluator::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorEvaluator.cpp, строка 149 · function

```
void rl4::ml::cpu::Evaluator::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

AST · строки 149–164

```
150 Вызывает archive(lods)
152 Вызывает archive(static_cast<std::uint32_t>(mlOperations.size()))
153 Перебор — for (auto& mlTypeSets : mlOperations)
154   Вызывает archive(static_cast<std::uint32_t>(mlTypeSets.size()))
155   Перебор — for (auto& opSet : mlTypeSets)
156     Объявляет — OperationSetType setType = opSet->getType();
157     Вызывает archive(setType)
158     Вызывает opSet->save(archive)
162 Вызывает archive(bufferSizes)
163 Вызывает archive(meshRegionCount)
```

<a id="sym-90378"></a>

## rl4::ml::cpu::Evaluator::Evaluator

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorEvaluator.h, строка 27 · prototype

```
rl4::ml::cpu::Evaluator::Evaluator(const Configuration & config_,Matrix<LODSpec<std::uint16_t>> && lods_,Matrix<OperationSet::Pointer> && mlOperations_,Vector<Matrix<std::uint16_t>> && bufferSizes_,std::uint32_t meshRegionCount_,OutputInstance::Factory instanceFactory_)
```

[Разбор связанной реализации](symbols-0091.md#sym-90369)

<a id="sym-90379"></a>

## rl4::ml::cpu::Evaluator::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorEvaluator.h, строка 33 · prototype

```
MachineLearnedBehaviorOutputInstance::Pointer rl4::ml::cpu::Evaluator::createInstance(MemoryResource * instanceMemRes) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90370)

<a id="sym-90380"></a>

## rl4::ml::cpu::Evaluator::getMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorEvaluator.h, строка 34 · prototype

```
std::uint16_t rl4::ml::cpu::Evaluator::getMLOperationSetCount(std::uint16_t mlTypeIndex) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90371)

<a id="sym-90381"></a>

## rl4::ml::cpu::Evaluator::getMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorEvaluator.h, строка 35 · prototype

```
std::uint16_t rl4::ml::cpu::Evaluator::getMLOperationCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90372)

<a id="sym-90382"></a>

## rl4::ml::cpu::Evaluator::getMLOperationIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorEvaluator.h, строка 36 · prototype

```
ConstArrayView<std::uint16_t> rl4::ml::cpu::Evaluator::getMLOperationIndicesForLOD(std::uint16_t lod,std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90373)

<a id="sym-90383"></a>

## rl4::ml::cpu::Evaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorEvaluator.h, строка 39 · prototype

```
void rl4::ml::cpu::Evaluator::calculate(ControlsInputInstance * inputs,MachineLearnedBehaviorOutputInstance * intermediateOutputs,std::uint16_t lod,std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90374)

<a id="sym-90384"></a>

## rl4::ml::cpu::Evaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorEvaluator.h, строка 45 · prototype

```
void rl4::ml::cpu::Evaluator::calculate(ControlsInputInstance * inputs,MachineLearnedBehaviorOutputInstance * intermediateOutputs,std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90375)

<a id="sym-90385"></a>

## rl4::ml::cpu::Evaluator::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorEvaluator.h, строка 48 · prototype

```
void rl4::ml::cpu::Evaluator::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

[Разбор связанной реализации](symbols-0091.md#sym-90376)

<a id="sym-90386"></a>

## rl4::ml::cpu::Evaluator::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorEvaluator.h, строка 49 · prototype

```
void rl4::ml::cpu::Evaluator::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

[Разбор связанной реализации](symbols-0091.md#sym-90377)

<a id="sym-90387"></a>

## rl4::ml::cpu::remapSetIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorFactory.cpp, строка 37 · function

```
void rl4::ml::cpu::remapSetIndices(Vector<Dependency> & deps,ConstArrayView<std::uint16_t> deletedSets)
```

AST · строки 37–54

```
38 Цикл — for (std::size_t i = deps.size() - 1; i != static_cast<std::size_t>(-1); --i)
39   Если (std::find(deletedSets.begin(), deletedSets.end(), deps[i].opSetIdx) != deletedSets.end())
40     Вызывает deps.erase(extd::advanced(deps.begin(), i))
41   Иначе
42     Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__) && (__GNUC__ < 7)
43       Операция — #pragma GCC diagnostic push
44       Операция — #pragma GCC diagnostic ignored "-Wattributes"
46     Объявляет — const auto delta = std::count_if(deletedSets.begin(), deletedSets.end(), [&](std::uint16_t d) { return d < deps[i].opSetIdx; });
48     Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__) && (__GNUC__ < 7)
49       Операция — #pragma GCC diagnostic pop
51     Записывает в deps[i].opSetIdx значение static_cast<std::uint16_t>(deps[i].opSetIdx - delta)
```

<a id="sym-90388"></a>

## rl4::ml::cpu::remapSetIndices::__anon68982fd30102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorFactory.cpp, строка 47 · function

```
rl4::ml::cpu::remapSetIndices::__anon68982fd30102(std::uint16_t d)
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — [&]
47 Возвращает d < deps[i].opSetIdx
```

<a id="sym-90389"></a>

## rl4::ml::cpu::getOperationInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorFactory.cpp, строка 56 · function

```
Vector<std::uint16_t> rl4::ml::cpu::getOperationInputIndices(const dna::Reader * reader,std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,MemoryResource * memRes)
```

AST · строки 56–80

```
61 Объявляет — Vector<std::uint16_t> inputIndices{memRes};
62 Объявляет — const auto dependencyOperationSetIndices = reader->getMLOperationDependencyOperationSetIndices(mlTypeIndex, mlOperationSetIndex, mlOperationIndex);
64 Объявляет — const auto dependencyOperationIndices = reader->getMLOperationDependencyOperationIndices(mlTypeIndex, mlOperationSetIndex, mlOperationIndex);
66 Вызывает assert(dependencyOperationSetIndices.size() == dependencyOperationIndices.size())
67 Цикл — for (std::size_t i = {}; i < dependencyOperationIndices.size(); ++i)
68   Объявляет — const auto type = reader->getMLOperationType(mlTypeIndex, dependencyOperationSetIndices[i], dependencyOperationIndices[i]);
70   Если (type == dna::MachineLearnedBehaviorOperationType::Gather)
71     Объявляет — const auto params = reader->getMLOperationParameters(mlTypeIndex, dependencyOperationSetIndices[i], dependencyOperationIndices[i]);
73     Вызывает inputIndices.reserve(inputIndices.size() + params.size())
74     Перебор — for (auto inputIndex : params)
75       Вызывает inputIndices.push_back(static_cast<std::uint16_t>(inputIndex))
79 Возвращает inputIndices
```

<a id="sym-90390"></a>

## rl4::ml::cpu::getOperationOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorFactory.cpp, строка 82 · function

```
Vector<std::uint16_t> rl4::ml::cpu::getOperationOutputIndices(const dna::Reader * reader,std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,MemoryResource * memRes)
```

AST · строки 82–114

```
87 Объявляет — Vector<std::uint16_t> outputIndices{memRes};
88 Цикл — for (std::uint16_t depOSI = static_cast<std::uint16_t>(mlOperationSetIndex + 1); depOSI < reader->getMLOperationSetCount(mlTypeIndex); ++depOSI)
91   Цикл — for (std::uint16_t depOI = {}; depOI < reader->getMLOperationCount(mlTypeIndex, depOSI); ++depOI)
92     Объявляет — const auto type = reader->getMLOperationType(mlTypeIndex, depOSI, depOI);
93     Если (type == dna::MachineLearnedBehaviorOperationType::Scatter)
94       Объявляет — const auto dependencyOperationSetIndices = reader->getMLOperationDependencyOperationSetIndices(mlTypeIndex, depOSI, depOI);
96       Объявляет — const auto dependencyOperationIndices = reader->getMLOperationDependencyOperationIndices(mlTypeIndex, depOSI, depOI);
98       Вызывает assert(dependencyOperationSetIndices.size() == dependencyOperationIndices.size())
99       Цикл — for (std::size_t i = {}; i < dependencyOperationIndices.size(); ++i)
100         Объявляет — const auto opSetIdx = dependencyOperationSetIndices[i];
101         Объявляет — const auto opIdx = dependencyOperationIndices[i];
102         Если ((opSetIdx == mlOperationSetIndex) && (opIdx == mlOperationIndex))
103           Объявляет — const auto params = reader->getMLOperationParameters(mlTypeIndex, depOSI, depOI);
104           Вызывает outputIndices.reserve(outputIndices.size() + params.size())
105           Перебор — for (auto outputIndex : params)
106             Вызывает outputIndices.push_back(static_cast<std::uint16_t>(outputIndex))
113 Возвращает outputIndices
```

<a id="sym-90391"></a>

## rl4::ml::cpu::getDefaultValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorFactory.cpp, строка 116 · function

```
Vector<float> rl4::ml::cpu::getDefaultValues(const dna::Reader * reader,ConstArrayView<std::uint16_t> outputControlIndices,std::uint16_t outputCount,MemoryResource * memRes)
```

AST · строки 116–170

```
120 Объявляет — Vector<float> defaultValues{outputCount, 0.0f, memRes};
121 Объявляет — const auto mlJointsInputIndices = reader->getMLJointsInputIndices();
122 Объявляет — const auto mlJointsOutputIndices = reader->getMLJointsOutputIndices();
124 Объявляет — auto getTransformType = [reader](dna::MachineLearnedBehaviorParameterKey key, std::uint16_t defaultValue) { const auto paramKeys = reader->getMLJointsParameterKeys(); const auto paramValues = reader->getMLJointsParameterValues(); for (std::size_t i = {}; i < paramKeys.size(); ++i) { if (paramKeys[i] == static_cast<std::uint16_t>(key)) { if (key == dna::MachineLearnedBehaviorParameterKey::JointTranslationType) { assert(paramValues[i] == static_cast<std::uint16_t>(dna::TranslationRepresentation::Vector)); return static_cast<std::uint16_t>(TranslationType::Vector); } else if (key == dna::MachineLearnedBehaviorParameterKey::JointRotationType) { const auto rotationType = static_cast<dna::RotationRepresentation>(paramValues[i]); if (rotationType == dna::RotationRepresentation::EulerAngles) { return static_cast<std::uint16_t>(RotationType::EulerAngles); } else if (rotationType == dna::RotationRepresentation::Quaternion) { return static_cast<std::uint16_t>(RotationType::Quaternions); } } else if (key == dna::MachineLearnedBehaviorParameterKey::JointScaleType) { assert(paramValues[i] == static_cast<std::uint16_t>(dna::ScaleRepresentation::Vector)); return static_cast<std::uint16_t>(ScaleType::Vector); } } } return defaultValue; };
147 Объявляет — const auto translationType = getTransformType(dna::MachineLearnedBehaviorParameterKey::JointTranslationType, static_cast<std::uint16_t>(TranslationType::Vector));
149 Объявляет — const auto rotationType = getTransformType(dna::MachineLearnedBehaviorParameterKey::JointRotationType, static_cast<std::uint16_t>(RotationType::EulerAngles));
151 Объявляет — const auto scaleType = getTransformType(dna::MachineLearnedBehaviorParameterKey::JointScaleType, static_cast<std::uint16_t>(ScaleType::Vector));
153 Объявляет — const auto attrCount = static_cast<std::uint16_t>(translationType + rotationType + scaleType);
154 Объявляет — const auto qwIndex = static_cast<std::uint16_t>(translationType + rotationType - 1);
156 Если (static_cast<RotationType>(rotationType) == RotationType::Quaternions)
157   Цикл — for (std::size_t opIdx = {}; opIdx < outputControlIndices.size(); ++opIdx)
158     Цикл — for (std::size_t ii = {}; ii < mlJointsInputIndices.size(); ++ii)
159       Если (outputControlIndices[opIdx] == mlJointsInputIndices[ii])
160         Если (mlJointsOutputIndices[ii] % attrCount == qwIndex)
161           Записывает в defaultValues[opIdx] значение 1.0f
163         Выходит из ближайшего цикла или switch — break;
169 Возвращает defaultValues
```

<a id="sym-90392"></a>

## rl4::ml::cpu::getDefaultValues::__anon68982fd30202

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorFactory.cpp, строка 124 · function

```
rl4::ml::cpu::getDefaultValues::__anon68982fd30202(dna::MachineLearnedBehaviorParameterKey key, std::uint16_t defaultValue)
```

Лямбда AST · строки 124–146

```
124 Захват лямбды — [reader]
125 Объявляет — const auto paramKeys = reader->getMLJointsParameterKeys();
126 Объявляет — const auto paramValues = reader->getMLJointsParameterValues();
127 Цикл — for (std::size_t i = {}; i < paramKeys.size(); ++i)
128   Если (paramKeys[i] == static_cast<std::uint16_t>(key))
129     Если (key == dna::MachineLearnedBehaviorParameterKey::JointTranslationType)
130       Вызывает assert(paramValues[i] == static_cast<std::uint16_t>(dna::TranslationRepresentation::Vector))
131       Возвращает static_cast<std::uint16_t>(TranslationType::Vector)
132     Иначе
132       Если (key == dna::MachineLearnedBehaviorParameterKey::JointRotationType)
133         Объявляет — const auto rotationType = static_cast<dna::RotationRepresentation>(paramValues[i]);
134         Если (rotationType == dna::RotationRepresentation::EulerAngles)
135           Возвращает static_cast<std::uint16_t>(RotationType::EulerAngles)
136         Иначе
136           Если (rotationType == dna::RotationRepresentation::Quaternion)
137             Возвращает static_cast<std::uint16_t>(RotationType::Quaternions)
139       Иначе
139         Если (key == dna::MachineLearnedBehaviorParameterKey::JointScaleType)
140           Вызывает assert(paramValues[i] == static_cast<std::uint16_t>(dna::ScaleRepresentation::Vector))
141           Возвращает static_cast<std::uint16_t>(ScaleType::Vector)
145 Возвращает defaultValue
```

<a id="sym-90393"></a>

## rl4::ml::cpu::populateMLLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorFactory.cpp, строка 172 · function

```
Vector<LODSpec<std::uint16_t>> rl4::ml::cpu::populateMLLODs(const dna::Reader * reader,std::uint16_t mlTypeIndex,MemoryResource * memRes)
```

AST · строки 172–187

```
175 Объявляет — const auto mlOperationSetCount = reader->getMLOperationSetCount(mlTypeIndex);
176 Объявляет — Vector<LODSpec<std::uint16_t>> lods{mlOperationSetCount, LODSpec<std::uint16_t>{memRes}, memRes};
177 Цикл — for (std::uint16_t mlOperationSetIndex = {}; mlOperationSetIndex < mlOperationSetCount; ++mlOperationSetIndex)
178   Объявляет — const auto lodCount = reader->getLODCount();
179   Вызывает lods[mlOperationSetIndex].indicesPerLOD.resize(lodCount)
180   Цикл — for (std::uint16_t lod = {}; lod < lodCount; ++lod)
181     Объявляет — const auto opIndices = reader->getMLOperationIndicesForLOD(mlTypeIndex, mlOperationSetIndex, lod);
182     Вызывает lods[mlOperationSetIndex].indicesPerLOD[lod].assign(opIndices.begin(), opIndices.end())
184   Записывает в lods[mlOperationSetIndex].count значение reader->getMLOperationCount(mlTypeIndex, mlOperationSetIndex)
186 Возвращает lods
```

<a id="sym-90394"></a>

## rl4::ml::cpu::createLayerDescriptor

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorFactory.cpp, строка 189 · function

```
NeuralNetLayer rl4::ml::cpu::createLayerDescriptor(std::uint32_t inputCount,std::uint32_t outputCount,ConstArrayView<std::uint32_t> lods,dna::ActivationFunction activationFunction,ConstArrayView<float> activationFunctionParams,MemoryResource * memRes)
```

AST · строки 189–215

```
195 Объявляет — NeuralNetLayer layer{memRes};
197 Записывает в layer.weights.original значение {outputCount, inputCount}
198 Объявляет — const std::uint32_t padding = extd::roundUp(layer.weights.original.rows, static_cast<std::uint32_t>(trimd::F128::size())) - layer.weights.original.rows;
200 Записывает в layer.weights.padded значение {layer.weights.original.rows + padding, layer.weights.original.cols}
201 Вызывает layer.weights.rows.reserve(lods.size())
202 Цикл — for (std::size_t lod = {}; lod < lods.size(); ++lod)
203   Вызывает layer.weights.rows.emplace_back(lods[lod], layer.weights.padded.rows, static_cast<std::uint32_t>(trimd::F256::size()), static_cast<std::uint32_t>(trimd::F128::size()))
208 Записывает в layer.weights.cols значение PaddedBlockView{layer.weights.padded.cols, layer.weights.padded.cols - (layer.weights.padded.cols % 4u), layer.weights.padded.cols - (layer.weights.padded.cols % 8u)}
212 Записывает в layer.activationFunction значение activationFunction
213 Вызывает layer.activationFunctionParameters.assign(activationFunctionParams.begin(), activationFunctionParams.end())
214 Возвращает layer
```

<a id="sym-90395"></a>

## rl4::ml::cpu::createNeuralNet

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorFactory.cpp, строка 218 · function

```
void rl4::ml::cpu::createNeuralNet(NeuralNet & neuralNet,const dna::Reader * reader,ConstArrayView<std::uint32_t> params,MemoryResource * memRes)
```

AST · строки 218–291

```
222 Объявляет — const auto neuralNetIndex = static_cast<std::uint16_t>(params[0]);
223 Объявляет — const auto layerCount = reader->getNeuralNetworkLayerCount(neuralNetIndex);
224 Объявляет — const auto lodCount = reader->getLODCount();
226 Объявляет — auto findMaskIndex = [reader, neuralNetIndex]() { std::uint32_t maskIndex = {}; for (std::uint16_t meshIndex = {}; meshIndex < reader->getMeshCount(); ++meshIndex) { for (std::uint16_t regionIndex = {}; regionIndex < reader->getMeshRegionCount(meshIndex); ++regionIndex, ++maskIndex) { const auto netIndicesForMeshRegion = reader->getNeuralNetworkIndicesForMeshRegion(meshIndex, regionIndex); if (extd::contains(netIndicesForMeshRegion, neuralNetIndex)) { return maskIndex; } } } return static_cast<std::uint32_t>(-1); };
240 Записывает в neuralNet.maskIndex значение findMaskIndex()
242 Объявляет — Vector<std::uint32_t> lods{lodCount, {}, memRes};
243 Если (params.size() > 1ul)
244   Записывает в params значение params.subview(1ul, params.size() - 1ul)
245   Вызывает assert(params.size() == static_cast<std::size_t>(layerCount) * static_cast<std::size_t>(lodCount))
248 Вызывает neuralNet.layers.reserve(layerCount)
251 Объявляет — std::size_t totalFlatSize = {};
252 Цикл — for (std::uint16_t layerIdx = {}; layerIdx < layerCount; ++layerIdx)
253   Объявляет — const auto biases = reader->getNeuralNetworkLayerBiases(neuralNetIndex, layerIdx);
254   Объявляет — const auto weights = reader->getNeuralNetworkLayerWeights(neuralNetIndex, layerIdx);
255   Объявляет — const auto activationFunction = reader->getNeuralNetworkLayerActivationFunction(neuralNetIndex, layerIdx);
256   Объявляет — const auto activationFunctionParams = reader->getNeuralNetworkLayerActivationFunctionParameters(neuralNetIndex, layerIdx);
257   Объявляет — const auto outputCount = static_cast<std::uint16_t>(biases.size());
258   Объявляет — const auto inputCount = static_cast<std::uint16_t>(weights.size() / outputCount);
259   Если (params.size() > 1ul)
260     Вызывает extd::copy(params.subview(static_cast<std::size_t>(layerIdx) * static_cast<std::size_t>(lodCount), lodCount), ArrayView<std::uint32_t>{lods})
262   Иначе
263     Перебор — for (auto& rowCount : lods)
264       Записывает в rowCount значение outputCount
267   Объявляет — auto layer = createLayerDescriptor(inputCount, outputCount, lods, activationFunction, activationFunctionParams, memRes);
268   Записывает в layer.weightOffset значение totalFlatSize
269   Обновляет totalFlatSize операцией += с layer.weights.padded.size()
270   Записывает в layer.biasOffset значение totalFlatSize
271   Обновляет totalFlatSize операцией += с layer.weights.padded.rows
272   Вызывает neuralNet.layers.push_back(std::move(layer))
276 Вызывает neuralNet.flatData.resize<T>(totalFlatSize)
277 Объявляет — T* flat = neuralNet.flatData.template data<T>();
280 Цикл — for (std::uint16_t layerIdx = {}; layerIdx < layerCount; ++layerIdx)
281   Объявляет — const auto& layer = neuralNet.layers[layerIdx];
282   Объявляет — const auto weights = reader->getNeuralNetworkLayerWeights(neuralNetIndex, layerIdx);
283   Объявляет — const auto biases = reader->getNeuralNetworkLayerBiases(neuralNetIndex, layerIdx);
284   Вызывает bpcm::Optimizer<TF128, TF256::size(), TF128::size(), 1u>::optimize(flat + layer.weightOffset, weights.data(), layer.weights.original)
287   Вызывает bpcm::Optimizer<TF128, TF256::size(), TF128::size(), 1u>::optimize(flat + layer.biasOffset, biases.data(), Extent{layer.weights.original.rows, 1u})
```

<a id="sym-90396"></a>

## rl4::ml::cpu::createNeuralNet::__anon68982fd30302

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorFactory.cpp, строка 226 · function

```
rl4::ml::cpu::createNeuralNet::__anon68982fd30302()
```

Лямбда AST · строки 226–238

```
226 Захват лямбды — [reader, neuralNetIndex]
227 Объявляет — std::uint32_t maskIndex = {};
228 Цикл — for (std::uint16_t meshIndex = {}; meshIndex < reader->getMeshCount(); ++meshIndex)
229   Цикл — for (std::uint16_t regionIndex = {}; regionIndex < reader->getMeshRegionCount(meshIndex); ++regionIndex, ++maskIndex)
231     Объявляет — const auto netIndicesForMeshRegion = reader->getNeuralNetworkIndicesForMeshRegion(meshIndex, regionIndex);
232     Если (extd::contains(netIndicesForMeshRegion, neuralNetIndex))
233       Возвращает maskIndex
237 Возвращает static_cast<std::uint32_t>(-1)
```

<a id="sym-90397"></a>

## rl4::ml::cpu::MLPOperationSetBuilder::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorFactory.cpp, строка 295 · function

```
OperationSetData rl4::ml::cpu::MLPOperationSetBuilder::operator ()(const dna::Reader * reader,std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,Vector<Matrix<std::uint16_t>> & bufferSizes,Vector<Matrix<std::uint16_t>> & outputCounts,MemoryResource * memRes)
```

AST · строки 295–395

```
301 Объявляет — OperationSetData data{memRes};
302 Записывает в data.type значение OperationSetType::MLP
304 Объявляет — static constexpr std::uint32_t kNoMask = static_cast<std::uint32_t>(-1);
309 Объявляет — auto pushPlaceholder = [&data, memRes]() { MLPOperationData placeholder{memRes}; placeholder.neuralNet.maskIndex = kNoMask; data.mlpOps.push_back(std::move(placeholder)); };
315 Объявляет — const auto mlOperationCount = reader->getMLOperationCount(mlTypeIndex, mlOperationSetIndex);
316 Цикл — for (std::uint16_t opIdx = {}; opIdx < mlOperationCount; ++opIdx)
317   Объявляет — const auto operationType = reader->getMLOperationType(mlTypeIndex, mlOperationSetIndex, opIdx);
318   Если (operationType != dna::MachineLearnedBehaviorOperationType::MLP)
319     Вызывает pushPlaceholder()
320     Переходит к следующей итерации — continue;
323   Объявляет — const auto params = reader->getMLOperationParameters(mlTypeIndex, mlOperationSetIndex, opIdx);
324   Объявляет — const auto neuralNetIndex = static_cast<std::uint16_t>(params[0]);
325   Объявляет — const auto layerCount = reader->getNeuralNetworkLayerCount(neuralNetIndex);
326   Если (layerCount == 0u)
327     Вызывает pushPlaceholder()
328     Переходит к следующей итерации — continue;
331   Объявляет — MLPOperationData entry{memRes};
334   Объявляет — const auto depSetIndices = reader->getMLOperationDependencyOperationSetIndices(mlTypeIndex, mlOperationSetIndex, opIdx);
336   Объявляет — const auto depOpIndices = reader->getMLOperationDependencyOperationIndices(mlTypeIndex, mlOperationSetIndex, opIdx);
337   Вызывает entry.inputDeps.resize(depSetIndices.size())
338   Цикл — for (std::size_t di = {}; di < depSetIndices.size(); ++di)
339     Записывает в entry.inputDeps[di] значение {depSetIndices[di], depOpIndices[di]}
342   Записывает в entry.inputControlIndices значение getOperationInputIndices(reader, mlTypeIndex, mlOperationSetIndex, opIdx, memRes)
343   Записывает в entry.outputControlIndices значение getOperationOutputIndices(reader, mlTypeIndex, mlOperationSetIndex, opIdx, memRes)
345   Вызывает createNeuralNet<T, TF256, TF128>(entry.neuralNet, reader, params, memRes)
347   Объявляет — const auto outputCount = static_cast<std::uint16_t>(entry.neuralNet.layers.back().weights.original.rows);
351   Объявляет — const auto& lastRows = entry.neuralNet.layers.back().weights.rows;
352   Вызывает entry.outputCountsPerLOD.resize(lastRows.size())
353   Если (entry.outputControlIndices.empty())
357     Вызывает std::fill(entry.outputCountsPerLOD.begin(), entry.outputCountsPerLOD.end(), outputCount)
358   Иначе
359     Цикл — for (std::size_t li = {}; li < lastRows.size(); ++li)
360       Записывает в entry.outputCountsPerLOD[li] значение static_cast<std::uint16_t>(lastRows[li].size)
365   Объявляет — std::uint32_t maxSize = entry.neuralNet.layers.empty() ? 0u : entry.neuralNet.layers.front().weights.padded.cols;
366   Перебор — for (const auto& layer : entry.neuralNet.layers)
367     Записывает в maxSize значение std::max(maxSize, layer.weights.padded.rows)
369   Записывает в bufferSizes[mlTypeIndex][mlOperationSetIndex][opIdx] значение static_cast<std::uint16_t>(maxSize * 2u)
370   Записывает в outputCounts[mlTypeIndex][mlOperationSetIndex][opIdx] значение outputCount
373   Вызывает entry.outputCounts.resize(entry.inputDeps.size())
374   Цикл — for (std::size_t di = {}; di < entry.inputDeps.size(); ++di)
375     Записывает в entry.outputCounts[di] значение outputCounts[mlTypeIndex][entry.inputDeps[di].opSetIdx][entry.inputDeps[di].opIdx]
378   Записывает в entry.defaultValues значение getDefaultValues(reader, entry.outputControlIndices, outputCount, memRes)
380   Вызывает data.mlpOps.push_back(std::move(entry))
383 Если (data.mlpOps.empty())
384   Возвращает data
387 Перебор — for (const auto& op : data.mlpOps)
388   Если (op.neuralNet.maskIndex != kNoMask)
389     Записывает в data.hasMasks значение true
390     Выходит из ближайшего цикла или switch — break;
394 Возвращает data
```

<a id="sym-90398"></a>

## rl4::ml::cpu::MLPOperationSetBuilder::operator ()::__anon68982fd30402

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorFactory.cpp, строка 309 · function

```
rl4::ml::cpu::MLPOperationSetBuilder::operator ()::__anon68982fd30402()
```

Лямбда AST · строки 309–313

```
309 Захват лямбды — [&data, memRes]
310 Объявляет — MLPOperationData placeholder{memRes};
311 Записывает в placeholder.neuralNet.maskIndex значение kNoMask
312 Вызывает data.mlpOps.push_back(std::move(placeholder))
```

<a id="sym-90399"></a>

## rl4::ml::cpu::WeightedSumOperationSetBuilder::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorFactory.cpp, строка 399 · function

```
OperationSetData rl4::ml::cpu::WeightedSumOperationSetBuilder::operator ()(const dna::Reader * reader,std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,Vector<Matrix<std::uint16_t>> & bufferSizes,Vector<Matrix<std::uint16_t>> & outputCounts,MemoryResource * memRes)
```

AST · строки 399–468

```
405 Объявляет — OperationSetData data{memRes};
406 Объявляет — std::uint16_t maxOutputCount = {};
408 Объявляет — const auto mlOperationCount = reader->getMLOperationCount(mlTypeIndex, mlOperationSetIndex);
409 Вызывает data.wsOps.reserve(mlOperationCount)
410 Цикл — for (std::uint16_t opIdx = {}; opIdx < mlOperationCount; ++opIdx)
411   Объявляет — const auto params = reader->getMLOperationParameters(mlTypeIndex, mlOperationSetIndex, opIdx);
412   Объявляет — const auto outputCount = static_cast<std::uint16_t>(params[0]);
413   Объявляет — const auto weightParams = params.subview(1ul, params.size() - 1ul);
414   Объявляет — const auto dependencyCount = weightParams.size();
416   Объявляет — WeightedSumOperationData entry{memRes};
417   Записывает в entry.outputCount значение outputCount
418   Вызывает entry.weights.resize(dependencyCount, 0.0f)
419   Вызывает std::memcpy(entry.weights.data(), weightParams.data(), dependencyCount * sizeof(std::uint32_t))
421   Объявляет — const auto depSetIndices = reader->getMLOperationDependencyOperationSetIndices(mlTypeIndex, mlOperationSetIndex, opIdx);
423   Объявляет — const auto depOpIndices = reader->getMLOperationDependencyOperationIndices(mlTypeIndex, mlOperationSetIndex, opIdx);
424   Вызывает entry.inputDeps.resize(depSetIndices.size())
425   Цикл — for (std::size_t di = {}; di < depSetIndices.size(); ++di)
426     Записывает в entry.inputDeps[di] значение {depSetIndices[di], depOpIndices[di]}
429   Записывает в bufferSizes[mlTypeIndex][mlOperationSetIndex][opIdx] значение outputCount
430   Записывает в outputCounts[mlTypeIndex][mlOperationSetIndex][opIdx] значение outputCount
431   Записывает в maxOutputCount значение std::max(maxOutputCount, outputCount)
433   Вызывает data.wsOps.push_back(std::move(entry))
438 Объявляет — const auto blockSize = std::min<std::size_t>(64ul, static_cast<std::size_t>(maxOutputCount) / trimd::F256::size() * trimd::F256::size());
440 Выбор ветви — switch (blockSize)
441   Ветка 8
442     Записывает в data.type значение OperationSetType::WeightedSum8
443     Выходит из ближайшего цикла или switch — break;
444   Ветка 16
445     Записывает в data.type значение OperationSetType::WeightedSum16
446     Выходит из ближайшего цикла или switch — break;
447   Ветка 24
448     Записывает в data.type значение OperationSetType::WeightedSum24
449     Выходит из ближайшего цикла или switch — break;
450   Ветка 32
451     Записывает в data.type значение OperationSetType::WeightedSum32
452     Выходит из ближайшего цикла или switch — break;
453   Ветка 40
454     Записывает в data.type значение OperationSetType::WeightedSum40
455     Выходит из ближайшего цикла или switch — break;
456   Ветка 48
457     Записывает в data.type значение OperationSetType::WeightedSum48
458     Выходит из ближайшего цикла или switch — break;
459   Ветка 56
460     Записывает в data.type значение OperationSetType::WeightedSum56
461     Выходит из ближайшего цикла или switch — break;
462   Ветка default
463     Записывает в data.type значение OperationSetType::WeightedSum64
464     Выходит из ближайшего цикла или switch — break;
467 Возвращает data
```

<a id="sym-90400"></a>

## rl4::ml::cpu::Factory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorFactory.cpp, строка 471 · function

```
MachineLearnedBehaviorEvaluator::Pointer rl4::ml::cpu::Factory::create(const Configuration & config,RigMetadata * meta,const dna::Reader * reader,MemoryResource * memRes)
```

AST · строки 471–620

```
475 Вызывает RL_UNUSED(meta)
476 Объявляет — Matrix<LODSpec<std::uint16_t>> lods{memRes};
477 Объявляет — Matrix<OperationSet::Pointer> mlOperations{memRes};
478 Объявляет — Vector<Matrix<std::uint16_t>> bufferSizes{memRes};
479 Объявляет — Vector<Matrix<std::uint16_t>> outputCounts{memRes};
480 Объявляет — auto instanceFactory = [](const Vector<Matrix<std::uint16_t>>& bufferSizes_, std::uint32_t meshRegionCount, MemoryResource* instanceMemRes) { using OutputInstancePointer = UniqueInstance<OutputInstance, MachineLearnedBehaviorOutputInstance>; return OutputInstancePointer::with(instanceMemRes).create(bufferSizes_, meshRegionCount, instanceMemRes); };
485 Объявляет — auto evalFactory = UniqueInstance<Evaluator, MachineLearnedBehaviorEvaluator>::with(memRes);
487 Если (reader == nullptr)
488   Возвращает evalFactory.create(config, std::move(lods), std::move(mlOperations), std::move(bufferSizes), 0u, instanceFactory)
491 Объявляет — const auto mlTypeCount = reader->getMLTypeCount();
492 Вызывает lods.resize(mlTypeCount)
493 Вызывает mlOperations.resize(mlTypeCount)
494 Вызывает bufferSizes.resize(mlTypeCount)
495 Вызывает outputCounts.resize(mlTypeCount)
497 Объявляет — RuntimeTemplateInstantiator instantiator{&config};
498 Операция — using BasePointer = UniqueInstance<OperationSet>::PointerType;
500 Цикл — for (std::uint16_t mlTypeIndex = {}; mlTypeIndex < mlTypeCount; ++mlTypeIndex)
501   Записывает в lods[mlTypeIndex] значение populateMLLODs(reader, mlTypeIndex, memRes)
502   Объявляет — const auto mlOperationSetCount = reader->getMLOperationSetCount(mlTypeIndex);
504   Вызывает bufferSizes[mlTypeIndex].resize(mlOperationSetCount)
505   Вызывает outputCounts[mlTypeIndex].resize(mlOperationSetCount)
508   Объявляет — Vector<OperationSetData> mlTypeOpSets{memRes};
509   Вызывает mlTypeOpSets.reserve(mlOperationSetCount)
511   Цикл — for (std::uint16_t mlOperationSetIndex = {}; mlOperationSetIndex < mlOperationSetCount; ++mlOperationSetIndex)
512     Объявляет — const auto mlOperationCount = lods[mlTypeIndex][mlOperationSetIndex].count;
513     Вызывает bufferSizes[mlTypeIndex][mlOperationSetIndex].resize(mlOperationCount)
514     Вызывает outputCounts[mlTypeIndex][mlOperationSetIndex].resize(mlOperationCount)
516     Если (mlOperationCount == 0u)
517       Вызывает mlTypeOpSets.push_back(OperationSetData{memRes})
518       Переходит к следующей итерации — continue;
522     Объявляет — dna::MachineLearnedBehaviorOperationType firstOpType = {};
523     Объявляет — bool found = false;
524     Цикл — for (std::uint16_t opIdx = {}; opIdx < mlOperationCount && !found; ++opIdx)
525       Объявляет — const auto mlOpType = reader->getMLOperationType(mlTypeIndex, mlOperationSetIndex, opIdx);
526       Если (mlOpType == dna::MachineLearnedBehaviorOperationType::MLP || mlOpType == dna::MachineLearnedBehaviorOperationType::WeightedSum)
528         Записывает в firstOpType значение mlOpType
529         Записывает в found значение true
532     Если (!found)
533       Вызывает mlTypeOpSets.push_back(OperationSetData{memRes})
534       Переходит к следующей итерации — continue;
537     Если (firstOpType == dna::MachineLearnedBehaviorOperationType::MLP)
538       Вызывает mlTypeOpSets.push_back(instantiator.invoke<MLPOperationSetBuilder, OperationSetData>(reader, mlTypeIndex, mlOperationSetIndex, bufferSizes, outputCounts, memRes))
544     Иначе
545       Вызывает mlTypeOpSets.push_back(WeightedSumOperationSetBuilder()(reader, mlTypeIndex, mlOperationSetIndex, bufferSizes, outputCounts, memRes))
556   Цикл — for (std::uint16_t opSetIdx = {}; opSetIdx < mlOperationSetCount; ++opSetIdx)
557     Перебор — for (const auto& ws : mlTypeOpSets[opSetIdx].wsOps)
558       Перебор — for (const auto& dep : ws.inputDeps)
559         Вызывает assert(dep.opSetIdx < outputCounts[mlTypeIndex].size())
560         Вызывает assert(dep.opIdx < outputCounts[mlTypeIndex][dep.opSetIdx].size())
561         Объявляет — const auto depWidth = outputCounts[mlTypeIndex][dep.opSetIdx][dep.opIdx];
562         Если (ws.outputCount <= depWidth)
563           Переходит к следующей итерации — continue;
565         Объявляет — auto& depBufferSize = bufferSizes[mlTypeIndex][dep.opSetIdx][dep.opIdx];
566         Записывает в depBufferSize значение std::max(depBufferSize, static_cast<std::uint16_t>((ws.outputCount + 1u) & ~1u))
567         Объявляет — auto& depSetData = mlTypeOpSets[dep.opSetIdx];
568         Если ((depSetData.type == OperationSetType::MLP) && (dep.opIdx < depSetData.mlpOps.size()) && !depSetData.mlpOps[dep.opIdx].neuralNet.layers.empty() && depSetData.mlpOps[dep.opIdx].outputControlIndices.empty())
571           Объявляет — auto& tailZeroCount = depSetData.mlpOps[dep.opIdx].tailZeroCount;
572           Записывает в tailZeroCount значение std::max(tailZeroCount, static_cast<std::uint16_t>(ws.outputCount - depWidth))
579   Объявляет — Vector<std::uint16_t> deletedOperationSets{memRes};
580   Если (mlOperationSetCount > 0u)
581     Цикл — for (std::uint16_t opSetIdx = mlOperationSetCount; opSetIdx-- > 0u;)
582       Если (mlTypeOpSets[opSetIdx].empty())
583         Вызывает mlTypeOpSets.erase(extd::advanced(mlTypeOpSets.begin(), opSetIdx))
584         Вызывает bufferSizes[mlTypeIndex].erase(extd::advanced(bufferSizes[mlTypeIndex].begin(), opSetIdx))
585         Вызывает outputCounts[mlTypeIndex].erase(extd::advanced(outputCounts[mlTypeIndex].begin(), opSetIdx))
586         Вызывает lods[mlTypeIndex].erase(extd::advanced(lods[mlTypeIndex].begin(), opSetIdx))
587         Вызывает deletedOperationSets.push_back(opSetIdx)
592   Если (!deletedOperationSets.empty())
593     Перебор — for (auto& data : mlTypeOpSets)
594       Если (data.type == OperationSetType::MLP)
595         Перебор — for (auto& op : data.mlpOps)
596           Вызывает remapSetIndices(op.inputDeps, deletedOperationSets)
598       Иначе
599         Перебор — for (auto& op : data.wsOps)
600           Вызывает remapSetIndices(op.inputDeps, deletedOperationSets)
607   Вызывает mlOperations[mlTypeIndex].reserve(mlTypeOpSets.size())
608   Перебор — for (auto& data : mlTypeOpSets)
609     Вызывает mlOperations[mlTypeIndex].push_back(instantiator.invoke<OperationSetFactory, BasePointer>(std::move(data), memRes))
613 Объявляет — std::uint32_t meshRegionCount = {};
614 Цикл — for (std::uint16_t meshIndex = {}; meshIndex < reader->getMeshCount(); ++meshIndex)
615   Обновляет meshRegionCount операцией += с reader->getMeshRegionCount(meshIndex)
618 Возвращает evalFactory .create(config, std::move(lods), std::move(mlOperations), std::move(bufferSizes), meshRegionCount, instanceFactory)
```

<a id="sym-90401"></a>

## rl4::ml::cpu::Factory::create::__anon68982fd30502

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorFactory.cpp, строка 481 · function

```
rl4::ml::cpu::Factory::create::__anon68982fd30502(const Vector<Matrix<std::uint16_t>>& bufferSizes_, std::uint32_t meshRegionCount, MemoryResource* instanceMemRes)
```

Лямбда AST · строки 481–484

```
481 Захват лямбды — []
482 Операция — using OutputInstancePointer = UniqueInstance<OutputInstance, MachineLearnedBehaviorOutputInstance>;
483 Возвращает OutputInstancePointer::with(instanceMemRes).create(bufferSizes_, meshRegionCount, instanceMemRes)
```

<a id="sym-90402"></a>

## rl4::ml::cpu::Factory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorFactory.h, строка 19 · prototype

```
MachineLearnedBehaviorEvaluator::Pointer rl4::ml::cpu::Factory::create(const Configuration & config,RigMetadata * meta,const dna::Reader * reader,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90400)

<a id="sym-90403"></a>

## rl4::ml::cpu::OutputInstance::OutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorOutputInstance.cpp, строка 16 · function

```
rl4::ml::cpu::OutputInstance::OutputInstance(const Vector<Matrix<std::uint16_t>> & bufferSizes,std::uint32_t meshRegionCount,MemoryResource * memRes)
```

AST · строки 16–74

```
18 Инициализирует — : workBuffer{memRes}, workBufferPtrs{memRes}, workBufferHalfSizes{memRes}, workBufferOffsetsPerOperationSet{memRes}, maskBuffer{memRes}
33 Объявляет — std::uint32_t totalSize = {};
34 Объявляет — const auto mlTypeCount = bufferSizes.size();
35 Цикл — for (std::size_t typeIdx = {}; typeIdx < mlTypeCount; ++typeIdx)
36   Цикл — for (std::size_t opSetIdx = {}; opSetIdx < bufferSizes[typeIdx].size(); ++opSetIdx)
37     Цикл — for (std::size_t opIdx = {}; opIdx < bufferSizes[typeIdx][opSetIdx].size(); ++opIdx)
38       Обновляет totalSize операцией += с bufferSizes[typeIdx][opSetIdx][opIdx]
43 Вызывает workBuffer.resize(totalSize, 0.0f)
44 Вызывает maskBuffer.resize(meshRegionCount, 1.0f)
46 Вызывает workBufferPtrs.resize(mlTypeCount)
47 Вызывает workBufferHalfSizes.resize(mlTypeCount)
48 Вызывает workBufferOffsetsPerOperationSet.resize(mlTypeCount)
49 Объявляет — float* cursor = workBuffer.data();
50 Цикл — for (std::size_t typeIdx = {}; typeIdx < mlTypeCount; ++typeIdx)
51   Объявляет — const auto mlSetCount = bufferSizes[typeIdx].size();
53   Вызывает workBufferOffsetsPerOperationSet[typeIdx].resize(mlSetCount + 1u)
54   Записывает в workBufferOffsetsPerOperationSet[typeIdx][0] значение 0u
55   Цикл — for (std::size_t opSetIdx = {}; opSetIdx < mlSetCount; ++opSetIdx)
56     Записывает в workBufferOffsetsPerOperationSet[typeIdx][opSetIdx + 1u] значение static_cast<std::uint16_t>( workBufferOffsetsPerOperationSet[typeIdx][opSetIdx] + bufferSizes[typeIdx][opSetIdx].size())
59   Объявляет — const auto totalOps = workBufferOffsetsPerOperationSet[typeIdx][mlSetCount];
60   Вызывает workBufferPtrs[typeIdx].resize(totalOps)
61   Вызывает workBufferHalfSizes[typeIdx].resize(totalOps)
63   Цикл — for (std::size_t opSetIdx = {}; opSetIdx < mlSetCount; ++opSetIdx)
64     Объявляет — const auto opCount = bufferSizes[typeIdx][opSetIdx].size();
65     Цикл — for (std::size_t opIdx = {}; opIdx < opCount; ++opIdx)
66       Объявляет — const auto size = bufferSizes[typeIdx][opSetIdx][opIdx];
67       Объявляет — const auto flatIdx = workBufferOffsetsPerOperationSet[typeIdx][opSetIdx] + opIdx;
68       Записывает в workBufferPtrs[typeIdx][flatIdx] значение cursor
69       Записывает в workBufferHalfSizes[typeIdx][flatIdx] значение static_cast<std::uint16_t>(size / 2u)
70       Обновляет cursor операцией += с size
```

<a id="sym-90404"></a>

## rl4::ml::cpu::OutputInstance::getOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorOutputInstance.cpp, строка 76 · function

```
ArrayView<float> rl4::ml::cpu::OutputInstance::getOutputBuffer(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex)
```

AST · строки 76–85

```
79 Вызывает assert(mlTypeIndex < workBufferOffsetsPerOperationSet.size())
80 Вызывает assert(mlOperationSetIndex + 1u < workBufferOffsetsPerOperationSet[mlTypeIndex].size())
81 Объявляет — const auto flatIdx = static_cast<std::size_t>(workBufferOffsetsPerOperationSet[mlTypeIndex][mlOperationSetIndex]) + mlOperationIndex;
83 Возвращает ArrayView<float>{workBufferPtrs[mlTypeIndex][flatIdx], static_cast<std::size_t>(workBufferHalfSizes[mlTypeIndex][flatIdx]) * 2u}
```

<a id="sym-90405"></a>

## rl4::ml::cpu::OutputInstance::getMaskBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorOutputInstance.cpp, строка 87 · function

```
ArrayView<float> rl4::ml::cpu::OutputInstance::getMaskBuffer()
```

AST · строки 87–89

```
88 Возвращает maskBuffer
```

<a id="sym-90406"></a>

## rl4::ml::cpu::OutputInstance::getMaskBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorOutputInstance.cpp, строка 91 · function

```
ConstArrayView<float> rl4::ml::cpu::OutputInstance::getMaskBuffer() const
```

AST · строки 91–93

```
92 Возвращает maskBuffer
```

<a id="sym-90407"></a>

## rl4::ml::cpu::OutputInstance::getMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorOutputInstance.cpp, строка 95 · function

```
std::uint16_t rl4::ml::cpu::OutputInstance::getMLOperationSetCount(std::uint16_t mlTypeIndex) const
```

AST · строки 95–99

```
96 Вызывает assert(mlTypeIndex < workBufferOffsetsPerOperationSet.size())
98 Возвращает static_cast<std::uint16_t>(workBufferOffsetsPerOperationSet[mlTypeIndex].size() - 1u)
```

<a id="sym-90408"></a>

## rl4::ml::cpu::OutputInstance::getMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorOutputInstance.cpp, строка 101 · function

```
std::uint16_t rl4::ml::cpu::OutputInstance::getMLOperationCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

AST · строки 101–106

```
102 Вызывает assert(mlTypeIndex < workBufferOffsetsPerOperationSet.size())
103 Вызывает assert(mlOperationSetIndex + 1u < workBufferOffsetsPerOperationSet[mlTypeIndex].size())
104 Возвращает static_cast<std::uint16_t>(workBufferOffsetsPerOperationSet[mlTypeIndex][mlOperationSetIndex + 1u] - workBufferOffsetsPerOperationSet[mlTypeIndex][mlOperationSetIndex])
```

<a id="sym-90409"></a>

## rl4::ml::cpu::OutputInstance::OutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorOutputInstance.h, строка 28 · prototype

```
rl4::ml::cpu::OutputInstance::OutputInstance(const Vector<Matrix<std::uint16_t>> & bufferSizes,std::uint32_t meshRegionCount,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90403)

<a id="sym-90410"></a>

## rl4::ml::cpu::OutputInstance::getMaskBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorOutputInstance.h, строка 29 · prototype

```
ArrayView<float> rl4::ml::cpu::OutputInstance::getMaskBuffer()
```

[Разбор связанной реализации](symbols-0091.md#sym-90405)

<a id="sym-90411"></a>

## rl4::ml::cpu::OutputInstance::getMaskBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorOutputInstance.h, строка 30 · prototype

```
ConstArrayView<float> rl4::ml::cpu::OutputInstance::getMaskBuffer() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90406)

<a id="sym-90412"></a>

## rl4::ml::cpu::OutputInstance::getOutputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorOutputInstance.h, строка 31 · prototype

```
ArrayView<float> rl4::ml::cpu::OutputInstance::getOutputBuffer(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex)
```

[Разбор связанной реализации](symbols-0091.md#sym-90404)

<a id="sym-90413"></a>

## rl4::ml::cpu::OutputInstance::getWorkBufferPtrs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorOutputInstance.h, строка 35 · function

```
ConstArrayView<float * > rl4::ml::cpu::OutputInstance::getWorkBufferPtrs(std::uint16_t mlTypeIndex) const
```

Возвращает результат индексирования workBufferPtrs значением mlTypeIndex. Проверка допустимости индекса внутри оператора [] зависит от типа workBufferPtrs.

AST · строки 35–37

```
36 Возвращает workBufferPtrs[mlTypeIndex]
```

<a id="sym-90414"></a>

## rl4::ml::cpu::OutputInstance::getWorkBufferHalfSizes

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorOutputInstance.h, строка 38 · function

```
ConstArrayView<std::uint16_t> rl4::ml::cpu::OutputInstance::getWorkBufferHalfSizes(std::uint16_t mlTypeIndex) const
```

Возвращает результат индексирования workBufferHalfSizes значением mlTypeIndex. Проверка допустимости индекса внутри оператора [] зависит от типа workBufferHalfSizes.

AST · строки 38–40

```
39 Возвращает workBufferHalfSizes[mlTypeIndex]
```

<a id="sym-90415"></a>

## rl4::ml::cpu::OutputInstance::getWorkBufferOffsetsPerOperationSet

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorOutputInstance.h, строка 42 · function

```
ConstArrayView<std::uint16_t> rl4::ml::cpu::OutputInstance::getWorkBufferOffsetsPerOperationSet(std::uint16_t mlTypeIndex) const
```

Возвращает результат индексирования workBufferOffsetsPerOperationSet значением mlTypeIndex. Проверка допустимости индекса внутри оператора [] зависит от типа workBufferOffsetsPerOperationSet.

AST · строки 42–44

```
43 Возвращает workBufferOffsetsPerOperationSet[mlTypeIndex]
```

<a id="sym-90416"></a>

## rl4::ml::cpu::OutputInstance::getMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorOutputInstance.h, строка 46 · prototype

```
std::uint16_t rl4::ml::cpu::OutputInstance::getMLOperationSetCount(std::uint16_t mlTypeIndex) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90407)

<a id="sym-90417"></a>

## rl4::ml::cpu::OutputInstance::getMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/CPUMachineLearnedBehaviorOutputInstance.h, строка 47 · prototype

```
std::uint16_t rl4::ml::cpu::OutputInstance::getMLOperationCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90408)

<a id="sym-90418"></a>

## rl4::ml::cpu::MatrixLayout::MatrixLayout

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/NeuralNet.h, строка 24 · function

```
rl4::ml::cpu::MatrixLayout::MatrixLayout(MemoryResource * memRes)
```

AST · строки 24–29

```
24 Инициализирует — : original{}, padded{}, rows{memRes}, cols{}
28 Пустое тело функции.
```

<a id="sym-90419"></a>

## rl4::ml::cpu::MatrixLayout::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/NeuralNet.h, строка 32 · function

```
void rl4::ml::cpu::MatrixLayout::serialize(Archive & archive)
```

Передаёт управление archive с аргументами original, padded, rows, cols. Сам вызов записан как отдельная инструкция.

AST · строки 32–34

```
33 Вызывает archive(original, padded, rows, cols)
```

<a id="sym-90420"></a>

## rl4::ml::cpu::NeuralNetLayer::NeuralNetLayer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/NeuralNet.h, строка 44 · function

```
rl4::ml::cpu::NeuralNetLayer::NeuralNetLayer(MemoryResource * memRes)
```

AST · строки 44–50

```
44 Инициализирует — : weights{memRes}, activationFunctionParameters{memRes}, activationFunction{}, weightOffset{}, biasOffset{}
49 Пустое тело функции.
```

<a id="sym-90421"></a>

## rl4::ml::cpu::NeuralNetLayer::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/NeuralNet.h, строка 53 · function

```
void rl4::ml::cpu::NeuralNetLayer::serialize(Archive & archive)
```

Передаёт управление archive с аргументами weights, activationFunctionParameters, activationFunction, weightOffset, biasOffset. Сам вызов записан как отдельная инструкция.

AST · строки 53–55

```
54 Вызывает archive(weights, activationFunctionParameters, activationFunction, weightOffset, biasOffset)
```

<a id="sym-90422"></a>

## rl4::ml::cpu::NeuralNet::NeuralNet

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/NeuralNet.h, строка 63 · function

```
rl4::ml::cpu::NeuralNet::NeuralNet(MemoryResource * memRes)
```

AST · строки 63–67

```
63 Инициализирует — : layers{memRes}, maskIndex{}, flatData{memRes}
66 Пустое тело функции.
```

<a id="sym-90423"></a>

## rl4::ml::cpu::NeuralNet::NeuralNet

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/NeuralNet.h, строка 69 · function

```
rl4::ml::cpu::NeuralNet::NeuralNet(Vector<NeuralNetLayer> && layers_,std::uint32_t maskIndex_,FloatArray && flatData_)
```

AST · строки 69–73

```
69 Инициализирует — : layers{std::move(layers_)}, maskIndex{maskIndex_}, flatData{std::move(flatData_)}
72 Пустое тело функции.
```

<a id="sym-90424"></a>

## rl4::ml::cpu::NeuralNet::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/NeuralNet.h, строка 76 · function

```
void rl4::ml::cpu::NeuralNet::serialize(Archive & archive)
```

Передаёт управление archive с аргументами layers, maskIndex, flatData. Сам вызов записан как отдельная инструкция.

AST · строки 76–78

```
77 Вызывает archive(layers, maskIndex, flatData)
```

<a id="sym-90425"></a>

## rl4::ml::cpu::OperationSet::~OperationSet

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.cpp, строка 11 · prototype

```
rl4::ml::cpu::OperationSet::~OperationSet()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90426"></a>

## rl4::ml::cpu::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 47 · function

```
void rl4::ml::cpu::load(Archive & archive,OperationSetType & value)
```

AST · строки 47–51

```
48 Объявляет — std::uint16_t tmp = {};
49 Вызывает archive(tmp)
50 Записывает в value значение static_cast<OperationSetType>(tmp)
```

<a id="sym-90427"></a>

## rl4::ml::cpu::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 54 · function

```
void rl4::ml::cpu::save(Archive & archive,OperationSetType & value)
```

AST · строки 54–56

```
55 Вызывает archive(static_cast<std::uint16_t>(value))
```

<a id="sym-90428"></a>

## rl4::ml::cpu::OperationSet::~OperationSet

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 61 · prototype

```
rl4::ml::cpu::OperationSet::~OperationSet()
```

[Разбор связанной реализации](symbols-0091.md#sym-90425)

<a id="sym-90429"></a>

## rl4::ml::cpu::OperationSet::execute

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 63 · prototype

```
void rl4::ml::cpu::OperationSet::execute(ConstArrayView<std::uint16_t> activeOpIndices,std::uint16_t lod,ConstArrayView<float> masks,ArrayView<float> inputBuffer,std::size_t opSetWorkBufferOffset,ConstArrayView<float * > workBufferPtrs,ConstArrayView<std::uint16_t> workBufferHalfSizes,ConstArrayView<std::uint16_t> workBufferOffsetsPerOperationSet) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90430"></a>

## rl4::ml::cpu::OperationSet::getType

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 72 · prototype

```
OperationSetType rl4::ml::cpu::OperationSet::getType() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90431"></a>

## rl4::ml::cpu::OperationSet::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 74 · prototype

```
void rl4::ml::cpu::OperationSet::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90432"></a>

## rl4::ml::cpu::OperationSet::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 75 · prototype

```
void rl4::ml::cpu::OperationSet::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90433"></a>

## rl4::ml::cpu::Dependency::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 83 · function

```
void rl4::ml::cpu::Dependency::serialize(Archive & archive)
```

Передаёт управление archive с аргументами opSetIdx, opIdx. Сам вызов записан как отдельная инструкция.

AST · строки 83–85

```
84 Вызывает archive(opSetIdx, opIdx)
```

<a id="sym-90434"></a>

## rl4::ml::cpu::MLPOperationData::MLPOperationData

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 99 · function

```
rl4::ml::cpu::MLPOperationData::MLPOperationData(MemoryResource * memRes)
```

AST · строки 99–108

```
99 Инициализирует — : neuralNet{memRes}, inputDeps{memRes}, inputControlIndices{memRes}, outputControlIndices{memRes}, outputCounts{memRes}, outputCountsPerLOD{memRes}, defaultValues{memRes}, tailZeroCount{}
107 Пустое тело функции.
```

<a id="sym-90435"></a>

## rl4::ml::cpu::WeightedSumOperationData::WeightedSumOperationData

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 116 · function

```
rl4::ml::cpu::WeightedSumOperationData::WeightedSumOperationData(MemoryResource * memRes)
```

AST · строки 116–120

```
116 Инициализирует — : inputDeps{memRes}, weights{memRes}, outputCount{}
119 Пустое тело функции.
```

<a id="sym-90436"></a>

## rl4::ml::cpu::OperationSetData::OperationSetData

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 129 · function

```
rl4::ml::cpu::OperationSetData::OperationSetData(MemoryResource * memRes)
```

AST · строки 129–134

```
129 Инициализирует — : type{}, wsOps{memRes}, mlpOps{memRes}, hasMasks{false}
133 Пустое тело функции.
```

<a id="sym-90437"></a>

## rl4::ml::cpu::OperationSetData::empty

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 136 · function

```
bool rl4::ml::cpu::OperationSetData::empty() const
```

AST · строки 136–140

```
138 Возвращает wsOps.empty() && std::all_of(mlpOps.begin(), mlpOps.end(), [](const MLPOperationData& op) { return op.neuralNet.layers.empty(); })
```

<a id="sym-90438"></a>

## rl4::ml::cpu::OperationSetData::empty::__anondc83d2290102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 139 · function

```
rl4::ml::cpu::OperationSetData::empty::__anondc83d2290102(const MLPOperationData& op)
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — []
139 Возвращает op.neuralNet.layers.empty()
```

<a id="sym-90439"></a>

## rl4::ml::cpu::MLPOperationSet::MLPOperationSet

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 149 · function

```
rl4::ml::cpu::MLPOperationSet::MLPOperationSet(MemoryResource * memRes)
```

AST · строки 149–153

```
149 Инициализирует — : ops{memRes}, cachedLayerDataPtrs{memRes}, hasMasks{false}
152 Пустое тело функции.
```

<a id="sym-90440"></a>

## rl4::ml::cpu::MLPOperationSet::MLPOperationSet

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 155 · function

```
rl4::ml::cpu::MLPOperationSet::MLPOperationSet(Vector<MLPOperationData> && ops_,bool hasMasks_,MemoryResource * memRes)
```

AST · строки 155–163

```
155 Инициализирует — : ops{std::move(ops_)}, cachedLayerDataPtrs{memRes}, hasMasks{hasMasks_}
159 Вызывает cachedLayerDataPtrs.reserve(ops.size())
160 Перебор — for (const auto& op : ops)
161   Вызывает cachedLayerDataPtrs.push_back(op.neuralNet.flatData.template data<T>())
```

<a id="sym-90441"></a>

## rl4::ml::cpu::MLPOperationSet::execute

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 165 · function

```
void rl4::ml::cpu::MLPOperationSet::execute(ConstArrayView<std::uint16_t> activeOpIndices,std::uint16_t lod,ConstArrayView<float> masks,ArrayView<float> inputBuffer,std::size_t opSetWorkBufferOffset,ConstArrayView<float * > workBufferPtrs,ConstArrayView<std::uint16_t> workBufferHalfSizes,ConstArrayView<std::uint16_t> workBufferOffsetsPerOperationSet) const
```

AST · строки 165–318

```
178 Объявляет — float* pInput = inputBuffer.data();
179 Цикл — for (std::size_t k = {}; k < activeOpIndices.size(); ++k)
180   Объявляет — const auto opIdx = activeOpIndices[k];
181   Объявляет — const auto& op = ops[opIdx];
184   Если (k + 1u < activeOpIndices.size())
185     Вызывает TF256::prefetchT0(cachedLayerDataPtrs[activeOpIndices[k + 1u]])
188   Если (op.neuralNet.layers.empty())
189     Переходит к следующей итерации — continue;
192   Объявляет — float* pBuf = workBufferPtrs[opSetWorkBufferOffset + opIdx];
193   Объявляет — float weight = 1.0f;
194   Если (hasMasks)
195     Объявляет — static constexpr std::uint32_t kNoMask = static_cast<std::uint32_t>(-1);
196     Записывает в weight значение (op.neuralNet.maskIndex != kNoMask) ? masks[op.neuralNet.maskIndex] : 1.0f
197     Если (weight == 0.0f)
198       Если (op.outputControlIndices.empty())
199         Вызывает std::memcpy(pBuf, op.defaultValues.data(), op.defaultValues.size() * sizeof(float))
200       Иначе
201         Объявляет — const auto* outIndices = op.outputControlIndices.data();
202         Объявляет — const auto outputCount = static_cast<std::size_t>(op.outputCountsPerLOD[lod]);
203         Объявляет — const auto limit = std::min(outputCount, op.outputControlIndices.size());
204         Цикл — for (std::size_t i = {}; i < limit; ++i)
205           Записывает в pInput[outIndices[i]] значение op.defaultValues[i]
208       Переходит к следующей итерации — continue;
213   Если (!op.inputControlIndices.empty())
214     Объявляет — const auto count = op.inputControlIndices.size();
215     Объявляет — const auto* inIndices = op.inputControlIndices.data();
216     Цикл — for (std::size_t i = {}; i < count; ++i)
217       Записывает в pBuf[i] значение pInput[inIndices[i]]
219   Иначе
221     Цикл — for (std::size_t i = {}, offset = {}; i < op.inputDeps.size(); ++i)
222       Объявляет — const auto dep = op.inputDeps[i];
223       Объявляет — const float* depData = workBufferPtrs[static_cast<std::size_t>(workBufferOffsetsPerOperationSet[dep.opSetIdx]) + dep.opIdx];
225       Объявляет — const auto count = op.outputCounts[i];
226       Вызывает std::memcpy(pBuf + offset, depData, count * sizeof(float))
227       Обновляет offset операцией += с count
232   Объявляет — const auto halfSize = static_cast<std::size_t>(workBufferHalfSizes[opSetWorkBufferOffset + opIdx]);
233   Объявляет — auto buf1 = ArrayView<float>{pBuf, halfSize};
234   Объявляет — auto buf2 = ArrayView<float>{pBuf + halfSize, halfSize};
235   Объявляет — const T* flatPtr = op.neuralNet.flatData.template data<T>();
236   Перебор — for (const auto& layer : op.neuralNet.layers)
237     Объявляет — const T* weights = flatPtr + layer.weightOffset;
238     Объявляет — const T* biases = flatPtr + layer.biasOffset;
239     Объявляет — const float* activationParams = layer.activationFunctionParameters.data();
240     Выбор ветви — switch (layer.activationFunction)
241       Ветка dna::ActivationFunction::linear
242         Вызывает calculateBlock4<T, TF256, TF128, LinearActivationFunction>(weights, biases, activationParams, layer.weights.cols, layer.weights.rows[lod], buf1, buf2)
249         Выходит из ближайшего цикла или switch — break;
250       Ветка dna::ActivationFunction::relu
251         Вызывает calculateBlock4<T, TF256, TF128, ReLUActivationFunction>(weights, biases, activationParams, layer.weights.cols, layer.weights.rows[lod], buf1, buf2)
258         Выходит из ближайшего цикла или switch — break;
259       Ветка dna::ActivationFunction::leakyrelu
260         Вызывает calculateBlock4<T, TF256, TF128, LeakyReLUActivationFunction>(weights, biases, activationParams, layer.weights.cols, layer.weights.rows[lod], buf1, buf2)
267         Выходит из ближайшего цикла или switch — break;
268       Ветка dna::ActivationFunction::tanh
269         Вызывает calculateBlock4<T, TF256, TF128, TanHActivationFunction>(weights, biases, activationParams, layer.weights.cols, layer.weights.rows[lod], buf1, buf2)
276         Выходит из ближайшего цикла или switch — break;
277       Ветка dna::ActivationFunction::sigmoid
278         Вызывает calculateBlock4<T, TF256, TF128, SigmoidActivationFunction>(weights, biases, activationParams, layer.weights.cols, layer.weights.rows[lod], buf1, buf2)
285         Выходит из ближайшего цикла или switch — break;
287     Вызывает std::swap(buf1, buf2)
289   Объявляет — const float* result = buf1.data();
293   Объявляет — const auto outputCount = static_cast<std::uint32_t>(op.outputCountsPerLOD[lod]);
294   Если (!op.outputControlIndices.empty())
295     Объявляет — const auto outIndicesCount = static_cast<std::uint32_t>(op.outputControlIndices.size());
296     Объявляет — const auto limit = std::min(outputCount, outIndicesCount);
297     Объявляет — const auto* outIndices = op.outputControlIndices.data();
298     Цикл — for (std::uint32_t i = {}; i < limit; ++i)
299       Записывает в pInput[outIndices[i]] значение result[i] * weight
301   Иначе
301     Если (weight != 1.0f)
304       Цикл — for (std::size_t i = {}; i < outputCount; ++i)
305         Записывает в pBuf[i] значение result[i] * weight
307     Иначе
307       Если (result != pBuf)
311         Вызывает std::memcpy(pBuf, result, outputCount * sizeof(float))
313   Если (op.tailZeroCount != 0u)
315     Вызывает std::memset(pBuf + outputCount, 0, static_cast<std::size_t>(op.tailZeroCount) * sizeof(float))
```

<a id="sym-90442"></a>

## rl4::ml::cpu::MLPOperationSet::getType

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 320 · function

```
OperationSetType rl4::ml::cpu::MLPOperationSet::getType() const
```

AST · строки 320–322

```
321 Возвращает OperationSetType::MLP
```

<a id="sym-90443"></a>

## rl4::ml::cpu::MLPOperationSet::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 324 · function

```
void rl4::ml::cpu::MLPOperationSet::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

AST · строки 324–361

```
325 Объявляет — std::uint32_t count = {};
326 Вызывает archive(count)
327 Объявляет — auto memRes = ops.get_allocator().getMemoryResource();
328 Вызывает ops.reserve(count)
329 Записывает в hasMasks значение false
330 Цикл — for (std::uint32_t i = {}; i < count; ++i)
331   Объявляет — MLPOperationData entry{memRes};
332   Вызывает archive(entry.neuralNet, entry.inputDeps, entry.inputControlIndices, entry.outputControlIndices, entry.outputCounts, entry.defaultValues, entry.tailZeroCount)
339   Если (!entry.neuralNet.layers.empty())
340     Объявляет — const auto& lastRows = entry.neuralNet.layers.back().weights.rows;
341     Вызывает entry.outputCountsPerLOD.resize(lastRows.size())
344     Если (entry.outputControlIndices.empty())
345       Вызывает std::fill(entry.outputCountsPerLOD.begin(), entry.outputCountsPerLOD.end(), static_cast<std::uint16_t>(lastRows[0].size))
348     Иначе
349       Цикл — for (std::size_t li = {}; li < lastRows.size(); ++li)
350         Записывает в entry.outputCountsPerLOD[li] значение static_cast<std::uint16_t>(lastRows[li].size)
354   Объявляет — static constexpr std::uint32_t kNoMask = static_cast<std::uint32_t>(-1);
355   Если (entry.neuralNet.maskIndex != kNoMask)
356     Записывает в hasMasks значение true
358   Вызывает ops.push_back(std::move(entry))
359   Вызывает cachedLayerDataPtrs.push_back(ops.back().neuralNet.flatData.template data<T>())
```

<a id="sym-90444"></a>

## rl4::ml::cpu::MLPOperationSet::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 363 · function

```
void rl4::ml::cpu::MLPOperationSet::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

AST · строки 363–374

```
364 Вызывает archive(static_cast<std::uint32_t>(ops.size()))
365 Перебор — for (auto& op : ops)
366   Вызывает archive(op.neuralNet, op.inputDeps, op.inputControlIndices, op.outputControlIndices, op.outputCounts, op.defaultValues, op.tailZeroCount)
```

<a id="sym-90445"></a>

## rl4::ml::cpu::InvokeN::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 380 · function

```
void rl4::ml::cpu::InvokeN::operator ()(Fn func)
```

AST · строки 380–383

```
381 Вызывает func(Index)
382 Вызывает InvokeN<Count, Index + 1>()(func)
```

<a id="sym-90446"></a>

## rl4::ml::cpu::InvokeN::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 389 · function

```
void rl4::ml::cpu::InvokeN::operator ()(Fn func)
```

Передаёт управление RL_UNUSED с аргументами func. Сам вызов записан как отдельная инструкция.

AST · строки 389–391

```
390 Вызывает RL_UNUSED(func)
```

<a id="sym-90447"></a>

## rl4::ml::cpu::WeightedSumOperationSet::WeightedSumOperationSet

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 398 · function

```
rl4::ml::cpu::WeightedSumOperationSet::WeightedSumOperationSet(MemoryResource * memRes)
```

AST · строки 398–400

```
398 Инициализирует — : ops{memRes}
399 Пустое тело функции.
```

<a id="sym-90448"></a>

## rl4::ml::cpu::WeightedSumOperationSet::WeightedSumOperationSet

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 402 · function

```
rl4::ml::cpu::WeightedSumOperationSet::WeightedSumOperationSet(Vector<WeightedSumOperationData> && ops_,MemoryResource *)
```

AST · строки 402–404

```
402 Инициализирует — : ops{std::move(ops_)}
403 Пустое тело функции.
```

<a id="sym-90449"></a>

## rl4::ml::cpu::WeightedSumOperationSet::execute

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 406 · function

```
void rl4::ml::cpu::WeightedSumOperationSet::execute(ConstArrayView<std::uint16_t> activeOpIndices,std::uint16_t lod,ConstArrayView<float> masks,ArrayView<float> inputBuffer,std::size_t opSetWorkBufferOffset,ConstArrayView<float * > workBufferPtrs,ConstArrayView<std::uint16_t> workBufferHalfSizes,ConstArrayView<std::uint16_t> workBufferOffsetsPerOperationSet) const
```

AST · строки 406–464

```
419 Вызывает RL_UNUSED(lod)
420 Вызывает RL_UNUSED(masks)
421 Вызывает RL_UNUSED(inputBuffer)
422 Вызывает RL_UNUSED(workBufferHalfSizes)
424 Объявляет — constexpr std::size_t blockCount = BlockSize / TF256::size();
426 Перебор — for (const auto opIdx : activeOpIndices)
427   Объявляет — const auto& op = ops[opIdx];
428   Если (op.inputDeps.empty())
429     Переходит к следующей итерации — continue;
432   Объявляет — float* pBuf = workBufferPtrs[opSetWorkBufferOffset + opIdx];
433   Объявляет — const auto outputCount = static_cast<std::size_t>(op.outputCount);
434   Объявляет — const auto alignedCount = outputCount - (outputCount % BlockSize);
436   Цикл — for (std::size_t elem = {}; elem < alignedCount; elem += BlockSize)
437     Объявляет — TF256 sums[blockCount] = {};
438     Цикл — for (std::size_t di = {}; di < op.inputDeps.size(); ++di)
440       Объявляет — const auto depBufOffset = workBufferOffsetsPerOperationSet[op.inputDeps[di].opSetIdx];
441       Объявляет — const float* pDepBuf = workBufferPtrs[static_cast<std::size_t>(depBufOffset) + op.inputDeps[di].opIdx];
442       Объявляет — TF256 blocks[blockCount];
443       Вызывает InvokeN<blockCount>()( [&](std::size_t bi) { blocks[bi] = TF256::fromUnalignedSource(pDepBuf + elem + TF256::size() * bi); })
445       Объявляет — const TF256 weight{op.weights[di]};
446       Вызывает InvokeN<blockCount>()([&](std::size_t bi) { sums[bi] += blocks[bi] * weight; })
448     Вызывает InvokeN<blockCount>()([&](std::size_t bi) { sums[bi].unalignedStore(pBuf + elem + TF256::size() * bi); })
451   Если (alignedCount != outputCount)
452     Вызывает std::fill(pBuf + alignedCount, pBuf + outputCount, 0.0f)
453     Цикл — for (std::size_t di = {}; di < op.inputDeps.size(); ++di)
454       Объявляет — const float* pDep = workBufferPtrs[static_cast<std::size_t>(workBufferOffsetsPerOperationSet[op.inputDeps[di].opSetIdx]) + op.inputDeps[di].opIdx];
457       Объявляет — const float w = op.weights[di];
458       Цикл — for (std::size_t elem = alignedCount; elem < outputCount; ++elem)
459         Обновляет pBuf[elem] операцией += с w * pDep[elem]
```

<a id="sym-90450"></a>

## rl4::ml::cpu::WeightedSumOperationSet::execute::__anondc83d2290202

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 444 · function

```
rl4::ml::cpu::WeightedSumOperationSet::execute::__anondc83d2290202(std::size_t bi)
```

Лямбда AST · строки 444–444

```
444 Захват лямбды — [&]
444 Записывает в blocks[bi] значение TF256::fromUnalignedSource(pDepBuf + elem + TF256::size() * bi)
```

<a id="sym-90451"></a>

## rl4::ml::cpu::WeightedSumOperationSet::execute::__anondc83d2290302

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 446 · function

```
rl4::ml::cpu::WeightedSumOperationSet::execute::__anondc83d2290302(std::size_t bi)
```

Лямбда AST · строки 446–446

```
446 Захват лямбды — [&]
446 Обновляет sums[bi] операцией += с blocks[bi] * weight
```

<a id="sym-90452"></a>

## rl4::ml::cpu::WeightedSumOperationSet::execute::__anondc83d2290402

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 448 · function

```
rl4::ml::cpu::WeightedSumOperationSet::execute::__anondc83d2290402(std::size_t bi)
```

Лямбда AST · строки 448–448

```
448 Захват лямбды — [&]
448 Вызывает sums[bi].unalignedStore(pBuf + elem + TF256::size() * bi)
```

<a id="sym-90453"></a>

## rl4::ml::cpu::WeightedSumOperationSet::getType

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 466 · function

```
OperationSetType rl4::ml::cpu::WeightedSumOperationSet::getType() const
```

AST · строки 466–485

```
467 Выбор ветви — switch (BlockSize)
468   Ветка 8
469     Возвращает OperationSetType::WeightedSum8
470   Ветка 16
471     Возвращает OperationSetType::WeightedSum16
472   Ветка 24
473     Возвращает OperationSetType::WeightedSum24
474   Ветка 32
475     Возвращает OperationSetType::WeightedSum32
476   Ветка 40
477     Возвращает OperationSetType::WeightedSum40
478   Ветка 48
479     Возвращает OperationSetType::WeightedSum48
480   Ветка 56
481     Возвращает OperationSetType::WeightedSum56
482   Ветка default
483     Возвращает OperationSetType::WeightedSum64
```

<a id="sym-90454"></a>

## rl4::ml::cpu::WeightedSumOperationSet::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 487 · function

```
void rl4::ml::cpu::WeightedSumOperationSet::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

AST · строки 487–497

```
488 Объявляет — std::uint32_t count = {};
489 Вызывает archive(count)
490 Объявляет — auto memRes = ops.get_allocator().getMemoryResource();
491 Вызывает ops.reserve(count)
492 Цикл — for (std::uint32_t i = {}; i < count; ++i)
493   Объявляет — WeightedSumOperationData entry{memRes};
494   Вызывает archive(entry.inputDeps, entry.weights, entry.outputCount)
495   Вызывает ops.push_back(std::move(entry))
```

<a id="sym-90455"></a>

## rl4::ml::cpu::WeightedSumOperationSet::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 499 · function

```
void rl4::ml::cpu::WeightedSumOperationSet::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

AST · строки 499–504

```
500 Вызывает archive(static_cast<std::uint32_t>(ops.size()))
501 Перебор — for (auto& op : ops)
502   Вызывает archive(op.inputDeps, op.weights, op.outputCount)
```

<a id="sym-90456"></a>

## rl4::ml::cpu::OperationSetFactory::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/Operation.h, строка 511 · function

```
BasePointer rl4::ml::cpu::OperationSetFactory::operator ()(OperationSetData && data,MemoryResource * memRes)
```

AST · строки 511–552

```
512 Выбор ветви — switch (data.type)
513   Ветка (OperationSetType::MLP)
515     Операция — using OpSet = MLPOperationSet<T, TF256, TF128>;
516     Возвращает UniqueInstance<OpSet, OperationSet>::with(memRes).create(std::move(data.mlpOps), data.hasMasks, memRes)
518   Ветка OperationSetType::WeightedSum8
519     Операция — using OpSet = WeightedSumOperationSet<8, TF256, TF128>;
520     Возвращает UniqueInstance<OpSet, OperationSet>::with(memRes).create(std::move(data.wsOps), memRes)
522   Ветка OperationSetType::WeightedSum16
523     Операция — using OpSet = WeightedSumOperationSet<16, TF256, TF128>;
524     Возвращает UniqueInstance<OpSet, OperationSet>::with(memRes).create(std::move(data.wsOps), memRes)
526   Ветка OperationSetType::WeightedSum24
527     Операция — using OpSet = WeightedSumOperationSet<24, TF256, TF128>;
528     Возвращает UniqueInstance<OpSet, OperationSet>::with(memRes).create(std::move(data.wsOps), memRes)
530   Ветка OperationSetType::WeightedSum32
531     Операция — using OpSet = WeightedSumOperationSet<32, TF256, TF128>;
532     Возвращает UniqueInstance<OpSet, OperationSet>::with(memRes).create(std::move(data.wsOps), memRes)
534   Ветка OperationSetType::WeightedSum40
535     Операция — using OpSet = WeightedSumOperationSet<40, TF256, TF128>;
536     Возвращает UniqueInstance<OpSet, OperationSet>::with(memRes).create(std::move(data.wsOps), memRes)
538   Ветка OperationSetType::WeightedSum48
539     Операция — using OpSet = WeightedSumOperationSet<48, TF256, TF128>;
540     Возвращает UniqueInstance<OpSet, OperationSet>::with(memRes).create(std::move(data.wsOps), memRes)
542   Ветка OperationSetType::WeightedSum56
543     Операция — using OpSet = WeightedSumOperationSet<56, TF256, TF128>;
544     Возвращает UniqueInstance<OpSet, OperationSet>::with(memRes).create(std::move(data.wsOps), memRes)
546   Ветка OperationSetType::WeightedSum64
547   Ветка default
548     Операция — using OpSet = WeightedSumOperationSet<64, TF256, TF128>;
549     Возвращает UniqueInstance<OpSet, OperationSet>::with(memRes).create(std::move(data.wsOps), memRes)
```

<a id="sym-90457"></a>

## rl4::ml::cpu::processBlocks8x1

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/layers/LayerEvaluator.h, строка 17 · function

```
FORCE_INLINE void rl4::ml::cpu::processBlocks8x1(const float * inputVectorEndAlignedTo4,const float * inputVectorEnd,const T * weights,TF128 & sum1,TF128 & sum2)
```

AST · строки 17–30

```
18 Объявляет — TF128 remainder1{};
19 Объявляет — TF128 remainder2{};
20 Цикл — for (const float* inputVector = inputVectorEndAlignedTo4; inputVector < inputVectorEnd; ++inputVector, weights += TF128::size() * 2)
22   Объявляет — const TF128 input{*inputVector};
23   Объявляет — const TF128 blk1 = TF128::fromAlignedSource(weights);
24   Объявляет — const TF128 blk2 = TF128::fromAlignedSource(weights + TF128::size());
25   Обновляет remainder1 операцией += с (blk1 * input)
26   Обновляет remainder2 операцией += с (blk2 * input)
28 Обновляет sum1 операцией += с remainder1
29 Обновляет sum2 операцией += с remainder2
```

<a id="sym-90458"></a>

## rl4::ml::cpu::processBlocks8x4

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/layers/LayerEvaluator.h, строка 33 · function

```
FORCE_INLINE void rl4::ml::cpu::processBlocks8x4(const float * inputVectorStart,const float * inputVectorEndAlignedTo4,const float * inputVectorEnd,const T * weights,const T * biases,const float * activationParams,float * outbuf)
```

AST · строки 33–91

```
40 Объявляет — TF128 sum1{};
41 Объявляет — TF128 sum2{};
42 Объявляет — TF128 sum3{};
43 Объявляет — TF128 sum4{};
44 Объявляет — TF128 sum5{};
45 Объявляет — TF128 sum6{};
46 Объявляет — TF128 sum7{};
47 Объявляет — TF128 sum8{};
48 Цикл — for (const float* inputVector = inputVectorStart; inputVector < inputVectorEndAlignedTo4; inputVector += 4ul, weights += (TF128::size() * 8ul))
50   Объявляет — const TF128 input1{inputVector[0]};
51   Объявляет — const TF128 input2{inputVector[1]};
52   Объявляет — const TF128 input3{inputVector[2]};
53   Объявляет — const TF128 input4{inputVector[3]};
54   Объявляет — const TF128 blk1 = TF128::fromAlignedSource(weights + TF128::size() * 0);
55   Объявляет — const TF128 blk2 = TF128::fromAlignedSource(weights + TF128::size() * 1);
56   Объявляет — const TF128 blk3 = TF128::fromAlignedSource(weights + TF128::size() * 2);
57   Объявляет — const TF128 blk4 = TF128::fromAlignedSource(weights + TF128::size() * 3);
58   Объявляет — const TF128 blk5 = TF128::fromAlignedSource(weights + TF128::size() * 4);
59   Объявляет — const TF128 blk6 = TF128::fromAlignedSource(weights + TF128::size() * 5);
60   Объявляет — const TF128 blk7 = TF128::fromAlignedSource(weights + TF128::size() * 6);
61   Объявляет — const TF128 blk8 = TF128::fromAlignedSource(weights + TF128::size() * 7);
62   Обновляет sum1 операцией += с (blk1 * input1)
63   Обновляет sum2 операцией += с (blk2 * input1)
64   Обновляет sum3 операцией += с (blk3 * input2)
65   Обновляет sum4 операцией += с (blk4 * input2)
66   Обновляет sum5 операцией += с (blk5 * input3)
67   Обновляет sum6 операцией += с (blk6 * input3)
68   Обновляет sum7 операцией += с (blk7 * input4)
69   Обновляет sum8 операцией += с (blk8 * input4)
72 Вызывает processBlocks8x1(inputVectorEndAlignedTo4, inputVectorEnd, weights, sum1, sum2)
74 Объявляет — const TF128 bias1 = TF128::fromAlignedSource(biases + TF128::size() * 0);
75 Объявляет — const TF128 bias2 = TF128::fromAlignedSource(biases + TF128::size() * 1);
77 Обновляет sum1 операцией += с sum3
78 Обновляет sum2 операцией += с sum4
79 Обновляет sum5 операцией += с sum7
80 Обновляет sum6 операцией += с sum8
81 Обновляет sum1 операцией += с sum5
82 Обновляет sum2 операцией += с sum6
84 Обновляет sum1 операцией += с bias1
85 Обновляет sum2 операцией += с bias2
87 Вызывает TActivationFunction{}(sum1, sum2, activationParams)
89 Вызывает sum1.alignedStore(outbuf)
90 Вызывает sum2.alignedStore(outbuf + TF128::size())
```

<a id="sym-90459"></a>

## rl4::ml::cpu::processBlocks4x1

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/layers/LayerEvaluator.h, строка 94 · function

```
FORCE_INLINE void rl4::ml::cpu::processBlocks4x1(const float * inputVectorEndAlignedTo8,const float * inputVectorEnd,const T * weights,TF128 & sum1)
```

AST · строки 94–106

```
98 Объявляет — TF128 remainder{};
99 Цикл — for (const float* inputVector = inputVectorEndAlignedTo8; inputVector < inputVectorEnd; ++inputVector, weights += TF128::size())
101   Объявляет — const TF128 input{*inputVector};
102   Объявляет — const TF128 blk = TF128::fromAlignedSource(weights);
103   Обновляет remainder операцией += с (blk * input)
105 Обновляет sum1 операцией += с remainder
```

<a id="sym-90460"></a>

## rl4::ml::cpu::processBlocks4x8

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/layers/LayerEvaluator.h, строка 109 · function

```
FORCE_INLINE void rl4::ml::cpu::processBlocks4x8(const float * inputVectorStart,const float * inputVectorEndAlignedTo8,const float * inputVectorEnd,const T * weights,const T * biases,const float * activationParams,float * outbuf)
```

AST · строки 109–169

```
116 Объявляет — TF128 sum1{};
117 Объявляет — TF128 sum2{};
118 Объявляет — TF128 sum3{};
119 Объявляет — TF128 sum4{};
120 Объявляет — TF128 sum5{};
121 Объявляет — TF128 sum6{};
122 Объявляет — TF128 sum7{};
123 Объявляет — TF128 sum8{};
124 Цикл — for (const float* inputVector = inputVectorStart; inputVector < inputVectorEndAlignedTo8; inputVector += 8ul, weights += (TF128::size() * 8ul))
126   Объявляет — const TF128 input1{inputVector[0]};
127   Объявляет — const TF128 input2{inputVector[1]};
128   Объявляет — const TF128 input3{inputVector[2]};
129   Объявляет — const TF128 input4{inputVector[3]};
130   Объявляет — const TF128 input5{inputVector[4]};
131   Объявляет — const TF128 input6{inputVector[5]};
132   Объявляет — const TF128 input7{inputVector[6]};
133   Объявляет — const TF128 input8{inputVector[7]};
134   Объявляет — const TF128 blk1 = TF128::fromAlignedSource(weights);
135   Объявляет — const TF128 blk2 = TF128::fromAlignedSource(weights + TF128::size());
136   Объявляет — const TF128 blk3 = TF128::fromAlignedSource(weights + TF128::size() * 2);
137   Объявляет — const TF128 blk4 = TF128::fromAlignedSource(weights + TF128::size() * 3);
138   Объявляет — const TF128 blk5 = TF128::fromAlignedSource(weights + TF128::size() * 4);
139   Объявляет — const TF128 blk6 = TF128::fromAlignedSource(weights + TF128::size() * 5);
140   Объявляет — const TF128 blk7 = TF128::fromAlignedSource(weights + TF128::size() * 6);
141   Объявляет — const TF128 blk8 = TF128::fromAlignedSource(weights + TF128::size() * 7);
142   Обновляет sum1 операцией += с (blk1 * input1)
143   Обновляет sum2 операцией += с (blk2 * input2)
144   Обновляет sum3 операцией += с (blk3 * input3)
145   Обновляет sum4 операцией += с (blk4 * input4)
146   Обновляет sum5 операцией += с (blk5 * input5)
147   Обновляет sum6 операцией += с (blk6 * input6)
148   Обновляет sum7 операцией += с (blk7 * input7)
149   Обновляет sum8 операцией += с (blk8 * input8)
152 Вызывает processBlocks4x1(inputVectorEndAlignedTo8, inputVectorEnd, weights, sum1)
154 Объявляет — const TF128 bias1 = TF128::fromAlignedSource(biases);
156 Обновляет sum1 операцией += с sum2
157 Обновляет sum3 операцией += с sum4
158 Обновляет sum5 операцией += с sum6
159 Обновляет sum7 операцией += с sum8
160 Обновляет sum1 операцией += с sum3
161 Обновляет sum5 операцией += с sum7
162 Обновляет sum1 операцией += с sum5
164 Обновляет sum1 операцией += с bias1
166 Вызывает TActivationFunction{}(sum1, activationParams)
168 Вызывает sum1.alignedStore(outbuf)
```

<a id="sym-90461"></a>

## rl4::ml::cpu::calculateBlock4

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/layers/LayerEvaluator.h, строка 173 · function

```
FORCE_INLINE void rl4::ml::cpu::calculateBlock4(const T * weights,const T * biases,const float * activationParams,const PaddedBlockView & cols,const PaddedBlockView & rows,ConstArrayView<float> inputs,ArrayView<float> outputs)
```

AST · строки 173–216

```
180 Объявляет — float* outputVector = outputs.data();
181 Объявляет — const float* outputVectorEndPaddedToLastFullBlock = outputVector + rows.sizePaddedToLastFullBlock;
182 Объявляет — float* outputVectorEnd = outputVector + rows.size;
184 Объявляет — const float* inputVector = inputs.data();
185 Объявляет — const float* inputVectorEndPaddedTo4 = inputVector + cols.sizePaddedToLastFullBlock;
186 Объявляет — const float* inputVectorEndPaddedTo8 = inputVector + cols.sizePaddedToSecondLastFullBlock;
187 Объявляет — const float* inputVectorEnd = inputVector + cols.size;
189 Объявляет — const std::size_t fullBlockSize = cols.size * TF256::size();
190 Объявляет — const std::size_t halfBlockSize = cols.size * TF128::size();
192 Цикл — for (; outputVector < outputVectorEndPaddedToLastFullBlock; outputVector += TF256::size(), biases += TF256::size(), weights += fullBlockSize)
194   Объявляет — alignas(TF128::alignment()) float outbuf[TF128::size() * 2];
195   Вызывает processBlocks8x4<TF128, TActivationFunction<TF128>>(inputVector, inputVectorEndPaddedTo4, inputVectorEnd, weights, biases, activationParams, outbuf)
202   Вызывает std::memcpy(outputVector, outbuf, sizeof(outbuf))
205 Цикл — for (; outputVector < outputVectorEnd; outputVector += TF128::size(), biases += TF128::size(), weights += halfBlockSize)
206   Объявляет — alignas(TF128::alignment()) float outbuf[TF128::size()];
207   Вызывает processBlocks4x8<TF128, TActivationFunction<TF128>>(inputVector, inputVectorEndPaddedTo8, inputVectorEnd, weights, biases, activationParams, outbuf)
214   Вызывает std::memcpy(outputVector, outbuf, sizeof(outbuf))
```

<a id="sym-90462"></a>

## rl4::ml::cpu::LeakyReLUActivationFunction::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/layers/LeakyReLULayerEvaluator.h, строка 19 · function

```
void rl4::ml::cpu::LeakyReLUActivationFunction::operator ()(TFVec & sum,const float * activationParams)
```

AST · строки 19–25

```
20 Объявляет — const TFVec alpha{*activationParams};
21 Объявляет — const TFVec zero{};
22 Объявляет — const TFVec mask = (sum < zero);
23 Объявляет — const TFVec multiplied = (sum * alpha);
24 Записывает в sum значение trimd::andnot(mask, sum) | (multiplied & mask)
```

<a id="sym-90463"></a>

## rl4::ml::cpu::LeakyReLUActivationFunction::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/layers/LeakyReLULayerEvaluator.h, строка 27 · function

```
void rl4::ml::cpu::LeakyReLUActivationFunction::operator ()(TFVec & sum1,TFVec & sum2,const float * activationParams)
```

AST · строки 27–36

```
28 Объявляет — const TFVec alpha{*activationParams};
29 Объявляет — const TFVec zero{};
30 Объявляет — const TFVec mask1 = (sum1 < zero);
31 Объявляет — const TFVec mask2 = (sum2 < zero);
32 Объявляет — const TFVec multiplied1 = (sum1 * alpha);
33 Объявляет — const TFVec multiplied2 = (sum2 * alpha);
34 Записывает в sum1 значение trimd::andnot(mask1, sum1) | (multiplied1 & mask1)
35 Записывает в sum2 значение trimd::andnot(mask2, sum2) | (multiplied2 & mask2)
```

<a id="sym-90464"></a>

## rl4::ml::cpu::LinearActivationFunction::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/layers/LinearLayerEvaluator.h, строка 18 · function

```
void rl4::ml::cpu::LinearActivationFunction::operator ()(TFVec &,const float *)
```

AST · строки 18–19

```
18 Пустое тело функции.
```

<a id="sym-90465"></a>

## rl4::ml::cpu::LinearActivationFunction::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/layers/LinearLayerEvaluator.h, строка 21 · function

```
void rl4::ml::cpu::LinearActivationFunction::operator ()(TFVec &,TFVec &,const float *)
```

AST · строки 21–22

```
21 Пустое тело функции.
```

<a id="sym-90466"></a>

## rl4::ml::cpu::ReLUActivationFunction::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/layers/ReLULayerEvaluator.h, строка 19 · function

```
void rl4::ml::cpu::ReLUActivationFunction::operator ()(TFVec & sum,const float *)
```

AST · строки 19–23

```
20 Объявляет — const TFVec zero{};
21 Объявляет — const TFVec mask = (sum < zero);
22 Записывает в sum значение trimd::andnot(mask, sum)
```

<a id="sym-90467"></a>

## rl4::ml::cpu::ReLUActivationFunction::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/layers/ReLULayerEvaluator.h, строка 25 · function

```
void rl4::ml::cpu::ReLUActivationFunction::operator ()(TFVec & sum1,TFVec & sum2,const float *)
```

AST · строки 25–31

```
26 Объявляет — const TFVec zero{};
27 Объявляет — const TFVec mask1 = (sum1 < zero);
28 Объявляет — const TFVec mask2 = (sum2 < zero);
29 Записывает в sum1 значение trimd::andnot(mask1, sum1)
30 Записывает в sum2 значение trimd::andnot(mask2, sum2)
```

<a id="sym-90468"></a>

## rl4::ml::cpu::SigmoidActivationFunction::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/layers/SigmoidLayerEvaluator.h, строка 25 · function

```
void rl4::ml::cpu::SigmoidActivationFunction::operator ()(TF128 & sum,const float *)
```

AST · строки 25–37

```
27 Объявляет — alignas(TF128::alignment()) float buf[TF128::size()];
29 Вызывает sum.alignedStore(buf)
31 Записывает в buf[0] значение 1.0f / (1.0f + std::exp(-buf[0]))
32 Записывает в buf[1] значение 1.0f / (1.0f + std::exp(-buf[1]))
33 Записывает в buf[2] значение 1.0f / (1.0f + std::exp(-buf[2]))
34 Записывает в buf[3] значение 1.0f / (1.0f + std::exp(-buf[3]))
36 Вызывает sum.alignedLoad(buf)
```

<a id="sym-90469"></a>

## rl4::ml::cpu::SigmoidActivationFunction::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/layers/SigmoidLayerEvaluator.h, строка 39 · function

```
void rl4::ml::cpu::SigmoidActivationFunction::operator ()(TF128 & sum1,TF128 & sum2,const float *)
```

AST · строки 39–57

```
41 Объявляет — alignas(TF128::alignment()) float buf[TF128::size() * 2];
43 Вызывает sum1.alignedStore(buf)
44 Вызывает sum2.alignedStore(buf + TF128::size())
46 Записывает в buf[0] значение 1.0f / (1.0f + std::exp(-buf[0]))
47 Записывает в buf[1] значение 1.0f / (1.0f + std::exp(-buf[1]))
48 Записывает в buf[2] значение 1.0f / (1.0f + std::exp(-buf[2]))
49 Записывает в buf[3] значение 1.0f / (1.0f + std::exp(-buf[3]))
50 Записывает в buf[4] значение 1.0f / (1.0f + std::exp(-buf[4]))
51 Записывает в buf[5] значение 1.0f / (1.0f + std::exp(-buf[5]))
52 Записывает в buf[6] значение 1.0f / (1.0f + std::exp(-buf[6]))
53 Записывает в buf[7] значение 1.0f / (1.0f + std::exp(-buf[7]))
55 Вызывает sum1.alignedLoad(buf)
56 Вызывает sum2.alignedLoad(buf + TF128::size())
```

<a id="sym-90470"></a>

## rl4::ml::cpu::TanHActivationFunction::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/layers/TanHLayerEvaluator.h, строка 25 · function

```
void rl4::ml::cpu::TanHActivationFunction::operator ()(TF128 & sum,const float *)
```

AST · строки 25–37

```
27 Объявляет — alignas(TF128::alignment()) float buf[TF128::size()];
29 Вызывает sum.alignedStore(buf)
31 Записывает в buf[0] значение std::tanh(buf[0])
32 Записывает в buf[1] значение std::tanh(buf[1])
33 Записывает в buf[2] значение std::tanh(buf[2])
34 Записывает в buf[3] значение std::tanh(buf[3])
36 Вызывает sum.alignedLoad(buf)
```

<a id="sym-90471"></a>

## rl4::ml::cpu::TanHActivationFunction::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/ml/cpu/layers/TanHLayerEvaluator.h, строка 39 · function

```
void rl4::ml::cpu::TanHActivationFunction::operator ()(TF128 & sum1,TF128 & sum2,const float *)
```

AST · строки 39–57

```
41 Объявляет — alignas(TF128::alignment()) float buf[TF128::size() * 2];
43 Вызывает sum1.alignedStore(buf)
44 Вызывает sum2.alignedStore(buf + TF128::size())
46 Записывает в buf[0] значение std::tanh(buf[0])
47 Записывает в buf[1] значение std::tanh(buf[1])
48 Записывает в buf[2] значение std::tanh(buf[2])
49 Записывает в buf[3] значение std::tanh(buf[3])
50 Записывает в buf[4] значение std::tanh(buf[4])
51 Записывает в buf[5] значение std::tanh(buf[5])
52 Записывает в buf[6] значение std::tanh(buf[6])
53 Записывает в buf[7] значение std::tanh(buf[7])
55 Вызывает sum1.alignedLoad(buf)
56 Вызывает sum2.alignedLoad(buf + TF128::size())
```

<a id="sym-90472"></a>

## rl4::PSDNet::~PSDNet

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNet.cpp, строка 7 · prototype

```
rl4::PSDNet::~PSDNet()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90473"></a>

## rl4::PSDNet::~PSDNet

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNet.h, строка 19 · prototype

```
rl4::PSDNet::~PSDNet()
```

[Разбор связанной реализации](symbols-0091.md#sym-90472)

<a id="sym-90474"></a>

## rl4::PSDNet::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNet.h, строка 22 · prototype

```
PSDNetOutputInstance::Pointer rl4::PSDNet::createInstance(MemoryResource * instanceMemRes) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90475"></a>

## rl4::PSDNet::getPSDCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNet.h, строка 23 · prototype

```
std::uint16_t rl4::PSDNet::getPSDCount() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90476"></a>

## rl4::PSDNet::getPSDInputIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNet.h, строка 24 · prototype

```
ConstArrayView<std::uint16_t> rl4::PSDNet::getPSDInputIndicesForLOD(std::uint16_t lod) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90477"></a>

## rl4::PSDNet::getPSDOutputIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNet.h, строка 25 · prototype

```
ConstArrayView<std::uint16_t> rl4::PSDNet::getPSDOutputIndicesForLOD(std::uint16_t lod) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90478"></a>

## rl4::PSDNet::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNet.h, строка 26 · prototype

```
void rl4::PSDNet::calculate(ControlsInputInstance * inputInstance,PSDNetOutputInstance * outputInstance,std::uint16_t lod) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90479"></a>

## rl4::PSDNet::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNet.h, строка 29 · prototype

```
void rl4::PSDNet::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90480"></a>

## rl4::PSDNet::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNet.h, строка 30 · prototype

```
void rl4::PSDNet::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90481"></a>

## rl4::PSDNetFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetFactory.cpp, строка 27 · function

```
PSDNet::Pointer rl4::PSDNetFactory::create(const Configuration & config,RigMetadata * meta,MemoryResource * memRes)
```

AST · строки 27–44

```
28 Вызывает RL_UNUSED(config)
29 Объявляет — const EvaluatorType type = meta->popFrontEvaluator();
31 Если (type == EvaluatorType::Null)
32   Вызывает meta->pushBackEvaluator(EvaluatorType::Null)
33   Возвращает UniqueInstance<PSDNetNull, PSDNet>::with(memRes).create()
36 Вызывает meta->pushBackEvaluator(EvaluatorType::Concrete)
37 Объявляет — const auto controlCount = static_cast<std::size_t>(meta->rawControlCount) + static_cast<std::size_t>(meta->psdControlCount) + static_cast<std::size_t>(meta->mlControlCount) + static_cast<std::size_t>(meta->rbfControlCount);
39 Объявляет — auto instanceFactory = [controlCount](MemoryResource* instanceMemRes) { return UniqueInstance<PSDNetImplOutputInstance, PSDNetOutputInstance>::with(instanceMemRes) .create(static_cast<std::uint16_t>(controlCount), instanceMemRes); };
43 Возвращает UniqueInstance<PSDNetImpl, PSDNet>::with(memRes).create(instanceFactory, memRes)
```

<a id="sym-90482"></a>

## rl4::PSDNetFactory::create::__anon9477fe770102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetFactory.cpp, строка 39 · function

```
rl4::PSDNetFactory::create::__anon9477fe770102(MemoryResource* instanceMemRes)
```

Лямбда AST · строки 39–42

```
39 Захват лямбды — [controlCount]
40 Возвращает UniqueInstance<PSDNetImplOutputInstance, PSDNetOutputInstance>::with(instanceMemRes) .create(static_cast<std::uint16_t>(controlCount), instanceMemRes)
```

<a id="sym-90483"></a>

## rl4::PSDNetFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetFactory.cpp, строка 46 · function

```
PSDNet::Pointer rl4::PSDNetFactory::create(const Configuration & config,RigMetadata * meta,const dna::Reader * reader,Controls * controls,MemoryResource * memRes)
```

AST · строки 46–142

```
51 Вызывает RL_UNUSED(config)
52 Если ((meta->psdControlCount == 0u) || (meta->lodCount == 0u))
53   Вызывает meta->pushBackEvaluator(EvaluatorType::Null)
54   Возвращает UniqueInstance<PSDNetNull, PSDNet>::with(memRes).create()
57 Вызывает meta->pushBackEvaluator(EvaluatorType::Concrete)
59 Объявляет — Matrix<std::uint16_t> inputLODs{memRes};
60 Объявляет — Matrix<std::uint16_t> outputLODs{memRes};
61 Объявляет — Vector<PSD> psds{memRes};
62 Объявляет — Vector<std::uint16_t> inputIndicesPerPSD{memRes};
64 Объявляет — const auto lodCount = reader->getLODCount();
65 Объявляет — const auto rawControlCount = static_cast<std::size_t>(reader->getRawControlCount());
66 Объявляет — const auto psdControlCount = static_cast<std::size_t>(reader->getPSDCount());
67 Объявляет — const auto mlControlCount = static_cast<std::size_t>(reader->getMLControlCount());
68 Объявляет — const auto rbfControlCount = static_cast<std::size_t>(reader->getRBFPoseControlCount());
69 Объявляет — const auto controlCount = rawControlCount + psdControlCount + mlControlCount + rbfControlCount;
70 Объявляет — const auto psdRows = reader->getPSDRowIndices();
71 Объявляет — const auto psdCols = reader->getPSDColumnIndices();
72 Объявляет — const auto psdWeights = reader->getPSDValues();
73 Объявляет — auto minPSD = rawControlCount;
74 Объявляет — auto maxPSD = static_cast<std::size_t>(0);
75 Если (psdControlCount > 0u)
76   Записывает в maxPSD значение minPSD + psdControlCount - 1ul
79 Вызывает psds.resize(psdControlCount)
80 Вызывает inputIndicesPerPSD.reserve(psdCols.size())
81 Цикл — for (std::size_t start = {}; start < psdRows.size(); ++start)
82   Объявляет — const auto psdOutputIndex = psdRows[start];
83   Объявляет — PSD& psd = psds[static_cast<std::size_t>(psdOutputIndex) - rawControlCount];
84   Если (psd.size != 0ul)
85     Переходит к следующей итерации — continue;
88   Записывает в psd.weight значение 1.0f
89   Записывает в psd.offset значение inputIndicesPerPSD.size()
90   Цикл — for (std::size_t i = start; i < psdRows.size(); ++i)
91     Если (psdRows[i] == psdOutputIndex)
92       Объявляет — const auto psdInputIndex = psdCols[i];
93       Вызывает inputIndicesPerPSD.push_back(psdInputIndex)
94       Обновляет psd.weight операцией *= с psdWeights[i]
97   Записывает в psd.size значение inputIndicesPerPSD.size() - psd.offset
100 Вызывает inputLODs.resize(lodCount)
101 Вызывает outputLODs.resize(lodCount)
103 Цикл — for (std::uint16_t lod = {}; lod < lodCount; ++lod)
104   Объявляет — const auto controlIndices = controls->getRegisteredControls(lod);
105   Если (controlIndices.size() == 0ul)
106     Переходит к следующей итерации — continue;
109   Объявляет — auto& inputIndices = inputLODs[lod];
110   Объявляет — auto& outputIndices = outputLODs[lod];
111   Вызывает inputIndices.reserve(rawControlCount)
112   Вызывает outputIndices.reserve(psdControlCount)
114   Перебор — for (auto controlIndex : controlIndices)
115     Если ((controlIndex >= minPSD) && (controlIndex <= maxPSD))
116       Вызывает outputIndices.push_back(controlIndex)
117       Объявляет — const PSD& psd = psds[static_cast<std::size_t>(controlIndex) - minPSD];
118       Цикл — for (std::size_t i = psd.offset; i < psd.offset + psd.size; ++i)
119         Вызывает inputIndices.push_back(inputIndicesPerPSD[i])
124   Вызывает std::sort(inputIndices.begin(), inputIndices.end())
125   Вызывает std::sort(outputIndices.begin(), outputIndices.end())
126   Вызывает inputIndices.erase(std::unique(inputIndices.begin(), inputIndices.end()), inputIndices.end())
127   Вызывает outputIndices.erase(std::unique(outputIndices.begin(), outputIndices.end()), outputIndices.end())
130 Объявляет — auto instanceFactory = [controlCount](MemoryResource* instanceMemRes) { return UniqueInstance<PSDNetImplOutputInstance, PSDNetOutputInstance>::with(instanceMemRes) .create(static_cast<std::uint16_t>(controlCount), instanceMemRes); };
135 Возвращает UniqueInstance<PSDNetImpl, PSDNet>::with(memRes).create(std::move(inputLODs), std::move(outputLODs), std::move(inputIndicesPerPSD), std::move(psds), static_cast<std::uint16_t>(minPSD), static_cast<std::uint16_t>(maxPSD), std::move(instanceFactory))
```

<a id="sym-90484"></a>

## rl4::PSDNetFactory::create::__anon9477fe770202

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetFactory.cpp, строка 130 · function

```
rl4::PSDNetFactory::create::__anon9477fe770202(MemoryResource* instanceMemRes)
```

Лямбда AST · строки 130–133

```
130 Захват лямбды — [controlCount]
131 Возвращает UniqueInstance<PSDNetImplOutputInstance, PSDNetOutputInstance>::with(instanceMemRes) .create(static_cast<std::uint16_t>(controlCount), instanceMemRes)
```

<a id="sym-90485"></a>

## rl4::PSDNetFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetFactory.h, строка 16 · prototype

```
PSDNet::Pointer rl4::PSDNetFactory::create(const Configuration & config,RigMetadata * meta,const dna::Reader * reader,Controls * controls,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90483)

<a id="sym-90486"></a>

## rl4::PSDNetFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetFactory.h, строка 17 · prototype

```
PSDNet::Pointer rl4::PSDNetFactory::create(const Configuration & config,RigMetadata * meta,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90481)

<a id="sym-90487"></a>

## rl4::PSDNetImpl::PSDNetImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetImpl.cpp, строка 21 · function

```
rl4::PSDNetImpl::PSDNetImpl(PSDNetOutputInstance::Factory instanceFactory_,MemoryResource * memRes)
```

AST · строки 21–29

```
21 Инициализирует — : inputLODs{memRes}, outputLODs{memRes}, inputIndicesPerPSD{memRes}, psds{memRes}, psdMinIndex{}, psdMaxIndex{}, instanceFactory{instanceFactory_}
28 Пустое тело функции.
```

<a id="sym-90488"></a>

## rl4::PSDNetImpl::PSDNetImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetImpl.cpp, строка 31 · function

```
rl4::PSDNetImpl::PSDNetImpl(Matrix<std::uint16_t> && inputLODs_,Matrix<std::uint16_t> && outputLODs_,Vector<std::uint16_t> && inputIndicesPerPSD_,Vector<PSD> && psds_,std::uint16_t psdMinIndex_,std::uint16_t psdMaxIndex_,PSDNetOutputInstance::Factory instanceFactory_)
```

AST · строки 31–45

```
37 Инициализирует — : inputLODs{std::move(inputLODs_)}, outputLODs{std::move(outputLODs_)}, inputIndicesPerPSD{std::move(inputIndicesPerPSD_)}, psds{std::move(psds_)}, psdMinIndex{psdMinIndex_}, psdMaxIndex{psdMaxIndex_}, instanceFactory{instanceFactory_}
44 Пустое тело функции.
```

<a id="sym-90489"></a>

## rl4::PSDNetImpl::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetImpl.cpp, строка 47 · function

```
PSDNetOutputInstance::Pointer rl4::PSDNetImpl::createInstance(MemoryResource * instanceMemRes) const
```

Возвращает результат instanceFactory с аргументами instanceMemRes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–49

```
48 Возвращает instanceFactory(instanceMemRes)
```

<a id="sym-90490"></a>

## rl4::PSDNetImpl::getPSDCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetImpl.cpp, строка 51 · function

```
std::uint16_t rl4::PSDNetImpl::getPSDCount() const
```

AST · строки 51–53

```
52 Возвращает static_cast<std::uint16_t>(psds.size())
```

<a id="sym-90491"></a>

## rl4::PSDNetImpl::getPSDInputIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetImpl.cpp, строка 55 · function

```
ConstArrayView<std::uint16_t> rl4::PSDNetImpl::getPSDInputIndicesForLOD(std::uint16_t lod) const
```

AST · строки 55–58

```
56 Вызывает assert(lod < inputLODs.size())
57 Возвращает inputLODs[lod]
```

<a id="sym-90492"></a>

## rl4::PSDNetImpl::getPSDOutputIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetImpl.cpp, строка 60 · function

```
ConstArrayView<std::uint16_t> rl4::PSDNetImpl::getPSDOutputIndicesForLOD(std::uint16_t lod) const
```

AST · строки 60–63

```
61 Вызывает assert(lod < outputLODs.size())
62 Возвращает outputLODs[lod]
```

<a id="sym-90493"></a>

## rl4::PSDNetImpl::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetImpl.cpp, строка 65 · function

```
void rl4::PSDNetImpl::calculate(ControlsInputInstance * inputInstance,PSDNetOutputInstance * outputInstance,std::uint16_t lod) const
```

AST · строки 65–85

```
66 Объявляет — auto inputs = inputInstance->getInputBuffer();
67 Объявляет — auto clampBuffer = outputInstance->getClampBuffer();
69 Объявляет — ConstArrayView<std::uint16_t> inputIndices = inputLODs[lod];
70 Объявляет — ConstArrayView<std::uint16_t> outputIndices = outputLODs[lod];
72 Перебор — for (auto inputIndex : inputIndices)
73   Записывает в clampBuffer[inputIndex] значение extd::clamp(inputs[inputIndex], minPSDValue, maxPSDValue)
76 Перебор — for (auto outputIndex : outputIndices)
77   Объявляет — const PSD psd = psds[static_cast<std::size_t>(outputIndex) - static_cast<std::size_t>(psdMinIndex)];
78   Объявляет — float psdOutput = psd.weight;
79   Цикл — for (std::size_t i = psd.offset; i < psd.offset + psd.size; ++i)
80     Объявляет — const float input = clampBuffer[inputIndicesPerPSD[i]];
81     Обновляет psdOutput операцией *= с input
83   Записывает в inputs[outputIndex] значение std::min(maxPSDValue, psdOutput)
```

<a id="sym-90494"></a>

## rl4::PSDNetImpl::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetImpl.cpp, строка 87 · function

```
void rl4::PSDNetImpl::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

Передаёт управление archive с аргументами inputLODs, outputLODs, inputIndicesPerPSD, psds, psdMinIndex, psdMaxIndex. Сам вызов записан как отдельная инструкция.

AST · строки 87–89

```
88 Вызывает archive(inputLODs, outputLODs, inputIndicesPerPSD, psds, psdMinIndex, psdMaxIndex)
```

<a id="sym-90495"></a>

## rl4::PSDNetImpl::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetImpl.cpp, строка 91 · function

```
void rl4::PSDNetImpl::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

Передаёт управление archive с аргументами inputLODs, outputLODs, inputIndicesPerPSD, psds, psdMinIndex, psdMaxIndex. Сам вызов записан как отдельная инструкция.

AST · строки 91–93

```
92 Вызывает archive(inputLODs, outputLODs, inputIndicesPerPSD, psds, psdMinIndex, psdMaxIndex)
```

<a id="sym-90496"></a>

## rl4::PSD::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetImpl.h, строка 21 · function

```
void rl4::PSD::serialize(Archive & archive)
```

Передаёт управление archive с аргументами offset, size, weight. Сам вызов записан как отдельная инструкция.

AST · строки 21–23

```
22 Вызывает archive(offset, size, weight)
```

<a id="sym-90497"></a>

## rl4::PSDNetImpl::PSDNetImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetImpl.h, строка 28 · prototype

```
rl4::PSDNetImpl::PSDNetImpl(PSDNetOutputInstance::Factory instanceFactory_,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90487)

<a id="sym-90498"></a>

## rl4::PSDNetImpl::PSDNetImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetImpl.h, строка 29 · prototype

```
rl4::PSDNetImpl::PSDNetImpl(Matrix<std::uint16_t> && inputLODs_,Matrix<std::uint16_t> && outputLODs_,Vector<std::uint16_t> && inputIndicesPerPSD_,Vector<PSD> && psds_,std::uint16_t psdMinIndex_,std::uint16_t psdMaxIndex_,PSDNetOutputInstance::Factory instanceFactory_)
```

[Разбор связанной реализации](symbols-0091.md#sym-90488)

<a id="sym-90499"></a>

## rl4::PSDNetImpl::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetImpl.h, строка 37 · prototype

```
PSDNetOutputInstance::Pointer rl4::PSDNetImpl::createInstance(MemoryResource * instanceMemRes) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90489)

<a id="sym-90500"></a>

## rl4::PSDNetImpl::getPSDCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetImpl.h, строка 38 · prototype

```
std::uint16_t rl4::PSDNetImpl::getPSDCount() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90490)

<a id="sym-90501"></a>

## rl4::PSDNetImpl::getPSDInputIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetImpl.h, строка 39 · prototype

```
ConstArrayView<std::uint16_t> rl4::PSDNetImpl::getPSDInputIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90491)

<a id="sym-90502"></a>

## rl4::PSDNetImpl::getPSDOutputIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetImpl.h, строка 40 · prototype

```
ConstArrayView<std::uint16_t> rl4::PSDNetImpl::getPSDOutputIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90492)

<a id="sym-90503"></a>

## rl4::PSDNetImpl::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetImpl.h, строка 41 · prototype

```
void rl4::PSDNetImpl::calculate(ControlsInputInstance * inputInstance,PSDNetOutputInstance * outputInstance,std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90493)

<a id="sym-90504"></a>

## rl4::PSDNetImpl::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetImpl.h, строка 42 · prototype

```
void rl4::PSDNetImpl::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

[Разбор связанной реализации](symbols-0091.md#sym-90494)

<a id="sym-90505"></a>

## rl4::PSDNetImpl::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetImpl.h, строка 43 · prototype

```
void rl4::PSDNetImpl::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

[Разбор связанной реализации](symbols-0091.md#sym-90495)

<a id="sym-90506"></a>

## rl4::PSDNetImplOutputInstance::PSDNetImplOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetImplOutputInstance.cpp, строка 17 · function

```
rl4::PSDNetImplOutputInstance::PSDNetImplOutputInstance(std::uint16_t controlCount,MemoryResource * memRes)
```

AST · строки 17–19

```
17 Инициализирует — : clampBuffer{controlCount, {}, memRes}
18 Пустое тело функции.
```

<a id="sym-90507"></a>

## rl4::PSDNetImplOutputInstance::getClampBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetImplOutputInstance.cpp, строка 21 · function

```
ArrayView<float> rl4::PSDNetImplOutputInstance::getClampBuffer()
```

AST · строки 21–23

```
22 Возвращает clampBuffer
```

<a id="sym-90508"></a>

## rl4::PSDNetImplOutputInstance::resetClampBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetImplOutputInstance.cpp, строка 25 · function

```
void rl4::PSDNetImplOutputInstance::resetClampBuffer()
```

AST · строки 25–27

```
26 Вызывает std::fill(clampBuffer.begin(), clampBuffer.end(), 0.0f)
```

<a id="sym-90509"></a>

## rl4::PSDNetImplOutputInstance::PSDNetImplOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetImplOutputInstance.h, строка 14 · prototype

```
rl4::PSDNetImplOutputInstance::PSDNetImplOutputInstance(std::uint16_t controlCount,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90506)

<a id="sym-90510"></a>

## rl4::PSDNetImplOutputInstance::resetClampBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetImplOutputInstance.h, строка 15 · prototype

```
void rl4::PSDNetImplOutputInstance::resetClampBuffer()
```

[Разбор связанной реализации](symbols-0091.md#sym-90508)

<a id="sym-90511"></a>

## rl4::PSDNetImplOutputInstance::getClampBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetImplOutputInstance.h, строка 16 · prototype

```
ArrayView<float> rl4::PSDNetImplOutputInstance::getClampBuffer()
```

[Разбор связанной реализации](symbols-0091.md#sym-90507)

<a id="sym-90512"></a>

## rl4::PSDNetNull::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetNull.cpp, строка 9 · function

```
PSDNetOutputInstance::Pointer rl4::PSDNetNull::createInstance(MemoryResource * instanceMemRes) const
```

AST · строки 9–11

```
10 Возвращает UniqueInstance<PSDNetNullOutputInstance, PSDNetOutputInstance>::with(instanceMemRes).create()
```

<a id="sym-90513"></a>

## rl4::PSDNetNull::getPSDCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetNull.cpp, строка 13 · function

```
std::uint16_t rl4::PSDNetNull::getPSDCount() const
```

AST · строки 13–15

```
14 Возвращает {}
```

<a id="sym-90514"></a>

## rl4::PSDNetNull::getPSDInputIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetNull.cpp, строка 17 · function

```
ConstArrayView<std::uint16_t> rl4::PSDNetNull::getPSDInputIndicesForLOD(std::uint16_t) const
```

AST · строки 17–19

```
18 Возвращает {}
```

<a id="sym-90515"></a>

## rl4::PSDNetNull::getPSDOutputIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetNull.cpp, строка 21 · function

```
ConstArrayView<std::uint16_t> rl4::PSDNetNull::getPSDOutputIndicesForLOD(std::uint16_t) const
```

AST · строки 21–23

```
22 Возвращает {}
```

<a id="sym-90516"></a>

## rl4::PSDNetNull::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetNull.cpp, строка 25 · function

```
void rl4::PSDNetNull::calculate(ControlsInputInstance *,PSDNetOutputInstance *,std::uint16_t) const
```

AST · строки 25–26

```
25 Пустое тело функции.
```

<a id="sym-90517"></a>

## rl4::PSDNetNull::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetNull.cpp, строка 28 · function

```
void rl4::PSDNetNull::load(terse::BinaryInputArchive<BoundedIOStream> &)
```

AST · строки 28–29

```
28 Пустое тело функции.
```

<a id="sym-90518"></a>

## rl4::PSDNetNull::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetNull.cpp, строка 31 · function

```
void rl4::PSDNetNull::save(terse::BinaryOutputArchive<BoundedIOStream> &)
```

AST · строки 31–32

```
31 Пустое тело функции.
```

<a id="sym-90519"></a>

## rl4::PSDNetNull::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetNull.h, строка 15 · prototype

```
PSDNetOutputInstance::Pointer rl4::PSDNetNull::createInstance(MemoryResource * instanceMemRes) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90512)

<a id="sym-90520"></a>

## rl4::PSDNetNull::getPSDCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetNull.h, строка 16 · prototype

```
std::uint16_t rl4::PSDNetNull::getPSDCount() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90513)

<a id="sym-90521"></a>

## rl4::PSDNetNull::getPSDInputIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetNull.h, строка 17 · prototype

```
ConstArrayView<std::uint16_t> rl4::PSDNetNull::getPSDInputIndicesForLOD(std::uint16_t) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90514)

<a id="sym-90522"></a>

## rl4::PSDNetNull::getPSDOutputIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetNull.h, строка 18 · prototype

```
ConstArrayView<std::uint16_t> rl4::PSDNetNull::getPSDOutputIndicesForLOD(std::uint16_t) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90515)

<a id="sym-90523"></a>

## rl4::PSDNetNull::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetNull.h, строка 19 · prototype

```
void rl4::PSDNetNull::calculate(ControlsInputInstance *,PSDNetOutputInstance *,std::uint16_t) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90516)

<a id="sym-90524"></a>

## rl4::PSDNetNull::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetNull.h, строка 20 · prototype

```
void rl4::PSDNetNull::load(terse::BinaryInputArchive<BoundedIOStream> &)
```

[Разбор связанной реализации](symbols-0091.md#sym-90517)

<a id="sym-90525"></a>

## rl4::PSDNetNull::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetNull.h, строка 21 · prototype

```
void rl4::PSDNetNull::save(terse::BinaryOutputArchive<BoundedIOStream> &)
```

[Разбор связанной реализации](symbols-0091.md#sym-90518)

<a id="sym-90526"></a>

## rl4::PSDNetNullOutputInstance::getClampBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetNullOutputInstance.cpp, строка 7 · function

```
ArrayView<float> rl4::PSDNetNullOutputInstance::getClampBuffer()
```

AST · строки 7–9

```
8 Возвращает {}
```

<a id="sym-90527"></a>

## rl4::PSDNetNullOutputInstance::resetClampBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetNullOutputInstance.cpp, строка 11 · function

```
void rl4::PSDNetNullOutputInstance::resetClampBuffer()
```

AST · строки 11–12

```
11 Пустое тело функции.
```

<a id="sym-90528"></a>

## rl4::PSDNetNullOutputInstance::resetClampBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetNullOutputInstance.h, строка 14 · prototype

```
void rl4::PSDNetNullOutputInstance::resetClampBuffer()
```

[Разбор связанной реализации](symbols-0091.md#sym-90527)

<a id="sym-90529"></a>

## rl4::PSDNetNullOutputInstance::getClampBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetNullOutputInstance.h, строка 15 · prototype

```
ArrayView<float> rl4::PSDNetNullOutputInstance::getClampBuffer()
```

[Разбор связанной реализации](symbols-0091.md#sym-90526)

<a id="sym-90530"></a>

## rl4::PSDNetOutputInstance::~PSDNetOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetOutputInstance.cpp, строка 7 · prototype

```
rl4::PSDNetOutputInstance::~PSDNetOutputInstance()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90531"></a>

## rl4::PSDNetOutputInstance::~PSDNetOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetOutputInstance.h, строка 15 · prototype

```
rl4::PSDNetOutputInstance::~PSDNetOutputInstance()
```

[Разбор связанной реализации](symbols-0091.md#sym-90530)

<a id="sym-90532"></a>

## rl4::PSDNetOutputInstance::resetClampBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetOutputInstance.h, строка 16 · prototype

```
void rl4::PSDNetOutputInstance::resetClampBuffer()
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90533"></a>

## rl4::PSDNetOutputInstance::getClampBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/psdnet/PSDNetOutputInstance.h, строка 17 · prototype

```
ArrayView<float> rl4::PSDNetOutputInstance::getClampBuffer()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90534"></a>

## rl4::RBFBehavior::RBFBehavior

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehavior.cpp, строка 14 · function

```
rl4::RBFBehavior::RBFBehavior(RBFBehaviorEvaluator::Pointer evaluator_)
```

AST · строки 14–16

```
14 Инициализирует — : evaluator{std::move(evaluator_)}
15 Пустое тело функции.
```

<a id="sym-90535"></a>

## rl4::RBFBehavior::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehavior.cpp, строка 18 · function

```
RBFBehaviorOutputInstance::Pointer rl4::RBFBehavior::createInstance(MemoryResource * instanceMemRes) const
```

Возвращает результат evaluator->createInstance с аргументами instanceMemRes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–20

```
19 Возвращает evaluator->createInstance(instanceMemRes)
```

<a id="sym-90536"></a>

## rl4::RBFBehavior::getSolverIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehavior.cpp, строка 22 · function

```
ConstArrayView<std::uint16_t> rl4::RBFBehavior::getSolverIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат evaluator->getSolverIndicesForLOD с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–24

```
23 Возвращает evaluator->getSolverIndicesForLOD(lod)
```

<a id="sym-90537"></a>

## rl4::RBFBehavior::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehavior.cpp, строка 26 · function

```
void rl4::RBFBehavior::calculate(ControlsInputInstance * inputs,RBFBehaviorOutputInstance * intermediateOutputs,std::uint16_t lod) const
```

Передаёт управление evaluator->calculate с аргументами inputs, intermediateOutputs, lod. Сам вызов записан как отдельная инструкция.

AST · строки 26–30

```
29 Вызывает evaluator->calculate(inputs, intermediateOutputs, lod)
```

<a id="sym-90538"></a>

## rl4::RBFBehavior::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehavior.cpp, строка 32 · function

```
void rl4::RBFBehavior::calculate(ControlsInputInstance * inputs,RBFBehaviorOutputInstance * intermediateOutputs,std::uint16_t lod,std::uint16_t solverIndex) const
```

Передаёт управление evaluator->calculate с аргументами inputs, intermediateOutputs, lod, solverIndex. Сам вызов записан как отдельная инструкция.

AST · строки 32–37

```
36 Вызывает evaluator->calculate(inputs, intermediateOutputs, lod, solverIndex)
```

<a id="sym-90539"></a>

## rl4::RBFBehavior::RBFBehavior

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehavior.h, строка 22 · prototype

```
rl4::RBFBehavior::RBFBehavior(RBFBehaviorEvaluator::Pointer evaluator_)
```

[Разбор связанной реализации](symbols-0091.md#sym-90534)

<a id="sym-90540"></a>

## rl4::RBFBehavior::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehavior.h, строка 24 · prototype

```
RBFBehaviorOutputInstance::Pointer rl4::RBFBehavior::createInstance(MemoryResource * instanceMemRes) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90535)

<a id="sym-90541"></a>

## rl4::RBFBehavior::getSolverIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehavior.h, строка 25 · prototype

```
ConstArrayView<std::uint16_t> rl4::RBFBehavior::getSolverIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90536)

<a id="sym-90542"></a>

## rl4::RBFBehavior::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehavior.h, строка 26 · prototype

```
void rl4::RBFBehavior::calculate(ControlsInputInstance * inputs,RBFBehaviorOutputInstance * intermediateOutputs,std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90537)

<a id="sym-90543"></a>

## rl4::RBFBehavior::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehavior.h, строка 27 · prototype

```
void rl4::RBFBehavior::calculate(ControlsInputInstance * inputs,RBFBehaviorOutputInstance * intermediateOutputs,std::uint16_t lod,std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90538)

<a id="sym-90544"></a>

## rl4::RBFBehavior::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehavior.h, строка 33 · function

```
void rl4::RBFBehavior::load(Archive & archive)
```

Передаёт управление evaluator->load с аргументами archive. Сам вызов записан как отдельная инструкция.

AST · строки 33–35

```
34 Вызывает evaluator->load(archive)
```

<a id="sym-90545"></a>

## rl4::RBFBehavior::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehavior.h, строка 38 · function

```
void rl4::RBFBehavior::save(Archive & archive)
```

Передаёт управление evaluator->save с аргументами archive. Сам вызов записан как отдельная инструкция.

AST · строки 38–40

```
39 Вызывает evaluator->save(archive)
```

<a id="sym-90546"></a>

## rl4::RBFBehaviorEvaluator::~RBFBehaviorEvaluator

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorEvaluator.cpp, строка 7 · prototype

```
rl4::RBFBehaviorEvaluator::~RBFBehaviorEvaluator()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90547"></a>

## rl4::RBFBehaviorEvaluator::~RBFBehaviorEvaluator

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorEvaluator.h, строка 17 · prototype

```
rl4::RBFBehaviorEvaluator::~RBFBehaviorEvaluator()
```

[Разбор связанной реализации](symbols-0091.md#sym-90546)

<a id="sym-90548"></a>

## rl4::RBFBehaviorEvaluator::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorEvaluator.h, строка 20 · prototype

```
RBFBehaviorOutputInstance::Pointer rl4::RBFBehaviorEvaluator::createInstance(MemoryResource * instanceMemRes) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90549"></a>

## rl4::RBFBehaviorEvaluator::getSolverIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorEvaluator.h, строка 21 · prototype

```
ConstArrayView<std::uint16_t> rl4::RBFBehaviorEvaluator::getSolverIndicesForLOD(std::uint16_t lod) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90550"></a>

## rl4::RBFBehaviorEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorEvaluator.h, строка 22 · prototype

```
void rl4::RBFBehaviorEvaluator::calculate(ControlsInputInstance * inputs,RBFBehaviorOutputInstance * intermediateOutputs,std::uint16_t lod) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90551"></a>

## rl4::RBFBehaviorEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorEvaluator.h, строка 25 · prototype

```
void rl4::RBFBehaviorEvaluator::calculate(ControlsInputInstance * inputs,RBFBehaviorOutputInstance * intermediateOutputs,std::uint16_t lod,std::uint16_t solverIndex) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90552"></a>

## rl4::RBFBehaviorEvaluator::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorEvaluator.h, строка 29 · prototype

```
void rl4::RBFBehaviorEvaluator::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90553"></a>

## rl4::RBFBehaviorEvaluator::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorEvaluator.h, строка 30 · prototype

```
void rl4::RBFBehaviorEvaluator::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90554"></a>

## rl4::createRBFEvaluator

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorFactory.cpp, строка 16 · function

```
RBFBehaviorEvaluator::Pointer rl4::createRBFEvaluator(const Configuration & config,RigMetadata * meta,const dna::Reader * reader,MemoryResource * memRes)
```

AST · строки 16–55

```
20 Ветка препроцессора — #if defined(__clang__)
21   Операция — #pragma clang diagnostic push
22   Операция — #pragma clang diagnostic ignored "-Wunused-local-typedef"
24 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
25   Операция — #pragma GCC diagnostic push
26   Операция — #pragma GCC diagnostic ignored "-Wunused-local-typedefs"
28 Операция — using StorageValueType = float;
29 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
30   Операция — #pragma GCC diagnostic pop
32 Ветка препроцессора — #if defined(__clang__)
33   Операция — #pragma clang diagnostic pop
37 Вызывает static_cast<void>(config)
38 Ветка препроцессора — #ifdef RL_BUILD_WITH_SSE
39   Если ((config.calculationType == CalculationType::SSE) || (config.calculationType == CalculationType::AnyVector))
40     Возвращает rbf::cpu::Factory<StorageValueType, trimd::sse::F256, trimd::sse::F128>::create(meta, reader, memRes)
43 Ветка препроцессора — #ifdef RL_BUILD_WITH_AVX
44   Если ((config.calculationType == CalculationType::AVX) || (config.calculationType == CalculationType::AnyVector))
46     Возвращает rbf::cpu::Factory<StorageValueType, trimd::avx::F256, trimd::sse::F128>::create(meta, reader, memRes)
49 Ветка препроцессора — #ifdef RL_BUILD_WITH_NEON
50   Если ((config.calculationType == CalculationType::NEON) || (config.calculationType == CalculationType::AnyVector))
51     Возвращает rbf::cpu::Factory<StorageValueType, trimd::neon::F256, trimd::neon::F128>::create(meta, reader, memRes)
54 Возвращает rbf::cpu::Factory<float, trimd::scalar::F256, trimd::scalar::F128>::create(meta, reader, memRes)
```

<a id="sym-90555"></a>

## rl4::RBFBehaviorFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorFactory.cpp, строка 57 · function

```
RBFBehavior::Pointer rl4::RBFBehaviorFactory::create(const Configuration & config,RigMetadata * meta,const dna::Reader * reader,MemoryResource * memRes)
```

AST · строки 57–70

```
61 Объявляет — auto moduleFactory = UniqueInstance<RBFBehavior>::with(memRes);
62 Если (!config.loadRBFBehavior || (meta->lodCount == 0u) || (meta->rbfSolverCount == 0u) || (meta->rbfControlCount == 0u))
63   Вызывает meta->pushBackEvaluator(EvaluatorType::Null)
64   Объявляет — auto evaluator = UniqueInstance<RBFBehaviorNullEvaluator, RBFBehaviorEvaluator>::with(memRes).create();
65   Возвращает moduleFactory.create(std::move(evaluator))
68 Вызывает meta->pushBackEvaluator(EvaluatorType::Concrete)
69 Возвращает moduleFactory.create(createRBFEvaluator(config, meta, reader, memRes))
```

<a id="sym-90556"></a>

## rl4::RBFBehaviorFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorFactory.cpp, строка 72 · function

```
RBFBehavior::Pointer rl4::RBFBehaviorFactory::create(const Configuration & config,RigMetadata * meta,MemoryResource * memRes)
```

AST · строки 72–84

```
73 Объявляет — auto moduleFactory = UniqueInstance<RBFBehavior>::with(memRes);
74 Объявляет — const EvaluatorType type = meta->popFrontEvaluator();
76 Если (type == EvaluatorType::Null)
77   Вызывает meta->pushBackEvaluator(EvaluatorType::Null)
78   Объявляет — auto evaluator = UniqueInstance<RBFBehaviorNullEvaluator, RBFBehaviorEvaluator>::with(memRes).create();
79   Возвращает moduleFactory.create(std::move(evaluator))
82 Вызывает meta->pushBackEvaluator(EvaluatorType::Concrete)
83 Возвращает moduleFactory.create(createRBFEvaluator(config, meta, nullptr, memRes))
```

<a id="sym-90557"></a>

## rl4::RBFBehaviorFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorFactory.h, строка 14 · prototype

```
RBFBehavior::Pointer rl4::RBFBehaviorFactory::create(const Configuration & config,RigMetadata * meta,const dna::Reader * reader,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90555)

<a id="sym-90558"></a>

## rl4::RBFBehaviorFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorFactory.h, строка 18 · prototype

```
RBFBehavior::Pointer rl4::RBFBehaviorFactory::create(const Configuration & config,RigMetadata * meta,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90556)

<a id="sym-90559"></a>

## rl4::RBFBehaviorNullEvaluator::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorNullEvaluator.cpp, строка 9 · function

```
RBFBehaviorOutputInstance::Pointer rl4::RBFBehaviorNullEvaluator::createInstance(MemoryResource * instanceMemRes) const
```

AST · строки 9–11

```
10 Возвращает UniqueInstance<RBFBehaviorNullOutputInstance, RBFBehaviorOutputInstance>::with(instanceMemRes).create()
```

<a id="sym-90560"></a>

## rl4::RBFBehaviorNullEvaluator::getSolverIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorNullEvaluator.cpp, строка 13 · function

```
ConstArrayView<std::uint16_t> rl4::RBFBehaviorNullEvaluator::getSolverIndicesForLOD(std::uint16_t) const
```

AST · строки 13–15

```
14 Возвращает {}
```

<a id="sym-90561"></a>

## rl4::RBFBehaviorNullEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorNullEvaluator.cpp, строка 17 · function

```
void rl4::RBFBehaviorNullEvaluator::calculate(ControlsInputInstance *,RBFBehaviorOutputInstance *,std::uint16_t) const
```

AST · строки 17–20

```
19 Пустое тело функции.
```

<a id="sym-90562"></a>

## rl4::RBFBehaviorNullEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorNullEvaluator.cpp, строка 22 · function

```
void rl4::RBFBehaviorNullEvaluator::calculate(ControlsInputInstance *,RBFBehaviorOutputInstance *,std::uint16_t,std::uint16_t) const
```

AST · строки 22–26

```
25 Пустое тело функции.
```

<a id="sym-90563"></a>

## rl4::RBFBehaviorNullEvaluator::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorNullEvaluator.cpp, строка 28 · function

```
void rl4::RBFBehaviorNullEvaluator::load(terse::BinaryInputArchive<BoundedIOStream> &)
```

AST · строки 28–29

```
28 Пустое тело функции.
```

<a id="sym-90564"></a>

## rl4::RBFBehaviorNullEvaluator::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorNullEvaluator.cpp, строка 31 · function

```
void rl4::RBFBehaviorNullEvaluator::save(terse::BinaryOutputArchive<BoundedIOStream> &)
```

AST · строки 31–32

```
31 Пустое тело функции.
```

<a id="sym-90565"></a>

## rl4::RBFBehaviorNullEvaluator::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorNullEvaluator.h, строка 15 · prototype

```
RBFBehaviorOutputInstance::Pointer rl4::RBFBehaviorNullEvaluator::createInstance(MemoryResource * instanceMemRes) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90559)

<a id="sym-90566"></a>

## rl4::RBFBehaviorNullEvaluator::getSolverIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorNullEvaluator.h, строка 16 · prototype

```
ConstArrayView<std::uint16_t> rl4::RBFBehaviorNullEvaluator::getSolverIndicesForLOD(std::uint16_t) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90560)

<a id="sym-90567"></a>

## rl4::RBFBehaviorNullEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorNullEvaluator.h, строка 17 · prototype

```
void rl4::RBFBehaviorNullEvaluator::calculate(ControlsInputInstance *,RBFBehaviorOutputInstance *,std::uint16_t) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90561)

<a id="sym-90568"></a>

## rl4::RBFBehaviorNullEvaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorNullEvaluator.h, строка 20 · prototype

```
void rl4::RBFBehaviorNullEvaluator::calculate(ControlsInputInstance *,RBFBehaviorOutputInstance *,std::uint16_t,std::uint16_t) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90562)

<a id="sym-90569"></a>

## rl4::RBFBehaviorNullEvaluator::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorNullEvaluator.h, строка 24 · prototype

```
void rl4::RBFBehaviorNullEvaluator::load(terse::BinaryInputArchive<BoundedIOStream> &)
```

[Разбор связанной реализации](symbols-0091.md#sym-90563)

<a id="sym-90570"></a>

## rl4::RBFBehaviorNullEvaluator::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorNullEvaluator.h, строка 25 · prototype

```
void rl4::RBFBehaviorNullEvaluator::save(terse::BinaryOutputArchive<BoundedIOStream> &)
```

[Разбор связанной реализации](symbols-0091.md#sym-90564)

<a id="sym-90571"></a>

## rl4::RBFBehaviorNullOutputInstance::getInputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorNullOutputInstance.cpp, строка 7 · function

```
ArrayView<float> rl4::RBFBehaviorNullOutputInstance::getInputBuffer(std::uint16_t)
```

AST · строки 7–9

```
8 Возвращает {}
```

<a id="sym-90572"></a>

## rl4::RBFBehaviorNullOutputInstance::getIntermediateWeightsBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorNullOutputInstance.cpp, строка 11 · function

```
ArrayView<float> rl4::RBFBehaviorNullOutputInstance::getIntermediateWeightsBuffer(std::uint16_t)
```

AST · строки 11–13

```
12 Возвращает {}
```

<a id="sym-90573"></a>

## rl4::RBFBehaviorNullOutputInstance::getOutputWeightsBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorNullOutputInstance.cpp, строка 15 · function

```
ArrayView<float> rl4::RBFBehaviorNullOutputInstance::getOutputWeightsBuffer(std::uint16_t)
```

AST · строки 15–17

```
16 Возвращает {}
```

<a id="sym-90574"></a>

## rl4::RBFBehaviorNullOutputInstance::getInputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorNullOutputInstance.h, строка 11 · prototype

```
ArrayView<float> rl4::RBFBehaviorNullOutputInstance::getInputBuffer(std::uint16_t)
```

[Разбор связанной реализации](symbols-0091.md#sym-90571)

<a id="sym-90575"></a>

## rl4::RBFBehaviorNullOutputInstance::getIntermediateWeightsBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorNullOutputInstance.h, строка 12 · prototype

```
ArrayView<float> rl4::RBFBehaviorNullOutputInstance::getIntermediateWeightsBuffer(std::uint16_t)
```

[Разбор связанной реализации](symbols-0091.md#sym-90572)

<a id="sym-90576"></a>

## rl4::RBFBehaviorNullOutputInstance::getOutputWeightsBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorNullOutputInstance.h, строка 13 · prototype

```
ArrayView<float> rl4::RBFBehaviorNullOutputInstance::getOutputWeightsBuffer(std::uint16_t)
```

[Разбор связанной реализации](symbols-0091.md#sym-90573)

<a id="sym-90577"></a>

## rl4::RBFBehaviorOutputInstance::~RBFBehaviorOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorOutputInstance.cpp, строка 7 · prototype

```
rl4::RBFBehaviorOutputInstance::~RBFBehaviorOutputInstance()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90578"></a>

## rl4::RBFBehaviorOutputInstance::~RBFBehaviorOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorOutputInstance.h, строка 14 · prototype

```
rl4::RBFBehaviorOutputInstance::~RBFBehaviorOutputInstance()
```

[Разбор связанной реализации](symbols-0091.md#sym-90577)

<a id="sym-90579"></a>

## rl4::RBFBehaviorOutputInstance::getInputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorOutputInstance.h, строка 15 · prototype

```
ArrayView<float> rl4::RBFBehaviorOutputInstance::getInputBuffer(std::uint16_t solverIndex)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90580"></a>

## rl4::RBFBehaviorOutputInstance::getIntermediateWeightsBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorOutputInstance.h, строка 16 · prototype

```
ArrayView<float> rl4::RBFBehaviorOutputInstance::getIntermediateWeightsBuffer(std::uint16_t solverIndex)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90581"></a>

## rl4::RBFBehaviorOutputInstance::getOutputWeightsBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/RBFBehaviorOutputInstance.h, строка 17 · prototype

```
ArrayView<float> rl4::RBFBehaviorOutputInstance::getOutputWeightsBuffer(std::uint16_t solverIndex)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90582"></a>

## rl4::AdditiveRBFSolver::AdditiveRBFSolver

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/AdditiveRBFSolver.cpp, строка 7 · function

```
rl4::AdditiveRBFSolver::AdditiveRBFSolver(MemoryResource * memRes)
```

AST · строки 7–9

```
7 Инициализирует — : RBFSolver(memRes)
8 Пустое тело функции.
```

<a id="sym-90583"></a>

## rl4::AdditiveRBFSolver::AdditiveRBFSolver

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/AdditiveRBFSolver.cpp, строка 11 · function

```
rl4::AdditiveRBFSolver::AdditiveRBFSolver(const RBFSolverRecipe & recipe,MemoryResource * memRes)
```

AST · строки 11–13

```
11 Инициализирует — : RBFSolver(recipe, memRes)
12 Пустое тело функции.
```

<a id="sym-90584"></a>

## rl4::AdditiveRBFSolver::getSolverType

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/AdditiveRBFSolver.cpp, строка 15 · function

```
RBFSolverType rl4::AdditiveRBFSolver::getSolverType() const
```

AST · строки 15–17

```
16 Возвращает RBFSolverType::Additive
```

<a id="sym-90585"></a>

## rl4::AdditiveRBFSolver::solve

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/AdditiveRBFSolver.cpp, строка 19 · function

```
void rl4::AdditiveRBFSolver::solve(ArrayView<float> input,ArrayView<float>,ArrayView<float> outputWeights) const
```

AST · строки 19–24

```
20 Вызывает convertInput(input)
21 Вызывает getDistanceWeight(targets, input, outputWeights, radius)
23 Вызывает normalizeAndCutOff(outputWeights)
```

<a id="sym-90586"></a>

## rl4::AdditiveRBFSolver::AdditiveRBFSolver

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/AdditiveRBFSolver.h, строка 11 · prototype

```
rl4::AdditiveRBFSolver::AdditiveRBFSolver(MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90582)

<a id="sym-90587"></a>

## rl4::AdditiveRBFSolver::AdditiveRBFSolver

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/AdditiveRBFSolver.h, строка 12 · prototype

```
rl4::AdditiveRBFSolver::AdditiveRBFSolver(const RBFSolverRecipe & recipe,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90583)

<a id="sym-90588"></a>

## rl4::AdditiveRBFSolver::getSolverType

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/AdditiveRBFSolver.h, строка 14 · prototype

```
RBFSolverType rl4::AdditiveRBFSolver::getSolverType() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90584)

<a id="sym-90589"></a>

## rl4::AdditiveRBFSolver::solve

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/AdditiveRBFSolver.h, строка 15 · prototype

```
void rl4::AdditiveRBFSolver::solve(ArrayView<float> input,ArrayView<float> intermediateWeights,ArrayView<float> outputWeights) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90585)

<a id="sym-90590"></a>

## rl4::rbf::cpu::Evaluator::Evaluator

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/CPURBFBehaviorEvaluator.h, строка 34 · function

```
rl4::rbf::cpu::Evaluator::Evaluator(LODSpec<std::uint16_t> && lods_,SolverVectorType && solvers_,Matrix<std::uint16_t> && solverRawControlInputIndices_,Matrix<std::uint16_t> && solverRawControlOutputIndices_,Matrix<std::uint16_t> && solverPoseIndices_,Matrix<std::uint16_t> && poseInputControlIndices_,Matrix<std::uint16_t> && poseOutputControlIndices_,Matrix<float> && poseOutputControlWeights_,Vector<std::uint16_t> && inputCountPerSolver_,Vector<std::uint16_t> && targetCountPerSolver_,OutputInstance::Factory && instanceFactory_)
```

AST · строки 34–56

```
44 Инициализирует — : lods{std::move(lods_)}, solvers{std::move(solvers_)}, solverRawControlInputIndices{std::move(solverRawControlInputIndices_)}, solverRawControlOutputIndices{std::move(solverRawControlOutputIndices_)}, solverPoseIndices{std::move(solverPoseIndices_)}, poseInputControlIndices{std::move(poseInputControlIndices_)}, poseOutputControlIndices{std::move(poseOutputControlIndices_)}, poseOutputControlWeights{std::move(poseOutputControlWeights_)}, inputCountPerSolver{std::move(inputCountPerSolver_)}, targetCountPerSolver{std::move(targetCountPerSolver_)}, instanceFactory{std::move(instanceFactory_)}
55 Пустое тело функции.
```

<a id="sym-90591"></a>

## rl4::rbf::cpu::Evaluator::createInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/CPURBFBehaviorEvaluator.h, строка 58 · function

```
RBFBehaviorOutputInstance::Pointer rl4::rbf::cpu::Evaluator::createInstance(MemoryResource * instanceMemRes) const
```

Возвращает результат instanceFactory с аргументами inputCountPerSolver, targetCountPerSolver, instanceMemRes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–60

```
59 Возвращает instanceFactory(inputCountPerSolver, targetCountPerSolver, instanceMemRes)
```

<a id="sym-90592"></a>

## rl4::rbf::cpu::Evaluator::getSolverIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/CPURBFBehaviorEvaluator.h, строка 62 · function

```
ConstArrayView<std::uint16_t> rl4::rbf::cpu::Evaluator::getSolverIndicesForLOD(std::uint16_t lod) const
```

AST · строки 62–65

```
63 Вызывает assert(lod < lods.indicesPerLOD.size())
64 Возвращает lods.indicesPerLOD[lod]
```

<a id="sym-90593"></a>

## rl4::rbf::cpu::Evaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/CPURBFBehaviorEvaluator.h, строка 67 · function

```
void rl4::rbf::cpu::Evaluator::calculate(std::uint16_t solverIndex,ArrayView<float> rawControls,ArrayView<float> inputBuffer,ArrayView<float> intermediateWeightsBuffer,ArrayView<float> outputWeightsBuffer) const
```

AST · строки 67–107

```
73 Вызывает assert(solverIndex < solvers.size())
74 Объявляет — const auto& rawControlInputIndices = solverRawControlInputIndices[solverIndex];
75 Объявляет — const auto& rawControlOutputIndices = solverRawControlOutputIndices[solverIndex];
76 Объявляет — const auto& poseIndices = solverPoseIndices[solverIndex];
77 Объявляет — const auto poseCount = poseIndices.size();
78 Объявляет — const auto rawControlInputCount = rawControlInputIndices.size();
80 Перебор — for (const auto outputIndex : rawControlOutputIndices)
81   Записывает в rawControls[outputIndex] значение 0.0f
84 Цикл — for (std::uint16_t i = {}; i < rawControlInputCount; ++i)
85   Объявляет — const std::uint16_t ri = rawControlInputIndices[i];
86   Записывает в inputBuffer[i] значение rawControls[ri]
89 Вызывает solvers[solverIndex]->solve(inputBuffer, intermediateWeightsBuffer, outputWeightsBuffer)
91 Цикл — for (std::uint16_t i = {}; i < poseCount; ++i)
92   Объявляет — const std::uint16_t pi = poseIndices[i];
93   Объявляет — const auto& inputControlIndices = poseInputControlIndices[pi];
94   Объявляет — const auto& outputControlIndices = poseOutputControlIndices[pi];
95   Объявляет — const auto& outputControlWeights = poseOutputControlWeights[pi];
96   Вызывает assert(outputControlIndices.size() == outputControlWeights.size())
98   Объявляет — float inputWeight = 1.0f;
99   Перебор — for (const auto inputControlIndex : inputControlIndices)
100     Обновляет inputWeight операцией *= с rawControls[inputControlIndex]
103   Цикл — for (std::uint16_t ci = 0u; ci < outputControlIndices.size(); ci++)
104     Обновляет rawControls[outputControlIndices[ci]] операцией += с outputControlWeights[ci] * outputWeightsBuffer[i] * inputWeight
```

<a id="sym-90594"></a>

## rl4::rbf::cpu::Evaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/CPURBFBehaviorEvaluator.h, строка 109 · function

```
void rl4::rbf::cpu::Evaluator::calculate(ControlsInputInstance * inputs,RBFBehaviorOutputInstance * intermediateOutputs,std::uint16_t lod) const
```

AST · строки 109–123

```
112 Вызывает assert(lod < lods.indicesPerLOD.size())
113 Объявляет — const auto& solverIndices = lods.indicesPerLOD[lod];
114 Объявляет — auto rawControls = inputs->getInputBuffer();
115 Объявляет — auto outputInstance = static_cast<OutputInstance*>(intermediateOutputs);
116 Перебор — for (const auto solverIndex : solverIndices)
117   Вызывает assert(solverIndex < solvers.size())
118   Объявляет — auto inputBuffer = outputInstance->getInputBuffer(solverIndex);
119   Объявляет — auto intermediateWeightsBuffer = outputInstance->getIntermediateWeightsBuffer(solverIndex);
120   Объявляет — auto outputWeightsBuffer = outputInstance->getOutputWeightsBuffer(solverIndex);
121   Вызывает calculate(solverIndex, rawControls, inputBuffer, intermediateWeightsBuffer, outputWeightsBuffer)
```

<a id="sym-90595"></a>

## rl4::rbf::cpu::Evaluator::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/CPURBFBehaviorEvaluator.h, строка 125 · function

```
void rl4::rbf::cpu::Evaluator::calculate(ControlsInputInstance * inputs,RBFBehaviorOutputInstance * intermediateOutputs,std::uint16_t lod,std::uint16_t solverIndex) const
```

AST · строки 125–138

```
129 Вызывает assert(lod < lods.indicesPerLOD.size())
130 Вызывает static_cast<void>(lod)
131 Вызывает assert(solverIndex < solvers.size())
132 Объявляет — auto rawControls = inputs->getInputBuffer();
133 Объявляет — auto outputInstance = static_cast<OutputInstance*>(intermediateOutputs);
134 Объявляет — auto inputBuffer = outputInstance->getInputBuffer(solverIndex);
135 Объявляет — auto intermediateWeightsBuffer = outputInstance->getIntermediateWeightsBuffer(solverIndex);
136 Объявляет — auto outputWeightsBuffer = outputInstance->getOutputWeightsBuffer(solverIndex);
137 Вызывает calculate(solverIndex, rawControls, inputBuffer, intermediateWeightsBuffer, outputWeightsBuffer)
```

<a id="sym-90596"></a>

## rl4::rbf::cpu::Evaluator::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/CPURBFBehaviorEvaluator.h, строка 140 · function

```
void rl4::rbf::cpu::Evaluator::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

AST · строки 140–166

```
141 Вызывает archive(lods)
142 Объявляет — std::size_t solverCount;
143 Вызывает archive(solverCount)
144 Вызывает solvers.reserve(solverCount)
146 Объявляет — auto memRes = solvers.get_allocator().getMemoryResource();
148 Цикл — for (std::size_t i = 0u; i < solverCount; ++i)
149   Объявляет — dna::RBFSolverType solverType;
150   Вызывает archive(solverType)
151   Если (solverType == dna::RBFSolverType::Additive)
152     Вызывает solvers.emplace_back(UniqueInstance<AdditiveRBFSolver, RBFSolver>::with(memRes).create(memRes))
153   Иначе
153     Если (solverType == dna::RBFSolverType::Interpolative)
154       Вызывает solvers.push_back(UniqueInstance<InterpolativeRBFSolver, RBFSolver>::with(memRes).create(memRes))
156   Вызывает solvers[i]->load(archive)
158 Вызывает archive(solverRawControlInputIndices)
159 Вызывает archive(solverRawControlOutputIndices)
160 Вызывает archive(solverPoseIndices)
161 Вызывает archive(poseInputControlIndices)
162 Вызывает archive(poseOutputControlIndices)
163 Вызывает archive(poseOutputControlWeights)
164 Вызывает archive(inputCountPerSolver)
165 Вызывает archive(targetCountPerSolver)
```

<a id="sym-90597"></a>

## rl4::rbf::cpu::Evaluator::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/CPURBFBehaviorEvaluator.h, строка 168 · function

```
void rl4::rbf::cpu::Evaluator::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

AST · строки 168–185

```
169 Вызывает archive(lods)
170 Объявляет — std::size_t solverCount = solvers.size();
171 Вызывает archive(solverCount)
172 Перебор — for (auto& solver : solvers)
173   Объявляет — dna::RBFSolverType solverType = solver->getSolverType();
174   Вызывает archive(solverType)
175   Вызывает solver->save(archive)
177 Вызывает archive(solverRawControlInputIndices)
178 Вызывает archive(solverRawControlOutputIndices)
179 Вызывает archive(solverPoseIndices)
180 Вызывает archive(poseInputControlIndices)
181 Вызывает archive(poseOutputControlIndices)
182 Вызывает archive(poseOutputControlWeights)
183 Вызывает archive(inputCountPerSolver)
184 Вызывает archive(targetCountPerSolver)
```

<a id="sym-90598"></a>

## rl4::rbf::cpu::Factory::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/CPURBFBehaviorFactory.h, строка 27 · function

```
RBFBehaviorEvaluator::Pointer rl4::rbf::cpu::Factory::create(RigMetadata * meta,const dna::Reader * reader,MemoryResource * memRes)
```

AST · строки 27–145

```
28 Вызывает RL_UNUSED(meta)
29 Объявляет — Vector<RBFSolver::Pointer> solvers{memRes};
30 Объявляет — Vector<std::uint16_t> inputCountPerSolver{memRes};
31 Объявляет — Vector<std::uint16_t> targetCountPerSolver{memRes};
32 Объявляет — Matrix<std::uint16_t> solverRawControlInputIndices{memRes};
33 Объявляет — Matrix<std::uint16_t> solverRawControlOutputIndices{memRes};
34 Объявляет — Matrix<std::uint16_t> solverPoseIndices{memRes};
35 Объявляет — Matrix<std::uint16_t> poseInputControlIndices{memRes};
36 Объявляет — Matrix<std::uint16_t> poseOutputControlIndices{memRes};
37 Объявляет — Matrix<float> poseOutputControlWeights{memRes};
39 Объявляет — auto instanceFactory = [](ConstArrayView<std::uint16_t> inputCounts, ConstArrayView<std::uint16_t> targetCounts, MemoryResource* instanceMemRes) { using OutputInstancePointer = UniqueInstance<OutputInstance, RBFBehaviorOutputInstance>; return OutputInstancePointer::with(instanceMemRes).create(inputCounts, targetCounts, instanceMemRes); };
45 Объявляет — auto factory = UniqueInstance<Evaluator<T, TF256, TF128>, RBFBehaviorEvaluator>::with(memRes);
47 Если (reader == nullptr)
48   Возвращает factory.create(LODSpec<std::uint16_t>{memRes}, std::move(solvers), std::move(solverRawControlInputIndices), std::move(solverRawControlOutputIndices), std::move(solverPoseIndices), std::move(poseInputControlIndices), std::move(poseOutputControlIndices), std::move(poseOutputControlWeights), std::move(inputCountPerSolver), std::move(targetCountPerSolver), std::move(instanceFactory))
61 Объявляет — auto lods = computeLODs(reader, memRes);
62 Вызывает solvers.reserve(lods.count)
63 Вызывает inputCountPerSolver.reserve(lods.count)
64 Вызывает targetCountPerSolver.reserve(lods.count)
65 Вызывает solverRawControlInputIndices.resize(lods.count)
66 Вызывает solverRawControlOutputIndices.resize(lods.count)
67 Вызывает solverPoseIndices.resize(lods.count)
69 Объявляет — RBFSolverRecipe recipe{};
70 Объявляет — Vector<float> targetScales{memRes};
71 Объявляет — const auto rotationUnit = reader->getRotationUnit();
72 Объявляет — std::function<float(float)> angConv;
73 Если (rotationUnit == dna::RotationUnit::degrees)
74   Записывает в angConv значение [](float angle) { return tdm::frad{tdm::fdeg{angle}}.value; }
75 Иначе
76   Записывает в angConv значение [](float angle) { return tdm::frad{angle}.value; }
78 Цикл — for (std::uint16_t solverIndex = {}; solverIndex < lods.count; ++solverIndex)
79   Записывает в recipe.solverType значение reader->getRBFSolverType(solverIndex)
80   Записывает в recipe.distanceMethod значение reader->getRBFSolverDistanceMethod(solverIndex)
81   Записывает в recipe.weightFunction значение reader->getRBFSolverFunctionType(solverIndex)
82   Записывает в recipe.normalizeMethod значение reader->getRBFSolverNormalizeMethod(solverIndex)
83   Записывает в recipe.twistAxis значение reader->getRBFSolverTwistAxis(solverIndex)
84   Записывает в recipe.isAutomaticRadius значение reader->getRBFSolverAutomaticRadius(solverIndex) == dna::AutomaticRadius::On
85   Записывает в recipe.radius значение angConv(reader->getRBFSolverRadius(solverIndex))
86   Записывает в recipe.weightThreshold значение reader->getRBFSolverWeightThreshold(solverIndex)
88   Объявляет — const auto rawControlIndices = reader->getRBFSolverRawControlIndices(solverIndex);
89   Вызывает solverRawControlInputIndices[solverIndex].assign(rawControlIndices.begin(), rawControlIndices.end())
90   Объявляет — const auto solverInputCount = static_cast<std::uint16_t>(rawControlIndices.size());
91   Вызывает inputCountPerSolver.push_back(solverInputCount)
92   Записывает в recipe.rawControlCount значение solverInputCount
94   Объявляет — const auto poseIndices = reader->getRBFSolverPoseIndices(solverIndex);
95   Вызывает solverPoseIndices[solverIndex].assign(poseIndices.begin(), poseIndices.end())
97   Объявляет — auto& solverOutputIndices = solverRawControlOutputIndices[solverIndex];
98   Вызывает solverOutputIndices.reserve(poseIndices.size())
99   Перебор — for (const auto poseIndex : poseIndices)
100     Объявляет — const auto poseOutputIndices = reader->getRBFPoseOutputControlIndices(poseIndex);
101     Вызывает solverOutputIndices.insert(solverOutputIndices.end(), poseOutputIndices.begin(), poseOutputIndices.end())
103   Вызывает std::sort(solverOutputIndices.begin(), solverOutputIndices.end())
104   Вызывает solverOutputIndices.erase(std::unique(solverOutputIndices.begin(), solverOutputIndices.end()), solverOutputIndices.end())
107   Объявляет — const auto targetCount = static_cast<std::uint16_t>(poseIndices.size());
108   Вызывает targetCountPerSolver.push_back(targetCount)
110   Вызывает targetScales.resize(targetCount)
111   Цикл — for (std::uint16_t i = 0u; i < targetCount; ++i)
112     Записывает в targetScales[i] значение reader->getRBFPoseScale(poseIndices[i])
114   Записывает в recipe.targetValues значение reader->getRBFSolverRawControlValues(solverIndex)
115   Записывает в recipe.targetScales значение targetScales
117   Объявляет — auto solver = RBFSolver::create(recipe, memRes);
118   Вызывает solvers.emplace_back(std::move(solver))
120 Объявляет — const auto poseCount = reader->getRBFPoseCount();
121 Вызывает poseInputControlIndices.resize(poseCount)
122 Вызывает poseOutputControlIndices.resize(poseCount)
123 Вызывает poseOutputControlWeights.resize(poseCount)
125 Цикл — for (std::uint16_t poseIndex = {}; poseIndex < poseCount; ++poseIndex)
126   Объявляет — const auto inputControlIndices = reader->getRBFPoseInputControlIndices(poseIndex);
127   Объявляет — const auto outputControlIndices = reader->getRBFPoseOutputControlIndices(poseIndex);
128   Объявляет — const auto outputControlWeights = reader->getRBFPoseOutputControlWeights(poseIndex);
129   Вызывает poseInputControlIndices[poseIndex].assign(inputControlIndices.begin(), inputControlIndices.end())
130   Вызывает poseOutputControlIndices[poseIndex].assign(outputControlIndices.begin(), outputControlIndices.end())
131   Вызывает poseOutputControlWeights[poseIndex].assign(outputControlWeights.begin(), outputControlWeights.end())
134 Возвращает factory.create(std::move(lods), std::move(solvers), std::move(solverRawControlInputIndices), std::move(solverRawControlOutputIndices), std::move(solverPoseIndices), std::move(poseInputControlIndices), std::move(poseOutputControlIndices), std::move(poseOutputControlWeights), std::move(inputCountPerSolver), std::move(targetCountPerSolver), std::move(instanceFactory))
```

<a id="sym-90599"></a>

## rl4::rbf::cpu::Factory::create::__anon95f5aa830102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/CPURBFBehaviorFactory.h, строка 41 · function

```
rl4::rbf::cpu::Factory::create::__anon95f5aa830102(ConstArrayView<std::uint16_t> inputCounts, ConstArrayView<std::uint16_t> targetCounts, MemoryResource* instanceMemRes)
```

Лямбда AST · строки 41–44

```
39 Захват лямбды — []
42 Операция — using OutputInstancePointer = UniqueInstance<OutputInstance, RBFBehaviorOutputInstance>;
43 Возвращает OutputInstancePointer::with(instanceMemRes).create(inputCounts, targetCounts, instanceMemRes)
```

<a id="sym-90600"></a>

## rl4::rbf::cpu::Factory::create::__anon95f5aa830202

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/CPURBFBehaviorFactory.h, строка 74 · function

```
rl4::rbf::cpu::Factory::create::__anon95f5aa830202(float angle)
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — []
74 Возвращает tdm::frad{tdm::fdeg{angle}}.value
```

<a id="sym-90601"></a>

## rl4::rbf::cpu::Factory::create::__anon95f5aa830302

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/CPURBFBehaviorFactory.h, строка 76 · function

```
rl4::rbf::cpu::Factory::create::__anon95f5aa830302(float angle)
```

Лямбда AST · строки 76–76

```
76 Захват лямбды — []
76 Возвращает tdm::frad{angle}.value
```

<a id="sym-90602"></a>

## rl4::rbf::cpu::Factory::computeLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/CPURBFBehaviorFactory.h, строка 148 · function

```
LODSpec<std::uint16_t> rl4::rbf::cpu::Factory::computeLODs(const dna::RBFBehaviorReader * reader,MemoryResource * memRes)
```

AST · строки 148–158

```
149 Объявляет — LODSpec<std::uint16_t> lods{memRes};
150 Объявляет — const auto lodCount = reader->getLODCount();
151 Вызывает lods.indicesPerLOD.resize(lodCount)
152 Цикл — for (std::uint16_t lod = {}; lod < lodCount; ++lod)
153   Объявляет — const auto solverIndices = reader->getRBFSolverIndicesForLOD(lod);
154   Вызывает lods.indicesPerLOD[lod].assign(solverIndices.begin(), solverIndices.end())
156 Записывает в lods.count значение reader->getRBFSolverCount()
157 Возвращает lods
```

<a id="sym-90603"></a>

## rl4::rbf::cpu::OutputInstance::OutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/CPURBFBehaviorOutputInstance.cpp, строка 13 · function

```
rl4::rbf::cpu::OutputInstance::OutputInstance(ConstArrayView<std::uint16_t> inputCountPerSolver,ConstArrayView<std::uint16_t> targetCountPerSolver,MemoryResource * memRes)
```

AST · строки 13–30

```
15 Инициализирует — : inputBuffers{memRes}, intermediateWeightsBuffers{memRes}, outputWeightsBuffers{memRes}
20 Вызывает assert(inputCountPerSolver.size() == targetCountPerSolver.size())
21 Объявляет — const auto solverCount = static_cast<std::uint16_t>(targetCountPerSolver.size());
22 Вызывает inputBuffers.resize(solverCount)
23 Вызывает intermediateWeightsBuffers.resize(solverCount)
24 Вызывает outputWeightsBuffers.resize(solverCount)
25 Цикл — for (std::uint16_t solverIndex = {}; solverIndex < solverCount; ++solverIndex)
26   Вызывает inputBuffers[solverIndex].resize(inputCountPerSolver[solverIndex])
27   Вызывает intermediateWeightsBuffers[solverIndex].resize(targetCountPerSolver[solverIndex])
28   Вызывает outputWeightsBuffers[solverIndex].resize(targetCountPerSolver[solverIndex])
```

<a id="sym-90604"></a>

## rl4::rbf::cpu::OutputInstance::getInputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/CPURBFBehaviorOutputInstance.cpp, строка 32 · function

```
ArrayView<float> rl4::rbf::cpu::OutputInstance::getInputBuffer(std::uint16_t solverIndex)
```

Возвращает результат индексирования inputBuffers значением solverIndex. Проверка допустимости индекса внутри оператора [] зависит от типа inputBuffers.

AST · строки 32–34

```
33 Возвращает inputBuffers[solverIndex]
```

<a id="sym-90605"></a>

## rl4::rbf::cpu::OutputInstance::getIntermediateWeightsBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/CPURBFBehaviorOutputInstance.cpp, строка 36 · function

```
ArrayView<float> rl4::rbf::cpu::OutputInstance::getIntermediateWeightsBuffer(std::uint16_t solverIndex)
```

Возвращает результат индексирования intermediateWeightsBuffers значением solverIndex. Проверка допустимости индекса внутри оператора [] зависит от типа intermediateWeightsBuffers.

AST · строки 36–38

```
37 Возвращает intermediateWeightsBuffers[solverIndex]
```

<a id="sym-90606"></a>

## rl4::rbf::cpu::OutputInstance::getOutputWeightsBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/CPURBFBehaviorOutputInstance.cpp, строка 40 · function

```
ArrayView<float> rl4::rbf::cpu::OutputInstance::getOutputWeightsBuffer(std::uint16_t solverIndex)
```

Возвращает результат индексирования outputWeightsBuffers значением solverIndex. Проверка допустимости индекса внутри оператора [] зависит от типа outputWeightsBuffers.

AST · строки 40–42

```
41 Возвращает outputWeightsBuffers[solverIndex]
```

<a id="sym-90607"></a>

## rl4::rbf::cpu::OutputInstance::OutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/CPURBFBehaviorOutputInstance.h, строка 28 · prototype

```
rl4::rbf::cpu::OutputInstance::OutputInstance(ConstArrayView<std::uint16_t> inputCountPerSolver,ConstArrayView<std::uint16_t> targetCountPerSolver,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90603)

<a id="sym-90608"></a>

## rl4::rbf::cpu::OutputInstance::getInputBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/CPURBFBehaviorOutputInstance.h, строка 31 · prototype

```
ArrayView<float> rl4::rbf::cpu::OutputInstance::getInputBuffer(std::uint16_t solverIndex)
```

[Разбор связанной реализации](symbols-0091.md#sym-90604)

<a id="sym-90609"></a>

## rl4::rbf::cpu::OutputInstance::getIntermediateWeightsBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/CPURBFBehaviorOutputInstance.h, строка 32 · prototype

```
ArrayView<float> rl4::rbf::cpu::OutputInstance::getIntermediateWeightsBuffer(std::uint16_t solverIndex)
```

[Разбор связанной реализации](symbols-0091.md#sym-90605)

<a id="sym-90610"></a>

## rl4::rbf::cpu::OutputInstance::getOutputWeightsBuffer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/CPURBFBehaviorOutputInstance.h, строка 33 · prototype

```
ArrayView<float> rl4::rbf::cpu::OutputInstance::getOutputWeightsBuffer(std::uint16_t solverIndex)
```

[Разбор связанной реализации](symbols-0091.md#sym-90606)

<a id="sym-90611"></a>

## rl4::__anon9d26470f0111::decompose

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/InterpolativeRBFSolver.cpp, строка 17 · function

```
bool rl4::__anon9d26470f0111::decompose(Matrix<float> & a,Vector<std::size_t> & permute)
```

AST · строки 17–81

```
18 Объявляет — constexpr float absmin = 1.0e-20f;
20 Объявляет — Vector<float> scale{a.size(), {}, permute.get_allocator()};
22 Цикл — for (std::size_t i = {}; i < a.size(); ++i)
23   Объявляет — float rowMax = {};
24   Цикл — for (std::size_t j = {}; j < a.size(); ++j)
25     Записывает в rowMax значение std::max(rowMax, std::abs(a[i][j]))
28   Если (rowMax == 0.0f)
29     Возвращает false
31   Записывает в scale[i] значение 1.0f / rowMax
34 Цикл — for (std::size_t j = {}; j < a.size(); ++j)
35   Цикл — for (std::size_t i = {}; i < j; ++i)
36     Объявляет — float sum = a[i][j];
37     Цикл — for (std::size_t k = {}; k < i; ++k)
38       Обновляет sum операцией -= с a[i][k] * a[k][j]
40     Записывает в a[i][j] значение sum
43   Объявляет — std::size_t iMax = {};
44   Объявляет — float colMax = {};
45   Цикл — for (std::size_t i = j; i < a.size(); ++i)
46     Объявляет — float sum = a[i][j];
47     Цикл — for (std::size_t k = {}; k < j; ++k)
48       Обновляет sum операцией -= с a[i][k] * a[k][j]
50     Записывает в a[i][j] значение sum
52     Объявляет — const float temp = scale[i] * std::abs(sum);
53     Если (temp >= colMax)
54       Записывает в colMax значение temp
55       Записывает в iMax значение i
59   Если (j != iMax)
60     Цикл — for (std::size_t k = {}; k < a.size(); ++k)
61       Вызывает std::swap(a[iMax][k], a[j][k])
63     Записывает в scale[iMax] значение scale[j]
66   Записывает в permute[j] значение iMax
68   Если (a[j][j] == 0.0f)
69     Записывает в a[j][j] значение absmin
72   Если (j != (a.size() - 1))
73     Объявляет — const float temp = 1.0f / a[j][j];
74     Цикл — for (std::size_t i = j + 1; i < a.size(); ++i)
75       Обновляет a[i][j] операцией *= с temp
80 Возвращает true
```

<a id="sym-90612"></a>

## rl4::__anon9d26470f0111::substitute

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/InterpolativeRBFSolver.cpp, строка 83 · function

```
void rl4::__anon9d26470f0111::substitute(const Matrix<float> & a,const Vector<std::size_t> & permute,Vector<float> & b)
```

AST · строки 83–107

```
84 Объявляет — std::size_t ii = {};
85 Цикл — for (std::size_t i = {}; i < a.size(); ++i)
86   Объявляет — const std::size_t ip = permute[i];
87   Объявляет — float sum = b[ip];
88   Записывает в b[ip] значение b[i]
89   Если (ii)
90     Цикл — for (std::size_t j = (ii - 1); j < i; ++j)
91       Обновляет sum операцией -= с a[i][j] * b[j]
93   Иначе
93     Если (sum != 0.0f)
94       Записывает в ii значение i + 1
96   Записывает в b[i] значение sum
99 Цикл — for (std::size_t ipo = a.size(); ipo > 0; --ipo)
100   Объявляет — const std::size_t i = ipo - 1;
101   Объявляет — float sum = b[i];
102   Цикл — for (std::size_t j = i + 1; j < a.size(); ++j)
103     Обновляет sum операцией -= с a[i][j] * b[j]
105   Записывает в b[i] значение sum / a[i][i]
```

<a id="sym-90613"></a>

## rl4::__anon9d26470f0111::invert

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/InterpolativeRBFSolver.cpp, строка 109 · function

```
void rl4::__anon9d26470f0111::invert(Matrix<float> & m)
```

AST · строки 109–125

```
110 Объявляет — Vector<std::size_t> permute{m.size(), {}, m.get_allocator()};
111 Если (!decompose(m, permute))
112   Завершает вызов без значения
115 Объявляет — Matrix<float> inv{m.size(), Vector<float>{m.size(), {}, m.get_allocator()}, m.get_allocator()};
116 Цикл — for (std::size_t j = {}; j < m.size(); ++j)
117   Объявляет — Vector<float> col{m.size(), {}, m.get_allocator()};
118   Записывает в col[j] значение 1.0f
119   Вызывает substitute(m, permute, col)
120   Цикл — for (std::size_t i = {}; i < m.size(); ++i)
121     Записывает в inv[i][j] значение col[i]
124 Записывает в m значение std::move(inv)
```

<a id="sym-90614"></a>

## rl4::__anon9d26470f0111::buildCoefficients

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/InterpolativeRBFSolver.cpp, строка 127 · function

```
void rl4::__anon9d26470f0111::buildCoefficients(const AlignedMatrix<float> & targets,const RBFSolver::DistanceWeightFun & getDistanceWeight,float radius,Matrix<float> & coefficients)
```

AST · строки 127–152

```
131 Объявляет — const auto targetCount = targets.size();
135 Цикл — for (std::size_t i = {}; i < targetCount; ++i)
137   Объявляет — ArrayView<float> outputWeights{coefficients[i].data() + i, coefficients[i].size() - i};
138   Объявляет — const auto& curTarget = targets[i];
139   Объявляет — ConstArrayView<AlignedVector<float>> targetView{targets.data() + i, targetCount - i};
140   Если (targetView.size() > 0ul)
141     Вызывает getDistanceWeight(targetView, curTarget, outputWeights, radius)
144   Цикл — for (std::size_t j = i + 1ul; j < targetCount; ++j)
145     Записывает в coefficients[j][i] значение coefficients[i][j]
151 Вызывает invert(coefficients)
```

<a id="sym-90615"></a>

## rl4::InterpolativeRBFSolver::InterpolativeRBFSolver

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/InterpolativeRBFSolver.cpp, строка 156 · function

```
rl4::InterpolativeRBFSolver::InterpolativeRBFSolver(MemoryResource * memRes)
```

AST · строки 156–159

```
156 Инициализирует — : RBFSolver(memRes), coefficients{memRes}
158 Пустое тело функции.
```

<a id="sym-90616"></a>

## rl4::InterpolativeRBFSolver::InterpolativeRBFSolver

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/InterpolativeRBFSolver.cpp, строка 161 · function

```
rl4::InterpolativeRBFSolver::InterpolativeRBFSolver(const RBFSolverRecipe & recipe,MemoryResource * memRes)
```

AST · строки 161–167

```
161 Инициализирует — : RBFSolver(recipe, memRes), coefficients{memRes}
164 Объявляет — const auto targetCount = targets.size();
165 Записывает в coefficients значение Matrix<float>{targetCount, Vector<float>{targetCount, 0.0f, memRes}, memRes}
166 Вызывает buildCoefficients(targets, getDistanceWeight, radius, coefficients)
```

<a id="sym-90617"></a>

## rl4::InterpolativeRBFSolver::getSolverType

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/InterpolativeRBFSolver.cpp, строка 169 · function

```
RBFSolverType rl4::InterpolativeRBFSolver::getSolverType() const
```

AST · строки 169–171

```
170 Возвращает RBFSolverType::Interpolative
```

<a id="sym-90618"></a>

## rl4::InterpolativeRBFSolver::solve

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/InterpolativeRBFSolver.cpp, строка 173 · function

```
void rl4::InterpolativeRBFSolver::solve(ArrayView<float> input,ArrayView<float> intermediateWeights,ArrayView<float> outputWeights) const
```

AST · строки 173–189

```
176 Вызывает convertInput(input)
177 Объявляет — const std::size_t targetSize = targets.size();
178 Вызывает getDistanceWeight(targets, input, intermediateWeights, radius)
180 Цикл — for (std::size_t i = {}; i < targetSize; ++i)
181   Объявляет — float weight = 0.0f;
182   Объявляет — const auto& targetCoeff = coefficients[i];
183   Цикл — for (std::size_t j = {}; j < targetSize; ++j)
184     Обновляет weight операцией += с targetCoeff[j] * intermediateWeights[j]
186   Записывает в outputWeights[i] значение extd::clamp(weight, 0.0f, 1.0f)
188 Вызывает normalizeAndCutOff(outputWeights)
```

<a id="sym-90619"></a>

## rl4::InterpolativeRBFSolver::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/InterpolativeRBFSolver.cpp, строка 191 · function

```
void rl4::InterpolativeRBFSolver::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

AST · строки 191–199

```
192 Вызывает RBFSolver::load(archive)
193 Вызывает archive(coefficients)
196 Если (distanceMethod == RBFDistanceMethod::TwistAngle)
197   Вызывает buildCoefficients(targets, getDistanceWeight, radius, coefficients)
```

<a id="sym-90620"></a>

## rl4::InterpolativeRBFSolver::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/InterpolativeRBFSolver.cpp, строка 201 · function

```
void rl4::InterpolativeRBFSolver::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

AST · строки 201–204

```
202 Вызывает RBFSolver::save(archive)
203 Вызывает archive(coefficients)
```

<a id="sym-90621"></a>

## rl4::InterpolativeRBFSolver::getCoefficients

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/InterpolativeRBFSolver.cpp, строка 206 · function

```
const Matrix<float> & rl4::InterpolativeRBFSolver::getCoefficients() const
```

Границы Ctags · строки 206–208

```
207 Возвращает coefficients
```

<a id="sym-90622"></a>

## rl4::InterpolativeRBFSolver::InterpolativeRBFSolver

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/InterpolativeRBFSolver.h, строка 11 · prototype

```
rl4::InterpolativeRBFSolver::InterpolativeRBFSolver(const RBFSolverRecipe & recipe,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90616)

<a id="sym-90623"></a>

## rl4::InterpolativeRBFSolver::InterpolativeRBFSolver

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/InterpolativeRBFSolver.h, строка 12 · prototype

```
rl4::InterpolativeRBFSolver::InterpolativeRBFSolver(MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90615)

<a id="sym-90624"></a>

## rl4::InterpolativeRBFSolver::getSolverType

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/InterpolativeRBFSolver.h, строка 14 · prototype

```
RBFSolverType rl4::InterpolativeRBFSolver::getSolverType() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90617)

<a id="sym-90625"></a>

## rl4::InterpolativeRBFSolver::solve

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/InterpolativeRBFSolver.h, строка 15 · prototype

```
void rl4::InterpolativeRBFSolver::solve(ArrayView<float> input,ArrayView<float> intermediateWeights,ArrayView<float> outputWeights) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90618)

<a id="sym-90626"></a>

## rl4::InterpolativeRBFSolver::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/InterpolativeRBFSolver.h, строка 16 · prototype

```
void rl4::InterpolativeRBFSolver::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

[Разбор связанной реализации](symbols-0091.md#sym-90619)

<a id="sym-90627"></a>

## rl4::InterpolativeRBFSolver::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/InterpolativeRBFSolver.h, строка 17 · prototype

```
void rl4::InterpolativeRBFSolver::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

[Разбор связанной реализации](symbols-0091.md#sym-90620)

<a id="sym-90628"></a>

## rl4::InterpolativeRBFSolver::getCoefficients

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/InterpolativeRBFSolver.h, строка 19 · prototype

```
const Matrix<float> & rl4::InterpolativeRBFSolver::getCoefficients() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90621)

<a id="sym-90629"></a>

## rl4::__anond462b7e90111::pow

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 27 · prototype

```
float rl4::__anond462b7e90111::pow(float base)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0091.md#sym-90630) · [вариант 2](symbols-0091.md#sym-90631)

<a id="sym-90630"></a>

## rl4::__anond462b7e90111::pow

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 30 · function

```
float rl4::__anond462b7e90111::pow(float base)
```

AST · строки 30–32

```
31 Возвращает base
```

<a id="sym-90631"></a>

## rl4::__anond462b7e90111::pow

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 35 · function

```
float rl4::__anond462b7e90111::pow(float base)
```

AST · строки 35–37

```
36 Возвращает base * pow<Exponent - 1u>(base)
```

<a id="sym-90632"></a>

## rl4::__anond462b7e90111::dotProduct

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 39 · function

```
float rl4::__anond462b7e90111::dotProduct(ConstArrayView<float> qA,ConstArrayView<float> qB)
```

AST · строки 39–41

```
40 Возвращает qA[0] * qB[0] + qA[1] * qB[1] + qA[2] * qB[2] + qA[3] * qB[3]
```

<a id="sym-90633"></a>

## rl4::__anond462b7e90111::getArcLength

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 43 · function

```
float rl4::__anond462b7e90111::getArcLength(ConstArrayView<float> qA,ConstArrayView<float> qB)
```

AST · строки 43–50

```
44 Вызывает assert(qA.size() == qB.size() && qB.size() == 4u)
45 Объявляет — float dotSqr = pow<2>(dotProduct(qA, qB));
46 Если (dotSqr > 1.0f)
47   Возвращает 0.0f
49 Возвращает std::acos((2 * dotSqr) - 1.0f)
```

<a id="sym-90634"></a>

## rl4::__anond462b7e90111::getSwing

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 53 · prototype

```
void rl4::__anond462b7e90111::getSwing(ArrayView<float> q)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0091.md#sym-90635) · [вариант 2](symbols-0091.md#sym-90636) · [вариант 3](symbols-0091.md#sym-90637)

<a id="sym-90635"></a>

## rl4::__anond462b7e90111::getSwing

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 56 · function

```
void rl4::__anond462b7e90111::getSwing(ArrayView<float> q)
```

AST · строки 56–65

```
57 Объявляет — const float x = q[0];
58 Объявляет — const float y = q[1];
59 Объявляет — const float z = q[2];
60 Объявляет — const float w = q[3];
61 Записывает в q[3] значение -std::sqrt(x * x + w * w)
62 Записывает в q[2] значение (w * z + x * y) / q[3]
63 Записывает в q[1] значение (w * y - x * z) / q[3]
64 Записывает в q[0] значение 0.0f
```

<a id="sym-90636"></a>

## rl4::__anond462b7e90111::getSwing

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 68 · function

```
void rl4::__anond462b7e90111::getSwing(ArrayView<float> q)
```

AST · строки 68–77

```
69 Объявляет — const float x = q[0];
70 Объявляет — const float y = q[1];
71 Объявляет — const float z = q[2];
72 Объявляет — const float w = q[3];
73 Записывает в q[3] значение -std::sqrt(y * y + w * w)
74 Записывает в q[2] значение (w * z - y * x) / q[3]
75 Записывает в q[1] значение 0.0f
76 Записывает в q[0] значение (w * x + y * z) / q[3]
```

<a id="sym-90637"></a>

## rl4::__anond462b7e90111::getSwing

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 80 · function

```
void rl4::__anond462b7e90111::getSwing(ArrayView<float> q)
```

AST · строки 80–89

```
81 Объявляет — const float x = q[0];
82 Объявляет — const float y = q[1];
83 Объявляет — const float z = q[2];
84 Объявляет — const float w = q[3];
85 Записывает в q[3] значение -std::sqrt(z * z + w * w)
86 Записывает в q[2] значение 0.0f
87 Записывает в q[1] значение (w * y + z * x) / q[3]
88 Записывает в q[0] значение (w * x - z * y) / q[3]
```

<a id="sym-90638"></a>

## rl4::__anond462b7e90111::getTwist

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 94 · function

```
void rl4::__anond462b7e90111::getTwist(ArrayView<float> q)
```

AST · строки 94–109

```
95 Объявляет — constexpr auto twistIndex = static_cast<std::uint16_t>(TTwistAxis);
96 Объявляет — constexpr auto notTwistIndex0 = (twistIndex + 1u) % 3u;
97 Объявляет — constexpr auto notTwistIndex1 = (twistIndex + 2u) % 3u;
98 Записывает в q[notTwistIndex0] значение 0.0f
99 Записывает в q[notTwistIndex1] значение 0.0f
100 Объявляет — const float magnitude = std::sqrt(q[twistIndex] * q[twistIndex] + q[3] * q[3]);
101 Если (magnitude == 0.0f)
103   Записывает в q[twistIndex] значение 0.0f
104   Записывает в q[3] значение 1.0f
105   Завершает вызов без значения
107 Обновляет q[twistIndex] операцией /= с magnitude
108 Обновляет q[3] операцией /= с magnitude
```

<a id="sym-90639"></a>

## rl4::__anond462b7e90111::getTwistAngle

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 113 · function

```
float rl4::__anond462b7e90111::getTwistAngle(ConstArrayView<float> q)
```

AST · строки 113–123

```
114 Объявляет — constexpr float pi = static_cast<float>(tdm::pi());
115 Объявляет — float angle = 2.0f * std::atan2(q[0] + q[1] + q[2], q[3]);
117 Если (angle > pi)
118   Обновляет angle операцией -= с 2.0f * pi
119 Иначе
119   Если (angle < -pi)
120     Обновляет angle операцией += с 2.0f * pi
122 Возвращает angle
```

<a id="sym-90640"></a>

## rl4::__anond462b7e90111::DistanceMethodFunctor::getDistance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 130 · function

```
void rl4::__anond462b7e90111::DistanceMethodFunctor::getDistance(ConstArrayView<AlignedVector<float>> targets,ConstArrayView<float> rawControlValues,ArrayView<float> intermediateWeights)
```

AST · строки 130–141

```
133 Цикл — for (std::size_t ti = 0u; ti < targets.size(); ++ti)
134   Объявляет — auto target = ConstArrayView<float>{targets[ti]};
135   Объявляет — float sumSquaredDiff = 0.0f;
136   Цикл — for (std::size_t i = 0u; i < rawControlValues.size(); ++i)
137     Обновляет sumSquaredDiff операцией += с pow<2u>(target[i] - rawControlValues[i])
139   Записывает в intermediateWeights[ti] значение std::sqrt(sumSquaredDiff)
```

<a id="sym-90641"></a>

## rl4::__anond462b7e90111::DistanceMethodFunctor::getDistance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 146 · function

```
void rl4::__anond462b7e90111::DistanceMethodFunctor::getDistance(ConstArrayView<AlignedVector<float>> targets,ConstArrayView<float> rawControlValues,ArrayView<float> intermediateWeights)
```

AST · строки 146–164

```
150 Объявляет — auto quaternionCount = static_cast<std::uint16_t>(rawControlValues.size() / 4u);
151 Цикл — for (std::size_t ti = 0u; ti < targets.size(); ++ti)
152   Объявляет — auto target = ConstArrayView<float>{targets[ti]};
153   Вызывает assert(target.size() % 4u == 0)
154   Объявляет — float distance = 0.0f;
156   Цикл — for (std::size_t i = 0u; i < quaternionCount; ++i)
157     Объявляет — auto aQ = target.subview(i * 4u, 4u);
158     Объявляет — auto bQ = rawControlValues.subview(i * 4u, 4u);
160     Обновляет distance операцией += с pow<2u>(getArcLength(aQ, bQ))
162   Записывает в intermediateWeights[ti] значение std::sqrt(distance)
```

<a id="sym-90642"></a>

## rl4::__anond462b7e90111::DistanceMethodFunctor::getDistance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 173 · function

```
void rl4::__anond462b7e90111::DistanceMethodFunctor::getDistance(ConstArrayView<AlignedVector<float>> targets,ConstArrayView<float> rawControlValues,ArrayView<float> intermediateWeights)
```

AST · строки 173–187

```
176 Объявляет — const std::size_t quaternionCount = rawControlValues.size() / 4u;
177 Цикл — for (std::size_t ti = 0u; ti < targets.size(); ++ti)
178   Объявляет — auto target = ConstArrayView<float>{targets[ti]};
179   Объявляет — float distance = 0.0f;
180   Цикл — for (std::size_t i = 0u; i < quaternionCount; ++i)
181     Объявляет — const float angleA = getTwistAngle(target.subview(i * 4u, 4u));
182     Объявляет — const float angleB = getTwistAngle(rawControlValues.subview(i * 4u, 4u));
183     Обновляет distance операцией += с pow<2u>(angleA - angleB)
185   Записывает в intermediateWeights[ti] значение std::sqrt(distance)
```

<a id="sym-90643"></a>

## rl4::__anond462b7e90111::WeightMethodFunctor::getWeight

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 195 · function

```
float rl4::__anond462b7e90111::WeightMethodFunctor::getWeight(float value,float kernelWidth)
```

AST · строки 195–198

```
196 Записывает в value значение 1.0f - (value / kernelWidth)
197 Возвращает value > 0.0f ? value : 0.0f
```

<a id="sym-90644"></a>

## rl4::__anond462b7e90111::WeightMethodFunctor::getWeight

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 203 · function

```
float rl4::__anond462b7e90111::WeightMethodFunctor::getWeight(float value,float kernelWidth)
```

AST · строки 203–206

```
204 Записывает в value значение 1.0f - pow<3>(value / kernelWidth)
205 Возвращает value > 0.0f ? value : 0.0f
```

<a id="sym-90645"></a>

## rl4::__anond462b7e90111::WeightMethodFunctor::getWeight

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 211 · function

```
float rl4::__anond462b7e90111::WeightMethodFunctor::getWeight(float value,float kernelWidth)
```

AST · строки 211–214

```
212 Записывает в value значение 1.0f - pow<5>(value / kernelWidth)
213 Возвращает value > 0.0f ? value : 0.0f
```

<a id="sym-90646"></a>

## rl4::__anond462b7e90111::WeightMethodFunctor::getWeight

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 219 · function

```
float rl4::__anond462b7e90111::WeightMethodFunctor::getWeight(float value,float kernelWidth)
```

AST · строки 219–221

```
220 Возвращает std::exp(-value / pow<2>(kernelWidth))
```

<a id="sym-90647"></a>

## rl4::__anond462b7e90111::WeightMethodFunctor::getWeight

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 226 · function

```
float rl4::__anond462b7e90111::WeightMethodFunctor::getWeight(float value,float kernelWidth)
```

Возвращает результат std::exp с аргументами -2.0f * value / kernelWidth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–228

```
227 Возвращает std::exp(-2.0f * value / kernelWidth)
```

<a id="sym-90648"></a>

## rl4::__anond462b7e90111::getDistanceFun

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 241 · function

```
DistanceFun rl4::__anond462b7e90111::getDistanceFun(RBFDistanceMethod distanceMethod)
```

AST · строки 241–249

```
242 Если (distanceMethod == RBFDistanceMethod::Euclidean)
243   Возвращает D<RBFDistanceMethod::Euclidean>::getDistance
245 Если (distanceMethod == RBFDistanceMethod::TwistAngle)
246   Возвращает D<RBFDistanceMethod::TwistAngle>::getDistance
248 Возвращает D<RBFDistanceMethod::Quaternion>::getDistance
```

<a id="sym-90649"></a>

## rl4::__anond462b7e90111::DistanceWeightFunctor::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 253 · function

```
void rl4::__anond462b7e90111::DistanceWeightFunctor::operator ()(ConstArrayView<AlignedVector<float>> targets,ConstArrayView<float> input,ArrayView<float> intermediateWeights,float kernelWidth)
```

AST · строки 253–261

```
257 Вызывает TDistanceFunctionProvider::getDistance(targets, input, intermediateWeights)
258 Цикл — for (std::size_t ti = 0u; ti < targets.size(); ++ti)
259   Записывает в intermediateWeights[ti] значение TWeightFunctionProvider::getWeight(intermediateWeights[ti], kernelWidth)
```

<a id="sym-90650"></a>

## rl4::__anond462b7e90111::getDistanceWeightFun

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 264 · function

```
DistanceWeightFun rl4::__anond462b7e90111::getDistanceWeightFun(RBFFunctionType weightMethod,RBFDistanceMethod distanceMethod)
```

AST · строки 264–321

```
265 Объявляет — constexpr auto Gaussian = RBFFunctionType::Gaussian;
266 Объявляет — constexpr auto Cubic = RBFFunctionType::Cubic;
267 Объявляет — constexpr auto Exponential = RBFFunctionType::Exponential;
268 Объявляет — constexpr auto Linear = RBFFunctionType::Linear;
269 Объявляет — constexpr auto Quintic = RBFFunctionType::Quintic;
271 Объявляет — constexpr auto Euclidean = RBFDistanceMethod::Euclidean;
272 Объявляет — constexpr auto Quaternion = RBFDistanceMethod::Quaternion;
273 Объявляет — constexpr auto TwistAngle = RBFDistanceMethod::TwistAngle;
275 Если (distanceMethod == Euclidean)
276   Выбор ветви — switch (weightMethod)
277     Ветка Gaussian
278       Возвращает DistanceWeightFunctor<D<Euclidean>, W<Gaussian>>()
279     Ветка Cubic
280       Возвращает DistanceWeightFunctor<D<Euclidean>, W<Cubic>>()
281     Ветка Exponential
282       Возвращает DistanceWeightFunctor<D<Euclidean>, W<Exponential>>()
283     Ветка Linear
284       Возвращает DistanceWeightFunctor<D<Euclidean>, W<Linear>>()
285     Ветка Quintic
286       Возвращает DistanceWeightFunctor<D<Euclidean>, W<Quintic>>()
290 Если (distanceMethod == TwistAngle)
291   Выбор ветви — switch (weightMethod)
292     Ветка Gaussian
293       Возвращает DistanceWeightFunctor<D<TwistAngle>, W<Gaussian>>()
294     Ветка Cubic
295       Возвращает DistanceWeightFunctor<D<TwistAngle>, W<Cubic>>()
296     Ветка Exponential
297       Возвращает DistanceWeightFunctor<D<TwistAngle>, W<Exponential>>()
298     Ветка Linear
299       Возвращает DistanceWeightFunctor<D<TwistAngle>, W<Linear>>()
300     Ветка Quintic
301       Возвращает DistanceWeightFunctor<D<TwistAngle>, W<Quintic>>()
306 Выбор ветви — switch (weightMethod)
307   Ветка Gaussian
308     Возвращает DistanceWeightFunctor<D<Quaternion>, W<Gaussian>>()
309   Ветка Cubic
310     Возвращает DistanceWeightFunctor<D<Quaternion>, W<Cubic>>()
311   Ветка Exponential
312     Возвращает DistanceWeightFunctor<D<Quaternion>, W<Exponential>>()
313   Ветка Linear
314     Возвращает DistanceWeightFunctor<D<Quaternion>, W<Linear>>()
315   Ветка Quintic
316     Возвращает DistanceWeightFunctor<D<Quaternion>, W<Quintic>>()
319 Вызывает assert(false)
320 Возвращает nullptr
```

<a id="sym-90651"></a>

## rl4::__anond462b7e90111::getInputConvertFun

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 324 · function

```
InputConvertFun rl4::__anond462b7e90111::getInputConvertFun(RBFDistanceMethod distanceMethod)
```

AST · строки 324–345

```
325 Выбор ветви — switch (distanceMethod)
326   Ветка RBFDistanceMethod::Quaternion
327   Ветка RBFDistanceMethod::Euclidean
328     Возвращает [](ArrayView<float> input) { return input; }
329   Ветка RBFDistanceMethod::TwistAngle
330     Возвращает [](ArrayView<float> input) { assert(input.size() % 4 == 0); for (std::size_t qi = {}; qi < input.size(); qi += 4ul) { getTwist<TTwistAxis>(input.subview(qi, 4ul)); } }
336   Ветка default
337   Ветка RBFDistanceMethod::SwingAngle
338     Возвращает [](ArrayView<float> input) { assert(input.size() % 4 == 0); for (std::size_t qi = {}; qi < input.size(); qi += 4ul) { getSwing<TTwistAxis>(input.subview(qi, 4ul)); } }
```

<a id="sym-90652"></a>

## rl4::__anond462b7e90111::getInputConvertFun::__anond462b7e90202

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 328 · function

```
rl4::__anond462b7e90111::getInputConvertFun::__anond462b7e90202(ArrayView<float> input)
```

Лямбда AST · строки 328–328

```
328 Захват лямбды — []
328 Возвращает input
```

<a id="sym-90653"></a>

## rl4::__anond462b7e90111::getInputConvertFun::__anond462b7e90302

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 330 · function

```
rl4::__anond462b7e90111::getInputConvertFun::__anond462b7e90302(ArrayView<float> input)
```

Лямбда AST · строки 330–335

```
330 Захват лямбды — []
331 Вызывает assert(input.size() % 4 == 0)
332 Цикл — for (std::size_t qi = {}; qi < input.size(); qi += 4ul)
333   Вызывает getTwist<TTwistAxis>(input.subview(qi, 4ul))
```

<a id="sym-90654"></a>

## rl4::__anond462b7e90111::getInputConvertFun::__anond462b7e90402

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 338 · function

```
rl4::__anond462b7e90111::getInputConvertFun::__anond462b7e90402(ArrayView<float> input)
```

Лямбда AST · строки 338–343

```
338 Захват лямбды — []
339 Вызывает assert(input.size() % 4 == 0)
340 Цикл — for (std::size_t qi = {}; qi < input.size(); qi += 4ul)
341   Вызывает getSwing<TTwistAxis>(input.subview(qi, 4ul))
```

<a id="sym-90655"></a>

## rl4::__anond462b7e90111::getInputConvertFun

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 347 · function

```
InputConvertFun rl4::__anond462b7e90111::getInputConvertFun(RBFDistanceMethod distanceMethod,TwistAxis axis)
```

AST · строки 347–357

```
348 Выбор ветви — switch (axis)
349   Ветка default
350   Ветка TwistAxis::X
351     Возвращает getInputConvertFun<TwistAxis::X>(distanceMethod)
352   Ветка TwistAxis::Y
353     Возвращает getInputConvertFun<TwistAxis::Y>(distanceMethod)
354   Ветка TwistAxis::Z
355     Возвращает getInputConvertFun<TwistAxis::Z>(distanceMethod)
```

<a id="sym-90656"></a>

## rl4::RBFSolver::RBFSolver

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 361 · function

```
rl4::RBFSolver::RBFSolver(MemoryResource * memRes)
```

AST · строки 361–372

```
361 Инициализирует — : targets{memRes}, targetScale{memRes}, getDistanceWeight{}, convertInput{}, radius{}, weightThreshold{}, distanceMethod{}, weightFunction{}, normalizeMethod{}, twistAxis{}
371 Пустое тело функции.
```

<a id="sym-90657"></a>

## rl4::RBFSolver::RBFSolver

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 374 · function

```
rl4::RBFSolver::RBFSolver(const RBFSolverRecipe & recipe,MemoryResource * memRes)
```

AST · строки 374–413

```
374 Инициализирует — : targets{memRes}, targetScale{recipe.targetScales.begin(), recipe.targetScales.end(), memRes}, getDistanceWeight{getDistanceWeightFun(recipe.weightFunction, recipe.distanceMethod)}, convertInput{getInputConvertFun(recipe.distanceMethod, recipe.twistAxis)}, radius{recipe.radius}, weightThreshold{recipe.weightThreshold}, distanceMethod{recipe.distanceMethod}, weightFunction{recipe.weightFunction}, normalizeMethod{recipe.normalizeMethod}, twistAxis{recipe.twistAxis}
386 Вызывает assert(recipe.targetValues.size() % recipe.rawControlCount == 0u)
387 Объявляет — const auto targetCount = static_cast<std::uint16_t>(recipe.targetValues.size() / recipe.rawControlCount);
388 Вызывает targets.resize(targetCount)
390 Цикл — for (std::uint16_t ti = 0u; ti < targetCount; ti++)
391   Объявляет — const auto offset = static_cast<std::size_t>(ti) * static_cast<std::size_t>(recipe.rawControlCount);
392   Объявляет — const auto targetValues = recipe.targetValues.subview(offset, recipe.rawControlCount);
393   Вызывает targets[ti].assign(targetValues.begin(), targetValues.end())
394   Вызывает convertInput(targets[ti])
397 Если (recipe.isAutomaticRadius)
398   Объявляет — auto getDistance = getDistanceFun(recipe.distanceMethod);
399   Объявляет — ConstArrayView<AlignedVector<float>> targetsView{targets};
400   Объявляет — Vector<float> bufferVec{targets.size(), 0.0f, memRes};
402   Объявляет — float sumDistance = 0.0f;
403   Цикл — for (std::size_t i = {}; i < targetCount; ++i)
404     Объявляет — const std::size_t offset = i + 1ul;
405     Объявляет — const std::size_t count = targetCount - offset;
406     Объявляет — ArrayView<float> buffer{bufferVec.data() + offset, count};
407     Вызывает getDistance(targetsView.subview(offset, count), targets[i], buffer)
408     Записывает в sumDistance значение std::accumulate(buffer.begin(), buffer.end(), sumDistance)
410   Объявляет — const float distancesCount = static_cast<float>(targetCount) * static_cast<float>(targetCount - 1ul) / 2.0f;
411   Записывает в radius значение sumDistance / distancesCount
```

<a id="sym-90658"></a>

## rl4::RBFSolver::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 415 · function

```
void rl4::RBFSolver::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

AST · строки 415–426

```
416 Вызывает archive(targets)
417 Вызывает archive(targetScale)
418 Вызывает archive(radius)
419 Вызывает archive(weightThreshold)
420 Вызывает archive(distanceMethod)
421 Вызывает archive(weightFunction)
422 Вызывает archive(normalizeMethod)
423 Вызывает archive(twistAxis)
424 Записывает в getDistanceWeight значение getDistanceWeightFun(weightFunction, distanceMethod)
425 Записывает в convertInput значение getInputConvertFun(distanceMethod, twistAxis)
```

<a id="sym-90659"></a>

## rl4::RBFSolver::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 428 · function

```
void rl4::RBFSolver::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

AST · строки 428–437

```
429 Вызывает archive(targets)
430 Вызывает archive(targetScale)
431 Вызывает archive(radius)
432 Вызывает archive(weightThreshold)
433 Вызывает archive(distanceMethod)
434 Вызывает archive(weightFunction)
435 Вызывает archive(normalizeMethod)
436 Вызывает archive(twistAxis)
```

<a id="sym-90660"></a>

## rl4::RBFSolver::normalizeAndCutOff

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 439 · function

```
void rl4::RBFSolver::normalizeAndCutOff(ArrayView<float> outputWeights) const
```

AST · строки 439–457

```
440 Объявляет — float sumWeight = 0.0f;
441 Перебор — for (float weight : outputWeights)
442   Обновляет sumWeight операцией += с weight
444 Объявляет — float normalizationRatio = 1.0f;
445 Если ((sumWeight > 1.0f) || (normalizeMethod == RBFNormalizeMethod::AlwaysNormalize))
446   Записывает в normalizationRatio значение 1.0f / sumWeight
449 Цикл — for (std::uint16_t i = 0u; i < outputWeights.size(); i++)
450   Объявляет — float weight = outputWeights[i] * normalizationRatio * targetScale[i];
451   Если (weight > weightThreshold)
452     Записывает в outputWeights[i] значение weight
453   Иначе
454     Записывает в outputWeights[i] значение 0.0f
```

<a id="sym-90661"></a>

## rl4::RBFSolver::getTargets

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 459 · function

```
ConstArrayView<AlignedVector<float>> rl4::RBFSolver::getTargets() const
```

AST · строки 459–461

```
460 Возвращает targets
```

<a id="sym-90662"></a>

## rl4::RBFSolver::getTargetScales

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 463 · function

```
ConstArrayView<float> rl4::RBFSolver::getTargetScales() const
```

AST · строки 463–465

```
464 Возвращает targetScale
```

<a id="sym-90663"></a>

## rl4::RBFSolver::getRadius

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 467 · function

```
float rl4::RBFSolver::getRadius() const
```

AST · строки 467–469

```
468 Возвращает radius
```

<a id="sym-90664"></a>

## rl4::RBFSolver::getWeightThreshold

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 471 · function

```
float rl4::RBFSolver::getWeightThreshold() const
```

AST · строки 471–473

```
472 Возвращает weightThreshold
```

<a id="sym-90665"></a>

## rl4::RBFSolver::getDistanceMethod

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 475 · function

```
RBFDistanceMethod rl4::RBFSolver::getDistanceMethod() const
```

AST · строки 475–477

```
476 Возвращает distanceMethod
```

<a id="sym-90666"></a>

## rl4::RBFSolver::getWeightFunction

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 479 · function

```
RBFFunctionType rl4::RBFSolver::getWeightFunction() const
```

AST · строки 479–481

```
480 Возвращает weightFunction
```

<a id="sym-90667"></a>

## rl4::RBFSolver::getNormalizeMethod

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 483 · function

```
RBFNormalizeMethod rl4::RBFSolver::getNormalizeMethod() const
```

AST · строки 483–485

```
484 Возвращает normalizeMethod
```

<a id="sym-90668"></a>

## rl4::RBFSolver::getTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 487 · function

```
TwistAxis rl4::RBFSolver::getTwistAxis() const
```

AST · строки 487–489

```
488 Возвращает twistAxis
```

<a id="sym-90669"></a>

## rl4::RBFSolver::~RBFSolver

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 491 · prototype

```
rl4::RBFSolver::~RBFSolver()
```

Явное объявление · строки 491–491

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90670"></a>

## rl4::RBFSolver::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.cpp, строка 493 · function

```
RBFSolver::Pointer rl4::RBFSolver::create(RBFSolverRecipe recipe,MemoryResource * memRes)
```

AST · строки 493–500

```
494 Объявляет — const auto solverType = recipe.solverType;
496 Если (solverType == RBFSolverType::Interpolative)
497   Возвращает UniqueInstance<InterpolativeRBFSolver, RBFSolver>::with(memRes).create(recipe, memRes)
499 Возвращает UniqueInstance<AdditiveRBFSolver, RBFSolver>::with(memRes).create(recipe, memRes)
```

<a id="sym-90671"></a>

## rl4::RBFSolver::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.h, строка 47 · prototype

```
Pointer rl4::RBFSolver::create(RBFSolverRecipe recipe,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90670)

<a id="sym-90672"></a>

## rl4::RBFSolver::RBFSolver

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.h, строка 50 · prototype

```
rl4::RBFSolver::RBFSolver(MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90656)

<a id="sym-90673"></a>

## rl4::RBFSolver::RBFSolver

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.h, строка 51 · prototype

```
rl4::RBFSolver::RBFSolver(const RBFSolverRecipe & recipe,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0091.md#sym-90657)

<a id="sym-90674"></a>

## rl4::RBFSolver::~RBFSolver

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.h, строка 53 · prototype

```
rl4::RBFSolver::~RBFSolver()
```

[Разбор связанной реализации](symbols-0091.md#sym-90669)

<a id="sym-90675"></a>

## rl4::RBFSolver::getSolverType

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.h, строка 55 · prototype

```
RBFSolverType rl4::RBFSolver::getSolverType() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90676"></a>

## rl4::RBFSolver::solve

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.h, строка 56 · prototype

```
void rl4::RBFSolver::solve(ArrayView<float> input,ArrayView<float> intermediateWeights,ArrayView<float> outputWeights) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-90677"></a>

## rl4::RBFSolver::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.h, строка 58 · prototype

```
void rl4::RBFSolver::load(terse::BinaryInputArchive<BoundedIOStream> & archive)
```

[Разбор связанной реализации](symbols-0091.md#sym-90658)

<a id="sym-90678"></a>

## rl4::RBFSolver::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.h, строка 59 · prototype

```
void rl4::RBFSolver::save(terse::BinaryOutputArchive<BoundedIOStream> & archive)
```

[Разбор связанной реализации](symbols-0091.md#sym-90659)

<a id="sym-90679"></a>

## rl4::RBFSolver::getTargets

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.h, строка 61 · prototype

```
ConstArrayView<AlignedVector<float>> rl4::RBFSolver::getTargets() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90661)

<a id="sym-90680"></a>

## rl4::RBFSolver::getTargetScales

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.h, строка 62 · prototype

```
ConstArrayView<float> rl4::RBFSolver::getTargetScales() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90662)

<a id="sym-90681"></a>

## rl4::RBFSolver::getRadius

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.h, строка 63 · prototype

```
float rl4::RBFSolver::getRadius() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90663)

<a id="sym-90682"></a>

## rl4::RBFSolver::getWeightThreshold

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.h, строка 64 · prototype

```
float rl4::RBFSolver::getWeightThreshold() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90664)

<a id="sym-90683"></a>

## rl4::RBFSolver::getDistanceMethod

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.h, строка 65 · prototype

```
RBFDistanceMethod rl4::RBFSolver::getDistanceMethod() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90665)

<a id="sym-90684"></a>

## rl4::RBFSolver::getWeightFunction

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.h, строка 66 · prototype

```
RBFFunctionType rl4::RBFSolver::getWeightFunction() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90666)

<a id="sym-90685"></a>

## rl4::RBFSolver::getNormalizeMethod

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.h, строка 67 · prototype

```
RBFNormalizeMethod rl4::RBFSolver::getNormalizeMethod() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90667)

<a id="sym-90686"></a>

## rl4::RBFSolver::getTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.h, строка 68 · prototype

```
TwistAxis rl4::RBFSolver::getTwistAxis() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90668)

<a id="sym-90687"></a>

## rl4::RBFSolver::normalizeAndCutOff

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/rbf/cpu/RBFSolver.h, строка 71 · prototype

```
void rl4::RBFSolver::normalizeAndCutOff(ArrayView<float> outputWeights) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90660)

<a id="sym-90688"></a>

## rl4::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/ConfigurationSerializer.h, строка 10 · function

```
void rl4::serialize(Archive & archive,Configuration & config)
```

Передаёт управление archive с аргументами config.calculationType, config.loadJoints, config.loadBlendShapes, config.loadAnimatedMaps, config.loadMachineLearnedBehavior, config.loadRBFBehavior, config.loadTwistSwingBehavior, config.translationType, config.rotationType, config.scaleType, config.translationPruningThreshold, config.rotationPruningThreshold, config.scalePruningThreshold. Сам вызов записан как отдельная инструкция.

AST · строки 10–24

```
11 Вызывает archive(config.calculationType, config.loadJoints, config.loadBlendShapes, config.loadAnimatedMaps, config.loadMachineLearnedBehavior, config.loadRBFBehavior, config.loadTwistSwingBehavior, config.translationType, config.rotationType, config.scaleType, config.translationPruningThreshold, config.rotationPruningThreshold, config.scalePruningThreshold)
```

<a id="sym-90689"></a>

## rl4::__anone3184e7c0111::getMaxLODLevel

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 31 · function

```
std::uint16_t rl4::__anone3184e7c0111::getMaxLODLevel(std::uint16_t lodCount)
```

AST · строки 31–33

```
32 Возвращает (lodCount > 0u ? static_cast<std::uint16_t>(lodCount - 1) : static_cast<std::uint16_t>(0))
```

<a id="sym-90690"></a>

## rl4::RigInstance::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 37 · function

```
RigInstance * rl4::RigInstance::create(RigLogic * rigLogic,MemoryResource * memRes)
```

AST · строки 37–41

```
38 Объявляет — auto pRigLogic = static_cast<RigLogicImpl*>(rigLogic);
39 Объявляет — PolyAllocator<RigInstanceImpl> alloc{memRes};
40 Возвращает alloc.newObject(pRigLogic->getRigMetadata(), pRigLogic, memRes)
```

<a id="sym-90691"></a>

## rl4::RigInstance::destroy

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 43 · function

```
void rl4::RigInstance::destroy(RigInstance * instance)
```

AST · строки 43–47

```
44 Объявляет — auto ptr = static_cast<RigInstanceImpl*>(instance);
45 Объявляет — PolyAllocator<RigInstanceImpl> alloc{ptr->getMemoryResource()};
46 Вызывает alloc.deleteObject(ptr)
```

<a id="sym-90692"></a>

## rl4::RigInstance::~RigInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 49 · prototype

```
rl4::RigInstance::~RigInstance()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90693"></a>

## rl4::RigInstanceImpl::RigInstanceImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 51 · function

```
rl4::RigInstanceImpl::RigInstanceImpl(RigMetadata * meta,RigLogicImpl * rigLogic,MemoryResource * memRes_)
```

AST · строки 51–68

```
51 Инициализирует — : memRes{memRes_}, lodMaxLevel{getMaxLODLevel(meta->lodCount)}, lodLevel{}, guiControlCount{meta->guiControlCount}, rawControlCount{meta->rawControlCount}, psdControlCount{meta->psdControlCount}, mlControlCount{meta->mlControlCount}, rbfControlCount{meta->rbfControlCount}, mlTypeCount{meta->mlTypeCount}, controlsInstance{rigLogic->createControlsInstance(memRes)}, machineLearnedBehaviorInstance{rigLogic->createMachineLearnedBehaviorInstance(memRes)}, rbfBehaviorInstance{rigLogic->createRBFBehaviorInstance(memRes)}, psdNetInstance{rigLogic->createPSDNetInstance(memRes)}, jointsInstance{rigLogic->createJointsInstance(memRes)}, blendShapesInstance{rigLogic->createBlendShapesInstance(memRes)}, animatedMapsInstance{rigLogic->createAnimatedMapsInstance(memRes)}
67 Пустое тело функции.
```

<a id="sym-90694"></a>

## rl4::RigInstanceImpl::getGUIControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 70 · function

```
std::uint16_t rl4::RigInstanceImpl::getGUIControlCount() const
```

AST · строки 70–72

```
71 Возвращает guiControlCount
```

<a id="sym-90695"></a>

## rl4::RigInstanceImpl::getGUIControl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 74 · function

```
float rl4::RigInstanceImpl::getGUIControl(std::uint16_t index) const
```

AST · строки 74–76

```
75 Возвращает getGUIControlValues()[index]
```

<a id="sym-90696"></a>

## rl4::RigInstanceImpl::setGUIControl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 78 · function

```
void rl4::RigInstanceImpl::setGUIControl(std::uint16_t index,float value)
```

AST · строки 78–81

```
79 Объявляет — auto guiControlBuffer = controlsInstance->getGUIControlBuffer();
80 Записывает в guiControlBuffer[index] значение value
```

<a id="sym-90697"></a>

## rl4::RigInstanceImpl::getGUIControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 83 · function

```
ArrayView<float> rl4::RigInstanceImpl::getGUIControlValues()
```

Возвращает результат controlsInstance->getGUIControlBuffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–85

```
84 Возвращает controlsInstance->getGUIControlBuffer()
```

<a id="sym-90698"></a>

## rl4::RigInstanceImpl::getGUIControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 87 · function

```
ConstArrayView<float> rl4::RigInstanceImpl::getGUIControlValues() const
```

Возвращает результат controlsInstance->getGUIControlBuffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–89

```
88 Возвращает controlsInstance->getGUIControlBuffer()
```

<a id="sym-90699"></a>

## rl4::RigInstanceImpl::getRawControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 91 · function

```
std::uint16_t rl4::RigInstanceImpl::getRawControlCount() const
```

AST · строки 91–93

```
92 Возвращает rawControlCount
```

<a id="sym-90700"></a>

## rl4::RigInstanceImpl::getRawControl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 95 · function

```
float rl4::RigInstanceImpl::getRawControl(std::uint16_t index) const
```

AST · строки 95–97

```
96 Возвращает getRawControlValues()[index]
```

<a id="sym-90701"></a>

## rl4::RigInstanceImpl::setRawControl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 99 · function

```
void rl4::RigInstanceImpl::setRawControl(std::uint16_t index,float value)
```

AST · строки 99–102

```
100 Объявляет — auto inputBuffer = controlsInstance->getInputBuffer();
101 Записывает в inputBuffer[index] значение value
```

<a id="sym-90702"></a>

## rl4::RigInstanceImpl::getRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 104 · function

```
ArrayView<float> rl4::RigInstanceImpl::getRawControlValues()
```

AST · строки 104–106

```
105 Возвращает controlsInstance->getInputBuffer().subview(0ul, rawControlCount)
```

<a id="sym-90703"></a>

## rl4::RigInstanceImpl::getRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 108 · function

```
ConstArrayView<float> rl4::RigInstanceImpl::getRawControlValues() const
```

AST · строки 108–110

```
109 Возвращает controlsInstance->getInputBuffer().subview(0ul, rawControlCount)
```

<a id="sym-90704"></a>

## rl4::RigInstanceImpl::getPSDControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 112 · function

```
std::uint16_t rl4::RigInstanceImpl::getPSDControlCount() const
```

AST · строки 112–114

```
113 Возвращает psdControlCount
```

<a id="sym-90705"></a>

## rl4::RigInstanceImpl::getPSDControl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 116 · function

```
float rl4::RigInstanceImpl::getPSDControl(std::uint16_t index) const
```

AST · строки 116–118

```
117 Возвращает getPSDControlValues()[index]
```

<a id="sym-90706"></a>

## rl4::RigInstanceImpl::getPSDControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 120 · function

```
ConstArrayView<float> rl4::RigInstanceImpl::getPSDControlValues() const
```

AST · строки 120–122

```
121 Возвращает controlsInstance->getInputBuffer().subview(rawControlCount, psdControlCount)
```

<a id="sym-90707"></a>

## rl4::RigInstanceImpl::getMLControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 124 · function

```
std::uint16_t rl4::RigInstanceImpl::getMLControlCount() const
```

AST · строки 124–126

```
125 Возвращает mlControlCount
```

<a id="sym-90708"></a>

## rl4::RigInstanceImpl::getMLControl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 128 · function

```
float rl4::RigInstanceImpl::getMLControl(std::uint16_t index) const
```

AST · строки 128–130

```
129 Возвращает getMLControlValues()[index]
```

<a id="sym-90709"></a>

## rl4::RigInstanceImpl::getMLControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 132 · function

```
ConstArrayView<float> rl4::RigInstanceImpl::getMLControlValues() const
```

AST · строки 132–135

```
133 Объявляет — const auto mlControlsOffset = static_cast<std::size_t>(rawControlCount) + static_cast<std::size_t>(psdControlCount);
134 Возвращает controlsInstance->getInputBuffer().subview(mlControlsOffset, mlControlCount)
```

<a id="sym-90710"></a>

## rl4::RigInstanceImpl::getRBFControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 137 · function

```
std::uint16_t rl4::RigInstanceImpl::getRBFControlCount() const
```

AST · строки 137–139

```
138 Возвращает rbfControlCount
```

<a id="sym-90711"></a>

## rl4::RigInstanceImpl::getRBFControl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 141 · function

```
float rl4::RigInstanceImpl::getRBFControl(std::uint16_t index) const
```

AST · строки 141–143

```
142 Возвращает getRBFControlValues()[index]
```

<a id="sym-90712"></a>

## rl4::RigInstanceImpl::getRBFControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 145 · function

```
ConstArrayView<float> rl4::RigInstanceImpl::getRBFControlValues() const
```

AST · строки 145–149

```
146 Объявляет — const auto rbfControlsOffset = static_cast<std::size_t>(rawControlCount) + static_cast<std::size_t>(psdControlCount) + static_cast<std::size_t>(mlControlCount);
148 Возвращает controlsInstance->getInputBuffer().subview(rbfControlsOffset, rbfControlCount)
```

<a id="sym-90713"></a>

## rl4::RigInstanceImpl::getMLTypeCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 151 · function

```
std::uint16_t rl4::RigInstanceImpl::getMLTypeCount() const
```

AST · строки 151–153

```
152 Возвращает mlTypeCount
```

<a id="sym-90714"></a>

## rl4::RigInstanceImpl::getMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 155 · function

```
std::uint16_t rl4::RigInstanceImpl::getMLOperationSetCount(std::uint16_t mlTypeIndex) const
```

Возвращает результат machineLearnedBehaviorInstance->getMLOperationSetCount с аргументами mlTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–157

```
156 Возвращает machineLearnedBehaviorInstance->getMLOperationSetCount(mlTypeIndex)
```

<a id="sym-90715"></a>

## rl4::RigInstanceImpl::getMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 159 · function

```
std::uint16_t rl4::RigInstanceImpl::getMLOperationCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

Возвращает результат machineLearnedBehaviorInstance->getMLOperationCount с аргументами mlTypeIndex, mlOperationSetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–161

```
160 Возвращает machineLearnedBehaviorInstance->getMLOperationCount(mlTypeIndex, mlOperationSetIndex)
```

<a id="sym-90716"></a>

## rl4::RigInstanceImpl::getMLMaskValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 163 · function

```
ConstArrayView<float> rl4::RigInstanceImpl::getMLMaskValues() const
```

Возвращает результат machineLearnedBehaviorInstance->getMaskBuffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–165

```
164 Возвращает machineLearnedBehaviorInstance->getMaskBuffer()
```

<a id="sym-90717"></a>

## rl4::RigInstanceImpl::getMLMaskValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 167 · function

```
ArrayView<float> rl4::RigInstanceImpl::getMLMaskValues()
```

Возвращает результат machineLearnedBehaviorInstance->getMaskBuffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–169

```
168 Возвращает machineLearnedBehaviorInstance->getMaskBuffer()
```

<a id="sym-90718"></a>

## rl4::RigInstanceImpl::getLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 171 · function

```
std::uint16_t rl4::RigInstanceImpl::getLOD() const
```

AST · строки 171–173

```
172 Возвращает lodLevel
```

<a id="sym-90719"></a>

## rl4::RigInstanceImpl::setLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 175 · function

```
void rl4::RigInstanceImpl::setLOD(std::uint16_t level)
```

AST · строки 175–184

```
176 Если (level != lodLevel)
177   Вызывает controlsInstance->resetInputBuffer()
178   Вызывает psdNetInstance->resetClampBuffer()
179   Вызывает jointsInstance->resetOutputBuffer()
180   Вызывает blendShapesInstance->resetOutputBuffer()
181   Вызывает animatedMapsInstance->resetOutputBuffer()
183 Записывает в lodLevel значение extd::clamp(level, static_cast<std::uint16_t>(0), lodMaxLevel)
```

<a id="sym-90720"></a>

## rl4::RigInstanceImpl::getJointOutputs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 186 · function

```
ConstArrayView<float> rl4::RigInstanceImpl::getJointOutputs() const
```

Возвращает результат jointsInstance->getOutputBuffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–188

```
187 Возвращает jointsInstance->getOutputBuffer()
```

<a id="sym-90721"></a>

## rl4::RigInstanceImpl::getBlendShapeOutputs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 190 · function

```
ConstArrayView<float> rl4::RigInstanceImpl::getBlendShapeOutputs() const
```

Возвращает результат blendShapesInstance->getOutputBuffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–192

```
191 Возвращает blendShapesInstance->getOutputBuffer()
```

<a id="sym-90722"></a>

## rl4::RigInstanceImpl::getAnimatedMapOutputs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 194 · function

```
ConstArrayView<float> rl4::RigInstanceImpl::getAnimatedMapOutputs() const
```

Возвращает результат animatedMapsInstance->getOutputBuffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–196

```
195 Возвращает animatedMapsInstance->getOutputBuffer()
```

<a id="sym-90723"></a>

## rl4::RigInstanceImpl::getControlsInputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 198 · function

```
ControlsInputInstance * rl4::RigInstanceImpl::getControlsInputInstance()
```

Возвращает результат controlsInstance.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–200

```
199 Возвращает controlsInstance.get()
```

<a id="sym-90724"></a>

## rl4::RigInstanceImpl::getMachineLearnedBehaviorOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 202 · function

```
MachineLearnedBehaviorOutputInstance * rl4::RigInstanceImpl::getMachineLearnedBehaviorOutputInstance()
```

Возвращает результат machineLearnedBehaviorInstance.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–204

```
203 Возвращает machineLearnedBehaviorInstance.get()
```

<a id="sym-90725"></a>

## rl4::RigInstanceImpl::getRBFBehaviorOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 206 · function

```
RBFBehaviorOutputInstance * rl4::RigInstanceImpl::getRBFBehaviorOutputInstance()
```

Возвращает результат rbfBehaviorInstance.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–208

```
207 Возвращает rbfBehaviorInstance.get()
```

<a id="sym-90726"></a>

## rl4::RigInstanceImpl::getPSDNetOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 210 · function

```
PSDNetOutputInstance * rl4::RigInstanceImpl::getPSDNetOutputInstance()
```

Возвращает результат psdNetInstance.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–212

```
211 Возвращает psdNetInstance.get()
```

<a id="sym-90727"></a>

## rl4::RigInstanceImpl::getJointsOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 214 · function

```
JointsOutputInstance * rl4::RigInstanceImpl::getJointsOutputInstance()
```

Возвращает результат jointsInstance.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–216

```
215 Возвращает jointsInstance.get()
```

<a id="sym-90728"></a>

## rl4::RigInstanceImpl::getBlendShapesOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 218 · function

```
BlendShapesOutputInstance * rl4::RigInstanceImpl::getBlendShapesOutputInstance()
```

Возвращает результат blendShapesInstance.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–220

```
219 Возвращает blendShapesInstance.get()
```

<a id="sym-90729"></a>

## rl4::RigInstanceImpl::getAnimatedMapOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 222 · function

```
AnimatedMapsOutputInstance * rl4::RigInstanceImpl::getAnimatedMapOutputInstance()
```

Возвращает результат animatedMapsInstance.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–224

```
223 Возвращает animatedMapsInstance.get()
```

<a id="sym-90730"></a>

## rl4::RigInstanceImpl::getMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.cpp, строка 226 · function

```
MemoryResource * rl4::RigInstanceImpl::getMemoryResource()
```

AST · строки 226–228

```
227 Возвращает memRes
```

<a id="sym-90731"></a>

## rl4::RigInstanceImpl::RigInstanceImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 24 · prototype

```
rl4::RigInstanceImpl::RigInstanceImpl(RigMetadata * meta,RigLogicImpl * rigLogic,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0091.md#sym-90693)

<a id="sym-90732"></a>

## rl4::RigInstanceImpl::getGUIControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 26 · prototype

```
std::uint16_t rl4::RigInstanceImpl::getGUIControlCount() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90694)

<a id="sym-90733"></a>

## rl4::RigInstanceImpl::getGUIControl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 27 · prototype

```
float rl4::RigInstanceImpl::getGUIControl(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90695)

<a id="sym-90734"></a>

## rl4::RigInstanceImpl::setGUIControl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 28 · prototype

```
void rl4::RigInstanceImpl::setGUIControl(std::uint16_t index,float value)
```

[Разбор связанной реализации](symbols-0091.md#sym-90696)

<a id="sym-90735"></a>

## rl4::RigInstanceImpl::getGUIControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 29 · prototype

```
ArrayView<float> rl4::RigInstanceImpl::getGUIControlValues()
```

[Разбор связанной реализации](symbols-0091.md#sym-90697)

<a id="sym-90736"></a>

## rl4::RigInstanceImpl::getGUIControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 30 · prototype

```
ConstArrayView<float> rl4::RigInstanceImpl::getGUIControlValues() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90698)

<a id="sym-90737"></a>

## rl4::RigInstanceImpl::getRawControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 32 · prototype

```
std::uint16_t rl4::RigInstanceImpl::getRawControlCount() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90699)

<a id="sym-90738"></a>

## rl4::RigInstanceImpl::getRawControl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 33 · prototype

```
float rl4::RigInstanceImpl::getRawControl(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90700)

<a id="sym-90739"></a>

## rl4::RigInstanceImpl::setRawControl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 34 · prototype

```
void rl4::RigInstanceImpl::setRawControl(std::uint16_t index,float value)
```

[Разбор связанной реализации](symbols-0091.md#sym-90701)

<a id="sym-90740"></a>

## rl4::RigInstanceImpl::getRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 35 · prototype

```
ArrayView<float> rl4::RigInstanceImpl::getRawControlValues()
```

[Разбор связанной реализации](symbols-0091.md#sym-90702)

<a id="sym-90741"></a>

## rl4::RigInstanceImpl::getRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 36 · prototype

```
ConstArrayView<float> rl4::RigInstanceImpl::getRawControlValues() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90703)

<a id="sym-90742"></a>

## rl4::RigInstanceImpl::getPSDControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 38 · prototype

```
std::uint16_t rl4::RigInstanceImpl::getPSDControlCount() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90704)

<a id="sym-90743"></a>

## rl4::RigInstanceImpl::getPSDControl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 39 · prototype

```
float rl4::RigInstanceImpl::getPSDControl(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90705)

<a id="sym-90744"></a>

## rl4::RigInstanceImpl::getPSDControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 40 · prototype

```
ConstArrayView<float> rl4::RigInstanceImpl::getPSDControlValues() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90706)

<a id="sym-90745"></a>

## rl4::RigInstanceImpl::getMLControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 42 · prototype

```
std::uint16_t rl4::RigInstanceImpl::getMLControlCount() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90707)

<a id="sym-90746"></a>

## rl4::RigInstanceImpl::getMLControl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 43 · prototype

```
float rl4::RigInstanceImpl::getMLControl(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90708)

<a id="sym-90747"></a>

## rl4::RigInstanceImpl::getMLControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 44 · prototype

```
ConstArrayView<float> rl4::RigInstanceImpl::getMLControlValues() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90709)

<a id="sym-90748"></a>

## rl4::RigInstanceImpl::getMLTypeCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 46 · prototype

```
std::uint16_t rl4::RigInstanceImpl::getMLTypeCount() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90713)

<a id="sym-90749"></a>

## rl4::RigInstanceImpl::getMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 47 · prototype

```
std::uint16_t rl4::RigInstanceImpl::getMLOperationSetCount(std::uint16_t mlTypeIndex) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90714)

<a id="sym-90750"></a>

## rl4::RigInstanceImpl::getMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 48 · prototype

```
std::uint16_t rl4::RigInstanceImpl::getMLOperationCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90715)

<a id="sym-90751"></a>

## rl4::RigInstanceImpl::getMLMaskValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 49 · prototype

```
ConstArrayView<float> rl4::RigInstanceImpl::getMLMaskValues() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90716)

<a id="sym-90752"></a>

## rl4::RigInstanceImpl::getMLMaskValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 50 · prototype

```
ArrayView<float> rl4::RigInstanceImpl::getMLMaskValues()
```

[Разбор связанной реализации](symbols-0091.md#sym-90717)

<a id="sym-90753"></a>

## rl4::RigInstanceImpl::getRBFControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 52 · prototype

```
std::uint16_t rl4::RigInstanceImpl::getRBFControlCount() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90710)

<a id="sym-90754"></a>

## rl4::RigInstanceImpl::getRBFControl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 53 · prototype

```
float rl4::RigInstanceImpl::getRBFControl(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90711)

<a id="sym-90755"></a>

## rl4::RigInstanceImpl::getRBFControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 54 · prototype

```
ConstArrayView<float> rl4::RigInstanceImpl::getRBFControlValues() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90712)

<a id="sym-90756"></a>

## rl4::RigInstanceImpl::getLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 56 · prototype

```
std::uint16_t rl4::RigInstanceImpl::getLOD() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90718)

<a id="sym-90757"></a>

## rl4::RigInstanceImpl::setLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 57 · prototype

```
void rl4::RigInstanceImpl::setLOD(std::uint16_t level)
```

[Разбор связанной реализации](symbols-0091.md#sym-90719)

<a id="sym-90758"></a>

## rl4::RigInstanceImpl::getJointOutputs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 59 · prototype

```
ConstArrayView<float> rl4::RigInstanceImpl::getJointOutputs() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90720)

<a id="sym-90759"></a>

## rl4::RigInstanceImpl::getBlendShapeOutputs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 60 · prototype

```
ConstArrayView<float> rl4::RigInstanceImpl::getBlendShapeOutputs() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90721)

<a id="sym-90760"></a>

## rl4::RigInstanceImpl::getAnimatedMapOutputs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 61 · prototype

```
ConstArrayView<float> rl4::RigInstanceImpl::getAnimatedMapOutputs() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90722)

<a id="sym-90761"></a>

## rl4::RigInstanceImpl::getControlsInputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 63 · prototype

```
ControlsInputInstance * rl4::RigInstanceImpl::getControlsInputInstance()
```

[Разбор связанной реализации](symbols-0091.md#sym-90723)

<a id="sym-90762"></a>

## rl4::RigInstanceImpl::getMachineLearnedBehaviorOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 64 · prototype

```
MachineLearnedBehaviorOutputInstance * rl4::RigInstanceImpl::getMachineLearnedBehaviorOutputInstance()
```

[Разбор связанной реализации](symbols-0091.md#sym-90724)

<a id="sym-90763"></a>

## rl4::RigInstanceImpl::getRBFBehaviorOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 65 · prototype

```
RBFBehaviorOutputInstance * rl4::RigInstanceImpl::getRBFBehaviorOutputInstance()
```

[Разбор связанной реализации](symbols-0091.md#sym-90725)

<a id="sym-90764"></a>

## rl4::RigInstanceImpl::getPSDNetOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 66 · prototype

```
PSDNetOutputInstance * rl4::RigInstanceImpl::getPSDNetOutputInstance()
```

[Разбор связанной реализации](symbols-0091.md#sym-90726)

<a id="sym-90765"></a>

## rl4::RigInstanceImpl::getJointsOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 67 · prototype

```
JointsOutputInstance * rl4::RigInstanceImpl::getJointsOutputInstance()
```

[Разбор связанной реализации](symbols-0091.md#sym-90727)

<a id="sym-90766"></a>

## rl4::RigInstanceImpl::getBlendShapesOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 68 · prototype

```
BlendShapesOutputInstance * rl4::RigInstanceImpl::getBlendShapesOutputInstance()
```

[Разбор связанной реализации](symbols-0091.md#sym-90728)

<a id="sym-90767"></a>

## rl4::RigInstanceImpl::getAnimatedMapOutputInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 69 · prototype

```
AnimatedMapsOutputInstance * rl4::RigInstanceImpl::getAnimatedMapOutputInstance()
```

[Разбор связанной реализации](symbols-0091.md#sym-90729)

<a id="sym-90768"></a>

## rl4::RigInstanceImpl::getMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigInstanceImpl.h, строка 71 · prototype

```
MemoryResource * rl4::RigInstanceImpl::getMemoryResource()
```

[Разбор связанной реализации](symbols-0091.md#sym-90730)

<a id="sym-90769"></a>

## rl4::castInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 38 · function

```
RigInstanceImpl * rl4::castInstance(RigInstance * instance)
```

AST · строки 38–40

```
39 Возвращает static_cast<RigInstanceImpl*>(instance)
```

<a id="sym-90770"></a>

## rl4::RigLogic::~RigLogic

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 42 · prototype

```
rl4::RigLogic::~RigLogic()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90771"></a>

## rl4::RigLogic::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 44 · function

```
RigLogic * rl4::RigLogic::create(const dna::Reader * reader,const Configuration & config,MemoryResource * memRes)
```

AST · строки 44–68

```
45 Объявляет — const ActiveFeatures activeFeatures = getActiveFeatures(config);
46 Объявляет — auto meta = RigMetadata::create(config, reader, memRes, InitializationMethod::Create);
47 Объявляет — auto controls = ControlsFactory::create(config, meta.get(), reader, memRes);
48 Объявляет — auto mlBehavior = MachineLearnedBehaviorFactory::create(config, meta.get(), reader, memRes);
49 Объявляет — auto rbfBehavior = RBFBehaviorFactory::create(config, meta.get(), reader, memRes);
50 Объявляет — auto joints = JointsFactory::create(config, meta.get(), reader, controls.get(), memRes);
51 Объявляет — auto blendShapes = BlendShapesFactory::create(config, meta.get(), reader, controls.get(), memRes);
52 Объявляет — auto animatedMaps = AnimatedMapsFactory::create(config, meta.get(), reader, controls.get(), memRes);
54 Объявляет — auto psds = PSDNetFactory::create(config, meta.get(), reader, controls.get(), memRes);
56 Объявляет — PolyAllocator<RigLogicImpl> alloc{memRes};
57 Возвращает alloc.newObject(config, activeFeatures, std::move(meta), std::move(controls), std::move(mlBehavior), std::move(rbfBehavior), std::move(psds), std::move(joints), std::move(blendShapes), std::move(animatedMaps), memRes)
```

<a id="sym-90772"></a>

## rl4::RigLogic::destroy

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 70 · function

```
void rl4::RigLogic::destroy(RigLogic * instance)
```

AST · строки 70–74

```
71 Объявляет — auto ptr = static_cast<RigLogicImpl*>(instance);
72 Объявляет — PolyAllocator<RigLogicImpl> alloc{ptr->getMemoryResource()};
73 Вызывает alloc.deleteObject(ptr)
```

<a id="sym-90773"></a>

## rl4::RigLogic::restore

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 76 · function

```
RigLogic * rl4::RigLogic::restore(BoundedIOStream * source,MemoryResource * memRes)
```

AST · строки 76–115

```
77 Объявляет — PolyAllocator<RigLogicImpl> alloc{memRes};
79 Объявляет — terse::BinaryInputArchive<BoundedIOStream> archive{source};
81 Объявляет — Configuration config;
82 Операция — archive >> config
83 Вызывает archive.setUserData(&config)
85 Объявляет — const ActiveFeatures activeFeatures = getActiveFeatures(config);
87 Объявляет — RigMetadata::Pointer meta = UniqueInstance<RigMetadata>::with(memRes).create(memRes, InitializationMethod::Restore);
88 Операция — archive >> *meta
90 Объявляет — auto controls = ControlsFactory::create(config, meta.get(), memRes);
91 Объявляет — auto mlBehavior = MachineLearnedBehaviorFactory::create(config, meta.get(), memRes);
92 Объявляет — auto rbfBehavior = RBFBehaviorFactory::create(config, meta.get(), memRes);
93 Объявляет — auto joints = JointsFactory::create(config, meta.get(), memRes);
94 Объявляет — auto blendShapes = BlendShapesFactory::create(config, meta.get(), memRes);
95 Объявляет — auto animatedMaps = AnimatedMapsFactory::create(config, meta.get(), memRes);
96 Объявляет — auto psds = PSDNetFactory::create(config, meta.get(), memRes);
98 Объявляет — terse::VirtualSerializerProxy<AnimatedMaps> animatedMapsProxy{animatedMaps.get()};
99 Объявляет — terse::VirtualSerializerProxy<BlendShapes> blendShapesProxy{blendShapes.get()};
100 Объявляет — terse::VirtualSerializerProxy<PSDNet> psdNetProxy{psds.get()};
102 Операция — archive >> *controls >> *mlBehavior >> *rbfBehavior >> psdNetProxy >> *joints >> blendShapesProxy >> animatedMapsProxy
104 Возвращает alloc.newObject(config, activeFeatures, std::move(meta), std::move(controls), std::move(mlBehavior), std::move(rbfBehavior), std::move(psds), std::move(joints), std::move(blendShapes), std::move(animatedMaps), memRes)
```

<a id="sym-90774"></a>

## rl4::RigLogicImpl::RigLogicImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 117 · function

```
rl4::RigLogicImpl::RigLogicImpl(const Configuration & config_,ActiveFeatures activeFeatures_,RigMetadata::Pointer meta_,Controls::Pointer controls_,MachineLearnedBehavior::Pointer machineLearnedBehavior_,RBFBehavior::Pointer rbfBehavior_,PSDNet::Pointer psds_,Joints::Pointer joints_,BlendShapes::Pointer blendShapes_,AnimatedMaps::Pointer animatedMaps_,MemoryResource * memRes_)
```

AST · строки 117–139

```
127 Инициализирует — : memRes{memRes_}, config{config_}, activeFeatures{activeFeatures_}, meta{std::move(meta_)}, controls{std::move(controls_)}, machineLearnedBehavior{std::move(machineLearnedBehavior_)}, rbfBehavior{std::move(rbfBehavior_)}, psds{std::move(psds_)}, joints{std::move(joints_)}, blendShapes{std::move(blendShapes_)}, animatedMaps{std::move(animatedMaps_)}
138 Пустое тело функции.
```

<a id="sym-90775"></a>

## rl4::RigLogicImpl::dump

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 141 · function

```
void rl4::RigLogicImpl::dump(BoundedIOStream * destination) const
```

AST · строки 141–151

```
142 Объявляет — terse::BinaryOutputArchive<BoundedIOStream> archive{destination};
143 Объявляет — terse::VirtualSerializerProxy<AnimatedMaps> animatedMapsProxy{animatedMaps.get()};
144 Объявляет — terse::VirtualSerializerProxy<BlendShapes> blendShapesProxy{blendShapes.get()};
145 Объявляет — terse::VirtualSerializerProxy<PSDNet> psdNetProxy{psds.get()};
146 Вызывает archive.setUserData(const_cast<Configuration*>(&config))
148 Операция — archive << config << *meta << *controls << *machineLearnedBehavior << *rbfBehavior << psdNetProxy << *joints << blendShapesProxy << animatedMapsProxy
```

<a id="sym-90776"></a>

## rl4::RigLogicImpl::getConfiguration

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 153 · function

```
const Configuration & rl4::RigLogicImpl::getConfiguration() const
```

Границы Ctags · строки 153–155

```
154 Возвращает config
```

<a id="sym-90777"></a>

## rl4::RigLogicImpl::getRigMetadata

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 157 · function

```
RigMetadata * rl4::RigLogicImpl::getRigMetadata() const
```

Возвращает результат meta.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–159

```
158 Возвращает meta.get()
```

<a id="sym-90778"></a>

## rl4::RigLogicImpl::getLODCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 161 · function

```
std::uint16_t rl4::RigLogicImpl::getLODCount() const
```

AST · строки 161–163

```
162 Возвращает meta->lodCount
```

<a id="sym-90779"></a>

## rl4::RigLogicImpl::getRBFSolverIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 165 · function

```
ConstArrayView<std::uint16_t> rl4::RigLogicImpl::getRBFSolverIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат rbfBehavior->getSolverIndicesForLOD с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–167

```
166 Возвращает rbfBehavior->getSolverIndicesForLOD(lod)
```

<a id="sym-90780"></a>

## rl4::RigLogicImpl::getMLOperationIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 169 · function

```
ConstArrayView<std::uint16_t> rl4::RigLogicImpl::getMLOperationIndicesForLOD(std::uint16_t lod,std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

Возвращает результат machineLearnedBehavior->getMLOperationIndicesForLOD с аргументами lod, mlTypeIndex, mlOperationSetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–173

```
172 Возвращает machineLearnedBehavior->getMLOperationIndicesForLOD(lod, mlTypeIndex, mlOperationSetIndex)
```

<a id="sym-90781"></a>

## rl4::RigLogicImpl::getBlendShapeChannelIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 175 · function

```
ConstArrayView<std::uint16_t> rl4::RigLogicImpl::getBlendShapeChannelIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат blendShapes->getBlendShapeChannelIndicesForLOD с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–177

```
176 Возвращает blendShapes->getBlendShapeChannelIndicesForLOD(lod)
```

<a id="sym-90782"></a>

## rl4::RigLogicImpl::getAnimatedMapIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 179 · function

```
ConstArrayView<std::uint16_t> rl4::RigLogicImpl::getAnimatedMapIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат animatedMaps->getAnimatedMapIndicesForLOD с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–181

```
180 Возвращает animatedMaps->getAnimatedMapIndicesForLOD(lod)
```

<a id="sym-90783"></a>

## rl4::RigLogicImpl::getJointIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 183 · function

```
ConstArrayView<std::uint16_t> rl4::RigLogicImpl::getJointIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат joints->getJointIndicesForLOD с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–185

```
184 Возвращает joints->getJointIndicesForLOD(lod)
```

<a id="sym-90784"></a>

## rl4::RigLogicImpl::getNeutralJointValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 187 · function

```
ConstArrayView<float> rl4::RigLogicImpl::getNeutralJointValues() const
```

Возвращает результат joints->getNeutralValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–189

```
188 Возвращает joints->getNeutralValues()
```

<a id="sym-90785"></a>

## rl4::RigLogicImpl::getJointVariableAttributeIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 191 · function

```
ConstArrayView<std::uint16_t> rl4::RigLogicImpl::getJointVariableAttributeIndices(std::uint16_t lod) const
```

Возвращает результат joints->getVariableAttributeIndices с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–193

```
192 Возвращает joints->getVariableAttributeIndices(lod)
```

<a id="sym-90786"></a>

## rl4::RigLogicImpl::getJointGroupCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 195 · function

```
std::uint16_t rl4::RigLogicImpl::getJointGroupCount() const
```

Возвращает результат joints->getJointGroupCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–197

```
196 Возвращает joints->getJointGroupCount()
```

<a id="sym-90787"></a>

## rl4::RigLogicImpl::getRBFSolverCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 199 · function

```
std::uint16_t rl4::RigLogicImpl::getRBFSolverCount() const
```

AST · строки 199–201

```
200 Возвращает meta->rbfSolverCount
```

<a id="sym-90788"></a>

## rl4::RigLogicImpl::getTwistCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 203 · function

```
std::uint16_t rl4::RigLogicImpl::getTwistCount() const
```

AST · строки 203–205

```
204 Возвращает meta->twistCount
```

<a id="sym-90789"></a>

## rl4::RigLogicImpl::getSwingCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 207 · function

```
std::uint16_t rl4::RigLogicImpl::getSwingCount() const
```

AST · строки 207–209

```
208 Возвращает meta->swingCount
```

<a id="sym-90790"></a>

## rl4::RigLogicImpl::getMeshCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 211 · function

```
std::uint16_t rl4::RigLogicImpl::getMeshCount() const
```

Возвращает результат machineLearnedBehavior->getMeshCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–213

```
212 Возвращает machineLearnedBehavior->getMeshCount()
```

<a id="sym-90791"></a>

## rl4::RigLogicImpl::getMeshRegionCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 215 · function

```
std::uint16_t rl4::RigLogicImpl::getMeshRegionCount(std::uint16_t meshIndex) const
```

Возвращает результат machineLearnedBehavior->getMeshRegionCount с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–217

```
216 Возвращает machineLearnedBehavior->getMeshRegionCount(meshIndex)
```

<a id="sym-90792"></a>

## rl4::RigLogicImpl::getMLTypeCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 219 · function

```
std::uint16_t rl4::RigLogicImpl::getMLTypeCount() const
```

AST · строки 219–221

```
220 Возвращает meta->mlTypeCount
```

<a id="sym-90793"></a>

## rl4::RigLogicImpl::getMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 223 · function

```
std::uint16_t rl4::RigLogicImpl::getMLOperationSetCount(std::uint16_t mlTypeIndex) const
```

Возвращает результат machineLearnedBehavior->getMLOperationSetCount с аргументами mlTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–225

```
224 Возвращает machineLearnedBehavior->getMLOperationSetCount(mlTypeIndex)
```

<a id="sym-90794"></a>

## rl4::RigLogicImpl::getMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 227 · function

```
std::uint16_t rl4::RigLogicImpl::getMLOperationCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

Возвращает результат machineLearnedBehavior->getMLOperationCount с аргументами mlTypeIndex, mlOperationSetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–229

```
228 Возвращает machineLearnedBehavior->getMLOperationCount(mlTypeIndex, mlOperationSetIndex)
```

<a id="sym-90795"></a>

## rl4::RigLogicImpl::createControlsInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 231 · function

```
ControlsInputInstance::Pointer rl4::RigLogicImpl::createControlsInstance(MemoryResource * instanceMemRes) const
```

Возвращает результат controls->createInstance с аргументами instanceMemRes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–233

```
232 Возвращает controls->createInstance(instanceMemRes)
```

<a id="sym-90796"></a>

## rl4::RigLogicImpl::createMachineLearnedBehaviorInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 235 · function

```
MachineLearnedBehaviorOutputInstance::Pointer rl4::RigLogicImpl::createMachineLearnedBehaviorInstance(MemoryResource * instanceMemRes) const
```

Возвращает результат machineLearnedBehavior->createInstance с аргументами instanceMemRes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает machineLearnedBehavior->createInstance(instanceMemRes)
```

<a id="sym-90797"></a>

## rl4::RigLogicImpl::createRBFBehaviorInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 240 · function

```
RBFBehaviorOutputInstance::Pointer rl4::RigLogicImpl::createRBFBehaviorInstance(MemoryResource * instanceMemRes) const
```

Возвращает результат rbfBehavior->createInstance с аргументами instanceMemRes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–242

```
241 Возвращает rbfBehavior->createInstance(instanceMemRes)
```

<a id="sym-90798"></a>

## rl4::RigLogicImpl::createPSDNetInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 244 · function

```
PSDNetOutputInstance::Pointer rl4::RigLogicImpl::createPSDNetInstance(MemoryResource * instanceMemRes) const
```

Возвращает результат psds->createInstance с аргументами instanceMemRes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–246

```
245 Возвращает psds->createInstance(instanceMemRes)
```

<a id="sym-90799"></a>

## rl4::RigLogicImpl::createJointsInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 248 · function

```
JointsOutputInstance::Pointer rl4::RigLogicImpl::createJointsInstance(MemoryResource * instanceMemRes) const
```

Возвращает результат joints->createInstance с аргументами instanceMemRes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–250

```
249 Возвращает joints->createInstance(instanceMemRes)
```

<a id="sym-90800"></a>

## rl4::RigLogicImpl::createBlendShapesInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 252 · function

```
BlendShapesOutputInstance::Pointer rl4::RigLogicImpl::createBlendShapesInstance(MemoryResource * instanceMemRes) const
```

Возвращает результат blendShapes->createInstance с аргументами instanceMemRes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–254

```
253 Возвращает blendShapes->createInstance(instanceMemRes)
```

<a id="sym-90801"></a>

## rl4::RigLogicImpl::createAnimatedMapsInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 256 · function

```
AnimatedMapsOutputInstance::Pointer rl4::RigLogicImpl::createAnimatedMapsInstance(MemoryResource * instanceMemRes) const
```

Возвращает результат animatedMaps->createInstance с аргументами instanceMemRes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–258

```
257 Возвращает animatedMaps->createInstance(instanceMemRes)
```

<a id="sym-90802"></a>

## rl4::RigLogicImpl::mapGUIToRawControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 260 · function

```
void rl4::RigLogicImpl::mapGUIToRawControls(RigInstance * instance) const
```

AST · строки 260–263

```
261 Объявляет — auto pRigInstance = castInstance(instance);
262 Вызывает controls->mapGUIToRaw(pRigInstance->getControlsInputInstance())
```

<a id="sym-90803"></a>

## rl4::RigLogicImpl::mapRawToGUIControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 265 · function

```
void rl4::RigLogicImpl::mapRawToGUIControls(RigInstance * instance) const
```

AST · строки 265–268

```
266 Объявляет — auto pRigInstance = castInstance(instance);
267 Вызывает controls->mapRawToGUI(pRigInstance->getControlsInputInstance())
```

<a id="sym-90804"></a>

## rl4::RigLogicImpl::calculateMLControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 270 · function

```
void rl4::RigLogicImpl::calculateMLControls(RigInstance * instance) const
```

AST · строки 270–275

```
271 Объявляет — auto pRigInstance = castInstance(instance);
272 Вызывает machineLearnedBehavior->calculate(pRigInstance->getControlsInputInstance(), pRigInstance->getMachineLearnedBehaviorOutputInstance(), pRigInstance->getLOD())
```

<a id="sym-90805"></a>

## rl4::RigLogicImpl::calculateMLControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 277 · function

```
void rl4::RigLogicImpl::calculateMLControls(RigInstance * instance,std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

AST · строки 277–288

```
281 Объявляет — auto pRigInstance = castInstance(instance);
282 Вызывает machineLearnedBehavior->calculate(pRigInstance->getControlsInputInstance(), pRigInstance->getMachineLearnedBehaviorOutputInstance(), pRigInstance->getLOD(), mlTypeIndex, mlOperationSetIndex, mlOperationIndex)
```

<a id="sym-90806"></a>

## rl4::RigLogicImpl::calculateRBFControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 290 · function

```
void rl4::RigLogicImpl::calculateRBFControls(RigInstance * instance) const
```

AST · строки 290–295

```
291 Объявляет — auto pRigInstance = castInstance(instance);
292 Вызывает rbfBehavior->calculate(pRigInstance->getControlsInputInstance(), pRigInstance->getRBFBehaviorOutputInstance(), pRigInstance->getLOD())
```

<a id="sym-90807"></a>

## rl4::RigLogicImpl::calculateRBFControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 297 · function

```
void rl4::RigLogicImpl::calculateRBFControls(RigInstance * instance,std::uint16_t solverIndex) const
```

AST · строки 297–303

```
298 Объявляет — auto pRigInstance = castInstance(instance);
299 Вызывает rbfBehavior->calculate(pRigInstance->getControlsInputInstance(), pRigInstance->getRBFBehaviorOutputInstance(), pRigInstance->getLOD(), solverIndex)
```

<a id="sym-90808"></a>

## rl4::RigLogicImpl::calculatePSDControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 305 · function

```
void rl4::RigLogicImpl::calculatePSDControls(RigInstance * instance) const
```

AST · строки 305–311

```
306 Объявляет — auto pRigInstance = castInstance(instance);
307 Объявляет — auto inputInstance = pRigInstance->getControlsInputInstance();
308 Объявляет — auto outputInstance = pRigInstance->getPSDNetOutputInstance();
309 Объявляет — auto lod = pRigInstance->getLOD();
310 Вызывает psds->calculate(inputInstance, outputInstance, lod)
```

<a id="sym-90809"></a>

## rl4::RigLogicImpl::calculateJoints

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 313 · function

```
void rl4::RigLogicImpl::calculateJoints(RigInstance * instance) const
```

AST · строки 313–316

```
314 Объявляет — auto pRigInstance = castInstance(instance);
315 Вызывает joints->calculate(pRigInstance->getControlsInputInstance(), pRigInstance->getJointsOutputInstance(), pRigInstance->getLOD())
```

<a id="sym-90810"></a>

## rl4::RigLogicImpl::calculateJoints

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 318 · function

```
void rl4::RigLogicImpl::calculateJoints(RigInstance * instance,std::uint16_t jointGroupIndex) const
```

AST · строки 318–324

```
319 Объявляет — auto pRigInstance = castInstance(instance);
320 Вызывает joints->calculate(pRigInstance->getControlsInputInstance(), pRigInstance->getJointsOutputInstance(), pRigInstance->getLOD(), jointGroupIndex)
```

<a id="sym-90811"></a>

## rl4::RigLogicImpl::calculateBlendShapes

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 326 · function

```
void rl4::RigLogicImpl::calculateBlendShapes(RigInstance * instance) const
```

AST · строки 326–331

```
327 Объявляет — auto pRigInstance = castInstance(instance);
328 Вызывает blendShapes->calculate(pRigInstance->getControlsInputInstance(), pRigInstance->getBlendShapesOutputInstance(), pRigInstance->getLOD())
```

<a id="sym-90812"></a>

## rl4::RigLogicImpl::calculateAnimatedMaps

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 333 · function

```
void rl4::RigLogicImpl::calculateAnimatedMaps(RigInstance * instance) const
```

AST · строки 333–338

```
334 Объявляет — auto pRigInstance = castInstance(instance);
335 Вызывает animatedMaps->calculate(pRigInstance->getControlsInputInstance(), pRigInstance->getAnimatedMapOutputInstance(), pRigInstance->getLOD())
```

<a id="sym-90813"></a>

## rl4::RigLogicImpl::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 340 · function

```
void rl4::RigLogicImpl::calculate(RigInstance * instance) const
```

AST · строки 340–347

```
341 Вызывает calculateMLControls(instance)
342 Вызывает calculateRBFControls(instance)
343 Вызывает calculatePSDControls(instance)
344 Вызывает calculateJoints(instance)
345 Вызывает calculateBlendShapes(instance)
346 Вызывает calculateAnimatedMaps(instance)
```

<a id="sym-90814"></a>

## rl4::RigLogicImpl::collectCalculationStats

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 349 · function

```
void rl4::RigLogicImpl::collectCalculationStats(const RigInstance * instance,Stats * stats) const
```

AST · строки 349–368

```
350 Объявляет — const auto lod = instance->getLOD();
351 Записывает в stats->calculationType значение activeFeatures.calculationType
352 Записывает в stats->floatingPointType значение activeFeatures.floatingPointType
353 Записывает в stats->rbfSolverCount значение static_cast<std::uint16_t>(rbfBehavior->getSolverIndicesForLOD(lod).size())
354 Записывает в stats->mlOperationCount значение {}
355 Цикл — for (std::uint16_t mlTypeIndex = {}; mlTypeIndex < meta->mlTypeCount; ++mlTypeIndex)
356   Объявляет — const auto mlOperationSetCount = machineLearnedBehavior->getMLOperationSetCount(mlTypeIndex);
357   Цикл — for (std::uint16_t mlOperationSetIndex = {}; mlOperationSetIndex < mlOperationSetCount; ++mlOperationSetIndex)
358     Объявляет — const auto mlOperationIndicesForLOD = machineLearnedBehavior->getMLOperationIndicesForLOD(lod, mlTypeIndex, mlOperationSetIndex);
360     Записывает в stats->mlOperationCount значение static_cast<std::uint16_t>(stats->mlOperationCount + mlOperationIndicesForLOD.size())
363 Записывает в stats->psdCount значение static_cast<std::uint16_t>(psds->getPSDOutputIndicesForLOD(lod).size())
364 Записывает в stats->blendShapeChannelCount значение static_cast<std::uint16_t>(blendShapes->getBlendShapeChannelIndicesForLOD(lod).size())
365 Записывает в stats->animatedMapCount значение static_cast<std::uint16_t>(animatedMaps->getAnimatedMapIndicesForLOD(lod).size())
366 Записывает в stats->jointCount значение static_cast<std::uint16_t>(joints->getJointIndicesForLOD(lod).size())
367 Записывает в stats->jointDeltaValueCount значение joints->getJointDeltaValueCountForLOD(lod)
```

<a id="sym-90815"></a>

## rl4::RigLogicImpl::getMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.cpp, строка 370 · function

```
MemoryResource * rl4::RigLogicImpl::getMemoryResource()
```

AST · строки 370–372

```
371 Возвращает memRes
```

<a id="sym-90816"></a>

## rl4::RigLogicImpl::RigLogicImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 27 · prototype

```
rl4::RigLogicImpl::RigLogicImpl(const Configuration & config_,ActiveFeatures activeFeatures_,RigMetadata::Pointer meta_,Controls::Pointer controls_,MachineLearnedBehavior::Pointer machineLearnedBehavior_,RBFBehavior::Pointer rbfBehavior_,PSDNet::Pointer psds_,Joints::Pointer joints_,BlendShapes::Pointer blendShapes_,AnimatedMaps::Pointer animatedMaps_,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0091.md#sym-90774)

<a id="sym-90817"></a>

## rl4::RigLogicImpl::dump

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 39 · prototype

```
void rl4::RigLogicImpl::dump(BoundedIOStream * destination) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90775)

<a id="sym-90818"></a>

## rl4::RigLogicImpl::getConfiguration

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 40 · prototype

```
const Configuration & rl4::RigLogicImpl::getConfiguration() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90776)

<a id="sym-90819"></a>

## rl4::RigLogicImpl::getRigMetadata

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 41 · prototype

```
RigMetadata * rl4::RigLogicImpl::getRigMetadata() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90777)

<a id="sym-90820"></a>

## rl4::RigLogicImpl::getLODCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 42 · prototype

```
std::uint16_t rl4::RigLogicImpl::getLODCount() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90778)

<a id="sym-90821"></a>

## rl4::RigLogicImpl::getRBFSolverIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 43 · prototype

```
ConstArrayView<std::uint16_t> rl4::RigLogicImpl::getRBFSolverIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90779)

<a id="sym-90822"></a>

## rl4::RigLogicImpl::getMLOperationIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 44 · prototype

```
ConstArrayView<std::uint16_t> rl4::RigLogicImpl::getMLOperationIndicesForLOD(std::uint16_t lod,std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90780)

<a id="sym-90823"></a>

## rl4::RigLogicImpl::getBlendShapeChannelIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 47 · prototype

```
ConstArrayView<std::uint16_t> rl4::RigLogicImpl::getBlendShapeChannelIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90781)

<a id="sym-90824"></a>

## rl4::RigLogicImpl::getAnimatedMapIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 48 · prototype

```
ConstArrayView<std::uint16_t> rl4::RigLogicImpl::getAnimatedMapIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90782)

<a id="sym-90825"></a>

## rl4::RigLogicImpl::getJointIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 49 · prototype

```
ConstArrayView<std::uint16_t> rl4::RigLogicImpl::getJointIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90783)

<a id="sym-90826"></a>

## rl4::RigLogicImpl::getNeutralJointValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 50 · prototype

```
ConstArrayView<float> rl4::RigLogicImpl::getNeutralJointValues() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90784)

<a id="sym-90827"></a>

## rl4::RigLogicImpl::getJointVariableAttributeIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 51 · prototype

```
ConstArrayView<std::uint16_t> rl4::RigLogicImpl::getJointVariableAttributeIndices(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90785)

<a id="sym-90828"></a>

## rl4::RigLogicImpl::getJointGroupCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 52 · prototype

```
std::uint16_t rl4::RigLogicImpl::getJointGroupCount() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90786)

<a id="sym-90829"></a>

## rl4::RigLogicImpl::getRBFSolverCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 53 · prototype

```
std::uint16_t rl4::RigLogicImpl::getRBFSolverCount() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90787)

<a id="sym-90830"></a>

## rl4::RigLogicImpl::getTwistCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 54 · prototype

```
std::uint16_t rl4::RigLogicImpl::getTwistCount() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90788)

<a id="sym-90831"></a>

## rl4::RigLogicImpl::getSwingCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 55 · prototype

```
std::uint16_t rl4::RigLogicImpl::getSwingCount() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90789)

<a id="sym-90832"></a>

## rl4::RigLogicImpl::getMeshCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 56 · prototype

```
std::uint16_t rl4::RigLogicImpl::getMeshCount() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90790)

<a id="sym-90833"></a>

## rl4::RigLogicImpl::getMeshRegionCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 57 · prototype

```
std::uint16_t rl4::RigLogicImpl::getMeshRegionCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90791)

<a id="sym-90834"></a>

## rl4::RigLogicImpl::getMLTypeCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 58 · prototype

```
std::uint16_t rl4::RigLogicImpl::getMLTypeCount() const
```

[Разбор связанной реализации](symbols-0091.md#sym-90792)

<a id="sym-90835"></a>

## rl4::RigLogicImpl::getMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 59 · prototype

```
std::uint16_t rl4::RigLogicImpl::getMLOperationSetCount(std::uint16_t mlTypeIndex) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90793)

<a id="sym-90836"></a>

## rl4::RigLogicImpl::getMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 60 · prototype

```
std::uint16_t rl4::RigLogicImpl::getMLOperationCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90794)

<a id="sym-90837"></a>

## rl4::RigLogicImpl::createControlsInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 62 · prototype

```
ControlsInputInstance::Pointer rl4::RigLogicImpl::createControlsInstance(MemoryResource * instanceMemRes) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90795)

<a id="sym-90838"></a>

## rl4::RigLogicImpl::createMachineLearnedBehaviorInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 63 · prototype

```
MachineLearnedBehaviorOutputInstance::Pointer rl4::RigLogicImpl::createMachineLearnedBehaviorInstance(MemoryResource * instanceMemRes) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90796)

<a id="sym-90839"></a>

## rl4::RigLogicImpl::createRBFBehaviorInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 64 · prototype

```
RBFBehaviorOutputInstance::Pointer rl4::RigLogicImpl::createRBFBehaviorInstance(MemoryResource * instanceMemRes) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90797)

<a id="sym-90840"></a>

## rl4::RigLogicImpl::createPSDNetInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 65 · prototype

```
PSDNetOutputInstance::Pointer rl4::RigLogicImpl::createPSDNetInstance(MemoryResource * instanceMemRes) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90798)

<a id="sym-90841"></a>

## rl4::RigLogicImpl::createJointsInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 66 · prototype

```
JointsOutputInstance::Pointer rl4::RigLogicImpl::createJointsInstance(MemoryResource * instanceMemRes) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90799)

<a id="sym-90842"></a>

## rl4::RigLogicImpl::createBlendShapesInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 67 · prototype

```
BlendShapesOutputInstance::Pointer rl4::RigLogicImpl::createBlendShapesInstance(MemoryResource * instanceMemRes) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90800)

<a id="sym-90843"></a>

## rl4::RigLogicImpl::createAnimatedMapsInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 68 · prototype

```
AnimatedMapsOutputInstance::Pointer rl4::RigLogicImpl::createAnimatedMapsInstance(MemoryResource * instanceMemRes) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90801)

<a id="sym-90844"></a>

## rl4::RigLogicImpl::mapGUIToRawControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 70 · prototype

```
void rl4::RigLogicImpl::mapGUIToRawControls(RigInstance * instance) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90802)

<a id="sym-90845"></a>

## rl4::RigLogicImpl::mapRawToGUIControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 71 · prototype

```
void rl4::RigLogicImpl::mapRawToGUIControls(RigInstance * instance) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90803)

<a id="sym-90846"></a>

## rl4::RigLogicImpl::calculateMLControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 72 · prototype

```
void rl4::RigLogicImpl::calculateMLControls(RigInstance * instance) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90804)

<a id="sym-90847"></a>

## rl4::RigLogicImpl::calculateMLControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 73 · prototype

```
void rl4::RigLogicImpl::calculateMLControls(RigInstance * instance,std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90805)

<a id="sym-90848"></a>

## rl4::RigLogicImpl::calculateRBFControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 77 · prototype

```
void rl4::RigLogicImpl::calculateRBFControls(RigInstance * instance) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90806)

<a id="sym-90849"></a>

## rl4::RigLogicImpl::calculateRBFControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 78 · prototype

```
void rl4::RigLogicImpl::calculateRBFControls(RigInstance * instance,std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90807)

<a id="sym-90850"></a>

## rl4::RigLogicImpl::calculatePSDControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 79 · prototype

```
void rl4::RigLogicImpl::calculatePSDControls(RigInstance * instance) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90808)

<a id="sym-90851"></a>

## rl4::RigLogicImpl::calculateJoints

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 80 · prototype

```
void rl4::RigLogicImpl::calculateJoints(RigInstance * instance) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90809)

<a id="sym-90852"></a>

## rl4::RigLogicImpl::calculateJoints

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 81 · prototype

```
void rl4::RigLogicImpl::calculateJoints(RigInstance * instance,std::uint16_t jointGroupIndex) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90810)

<a id="sym-90853"></a>

## rl4::RigLogicImpl::calculateBlendShapes

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 82 · prototype

```
void rl4::RigLogicImpl::calculateBlendShapes(RigInstance * instance) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90811)

<a id="sym-90854"></a>

## rl4::RigLogicImpl::calculateAnimatedMaps

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 83 · prototype

```
void rl4::RigLogicImpl::calculateAnimatedMaps(RigInstance * instance) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90812)

<a id="sym-90855"></a>

## rl4::RigLogicImpl::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 84 · prototype

```
void rl4::RigLogicImpl::calculate(RigInstance * instance) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90813)

<a id="sym-90856"></a>

## rl4::RigLogicImpl::collectCalculationStats

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 85 · prototype

```
void rl4::RigLogicImpl::collectCalculationStats(const RigInstance * instance,Stats * stats) const
```

[Разбор связанной реализации](symbols-0091.md#sym-90814)

<a id="sym-90857"></a>

## rl4::RigLogicImpl::getMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigLogicImpl.h, строка 87 · prototype

```
MemoryResource * rl4::RigLogicImpl::getMemoryResource()
```

[Разбор связанной реализации](symbols-0091.md#sym-90815)

<a id="sym-90858"></a>

## rl4::RigMetadata::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigMetadata.h, строка 47 · function

```
Pointer rl4::RigMetadata::create(const Configuration & config,const dna::Reader * reader,MemoryResource * memRes,InitializationMethod initializationMethod)
```

AST · строки 47–73

```
51 Объявляет — Pointer meta = UniqueInstance<RigMetadata>::with(memRes).create(memRes, initializationMethod);
52 Записывает в meta->coordinateSystem значение reader->getCoordinateSystem()
53 Записывает в meta->rotationSequence значение reader->getRotationSequence()
54 Записывает в meta->rotationSigns значение reader->getRotationSign()
55 Записывает в meta->lodCount значение reader->getLODCount()
56 Записывает в meta->guiControlCount значение reader->getGUIControlCount()
57 Записывает в meta->rawControlCount значение reader->getRawControlCount()
58 Записывает в meta->psdControlCount значение reader->getPSDCount()
59 Записывает в meta->jointGroupCount значение reader->getJointGroupCount()
60 Объявляет — const auto numAttrsPerJoint = (static_cast<std::uint8_t>(config.translationType) + static_cast<std::uint8_t>(config.rotationType) + static_cast<std::uint8_t>(config.scaleType));
63 Записывает в meta->jointAttributeCount значение static_cast<std::uint16_t>(reader->getJointCount() * numAttrsPerJoint)
64 Записывает в meta->blendShapeCount значение reader->getBlendShapeChannelCount()
65 Записывает в meta->animatedMapCount значение reader->getAnimatedMapCount()
66 Записывает в meta->mlControlCount значение reader->getMLControlCount()
67 Записывает в meta->mlTypeCount значение reader->getMLTypeCount()
68 Записывает в meta->rbfControlCount значение reader->getRBFPoseControlCount()
69 Записывает в meta->rbfSolverCount значение reader->getRBFSolverCount()
70 Записывает в meta->twistCount значение reader->getTwistCount()
71 Записывает в meta->swingCount значение reader->getSwingCount()
72 Возвращает meta
```

<a id="sym-90859"></a>

## rl4::RigMetadata::RigMetadata

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigMetadata.h, строка 75 · function

```
rl4::RigMetadata::RigMetadata(MemoryResource * memRes,InitializationMethod initializationMethod_)
```

AST · строки 75–95

```
75 Инициализирует — : coordinateSystem{}, rotationSequence{}, rotationSigns{}, lodCount{}, guiControlCount{}, rawControlCount{}, psdControlCount{}, mlControlCount{}, rbfControlCount{}, jointGroupCount{}, jointAttributeCount{}, blendShapeCount{}, animatedMapCount{}, mlTypeCount{}, rbfSolverCount{}, twistCount{}, swingCount{}, evaluators{memRes}, initializationMethod{initializationMethod_}
94 Пустое тело функции.
```

<a id="sym-90860"></a>

## rl4::RigMetadata::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigMetadata.h, строка 98 · function

```
void rl4::RigMetadata::serialize(Archive & archive)
```

Передаёт управление archive с аргументами coordinateSystem, rotationSequence, rotationSigns, lodCount, guiControlCount, rawControlCount, psdControlCount, mlControlCount, rbfControlCount, jointGroupCount, jointAttributeCount, blendShapeCount, animatedMapCount, mlTypeCount, rbfSolverCount, twistCount, swingCount, evaluators. Сам вызов записан как отдельная инструкция.

AST · строки 98–117

```
99 Вызывает archive(coordinateSystem, rotationSequence, rotationSigns, lodCount, guiControlCount, rawControlCount, psdControlCount, mlControlCount, rbfControlCount, jointGroupCount, jointAttributeCount, blendShapeCount, animatedMapCount, mlTypeCount, rbfSolverCount, twistCount, swingCount, evaluators)
```

<a id="sym-90861"></a>

## rl4::RigMetadata::popFrontEvaluator

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigMetadata.h, строка 119 · function

```
EvaluatorType rl4::RigMetadata::popFrontEvaluator()
```

AST · строки 119–123

```
120 Объявляет — std::uint16_t type = evaluators.front();
121 Вызывает evaluators.erase(evaluators.begin())
122 Возвращает static_cast<EvaluatorType>(type)
```

<a id="sym-90862"></a>

## rl4::RigMetadata::pushBackEvaluator

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/riglogic/RigMetadata.h, строка 125 · function

```
void rl4::RigMetadata::pushBackEvaluator(EvaluatorType id)
```

AST · строки 125–127

```
126 Вызывает evaluators.push_back(static_cast<std::uint16_t>(id))
```

<a id="sym-90863"></a>

## rl4::operator ==

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/system/simd/Utils.h, строка 17 · function

```
bool rl4::operator ==(const ActiveFeatures & lhs,const ActiveFeatures & rhs)
```

AST · строки 17–19

```
18 Возвращает (lhs.calculationType == rhs.calculationType) && (lhs.floatingPointType == rhs.floatingPointType)
```

<a id="sym-90864"></a>

## rl4::operator !=

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/system/simd/Utils.h, строка 21 · function

```
bool rl4::operator !=(const ActiveFeatures & lhs,const ActiveFeatures & rhs)
```

AST · строки 21–23

```
22 Возвращает !(lhs == rhs)
```

<a id="sym-90865"></a>

## rl4::getActiveFeatures

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/system/simd/Utils.h, строка 25 · function

```
ActiveFeatures rl4::getActiveFeatures(const Configuration & config)
```

AST · строки 25–92

```
26 Объявляет — ActiveFeatures result = {};
28 Объявляет — auto features = trimd::getCPUFeatures();
29 Вызывает RL_UNUSED(features)
30 Вызывает RL_UNUSED(config)
31 Ветка препроцессора — #ifdef RL_BUILD_WITH_SSE
32   Ветка препроцессора — #ifdef RL_DISABLE_RUNTIME_FEATURE_DETECTION
33     Записывает в features.SSE2 значение true
35   Если (features.SSE2 && ((config.calculationType == CalculationType::SSE) || (config.calculationType == CalculationType::AnyVector)))
37     Записывает в result.calculationType значение CalculationType::SSE
38     Записывает в result.floatingPointType значение FloatingPointType::Float
39     Ветка препроцессора — #ifdef RL_BUILD_WITH_HALF_FLOATS
40       Ветка препроцессора — #ifdef RL_DISABLE_RUNTIME_FEATURE_DETECTION
41         Записывает в features.F16C значение true
43       Если (features.F16C && (config.floatingPointType == FloatingPointType::HalfFloat))
44         Записывает в result.floatingPointType значение FloatingPointType::HalfFloat
47     Возвращает result
50 Ветка препроцессора — #ifdef RL_BUILD_WITH_AVX
51   Ветка препроцессора — #ifdef RL_DISABLE_RUNTIME_FEATURE_DETECTION
52     Записывает в features.AVX значение true
54   Если (features.AVX && ((config.calculationType == CalculationType::AVX) || (config.calculationType == CalculationType::AnyVector)))
56     Записывает в result.calculationType значение CalculationType::AVX
57     Записывает в result.floatingPointType значение FloatingPointType::Float
58     Ветка препроцессора — #ifdef RL_BUILD_WITH_HALF_FLOATS
59       Ветка препроцессора — #ifdef RL_DISABLE_RUNTIME_FEATURE_DETECTION
60         Записывает в features.F16C значение true
62       Если (features.F16C && (config.floatingPointType == FloatingPointType::HalfFloat))
63         Записывает в result.floatingPointType значение FloatingPointType::HalfFloat
66     Возвращает result
69 Ветка препроцессора — #ifdef RL_BUILD_WITH_NEON
70   Ветка препроцессора — #ifdef RL_DISABLE_RUNTIME_FEATURE_DETECTION
71     Записывает в features.NEON значение true
73   Если (features.NEON && ((config.calculationType == CalculationType::NEON) || (config.calculationType == CalculationType::AnyVector)))
75     Записывает в result.calculationType значение CalculationType::NEON
76     Записывает в result.floatingPointType значение FloatingPointType::Float
77     Ветка препроцессора — #ifdef RL_BUILD_WITH_HALF_FLOATS
78       Ветка препроцессора — #ifdef RL_DISABLE_RUNTIME_FEATURE_DETECTION
79         Записывает в features.FP16 значение true
81       Если (features.FP16 && (config.floatingPointType == FloatingPointType::HalfFloat))
82         Записывает в result.floatingPointType значение FloatingPointType::HalfFloat
85     Возвращает result
89 Записывает в result.calculationType значение CalculationType::Scalar
90 Записывает в result.floatingPointType значение FloatingPointType::Float
91 Возвращает result
```

<a id="sym-90866"></a>

## rl4::RuntimeTemplateInstantiator::invoke

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/system/simd/Utils.h, строка 98 · function

```
TReturnType rl4::RuntimeTemplateInstantiator::invoke(Args &&...args)
```

AST · строки 98–139

```
99 Объявляет — auto features = getActiveFeatures(*config);
100 Вызывает RL_UNUSED(features)
102 Ветка препроцессора — #ifdef RL_BUILD_WITH_SSE
103   Если (features.calculationType == CalculationType::SSE)
104     Ветка препроцессора — #ifdef RL_BUILD_WITH_HALF_FLOATS
105       Если (features.floatingPointType == FloatingPointType::HalfFloat)
106         Возвращает TClass<std::uint16_t, trimd::sse::F256, trimd::sse::F128>()(std::forward<Args>(args)...)
110     Возвращает TClass<float, trimd::sse::F256, trimd::sse::F128>()(std::forward<Args>(args)...)
114 Ветка препроцессора — #ifdef RL_BUILD_WITH_AVX
115   Если (features.calculationType == CalculationType::AVX)
116     Ветка препроцессора — #ifdef RL_BUILD_WITH_HALF_FLOATS
117       Если (features.floatingPointType == FloatingPointType::HalfFloat)
118         Возвращает TClass<std::uint16_t, trimd::avx::F256, trimd::sse::F128>()(std::forward<Args>(args)...)
122     Возвращает TClass<float, trimd::avx::F256, trimd::sse::F128>()(std::forward<Args>(args)...)
126 Ветка препроцессора — #ifdef RL_BUILD_WITH_NEON
127   Если (features.calculationType == CalculationType::NEON)
128     Ветка препроцессора — #ifdef RL_BUILD_WITH_HALF_FLOATS
129       Если (features.floatingPointType == FloatingPointType::HalfFloat)
130         Возвращает TClass<std::uint16_t, trimd::neon::F256, trimd::neon::F128>()(std::forward<Args>(args)...)
134     Возвращает TClass<float, trimd::neon::F256, trimd::neon::F128>()(std::forward<Args>(args)...)
138 Возвращает TClass<float, trimd::scalar::F256, trimd::scalar::F128>()(std::forward<Args>(args)...)
```

<a id="sym-90867"></a>

## rl4::Extent::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/Extent.h, строка 13 · function

```
std::uint32_t rl4::Extent::size() const
```

AST · строки 13–15

```
14 Возвращает rows * cols
```

<a id="sym-90868"></a>

## rl4::Extent::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/Extent.h, строка 18 · function

```
void rl4::Extent::serialize(Archive & archive)
```

Передаёт управление archive с аргументами rows, cols. Сам вызов записан как отдельная инструкция.

AST · строки 18–20

```
19 Вызывает archive(rows, cols)
```

<a id="sym-90869"></a>

## rl4::operator ==

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/Extent.h, строка 23 · function

```
bool rl4::operator ==(const Extent & lhs,const Extent & rhs)
```

AST · строки 23–25

```
24 Возвращает (lhs.rows == rhs.rows && lhs.cols == rhs.cols)
```

<a id="sym-90870"></a>

## rl4::operator !=

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/Extent.h, строка 27 · function

```
bool rl4::operator !=(const Extent & lhs,const Extent & rhs)
```

AST · строки 27–29

```
28 Возвращает !(lhs == rhs)
```

<a id="sym-90871"></a>

## rl4::LODSpec::LODSpec

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/LODSpec.h, строка 16 · function

```
rl4::LODSpec::LODSpec(MemoryResource * memRes)
```

AST · строки 16–19

```
16 Инициализирует — : indicesPerLOD{memRes}, count{}
18 Пустое тело функции.
```

<a id="sym-90872"></a>

## rl4::LODSpec::LODSpec

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/LODSpec.h, строка 21 · function

```
rl4::LODSpec::LODSpec(Matrix<T> && indicesPerLOD_,T count_)
```

AST · строки 21–24

```
21 Инициализирует — : indicesPerLOD{std::move(indicesPerLOD_)}, count{count_}
23 Пустое тело функции.
```

<a id="sym-90873"></a>

## rl4::LODSpec::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/LODSpec.h, строка 27 · function

```
void rl4::LODSpec::serialize(Archive & archive)
```

Передаёт управление archive с аргументами indicesPerLOD, count. Сам вызов записан как отдельная инструкция.

AST · строки 27–29

```
28 Вызывает archive(indicesPerLOD, count)
```

<a id="sym-90874"></a>

## rl4::PaddedBlockView::PaddedBlockView

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/PaddedBlockView.h, строка 21 · prototype

```
rl4::PaddedBlockView::PaddedBlockView()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90875"></a>

## rl4::PaddedBlockView::PaddedBlockView

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/PaddedBlockView.h, строка 22 · function

```
rl4::PaddedBlockView::PaddedBlockView(std::uint32_t viewRowCount,std::uint32_t paddedRowCount,std::uint32_t blockHeight,std::uint32_t padTo)
```

AST · строки 22–49

```
22 Инициализирует — : size{viewRowCount}
25 Объявляет — const bool endsWithPadToBlock = (paddedRowCount % blockHeight) == padTo;
27 Объявляет — const bool isViewBoundaryInLastPadToRows = (paddedRowCount - viewRowCount) < padTo;
29 Объявляет — const bool isViewBoundaryInLastPadToBlock = (endsWithPadToBlock && isViewBoundaryInLastPadToRows);
32 Объявляет — const std::uint32_t padToTarget = (isViewBoundaryInLastPadToBlock ? padTo : blockHeight);
33 Объявляет — const std::uint32_t paddedViewRowCount = extd::roundUp(viewRowCount, padToTarget);
35 Объявляет — const bool isViewBoundaryOnBlockBoundary = (paddedViewRowCount == viewRowCount);
39 Объявляет — const bool maskOffLastBlock = (!isViewBoundaryOnBlockBoundary && !isViewBoundaryInLastPadToBlock);
43 Записывает в sizePaddedToLastFullBlock значение paddedViewRowCount - (paddedViewRowCount % blockHeight)
47 Записывает в sizePaddedToSecondLastFullBlock значение (maskOffLastBlock ? sizePaddedToLastFullBlock - blockHeight : sizePaddedToLastFullBlock)
```

<a id="sym-90876"></a>

## rl4::PaddedBlockView::PaddedBlockView

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/PaddedBlockView.h, строка 51 · function

```
rl4::PaddedBlockView::PaddedBlockView(std::uint32_t viewRowCount,std::uint32_t boundaryRowCountPaddedToLastFullBlock,std::uint32_t boundaryRowCountPaddedToSecondLastFullBlock)
```

AST · строки 51–57

```
53 Инициализирует — : size{viewRowCount}, sizePaddedToLastFullBlock{boundaryRowCountPaddedToLastFullBlock}, sizePaddedToSecondLastFullBlock{boundaryRowCountPaddedToSecondLastFullBlock}
56 Пустое тело функции.
```

<a id="sym-90877"></a>

## rl4::PaddedBlockView::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/PaddedBlockView.h, строка 60 · function

```
void rl4::PaddedBlockView::serialize(Archive & archive)
```

Передаёт управление archive с аргументами size, sizePaddedToLastFullBlock, sizePaddedToSecondLastFullBlock. Сам вызов записан как отдельная инструкция.

AST · строки 60–62

```
61 Вызывает archive(size, sizePaddedToLastFullBlock, sizePaddedToSecondLastFullBlock)
```

<a id="sym-90878"></a>

## rl4::FloatArray::FloatArray

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/bpcm/FloatArray.h, строка 20 · function

```
rl4::FloatArray::FloatArray(MemoryResource * memRes)
```

AST · строки 20–23

```
20 Инициализирует — : fp32{memRes}, fp16{memRes}
22 Пустое тело функции.
```

<a id="sym-90879"></a>

## rl4::FloatArray::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/bpcm/FloatArray.h, строка 26 · function

```
void rl4::FloatArray::load(Archive & archive)
```

AST · строки 26–30

```
27 Объявляет — const Configuration* config = static_cast<Configuration*>(archive.getUserData());
28 Объявляет — RuntimeTemplateInstantiator instantiator{config};
29 Вызывает instantiator.invoke<FloatArrayDeserializer, void>(*this, archive)
```

<a id="sym-90880"></a>

## rl4::FloatArray::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/bpcm/FloatArray.h, строка 33 · function

```
void rl4::FloatArray::save(Archive & archive)
```

AST · строки 33–37

```
34 Объявляет — const Configuration* config = static_cast<Configuration*>(archive.getUserData());
35 Объявляет — RuntimeTemplateInstantiator instantiator{config};
36 Вызывает instantiator.invoke<FloatArraySerializer, void>(*this, archive)
```

<a id="sym-90881"></a>

## rl4::FloatArray::data

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/bpcm/FloatArray.h, строка 40 · function

```
std::enable_if<std::is_same<T,float>::value,T * >::type rl4::FloatArray::data()
```

Возвращает результат fp32.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–42

```
41 Возвращает fp32.data()
```

<a id="sym-90882"></a>

## rl4::FloatArray::data

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/bpcm/FloatArray.h, строка 45 · function

```
std::enable_if<std::is_same<T,std::uint16_t>::value,T * >::type rl4::FloatArray::data()
```

Возвращает результат fp16.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–47

```
46 Возвращает fp16.data()
```

<a id="sym-90883"></a>

## rl4::FloatArray::data

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/bpcm/FloatArray.h, строка 50 · function

```
std::enable_if<std::is_same<T,float>::value,const T * >::type rl4::FloatArray::data() const
```

Возвращает результат fp32.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–52

```
51 Возвращает fp32.data()
```

<a id="sym-90884"></a>

## rl4::FloatArray::data

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/bpcm/FloatArray.h, строка 55 · function

```
std::enable_if<std::is_same<T,std::uint16_t>::value,const T * >::type rl4::FloatArray::data() const
```

Возвращает результат fp16.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–57

```
56 Возвращает fp16.data()
```

<a id="sym-90885"></a>

## rl4::FloatArray::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/bpcm/FloatArray.h, строка 60 · function

```
std::enable_if<std::is_same<T,float>::value,std::size_t>::type rl4::FloatArray::size() const
```

Возвращает результат fp32.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–62

```
61 Возвращает fp32.size()
```

<a id="sym-90886"></a>

## rl4::FloatArray::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/bpcm/FloatArray.h, строка 65 · function

```
std::enable_if<std::is_same<T,std::uint16_t>::value,std::size_t>::type rl4::FloatArray::size() const
```

Возвращает результат fp16.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–67

```
66 Возвращает fp16.size()
```

<a id="sym-90887"></a>

## rl4::FloatArray::resize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/bpcm/FloatArray.h, строка 70 · function

```
std::enable_if<std::is_same<T,float>::value,void>::type rl4::FloatArray::resize(std::size_t newSize)
```

Возвращает результат fp32.resize с аргументами newSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–72

```
71 Возвращает fp32.resize(newSize)
```

<a id="sym-90888"></a>

## rl4::FloatArray::resize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/bpcm/FloatArray.h, строка 75 · function

```
std::enable_if<std::is_same<T,std::uint16_t>::value,void>::type rl4::FloatArray::resize(std::size_t newSize)
```

Возвращает результат fp16.resize с аргументами newSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–77

```
76 Возвращает fp16.resize(newSize)
```

<a id="sym-90889"></a>

## rl4::FloatArrayDeserializer::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/bpcm/FloatArray.h, строка 84 · function

```
void rl4::FloatArrayDeserializer::operator ()(FloatArray & instance,TArchive & archive)
```

Передаёт управление archive с аргументами instance.fp32. Сам вызов записан как отдельная инструкция.

AST · строки 84–86

```
85 Вызывает archive(instance.fp32)
```

<a id="sym-90890"></a>

## rl4::FloatArrayDeserializer::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/bpcm/FloatArray.h, строка 93 · function

```
void rl4::FloatArrayDeserializer::operator ()(FloatArray & instance,TArchive & archive)
```

AST · строки 93–106

```
94 Вызывает archive(instance.fp32)
95 Вызывает assert(instance.fp32.size() % TF128::size() == 0)
96 Вызывает instance.fp16.resize(instance.fp32.size())
97 Цикл — for (std::uint32_t blkOffset = {}; blkOffset < instance.fp32.size(); blkOffset += static_cast<std::uint32_t>(TF128::size()))
99   Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__) && (__GNUC__ < 7)
100     Вызывает TF128::fromAlignedSource(instance.fp32.data() + blkOffset).unalignedStore(instance.fp16.data() + blkOffset)
101     Ветка препроцессора — #else
102       Вызывает TF128::fromAlignedSource(instance.fp32.data() + blkOffset).alignedStore(instance.fp16.data() + blkOffset)
105 Вызывает instance.fp32.clear()
```

<a id="sym-90891"></a>

## rl4::FloatArraySerializer::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/bpcm/FloatArray.h, строка 113 · function

```
void rl4::FloatArraySerializer::operator ()(FloatArray & instance,TArchive & archive)
```

Передаёт управление archive с аргументами instance.fp32. Сам вызов записан как отдельная инструкция.

AST · строки 113–115

```
114 Вызывает archive(instance.fp32)
```

<a id="sym-90892"></a>

## rl4::FloatArraySerializer::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/bpcm/FloatArray.h, строка 122 · function

```
void rl4::FloatArraySerializer::operator ()(FloatArray & instance,TArchive & archive)
```

AST · строки 122–135

```
123 Вызывает assert(instance.fp16.size() % TF128::size() == 0)
124 Вызывает instance.fp32.resize(instance.fp16.size())
125 Цикл — for (std::uint32_t blkOffset = {}; blkOffset < instance.fp16.size(); blkOffset += static_cast<std::uint32_t>(TF128::size()))
127   Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__) && (__GNUC__ < 7)
128     Вызывает TF128::fromAlignedSource(instance.fp16.data() + blkOffset).unalignedStore(instance.fp32.data() + blkOffset)
129     Ветка препроцессора — #else
130       Вызывает TF128::fromAlignedSource(instance.fp16.data() + blkOffset).alignedStore(instance.fp32.data() + blkOffset)
133 Вызывает archive(instance.fp32)
134 Вызывает instance.fp32.clear()
```

<a id="sym-90893"></a>

## rl4::bpcm::Optimizer::optimize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/bpcm/Optimizer.h, строка 20 · function

```
std::uint32_t rl4::bpcm::Optimizer::optimize(float * dest,const float * source,Extent dimensions)
```

AST · строки 20–49

```
21 Объявляет — const std::uint32_t remainder = dimensions.rows % BlockHeight;
22 Объявляет — const std::uint32_t target = dimensions.rows - remainder;
23 Объявляет — std::uint32_t offset = {};
25 Цикл — for (std::uint32_t row = {}; row < target; row += BlockHeight)
26   Цикл — for (std::uint32_t col = {}; col < dimensions.cols; ++col)
27     Цикл — for (std::uint32_t base = {}; base < Stride; ++base)
28       Цикл — for (std::uint32_t blkIdx = base; blkIdx < BlockHeight; blkIdx += Stride, ++offset)
29         Записывает в dest[offset] значение source[(row + blkIdx) * dimensions.cols + col]
35 Объявляет — const std::uint32_t paddedBlockHeight = extd::roundUp(remainder, PadTo);
36 Цикл — for (std::uint32_t row = target; row < dimensions.rows; row += remainder)
37   Цикл — for (std::uint32_t col = 0u; col < dimensions.cols; ++col)
38     Цикл — for (std::uint32_t base = {}; base < Stride; ++base)
39       Цикл — for (std::uint32_t blkIdx = base; blkIdx < remainder; blkIdx += Stride, ++offset)
40         Записывает в dest[offset] значение source[(row + blkIdx) * dimensions.cols + col]
43       Обновляет offset операцией += с (paddedBlockHeight - remainder) / Stride
48 Возвращает offset
```

<a id="sym-90894"></a>

## rl4::bpcm::Optimizer::optimize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/types/bpcm/Optimizer.h, строка 51 · function

```
std::uint32_t rl4::bpcm::Optimizer::optimize(std::uint16_t * dest,const float * source,Extent dimensions)
```

AST · строки 51–118

```
52 Объявляет — static constexpr std::size_t alignment = TFVec::alignment();
53 Объявляет — const std::uint32_t remainder = dimensions.rows % BlockHeight;
54 Объявляет — const std::uint32_t target = dimensions.rows - remainder;
55 Объявляет — std::uint32_t offset = {};
57 Цикл — for (std::uint32_t row = {}; row < target; row += BlockHeight)
58   Цикл — for (std::uint32_t col = {}; col < dimensions.cols; ++col)
59     Объявляет — alignas(alignment) float input[BlockHeight];
60     Объявляет — alignas(alignment) std::uint16_t output[BlockHeight];
62     Цикл — for (std::uint32_t base = {}, inIdx = {}; base < Stride; ++base)
63       Цикл — for (std::uint32_t blkIdx = base; blkIdx < BlockHeight; blkIdx += Stride)
64         Записывает в input[inIdx++] значение source[(row + blkIdx) * dimensions.cols + col]
68     Цикл — for (std::uint32_t blkOffset = {}; blkOffset < BlockHeight; blkOffset += static_cast<std::uint32_t>(TFVec::size()))
70       Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__) && (__GNUC__ < 7)
71         Вызывает TFVec::fromAlignedSource(input + blkOffset).unalignedStore(output + blkOffset)
72         Ветка препроцессора — #else
73           Вызывает TFVec::fromAlignedSource(input + blkOffset).alignedStore(output + blkOffset)
77     Цикл — for (std::uint32_t blkIdx = {}; blkIdx < BlockHeight; ++blkIdx, ++offset)
78       Записывает в dest[offset] значение output[blkIdx]
83 Объявляет — const std::uint32_t paddedBlockHeight = extd::roundUp(remainder, PadTo);
84 Цикл — for (std::uint32_t row = target; row < dimensions.rows; row += remainder)
85   Цикл — for (std::uint32_t col = {}; col < dimensions.cols; ++col)
86     Объявляет — alignas(alignment) float input[BlockHeight] = {};
87     Объявляет — alignas(alignment) std::uint16_t output[BlockHeight] = {};
89     Цикл — for (std::uint32_t base = {}, inIdx = {}; base < Stride; ++base)
90       Цикл — for (std::uint32_t blkIdx = base; blkIdx < remainder; blkIdx += Stride)
91         Записывает в input[inIdx++] значение source[(row + blkIdx) * dimensions.cols + col]
93       Обновляет inIdx операцией += с (paddedBlockHeight - remainder) / Stride
96     Цикл — for (std::uint32_t blkOffset = {}; blkOffset < BlockHeight; blkOffset += static_cast<std::uint32_t>(TFVec::size()))
98       Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__) && (__GNUC__ < 7)
99         Вызывает TFVec::fromAlignedSource(input + blkOffset).unalignedStore(output + blkOffset)
100         Ветка препроцессора — #else
101           Вызывает TFVec::fromAlignedSource(input + blkOffset).alignedStore(output + blkOffset)
108     Вызывает ASSUME_TRUE(paddedBlockHeight <= BlockHeight)
111     Цикл — for (std::uint32_t blkIdx = {}; blkIdx < paddedBlockHeight; ++blkIdx, ++offset)
112       Записывает в dest[offset] значение output[blkIdx]
117 Возвращает offset
```

<a id="sym-90895"></a>

## extd::clamp

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/utils/Extd.h, строка 31 · function

```
T extd::clamp(T value,T low,T high)
```

AST · строки 31–33

```
32 Возвращает std::min(std::max(value, low), high)
```

<a id="sym-90896"></a>

## extd::roundUp

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/utils/Extd.h, строка 36 · function

```
T extd::roundUp(T number,T multiple)
```

AST · строки 36–38

```
37 Возвращает static_cast<T>(((number + multiple - 1) / multiple) * multiple)
```

<a id="sym-90897"></a>

## extd::interpolate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/utils/Extd.h, строка 41 · function

```
T extd::interpolate(T a,T b,T weight)
```

AST · строки 41–43

```
42 Возвращает a * (static_cast<T>(1) - weight) + b * weight
```

<a id="sym-90898"></a>

## extd::contains

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/utils/Extd.h, строка 46 · function

```
bool extd::contains(TInputIterator first,TInputIterator last,const T & value)
```

AST · строки 46–48

```
47 Возвращает std::find(first, last, value) != last
```

<a id="sym-90899"></a>

## extd::contains

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/utils/Extd.h, строка 51 · function

```
bool extd::contains(const TContainer & container,const T & value)
```

AST · строки 51–53

```
52 Возвращает contains(std::begin(container), std::end(container), value)
```

<a id="sym-90900"></a>

## extd::contains

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/utils/Extd.h, строка 56 · function

```
bool extd::contains(const std::set<T> & container,const T & value)
```

AST · строки 56–58

```
57 Возвращает container.find(value) != container.end()
```

<a id="sym-90901"></a>

## extd::filter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/utils/Extd.h, строка 61 · function

```
void extd::filter(std::vector<T,Args...> & source,Predicate pred)
```

AST · строки 61–69

```
62 Вызывает source.erase(std::remove_if(std::begin(source), std::end(source), [&source, &pred](const T& value) { const auto index = static_cast<std::size_t>(&value - &(source.front())); return !pred(value, index); }), source.end())
```

<a id="sym-90902"></a>

## extd::filter::__anon37913dae0102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/utils/Extd.h, строка 64 · function

```
extd::filter::__anon37913dae0102(const T& value)
```

Лямбда AST · строки 64–67

```
64 Захват лямбды — [&source, &pred]
65 Объявляет — const auto index = static_cast<std::size_t>(&value - &(source.front()));
66 Возвращает !pred(value, index)
```

<a id="sym-90903"></a>

## extd::filter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/utils/Extd.h, строка 72 · function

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

<a id="sym-90904"></a>

## extd::filter::__anon37913dae0202

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/utils/Extd.h, строка 74 · function

```
extd::filter::__anon37913dae0202(const value_type& value)
```

Лямбда AST · строки 74–77

```
74 Захват лямбды — [&source, &pred]
75 Объявляет — const auto index = static_cast<std::size_t>(&value - source.data());
76 Возвращает !pred(value, index)
```

<a id="sym-90905"></a>

## extd::impl::LUTFilter::LUTFilter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/utils/Extd.h, строка 92 · function

```
extd::impl::LUTFilter::LUTFilter(const TLUT & lut_)
```

AST · строки 92–94

```
92 Инициализирует — : lut{lut_}
93 Пустое тело функции.
```

<a id="sym-90906"></a>

## extd::impl::LUTFilter::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/utils/Extd.h, строка 97 · function

```
std::enable_if<ChosenStrategy==LUTStrategy::ByValue,bool>::type extd::impl::LUTFilter::operator ()(const T & value,std::size_t)
```

Возвращает результат contains с аргументами lut, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает contains(lut, value)
```

<a id="sym-90907"></a>

## extd::impl::LUTFilter::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/utils/Extd.h, строка 103 · function

```
std::enable_if<ChosenStrategy==LUTStrategy::ByPosition,bool>::type extd::impl::LUTFilter::operator ()(const T &,std::size_t index)
```

Возвращает результат contains с аргументами lut, index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает contains(lut, index)
```

<a id="sym-90908"></a>

## extd::byValue

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/utils/Extd.h, строка 115 · function

```
impl::LUTFilter<TLookUpTable,impl::LUTStrategy::ByValue> extd::byValue(const TLookUpTable & lookUpTable)
```

AST · строки 115–117

```
116 Возвращает impl::LUTFilter<TLookUpTable, impl::LUTStrategy::ByValue>{lookUpTable}
```

<a id="sym-90909"></a>

## extd::byPosition

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/utils/Extd.h, строка 120 · function

```
impl::LUTFilter<TLookUpTable,impl::LUTStrategy::ByPosition> extd::byPosition(const TLookUpTable & lookUpTable)
```

AST · строки 120–122

```
121 Возвращает impl::LUTFilter<TLookUpTable, impl::LUTStrategy::ByPosition>{lookUpTable}
```

<a id="sym-90910"></a>

## extd::minOf

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/utils/Extd.h, строка 125 · function

```
TContainer::value_type extd::minOf(const TContainer & container,TComparator && comparator)
```

AST · строки 125–129

```
126 Операция — using ValueType = typename TContainer::value_type;
127 Объявляет — const auto it = std::min_element(container.begin(), container.end(), comparator);
128 Возвращает (it == container.end() ? ValueType{} : *it)
```

<a id="sym-90911"></a>

## extd::minOf

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/utils/Extd.h, строка 132 · function

```
TContainer::value_type extd::minOf(const TContainer & container)
```

AST · строки 132–136

```
133 Операция — using ValueType = typename TContainer::value_type;
134 Объявляет — const auto compare = [](const ValueType& lhs, const ValueType& rhs) { return lhs < rhs; };
135 Возвращает minOf(container, compare)
```

<a id="sym-90912"></a>

## extd::minOf::__anon37913dae0302

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/utils/Extd.h, строка 134 · function

```
extd::minOf::__anon37913dae0302(const ValueType& lhs, const ValueType& rhs)
```

Лямбда AST · строки 134–134

```
134 Захват лямбды — []
134 Возвращает lhs < rhs
```

<a id="sym-90913"></a>

## extd::maxOf

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/utils/Extd.h, строка 139 · function

```
TContainer::value_type extd::maxOf(const TContainer & container,TComparator && comparator)
```

AST · строки 139–143

```
140 Операция — using ValueType = typename TContainer::value_type;
141 Объявляет — const auto it = std::max_element(container.begin(), container.end(), comparator);
142 Возвращает (it == container.end() ? ValueType{} : *it)
```

<a id="sym-90914"></a>

## extd::maxOf

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/utils/Extd.h, строка 146 · function

```
TContainer::value_type extd::maxOf(const TContainer & container)
```

AST · строки 146–150

```
147 Операция — using ValueType = typename TContainer::value_type;
148 Объявляет — const auto compare = [](const ValueType& lhs, const ValueType& rhs) { return lhs < rhs; };
149 Возвращает maxOf(container, compare)
```

<a id="sym-90915"></a>

## extd::maxOf::__anon37913dae0402

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/utils/Extd.h, строка 148 · function

```
extd::maxOf::__anon37913dae0402(const ValueType& lhs, const ValueType& rhs)
```

Лямбда AST · строки 148–148

```
148 Захват лямбды — []
148 Возвращает lhs < rhs
```

<a id="sym-90916"></a>

## extd::copy

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/utils/Extd.h, строка 153 · function

```
void extd::copy(const TSource & source,TDestination & destination)
```

AST · строки 153–155

```
154 Вызывает std::copy(std::begin(source), std::end(source), std::back_inserter(destination))
```

<a id="sym-90917"></a>

## extd::copy

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/utils/Extd.h, строка 158 · function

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

<a id="sym-90918"></a>

## extd::advanced

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/utils/Extd.h, строка 173 · function

```
TIterator extd::advanced(TIterator source,TDistance distance)
```

AST · строки 173–176

```
174 Вызывает std::advance(source, static_cast<typename std::iterator_traits<TIterator>::difference_type>(distance))
175 Возвращает source
```

<a id="sym-90919"></a>

## extd::advanceWhile

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/utils/Extd.h, строка 179 · function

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

<a id="sym-90920"></a>

## rl4::VersionInfo::getMajorVersion

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/version/RLVersionInfo.cpp, строка 20 · function

```
int rl4::VersionInfo::getMajorVersion()
```

AST · строки 20–22

```
21 Возвращает majorVersion
```

<a id="sym-90921"></a>

## rl4::VersionInfo::getMinorVersion

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/version/RLVersionInfo.cpp, строка 24 · function

```
int rl4::VersionInfo::getMinorVersion()
```

AST · строки 24–26

```
25 Возвращает minorVersion
```

<a id="sym-90922"></a>

## rl4::VersionInfo::getPatchVersion

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/version/RLVersionInfo.cpp, строка 28 · function

```
int rl4::VersionInfo::getPatchVersion()
```

AST · строки 28–30

```
29 Возвращает patchVersion
```

<a id="sym-90923"></a>

## rl4::VersionInfo::getVersionString

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/riglogic/version/RLVersionInfo.cpp, строка 32 · function

```
StringView rl4::VersionInfo::getVersionString()
```

AST · строки 32–34

```
33 Возвращает {versionString, std::strlen(versionString)}
```

<a id="sym-90924"></a>

## sc::StatusProvider::StatusProvider

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Provider.cpp, строка 13 · function

```
sc::StatusProvider::StatusProvider(std::initializer_list<StatusCode> statuses)
```

AST · строки 13–19

```
16 Вызывает assert(StatusCodeRegistry::insert(statuses))
18 Вызывает static_cast<void>(statuses)
```

<a id="sym-90925"></a>

## sc::StatusProvider::reset

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Provider.cpp, строка 21 · function

```
void sc::StatusProvider::reset()
```

Передаёт управление StatusStorage::reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–23

```
22 Вызывает StatusStorage::reset()
```

<a id="sym-90926"></a>

## sc::StatusProvider::get

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Provider.cpp, строка 25 · function

```
StatusCode sc::StatusProvider::get()
```

Возвращает результат StatusStorage::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–27

```
26 Возвращает StatusStorage::get()
```

<a id="sym-90927"></a>

## sc::StatusProvider::isOk

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Provider.cpp, строка 29 · function

```
bool sc::StatusProvider::isOk()
```

Возвращает результат StatusStorage::isOk без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–31

```
30 Возвращает StatusStorage::isOk()
```

<a id="sym-90928"></a>

## sc::StatusProvider::set

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Provider.cpp, строка 33 · function

```
void sc::StatusProvider::set(StatusCode status)
```

AST · строки 33–36

```
34 Записывает в status.message значение execHook(status, 0ul, status.message)
35 Вызывает execSet(status)
```

<a id="sym-90929"></a>

## sc::StatusProvider::execSet

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Provider.cpp, строка 38 · function

```
void sc::StatusProvider::execSet(StatusCode status)
```

Передаёт управление StatusStorage::set с аргументами status. Сам вызов записан как отдельная инструкция.

AST · строки 38–40

```
39 Вызывает StatusStorage::set(status)
```

<a id="sym-90930"></a>

## sc::StatusProvider::execHook

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Provider.cpp, строка 42 · function

```
const char * sc::StatusProvider::execHook(StatusCode status,std::size_t index,const char * data)
```

AST · строки 42–45

```
43 Объявляет — auto hook = StatusStorage::getHook();
44 Возвращает (hook == nullptr ? data : hook(status, index, data))
```

<a id="sym-90931"></a>

## sc::getRegistry

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Registry.cpp, строка 20 · function

```
std::unordered_set<int> & sc::getRegistry()
```

Границы Ctags · строки 20–30

```
21 Ветка препроцессора — #ifdef __clang__
22   Операция — #pragma clang diagnostic push
23   Операция — #pragma clang diagnostic ignored "-Wexit-time-destructors"
25 Объявляет — static std::unordered_set<int> registry;
26 Ветка препроцессора — #ifdef __clang__
27   Операция — #pragma clang diagnostic pop
29 Возвращает registry
```

<a id="sym-90932"></a>

## sc::StatusCodeRegistry::insert

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Registry.cpp, строка 32 · function

```
bool sc::StatusCodeRegistry::insert(std::initializer_list<StatusCode> statuses)
```

AST · строки 32–50

```
33 Объявляет — auto& registry = getRegistry();
34 Ветка препроцессора — #ifdef __clang__
35   Операция — #pragma clang diagnostic push
36   Операция — #pragma clang diagnostic ignored "-Wexit-time-destructors"
38 Объявляет — static std::mutex mut;
39 Ветка препроцессора — #ifdef __clang__
40   Операция — #pragma clang diagnostic pop
42 Объявляет — std::lock_guard<std::mutex> lock{mut};
44 Вызывает registry.insert(OK.code)
45 Объявляет — bool allUnique = true;
46 Перебор — for (auto s : statuses)
47   Записывает в allUnique значение allUnique && registry.insert(s.code).second
49 Возвращает allUnique
```

<a id="sym-90933"></a>

## sc::StatusCodeRegistry::contains

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Registry.cpp, строка 52 · function

```
bool sc::StatusCodeRegistry::contains(StatusCode status)
```

AST · строки 52–55

```
53 Объявляет — auto& registry = getRegistry();
54 Возвращает (registry.find(status.code) != registry.end())
```

<a id="sym-90934"></a>

## sc::StatusCodeRegistry::insert

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Registry.h, строка 13 · prototype

```
bool sc::StatusCodeRegistry::insert(std::initializer_list<StatusCode> statuses)
```

[Разбор связанной реализации](symbols-0091.md#sym-90932)

<a id="sym-90935"></a>

## sc::StatusCodeRegistry::contains

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Registry.h, строка 14 · prototype

```
bool sc::StatusCodeRegistry::contains(StatusCode status)
```

[Разбор связанной реализации](symbols-0091.md#sym-90933)

<a id="sym-90936"></a>

## sc::Status::get

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Status.cpp, строка 9 · function

```
StatusCode sc::Status::get()
```

Возвращает результат StatusStorage::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–11

```
10 Возвращает StatusStorage::get()
```

<a id="sym-90937"></a>

## sc::Status::isOk

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Status.cpp, строка 13 · function

```
bool sc::Status::isOk()
```

Возвращает результат StatusStorage::isOk без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–15

```
14 Возвращает StatusStorage::isOk()
```

<a id="sym-90938"></a>

## sc::Status::getHook

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Status.cpp, строка 17 · function

```
HookFunction sc::Status::getHook()
```

Возвращает результат StatusStorage::getHook без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–19

```
18 Возвращает StatusStorage::getHook()
```

<a id="sym-90939"></a>

## sc::Status::setHook

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Status.cpp, строка 21 · function

```
void sc::Status::setHook(HookFunction hook)
```

Передаёт управление StatusStorage::setHook с аргументами hook. Сам вызов записан как отдельная инструкция.

AST · строки 21–23

```
22 Вызывает StatusStorage::setHook(hook)
```

<a id="sym-90940"></a>

## sc::__anonea6d9d3d0111::strcopy

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Storage.cpp, строка 23 · function

```
void sc::__anonea6d9d3d0111::strcopy(char * destination,const char * source,std::size_t bufferSize)
```

AST · строки 23–29

```
24 Ветка препроцессора — #ifdef _MSC_VER
25   Вызывает strncpy_s(destination, bufferSize, source, bufferSize - 1ul)
26   Ветка препроцессора — #else
27     Вызывает std::strncpy(destination, source, bufferSize - 1ul)
```

<a id="sym-90941"></a>

## sc::StatusStorage::set

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Storage.cpp, строка 35 · function

```
void sc::StatusStorage::set(StatusCode status)
```

AST · строки 35–41

```
38 Вызывает assert(StatusCodeRegistry::contains(status))
39 Записывает в currentStatus.code значение status.code
40 Вызывает strcopy(currentStatus.message, status.message, bufferSize())
```

<a id="sym-90942"></a>

## sc::StatusStorage::reset

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Storage.cpp, строка 43 · function

```
void sc::StatusStorage::reset()
```

AST · строки 43–46

```
44 Записывает в currentStatus.code значение OK.code
45 Вызывает strcopy(currentStatus.message, OK.message, bufferSize())
```

<a id="sym-90943"></a>

## sc::StatusStorage::get

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Storage.cpp, строка 48 · function

```
StatusCode sc::StatusStorage::get()
```

AST · строки 48–50

```
49 Возвращает {currentStatus.code, currentStatus.message}
```

<a id="sym-90944"></a>

## sc::StatusStorage::isOk

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Storage.cpp, строка 52 · function

```
bool sc::StatusStorage::isOk()
```

AST · строки 52–54

```
53 Возвращает (currentStatus.code == OK.code)
```

<a id="sym-90945"></a>

## sc::StatusStorage::bufferSize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Storage.cpp, строка 56 · function

```
std::size_t sc::StatusStorage::bufferSize()
```

Возвращает результат sizeof с аргументами currentStatus.message. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–58

```
57 Возвращает sizeof(currentStatus.message)
```

<a id="sym-90946"></a>

## sc::StatusStorage::getHook

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Storage.cpp, строка 60 · function

```
HookFunction sc::StatusStorage::getHook()
```

AST · строки 60–62

```
61 Возвращает currentStatus.hook
```

<a id="sym-90947"></a>

## sc::StatusStorage::setHook

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Storage.cpp, строка 64 · function

```
void sc::StatusStorage::setHook(HookFunction hook)
```

Выполняет присваивание currentStatus.hook из hook. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–66

```
65 Записывает в currentStatus.hook значение hook
```

<a id="sym-90948"></a>

## sc::StatusStorage::set

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Storage.h, строка 14 · prototype

```
void sc::StatusStorage::set(StatusCode status)
```

[Разбор связанной реализации](symbols-0091.md#sym-90941)

<a id="sym-90949"></a>

## sc::StatusStorage::reset

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Storage.h, строка 15 · prototype

```
void sc::StatusStorage::reset()
```

[Разбор связанной реализации](symbols-0091.md#sym-90942)

<a id="sym-90950"></a>

## sc::StatusStorage::get

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Storage.h, строка 16 · prototype

```
StatusCode sc::StatusStorage::get()
```

[Разбор связанной реализации](symbols-0091.md#sym-90943)

<a id="sym-90951"></a>

## sc::StatusStorage::isOk

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Storage.h, строка 17 · prototype

```
bool sc::StatusStorage::isOk()
```

[Разбор связанной реализации](symbols-0091.md#sym-90944)

<a id="sym-90952"></a>

## sc::StatusStorage::bufferSize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Storage.h, строка 18 · prototype

```
std::size_t sc::StatusStorage::bufferSize()
```

[Разбор связанной реализации](symbols-0091.md#sym-90945)

<a id="sym-90953"></a>

## sc::StatusStorage::getHook

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Storage.h, строка 19 · prototype

```
HookFunction sc::StatusStorage::getHook()
```

[Разбор связанной реализации](symbols-0091.md#sym-90946)

<a id="sym-90954"></a>

## sc::StatusStorage::setHook

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/status/Storage.h, строка 20 · prototype

```
void sc::StatusStorage::setHook(HookFunction hook)
```

[Разбор связанной реализации](symbols-0091.md#sym-90947)

<a id="sym-90955"></a>

## trio::Readable::~Readable

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/Concepts.cpp, строка 7 · prototype

```
trio::Readable::~Readable()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90956"></a>

## trio::Writable::~Writable

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/Concepts.cpp, строка 8 · prototype

```
trio::Writable::~Writable()
```

Явное объявление · строки 8–8

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90957"></a>

## trio::Seekable::~Seekable

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/Concepts.cpp, строка 9 · prototype

```
trio::Seekable::~Seekable()
```

Явное объявление · строки 9–9

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90958"></a>

## trio::Openable::~Openable

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/Concepts.cpp, строка 10 · prototype

```
trio::Openable::~Openable()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90959"></a>

## trio::Closeable::~Closeable

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/Concepts.cpp, строка 11 · prototype

```
trio::Closeable::~Closeable()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90960"></a>

## trio::Controllable::~Controllable

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/Concepts.cpp, строка 12 · prototype

```
trio::Controllable::~Controllable()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90961"></a>

## trio::Bounded::~Bounded

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/Concepts.cpp, строка 13 · prototype

```
trio::Bounded::~Bounded()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90962"></a>

## trio::Buffered::~Buffered

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/Concepts.cpp, строка 14 · prototype

```
trio::Buffered::~Buffered()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90963"></a>

## trio::Resizable::~Resizable

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/Concepts.cpp, строка 15 · prototype

```
trio::Resizable::~Resizable()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90964"></a>

## trio::BoundedIOStream::~BoundedIOStream

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/Stream.cpp, строка 13 · prototype

```
trio::BoundedIOStream::~BoundedIOStream()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90965"></a>

## trio::__anon90d91f2e0111::getFileSizeStd

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/FileStreamImpl.cpp, строка 31 · function

```
std::uint64_t trio::__anon90d91f2e0111::getFileSizeStd(const NativeCharacter * path)
```

AST · строки 31–34

```
32 Объявляет — std::streamoff fileSize = std::ifstream(path, std::ios_base::ate | std::ios_base::binary).tellg();
33 Возвращает (fileSize > 0 ? static_cast<std::uint64_t>(fileSize) : 0ul)
```

<a id="sym-90966"></a>

## trio::__anon90d91f2e0111::ensureFileExistsStd

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/FileStreamImpl.cpp, строка 36 · function

```
void trio::__anon90d91f2e0111::ensureFileExistsStd(const NativeCharacter * path)
```

AST · строки 36–43

```
37 Объявляет — std::fstream file;
38 Вызывает file.open(path)
39 Если (file.fail())
41   Вызывает file.open(path, std::ios_base::out)
```

<a id="sym-90967"></a>

## trio::FileStream::~FileStream

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/FileStreamImpl.cpp, строка 47 · prototype

```
trio::FileStream::~FileStream()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90968"></a>

## trio::FileStream::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/FileStreamImpl.cpp, строка 49 · function

```
FileStream * trio::FileStream::create(const char * path,AccessMode accessMode,OpenMode openMode,MemoryResource * memRes)
```

AST · строки 49–52

```
50 Объявляет — pma::PolyAllocator<FileStreamImpl> alloc{memRes};
51 Возвращает alloc.newObject(path, accessMode, openMode, memRes)
```

<a id="sym-90969"></a>

## trio::FileStream::destroy

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/FileStreamImpl.cpp, строка 54 · function

```
void trio::FileStream::destroy(FileStream * instance)
```

AST · строки 54–59

```
56 Объявляет — auto stream = static_cast<FileStreamImpl*>(instance);
57 Объявляет — pma::PolyAllocator<FileStreamImpl> alloc{stream->getMemoryResource()};
58 Вызывает alloc.deleteObject(stream)
```

<a id="sym-90970"></a>

## trio::FileStreamImpl::FileStreamImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/FileStreamImpl.cpp, строка 61 · function

```
trio::FileStreamImpl::FileStreamImpl(const char * path_,AccessMode accessMode_,OpenMode openMode_,MemoryResource * memRes_)
```

AST · строки 61–68

```
61 Инициализирует — : filePath{NativeStringConverter::from(path_, memRes_)}, fileAccessMode{accessMode_}, fileOpenMode{openMode_}, fileSize{getFileSizeStd(filePath.c_str())}, filePos{}, memRes{memRes_}
67 Пустое тело функции.
```

<a id="sym-90971"></a>

## trio::FileStreamImpl::open

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/FileStreamImpl.cpp, строка 70 · function

```
void trio::FileStreamImpl::open()
```

AST · строки 70–94

```
71 Вызывает status->reset()
72 Если (file.is_open())
73   Вызывает status->set(AlreadyOpenError, filePath.c_str())
74   Завершает вызов без значения
77 Объявляет — std::ios_base::openmode flags{};
78 Обновляет flags операцией |= с (contains(fileAccessMode, AccessMode::Read) ? std::ios_base::in : flags)
79 Обновляет flags операцией |= с (contains(fileAccessMode, AccessMode::Write) ? std::ios_base::out : flags)
80 Обновляет flags операцией |= с (contains(fileOpenMode, OpenMode::Binary) ? std::ios_base::binary : flags)
81 Обновляет flags операцией |= с std::ios_base::ate
83 Если (fileAccessMode == AccessMode::ReadWrite)
84   Вызывает ensureFileExistsStd(filePath.c_str())
87 Вызывает file.open(filePath.c_str(), flags)
88 Если (!file.good())
89   Вызывает status->set(OpenError, filePath.c_str())
90   Завершает вызов без значения
92 Записывает в fileSize значение static_cast<std::uint64_t>(file.tellg())
93 Вызывает seek(0ul)
```

<a id="sym-90972"></a>

## trio::FileStreamImpl::close

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/FileStreamImpl.cpp, строка 96 · function

```
void trio::FileStreamImpl::close()
```

Передаёт управление file.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 96–98

```
97 Вызывает file.close()
```

<a id="sym-90973"></a>

## trio::FileStreamImpl::tell

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/FileStreamImpl.cpp, строка 100 · function

```
std::uint64_t trio::FileStreamImpl::tell()
```

AST · строки 100–102

```
101 Возвращает filePos
```

<a id="sym-90974"></a>

## trio::FileStreamImpl::seek

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/FileStreamImpl.cpp, строка 104 · function

```
void trio::FileStreamImpl::seek(std::uint64_t position)
```

AST · строки 104–116

```
105 Объявляет — const bool seekable = (position == 0ul || position <= size()) && file.good();
106 Если (!seekable)
107   Вызывает status->set(SeekError, filePath.c_str())
108   Завершает вызов без значения
111 Вызывает file.seekp(static_cast<std::streamoff>(position))
112 Записывает в filePos значение position
113 Если (!file.good())
114   Вызывает status->set(SeekError, filePath.c_str())
```

<a id="sym-90975"></a>

## trio::FileStreamImpl::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/FileStreamImpl.cpp, строка 118 · function

```
std::size_t trio::FileStreamImpl::read(char * destination,std::size_t size)
```

AST · строки 118–140

```
119 Если (file.eof())
120   Возвращает 0ul
123 Если ((destination == nullptr) || file.fail() || !file.is_open() || !contains(fileAccessMode, AccessMode::Read))
124   Вызывает status->set(ReadError, filePath.c_str())
125   Возвращает 0ul
128 Вызывает file.read(destination, static_cast<std::streamsize>(size))
129 Если (file.fail() && !file.eof())
130   Вызывает status->set(ReadError, filePath.c_str())
133 Объявляет — const auto bytesRead = file.gcount();
134 Если (bytesRead < 0)
135   Возвращает 0ul
138 Обновляет filePos операцией += с static_cast<std::size_t>(bytesRead)
139 Возвращает static_cast<std::size_t>(bytesRead)
```

<a id="sym-90976"></a>

## trio::FileStreamImpl::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/FileStreamImpl.cpp, строка 142 · function

```
std::size_t trio::FileStreamImpl::read(Writable * destination,std::size_t size)
```

AST · строки 142–172

```
143 Если (file.eof())
144   Возвращает 0ul
147 Если ((destination == nullptr) || file.fail() || !file.is_open() || !contains(fileAccessMode, AccessMode::Read))
148   Вызывает status->set(ReadError, filePath.c_str())
149   Возвращает 0ul
152 Объявляет — char buffer[bufferSize];
153 Цикл с условием — while (size > bufferSize)
154   Вызывает file.read(buffer, static_cast<std::streamsize>(bufferSize))
155   Вызывает destination->write(buffer, bufferSize)
156   Обновляет size операцией -= с bufferSize
158 Вызывает file.read(buffer, static_cast<std::streamsize>(size))
159 Вызывает destination->write(buffer, size)
161 Если (file.fail() && !file.eof())
162   Вызывает status->set(ReadError, filePath.c_str())
165 Объявляет — const auto bytesRead = file.gcount();
166 Если (bytesRead < 0)
167   Возвращает 0ul
170 Обновляет filePos операцией += с static_cast<std::size_t>(bytesRead)
171 Возвращает static_cast<std::size_t>(bytesRead)
```

<a id="sym-90977"></a>

## trio::FileStreamImpl::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/FileStreamImpl.cpp, строка 174 · function

```
std::size_t trio::FileStreamImpl::write(const char * source,std::size_t size)
```

AST · строки 174–194

```
175 Если ((source == nullptr) || file.fail() || !file.is_open() || !contains(fileAccessMode, AccessMode::Write))
176   Вызывает status->set(WriteError, filePath.c_str())
177   Возвращает 0ul
180 Ветка препроцессора — #if defined(TRIO_MSVC_READ_AFTER_WRITE_WORKAROUND) && defined(_MSC_VER) && (_MSC_VER < 1930)
182   Вызывает file.seekp(file.tellp())
185 Вызывает file.write(source, static_cast<std::streamsize>(size))
186 Если (!file.good())
187   Вызывает status->set(WriteError, filePath.c_str())
188   Возвращает 0ul
191 Записывает в fileSize значение std::max(filePos + size, fileSize)
192 Обновляет filePos операцией += с size
193 Возвращает size
```

<a id="sym-90978"></a>

## trio::FileStreamImpl::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/FileStreamImpl.cpp, строка 196 · function

```
std::size_t trio::FileStreamImpl::write(Readable * source,std::size_t size)
```

AST · строки 196–223

```
197 Если ((source == nullptr) || file.fail() || !file.is_open() || !contains(fileAccessMode, AccessMode::Write))
198   Вызывает status->set(WriteError, filePath.c_str())
199   Возвращает 0ul
202 Ветка препроцессора — #if defined(TRIO_MSVC_READ_AFTER_WRITE_WORKAROUND) && defined(_MSC_VER) && (_MSC_VER < 1930)
204   Вызывает file.seekp(file.tellp())
207 Объявляет — char buffer[bufferSize];
208 Цикл с условием — while (size > bufferSize)
209   Вызывает source->read(buffer, bufferSize)
210   Вызывает file.write(buffer, static_cast<std::streamsize>(bufferSize))
211   Обновляет size операцией -= с bufferSize
213 Вызывает source->read(buffer, size)
214 Вызывает file.write(buffer, static_cast<std::streamsize>(size))
215 Если (!file.good())
216   Вызывает status->set(WriteError, filePath.c_str())
217   Возвращает 0ul
220 Записывает в fileSize значение std::max(filePos + size, fileSize)
221 Обновляет filePos операцией += с size
222 Возвращает size
```

<a id="sym-90979"></a>

## trio::FileStreamImpl::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/FileStreamImpl.cpp, строка 225 · function

```
std::uint64_t trio::FileStreamImpl::size()
```

AST · строки 225–227

```
226 Возвращает fileSize
```

<a id="sym-90980"></a>

## trio::FileStreamImpl::getMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/FileStreamImpl.cpp, строка 229 · function

```
MemoryResource * trio::FileStreamImpl::getMemoryResource()
```

AST · строки 229–231

```
230 Возвращает memRes
```

<a id="sym-90981"></a>

## trio::FileStreamImpl::FileStreamImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/FileStreamImpl.h, строка 28 · prototype

```
trio::FileStreamImpl::FileStreamImpl(const char * path_,AccessMode accessMode_,OpenMode openMode_,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0091.md#sym-90970)

<a id="sym-90982"></a>

## trio::FileStreamImpl::open

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/FileStreamImpl.h, строка 30 · prototype

```
void trio::FileStreamImpl::open()
```

[Разбор связанной реализации](symbols-0091.md#sym-90971)

<a id="sym-90983"></a>

## trio::FileStreamImpl::close

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/FileStreamImpl.h, строка 31 · prototype

```
void trio::FileStreamImpl::close()
```

[Разбор связанной реализации](symbols-0091.md#sym-90972)

<a id="sym-90984"></a>

## trio::FileStreamImpl::tell

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/FileStreamImpl.h, строка 32 · prototype

```
std::uint64_t trio::FileStreamImpl::tell()
```

[Разбор связанной реализации](symbols-0091.md#sym-90973)

<a id="sym-90985"></a>

## trio::FileStreamImpl::seek

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/FileStreamImpl.h, строка 33 · prototype

```
void trio::FileStreamImpl::seek(std::uint64_t position)
```

[Разбор связанной реализации](symbols-0091.md#sym-90974)

<a id="sym-90986"></a>

## trio::FileStreamImpl::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/FileStreamImpl.h, строка 34 · prototype

```
std::uint64_t trio::FileStreamImpl::size()
```

[Разбор связанной реализации](symbols-0091.md#sym-90979)

<a id="sym-90987"></a>

## trio::FileStreamImpl::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/FileStreamImpl.h, строка 35 · prototype

```
std::size_t trio::FileStreamImpl::read(char * destination,std::size_t size)
```

[Разбор связанной реализации](symbols-0091.md#sym-90975)

<a id="sym-90988"></a>

## trio::FileStreamImpl::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/FileStreamImpl.h, строка 36 · prototype

```
std::size_t trio::FileStreamImpl::read(Writable * destination,std::size_t size)
```

[Разбор связанной реализации](symbols-0091.md#sym-90976)

<a id="sym-90989"></a>

## trio::FileStreamImpl::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/FileStreamImpl.h, строка 37 · prototype

```
std::size_t trio::FileStreamImpl::write(const char * source,std::size_t size)
```

[Разбор связанной реализации](symbols-0091.md#sym-90977)

<a id="sym-90990"></a>

## trio::FileStreamImpl::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/FileStreamImpl.h, строка 38 · prototype

```
std::size_t trio::FileStreamImpl::write(Readable * source,std::size_t size)
```

[Разбор связанной реализации](symbols-0091.md#sym-90978)

<a id="sym-90991"></a>

## trio::FileStreamImpl::getMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/FileStreamImpl.h, строка 40 · prototype

```
MemoryResource * trio::FileStreamImpl::getMemoryResource()
```

[Разбор связанной реализации](symbols-0091.md#sym-90980)

<a id="sym-90992"></a>

## trio::MemoryMappedFileStream::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStream.cpp, строка 21 · function

```
MemoryMappedFileStream * trio::MemoryMappedFileStream::create(const char * path,AccessMode accessMode,MemoryResource * memRes)
```

AST · строки 21–24

```
22 Объявляет — pma::PolyAllocator<MemoryMappedFileStreamImpl> alloc{memRes};
23 Возвращает alloc.newObject(path, accessMode, memRes)
```

<a id="sym-90993"></a>

## trio::MemoryMappedFileStream::destroy

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStream.cpp, строка 26 · function

```
void trio::MemoryMappedFileStream::destroy(MemoryMappedFileStream * instance)
```

AST · строки 26–31

```
28 Объявляет — auto stream = static_cast<MemoryMappedFileStreamImpl*>(instance);
29 Объявляет — pma::PolyAllocator<MemoryMappedFileStreamImpl> alloc{stream->getMemoryResource()};
30 Вызывает alloc.deleteObject(stream)
```

<a id="sym-90994"></a>

## trio::MemoryMappedFileStream::~MemoryMappedFileStream

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStream.cpp, строка 33 · prototype

```
trio::MemoryMappedFileStream::~MemoryMappedFileStream()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-90995"></a>

## trio::MemoryMappedFileStreamFallback::MemoryMappedFileStreamFallback

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.cpp, строка 17 · function

```
trio::MemoryMappedFileStreamFallback::MemoryMappedFileStreamFallback(const char * path_,AccessMode accessMode_,MemoryResource * memRes_)
```

AST · строки 17–22

```
19 Инициализирует — : stream{pma::makeScoped<FileStream>(path_, accessMode_, OpenMode::Binary, memRes_)}, memRes{memRes_}
21 Пустое тело функции.
```

<a id="sym-90996"></a>

## trio::MemoryMappedFileStreamFallback::~MemoryMappedFileStreamFallback

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.cpp, строка 24 · function

```
trio::MemoryMappedFileStreamFallback::~MemoryMappedFileStreamFallback()
```

Передаёт управление MemoryMappedFileStreamFallback::close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–26

```
25 Вызывает MemoryMappedFileStreamFallback::close()
```

<a id="sym-90997"></a>

## trio::MemoryMappedFileStreamFallback::open

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.cpp, строка 28 · function

```
void trio::MemoryMappedFileStreamFallback::open()
```

Передаёт управление stream->open без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–30

```
29 Вызывает stream->open()
```

<a id="sym-90998"></a>

## trio::MemoryMappedFileStreamFallback::close

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.cpp, строка 32 · function

```
void trio::MemoryMappedFileStreamFallback::close()
```

Передаёт управление stream->close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–34

```
33 Вызывает stream->close()
```

<a id="sym-90999"></a>

## trio::MemoryMappedFileStreamFallback::tell

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.cpp, строка 36 · function

```
std::uint64_t trio::MemoryMappedFileStreamFallback::tell()
```

Возвращает результат stream->tell без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–38

```
37 Возвращает stream->tell()
```

<a id="sym-91000"></a>

## trio::MemoryMappedFileStreamFallback::seek

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.cpp, строка 40 · function

```
void trio::MemoryMappedFileStreamFallback::seek(std::uint64_t position)
```

Передаёт управление stream->seek с аргументами position. Сам вызов записан как отдельная инструкция.

AST · строки 40–42

```
41 Вызывает stream->seek(position)
```

