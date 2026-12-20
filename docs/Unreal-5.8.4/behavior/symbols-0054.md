# Записи 53001–54000

[По модулям](README.md) · [Предыдущий том](symbols-0053.md) · [Следующий том](symbols-0055.md)

<a id="sym-53001"></a>

## dnac::SetBlendShapeTargetDeltasCommand::SetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 265 · function

```
dnac::SetBlendShapeTargetDeltasCommand::SetBlendShapeTargetDeltasCommand(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs,ConstArrayView<std::uint32_t> vertexIndices,ConstArrayView<float> masks,VectorOperation operation,MemoryResource * memRes)
```

AST · строки 265–282

```
273 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
276 Вызывает pImpl->setMeshIndex(meshIndex)
277 Вызывает pImpl->setBlendShapeTargetIndex(blendShapeTargetIndex)
278 Вызывает pImpl->setDeltas(xs, ys, zs)
279 Вызывает pImpl->setVertexIndices(vertexIndices)
280 Вызывает pImpl->setMasks(masks)
281 Вызывает pImpl->setOperation(operation)
```

<a id="sym-53002"></a>

## dnac::SetBlendShapeTargetDeltasCommand::~SetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 284 · prototype

```
dnac::SetBlendShapeTargetDeltasCommand::~SetBlendShapeTargetDeltasCommand()
```

Явное объявление · строки 284–284

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-53003"></a>

## dnac::SetBlendShapeTargetDeltasCommand::SetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 285 · prototype

```
dnac::SetBlendShapeTargetDeltasCommand::SetBlendShapeTargetDeltasCommand(SetBlendShapeTargetDeltasCommand &&)
```

Явное объявление · строки 285–285

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-53004"></a>

## dnac::SetBlendShapeTargetDeltasCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 286 · prototype

```
SetBlendShapeTargetDeltasCommand & dnac::SetBlendShapeTargetDeltasCommand::operator =(SetBlendShapeTargetDeltasCommand &&)
```

Явное объявление · строки 286–286

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-53005"></a>

## dnac::SetBlendShapeTargetDeltasCommand::setMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 288 · function

```
void dnac::SetBlendShapeTargetDeltasCommand::setMeshIndex(std::uint16_t meshIndex)
```

Передаёт управление pImpl->setMeshIndex с аргументами meshIndex. Сам вызов записан как отдельная инструкция.

AST · строки 288–290

```
289 Вызывает pImpl->setMeshIndex(meshIndex)
```

<a id="sym-53006"></a>

## dnac::SetBlendShapeTargetDeltasCommand::setBlendShapeTargetIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 292 · function

```
void dnac::SetBlendShapeTargetDeltasCommand::setBlendShapeTargetIndex(std::uint16_t blendShapeTargetIndex)
```

Передаёт управление pImpl->setBlendShapeTargetIndex с аргументами blendShapeTargetIndex. Сам вызов записан как отдельная инструкция.

AST · строки 292–294

```
293 Вызывает pImpl->setBlendShapeTargetIndex(blendShapeTargetIndex)
```

<a id="sym-53007"></a>

## dnac::SetBlendShapeTargetDeltasCommand::setDeltas

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 296 · function

```
void dnac::SetBlendShapeTargetDeltasCommand::setDeltas(ConstArrayView<Vector3> deltas)
```

Передаёт управление pImpl->setDeltas с аргументами deltas. Сам вызов записан как отдельная инструкция.

AST · строки 296–298

```
297 Вызывает pImpl->setDeltas(deltas)
```

<a id="sym-53008"></a>

## dnac::SetBlendShapeTargetDeltasCommand::setDeltas

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 300 · function

```
void dnac::SetBlendShapeTargetDeltasCommand::setDeltas(ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs)
```

Передаёт управление pImpl->setDeltas с аргументами xs, ys, zs. Сам вызов записан как отдельная инструкция.

AST · строки 300–302

```
301 Вызывает pImpl->setDeltas(xs, ys, zs)
```

<a id="sym-53009"></a>

## dnac::SetBlendShapeTargetDeltasCommand::setVertexIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 304 · function

```
void dnac::SetBlendShapeTargetDeltasCommand::setVertexIndices(ConstArrayView<std::uint32_t> vertexIndices)
```

Передаёт управление pImpl->setVertexIndices с аргументами vertexIndices. Сам вызов записан как отдельная инструкция.

AST · строки 304–306

```
305 Вызывает pImpl->setVertexIndices(vertexIndices)
```

<a id="sym-53010"></a>

## dnac::SetBlendShapeTargetDeltasCommand::setMasks

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 308 · function

```
void dnac::SetBlendShapeTargetDeltasCommand::setMasks(ConstArrayView<float> masks)
```

Передаёт управление pImpl->setMasks с аргументами masks. Сам вызов записан как отдельная инструкция.

AST · строки 308–310

```
309 Вызывает pImpl->setMasks(masks)
```

<a id="sym-53011"></a>

## dnac::SetBlendShapeTargetDeltasCommand::setOperation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 312 · function

```
void dnac::SetBlendShapeTargetDeltasCommand::setOperation(VectorOperation operation)
```

Передаёт управление pImpl->setOperation с аргументами operation. Сам вызов записан как отдельная инструкция.

AST · строки 312–314

```
313 Вызывает pImpl->setOperation(operation)
```

<a id="sym-53012"></a>

## dnac::SetBlendShapeTargetDeltasCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetBlendShapeTargetDeltasCommand.cpp, строка 316 · function

```
void dnac::SetBlendShapeTargetDeltasCommand::run(DNACalibDNAReader * output)
```

AST · строки 316–318

```
317 Вызывает pImpl->run(static_cast<DNACalibDNAReaderImpl*>(output))
```

<a id="sym-53013"></a>

## dnac::SetLODsCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetLODsCommand.cpp, строка 17 · function

```
dnac::SetLODsCommand::Impl::Impl(MemoryResource * memRes_)
```

AST · строки 17–20

```
17 Инициализирует — : Super{memRes_}, lods{memRes_}
19 Пустое тело функции.
```

<a id="sym-53014"></a>

## dnac::SetLODsCommand::Impl::setLODs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetLODsCommand.cpp, строка 22 · function

```
void dnac::SetLODsCommand::Impl::setLODs(ConstArrayView<std::uint16_t> lods_)
```

AST · строки 22–24

```
23 Вызывает lods.assign(lods_.begin(), lods_.end())
```

<a id="sym-53015"></a>

## dnac::SetLODsCommand::Impl::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetLODsCommand.cpp, строка 26 · function

```
void dnac::SetLODsCommand::Impl::run(DNACalibDNAReaderImpl * output)
```

AST · строки 26–37

```
27 Объявляет — auto buffer = makeScoped<MemoryStream>(getMemoryResource());
28 Объявляет — auto writer = makeScoped<BinaryStreamWriter>(buffer.get(), getMemoryResource());
29 Вызывает writer->setFrom(output)
30 Вызывает writer->write()
31 Вызывает buffer->seek(0ul)
32 Объявляет — dna::Configuration config;
33 Записывает в config.lods значение lods
34 Объявляет — auto reader = makeScoped<BinaryStreamReader>(buffer.get(), config, getMemoryResource());
35 Вызывает reader->read()
36 Вызывает output->setFrom(reader.get())
```

<a id="sym-53016"></a>

## dnac::SetLODsCommand::SetLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetLODsCommand.cpp, строка 43 · function

```
dnac::SetLODsCommand::SetLODsCommand(MemoryResource * memRes)
```

AST · строки 43–45

```
43 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
44 Пустое тело функции.
```

<a id="sym-53017"></a>

## dnac::SetLODsCommand::SetLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetLODsCommand.cpp, строка 47 · function

```
dnac::SetLODsCommand::SetLODsCommand(ConstArrayView<std::uint16_t> lods,MemoryResource * memRes)
```

AST · строки 47–51

```
47 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
50 Вызывает pImpl->setLODs(lods)
```

<a id="sym-53018"></a>

## dnac::SetLODsCommand::~SetLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetLODsCommand.cpp, строка 53 · prototype

```
dnac::SetLODsCommand::~SetLODsCommand()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-53019"></a>

## dnac::SetLODsCommand::SetLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetLODsCommand.cpp, строка 54 · prototype

```
dnac::SetLODsCommand::SetLODsCommand(SetLODsCommand &&)
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-53020"></a>

## dnac::SetLODsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetLODsCommand.cpp, строка 55 · prototype

```
SetLODsCommand & dnac::SetLODsCommand::operator =(SetLODsCommand &&)
```

Явное объявление · строки 55–55

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-53021"></a>

## dnac::SetLODsCommand::setLODs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetLODsCommand.cpp, строка 57 · function

```
void dnac::SetLODsCommand::setLODs(ConstArrayView<std::uint16_t> lods)
```

Передаёт управление pImpl->setLODs с аргументами lods. Сам вызов записан как отдельная инструкция.

AST · строки 57–59

```
58 Вызывает pImpl->setLODs(lods)
```

<a id="sym-53022"></a>

## dnac::SetLODsCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetLODsCommand.cpp, строка 61 · function

```
void dnac::SetLODsCommand::run(DNACalibDNAReader * output)
```

AST · строки 61–63

```
62 Вызывает pImpl->run(static_cast<DNACalibDNAReaderImpl*>(output))
```

<a id="sym-53023"></a>

## dnac::SetNeutralJointRotationsCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetNeutralJointRotationsCommand.cpp, строка 17 · function

```
dnac::SetNeutralJointRotationsCommand::Impl::Impl(MemoryResource * memRes_)
```

AST · строки 17–20

```
17 Инициализирует — : Super{memRes_}, rotations{memRes_}
19 Пустое тело функции.
```

<a id="sym-53024"></a>

## dnac::SetNeutralJointRotationsCommand::Impl::setRotations

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetNeutralJointRotationsCommand.cpp, строка 22 · function

```
void dnac::SetNeutralJointRotationsCommand::Impl::setRotations(ConstArrayView<Vector3> rotations_)
```

AST · строки 22–24

```
23 Вызывает rotations.assign(rotations_.begin(), rotations_.end())
```

<a id="sym-53025"></a>

## dnac::SetNeutralJointRotationsCommand::Impl::setRotations

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetNeutralJointRotationsCommand.cpp, строка 26 · function

```
void dnac::SetNeutralJointRotationsCommand::Impl::setRotations(ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs)
```

AST · строки 26–30

```
27 Вызывает rotations.xs.assign(xs.begin(), xs.end())
28 Вызывает rotations.ys.assign(ys.begin(), ys.end())
29 Вызывает rotations.zs.assign(zs.begin(), zs.end())
```

<a id="sym-53026"></a>

## dnac::SetNeutralJointRotationsCommand::Impl::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetNeutralJointRotationsCommand.cpp, строка 32 · function

```
void dnac::SetNeutralJointRotationsCommand::Impl::run(DNACalibDNAReaderImpl * output)
```

Передаёт управление output->setNeutralJointRotations с аргументами ConstArrayView<float>{rotations.xs}, ConstArrayView<float>{rotations.ys}, ConstArrayView<float>{rotations.zs}. Сам вызов записан как отдельная инструкция.

AST · строки 32–36

```
33 Вызывает output->setNeutralJointRotations(ConstArrayView<float>{rotations.xs}, ConstArrayView<float>{rotations.ys}, ConstArrayView<float>{rotations.zs})
```

<a id="sym-53027"></a>

## dnac::SetNeutralJointRotationsCommand::SetNeutralJointRotationsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetNeutralJointRotationsCommand.cpp, строка 42 · function

```
dnac::SetNeutralJointRotationsCommand::SetNeutralJointRotationsCommand(MemoryResource * memRes)
```

AST · строки 42–44

```
42 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
43 Пустое тело функции.
```

<a id="sym-53028"></a>

## dnac::SetNeutralJointRotationsCommand::SetNeutralJointRotationsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetNeutralJointRotationsCommand.cpp, строка 46 · function

```
dnac::SetNeutralJointRotationsCommand::SetNeutralJointRotationsCommand(ConstArrayView<Vector3> rotations,MemoryResource * memRes)
```

AST · строки 46–50

```
46 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
49 Вызывает pImpl->setRotations(rotations)
```

<a id="sym-53029"></a>

## dnac::SetNeutralJointRotationsCommand::SetNeutralJointRotationsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetNeutralJointRotationsCommand.cpp, строка 52 · function

```
dnac::SetNeutralJointRotationsCommand::SetNeutralJointRotationsCommand(ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs,MemoryResource * memRes)
```

AST · строки 52–59

```
55 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
58 Вызывает pImpl->setRotations(xs, ys, zs)
```

<a id="sym-53030"></a>

## dnac::SetNeutralJointRotationsCommand::~SetNeutralJointRotationsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetNeutralJointRotationsCommand.cpp, строка 61 · prototype

```
dnac::SetNeutralJointRotationsCommand::~SetNeutralJointRotationsCommand()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-53031"></a>

## dnac::SetNeutralJointRotationsCommand::SetNeutralJointRotationsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetNeutralJointRotationsCommand.cpp, строка 62 · prototype

```
dnac::SetNeutralJointRotationsCommand::SetNeutralJointRotationsCommand(SetNeutralJointRotationsCommand &&)
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-53032"></a>

## dnac::SetNeutralJointRotationsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetNeutralJointRotationsCommand.cpp, строка 63 · prototype

```
SetNeutralJointRotationsCommand & dnac::SetNeutralJointRotationsCommand::operator =(SetNeutralJointRotationsCommand &&)
```

Явное объявление · строки 63–63

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-53033"></a>

## dnac::SetNeutralJointRotationsCommand::setRotations

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetNeutralJointRotationsCommand.cpp, строка 65 · function

```
void dnac::SetNeutralJointRotationsCommand::setRotations(ConstArrayView<Vector3> rotations)
```

Передаёт управление pImpl->setRotations с аргументами rotations. Сам вызов записан как отдельная инструкция.

AST · строки 65–67

```
66 Вызывает pImpl->setRotations(rotations)
```

<a id="sym-53034"></a>

## dnac::SetNeutralJointRotationsCommand::setRotations

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetNeutralJointRotationsCommand.cpp, строка 69 · function

```
void dnac::SetNeutralJointRotationsCommand::setRotations(ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs)
```

Передаёт управление pImpl->setRotations с аргументами xs, ys, zs. Сам вызов записан как отдельная инструкция.

AST · строки 69–71

```
70 Вызывает pImpl->setRotations(xs, ys, zs)
```

<a id="sym-53035"></a>

## dnac::SetNeutralJointRotationsCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetNeutralJointRotationsCommand.cpp, строка 73 · function

```
void dnac::SetNeutralJointRotationsCommand::run(DNACalibDNAReader * output)
```

AST · строки 73–75

```
74 Вызывает pImpl->run(static_cast<DNACalibDNAReaderImpl*>(output))
```

<a id="sym-53036"></a>

## dnac::SetNeutralJointTranslationsCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetNeutralJointTranslationsCommand.cpp, строка 17 · function

```
dnac::SetNeutralJointTranslationsCommand::Impl::Impl(MemoryResource * memRes_)
```

AST · строки 17–20

```
17 Инициализирует — : Super{memRes_}, translations{memRes_}
19 Пустое тело функции.
```

<a id="sym-53037"></a>

## dnac::SetNeutralJointTranslationsCommand::Impl::setTranslations

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetNeutralJointTranslationsCommand.cpp, строка 22 · function

```
void dnac::SetNeutralJointTranslationsCommand::Impl::setTranslations(ConstArrayView<Vector3> translations_)
```

AST · строки 22–24

```
23 Вызывает translations.assign(translations_.begin(), translations_.end())
```

<a id="sym-53038"></a>

## dnac::SetNeutralJointTranslationsCommand::Impl::setTranslations

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetNeutralJointTranslationsCommand.cpp, строка 26 · function

```
void dnac::SetNeutralJointTranslationsCommand::Impl::setTranslations(ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs)
```

AST · строки 26–30

```
27 Вызывает translations.xs.assign(xs.begin(), xs.end())
28 Вызывает translations.ys.assign(ys.begin(), ys.end())
29 Вызывает translations.zs.assign(zs.begin(), zs.end())
```

<a id="sym-53039"></a>

## dnac::SetNeutralJointTranslationsCommand::Impl::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetNeutralJointTranslationsCommand.cpp, строка 32 · function

```
void dnac::SetNeutralJointTranslationsCommand::Impl::run(DNACalibDNAReaderImpl * output)
```

Передаёт управление output->setNeutralJointTranslations с аргументами ConstArrayView<float>{translations.xs}, ConstArrayView<float>{translations.ys}, ConstArrayView<float>{translations.zs}. Сам вызов записан как отдельная инструкция.

AST · строки 32–36

```
33 Вызывает output->setNeutralJointTranslations(ConstArrayView<float>{translations.xs}, ConstArrayView<float>{translations.ys}, ConstArrayView<float>{translations.zs})
```

<a id="sym-53040"></a>

## dnac::SetNeutralJointTranslationsCommand::SetNeutralJointTranslationsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetNeutralJointTranslationsCommand.cpp, строка 42 · function

```
dnac::SetNeutralJointTranslationsCommand::SetNeutralJointTranslationsCommand(MemoryResource * memRes)
```

AST · строки 42–44

```
42 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
43 Пустое тело функции.
```

<a id="sym-53041"></a>

## dnac::SetNeutralJointTranslationsCommand::SetNeutralJointTranslationsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetNeutralJointTranslationsCommand.cpp, строка 46 · function

```
dnac::SetNeutralJointTranslationsCommand::SetNeutralJointTranslationsCommand(ConstArrayView<Vector3> translations,MemoryResource * memRes)
```

AST · строки 46–51

```
47 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
50 Вызывает pImpl->setTranslations(translations)
```

<a id="sym-53042"></a>

## dnac::SetNeutralJointTranslationsCommand::SetNeutralJointTranslationsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetNeutralJointTranslationsCommand.cpp, строка 53 · function

```
dnac::SetNeutralJointTranslationsCommand::SetNeutralJointTranslationsCommand(ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs,MemoryResource * memRes)
```

AST · строки 53–60

```
56 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
59 Вызывает pImpl->setTranslations(xs, ys, zs)
```

<a id="sym-53043"></a>

## dnac::SetNeutralJointTranslationsCommand::~SetNeutralJointTranslationsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetNeutralJointTranslationsCommand.cpp, строка 62 · prototype

```
dnac::SetNeutralJointTranslationsCommand::~SetNeutralJointTranslationsCommand()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-53044"></a>

## dnac::SetNeutralJointTranslationsCommand::SetNeutralJointTranslationsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetNeutralJointTranslationsCommand.cpp, строка 63 · prototype

```
dnac::SetNeutralJointTranslationsCommand::SetNeutralJointTranslationsCommand(SetNeutralJointTranslationsCommand &&)
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-53045"></a>

## dnac::SetNeutralJointTranslationsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetNeutralJointTranslationsCommand.cpp, строка 64 · prototype

```
SetNeutralJointTranslationsCommand & dnac::SetNeutralJointTranslationsCommand::operator =(SetNeutralJointTranslationsCommand &&)
```

Явное объявление · строки 64–64

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-53046"></a>

## dnac::SetNeutralJointTranslationsCommand::setTranslations

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetNeutralJointTranslationsCommand.cpp, строка 66 · function

```
void dnac::SetNeutralJointTranslationsCommand::setTranslations(ConstArrayView<Vector3> translations)
```

Передаёт управление pImpl->setTranslations с аргументами translations. Сам вызов записан как отдельная инструкция.

AST · строки 66–68

```
67 Вызывает pImpl->setTranslations(translations)
```

<a id="sym-53047"></a>

## dnac::SetNeutralJointTranslationsCommand::setTranslations

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetNeutralJointTranslationsCommand.cpp, строка 70 · function

```
void dnac::SetNeutralJointTranslationsCommand::setTranslations(ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs)
```

Передаёт управление pImpl->setTranslations с аргументами xs, ys, zs. Сам вызов записан как отдельная инструкция.

AST · строки 70–74

```
73 Вызывает pImpl->setTranslations(xs, ys, zs)
```

<a id="sym-53048"></a>

## dnac::SetNeutralJointTranslationsCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetNeutralJointTranslationsCommand.cpp, строка 76 · function

```
void dnac::SetNeutralJointTranslationsCommand::run(DNACalibDNAReader * output)
```

AST · строки 76–78

```
77 Вызывает pImpl->run(static_cast<DNACalibDNAReaderImpl*>(output))
```

<a id="sym-53049"></a>

## dnac::SetSkinWeightsCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetSkinWeightsCommand.cpp, строка 17 · function

```
dnac::SetSkinWeightsCommand::Impl::Impl(MemoryResource * memRes_)
```

AST · строки 17–23

```
17 Инициализирует — : Super{memRes_}, weights{memRes_}, jointIndices{memRes_}, meshIndex{}, vertexIndex{}
22 Пустое тело функции.
```

<a id="sym-53050"></a>

## dnac::SetSkinWeightsCommand::Impl::setMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetSkinWeightsCommand.cpp, строка 25 · function

```
void dnac::SetSkinWeightsCommand::Impl::setMeshIndex(std::uint16_t meshIndex_)
```

Выполняет присваивание meshIndex из meshIndex_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–27

```
26 Записывает в meshIndex значение meshIndex_
```

<a id="sym-53051"></a>

## dnac::SetSkinWeightsCommand::Impl::setVertexIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetSkinWeightsCommand.cpp, строка 29 · function

```
void dnac::SetSkinWeightsCommand::Impl::setVertexIndex(std::uint32_t vertexIndex_)
```

Выполняет присваивание vertexIndex из vertexIndex_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–31

```
30 Записывает в vertexIndex значение vertexIndex_
```

<a id="sym-53052"></a>

## dnac::SetSkinWeightsCommand::Impl::setWeights

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetSkinWeightsCommand.cpp, строка 33 · function

```
void dnac::SetSkinWeightsCommand::Impl::setWeights(ConstArrayView<float> weights_)
```

AST · строки 33–35

```
34 Вызывает weights.assign(weights_.begin(), weights_.end())
```

<a id="sym-53053"></a>

## dnac::SetSkinWeightsCommand::Impl::setJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetSkinWeightsCommand.cpp, строка 37 · function

```
void dnac::SetSkinWeightsCommand::Impl::setJointIndices(ConstArrayView<std::uint16_t> jointIndices_)
```

AST · строки 37–39

```
38 Вызывает jointIndices.assign(jointIndices_.begin(), jointIndices_.end())
```

<a id="sym-53054"></a>

## dnac::SetSkinWeightsCommand::Impl::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetSkinWeightsCommand.cpp, строка 41 · function

```
void dnac::SetSkinWeightsCommand::Impl::run(DNACalibDNAReaderImpl * output)
```

AST · строки 41–47

```
42 Вызывает output->setSkinWeightsValues(meshIndex, vertexIndex, weights.data(), static_cast<std::uint16_t>(weights.size()))
43 Вызывает output->setSkinWeightsJointIndices(meshIndex, vertexIndex, jointIndices.data(), static_cast<std::uint16_t>(jointIndices.size()))
```

<a id="sym-53055"></a>

## dnac::SetSkinWeightsCommand::SetSkinWeightsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetSkinWeightsCommand.cpp, строка 56 · function

```
dnac::SetSkinWeightsCommand::SetSkinWeightsCommand(MemoryResource * memRes)
```

AST · строки 56–58

```
56 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
57 Пустое тело функции.
```

<a id="sym-53056"></a>

## dnac::SetSkinWeightsCommand::SetSkinWeightsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetSkinWeightsCommand.cpp, строка 60 · function

```
dnac::SetSkinWeightsCommand::SetSkinWeightsCommand(std::uint16_t meshIndex,std::uint32_t vertexIndex,ConstArrayView<float> weights,ConstArrayView<std::uint16_t> jointIndices,MemoryResource * memRes)
```

AST · строки 60–71

```
64 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
67 Вызывает pImpl->setMeshIndex(meshIndex)
68 Вызывает pImpl->setVertexIndex(vertexIndex)
69 Вызывает pImpl->setWeights(weights)
70 Вызывает pImpl->setJointIndices(jointIndices)
```

<a id="sym-53057"></a>

## dnac::SetSkinWeightsCommand::~SetSkinWeightsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetSkinWeightsCommand.cpp, строка 73 · prototype

```
dnac::SetSkinWeightsCommand::~SetSkinWeightsCommand()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-53058"></a>

## dnac::SetSkinWeightsCommand::SetSkinWeightsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetSkinWeightsCommand.cpp, строка 74 · prototype

```
dnac::SetSkinWeightsCommand::SetSkinWeightsCommand(SetSkinWeightsCommand &&)
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-53059"></a>

## dnac::SetSkinWeightsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetSkinWeightsCommand.cpp, строка 75 · prototype

```
SetSkinWeightsCommand & dnac::SetSkinWeightsCommand::operator =(SetSkinWeightsCommand &&)
```

Явное объявление · строки 75–75

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-53060"></a>

## dnac::SetSkinWeightsCommand::setMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetSkinWeightsCommand.cpp, строка 77 · function

```
void dnac::SetSkinWeightsCommand::setMeshIndex(std::uint16_t meshIndex)
```

Передаёт управление pImpl->setMeshIndex с аргументами meshIndex. Сам вызов записан как отдельная инструкция.

AST · строки 77–79

```
78 Вызывает pImpl->setMeshIndex(meshIndex)
```

<a id="sym-53061"></a>

## dnac::SetSkinWeightsCommand::setVertexIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetSkinWeightsCommand.cpp, строка 81 · function

```
void dnac::SetSkinWeightsCommand::setVertexIndex(std::uint32_t vertexIndex)
```

Передаёт управление pImpl->setVertexIndex с аргументами vertexIndex. Сам вызов записан как отдельная инструкция.

AST · строки 81–83

```
82 Вызывает pImpl->setVertexIndex(vertexIndex)
```

<a id="sym-53062"></a>

## dnac::SetSkinWeightsCommand::setWeights

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetSkinWeightsCommand.cpp, строка 85 · function

```
void dnac::SetSkinWeightsCommand::setWeights(ConstArrayView<float> weights)
```

Передаёт управление pImpl->setWeights с аргументами weights. Сам вызов записан как отдельная инструкция.

AST · строки 85–87

```
86 Вызывает pImpl->setWeights(weights)
```

<a id="sym-53063"></a>

## dnac::SetSkinWeightsCommand::setJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetSkinWeightsCommand.cpp, строка 89 · function

```
void dnac::SetSkinWeightsCommand::setJointIndices(ConstArrayView<std::uint16_t> jointIndices)
```

Передаёт управление pImpl->setJointIndices с аргументами jointIndices. Сам вызов записан как отдельная инструкция.

AST · строки 89–91

```
90 Вызывает pImpl->setJointIndices(jointIndices)
```

<a id="sym-53064"></a>

## dnac::SetSkinWeightsCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetSkinWeightsCommand.cpp, строка 93 · function

```
void dnac::SetSkinWeightsCommand::run(DNACalibDNAReader * output)
```

AST · строки 93–95

```
94 Вызывает pImpl->run(static_cast<DNACalibDNAReaderImpl*>(output))
```

<a id="sym-53065"></a>

## dnac::SetVertexPositionsCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetVertexPositionsCommand.cpp, строка 20 · function

```
dnac::SetVertexPositionsCommand::Impl::Impl(MemoryResource * memRes_)
```

AST · строки 20–26

```
20 Инициализирует — : Super{memRes_}, positions{memRes_}, masks{memRes_}, operation{VectorOperation::Interpolate}, meshIndex{}
25 Пустое тело функции.
```

<a id="sym-53066"></a>

## dnac::SetVertexPositionsCommand::Impl::setMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetVertexPositionsCommand.cpp, строка 28 · function

```
void dnac::SetVertexPositionsCommand::Impl::setMeshIndex(std::uint16_t meshIndex_)
```

Выполняет присваивание meshIndex из meshIndex_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–30

```
29 Записывает в meshIndex значение meshIndex_
```

<a id="sym-53067"></a>

## dnac::SetVertexPositionsCommand::Impl::setPositions

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetVertexPositionsCommand.cpp, строка 32 · function

```
void dnac::SetVertexPositionsCommand::Impl::setPositions(ConstArrayView<Vector3> positions_)
```

AST · строки 32–34

```
33 Вызывает positions.assign(positions_.begin(), positions_.end())
```

<a id="sym-53068"></a>

## dnac::SetVertexPositionsCommand::Impl::setPositions

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetVertexPositionsCommand.cpp, строка 36 · function

```
void dnac::SetVertexPositionsCommand::Impl::setPositions(ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs)
```

AST · строки 36–40

```
37 Вызывает positions.xs.assign(xs.begin(), xs.end())
38 Вызывает positions.ys.assign(ys.begin(), ys.end())
39 Вызывает positions.zs.assign(zs.begin(), zs.end())
```

<a id="sym-53069"></a>

## dnac::SetVertexPositionsCommand::Impl::setMasks

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetVertexPositionsCommand.cpp, строка 42 · function

```
void dnac::SetVertexPositionsCommand::Impl::setMasks(ConstArrayView<float> masks_)
```

AST · строки 42–44

```
43 Вызывает masks.assign(masks_.begin(), masks_.end())
```

<a id="sym-53070"></a>

## dnac::SetVertexPositionsCommand::Impl::setOperation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetVertexPositionsCommand.cpp, строка 46 · function

```
void dnac::SetVertexPositionsCommand::Impl::setOperation(VectorOperation operation_)
```

Выполняет присваивание operation из operation_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–48

```
47 Записывает в operation значение operation_
```

<a id="sym-53071"></a>

## dnac::SetVertexPositionsCommand::Impl::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetVertexPositionsCommand.cpp, строка 50 · function

```
void dnac::SetVertexPositionsCommand::Impl::run(DNACalibDNAReaderImpl * output)
```

AST · строки 50–55

```
51 Вызывает status.reset()
52 Объявляет — auto getWeight = WeightGetterFactory::create(masks);
53 Объявляет — auto op = OperationFactory::create(operation);
54 Вызывает computeVertexPositions(op, getWeight, output)
```

<a id="sym-53072"></a>

## dnac::SetVertexPositionsCommand::Impl::computeVertexPositions

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetVertexPositionsCommand.cpp, строка 59 · function

```
void dnac::SetVertexPositionsCommand::Impl::computeVertexPositions(FOperation op,FWeightGetter getWeight,DNACalibDNAReaderImpl * output)
```

AST · строки 59–82

```
60 Объявляет — const auto xs = output->getVertexPositionXs(meshIndex);
61 Объявляет — const auto ys = output->getVertexPositionYs(meshIndex);
62 Объявляет — const auto zs = output->getVertexPositionZs(meshIndex);
63 Вызывает assert((xs.size() == ys.size()) && (ys.size() == zs.size()))
64 Объявляет — RawVector3Vector result{xs, ys, zs, output->getMemoryResource()};
66 Вызывает result.resize(positions.size(), 0.0f)
67 Если (!masks.empty() && (positions.size() != masks.size()))
68   Объявляет — const auto message = formatString(output->getMemoryResource(), "Number of set positions (%hu) differs from number of set masks (%hu).", positions.size(), masks.size());
72   Вызывает status.set(PositionsMasksCountMismatch, message.c_str())
73   Завершает вызов без значения
75 Цикл — for (std::uint32_t i = 0u; i < positions.size(); ++i)
76   Объявляет — const float weight = getWeight(masks.data(), i);
77   Записывает в result.xs[i] значение op(result.xs[i], positions.xs[i], weight)
78   Записывает в result.ys[i] значение op(result.ys[i], positions.ys[i], weight)
79   Записывает в result.zs[i] значение op(result.zs[i], positions.zs[i], weight)
81 Вызывает output->setVertexPositions(meshIndex, std::move(result))
```

<a id="sym-53073"></a>

## dnac::SetVertexPositionsCommand::SetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetVertexPositionsCommand.cpp, строка 104 · function

```
dnac::SetVertexPositionsCommand::SetVertexPositionsCommand(MemoryResource * memRes)
```

AST · строки 104–106

```
104 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
105 Пустое тело функции.
```

<a id="sym-53074"></a>

## dnac::SetVertexPositionsCommand::SetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetVertexPositionsCommand.cpp, строка 108 · function

```
dnac::SetVertexPositionsCommand::SetVertexPositionsCommand(std::uint16_t meshIndex,ConstArrayView<Vector3> positions,VectorOperation operation,MemoryResource * memRes)
```

AST · строки 108–117

```
111 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
114 Вызывает pImpl->setMeshIndex(meshIndex)
115 Вызывает pImpl->setPositions(positions)
116 Вызывает pImpl->setOperation(operation)
```

<a id="sym-53075"></a>

## dnac::SetVertexPositionsCommand::SetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetVertexPositionsCommand.cpp, строка 119 · function

```
dnac::SetVertexPositionsCommand::SetVertexPositionsCommand(std::uint16_t meshIndex,ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs,VectorOperation operation,MemoryResource * memRes)
```

AST · строки 119–130

```
124 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
127 Вызывает pImpl->setMeshIndex(meshIndex)
128 Вызывает pImpl->setPositions(xs, ys, zs)
129 Вызывает pImpl->setOperation(operation)
```

<a id="sym-53076"></a>

## dnac::SetVertexPositionsCommand::SetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetVertexPositionsCommand.cpp, строка 132 · function

```
dnac::SetVertexPositionsCommand::SetVertexPositionsCommand(std::uint16_t meshIndex,ConstArrayView<Vector3> positions,ConstArrayView<float> masks,VectorOperation operation,MemoryResource * memRes)
```

AST · строки 132–143

```
136 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
139 Вызывает pImpl->setMeshIndex(meshIndex)
140 Вызывает pImpl->setPositions(positions)
141 Вызывает pImpl->setMasks(masks)
142 Вызывает pImpl->setOperation(operation)
```

<a id="sym-53077"></a>

## dnac::SetVertexPositionsCommand::SetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetVertexPositionsCommand.cpp, строка 145 · function

```
dnac::SetVertexPositionsCommand::SetVertexPositionsCommand(std::uint16_t meshIndex,ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs,ConstArrayView<float> masks,VectorOperation operation,MemoryResource * memRes)
```

AST · строки 145–158

```
151 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
154 Вызывает pImpl->setMeshIndex(meshIndex)
155 Вызывает pImpl->setPositions(xs, ys, zs)
156 Вызывает pImpl->setMasks(masks)
157 Вызывает pImpl->setOperation(operation)
```

<a id="sym-53078"></a>

## dnac::SetVertexPositionsCommand::~SetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetVertexPositionsCommand.cpp, строка 160 · prototype

```
dnac::SetVertexPositionsCommand::~SetVertexPositionsCommand()
```

Явное объявление · строки 160–160

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-53079"></a>

## dnac::SetVertexPositionsCommand::SetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetVertexPositionsCommand.cpp, строка 161 · prototype

```
dnac::SetVertexPositionsCommand::SetVertexPositionsCommand(SetVertexPositionsCommand &&)
```

Явное объявление · строки 161–161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-53080"></a>

## dnac::SetVertexPositionsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetVertexPositionsCommand.cpp, строка 162 · prototype

```
SetVertexPositionsCommand & dnac::SetVertexPositionsCommand::operator =(SetVertexPositionsCommand &&)
```

Явное объявление · строки 162–162

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-53081"></a>

## dnac::SetVertexPositionsCommand::setMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetVertexPositionsCommand.cpp, строка 164 · function

```
void dnac::SetVertexPositionsCommand::setMeshIndex(std::uint16_t meshIndex)
```

Передаёт управление pImpl->setMeshIndex с аргументами meshIndex. Сам вызов записан как отдельная инструкция.

AST · строки 164–166

```
165 Вызывает pImpl->setMeshIndex(meshIndex)
```

<a id="sym-53082"></a>

## dnac::SetVertexPositionsCommand::setPositions

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetVertexPositionsCommand.cpp, строка 168 · function

```
void dnac::SetVertexPositionsCommand::setPositions(ConstArrayView<Vector3> positions)
```

Передаёт управление pImpl->setPositions с аргументами positions. Сам вызов записан как отдельная инструкция.

AST · строки 168–170

```
169 Вызывает pImpl->setPositions(positions)
```

<a id="sym-53083"></a>

## dnac::SetVertexPositionsCommand::setPositions

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetVertexPositionsCommand.cpp, строка 172 · function

```
void dnac::SetVertexPositionsCommand::setPositions(ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs)
```

Передаёт управление pImpl->setPositions с аргументами xs, ys, zs. Сам вызов записан как отдельная инструкция.

AST · строки 172–174

```
173 Вызывает pImpl->setPositions(xs, ys, zs)
```

<a id="sym-53084"></a>

## dnac::SetVertexPositionsCommand::setMasks

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetVertexPositionsCommand.cpp, строка 176 · function

```
void dnac::SetVertexPositionsCommand::setMasks(ConstArrayView<float> masks)
```

Передаёт управление pImpl->setMasks с аргументами masks. Сам вызов записан как отдельная инструкция.

AST · строки 176–178

```
177 Вызывает pImpl->setMasks(masks)
```

<a id="sym-53085"></a>

## dnac::SetVertexPositionsCommand::setOperation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetVertexPositionsCommand.cpp, строка 180 · function

```
void dnac::SetVertexPositionsCommand::setOperation(VectorOperation operation)
```

Передаёт управление pImpl->setOperation с аргументами operation. Сам вызов записан как отдельная инструкция.

AST · строки 180–182

```
181 Вызывает pImpl->setOperation(operation)
```

<a id="sym-53086"></a>

## dnac::SetVertexPositionsCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SetVertexPositionsCommand.cpp, строка 184 · function

```
void dnac::SetVertexPositionsCommand::run(DNACalibDNAReader * output)
```

AST · строки 184–186

```
185 Вызывает pImpl->run(static_cast<DNACalibDNAReaderImpl*>(output))
```

<a id="sym-53087"></a>

## dnac::WeightGetterFactory::create

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SupportFactories.h, строка 25 · function

```
GetterFunc dnac::WeightGetterFactory::create(const Vector<float> & masks)
```

AST · строки 25–30

```
26 Если (masks.empty())
27   Возвращает [](float* /*unused*/, std::size_t /*unused*/) { return 1.0f; }
29 Возвращает [](float* pMasks, std::size_t index) { return pMasks[index]; }
```

<a id="sym-53088"></a>

## dnac::WeightGetterFactory::create::__anon9f7cc7310102

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SupportFactories.h, строка 27 · function

```
dnac::WeightGetterFactory::create::__anon9f7cc7310102(float* , std::size_t )
```

Лямбда AST · строки 27–27

```
27 Захват лямбды — []
27 Возвращает 1.0f
```

<a id="sym-53089"></a>

## dnac::WeightGetterFactory::create::__anon9f7cc7310202

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SupportFactories.h, строка 29 · function

```
dnac::WeightGetterFactory::create::__anon9f7cc7310202(float* pMasks, std::size_t index)
```

Лямбда AST · строки 29–29

```
29 Захват лямбды — []
29 Возвращает pMasks[index]
```

<a id="sym-53090"></a>

## dnac::OperationFactory::create

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SupportFactories.h, строка 36 · function

```
OpFunc dnac::OperationFactory::create(VectorOperation operation)
```

AST · строки 36–56

```
37 Выбор ветви — switch (operation)
38   Ветка VectorOperation::Interpolate
39     Возвращает [](float a, float b, float weight) { return extd::interpolate(a, b, weight); }
41   Ветка VectorOperation::Add
42     Возвращает [](float a, float b, float weight) { return a + (b * weight); }
44   Ветка VectorOperation::Subtract
45     Возвращает [](float a, float b, float weight) { return a - (b * weight); }
47   Ветка VectorOperation::Multiply
48     Возвращает [](float a, float b, float weight) { return a * (b * weight); }
50   Ветка default
52     Вызывает assert(false)
53     Возвращает {}
```

<a id="sym-53091"></a>

## dnac::OperationFactory::create::__anon9f7cc7310302

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SupportFactories.h, строка 39 · function

```
dnac::OperationFactory::create::__anon9f7cc7310302(float a, float b, float weight)
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — []
39 Возвращает extd::interpolate(a, b, weight)
```

<a id="sym-53092"></a>

## dnac::OperationFactory::create::__anon9f7cc7310402

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SupportFactories.h, строка 42 · function

```
dnac::OperationFactory::create::__anon9f7cc7310402(float a, float b, float weight)
```

Лямбда AST · строки 42–42

```
42 Захват лямбды — []
42 Возвращает a + (b * weight)
```

<a id="sym-53093"></a>

## dnac::OperationFactory::create::__anon9f7cc7310502

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SupportFactories.h, строка 45 · function

```
dnac::OperationFactory::create::__anon9f7cc7310502(float a, float b, float weight)
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — []
45 Возвращает a - (b * weight)
```

<a id="sym-53094"></a>

## dnac::OperationFactory::create::__anon9f7cc7310602

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/SupportFactories.h, строка 48 · function

```
dnac::OperationFactory::create::__anon9f7cc7310602(float a, float b, float weight)
```

Лямбда AST · строки 48–48

```
48 Захват лямбды — []
48 Возвращает a * (b * weight)
```

<a id="sym-53095"></a>

## dnac::TranslateCommand::Impl::Impl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/TranslateCommand.cpp, строка 17 · function

```
dnac::TranslateCommand::Impl::Impl(MemoryResource * memRes_)
```

AST · строки 17–20

```
17 Инициализирует — : Super{memRes_}, translation{}
19 Пустое тело функции.
```

<a id="sym-53096"></a>

## dnac::TranslateCommand::Impl::setTranslation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/TranslateCommand.cpp, строка 22 · function

```
void dnac::TranslateCommand::Impl::setTranslation(Vector3 translation_)
```

Выполняет присваивание translation из translation_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–24

```
23 Записывает в translation значение translation_
```

<a id="sym-53097"></a>

## dnac::TranslateCommand::Impl::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/TranslateCommand.cpp, строка 26 · function

```
void dnac::TranslateCommand::Impl::run(DNACalibDNAReaderImpl * output)
```

AST · строки 26–31

```
27 Если (translation != Vector3{})
28   Вызывает translateNeutralJoints(output)
29   Вызывает translateVertexPositions(output)
```

<a id="sym-53098"></a>

## dnac::TranslateCommand::Impl::translateNeutralJoints

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/TranslateCommand.cpp, строка 34 · function

```
void dnac::TranslateCommand::Impl::translateNeutralJoints(DNACalibDNAReaderImpl * output)
```

AST · строки 34–43

```
35 Цикл — for (std::uint16_t jointIndex = 0u; jointIndex < output->getJointCount(); ++jointIndex)
36   Объявляет — const auto parentIndex = output->getJointParentIndex(jointIndex);
38   Если (jointIndex == parentIndex)
39     Объявляет — const auto joint = output->getNeutralJointTranslation(jointIndex);
40     Вызывает output->setNeutralJointTranslation(jointIndex, joint + translation)
```

<a id="sym-53099"></a>

## dnac::TranslateCommand::Impl::translateVertexPositions

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/TranslateCommand.cpp, строка 45 · function

```
void dnac::TranslateCommand::Impl::translateVertexPositions(DNACalibDNAReaderImpl * output)
```

AST · строки 45–59

```
46 Цикл — for (std::uint16_t meshIndex = 0u; meshIndex < output->getMeshCount(); ++meshIndex)
47   Объявляет — const auto xs = output->getVertexPositionXs(meshIndex);
48   Объявляет — const auto ys = output->getVertexPositionYs(meshIndex);
49   Объявляет — const auto zs = output->getVertexPositionZs(meshIndex);
50   Вызывает assert((xs.size() == ys.size()) && (ys.size() == zs.size()))
51   Объявляет — RawVector3Vector mesh{xs, ys, zs, output->getMemoryResource()};
52   Цикл — for (std::size_t i = 0ul; i < mesh.size(); ++i)
53     Обновляет mesh.xs[i] операцией += с translation.x
54     Обновляет mesh.ys[i] операцией += с translation.y
55     Обновляет mesh.zs[i] операцией += с translation.z
57   Вызывает output->setVertexPositions(meshIndex, std::move(mesh))
```

<a id="sym-53100"></a>

## dnac::TranslateCommand::TranslateCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/TranslateCommand.cpp, строка 65 · function

```
dnac::TranslateCommand::TranslateCommand(MemoryResource * memRes)
```

AST · строки 65–67

```
65 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
66 Пустое тело функции.
```

<a id="sym-53101"></a>

## dnac::TranslateCommand::TranslateCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/TranslateCommand.cpp, строка 69 · function

```
dnac::TranslateCommand::TranslateCommand(Vector3 translation,MemoryResource * memRes)
```

AST · строки 69–73

```
69 Инициализирует — : pImpl{makeScoped<Impl>(memRes)}
72 Вызывает pImpl->setTranslation(translation)
```

<a id="sym-53102"></a>

## dnac::TranslateCommand::~TranslateCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/TranslateCommand.cpp, строка 75 · prototype

```
dnac::TranslateCommand::~TranslateCommand()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-53103"></a>

## dnac::TranslateCommand::TranslateCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/TranslateCommand.cpp, строка 76 · prototype

```
dnac::TranslateCommand::TranslateCommand(TranslateCommand &&)
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-53104"></a>

## dnac::TranslateCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/TranslateCommand.cpp, строка 77 · prototype

```
TranslateCommand & dnac::TranslateCommand::operator =(TranslateCommand &&)
```

Явное объявление · строки 77–77

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-53105"></a>

## dnac::TranslateCommand::setTranslation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/TranslateCommand.cpp, строка 79 · function

```
void dnac::TranslateCommand::setTranslation(Vector3 translation)
```

Передаёт управление pImpl->setTranslation с аргументами translation. Сам вызов записан как отдельная инструкция.

AST · строки 79–81

```
80 Вызывает pImpl->setTranslation(translation)
```

<a id="sym-53106"></a>

## dnac::TranslateCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/commands/TranslateCommand.cpp, строка 83 · function

```
void dnac::TranslateCommand::run(DNACalibDNAReader * output)
```

AST · строки 83–85

```
84 Вызывает pImpl->run(static_cast<DNACalibDNAReaderImpl*>(output))
```

<a id="sym-53107"></a>

## dnac::BaseImpl::BaseImpl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/BaseImpl.h, строка 12 · function

```
dnac::BaseImpl::BaseImpl(MemoryResource * memRes_)
```

AST · строки 12–15

```
12 Инициализирует — : memRes{memRes_}, dna{UnknownLayerPolicy::Preserve, UpgradeFormatPolicy::Allowed, memRes}
14 Пустое тело функции.
```

<a id="sym-53108"></a>

## dnac::BaseImpl::BaseImpl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/BaseImpl.h, строка 17 · function

```
dnac::BaseImpl::BaseImpl(UnknownLayerPolicy unknownPolicy,UpgradeFormatPolicy upgradePolicy,MemoryResource * memRes_)
```

AST · строки 17–20

```
17 Инициализирует — : memRes{memRes_}, dna{unknownPolicy, upgradePolicy, memRes}
19 Пустое тело функции.
```

<a id="sym-53109"></a>

## dnac::BaseImpl::~BaseImpl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/BaseImpl.h, строка 22 · prototype

```
dnac::BaseImpl::~BaseImpl()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-53110"></a>

## dnac::BaseImpl::BaseImpl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/BaseImpl.h, строка 24 · prototype

```
dnac::BaseImpl::BaseImpl(const BaseImpl &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-53111"></a>

## dnac::BaseImpl::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/BaseImpl.h, строка 25 · prototype

```
BaseImpl & dnac::BaseImpl::operator =(const BaseImpl &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-53112"></a>

## dnac::BaseImpl::BaseImpl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/BaseImpl.h, строка 27 · prototype

```
dnac::BaseImpl::BaseImpl(BaseImpl && rhs)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-53113"></a>

## dnac::BaseImpl::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/BaseImpl.h, строка 28 · prototype

```
BaseImpl & dnac::BaseImpl::operator =(BaseImpl &&)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-53114"></a>

## dnac::BaseImpl::getMemoryResource

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/BaseImpl.h, строка 31 · function

```
MemoryResource * dnac::BaseImpl::getMemoryResource()
```

AST · строки 31–33

```
32 Возвращает memRes
```

<a id="sym-53115"></a>

## tdm::load

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 40 · function

```
void tdm::load(Archive & archive,tdm::rot_seq & value)
```

AST · строки 40–45

```
41 Вызывает archive.label("value")
42 Объявляет — std::uint32_t tmp = {};
43 Вызывает archive(tmp)
44 Записывает в value значение static_cast<tdm::rot_seq>(tmp)
```

<a id="sym-53116"></a>

## tdm::save

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 48 · function

```
void tdm::save(Archive & archive,tdm::rot_seq & value)
```

AST · строки 48–51

```
49 Вызывает archive.label("value")
50 Вызывает archive(static_cast<std::uint32_t>(value))
```

<a id="sym-53117"></a>

## tdm::load

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 59 · function

```
void tdm::load(Archive & archive,tdm::rot_sign & value)
```

AST · строки 59–73

```
60 Объявляет — std::uint32_t tmp = {};
62 Вызывает archive.label("x")
63 Вызывает archive(tmp)
64 Записывает в value.x значение static_cast<tdm::rot_dir>(tmp)
66 Вызывает archive.label("y")
67 Вызывает archive(tmp)
68 Записывает в value.y значение static_cast<tdm::rot_dir>(tmp)
70 Вызывает archive.label("z")
71 Вызывает archive(tmp)
72 Записывает в value.z значение static_cast<tdm::rot_dir>(tmp)
```

<a id="sym-53118"></a>

## tdm::save

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 76 · function

```
void tdm::save(Archive & archive,tdm::rot_sign & value)
```

AST · строки 76–85

```
77 Вызывает archive.label("x")
78 Вызывает archive(static_cast<std::uint32_t>(value.x))
80 Вызывает archive.label("y")
81 Вызывает archive(static_cast<std::uint32_t>(value.y))
83 Вызывает archive.label("z")
84 Вызывает archive(static_cast<std::uint32_t>(value.z))
```

<a id="sym-53119"></a>

## dnac::load

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 100 · function

```
void dnac::load(Archive & archive,FaceWindingOrder & value)
```

AST · строки 100–105

```
101 Вызывает archive.label("value")
102 Объявляет — std::uint8_t tmp = {};
103 Вызывает archive(tmp)
104 Записывает в value значение static_cast<FaceWindingOrder>(tmp)
```

<a id="sym-53120"></a>

## dnac::save

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 108 · function

```
void dnac::save(Archive & archive,FaceWindingOrder & value)
```

AST · строки 108–111

```
109 Вызывает archive.label("value")
110 Вызывает archive(static_cast<std::uint8_t>(value))
```

<a id="sym-53121"></a>

## dnac::Dispatcher::operator ()

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 120 · function

```
void dnac::Dispatcher::operator ()(Archive & archive,TSerializable & object,TVersion,bool transparent)
```

AST · строки 120–131

```
125 Объявляет — auto versionedObject = terse::versioned(object, terse::Version<Fallback>{});
126 Если (transparent)
127   Вызывает archive(terse::transparent(versionedObject))
128 Иначе
129   Вызывает archive(versionedObject)
```

<a id="sym-53122"></a>

## dnac::Dispatcher::operator ()

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 139 · function

```
void dnac::Dispatcher::operator ()(Archive & archive,TSerializable & object,TVersion version,bool transparent)
```

AST · строки 139–150

```
140 Если (version == Expected)
141   Объявляет — auto versionedObject = terse::versioned(object, terse::Version<Expected>{});
142   Если (transparent)
143     Вызывает archive(terse::transparent(versionedObject))
144   Иначе
145     Вызывает archive(versionedObject)
147 Иначе
148   Вызывает Super::operator()(archive, object, version, transparent)
```

<a id="sym-53123"></a>

## dnac::sid4

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 153 · function

```
std::uint32_t dnac::sid4(const char * name)
```

AST · строки 153–156

```
154 Возвращает ((static_cast<std::uint32_t>(name[0]) << 24u) + (static_cast<std::uint32_t>(name[1]) << 16u) + (static_cast<std::uint32_t>(name[2]) << 8u) + (static_cast<std::uint32_t>(name[3]) << 0u))
```

<a id="sym-53124"></a>

## dnac::rev

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 158 · function

```
std::uint32_t dnac::rev(std::uint16_t generation,std::uint16_t version)
```

AST · строки 158–160

```
159 Возвращает (static_cast<std::uint32_t>(generation) << 16u) + static_cast<std::uint32_t>(version)
```

<a id="sym-53125"></a>

## dnac::high16

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 162 · function

```
std::uint16_t dnac::high16(std::uint32_t packed)
```

AST · строки 162–164

```
163 Возвращает static_cast<std::uint16_t>(packed >> 16u)
```

<a id="sym-53126"></a>

## dnac::low16

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 166 · function

```
std::uint16_t dnac::low16(std::uint32_t packed)
```

AST · строки 166–168

```
167 Возвращает static_cast<std::uint16_t>(packed & 0x0000FFFFu)
```

<a id="sym-53127"></a>

## dnac::Version::Version

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 213 · function

```
dnac::Version::Version(FileVersion fileVersion)
```

AST · строки 213–216

```
213 Инициализирует — : generation{high16(static_cast<std::uint32_t>(fileVersion))}, version{low16(static_cast<std::uint32_t>(fileVersion))}
215 Пустое тело функции.
```

<a id="sym-53128"></a>

## dnac::Version::operator FileVersion

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 218 · function

```
dnac::Version::operator FileVersion() const
```

Границы Ctags · строки 218–220

```
219 Возвращает static_cast<FileVersion>(rev(generation, version))
```

<a id="sym-53129"></a>

## dnac::Version::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 223 · function

```
void dnac::Version::serialize(Archive & archive)
```

AST · строки 223–228

```
224 Вызывает archive.label("generation")
225 Вызывает archive(generation)
226 Вызывает archive.label("version")
227 Вызывает archive(version)
```

<a id="sym-53130"></a>

## dnac::Version::matches

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 230 · function

```
bool dnac::Version::matches(FileVersion fileVersion) const
```

AST · строки 230–233

```
231 Объявляет — const Version expected{fileVersion};
232 Возвращает (generation == expected.generation) && (version == expected.version)
```

<a id="sym-53131"></a>

## dnac::Version::supported

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 235 · function

```
bool dnac::Version::supported() const
```

AST · строки 235–237

```
236 Возвращает (generation == Version{FileVersion::latest}.generation)
```

<a id="sym-53132"></a>

## dnac::ExpectedValue::ExpectedValue

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 245 · function

```
dnac::ExpectedValue::ExpectedValue(const T & value)
```

AST · строки 245–248

```
245 Инициализирует — : expected{value}, got{}
247 Пустое тело функции.
```

<a id="sym-53133"></a>

## dnac::ExpectedValue::load

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 251 · function

```
void dnac::ExpectedValue::load(Archive & archive)
```

AST · строки 251–254

```
252 Вызывает archive.label("value")
253 Вызывает archive(got)
```

<a id="sym-53134"></a>

## dnac::ExpectedValue::save

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 257 · function

```
void dnac::ExpectedValue::save(Archive & archive)
```

AST · строки 257–261

```
258 Вызывает archive.label("value")
259 Вызывает archive(expected)
260 Записывает в got значение expected
```

<a id="sym-53135"></a>

## dnac::ExpectedValue::matches

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 263 · function

```
bool dnac::ExpectedValue::matches() const
```

AST · строки 263–265

```
264 Возвращает (expected == got)
```

<a id="sym-53136"></a>

## dnac::Signature::Signature

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 274 · function

```
dnac::Signature::Signature(SignatureValueType bytes)
```

AST · строки 274–276

```
274 Инициализирует — : value{bytes}
275 Пустое тело функции.
```

<a id="sym-53137"></a>

## dnac::Signature::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 279 · function

```
void dnac::Signature::serialize(Archive & archive)
```

AST · строки 279–282

```
280 Вызывает archive.label("data")
281 Вызывает archive(value)
```

<a id="sym-53138"></a>

## dnac::Signature::matches

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 284 · function

```
bool dnac::Signature::matches() const
```

Возвращает результат value.matches без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–286

```
285 Возвращает value.matches()
```

<a id="sym-53139"></a>

## dnac::SectionLookupTable::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 300 · function

```
void dnac::SectionLookupTable::serialize(Archive & archive)
```

AST · строки 300–317

```
301 Вызывает archive.label("descriptor")
302 Вызывает archive(descriptor)
303 Вызывает archive.label("definition")
304 Вызывает archive(definition)
305 Вызывает archive.label("behavior")
306 Вызывает archive(behavior)
307 Вызывает archive.label("controls")
308 Вызывает archive(controls)
309 Вызывает archive.label("joints")
310 Вызывает archive(joints)
311 Вызывает archive.label("blendShapeChannels")
312 Вызывает archive(blendShapeChannels)
313 Вызывает archive.label("animatedMaps")
314 Вызывает archive(animatedMaps)
315 Вызывает archive.label("geometry")
316 Вызывает archive(geometry)
```

<a id="sym-53140"></a>

## dnac::Index::label

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 327 · function

```
std::array<char,Length> dnac::Index::label()
```

AST · строки 327–335

```
328 Объявляет — std::array<char, Length> output;
329 Вызывает std::memcpy(output.data(), &id, sizeof(id))
330 Вызывает std::reverse(output.begin(), extd::advanced(output.begin(), sizeof(id)))
331 Объявляет — const std::uint32_t major = version >> 16u;
332 Объявляет — const std::uint32_t minor = version & 0x0000FFFFu;
333 Вызывает std::snprintf(output.data() + sizeof(id), output.size() - sizeof(id), "%u.%u", major, minor)
334 Возвращает output
```

<a id="sym-53141"></a>

## dnac::Index::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 338 · function

```
void dnac::Index::serialize(Archive & archive)
```

AST · строки 338–347

```
339 Вызывает archive.label("id")
340 Вызывает archive(id)
341 Вызывает archive.label("version")
342 Вызывает archive(version)
343 Вызывает archive.label("offset")
344 Вызывает archive(offset)
345 Вызывает archive.label("size")
346 Вызывает archive(size)
```

<a id="sym-53142"></a>

## dnac::IndexTable::IndexTable

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 353 · function

```
dnac::IndexTable::IndexTable(MemoryResource * memRes)
```

AST · строки 353–355

```
353 Инициализирует — : entries{memRes}
354 Пустое тело функции.
```

<a id="sym-53143"></a>

## dnac::IndexTable::get

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 357 · function

```
Index * dnac::IndexTable::get(std::uint32_t id,std::uint32_t version)
```

AST · строки 357–364

```
358 Перебор — for (auto& index : entries)
359   Если ((index.id == id) && (index.version == version))
360     Возвращает &index
363 Возвращает nullptr
```

<a id="sym-53144"></a>

## dnac::IndexTable::get

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 366 · function

```
const Index * dnac::IndexTable::get(std::uint32_t id,std::uint32_t version) const
```

AST · строки 366–368

```
367 Возвращает const_cast<IndexTable*>(this)->get(id, version)
```

<a id="sym-53145"></a>

## dnac::IndexTable::create

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 370 · function

```
Index * dnac::IndexTable::create(std::uint32_t id,std::uint32_t version)
```

AST · строки 370–374

```
371 Вызывает assert(get(id, version) == nullptr)
372 Вызывает entries.push_back({id, version, {}, {}})
373 Возвращает &entries.back()
```

<a id="sym-53146"></a>

## dnac::IndexTable::destroy

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 376 · function

```
void dnac::IndexTable::destroy(std::uint32_t id,std::uint32_t version)
```

AST · строки 376–382

```
377 Вызывает entries.erase( std::remove_if(entries.begin(), entries.end(), [id, version](const Index& index) { return (index.id == id) && (index.version == version); }), entries.end())
```

<a id="sym-53147"></a>

## dnac::IndexTable::destroy::__anona240e0880102

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 380 · function

```
dnac::IndexTable::destroy::__anona240e0880102(const Index& index)
```

Лямбда AST · строки 380–380

```
380 Захват лямбды — [id, version]
380 Возвращает (index.id == id) && (index.version == version)
```

<a id="sym-53148"></a>

## dnac::IndexTable::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 385 · function

```
void dnac::IndexTable::serialize(Archive & archive)
```

AST · строки 385–388

```
386 Вызывает archive.label("entries")
387 Вызывает archive(entries)
```

<a id="sym-53149"></a>

## dnac::UnknownLayer::UnknownLayer

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 396 · function

```
dnac::UnknownLayer::UnknownLayer(std::uint32_t id_,std::uint32_t version_,MemoryResource * memRes)
```

AST · строки 396–400

```
396 Инициализирует — : id{id_}, version{version_}, data{memRes}
399 Пустое тело функции.
```

<a id="sym-53150"></a>

## dnac::UnknownLayer::layerId

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 402 · function

```
std::uint32_t dnac::UnknownLayer::layerId()
```

AST · строки 402–404

```
403 Возвращает id
```

<a id="sym-53151"></a>

## dnac::UnknownLayer::layerVersion

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 406 · function

```
std::uint32_t dnac::UnknownLayer::layerVersion()
```

AST · строки 406–408

```
407 Возвращает version
```

<a id="sym-53152"></a>

## dnac::UnknownLayer::layerSupported

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 410 · function

```
bool dnac::UnknownLayer::layerSupported(FileVersion)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 410–412

```
411 Возвращает true
```

<a id="sym-53153"></a>

## dnac::UnknownLayer::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 415 · function

```
void dnac::UnknownLayer::serialize(Archive & archive)
```

AST · строки 415–432

```
418 Объявляет — auto context = static_cast<SerializationContext*>(archive.getUserData());
419 Объявляет — auto index = static_cast<Index*>(context->data);
421 Объявляет — const auto layerName = index->label();
422 Вызывает archive.label(layerName.data())
424 Вызывает archive(terse::proxy(index->offset))
425 Объявляет — terse::Anchor<std::uint32_t> base;
426 Вызывает archive(base)
429 Вызывает data.setSize(archive.boundSize(static_cast<std::size_t>(index->size.value)))
430 Вызывает archive(data)
431 Вызывает archive(terse::proxy(index->size, base))
```

<a id="sym-53154"></a>

## dnac::Layer::Layer

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 439 · function

```
dnac::Layer::Layer(Args &&...args)
```

AST · строки 439–441

```
439 Инициализирует — : TData{std::forward<Args>(args)...}
440 Пустое тело функции.
```

<a id="sym-53155"></a>

## dnac::Layer::layerId

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 443 · function

```
std::uint32_t dnac::Layer::layerId()
```

AST · строки 443–445

```
444 Возвращает Id
```

<a id="sym-53156"></a>

## dnac::Layer::layerVersion

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 447 · function

```
std::uint32_t dnac::Layer::layerVersion()
```

AST · строки 447–449

```
448 Возвращает Version
```

<a id="sym-53157"></a>

## dnac::Layer::layerSupported

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 451 · function

```
bool dnac::Layer::layerSupported(FileVersion inVersion)
```

AST · строки 451–453

```
452 Возвращает (inVersion >= AvailableFromFileVersion)
```

<a id="sym-53158"></a>

## dnac::Layer::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 456 · function

```
void dnac::Layer::serialize(Archive & archive)
```

AST · строки 456–470

```
459 Объявляет — auto context = static_cast<SerializationContext*>(archive.getUserData());
460 Объявляет — auto index = static_cast<Index*>(context->data);
462 Объявляет — const auto layerName = index->label();
463 Вызывает archive.label(layerName.data())
465 Вызывает archive(terse::proxy(index->offset))
466 Объявляет — terse::Anchor<std::uint32_t> base;
467 Вызывает archive(base)
468 Вызывает Dispatch()(archive, static_cast<TData&>(*this), context->version, false)
469 Вызывает archive(terse::proxy(index->size, base))
```

<a id="sym-53159"></a>

## dnac::LayerContainer::LayerContainer

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 482 · function

```
dnac::LayerContainer::LayerContainer(UnknownLayerPolicy unknownPolicy_,UpgradeFormatPolicy upgradePolicy_,MemoryResource * memRes)
```

AST · строки 482–486

```
482 Инициализирует — : unknownPolicy{unknownPolicy_}, upgradePolicy{upgradePolicy_}, unknownLayers{memRes}
485 Пустое тело функции.
```

<a id="sym-53160"></a>

## dnac::LayerContainer::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 489 · function

```
void dnac::LayerContainer::serialize(TArchive & archive)
```

AST · строки 489–511

```
490 Объявляет — auto context = static_cast<SerializationContext*>(archive.getUserData());
491 Объявляет — auto index = static_cast<Index*>(context->data);
493 Перебор — for (auto& layer : unknownLayers)
494   Если ((index->id == layer.layerId()) && (index->version == layer.layerVersion()))
495     Вызывает archive(terse::transparent(layer))
496     Завершает вызов без значения
503 Если (unknownPolicy == UnknownLayerPolicy::Preserve)
504   Объявляет — auto memRes = unknownLayers.get_allocator().getMemoryResource();
505   Вызывает unknownLayers.push_back(UnknownLayer{index->id, index->version, memRes})
506   Вызывает archive(terse::transparent(unknownLayers.back()))
507 Иначе
509   Записывает в context->data значение nullptr
```

<a id="sym-53161"></a>

## dnac::LayerContainer::updateIndexTable

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 513 · function

```
void dnac::LayerContainer::updateIndexTable(IndexTable &,FileVersion)
```

AST · строки 513–515

```
513 Пустое тело функции.
```

<a id="sym-53162"></a>

## dnac::LayerContainer::LayerContainer

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 524 · function

```
dnac::LayerContainer::LayerContainer(UnknownLayerPolicy unknownPolicy_,UpgradeFormatPolicy upgradePolicy_,MemoryResource * memRes,TLayer * layer_,TRest * ...rest)
```

AST · строки 524–531

```
528 Инициализирует — : Super{unknownPolicy_, upgradePolicy_, memRes, std::forward<TRest*>(rest)...}, layer{layer_}
530 Пустое тело функции.
```

<a id="sym-53163"></a>

## dnac::LayerContainer::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 534 · function

```
void dnac::LayerContainer::serialize(TArchive & archive)
```

AST · строки 534–542

```
535 Объявляет — auto context = static_cast<SerializationContext*>(archive.getUserData());
536 Объявляет — auto index = static_cast<Index*>(context->data);
537 Если ((index->id == layer->layerId()) && (index->version == layer->layerVersion()))
538   Вызывает archive(terse::transparent(*layer))
539 Иначе
540   Вызывает archive(terse::transparent(static_cast<Super&>(*this)))
```

<a id="sym-53164"></a>

## dnac::LayerContainer::updateIndexTable

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 544 · function

```
void dnac::LayerContainer::updateIndexTable(IndexTable & indexTable,FileVersion fileVersion)
```

AST · строки 544–558

```
545 Объявляет — const bool exists = (indexTable.get(layer->layerId(), layer->layerVersion()) != nullptr);
546 Если (layer->layerSupported(fileVersion))
549   Если (!exists && (this->upgradePolicy == UpgradeFormatPolicy::Allowed))
550     Вызывает indexTable.create(layer->layerId(), layer->layerVersion())
552 Иначе
553   Если (exists && (this->unknownPolicy == UnknownLayerPolicy::Ignore))
554     Вызывает indexTable.destroy(layer->layerId(), layer->layerVersion())
557 Вызывает Super::updateIndexTable(indexTable, fileVersion)
```

<a id="sym-53165"></a>

## dnac::RawSurjectiveMapping::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 566 · function

```
void dnac::RawSurjectiveMapping::serialize(Archive & archive)
```

AST · строки 566–571

```
567 Вызывает archive.label("from")
568 Вызывает archive(this->from)
569 Вызывает archive.label("to")
570 Вызывает archive(this->to)
```

<a id="sym-53166"></a>

## dnac::RawCoordinateSystem::operator ==

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 579 · function

```
bool dnac::RawCoordinateSystem::operator ==(const CoordinateSystem & coordinateSystem) const
```

AST · строки 579–583

```
580 Возвращает (static_cast<std::uint16_t>(coordinateSystem.x) == xAxis && static_cast<std::uint16_t>(coordinateSystem.y) == yAxis && static_cast<std::uint16_t>(coordinateSystem.z) == zAxis)
```

<a id="sym-53167"></a>

## dnac::RawCoordinateSystem::operator !=

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 585 · function

```
bool dnac::RawCoordinateSystem::operator !=(const CoordinateSystem & coordinateSystem) const
```

AST · строки 585–587

```
586 Возвращает !(*this == coordinateSystem)
```

<a id="sym-53168"></a>

## dnac::RawCoordinateSystem::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 590 · function

```
void dnac::RawCoordinateSystem::serialize(Archive & archive)
```

AST · строки 590–597

```
591 Вызывает archive.label("xAxis")
592 Вызывает archive(xAxis)
593 Вызывает archive.label("yAxis")
594 Вызывает archive(yAxis)
595 Вызывает archive.label("zAxis")
596 Вызывает archive(zAxis)
```

<a id="sym-53169"></a>

## dnac::RawLODMapping::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 604 · function

```
void dnac::RawLODMapping::serialize(Archive & archive)
```

AST · строки 604–609

```
605 Вызывает archive.label("lods")
606 Вызывает archive(lods)
607 Вызывает archive.label("indices")
608 Вызывает archive(indices)
```

<a id="sym-53170"></a>

## dnac::RawDescriptor::RawDescriptor

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 628 · function

```
dnac::RawDescriptor::RawDescriptor(MemoryResource * memRes)
```

AST · строки 628–641

```
628 Инициализирует — : name{memRes}, archetype{}, gender{}, age{}, metadata{memRes}, translationUnit{}, rotationUnit{}, coordinateSystem{}, lodCount{}, maxLOD{}, complexity{memRes}, dbName{memRes}
640 Пустое тело функции.
```

<a id="sym-53171"></a>

## dnac::RawDescriptor::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 644 · function

```
void dnac::RawDescriptor::serialize(Archive & archive)
```

AST · строки 644–669

```
645 Вызывает archive.label("name")
646 Вызывает archive(name)
647 Вызывает archive.label("archetype")
648 Вызывает archive(archetype)
649 Вызывает archive.label("gender")
650 Вызывает archive(gender)
651 Вызывает archive.label("age")
652 Вызывает archive(age)
653 Вызывает archive.label("metadata")
654 Вызывает archive(metadata)
655 Вызывает archive.label("translationUnit")
656 Вызывает archive(translationUnit)
657 Вызывает archive.label("rotationUnit")
658 Вызывает archive(rotationUnit)
659 Вызывает archive.label("coordinateSystem")
660 Вызывает archive(coordinateSystem)
661 Вызывает archive.label("lodCount")
662 Вызывает archive(lodCount)
663 Вызывает archive.label("maxLOD")
664 Вызывает archive(maxLOD)
665 Вызывает archive.label("complexity")
666 Вызывает archive(complexity)
667 Вызывает archive.label("dbName")
668 Вызывает archive(dbName)
```

<a id="sym-53172"></a>

## dnac::RawDescriptorExt::RawDescriptorExt

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 677 · function

```
dnac::RawDescriptorExt::RawDescriptorExt(MemoryResource * memRes)
```

AST · строки 677–682

```
677 Инициализирует — : rotationSequence{RotationSequence::xyz}, rotationSign{RotationDirection::positive, RotationDirection::positive, RotationDirection::positive}, faceWindingOrder{FaceWindingOrder::ccw}
681 Вызывает UNUSED(memRes)
```

<a id="sym-53173"></a>

## dnac::RawDescriptorExt::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 685 · function

```
void dnac::RawDescriptorExt::serialize(Archive & archive,terse::Version<FileVersion::v21>)
```

AST · строки 685–690

```
686 Вызывает archive.label("rotationSequence")
687 Вызывает archive(rotationSequence)
688 Вызывает archive.label("rotationSign")
689 Вызывает archive(rotationSign)
```

<a id="sym-53174"></a>

## dnac::RawDescriptorExt::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 693 · function

```
void dnac::RawDescriptorExt::serialize(Archive & archive,terse::Version<FileVersion::v22>)
```

Передаёт управление serialize с аргументами archive, terse::Version<FileVersion::v21>{}. Сам вызов записан как отдельная инструкция.

AST · строки 693–695

```
694 Вызывает serialize(archive, terse::Version<FileVersion::v21>{})
```

<a id="sym-53175"></a>

## dnac::RawDescriptorExt::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 698 · function

```
void dnac::RawDescriptorExt::serialize(Archive & archive,terse::Version<FileVersion::v23>)
```

Передаёт управление serialize с аргументами archive, terse::Version<FileVersion::v21>{}. Сам вызов записан как отдельная инструкция.

AST · строки 698–700

```
699 Вызывает serialize(archive, terse::Version<FileVersion::v21>{})
```

<a id="sym-53176"></a>

## dnac::RawDescriptorExt::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 703 · function

```
void dnac::RawDescriptorExt::serialize(Archive & archive,terse::Version<FileVersion::v24>)
```

Передаёт управление serialize с аргументами archive, terse::Version<FileVersion::v21>{}. Сам вызов записан как отдельная инструкция.

AST · строки 703–705

```
704 Вызывает serialize(archive, terse::Version<FileVersion::v21>{})
```

<a id="sym-53177"></a>

## dnac::RawDescriptorExt::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 708 · function

```
void dnac::RawDescriptorExt::serialize(Archive & archive,terse::Version<FileVersion::v25>)
```

Передаёт управление serialize с аргументами archive, terse::Version<FileVersion::v21>{}. Сам вызов записан как отдельная инструкция.

AST · строки 708–710

```
709 Вызывает serialize(archive, terse::Version<FileVersion::v21>{})
```

<a id="sym-53178"></a>

## dnac::RawDescriptorExt::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 713 · function

```
void dnac::RawDescriptorExt::serialize(Archive & archive,terse::Version<FileVersion::v26>)
```

Передаёт управление serialize с аргументами archive, terse::Version<FileVersion::v21>{}. Сам вызов записан как отдельная инструкция.

AST · строки 713–715

```
714 Вызывает serialize(archive, terse::Version<FileVersion::v21>{})
```

<a id="sym-53179"></a>

## dnac::RawDescriptorExt::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 718 · function

```
void dnac::RawDescriptorExt::serialize(Archive & archive,terse::Version<FileVersion::v27>)
```

Передаёт управление serialize с аргументами archive, terse::Version<FileVersion::v21>{}. Сам вызов записан как отдельная инструкция.

AST · строки 718–720

```
719 Вызывает serialize(archive, terse::Version<FileVersion::v21>{})
```

<a id="sym-53180"></a>

## dnac::RawDescriptorExt::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 723 · function

```
void dnac::RawDescriptorExt::serialize(Archive & archive,AnyVersion)
```

AST · строки 723–730

```
724 Вызывает archive.label("rotationSequence")
725 Вызывает archive(rotationSequence)
726 Вызывает archive.label("rotationSign")
727 Вызывает archive(rotationSign)
728 Вызывает archive.label("faceWindingOrder")
729 Вызывает archive(faceWindingOrder)
```

<a id="sym-53181"></a>

## dnac::RawVector3Vector::RawVector3Vector

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 738 · function

```
dnac::RawVector3Vector::RawVector3Vector(MemoryResource * memRes)
```

AST · строки 738–742

```
738 Инициализирует — : xs{memRes}, ys{memRes}, zs{memRes}
741 Пустое тело функции.
```

<a id="sym-53182"></a>

## dnac::RawVector3Vector::RawVector3Vector

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 744 · function

```
dnac::RawVector3Vector::RawVector3Vector(std::size_t size_,float initial,MemoryResource * memRes)
```

AST · строки 744–748

```
744 Инициализирует — : xs{size_, initial, memRes}, ys{size_, initial, memRes}, zs{size_, initial, memRes}
747 Пустое тело функции.
```

<a id="sym-53183"></a>

## dnac::RawVector3Vector::RawVector3Vector

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 750 · function

```
dnac::RawVector3Vector::RawVector3Vector(ConstArrayView<float> xs_,ConstArrayView<float> ys_,ConstArrayView<float> zs_,MemoryResource * memRes)
```

AST · строки 750–754

```
750 Инициализирует — : xs{xs_.begin(), xs_.end(), memRes}, ys{ys_.begin(), ys_.end(), memRes}, zs{zs_.begin(), zs_.end(), memRes}
753 Пустое тело функции.
```

<a id="sym-53184"></a>

## dnac::RawVector3Vector::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 757 · function

```
void dnac::RawVector3Vector::serialize(Archive & archive)
```

AST · строки 757–764

```
758 Вызывает archive.label("xs")
759 Вызывает archive(xs)
760 Вызывает archive.label("ys")
761 Вызывает archive(ys)
762 Вызывает archive.label("zs")
763 Вызывает archive(zs)
```

<a id="sym-53185"></a>

## dnac::RawVector3Vector::size

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 766 · function

```
std::size_t dnac::RawVector3Vector::size() const
```

AST · строки 766–769

```
767 Вызывает assert(xs.size() == ys.size() && ys.size() == zs.size())
768 Возвращает xs.size()
```

<a id="sym-53186"></a>

## dnac::RawVector3Vector::reserve

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 771 · function

```
void dnac::RawVector3Vector::reserve(std::size_t count)
```

AST · строки 771–775

```
772 Вызывает xs.resize_uninitialized(count)
773 Вызывает ys.resize_uninitialized(count)
774 Вызывает zs.resize_uninitialized(count)
```

<a id="sym-53187"></a>

## dnac::RawVector3Vector::resize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 777 · function

```
void dnac::RawVector3Vector::resize(std::size_t count)
```

AST · строки 777–781

```
778 Вызывает xs.resize(count)
779 Вызывает ys.resize(count)
780 Вызывает zs.resize(count)
```

<a id="sym-53188"></a>

## dnac::RawVector3Vector::resize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 783 · function

```
void dnac::RawVector3Vector::resize(std::size_t count,float value)
```

AST · строки 783–787

```
784 Вызывает xs.resize(count, value)
785 Вызывает ys.resize(count, value)
786 Вызывает zs.resize(count, value)
```

<a id="sym-53189"></a>

## dnac::RawVector3Vector::clear

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 789 · function

```
void dnac::RawVector3Vector::clear()
```

AST · строки 789–793

```
790 Вызывает xs.clear()
791 Вызывает ys.clear()
792 Вызывает zs.clear()
```

<a id="sym-53190"></a>

## dnac::RawVector3Vector::assign

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 796 · function

```
void dnac::RawVector3Vector::assign(Iterator start,Iterator end)
```

AST · строки 796–804

```
797 Вызывает reserve(static_cast<std::size_t>(std::distance(start, end)))
798 Объявляет — std::size_t i{};
799 Цикл — for (auto it = start; it != end; ++it, ++i)
800   Записывает в xs[i] значение it->x
801   Записывает в ys[i] значение it->y
802   Записывает в zs[i] значение it->z
```

<a id="sym-53191"></a>

## dnac::RawDefinition::RawDefinition

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 823 · function

```
dnac::RawDefinition::RawDefinition(MemoryResource * memRes)
```

AST · строки 823–838

```
823 Инициализирует — : lodJointMapping{memRes}, lodBlendShapeMapping{memRes}, lodAnimatedMapMapping{memRes}, lodMeshMapping{memRes}, guiControlNames{memRes}, rawControlNames{memRes}, jointNames{memRes}, blendShapeChannelNames{memRes}, animatedMapNames{memRes}, meshNames{memRes}, meshBlendShapeChannelMapping{memRes}, jointHierarchy{memRes}, neutralJointTranslations{memRes}, neutralJointRotations{memRes}
837 Пустое тело функции.
```

<a id="sym-53192"></a>

## dnac::RawDefinition::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 841 · function

```
void dnac::RawDefinition::serialize(Archive & archive)
```

AST · строки 841–870

```
842 Вызывает archive.label("lodJointMapping")
843 Вызывает archive(lodJointMapping)
844 Вызывает archive.label("lodBlendShapeMapping")
845 Вызывает archive(lodBlendShapeMapping)
846 Вызывает archive.label("lodAnimatedMapMapping")
847 Вызывает archive(lodAnimatedMapMapping)
848 Вызывает archive.label("lodMeshMapping")
849 Вызывает archive(lodMeshMapping)
850 Вызывает archive.label("guiControlNames")
851 Вызывает archive(guiControlNames)
852 Вызывает archive.label("rawControlNames")
853 Вызывает archive(rawControlNames)
854 Вызывает archive.label("jointNames")
855 Вызывает archive(jointNames)
856 Вызывает archive.label("blendShapeChannelNames")
857 Вызывает archive(blendShapeChannelNames)
858 Вызывает archive.label("animatedMapNames")
859 Вызывает archive(animatedMapNames)
860 Вызывает archive.label("meshNames")
861 Вызывает archive(meshNames)
862 Вызывает archive.label("meshBlendShapeChannelMapping")
863 Вызывает archive(meshBlendShapeChannelMapping)
864 Вызывает archive.label("jointHierarchy")
865 Вызывает archive(jointHierarchy)
866 Вызывает archive.label("neutralJointTranslations")
867 Вызывает archive(neutralJointTranslations)
868 Вызывает archive.label("neutralJointRotations")
869 Вызывает archive(neutralJointRotations)
```

<a id="sym-53193"></a>

## dnac::RawConditionalTable::RawConditionalTable

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 881 · function

```
dnac::RawConditionalTable::RawConditionalTable(MemoryResource * memRes)
```

AST · строки 881–888

```
881 Инициализирует — : inputIndices{memRes}, outputIndices{memRes}, fromValues{memRes}, toValues{memRes}, slopeValues{memRes}, cutValues{memRes}
887 Пустое тело функции.
```

<a id="sym-53194"></a>

## dnac::RawConditionalTable::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 891 · function

```
void dnac::RawConditionalTable::serialize(Archive & archive)
```

AST · строки 891–904

```
892 Вызывает archive.label("inputIndices")
893 Вызывает archive(inputIndices)
894 Вызывает archive.label("outputIndices")
895 Вызывает archive(outputIndices)
896 Вызывает archive.label("fromValues")
897 Вызывает archive(fromValues)
898 Вызывает archive.label("toValues")
899 Вызывает archive(toValues)
900 Вызывает archive.label("slopeValues")
901 Вызывает archive(slopeValues)
902 Вызывает archive.label("cutValues")
903 Вызывает archive(cutValues)
```

<a id="sym-53195"></a>

## dnac::RawPSDMatrix::RawPSDMatrix

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 912 · function

```
dnac::RawPSDMatrix::RawPSDMatrix(MemoryResource * memRes)
```

AST · строки 912–916

```
912 Инициализирует — : rows{memRes}, columns{memRes}, values{memRes}
915 Пустое тело функции.
```

<a id="sym-53196"></a>

## dnac::RawPSDMatrix::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 919 · function

```
void dnac::RawPSDMatrix::serialize(Archive & archive)
```

AST · строки 919–926

```
920 Вызывает archive.label("rows")
921 Вызывает archive(rows)
922 Вызывает archive.label("columns")
923 Вызывает archive(columns)
924 Вызывает archive.label("values")
925 Вызывает archive(values)
```

<a id="sym-53197"></a>

## dnac::RawControls::RawControls

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 934 · function

```
dnac::RawControls::RawControls(MemoryResource * memRes)
```

AST · строки 934–938

```
934 Инициализирует — : psdCount{}, conditionals{memRes}, psds{memRes}
937 Пустое тело функции.
```

<a id="sym-53198"></a>

## dnac::RawControls::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 941 · function

```
void dnac::RawControls::serialize(Archive & archive)
```

AST · строки 941–948

```
942 Вызывает archive.label("psdCount")
943 Вызывает archive(psdCount)
944 Вызывает archive.label("conditionals")
945 Вызывает archive(conditionals)
946 Вызывает archive.label("psds")
947 Вызывает archive(psds)
```

<a id="sym-53199"></a>

## dnac::RawJointGroup::RawJointGroup

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 967 · function

```
dnac::RawJointGroup::RawJointGroup(MemoryResource * memRes)
```

AST · строки 967–973

```
967 Инициализирует — : lods{memRes}, inputIndices{memRes}, outputIndices{memRes}, values{memRes}, jointIndices{memRes}
972 Пустое тело функции.
```

<a id="sym-53200"></a>

## dnac::RawJointGroup::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 976 · function

```
void dnac::RawJointGroup::serialize(Archive & archive)
```

AST · строки 976–987

```
977 Вызывает archive.label("lods")
978 Вызывает archive(lods)
979 Вызывает archive.label("inputIndices")
980 Вызывает archive(inputIndices)
981 Вызывает archive.label("outputIndices")
982 Вызывает archive(outputIndices)
983 Вызывает archive.label("values")
984 Вызывает archive(values)
985 Вызывает archive.label("jointIndices")
986 Вызывает archive(jointIndices)
```

<a id="sym-53201"></a>

## dnac::RawJoints::RawJoints

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 995 · function

```
dnac::RawJoints::RawJoints(MemoryResource * memRes)
```

AST · строки 995–999

```
995 Инициализирует — : rowCount{}, colCount{}, jointGroups{memRes}
998 Пустое тело функции.
```

<a id="sym-53202"></a>

## dnac::RawJoints::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1002 · function

```
void dnac::RawJoints::serialize(Archive & archive)
```

AST · строки 1002–1009

```
1003 Вызывает archive.label("rowCount")
1004 Вызывает archive(rowCount)
1005 Вызывает archive.label("colCount")
1006 Вызывает archive(colCount)
1007 Вызывает archive.label("jointGroups")
1008 Вызывает archive(jointGroups)
```

<a id="sym-53203"></a>

## dnac::RawBlendShapeChannels::RawBlendShapeChannels

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1017 · function

```
dnac::RawBlendShapeChannels::RawBlendShapeChannels(MemoryResource * memRes)
```

AST · строки 1017–1021

```
1017 Инициализирует — : lods{memRes}, inputIndices{memRes}, outputIndices{memRes}
1020 Пустое тело функции.
```

<a id="sym-53204"></a>

## dnac::RawBlendShapeChannels::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1024 · function

```
void dnac::RawBlendShapeChannels::serialize(Archive & archive)
```

AST · строки 1024–1031

```
1025 Вызывает archive.label("lods")
1026 Вызывает archive(lods)
1027 Вызывает archive.label("inputIndices")
1028 Вызывает archive(inputIndices)
1029 Вызывает archive.label("outputIndices")
1030 Вызывает archive(outputIndices)
```

<a id="sym-53205"></a>

## dnac::RawAnimatedMaps::RawAnimatedMaps

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1038 · function

```
dnac::RawAnimatedMaps::RawAnimatedMaps(MemoryResource * memRes)
```

AST · строки 1038–1041

```
1038 Инициализирует — : lods{memRes}, conditionals{memRes}
1040 Пустое тело функции.
```

<a id="sym-53206"></a>

## dnac::RawAnimatedMaps::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1044 · function

```
void dnac::RawAnimatedMaps::serialize(Archive & archive)
```

AST · строки 1044–1049

```
1045 Вызывает archive.label("lods")
1046 Вызывает archive(lods)
1047 Вызывает archive.label("conditionals")
1048 Вызывает archive(conditionals)
```

<a id="sym-53207"></a>

## dnac::RawBehavior::RawBehavior

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1058 · function

```
dnac::RawBehavior::RawBehavior(MemoryResource * memRes)
```

AST · строки 1058–1063

```
1058 Инициализирует — : controls{memRes}, joints{memRes}, blendShapeChannels{memRes}, animatedMaps{memRes}
1062 Пустое тело функции.
```

<a id="sym-53208"></a>

## dnac::RawBehavior::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1066 · function

```
void dnac::RawBehavior::serialize(Archive & archive,terse::Version<FileVersion::v21>)
```

AST · строки 1066–1085

```
1067 Объявляет — auto context = static_cast<SerializationContext*>(archive.getUserData());
1068 Объявляет — auto sections = static_cast<SectionLookupTable*>(context->data);
1070 Вызывает archive(terse::proxy(sections->controls))
1071 Вызывает archive.label("controls")
1072 Вызывает archive(controls)
1074 Вызывает archive(terse::proxy(sections->joints))
1075 Вызывает archive.label("joints")
1076 Вызывает archive(joints)
1078 Вызывает archive(terse::proxy(sections->blendShapeChannels))
1079 Вызывает archive.label("blendShapeChannels")
1080 Вызывает archive(blendShapeChannels)
1082 Вызывает archive(terse::proxy(sections->animatedMaps))
1083 Вызывает archive.label("animatedMaps")
1084 Вызывает archive(animatedMaps)
```

<a id="sym-53209"></a>

## dnac::RawBehavior::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1088 · function

```
void dnac::RawBehavior::serialize(Archive & archive,AnyVersion)
```

AST · строки 1088–1097

```
1089 Вызывает archive.label("controls")
1090 Вызывает archive(controls)
1091 Вызывает archive.label("joints")
1092 Вызывает archive(joints)
1093 Вызывает archive.label("blendShapeChannels")
1094 Вызывает archive(blendShapeChannels)
1095 Вызывает archive.label("animatedMaps")
1096 Вызывает archive(animatedMaps)
```

<a id="sym-53210"></a>

## dnac::RawTextureCoordinateVector::RawTextureCoordinateVector

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1104 · function

```
dnac::RawTextureCoordinateVector::RawTextureCoordinateVector(MemoryResource * memRes)
```

AST · строки 1104–1107

```
1104 Инициализирует — : us{memRes}, vs{memRes}
1106 Пустое тело функции.
```

<a id="sym-53211"></a>

## dnac::RawTextureCoordinateVector::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1110 · function

```
void dnac::RawTextureCoordinateVector::serialize(Archive & archive)
```

AST · строки 1110–1115

```
1111 Вызывает archive.label("us")
1112 Вызывает archive(us)
1113 Вызывает archive.label("vs")
1114 Вызывает archive(vs)
```

<a id="sym-53212"></a>

## dnac::RawTextureCoordinateVector::size

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1117 · function

```
std::size_t dnac::RawTextureCoordinateVector::size() const
```

AST · строки 1117–1120

```
1118 Вызывает assert(us.size() == vs.size())
1119 Возвращает us.size()
```

<a id="sym-53213"></a>

## dnac::RawTextureCoordinateVector::clear

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1122 · function

```
void dnac::RawTextureCoordinateVector::clear()
```

AST · строки 1122–1125

```
1123 Вызывает us.clear()
1124 Вызывает vs.clear()
```

<a id="sym-53214"></a>

## dnac::RawVertexLayoutVector::RawVertexLayoutVector

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1133 · function

```
dnac::RawVertexLayoutVector::RawVertexLayoutVector(MemoryResource * memRes)
```

AST · строки 1133–1137

```
1133 Инициализирует — : positions{memRes}, textureCoordinates{memRes}, normals{memRes}
1136 Пустое тело функции.
```

<a id="sym-53215"></a>

## dnac::RawVertexLayoutVector::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1140 · function

```
void dnac::RawVertexLayoutVector::serialize(Archive & archive)
```

AST · строки 1140–1147

```
1141 Вызывает archive.label("positions")
1142 Вызывает archive(positions)
1143 Вызывает archive.label("textureCoordinates")
1144 Вызывает archive(textureCoordinates)
1145 Вызывает archive.label("normals")
1146 Вызывает archive(normals)
```

<a id="sym-53216"></a>

## dnac::RawVertexLayoutVector::size

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1149 · function

```
std::size_t dnac::RawVertexLayoutVector::size() const
```

AST · строки 1149–1152

```
1150 Вызывает assert(positions.size() == textureCoordinates.size() && textureCoordinates.size() == normals.size())
1151 Возвращает positions.size()
```

<a id="sym-53217"></a>

## dnac::RawVertexLayoutVector::clear

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1154 · function

```
void dnac::RawVertexLayoutVector::clear()
```

AST · строки 1154–1158

```
1155 Вызывает positions.clear()
1156 Вызывает textureCoordinates.clear()
1157 Вызывает normals.clear()
```

<a id="sym-53218"></a>

## dnac::RawFace::RawFace

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1164 · function

```
dnac::RawFace::RawFace(MemoryResource * memRes)
```

AST · строки 1164–1166

```
1164 Инициализирует — : layoutIndices{memRes}
1165 Пустое тело функции.
```

<a id="sym-53219"></a>

## dnac::RawFace::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1169 · function

```
void dnac::RawFace::serialize(Archive & archive)
```

AST · строки 1169–1172

```
1170 Вызывает archive.label("layoutIndices")
1171 Вызывает archive(layoutIndices)
```

<a id="sym-53220"></a>

## dnac::RawVertexSkinWeights::RawVertexSkinWeights

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1179 · function

```
dnac::RawVertexSkinWeights::RawVertexSkinWeights(MemoryResource * memRes)
```

AST · строки 1179–1182

```
1179 Инициализирует — : weights{memRes}, jointIndices{memRes}
1181 Пустое тело функции.
```

<a id="sym-53221"></a>

## dnac::RawVertexSkinWeights::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1185 · function

```
void dnac::RawVertexSkinWeights::serialize(Archive & archive)
```

AST · строки 1185–1190

```
1186 Вызывает archive.label("weights")
1187 Вызывает archive(weights)
1188 Вызывает archive.label("jointIndices")
1189 Вызывает archive(jointIndices)
```

<a id="sym-53222"></a>

## dnac::RawBlendShapeTarget::RawBlendShapeTarget

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1198 · function

```
dnac::RawBlendShapeTarget::RawBlendShapeTarget(MemoryResource * memRes)
```

AST · строки 1198–1202

```
1198 Инициализирует — : deltas{memRes}, vertexIndices{memRes}, blendShapeChannelIndex{}
1201 Пустое тело функции.
```

<a id="sym-53223"></a>

## dnac::RawBlendShapeTarget::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1205 · function

```
void dnac::RawBlendShapeTarget::serialize(Archive & archive)
```

AST · строки 1205–1212

```
1206 Вызывает archive.label("deltas")
1207 Вызывает archive(deltas)
1208 Вызывает archive.label("vertexIndices")
1209 Вызывает archive(vertexIndices)
1210 Вызывает archive.label("blendShapeChannelIndex")
1211 Вызывает archive(blendShapeChannelIndex)
```

<a id="sym-53224"></a>

## dnac::RawMesh::RawMesh

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1230 · function

```
dnac::RawMesh::RawMesh(MemoryResource * memRes)
```

AST · строки 1230–1244

```
1230 Инициализирует — : offset{}, size{}, baseMarker{}, positions{memRes}, textureCoordinates{memRes}, normals{memRes}, layouts{memRes}, faces{memRes}, maximumInfluencePerVertex{}, skinWeights{memRes}, blendShapeTargets{memRes}, offsetMarker{offset}, sizeMarker{size, baseMarker}
1243 Пустое тело функции.
```

<a id="sym-53225"></a>

## dnac::RawMesh::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1247 · function

```
void dnac::RawMesh::serialize(Archive & archive)
```

AST · строки 1247–1250

```
1248 Объявляет — auto context = static_cast<SerializationContext*>(archive.getUserData());
1249 Вызывает Dispatch()(archive, *this, context->version, true)
```

<a id="sym-53226"></a>

## dnac::RawMesh::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1253 · function

```
void dnac::RawMesh::serialize(Archive & archive,terse::Version<FileVersion::v21>)
```

AST · строки 1253–1276

```
1255 Вызывает archive.label("offset")
1256 Вызывает archive(offset)
1258 Вызывает archive.label("positions")
1259 Вызывает archive(positions)
1260 Вызывает archive.label("textureCoordinates")
1261 Вызывает archive(textureCoordinates)
1262 Вызывает archive.label("normals")
1263 Вызывает archive(normals)
1264 Вызывает archive.label("layouts")
1265 Вызывает archive(layouts)
1266 Вызывает archive.label("faces")
1267 Вызывает archive(faces)
1268 Вызывает archive.label("maximumInfluencePerVertex")
1269 Вызывает archive(maximumInfluencePerVertex)
1270 Вызывает archive.label("skinWeights")
1271 Вызывает archive(skinWeights)
1272 Вызывает archive.label("blendShapeTargets")
1273 Вызывает archive(blendShapeTargets)
1275 Вызывает archive(offsetMarker)
```

<a id="sym-53227"></a>

## dnac::RawMesh::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1279 · function

```
void dnac::RawMesh::serialize(Archive & archive,AnyVersion)
```

AST · строки 1279–1305

```
1282 Вызывает archive.label("size")
1283 Вызывает archive(size)
1284 Вызывает archive(baseMarker)
1286 Вызывает archive.label("positions")
1287 Вызывает archive(positions)
1288 Вызывает archive.label("textureCoordinates")
1289 Вызывает archive(textureCoordinates)
1290 Вызывает archive.label("normals")
1291 Вызывает archive(normals)
1292 Вызывает archive.label("layouts")
1293 Вызывает archive(layouts)
1294 Вызывает archive.label("faces")
1295 Вызывает archive(faces)
1296 Вызывает archive.label("maximumInfluencePerVertex")
1297 Вызывает archive(maximumInfluencePerVertex)
1298 Вызывает archive.label("skinWeights")
1299 Вызывает archive(skinWeights)
1300 Вызывает archive.label("blendShapeTargets")
1301 Вызывает archive(blendShapeTargets)
1304 Вызывает archive(sizeMarker)
```

<a id="sym-53228"></a>

## dnac::RawGeometry::RawGeometry

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1311 · function

```
dnac::RawGeometry::RawGeometry(MemoryResource * memRes)
```

AST · строки 1311–1313

```
1311 Инициализирует — : meshes{memRes}
1312 Пустое тело функции.
```

<a id="sym-53229"></a>

## dnac::RawGeometry::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1316 · function

```
void dnac::RawGeometry::serialize(Archive & archive)
```

AST · строки 1316–1319

```
1317 Вызывает archive.label("meshes")
1318 Вызывает archive(meshes)
```

<a id="sym-53230"></a>

## dnac::RawActivationFunction::RawActivationFunction

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1326 · function

```
dnac::RawActivationFunction::RawActivationFunction(MemoryResource * memRes)
```

AST · строки 1326–1329

```
1326 Инициализирует — : functionId{}, parameters{memRes}
1328 Пустое тело функции.
```

<a id="sym-53231"></a>

## dnac::RawActivationFunction::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1332 · function

```
void dnac::RawActivationFunction::serialize(Archive & archive)
```

AST · строки 1332–1337

```
1333 Вызывает archive.label("functionId")
1334 Вызывает archive(functionId)
1335 Вызывает archive.label("parameters")
1336 Вызывает archive(parameters)
```

<a id="sym-53232"></a>

## dnac::RawNeuralNetworkLayer::RawNeuralNetworkLayer

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1345 · function

```
dnac::RawNeuralNetworkLayer::RawNeuralNetworkLayer(MemoryResource * memRes)
```

AST · строки 1345–1349

```
1345 Инициализирует — : biases{memRes}, weights{memRes}, activationFunction{memRes}
1348 Пустое тело функции.
```

<a id="sym-53233"></a>

## dnac::RawNeuralNetworkLayer::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1352 · function

```
void dnac::RawNeuralNetworkLayer::serialize(Archive & archive)
```

AST · строки 1352–1359

```
1353 Вызывает archive.label("biases")
1354 Вызывает archive(biases)
1355 Вызывает archive.label("weights")
1356 Вызывает archive(weights)
1357 Вызывает archive.label("activationFunction")
1358 Вызывает archive(activationFunction)
```

<a id="sym-53234"></a>

## dnac::RawNeuralNetwork::RawNeuralNetwork

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1370 · function

```
dnac::RawNeuralNetwork::RawNeuralNetwork(MemoryResource * memRes)
```

AST · строки 1370–1377

```
1370 Инициализирует — : size{}, baseMarker{}, outputIndices{memRes}, inputIndices{memRes}, layers{memRes}, sizeMarker{size, baseMarker}
1376 Пустое тело функции.
```

<a id="sym-53235"></a>

## dnac::RawNeuralNetwork::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1380 · function

```
void dnac::RawNeuralNetwork::serialize(Archive & archive)
```

AST · строки 1380–1391

```
1381 Вызывает archive.label("size")
1382 Вызывает archive(size)
1383 Вызывает archive(baseMarker)
1384 Вызывает archive.label("outputIndices")
1385 Вызывает archive(outputIndices)
1386 Вызывает archive.label("inputIndices")
1387 Вызывает archive(inputIndices)
1388 Вызывает archive.label("layers")
1389 Вызывает archive(layers)
1390 Вызывает archive(sizeMarker)
```

<a id="sym-53236"></a>

## dnac::RawMeshRegionMembership::RawMeshRegionMembership

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1398 · function

```
dnac::RawMeshRegionMembership::RawMeshRegionMembership(MemoryResource * memRes)
```

AST · строки 1398–1401

```
1398 Инициализирует — : regionNames{memRes}, indices{memRes}
1400 Пустое тело функции.
```

<a id="sym-53237"></a>

## dnac::RawMeshRegionMembership::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1404 · function

```
void dnac::RawMeshRegionMembership::serialize(Archive & archive)
```

AST · строки 1404–1409

```
1405 Вызывает archive.label("regionNames")
1406 Вызывает archive(regionNames)
1407 Вызывает archive.label("indices")
1408 Вызывает archive(indices)
```

<a id="sym-53238"></a>

## dnac::RawMachineLearnedBehavior::RawMachineLearnedBehavior

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1418 · function

```
dnac::RawMachineLearnedBehavior::RawMachineLearnedBehavior(MemoryResource * memRes)
```

AST · строки 1418–1423

```
1418 Инициализирует — : mlControlNames{memRes}, lodNeuralNetworkMapping{memRes}, neuralNetworkToMeshRegion{memRes}, neuralNetworks{memRes}
1422 Пустое тело функции.
```

<a id="sym-53239"></a>

## dnac::RawMachineLearnedBehavior::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1426 · function

```
void dnac::RawMachineLearnedBehavior::serialize(Archive & archive)
```

AST · строки 1426–1435

```
1427 Вызывает archive.label("mlControlNames")
1428 Вызывает archive(mlControlNames)
1429 Вызывает archive.label("lodNeuralNetworkMapping")
1430 Вызывает archive(lodNeuralNetworkMapping)
1431 Вызывает archive.label("neuralNetworkToMeshRegion")
1432 Вызывает archive(neuralNetworkToMeshRegion)
1433 Вызывает archive.label("neuralNetworks")
1434 Вызывает archive(neuralNetworks)
```

<a id="sym-53240"></a>

## dnac::RawRBFPose::RawRBFPose

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1442 · function

```
dnac::RawRBFPose::RawRBFPose(MemoryResource * memRes)
```

AST · строки 1442–1445

```
1442 Инициализирует — : name{memRes}, scale{1.0f}
1444 Пустое тело функции.
```

<a id="sym-53241"></a>

## dnac::RawRBFPose::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1448 · function

```
void dnac::RawRBFPose::serialize(Archive & archive)
```

AST · строки 1448–1453

```
1449 Вызывает archive.label("name")
1450 Вызывает archive(name)
1451 Вызывает archive.label("scale")
1452 Вызывает archive(scale)
```

<a id="sym-53242"></a>

## dnac::RawRBFPoseExt::RawRBFPoseExt

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1461 · function

```
dnac::RawRBFPoseExt::RawRBFPoseExt(MemoryResource * memRes)
```

AST · строки 1461–1465

```
1461 Инициализирует — : inputControlIndices{memRes}, outputControlIndices{memRes}, outputControlWeights{memRes}
1464 Пустое тело функции.
```

<a id="sym-53243"></a>

## dnac::RawRBFPoseExt::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1468 · function

```
void dnac::RawRBFPoseExt::serialize(Archive & archive)
```

AST · строки 1468–1475

```
1469 Вызывает archive.label("inputControlIndices")
1470 Вызывает archive(inputControlIndices)
1471 Вызывает archive.label("outputControlIndices")
1472 Вызывает archive(outputControlIndices)
1473 Вызывает archive.label("outputControlWeights")
1474 Вызывает archive(outputControlWeights)
```

<a id="sym-53244"></a>

## dnac::RawRBFSolver::RawRBFSolver

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1495 · function

```
dnac::RawRBFSolver::RawRBFSolver(MemoryResource * memRes)
```

AST · строки 1495–1511

```
1495 Инициализирует — : size{}, baseMarker{}, name{memRes}, rawControlIndices{memRes}, poseIndices{memRes}, rawControlValues{memRes}, radius{}, weightThreshold{}, solverType{}, automaticRadius{}, distanceMethod{}, normalizeMethod{}, functionType{}, twistAxis{}, sizeMarker{size, baseMarker}
1510 Пустое тело функции.
```

<a id="sym-53245"></a>

## dnac::RawRBFSolver::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1514 · function

```
void dnac::RawRBFSolver::serialize(Archive & archive)
```

AST · строки 1514–1543

```
1515 Вызывает archive.label("size")
1516 Вызывает archive(size)
1517 Вызывает archive(baseMarker)
1518 Вызывает archive.label("name")
1519 Вызывает archive(name)
1520 Вызывает archive.label("rawControlIndices")
1521 Вызывает archive(rawControlIndices)
1522 Вызывает archive.label("poseIndices")
1523 Вызывает archive(poseIndices)
1524 Вызывает archive.label("rawControlValues")
1525 Вызывает archive(rawControlValues)
1526 Вызывает archive.label("radius")
1527 Вызывает archive(radius)
1528 Вызывает archive.label("weightThreshold")
1529 Вызывает archive(weightThreshold)
1530 Вызывает archive.label("solverType")
1531 Вызывает archive(solverType)
1532 Вызывает archive.label("automaticRadius")
1533 Вызывает archive(automaticRadius)
1534 Вызывает archive.label("distanceMethod")
1535 Вызывает archive(distanceMethod)
1536 Вызывает archive.label("normalizeMethod")
1537 Вызывает archive(normalizeMethod)
1538 Вызывает archive.label("functionType")
1539 Вызывает archive(functionType)
1540 Вызывает archive.label("twistAxis")
1541 Вызывает archive(twistAxis)
1542 Вызывает archive(sizeMarker)
```

<a id="sym-53246"></a>

## dnac::RawRBFBehavior::RawRBFBehavior

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1551 · function

```
dnac::RawRBFBehavior::RawRBFBehavior(MemoryResource * memRes)
```

AST · строки 1551–1555

```
1551 Инициализирует — : lodSolverMapping{memRes}, solvers{memRes}, poses{memRes}
1554 Пустое тело функции.
```

<a id="sym-53247"></a>

## dnac::RawRBFBehavior::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1558 · function

```
void dnac::RawRBFBehavior::serialize(Archive & archive)
```

AST · строки 1558–1565

```
1559 Вызывает archive.label("lodSolverMapping")
1560 Вызывает archive(lodSolverMapping)
1561 Вызывает archive.label("solvers")
1562 Вызывает archive(solvers)
1563 Вызывает archive.label("poses")
1564 Вызывает archive(poses)
```

<a id="sym-53248"></a>

## dnac::RawRBFBehaviorExt::RawRBFBehaviorExt

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1572 · function

```
dnac::RawRBFBehaviorExt::RawRBFBehaviorExt(MemoryResource * memRes)
```

AST · строки 1572–1575

```
1572 Инициализирует — : poseControlNames{memRes}, poses{memRes}
1574 Пустое тело функции.
```

<a id="sym-53249"></a>

## dnac::RawRBFBehaviorExt::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1578 · function

```
void dnac::RawRBFBehaviorExt::serialize(Archive & archive)
```

AST · строки 1578–1583

```
1579 Вызывает archive.label("poseControlNames")
1580 Вызывает archive(poseControlNames)
1581 Вызывает archive.label("poses")
1582 Вызывает archive(poses)
```

<a id="sym-53250"></a>

## dnac::RawJointRepresentation::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1592 · function

```
void dnac::RawJointRepresentation::serialize(Archive & archive)
```

AST · строки 1592–1599

```
1593 Вызывает archive.label("translation")
1594 Вызывает archive(translation)
1595 Вызывает archive.label("rotation")
1596 Вызывает archive(rotation)
1597 Вызывает archive.label("scale")
1598 Вызывает archive(scale)
```

<a id="sym-53251"></a>

## dnac::RawJointBehaviorMetadata::RawJointBehaviorMetadata

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1605 · function

```
dnac::RawJointBehaviorMetadata::RawJointBehaviorMetadata(MemoryResource * memRes)
```

AST · строки 1605–1607

```
1605 Инициализирует — : jointRepresentations{memRes}
1606 Пустое тело функции.
```

<a id="sym-53252"></a>

## dnac::RawJointBehaviorMetadata::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1610 · function

```
void dnac::RawJointBehaviorMetadata::serialize(Archive & archive)
```

AST · строки 1610–1613

```
1611 Вызывает archive.label("jointRepresentations")
1612 Вызывает archive(jointRepresentations)
```

<a id="sym-53253"></a>

## dnac::RawTwist::RawTwist

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1622 · function

```
dnac::RawTwist::RawTwist(MemoryResource * memRes)
```

AST · строки 1622–1627

```
1622 Инициализирует — : twistBlendWeights{memRes}, twistOutputJointIndices{memRes}, twistInputControlIndices{memRes}, twistAxis{}
1626 Пустое тело функции.
```

<a id="sym-53254"></a>

## dnac::RawTwist::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1630 · function

```
void dnac::RawTwist::serialize(Archive & archive)
```

AST · строки 1630–1639

```
1631 Вызывает archive.label("twistBlendWeights")
1632 Вызывает archive(twistBlendWeights)
1633 Вызывает archive.label("twistOutputJointIndices")
1634 Вызывает archive(twistOutputJointIndices)
1635 Вызывает archive.label("twistInputControlIndices")
1636 Вызывает archive(twistInputControlIndices)
1637 Вызывает archive.label("twistAxis")
1638 Вызывает archive(twistAxis)
```

<a id="sym-53255"></a>

## dnac::RawSwing::RawSwing

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1648 · function

```
dnac::RawSwing::RawSwing(MemoryResource * memRes)
```

AST · строки 1648–1653

```
1648 Инициализирует — : swingBlendWeights{memRes}, swingOutputJointIndices{memRes}, swingInputControlIndices{memRes}, twistAxis{}
1652 Пустое тело функции.
```

<a id="sym-53256"></a>

## dnac::RawSwing::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1656 · function

```
void dnac::RawSwing::serialize(Archive & archive)
```

AST · строки 1656–1665

```
1657 Вызывает archive.label("swingBlendWeights")
1658 Вызывает archive(swingBlendWeights)
1659 Вызывает archive.label("swingOutputJointIndices")
1660 Вызывает archive(swingOutputJointIndices)
1661 Вызывает archive.label("swingInputControlIndices")
1662 Вызывает archive(swingInputControlIndices)
1663 Вызывает archive.label("twistAxis")
1664 Вызывает archive(twistAxis)
```

<a id="sym-53257"></a>

## dnac::RawTwistSwingBehavior::RawTwistSwingBehavior

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1672 · function

```
dnac::RawTwistSwingBehavior::RawTwistSwingBehavior(MemoryResource * memRes)
```

AST · строки 1672–1675

```
1672 Инициализирует — : twists{memRes}, swings{memRes}
1674 Пустое тело функции.
```

<a id="sym-53258"></a>

## dnac::RawTwistSwingBehavior::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1678 · function

```
void dnac::RawTwistSwingBehavior::serialize(Archive & archive)
```

AST · строки 1678–1683

```
1679 Вызывает archive.label("twists")
1680 Вызывает archive(twists)
1681 Вызывает archive.label("swings")
1682 Вызывает archive(swings)
```

<a id="sym-53259"></a>

## dnac::RawMLOperation::RawMLOperation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1692 · function

```
dnac::RawMLOperation::RawMLOperation(MemoryResource * memRes)
```

AST · строки 1692–1697

```
1692 Инициализирует — : parameters{memRes}, mlOperationSetDependencyIndices{memRes}, mlOperationDependencyIndices{memRes}, operationType{}
1696 Пустое тело функции.
```

<a id="sym-53260"></a>

## dnac::RawMLOperation::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1700 · function

```
void dnac::RawMLOperation::serialize(Archive & archive)
```

AST · строки 1700–1709

```
1701 Вызывает archive.label("parameters")
1702 Вызывает archive(parameters)
1703 Вызывает archive.label("mlOperationSetDependencyIndices")
1704 Вызывает archive(mlOperationSetDependencyIndices)
1705 Вызывает archive.label("mlOperationDependencyIndices")
1706 Вызывает archive(mlOperationDependencyIndices)
1707 Вызывает archive.label("operationType")
1708 Вызывает archive(operationType)
```

<a id="sym-53261"></a>

## dnac::RawMachineLearnedBehaviorTypeData::RawMachineLearnedBehaviorTypeData

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1716 · function

```
dnac::RawMachineLearnedBehaviorTypeData::RawMachineLearnedBehaviorTypeData(MemoryResource * memRes)
```

AST · строки 1716–1719

```
1716 Инициализирует — : lodMLOperationMappings{memRes}, operations{memRes}
1718 Пустое тело функции.
```

<a id="sym-53262"></a>

## dnac::RawMachineLearnedBehaviorTypeData::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1722 · function

```
void dnac::RawMachineLearnedBehaviorTypeData::serialize(Archive & archive)
```

AST · строки 1722–1727

```
1723 Вызывает archive.label("lodMLOperationMappings")
1724 Вызывает archive(lodMLOperationMappings)
1725 Вызывает archive.label("operations")
1726 Вызывает archive(operations)
```

<a id="sym-53263"></a>

## dnac::RawMachineLearnedBehaviorJoints::RawMachineLearnedBehaviorJoints

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1736 · function

```
dnac::RawMachineLearnedBehaviorJoints::RawMachineLearnedBehaviorJoints(MemoryResource * memRes)
```

AST · строки 1736–1741

```
1736 Инициализирует — : parameterKeys{memRes}, parameterValues{memRes}, inputIndices{memRes}, outputIndices{memRes}
1740 Пустое тело функции.
```

<a id="sym-53264"></a>

## dnac::RawMachineLearnedBehaviorJoints::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1744 · function

```
void dnac::RawMachineLearnedBehaviorJoints::serialize(Archive & archive)
```

AST · строки 1744–1753

```
1745 Вызывает archive.label("parameterKeys")
1746 Вызывает archive(parameterKeys)
1747 Вызывает archive.label("parameterValues")
1748 Вызывает archive(parameterValues)
1749 Вызывает archive.label("inputIndices")
1750 Вызывает archive(inputIndices)
1751 Вызывает archive.label("outputIndices")
1752 Вызывает archive(outputIndices)
```

<a id="sym-53265"></a>

## dnac::RawMachineLearnedBehaviorExt::RawMachineLearnedBehaviorExt

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1760 · function

```
dnac::RawMachineLearnedBehaviorExt::RawMachineLearnedBehaviorExt(MemoryResource * memRes)
```

AST · строки 1760–1763

```
1760 Инициализирует — : mlbTypeData{memRes}, mlbJoints{memRes}
1762 Пустое тело функции.
```

<a id="sym-53266"></a>

## dnac::RawMachineLearnedBehaviorExt::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1766 · function

```
void dnac::RawMachineLearnedBehaviorExt::serialize(Archive & archive)
```

AST · строки 1766–1771

```
1767 Вызывает archive.label("mlbTypeData")
1768 Вызывает archive(mlbTypeData)
1769 Вызывает archive.label("mlbJoints")
1770 Вызывает archive(mlbJoints)
```

<a id="sym-53267"></a>

## dnac::DNA::DNA

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1804 · function

```
dnac::DNA::DNA(UnknownLayerPolicy unknownPolicy,UpgradeFormatPolicy upgradePolicy,MemoryResource * memRes_)
```

AST · строки 1804–1832

```
1804 Инициализирует — : memRes{memRes_}, indexTable{memRes_}, descriptor{memRes}, definition{memRes}, behavior{memRes}, geometry{memRes}, machineLearnedBehavior{memRes}, rbfBehavior{memRes}, rbfBehaviorExt{memRes}, jointBehaviorMetadata{memRes}, twistSwingBehavior{memRes}, machineLearnedBehaviorExt{memRes}, descriptorExt{memRes}, layers{unknownPolicy, upgradePolicy, memRes, &descriptor, &definition, &behavior, &geometry, &machineLearnedBehavior, &rbfBehavior, &rbfBehaviorExt, &jointBehaviorMetadata, &twistSwingBehavior, &machineLearnedBehaviorExt, &descriptorExt}
1831 Пустое тело функции.
```

<a id="sym-53268"></a>

## dnac::DNA::DNA

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1834 · function

```
dnac::DNA::DNA(MemoryResource * memRes_)
```

AST · строки 1834–1836

```
1834 Инициализирует — : DNA{UnknownLayerPolicy::Preserve, UpgradeFormatPolicy::Allowed, memRes_}
1835 Пустое тело функции.
```

<a id="sym-53269"></a>

## dnac::DNA::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1839 · function

```
void dnac::DNA::serialize(Archive & archive)
```

AST · строки 1839–1854

```
1840 Вызывает archive.label("signature")
1841 Вызывает archive(signature)
1842 Вызывает archive.label("version")
1843 Вызывает archive(version)
1845 Если (!signature.matches())
1846   Завершает вызов без значения
1849 Объявляет — SerializationContext context{version, nullptr};
1850 Объявляет — auto oldUserData = archive.getUserData();
1851 Вызывает archive.setUserData(&context)
1852 Вызывает Dispatch()(archive, *this, version, true)
1853 Вызывает archive.setUserData(oldUserData)
```

<a id="sym-53270"></a>

## dnac::DNA::serialize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1857 · function

```
void dnac::DNA::serialize(Archive & archive,terse::Version<FileVersion::v21> v21)
```

AST · строки 1857–1883

```
1858 Объявляет — auto context = static_cast<SerializationContext*>(archive.getUserData());
1860 Объявляет — SectionLookupTable sections;
1861 Записывает в context->data значение &sections
1863 Вызывает archive.label("sections")
1864 Вызывает archive(sections)
1866 Вызывает archive.label("descriptor")
1867 Вызывает archive(terse::proxy(sections.descriptor))
1868 Вызывает archive(terse::versioned(static_cast<RawDescriptor&>(descriptor), v21))
1869 Вызывает archive.label("definition")
1870 Вызывает archive(terse::proxy(sections.definition))
1871 Вызывает archive(terse::versioned(static_cast<RawDefinition&>(definition), v21))
1872 Вызывает archive.label("behavior")
1873 Вызывает archive(terse::proxy(sections.behavior))
1874 Вызывает archive(terse::versioned(static_cast<RawBehavior&>(behavior), v21))
1875 Вызывает archive.label("geometry")
1876 Вызывает archive(terse::proxy(sections.geometry))
1877 Вызывает archive(terse::versioned(static_cast<RawGeometry&>(geometry), v21))
1879 Объявляет — Signature<3> eof{{'A', 'N', 'D'}};
1880 Вызывает archive(eof)
1882 Записывает в context->data значение nullptr
```

<a id="sym-53271"></a>

## dnac::DNA::load

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1886 · function

```
IfHigher<AnyVersion,FileVersion::v21> dnac::DNA::load(Archive & archive,AnyVersion)
```

AST · строки 1886–1909

```
1887 Объявляет — auto context = static_cast<SerializationContext*>(archive.getUserData());
1889 Вызывает archive.label("index")
1890 Вызывает archive(indexTable)
1892 Объявляет — std::size_t indexCount = indexTable.entries.size();
1893 Цикл — for (std::size_t i = {}; i < indexCount;)
1894   Объявляет — auto& index = indexTable.entries[i];
1895   Записывает в context->data значение &index
1896   Вызывает archive(terse::transparent(layers))
1898   Если (context->data == nullptr)
1899     Вызывает indexTable.destroy(index.id, index.version)
1900     Операция — --indexCount
1901   Иначе
1902     Операция — ++i
1906 Записывает в context->data значение nullptr
1908 Вызывает postLoadActions()
```

<a id="sym-53272"></a>

## dnac::DNA::save

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1912 · function

```
IfHigher<AnyVersion,FileVersion::v21> dnac::DNA::save(Archive & archive,AnyVersion)
```

AST · строки 1912–1925

```
1913 Объявляет — auto context = static_cast<SerializationContext*>(archive.getUserData());
1916 Вызывает layers.updateIndexTable(indexTable, context->version)
1918 Вызывает archive.label("index")
1919 Вызывает archive(indexTable)
1921 Перебор — for (auto& index : indexTable.entries)
1922   Записывает в context->data значение &index
1923   Вызывает archive(terse::transparent(layers))
```

<a id="sym-53273"></a>

## dnac::DNA::postLoadActions

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1927 · function

```
void dnac::DNA::postLoadActions()
```

AST · строки 1927–1941

```
1928 Если (rbfBehaviorExt.poses.empty() && !rbfBehavior.poses.empty())
1929   Вызывает rbfBehaviorExt.poses.resize(rbfBehavior.poses.size(), RawRBFPoseExt{memRes})
1930   Вызывает rbfBehaviorExt.poseControlNames.resize(rbfBehavior.poses.size())
1931   Объявляет — const auto controlOffset = (definition.rawControlNames.size() + behavior.controls.psdCount + machineLearnedBehavior.mlControlNames.size());
1933   Цикл — for (std::size_t pi = {}; pi < rbfBehaviorExt.poses.size(); ++pi)
1934     Записывает в rbfBehaviorExt.poseControlNames[pi] значение rbfBehavior.poses[pi].name
1935     Вызывает rbfBehaviorExt.poses[pi].outputControlIndices.resize(1ul)
1936     Вызывает rbfBehaviorExt.poses[pi].outputControlWeights.resize(1ul)
1937     Записывает в rbfBehaviorExt.poses[pi].outputControlIndices[0] значение static_cast<std::uint16_t>(controlOffset + pi)
1938     Записывает в rbfBehaviorExt.poses[pi].outputControlWeights[0] значение 1.0f
```

<a id="sym-53274"></a>

## dnac::DNA::unloadDefinition

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1943 · function

```
void dnac::DNA::unloadDefinition()
```

AST · строки 1943–1945

```
1944 Записывает в static_cast<RawDefinition&>(definition) значение RawDefinition{memRes}
```

<a id="sym-53275"></a>

## dnac::DNA::unloadBehavior

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1947 · function

```
void dnac::DNA::unloadBehavior()
```

AST · строки 1947–1949

```
1948 Записывает в static_cast<RawBehavior&>(behavior) значение RawBehavior{memRes}
```

<a id="sym-53276"></a>

## dnac::DNA::unloadGeometry

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1951 · function

```
void dnac::DNA::unloadGeometry()
```

AST · строки 1951–1953

```
1952 Записывает в static_cast<RawGeometry&>(geometry) значение RawGeometry{memRes}
```

<a id="sym-53277"></a>

## dnac::DNA::unloadMachineLearnedBehavior

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1955 · function

```
void dnac::DNA::unloadMachineLearnedBehavior()
```

AST · строки 1955–1958

```
1956 Записывает в static_cast<RawMachineLearnedBehavior&>(machineLearnedBehavior) значение RawMachineLearnedBehavior{memRes}
1957 Записывает в static_cast<RawMachineLearnedBehaviorExt&>(machineLearnedBehaviorExt) значение RawMachineLearnedBehaviorExt{memRes}
```

<a id="sym-53278"></a>

## dnac::DNA::unloadRBFBehavior

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1960 · function

```
void dnac::DNA::unloadRBFBehavior()
```

AST · строки 1960–1963

```
1961 Записывает в static_cast<RawRBFBehavior&>(rbfBehavior) значение RawRBFBehavior{memRes}
1962 Записывает в static_cast<RawRBFBehaviorExt&>(rbfBehaviorExt) значение RawRBFBehaviorExt{memRes}
```

<a id="sym-53279"></a>

## dnac::DNA::unloadJointBehaviorMetadata

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1965 · function

```
void dnac::DNA::unloadJointBehaviorMetadata()
```

AST · строки 1965–1967

```
1966 Записывает в static_cast<RawJointBehaviorMetadata&>(jointBehaviorMetadata) значение RawJointBehaviorMetadata{memRes}
```

<a id="sym-53280"></a>

## dnac::DNA::unloadTwistSwingBehavior

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNA.h, строка 1969 · function

```
void dnac::DNA::unloadTwistSwingBehavior()
```

AST · строки 1969–1971

```
1970 Записывает в static_cast<RawTwistSwingBehavior&>(twistSwingBehavior) значение RawTwistSwingBehavior{memRes}
```

<a id="sym-53281"></a>

## dnac::DNACalibDNAReader::~DNACalibDNAReader

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 20 · prototype

```
dnac::DNACalibDNAReader::~DNACalibDNAReader()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-53282"></a>

## dnac::DNACalibDNAReaderImpl::~DNACalibDNAReaderImpl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 22 · prototype

```
dnac::DNACalibDNAReaderImpl::~DNACalibDNAReaderImpl()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-53283"></a>

## dnac::DNACalibDNAReader::create

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 24 · function

```
DNACalibDNAReader * dnac::DNACalibDNAReader::create(MemoryResource * memRes)
```

AST · строки 24–27

```
25 Объявляет — PolyAllocator<DNACalibDNAReaderImpl> alloc{memRes};
26 Возвращает alloc.newObject(memRes)
```

<a id="sym-53284"></a>

## dnac::DNACalibDNAReader::create

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 29 · function

```
DNACalibDNAReader * dnac::DNACalibDNAReader::create(const dna::Reader * reader,MemoryResource * memRes)
```

AST · строки 29–33

```
30 Объявляет — auto instance = static_cast<DNACalibDNAReaderImpl*>(create(memRes));
31 Вызывает instance->setFrom(reader, dna::DataLayer::All, dna::UnknownLayerPolicy::Preserve, memRes)
32 Возвращает instance
```

<a id="sym-53285"></a>

## dnac::DNACalibDNAReader::destroy

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 35 · function

```
void dnac::DNACalibDNAReader::destroy(DNACalibDNAReader * instance)
```

AST · строки 35–40

```
37 Объявляет — auto ptr = static_cast<DNACalibDNAReaderImpl*>(instance);
38 Объявляет — PolyAllocator<DNACalibDNAReaderImpl> alloc{ptr->getMemoryResource()};
39 Вызывает alloc.deleteObject(ptr)
```

<a id="sym-53286"></a>

## dnac::DNACalibDNAReaderImpl::DNACalibDNAReaderImpl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 42 · function

```
dnac::DNACalibDNAReaderImpl::DNACalibDNAReaderImpl(MemoryResource * memRes_)
```

AST · строки 42–46

```
42 Инициализирует — : BaseImpl{memRes_}, ReaderImpl{memRes_}, WriterImpl{memRes_}
45 Пустое тело функции.
```

<a id="sym-53287"></a>

## dnac::DNACalibDNAReaderImpl::setNeutralJointTranslations

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 48 · function

```
void dnac::DNACalibDNAReaderImpl::setNeutralJointTranslations(ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs)
```

AST · строки 48–54

```
51 Вызывает dna.definition.neutralJointTranslations.xs.assign(xs.begin(), xs.end())
52 Вызывает dna.definition.neutralJointTranslations.ys.assign(ys.begin(), ys.end())
53 Вызывает dna.definition.neutralJointTranslations.zs.assign(zs.begin(), zs.end())
```

<a id="sym-53288"></a>

## dnac::DNACalibDNAReaderImpl::setNeutralJointTranslations

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 56 · function

```
void dnac::DNACalibDNAReaderImpl::setNeutralJointTranslations(RawVector3Vector && translations)
```

AST · строки 56–58

```
57 Записывает в dna.definition.neutralJointTranslations значение std::move(translations)
```

<a id="sym-53289"></a>

## dnac::DNACalibDNAReaderImpl::setNeutralJointTranslation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 60 · function

```
void dnac::DNACalibDNAReaderImpl::setNeutralJointTranslation(std::uint16_t index,const Vector3 & translation)
```

AST · строки 60–69

```
61 Если (index >= dna.definition.neutralJointTranslations.size())
62   Вызывает dna.definition.neutralJointTranslations.xs.resize(index + 1ul, 0.0f)
63   Вызывает dna.definition.neutralJointTranslations.ys.resize(index + 1ul, 0.0f)
64   Вызывает dna.definition.neutralJointTranslations.zs.resize(index + 1ul, 0.0f)
66 Записывает в dna.definition.neutralJointTranslations.xs[index] значение translation.x
67 Записывает в dna.definition.neutralJointTranslations.ys[index] значение translation.y
68 Записывает в dna.definition.neutralJointTranslations.zs[index] значение translation.z
```

<a id="sym-53290"></a>

## dnac::DNACalibDNAReaderImpl::setNeutralJointRotations

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 71 · function

```
void dnac::DNACalibDNAReaderImpl::setNeutralJointRotations(ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs)
```

AST · строки 71–77

```
74 Вызывает dna.definition.neutralJointRotations.xs.assign(xs.begin(), xs.end())
75 Вызывает dna.definition.neutralJointRotations.ys.assign(ys.begin(), ys.end())
76 Вызывает dna.definition.neutralJointRotations.zs.assign(zs.begin(), zs.end())
```

<a id="sym-53291"></a>

## dnac::DNACalibDNAReaderImpl::setNeutralJointRotations

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 79 · function

```
void dnac::DNACalibDNAReaderImpl::setNeutralJointRotations(RawVector3Vector && rotations)
```

AST · строки 79–81

```
80 Записывает в dna.definition.neutralJointRotations значение std::move(rotations)
```

<a id="sym-53292"></a>

## dnac::DNACalibDNAReaderImpl::setNeutralJointRotation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 83 · function

```
void dnac::DNACalibDNAReaderImpl::setNeutralJointRotation(std::uint16_t index,const Vector3 & rotation)
```

AST · строки 83–92

```
84 Если (index >= dna.definition.neutralJointTranslations.size())
85   Вызывает dna.definition.neutralJointRotations.xs.resize(index + 1ul, 0.0f)
86   Вызывает dna.definition.neutralJointRotations.ys.resize(index + 1ul, 0.0f)
87   Вызывает dna.definition.neutralJointRotations.zs.resize(index + 1ul, 0.0f)
89 Записывает в dna.definition.neutralJointRotations.xs[index] значение rotation.x
90 Записывает в dna.definition.neutralJointRotations.ys[index] значение rotation.y
91 Записывает в dna.definition.neutralJointRotations.zs[index] значение rotation.z
```

<a id="sym-53293"></a>

## dnac::DNACalibDNAReaderImpl::setJointGroupValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 94 · function

```
void dnac::DNACalibDNAReaderImpl::setJointGroupValues(std::uint16_t jointGroupIndex,AlignedDynArray<float> && values)
```

AST · строки 94–97

```
95 Вызывает ensureHasSize(dna.behavior.joints.jointGroups, jointGroupIndex + 1ul)
96 Записывает в dna.behavior.joints.jointGroups[jointGroupIndex].values значение std::move(values)
```

<a id="sym-53294"></a>

## dnac::DNACalibDNAReaderImpl::setVertexPositions

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 99 · function

```
void dnac::DNACalibDNAReaderImpl::setVertexPositions(std::uint16_t meshIndex,ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs)
```

AST · строки 99–107

```
103 Вызывает ensureHasSize(dna.geometry.meshes, meshIndex + 1ul)
104 Вызывает dna.geometry.meshes[meshIndex].positions.xs.assign(xs.begin(), xs.end())
105 Вызывает dna.geometry.meshes[meshIndex].positions.ys.assign(ys.begin(), ys.end())
106 Вызывает dna.geometry.meshes[meshIndex].positions.zs.assign(zs.begin(), zs.end())
```

<a id="sym-53295"></a>

## dnac::DNACalibDNAReaderImpl::setVertexPositions

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 109 · function

```
void dnac::DNACalibDNAReaderImpl::setVertexPositions(std::uint16_t meshIndex,RawVector3Vector && positions)
```

AST · строки 109–112

```
110 Вызывает ensureHasSize(dna.geometry.meshes, meshIndex + 1ul)
111 Записывает в dna.geometry.meshes[meshIndex].positions значение std::move(positions)
```

<a id="sym-53296"></a>

## dnac::DNACalibDNAReaderImpl::setBlendShapeTargetDeltas

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 114 · function

```
void dnac::DNACalibDNAReaderImpl::setBlendShapeTargetDeltas(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs)
```

AST · строки 114–124

```
119 Вызывает ensureHasSize(dna.geometry.meshes, meshIndex + 1ul)
120 Вызывает ensureHasSize(dna.geometry.meshes[meshIndex].blendShapeTargets, blendShapeTargetIndex + 1ul)
121 Вызывает dna.geometry.meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].deltas.xs.assign(xs.begin(), xs.end())
122 Вызывает dna.geometry.meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].deltas.ys.assign(ys.begin(), ys.end())
123 Вызывает dna.geometry.meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].deltas.zs.assign(zs.begin(), zs.end())
```

<a id="sym-53297"></a>

## dnac::DNACalibDNAReaderImpl::setBlendShapeTargetDeltas

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 126 · function

```
void dnac::DNACalibDNAReaderImpl::setBlendShapeTargetDeltas(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,RawVector3Vector && deltas)
```

AST · строки 126–132

```
129 Вызывает ensureHasSize(dna.geometry.meshes, meshIndex + 1ul)
130 Вызывает ensureHasSize(dna.geometry.meshes[meshIndex].blendShapeTargets, blendShapeTargetIndex + 1ul)
131 Записывает в dna.geometry.meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].deltas значение std::move(deltas)
```

<a id="sym-53298"></a>

## dnac::DNACalibDNAReaderImpl::setBlendShapeTargetVertexIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 134 · function

```
void dnac::DNACalibDNAReaderImpl::setBlendShapeTargetVertexIndices(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,ConstArrayView<std::uint32_t> vertexIndices)
```

AST · строки 134–141

```
137 Вызывает ensureHasSize(dna.geometry.meshes, meshIndex + 1ul)
138 Вызывает ensureHasSize(dna.geometry.meshes[meshIndex].blendShapeTargets, blendShapeTargetIndex + 1ul)
139 Вызывает dna.geometry.meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].vertexIndices.assign(vertexIndices.begin(), vertexIndices.end())
```

<a id="sym-53299"></a>

## dnac::DNACalibDNAReaderImpl::pruneBlendShapeTargets

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 143 · function

```
void dnac::DNACalibDNAReaderImpl::pruneBlendShapeTargets(float threshold)
```

AST · строки 143–163

```
144 Объявляет — const float threshold2 = threshold * threshold;
145 Перебор — for (auto& mesh : dna.geometry.meshes)
146   Перебор — for (auto& bst : mesh.blendShapeTargets)
147     Объявляет — std::size_t di{};
148     Цикл — for (std::size_t si{}; si < bst.deltas.size(); ++si)
149       Объявляет — const float magnitude2 = (bst.deltas.xs[si] * bst.deltas.xs[si]) + (bst.deltas.ys[si] * bst.deltas.ys[si]) + (bst.deltas.zs[si] * bst.deltas.zs[si]);
151       Если (magnitude2 > threshold2)
152         Записывает в bst.deltas.xs[di] значение bst.deltas.xs[si]
153         Записывает в bst.deltas.ys[di] значение bst.deltas.ys[si]
154         Записывает в bst.deltas.zs[di] значение bst.deltas.zs[si]
155         Записывает в bst.vertexIndices[di] значение bst.vertexIndices[si]
156         Операция — ++di
159     Вызывает bst.deltas.resize(di)
160     Вызывает bst.vertexIndices.resize(di)
```

<a id="sym-53300"></a>

## dnac::DNACalibDNAReaderImpl::removeMeshes

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 165 · function

```
void dnac::DNACalibDNAReaderImpl::removeMeshes(ConstArrayView<std::uint16_t> meshIndices)
```

AST · строки 165–183

```
167 Вызывает dna.definition.lodMeshMapping.filterIndices( [meshIndices](std::uint16_t value) { return (!extd::contains(meshIndices, value)); })
171 Объявляет — UnorderedSet<std::uint16_t> allowedMeshIndices = dna.definition.lodMeshMapping.getCombinedDistinctIndices(memRes);
173 Объявляет — MeshFilter meshFilter{memRes};
174 Вызывает meshFilter.configure(static_cast<std::uint16_t>(dna.definition.meshNames.size()), std::move(allowedMeshIndices))
175 Вызывает meshFilter.apply(dna.definition)
177 Вызывает extd::filter(dna.geometry.meshes, [&meshFilter](const RawMesh& /*unused*/, std::size_t index) { return meshFilter.passes(static_cast<std::uint16_t>(index)); })
181 Вызывает cache.meshBlendShapeMappingIndices.reset()
182 Вызывает cache.populateMeshBlendShapeMappingIndices(this)
```

<a id="sym-53301"></a>

## dnac::DNACalibDNAReaderImpl::removeMeshes::__anon744ad2f60202

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 168 · function

```
dnac::DNACalibDNAReaderImpl::removeMeshes::__anon744ad2f60202(std::uint16_t value)
```

Лямбда AST · строки 168–168

```
168 Захват лямбды — [meshIndices]
168 Возвращает (!extd::contains(meshIndices, value))
```

<a id="sym-53302"></a>

## dnac::DNACalibDNAReaderImpl::removeMeshes::__anon744ad2f60302

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 177 · function

```
dnac::DNACalibDNAReaderImpl::removeMeshes::__anon744ad2f60302(const RawMesh& , std::size_t index)
```

Лямбда AST · строки 177–179

```
177 Захват лямбды — [&meshFilter]
178 Возвращает meshFilter.passes(static_cast<std::uint16_t>(index))
```

<a id="sym-53303"></a>

## dnac::DNACalibDNAReaderImpl::removeJoints

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 185 · function

```
void dnac::DNACalibDNAReaderImpl::removeJoints(ConstArrayView<std::uint16_t> jointIndices)
```

AST · строки 185–221

```
188 Объявляет — Vector<std::uint16_t> jointsNotInLOD0{memRes};
189 Объявляет — const auto jointIndicesForLOD0 = dna.definition.lodJointMapping.getIndices(0);
190 Цикл — for (std::size_t idx = 0; idx < dna.definition.jointNames.size(); ++idx)
191   Если (extd::contains(jointIndices, idx))
193     Переходит к следующей итерации — continue;
195   Если (std::find(jointIndicesForLOD0.begin(), jointIndicesForLOD0.end(), idx) == jointIndicesForLOD0.end())
196     Вызывает jointsNotInLOD0.push_back(static_cast<std::uint16_t>(idx))
200 Вызывает dna.definition.lodJointMapping.filterIndices( [jointIndices](std::uint16_t value) { return (!extd::contains(jointIndices, value)); })
203 Объявляет — UnorderedSet<std::uint16_t> allowedJointIndices = dna.definition.lodJointMapping.getCombinedDistinctIndices(memRes);
206 Вызывает allowedJointIndices.insert(jointsNotInLOD0.begin(), jointsNotInLOD0.end())
208 Объявляет — JointFilter jointFilter{memRes};
209 Вызывает jointFilter.configure(static_cast<std::uint16_t>(dna.definition.jointNames.size()), std::move(allowedJointIndices))
210 Вызывает jointFilter.apply(dna.definition)
212 Вызывает jointFilter.apply(dna.behavior)
214 Перебор — for (auto& mesh : dna.geometry.meshes)
215   Перебор — for (auto& skinWeights : mesh.skinWeights)
216     Вызывает jointFilter.apply(skinWeights)
220 Записывает в dna.behavior.joints.rowCount значение static_cast<std::uint16_t>(jointFilter.filteredJointCount() * 9u)
```

<a id="sym-53304"></a>

## dnac::DNACalibDNAReaderImpl::removeJoints::__anon744ad2f60402

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 201 · function

```
dnac::DNACalibDNAReaderImpl::removeJoints::__anon744ad2f60402(std::uint16_t value)
```

Лямбда AST · строки 201–201

```
201 Захват лямбды — [jointIndices]
201 Возвращает (!extd::contains(jointIndices, value))
```

<a id="sym-53305"></a>

## dnac::DNACalibDNAReaderImpl::removeJointAnimations

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 223 · function

```
void dnac::DNACalibDNAReaderImpl::removeJointAnimations(ConstArrayView<std::uint16_t> jointIndices)
```

AST · строки 223–234

```
224 Объявляет — UnorderedSet<std::uint16_t> allowedJointIndices = dna.definition.lodJointMapping.getCombinedDistinctIndices(memRes);
225 Перебор — for (const auto jointIndex : jointIndices)
226   Вызывает allowedJointIndices.erase(jointIndex)
229 Объявляет — JointFilter jointFilter{memRes};
230 Вызывает jointFilter.configure(static_cast<std::uint16_t>(dna.definition.jointNames.size()), std::move(allowedJointIndices), JointFilter::Option::AnimationOnly)
233 Вызывает jointFilter.apply(dna.behavior)
```

<a id="sym-53306"></a>

## dnac::DNACalibDNAReaderImpl::removeBlendShapes

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 236 · function

```
void dnac::DNACalibDNAReaderImpl::removeBlendShapes(ConstArrayView<std::uint16_t> blendShapeIndices)
```

AST · строки 236–262

```
238 Вызывает dna.definition.lodBlendShapeMapping.filterIndices( [blendShapeIndices](std::uint16_t value) { return (!extd::contains(blendShapeIndices, value)); })
241 Объявляет — Vector<std::uint16_t> blendShapeLODs{dna.definition.lodBlendShapeMapping.getLODCount(), 0u, memRes};
242 Цикл — for (std::uint16_t lodIndex = 0; lodIndex < static_cast<std::uint16_t>(blendShapeLODs.size()); ++lodIndex)
243   Записывает в blendShapeLODs[lodIndex] значение static_cast<std::uint16_t>(dna.definition.lodBlendShapeMapping.getIndices(lodIndex).size())
246 Объявляет — UnorderedSet<std::uint16_t> allowedBlendShapeIndices = dna.definition.lodBlendShapeMapping.getCombinedDistinctIndices(memRes);
247 Объявляет — BlendShapeFilter blendShapeFilter{memRes};
248 Вызывает blendShapeFilter.configure(static_cast<std::uint16_t>(dna.definition.blendShapeChannelNames.size()), std::move(allowedBlendShapeIndices), std::move(blendShapeLODs))
253 Вызывает blendShapeFilter.apply(dna.definition)
256 Вызывает blendShapeFilter.apply(dna.behavior)
259 Перебор — for (auto& mesh : dna.geometry.meshes)
260   Вызывает blendShapeFilter.apply(mesh)
```

<a id="sym-53307"></a>

## dnac::DNACalibDNAReaderImpl::removeBlendShapes::__anon744ad2f60502

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 239 · function

```
dnac::DNACalibDNAReaderImpl::removeBlendShapes::__anon744ad2f60502(std::uint16_t value)
```

Лямбда AST · строки 239–239

```
239 Захват лямбды — [blendShapeIndices]
239 Возвращает (!extd::contains(blendShapeIndices, value))
```

<a id="sym-53308"></a>

## dnac::DNACalibDNAReaderImpl::removeAnimatedMaps

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 264 · function

```
void dnac::DNACalibDNAReaderImpl::removeAnimatedMaps(ConstArrayView<std::uint16_t> animatedMapIndices)
```

AST · строки 264–285

```
266 Объявляет — Matrix<std::uint16_t> lodIndices{dna.definition.lodAnimatedMapMapping.getLODCount(), Vector<std::uint16_t>{memRes}, memRes};
267 Цикл — for (std::size_t lodIndex = 0; lodIndex < lodIndices.size(); ++lodIndex)
268   Объявляет — const auto& indices = dna.definition.lodAnimatedMapMapping.getIndices(static_cast<std::uint16_t>(lodIndex));
269   Вызывает lodIndices[lodIndex].assign(indices.begin(), indices.end())
272 Вызывает dna.definition.lodAnimatedMapMapping.filterIndices( [animatedMapIndices](std::uint16_t value) { return (!extd::contains(animatedMapIndices, value)); })
276 Объявляет — UnorderedSet<std::uint16_t> allowedAnimatedMapIndices = dna.definition.lodAnimatedMapMapping.getCombinedDistinctIndices(memRes);
279 Объявляет — AnimatedMapFilter animatedMapFilter{memRes};
280 Вызывает animatedMapFilter.configure(static_cast<std::uint16_t>(dna.definition.animatedMapNames.size()), std::move(allowedAnimatedMapIndices), std::move(lodIndices))
283 Вызывает animatedMapFilter.apply(dna.definition)
284 Вызывает animatedMapFilter.apply(dna.behavior)
```

<a id="sym-53309"></a>

## dnac::DNACalibDNAReaderImpl::removeAnimatedMaps::__anon744ad2f60602

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 273 · function

```
dnac::DNACalibDNAReaderImpl::removeAnimatedMaps::__anon744ad2f60602(std::uint16_t value)
```

Лямбда AST · строки 273–273

```
273 Захват лямбды — [animatedMapIndices]
273 Возвращает (!extd::contains(animatedMapIndices, value))
```

<a id="sym-53310"></a>

## dnac::DNACalibDNAReaderImpl::convertToTranslationUnit

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 287 · function

```
void dnac::DNACalibDNAReaderImpl::convertToTranslationUnit(TranslationUnit translationUnit)
```

AST · строки 287–350

```
288 Объявляет — const auto currentTranslationUnit = static_cast<TranslationUnit>(dna.descriptor.translationUnit);
289 Если (currentTranslationUnit == translationUnit)
290   Завершает вызов без значения
293 Объявляет — constexpr std::size_t unitCount = 2ul;
295 Объявляет — static const float multipliers[unitCount][unitCount] = {{ // from cm 1.0f, // to cm 0.01f // to m }, { // from m 100.0f, // to cm 1.0f, // to m }};
306 Объявляет — const auto fromIndex = static_cast<std::size_t>(currentTranslationUnit);
307 Объявляет — const auto toIndex = static_cast<std::size_t>(translationUnit);
308 Объявляет — const auto multiplier = multipliers[fromIndex][toIndex];
311 Цикл — for (std::size_t i = {}; i < dna.definition.neutralJointTranslations.size(); ++i)
312   Обновляет dna.definition.neutralJointTranslations.xs[i] операцией *= с multiplier
313   Обновляет dna.definition.neutralJointTranslations.ys[i] операцией *= с multiplier
314   Обновляет dna.definition.neutralJointTranslations.zs[i] операцией *= с multiplier
318 Перебор — for (auto& jointGroup : dna.behavior.joints.jointGroups)
319   Объявляет — const auto colCount = jointGroup.inputIndices.size();
320   Объявляет — const auto rowCount = jointGroup.outputIndices.size();
321   Цикл — for (std::size_t row = {}; row < rowCount; ++row)
323     Если ((jointGroup.outputIndices[row] % 9) < 3)
324       Цикл — for (std::size_t col = {}; col < colCount; ++col)
325         Обновляет jointGroup.values[row * colCount + col] операцией *= с multiplier
331 Перебор — for (auto& mesh : dna.geometry.meshes)
333   Цикл — for (std::size_t i = {}; i < mesh.positions.size(); ++i)
334     Обновляет mesh.positions.xs[i] операцией *= с multiplier
335     Обновляет mesh.positions.ys[i] операцией *= с multiplier
336     Обновляет mesh.positions.zs[i] операцией *= с multiplier
340   Перебор — for (auto& bst : mesh.blendShapeTargets)
341     Цикл — for (std::size_t i = {}; i < bst.deltas.size(); ++i)
342       Обновляет bst.deltas.xs[i] операцией *= с multiplier
343       Обновляет bst.deltas.ys[i] операцией *= с multiplier
344       Обновляет bst.deltas.zs[i] операцией *= с multiplier
349 Записывает в dna.descriptor.translationUnit значение static_cast<std::uint16_t>(translationUnit)
```

<a id="sym-53311"></a>

## dnac::DNACalibDNAReaderImpl::convertToRotationUnit

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 352 · function

```
void dnac::DNACalibDNAReaderImpl::convertToRotationUnit(RotationUnit rotationUnit)
```

AST · строки 352–397

```
353 Объявляет — const auto currentRotationUnit = static_cast<RotationUnit>(dna.descriptor.rotationUnit);
354 Если (currentRotationUnit == rotationUnit)
355   Завершает вызов без значения
358 Объявляет — constexpr std::size_t unitCount = 2ul;
360 Объявляет — static const float multipliers[unitCount][unitCount] = {{ // from degrees 1.0f, // to degrees 0.0174533f // to radians }, { // from radians 57.2958f, // to degrees 1.0f, // to radians }};
371 Объявляет — const auto fromIndex = static_cast<std::size_t>(currentRotationUnit);
372 Объявляет — const auto toIndex = static_cast<std::size_t>(rotationUnit);
373 Объявляет — const auto multiplier = multipliers[fromIndex][toIndex];
376 Цикл — for (std::size_t i = {}; i < dna.definition.neutralJointRotations.size(); ++i)
377   Обновляет dna.definition.neutralJointRotations.xs[i] операцией *= с multiplier
378   Обновляет dna.definition.neutralJointRotations.ys[i] операцией *= с multiplier
379   Обновляет dna.definition.neutralJointRotations.zs[i] операцией *= с multiplier
383 Перебор — for (auto& jointGroup : dna.behavior.joints.jointGroups)
384   Объявляет — const auto colCount = jointGroup.inputIndices.size();
385   Объявляет — const auto rowCount = jointGroup.outputIndices.size();
386   Цикл — for (std::size_t row = {}; row < rowCount; ++row)
388     Если (((jointGroup.outputIndices[row] % 9) > 2) && ((jointGroup.outputIndices[row] % 9) < 6))
389       Цикл — for (std::size_t col = {}; col < colCount; ++col)
390         Обновляет jointGroup.values[row * colCount + col] операцией *= с multiplier
396 Записывает в dna.descriptor.rotationUnit значение static_cast<std::uint16_t>(rotationUnit)
```

<a id="sym-53312"></a>

## dnac::DNACalibDNAReaderImpl::unload

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.cpp, строка 399 · function

```
void dnac::DNACalibDNAReaderImpl::unload(DataLayer layer)
```

AST · строки 399–424

```
400 Если ((layer == DataLayer::All) || (layer == DataLayer::Descriptor))
401   Записывает в dna значение DNA{dna.layers.unknownPolicy, dna.layers.upgradePolicy, memRes}
402 Иначе
402   Если (layer == DataLayer::TwistSwingBehavior)
403     Вызывает dna.unloadTwistSwingBehavior()
404   Иначе
404     Если (layer == DataLayer::RBFBehavior)
405       Вызывает dna.unloadRBFBehavior()
406     Иначе
406       Если (layer == DataLayer::JointBehaviorMetadata)
407         Вызывает dna.unloadJointBehaviorMetadata()
408       Иначе
408         Если (layer == DataLayer::MachineLearnedBehavior)
409           Вызывает dna.unloadMachineLearnedBehavior()
410         Иначе
410           Если ((layer == DataLayer::Geometry) || (layer == DataLayer::GeometryWithoutBlendShapes))
411             Вызывает dna.unloadGeometry()
412           Иначе
412             Если (layer == DataLayer::Behavior)
413               Вызывает dna.unloadRBFBehavior()
414               Вызывает dna.unloadBehavior()
415             Иначе
415               Если (layer == DataLayer::Definition)
416                 Вызывает dna.unloadJointBehaviorMetadata()
417                 Вызывает dna.unloadTwistSwingBehavior()
418                 Вызывает dna.unloadRBFBehavior()
419                 Вызывает dna.unloadMachineLearnedBehavior()
420                 Вызывает dna.unloadGeometry()
421                 Вызывает dna.unloadBehavior()
422                 Вызывает dna.unloadDefinition()
```

<a id="sym-53313"></a>

## dnac::DNACalibDNAReaderImpl::DNACalibDNAReaderImpl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.h, строка 19 · prototype

```
dnac::DNACalibDNAReaderImpl::DNACalibDNAReaderImpl(MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0054.md#sym-53286)

<a id="sym-53314"></a>

## dnac::DNACalibDNAReaderImpl::~DNACalibDNAReaderImpl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.h, строка 21 · prototype

```
dnac::DNACalibDNAReaderImpl::~DNACalibDNAReaderImpl()
```

[Разбор связанной реализации](symbols-0054.md#sym-53282)

<a id="sym-53315"></a>

## dnac::DNACalibDNAReaderImpl::unload

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.h, строка 23 · prototype

```
void dnac::DNACalibDNAReaderImpl::unload(DataLayer layer)
```

[Разбор связанной реализации](symbols-0054.md#sym-53312)

<a id="sym-53316"></a>

## dnac::DNACalibDNAReaderImpl::DNACalibDNAReaderImpl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.h, строка 25 · prototype

```
dnac::DNACalibDNAReaderImpl::DNACalibDNAReaderImpl(const DNACalibDNAReaderImpl &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-53317"></a>

## dnac::DNACalibDNAReaderImpl::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.h, строка 26 · prototype

```
DNACalibDNAReaderImpl & dnac::DNACalibDNAReaderImpl::operator =(const DNACalibDNAReaderImpl &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-53318"></a>

## dnac::DNACalibDNAReaderImpl::DNACalibDNAReaderImpl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.h, строка 28 · prototype

```
dnac::DNACalibDNAReaderImpl::DNACalibDNAReaderImpl(DNACalibDNAReaderImpl &&)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-53319"></a>

## dnac::DNACalibDNAReaderImpl::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.h, строка 29 · prototype

```
DNACalibDNAReaderImpl & dnac::DNACalibDNAReaderImpl::operator =(DNACalibDNAReaderImpl &&)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-53320"></a>

## dnac::DNACalibDNAReaderImpl::setNeutralJointTranslations

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.h, строка 32 · prototype

```
void dnac::DNACalibDNAReaderImpl::setNeutralJointTranslations(ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs)
```

[Разбор связанной реализации](symbols-0054.md#sym-53287)

<a id="sym-53321"></a>

## dnac::DNACalibDNAReaderImpl::setNeutralJointTranslations

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.h, строка 33 · prototype

```
void dnac::DNACalibDNAReaderImpl::setNeutralJointTranslations(RawVector3Vector && translations)
```

[Разбор связанной реализации](symbols-0054.md#sym-53288)

<a id="sym-53322"></a>

## dnac::DNACalibDNAReaderImpl::setNeutralJointTranslation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.h, строка 34 · prototype

```
void dnac::DNACalibDNAReaderImpl::setNeutralJointTranslation(std::uint16_t index,const Vector3 & translation)
```

[Разбор связанной реализации](symbols-0054.md#sym-53289)

<a id="sym-53323"></a>

## dnac::DNACalibDNAReaderImpl::setNeutralJointRotations

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.h, строка 37 · prototype

```
void dnac::DNACalibDNAReaderImpl::setNeutralJointRotations(ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs)
```

[Разбор связанной реализации](symbols-0054.md#sym-53290)

<a id="sym-53324"></a>

## dnac::DNACalibDNAReaderImpl::setNeutralJointRotations

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.h, строка 38 · prototype

```
void dnac::DNACalibDNAReaderImpl::setNeutralJointRotations(RawVector3Vector && rotations)
```

[Разбор связанной реализации](symbols-0054.md#sym-53291)

<a id="sym-53325"></a>

## dnac::DNACalibDNAReaderImpl::setNeutralJointRotation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.h, строка 39 · prototype

```
void dnac::DNACalibDNAReaderImpl::setNeutralJointRotation(std::uint16_t index,const Vector3 & rotation)
```

[Разбор связанной реализации](symbols-0054.md#sym-53292)

<a id="sym-53326"></a>

## dnac::DNACalibDNAReaderImpl::setJointGroupValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.h, строка 42 · prototype

```
void dnac::DNACalibDNAReaderImpl::setJointGroupValues(std::uint16_t jointGroupIndex,AlignedDynArray<float> && values)
```

[Разбор связанной реализации](symbols-0054.md#sym-53293)

<a id="sym-53327"></a>

## dnac::DNACalibDNAReaderImpl::setVertexPositions

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.h, строка 45 · prototype

```
void dnac::DNACalibDNAReaderImpl::setVertexPositions(std::uint16_t meshIndex,ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs)
```

[Разбор связанной реализации](symbols-0054.md#sym-53294)

<a id="sym-53328"></a>

## dnac::DNACalibDNAReaderImpl::setVertexPositions

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.h, строка 49 · prototype

```
void dnac::DNACalibDNAReaderImpl::setVertexPositions(std::uint16_t meshIndex,RawVector3Vector && positions)
```

[Разбор связанной реализации](symbols-0054.md#sym-53295)

<a id="sym-53329"></a>

## dnac::DNACalibDNAReaderImpl::setBlendShapeTargetDeltas

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.h, строка 52 · prototype

```
void dnac::DNACalibDNAReaderImpl::setBlendShapeTargetDeltas(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs)
```

[Разбор связанной реализации](symbols-0054.md#sym-53296)

<a id="sym-53330"></a>

## dnac::DNACalibDNAReaderImpl::setBlendShapeTargetDeltas

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.h, строка 57 · prototype

```
void dnac::DNACalibDNAReaderImpl::setBlendShapeTargetDeltas(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,RawVector3Vector && deltas)
```

[Разбор связанной реализации](symbols-0054.md#sym-53297)

<a id="sym-53331"></a>

## dnac::DNACalibDNAReaderImpl::setBlendShapeTargetVertexIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.h, строка 60 · prototype

```
void dnac::DNACalibDNAReaderImpl::setBlendShapeTargetVertexIndices(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,ConstArrayView<std::uint32_t> vertexIndices)
```

[Разбор связанной реализации](symbols-0054.md#sym-53298)

<a id="sym-53332"></a>

## dnac::DNACalibDNAReaderImpl::pruneBlendShapeTargets

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.h, строка 64 · prototype

```
void dnac::DNACalibDNAReaderImpl::pruneBlendShapeTargets(float threshold)
```

[Разбор связанной реализации](symbols-0054.md#sym-53299)

<a id="sym-53333"></a>

## dnac::DNACalibDNAReaderImpl::removeMeshes

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.h, строка 66 · prototype

```
void dnac::DNACalibDNAReaderImpl::removeMeshes(ConstArrayView<std::uint16_t> meshIndices)
```

[Разбор связанной реализации](symbols-0054.md#sym-53300)

<a id="sym-53334"></a>

## dnac::DNACalibDNAReaderImpl::removeJoints

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.h, строка 67 · prototype

```
void dnac::DNACalibDNAReaderImpl::removeJoints(ConstArrayView<std::uint16_t> jointIndices)
```

[Разбор связанной реализации](symbols-0054.md#sym-53303)

<a id="sym-53335"></a>

## dnac::DNACalibDNAReaderImpl::removeJointAnimations

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.h, строка 68 · prototype

```
void dnac::DNACalibDNAReaderImpl::removeJointAnimations(ConstArrayView<std::uint16_t> jointIndex)
```

[Разбор связанной реализации](symbols-0054.md#sym-53305)

<a id="sym-53336"></a>

## dnac::DNACalibDNAReaderImpl::removeBlendShapes

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.h, строка 69 · prototype

```
void dnac::DNACalibDNAReaderImpl::removeBlendShapes(ConstArrayView<std::uint16_t> blendShapeIndices)
```

[Разбор связанной реализации](symbols-0054.md#sym-53306)

<a id="sym-53337"></a>

## dnac::DNACalibDNAReaderImpl::removeAnimatedMaps

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.h, строка 70 · prototype

```
void dnac::DNACalibDNAReaderImpl::removeAnimatedMaps(ConstArrayView<std::uint16_t> animatedMapIndices)
```

[Разбор связанной реализации](symbols-0054.md#sym-53308)

<a id="sym-53338"></a>

## dnac::DNACalibDNAReaderImpl::convertToTranslationUnit

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.h, строка 72 · prototype

```
void dnac::DNACalibDNAReaderImpl::convertToTranslationUnit(TranslationUnit translationUnit)
```

[Разбор связанной реализации](symbols-0054.md#sym-53310)

<a id="sym-53339"></a>

## dnac::DNACalibDNAReaderImpl::convertToRotationUnit

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DNACalibDNAReaderImpl.h, строка 73 · prototype

```
void dnac::DNACalibDNAReaderImpl::convertToRotationUnit(RotationUnit rotationUnit)
```

[Разбор связанной реализации](symbols-0054.md#sym-53311)

<a id="sym-53340"></a>

## dnac::DenormalizedData::DenormalizedData

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DenormalizedData.h, строка 36 · function

```
dnac::DenormalizedData::DenormalizedData(MemoryResource * memRes)
```

AST · строки 36–46

```
36 Инициализирует — : jointVariableAttributeIndices{memRes}, meshBlendShapeMappingIndices{memRes}, rbfPoseJointOutputIndices{memRes}, rbfPoseJointOutputValues{memRes}, rbfBlendShapeChannelOutputIndices{memRes}, rbfAnimatedMapOutputIndices{memRes}, mlOperationParameters{memRes}, mlDependencyOperationSetIndices{memRes}, mlDependencyOperationIndices{memRes}
45 Пустое тело функции.
```

<a id="sym-53341"></a>

## dnac::DenormalizedData::populate

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DenormalizedData.h, строка 49 · function

```
void dnac::DenormalizedData::populate(const Reader * source)
```

AST · строки 49–59

```
50 Вызывает populateJointVariableAttributeIndices(source)
51 Вызывает populateMeshBlendShapeMappingIndices(source)
52 Вызывает populateRBFPoseJointOutputIndices(source)
53 Вызывает populateRBFPoseJointOutputValues(source)
54 Вызывает populateRBFBlendShapeOutputIndices(source)
55 Вызывает populateRBFAnimatedMapOutputIndices(source)
56 Вызывает populateMLOperationParameters(source)
57 Вызывает populateMLDependencyOperationSetIndices(source)
58 Вызывает populateMLDependencyOperationIndices(source)
```

<a id="sym-53342"></a>

## dnac::DenormalizedData::populateJointVariableAttributeIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DenormalizedData.h, строка 61 · function

```
void dnac::DenormalizedData::populateJointVariableAttributeIndices(const Reader * source)
```

AST · строки 61–172

```
63 Объявляет — const auto lodCount = source->getLODCount();
64 Вызывает jointVariableAttributeIndices.setLODCount(lodCount)
65 Объявляет — auto memRes = rbfPoseJointOutputIndices.get_allocator().getMemoryResource();
66 Объявляет — UnorderedSet<std::uint16_t> twswAttributeIndicesSet{memRes};
68 Цикл — for (std::uint16_t i = {}; i < source->getTwistCount(); ++i)
69   Объявляет — auto jointIndices = source->getTwistOutputJointIndices(i);
70   Перебор — for (const auto jointIndex : jointIndices)
71     Вызывает twswAttributeIndicesSet.emplace(static_cast<std::uint16_t>(jointIndex * 9u + 3u))
72     Вызывает twswAttributeIndicesSet.emplace(static_cast<std::uint16_t>(jointIndex * 9u + 4u))
73     Вызывает twswAttributeIndicesSet.emplace(static_cast<std::uint16_t>(jointIndex * 9u + 5u))
76 Цикл — for (std::uint16_t i = {}; i < source->getSwingCount(); ++i)
77   Объявляет — auto jointIndices = source->getSwingOutputJointIndices(i);
78   Перебор — for (const auto jointIndex : jointIndices)
79     Вызывает twswAttributeIndicesSet.emplace(static_cast<std::uint16_t>(jointIndex * 9u + 3u))
80     Вызывает twswAttributeIndicesSet.emplace(static_cast<std::uint16_t>(jointIndex * 9u + 4u))
81     Вызывает twswAttributeIndicesSet.emplace(static_cast<std::uint16_t>(jointIndex * 9u + 5u))
85 Объявляет — Vector<UnorderedSet<std::uint16_t>> mlAttributeIndicesSet{memRes};
86 Вызывает mlAttributeIndicesSet.resize(lodCount)
88 Объявляет — auto isJointInLOD = [source](std::uint16_t jointIndex, std::uint16_t lod) { const auto jointsInLOD = source->getJointIndicesForLOD(lod); return std::find(jointsInLOD.begin(), jointsInLOD.end(), jointIndex) != jointsInLOD.end(); };
93 Объявляет — auto getNumMLAttributesPerJoint = [source]() { const auto paramKeys = source->getMLJointsParameterKeys(); const auto paramValues = source->getMLJointsParameterValues(); std::uint32_t numMLAttributesPerJoint = 0u; for (std::size_t i = {}; i < paramKeys.size(); ++i) { if (paramKeys[i] == static_cast<std::uint16_t>(MachineLearnedBehaviorParameterKey::JointTranslationType)) { const auto translationType = static_cast<TranslationRepresentation>(paramValues[i]); if (translationType == TranslationRepresentation::Vector) { numMLAttributesPerJoint += 3u; } } if (paramKeys[i] == static_cast<std::uint16_t>(MachineLearnedBehaviorParameterKey::JointRotationType)) { const auto rotationType = static_cast<RotationRepresentation>(paramValues[i]); if (rotationType == RotationRepresentation::EulerAngles) { numMLAttributesPerJoint += 3u; } else if (rotationType == RotationRepresentation::Quaternion) { numMLAttributesPerJoint += 4u; } } if (paramKeys[i] == static_cast<std::uint16_t>(MachineLearnedBehaviorParameterKey::JointScaleType)) { const auto scaleType = static_cast<ScaleRepresentation>(paramValues[i]); if (scaleType == ScaleRepresentation::Vector) { numMLAttributesPerJoint += 3u; } } } return static_cast<std::uint16_t>(numMLAttributesPerJoint); };
122 Объявляет — const auto numAttributesPerJoint = 9u;
123 Объявляет — const auto numMLAttributesPerJoint = getNumMLAttributesPerJoint();
124 Объявляет — const auto delta = static_cast<std::int32_t>(numAttributesPerJoint) - static_cast<std::int32_t>(numMLAttributesPerJoint);
125 Объявляет — const auto mlJointsOutputIndices = source->getMLJointsOutputIndices();
126 Цикл — for (std::uint16_t i = 0; i < mlJointsOutputIndices.size(); ++i)
127   Объявляет — const auto outputAttrIndex = mlJointsOutputIndices[i];
129   Объявляет — const auto jointIndex = static_cast<std::uint16_t>(outputAttrIndex / numMLAttributesPerJoint);
130   Объявляет — const auto newAttrBase = static_cast<std::uint16_t>(jointIndex * numAttributesPerJoint);
131   Объявляет — const auto relAttrIndex = static_cast<std::uint16_t>(outputAttrIndex % numMLAttributesPerJoint);
133   Если (relAttrIndex == 6u)
134     Переходит к следующей итерации — continue;
136   Объявляет — const auto newRelAttrIndex = (relAttrIndex < 6u ? relAttrIndex : static_cast<std::uint16_t>(delta + relAttrIndex));
137   Объявляет — std::uint16_t remappedOutputIndex = static_cast<std::uint16_t>(newAttrBase + newRelAttrIndex);
139   Цикл — for (std::uint16_t lod = {}; lod < lodCount; ++lod)
140     Если (isJointInLOD(jointIndex, lod))
141       Вызывает mlAttributeIndicesSet[lod].emplace(remappedOutputIndex)
146 Объявляет — Vector<UnorderedSet<std::uint16_t>> distinctIndicesPerLOD{lodCount, twswAttributeIndicesSet, memRes};
149 Цикл — for (std::uint16_t lod = {}; lod < lodCount; ++lod)
150   Вызывает distinctIndicesPerLOD[lod].insert(mlAttributeIndicesSet[lod].begin(), mlAttributeIndicesSet[lod].end())
154 Цикл — for (std::uint16_t i = {}; i < source->getJointGroupCount(); ++i)
155   Объявляет — const auto outputIndices = source->getJointGroupOutputIndices(i);
156   Объявляет — const auto lodSizes = source->getJointGroupLODs(i);
157   Вызывает assert(lodSizes.size() == lodCount)
158   Цикл — for (std::uint16_t lod = {}; lod < lodCount; ++lod)
161     Цикл — for (std::uint16_t oi = {}; oi < lodSizes[lod]; ++oi)
162       Вызывает distinctIndicesPerLOD[lod].emplace(outputIndices[oi])
167 Цикл — for (std::uint16_t lod = {}; lod < lodCount; ++lod)
168   Вызывает jointVariableAttributeIndices.addIndices(lod, distinctIndicesPerLOD[lod].begin(), distinctIndicesPerLOD[lod].end())
169   Вызывает jointVariableAttributeIndices.associateLODWithIndices(lod, lod)
171 Вызывает jointVariableAttributeIndices.sortIndices()
```

<a id="sym-53343"></a>

## dnac::DenormalizedData::populateJointVariableAttributeIndices::__anonc73ce34d0102

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DenormalizedData.h, строка 88 · function

```
dnac::DenormalizedData::populateJointVariableAttributeIndices::__anonc73ce34d0102(std::uint16_t jointIndex, std::uint16_t lod)
```

Лямбда AST · строки 88–91

```
88 Захват лямбды — [source]
89 Объявляет — const auto jointsInLOD = source->getJointIndicesForLOD(lod);
90 Возвращает std::find(jointsInLOD.begin(), jointsInLOD.end(), jointIndex) != jointsInLOD.end()
```

<a id="sym-53344"></a>

## dnac::DenormalizedData::populateJointVariableAttributeIndices::__anonc73ce34d0202

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DenormalizedData.h, строка 93 · function

```
dnac::DenormalizedData::populateJointVariableAttributeIndices::__anonc73ce34d0202()
```

Лямбда AST · строки 93–120

```
93 Захват лямбды — [source]
94 Объявляет — const auto paramKeys = source->getMLJointsParameterKeys();
95 Объявляет — const auto paramValues = source->getMLJointsParameterValues();
96 Объявляет — std::uint32_t numMLAttributesPerJoint = 0u;
97 Цикл — for (std::size_t i = {}; i < paramKeys.size(); ++i)
98   Если (paramKeys[i] == static_cast<std::uint16_t>(MachineLearnedBehaviorParameterKey::JointTranslationType))
99     Объявляет — const auto translationType = static_cast<TranslationRepresentation>(paramValues[i]);
100     Если (translationType == TranslationRepresentation::Vector)
101       Обновляет numMLAttributesPerJoint операцией += с 3u
104   Если (paramKeys[i] == static_cast<std::uint16_t>(MachineLearnedBehaviorParameterKey::JointRotationType))
105     Объявляет — const auto rotationType = static_cast<RotationRepresentation>(paramValues[i]);
106     Если (rotationType == RotationRepresentation::EulerAngles)
107       Обновляет numMLAttributesPerJoint операцией += с 3u
108     Иначе
108       Если (rotationType == RotationRepresentation::Quaternion)
109         Обновляет numMLAttributesPerJoint операцией += с 4u
112   Если (paramKeys[i] == static_cast<std::uint16_t>(MachineLearnedBehaviorParameterKey::JointScaleType))
113     Объявляет — const auto scaleType = static_cast<ScaleRepresentation>(paramValues[i]);
114     Если (scaleType == ScaleRepresentation::Vector)
115       Обновляет numMLAttributesPerJoint операцией += с 3u
119 Возвращает static_cast<std::uint16_t>(numMLAttributesPerJoint)
```

<a id="sym-53345"></a>

## dnac::DenormalizedData::populateMeshBlendShapeMappingIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DenormalizedData.h, строка 174 · function

```
void dnac::DenormalizedData::populateMeshBlendShapeMappingIndices(const Reader * source)
```

AST · строки 174–201

```
176 Объявляет — const auto lodCount = source->getLODCount();
177 Вызывает meshBlendShapeMappingIndices.setLODCount(lodCount)
180 Цикл — for (std::uint16_t lod = {}; lod < lodCount; ++lod)
181   Объявляет — const auto meshIndices = source->getMeshIndicesForLOD(lod);
182   Объявляет — const auto blendShapeIndices = source->getBlendShapeChannelIndicesForLOD(lod);
184   Объявляет — auto isMappingNeeded = [&meshIndices, &blendShapeIndices](const MeshBlendShapeChannelMapping& mapping) { const bool meshNeeded = extd::contains(meshIndices, mapping.meshIndex); const bool blendShapeNeeded = extd::contains(blendShapeIndices, mapping.blendShapeChannelIndex); return (meshNeeded && blendShapeNeeded); };
190   Цикл — for (std::uint16_t i = {}; i < source->getMeshBlendShapeChannelMappingCount(); ++i)
191     Объявляет — const auto mapping = source->getMeshBlendShapeChannelMapping(i);
192     Если (isMappingNeeded(mapping))
195       Вызывает meshBlendShapeMappingIndices.addIndices(lod, &i, static_cast<std::uint16_t>(1))
199   Вызывает meshBlendShapeMappingIndices.associateLODWithIndices(lod, lod)
```

<a id="sym-53346"></a>

## dnac::DenormalizedData::populateMeshBlendShapeMappingIndices::__anonc73ce34d0302

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DenormalizedData.h, строка 184 · function

```
dnac::DenormalizedData::populateMeshBlendShapeMappingIndices::__anonc73ce34d0302(const MeshBlendShapeChannelMapping& mapping)
```

Лямбда AST · строки 184–188

```
184 Захват лямбды — [&meshIndices, &blendShapeIndices]
185 Объявляет — const bool meshNeeded = extd::contains(meshIndices, mapping.meshIndex);
186 Объявляет — const bool blendShapeNeeded = extd::contains(blendShapeIndices, mapping.blendShapeChannelIndex);
187 Возвращает (meshNeeded && blendShapeNeeded)
```

<a id="sym-53347"></a>

## dnac::DenormalizedData::populateRBFPoseJointOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DenormalizedData.h, строка 203 · function

```
void dnac::DenormalizedData::populateRBFPoseJointOutputIndices(const Reader * source)
```

AST · строки 203–227

```
204 Объявляет — const std::uint16_t poseCount = source->getRBFPoseCount();
205 Вызывает rbfPoseJointOutputIndices.resize(poseCount)
206 Цикл — for (std::uint16_t pi = {}; pi < poseCount; ++pi)
207   Объявляет — const auto poseControlIndices = source->getRBFPoseOutputControlIndices(pi);
208   Цикл — for (std::uint16_t gi = {}; gi < source->getJointGroupCount(); ++gi)
209     Объявляет — const auto inputIndices = source->getJointGroupInputIndices(gi);
210     Объявляет — const auto outputIndices = source->getJointGroupOutputIndices(gi);
211     Объявляет — const auto values = source->getJointGroupValues(gi);
212     Объявляет — const auto columnCount = inputIndices.size();
213     Объявляет — const auto rowCount = outputIndices.size();
214     Цикл — for (std::size_t columnIndex = {}; columnIndex < columnCount; ++columnIndex)
215       Объявляет — const auto inputIndex = inputIndices[columnIndex];
216       Если (std::find(poseControlIndices.begin(), poseControlIndices.end(), inputIndex) != poseControlIndices.end())
217         Вызывает rbfPoseJointOutputIndices[pi].reserve(rbfPoseJointOutputIndices[pi].size() + rowCount)
218         Цикл — for (std::uint16_t rowIndex = {}; rowIndex < rowCount; ++rowIndex)
219           Если (std::abs(values[rowIndex * columnCount + columnIndex]) > 0.0f)
220             Вызывает rbfPoseJointOutputIndices[pi].push_back(outputIndices[rowIndex])
```

<a id="sym-53348"></a>

## dnac::DenormalizedData::populateRBFPoseJointOutputValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DenormalizedData.h, строка 229 · function

```
void dnac::DenormalizedData::populateRBFPoseJointOutputValues(const Reader * source)
```

AST · строки 229–278

```
230 Объявляет — const std::uint16_t poseCount = source->getRBFPoseCount();
231 Вызывает rbfPoseJointOutputValues.resize(poseCount)
233 Объявляет — auto memRes = rbfPoseJointOutputValues.get_allocator().getMemoryResource();
234 Объявляет — auto jointIndexToJointGroupMap = [&]() { Vector<std::uint16_t> map{source->getJointCount(), {}, memRes}; const auto groupCount = source->getJointGroupCount(); for (std::uint16_t gi = {}; gi < groupCount; ++gi) { const auto jointIndices = source->getJointGroupJointIndices(gi); for (auto ji : jointIndices) { map[ji] = gi; } } return map; }();
246 Объявляет — const auto indexOf = [](ConstArrayView<std::uint16_t> container, std::uint16_t val) { const auto valIt = std::find(container.begin(), container.end(), val); return static_cast<size_t>(std::distance(container.begin(), valIt)); };
251 Цикл — for (std::uint16_t pi = {}; pi < poseCount; ++pi)
252   Объявляет — const auto poseControlIndices = source->getRBFPoseOutputControlIndices(pi);
253   Перебор — for (const auto inputIndex : poseControlIndices)
254     Объявляет — const auto jointOutputIndices = source->getRBFPoseJointOutputIndices(pi);
255     Объявляет — const auto jointOutputIndicesCount = jointOutputIndices.size();
256     Вызывает rbfPoseJointOutputValues[pi].resize(jointOutputIndices.size(), 0.0f)
257     Цикл — for (std::uint16_t oi = {}; oi < jointOutputIndicesCount; ++oi)
258       Объявляет — const auto outputIndex = jointOutputIndices[oi];
259       Объявляет — const auto jointIndex = static_cast<std::uint16_t>(outputIndex / 9);
260       Объявляет — const auto jointGroupIndex = jointIndexToJointGroupMap[jointIndex];
262       Объявляет — const auto jointGroupOutputIndices = source->getJointGroupOutputIndices(jointGroupIndex);
263       Объявляет — const auto rowCount = jointGroupOutputIndices.size();
265       Объявляет — const auto jointGroupInputIndices = source->getJointGroupInputIndices(jointGroupIndex);
266       Объявляет — const auto columnCount = jointGroupInputIndices.size();
268       Объявляет — const auto columnIndex = indexOf(jointGroupInputIndices, inputIndex);
269       Объявляет — const auto rowIndex = indexOf(jointGroupOutputIndices, outputIndex);
271       Если ((columnIndex < columnCount) && (rowIndex < rowCount))
272         Объявляет — const auto values = source->getJointGroupValues(jointGroupIndex);
273         Записывает в rbfPoseJointOutputValues[pi][oi] значение values[rowIndex * columnCount + columnIndex]
```

<a id="sym-53349"></a>

## dnac::DenormalizedData::populateRBFPoseJointOutputValues::__anonc73ce34d0402

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DenormalizedData.h, строка 234 · function

```
dnac::DenormalizedData::populateRBFPoseJointOutputValues::__anonc73ce34d0402()
```

Лямбда AST · строки 234–244

```
234 Захват лямбды — [&]
235 Объявляет — Vector<std::uint16_t> map{source->getJointCount(), {}, memRes};
236 Объявляет — const auto groupCount = source->getJointGroupCount();
237 Цикл — for (std::uint16_t gi = {}; gi < groupCount; ++gi)
238   Объявляет — const auto jointIndices = source->getJointGroupJointIndices(gi);
239   Перебор — for (auto ji : jointIndices)
240     Записывает в map[ji] значение gi
243 Возвращает map
```

<a id="sym-53350"></a>

## dnac::DenormalizedData::populateRBFPoseJointOutputValues::__anonc73ce34d0502

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DenormalizedData.h, строка 246 · function

```
dnac::DenormalizedData::populateRBFPoseJointOutputValues::__anonc73ce34d0502(ConstArrayView<std::uint16_t> container, std::uint16_t val)
```

Лямбда AST · строки 246–249

```
246 Захват лямбды — []
247 Объявляет — const auto valIt = std::find(container.begin(), container.end(), val);
248 Возвращает static_cast<size_t>(std::distance(container.begin(), valIt))
```

<a id="sym-53351"></a>

## dnac::DenormalizedData::populateRBFBlendShapeOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DenormalizedData.h, строка 280 · function

```
void dnac::DenormalizedData::populateRBFBlendShapeOutputIndices(const Reader * source)
```

AST · строки 280–298

```
281 Объявляет — const std::uint16_t solverCount = source->getRBFSolverCount();
282 Вызывает rbfBlendShapeChannelOutputIndices.resize(solverCount)
283 Объявляет — const auto bscInputIndices = source->getBlendShapeChannelInputIndices();
284 Объявляет — const auto bscOutputIndices = source->getBlendShapeChannelOutputIndices();
285 Объявляет — const auto bscCount = bscInputIndices.size();
286 Объявляет — const auto poseCount = source->getRBFPoseCount();
287 Вызывает rbfBlendShapeChannelOutputIndices.resize(poseCount)
288 Цикл — for (std::uint16_t pi = {}; pi < poseCount; ++pi)
289   Объявляет — const auto poseControlIndices = source->getRBFPoseOutputControlIndices(pi);
290   Перебор — for (const auto inputIndex : poseControlIndices)
291     Цикл — for (std::uint16_t bi = {}; bi < bscCount; ++bi)
292       Если (bscInputIndices[bi] == inputIndex)
293         Вызывает rbfBlendShapeChannelOutputIndices[pi].push_back(bscOutputIndices[bi])
```

<a id="sym-53352"></a>

## dnac::DenormalizedData::populateRBFAnimatedMapOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DenormalizedData.h, строка 300 · function

```
void dnac::DenormalizedData::populateRBFAnimatedMapOutputIndices(const Reader * source)
```

AST · строки 300–317

```
301 Объявляет — const std::uint16_t solverCount = source->getRBFSolverCount();
302 Вызывает rbfAnimatedMapOutputIndices.resize(solverCount)
303 Объявляет — const auto amInputIndices = source->getAnimatedMapInputIndices();
304 Объявляет — const auto amOutputIndices = source->getAnimatedMapOutputIndices();
305 Объявляет — const auto amCount = source->getAnimatedMapCount();
306 Объявляет — const auto poseCount = source->getRBFPoseCount();
307 Цикл — for (std::uint16_t pi = {}; pi < poseCount; ++pi)
308   Объявляет — const auto poseControlIndices = source->getRBFPoseOutputControlIndices(pi);
309   Перебор — for (const auto inputIndex : poseControlIndices)
310     Цикл — for (std::uint16_t ai = {}; ai < amCount; ++ai)
311       Если (amInputIndices[ai] == inputIndex)
312         Вызывает rbfAnimatedMapOutputIndices[pi].push_back(amOutputIndices[ai])
```

<a id="sym-53353"></a>

## dnac::DenormalizedData::populateMLOperationParameters

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DenormalizedData.h, строка 319 · function

```
void dnac::DenormalizedData::populateMLOperationParameters(const Reader * source)
```

AST · строки 319–332

```
320 Объявляет — const auto neuralNetCount = source->getNeuralNetworkCount();
321 Вызывает mlOperationParameters.resize(3)
322 Вызывает mlOperationParameters[0].resize(neuralNetCount)
323 Вызывает mlOperationParameters[1].resize(neuralNetCount)
324 Вызывает mlOperationParameters[2].resize(neuralNetCount)
325 Цикл — for (std::uint16_t i = {}; i < neuralNetCount; ++i)
326   Объявляет — const auto inputIndices = source->getNeuralNetworkInputIndices(i);
327   Объявляет — const auto outputIndices = source->getNeuralNetworkOutputIndices(i);
328   Вызывает mlOperationParameters[0][i].assign(inputIndices.begin(), inputIndices.end())
329   Вызывает mlOperationParameters[1][i].push_back(i)
330   Вызывает mlOperationParameters[2][i].assign(outputIndices.begin(), outputIndices.end())
```

<a id="sym-53354"></a>

## dnac::DenormalizedData::populateMLDependencyOperationSetIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DenormalizedData.h, строка 334 · function

```
void dnac::DenormalizedData::populateMLDependencyOperationSetIndices(const Reader * source)
```

AST · строки 334–344

```
335 Объявляет — const auto neuralNetCount = source->getNeuralNetworkCount();
336 Вызывает mlDependencyOperationSetIndices.resize(3)
338 Вызывает mlDependencyOperationSetIndices[1].resize(neuralNetCount)
339 Вызывает mlDependencyOperationSetIndices[2].resize(neuralNetCount)
340 Цикл — for (std::uint16_t i = {}; i < neuralNetCount; ++i)
341   Вызывает mlDependencyOperationSetIndices[1][i].push_back(0)
342   Вызывает mlDependencyOperationSetIndices[2][i].push_back(1)
```

<a id="sym-53355"></a>

## dnac::DenormalizedData::populateMLDependencyOperationIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/DenormalizedData.h, строка 346 · function

```
void dnac::DenormalizedData::populateMLDependencyOperationIndices(const Reader * source)
```

AST · строки 346–356

```
347 Объявляет — const auto neuralNetCount = source->getNeuralNetworkCount();
348 Вызывает mlDependencyOperationIndices.resize(3)
350 Вызывает mlDependencyOperationIndices[1].resize(neuralNetCount)
351 Вызывает mlDependencyOperationIndices[2].resize(neuralNetCount)
352 Цикл — for (std::uint16_t i = {}; i < neuralNetCount; ++i)
353   Вызывает mlDependencyOperationIndices[1][i].push_back(i)
354   Вызывает mlDependencyOperationIndices[2][i].push_back(i)
```

<a id="sym-53356"></a>

## dnac::LODConstraint::LODConstraint

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODConstraint.cpp, строка 20 · function

```
dnac::LODConstraint::LODConstraint(std::uint16_t maxLOD,std::uint16_t minLOD,MemoryResource * memRes)
```

AST · строки 20–25

```
20 Инициализирует — : lods{memRes}
22 Вызывает assert(maxLOD <= minLOD)
23 Вызывает lods.resize(static_cast<std::size_t>(minLOD - maxLOD) + 1ul)
24 Вызывает std::iota(lods.begin(), lods.end(), maxLOD)
```

<a id="sym-53357"></a>

## dnac::LODConstraint::LODConstraint

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODConstraint.cpp, строка 27 · function

```
dnac::LODConstraint::LODConstraint(ConstArrayView<std::uint16_t> lods_,MemoryResource * memRes)
```

AST · строки 27–30

```
27 Инициализирует — : lods{lods_.begin(), lods_.end(), memRes}
29 Вызывает std::sort(lods.begin(), lods.end())
```

<a id="sym-53358"></a>

## dnac::LODConstraint::hasImpactOn

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODConstraint.cpp, строка 32 · function

```
bool dnac::LODConstraint::hasImpactOn(std::uint16_t lodCount) const
```

AST · строки 32–38

```
33 Объявляет — std::uint16_t lod = {};
34 Цикл — for (auto it = lods.begin(); (it != lods.end()) && (lod < lodCount); ++it)
35   Записывает в lod значение static_cast<std::uint16_t>(lod + static_cast<std::uint16_t>(lod == *it))
37 Возвращает (lod != lodCount)
```

<a id="sym-53359"></a>

## dnac::LODConstraint::getMaxLOD

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODConstraint.cpp, строка 40 · function

```
std::uint16_t dnac::LODConstraint::getMaxLOD() const
```

AST · строки 40–42

```
41 Возвращает (lods.empty() ? std::uint16_t{} : lods.front())
```

<a id="sym-53360"></a>

## dnac::LODConstraint::getMinLOD

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODConstraint.cpp, строка 44 · function

```
std::uint16_t dnac::LODConstraint::getMinLOD() const
```

AST · строки 44–46

```
45 Возвращает (lods.empty() ? std::uint16_t{} : lods.back())
```

<a id="sym-53361"></a>

## dnac::LODConstraint::getLODCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODConstraint.cpp, строка 48 · function

```
std::uint16_t dnac::LODConstraint::getLODCount() const
```

AST · строки 48–50

```
49 Возвращает static_cast<std::uint16_t>(lods.size())
```

<a id="sym-53362"></a>

## dnac::LODConstraint::clampTo

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODConstraint.cpp, строка 52 · function

```
void dnac::LODConstraint::clampTo(std::uint16_t lodCount)
```

AST · строки 52–54

```
53 Вызывает extd::filter(lods, [lodCount](std::uint16_t lod, std::size_t /*unused*/) { return lod < lodCount; })
```

<a id="sym-53363"></a>

## dnac::LODConstraint::clampTo::__anonafac1b340102

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODConstraint.cpp, строка 53 · function

```
dnac::LODConstraint::clampTo::__anonafac1b340102(std::uint16_t lod, std::size_t )
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — [lodCount]
53 Возвращает lod < lodCount
```

<a id="sym-53364"></a>

## dnac::LODConstraint::applyTo

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODConstraint.cpp, строка 56 · function

```
void dnac::LODConstraint::applyTo(Vector<std::uint16_t> & unconstrainedLODs) const
```

AST · строки 56–58

```
57 Вызывает extd::filter(unconstrainedLODs, extd::byPosition(lods))
```

<a id="sym-53365"></a>

## dnac::LODConstraint::applyTo

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODConstraint.cpp, строка 60 · function

```
void dnac::LODConstraint::applyTo(DynArray<std::uint16_t> & unconstrainedLODs) const
```

AST · строки 60–62

```
61 Вызывает extd::filter(unconstrainedLODs, extd::byPosition(lods))
```

<a id="sym-53366"></a>

## dnac::LODConstraint::LODConstraint

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODConstraint.h, строка 13 · prototype

```
dnac::LODConstraint::LODConstraint(std::uint16_t maxLOD,std::uint16_t minLOD,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0054.md#sym-53356)

<a id="sym-53367"></a>

## dnac::LODConstraint::LODConstraint

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODConstraint.h, строка 14 · prototype

```
dnac::LODConstraint::LODConstraint(ConstArrayView<std::uint16_t> lods,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0054.md#sym-53357)

<a id="sym-53368"></a>

## dnac::LODConstraint::hasImpactOn

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODConstraint.h, строка 16 · prototype

```
bool dnac::LODConstraint::hasImpactOn(std::uint16_t lodCount) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53358)

<a id="sym-53369"></a>

## dnac::LODConstraint::getMaxLOD

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODConstraint.h, строка 17 · prototype

```
std::uint16_t dnac::LODConstraint::getMaxLOD() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53359)

<a id="sym-53370"></a>

## dnac::LODConstraint::getMinLOD

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODConstraint.h, строка 18 · prototype

```
std::uint16_t dnac::LODConstraint::getMinLOD() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53360)

<a id="sym-53371"></a>

## dnac::LODConstraint::getLODCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODConstraint.h, строка 19 · prototype

```
std::uint16_t dnac::LODConstraint::getLODCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53361)

<a id="sym-53372"></a>

## dnac::LODConstraint::clampTo

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODConstraint.h, строка 20 · prototype

```
void dnac::LODConstraint::clampTo(std::uint16_t lodCount)
```

[Разбор связанной реализации](symbols-0054.md#sym-53362)

<a id="sym-53373"></a>

## dnac::LODConstraint::applyTo

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODConstraint.h, строка 21 · prototype

```
void dnac::LODConstraint::applyTo(Vector<std::uint16_t> & unconstrainedLODs) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53364)

<a id="sym-53374"></a>

## dnac::LODConstraint::applyTo

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODConstraint.h, строка 22 · prototype

```
void dnac::LODConstraint::applyTo(DynArray<std::uint16_t> & unconstrainedLODs) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53365)

<a id="sym-53375"></a>

## dnac::LODMapping::LODMapping

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.cpp, строка 23 · function

```
dnac::LODMapping::LODMapping(MemoryResource * memRes_)
```

AST · строки 23–26

```
23 Инициализирует — : lods{memRes_}, indices{memRes_}
25 Пустое тело функции.
```

<a id="sym-53376"></a>

## dnac::LODMapping::getLODCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.cpp, строка 28 · function

```
std::uint16_t dnac::LODMapping::getLODCount() const
```

AST · строки 28–30

```
29 Возвращает static_cast<std::uint16_t>(lods.size())
```

<a id="sym-53377"></a>

## dnac::LODMapping::resetIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.cpp, строка 32 · function

```
void dnac::LODMapping::resetIndices()
```

Передаёт управление indices.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–34

```
33 Вызывает indices.clear()
```

<a id="sym-53378"></a>

## dnac::LODMapping::resetLODs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.cpp, строка 36 · function

```
void dnac::LODMapping::resetLODs()
```

Передаёт управление lods.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–38

```
37 Вызывает lods.clear()
```

<a id="sym-53379"></a>

## dnac::LODMapping::reset

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.cpp, строка 40 · function

```
void dnac::LODMapping::reset()
```

AST · строки 40–43

```
41 Вызывает lods.clear()
42 Вызывает indices.clear()
```

<a id="sym-53380"></a>

## dnac::LODMapping::setLODCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.cpp, строка 45 · function

```
void dnac::LODMapping::setLODCount(std::uint16_t lodCount)
```

AST · строки 45–49

```
46 Вызывает reset()
47 Вызывает lods.resize(lodCount)
48 Вызывает indices.resize(lodCount)
```

<a id="sym-53381"></a>

## dnac::LODMapping::discardLODs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.cpp, строка 51 · function

```
void dnac::LODMapping::discardLODs(const LODConstraint & lodConstraint)
```

AST · строки 51–54

```
52 Вызывает lodConstraint.applyTo(lods)
53 Вызывает cleanupIndices()
```

<a id="sym-53382"></a>

## dnac::LODMapping::cleanupIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.cpp, строка 56 · function

```
void dnac::LODMapping::cleanupIndices()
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

<a id="sym-53383"></a>

## dnac::LODMapping::getIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.cpp, строка 70 · function

```
ConstArrayView<std::uint16_t> dnac::LODMapping::getIndices(std::uint16_t lod) const
```

AST · строки 70–77

```
71 Если (lod >= lods.size())
72   Возвращает {}
74 Вызывает assert(lods[lod] < indices.size())
75 Объявляет — const auto it = extd::advanced(indices.cbegin(), lods[lod]);
76 Возвращает (it == indices.cend() ? ConstArrayView<std::uint16_t>{} : ConstArrayView<std::uint16_t>{it->data(), it->size()})
```

<a id="sym-53384"></a>

## dnac::LODMapping::getIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.cpp, строка 79 · function

```
std::uint16_t dnac::LODMapping::getIndexListCount() const
```

AST · строки 79–81

```
80 Возвращает static_cast<std::uint16_t>(indices.size())
```

<a id="sym-53385"></a>

## dnac::LODMapping::clearIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.cpp, строка 83 · function

```
void dnac::LODMapping::clearIndices(std::uint16_t index)
```

AST · строки 83–89

```
84 Если (index < indices.size())
85   Вызывает indices[index].clear()
86 Иначе
87   Вызывает indices.resize(index + 1ul)
```

<a id="sym-53386"></a>

## dnac::LODMapping::addIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.cpp, строка 91 · function

```
void dnac::LODMapping::addIndices(std::uint16_t index,const std::uint16_t * source,std::uint16_t count)
```

AST · строки 91–97

```
92 Если (index >= indices.size())
93   Вызывает indices.resize(index + 1ul)
95 Вызывает indices[index].reserve(indices[index].size() + count)
96 Вызывает indices[index].insert(indices[index].end(), source, source + count)
```

<a id="sym-53387"></a>

## dnac::LODMapping::mapIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.cpp, строка 99 · function

```
void dnac::LODMapping::mapIndices(std::function<std::uint16_t (std::uint16_t)> mapper)
```

AST · строки 99–105

```
100 Перебор — for (auto& row : indices)
101   Перебор — for (auto& value : row)
102     Записывает в value значение mapper(value)
```

<a id="sym-53388"></a>

## dnac::LODMapping::filterIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.cpp, строка 107 · function

```
void dnac::LODMapping::filterIndices(std::function<bool (std::uint16_t)> filterer)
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

<a id="sym-53389"></a>

## dnac::LODMapping::sortIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.cpp, строка 119 · function

```
void dnac::LODMapping::sortIndices()
```

AST · строки 119–123

```
120 Перебор — for (auto& row : indices)
121   Вызывает std::sort(row.begin(), row.end())
```

<a id="sym-53390"></a>

## dnac::LODMapping::associateLODWithIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.cpp, строка 125 · function

```
void dnac::LODMapping::associateLODWithIndices(std::uint16_t lod,std::uint16_t index)
```

AST · строки 125–133

```
126 Если (lod >= lods.size())
127   Вызывает lods.resize(lod + 1ul)
129 Если (index >= indices.size())
130   Вызывает indices.resize(index + 1ul)
132 Записывает в lods[lod] значение index
```

<a id="sym-53391"></a>

## dnac::LODMapping::getCombinedDistinctIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.cpp, строка 135 · function

```
UnorderedSet<std::uint16_t> dnac::LODMapping::getCombinedDistinctIndices(MemoryResource * memRes) const
```

AST · строки 135–141

```
136 Объявляет — UnorderedSet<std::uint16_t> distinctIndices{memRes};
137 Перебор — for (const auto& row : indices)
138   Вызывает distinctIndices.insert(row.begin(), row.end())
140 Возвращает distinctIndices
```

<a id="sym-53392"></a>

## dnac::LODMapping::LODMapping

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.h, строка 24 · prototype

```
dnac::LODMapping::LODMapping(MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0054.md#sym-53375)

<a id="sym-53393"></a>

## dnac::LODMapping::getLODCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.h, строка 26 · prototype

```
std::uint16_t dnac::LODMapping::getLODCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53376)

<a id="sym-53394"></a>

## dnac::LODMapping::resetIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.h, строка 27 · prototype

```
void dnac::LODMapping::resetIndices()
```

[Разбор связанной реализации](symbols-0054.md#sym-53377)

<a id="sym-53395"></a>

## dnac::LODMapping::resetLODs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.h, строка 28 · prototype

```
void dnac::LODMapping::resetLODs()
```

[Разбор связанной реализации](symbols-0054.md#sym-53378)

<a id="sym-53396"></a>

## dnac::LODMapping::reset

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.h, строка 29 · prototype

```
void dnac::LODMapping::reset()
```

[Разбор связанной реализации](symbols-0054.md#sym-53379)

<a id="sym-53397"></a>

## dnac::LODMapping::setLODCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.h, строка 30 · prototype

```
void dnac::LODMapping::setLODCount(std::uint16_t lodCount)
```

[Разбор связанной реализации](symbols-0054.md#sym-53380)

<a id="sym-53398"></a>

## dnac::LODMapping::discardLODs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.h, строка 31 · prototype

```
void dnac::LODMapping::discardLODs(const LODConstraint & lodConstraint)
```

[Разбор связанной реализации](symbols-0054.md#sym-53381)

<a id="sym-53399"></a>

## dnac::LODMapping::getIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.h, строка 32 · prototype

```
ConstArrayView<std::uint16_t> dnac::LODMapping::getIndices(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53383)

<a id="sym-53400"></a>

## dnac::LODMapping::getIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.h, строка 33 · prototype

```
std::uint16_t dnac::LODMapping::getIndexListCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53384)

<a id="sym-53401"></a>

## dnac::LODMapping::clearIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.h, строка 34 · prototype

```
void dnac::LODMapping::clearIndices(std::uint16_t index)
```

[Разбор связанной реализации](symbols-0054.md#sym-53385)

<a id="sym-53402"></a>

## dnac::LODMapping::addIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.h, строка 35 · prototype

```
void dnac::LODMapping::addIndices(std::uint16_t index,const std::uint16_t * source,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0054.md#sym-53386)

<a id="sym-53403"></a>

## dnac::LODMapping::addIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.h, строка 38 · function

```
void dnac::LODMapping::addIndices(std::uint16_t index,TIterator begin,TIterator end)
```

AST · строки 38–44

```
39 Если (index >= indices.size())
40   Вызывает indices.resize(index + 1ul)
42 Вызывает indices[index].reserve(indices[index].size() + static_cast<std::size_t>(std::distance(begin, end)))
43 Вызывает indices[index].insert(indices[index].end(), begin, end)
```

<a id="sym-53404"></a>

## dnac::LODMapping::associateLODWithIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.h, строка 46 · prototype

```
void dnac::LODMapping::associateLODWithIndices(std::uint16_t lod,std::uint16_t index)
```

[Разбор связанной реализации](symbols-0054.md#sym-53390)

<a id="sym-53405"></a>

## dnac::LODMapping::mapIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.h, строка 47 · prototype

```
void dnac::LODMapping::mapIndices(std::function<std::uint16_t (std::uint16_t)> mapper)
```

[Разбор связанной реализации](symbols-0054.md#sym-53387)

<a id="sym-53406"></a>

## dnac::LODMapping::filterIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.h, строка 48 · prototype

```
void dnac::LODMapping::filterIndices(std::function<bool (std::uint16_t)> filterer)
```

[Разбор связанной реализации](symbols-0054.md#sym-53388)

<a id="sym-53407"></a>

## dnac::LODMapping::sortIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.h, строка 49 · prototype

```
void dnac::LODMapping::sortIndices()
```

[Разбор связанной реализации](symbols-0054.md#sym-53389)

<a id="sym-53408"></a>

## dnac::LODMapping::getCombinedDistinctIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.h, строка 50 · prototype

```
UnorderedSet<std::uint16_t> dnac::LODMapping::getCombinedDistinctIndices(MemoryResource * memRes) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53391)

<a id="sym-53409"></a>

## dnac::LODMapping::cleanupIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/LODMapping.h, строка 53 · prototype

```
void dnac::LODMapping::cleanupIndices()
```

[Разбор связанной реализации](symbols-0054.md#sym-53382)

<a id="sym-53410"></a>

## dnac::ReaderImpl::ReaderImpl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 26 · prototype

```
dnac::ReaderImpl::ReaderImpl(MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0054.md#sym-53593)

<a id="sym-53411"></a>

## dnac::ReaderImpl::getFileFormatGeneration

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 29 · prototype

```
std::uint16_t dnac::ReaderImpl::getFileFormatGeneration() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53594)

Комментарий исходника

```
HeaderReader methods
```

<a id="sym-53412"></a>

## dnac::ReaderImpl::getFileFormatVersion

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 30 · prototype

```
std::uint16_t dnac::ReaderImpl::getFileFormatVersion() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53595)

<a id="sym-53413"></a>

## dnac::ReaderImpl::getName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 33 · prototype

```
StringView dnac::ReaderImpl::getName() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53596)

Комментарий исходника

```
DescriptorReader methods
```

<a id="sym-53414"></a>

## dnac::ReaderImpl::getArchetype

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 34 · prototype

```
Archetype dnac::ReaderImpl::getArchetype() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53597)

<a id="sym-53415"></a>

## dnac::ReaderImpl::getGender

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 35 · prototype

```
Gender dnac::ReaderImpl::getGender() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53598)

<a id="sym-53416"></a>

## dnac::ReaderImpl::getAge

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 36 · prototype

```
std::uint16_t dnac::ReaderImpl::getAge() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53599)

<a id="sym-53417"></a>

## dnac::ReaderImpl::getMetaDataCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 37 · prototype

```
std::uint32_t dnac::ReaderImpl::getMetaDataCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53600)

<a id="sym-53418"></a>

## dnac::ReaderImpl::getMetaDataKey

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 38 · prototype

```
StringView dnac::ReaderImpl::getMetaDataKey(std::uint32_t index) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53601)

<a id="sym-53419"></a>

## dnac::ReaderImpl::getMetaDataValue

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 39 · prototype

```
StringView dnac::ReaderImpl::getMetaDataValue(const char * key) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53602)

<a id="sym-53420"></a>

## dnac::ReaderImpl::getTranslationUnit

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 40 · prototype

```
TranslationUnit dnac::ReaderImpl::getTranslationUnit() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53603)

<a id="sym-53421"></a>

## dnac::ReaderImpl::getRotationUnit

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 41 · prototype

```
RotationUnit dnac::ReaderImpl::getRotationUnit() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53604)

<a id="sym-53422"></a>

## dnac::ReaderImpl::getCoordinateSystem

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 42 · prototype

```
CoordinateSystem dnac::ReaderImpl::getCoordinateSystem() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53605)

<a id="sym-53423"></a>

## dnac::ReaderImpl::getRotationSequence

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 43 · prototype

```
RotationSequence dnac::ReaderImpl::getRotationSequence() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53606)

<a id="sym-53424"></a>

## dnac::ReaderImpl::getRotationSign

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 44 · prototype

```
RotationSign dnac::ReaderImpl::getRotationSign() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53607)

<a id="sym-53425"></a>

## dnac::ReaderImpl::getFaceWindingOrder

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 45 · prototype

```
FaceWindingOrder dnac::ReaderImpl::getFaceWindingOrder() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53608)

<a id="sym-53426"></a>

## dnac::ReaderImpl::getLODCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 46 · prototype

```
std::uint16_t dnac::ReaderImpl::getLODCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53609)

<a id="sym-53427"></a>

## dnac::ReaderImpl::getDBMaxLOD

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 47 · prototype

```
std::uint16_t dnac::ReaderImpl::getDBMaxLOD() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53610)

<a id="sym-53428"></a>

## dnac::ReaderImpl::getDBComplexity

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 48 · prototype

```
StringView dnac::ReaderImpl::getDBComplexity() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53611)

<a id="sym-53429"></a>

## dnac::ReaderImpl::getDBName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 49 · prototype

```
StringView dnac::ReaderImpl::getDBName() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53612)

<a id="sym-53430"></a>

## dnac::ReaderImpl::getGUIControlCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 52 · prototype

```
std::uint16_t dnac::ReaderImpl::getGUIControlCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53613)

Комментарий исходника

```
DefinitionReader methods
```

<a id="sym-53431"></a>

## dnac::ReaderImpl::getGUIControlName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 53 · prototype

```
StringView dnac::ReaderImpl::getGUIControlName(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53614)

<a id="sym-53432"></a>

## dnac::ReaderImpl::getRawControlCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 54 · prototype

```
std::uint16_t dnac::ReaderImpl::getRawControlCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53615)

<a id="sym-53433"></a>

## dnac::ReaderImpl::getRawControlName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 55 · prototype

```
StringView dnac::ReaderImpl::getRawControlName(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53616)

<a id="sym-53434"></a>

## dnac::ReaderImpl::getJointCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 56 · prototype

```
std::uint16_t dnac::ReaderImpl::getJointCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53617)

<a id="sym-53435"></a>

## dnac::ReaderImpl::getJointName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 57 · prototype

```
StringView dnac::ReaderImpl::getJointName(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53618)

<a id="sym-53436"></a>

## dnac::ReaderImpl::getJointIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 58 · prototype

```
std::uint16_t dnac::ReaderImpl::getJointIndexListCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53619)

<a id="sym-53437"></a>

## dnac::ReaderImpl::getJointIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 59 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getJointIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53620)

<a id="sym-53438"></a>

## dnac::ReaderImpl::getJointParentIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 60 · prototype

```
std::uint16_t dnac::ReaderImpl::getJointParentIndex(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53621)

<a id="sym-53439"></a>

## dnac::ReaderImpl::getBlendShapeChannelCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 61 · prototype

```
std::uint16_t dnac::ReaderImpl::getBlendShapeChannelCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53622)

<a id="sym-53440"></a>

## dnac::ReaderImpl::getBlendShapeChannelName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 62 · prototype

```
StringView dnac::ReaderImpl::getBlendShapeChannelName(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53623)

<a id="sym-53441"></a>

## dnac::ReaderImpl::getBlendShapeChannelIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 63 · prototype

```
std::uint16_t dnac::ReaderImpl::getBlendShapeChannelIndexListCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53624)

<a id="sym-53442"></a>

## dnac::ReaderImpl::getBlendShapeChannelIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 64 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getBlendShapeChannelIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53625)

<a id="sym-53443"></a>

## dnac::ReaderImpl::getAnimatedMapCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 65 · prototype

```
std::uint16_t dnac::ReaderImpl::getAnimatedMapCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53626)

<a id="sym-53444"></a>

## dnac::ReaderImpl::getAnimatedMapName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 66 · prototype

```
StringView dnac::ReaderImpl::getAnimatedMapName(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53627)

<a id="sym-53445"></a>

## dnac::ReaderImpl::getAnimatedMapIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 67 · prototype

```
std::uint16_t dnac::ReaderImpl::getAnimatedMapIndexListCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53628)

<a id="sym-53446"></a>

## dnac::ReaderImpl::getAnimatedMapIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 68 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getAnimatedMapIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53629)

<a id="sym-53447"></a>

## dnac::ReaderImpl::getMeshCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 69 · prototype

```
std::uint16_t dnac::ReaderImpl::getMeshCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53630)

<a id="sym-53448"></a>

## dnac::ReaderImpl::getMeshName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 70 · prototype

```
StringView dnac::ReaderImpl::getMeshName(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53631)

<a id="sym-53449"></a>

## dnac::ReaderImpl::getMeshIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 71 · prototype

```
std::uint16_t dnac::ReaderImpl::getMeshIndexListCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53632)

<a id="sym-53450"></a>

## dnac::ReaderImpl::getMeshIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 72 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getMeshIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53633)

<a id="sym-53451"></a>

## dnac::ReaderImpl::getMeshBlendShapeChannelMappingCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 73 · prototype

```
std::uint16_t dnac::ReaderImpl::getMeshBlendShapeChannelMappingCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53634)

<a id="sym-53452"></a>

## dnac::ReaderImpl::getMeshBlendShapeChannelMapping

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 74 · prototype

```
MeshBlendShapeChannelMapping dnac::ReaderImpl::getMeshBlendShapeChannelMapping(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53635)

<a id="sym-53453"></a>

## dnac::ReaderImpl::getMeshBlendShapeChannelMappingIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 75 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getMeshBlendShapeChannelMappingIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53636)

<a id="sym-53454"></a>

## dnac::ReaderImpl::getNeutralJointTranslation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 76 · prototype

```
Vector3 dnac::ReaderImpl::getNeutralJointTranslation(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53637)

<a id="sym-53455"></a>

## dnac::ReaderImpl::getNeutralJointTranslationXs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 77 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getNeutralJointTranslationXs() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53638)

<a id="sym-53456"></a>

## dnac::ReaderImpl::getNeutralJointTranslationYs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 78 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getNeutralJointTranslationYs() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53639)

<a id="sym-53457"></a>

## dnac::ReaderImpl::getNeutralJointTranslationZs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 79 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getNeutralJointTranslationZs() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53640)

<a id="sym-53458"></a>

## dnac::ReaderImpl::getNeutralJointRotation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 80 · prototype

```
Vector3 dnac::ReaderImpl::getNeutralJointRotation(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53641)

<a id="sym-53459"></a>

## dnac::ReaderImpl::getNeutralJointRotationXs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 81 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getNeutralJointRotationXs() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53642)

<a id="sym-53460"></a>

## dnac::ReaderImpl::getNeutralJointRotationYs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 82 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getNeutralJointRotationYs() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53643)

<a id="sym-53461"></a>

## dnac::ReaderImpl::getNeutralJointRotationZs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 83 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getNeutralJointRotationZs() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53644)

<a id="sym-53462"></a>

## dnac::ReaderImpl::getGUIToRawInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 86 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getGUIToRawInputIndices() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53645)

Комментарий исходника

```
BehaviorReader methods
```

<a id="sym-53463"></a>

## dnac::ReaderImpl::getGUIToRawOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 87 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getGUIToRawOutputIndices() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53646)

<a id="sym-53464"></a>

## dnac::ReaderImpl::getGUIToRawFromValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 88 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getGUIToRawFromValues() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53647)

<a id="sym-53465"></a>

## dnac::ReaderImpl::getGUIToRawToValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 89 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getGUIToRawToValues() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53648)

<a id="sym-53466"></a>

## dnac::ReaderImpl::getGUIToRawSlopeValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 90 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getGUIToRawSlopeValues() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53649)

<a id="sym-53467"></a>

## dnac::ReaderImpl::getGUIToRawCutValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 91 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getGUIToRawCutValues() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53650)

<a id="sym-53468"></a>

## dnac::ReaderImpl::getPSDCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 92 · prototype

```
std::uint16_t dnac::ReaderImpl::getPSDCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53651)

<a id="sym-53469"></a>

## dnac::ReaderImpl::getPSDRowIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 93 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getPSDRowIndices() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53652)

<a id="sym-53470"></a>

## dnac::ReaderImpl::getPSDColumnIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 94 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getPSDColumnIndices() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53653)

<a id="sym-53471"></a>

## dnac::ReaderImpl::getPSDValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 95 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getPSDValues() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53654)

<a id="sym-53472"></a>

## dnac::ReaderImpl::getJointRowCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 96 · prototype

```
std::uint16_t dnac::ReaderImpl::getJointRowCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53655)

<a id="sym-53473"></a>

## dnac::ReaderImpl::getJointColumnCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 97 · prototype

```
std::uint16_t dnac::ReaderImpl::getJointColumnCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53656)

<a id="sym-53474"></a>

## dnac::ReaderImpl::getJointVariableAttributeIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 98 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getJointVariableAttributeIndices(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53657)

<a id="sym-53475"></a>

## dnac::ReaderImpl::getJointGroupCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 99 · prototype

```
std::uint16_t dnac::ReaderImpl::getJointGroupCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53658)

<a id="sym-53476"></a>

## dnac::ReaderImpl::getJointGroupLODs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 100 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getJointGroupLODs(std::uint16_t jointGroupIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53659)

<a id="sym-53477"></a>

## dnac::ReaderImpl::getJointGroupInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 101 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getJointGroupInputIndices(std::uint16_t jointGroupIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53660)

<a id="sym-53478"></a>

## dnac::ReaderImpl::getJointGroupOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 102 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getJointGroupOutputIndices(std::uint16_t jointGroupIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53661)

<a id="sym-53479"></a>

## dnac::ReaderImpl::getJointGroupValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 103 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getJointGroupValues(std::uint16_t jointGroupIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53662)

<a id="sym-53480"></a>

## dnac::ReaderImpl::getJointGroupJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 104 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getJointGroupJointIndices(std::uint16_t jointGroupIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53663)

<a id="sym-53481"></a>

## dnac::ReaderImpl::getBlendShapeChannelLODs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 105 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getBlendShapeChannelLODs() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53664)

<a id="sym-53482"></a>

## dnac::ReaderImpl::getBlendShapeChannelOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 106 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getBlendShapeChannelOutputIndices() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53666)

<a id="sym-53483"></a>

## dnac::ReaderImpl::getBlendShapeChannelInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 107 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getBlendShapeChannelInputIndices() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53665)

<a id="sym-53484"></a>

## dnac::ReaderImpl::getAnimatedMapLODs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 108 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getAnimatedMapLODs() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53667)

<a id="sym-53485"></a>

## dnac::ReaderImpl::getAnimatedMapInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 109 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getAnimatedMapInputIndices() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53668)

<a id="sym-53486"></a>

## dnac::ReaderImpl::getAnimatedMapOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 110 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getAnimatedMapOutputIndices() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53669)

<a id="sym-53487"></a>

## dnac::ReaderImpl::getAnimatedMapFromValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 111 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getAnimatedMapFromValues() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53670)

<a id="sym-53488"></a>

## dnac::ReaderImpl::getAnimatedMapToValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 112 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getAnimatedMapToValues() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53671)

<a id="sym-53489"></a>

## dnac::ReaderImpl::getAnimatedMapSlopeValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 113 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getAnimatedMapSlopeValues() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53672)

<a id="sym-53490"></a>

## dnac::ReaderImpl::getAnimatedMapCutValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 114 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getAnimatedMapCutValues() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53673)

<a id="sym-53491"></a>

## dnac::ReaderImpl::getVertexPositionCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 117 · prototype

```
std::uint32_t dnac::ReaderImpl::getVertexPositionCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53674)

Комментарий исходника

```
GeometryReader methods
```

<a id="sym-53492"></a>

## dnac::ReaderImpl::getVertexPosition

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 118 · prototype

```
Position dnac::ReaderImpl::getVertexPosition(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53675)

<a id="sym-53493"></a>

## dnac::ReaderImpl::getVertexPositionXs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 119 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getVertexPositionXs(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53676)

<a id="sym-53494"></a>

## dnac::ReaderImpl::getVertexPositionYs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 120 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getVertexPositionYs(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53677)

<a id="sym-53495"></a>

## dnac::ReaderImpl::getVertexPositionZs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 121 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getVertexPositionZs(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53678)

<a id="sym-53496"></a>

## dnac::ReaderImpl::getVertexTextureCoordinateCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 122 · prototype

```
std::uint32_t dnac::ReaderImpl::getVertexTextureCoordinateCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53679)

<a id="sym-53497"></a>

## dnac::ReaderImpl::getVertexTextureCoordinate

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 123 · prototype

```
TextureCoordinate dnac::ReaderImpl::getVertexTextureCoordinate(std::uint16_t meshIndex,std::uint32_t textureCoordinateIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53680)

<a id="sym-53498"></a>

## dnac::ReaderImpl::getVertexTextureCoordinateUs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 124 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getVertexTextureCoordinateUs(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53681)

<a id="sym-53499"></a>

## dnac::ReaderImpl::getVertexTextureCoordinateVs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 125 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getVertexTextureCoordinateVs(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53682)

<a id="sym-53500"></a>

## dnac::ReaderImpl::getVertexNormalCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 126 · prototype

```
std::uint32_t dnac::ReaderImpl::getVertexNormalCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53683)

<a id="sym-53501"></a>

## dnac::ReaderImpl::getVertexNormal

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 127 · prototype

```
Normal dnac::ReaderImpl::getVertexNormal(std::uint16_t meshIndex,std::uint32_t normalIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53684)

<a id="sym-53502"></a>

## dnac::ReaderImpl::getVertexNormalXs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 128 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getVertexNormalXs(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53685)

<a id="sym-53503"></a>

## dnac::ReaderImpl::getVertexNormalYs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 129 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getVertexNormalYs(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53686)

<a id="sym-53504"></a>

## dnac::ReaderImpl::getVertexNormalZs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 130 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getVertexNormalZs(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53687)

<a id="sym-53505"></a>

## dnac::ReaderImpl::getFaceCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 131 · prototype

```
std::uint32_t dnac::ReaderImpl::getFaceCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53688)

<a id="sym-53506"></a>

## dnac::ReaderImpl::getFaceVertexLayoutIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 132 · prototype

```
ConstArrayView<std::uint32_t> dnac::ReaderImpl::getFaceVertexLayoutIndices(std::uint16_t meshIndex,std::uint32_t faceIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53689)

<a id="sym-53507"></a>

## dnac::ReaderImpl::getVertexLayoutCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 133 · prototype

```
std::uint32_t dnac::ReaderImpl::getVertexLayoutCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53690)

<a id="sym-53508"></a>

## dnac::ReaderImpl::getVertexLayout

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 134 · prototype

```
VertexLayout dnac::ReaderImpl::getVertexLayout(std::uint16_t meshIndex,std::uint32_t layoutIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53691)

<a id="sym-53509"></a>

## dnac::ReaderImpl::getVertexLayoutPositionIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 135 · prototype

```
ConstArrayView<std::uint32_t> dnac::ReaderImpl::getVertexLayoutPositionIndices(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53692)

<a id="sym-53510"></a>

## dnac::ReaderImpl::getVertexLayoutTextureCoordinateIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 136 · prototype

```
ConstArrayView<std::uint32_t> dnac::ReaderImpl::getVertexLayoutTextureCoordinateIndices(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53693)

<a id="sym-53511"></a>

## dnac::ReaderImpl::getVertexLayoutNormalIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 137 · prototype

```
ConstArrayView<std::uint32_t> dnac::ReaderImpl::getVertexLayoutNormalIndices(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53694)

<a id="sym-53512"></a>

## dnac::ReaderImpl::getMaximumInfluencePerVertex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 138 · prototype

```
std::uint16_t dnac::ReaderImpl::getMaximumInfluencePerVertex(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53695)

<a id="sym-53513"></a>

## dnac::ReaderImpl::getSkinWeightsCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 139 · prototype

```
std::uint32_t dnac::ReaderImpl::getSkinWeightsCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53696)

<a id="sym-53514"></a>

## dnac::ReaderImpl::getSkinWeightsValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 140 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getSkinWeightsValues(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53697)

<a id="sym-53515"></a>

## dnac::ReaderImpl::getSkinWeightsJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 141 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getSkinWeightsJointIndices(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53698)

<a id="sym-53516"></a>

## dnac::ReaderImpl::getBlendShapeTargetCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 142 · prototype

```
std::uint16_t dnac::ReaderImpl::getBlendShapeTargetCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53699)

<a id="sym-53517"></a>

## dnac::ReaderImpl::getBlendShapeChannelIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 143 · prototype

```
std::uint16_t dnac::ReaderImpl::getBlendShapeChannelIndex(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53700)

<a id="sym-53518"></a>

## dnac::ReaderImpl::getBlendShapeTargetDeltaCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 144 · prototype

```
std::uint32_t dnac::ReaderImpl::getBlendShapeTargetDeltaCount(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53701)

<a id="sym-53519"></a>

## dnac::ReaderImpl::getBlendShapeTargetDelta

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 145 · prototype

```
Delta dnac::ReaderImpl::getBlendShapeTargetDelta(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,std::uint32_t deltaIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53702)

<a id="sym-53520"></a>

## dnac::ReaderImpl::getBlendShapeTargetDeltaXs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 148 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getBlendShapeTargetDeltaXs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53703)

<a id="sym-53521"></a>

## dnac::ReaderImpl::getBlendShapeTargetDeltaYs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 149 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getBlendShapeTargetDeltaYs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53704)

<a id="sym-53522"></a>

## dnac::ReaderImpl::getBlendShapeTargetDeltaZs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 150 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getBlendShapeTargetDeltaZs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53705)

<a id="sym-53523"></a>

## dnac::ReaderImpl::getBlendShapeTargetVertexIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 151 · prototype

```
ConstArrayView<std::uint32_t> dnac::ReaderImpl::getBlendShapeTargetVertexIndices(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53706)

<a id="sym-53524"></a>

## dnac::ReaderImpl::getMLControlCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 154 · prototype

```
std::uint16_t dnac::ReaderImpl::getMLControlCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53707)

Комментарий исходника

```
MachineLearnedBehaviorReader methods
```

<a id="sym-53525"></a>

## dnac::ReaderImpl::getMLControlName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 155 · prototype

```
StringView dnac::ReaderImpl::getMLControlName(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53708)

<a id="sym-53526"></a>

## dnac::ReaderImpl::getNeuralNetworkCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 156 · prototype

```
std::uint16_t dnac::ReaderImpl::getNeuralNetworkCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53709)

<a id="sym-53527"></a>

## dnac::ReaderImpl::getNeuralNetworkIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 157 · prototype

```
std::uint16_t dnac::ReaderImpl::getNeuralNetworkIndexListCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53710)

<a id="sym-53528"></a>

## dnac::ReaderImpl::getNeuralNetworkIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 158 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getNeuralNetworkIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53711)

<a id="sym-53529"></a>

## dnac::ReaderImpl::getMeshRegionCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 159 · prototype

```
std::uint16_t dnac::ReaderImpl::getMeshRegionCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53712)

<a id="sym-53530"></a>

## dnac::ReaderImpl::getMeshRegionName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 160 · prototype

```
StringView dnac::ReaderImpl::getMeshRegionName(std::uint16_t meshIndex,std::uint16_t regionIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53713)

<a id="sym-53531"></a>

## dnac::ReaderImpl::getNeuralNetworkIndicesForMeshRegion

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 161 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getNeuralNetworkIndicesForMeshRegion(std::uint16_t meshIndex,std::uint16_t regionIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53714)

<a id="sym-53532"></a>

## dnac::ReaderImpl::getNeuralNetworkInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 163 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getNeuralNetworkInputIndices(std::uint16_t netIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53715)

<a id="sym-53533"></a>

## dnac::ReaderImpl::getNeuralNetworkOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 164 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getNeuralNetworkOutputIndices(std::uint16_t netIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53716)

<a id="sym-53534"></a>

## dnac::ReaderImpl::getNeuralNetworkLayerCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 165 · prototype

```
std::uint16_t dnac::ReaderImpl::getNeuralNetworkLayerCount(std::uint16_t netIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53717)

<a id="sym-53535"></a>

## dnac::ReaderImpl::getNeuralNetworkLayerActivationFunction

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 166 · prototype

```
ActivationFunction dnac::ReaderImpl::getNeuralNetworkLayerActivationFunction(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53718)

<a id="sym-53536"></a>

## dnac::ReaderImpl::getNeuralNetworkLayerActivationFunctionParameters

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 167 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getNeuralNetworkLayerActivationFunctionParameters(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53719)

<a id="sym-53537"></a>

## dnac::ReaderImpl::getNeuralNetworkLayerBiases

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 169 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getNeuralNetworkLayerBiases(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53720)

<a id="sym-53538"></a>

## dnac::ReaderImpl::getNeuralNetworkLayerWeights

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 170 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getNeuralNetworkLayerWeights(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53721)

<a id="sym-53539"></a>

## dnac::ReaderImpl::getRBFPoseCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 173 · prototype

```
std::uint16_t dnac::ReaderImpl::getRBFPoseCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53722)

Комментарий исходника

```
RBFBehaviorReader methods
```

<a id="sym-53540"></a>

## dnac::ReaderImpl::getRBFPoseName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 174 · prototype

```
StringView dnac::ReaderImpl::getRBFPoseName(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53723)

<a id="sym-53541"></a>

## dnac::ReaderImpl::getRBFPoseJointOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 175 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getRBFPoseJointOutputIndices(std::uint16_t poseIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53724)

<a id="sym-53542"></a>

## dnac::ReaderImpl::getRBFPoseBlendShapeChannelOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 176 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getRBFPoseBlendShapeChannelOutputIndices(std::uint16_t poseIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53725)

<a id="sym-53543"></a>

## dnac::ReaderImpl::getRBFPoseAnimatedMapOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 177 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getRBFPoseAnimatedMapOutputIndices(std::uint16_t poseIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53726)

<a id="sym-53544"></a>

## dnac::ReaderImpl::getRBFPoseJointOutputValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 178 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getRBFPoseJointOutputValues(std::uint16_t poseIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53727)

<a id="sym-53545"></a>

## dnac::ReaderImpl::getRBFPoseScale

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 179 · prototype

```
float dnac::ReaderImpl::getRBFPoseScale(std::uint16_t poseIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53728)

<a id="sym-53546"></a>

## dnac::ReaderImpl::getRBFPoseControlCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 180 · prototype

```
std::uint16_t dnac::ReaderImpl::getRBFPoseControlCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53729)

<a id="sym-53547"></a>

## dnac::ReaderImpl::getRBFPoseControlName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 181 · prototype

```
StringView dnac::ReaderImpl::getRBFPoseControlName(std::uint16_t poseControlIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53730)

<a id="sym-53548"></a>

## dnac::ReaderImpl::getRBFPoseInputControlIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 182 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getRBFPoseInputControlIndices(std::uint16_t poseIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53731)

<a id="sym-53549"></a>

## dnac::ReaderImpl::getRBFPoseOutputControlIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 183 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getRBFPoseOutputControlIndices(std::uint16_t poseIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53732)

<a id="sym-53550"></a>

## dnac::ReaderImpl::getRBFPoseOutputControlWeights

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 184 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getRBFPoseOutputControlWeights(std::uint16_t poseIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53733)

<a id="sym-53551"></a>

## dnac::ReaderImpl::getRBFSolverCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 185 · prototype

```
std::uint16_t dnac::ReaderImpl::getRBFSolverCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53734)

<a id="sym-53552"></a>

## dnac::ReaderImpl::getRBFSolverIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 186 · prototype

```
std::uint16_t dnac::ReaderImpl::getRBFSolverIndexListCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53735)

<a id="sym-53553"></a>

## dnac::ReaderImpl::getRBFSolverIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 187 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getRBFSolverIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53736)

<a id="sym-53554"></a>

## dnac::ReaderImpl::getRBFSolverName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 188 · prototype

```
StringView dnac::ReaderImpl::getRBFSolverName(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53737)

<a id="sym-53555"></a>

## dnac::ReaderImpl::getRBFSolverRawControlIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 189 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getRBFSolverRawControlIndices(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53738)

<a id="sym-53556"></a>

## dnac::ReaderImpl::getRBFSolverPoseIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 190 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getRBFSolverPoseIndices(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53739)

<a id="sym-53557"></a>

## dnac::ReaderImpl::getRBFSolverRawControlValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 191 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getRBFSolverRawControlValues(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53740)

<a id="sym-53558"></a>

## dnac::ReaderImpl::getRBFSolverType

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 192 · prototype

```
RBFSolverType dnac::ReaderImpl::getRBFSolverType(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53741)

<a id="sym-53559"></a>

## dnac::ReaderImpl::getRBFSolverRadius

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 193 · prototype

```
float dnac::ReaderImpl::getRBFSolverRadius(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53742)

<a id="sym-53560"></a>

## dnac::ReaderImpl::getRBFSolverAutomaticRadius

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 194 · prototype

```
AutomaticRadius dnac::ReaderImpl::getRBFSolverAutomaticRadius(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53743)

<a id="sym-53561"></a>

## dnac::ReaderImpl::getRBFSolverWeightThreshold

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 195 · prototype

```
float dnac::ReaderImpl::getRBFSolverWeightThreshold(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53744)

<a id="sym-53562"></a>

## dnac::ReaderImpl::getRBFSolverDistanceMethod

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 196 · prototype

```
RBFDistanceMethod dnac::ReaderImpl::getRBFSolverDistanceMethod(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53745)

<a id="sym-53563"></a>

## dnac::ReaderImpl::getRBFSolverNormalizeMethod

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 197 · prototype

```
RBFNormalizeMethod dnac::ReaderImpl::getRBFSolverNormalizeMethod(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53746)

<a id="sym-53564"></a>

## dnac::ReaderImpl::getRBFSolverFunctionType

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 198 · prototype

```
RBFFunctionType dnac::ReaderImpl::getRBFSolverFunctionType(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53747)

<a id="sym-53565"></a>

## dnac::ReaderImpl::getRBFSolverTwistAxis

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 199 · prototype

```
TwistAxis dnac::ReaderImpl::getRBFSolverTwistAxis(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53748)

<a id="sym-53566"></a>

## dnac::ReaderImpl::getJointTranslationRepresentation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 202 · prototype

```
TranslationRepresentation dnac::ReaderImpl::getJointTranslationRepresentation(std::uint16_t jointIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53749)

Комментарий исходника

```
JointBehaviorMetadataReader methods
```

<a id="sym-53567"></a>

## dnac::ReaderImpl::getJointRotationRepresentation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 203 · prototype

```
RotationRepresentation dnac::ReaderImpl::getJointRotationRepresentation(std::uint16_t jointIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53750)

<a id="sym-53568"></a>

## dnac::ReaderImpl::getJointScaleRepresentation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 204 · prototype

```
ScaleRepresentation dnac::ReaderImpl::getJointScaleRepresentation(std::uint16_t jointIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53751)

<a id="sym-53569"></a>

## dnac::ReaderImpl::getTwistCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 207 · prototype

```
std::uint16_t dnac::ReaderImpl::getTwistCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53752)

Комментарий исходника

```
TwistSwingBehaviorReader methods
```

<a id="sym-53570"></a>

## dnac::ReaderImpl::getTwistSetupTwistAxis

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 208 · prototype

```
TwistAxis dnac::ReaderImpl::getTwistSetupTwistAxis(std::uint16_t twistIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53753)

<a id="sym-53571"></a>

## dnac::ReaderImpl::getTwistInputControlIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 209 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getTwistInputControlIndices(std::uint16_t twistIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53754)

<a id="sym-53572"></a>

## dnac::ReaderImpl::getTwistOutputJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 210 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getTwistOutputJointIndices(std::uint16_t twistIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53755)

<a id="sym-53573"></a>

## dnac::ReaderImpl::getTwistBlendWeights

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 211 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getTwistBlendWeights(std::uint16_t twistIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53756)

<a id="sym-53574"></a>

## dnac::ReaderImpl::getSwingCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 212 · prototype

```
std::uint16_t dnac::ReaderImpl::getSwingCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53757)

<a id="sym-53575"></a>

## dnac::ReaderImpl::getSwingSetupTwistAxis

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 213 · prototype

```
TwistAxis dnac::ReaderImpl::getSwingSetupTwistAxis(std::uint16_t swingIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53758)

<a id="sym-53576"></a>

## dnac::ReaderImpl::getSwingInputControlIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 214 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getSwingInputControlIndices(std::uint16_t swingIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53759)

<a id="sym-53577"></a>

## dnac::ReaderImpl::getSwingOutputJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 215 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getSwingOutputJointIndices(std::uint16_t swingIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53760)

<a id="sym-53578"></a>

## dnac::ReaderImpl::getSwingBlendWeights

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 216 · prototype

```
ConstArrayView<float> dnac::ReaderImpl::getSwingBlendWeights(std::uint16_t swingIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53761)

<a id="sym-53579"></a>

## dnac::ReaderImpl::getMLTypeCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 219 · prototype

```
std::uint16_t dnac::ReaderImpl::getMLTypeCount() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53763)

Комментарий исходника

```
MachineLearnedBehaviorExtReader methods
```

<a id="sym-53580"></a>

## dnac::ReaderImpl::getMLOperationSetCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 220 · prototype

```
std::uint16_t dnac::ReaderImpl::getMLOperationSetCount(std::uint16_t mlTypeIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53764)

<a id="sym-53581"></a>

## dnac::ReaderImpl::getMLOperationCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 221 · prototype

```
std::uint16_t dnac::ReaderImpl::getMLOperationCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53765)

<a id="sym-53582"></a>

## dnac::ReaderImpl::getMLOperationType

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 222 · prototype

```
MachineLearnedBehaviorOperationType dnac::ReaderImpl::getMLOperationType(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53766)

<a id="sym-53583"></a>

## dnac::ReaderImpl::getMLOperationParameters

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 225 · prototype

```
ConstArrayView<std::uint32_t> dnac::ReaderImpl::getMLOperationParameters(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53767)

<a id="sym-53584"></a>

## dnac::ReaderImpl::getMLOperationDependencyOperationSetIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 228 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getMLOperationDependencyOperationSetIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53768)

<a id="sym-53585"></a>

## dnac::ReaderImpl::getMLOperationDependencyOperationIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 231 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getMLOperationDependencyOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53769)

<a id="sym-53586"></a>

## dnac::ReaderImpl::getMLOperationIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 234 · prototype

```
std::uint16_t dnac::ReaderImpl::getMLOperationIndexListCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53770)

<a id="sym-53587"></a>

## dnac::ReaderImpl::getMLOperationIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 235 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getMLOperationIndicesForLOD(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0054.md#sym-53771)

<a id="sym-53588"></a>

## dnac::ReaderImpl::getMLJointsInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 238 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getMLJointsInputIndices() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53772)

<a id="sym-53589"></a>

## dnac::ReaderImpl::getMLJointsOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 239 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getMLJointsOutputIndices() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53773)

<a id="sym-53590"></a>

## dnac::ReaderImpl::getMLJointsParameterKeys

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 240 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getMLJointsParameterKeys() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53774)

<a id="sym-53591"></a>

## dnac::ReaderImpl::getMLJointsParameterValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 241 · prototype

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getMLJointsParameterValues() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53775)

<a id="sym-53592"></a>

## dnac::ReaderImpl::isMLExtLoaded

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 247 · prototype

```
bool dnac::ReaderImpl::isMLExtLoaded() const
```

[Разбор связанной реализации](symbols-0054.md#sym-53762)

<a id="sym-53593"></a>

## dnac::ReaderImpl::ReaderImpl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 255 · function

```
dnac::ReaderImpl::ReaderImpl(MemoryResource * memRes_)
```

AST · строки 255–258

```
255 Инициализирует — : BaseImpl{memRes_}, cache{memRes_}
257 Пустое тело функции.
```

<a id="sym-53594"></a>

## dnac::ReaderImpl::getFileFormatGeneration

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 269 · function

```
std::uint16_t dnac::ReaderImpl::getFileFormatGeneration() const
```

AST · строки 269–271

```
270 Возвращает dna.version.generation
```

<a id="sym-53595"></a>

## dnac::ReaderImpl::getFileFormatVersion

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 274 · function

```
std::uint16_t dnac::ReaderImpl::getFileFormatVersion() const
```

AST · строки 274–276

```
275 Возвращает dna.version.version
```

<a id="sym-53596"></a>

## dnac::ReaderImpl::getName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 279 · function

```
StringView dnac::ReaderImpl::getName() const
```

AST · строки 279–281

```
280 Возвращает {dna.descriptor.name.data(), dna.descriptor.name.size()}
```

<a id="sym-53597"></a>

## dnac::ReaderImpl::getArchetype

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 284 · function

```
Archetype dnac::ReaderImpl::getArchetype() const
```

AST · строки 284–286

```
285 Возвращает static_cast<Archetype>(dna.descriptor.archetype)
```

<a id="sym-53598"></a>

## dnac::ReaderImpl::getGender

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 289 · function

```
Gender dnac::ReaderImpl::getGender() const
```

AST · строки 289–291

```
290 Возвращает static_cast<Gender>(dna.descriptor.gender)
```

<a id="sym-53599"></a>

## dnac::ReaderImpl::getAge

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 294 · function

```
std::uint16_t dnac::ReaderImpl::getAge() const
```

AST · строки 294–296

```
295 Возвращает dna.descriptor.age
```

<a id="sym-53600"></a>

## dnac::ReaderImpl::getMetaDataCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 299 · function

```
std::uint32_t dnac::ReaderImpl::getMetaDataCount() const
```

AST · строки 299–301

```
300 Возвращает static_cast<std::uint32_t>(dna.descriptor.metadata.size())
```

<a id="sym-53601"></a>

## dnac::ReaderImpl::getMetaDataKey

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 304 · function

```
StringView dnac::ReaderImpl::getMetaDataKey(std::uint32_t index) const
```

AST · строки 304–310

```
305 Если (index < dna.descriptor.metadata.size())
306   Объявляет — const auto& key = std::get<0>(dna.descriptor.metadata[index]);
307   Возвращает {key.data(), key.size()}
309 Возвращает {}
```

<a id="sym-53602"></a>

## dnac::ReaderImpl::getMetaDataValue

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 313 · function

```
StringView dnac::ReaderImpl::getMetaDataValue(const char * key) const
```

AST · строки 313–321

```
314 Перебор — for (const auto& data : dna.descriptor.metadata)
315   Если (std::get<0>(data) == key)
316     Объявляет — const auto& value = std::get<1>(data);
317     Возвращает {value.data(), value.size()}
320 Возвращает {}
```

<a id="sym-53603"></a>

## dnac::ReaderImpl::getTranslationUnit

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 324 · function

```
TranslationUnit dnac::ReaderImpl::getTranslationUnit() const
```

AST · строки 324–326

```
325 Возвращает static_cast<TranslationUnit>(dna.descriptor.translationUnit)
```

<a id="sym-53604"></a>

## dnac::ReaderImpl::getRotationUnit

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 329 · function

```
RotationUnit dnac::ReaderImpl::getRotationUnit() const
```

AST · строки 329–331

```
330 Возвращает static_cast<RotationUnit>(dna.descriptor.rotationUnit)
```

<a id="sym-53605"></a>

## dnac::ReaderImpl::getCoordinateSystem

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 334 · function

```
CoordinateSystem dnac::ReaderImpl::getCoordinateSystem() const
```

AST · строки 334–338

```
335 Возвращает {static_cast<Direction>(dna.descriptor.coordinateSystem.xAxis), static_cast<Direction>(dna.descriptor.coordinateSystem.yAxis), static_cast<Direction>(dna.descriptor.coordinateSystem.zAxis)}
```

<a id="sym-53606"></a>

## dnac::ReaderImpl::getRotationSequence

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 341 · function

```
RotationSequence dnac::ReaderImpl::getRotationSequence() const
```

AST · строки 341–343

```
342 Возвращает dna.descriptorExt.rotationSequence
```

<a id="sym-53607"></a>

## dnac::ReaderImpl::getRotationSign

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 346 · function

```
RotationSign dnac::ReaderImpl::getRotationSign() const
```

AST · строки 346–348

```
347 Возвращает dna.descriptorExt.rotationSign
```

<a id="sym-53608"></a>

## dnac::ReaderImpl::getFaceWindingOrder

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 351 · function

```
FaceWindingOrder dnac::ReaderImpl::getFaceWindingOrder() const
```

AST · строки 351–353

```
352 Возвращает dna.descriptorExt.faceWindingOrder
```

<a id="sym-53609"></a>

## dnac::ReaderImpl::getLODCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 356 · function

```
std::uint16_t dnac::ReaderImpl::getLODCount() const
```

AST · строки 356–358

```
357 Возвращает dna.descriptor.lodCount
```

<a id="sym-53610"></a>

## dnac::ReaderImpl::getDBMaxLOD

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 361 · function

```
std::uint16_t dnac::ReaderImpl::getDBMaxLOD() const
```

AST · строки 361–363

```
362 Возвращает dna.descriptor.maxLOD
```

<a id="sym-53611"></a>

## dnac::ReaderImpl::getDBComplexity

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 366 · function

```
StringView dnac::ReaderImpl::getDBComplexity() const
```

AST · строки 366–368

```
367 Возвращает {dna.descriptor.complexity.data(), dna.descriptor.complexity.size()}
```

<a id="sym-53612"></a>

## dnac::ReaderImpl::getDBName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 371 · function

```
StringView dnac::ReaderImpl::getDBName() const
```

AST · строки 371–373

```
372 Возвращает {dna.descriptor.dbName.data(), dna.descriptor.dbName.size()}
```

<a id="sym-53613"></a>

## dnac::ReaderImpl::getGUIControlCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 376 · function

```
std::uint16_t dnac::ReaderImpl::getGUIControlCount() const
```

AST · строки 376–378

```
377 Возвращает static_cast<std::uint16_t>(dna.definition.guiControlNames.size())
```

<a id="sym-53614"></a>

## dnac::ReaderImpl::getGUIControlName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 381 · function

```
StringView dnac::ReaderImpl::getGUIControlName(std::uint16_t index) const
```

AST · строки 381–387

```
382 Если (index < dna.definition.guiControlNames.size())
383   Объявляет — const auto& guiControlName = dna.definition.guiControlNames[index];
384   Возвращает {guiControlName.data(), guiControlName.size()}
386 Возвращает {}
```

<a id="sym-53615"></a>

## dnac::ReaderImpl::getRawControlCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 390 · function

```
std::uint16_t dnac::ReaderImpl::getRawControlCount() const
```

AST · строки 390–392

```
391 Возвращает static_cast<std::uint16_t>(dna.definition.rawControlNames.size())
```

<a id="sym-53616"></a>

## dnac::ReaderImpl::getRawControlName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 395 · function

```
StringView dnac::ReaderImpl::getRawControlName(std::uint16_t index) const
```

AST · строки 395–401

```
396 Если (index < dna.definition.rawControlNames.size())
397   Объявляет — const auto& rawControlName = dna.definition.rawControlNames[index];
398   Возвращает {rawControlName.data(), rawControlName.size()}
400 Возвращает {}
```

<a id="sym-53617"></a>

## dnac::ReaderImpl::getJointCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 404 · function

```
std::uint16_t dnac::ReaderImpl::getJointCount() const
```

AST · строки 404–406

```
405 Возвращает static_cast<std::uint16_t>(dna.definition.jointNames.size())
```

<a id="sym-53618"></a>

## dnac::ReaderImpl::getJointName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 409 · function

```
StringView dnac::ReaderImpl::getJointName(std::uint16_t index) const
```

AST · строки 409–415

```
410 Если (index < dna.definition.jointNames.size())
411   Объявляет — const auto& jointName = dna.definition.jointNames[index];
412   Возвращает {jointName.data(), jointName.size()}
414 Возвращает {}
```

<a id="sym-53619"></a>

## dnac::ReaderImpl::getJointIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 418 · function

```
std::uint16_t dnac::ReaderImpl::getJointIndexListCount() const
```

Возвращает результат dna.definition.lodJointMapping.getIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–420

```
419 Возвращает dna.definition.lodJointMapping.getIndexListCount()
```

<a id="sym-53620"></a>

## dnac::ReaderImpl::getJointIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 423 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getJointIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат dna.definition.lodJointMapping.getIndices с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–425

```
424 Возвращает dna.definition.lodJointMapping.getIndices(lod)
```

<a id="sym-53621"></a>

## dnac::ReaderImpl::getJointParentIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 428 · function

```
std::uint16_t dnac::ReaderImpl::getJointParentIndex(std::uint16_t index) const
```

AST · строки 428–433

```
429 Если (index < dna.definition.jointHierarchy.size())
430   Возвращает dna.definition.jointHierarchy[index]
432 Возвращает std::numeric_limits<std::uint16_t>::max()
```

<a id="sym-53622"></a>

## dnac::ReaderImpl::getBlendShapeChannelCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 436 · function

```
std::uint16_t dnac::ReaderImpl::getBlendShapeChannelCount() const
```

AST · строки 436–438

```
437 Возвращает static_cast<std::uint16_t>(dna.definition.blendShapeChannelNames.size())
```

<a id="sym-53623"></a>

## dnac::ReaderImpl::getBlendShapeChannelName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 441 · function

```
StringView dnac::ReaderImpl::getBlendShapeChannelName(std::uint16_t index) const
```

AST · строки 441–447

```
442 Если (index < dna.definition.blendShapeChannelNames.size())
443   Объявляет — const auto& blendShapeName = dna.definition.blendShapeChannelNames[index];
444   Возвращает {blendShapeName.data(), blendShapeName.size()}
446 Возвращает {}
```

<a id="sym-53624"></a>

## dnac::ReaderImpl::getBlendShapeChannelIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 450 · function

```
std::uint16_t dnac::ReaderImpl::getBlendShapeChannelIndexListCount() const
```

Возвращает результат dna.definition.lodBlendShapeMapping.getIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–452

```
451 Возвращает dna.definition.lodBlendShapeMapping.getIndexListCount()
```

<a id="sym-53625"></a>

## dnac::ReaderImpl::getBlendShapeChannelIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 455 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getBlendShapeChannelIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат dna.definition.lodBlendShapeMapping.getIndices с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–457

```
456 Возвращает dna.definition.lodBlendShapeMapping.getIndices(lod)
```

<a id="sym-53626"></a>

## dnac::ReaderImpl::getAnimatedMapCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 460 · function

```
std::uint16_t dnac::ReaderImpl::getAnimatedMapCount() const
```

AST · строки 460–462

```
461 Возвращает static_cast<std::uint16_t>(dna.definition.animatedMapNames.size())
```

<a id="sym-53627"></a>

## dnac::ReaderImpl::getAnimatedMapName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 465 · function

```
StringView dnac::ReaderImpl::getAnimatedMapName(std::uint16_t index) const
```

AST · строки 465–471

```
466 Если (index < dna.definition.animatedMapNames.size())
467   Объявляет — const auto& animatedMapName = dna.definition.animatedMapNames[index];
468   Возвращает {animatedMapName.data(), animatedMapName.size()}
470 Возвращает {}
```

<a id="sym-53628"></a>

## dnac::ReaderImpl::getAnimatedMapIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 474 · function

```
std::uint16_t dnac::ReaderImpl::getAnimatedMapIndexListCount() const
```

Возвращает результат dna.definition.lodAnimatedMapMapping.getIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–476

```
475 Возвращает dna.definition.lodAnimatedMapMapping.getIndexListCount()
```

<a id="sym-53629"></a>

## dnac::ReaderImpl::getAnimatedMapIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 479 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getAnimatedMapIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат dna.definition.lodAnimatedMapMapping.getIndices с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–481

```
480 Возвращает dna.definition.lodAnimatedMapMapping.getIndices(lod)
```

<a id="sym-53630"></a>

## dnac::ReaderImpl::getMeshCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 484 · function

```
std::uint16_t dnac::ReaderImpl::getMeshCount() const
```

AST · строки 484–486

```
485 Возвращает static_cast<std::uint16_t>(dna.definition.meshNames.size())
```

<a id="sym-53631"></a>

## dnac::ReaderImpl::getMeshName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 489 · function

```
StringView dnac::ReaderImpl::getMeshName(std::uint16_t index) const
```

AST · строки 489–495

```
490 Если (index < dna.definition.meshNames.size())
491   Объявляет — const auto& meshName = dna.definition.meshNames[index];
492   Возвращает {meshName.data(), meshName.size()}
494 Возвращает {}
```

<a id="sym-53632"></a>

## dnac::ReaderImpl::getMeshIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 498 · function

```
std::uint16_t dnac::ReaderImpl::getMeshIndexListCount() const
```

Возвращает результат dna.definition.lodMeshMapping.getIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–500

```
499 Возвращает dna.definition.lodMeshMapping.getIndexListCount()
```

<a id="sym-53633"></a>

## dnac::ReaderImpl::getMeshIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 503 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getMeshIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат dna.definition.lodMeshMapping.getIndices с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–505

```
504 Возвращает dna.definition.lodMeshMapping.getIndices(lod)
```

<a id="sym-53634"></a>

## dnac::ReaderImpl::getMeshBlendShapeChannelMappingCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 508 · function

```
std::uint16_t dnac::ReaderImpl::getMeshBlendShapeChannelMappingCount() const
```

AST · строки 508–510

```
509 Возвращает static_cast<std::uint16_t>(dna.definition.meshBlendShapeChannelMapping.size())
```

<a id="sym-53635"></a>

## dnac::ReaderImpl::getMeshBlendShapeChannelMapping

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 513 · function

```
MeshBlendShapeChannelMapping dnac::ReaderImpl::getMeshBlendShapeChannelMapping(std::uint16_t index) const
```

AST · строки 513–516

```
514 Объявляет — const auto mapping = dna.definition.meshBlendShapeChannelMapping.get(index);
515 Возвращает {mapping.from, mapping.to}
```

<a id="sym-53636"></a>

## dnac::ReaderImpl::getMeshBlendShapeChannelMappingIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 520 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getMeshBlendShapeChannelMappingIndicesForLOD(std::uint16_t lod) const
```

AST · строки 520–525

```
521 Если (cache.meshBlendShapeMappingIndices.getLODCount() == static_cast<std::uint16_t>(0))
522   Вызывает cache.populateMeshBlendShapeMappingIndices(this)
524 Возвращает cache.meshBlendShapeMappingIndices.getIndices(lod)
```

<a id="sym-53637"></a>

## dnac::ReaderImpl::getNeutralJointTranslation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 528 · function

```
Vector3 dnac::ReaderImpl::getNeutralJointTranslation(std::uint16_t index) const
```

AST · строки 528–534

```
529 Объявляет — const auto& translations = dna.definition.neutralJointTranslations;
530 Если (index < translations.xs.size())
531   Возвращает {translations.xs[index], translations.ys[index], translations.zs[index]}
533 Возвращает {}
```

<a id="sym-53638"></a>

## dnac::ReaderImpl::getNeutralJointTranslationXs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 537 · function

```
ConstArrayView<float> dnac::ReaderImpl::getNeutralJointTranslationXs() const
```

AST · строки 537–540

```
538 Объявляет — const auto& xs = dna.definition.neutralJointTranslations.xs;
539 Возвращает {xs.data(), xs.size()}
```

<a id="sym-53639"></a>

## dnac::ReaderImpl::getNeutralJointTranslationYs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 543 · function

```
ConstArrayView<float> dnac::ReaderImpl::getNeutralJointTranslationYs() const
```

AST · строки 543–546

```
544 Объявляет — const auto& ys = dna.definition.neutralJointTranslations.ys;
545 Возвращает {ys.data(), ys.size()}
```

<a id="sym-53640"></a>

## dnac::ReaderImpl::getNeutralJointTranslationZs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 549 · function

```
ConstArrayView<float> dnac::ReaderImpl::getNeutralJointTranslationZs() const
```

AST · строки 549–552

```
550 Объявляет — const auto& zs = dna.definition.neutralJointTranslations.zs;
551 Возвращает {zs.data(), zs.size()}
```

<a id="sym-53641"></a>

## dnac::ReaderImpl::getNeutralJointRotation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 555 · function

```
Vector3 dnac::ReaderImpl::getNeutralJointRotation(std::uint16_t index) const
```

AST · строки 555–561

```
556 Объявляет — const auto& rotations = dna.definition.neutralJointRotations;
557 Если (index < rotations.size())
558   Возвращает {rotations.xs[index], rotations.ys[index], rotations.zs[index]}
560 Возвращает {}
```

<a id="sym-53642"></a>

## dnac::ReaderImpl::getNeutralJointRotationXs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 564 · function

```
ConstArrayView<float> dnac::ReaderImpl::getNeutralJointRotationXs() const
```

AST · строки 564–567

```
565 Объявляет — const auto& xs = dna.definition.neutralJointRotations.xs;
566 Возвращает {xs.data(), xs.size()}
```

<a id="sym-53643"></a>

## dnac::ReaderImpl::getNeutralJointRotationYs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 570 · function

```
ConstArrayView<float> dnac::ReaderImpl::getNeutralJointRotationYs() const
```

AST · строки 570–573

```
571 Объявляет — const auto& ys = dna.definition.neutralJointRotations.ys;
572 Возвращает {ys.data(), ys.size()}
```

<a id="sym-53644"></a>

## dnac::ReaderImpl::getNeutralJointRotationZs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 576 · function

```
ConstArrayView<float> dnac::ReaderImpl::getNeutralJointRotationZs() const
```

AST · строки 576–579

```
577 Объявляет — const auto& zs = dna.definition.neutralJointRotations.zs;
578 Возвращает {zs.data(), zs.size()}
```

<a id="sym-53645"></a>

## dnac::ReaderImpl::getGUIToRawInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 582 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getGUIToRawInputIndices() const
```

AST · строки 582–585

```
583 Объявляет — const auto& inputIndices = dna.behavior.controls.conditionals.inputIndices;
584 Возвращает {inputIndices.data(), inputIndices.size()}
```

<a id="sym-53646"></a>

## dnac::ReaderImpl::getGUIToRawOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 588 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getGUIToRawOutputIndices() const
```

AST · строки 588–591

```
589 Объявляет — const auto& outputIndices = dna.behavior.controls.conditionals.outputIndices;
590 Возвращает {outputIndices.data(), outputIndices.size()}
```

<a id="sym-53647"></a>

## dnac::ReaderImpl::getGUIToRawFromValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 594 · function

```
ConstArrayView<float> dnac::ReaderImpl::getGUIToRawFromValues() const
```

AST · строки 594–597

```
595 Объявляет — const auto& fromValues = dna.behavior.controls.conditionals.fromValues;
596 Возвращает {fromValues.data(), fromValues.size()}
```

<a id="sym-53648"></a>

## dnac::ReaderImpl::getGUIToRawToValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 600 · function

```
ConstArrayView<float> dnac::ReaderImpl::getGUIToRawToValues() const
```

AST · строки 600–603

```
601 Объявляет — const auto& toValues = dna.behavior.controls.conditionals.toValues;
602 Возвращает {toValues.data(), toValues.size()}
```

<a id="sym-53649"></a>

## dnac::ReaderImpl::getGUIToRawSlopeValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 606 · function

```
ConstArrayView<float> dnac::ReaderImpl::getGUIToRawSlopeValues() const
```

AST · строки 606–609

```
607 Объявляет — const auto& slopeValues = dna.behavior.controls.conditionals.slopeValues;
608 Возвращает {slopeValues.data(), slopeValues.size()}
```

<a id="sym-53650"></a>

## dnac::ReaderImpl::getGUIToRawCutValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 612 · function

```
ConstArrayView<float> dnac::ReaderImpl::getGUIToRawCutValues() const
```

AST · строки 612–615

```
613 Объявляет — const auto& cutValues = dna.behavior.controls.conditionals.cutValues;
614 Возвращает {cutValues.data(), cutValues.size()}
```

<a id="sym-53651"></a>

## dnac::ReaderImpl::getPSDCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 618 · function

```
std::uint16_t dnac::ReaderImpl::getPSDCount() const
```

AST · строки 618–620

```
619 Возвращает dna.behavior.controls.psdCount
```

<a id="sym-53652"></a>

## dnac::ReaderImpl::getPSDRowIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 623 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getPSDRowIndices() const
```

AST · строки 623–626

```
624 Объявляет — const auto& rows = dna.behavior.controls.psds.rows;
625 Возвращает {rows.data(), rows.size()}
```

<a id="sym-53653"></a>

## dnac::ReaderImpl::getPSDColumnIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 629 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getPSDColumnIndices() const
```

AST · строки 629–632

```
630 Объявляет — const auto& columns = dna.behavior.controls.psds.columns;
631 Возвращает {columns.data(), columns.size()}
```

<a id="sym-53654"></a>

## dnac::ReaderImpl::getPSDValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 635 · function

```
ConstArrayView<float> dnac::ReaderImpl::getPSDValues() const
```

AST · строки 635–638

```
636 Объявляет — const auto& values = dna.behavior.controls.psds.values;
637 Возвращает {values.data(), values.size()}
```

<a id="sym-53655"></a>

## dnac::ReaderImpl::getJointRowCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 641 · function

```
std::uint16_t dnac::ReaderImpl::getJointRowCount() const
```

AST · строки 641–643

```
642 Возвращает dna.behavior.joints.rowCount
```

<a id="sym-53656"></a>

## dnac::ReaderImpl::getJointColumnCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 646 · function

```
std::uint16_t dnac::ReaderImpl::getJointColumnCount() const
```

AST · строки 646–648

```
647 Возвращает dna.behavior.joints.colCount
```

<a id="sym-53657"></a>

## dnac::ReaderImpl::getJointVariableAttributeIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 651 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getJointVariableAttributeIndices(std::uint16_t lod) const
```

AST · строки 651–656

```
652 Если (cache.jointVariableAttributeIndices.getLODCount() == static_cast<std::uint16_t>(0))
653   Вызывает cache.populateJointVariableAttributeIndices(this)
655 Возвращает cache.jointVariableAttributeIndices.getIndices(lod)
```

<a id="sym-53658"></a>

## dnac::ReaderImpl::getJointGroupCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 659 · function

```
std::uint16_t dnac::ReaderImpl::getJointGroupCount() const
```

AST · строки 659–661

```
660 Возвращает static_cast<std::uint16_t>(dna.behavior.joints.jointGroups.size())
```

<a id="sym-53659"></a>

## dnac::ReaderImpl::getJointGroupLODs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 664 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getJointGroupLODs(std::uint16_t jointGroupIndex) const
```

AST · строки 664–670

```
665 Если (jointGroupIndex < dna.behavior.joints.jointGroups.size())
666   Объявляет — const auto& lods = dna.behavior.joints.jointGroups[jointGroupIndex].lods;
667   Возвращает {lods.data(), lods.size()}
669 Возвращает {}
```

<a id="sym-53660"></a>

## dnac::ReaderImpl::getJointGroupInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 673 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getJointGroupInputIndices(std::uint16_t jointGroupIndex) const
```

AST · строки 673–679

```
674 Если (jointGroupIndex < dna.behavior.joints.jointGroups.size())
675   Объявляет — const auto& inputIndices = dna.behavior.joints.jointGroups[jointGroupIndex].inputIndices;
676   Возвращает {inputIndices.data(), inputIndices.size()}
678 Возвращает {}
```

<a id="sym-53661"></a>

## dnac::ReaderImpl::getJointGroupOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 682 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getJointGroupOutputIndices(std::uint16_t jointGroupIndex) const
```

AST · строки 682–688

```
683 Если (jointGroupIndex < dna.behavior.joints.jointGroups.size())
684   Объявляет — const auto& outputIndices = dna.behavior.joints.jointGroups[jointGroupIndex].outputIndices;
685   Возвращает {outputIndices.data(), outputIndices.size()}
687 Возвращает {}
```

<a id="sym-53662"></a>

## dnac::ReaderImpl::getJointGroupValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 691 · function

```
ConstArrayView<float> dnac::ReaderImpl::getJointGroupValues(std::uint16_t jointGroupIndex) const
```

AST · строки 691–697

```
692 Если (jointGroupIndex < dna.behavior.joints.jointGroups.size())
693   Объявляет — const auto& values = dna.behavior.joints.jointGroups[jointGroupIndex].values;
694   Возвращает {values.data(), values.size()}
696 Возвращает {}
```

<a id="sym-53663"></a>

## dnac::ReaderImpl::getJointGroupJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 700 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getJointGroupJointIndices(std::uint16_t jointGroupIndex) const
```

AST · строки 700–706

```
701 Если (jointGroupIndex < dna.behavior.joints.jointGroups.size())
702   Объявляет — const auto& jointIndices = dna.behavior.joints.jointGroups[jointGroupIndex].jointIndices;
703   Возвращает {jointIndices.data(), jointIndices.size()}
705 Возвращает {}
```

<a id="sym-53664"></a>

## dnac::ReaderImpl::getBlendShapeChannelLODs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 709 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getBlendShapeChannelLODs() const
```

AST · строки 709–712

```
710 Объявляет — const auto& lods = dna.behavior.blendShapeChannels.lods;
711 Возвращает {lods.data(), lods.size()}
```

<a id="sym-53665"></a>

## dnac::ReaderImpl::getBlendShapeChannelInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 715 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getBlendShapeChannelInputIndices() const
```

AST · строки 715–718

```
716 Объявляет — const auto& inputIndices = dna.behavior.blendShapeChannels.inputIndices;
717 Возвращает {inputIndices.data(), inputIndices.size()}
```

<a id="sym-53666"></a>

## dnac::ReaderImpl::getBlendShapeChannelOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 721 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getBlendShapeChannelOutputIndices() const
```

AST · строки 721–724

```
722 Объявляет — const auto& outputIndices = dna.behavior.blendShapeChannels.outputIndices;
723 Возвращает {outputIndices.data(), outputIndices.size()}
```

<a id="sym-53667"></a>

## dnac::ReaderImpl::getAnimatedMapLODs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 727 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getAnimatedMapLODs() const
```

AST · строки 727–730

```
728 Объявляет — const auto& lods = dna.behavior.animatedMaps.lods;
729 Возвращает {lods.data(), lods.size()}
```

<a id="sym-53668"></a>

## dnac::ReaderImpl::getAnimatedMapInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 733 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getAnimatedMapInputIndices() const
```

AST · строки 733–736

```
734 Объявляет — const auto& inputIndices = dna.behavior.animatedMaps.conditionals.inputIndices;
735 Возвращает {inputIndices.data(), inputIndices.size()}
```

<a id="sym-53669"></a>

## dnac::ReaderImpl::getAnimatedMapOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 739 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getAnimatedMapOutputIndices() const
```

AST · строки 739–742

```
740 Объявляет — const auto& outputIndices = dna.behavior.animatedMaps.conditionals.outputIndices;
741 Возвращает {outputIndices.data(), outputIndices.size()}
```

<a id="sym-53670"></a>

## dnac::ReaderImpl::getAnimatedMapFromValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 745 · function

```
ConstArrayView<float> dnac::ReaderImpl::getAnimatedMapFromValues() const
```

AST · строки 745–748

```
746 Объявляет — const auto& fromValues = dna.behavior.animatedMaps.conditionals.fromValues;
747 Возвращает {fromValues.data(), fromValues.size()}
```

<a id="sym-53671"></a>

## dnac::ReaderImpl::getAnimatedMapToValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 751 · function

```
ConstArrayView<float> dnac::ReaderImpl::getAnimatedMapToValues() const
```

AST · строки 751–754

```
752 Объявляет — const auto& toValues = dna.behavior.animatedMaps.conditionals.toValues;
753 Возвращает {toValues.data(), toValues.size()}
```

<a id="sym-53672"></a>

## dnac::ReaderImpl::getAnimatedMapSlopeValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 757 · function

```
ConstArrayView<float> dnac::ReaderImpl::getAnimatedMapSlopeValues() const
```

AST · строки 757–760

```
758 Объявляет — const auto& slopeValues = dna.behavior.animatedMaps.conditionals.slopeValues;
759 Возвращает {slopeValues.data(), slopeValues.size()}
```

<a id="sym-53673"></a>

## dnac::ReaderImpl::getAnimatedMapCutValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 763 · function

```
ConstArrayView<float> dnac::ReaderImpl::getAnimatedMapCutValues() const
```

AST · строки 763–766

```
764 Объявляет — const auto& cutValues = dna.behavior.animatedMaps.conditionals.cutValues;
765 Возвращает {cutValues.data(), cutValues.size()}
```

<a id="sym-53674"></a>

## dnac::ReaderImpl::getVertexPositionCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 769 · function

```
std::uint32_t dnac::ReaderImpl::getVertexPositionCount(std::uint16_t meshIndex) const
```

AST · строки 769–774

```
770 Если (meshIndex < dna.geometry.meshes.size())
771   Возвращает static_cast<std::uint32_t>(dna.geometry.meshes[meshIndex].positions.xs.size())
773 Возвращает 0u
```

<a id="sym-53675"></a>

## dnac::ReaderImpl::getVertexPosition

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 777 · function

```
Position dnac::ReaderImpl::getVertexPosition(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

AST · строки 777–785

```
778 Если (meshIndex < dna.geometry.meshes.size())
779   Объявляет — const auto& positions = dna.geometry.meshes[meshIndex].positions;
780   Если (vertexIndex < positions.size())
781     Возвращает {positions.xs[vertexIndex], positions.ys[vertexIndex], positions.zs[vertexIndex]}
784 Возвращает {}
```

<a id="sym-53676"></a>

## dnac::ReaderImpl::getVertexPositionXs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 788 · function

```
ConstArrayView<float> dnac::ReaderImpl::getVertexPositionXs(std::uint16_t meshIndex) const
```

AST · строки 788–794

```
789 Если (meshIndex < dna.geometry.meshes.size())
790   Объявляет — const auto& xPositions = dna.geometry.meshes[meshIndex].positions.xs;
791   Возвращает {xPositions.data(), xPositions.size()}
793 Возвращает {}
```

<a id="sym-53677"></a>

## dnac::ReaderImpl::getVertexPositionYs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 797 · function

```
ConstArrayView<float> dnac::ReaderImpl::getVertexPositionYs(std::uint16_t meshIndex) const
```

AST · строки 797–803

```
798 Если (meshIndex < dna.geometry.meshes.size())
799   Объявляет — const auto& yPositions = dna.geometry.meshes[meshIndex].positions.ys;
800   Возвращает {yPositions.data(), yPositions.size()}
802 Возвращает {}
```

<a id="sym-53678"></a>

## dnac::ReaderImpl::getVertexPositionZs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 806 · function

```
ConstArrayView<float> dnac::ReaderImpl::getVertexPositionZs(std::uint16_t meshIndex) const
```

AST · строки 806–812

```
807 Если (meshIndex < dna.geometry.meshes.size())
808   Объявляет — const auto& zPositions = dna.geometry.meshes[meshIndex].positions.zs;
809   Возвращает {zPositions.data(), zPositions.size()}
811 Возвращает {}
```

<a id="sym-53679"></a>

## dnac::ReaderImpl::getVertexTextureCoordinateCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 815 · function

```
std::uint32_t dnac::ReaderImpl::getVertexTextureCoordinateCount(std::uint16_t meshIndex) const
```

AST · строки 815–820

```
816 Если (meshIndex < dna.geometry.meshes.size())
817   Возвращает static_cast<std::uint32_t>(dna.geometry.meshes[meshIndex].textureCoordinates.us.size())
819 Возвращает 0u
```

<a id="sym-53680"></a>

## dnac::ReaderImpl::getVertexTextureCoordinate

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 823 · function

```
TextureCoordinate dnac::ReaderImpl::getVertexTextureCoordinate(std::uint16_t meshIndex,std::uint32_t textureCoordinateIndex) const
```

AST · строки 823–832

```
825 Если (meshIndex < dna.geometry.meshes.size())
826   Объявляет — const auto& textureCoordinates = dna.geometry.meshes[meshIndex].textureCoordinates;
827   Если (textureCoordinateIndex < textureCoordinates.size())
828     Возвращает {textureCoordinates.us[textureCoordinateIndex], textureCoordinates.vs[textureCoordinateIndex]}
831 Возвращает {}
```

<a id="sym-53681"></a>

## dnac::ReaderImpl::getVertexTextureCoordinateUs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 835 · function

```
ConstArrayView<float> dnac::ReaderImpl::getVertexTextureCoordinateUs(std::uint16_t meshIndex) const
```

AST · строки 835–840

```
836 Если (meshIndex < dna.geometry.meshes.size())
837   Возвращает dna.geometry.meshes[meshIndex].textureCoordinates.us
839 Возвращает {}
```

<a id="sym-53682"></a>

## dnac::ReaderImpl::getVertexTextureCoordinateVs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 843 · function

```
ConstArrayView<float> dnac::ReaderImpl::getVertexTextureCoordinateVs(std::uint16_t meshIndex) const
```

AST · строки 843–848

```
844 Если (meshIndex < dna.geometry.meshes.size())
845   Возвращает dna.geometry.meshes[meshIndex].textureCoordinates.vs
847 Возвращает {}
```

<a id="sym-53683"></a>

## dnac::ReaderImpl::getVertexNormalCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 851 · function

```
std::uint32_t dnac::ReaderImpl::getVertexNormalCount(std::uint16_t meshIndex) const
```

AST · строки 851–856

```
852 Если (meshIndex < dna.geometry.meshes.size())
853   Возвращает static_cast<std::uint32_t>(dna.geometry.meshes[meshIndex].normals.xs.size())
855 Возвращает 0u
```

<a id="sym-53684"></a>

## dnac::ReaderImpl::getVertexNormal

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 859 · function

```
Normal dnac::ReaderImpl::getVertexNormal(std::uint16_t meshIndex,std::uint32_t normalIndex) const
```

AST · строки 859–867

```
860 Если (meshIndex < dna.geometry.meshes.size())
861   Объявляет — const auto& normals = dna.geometry.meshes[meshIndex].normals;
862   Если (normalIndex < normals.size())
863     Возвращает {normals.xs[normalIndex], normals.ys[normalIndex], normals.zs[normalIndex]}
866 Возвращает {}
```

<a id="sym-53685"></a>

## dnac::ReaderImpl::getVertexNormalXs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 870 · function

```
ConstArrayView<float> dnac::ReaderImpl::getVertexNormalXs(std::uint16_t meshIndex) const
```

AST · строки 870–876

```
871 Если (meshIndex < dna.geometry.meshes.size())
872   Объявляет — const auto& xNormals = dna.geometry.meshes[meshIndex].normals.xs;
873   Возвращает {xNormals.data(), xNormals.size()}
875 Возвращает {}
```

<a id="sym-53686"></a>

## dnac::ReaderImpl::getVertexNormalYs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 879 · function

```
ConstArrayView<float> dnac::ReaderImpl::getVertexNormalYs(std::uint16_t meshIndex) const
```

AST · строки 879–885

```
880 Если (meshIndex < dna.geometry.meshes.size())
881   Объявляет — const auto& yNormals = dna.geometry.meshes[meshIndex].normals.ys;
882   Возвращает {yNormals.data(), yNormals.size()}
884 Возвращает {}
```

<a id="sym-53687"></a>

## dnac::ReaderImpl::getVertexNormalZs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 888 · function

```
ConstArrayView<float> dnac::ReaderImpl::getVertexNormalZs(std::uint16_t meshIndex) const
```

AST · строки 888–894

```
889 Если (meshIndex < dna.geometry.meshes.size())
890   Объявляет — const auto& zNormals = dna.geometry.meshes[meshIndex].normals.zs;
891   Возвращает {zNormals.data(), zNormals.size()}
893 Возвращает {}
```

<a id="sym-53688"></a>

## dnac::ReaderImpl::getFaceCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 897 · function

```
std::uint32_t dnac::ReaderImpl::getFaceCount(std::uint16_t meshIndex) const
```

AST · строки 897–902

```
898 Если (meshIndex < dna.geometry.meshes.size())
899   Возвращает static_cast<std::uint32_t>(dna.geometry.meshes[meshIndex].faces.size())
901 Возвращает 0u
```

<a id="sym-53689"></a>

## dnac::ReaderImpl::getFaceVertexLayoutIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 905 · function

```
ConstArrayView<std::uint32_t> dnac::ReaderImpl::getFaceVertexLayoutIndices(std::uint16_t meshIndex,std::uint32_t faceIndex) const
```

AST · строки 905–913

```
907 Объявляет — const auto& meshes = dna.geometry.meshes;
908 Если ((meshIndex < meshes.size()) && (faceIndex < meshes[meshIndex].faces.size()))
909   Объявляет — const auto& layoutIndices = meshes[meshIndex].faces[faceIndex].layoutIndices;
910   Возвращает {layoutIndices.data(), layoutIndices.size()}
912 Возвращает {}
```

<a id="sym-53690"></a>

## dnac::ReaderImpl::getVertexLayoutCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 916 · function

```
std::uint32_t dnac::ReaderImpl::getVertexLayoutCount(std::uint16_t meshIndex) const
```

AST · строки 916–921

```
917 Если (meshIndex < dna.geometry.meshes.size())
918   Возвращает static_cast<std::uint32_t>(dna.geometry.meshes[meshIndex].layouts.positions.size())
920 Возвращает 0u
```

<a id="sym-53691"></a>

## dnac::ReaderImpl::getVertexLayout

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 924 · function

```
VertexLayout dnac::ReaderImpl::getVertexLayout(std::uint16_t meshIndex,std::uint32_t layoutIndex) const
```

AST · строки 924–932

```
925 Если (meshIndex < dna.geometry.meshes.size())
926   Объявляет — const auto& layouts = dna.geometry.meshes[meshIndex].layouts;
927   Если (layoutIndex < layouts.size())
928     Возвращает {layouts.positions[layoutIndex], layouts.textureCoordinates[layoutIndex], layouts.normals[layoutIndex]}
931 Возвращает {}
```

<a id="sym-53692"></a>

## dnac::ReaderImpl::getVertexLayoutPositionIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 935 · function

```
ConstArrayView<std::uint32_t> dnac::ReaderImpl::getVertexLayoutPositionIndices(std::uint16_t meshIndex) const
```

AST · строки 935–941

```
936 Если (meshIndex < dna.geometry.meshes.size())
937   Объявляет — const auto& positions = dna.geometry.meshes[meshIndex].layouts.positions;
938   Возвращает {positions.data(), positions.size()}
940 Возвращает {}
```

<a id="sym-53693"></a>

## dnac::ReaderImpl::getVertexLayoutTextureCoordinateIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 945 · function

```
ConstArrayView<std::uint32_t> dnac::ReaderImpl::getVertexLayoutTextureCoordinateIndices(std::uint16_t meshIndex) const
```

AST · строки 945–951

```
946 Если (meshIndex < dna.geometry.meshes.size())
947   Объявляет — const auto& textureCoordinated = dna.geometry.meshes[meshIndex].layouts.textureCoordinates;
948   Возвращает {textureCoordinated.data(), textureCoordinated.size()}
950 Возвращает {}
```

<a id="sym-53694"></a>

## dnac::ReaderImpl::getVertexLayoutNormalIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 954 · function

```
ConstArrayView<std::uint32_t> dnac::ReaderImpl::getVertexLayoutNormalIndices(std::uint16_t meshIndex) const
```

AST · строки 954–960

```
955 Если (meshIndex < dna.geometry.meshes.size())
956   Объявляет — const auto& normals = dna.geometry.meshes[meshIndex].layouts.normals;
957   Возвращает {normals.data(), normals.size()}
959 Возвращает {}
```

<a id="sym-53695"></a>

## dnac::ReaderImpl::getMaximumInfluencePerVertex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 963 · function

```
std::uint16_t dnac::ReaderImpl::getMaximumInfluencePerVertex(std::uint16_t meshIndex) const
```

AST · строки 963–968

```
964 Если (meshIndex < dna.geometry.meshes.size())
965   Возвращает dna.geometry.meshes[meshIndex].maximumInfluencePerVertex
967 Возвращает {}
```

<a id="sym-53696"></a>

## dnac::ReaderImpl::getSkinWeightsCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 971 · function

```
std::uint32_t dnac::ReaderImpl::getSkinWeightsCount(std::uint16_t meshIndex) const
```

AST · строки 971–977

```
972 Объявляет — const auto& meshes = dna.geometry.meshes;
973 Если (meshIndex < meshes.size())
974   Возвращает static_cast<std::uint32_t>(meshes[meshIndex].skinWeights.size())
976 Возвращает {}
```

<a id="sym-53697"></a>

## dnac::ReaderImpl::getSkinWeightsValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 980 · function

```
ConstArrayView<float> dnac::ReaderImpl::getSkinWeightsValues(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

AST · строки 980–988

```
982 Объявляет — const auto& meshes = dna.geometry.meshes;
983 Если ((meshIndex < meshes.size()) && (vertexIndex < meshes[meshIndex].skinWeights.size()))
984   Объявляет — const auto& weights = meshes[meshIndex].skinWeights[vertexIndex].weights;
985   Возвращает {weights.data(), weights.size()}
987 Возвращает {}
```

<a id="sym-53698"></a>

## dnac::ReaderImpl::getSkinWeightsJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 991 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getSkinWeightsJointIndices(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

AST · строки 991–999

```
993 Объявляет — const auto& meshes = dna.geometry.meshes;
994 Если ((meshIndex < meshes.size()) && (vertexIndex < meshes[meshIndex].skinWeights.size()))
995   Объявляет — const auto& jointIndices = meshes[meshIndex].skinWeights[vertexIndex].jointIndices;
996   Возвращает {jointIndices.data(), jointIndices.size()}
998 Возвращает {}
```

<a id="sym-53699"></a>

## dnac::ReaderImpl::getBlendShapeTargetCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1002 · function

```
std::uint16_t dnac::ReaderImpl::getBlendShapeTargetCount(std::uint16_t meshIndex) const
```

AST · строки 1002–1007

```
1003 Если (meshIndex < dna.geometry.meshes.size())
1004   Возвращает static_cast<std::uint16_t>(dna.geometry.meshes[meshIndex].blendShapeTargets.size())
1006 Возвращает {}
```

<a id="sym-53700"></a>

## dnac::ReaderImpl::getBlendShapeChannelIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1010 · function

```
std::uint16_t dnac::ReaderImpl::getBlendShapeChannelIndex(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 1010–1017

```
1012 Объявляет — const auto& meshes = dna.geometry.meshes;
1013 Если ((meshIndex < meshes.size()) && (blendShapeTargetIndex < meshes[meshIndex].blendShapeTargets.size()))
1014   Возвращает meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].blendShapeChannelIndex
1016 Возвращает {}
```

<a id="sym-53701"></a>

## dnac::ReaderImpl::getBlendShapeTargetDeltaCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1020 · function

```
std::uint32_t dnac::ReaderImpl::getBlendShapeTargetDeltaCount(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 1020–1027

```
1022 Объявляет — const auto& meshes = dna.geometry.meshes;
1023 Если ((meshIndex < meshes.size()) && (blendShapeTargetIndex < meshes[meshIndex].blendShapeTargets.size()))
1024   Возвращает static_cast<std::uint32_t>(meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].deltas.xs.size())
1026 Возвращает {}
```

<a id="sym-53702"></a>

## dnac::ReaderImpl::getBlendShapeTargetDelta

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1030 · function

```
Delta dnac::ReaderImpl::getBlendShapeTargetDelta(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,std::uint32_t deltaIndex) const
```

AST · строки 1030–1040

```
1033 Объявляет — const auto& meshes = dna.geometry.meshes;
1034 Если ((meshIndex < meshes.size()) && (blendShapeTargetIndex < meshes[meshIndex].blendShapeTargets.size()) && (deltaIndex < meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].deltas.size()))
1036   Объявляет — const auto& deltas = meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].deltas;
1037   Возвращает {deltas.xs[deltaIndex], deltas.ys[deltaIndex], deltas.zs[deltaIndex]}
1039 Возвращает {}
```

<a id="sym-53703"></a>

## dnac::ReaderImpl::getBlendShapeTargetDeltaXs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1043 · function

```
ConstArrayView<float> dnac::ReaderImpl::getBlendShapeTargetDeltaXs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 1043–1051

```
1045 Объявляет — const auto& meshes = dna.geometry.meshes;
1046 Если ((meshIndex < meshes.size()) && (blendShapeTargetIndex < meshes[meshIndex].blendShapeTargets.size()))
1047   Объявляет — const auto& xDeltas = meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].deltas.xs;
1048   Возвращает {xDeltas.data(), xDeltas.size()}
1050 Возвращает {}
```

<a id="sym-53704"></a>

## dnac::ReaderImpl::getBlendShapeTargetDeltaYs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1054 · function

```
ConstArrayView<float> dnac::ReaderImpl::getBlendShapeTargetDeltaYs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 1054–1062

```
1056 Объявляет — const auto& meshes = dna.geometry.meshes;
1057 Если ((meshIndex < meshes.size()) && (blendShapeTargetIndex < meshes[meshIndex].blendShapeTargets.size()))
1058   Объявляет — const auto& yDeltas = meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].deltas.ys;
1059   Возвращает {yDeltas.data(), yDeltas.size()}
1061 Возвращает {}
```

<a id="sym-53705"></a>

## dnac::ReaderImpl::getBlendShapeTargetDeltaZs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1065 · function

```
ConstArrayView<float> dnac::ReaderImpl::getBlendShapeTargetDeltaZs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 1065–1073

```
1067 Объявляет — const auto& meshes = dna.geometry.meshes;
1068 Если ((meshIndex < meshes.size()) && (blendShapeTargetIndex < meshes[meshIndex].blendShapeTargets.size()))
1069   Объявляет — const auto& zDeltas = meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].deltas.zs;
1070   Возвращает {zDeltas.data(), zDeltas.size()}
1072 Возвращает {}
```

<a id="sym-53706"></a>

## dnac::ReaderImpl::getBlendShapeTargetVertexIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1077 · function

```
ConstArrayView<std::uint32_t> dnac::ReaderImpl::getBlendShapeTargetVertexIndices(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 1077–1084

```
1078 Объявляет — const auto& meshes = dna.geometry.meshes;
1079 Если ((meshIndex < meshes.size()) && (blendShapeTargetIndex < meshes[meshIndex].blendShapeTargets.size()))
1080   Объявляет — const auto& vertexIndices = meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].vertexIndices;
1081   Возвращает {vertexIndices.data(), vertexIndices.size()}
1083 Возвращает {}
```

<a id="sym-53707"></a>

## dnac::ReaderImpl::getMLControlCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1087 · function

```
std::uint16_t dnac::ReaderImpl::getMLControlCount() const
```

AST · строки 1087–1089

```
1088 Возвращает static_cast<std::uint16_t>(dna.machineLearnedBehavior.mlControlNames.size())
```

<a id="sym-53708"></a>

## dnac::ReaderImpl::getMLControlName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1092 · function

```
StringView dnac::ReaderImpl::getMLControlName(std::uint16_t index) const
```

AST · строки 1092–1098

```
1093 Если (index < dna.machineLearnedBehavior.mlControlNames.size())
1094   Объявляет — const auto& mlControlName = dna.machineLearnedBehavior.mlControlNames[index];
1095   Возвращает {mlControlName.data(), mlControlName.size()}
1097 Возвращает {}
```

<a id="sym-53709"></a>

## dnac::ReaderImpl::getNeuralNetworkCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1101 · function

```
std::uint16_t dnac::ReaderImpl::getNeuralNetworkCount() const
```

AST · строки 1101–1103

```
1102 Возвращает static_cast<std::uint16_t>(dna.machineLearnedBehavior.neuralNetworks.size())
```

<a id="sym-53710"></a>

## dnac::ReaderImpl::getNeuralNetworkIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1106 · function

```
std::uint16_t dnac::ReaderImpl::getNeuralNetworkIndexListCount() const
```

Возвращает результат dna.machineLearnedBehavior.lodNeuralNetworkMapping.getIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1106–1108

```
1107 Возвращает dna.machineLearnedBehavior.lodNeuralNetworkMapping.getIndexListCount()
```

<a id="sym-53711"></a>

## dnac::ReaderImpl::getNeuralNetworkIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1111 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getNeuralNetworkIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат dna.machineLearnedBehavior.lodNeuralNetworkMapping.getIndices с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1111–1113

```
1112 Возвращает dna.machineLearnedBehavior.lodNeuralNetworkMapping.getIndices(lod)
```

<a id="sym-53712"></a>

## dnac::ReaderImpl::getMeshRegionCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1116 · function

```
std::uint16_t dnac::ReaderImpl::getMeshRegionCount(std::uint16_t meshIndex) const
```

AST · строки 1116–1121

```
1117 Если (meshIndex < dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames.size())
1118   Возвращает static_cast<std::uint16_t>(dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames[meshIndex].size())
1120 Возвращает {}
```

<a id="sym-53713"></a>

## dnac::ReaderImpl::getMeshRegionName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1124 · function

```
StringView dnac::ReaderImpl::getMeshRegionName(std::uint16_t meshIndex,std::uint16_t regionIndex) const
```

AST · строки 1124–1130

```
1125 Если ((meshIndex < dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames.size()) && (regionIndex < dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames[meshIndex].size()))
1127   Возвращает StringView{dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames[meshIndex][regionIndex]}
1129 Возвращает {}
```

<a id="sym-53714"></a>

## dnac::ReaderImpl::getNeuralNetworkIndicesForMeshRegion

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1134 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getNeuralNetworkIndicesForMeshRegion(std::uint16_t meshIndex,std::uint16_t regionIndex) const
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

<a id="sym-53715"></a>

## dnac::ReaderImpl::getNeuralNetworkInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1146 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getNeuralNetworkInputIndices(std::uint16_t netIndex) const
```

AST · строки 1146–1152

```
1147 Объявляет — const auto& neuralNets = dna.machineLearnedBehavior.neuralNetworks;
1148 Если (netIndex < neuralNets.size())
1149   Возвращает ConstArrayView<std::uint16_t>{neuralNets[netIndex].inputIndices}
1151 Возвращает {}
```

<a id="sym-53716"></a>

## dnac::ReaderImpl::getNeuralNetworkOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1155 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getNeuralNetworkOutputIndices(std::uint16_t netIndex) const
```

AST · строки 1155–1161

```
1156 Объявляет — const auto& neuralNets = dna.machineLearnedBehavior.neuralNetworks;
1157 Если (netIndex < neuralNets.size())
1158   Возвращает ConstArrayView<std::uint16_t>{neuralNets[netIndex].outputIndices}
1160 Возвращает {}
```

<a id="sym-53717"></a>

## dnac::ReaderImpl::getNeuralNetworkLayerCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1164 · function

```
std::uint16_t dnac::ReaderImpl::getNeuralNetworkLayerCount(std::uint16_t netIndex) const
```

AST · строки 1164–1170

```
1165 Объявляет — const auto& neuralNets = dna.machineLearnedBehavior.neuralNetworks;
1166 Если (netIndex < neuralNets.size())
1167   Возвращает static_cast<std::uint16_t>(neuralNets[netIndex].layers.size())
1169 Возвращает {}
```

<a id="sym-53718"></a>

## dnac::ReaderImpl::getNeuralNetworkLayerActivationFunction

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1173 · function

```
ActivationFunction dnac::ReaderImpl::getNeuralNetworkLayerActivationFunction(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

AST · строки 1173–1180

```
1175 Объявляет — const auto& neuralNets = dna.machineLearnedBehavior.neuralNetworks;
1176 Если ((netIndex < neuralNets.size()) && (layerIndex < neuralNets[netIndex].layers.size()))
1177   Возвращает static_cast<ActivationFunction>(neuralNets[netIndex].layers[layerIndex].activationFunction.functionId)
1179 Возвращает {}
```

<a id="sym-53719"></a>

## dnac::ReaderImpl::getNeuralNetworkLayerActivationFunctionParameters

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1184 · function

```
ConstArrayView<float> dnac::ReaderImpl::getNeuralNetworkLayerActivationFunctionParameters(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

AST · строки 1184–1191

```
1186 Объявляет — const auto& neuralNets = dna.machineLearnedBehavior.neuralNetworks;
1187 Если ((netIndex < neuralNets.size()) && (layerIndex < neuralNets[netIndex].layers.size()))
1188   Возвращает ConstArrayView<float>{neuralNets[netIndex].layers[layerIndex].activationFunction.parameters}
1190 Возвращает {}
```

<a id="sym-53720"></a>

## dnac::ReaderImpl::getNeuralNetworkLayerBiases

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1194 · function

```
ConstArrayView<float> dnac::ReaderImpl::getNeuralNetworkLayerBiases(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

AST · строки 1194–1201

```
1196 Объявляет — const auto& neuralNets = dna.machineLearnedBehavior.neuralNetworks;
1197 Если ((netIndex < neuralNets.size()) && (layerIndex < neuralNets[netIndex].layers.size()))
1198   Возвращает ConstArrayView<float>{neuralNets[netIndex].layers[layerIndex].biases}
1200 Возвращает {}
```

<a id="sym-53721"></a>

## dnac::ReaderImpl::getNeuralNetworkLayerWeights

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1204 · function

```
ConstArrayView<float> dnac::ReaderImpl::getNeuralNetworkLayerWeights(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

AST · строки 1204–1211

```
1206 Объявляет — const auto& neuralNets = dna.machineLearnedBehavior.neuralNetworks;
1207 Если ((netIndex < neuralNets.size()) && (layerIndex < neuralNets[netIndex].layers.size()))
1208   Возвращает ConstArrayView<float>{neuralNets[netIndex].layers[layerIndex].weights}
1210 Возвращает {}
```

<a id="sym-53722"></a>

## dnac::ReaderImpl::getRBFPoseCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1214 · function

```
std::uint16_t dnac::ReaderImpl::getRBFPoseCount() const
```

AST · строки 1214–1216

```
1215 Возвращает static_cast<std::uint16_t>(dna.rbfBehavior.poses.size())
```

<a id="sym-53723"></a>

## dnac::ReaderImpl::getRBFPoseName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1219 · function

```
StringView dnac::ReaderImpl::getRBFPoseName(std::uint16_t poseIndex) const
```

AST · строки 1219–1225

```
1220 Объявляет — const auto& poses = dna.rbfBehavior.poses;
1221 Если (poseIndex < poses.size())
1222   Возвращает poses[poseIndex].name
1224 Возвращает {}
```

<a id="sym-53724"></a>

## dnac::ReaderImpl::getRBFPoseJointOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1228 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getRBFPoseJointOutputIndices(std::uint16_t poseIndex) const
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

<a id="sym-53725"></a>

## dnac::ReaderImpl::getRBFPoseBlendShapeChannelOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1241 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getRBFPoseBlendShapeChannelOutputIndices(std::uint16_t poseIndex) const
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

<a id="sym-53726"></a>

## dnac::ReaderImpl::getRBFPoseAnimatedMapOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1253 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getRBFPoseAnimatedMapOutputIndices(std::uint16_t poseIndex) const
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

<a id="sym-53727"></a>

## dnac::ReaderImpl::getRBFPoseJointOutputValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1265 · function

```
ConstArrayView<float> dnac::ReaderImpl::getRBFPoseJointOutputValues(std::uint16_t poseIndex) const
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

<a id="sym-53728"></a>

## dnac::ReaderImpl::getRBFPoseScale

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1277 · function

```
float dnac::ReaderImpl::getRBFPoseScale(std::uint16_t poseIndex) const
```

AST · строки 1277–1283

```
1278 Объявляет — const auto& poses = dna.rbfBehavior.poses;
1279 Если (poseIndex < poses.size())
1280   Возвращает poses[poseIndex].scale
1282 Возвращает 0.0f
```

<a id="sym-53729"></a>

## dnac::ReaderImpl::getRBFPoseControlCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1286 · function

```
std::uint16_t dnac::ReaderImpl::getRBFPoseControlCount() const
```

AST · строки 1286–1288

```
1287 Возвращает static_cast<std::uint16_t>(dna.rbfBehaviorExt.poseControlNames.size())
```

<a id="sym-53730"></a>

## dnac::ReaderImpl::getRBFPoseControlName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1291 · function

```
StringView dnac::ReaderImpl::getRBFPoseControlName(std::uint16_t poseControlIndex) const
```

AST · строки 1291–1297

```
1292 Если (poseControlIndex < dna.rbfBehaviorExt.poseControlNames.size())
1293   Объявляет — const auto& poseControlName = dna.rbfBehaviorExt.poseControlNames[poseControlIndex];
1294   Возвращает {poseControlName.data(), poseControlName.size()}
1296 Возвращает {}
```

<a id="sym-53731"></a>

## dnac::ReaderImpl::getRBFPoseInputControlIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1300 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getRBFPoseInputControlIndices(std::uint16_t poseIndex) const
```

AST · строки 1300–1306

```
1301 Объявляет — const auto& poses = dna.rbfBehaviorExt.poses;
1302 Если (poseIndex < poses.size())
1303   Возвращает poses[poseIndex].inputControlIndices
1305 Возвращает {}
```

<a id="sym-53732"></a>

## dnac::ReaderImpl::getRBFPoseOutputControlIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1309 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getRBFPoseOutputControlIndices(std::uint16_t poseIndex) const
```

AST · строки 1309–1315

```
1310 Объявляет — const auto& poses = dna.rbfBehaviorExt.poses;
1311 Если (poseIndex < poses.size())
1312   Возвращает poses[poseIndex].outputControlIndices
1314 Возвращает {}
```

<a id="sym-53733"></a>

## dnac::ReaderImpl::getRBFPoseOutputControlWeights

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1318 · function

```
ConstArrayView<float> dnac::ReaderImpl::getRBFPoseOutputControlWeights(std::uint16_t poseIndex) const
```

AST · строки 1318–1324

```
1319 Объявляет — const auto& poses = dna.rbfBehaviorExt.poses;
1320 Если (poseIndex < poses.size())
1321   Возвращает poses[poseIndex].outputControlWeights
1323 Возвращает {}
```

<a id="sym-53734"></a>

## dnac::ReaderImpl::getRBFSolverCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1327 · function

```
std::uint16_t dnac::ReaderImpl::getRBFSolverCount() const
```

AST · строки 1327–1329

```
1328 Возвращает static_cast<std::uint16_t>(dna.rbfBehavior.solvers.size())
```

<a id="sym-53735"></a>

## dnac::ReaderImpl::getRBFSolverIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1332 · function

```
std::uint16_t dnac::ReaderImpl::getRBFSolverIndexListCount() const
```

Возвращает результат dna.rbfBehavior.lodSolverMapping.getIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1332–1334

```
1333 Возвращает dna.rbfBehavior.lodSolverMapping.getIndexListCount()
```

<a id="sym-53736"></a>

## dnac::ReaderImpl::getRBFSolverIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1337 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getRBFSolverIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат dna.rbfBehavior.lodSolverMapping.getIndices с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1337–1339

```
1338 Возвращает dna.rbfBehavior.lodSolverMapping.getIndices(lod)
```

<a id="sym-53737"></a>

## dnac::ReaderImpl::getRBFSolverName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1342 · function

```
StringView dnac::ReaderImpl::getRBFSolverName(std::uint16_t solverIndex) const
```

AST · строки 1342–1347

```
1343 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1344   Возвращает dna.rbfBehavior.solvers[solverIndex].name
1346 Возвращает {}
```

<a id="sym-53738"></a>

## dnac::ReaderImpl::getRBFSolverRawControlIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1350 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getRBFSolverRawControlIndices(std::uint16_t solverIndex) const
```

AST · строки 1350–1355

```
1351 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1352   Возвращает dna.rbfBehavior.solvers[solverIndex].rawControlIndices
1354 Возвращает {}
```

<a id="sym-53739"></a>

## dnac::ReaderImpl::getRBFSolverPoseIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1358 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getRBFSolverPoseIndices(std::uint16_t solverIndex) const
```

AST · строки 1358–1363

```
1359 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1360   Возвращает dna.rbfBehavior.solvers[solverIndex].poseIndices
1362 Возвращает {}
```

<a id="sym-53740"></a>

## dnac::ReaderImpl::getRBFSolverRawControlValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1366 · function

```
ConstArrayView<float> dnac::ReaderImpl::getRBFSolverRawControlValues(std::uint16_t solverIndex) const
```

AST · строки 1366–1371

```
1367 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1368   Возвращает dna.rbfBehavior.solvers[solverIndex].rawControlValues
1370 Возвращает {}
```

<a id="sym-53741"></a>

## dnac::ReaderImpl::getRBFSolverType

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1374 · function

```
RBFSolverType dnac::ReaderImpl::getRBFSolverType(std::uint16_t solverIndex) const
```

AST · строки 1374–1379

```
1375 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1376   Возвращает static_cast<RBFSolverType>(dna.rbfBehavior.solvers[solverIndex].solverType)
1378 Возвращает {}
```

<a id="sym-53742"></a>

## dnac::ReaderImpl::getRBFSolverRadius

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1382 · function

```
float dnac::ReaderImpl::getRBFSolverRadius(std::uint16_t solverIndex) const
```

AST · строки 1382–1387

```
1383 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1384   Возвращает dna.rbfBehavior.solvers[solverIndex].radius
1386 Возвращает 0.0f
```

<a id="sym-53743"></a>

## dnac::ReaderImpl::getRBFSolverAutomaticRadius

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1390 · function

```
AutomaticRadius dnac::ReaderImpl::getRBFSolverAutomaticRadius(std::uint16_t solverIndex) const
```

AST · строки 1390–1395

```
1391 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1392   Возвращает static_cast<AutomaticRadius>(dna.rbfBehavior.solvers[solverIndex].automaticRadius)
1394 Возвращает {}
```

<a id="sym-53744"></a>

## dnac::ReaderImpl::getRBFSolverWeightThreshold

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1398 · function

```
float dnac::ReaderImpl::getRBFSolverWeightThreshold(std::uint16_t solverIndex) const
```

AST · строки 1398–1403

```
1399 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1400   Возвращает dna.rbfBehavior.solvers[solverIndex].weightThreshold
1402 Возвращает 0.0f
```

<a id="sym-53745"></a>

## dnac::ReaderImpl::getRBFSolverDistanceMethod

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1406 · function

```
RBFDistanceMethod dnac::ReaderImpl::getRBFSolverDistanceMethod(std::uint16_t solverIndex) const
```

AST · строки 1406–1411

```
1407 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1408   Возвращает static_cast<RBFDistanceMethod>(dna.rbfBehavior.solvers[solverIndex].distanceMethod)
1410 Возвращает {}
```

<a id="sym-53746"></a>

## dnac::ReaderImpl::getRBFSolverNormalizeMethod

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1414 · function

```
RBFNormalizeMethod dnac::ReaderImpl::getRBFSolverNormalizeMethod(std::uint16_t solverIndex) const
```

AST · строки 1414–1419

```
1415 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1416   Возвращает static_cast<RBFNormalizeMethod>(dna.rbfBehavior.solvers[solverIndex].normalizeMethod)
1418 Возвращает {}
```

<a id="sym-53747"></a>

## dnac::ReaderImpl::getRBFSolverFunctionType

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1422 · function

```
RBFFunctionType dnac::ReaderImpl::getRBFSolverFunctionType(std::uint16_t solverIndex) const
```

AST · строки 1422–1427

```
1423 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1424   Возвращает static_cast<RBFFunctionType>(dna.rbfBehavior.solvers[solverIndex].functionType)
1426 Возвращает {}
```

<a id="sym-53748"></a>

## dnac::ReaderImpl::getRBFSolverTwistAxis

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1430 · function

```
TwistAxis dnac::ReaderImpl::getRBFSolverTwistAxis(std::uint16_t solverIndex) const
```

AST · строки 1430–1435

```
1431 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1432   Возвращает static_cast<TwistAxis>(dna.rbfBehavior.solvers[solverIndex].twistAxis)
1434 Возвращает {}
```

<a id="sym-53749"></a>

## dnac::ReaderImpl::getJointTranslationRepresentation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1438 · function

```
TranslationRepresentation dnac::ReaderImpl::getJointTranslationRepresentation(std::uint16_t jointIndex) const
```

AST · строки 1438–1443

```
1439 Если (dna.jointBehaviorMetadata.jointRepresentations.size() > jointIndex)
1440   Возвращает static_cast<TranslationRepresentation>(dna.jointBehaviorMetadata.jointRepresentations[jointIndex].translation)
1442 Возвращает {}
```

<a id="sym-53750"></a>

## dnac::ReaderImpl::getJointRotationRepresentation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1446 · function

```
RotationRepresentation dnac::ReaderImpl::getJointRotationRepresentation(std::uint16_t jointIndex) const
```

AST · строки 1446–1451

```
1447 Если (dna.jointBehaviorMetadata.jointRepresentations.size() > jointIndex)
1448   Возвращает static_cast<RotationRepresentation>(dna.jointBehaviorMetadata.jointRepresentations[jointIndex].rotation)
1450 Возвращает {}
```

<a id="sym-53751"></a>

## dnac::ReaderImpl::getJointScaleRepresentation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1454 · function

```
ScaleRepresentation dnac::ReaderImpl::getJointScaleRepresentation(std::uint16_t jointIndex) const
```

AST · строки 1454–1459

```
1455 Если (dna.jointBehaviorMetadata.jointRepresentations.size() > jointIndex)
1456   Возвращает static_cast<ScaleRepresentation>(dna.jointBehaviorMetadata.jointRepresentations[jointIndex].scale)
1458 Возвращает {}
```

<a id="sym-53752"></a>

## dnac::ReaderImpl::getTwistCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1462 · function

```
std::uint16_t dnac::ReaderImpl::getTwistCount() const
```

AST · строки 1462–1464

```
1463 Возвращает static_cast<std::uint16_t>(dna.twistSwingBehavior.twists.size())
```

<a id="sym-53753"></a>

## dnac::ReaderImpl::getTwistSetupTwistAxis

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1467 · function

```
TwistAxis dnac::ReaderImpl::getTwistSetupTwistAxis(std::uint16_t twistIndex) const
```

AST · строки 1467–1472

```
1468 Если (dna.twistSwingBehavior.twists.size() > twistIndex)
1469   Возвращает static_cast<TwistAxis>(dna.twistSwingBehavior.twists[twistIndex].twistAxis)
1471 Возвращает {}
```

<a id="sym-53754"></a>

## dnac::ReaderImpl::getTwistInputControlIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1475 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getTwistInputControlIndices(std::uint16_t twistIndex) const
```

AST · строки 1475–1480

```
1476 Если (dna.twistSwingBehavior.twists.size() > twistIndex)
1477   Возвращает dna.twistSwingBehavior.twists[twistIndex].twistInputControlIndices
1479 Возвращает {}
```

<a id="sym-53755"></a>

## dnac::ReaderImpl::getTwistOutputJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1483 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getTwistOutputJointIndices(std::uint16_t twistIndex) const
```

AST · строки 1483–1488

```
1484 Если (dna.twistSwingBehavior.twists.size() > twistIndex)
1485   Возвращает dna.twistSwingBehavior.twists[twistIndex].twistOutputJointIndices
1487 Возвращает {}
```

<a id="sym-53756"></a>

## dnac::ReaderImpl::getTwistBlendWeights

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1491 · function

```
ConstArrayView<float> dnac::ReaderImpl::getTwistBlendWeights(std::uint16_t twistIndex) const
```

AST · строки 1491–1496

```
1492 Если (dna.twistSwingBehavior.twists.size() > twistIndex)
1493   Возвращает dna.twistSwingBehavior.twists[twistIndex].twistBlendWeights
1495 Возвращает {}
```

<a id="sym-53757"></a>

## dnac::ReaderImpl::getSwingCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1499 · function

```
std::uint16_t dnac::ReaderImpl::getSwingCount() const
```

AST · строки 1499–1501

```
1500 Возвращает static_cast<std::uint16_t>(dna.twistSwingBehavior.swings.size())
```

<a id="sym-53758"></a>

## dnac::ReaderImpl::getSwingSetupTwistAxis

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1504 · function

```
TwistAxis dnac::ReaderImpl::getSwingSetupTwistAxis(std::uint16_t swingIndex) const
```

AST · строки 1504–1509

```
1505 Если (dna.twistSwingBehavior.swings.size() > swingIndex)
1506   Возвращает static_cast<TwistAxis>(dna.twistSwingBehavior.swings[swingIndex].twistAxis)
1508 Возвращает {}
```

<a id="sym-53759"></a>

## dnac::ReaderImpl::getSwingInputControlIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1512 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getSwingInputControlIndices(std::uint16_t swingIndex) const
```

AST · строки 1512–1517

```
1513 Если (dna.twistSwingBehavior.swings.size() > swingIndex)
1514   Возвращает dna.twistSwingBehavior.swings[swingIndex].swingInputControlIndices
1516 Возвращает {}
```

<a id="sym-53760"></a>

## dnac::ReaderImpl::getSwingOutputJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1520 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getSwingOutputJointIndices(std::uint16_t swingIndex) const
```

AST · строки 1520–1525

```
1521 Если (dna.twistSwingBehavior.swings.size() > swingIndex)
1522   Возвращает dna.twistSwingBehavior.swings[swingIndex].swingOutputJointIndices
1524 Возвращает {}
```

<a id="sym-53761"></a>

## dnac::ReaderImpl::getSwingBlendWeights

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1528 · function

```
ConstArrayView<float> dnac::ReaderImpl::getSwingBlendWeights(std::uint16_t swingIndex) const
```

AST · строки 1528–1533

```
1529 Если (dna.twistSwingBehavior.swings.size() > swingIndex)
1530   Возвращает dna.twistSwingBehavior.swings[swingIndex].swingBlendWeights
1532 Возвращает {}
```

<a id="sym-53762"></a>

## dnac::ReaderImpl::isMLExtLoaded

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1536 · function

```
bool dnac::ReaderImpl::isMLExtLoaded() const
```

AST · строки 1536–1538

```
1537 Возвращает !dna.machineLearnedBehaviorExt.mlbTypeData.empty()
```

<a id="sym-53763"></a>

## dnac::ReaderImpl::getMLTypeCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1541 · function

```
std::uint16_t dnac::ReaderImpl::getMLTypeCount() const
```

AST · строки 1541–1546

```
1542 Если (!isMLExtLoaded())
1543   Возвращает dna.machineLearnedBehavior.neuralNetworks.empty() ? 0u : 1u
1545 Возвращает static_cast<std::uint16_t>(dna.machineLearnedBehaviorExt.mlbTypeData.size())
```

<a id="sym-53764"></a>

## dnac::ReaderImpl::getMLOperationSetCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1549 · function

```
std::uint16_t dnac::ReaderImpl::getMLOperationSetCount(std::uint16_t mlTypeIndex) const
```

AST · строки 1549–1557

```
1550 Если (!isMLExtLoaded())
1551   Возвращает dna.machineLearnedBehavior.neuralNetworks.empty() ? 0u : 3u
1553 Если (dna.machineLearnedBehaviorExt.mlbTypeData.size() > mlTypeIndex)
1554   Возвращает static_cast<std::uint16_t>(dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex].operations.size())
1556 Возвращает {}
```

<a id="sym-53765"></a>

## dnac::ReaderImpl::getMLOperationCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1560 · function

```
std::uint16_t dnac::ReaderImpl::getMLOperationCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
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

<a id="sym-53766"></a>

## dnac::ReaderImpl::getMLOperationType

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1575 · function

```
MachineLearnedBehaviorOperationType dnac::ReaderImpl::getMLOperationType(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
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

<a id="sym-53767"></a>

## dnac::ReaderImpl::getMLOperationParameters

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1600 · function

```
ConstArrayView<std::uint32_t> dnac::ReaderImpl::getMLOperationParameters(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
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

<a id="sym-53768"></a>

## dnac::ReaderImpl::getMLOperationDependencyOperationSetIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1628 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getMLOperationDependencyOperationSetIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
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

<a id="sym-53769"></a>

## dnac::ReaderImpl::getMLOperationDependencyOperationIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1656 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getMLOperationDependencyOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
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

<a id="sym-53770"></a>

## dnac::ReaderImpl::getMLOperationIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1683 · function

```
std::uint16_t dnac::ReaderImpl::getMLOperationIndexListCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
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

<a id="sym-53771"></a>

## dnac::ReaderImpl::getMLOperationIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1700 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getMLOperationIndicesForLOD(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t lod) const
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

<a id="sym-53772"></a>

## dnac::ReaderImpl::getMLJointsInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1718 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getMLJointsInputIndices() const
```

AST · строки 1718–1723

```
1719 Если (!isMLExtLoaded())
1720   Возвращает {}
1722 Возвращает dna.machineLearnedBehaviorExt.mlbJoints.inputIndices
```

<a id="sym-53773"></a>

## dnac::ReaderImpl::getMLJointsOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1726 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getMLJointsOutputIndices() const
```

AST · строки 1726–1731

```
1727 Если (!isMLExtLoaded())
1728   Возвращает {}
1730 Возвращает dna.machineLearnedBehaviorExt.mlbJoints.outputIndices
```

<a id="sym-53774"></a>

## dnac::ReaderImpl::getMLJointsParameterKeys

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1734 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getMLJointsParameterKeys() const
```

AST · строки 1734–1739

```
1735 Если (!isMLExtLoaded())
1736   Возвращает {}
1738 Возвращает dna.machineLearnedBehaviorExt.mlbJoints.parameterKeys
```

<a id="sym-53775"></a>

## dnac::ReaderImpl::getMLJointsParameterValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/ReaderImpl.h, строка 1742 · function

```
ConstArrayView<std::uint16_t> dnac::ReaderImpl::getMLJointsParameterValues() const
```

AST · строки 1742–1747

```
1743 Если (!isMLExtLoaded())
1744   Возвращает {}
1746 Возвращает dna.machineLearnedBehaviorExt.mlbJoints.parameterValues
```

<a id="sym-53776"></a>

## dnac::SurjectiveMapping::SurjectiveMapping

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/SurjectiveMapping.h, строка 28 · function

```
dnac::SurjectiveMapping::SurjectiveMapping(MemoryResource * memRes)
```

AST · строки 28–31

```
28 Инициализирует — : from{memRes}, to{memRes}
30 Пустое тело функции.
```

<a id="sym-53777"></a>

## dnac::SurjectiveMapping::get

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/SurjectiveMapping.h, строка 33 · function

```
Pair dnac::SurjectiveMapping::get(std::size_t index) const
```

AST · строки 33–36

```
34 Вызывает assert(index < size())
35 Возвращает {from[index], to[index]}
```

<a id="sym-53778"></a>

## dnac::SurjectiveMapping::add

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/SurjectiveMapping.h, строка 38 · function

```
void dnac::SurjectiveMapping::add(TFrom from_,TTo to_)
```

AST · строки 38–41

```
39 Вызывает from.push_back(from_)
40 Вызывает to.push_back(to_)
```

<a id="sym-53779"></a>

## dnac::SurjectiveMapping::set

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/SurjectiveMapping.h, строка 43 · function

```
void dnac::SurjectiveMapping::set(std::size_t index,TFrom from_,TTo to_)
```

AST · строки 43–50

```
44 Если (index >= size())
45   Вызывает from.resize(index + 1ul)
46   Вызывает to.resize(index + 1ul)
48 Записывает в from[index] значение from_
49 Записывает в to[index] значение to_
```

<a id="sym-53780"></a>

## dnac::SurjectiveMapping::removeIf

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/SurjectiveMapping.h, строка 52 · function

```
void dnac::SurjectiveMapping::removeIf(std::function<bool (const TFrom &,const TTo &)> predicate)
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

<a id="sym-53781"></a>

## dnac::SurjectiveMapping::updateFrom

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/SurjectiveMapping.h, строка 69 · function

```
void dnac::SurjectiveMapping::updateFrom(const UnorderedMap<TFrom,TFrom> & mapping)
```

Передаёт управление update с аргументами from, mapping. Сам вызов записан как отдельная инструкция.

AST · строки 69–71

```
70 Вызывает update(from, mapping)
```

<a id="sym-53782"></a>

## dnac::SurjectiveMapping::updateTo

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/SurjectiveMapping.h, строка 73 · function

```
void dnac::SurjectiveMapping::updateTo(const UnorderedMap<TTo,TTo> & mapping)
```

Передаёт управление update с аргументами to, mapping. Сам вызов записан как отдельная инструкция.

AST · строки 73–75

```
74 Вызывает update(to, mapping)
```

<a id="sym-53783"></a>

## dnac::SurjectiveMapping::size

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/SurjectiveMapping.h, строка 77 · function

```
std::size_t dnac::SurjectiveMapping::size() const
```

AST · строки 77–80

```
78 Вызывает assert(from.size() == to.size())
79 Возвращает from.size()
```

<a id="sym-53784"></a>

## dnac::SurjectiveMapping::clear

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/SurjectiveMapping.h, строка 82 · function

```
void dnac::SurjectiveMapping::clear()
```

AST · строки 82–85

```
83 Вызывает from.clear()
84 Вызывает to.clear()
```

<a id="sym-53785"></a>

## dnac::SurjectiveMapping::update

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/SurjectiveMapping.h, строка 89 · function

```
void dnac::SurjectiveMapping::update(Vector<U> & target,const UnorderedMap<U,U> & mapping)
```

AST · строки 89–91

```
90 Вызывает std::transform(target.begin(), target.end(), target.begin(), [&mapping](U oldValue) { return mapping.at(oldValue); })
```

<a id="sym-53786"></a>

## dnac::SurjectiveMapping::update::__anoncf1e08050102

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/SurjectiveMapping.h, строка 90 · function

```
dnac::SurjectiveMapping::update::__anoncf1e08050102(U oldValue)
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — [&mapping]
90 Возвращает mapping.at(oldValue)
```

<a id="sym-53787"></a>

## dnac::ensureHasSize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 28 · function

```
std::enable_if<std::is_constructible<typename TContainer::value_type,MemoryResource * >::value>::type dnac::ensureHasSize(TContainer & target,std::size_t size)
```

AST с фрагментами · строки 28–33

```
29 Вызывает target.reserve(size)
30 Цикл с условием — while (target.size() < size)
31   Вызывает target.push_back(typename TContainer::value_type(target.get_allocator().getMemoryResource()))
```

<a id="sym-53788"></a>

## dnac::ensureHasSize

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 37 · function

```
std::enable_if<!std::is_constructible<typename TContainer::value_type,MemoryResource * >::value>::type dnac::ensureHasSize(TContainer & target,std::size_t size)
```

AST · строки 37–41

```
38 Если (target.size() < size)
39   Вызывает target.resize(size)
```

<a id="sym-53789"></a>

## dnac::getAt

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 44 · function

```
std::enable_if<std::is_integral<U>::value,typename TContainer::value_type &>::type dnac::getAt(TContainer & target,U index)
```

AST · строки 44–47

```
45 Вызывает ensureHasSize(target, index + 1ul)
46 Возвращает target[index]
```

<a id="sym-53790"></a>

## dnac::setAt

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 50 · function

```
std::enable_if<std::is_integral<TSize>::value>::type dnac::setAt(TContainer & target,TSize index,const TValue & value)
```

AST · строки 50–52

```
51 Записывает в getAt(target, index) значение value
```

<a id="sym-53791"></a>

## dnac::WriterImpl::WriterImpl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 57 · prototype

```
dnac::WriterImpl::WriterImpl(MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0054.md#sym-53965)

<a id="sym-53792"></a>

## dnac::WriterImpl::setFileFormatGeneration

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 60 · prototype

```
void dnac::WriterImpl::setFileFormatGeneration(std::uint16_t generation)
```

[Разбор связанной реализации](symbols-0054.md#sym-53966)

Комментарий исходника

```
HeaderWriter methods
```

<a id="sym-53793"></a>

## dnac::WriterImpl::setFileFormatVersion

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 61 · prototype

```
void dnac::WriterImpl::setFileFormatVersion(std::uint16_t version)
```

[Разбор связанной реализации](symbols-0054.md#sym-53967)

<a id="sym-53794"></a>

## dnac::WriterImpl::setName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 64 · prototype

```
void dnac::WriterImpl::setName(const char * name)
```

[Разбор связанной реализации](symbols-0054.md#sym-53968)

Комментарий исходника

```
DescriptorWriter methods
```

<a id="sym-53795"></a>

## dnac::WriterImpl::setArchetype

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 65 · prototype

```
void dnac::WriterImpl::setArchetype(Archetype archetype)
```

[Разбор связанной реализации](symbols-0054.md#sym-53969)

<a id="sym-53796"></a>

## dnac::WriterImpl::setGender

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 66 · prototype

```
void dnac::WriterImpl::setGender(Gender gender)
```

[Разбор связанной реализации](symbols-0054.md#sym-53970)

<a id="sym-53797"></a>

## dnac::WriterImpl::setAge

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 67 · prototype

```
void dnac::WriterImpl::setAge(std::uint16_t age)
```

[Разбор связанной реализации](symbols-0054.md#sym-53971)

<a id="sym-53798"></a>

## dnac::WriterImpl::clearMetaData

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 68 · prototype

```
void dnac::WriterImpl::clearMetaData()
```

[Разбор связанной реализации](symbols-0054.md#sym-53972)

<a id="sym-53799"></a>

## dnac::WriterImpl::setMetaData

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 69 · prototype

```
void dnac::WriterImpl::setMetaData(const char * key,const char * value)
```

[Разбор связанной реализации](symbols-0054.md#sym-53973)

<a id="sym-53800"></a>

## dnac::WriterImpl::setTranslationUnit

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 70 · prototype

```
void dnac::WriterImpl::setTranslationUnit(TranslationUnit unit)
```

[Разбор связанной реализации](symbols-0054.md#sym-53975)

<a id="sym-53801"></a>

## dnac::WriterImpl::setRotationUnit

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 71 · prototype

```
void dnac::WriterImpl::setRotationUnit(RotationUnit unit)
```

[Разбор связанной реализации](symbols-0054.md#sym-53976)

<a id="sym-53802"></a>

## dnac::WriterImpl::setCoordinateSystem

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 72 · prototype

```
void dnac::WriterImpl::setCoordinateSystem(CoordinateSystem system)
```

[Разбор связанной реализации](symbols-0054.md#sym-53977)

<a id="sym-53803"></a>

## dnac::WriterImpl::setRotationSequence

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 73 · prototype

```
void dnac::WriterImpl::setRotationSequence(RotationSequence rotationSequence)
```

[Разбор связанной реализации](symbols-0054.md#sym-53978)

<a id="sym-53804"></a>

## dnac::WriterImpl::setRotationSign

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 74 · prototype

```
void dnac::WriterImpl::setRotationSign(const RotationSign & rotationSign)
```

[Разбор связанной реализации](symbols-0054.md#sym-53979)

<a id="sym-53805"></a>

## dnac::WriterImpl::setFaceWindingOrder

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 75 · prototype

```
void dnac::WriterImpl::setFaceWindingOrder(FaceWindingOrder faceWindingOrder)
```

[Разбор связанной реализации](symbols-0054.md#sym-53980)

<a id="sym-53806"></a>

## dnac::WriterImpl::setLODCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 76 · prototype

```
void dnac::WriterImpl::setLODCount(std::uint16_t lodCount)
```

[Разбор связанной реализации](symbols-0054.md#sym-53981)

<a id="sym-53807"></a>

## dnac::WriterImpl::setDBMaxLOD

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 77 · prototype

```
void dnac::WriterImpl::setDBMaxLOD(std::uint16_t lod)
```

[Разбор связанной реализации](symbols-0054.md#sym-53982)

<a id="sym-53808"></a>

## dnac::WriterImpl::setDBComplexity

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 78 · prototype

```
void dnac::WriterImpl::setDBComplexity(const char * name)
```

[Разбор связанной реализации](symbols-0054.md#sym-53983)

<a id="sym-53809"></a>

## dnac::WriterImpl::setDBName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 79 · prototype

```
void dnac::WriterImpl::setDBName(const char * name)
```

[Разбор связанной реализации](symbols-0054.md#sym-53984)

<a id="sym-53810"></a>

## dnac::WriterImpl::clearGUIControlNames

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 82 · prototype

```
void dnac::WriterImpl::clearGUIControlNames()
```

[Разбор связанной реализации](symbols-0054.md#sym-53985)

Комментарий исходника

```
DefinitionWriter methods
```

<a id="sym-53811"></a>

## dnac::WriterImpl::setGUIControlName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 83 · prototype

```
void dnac::WriterImpl::setGUIControlName(std::uint16_t index,const char * name)
```

[Разбор связанной реализации](symbols-0054.md#sym-53986)

<a id="sym-53812"></a>

## dnac::WriterImpl::clearRawControlNames

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 84 · prototype

```
void dnac::WriterImpl::clearRawControlNames()
```

[Разбор связанной реализации](symbols-0054.md#sym-53987)

<a id="sym-53813"></a>

## dnac::WriterImpl::setRawControlName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 85 · prototype

```
void dnac::WriterImpl::setRawControlName(std::uint16_t index,const char * name)
```

[Разбор связанной реализации](symbols-0054.md#sym-53988)

<a id="sym-53814"></a>

## dnac::WriterImpl::clearJointNames

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 86 · prototype

```
void dnac::WriterImpl::clearJointNames()
```

[Разбор связанной реализации](symbols-0054.md#sym-53989)

<a id="sym-53815"></a>

## dnac::WriterImpl::setJointName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 87 · prototype

```
void dnac::WriterImpl::setJointName(std::uint16_t index,const char * name)
```

[Разбор связанной реализации](symbols-0054.md#sym-53990)

<a id="sym-53816"></a>

## dnac::WriterImpl::clearJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 88 · prototype

```
void dnac::WriterImpl::clearJointIndices()
```

[Разбор связанной реализации](symbols-0054.md#sym-53991)

<a id="sym-53817"></a>

## dnac::WriterImpl::setJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 89 · prototype

```
void dnac::WriterImpl::setJointIndices(std::uint16_t index,const std::uint16_t * jointIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0054.md#sym-53992)

<a id="sym-53818"></a>

## dnac::WriterImpl::clearLODJointMappings

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 90 · prototype

```
void dnac::WriterImpl::clearLODJointMappings()
```

[Разбор связанной реализации](symbols-0054.md#sym-53993)

<a id="sym-53819"></a>

## dnac::WriterImpl::setLODJointMapping

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 91 · prototype

```
void dnac::WriterImpl::setLODJointMapping(std::uint16_t lod,std::uint16_t index)
```

[Разбор связанной реализации](symbols-0054.md#sym-53994)

<a id="sym-53820"></a>

## dnac::WriterImpl::clearBlendShapeChannelNames

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 92 · prototype

```
void dnac::WriterImpl::clearBlendShapeChannelNames()
```

[Разбор связанной реализации](symbols-0054.md#sym-53996)

<a id="sym-53821"></a>

## dnac::WriterImpl::setJointHierarchy

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 93 · prototype

```
void dnac::WriterImpl::setJointHierarchy(const std::uint16_t * jointIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0054.md#sym-53995)

<a id="sym-53822"></a>

## dnac::WriterImpl::setBlendShapeChannelName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 94 · prototype

```
void dnac::WriterImpl::setBlendShapeChannelName(std::uint16_t index,const char * name)
```

[Разбор связанной реализации](symbols-0054.md#sym-53997)

<a id="sym-53823"></a>

## dnac::WriterImpl::clearBlendShapeChannelIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 95 · prototype

```
void dnac::WriterImpl::clearBlendShapeChannelIndices()
```

[Разбор связанной реализации](symbols-0054.md#sym-53998)

<a id="sym-53824"></a>

## dnac::WriterImpl::setBlendShapeChannelIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 96 · prototype

```
void dnac::WriterImpl::setBlendShapeChannelIndices(std::uint16_t index,const std::uint16_t * blendShapeChannelIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0054.md#sym-53999)

<a id="sym-53825"></a>

## dnac::WriterImpl::clearLODBlendShapeChannelMappings

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 99 · prototype

```
void dnac::WriterImpl::clearLODBlendShapeChannelMappings()
```

[Разбор связанной реализации](symbols-0054.md#sym-54000)

<a id="sym-53826"></a>

## dnac::WriterImpl::setLODBlendShapeChannelMapping

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 100 · prototype

```
void dnac::WriterImpl::setLODBlendShapeChannelMapping(std::uint16_t lod,std::uint16_t index)
```

[Разбор связанной реализации](symbols-0055.md#sym-54001)

<a id="sym-53827"></a>

## dnac::WriterImpl::clearAnimatedMapNames

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 101 · prototype

```
void dnac::WriterImpl::clearAnimatedMapNames()
```

[Разбор связанной реализации](symbols-0055.md#sym-54002)

<a id="sym-53828"></a>

## dnac::WriterImpl::setAnimatedMapName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 102 · prototype

```
void dnac::WriterImpl::setAnimatedMapName(std::uint16_t index,const char * name)
```

[Разбор связанной реализации](symbols-0055.md#sym-54003)

<a id="sym-53829"></a>

## dnac::WriterImpl::clearAnimatedMapIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 103 · prototype

```
void dnac::WriterImpl::clearAnimatedMapIndices()
```

[Разбор связанной реализации](symbols-0055.md#sym-54004)

<a id="sym-53830"></a>

## dnac::WriterImpl::setAnimatedMapIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 104 · prototype

```
void dnac::WriterImpl::setAnimatedMapIndices(std::uint16_t index,const std::uint16_t * animatedMapIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54005)

<a id="sym-53831"></a>

## dnac::WriterImpl::clearLODAnimatedMapMappings

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 105 · prototype

```
void dnac::WriterImpl::clearLODAnimatedMapMappings()
```

[Разбор связанной реализации](symbols-0055.md#sym-54006)

<a id="sym-53832"></a>

## dnac::WriterImpl::setLODAnimatedMapMapping

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 106 · prototype

```
void dnac::WriterImpl::setLODAnimatedMapMapping(std::uint16_t lod,std::uint16_t index)
```

[Разбор связанной реализации](symbols-0055.md#sym-54007)

<a id="sym-53833"></a>

## dnac::WriterImpl::clearMeshNames

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 107 · prototype

```
void dnac::WriterImpl::clearMeshNames()
```

[Разбор связанной реализации](symbols-0055.md#sym-54008)

<a id="sym-53834"></a>

## dnac::WriterImpl::setMeshName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 108 · prototype

```
void dnac::WriterImpl::setMeshName(std::uint16_t index,const char * name)
```

[Разбор связанной реализации](symbols-0055.md#sym-54009)

<a id="sym-53835"></a>

## dnac::WriterImpl::clearMeshIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 109 · prototype

```
void dnac::WriterImpl::clearMeshIndices()
```

[Разбор связанной реализации](symbols-0055.md#sym-54010)

<a id="sym-53836"></a>

## dnac::WriterImpl::setMeshIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 110 · prototype

```
void dnac::WriterImpl::setMeshIndices(std::uint16_t index,const std::uint16_t * meshIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54011)

<a id="sym-53837"></a>

## dnac::WriterImpl::clearLODMeshMappings

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 111 · prototype

```
void dnac::WriterImpl::clearLODMeshMappings()
```

[Разбор связанной реализации](symbols-0055.md#sym-54012)

<a id="sym-53838"></a>

## dnac::WriterImpl::setLODMeshMapping

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 112 · prototype

```
void dnac::WriterImpl::setLODMeshMapping(std::uint16_t lod,std::uint16_t index)
```

[Разбор связанной реализации](symbols-0055.md#sym-54013)

<a id="sym-53839"></a>

## dnac::WriterImpl::clearMeshBlendShapeChannelMappings

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 113 · prototype

```
void dnac::WriterImpl::clearMeshBlendShapeChannelMappings()
```

[Разбор связанной реализации](symbols-0055.md#sym-54014)

<a id="sym-53840"></a>

## dnac::WriterImpl::setMeshBlendShapeChannelMapping

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 114 · prototype

```
void dnac::WriterImpl::setMeshBlendShapeChannelMapping(std::uint32_t index,std::uint16_t meshIndex,std::uint16_t blendShapeChannelIndex)
```

[Разбор связанной реализации](symbols-0055.md#sym-54015)

<a id="sym-53841"></a>

## dnac::WriterImpl::setNeutralJointTranslations

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 117 · prototype

```
void dnac::WriterImpl::setNeutralJointTranslations(const Vector3 * translations,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54016)

<a id="sym-53842"></a>

## dnac::WriterImpl::setNeutralJointRotations

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 118 · prototype

```
void dnac::WriterImpl::setNeutralJointRotations(const Vector3 * rotations,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54017)

<a id="sym-53843"></a>

## dnac::WriterImpl::setGUIToRawInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 121 · prototype

```
void dnac::WriterImpl::setGUIToRawInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54018)

Комментарий исходника

```
BehaviorWriter methods
```

<a id="sym-53844"></a>

## dnac::WriterImpl::setGUIToRawOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 122 · prototype

```
void dnac::WriterImpl::setGUIToRawOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54019)

<a id="sym-53845"></a>

## dnac::WriterImpl::setGUIToRawFromValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 123 · prototype

```
void dnac::WriterImpl::setGUIToRawFromValues(const float * fromValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54020)

<a id="sym-53846"></a>

## dnac::WriterImpl::setGUIToRawToValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 124 · prototype

```
void dnac::WriterImpl::setGUIToRawToValues(const float * toValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54021)

<a id="sym-53847"></a>

## dnac::WriterImpl::setGUIToRawSlopeValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 125 · prototype

```
void dnac::WriterImpl::setGUIToRawSlopeValues(const float * slopeValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54022)

<a id="sym-53848"></a>

## dnac::WriterImpl::setGUIToRawCutValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 126 · prototype

```
void dnac::WriterImpl::setGUIToRawCutValues(const float * cutValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54023)

<a id="sym-53849"></a>

## dnac::WriterImpl::setPSDCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 127 · prototype

```
void dnac::WriterImpl::setPSDCount(std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54024)

<a id="sym-53850"></a>

## dnac::WriterImpl::setPSDRowIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 128 · prototype

```
void dnac::WriterImpl::setPSDRowIndices(const std::uint16_t * rowIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54025)

<a id="sym-53851"></a>

## dnac::WriterImpl::setPSDColumnIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 129 · prototype

```
void dnac::WriterImpl::setPSDColumnIndices(const std::uint16_t * columnIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54026)

<a id="sym-53852"></a>

## dnac::WriterImpl::setPSDValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 130 · prototype

```
void dnac::WriterImpl::setPSDValues(const float * weights,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54027)

<a id="sym-53853"></a>

## dnac::WriterImpl::setJointRowCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 131 · prototype

```
void dnac::WriterImpl::setJointRowCount(std::uint16_t rowCount)
```

[Разбор связанной реализации](symbols-0055.md#sym-54028)

<a id="sym-53854"></a>

## dnac::WriterImpl::setJointColumnCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 132 · prototype

```
void dnac::WriterImpl::setJointColumnCount(std::uint16_t columnCount)
```

[Разбор связанной реализации](symbols-0055.md#sym-54029)

<a id="sym-53855"></a>

## dnac::WriterImpl::clearJointGroups

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 133 · prototype

```
void dnac::WriterImpl::clearJointGroups()
```

[Разбор связанной реализации](symbols-0055.md#sym-54030)

<a id="sym-53856"></a>

## dnac::WriterImpl::deleteJointGroup

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 134 · prototype

```
void dnac::WriterImpl::deleteJointGroup(std::uint16_t jointGroupIndex)
```

[Разбор связанной реализации](symbols-0055.md#sym-54031)

<a id="sym-53857"></a>

## dnac::WriterImpl::setJointGroupLODs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 135 · prototype

```
void dnac::WriterImpl::setJointGroupLODs(std::uint16_t jointGroupIndex,const std::uint16_t * lods,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54032)

<a id="sym-53858"></a>

## dnac::WriterImpl::setJointGroupInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 136 · prototype

```
void dnac::WriterImpl::setJointGroupInputIndices(std::uint16_t jointGroupIndex,const std::uint16_t * inputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54033)

<a id="sym-53859"></a>

## dnac::WriterImpl::setJointGroupOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 139 · prototype

```
void dnac::WriterImpl::setJointGroupOutputIndices(std::uint16_t jointGroupIndex,const std::uint16_t * outputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54034)

<a id="sym-53860"></a>

## dnac::WriterImpl::setJointGroupValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 142 · prototype

```
void dnac::WriterImpl::setJointGroupValues(std::uint16_t jointGroupIndex,const float * values,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54035)

<a id="sym-53861"></a>

## dnac::WriterImpl::setJointGroupJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 143 · prototype

```
void dnac::WriterImpl::setJointGroupJointIndices(std::uint16_t jointGroupIndex,const std::uint16_t * jointIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54036)

<a id="sym-53862"></a>

## dnac::WriterImpl::setBlendShapeChannelLODs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 146 · prototype

```
void dnac::WriterImpl::setBlendShapeChannelLODs(const std::uint16_t * lods,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54037)

<a id="sym-53863"></a>

## dnac::WriterImpl::setBlendShapeChannelInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 147 · prototype

```
void dnac::WriterImpl::setBlendShapeChannelInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54038)

<a id="sym-53864"></a>

## dnac::WriterImpl::setBlendShapeChannelOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 148 · prototype

```
void dnac::WriterImpl::setBlendShapeChannelOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54039)

<a id="sym-53865"></a>

## dnac::WriterImpl::setAnimatedMapLODs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 149 · prototype

```
void dnac::WriterImpl::setAnimatedMapLODs(const std::uint16_t * lods,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54040)

<a id="sym-53866"></a>

## dnac::WriterImpl::setAnimatedMapInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 150 · prototype

```
void dnac::WriterImpl::setAnimatedMapInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54041)

<a id="sym-53867"></a>

## dnac::WriterImpl::setAnimatedMapOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 151 · prototype

```
void dnac::WriterImpl::setAnimatedMapOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54042)

<a id="sym-53868"></a>

## dnac::WriterImpl::setAnimatedMapFromValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 152 · prototype

```
void dnac::WriterImpl::setAnimatedMapFromValues(const float * fromValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54043)

<a id="sym-53869"></a>

## dnac::WriterImpl::setAnimatedMapToValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 153 · prototype

```
void dnac::WriterImpl::setAnimatedMapToValues(const float * toValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54044)

<a id="sym-53870"></a>

## dnac::WriterImpl::setAnimatedMapSlopeValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 154 · prototype

```
void dnac::WriterImpl::setAnimatedMapSlopeValues(const float * slopeValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54045)

<a id="sym-53871"></a>

## dnac::WriterImpl::setAnimatedMapCutValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 155 · prototype

```
void dnac::WriterImpl::setAnimatedMapCutValues(const float * cutValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54046)

<a id="sym-53872"></a>

## dnac::WriterImpl::clearMeshes

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 158 · prototype

```
void dnac::WriterImpl::clearMeshes()
```

[Разбор связанной реализации](symbols-0055.md#sym-54047)

Комментарий исходника

```
GeometryWriter methods
```

<a id="sym-53873"></a>

## dnac::WriterImpl::deleteMesh

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 159 · prototype

```
void dnac::WriterImpl::deleteMesh(std::uint16_t meshIndex)
```

[Разбор связанной реализации](symbols-0055.md#sym-54048)

<a id="sym-53874"></a>

## dnac::WriterImpl::setVertexPositions

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 160 · prototype

```
void dnac::WriterImpl::setVertexPositions(std::uint16_t meshIndex,const Position * positions,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54049)

<a id="sym-53875"></a>

## dnac::WriterImpl::setVertexTextureCoordinates

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 161 · prototype

```
void dnac::WriterImpl::setVertexTextureCoordinates(std::uint16_t meshIndex,const TextureCoordinate * textureCoordinates,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54050)

<a id="sym-53876"></a>

## dnac::WriterImpl::setVertexNormals

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 164 · prototype

```
void dnac::WriterImpl::setVertexNormals(std::uint16_t meshIndex,const Normal * normals,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54051)

<a id="sym-53877"></a>

## dnac::WriterImpl::setVertexLayouts

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 165 · prototype

```
void dnac::WriterImpl::setVertexLayouts(std::uint16_t meshIndex,const VertexLayout * layouts,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54052)

<a id="sym-53878"></a>

## dnac::WriterImpl::clearFaceVertexLayoutIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 166 · prototype

```
void dnac::WriterImpl::clearFaceVertexLayoutIndices(std::uint16_t meshIndex)
```

[Разбор связанной реализации](symbols-0055.md#sym-54053)

<a id="sym-53879"></a>

## dnac::WriterImpl::setFaceVertexLayoutIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 167 · prototype

```
void dnac::WriterImpl::setFaceVertexLayoutIndices(std::uint16_t meshIndex,std::uint32_t faceIndex,const std::uint32_t * layoutIndices,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54054)

<a id="sym-53880"></a>

## dnac::WriterImpl::setMaximumInfluencePerVertex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 171 · prototype

```
void dnac::WriterImpl::setMaximumInfluencePerVertex(std::uint16_t meshIndex,std::uint16_t maxInfluenceCount)
```

[Разбор связанной реализации](symbols-0055.md#sym-54055)

<a id="sym-53881"></a>

## dnac::WriterImpl::clearSkinWeights

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 172 · prototype

```
void dnac::WriterImpl::clearSkinWeights(std::uint16_t meshIndex)
```

[Разбор связанной реализации](symbols-0055.md#sym-54056)

<a id="sym-53882"></a>

## dnac::WriterImpl::setSkinWeightsValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 173 · prototype

```
void dnac::WriterImpl::setSkinWeightsValues(std::uint16_t meshIndex,std::uint32_t vertexIndex,const float * weights,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54057)

<a id="sym-53883"></a>

## dnac::WriterImpl::setSkinWeightsJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 177 · prototype

```
void dnac::WriterImpl::setSkinWeightsJointIndices(std::uint16_t meshIndex,std::uint32_t vertexIndex,const std::uint16_t * jointIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54058)

<a id="sym-53884"></a>

## dnac::WriterImpl::clearBlendShapeTargets

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 181 · prototype

```
void dnac::WriterImpl::clearBlendShapeTargets(std::uint16_t meshIndex)
```

[Разбор связанной реализации](symbols-0055.md#sym-54059)

<a id="sym-53885"></a>

## dnac::WriterImpl::setBlendShapeChannelIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 182 · prototype

```
void dnac::WriterImpl::setBlendShapeChannelIndex(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,std::uint16_t blendShapeChannelIndex)
```

[Разбор связанной реализации](symbols-0055.md#sym-54060)

<a id="sym-53886"></a>

## dnac::WriterImpl::setBlendShapeTargetDeltas

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 185 · prototype

```
void dnac::WriterImpl::setBlendShapeTargetDeltas(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,const Delta * deltas,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54061)

<a id="sym-53887"></a>

## dnac::WriterImpl::setBlendShapeTargetVertexIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 189 · prototype

```
void dnac::WriterImpl::setBlendShapeTargetVertexIndices(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,const std::uint32_t * vertexIndices,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54062)

<a id="sym-53888"></a>

## dnac::WriterImpl::clearMLControlNames

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 195 · prototype

```
void dnac::WriterImpl::clearMLControlNames()
```

[Разбор связанной реализации](symbols-0055.md#sym-54063)

Комментарий исходника

```
MachineLearnedBehaviorWriter methods
```

<a id="sym-53889"></a>

## dnac::WriterImpl::setMLControlName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 196 · prototype

```
void dnac::WriterImpl::setMLControlName(std::uint16_t index,const char * name)
```

[Разбор связанной реализации](symbols-0055.md#sym-54064)

<a id="sym-53890"></a>

## dnac::WriterImpl::clearNeuralNetworks

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 197 · prototype

```
void dnac::WriterImpl::clearNeuralNetworks()
```

[Разбор связанной реализации](symbols-0055.md#sym-54065)

<a id="sym-53891"></a>

## dnac::WriterImpl::clearNeuralNetworkIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 198 · prototype

```
void dnac::WriterImpl::clearNeuralNetworkIndices()
```

[Разбор связанной реализации](symbols-0055.md#sym-54066)

<a id="sym-53892"></a>

## dnac::WriterImpl::setNeuralNetworkIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 199 · prototype

```
void dnac::WriterImpl::setNeuralNetworkIndices(std::uint16_t index,const std::uint16_t * netIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54067)

<a id="sym-53893"></a>

## dnac::WriterImpl::clearMeshRegionNames

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 200 · prototype

```
void dnac::WriterImpl::clearMeshRegionNames()
```

[Разбор связанной реализации](symbols-0055.md#sym-54070)

<a id="sym-53894"></a>

## dnac::WriterImpl::clearMeshRegionNames

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 201 · prototype

```
void dnac::WriterImpl::clearMeshRegionNames(std::uint16_t meshIndex)
```

[Разбор связанной реализации](symbols-0055.md#sym-54071)

<a id="sym-53895"></a>

## dnac::WriterImpl::setMeshRegionName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 202 · prototype

```
void dnac::WriterImpl::setMeshRegionName(std::uint16_t meshIndex,std::uint16_t regionIndex,const char * name)
```

[Разбор связанной реализации](symbols-0055.md#sym-54072)

<a id="sym-53896"></a>

## dnac::WriterImpl::clearLODNeuralNetworkMappings

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 203 · prototype

```
void dnac::WriterImpl::clearLODNeuralNetworkMappings()
```

[Разбор связанной реализации](symbols-0055.md#sym-54068)

<a id="sym-53897"></a>

## dnac::WriterImpl::setLODNeuralNetworkMapping

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 204 · prototype

```
void dnac::WriterImpl::setLODNeuralNetworkMapping(std::uint16_t lod,std::uint16_t index)
```

[Разбор связанной реализации](symbols-0055.md#sym-54069)

<a id="sym-53898"></a>

## dnac::WriterImpl::clearNeuralNetworkIndicesPerMeshRegion

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 205 · prototype

```
void dnac::WriterImpl::clearNeuralNetworkIndicesPerMeshRegion()
```

[Разбор связанной реализации](symbols-0055.md#sym-54073)

<a id="sym-53899"></a>

## dnac::WriterImpl::setNeuralNetworkIndicesForMeshRegion

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 206 · prototype

```
void dnac::WriterImpl::setNeuralNetworkIndicesForMeshRegion(std::uint16_t meshIndex,std::uint16_t regionIndex,const std::uint16_t * netIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54074)

<a id="sym-53900"></a>

## dnac::WriterImpl::deleteNeuralNetwork

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 210 · prototype

```
void dnac::WriterImpl::deleteNeuralNetwork(std::uint16_t netIndex)
```

[Разбор связанной реализации](symbols-0055.md#sym-54075)

<a id="sym-53901"></a>

## dnac::WriterImpl::setNeuralNetworkInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 211 · prototype

```
void dnac::WriterImpl::setNeuralNetworkInputIndices(std::uint16_t netIndex,const std::uint16_t * inputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54076)

<a id="sym-53902"></a>

## dnac::WriterImpl::setNeuralNetworkOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 212 · prototype

```
void dnac::WriterImpl::setNeuralNetworkOutputIndices(std::uint16_t netIndex,const std::uint16_t * outputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54077)

<a id="sym-53903"></a>

## dnac::WriterImpl::clearNeuralNetworkLayers

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 213 · prototype

```
void dnac::WriterImpl::clearNeuralNetworkLayers(std::uint16_t netIndex)
```

[Разбор связанной реализации](symbols-0055.md#sym-54078)

<a id="sym-53904"></a>

## dnac::WriterImpl::setNeuralNetworkLayerActivationFunction

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 214 · prototype

```
void dnac::WriterImpl::setNeuralNetworkLayerActivationFunction(std::uint16_t netIndex,std::uint16_t layerIndex,ActivationFunction function)
```

[Разбор связанной реализации](symbols-0055.md#sym-54079)

<a id="sym-53905"></a>

## dnac::WriterImpl::setNeuralNetworkLayerActivationFunctionParameters

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 217 · prototype

```
void dnac::WriterImpl::setNeuralNetworkLayerActivationFunctionParameters(std::uint16_t netIndex,std::uint16_t layerIndex,const float * activationFunctionParameters,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54080)

<a id="sym-53906"></a>

## dnac::WriterImpl::setNeuralNetworkLayerBiases

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 221 · prototype

```
void dnac::WriterImpl::setNeuralNetworkLayerBiases(std::uint16_t netIndex,std::uint16_t layerIndex,const float * biases,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54081)

<a id="sym-53907"></a>

## dnac::WriterImpl::setNeuralNetworkLayerWeights

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 225 · prototype

```
void dnac::WriterImpl::setNeuralNetworkLayerWeights(std::uint16_t netIndex,std::uint16_t layerIndex,const float * weights,std::uint32_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54082)

<a id="sym-53908"></a>

## dnac::WriterImpl::clearRBFPoses

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 231 · prototype

```
void dnac::WriterImpl::clearRBFPoses()
```

[Разбор связанной реализации](symbols-0055.md#sym-54083)

Комментарий исходника

```
RBFBehaviorWriter methods
```

<a id="sym-53909"></a>

## dnac::WriterImpl::setRBFPoseName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 232 · prototype

```
void dnac::WriterImpl::setRBFPoseName(std::uint16_t poseIndex,const char * name)
```

[Разбор связанной реализации](symbols-0055.md#sym-54084)

<a id="sym-53910"></a>

## dnac::WriterImpl::setRBFPoseScale

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 233 · prototype

```
void dnac::WriterImpl::setRBFPoseScale(std::uint16_t poseIndex,float scale)
```

[Разбор связанной реализации](symbols-0055.md#sym-54085)

<a id="sym-53911"></a>

## dnac::WriterImpl::clearRBFPoseControlNames

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 234 · prototype

```
void dnac::WriterImpl::clearRBFPoseControlNames()
```

[Разбор связанной реализации](symbols-0055.md#sym-54086)

<a id="sym-53912"></a>

## dnac::WriterImpl::setRBFPoseControlName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 235 · prototype

```
void dnac::WriterImpl::setRBFPoseControlName(std::uint16_t poseControlIndex,const char * name)
```

[Разбор связанной реализации](symbols-0055.md#sym-54087)

<a id="sym-53913"></a>

## dnac::WriterImpl::setRBFPoseInputControlIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 236 · prototype

```
void dnac::WriterImpl::setRBFPoseInputControlIndices(std::uint16_t poseIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

[Разбор связанной реализации](symbols-0055.md#sym-54088)

<a id="sym-53914"></a>

## dnac::WriterImpl::setRBFPoseOutputControlIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 239 · prototype

```
void dnac::WriterImpl::setRBFPoseOutputControlIndices(std::uint16_t poseIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

[Разбор связанной реализации](symbols-0055.md#sym-54089)

<a id="sym-53915"></a>

## dnac::WriterImpl::setRBFPoseOutputControlWeights

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 242 · prototype

```
void dnac::WriterImpl::setRBFPoseOutputControlWeights(std::uint16_t poseIndex,const float * controlWeights,std::uint16_t controlWeightCount)
```

[Разбор связанной реализации](symbols-0055.md#sym-54090)

<a id="sym-53916"></a>

## dnac::WriterImpl::clearRBFSolvers

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 245 · prototype

```
void dnac::WriterImpl::clearRBFSolvers()
```

[Разбор связанной реализации](symbols-0055.md#sym-54091)

<a id="sym-53917"></a>

## dnac::WriterImpl::clearRBFSolverIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 246 · prototype

```
void dnac::WriterImpl::clearRBFSolverIndices()
```

[Разбор связанной реализации](symbols-0055.md#sym-54092)

<a id="sym-53918"></a>

## dnac::WriterImpl::setRBFSolverIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 247 · prototype

```
void dnac::WriterImpl::setRBFSolverIndices(std::uint16_t index,const std::uint16_t * solverIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54093)

<a id="sym-53919"></a>

## dnac::WriterImpl::clearLODRBFSolverMappings

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 248 · prototype

```
void dnac::WriterImpl::clearLODRBFSolverMappings()
```

[Разбор связанной реализации](symbols-0055.md#sym-54094)

<a id="sym-53920"></a>

## dnac::WriterImpl::setLODRBFSolverMapping

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 249 · prototype

```
void dnac::WriterImpl::setLODRBFSolverMapping(std::uint16_t lod,std::uint16_t index)
```

[Разбор связанной реализации](symbols-0055.md#sym-54095)

<a id="sym-53921"></a>

## dnac::WriterImpl::setRBFSolverName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 250 · prototype

```
void dnac::WriterImpl::setRBFSolverName(std::uint16_t solverIndex,const char * name)
```

[Разбор связанной реализации](symbols-0055.md#sym-54096)

<a id="sym-53922"></a>

## dnac::WriterImpl::setRBFSolverRawControlIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 251 · prototype

```
void dnac::WriterImpl::setRBFSolverRawControlIndices(std::uint16_t solverIndex,const std::uint16_t * inputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54097)

<a id="sym-53923"></a>

## dnac::WriterImpl::setRBFSolverPoseIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 254 · prototype

```
void dnac::WriterImpl::setRBFSolverPoseIndices(std::uint16_t solverIndex,const std::uint16_t * poseIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54098)

<a id="sym-53924"></a>

## dnac::WriterImpl::setRBFSolverRawControlValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 255 · prototype

```
void dnac::WriterImpl::setRBFSolverRawControlValues(std::uint16_t solverIndex,const float * values,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54099)

<a id="sym-53925"></a>

## dnac::WriterImpl::setRBFSolverType

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 256 · prototype

```
void dnac::WriterImpl::setRBFSolverType(std::uint16_t solverIndex,RBFSolverType type)
```

[Разбор связанной реализации](symbols-0055.md#sym-54100)

<a id="sym-53926"></a>

## dnac::WriterImpl::setRBFSolverRadius

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 257 · prototype

```
void dnac::WriterImpl::setRBFSolverRadius(std::uint16_t solverIndex,float radius)
```

[Разбор связанной реализации](symbols-0055.md#sym-54101)

<a id="sym-53927"></a>

## dnac::WriterImpl::setRBFSolverAutomaticRadius

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 258 · prototype

```
void dnac::WriterImpl::setRBFSolverAutomaticRadius(std::uint16_t solverIndex,AutomaticRadius automaticRadius)
```

[Разбор связанной реализации](symbols-0055.md#sym-54102)

<a id="sym-53928"></a>

## dnac::WriterImpl::setRBFSolverWeightThreshold

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 259 · prototype

```
void dnac::WriterImpl::setRBFSolverWeightThreshold(std::uint16_t solverIndex,float weightThreshold)
```

[Разбор связанной реализации](symbols-0055.md#sym-54103)

<a id="sym-53929"></a>

## dnac::WriterImpl::setRBFSolverDistanceMethod

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 260 · prototype

```
void dnac::WriterImpl::setRBFSolverDistanceMethod(std::uint16_t solverIndex,RBFDistanceMethod distanceMethod)
```

[Разбор связанной реализации](symbols-0055.md#sym-54104)

<a id="sym-53930"></a>

## dnac::WriterImpl::setRBFSolverNormalizeMethod

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 261 · prototype

```
void dnac::WriterImpl::setRBFSolverNormalizeMethod(std::uint16_t solverIndex,RBFNormalizeMethod normalizeMethod)
```

[Разбор связанной реализации](symbols-0055.md#sym-54105)

<a id="sym-53931"></a>

## dnac::WriterImpl::setRBFSolverFunctionType

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 262 · prototype

```
void dnac::WriterImpl::setRBFSolverFunctionType(std::uint16_t solverIndex,RBFFunctionType functionType)
```

[Разбор связанной реализации](symbols-0055.md#sym-54106)

<a id="sym-53932"></a>

## dnac::WriterImpl::setRBFSolverTwistAxis

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 263 · prototype

```
void dnac::WriterImpl::setRBFSolverTwistAxis(std::uint16_t solverIndex,TwistAxis twistAxis)
```

[Разбор связанной реализации](symbols-0055.md#sym-54107)

<a id="sym-53933"></a>

## dnac::WriterImpl::clearJointRepresentations

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 266 · prototype

```
void dnac::WriterImpl::clearJointRepresentations()
```

[Разбор связанной реализации](symbols-0055.md#sym-54108)

Комментарий исходника

```
JointBehaviorMetadataWriter
```

<a id="sym-53934"></a>

## dnac::WriterImpl::setJointTranslationRepresentation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 267 · prototype

```
void dnac::WriterImpl::setJointTranslationRepresentation(std::uint16_t jointIndex,TranslationRepresentation representation)
```

[Разбор связанной реализации](symbols-0055.md#sym-54109)

<a id="sym-53935"></a>

## dnac::WriterImpl::setJointRotationRepresentation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 268 · prototype

```
void dnac::WriterImpl::setJointRotationRepresentation(std::uint16_t jointIndex,RotationRepresentation representation)
```

[Разбор связанной реализации](symbols-0055.md#sym-54110)

<a id="sym-53936"></a>

## dnac::WriterImpl::setJointScaleRepresentation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 269 · prototype

```
void dnac::WriterImpl::setJointScaleRepresentation(std::uint16_t jointIndex,ScaleRepresentation representation)
```

[Разбор связанной реализации](symbols-0055.md#sym-54111)

<a id="sym-53937"></a>

## dnac::WriterImpl::clearTwists

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 272 · prototype

```
void dnac::WriterImpl::clearTwists()
```

[Разбор связанной реализации](symbols-0055.md#sym-54112)

Комментарий исходника

```
TwistSwingBehaviorWriter
```

<a id="sym-53938"></a>

## dnac::WriterImpl::deleteTwist

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 273 · prototype

```
void dnac::WriterImpl::deleteTwist(std::uint16_t twistIndex)
```

[Разбор связанной реализации](symbols-0055.md#sym-54113)

<a id="sym-53939"></a>

## dnac::WriterImpl::setTwistSetupTwistAxis

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 274 · prototype

```
void dnac::WriterImpl::setTwistSetupTwistAxis(std::uint16_t twistIndex,TwistAxis twistAxis)
```

[Разбор связанной реализации](symbols-0055.md#sym-54114)

<a id="sym-53940"></a>

## dnac::WriterImpl::setTwistInputControlIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 275 · prototype

```
void dnac::WriterImpl::setTwistInputControlIndices(std::uint16_t twistIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

[Разбор связанной реализации](symbols-0055.md#sym-54115)

<a id="sym-53941"></a>

## dnac::WriterImpl::setTwistOutputJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 278 · prototype

```
void dnac::WriterImpl::setTwistOutputJointIndices(std::uint16_t twistIndex,const std::uint16_t * jointIndices,std::uint16_t jointIndexCount)
```

[Разбор связанной реализации](symbols-0055.md#sym-54116)

<a id="sym-53942"></a>

## dnac::WriterImpl::setTwistBlendWeights

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 281 · prototype

```
void dnac::WriterImpl::setTwistBlendWeights(std::uint16_t twistIndex,const float * blendWeights,std::uint16_t blendWeightCount)
```

[Разбор связанной реализации](symbols-0055.md#sym-54117)

<a id="sym-53943"></a>

## dnac::WriterImpl::clearSwings

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 282 · prototype

```
void dnac::WriterImpl::clearSwings()
```

[Разбор связанной реализации](symbols-0055.md#sym-54118)

<a id="sym-53944"></a>

## dnac::WriterImpl::deleteSwing

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 283 · prototype

```
void dnac::WriterImpl::deleteSwing(std::uint16_t swingIndex)
```

[Разбор связанной реализации](symbols-0055.md#sym-54119)

<a id="sym-53945"></a>

## dnac::WriterImpl::setSwingSetupTwistAxis

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 284 · prototype

```
void dnac::WriterImpl::setSwingSetupTwistAxis(std::uint16_t swingIndex,TwistAxis twistAxis)
```

[Разбор связанной реализации](symbols-0055.md#sym-54120)

<a id="sym-53946"></a>

## dnac::WriterImpl::setSwingInputControlIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 285 · prototype

```
void dnac::WriterImpl::setSwingInputControlIndices(std::uint16_t swingIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

[Разбор связанной реализации](symbols-0055.md#sym-54121)

<a id="sym-53947"></a>

## dnac::WriterImpl::setSwingOutputJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 288 · prototype

```
void dnac::WriterImpl::setSwingOutputJointIndices(std::uint16_t swingIndex,const std::uint16_t * jointIndices,std::uint16_t jointIndexCount)
```

[Разбор связанной реализации](symbols-0055.md#sym-54122)

<a id="sym-53948"></a>

## dnac::WriterImpl::setSwingBlendWeights

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 291 · prototype

```
void dnac::WriterImpl::setSwingBlendWeights(std::uint16_t swingIndex,const float * blendWeights,std::uint16_t blendWeightCount)
```

[Разбор связанной реализации](symbols-0055.md#sym-54123)

<a id="sym-53949"></a>

## dnac::WriterImpl::clearMLExtData

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 294 · prototype

```
void dnac::WriterImpl::clearMLExtData()
```

[Разбор связанной реализации](symbols-0055.md#sym-54124)

Комментарий исходника

```
MachineLearnedBehaviorExtWriter methods
```

<a id="sym-53950"></a>

## dnac::WriterImpl::clearMLOperationSets

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 295 · prototype

```
void dnac::WriterImpl::clearMLOperationSets(std::uint16_t mlTypeIndex)
```

[Разбор связанной реализации](symbols-0055.md#sym-54125)

<a id="sym-53951"></a>

## dnac::WriterImpl::clearMLOperations

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 296 · prototype

```
void dnac::WriterImpl::clearMLOperations(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex)
```

[Разбор связанной реализации](symbols-0055.md#sym-54126)

<a id="sym-53952"></a>

## dnac::WriterImpl::setMLOperationType

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 297 · prototype

```
void dnac::WriterImpl::setMLOperationType(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,MachineLearnedBehaviorOperationType operationType)
```

[Разбор связанной реализации](symbols-0055.md#sym-54127)

<a id="sym-53953"></a>

## dnac::WriterImpl::setMLOperationParameters

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 301 · prototype

```
void dnac::WriterImpl::setMLOperationParameters(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,const std::uint32_t * parameters,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54128)

<a id="sym-53954"></a>

## dnac::WriterImpl::setMLOperationDependencyOperationSetIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 306 · prototype

```
void dnac::WriterImpl::setMLOperationDependencyOperationSetIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,const std::uint16_t * indices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54129)

<a id="sym-53955"></a>

## dnac::WriterImpl::setMLOperationDependencyOperationIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 311 · prototype

```
void dnac::WriterImpl::setMLOperationDependencyOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,const std::uint16_t * indices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54130)

<a id="sym-53956"></a>

## dnac::WriterImpl::clearMLOperationIndicesAndLODMappings

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 316 · prototype

```
void dnac::WriterImpl::clearMLOperationIndicesAndLODMappings()
```

[Разбор связанной реализации](symbols-0055.md#sym-54131)

<a id="sym-53957"></a>

## dnac::WriterImpl::clearMLOperationIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 317 · prototype

```
void dnac::WriterImpl::clearMLOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex)
```

[Разбор связанной реализации](symbols-0055.md#sym-54132)

<a id="sym-53958"></a>

## dnac::WriterImpl::clearLODMLOperationMappings

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 318 · prototype

```
void dnac::WriterImpl::clearLODMLOperationMappings(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex)
```

[Разбор связанной реализации](symbols-0055.md#sym-54133)

<a id="sym-53959"></a>

## dnac::WriterImpl::setMLOperationIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 319 · prototype

```
void dnac::WriterImpl::setMLOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t index,const std::uint16_t * mlOperationIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54134)

<a id="sym-53960"></a>

## dnac::WriterImpl::setLODMLOperationMapping

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 324 · prototype

```
void dnac::WriterImpl::setLODMLOperationMapping(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t lod,std::uint16_t index)
```

[Разбор связанной реализации](symbols-0055.md#sym-54135)

<a id="sym-53961"></a>

## dnac::WriterImpl::setMLJointsParameterKeys

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 328 · prototype

```
void dnac::WriterImpl::setMLJointsParameterKeys(const std::uint16_t * parameterKeys,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54136)

<a id="sym-53962"></a>

## dnac::WriterImpl::setMLJointsParameterValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 329 · prototype

```
void dnac::WriterImpl::setMLJointsParameterValues(const std::uint16_t * parameterValues,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54137)

<a id="sym-53963"></a>

## dnac::WriterImpl::setMLJointsInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 330 · prototype

```
void dnac::WriterImpl::setMLJointsInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54138)

<a id="sym-53964"></a>

## dnac::WriterImpl::setMLJointsOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 331 · prototype

```
void dnac::WriterImpl::setMLJointsOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0055.md#sym-54139)

<a id="sym-53965"></a>

## dnac::WriterImpl::WriterImpl

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 339 · function

```
dnac::WriterImpl::WriterImpl(MemoryResource * memRes_)
```

AST · строки 339–341

```
339 Инициализирует — : BaseImpl{memRes_}
340 Пустое тело функции.
```

<a id="sym-53966"></a>

## dnac::WriterImpl::setFileFormatGeneration

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 352 · function

```
void dnac::WriterImpl::setFileFormatGeneration(std::uint16_t generation)
```

Выполняет присваивание dna.version.generation из generation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 352–354

```
353 Записывает в dna.version.generation значение generation
```

<a id="sym-53967"></a>

## dnac::WriterImpl::setFileFormatVersion

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 357 · function

```
void dnac::WriterImpl::setFileFormatVersion(std::uint16_t version)
```

Выполняет присваивание dna.version.version из version. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 357–359

```
358 Записывает в dna.version.version значение version
```

<a id="sym-53968"></a>

## dnac::WriterImpl::setName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 362 · function

```
void dnac::WriterImpl::setName(const char * name)
```

Выполняет присваивание dna.descriptor.name из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 362–364

```
363 Записывает в dna.descriptor.name значение name
```

<a id="sym-53969"></a>

## dnac::WriterImpl::setArchetype

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 367 · function

```
void dnac::WriterImpl::setArchetype(Archetype archetype)
```

AST · строки 367–369

```
368 Записывает в dna.descriptor.archetype значение static_cast<std::uint16_t>(archetype)
```

<a id="sym-53970"></a>

## dnac::WriterImpl::setGender

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 372 · function

```
void dnac::WriterImpl::setGender(Gender gender)
```

AST · строки 372–374

```
373 Записывает в dna.descriptor.gender значение static_cast<std::uint16_t>(gender)
```

<a id="sym-53971"></a>

## dnac::WriterImpl::setAge

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 377 · function

```
void dnac::WriterImpl::setAge(std::uint16_t age)
```

Выполняет присваивание dna.descriptor.age из age. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 377–379

```
378 Записывает в dna.descriptor.age значение age
```

<a id="sym-53972"></a>

## dnac::WriterImpl::clearMetaData

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 382 · function

```
void dnac::WriterImpl::clearMetaData()
```

Передаёт управление dna.descriptor.metadata.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 382–384

```
383 Вызывает dna.descriptor.metadata.clear()
```

<a id="sym-53973"></a>

## dnac::WriterImpl::setMetaData

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 387 · function

```
void dnac::WriterImpl::setMetaData(const char * key,const char * value)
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

<a id="sym-53974"></a>

## dnac::WriterImpl::setMetaData::__anoncb2ac6a40102

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 389 · function

```
dnac::WriterImpl::setMetaData::__anoncb2ac6a40102(const CharStringPair& kv)
```

Лямбда AST · строки 389–392

```
389 Захват лямбды — [&key]
390 Объявляет — auto& k = std::get<0>(kv);
391 Возвращает (std::strlen(key) == k.size() && std::strncmp(k.data(), key, k.size()) == 0)
```

<a id="sym-53975"></a>

## dnac::WriterImpl::setTranslationUnit

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 407 · function

```
void dnac::WriterImpl::setTranslationUnit(TranslationUnit unit)
```

AST · строки 407–409

```
408 Записывает в dna.descriptor.translationUnit значение static_cast<std::uint16_t>(unit)
```

<a id="sym-53976"></a>

## dnac::WriterImpl::setRotationUnit

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 412 · function

```
void dnac::WriterImpl::setRotationUnit(RotationUnit unit)
```

AST · строки 412–414

```
413 Записывает в dna.descriptor.rotationUnit значение static_cast<std::uint16_t>(unit)
```

<a id="sym-53977"></a>

## dnac::WriterImpl::setCoordinateSystem

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 417 · function

```
void dnac::WriterImpl::setCoordinateSystem(CoordinateSystem system)
```

AST · строки 417–421

```
418 Записывает в dna.descriptor.coordinateSystem.xAxis значение static_cast<std::uint16_t>(system.x)
419 Записывает в dna.descriptor.coordinateSystem.yAxis значение static_cast<std::uint16_t>(system.y)
420 Записывает в dna.descriptor.coordinateSystem.zAxis значение static_cast<std::uint16_t>(system.z)
```

<a id="sym-53978"></a>

## dnac::WriterImpl::setRotationSequence

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 424 · function

```
void dnac::WriterImpl::setRotationSequence(RotationSequence rotationSequence)
```

Выполняет присваивание dna.descriptorExt.rotationSequence из rotationSequence. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 424–426

```
425 Записывает в dna.descriptorExt.rotationSequence значение rotationSequence
```

<a id="sym-53979"></a>

## dnac::WriterImpl::setRotationSign

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 429 · function

```
void dnac::WriterImpl::setRotationSign(const RotationSign & rotationSign)
```

Выполняет присваивание dna.descriptorExt.rotationSign из rotationSign. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 429–431

```
430 Записывает в dna.descriptorExt.rotationSign значение rotationSign
```

<a id="sym-53980"></a>

## dnac::WriterImpl::setFaceWindingOrder

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 434 · function

```
void dnac::WriterImpl::setFaceWindingOrder(FaceWindingOrder faceWindingOrder)
```

Выполняет присваивание dna.descriptorExt.faceWindingOrder из faceWindingOrder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 434–436

```
435 Записывает в dna.descriptorExt.faceWindingOrder значение faceWindingOrder
```

<a id="sym-53981"></a>

## dnac::WriterImpl::setLODCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 439 · function

```
void dnac::WriterImpl::setLODCount(std::uint16_t lodCount)
```

Выполняет присваивание dna.descriptor.lodCount из lodCount. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 439–441

```
440 Записывает в dna.descriptor.lodCount значение lodCount
```

<a id="sym-53982"></a>

## dnac::WriterImpl::setDBMaxLOD

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 444 · function

```
void dnac::WriterImpl::setDBMaxLOD(std::uint16_t lod)
```

Выполняет присваивание dna.descriptor.maxLOD из lod. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 444–446

```
445 Записывает в dna.descriptor.maxLOD значение lod
```

<a id="sym-53983"></a>

## dnac::WriterImpl::setDBComplexity

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 449 · function

```
void dnac::WriterImpl::setDBComplexity(const char * name)
```

Выполняет присваивание dna.descriptor.complexity из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 449–451

```
450 Записывает в dna.descriptor.complexity значение name
```

<a id="sym-53984"></a>

## dnac::WriterImpl::setDBName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 454 · function

```
void dnac::WriterImpl::setDBName(const char * name)
```

Выполняет присваивание dna.descriptor.dbName из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 454–456

```
455 Записывает в dna.descriptor.dbName значение name
```

<a id="sym-53985"></a>

## dnac::WriterImpl::clearGUIControlNames

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 459 · function

```
void dnac::WriterImpl::clearGUIControlNames()
```

Передаёт управление dna.definition.guiControlNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 459–461

```
460 Вызывает dna.definition.guiControlNames.clear()
```

<a id="sym-53986"></a>

## dnac::WriterImpl::setGUIControlName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 464 · function

```
void dnac::WriterImpl::setGUIControlName(std::uint16_t index,const char * name)
```

Передаёт управление setAt с аргументами dna.definition.guiControlNames, index, name. Сам вызов записан как отдельная инструкция.

AST · строки 464–466

```
465 Вызывает setAt(dna.definition.guiControlNames, index, name)
```

<a id="sym-53987"></a>

## dnac::WriterImpl::clearRawControlNames

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 469 · function

```
void dnac::WriterImpl::clearRawControlNames()
```

Передаёт управление dna.definition.rawControlNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 469–471

```
470 Вызывает dna.definition.rawControlNames.clear()
```

<a id="sym-53988"></a>

## dnac::WriterImpl::setRawControlName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 474 · function

```
void dnac::WriterImpl::setRawControlName(std::uint16_t index,const char * name)
```

Передаёт управление setAt с аргументами dna.definition.rawControlNames, index, name. Сам вызов записан как отдельная инструкция.

AST · строки 474–476

```
475 Вызывает setAt(dna.definition.rawControlNames, index, name)
```

<a id="sym-53989"></a>

## dnac::WriterImpl::clearJointNames

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 479 · function

```
void dnac::WriterImpl::clearJointNames()
```

Передаёт управление dna.definition.jointNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 479–481

```
480 Вызывает dna.definition.jointNames.clear()
```

<a id="sym-53990"></a>

## dnac::WriterImpl::setJointName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 484 · function

```
void dnac::WriterImpl::setJointName(std::uint16_t index,const char * name)
```

Передаёт управление setAt с аргументами dna.definition.jointNames, index, name. Сам вызов записан как отдельная инструкция.

AST · строки 484–486

```
485 Вызывает setAt(dna.definition.jointNames, index, name)
```

<a id="sym-53991"></a>

## dnac::WriterImpl::clearJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 489 · function

```
void dnac::WriterImpl::clearJointIndices()
```

Передаёт управление dna.definition.lodJointMapping.resetIndices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 489–491

```
490 Вызывает dna.definition.lodJointMapping.resetIndices()
```

<a id="sym-53992"></a>

## dnac::WriterImpl::setJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 494 · function

```
void dnac::WriterImpl::setJointIndices(std::uint16_t index,const std::uint16_t * jointIndices,std::uint16_t count)
```

AST · строки 494–499

```
497 Вызывает dna.definition.lodJointMapping.clearIndices(index)
498 Вызывает dna.definition.lodJointMapping.addIndices(index, jointIndices, count)
```

<a id="sym-53993"></a>

## dnac::WriterImpl::clearLODJointMappings

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 502 · function

```
void dnac::WriterImpl::clearLODJointMappings()
```

Передаёт управление dna.definition.lodJointMapping.resetLODs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 502–504

```
503 Вызывает dna.definition.lodJointMapping.resetLODs()
```

<a id="sym-53994"></a>

## dnac::WriterImpl::setLODJointMapping

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 507 · function

```
void dnac::WriterImpl::setLODJointMapping(std::uint16_t lod,std::uint16_t index)
```

Передаёт управление dna.definition.lodJointMapping.associateLODWithIndices с аргументами lod, index. Сам вызов записан как отдельная инструкция.

AST · строки 507–509

```
508 Вызывает dna.definition.lodJointMapping.associateLODWithIndices(lod, index)
```

<a id="sym-53995"></a>

## dnac::WriterImpl::setJointHierarchy

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 512 · function

```
void dnac::WriterImpl::setJointHierarchy(const std::uint16_t * jointIndices,std::uint16_t count)
```

Передаёт управление dna.definition.jointHierarchy.assign с аргументами jointIndices, jointIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 512–514

```
513 Вызывает dna.definition.jointHierarchy.assign(jointIndices, jointIndices + count)
```

<a id="sym-53996"></a>

## dnac::WriterImpl::clearBlendShapeChannelNames

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 517 · function

```
void dnac::WriterImpl::clearBlendShapeChannelNames()
```

Передаёт управление dna.definition.blendShapeChannelNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 517–519

```
518 Вызывает dna.definition.blendShapeChannelNames.clear()
```

<a id="sym-53997"></a>

## dnac::WriterImpl::setBlendShapeChannelName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 522 · function

```
void dnac::WriterImpl::setBlendShapeChannelName(std::uint16_t index,const char * name)
```

Передаёт управление setAt с аргументами dna.definition.blendShapeChannelNames, index, name. Сам вызов записан как отдельная инструкция.

AST · строки 522–524

```
523 Вызывает setAt(dna.definition.blendShapeChannelNames, index, name)
```

<a id="sym-53998"></a>

## dnac::WriterImpl::clearBlendShapeChannelIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 527 · function

```
void dnac::WriterImpl::clearBlendShapeChannelIndices()
```

Передаёт управление dna.definition.lodBlendShapeMapping.resetIndices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 527–529

```
528 Вызывает dna.definition.lodBlendShapeMapping.resetIndices()
```

<a id="sym-53999"></a>

## dnac::WriterImpl::setBlendShapeChannelIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 532 · function

```
void dnac::WriterImpl::setBlendShapeChannelIndices(std::uint16_t index,const std::uint16_t * blendShapeChannelIndices,std::uint16_t count)
```

AST · строки 532–537

```
535 Вызывает dna.definition.lodBlendShapeMapping.clearIndices(index)
536 Вызывает dna.definition.lodBlendShapeMapping.addIndices(index, blendShapeChannelIndices, count)
```

<a id="sym-54000"></a>

## dnac::WriterImpl::clearLODBlendShapeChannelMappings

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 540 · function

```
void dnac::WriterImpl::clearLODBlendShapeChannelMappings()
```

Передаёт управление dna.definition.lodBlendShapeMapping.resetLODs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 540–542

```
541 Вызывает dna.definition.lodBlendShapeMapping.resetLODs()
```

